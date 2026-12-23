//! Ruined wall - the AncientClassical *poor* secondary. What is left of a
//! hall: a wall of old blocks stepping down to nothing, half an arch, and in
//! the lee, where rain does not come, a patch of painted plaster, with a
//! dolphin on another behind. A herder has leaned a reed roof on it; the goat
//! looks after the place.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, boss, carried, cushion, firm, footing, id_quat, jitter, limb, nest, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{ivy, jar, poppies};
use super::house::thatch;
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct RuinedWall;

impl CatalogueEntry for RuinedWall {
    fn slug(&self) -> &'static str {
        "ruined_wall"
    }
    fn name(&self) -> &'static str {
        "Ruined Wall"
    }
    fn description(&self) -> &'static str {
        "Old wall with an arch half gone, red paint left in its lee, where a herder keeps a reed roof and a goat."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The wall's two faces.
const LEE: f32 = 0.02;
const THICK: f32 = 0.66;
/// How high a course of blocks is, and where the first one starts.
const COURSE: f32 = 0.42;
const SOLE: f32 = 0.20;

/// Where each course still stands: from -X to +X.
const COURSES: [[f32; 2]; 8] = [
    [-2.25, 2.25],
    [-2.22, 2.05],
    [-2.24, 0.92],
    [-2.20, 0.90],
    [-2.23, 0.92],
    [-2.21, 0.46],
    [-2.05, -0.55],
    [-1.72, -1.05],
];

/// The blocks, no two quite in line.
fn blocks() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (row, [from, to]) in COURSES.into_iter().enumerate() {
        let n = ((to - from) / 1.05).round().max(1.0) as usize;
        let shift = if row % 2 == 0 { 0.0 } else { 0.16 };
        for i in 0..n {
            let long = (to - from) / n as f32;
            let mut a = from + long * i as f32;
            let mut b = a + long;
            if i > 0 {
                a += shift;
            }
            if i + 1 < n {
                b += shift;
            }
            let salt = row * 7 + i;
            // No two courses are flush, before or behind.
            let front = LEE + 0.015 + 0.012 * (row % 3) as f32 + 0.004 * jitter(salt, 2);
            let back =
                LEE + THICK - 0.015 - 0.012 * ((row + 1) % 3) as f32 - 0.004 * jitter(salt, 3);
            parts.push(firm(worn(
                [b - a - 0.012, COURSE + 0.02, back - front],
                0.045,
                [
                    (a + b) / 2.0,
                    SOLE + COURSE * (row as f32 + 0.5),
                    (front + back) / 2.0,
                ],
                [Coat::Stone, Coat::OldMarble][usize::from(salt % 5 == 2)],
            )));
        }
    }
    parts
}

/// Half an arch: five stones out over nothing, sprung from the wall.
fn half_arch() -> Generator {
    let mut ring = Relief::new(1.0);
    let inner = 0.86;
    for i in 0..5 {
        let lean = -1.40 + 0.31 * i as f32;
        let (sin, cos) = lean.sin_cos();
        let mid = inner + 0.21;
        ring = ring.bar(
            [Coat::OldMarble, Coat::FadedRed][i % 2],
            [mid * sin, mid * cos, 0.0],
            [
                0.375,
                0.42 + 0.02 * (i % 2) as f32,
                0.58 + 0.03 * jitter(i, 9),
            ],
            lean,
        );
    }
    ring.at(
        [0.92 + inner, SOLE + 5.0 * COURSE - 0.12, LEE + THICK / 2.0],
        id_quat(),
    )
}

/// The plaster that is left, and what is still to be seen on it: a red
/// field, a blue band, a garland, and a bird.
fn painting() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Three layers, each smaller than the one under it.
    for ([x, y], [wide, high], out, coat) in [
        ([-1.18, 1.30], [1.92, 1.86], 0.030, Coat::CreamWall),
        ([-1.36, 2.18], [1.46, 0.66], 0.026, Coat::CreamWall),
        ([-0.52, 0.86], [1.00, 0.92], 0.024, Coat::CreamWall),
        ([-1.28, 1.20], [1.50, 1.16], 0.050, Coat::RedWall),
        ([-0.70, 0.98], [0.62, 0.62], 0.044, Coat::RedWall),
    ] {
        parts.push(tipped(
            cushion(
                [wide / 2.0, high / 2.0, out],
                [0.32, 0.30],
                [8, 20],
                [x, y, LEE - 0.005],
                coat,
            ),
            quat_z(0.03 * jitter((wide * 100.0) as usize, 4)),
        ));
    }
    let mut paint = Relief::new(1.0)
        .bar(Coat::Blue, [-1.26, 1.93, -0.052], [1.34, 0.15, 0.03], 0.02)
        .bar(
            Coat::Ochre,
            [-1.20, 1.815, -0.052],
            [1.28, 0.035, 0.03],
            0.02,
        );
    for i in 0..5 {
        paint = paint.oval(
            Coat::Ochre,
            [-1.76 + 0.25 * i as f32, 1.925, -0.062],
            [0.052, 0.052],
            0.03,
            0.0,
        );
    }
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let sag = -0.95 * t * (1.0 - t);
        paint = paint.oval(
            [Coat::Laurel, Coat::Cypress][i % 2],
            [-1.80 + 1.10 * t, 1.66 + sag, -0.056],
            [0.055, 0.085],
            0.024,
            1.9 - 1.6 * t,
        );
    }
    // The bird: a body, a tail, a head and a beak.
    paint = paint
        .oval(
            Coat::Cream,
            [-1.25, 1.02, -0.056],
            [0.14, 0.085],
            0.026,
            0.0,
        )
        .oval(Coat::Cream, [-1.42, 0.98, -0.055], [0.05, 0.12], 0.022, 1.2)
        .oval(
            Coat::Cream,
            [-1.13, 1.11, -0.057],
            [0.052, 0.052],
            0.026,
            0.0,
        )
        .oval(
            Coat::Ochre,
            [-1.07, 1.11, -0.056],
            [0.030, 0.016],
            0.022,
            0.0,
        )
        .bar(
            Coat::Ochre,
            [-1.25, 0.80, -0.055],
            [0.62, 0.030, 0.022],
            0.05,
        );
    parts.push(paint.at([0.0, 0.0, LEE], id_quat()));
    parts
}

/// What is left behind: a room once stood on this side too, blue as the sea,
/// and one dolphin still leaps on its wall.
fn sea_room() -> Vec<Generator> {
    let back = LEE + THICK;
    let mut parts = Vec::new();
    for ([x, y], [wide, high], out, coat) in [
        ([-0.96, 1.36], [1.86, 1.50], 0.046, Coat::CreamWall),
        ([-1.40, 2.02], [1.20, 0.74], 0.042, Coat::CreamWall),
        ([-0.98, 1.34], [1.52, 1.10], 0.062, Coat::Blue),
        ([-1.34, 1.78], [0.84, 0.66], 0.057, Coat::Blue),
    ] {
        parts.push(tipped(
            cushion(
                [wide / 2.0, high / 2.0, out],
                [0.32, 0.30],
                [8, 20],
                [x, y, back - 0.012],
                coat,
            ),
            quat_z(0.04 * jitter((wide * 100.0) as usize, 9)),
        ));
    }
    // The dolphin in the turned frame: an arch of three, snout, fins, tail.
    let mut paint = Relief::new(1.0)
        .oval(Coat::Cream, [0.0, 0.10, -0.050], [0.23, 0.105], 0.030, 0.0)
        .oval(
            Coat::Cream,
            [-0.20, 0.03, -0.048],
            [0.16, 0.080],
            0.030,
            0.55,
        )
        .oval(
            Coat::Cream,
            [0.21, 0.02, -0.046],
            [0.17, 0.065],
            0.030,
            -0.70,
        )
        .oval(
            Coat::Cream,
            [-0.36, -0.07, -0.050],
            [0.075, 0.028],
            0.028,
            0.5,
        )
        .oval(
            Coat::Cream,
            [0.03, 0.225, -0.044],
            [0.035, 0.085],
            0.028,
            -0.5,
        )
        .oval(
            Coat::Cream,
            [0.35, -0.12, -0.050],
            [0.045, 0.105],
            0.028,
            0.2,
        )
        .oval(
            Coat::Cream,
            [0.40, -0.06, -0.048],
            [0.105, 0.040],
            0.028,
            0.3,
        )
        .oval(
            Coat::Dark,
            [-0.235, 0.045, -0.056],
            [0.016, 0.016],
            0.030,
            0.0,
        );
    for i in 0..6 {
        // The waves under it.
        let x = -0.50 + 0.20 * i as f32;
        paint = paint.oval(
            Coat::Ochre,
            [
                x,
                -0.30 + 0.02 * (i % 2) as f32,
                -0.048 - 0.002 * (i % 2) as f32,
            ],
            [0.105, 0.026],
            0.028,
            [0.30, -0.30][i % 2],
        );
    }
    parts.push(paint.at([-0.98, 1.44, back], quat_y(PI)));
    // Ivy has found this side as well.
    let vine = ivy(
        &[
            [0.0, 0.06, 0.0],
            [0.10, 0.70, -0.02],
            [-0.06, 1.35, -0.02],
            [0.08, 2.00, -0.02],
        ],
        20,
        11,
    );
    parts.extend(carried(vine, [0.52, 0.10, back - 0.01], quat_y(PI), 1.0));
    parts
}

/// A goat, standing sideways, its head turned to whoever comes.
fn goat() -> Vec<Generator> {
    let coat = Coat::Cream;
    let mut parts = vec![
        limb(
            &[
                [0.36, 0.60, 0.0, 0.050],
                [0.29, 0.56, 0.0, 0.135],
                [0.02, 0.53, 0.0, 0.158],
                [-0.24, 0.56, 0.0, 0.135],
                [-0.34, 0.66, -0.02, 0.095],
                [-0.41, 0.80, -0.05, 0.066],
                [-0.42, 0.88, -0.09, 0.066],
                [-0.41, 0.87, -0.17, 0.052],
                [-0.40, 0.83, -0.245, 0.032],
            ],
            [10, 3],
            coat,
        ),
        // The tail, the beard.
        limb(
            &[[0.36, 0.62, 0.0, 0.030], [0.45, 0.70, 0.0, 0.012]],
            [6, 2],
            Coat::Hair,
        ),
        limb(
            &[[-0.40, 0.82, -0.19, 0.020], [-0.40, 0.70, -0.19, 0.010]],
            [6, 2],
            Coat::Hair,
        ),
        // A dark saddle.
        cushion(
            [0.17, 0.10, 0.150],
            [1.0; 2],
            [7, 14],
            [0.10, 0.62, 0.0],
            Coat::Hair,
        ),
    ];
    for (x, z) in [
        (-0.23, -0.075),
        (-0.20, 0.075),
        (0.25, -0.075),
        (0.28, 0.075),
    ] {
        parts.push(limb(
            &[
                [x, 0.50, z, 0.052],
                [x + 0.012, 0.27, z, 0.027],
                [x, 0.05, z, 0.022],
                [x - 0.006, 0.0, z, 0.028],
            ],
            [7, 3],
            coat,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [-0.41 + e * 0.028, 0.93, -0.08, 0.020],
                [-0.41 + e * 0.060, 1.05, -0.03, 0.016],
                [-0.41 + e * 0.085, 1.10, 0.06, 0.010],
            ],
            [6, 3],
            Coat::Bark,
        ));
        parts.push(limb(
            &[
                [-0.41 + e * 0.055, 0.895, -0.075, 0.018],
                [-0.41 + e * 0.135, 0.865, -0.075, 0.022],
                [-0.41 + e * 0.170, 0.835, -0.080, 0.010],
            ],
            [6, 3],
            coat,
        ));
        parts.push(boss(
            [0.010, 0.011, 0.012],
            [5, 8],
            [-0.41 + e * 0.052, 0.90, -0.130],
            Coat::Black,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let ground = firm(worn(
        [4.85, 0.60, 2.70],
        0.08,
        [0.0, SOLE - 0.28, -0.36],
        Coat::Earth,
    ));
    let mut parts = blocks();
    parts.push(half_arch());
    parts.extend(painting());
    // The other pier of the arch, broken short, and what fell from it.
    for (size, [x, y, z], turn) in [
        ([0.62, 0.40, 0.60], [1.86, 1.12, 0.36], 0.12),
        ([0.52, 0.34, 0.46], [2.02, 0.24, -0.62], 0.7),
        ([0.44, 0.30, 0.38], [1.34, 0.22, 1.12], -0.5),
        ([0.36, 0.24, 0.30], [-1.50, 0.18, 0.98], 0.4),
    ] {
        parts.push(firm(tipped(
            worn(size, 0.05, [x, y, z], Coat::Stone),
            quat_mul(quat_y(turn), quat_z(0.05)),
        )));
    }
    // The lean-to: two posts, a beam, reeds; a mat, a jar, a blanket.
    let out = -1.18;
    for (i, x) in [0.02, 1.70].into_iter().enumerate() {
        let bow = 0.06 * jitter(i, 27);
        parts.push(firm(limb(
            &[
                [x + bow, -0.1, out, 0.060],
                [x - bow, 0.80, out + bow, 0.052],
                [x, 1.62, out + 0.02, 0.046],
            ],
            [7, 3],
            Coat::Bark,
        )));
    }
    parts.push(limb(
        &[
            [-0.28, 1.62, out, 0.044],
            [0.8, 1.66, out + 0.02, 0.050],
            [1.98, 1.61, out, 0.042],
        ],
        [7, 3],
        Coat::Bark,
    ));
    parts.extend(thatch([2.20, 0.13, 1.50], [0.86, 1.88, -0.58], 0.28));
    parts.push(cushion(
        [0.62, 0.035, 0.36],
        [0.4, 0.3],
        [6, 14],
        [0.92, SOLE + 0.05, -0.46],
        Coat::Reed,
    ));
    parts.push(cushion(
        [0.36, 0.075, 0.26],
        [0.6, 0.5],
        [8, 14],
        [1.10, SOLE + 0.12, -0.44],
        Coat::Purple,
    ));
    parts.extend(jar(
        [0.26, SOLE - 0.06, -0.26],
        0.72,
        quat_mul(quat_y(0.6), quat_x(0.14)),
        Coat::Clay,
    ));
    parts.push(slab(
        [0.30, 0.05, 0.24],
        [0.32, SOLE + 0.03, -0.86],
        Coat::Bark,
    ));
    parts.push(boss(
        [0.10, 0.055, 0.09],
        [6, 12],
        [0.32, SOLE + 0.09, -0.86],
        Coat::PaleClay,
    ));
    parts.extend(carried(
        goat(),
        [-1.18, SOLE - 0.005, -0.98],
        quat_y(-0.25),
        1.0,
    ));
    parts.extend(ivy(
        &[
            [-2.02, 0.10, LEE - 0.01],
            [-2.08, 0.80, LEE - 0.03],
            [-1.96, 1.50, LEE - 0.03],
            [-2.04, 2.20, LEE - 0.03],
            [-1.80, 2.80, LEE - 0.03],
            [-1.52, 3.16, LEE - 0.03],
        ],
        30,
        6,
    ));
    parts.extend(sea_room());
    parts.push(poppies([-1.95, SOLE, -1.40], 7, 0.44, 2));
    parts.push(poppies([-0.40, SOLE, -1.52], 7, 0.44, 6));
    parts.push(poppies([2.16, SOLE, 0.10], 7, 0.44, 12));
    parts.push(poppies([0.10, SOLE, 0.88], 7, 0.44, 15));
    let mut wall = nest(ground, bind(parts));
    attach(&mut wall, footing(4.75, 2.6, [0.0, -0.36], 2.6));
    wall
}
