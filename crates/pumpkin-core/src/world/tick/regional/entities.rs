//! Entities that interact or share viewers must tick in the same group.

use super::super::{
    EntityRegions, EntityTicks,
    entity::{EntityPhase, IslandSchedule, LocalReachCheck},
};
use super::{
    ChunkPos, DeferredRegions, Player, RegionAccessError, RegionContext, RegionRoute,
    SchedulerError, Server, TickResult, Turn, TurnRoutes, World, group_region_work, run_local,
    try_local_turn, turn_result,
};
use crate::entity::EntityBase;
use crate::world::entity_tracker::{TrackingBatch, TrackingGroups};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// When `pending` holds the remaining work, it replaces both group indices.
#[derive(Default)]
pub(super) struct LocalEntityTicks {
    pub(super) entity_group: usize,
    tracking_group: usize,
    pub(super) pending: Option<Box<EntityTickBatch>>,
}

/// Only unfinished ticks and tracking updates may run when a batch resumes.
#[derive(Default)]
pub(super) struct EntityTickBatch {
    island_schedule: Option<IslandSchedule>,
    players: Vec<Arc<Player>>,
    pub(super) entities: Vec<usize>,
    pub(super) tracking: Vec<usize>,
}

/// Both indices can be absent in a region with only block entities.
#[derive(Default)]
struct RegionTickWork {
    players: Vec<Arc<Player>>,
    entity_group: Option<usize>,
    tracking_group: Option<usize>,
}

/// Local and shared batches index the same `routes` list to track completion.
pub(super) struct EntityTickGroups {
    pub(super) routes: Vec<TurnRoutes>,
    pub(super) local: Vec<(usize, LocalEntityTicks)>,
    pub(super) shared: Vec<(usize, EntityTickBatch)>,
}

impl EntityTickGroups {
    fn with_capacity(count: usize) -> Self {
        Self {
            routes: Vec::with_capacity(count),
            local: Vec::with_capacity(count),
            shared: Vec::new(),
        }
    }

    fn push_cached(&mut self, route: RegionRoute, entities: usize, tracking: usize) {
        self.local.push((
            self.routes.len(),
            LocalEntityTicks {
                entity_group: entities,
                tracking_group: tracking,
                pending: None,
            },
        ));
        self.routes.push(TurnRoutes::Local(route));
    }

    fn push_region(&mut self, work: &TickWork, route: RegionRoute, job: RegionTickWork) {
        if job.players.is_empty()
            && let (Some(entities), Some(tracking)) = (job.entity_group, job.tracking_group)
        {
            self.push_cached(route, entities, tracking);
            return;
        }
        let group = job.entity_group.map(|index| &work.regions.groups[index]);
        let batch = EntityTickBatch {
            players: job.players,
            entities: group.map(|group| group.indices.clone()).unwrap_or_default(),
            island_schedule: group.and_then(|group| group.island_schedule.clone()),
            tracking: job.tracking_group.into_iter().collect(),
        };
        self.push(TurnRoutes::Local(route), batch);
    }

    fn push(&mut self, routes: TurnRoutes, batch: EntityTickBatch) {
        let index = self.routes.len();
        if routes.len() == 1 {
            self.local.push((
                index,
                LocalEntityTicks {
                    pending: Some(Box::new(batch)),
                    ..LocalEntityTicks::default()
                },
            ));
        } else {
            self.shared.push((index, batch));
        }
        self.routes.push(routes);
    }
}

/// All turns share the entity and tracking lists indexed by [`Self::groups`].
pub(super) struct TickWork {
    pub(super) regions: Arc<EntityRegions>,
    // Piston movement can change while the loaded chunk list stays the same.
    pub(super) ring: FxHashMap<RegionRoute, Vec<ChunkPos>>,
    pub(super) entities: Arc<EntityTicks>,
    pub(super) tracking: Arc<TrackingGroups>,
    pub(super) server: Arc<Server>,
    // Only the first mob in each group can reuse its reach check. Earlier ticks
    // can change the reach of any later mob.
    pub(super) first_turns: Vec<Option<u64>>,
    // When every entity in a group is an unattached audited mob strictly inside
    // its region, later turns can reuse the scan after quick state checks.
    pub(super) all_local_turns: Vec<Option<u64>>,
}

impl TickWork {
    // Requires a conservative margin large enough to cover same-chunk pushes,
    // bounded velocity, and any mid-tick fallback from audited to conservative reach.
    fn has_local_conservative_margin(
        world: &World,
        entity: &dyn EntityBase,
        route: RegionRoute,
        config: &pumpkin_config::world::EntityIslandsConfig,
    ) -> bool {
        let Some(mob) = entity.get_mob() else {
            return false;
        };
        if !mob.has_audited_tick()
            || mob.custom_audited_reach().is_some()
            || mob.has_global_tick_reach()
            || mob.as_schooling_fish().is_some()
        {
            return false;
        }
        let base = entity.get_entity();
        if base.has_passengers()
            || base.has_vehicle()
            || base.is_leashed()
            || entity.get_owner_entity().is_some()
        {
            return false;
        }
        let living = &mob.get_mob_entity().living_entity;
        let follow = living
            .get_attribute_value(&pumpkin_data::attributes::Attributes::FOLLOW_RANGE)
            .max(0.0);
        let radius = config.unaudited_reach
            + follow
                .max(mob.player_tick_range())
                .max(mob.conservative_block_read_radius())
            + mob.additional_tick_movement()
            + 21.0;
        let area = base.bounding_box.load().expand_all(radius);
        world.regions().covers_member_area(
            route,
            base.region_member(),
            pumpkin_util::math::vector2::Vector2::new(
                (area.min.x.floor() as i32) >> 4,
                (area.min.z.floor() as i32) >> 4,
            ),
            pumpkin_util::math::vector2::Vector2::new(
                (area.max.x.floor() as i32) >> 4,
                (area.max.z.floor() as i32) >> 4,
            ),
        )
    }

    fn entity_dependencies(&mut self, world: &World) -> Option<Vec<Vec<RegionRoute>>> {
        let regions = &self.regions;
        if regions.groups.len() <= 1 && !world.regions().has_multiple_regions() {
            return Some(Vec::new());
        }
        self.first_turns.resize(regions.groups.len(), None);
        self.all_local_turns.resize(regions.groups.len(), None);
        let unload_hold = world.level.hold_unloads();
        let can_cache_all_local = self.entities.passive_writers.is_empty()
            && !pumpkin_inventory::entity_equipment::has_high_mob_visibility_equipped();
        let config = &self.server.advanced_config.world.entity_islands;
        let scan = |mut links: Vec<_>, route: RegionRoute, indices: &[usize]| {
            unload_hold.with_chunk_read_cache(|| {
                let _contact_cache = crate::world::entity_islands::ContactSectionCacheGuard::new();
                let mut first_local = false;
                let mut all_local = can_cache_all_local && !indices.is_empty();
                for (offset, &index) in indices.iter().enumerate() {
                    let entity = self.entities.entity(index);
                    let Some(routes) = world.entity_routes_except(
                        &self.entities,
                        entity,
                        &self.server,
                        Some(route),
                    ) else {
                        regions.check_first_on_retry(index);
                        return None;
                    };
                    // A nonempty list can include a leash holder in the same region.
                    if routes.is_empty() {
                        if offset == 0 {
                            first_local = entity
                                .get_mob()
                                .is_some_and(crate::entity::mob::Mob::has_audited_tick);
                        }
                        if all_local
                            && !Self::has_local_conservative_margin(
                                world,
                                entity.as_ref(),
                                route,
                                config,
                            )
                        {
                            all_local = false;
                        }
                    } else {
                        all_local = false;
                        if routes.as_slice() != [route] {
                            links.push(routes);
                        }
                    }
                }
                Some((links, first_local, all_local))
            })
        };
        let merge = |mut left: Vec<_>, right: Vec<_>| {
            left.extend(right);
            Some(left)
        };
        regions
            .groups
            .par_iter()
            .zip(self.first_turns.par_iter_mut())
            .zip(self.all_local_turns.par_iter_mut())
            .try_fold(Vec::new, |links, ((group, first), all_local)| {
                let route = group.scheduler.route();
                if group.island_schedule.is_none()
                    || !self.entities.should_split(group.indices.len())
                {
                    // An operation that overlaps the scan invalidates the cached reach check.
                    let completed = group.scheduler.owner().completed_operations();
                    let (links, local, every_local) = scan(links, route, &group.indices)?;
                    *first = local.then_some(completed);
                    *all_local = every_local.then_some(completed);
                    return Some(links);
                }
                let dependencies = group
                    .indices
                    .par_chunks(16)
                    .try_fold(Vec::new, |links, chunk| {
                        scan(links, route, chunk).map(|(links, _, _)| links)
                    })
                    .try_reduce(Vec::new, merge)?;
                merge(links, dependencies)
            })
            .try_reduce(Vec::new, merge)
    }

    // Entity and tracking lists can change independently, so their routes may differ.
    fn local_groups(&self) -> Option<EntityTickGroups> {
        let mut jobs = EntityTickGroups::with_capacity(self.tracking.regions.len());
        for (tracking, group) in self.tracking.regions.iter().enumerate() {
            let route = group.scheduler.route();
            let entities = *self.regions.by_route.get(&route)?;
            jobs.push_cached(route, entities, tracking);
        }
        Some(jobs)
    }

    fn add_block_entity_regions(
        &self,
        world: &World,
        loaded: &[ChunkPos],
        jobs: &mut FxHashMap<RegionRoute, RegionTickWork>,
    ) -> Option<()> {
        if loaded.len() < world.block_entities.len() {
            for &pos in loaded {
                if self.entities.active_chunks.includes(pos)
                    && world.block_entities.contains_key(&pos)
                {
                    jobs.entry(self.regions.chunk_routes.region_at(pos)?)
                        .or_default();
                }
            }
        } else if !world.block_entities.is_empty() {
            for entry in &world.block_entities {
                let pos = *entry.key();
                if self.entities.active_chunks.contains(pos) {
                    jobs.entry(self.regions.chunk_routes.region_at(pos)?)
                        .or_default();
                }
            }
        }
        Some(())
    }

    /// Groups entities that need the same regions. If any route is unknown,
    /// `None` tells the caller to run the ordered tick before any callbacks start.
    pub(super) fn groups(
        &mut self,
        world: &Arc<World>,
        players: &[Arc<Player>],
        deferred: &DeferredRegions,
    ) -> Option<EntityTickGroups> {
        let dependencies = self.entity_dependencies(world)?;
        let mut jobs: FxHashMap<RegionRoute, RegionTickWork> = FxHashMap::default();
        let mut links = Vec::new();
        let sole_owner = world
            .regions()
            .single_region()
            .filter(|_| deferred.is_empty() && self.entities.active_chunks.deferred.is_none());
        for player in players {
            let route = world
                .published_member_route(player.get_entity().region_member())
                .ok()?;
            jobs.entry(route).or_default().players.push(player.clone());
            if sole_owner == Some(route) {
                TrackingBatch::current_player(world, player).then_some(())?;
                continue;
            }
            let mut routes = world.player_pickup_regions(player, Some(route));
            routes.extend(TrackingBatch::routes_for(
                world,
                std::slice::from_ref(player),
                &[],
                None,
            )?);
            if routes.iter().any(|&other| other != route) {
                routes.push(route);
                links.push(routes);
            }
        }
        links.extend(dependencies);
        let regions = &self.regions;
        let chunks = regions.block_entity_chunks(world, &self.entities);
        if players.is_empty()
            && links.is_empty()
            && deferred.is_empty()
            && world.block_entities.is_empty()
            && self.tracking.regions.len() == regions.groups.len()
            && self
                .tracking
                .regions
                .iter()
                .all(|region| region.unwatched())
            && let Some(groups) = self.local_groups()
        {
            return Some(groups);
        }
        for (index, group) in regions.groups.iter().enumerate() {
            let route = group.scheduler.route();
            jobs.entry(route).or_default().entity_group = Some(index);
        }
        for (index, region) in self.tracking.regions.iter().enumerate() {
            let route = region.scheduler.route();
            if sole_owner != Some(route)
                && region.entities.iter().any(|tracked| tracked.has_viewers())
            {
                let routes = TrackingBatch::routes_for(
                    world,
                    &[],
                    &region.entities,
                    Some((self.tracking.revision, route)),
                )?;
                if routes.iter().any(|&other| other != route) {
                    links.push(routes);
                }
            }
            jobs.entry(route).or_default().tracking_group = Some(index);
        }
        self.add_block_entity_regions(world, &chunks.loaded, &mut jobs)?;
        for chunk in world.moving_block_chunks(&self.entities.active_chunks) {
            let route = regions.chunk_routes.region_at(chunk)?;
            jobs.entry(route).or_default();
            self.ring.entry(route).or_default().push(chunk);
        }
        self.build_groups(jobs, links)
    }

    fn build_groups(
        &self,
        jobs: FxHashMap<RegionRoute, RegionTickWork>,
        links: Vec<Vec<RegionRoute>>,
    ) -> Option<EntityTickGroups> {
        let mut groups = EntityTickGroups::with_capacity(jobs.len());
        if links.is_empty() {
            for (route, batch) in jobs {
                groups.push_region(self, route, batch);
            }
            return Some(groups);
        }
        // Linked regions must preserve the world's entity order.
        let items = links
            .into_iter()
            .map(|routes| (routes, None))
            .chain(
                jobs.into_iter()
                    .map(|(route, job)| (vec![route], Some(job))),
            )
            .collect();
        for (routes, mut jobs) in group_region_work(items) {
            if routes.len() == 1
                && let [Some(job)] = jobs.as_mut_slice()
            {
                groups.push_region(self, *routes.values().next()?, std::mem::take(job));
                continue;
            }
            let mut batch = EntityTickBatch::default();
            for job in jobs.into_iter().flatten() {
                if let Some(index) = job.entity_group {
                    let group = &self.regions.groups[index];
                    batch.entities.extend_from_slice(&group.indices);
                    if routes.len() == 1 {
                        batch.island_schedule.clone_from(&group.island_schedule);
                    }
                }
                batch.players.extend(job.players);
                batch.tracking.extend(job.tracking_group);
            }
            batch.entities.sort_unstable();
            groups.push(TurnRoutes::Shared(routes.into_values().collect()), batch);
        }
        Some(groups)
    }
}

impl LocalEntityTicks {
    fn weight(&self, work: &TickWork) -> usize {
        let Some(batch) = &self.pending else {
            return work.regions.groups[self.entity_group].indices.len();
        };
        batch.entities.len()
            + batch.players.len()
            + batch
                .tracking
                .iter()
                .map(|&i| work.tracking.regions[i].entities.len())
                .sum::<usize>()
    }

    /// On `false`, pass the remaining work to [`EntityTickBatch::finish`].
    pub(super) fn try_run(
        &mut self,
        world: &Arc<World>,
        work: &TickWork,
        route: RegionRoute,
    ) -> Result<bool, SchedulerError> {
        let revision = world.regions().revision();
        if work.regions.revision != revision || work.tracking.revision != revision {
            return Ok(false);
        }
        let index = if self.pending.is_some() {
            work.regions.by_route.get(&route).copied()
        } else {
            Some(self.entity_group)
        };
        try_local_turn(world, route, |context, owner| {
            let completed = owner.completed_operations();
            let reach_check = if index
                .and_then(|index| work.all_local_turns.get(index).copied().flatten())
                .is_some_and(|count| count == completed)
            {
                LocalReachCheck::AllLocal(work.regions.revision)
            } else if index
                .and_then(|index| work.first_turns.get(index).copied().flatten())
                .is_some_and(|count| count == completed)
            {
                LocalReachCheck::FirstTurn(work.regions.revision)
            } else {
                LocalReachCheck::Unchecked
            };
            self.apply(world, work, context, reach_check)
        })
    }

    fn apply(
        &mut self,
        world: &Arc<World>,
        work: &TickWork,
        context: &RegionContext,
        reach_check: LocalReachCheck,
    ) -> Result<bool, SchedulerError> {
        let current = || world.regions().revision() == work.regions.revision;
        if !current() {
            return Ok(false);
        }
        let _packet_batch = self.pending.as_ref().map(|batch| {
            crate::net::java::PacketBatch::new(batch.players.iter().map(AsRef::as_ref))
        });
        let (indices, schedule) = if let Some(batch) = &self.pending {
            (&batch.entities, batch.island_schedule.as_ref())
        } else {
            let group = &work.regions.groups[self.entity_group];
            (&group.indices, group.island_schedule.as_ref())
        };
        let pending = work.entities.tick_local(
            world,
            context,
            &work.server,
            indices,
            schedule,
            reach_check,
        )?;
        if let Some(batch) = &mut self.pending {
            batch.entities = pending;
            if !batch.entities.is_empty() || !current() || !batch.track_local(world, work, context)
            {
                return Ok(false);
            }
        } else {
            let group = &work.tracking.regions[self.tracking_group];
            if !pending.is_empty() || !current() || !group.unwatched() {
                self.pending = Some(Box::new(EntityTickBatch {
                    entities: pending,
                    tracking: vec![self.tracking_group],
                    ..EntityTickBatch::default()
                }));
                return Ok(false);
            }
            group.update_unwatched(world);
        }
        if !current() {
            // Retry only the block entities so tracking updates aren't sent twice.
            self.pending = Some(Box::default());
            return Ok(false);
        }
        let chunks = work.regions.block_entity_chunks(world, &work.entities);
        let route = context.route();
        let positions = chunks.by_route.get(&route);
        let ring = work.ring.get(&route);
        if positions.is_some() || ring.is_some() {
            world.tick_block_entities_in(
                &work.entities.active_chunks,
                positions
                    .into_iter()
                    .flatten()
                    .filter(|&&pos| work.entities.active_chunks.includes(pos))
                    .chain(ring.into_iter().flatten()),
            );
        }
        work.regions
            .order_spawns(world, &work.entities, &[context.route()]);
        Ok(true)
    }

    pub(super) fn into_pending_batch(self, work: &TickWork) -> EntityTickBatch {
        match self.pending {
            Some(batch) => *batch,
            None => EntityTickBatch {
                entities: work.regions.groups[self.entity_group].indices.clone(),
                tracking: vec![self.tracking_group],
                ..EntityTickBatch::default()
            },
        }
    }
}

impl EntityTickBatch {
    /// Movement can bring viewers from another region into range.
    fn track_local(&self, world: &World, work: &TickWork, context: &RegionContext) -> bool {
        let (tracked, known) = match self.tracking.as_slice() {
            [] if self.players.is_empty() => return true,
            [] => (&[][..], None),
            [index] => {
                let region = &work.tracking.regions[*index];
                (
                    region.entities.as_slice(),
                    Some((work.tracking.revision, region.scheduler.route())),
                )
            }
            _ => return false,
        };
        let Some(routes) = TrackingBatch::routes_for(world, &self.players, tracked, known) else {
            return false;
        };
        if routes.iter().any(|&route| !context.contains_route(route)) {
            return false;
        }
        TrackingBatch::apply_in_region(
            world,
            &self.players,
            tracked,
            work.entities.active_chunks.deferred.is_some(),
        );
        true
    }

    fn tracking_batch(&self, work: &TickWork) -> TrackingBatch {
        TrackingBatch {
            partial: work.entities.active_chunks.deferred.is_some(),
            players: self.players.clone(),
            entities: self
                .tracking
                .iter()
                .flat_map(|&index| work.tracking.regions[index].entities.iter().cloned())
                .collect(),
        }
    }

    // ASYNC: Movement, passengers and viewers can change which regions the next phase needs.
    pub(super) async fn finish(
        mut self,
        world: Arc<World>,
        work: Arc<TickWork>,
        routes: &[RegionRoute],
    ) -> TickResult {
        if !self.entities.is_empty() {
            world
                .publish_tick_members(&work.entities, &self.entities)
                .await?;
            world
                .run_entity_phase(
                    &work.entities,
                    &work.server,
                    std::mem::take(&mut self.entities),
                    EntityPhase::Tick,
                )
                .await?;
        }
        work.regions.order_spawns(&world, &work.entities, routes);
        if !self.tracking.is_empty() || !self.players.is_empty() {
            world
                .apply_tracking_batches(vec![self.tracking_batch(&work)])
                .await?;
        }
        // Entity ticks can add or remove block entities.
        if world.block_entities.is_empty() {
            return Ok(());
        }
        let grouped = work.regions.block_entity_chunks(&world, &work.entities);
        let chunks = routes
            .iter()
            .filter_map(|route| grouped.by_route.get(route))
            .flatten()
            .copied()
            .filter(|&pos| work.entities.active_chunks.includes(pos))
            .chain(
                routes
                    .iter()
                    .filter_map(|route| work.ring.get(route))
                    .flatten()
                    .copied(),
            )
            .collect();
        world
            .run_block_entity_batches(
                work.entities.active_chunks.clone(),
                grouped.loaded.clone(),
                chunks,
            )
            .await?;
        Ok(())
    }
}

impl TickWork {
    pub(super) async fn run(
        self: Arc<Self>,
        world: Arc<World>,
        turns: Arc<[Turn]>,
        local: Vec<(usize, LocalEntityTicks)>,
        shared: Vec<(usize, EntityTickBatch)>,
    ) -> TickResult {
        let work = self.clone();
        let weights = self.clone();
        let local_ticks = run_local(
            &world,
            &turns,
            local,
            move |turn| turn.weight(&weights),
            move |world, turn, route| turn.try_run(world, &work, route),
            |index, turn| {
                turn.into_pending_batch(&self).finish(
                    world.clone(),
                    self.clone(),
                    &turns[index].routes,
                )
            },
        );
        let shared_ticks = self.finish_groups(&world, &turns, shared);
        let (local_result, shared_result) = futures::join!(local_ticks, shared_ticks);
        if local_result.is_err() || shared_result.is_err() {
            // A failed turn may already have spawned entities.
            self.entities.order_spawns(&world, |_| true);
        }
        turn_result([local_result, shared_result])
    }

    async fn finish_groups(
        self: &Arc<Self>,
        world: &Arc<World>,
        turns: &[Turn],
        jobs: Vec<(usize, EntityTickBatch)>,
    ) -> TickResult {
        let results =
            futures::future::join_all(jobs.into_iter().map(|(index, batch)| async move {
                batch
                    .finish(world.clone(), self.clone(), &turns[index].routes)
                    .await?;
                turns[index].complete();
                Ok::<_, RegionAccessError>(())
            }))
            .await;
        turn_result(results)
    }
}
