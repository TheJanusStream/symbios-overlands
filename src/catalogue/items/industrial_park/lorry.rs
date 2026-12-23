//! The works' lorry of 1930 (#972), as it stands at a dock or before a
//! gate: a long bonnet with a bright radiator, a cab with a curved roof, a
//! deal bed, and on it whatever the works has made.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    carried, cushion, cut_round, disc, firm, quat_y, quat_z, slab, tipped,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::fittings::{collar, rod};

/// The lorry on the ground at `at`, its radiator towards the front once
/// turned by `yaw`; `paint` is its cab's. 6.2 m long and 2.2 m wide, its
/// middle under the bed's fore edge.
pub(super) fn lorry(at: [f32; 3], yaw: f32, paint: Coat) -> Vec<Generator> {
    let mut parts = vec![
        // The frame, the bonnet and the cab.
        slab([0.9, 0.30, 6.15], [0.0, 0.66, -0.03], Coat::Steel),
        firm(cushion(
            [0.46, 0.48, 0.72],
            [0.35, 0.35],
            [8, 14],
            [0.0, 1.16, -2.25],
            paint,
        )),
        firm(slab([1.86, 1.05, 1.15], [0.0, 1.22, -1.05], paint)),
        slab([1.90, 0.07, 1.19], [0.0, 1.46, -1.05], Coat::White),
        slab([1.78, 0.62, 1.05], [0.0, 2.02, -1.05], Coat::Pane),
        firm(cushion(
            [1.0, 0.20, 0.66],
            [0.5, 0.35],
            [6, 18],
            [0.0, 2.36, -1.05],
            paint,
        )),
        slab([0.72, 0.80, 0.10], [0.0, 1.16, -2.95], Coat::Bright),
        slab([0.58, 0.64, 0.05], [0.0, 1.14, -3.01], Coat::Steel),
        slab([1.9, 0.14, 0.12], [0.0, 0.62, -3.10], Coat::Yellow),
        // The bed.
        firm(slab([2.16, 0.12, 3.6], [0.0, 1.06, 1.42], Coat::Deal(0.18))),
        slab([2.22, 0.10, 3.66], [0.0, 0.96, 1.42], Coat::Steel),
        slab([2.18, 0.42, 0.07], [0.0, 1.33, -0.36], Coat::Deal(0.14)),
    ];
    // Its axles, and the bearers the bed rests on.
    for z in [-2.28, 1.0, 2.15] {
        parts.push(rod([-0.86, 0.47, z], [0.86, 0.47, z], 0.07, Coat::Steel));
    }
    for z in [0.5, 2.4] {
        parts.push(slab([1.9, 0.13, 0.14], [0.0, 0.855, z], Coat::Wood));
    }
    for x in [-1.0, 1.0] {
        // The cab's posts, the lamps, the wings and the bed's stakes.
        for z in [-1.54, -0.56] {
            parts.push(slab([0.09, 0.66, 0.09], [x * 0.86, 2.02, z], paint));
        }
        parts.push(cushion(
            [0.15, 0.15, 0.13],
            [1.0, 1.0],
            [8, 12],
            [x * 0.62, 1.32, -2.92],
            Coat::White,
        ));
        parts.push(disc(
            0.115,
            0.04,
            14,
            [x * 0.62, 1.32, -3.04],
            Coat::NightLamp,
        ));
        parts.push(rod(
            [x * 0.30, 1.05, -2.8],
            [x * 0.62, 1.22, -2.92],
            0.03,
            Coat::Steel,
        ));
        parts.push(cushion(
            [0.23, 0.10, 0.62],
            [0.6, 0.5],
            [6, 14],
            [x * 0.86, 1.02, -2.28],
            Coat::Steel,
        ));
        parts.push(slab(
            [0.32, 0.06, 1.1],
            [x * 0.94, 0.675, -1.05],
            Coat::Steel,
        ));
        for z in [0.1, 1.42, 2.74] {
            parts.push(slab([0.07, 0.46, 0.10], [x * 1.07, 1.29, z], Coat::Steel));
        }
        parts.push(slab(
            [0.05, 0.16, 3.4],
            [x * 1.05, 1.36, 1.42],
            Coat::Deal(0.16),
        ));
        for z in [-2.28, 1.0, 2.15] {
            parts.push(wheel([x * 0.86, 0.47, z], x));
        }
        parts.push(collar(
            [x * 0.95, 0.47, -2.28],
            [1.0, 0.0, 0.0],
            [0.24, 0.12],
            Coat::Red,
        ));
        for z in [1.0, 2.15] {
            parts.push(collar(
                [x * 0.95, 0.47, z],
                [1.0, 0.0, 0.0],
                [0.24, 0.12],
                Coat::Red,
            ));
        }
    }
    carried(parts, at, quat_y(yaw), 1.0)
}

/// A solid-tyred wheel facing along `side` of X.
fn wheel(at: [f32; 3], side: f32) -> Generator {
    let outline = [
        (0.0, -0.10),
        (0.40, -0.12),
        (0.47, -0.09),
        (0.47, 0.09),
        (0.40, 0.12),
        (0.32, 0.12),
        (0.30, 0.06),
        (0.0, 0.05),
    ];
    let turn = quat_z(-side * FRAC_PI_2);
    tipped(cut_round(&outline, 18, at, Coat::Rubber), turn)
}

/// A turbine's rotor on two chocks, polished, its shaft along Z, its middle
/// `long` / 2 from both ends, resting at `sole`.
pub(super) fn rotor(sole: [f32; 3], yaw: f32, long: f32) -> Vec<Generator> {
    let y = 0.80;
    let half = long / 2.0;
    let mut parts = vec![
        firm(rod([0.0, y, -half], [0.0, y, half], 0.13, Coat::Bright)),
        slab(
            [1.3, 0.72, 0.22],
            [0.0, 0.36, -half * 0.80],
            Coat::Deal(0.2),
        ),
        slab([1.3, 0.72, 0.22], [0.0, 0.36, half * 0.80], Coat::Deal(0.2)),
    ];
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let z = half * (-0.58 + 1.16 * t);
        let r = 0.34 + 0.34 * t;
        let coat = if i % 2 == 0 {
            Coat::Bright
        } else {
            Coat::Copper
        };
        parts.push(collar(
            [0.0, y, z],
            [0.0, 0.0, 1.0],
            [r, long * 0.062],
            coat,
        ));
    }
    carried(parts, sole, quat_y(yaw), 1.0)
}
