//! Ruined Chapel - the poor parish's landmark: one gable left standing with
//! its empty window against the sky, and a yew that has grown up through the
//! nave and outgrown the walls. In the lantern somebody hung in it burns no
//! honest flame.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, firm, footing, id_quat, jitter, limb, nest, quat_mul, quat_x, quat_y, quat_z, tipped,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::haunts::{candle, ivy, lantern, owl, raven, skull};
use super::stonework::{buttress, finial, pinnacle, sides};
use super::tracery::{Arch, P, Tracery, foil, spun};

/// The nave's floor, the gable's face and its thickness.
const FLOOR: f32 = 0.30;
const FRONT: f32 = -2.05;
const THICK: f32 = 0.55;
/// Where the yew stands.
const YEW: [f32; 2] = [0.85, 0.75];

pub struct RuinedChapel;

impl CatalogueEntry for RuinedChapel {
    fn slug(&self) -> &'static str {
        "ruined_chapel"
    }
    fn name(&self) -> &'static str {
        "Ruined Chapel"
    }
    fn description(&self) -> &'static str {
        "One roofless gable, its empty window against the sky, a yew grown up through the nave; a cold light hangs in it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The gable: its broken outline, the great window, what is left of the
/// window's tracery.
fn gable() -> Generator {
    let mut t = Tracery::new();
    let outline: Vec<P> = vec![
        [-2.75, 0.0],
        [2.75, 0.0],
        [2.75, 3.10],
        [2.52, 3.55],
        [2.30, 3.40],
        [2.12, 4.35],
        [1.92, 4.25],
        [1.70, 5.30],
        [1.45, 5.20],
        [1.18, 6.25],
        [0.90, 6.15],
        [0.62, 6.95],
        [0.36, 6.90],
        [0.10, 7.75],
        [-0.12, 7.75],
        [-2.75, 4.35],
    ];
    let window = Arch {
        half: 1.20,
        spring: 3.20,
        sharp: 1.05,
    };
    t.cut_with(
        Coat::Stone,
        &outline,
        &[window.opening(1.45, 7)],
        [0.0, THICK],
    );
    // What a visitor walks into: the wall under the window and beside it.
    let mid = THICK / 2.0;
    t.solid(Coat::Stone, [5.4, 1.35, THICK - 0.06], [0.0, 0.70, mid]);
    for (x, h) in [(-2.0, 4.6), (1.95, 3.3)] {
        t.solid(Coat::Stone, [1.36, h, THICK - 0.10], [x, h / 2.0, mid]);
    }
    // Mouldings round the window, its sill.
    t.roll(
        Coat::Trim,
        &sides(&window.inset(-0.06).opening(1.48, 7)),
        0.13,
        0.0,
        false,
    );
    t.block(Coat::Trim, [2.8, 0.14, THICK + 0.22], [0.0, 1.42, mid]);
    // Two mullions: one whole, one snapped. The wheel between their arches
    // still holds on by the left.
    let (z, bar) = (mid, [0.11, 0.16]);
    t.block(Coat::Trim, [0.12, 1.80, 0.21], [-0.40, 2.36, z]);
    t.spike(
        Coat::Trim,
        [0.13, 0.85, 0.17],
        [0.40, 1.45, z],
        quat_z(0.02),
        0.30,
    );
    let light = Arch {
        half: 0.40,
        spring: 0.0,
        sharp: 1.05,
    };
    t.bars(
        Coat::Trim,
        &super::tracery::moved(&light.head(4), [-0.80, 3.20]),
        bar,
        z - 0.016,
        false,
    );
    let half: Vec<P> = light.head(4).into_iter().rev().take(6).collect();
    t.bars(
        Coat::Trim,
        &super::tracery::moved(&half, [0.0, 3.20]),
        bar,
        z + 0.016,
        false,
    );
    t.bars(
        Coat::Trim,
        &foil([-0.10, 4.28], 0.47, 5, 3, FRAC_PI_2),
        bar,
        z,
        true,
    );
    t.strut(
        Coat::Trim,
        [-0.52, 4.42, z],
        [-1.02, 4.12, z],
        [0.10, 0.15],
        0.0,
        0.0,
    );
    t.strut(
        Coat::Trim,
        [-0.10, 4.72, z],
        [-0.02, 5.24, z],
        [0.10, 0.15],
        0.0,
        0.0,
    );
    t.strut(
        Coat::Trim,
        [-0.42, 3.95, z],
        [-0.62, 3.70, z],
        [0.10, 0.15],
        0.0,
        0.0,
    );
    // The one coping left, stepping up the whole side to the finial.
    t.strut(
        Coat::Trim,
        [-2.95, 4.28, mid],
        [-0.02, 7.86, mid],
        [0.16, THICK + 0.12],
        0.0,
        0.0,
    );
    t.add(finial(Coat::Trim, 0.75), [-0.02, 7.75, mid], quat_z(0.10));
    // Corner buttresses, one with its pinnacle.
    for (x, h) in [(-2.45, 3.9), (2.45, 2.7)] {
        t.add(buttress(0.52, h, &[0.80, 0.50]), [x, 0.0, 0.0], id_quat());
    }
    t.add(pinnacle(0.46, 2.3), [-2.45, 3.80, -0.10], quat_z(0.05));
    // A course of holes where the porch's rafters sat.
    for x in [-1.2, -0.4, 0.4, 1.2] {
        t.block(Coat::Dark, [0.14, 0.16, 0.05], [x, 1.02, 0.005]);
    }
    t.at([0.0, FLOOR - 0.1, FRONT])
}

/// The nave's two walls and the stump of its altar wall.
fn walls() -> Generator {
    let mut t = Tracery::new();
    let d = 0.46;
    // Left: one window's arch still stands whole. Its local X runs back.
    let mut left = Tracery::new();
    let arch = Arch {
        half: 0.52,
        spring: 1.95,
        sharp: 1.1,
    };
    let outline: Vec<P> = vec![
        [0.0, 0.0],
        [4.1, 0.0],
        [4.1, 0.95],
        [3.7, 1.20],
        [3.4, 1.05],
        [2.95, 1.90],
        [2.62, 2.35],
        [2.35, 3.05],
        [1.95, 3.35],
        [1.50, 3.10],
        [1.05, 3.55],
        [0.60, 3.40],
        [0.0, 3.90],
    ];
    let hole = super::tracery::moved(&arch.opening(1.05, 5), [1.55, 0.0]);
    left.cut_with(Coat::Stone, &outline, &[hole], [0.0, d]);
    let head = super::tracery::moved(&arch.inset(-0.05).head(5), [1.55, 0.0]);
    left.roll(Coat::Trim, &head, 0.10, 0.0, false);
    left.solid(Coat::Stone, [4.0, 0.95, d - 0.06], [2.02, 0.49, d / 2.0]);
    left.solid(Coat::Stone, [0.95, 3.2, d - 0.10], [0.50, 1.62, d / 2.0]);
    t.add(left, [-2.72, 0.0, 2.35], quat_y(FRAC_PI_2));
    // Right: fallen to the sill, and through.
    let mut right = Tracery::new();
    for (outline, foot, w, h) in [
        (
            vec![
                [0.0, 0.0],
                [1.35, 0.0],
                [1.30, 0.70],
                [1.0, 1.15],
                [0.72, 1.05],
                [0.45, 1.85],
                [0.0, 2.45],
            ],
            0.0,
            1.2,
            0.62,
        ),
        (
            vec![
                [2.65, 0.0],
                [4.1, 0.0],
                [4.1, 1.55],
                [3.75, 1.35],
                [3.40, 0.85],
                [2.95, 0.75],
            ],
            2.75,
            1.3,
            0.66,
        ),
    ] {
        right.cut(Coat::Stone, &outline, [0.0, d]);
        right.solid(
            Coat::Stone,
            [w, h, d - 0.06],
            [foot + w / 2.0, h / 2.0 + 0.02, d / 2.0],
        );
    }
    t.add(right, [2.72, 0.0, -1.62], quat_y(-FRAC_PI_2));
    // The altar wall.
    let mut back = Tracery::new();
    let outline: Vec<P> = vec![
        [-2.5, 0.0],
        [2.5, 0.0],
        [2.5, 1.60],
        [2.05, 1.95],
        [1.70, 1.30],
        [0.95, 1.10],
        [0.20, 1.32],
        [-0.60, 0.95],
        [-1.30, 1.25],
        [-1.80, 0.85],
        [-2.5, 1.05],
    ];
    back.cut(Coat::Stone, &outline, [0.0, d]);
    back.solid(Coat::Stone, [4.9, 0.82, d - 0.06], [0.0, 0.43, d / 2.0]);
    t.add(back, [0.0, 0.0, 2.36], quat_y(PI));
    t.at([0.0, FLOOR - 0.1, 0.0])
}

/// A cloud of yew `r` wide: rings of toothed sprays that reach out from its
/// middle, the lower ones hanging.
fn cloud(r: f32) -> Tracery {
    let mut t = Tracery::new();
    let mut spray: Vec<P> = vec![[-0.025, 0.0], [0.025, 0.0]];
    let teeth = [(0.16, 0.30), (0.19, 0.50), (0.15, 0.70), (0.09, 0.88)];
    for (w, y) in teeth {
        spray.extend([[w, y], [w * 0.45, y - 0.02]]);
    }
    spray.push([0.0, 1.06]);
    for (w, y) in teeth.into_iter().rev() {
        spray.extend([[-w * 0.45, y - 0.022], [-w, y + 0.002]]);
    }
    let mut spare = Tracery::new();
    spare.plate(Coat::Yew, &spun(&spray, r, 0.0), 0.0);
    let spare = t.motif(spare);
    let mut nth = 0;
    for (n, y, fall) in [
        (9, -0.10, 0.34),
        (8, 0.02, 0.06),
        (7, 0.16, -0.36),
        (4, 0.26, -0.85),
    ] {
        for k in 0..n {
            nth += 1;
            let round = TAU * (k as f32 + 0.35 * jitter(nth, 41)) / n as f32 + y * 9.0;
            let fall = FRAC_PI_2 + fall + 0.16 * jitter(nth, 42);
            let turn = quat_mul(
                quat_mul(quat_y(round), quat_x(fall)),
                quat_y(0.5 * jitter(nth, 43)),
            );
            t.set(spare, [0.0, y * r, 0.0], turn);
        }
    }
    t.spike(
        Coat::Yew,
        [r * 0.72, r * 0.62, r * 0.72],
        [0.0, -r * 0.16, 0.0],
        id_quat(),
        0.7,
    );
    t
}

/// The yew: a twisted trunk, boughs over the walls, foliage in ragged clouds.
fn yew() -> Vec<Generator> {
    let [x, z] = YEW;
    let bough = |stations: &[[f32; 4]], sides: u32| {
        let stations: Vec<[f32; 4]> = stations
            .iter()
            .map(|&[a, b, c, r]| [x + a, b, z + c, r])
            .collect();
        limb(&stations, [sides, 3], Coat::Bark)
    };
    let mut parts = vec![firm(bough(
        &[
            [0.05, 0.10, 0.02, 0.52],
            [0.0, 0.55, 0.0, 0.34],
            [-0.10, 1.30, 0.06, 0.27],
            [0.02, 2.20, 0.10, 0.24],
            [0.22, 3.10, 0.02, 0.21],
            [0.18, 4.05, -0.08, 0.17],
            [-0.05, 5.00, -0.02, 0.13],
            [-0.12, 5.90, 0.10, 0.08],
            [-0.02, 6.60, 0.12, 0.03],
        ],
        12,
    ))];
    let limbs: [&[[f32; 4]]; 6] = [
        &[
            [0.05, 2.40, 0.08, 0.16],
            [0.75, 2.95, 0.30, 0.12],
            [1.55, 3.35, 0.35, 0.08],
            [2.30, 3.85, 0.20, 0.03],
        ],
        &[
            [0.20, 3.20, 0.0, 0.15],
            [-0.55, 3.75, 0.35, 0.11],
            [-1.35, 4.00, 0.70, 0.075],
            [-2.15, 4.45, 0.75, 0.03],
        ],
        &[
            [0.18, 3.90, -0.08, 0.13],
            [0.70, 4.55, -0.35, 0.09],
            [1.30, 4.90, -0.55, 0.06],
            [1.75, 5.40, -0.50, 0.025],
        ],
        &[
            [0.0, 4.80, -0.02, 0.10],
            [-0.55, 5.20, -0.30, 0.07],
            [-1.05, 5.65, -0.35, 0.025],
        ],
        &[
            [0.10, 2.80, 0.05, 0.13],
            [0.20, 3.20, 0.85, 0.09],
            [0.05, 3.70, 1.50, 0.03],
        ],
        &[
            [-0.06, 1.90, 0.08, 0.10],
            [-0.55, 2.25, -0.10, 0.07],
            [-1.05, 2.42, -0.22, 0.045],
            [-1.45, 2.38, -0.25, 0.02],
        ],
    ];
    for stations in limbs {
        parts.push(bough(stations, 8));
    }
    // Roots that have lifted the flags.
    for (i, a) in [0.4_f32, 1.7, 2.9, 4.2, 5.4].into_iter().enumerate() {
        let (s, c) = a.sin_cos();
        let long = 0.95 + 0.25 * jitter(i, 1);
        parts.push(bough(
            &[
                [0.25 * s, 0.55, 0.25 * c, 0.16],
                [0.50 * s, 0.38, 0.50 * c, 0.12],
                [long * s + 0.08 * c, 0.33, long * c - 0.08 * s, 0.07],
                [(long + 0.4) * s, 0.24, (long + 0.4) * c, 0.03],
            ],
            7,
        ));
    }
    // Needles in ragged clouds over a dark heart, three sizes of them.
    let mut leaves = Tracery::new();
    let clouds = [0.72, 0.95, 1.12].map(|r| (r, leaves.motif(cloud(r))));
    for (i, (dx, y, dz, r)) in [
        (1.85, 3.55, 0.28, 0.95),
        (1.05, 3.30, 0.65, 0.90),
        (-1.65, 4.10, 0.62, 0.95),
        (-0.85, 3.70, 0.55, 0.95),
        (0.05, 3.55, 1.20, 0.90),
        (1.30, 4.70, -0.42, 0.95),
        (0.40, 4.35, -0.10, 1.10),
        (-0.80, 5.05, -0.20, 0.95),
        (0.15, 5.10, 0.35, 1.05),
        (0.10, 5.85, 0.12, 0.90),
        (0.00, 6.50, 0.12, 0.72),
        (0.00, 7.10, 0.12, 0.50),
    ]
    .into_iter()
    .enumerate()
    {
        let near = |r0: &f32| (r0 - r).abs();
        let (_, cloud) = clouds
            .into_iter()
            .min_by(|(a, _), (b, _)| near(a).total_cmp(&near(b)))
            .expect("three sizes");
        let tilt = quat_mul(quat_y(PI * jitter(i, 3)), quat_z(0.16 * jitter(i, 4)));
        leaves.set(cloud, [x + dx, y, z + dz], tilt);
    }
    parts.push(leaves.at([0.0; 3]));
    parts
}

fn build_tree() -> Generator {
    let sole = firm(worn(
        [6.4, 0.80, 5.1],
        0.12,
        [0.0, FLOOR - 0.40, 0.15],
        Coat::Sward,
    ));
    let mut parts = vec![gable(), walls()];
    parts.extend(yew());
    // Flags of the nave, no two level any more.
    for (i, (x, z, w, d)) in [
        (-1.55, -0.75, 1.0, 1.1),
        (-0.45, -0.85, 1.0, 0.9),
        (-1.60, 0.40, 0.9, 1.0),
        (-0.55, 0.15, 0.9, 0.9),
        (-1.45, 1.50, 1.1, 0.9),
        (0.65, -0.95, 0.9, 0.9),
        (1.75, -0.60, 0.9, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let flag = firm(worn(
            [w, 0.12, d],
            0.03,
            [x, FLOOR + 0.02, z],
            Coat::Lichened,
        ));
        let tilt = quat_mul(quat_y(0.1 * jitter(i, 5)), quat_z(0.045 * jitter(i, 6)));
        parts.push(tipped(flag, tilt));
    }
    // The altar, with stubs of candles and a skull that keeps them company.
    parts.push(firm(worn(
        [1.35, 0.72, 0.62],
        0.03,
        [-0.85, FLOOR + 0.34, 1.95],
        Coat::Stone,
    )));
    parts.push(firm(worn(
        [1.55, 0.13, 0.76],
        0.03,
        [-0.85, FLOOR + 0.76, 1.93],
        Coat::Lichened,
    )));
    let top = FLOOR + 0.82;
    for (x, h) in [(-1.40, 0.13), (-1.28, 0.08), (-0.35, 0.16)] {
        parts.extend(candle([x, top, 1.86], h, None));
    }
    parts.extend(skull(
        [-0.80, top, 1.84],
        quat_y(0.25),
        0.95,
        Coat::Bone,
        Coat::Dark,
    ));
    // What fell out of the walls.
    for (i, (x, z, r)) in [
        (2.05, -2.65, 0.34),
        (1.45, -2.50, 0.22),
        (2.62, -0.05, 0.30),
        (2.25, 0.35, 0.24),
        (3.05, 0.55, 0.26),
        (-0.55, 1.05, 0.20),
        (-2.95, 2.30, 0.28),
    ]
    .into_iter()
    .enumerate()
    {
        let size = [r * 1.9, r * 1.25, r * 1.4];
        let block = firm(worn(size, 0.05, [x, FLOOR + r * 0.42, z], Coat::Stone));
        let turn = quat_mul(quat_y(2.0 * jitter(i, 7)), quat_x(0.22 * jitter(i, 8)));
        parts.push(tipped(block, turn));
    }
    let mut fallen = Tracery::new();
    fallen.add(pinnacle(0.40, 2.0), [0.0; 3], id_quat());
    let lying = quat_mul(quat_y(0.55), quat_x(-1.50));
    parts.push(fallen.at_turned([2.35, FLOOR + 0.20, -2.45], lying));
    let climb: [&[P]; 3] = [
        &[
            [1.85, 0.3],
            [2.05, 1.4],
            [1.70, 2.6],
            [1.95, 3.6],
            [1.55, 4.7],
        ],
        &[[2.0, 1.2], [1.45, 1.6], [0.80, 1.45], [0.35, 1.25]],
        &[[1.75, 2.9], [1.45, 3.6], [1.25, 4.5]],
    ];
    parts.push(ivy(&climb, 0.20, 0.24, 5.0).at([0.0, FLOOR, FRONT - 0.012]));
    // The lantern in the yew.
    let [x, z] = YEW;
    let at = [x - 1.05, 1.98, z - 0.22];
    parts.extend(lantern(
        at,
        0.58,
        Coat::Marsh,
        Some(Lamp::Flame { over: 1.7 }),
    ));
    parts.push(limb(
        &[
            [at[0], 2.22, at[2], 0.014],
            [at[0] + 0.02, 2.34, at[2], 0.014],
            [at[0], 2.47, at[2], 0.014],
        ],
        [5, 2],
        Coat::Iron,
    ));
    parts.extend(raven([-1.42, FLOOR + 6.13, FRONT + 0.28], 0.5, 1.3));
    parts.extend(raven([1.80, FLOOR + 4.14, FRONT + 0.26], -0.7, 1.2));
    parts.extend(owl([x + 1.05, 3.24, z + 0.32], -0.2, 0.95));
    let mut chapel = nest(sole, parts);
    attach(&mut chapel, footing(6.3, 5.0, [0.0, 0.15], 7.0));
    attach(
        &mut chapel,
        fx::ground_mist([0.0, 0.3, FRONT - 2.0], 0x60F0_C40E),
    );
    attach(&mut chapel, fx::marsh_light([-1.0, 0.6, -0.4], 0x60F0_C40F));
    chapel
}
