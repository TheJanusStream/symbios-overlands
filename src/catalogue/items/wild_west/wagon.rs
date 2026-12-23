//! Wagon - a Wild West prop. A prairie schooner at rest: a bowed bed of
//! lapped strakes that rises to both ends, dished wheels, and a canvas drawn
//! over its bows and puckered shut like a purse.
//!
//! It lies along X with its tongue to +X and shows its side to the front
//! (-Z).

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    bind, carried, drum, firm, hoop, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    slab, thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::joinery::{Wheel, cask, crate_box, rod, rods, sack};
use super::signs::cutout;

pub struct Wagon;

impl CatalogueEntry for Wagon {
    fn slug(&self) -> &'static str {
        "wagon"
    }
    fn name(&self) -> &'static str {
        "Wagon"
    }
    fn description(&self) -> &'static str {
        "Prairie schooner at rest: a bowed painted bed on dished wheels under a puckered canvas."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half the bed's length at its floor, its floor's height, and half its
/// width there.
const HALF: f32 = 1.50;
const FLOOR: f32 = 0.92;
const WIDE: f32 = 0.48;
/// The canvas' axis and its half width over a bow.
const AXIS: f32 = 1.90;
const ROUND: f32 = 0.74;
/// The wheels: where they stand on X, and their half width.
const WHEELS: [(f32, f32); 2] = [(1.02, 0.52), (-1.02, 0.66)];
const TRACK: f32 = 0.86;

/// How much the bed has risen at `x`.
fn sheer(x: f32) -> f32 {
    0.17 * (x / HALF).powi(2)
}

/// The bed's two sides and its ends: four lapped strakes, the uppermost in
/// the second paint, each in five lengths that follow the sheer.
fn bed() -> Vec<Generator> {
    const LENGTHS: usize = 6;
    const LEAN: f32 = 0.30;
    let mut parts = Vec::new();
    for row in 0..4 {
        let coat = if row == 3 {
            Coat::Mustard
        } else {
            Coat::Turquoise
        };
        let long = HALF + 0.05 + 0.05 * row as f32;
        let up = 0.03 + 0.155 * row as f32;
        let out = WIDE + 0.03 + 0.047 * row as f32 + if row == 3 { 0.012 } else { 0.0 };
        for e in [-1.0, 1.0] {
            for i in 0..LENGTHS {
                let [a, b] = [i, i + 1].map(|k| long * (2.0 * k as f32 / LENGTHS as f32 - 1.0));
                let rise = sheer(b) - sheer(a);
                let at = [
                    (a + b) / 2.0,
                    FLOOR + up + (sheer(a) + sheer(b)) / 2.0,
                    e * out,
                ];
                parts.push(tipped(
                    slab([(b - a).hypot(rise) + 0.012, 0.158, 0.030], at, coat),
                    quat_mul(quat_z(rise.atan2(b - a)), quat_x(e * LEAN)),
                ));
            }
            parts.push(tipped(
                slab(
                    [0.030, 0.158, 2.0 * out],
                    [e * (long + 0.005), FLOOR + up + sheer(long), 0.0],
                    coat,
                ),
                quat_z(-e * 0.32),
            ));
        }
    }
    // Stakes that hold the strakes, and the rubbing rail over them.
    for e in [-1.0, 1.0] {
        for x in [-1.25, -0.62, 0.0, 0.62, 1.25] {
            let foot = [x, FLOOR - 0.10 + sheer(x), e * (WIDE + 0.03)];
            parts.push(rod(
                foot,
                plus(foot, [0.0, 0.76, e * 0.235]),
                [0.030, 0.024],
                Coat::Oxblood,
            ));
        }
    }
    parts
}

/// The canvas: a barrel along X that sags between its bows and is drawn
/// together at both ends.
fn canvas() -> Vec<Generator> {
    let mut outline = Vec::new();
    let end = 1.86;
    // Sixteen stations at most.
    outline.push((0.40, -end + 0.05));
    outline.push((0.62, -end));
    const BOWS: [f32; 6] = [-1.62, -0.98, -0.33, 0.33, 0.98, 1.62];
    for (i, x) in BOWS.into_iter().enumerate() {
        let more = 0.035 * (x / 1.62).powi(2);
        outline.push((ROUND + more, x));
        if let Some(next) = BOWS.get(i + 1) {
            let middle = (x + next) / 2.0;
            outline.push((ROUND - 0.028 + 0.035 * (middle / 1.62).powi(2), middle));
        }
    }
    outline.push((0.62, end));
    outline.push((0.40, end - 0.05));
    let along = quat_z(-FRAC_PI_2);
    let mut parts = vec![firm(tipped(
        thrown(&outline, 30, [0.0, AXIS, 0.0], Coat::Canvas),
        along,
    ))];
    // What is dark within, behind the puckered ends.
    parts.push(tipped(
        drum(0.42, 3.30, 16, [0.0, AXIS, 0.0], Coat::Dark),
        along,
    ));
    for x in BOWS {
        let more = 0.035 * (x / 1.62).powi(2);
        parts.push(tipped(
            hoop(
                [ROUND + more - 0.004, 0.016],
                [6, 28],
                [x, AXIS, 0.0],
                Coat::Cream,
            ),
            along,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            hoop(
                [0.335, 0.018],
                [6, 20],
                [e * (end - 0.09), AXIS, 0.0],
                Coat::Rope,
            ),
            along,
        ));
    }
    // A patch of sacking, sewn on with red thread.
    let patch = [[-0.17, -0.12], [0.15, -0.14], [0.17, 0.12], [-0.15, 0.13]];
    let turn = quat_x(0.62);
    let mut sewn = vec![cutout(&patch, [0.0, 0.0, -ROUND - 0.012], Coat::Burlap)];
    for i in 0..4 {
        let [from, to] = [patch[i], patch[(i + 1) % 4]];
        let along = (to[1] - from[1]).atan2(to[0] - from[0]);
        for k in 0..4 {
            let t = (k as f32 + 0.5) / 4.0;
            sewn.push(tipped(
                slab(
                    [0.014, 0.055, 0.016],
                    [
                        from[0] + (to[0] - from[0]) * t,
                        from[1] + (to[1] - from[1]) * t,
                        -ROUND - 0.016,
                    ],
                    Coat::RedCloth,
                ),
                quat_z(along),
            ));
        }
    }
    parts.extend(carried(sewn, [0.66, AXIS, 0.0], turn, 1.0));
    parts
}

/// Axles, bolsters, the reach between them, and the tongue let down.
fn gear() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (x, r) in WHEELS {
        parts.push(tipped(
            drum(0.042, 2.0 * TRACK + 0.10, 10, [x, r, 0.0], Coat::Iron),
            quat_x(FRAC_PI_2),
        ));
        parts.push(slab([0.16, 0.14, 1.30], [x, r + 0.08, 0.0], Coat::Oxblood));
        let bolster = FLOOR - 0.10 - (r + 0.15);
        parts.push(slab(
            [0.13, bolster + 0.08, 1.02],
            [x, r + 0.15 + bolster / 2.0, 0.0],
            Coat::Raw,
        ));
        for (z, turn) in [(-TRACK, 0.0), (TRACK, PI)] {
            let wheel = Wheel {
                radius: r,
                spokes: if r > 0.6 { 14 } else { 12 },
                dish: 0.055,
                wood: Coat::Oxblood,
                hub: Coat::Mustard,
            };
            parts.extend(carried(wheel.of(), [x, r, z], quat_y(turn), 1.0));
        }
    }
    parts.push(rod(
        [-1.02, 0.70, 0.0],
        [1.10, 0.60, 0.0],
        [0.045; 2],
        Coat::Raw,
    ));
    parts.push(limb(
        &[
            [1.00, 0.58, 0.0, 0.055],
            [1.80, 0.50, 0.0, 0.048],
            [2.90, 0.16, 0.0, 0.038],
            [3.02, 0.14, 0.0, 0.045],
        ],
        [8, 3],
        Coat::Raw,
    ));
    parts.push(slab([0.07, 0.07, 1.10], [1.86, 0.53, 0.0], Coat::Walnut));
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.055, 0.06, 0.44],
            [2.02, 0.49, e * 0.36],
            Coat::Walnut,
        ));
        parts.push(rod(
            [1.88, 0.53, e * 0.36],
            [2.02, 0.49, e * 0.36],
            [0.014; 2],
            Coat::Iron,
        ));
    }
    parts
}

/// What hangs on the outside: a water cask on its step, a tool chest at the
/// tail, a kettle under the axle, a shovel along the side.
fn outfit() -> Vec<Generator> {
    let mut parts = vec![
        slab([0.46, 0.05, 0.36], [0.0, 0.66, -0.68], Coat::Raw),
        rod(
            [0.16, 0.64, -0.82],
            [0.16, 0.92, -0.52],
            [0.018; 2],
            Coat::Iron,
        ),
        rod(
            [-0.16, 0.64, -0.82],
            [-0.16, 0.92, -0.52],
            [0.018; 2],
            Coat::Iron,
        ),
        slab(
            [0.34, 0.30, 0.86],
            [-1.86, FLOOR + 0.06, 0.0],
            Coat::Oxblood,
        ),
        tipped(
            slab(
                [0.42, 0.04, 0.92],
                [-1.87, FLOOR + 0.23, 0.0],
                Coat::Mustard,
            ),
            quat_z(0.16),
        ),
        drum(0.13, 0.19, 14, [-0.52, 0.34, 0.12], Coat::Iron),
        drum(0.145, 0.025, 14, [-0.52, 0.44, 0.12], Coat::Iron),
        rod(
            [-0.52, 0.44, 0.12],
            [-0.52, 0.72, 0.0],
            [0.010; 2],
            Coat::Iron,
        ),
    ];
    parts.extend(carried(
        cask(0.185, 0.50, Coat::Raw, Coat::Silver),
        [0.0, 0.685, -0.68],
        id_quat(),
        1.0,
    ));
    // The other side carries a spade, and a sack and a crate stand below it.
    parts.push(rod(
        [-0.55, 1.13, 0.645],
        [0.42, 1.16, 0.645],
        [0.018; 2],
        Coat::Raw,
    ));
    parts.push(slab([0.26, 0.19, 0.02], [0.53, 1.165, 0.645], Coat::Steel));
    parts.extend(carried(
        crate_box([0.50, 0.38, 0.40]),
        [0.10, 0.0, 0.98],
        quat_y(0.3),
        1.0,
    ));
    parts.extend(carried(
        sack(0.19, 0.50),
        [-0.34, 0.0, 1.02],
        quat_y(-0.4),
        1.0,
    ));
    parts.extend(rods(
        &[
            [1.62, 1.70, -0.30, 0.012],
            [1.80, 1.20, -0.33, 0.012],
            [1.84, 0.95, -0.24, 0.012],
        ],
        Coat::Rope,
    ));
    parts
}

fn build_tree() -> Generator {
    let floor = firm(slab(
        [2.0 * HALF, 0.42, 2.0 * WIDE],
        [0.0, FLOOR + 0.11, 0.0],
        Coat::Walnut,
    ));
    let mut parts = bed();
    parts.extend(canvas());
    parts.extend(gear());
    parts.extend(outfit());
    nest(floor, bind(parts))
}
