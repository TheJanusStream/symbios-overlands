//! Per-family default avatar builders.
//!
//! [`avatar_for_did`] is the seeded avatar's whole record, and
//! [`build_for_did`] what is drawn of it:
//! it resolves the DID's [`ChassisFamily`] and dispatches to that
//! family's builder, returning both halves of the avatar record - the
//! body and a locomotion preset that *matches* it (boat → HoverBoat,
//! airship and helicopter → Helicopter, humanoid, beast and winged →
//! Humanoid, skiff → Car, airplane → Airplane), so the default chassis drives
//! the way it looks.
//!
//! **The humanoid family is rigged now** (#1060, epic #1054). The five
//! vehicle families build a [`crate::pds::Generator`] tree, one module each -
//! [`boats`], [`skiffs`], [`helicopters`], [`airplanes`] and [`airships`],
//! each from its own craft-type builders (see the next paragraphs); a
//! humanoid
//! instead resolves to a
//! parametric `symbios-avatar` body rolled from the same seed. That body
//! is filled in **locally** rather than fetched: the engine's roll is
//! deterministic, so every peer derives the same person for a DID with
//! nothing on the wire and no PDS round trip - the same promise the
//! generator families always kept. The wardrobe record key comes from
//! [`crate::pds::tid::tid_for_seed`] so two devices that both save a
//! never-edited seeded default agree on where it goes.
//!
//! **The beast family is the same promise on four legs** (#1808): a dog, a cat,
//! a horse or a cross of them rolled from the seed, standing on the on-foot
//! preset cut to its own trunk.
//!
//! **And the winged family with wings** (#1882): a bird, a bat, a sugar glider
//! or a cross of them rolled from the seed, standing on the on-foot preset
//! fitted to its body, the flight section the fit gives it with it.
//!
//! **Boats and skiffs are drawn at airship class** (#1361, owner decision 1 of
//! the #1359 redesign), and since #1364 both are there for real: [`boats`] and
//! [`skiffs`] each draw one builder per craft type off one profile, authored
//! in the true metres they are drawn at, with no parts and no scale bridge
//! behind them. **No seeded vehicle carries a root scale any more** - the
//! airship never did, the boat stopped in #1363 and the skiff was the last one
//! holding a bridge. The consequence outlives all of it: everything derived
//! here from a vehicle's size (mass, collider, ride height, travel-pose drop,
//! particle sprites) reads the **drawn** dimensions, and compares them against
//! a named true nominal.
//!
//! **The helicopter is drawn the same way** (#1614): one builder per
//! [`HelicopterType`](crate::seeded::HelicopterType) over one pod
//! plan, at the size she is drawn at, the first aircraft family of epic
//! #1611 - and so is the airplane, the second (#1617): one builder per
//! [`AirplaneType`](crate::seeded::AirplaneType) over one fuselage
//! plan, her record carrying where her drawn wheels stand.
//!
//! **And the airship, last** (#1657, epic #1656): the one family that was
//! still assembled from a tagged part catalogue is one builder per
//! [`AirshipType`](crate::seeded::AirshipType) over one hull plan,
//! and the catalogue, the outfit that filled its slots and the assembler
//! that hung them together are gone.
//!
//! Shared primitive/material vocabulary lives in [`common`]; the lights the
//! vehicles' lamps carry - headlights, navigation lights, beacons, cabin
//! lights - are authored where each lamp is drawn, through [`lights`]
//! (#1924), and everything smaller than a shape - ropes, fittings, loads,
//! painted figures - is drawn with the pen of [`craftwork`].

#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

#[cfg(any(test, feature = "test-kit"))]
use overlands_records::deriving;
#[cfg(test)]
use overlands_records::sound_bake;
use overlands_records::{basis, making, measure, mesher, pds, seeded};

/// What the game asks of the seeded bodies, handed to it by the programs (`symbios_overlands::vehicles::install`).
pub static BODIES: overlands_records::bodies::SeededBodies =
    overlands_records::bodies::SeededBodies {
        avatar_for_seed,
        avatar_for_recipe,
        words_for,
        build_humanoid_for_seed,
        #[cfg(not(target_arch = "wasm32"))]
        build_in_livery,
        seeded_gait,
        seeded_travel_speed,
        scheme_of,
        #[cfg(not(target_arch = "wasm32"))]
        ground_ride_height,
        #[cfg(not(target_arch = "wasm32"))]
        livery_name: livery_name_for_seed,
        #[cfg(not(target_arch = "wasm32"))]
        voice_label,
    };

mod airplanes;
mod airships;
mod assemble;
mod boats;
pub(crate) mod colour;
pub(crate) mod common;
mod craftwork;
#[cfg(any(test, feature = "test-kit"))]
pub mod for_tests;
mod fx;
mod helicopters;
mod lights;
pub mod livery;
pub mod parts;
#[cfg(test)]
mod recipe_tests;
#[cfg(test)]
mod record_tests;
mod skiffs;

/// The most bytes a seeded craft's saved record may take: under three fifths
/// of the soft budget, which leaves an owner two fifths to build on.
///
/// It was a third of it (#1359 rule 9) while a craft was some fifty prims. A
/// drawing of a few hundred small pieces costs its bytes rather than nodes or
/// draws, and the budget is there to be drawn with; what a share still keeps
/// out is a craft that spells out what it could repeat.
#[cfg(any(test, feature = "test-kit"))]
pub const CRAFT_RECORD_SHARE: usize = 59_000;

// Aliased: `crate::seeded::AvatarBody` (imported below) is the
// seeded *proportions* anchor, a different thing with the same name.
use crate::pds::AVATAR_COLLECTION;
use crate::pds::avatar::AvatarRecord;
use crate::pds::avatar::body::AvatarBody as RecordBody;
use crate::pds::avatar::words::AvatarWords;
use crate::pds::types::{Fp, Fp3};
use crate::seeded::{
    AirshipBlueprint, AvatarFx, AvatarGait, AvatarKind, AvatarPalette, AvatarRecipe, AvatarSeed,
    ChassisFamily, NOMINAL_AIRSHIP_LEN, NOMINAL_BODY_LEN, NOMINAL_FUSELAGE_LEN, NOMINAL_HULL_LEN,
    ParticleAura, VehicleBlueprint, fnv1a_64,
};

use crate::pds::avatar::gait::GaitParams;
use crate::pds::avatar::locomotion::{
    AirplaneParams, CarParams, HelicopterParams, HoverBoatParams, HumanoidParams, LocomotionConfig,
    LocomotionPreset,
};

// ---------------------------------------------------------------------------
// The gate every seeded vehicle has to drive through
// ---------------------------------------------------------------------------
//
// One home for the three numbers that #1359 rule 6 sets, because they used to
// be restated twenty times under this module: `AIR_DRAFT_CAP` as a local
// `const AIR_DRAFT` in four skiff tests beside the boats' own, and the mouth
// as a local `const MOUTH` in five and a bare literal in eleven more. A
// gateway that came out lower or narrower would have had to be found in
// twenty places (#1382).
//
// They are not remembered numbers any more either:
// `tests::the_gate_constants_clear_every_seeded_gateway` measures the whole
// catalogue and fails if one of them stops being true.

/// The tallest anything on a seeded vehicle may stand above the **ground**,
/// hover included (m) - #1359 rule 6.
///
/// Visuals carry no colliders, and the lowest lintel on a seeded gateway is
/// 2.86 m (the Hive Maw's), so a mast over this sails straight through one.
/// It is what makes a realistic bermudan rig impossible at this scale and a
/// gaff or gunter rig the answer: a boat's whole rig has to fit inside a box
/// as tall as she is long. It is resolved against the TOP of a rig, not its
/// masthead - a gunter's yard and a square topsail's topmast stand over the
/// mast they are hoisted on (#1366).
///
/// # What it is NOT proven against (#1382 gap 3, accepted)
///
/// A SEEDED gait only, and the two terms an EDITED one can add are worked out
/// here because #1382 was asked to decide whether either needed a guard. Both
/// come off [`seeded_gait`], both are clamped by `GaitParams::sanitize` far
/// above anything a seed rolls, and they do NOT both matter:
///
/// * HEAVE **breaches the cap, by 0.44 m.** A boat's idle heave is
///   `idle_sway_amplitude x BOAT_HEAVE` (3.0). The seeded amplitude tops out
///   at 0.025, so 0.075 m; the sanitiser allows 0.2, so 0.600 m. Every rig is
///   resolved to at most `2.8 - 0.10 = 2.70` m over the ground, which leaves a
///   seeded boat at 2.775 m - clear of the 2.860 m lowest lintel by 0.085 m -
///   and an edited one at 3.300 m, which is 0.440 m THROUGH it.
/// * LIST **costs nothing, either way.** Since #1381 the list rides the
///   record's angular field at `BOAT_LIST_FRACTION` (0.24), and the sanitiser
///   allows 60 degrees, so 14.4 degrees of heel. Heeling LOWERS a masthead, by
///   `1 - cos(14.4) = 3.1 %`, i.e. 0.085 m off a 2.70 m rig - it buys headroom
///   rather than spending it. It raises the weather rail by
///   `beam/2 x sin(14.4)`, which on the widest boat the family allows (2.6 m,
///   her own mouth limit) is 0.323 m from a freeboard of about 0.3 m: nowhere
///   near a lintel. And it swings the masthead `2.70 x sin(14.4) = 0.672` m off
///   the centreline, which on a 2.600 m mouth is inside it.
///
/// ACCEPTED, NOT GUARDED. The one real breach is an avatar owner's own edit to
/// her own boat's idle; visuals carry no colliders, so the clipped lintel is
/// cosmetic and self-inflicted. A guard would have to re-derive the cap per
/// record, which prices a gateway into the idle sliders - the wrong trade for
/// a cosmetic clip.
pub const AIR_DRAFT_CAP: f32 = 2.8;

/// Headroom (m) a rig leaves under [`AIR_DRAFT_CAP`], so a masthead fitting,
/// a burgee or a vane still has somewhere to go.
pub(crate) const AIR_DRAFT_MARGIN: f32 = 0.10;

/// The narrowest clear MOUTH on a seeded gateway (m) - the width half of
/// rule 6, and what every craft's overall beam or track has to pass.
///
/// A gateway's clear opening is its veil box, which is why this can be
/// measured rather than remembered: see the guard above.
///
/// Test-only, unlike [`AIR_DRAFT_CAP`]: no builder resolves a width against
/// the mouth the way a rig resolves its mast against the cap, because
/// nothing on a vehicle is *sized* by how wide a gate is - a craft is drawn
/// to her own proportions and then has to fit. So the mouth is a claim the
/// guards make about what was drawn, and lives where they can see it.
#[cfg(any(test, feature = "test-kit"))]
pub const GATEWAY_MOUTH: f32 = 2.6;

/// How a craft is driven, which is what she sounds like - asked of the craft
/// that is DRAWN, never of the type a seed picked, so the voice is right
/// before every type is built (#1383).
///
/// Under sail a boat carries the wash along her hull and the wind in her rig,
/// and only an engine hums. A horseless wagon has neither: it ROLLS, and what
/// is heard is its running gear - iron tyres on the track and a timber creak
/// (#1377). A third variant rather than a flag beside the enum, so no skiff
/// can be under sail and no wagon can putter; a scow's pole, a tug's boiler,
/// a dune buggy's air-cooled four, a cyclecar's electric motor and a junk's
/// battened sails are variants for the same reason. An airship's drive is
/// her type's (#1657, #1658-#1663): the Zeppelin's engine cars are an
/// engine, the blimp's outrigger engines a propeller, the steam dirigible's
/// boiler steam and the hybrid's ducted fans electric, and the sky galleon,
/// the balloon and the floater go with the wind, under sail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Propulsion {
    /// Sails: no engine note at all. A boat's, and an airship's that goes
    /// with the wind - the sky galleon on her wing sails, the balloon and
    /// the floater (#1660, #1661, #1663) - where the wash is the air
    /// rushing past her.
    Sail,
    /// An engine, whose note is the family's.
    Engine,
    /// No engine and no sail: the rumble of iron tyres and a creak.
    Rolling,
    /// A pole and a sweep (#1373): water lapping a flat hull and the sweep
    /// creaking in its crutch. A working scow's, her stern-wheel variant
    /// included - the wheel is her stern gear, drawn, not an engine.
    Poled,
    /// A boiler (#1370): the chuff of the exhaust and the thump of a slow
    /// steam engine over the wash. The steam tug's - and a boiler is the one
    /// drive that makes smoke, so it is also what promotes her picked wake
    /// to steam from her funnel (`fx::drawn_aura`). And the steam
    /// dirigible's (#1659), whose vent floor it promotes the same way.
    Steam,
    /// An air-cooled flat four on an open stinger (#1374): a raspy low
    /// firing note under a valve-train clatter, where every other car on the
    /// road putters. The dune buggy's - and an air-cooled engine has no
    /// radiator to steam, so a Roadside buggy's picked steam is drawn as her
    /// exhaust (`fx::drawn_aura`).
    AirCooled,
    /// An electric motor (#1376): a clean tonal whine where every other car
    /// on the road putters or clatters. The cyclecar's - and a motor has no
    /// pipe and no boiler, so she trails neither exhaust nor steam
    /// (`fx::drawn_aura`), as a rolling wagon does not. And the hybrid
    /// airship's four ducted fans (#1662).
    Electric,
    /// Battened lug sails (#1371): the sail's wash and rig wind, and a dry
    /// creak of bamboo battens working over them. The junk's - she sails, so
    /// no engine note and no oscillator, as under [`Sail`](Self::Sail); the
    /// creak is what makes her a junk to the ear.
    Battened,
    /// A heavy diesel (#1375): a 33 Hz block note under a hard lowpass,
    /// loped twice a second - the lowest voice on the road, where every
    /// other car putters, clatters or whines. The armoured car's.
    /// And a diesel has a radiator and a pipe, so unlike the buggy's
    /// air-cooled flat four she folds nothing away and trails whatever aura
    /// her theme picked, off her own drawn pipe (`fx::drawn_aura` needs no
    /// arm for her).
    Diesel,
    /// Six wheel motors and a gear train (#1378): a 150 Hz gear tone banded
    /// where a gear train sings, breathing six times a second over a body
    /// note - a small machine picking its way, where every other car on the
    /// road putters, clatters, whines or rumbles. The rover's.
    ///
    /// NOT the cyclecar's [`Electric`](Self::Electric), which two
    /// both-direction tests key to her: reusing it would cost a restatement
    /// of both and still leave two types sounding alike. And a servo has
    /// neither a pipe nor a boiler, so she trails neither exhaust nor steam
    /// (`fx::drawn_aura`), as a rolling wagon and an electric pod do not -
    /// which is what leaves her 25 SpaceOutpost seeds with no emitter at all.
    Servo,
    /// A turboshaft under a two-blade rotor (#1614): the rotor's chop at the
    /// blade-pass rate - two blades at three turns a second, the 6 Hz her
    /// drawn rotor turns at - over a turbine's high whine. The helicopter's,
    /// and NOT the airship's [`Engine`](Self::Engine) thump: an envelope's
    /// props beat at 5 Hz under a hum, and a helicopter is the louder,
    /// harder machine. A turbine has an exhaust stack, so she trails what
    /// her style picked off its mouth (`fx::drawn_aura` needs no arm for
    /// her).
    Turbine,
    /// An air-cooled flat four turning a two-blade airscrew (#1617, #1616
    /// recommendation 10): the engine's steady drone under the airscrew's
    /// thrum at its blade pass - two blades at the four turns a second her
    /// drawn airscrew reaches at her cruise. The airplane's. NOT the dune
    /// buggy's [`AirCooled`](Self::AirCooled) clatter, which is a car's
    /// engine heard without a propeller. Her engine is air-cooled as the
    /// buggy's is, so a picked steam is drawn as the exhaust wisp from the
    /// stack under her cowl (`fx::drawn_aura`), where every aura she
    /// trails leaves her. And the blimp's (#1658): an engine on each
    /// outrigger, turning a three-blade airscrew.
    Propeller,
    /// A piston engine under a two-blade rotor (#1621 Q-H): a flat six's
    /// drone - the airplane's square under a lowpass, a few hertz up -
    /// under the rotor's heavy slap at the blade pass, two blades at the
    /// two and a half turns a second her drawn rotor turns at: 5 Hz. The
    /// bubble-canopy trainer's. NOT the utility's [`Turbine`](Self::Turbine):
    /// no whine over it, and a slower, heavier slap. Her engine is
    /// air-cooled, as the buggy's and the airplane's are, so a picked steam
    /// is drawn as the wisp from the stack under it (`fx::drawn_aura`).
    PistonRotor,
    /// A seven-cylinder radial turning a two-blade airscrew (#1623 Q-H): a
    /// rounder, deeper drone than the high-wing's flat four, loped twice a
    /// second - the radial's uneven beat - under the same airscrew thrum at
    /// her blade pass, her airscrew being the high-wing's. The biplane's,
    /// and the autogyro's, whose nose is hers (#1624 Q-I).
    /// NOT the high-wing's [`Propeller`](Self::Propeller): her flat four is
    /// steadier and higher. A radial is air-cooled, so a picked steam is
    /// drawn as the wisp from the stack behind her cowl ring
    /// (`fx::drawn_aura`).
    Radial,
    /// Two radials, one on each wing, turning two-blade airscrews (#1625
    /// Q-H): the radial's drone twice over, the second engine a hertz
    /// higher, so the two beat once a second - a twin's sound - under the
    /// airscrews' thrum at their blade pass. The twin-engine transport's.
    /// Air-cooled, so a picked steam is drawn as the wisp from her stack
    /// (`fx::drawn_aura`).
    TwinRadial,
    /// A turbine under two rotors turning opposite ways (#1628 Q-H): the
    /// utility's whine under a DOUBLE chop - her rotors' blades crossing
    /// eighteen times a second, every other crossing the heavier - so the
    /// slap gallops in pairs at her blade pass, three blades at three turns
    /// a second: 9 Hz. The coaxial's, and the tandem's, whose two rotors
    /// turn as hers do (#1630 Q-H). NOT the utility's
    /// [`Turbine`](Self::Turbine), whose single slap is a two-blade rotor's
    /// 6 Hz. A turbine, as the utility's is, so a picked steam stands.
    CoaxialTurbine,
    /// An electric motor turning a two-blade airscrew (#1629 Q-H): a racing
    /// motor's whine, higher than the cyclecar's and swelling once a second
    /// as hers does, over the airplane family's airscrew thrum at her blade
    /// pass. The air racer's. NOT the cyclecar's
    /// [`Electric`](Self::Electric), which turns no airscrew - but an
    /// electric motor all the same, with neither a pipe nor a boiler: a
    /// picked exhaust or steam is dropped (`fx::drawn_aura`).
    ElectricProp,
}

impl Propulsion {
    /// What `render --outfit` says of it.
    fn label(self) -> &'static str {
        match self {
            Self::Sail => "under sail",
            Self::Engine => "under power",
            Self::Rolling => "rolling on iron tyres",
            Self::Poled => "poled and sculled",
            Self::Steam => "under steam",
            Self::AirCooled => "under power, air-cooled",
            Self::Electric => "under power, electric",
            Self::Battened => "under battened sail",
            Self::Diesel => "under power, diesel",
            Self::Servo => "under power, servo",
            Self::Turbine => "under power, turbine",
            Self::Propeller => "under power, propeller",
            Self::PistonRotor => "under power, piston rotor",
            Self::Radial => "under power, radial",
            Self::TwinRadial => "under power, twin radials",
            Self::CoaxialTurbine => "under power, coaxial turbine",
            Self::ElectricProp => "under power, electric airscrew",
        }
    }
}

/// Synthesise a starting avatar derived entirely from the owner's
/// DID - every fresh player gets a unique chassis without ever
/// touching the editor.
///
/// The DID first resolves to the [`crate::seeded::AvatarCharacter`]
/// anchor - one of eight visual families
/// ([`crate::seeded::ChassisFamily`]: hover-boat, airship,
/// humanoid figure, four-legged beast, winged body, land-skiff,
/// helicopter, airplane) plus a style + ornateness / wear.
/// This module then draws that family: a vehicle from its own
/// seeded craft type's builder over one profile (#1363, #1364, #1614,
/// #1617, #1657), a humanoid, a beast or a winged body as a rigged
/// `symbios-avatar` record. Colours come from
/// [`crate::seeded::AvatarPalette`] and finishes from
/// [`crate::seeded::MaterialKit`]. Locomotion follows the family
/// (boat → HoverBoat, airship and helicopter → Helicopter, humanoid,
/// beast and winged → Humanoid, skiff → Car, airplane → Airplane) so the
/// chassis drives like it looks.
pub fn avatar_for_did(did: &str) -> AvatarRecord {
    avatar_for_seed(fnv1a_64(did))
}

/// Build the seeded default avatar from a pre-computed seed - the
/// manual re-roll path. `seed` chooses the chassis family and drives
/// every derived value (avatars carry no identity sign since #733).
/// [`avatar_for_did`] is exactly `avatar_for_seed(fnv1a_64(did))`.
pub fn avatar_for_seed(seed: u64) -> AvatarRecord {
    let (body, locomotion) = build_for_seed(seed);
    AvatarRecord {
        lex_type: AVATAR_COLLECTION.into(),
        body,
        locomotion,
        // Explicit rather than None so a re-roll re-rolls the idle
        // motion with the same seed as the visuals - peers rendering
        // the published record see the identical gait.
        //
        // Craft-aware since #1381: a seeded boat or skiff has her
        // type's heave, list, shiver and bank folded in here, because
        // the record is the ONLY thing a peer receives - it carries no
        // craft type, no propulsion and no seed - so this is the one
        // place a per-type idle can be said. `GaitParams::for_seed`
        // stays the craft-blind fallback for a record with no gait
        // section at all. See [`seeded_gait`].
        gait: Some(seeded_gait(seed)),
        saved: Default::default(),
    }
}

/// The avatar a recipe says (#2121), the seed's own where the recipe is a seed's:
/// `avatar_for_recipe(&AvatarRecipe::for_seed(seed))` is [`avatar_for_seed`].
pub fn avatar_for_recipe(recipe: &AvatarRecipe) -> AvatarRecord {
    let parts = recipe.vehicle();
    let (body, locomotion) = match RecordBody::rolled(recipe) {
        Some(body) => {
            let locomotion = on_foot(&body, parts);
            (body, locomotion)
        }
        None => build_craft(parts, None),
    };
    AvatarRecord {
        lex_type: AVATAR_COLLECTION.into(),
        body,
        locomotion,
        gait: Some(gait_of(parts)),
        saved: Default::default(),
    }
}

/// The locomotion of a rigged body, fitted to it as a seeded one's is; a person
/// travels at the pace of the walk.
fn on_foot(body: &RecordBody, parts: AvatarSeed) -> LocomotionConfig {
    let mut fitted = HumanoidParams::default();
    if let RecordBody::Rigged(rigged) = body
        && let Some(resolved) = &rigged.resolved
    {
        fitted = crate::pds::avatar::fit_on_foot(&resolved.body, &fitted);
    }
    if parts.character.chassis == ChassisFamily::Humanoid {
        fitted.walk_speed = Fp(seeded_travel_speed(
            AvatarGait::for_seed(parts.walk).step_cadence,
        ));
    }
    fitted.into_config()
}

/// What `avatar`, made by [`avatar_for_recipe`] of `recipe`, is called and what is
/// said of it.
pub fn words_for(recipe: &AvatarRecipe, avatar: &AvatarRecord) -> AvatarWords {
    if let AvatarKind::Craft(craft) = recipe.kind {
        let livery = livery::name_for_seed(recipe.vehicle());
        return AvatarWords::of_craft(recipe, craft, livery, &avatar.locomotion);
    }
    match (&avatar.body, &avatar.gait) {
        (RecordBody::Rigged(rigged), Some(gait)) => match &rigged.resolved {
            Some(resolved) => AvatarWords::of_body(&resolved.body, gait, &avatar.locomotion),
            None => AvatarWords::default(),
        },
        _ => AvatarWords::default(),
    }
}

/// The scheme the craft `recipe` says is painted in; `None` for a body that is no craft.
fn scheme_of(recipe: &AvatarRecipe) -> Option<&'static str> {
    livery::name_for_seed(recipe.vehicle())
}

/// Build the full seeded default avatar (body + locomotion) for a
/// DID. Deterministic: every peer derives the identical record.
pub fn build_for_did(did: &str) -> (RecordBody, LocomotionConfig) {
    build_for_seed(fnv1a_64(did))
}

/// Build a seeded avatar in a NAMED heritage livery instead of the one its
/// seed picked - the render tool's `--livery <index>`, and the only caller.
///
/// It exists because a curated scheme list cannot be judged by hunting for
/// seeds that happen to have rolled each entry: the schemes have to stand
/// side by side on ONE hull with everything else held still (#1365). The
/// index is into that family's table and wraps, so a survey loop over more
/// indices than the list holds draws each scheme once rather than repeating
/// the last. `None` is exactly [`build_for_seed`].
pub fn build_in_livery(seed: u64, livery: Option<usize>) -> (RecordBody, LocomotionConfig) {
    build_seeded(seed, livery)
}

/// [`build_in_livery`] for a DID - exactly `build_in_livery(fnv1a_64(did), l)`,
/// stated here so the DID-to-seed rule stays in the one place that owns it.
pub fn build_for_did_in_livery(did: &str, livery: Option<usize>) -> (RecordBody, LocomotionConfig) {
    build_in_livery(fnv1a_64(did), livery)
}

/// Build from a pre-computed seed - the manual re-roll path. `seed`
/// chooses the chassis family and drives every derived value.
/// `build_for_did(did)` is exactly `build_for_seed(fnv1a_64(did))`.
/// (Avatars no longer wear a pfp identity sign - #733 removed the
/// chest-badge / hull-decal / bow-crest panels from every chassis.)
pub fn build_for_seed(seed: u64) -> (RecordBody, LocomotionConfig) {
    build_seeded(seed, None)
}

/// The seeded person for `seed`, whatever family the seed itself would roll:
/// the engine body [`RecordBody::rigged_seeded`] resolves for it and the
/// on-foot preset fitted to that body. What [`build_seeded`] draws for a seed
/// whose family is the person, and what a guest walks in whatever its seed
/// (`crate::guest::guest_avatar`, humanoid only by the owner's default).
pub fn build_humanoid_for_seed(seed: u64) -> (RecordBody, LocomotionConfig) {
    (RecordBody::rigged_seeded(seed), humanoid_locomotion(seed))
}

/// The one assembly path, with the livery override [`build_in_livery`] needs
/// threaded through it.
fn build_seeded(seed: u64, livery: Option<usize>) -> (RecordBody, LocomotionConfig) {
    let family = ChassisFamily::for_seed(seed);
    // The rigged family short-circuits the whole part-assembly pipeline:
    // there is no tree to compose, no FX mount to snap to a blueprint
    // landmark, and no sanitiser pass to owe - the engine record IS the
    // body, and the skinned build happens at spawn (#1057).
    if family == ChassisFamily::Humanoid {
        return build_humanoid_for_seed(seed);
    }
    if family.is_animal() {
        let body = RecordBody::animal_seeded(family, seed);
        return (body, animal_locomotion(family, seed));
    }
    build_craft(seed.into(), livery)
}

/// A vehicle, whole: the drawing of its craft type, its aura and its voice, and the drive that goes with it. What a seed
/// alone says and what a recipe says ([`avatar_for_recipe`]) both come through here, as an [`AvatarSeed`].
fn build_craft(seed: AvatarSeed, livery: Option<usize>) -> (RecordBody, LocomotionConfig) {
    let family = seed.character.chassis;
    // No visual-root scale: the airship-class bridge of #1361 carried a
    // uniform factor here (and a matching one into the FX, because a particle
    // sprite is sized in world metres rather than in its emitter's frame)
    // while the boat and the skiff were still authored a third of the size
    // they were drawn at. Both are authored at true size now (#1363, #1364),
    // so the bridge is gone from the root, from the particles and from
    // `apply_travel_pose`'s signature.
    let (mut visuals, loco) = match family {
        ChassisFamily::Boat => (boats::build(seed, livery), boat_locomotion(seed)),
        ChassisFamily::Airship => (airships::build(seed, livery), airship_locomotion(seed)),
        ChassisFamily::Skiff => (skiffs::build(seed, livery), skiff_locomotion(seed)),
        ChassisFamily::Helicopter => (
            helicopters::build(seed, livery),
            helicopter_locomotion(seed),
        ),
        ChassisFamily::Airplane => (airplanes::build(seed, livery), airplane_locomotion(seed)),
        // The rigged families never come here ([`build_seeded`]); a family added
        // later lands here loudly rather than silently assembling nothing.
        ChassisFamily::Humanoid
        | ChassisFamily::Beast
        | ChassisFamily::Winged
        | ChassisFamily::Dinosaur
        | ChassisFamily::Bug => {
            unreachable!("a rigged body is not a craft")
        }
    };
    // Seeded FX: hang the style's signature particle aura (floored to the
    // chassis wake / vent / exhaust) + body voice on the built root. The mount
    // is snapped to the seeded blueprint landmark for the aura - a boat's steam
    // leaves its funnel, its wake rides the stern - via [`fx_mount`].
    // The PICKED aura is resolved against the drawn craft's drive first: a
    // rolling wagon has no pipe to trail exhaust from (#1377), a boiler
    // turns the wake floor into steam from her funnel (#1370), and an
    // air-cooled engine has no radiator to steam, so a dune buggy's picked
    // steam is her exhaust (#1374).
    let fx = AvatarFx::for_character(&seed.character);
    let fx = AvatarFx {
        aura: fx::drawn_aura(fx.aura, fx::drive_of(family, seed)),
        ..fx
    };
    let accent = AvatarPalette::for_character(&seed.character).primary_accent;
    fx::attach(
        &mut visuals,
        &fx,
        fx_mount(fx.aura, family, seed),
        accent,
        family,
        seed,
    );
    (RecordBody::generator(visuals), loco)
}

/// The scheme the craft of `seed` is painted in ([`livery::name_for_seed`]).
#[cfg(not(target_arch = "wasm32"))]
fn livery_name_for_seed(seed: u64) -> Option<&'static str> {
    livery::name_for_seed(seed)
}

/// What the seeded avatar for `seed` sounds like, in one line: its voice, the
/// drive under it and its detune bucket (#1383). The render tool's `--outfit`
/// readout, which is native-only, hence `pub` - a crate-private reader it
/// alone called would be dead code on wasm.
pub fn voice_label(seed: u64) -> String {
    fx::voice_label(seed)
}

/// How tall the engine body this seed rolls actually stands, in metres.
///
/// Read off the archetype's own stature axis rather than by building the
/// body: a record's height axis IS the nominal stature, and meshing a body
/// to measure one would cost a quarter-second per seeded default. What the
/// collider guard below measures a seeded capsule against; the capsule
/// itself is sized by [`crate::pds::avatar::fit_on_foot`], which reads the
/// same axis.
#[cfg(test)]
fn engine_stature(seed: u64) -> f32 {
    let record = crate::pds::avatar::wardrobe::engine_default_for_seed(seed);
    match &record.archetype {
        symbios_avatar::Archetype::Humanoid(params) => params.height,
        symbios_avatar::Archetype::Animal(params) => params.animal().tall,
        // A body plan this build cannot read gets the canon figure, which
        // is what the preset's own default collider was cut for. So does a
        // winged body, which this seed's default never is: it rolls only
        // persons, and `fit_on_foot` sizes a winged body by its own posture
        // (#1875), which no stature axis says.
        _ => 1.7,
    }
}

/// Diegetic FX mount for `aura` on `family` (root-local frame, *before* the
/// assembler's yaw and drop). The station is snapped to the seeded blueprint
/// landmarks the assembler already mounts parts on - so the emitter tracks the
/// actual craft instead of a fixed constant, and a skiff's exhaust leaves its
/// tailpipe rather than empty air. A boat asks her own craft type, which reads
/// the station off her [`HullProfile`](boats::HullProfile) (#1363). Falls back
/// to a per-family constant if the blueprint is unavailable (never for a real
/// vehicle).
///
/// Every family is drawn at the size it is authored at (#1657 retired the
/// last assembled from parts), so a mount is in true metres.
///
/// Vehicles author their stern at local `-Z`, so an aft mount rides behind the
/// craft once the 180° travel-facing yaw is applied.
fn fx_mount(aura: ParticleAura, family: ChassisFamily, seed: AvatarSeed) -> [f32; 3] {
    match family {
        // A tight aura around the torso (chest height), not floating overhead.
        ChassisFamily::Humanoid
        | ChassisFamily::Beast
        | ChassisFamily::Winged
        | ChassisFamily::Dinosaur
        | ChassisFamily::Bug => [0.0, 0.45, 0.0],
        // A boat's aura is read off her own hull by the craft type that
        // drew it (#1363) - a wake leaves the transom of the boat that is
        // actually there, not a fraction of a nominal one.
        ChassisFamily::Boat => boats::fx_mount(seed, aura).unwrap_or([0.0, 0.1, -0.8]),
        // An airship's, likewise off her own hull (#1657): from under her
        // keel amidships, as the old one's issued from under her gondola.
        ChassisFamily::Airship => airships::fx_mount(seed, aura).unwrap_or([0.0, -0.5, 0.0]),
        // A skiff's aura is read off its own body by the craft type that drew
        // it (#1364) - an exhaust wisp leaves the pipe mouth of the machine
        // that is actually there, not a fraction of a nominal one.
        ChassisFamily::Skiff => skiffs::fx_mount(seed, aura).unwrap_or([0.0, 0.3, 0.0]),
        // A helicopter's, likewise off her own body (#1614): her turbine's
        // exhaust leaves the stack on her roof, and the rest issue under her
        // cabin.
        ChassisFamily::Helicopter => helicopters::fx_mount(seed, aura).unwrap_or([0.0, -0.3, 0.0]),
        // An airplane's, likewise off her own body (#1617): her engine's
        // exhaust leaves the stack under her cowl, and the rest issue under
        // her cabin.
        ChassisFamily::Airplane => airplanes::fx_mount(seed, aura).unwrap_or([0.0, -0.3, 0.0]),
    }
}

/// The gait cadence, in steps a second, at which a seeded humanoid travels
/// at exactly the preset's default travel speed.
const NOMINAL_STEP_CADENCE: f32 = 2.2;

/// The travel speed - the run since #1193 - a seeded humanoid gets for its
/// gait cadence, m/s: the preset's default scaled by the cadence against
/// [`NOMINAL_STEP_CADENCE`], so a long-legged strider actually covers ground
/// faster than a short-stepped walker.
///
/// Read off [`HumanoidParams::default`] rather than a literal of its own, so
/// the seeded records and the preset cannot disagree about what a default
/// run is (#1323 moved it 4.0 → 5.0 m/s), and shared with the procedural
/// gait's no-record fallback for the same reason.
pub(crate) fn seeded_travel_speed(step_cadence: f32) -> f32 {
    HumanoidParams::default().walk_speed.0 * (step_cadence / NOMINAL_STEP_CADENCE)
}

/// Humanoid locomotion tuned to the **engine** body the seed rolls
/// (#1060): the collider capsule tracks that body's own stature and the
/// travel speed tracks the seeded gait cadence ([`seeded_travel_speed`]).
///
/// Sized from the engine record rather than the retired humanoid
/// blueprint, and that is a correctness fix rather than a swap of
/// equivalent sources: the rigged spawn path seats the skinned body's
/// feet at the collider's *bottom*, so a capsule that disagreed with the
/// body's stature would sink it into the ground or float it above. The
/// stature rule itself is [`crate::pds::avatar::fit_on_foot`]'s since #1802,
/// moved there unchanged so the editor can fit a body by the same one.
fn humanoid_locomotion(seed: u64) -> LocomotionConfig {
    let body = crate::pds::avatar::wardrobe::engine_default_for_seed(seed);
    let gait = AvatarGait::for_seed(seed);
    let mut p = crate::pds::avatar::fit_on_foot(&body, &HumanoidParams::default());
    p.walk_speed = Fp(seeded_travel_speed(gait.step_cadence));
    p.into_config()
}

/// On-foot locomotion cut to the animal of `family` the seed rolls (#1808,
/// #1882): the fit is all of it - the collider by the body's own posture,
/// upright for a bird and lying along the trunk of any other, the run its legs
/// give it, its weight and its jump, and the flight section of one that flies
/// (#1875). A person's run reads the seeded gait cadence; an animal's is its
/// size's own (owner decision D4).
fn animal_locomotion(family: ChassisFamily, seed: u64) -> LocomotionConfig {
    let body = crate::pds::avatar::wardrobe::engine_animal_for_seed(family, seed);
    crate::pds::avatar::fit_on_foot(&body, &HumanoidParams::default()).into_config()
}

// ---------------------------------------------------------------------------
// Seeded vehicle locomotion (#794)
//
// Every vehicle family used to share one un-seeded `default_config()`, and the
// baselines inverted the visual story: `HoverBoatParams::default` was the
// legacy 50 kg rover tuning (drive 1800 N → 36 m/s²), so the barge
// out-accelerated the 900 kg skiff four-to-one. These derive mass + forces
// from the craft's discrete pick - its craft type, every family's since the
// airship's in #1657 - and the seeded blueprint dimensions, keeping the drive **acceleration**
// inside a tuned feel band by construction (`force = mass · target_accel`), so
// a heavy craft is genuinely ponderous and a light one genuinely nimble but
// nothing is undriveable. The
// support invariants are honoured: the hover-boat's suspension spring +
// buoyancy and the helicopter's `hover_thrust` all scale with the seeded mass
// so the craft sits at the same ride height it always did. Every value stays
// inside the locomotion sanitiser's clamps so the record round-trips unchanged.
//
// The **airplane** preset is a deliberate orphan: `ChassisFamily` has no
// `Airplane` variant, so no seed ever produces one - it is reachable only by a
// user manually picking it in the avatar editor (picker-only), and keeps its
// plain `default_config`. Its family is epic #1611's phase 6 (#1617), after
// its flight model (#1615).
// ---------------------------------------------------------------------------

/// Reference mass (kg) the hover-boat preset's default support fields
/// (suspension stiffness 4200, buoyancy 2500) are cut for. The seeded masses
/// scale every one of them by `mass / REF`, which is what keeps a 480 kg barge
/// at the same ride height as an 80 kg skimmer.
const BOAT_REF_MASS: f32 = 50.0;

/// The same for the car preset, whose defaults are cut for a 900 kg machine.
const SKIFF_REF_MASS: f32 = 900.0;

/// Standard gravity (m/s²), the value the presets' own weight-support
/// derivations use (see the airship's `hover_thrust`).
const GRAVITY: f32 = 9.81;

/// How far (m) a four-corner raycast suspension sits compressed under its own
/// craft's weight, at rest on flat ground.
///
/// Each corner spring carries a quarter of the weight, so `4 · k · c = m · g`.
/// The seeded mass cancels: both vehicle presets scale their stiffness with
/// mass off the same reference (`k = k_ref · m / m_ref`, the invariant that
/// holds a craft's ride height as its mass grows), so this is one number per
/// family, not per seed - which is what lets an assembler derive its
/// travel-pose drop without knowing which craft it is placing.
///
/// Pass the preset's *default* stiffness, not a seeded one. The relation holds
/// while the mass-scaled stiffness stays under its sanitiser cap, which it does
/// across both families' mass clamps by a wide margin (the boat would need
/// 571 kg against a 480 kg ceiling); [`boat_locomotion`] debug-asserts it.
fn static_suspension_compression(ref_mass: f32, ref_stiffness: f32) -> f32 {
    ref_mass * GRAVITY / (4.0 * ref_stiffness)
}

/// Where the game rests this chassis's **origin** above flat ground (m), for
/// a craft that settles on a suspension: `half_y + rest_length - compression`.
///
/// The render tool's `--play-view` question (#1360), and the one thing that
/// view cannot get wrong. A ground plane is the first time the tool can show
/// hover and wheels, so a subject stood on its own bounds - keel on the dirt,
/// tyres half buried - would be a picture that lies about exactly what it
/// exists to show. Physics answers this in the running game by simulating;
/// here it is arithmetic, and it is the same arithmetic the two pose tests in
/// this module assert against ([`boats::land_ride_height`] and the skiff's
/// tyre line).
///
/// The compression term reads the **seeded** mass and stiffness rather than
/// the family reference [`static_suspension_compression`] takes, and gets the
/// same number: both presets scale stiffness with mass off one reference, so
/// `m · g / (4 · k_ref · m / m_ref)` cancels the seed out. That keeps this
/// free of any family constant, which is what lets it be one short function
/// instead of a match over private tables.
///
/// `None` for a craft with no suspension - an airship holds itself up with
/// thrust and has no ground ride height at all - and for a rigged humanoid,
/// whose height above the ground is its own animator's business. The play
/// view stands those on their drawn bounds instead.
///
/// Native-only: the render tool is `cfg(not(wasm32))`, and a `pub(crate)`
/// helper with no caller on wasm is dead code under CI's `-D warnings`
/// (#1351).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn ground_ride_height(loco: &LocomotionConfig) -> Option<f32> {
    let (half_y, rest, mass, stiffness) = match loco {
        LocomotionConfig::HoverBoat(p) => (
            p.chassis_half_extents.0[1],
            p.suspension_rest_length.0,
            p.mass.0,
            p.suspension_stiffness.0,
        ),
        LocomotionConfig::Car(p) => (
            p.chassis_half_extents.0[1],
            p.suspension_rest_length.0,
            p.mass.0,
            p.suspension_stiffness.0,
        ),
        _ => return None,
    };
    Some(half_y + rest - mass * GRAVITY / (4.0 * stiffness))
}

/// Boat (hover-boat) locomotion from the seeded craft type + her true
/// proportions.
///
/// The type carries the feel now (`BoatCraft::feel`), where the four hull
/// *arrangements* used to: they went with the legacy pipeline in #1363, and a
/// sloop is what the monohull was, so the numbers are the monohull's and the
/// drive is the one validated with the scale bridge. The suspension spring,
/// buoyancy and lateral grip scale with the derived mass so the hull keeps her
/// hover ride height whatever she weighs.
fn boat_locomotion(seed: impl Into<AvatarSeed>) -> LocomotionConfig {
    let seed = seed.into();
    let bp = VehicleBlueprint::from_seed(seed);
    let b = bp.as_ref().and_then(VehicleBlueprint::boat);
    let (feel, draft, drawn_beam) = boats::feel_and_draft(seed);
    // TRUE metres throughout since #1363: the blueprint IS the drawn boat, so
    // mass, collider and ride height are all read straight off her. Dividing
    // by the nominal below is what stops the re-basing simply pinning every
    // craft against its mass clamp.
    let hull_len = b.map_or(NOMINAL_HULL_LEN, |b| b.hull_len);
    // The DRAWN beam where the craft says it differs from the blueprint's -
    // a catamaran is half as wide again (#1372) - so the collider is as wide
    // as the boat round it.
    let beam = drawn_beam.unwrap_or_else(|| b.map_or(NOMINAL_HULL_LEN / 3.5, |b| b.beam));
    let freeboard = b.map_or(NOMINAL_HULL_LEN * 0.107, |b| b.freeboard);

    // The 50 kg baseline is what the default suspension stiffness (4200) and
    // buoyancy (2500) hold at the stock ride height; scaling both by `mass/50`
    // keeps that height as mass grows. The clamp keeps the scaled stiffness
    // under its 50 000 sanitiser cap.
    const REF_MASS: f32 = BOAT_REF_MASS;
    let mut p = HoverBoatParams::default();
    let stock_stiffness = p.suspension_stiffness.0;
    let mass = (REF_MASS * feel.mass_factor * (hull_len / NOMINAL_HULL_LEN)).clamp(80.0, 480.0);
    let scale = mass / REF_MASS;
    // Scale a support field by mass and keep it under its sanitiser cap.
    let scaled = |v: f32, cap: f32| Fp((v * scale).min(cap));
    p.mass = Fp(mass);
    p.drive_force = Fp((mass * feel.drive_accel).min(50_000.0));
    p.turn_torque = Fp((mass * feel.turn_accel).min(50_000.0));
    p.linear_damping = Fp(feel.linear_damping);
    p.angular_damping = Fp(feel.angular_damping);
    p.suspension_stiffness = scaled(p.suspension_stiffness.0, 48_000.0);
    p.suspension_damping = scaled(p.suspension_damping.0, 5_000.0);
    p.buoyancy_strength = scaled(p.buoyancy_strength.0, 90_000.0);
    p.buoyancy_damping = scaled(p.buoyancy_damping.0, 10_000.0);
    p.lateral_grip = scaled(p.lateral_grip.0, 48_000.0);
    debug_assert!(
        p.suspension_stiffness.0 == stock_stiffness * scale,
        "the mass-scaled suspension stiffness hit its cap, so the ride height \
         below is no longer the one `static_suspension_compression` derives"
    );
    p.chassis_half_extents = fit_extents([beam * 0.5, freeboard * 0.6, hull_len * 0.5]);
    // Hold the hull where [`boats::land_ride_height`] wants her: the assembler
    // hangs the design waterline `boats::TRAVEL_DROP` under the chassis origin,
    // and under that go her draft and her keel clearance. Derived from the
    // *clamped* half-extent, which is what the suspension casts from. The
    // un-seeded 0.8 m default this replaces was cut for a 1.32 m hull; left
    // alone it would leave an airship-class boat's keel 0.05 m off the ground -
    // beached, and ploughing every bump, since visuals carry no colliders
    // (#1361).
    let half_y = p.chassis_half_extents.0[1];
    p.suspension_rest_length = Fp(boats::land_ride_height(draft) - half_y
        + static_suspension_compression(REF_MASS, stock_stiffness));
    p.into_config()
}

/// A uniform box's moments of inertia per kilogram about its own x (pitch),
/// y (yaw) and z (roll) axes, from its half-extents - what avian gives a
/// body whose only collider is that box.
fn box_inertia_per_kg([hx, hy, hz]: [f32; 3]) -> [f32; 3] {
    [
        (hy * hy + hz * hz) / 3.0,
        (hx * hx + hz * hz) / 3.0,
        (hx * hx + hy * hy) / 3.0,
    ]
}

/// The yaw and stabilising torques (N·m) that give a rotorcraft of `mass`
/// in a box of `half` extents the turn and the righting the preset's
/// defaults give its default body (#1612), for a yaw that is `yaw_accel`
/// per kilogram on that default body.
///
/// Torque turns a body by its INERTIA, not its mass: a long envelope of the
/// same weight turns slower, and a stabilising torque the same on every
/// craft stood a light one up three times as fast as a heavy one. Scaled by
/// inertia, every seeded rotorcraft turns and rights the way the default
/// does, whatever its size - and the default body itself is unchanged.
fn rotor_torques(mass: f32, half: [f32; 3], yaw_accel: f32) -> (f32, f32) {
    let reference = HelicopterParams::default();
    let [ref_pitch, ref_yaw, _] = box_inertia_per_kg(reference.chassis_half_extents.0);
    let [pitch, yaw, _] = box_inertia_per_kg(half);
    let yaw_torque = mass * yaw_accel * yaw / ref_yaw;
    let stabilize_torque =
        reference.stabilize_torque.0 * (mass * pitch) / (reference.mass.0 * ref_pitch);
    (yaw_torque.min(50_000.0), stabilize_torque.min(50_000.0))
}

/// Reference mass (kg) of a nominal seeded airship (#1657): the Helicopter
/// preset's default body, the lift-gas mass every old airship was reckoned
/// against, at the nominal hull - 3.6 m at fineness 5.0.
const AIRSHIP_REF_MASS: f32 = 60.0;

/// The nominal hull's greatest radius (m): 3.6 m at fineness 5.0.
const AIRSHIP_REF_GIRTH: f32 =
    AirshipBlueprint::NOMINAL.length / (2.0 * AirshipBlueprint::NOMINAL.fineness);

/// Airship locomotion from the seeded craft type and her drawn hull
/// (#1657), on the same preset the helicopters fly.
///
/// Her mass is lift-gas displacement: the reference's, scaled by her length
/// and the square of her girth over the nominal hull's, so a fuller ship is
/// heavier. `hover_thrust` is re-derived as `mass x g` so a fresh airship
/// still floats at idle, and every force and torque is per kilogram, so she
/// flies as her type's feel says whatever she weighs. Her box holds
/// everything she draws, her airscrews' discs swept whole
/// (`airships::build`): a landed airship rests on her lowest point rather
/// than on air under it (#1612).
fn airship_locomotion(seed: impl Into<AvatarSeed>) -> LocomotionConfig {
    let seed = seed.into();
    let (feel, half_extents, (length, girth)) = airships::feel_and_box(seed);
    let mut p = HelicopterParams::default();
    let mass = AIRSHIP_REF_MASS
        * feel.mass_factor
        * (length / NOMINAL_AIRSHIP_LEN)
        * (girth / AIRSHIP_REF_GIRTH).powi(2);
    p.mass = Fp(mass);
    // The weight-support invariant (helicopter.rs): hover_thrust cancels
    // gravity at idle. It MUST track the seeded mass or the craft sinks/climbs.
    p.hover_thrust = Fp(mass * GRAVITY);
    p.cyclic_force = Fp((mass * feel.drive_accel).min(50_000.0));
    p.strafe_force = Fp((mass * feel.drive_accel * 0.9).min(50_000.0));
    p.linear_damping = Fp(feel.linear_damping);
    p.angular_damping = Fp(feel.angular_damping);
    p.chassis_half_extents = fit_extents(half_extents);
    let (yaw_torque, stabilize_torque) =
        rotor_torques(mass, p.chassis_half_extents.0, feel.yaw_accel);
    p.yaw_torque = Fp(yaw_torque);
    p.stabilize_torque = Fp(stabilize_torque);
    p.into_config()
}

/// Reference mass (kg) of a nominal seeded helicopter (#1614): a scale model
/// of a light helicopter, twice an airship's lift-gas default and far under
/// a skiff, scaled by her fuselage length over the nominal's, so the nominal
/// machine weighs exactly this. It cancels out of how she flies - every
/// force and torque is per kilogram - and sets how hard she shoves another
/// body.
const HELICOPTER_REF_MASS: f32 = 120.0;

/// Helicopter locomotion from the seeded craft type + her true proportions
/// (#1614), on the same preset the airship flies - and landed by the same
/// state (#1612): she rests on her box's floor, which is her skid bottoms.
///
/// The box is her fuselage, skid bottoms to rotor head, skid track wide,
/// nose to fin long - owner decision 3 of #1611; the rotor's disc stands
/// outside it. The type carries the feel ([`helicopters::HelicopterFeel`]):
/// every force is that times her mass, so the mass cancels; the torques
/// scale with her box's inertia ([`rotor_torques`]), so she turns and rights
/// as a default body with her numbers would, whatever her size; and the
/// hover thrust cancels her weight, the preset's invariant.
fn helicopter_locomotion(seed: impl Into<AvatarSeed>) -> LocomotionConfig {
    let seed = seed.into();
    let (feel, half_extents, length) = helicopters::feel_and_box(seed);
    let mut p = HelicopterParams::default();
    let mass = (HELICOPTER_REF_MASS * feel.mass_factor * (length / NOMINAL_FUSELAGE_LEN))
        .clamp(80.0, 300.0);
    p.mass = Fp(mass);
    p.hover_thrust = Fp(mass * GRAVITY);
    p.cyclic_force = Fp((mass * feel.cyclic_accel).min(50_000.0));
    p.strafe_force = Fp((mass * feel.cyclic_accel * 0.9).min(50_000.0));
    p.linear_damping = Fp(feel.linear_damping);
    p.angular_damping = Fp(feel.angular_damping);
    p.chassis_half_extents = fit_extents(half_extents);
    let (yaw_torque, stabilize_torque) =
        rotor_torques(mass, p.chassis_half_extents.0, feel.yaw_accel);
    p.yaw_torque = Fp(yaw_torque);
    p.stabilize_torque = Fp(stabilize_torque);
    p.into_config()
}

/// The Airplane preset's default body: a 40 kg machine in a 3 m box (#1615),
/// the one the owner validated the flight model on - what a seeded
/// airplane's mass is reckoned against.
const AIRPLANE_REF_MASS: f32 = 40.0;
const AIRPLANE_REF_LEN: f32 = 3.0;

/// Airplane locomotion from the seeded craft type and her drawn layout
/// (#1617).
///
/// The flight model is the one the owner validated (#1615), scaled to her
/// (#1616 recommendation 9): her mass in proportion to her length, and her
/// thrust and drag with it, so she climbs, cruises and tops out at the
/// preset's speeds whatever she weighs; the control rates and her stall and
/// cruise speeds as the preset's - unless her type handles otherwise
/// ([`airplanes::Handling`], the biplane's since #1623), when they are her
/// own and her drag is her type's factor on the scaled one. Her box is her
/// fuselage, and her gear
/// stands where she draws it ([`airplanes::AirplaneLayout`]) - the mains,
/// the shorter tail wheel that sits her tail-down, her centre of mass over
/// her wing.
fn airplane_locomotion(seed: impl Into<AvatarSeed>) -> LocomotionConfig {
    let seed = seed.into();
    let (feel, layout, length) = airplanes::feel_and_layout(seed);
    let mut p = AirplaneParams::default();
    let mass =
        (AIRPLANE_REF_MASS * feel.mass_factor * (length / AIRPLANE_REF_LEN)).clamp(20.0, 120.0);
    let scale = mass / AIRPLANE_REF_MASS;
    p.mass = Fp(mass);
    p.thrust = Fp(p.thrust.0 * scale);
    p.drag_coefficient = Fp(p.drag_coefficient.0 * scale);
    if let Some(h) = feel.handling {
        p.min_airspeed = Fp(h.stall);
        p.cruise_speed = Fp(h.cruise);
        p.drag_coefficient = Fp(p.drag_coefficient.0 * h.drag_factor);
        p.roll_rate = Fp(h.roll_rate);
        p.pitch_rate = Fp(h.pitch_rate);
        p.yaw_rate = Fp(h.yaw_rate);
    }
    p.chassis_half_extents = fit_extents(layout.half_extents);
    p.gear_track = Fp(layout.gear_track);
    p.gear_ahead = Fp(layout.gear_ahead);
    p.tail_wheel_aft = Fp(layout.tail_wheel_aft);
    p.center_of_mass_ahead = Fp(layout.center_of_mass_ahead);
    // Her reaches last: what each wheel must reach to stand her as drawn
    // turns on where all three stand and where her weight is centred.
    let (gear_height, tail_gear_share) = crate::pds::avatar::locomotion::gear::reach_for_stance(
        &p,
        layout.stance,
        layout.floor_over_mains,
        layout.floor_over_tail,
    );
    p.gear_height = Fp(gear_height);
    p.tail_gear_share = Fp(tail_gear_share);
    p.into_config()
}

/// Skiff (car) locomotion from the seeded craft type + its true proportions.
///
/// The type carries the feel now (`SkiffCraft::feel`), where the four chassis
/// *classes* used to: they went with the legacy pipeline in #1364, and a
/// roadster is what the default chassis was, so the numbers are the default
/// chassis's and the drive is the one validated with the scale bridge. The
/// suspension and grip scale with the derived mass so the machine keeps its
/// ride height whatever it weighs.
fn skiff_locomotion(seed: impl Into<AvatarSeed>) -> LocomotionConfig {
    let seed = seed.into();
    let s = VehicleBlueprint::from_seed(seed).and_then(|b| b.skiff().copied());
    let (feel, half_extents) = skiffs::feel_and_box(seed);
    // TRUE metres throughout since #1364: the blueprint IS the drawn machine,
    // so mass, collider and ride height are all read straight off it.
    let length = s.map_or(NOMINAL_BODY_LEN, |s| s.length);

    const REF_MASS: f32 = SKIFF_REF_MASS;
    let mut p = CarParams::default();
    let mass = (REF_MASS * feel.mass_factor * (length / NOMINAL_BODY_LEN)).clamp(480.0, 1_500.0);
    let scale = mass / REF_MASS;
    // Scale a support field by mass and keep it under its sanitiser cap.
    let scaled = |v: f32, cap: f32| Fp((v * scale).min(cap));
    p.mass = Fp(mass);
    p.drive_force = Fp((mass * feel.drive_accel).min(200_000.0));
    p.turn_torque = Fp((mass * feel.turn_accel).min(50_000.0));
    // Per type since #1381, as the boats' have always been. Before the
    // sweep every skiff kept `CarParams`' 0.8 / 4.0, which made all six
    // gather way in the same 2.89 s however slow their top speed was.
    p.linear_damping = Fp(feel.linear_damping);
    p.angular_damping = Fp(feel.angular_damping);
    p.suspension_stiffness = scaled(p.suspension_stiffness.0, 200_000.0);
    p.suspension_damping = scaled(p.suspension_damping.0, 20_000.0);
    p.lateral_grip = scaled(p.lateral_grip.0, 200_000.0);
    // The box comes from the bodywork the craft actually draws, not from the
    // body's LENGTH the way `0.4 · (body_len / 1.5)` did - see
    // [`skiffs::chassis_half_extents`] for why that formula could not survive
    // the rescale. The suspension rest length needs no re-basing to match: the
    // assembler derives its travel-pose drop from this same box, so the tyres
    // land on the ground whatever it is.
    p.chassis_half_extents = fit_extents(half_extents);
    p.into_config()
}

/// The gait section a freshly seeded avatar publishes: the seed's own
/// derivation with the drawn craft type's idle folded into it (#1381).
///
/// # Why the craft's idle lands in the RECORD and not in the profile
///
/// A vehicle's published record is a generator tree, a locomotion config
/// and a gait section (`pds::avatar::body::GeneratorBody`): no craft type,
/// no propulsion, no seed. A peer rendering someone else's wagon receives
/// none of those, so a per-type table in `player::gait` could never reach
/// it - the profile only ever sees the record
/// (`GaitAnimation::refresh_from_record`). Anything that decides what a
/// craft does at rest therefore has to BE in the record, and the record's
/// gait section is the one place the fields already exist.
///
/// [`GaitParams::for_seed`] stays exactly what it was and is NOT
/// craft-aware: it is the fallback every peer falls back to for a record
/// with no gait section at all, where the craft is precisely what is not
/// known. `seeded_params_match_the_avatar_gait_derivation` still pins it
/// to `AvatarGait::for_seed`.
///
/// # What is folded in
///
/// * BOATS - `idle_sway_amplitude` takes the type's heave multiplier (the
///   law stays `amp x 3.0`), and the angular field carries her LIST, which
///   `pds::avatar::gait::boat_list` reads back. The sloop's multipliers are
///   both 1.0, so a seeded sloop lists exactly `amp x 3.5` rad as before.
/// * SKIFFS - `idle_sway_amplitude` takes the type's shiver multiplier, or
///   ZERO for a craft with no engine to idle; `idle_sway_frequency` is set
///   so the buzz lands on the engine's own pace, carrying the seed's own
///   spread across it so a type is not in unison, and always inside
///   [`SKIFF_SWAY_BAND`]; and the angular field carries her BANK CLAMP,
///   which `pds::avatar::gait::skiff_bank_clamp` reads back.
/// * HELICOPTERS sit still on their skids: `idle_sway_amplitude` and the
///   angular field - the airship gait's heave and nose wander - both go to
///   ZERO, because a machine on skids does neither, and `lean_degrees`
///   takes the type's lean into her motion (#1614).
/// * AIRSHIPS AND HUMANOIDS pass through untouched. A humanoid has no craft
///   type; an airship has had one since #1657, and every type keeps the
///   heave, nose wander and lean every airship always had (#1656 decision
///   5). The angular field keeps its old meaning for both.
///
/// An avatar PUBLISHED before this landed keeps the gait it was published
/// with - the standing no-migration rule - so an old wagon buzzes until
/// she is re-rolled.
///
/// # What an EDITED gait can do to the air draft
///
/// Both terms this writes are capped by the sanitiser far above anything a
/// seed rolls, so an avatar's owner can type an idle that clips a gateway
/// lintel. That is accepted, with the arithmetic, beside [`AIR_DRAFT_CAP`]
/// (#1382).
pub fn seeded_gait(seed: u64) -> GaitParams {
    gait_of(seed.into())
}

/// [`seeded_gait`] for a body put together of parts: the walk from its own number, the craft's idle from the craft.
fn gait_of(seed: AvatarSeed) -> GaitParams {
    let mut g = GaitParams::for_seed(seed.walk);
    match seed.character.chassis {
        ChassisFamily::Boat => {
            let idle = boats::idle_for(seed);
            let amp = g.idle_sway_amplitude.0;
            g.idle_sway_amplitude = Fp(amp * idle.heave);
            // The list the sloop would have on this seed, scaled by the
            // type's multiplier, written back through the angular field's
            // own fraction so `boat_list` reads exactly this out again.
            let list_radians = amp * crate::pds::avatar::gait::BOAT_ROLL * idle.list;
            g.head_turn_variance_degrees =
                Fp(list_radians.to_degrees() / crate::pds::avatar::gait::BOAT_LIST_FRACTION);
        }
        ChassisFamily::Skiff => {
            let idle = skiffs::idle_for(seed);
            let amp = g.idle_sway_amplitude.0;
            // Nothing to idle: she sits still. She still carries a pace, so
            // raising the amplitude in the editor gives her one rather than
            // nothing.
            g.idle_sway_amplitude = Fp(idle.shiver.map_or(0.0, |s| amp * s.amplitude));
            g.idle_sway_frequency = Fp(skiff_pace(idle.shiver, g.idle_sway_frequency.0));
            g.head_turn_variance_degrees = Fp(idle.bank_degrees);
        }
        ChassisFamily::Helicopter => {
            let idle = helicopters::idle_for(seed);
            g.idle_sway_amplitude = Fp::ZERO;
            g.head_turn_variance_degrees = Fp::ZERO;
            g.lean_degrees = Fp(idle.lean_degrees);
        }
        // The Airplane preset has no gait (#1617): she banks and pitches as
        // she flies, so nothing here would move her - and her record says
        // as much rather than carrying an airship's heave.
        ChassisFamily::Airplane => {
            g.idle_sway_amplitude = Fp::ZERO;
            g.head_turn_variance_degrees = Fp::ZERO;
            g.lean_degrees = Fp::ZERO;
        }
        // The airship's heave and nose wander are what her types keep
        // (#1656 decision 5); a rigged body has no craft type. The angular
        // field keeps its old meaning for all four.
        ChassisFamily::Airship
        | ChassisFamily::Humanoid
        | ChassisFamily::Beast
        | ChassisFamily::Winged
        | ChassisFamily::Dinosaur
        | ChassisFamily::Bug => {}
    }
    g
}

/// The band every seeded skiff's `idle_sway_frequency` falls in (#1400) -
/// the owner's range, in the record's own unit, which is what the gait
/// editor's "Sway frequency" slider shows.
///
/// Below the craft-blind derivation's 0.4-1.2 on purpose: a skiff reads the
/// field as a RATIO against [`NOMINAL_SWAY_HZ`](crate::pds::avatar::gait::NOMINAL_SWAY_HZ)
/// (see [`engine_pace`]), so this band is a shiver of about 2.3-5.1 Hz, where
/// the family used to buzz at 6-11.
const SKIFF_SWAY_BAND: std::ops::RangeInclusive<f32> = 0.2..=0.45;

/// The `idle_sway_frequency` a seeded skiff publishes: on her engine's pace
/// ([`engine_pace`]) when she has one, and otherwise the seed's own place
/// across [`SKIFF_SWAY_BAND`] - the pace she would have if the owner raised
/// her amplitude from zero in the editor.
fn skiff_pace(shiver: Option<skiffs::Shiver>, seeded_frequency: f32) -> f32 {
    match shiver {
        Some(s) => engine_pace(s.hz, seeded_frequency),
        None => {
            let t = (seed_spread(seeded_frequency) + 1.0) * 0.5;
            let (lo, hi) = (*SKIFF_SWAY_BAND.start(), *SKIFF_SWAY_BAND.end());
            lo + t * (hi - lo)
        }
    }
}

/// Where a seeded `idle_sway_frequency` sits in the craft-blind derivation's
/// band, from -1 at its floor to +1 at its ceiling.
fn seed_spread(seeded_frequency: f32) -> f32 {
    use crate::pds::avatar::gait::NOMINAL_SWAY_HZ;
    /// Half the width of the seeded band (0.4-1.2 Hz about the nominal).
    const HALF_BAND: f32 = 0.4;
    ((seeded_frequency - NOMINAL_SWAY_HZ) / HALF_BAND).clamp(-1.0, 1.0)
}

/// The `idle_sway_frequency` that puts a skiff's buzz on `engine_hz`,
/// carrying the seed's own place in the derivation's band across it
/// (#1381).
///
/// `player::gait::advance_skiff` paces the shiver at
/// `SKIFF_SHIVER_HZ x (frequency / NOMINAL_SWAY_HZ)`, so the frequency IS
/// the pace knob in disguise and no new field is needed. The seeded band
/// is 0.4-1.2 Hz about a 0.8 nominal; that spread is kept but compressed
/// to [`ENGINE_PACE_SPREAD`], so every roadster idles at about 3.75 Hz
/// without every roadster idling at exactly 3.75 Hz.
fn engine_pace(engine_hz: f32, seeded_frequency: f32) -> f32 {
    use crate::pds::avatar::gait::{NOMINAL_SWAY_HZ, SKIFF_SHIVER_HZ};
    let base = NOMINAL_SWAY_HZ * engine_hz / SKIFF_SHIVER_HZ;
    base * (1.0 + ENGINE_PACE_SPREAD * seed_spread(seeded_frequency))
}

/// How far either side of her engine's nominal pace a seeded skiff's idle
/// may land, as a fraction (#1381). Ten percent: enough that a car park of
/// roadsters is not one machine, small enough that the type still reads.
const ENGINE_PACE_SPREAD: f32 = 0.1;

/// Clamp a raw `[x, y, z]` half-extent to the collider sanitiser's per-axis
/// bounds (`0.05..50`) so the derived cuboid round-trips unchanged and never
/// degenerates to a zero-thickness box.
fn fit_extents(raw: [f32; 3]) -> Fp3 {
    Fp3([
        raw[0].clamp(0.05, 50.0),
        raw[1].clamp(0.05, 50.0),
        raw[2].clamp(0.05, 50.0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{Generator, LocomotionConfig};

    /// The generator tree a seed builds, or `None` for the rigged family
    /// (#1060). Every tree-walking test below is about *assembled* geometry,
    /// which a rigged body has none of - it skips rather than pretending.
    fn visuals_for_seed(seed: u64) -> Option<Generator> {
        build_for_seed(seed).0.visuals().cloned()
    }

    /// The same for a DID.
    fn visuals_for_did(did: &str) -> Option<Generator> {
        build_for_did(did).0.visuals().cloned()
    }

    /// A DID per VEHICLE family - the ones that build a generator tree.
    fn vehicle_dids() -> Vec<(ChassisFamily, String)> {
        family_dids()
            .into_iter()
            .filter(|(fam, _)| !fam.is_rigged())
            .collect()
    }
    // `seed_for_class` hunted a seed whose outfit rolled a named structural
    // part - how the boat feel tests used to find a barge or a catamaran.
    // Both callers retired with the hull arrangements in #1363; a craft type
    // is found with `BoatType::for_seed` (or `render --family-seeds --craft`)
    // rather than by the slug of a part that no longer exists.

    /// Drive acceleration (drive force / mass, m/s²) of a vehicle preset -
    /// an airplane's full-throttle thrust (#1617).
    fn drive_accel(loco: &LocomotionConfig) -> f32 {
        match loco {
            LocomotionConfig::HoverBoat(b) => b.drive_force.0 / b.mass.0,
            LocomotionConfig::Car(c) => c.drive_force.0 / c.mass.0,
            LocomotionConfig::Helicopter(h) => h.cyclic_force.0 / h.mass.0,
            LocomotionConfig::Airplane(a) => a.thrust.0 / a.mass.0,
            _ => panic!("not a vehicle preset"),
        }
    }

    // `mass_story_is_no_longer_inverted` compared a barge against a catamaran
    // and against a skiff, pinning the #782 fix that a 50 kg barge no longer
    // ran the rover tuning at 36 m/s². Both boat arrangements it named went
    // with the legacy pipeline in #1363, and the claim that survives them -
    // that nothing is a rocket or a brick - is `every_vehicle_drive_accel_is_
    // in_the_feel_band` below, which checks every seed rather than three. The
    // per-type claim is `no_two_craft_types_in_a_family_share_a_feel` below
    // and `the_fleet_drives_in_the_agreed_order` in `player::spawn`, which
    // #1381 landed together.

    #[test]
    fn a_seeded_default_wears_a_generator_body_and_round_trips() {
        let rolled = avatar_for_seed(42);
        assert!(
            rolled.body.visuals().is_some(),
            "seeded defaults stay Generator until #1060"
        );
        assert!(rolled.body.wire_ready().is_ok());
        // Quantisation happens IN serde (scaled-int wire types), so a fresh
        // roll only lands on the wire grid after one pass; the stability
        // claim is grid → grid.
        let json = serde_json::to_string(&rolled).expect("serializes");
        let mut once: AvatarRecord = serde_json::from_str(&json).expect("decodes");
        once.sanitize();
        let again = serde_json::to_string(&once).expect("re-serializes");
        let mut twice: AvatarRecord = serde_json::from_str(&again).expect("re-decodes");
        twice.sanitize();
        assert_eq!(once, twice, "the record did not survive its own JSON");
    }

    /// Every derived drive acceleration lands in a tuned, driveable band -
    /// nothing is a 36 m/s² rocket or an undriveable brick.
    ///
    /// # Why the floor came down to 1.5 with #1381
    ///
    /// The band was 5.0..=14.0, from #782, where the complaint was a 50 kg
    /// barge running the rover tuning at 36 m/s²; the ceiling is that
    /// complaint and has not moved. The floor was the other half of the
    /// sentence - "nothing is an undriveable brick" - and four of the tuples
    /// the owner agreed on 2026-09-20 sit under it: the scow at 3.6, the
    /// armoured car at 3.8, the rover at 2.5 and the wagon at 1.9. A wagon
    /// at 1.9 m/s² is not an undriveable brick. She is a wagon: 15.2 km/h,
    /// which is a cart horse's trot.
    ///
    /// THE FEAR THE OLD FLOOR CARRIED DOES NOT APPLY HERE, AND IT WAS
    /// MEASURED RATHER THAN ARGUED (session 835). On an ordinary inclined
    /// plane a craft stalls where `tan(theta) = a / g` - eleven degrees for
    /// the agreed wagon - and 38.9% of seeded land is steeper than that,
    /// with no road network in a seeded room to drive round it. But both
    /// suspensions cast along world -Y and push along world +Y, so the
    /// support force has NO along-slope component and the drive is not
    /// fighting one. Run on the real `apply_car_suspension` +
    /// `apply_car_drive`, gravity on, over a static tilted slab: the agreed
    /// wagon holds exactly 4.23 m/s up 10, 20 and 30 degrees alike (`vy =
    /// v tan theta` to the digit), the rover 2.78, the armoured car 6.92,
    /// and nothing slides at rest. A slope costs a craft nothing here.
    ///
    /// So this guard keeps the claim it can make for every seed - a band
    /// wide enough to be driveable at both ends - and the claim about which
    /// type should be where inside it belongs to the two per-type guards
    /// named above, which measure rather than read a tuple.
    #[test]
    fn every_vehicle_drive_accel_is_in_the_feel_band() {
        for s in 0u64..600 {
            let (_, loco) = build_for_seed(s);
            if matches!(loco, LocomotionConfig::Humanoid(_)) {
                continue;
            }
            let a = drive_accel(&loco);
            assert!(
                (1.5..=14.0).contains(&a),
                "seed {s} drive accel {a} out of the feel band"
            );
        }
    }

    /// Walk every seeded skiff of `want` and hand each one's gait section
    /// and built locomotion to `check`. The seeds are walked rather than
    /// sampled: a claim about "every seeded wagon" that looked at one wagon
    /// would be a claim about one seed.
    fn walk_skiffs(
        want: crate::seeded::SkiffType,
        mut check: impl FnMut(u64, &GaitParams, &CarParams),
    ) {
        use crate::seeded::SkiffType;
        let mut seen = 0;
        for seed in 0u64..4000 {
            if ChassisFamily::for_seed(seed) != ChassisFamily::Skiff
                || SkiffType::for_seed(seed) != want
            {
                continue;
            }
            let LocomotionConfig::Car(p) = skiff_locomotion(seed) else {
                panic!("a skiff seed builds a car preset");
            };
            check(seed, &seeded_gait(seed), &p);
            seen += 1;
        }
        assert!(seen > 0, "no seed under 4000 rolled a {}", want.label());
    }

    /// The same for boats.
    fn walk_boats(
        want: crate::seeded::BoatType,
        mut check: impl FnMut(u64, &GaitParams, &HoverBoatParams),
    ) {
        use crate::seeded::BoatType;
        let mut seen = 0;
        for seed in 0u64..4000 {
            if ChassisFamily::for_seed(seed) != ChassisFamily::Boat
                || BoatType::for_seed(seed) != want
            {
                continue;
            }
            let LocomotionConfig::HoverBoat(p) = boat_locomotion(seed) else {
                panic!("a boat seed builds a hover-boat preset");
            };
            check(seed, &seeded_gait(seed), &p);
            seen += 1;
        }
        assert!(seen > 0, "no seed under 4000 rolled a {}", want.label());
    }

    /// #1381 proof 4. A craft with no engine to idle sits STILL, and one
    /// with an engine does not.
    ///
    /// `SKIFF_SHIVER_HZ` is documented as "an idling-engine buzz" and was
    /// worn by all six types, so a horse-drawn wagon, a servo rover and an
    /// electric cyclecar each trembled at 9 Hz from an engine they have
    /// never had. Asked of every seed rather than of one each, because the
    /// amplitude the shiver scales is the seed's own.
    #[test]
    fn only_a_craft_with_an_engine_idles() {
        use crate::seeded::SkiffType;
        for still in [SkiffType::Wagon, SkiffType::Rover, SkiffType::Cyclecar] {
            walk_skiffs(still, |seed, g, _| {
                assert_eq!(
                    g.idle_sway_amplitude.0,
                    0.0,
                    "{} seed {seed} has no engine to idle and must sit still",
                    still.label()
                );
            });
        }
        for idling in [
            SkiffType::Roadster,
            SkiffType::DuneBuggy,
            SkiffType::ArmouredCar,
        ] {
            walk_skiffs(idling, |seed, g, _| {
                assert!(
                    g.idle_sway_amplitude.0 > 0.0,
                    "{} seed {seed} has an engine and must tremble",
                    idling.label()
                );
            });
        }
    }

    /// #1381 proof 5. Every seeded craft of a type leans the way her type
    /// should, and the direction is the record's own mass answering.
    ///
    /// This is the claim the whole mass-factor change exists for: a low
    /// sports car leans INTO a bend, a tall armoured box and a laden wagon
    /// roll OUT of one, and the record a peer receives carries no craft
    /// type to key that on. Walked over every seed, because the thing that
    /// could go wrong is a band creeping across the blend for a few seeds
    /// at one end.
    #[test]
    fn every_seeded_skiff_leans_the_way_her_type_should() {
        use crate::pds::avatar::gait::skiff_bank_sign;
        use crate::seeded::SkiffType;
        for leans_in in [
            SkiffType::Roadster,
            SkiffType::DuneBuggy,
            SkiffType::Cyclecar,
            SkiffType::Rover,
        ] {
            walk_skiffs(leans_in, |seed, _, p| {
                assert_eq!(
                    skiff_bank_sign(p.mass.0),
                    1.0,
                    "{} seed {seed} at {:.1} kg must lean INTO her corner",
                    leans_in.label(),
                    p.mass.0
                );
            });
        }
        for rolls_out in [SkiffType::ArmouredCar, SkiffType::Wagon] {
            walk_skiffs(rolls_out, |seed, _, p| {
                assert_eq!(
                    skiff_bank_sign(p.mass.0),
                    -1.0,
                    "{} seed {seed} at {:.1} kg must roll OUT of her corner",
                    rolls_out.label(),
                    p.mass.0
                );
            });
        }
    }

    /// #1381. No seeded craft sits INSIDE the bank blend, where her lean
    /// would be partly cancelled - and each band keeps a margin from it, so
    /// a later `mass_factor` change has room before it flips a type.
    ///
    /// The margin is what `audit_the_skiff_mass_bands` is for; this is the
    /// assertion that the audit's answer was acted on.
    #[test]
    fn no_seeded_skiff_sits_inside_the_bank_blend() {
        use crate::pds::avatar::gait::{BANK_LEANS_IN_BELOW_KG, BANK_ROLLS_OUT_ABOVE_KG};
        use crate::seeded::SkiffType;
        /// Kilograms of clearance every band owes the blend.
        const MARGIN: f32 = 10.0;
        for t in [
            SkiffType::Roadster,
            SkiffType::DuneBuggy,
            SkiffType::ArmouredCar,
            SkiffType::Cyclecar,
            SkiffType::Wagon,
            SkiffType::Rover,
        ] {
            walk_skiffs(t, |seed, _, p| {
                let m = p.mass.0;
                assert!(
                    m <= BANK_LEANS_IN_BELOW_KG - MARGIN || m >= BANK_ROLLS_OUT_ABOVE_KG + MARGIN,
                    "{} seed {seed} at {m:.1} kg is inside the bank blend \
                     ({BANK_LEANS_IN_BELOW_KG}..{BANK_ROLLS_OUT_ABOVE_KG}) or within \
                     {MARGIN} kg of it - re-run audit_the_skiff_mass_bands and move the blend",
                    t.label()
                );
            });
        }
    }

    /// #1381 proof 2. The two craft the owner DROVE and signed off do at
    /// rest what they were signed off doing.
    ///
    /// The sloop's heave and list multipliers are both 1.0 by construction,
    /// so her heave is her seeded amplitude untouched and her list comes
    /// back through the angular field as `amp x BOAT_ROLL` radians - the
    /// law she had. The roadster's shiver multiplier is 1.0; her engine
    /// pace and bank clamp are the ones the owner turned down in #1400, from
    /// the old 9 Hz and 0.3 rad to 3.75 Hz and 0.12 rad. The tolerances are
    /// the field's own round trip through degrees and `Fp`'s 1e-4.
    #[test]
    fn the_two_validated_craft_idle_as_signed_off() {
        use crate::pds::avatar::gait::{BOAT_ROLL, NOMINAL_SWAY_HZ, SKIFF_SHIVER_HZ};
        use crate::pds::avatar::gait::{boat_list, skiff_bank_clamp};
        use crate::seeded::{BoatType, SkiffType};

        walk_boats(BoatType::Sloop, |seed, g, _| {
            let base = GaitParams::for_seed(seed);
            assert_eq!(
                g.idle_sway_amplitude, base.idle_sway_amplitude,
                "sloop seed {seed}: her heave is the seed's own, x1.0"
            );
            let want = base.idle_sway_amplitude.0 * BOAT_ROLL;
            let got = boat_list(g.head_turn_variance_degrees.0);
            assert!(
                (got - want).abs() < 1e-3,
                "sloop seed {seed}: lists {got:.5} rad, was {want:.5}"
            );
        });

        walk_skiffs(SkiffType::Roadster, |seed, g, _| {
            let base = GaitParams::for_seed(seed);
            assert_eq!(
                g.idle_sway_amplitude, base.idle_sway_amplitude,
                "roadster seed {seed}: her shiver is the seed's own, x1.0"
            );
            // The pace is 3.75 Hz, carrying the seed's own 10% spread.
            let hz = SKIFF_SHIVER_HZ * (g.idle_sway_frequency.0 / NOMINAL_SWAY_HZ);
            assert!(
                (3.37..=4.13).contains(&hz),
                "roadster seed {seed}: idles at {hz:.2} Hz, not about 3.75"
            );
            let clamp = skiff_bank_clamp(g.head_turn_variance_degrees.0);
            assert!(
                (clamp - 0.12).abs() < 1e-3,
                "roadster seed {seed}: banks to {clamp:.5} rad, not the #1400 0.12"
            );
        });
    }

    /// #1400. Every seeded skiff's sway frequency lies in the owner's
    /// 0.2-0.45 and her bank clamp in 0-8 degrees - the two numbers the
    /// gait editor shows her owner, so the bands are asked of the record.
    ///
    /// Asked twice: of every seed under 4000, which is what the fleet
    /// actually rolls, and of each type at the two ENDS of the seeded
    /// frequency draw, which no finite walk is sure to reach and which is
    /// where a table value that spills the band would show first.
    #[test]
    fn every_seeded_skiff_idles_and_banks_inside_the_owners_bands() {
        use crate::seeded::SkiffType;
        const BANK_DEGREES: std::ops::RangeInclusive<f32> = 0.0..=8.0;
        for t in SkiffType::ALL {
            walk_skiffs(t, |seed, g, _| {
                let f = g.idle_sway_frequency.0;
                assert!(
                    SKIFF_SWAY_BAND.contains(&f),
                    "{} seed {seed}: sway frequency {f:.4} is outside {SKIFF_SWAY_BAND:?}",
                    t.label()
                );
                let bank = g.head_turn_variance_degrees.0;
                assert!(
                    BANK_DEGREES.contains(&bank),
                    "{} seed {seed}: bank {bank:.2} degrees is outside {BANK_DEGREES:?}",
                    t.label()
                );
            });
        }
        for (name, idle) in skiffs::every_idle() {
            for seeded in [0.4, 1.2] {
                let f = skiff_pace(idle.shiver, seeded);
                assert!(
                    SKIFF_SWAY_BAND.contains(&f),
                    "the {name} at a seeded {seeded}: sway frequency {f:.5} is outside \
                     {SKIFF_SWAY_BAND:?}"
                );
            }
        }
    }

    /// #1381, the idle's companion to `no_two_craft_types_in_a_family_
    /// share_a_feel`. No two types in a family lie the same way at rest.
    ///
    /// The point of the whole idle half: one swell rocked a longship and a
    /// laden scow alike, and one 9 Hz buzz was worn by three craft with no
    /// engine between them. A type that lands later and forgets to say what
    /// it does at rest cannot quietly inherit its neighbour's.
    #[test]
    fn no_two_craft_types_in_a_family_share_an_idle() {
        let boats = boats::every_idle();
        assert_eq!(boats.len(), 6, "every boat type is built");
        for (i, (an, a)) in boats.iter().enumerate() {
            for (bn, b) in boats.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} lie the same way at rest");
            }
        }
        let skiffs = skiffs::every_idle();
        assert_eq!(skiffs.len(), 6, "every skiff type is built");
        for (i, (an, a)) in skiffs.iter().enumerate() {
            for (bn, b) in skiffs.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} lie the same way at rest");
            }
        }
    }

    /// #1381 proof 7. The editor's re-derive button writes exactly what a
    /// re-roll of the same seed writes.
    ///
    /// Its hover text promises "what an untouched avatar of this seed would
    /// show", and the seeded derivation is craft-aware now, so a button
    /// still calling `GaitParams::for_seed` would hand a wagon the buzz she
    /// does not have and make its own sentence false. Asked of the four
    /// craft families, which are the only ones the derivation touches - the
    /// helicopter's since #1614, which stills her and gives her a lean, and
    /// the airplane's since #1617, which stills her and gives her none.
    #[test]
    fn the_editors_reseed_agrees_with_a_re_roll() {
        let mut checked = 0;
        for seed in 0u64..400 {
            let family = ChassisFamily::for_seed(seed);
            if !matches!(
                family,
                ChassisFamily::Boat
                    | ChassisFamily::Skiff
                    | ChassisFamily::Helicopter
                    | ChassisFamily::Airplane
            ) {
                continue;
            }
            let from_record = crate::avatar_for_seed(seed)
                .gait
                .expect("a seeded default carries a gait section");
            assert_eq!(
                seeded_gait(seed),
                from_record,
                "seed {seed} ({family:?}): the re-derive button and the re-roll disagree"
            );
            checked += 1;
        }
        assert!(checked > 0, "no craft seed exercised the claim");
    }

    /// PRINT-ONLY. One line per type for the owner's idle page: what she
    /// does at rest now, and what to look for in a hard turn (#1381).
    ///
    /// The page beside the drive card is written from THIS, so its numbers
    /// are the code's rather than a transcription - the idle is a taste
    /// call (epic #1359 rule 12) and a taste call shown with the wrong
    /// numbers is worse than none.
    #[test]
    #[ignore = "the owner's idle page for #1381"]
    fn print_the_idle_page() {
        use crate::pds::avatar::gait::{BOAT_ROLL, NOMINAL_SWAY_HZ, SKIFF_SHIVER_HZ};
        // The seeded amplitude band, which every multiplier below rides.
        const LO: f32 = 0.005;
        const HI: f32 = 0.025;
        println!("BOATS - heave (mm) and list (degrees) over the seeded band");
        println!(
            "{:<12} {:>5} {:>14} {:>5} {:>14}",
            "type", "xheave", "heave mm", "xlist", "list deg"
        );
        for (name, idle) in boats::every_idle() {
            let list = |a: f32| (a * BOAT_ROLL * idle.list).to_degrees();
            println!(
                "{name:<12} {:>5.1} {:>6.0} - {:<5.0} {:>5.1} {:>6.1} - {:<5.1}",
                idle.heave,
                LO * idle.heave * 3.0 * 1000.0,
                HI * idle.heave * 3.0 * 1000.0,
                idle.list,
                list(LO),
                list(HI),
            );
        }
        println!("\nSKIFFS - shiver (mm at Hz) and bank clamp (degrees)");
        println!(
            "{:<14} {:>7} {:>14} {:>7} {:>6}",
            "type", "xshiver", "shiver mm", "Hz", "bank"
        );
        for (name, idle) in skiffs::every_idle() {
            match idle.shiver {
                Some(s) => {
                    let pace = |f: f32| SKIFF_SHIVER_HZ * (f / NOMINAL_SWAY_HZ);
                    println!(
                        "{name:<14} {:>7.1} {:>6.1} - {:<5.1} {:>4.1}-{:<4.1} {:>5.1}",
                        s.amplitude,
                        LO * s.amplitude * 0.6 * 1000.0,
                        HI * s.amplitude * 0.6 * 1000.0,
                        pace(engine_pace(s.hz, 0.4)),
                        pace(engine_pace(s.hz, 1.2)),
                        idle.bank_degrees,
                    );
                }
                None => println!(
                    "{name:<14} {:>7} {:>14} {:>7} {:>6.1}",
                    "-", "still", "-", idle.bank_degrees
                ),
            }
        }
    }

    /// #1381 proof 6. The craft-aware gait survives the sanitiser unchanged
    /// for every seed, as the craft-blind one always did.
    ///
    /// It is not obvious: the derivation multiplies the seeded amplitude by
    /// up to 1.8 against a 0.2 cap, divides a list by 0.24 against a
    /// 60-degree cap, and moves the frequency against a 3 Hz cap. A value
    /// the sanitiser rewrote would be one the owner never published and
    /// every peer would see differently.
    #[test]
    fn the_craft_aware_seeded_gait_survives_sanitize_unchanged() {
        for seed in 0u64..2000 {
            let g = seeded_gait(seed);
            let mut sanitized = g.clone();
            sanitized.sanitize();
            assert_eq!(g, sanitized, "seed {seed}'s seeded gait was rewritten");
        }
    }

    /// PRINT-ONLY. The mass band of every skiff type over seeds 0..4000,
    /// which is what `pds::avatar::gait::skiff_bank_sign`'s blend has to sit in
    /// the gap of (#1381).
    ///
    /// Re-run it after any change to a skiff's `mass_factor` or to the
    /// family's mass clamp, and move the blend to the measured gap: the
    /// direction a craft leans is decided by where her mass falls, so a
    /// band that crept across the blend would silently flip a whole type.
    #[test]
    #[ignore = "audit for #1381: the skiff mass bands the bank blend sits between"]
    fn audit_the_skiff_mass_bands() {
        use crate::seeded::SkiffType;
        use std::collections::BTreeMap;
        let mut bands: BTreeMap<&'static str, (f32, f32, usize)> = BTreeMap::new();
        for seed in 0u64..4000 {
            if ChassisFamily::for_seed(seed) != ChassisFamily::Skiff {
                continue;
            }
            let LocomotionConfig::Car(p) = skiff_locomotion(seed) else {
                panic!("a skiff seed builds a car preset");
            };
            let e =
                bands
                    .entry(SkiffType::for_seed(seed).label())
                    .or_insert((f32::MAX, f32::MIN, 0));
            e.0 = e.0.min(p.mass.0);
            e.1 = e.1.max(p.mass.0);
            e.2 += 1;
        }
        let mut rows: Vec<_> = bands.iter().collect();
        rows.sort_by(|a, b| a.1.0.partial_cmp(&b.1.0).expect("a real mass"));
        println!(
            "{:<14} {:>9} {:>9} {:>7}",
            "type", "min kg", "max kg", "seeds"
        );
        let mut prev: Option<(&str, f32)> = None;
        for (name, (lo, hi, n)) in rows {
            if let Some((pname, phi)) = prev {
                println!(
                    "        ---- gap {pname} {phi:.1} .. {name} {lo:.1} = {:.1} kg ----",
                    lo - phi
                );
            }
            println!("{name:<14} {lo:>9.1} {hi:>9.1} {n:>7}");
            prev = Some((name, *hi));
        }
        println!(
            "blend: leans in at or under {:.1}, rolls out at or over {:.1}",
            crate::pds::avatar::gait::BANK_LEANS_IN_BELOW_KG,
            crate::pds::avatar::gait::BANK_ROLLS_OUT_ABOVE_KG
        );
    }

    /// The two craft the owner DROVE and signed off keep the drive they
    /// were signed off with (#1361, #1368, kept by #1381's sweep).
    ///
    /// They are the yardsticks the other ten were set against, so a retune
    /// that moved one of them would move the whole fleet's reference
    /// without anybody deciding to. The roadster's case is the sharper one:
    /// #1381 grew `SkiffFeel` two damping fields, which means her `fn feel`
    /// now states two numbers it used to leave to `CarParams::default()`.
    /// They have to be the SAME two numbers, or her published record moves
    /// for a refactor - so this asks `CarParams` rather than repeating the
    /// literals.
    #[test]
    fn the_two_validated_craft_keep_the_drive_they_were_signed_off_with() {
        let sloop = boats::every_feel()
            .into_iter()
            .find(|(n, _)| *n == "Sloop")
            .expect("the sloop is built")
            .1;
        assert_eq!(
            (
                sloop.mass_factor,
                sloop.drive_accel,
                sloop.turn_accel,
                sloop.linear_damping,
                sloop.angular_damping
            ),
            (4.0, 9.0, 7.0, 1.5, 6.0),
            "the sloop is the boat yardstick and #1381 kept her"
        );

        let roadster = skiffs::every_feel()
            .into_iter()
            .find(|(n, _)| *n == "Roadster")
            .expect("the roadster is built")
            .1;
        assert_eq!(
            (
                roadster.mass_factor,
                roadster.drive_accel,
                roadster.turn_accel
            ),
            (1.0, 8.9, 2.0),
            "the roadster is the skiff yardstick and #1381 kept her"
        );
        let stock = crate::pds::avatar::locomotion::CarParams::default();
        assert_eq!(
            (roadster.linear_damping, roadster.angular_damping),
            (stock.linear_damping.0, stock.angular_damping.0),
            "the roadster's damping literals must be exactly what every skiff \
             silently shared before `SkiffFeel` grew the fields, or her record \
             moved for a refactor"
        );
    }

    /// THE PER-TYPE FEEL GUARD, first half (#1381). No two craft types in a
    /// family carry the same feel tuple.
    ///
    /// `distinct_hull_classes_drive_differently` pinned this for the hull
    /// ARRANGEMENTS until #1363 retired them, and vehicles promised
    /// it back with the feel sweep. It is the control for the sweep, and it
    /// FAILED TWICE at 0211f30: the junk carried the sloop's tuple bit for
    /// bit and the steam tug carried the scow's, each as an explicit
    /// placeholder written when its type landed.
    ///
    /// This is the cheap half and it reads the TABLE. It is not the claim
    /// that matters on its own - two types can share nothing here and still
    /// drive almost alike, and two types with the same tuple still differ
    /// under the wheel because the inertia follows the collider box (the
    /// junk yawed 80.6 deg/s to the sloop's 112.0 on identical numbers).
    /// The claim about what the fleet actually DOES is
    /// `player::spawn::tests::the_fleet_drives_in_the_agreed_order`, which
    /// runs the real drive systems - and for the aircraft
    /// `player::air_fleet::the_air_fleet_flies_in_the_agreed_order`, which
    /// runs the real flight systems (#1619).
    #[test]
    fn no_two_craft_types_in_a_family_share_a_feel() {
        let boats = boats::every_feel();
        assert_eq!(boats.len(), 6, "every boat type is built");
        for (i, (an, a)) in boats.iter().enumerate() {
            for (bn, b) in boats.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} carry the same feel tuple");
            }
        }
        let skiffs = skiffs::every_feel();
        assert_eq!(skiffs.len(), 6, "every skiff type is built");
        for (i, (an, a)) in skiffs.iter().enumerate() {
            for (bn, b) in skiffs.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} carry the same feel tuple");
            }
        }
        // The five helicopter types (#1614, #1621, #1624, #1628, #1630), each
        // her own tuple. What they DO with it is the air fleet's measured
        // half (`player::air_fleet::the_air_fleet_flies_in_the_agreed_order`,
        // #1619).
        let helicopters = helicopters::every_feel();
        assert_eq!(
            helicopters.len(),
            crate::seeded::HelicopterType::ALL.len(),
            "every helicopter type is built"
        );
        for (i, (an, a)) in helicopters.iter().enumerate() {
            for (bn, b) in helicopters.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} carry the same feel tuple");
            }
        }
        // And the four airplane types' (#1617, #1623, #1625, #1629), each
        // handling as her own - measured in the same guard.
        let airplanes = airplanes::every_feel();
        assert_eq!(
            airplanes.len(),
            crate::seeded::AirplaneType::ALL.len(),
            "every airplane type is built"
        );
        for (i, (an, a)) in airplanes.iter().enumerate() {
            for (bn, b) in airplanes.iter().skip(i + 1) {
                assert_ne!(a, b, "the {an} and the {bn} carry the same feel tuple");
            }
        }
    }

    /// The helicopter weight-support invariant: `hover_thrust ≈ mass · 9.81`,
    /// so a fresh airship floats at idle regardless of its seeded mass.
    #[test]
    fn airship_hover_thrust_cancels_gravity() {
        let mut checked = 0;
        for s in 0u64..400 {
            let (_, loco) = build_for_seed(s);
            if let LocomotionConfig::Helicopter(h) = loco {
                assert!(
                    (h.hover_thrust.0 - h.mass.0 * 9.81).abs() < 1.0,
                    "airship seed {s}: hover_thrust {} != mass·g {}",
                    h.hover_thrust.0,
                    h.mass.0 * 9.81
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "no airship seed exercised the invariant");
    }

    /// The default rotorcraft keeps the torques the preset's defaults give
    /// it - the reference the scaling is cut against (#1612).
    #[test]
    fn the_default_rotorcraft_keeps_its_torques() {
        let d = HelicopterParams::default();
        let (yaw, stabilize) = rotor_torques(d.mass.0, d.chassis_half_extents.0, 7.0);
        assert!((yaw - d.mass.0 * 7.0).abs() < 1e-3, "yaw {yaw}");
        assert!(
            (stabilize - d.stabilize_torque.0).abs() < 1e-3,
            "stabilise {stabilize}"
        );
    }

    /// Every seeded rotorcraft rights itself and turns as fast as the
    /// default body does, whatever its size (#1612): torque over INERTIA is
    /// the same for each, where a torque the same for each stood a light
    /// craft up three times as fast as a heavy one. The helicopters too
    /// (#1614), and the airships (#1657), each on its own type's turn.
    #[test]
    fn every_seeded_rotorcraft_rights_and_turns_as_the_default_does() {
        let d = HelicopterParams::default();
        let per_kg = |half: [f32; 3]| box_inertia_per_kg(half);
        let [d_pitch, d_yaw, _] = per_kg(d.chassis_half_extents.0);
        let righting = d.stabilize_torque.0 / (d.mass.0 * d_pitch);
        for s in (0u64..400).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Helicopter) {
            let (_, loco) = build_for_seed(s);
            let LocomotionConfig::Helicopter(p) = &loco else {
                panic!("helicopter seed {s} is not on the helicopter preset");
            };
            let [pitch, yaw, _] = per_kg(p.chassis_half_extents.0);
            let rights = p.stabilize_torque.0 / (p.mass.0 * pitch);
            assert!(
                (rights - righting).abs() < righting * 1e-3,
                "helicopter seed {s} rights at {rights:.3} rad/s2 against {righting:.3}"
            );
            // Her yaw: her OWN type's per kilogram on the default body - the
            // utility's 9, the trainer's 10 - so a turn of that over d_yaw
            // rad/s2 on her own, whatever her box.
            let turn = p.yaw_torque.0 / (p.mass.0 * yaw);
            let want = helicopters::feel_and_box(s.into()).0.yaw_accel / d_yaw;
            assert!(
                (turn - want).abs() < want * 1e-3,
                "helicopter seed {s} turns at {turn:.3} rad/s2 against {want:.3}"
            );
        }
        for s in (0u64..400).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Airship) {
            let (_, loco) = build_for_seed(s);
            let LocomotionConfig::Helicopter(p) = &loco else {
                panic!("airship seed {s} is not on the helicopter preset");
            };
            let [pitch, yaw, _] = per_kg(p.chassis_half_extents.0);
            let rights = p.stabilize_torque.0 / (p.mass.0 * pitch);
            assert!(
                (rights - righting).abs() < righting * 1e-3,
                "airship seed {s} rights at {rights:.3} rad/s2 against {righting:.3}"
            );
            // Her yaw, as a helicopter's: her own type's per kilogram on the
            // default body (#1657, #1658-#1663) - the balloon's 3.5 to the
            // blimp's 8 - whatever her box.
            let turn = p.yaw_torque.0 / (p.mass.0 * yaw);
            let want = airships::feel_and_box(s.into()).0.yaw_accel / d_yaw;
            assert!(
                (turn - want).abs() < want * 1e-3,
                "airship seed {s} turns at {turn:.3} rad/s2 against {want:.3}"
            );
        }
    }

    /// Every seeded vehicle locomotion must already sit inside the sanitiser's
    /// clamps - else a peer receiving the record would drive different physics
    /// than the owner built (the locomotion analogue of the visuals round-trip).
    #[test]
    fn vehicle_locomotion_survives_sanitize_unchanged() {
        for s in 0u64..400 {
            let (_, loco) = build_for_seed(s);
            let mut sanitized = loco.clone();
            sanitized.sanitize();
            assert_eq!(
                loco, sanitized,
                "seed {s} locomotion was rewritten by the sanitiser"
            );
        }
    }

    /// The seeded engine voice (and any node audio) must survive the
    /// sanitiser unchanged - the `visuals_survive_sanitize_unchanged` tree
    /// comparison skips the `audio` field, so a voice whose freqs / gains fell
    /// outside the audio clamps would rewrite the record without that test
    /// noticing (#796).
    #[test]
    fn seeded_audio_survives_sanitize_unchanged() {
        fn collect_audio(g: &Generator, out: &mut Vec<crate::pds::SovereignAudioConfig>) {
            out.push(g.audio.clone());
            for c in &g.children {
                collect_audio(c, out);
            }
        }
        for s in 0u64..400 {
            let Some(built) = visuals_for_seed(s) else {
                continue;
            };
            let mut sanitized = built.clone();
            sanitize_avatar_visuals(&mut sanitized);
            let (mut a, mut b) = (Vec::new(), Vec::new());
            collect_audio(&built, &mut a);
            collect_audio(&sanitized, &mut b);
            assert_eq!(a, b, "seed {s} audio was rewritten by the sanitiser");
        }
    }

    // `distinct_hull_classes_drive_differently` pinned that a barge and a
    // catamaran did not share one bit-identical locomotion config. Both hull
    // arrangements went with the legacy boat pipeline in #1363: a boat's feel
    // is a property of her craft TYPE now. It came back with #1381's sweep,
    // in two halves: `no_two_craft_types_in_a_family_share_a_feel` above
    // reads the table for all twelve types, and
    // `player::spawn::tests::the_fleet_drives_in_the_agreed_order` measures
    // what they do under the wheel. #1382 re-measured its width and left it -
    // see that test's `Window::GUARD`.

    use crate::pds::sanitize_avatar_visuals;

    fn family_dids() -> Vec<(ChassisFamily, String)> {
        // Hunt one DID per family so every builder is exercised.
        let mut found: Vec<(ChassisFamily, String)> = Vec::new();
        for s in 0u64..400 {
            let did = format!("did:test:{s}");
            let fam = ChassisFamily::for_did(&did);
            if !found.iter().any(|(f, _)| *f == fam) {
                found.push((fam, did));
            }
            if found.len() == ChassisFamily::ALL.len() {
                break;
            }
        }
        assert_eq!(
            found.len(),
            ChassisFamily::ALL.len(),
            "couldn't find a DID for every family"
        );
        found
    }

    #[test]
    fn deterministic_across_calls() {
        for (_, did) in family_dids() {
            let (a, la) = build_for_did(&did);
            let (b, lb) = build_for_did(&did);
            assert_eq!(a, b, "visuals must be bit-identical for {did}");
            assert_eq!(la, lb, "locomotion must be bit-identical for {did}");
        }
    }

    #[test]
    fn locomotion_matches_family() {
        for (fam, did) in family_dids() {
            let (_, loco) = build_for_did(&did);
            let tag = loco.kind_tag();
            let expected = match fam {
                ChassisFamily::Boat => "hover_boat",
                ChassisFamily::Airship | ChassisFamily::Helicopter => "helicopter",
                ChassisFamily::Humanoid
                | ChassisFamily::Beast
                | ChassisFamily::Winged
                | ChassisFamily::Dinosaur
                | ChassisFamily::Bug => "humanoid",
                ChassisFamily::Skiff => "car",
                ChassisFamily::Airplane => "airplane",
            };
            assert_eq!(tag, expected, "family {fam:?} got locomotion {tag}");
        }
    }

    #[test]
    fn visuals_survive_sanitize_unchanged() {
        // The builders must emit records already inside every sanitiser
        // bound - if the sanitiser rewrites anything, a peer receiving
        // the record would see different geometry than the owner built.
        // Rotations are compared with an epsilon because the sanitiser
        // renormalises every quaternion, which can shift the last ulp
        // of an already-normalised rotation.
        fn assert_tree_eq(a: &Generator, b: &Generator, fam: ChassisFamily) {
            assert_eq!(a.kind, b.kind, "{fam:?}: kind rewritten by sanitiser");
            assert_eq!(
                a.transform.translation, b.transform.translation,
                "{fam:?}: translation rewritten"
            );
            assert_eq!(
                a.transform.scale, b.transform.scale,
                "{fam:?}: scale rewritten"
            );
            for i in 0..4 {
                assert!(
                    (a.transform.rotation.0[i] - b.transform.rotation.0[i]).abs() < 1e-5,
                    "{fam:?}: rotation rewritten beyond renormalisation: {:?} vs {:?}",
                    a.transform.rotation,
                    b.transform.rotation
                );
            }
            assert_eq!(a.children.len(), b.children.len(), "{fam:?}: child dropped");
            for (ca, cb) in a.children.iter().zip(b.children.iter()) {
                assert_tree_eq(ca, cb, fam);
            }
        }

        for (fam, did) in vehicle_dids() {
            let built = visuals_for_did(&did).expect("a vehicle assembles a tree");
            let mut sanitized = built.clone();
            sanitize_avatar_visuals(&mut sanitized);
            assert_tree_eq(&built, &sanitized, fam);
        }
        // Sweep rather than trust the three hand-picked DIDs: since #1361 an
        // airship-class bridge scale rides the root of every seeded boat and
        // skiff, and the sanitiser CLAMPS an over-cap scale product rather
        // than rejecting it - so a part that set its own scale too deep under
        // the root would be silently shrunk back for some seeds only.
        for s in 0u64..400 {
            let Some(built) = visuals_for_seed(s) else {
                continue;
            };
            let mut sanitized = built.clone();
            sanitize_avatar_visuals(&mut sanitized);
            assert_tree_eq(&built, &sanitized, ChassisFamily::for_seed(s));
        }
    }

    /// No craft's deepest node scale reaches the sanitiser's cap on the
    /// product of scales down any root-to-leaf path.
    ///
    /// This used to measure the airship-class BRIDGE (#1361), a uniform factor
    /// on the visual root; that died with the last legacy pipeline in #1364
    /// and every seeded root is scale-free now. What it measures instead is
    /// the thing that actually risks the cap: a craft's own shaping scales,
    /// which the redesigned families lean on hard - a roadster's guard is a
    /// tube flattened 3.4x on one axis, and a hull's section is its node
    /// scale. The sanitiser CLAMPS an over-cap product rather than rejecting
    /// it, so a part that set one too deep under the root would be silently
    /// shrunk back for some seeds only.
    #[test]
    fn no_craft_leans_on_a_node_scale_the_sanitiser_would_clamp() {
        use crate::pds::sanitize::{accumulated_scale, limits::MAX_AVATAR_SCALE_PRODUCT};
        let mut worst: f32 = 0.0;
        for s in 0u64..600 {
            let Some(built) = visuals_for_seed(s) else {
                continue;
            };
            assert_eq!(
                built.transform.scale.0, [1.0; 3],
                "seed {s}: a seeded craft's visual ROOT carries a scale - the \
                 airship-class bridge died with #1364 and nothing should have \
                 put one back"
            );
            worst = worst.max(accumulated_scale(&built));
        }
        assert!(
            worst > 1.0,
            "no seeded craft shaped anything with a node scale at all, so this \
             measures nothing"
        );
        assert!(
            worst < MAX_AVATAR_SCALE_PRODUCT,
            "deepest scale product {worst} is at the sanitiser cap \
             {MAX_AVATAR_SCALE_PRODUCT} - the craft would be clamped smaller \
             than it was built"
        );
    }

    /// A seeded skiff's tyres rest exactly on the ground its own suspension
    /// settles at - for the seeded wheel it actually rolls on, not a nominal
    /// one. The fixed 0.55 m drop this replaced floated or sank them by
    /// centimetres across the seeded radius band even before #1361 doubled
    /// everything (#1361).
    ///
    /// In its #1364 form the tyre line is read off the machine's own
    /// [`BodyPlan`](skiffs::BodyPlan) rather than off a blueprint `ride_y`
    /// that a reader had to keep in step with the wheels: an axle is one wheel
    /// radius above the ground by construction now, so the only thing left to
    /// check is that the assembler dropped the body by the right amount.
    #[test]
    fn a_seeded_skiffs_tyres_rest_on_its_own_suspension_ground_line() {
        let compression = static_suspension_compression(
            SKIFF_REF_MASS,
            CarParams::default().suspension_stiffness.0,
        );
        let mut checked = 0;
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Skiff) {
            let (body, loco) = build_for_seed(s);
            let LocomotionConfig::Car(p) = &loco else {
                panic!("seed {s} is a skiff without car locomotion");
            };
            let visuals = body.visuals().expect("a skiff assembles a tree");
            assert_eq!(
                visuals.transform.scale.0, [1.0; 3],
                "seed {s}: a skiff is authored at the size she is drawn at since \
                 #1364, so her root carries no scale bridge"
            );
            let drop = -visuals.transform.translation.0[1];
            let ride = p.chassis_half_extents.0[1] + p.suspension_rest_length.0 - compression;
            // The play view (#1360) stands a craft at this height from the
            // seeded params alone. The two agree because the preset scales
            // stiffness with mass, so the seed cancels - assert it per seed
            // rather than trusting the algebra.
            assert!(
                (ground_ride_height(&loco).expect("a skiff settles on a suspension") - ride).abs()
                    < 1e-4,
                "seed {s}: ground_ride_height disagrees with the family derivation"
            );
            // The datum floats `ride - drop` over the ground, and the plan says
            // how far under the datum the ground is meant to be.
            let datum = ride - drop;
            let want = skiffs::datum_height_for_seed(s.into()).expect("a skiff has a body plan");
            assert!(
                (datum - want).abs() < 1e-4,
                "seed {s}: the tyres sit {} m off the ground line",
                datum - want
            );
            checked += 1;
        }
        assert!(checked > 0, "no skiff seed exercised the drop");
    }

    /// A seeded boat floats on its own painted waterline and hovers clear of
    /// the ground on land - the two equilibria the derived drop + suspension
    /// rest length exist to satisfy at once (#1361).
    #[test]
    fn a_seeded_boat_floats_on_its_waterline_and_hovers_over_land() {
        let compression = static_suspension_compression(
            BOAT_REF_MASS,
            HoverBoatParams::default().suspension_stiffness.0,
        );
        let mut checked = 0;
        for s in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Boat) {
            let (body, loco) = build_for_seed(s);
            let LocomotionConfig::HoverBoat(p) = &loco else {
                panic!("seed {s} is a boat without hover-boat locomotion");
            };
            let visuals = body.visuals().expect("a boat assembles a tree");
            assert_eq!(
                visuals.transform.scale.0[1], 1.0,
                "seed {s}: a boat is authored at the size she is drawn at since #1363, \
                 so her root carries no scale bridge"
            );
            let drop = -visuals.transform.translation.0[1];
            // On water buoyancy rests the chassis origin `water_rest_length`
            // above the surface, so this is the waterline meeting the water.
            assert!(
                (drop - p.water_rest_length.0).abs() < 1e-6,
                "seed {s}: waterline sits {} m off the surface",
                p.water_rest_length.0 - drop
            );
            // On land the suspension has to hold the hull where the assembler
            // wants it, keel clear of the ground.
            let ride = p.chassis_half_extents.0[1] + p.suspension_rest_length.0 - compression;
            assert!(
                (ground_ride_height(&loco).expect("a boat settles on a suspension") - ride).abs()
                    < 1e-4,
                "seed {s}: ground_ride_height disagrees with the family derivation"
            );
            // The DRAWN hull's draft: the blueprint's fin draft on a sloop,
            // and on a runabout her own canoe body plus a skeg (#1372).
            let (_, draft, _) = boats::feel_and_draft(s.into());
            let want = boats::land_ride_height(draft);
            assert!(
                (ride - want).abs() < 1e-4,
                "seed {s}: hull rides at {ride} m, wanted {want} m"
            );
            // The keel clears the ground by a quarter of her draft.
            let keel = ride - drop - draft;
            assert!(
                keel > 0.0 && (keel - 0.25 * draft).abs() < 1e-4,
                "seed {s}: the keel sits {keel} m off the ground"
            );
            checked += 1;
        }
        assert!(checked > 0, "no boat seed exercised the drop");
    }

    #[test]
    fn no_family_carries_a_pfp_sign() {
        // #733 removed the identity signs (chest badge / hull decal / bow
        // crest) from every chassis - pin the removal so a future part
        // can't quietly reintroduce one.
        use crate::pds::generator::GeneratorKind;
        fn has_sign(g: &Generator) -> bool {
            matches!(g.kind, GeneratorKind::Sign { .. }) || g.children.iter().any(has_sign)
        }
        for (fam, did) in vehicle_dids() {
            let built = visuals_for_did(&did).expect("a vehicle assembles a tree");
            assert!(!has_sign(&built), "{fam:?} avatar still carries a sign");
        }
    }

    /// A boat's aura leaves the hull she actually has (#1363).
    ///
    /// The funnel-presence test this replaces asked whether the seed had
    /// rolled a `Stack` part, and a boat has no parts any more: the mount is
    /// read off her own [`HullProfile`], so it cannot be anywhere the hull is
    /// not. A wake leaves at the after end of the wetted length rather than at
    /// the transom, which on a hull with this much rocker is clear of the
    /// water.
    #[test]
    fn a_boats_aura_leaves_her_own_hull() {
        let mut checked = 0;
        for s in (0u64..400).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Boat) {
            let bp = VehicleBlueprint::from_seed(s)
                .and_then(|b| b.boat().copied())
                .expect("a boat has a blueprint");
            let wake = fx_mount(ParticleAura::Wake, ChassisFamily::Boat, s.into());
            assert!(
                wake[2] < 0.0 && wake[2] >= -bp.hull_len * 0.5 - 1e-3,
                "seed {s}: a wake at z {} is not abaft amidships and within the \
                 transom",
                wake[2]
            );
            assert!(
                wake[1] < 0.0 && wake[1] > -bp.draft,
                "seed {s}: a wake at y {} is not just under the waterline",
                wake[1]
            );
            let motes = fx_mount(ParticleAura::ArcaneMotes, ChassisFamily::Boat, s.into());
            assert!(
                motes[1] > bp.freeboard,
                "seed {s}: decorative motes at y {} are not over the deck",
                motes[1]
            );
            checked += 1;
        }
        assert!(checked > 0, "no boat seed exercised the aura mount");
    }

    #[test]
    fn build_for_did_equals_build_for_seed_of_hashed_did() {
        for (_, did) in family_dids() {
            let (va, la) = build_for_did(&did);
            let (vb, lb) = build_for_seed(fnv1a_64(&did));
            assert_eq!(
                va, vb,
                "visuals diverged from the hashed-DID seed for {did}"
            );
            assert_eq!(
                la, lb,
                "locomotion diverged from the hashed-DID seed for {did}"
            );
        }
    }

    #[test]
    fn build_for_seed_is_deterministic() {
        let (a, la) = build_for_seed(0xC0FF_EE12_3456_789A);
        let (b, lb) = build_for_seed(0xC0FF_EE12_3456_789A);
        assert_eq!(a, b);
        assert_eq!(la, lb);
    }

    /// The pinned re-roll's craft axis and the builder agree, for all
    /// twelve types (#1380).
    ///
    /// The editor's craft row promises that locking a type and re-rolling
    /// lands on an avatar that IS that type. Three separate things have to
    /// hold for that: the hunt finds a seed at all, the seed's own pick
    /// reports the pinned type through the ordinary `CraftType::for_seed`
    /// path (not just through the hunt's predicate, which could agree with
    /// itself while both drifted from the pick), and the builder draws it
    /// rather than falling back to the family floor.
    ///
    /// The last is why this lives here rather than beside `AvatarPins`:
    /// `overlands_worlds` cannot see a builder, and a pin that resolves to a
    /// seed drawn as somebody else's craft is exactly the failure an owner
    /// would report as "the lock does not work".
    #[test]
    fn a_pinned_craft_type_is_the_type_the_builder_draws() {
        use crate::seeded::{AvatarPins, CraftType};

        for craft in CraftType::BOATS
            .into_iter()
            .chain(CraftType::SKIFFS)
            .chain(CraftType::HELICOPTERS)
            .chain(CraftType::AIRPLANES)
            .chain(CraftType::AIRSHIPS)
        {
            let mut pins = AvatarPins::default();
            // Through the coupling method, as the UI writes it: locking a
            // craft is also what pins the chassis.
            pins.lock_craft(Some(craft));
            assert_eq!(pins.chassis, Some(craft.family()));

            let found = pins
                .find_seed(0)
                .unwrap_or_else(|| panic!("{} is offered and unreachable", craft.label()));
            assert_eq!(
                CraftType::for_seed(found),
                Some(craft),
                "the hunt accepted seed {found} for {}, which the pick does not call one",
                craft.label()
            );

            let (body, _) = build_for_seed(found);
            let visuals = body.visuals().expect("a vehicle seed assembles geometry");
            assert!(
                !visuals.children.is_empty(),
                "{} built an empty tree from seed {found}",
                craft.label()
            );
        }
    }

    /// Seeded FX must actually land on the tree: a seed whose anchor rolls a
    /// signature aura grows a `ParticleSystem` node, and a seed with a voice
    /// sets the root audio. Proves the [`fx::attach`] wiring, not just the
    /// spec deriver.
    #[test]
    fn seeded_fx_attaches_emitter_and_voice() {
        use crate::pds::generator::GeneratorKind;
        use crate::seeded::{AvatarFx, AvatarVoice, ParticleAura};
        fn has_particles(g: &Generator) -> bool {
            matches!(g.kind, GeneratorKind::ParticleSystem(..))
                || g.children.iter().any(has_particles)
        }

        // Hunt a seed with a non-None aura and one with a non-None voice.
        let mut aura_seed = None;
        let mut voice_seed = None;
        for s in 0u64..400 {
            let fx = AvatarFx::for_seed(s);
            if aura_seed.is_none() && fx.aura != ParticleAura::None {
                aura_seed = Some(s);
            }
            if voice_seed.is_none() && fx.voice != AvatarVoice::None {
                voice_seed = Some(s);
            }
            if aura_seed.is_some() && voice_seed.is_some() {
                break;
            }
        }
        let aura_seed = aura_seed.expect("no seed rolled a particle aura");
        let voice_seed = voice_seed.expect("no seed rolled a voice");

        let built = visuals_for_seed(aura_seed).expect("a vehicle assembles a tree");
        assert!(
            has_particles(&built),
            "aura seed {aura_seed} grew no ParticleSystem"
        );

        let built = visuals_for_seed(voice_seed).expect("a vehicle assembles a tree");
        assert!(
            !matches!(built.audio, crate::pds::SovereignAudioConfig::None),
            "voice seed {voice_seed} set no body audio"
        );
    }

    #[test]
    fn the_humanoid_family_is_rigged_and_resolves_without_a_fetch() {
        // The #1060 contract, and the reason a seeded default still works
        // for a peer nobody has ever heard of: the engine body is rolled
        // locally from the same seed, so two clients agree on the person
        // AND on the wardrobe key it would be saved under, with nothing
        // exchanged.
        let seed = (0u64..400)
            .find(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Humanoid)
            .expect("some seed rolls a humanoid");
        let (body, loco) = build_for_seed(seed);
        let rig = body.rigged_ref().expect("the humanoid family is rigged");
        let resolved = rig
            .resolved
            .as_ref()
            .expect("seeded bodies resolve locally - no PDS round trip");
        assert_eq!(rig.avatar.len(), 13, "a deterministic TID rkey");
        assert!(body.visuals().is_none(), "no generator tree to walk");
        assert_eq!(loco.kind_tag(), "humanoid", "a rigged body walks");

        let (again, _) = build_for_seed(seed);
        let again = again.rigged_ref().expect("still rigged");
        assert_eq!(rig.avatar, again.avatar, "the rkey must be deterministic");
        assert_eq!(
            resolved.body,
            again.resolved.as_ref().expect("resolved").body,
            "the person must be deterministic"
        );
    }

    /// The first `count` seeds that roll one of `family`.
    fn seeds_of(family: ChassisFamily, count: usize) -> Vec<u64> {
        (0u64..)
            .filter(|&s| ChassisFamily::for_seed(s) == family)
            .take(count)
            .collect()
    }

    /// The first `count` seeds that roll a beast, a family about one seed in
    /// 48 lands in.
    fn beast_seeds(count: usize) -> Vec<u64> {
        seeds_of(ChassisFamily::Beast, count)
    }

    /// A seeded dinosaur, insect or spider is rolled locally as a beast is, of
    /// every family of its own, lying on a collider of its own, with nothing for
    /// its own client to correct; and one draws out of all their families.
    #[test]
    fn the_seeded_dinosaurs_and_insects_are_of_every_family_and_settled() {
        use symbios_avatar::animal::species::Family;
        for family in [ChassisFamily::Dinosaur, ChassisFamily::Bug] {
            let is_one = |own: Family| match family {
                ChassisFamily::Dinosaur => own.is_dinosaur(),
                _ => own.is_shelled(),
            };
            let mut met = std::collections::HashSet::new();
            for seed in seeds_of(family, 150) {
                let record = crate::pds::avatar::wardrobe::engine_animal_for_seed(family, seed);
                let symbios_avatar::Archetype::Animal(params) = &record.archetype else {
                    panic!("seed {seed} rolled no animal");
                };
                assert!(record.extras.is_empty(), "seed {seed}: {:?}", record.extras);
                met.insert(params.kind().family);
            }
            for own in Family::all() {
                assert_eq!(met.contains(&own), is_one(own), "{}", own.name());
            }
            for seed in seeds_of(family, 40) {
                let record = crate::avatar_for_seed(seed);
                assert_eq!(
                    (record.body.clone(), record.locomotion.clone()),
                    build_for_seed(seed)
                );
                let LocomotionConfig::Humanoid(p) = &record.locomotion else {
                    panic!("seed {seed} walks on {}", record.locomotion.kind_tag());
                };
                assert!(p.is_lying(), "seed {seed} stands in a person's capsule");
                let mut again = record.clone();
                again.sanitize();
                assert_eq!(again, record, "seed {seed}: the sanitiser moved it");
                assert!(
                    !crate::pds::avatar::locomotion::restore_body_shape(&mut again),
                    "seed {seed}: its owner's client refitted it"
                );
                let wire = serde_json::to_string(&record.locomotion).expect("it writes");
                let decoded: LocomotionConfig = serde_json::from_str(&wire).expect("it reads");
                assert_eq!(decoded, record.locomotion, "seed {seed}: the wire moved it");
            }
        }
    }

    /// #1060's contract on four legs (#1808): a beast is rolled locally from
    /// the seed, so two clients agree on the animal and on its wardrobe key
    /// with nothing exchanged, and it stands on the preset cut to its trunk,
    /// wearing nothing.
    #[test]
    fn the_beast_family_is_rigged_and_resolves_without_a_fetch() {
        for seed in beast_seeds(12) {
            let (body, loco) = build_for_seed(seed);
            let rig = body.rigged_ref().expect("the beast family is rigged");
            let resolved = rig
                .resolved
                .as_ref()
                .expect("seeded bodies resolve locally - no PDS round trip");
            assert!(
                matches!(
                    resolved.body.archetype,
                    symbios_avatar::Archetype::Animal(_)
                ),
                "seed {seed} rolled no beast"
            );
            assert_eq!(rig.avatar.len(), 13, "a deterministic TID rkey");
            assert!(body.visuals().is_none(), "no generator tree to walk");
            assert!(
                rig.attachments.is_empty() && resolved.attachments.is_empty(),
                "seed {seed}: a seeded body wears nothing"
            );
            let LocomotionConfig::Humanoid(p) = &loco else {
                panic!("seed {seed}: a beast walks, on {}", loco.kind_tag());
            };
            assert!(p.is_lying(), "seed {seed} stands in a person's capsule");
            assert_eq!(
                (body.clone(), loco.clone()),
                build_for_seed(seed),
                "seed {seed}: the beast must be deterministic"
            );
        }
    }

    /// The seeded beasts are of every family the engine has a species of
    /// (#2128), about one in eight of them a cross of two, and one in some
    /// twelve of those that are plain by birth has something out of a fable.
    #[test]
    fn the_seeded_beasts_are_of_every_family() {
        use symbios_avatar::animal::species::Family;
        use symbios_avatar::{Archetype, animal::HEIGHTS};
        let mut families = std::collections::HashMap::new();
        let mut species = std::collections::HashSet::new();
        let (mut crosses, mut plain, mut fabled) = (0, 0, 0);
        for seed in beast_seeds(600) {
            let record = crate::pds::avatar::wardrobe::engine_beast_for_seed(seed);
            let Archetype::Animal(params) = &record.archetype else {
                panic!("seed {seed} rolled no beast");
            };
            let own = params.kind();
            *families.entry(own.family).or_insert(0) += 1;
            species.insert(own.name);
            crosses += i32::from(params.cross.is_some());
            if own.is_adorned() {
                assert!(record.extras.is_empty(), "seed {seed}: {:?}", record.extras);
            } else {
                plain += 1;
                fabled += i32::from(!record.extras.is_empty());
            }
            let tall = params.animal().tall;
            assert!(
                (HEIGHTS.0..=HEIGHTS.1).contains(&tall),
                "seed {seed}: {tall} m at the back"
            );
        }
        for family in Family::all() {
            let met = families.get(&family).copied().unwrap_or(0);
            let other = family.flies() || family.is_dinosaur() || family.is_shelled();
            assert_eq!(met > 9, !other, "{met} {} of 600", family.name());
        }
        assert!(species.len() > 28, "{species:?}");
        assert!((40..=120).contains(&crosses), "{crosses} crosses of 600");
        assert!(
            fabled * 22 > plain && fabled * 7 < plain,
            "{fabled} fables of {plain}"
        );
    }

    /// A seeded beast's record is as a peer decodes it, and its own client has
    /// nothing to correct: the sanitiser moves nothing, and the owner's defence
    /// against a preset and a body written apart finds them together (#1808).
    /// A body that came out of the fit unrigged would stand in a person's
    /// capsule, and it would be caught here.
    #[test]
    fn a_seeded_beast_is_settled_as_it_is_given() {
        for seed in beast_seeds(60) {
            let record = crate::avatar_for_seed(seed);
            let mut again = record.clone();
            again.sanitize();
            assert_eq!(again, record, "seed {seed}: the sanitiser moved it");
            assert!(
                !crate::pds::avatar::locomotion::restore_body_shape(&mut again),
                "seed {seed}: its owner's client refitted it"
            );
            let wire = serde_json::to_string(&record.locomotion).expect("a locomotion config");
            let decoded: LocomotionConfig = serde_json::from_str(&wire).expect("it decodes");
            assert_eq!(decoded, record.locomotion, "seed {seed}: the wire moved it");
        }
    }

    /// Beasts are bodies the game must really draw, so these are built whole,
    /// as a client builds them, rather than read off the skeleton as the fit
    /// is. A handful: a body takes about a second (the sweep over hundreds was
    /// run by hand when the family came, #1808).
    #[test]
    fn seeded_beasts_build() {
        for seed in beast_seeds(4) {
            let record = crate::pds::avatar::wardrobe::engine_beast_for_seed(seed);
            assert!(
                symbios_avatar::Avatar::build_with(&record, &Default::default()).is_some(),
                "seed {seed} does not build"
            );
        }
    }

    /// The first `count` seeds that roll a winged body, a family about one seed
    /// in 55 lands in.
    fn winged_seeds(count: usize) -> Vec<u64> {
        seeds_of(ChassisFamily::Winged, count)
    }

    /// #1060's contract with wings (#1882): a winged body is rolled locally
    /// from the seed, so two clients agree on the animal and on its wardrobe
    /// key with nothing exchanged, and it stands on the preset fitted to it -
    /// upright under a bird, lying under a bat or a glider - with the flight
    /// section the fit gives it, wearing nothing.
    #[test]
    fn the_winged_family_is_rigged_and_resolves_without_a_fetch() {
        use crate::pds::avatar::RiggedKind;
        for seed in winged_seeds(12) {
            let (body, loco) = build_for_seed(seed);
            let rig = body.rigged_ref().expect("the winged family is rigged");
            let resolved = rig
                .resolved
                .as_ref()
                .expect("seeded bodies resolve locally - no PDS round trip");
            let kind = RiggedKind::of_record(&resolved.body);
            assert!(kind.is_winged(), "seed {seed} rolled no winged body");
            assert_eq!(rig.avatar.len(), 13, "a deterministic TID rkey");
            assert!(body.visuals().is_none(), "no generator tree to walk");
            assert!(
                rig.attachments.is_empty() && resolved.attachments.is_empty(),
                "seed {seed}: a seeded body wears nothing"
            );
            let LocomotionConfig::Humanoid(p) = &loco else {
                panic!("seed {seed}: a winged body walks, on {}", loco.kind_tag());
            };
            assert!(p.flies(), "seed {seed}: a winged body that cannot fly");
            assert_eq!(
                p.is_lying(),
                kind.lies_level(),
                "seed {seed}: a {kind:?} in the wrong posture's collider"
            );
            assert_eq!(
                (body.clone(), loco.clone()),
                build_for_seed(seed),
                "seed {seed}: the winged body must be deterministic"
            );
        }
    }

    /// The seeded winged bodies are of every family that flies (#1882, #2131):
    /// the birds the most of them, the bats and the glider among them, and a
    /// cross as often as on four legs.
    #[test]
    fn the_seeded_winged_bodies_are_of_every_family_that_flies() {
        use symbios_avatar::Archetype;
        use symbios_avatar::animal::species::Family;
        let mut families = std::collections::HashMap::new();
        let mut crosses = 0;
        for seed in winged_seeds(600) {
            let record = crate::pds::avatar::wardrobe::engine_winged_for_seed(seed);
            let Archetype::Animal(params) = &record.archetype else {
                panic!("seed {seed} rolled no winged body");
            };
            *families.entry(params.kind().family).or_insert(0) += 1;
            crosses += i32::from(params.cross.is_some());
            assert!(record.extras.is_empty(), "seed {seed}: {:?}", record.extras);
        }
        println!("{families:?}, {crosses} crosses");
        for family in Family::all() {
            let met = families.get(&family).copied().unwrap_or(0);
            assert_eq!(met > 8, family.flies(), "{met} {} of 600", family.name());
        }
        assert!((20..=120).contains(&crosses), "{crosses} crosses of 600");
    }

    /// A seeded winged body's record is as a peer decodes it, and its own
    /// client has nothing to correct: the sanitiser moves nothing, and the
    /// owner's defence against a preset and a body written apart finds them
    /// together (#1882, as `a_seeded_beast_is_settled_as_it_is_given`).
    #[test]
    fn a_seeded_winged_body_is_settled_as_it_is_given() {
        for seed in winged_seeds(60) {
            let record = crate::avatar_for_seed(seed);
            let mut again = record.clone();
            again.sanitize();
            assert_eq!(again, record, "seed {seed}: the sanitiser moved it");
            assert!(
                !crate::pds::avatar::locomotion::restore_body_shape(&mut again),
                "seed {seed}: its owner's client refitted it"
            );
            let wire = serde_json::to_string(&record.locomotion).expect("a locomotion config");
            let decoded: LocomotionConfig = serde_json::from_str(&wire).expect("it decodes");
            assert_eq!(decoded, record.locomotion, "seed {seed}: the wire moved it");
        }
    }

    /// Winged bodies are bodies the game must really draw, so a handful are
    /// built whole, as a client builds them, as the beasts' are.
    #[test]
    fn seeded_winged_bodies_build() {
        for seed in winged_seeds(4) {
            let record = crate::pds::avatar::wardrobe::engine_winged_for_seed(seed);
            assert!(
                symbios_avatar::Avatar::build_with(&record, &Default::default()).is_some(),
                "seed {seed} does not build"
            );
        }
    }

    #[test]
    fn a_rigged_collider_matches_the_body_it_carries() {
        // The capsule is what `player::rigged` seats the skinned feet
        // against, so a capsule that disagreed with the body's stature
        // would sink it into the ground or float it above.
        for seed in (0u64..600).filter(|&s| ChassisFamily::for_seed(s) == ChassisFamily::Humanoid) {
            let stature = engine_stature(seed);
            let LocomotionConfig::Humanoid(p) = build_for_seed(seed).1 else {
                panic!("seed {seed} rolled a rigged body without humanoid locomotion");
            };
            let capsule = p.capsule_length.0 + 2.0 * p.capsule_radius.0;
            assert!(
                (capsule - stature).abs() < 0.05,
                "seed {seed}: a {stature:.2} m body in a {capsule:.2} m capsule"
            );
        }
    }

    #[test]
    fn distinct_seeds_yield_distinct_avatars() {
        // A re-roll must actually change the look.
        let (a, _) = build_for_seed(1);
        let (b, _) = build_for_seed(2);
        assert_ne!(a, b, "re-roll produced an identical avatar for two seeds");
    }

    /// #1359 owner decision 4, as a test at last (#1382): **machines are swept
    /// and turned, never blobs.** No boat, no skiff and - by #1611's decision
    /// 2, which carried the rule over - no helicopter and no airplane draws a
    /// [`GeneratorKind::BlobGroup`] node.
    ///
    /// A blob iso-surface is what the retired #778 pipeline built hulls from,
    /// and the owner's objection to it was that it looks ORGANIC - grown
    /// rather than manufactured - and that nothing can be predicted off it, so
    /// every trim line floats. The redesigned fleet uses Spine, Lathe, Bevel
    /// and Wedge instead. Blobs remain legal for a genuinely organic part, and
    /// none of the fourteen types has wanted one.
    ///
    /// The airship is deliberately NOT swept by this: she was never
    /// redesigned, she is the quality bar, and decision 4 is about the
    /// families that were drawn to it.
    #[test]
    fn no_seeded_boat_skiff_helicopter_or_airplane_draws_a_blob() {
        use crate::pds::generator::{BlobElement, BlobShape, GeneratorKind, PrimCommon};
        use crate::pds::types::Fp;
        fn blobs(g: &Generator, path: &str, out: &mut Vec<String>) {
            if matches!(g.kind, GeneratorKind::BlobGroup { .. }) {
                out.push(path.to_string());
            }
            for (i, child) in g.children.iter().enumerate() {
                blobs(child, &format!("{path}/{i}"), out);
            }
        }
        // THE CONTROL, first, so this cannot pass by looking at nothing or by
        // looking for a variant that has been renamed: a tree built HERE with
        // one blob in it is found, and found at the right path. Built rather
        // than made by breaking a builder, so the control cannot drift with
        // the fleet.
        let mut probe = Generator::default_cuboid();
        probe
            .children
            .push(Generator::from_kind(GeneratorKind::BlobGroup {
                elements: vec![BlobElement {
                    shape: BlobShape::Sphere,
                    radii: Fp3([0.5, 0.5, 0.5]),
                    blend: Fp(0.1),
                    ..Default::default()
                }],
                resolution: 16,
                common: PrimCommon::default(),
            }));
        let mut found = Vec::new();
        blobs(&probe, "0", &mut found);
        assert_eq!(found, ["0/0"], "the control blob was not detected");

        let (mut boats, mut skiffs, mut helicopters, mut airplanes) = (0, 0, 0, 0);
        for s in 0u64..900 {
            let family = ChassisFamily::for_seed(s);
            match family {
                ChassisFamily::Boat => boats += 1,
                ChassisFamily::Skiff => skiffs += 1,
                ChassisFamily::Helicopter => helicopters += 1,
                ChassisFamily::Airplane => airplanes += 1,
                _ => continue,
            }
            let tree = visuals_for_seed(s).expect("a vehicle seed assembles a tree");
            let mut found = Vec::new();
            blobs(&tree, "0", &mut found);
            assert!(
                found.is_empty(),
                "seed {s} ({family:?}) draws {} BlobGroup node(s) at {found:?} - \
                 owner decision 4 of #1359: machines are swept and turned",
                found.len()
            );
        }
        assert!(
            boats > 100 && skiffs > 100 && helicopters > 100 && airplanes > 100,
            "{boats} boats, {skiffs} skiffs, {helicopters} helicopters and {airplanes} \
             airplanes were swept"
        );
    }

    /// A seeded helicopter sits STILL on her skids and leans into her
    /// motion (#1614): the airship gait's heave and nose wander are both
    /// zero in her published gait - an envelope does both on the air, a
    /// machine on skids neither - and her lean is her type's, from the
    /// tandem's six degrees, flying flat (#1630), to the trainer's 18. Every
    /// seed, because the amplitude zeroed is the seed's own.
    #[test]
    fn a_seeded_helicopter_sits_still_and_leans_into_her_motion() {
        let mut seen = 0;
        for s in 0u64..600 {
            let gait = seeded_gait(s);
            if ChassisFamily::for_seed(s) != ChassisFamily::Helicopter {
                // And nothing else leans: the field is the helicopter's.
                assert_eq!(gait.lean_degrees, Fp::ZERO, "seed {s}");
                continue;
            }
            assert_eq!(gait.idle_sway_amplitude, Fp::ZERO, "seed {s}");
            assert_eq!(gait.head_turn_variance_degrees, Fp::ZERO, "seed {s}");
            assert_eq!(
                gait.lean_degrees,
                Fp(helicopters::idle_for(s.into()).lean_degrees)
            );
            assert!((6.0..=18.0).contains(&gait.lean_degrees.0), "seed {s}");
            seen += 1;
        }
        assert!(seen > 50, "only {seen} helicopters under 600");
    }
}
