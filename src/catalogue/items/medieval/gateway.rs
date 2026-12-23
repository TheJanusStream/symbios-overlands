//! Town Gate - the Medieval gateway: a passage framed in oak between two slim
//! white towers with blue cones, the guard's chamber jutting over it in cream
//! daub, the grate drawn up under its floor, and a lantern to each side.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    carried, firm, footing, id_quat, nest, plus, prim, quat_y, slab, tooth, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Framing, along, bracket, casement, corners, framed, knee, lantern, noses};
use super::coats::Coat;
use super::heraldry::{Charge, Gonfalon, shield};
use super::stonework::{Tower, flare, hipped, spire};

/// The step's top.
const FLOOR: f32 = 0.30;
/// The passage: half its width, its height, and half its depth.
const HALF: f32 = 1.30;
const HEAD: f32 = 4.20;
const DEEP: f32 = 0.86;
/// The towers' middles and radius.
const APART: f32 = 2.26;
const RADIUS: f32 = 0.90;
/// The chamber: half its width and depth, its floor and its plate.
const ROOM: [f32; 2] = [1.62, 1.12];
const SILL: f32 = 4.62;
const PLATE: f32 = 6.12;

pub struct MedievalGateway;

impl CatalogueEntry for MedievalGateway {
    fn slug(&self) -> &'static str {
        "medieval_gateway"
    }
    fn name(&self) -> &'static str {
        "Town Gate"
    }
    fn description(&self) -> &'static str {
        "A passage between two white towers with blue cones, the guard's painted chamber jutting over it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One tower on the origin, its cone and its slits.
fn tower() -> Vec<Generator> {
    let shaft = Tower {
        radius: RADIUS,
        tall: 5.75,
        batter: [0.13, 1.5],
        sides: 24,
        coat: Coat::Lime,
    };
    let mut parts = shaft.shaft();
    parts.push(flare(RADIUS, 5.25, 0.26, 24));
    parts.extend(spire([0.0, 5.60, 0.0], 1.42, 3.35, 24));
    parts.extend(shaft.slits(&[(-FRAC_PI_2, 2.35), (FRAC_PI_2, 2.35)], [0.13, 0.80]));
    parts
}

/// The guard's chamber over the passage, drawn from its floor.
fn chamber() -> Vec<Generator> {
    let [x, z] = ROOM;
    let tall = PLATE - SILL;
    let wall = Framing {
        wide: 2.0 * x,
        tall,
        member: 0.13,
        posts: &[-0.56, 0.56],
        rails: &[0.46],
        knees: &[
            ([-x + 0.09, tall - 0.09], [1.0, -1.0], 0.78),
            ([x - 0.09, tall - 0.09], [-1.0, -1.0], 0.78),
        ],
    };
    let mut parts = vec![firm(slab(
        [2.0 * x - 0.04, 0.16, 2.0 * z - 0.04],
        [0.0, SILL - 0.05, 0.0],
        Coat::Boards(0.2),
    ))];
    for turn in [0.0, PI] {
        let out = if turn == 0.0 { -z } else { z };
        let mut face = framed(&wall, Coat::Cream, Coat::Oak);
        face.extend(casement([0.0, 0.93, 0.0], [0.78, 0.66], [4, 3]));
        parts.extend(carried(face, [0.0, SILL, out], quat_y(turn), 1.0));
        parts.extend(noses(
            &along(6, 2.0 * x - 0.4),
            SILL - 0.20,
            out * 1.04,
            0.13,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.16, tall - 0.05, 2.0 * z - 0.2],
            [e * (x - 0.10), SILL + tall / 2.0, 0.0],
            Coat::Cream,
        )));
    }
    parts.extend(corners(
        [0.0, SILL - 0.08, 0.0],
        [x, z],
        tall + 0.08,
        0.18,
        Coat::Oak,
    ));
    parts.extend(hipped(
        [0.0, PLATE - 0.02, 0.0],
        [2.0 * x + 0.45, 2.0 * z + 0.45],
        1.95,
        1.7,
        Coat::Tile,
    ));
    parts
}

fn build_tree() -> Generator {
    let step = firm(worn(
        [6.4, FLOOR + 0.05, 2.8],
        0.05,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let mut parts = vec![footing(6.4, 2.8, [0.0, 0.0], 3.5)];
    for e in [-1.0_f32, 1.0] {
        parts.extend(carried(
            tower(),
            [e * APART, FLOOR - 0.04, 0.0],
            id_quat(),
            1.0,
        ));
        // The passage's stone jambs, which the towers grow out of.
        let wide = 0.62;
        parts.push(firm(slab(
            [wide, HEAD - FLOOR + 0.05, 2.0 * DEEP],
            [e * (HALF + wide / 2.0), (HEAD + FLOOR) / 2.0, 0.0],
            Coat::Ashlar,
        )));
        // Oak posts and knees before them, to each side of the gate.
        for f in [-1.0_f32, 1.0] {
            let z = f * (DEEP + 0.06);
            parts.push(slab(
                [0.20, HEAD - FLOOR, 0.16],
                [e * (HALF + 0.11), (HEAD + FLOOR) / 2.0, z],
                Coat::Oak,
            ));
            parts.push(knee(
                [e * (HALF + 0.03), HEAD + 0.02, z],
                [-e, -1.0],
                0.78,
                [0.17, 0.14],
                Coat::Oak,
            ));
        }
    }
    // The lintel, one great oak, and the grate drawn up into the floor.
    parts.push(firm(slab(
        [2.0 * HALF + 1.0, 0.34, 2.0 * DEEP + 0.24],
        [0.0, HEAD + 0.17, 0.0],
        Coat::Oak,
    )));
    for i in 0..5 {
        let x = -1.0 + 0.5 * i as f32;
        let z = -DEEP + 0.16;
        parts.push(slab([0.07, 0.50, 0.07], [x, HEAD - 0.21, z], Coat::Iron));
        parts.push(tooth(0.06, 0.18, 6, [x, HEAD - 0.53, z], Coat::Iron));
    }
    parts.push(slab(
        [2.0 * HALF - 0.1, 0.07, 0.06],
        [0.0, HEAD - 0.26, -DEEP + 0.16],
        Coat::Iron,
    ));
    parts.extend(chamber());

    // Arms and banners on the towers, to the front and the back.
    for turn in [0.0, PI] {
        for (e, charge) in [(-1.0_f32, Charge::Lily), (1.0, Charge::Lily)] {
            let banner = Gonfalon {
                wide: 0.62,
                tall: 1.75,
                field: Coat::BlueCloth,
                border: Coat::GoldCloth,
                charge,
                metal: Coat::Gold,
            };
            parts.extend(carried(
                banner.hung([e * (APART + 0.12), 5.05, -RADIUS - 0.10]),
                [0.0; 3],
                quat_y(turn),
                1.0,
            ));
        }
        parts.extend(carried(
            shield(
                [0.0, HEAD + 0.12, -DEEP - 0.36],
                0.66,
                Coat::Vermilion,
                (Charge::Lion, Coat::Gold),
            ),
            [0.0; 3],
            quat_y(turn),
            1.0,
        ));
    }
    // A lantern on its iron beside the way in, to each hand.
    for e in [-1.0, 1.0] {
        let arm = [e * (HALF + 0.30), 3.30, -DEEP - 0.02];
        let tip = plus(arm, [0.0, 0.0, -0.40]);
        parts.extend(bracket(arm, tip));
        parts.extend(lantern(plus(tip, [0.0, 0.0, 0.04]), 0.10, 2.6));
    }

    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([2.0 * HALF + 0.08, HEAD - FLOOR + 0.08, 1.00]),
        },
        [0.0, (HEAD + FLOOR) / 2.0, 0.0],
        id_quat(),
    ));
    nest(step, parts)
}
