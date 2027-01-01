//! The skin of rock over a cliff: the ground's own slope, turned into the
//! beds and blocks it is made of.
//!
//! The ground is a field of heights, two metres from point to point: it can
//! be steep, but it cannot have a ledge. So the slope is cut where its beds
//! meet, and each bed moved out of the hill until its face stands upright
//! and its top lies level, as far out as its stone is hard: a ledge with an
//! edge, and a shadow under it. Near the eye the beds are cut once more, by
//! two sets of upright joints that cross each other, and every block between
//! them stands out as far as it likes. Cutting where the rock breaks rather
//! than moving the points of a grid is what makes the edges sharp, however
//! far apart the ground's points lie.
//!
//! Everything is moved outward only. The ground itself is drawn as before,
//! under the skin, and is what one runs into.

use bevy::prelude::*;

use super::Form;
use super::beds::Bed;
use super::land::Land;
use super::mesh::{Corner, Rock};
use crate::config::terrain::crags as cfg;
use crate::terrain::far::{fbm, hash, mix, noise, smoothstep};

/// How wide the cracks along the joints are, a share of a block: most are
/// thin, a few are gullies.
const CRACK: (f32, f32) = (0.035, 0.2);
/// How far a bed stands out where its blocks meet, a share of how far it can.
const BASE: f32 = 0.34;

/// A point of the ground as the skin takes it.
#[derive(Clone, Copy)]
struct Point {
    at: Vec3,
    up: Vec3,
    /// How much of a cliff it is, and its level in the beds.
    cliff: f32,
    level: f32,
    /// Where it lies between the joints of either set, one a block.
    joints: Vec2,
    /// How far it may stand out, a share of how far it would, and how far the
    /// buttress it belongs to does (m).
    room: f32,
    buttress: f32,
}

impl Point {
    fn new(land: &Land, xz: Vec2) -> Self {
        // The land ends where it ends, in the middle of a square or not.
        let xz = xz.clamp(Vec2::splat(-land.half), Vec2::splat(land.half));
        let at = Vec3::new(xz.x, land.height(xz), xz.y);
        let seed = land.seed;
        let turn = hash(3, 9, seed) * std::f32::consts::TAU;
        let (one, other) = (Vec2::from_angle(turn), Vec2::from_angle(turn + 1.75));
        // Taken along the height as well, or a buttress would run down the
        // whole face as a pipe.
        let skewed = (xz + at.y * Vec2::new(0.16, 0.21)) / cfg::BUTTRESS_M;
        // Hardly a joint runs straight, or quite upright.
        let wander = |k: u32| {
            3.4 * noise(skewed * (cfg::BUTTRESS_M / 9.0), seed ^ k)
                + 1.1 * noise(skewed * (cfg::BUTTRESS_M / 3.1), seed ^ k ^ 1)
        };
        let bent = Vec2::new(wander(0x31), wander(0x35));
        let joints = (Vec2::new(xz.dot(one), xz.dot(other)) + bent + at.y * Vec2::new(0.24, -0.17))
            / cfg::BLOCK_M;
        let room = mix(cfg::REACHED, 1.0, land.room(xz));
        Self {
            at,
            up: land.normal(xz),
            cliff: land.cliff(xz),
            level: land.beds.level(at),
            joints,
            room,
            buttress: room * cfg::BUTTRESS_OUT * smoothstep(0.35, 0.7, fbm(skewed, seed ^ 0x34)),
        }
    }

    fn lerp(&self, to: &Self, t: f32) -> Self {
        Self {
            at: self.at.lerp(to.at, t),
            up: self.up.lerp(to.up, t),
            cliff: mix(self.cliff, to.cliff, t),
            level: mix(self.level, to.level, t),
            joints: self.joints.lerp(to.joints, t),
            room: mix(self.room, to.room, t),
            buttress: mix(self.buttress, to.buttress, t),
        }
    }

    /// Where it stands once its bed is moved out of the hill, `out` of the
    /// way it can go.
    fn moved(&self, bed: &Bed, out: f32) -> Vec3 {
        let up = self.up.normalize_or(Vec3::Y);
        let level = Vec2::new(up.x, up.z);
        let steep = (level.length() / up.y.max(0.15)).clamp(0.5, 6.0);
        let away = level.normalize_or_zero();
        let height = bed.top - bed.bottom;
        let run = height / steep;
        let share = bed.share(self.level);
        // Up the face, then back along the ledge to where the next begins.
        let t = if share < cfg::FACE {
            share / cfg::FACE
        } else {
            (1.0 - share) / (1.0 - cfg::FACE)
        };
        let (push, lift) = (t * cfg::FACE * run, t * (1.0 - cfg::FACE) * height);
        // How far that is from the slope, at the ledge's edge.
        let most = cfg::FACE * run * level.length() + (1.0 - cfg::FACE) * height * up.y;
        // A ledge comes and goes along the hill, each by itself.
        let along = self.at.xz() / 17.0 + bed.of as f32 * Vec2::new(7.3, -3.1);
        let left = mix(0.12, 1.0, smoothstep(0.3, 0.58, noise(along, 0x33)));
        let much =
            self.cliff * self.room * bed.out * left * out * (cfg::LEDGE_MOST / most).min(1.0);
        let sunk = mix(-0.12, 0.03, smoothstep(0.0, 0.22, self.cliff));
        self.at
            + Vec3::new(away.x, 0.0, away.y) * (push * much)
            + Vec3::Y * (lift * much)
            + up * (sunk + self.buttress * self.cliff)
    }
}

/// A block between two joints of either set.
#[derive(Clone, Copy)]
struct Block {
    /// Where it lies between them, and how far it stands out beyond the bed.
    lo: Vec2,
    hi: Vec2,
    /// How wide the cracks at its low and its high sides are.
    cracks: [Vec2; 2],
    own: f32,
    /// How much further on one side than on the other.
    askew: Vec2,
}

impl Block {
    /// How far of the way out the block stands at `joints`, and how deep in a
    /// crack that is: 0 at the joint, 1 on the block.
    fn out(&self, joints: Vec2) -> (f32, f32) {
        let wide = (self.hi - self.lo).max(Vec2::splat(1.0e-3));
        let s = ((joints - self.lo) / wide).clamp(Vec2::ZERO, Vec2::ONE);
        let low = (joints - self.lo) / self.cracks[0];
        let high = (self.hi - joints) / self.cracks[1];
        let in_from = low.min(high).clamp(Vec2::ZERO, Vec2::ONE);
        let lean = 1.0 + self.askew.dot(s - 0.5);
        let on = in_from.x * in_from.y;
        (BASE + self.own * on * lean, on)
    }
}

/// Lay a strip of a square's rock: between `points` points from `first` on, `step` metres apart, and those of the next row, cut into blocks near
/// the eye.
pub(super) fn lay_row(
    land: &Land,
    first: IVec2,
    points: usize,
    step: f32,
    form: Form,
    rock: &mut Rock,
) {
    let row = |z: i32| -> Vec<Point> {
        (0..points as i32)
            .map(|x| Point::new(land, (first + IVec2::new(x, z)).as_vec2() * step))
            .collect()
    };
    let (near, far) = (row(0), row(1));
    for (near, far) in near.windows(2).zip(far.windows(2)) {
        if rock.is_too_much() {
            return;
        }
        let (a, b, c, d) = (near[0], near[1], far[0], far[1]);
        cut(land, [a, c, b], form, rock);
        cut(land, [b, c, d], form, rock);
    }
}

/// Cut one triangle of the ground where its beds meet, where their faces end
/// and where their joints run, and lay each piece as its block has it.
fn cut(land: &Land, corners: [Point; 3], form: Form, rock: &mut Rock) {
    let (foot, top) = span(&corners, |p| p.at.y);
    if corners.iter().all(|p| p.cliff <= 0.02) || top - foot > cfg::TALLEST_M {
        return;
    }
    let (low, high) = span(&corners, |p| p.level);
    for bed in land.beds.between(low, high.max(low + 1.0e-3)) {
        let edge = mix(bed.bottom, bed.top, cfg::FACE);
        for (from, to, ledge) in [(bed.bottom, edge, false), (edge, bed.top, true)] {
            if high <= from || low >= to {
                continue;
            }
            let strip = between(&corners, |p| p.level, from, to);
            if strip.len() < 3 {
                continue;
            }
            match form {
                Form::Plain => {
                    lay_piece(land, bed, ledge, &strip, |_| (BASE + 0.5, 1.0), 0.0, rock)
                }
                Form::Near => blocks(land, bed, ledge, &strip, rock),
            }
        }
    }
}

/// Cut a strip of one bed along its joints and lay its blocks.
fn blocks(land: &Land, bed: &Bed, ledge: bool, strip: &[Point], rock: &mut Rock) {
    // Where the `k`th joint of a set runs in this bed: not in line with the
    // next bed's, and no two as far apart.
    let joint = |k: i32, set: i32| k as f32 + 0.5 * hash(k, 2 * bed.of + set, land.seed ^ 0x41);
    let crack = |k: i32, set: i32| {
        let roll = hash(k, 2 * bed.of + set, land.seed ^ 0x45);
        mix(CRACK.0, CRACK.1, roll.powi(2))
    };
    // Some joints never opened: the blocks on either side are one. Never two
    // in a row.
    let shut = |k: i32, set: i32| hash(k, 2 * bed.of + set, land.seed ^ 0x47) < 0.34;
    let open = |k: i32, set: i32| !shut(k, set) || shut(k - 1, set);
    // The blocks of a set the strip lies in, each from one joint to another.
    let cells = |piece: &[Point], set: i32| {
        let (low, high) = span(piece, |p| p.joints[set as usize]);
        (low.floor() as i32 - 2..=high.floor() as i32)
            .filter(move |&k| open(k, set))
            .map(move |k| [k, if open(k + 1, set) { k + 1 } else { k + 2 }])
    };
    let sides = |lo: f32, hi: f32, cracks: [f32; 2]| {
        let (from, to) = (lo + cracks[0], hi - cracks[1]);
        [(lo, from), (from, to), (to, hi)]
    };
    for one in cells(strip, 0) {
        let [lo, hi] = one.map(|k| joint(k, 0));
        let across = one.map(|k| crack(k, 0));
        for (from, to) in sides(lo, hi, across) {
            let column = between(strip, |p| p.joints.x, from, to);
            if column.len() < 3 {
                continue;
            }
            for other in cells(&column, 1) {
                let [near, far] = other.map(|k| joint(k, 1));
                let along = other.map(|k| crack(k, 1));
                let of = land.seed ^ (bed.of as u32).wrapping_mul(0x9E37);
                let roll = |k: u32| hash(one[0], other[0], of ^ k);
                let block = Block {
                    lo: Vec2::new(lo, near),
                    hi: Vec2::new(hi, far),
                    cracks: [0, 1].map(|n| Vec2::new(across[n], along[n])),
                    // Here and there one has fallen out.
                    own: smoothstep(0.15, 1.0, roll(0x42)),
                    askew: Vec2::new(roll(0x43) - 0.5, roll(0x44) - 0.5) * 1.3,
                };
                // Each its own shade, as each broke off at its own time.
                let tone = 0.3 * (roll(0x46) - 0.5);
                let out = |p: &Point| block.out(p.joints);
                for (from, to) in sides(near, far, along) {
                    let piece = between(&column, |p| p.joints.y, from, to);
                    if piece.len() >= 3 {
                        lay_piece(land, bed, ledge, &piece, out, tone, rock);
                    }
                }
            }
        }
    }
}

/// The least and the most of `what` over `points`.
fn span(points: &[Point], what: impl Fn(&Point) -> f32) -> (f32, f32) {
    points.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
        let v = what(p);
        (low.min(v), high.max(v))
    })
}

/// The part of a polygon where `what` lies between two values.
fn between(corners: &[Point], what: impl Fn(&Point) -> f32, from: f32, to: f32) -> Vec<Point> {
    let over = clip(corners, |p| what(p) - from);
    clip(&over, |p| to - what(p))
}

/// The part of a polygon where `inside` is not negative.
fn clip(polygon: &[Point], inside: impl Fn(&Point) -> f32) -> Vec<Point> {
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (i, p) in polygon.iter().enumerate() {
        let next = &polygon[(i + 1) % polygon.len()];
        let (a, b) = (inside(p), inside(next));
        if a >= 0.0 {
            kept.push(*p);
        }
        if (a >= 0.0) != (b >= 0.0) {
            kept.push(p.lerp(next, a / (a - b)));
        }
    }
    kept
}

/// One piece of a face or of a ledge, flat-sided as broken stone is, each
/// corner as far `out` as its block has it, and its stone by `tone` lighter
/// than its bed's.
fn lay_piece(
    land: &Land,
    bed: &Bed,
    ledge: bool,
    piece: &[Point],
    out: impl Fn(&Point) -> (f32, f32),
    tone: f32,
    rock: &mut Rock,
) {
    let corners: Vec<Corner> = piece
        .iter()
        .map(|p| {
            let (out, on) = out(p);
            let at = p.moved(bed, out);
            // How much of the sky it sees: little at the foot of a face,
            // where the ledge below runs in under it, and in a crack.
            let share = bed.share(p.level);
            let seen = if ledge {
                mix(1.0, 0.62, (share - cfg::FACE) / (1.0 - cfg::FACE))
            } else {
                mix(0.5, 1.0, (share / cfg::FACE).sqrt())
            };
            let seen = seen * mix(0.72, 1.0, bed.out) * mix(0.6, 1.0, on);
            // No edge is sharp for long: the light goes round it.
            let back = ((share - cfg::FACE) / (1.0 - cfg::FACE)).clamp(0.0, 1.0);
            let wear = cfg::WORN * noise(p.at.xz() / 1.3 + p.at.y, land.seed ^ 0x52) * p.cliff;
            let worn = if ledge {
                Vec3::new(p.up.x, 0.0, p.up.z).normalize_or_zero() * (wear * (1.0 - back))
            } else {
                Vec3::Y * (0.3 * wear * (share / cfg::FACE).powi(2))
            };
            Corner {
                at,
                paint: paint(land, bed, p, at, ledge),
                sky: mix(1.0, seen, p.cliff),
                worn,
            }
        })
        .collect();
    rock.piece(&corners, 0.7 * bed.tone + tone);
}

/// The layers' shares at `p`, moved to `at`. They add up to how much the rock
/// has of its own there: the rest is what the ground under it is painted in,
/// so it comes out of the hill without a line round it.
fn paint(land: &Land, bed: &Bed, p: &Point, at: Vec3, ledge: bool) -> [f32; 4] {
    let own = smoothstep(0.04, 0.35, p.cliff);
    if !ledge {
        return [0.0, 0.0, own, 0.0];
    }
    // What grows or lies on level ground at this height lies on most ledges
    // too, in patches, which the shader frays.
    let level = land.level_paint(at.y);
    let patch = smoothstep(0.34, 0.66, noise(at.xz() / 2.3, land.seed ^ 0x51));
    // It holds on at the back, and crumbles away with the edge.
    let back = ((bed.share(p.level) - cfg::FACE) / (1.0 - cfg::FACE)).clamp(0.0, 1.0);
    let covered = bed.green * patch * mix(0.05, 0.9, back);
    std::array::from_fn(|i| {
        let stone = if i == 2 { 1.0 } else { 0.0 };
        own * mix(stone, level[i], covered)
    })
}
