//! What grows on the steading's roofs and banks (#972): sods, grass in two
//! greens, and the flowers that seed themselves there.

use crate::catalogue::items::util::jitter;
use crate::pds::Generator;

use super::carving::Carving;
use super::coats::Coat;

/// Tufts of grass at `spots`, `high`, every third with a flower or two.
/// Forty spots to a node: its rules have 16 KiB.
pub(in crate::catalogue::items) fn grass(
    spots: &[[f32; 3]],
    high: f32,
    salt: usize,
) -> Vec<Generator> {
    // Four tufts that differ, each a node set down at its share of the spots.
    (0..TUFTS.min(spots.len()))
        .map(|k| {
            let mine: Vec<_> = spots
                .iter()
                .skip(k)
                .step_by(TUFTS)
                .enumerate()
                .map(|(i, at)| {
                    let turn = 3.1 * jitter(i * TUFTS + k, salt);
                    (*at, crate::catalogue::items::util::quat_y(turn))
                })
                .collect();
            tuft(high * (1.0 + 0.18 * jitter(k, salt + 7)), k, salt).each(&mine)
        })
        .collect()
}

const TUFTS: usize = 4;

/// One tuft: nine blades that lean apart, and by its number yellow or white
/// flowers, or none.
fn tuft(high: f32, kind: usize, salt: usize) -> Carving {
    let mut c = Carving::new();
    let lean = |i: usize, by: f32| {
        let a = 2.4 * i as f32 + 0.5 * jitter(i, salt + kind);
        [by * a.cos(), by * a.sin()]
    };
    for i in 0..9 {
        let [x, z] = lean(i, high * (0.30 + 0.14 * (i % 3) as f32));
        let [fx, fz] = lean(i, high * 0.16);
        let up = high * (0.72 + 0.28 * jitter(i, salt + 20 + kind));
        let coat = [Coat::Blade, Coat::BladeLight, Coat::Blade][i % 3];
        c.stroke(
            coat,
            [fx, -0.06, fz],
            [x, up, z],
            [high * 0.13, high * 0.05],
            0.92,
        );
    }
    let petals = match kind {
        0 => Some(Coat::Yellow),
        2 => Some(Coat::Chalk),
        _ => None,
    };
    if let Some(petal) = petals {
        for i in 0..3 {
            let [x, z] = lean(i + 3, high * 0.30);
            let up = high * (0.95 + 0.12 * i as f32);
            c.bar(
                Coat::BladeLight,
                [x * 0.5, 0.0, z * 0.5],
                [x, up, z],
                [0.012, 0.012],
            );
            let r = 0.035 + high * 0.07;
            for (turn, lift) in [(0.0_f32, 0.0), (0.785, 0.008)] {
                let (s, co) = turn.sin_cos();
                c.bar(
                    petal,
                    [x - r * co, up + lift, z - r * s],
                    [x + r * co, up + lift, z + r * s],
                    [0.018, r * 1.8],
                );
            }
            c.bar(
                Coat::Yellow,
                [x, up + 0.005, z],
                [x, up + 0.035, z],
                [r * 0.7, r * 0.7],
            );
        }
    }
    c
}

/// `count` places scattered over the patch from `min` to `max` on X and Z,
/// the height of each given by `ground`.
pub(in crate::catalogue::items) fn scattered(
    count: usize,
    [x0, z0]: [f32; 2],
    [x1, z1]: [f32; 2],
    salt: usize,
    ground: impl Fn(f32, f32) -> f32,
) -> Vec<[f32; 3]> {
    (0..count)
        .map(|i| {
            // An even walk on one axis, a jittered golden one on the other.
            let u = (i as f32 + 0.5 + 0.4 * jitter(i, salt)) / count as f32;
            let v = (i as f32 * 0.618 + 0.15 * jitter(i, salt + 3)).rem_euclid(1.0);
            let x = x0 + (x1 - x0) * u;
            let z = z0 + (z1 - z0) * v;
            [x, ground(x, z), z]
        })
        .collect()
}
