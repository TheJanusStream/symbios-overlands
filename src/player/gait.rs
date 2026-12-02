//! Cosmetic idle / gait animation for *every* avatar family - the consumer
//! of the seeded [`AvatarGait`] bounce / sway / head-turn fields (#659,
//! extended to vehicles by #797).
//!
//! Animates the avatar's **visual root** (the [`AvatarVisualRoot`] child
//! the spawner tags under the chassis), never the physics body, so the
//! collider, camera anchor and network transform stay untouched. The
//! [`GaitMode`] - chosen from the runtime locomotion *preset* - selects the
//! profile:
//!
//! - **Humanoid** - a per-footfall vertical bounce (phase advances with the
//!   avatar's actual horizontal speed) crossfaded with an idle weight-shift
//!   sway + gentle look-around yaw (sized by the gait's head-turn variance).
//! - **Boat** - an always-on slow hull heave + gentle list (roll).
//! - **Airship** - a lazy nose-wander yaw + slight vertical drift.
//! - **Skiff** - a faint suspension shiver at idle, crossfading into a
//!   banking lean into turns under way (roll ∝ yaw-rate × speed).
//!
//! The vehicle modes reuse the same seeded [`AvatarGait`] amplitudes as the
//! humanoid (no new seeded fields - the per-avatar individuality is free),
//! scaled into vehicle ranges by the [`veh`] constants.
//!
//! All offsets compose onto the root's authored base transform captured
//! in [`AvatarVisualRoot`], so avatar-editor rebuilds (which respawn the
//! root) and preset hot-swaps stay drift-free. Amplitudes come from the
//! record's optional `gait` section when present (#874 - authorable in
//! the avatar editor, so both the local preview and remote peers render
//! the published tuning); a record without one falls back to the owner-DID
//! derivation via [`AvatarGait::for_did`] - the same derivation the seeded
//! locomotion defaults use.
//!
//! The local player's gait pauses (root held at the rest pose) while the
//! Avatar editor window is open (#741) - see [`animate_avatar_gait`]
//! for why. Remote peers are unaffected.

use avian3d::prelude::{AngularVelocity, LinearVelocity};
use bevy::prelude::*;

use crate::pds::{AvatarRecord, LocomotionConfig};
use crate::seeded_defaults::AvatarGait;
use crate::state::{LiveAvatarRecord, LocalPlayer, RemotePeer};
use crate::world_builder::AvatarVisualRoot;

use super::{CarPreset, HelicopterPreset, HoverBoatPreset, HumanoidPreset};

/// Horizontal speed (m/s) above which the avatar counts as walking for
/// the bounce/sway crossfade.
const MOVING_SPEED_THRESHOLD: f32 = 0.3;
/// Crossfade rate (1/s) between the idle and walking animation poses -
/// fast enough to feel responsive, slow enough not to pop.
const BLEND_RATE: f32 = 6.0;
/// Idle look-around frequency (Hz) - deliberately much slower than the
/// weight-shift sway so the two don't read as one wobble.
const HEAD_TURN_FREQ_HZ: f32 = 0.08;
/// Midpoint of the seeded `idle_sway_frequency` range (0.4-1.2 Hz) - see
/// [`crate::pds::avatar::gait::NOMINAL_SWAY_HZ`], which owns it because the
/// seeded derivation writes through it.
use crate::pds::avatar::gait::NOMINAL_SWAY_HZ;

/// Vehicle idle-motion tuning. The vehicle modes reuse the seeded
/// [`AvatarGait`] amplitudes (no new seeded fields - the individuality is
/// free), scaled into vehicle-appropriate ranges by these constants.
mod veh {
    /// Boat hull heave (vertical bob) as a multiple of `idle_sway_amplitude`
    /// - a hull rides a swell far more than a person shifts weight.
    pub const BOAT_HEAVE: f32 = 3.0;
    /// Boat swell frequency floor (Hz) so a low-`idle_sway_frequency` seed
    /// still visibly rocks.
    pub const BOAT_SWELL_HZ: f32 = 0.35;
    /// Boat list as a fraction of `head_turn_variance_degrees` - the
    /// boat profile's reading of the record's angular field (#1381).
    ///
    /// # Why 0.24, and why this field at all
    ///
    /// `advance_boat` took heave AND list from the one
    /// `idle_sway_amplitude`, so a scow that follows the surface (heave
    /// x1.1) while barely listing (x0.4) could not be written through the
    /// record as the profile read it. The angular field was already
    /// overloaded - the humanoid's head turn AND the airship's nose wander
    /// (x`AIRSHIP_YAW`) - and the Idle-motion section's own comment already
    /// claimed the vehicles reused it as their list, which was false. Since
    /// #1381 it is true: the field is each profile's angular RANGE, which
    /// costs no lexicon change and reaches every peer.
    ///
    /// The fraction is what keeps an OLD record looking like itself. A boat
    /// published before the port carries 5-20 degrees there, from the
    /// craft-blind seeded derivation, and 0.24 of that is 1.2-4.8 degrees
    /// of list against the 1.0-5.0 she has today.
    pub(crate) use crate::pds::avatar::gait::BOAT_LIST_FRACTION;
    /// Airship nose-wander yaw as a fraction of `head_turn_variance_degrees`.
    pub const AIRSHIP_YAW: f32 = 0.4;
    /// Airship drift frequency (Hz) at the seeded-nominal sway frequency -
    /// a slow lazy wander, scaled by the authored ratio (#878).
    pub const AIRSHIP_DRIFT_HZ: f32 = 0.06;
    /// Airship vertical drift as a multiple of `idle_sway_amplitude`.
    pub const AIRSHIP_HEAVE: f32 = 2.0;
    /// Skiff idle suspension shiver (vertical) as a multiple of
    /// `idle_sway_amplitude` - a small fast tremble at rest.
    pub const SKIFF_SHIVER: f32 = 0.6;
    /// Skiff shiver frequency (Hz) at the seeded-nominal sway frequency -
    /// an idling-engine buzz, much faster than the boat swell, scaled by
    /// the authored ratio (#878). Since #1381 the seeded derivation writes
    /// a frequency that lands this on the craft's OWN engine pace, so it
    /// owns the number (4.6 Hz air-cooled, 3.75 engine, 2.5 diesel since
    /// #1400).
    pub(crate) use crate::pds::avatar::gait::SKIFF_SHIVER_HZ;
    /// Skiff banking lean gain: radians of roll per (rad/s of yaw-rate × m/s
    /// of speed). Turning harder / faster leans harder into the corner.
    ///
    /// UNCHANGED by #1381, deliberately: below her clamp the validated
    /// roadster's lean is hers to the bit.
    pub const SKIFF_BANK_GAIN: f32 = 0.06;
    /// Below this mass (kg) a skiff leans INTO her corner, and above
    /// [`BANK_ROLLS_OUT_ABOVE_KG`] she rolls OUT of it, blending smoothly
    /// between (#1381). See [`super::skiff_bank_sign`].
    ///
    /// # Where the two numbers come from
    ///
    /// The measured GAP between the roadster's mass band and the wagon's,
    /// over seeds 0..4000 at the ported feels
    /// (`default_visuals::tests::audit_the_skiff_mass_bands`):
    ///
    /// ```text
    /// Cyclecar      480.0 -  622.1      Roadster    779.0 - 1042.1
    /// Rover         480.0 -  599.4    < the gap: 82.5 kg >
    /// Dune buggy    489.2 -  627.3      Wagon      1124.6 - 1500.0
    ///                                   Armoured   1205.9 - 1500.0
    /// ```
    ///
    /// Centred in that gap with about 18 kg of margin at each end, so no
    /// seeded craft of any type falls INSIDE the blend - a craft in the
    /// middle would have her lean partly cancelled -  and so a later change
    /// to a band has room before it flips a whole type.
    /// `no_seeded_skiff_sits_inside_the_bank_blend` is the guard, and the
    /// audit above is what to re-run after any `mass_factor` moves.
    pub const BANK_LEANS_IN_BELOW_KG: f32 = 1_060.0;
    /// The other end of that blend.
    pub const BANK_ROLLS_OUT_ABOVE_KG: f32 = 1_105.0;
}

/// The two ends of [`skiff_bank_sign`]'s blend, in kg - reachable from the
/// seeded derivation's own guards, which is where the claim that no craft
/// sits inside the blend lives (`default_visuals::tests`). The law itself
/// only ever reads them through [`skiff_bank_sign`].
#[cfg(test)]
pub(crate) use veh::{BANK_LEANS_IN_BELOW_KG, BANK_ROLLS_OUT_ABOVE_KG};

/// The boat profile's list amplitude in radians, read off the record's
/// angular field (#1381).
///
/// The one place that field's boat meaning is stated, so the seeded
/// derivation and the profile cannot drift: `default_visuals::seeded_gait`
/// writes through exactly this.
pub(crate) fn boat_list(angular_degrees: f32) -> f32 {
    (angular_degrees * veh::BOAT_LIST_FRACTION).to_radians()
}

/// The skiff profile's bank clamp in radians, read off the record's angular
/// field (#1381) - the twin of [`boat_list`].
///
/// A record whose angular field is 0 would pin the craft flat, which is a
/// legal authored answer ("do not lean") and is left alone.
pub(crate) fn skiff_bank_clamp(angular_degrees: f32) -> f32 {
    angular_degrees.to_radians()
}

/// Which way a skiff leans, from the one thing about her a peer receives:
/// her mass (#1381). `+1` leans INTO the corner, `-1` rolls OUT of it, and
/// the blend between is smooth so nothing snaps at a boundary.
///
/// # Why mass, of all things
///
/// A low sports car leaning into a bend is right and a tall armoured box
/// doing it is not, so the direction has to be per type - but a vehicle's
/// published record is a generator tree, a locomotion config and a gait
/// section, with no craft type, no propulsion and no seed in it. The
/// collider box cannot carry it either: measured, the armoured car's box is
/// SHALLOWER than the roadster's (it is the bodywork the builder draws), so
/// a roll law reading the box would lean the tall one hardest. Mass is what
/// is left, and it happens to separate the fleet cleanly - the two craft
/// that should roll out are the two heaviest.
///
/// The ends of the blend sit in the measured GAP between the roadster's mass
/// band and the wagon's, over seeds 0..4000 at the ported feels. Its price,
/// and it is a real one: an owner who drags a skiff's mass across the blend
/// in the Locomotion tab flips her lean, and a heavy skiff published before
/// #1381 flips on sight. The alternative was a signed bank field in
/// `GaitParams`, which is a lexicon change, a scaled int, a sanitiser range,
/// a three-direction wire test and an editor slice.
pub(crate) fn skiff_bank_sign(mass: f32) -> f32 {
    let lo = veh::BANK_LEANS_IN_BELOW_KG;
    let hi = veh::BANK_ROLLS_OUT_ABOVE_KG;
    let t = ((mass - lo) / (hi - lo)).clamp(0.0, 1.0);
    // Smoothstep, so the derivative is zero at both ends: a mass dragged
    // through the band crosses without a visible kink at either edge.
    let s = t * t * (3.0 - 2.0 * t);
    1.0 - 2.0 * s
}

/// The skiff profile's banking lean in radians, for a yaw rate (rad/s,
/// positive turning left about +Y), a flat speed (m/s), her clamp
/// ([`skiff_bank_clamp`]) and her direction ([`skiff_bank_sign`]):
/// [`veh::SKIFF_BANK_GAIN`] times the product of the first two, signed and
/// clamped so a hard swerve cannot flip the visual on its side.
///
/// Its own function because the #1381 drive probe asks it of a yaw rate and
/// a speed it MEASURED off the real drive systems, and a probe that carries
/// its own copy of the law is a probe that can agree with itself while the
/// game does something else.
pub(crate) fn skiff_bank(yaw_rate: f32, speed: f32, clamp_radians: f32, sign: f32) -> f32 {
    (sign * veh::SKIFF_BANK_GAIN * yaw_rate * speed).clamp(-clamp_radians, clamp_radians)
}

/// Which animation profile drives an avatar's visual root - chosen from the
/// runtime locomotion *preset* (physics), never the seeded chassis family, so
/// a boat-visualled avatar the owner drives as a car banks like a car (#797).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GaitMode {
    /// Bipedal walk bounce + idle weight-shift / look-around.
    Humanoid,
    /// Slow hull heave + gentle list.
    Boat,
    /// Lazy nose-wander drift.
    Airship,
    /// Idle suspension shiver + banking lean into turns.
    Skiff,
}

impl GaitMode {
    /// The mode for a locomotion preset, or `None` for a preset with no idle
    /// profile (the fixed-wing [`super::AirplanePreset`], which rolls its own
    /// chassis, so a visual-root bank would double it). `pub(crate)` so the
    /// avatar editor's Idle-motion section (#875) can share this mapping
    /// instead of duplicating the preset→profile table.
    pub(crate) fn for_locomotion(loco: &LocomotionConfig) -> Option<Self> {
        match loco {
            LocomotionConfig::Humanoid(_) => Some(Self::Humanoid),
            LocomotionConfig::HoverBoat(_) => Some(Self::Boat),
            LocomotionConfig::Helicopter(_) => Some(Self::Airship),
            LocomotionConfig::Car(_) => Some(Self::Skiff),
            LocomotionConfig::Airplane(_) | LocomotionConfig::Unknown => None,
        }
    }
}

/// Per-avatar idle/gait-animation state, attached to any animated avatar
/// chassis (local and remote - every family with a [`GaitMode`]) by
/// [`attach_gait_animation`] and stripped with the preset markers on hot-swap.
#[derive(Component)]
pub struct GaitAnimation {
    gait: AvatarGait,
    /// Overall idle-motion multiplier from the record's
    /// [`GaitParams::idle_intensity`](crate::pds::GaitParams) - scales the
    /// composed offsets in [`Self::advance`]. `1.0` for the DID-seeded
    /// fallback.
    intensity: f32,
    /// The avatar's tuned humanoid walk speed (m/s), refreshed from the
    /// record each frame while the humanoid preset is active. Footfall
    /// cadence reaches the seeded/authored `step_cadence` at exactly this
    /// speed (#877); `None` (vehicle presets, missing record) falls back
    /// to the seeded cadence mapping,
    /// [`crate::pds::avatar::default_visuals::seeded_travel_speed`].
    walk_speed_hint: Option<f32>,
    /// Which per-family profile [`Self::advance`] drives.
    mode: GaitMode,
    /// Step phase in footfalls (wraps at 1.0).
    phase: f32,
    /// Smoothed 0 = idle … 1 = walking / under-way crossfade.
    moving_blend: f32,
    /// Last frame's chassis translation - the finite-difference speed
    /// fallback for remote peers (no `LinearVelocity` component).
    prev_pos: Option<Vec3>,
    /// Last frame's chassis yaw (radians) - the finite-difference yaw-rate
    /// fallback for remote peers (no `AngularVelocity`), for banking.
    prev_yaw: Option<f32>,
    /// Per-avatar phase offset so a crowd doesn't sway in lockstep.
    salt: f32,
    /// Which way the skiff profile leans, from the record's mass
    /// ([`skiff_bank_sign`]), refreshed from the record each frame. `+1`
    /// until a record says otherwise, which is what every skiff did before
    /// #1381.
    bank_sign: f32,
    /// The rotorcraft lean (#1612): how far it may tip (radians, from the
    /// record's `lean_degrees`, 0 for a body that does not lean) and the
    /// speed it tips fully at (m/s, its top speed under cyclic), both
    /// refreshed from the record each frame, and the lean it shows now -
    /// eased toward the one its motion asks for, so a peer's jittery
    /// finite-difference speed does not shake it.
    lean: Lean,
}

/// A rotorcraft's lean into its motion (#1612): see [`GaitAnimation`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Lean {
    /// The most it tips (radians).
    reach: f32,
    /// The speed it tips fully at (m/s).
    full_at: f32,
    /// Nose-down pitch it shows now (radians; negative is nose up).
    pitch: f32,
    /// Right-side-down roll it shows now (radians; negative is left down).
    roll: f32,
}

/// How long the lean takes to settle on the pose its motion asks for (s):
/// the lag of a craft that tips its whole weight, not a twitch.
const LEAN_SETTLE_S: f32 = 0.35;

impl Lean {
    /// Ease toward the pose a body moving at `forward` and `side` m/s
    /// (along its nose, to its right) and turning at `yaw_rate` (rad/s,
    /// positive to the left) leans into, over `dt` seconds; the pose shown.
    ///
    /// Nose down in proportion to forward speed, as a helicopter holds its
    /// disc tipped against its drag; banked into a turn by the coordinated
    /// angle `atan(v * w / g)`; rolled toward a strafe. All within `reach`.
    fn eased(&mut self, dt: f32, forward: f32, side: f32, yaw_rate: f32) -> (f32, f32) {
        let (pitch, roll) = if self.reach > 0.0 {
            let share = |v: f32| (v / self.full_at.max(0.1)).clamp(-1.0, 1.0);
            let bank_left = (forward * yaw_rate / 9.81).atan();
            (
                self.reach * share(forward),
                (self.reach * share(side) - bank_left).clamp(-self.reach, self.reach),
            )
        } else {
            (0.0, 0.0)
        };
        let k = (dt / LEAN_SETTLE_S).min(1.0);
        self.pitch += (pitch - self.pitch) * k;
        self.roll += (roll - self.roll) * k;
        (self.pitch, self.roll)
    }
}

impl GaitAnimation {
    pub(super) fn for_did(did: &str, mode: GaitMode) -> Self {
        let gait = AvatarGait::for_did(did);
        // Cheap stable per-DID phase offset in [0, τ).
        let hash = crate::seeded_defaults::hash::fnv1a_64(did);
        let salt = (hash >> 32) as f32 / u32::MAX as f32 * std::f32::consts::TAU;
        Self {
            gait,
            intensity: 1.0,
            walk_speed_hint: None,
            mode,
            phase: 0.0,
            moving_blend: 0.0,
            prev_pos: None,
            prev_yaw: None,
            salt,
            bank_sign: 1.0,
            lean: Lean::default(),
        }
    }

    /// Refresh the animated amplitudes from the avatar record (#874): an
    /// explicit `gait` section overrides the DID-seeded attach-time values
    /// (its absence keeps them - the legacy derivation), and the humanoid
    /// walk speed becomes the cadence hint. Called every frame from
    /// [`animate_avatar_gait`] - a copy of six floats, so cheap enough
    /// that slider edits (local) and record hot-swaps (remote) apply
    /// without any change-detection plumbing.
    fn refresh_from_record(&mut self, record: &AvatarRecord) {
        if let Some(gp) = &record.gait {
            self.gait = gp.to_runtime();
            self.intensity = gp.idle_intensity.0;
        }
        self.walk_speed_hint = match &record.locomotion {
            LocomotionConfig::Humanoid(p) => Some(p.walk_speed.0),
            _ => None,
        };
        // A skiff's lean direction, from the one thing about her the record
        // carries that separates a sports car from an armoured box (#1381).
        // Read every frame like the rest of this, so dragging the Mass
        // slider is under the wheel on the next one.
        self.bank_sign = match &record.locomotion {
            LocomotionConfig::Car(p) => skiff_bank_sign(p.mass.0),
            _ => 1.0,
        };
        // How far a rotorcraft leans and at what speed it is fully over
        // (#1612): its top speed under cyclic, where the push meets its drag.
        self.lean.reach = record
            .gait
            .as_ref()
            .map_or(0.0, |g| g.lean_degrees.0.to_radians());
        self.lean.full_at = match &record.locomotion {
            LocomotionConfig::Helicopter(p) => {
                p.cyclic_force.0 / (p.mass.0 * p.linear_damping.0).max(1e-3)
            }
            _ => 0.0,
        };
    }
}

/// The gait profile a remote peer currently renders, from its record's
/// locomotion (which also selects the visual family), or `None` for a preset
/// with no idle profile.
fn peer_gait_mode(peer: &RemotePeer) -> Option<GaitMode> {
    peer.avatar
        .as_ref()
        .and_then(|a| GaitMode::for_locomotion(&a.locomotion))
}

/// The gait profile of the local player from its preset marker (present on the
/// chassis once `build_preset_components` lands).
fn local_gait_mode(
    has_humanoid: bool,
    has_boat: bool,
    has_airship: bool,
    has_skiff: bool,
) -> Option<GaitMode> {
    if has_humanoid {
        Some(GaitMode::Humanoid)
    } else if has_boat {
        Some(GaitMode::Boat)
    } else if has_airship {
        Some(GaitMode::Airship)
    } else if has_skiff {
        Some(GaitMode::Skiff)
    } else {
        None
    }
}

/// Lazily attach [`GaitAnimation`] to avatars that lack it: the local player
/// once one of its preset markers lands, remote peers once their avatar record
/// resolves to a preset with an idle profile. Runs every frame; the `Without`
/// filter makes the steady state a no-op.
///
/// The local body's gait is seeded from the account's DID, or from a guest's
/// visit (#1967) - a guest walks too. With neither (the login screen) the
/// local player waits.
#[allow(clippy::type_complexity)]
pub(super) fn attach_gait_animation(
    mut commands: Commands,
    seed: crate::guest::LocalSeed,
    locals: Query<
        (
            Entity,
            Has<HumanoidPreset>,
            Has<HoverBoatPreset>,
            Has<HelicopterPreset>,
            Has<CarPreset>,
        ),
        (With<LocalPlayer>, Without<GaitAnimation>),
    >,
    remotes: Query<(Entity, &RemotePeer), Without<GaitAnimation>>,
) {
    if let Some(did) = seed.did() {
        for (entity, human, boat, airship, skiff) in &locals {
            let Some(mode) = local_gait_mode(human, boat, airship, skiff) else {
                continue;
            };
            // Plain `insert`: the local body's only despawner is logout, in
            // the state-transition schedule (#1410's local-player rule).
            commands
                .entity(entity)
                .insert(GaitAnimation::for_did(did, mode));
        }
    }
    for (entity, peer) in &remotes {
        let Some(mode) = peer_gait_mode(peer) else {
            continue;
        };
        let Some(did) = peer.did.as_deref() else {
            continue;
        };
        // `try_insert` (#1411): a peer entity is despawned the frame its
        // transport drops, by a system unordered against this one.
        commands
            .entity(entity)
            .try_insert(GaitAnimation::for_did(did, mode));
    }
}

/// Drive the per-family heave / sway / bank / look-around offsets onto each
/// animated avatar's visual root. Removes [`GaitAnimation`] from an avatar
/// whose current profile no longer matches its attached [`GaitMode`] - a local
/// preset hot-swap or a remote record hot-swap - so its fresh visual root
/// spawns unanimated and no offset lingers.
///
/// While a gizmo is aimed at the local player's avatar or at something it
/// wears ([`super::RigHold::still`]),
/// its gait pauses and the visual root is held at the authored rest pose
/// (#737). Sway is time-based, so it would keep oscillating right through
/// the physics freeze - moving every part of the avatar *except* the
/// gizmo-detached prim being edited, and drifting the parent transforms
/// the drag commit's world→local conversion reads. #741/#814 had widened
/// the hold to the whole open window so the pose could not shift between
/// two edits; #1103 (owner direction) returned it to the aimed gizmo, the
/// World editor's contract, with the chassis freeze narrowed in step so
/// the two never disagree. Snapping to the base pose (rather than holding
/// the mid-sway offset) means the owner edits the avatar in its neutral
/// stance; dropping the selection resumes the live animation for
/// previewing. Per-entity rather than a `run_if` so remote peers keep
/// swaying while the owner edits.
#[allow(clippy::type_complexity)]
pub(super) fn animate_avatar_gait(
    time: Res<Time>,
    mut commands: Commands,
    live: Option<Res<LiveAvatarRecord>>,
    hold: Res<super::RigHold>,
    mut avatars: Query<(
        Entity,
        &Children,
        &Transform,
        Option<&LinearVelocity>,
        Option<&AngularVelocity>,
        Option<&RemotePeer>,
        Has<HumanoidPreset>,
        Has<HoverBoatPreset>,
        Has<HelicopterPreset>,
        Has<CarPreset>,
        Has<LocalPlayer>,
        &mut GaitAnimation,
        // A winged body off its feet (#1861): its own flight, or what a
        // peer's last said.
        (
            Option<&super::flight::Flight>,
            Option<&super::flight::PeerFlight>,
        ),
    )>,
    mut roots: Query<(&AvatarVisualRoot, &mut Transform), Without<GaitAnimation>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let hold_rest_pose = hold.still;

    for (
        entity,
        children,
        chassis_tf,
        velocity,
        angular,
        peer,
        human,
        boat,
        airship,
        skiff,
        is_local,
        mut anim,
        (flight, peer_flight),
    ) in &mut avatars
    {
        // Drop the animation when the entity's current profile no longer
        // matches the one it was attached with: a local preset hot-swap (its
        // fresh visual root re-attaches with the new mode) or a remote record
        // hot-swap (e.g. a peer switching from a boat to a humanoid).
        let current = if is_local {
            local_gait_mode(human, boat, airship, skiff)
        } else {
            peer.and_then(peer_gait_mode)
        };
        if current != Some(anim.mode) {
            // Peers are in this query too, and they can be gone (#1411).
            commands.entity(entity).try_remove::<GaitAnimation>();
            continue;
        }

        // Record-authored amplitudes override the DID-seeded attach-time
        // values (#874) - the local player's from its live (unpublished)
        // record so slider edits preview immediately, remote peers' from
        // their last-applied published record.
        let record = if is_local {
            live.as_deref().map(|l| &l.0)
        } else {
            peer.and_then(|p| p.avatar.as_ref())
        };
        if let Some(record) = record {
            anim.refresh_from_record(record);
        }

        // Editing freeze: hold the local avatar at its rest pose. Written
        // every frame (not edge-triggered) so a visuals rebuild mid-edit
        // re-neutralizes the freshly-spawned root - same state-synced
        // shape as the chassis freeze in `player::mod`. When the *root*
        // node itself is gizmo-detached it is no longer in `children`,
        // so this can't fight the gizmo for its transform.
        if is_local && hold_rest_pose {
            for child in children.iter() {
                if let Ok((root, mut tf)) = roots.get_mut(child) {
                    tf.translation = root.base_translation;
                    tf.rotation = root.base_rotation;
                    break;
                }
            }
            // Held level, it resumes from level (#1612), not from the lean
            // it had when the gizmo took it.
            if anim.lean.pitch != 0.0 || anim.lean.roll != 0.0 {
                anim.lean.pitch = 0.0;
                anim.lean.roll = 0.0;
            }
            continue;
        }

        // Velocity: the physics' when present (local player), else a 1-frame
        // finite difference of the replicated transform.
        let moving_at = match velocity {
            Some(v) => v.0,
            None => {
                let prev = anim.prev_pos.replace(chassis_tf.translation);
                match prev {
                    Some(p) if dt > 1e-6 => (chassis_tf.translation - p) / dt,
                    _ => Vec3::ZERO,
                }
            }
        };
        // In the air a walker's stride is not its gait (#1861): a body
        // flying at its trim speed would bob as a runner does.
        let flying = flight.is_some_and(|flight| flight.mode().airborne())
            || peer_flight.is_some_and(|peer| peer.heard.airborne());
        let speed = if flying {
            0.0
        } else {
            Vec2::new(moving_at.x, moving_at.z).length()
        };
        // Yaw-rate (heading change, rad/s) for skiff banking: physics angular
        // velocity when present (local), else a 1-frame finite difference of
        // the replicated heading, wrapped to the shortest arc.
        let yaw_rate = match angular {
            Some(av) => av.0.y,
            None => {
                use std::f32::consts::{PI, TAU};
                let yaw_now = chassis_tf.rotation.to_euler(EulerRot::YXZ).0;
                let prev = anim.prev_yaw.replace(yaw_now);
                match prev {
                    Some(py) if dt > 1e-6 => ((yaw_now - py + PI).rem_euclid(TAU) - PI) / dt,
                    _ => 0.0,
                }
            }
        };

        let (offset, yaw, roll) = anim.advance(dt, t, speed, yaw_rate);

        // A rotorcraft's lean into its motion (#1612), read along the
        // chassis's own level axes: forward along its nose, side to its right.
        let lean = if anim.mode == GaitMode::Airship {
            let level = |v: Vec3| v.with_y(0.0).normalize_or_zero();
            let forward = level(chassis_tf.rotation * Vec3::NEG_Z);
            let right = level(chassis_tf.rotation * Vec3::X);
            let (pitch, roll) =
                anim.lean
                    .eased(dt, moving_at.dot(forward), moving_at.dot(right), yaw_rate);
            lean_rotation(pitch, roll)
        } else {
            Quat::IDENTITY
        };

        // The chassis's one visual-root child (bursts/FX children lack
        // the marker, so the lookup skips them). Yaw is a heading turn (Y),
        // roll a bank / list about the fore-aft axis (Z); both compose in the
        // root's local frame onto the authored base pose. The lean turns the
        // whole of that in the chassis's frame, about the chassis's origin -
        // translation and all - so it tips a craft the way its chassis faces
        // however its visuals were authored, and an airship hung below its
        // root (#1612) swings about its body rather than off its box.
        for child in children.iter() {
            if let Ok((root, mut tf)) = roots.get_mut(child) {
                tf.translation = lean * (root.base_translation + offset);
                tf.rotation = lean
                    * root.base_rotation
                    * Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_z(roll);
                break;
            }
        }
    }
}

/// The turn that leans a visual root `pitch` nose-down and `roll`
/// right-side-down (radians), in its chassis's frame - nose along `-Z`,
/// right along `+X` - so it tips the craft the way the chassis faces
/// whatever frame its visuals were authored in (#1612).
fn lean_rotation(pitch: f32, roll: f32) -> Quat {
    // Turning about +X lifts -Z, and about +Z lifts +X: both go negative.
    Quat::from_rotation_x(-pitch) * Quat::from_rotation_z(-roll)
}

impl GaitAnimation {
    /// Advance the phase/blend state and return this frame's root-local
    /// `(translation offset, yaw, roll)` for the animation's [`GaitMode`] -
    /// pure math, unit-tested below. `yaw_rate` (rad/s) drives skiff banking;
    /// the other modes ignore it.
    fn advance(&mut self, dt: f32, t: f32, speed: f32, yaw_rate: f32) -> (Vec3, f32, f32) {
        let (offset, yaw, roll) = match self.mode {
            GaitMode::Humanoid => self.advance_humanoid(dt, t, speed),
            GaitMode::Boat => self.advance_boat(t),
            GaitMode::Airship => self.advance_airship(t),
            GaitMode::Skiff => self.advance_skiff(dt, t, speed, yaw_rate),
        };
        // The record's overall intensity scales the composed pose, not the
        // amplitudes, so cadence maths above read authored values and 0.0
        // stills the avatar completely.
        (
            offset * self.intensity,
            yaw * self.intensity,
            roll * self.intensity,
        )
    }

    /// Smooth the idle↔moving crossfade toward `target` (0 idle, 1 moving) and
    /// return the moving weight. Shared by the walk-bounce and skiff-shiver.
    fn blend_toward(&mut self, target: f32, dt: f32) -> f32 {
        self.moving_blend += (target - self.moving_blend) * (BLEND_RATE * dt).min(1.0);
        self.moving_blend
    }

    /// Bipedal: per-footfall vertical bounce crossfaded with an idle
    /// weight-shift sway + look-around yaw.
    fn advance_humanoid(&mut self, dt: f32, t: f32, speed: f32) -> (Vec3, f32, f32) {
        use std::f32::consts::TAU;
        let g = self.gait;
        let moving = if speed > MOVING_SPEED_THRESHOLD {
            1.0
        } else {
            0.0
        };
        let walk = self.blend_toward(moving, dt);

        // Footfalls per second: the authored cadence is reached at exactly
        // the avatar's tuned walk speed (#877) - scaled by how fast the
        // avatar actually moves relative to it (wading halves it, standing
        // stops it). Without a tuned speed (no record yet), fall back to
        // the speed a seeded record would carry for this cadence, which is
        // the pre-#877 behavior.
        let nominal_speed = self
            .walk_speed_hint
            .unwrap_or_else(|| {
                crate::pds::avatar::default_visuals::seeded_travel_speed(g.step_cadence)
            })
            .max(0.1);
        let step_rate = g.step_cadence * (speed / nominal_speed).clamp(0.0, 1.6);
        self.phase = (self.phase + step_rate * dt).fract();

        let idle = 1.0 - walk;
        let ts = t + self.salt;

        // One smooth rise-and-fall per footfall.
        let bounce = g.step_bounce_amplitude * 0.5 * (1.0 - (self.phase * TAU).cos()) * walk;
        // Idle weight shift: a lateral figure-eight, X dominant.
        let sway_phase = TAU * g.idle_sway_frequency * ts;
        let sway_x = g.idle_sway_amplitude * sway_phase.sin() * idle;
        let sway_z = g.idle_sway_amplitude * 0.6 * (sway_phase * 0.63 + 1.7).sin() * idle;
        // Idle look-around, ± the seeded variance.
        let yaw = g.head_turn_variance_degrees.to_radians()
            * (TAU * HEAD_TURN_FREQ_HZ * ts + 0.9 * self.salt).sin()
            * idle;

        (Vec3::new(sway_x, bounce, sway_z), yaw, 0.0)
    }

    /// Boat: an always-on slow hull heave (vertical) + a gentle list (roll)
    /// on a slightly detuned period so it wallows rather than pumps in sync.
    fn advance_boat(&self, t: f32) -> (Vec3, f32, f32) {
        use std::f32::consts::TAU;
        let g = self.gait;
        let ts = t + self.salt;
        let f = g.idle_sway_frequency.max(veh::BOAT_SWELL_HZ);
        let heave = g.idle_sway_amplitude * veh::BOAT_HEAVE * (TAU * f * ts).sin();
        // The list is the record's own angular range since #1381, so a scow
        // can follow the surface without rolling like a longship. The pace
        // and the phase offset are unchanged, so the two motions still read
        // as one sea rather than as two oscillators.
        let roll = boat_list(g.head_turn_variance_degrees) * (TAU * f * 0.73 * ts + 1.1).sin();
        (Vec3::new(0.0, heave, 0.0), 0.0, roll)
    }

    /// Airship: a lazy nose-wander yaw + a slight vertical drift. The
    /// drift pace scales with the authored sway frequency (#878) - a
    /// 0-frequency record hangs dead still.
    fn advance_airship(&self, t: f32) -> (Vec3, f32, f32) {
        use std::f32::consts::TAU;
        let g = self.gait;
        let ts = t + self.salt;
        let drift_hz = veh::AIRSHIP_DRIFT_HZ * (g.idle_sway_frequency / NOMINAL_SWAY_HZ);
        let yaw = g.head_turn_variance_degrees.to_radians()
            * veh::AIRSHIP_YAW
            * (TAU * drift_hz * ts).sin();
        let heave =
            g.idle_sway_amplitude * veh::AIRSHIP_HEAVE * (TAU * drift_hz * 1.3 * ts + 0.7).sin();
        (Vec3::new(0.0, heave, 0.0), yaw, 0.0)
    }

    /// Skiff: a faint fast suspension shiver at idle, crossfading into a
    /// banking lean into turns under way (roll ∝ yaw-rate × speed, clamped).
    ///
    /// Bank: positive `yaw_rate` (turning left about +Y) leans a LIGHT hull
    /// to the inside of the turn and rolls a heavy one out of it, by
    /// [`skiff_bank_sign`]; how far is the record's own angular range, by
    /// [`skiff_bank_clamp`].
    fn advance_skiff(&mut self, dt: f32, t: f32, speed: f32, yaw_rate: f32) -> (Vec3, f32, f32) {
        use std::f32::consts::TAU;
        let g = self.gait;
        let ts = t + self.salt;
        let moving = if speed > MOVING_SPEED_THRESHOLD {
            1.0
        } else {
            0.0
        };
        let mv = self.blend_toward(moving, dt);
        let idle = 1.0 - mv;

        // Buzz pace scales with the authored sway frequency (#878): the
        // seeded midpoint reproduces the historical 9 Hz engine idle, a
        // low record trembles lazily, zero sits perfectly still.
        let shiver_hz = veh::SKIFF_SHIVER_HZ * (g.idle_sway_frequency / NOMINAL_SWAY_HZ);
        let shiver =
            g.idle_sway_amplitude * veh::SKIFF_SHIVER * (TAU * shiver_hz * ts).sin() * idle;
        let bank = skiff_bank(
            yaw_rate,
            speed,
            skiff_bank_clamp(g.head_turn_variance_degrees),
            self.bank_sign,
        ) * mv;
        (Vec3::new(0.0, shiver, 0.0), 0.0, bank)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::avatar::LocomotionPreset as _;

    fn anim() -> GaitAnimation {
        GaitAnimation::for_did("did:plc:gait-test", GaitMode::Humanoid)
    }

    fn anim_mode(mode: GaitMode) -> GaitAnimation {
        GaitAnimation::for_did("did:plc:gait-test", mode)
    }

    /// The phase salt of the gait the attach system gives a local person's
    /// body, or `None` when it gives none - signed in as `account`, on a
    /// guest visit as `guest`.
    fn local_gait_salt(account: Option<&str>, guest: Option<&str>) -> Option<f32> {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        if let Some(did) = account {
            world.insert_resource(crate::player::visuals::signed_in(did));
        }
        if let Some(did) = guest {
            world.insert_resource(crate::guest::GuestVisit::new(did.to_owned()));
        }
        let body = world.spawn((LocalPlayer, HumanoidPreset)).id();
        world
            .run_system_once(attach_gait_animation)
            .expect("the attach runs");
        world.get::<GaitAnimation>(body).map(|gait| gait.salt)
    }

    /// **A guest's body walks** (#1967): the local gait attached only with a
    /// session, so a guest's seeded person stood rigid; it is seeded from the
    /// visit's identifier now. The account's gait is exactly the one it was,
    /// and with neither the body still waits.
    #[test]
    fn the_gait_attaches_to_a_guests_body() {
        let visit = crate::guest::guest_did(11);
        assert_eq!(
            local_gait_salt(None, Some(&visit)),
            Some(GaitAnimation::for_did(&visit, GaitMode::Humanoid).salt),
            "a guest's body took no gait, or not the visit's"
        );
        assert_eq!(
            local_gait_salt(Some("did:plc:alice"), Some(&visit)),
            Some(GaitAnimation::for_did("did:plc:alice", GaitMode::Humanoid).salt),
            "an account's gait moved"
        );
        assert_eq!(local_gait_salt(None, None), None);
    }

    /// A lean of `reach` degrees, fully over at 10 m/s.
    fn leaning(reach: f32) -> Lean {
        Lean {
            reach: reach.to_radians(),
            full_at: 10.0,
            ..Lean::default()
        }
    }

    /// The pose a body settles on, held at one motion for long enough.
    fn settled(lean: &mut Lean, forward: f32, side: f32, yaw_rate: f32) -> (f32, f32) {
        let mut pose = (0.0, 0.0);
        for _ in 0..600 {
            pose = lean.eased(1.0 / 60.0, forward, side, yaw_rate);
        }
        pose
    }

    /// The lean's turn tips the craft the way its chassis faces (#1612):
    /// pitch takes the nose (chassis -Z) down, roll the right side (+X).
    #[test]
    fn a_lean_dips_the_nose_and_drops_the_right_side() {
        let nose = lean_rotation(0.2, 0.0) * Vec3::NEG_Z;
        assert!(nose.y < -0.15, "pitch moved the nose to {nose}");
        let right = lean_rotation(0.0, 0.2) * Vec3::X;
        assert!(right.y < -0.15, "roll moved the right side to {right}");
        assert_eq!(lean_rotation(0.0, 0.0), Quat::IDENTITY);
    }

    /// A rotorcraft leans into its motion and no further than its reach:
    /// nose down flying forward and up backing off, banked into a turn -
    /// the left side down turning left - and rolled toward a strafe.
    #[test]
    fn a_rotorcraft_leans_into_its_motion() {
        let reach = 15f32.to_radians();
        let (pitch, roll) = settled(&mut leaning(15.0), 10.0, 0.0, 0.0);
        assert!(
            (pitch - reach).abs() < 1e-3 && roll.abs() < 1e-3,
            "{pitch} {roll}"
        );
        let (pitch, _) = settled(&mut leaning(15.0), -5.0, 0.0, 0.0);
        assert!((pitch + reach * 0.5).abs() < 1e-3, "backing off: {pitch}");
        // Turning left at 0.5 rad/s at 5 m/s: banked by atan(v w / g).
        let (_, roll) = settled(&mut leaning(15.0), 5.0, 0.0, 0.5);
        let bank = (5.0f32 * 0.5 / 9.81).atan();
        assert!((roll + bank).abs() < 1e-3, "a left turn rolled it {roll}");
        let (_, roll) = settled(&mut leaning(15.0), 0.0, 4.0, 0.0);
        assert!(
            (roll - reach * 0.4).abs() < 1e-3,
            "a strafe right rolled it {roll}"
        );
        // Hard over, no further than its reach.
        let (pitch, roll) = settled(&mut leaning(15.0), 40.0, 0.0, 3.0);
        assert!(
            pitch <= reach + 1e-6 && roll >= -reach - 1e-6,
            "{pitch} {roll}"
        );
    }

    /// It eases toward the pose rather than snapping to it, so a peer's
    /// jittery speed does not shake the craft; and a body with no lean -
    /// every airship - never tips at all.
    #[test]
    fn a_lean_eases_and_a_craft_without_one_stays_level() {
        let mut lean = leaning(15.0);
        let (first, _) = lean.eased(1.0 / 60.0, 10.0, 0.0, 0.0);
        assert!(first > 0.0 && first < 15f32.to_radians() * 0.1, "{first}");
        let mut level = leaning(0.0);
        assert_eq!(settled(&mut level, 10.0, 4.0, 1.0), (0.0, 0.0));
    }

    /// The lean is read off the record (#1612): a rotorcraft's gait carries
    /// it, and its top speed under cyclic is what it tips fully at; a
    /// record that says nothing leans nothing.
    #[test]
    fn the_lean_is_read_off_the_record() {
        let mut record = crate::pds::avatar::AvatarRecord::default_for_did("did:plc:gait-test");
        let heli = crate::pds::HelicopterParams::default();
        let top = heli.cyclic_force.0 / (heli.mass.0 * heli.linear_damping.0);
        record.locomotion = LocomotionConfig::Helicopter(Box::new(heli));
        let mut a = anim_mode(GaitMode::Airship);
        a.refresh_from_record(&record);
        assert_eq!(a.lean.reach, 0.0, "a record without a lean");
        let mut gait = crate::pds::GaitParams::for_seed(1);
        gait.lean_degrees = crate::pds::Fp(20.0);
        record.gait = Some(gait);
        a.refresh_from_record(&record);
        assert!((a.lean.reach - 20f32.to_radians()).abs() < 1e-6);
        assert!(
            (a.lean.full_at - top).abs() < 1e-3,
            "{} against {top}",
            a.lean.full_at
        );
    }

    #[test]
    fn deterministic_per_did() {
        let a = anim();
        let b = anim();
        assert_eq!(a.gait.step_cadence, b.gait.step_cadence);
        assert_eq!(a.salt, b.salt);
    }

    #[test]
    fn standing_still_converges_to_pure_idle() {
        let mut a = anim();
        // Settle the blend at zero speed.
        for _ in 0..200 {
            a.advance(1.0 / 60.0, 1.0, 0.0, 0.0);
        }
        let (offset, yaw, roll) = a.advance(1.0 / 60.0, 1.0, 0.0, 0.0);
        // No bounce; sway + yaw bounded by the seeded amplitudes; no roll.
        assert!(offset.y.abs() <= a.gait.step_bounce_amplitude * 0.01);
        assert!(offset.x.abs() <= a.gait.idle_sway_amplitude + 1e-6);
        assert!(offset.z.abs() <= a.gait.idle_sway_amplitude + 1e-6);
        assert!(yaw.abs() <= a.gait.head_turn_variance_degrees.to_radians() + 1e-6);
        assert_eq!(roll, 0.0, "a humanoid never rolls");
    }

    #[test]
    fn walking_bounces_and_suppresses_idle_motion() {
        let mut a = anim();
        let mut max_bounce: f32 = 0.0;
        let mut last = (Vec3::ZERO, 0.0, 0.0);
        // Walk at the nominal speed for a while; sample the peak bounce.
        let speed = crate::pds::avatar::default_visuals::seeded_travel_speed(a.gait.step_cadence);
        for i in 0..600 {
            last = a.advance(1.0 / 60.0, i as f32 / 60.0, speed, 0.0);
            max_bounce = max_bounce.max(last.0.y);
        }
        // The bounce reaches (most of) its seeded amplitude…
        assert!(max_bounce > a.gait.step_bounce_amplitude * 0.5);
        assert!(max_bounce <= a.gait.step_bounce_amplitude + 1e-6);
        // …and the idle sway/yaw are blended out while walking.
        assert!(last.0.x.abs() < a.gait.idle_sway_amplitude * 0.05);
        assert!(last.1.abs() < a.gait.head_turn_variance_degrees.to_radians() * 0.05);
    }

    #[test]
    fn phase_stops_advancing_at_zero_speed() {
        let mut a = anim();
        a.advance(0.5, 0.0, 2.0, 0.0);
        let p = a.phase;
        a.advance(0.5, 0.5, 0.0, 0.0);
        assert_eq!(a.phase, p, "no footfalls while standing");
    }

    #[test]
    fn boat_heaves_and_lists_but_never_yaws_or_walks() {
        let mut a = anim_mode(GaitMode::Boat);
        let (mut max_heave, mut max_roll): (f32, f32) = (0.0, 0.0);
        for i in 0..1200 {
            // Speed / yaw-rate must not matter - a hull rocks whether moored
            // or under way, and never bounces or steps.
            let (o, yaw, roll) = a.advance(1.0 / 60.0, i as f32 / 60.0, 5.0, 1.0);
            assert_eq!(yaw, 0.0);
            assert_eq!(o.x, 0.0);
            assert_eq!(o.z, 0.0);
            max_heave = max_heave.max(o.y.abs());
            max_roll = max_roll.max(roll.abs());
        }
        // Heave is non-trivial and bounded by the seeded amplitude, and the
        // list by the record's own angular range - two fields since #1381,
        // because a scow follows the surface while barely listing and a
        // longship does the opposite, and one amplitude cannot say both.
        assert!(
            max_heave > 0.0 && max_heave <= a.gait.idle_sway_amplitude * veh::BOAT_HEAVE + 1e-6
        );
        assert!(max_roll > 0.0 && max_roll <= boat_list(a.gait.head_turn_variance_degrees) + 1e-6);
    }

    #[test]
    fn airship_wanders_its_nose_within_the_seeded_variance() {
        let mut a = anim_mode(GaitMode::Airship);
        let mut max_yaw: f32 = 0.0;
        for i in 0..2000 {
            let (o, yaw, roll) = a.advance(1.0 / 60.0, i as f32 / 60.0, 3.0, 0.0);
            assert_eq!(roll, 0.0, "an airship drifts, it does not bank");
            assert_eq!(o.x, 0.0);
            assert_eq!(o.z, 0.0);
            max_yaw = max_yaw.max(yaw.abs());
        }
        let cap = a.gait.head_turn_variance_degrees.to_radians() * veh::AIRSHIP_YAW;
        assert!(max_yaw > 0.0 && max_yaw <= cap + 1e-6);
    }

    #[test]
    fn skiff_shivers_at_idle_and_banks_only_under_way() {
        // At rest with no steering: a faint vertical shiver, no bank.
        let mut a = anim_mode(GaitMode::Skiff);
        let mut idle_shiver: f32 = 0.0;
        for i in 0..400 {
            let (o, _, roll) = a.advance(1.0 / 60.0, i as f32 / 60.0, 0.0, 0.0);
            idle_shiver = idle_shiver.max(o.y.abs());
            assert!(roll.abs() < 1e-6, "no bank while parked");
        }
        assert!(idle_shiver > 0.0);

        // Driving through a turn: a bank appears, the shiver blends away.
        let mut b = anim_mode(GaitMode::Skiff);
        let mut last = (Vec3::ZERO, 0.0, 0.0);
        for i in 0..400 {
            last = b.advance(1.0 / 60.0, i as f32 / 60.0, 8.0, 1.5);
        }
        assert!(last.2.abs() > 0.01, "should bank into a sustained turn");
        assert!(
            last.2.abs() <= skiff_bank_clamp(b.gait.head_turn_variance_degrees) + 1e-6,
            "bank is clamped to the record's own angular range (#1381)"
        );
        assert!(
            last.0.y.abs() < b.gait.idle_sway_amplitude * veh::SKIFF_SHIVER * 0.1,
            "shiver blends out under way"
        );
    }

    #[test]
    fn bank_magnitude_grows_with_turn_sharpness_and_speed() {
        let sample = |speed: f32, yaw_rate: f32| {
            let mut a = anim_mode(GaitMode::Skiff);
            // Both samples must sit UNDER the clamp or the law being pinned
            // is invisible: the seeded angular field is 5-20 degrees and the
            // gentler sample alone wants 8.25, so the clamp is pinned wide
            // here rather than left to the dice (#1381 made it a record
            // field; before that it was a 17.2 degree constant).
            a.gait.head_turn_variance_degrees = 60.0;
            let mut last = 0.0;
            for i in 0..400 {
                last = a.advance(1.0 / 60.0, i as f32 / 60.0, speed, yaw_rate).2;
            }
            last.abs()
        };
        assert!(
            sample(8.0, 1.0) > sample(8.0, 0.3),
            "sharper turn banks harder"
        );
        assert!(sample(8.0, 1.0) > sample(3.0, 1.0), "faster banks harder");
    }

    /// Count sign changes of a profile's oscillating output over 20 s of
    /// idle time with the record's sway frequency pinned to `freq` -
    /// skiff/boat read the vertical offset, airship its wander yaw.
    fn idle_sign_changes(mode: GaitMode, freq: f32) -> usize {
        let mut record = AvatarRecord::default_for_did("did:plc:freq-test");
        let gait = record.gait.as_mut().expect("seeded default carries gait");
        gait.idle_sway_frequency = crate::pds::Fp(freq);
        // The amplitude is pinned so this counts what it says it counts.
        // Since #1381 a seeded engine-less skiff carries amplitude 0 - she
        // has no engine to idle - and a record that happened to roll one
        // would make every count zero for a reason that is not the
        // frequency. The wander's reach likewise: since #1614 a seeded
        // helicopter writes it to zero - she sits still on her skids - and
        // the airship profile counts the wander.
        gait.idle_sway_amplitude = crate::pds::Fp(0.02);
        gait.head_turn_variance_degrees = crate::pds::Fp(12.0);
        let mut a = anim_mode(mode);
        a.refresh_from_record(&record);
        let mut count = 0;
        let mut prev = 0.0f32;
        for i in 0..1200 {
            let (o, yaw, _) = a.advance(1.0 / 60.0, i as f32 / 60.0, 0.0, 0.0);
            let v = if matches!(mode, GaitMode::Airship) {
                yaw
            } else {
                o.y
            };
            if v * prev < 0.0 {
                count += 1;
            }
            if v != 0.0 {
                prev = v;
            }
        }
        count
    }

    #[test]
    fn authored_sway_frequency_paces_every_vehicle_profile() {
        // #878: the skiff buzz and airship drift ran at fixed veh::*
        // frequencies, so the Idle-motion "Sway frequency" slider did
        // nothing on those presets. All three vehicle profiles must now
        // oscillate faster when the record's frequency rises.
        for mode in [GaitMode::Skiff, GaitMode::Airship, GaitMode::Boat] {
            let slow = idle_sign_changes(mode, 0.8);
            let fast = idle_sign_changes(mode, 2.4);
            assert!(
                slow >= 1,
                "{mode:?}: nominal frequency must visibly oscillate"
            );
            assert!(
                fast > slow,
                "{mode:?}: tripled sway frequency must oscillate faster \
                 (got {slow} → {fast} sign changes)"
            );
        }
    }

    #[test]
    fn zero_sway_frequency_stills_the_skiff_and_airship() {
        // 0 Hz is an authored "off": no shiver, no drift. (The boat
        // deliberately floors its swell - a hull always rides water.)
        assert_eq!(idle_sign_changes(GaitMode::Skiff, 0.0), 0);
        assert_eq!(idle_sign_changes(GaitMode::Airship, 0.0), 0);
    }

    /// #1381 proof 3. A boat record PUBLISHED before the port keeps the
    /// list she was published with.
    ///
    /// The standing no-migration rule means an old record arrives with the
    /// craft-blind derivation's 5-20 degrees in the angular field, which
    /// before #1381 was her head-turn variance and meant nothing to a boat
    /// at all. `BOAT_LIST_FRACTION` is chosen so that reading it as a list
    /// lands inside the band she already had (1.0-5.0 degrees), and this is
    /// the claim: 1.2 to 4.8 degrees, end to end.
    #[test]
    fn an_old_boat_record_keeps_a_list_inside_the_band_she_had() {
        // The tolerance is the degrees-radians-degrees round trip's own,
        // not slack in the claim: 5.0 x 0.24 comes back as 1.1999999 in f32.
        for degrees in [5.0_f32, 12.5, 20.0] {
            let list = boat_list(degrees).to_degrees();
            assert!(
                (1.2 - 1e-4..=4.8 + 1e-4).contains(&list),
                "an old boat carrying {degrees} degrees lists {list:.4}, outside 1.2..4.8"
            );
        }
        // ...and the ends are exactly the fraction, so the sentence above
        // is arithmetic rather than a coincidence of three samples.
        assert!((boat_list(5.0).to_degrees() - 1.2).abs() < 1e-4);
        assert!((boat_list(20.0).to_degrees() - 4.8).abs() < 1e-4);
    }

    /// #1381. Which way a skiff leans is her mass's answer, and the blend
    /// between the two is smooth, monotone and saturated at both ends.
    #[test]
    fn a_light_skiff_leans_in_a_heavy_one_rolls_out_and_the_change_is_smooth() {
        let lo = veh::BANK_LEANS_IN_BELOW_KG;
        let hi = veh::BANK_ROLLS_OUT_ABOVE_KG;
        // Saturated outside, and exactly +-1 so a craft clear of the blend
        // gets her whole lean rather than a fraction of it.
        assert_eq!(skiff_bank_sign(0.0), 1.0);
        assert_eq!(skiff_bank_sign(lo), 1.0);
        assert_eq!(skiff_bank_sign(hi), -1.0);
        assert_eq!(skiff_bank_sign(5_000.0), -1.0);
        // Monotone through the blend, and flat at both edges (smoothstep),
        // so dragging the Mass slider across it has no visible kink.
        let mut prev = 2.0;
        for i in 0..=100 {
            let m = lo + (hi - lo) * i as f32 / 100.0;
            let s = skiff_bank_sign(m);
            assert!(s <= prev + 1e-6, "the blend must not go back on itself");
            prev = s;
        }
        assert!(
            skiff_bank_sign((lo + hi) * 0.5).abs() < 1e-6,
            "flat in the middle"
        );

        // And the sign reaches the lean itself, both ways.
        let (clamp, yaw, speed) = (0.3_f32, 1.0_f32, 8.0_f32);
        assert!(skiff_bank(yaw, speed, clamp, 1.0) > 0.0);
        assert!(skiff_bank(yaw, speed, clamp, -1.0) < 0.0);
        assert_eq!(
            skiff_bank(yaw, speed, clamp, 1.0),
            -skiff_bank(yaw, speed, clamp, -1.0),
            "the direction is the only thing the sign changes"
        );
    }

    /// #1381. The lean direction is refreshed from the record like
    /// everything else, so the profile a peer renders follows the mass a
    /// peer receives.
    #[test]
    fn the_lean_direction_comes_off_the_record() {
        let mut a = anim_mode(GaitMode::Skiff);
        assert_eq!(
            a.bank_sign, 1.0,
            "a skiff leans in until a record says otherwise"
        );

        let mut record = AvatarRecord::default_for_did("did:plc:bank-sign");
        let at = |kg: f32| crate::pds::CarParams {
            mass: crate::pds::Fp(kg),
            ..Default::default()
        };
        record.locomotion = at(veh::BANK_ROLLS_OUT_ABOVE_KG + 100.0).into_config();
        a.refresh_from_record(&record);
        assert_eq!(a.bank_sign, -1.0, "a heavy skiff rolls out");

        record.locomotion = at(veh::BANK_LEANS_IN_BELOW_KG - 100.0).into_config();
        a.refresh_from_record(&record);
        assert_eq!(a.bank_sign, 1.0, "...and a light one leans back in");
    }

    #[test]
    fn record_gait_overrides_seeded_amplitudes() {
        let mut record = AvatarRecord::default_for_did("did:plc:someone-else");
        // The seeded chassis family (and thus locomotion) varies with the
        // DID - pin the humanoid preset so the cadence-hint assertion
        // doesn't depend on the dice.
        record.locomotion = crate::pds::HumanoidParams::default().into_config();
        let gp = record.gait.as_mut().expect("seeded default carries gait");
        gp.step_bounce_amplitude = crate::pds::Fp(0.123);
        gp.idle_sway_amplitude = crate::pds::Fp(0.045);

        let mut a = anim();
        a.refresh_from_record(&record);
        assert_eq!(a.gait.step_bounce_amplitude, 0.123);
        assert_eq!(a.gait.idle_sway_amplitude, 0.045);
        // The humanoid record also supplies the cadence hint (#877).
        assert!(a.walk_speed_hint.is_some());
    }

    #[test]
    fn recordless_refresh_keeps_seeded_amplitudes() {
        let mut record = AvatarRecord::default_for_did("did:plc:someone-else");
        record.gait = None;
        let mut a = anim();
        let seeded = a.gait;
        a.refresh_from_record(&record);
        assert_eq!(a.gait.step_bounce_amplitude, seeded.step_bounce_amplitude);
        assert_eq!(a.intensity, 1.0);
    }

    #[test]
    fn zero_intensity_stills_the_avatar_completely() {
        let mut record = AvatarRecord::default_for_did("did:plc:still");
        record.gait.as_mut().unwrap().idle_intensity = crate::pds::Fp(0.0);
        let mut a = anim();
        a.refresh_from_record(&record);
        for i in 0..300 {
            let (o, yaw, roll) = a.advance(1.0 / 60.0, i as f32 / 60.0, 3.0, 0.5);
            assert_eq!(o, Vec3::ZERO);
            assert_eq!(yaw, 0.0);
            assert_eq!(roll, 0.0);
        }
    }

    #[test]
    fn tuned_walk_speed_reaches_full_cadence_instead_of_sliding() {
        // #877: with walk_speed tuned far above the seeded nominal, the
        // old formula capped footfalls at 1.6× cadence while the avatar
        // covered 2.5× the ground - reading as a slide. The hint re-bases
        // the ratio on the tuned speed, so full speed = authored cadence.
        let mut record = AvatarRecord::default_for_did("did:plc:sprinter");
        let p = crate::pds::HumanoidParams {
            walk_speed: crate::pds::Fp(10.0),
            ..Default::default()
        };
        record.locomotion = p.into_config();
        let mut a = anim();
        a.refresh_from_record(&record);

        let dt = 1.0 / 60.0;
        let before = a.phase;
        a.advance(dt, 0.0, 10.0, 0.0);
        let rate = (a.phase - before) / dt;
        assert!(
            (rate - a.gait.step_cadence).abs() < 1e-3,
            "at tuned walk speed the phase advances at exactly the cadence \
             (got {rate}, want {})",
            a.gait.step_cadence
        );
    }

    #[test]
    fn airplane_and_unknown_have_no_gait_profile() {
        use crate::pds::AirplaneParams;
        let airplane = LocomotionConfig::Airplane(Box::<AirplaneParams>::default());
        assert_eq!(GaitMode::for_locomotion(&airplane), None);
        assert_eq!(GaitMode::for_locomotion(&LocomotionConfig::Unknown), None);
    }
}
