//! Shields, spears and fire (#972): what hangs along a gunwale, under the
//! hall's eaves and on a rack, and the torches beside every door.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{boss, firm, glow, hoop, limb, plus, thrown, turned};
use crate::pds::{Fp4, Generator};

use super::carving::Carving;
use super::coats::Coat;

/// A shield's painted pattern. No two that hang side by side are alike.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) enum Device {
    /// Arms that whirl round the boss.
    Whirl(Coat, Coat),
    /// A cross with a dot in each quarter.
    Cross(Coat, Coat),
    /// Rays that narrow to the rim.
    Rays(Coat, Coat),
    /// A ring and a heart round the boss.
    Rings(Coat, Coat, Coat),
    /// Three bars across.
    Bars(Coat, Coat),
}

/// The seven a crew carries.
pub(in crate::catalogue::items) const DEVICES: [Device; 7] = [
    Device::Whirl(Coat::Red, Coat::Chalk),
    Device::Rings(Coat::Yellow, Coat::Black, Coat::Red),
    Device::Cross(Coat::Chalk, Coat::Red),
    Device::Rays(Coat::Blue, Coat::Yellow),
    Device::Whirl(Coat::Black, Coat::Yellow),
    Device::Bars(Coat::Red, Coat::Yellow),
    Device::Rays(Coat::Chalk, Coat::Black),
];

impl Device {
    /// The shield itself, `radius` wide, round the origin, facing the front:
    /// lime boards in a rawhide rim, its pattern, and an iron boss.
    fn carving(self, radius: f32) -> Carving {
        let r = radius;
        let mut c = Carving::new();
        let ground = match self {
            Device::Whirl(g, _) | Device::Cross(g, _) | Device::Rays(g, _) => g,
            Device::Rings(g, ..) | Device::Bars(g, _) => g,
        };
        c.plate(Coat::Rope, [0.0, 0.0, 0.0], [r, r], 0.050);
        c.plate(ground, [0.0, 0.0, -0.008], [r * 0.93, r * 0.93], 0.055);
        let face = -0.036;
        let polar = |turn: f32, out: f32, z: f32| [r * out * turn.cos(), r * out * turn.sin(), z];
        match self {
            Device::Whirl(_, paint) => {
                for i in 0..6 {
                    let a = std::f32::consts::TAU * i as f32 / 6.0;
                    let z = face - 0.001 * i as f32;
                    c.bar(
                        paint,
                        polar(a, 0.20, z),
                        polar(a + 0.24, 0.62, z),
                        [r * 0.15, 0.012],
                    );
                    c.bar(
                        paint,
                        polar(a + 0.21, 0.56, z - 0.006),
                        polar(a + 0.66, 0.88, z - 0.006),
                        [r * 0.13, 0.012],
                    );
                }
            }
            Device::Cross(_, paint) => {
                for i in 0..4 {
                    let a = std::f32::consts::FRAC_PI_2 * i as f32;
                    let z = face - 0.001 * i as f32;
                    c.stroke(
                        paint,
                        polar(a, 0.90, z),
                        polar(a, 0.10, z),
                        [r * 0.42, 0.012],
                        0.6,
                    );
                    c.plate(
                        Coat::Yellow,
                        polar(a + 0.785, 0.60, face),
                        [r * 0.12, r * 0.12],
                        0.016,
                    );
                }
            }
            Device::Rays(_, paint) => {
                for i in 0..8 {
                    let a = std::f32::consts::TAU * i as f32 / 8.0;
                    let z = face - 0.001 * i as f32;
                    c.stroke(
                        paint,
                        polar(a, 0.15, z),
                        polar(a, 0.89, z),
                        [r * 0.25, 0.012],
                        0.85,
                    );
                }
            }
            Device::Rings(ground, ring, heart) => {
                c.plate(ring, [0.0, 0.0, face], [r * 0.72, r * 0.72], 0.012);
                c.plate(
                    ground,
                    [0.0, 0.0, face - 0.006],
                    [r * 0.56, r * 0.56],
                    0.012,
                );
                c.plate(heart, [0.0, 0.0, face - 0.012], [r * 0.42, r * 0.42], 0.012);
            }
            Device::Bars(_, paint) => {
                for i in -1..=1 {
                    let up = 0.52 * i as f32;
                    let half = (0.90_f32 * 0.90 - up * up).sqrt() - 0.03;
                    c.bar(
                        paint,
                        [-r * half, r * up, face],
                        [r * half, r * up, face],
                        [r * 0.17, 0.012],
                    );
                }
            }
        }
        c.knob(
            Coat::Iron,
            [0.0, 0.0, -0.055],
            [r * 0.25, r * 0.25],
            0.04,
            0.15,
        );
        c.knob(
            Coat::Steel,
            [0.0, 0.0, -0.095],
            [r * 0.17, r * 0.17],
            0.07,
            0.6,
        );
        c
    }
}

/// Shields `radius` wide at `spots`, their devices by turns from `first` on:
/// one node a device.
pub(in crate::catalogue::items) fn shields(
    radius: f32,
    spots: &[([f32; 3], Fp4)],
    first: usize,
) -> Vec<Generator> {
    shields_of(DEVICES.len(), radius, spots, first)
}

/// The same, with no more than `kinds` devices among them.
pub(in crate::catalogue::items) fn shields_of(
    kinds: usize,
    radius: f32,
    spots: &[([f32; 3], Fp4)],
    first: usize,
) -> Vec<Generator> {
    (0..kinds.min(spots.len()))
        .map(|k| {
            let mine: Vec<_> = spots.iter().copied().skip(k).step_by(kinds).collect();
            DEVICES[(k + first) % DEVICES.len()]
                .carving(radius)
                .each(&mine)
        })
        .collect()
}

/// A flame of three tongues over `at`, the middle one the light.
pub(in crate::catalogue::items) fn flame(at: [f32; 3], size: f32, lamp: Lamp) -> Vec<Generator> {
    let tongue = |x: f32, z: f32, high: f32, wide: f32| {
        [
            [x, 0.0, z, wide * 0.55],
            [x * 1.5, high * 0.22, z * 1.5, wide],
            [x * 1.2 + 0.02, high * 0.55, z * 1.1, wide * 0.62],
            [x * 0.8 - 0.01, high, z * 0.6, 0.01],
        ]
        .map(|[a, b, c, t]| {
            [
                at[0] + a * size,
                at[1] + b * size,
                at[2] + c * size,
                (t * size).max(0.01),
            ]
        })
    };
    let core = limb(
        &tongue(0.0, -0.01, 0.95, 0.20),
        [8, 4],
        glow([1.0, 0.42, 0.06], 3.4),
    );
    vec![
        lit(core, lamp),
        limb(
            &tongue(0.13, 0.05, 0.62, 0.13),
            [7, 3],
            glow([1.0, 0.20, 0.02], 2.6),
        ),
        limb(
            &tongue(-0.13, 0.04, 0.72, 0.13),
            [7, 3],
            glow([1.0, 0.24, 0.02], 2.6),
        ),
    ]
}

/// A torch in an iron cresset on the face at `at`, held out along `turn`
/// (none: to the front), `over` what it lights.
pub(in crate::catalogue::items) fn torch(at: [f32; 3], turn: Fp4, over: f32) -> Vec<Generator> {
    let out = |x: f32, y: f32, z: f32| plus(at, turned(turn, [x, y, z]));
    let station = |x: f32, y: f32, z: f32, t: f32| {
        let [a, b, c] = out(x, y, z);
        [a, b, c, t]
    };
    let cup = [
        (0.0, -0.13),
        (0.035, -0.13),
        (0.05, -0.04),
        (0.105, 0.06),
        (0.115, 0.11),
        (0.085, 0.09),
        (0.0, 0.04),
    ];
    let mut parts = vec![
        limb(
            &[
                station(0.0, -0.22, 0.04, 0.060),
                station(0.0, -0.22, 0.0, 0.026),
                station(0.0, -0.24, -0.12, 0.024),
                station(0.0, -0.18, -0.24, 0.022),
                station(0.0, -0.08, -0.26, 0.022),
            ],
            [6, 3],
            Coat::Iron,
        ),
        thrown(&cup, 12, out(0.0, 0.0, -0.26), Coat::Iron),
    ];
    // Two tongues are enough for a flame this small.
    let tongues = flame(out(0.0, 0.07, -0.26), 0.42, Lamp::Flame { over });
    parts.extend(tongues.into_iter().take(2));
    parts
}

/// A fire-bowl on three iron legs at `foot`, `high` to its rim, burning.
pub(in crate::catalogue::items) fn fire_bowl(
    foot: [f32; 3],
    high: f32,
    lamp: Lamp,
) -> Vec<Generator> {
    let r = high * 0.52;
    let bowl = [
        (0.0, high * 0.58),
        (r * 0.45, high * 0.61),
        (r * 0.90, high * 0.84),
        (r, high),
        (r * 0.91, high * 0.98),
        (r * 0.70, high * 0.84),
        (0.0, high * 0.80),
    ];
    let mut parts = vec![
        firm(thrown(&bowl, 20, foot, Coat::Iron)),
        hoop(
            [r * 0.98, 0.022],
            [6, 20],
            plus(foot, [0.0, high, 0.0]),
            Coat::Yellow,
        ),
        boss(
            [r * 0.80, high * 0.13, r * 0.80],
            [8, 16],
            plus(foot, [0.0, high * 0.86, 0.0]),
            Coat::Coals,
        ),
    ];
    for i in 0..3 {
        let a = std::f32::consts::TAU * i as f32 / 3.0 + 0.52;
        let leg = [
            [r * 0.75, high * 0.80, 0.030],
            [r * 0.95, high * 0.45, 0.028],
            [r * 0.80, high * 0.14, 0.026],
            [r * 1.12, 0.0, 0.030],
        ]
        .map(|[out, up, t]| {
            [
                foot[0] + out * a.cos(),
                foot[1] + up,
                foot[2] + out * a.sin(),
                t,
            ]
        });
        parts.push(limb(&leg, [6, 3], Coat::Iron));
    }
    parts.extend(flame(
        plus(foot, [0.0, high * 0.88, 0.0]),
        high * 0.95,
        lamp,
    ));
    parts
}

/// A spear from its foot to its point: an ash shaft, a leaf of steel, and a
/// wrapping of red under it.
pub(in crate::catalogue::items) fn spears(set: &[([f32; 3], [f32; 3])]) -> Generator {
    let mut c = Carving::new();
    for (foot, point) in set {
        let along = |t: f32| [0, 1, 2].map(|i| foot[i] + (point[i] - foot[i]) * t);
        c.bar(Coat::Honey, *foot, along(0.86), [0.040, 0.040]);
        c.bar(Coat::Red, along(0.79), along(0.84), [0.054, 0.054]);
        c.stroke(Coat::Steel, along(0.89), along(0.85), [0.105, 0.028], 0.55);
        c.stroke(Coat::Steel, along(0.89), along(1.0), [0.105, 0.028], 0.97);
    }
    c.at([0.0; 3], crate::catalogue::items::util::id_quat())
}
