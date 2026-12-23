//! Beehive - a Solarpunk prop. A sun hive: an egg of plaited straw slung in a
//! cradle of three bent ash legs, under a hat of coral petals like a
//! bluebell's, with lavender at its feet and its bees about it.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    assemble, blade, boss, carried, cut_round, disc, firm, hoop, id_quat, quat_mul, quat_x, round,
    thrown, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TURQUOISE};
use super::joinery::{rib, whorl};
use super::plants::{Garden, Plant, outward};

pub struct Beehive;

impl CatalogueEntry for Beehive {
    fn slug(&self) -> &'static str {
        "beehive"
    }
    fn name(&self) -> &'static str {
        "Beehive"
    }
    fn description(&self) -> &'static str {
        "Egg of plaited straw in an ash cradle, under a hat of petals, with lavender and bees."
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
            clearance: 0.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Coils of straw in the hive, and where they start and end.
const COILS: usize = 10;
const HIVE: [f32; 2] = [0.62, 1.46];

fn build_tree() -> Generator {
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (0.42, 0.0),
            (0.42, 0.10),
            (0.38, 0.13),
            (0.0, 0.13),
        ],
        18,
        [0.0; 3],
        Coat::Mosaic(TURQUOISE),
    ))];

    // The hive: every coil bulges, and the egg is widest under its middle.
    // In two halves, for a turned shape has sixteen stations at the most.
    for half in 0..2 {
        let mut outline = Vec::new();
        for i in half * COILS..=(half + 1) * COILS {
            let t = i as f32 / (2 * COILS) as f32;
            let egg = 0.29 * (1.0 - (1.86 * t - 0.80).powi(2)).max(0.0).sqrt();
            let coil = if i % 2 == 0 { -0.012 } else { 0.012 };
            let y = HIVE[0] + (HIVE[1] - HIVE[0]) * t;
            outline.push(((egg + coil).max(0.02), y));
        }
        let [foot, head] = [outline[0].1, outline[COILS].1];
        outline.insert(0, (0.0, foot - 0.01 * half as f32));
        outline.push((0.0, head));
        parts.push(firm(thrown(&outline, 20, [0.0; 3], Coat::Straw)));
    }

    // The cradle: three legs that run up past the hive and curl away.
    for (_, a) in turns(3) {
        let leg = |out: f32, y: f32| round(a + FRAC_PI_2, out, y);
        parts.push(rib(
            [
                leg(0.36, 0.06),
                leg(0.16, 0.45),
                leg(0.42, 0.75),
                leg(0.37, 1.22),
            ],
            [0.030, 0.016],
            Coat::Ash,
        ));
    }
    parts.push(hoop([0.29, 0.020], [6, 22], [0.0, 0.80, 0.0], Coat::Honey));
    parts.push(hoop(
        [0.315, 0.014],
        [6, 22],
        [0.0, 1.06, 0.0],
        Coat::Turquoise,
    ));

    // The door, and a leaf to land on.
    parts.push(disc(0.055, 0.05, 12, [0.0, 0.90, -0.285], Coat::Shade));
    let sill = blade(
        -FRAC_PI_2,
        &[[0.0, 0.0, 0.010], [0.10, 0.005, 0.014], [0.24, 0.03, 0.004]],
        7.0,
        [8, 3],
        Coat::Honey.into(),
    );
    parts.extend(carried(vec![sill], [0.0, 0.825, -0.26], id_quat(), 1.0));

    // The hat.
    let hat = whorl(
        7,
        0.2,
        &[
            [0.02, 0.16, 0.012],
            [0.16, 0.13, 0.016],
            [0.30, -0.02, 0.014],
            [0.39, -0.20, 0.003],
        ],
        10.0,
        &[Coat::Coral],
    );
    parts.extend(carried(hat, [0.0, 1.38, 0.0], id_quat(), 1.0));
    parts.push(cut_round(
        &[
            (0.0, 1.50),
            (0.07, 1.50),
            (0.045, 1.56),
            (0.015, 1.62),
            (0.0, 1.70),
        ],
        10,
        [0.0; 3],
        Coat::Turquoise,
    ));
    parts.push(boss([0.03; 3], [6, 10], [0.0, 1.71, 0.0], Coat::Saffron));

    // A smoker's little door plate: a sun, on the back.
    parts.push(tipped(
        disc(0.075, 0.03, 9, [0.0, 0.98, 0.302], Coat::Saffron),
        quat_mul(quat_x(-FRAC_PI_2), quat_x(0.06)),
    ));

    let mut bed = Garden::new(11);
    for (i, a) in turns(5) {
        let at = round(a + 0.5, 0.36, 0.11);
        let plant = if i % 2 == 0 {
            Plant::Lavender(0.85)
        } else {
            Plant::Tuft(0.8)
        };
        bed = bed.with(plant, at, outward(a));
    }
    // Coming home, going out, and two on the sill.
    let bees = [
        ([0.07, 0.845, -0.42], 170.0),
        ([-0.04, 0.850, -0.36], 40.0),
        ([-0.22, 1.02, -0.50], 220.0),
        ([0.30, 1.16, -0.42], 130.0),
        ([0.44, 0.82, -0.12], 60.0),
        ([-0.42, 1.30, 0.05], 300.0),
        ([0.10, 1.28, 0.42], 20.0),
    ];
    bed = bed.all(bees.map(|(at, turn)| (Plant::Bee(1.15), at, turn)));
    parts.push(bed.grown());
    assemble(parts)
}
