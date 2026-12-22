//! Tendril - an Alien-Organic prop. A thick limb rolled in like a
//! fiddlehead fern, suckers of living light along the inside of its curl and
//! a crest of ivory thorns down its back, with three smaller ones unrolling
//! round its foot.

use crate::catalogue::items::util::{cone, cylinder_tapered, nest, prim};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{Coil, creep, firm, flesh, ivory, lamp, mound, root, turns, up_along, vine};

/// The great one. It rolls toward `+X`.
const LIMB: Coil = Coil {
    foot: [-0.36, 0.02, 0.0],
    height: 1.55,
    radius: 0.52,
    rolls: 1.62,
    tight: 0.84,
    thick: [0.215, 0.030],
    turn: 0.0,
    lean: -0.10,
};

/// The feelers: where each stands, its height, its roll's radius, which way
/// it rolls and how thick its foot is.
const FEELERS: [([f32; 2], f32, f32, f32, f32); 3] = [
    ([0.42, -0.26], 0.62, 0.17, 0.3, 0.075),
    ([-0.30, 0.46], 0.46, 0.13, 2.2, 0.06),
    ([0.20, 0.44], 0.30, 0.10, 0.9, 0.045),
];

pub struct Tendril;

impl CatalogueEntry for Tendril {
    fn slug(&self) -> &'static str {
        "tendril"
    }
    fn name(&self) -> &'static str {
        "Tendril"
    }
    fn description(&self) -> &'static str {
        "Thick limb rolled in like a fern, suckers of light in its curl and ivory thorns down its back."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut parts: Vec<Generator> = turns(7)
        .map(|(i, turn)| {
            let salt = i + 80;
            root(
                turn + 0.2,
                [0.35, 0.86],
                [0.075, 0.03, 0.05],
                salt,
                6,
                creep(),
            )
        })
        .collect();
    let path = LIMB.path();
    parts.push(firm(vine(&path, [12, 6], flesh())));
    // Which way the middle of the roll lies from a station: suckers face it,
    // thorns turn their backs on it.
    let middle = [
        LIMB.foot[0] + LIMB.lean + LIMB.radius,
        LIMB.foot[1] + LIMB.height,
    ];
    let inward = |[x, y, _, _]: [f32; 4]| {
        let (dx, dy) = (middle[0] - x, middle[1] - y);
        let d = dx.hypot(dy);
        [dx / d, dy / d]
    };
    for &station in &path[3..path.len() - 3] {
        let ([x, y, z, r], [ux, uy]) = (station, inward(station));
        parts.push(prim(
            cylinder_tapered(r * 0.46, 0.03, 10, 0.0, lamp()),
            [x + ux * r * 0.93, y + uy * r * 0.93, z],
            up_along([ux, uy, 0.0]),
        ));
    }
    for &station in &path[1..path.len() - 6] {
        let ([x, y, z, r], [ux, uy]) = (station, inward(station));
        parts.push(prim(
            cone(r * 0.24, r * 1.05, 6, ivory()),
            [x - ux * r * 1.32, y - uy * r * 1.32, z],
            // Combed upward a little.
            up_along([-ux, 0.25 - uy, 0.0]),
        ));
    }
    for ([x, z], height, radius, turn, thick) in FEELERS {
        let feeler = Coil {
            foot: [x, 0.02, z],
            height,
            radius,
            rolls: 1.5,
            tight: 0.80,
            thick: [thick, 0.0105],
            turn,
            lean: 0.04,
        };
        let skin = if thick < 0.05 { creep() } else { flesh() };
        parts.push(vine(&feeler.path(), [8, 4], skin));
    }
    nest(mound([0.55, 0.26], 0.55, 7, 17, 20, creep()), parts)
}
