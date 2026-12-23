//! A sail in one bellied sheet.
//!
//! The sheet is half a hollow tube, squashed by its node: its rows run along
//! the foot of the sail, from the luff to the leech, and each row is half an
//! ellipse that stands `belly` out of its chord. A sweep's rings stand square
//! to its path, so the plan of the sail is turned until its foot lies level
//! and whatever lean is left is a shear; both are written as such, and the
//! rows stay straight chords of the plan whatever its corners are.
//!
//! A sail with a peak - a gaff sail, a lug, a sprit sail - is two such
//! sheets that share the row at the throat. The crease between them runs
//! from the throat to the leech, which is where a real one has it.

use bevy::math::{Quat, Vec2, Vec3};

use crate::pds::generator::{Generator, UvMapping};
use crate::pds::swell::{Swell, SwellTerm};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::{Fp, Fp3};

use crate::seeded_defaults::avatar::mood::Mood;

use super::super::common::{prim, sweep, with_cut, with_shape};
use super::{Coat, Grain, Work, device, fp4, stock, thrown};

/// How thick the cloth is drawn, as a share of its belly: the thinnest a
/// hollow sweep may be.
const WALL: f32 = 0.05;

/// The narrowest a sail's head is drawn (m).
const TIP: f32 = 0.024;

/// How far painted figures stand off the cloth, or the two would flicker (m).
const PAINTED: f32 = 0.004;

/// Rings and facets of one sheet.
const RINGS: usize = 4;
const FACETS: u32 = 12;

/// A sail by its corners, each `(z, y)` in the craft's own frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sail {
    tack: Vec2,
    /// The plan turned about the tack until the foot runs level aft: the
    /// clew, the throat and the highest corner in it.
    turn: f32,
    clew: Vec2,
    throat: Vec2,
    top: Vec2,
    peaked: bool,
    belly: f32,
    x: f32,
    side: f32,
}

/// The corners of a [`Sail`]. Without a `peak` the head is a point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Corners {
    pub(crate) tack: [f32; 2],
    pub(crate) clew: [f32; 2],
    pub(crate) head: [f32; 2],
    pub(crate) peak: Option<[f32; 2]>,
}

impl Sail {
    /// A sail set at `x`, bellied by the share `belly` of its half chord out
    /// to `side`.
    pub(crate) fn new(c: Corners, belly: f32, x: f32, side: f32) -> Self {
        let tack = Vec2::from(c.tack);
        let foot = Vec2::from(c.clew) - tack;
        let turn = foot.y.atan2(-foot.x);
        let level = |p: [f32; 2]| {
            let (s, k) = turn.sin_cos();
            let d = Vec2::from(p) - tack;
            Vec2::new(d.x * k - d.y * s, d.x * s + d.y * k)
        };
        let throat = level(c.head);
        Self {
            tack,
            turn,
            clew: level(c.clew),
            throat,
            top: c.peak.map_or(throat, level),
            peaked: c.peak.is_some(),
            belly,
            x,
            side,
        }
    }

    /// The luff's and the leech's place on the row `y` over the foot.
    fn row(&self, y: f32) -> [f32; 2] {
        let luff = if y <= self.throat.y || !self.peaked {
            self.throat.x * y / self.throat.y
        } else {
            let t = (y - self.throat.y) / (self.top.y - self.throat.y);
            self.throat.x + (self.top.x - self.throat.x) * t
        };
        [
            luff,
            self.clew.x + (self.top.x - self.clew.x) * y / self.top.y,
        ]
    }

    /// The point at the share `up` of its height and the share `aft` of its
    /// chord behind the luff, `off` to leeward of the cloth's outer face.
    pub(crate) fn at(&self, up: f32, aft: f32, off: f32) -> Vec3 {
        let y = up * self.top.y;
        let [luff, leech] = self.row(y);
        let z = luff + (leech - luff) * aft;
        let (s, k) = self.turn.sin_cos();
        let out = (1.0 - (1.0 - 2.0 * aft).powi(2)).max(0.0).sqrt();
        Vec3::new(
            self.x + self.side * (self.belly * (luff - leech) * out + off),
            self.tack.y - z * s + y * k,
            self.tack.x + z * k + y * s,
        )
    }

    /// The way the outer face looks there.
    pub(crate) fn normal(&self, up: f32, aft: f32) -> Vec3 {
        let along =
            self.at((up + 0.02).min(1.0), aft, 0.0) - self.at((up - 0.02).max(0.0), aft, 0.0);
        let across =
            self.at(up, (aft + 0.03).min(1.0), 0.0) - self.at(up, (aft - 0.03).max(0.0), 0.0);
        let n = along.cross(across).normalize_or(Vec3::X);
        n * (n.x * self.side).signum()
    }

    /// How thick the cloth is drawn at the share `up` of its height, where it
    /// is thickest.
    pub(crate) fn wall(&self, up: f32) -> f32 {
        let [luff, leech] = self.row(up * self.top.y);
        WALL * self.belly * (luff - leech)
    }

    /// The share of the height the throat stands at: 1 without a peak.
    pub(crate) fn throat(&self) -> f32 {
        self.throat.y / self.top.y
    }

    /// The height of the head over the foot (m).
    pub(crate) fn height(&self) -> f32 {
        self.top.y
    }

    /// The length of the row at the share `up` of the height (m).
    pub(crate) fn chord(&self, up: f32) -> f32 {
        let [luff, leech] = self.row(up * self.top.y);
        luff - leech
    }

    /// The cloth itself, with its seams along the foot (`turn` 0) or up the
    /// leech (90), some eleven to the metre.
    pub(crate) fn sheets(&self, cloth: &SovereignMaterialSettings, turn: f32) -> Vec<Generator> {
        let cloth = Grain::Cloth.over(cloth.clone(), 4.4, turn);
        let mut runs = vec![[0.0, self.throat.y]];
        if self.peaked {
            runs.push([self.throat.y, self.top.y]);
        }
        let last = runs.len() - 1;
        let one = |(i, [low, high]): (usize, [f32; 2])| {
            let ([a, b], [c, d]) = (self.row(low), self.row(high));
            let lean = ((c + d) - (a + b)) / 2.0 / (high - low);
            // The head is cut off where it is as wide as a rope.
            let end = if i == last {
                high - (high - low) * (TIP / (a - b)).min(0.5)
            } else {
                high
            };
            let path: Vec<([f32; 3], f32)> = (0..=RINGS)
                .map(|k| {
                    let y = low + (end - low) * k as f32 / RINGS as f32;
                    let [luff, leech] = self.row(y);
                    let middle = (luff + leech) / 2.0 - lean * (y - low);
                    ([0.0, y, middle], (luff - leech) / 2.0)
                })
                .collect();
            let cut = if self.side > 0.0 {
                [0.0, 0.5]
            } else {
                [0.5, 1.0]
            };
            let sheet = with_shape(
                with_cut(
                    sweep(&path, FACETS, 2, cloth.clone()),
                    cut,
                    [0.0, 1.0],
                    1.0 - WALL,
                ),
                [0.0; 2],
                [0.0; 3],
                [0.0, lean * (end - low)],
            );
            let mut node = prim(
                sheet,
                [self.x, self.tack.y, self.tack.x],
                fp4(Quat::from_rotation_x(self.turn)),
            );
            node.transform.scale = Fp3([2.0 * self.belly, 1.0, 1.0]);
            thrown(node, UvMapping::PlanarX)
        };
        runs.into_iter().enumerate().map(one).collect()
    }

    /// What is sewn to a sail: the bolt ropes down her edges and along her
    /// foot, and rows of reef points at the shares `reefs` of her height.
    pub(crate) fn roped(&self, rope: f32, reefs: &[f32]) -> Work {
        let mut w = Work::new();
        let edge = |up: f32, aft: f32| self.at(up, aft, -self.wall(up) / 2.0);
        let hemp = stock::HEMP;
        w.line(hemp, &[edge(0.0, 1.0), edge(1.0, 1.0)], rope);
        let luff = if self.peaked {
            vec![edge(0.0, 0.0), edge(self.throat(), 0.0), edge(1.0, 0.0)]
        } else {
            vec![edge(0.0, 0.0), edge(1.0, 0.0)]
        };
        w.line(hemp, &luff, rope);
        // The mesh's own corners, or the rope would swing clear of its chords.
        let foot: Vec<Vec3> = [0, 2, 4, 6, 8, 10, 12]
            .map(|i| {
                edge(
                    0.0,
                    (1.0 - (std::f32::consts::PI * i as f32 / 12.0).cos()) / 2.0,
                )
            })
            .to_vec();
        w.line(hemp, &foot, rope);
        if !reefs.is_empty() {
            // A reef point hangs down both sides of the cloth it is rove
            // through.
            let (long, out) = (13.0 * rope, self.wall(reefs[0]) + 2.0 * rope);
            let mut tie = Work::new();
            tie.line(
                hemp,
                &[
                    Vec3::new(self.side * rope, -long, 0.0),
                    Vec3::ZERO,
                    Vec3::new(-self.side * out, 0.0, 0.0),
                    Vec3::new(-self.side * (out + rope), -long, 0.0),
                ],
                rope * 0.55,
            );
            for up in reefs {
                for i in 0..6 {
                    let aft = 0.10 + 0.16 * i as f32;
                    w.put(&tie, self.at(*up, aft, 0.0), Quat::IDENTITY);
                }
            }
        }
        w
    }

    /// `n` patches of old cloth in `coats`, sewn on where `roll` says: each
    /// call of it answers a share from 0 to 1.
    pub(crate) fn patched(
        &self,
        coats: &[Coat],
        n: usize,
        size: f32,
        mut roll: impl FnMut() -> f32,
    ) -> Work {
        let mut w = Work::new();
        for i in 0..n {
            // Low on the cloth, where it chafes, and clear of whatever is
            // painted amid it; one to each stretch of the chord, or two would
            // lie in one another.
            let up = 0.05 + 0.24 * roll();
            let aft = 0.10 + 0.80 * (i as f32 + 0.25 + 0.5 * roll()) / n as f32;
            let [wide, high] = [0.7 + 0.5 * roll(), 0.6 + 0.5 * roll()].map(|v| v * size);
            // In two halves, for the cloth is hollow; each a hair off the
            // other, or they would lie in one plane where it is flat.
            for (half, thick) in [(-0.25f32, 0.008), (0.25, 0.010)] {
                let aft = aft + half * wide / self.chord(up);
                let out = self.normal(up, aft);
                let along = self.at(up, aft + 0.03, 0.0) - self.at(up, aft - 0.03, 0.0);
                let high_way = out.cross(along);
                w.block_turned(
                    coats[i % coats.len()],
                    [wide * 0.52, high, self.wall(up) + thick],
                    self.at(up, aft, -self.wall(up) / 2.0).to_array(),
                    super::faced(high_way * high_way.y.signum(), out),
                );
            }
        }
        w
    }

    /// `mood`'s figure painted on both sides of the cloth, `half` across,
    /// its middle at the share `up` of the height and `aft` of the chord.
    pub(crate) fn painted(&self, mood: Mood, coat: Coat, half: f32, up: f32, aft: f32) -> Work {
        let mut w = Work::new();
        for face in [1.0f32, -1.0] {
            let on = |[across, high]: [f32; 2]| {
                let up = up + high / self.height();
                // Across is to the right of whoever looks at that face.
                let aft = aft + across * self.side * face / self.chord(up);
                let off = if face > 0.0 {
                    PAINTED
                } else {
                    -self.wall(up) - PAINTED
                };
                (self.at(up, aft, off), self.normal(up, aft) * face)
            };
            let one = device::laid(mood, coat, half, on);
            w.put(&one, Vec3::ZERO, Quat::IDENTITY);
        }
        w
    }
}

/// A headsail's `sheet` filling and slackening on the wind. Only its belly
/// breathes, by a few millimetres on a small boat, so its edges stay on their
/// ropes; not for a sail that has patches or a figure on it, which would
/// not go with it.
pub(crate) fn breathing(mut sheet: Generator) -> Generator {
    sheet.swell = Some(Swell {
        weights: Fp3([1.0, 0.0, 0.0]),
        terms: vec![
            SwellTerm::Wobble {
                amount: Fp(0.07),
                period: Fp(3.7),
            },
            SwellTerm::Wind { amount: Fp(0.03) },
        ],
        ..Default::default()
    });
    sheet
}

/// A square sail, hung athwart by the middle of its head at `head`: `drop`
/// high, half as wide as `half` says at its head and at its foot, and bellied
/// ahead by the share `belly` of its half width.
pub(crate) fn square(
    cloth: &SovereignMaterialSettings,
    head: Vec3,
    half: [f32; 2],
    drop: f32,
    belly: f32,
) -> Generator {
    let cloth = Grain::Cloth.over(cloth.clone(), 4.4, 90.0);
    let sheet = with_cut(
        sweep(
            &[([0.0, -drop, 0.0], half[1]), ([0.0; 3], half[0])],
            FACETS,
            2,
            cloth,
        ),
        [0.0, 0.5],
        [0.0, 1.0],
        1.0 - WALL,
    );
    // Its own +X, the way it bellies, turned to look ahead.
    let ahead = fp4(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2));
    let mut node = prim(sheet, head.to_array(), ahead);
    node.transform.scale = Fp3([2.0 * belly, 1.0, 1.0]);
    thrown(node, UvMapping::PlanarX)
}
