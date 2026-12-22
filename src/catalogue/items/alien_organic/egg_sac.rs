//! Egg sac - an Alien-Organic prop. One ripe egg, light running in the veins
//! of its skin, that the six shell sepals round it have just let go of; four
//! lips still close over its crown, and three smaller ones bud beside it.
//! The eggs breathe, and the ripe one lights the ground rose at night.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{id_quat, nest};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    blade, breathing, creep, egg, firm, mound, petal, planted, root, shell, shining, turns, veined,
    vine,
};

/// The young beside the ripe egg: where each stands, its size, whether its
/// skin has thinned enough to show its veins, and where in a breath it is.
const YOUNG: [([f32; 2], f32, bool, f32); 3] = [
    ([-0.72, -0.38], 0.42, true, 216.0),
    ([0.70, -0.46], 0.34, false, 140.0),
    ([0.30, 0.78], 0.38, true, 60.0),
];

pub struct EggSac;

impl CatalogueEntry for EggSac {
    fn slug(&self) -> &'static str {
        "egg_sac"
    }
    fn name(&self) -> &'static str {
        "Egg Sac"
    }
    fn description(&self) -> &'static str {
        "Ripe egg with light in its veins, cupped by shell sepals, its young budding beside it."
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
            clearance: 0.8,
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
            let salt = i + 20;
            root(
                turn + 0.3,
                [0.45, 0.95],
                [0.07, 0.03, 0.05],
                salt,
                6,
                creep(),
            )
        })
        .collect();
    let ripe = planted(egg(0.50, 1.36, 26, veined()), [0.0, 0.16, 0.0], id_quat());
    let mut ripe = shining(
        breathing(ripe, 0.025, 4.5, 0.0),
        Lamp::Beacon { over: 1.1 },
        0.9,
    );
    ripe.audio = fx::bio_pulse();
    parts.push(ripe);
    for (i, turn) in turns(6) {
        let g = if i % 2 == 1 { 1.0 } else { 0.82 };
        let sepal = [
            [0.20, 0.06, 0.03],
            [0.50, 0.20 * g + 0.05, 0.050],
            [0.63, 0.55 * g, 0.046],
            [0.62, 0.86 * g, 0.030],
            [0.71, 1.08 * g, 0.0],
        ];
        parts.push(firm(blade(turn + 0.26, &sepal, 5.4, [12, 6], shell())));
        // Its lining, bare flesh.
        let lining = [
            [0.26, 0.10, 0.02],
            [0.50, 0.24 * g + 0.05, 0.034],
            [0.585, 0.55 * g, 0.030],
            [0.575, 0.84 * g, 0.018],
        ];
        parts.push(blade(turn + 0.26, &lining, 6.0, [10, 6], petal()));
    }
    let lip = [
        [0.30, 1.28, 0.014],
        [0.19, 1.45, 0.028],
        [0.07, 1.545, 0.022],
        [0.02, 1.60, 0.0],
    ];
    parts.extend(turns(4).map(|(_, turn)| blade(turn + 0.6, &lip, 3.6, [8, 6], petal())));
    for ([x, z], size, thin, phase) in YOUNG {
        let cord = [
            [x * 0.5, 0.05, z * 0.5, 0.05],
            [x * 0.85, 0.10, z * 0.85, 0.055],
            [x, 0.12, z, 0.07],
        ];
        parts.push(vine(&cord, [6, 3], creep()));
        let skin = if thin { veined() } else { petal() };
        let young = planted(
            egg(0.46 * size, 1.25 * size, 16, skin),
            [x, 0.10, z],
            id_quat(),
        );
        parts.push(breathing(young, 0.03, 3.6, phase));
        let sepal = [
            [0.05, 0.0, 0.014],
            [0.34 * size, 0.08, 0.022],
            [0.51 * size, 0.36 * size, 0.017],
            [0.561 * size, 0.62 * size, 0.0],
        ];
        for (_, turn) in turns(4) {
            let leaf = blade(turn + x, &sepal, 4.4, [8, 6], shell());
            parts.push(planted(leaf, [x, 0.06, z], id_quat()));
        }
    }
    nest(mound([0.70, 0.26], 0.55, 8, 5, 22, creep()), parts)
}
