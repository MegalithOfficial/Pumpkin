use crate::{HostContext, HostResult};
use pumpkin_core::{
    server::Server,
    world::bossbar::{Bossbar, BossbarColor, BossbarDivisions, BossbarFlags},
};
use pumpkin_macros::api;
use std::sync::{Arc, Mutex, Weak};
use uuid::Uuid;

pub const API_SINCE: &str = "0.1.0";

#[api(resource = "player")]
pub type Player = crate::players::Player;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;

/// Fill color of the bar.
#[api]
#[derive(Clone, Copy)]
pub enum BossBarColor {
    Pink,
    Blue,
    Red,
    Green,
    Yellow,
    Purple,
    White,
}

/// Number of segments shown over the fill.
#[api]
#[derive(Clone, Copy)]
#[expect(
    non_camel_case_types,
    reason = "Keep the numeric segment separate in the released WIT case names"
)]
pub enum BossBarDivision {
    NoDivision,
    Notches_6,
    Notches_10,
    Notches_12,
    Notches_20,
}

/// Client effects active while this bar is visible.
#[api]
#[derive(Clone, Copy)]
pub struct BossBarMetadata {
    pub darken_sky: bool,
    pub dragon_bar: bool,
    pub create_fog: bool,
}

type Viewer = Weak<pumpkin_core::entity::player::Player>;

struct State {
    bar: Bossbar,
    viewers: Vec<Viewer>,
}

pub struct SharedBar {
    server: Weak<Server>,
    state: tokio::sync::Mutex<State>,
    // Serialize mutation and delivery, but release state before packet observers run.
    sends: Mutex<()>,
}

impl SharedBar {
    fn online(&self, viewers: Vec<Viewer>) -> impl Iterator<Item = Player> {
        let server = self.server.upgrade();
        viewers.into_iter().filter_map(move |viewer| {
            let player = viewer.upgrade()?;
            let current = server.as_ref()?.get_player_by_uuid(player.gameprofile.id)?;
            Arc::ptr_eq(&current, &player).then_some(player)
        })
    }

    fn sending(&self) -> std::sync::MutexGuard<'_, ()> {
        self.sends
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn clear(&self, id: Uuid, viewers: Vec<Viewer>) {
        for player in self.online(viewers) {
            player.remove_bossbar(id);
        }
    }
}

impl Drop for SharedBar {
    fn drop(&mut self) {
        // Final release also covers a guest unloading without dropping its handles.
        let state = self.state.get_mut();
        let id = state.bar.uuid;
        let viewers = std::mem::take(&mut state.viewers);
        self.clear(id, viewers);
    }
}

#[repr(transparent)]
#[derive(ref_cast::RefCast)]
pub struct BossBar(pub Arc<SharedBar>);

#[api(resource = "boss-bar", mapped)]
impl BossBar {
    /// Creates an empty bar and takes ownership of its title. Dropping the bar hides it.
    #[api(constructor)]
    pub fn new(
        ctx: &HostContext<'_>,
        title: TextComponent,
        color: BossBarColor,
        division: BossBarDivision,
    ) -> HostResult<Self> {
        let mut bar = Bossbar::new(title);
        bar.color = from_color(color);
        bar.division = from_division(division);
        Ok(Self(Arc::new(SharedBar {
            server: Arc::downgrade(ctx.require_server()?),
            state: tokio::sync::Mutex::new(State {
                bar,
                viewers: Vec::new(),
            }),
            sends: Mutex::new(()),
        })))
    }

    fn update<T>(&self, mutate: impl FnOnce(&mut Bossbar) -> T, send: impl Fn(&Player, &Uuid, &T)) {
        let _guard = self.0.sending();
        let (id, viewers, value) = {
            let mut state = self.0.state.blocking_lock();
            let value = mutate(&mut state.bar);
            (state.bar.uuid, state.viewers.clone(), value)
        };
        for player in self.0.online(viewers) {
            send(&player, &id, &value);
        }
    }

    /// Returns an independent copy of the current title.
    pub async fn get_title(&self) -> TextComponent {
        self.0.state.lock().await.bar.title.clone()
    }

    /// Replaces the title and takes ownership of the new text.
    #[api(blocking)]
    pub fn set_title(&self, title: TextComponent) {
        self.update(
            |bar| {
                bar.title = title.clone();
                title
            },
            |player, id, title| player.update_bossbar_title(id, title.clone()),
        );
    }

    /// Returns the current fill fraction.
    pub async fn get_health(&self) -> f32 {
        self.0.state.lock().await.bar.health
    }

    /// Sets the fill fraction from zero (empty) to one (full).
    #[api(blocking)]
    pub fn set_health(&self, health: f32) {
        self.update(
            |bar| bar.health = health,
            |player, id, ()| player.update_bossbar_health(id, health),
        );
    }

    /// Returns the bar's fill color.
    pub async fn get_color(&self) -> BossBarColor {
        to_color(self.0.state.lock().await.bar.color)
    }

    /// Changes the color without altering the divisions.
    #[api(blocking)]
    pub fn set_color(&self, color: BossBarColor) {
        let color = from_color(color);
        self.update(
            |bar| {
                bar.color = color;
                bar.division
            },
            |player, id, division| player.update_bossbar_style(id, color, *division),
        );
    }

    /// Returns the current segmentation.
    pub async fn get_division(&self) -> BossBarDivision {
        to_division(self.0.state.lock().await.bar.division)
    }

    /// Changes the divisions without altering the color.
    #[api(blocking)]
    pub fn set_division(&self, division: BossBarDivision) {
        let division = from_division(division);
        self.update(
            |bar| {
                bar.division = division;
                bar.color
            },
            |player, id, color| player.update_bossbar_style(id, *color, division),
        );
    }

    /// Returns the active client effects.
    pub async fn get_metadata(&self) -> BossBarMetadata {
        to_metadata(self.0.state.lock().await.bar.flags)
    }

    /// Replaces all client effect flags.
    #[api(blocking)]
    pub fn set_metadata(&self, metadata: BossBarMetadata) {
        let flags = from_metadata(metadata);
        self.update(
            |bar| bar.flags = flags,
            |player, id, ()| player.update_bossbar_flags(id, flags),
        );
    }

    /// Shows this bar once per player. The caller keeps the player handle.
    #[api(blocking)]
    pub fn show_to(&self, player: &Player) {
        let _guard = self.0.sending();
        if !self
            .0
            .server
            .upgrade()
            .and_then(|s| s.get_player_by_uuid(player.gameprofile.id))
            .is_some_and(|live| Arc::ptr_eq(&live, player))
        {
            return;
        }
        let bar = {
            let mut state = self.0.state.blocking_lock();
            // Reconnecting with the same UUID creates a new client-side bar.
            let viewer = Arc::downgrade(player);
            state
                .viewers
                .retain(|existing| existing.strong_count() != 0);
            if state
                .viewers
                .iter()
                .any(|existing| existing.ptr_eq(&viewer))
            {
                return;
            }
            state.viewers.push(viewer);
            state.bar.clone()
        };
        player.send_bossbar(&bar);
    }

    /// Hides the bar if visible. The caller keeps the player handle.
    #[api(blocking)]
    pub fn hide_from(&self, player: &Player) {
        let _guard = self.0.sending();
        let id = {
            let mut state = self.0.state.blocking_lock();
            let Some(index) = state
                .viewers
                .iter()
                .position(|viewer| std::ptr::eq(viewer.as_ptr(), Arc::as_ptr(player)))
            else {
                return;
            };
            state.viewers.remove(index);
            state.bar.uuid
        };
        player.remove_bossbar(id);
    }

    /// Returns new handles for viewers who are still online.
    pub async fn get_players(&self) -> Vec<Player> {
        let viewers = self.0.state.lock().await.viewers.clone();
        self.0.online(viewers).collect()
    }

    /// Hides the bar for everyone. The handle can be reused.
    #[api(blocking)]
    pub fn remove_all(&self) {
        let _guard = self.0.sending();
        let (id, viewers) = {
            let mut state = self.0.state.blocking_lock();
            (state.bar.uuid, std::mem::take(&mut state.viewers))
        };
        self.0.clear(id, viewers);
    }
}
const fn to_color(color: BossbarColor) -> BossBarColor {
    match color {
        BossbarColor::Pink => BossBarColor::Pink,
        BossbarColor::Blue => BossBarColor::Blue,
        BossbarColor::Red => BossBarColor::Red,
        BossbarColor::Green => BossBarColor::Green,
        BossbarColor::Yellow => BossBarColor::Yellow,
        BossbarColor::Purple => BossBarColor::Purple,
        BossbarColor::White => BossBarColor::White,
    }
}

const fn from_color(color: BossBarColor) -> BossbarColor {
    match color {
        BossBarColor::Pink => BossbarColor::Pink,
        BossBarColor::Blue => BossbarColor::Blue,
        BossBarColor::Red => BossbarColor::Red,
        BossBarColor::Green => BossbarColor::Green,
        BossBarColor::Yellow => BossbarColor::Yellow,
        BossBarColor::Purple => BossbarColor::Purple,
        BossBarColor::White => BossbarColor::White,
    }
}

const fn to_division(division: BossbarDivisions) -> BossBarDivision {
    match division {
        BossbarDivisions::NoDivision => BossBarDivision::NoDivision,
        BossbarDivisions::Notches6 => BossBarDivision::Notches_6,
        BossbarDivisions::Notches10 => BossBarDivision::Notches_10,
        BossbarDivisions::Notches12 => BossBarDivision::Notches_12,
        BossbarDivisions::Notches20 => BossBarDivision::Notches_20,
    }
}

const fn from_division(division: BossBarDivision) -> BossbarDivisions {
    match division {
        BossBarDivision::NoDivision => BossbarDivisions::NoDivision,
        BossBarDivision::Notches_6 => BossbarDivisions::Notches6,
        BossBarDivision::Notches_10 => BossbarDivisions::Notches10,
        BossBarDivision::Notches_12 => BossbarDivisions::Notches12,
        BossBarDivision::Notches_20 => BossbarDivisions::Notches20,
    }
}

const fn to_metadata(flags: BossbarFlags) -> BossBarMetadata {
    BossBarMetadata {
        darken_sky: flags.contains(BossbarFlags::DARKEN_SKY),
        dragon_bar: flags.contains(BossbarFlags::DRAGON_BAR),
        create_fog: flags.contains(BossbarFlags::CREATE_FOG),
    }
}

fn from_metadata(metadata: BossBarMetadata) -> BossbarFlags {
    let mut f = BossbarFlags::empty();
    if metadata.darken_sky {
        f |= BossbarFlags::DARKEN_SKY;
    }
    if metadata.dragon_bar {
        f |= BossbarFlags::DRAGON_BAR;
    }
    if metadata.create_fog {
        f |= BossbarFlags::CREATE_FOG;
    }
    f
}
