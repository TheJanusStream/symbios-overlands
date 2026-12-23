//! Broken monolith - the Alien-Monolithic *poor* landmark: the
//! [`black_monolith`](super::black_monolith) after its fall. The slab has
//! dropped on its stand and broken along one slant; its head has slid down
//! the break and lies against the stump, the two horns of its round cut in
//! the air. The ball has come down in the dust in two halves. Some of the
//! pool's stones are gone, the claws are snapped, the sign is pale.
//! Nothing on it glows.

use crate::catalogue::items::util::{
    attach, bind, cuboid_tapered, cylinder_tapered, footing_disc, id_quat, nest, prim, quat_mul,
    quat_x, quat_y, quat_z, solid, superellipsoid, wedge,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::black_monolith::{BALL, CLAW, CUT, DEEP, HALF, JOINT, STAND, STONES, TOP, rim_stone};
use super::cuts::{cut_block, dull, faded, half_ball, hollow, hollow_ends, leaves, shaft, stand};
use super::relic::{claw, dead_glass, plain, round, sign, turned};

pub struct BrokenMonolith;

impl CatalogueEntry for BrokenMonolith {
    fn slug(&self) -> &'static str {
        "broken_monolith"
    }
    fn name(&self) -> &'static str {
        "Broken Monolith"
    }
    fn description(&self) -> &'static str {
        "The great slab after its fall: a slanting stump, the hollowed head slid down against it, the ball split in two."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 36.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The slant the slab broke along (rad), and how far up its right edge the
/// break begins.
const SLANT: f32 = 0.663;
const BREAK: f32 = 1.70;
/// The head from its broken end to the middle of its round cut.
const LONG: f32 = 4.6;
/// How much of the head's end is broken rather than cut.
const RAGGED: f32 = 1.25;
/// The dust of the fall.
const DUST: [f32; 3] = [0.27, 0.265, 0.29];

/// What still stands: the slab's foot, each half broken along the slant at
/// its own height.
fn stump() -> Vec<Generator> {
    let leaf = (DEEP - JOINT) * 0.5;
    let rise = 2.0 * HALF * SLANT.tan();
    let mut parts = Vec::new();
    for (out, drop) in [(-1.0, 0.0), (1.0, 0.34)] {
        let z = out * (JOINT + leaf) * 0.5;
        let edge = BREAK - drop;
        parts.push(cut_block(
            [-HALF, TOP - 0.05, z - leaf * 0.5],
            [HALF, edge, z + leaf * 0.5],
            0.012,
            dull(),
        ));
        parts.push(prim(
            solid(wedge([leaf, rise, HALF * 2.0], dull())),
            [0.0, edge + rise * 0.5, z],
            quat_y(std::f32::consts::FRAC_PI_2),
        ));
    }
    parts
}

/// The teeth of the head's broken end, one row for each half: how far across
/// from and to, and how far each runs on toward the break.
const TEETH: [[[f32; 3]; 4]; 2] = [
    [
        [-1.70, -0.95, 0.75],
        [-0.95, 0.10, 0.10],
        [0.10, 1.05, 0.52],
        [1.05, 1.70, 0.24],
    ],
    [
        [-1.70, -0.50, 0.38],
        [-0.50, 0.35, 0.86],
        [0.35, 1.25, 0.05],
        [1.25, 1.70, 0.60],
    ],
];

/// The head, standing on the origin on its broken end.
fn fallen_head() -> Vec<Generator> {
    let leaf = (DEEP - JOINT) * 0.5;
    let mut parts = leaves(
        [-HALF, RAGGED, -DEEP * 0.5],
        [HALF, LONG - hollow_ends(CUT), DEEP * 0.5],
        JOINT,
        0.04,
        &dull(),
    );
    // The sheet the light ran in still holds its halves together.
    let top = LONG - hollow_ends(CUT);
    parts.push(prim(
        cuboid_tapered(
            [HALF * 2.0 - 0.12, top - RAGGED - 0.12, JOINT + 0.01],
            0.0,
            plain([0.045, 0.048, 0.062], 0.6),
        ),
        [0.0, (top + RAGGED) * 0.5, 0.0],
        id_quat(),
    ));
    for (out, teeth) in [-1.0, 1.0].into_iter().zip(TEETH) {
        let z = out * (JOINT + leaf) * 0.5;
        parts.extend(hollow([0.0, LONG, z], CUT, HALF, leaf, 1.0, &dull()));
        for (k, [from, to, y]) in teeth.into_iter().enumerate() {
            let wide = to - from;
            let lean = if k % 2 == 0 { 0.22 } else { -0.22 };
            parts.push(shaft(
                [
                    (from + to) * 0.5 + wide * lean,
                    y,
                    z,
                    wide * 0.42,
                    leaf * 0.45,
                ],
                [(from + to) * 0.5, RAGGED + 0.01, z, wide, leaf],
                0.012,
                dull(),
            ));
        }
    }
    parts
}

/// What lay between the stump and the head: chunks of the slab in the dust,
/// each its middle, its size and its turn.
const CHUNKS: [([f32; 3], [f32; 3], [f32; 3]); 7] = [
    ([4.95, 0.42, -2.05], [1.55, 0.95, 0.55], [0.35, 0.5, 0.12]),
    ([5.75, 0.25, 0.30], [0.95, 0.60, 0.55], [-0.12, 1.3, 0.35]),
    ([3.30, 0.70, -1.95], [0.80, 0.55, 0.50], [0.45, 2.1, -0.10]),
    ([1.70, 0.62, -1.50], [0.62, 0.42, 0.44], [0.10, 0.4, 0.42]),
    ([2.30, 0.70, 1.85], [1.10, 0.62, 0.55], [-0.38, 0.9, 0.08]),
    ([-2.60, 0.60, 1.60], [0.55, 0.40, 0.38], [0.30, 1.9, 0.20]),
    ([6.20, 0.14, -1.30], [0.42, 0.34, 0.36], [0.55, 0.3, 0.42]),
];

/// The dust that has gathered: where, and its half axes.
const DRIFTS: [([f32; 3], [f32; 3]); 4] = [
    ([4.60, 0.02, -0.60], [1.55, 0.44, 1.75]),
    ([-3.85, 0.05, -3.05], [1.35, 0.50, 1.15]),
    ([1.60, 0.40, 1.25], [1.70, 0.30, 0.80]),
    ([-4.55, -0.02, 2.40], [1.30, 0.34, 1.20]),
];

fn build_tree() -> Generator {
    let [line, heart] = faded();
    let mut parts = stump();
    // The head leans on the break it slid down.
    let turn = std::f32::consts::FRAC_PI_2 - SLANT;
    let (sin, cos) = turn.sin_cos();
    let corner = [HALF + (BREAK - TOP + 0.05) / SLANT.tan(), TOP - 0.04];
    let foot = [corner[0] + HALF * cos, corner[1] + HALF * sin, 0.0];
    parts.extend(turned(fallen_head(), quat_z(turn), foot));
    // The stand: a dry pool, the sign with pieces of it missing, the rim
    // with gaps.
    parts.push(prim(
        cylinder_tapered(3.84, 0.05, 48, 0.0, plain([0.045, 0.048, 0.062], 0.7)),
        [0.0, TOP + 0.01, 0.0],
        id_quat(),
    ));
    let pale = sign(3.3, 0.046, line, heart);
    let left = pale.into_iter().enumerate();
    let left = left.filter(|(k, _)| ![1, 6, 9, 13].contains(k));
    parts.extend(turned(
        left.map(|(_, part)| part).collect(),
        id_quat(),
        [0.0, TOP + 0.036, 0.0],
    ));
    for k in (0..STONES).filter(|k| ![0, 1, 6, 11, 14].contains(k)) {
        parts.push(rim_stone(k, dead_glass()));
    }
    // One claw whole, the others snapped at their own heights.
    for (k, kept) in [5, 3, 4, 2].into_iter().enumerate() {
        let mut stations = CLAW[..kept].to_vec();
        if kept < 5 {
            let (out, y, thick) = CLAW[kept - 1];
            stations.push((out + 0.02, y + 0.16, thick * 0.35));
        }
        parts.push(claw(k as f32 / 4.0 + 0.125, &stations, 8, dead_glass()));
    }
    for (at, half) in DRIFTS {
        parts.push(prim(
            solid(superellipsoid(half, 1.0, 1.0, plain(DUST, 0.95))),
            at,
            id_quat(),
        ));
    }
    for (at, [wide, tall, deep], [x, y, z]) in CHUNKS {
        let chunk = shaft(
            [0.0, -tall * 0.5, 0.0, wide, deep],
            [wide * 0.08, tall * 0.5, 0.0, wide * 0.72, deep * 0.86],
            0.05,
            dull(),
        );
        let turn = quat_mul(quat_y(y), quat_mul(quat_x(x), quat_z(z)));
        parts.extend(turned(vec![chunk], turn, at));
    }
    // The ball: one half on its back in the dust, one with its dome up.
    let dead = |up: f32| {
        let cut = prim(
            cylinder_tapered(
                BALL * 0.62,
                0.05,
                40,
                0.0,
                plain([0.045, 0.048, 0.062], 0.6),
            ),
            [0.0; 3],
            id_quat(),
        );
        vec![half_ball(BALL, 0.0, up, dead_glass()), cut]
    };
    parts.extend(turned(
        dead(-1.0),
        quat_mul(quat_x(-0.42), quat_z(-0.20)),
        [-3.85, 0.98, -3.05],
    ));
    parts.extend(turned(
        dead(1.0),
        quat_mul(quat_x(0.16), quat_z(0.30)),
        [-4.55, 0.10, 2.35],
    ));
    for (k, (turn, out)) in [(0.09, 4.9), (0.44, 5.4), (0.60, 4.4), (0.93, 5.0)]
        .into_iter()
        .enumerate()
    {
        let [x, _, z] = round(out, turn, 0.0);
        let size = 0.34 + 0.07 * k as f32;
        let chip = cut_block(
            [-size, -size * 0.35, -size * 0.6],
            [size, size * 0.35, size * 0.6],
            0.05,
            dead_glass(),
        );
        let lie = quat_mul(quat_y(turn * 9.0), quat_z(0.25));
        parts.extend(turned(vec![chip], lie, [x, size * 0.22, z]));
    }
    let mut root = nest(stand(STAND, TOP, dull()), bind(parts));
    attach(&mut root, footing_disc(STAND, 8.0));
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::glows;

    /// The light has gone out of it.
    #[test]
    fn nothing_on_it_glows() {
        assert!(!glows(&BrokenMonolith.build("")));
    }
}
