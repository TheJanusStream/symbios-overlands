//! Water channel - a Solarpunk prop. A rill of broken tiles that winds like a
//! brook: water wells up in a stone lily at one end, runs under two stepping
//! stones between reeds and ferns, and stands in a round pool with water
//! lilies at the other.

use crate::catalogue::items::fx::water_trickle;
use crate::catalogue::items::util::{
    assemble, boss, carried, cushion, cut_round, drum, firm, hoop, id_quat, limb, quat_y, thrown,
    tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TURQUOISE};
use super::joinery::{flat, whorl};
use super::plants::{Garden, Plant, outward};

pub struct WaterChannel;

impl CatalogueEntry for WaterChannel {
    fn slug(&self) -> &'static str {
        "water_channel"
    }
    fn name(&self) -> &'static str {
        "Water Channel"
    }
    fn description(&self) -> &'static str {
        "Rill of broken tiles that winds from a stone lily to a pool of reeds and water lilies."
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
            clearance: 2.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pool to the front, the spring behind; the height of the water.
const POOL: [f32; 2] = [0.25, -1.05];
const SPRING: [f32; 2] = [-0.20, 1.45];
const WATER: f32 = 0.27;

/// The middle of the rill at `t` from the pool to the spring, and which way
/// lies across it.
fn course(t: f32) -> ([f32; 2], [f32; 2]) {
    let at = |t: f32| {
        let z = -0.62 + 1.75 * t;
        [0.30 * (t * 5.2 + 0.6).sin() + 0.02, z]
    };
    let ([x0, z0], [x1, z1]) = (at(t - 0.01), at(t + 0.01));
    let run = ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt();
    (at(t), [(z1 - z0) / run, -(x1 - x0) / run])
}

fn build_tree() -> Generator {
    let [px, pz] = POOL;
    let [sx, sz] = SPRING;
    // The pool.
    let kerb = [
        (0.0, 0.0),
        (0.76, 0.0),
        (0.78, 0.22),
        (0.74, 0.34),
        (0.65, 0.36),
        (0.62, 0.24),
        (0.0, 0.18),
    ];
    let mut parts = vec![firm(cut_round(
        &kerb,
        26,
        [px, 0.0, pz],
        Coat::Mosaic(TURQUOISE),
    ))];
    parts.push(drum(0.645, 0.06, 24, [px, WATER - 0.03, pz], Coat::Water));

    // The rill: two rounded kerbs, and the water between them.
    let mut banks = [Vec::new(), Vec::new()];
    for (side, bank) in [-1.0, 1.0].into_iter().zip(&mut banks) {
        for i in 0..=10 {
            let ([x, z], [ax, az]) = course(i as f32 / 10.0);
            bank.push([x + side * 0.27 * ax, 0.19, z + side * 0.27 * az, 0.125]);
        }
        parts.push(limb(bank, [8, 3], Coat::Mosaic(TURQUOISE)));
    }
    let mut outline = Vec::new();
    for i in 0..=14 {
        let ([x, z], [ax, az]) = course(-0.04 + 1.10 * i as f32 / 14.0);
        outline.push([x - 0.22 * ax, z - 0.22 * az]);
    }
    for i in (0..=14).rev() {
        let ([x, z], [ax, az]) = course(-0.04 + 1.10 * i as f32 / 14.0);
        outline.push([x + 0.22 * ax, z + 0.22 * az]);
    }
    parts.push(flat(&outline, WATER + 0.012, Coat::Water));

    // Two stepping stones over it.
    for (t, turn) in [(0.36, 0.3), (0.66, -0.2)] {
        let ([x, z], _) = course(t);
        let stone = cushion(
            [0.37, 0.055, 0.19],
            [0.5, 0.85],
            [6, 16],
            [x, 0.345, z],
            Coat::Lime,
        );
        parts.push(firm(tipped(stone, quat_y(turn))));
    }

    // The spring: a lily of plaster whose heart is a bowl that runs over.
    let foot = [
        (0.0, 0.0),
        (0.36, 0.0),
        (0.30, 0.16),
        (0.16, 0.34),
        (0.15, 0.52),
        (0.30, 0.68),
        (0.34, 0.74),
        (0.29, 0.74),
        (0.20, 0.66),
        (0.0, 0.62),
    ];
    parts.push(firm(thrown(&foot, 20, [sx, 0.0, sz], Coat::Lime)));
    parts.push(drum(0.292, 0.04, 20, [sx, 0.70, sz], Coat::Water));
    let petals = whorl(
        7,
        0.4,
        &[
            [0.16, 0.0, 0.020],
            [0.34, 0.12, 0.026],
            [0.46, 0.34, 0.020],
            [0.56, 0.44, 0.003],
        ],
        7.0,
        &[Coat::Coral, Coat::Lime],
    );
    parts.extend(carried(petals, [sx, 0.52, sz], id_quat(), 1.0));
    parts.push(hoop(
        [0.155, 0.035],
        [6, 18],
        [sx, 0.42, sz],
        Coat::Turquoise,
    ));
    parts.push(boss(
        [0.055, 0.075, 0.055],
        [6, 10],
        [sx, 0.75, sz],
        Coat::Copper,
    ));
    // It pours toward the rill.
    parts.push(limb(
        &[
            [sx + 0.06, 0.725, sz - 0.22, 0.045],
            [sx + 0.10, 0.70, sz - 0.36, 0.045],
            [sx + 0.12, 0.52, sz - 0.44, 0.040],
            [sx + 0.12, 0.25, sz - 0.46, 0.055],
        ],
        [6, 3],
        Coat::Water,
    ));

    let mut bed = Garden::new(21);
    for (i, a) in turns(7) {
        let a = a - 0.9;
        let at = [px + 0.87 * a.cos(), 0.0, pz + 0.87 * a.sin()];
        // The front of the pool is left open to look in.
        if a.sin() > -0.75 {
            bed = match i % 3 {
                0 => bed.with(Plant::Fern(0.62), at, outward(a)),
                1 => bed.with(Plant::Reed(1.15), at, outward(a)),
                _ => bed.with(Plant::Tuft(1.3), at, outward(a)),
            };
        }
    }
    bed = bed.all([
        (
            Plant::Lily(0.85),
            [px - 0.18, WATER + 0.012, pz - 0.10],
            0.0,
        ),
        (
            Plant::Lily(0.65),
            [px + 0.30, WATER + 0.018, pz + 0.18],
            140.0,
        ),
        (
            Plant::Reed(1.35),
            [px + 0.40, WATER - 0.05, pz + 0.42],
            30.0,
        ),
        (
            Plant::Reed(1.05),
            [px + 0.22, WATER - 0.05, pz + 0.50],
            80.0,
        ),
        (Plant::Fern(0.75), [0.70, 0.0, 0.35], 90.0),
        (Plant::Fern(0.60), [-0.58, 0.0, -0.05], -90.0),
        (Plant::Tuft(1.4), [-0.52, 0.0, 0.75], -60.0),
        (Plant::Tuft(1.2), [0.42, 0.0, 1.05], 60.0),
        (Plant::Reed(1.0), [-0.62, 0.0, 1.30], 0.0),
        (Plant::Fern(0.8), [0.28, 0.0, 1.62], 150.0),
        (Plant::Butterfly(1.0), [-0.22, 0.62, -0.62], -20.0),
    ]);
    parts.push(bed.grown());
    let mut root = assemble(parts);
    root.audio = water_trickle();
    root
}
