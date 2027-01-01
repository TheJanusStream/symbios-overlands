//! How much of the world is drawn, and drawing less of it by itself on a
//! machine that cannot keep up (#2073).
//!
//! The Settings window holds what the person asked for: how far the ground
//! cover reaches, how much grass grows, whether the sun throws shadows. On a
//! machine too slow for that the world stuttered for ever, and the way out was
//! a slider most people never find. So the frames are watched, and where half
//! of them stay slow the picture goes a [`Step`] down: a cap on those settings,
//! never a change of them.
//!
//! Three rules keep it from being a nuisance:
//!
//! - **It only goes down.** Up again is a guess that the machine has become
//!   faster, and a wrong one is a world that swells and shrinks for ever. A
//!   journey to another world is the one time it is worth asking anew, because
//!   that is another world to draw: it starts there one step up.
//! - **It says so, once**, and where to turn it off.
//! - **What is not the world's doing does not count** ([`Watch::see`]): a world
//!   still being built, a window nobody looks at, one long pause.
//!
//! Everything that draws at a setting reads it through [`Drawn`]. How much fur
//! an animal wears is no setting, only a step's ([`Step::fur`]). The render
//! tool and the agent client never watch their frames, so they draw what the
//! settings say.

use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_symbios_avatar::{FurLod, FurStep};

use crate::config::detail as cfg;
use crate::diagnostics::{MetricsRegistry, names};
use crate::grass::GrassQuality;
use crate::notify::{ToastKind, Toasts};
use crate::state::{AppState, CurrentRoomDid, LocalSettings, TravelingTo};
use crate::world_builder::WorldCompiled;

/// Whether the sun throws shadows, and how far from the player.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum SunShadows {
    Off,
    /// To [`crate::config::lighting::NEAR_SHADOWS_PAST_FOCUS`] past the player.
    Near,
    /// As far as the fog lets anyone see them.
    #[default]
    Far,
}

impl SunShadows {
    /// Every setting, in the settings window's order.
    pub const ALL: [Self; 3] = [Self::Off, Self::Near, Self::Far];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Near => "Near",
            Self::Far => "Far",
        }
    }
}

/// How far down the picture has gone, by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// What the settings say.
    #[default]
    Full,
    Light,
    Lean,
}

impl Step {
    fn down(self) -> Self {
        match self {
            Self::Full => Self::Light,
            Self::Light | Self::Lean => Self::Lean,
        }
    }

    fn up(self) -> Self {
        match self {
            Self::Full | Self::Light => Self::Full,
            Self::Lean => Self::Light,
        }
    }

    /// The most this step draws: grass, metres of ground cover, shadows.
    fn cap(self) -> Option<(GrassQuality, f32, SunShadows)> {
        match self {
            Self::Full => None,
            Self::Light => Some((GrassQuality::Low, cfg::LIGHT_COVER_M, SunShadows::Near)),
            Self::Lean => Some((GrassQuality::Off, cfg::LEAN_COVER_M, SunShadows::Off)),
        }
    }

    /// The fur the animals wear at this step.
    fn fur(self) -> FurLod {
        let (steps, budget) = match self {
            Self::Full => cfg::FUR,
            Self::Light => cfg::LIGHT_FUR,
            Self::Lean => cfg::LEAN_FUR,
        };
        let steps = steps
            .iter()
            .map(|&(until, layers)| FurStep { until, layers })
            .collect();
        FurLod { steps, budget }
    }
}

/// How far the picture has gone down. Only the game has one.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Eased(pub Step);

/// What is drawn: the person's settings under the cap of the present step.
#[derive(SystemParam)]
pub(crate) struct Drawn<'w> {
    settings: Option<Res<'w, LocalSettings>>,
    eased: Option<Res<'w, Eased>>,
}

impl Drawn<'_> {
    /// The step in force: none down where the person refused them.
    fn step(&self) -> Step {
        let eases = self.settings.as_ref().is_none_or(|s| s.ease_off);
        self.eased
            .as_ref()
            .filter(|_| eases)
            .map_or(Step::Full, |eased| eased.0)
    }

    fn cap(&self) -> Option<(GrassQuality, f32, SunShadows)> {
        self.step().cap()
    }

    /// Whether the world is drawn once more, to be seen in the water (#2161).
    pub(crate) fn water_mirrors(&self) -> bool {
        self.step() == Step::Full
            && self
                .settings
                .as_ref()
                .map_or(LocalSettings::WATER_MIRRORS, |s| s.water_mirrors())
    }

    /// The share of their steps the clouds are walked through in (#2164).
    pub(crate) fn cloud_steps(&self) -> f32 {
        match self.step() {
            Step::Full => 1.0,
            Step::Light => cfg::LIGHT_CLOUDS,
            Step::Lean => cfg::LEAN_CLOUDS,
        }
    }

    pub(crate) fn grass(&self) -> GrassQuality {
        let asked = self
            .settings
            .as_ref()
            .map_or_else(GrassQuality::default, |s| GrassQuality::of(s));
        self.cap().map_or(asked, |(most, ..)| asked.min(most))
    }

    pub(crate) fn ground_cover_m(&self) -> f32 {
        let asked = self
            .settings
            .as_ref()
            .map_or(crate::config::draw_distance::DEFAULT_M, |s| {
                s.ground_cover_draw_distance_m
            });
        self.cap().map_or(asked, |(_, most, _)| asked.min(most))
    }

    /// How far off a tree is drawn in full, as a multiple of the usual
    /// distance (#2168).
    pub(crate) fn full_detail(&self) -> f32 {
        use crate::config::draw_distance::{FULL_DETAIL_MAX, FULL_DETAIL_MIN};
        sane(
            self.settings.as_ref().map(|s| s.full_detail),
            1.0,
            FULL_DETAIL_MIN..=FULL_DETAIL_MAX,
        )
    }

    /// How softly a level of detail changes into the next (#2168).
    pub(crate) fn softness(&self) -> f32 {
        use crate::config::draw_distance::{SOFTEST, SOFTNESS};
        sane(
            self.settings.as_ref().map(|s| s.detail_softness),
            SOFTNESS,
            0.0..=SOFTEST,
        )
    }

    pub(crate) fn shadows(&self) -> SunShadows {
        let asked = self
            .settings
            .as_ref()
            .map_or_else(SunShadows::default, |s| s.sun_shadows);
        self.cap().map_or(asked, |(.., most)| asked.min(most))
    }
}

/// What a prefs file asks for, held to what a slider can, or `usual` where it
/// asks for nothing that is a number.
fn sane(asked: Option<f32>, usual: f32, ends: std::ops::RangeInclusive<f32>) -> f32 {
    asked
        .filter(|asked| asked.is_finite())
        .map_or(usual, |asked| asked.clamp(*ends.start(), *ends.end()))
}

/// The frames since the last judgement.
#[derive(Resource, Default, Debug)]
struct Watch {
    seen: Duration,
    frames: u32,
    slow: u32,
    /// How much longer to look away: a world has just been arrived in, or the
    /// picture has just gone a step down.
    settling: Duration,
}

impl Watch {
    fn settle(&mut self) {
        *self = Self {
            settling: cfg::SETTLE,
            ..default()
        };
    }

    /// One frame that took `took`. True when the frames of a whole
    /// [`cfg::WINDOW`] are in and more than half of them were slow.
    ///
    /// Half, so that one stutter in a smooth stretch is no reason; and a frame
    /// longer than [`cfg::PAUSE`] is not a slow frame at all but a window that
    /// was covered, a laptop that slept, a page in the background.
    fn see(&mut self, took: Duration) -> bool {
        if took > cfg::PAUSE {
            return false;
        }
        if self.settling > Duration::ZERO {
            self.settling = self.settling.saturating_sub(took);
            return false;
        }
        self.seen += took;
        self.frames += 1;
        self.slow += u32::from(took > cfg::SLOW);
        if self.seen < cfg::WINDOW {
            return false;
        }
        let slow = self.slow * 2 > self.frames;
        *self = default();
        slow
    }
}

/// The region seen through an opening, the one it is seen from, and what the
/// graphics card has to say to it.
type Seeing<'w> = (
    Option<ResMut<'w, crate::crossing::see_through::SeeThrough>>,
    Option<Res<'w, CurrentRoomDid>>,
    Option<Res<'w, MetricsRegistry>>,
);

/// Whether the graphics card has been behind for some seconds on end: every one
/// of the last readings, one a second, says so. Only the WebGL2 build takes
/// any (`crate::frames_waiting`).
fn card_is_behind(metrics: &MetricsRegistry) -> bool {
    metrics
        .gauge(names::RUNTIME_FRAMES_WAITING)
        .filter(|waiting| waiting.len() >= cfg::BEHIND_SECS)
        .is_some_and(|waiting| {
            waiting
                .iter()
                .skip(waiting.len() - cfg::BEHIND_SECS)
                .all(|frames| frames >= cfg::FRAMES_BEHIND)
        })
}

/// Watch the frames, and go a step down when they stay slow.
fn ease_off(
    time: Res<Time<Real>>,
    settings: Res<LocalSettings>,
    (built, traveling, (mut seeing, here, metrics)): (
        Option<Res<WorldCompiled>>,
        Option<Res<TravelingTo>>,
        Seeing,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    mut watch: ResMut<Watch>,
    mut eased: ResMut<Eased>,
    mut toasts: ResMut<Toasts>,
) {
    if !settings.ease_off || built.is_none() || traveling.is_some() {
        watch.settle();
        return;
    }
    // The region behind an opening is being built (#2102): that passes.
    if seeing.as_ref().is_some_and(|seeing| seeing.is_building()) {
        watch.settle();
        return;
    }
    // What waits for the card stays in the page's memory (#2111), whether the
    // frames are slow for it or not, and whoever keeps the card busy.
    if metrics.is_some_and(|metrics| card_is_behind(&metrics))
        && let Some((seeing, here)) = seeing.as_mut().zip(here.as_ref())
        && seeing.draw_less(&here.0)
    {
        info!("The graphics card is behind: what is seen through an opening is a picture now");
        watch.settle();
        return;
    }
    // The desktop may hand a window behind others fewer frames.
    if !windows.iter().any(|window| window.focused) {
        return;
    }
    if !watch.see(time.delta()) || eased.0 == Step::Lean {
        return;
    }
    // The region seen through an opening goes first (#2102): it is drawn on
    // top of everything else.
    if let Some((mut seeing, here)) = seeing.zip(here)
        && seeing.draw_less(&here.0)
    {
        watch.settle();
        return;
    }
    if eased.0 == Step::Full {
        toasts.push(
            ToastKind::Info,
            "This world is a lot to draw here, so shadows, grass and small plants end nearer now. \
             Settings has the choice.",
            time.elapsed_secs_f64(),
        );
    }
    eased.0 = eased.0.down();
    info!(
        "The frames are slow: the picture goes down to {:?}",
        eased.0
    );
    watch.settle();
}

/// Another world is another thing to draw: ask again, from one step up.
fn arrive(
    room: Option<Res<CurrentRoomDid>>,
    mut last: Local<Option<String>>,
    mut watch: ResMut<Watch>,
    mut eased: ResMut<Eased>,
) {
    let Some(room) = room.filter(|room| room.is_changed()) else {
        return;
    };
    if last.as_deref() == Some(room.0.as_str()) {
        return;
    }
    if last.replace(room.0.clone()).is_some() {
        let up = eased.0.up();
        eased.set_if_neq(Eased(up));
    }
    watch.settle();
}

/// The sun throws shadows or does not. How far is
/// [`crate::shadow_reach`]'s.
fn switch_sun_shadows(
    drawn: Drawn,
    mut suns: Query<&mut DirectionalLight, Without<crate::crossing::see_through::Elsewhere>>,
) {
    let wanted = drawn.shadows() != SunShadows::Off;
    for mut sun in &mut suns {
        if sun.shadow_maps_enabled != wanted {
            sun.shadow_maps_enabled = wanted;
        }
    }
}

/// Gives the animals the fur of the step in force. Every one of them is
/// dressed anew for it, so it is written only when the step is another.
fn thin_the_fur(drawn: Drawn, mut worn: Local<Option<Step>>, fur: Option<ResMut<FurLod>>) {
    let step = drawn.step();
    if let Some(mut fur) = fur
        && worn.replace(step) != Some(step)
    {
        fur.set_if_neq(step.fur());
    }
}

/// The game's own: the render tool and the agent draw what they are asked.
pub struct DetailPlugin;

impl Plugin for DetailPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Eased>()
            .init_resource::<Watch>()
            .add_systems(
                Update,
                (
                    (arrive, ease_off)
                        .chain()
                        .run_if(in_state(AppState::InGame)),
                    (switch_sun_shadows, thin_the_fur),
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    fn frames(watch: &mut Watch, ms: u64, seconds: u64) -> usize {
        (0..seconds * 1000 / ms)
            .filter(|_| watch.see(Duration::from_millis(ms)))
            .count()
    }

    #[test]
    fn slow_frames_that_last_are_a_reason_and_nothing_else_is() {
        // 60 a second, and 30: fast enough, for ever.
        assert_eq!(frames(&mut Watch::default(), 16, 120), 0);
        assert_eq!(frames(&mut Watch::default(), 33, 120), 0);
        // 15 a second: once the window is full.
        let mut watch = Watch::default();
        assert_eq!(frames(&mut watch, 66, 4), 0, "not before five seconds");
        assert_eq!(frames(&mut watch, 66, 2), 1);
        // Smooth, with a stutter every second.
        let mut watch = Watch::default();
        for _ in 0..60 {
            assert_eq!(frames(&mut watch, 16, 1), 0);
            assert!(!watch.see(Duration::from_millis(400)));
        }
        // A page in the background is handed one frame a second.
        let mut watch = Watch::default();
        for _ in 0..100 {
            assert!(!watch.see(Duration::from_millis(1001)));
        }
    }

    #[test]
    fn a_world_just_arrived_in_is_given_time() {
        let mut watch = Watch::default();
        watch.settle();
        let settling = cfg::SETTLE.as_secs();
        assert_eq!(frames(&mut watch, 66, settling), 0);
        assert_eq!(frames(&mut watch, 66, 4), 0);
        assert_eq!(frames(&mut watch, 66, 3), 1);
    }

    /// One heavy second is no reason, and a card that never says anything is
    /// none.
    #[test]
    fn a_card_that_stays_behind_is_told_from_one_that_was() {
        let behind = |readings: &[f64]| {
            let mut metrics = MetricsRegistry::default();
            for &waiting in readings {
                metrics.observe_gauge(names::RUNTIME_FRAMES_WAITING, waiting);
            }
            card_is_behind(&metrics)
        };
        assert!(!behind(&[]));
        assert!(!behind(&[9.0, 9.0]), "not yet");
        assert!(!behind(&[9.0, 9.0, 9.0, 2.0]), "over again");
        assert!(!behind(&[9.0, 4.0, 9.0]));
        assert!(behind(&[1.0, 5.0, 6.0, 5.0]));
    }

    fn drawn(settings: LocalSettings, step: Option<Step>) -> (GrassQuality, f32, SunShadows) {
        let mut world = World::new();
        world.insert_resource(settings);
        if let Some(step) = step {
            world.insert_resource(Eased(step));
        }
        world
            .run_system_once(|drawn: Drawn| {
                (drawn.grass(), drawn.ground_cover_m(), drawn.shadows())
            })
            .expect("the settings are there")
    }

    /// A step caps the settings: it never draws more than the person asked
    /// for, and never at all where they said no.
    #[test]
    fn a_step_is_a_cap_on_the_settings_and_can_be_refused() {
        let rich = LocalSettings {
            grass_quality: Some(GrassQuality::High),
            ground_cover_draw_distance_m: 300.0,
            ..default()
        };
        let full = (GrassQuality::High, 300.0, SunShadows::Far);
        assert_eq!(drawn(rich.clone(), None), full);
        assert_eq!(drawn(rich.clone(), Some(Step::Full)), full);
        assert_eq!(
            drawn(rich.clone(), Some(Step::Light)),
            (GrassQuality::Low, cfg::LIGHT_COVER_M, SunShadows::Near)
        );
        assert_eq!(
            drawn(rich.clone(), Some(Step::Lean)),
            (GrassQuality::Off, cfg::LEAN_COVER_M, SunShadows::Off)
        );
        let refused = LocalSettings {
            ease_off: false,
            ..rich
        };
        assert_eq!(drawn(refused, Some(Step::Lean)), full);
        let spare = LocalSettings {
            grass_quality: Some(GrassQuality::Off),
            ground_cover_draw_distance_m: 50.0,
            sun_shadows: SunShadows::Off,
            ..default()
        };
        assert_eq!(
            drawn(spare, Some(Step::Light)),
            (GrassQuality::Off, 50.0, SunShadows::Off)
        );
    }

    /// Fur goes with the steps, comes back when they are refused, and is left
    /// alone in between: a write would dress every animal anew.
    #[test]
    fn the_fur_thins_with_the_steps() {
        #[derive(Resource, Default)]
        struct Written(usize);

        let mut app = App::new();
        app.init_resource::<LocalSettings>()
            .init_resource::<Eased>()
            .init_resource::<Written>()
            .insert_resource(FurLod {
                steps: Vec::new(),
                budget: 0,
            })
            .add_systems(
                Update,
                (
                    thin_the_fur,
                    |fur: Res<FurLod>, mut written: ResMut<Written>| {
                        written.0 += usize::from(fur.is_changed());
                    },
                )
                    .chain(),
            );
        let layers = |app: &mut App| {
            app.update();
            app.update();
            app.world().resource::<FurLod>().clone()
        };
        assert_eq!(layers(&mut app), Step::Full.fur());
        app.world_mut().resource_mut::<Eased>().0 = Step::Lean;
        assert_eq!(layers(&mut app), Step::Lean.fur());
        assert_eq!(app.world().resource::<Written>().0, 2);
        app.world_mut().resource_mut::<LocalSettings>().ease_off = false;
        assert_eq!(layers(&mut app), Step::Full.fur());

        // Each step is less than the one before it, and steps end further and
        // further off, with fewer and fewer layers.
        let steps = [Step::Full, Step::Light, Step::Lean].map(Step::fur);
        assert!(steps.is_sorted_by(|a, b| a.budget > b.budget));
        for fur in &steps {
            assert!(fur.steps.is_sorted_by(|a, b| a.until < b.until));
            assert!(fur.steps.is_sorted_by(|a, b| a.layers > b.layers));
        }
    }

    /// Down in a slow world, one step up in the next, and no further.
    #[test]
    fn another_world_is_asked_about_anew() {
        let mut app = App::new();
        app.init_resource::<Watch>()
            .insert_resource(Eased(Step::Lean))
            .insert_resource(CurrentRoomDid("did:plc:one".into()))
            .add_systems(Update, arrive);
        app.update();
        assert_eq!(app.world().resource::<Eased>().0, Step::Lean);
        app.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:two".into();
        app.update();
        assert_eq!(app.world().resource::<Eased>().0, Step::Light);
        app.update();
        assert_eq!(app.world().resource::<Eased>().0, Step::Light);
    }
}
