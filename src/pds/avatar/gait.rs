//! Gait / idle-motion parameters - the record-side counterpart of the
//! seeded [`AvatarGait`] derivation.
//!
//! Historically the idle-motion amplitudes were derived from the owner's
//! DID on every peer and were not part of the avatar record at all
//! (#659/#797). This struct makes them authorable: an avatar record MAY
//! carry a `gait` section; when it is absent every peer falls back to the
//! DID-seeded derivation exactly as before, so pre-existing records keep
//! their published look without migration.

use super::locomotion::clamp_pos;
use crate::pds::types::Fp;
use crate::seeded::AvatarGait;
use serde::{Deserialize, Serialize};

/// What a boat's list is, per metre of `idle_sway_amplitude`, in radians
/// - the list a SLOOP has, which every other hull's is a multiple of.
///
/// # Why these numbers and laws live beside the record and not beside the
/// profile that animates with them
///
/// They are the translation between a record FIELD and a motion, so both
/// ends need them: `player::gait` reads a record and animates, and
/// `vehicles::seeded_gait` decides what a seeded craft's record
/// should say in order to move a given way. `player` already depends on
/// `pds` everywhere, and nothing under `pds` reaches the other way, so the
/// definitions sit here and `player::gait::veh` names them. Moving them the
/// other way would make the record layer depend on the runtime.
pub(crate) const BOAT_ROLL: f32 = 3.5;

/// A boat's list as a fraction of [`GaitParams::head_turn_variance_degrees`]
/// (#1381).
///
/// The angular field is each profile's angular RANGE: the humanoid's head
/// turn, the airship's nose wander, the boat's list and the skiff's bank
/// clamp. Before #1381 a boat took her heave AND her list from the one
/// `idle_sway_amplitude`, so a scow that follows the surface while barely
/// listing could not be written at all.
///
/// The fraction is what keeps an OLD record looking like itself: a boat
/// published before the port carries 5-20 degrees there, from the
/// craft-blind derivation, and 0.24 of that is 1.2-4.8 degrees of list
/// against the 1.0-5.0 she has today.
pub(crate) const BOAT_LIST_FRACTION: f32 = 0.24;

/// The skiff shiver pace (Hz) that [`NOMINAL_SWAY_HZ`] reproduces - the
/// historical family-wide "idling-engine buzz", and the roadster's own
/// until #1400 turned every seeded skiff down to 2.25-5.1 Hz. It stays the
/// law's anchor, because a published record's frequency is read against it.
pub(crate) const SKIFF_SHIVER_HZ: f32 = 9.0;

/// Midpoint of the seeded `idle_sway_frequency` range (0.4-1.2 Hz).
///
/// The skiff and airship profiles have characteristic frequencies of their
/// own - engine buzz, lazy drift - far from the human sway band, so they
/// consume the authored frequency as a RATIO against this nominal (#878).
/// It is also how a per-type engine pace is written into a record with no
/// new field: `vehicles::seeded_gait` picks the frequency that lands
/// the buzz on the engine's own hertz.
pub(crate) const NOMINAL_SWAY_HZ: f32 = 0.8;

/// Below this mass (kg) a skiff leans INTO her corner, and above
/// [`BANK_ROLLS_OUT_ABOVE_KG`] she rolls OUT of it, blending smoothly
/// between (#1381). See [`skiff_bank_sign`].
///
/// # Where the two numbers come from
///
/// The measured GAP between the roadster's mass band and the wagon's,
/// over seeds 0..4000 at the ported feels
/// (`vehicles::tests::audit_the_skiff_mass_bands`):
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
pub(crate) const BANK_LEANS_IN_BELOW_KG: f32 = 1_060.0;
/// The other end of that blend.
pub(crate) const BANK_ROLLS_OUT_ABOVE_KG: f32 = 1_105.0;

/// The boat profile's list amplitude in radians, read off the record's
/// angular field (#1381).
///
/// The one place that field's boat meaning is stated, so the seeded
/// derivation and the profile cannot drift: `vehicles::seeded_gait`
/// writes through exactly this.
pub(crate) fn boat_list(angular_degrees: f32) -> f32 {
    (angular_degrees * BOAT_LIST_FRACTION).to_radians()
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
    let lo = BANK_LEANS_IN_BELOW_KG;
    let hi = BANK_ROLLS_OUT_ABOVE_KG;
    let t = ((mass - lo) / (hi - lo)).clamp(0.0, 1.0);
    // Smoothstep, so the derivative is zero at both ends: a mass dragged
    // through the band crosses without a visible kink at either edge.
    let s = t * t * (3.0 - 2.0 * t);
    1.0 - 2.0 * s
}

/// Authorable idle-motion tuning, mirroring the five seeded
/// [`AvatarGait`] fields plus an overall intensity multiplier that lets
/// a chassis wallow theatrically or sit near-still without re-tuning
/// every amplitude. Consumed by `player::gait` for whichever idle
/// profile the locomotion preset selects (humanoid sway, boat heave,
/// airship drift, skiff shiver).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GaitParams {
    /// Walking step cadence (steps / sec). Humanoid profile only.
    pub step_cadence: Fp,
    /// Vertical bounce per step (m). Humanoid profile only.
    pub step_bounce_amplitude: Fp,
    /// Idle-sway frequency (Hz). Also paces the boat swell.
    pub idle_sway_frequency: Fp,
    /// Idle-sway amplitude (m). Vehicle profiles scale their heave /
    /// shiver from this.
    pub idle_sway_amplitude: Fp,
    /// Idle head-turn / nose-wander range (degrees, ± from forward).
    pub head_turn_variance_degrees: Fp,
    /// Overall idle-motion intensity multiplier applied to the composed
    /// offsets (1.0 = authored amplitudes, 0.0 = perfectly still).
    pub idle_intensity: Fp,
    /// How far a rotorcraft leans into its motion (degrees, the most it
    /// tips; 0 = it never does), #1612: the nose dips flying forward, the
    /// craft banks into a turn and rolls toward a strafe, as a helicopter
    /// tips its rotor where it is going. The Helicopter preset's physics
    /// pushes its chassis level - the lean is drawn on the visual root - so
    /// a record says it here. Airships keep 0 and move as they always did;
    /// absent from the wire at 0, so every record published before it keeps
    /// its bytes.
    #[serde(default, skip_serializing_if = "Fp::is_wire_zero")]
    pub lean_degrees: Fp,
}

impl GaitParams {
    /// The gait a record without an explicit `gait` section exhibits -
    /// the DID/seed derivation shared with
    /// [`AvatarGait::for_seed`](crate::seeded::AvatarGait::for_seed).
    /// Also the re-roll path: same seed, same gait on every peer.
    pub fn for_seed(seed: u64) -> Self {
        let g = AvatarGait::for_seed(seed);
        Self {
            step_cadence: Fp(g.step_cadence),
            step_bounce_amplitude: Fp(g.step_bounce_amplitude),
            idle_sway_frequency: Fp(g.idle_sway_frequency),
            idle_sway_amplitude: Fp(g.idle_sway_amplitude),
            head_turn_variance_degrees: Fp(g.head_turn_variance_degrees),
            idle_intensity: Fp::ONE,
            lean_degrees: Fp::ZERO,
        }
    }

    /// The runtime amplitude struct `player::gait` animates with. The
    /// intensity multiplier stays separate - it scales the composed
    /// offsets, not the individual amplitudes, so cadence maths keep
    /// reading the authored values.
    pub fn to_runtime(&self) -> AvatarGait {
        AvatarGait {
            step_cadence: self.step_cadence.0,
            step_bounce_amplitude: self.step_bounce_amplitude.0,
            idle_sway_frequency: self.idle_sway_frequency.0,
            idle_sway_amplitude: self.idle_sway_amplitude.0,
            head_turn_variance_degrees: self.head_turn_variance_degrees.0,
        }
    }

    /// In-place numeric clamp, same contract as
    /// [`LocomotionPreset::sanitize`](super::locomotion::LocomotionPreset::sanitize).
    /// Ranges deliberately extend past the seeded derivation's so an
    /// author can push amplitudes the dice never roll, while still
    /// keeping a hostile record from driving the visual root to
    /// absurdity.
    pub fn sanitize(&mut self) {
        self.step_cadence = clamp_pos(self.step_cadence, 0.2, 6.0);
        self.step_bounce_amplitude = clamp_pos(self.step_bounce_amplitude, 0.0, 0.3);
        self.idle_sway_frequency = clamp_pos(self.idle_sway_frequency, 0.0, 3.0);
        self.idle_sway_amplitude = clamp_pos(self.idle_sway_amplitude, 0.0, 0.2);
        self.head_turn_variance_degrees = clamp_pos(self.head_turn_variance_degrees, 0.0, 60.0);
        self.idle_intensity = clamp_pos(self.idle_intensity, 0.0, 3.0);
        self.lean_degrees = clamp_pos(self.lean_degrees, 0.0, MAX_LEAN_DEGREES);
    }
}

/// The most a record may lean a rotorcraft into its motion (degrees): a
/// helicopter hard over in a turn, and short of a visual root lying on its
/// side.
pub(crate) const MAX_LEAN_DEGREES: f32 = 45.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_params_match_the_avatar_gait_derivation() {
        let seed = crate::seeded::fnv1a_64("did:plc:gait-record-test");
        let p = GaitParams::for_seed(seed);
        let g = AvatarGait::for_seed(seed);
        assert_eq!(p.step_cadence.0, g.step_cadence);
        assert_eq!(p.step_bounce_amplitude.0, g.step_bounce_amplitude);
        assert_eq!(p.idle_sway_frequency.0, g.idle_sway_frequency);
        assert_eq!(p.idle_sway_amplitude.0, g.idle_sway_amplitude);
        assert_eq!(p.head_turn_variance_degrees.0, g.head_turn_variance_degrees);
        assert_eq!(p.idle_intensity, Fp::ONE);
    }

    #[test]
    fn seeded_params_survive_sanitize_unchanged() {
        for s in 0u64..32 {
            let p = GaitParams::for_seed(s.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut q = p.clone();
            q.sanitize();
            assert_eq!(p, q, "seeded values must sit inside the clamp ranges");
        }
    }

    #[test]
    fn sanitize_collapses_hostile_values() {
        let mut p = GaitParams {
            step_cadence: Fp(f32::NAN),
            step_bounce_amplitude: Fp(1e9),
            idle_sway_frequency: Fp(-5.0),
            idle_sway_amplitude: Fp(f32::INFINITY),
            head_turn_variance_degrees: Fp(1e6),
            idle_intensity: Fp(-1.0),
            lean_degrees: Fp(f32::NAN),
        };
        p.sanitize();
        assert_eq!(p.step_cadence.0, 0.2);
        assert_eq!(p.step_bounce_amplitude.0, 0.3);
        assert_eq!(p.idle_sway_frequency.0, 0.0);
        assert_eq!(p.idle_sway_amplitude.0, 0.0);
        assert_eq!(p.head_turn_variance_degrees.0, 60.0);
        assert_eq!(p.idle_intensity.0, 0.0);
        assert_eq!(p.lean_degrees.0, 0.0);
        p.lean_degrees = Fp(1e6);
        p.sanitize();
        assert_eq!(p.lean_degrees.0, MAX_LEAN_DEGREES);
    }

    /// The lean is an optional field (#1612), in all three directions: a
    /// record without one reads as 0, a record at 0 writes nothing (so every
    /// record published before it keeps its bytes), and a lean that is set
    /// survives the round trip.
    #[test]
    fn the_lean_is_absent_at_zero_and_survives_when_set() {
        let p = GaitParams::for_seed(7);
        let json = serde_json::to_value(&p).expect("serialises");
        assert!(
            json.get("lean_degrees").is_none(),
            "a gait that does not lean writes no lean: {json}"
        );
        // Compared as the wire holds it: every field is a ten-thousandth
        // grid there, which the seeded floats are not.
        let back: GaitParams = serde_json::from_value(json.clone()).expect("reads back");
        assert_eq!(back.lean_degrees, Fp::ZERO, "no field reads as no lean");
        assert_eq!(serde_json::to_value(&back).expect("serialises"), json);

        let leaning = GaitParams {
            lean_degrees: Fp(12.0),
            ..back
        };
        let json = serde_json::to_value(&leaning).expect("serialises");
        assert!(json.get("lean_degrees").is_some(), "{json}");
        let back: GaitParams = serde_json::from_value(json).expect("reads back");
        assert_eq!(back, leaning);
    }
}
