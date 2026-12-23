//! A wing, a stabiliser or a fin, for what is painted on it and fixed to it.
//!
//! Every surface an airplane flies by is one flattened sweep: a round section
//! as wide as the chord, drawn a tenth as thick. What lies on one - a rib, a
//! hinge line, a figure, a patch - has to follow its round, and its rings
//! lean with its dihedral or its rake, so nothing is laid by the plan's own
//! numbers: [`Foil`] reads the sweep's rings and answers where a point of the
//! skin is and which way it looks there.
//!
//! A place on it is `[s, t]`: `s` is the drawn metre along the span - `x` on
//! a wing, `y` on a fin - and `t` how far ahead of the middle of its chord,
//! `1` at the leading edge and `-1` at the trailing one. A `side` is `1` for
//! the top of a wing or the port face of a fin, `-1` for the other.

use bevy::math::{Mat3, Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::seeded_defaults::avatar::mood::Mood;
use crate::world_builder::{SpineStation, spine_stations};

use super::super::common::{id_quat, prim, sweep, with_cut};
use super::super::craftwork::air_loads::sheet_through;
use super::super::craftwork::{Coat, Work, device};

/// Which way a surface is thin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Thin {
    /// Up: a wing, a stabiliser.
    Up,
    /// Across her: a fin.
    Across,
}

/// The skin of one flattened sweep, in the drawn frame.
pub(super) struct Foil {
    /// As the sweep takes it: its thin measure divided by `flat`.
    path: Vec<([f32; 3], f32)>,
    rings: Vec<SpineStation>,
    flat: f32,
    thin: Thin,
}

/// How many rings a stretch of a foil is read at.
const SAMPLES: u32 = 5;

/// How far toward an edge a drawing may go: at the very edge the skin turns
/// under.
const EDGE: f32 = 0.985;

impl Foil {
    /// The surface swept through `path`, drawn `flat` as thick as its chord,
    /// its thin measure divided by that already.
    pub(super) fn new(path: &[([f32; 3], f32)], flat: f32, thin: Thin) -> Self {
        let line: Vec<(Vec3, f32)> = path.iter().map(|&(p, r)| (Vec3::from(p), r)).collect();
        Self {
            rings: spine_stations(&line, SAMPLES),
            path: path.to_vec(),
            flat,
            thin,
        }
    }

    /// The scale its node is drawn with.
    fn scale(&self) -> Vec3 {
        match self.thin {
            Thin::Up => Vec3::new(1.0, self.flat, 1.0),
            Thin::Across => Vec3::new(self.flat, 1.0, 1.0),
        }
    }

    fn along(&self, p: Vec3) -> f32 {
        match self.thin {
            Thin::Up => p.x,
            Thin::Across => p.y,
        }
    }

    /// The point of the skin at `[s, t]` on `side`.
    fn on(&self, [s, t]: [f32; 2], side: f32) -> Vec3 {
        let t = t.clamp(-1.0, 1.0);
        let up = match self.thin {
            Thin::Up => Vec3::Y,
            Thin::Across => Vec3::X,
        };
        let points: Vec<Vec3> = self
            .rings
            .iter()
            .map(|ring| {
                let lead = (Vec3::Z - ring.tangent * ring.tangent.z).normalize_or(Vec3::Z);
                let over = (up - ring.tangent * ring.tangent.dot(up)).normalize_or(up);
                let high = (1.0 - t * t).sqrt() * side;
                (ring.pos + (lead * t + over * high) * ring.radius) * self.scale()
            })
            .collect();
        let far = |p: &Vec3| self.along(*p);
        let pair = points
            .windows(2)
            .find(|pair| s <= far(&pair[1]))
            .unwrap_or(&points[points.len() - 2..]);
        let (a, b) = (pair[0], pair[1]);
        let part = (s - far(&a)) / (far(&b) - far(&a)).max(1e-6);
        a.lerp(b, part.clamp(0.0, 1.0))
    }

    /// The way the skin looks there.
    pub(super) fn out(&self, [s, t]: [f32; 2], side: f32) -> Vec3 {
        let t = t.clamp(-0.96, 0.96);
        let fore = self.on([s, t + 0.03], side) - self.on([s, t - 0.03], side);
        let far = self.on([s + 0.01, t], side) - self.on([s - 0.01, t], side);
        let n = fore.cross(far).normalize_or(Vec3::Y);
        let up = match self.thin {
            Thin::Up => Vec3::Y,
            Thin::Across => Vec3::X,
        };
        n * (n.dot(up) * side).signum()
    }

    /// The point `off` over the skin at `[s, t]`.
    pub(super) fn at(&self, p: [f32; 2], side: f32, off: f32) -> Vec3 {
        self.on(p, side) + self.out(p, side) * off
    }

    /// Half the chord at `s`.
    pub(super) fn half_chord(&self, s: f32) -> f32 {
        self.on([s, 1.0], 1.0).distance(self.on([s, -1.0], 1.0)) / 2.0
    }

    /// The steps from `a` to `b` whose pieces of the round are even: `n` of
    /// them, both ends with them.
    fn steps(a: [f32; 2], b: [f32; 2], n: usize) -> Vec<[f32; 2]> {
        let [from, to] = [a[1], b[1]].map(|t| t.clamp(-EDGE, EDGE).asin());
        (0..=n)
            .map(|i| {
                let part = i as f32 / n as f32;
                let t = (from + (to - from) * part).sin();
                // As far along the span as across the chord, so that a
                // slanting line is a straight one seen from above.
                let run = b[1] - a[1];
                let share = if run.abs() > 1e-4 {
                    (t - a[1]) / run
                } else {
                    part
                };
                [a[0] + (b[0] - a[0]) * share.clamp(0.0, 1.0), t]
            })
            .collect()
    }

    /// A strip `[wide, thick]` from `a` to `b` in `n` flat pieces, its middle
    /// `off` over the skin.
    pub(super) fn line(
        &self,
        w: &mut Work,
        coat: Coat,
        [a, b]: [[f32; 2]; 2],
        side: f32,
        size: [f32; 2],
        (n, off): (usize, f32),
    ) {
        for pair in Self::steps(a, b, n).windows(2) {
            let [p, q] = [pair[0], pair[1]].map(|p| self.at(p, side, off));
            let run = (q - p).normalize_or(Vec3::Z) * size[1] * 0.4;
            let mid = [
                (pair[0][0] + pair[1][0]) / 2.0,
                (pair[0][1] + pair[1][1]) / 2.0,
            ];
            w.strip(coat, [p - run, q + run], size, self.out(mid, side));
        }
    }

    /// The field between the edge from `a` to `b` and the one from `d` to
    /// `c`, in `n` flat sheets that follow the round from the first edge to
    /// the second: a painted chevron, a scallop, a patch.
    pub(super) fn field(
        &self,
        w: &mut Work,
        coat: Coat,
        [a, b, c, d]: [[f32; 2]; 4],
        side: f32,
        (n, off): (usize, f32),
    ) {
        let (left, right) = (Self::steps(a, d, n), Self::steps(b, c, n));
        for i in 0..n {
            let corners = [left[i], right[i], right[i + 1], left[i + 1]];
            let p = corners.map(|p| self.at(p, side, off));
            // A field that runs to a point is drawn in a triangle there.
            if p[2].distance(p[3]) < 0.004 {
                three(w, coat, [p[0], p[1], p[2]]);
            } else if p[0].distance(p[1]) < 0.004 {
                three(w, coat, [p[0], p[2], p[3]]);
            } else {
                sheet_through(w, coat, p);
            }
        }
    }

    /// `mood`'s figure `half` a figure high about the place `at`, its head to
    /// the leading edge of a wing or the top of a fin, laid piece by piece.
    pub(super) fn figure(
        &self,
        w: &mut Work,
        (mood, coat, half): (Mood, Coat, f32),
        at: [f32; 2],
        side: f32,
    ) {
        let r = self.half_chord(at[0]).max(1e-3);
        // The frame the figure is drawn in: across, up, and out of the page.
        let frame = match self.thin {
            Thin::Up => Mat3::from_cols(-Vec3::X * side, Vec3::Z, Vec3::Y * side),
            Thin::Across => Mat3::from_cols(-Vec3::Z * side, Vec3::Y, Vec3::X * side),
        };
        let turn = Quat::from_mat3(&frame);
        let on = |[across, up]: [f32; 2]| {
            let p = match self.thin {
                Thin::Up => [at[0] - across * side, at[1] + up / r],
                Thin::Across => [at[0] + up, at[1] - across * side / r],
            };
            (
                turn.inverse() * self.at(p, side, 0.0035),
                turn.inverse() * self.out(p, side),
            )
        };
        w.put(&device::laid(mood, coat, half, on), Vec3::ZERO, turn);
    }

    /// Her tip painted over from the `n`th station from it on: the low end's
    /// where `low`, the high one's otherwise.
    pub(super) fn tip(
        &self,
        n: usize,
        low: bool,
        proud: f32,
        facets: u32,
        material: SovereignMaterialSettings,
    ) -> Generator {
        const RINGS: u32 = 4;
        let mut path: Vec<([f32; 3], f32)> = self.path.clone();
        if low {
            path.reverse();
        }
        // One station more, for the curve's bend where the paint begins.
        let from = path.len() - 2 - n;
        let mut path: Vec<([f32; 3], f32)> =
            path[from..].iter().map(|&(p, r)| (p, r + proud)).collect();
        // And as proud of her end as of her skin.
        let [before, end] = [2, 1].map(|i| Vec3::from(path[path.len() - i].0));
        let last = path.len() - 1;
        path[last].0 = (end + (end - before).normalize() * proud).to_array();
        let line: Vec<(Vec3, f32)> = path.iter().map(|&(p, r)| (Vec3::from(p), r)).collect();
        let rings = spine_stations(&line, RINGS);
        let mut run = vec![0.0f32];
        for w in rings.windows(2) {
            run.push(run[run.len() - 1] + w[0].pos.distance(w[1].pos));
        }
        let share = run[RINGS as usize] / run[run.len() - 1];
        let mut node = prim(
            with_cut(
                sweep(&path, facets, RINGS, material),
                [0.0, 1.0],
                [(share - 1e-4).max(0.0), 1.0],
                0.0,
            ),
            [0.0; 3],
            id_quat(),
        );
        node.transform.scale = Fp3(self.scale().to_array());
        node
    }

    /// The turn that lays a drawing's Y along the skin's way out at `p` and its
    /// Z toward the leading edge.
    fn lying(&self, p: [f32; 2], side: f32) -> Quat {
        let up = self.out(p, side);
        let lead = (Vec3::Z - up * up.z).normalize_or(Vec3::Z);
        Quat::from_mat3(&Mat3::from_cols(up.cross(lead), up, lead))
    }

    /// The same figure on either half of a wing whose chord is even there: laid
    /// on the one, and carried over to the other as it lies.
    pub(super) fn figures(&self, w: &mut Work, what: (Mood, Coat, f32), [s, t]: [f32; 2]) {
        let mut one = Work::new();
        self.figure(&mut one, what, [s, t], 1.0);
        let [here, there] = [[s, 0.0], [-s, 0.0]];
        let turn = self.lying(there, 1.0) * self.lying(here, 1.0).inverse();
        let at = self.at(there, 1.0, 0.0) - turn * self.at(here, 1.0, 0.0);
        w.put(&one, Vec3::ZERO, Quat::IDENTITY).put(&one, at, turn);
    }

    /// What is as far ahead of the middle of a wing's chord as behind it,
    /// drawn on her port half: there, and turned about on her starboard one.
    pub(super) fn halves(&self, w: &mut Work, port: &Work) {
        let middle = self.on([0.0, 0.0], 1.0).z;
        w.put(port, Vec3::ZERO, Quat::IDENTITY).put(
            port,
            Vec3::Z * 2.0 * middle,
            Quat::from_rotation_y(std::f32::consts::PI),
        );
    }

    /// `mood`'s figure painted flat on a face that hardly rounds under it: a
    /// fin's. Upright, and the same way round from either side.
    pub(super) fn emblem(
        &self,
        w: &mut Work,
        (mood, coat, half): (Mood, Coat, f32),
        at: [f32; 2],
        side: f32,
    ) {
        let out = self.out(at, side);
        let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
        let turn = Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out));
        let figure = device::figure(mood, coat, half);
        w.put(&figure, self.at(at, side, 0.0045), turn);
    }

    /// `what`, drawn flat with its Y up, put down on the skin at `p` and turned
    /// round there by `turn`.
    pub(super) fn stamp(&self, w: &mut Work, what: &Work, p: [f32; 2], turn: f32) {
        let turn = self.lying(p, 1.0) * Quat::from_rotation_y(turn);
        w.put(what, self.at(p, 1.0, 0.0), turn);
    }
}

/// A triangle through three points.
fn three(w: &mut Work, coat: Coat, [a, b, c]: [Vec3; 3]) {
    let middle = (a + b + c) / 3.0;
    let out = (b - a).cross(c - a).normalize_or(Vec3::Y);
    let across = (b - a).normalize_or(Vec3::X);
    let turn = Quat::from_mat3(&Mat3::from_cols(across, out.cross(across), out));
    let flat = [a, b, c].map(|p| {
        let p = turn.inverse() * (p - middle);
        [p.x, p.y]
    });
    w.sheet_turned(
        coat,
        &flat,
        middle.to_array(),
        super::super::craftwork::fp4(turn),
    );
}
