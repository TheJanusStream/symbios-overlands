//! Solar wreck - a poor Space-Outpost structure. A satellite came down and
//! stuck in the soil with its foil torn. One wing still stands out from it:
//! two poles hold it up, and it is the roof over a table made of a hatch.
//! The other broke off; a line runs to it, with washing in the sun, and its
//! dish lies upturned and holds water for the birds.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, block, boss, cushion, cut_round, drum, firm, footing_disc, hoop, limb, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, slab, tipped, turned, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{panel, rod, strap};

/// Where the satellite's foot is, and how it leans.
const FOOT: [f32; 3] = [-0.45, 0.02, 0.55];
/// The mast that carries the line.
const MAST: [f32; 3] = [-0.62, 3.05, 0.42];

pub struct SolarWreck;

impl CatalogueEntry for SolarWreck {
    fn slug(&self) -> &'static str {
        "solar_wreck"
    }
    fn name(&self) -> &'static str {
        "Solar Wreck"
    }
    fn description(&self) -> &'static str {
        "A golden satellite that fell to the ground: its bent wing is a roof for a table now, washing dries on the other."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::OUTPOST_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The way the satellite leans.
fn lean() -> Fp4 {
    quat_mul(quat_z(0.20), quat_x(-0.10))
}

/// The satellite: foil, a white crown, a dark den with a curtain.
fn body() -> Vec<Generator> {
    let way = lean();
    let on = |v: [f32; 3]| plus(FOOT, turned(way, v));
    let put = |part: Generator| tipped(part, way);
    let mut parts = vec![
        firm(put(cut_round(
            &[
                (0.0, 0.0),
                (0.95, 0.0),
                (0.95, 1.55),
                (0.80, 1.70),
                (0.0, 1.70),
            ],
            8,
            FOOT,
            Coat::Foil,
        ))),
        put(cut_round(
            &[
                (0.0, 1.66),
                (0.86, 1.66),
                (0.86, 1.78),
                (0.60, 2.08),
                (0.20, 2.20),
                (0.0, 2.20),
            ],
            20,
            FOOT,
            Coat::Scorched,
        )),
        put(drum(0.875, 0.09, 24, on([0.0, 1.74, 0.0]), Coat::Orange)),
        put(drum(0.975, 0.10, 8, on([0.0, 0.62, 0.0]), Coat::Faded)),
        // The hatch it was entered by.
        tipped_front(
            drum(0.44, 0.06, 24, on([0.0, 0.98, -0.885]), Coat::Navy),
            way,
        ),
        tipped_ring(
            hoop([0.46, 0.05], [8, 28], on([0.0, 0.98, -0.92]), Coat::White),
            way,
        ),
        put(slab(
            [0.20, 0.72, 0.035],
            on([-0.22, 0.93, -0.955]),
            Coat::Red,
        )),
        put(slab(
            [0.12, 0.70, 0.030],
            on([-0.08, 0.94, -0.950]),
            Coat::Faded,
        )),
        rod(
            on([-0.46, 1.34, -0.95]),
            on([0.40, 1.34, -0.95]),
            0.016,
            Coat::Silver,
        ),
        rod(on([0.0, 2.15, 0.0]), MAST, 0.030, Coat::Silver),
        boss([0.06; 3], [6, 10], MAST, Coat::Amber),
    ];
    // Patches where the foil tore.
    for (at, turn, coat) in [
        ([-0.63, 1.12, -0.63], PI / 4.0, Coat::Faded),
        ([0.64, 0.92, -0.64], -PI / 4.0, Coat::Sky),
    ] {
        parts.push(tipped(
            slab([0.42, 0.34, 0.06], on(at), coat),
            quat_mul(way, quat_mul(quat_y(turn), quat_z(0.12))),
        ));
    }
    parts
}

/// `part` with its turn made to look to the front within `way`.
fn tipped_front(part: Generator, way: Fp4) -> Generator {
    tipped(part, quat_mul(way, quat_x(-std::f32::consts::FRAC_PI_2)))
}

fn tipped_ring(part: Generator, way: Fp4) -> Generator {
    tipped(part, quat_mul(way, upright()))
}

/// The wing that is a roof, its poles, and the table under it.
fn terrace() -> Vec<Generator> {
    let way = quat_mul(quat_z(-0.06), quat_x(-0.22));
    let middle = [2.18, 2.05, -0.10];
    let on = |v: [f32; 3]| plus(middle, turned(way, v));
    let mut parts = vec![
        rod(
            [0.10, 2.05, 0.40],
            on([-1.35, -0.09, 0.0]),
            0.055,
            Coat::Silver,
        ),
        rod(
            on([-1.36, -0.09, 0.0]),
            on([1.62, -0.09, 0.0]),
            0.055,
            Coat::Silver,
        ),
    ];
    for (i, cells) in [true, false, true].into_iter().enumerate() {
        parts.extend(panel(
            on([-1.04 + 1.04 * i as f32, 0.0, 0.0]),
            way,
            [0.98, 2.15],
            cells,
        ));
    }
    // A cloth where the middle panel is gone.
    parts.push(tipped(
        slab([0.90, 0.02, 1.30], on([0.0, 0.052, 0.36]), Coat::Orange),
        way,
    ));
    parts.push(tipped(
        slab([0.22, 0.02, 1.26], on([0.12, 0.066, 0.37]), Coat::White),
        way,
    ));
    for (x, z) in [(1.46, -1.02), (-0.55, -1.02), (1.46, 1.00)] {
        let [px, py, pz] = on([x, -0.06, z]);
        let foot = [px + 0.05, -0.10, pz - 0.04 * z];
        parts.push(rod(foot, [px, py, pz], 0.042, Coat::Bark));
        parts.push(firm(block(
            [0.30, 0.26, 0.30],
            [foot[0], 0.06, foot[2]],
            Coat::Clay,
        )));
    }
    // The table and its two seats.
    let table = [2.05, 0.0, -0.20];
    parts.push(firm(drum(
        0.20,
        0.66,
        16,
        plus(table, [0.0, 0.32, 0.0]),
        Coat::Faded,
    )));
    parts.push(firm(drum(
        0.56,
        0.07,
        28,
        plus(table, [0.0, 0.68, 0.0]),
        Coat::White,
    )));
    parts.push(hoop(
        [0.555, 0.038],
        [6, 32],
        plus(table, [0.0, 0.68, 0.0]),
        Coat::Orange,
    ));
    for (x, z, coat) in [
        (-0.82, -0.28, Coat::Scorched),
        (0.70, -0.52, Coat::Scorched),
    ] {
        parts.push(firm(drum(0.21, 0.40, 18, plus(table, [x, 0.20, z]), coat)));
        parts.push(cushion(
            [0.22, 0.06, 0.22],
            [0.6, 1.0],
            [6, 16],
            plus(table, [x, 0.42, z]),
            Coat::Red,
        ));
    }
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.07, 0.0),
            (0.11, 0.10),
            (0.05, 0.20),
            (0.06, 0.23),
            (0.0, 0.23),
        ],
        12,
        plus(table, [0.12, 0.71, 0.10]),
        Coat::Sky,
    ));
    let mut green = Garden::new(91);
    green.flower(plus(table, [0.12, 0.92, 0.10]), 0.26, Coat::Orange);
    green.fruit(plus(table, [-0.18, 0.755, -0.10]), 0.045, Coat::Fruit);
    green.fruit(plus(table, [-0.08, 0.755, -0.19]), 0.045, Coat::Fruit);
    parts.extend(green.grown());
    parts
}

/// The broken wing, the line to it, and the washing.
fn washing() -> Vec<Generator> {
    // One panel sticks upright in the soil, the last lies beside it.
    let stuck = quat_mul(quat_y(-1.05), quat_x(-1.28));
    let mut parts = panel([-3.05, 1.02, -0.75], stuck, [1.0, 2.1], true);
    parts.extend(panel(
        [-2.05, 0.16, 1.55],
        quat_mul(quat_y(0.42), quat_mul(quat_z(0.13), quat_x(-0.04))),
        [1.0, 2.0],
        true,
    ));
    let far = [-3.03, 2.02, -0.86];
    let at = |t: f32| {
        let mut p = [0, 1, 2].map(|k| MAST[k] + (far[k] - MAST[k]) * t);
        p[1] -= 0.34 * (1.0 - (2.0 * t - 1.0).powi(2));
        p
    };
    let line: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let [x, y, z] = at(i as f32 / 6.0);
            [x, y, z, 0.011]
        })
        .collect();
    parts.push(limb(&line, [5, 2], Coat::White));
    let across = [far[2] - MAST[2], 0.0, -(far[0] - MAST[0])];
    for (i, (t, wide, long, coat)) in [
        (0.30, 0.34, 0.62, Coat::Orange),
        (0.45, 0.28, 0.46, Coat::White),
        (0.59, 0.36, 0.70, Coat::Sky),
        (0.75, 0.30, 0.50, Coat::White),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, y, z] = at(t);
        let hang = 0.05 * (i as f32 - 1.5);
        parts.push(strap(
            [x, y - long, z + hang],
            [x, y + 0.02, z],
            across,
            [wide, 0.022],
            coat,
        ));
        if coat == Coat::Orange || coat == Coat::Sky {
            parts.push(strap(
                [x, y - long + 0.10, z + 0.82 * hang],
                [x, y - long + 0.18, z + 0.70 * hang],
                across,
                [wide + 0.012, 0.034],
                Coat::White,
            ));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let heap = firm(cushion(
        [1.95, 0.42, 1.55],
        [0.9, 1.0],
        [10, 28],
        [-0.50, 0.0, 0.40],
        Coat::Earth,
    ));
    let mut under = footing_disc(1.3, 4.0);
    under.transform.translation.0[0] = -0.5;
    under.transform.translation.0[2] = 0.4;
    let mut parts = vec![under];
    parts.extend(body());
    parts.extend(terrace());
    parts.extend(washing());
    // The dish, upturned for the birds.
    let bath = [-1.45, 0.0, -1.62];
    parts.push(firm(block(
        [0.40, 0.46, 0.36],
        plus(bath, [0.0, 0.12, 0.0]),
        Coat::Clay,
    )));
    parts.push(cut_round(
        &[
            (0.0, 0.32),
            (0.24, 0.35),
            (0.50, 0.50),
            (0.49, 0.52),
            (0.23, 0.39),
            (0.0, 0.36),
        ],
        20,
        bath,
        Coat::Gold,
    ));
    parts.push(drum(
        0.39,
        0.02,
        24,
        plus(bath, [0.0, 0.452, 0.0]),
        Coat::Sky,
    ));
    parts.extend(Picture::Sun.plate(
        [-0.50, 1.93, -0.33],
        quat_mul(lean(), quat_x(0.72)),
        0.44,
        Coat::Navy,
    ));
    let mut weeds = Garden::new(95);
    weeds.grass([-2.75, 0.02, -0.40], 0.42);
    weeds.grass([-2.45, 0.02, 0.62], 0.36);
    weeds.grass([-1.30, 0.25, 0.95], 0.34);
    weeds.flower([-1.62, 0.18, -0.25], 0.40, Coat::Amber);
    weeds.flower([-1.40, 0.22, -0.42], 0.32, Coat::Blossom);
    weeds.bush([0.72, 0.12, 1.32], 0.42);
    parts.extend(weeds.grown());
    nest(heap, bind(parts))
}
