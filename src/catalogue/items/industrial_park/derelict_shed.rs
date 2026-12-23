//! Derelict shed - the Industrial-Park landmark of the poor end: the mill
//! thirty years after its last shift. Its oxblood walls stand broken to
//! different heights, a great faded gear still on the back one; over them
//! three bare rusted teeth of the roof draw against the sky, a few ribbed
//! sheets and green panes left on them; and through the middle, taller than
//! the ridge, grow gold birches.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind, cushion, firm, footing, hoop, id_quat, jitter, nest, quat_mul, quat_x, quat_y, quat_z,
    slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, barrel, bars, case, collar, rod, stencil};
use super::ruin::{birch, broken, tuft};

pub struct DerelictShed;

impl CatalogueEntry for DerelictShed {
    fn slug(&self) -> &'static str {
        "derelict_shed"
    }
    fn name(&self) -> &'static str {
        "Derelict Shed"
    }
    fn description(&self) -> &'static str {
        "Broken brick walls under the rusted teeth of a roof, a faded gear, and gold birches grown through it all."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor's top; the frames' eaves and ridges over it.
const FLOOR: f32 = 0.4;
const EAVES: f32 = 5.0;
const RIDGE: f32 = 7.3;
/// The frames: how far along the shed, and the teeth's feet across it.
const FRAMES: [f32; 3] = [-3.4, 0.0, 3.3];
const FEET: [f32; 4] = [-5.7, -1.9, 1.9, 5.7];
/// Where in a tooth its ridge stands: the glass falls steeply from it.
const LEAN: f32 = 0.72;

/// The rusted frames: posts, ties and rafters, purlins between them.
fn frames() -> Vec<Generator> {
    let eaves = FLOOR + EAVES;
    let ridge = FLOOR + RIDGE;
    let mut out = Vec::new();
    let peak = |k: usize| FEET[k] + (FEET[k + 1] - FEET[k]) * LEAN;
    for (f, z) in FRAMES.into_iter().enumerate() {
        for x in FEET {
            // One post has gone, and its end of the frame hangs.
            if f == 0 && x == FEET[2] {
                continue;
            }
            out.push(firm(slab(
                [0.20, EAVES + 0.1, 0.20],
                [x, FLOOR + EAVES / 2.0, z],
                Coat::Rust,
            )));
            out.push(slab([0.42, 0.10, 0.42], [x, FLOOR + 0.05, z], Coat::Rust));
        }
        for k in 0..3 {
            let sag = if f == 0 && k > 0 { 0.32 } else { 0.0 };
            let (a, b) = match k {
                1 => (eaves, eaves - sag),
                2 => (eaves - sag, eaves),
                _ => (eaves, eaves),
            };
            let top = [peak(k), ridge - sag * 0.6, z];
            out.push(rod([FEET[k], a, z], [FEET[k + 1], b, z], 0.075, Coat::Wood));
            out.push(rod([FEET[k], a, z], top, 0.075, Coat::Wood));
            out.push(rod(top, [FEET[k + 1], b, z], 0.075, Coat::Wood));
            let mid = [peak(k), (a + b) / 2.0, z];
            out.push(rod(mid, top, 0.045, Coat::Wood));
            out.push(rod(
                mid,
                [(FEET[k] + peak(k)) / 2.0, (a + ridge) / 2.0, z],
                0.04,
                Coat::Wood,
            ));
        }
    }
    // Purlins from frame to frame; those of the last tooth end in the air.
    let far = FRAMES[2] + 0.35;
    for k in 0..3 {
        let near = [FRAMES[0] - 0.35, FRAMES[0] - 0.35, -0.9][k];
        for t in [0.0, 0.5, 1.0] {
            let x = FEET[k] + (peak(k) - FEET[k]) * t;
            let y = eaves + (ridge - eaves) * t + 0.10;
            out.push(rod([x, y, near + 0.4 * t], [x, y, far], 0.05, Coat::Wood));
        }
    }
    out
}

/// What is left of the roof: ribbed sheets up the long slopes, some slipped,
/// and a few green panes in the steep ones.
fn sheets() -> Vec<Generator> {
    let mut out = Vec::new();
    let (run, rise) = ((FEET[1] - FEET[0]) * LEAN, RIDGE - EAVES);
    let long = (run * run + rise * rise).sqrt();
    let up = rise.atan2(run);
    let kept: [&[(f32, f32, f32)]; 3] = [
        // (along the shed, how far slipped, how askew)
        &[
            (-2.6, 0.0, 0.0),
            (-0.9, 0.0, 0.02),
            (0.8, 0.0, -0.01),
            (2.5, 0.0, 0.0),
        ],
        &[(-0.6, 0.95, 0.16), (1.2, 0.0, 0.0), (2.75, 0.0, 0.02)],
        &[(2.6, 0.35, -0.08)],
    ];
    for (k, row) in kept.into_iter().enumerate() {
        for (i, (z, slip, askew)) in row.iter().enumerate() {
            let mid = 0.5 - slip / long;
            let at = [
                FEET[k] + run * mid,
                FLOOR + EAVES + rise * mid + 0.20 + 0.012 * i as f32,
                *z,
            ];
            let coat = match (k + i) % 3 {
                0 => Coat::RustRibbed(0.22),
                1 => Coat::Ribbed([0.62, 0.60, 0.50], 0.22),
                _ => Coat::RustRibbed(0.22),
            };
            out.push(tipped(
                slab([long + 0.3, 0.05, 1.72], at, coat),
                quat_mul(quat_z(up), quat_y(*askew)),
            ));
        }
    }
    // The steep side: its bars, and the panes that nobody has hit yet.
    let fall = (FEET[1] - FEET[0]) * (1.0 - LEAN);
    let steep = rise.atan2(fall);
    let slope = (rise * rise + fall * fall).sqrt();
    for k in 0..2 {
        let foot = FEET[k + 1];
        let mid = [foot - fall / 2.0 + 0.10, FLOOR + EAVES + rise / 2.0 + 0.04];
        for i in 0..8 {
            let z = -3.2 + 0.92 * i as f32;
            out.push(rod(
                [foot + 0.08, FLOOR + EAVES + 0.05, z],
                [foot - fall + 0.03, FLOOR + RIDGE + 0.08, z],
                0.025,
                Coat::Wood,
            ));
            let left = 0.5 + 0.5 * jitter(i, 31 + k);
            if i < 7 && left > 0.42 {
                let part = slope * (0.35 + 0.6 * left);
                let down = (slope - part) / 2.0 / slope;
                let at = [mid[0] + fall * down, mid[1] - rise * down, z + 0.46];
                out.push(tipped(
                    slab([part, 0.03, 0.88], at, Coat::Pane),
                    quat_z(-steep),
                ));
            }
        }
    }
    out
}

fn build_tree() -> Generator {
    let floor = firm(slab(
        [12.6, FLOOR, 8.6],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Setts,
    ));
    let mut parts = vec![footing(12.5, 8.5, [0.0, 0.0], 9.0)];

    // The walls. The back one has two tall windows and the gear between them;
    // the side walls fall away towards the front, one with a window; and of
    // the front a pier stands.
    let base = FLOOR - 0.02;
    parts.push(broken(
        &[
            [0.03, 0.66],
            [0.085, 0.78],
            [0.12, 0.86],
            [0.18, 0.91],
            [0.28, 0.96],
            [0.50, 1.0],
            [0.55, 0.96],
            [0.60, 0.92],
            [0.87, 1.0],
            [0.95, 0.97],
            [1.0, 0.86],
        ],
        &[[0.1358, 0.27, 0.24, 0.82], [0.73, 0.8642, 0.24, 0.82]],
        [12.52, 5.9, 0.4],
        [-6.26, base, 3.72],
        0.0,
    ));
    parts.push(broken(
        &[
            [0.18, 0.96],
            [0.65, 1.0],
            [0.71, 0.88],
            [0.77, 0.76],
            [0.83, 0.70],
            [0.88, 0.59],
            [0.94, 0.48],
            [1.0, 0.35],
        ],
        &[[0.32, 0.62, 0.30, 0.88]],
        [7.4, 4.9, 0.4],
        [5.86, base, 3.72],
        FRAC_PI_2,
    ));
    parts.push(broken(
        &[
            [0.10, 0.12],
            [0.17, 0.17],
            [0.28, 0.24],
            [0.38, 0.22],
            [0.46, 0.33],
            [0.55, 0.40],
            [0.65, 0.52],
            [0.74, 0.58],
            [0.80, 0.72],
            [0.88, 0.80],
            [0.94, 0.90],
            [1.0, 0.94],
        ],
        &[],
        [7.4, 5.2, 0.4],
        [-5.86, base, -3.68],
        -FRAC_PI_2,
    ));
    parts.push(broken(
        &[
            [0.18, 0.97],
            [0.42, 0.93],
            [0.70, 1.0],
            [0.85, 0.80],
            [1.0, 0.62],
        ],
        &[],
        [1.5, 3.4, 0.42],
        [4.5, base, -4.1],
        0.0,
    ));
    parts.push(slab(
        [12.48, 0.24, 0.46],
        [0.0, FLOOR + 1.10, 3.92],
        Coat::Stone,
    ));
    parts.push(stencil(
        Picture::Gear,
        Coat::Stone,
        3.3,
        [0.05, FLOOR + 3.2, 3.705],
        id_quat(),
    ));
    parts.push(stencil(
        Picture::Flame,
        Coat::Stone,
        3.0,
        [0.0, FLOOR + 3.2, 4.135],
        quat_y(PI),
    ));
    // Bars and a few panes in the back windows.
    for (k, x) in [-3.72, 3.72].into_iter().enumerate() {
        for i in 0..3 {
            let at = x - 0.42 + 0.42 * i as f32;
            parts.push(rod(
                [at, FLOOR + 1.4, 3.92],
                [at, FLOOR + 4.85, 3.92],
                0.028,
                Coat::Wood,
            ));
        }
        for i in 0..5 {
            let y = FLOOR + 1.75 + 0.62 * i as f32;
            parts.push(rod(
                [x - 0.86, y, 3.92],
                [x + 0.86, y, 3.92],
                0.028,
                Coat::Wood,
            ));
            for j in 0..4 {
                if jitter(i * 4 + j, 13 + k) > 0.05 {
                    let at = [x - 0.63 + 0.42 * j as f32, y - 0.31, 3.92];
                    parts.push(slab([0.40, 0.60, 0.03], at, Coat::Pane));
                }
            }
        }
    }

    parts.extend(frames());
    parts.extend(sheets());

    // On the floor: sheets that have come down, the last machine's wheel
    // against a post, rubble, a puddle, the rails of a truck.
    let down = |at: [f32; 3], yaw: f32, tip: f32| {
        firm(tipped(
            slab([3.0, 0.05, 1.7], at, Coat::RustRibbed(0.22)),
            quat_mul(quat_y(yaw), quat_z(tip)),
        ))
    };
    parts.push(down([2.9, FLOOR + 0.55, -2.4], 0.35, 0.36));
    parts.push(down([3.6, FLOOR + 0.10, -1.0], -0.5, 0.02));
    let hub = [-3.9, FLOOR + 1.05, -2.6];
    let lean = quat_mul(quat_y(0.35), quat_x(FRAC_PI_2 - 0.22));
    parts.push(firm(tipped(
        hoop([1.0, 0.12], [8, 28], hub, Coat::Rust),
        lean,
    )));
    let axle = [-0.33, 0.20, -0.92];
    parts.push(collar(hub, axle, [0.20, 0.36], Coat::Rust));
    for i in 0..3 {
        let a = PI * i as f32 / 3.0;
        let reach = |s: f32| {
            let p = [s * a.cos(), 0.0, s * a.sin()];
            let q = crate::catalogue::items::util::turned(lean, p);
            crate::catalogue::items::util::plus(hub, q)
        };
        parts.push(rod(reach(-0.95), reach(0.95), 0.055, Coat::Rust));
    }
    parts.push(cushion(
        [1.5, 0.012, 0.8],
        [1.0, 1.0],
        [4, 22],
        [-1.7, FLOOR + 0.004, -3.0],
        Coat::Pane,
    ));
    parts.extend(bars([4.3, FLOOR, 1.9], 1.9, 0.12, 3, Coat::Rust));
    parts.extend(case([0.9, 0.7, 0.8], [-4.9, FLOOR, 2.6], 0.5));
    parts.push(firm(barrel([-3.9, FLOOR, 2.9], Coat::Rust)));
    for i in 0..11 {
        let at = [
            -5.6 + 1.06 * i as f32 + 0.3 * jitter(i, 3),
            FLOOR + 0.07,
            -3.85 + 0.35 * jitter(i, 4),
        ];
        let turn = quat_mul(quat_y(1.6 * jitter(i, 5)), quat_x(0.4 * jitter(i, 8)));
        let long = 0.34 + 0.12 * jitter(i, 6);
        parts.push(tipped(slab([long, 0.18, 0.22], at, Coat::Red), turn));
    }

    // What has moved in: one tree through the open tooth, over the ridge.
    parts.extend(birch([3.55, FLOOR - 0.05, 0.75], 9.4, 5));
    parts.extend(birch([1.0, FLOOR - 0.05, 2.0], 5.0, 12));
    parts.extend(birch([-5.0, FLOOR - 0.05, -3.4], 4.2, 23));
    for i in 0..14 {
        let along = -5.4 + 0.83 * i as f32;
        let across = if i % 2 == 0 { -3.4 } else { 3.3 };
        let at = [along, FLOOR, across + 0.35 * jitter(i, 14)];
        parts.push(tuft(at, 0.48 + 0.16 * jitter(i, 15), i));
    }
    nest(floor, bind(parts))
}
