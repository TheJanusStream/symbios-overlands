//! Spore vent - an Alien-Organic prop. A barnacle of shell plates closed
//! round a throat of lit flesh, six feathers sifting the air over it, and
//! two smaller ones grown on its flank. The light in the throat breathes
//! with the spores it lets out.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{attach, id_quat, lathe, nest, prim};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use std::f32::consts::PI;

use super::fx;
use super::growth::{
    blade, breathing, creep, either_shell, faint_lamp, firm, lamp, lump, mound, petal, planted,
    root, round, seams, shining, step, turns, vine,
};

/// The two that grow on the big one's flank: where, and their size.
const YOUNG: [([f32; 2], f32); 2] = [([-0.92, -0.34], 0.36), ([0.78, -0.62], 0.28)];

pub struct SporeVent;

impl CatalogueEntry for SporeVent {
    fn slug(&self) -> &'static str {
        "spore_vent"
    }
    fn name(&self) -> &'static str {
        "Spore Vent"
    }
    fn description(&self) -> &'static str {
        "Barnacle of shell plates round a throat of lit flesh, breathing out glowing spores."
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

/// A ring of `n` plates leaning together at `at`, `size` tall, with lips of
/// bare flesh between them. The big one is `solid`.
fn barnacle(at: [f32; 3], size: f32, n: usize, twist: f32, solid: bool) -> Vec<Generator> {
    let s = size;
    let mut parts = Vec::new();
    for (i, turn) in turns(n) {
        let g = 1.0 + 0.13 * step(i, 5, 3, 1.0);
        let plate = [
            [0.80 * s, 0.0, 0.075 * s],
            [0.76 * s, 0.26 * s, 0.095 * s],
            [0.62 * s, 0.62 * s * g, 0.070 * s],
            [0.50 * s, 0.92 * s * g, 0.034 * s],
            [0.47 * s, 1.04 * s * g, 0.0],
        ];
        let wide = 4.3 * 7.0 / n as f32;
        let plate = blade(turn + twist, &plate, wide, [12, 6], either_shell(i));
        let plate = planted(plate, at, id_quat());
        parts.push(if solid { firm(plate) } else { plate });
        let lip = [
            [0.72 * s, 0.0, 0.03 * s],
            [0.68 * s, 0.30 * s, 0.045 * s],
            [0.54 * s, 0.66 * s, 0.036 * s],
            [0.44 * s, 0.86 * s, 0.0],
        ];
        let between = turn + twist + PI / n as f32;
        parts.push(planted(
            blade(between, &lip, 3.6, [8, 6], petal()),
            at,
            id_quat(),
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts: Vec<Generator> = turns(6)
        .map(|(i, turn)| {
            let salt = i + 60;
            root(
                turn + 0.7,
                [0.6, 1.05],
                [0.075, 0.03, 0.05],
                salt,
                6,
                creep(),
            )
        })
        .collect();
    parts.extend(barnacle([0.0, 0.05, 0.0], 1.0, 7, 0.2, true));
    // The throat: lit flesh, funnelled down inside the shell.
    let throat = [
        (0.70, 0.10),
        (0.62, 0.45),
        (0.44, 0.74),
        (0.38, 0.72),
        (0.30, 0.50),
        (0.0, 0.42),
    ];
    parts.push(prim(
        lathe(&throat, 24, true, seams()),
        [0.0, 0.05, 0.0],
        id_quat(),
    ));
    let glow = lump([0.0, 0.56, 0.0], [0.25, 0.13, 0.25], [8, 16], lamp());
    let glow = breathing(glow, 0.10, 3.0, 0.0);
    parts.push(shining(glow, Lamp::Beacon { over: 1.1 }, 0.6));
    for (i, turn) in turns(6) {
        let g = 1.0 + 0.15 * (i % 2) as f32;
        let feather = [
            (0.10, 0.60),
            (0.17, 0.95 * g),
            (0.27, 1.24 * g),
            (0.43, 1.40 * g),
            (0.56, 1.32 * g),
            (0.57, 1.19 * g),
        ];
        let mut stations = Vec::new();
        for (j, (out, up)) in feather.into_iter().enumerate() {
            let [x, y, z] = round(turn, out, up);
            stations.push([x, y, z, 0.028 * (1.0 - j as f32 / 6.2)]);
        }
        parts.push(vine(&stations, [6, 4], petal()));
    }
    for ([x, z], size) in YOUNG {
        parts.extend(barnacle([x, 0.02, z], size, 6, x, false));
        let half = [0.42 * size, 0.16 * size, 0.42 * size];
        parts.push(lump(
            [x, 0.02 + 0.62 * size, z],
            half,
            [6, 12],
            faint_lamp(),
        ));
    }
    let mut vent = nest(mound([0.86, 0.24], 0.55, 9, 13, 26, creep()), parts);
    let mut spores = fx::spore_drift([0.0, 1.1, 0.0], 0x0A11_5E12);
    spores.audio = fx::vent_exhale();
    attach(&mut vent, spores);
    vent
}
