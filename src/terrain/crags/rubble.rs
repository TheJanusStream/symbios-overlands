//! Broken stone: what has come down from a cliff lies at its foot, and loose
//! stones lie on a slope where the ground's shader paints scree. Angular
//! lumps, each cut out of a ball by a few planes, half sunk where they lie.

use bevy::prelude::*;

use super::land::{Land, scree_at};
use super::mesh::{Corner, Rock};
use crate::config::terrain::crags as cfg;
use crate::terrain::far::{hash, mix, noise, smoothstep};

/// A ball of twenty sides, each round against the clock from outside.
const BALL: [Vec3; 12] = {
    const A: f32 = 0.525_731_1;
    const B: f32 = 0.850_650_8;
    [
        Vec3::new(-A, B, 0.0),
        Vec3::new(A, B, 0.0),
        Vec3::new(-A, -B, 0.0),
        Vec3::new(A, -B, 0.0),
        Vec3::new(0.0, -A, B),
        Vec3::new(0.0, A, B),
        Vec3::new(0.0, -A, -B),
        Vec3::new(0.0, A, -B),
        Vec3::new(B, 0.0, -A),
        Vec3::new(B, 0.0, A),
        Vec3::new(-B, 0.0, -A),
        Vec3::new(-B, 0.0, A),
    ]
};
const SIDES: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// Lay a row of a square's stones: at `places` places from `first` on,
/// `step` metres apart.
pub(super) fn lay_row(land: &Land, first: IVec2, places: usize, step: f32, rock: &mut Rock) {
    for x in first.x..first.x + places as i32 {
        let roll = |k: u32| hash(x, first.y, land.seed ^ (0x700 + k));
        let at = (Vec2::new(x as f32, first.y as f32) + Vec2::new(roll(1), roll(2))) * step;
        if at.abs().max_element() > land.half {
            continue;
        }
        let lies = lies_at(land, at);
        if roll(3) >= lies {
            continue;
        }
        // Most are small; the big ones lie where most of them do.
        let (least, walked, most) = cfg::STONE;
        let largest = if 1.0 - land.normal(at).y > cfg::STEEP_FROM {
            most
        } else {
            walked
        };
        let share = roll(4).powi(3) * smoothstep(0.1, 0.6, lies);
        stone(land, at, mix(least, largest, share), [x, first.y], rock);
    }
}

/// How likely a stone lies at `at`.
fn lies_at(land: &Land, at: Vec2) -> f32 {
    let up = land.normal(at).y;
    // None stays on a wall, and none where somebody built.
    if 1.0 - up > cfg::STEEP_FULL || !land.free(at) {
        return 0.0;
    }
    let here = land.height(at);
    let mut under = 0.0f32;
    for (k, reach) in [(0, 2.2), (1, 5.0), (2, 9.0)] {
        for turn in 0..6 {
            let angle = (turn as f32 + 0.33 * k as f32) * std::f32::consts::TAU / 6.0;
            let p = at + Vec2::from_angle(angle) * reach;
            let over = land.height(p) - here;
            let fell = land.cliff(p) * smoothstep(0.3 * reach, 0.9 * reach, over);
            under = under.max(fell * (1.0 - 0.3 * k as f32));
        }
    }
    let heaps = smoothstep(0.25, 0.7, noise(at / 6.0, land.seed ^ 0x71));
    let fallen = under * mix(0.25, 1.0, heaps);
    fallen.max(0.3 * scree_at(at, up) * land.rocky(at))
}

/// Lay one stone of half width `size` at `at`.
fn stone(land: &Land, at: Vec2, size: f32, of: [i32; 2], rock: &mut Rock) {
    let roll = |k: i32| {
        hash(
            of[0],
            of[1],
            land.seed ^ 0x900 ^ (k as u32).wrapping_mul(0x9E37),
        )
    };
    let up = land.normal(at);
    // Lying on its broad side, turned any way.
    let turn = Quat::from_rotation_arc(Vec3::Y, up.lerp(Vec3::Y, 0.4).normalize())
        * Quat::from_rotation_y(roll(1) * std::f32::consts::TAU)
        * Quat::from_rotation_x((roll(2) - 0.5) * 0.9);
    let shape = Vec3::new(mix(0.8, 1.25, roll(3)), mix(0.45, 0.85, roll(4)), 1.0) * size;
    let middle = Vec3::new(at.x, land.height(at), at.y) + up * shape.y * mix(0.35, 0.85, roll(5));
    // Cut flat on a few sides, where it broke off.
    let cuts: [(Vec3, f32); 5] = std::array::from_fn(|n| {
        let k = 10 + 4 * n as i32;
        let way = Vec3::new(roll(k), roll(k + 1), roll(k + 2)) - 0.5;
        (way.normalize_or(Vec3::Y), mix(0.45, 0.8, roll(k + 3)))
    });
    let corners = BALL.map(|way| {
        let reach = cuts.iter().fold(1.0f32, |reach, (cut, off)| {
            let toward = way.dot(*cut);
            if toward > 0.1 {
                reach.min(off / toward)
            } else {
                reach
            }
        });
        let at = turn * (way * reach * shape) + middle;
        let over = at.y - land.height(at.xz());
        let corner = Corner {
            at,
            paint: [0.0, 0.0, 1.0, 0.0],
            sky: mix(0.45, 1.0, smoothstep(-0.05, 0.9 * size, over)),
            worn: 0.3 * (at - middle).normalize_or_zero(),
        };
        (corner, over)
    });
    let tone = mix(-0.9, 0.7, roll(6));
    for (n, side) in SIDES.into_iter().enumerate() {
        // A side wholly under the ground is not laid.
        if side.iter().any(|&c| corners[c].1 > 0.0) {
            let speck = 0.3 * (roll(40 + n as i32) - 0.5);
            rock.piece(&side.map(|c| corners[c].0), tone + speck);
        }
    }
}
