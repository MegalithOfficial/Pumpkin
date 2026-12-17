use crate::{HostContext, HostResult};
use pumpkin_core::server::Server;
use pumpkin_macros::api;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, Weak, atomic::Ordering},
};

pub const API_SINCE: &str = "0.1.0";

/// A scheduled callback belongs to the plugin instance that registered it.
pub trait TaskOwner: Send + Sync {
    fn scheduler(&self) -> &TaskScheduler;
    fn dispatch(self: Arc<Self>, server: &Arc<Server>, handler: u32);
}

struct Task {
    owner: Weak<dyn TaskOwner>,
    handler: u32,
    period: Option<u64>,
}

#[derive(Default)]
struct Queue {
    next_id: u32,
    last_tick: u32,
    elapsed: u64,
    tasks: BTreeMap<(u64, u32), Task>,
    // Find a task by ID without scanning the queue or retaining cancelled tasks.
    deadlines: HashMap<u32, u64>,
    disabled: Vec<Weak<dyn TaskOwner>>,
}

impl Queue {
    // The server counter wraps every 2^32 ticks. Read it under the queue lock
    // so concurrent scheduling never observes ticks out of order.
    fn now(&mut self, server: &Server) -> u64 {
        let tick = server.tick_count.load(Ordering::Relaxed).cast_unsigned();
        self.elapsed += u64::from(tick.wrapping_sub(self.last_tick));
        self.last_tick = tick;
        self.elapsed
    }

    fn schedule(&mut self, task: Task, deadline: u64) -> HostResult<u32> {
        let id = self.next_id;
        self.next_id = id.checked_add(1).ok_or("Task IDs exhausted")?;
        self.disabled.retain(|plugin| plugin.strong_count() > 0);
        if !self.disabled.iter().any(|owner| owner.ptr_eq(&task.owner)) {
            self.tasks.insert((deadline, id), task);
            self.deadlines.insert(id, deadline);
        }
        Ok(id)
    }

    fn cancel(&mut self, owner: &Weak<dyn TaskOwner>, id: u32) {
        if let Some(&deadline) = self.deadlines.get(&id)
            && self
                .tasks
                .get(&(deadline, id))
                .is_some_and(|task| task.owner.ptr_eq(owner))
        {
            self.tasks.remove(&(deadline, id));
            self.deadlines.remove(&id);
        }
    }

    fn due(&mut self, now: u64) -> Vec<(Arc<dyn TaskOwner>, u32)> {
        let mut ready = Vec::new();
        while self
            .tasks
            .first_key_value()
            .is_some_and(|(&(tick, _), _)| tick <= now)
        {
            let Some(((_, id), task)) = self.tasks.pop_first() else {
                break;
            };
            self.deadlines.remove(&id);
            let Some(plugin) = task.owner.upgrade() else {
                continue;
            };
            ready.push((plugin, task.handler));
            // Even a zero period may only run once per server tick.
            if let Some(next) = task.period.and_then(|p| now.checked_add(p.max(1))) {
                self.tasks.insert((next, id), task);
                self.deadlines.insert(id, next);
            }
        }
        ready
    }
}

#[derive(Default)]
pub struct TaskScheduler(Mutex<Queue>);

impl TaskScheduler {
    fn queue(&self) -> std::sync::MutexGuard<'_, Queue> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn disable_plugin(&self, plugin: Weak<dyn TaskOwner>) {
        let mut queue = self.queue();
        let Queue {
            tasks,
            deadlines,
            disabled,
            ..
        } = &mut *queue;
        disabled.retain(|entry| entry.strong_count() > 0 && !entry.ptr_eq(&plugin));
        tasks.retain(|&(_, id), task| {
            if task.owner.ptr_eq(&plugin) {
                deadlines.remove(&id);
                return false;
            }
            true
        });
        disabled.push(plugin);
    }

    pub fn tick(&self, server: &Arc<Server>) {
        let ready = {
            let mut queue = self.queue();
            let now = queue.now(server);
            queue.due(now)
        };
        for (plugin, handler) in ready {
            plugin.dispatch(server, handler);
        }
    }
}

fn schedule(
    ctx: &HostContext<'_>,
    handler: u32,
    delay: u64,
    period: Option<u64>,
) -> HostResult<u32> {
    let owner = ctx.task_owner.as_ref().ok_or("Plugin not found")?;
    let plugin = owner.upgrade().ok_or("Plugin not found")?;
    let mut queue = plugin.scheduler().queue();
    let now = queue.now(ctx.require_server()?);
    queue.schedule(
        Task {
            owner: owner.clone(),
            handler,
            period,
        },
        now.saturating_add(delay),
    )
}

/// Queues a callback once after the given number of server ticks.
/// A zero delay runs on the next scheduler pass. Returns a task ID for cancellation.
#[api]
pub fn after(ctx: &HostContext<'_>, handler_id: u32, delay_ticks: u64) -> HostResult<u32> {
    schedule(ctx, handler_id, delay_ticks, None)
}

/// Queues a callback after an initial delay and repeats it at the given interval.
///
/// Both durations are in server ticks. A zero period runs once per tick.
/// A new invocation can start while a previous one is suspended.
#[api]
pub fn every(
    ctx: &HostContext<'_>,
    handler_id: u32,
    delay_ticks: u64,
    period_ticks: u64,
) -> HostResult<u32> {
    schedule(ctx, handler_id, delay_ticks, Some(period_ticks))
}

/// Stops future runs of a task owned by the caller. Already dispatched callbacks
/// can finish. Unknown IDs and tasks owned by other plugins are ignored.
#[api]
pub fn cancel(ctx: &HostContext<'_>, task_id: u32) -> HostResult<()> {
    let owner = ctx.task_owner.as_ref().ok_or("Plugin not found")?;
    let plugin = owner.upgrade().ok_or("Plugin not found")?;
    plugin.scheduler().queue().cancel(owner, task_id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Owner(TaskScheduler);
    impl TaskOwner for Owner {
        fn scheduler(&self) -> &TaskScheduler {
            &self.0
        }
        fn dispatch(self: Arc<Self>, _: &Arc<Server>, _: u32) {}
    }

    #[test]
    fn only_the_scheduling_plugin_can_cancel_future_runs() -> HostResult<()> {
        let a: Arc<dyn TaskOwner> = Arc::new(Owner::default());
        let b: Arc<dyn TaskOwner> = Arc::new(Owner::default());
        let owner = Arc::downgrade(&a);
        let mut queue = a.scheduler().queue();
        let id = queue.schedule(
            Task {
                owner: owner.clone(),
                handler: 7,
                period: Some(0),
            },
            10,
        )?;
        queue.cancel(&Arc::downgrade(&b), id);
        assert!(queue.due(9).is_empty());
        assert_eq!(queue.due(10).len(), 1);
        assert!(queue.due(10).is_empty());
        assert_eq!(queue.due(11).len(), 1);
        queue.cancel(&owner, id);
        assert!(queue.due(12).is_empty());
        assert!(queue.deadlines.is_empty());
        Ok(())
    }

    #[test]
    fn unloading_discards_rescheduled_tasks_and_rejects_late_work() -> HostResult<()> {
        let first: Arc<dyn TaskOwner> = Arc::new(Owner::default());
        let second: Arc<dyn TaskOwner> = Arc::new(Owner::default());
        let scheduler = first.scheduler();
        let task = |owner: &Arc<dyn TaskOwner>, handler| Task {
            owner: Arc::downgrade(owner),
            handler,
            period: Some(2),
        };
        scheduler.queue().schedule(task(&first, 1), 1)?;
        scheduler.queue().schedule(task(&second, 2), 3)?;
        assert_eq!(scheduler.queue().due(1).len(), 1);
        scheduler.disable_plugin(Arc::downgrade(&first));
        scheduler.queue().schedule(task(&first, 3), 3)?;
        let ready = scheduler.queue().due(3);
        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].1, 2);
        scheduler.disable_plugin(Arc::downgrade(&second));
        let queue = scheduler.queue();
        assert!(queue.tasks.is_empty() && queue.deadlines.is_empty());
        Ok(())
    }
}
