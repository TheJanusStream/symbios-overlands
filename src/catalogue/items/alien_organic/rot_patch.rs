//! Rot patch - an Alien-Organic *poor* prop: what a creep patch comes to.
//! Dry gristle round a pool of tar where bile blisters rise, the paper cups
//! empty, and the ribs of something the colony did not finish.

use crate::catalogue::items::util::{lathe, nest, prim, quat_mul, quat_x, quat_z};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{bone, finish, gristle, husk, lump, mound, root, turns, vine};

/// What has pooled in the middle, and what rises in it.
const TAR: [f32; 3] = [0.028, 0.030, 0.018];
const BILE: [f32; 3] = [0.16, 0.17, 0.05];

/// The blisters: where each rises, and its size.
const BLISTERS: [([f32; 2], f32); 4] = [
    ([-0.18, -0.22], 1.1),
    ([0.24, -0.06], 0.8),
    ([0.12, -0.34], 0.55),
    ([-0.10, 0.14], 0.65),
];

/// The empty cups: where each stands, its size and how far it leans.
const CUPS: [([f32; 2], f32, f32); 4] = [
    ([0.62, -0.30], 1.1, 0.25),
    ([-0.62, 0.02], 1.25, -0.2),
    ([0.38, 0.52], 0.9, 0.3),
    ([-0.36, -0.62], 0.8, 0.2),
];

pub struct RotPatch;

impl CatalogueEntry for RotPatch {
    fn slug(&self) -> &'static str {
        "rot_patch"
    }
    fn name(&self) -> &'static str {
        "Rot Patch"
    }
    fn description(&self) -> &'static str {
        "Dead creep round a pool of tar, bile blisters rising in it, dry cups and old ribs."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, turn) in turns(10) {
        let far = 1.14 + 0.12 * (i % 2) as f32;
        let skin = if i % 3 == 0 { husk() } else { gristle() };
        let shape = [0.075, 0.03, 0.10];
        parts.push(root(turn + 0.1, [0.6, far], shape, i + 100, 6, skin));
    }
    parts.push(lump(
        [0.05, 0.185, -0.10],
        [0.52, 0.06, 0.44],
        [6, 28],
        finish(TAR, 0.08, 0.0),
    ));
    for ([x, z], size) in BLISTERS {
        let half = [0.135 * size, 0.12 * size, 0.135 * size];
        parts.push(lump([x, 0.215, z], half, [8, 14], finish(BILE, 0.12, 0.0)));
    }
    for ([x, z], size, lean) in CUPS {
        let outline = [
            (0.05, -0.05),
            (0.13, 0.0),
            (0.19, 0.10),
            (0.165, 0.19),
            (0.115, 0.235),
            (0.10, 0.225),
            (0.145, 0.17),
            (0.15, 0.08),
            (0.0, 0.03),
        ]
        .map(|(r, h)| (r * size, h * size));
        parts.push(prim(
            lathe(&outline, 14, true, husk()),
            [x, 0.10, z],
            quat_mul(quat_x(lean), quat_z(lean * 0.7)),
        ));
    }
    // Five ribs springing from what is left of a spine.
    for i in 0..5 {
        let x = -0.34 + 0.15 * i as f32;
        let g = 1.0 - 0.10 * (i as f32 - 1.5).abs();
        let rib = [
            [x, 0.10, 0.30, 0.026],
            [x - 0.02, 0.42 * g, 0.40, 0.024],
            [x - 0.03, 0.60 * g, 0.24, 0.019],
            [x - 0.02, 0.60 * g, 0.04, 0.0],
        ];
        parts.push(vine(&rib, [6, 5], bone()));
    }
    let back = [
        [-0.46, 0.16, 0.30, 0.035],
        [-0.1, 0.20, 0.33, 0.045],
        [0.36, 0.14, 0.29, 0.03],
    ];
    parts.push(vine(&back, [7, 5], bone()));
    nest(mound([0.98, 0.24], 0.62, 11, 23, 34, gristle()), parts)
}
