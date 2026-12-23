//! What flies: the fittings and the loads the rotorcraft and the airplanes
//! share.
//!
//! # A cabin one can look into
//!
//! Nothing in the engine is see-through and coloured, so a pane is a HOLE.
//! The body is cut from one sweep into the pieces that are metal - a tub, a
//! roof, what lies aft of the doors - and left open where it is glazed
//! ([`Shell::cut`]). What says "glass" is drawn: the frames round the hole
//! ([`Shell::line`]), and a pale streak or two across it
//! ([`Shell::glint`]). [`Shell`] answers where any point of the swept body
//! lies and which way it looks there, so both follow the curve.
//!
//! # How the drawings lie
//!
//! - A fitting for a wall faces `+Z`, its middle at the origin: put it down
//!   with [`shown`].
//! - What stands, a seat or a load, stands on `y = 0` about its own middle
//!   and looks to `+Z`, the way the craft flies.
//! - What is on a rotor's or an airscrew's hub turns about `+Y`.
//!
//! All of them are drawn for a machine about three metres long.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::world_builder::{SpineStation, spine_stations};

use super::super::common::{id_quat, prim, sweep, with_cut};
use super::load::Kit;
use super::{Coat, UPRIGHT, Work, along, faced, fp4, stock};

const STRAW: Coat = Coat::new([0.66, 0.50, 0.22], 0.95);
const SIGNAL: Coat = Coat::new([0.86, 0.30, 0.05], 0.70);
const CRIMSON: Coat = Coat::new([0.58, 0.07, 0.06], 0.85);
const FLEECE: Coat = Coat::new([0.80, 0.77, 0.69], 0.98);
pub(crate) const LEAF: Coat = Coat::new([0.10, 0.24, 0.05], 0.85);
const KRAFT: Coat = Coat::new([0.56, 0.38, 0.20], 0.90);
const TOY: Coat = Coat::new([0.50, 0.28, 0.11], 0.98);

/// The turn that shows a drawing which faces `+Z` on a face that looks `out`,
/// its up as near to the craft's as may be.
pub(crate) fn shown(out: Vec3) -> Quat {
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::NEG_Z);
    Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out))
}

/// The turn that lays a drawing's `+Y` along `up`.
pub(crate) fn stood(up: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y))
}

// ---------------------------------------------------------------------------
// The shell
// ---------------------------------------------------------------------------

/// The stations a sweep runs through, and how thick it is at each.
type Line = Vec<([f32; 3], f32)>;

/// The skin of a body swept along `Z` with a section `section` times as high
/// as it is wide: what is cut out of it, and where every point of it lies.
///
/// A place on it is `(z, up)`: the station in the drawn frame, and the angle
/// over the flank in radians, `0` at its widest, a quarter turn at the crown
/// and as much under it at the keel; and a `side`, `1` to port (`+X`).
pub(crate) struct Shell {
    /// As the sweep takes it: the height divided by the section.
    path: Line,
    rings: Vec<SpineStation>,
    section: f32,
    facets: u32,
}

/// How many rings a segment of a shell is read at.
const SAMPLES: u32 = 5;
/// The share of a segment of it from one ring that is drawn to the next.
const RUN: f32 = 0.28;

impl Shell {
    /// The body swept through `path`, nose first or tail first, whose heights
    /// are divided by `section` already.
    pub(crate) fn new(path: &[([f32; 3], f32)], section: f32, facets: u32) -> Self {
        let mut path = path.to_vec();
        if path[0].0[2] > path[path.len() - 1].0[2] {
            path.reverse();
        }
        let line: Vec<(Vec3, f32)> = path.iter().map(|&(p, r)| (Vec3::from(p), r)).collect();
        Self {
            rings: spine_stations(&line, SAMPLES),
            path,
            section,
            facets,
        }
    }

    /// The piece between the stations `z`, from the angle `up[0]` under or
    /// over the flank to `up[1]`, on both sides at once: a band over the
    /// crown when it ends there, one round the keel when it begins there.
    /// Its cut edges show a wall; a whole ring is closed.
    pub(crate) fn cut(
        &self,
        [aft, fore]: [f32; 2],
        [low, high]: [f32; 2],
        proud: f32,
        material: SovereignMaterialSettings,
    ) -> Generator {
        // Written nose first, as the prototypes were, so the section's turn
        // runs as their bands did: a quarter at the crown, three at the keel.
        let (path, samples, run) = self.stretch([aft, fore], proud);
        let whole = low <= -FRAC_PI_2 && high >= FRAC_PI_2;
        // A cut may not run on over where the section's turn begins, which is
        // on a flank, and a sanitiser stops it there. So a tub that comes up
        // over the flanks is drawn lying on its side and set upright.
        let deep = !whole && low <= -FRAC_PI_2 && high > 0.0;
        let path = if deep {
            let lain = |([x, y, z], r): ([f32; 3], f32)| ([-y, x, z], r);
            path.into_iter().map(lain).collect()
        } else {
            path
        };
        let band = if whole {
            [0.0, 1.0]
        } else if deep {
            let half = (FRAC_PI_2 + high) / TAU;
            [0.5 - half, 0.5 + half]
        } else if high >= FRAC_PI_2 {
            [
                0.25 - (FRAC_PI_2 - low) / TAU,
                0.25 + (FRAC_PI_2 - low) / TAU,
            ]
        } else {
            [
                0.75 - (FRAC_PI_2 + high) / TAU,
                0.75 + (FRAC_PI_2 + high) / TAU,
            ]
        };
        // As many facets as that share of the whole section has.
        let facets = (self.facets as f32 * (band[1] - band[0])).ceil().max(3.0) as u32;
        let hollow = if whole { 0.0 } else { 0.95 };
        let mut node = prim(
            with_cut(sweep(&path, facets, samples, material), band, run, hollow),
            [0.0; 3],
            id_quat(),
        );
        node.transform.scale = Fp3([1.0, self.section, 1.0]);
        if deep {
            node.transform.scale = Fp3([self.section, 1.0, 1.0]);
            node.transform.rotation = fp4(Quat::from_rotation_z(-FRAC_PI_2));
        }
        node
    }

    /// The path of the piece between the stations `[aft, fore]`, nose first
    /// and `proud` of the skin: with how many rings a segment it is drawn, and
    /// between which shares of its length.
    ///
    /// A sweep is not cut between two of its rings: it keeps those inside the
    /// shares, and so ends up to a ring short of what was asked, which left a
    /// slit beside every pane as wide as a hand. So the piece has a path of
    /// its own, taken off the body's curve at even steps of its run, whose
    /// ends ARE the cuts; and one point past either, for the slant of the
    /// ring there.
    fn stretch(&self, [aft, fore]: [f32; 2], proud: f32) -> (Line, u32, [f32; 2]) {
        const FINE: u32 = 24;
        let line: Vec<(Vec3, f32)> = self
            .path
            .iter()
            .rev()
            .map(|&(p, r)| (Vec3::from(p), r + proud))
            .collect();
        let fine = spine_stations(&line, FINE);
        let last = (line.len() - 1) as f32;
        // How far down the curve a station lies, in segments of it.
        let down = |z: f32| {
            let i = fine.partition_point(|ring| ring.pos.z > z);
            if i == 0 || i == fine.len() {
                return if i == 0 { 0.0 } else { last };
            }
            let (a, b) = (fine[i - 1].pos.z, fine[i].pos.z);
            ((i - 1) as f32 + (a - z) / (a - b).max(1e-6)) / FINE as f32
        };
        let at = |t: f32| {
            let t = t * FINE as f32;
            let i = (t as usize).min(fine.len() - 2);
            let (a, b, part) = (&fine[i], &fine[i + 1], t - i as f32);
            let r = a.radius + (b.radius - a.radius) * part;
            (a.pos.lerp(b.pos, part).to_array(), r)
        };
        let (from, to) = (down(fore), down(aft));
        let span = to - from;
        // Two steps a segment of the body's, as far as a sweep may be long.
        let n = ((span / 0.55).ceil() as usize).clamp(1, 12);
        let step = span / n as f32;
        let samples = ((step / RUN).ceil() as u32).max(2);
        let ahead = (from > 0.02).then(|| (from - step).max(0.0));
        let behind = (last - to > 0.02).then(|| (to + step).min(last));
        let path: Line = ahead
            .into_iter()
            .chain((0..=n).map(|i| from + step * i as f32))
            .chain(behind)
            .map(at)
            .collect();
        let line: Vec<(Vec3, f32)> = path.iter().map(|&(p, r)| (Vec3::from(p), r)).collect();
        let rings = spine_stations(&line, samples);
        let mut arc = vec![0.0f32];
        for w in rings.windows(2) {
            arc.push(arc[arc.len() - 1] + w[0].pos.distance(w[1].pos));
        }
        let all = arc[arc.len() - 1].max(1e-6);
        let first = ahead.map_or(0, |_| samples as usize);
        let end = first + n * samples as usize;
        // More than a record's rounding of a share, less than a ring's.
        let hair = 2e-3;
        let run = [
            (arc[first] / all - hair).max(0.0),
            (arc[end] / all + hair).min(1.0),
        ];
        (path, samples, run)
    }

    /// A hoop all the way round between the stations `z`, `proud` of the skin
    /// and open inside.
    pub(crate) fn ring(
        &self,
        z: [f32; 2],
        proud: f32,
        material: SovereignMaterialSettings,
    ) -> Generator {
        let mut node = self.cut(z, [-FRAC_PI_2, FRAC_PI_2], proud, material);
        if let Some(cut) = node.kind.torture().cloned() {
            node.kind = with_cut(node.kind, cut.path_cut.0, cut.profile_cut.0, 0.93);
        }
        node
    }

    /// The point at `(z, up)` on `side`, on the skin.
    fn on(&self, [z, up]: [f32; 2], side: f32) -> Vec3 {
        let (s, c) = up.sin_cos();
        let points: Vec<Vec3> = self
            .rings
            .iter()
            .map(|ring| {
                let over = Vec3::new(0.0, ring.tangent.z, -ring.tangent.y);
                let p = ring.pos + Vec3::X * side * ring.radius * c + over * ring.radius * s;
                Vec3::new(p.x, p.y * self.section, p.z)
            })
            .collect();
        let pair = points
            .windows(2)
            .find(|pair| z <= pair[1].z)
            .unwrap_or(&points[points.len() - 2..]);
        let (a, b) = (pair[0], pair[1]);
        a.lerp(b, ((z - a.z) / (b.z - a.z).max(1e-6)).clamp(0.0, 1.0))
    }

    /// The way the skin looks there.
    pub(crate) fn out(&self, [z, up]: [f32; 2], side: f32) -> Vec3 {
        let fore = self.on([z + 0.008, up], side) - self.on([z - 0.008, up], side);
        let over = self.on([z, up + 0.03], side) - self.on([z, up - 0.03], side);
        let n = over.cross(fore) * side;
        n.normalize_or(Vec3::Y)
    }

    /// The point `off` over the skin at `(z, up)` on `side`.
    pub(crate) fn at(&self, p: [f32; 2], side: f32, off: f32) -> Vec3 {
        self.on(p, side) + self.out(p, side) * off
    }

    /// The angle over the flank at which the skin at `z` is at the height
    /// `y`.
    pub(crate) fn up_at(&self, z: f32, y: f32) -> f32 {
        let (mut low, mut high) = (-FRAC_PI_2, FRAC_PI_2);
        for _ in 0..18 {
            let middle = (low + high) / 2.0;
            if self.on([z, middle], 1.0).y < y {
                low = middle;
            } else {
                high = middle;
            }
        }
        (low + high) / 2.0
    }

    /// A strip `[wide, thick]` laid along `line` on `side`, its middle `off`
    /// over the skin.
    pub(crate) fn line(
        &self,
        w: &mut Work,
        coat: Coat,
        line: &[[f32; 2]],
        side: f32,
        size: [f32; 2],
        off: f32,
    ) {
        for pair in line.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|p| self.at(p, side, off));
            let run = (b - a).normalize_or(Vec3::Z) * size[1] * 0.4;
            let face = self.out(
                [
                    (pair[0][0] + pair[1][0]) / 2.0,
                    (pair[0][1] + pair[1][1]) / 2.0,
                ],
                side,
            );
            w.strip(coat, [a - run, b + run], size, face);
        }
    }

    /// The same on both sides.
    pub(crate) fn lines(
        &self,
        w: &mut Work,
        coat: Coat,
        line: &[[f32; 2]],
        size: [f32; 2],
        off: f32,
    ) {
        for side in [1.0, -1.0] {
            self.line(w, coat, line, side, size, off);
        }
    }

    /// Light in a pane: a slanting streak from `(z, up)` to `(z, up)`, `wide`
    /// along the craft, in `n` flat pieces.
    pub(crate) fn glint(
        &self,
        w: &mut Work,
        coat: Coat,
        [from, to]: [[f32; 2]; 2],
        side: f32,
        wide: f32,
        n: usize,
    ) {
        let at = |t: f32, z: f32| {
            [
                from[0] + (to[0] - from[0]) * t + z,
                from[1] + (to[1] - from[1]) * t,
            ]
        };
        for i in 0..n {
            let [t0, t1] = [i, i + 1].map(|i| i as f32 / n as f32);
            let corners = [
                at(t0, -wide / 2.0),
                at(t0, wide / 2.0),
                at(t1, wide / 2.0),
                at(t1, -wide / 2.0),
            ]
            .map(|p| self.at(p, side, -0.002));
            sheet_through(w, coat, corners);
        }
    }
}

impl Shell {
    /// The field `z` by `up` of the skin on `side` in `n` by `n` flat sheets
    /// `off` over it: a tinted pane, a painted panel, a plate riveted on.
    pub(crate) fn field(
        &self,
        w: &mut Work,
        coat: Coat,
        [z, up]: [[f32; 2]; 2],
        side: f32,
        [nz, nu]: [usize; 2],
        off: f32,
    ) {
        let at = |i: usize, j: usize| {
            let t = [i as f32 / nz as f32, j as f32 / nu as f32];
            self.at(
                [z[0] + (z[1] - z[0]) * t[0], up[0] + (up[1] - up[0]) * t[1]],
                side,
                off,
            )
        };
        for i in 0..nz {
            for j in 0..nu {
                let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                sheet_through(w, coat, corners);
            }
        }
    }
}

/// A flat sheet as near to four points as one lies.
pub(crate) fn sheet_through(w: &mut Work, coat: Coat, corners: [Vec3; 4]) {
    let [a, b, c, d] = corners;
    let middle = (a + b + c + d) / 4.0;
    let turn = shown((c - a).cross(d - b).normalize_or(Vec3::Y));
    let flat = corners.map(|p| {
        let p = turn.inverse() * (p - middle);
        [p.x, p.y]
    });
    w.sheet_turned(coat, &flat, middle.to_array(), fp4(turn));
}

/// `n` points from `a` to `b` in even steps, both ends with them.
pub(crate) fn steps(a: [f32; 2], b: [f32; 2], n: usize) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The cabin
// ---------------------------------------------------------------------------

/// What a cabin is fitted out in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cabin {
    /// Hide or cloth on the cushions, and what they are piped with.
    pub(crate) hide: Coat,
    pub(crate) piping: Coat,
    /// Tubes, brackets and boxes.
    pub(crate) metal: Coat,
    pub(crate) dark: Coat,
    /// What the dials shine in.
    pub(crate) dial: Coat,
}

/// A pilot's seat on its two rails, `0.155` wide: pan, quilted back, head
/// rest and belts.
pub(crate) fn seat(c: &Cabin) -> Work {
    let mut w = Work::new();
    let lean = fp4(Quat::from_rotation_x(-0.20));
    for x in [-0.052f32, 0.052] {
        w.block(c.metal, [0.010, 0.056, 0.120], [x, 0.028, 0.0]);
    }
    w.block(c.hide, [0.152, 0.036, 0.150], [0.0, 0.070, 0.004])
        .block(c.piping, [0.156, 0.008, 0.154], [0.0, 0.060, 0.004])
        .block_turned(c.hide, [0.146, 0.215, 0.036], [0.0, 0.180, -0.086], lean)
        .block_turned(c.piping, [0.152, 0.220, 0.014], [0.0, 0.180, -0.092], lean)
        .block_turned(c.hide, [0.086, 0.056, 0.032], [0.0, 0.320, -0.112], lean)
        .block_turned(c.metal, [0.030, 0.040, 0.012], [0.0, 0.286, -0.108], lean);
    // The quilting, and the belts that lie over it.
    for y in [0.135f32, 0.185, 0.235] {
        let z = -0.0665 + (y - 0.180) * -0.203;
        w.block_turned(c.piping, [0.120, 0.004, 0.006], [0.0, y, z], lean);
    }
    for x in [-0.040f32, 0.040] {
        w.block_turned(
            stock::LIME,
            [0.014, 0.190, 0.004],
            [x, 0.190, -0.0690],
            lean,
        );
    }
    w.block(c.metal, [0.022, 0.010, 0.016], [0.0, 0.092, 0.030]);
    w
}

/// A bench across the cabin, `wide`.
pub(crate) fn bench(c: &Cabin, wide: f32) -> Work {
    let mut w = Work::new();
    let lean = fp4(Quat::from_rotation_x(-0.12));
    w.block(c.dark, [wide - 0.030, 0.060, 0.100], [0.0, 0.030, 0.0])
        .block(c.hide, [wide, 0.034, 0.130], [0.0, 0.076, 0.004])
        .block(c.piping, [wide + 0.004, 0.008, 0.134], [0.0, 0.066, 0.004])
        .block_turned(c.hide, [wide, 0.170, 0.030], [0.0, 0.170, -0.072], lean);
    w
}

/// The panel before the pilots: a hooded board on its pedestal, `wide`, its
/// dials to `-Z`, where they sit.
pub(crate) fn panel(c: &Cabin, wide: f32, high: f32) -> Work {
    let mut w = Work::new();
    let lean = fp4(Quat::from_rotation_x(0.22));
    let y = high - 0.055;
    w.block(
        c.dark,
        [wide * 0.34, high - 0.080, 0.070],
        [0.0, (high - 0.080) / 2.0, 0.010],
    )
    .block_turned(c.dark, [wide, 0.100, 0.040], [0.0, y, 0.020], lean)
    .block_turned(
        c.hide,
        [wide + 0.014, 0.012, 0.085],
        [0.0, high + 0.002, 0.006],
        lean,
    );
    // Six dials in two rows, the glass a hair proud of its ring.
    let back = Quat::from_rotation_x(0.22) * Vec3::NEG_Z;
    let over = Quat::from_rotation_x(0.22) * Vec3::Y;
    let face = Vec3::new(0.0, y, 0.020) + back * 0.021;
    for (row, up) in [0.020f32, -0.022].into_iter().enumerate() {
        for i in 0..3 {
            let x = (i as f32 - 1.0) * wide * 0.27;
            let r = [0.0170, 0.0135][row];
            let at = face + over * up + Vec3::X * x;
            w.drum(c.metal, [r + 0.003, 0.006], at.to_array(), along(back), 0.0)
                .drum(
                    if (i + row) % 2 == 0 {
                        c.dial
                    } else {
                        stock::LIME
                    },
                    [r, 0.006],
                    (at + back * 0.002).to_array(),
                    along(back),
                    0.0,
                );
        }
    }
    // A row of switches on the pedestal.
    for i in 0..3 {
        let x = (i as f32 - 1.0) * wide * 0.09;
        w.block(stock::LIME, [0.010, 0.014, 0.010], [x, high * 0.52, -0.028]);
    }
    w
}

/// A stick from the floor, bent toward the seat behind it, with its grip.
pub(crate) fn stick(c: &Cabin, high: f32) -> Work {
    let mut w = Work::new();
    let path = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, high * 0.55, 0.012),
        Vec3::new(0.0, high * 0.86, -0.020),
    ];
    w.line(c.metal, &path, 0.006)
        .drum(c.dark, [0.018, 0.020], [0.0, 0.010, 0.0], UPRIGHT, 0.4)
        .rod(
            c.dark,
            [0.0, high * 0.80, -0.014],
            [0.0, high, -0.030],
            0.011,
            0.1,
        );
    w
}

/// Two foot pedals on their bars.
pub(crate) fn pedals(c: &Cabin) -> Work {
    let mut w = Work::new();
    for x in [-0.036f32, 0.036] {
        w.rod(c.metal, [x, 0.0, 0.0], [x, 0.050, -0.010], 0.005, 0.0)
            .block_turned(
                c.dark,
                [0.036, 0.050, 0.008],
                [x, 0.060, -0.014],
                fp4(Quat::from_rotation_x(0.35)),
            );
    }
    w
}

/// A headset that hangs on a hook: its bow over the origin, its two cups
/// under it.
pub(crate) fn headset(c: &Cabin) -> Work {
    let mut w = Work::new();
    let r = 0.034;
    for i in 0..6 {
        let [a, b] = [i, i + 1].map(|i| {
            let a = PI * i as f32 / 6.0;
            [r * a.cos(), r * a.sin() - r, 0.0]
        });
        w.bar(c.dark, a, b, 0.008);
    }
    for e in [-1.0f32, 1.0] {
        w.drum(
            c.dark,
            [0.019, 0.018],
            [e * r, -r - 0.008, 0.0],
            along(Vec3::X),
            0.0,
        )
        .drum(
            c.dial,
            [0.012, 0.020],
            [e * (r + 0.002), -r - 0.008, 0.0],
            along(Vec3::X),
            0.0,
        );
    }
    w
}

// ---------------------------------------------------------------------------
// On the skin
// ---------------------------------------------------------------------------

/// A louvred vent `[wide, high]` with `n` slats, facing `+Z`: the dark behind
/// it, and the slats that lean out over it.
pub(crate) fn louvres(slat: Coat, [wide, high]: [f32; 2], n: usize) -> Work {
    let mut w = Work::new();
    w.block(stock::SHADE, [wide, high, 0.010], [0.0; 3]);
    let step = high / n as f32;
    for i in 0..n {
        let y = -high / 2.0 + step * (i as f32 + 0.6);
        w.block_turned(
            slat,
            [wide + 0.006, step * 0.86, 0.004],
            [0.0, y, 0.008],
            fp4(Quat::from_rotation_x(0.55)),
        );
    }
    w
}

/// A hatch `[wide, high]`, facing `+Z`: its seam and two latches.
pub(crate) fn hatch(seam: Coat, latch: Coat, [wide, high]: [f32; 2]) -> Work {
    let mut w = Work::new();
    for e in [-1.0f32, 1.0] {
        w.block(seam, [wide, 0.004, 0.006], [0.0, e * high / 2.0, 0.0])
            .block(
                seam,
                [0.004, high + 0.004, 0.006],
                [e * wide / 2.0, 0.0, 0.0],
            )
            .block(
                latch,
                [0.014, 0.008, 0.010],
                [e * wide * 0.28, -high / 2.0 + 0.012, 0.0],
            );
    }
    w
}

/// A grab handle `long` along its Y, standing off a wall that looks to `+Z`.
pub(crate) fn handle(coat: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let h = long / 2.0;
    w.line(
        coat,
        &[
            Vec3::new(0.0, -h, -0.010),
            Vec3::new(0.0, -h, 0.018),
            Vec3::new(0.0, h, 0.018),
            Vec3::new(0.0, h, -0.010),
        ],
        0.0045,
    );
    w
}

/// A ball of radius `r` in two halves and a waist.
pub(crate) fn ball(coat: Coat, r: f32) -> Work {
    let mut w = Work::new();
    for (end, turn) in [(1.0f32, UPRIGHT), (-1.0, fp4(Quat::from_rotation_x(PI)))] {
        w.drum(coat, [r, r * 0.50], [0.0, end * r * 0.25, 0.0], turn, 0.13)
            .drum(
                coat,
                [r * 0.87, r * 0.42],
                [0.0, end * r * 0.70, 0.0],
                turn,
                0.52,
            );
    }
    w
}

// ---------------------------------------------------------------------------
// Rotors
// ---------------------------------------------------------------------------

/// What the blades of a rotor are held by, on the hub that turns: for each of
/// `n` a grip out to `reach` with its bolts, and a pitch horn with the link
/// that goes down from it, to `foot`: how far out from the mast and how far
/// down whatever it stands on is. The first blade lies along `+X`.
pub(crate) fn rotor_head(
    [metal, dark, bright]: [Coat; 3],
    n: usize,
    reach: f32,
    foot: [f32; 2],
) -> Work {
    let mut one = Work::new();
    let r = reach;
    one.block(metal, [r * 0.62, 0.020, 0.040], [r * 0.60, 0.0, 0.0]);
    for y in [0.013f32, -0.013] {
        one.block(dark, [r * 0.34, 0.006, 0.050], [r * 0.80, y, 0.0]);
    }
    for x in [0.70f32, 0.88] {
        one.drum(bright, [0.006, 0.040], [r * x, 0.0, 0.0], UPRIGHT, 0.0);
    }
    one.block(dark, [0.018, 0.012, 0.052], [r * 0.52, 0.0, 0.036])
        .rod(
            bright,
            [r * 0.52, 0.004, 0.058],
            [foot[0] * 0.94, -foot[1], foot[0] * 0.34],
            0.005,
            0.0,
        );
    let mut w = Work::new();
    w.round(&one, n, 0.0);
    // A nut and a cap over the middle.
    w.drum(metal, [0.024, 0.020], [0.0, 0.026, 0.0], UPRIGHT, 0.0)
        .drum(bright, [0.012, 0.014], [0.0, 0.038, 0.0], UPRIGHT, 0.4);
    w
}

/// The swash plate under a rotor head, round the mast at the origin: two
/// rings, the links that tilt it, and the scissors. It stands still.
pub(crate) fn swash_plate([metal, dark, bright]: [Coat; 3], radius: f32, down: f32) -> Work {
    let mut w = Work::new();
    w.drum(metal, [radius, 0.012], [0.0; 3], UPRIGHT, 0.0).drum(
        dark,
        [radius * 0.82, 0.026],
        [0.0, -0.002, 0.0],
        UPRIGHT,
        0.0,
    );
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.5;
        let foot = [radius * 0.92 * a.cos(), -down, radius * 0.92 * a.sin()];
        w.rod(bright, foot, [foot[0], 0.0, foot[2]], 0.005, 0.0);
    }
    w
}

/// The paint on a blade that lies along `+X` from the hub, `chord` wide and
/// `thick`: a band at its `tip` and a second one inboard, a tab at its
/// trailing edge, all wrapped round it. A rotor turns from `+X` toward `-Z`,
/// so that edge is to `+Z`. Set it down with the blade's own turn.
pub(crate) fn blade_paint([band, tab]: [Coat; 2], tip: f32, chord: f32, thick: f32) -> Work {
    let mut w = Work::new();
    let round = [thick + 0.006, chord + 0.005];
    w.block(band, [0.085, round[0], round[1]], [tip - 0.042, 0.0, 0.0])
        .block(band, [0.040, round[0], round[1]], [tip - 0.175, 0.0, 0.0])
        .block(
            tab,
            [0.110, 0.004, 0.022],
            [tip * 0.72, 0.0, chord / 2.0 + 0.006],
        );
    w
}

// ---------------------------------------------------------------------------
// Loads
// ---------------------------------------------------------------------------

/// A litter with somebody's blanket on it, its length along Z.
pub(crate) fn litter(c: &Cabin) -> Work {
    let mut w = Work::new();
    for x in [-0.066f32, 0.066] {
        w.rod(c.metal, [x, 0.030, -0.300], [x, 0.030, 0.300], 0.008, 0.0);
        for z in [-0.300f32, 0.300] {
            w.rod(
                c.dark,
                [x, 0.030, z - 0.034],
                [x, 0.030, z + 0.034],
                0.011,
                0.0,
            );
        }
        for z in [-0.180f32, 0.180] {
            w.block(c.metal, [0.014, 0.030, 0.014], [x, 0.015, z]);
        }
    }
    w.block(SIGNAL, [0.142, 0.018, 0.520], [0.0, 0.040, 0.0])
        .block(
            GAY[3].shade(0.8),
            [0.128, 0.034, 0.330],
            [0.0, 0.062, -0.075],
        )
        .block(stock::LIME, [0.130, 0.036, 0.050], [0.0, 0.064, 0.088])
        .block(stock::LIME, [0.100, 0.034, 0.084], [0.0, 0.064, 0.196]);
    for z in [-0.180f32, -0.020] {
        w.block(c.dark, [0.146, 0.040, 0.020], [0.0, 0.062, z]);
    }
    w
}

/// A rescue hoist on a wall that looks to `+X` at the origin: its arm, the
/// drum, and the cable down to a hook `drop` under it.
pub(crate) fn hoist([metal, dark]: [Coat; 2], reach: f32, drop: f32) -> Work {
    let mut w = Work::new();
    let along_z = along(Vec3::Z);
    w.block(metal, [0.030, 0.060, 0.060], [0.0, 0.0, 0.0])
        .rod(metal, [0.0, 0.010, 0.0], [reach, 0.030, 0.0], 0.012, 0.2)
        .rod(
            metal,
            [0.0, -0.022, 0.0],
            [reach * 0.72, 0.022, 0.0],
            0.007,
            0.0,
        )
        .drum(
            SIGNAL,
            [0.030, 0.062],
            [reach * 0.40, 0.042, 0.0],
            along_z,
            0.0,
        )
        .drum(
            dark,
            [0.034, 0.012],
            [reach * 0.40, 0.042, 0.032],
            along_z,
            0.0,
        )
        .drum(
            dark,
            [0.034, 0.012],
            [reach * 0.40, 0.042, -0.032],
            along_z,
            0.0,
        )
        .drum(dark, [0.018, 0.016], [reach, 0.022, 0.0], along_z, 0.0)
        .rod(
            stock::HEMP,
            [reach, 0.020, 0.0],
            [reach, -drop, 0.0],
            0.004,
            0.0,
        )
        .drum(
            SIGNAL,
            [0.016, 0.034],
            [reach, -drop - 0.010, 0.0],
            UPRIGHT,
            0.3,
        )
        .line(
            dark,
            &[
                Vec3::new(reach, -drop - 0.020, 0.0),
                Vec3::new(reach, -drop - 0.046, 0.010),
                Vec3::new(reach, -drop - 0.056, -0.006),
                Vec3::new(reach, -drop - 0.042, -0.018),
            ],
            0.005,
        );
    w
}

/// A case with a handle and one broad band: what a doctor brings.
pub(crate) fn case(shell: Coat, band: Coat, dark: Coat) -> Work {
    let mut w = Work::new();
    w.block(shell, [0.150, 0.092, 0.078], [0.0, 0.046, 0.0])
        .block(band, [0.154, 0.026, 0.082], [0.0, 0.050, 0.0])
        .block(dark, [0.060, 0.008, 0.012], [0.0, 0.112, 0.0]);
    for x in [-0.028f32, 0.028] {
        w.block(dark, [0.008, 0.026, 0.012], [x, 0.100, 0.0]);
    }
    w
}

/// A mail sack that stands, its neck tied.
pub(crate) fn sack(cloth: Coat, band: Coat) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    w.drum(cloth, [0.062, 0.050], [0.0, 0.025, 0.0], down, 0.18)
        .drum(cloth, [0.062, 0.090], [0.0, 0.092, 0.0], UPRIGHT, 0.40)
        .drum(cloth, [0.038, 0.026], [0.0, 0.146, 0.0], UPRIGHT, 0.55)
        .drum(stock::HEMP, [0.019, 0.010], [0.0, 0.160, 0.0], UPRIGHT, 0.0)
        .drum(cloth, [0.032, 0.036], [0.004, 0.180, 0.0], down, 0.55)
        .drum(band, [0.061, 0.018], [0.0, 0.070, 0.0], UPRIGHT, 0.10);
    w
}

/// A parcel of any size, corded both ways.
pub(crate) fn parcel(paper: Coat, [x, y, z]: [f32; 3]) -> Work {
    let mut w = Work::new();
    w.block(paper, [x, y, z], [0.0, y / 2.0, 0.0])
        .block(
            stock::HEMP,
            [x + 0.005, y + 0.005, 0.007],
            [0.0, y / 2.0, 0.0],
        )
        .block(
            stock::HEMP,
            [0.007, y + 0.007, z + 0.005],
            [0.0, y / 2.0, 0.0],
        )
        .block_turned(
            stock::HEMP,
            [0.040, 0.008, 0.008],
            [0.0, y + 0.006, 0.0],
            fp4(Quat::from_rotation_y(0.7)),
        );
    w
}

/// The colour a parcel is wrapped in, the `i`th of a pile.
pub(crate) fn paper(i: usize) -> Coat {
    [KRAFT, stock::LIME, KRAFT.shade(0.72)][i % 3]
}

/// A water bucket slung from a hook at the origin, `drop` under it: four
/// ropes, a rim and the ribbed bag.
pub(crate) fn bucket(dark: Coat, drop: f32, r: f32) -> Work {
    let mut w = Work::new();
    let down = fp4(Quat::from_rotation_x(PI));
    let h = r * 1.55;
    w.drum(SIGNAL, [r, h], [0.0, -drop - h / 2.0, 0.0], down, 0.30)
        .drum(dark, [r * 1.05, 0.014], [0.0, -drop, 0.0], UPRIGHT, 0.0)
        .drum(
            dark,
            [r * 0.90, 0.010],
            [0.0, -drop - h * 0.45, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(
            dark,
            [r * 0.74, 0.012],
            [0.0, -drop - h + 0.002, 0.0],
            UPRIGHT,
            0.0,
        );
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.0;
        w.rod(
            stock::HEMP,
            [0.0, 0.004, 0.0],
            [r * a.cos(), -drop, r * a.sin()],
            0.004,
            0.0,
        );
    }
    w
}

/// A camera ball under its mount at the origin: the yoke, the ball and the
/// lens that looks ahead and down.
pub(crate) fn camera_ball([metal, dark, glass]: [Coat; 3], r: f32) -> Work {
    let mut w = Work::new();
    let at = Vec3::NEG_Y * (r + 0.026);
    w.drum(metal, [r * 0.72, 0.030], [0.0, -0.006, 0.0], UPRIGHT, 0.0);
    for x in [-1.0f32, 1.0] {
        w.block(
            metal,
            [0.010, r + 0.026, r * 0.60],
            [x * (r + 0.001), at.y / 2.0 - 0.006, 0.0],
        )
        .drum(
            dark,
            [r * 0.30, 0.012],
            [x * (r + 0.005), at.y, 0.0],
            along(Vec3::X),
            0.0,
        );
    }
    w.block(
        metal,
        [2.0 * r + 0.012, 0.010, r * 0.60],
        [0.0, -0.014, 0.0],
    )
    .put(&ball(dark, r), at, Quat::from_rotation_x(0.5));
    let look = Vec3::new(0.0, -0.36, 1.0).normalize();
    for (coat, radius, off) in [(metal, 0.46, 0.93), (glass, 0.36, 0.99)] {
        w.drum(
            coat,
            [r * radius, r * 0.22],
            (at + look * r * off).to_array(),
            along(look),
            0.0,
        );
    }
    w
}

/// A film camera on its post, looking to `+Z`: the box, two reels like ears,
/// a hood and an eyepiece.
pub(crate) fn film_camera([metal, dark, glass]: [Coat; 3], high: f32) -> Work {
    let mut w = Work::new();
    let side = along(Vec3::X);
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + FRAC_PI_2;
        w.rod(
            dark,
            [0.062 * a.cos(), 0.0, 0.062 * a.sin()],
            [0.0, high * 0.62, 0.0],
            0.006,
            0.0,
        );
    }
    w.rod(dark, [0.0, high * 0.50, 0.0], [0.0, high, 0.0], 0.009, 0.0)
        .block(dark, [0.052, 0.066, 0.110], [0.0, high + 0.030, 0.0]);
    for z in [-0.034f32, 0.040] {
        w.drum(metal, [0.040, 0.026], [0.0, high + 0.098, z], side, 0.0)
            .drum(dark, [0.014, 0.032], [0.0, high + 0.098, z], side, 0.0);
    }
    w.drum(
        metal,
        [0.020, 0.040],
        [0.0, high + 0.032, 0.072],
        along(Vec3::Z),
        0.0,
    )
    .stump(
        dark,
        [0.064, 0.030, 0.052],
        [0.0, high + 0.032, 0.102],
        fp4(Quat::from_rotation_x(-FRAC_PI_2)),
        0.30,
    )
    .drum(
        glass,
        [0.016, 0.010],
        [0.0, high + 0.032, 0.094],
        along(Vec3::Z),
        0.0,
    )
    .block(dark, [0.014, 0.014, 0.040], [0.020, high + 0.046, -0.070]);
    w
}

/// A sheep that sits up and looks out: woolly in rolls, dark in the face.
pub(crate) fn sheep(dark: Coat) -> Work {
    let mut w = Work::new();
    let mut roll = |r: f32, long: f32, at: [f32; 3], lean: f32| {
        w.drum(
            FLEECE,
            [r, long],
            at,
            fp4(Quat::from_rotation_x(lean)),
            0.16,
        );
    };
    roll(0.070, 0.090, [0.0, 0.050, -0.012], 0.25);
    roll(0.066, 0.080, [0.0, 0.112, -0.004], 0.30);
    roll(0.052, 0.060, [0.0, 0.160, 0.014], 0.45);
    for x in [-0.046f32, 0.046] {
        w.put(
            &ball(FLEECE, 0.036),
            Vec3::new(x, 0.062, 0.026),
            Quat::IDENTITY,
        )
        .rod(
            dark,
            [x * 0.8, 0.060, 0.042],
            [x * 0.8, 0.006, 0.064],
            0.012,
            0.0,
        );
    }
    let head = Vec3::new(0.0, 0.206, 0.050);
    w.stump(
        dark,
        [0.050, 0.092, 0.050],
        head.to_array(),
        fp4(Quat::from_rotation_x(1.95)),
        0.35,
    )
    .put(
        &ball(FLEECE, 0.036),
        head + Vec3::new(0.0, 0.026, -0.030),
        Quat::IDENTITY,
    );
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            dark,
            [0.044, 0.010, 0.020],
            (head + Vec3::new(e * 0.044, 0.010, -0.022)).to_array(),
            fp4(Quat::from_rotation_z(e * -0.35)),
        )
        .block(
            stock::LIME,
            [0.008, 0.012, 0.012],
            (head + Vec3::new(e * 0.024, 0.012, 0.012)).to_array(),
        );
    }
    w
}

/// A bear that rides along, sitting.
pub(crate) fn teddy(dark: Coat) -> Work {
    let mut w = Work::new();
    let paw = |w: &mut Work, a: [f32; 3], b: [f32; 3]| {
        w.rod(TOY, a, b, 0.018, 0.0);
    };
    w.drum(TOY, [0.042, 0.080], [0.0, 0.042, 0.0], UPRIGHT, 0.28)
        .drum(FLEECE, [0.026, 0.044], [0.0, 0.040, 0.024], UPRIGHT, 0.20)
        .put(&ball(TOY, 0.036), Vec3::Y * 0.108, Quat::IDENTITY)
        .drum(
            FLEECE,
            [0.016, 0.022],
            [0.0, 0.100, 0.036],
            along(Vec3::Z),
            0.3,
        )
        .block(dark, [0.012, 0.009, 0.008], [0.0, 0.106, 0.048]);
    for e in [-1.0f32, 1.0] {
        paw(&mut w, [e * 0.026, 0.016, 0.020], [e * 0.040, 0.016, 0.074]);
        paw(&mut w, [e * 0.030, 0.070, 0.004], [e * 0.062, 0.036, 0.034]);
        w.drum(
            TOY,
            [0.014, 0.010],
            [e * 0.027, 0.138, 0.0],
            along(Vec3::Z),
            0.0,
        )
        .block(dark, [0.007, 0.007, 0.006], [e * 0.014, 0.118, 0.0305]);
    }
    w
}

/// What flowers come in.
pub(crate) const BLOOMS: [Coat; 4] = [
    Coat::new([0.88, 0.62, 0.05], 0.70),
    Coat::new([0.80, 0.10, 0.22], 0.70),
    Coat::new([0.52, 0.16, 0.60], 0.70),
    Coat::new([0.92, 0.88, 0.80], 0.75),
];

/// A pail of cut flowers in one colour, `tall` over its rim.
pub(crate) fn flowers(pail: Coat, bloom: Coat, tall: f32) -> Work {
    let mut w = Work::new();
    let [r, h] = [0.044f32, 0.070f32];
    w.drum(
        pail,
        [r, h],
        [0.0, h / 2.0, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.25,
    )
    .drum(pail, [r * 1.06, 0.010], [0.0, h, 0.0], UPRIGHT, 0.0)
    .drum(LEAF, [r * 0.92, 0.008], [0.0, h + 0.004, 0.0], UPRIGHT, 0.0);
    let mut one = Work::new();
    one.rod(LEAF, [0.0, -0.012, 0.0], [0.0, tall, 0.0], 0.0035, 0.0)
        .drum(
            bloom,
            [0.021, 0.018],
            [0.0, tall, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.55,
        )
        .sheet(
            LEAF,
            &[
                [0.0, tall * 0.20],
                [0.024, tall * 0.55],
                [0.0, tall * 0.72],
                [-0.024, tall * 0.55],
            ],
            0.0,
        );
    for i in 0..7 {
        let (a, out) = if i == 0 {
            (0.0, 0.0)
        } else {
            (i as f32 * 2.4, 0.42)
        };
        let turn = Quat::from_rotation_y(a) * Quat::from_rotation_x(out * (0.7 + 0.1 * i as f32));
        let at = Vec3::new(0.0, h, 0.0) + Quat::from_rotation_y(a) * Vec3::Z * out * 0.045;
        w.put(&one, at, turn);
    }
    w
}

/// A flask and its cup, stood on a cloth.
pub(crate) fn tea(cloth: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.block_turned(
        cloth,
        [0.110, 0.008, 0.090],
        [0.0, 0.004, 0.0],
        fp4(Quat::from_rotation_y(0.2)),
    )
    .drum(CRIMSON, [0.019, 0.070], [-0.022, 0.042, 0.0], UPRIGHT, 0.0)
    .drum(metal, [0.017, 0.022], [-0.022, 0.086, 0.0], UPRIGHT, 0.2)
    .drum(
        metal,
        [0.016, 0.022],
        [0.026, 0.018, 0.016],
        fp4(Quat::from_rotation_x(PI)),
        0.2,
    );
    w
}

/// A surfboard on its edge in two chocks, its length along Z and its deck
/// leaning out to `+X`: white, with a stripe down it and two bands across in
/// `paint`. Its outline is a surfboard's all round: a straight one with a
/// point is a torpedo at twelve metres.
pub(crate) fn surfboard(paint: Coat, dark: Coat, long: f32) -> Work {
    let half = |t: f32| 0.088 * (1.0 - (2.0 * t - 0.92).abs().powf(2.6)).max(0.0).sqrt();
    let (n, tail) = (8, 0.03f32);
    let side: Vec<[f32; 2]> = (0..=n)
        .map(|i| {
            let t = tail + (0.955 - tail) * i as f32 / n as f32;
            [half(t), (t - 0.5) * long]
        })
        .collect();
    let other = side.iter().rev().map(|&[x, y]| [-x, y]);
    let outline: Vec<[f32; 2]> = side.iter().copied().chain(other).collect();
    let mut one = Work::new();
    // Drawn upright facing +Z, then laid down along the craft.
    for z in [-0.008f32, 0.008] {
        one.sheet(stock::LIME, &outline, z);
    }
    one.block(stock::LIME, [0.120, long * 0.66, 0.014], [0.0; 3])
        .block(paint, [0.020, long * 0.80, 0.020], [0.0; 3]);
    for t in [0.66f32, 0.76] {
        let h = half(t) * 1.94;
        one.block(paint, [h, 0.030, 0.021], [0.0, (t - 0.5) * long, 0.0]);
    }
    one.sheet_turned(
        dark,
        &[[0.0, -0.050], [0.052, -0.070], [0.010, 0.020], [0.0, 0.030]],
        [0.0, -long * 0.36, -0.008],
        fp4(Quat::from_rotation_y(FRAC_PI_2)),
    );
    let lean = 0.95f32;
    let mut w = Work::new();
    let up = 0.088 * lean.sin() + 0.002;
    // Its nose goes ahead, and its deck, +Z as drawn, looks up and out.
    let lying = Quat::from_rotation_z(PI - lean) * Quat::from_rotation_x(FRAC_PI_2);
    w.put(&one, Vec3::Y * up, lying);
    for z in [-long * 0.20, long * 0.20] {
        w.block(dark, [0.060, 0.056, 0.022], [0.0, 0.028, z]);
    }
    w
}

/// A flower's yellow, a toy's blue and its red, for what is meant to be seen
/// from the ground.
pub(crate) const GAY: [Coat; 4] = [
    Coat::new([0.88, 0.62, 0.05], 0.70),
    Coat::new([0.10, 0.34, 0.62], 0.70),
    Coat::new([0.80, 0.12, 0.10], 0.70),
    Coat::new([0.14, 0.46, 0.30], 0.70),
];

/// A hive that stands on its four feet: two boxes in `paint`, their hand
/// holds, the board the bees land on, its mouth to `+Z`, a tin roof, and
/// three bees who have come along.
pub(crate) fn hive(paint: Coat, metal: Coat, dark: Coat) -> Work {
    let mut w = Work::new();
    for (x, z) in [
        (-0.050f32, -0.050f32),
        (0.050, -0.050),
        (-0.050, 0.050),
        (0.050, 0.050),
    ] {
        w.block(dark, [0.016, 0.022, 0.016], [x, 0.011, z]);
    }
    w.block(stock::CORK, [0.136, 0.012, 0.166], [0.0, 0.026, 0.014])
        .block(paint, [0.128, 0.084, 0.128], [0.0, 0.072, 0.0])
        .block(stock::LIME, [0.132, 0.006, 0.132], [0.0, 0.115, 0.0])
        .block(paint, [0.128, 0.058, 0.128], [0.0, 0.146, 0.0])
        .block(metal, [0.142, 0.018, 0.142], [0.0, 0.180, 0.0])
        .block(dark, [0.070, 0.010, 0.006], [0.0, 0.038, 0.064]);
    for x in [-0.065f32, 0.065] {
        w.block(dark, [0.004, 0.012, 0.044], [x, 0.085, 0.0]).block(
            dark,
            [0.004, 0.012, 0.044],
            [x, 0.150, 0.0],
        );
    }
    let one = bee(dark);
    for (at, turn) in [
        ([0.026f32, 0.199, 0.030], 0.6f32),
        ([-0.034, 0.199, -0.024], 2.4),
        ([0.020, 0.042, 0.082], 3.4),
    ] {
        w.put(&one, Vec3::from(at), Quat::from_rotation_y(turn));
    }
    w
}

/// A bee as large as one's thumb, its head to `+Z`, its feet a centimetre
/// under it.
pub(crate) fn bee(dark: Coat) -> Work {
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    w.drum(GAY[0], [0.012, 0.020], [0.0; 3], ahead, 0.15)
        .drum(dark, [0.0128, 0.006], [0.0, 0.0, -0.002], ahead, 0.0)
        .drum(dark, [0.009, 0.012], [0.0, 0.001, 0.014], ahead, 0.4)
        .drum(
            dark,
            [0.010, 0.010],
            [0.0, 0.0, -0.014],
            along(Vec3::NEG_Z),
            0.7,
        );
    for e in [-1.0f32, 1.0] {
        w.sheet_turned(
            stock::LIME,
            &[[0.0, 0.0], [0.010, 0.012], [0.004, 0.030], [-0.008, 0.024]],
            [e * 0.004, 0.009, 0.002],
            fp4(Quat::from_rotation_z(e * -0.95) * Quat::from_rotation_x(-0.35)),
        );
    }
    w
}

/// A traffic cone, `high`, with its white band.
pub(crate) fn cone(dark: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let r = high * 0.30;
    let part = |from: f32, to: f32| {
        let (a, b) = (r * (1.0 - from * 0.86), r * (1.0 - to * 0.86));
        (
            [a, high * (to - from)],
            high * (from + to) / 2.0,
            1.0 - b / a,
        )
    };
    w.block(dark, [r * 2.7, 0.012, r * 2.7], [0.0, 0.006, 0.0]);
    for (from, to, coat) in [
        (0.0f32, 0.42f32, SIGNAL),
        (0.42, 0.66, stock::LIME),
        (0.66, 1.0, SIGNAL),
    ] {
        let (size, y, taper) = part(from, to);
        // Each is let into the one under it.
        let size = [size[0], size[1] + 0.006];
        w.drum(coat, size, [0.0, y + 0.008, 0.0], UPRIGHT, taper);
    }
    w
}

/// A fish as long as a boast, lying on its belly, its head to `+Z`.
pub(crate) fn big_fish(dark: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let l = long;
    let scales = Coat::new([0.36, 0.48, 0.54], 0.35);
    let belly = Coat::new([0.78, 0.76, 0.70], 0.45);
    let y = l * 0.115;
    let turn = |a: f32| fp4(Quat::from_rotation_x(a));
    w.stump(
        scales,
        [l * 0.13, l * 0.40, l * 0.22],
        [0.0, y, -l * 0.02],
        turn(-FRAC_PI_2),
        0.55,
    )
    .stump(
        scales,
        [l * 0.13, l * 0.24, l * 0.22],
        [0.0, y, l * 0.295],
        turn(FRAC_PI_2),
        0.62,
    )
    .block(
        belly,
        [l * 0.10, l * 0.020, l * 0.42],
        [0.0, l * 0.008, l * 0.10],
    )
    .sheet_turned(
        scales,
        &[
            [0.0, -l * 0.045],
            [l * 0.17, -l * 0.15],
            [l * 0.12, 0.0],
            [l * 0.17, l * 0.15],
            [0.0, l * 0.045],
        ],
        [0.0, y, -l * 0.20],
        fp4(Quat::from_rotation_y(FRAC_PI_2)),
    )
    .sheet_turned(
        dark,
        &[
            [-l * 0.13, 0.0],
            [l * 0.13, 0.0],
            [l * 0.10, l * 0.045],
            [-l * 0.05, l * 0.100],
        ],
        [0.0, y + l * 0.080, l * 0.08],
        fp4(Quat::from_rotation_y(FRAC_PI_2)),
    );
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::LIME,
            [l * 0.024, l * 0.030],
            [e * l * 0.044, y + l * 0.030, l * 0.325],
            along(Vec3::X),
            0.0,
        )
        .drum(
            dark,
            [l * 0.013, l * 0.036],
            [e * l * 0.044, y + l * 0.030, l * 0.325],
            along(Vec3::X),
            0.0,
        );
    }
    w
}

/// A pair of rubber boots, their toes to `+Z`.
pub(crate) fn boots(rubber: Coat, sole: Coat) -> Work {
    let mut w = Work::new();
    for (x, turn) in [(-0.032f32, 0.12f32), (0.032, -0.18)] {
        let mut one = Work::new();
        one.block(sole, [0.044, 0.010, 0.106], [0.0, 0.005, 0.016])
            .stump(
                rubber,
                [0.042, 0.034, 0.100],
                [0.0, 0.026, 0.016],
                UPRIGHT,
                0.22,
            )
            .drum(rubber, [0.025, 0.110], [0.0, 0.092, -0.014], UPRIGHT, 0.0)
            .drum(sole, [0.027, 0.012], [0.0, 0.144, -0.014], UPRIGHT, 0.0);
        w.put(&one, Vec3::X * x, Quat::from_rotation_y(turn));
    }
    w
}

/// A fishing rod `long` up along its Y, its reel to `+Z` near its foot.
pub(crate) fn fishing_rod(dark: Coat, long: f32) -> Work {
    let mut w = Work::new();
    w.rod(stock::CORK, [0.0; 3], [0.0, long * 0.20, 0.0], 0.011, 0.0)
        .rod(
            Coat::new([0.52, 0.30, 0.10], 0.45),
            [0.0, long * 0.19, 0.0],
            [0.0, long, 0.0],
            0.007,
            0.55,
        )
        .drum(
            stock::BRASS,
            [0.022, 0.020],
            [0.0, long * 0.16, 0.026],
            along(Vec3::X),
            0.0,
        )
        .drum(
            dark,
            [0.008, 0.030],
            [0.0, long * 0.16, 0.026],
            along(Vec3::X),
            0.0,
        );
    for y in [0.44f32, 0.68, 0.90] {
        w.block(stock::BRASS, [0.008, 0.010, 0.018], [0.0, long * y, 0.007]);
    }
    w
}

/// A landing net, its handle's foot at the origin and its bag at `+Y`.
pub(crate) fn landing_net(wood: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let r = long * 0.22;
    let hoop: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let a = TAU * i as f32 / 8.0 + PI / 8.0;
            [r * a.cos(), long - r + r * a.sin()]
        })
        .collect();
    w.rod(
        wood,
        [0.0; 3],
        [0.0, long - 2.0 * r + 0.006, 0.0],
        0.009,
        0.0,
    )
    .ring(wood, &hoop, 0.010, 0.010, 0.0);
    for i in 0..4 {
        let t = (i as f32 - 1.5) * r * 0.46;
        w.block(stock::HEMP, [0.004, 1.75 * r, 0.004], [t, long - r, -0.004])
            .block(
                stock::HEMP,
                [1.75 * r, 0.004, 0.004],
                [0.0, long - r + t, -0.004],
            );
    }
    w
}

/// A beach ball `r` round that lies on the ground, in gores of three
/// colours.
pub(crate) fn beach_ball(r: f32) -> Work {
    let mut w = Work::new();
    let mut gore = Work::new();
    // Seen from the side a gore is three flat sheets, from its pole down.
    let at = |up: f32| [r * up.cos(), r * up.sin()];
    let half = (PI / 8.0).tan();
    let ups = [1.45f32, 0.80, 0.0, -0.80, -1.45];
    for (i, coat) in [stock::LIME, GAY[2], GAY[0], GAY[1]]
        .into_iter()
        .enumerate()
    {
        let mut one = Work::new();
        for pair in ups.windows(2) {
            let [[x0, y0], [x1, y1]] = [at(pair[0]), at(pair[1])];
            let down = Vec3::new(x1 - x0, y1 - y0, 0.0);
            let long = down.length() / 2.0;
            let out = Vec3::new(-down.y, down.x, 0.0).normalize();
            one.sheet_turned(
                coat,
                &[
                    [-x1 * half, -long],
                    [x1 * half, -long],
                    [x0 * half, long],
                    [-x0 * half, long],
                ],
                [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0],
                faced(-down.normalize(), out),
            );
        }
        for k in [0.0f32, 4.0] {
            gore.put(
                &one,
                Vec3::ZERO,
                Quat::from_rotation_y(TAU * (i as f32 + k) / 8.0),
            );
        }
    }
    w.put(&gore, Vec3::Y * r * 0.985, Quat::from_rotation_z(0.42));
    w.drum(
        stock::LIME,
        [r * 0.30, r * 0.30],
        [0.0, r * 0.16, 0.0],
        UPRIGHT,
        0.0,
    );
    w
}

/// A hamper with its lid ajar, a loaf and a bottle looking out of it.
pub(crate) fn hamper(cloth: Coat) -> Work {
    let wicker = Coat::new([0.50, 0.33, 0.14], 0.92);
    let mut w = Work::new();
    w.stump(
        wicker,
        [0.180, 0.090, 0.120],
        [0.0, 0.045, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.08,
    );
    for y in [0.024f32, 0.056, 0.088] {
        w.block(wicker.shade(0.62), [0.184, 0.008, 0.124], [0.0, y, 0.0]);
    }
    w.block(cloth, [0.150, 0.014, 0.100], [0.0, 0.092, 0.004])
        .block_turned(
            wicker,
            [0.184, 0.012, 0.124],
            [0.0, 0.146, -0.076],
            fp4(Quat::from_rotation_x(-1.90)),
        )
        .drum(
            Coat::new([0.62, 0.38, 0.14], 0.9),
            [0.022, 0.120],
            [-0.026, 0.112, 0.010],
            fp4(Quat::from_rotation_z(1.25)),
            0.15,
        )
        .drum(
            GAY[3].shade(0.6),
            [0.016, 0.060],
            [0.056, 0.116, 0.012],
            fp4(Quat::from_rotation_z(-0.35)),
            0.0,
        )
        .drum(
            GAY[3].shade(0.6),
            [0.007, 0.034],
            [0.0705, 0.1555, 0.012],
            fp4(Quat::from_rotation_z(-0.35)),
            0.0,
        );
    w
}

/// A parasol, furled and tied, up along its Y from its foot.
pub(crate) fn parasol(cloth: [Coat; 2], wood: Coat, long: f32) -> Work {
    let mut w = Work::new();
    w.rod(wood, [0.0; 3], [0.0, long, 0.0], 0.008, 0.0);
    let (foot, top) = (long * 0.36, long * 0.94);
    for (i, coat) in cloth.into_iter().enumerate() {
        w.block_turned(
            coat,
            [0.046, top - foot, 0.046],
            [0.0, (foot + top) / 2.0, 0.0],
            fp4(Quat::from_rotation_y(i as f32 * PI / 4.0)),
        );
    }
    w.block(
        stock::HEMP,
        [0.056, 0.012, 0.056],
        [0.0, foot + (top - foot) * 0.35, 0.0],
    );
    w
}

/// A flying cap of leather with its goggles pushed up, on whatever sticks up
/// through the origin.
pub(crate) fn flying_cap(leather: Coat, glass: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.drum(leather, [0.040, 0.034], [0.0, 0.004, 0.0], UPRIGHT, 0.10)
        .drum(leather, [0.036, 0.022], [0.0, 0.031, 0.0], UPRIGHT, 0.55)
        .block(leather.shade(0.7), [0.086, 0.012, 0.086], [0.0, 0.010, 0.0]);
    for e in [-1.0f32, 1.0] {
        w.block(leather, [0.010, 0.050, 0.028], [e * 0.038, -0.030, 0.0])
            .drum(
                metal,
                [0.017, 0.014],
                [e * 0.018, 0.014, 0.040],
                along(Vec3::Z),
                0.0,
            )
            .drum(
                glass,
                [0.013, 0.018],
                [e * 0.018, 0.014, 0.040],
                along(Vec3::Z),
                0.0,
            );
    }
    w
}

/// A suitcase on its side, strapped, `0.21` wide.
pub(crate) fn suitcase(hide: Coat, strap: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.block(hide, [0.210, 0.066, 0.140], [0.0, 0.033, 0.0])
        .block(strap, [0.214, 0.006, 0.144], [0.0, 0.040, 0.0])
        .block(strap, [0.060, 0.010, 0.012], [0.0, 0.030, 0.082]);
    for x in [-0.060f32, 0.060] {
        w.block(strap, [0.018, 0.071, 0.146], [x, 0.033, 0.0])
            .block(metal, [0.014, 0.016, 0.006], [x, 0.036, 0.074]);
    }
    for x in [-0.026f32, 0.026] {
        w.block(strap, [0.008, 0.010, 0.020], [x, 0.030, 0.076]);
    }
    w
}

/// A pannier that hangs on a wall that looks to `+Z`, its flap buckled over.
pub(crate) fn pannier(hide: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.block(hide, [0.190, 0.130, 0.050], [0.0, -0.065, 0.025])
        .block_turned(
            hide.shade(0.72),
            [0.198, 0.080, 0.010],
            [0.0, -0.036, 0.052],
            fp4(Quat::from_rotation_x(-0.06)),
        );
    for x in [-0.052f32, 0.052] {
        w.block(stock::CORK, [0.016, 0.108, 0.006], [x, -0.052, 0.059])
            .block(metal, [0.022, 0.018, 0.010], [x, -0.084, 0.060]);
    }
    w
}

/// A gramophone: its box, the record, and the horn that looks to `+Z`.
pub(crate) fn gramophone(wood: Coat, dark: Coat) -> Work {
    let mut w = Work::new();
    let mouth = Vec3::new(0.0, 0.52, 1.0).normalize();
    let neck = Vec3::new(0.0, 0.150, -0.036);
    w.block(wood, [0.130, 0.058, 0.130], [0.0, 0.029, 0.0])
        .block(wood.shade(0.7), [0.140, 0.010, 0.140], [0.0, 0.005, 0.0])
        .drum(dark, [0.052, 0.008], [0.0, 0.063, 0.006], UPRIGHT, 0.0)
        .drum(CRIMSON, [0.018, 0.010], [0.0, 0.063, 0.006], UPRIGHT, 0.0)
        .rod(
            stock::BRASS,
            [0.060, 0.034, 0.0],
            [0.092, 0.034, 0.0],
            0.005,
            0.0,
        )
        .rod(
            stock::BRASS,
            [0.092, 0.036, 0.0],
            [0.092, 0.004, 0.0],
            0.005,
            0.0,
        )
        .rod(
            stock::BRASS,
            [0.0, 0.056, -0.050],
            neck.to_array(),
            0.009,
            0.0,
        );
    let mut at = neck;
    for (r, long, narrow) in [
        (0.030f32, 0.080f32, 0.62f32),
        (0.062, 0.060, 0.50),
        (0.092, 0.024, 0.32),
    ] {
        // A drum narrows upward: its foot is the wide end, to the mouth.
        w.drum(
            stock::BRASS,
            [r, long],
            (at + mouth * long / 2.0).to_array(),
            along(-mouth),
            narrow,
        );
        at += mouth * (long - 0.002);
    }
    w.drum(
        dark,
        [0.074, 0.006],
        (at + mouth * 0.001).to_array(),
        along(mouth),
        0.0,
    );
    w
}

/// A parasol put up, `r` out from its stick, in eight gores of two coats by
/// turns, on a stick `high`.
pub(crate) fn open_parasol(cloth: [Coat; 2], wood: Coat, r: f32, high: f32) -> Work {
    let mut w = Work::new();
    w.rod(wood, [0.0; 3], [0.0, high + 0.024, 0.0], 0.007, 0.0);
    let drop = r * 0.42;
    let half = r * (PI / 8.0).tan();
    let long = (r * r + drop * drop).sqrt();
    let way = Vec3::new(r, -drop, 0.0) / long;
    for i in 0..8 {
        let turn = Quat::from_rotation_y(TAU * i as f32 / 8.0);
        let mut one = Work::new();
        one.sheet_turned(
            cloth[i % 2],
            &[[-half, -long], [half, -long], [0.0, 0.0]],
            [0.0, high, 0.0],
            faced(-way, Vec3::new(-way.y, way.x, 0.0)),
        );
        w.put(&one, Vec3::ZERO, turn);
    }
    w
}

/// A nest of sticks and the stork who has not noticed, looking to `+Z`.
pub(crate) fn stork(dark: Coat) -> Work {
    let mut w = Work::new();
    let twig = Coat::new([0.32, 0.22, 0.12], 0.95);
    for i in 0..9 {
        let a = TAU * i as f32 / 9.0;
        let (s, c) = a.sin_cos();
        let turn = Quat::from_rotation_y(-a + 0.35) * Quat::from_rotation_x(0.10);
        w.block_turned(
            [twig, twig.shade(1.4), twig.shade(0.7)][i % 3],
            [0.030, 0.034, 0.090],
            [0.076 * c, 0.018 + 0.004 * (i % 2) as f32, 0.076 * s],
            fp4(turn),
        );
    }
    w.drum(
        twig.shade(0.7),
        [0.072, 0.020],
        [0.0, 0.010, 0.0],
        UPRIGHT,
        0.0,
    );
    for (x, z) in [(0.034f32, 0.022f32), (0.040, -0.016)] {
        w.drum(FLEECE, [0.015, 0.034], [x, 0.032, z], UPRIGHT, 0.45);
    }
    let red = GAY[2];
    for x in [-0.022f32, 0.006] {
        w.rod(
            red,
            [x - 0.012, 0.012, -0.006],
            [x - 0.012, 0.130, -0.010],
            0.005,
            0.0,
        );
    }
    let body = Vec3::new(-0.018, 0.160, -0.012);
    let lie = Quat::from_rotation_x(1.25);
    w.drum(stock::LIME, [0.038, 0.100], body.to_array(), fp4(lie), 0.30)
        .drum(
            dark,
            [0.034, 0.060],
            (body - lie * Vec3::Y * 0.068).to_array(),
            fp4(lie * Quat::from_rotation_x(PI)),
            0.70,
        )
        .rod(
            stock::LIME,
            (body + lie * Vec3::Y * 0.036).to_array(),
            [-0.018, 0.246, 0.046],
            0.014,
            0.25,
        )
        .put(
            &ball(stock::LIME, 0.021),
            Vec3::new(-0.018, 0.252, 0.050),
            Quat::IDENTITY,
        )
        .rod(
            red,
            [-0.018, 0.250, 0.064],
            [-0.018, 0.226, 0.138],
            0.008,
            0.7,
        );
    for e in [-1.0f32, 1.0] {
        w.sheet_turned(
            dark,
            &[
                [-0.034, 0.016],
                [0.040, 0.012],
                [0.030, -0.018],
                [-0.074, -0.012],
            ],
            [-0.018 + e * 0.038, 0.160, -0.030],
            fp4(Quat::from_rotation_y(e * -FRAC_PI_2) * Quat::from_rotation_z(e * 0.12)),
        )
        .block(
            dark,
            [0.005, 0.006, 0.006],
            [-0.018 + e * 0.017, 0.257, 0.056],
        );
    }
    w
}

/// Balloons on their strings, tied together at the origin, up to `high`.
pub(crate) fn balloons(high: f32) -> Work {
    let mut w = Work::new();
    for (i, (x, z, up)) in [
        (-0.085f32, 0.020f32, 0.86f32),
        (0.075, 0.050, 0.94),
        (0.010, -0.085, 0.80),
        (0.000, -0.010, 1.00),
    ]
    .into_iter()
    .enumerate()
    {
        let (r, coat) = (0.058, GAY[[2usize, 0, 1, 3][i]]);
        let foot = Vec3::new(x, high * up - 2.3 * r, z);
        w.rod(stock::HEMP, [0.0; 3], foot.to_array(), 0.0025, 0.0)
            .drum(
                coat,
                [r * 0.72, r * 0.90],
                (foot + Vec3::Y * r * 0.42).to_array(),
                fp4(Quat::from_rotation_x(PI)),
                0.80,
            )
            .drum(
                coat,
                [r, r * 0.62],
                (foot + Vec3::Y * r * 1.14).to_array(),
                fp4(Quat::from_rotation_x(PI)),
                0.28,
            )
            .drum(
                coat,
                [r, r * 0.80],
                (foot + Vec3::Y * r * 1.82).to_array(),
                UPRIGHT,
                0.48,
            );
    }
    w.block(stock::HEMP, [0.018, 0.020, 0.018], [0.0, 0.004, 0.0]);
    w
}

/// A windscreen of three panes, `wide` and `high`, its foot at the origin,
/// leaning back from the wind to `+Z`: the frame, and the light in it.
pub(crate) fn windscreen(frame: Coat, glint: Coat, [wide, high]: [f32; 2]) -> Work {
    let mut w = Work::new();
    let (a, b) = (wide * 0.29, wide * 0.50);
    let (back, lean) = (wide * 0.30, high * 0.45);
    let foot = [[-b, -back], [-a, 0.0], [a, 0.0], [b, -back]];
    // Its two outer feet go down over the round of the decking.
    let down = [0.034f32, 0.014, 0.014, 0.034];
    let mut at = down.into_iter();
    let low = foot.map(|[x, z]| Vec3::new(x, -at.next().unwrap_or(0.0), z));
    let top = foot.map(|[x, z]| Vec3::new(x * 0.90, high, z - lean));
    for i in 0..4 {
        w.bar(frame, low[i].to_array(), top[i].to_array(), 0.008);
        if i < 3 {
            w.bar(frame, top[i].to_array(), top[i + 1].to_array(), 0.009)
                .bar(frame, low[i].to_array(), low[i + 1].to_array(), 0.012);
            // A slant of light in each pane.
            let on = |x: f32, y: f32| {
                let (l, t) = (low[i].lerp(low[i + 1], x), top[i].lerp(top[i + 1], x));
                l.lerp(t, y)
            };
            let n = if i == 1 { 0.18 } else { 0.24 };
            sheet_through(
                &mut w,
                glint,
                [
                    on(0.30, 0.03),
                    on(0.30 + n, 0.03),
                    on(0.52 + n, 0.97),
                    on(0.52, 0.97),
                ],
            );
        }
    }
    w
}

/// What a radial's cylinder shows, on its Y from the crankcase: `n` fins
/// over `long` at the radius `r`, two push rods before it, the head's cover
/// and its lead. `+Z` is ahead.
pub(crate) fn radial_cylinder([metal, dark]: [Coat; 2], r: f32, long: f32, n: usize) -> Work {
    let mut w = fins(metal, r * 0.95, long * 0.62, n);
    for x in [-0.45f32, 0.45] {
        w.rod(
            metal,
            [r * x * 0.7, -long * 0.60, r * 1.15],
            [r * x, long * 0.42, r * 0.95],
            r * 0.14,
            0.0,
        );
    }
    w.block(
        dark,
        [r * 1.5, long * 0.16, r * 1.7],
        [0.0, long * 0.42, r * 0.10],
    )
    .drum(
        stock::BRASS,
        [r * 0.18, r * 0.5],
        [0.0, long * 0.20, r * 1.35],
        along(Vec3::Z),
        0.0,
    );
    w
}

/// A telescope on its fork, looking up and to `+Z`.
pub(crate) fn telescope(tube: Coat, dark: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let look = Vec3::new(0.0, 0.62, 1.0).normalize();
    let r = long * 0.16;
    let mid = Vec3::Y * long * 0.42;
    w.drum(
        dark,
        [long * 0.20, long * 0.05],
        [0.0, long * 0.025, 0.0],
        UPRIGHT,
        0.1,
    );
    for e in [-1.0f32, 1.0] {
        w.block(
            dark,
            [long * 0.07, long * 0.44, long * 0.11],
            [e * (r + long * 0.024), long * 0.24, 0.0],
        );
    }
    let at = |t: f32| (mid + look * long * t).to_array();
    w.drum(tube, [r, long * 0.84], at(0.05), along(look), 0.0)
        .drum(dark, [r * 1.08, long * 0.05], at(0.46), along(look), 0.0)
        .drum(
            stock::BRASS,
            [r * 1.08, long * 0.05],
            at(-0.34),
            along(look),
            0.0,
        )
        .drum(
            stock::SHADE,
            [r * 0.88, long * 0.02],
            at(0.48),
            along(look),
            0.0,
        )
        .drum(dark, [r * 0.34, long * 0.14], at(-0.43), along(look), 0.0);
    let up = Vec3::X.cross(look) * -1.0;
    let finder = mid + up * r * 1.42;
    w.drum(
        dark,
        [r * 0.28, long * 0.36],
        (finder - look * long * 0.08).to_array(),
        along(look),
        0.0,
    )
    .block(
        dark,
        [long * 0.02, r * 0.8, long * 0.03],
        (mid + up * r * 1.05 - look * long * 0.08).to_array(),
    );
    w
}

/// A model of a ringed world on its stand.
pub(crate) fn ringed_world(metal: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let mid = Vec3::Y * r * 1.75;
    let tilt = Quat::from_rotation_z(0.42);
    w.drum(
        metal,
        [r * 0.62, r * 0.16],
        [0.0, r * 0.08, 0.0],
        UPRIGHT,
        0.2,
    )
    .rod(
        metal,
        [0.0; 3],
        (mid - Vec3::Y * r * 0.80).to_array(),
        r * 0.10,
        0.0,
    )
    .put(&ball(Coat::new([0.80, 0.46, 0.16], 0.6), r), mid, tilt)
    .drum(
        Coat::new([0.88, 0.72, 0.46], 0.6),
        [r * 1.02, r * 0.18],
        mid.to_array(),
        fp4(tilt),
        0.0,
    );
    let mut band = Work::new();
    for (i, (inner, outer)) in [(1.32f32, 1.62f32), (1.68, 1.86)].into_iter().enumerate() {
        let coat = [stock::BRASS, stock::LIME][i];
        let half = (PI / 12.0).tan();
        let mut one = Work::new();
        one.block(
            coat,
            [2.0 * outer * r * half, r * 0.05, (outer - inner) * r],
            [0.0, 0.0, (inner + outer) / 2.0 * r],
        );
        band.round(&one, 12, 0.0);
    }
    w.put(&band, mid, tilt);
    for i in 0..3 {
        let a = tilt * Quat::from_rotation_y(TAU * i as f32 / 3.0) * Vec3::X;
        w.rod(
            metal,
            (mid + a * r * 0.96).to_array(),
            (mid + a * r * 1.80).to_array(),
            r * 0.04,
            0.0,
        );
    }
    w
}

/// A tray of seedlings under a glass lid propped open, its length along X.
pub(crate) fn seed_tray(wood: Coat, glint: Coat, [long, wide]: [f32; 2]) -> Work {
    let mut w = Work::new();
    let h = 0.040;
    w.block(wood, [long, h, wide], [0.0, h / 2.0, 0.0]).block(
        Coat::new([0.14, 0.09, 0.05], 0.95),
        [long - 0.014, 0.008, wide - 0.014],
        [0.0, h + 0.001, 0.0],
    );
    let mut one = Work::new();
    let green = Coat::new([0.24, 0.50, 0.12], 0.85);
    for turn in [0.4f32, 2.0] {
        one.sheet_turned(
            green,
            &[
                [-0.018, 0.024],
                [0.0, 0.0],
                [0.018, 0.024],
                [0.010, 0.046],
                [-0.010, 0.046],
            ],
            [0.0; 3],
            fp4(Quat::from_rotation_y(turn)),
        );
    }
    let n = ((long - 0.02) / 0.042).floor() as usize;
    for i in 0..n {
        for j in 0..2 {
            let x = (i as f32 + 0.5 - n as f32 / 2.0) * 0.042;
            let z = (j as f32 - 0.5) * wide * 0.46;
            w.put(
                &one,
                Vec3::new(x, h, z),
                Quat::from_rotation_y((i * 2 + j) as f32 * 0.9),
            );
        }
    }
    // The lid: four bars, and two slants of light.
    let lean = Quat::from_rotation_x(-0.62);
    let foot = Vec3::new(0.0, h + 0.002, -wide / 2.0);
    let on = |x: f32, z: f32| foot + lean * Vec3::new(x, 0.0, z);
    let (x, z) = (long / 2.0 - 0.005, wide);
    for (a, b) in [
        (on(-x, 0.0), on(x, 0.0)),
        (on(-x, z), on(x, z)),
        (on(-x, 0.0), on(-x, z)),
        (on(x, 0.0), on(x, z)),
        (on(0.0, 0.0), on(0.0, z)),
    ] {
        w.bar(stock::LIME, a.to_array(), b.to_array(), 0.008);
    }
    for a in [-0.36f32, 0.12] {
        sheet_through(
            &mut w,
            glint,
            [
                on(a * long, 0.008),
                on((a + 0.08) * long, 0.008),
                on((a + 0.20) * long, z - 0.008),
                on((a + 0.12) * long, z - 0.008),
            ],
        );
    }
    w.rod(
        stock::HEMP,
        [x - 0.010, h, wide * 0.30],
        on(x - 0.010, z * 0.78).to_array(),
        0.004,
        0.0,
    );
    w
}

/// A courier's box with rounded shoulders, a lid and one broad stripe.
pub(crate) fn courier_box(paint: Coat, dark: Coat, s: f32) -> Work {
    let mut w = Work::new();
    w.block(paint, [s, s * 0.78, s], [0.0, s * 0.39, 0.0])
        .stump(paint, [s, s * 0.12, s], [0.0, s * 0.84, 0.0], UPRIGHT, 0.16)
        .block(
            stock::LIME,
            [s * 1.03, s * 0.16, s * 1.03],
            [0.0, s * 0.42, 0.0],
        )
        .block(dark, [s * 1.02, s * 0.03, s * 1.02], [0.0, s * 0.77, 0.0])
        .block(dark, [s * 0.40, s * 0.06, s * 0.08], [0.0, s * 0.92, 0.0]);
    w
}

/// A loudspeaker as high as `high`, its cones to `+Z`.
pub(crate) fn loudspeaker(case: Coat, cone: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let (h, wide) = (high, high * 0.66);
    let ahead = along(Vec3::Z);
    w.block(case, [wide, h, h * 0.62], [0.0, h / 2.0, 0.0])
        .block(cone, [wide + 0.004, 0.006, h * 0.63], [0.0, h * 0.97, 0.0]);
    for (y, r) in [(0.32f32, 0.25f32), (0.74, 0.14)] {
        let at = |z: f32| [0.0, h * y, h * z];
        w.drum(stock::LIME, [h * r, 0.008], at(0.312), ahead, 0.0)
            .drum(stock::SHADE, [h * r * 0.84, 0.010], at(0.313), ahead, 0.0)
            .drum(cone, [h * r * 0.36, 0.018], at(0.316), ahead, 0.4);
    }
    w
}

/// A mirror ball on its cord under a hook at the origin.
pub(crate) fn mirror_ball(metal: Coat, glint: Coat, r: f32, drop: f32) -> Work {
    let mut w = Work::new();
    let mid = Vec3::NEG_Y * (drop + r);
    w.rod(
        metal,
        [0.0, 0.006, 0.0],
        [0.0, -drop - r * 0.1, 0.0],
        0.004,
        0.0,
    );
    // What the glass is stuck to.
    w.put(&ball(stock::SHADE, r * 0.98), mid, Quat::IDENTITY);
    let ups = [-1.25f32, -0.75, -0.25, 0.25, 0.75, 1.25];
    for (i, up) in ups.into_iter().enumerate() {
        let (s, c) = up.sin_cos();
        let n = [5usize, 8, 10, 10, 8, 5][i];
        let wide = 2.0 * r * c * (PI / n as f32).tan() * 0.96;
        for j in 0..n {
            let a = TAU * (j as f32 + 0.5 * (i % 2) as f32) / n as f32;
            let out = Vec3::new(c * a.cos(), s, c * a.sin());
            let h = r * 0.23;
            w.sheet_turned(
                if (i * 3 + j) % 4 == 0 { glint } else { metal },
                &[
                    [-wide / 2.0, -h],
                    [wide / 2.0, -h],
                    [wide / 2.0, h],
                    [-wide / 2.0, h],
                ],
                (mid + out * r).to_array(),
                fp4(shown(out)),
            );
        }
    }
    w.drum(
        metal,
        [r * 0.34, 0.014],
        (mid + Vec3::Y * r * 0.96).to_array(),
        UPRIGHT,
        0.0,
    );
    w
}

/// A drum with a coloured shell, its skin up, and two sticks on it.
pub(crate) fn snare(shell: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let h = r * 0.95;
    w.drum(shell, [r, h], [0.0, h / 2.0, 0.0], UPRIGHT, 0.0);
    for y in [0.05f32, 0.95] {
        w.drum(
            stock::BRASS,
            [r * 1.05, h * 0.12],
            [0.0, h * y, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    w.drum(
        stock::LIME,
        [r * 0.94, h * 0.06],
        [0.0, h, 0.0],
        UPRIGHT,
        0.0,
    );
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0;
        w.block(
            stock::BRASS,
            [0.007, h * 0.92, 0.007],
            [r * 1.03 * a.cos(), h / 2.0, r * 1.03 * a.sin()],
        );
    }
    for (x, turn) in [(-0.010f32, 0.5f32), (0.014, 0.9)] {
        w.block_turned(
            stock::CORK,
            [0.008, 0.008, r * 1.7],
            [x, h * 1.03 + 0.003, 0.0],
            fp4(Quat::from_rotation_y(turn)),
        );
    }
    w
}

/// A bicycle that stands along Z, its front wheel to `+Z`, `long` over both.
pub(crate) fn bicycle(paint: Coat, dark: Coat, metal: Coat, long: f32) -> Work {
    let mut w = Work::new();
    let r = long * 0.21;
    let (back, front) = (-long * 0.29, long * 0.29);
    let mut wheel = Work::new();
    let n = 12;
    let mut rim = Work::new();
    let wide = 2.0 * r * (PI / n as f32).tan() + 0.003;
    rim.block(dark, [wide, 0.012, 0.012], [0.0, r - 0.006, 0.0]);
    for i in 0..n {
        wheel.put(
            &rim,
            Vec3::ZERO,
            Quat::from_rotation_z(TAU * i as f32 / n as f32),
        );
    }
    for i in 0..3 {
        wheel.block_turned(
            metal,
            [0.003, 2.0 * r - 0.012, 0.003],
            [0.0; 3],
            fp4(Quat::from_rotation_z(PI * i as f32 / 3.0)),
        );
    }
    wheel.drum(metal, [0.010, 0.022], [0.0; 3], along(Vec3::Z), 0.0);
    for z in [back, front] {
        w.put(
            &wheel,
            Vec3::new(0.0, r, z),
            Quat::from_rotation_y(FRAC_PI_2),
        );
    }
    let at = |y: f32, z: f32| [0.0, long * y, long * z];
    let (hub_b, hub_f) = ([0.0, r, back], [0.0, r, front]);
    let (crank, saddle, head) = (at(0.19, -0.04), at(0.44, -0.12), at(0.44, 0.19));
    for (a, b) in [
        (hub_b, crank),
        (hub_b, at(0.40, -0.11)),
        (crank, saddle),
        (crank, at(0.37, 0.205)),
        (at(0.40, -0.11), head),
        (hub_f, head),
        (head, at(0.52, 0.17)),
    ] {
        w.bar(paint, a, b, 0.011);
    }
    w.block(dark, [0.030, 0.014, long * 0.13], at(0.455, -0.13))
        .block(metal, [long * 0.24, 0.010, 0.010], at(0.52, 0.17))
        .drum(metal, [long * 0.050, 0.010], crank, along(Vec3::X), 0.0);
    for e in [-1.0f32, 1.0] {
        w.block(
            dark,
            [0.030, 0.015, 0.015],
            [e * long * 0.11, long * 0.52, long * 0.165],
        );
    }
    // Its basket, with a loaf in it.
    w.stump(
        stock::CORK,
        [long * 0.17, long * 0.13, long * 0.13],
        at(0.46, 0.285),
        fp4(Quat::from_rotation_x(PI)),
        0.2,
    )
    .block(
        Coat::new([0.62, 0.38, 0.14], 0.9),
        [long * 0.05, long * 0.13, long * 0.05],
        at(0.54, 0.285),
    );
    w
}

/// A sofa for two that looks to `+Z`, `wide` over its arms.
pub(crate) fn sofa(cloth: Coat, cushion: Coat, wood: Coat, wide: f32) -> Work {
    let mut w = Work::new();
    let lean = fp4(Quat::from_rotation_x(-0.18));
    w.block(cloth, [wide, 0.050, 0.140], [0.0, 0.043, 0.0])
        .block_turned(
            cloth,
            [wide - 0.030, 0.150, 0.040],
            [0.0, 0.112, -0.064],
            lean,
        )
        .drum(
            cloth,
            [0.024, wide - 0.030],
            [0.0, 0.186, -0.079],
            along(Vec3::X),
            0.0,
        );
    for e in [-1.0f32, 1.0] {
        let x = e * (wide / 2.0 - 0.018);
        w.block(cloth, [0.036, 0.080, 0.146], [x, 0.084, 0.002])
            .drum(
                cloth,
                [0.022, 0.150],
                [x, 0.124, 0.002],
                along(Vec3::Z),
                0.0,
            )
            .drum(
                cushion,
                [0.012, 0.154],
                [x, 0.124, 0.002],
                along(Vec3::Z),
                0.0,
            )
            .block(
                cloth.shade(1.25),
                [wide / 2.0 - 0.042, 0.030, 0.128],
                [e * (wide / 4.0 - 0.019), 0.080, 0.012],
            );
        for z in [-0.056f32, 0.060] {
            w.stump(
                wood,
                [0.020, 0.022, 0.020],
                [e * (wide / 2.0 - 0.020), 0.010, z],
                fp4(Quat::from_rotation_x(PI)),
                0.3,
            );
        }
    }
    w.block_turned(
        cushion,
        [0.066, 0.066, 0.022],
        [wide * 0.24, 0.130, -0.026],
        fp4(Quat::from_rotation_x(-0.30) * Quat::from_rotation_z(0.72)),
    );
    w
}

/// A standard lamp as high as `high`, its shade fringed. It is not lit.
pub(crate) fn standard_lamp(wood: Coat, shade: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let r = high * 0.23;
    w.drum(wood, [r * 0.75, 0.014], [0.0, 0.007, 0.0], UPRIGHT, 0.2)
        .rod(wood, [0.0; 3], [0.0, high * 0.80, 0.0], 0.007, 0.0)
        .drum(
            shade,
            [r, high * 0.32],
            [0.0, high * 0.84, 0.0],
            UPRIGHT,
            0.42,
        )
        .drum(
            stock::BRASS,
            [r * 1.03, high * 0.035],
            [0.0, high * 0.69, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(stock::BRASS, [0.008, 0.016], [0.0, high, 0.0], UPRIGHT, 0.4)
        .rod(
            stock::BRASS,
            [r * 0.5, high * 0.70, 0.0],
            [r * 0.5, high * 0.52, 0.0],
            0.003,
            0.0,
        );
    w
}

/// A spotted calf that looks to `+Z`, its head up, a bell on its collar.
pub(crate) fn calf(patch: Coat, dark: Coat) -> Work {
    let mut w = Work::new();
    let hair = stock::LIME;
    let nose = Coat::new([0.78, 0.46, 0.42], 0.7);
    w.block(hair, [0.074, 0.076, 0.160], [0.0, 0.128, 0.0])
        .block(patch, [0.078, 0.046, 0.054], [0.0, 0.146, -0.034])
        .block(patch, [0.079, 0.034, 0.036], [0.0, 0.118, 0.048]);
    for x in [-0.025f32, 0.025] {
        for z in [-0.064f32, 0.062] {
            w.block(hair, [0.020, 0.092, 0.022], [x, 0.054, z]).block(
                dark,
                [0.023, 0.018, 0.026],
                [x, 0.009, z + 0.002],
            );
        }
    }
    // The neck, the head and what is on it.
    let up = fp4(Quat::from_rotation_x(0.62));
    let head = Vec3::new(0.0, 0.214, 0.118);
    w.block_turned(hair, [0.042, 0.092, 0.050], [0.0, 0.176, 0.086], up)
        .block_turned(GAY[0], [0.047, 0.014, 0.056], [0.0, 0.176, 0.086], up)
        .drum(
            stock::BRASS,
            [0.013, 0.020],
            [0.0, 0.150, 0.112],
            UPRIGHT,
            0.4,
        )
        .block(hair, [0.048, 0.050, 0.056], head.to_array())
        .block(patch, [0.052, 0.026, 0.040], [0.0, 0.230, 0.112])
        .block(nose, [0.038, 0.032, 0.034], [0.0, 0.204, 0.154])
        .rod(hair, [0.0, 0.152, -0.080], [0.0, 0.078, -0.098], 0.005, 0.0)
        .block(patch, [0.014, 0.026, 0.014], [0.0, 0.072, -0.099]);
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            patch,
            [0.040, 0.018, 0.010],
            [e * 0.038, 0.226, 0.100],
            fp4(Quat::from_rotation_z(e * -0.30)),
        )
        .block(dark, [0.006, 0.012, 0.012], [e * 0.0255, 0.220, 0.130])
        .block(dark, [0.006, 0.006, 0.004], [e * 0.009, 0.208, 0.1715]);
    }
    w
}

/// A milk churn with its lid on.
pub(crate) fn churn(metal: Coat, band: Coat) -> Work {
    let mut w = Work::new();
    w.drum(metal, [0.036, 0.084], [0.0, 0.042, 0.0], UPRIGHT, 0.0)
        .drum(metal, [0.036, 0.026], [0.0, 0.096, 0.0], UPRIGHT, 0.38)
        .drum(metal, [0.023, 0.018], [0.0, 0.116, 0.0], UPRIGHT, 0.0)
        .drum(
            metal.shade(1.2),
            [0.029, 0.010],
            [0.0, 0.127, 0.0],
            UPRIGHT,
            0.15,
        )
        .drum(band, [0.037, 0.012], [0.0, 0.066, 0.0], UPRIGHT, 0.0);
    for e in [-1.0f32, 1.0] {
        w.block(metal, [0.008, 0.026, 0.012], [e * 0.034, 0.100, 0.0]);
    }
    w
}

/// An awning in `n` stripes that hangs by the origin's edge and falls to
/// `+Z`: `wide` across, `[out, down]` at its front, and a scalloped edge.
pub(crate) fn awning(coats: [Coat; 2], wide: f32, [out, down]: [f32; 2], n: usize) -> Work {
    let mut w = Work::new();
    let one = wide / n as f32;
    let edge = one * 0.62;
    for i in 0..n {
        let coat = coats[i % 2];
        let [a, b] = [i, i + 1].map(|i| i as f32 * one - wide / 2.0);
        let at = |x: f32, t: f32| Vec3::new(x, -down * t, out * t);
        sheet_through(
            &mut w,
            coat,
            [at(a, 0.0), at(b, 0.0), at(b, 1.0), at(a, 1.0)],
        );
        w.sheet(
            coat,
            &[
                [a, -down],
                [a, -down - edge * 0.5],
                [(a * 3.0 + b) / 4.0, -down - edge * 0.92],
                [(a + b * 3.0) / 4.0, -down - edge * 0.92],
                [b, -down - edge * 0.5],
                [b, -down],
            ],
            out,
        );
    }
    let bar = |y: f32, z: f32| [[-wide / 2.0, y, z], [wide / 2.0, y, z]];
    for [a, b] in [bar(0.0, 0.0), bar(-down, out)] {
        w.bar(stock::LIME, a, b, 0.010);
    }
    w
}

/// A bass drum on its feet, its skins to `+Z` and `-Z`, `figure` on both.
pub(crate) fn bass_drum(shell: Coat, hoop: Coat, figure: &Work, r: f32) -> Work {
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    let mid = [0.0, r + 0.012, 0.0];
    let deep = r * 0.86;
    w.drum(shell, [r, deep], mid, ahead, 0.0).drum(
        stock::LIME,
        [r * 0.93, deep + 0.012],
        mid,
        ahead,
        0.0,
    );
    for e in [-1.0f32, 1.0] {
        w.drum(
            hoop,
            [r * 1.05, 0.016],
            [0.0, mid[1], e * deep * 0.46],
            ahead,
            0.0,
        )
        .block(hoop, [0.022, 0.040, deep * 0.9], [e * r * 0.62, 0.020, 0.0])
        .put(
            figure,
            Vec3::new(0.0, mid[1], e * (deep / 2.0 + 0.009)),
            Quat::from_rotation_y(if e < 0.0 { PI } else { 0.0 }),
        );
    }
    let mut cord = Work::new();
    let out = r * 1.015;
    cord.bar(
        stock::LIME,
        [0.0, out, -deep * 0.40],
        [out * 0.38, out * 0.925, deep * 0.40],
        0.006,
    )
    .bar(
        stock::LIME,
        [0.0, out, -deep * 0.40],
        [out * -0.38, out * 0.925, deep * 0.40],
        0.006,
    );
    for i in 0..8 {
        let turn = Quat::from_rotation_z(TAU * i as f32 / 8.0);
        w.put(&cord, Vec3::from(mid), turn);
    }
    w
}

/// A tuba that stands on its bow, its bell up and a little to `+Z`.
pub(crate) fn tuba(brass: Coat, dark: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let h = high;
    // The bows, from the bell's throat round and back up to the mouthpiece.
    let bow = |path: &[[f32; 3]], r: f32, w: &mut Work| {
        let path: Vec<Vec3> = path.iter().map(|&p| Vec3::from(p) * h).collect();
        w.line(brass, &path, r * h);
    };
    bow(
        &[
            [0.10, 0.62, 0.0],
            [0.11, 0.20, 0.0],
            [0.07, 0.08, 0.0],
            [0.0, 0.05, 0.0],
            [-0.08, 0.08, 0.0],
            [-0.13, 0.20, 0.0],
            [-0.13, 0.50, 0.0],
            [-0.08, 0.60, 0.0],
            [0.0, 0.62, 0.0],
        ],
        0.045,
        &mut w,
    );
    bow(
        &[
            [0.0, 0.62, 0.03],
            [0.03, 0.40, 0.05],
            [0.0, 0.20, 0.05],
            [-0.06, 0.20, 0.05],
            [-0.06, 0.54, 0.05],
            [-0.14, 0.62, 0.10],
        ],
        0.022,
        &mut w,
    );
    // The bell: two cones and a rim, mouth up.
    let up = Vec3::new(0.10, 1.0, 0.22).normalize();
    let at = |t: f32| (Vec3::new(0.10, 0.60, 0.0) + up * t) * h;
    let over = along(-up);
    w.drum(
        brass,
        [0.115 * h, 0.22 * h],
        at(0.10).to_array(),
        over,
        0.58,
    )
    .drum(
        brass,
        [0.225 * h, 0.17 * h],
        at(0.275).to_array(),
        over,
        0.50,
    )
    .drum(
        brass.shade(1.2),
        [0.232 * h, 0.018 * h],
        at(0.362).to_array(),
        over,
        0.0,
    )
    .drum(
        stock::SHADE,
        [0.200 * h, 0.018 * h],
        at(0.366).to_array(),
        over,
        0.0,
    );
    // The valves, on the bracket that holds them to the bows.
    w.block(
        brass,
        [0.16 * h, 0.03 * h, 0.05 * h],
        [0.0, 0.30 * h, 0.07 * h],
    );
    for i in 0..3 {
        let x = (0.055 - 0.055 * i as f32) * h;
        w.drum(
            brass,
            [0.021 * h, 0.20 * h],
            [x, 0.34 * h, 0.09 * h],
            UPRIGHT,
            0.0,
        )
        .drum(
            stock::LIME,
            [0.012 * h, 0.05 * h],
            [x, 0.46 * h, 0.09 * h],
            UPRIGHT,
            0.0,
        );
    }
    w.drum(
        dark,
        [0.026 * h, 0.03 * h],
        [-0.145 * h, 0.63 * h, 0.11 * h],
        along(Vec3::new(-0.6, 0.4, 0.6).normalize()),
        0.0,
    );
    w
}

/// A music stand with its sheet, which looks to `+Z`.
pub(crate) fn music_stand(dark: Coat, high: f32) -> Work {
    let mut w = Work::new();
    let lean = fp4(Quat::from_rotation_x(-0.42));
    w.rod(dark, [0.0; 3], [0.0, high * 0.86, 0.0], 0.005, 0.0)
        .block_turned(
            dark,
            [high * 0.52, high * 0.32, 0.006],
            [0.0, high * 0.88, 0.0],
            lean,
        )
        .block_turned(
            stock::LIME,
            [high * 0.42, high * 0.27, 0.006],
            [0.0, high * 0.89, 0.005],
            lean,
        );
    for i in 0..4 {
        let y = high * (0.80 + 0.055 * i as f32);
        w.block_turned(
            dark,
            [high * 0.32, 0.004, 0.006],
            [0.0, y, 0.0085 - (y - high * 0.89) * 0.44],
            lean,
        );
    }
    let mut leg = Work::new();
    leg.rod(
        dark,
        [0.0, high * 0.20, 0.0],
        [high * 0.20, 0.002, 0.0],
        0.004,
        0.0,
    );
    w.round(&leg, 3, 0.4);
    w
}

/// A deck chair that looks to `+Z`, its sling in two coats.
pub(crate) fn deck_chair(wood: Coat, cloth: [Coat; 2]) -> Work {
    let mut w = Work::new();
    let half = 0.058;
    let (top, foot) = (Vec3::new(0.0, 0.205, -0.090), Vec3::new(0.0, 0.004, 0.072));
    let (front, back) = (Vec3::new(0.0, 0.092, 0.080), Vec3::new(0.0, 0.004, -0.066));
    for e in [-1.0f32, 1.0] {
        let out = Vec3::X * e * half;
        let inner = Vec3::X * e * (half - 0.012);
        w.bar(wood, (top + out).to_array(), (foot + out).to_array(), 0.011)
            .bar(
                wood,
                (front + inner).to_array(),
                (back + inner).to_array(),
                0.011,
            );
    }
    for (p, x) in [
        (top, half),
        (foot, half),
        (front, half - 0.012),
        (back, half - 0.012),
    ] {
        w.bar(
            wood,
            (p - Vec3::X * x).to_array(),
            (p + Vec3::X * x).to_array(),
            0.010,
        );
    }
    let sag = [
        top,
        Vec3::new(0.0, 0.128, -0.060),
        Vec3::new(0.0, 0.064, -0.014),
        Vec3::new(0.0, 0.060, 0.034),
        front,
    ];
    let one = 2.0 * (half - 0.014) / 5.0;
    for i in 0..5 {
        let x = (i as f32 - 2.0) * one;
        for pair in sag.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let side = Vec3::X * one / 2.0;
            let mid = Vec3::X * x;
            sheet_through(
                &mut w,
                cloth[i % 2],
                [
                    a + mid - side,
                    a + mid + side,
                    b + mid + side,
                    b + mid - side,
                ],
            );
        }
    }
    w
}

/// A round table under a cloth, laid for tea.
pub(crate) fn tea_table(cloth: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.drum(cloth, [0.076, 0.052], [0.0, 0.104, 0.0], UPRIGHT, 0.12)
        .drum(
            cloth.shade(1.15),
            [0.068, 0.006],
            [0.0, 0.131, 0.0],
            UPRIGHT,
            0.0,
        )
        .rod(
            stock::CORK,
            [0.0, 0.004, 0.0],
            [0.0, 0.120, 0.0],
            0.010,
            0.0,
        )
        .drum(stock::CORK, [0.040, 0.012], [0.0, 0.006, 0.0], UPRIGHT, 0.4)
        .put(
            &tea(stock::LIME, metal).scaled(0.80),
            Vec3::new(0.0, 0.133, 0.0),
            Quat::from_rotation_y(0.5),
        );
    w
}

// ---------------------------------------------------------------------------
// Engines
// ---------------------------------------------------------------------------

/// The cooling fins of a cylinder of radius `r` along Y, `n` of them over
/// `long` about the origin.
pub(crate) fn fins(coat: Coat, r: f32, long: f32, n: usize) -> Work {
    let mut w = Work::new();
    let step = long / n as f32;
    for i in 0..n {
        let y = (i as f32 + 0.5) * step - long / 2.0;
        w.drum(coat, [r * 1.34, step * 0.34], [0.0, y, 0.0], UPRIGHT, 0.0);
    }
    w
}

/// A cooling fan about Y: its hub, `n` blades out to `r`, and the ring they
/// run in.
pub(crate) fn fan([metal, dark]: [Coat; 2], r: f32, n: usize) -> Work {
    let mut one = Work::new();
    one.block_turned(
        metal,
        [r * 0.80, 0.004, r * 0.34],
        [r * 0.58, 0.0, 0.0],
        fp4(Quat::from_rotation_x(0.5)),
    );
    let mut w = Work::new();
    w.round(&one, n, 0.0)
        .drum(metal, [r * 0.24, 0.024], [0.0; 3], UPRIGHT, 0.0);
    let mut rim = Work::new();
    let sides = 12;
    let wide = 2.0 * r * (PI / sides as f32).tan() + 0.012;
    rim.block(dark, [0.008, 0.036, wide], [r, 0.0, 0.0]);
    w.round(&rim, sides, 0.0);
    w
}

/// A slate, its stripes over it, `0.130` wide, facing `+Z`.
pub(crate) fn slate(dark: Coat) -> Work {
    let mut w = Work::new();
    w.block(dark, [0.130, 0.090, 0.010], [0.0, 0.045, 0.0])
        .block(stock::LIME, [0.130, 0.024, 0.012], [0.0, 0.102, 0.0])
        .block(stock::LIME, [0.090, 0.006, 0.014], [0.0, 0.060, 0.0])
        .block(stock::LIME, [0.060, 0.006, 0.014], [-0.015, 0.034, 0.0]);
    for i in 0..3 {
        w.block_turned(
            dark,
            [0.018, 0.026, 0.014],
            [-0.042 + 0.042 * i as f32, 0.102, 0.0],
            fp4(Quat::from_rotation_z(0.5)),
        );
    }
    w
}

/// A can of film on its flat, `r` round.
pub(crate) fn film_can(metal: Coat, dark: Coat, r: f32) -> Work {
    let mut w = Work::new();
    let h = r * 0.40;
    w.drum(metal, [r, h], [0.0, h / 2.0, 0.0], UPRIGHT, 0.0)
        .drum(
            dark,
            [r * 0.34, h],
            [0.0, h / 2.0 + 0.003, 0.0],
            UPRIGHT,
            0.0,
        );
    w
}

/// A bale of straw, corded, its length along X.
pub(crate) fn bale(cord: Coat) -> Work {
    let mut w = Work::new();
    w.block(STRAW, [0.190, 0.088, 0.098], [0.0, 0.044, 0.0]);
    for x in [-0.048f32, 0.048] {
        w.block(cord, [0.006, 0.093, 0.103], [x, 0.044, 0.0]);
    }
    for (i, x) in [-0.080f32, -0.020, 0.030, 0.078].into_iter().enumerate() {
        let turn = fp4(Quat::from_rotation_y(0.5 * i as f32) * Quat::from_rotation_z(0.6));
        w.block_turned(
            STRAW,
            [0.004, 0.050, 0.004],
            [x, 0.092, 0.022 - 0.014 * i as f32],
            turn,
        );
    }
    w
}

/// Two poles of bunting: small three-cornered flags on a cord through
/// `path`, in `coats` by turns.
pub(crate) fn bunting(coats: &[Coat], path: &[Vec3], size: f32) -> Work {
    let mut w = Work::new();
    w.line(stock::HEMP, path, 0.0035);
    let mut i = 0;
    for pair in path.windows(2) {
        let run = pair[1] - pair[0];
        let n = ((run.length() / (size * 1.5)).floor() as usize).max(1);
        for j in 0..n {
            let at = pair[0].lerp(pair[1], (j as f32 + 0.5) / n as f32);
            let up = (Vec3::Y - run.normalize() * run.normalize().y).normalize_or(Vec3::Y);
            w.sheet_turned(
                coats[i % coats.len()],
                &[[-size / 2.0, 0.0], [0.0, -size * 1.25], [size / 2.0, 0.0]],
                at.to_array(),
                faced(up, run.cross(up)),
            );
            i += 1;
        }
    }
    w
}

/// What of a load stands for every craft's own timber and cloth.
pub(crate) fn stores(c: &Cabin) -> Kit {
    Kit {
        wood: KRAFT,
        pale: STRAW,
        dark: c.dark,
        cloth: stock::LIME,
    }
}
