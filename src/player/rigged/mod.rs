//! Rigged-body spawn and procedural locomotion (#1057, epic #1054; clips
//! removed under #1067, the overlands half of symbios-avatar epic #237).
//!
//! The generator half of an avatar spawns through the room compiler
//! ([`super::visuals`]); this module is the other half: a
//! [`crate::pds::AvatarBody::Rigged`] body whose references resolved becomes
//! a skinned `symbios-avatar` build under the same physics chassis. The
//! physics root is untouched - locomotion presets, colliders and controllers
//! stay exactly what the record's `locomotion` half says - and the skinned
//! body hangs off one offset child the way generator visuals do.
//!
//! Three systems, in the sibling crate's own frame order
//! ([`bevy_symbios_avatar::AvatarSystems`]):
//!
//!   - [`kick_rigged_builds`] notices a chassis whose resolved engine record
//!     differs from what is built and starts an [`symbios_avatar::Avatar::build`] on the
//!     compute pool. One build in flight per chassis, compared **by value**:
//!     a task whose target is stale lands, is stamped, and the next frame's
//!     comparison kicks the newer record - the same latest-wins discipline
//!     the record editor uses, and the guard #1061 needs on wasm, where a
//!     dropped task does not cancel. (Until #1061 routes this through
//!     gen-worker, the wasm "pool" is the main thread and a build stalls the
//!     frame; builds only fire on record changes, so the stall is per-edit,
//!     not per-frame.)
//!   - [`land_rigged_builds`] swaps the finished body in under a
//!     [`RiggedRoot`] child offset so the engine's ground plane (y = 0, feet)
//!     sits at the chassis collider's bottom
//!     ([`crate::interaction::locomotion::locomotion_total_height`] / 2 below
//!     its centre) - the same convention generator visuals are authored to.
//!   - [`fill_rigged_drive`] tells every built body what its chassis is
//!     actually doing - where it is, how fast, which way it faces, whether
//!     the water it stands in is deep enough to swim in, whether an editor
//!     is holding it - and [`bevy_symbios_avatar::drive_avatar_bodies`]
//!     drives it from that: the gait on the speed axis when the chassis
//!     travels (one dimensionless speed decides stride, cadence, duty and
//!     the walk-run boundary - symbios-avatar #240, adopted under #1070),
//!     the idle when it stands (breath, sway, weight shift, fidgets and the
//!     glance they aim - engine #246), goal-space gestures over either
//!     (#1068), inertialized source switches, stance feet planted through
//!     the world foothold ledger on the local ground plane - or, for a beast
//!     resting on the terrain, on the terrain itself (#1833) - and
//!     engine-driven blinking. **The state machine behind all of that was
//!     this module's until #1171 moved it upstream**, where the sibling
//!     viewer now runs the same one; what is left here is the half only an
//!     application can answer, and [`motion`] is that fill.
//!
//! There is no clip library, no clip fetch and no play-rate arithmetic left
//! anywhere in this path (#1067): a generator needs no reference speed to
//! apologise to, so the anti-slide clamps went with the clips. The engine
//! keeps its baked archive as a dev-only comparison target (symbios-avatar
//! #249); overlands never ships or downloads it.
//!
//! The procedural [`super::gait`] layer never touches these bodies: it
//! animates [`crate::world_builder::AvatarVisualRoot`], which only the
//! generator spawn path inserts.

use bevy::prelude::*;

use crate::pds::avatar::EngineAvatarRecord;

/// Atlas side used while the record is still moving under an editor - the
/// sibling viewer's own draft rung.
///
/// It buys less than it used to. Measured over the 13 seeded survey bodies on
/// the published engine for the 0.9 take (#1358), native release: 811 ms here
/// against 1,059 ms at the full 1,024, a saving of about a quarter. The figures
/// this line used to carry (68 against 277) were #1061's and describe an engine
/// several hair releases ago; the expensive half of a body is now geometry,
/// which the atlas size does not touch. The rung stays because a quarter off
/// every keystroke of a slider drag is still worth having - and it is the rung
/// the item preview's picture of a person or a beast is built at
/// ([`crate::player::visuals::draft_atlas`], #1842).
pub(super) const DRAFT_ATLAS: u32 = 256;
/// The same for an animal of a species. Its coat is painted hair by hair, a
/// texel each, and its fur is cut by the locks they lie in: on a sheet of 256
/// they are as wide as leaves.
const FURRED_DRAFT_ATLAS: u32 = 512;

/// The atlas `body` is built at while its record is still moving.
pub(super) fn draft_atlas(body: &EngineAvatarRecord) -> u32 {
    match body.archetype {
        symbios_avatar::Archetype::Animal(_) => FURRED_DRAFT_ATLAS,
        _ => DRAFT_ATLAS,
    }
}
/// How long the record must be still before the full-atlas build is owed.
const SETTLE_SECS: f32 = 0.8;

/// How long the owner's own body may be building before the wait is worth a
/// word (#1255).
///
/// Above a native full-atlas build - 1,059 ms measured for the 0.9 take
/// (#1358), not the ~277 ms this line used to claim - and above the
/// gen-worker's own documented 130 ms to 1.0 s instantiation, so the ordinary
/// case stays silent; comfortably below the offload watchdog's 60 s, so a
/// worker that is never coming back is visible long before the diagnostics
/// log is the only place that knows. The margin over a native build is now
/// about 2.4x rather than 9x: still silent in the ordinary case, but the next
/// engine release that makes a body dearer should re-measure rather than
/// assume.
const SLOW_BUILD_ANNOUNCE_SECS: f64 = 2.5;

/// When the resolved record under this chassis last differed from the body
/// standing on it - the settle ladder's clock (#1059).
///
/// A component rather than the `Local<HashMap<Entity, f32>>` it used to be
/// (#1135). That map was insert-only: nothing pruned it when a chassis
/// despawned, so a session that met peers accumulated an entry per peer for
/// the life of the process. Hanging the timestamp on the chassis makes the
/// despawn the cleanup, which is the property the map could never have.
#[derive(Component)]
pub(super) struct RiggedSettle {
    changed_at: f32,
}

/// Latch marking a chassis as reconciled: the right record is standing, at
/// the full atlas, under a live root (#1135).
///
/// Its presence is what lets [`kick_rigged_builds`] skip the per-frame
/// `AvatarRecord` deep compare. Deliberately a latch and not a change tick -
/// see the gate's own comment for why a `Changed<>` gate would drop a record
/// edit that arrives while a build is in flight.
#[derive(Component)]
pub(super) struct RiggedSteady;

/// The engine record whose build is currently standing under this chassis,
/// and the atlas it was built at. Compared by value against the resolved
/// reference to decide rebuilds; a draft-atlas build owes a full one once
/// the record settles (#1059's editor ladder).
#[derive(Component)]
pub(super) struct RiggedApplied {
    pub(super) record: EngineAvatarRecord,
    atlas: u32,
    /// The hat its hair was grown to lie flat under: putting one on or taking
    /// it off is owed a build, though the record stays as it is.
    hat: Option<symbios_avatar::Hat>,
}

/// The last build dispatched for this chassis came back with no body
/// (#1255).
///
/// The engine returns a bare `None` - one documented cause, limbs
/// overlapping at a joint, and no reason value - so this marker is the whole
/// of what the app knows about the failure, and the whole of what any
/// surface can say about it.
///
/// Read together with [`RiggedApplied`], which is stamped with the record
/// that build was for: the pair means "the record recorded there is the one
/// that failed". That is what makes the claim self-invalidating - a record
/// edit makes the comparison in [`kick_rigged_builds`] false without
/// anything having to clear the marker, so the next build is kicked
/// normally and the owner's escape route is simply to move the slider back.
/// [`land_rigged_builds`] removes it on the next build that lands a body.
///
/// Public because the avatar editor queries it beside
/// [`LocalPlayer`](crate::state::LocalPlayer) to draw the banner it
/// implies, and `avatar_ui` is itself `pub`. It carries no reason string
/// for the same reason there is no toast text here: the words belong to
/// the surface, the fact belongs to the player.
#[derive(Component)]
pub struct RiggedBuildFailed;

/// A build in flight for this chassis. At most one exists at a time.
#[derive(Component)]
pub(super) struct RiggedBuild {
    target: EngineAvatarRecord,
    /// The atlas this build runs at, stamped onto [`RiggedApplied`] so the
    /// settle pass knows a draft still owes the full build.
    atlas: u32,
    /// The hat this build grows the hair for, stamped onto [`RiggedApplied`]
    /// with the atlas.
    hat: Option<symbios_avatar::Hat>,
    /// Vertical drop from chassis centre to the engine's ground plane,
    /// captured at kick time from the record's locomotion half.
    offset: f32,
    /// When the build was kicked, in seconds since app start (#1078): the
    /// land reports kick-to-land wall time, which is how long this chassis
    /// stands as a naked capsule.
    kicked_at: f64,
    /// The owner has already been told this build is taking a while
    /// (#1255). Lives here rather than in a `Local` so it dies with the
    /// build it describes: a retry is a new wait and gets to say so.
    announced: bool,
    task: bevy::tasks::Task<crate::offload::GenResult>,
}

/// The one child of the chassis the skinned body hangs off. Deliberately not
/// [`crate::world_builder::AvatarVisualRoot`], so the procedural gait layer
/// cannot see it.
#[derive(Component)]
pub struct RiggedRoot;

/// Where this body's chassis was on the last frame the fill saw it, and that
/// frame's delta, or `None` before the first.
///
/// **The delta is the one the NEXT displacement was travelled over** (#1323).
/// A remote peer's chassis is a bare transform the smoother writes in
/// `Update`, and the fill reads its `GlobalTransform`, which such a transform
/// only gets at `PostUpdate`'s propagation - so each frame the fill sees last
/// frame's playout, and the step from `last` to it was travelled over the
/// frame `last` was seen on, not over this one. Dividing by this frame's
/// delta read a steady walker at `v × previous / this`: twice its speed on
/// the frame after a dropped vsync frame, and over the engine's walk-run
/// transition after a 50–99 ms hitch. At a steady frame rate the two deltas
/// are the same number, so every instrument that marches a chassis at a fixed
/// step reads what it always read.
///
/// **Consumer state, and deliberately not [`bevy_symbios_avatar::Drive::at`]**
/// (#1171). A body whose motion arrives as positions rather than as a velocity
/// has its speed differenced from where it was, and
/// [`bevy_symbios_avatar::Drive::moved_to`] does exactly that off `at` - which
/// is the right shape for every frame except the first, where there is no
/// previous frame to difference against. `at` cannot say so: it always holds
/// something, and a body freshly installed would difference this frame's place
/// against the same instant's snapshot and call it a velocity. `None` is that
/// one frame, and it is also what keeps a peer arriving anywhere but the
/// origin from reading its first frame as a launch from (0, 0, 0).
///
/// Dropping it is not free even though the app cannot see it: the whole
/// instrument suite in this module's tests walks a body in from a standing
/// start, so a body that arrives already walking measures a different cycle -
/// worth 0.3 mm on the stop skid the first time this was tried.
#[derive(Component, Clone, Default)]
pub(super) struct RiggedTrail {
    last: Option<(Vec3, f32)>,
    /// The facing the driver was handed last frame, and the delta of the frame
    /// it was seen on (#1752): what a body looking out of its eyes turned by
    /// is read off it, over that delta for the reason `last` is.
    facing: Option<(f32, f32)>,
    /// The yaw a [`crate::player::FacingSet`] set the local body down at,
    /// and how long the fill has waited to see the body there (#1752,
    /// #1786): the word arrives before the chassis does, which its own easing
    /// carries to the new facing over up to two fixed steps, and none of
    /// those frames is a turn.
    landing: Option<crate::player::LandingWait>,
    /// How far the drawn body is raised above where its root hangs, metres
    /// (#1324): nonzero only for a swimmer afloat at the surface, whose
    /// crawl the engine lays prone about its standing hip height - see
    /// `motion::fill_rigged_drive`. Kept here so the root's own offset, which
    /// the water classification reads as the body's half-height, stays
    /// recoverable under it.
    lift: f32,
    /// Where a beast peer has stood still and for how many seconds (#1805,
    /// `motion::hold_still`), or `None` while it is on the move.
    still_at: Option<(Vec3, f32)>,
    /// The fill has hung this body from its record's collider rather than
    /// left it where its build put it (#1805, `motion::fill_rigged_drive`),
    /// so it owes one more hang when a person stops lying.
    rehung: bool,
    /// What the body was last cast as resting on, for one the physics does
    /// not simulate here (#1833, [`underfoot::RestCast`]): a peer standing
    /// still is not cast again every frame. And what it stands by, with how
    /// much of the terrain its ground still carries, for every body (#1835):
    /// a step the physics loses it does not snap its trunk level.
    rest: underfoot::Resting,
    /// What a winged body's flight handed the engine and how far it has got
    /// (#1877, [`aloft::Aloft`]): the hold of a landing until it settles, a
    /// takeoff's hand-on and a peer's words taken.
    aloft: aloft::Aloft,
}

/// Whether `rig` stands on the ground as it lies, and not on a level floor under
/// its chassis. Asked only of where a body stands (`underfoot`): a
/// beast on four legs, a dinosaur striding on two under a level trunk, an insect
/// and a spider, and a winged body a bat or a glider leads, stand on the
/// terrain's own ground, and a bird on two on the level floor as a person does
/// (the owner's decision on #1875). Whatever asks what KIND of body it is asks
/// [`crate::pds::avatar::RiggedKind::of_rig`], which this cannot answer: it
/// reads a bat as a beast and a bird as a person.
pub(super) fn follows_the_ground(rig: &symbios_avatar::Rig) -> bool {
    rig.ground_contacts().len() == 4 || rig.strides() || rig.crawl.is_some()
}

/// The next idle-and-blink seed for a body about to join the room.
///
/// **A process-wide counter, and it stays the consumer's rather than the
/// engine's** (#1194). These are the clocks a ROOM is judged on: seeded alike,
/// every body in it breathes, shifts its weight and blinks in unison, which
/// reads as a drill team rather than a crowd. The other failure is a seed
/// drawn from somewhere a measurement cannot see - it makes a figure a
/// function of how many bodies the process built first - which is why
/// [`bevy_symbios_avatar::AvatarDriver`] has no `Default` and why an
/// instrument seeds its own body by hand instead of calling this.
pub(super) fn next_room_seed() -> u64 {
    static SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(7);
    SEED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The idle seed every instrument stands its body on (#1194): the value
/// [`next_room_seed`] draws first in a fresh process, so the figure is the one
/// the instrument always read for its first sim when run alone.
///
/// Shared by the body instruments in this module's tests and the turning
/// harness beside the chassis controller (#1323), so the two read one body.
#[cfg(test)]
pub(super) const INSTRUMENT_SEED: u64 = 7;

/// One frame of motion: this app's fill, then the sibling crate's driver.
///
/// **Both, always.** Carrying a [`bevy_symbios_avatar::Drive`] is what opts a
/// body into [`bevy_symbios_avatar::drive_avatar_bodies`], so the two are one
/// unit - the fill advances no clock and writes no pose on its own, and the
/// driver alone would run a body off last frame's chassis. Driving through half
/// of a pair and believing the reading is the #1069 mistake this module's tests
/// record, which is why every instrument goes through this one helper.
#[cfg(test)]
pub(super) fn drive_frame(app: &mut App) {
    use bevy::ecs::system::RunSystemOnce;
    app.world_mut()
        .run_system_once(fill_rigged_drive)
        .expect("the fill runs");
    app.world_mut()
        .run_system_once(bevy_symbios_avatar::drive_avatar_bodies)
        .expect("the driver runs");
}

mod aloft;
#[cfg(test)]
mod beast_tests;
mod build;
#[cfg(any(test, feature = "test-kit"))]
pub mod for_tests;
mod motion;
mod placeholder;
#[cfg(test)]
mod tests;
mod underfoot;

#[cfg(not(target_arch = "wasm32"))]
pub(super) use build::install_built_body;
pub(super) use build::{kick_rigged_builds, land_rigged_builds};
#[cfg(test)]
pub(super) use motion::SURFACE_CROWN;
pub(super) use motion::{count_motion_strain, fill_rigged_drive, start_emotes};
// What a peer's `FirstPerson` message marks (#1746), set by the network.
pub(crate) use motion::InFirstPerson;
// The render tool's walker reads its heading as the game does (#1746); the
// render tool is native only.
#[cfg(not(target_arch = "wasm32"))]
pub use motion::heading_of;
// And is handed the ground under it as the game hands it over (#1833).
pub(crate) use placeholder::StandIn;
pub(super) use placeholder::{announce_slow_builds, sync_local_placeholder};
#[cfg(not(target_arch = "wasm32"))]
pub use underfoot::{RestsOn, Underfoot};
