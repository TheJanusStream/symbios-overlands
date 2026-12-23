//! The students' bicycles (#972): a tall roadster with its wheels, its two
//! mudguards, a leather saddle, swept bars and a wicker basket. The spokes
//! of a wheel are one wire that runs from rim to rim close past the hub, as
//! laced spokes do. Forward is +X, the wheels stand on y = 0.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    boss, cushion, cut_round, hoop, limb, prim, slab, tipped, torus, upright, with_cut,
};
use crate::pds::Generator;

use super::coats::Coat;

/// A wheel's radius to the middle of its tyre, and where the two stand.
const WHEEL: f32 = 0.325;
const TYRE: f32 = 0.021;
const HUB: [f32; 2] = [0.53, WHEEL + TYRE];

/// Where the frame's tubes meet.
const SEAT: [f32; 2] = [-0.24, 0.72];
const HEAD: [f32; 2] = [0.33, 0.82];
const CROWN: [f32; 2] = [0.375, 0.68];
const CRANK: [f32; 2] = [-0.06, 0.29];

/// A bicycle painted in `coat`; `carries` is what fills its basket.
pub(super) fn bicycle(coat: Coat, carries: Coat) -> Vec<Generator> {
    let tube = |from: [f32; 2], to: [f32; 2], thick: f32| {
        limb(
            &[[from[0], from[1], 0.0, thick], [to[0], to[1], 0.0, thick]],
            [6, 2],
            coat,
        )
    };
    let mut parts = vec![
        tube([SEAT[0] + 0.01, SEAT[1] - 0.02], HEAD, 0.017),
        tube(CRANK, CROWN, 0.019),
        tube(CRANK, [SEAT[0] - 0.045, SEAT[1] + 0.16], 0.016),
        tube(CROWN, [HEAD[0] - 0.045, HEAD[1] + 0.13], 0.018),
        // The bars, swept back to the rider.
        limb(
            &[
                [0.09, 0.98, -0.27, 0.014],
                [0.24, 1.00, -0.24, 0.012],
                [0.30, 0.95, 0.0, 0.012],
                [0.24, 1.00, 0.24, 0.012],
                [0.09, 0.98, 0.27, 0.014],
            ],
            [6, 4],
            Coat::Steel,
        ),
        cushion(
            [0.145, 0.038, 0.085],
            [0.7, 0.9],
            [8, 12],
            [-0.32, 0.905, 0.0],
            Coat::Leather,
        ),
        // The cranks and pedals in one bent rod.
        limb(
            &[
                [0.09, 0.22, -0.16, 0.013],
                [0.09, 0.22, -0.07, 0.011],
                [CRANK[0], CRANK[1], -0.055, 0.012],
                [CRANK[0], CRANK[1], 0.055, 0.012],
                [-0.21, 0.36, 0.07, 0.011],
                [-0.21, 0.36, 0.16, 0.013],
            ],
            [5, 2],
            Coat::Steel,
        ),
        tipped(
            cut_round(
                &[(0.0, -0.006), (0.09, -0.006), (0.09, 0.006), (0.0, 0.006)],
                16,
                [CRANK[0], CRANK[1], 0.035],
                coat,
            ),
            upright(),
        ),
        // The basket on the bars and what it carries, and the lamp under it.
        cut_round(
            &[
                (0.0, 0.0),
                (0.115, 0.0),
                (0.165, 0.21),
                (0.180, 0.21),
                (0.180, 0.23),
                (0.150, 0.23),
                (0.105, 0.02),
                (0.0, 0.02),
            ],
            10,
            [0.50, 0.80, 0.0],
            Coat::Canvas,
        ),
        boss([0.13, 0.10, 0.13], [6, 10], [0.50, 0.96, 0.0], carries),
        boss(
            [0.045, 0.040, 0.040],
            [6, 10],
            [0.445, 0.74, 0.0],
            Coat::Steel,
        ),
    ];
    for z in [-0.045_f32, 0.045] {
        // The rear stays with the axle between them, and the fork's blades.
        parts.push(limb(
            &[
                [SEAT[0], SEAT[1], z * 0.6, 0.010],
                [-HUB[0], HUB[1], z, 0.012],
                [CRANK[0], CRANK[1], z * 0.6, 0.010],
            ],
            [5, 2],
            coat,
        ));
        parts.push(limb(
            &[
                [CROWN[0], CROWN[1], z * 0.7, 0.013],
                [0.43, 0.52, z, 0.012],
                [HUB[0], HUB[1], z, 0.010],
            ],
            [5, 3],
            coat,
        ));
    }
    for (e, middle) in [(-1.0_f32, 0.66_f32), (1.0, 0.71)] {
        let at = [e * HUB[0], HUB[1], 0.0];
        parts.push(tipped(
            hoop([WHEEL, TYRE], [6, 24], at, Coat::Rubber),
            upright(),
        ));
        parts.push(spokes(at));
        parts.push(prim(
            with_cut(
                torus(0.024, WHEEL + 0.045, coat.into()),
                [middle - 0.20, middle + 0.20],
                [0.0, 1.0],
                0.0,
            ),
            at,
            upright(),
        ));
    }
    parts.push(slab([0.34, 0.016, 0.13], [-0.56, 0.755, 0.0], Coat::Steel));
    parts
}

/// One wire through eleven points of the rim, five on each time.
fn spokes([x, y, z]: [f32; 3]) -> Generator {
    let points: Vec<[f32; 4]> = (0..12)
        .map(|i| {
            let turn = TAU * (i * 5 % 11) as f32 / 11.0;
            [
                x + WHEEL * turn.cos(),
                y + WHEEL * turn.sin(),
                z + 0.010 * (1 - 2 * (i % 2 == 0) as i32) as f32,
                0.01,
            ]
        })
        .collect();
    limb(&points, [4, 2], Coat::Steel)
}
