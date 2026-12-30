//! Vehicle proportion blueprint.
//!
//! Turns the seeded [`AvatarBody`] multiplier knobs (plus a vehicle
//! [`VehicleStance`] register sampled the way the body samples its
//! [`StylizationTier`](super::body::StylizationTier)) into concrete
//! world-space DIMENSIONS for one vehicle chassis: a boat's seven numbers
//! (length, beam, freeboard, two sheer rises, draft, and the stance that
//! banded them), a skiff's eight, an airship's three, a helicopter's four.
//!
//! # Dimensions here, landmarks downstream
//!
//! A blueprint is deliberately NOT a set of mount anchors any more. Since
//! #1363 and #1364 a boat's and a skiff's landmarks - every trim line, every
//! mount, the deck edge, the beltline - are read off ONE PROFILE that the
//! craft type's own builder derives from these numbers (`HullProfile`,
//! `BodyPlan` in `overlands_vehicles`), which is what
//! stopped stacks and bows floating off mis-sized hulls (#782/#783) more
//! completely than a shared landmark ever did: there is now one surface to
//! read rather than two tables to keep in step. The AIRSHIP was the last
//! family to work the old way, its parts sizing themselves from a blueprint
//! of multipliers; since #1657 her craft type reads ONE hull profile too.
//!
//! Per-family structs behind the [`VehicleBlueprint`] enum, because the four
//! families share no dimension: a hull has a draft and a skiff has a
//! wheelbase. A chassis reads its own family's struct or nothing, and the
//! rigged humanoid family - whose body is a parametric `symbios-avatar`
//! record rather than primitives at all - yields `None`.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};

use super::body::AvatarBody;
use super::character::AvatarSeed;
use super::chassis::ChassisFamily;
use crate::seeded::scene::range_f32;

/// Sub-stream salt so the blueprint's stance + jitter draws are decorrelated
/// from every sibling avatar deriver (body, palette, outfit, …).
const VEHICLE_BLUEPRINT_SALT: u64 = 0x0EE1_C0DE_0EE1_C0DE;

/// The overall build register a vehicle is drawn in - the vehicle counterpart
/// of the humanoid [`StylizationTier`](super::body::StylizationTier). Sampled
/// first, then the continuous proportion knobs are banded by it so they
/// covary: a `Heavy` hull always arrives wide and tall-sided, never on a
/// racer's low narrow freeboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VehicleStance {
    /// Short and tall-for-its-length - a stubby tug / runabout.
    Compact,
    /// Long, low and narrow - a racer / cutter.
    Sleek,
    /// Wide and tall-sided - a hauler / barge.
    Heavy,
}

impl VehicleStance {
    /// Weighted seeded pick: Sleek 40 % / Heavy 30 % / Compact 30 %.
    fn sample(rng: &mut impl RngCore) -> Self {
        let roll = range_f32(rng, 0.0, 1.0);
        if roll < 0.40 {
            Self::Sleek
        } else if roll < 0.70 {
            Self::Heavy
        } else {
            Self::Compact
        }
    }

    /// `(length multiplier, length:beam ratio, freeboard fraction)` for a boat
    /// of this stance (#1363).
    ///
    /// The stance moves the hull **inside** the brief's reference bands
    /// (length:beam 3.2-3.8, freeboard 0.10-0.12 L) rather than scaling it out
    /// of them, so a Heavy hull is the beamiest, tallest-sided boat that is
    /// still a boat and a Sleek one the narrowest, lowest. The old factors
    /// multiplied a 2.6:1 nominal by up to 1.16 on the beam, which is how
    /// every seed arrived as a turtle shell.
    fn boat_factors(self) -> (f32, f32, f32) {
        match self {
            // Short, beamy and tall-sided - a stubby working launch.
            Self::Compact => (0.93, 3.30, 0.118),
            // Long, narrow and low - a cutter.
            Self::Sleek => (1.07, 3.75, 0.102),
            // Wide and deep-sided, but not short - a hauler.
            Self::Heavy => (0.98, 3.25, 0.118),
        }
    }

    /// `(length, fineness)` multipliers for an airship of this stance
    /// (#1657): moves her inside the agreed form, never out of it - a Compact
    /// ship is a little shorter and fuller, a Sleek one longer and slimmer, a
    /// Heavy one the fullest. Fineness is length over girth, so a factor
    /// under one is a FULLER hull.
    fn airship_factors(self) -> (f32, f32) {
        match self {
            Self::Compact => (0.96, 0.94),
            Self::Sleek => (1.04, 1.07),
            Self::Heavy => (1.00, 0.91),
        }
    }

    /// `(length, girth, boom)` multipliers for a helicopter of this stance
    /// (#1614): the owner's "stance shapes the cabin and boom" (#1613
    /// recommendation 6). Moves her inside the agreed form, never out of it -
    /// a Compact machine is a short, full cabin on a short boom, a Sleek one
    /// a long, slim cabin on a long boom, a Heavy one the fullest cabin.
    fn helicopter_factors(self) -> (f32, f32, f32) {
        match self {
            Self::Compact => (0.95, 1.04, 0.94),
            Self::Sleek => (1.05, 0.95, 1.06),
            Self::Heavy => (1.00, 1.08, 1.00),
        }
    }

    /// `(length, girth, cabin)` multipliers for an airplane of this stance
    /// (#1617, #1616 recommendation 8: the stance shapes the cabin's length
    /// and the fuselage's fullness). Moves her inside the agreed form - a
    /// Compact machine is short with a full fuselage and a short cabin, a
    /// Sleek one long and slim with a long one, a Heavy one the fullest.
    fn airplane_factors(self) -> (f32, f32, f32) {
        match self {
            Self::Compact => (0.95, 1.04, 0.92),
            Self::Sleek => (1.05, 0.95, 1.08),
            Self::Heavy => (1.00, 1.08, 1.02),
        }
    }

    /// `(length, width, height)` multipliers for a skiff of this stance
    /// (#1364).
    ///
    /// The stance moves the machine **inside** the brief's reference bands
    /// (wheelbase 0.62-0.66 L, wheel diameter 0.22-0.25 L, beltline about
    /// 0.30 L, overall height 0.36-0.42 L) rather than scaling it out of
    /// them, exactly as [`Self::boat_factors`] does for a hull. The old
    /// factors ran the length from 0.90 to 1.12 on top of an undamped body
    /// knob, which is a fleet spanning 1.7 m to 3.9 m - two different
    /// vehicles rather than one at two sizes.
    fn skiff_factors(self) -> (f32, f32, f32) {
        match self {
            // Short, narrow and tall-bodied - a stubby town runabout.
            Self::Compact => (0.94, 0.98, 1.05),
            // Long, low and lean - a racer.
            Self::Sleek => (1.06, 0.96, 0.95),
            // Wide and tall-sided, and not short - a hauler.
            Self::Heavy => (0.99, 1.08, 1.03),
        }
    }
}

/// Concrete boat proportions in **true metres**, with the hull's design
/// waterline at the origin and the bow at `+Z` (#1363).
///
/// Every field is a real dimension of a real small boat, inside the bands the
/// redesign brief set from reference craft: length:beam 3.2-3.8, freeboard
/// 0.10-0.12 of the length, sheer rising about 0.06 L at the stem and 0.025 L
/// at the transom, draft about 0.10 L. [`VehicleStance`] moves a hull *inside*
/// those bands rather than outside them, which is the difference between a
/// seeded fleet of boats and a seeded fleet of shapes: the old blueprint's
/// 2.6:1 length:beam and 20 %-of-length freeboard made every hull a turtle
/// shell, whatever the stance said (#1359 diagnosis).
///
/// No mount landmarks any more. They belonged to a part catalogue that seated
/// a deck, a mast and a funnel on guessed fractions of the hull; the
/// redesigned families read every station off their own `HullProfile`, which
/// is derived from exactly these numbers, so a trim line or a mast step cannot
/// drift from the hull it sits on.
#[derive(Clone, Copy, Debug)]
pub struct BoatBlueprint {
    pub stance: VehicleStance,
    /// Overall hull length, stem to transom (m) - the nominal every other
    /// dimension here is a fraction of.
    pub hull_len: f32,
    /// Maximum beam, full width (m).
    pub beam: f32,
    /// Deck-edge height above the design waterline at the sheer's lowest
    /// point (m).
    pub freeboard: f32,
    /// How much higher the deck edge runs at the stem than at that lowest
    /// point (m) - the sheer's forward rise.
    pub sheer_bow: f32,
    /// The same at the transom (m), always the smaller of the two: a boat's
    /// sheer sweeps up hardest forward.
    pub sheer_stern: f32,
    /// Depth of the deepest point of the underbody - the keel - below the
    /// waterline (m). What the craft's hover height is derived from, since a
    /// hovering boat has to clear the ground by its own draft (#1361).
    pub draft: f32,
}

impl BoatBlueprint {
    fn derive(body: &AvatarBody, rng: &mut ChaCha8Rng) -> Self {
        let stance = VehicleStance::sample(rng);
        let (len_f, beam_ratio, fb_frac) = stance.boat_factors();
        // Overall size rides the body height knob, DAMPED (#1363). Owner
        // decision 1 of the redesign is boats of about 2.6-3.0 m, and the
        // body knob swings +-30 %: taken raw it drew boats from 2.1 m to
        // 3.7 m, and the big end of that is the half of the fleet whose rig
        // the air-draft cap has to cut down, because the cap is an absolute
        // height above the ground and a 3.7 m hull cannot carry a
        // proportional mast through a 2.86 m gateway. Damping the knob keeps
        // "a bigger person sails a bigger boat" true without making a quarter
        // of the fleet under-rigged.
        let size = 1.0 + (body.height_scale - 1.0) * BODY_SIZE_DAMPING;
        // The beam ratio rides shoulder width - a broad-shouldered avatar
        // sails a beamier boat - and everything is clamped back into the
        // brief's bands afterwards, so a clamp corner is still a boat.
        let hull_len = NOMINAL_HULL_LEN * size * len_f * range_f32(rng, 0.96, 1.04);
        let ratio = (beam_ratio / body.shoulder_width_scale).clamp(3.2, 3.8);
        let freeboard = hull_len * (fb_frac * range_f32(rng, 0.97, 1.03)).clamp(0.10, 0.12);
        Self {
            stance,
            hull_len,
            beam: hull_len / ratio,
            freeboard,
            sheer_bow: hull_len * 0.060 * range_f32(rng, 0.92, 1.08),
            sheer_stern: hull_len * 0.025 * range_f32(rng, 0.92, 1.08),
            draft: hull_len * 0.100 * range_f32(rng, 0.95, 1.05),
        }
    }
}

/// Overall hull length (m) a nominal seeded boat is drawn at: airship class,
/// per owner decision 1 of the redesign (boats about 2.8 m against the
/// airship's 3.15 m then, and a 1.7 m person). Still a scale model of a
/// bigger craft - lit ports, no pilot - like the old airship's 0.9 m
/// gondola.
///
/// Since #1363 this is the length the parts are **authored** at as well, so
/// there is no scale bridge between the two any more: the boat assembler's
/// uniform root scale died with the legacy pipeline it was carrying.
pub const NOMINAL_HULL_LEN: f32 = 2.8;

/// How much of the body's +-30 % height knob a hull's or a machine's overall
/// length takes (#1363, #1364).
///
/// It exists for the BOAT, where it is load-bearing: the air-draft cap is an
/// absolute height above the ground, so an undamped fleet ran 2.12-3.74 m and
/// a quarter of it was visibly under-rigged. The skiff has no such cap, and
/// **measured over 40 000 skiff seeds the damping is a small effect there**:
/// 2.26-3.08 m damped against 2.09-3.28 undamped, with 58 % against 52 % of
/// the fleet inside owner decision 1's 2.5-2.8 m. Most of the skiff's spread
/// was taken out by narrowing its stance factors instead
/// ([`VehicleStance::skiff_factors`]). It is shared rather than split because
/// both families want the same thing of it and neither wants a different
/// number; if the owner would rather a bigger person drove a visibly bigger
/// car, the skiff can take the knob raw for the cost of that 6 %.
const BODY_SIZE_DAMPING: f32 = 0.45;

/// Concrete airship proportions in **true metres**, nose at `+Z` (#1657).
///
/// The helicopter's numbers for a hull: the agreed form (#1656) is ONE hull
/// profile every mount is read off, the length sets the scale it is drawn at
/// and the fineness - length over the greatest diameter - how full it is.
/// The nominal blueprint is the phase-1 prototype's proportion B exactly
/// (owner decision 3 of #1656): a 3.6 m hull at fineness 5.0, which a true
/// rigid airship's 6 to 8 would draw thin at play distance.
#[derive(Clone, Copy, Debug)]
pub struct AirshipBlueprint {
    pub stance: VehicleStance,
    /// The hull's nose tip to its tail tip (m) - the nominal every part's
    /// own size is a fraction of. Her mooring cone stands a little ahead of
    /// it and her rudders a little aft.
    pub length: f32,
    /// The hull's length over its greatest diameter: 5.0 is proportion B,
    /// and a smaller number is a FULLER hull.
    pub fineness: f32,
}

impl AirshipBlueprint {
    fn derive(body: &AvatarBody, rng: &mut ChaCha8Rng) -> Self {
        let stance = VehicleStance::sample(rng);
        let (len_f, fine_f) = stance.airship_factors();
        // Overall size rides the body height knob, damped as every other
        // craft's is, and is clamped to the band: 3.4-3.8 m, so a clamp
        // corner is still the ship the owner agreed.
        let size = 1.0 + (body.height_scale - 1.0) * BODY_SIZE_DAMPING;
        let length = (NOMINAL_AIRSHIP_LEN * size * len_f * range_f32(rng, 0.97, 1.03))
            .clamp(MIN_AIRSHIP_LEN, MAX_AIRSHIP_LEN);
        // A broad-shouldered avatar flies a fuller hull: a lower fineness.
        let fineness = (NOMINAL_AIRSHIP_FINENESS * fine_f
            / body.shoulder_width_scale.clamp(0.94, 1.06))
        .clamp(MIN_AIRSHIP_FINENESS, MAX_AIRSHIP_FINENESS);
        Self {
            stance,
            length,
            fineness,
        }
    }

    /// The prototype's proportion B, which the nominal seed draws - the
    /// blueprint a guard or a survey reaches for when it wants THE ship. Its
    /// stance is a placeholder: nothing past the derive reads one.
    pub const NOMINAL: Self = Self {
        stance: VehicleStance::Sleek,
        length: NOMINAL_AIRSHIP_LEN,
        fineness: NOMINAL_AIRSHIP_FINENESS,
    };

    /// The blueprint corners a seeded airship can reach: every clamp bound
    /// of the two numbers, crossed - what the family's guards sweep.
    pub fn corners() -> Vec<Self> {
        let mut out = Vec::new();
        for length in [MIN_AIRSHIP_LEN, MAX_AIRSHIP_LEN] {
            for fineness in [MIN_AIRSHIP_FINENESS, MAX_AIRSHIP_FINENESS] {
                out.push(Self {
                    stance: VehicleStance::Sleek,
                    length,
                    fineness,
                });
            }
        }
        out
    }
}

/// Hull length (m) a nominal seeded airship is drawn at, nose tip to tail
/// tip: proportion B of the phase-1 prototype (#1656 decision 3). Airship
/// class, like the rest of the fleet - a scale model of a far bigger ship,
/// lit windows and no crew.
pub const NOMINAL_AIRSHIP_LEN: f32 = 3.6;

/// The band a seed may move the hull's length in (m).
const MIN_AIRSHIP_LEN: f32 = 3.4;
const MAX_AIRSHIP_LEN: f32 = 3.8;

/// Proportion B's fineness, and the band a seed may move it in.
const NOMINAL_AIRSHIP_FINENESS: f32 = 5.0;
const MIN_AIRSHIP_FINENESS: f32 = 4.6;
const MAX_AIRSHIP_FINENESS: f32 = 5.4;

/// Concrete skiff proportions in **true metres**, with the bow at `+Z`
/// (#1364).
///
/// Every field is a real dimension of a real small car, inside the bands the
/// redesign brief set from reference machines: wheelbase 0.62-0.66 of the
/// length, wheel diameter 0.22-0.25 L, half-track about 0.21 L, beltline about
/// 0.30 L above the ground and an overall height of 0.36-0.42 L.
/// [`VehicleStance`] moves a machine *inside* those bands rather than outside
/// them.
///
/// No mount landmarks any more, and no `ride_y`. They belonged to a part
/// catalogue that seated a canopy at a fixed height only one of four chassis
/// ever reached; the redesigned family reads every station off its own
/// `BodyPlan`, which is
/// derived from exactly these numbers - including the axle line, which is now
/// simply the wheel radius above the ground and so cannot disagree with the
/// wheels standing on it.
#[derive(Clone, Copy, Debug)]
pub struct SkiffBlueprint {
    pub stance: VehicleStance,
    /// Overall length, bumper to tail (m) - the nominal every other dimension
    /// here is a fraction of.
    pub length: f32,
    /// Maximum **bodywork** width (m). Not the track: coachwork of this kind
    /// is far narrower than the wheels it stands between, which is most of
    /// what makes a machine read as a machine rather than as a slab.
    pub body_w: f32,
    /// Front to rear wheel-centre distance (m).
    pub wheelbase: f32,
    /// Wheel-centre to wheel-centre across the machine (m).
    pub track: f32,
    /// Wheel outer radius, tyre tread (m).
    pub wheel_r: f32,
    /// The bodywork's crown above the ground (m) - the beltline.
    pub beltline: f32,
    /// Overall height above the ground (m), screen included.
    pub height: f32,
}

impl SkiffBlueprint {
    fn derive(body: &AvatarBody, rng: &mut ChaCha8Rng) -> Self {
        let stance = VehicleStance::sample(rng);
        let (len_f, width_f, height_f) = stance.skiff_factors();
        // Overall size rides the body height knob, DAMPED by the same factor
        // a boat's length is (#1363). A skiff has no air-draft cap to answer
        // to, so the reason is owner decision 1 alone - "skiffs about 2.5-2.8
        // m" - and the knob swings +-30 %: taken raw it drew machines from
        // 1.7 m to 3.9 m, which is a scooter and a lorry rather than one car
        // at two sizes. Damped, the fleet sits where the decision put it and
        // "a bigger person drives a bigger car" stays true.
        let size = 1.0 + (body.height_scale - 1.0) * BODY_SIZE_DAMPING;
        let length = NOMINAL_BODY_LEN * size * len_f * range_f32(rng, 0.97, 1.03);
        // Width rides shoulder width and the wheels ride limb thickness, both
        // clamped back into the brief's bands afterwards, so a clamp corner is
        // still a car.
        let body_frac =
            (0.272 * width_f * body.shoulder_width_scale.clamp(0.92, 1.10)).clamp(0.250, 0.300);
        let track_frac = (0.420 * width_f).clamp(0.390, 0.455);
        let wheel_frac = (0.115 * body.limb_thickness_scale.clamp(0.92, 1.08)).clamp(0.110, 0.125);
        Self {
            stance,
            length,
            body_w: length * body_frac,
            wheelbase: length * (0.640 * range_f32(rng, 0.98, 1.02)).clamp(0.62, 0.66),
            track: length * track_frac,
            wheel_r: length * wheel_frac,
            beltline: length * (0.300 * height_f).clamp(0.285, 0.315),
            height: length * (0.372 * height_f).clamp(0.360, 0.420),
        }
    }
}

/// Overall length (m) a nominal seeded skiff is drawn at: airship class, per
/// owner decision 1 of the redesign (skiffs about 2.65 m against the airship's
/// 3.15 m then, and a 1.7 m person). Still a scale model of a bigger machine -
/// lit lamps, no driver - like the old airship's 0.9 m gondola.
///
/// Since #1364 this is the length the craft is **authored** at as well, so
/// there is no scale bridge between the two any more: the skiff assembler's
/// uniform root scale died with the legacy pipeline it was carrying, and the
/// skiff was the last family to hold one.
pub const NOMINAL_BODY_LEN: f32 = 2.65;

/// Concrete helicopter proportions in **true metres**, nose at `+Z`
/// (#1614).
///
/// Three numbers and the stance that banded them, because the agreed form
/// (#1613) is ONE pod profile that every mount is read off: the length sets
/// the scale it is drawn at, and the girth and the boom are the two ways the
/// owner asked a seed to move it - "stance shapes the cabin and boom". The
/// nominal blueprint is the utility prototype's proportion B exactly: a
/// 3.2 m fuselage, its cabin 22 % fuller than the first draft, its boom as
/// drawn - and every later type's prototype was drawn at it too, so each is
/// true metres there.
#[derive(Clone, Copy, Debug)]
pub struct HelicopterBlueprint {
    pub stance: VehicleStance,
    /// Nose to the station her type's length runs to (m) - the nominal
    /// every other dimension is a fraction of: the utility's tail boom's
    /// end, where her fin stands, and each later type's own (the coaxial's
    /// in her shroud, the tandem's ramp's end under her aft pylon). What she
    /// draws past it, or short of it, is her type's - the utility's fin,
    /// beacon and tail rotor a little aft, the tandem's tail light short of
    /// it - and a rotor's disc reaches past both ends.
    pub length: f32,
    /// How much fuller her cabin is than her type's profile: each pod
    /// section's radius, the cabin swelling mostly upward (1.22 is
    /// proportion B, every prototype's).
    pub girth: f32,
    /// How far her type stretches aft of her boom's root, over the
    /// prototype's, what stands forward of it unchanged: the utility's tail
    /// boom, the coaxial's tapering tail, the tandem's cabin between her
    /// rotors. A Sleek machine's runs longer and a Compact one's shorter.
    pub boom: f32,
}

impl HelicopterBlueprint {
    fn derive(body: &AvatarBody, rng: &mut ChaCha8Rng) -> Self {
        let stance = VehicleStance::sample(rng);
        let (len_f, girth_f, boom_f) = stance.helicopter_factors();
        // Overall size rides the body height knob, damped as a boat's and a
        // skiff's are (#1363), and is clamped to the owner's band (#1613
        // recommendation 6): 2.9-3.5 m, so a clamp corner is still the
        // machine the owner agreed.
        let size = 1.0 + (body.height_scale - 1.0) * BODY_SIZE_DAMPING;
        let length = (NOMINAL_FUSELAGE_LEN * size * len_f * range_f32(rng, 0.97, 1.03))
            .clamp(MIN_FUSELAGE_LEN, MAX_FUSELAGE_LEN);
        // A broad-shouldered avatar flies a fuller cabin.
        let girth = (NOMINAL_GIRTH * girth_f * body.shoulder_width_scale.clamp(0.94, 1.06))
            .clamp(MIN_GIRTH, MAX_GIRTH);
        let boom = (boom_f * range_f32(rng, 0.97, 1.03)).clamp(MIN_BOOM, MAX_BOOM);
        Self {
            stance,
            length,
            girth,
            boom,
        }
    }

    /// The prototype's proportion B, which the nominal seed draws - the
    /// blueprint a guard or a survey reaches for when it wants THE machine.
    pub const NOMINAL: Self = Self {
        stance: VehicleStance::Sleek,
        length: NOMINAL_FUSELAGE_LEN,
        girth: NOMINAL_GIRTH,
        boom: 1.0,
    };

    /// The blueprint corners a seeded helicopter can reach: every clamp
    /// bound of the three numbers, crossed - what the family's guards sweep.
    pub fn corners() -> Vec<Self> {
        let mut out = Vec::new();
        for length in [MIN_FUSELAGE_LEN, MAX_FUSELAGE_LEN] {
            for girth in [MIN_GIRTH, MAX_GIRTH] {
                for boom in [MIN_BOOM, MAX_BOOM] {
                    out.push(Self {
                        stance: VehicleStance::Sleek,
                        length,
                        girth,
                        boom,
                    });
                }
            }
        }
        out
    }
}

/// Fuselage length (m) a nominal seeded helicopter is drawn at, nose to boom
/// end: the prototype's proportion B (#1613), which the owner chose because
/// the first draft read as a toy beside the fleet. Airship class, like the
/// others: a scale model of a bigger machine, lit doors and no pilot.
pub const NOMINAL_FUSELAGE_LEN: f32 = 3.2;

/// The owner's band for a seeded helicopter's fuselage (m), #1613
/// recommendation 6.
const MIN_FUSELAGE_LEN: f32 = 2.9;
const MAX_FUSELAGE_LEN: f32 = 3.5;

/// The cabin girth of proportion B over the first draft, and the band a seed
/// may move it in.
const NOMINAL_GIRTH: f32 = 1.22;
const MIN_GIRTH: f32 = 1.12;
const MAX_GIRTH: f32 = 1.34;

/// The band a seed may stretch or shorten the tail boom in.
const MIN_BOOM: f32 = 0.92;
const MAX_BOOM: f32 = 1.08;

/// Concrete airplane proportions in **true metres**, nose at `+Z` (#1617).
///
/// The helicopter's three numbers for a fixed-wing: the agreed form (#1616)
/// is ONE fuselage profile every mount is read off, the length sets the
/// scale it is drawn at, and the girth and the cabin are the two ways the
/// owner asked a seed to move it. The nominal blueprint is the prototype's
/// proportion C exactly: a 3.19 m airframe, its fuselage 18 % fuller than
/// a true light monoplane's, its cabin as drawn.
#[derive(Clone, Copy, Debug)]
pub struct AirplaneBlueprint {
    pub stance: VehicleStance,
    /// Spinner to rudder (m) - the nominal every other dimension is a
    /// fraction of, and her box's length. Her wings span further, each
    /// type's her own: the high-wing's half as far again, the racer's about
    /// as far.
    pub length: f32,
    /// How much fuller her fuselage is than a true light monoplane's: each
    /// section's radius, the fuselage swelling upward off its belly (1.18
    /// is proportion C).
    pub girth: f32,
    /// The cabin's length over the prototype's, the cowl and the tail cone
    /// unchanged: a Sleek machine's runs longer and a Compact one's shorter.
    pub cabin: f32,
}

impl AirplaneBlueprint {
    fn derive(body: &AvatarBody, rng: &mut ChaCha8Rng) -> Self {
        let stance = VehicleStance::sample(rng);
        let (len_f, girth_f, cabin_f) = stance.airplane_factors();
        // Overall size rides the body height knob, damped as every other
        // craft's is, and is clamped to the owner's band (#1616
        // recommendation 8): 2.9-3.5 m.
        let size = 1.0 + (body.height_scale - 1.0) * BODY_SIZE_DAMPING;
        let length = (NOMINAL_AIRFRAME_LEN * size * len_f * range_f32(rng, 0.97, 1.03))
            .clamp(MIN_AIRFRAME_LEN, MAX_AIRFRAME_LEN);
        // A broad-shouldered avatar flies a fuller fuselage.
        let girth =
            (NOMINAL_AIRPLANE_GIRTH * girth_f * body.shoulder_width_scale.clamp(0.94, 1.06))
                .clamp(MIN_AIRPLANE_GIRTH, MAX_AIRPLANE_GIRTH);
        let cabin = (cabin_f * range_f32(rng, 0.97, 1.03)).clamp(MIN_CABIN, MAX_CABIN);
        Self {
            stance,
            length,
            girth,
            cabin,
        }
    }

    /// The prototype's proportion C, which the nominal seed draws - the
    /// blueprint a guard or a survey reaches for when it wants THE machine.
    /// Its stance is a placeholder, as the corners' is: proportion C is no
    /// stance's factors, and nothing past the derive reads one.
    pub const NOMINAL: Self = Self {
        stance: VehicleStance::Sleek,
        length: NOMINAL_AIRFRAME_LEN,
        girth: NOMINAL_AIRPLANE_GIRTH,
        cabin: 1.0,
    };

    /// The blueprint corners a seeded airplane can reach: every clamp bound
    /// of the three numbers, crossed - what the family's guards sweep.
    pub fn corners() -> Vec<Self> {
        let mut out = Vec::new();
        for length in [MIN_AIRFRAME_LEN, MAX_AIRFRAME_LEN] {
            for girth in [MIN_AIRPLANE_GIRTH, MAX_AIRPLANE_GIRTH] {
                for cabin in [MIN_CABIN, MAX_CABIN] {
                    out.push(Self {
                        stance: VehicleStance::Sleek,
                        length,
                        girth,
                        cabin,
                    });
                }
            }
        }
        out
    }
}

/// Airframe length (m) a nominal seeded airplane is drawn at, spinner to
/// rudder: the prototype's proportion C (#1616), which the owner chose
/// over the true one, which read spindly under its wing, and over one a
/// tenth larger, which spanned 5.2 m. Airship class, like the others: a
/// scale model of a bigger machine, lit windows and no pilot.
pub const NOMINAL_AIRFRAME_LEN: f32 = 3.19;

/// The owner's band for a seeded airplane's airframe (m), #1616
/// recommendation 8.
const MIN_AIRFRAME_LEN: f32 = 2.9;
const MAX_AIRFRAME_LEN: f32 = 3.5;

/// The fuselage girth of proportion C over a true light monoplane's, and
/// the band a seed may move it in.
const NOMINAL_AIRPLANE_GIRTH: f32 = 1.18;
const MIN_AIRPLANE_GIRTH: f32 = 1.10;
const MAX_AIRPLANE_GIRTH: f32 = 1.28;

/// The band a seed may lengthen or shorten the cabin in.
const MIN_CABIN: f32 = 0.90;
const MAX_CABIN: f32 = 1.10;

/// Per-family vehicle proportion blueprint. One variant per chassis that has
/// been wired to the shared-landmark system; [`VehicleBlueprint::from_seed`]
/// yields `None` for a chassis without one yet (and for the humanoid).
#[derive(Clone, Copy, Debug)]
pub enum VehicleBlueprint {
    Boat(BoatBlueprint),
    Airship(AirshipBlueprint),
    Skiff(SkiffBlueprint),
    Helicopter(HelicopterBlueprint),
    Airplane(AirplaneBlueprint),
}

impl VehicleBlueprint {
    /// Derive the blueprint for a seed's chassis, or `None` if that chassis
    /// has no vehicle blueprint (humanoid, or a family not yet wired).
    pub fn from_seed(seed: impl Into<AvatarSeed>) -> Option<Self> {
        let seed = seed.into();
        Self::from_body(
            &AvatarBody::for_seed(seed.shape()),
            seed.character.chassis,
            seed.shape(),
        )
    }

    /// Derive from an already-sampled [`AvatarBody`] + chassis. `seed` opens
    /// the blueprint's own salted jitter stream (kept distinct from the body
    /// deriver's stream so the two never entangle).
    pub fn from_body(body: &AvatarBody, chassis: ChassisFamily, seed: u64) -> Option<Self> {
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ VEHICLE_BLUEPRINT_SALT);
        match chassis {
            ChassisFamily::Boat => Some(Self::Boat(BoatBlueprint::derive(body, &mut rng))),
            ChassisFamily::Airship => Some(Self::Airship(AirshipBlueprint::derive(body, &mut rng))),
            ChassisFamily::Skiff => Some(Self::Skiff(SkiffBlueprint::derive(body, &mut rng))),
            ChassisFamily::Helicopter => Some(Self::Helicopter(HelicopterBlueprint::derive(
                body, &mut rng,
            ))),
            ChassisFamily::Airplane => {
                Some(Self::Airplane(AirplaneBlueprint::derive(body, &mut rng)))
            }
            // Rigged: no parts to size (#1060).
            ChassisFamily::Humanoid
            | ChassisFamily::Beast
            | ChassisFamily::Winged
            | ChassisFamily::Dinosaur
            | ChassisFamily::Bug => None,
        }
    }

    /// The boat blueprint, if this is a boat.
    pub fn boat(&self) -> Option<&BoatBlueprint> {
        match self {
            Self::Boat(b) => Some(b),
            _ => None,
        }
    }

    /// The airship blueprint, if this is an airship.
    pub fn airship(&self) -> Option<&AirshipBlueprint> {
        match self {
            Self::Airship(a) => Some(a),
            _ => None,
        }
    }

    /// The skiff blueprint, if this is a skiff.
    pub fn skiff(&self) -> Option<&SkiffBlueprint> {
        match self {
            Self::Skiff(s) => Some(s),
            _ => None,
        }
    }

    /// The helicopter blueprint, if this is a helicopter.
    pub fn helicopter(&self) -> Option<&HelicopterBlueprint> {
        match self {
            Self::Helicopter(h) => Some(h),
            _ => None,
        }
    }

    /// The airplane blueprint, if this is an airplane.
    pub fn airplane(&self) -> Option<&AirplaneBlueprint> {
        match self {
            Self::Airplane(a) => Some(a),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a = VehicleBlueprint::from_seed(4242);
        let b = VehicleBlueprint::from_seed(4242);
        assert_eq!(
            a.and_then(|x| x.boat().map(|b| (b.hull_len, b.beam))),
            b.and_then(|x| x.boat().map(|b| (b.hull_len, b.beam)))
        );
    }

    #[test]
    fn every_vehicle_gets_its_family_blueprint_and_humanoids_do_not() {
        for s in 0u64..200 {
            let bp = VehicleBlueprint::from_seed(s);
            match ChassisFamily::for_seed(s) {
                ChassisFamily::Boat => {
                    assert!(
                        bp.and_then(|b| b.boat().copied()).is_some(),
                        "seed {s} boat"
                    );
                }
                ChassisFamily::Airship => {
                    assert!(
                        bp.and_then(|b| b.airship().copied()).is_some(),
                        "seed {s} airship"
                    );
                }
                ChassisFamily::Skiff => {
                    assert!(
                        bp.and_then(|b| b.skiff().copied()).is_some(),
                        "seed {s} skiff"
                    );
                }
                ChassisFamily::Helicopter => {
                    assert!(
                        bp.and_then(|b| b.helicopter().copied()).is_some(),
                        "seed {s} helicopter"
                    );
                }
                ChassisFamily::Airplane => {
                    assert!(
                        bp.and_then(|b| b.airplane().copied()).is_some(),
                        "seed {s} airplane"
                    );
                }
                ChassisFamily::Humanoid
                | ChassisFamily::Beast
                | ChassisFamily::Winged
                | ChassisFamily::Dinosaur
                | ChassisFamily::Bug => {
                    assert!(bp.is_none(), "seed {s}: a rigged body got a blueprint")
                }
            }
        }
    }

    #[test]
    fn boat_dims_stay_in_sane_range() {
        // Every boat seed must land inside a band that keeps the hull a
        // believable, sanitiser-safe size (no zero/exploded dimensions).
        let mut seen = 0;
        for s in 0u64..600 {
            let Some(b) = VehicleBlueprint::from_seed(s).and_then(|bp| bp.boat().copied()) else {
                continue;
            };
            // True metres since #1363, around a 2.8 m nominal. Owner decision
            // 1 of the redesign is "boats about 2.6-3.0 m", and the damped
            // body knob plus the stance land three quarters of the fleet in
            // 2.6-3.0 with the tails inside this: no seed is a dinghy and none
            // is a ship.
            assert!(
                (2.2..=3.4).contains(&b.hull_len),
                "seed {s} len {}",
                b.hull_len
            );
            // The brief's reference bands (#1363 item 7), which the stance
            // moves a hull INSIDE rather than out of. A clamp corner is still
            // a boat.
            // A hair of tolerance on the clamp boundaries: the ratio is
            // clamped and then divided back out of the beam, so a seed sitting
            // exactly on a bound comes back a float ulp outside it.
            const EPS: f32 = 1e-4;
            let ratio = b.hull_len / b.beam;
            assert!(
                (3.2 - EPS..=3.8 + EPS).contains(&ratio),
                "seed {s}: length:beam {ratio} is outside the band"
            );
            let fb = b.freeboard / b.hull_len;
            assert!(
                (0.10 - EPS..=0.12 + EPS).contains(&fb),
                "seed {s}: freeboard {fb} of the length is outside the band"
            );
            assert!(
                b.sheer_bow > b.sheer_stern && b.sheer_stern > 0.0,
                "seed {s}: a boat's sheer sweeps up hardest forward"
            );
            let draft = b.draft / b.hull_len;
            assert!(
                (0.09..=0.11).contains(&draft),
                "seed {s}: draft {draft} of the length is outside the band"
            );
            seen += 1;
        }
        assert!(seen > 20, "too few boats sampled: {seen}");
    }

    #[test]
    fn skiff_dims_stay_in_sane_range() {
        // Every skiff seed lands inside the #1364 brief's reference bands, in
        // true metres around a 2.65 m nominal. Measured over 40 000 seeds the
        // fleet runs 2.26-3.08 m with the median exactly on the nominal and
        // the 5th-95th at 2.39-2.94; this is that band with room for the tails
        // a smaller sample does not reach.
        let mut seen = 0;
        for s in 0u64..600 {
            let Some(b) = VehicleBlueprint::from_seed(s).and_then(|bp| bp.skiff().copied()) else {
                continue;
            };
            assert!(
                (2.1..=3.2).contains(&b.length),
                "seed {s} length {}",
                b.length
            );
            // A hair of tolerance on the clamp boundaries: each fraction is
            // clamped and then multiplied back out by the length, so a seed
            // sitting exactly on a bound comes back a float ulp outside it.
            const EPS: f32 = 1e-4;
            for (what, got, lo, hi) in [
                ("wheelbase", b.wheelbase / b.length, 0.62, 0.66),
                ("wheel diameter", 2.0 * b.wheel_r / b.length, 0.22, 0.25),
                ("half-track", 0.5 * b.track / b.length, 0.195, 0.2275),
                ("body width", b.body_w / b.length, 0.250, 0.300),
                ("beltline", b.beltline / b.length, 0.285, 0.315),
                ("height", b.height / b.length, 0.360, 0.420),
            ] {
                assert!(
                    (lo - EPS..=hi + EPS).contains(&got),
                    "seed {s}: {what} {got} of the length is outside {lo}..{hi}"
                );
            }
            // The coachwork is far narrower than the wheels it stands between,
            // which is most of what makes this read as a machine rather than a
            // slab - and what the collider has to answer to.
            assert!(
                b.body_w < b.track,
                "seed {s}: a {} m body on a {} m track is not a car of this kind",
                b.body_w,
                b.track
            );
            seen += 1;
        }
        assert!(seen > 20, "too few skiffs sampled: {seen}");
    }

    /// Every helicopter seed lands inside the owner's bands (#1613
    /// recommendation 6), and the fleet actually spreads across them rather
    /// than piling onto the clamps.
    #[test]
    fn helicopter_dims_stay_in_the_owners_bands() {
        let (mut seen, mut clamped) = (0, 0);
        let (mut shortest, mut longest) = (f32::MAX, f32::MIN);
        for s in 0u64..900 {
            let Some(h) = VehicleBlueprint::from_seed(s).and_then(|bp| bp.helicopter().copied())
            else {
                continue;
            };
            assert!(
                (MIN_FUSELAGE_LEN..=MAX_FUSELAGE_LEN).contains(&h.length),
                "seed {s}: length {}",
                h.length
            );
            assert!(
                (MIN_GIRTH..=MAX_GIRTH).contains(&h.girth),
                "seed {s}: girth {}",
                h.girth
            );
            assert!(
                (MIN_BOOM..=MAX_BOOM).contains(&h.boom),
                "seed {s}: boom {}",
                h.boom
            );
            clamped += usize::from(h.length == MIN_FUSELAGE_LEN || h.length == MAX_FUSELAGE_LEN);
            shortest = shortest.min(h.length);
            longest = longest.max(h.length);
            seen += 1;
        }
        assert!(seen > 100, "too few helicopters sampled: {seen}");
        assert!(
            clamped * 5 < seen,
            "{clamped} of {seen} helicopters sit on a length clamp"
        );
        assert!(
            longest - shortest > 0.3,
            "the fleet spans only {shortest}..{longest} m"
        );
    }

    /// The nominal blueprint is the prototype's proportion B, and the
    /// corners are the clamp bounds - the two the family's guards lean on.
    #[test]
    fn the_nominal_helicopter_is_proportion_b_and_the_corners_are_the_clamps() {
        let n = HelicopterBlueprint::NOMINAL;
        assert_eq!((n.length, n.girth, n.boom), (3.2, 1.22, 1.0));
        let corners = HelicopterBlueprint::corners();
        assert_eq!(corners.len(), 8);
        for c in corners {
            assert!([MIN_FUSELAGE_LEN, MAX_FUSELAGE_LEN].contains(&c.length));
            assert!([MIN_GIRTH, MAX_GIRTH].contains(&c.girth));
            assert!([MIN_BOOM, MAX_BOOM].contains(&c.boom));
        }
    }

    /// Every airplane seed lands inside the owner's bands (#1616
    /// recommendation 8), and the fleet spreads across them rather than
    /// piling onto the clamps.
    #[test]
    fn airplane_dims_stay_in_the_owners_bands() {
        let (mut seen, mut clamped) = (0, 0);
        let (mut shortest, mut longest) = (f32::MAX, f32::MIN);
        for s in 0u64..900 {
            let Some(a) = VehicleBlueprint::from_seed(s).and_then(|bp| bp.airplane().copied())
            else {
                continue;
            };
            assert!(
                (MIN_AIRFRAME_LEN..=MAX_AIRFRAME_LEN).contains(&a.length),
                "seed {s}: length {}",
                a.length
            );
            assert!(
                (MIN_AIRPLANE_GIRTH..=MAX_AIRPLANE_GIRTH).contains(&a.girth),
                "seed {s}: girth {}",
                a.girth
            );
            assert!(
                (MIN_CABIN..=MAX_CABIN).contains(&a.cabin),
                "seed {s}: cabin {}",
                a.cabin
            );
            clamped += usize::from(a.length == MIN_AIRFRAME_LEN || a.length == MAX_AIRFRAME_LEN);
            shortest = shortest.min(a.length);
            longest = longest.max(a.length);
            seen += 1;
        }
        assert!(seen > 100, "too few airplanes sampled: {seen}");
        assert!(
            clamped * 5 < seen,
            "{clamped} of {seen} airplanes sit on a length clamp"
        );
        assert!(
            longest - shortest > 0.3,
            "the fleet spans only {shortest}..{longest} m"
        );
    }

    /// The nominal blueprint is the prototype's proportion C, and the
    /// corners are the clamp bounds - the two the family's guards lean on.
    #[test]
    fn the_nominal_airplane_is_proportion_c_and_the_corners_are_the_clamps() {
        let n = AirplaneBlueprint::NOMINAL;
        assert_eq!((n.length, n.girth, n.cabin), (3.19, 1.18, 1.0));
        let corners = AirplaneBlueprint::corners();
        assert_eq!(corners.len(), 8);
        for c in corners {
            assert!([MIN_AIRFRAME_LEN, MAX_AIRFRAME_LEN].contains(&c.length));
            assert!([MIN_AIRPLANE_GIRTH, MAX_AIRPLANE_GIRTH].contains(&c.girth));
            assert!([MIN_CABIN, MAX_CABIN].contains(&c.cabin));
        }
    }

    #[test]
    fn every_stance_is_reachable() {
        let mut seen = [false; 3];
        for s in 0u64..600 {
            if let Some(bp) = VehicleBlueprint::from_seed(s)
                && let Some(b) = bp.boat()
            {
                let i = match b.stance {
                    VehicleStance::Compact => 0,
                    VehicleStance::Sleek => 1,
                    VehicleStance::Heavy => 2,
                };
                seen[i] = true;
            }
        }
        assert_eq!(seen, [true; 3], "some boat stance never sampled");
    }
}
