//! Solar panel - a Solarpunk prop. A sun flower in earnest: eight petals of
//! coloured solar glass on a stalk of larch, open to the light, that turns
//! its head a little through the day over a round bed of lavender.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    assemble, blade, boss, carried, cut_round, drum, firm, id_quat, jitter, limb, quat_x, round,
    thrown, turning, turns, wobbling,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, Glass, TURQUOISE};
use super::joinery::{rib, whorl};
use super::plants::{Garden, Plant, outward};

pub struct SolarPanel;

impl CatalogueEntry for SolarPanel {
    fn slug(&self) -> &'static str {
        "solar_panel"
    }
    fn name(&self) -> &'static str {
        "Solar Panel"
    }
    fn description(&self) -> &'static str {
        "Flower of coloured solar glass that turns its head to the sun over a bed of lavender."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Solarpunk]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SOLAR_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the head turns on its stalk.
const NECK: [f32; 3] = [0.0, 2.05, 0.05];

fn build_tree() -> Generator {
    // The kerb of the bed, and its soil.
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (0.88, 0.0),
            (0.92, 0.20),
            (0.86, 0.34),
            (0.76, 0.34),
            (0.72, 0.22),
            (0.0, 0.22),
        ],
        28,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    ))];
    parts.push(drum(0.755, 0.10, 24, [0.0, 0.205, 0.0], Coat::Soil));

    parts.push(firm(limb(
        &[
            [0.0, 0.1, 0.0, 0.10],
            [0.03, 0.7, 0.10, 0.075],
            [-0.02, 1.4, 0.14, 0.060],
            [NECK[0], NECK[1] + 0.02, NECK[2], 0.055],
        ],
        [8, 4],
        Coat::Honey,
    )));
    // A tendril round the stalk, and two leaves of the same glass.
    let wound: Vec<[f32; 4]> = (0..15)
        .map(|i| {
            let t = i as f32 / 14.0;
            let a = 0.6 + t * 3.1 * TAU;
            let [x, y, z] = round(a, 0.115 - 0.04 * t, 0.24 + 1.5 * t);
            [x, y, z + 0.13 * (t * 1.5).min(1.0), 0.014]
        })
        .collect();
    parts.push(limb(&wound, [5, 3], Coat::Turquoise));
    let leaf = [
        [0.05, 0.0, 0.016],
        [0.34, 0.24, 0.028],
        [0.70, 0.30, 0.024],
        [1.02, 0.12, 0.003],
    ];
    for (turn, y, size) in [(0.25, 0.75, 0.92), (PI + 0.3, 1.05, 0.8)] {
        let leaf = blade(turn, &leaf, 9.0, [8, 4], Coat::Cells(Glass::Leaf).into());
        parts.extend(carried(vec![leaf], [0.0, y, 0.11], id_quat(), size));
    }

    // The head, drawn flat and tipped to the front.
    let mut head = whorl(
        8,
        FRAC_PI_2,
        &[
            [0.10, 0.05, 0.016],
            [0.42, 0.08, 0.030],
            [0.80, 0.17, 0.030],
            [1.12, 0.34, 0.003],
        ],
        11.0,
        &[
            Coat::Cells(Glass::Amber),
            Coat::Cells(Glass::Sky),
            Coat::Cells(Glass::Amber),
            Coat::Cells(Glass::Leaf),
        ],
    );
    head.extend(whorl(
        8,
        FRAC_PI_2 + PI / 8.0,
        &[
            [0.06, 0.11, 0.010],
            [0.26, 0.17, 0.016],
            [0.46, 0.30, 0.003],
        ],
        8.0,
        &[Coat::Coral],
    ));
    head.push(thrown(
        &[
            (0.0, 0.05),
            (0.19, 0.06),
            (0.17, 0.17),
            (0.09, 0.23),
            (0.0, 0.24),
        ],
        14,
        [0.0; 3],
        Coat::Saffron,
    ));
    for (i, a) in turns(8) {
        let out = 0.115 + 0.01 * jitter(i, 3);
        head.push(boss([0.022; 3], [4, 8], round(a, out, 0.215), Coat::Bog));
    }
    // The calyx behind it.
    head.push(thrown(
        &[
            (0.0, -0.12),
            (0.07, -0.11),
            (0.20, 0.0),
            (0.22, 0.07),
            (0.0, 0.07),
        ],
        12,
        [0.0; 3],
        Coat::Turquoise,
    ));
    for (_, a) in turns(8) {
        let a = a + FRAC_PI_2;
        head.push(rib(
            [
                round(a, 0.10, -0.03),
                round(a, 0.40, 0.02),
                round(a, 0.66, 0.08),
                round(a, 0.94, 0.20),
            ],
            [0.024, 0.010],
            Coat::Ash,
        ));
    }
    let head = carried(head, [0.0, 2.19, -0.07], quat_x(-0.86), 1.0);
    let hub = boss([0.085; 3], [8, 12], NECK, Coat::Copper);
    parts.push(turning(hub, [0.0, 1.0, 0.0], wobbling(9.0, 26.0), head));

    // The bed: lavender, and nasturtiums over the kerb.
    let mut bed = Garden::new(5);
    for (i, a) in turns(9) {
        let turn = outward(a);
        let out = 0.50 + 0.08 * jitter(i, 1);
        bed = match i % 3 {
            0 => bed.with(Plant::Nasturtium(5.0), round(a, 0.70, 0.27), turn),
            1 => bed.with(Plant::Lavender(1.15), round(a, out, 0.24), turn),
            _ => bed.with(Plant::Lavender(0.95), round(a, out, 0.24), turn),
        };
    }
    bed = bed
        .with(Plant::Tuft(1.0), [0.25, 0.24, 0.1], 0.0)
        .with(Plant::Tuft(1.1), [-0.22, 0.24, -0.14], 80.0)
        .with(Plant::Butterfly(1.0), [0.42, 0.80, -0.46], 40.0);
    parts.push(bed.grown());
    assemble(parts)
}
