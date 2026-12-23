//! Medieval castle - the theme's landmark, the castle of the book of hours: a
//! forest of blue cones over white walls. A ring wall with eight round towers
//! stands about a green court; a gate between two towers opens to a garden
//! with a fountain; behind it the keep, a great house among five towers, the
//! stair tower's cone the highest; to the west a white hall and its chapel,
//! to the east a range in oak and cream daub under red tiles.
//!
//! The buildings are a shape grammar (`medieval_castle.cga`), whose towers are
//! laid out by hand: what a new seed varies is the bays, the lights and the
//! garden's flowers. So what stands on it here - banners, arms, vanes and the
//! lanterns at the gate - fits every castle a room grows. Walls, towers,
//! floors, roofs and merlons are solid; the gate's passage is open, so that a
//! visitor can walk in, round the garden and up to the keep's door.

use std::collections::HashMap;

use crate::catalogue::items::street::statements;
use crate::catalogue::items::util::{attach, carried, footing, id_quat, plus};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{bracket, lantern};
use super::coats::{self, Coat};
use super::heraldry::{Charge, Gonfalon, shield, weathervane};

/// The lot's side, and the clearance round the castle.
const LOT: f32 = 75.0;
const CLEARANCE: f32 = 54.0;
/// The front of the gate's block, and of the towers beside it, on Z.
const GATE: f32 = -34.6;
const TOWERS: [f32; 3] = [6.2, -32.0, 3.2];

pub struct MedievalCastle;

impl CatalogueEntry for MedievalCastle {
    fn slug(&self) -> &'static str {
        "medieval_castle"
    }
    fn name(&self) -> &'static str {
        "Medieval Castle"
    }
    fn description(&self) -> &'static str {
        "A white castle under a forest of blue cones, its keep among five towers over a garden court."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 110.0,
        }
    }
    /// High ground, as its kind is built on.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The palette, keyed by the `Mat("...")` names the grammar emits.
fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let coats = [
        ("Lime", Coat::Lime),
        ("Stone", Coat::Ashlar),
        ("Paving", Coat::Paving),
        ("Slate", Coat::Slate),
        ("Tile", Coat::Tile),
        ("Cream", Coat::Cream),
        ("Planks", Coat::Upright(0.3)),
        ("Lit", Coat::Candlelit),
        ("Dark", Coat::Dark),
        ("Gold", Coat::Gold),
        ("Iron", Coat::Iron),
        ("Red", Coat::Vermilion),
        ("Blue", Coat::Lapis),
        ("Turf", Coat::Turf),
        ("Leaf", Coat::Leaf),
        ("Water", Coat::Water),
    ]
    .map(|(slot, coat)| (slot, SovereignMaterialSettings::from(coat)));
    coats
        .into_iter()
        .chain([("Trim", coats::dressed()), ("Oak", coats::oak())])
        .map(|(slot, material)| (slot.to_string(), material))
        .collect()
}

fn build_kind() -> GeneratorKind {
    GeneratorKind::Shape {
        grammar_source: statements(include_str!("medieval_castle.cga")).join("\n"),
        root_rule: "Lot".to_string(),
        footprint: Fp3([LOT, 0.0, LOT]),
        seed: 1410,
        materials: materials(),
        round_meshes: ["Cone", "Ring", "Tower"].map(str::to_string).to_vec(),
        solid_meshes: ["Cone", "Floor", "Gate", "Merlon", "Roof", "Tower", "Wall"]
            .map(str::to_string)
            .to_vec(),
    }
}

/// What the lord hangs out: two long banners and his arms at the gate, a
/// lantern to each side, and a gilded vane on each of the gate's towers.
fn colours() -> Vec<Generator> {
    let mut parts = shield(
        [0.0, 11.6, GATE - 0.06],
        2.3,
        Coat::Vermilion,
        (Charge::Lion, Coat::Gold),
    );
    let banner = Gonfalon {
        wide: 1.9,
        tall: 6.2,
        field: Coat::RedCloth,
        border: Coat::GoldCloth,
        charge: Charge::Lily,
        metal: Coat::Gold,
    };
    let [x, z, r] = TOWERS;
    for e in [-1.0, 1.0] {
        parts.extend(banner.hung([e * (x + 0.2), 12.6, z - r - 0.22]));
        let arm = [e * 2.75, 4.6, GATE - 0.20];
        let tip = plus(arm, [0.0, 0.0, -0.9]);
        parts.extend(carried(
            bracket([0.0; 3], [0.0, 0.0, -0.9]),
            arm,
            id_quat(),
            1.0,
        ));
        parts.extend(carried(
            lantern([0.0; 3], 0.12, 2.4),
            plus(tip, [0.0, 0.0, 0.05]),
            id_quat(),
            1.5,
        ));
        parts.push(weathervane([e * x, 14.6 + 2.15 + 10.0 + 1.35, z], 2.0));
    }
    // The keep's own colours, blue, down the stair tower and its neighbours.
    let blue = Gonfalon {
        wide: 1.7,
        tall: 6.4,
        field: Coat::BlueCloth,
        charge: Charge::Lion,
        ..banner
    };
    parts.extend(blue.hung([0.0, 16.2, 0.45]));
    parts
}

fn build_tree() -> Generator {
    let mut root = footing(LOT + 2.0, LOT + 2.0, [0.0, 0.0], CLEARANCE);
    let mut castle = Generator::from_kind(build_kind());
    castle.transform.translation = Fp3([-LOT / 2.0, 0.0, -LOT / 2.0]);
    attach(&mut root, castle);
    for part in colours() {
        attach(&mut root, part);
    }
    root
}
