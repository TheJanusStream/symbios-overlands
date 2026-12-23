//! What the town keeps, sells and burns (#972): casks, baskets, sacks,
//! loaves, cheeses, jars, sheaves and split wood. Each stands on the origin
//! or on the foot it is given.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    boss, carried, cushion, cut_round, drum, firm, hoop, id_quat, jitter, limb, plus, prim,
    quat_mul, quat_x, quat_y, quat_z, round, slab, thrown, tipped, tooth, tube, turns, worn,
};
use crate::pds::Generator;

use super::coats::Coat;

/// A cask of staves `tall` high and `radius` wide at its belly, standing on
/// the origin: four iron hoops, a sunk head and a bung.
pub(in crate::catalogue::items) fn cask(radius: f32, tall: f32) -> Vec<Generator> {
    let (r, h) = (radius, tall);
    let outline = [
        (0.0, 0.05 * h),
        (0.70 * r, 0.05 * h),
        (0.74 * r, 0.0),
        (0.80 * r, 0.0),
        (0.93 * r, 0.20 * h),
        (r, 0.50 * h),
        (0.93 * r, 0.80 * h),
        (0.80 * r, h),
        (0.74 * r, h),
        (0.70 * r, 0.95 * h),
        (0.0, 0.95 * h),
    ];
    let staves = Coat::Upright(TAU * r / 14.0);
    let mut parts = vec![firm(thrown(&outline, 20, [0.0; 3], staves))];
    for (y, wide) in [(0.085, 0.870), (0.24, 0.965), (0.76, 0.965), (0.915, 0.870)] {
        parts.push(drum(r * wide, 0.060 * h, 20, [0.0, y * h, 0.0], Coat::Iron));
    }
    parts.push(tipped(
        drum(0.028, 0.05, 8, [0.0, h * 0.5, -r * 0.995], Coat::Oak),
        quat_x(FRAC_PI_2),
    ));
    parts
}

/// A hollow ring, open through: its outer and inner radius, `high`, its
/// middle at `at`.
pub(super) fn band(
    [out, inside]: [f32; 2],
    high: f32,
    sides: u32,
    at: [f32; 3],
    coat: Coat,
) -> Generator {
    prim(tube(out, inside, high, sides, coat.into()), at, id_quat())
}

/// A round basket of split hazel, `radius` wide at its rim, with what fills
/// it heaped in it.
pub(super) fn basket(radius: f32, tall: f32, heap: Option<Coat>) -> Vec<Generator> {
    let (r, h) = (radius, tall);
    let outline = [
        (0.0, 0.0),
        (0.74 * r, 0.0),
        (0.90 * r, 0.35 * h),
        (r, h),
        (0.90 * r, h),
        (0.80 * r, 0.45 * h),
        (0.0, 0.40 * h),
    ];
    let mut parts = vec![
        thrown(&outline, 18, [0.0; 3], Coat::Wicker),
        hoop([r * 0.96, 0.028], [6, 18], [0.0, h, 0.0], Coat::Withy),
        hoop([r * 0.80, 0.022], [6, 18], [0.0, 0.05, 0.0], Coat::Withy),
    ];
    if let Some(coat) = heap {
        parts.push(boss(
            [r * 0.86, h * 0.34, r * 0.86],
            [6, 14],
            [0.0, h * 0.80, 0.0],
            coat,
        ));
    }
    parts
}

/// Apples and the like, heaped `n` round and two on top, over a disc of
/// `radius` at height `y`.
pub(super) fn heap(n: usize, radius: f32, y: f32, size: f32, coats: &[Coat]) -> Vec<Generator> {
    let mut parts: Vec<Generator> = turns(n)
        .map(|(i, turn)| {
            let at = round(turn, radius * 0.66, y + 0.012 * jitter(i, 5));
            boss(
                [size, size * 0.92, size],
                [6, 9],
                at,
                coats[i % coats.len()],
            )
        })
        .collect();
    for (i, turn) in turns(4) {
        let at = round(turn + 0.4, radius * 0.27, y + size * 0.95);
        parts.push(boss(
            [size, size * 0.92, size],
            [6, 9],
            at,
            coats[(i + 1) % coats.len()],
        ));
    }
    parts
}

/// A full sack tied at the neck, standing on the origin.
pub(super) fn sack(radius: f32, tall: f32) -> Vec<Generator> {
    let (r, h) = (radius, tall);
    vec![
        firm(cushion(
            [r, h * 0.42, r * 0.80],
            [0.62, 0.85],
            [10, 16],
            [0.0, h * 0.41, 0.0],
            Coat::Sackcloth,
        )),
        tooth(
            r * 0.42,
            h * 0.24,
            10,
            [0.0, h * 0.90, 0.0],
            Coat::Sackcloth,
        ),
        hoop([r * 0.17, 0.022], [6, 12], [0.0, h * 0.83, 0.0], Coat::Rope),
    ]
}

/// A round loaf with a cross cut in it.
pub(super) fn loaf(at: [f32; 3], size: f32) -> Vec<Generator> {
    let mut parts = vec![boss([size, size * 0.62, size], [8, 14], at, Coat::Bread)];
    for turn in [0.5, 0.5 + FRAC_PI_2] {
        parts.push(tipped(
            cushion(
                [size * 0.62, size * 0.10, size * 0.08],
                [1.0; 2],
                [4, 8],
                plus(at, [0.0, size * 0.575, 0.0]),
                Coat::Cream,
            ),
            quat_y(turn),
        ));
    }
    parts
}

/// A wheel of cheese lying on `foot`.
pub(super) fn cheese(foot: [f32; 3], radius: f32, thick: f32) -> Generator {
    let (r, h) = (radius, thick);
    let outline = [
        (0.0, 0.0),
        (r * 0.92, 0.0),
        (r, h * 0.2),
        (r, h * 0.8),
        (r * 0.92, h),
        (0.0, h),
    ];
    cut_round(&outline, 18, foot, Coat::Cheese)
}

/// A glazed jug with a handle, standing on `foot`.
pub(super) fn jug(foot: [f32; 3], tall: f32, glaze: Coat) -> Vec<Generator> {
    let h = tall;
    let outline = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.33, 0.22),
        (0.34, 0.42),
        (0.20, 0.70),
        (0.17, 0.84),
        (0.22, 1.0),
        (0.17, 1.0),
        (0.12, 0.84),
        (0.0, 0.80),
    ]
    .map(|(r, y)| (r * h, y * h));
    let on =
        |out: f32, y: f32, thick: f32| [foot[0] + out * h, foot[1] + y * h, foot[2], thick * h];
    vec![
        thrown(&outline, 14, foot, glaze),
        limb(
            &[
                on(0.18, 0.92, 0.035),
                on(0.36, 0.90, 0.035),
                on(0.44, 0.68, 0.035),
                on(0.32, 0.45, 0.035),
            ],
            [6, 3],
            glaze,
        ),
    ]
}

/// A sheaf of corn or a bundle of brushwood bound at its waist, standing on
/// `foot`.
pub(super) fn sheaf(foot: [f32; 3], tall: f32, stalk: Coat, band: Coat) -> Vec<Generator> {
    let h = tall;
    let outline = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.115, 0.42),
        (0.16, 0.70),
        (0.27, 0.95),
        (0.15, 1.02),
        (0.0, 0.96),
    ]
    .map(|(r, y)| (r * h, y * h));
    vec![
        thrown(&outline, 12, foot, stalk),
        hoop(
            [0.125 * h, 0.030 * h],
            [6, 12],
            plus(foot, [0.0, 0.42 * h, 0.0]),
            band,
        ),
    ]
}

/// A round log lying along X, bark round it and its rings at both ends.
pub(super) fn round_log(at: [f32; 3], [long, radius]: [f32; 2], bark: Coat) -> Vec<Generator> {
    let mut parts = vec![firm(tipped(
        drum(radius, long, 12, at, bark),
        quat_z(FRAC_PI_2),
    ))];
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            drum(
                radius * 0.86,
                0.03,
                12,
                plus(at, [e * (long / 2.0 + 0.004), 0.0, 0.0]),
                Coat::LogEnd,
            ),
            quat_z(FRAC_PI_2),
        ));
    }
    parts
}

/// A wheel of `spokes` in the plane of Y and Z, its hub at `at`: felloe,
/// iron tyre, turned hub.
pub(super) fn wheel(at: [f32; 3], radius: f32, spokes: usize) -> Vec<Generator> {
    let r = radius;

    let mut parts = vec![
        band(
            [r * 0.965, r * 0.80],
            0.075,
            24,
            [0.0; 3],
            Coat::Boards(0.10),
        ),
        band([r, r * 0.95], 0.060, 24, [0.0; 3], Coat::Iron),
        thrown(
            &[
                (0.0, -0.13),
                (0.055, -0.13),
                (0.095, -0.05),
                (0.095, 0.05),
                (0.055, 0.13),
                (0.0, 0.13),
            ],
            12,
            [0.0; 3],
            Coat::Oak,
        ),
    ];
    for (_, turn) in turns(spokes) {
        let out = (r * 0.82 + 0.07) / 2.0;
        parts.push(tipped(
            worn(
                [0.035, r * 0.80, 0.045],
                0.01,
                round(turn, out, 0.0),
                Coat::Oak,
            ),
            quat_mul(quat_y(-turn), quat_z(FRAC_PI_2)),
        ));
    }
    carried(parts, at, quat_z(FRAC_PI_2), 1.0)
}

/// A wooden bucket with an iron hoop and a bail, standing on `foot`.
pub(super) fn bucket(foot: [f32; 3], radius: f32, inside: Coat) -> Vec<Generator> {
    let r = radius;
    let h = r * 1.9;
    let outline = [
        (0.0, 0.0),
        (0.80 * r, 0.0),
        (r, h),
        (0.90 * r, h),
        (0.86 * r, h * 0.80),
        (0.0, h * 0.80),
    ];
    let up = |x: f32, y: f32| plus(foot, [x, y, 0.0]);
    let bail = |x: f32, y: f32| {
        let [a, b, c] = up(x * r, h + y * r);
        [a, b, c, 0.012]
    };
    vec![
        cut_round(&outline, 14, foot, Coat::Upright(0.07)),
        drum(0.875 * r, 0.035, 14, up(0.0, h * 0.25), Coat::Iron),
        drum(0.975 * r, 0.035, 14, up(0.0, h * 0.78), Coat::Iron),
        drum(0.84 * r, 0.01, 14, up(0.0, h * 0.815), inside),
        limb(
            &[
                bail(-0.99, -0.05),
                bail(-0.75, 0.62),
                bail(0.0, 0.92),
                bail(0.75, 0.62),
                bail(0.99, -0.05),
            ],
            [6, 3],
            Coat::Iron,
        ),
    ]
}

/// A trestle table, its boards' middle at the origin on the ground.
pub(super) fn trestle([wide, high, deep]: [f32; 3]) -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [wide, 0.07, deep],
        [0.0, high - 0.035, 0.0],
        Coat::Boards(0.18),
    ))];
    for e in [-1.0, 1.0] {
        let x = e * (wide / 2.0 - 0.30);
        for f in [-1.0, 1.0] {
            parts.push(super::carpentry::beam(
                [x, 0.0, f * deep * 0.46],
                [x, high - 0.05, f * deep * 0.12],
                [0.075, 0.075],
                Coat::Oak,
            ));
        }
        parts.push(slab(
            [0.055, 0.082, deep * 0.62],
            [x, high * 0.42, 0.0],
            Coat::Oak,
        ));
    }
    parts
}
