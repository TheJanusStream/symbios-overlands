//! Recovery: put the local player back on solid ground - automatically
//! when they fall through the terrain, go non-finite, or leave the world,
//! and on demand when they ask (#1240 f159), with the respawn metric +
//! typed timeline event.
//!
//! The two halves share one pose ([`recovery_pose`]) and one reason
//! vocabulary ([`RecoveryReason`]), and differ in exactly one way: an
//! automatic recovery may escalate to a full physics-body rebuild, while
//! a user-requested reset is a plain position write. Escalating on a
//! request would let three deliberate resets in a minute tear down and
//! rebuild the chassis of somebody who was merely lost.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::config::rover as cfg;
use crate::state::{LiveAvatarRecord, LiveRoomRecord, LocalPlayer, TravelingTo};

use super::random_spawn_xz;

/// Windowed respawn count at which the teleport escalates to a full
/// physics-body rebuild (#867). One or two catches are ordinary falls;
/// three inside [`RESPAWN_WINDOW_SECS`](crate::diagnostics::anomaly) is
/// the thrash signature - the teleport is not sticking, so position
/// writes alone won't recover.
const BODY_REBUILD_AFTER_RESPAWNS: u32 = 3;

/// Why the player is being put back on solid ground (#1240).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecoveryReason {
    /// The physics body reached NaN/Inf (#867).
    NonFinite,
    /// Dropped more than [`cfg::FALL_BELOW_GROUND`] below local ground.
    FellThrough,
    /// Left the heightmap's extent by more than
    /// [`cfg::WORLD_EDGE_MARGIN`] (#1240 f169). The heightmap sample is
    /// CLAMPED into the extent, so out past the edge the ground reference
    /// is the boundary height and an aircraft cruising above it satisfies
    /// no fall test - the world simply ended, and the only documented way
    /// back was to dive into the void until the fall test fired.
    LeftTheWorld,
    /// The owner asked (#1240 f159).
    Requested,
}

impl RecoveryReason {
    /// What the player is told. The teleport used to be silent (#842);
    /// each reason names the thing that happened, because "you fell out of
    /// the world" is a confusing thing to read after flying level.
    pub fn toast(self) -> &'static str {
        match self {
            Self::NonFinite | Self::FellThrough => "Returned to spawn - you fell out of the world.",
            Self::LeftTheWorld => "Returned to spawn - you left the world behind you.",
            Self::Requested => "Returned to spawn.",
        }
    }

    /// What the player is told when this recovery is ALSO rebuilding the
    /// physics body (#1277 f23).
    ///
    /// The reason is deliberately dropped from the escalated sentence.
    /// After three catches in the window the interesting fact is no longer
    /// which test fired - the player already read that twice - it is that
    /// the app has stopped merely teleporting and is doing something
    /// about it. Coalescing (`Toasts::push`) means the ordinary sentence
    /// is sitting on screen wearing a `×2` when this replaces it, so the
    /// change of wording is itself the signal.
    pub fn escalated_toast(self) -> &'static str {
        match self {
            Self::NonFinite | Self::FellThrough | Self::LeftTheWorld => {
                "Returned to spawn - this keeps happening, so your body is \
                 being rebuilt."
            }
            // Unreachable: a requested reset never escalates
            // ([`Self::may_escalate`]). Spelled anyway so the match is
            // total and a future reason cannot silently inherit the
            // wrong sentence.
            Self::Requested => Self::Requested.toast(),
        }
    }

    /// Whether this recovery may escalate to a physics-body rebuild.
    /// Only the automatic ones: a rebuild is the answer to a body the
    /// solver has broken, not to a player who walked into a crevasse.
    fn may_escalate(self) -> bool {
        !matches!(self, Self::Requested)
    }
}

/// Which automatic recovery, if any, this body needs - pure, so the three
/// boundaries are testable without a physics world.
///
/// Order matters: the non-finite check comes FIRST (#867) because once a
/// body reaches NaN every comparison below misbehaves (NaN fails the
/// fall test, so the old code "respawned" every frame without healing)
/// and the heightmap sample runs on garbage coordinates.
pub fn automatic_recovery(
    finite: bool,
    pos: Vec3,
    local_ground: f32,
    half_extent: f32,
) -> Option<RecoveryReason> {
    if !finite {
        return Some(RecoveryReason::NonFinite);
    }
    if pos.y <= local_ground - cfg::FALL_BELOW_GROUND {
        return Some(RecoveryReason::FellThrough);
    }
    // `>=`, not `>`: `edge_buoyancy_falloff` reaches zero at exactly this
    // distance, and a hull with no lift and no recovery is the silent sink
    // this fixes.
    let edge = half_extent + cfg::WORLD_EDGE_MARGIN;
    if pos.x.abs() >= edge || pos.z.abs() >= edge {
        return Some(RecoveryReason::LeftTheWorld);
    }
    None
}

/// How much of the water's lift survives at this distance from the world
/// edge (#1240 f169): 1 inside the extent, ramping to 0 across
/// [`cfg::WORLD_EDGE_MARGIN`].
///
/// `apply_hover_boat_buoyancy` used to cut lift to zero the instant the
/// hull crossed the extent, so a boat driven over the boundary sank with
/// no cue at all and read as a physics bug. The band is deliberately the
/// same width as the margin [`automatic_recovery`] returns the player at,
/// so a hull that keeps going is recovered before the lift runs out.
pub fn edge_buoyancy_falloff(pos: Vec3, half_extent: f32) -> f32 {
    let past = (pos.x.abs() - half_extent).max(pos.z.abs() - half_extent);
    if past <= 0.0 {
        return 1.0;
    }
    (1.0 - past / cfg::WORLD_EDGE_MARGIN).clamp(0.0, 1.0)
}

/// Where a recovery puts the player, and facing which way.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RecoveryPose {
    pub pos: Vec3,
    pub rot: Quat,
}

/// The recovery pose (#745), shared by the fall path and the owner's
/// "Return to spawn" (#1240 f159) so the two cannot land in different
/// places: the room's default landing when configured, otherwise the
/// legacy random scatter.
///
/// Not pure in the scatter case - `random_spawn_xz` walks a
/// process-global counter, which is the historical behaviour and is what
/// stops two players stacking on one point. With a landing configured it
/// is a pure function of the record and the heightmap.
///
/// The (x, z) is clamped into the walkable world, so a landing aimed
/// outside it (possible in a hand-edited record - sanitize only bounds
/// magnitude) can't strand the player on an endless fall-respawn-fall loop
/// over the void. An explicit landing height is honoured (sky-platform
/// landings) but floored at ground level, because respawning *below* the
/// terrain re-triggers the fall path every frame.
///
/// `clearance` is how high over the ground the body's origin goes - its
/// [`set_down_height`](super::preset::set_down_height), so a tall body
/// starts clear of the ground rather than in it (#1612).
pub fn recovery_pose(
    heightmap: &crate::terrain::FinishedHeightMap,
    landing: Option<crate::pds::DefaultLanding>,
    clearance: f32,
) -> RecoveryPose {
    let half = heightmap.walkable_half_extent();
    let (ox, oz, explicit_y, yaw_deg) = match landing {
        Some(l) => (
            l.pos.0[0].clamp(-half, half),
            l.pos.0[1].clamp(-half, half),
            l.y.map(|y| y.0),
            Some(l.yaw_deg.0),
        ),
        None => {
            let (x, z) = random_spawn_xz();
            (x, z, None, None)
        }
    };
    let (ground_y, normal) = heightmap.stands_at(ox, explicit_y, oz);
    let tilt = Quat::from_rotation_arc(Vec3::Y, normal);
    let yaw = yaw_deg
        .map(|deg| Quat::from_rotation_y(deg.to_radians()))
        .unwrap_or(Quat::IDENTITY);
    let floor_y = ground_y + clearance;
    RecoveryPose {
        pos: Vec3::new(ox, explicit_y.map_or(floor_y, |y| y.max(floor_y)), oz),
        rot: tilt * yaw,
    }
}

/// `pose` as the body wearing `live` is set down at it: flush on the slope,
/// unless it lies along its capsule - a beast the physics only turns about Y
/// is set down level, or it would lean for the rest of the session (#1802,
/// [`super::preset::set_down_rotation`]).
fn set_down(pose: RecoveryPose, live: Option<&LiveAvatarRecord>) -> RecoveryPose {
    RecoveryPose {
        rot: live.map_or(pose.rot, |live| {
            super::preset::set_down_rotation(&live.0.locomotion, pose.rot)
        }),
        ..pose
    }
}

/// Where the owner has asked to be moved, on purpose (#1240 f159, #1244
/// f148).
///
/// Two requests, one resource and one system, because they are the same
/// write with different destinations - and neither may escalate the way
/// the fall path does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlayerMove {
    /// Put me back on solid ground (#1240 f159). Being unable to move is
    /// the most total failure a 3D world has, and before this the only
    /// recovery was `respawn_if_fallen` - which fires only 20 m BELOW
    /// local ground, so geometry that traps you *above* the terrain (a
    /// construct collider, a crevasse, a settlement wall) never satisfied
    /// it, and the exit was logging out.
    ReturnToSpawn,
    /// Take me to the thing I have selected in the editor (#1244 f148).
    /// A tree-row click attaches the gizmo to whichever live instance is
    /// nearest the CAMERA, which for a distant or behind-the-camera asset
    /// is still arbitrarily far away - so half the time selecting from
    /// the tree produced no visible result, and the owner could not tell
    /// "nothing was selected" from "the thing is 200 m behind me". The
    /// camera cannot be aimed independently - `follow_local_player` pins
    /// `target_focus` to the chassis every frame - so GOING there is what
    /// "bring it into view" means in this world.
    GoTo(Vec3),
    /// Stand at a spot facing a way (#2013): before a course's start, so
    /// that going straight ahead enters it. `at`'s x and z are where to
    /// stand; `facing` is the way to face, level; `deck` is what the
    /// requester's ray found under the spot ([`deck_under`]), stood on where
    /// it is over the ground - else the body goes on the ground: see
    /// [`go_to_facing_pose`]. The requester casts the ray, as this move's
    /// own system writes the `Position` and `Rotation` a spatial query
    /// reads.
    GoToFacing {
        at: Vec3,
        facing: Vec3,
        deck: Option<f32>,
    },
    /// Stand where the world is entered (#2119), as
    /// [`Self::ReturnToSpawn`] does, without a word: a world that was just
    /// made round them says so itself.
    Arrive,
    /// Stand at `at` turned by `turned`, as the body stood there before
    /// (#2119): the world it stood in is back. Without a word too.
    StandAgain { at: Vec3, turned: Quat },
}

/// The pending [`PlayerMove`], if any.
#[derive(Resource, Default)]
pub struct PlayerMoveRequest(Option<PlayerMove>);

/// How many times the local body has been moved other than by its own
/// motion (#1988): a respawn, a return to spawn, a go-to, a portal within the
/// world, the lift out of ground that rose under it, the re-seat of a
/// reshaped collider on the ground it stood on. Every site that writes
/// the local body's `Position` discontinuously bumps it, and the play kit
/// ends a course run without a time on a new count (`play::runtime`, which
/// also keeps a backstop for a move no site bumps for).
///
/// Session-scoped (`ui::logout::session_scoped_resources!`): installed by
/// the play kit when the visitor enters a world. A site finding it absent
/// bumps nothing, as no run can be going without it.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyRelocations(u64);

impl BodyRelocations {
    /// The count so far.
    pub fn count(&self) -> u64 {
        self.0
    }

    /// The body was moved.
    pub fn bump(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

/// Bump the relocation count where the app keeps one.
pub(crate) fn note_relocation(relocations: Option<ResMut<'_, BodyRelocations>>) {
    if let Some(mut relocations) = relocations {
        relocations.bump();
    }
}

/// The local body was set down facing a new way (#1750) - a gateway's landing,
/// or the world's own on a return to the spawn or a fall's recovery. Looking
/// out of the eyes on foot, the walk turns the body to where the eyes look, so
/// the camera turns the eyes to this first: without it the landing's facing
/// was lost to the way the player looked before. A scatter, with no landing,
/// faces no way anyone chose, and says nothing.
///
/// The second field is the pitch the camera looks down at, radians, where the
/// landing sets one ([`crate::pds::DefaultLanding::pitch_deg`], #1777: a
/// seeded viewpoint's, which fits its landmark in the first frame); `None`
/// keeps the camera's rest pitch.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct FacingSet(pub Quat, pub Option<f32>);

impl FacingSet {
    /// The facing `landing`'s pose is set down at: `facing`, and its pitch.
    pub(crate) fn at(facing: Quat, landing: &crate::pds::DefaultLanding) -> Self {
        Self(facing, landing.pitch_deg.map(|pitch| pitch.0.to_radians()))
    }
}

/// A reader's wait, after a [`FacingSet`], to see the body at the yaw it set
/// (#1785, #1786): the camera's follow and the rig's fill read none of the
/// frames between as the body's own turn. The chassis takes a set rotation
/// at its next physics step and its `Transform` eases there over the step
/// after (#670): up to two fixed steps whatever the frame rate - at 360 Hz a
/// dozen frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LandingWait {
    /// The yaw the body was set down at.
    pub(crate) yaw: f32,
    /// How long it has waited, seconds, and over how many frames.
    waited: f32,
    frames: u32,
}

impl LandingWait {
    /// How many fixed steps the wait lasts: the two the body takes, with
    /// room. Counted in time, not frames - eight frames gave up before the
    /// second step at 240 Hz and more.
    const STEPS: f32 = 3.0;

    /// The fewest frames it lasts as well, whatever the time: a frame longer
    /// than [`Self::STEPS`] - under 21 a second - would otherwise end it on
    /// the frame the word is read, before the steps that turn the body have
    /// run.
    const MIN_FRAMES: u32 = 2;

    /// A wait for the body to reach `yaw`.
    pub(crate) fn new(yaw: f32) -> Self {
        Self {
            yaw,
            waited: 0.0,
            frames: 0,
        }
    }

    /// One more frame of `delta` seconds, fixed steps being `step` seconds:
    /// whether the wait is over, the body there or not.
    pub(crate) fn tick(&mut self, delta: f32, step: f32) -> bool {
        self.waited += delta;
        self.frames += 1;
        self.waited > Self::STEPS * step && self.frames > Self::MIN_FRAMES
    }
}

impl PlayerMoveRequest {
    /// Ask for a move on the next `Update`.
    pub fn request(&mut self, what: PlayerMove) {
        self.0 = Some(what);
    }

    /// The move waiting, for a test to read.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn pending(&self) -> Option<PlayerMove> {
        self.0
    }
}

/// Why "Return to spawn" is unavailable right now, or `None` when it is
/// (#1240 f159, in the shape of `travel::home_travel_blocked`).
///
/// Ordered most-fundamental-first, so the reason names the thing the user
/// has to resolve rather than whichever check happened to run first.
pub fn return_to_spawn_blocked(
    terrain_ready: bool,
    traveling: Option<crate::state::TravelPhase>,
) -> Option<&'static str> {
    if !terrain_ready {
        return Some("The ground is still being built.");
    }
    match traveling {
        Some(crate::state::TravelPhase::Rebuilding) => Some(crate::state::WORLD_REBUILDING_REASON),
        Some(_) => Some("You're already travelling somewhere."),
        None => None,
    }
}

/// How far from a framed object the player is put down (#1244 f148), on
/// top of the object's own radius. Close enough that the thing fills the
/// view, far enough not to land inside it.
const GO_TO_STANDOFF_M: f32 = 4.0;

/// Where to stand to look at something of `radius` centred on `centre`,
/// approaching from `from` (#1244 f148). Pure.
///
/// Approaching from the player's current side means the shortest trip and
/// no surprise about which way they end up facing. A degenerate direction
/// (already exactly on the object) falls back to +Z, so the result is
/// never the object's own centre.
pub fn go_to_pose(centre: Vec3, radius: f32, from: Vec3) -> Vec3 {
    let mut away = from - centre;
    away.y = 0.0;
    let dir = away.normalize_or_zero();
    let dir = if dir == Vec3::ZERO { Vec3::Z } else { dir };
    centre + dir * (radius + GO_TO_STANDOFF_M)
}

/// How far over a start's floor [`deck_under`]'s ray sets out (m): over the
/// top of a deck the start stands on, under anything hanging well over it.
const DECK_PROBE_M: f32 = 0.5;

/// A hit this little over the ground is the ground's own collider (m): the
/// heightfield and the heightmap agree only to a few centimetres.
const DECK_OVER_GROUND_M: f32 = 0.25;

/// What a body set down at `at` would stand on above the ground there
/// (#2013): the top of the first solid a ray meets going down from just
/// over `at.y` - a deck, a platform, a construct's top that a course starts
/// on. `None` where `at` is not above the ground, or the ray meets nothing
/// before the ground: a ring start hanging in the air, or a spot past a
/// deck's edge, is set down on the ground below, never in the air to fall.
/// `filter` is [`super::ground_ray_filter`]'s, so neither the body itself
/// nor a sensor's volume reads as a floor.
pub fn deck_under(
    spatial: &SpatialQuery,
    filter: &SpatialQueryFilter,
    heightmap: &crate::terrain::FinishedHeightMap,
    at: Vec3,
) -> Option<f32> {
    let inside = heightmap.walkable_half_extent();
    let (x, z) = (at.x.clamp(-inside, inside), at.z.clamp(-inside, inside));
    let ground = heightmap.floor_at(Vec3::new(x, at.y, z));
    // Not over the ground (or not a number): nothing to stand on but it.
    if at.y.partial_cmp(&ground) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let from = Vec3::new(x, at.y + DECK_PROBE_M, z);
    let hit = spatial.cast_ray(from, Dir3::NEG_Y, from.y - ground, true, filter)?;
    let top = from.y - hit.distance;
    (top > ground + DECK_OVER_GROUND_M).then_some(top)
}

/// Where [`PlayerMove::GoToFacing`] sets a body down whose origin goes
/// `clearance` over what it stands on (#2013): at `at`'s x and z, held
/// inside the walkable world as a go-to is, on the ground there - or on
/// `deck`, the top [`deck_under`] found over the ground, where there is
/// one: a platform a course starts on - turned to face `facing`, and on the
/// ground tilted flush with it as a return to the spawn is. Pure but for the
/// heightmap it reads; the agent's `play start` answers with it.
pub fn go_to_facing_pose(
    heightmap: &crate::terrain::FinishedHeightMap,
    at: Vec3,
    facing: Vec3,
    clearance: f32,
    deck: Option<f32>,
) -> RecoveryPose {
    let inside = heightmap.walkable_half_extent();
    let (x, z) = (at.x.clamp(-inside, inside), at.z.clamp(-inside, inside));
    let tunnel = heightmap.in_tunnel(Vec3::new(x, at.y, z));
    let ground = tunnel.map_or_else(|| heightmap.world_height_at(x, z), |inside| inside.floor);
    let facing = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::NEG_Z);
    let yaw = Transform::IDENTITY.looking_to(facing, Vec3::Y).rotation;
    let (floor, rot) = if let Some(deck) = deck.filter(|deck| *deck > ground) {
        (deck, yaw)
    } else if tunnel.is_some() {
        // The hill over a tunnel leans, its floor does not.
        (ground, yaw)
    } else {
        let tilt = Quat::from_rotation_arc(Vec3::Y, heightmap.normal_at(x, z));
        (ground, tilt * yaw)
    };
    RecoveryPose {
        pos: Vec3::new(x, floor + clearance, z),
        rot,
    }
}

/// Perform a requested move. A plain position write: no
/// `NeedsLocomotionRebuild`, and it does not feed the respawn-thrashing
/// window - a player who resets three times in a minute has been lost
/// three times, not corrupted.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn apply_player_move(
    mut request: ResMut<PlayerMoveRequest>,
    mut query: Query<
        (
            &mut Position,
            &mut Rotation,
            &mut LinearVelocity,
            &mut AngularVelocity,
            Option<&mut super::helicopter::RotorLift>,
            (
                Option<&mut super::airplane::Throttle>,
                Option<&mut super::flight::Flight>,
            ),
        ),
        With<LocalPlayer>,
    >,
    live: Option<Res<LiveAvatarRecord>>,
    hm_res: Option<Res<crate::terrain::FinishedHeightMap>>,
    room: Option<Res<LiveRoomRecord>>,
    traveling: Option<Res<TravelingTo>>,
    time: Res<Time>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    mut toasts: ResMut<crate::notify::Toasts>,
    mut facing_set: MessageWriter<FacingSet>,
    relocations: Option<ResMut<BodyRelocations>>,
) {
    let Some(what) = request.0.take() else {
        return;
    };
    // Taken whatever happens: a request the world cannot serve must not
    // fire the instant it can, minutes later and somewhere else.
    let now = time.elapsed_secs_f64();
    if let Some(reason) =
        return_to_spawn_blocked(hm_res.is_some(), traveling.as_deref().map(|t| t.phase))
    {
        toasts.warn(reason, now);
        return;
    }
    let (Some(hm_res), Ok((mut pos, mut rot, mut lin_vel, mut ang_vel, lift, (throttle, flight)))) =
        (hm_res, query.single_mut())
    else {
        return;
    };
    let from_y = pos.y;
    let clearance = live
        .as_deref()
        .map_or(crate::basis::bodies::SPAWN_HEIGHT_OFFSET, |live| {
            super::preset::set_down_height(&live.0.locomotion)
        });
    let (destination, told) = match what {
        PlayerMove::ReturnToSpawn | PlayerMove::Arrive => {
            // Walked ashore on Berlin's ground, as the spawn is (#1589).
            let landing = room
                .as_deref()
                .and_then(|r| crate::world_builder::compile::landing_on(&r.0, &hm_res));
            let pose = set_down(recovery_pose(&hm_res, landing, clearance), live.as_deref());
            rot.0 = pose.rot;
            if let Some(landing) = &landing {
                facing_set.write(FacingSet::at(pose.rot, landing));
            }
            let told =
                (what == PlayerMove::ReturnToSpawn).then_some(RecoveryReason::Requested.toast());
            (pose.pos, told)
        }
        PlayerMove::StandAgain { at, turned } => {
            let floor = hm_res.floor_at(at) + clearance;
            rot.0 = turned;
            facing_set.write(FacingSet(turned, None));
            (Vec3::new(at.x, at.y.max(floor), at.z), None)
        }
        PlayerMove::GoTo(target) => {
            // Put down ON the ground beside it, whatever height the object
            // itself sits at - an editor selection can be a sky platform -
            // and on the world's ground: a placement may lie past its edge,
            // on nothing.
            let mut at = target;
            let inside = hm_res.walkable_half_extent();
            at.x = at.x.clamp(-inside, inside);
            at.z = at.z.clamp(-inside, inside);
            at.y = hm_res.floor_at(at) + clearance;
            (at, Some("Moved to your selection."))
        }
        PlayerMove::GoToFacing { at, facing, deck } => {
            let pose = set_down(
                go_to_facing_pose(&hm_res, at, facing, clearance, deck),
                live.as_deref(),
            );
            rot.0 = pose.rot;
            // The eyes turn with the body, as at a landing (#1750).
            facing_set.write(FacingSet(pose.rot, None));
            (pose.pos, Some("At the start: go through it to begin."))
        }
    };
    pos.0 = destination;
    note_relocation(relocations);
    lin_vel.0 = Vec3::ZERO;
    ang_vel.0 = Vec3::ZERO;
    super::helicopter::set_down(lift);
    super::airplane::set_down(throttle);
    super::flight::set_down(flight);
    if let Some(told) = told {
        toasts.info(told, now);
    }
    session_log.info(
        now,
        crate::diagnostics::event::EventPayload::RespawnTriggered {
            fell_to_y: crate::diagnostics::event::finite_or_sentinel(from_y),
            ground_y: crate::diagnostics::event::finite_or_sentinel(destination.y),
        },
    );
}

/// A move of a world's own game (#2020), waiting: a rule's `move_to` an
/// area or `back_to_gate` of a course, as the play kit's rules step
/// resolves it - the spot and the way to face - then the deck under the
/// spot, found by [`aim_rule_move`] once the step's colliders have
/// followed what it showed and hid, and the body set down by
/// [`apply_rule_move`]: the spatial query and the body's pose cannot share
/// a system (the B0001 trap).
#[derive(Resource, Default, Debug)]
pub struct RuleMoveRequest(Option<RuleMove>);

/// Where a game's rule sets the body down: as [`PlayerMove::GoToFacing`]
/// does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuleMove {
    pub at: Vec3,
    pub facing: Vec3,
    /// The deck under `at` ([`deck_under`]): found by [`aim_rule_move`].
    pub deck: Option<f32>,
}

impl RuleMoveRequest {
    /// Set the body down at `to` after this fixed step; a later move of the
    /// same step replaces it.
    pub fn request(&mut self, to: RuleMove) {
        self.0 = Some(to);
    }

    /// The move waiting, for a test to read.
    #[cfg(test)]
    pub(crate) fn pending(&self) -> Option<RuleMove> {
        self.0
    }
}

/// Find the deck under the spot a game's rule moves the body to (#2020):
/// in the fixed step after the rules ran and the colliders of what they
/// showed and hid followed, so a deck shown in the same step holds the
/// body and one hidden in it does not. Written only with a move waiting.
pub(crate) fn aim_rule_move(
    mut request: ResMut<RuleMoveRequest>,
    bodies: Query<Entity, With<LocalPlayer>>,
    sensors: Query<Entity, With<Sensor>>,
    spatial: Option<SpatialQuery>,
    terrain: Option<Res<crate::terrain::FinishedHeightMap>>,
) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    let Some(at) = request.0.map(|to| to.at) else {
        return;
    };
    let deck = bodies.single().ok().and_then(|body| {
        let filter = super::ground_ray_filter(body, sensors.iter());
        deck_under(spatial.as_ref()?, &filter, terrain.as_deref()?, at)
    });
    if let Some(to) = request.0.as_mut() {
        to.deck = deck;
    }
}

/// Set the local body down where a game's rule moved it (#2020), in the
/// fixed step right after the rules ran, before the next step detects: as
/// [`PlayerMove::GoToFacing`] does - on the deck under the spot, or the
/// ground, facing the way given, its velocities zeroed - but **not a
/// relocation**. No [`BodyRelocations`] bump, no toast, no recovery logged:
/// the course run under way goes on with its clock, and the play kit has
/// already seeded every volume afresh, so neither its backstop nor a volume
/// the body lands in counts the move. During a journey the move is
/// dropped, as the player's own are refused ([`return_to_spawn_blocked`]):
/// the journey sets the body down where it lands.
#[allow(clippy::type_complexity)]
pub(crate) fn apply_rule_move(
    mut request: ResMut<RuleMoveRequest>,
    traveling: Option<Res<TravelingTo>>,
    mut query: Query<
        (
            &mut Position,
            &mut Rotation,
            &mut LinearVelocity,
            &mut AngularVelocity,
            Option<&mut super::helicopter::RotorLift>,
            (
                Option<&mut super::airplane::Throttle>,
                Option<&mut super::flight::Flight>,
            ),
        ),
        With<LocalPlayer>,
    >,
    live: Option<Res<LiveAvatarRecord>>,
    hm_res: Option<Res<crate::terrain::FinishedHeightMap>>,
    mut facing_set: MessageWriter<FacingSet>,
) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if request.0.is_none() {
        return;
    }
    let Some(to) = request.0.take() else {
        return;
    };
    if traveling.is_some() {
        info!("Play: a game's move dropped during a journey");
        return;
    }
    let (Some(hm_res), Ok((mut pos, mut rot, mut lin_vel, mut ang_vel, lift, (throttle, flight)))) =
        (hm_res, query.single_mut())
    else {
        return;
    };
    let clearance = live
        .as_deref()
        .map_or(crate::basis::bodies::SPAWN_HEIGHT_OFFSET, |live| {
            super::preset::set_down_height(&live.0.locomotion)
        });
    let pose = set_down(
        go_to_facing_pose(&hm_res, to.at, to.facing, clearance, to.deck),
        live.as_deref(),
    );
    pos.0 = pose.pos;
    rot.0 = pose.rot;
    lin_vel.0 = Vec3::ZERO;
    ang_vel.0 = Vec3::ZERO;
    super::helicopter::set_down(lift);
    super::airplane::set_down(throttle);
    super::flight::set_down(flight);
    // The eyes turn with the body, as at a landing (#1750).
    facing_set.write(FacingSet(pose.rot, None));
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn respawn_if_fallen(
    mut commands: Commands,
    mut query: Query<
        (
            Entity,
            &mut Position,
            &mut Rotation,
            &mut LinearVelocity,
            &mut AngularVelocity,
            Option<&mut super::helicopter::RotorLift>,
            (
                Option<&mut super::airplane::Throttle>,
                Option<&mut super::flight::Flight>,
            ),
        ),
        With<LocalPlayer>,
    >,
    live: Option<Res<LiveAvatarRecord>>,
    hm_res: Option<Res<crate::terrain::FinishedHeightMap>>,
    room: Option<Res<LiveRoomRecord>>,
    time: Res<Time>,
    mut metrics: ResMut<crate::diagnostics::MetricsRegistry>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    mut recent_respawns: ResMut<crate::diagnostics::anomaly::RecentRespawns>,
    mut toasts: ResMut<crate::notify::Toasts>,
    mut facing_set: MessageWriter<FacingSet>,
    relocations: Option<ResMut<BodyRelocations>>,
) {
    let Ok((entity, mut pos, mut rot, mut lin_vel, mut ang_vel, lift, (throttle, flight))) =
        query.single_mut()
    else {
        return;
    };
    let Some(hm_res) = hm_res else {
        return;
    };
    // Non-finite state check FIRST (#867): once a body reaches NaN/Inf
    // every comparison below misbehaves (NaN fails the early-return
    // test, so the old code "respawned" every frame without healing)
    // and the heightmap sample runs on garbage coordinates.
    let finite =
        pos.0.is_finite() && rot.0.is_finite() && lin_vel.0.is_finite() && ang_vel.0.is_finite();
    // The walkable world's edge, and the ground under the body.
    let half = hm_res.walkable_half_extent();
    let local_ground = if finite {
        // In a tunnel its floor (#2122): under the hill is not under the
        // ground there.
        hm_res.floor_at(pos.0)
    } else {
        // No meaningful sample under a non-finite body; log-only value.
        0.0
    };
    let Some(reason) = automatic_recovery(finite, pos.0, local_ground, half) else {
        return;
    };
    let non_finite = reason == RecoveryReason::NonFinite;
    // Depth the player fell to, before the respawn overwrites their position.
    let fell_to_y = pos.y;
    // Walked ashore on Berlin's ground, as the spawn is (#1589).
    let landing = room
        .as_deref()
        .and_then(|r| crate::world_builder::compile::landing_on(&r.0, &hm_res));
    let clearance = live
        .as_deref()
        .map_or(crate::basis::bodies::SPAWN_HEIGHT_OFFSET, |live| {
            super::preset::set_down_height(&live.0.locomotion)
        });
    let pose = set_down(recovery_pose(&hm_res, landing, clearance), live.as_deref());
    pos.0 = pose.pos;
    note_relocation(relocations);
    rot.0 = pose.rot;
    if let Some(landing) = &landing {
        facing_set.write(FacingSet::at(pose.rot, landing));
    }
    lin_vel.0 = Vec3::ZERO;
    ang_vel.0 = Vec3::ZERO;
    super::helicopter::set_down(lift);
    super::airplane::set_down(throttle);
    super::flight::set_down(flight);
    let now = time.elapsed_secs_f64();
    crate::diagnostics::samplers::player_respawned(&mut metrics);
    // Feed the respawn-thrashing window (#672) alongside the monotonic metric.
    // BEFORE the toast (#1277 f23), because the sentence the player reads
    // depends on the count this respawn is part of.
    recent_respawns.note(now);
    let respawns_recent = recent_respawns.count_recent(now);
    // Decided once and used twice: the message and the rebuild must agree,
    // and this used to be re-derived thirty lines apart.
    let escalating =
        reason.may_escalate() && (non_finite || respawns_recent >= BODY_REBUILD_AFTER_RESPAWNS);
    // The teleport used to be silent (#842) - one instant the player is
    // falling, the next they are somewhere else with no explanation. And
    // until #1277 f23 it said the same non-actionable sentence on every
    // respawn of a fall loop, six times over, while the app was quietly
    // rebuilding the body underneath it.
    toasts.warn(
        if escalating {
            reason.escalated_toast()
        } else {
            reason.toast()
        },
        now,
    );
    // Typed event (#635d) - the metric counts respawns, this records each one's
    // fall depth vs. the terrain height it dropped through, for the timeline.
    // Sentinel-clamped (#868): during the #867 meltdown these fields went
    // NaN and serde_json wrote them as `null`, breaking the NDJSON schema
    // for the offline analyzer.
    session_log.warn(
        now,
        crate::diagnostics::event::EventPayload::RespawnTriggered {
            fell_to_y: crate::diagnostics::event::finite_or_sentinel(fell_to_y),
            ground_y: crate::diagnostics::event::finite_or_sentinel(local_ground),
        },
    );
    // Escalation (#867): a corrupted solver re-launches the body no
    // matter how many times Position is rewritten (the meltdown fell
    // ~10× deeper per frame across 1,489 respawns), and a non-finite
    // body never integrates back to sanity. Strip + rebuild the whole
    // physics body via the locomotion hot-swap machinery - fresh
    // collider, fresh contact pairs - so the world is recoverable
    // without a restart. A body held by the visuals-edit freeze is
    // disabled and cannot fall here in the first place.
    if escalating {
        commands
            .entity(entity)
            .insert(super::hotswap::NeedsLocomotionRebuild);
        session_log.warn(
            now,
            crate::diagnostics::event::EventPayload::PhysicsBodyRebuilt {
                respawns_recent,
                non_finite,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A recovery says which way it set the body down, where the world
    /// names a landing** (#1750): a body looking out of its eyes is turned by
    /// the walk to where they look, so the landing's facing has to reach the
    /// camera, which turns the eyes to it - once, with the rotation the body
    /// was given, on a return to the spawn and on a fall's recovery alike. A
    /// scatter, with no landing, faces no way anyone chose, and the eyes keep
    /// the way they looked.
    #[test]
    fn a_recovery_says_its_landings_facing() {
        use bevy::ecs::system::RunSystemOnce;

        /// The facing the body was given, and what was said of it.
        fn recover(
            fall: bool,
            landing: Option<crate::pds::DefaultLanding>,
        ) -> (Quat, Vec<FacingSet>) {
            let record = crate::pds::RoomRecord {
                default_landing: landing,
                ..crate::worlds::build_room_for_did("")
            };
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<FacingSet>()
                .init_resource::<crate::diagnostics::SessionLog>()
                .init_resource::<crate::diagnostics::MetricsRegistry>()
                .init_resource::<crate::diagnostics::anomaly::RecentRespawns>()
                .init_resource::<crate::notify::Toasts>()
                .insert_resource(LiveRoomRecord(record))
                .insert_resource(crate::terrain::FinishedHeightMap(
                    bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
                    None,
                ))
                .insert_resource(PlayerMoveRequest(
                    (!fall).then_some(PlayerMove::ReturnToSpawn),
                ));
            // Far under the ground for the fall, on it for the return.
            let at = Vec3::Y * if fall { -100.0 } else { 0.0 };
            let body = app
                .world_mut()
                .spawn((
                    LocalPlayer,
                    Position(at),
                    Rotation::default(),
                    LinearVelocity::default(),
                    AngularVelocity::default(),
                ))
                .id();
            let ran = if fall {
                app.world_mut().run_system_once(respawn_if_fallen)
            } else {
                app.world_mut().run_system_once(apply_player_move)
            };
            ran.expect("the recovery runs");
            let set_down = app.world().get::<Rotation>(body).expect("a body").0;
            let said = app
                .world()
                .resource::<Messages<FacingSet>>()
                .iter_current_update_messages()
                .copied()
                .collect();
            (set_down, said)
        }

        let landing = crate::pds::DefaultLanding {
            pos: crate::pds::Fp2([6.0, -4.0]),
            y: None,
            yaw_deg: crate::pds::Fp(90.0),
            ..Default::default()
        };
        for fall in [false, true] {
            let (set_down, said) = recover(fall, Some(landing));
            assert!(
                set_down.abs_diff_eq(Quat::from_rotation_y(90f32.to_radians()), 1e-5),
                "fall {fall}: set down facing the landing's way, {set_down:?}"
            );
            assert_eq!(said, vec![FacingSet(set_down, None)], "fall {fall}");
            let (_, said) = recover(fall, None);
            assert!(said.is_empty(), "fall {fall}: a scatter says nothing");
            // A landing's own pitch is said with its facing (#1777).
            let pitched = crate::pds::DefaultLanding {
                pitch_deg: Some(crate::pds::Fp(14.0)),
                ..landing
            };
            let (set_down, said) = recover(fall, Some(pitched));
            assert_eq!(
                said,
                vec![FacingSet(set_down, Some(14f32.to_radians()))],
                "fall {fall}"
            );
        }
    }

    /// **A recovery is a relocation** (#1988): a return to the spawn and a
    /// fall's recovery each bump [`BodyRelocations`], so the play kit ends a
    /// course run the body did not move itself out of.
    #[test]
    fn a_recovery_bumps_the_relocation_count() {
        use bevy::ecs::system::RunSystemOnce;
        for fall in [false, true] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<FacingSet>()
                .init_resource::<crate::diagnostics::SessionLog>()
                .init_resource::<crate::diagnostics::MetricsRegistry>()
                .init_resource::<crate::diagnostics::anomaly::RecentRespawns>()
                .init_resource::<crate::notify::Toasts>()
                .init_resource::<BodyRelocations>()
                .insert_resource(LiveRoomRecord(crate::worlds::build_room_for_did("")))
                .insert_resource(crate::terrain::FinishedHeightMap(
                    bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
                    None,
                ))
                .insert_resource(PlayerMoveRequest(
                    (!fall).then_some(PlayerMove::ReturnToSpawn),
                ));
            let at = Vec3::Y * if fall { -100.0 } else { 0.0 };
            app.world_mut().spawn((
                LocalPlayer,
                Position(at),
                Rotation::default(),
                LinearVelocity::default(),
                AngularVelocity::default(),
            ));
            let ran = if fall {
                app.world_mut().run_system_once(respawn_if_fallen)
            } else {
                app.world_mut().run_system_once(apply_player_move)
            };
            ran.expect("the recovery runs");
            assert_eq!(
                app.world().resource::<BodyRelocations>().count(),
                1,
                "fall {fall}"
            );
        }
    }

    /// **Going to a course's start sets the body down facing through it**
    /// (#2013): on the ground at the spot, turned to the way asked, the
    /// eyes told so, a relocation counted; on a floor above the ground (a
    /// platform, a ring in the air) on that floor instead.
    #[test]
    fn going_to_a_start_stands_on_the_floor_facing_the_way_through() {
        use bevy::ecs::system::RunSystemOnce;
        let go = |at: Vec3| {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<FacingSet>()
                .init_resource::<crate::diagnostics::SessionLog>()
                .init_resource::<crate::notify::Toasts>()
                .init_resource::<BodyRelocations>()
                .insert_resource(crate::terrain::FinishedHeightMap(
                    bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
                    None,
                ))
                .insert_resource(PlayerMoveRequest(Some(PlayerMove::GoToFacing {
                    at,
                    facing: Vec3::X,
                    deck: None,
                })));
            let body = app
                .world_mut()
                .spawn((
                    LocalPlayer,
                    Position(Vec3::new(-20.0, 0.0, 0.0)),
                    Rotation::default(),
                    LinearVelocity(Vec3::ONE),
                    AngularVelocity::default(),
                ))
                .id();
            app.world_mut()
                .run_system_once(apply_player_move)
                .expect("the move runs");
            let world = app.world();
            let said: Vec<FacingSet> = world
                .resource::<Messages<FacingSet>>()
                .iter_current_update_messages()
                .copied()
                .collect();
            (
                world.get::<Position>(body).expect("a body").0,
                world.get::<Rotation>(body).expect("a body").0,
                world.get::<LinearVelocity>(body).expect("a body").0,
                said,
                world.resource::<BodyRelocations>().count(),
            )
        };
        let ground = crate::terrain::FinishedHeightMap(
            bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
            None,
        );
        let flat = ground.world_height_at(4.0, 6.0);
        let (pos, rot, velocity, said, moved) = go(Vec3::new(4.0, flat - 3.0, 6.0));
        let clearance = crate::basis::bodies::SPAWN_HEIGHT_OFFSET;
        assert!(
            pos.abs_diff_eq(Vec3::new(4.0, flat + clearance, 6.0), 1e-4),
            "{pos}"
        );
        assert!((rot * Vec3::NEG_Z).abs_diff_eq(Vec3::X, 1e-4), "{rot:?}");
        assert_eq!(velocity, Vec3::ZERO);
        assert_eq!(said, vec![FacingSet(rot, None)]);
        assert_eq!(moved, 1, "a relocation ends a run under way");

        // A start hanging 9 m up with nothing found under its spot: on the
        // ground below, never in the air to fall (critic, #2013).
        let (pos, _, _, _, _) = go(Vec3::new(4.0, flat + 9.0, 6.0));
        assert!(
            (pos.y - (flat + clearance)).abs() < 1e-4,
            "nothing under the spot: on the ground: {pos}"
        );
        // A deck the ray met under the spot: on its top, level.
        let pose = go_to_facing_pose(
            &ground,
            Vec3::new(4.0, flat + 9.0, 6.0),
            Vec3::X,
            clearance,
            Some(flat + 9.0),
        );
        assert!(
            (pose.pos.y - (flat + 9.0 + clearance)).abs() < 1e-4,
            "on the deck: {}",
            pose.pos
        );
        assert!((pose.rot * Vec3::NEG_Z).abs_diff_eq(Vec3::X, 1e-4));
        // A hit no higher than the ground is the ground.
        let pose = go_to_facing_pose(&ground, Vec3::new(4.0, 0.0, 6.0), Vec3::X, 1.0, Some(flat));
        assert!((pose.pos.y - (flat + 1.0)).abs() < 1e-4, "{}", pose.pos);
        let pose = go_to_facing_pose(&ground, Vec3::new(4.0, 0.0, 6.0), Vec3::ZERO, 1.0, None);
        assert!(
            (pose.rot * Vec3::NEG_Z).abs_diff_eq(Vec3::NEG_Z, 1e-4),
            "no way given: the default forward"
        );
    }

    /// **A beast is recovered level on a slope, a person flush on it**
    /// (#1802): a return to the spawn and a fall's recovery both set a body
    /// down on ground rising toward +X, at a landing facing 90 degrees. The
    /// physics turns a lying body about Y alone, so the slope's tilt would be
    /// a lean for the session; it is set down facing the landing's way and
    /// nothing else, and a person is set down flush on the slope as always.
    #[test]
    fn a_beast_is_recovered_level_on_a_slope() {
        use bevy::ecs::system::RunSystemOnce;
        let recover = |fall: bool, record: crate::pds::AvatarRecord| {
            let mut map = bevy_symbios_ground::HeightMap::new(33, 33, 2.0);
            for z in 0..33 {
                for x in 0..33 {
                    map.set(x, z, x as f32 * 0.4);
                }
            }
            let room = crate::pds::RoomRecord {
                default_landing: Some(crate::pds::DefaultLanding {
                    pos: crate::pds::Fp2([6.0, -4.0]),
                    y: None,
                    yaw_deg: crate::pds::Fp(90.0),
                    ..Default::default()
                }),
                ..crate::worlds::build_room_for_did("")
            };
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<FacingSet>()
                .init_resource::<crate::diagnostics::SessionLog>()
                .init_resource::<crate::diagnostics::MetricsRegistry>()
                .init_resource::<crate::diagnostics::anomaly::RecentRespawns>()
                .init_resource::<crate::notify::Toasts>()
                .insert_resource(LiveRoomRecord(room))
                .insert_resource(LiveAvatarRecord(record))
                .insert_resource(crate::terrain::FinishedHeightMap(map, None))
                .insert_resource(PlayerMoveRequest(
                    (!fall).then_some(PlayerMove::ReturnToSpawn),
                ));
            let at = Vec3::Y * if fall { -100.0 } else { 10.0 };
            let body = app
                .world_mut()
                .spawn((
                    LocalPlayer,
                    Position(at),
                    Rotation::default(),
                    LinearVelocity::default(),
                    AngularVelocity::default(),
                ))
                .id();
            let ran = if fall {
                app.world_mut().run_system_once(respawn_if_fallen)
            } else {
                app.world_mut().run_system_once(apply_player_move)
            };
            ran.expect("the recovery runs");
            app.world().get::<Rotation>(body).expect("a body").0
        };
        let beast = crate::vehicles::beast_record(crate::pds::avatar::locomotion::Beast::Dog);
        let mut person = crate::vehicles::avatar_for_did("did:plc:slope-recovery");
        person.locomotion = crate::pds::LocomotionConfig::Humanoid(Box::default());
        for fall in [false, true] {
            let set_down = recover(fall, beast.clone());
            assert!(
                set_down.abs_diff_eq(Quat::from_rotation_y(90f32.to_radians()), 1e-5),
                "fall {fall}: a beast is set down at {set_down:?}, leaning {:.2} deg",
                (set_down * Vec3::Y).angle_between(Vec3::Y).to_degrees()
            );
            let flush = recover(fall, person.clone());
            let lean = (flush * Vec3::Y).angle_between(Vec3::Y).to_degrees();
            assert!(
                lean > 5.0,
                "fall {fall}: the premise, a person is set down flush on the slope ({lean:.2} deg)"
            );
        }
    }

    /// #1240 f169. Sequence: fly the airship out over the sea until the
    /// ground ends. The fall test cannot fire out there - the heightmap
    /// sample is CLAMPED into the extent, so the ground reference past the
    /// edge is the boundary height and an aircraft cruising above it
    /// satisfies nothing. Recovery required descending into the void until
    /// the fall test finally caught, which nothing told the user.
    #[test]
    fn leaving_the_world_recovers_without_falling_first() {
        let half = 512.0;
        let cruising = Vec3::new(half + 300.0, 200.0, 0.0);
        assert_eq!(
            automatic_recovery(true, cruising, 0.0, half),
            Some(RecoveryReason::LeftTheWorld)
        );
        // Well inside the edge, level with the ground: nothing happens.
        assert_eq!(
            automatic_recovery(true, Vec3::new(10.0, 5.0, -10.0), 4.0, half),
            None
        );
        // The margin is a band, not a hard wall at the extent - a hull
        // nosing over the boundary is still in the world.
        assert_eq!(
            automatic_recovery(true, Vec3::new(half + 1.0, 5.0, 0.0), 4.0, half),
            None
        );
    }

    /// #867's ordering, kept: the non-finite check comes FIRST, because
    /// every comparison below it misbehaves on NaN (NaN fails the fall
    /// test, so the pre-#867 code "respawned" every frame without healing).
    #[test]
    fn a_non_finite_body_outranks_every_other_reason() {
        let nonsense = Vec3::new(f32::NAN, f32::NEG_INFINITY, f32::NAN);
        assert_eq!(
            automatic_recovery(false, nonsense, 0.0, 512.0),
            Some(RecoveryReason::NonFinite)
        );
        assert_eq!(
            automatic_recovery(true, Vec3::new(0.0, -100.0, 0.0), 4.0, 512.0),
            Some(RecoveryReason::FellThrough)
        );
    }

    /// #1240 f159. A user-requested reset must NOT escalate to a physics
    /// body rebuild: three deliberate resets in a minute mean somebody got
    /// lost three times, not that the solver broke. The automatic reasons
    /// keep #867's escalation.
    #[test]
    fn only_automatic_recoveries_may_rebuild_the_body() {
        assert!(!RecoveryReason::Requested.may_escalate());
        for reason in [
            RecoveryReason::NonFinite,
            RecoveryReason::FellThrough,
            RecoveryReason::LeftTheWorld,
        ] {
            assert!(reason.may_escalate(), "{reason:?}");
        }
    }

    /// #1240 f169. Sequence: drive the hover-boat across the map edge.
    /// Buoyancy used to return outright the instant the hull passed the
    /// extent - all lift gone, no cue, the boat sinks. The band must reach
    /// zero no sooner than the margin at which the player is recovered, or
    /// the silent sinking is merely postponed.
    #[test]
    fn buoyancy_fades_across_the_same_band_the_recovery_uses() {
        let half = 512.0;
        assert_eq!(edge_buoyancy_falloff(Vec3::new(0.0, 0.0, 0.0), half), 1.0);
        assert_eq!(edge_buoyancy_falloff(Vec3::new(half, 0.0, 0.0), half), 1.0);
        let mid = edge_buoyancy_falloff(
            Vec3::new(half + cfg::WORLD_EDGE_MARGIN * 0.5, 0.0, 0.0),
            half,
        );
        assert!((mid - 0.5).abs() < 1e-5, "{mid}");
        let at_recovery = Vec3::new(half + cfg::WORLD_EDGE_MARGIN, 0.0, 0.0);
        assert_eq!(edge_buoyancy_falloff(at_recovery, half), 0.0);
        assert!(
            automatic_recovery(true, at_recovery, 0.0, half).is_some(),
            "lift must not run out before the recovery fires"
        );
        // Either axis, and the deeper crossing wins.
        assert_eq!(
            edge_buoyancy_falloff(Vec3::new(0.0, 0.0, half + 500.0), half),
            0.0
        );
    }

    /// #1244 f148. Sequence: click a region asset in the tree; the panel
    /// shows its properties and the gizmo attaches - to whichever live
    /// instance is nearest the CAMERA, which for a distant or
    /// behind-the-camera asset is still arbitrarily far away. Half the
    /// time selecting from the tree produced no visible result, and the
    /// user could not tell "nothing was selected" from "the thing is
    /// 200 m behind me".
    #[test]
    fn going_to_a_selection_stands_beside_it_on_the_players_own_side() {
        let centre = Vec3::new(100.0, 12.0, 0.0);
        // Approaching from the east puts the player east of it.
        let from_east = go_to_pose(centre, 3.0, Vec3::new(400.0, 0.0, 0.0));
        assert!(from_east.x > centre.x, "{from_east:?}");
        assert!((from_east.x - centre.x - (3.0 + GO_TO_STANDOFF_M)).abs() < 1e-4);
        assert_eq!(from_east.z, centre.z, "no sideways drift");

        // …and from the west, west of it: the shortest trip either way.
        let from_west = go_to_pose(centre, 3.0, Vec3::new(-400.0, 0.0, 0.0));
        assert!(from_west.x < centre.x, "{from_west:?}");

        // A bigger object is stood further off, so it fills the view
        // rather than swallowing the camera.
        let near = go_to_pose(centre, 1.0, Vec3::new(400.0, 0.0, 0.0));
        let far = go_to_pose(centre, 40.0, Vec3::new(400.0, 0.0, 0.0));
        assert!(far.x > near.x);

        // Standing exactly ON it is degenerate, and must never resolve to
        // the object's own centre.
        let coincident = go_to_pose(centre, 2.0, centre);
        assert_ne!(coincident, centre);
        assert!((coincident - centre).length() > 2.0);
    }

    /// #1240 f159, in the shape of `travel::home_travel_blocked`: ordered
    /// most-fundamental-first, so the reason names the thing the user has
    /// to resolve rather than whichever check ran first.
    #[test]
    fn return_to_spawn_names_the_most_fundamental_blocker() {
        use crate::state::TravelPhase;
        assert_eq!(return_to_spawn_blocked(true, None), None);
        assert_eq!(
            return_to_spawn_blocked(false, Some(TravelPhase::Fetching)),
            Some("The ground is still being built.")
        );
        assert_eq!(
            return_to_spawn_blocked(true, Some(TravelPhase::Building)),
            Some("You're already travelling somewhere.")
        );
        // #1976: a world rebuilt where the player stands is no journey.
        assert_eq!(
            return_to_spawn_blocked(true, Some(TravelPhase::Rebuilding)),
            Some(crate::state::WORLD_REBUILDING_REASON)
        );
    }

    /// Each reason says what happened. "You fell out of the world" after
    /// flying level for a minute is a confusing thing to read, and the
    /// requested reset is not an accident to be warned about.
    #[test]
    fn every_recovery_reason_has_its_own_sentence() {
        let lines = [
            RecoveryReason::NonFinite.toast(),
            RecoveryReason::FellThrough.toast(),
            RecoveryReason::LeftTheWorld.toast(),
            RecoveryReason::Requested.toast(),
        ];
        assert_ne!(lines[1], lines[2]);
        assert_ne!(lines[1], lines[3]);
        for line in lines {
            assert!(line.contains("Returned to spawn"), "{line}");
        }
    }

    /// Once the recovery escalates to a body rebuild, the player is told
    /// that instead of being told the same non-actionable sentence again
    /// (#1277 f23).
    ///
    /// The escalation needed no new state: `respawn_if_fallen` already
    /// computed `count_recent` and compared it to
    /// `BODY_REBUILD_AFTER_RESPAWNS` two lines from the toast. What this
    /// pins is that the message and the rebuild share ONE decision - they
    /// were re-derived thirty lines apart, which is how a message ends up
    /// describing something the code stopped doing.
    #[test]
    fn the_escalated_recovery_says_what_it_is_doing_about_it() {
        for reason in [
            RecoveryReason::NonFinite,
            RecoveryReason::FellThrough,
            RecoveryReason::LeftTheWorld,
        ] {
            assert_ne!(
                reason.escalated_toast(),
                reason.toast(),
                "{reason:?} says the same thing either way"
            );
            assert!(reason.escalated_toast().contains("rebuilt"), "{reason:?}");
        }
        // A requested reset never escalates, so it never changes wording.
        assert!(!RecoveryReason::Requested.may_escalate());
        assert_eq!(
            RecoveryReason::Requested.escalated_toast(),
            RecoveryReason::Requested.toast()
        );
    }

    /// The window the escalated wording keys on is the window the rebuild
    /// keys on (#1277 f23) - the third automatic respawn inside it.
    ///
    /// Over `RecentRespawns` itself rather than over a remembered number,
    /// so widening the thrash window moves both together.
    #[test]
    fn the_third_respawn_in_the_window_is_the_one_that_escalates() {
        let mut recent = crate::diagnostics::anomaly::RecentRespawns::default();
        let escalating = |n: u32| n >= BODY_REBUILD_AFTER_RESPAWNS;

        recent.note(0.0);
        assert!(!escalating(recent.count_recent(0.0)));
        recent.note(0.5);
        assert!(!escalating(recent.count_recent(0.5)));
        recent.note(1.0);
        assert!(
            escalating(recent.count_recent(1.0)),
            "the third catch inside the window is the thrash signature"
        );
    }
}
