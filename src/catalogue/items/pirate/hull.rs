//! Hulls (#972): flat planks bent round a boat's lines, each lapped over the
//! one below. The longboat, the sloop on the slip and the boats of the gate
//! are this hull the right way up; turned over, its keel for a ridge, it
//! roofs the town. She is painted from any theme's palette.
//!
//! A hull lies along X, her stem toward +X and her transom toward -X, her
//! keel's lowest line on y = 0. Turned over she stands on her gunwales on
//! y = 0. Her sums are libm's, for a boat moored at a seeded world's jetty
//! is in a record every peer derives (#1132).

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::util::{battered, firm, limb, plus, quat_x, slab, spine};
use crate::pds::{Fp3, Fp4, Generator};

use crate::catalogue::items::steampunk::wrought::Finish;

/// A hull's lines.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Hull {
    /// How far the stem's head and the transom stand from amidships.
    pub fore: f32,
    pub aft: f32,
    /// Half her beam, and her depth from keel to gunwale, amidships.
    pub beam: f32,
    pub depth: f32,
    /// How much the gunwale has risen at the stem and at the transom.
    pub sheer: [f32; 2],
    /// How much the keel has.
    pub rocker: [f32; 2],
    /// How far the stem's foot stands back from its head, a share of `fore`.
    pub rake: f32,
    /// The transom's width as a share of the beam; next to nothing for a
    /// boat sharp at both ends.
    pub transom: f32,
    /// The turn from the keel to the gunwale: past a quarter turn her sides
    /// lean in again over the widest line.
    pub bilge: f32,
    pub strakes: usize,
    /// Turned over.
    pub over: bool,
}

/// A plank's thickness as a share of its width.
const THIN: f32 = 0.16;

fn power(of: f32, to: f32) -> f32 {
    libm::powf(of.max(0.0), to)
}

impl Hull {
    /// Half the beam at the share `t` of the way to the stem (to 1) or the
    /// transom (to -1).
    fn plan(&self, t: f32, up: f32) -> f32 {
        if t >= 0.0 {
            self.beam * power(1.0 - power(t, 2.3), 0.80)
        } else {
            // The run: she narrows aft below, less above.
            let below = 0.55 * power(1.0 - up, 1.5);
            self.beam * (1.0 - (1.0 - self.transom + below * self.transom) * power(-t, 2.2))
        }
    }

    pub fn keel(&self, t: f32) -> f32 {
        self.rocker[(t < 0.0) as usize] * power(t.abs(), 3.4)
    }

    /// How high the gunwale lies.
    pub fn rail(&self, t: f32) -> f32 {
        self.depth + self.sheer[(t < 0.0) as usize] * power(t.abs(), 2.4)
    }

    /// A point of the skin at the share `t` of her length, `up` its share of
    /// the girth from keel to gunwale, on the side `e`.
    pub fn skin(&self, t: f32, up: f32, e: f32) -> [f32; 3] {
        let turn = up * self.bilge;
        let widest = libm::sinf(self.bilge.min(FRAC_PI_2));
        let high = (1.0 - libm::cosf(turn)) / (1.0 - libm::cosf(self.bilge));
        let y = self.keel(t) + (self.rail(t) - self.keel(t)) * high;
        let z = self.plan(t, up) * libm::sinf(turn) / widest;
        let x = if t >= 0.0 {
            t * self.fore * (1.0 - self.rake * power(1.0 - up, 1.4))
        } else {
            t * self.aft
        };
        self.placed([x, y, e * z])
    }

    /// A point of her own frame, turned over if she is.
    fn placed(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [x, if self.over { self.depth - y } else { y }, z]
    }

    /// The shares of her length her planks are laid through: closer
    /// together forward, where the lines turn.
    fn ways(&self) -> Vec<f32> {
        const AFT: [f32; 4] = [-1.0, -0.70, -0.38, 0.0];
        const FORE: [f32; 6] = [0.32, 0.58, 0.76, 0.88, 0.96, 1.0];
        AFT.into_iter().chain(FORE).collect()
    }

    /// One plank along the skin at the share `up` of its girth, `wide`
    /// across: a round limb pressed flat against her side.
    pub fn plank<C: Finish>(
        &self,
        up: f32,
        e: f32,
        [wide, thick]: [f32; 2],
        [from, to]: [f32; 2],
        coat: C,
    ) -> Generator {
        // Which way the skin runs across the plank, amidships.
        let step = 0.03;
        let [low, high] = [up - step, up + step].map(|up| self.skin(0.0, up, e));
        let turn = libm::atan2f(low[1] - high[1], high[2] - low[2]);
        let (s, c) = (libm::sinf(turn), libm::cosf(turn));
        let flat = thick / wide;
        let mut points: Vec<([f32; 3], f32)> = Vec::new();
        let mut ways: Vec<f32> = self.ways();
        ways.retain(|t| *t > from && *t < to);
        ways.insert(0, from);
        ways.push(to);
        for t in ways {
            let [x, y, z] = self.skin(t, up, e);
            // Into the plank's own frame: Z across it, Y out of the skin.
            let at = [x, (y * c + z * s) / flat, z * c - y * s];
            let slim = 1.0 - 0.42 * power(t.max(0.0), 3.0) - 0.15 * power(-t, 3.0);
            points.push((at, (wide * slim).max(0.01)));
        }
        let mut part = limb(&[[0.0; 4], [1.0; 4]], [8, 2], coat);
        part.kind = spine(&points, 8, 2, coat.into());
        part.transform.rotation = quat_x(turn);
        part.transform.scale = Fp3([1.0, flat, 1.0]);
        part
    }

    /// Every plank of both sides, `coats` from the keel up: each takes its
    /// share of the strakes in the order given.
    pub fn planks<C: Finish>(&self, coats: &[C], ends: [f32; 2]) -> Vec<Generator> {
        let girth = 0.5 * self.bilge * (self.beam + self.depth);
        let step = 1.0 / self.strakes as f32;
        let wide = girth * step * 0.66;
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            for k in 0..self.strakes {
                let coat = coats[k * coats.len() / self.strakes];
                let up = (k as f32 + 0.55) * step;
                parts.push(self.plank(up, e, [wide, wide * THIN], ends, coat));
            }
        }
        parts
    }

    /// A round timber along the skin on both sides: a wale, a gunwale.
    pub fn wale<C: Finish>(&self, up: f32, thick: f32, ends: [f32; 2], coat: C) -> Vec<Generator> {
        [-1.0, 1.0]
            .into_iter()
            .map(|e| {
                let mut ways = self.ways();
                ways.retain(|t| *t > ends[0] && *t < ends[1]);
                ways.insert(0, ends[0]);
                ways.push(ends[1]);
                let run: Vec<[f32; 4]> = ways
                    .into_iter()
                    .map(|t| {
                        let [x, y, z] = self.skin(t, up, e);
                        [x, y, z, thick]
                    })
                    .collect();
                limb(&run, [6, 2], coat)
            })
            .collect()
    }

    /// The keel and the stem in one timber, the stem's head `proud` over the
    /// gunwale.
    pub fn keelson<C: Finish>(&self, thick: f32, proud: f32, coat: C) -> Generator {
        let mut run: Vec<[f32; 4]> = [-1.0, -0.6, 0.0, 0.5, 0.8]
            .map(|t| {
                let [x, y, _] = self.skin(t, 0.0, 1.0);
                [x, y, 0.0, thick]
            })
            .to_vec();
        for up in [0.12, 0.35, 0.65, 0.9] {
            let [x, y, _] = self.skin(1.0, up, 1.0);
            run.push([x + thick * 0.4, y, 0.0, thick]);
        }
        let [x, y, _] = self.skin(1.0, 1.0, 1.0);
        let up = if self.over { -proud } else { proud };
        run.push([x + thick * 0.4 + 0.12 * proud, y + up, 0.0, thick * 0.85]);
        limb(&run, [8, 3], coat)
    }

    /// The transom's boards, `coats` by turns from the keel.
    pub fn board<C: Finish>(&self, thick: f32, coats: &[C]) -> Vec<Generator> {
        self.bulkhead(-1.0, thick, 5, coats)
    }

    /// A wall of `boards` lying boards across her at the share `t` of her
    /// length, as wide as she is there, `coats` by turns from the keel.
    pub fn bulkhead<C: Finish>(
        &self,
        t: f32,
        thick: f32,
        boards: usize,
        coats: &[C],
    ) -> Vec<Generator> {
        let (keel, rail) = (self.keel(t), self.rail(t));
        let high = (rail - keel) / boards as f32;
        let x = if t < 0.0 { t * self.aft } else { t * self.fore };
        // Inside her its corners stay under the planks, and it stops short
        // of the keel; her transom is covered at its edges instead.
        let (first, edge, inset) = if t > -1.0 {
            (1, -0.35, 0.14)
        } else {
            (0, 0.3, 0.0)
        };
        (first..boards)
            .map(|i| {
                // As wide as the skin at the board's middle: found by
                // stepping up the girth to that height.
                let y = keel + (i as f32 + edge) * high;
                let half = (0..=40)
                    .map(|k| self.skin(t, k as f32 / 40.0, 1.0))
                    .find(|&at| self.placed(at)[1] >= y)
                    .map_or(self.beam, |at| at[2]);
                let half = (half - inset).max(0.15);
                let at = self.placed([x, keel + (i as f32 + 0.5) * high, 0.0]);
                slab(
                    [thick - 0.004 * (i % 4) as f32, high + 0.012, 2.0 * half],
                    at,
                    coats[i * coats.len() / boards],
                )
            })
            .collect()
    }

    /// Her planking laid in lengths: flat boards, each turned as the skin
    /// turns under it and lapped over the one below. `coats` from the keel
    /// up, two tints each for boards side by side. All of it is plain, for
    /// `bind`.
    pub fn laid<C: Finish>(
        &self,
        strakes: usize,
        ends: [f32; 2],
        coats: &[[C; 2]],
    ) -> Vec<Generator> {
        const WAYS: [f32; 9] = [-0.64, -0.30, 0.05, 0.35, 0.58, 0.75, 0.87, 0.95, 0.99];
        const LAP: f32 = 1.24;
        let mut ways = vec![ends[0]];
        ways.extend(
            WAYS.into_iter()
                .filter(|t| *t > ends[0] + 0.04 && *t < ends[1] - 0.02),
        );
        ways.push(ends[1]);
        let step = 1.0 / strakes as f32;
        let thick = 0.030 + 0.010 * self.beam;
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            for k in 0..strakes {
                let ups = [k as f32 * step, (k + 1) as f32 * step];
                for (i, pair) in ways.windows(2).enumerate() {
                    let at = |t: f32, up: f32| Vec3::from(self.skin(t, up, e));
                    let [a, b] = [at(pair[0], ups[0]), at(pair[0], ups[1])];
                    let [c, d] = [at(pair[1], ups[0]), at(pair[1], ups[1])];
                    let along = (c + d - a - b) / 2.0;
                    let across = (b + d - a - c) / 2.0;
                    let out = along.cross(across).normalize();
                    let x = along.normalize();
                    let turn = Quat::from_mat3(&Mat3::from_cols(x, out, x.cross(out)));
                    // A hair of its own for every board, against doubled
                    // faces where they lap.
                    let lift = 0.45 * thick * (k % 2) as f32 + 0.004 * (i % 2) as f32;
                    let flip = if out.z * e < 0.0 { -1.0 } else { 1.0 };
                    let mid = (a + b + c + d) / 4.0 + out * flip * lift;
                    let mut board = slab(
                        [
                            along.length() * 1.05,
                            thick,
                            across.length() * (LAP + 0.03 * (i % 2) as f32),
                        ],
                        mid.to_array(),
                        coats[k * coats.len() / strakes][(i + k) % 2],
                    );
                    board.transform.rotation = Fp4(turn.to_array());
                    parts.push(board);
                }
            }
        }
        parts
    }

    /// What a visitor walks on where she is a roof: a hipped block inside
    /// her planks, as far as she is broad.
    pub fn core<C: Finish>(&self, coat: C) -> Generator {
        let (from, to) = (-0.80 * self.aft, 0.34 * self.fore);
        firm(battered(
            [to - from, 0.66 * self.depth, 1.44 * self.beam],
            [(from + to) / 2.0, 0.03, 0.0],
            [0.10, 0.36],
            0.05,
            coat,
        ))
    }

    /// The two timbers that frame her transom, over her planks' ends.
    pub fn quarters<C: Finish>(&self, thick: f32, coat: C) -> Vec<Generator> {
        [-1.0, 1.0]
            .into_iter()
            .map(|e| {
                let run = [0.0, 0.25, 0.5, 0.75, 1.0].map(|up| {
                    let [x, y, z] = self.skin(-1.0, up, e);
                    [x - 0.3 * thick, y, z, thick]
                });
                limb(&run, [6, 2], coat)
            })
            .collect()
    }

    /// One rib on the side `e` at the share `t` of her length, up to the
    /// share `high` of her girth.
    pub fn rib<C: Finish>(&self, t: f32, high: f32, e: f32, thick: f32, coat: C) -> Generator {
        let run: Vec<[f32; 4]> = (0..=6)
            .map(|k| {
                let up = high * k as f32 / 6.0;
                let [x, y, z] = self.skin(t, up, e);
                [x, y, z, thick * (1.0 - 0.40 * up)]
            })
            .collect();
        limb(&run, [8, 2], coat)
    }

    /// Ribs inside her, one at each of `ways`, from bilge to gunwale.
    pub fn ribs<C: Finish>(&self, ways: &[f32], thick: f32, coat: C) -> Vec<Generator> {
        let mut parts = Vec::new();
        for t in ways {
            for e in [-1.0, 1.0] {
                let run: Vec<[f32; 4]> = [0.20, 0.55, 0.80, 1.0]
                    .map(|up| {
                        let [x, y, z] = self.skin(*t, up, e);
                        [x, y, z - e * thick * 1.2, thick]
                    })
                    .to_vec();
                parts.push(limb(&run, [6, 2], coat));
            }
        }
        parts
    }
}

/// `parts` moved by `by`.
pub(in crate::catalogue::items) fn moved(
    mut parts: Vec<Generator>,
    by: [f32; 3],
) -> Vec<Generator> {
    for part in &mut parts {
        let t = &mut part.transform.translation;
        *t = Fp3(plus(t.0, by));
    }
    parts
}
