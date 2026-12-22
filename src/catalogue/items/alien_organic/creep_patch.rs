//! Creep patch - an Alien-Organic prop. The colony's living ground come up
//! in a low mound: roots crawl off it on every side, little cups of light
//! open on its back between scattered beads, and three young coils unroll at
//! its edge.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{id_quat, lathe, nest, prim};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{
    Coil, bead, brood, creep, faint_lamp, flesh, lamp, lump, mound, petal, root, round, shining,
    turns, vine,
};

/// The cups: where each opens, and its size.
const CUPS: [([f32; 2], f32); 8] = [
    ([0.10, -0.08], 1.25),
    ([-0.42, -0.34], 0.85),
    ([0.52, -0.36], 0.95),
    ([-0.50, 0.38], 1.0),
    ([0.34, 0.50], 0.8),
    ([-0.05, -0.62], 0.65),
    ([0.74, 0.12], 0.6),
    ([-0.12, 0.40], 0.55),
];
/// The cup whose light lies on the mound at night: the largest that glows
/// teal.
const LIT_CUP: usize = 2;

/// The coils: where each stands, its height, which way it rolls and how wide.
const COILS: [([f32; 2], f32, f32, f32); 3] = [
    ([-0.72, -0.05], 0.34, 2.6, 0.085),
    ([0.22, -0.42], 0.40, -0.6, 0.10),
    ([0.62, 0.42], 0.30, 0.9, 0.075),
];

/// Every third thing on the patch is brood; the rest is living light.
fn glow_of(i: usize, every: usize) -> SovereignMaterialSettings {
    if i.is_multiple_of(every) {
        brood()
    } else {
        faint_lamp()
    }
}

pub struct CreepPatch;

impl CatalogueEntry for CreepPatch {
    fn slug(&self) -> &'static str {
        "creep_patch"
    }
    fn name(&self) -> &'static str {
        "Creep Patch"
    }
    fn description(&self) -> &'static str {
        "Low mound of living creep, roots crawling off it, cups of light opening on its back."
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
            clearance: 1.2,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A little standing cup with light in it.
fn cup([x, z]: [f32; 2], size: f32, glow: SovereignMaterialSettings) -> Generator {
    let (r, h, y) = (0.135 * size, 0.30 * size, 0.14);
    let outline = [
        (0.45, -0.1),
        (0.55, 0.25),
        (0.95, 0.75),
        (1.1, 1.0),
        (0.92, 0.99),
        (0.72, 0.72),
        (0.0, 0.62),
    ]
    .map(|(out, up)| (r * out, h * up));
    nest(
        prim(lathe(&outline, 14, true, petal()), [x, y, z], id_quat()),
        vec![lump(
            [x, y + h * 0.80, z],
            [r * 0.72, h * 0.20, r * 0.72],
            [6, 12],
            glow,
        )],
    )
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    for (i, turn) in turns(12) {
        let far = 1.12 + 0.08 * ((i * 5) % 3) as f32;
        let skin = if i % 3 == 0 { flesh() } else { creep() };
        let shape = [0.085, 0.03, 0.10];
        parts.push(root(turn + 0.1, [0.62, far], shape, i + 40, 6, skin));
    }
    for (i, (at, size)) in CUPS.into_iter().enumerate() {
        // The one that lights the patch is a lamp, not a faint one.
        let glow = if i == LIT_CUP { lamp() } else { glow_of(i, 3) };
        let mut open = cup(at, size, glow);
        if i == LIT_CUP {
            let heart = open.children.remove(0);
            open.children
                .push(shining(heart, Lamp::Beacon { over: 0.6 }, 0.3));
        }
        parts.push(open);
    }
    // Beads, scattered in a sunflower's spiral over the mound.
    for i in 0..15 {
        let (turn, out) = (i as f32 * 2.4, 0.25 + 0.040 * i as f32);
        let up = 0.205 - 0.10 * (out / 0.95).powi(2);
        let size = 0.024 + 0.012 * (i % 3) as f32;
        parts.push(bead(round(turn, out, up), size, glow_of(i, 4)));
    }
    for ([x, z], height, turn, radius) in COILS {
        let coil = Coil {
            foot: [x, 0.10, z],
            height,
            radius,
            rolls: 1.4,
            tight: 0.80,
            thick: [0.032, 0.0102],
            turn,
            lean: 0.05,
        };
        parts.push(vine(&coil.path(), [6, 4], flesh()));
    }
    nest(mound([0.98, 0.25], 0.68, 12, 9, 34, creep()), parts)
}
