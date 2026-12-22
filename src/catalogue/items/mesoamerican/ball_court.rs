//! Ball court - a Mesoamerican secondary. An alley between two banks: a
//! sloping bench, a plastered wall with a frieze of carved panels, and in
//! the middle of each wall the stone ring, a feathered serpent wound round
//! it. A stair up the back of either bank leads to the lords' box over the
//! ring.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    attach, finish, firm, footing, nest, prim, quat_y, quat_z, sphere, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, render};
use super::figures::{SerpentHead, standard};
use super::masonry::{
    Stair, battered, blaze, boss, brazier, carried, cut_round, drum, hoop, limb, palm_roof, slab,
    tipped, worn,
};

/// The alley's floor, and the top of a bank.
const FLOOR: f32 = 0.30;
const BANK_TOP: f32 = 3.98;
/// The middle of a bank on X, and of the ring on its wall.
const BANK_X: f32 = 5.22;
const RING: [f32; 2] = [3.92, 2.78];

pub struct BallCourt;

impl CatalogueEntry for BallCourt {
    fn slug(&self) -> &'static str {
        "ball_court"
    }
    fn name(&self) -> &'static str {
        "Ball Court"
    }
    fn description(&self) -> &'static str {
        "Ball court alley between sloping benches and painted walls, a serpent wound round each stone ring."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The paved alley, its red lines and its three round markers, and the
/// ball, left where the last game ended.
fn alley() -> Vec<Generator> {
    let mut parts = vec![slab([4.5, 0.06, 0.22], [0.0, 0.31, 0.0], Coat::RedPaint)];
    for x in [-2.36, 2.36] {
        parts.push(slab([0.22, 0.06, 16.0], [x, 0.31, 0.0], Coat::RedPaint));
    }
    for (z, r) in [(-4.6, 0.5), (0.0, 0.72), (4.6, 0.5)] {
        let rim = [(0.0, 0.0), (r, 0.0), (r * 0.96, 0.07), (0.0, 0.07)];
        parts.push(cut_round(&rim, 28, [0.0, FLOOR, z], Coat::LimePaint));
        let field = [(0.0, 0.0), (r * 0.80, 0.0), (r * 0.80, 0.035), (0.0, 0.035)];
        parts.push(cut_round(&field, 24, [0.0, 0.35, z], Coat::BluePaint));
        parts.push(boss(
            [r * 0.42, 0.05, r * 0.42],
            [6, 16],
            [0.0, 0.38, z],
            Coat::OchrePaint,
        ));
    }
    let rubber = finish([0.045, 0.030, 0.022], 0.75, 0.0);
    let ball = prim(sphere(0.24, 3, rubber), [1.05, 0.54, -2.1], quat_y(0.0));
    parts.push(firm(ball));
    parts
}

/// The bench and the wall of the bank on the side `e`, and what is painted
/// and carved on them, front and back.
fn bank(e: f32) -> Vec<Generator> {
    let bench = wedge([16.0, 1.35, 1.95], Coat::Stone.into());
    let mut parts = vec![
        firm(prim(
            bench,
            [e * 3.475, FLOOR + 0.675, 0.0],
            quat_y(-e * FRAC_PI_2),
        )),
        worn([0.34, 0.26, 16.0], 0.04, [e * 4.36, 1.77, 0.0], Coat::Lime),
        firm(battered(
            [1.65, 3.7, 16.0],
            [e * BANK_X, 0.10, 0.0],
            [0.05, 0.012],
            0.06,
            Coat::Lime,
        )),
        slab([0.10, 1.05, 15.4], [e * 4.42, 2.62, 0.0], Coat::CarvedRed),
        worn([0.20, 0.18, 15.7], 0.03, [e * 4.40, 2.02, 0.0], Coat::Lime),
        worn(
            [0.20, 0.18, 15.7],
            0.03,
            [e * 4.40, 3.22, 0.0],
            Coat::RedPaint,
        ),
        firm(worn(
            [1.95, 0.28, 16.2],
            0.05,
            [e * BANK_X, BANK_TOP - 0.12, 0.0],
            Coat::Lime,
        )),
        slab([1.98, 0.14, 16.1], [e * BANK_X, 3.70, 0.0], Coat::RedPaint),
        slab([0.10, 0.62, 16.04], [e * 6.07, 0.36, 0.0], Coat::RedPaint),
    ];
    for i in 0..8 {
        let z = -6.9 + i as f32 * 1.97;
        // None where the ring is.
        if z.abs() > 1.2 {
            parts.push(boss(
                [0.07, 0.30, 0.30],
                [6, 14],
                [e * 4.36, 2.62, z],
                [Coat::BluePaint, Coat::OchrePaint][i % 2],
            ));
        }
    }
    for z in [-6.1, -3.3, 3.3, 6.1] {
        parts.push(worn(
            [0.12, 1.75, 2.05],
            0.03,
            [e * 6.03, 2.10, z],
            Coat::BluePaint,
        ));
        parts.push(slab(
            [0.16, 1.40, 1.70],
            [e * 6.03, 2.10, z],
            Coat::CarvedRed,
        ));
        parts.push(boss(
            [0.10, 0.40, 0.40],
            [6, 16],
            [e * 6.10, 2.10, z],
            Coat::OchrePaint,
        ));
    }
    parts
}

/// The ring, its two halves tied by an ochre cord, and the serpent that
/// winds round it and looks into the alley.
fn ring(e: f32) -> Vec<Generator> {
    const RADIUS: f32 = 0.74;
    const WINDING: f32 = 0.235;
    let [x, y] = [e * RING[0], RING[1]];
    let mut parts = vec![
        tipped(
            hoop([RADIUS, 0.20], [10, 30], [x, y, 0.0], Coat::Lime),
            quat_z(FRAC_PI_2),
        ),
        tipped(
            hoop(
                [RADIUS, 0.06],
                [6, 30],
                [x - e * 0.17, y, 0.0],
                Coat::OchrePaint,
            ),
            quat_z(FRAC_PI_2),
        ),
    ];
    // The two stone tenons that hold it off the wall, behind it.
    for z in [-RADIUS, RADIUS] {
        parts.push(worn(
            [0.56, 0.34, 0.26],
            0.04,
            [x + e * 0.24, y + 0.05, z],
            Coat::Stone,
        ));
    }
    let coils: Vec<[f32; 4]> = (0..16)
        .map(|i| {
            let t = i as f32 / 15.0;
            let round = FRAC_PI_2 + t * TAU * 0.94;
            let wound = t * TAU * 4.0;
            let r = RADIUS + WINDING * wound.cos();
            [
                x + WINDING * wound.sin(),
                y + r * round.sin(),
                r * round.cos(),
                0.03 + 0.065 * t,
            ]
        })
        .collect();
    parts.push(limb(&coils, [7, 4], Coat::Green));
    let head = SerpentHead {
        ruff: 5,
        cells: 16,
        teeth: 0,
        tongue: false,
    };
    parts.extend(head.at([x - e * 0.12, y + 0.98, 0.12], quat_y(e * FRAC_PI_2), 0.58));
    parts
}

/// The stair up the back of a bank, and on its top the lords' box over the
/// ring and a standard at either end.
fn gallery(e: f32) -> Vec<Generator> {
    let stair = Stair {
        foot: [0.0, 0.02, -8.55],
        run: 2.53,
        rise: BANK_TOP - 0.02,
        steps: 17,
        width: 2.3,
        cheek: [0.42, 0.24],
        block: 0.50,
    };
    let mut parts = carried(stair.build(), [0.0; 3], quat_y(-e * FRAC_PI_2), 1.0);
    for z in [-1.7, 1.7] {
        for x in [4.66, 5.80] {
            parts.push(firm(drum(0.085, 1.75, 8, [e * x, 4.86, z], Coat::RedPaint)));
        }
    }
    parts.push(worn(
        [1.75, 0.16, 4.0],
        0.03,
        [e * BANK_X, 5.74, 0.0],
        Coat::Timber(0.12),
    ));
    let roof = palm_roof([4.7, 1.45, 2.5], [0.0; 3], 3);
    parts.extend(carried(
        roof,
        [e * BANK_X, 5.78, 0.0],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    for z in [-7.5, 7.5] {
        let badge = if z * e > 0.0 {
            Coat::RedPaint
        } else {
            Coat::BluePaint
        };
        parts.extend(standard([e * 5.2, 3.95, z], 1.9, badge));
    }
    parts
}

/// The low walls that close the ends, open in the middle, with a brazier on
/// each: the two by the approach burn.
fn ends() -> Vec<Generator> {
    let mut parts = Vec::new();
    for s in [-1.0, 1.0] {
        for e in [-1.0, 1.0] {
            let z = s * 7.32;
            parts.push(firm(battered(
                [2.6, 1.15, 1.1],
                [e * 3.35, 0.10, z],
                [0.05, 0.12],
                0.06,
                Coat::Stone,
            )));
            parts.push(worn(
                [2.62, 0.20, 1.12],
                0.04,
                [e * 3.35, 1.32, z],
                Coat::Lime,
            ));
            let foot = [e * 2.45, 1.40, z];
            parts.extend(brazier(foot, 0.70, None));
            if s < 0.0 {
                let seed = if e < 0.0 { 0xBA11_F1E0 } else { 0xBA11_F1E1 };
                parts.extend(blaze(foot, 0.70, seed));
            }
        }
    }
    parts
}

fn build_tree() -> Generator {
    let paving = render(
        [0.80, 0.67, 0.46],
        [0.66, 0.52, 0.34],
        [0.85, 0.35, 4.0, 1.0],
    );
    let floor = firm(slab([5.4, 0.50, 16.2], [0.0, 0.05, 0.0], paving));
    let mut parts = alley();
    for e in [-1.0, 1.0] {
        parts.extend(bank(e));
        parts.extend(ring(e));
        parts.extend(gallery(e));
    }
    parts.extend(ends());
    let mut court = nest(floor, parts);
    // Buried footings under the whole court, the banks included - they stand
    // on the ground, not on the alley's floor - and under either stair.
    attach(&mut court, footing(12.1, 16.0, [0.0, 0.0], 9.0));
    for x in [-7.2, 7.2] {
        attach(&mut court, footing(2.6, 2.6, [x, 0.0], 9.0));
    }
    court
}
