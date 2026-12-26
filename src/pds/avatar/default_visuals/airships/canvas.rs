//! A swept hull as a canvas: what is painted on her cloth.
//!
//! A pattern on an envelope is flat sheets, cut to the very facets the
//! mesher lays the hull in and standing a few millimetres off them: a figure
//! laid as ONE sheet would bridge the round and sink into its shoulder. The
//! canvas reads the hull's own stations ([`spine_stations`]), so it fits a
//! balloon that stands on end and a zeppelin that lies along her travel
//! alike.
//!
//! A place on it is `[turn, run]`: `turn` counts facets round the section
//! from the sweep's own first corner, `run` metres along the skin from the
//! first station. [`Patch`] lays a figure drawn in metres, as a stranger sees
//! it from outside.
//!
//! What is painted waits on the canvas until it is hung ([`Canvas::hang`]):
//! a builder does that once, when the last figure is on.
//!
//! What is painted is dress and not body: her box is measured without it
//! (`super::swept_points`), so no pattern moves a collider.

use std::cell::RefCell;
use std::collections::BTreeMap;

use bevy::math::{Mat3, Quat, Vec2, Vec3};

use crate::pds::generator::{Generator, GeneratorKind};
use crate::pds::texture::SovereignMaterialSettings;
use crate::world_builder::{SpineStation, spine_stations};

use super::super::common::{id_quat, prim, sweep, with_cut};
use super::super::craftwork::{Coat, Work, device};
use crate::seeded_defaults::avatar::mood::Mood;

/// How much closer one end of a picture may lie than the other where it is
/// hung a second time ([`Canvas::hang_twice`], m, prototype).
const PROUD: f32 = 0.012;
/// How far apart the cuts across a figure may be, along the skin (m): a
/// canvas takes the longest that its own round lets one flat piece lie by,
/// with [`SAG`] of air under it.
const STEPS: [f32; 5] = [0.60, 0.45, 0.30, 0.20, 0.15];
const SAG: f32 = 0.0080;
/// A facet narrower than this is painted together with its neighbour (m):
/// a long hull is slender, and every piece costs a record its hundred bytes.
const NARROW: f32 = 0.10;
/// How far one piece reaches into the next (m), and how much further for
/// every metre it stands off the skin: the pieces lean apart round a bend.
const LAP: f32 = 0.0035;
const LAP_OUT: f32 = 0.25;
/// A cut piece smaller than this is left out (m2), and a corner of it that
/// stands out by less than [`HAIR`] (m).
const CRUMB: f32 = 6.0e-5;
const HAIR: f32 = 0.0014;
/// How deep a stitch goes under what it holds on (m, prototype): the same
/// picture on her other flank stands off by less than this
/// ([`Canvas::hang_twice`]).
const STITCH: f32 = 0.055;
/// How far a rope may cut a corner of its way (m, prototype).
const SLACK: f32 = 0.0032;
/// The distance between the stations of a painted band (m): under half of
/// the hull's own, or her skin shows through at the band's edge.
const BAND_STEP: f32 = 0.045;

/// The lifts of what is painted over each other (m, prototype): the first
/// clears the gores laid on the envelope, each next one the one before.
pub(super) const LIFT: [f32; 5] = [0.007, 0.011, 0.015, 0.019, 0.023];

/// The skin of one swept hull.
pub(super) struct Canvas {
    rings: Vec<SpineStation>,
    /// The way along the skin to each ring (m).
    runs: Vec<f32>,
    facets: u32,
    /// How many facets one piece lies over, and how far apart the cuts are.
    tile: (u32, f32),
    /// How large the hull is over the prototype's: what lifts and cuts grow
    /// by.
    k: f32,
    /// What her node squashes the sweep by.
    squash: Vec3,
    /// A painter's table and no hull ([`Self::table`]).
    level: bool,
    /// How deep the stitches go under what is painted ([`STITCH`], m).
    stitch: f32,
    /// What is painted and not yet hung ([`Self::hang`]), tile by tile.
    painted: RefCell<BTreeMap<(i32, i32), Vec<Cut>>>,
    /// What is sewn on whole and not yet hung: each at its place.
    sewn: RefCell<Vec<(Work, Vec3, Quat)>>,
}

/// One flat piece of what is painted, on the tile it lies on.
struct Cut {
    coat: Coat,
    outline: Vec<Vec2>,
    lift: f32,
}

impl Cut {
    fn holds(&self, p: Vec2) -> bool {
        let n = self.outline.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
    }

    /// How far `p` is from the nearest edge.
    fn margin(&self, p: Vec2) -> f32 {
        let n = self.outline.len();
        (0..n)
            .map(|i| {
                let (a, b) = (self.outline[i], self.outline[(i + 1) % n]);
                let run = b - a;
                let t = ((p - a).dot(run) / run.length_squared().max(1e-12)).clamp(0.0, 1.0);
                p.distance(a + run * t)
            })
            .fold(f32::MAX, f32::min)
    }

    /// The place well inside it, for a stitch to go through.
    fn heart(&self) -> Vec2 {
        let p = &self.outline;
        let middle = p.iter().sum::<Vec2>() / p.len() as f32;
        let pairs = (0..p.len()).flat_map(|i| (i + 2..p.len()).map(move |j| (i, j)));
        pairs
            .map(|(i, j)| p[i].midpoint(p[j]))
            .chain([middle])
            .filter(|q| self.holds(*q))
            .max_by(|a, b| self.margin(*a).total_cmp(&self.margin(*b)))
            .unwrap_or(middle)
    }

    /// Whether it lies on `other`, or that on it: painted over each other.
    fn meets(&self, other: &Self) -> bool {
        const LAYER: f32 = 0.0052;
        let on = |a: &Self, b: &Self| {
            a.outline
                .iter()
                .any(|p| b.holds(*p) && b.margin(*p) > 0.001)
                || b.holds(a.heart())
        };
        (self.lift - other.lift).abs() < LAYER && (on(self, other) || on(other, self))
    }
}

/// The pieces of one tile as a drawing, every heap of them that lie on each
/// other stitched on through its lowest: paint that touches nothing would
/// hang in the air.
fn stitched(cuts: &[Cut], deep: f32) -> Work {
    let mut tile = Work::new();
    let mut heap: Vec<usize> = (0..cuts.len()).collect();
    for i in 0..cuts.len() {
        for j in 0..i {
            if heap[i] != heap[j] && cuts[i].meets(&cuts[j]) {
                let (from, to) = (heap[i], heap[j]);
                heap.iter_mut()
                    .filter(|h| **h == from)
                    .for_each(|h| *h = to);
            }
        }
    }
    for (i, cut) in cuts.iter().enumerate() {
        let outline: Vec<[f32; 2]> = cut.outline.iter().map(|p| p.to_array()).collect();
        tile.sheet(cut.coat, &outline, cut.lift);
        let mut mine = (0..cuts.len()).filter(|j| heap[*j] == heap[i]);
        let lowest = mine.clone().map(|j| cuts[j].lift).fold(f32::MAX, f32::min);
        if mine.find(|j| cuts[*j].lift == lowest) == Some(i) {
            let at = cut.heart();
            tile.block(
                cut.coat,
                [0.006, 0.006, cut.lift + deep],
                [at.x, at.y, (cut.lift - deep) / 2.0],
            );
        }
    }
    tile
}

/// Where a figure is laid: its middle, and how far a metre to its right and
/// a metre up move on the canvas.
#[derive(Clone, Copy)]
pub(super) struct Patch {
    at: Vec2,
    right: Vec2,
    up: Vec2,
    /// Its middle on the skin and its own frame there: right, up, outward.
    foot: Vec3,
    stand: Mat3,
}

impl Patch {
    /// The middle of a painter's table.
    pub(super) const LEVEL: Self = Self {
        at: Vec2::ZERO,
        right: Vec2::X,
        up: Vec2::Y,
        foot: Vec3::ZERO,
        stand: Mat3::IDENTITY,
    };

    /// The same place with the figure `askew` (radians).
    pub(super) fn turned(self, askew: f32) -> Self {
        let (s, c) = askew.sin_cos();
        let [right, up, out] = [self.stand.x_axis, self.stand.y_axis, self.stand.z_axis];
        Self {
            right: self.right * c + self.up * s,
            up: self.up * c - self.right * s,
            stand: Mat3::from_cols(right * c + up * s, up * c - right * s, out),
            ..self
        }
    }

    /// The same place with the figure's top where its foot was.
    pub(super) fn upended(self) -> Self {
        let [right, up, out] = [self.stand.x_axis, self.stand.y_axis, self.stand.z_axis];
        Self {
            right: -self.right,
            up: -self.up,
            stand: Mat3::from_cols(-right, -up, out),
            ..self
        }
    }

    /// The place of the point `[right, up]` of a figure, in metres.
    pub(super) fn on(&self, [x, y]: [f32; 2]) -> Vec2 {
        self.at + self.right * x + self.up * y
    }
}

impl Canvas {
    /// The skin of the hull swept through `stations`, `samples` to the
    /// segment and `facets` round.
    pub(super) fn new(stations: &[([f32; 3], f32)], facets: u32, samples: u32, k: f32) -> Self {
        Self::squashed(stations, [facets, samples], k, Vec3::ONE)
    }

    /// The same of a sweep whose node squashes it, as `super::flat_sweep`
    /// draws one through these `stations`.
    pub(super) fn squashed(
        stations: &[([f32; 3], f32)],
        [facets, samples]: [u32; 2],
        k: f32,
        squash: Vec3,
    ) -> Self {
        let path: Vec<(Vec3, f32)> = stations
            .iter()
            .map(|&(p, r)| (Vec3::from(p) / squash, r))
            .collect();
        let rings = spine_stations(&path, samples);
        let mut runs = vec![0.0];
        for pair in rings.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let step = (a.pos * squash)
                .distance(b.pos * squash)
                .hypot(b.radius - a.radius);
            runs.push(runs[runs.len() - 1] + step);
        }
        let mut made = Self {
            rings,
            runs,
            facets,
            tile: (1, STEPS[STEPS.len() - 1] * k),
            k,
            squash,
            level: false,
            stitch: STITCH * k,
            painted: RefCell::default(),
            sewn: RefCell::default(),
        };
        made.tile = made.fitting();
        made
    }

    /// A painter's table: what is painted on it, about [`Patch::LEVEL`], is
    /// one flat drawing, to be set on a hull many times ([`Self::stamp`]).
    pub(super) fn table(k: f32) -> Self {
        Self {
            rings: Vec::new(),
            runs: Vec::new(),
            facets: 0,
            tile: (1, 1.0),
            k,
            squash: Vec3::ONE,
            level: true,
            stitch: STITCH * k,
            painted: RefCell::default(),
            sewn: RefCell::default(),
        }
    }

    /// The same for a cloth as thin as `deep` (m, prototype), which no
    /// stitch may come out under.
    pub(super) fn for_cloth(mut self, deep: f32) -> Self {
        self.stitch = deep * self.k;
        self
    }

    /// Sets the drawing `what` of a [`Self::table`] on her at every one of
    /// `places`, `half` as wide and as high as that to each side. It lies as
    /// high as her round comes up under it, so it has to be a small one.
    pub(super) fn stamp(&self, w: &mut Work, what: &Work, half: [f32; 2], places: &[Patch]) {
        for place in places {
            let (at, turn) = self.seat(half, place);
            w.put(what, at, turn);
        }
    }

    /// Where a flat drawing lies on her that is [`Self::stamp`]ed.
    fn seat(&self, half: [f32; 2], place: &Patch) -> (Vec3, Quat) {
        let out = place.stand.z_axis;
        let mut proud = 0.0f32;
        for x in -2..=2 {
            for y in -2..=2 {
                let on = [x as f32 * half[0] / 2.0, y as f32 * half[1] / 2.0];
                let under = self.skin(place.on(on).to_array()) - place.foot;
                proud = proud.max(under.dot(out));
            }
        }
        (place.foot + out * proud, Quat::from_mat3(&place.stand))
    }

    /// The largest tile that lies close enough to her, along the stretch of
    /// her that is painted.
    fn fitting(&self) -> (u32, f32) {
        let on = |t: f32| t * self.length();
        let girth = (1..9).map(|i| self.radius(on(i as f32 / 10.0)));
        let facet = girth.fold(0.0, f32::max) * std::f32::consts::TAU / self.facets();
        let wide = if facet < NARROW * self.k { 2 } else { 1 };
        let sags = |step: f32| {
            (0..12)
                .map(|i| {
                    let run = on(0.12 + 0.06 * i as f32);
                    let [a, m, b] = [-0.5, 0.0, 0.5].map(|t| self.corner(0.0, run + t * step));
                    m.distance((a + b) / 2.0)
                })
                .fold(0.0, f32::max)
        };
        let step = STEPS
            .into_iter()
            .map(|s| s * self.k)
            .find(|s| sags(*s) < SAG * self.k)
            .unwrap_or(STEPS[STEPS.len() - 1] * self.k);
        (wide, step)
    }

    /// The skin's whole length (m).
    pub(super) fn length(&self) -> f32 {
        self.runs[self.runs.len() - 1]
    }

    /// What a prototype's metre is on this hull.
    pub(super) fn k(&self) -> f32 {
        self.k
    }

    pub(super) fn facets(&self) -> f32 {
        self.facets as f32
    }

    /// The middle, the radius and the frame of the section at `run`.
    fn ring(&self, run: f32) -> (Vec3, f32, [Vec3; 3]) {
        let run = run.clamp(0.0, self.length());
        let i = self
            .runs
            .partition_point(|r| *r < run)
            .clamp(1, self.runs.len() - 1);
        let (a, b) = (&self.rings[i - 1], &self.rings[i]);
        let t = (run - self.runs[i - 1]) / (self.runs[i] - self.runs[i - 1]).max(1e-6);
        (
            a.pos.lerp(b.pos, t),
            a.radius + (b.radius - a.radius) * t,
            [
                a.tangent.lerp(b.tangent, t),
                a.normal.lerp(b.normal, t),
                a.binormal.lerp(b.binormal, t),
            ],
        )
    }

    /// The radius of the section at `run` (m).
    pub(super) fn radius(&self, run: f32) -> f32 {
        self.ring(run).1
    }

    /// The run at which the hull's axis passes the station that lies `along`
    /// it, read as the share of the way to `far`: for a pattern set by where
    /// it stands and not by how long the cloth is.
    pub(super) fn run_at(&self, passed: impl Fn(Vec3) -> f32) -> f32 {
        let after = self
            .rings
            .iter()
            .position(|r| passed(r.pos) >= 0.0)
            .unwrap_or(self.rings.len() - 1)
            .max(1);
        let (a, b) = (
            passed(self.rings[after - 1].pos),
            passed(self.rings[after].pos),
        );
        let t = if (b - a).abs() > 1e-6 {
            (-a / (b - a)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.runs[after - 1] + (self.runs[after] - self.runs[after - 1]) * t
    }

    /// The point of the round skin at the corner `turn` of the section.
    fn corner(&self, turn: f32, run: f32) -> Vec3 {
        let (pos, r, [_, n, b]) = self.ring(run);
        let a = turn * std::f32::consts::TAU / self.facets();
        (pos + (n * a.cos() + b * a.sin()) * r) * self.squash
    }

    /// The turn of the section at `run` that looks the way `way`.
    pub(super) fn facing(&self, run: f32, way: Vec3) -> f32 {
        const PARTS: u32 = 16;
        let (_, _, [_, n, b]) = self.ring(run);
        let ahead = |i: u32| {
            let turn = i as f32 / PARTS as f32;
            let a = turn * std::f32::consts::TAU / self.facets();
            ((n * a.cos() + b * a.sin()) / self.squash)
                .normalize_or_zero()
                .dot(way)
        };
        let best = (0..self.facets * PARTS)
            .map(|i| (i, ahead(i)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |best| best.0);
        best as f32 / PARTS as f32
    }

    /// A rope laid on the skin from `[turn, run]` to `[turn, run]` in `n`
    /// stretches, half sunk in it.
    pub(super) fn rope(
        &self,
        w: &mut Work,
        coat: Coat,
        [a, b]: [[f32; 2]; 2],
        n: usize,
        radius: f32,
    ) {
        // The short way round.
        let mut over = b[0] - a[0];
        if over.abs() > self.facets() / 2.0 {
            over -= self.facets().copysign(over);
        }
        let path: Vec<Vec3> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                self.at([a[0] + over * t, a[1] + (b[1] - a[1]) * t], radius * 0.4)
                    .0
            })
            .collect();
        let path = straightened(&path, SLACK * self.k);
        for pair in path.windows(2) {
            let run = pair[1] - pair[0];
            let lap = run.normalize_or_zero() * radius * 0.5;
            w.bar(
                coat,
                (pair[0] - lap).to_array(),
                (pair[1] + lap).to_array(),
                radius * 2.0,
            );
        }
    }

    /// A rope over her crown at `run`, `half` facets down to either side of
    /// the corner `crown` in `n` stretches each: one half is drawn, and set
    /// down once more turned about.
    pub(super) fn arch(
        &self,
        w: &mut Work,
        coat: Coat,
        [crown, half, run]: [f32; 3],
        n: usize,
        radius: f32,
    ) {
        let mut one = Work::new();
        self.rope(
            &mut one,
            coat,
            [[crown, run], [crown + half, run]],
            n,
            radius,
        );
        let (top, stand) = self.stance([crown, run]);
        let about = Quat::from_axis_angle(stand.z_axis, std::f32::consts::PI);
        w.put(&one, Vec3::ZERO, Quat::IDENTITY)
            .put(&one, top - about * top, about);
    }

    /// The point of the drawn skin at `[turn, run]`, `lift` off it, and the
    /// way it looks there.
    pub(super) fn at(&self, [turn, run]: [f32; 2], lift: f32) -> (Vec3, Vec3) {
        let j = turn.floor();
        let (_, _, out) = self.cell([j, j + 1.0], run - 0.01, run + 0.01);
        (self.skin([turn, run]) + out * lift, out)
    }

    /// The point of the drawn skin at `[turn, run]`.
    fn skin(&self, [turn, run]: [f32; 2]) -> Vec3 {
        let j = turn.floor();
        self.corner(j, run)
            .lerp(self.corner(j + 1.0, run), turn - j)
    }

    /// The flat from the corner `j` to the corner `l` between two runs: its
    /// middle, the way back along the skin, and outward.
    fn cell(&self, [j, l]: [f32; 2], from: f32, to: f32) -> (Vec3, Vec3, Vec3) {
        let mid = |run: f32| (self.corner(j, run) + self.corner(l, run)) / 2.0;
        let (a, b) = (mid(from), mid(to));
        let back = (a - b).normalize_or(Vec3::Y);
        let side = (self.corner(l, (from + to) / 2.0) - self.corner(j, (from + to) / 2.0))
            .normalize_or(Vec3::X);
        let out = back.cross(side);
        let (pos, ..) = self.ring((from + to) / 2.0);
        let middle = (a + b) / 2.0;
        let away = middle - pos * self.squash;
        let out = if out.dot(away) < 0.0 { -out } else { out };
        (middle, back, out)
    }

    /// A figure's place: its middle at `[turn, run]`, its top toward `up`.
    pub(super) fn patch(&self, [turn, run]: [f32; 2], up: Vec3) -> Patch {
        // What a facet and a metre along move by, on the round skin.
        let round = (self.corner(turn + 0.5, run) - self.corner(turn - 0.5, run)) * 1.0;
        let step = 0.01;
        let along = (self.corner(turn, run + step) - self.corner(turn, run - step)) / (2.0 * step);
        let out = round.cross(along).normalize_or(Vec3::Z);
        let (pos, ..) = self.ring(run);
        let away = self.corner(turn, run) - pos * self.squash;
        let out = if out.dot(away) < 0.0 { -out } else { out };
        let up = (up - out * up.dot(out)).normalize_or(-along.normalize_or(Vec3::NEG_Y));
        let right = up.cross(out);
        // Both lie in the skin, so two of its own measures tell them.
        let (rr, ra, aa) = (round.dot(round), round.dot(along), along.dot(along));
        let sure = (rr * aa - ra * ra).max(1e-9);
        let place = |v: Vec3| {
            let (vr, va) = (v.dot(round), v.dot(along));
            Vec2::new((vr * aa - va * ra) / sure, (va * rr - vr * ra) / sure)
        };
        Patch {
            at: Vec2::new(turn, run),
            right: place(right),
            up: place(up),
            foot: self.skin([turn, run]),
            stand: Mat3::from_cols(right, up, out),
        }
    }

    /// The `outline`, `[turn, run]` corner by corner and nowhere across
    /// itself, painted `lift` off the skin. It is on her once it is hung
    /// ([`Self::hang`]).
    pub(super) fn paint(&self, coat: Coat, outline: &[Vec2], lift: f32) {
        let mut outline = outline.to_vec();
        if area(&outline) < 0.0 {
            outline.reverse();
        }
        if self.level {
            return self.keep((0, 0), coat, outline, lift);
        }
        let (lo, hi) = outline.iter().fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let (many, step) = self.tile;
        let many = many as f32;
        // As wide as the facet in its middle is, whatever squashes her.
        let (j, run) = (((lo.x + hi.x) / 2.0).floor(), (lo.y + hi.y) / 2.0);
        let facet = self
            .corner(j, run)
            .distance(self.corner(j + 1.0, run))
            .max(1e-3);
        let over = LAP + LAP_OUT * lift;
        let lap = over / facet;
        let cells = |lo: f32, hi: f32| (lo + 1e-5).floor() as i32..(hi - 1e-5).ceil() as i32;
        for j in cells(lo.x / many, hi.x / many) {
            let j = j as f32 * many;
            let column = between(&[outline.clone()], 0, [j - lap, j + many + lap]);
            for i in cells(lo.y / step, hi.y / step) {
                let (from, to) = (i as f32 * step, (i as f32 + 1.0) * step);
                for piece in between(&column, 1, [from - over, to + over]) {
                    if piece.len() >= 3 && area(&piece) * facet >= CRUMB {
                        self.lay(coat, j, i, &piece, lift);
                    }
                }
            }
        }
    }

    /// The runs of the cut `i` and the next.
    fn cuts(&self, i: i32) -> [f32; 2] {
        [0, 1].map(|n| ((i + n) as f32 * self.tile.1).clamp(0.0, self.length()))
    }

    /// Keeps one piece on the tile `place` until all is hung.
    fn keep(&self, place: (i32, i32), coat: Coat, outline: Vec<Vec2>, lift: f32) {
        let cut = Cut {
            coat,
            outline,
            lift,
        };
        self.painted
            .borrow_mut()
            .entry(place)
            .or_default()
            .push(cut);
    }

    /// Hangs all that has been painted on her into `w`. Each tile is one
    /// drawing in its own flat: the turn is said once for all that lies on
    /// it, and where a pattern comes round again the tile is written once.
    pub(super) fn hang(&self, w: &mut Work) {
        for ((j, i), cuts) in self.painted.take() {
            let tile = stitched(&cuts, self.stitch);
            if self.level {
                w.put(&tile, Vec3::ZERO, Quat::IDENTITY);
                continue;
            }
            let (middle, back, out, sag) = self.tiled(j as f32, i);
            let turn = Quat::from_mat3(&Mat3::from_cols(back.cross(out), back, out));
            w.put(&tile, middle + out * sag, turn);
        }
        for (what, at, turn) in self.sewn.take() {
            w.put(&what, at, turn);
        }
    }

    /// Hangs what has been painted about the place `here` there, and the same
    /// drawing once more about the place `there` on the skin of `other`,
    /// which is her other flank: as a stranger sees them the two are one
    /// picture, and a record pays for one. What looks ahead on the one looks
    /// astern on the other, as the letters of a sign would.
    ///
    /// Her stern is not her bow turned round, so a long picture is hung in as
    /// many lengths as it takes to lie close ([`PROUD`]), each as far off as
    /// her skin comes out under it. Each length is a drawing of its own, and
    /// there are `least` at the least: one grammar holds only so much.
    pub(super) fn hang_twice(
        &self,
        here: &Patch,
        other: &Self,
        there: &Patch,
        least: usize,
    ) -> Vec<Work> {
        let mut hung = Vec::new();
        let painted = self.painted.take();
        let middle = |i: i32| {
            let [from, to] = self.cuts(i);
            self.skin([here.at.x, (from + to) / 2.0])
        };
        let rows = (self.length() / self.tile.1).ceil() as i32;
        let sewn: Vec<(i32, (Work, Vec3, Quat))> = self
            .sewn
            .take()
            .into_iter()
            .map(|one| {
                let far = |i: &i32| middle(*i).distance(one.1);
                let row = (0..rows).min_by(|a, b| far(a).total_cmp(&far(b)));
                (row.unwrap_or(0), one)
            })
            .collect();
        let all = painted.keys().map(|k| k.1).chain(sewn.iter().map(|s| s.0));
        let (Some(first), Some(last)) = (all.clone().min(), all.max()) else {
            return hung;
        };
        let long = (last - first + 1) as f32 / least as f32;
        let mut lengths: Vec<[i32; 2]> = (0..=least)
            .map(|i| first + (long * i as f32).round() as i32)
            .collect::<Vec<_>>()
            .windows(2)
            .map(|ends| [ends[0], ends[1] - 1])
            .collect();
        while let Some([first, last]) = lengths.pop() {
            let mine = |row: i32| (first..=last).contains(&row);
            let run = (self.cuts(first)[0] + self.cuts(last)[1]) / 2.0;
            let (foot, stand) = self.stance([here.at.x, run]);
            let (far, turned) = other.stance([there.at.x, there.at.y + here.at.y - run]);
            // Half round about the way it looks.
            let turned = Mat3::from_cols(-turned.x_axis, -turned.y_axis, turned.z_axis);
            let away = stand.transpose();
            let over = turned * away;
            let mut one = Work::new();
            let (mut most, mut least) = (0.0f32, f32::MAX);
            for (&(j, i), cuts) in painted.iter().filter(|(at, _)| mine(at.1)) {
                let (middle, back, out, sag) = self.tiled(j as f32, i);
                let at = middle + out * sag - foot;
                let turn = Mat3::from_cols(back.cross(out), back, out);
                one.put(
                    &stitched(cuts, self.stitch),
                    away * at,
                    Quat::from_mat3(&(away * turn)),
                );
                let [from, to] = self.cuts(i);
                let mut proud = f32::MIN;
                for a in 0..=2 * self.tile.0 {
                    for b in 0..=4 {
                        let turn = j as f32 + a as f32 / 2.0;
                        let run = from + (to - from) * b as f32 / 4.0;
                        let on = there.at - (Vec2::new(turn, run) - here.at);
                        let under = other.skin(on.to_array()) - far - over * at;
                        proud = proud.max(under.dot(over * out));
                    }
                }
                most = most.max(proud);
                least = least.min(proud);
            }
            if first < last && most - least.min(most) > PROUD * self.k {
                let half = first + (last - first) / 2;
                lengths.extend([[first, half], [half + 1, last]]);
                continue;
            }
            let back = Quat::from_mat3(&away);
            for (_, (what, at, turn)) in sewn.iter().filter(|(row, _)| mine(*row)) {
                one.put(what, away * (*at - foot), back * *turn);
            }
            if one.is_empty() {
                continue;
            }
            let mut both = Work::new();
            both.put(&one, foot, Quat::from_mat3(&stand)).put(
                &one,
                far + turned.z_axis * most,
                Quat::from_mat3(&turned),
            );
            hung.push(both);
        }
        hung
    }

    /// The point of her skin at `[turn, run]` and the frame there: across,
    /// back along the skin, outward.
    fn stance(&self, [turn, run]: [f32; 2]) -> (Vec3, Mat3) {
        const REACH: f32 = 0.02;
        let (_, back, out) = self.cell(
            [turn - 0.5, turn + 0.5],
            run - REACH * self.k,
            run + REACH * self.k,
        );
        (
            self.skin([turn, run]),
            Mat3::from_cols(back.cross(out), back, out),
        )
    }

    /// The tile whose first corner is `j` from the cut `i`, as
    /// [`Self::cell`] tells it, and how far her round stands over it there.
    fn tiled(&self, j: f32, i: i32) -> (Vec3, Vec3, Vec3, f32) {
        let [from, to] = self.cuts(i);
        let many = self.tile.0 as f32;
        let (middle, back, out) = self.cell([j, j + many], from, to);
        let mut sag = 0.0f32;
        for i in 0..=4 {
            let run = from + (to - from) * i as f32 / 4.0;
            for half in 0..=2 * self.tile.0 {
                let on = j + half as f32 / 2.0;
                let p = self
                    .corner(on.floor(), run)
                    .lerp(self.corner(on.ceil(), run), 0.5);
                sag = sag.max((p - middle).dot(out));
            }
        }
        (middle, back, out, sag)
    }

    /// One flat piece of a figure on the tile whose first corner is `j`,
    /// between the cut `i` and the next.
    fn lay(&self, coat: Coat, j: f32, i: i32, piece: &[Vec2], lift: f32) {
        let [from, to] = self.cuts(i);
        let many = self.tile.0 as f32;
        let (middle, back, out, _) = self.tiled(j, i);
        let side = back.cross(out);
        let corners = [j, j + many].map(|t| [from, to].map(|run| self.corner(t, run)));
        let mut flat: Vec<Vec2> = Vec::new();
        for p in piece {
            let (s, t) = ((p.x - j) / many, (p.y - from) / (to - from));
            let [a, b] = corners.map(|[near, far]| near.lerp(far, t));
            let q = a.lerp(b, s) - middle;
            flat.push(Vec2::new(q.dot(side), q.dot(back)));
        }
        thinned(&mut flat);
        if flat.len() < 3 {
            return;
        }
        // A cut sheet is wound against the clock, seen from outside.
        if area(&flat) < 0.0 {
            flat.reverse();
        }
        self.keep((j.round() as i32, i), coat, flat, lift);
    }

    /// A band right round her between two runs, as smooth as her own hull,
    /// or only between two turns of its section (`cut`).
    pub(super) fn band(
        &self,
        [from, to]: [f32; 2],
        lift: f32,
        cut: Option<[f32; 2]>,
        material: SovereignMaterialSettings,
    ) -> Generator {
        let n = (((to - from) / (BAND_STEP * self.k)).ceil() as usize).clamp(1, 15);
        let stations: Vec<([f32; 3], f32)> = (0..=n)
            .map(|i| {
                let (pos, r, _) = self.ring(from + (to - from) * i as f32 / n as f32);
                (pos.to_array(), r + lift)
            })
            .collect();
        let mut kind = sweep(&stations, self.facets, 2, material);
        if let Some(turns) = cut {
            kind = with_cut(kind, turns, [0.0, 1.0], 0.0);
        }
        prim(kind, [0.0; 3], id_quat())
    }
}

impl Drop for Canvas {
    /// A picture that nobody hung is a mistake, and would go unseen.
    fn drop(&mut self) {
        debug_assert!(
            std::thread::panicking()
                || (self.painted.borrow().is_empty() && self.sewn.borrow().is_empty()),
            "painted and never hung"
        );
    }
}

/// What is painted on a hull: the drawing, and the bands that go with it.
/// The bands are prims, and hang on the drawing's first part, for paint is
/// no part of her box.
pub(super) fn hung(mut drawing: Vec<Generator>, bands: Vec<Generator>) -> Vec<Generator> {
    if let Some(first) = drawing.first_mut() {
        debug_assert!(matches!(first.kind, GeneratorKind::Shape { .. }));
        first.children.extend(bands);
    }
    drawing
}

/// `path` without the points it passes within `slack` of anyway.
fn straightened(path: &[Vec3], slack: f32) -> Vec<Vec3> {
    let mut out = vec![path[0]];
    let mut from = 0;
    while from + 1 < path.len() {
        let straight = |to: usize| {
            let run = (path[to] - path[from]).normalize_or_zero();
            path[from..to]
                .iter()
                .all(|p| (*p - path[from]).reject_from(run).length() < slack)
        };
        let run = run_of(from + 1, path.len(), straight);
        out.push(path[run]);
        from = run;
    }
    out
}

/// The last of `first..end` in an unbroken row for which `holds`, or `first`.
fn run_of(first: usize, end: usize, holds: impl Fn(usize) -> bool) -> usize {
    (first..end)
        .take_while(|i| holds(*i))
        .last()
        .unwrap_or(first)
}

/// Takes the corners out of `outline` that nobody would miss: each lies
/// within a hair of the line between the two beside it.
fn thinned(outline: &mut Vec<Vec2>) {
    loop {
        let n = outline.len();
        let off = |i: usize| {
            let [a, p, b] = [i + n - 1, i, i + 1].map(|i| outline[i % n]);
            let run = b - a;
            let t = ((p - a).dot(run) / run.length_squared().max(1e-12)).clamp(0.0, 1.0);
            p.distance(a + run * t)
        };
        let least = (0..n).min_by(|a, b| off(*a).total_cmp(&off(*b)));
        match least {
            Some(i) if n >= 3 && off(i) < HAIR => outline.remove(i),
            _ => return,
        };
    }
}

fn area(p: &[Vec2]) -> f32 {
    let next = p.iter().cycle().skip(1);
    p.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum::<f32>() / 2.0
}

/// What of the `outlines` lies between two places on the axis `k`.
fn between(outlines: &[Vec<Vec2>], k: usize, [from, to]: [f32; 2]) -> Vec<Vec<Vec2>> {
    let one = outlines.iter().flat_map(|p| cut(p, k, |v| v - from));
    one.collect::<Vec<_>>()
        .iter()
        .flat_map(|p| cut(p, k, |v| to - v))
        .collect()
}

/// The parts of an outline whose place on the axis `k` is `inside`, that is
/// not negative: one that is no convex one may fall into several.
fn cut(p: &[Vec2], k: usize, inside: impl Fn(f32) -> f32) -> Vec<Vec<Vec2>> {
    // No corner lies on the cut itself.
    let d: Vec<f32> = p
        .iter()
        .map(|q| inside(q[k]))
        .map(|v| if v.abs() < 1e-6 { 1e-6 } else { v })
        .collect();
    let n = p.len();
    let enters = |i: usize| d[i % n] < 0.0 && d[(i + 1) % n] > 0.0;
    let Some(first) = (0..n).find(|i| enters(*i)) else {
        return if d.iter().all(|v| *v > 0.0) {
            vec![p.to_vec()]
        } else {
            Vec::new()
        };
    };
    // Every stretch that is inside, from where it enters to where it leaves.
    let cross = |i: usize| {
        let (a, b) = (i % n, (i + 1) % n);
        p[a].lerp(p[b], d[a] / (d[a] - d[b]))
    };
    let mut runs: Vec<Vec<Vec2>> = Vec::new();
    for i in first..first + n {
        if enters(i) {
            runs.push(vec![cross(i)]);
        }
        let Some(run) = runs.last_mut().filter(|_| d[(i + 1) % n] > 0.0) else {
            continue;
        };
        run.push(p[(i + 1) % n]);
        if d[(i + 2) % n] < 0.0 {
            run.push(cross(i + 1));
        }
    }
    // Along the cut, in and out by turns: each two neighbours are joined.
    let mut ends: Vec<(usize, bool)> = (0..runs.len())
        .flat_map(|i| [(i, true), (i, false)])
        .collect();
    let place = |&(i, enters): &(usize, bool)| {
        let run = &runs[i];
        run[if enters { 0 } else { run.len() - 1 }][1 - k]
    };
    ends.sort_by(|a, b| place(a).total_cmp(&place(b)));
    let next = |i: usize| {
        let at = ends.iter().position(|e| *e == (i, false));
        ends[at.expect("every run leaves") ^ 1]
    };
    let mut done = vec![false; runs.len()];
    let mut out = Vec::new();
    for i in 0..runs.len() {
        let mut part = Vec::new();
        let mut at = i;
        while !done[at] {
            done[at] = true;
            part.extend_from_slice(&runs[at]);
            // An outline that crosses itself may lead nowhere.
            if let (to, true) = next(at) {
                at = to;
            }
        }
        if !part.is_empty() {
            out.push(part);
        }
    }
    out
}

/// Whether no two edges of an outline cross.
fn simple(p: &[Vec2]) -> bool {
    let n = p.len();
    let edge = |i: usize| (p[i], p[(i + 1) % n]);
    let side = |(a, b): (Vec2, Vec2), q: Vec2| (b - a).perp_dot(q - a);
    let cross = |e: (Vec2, Vec2), f: (Vec2, Vec2)| {
        side(e, f.0) * side(e, f.1) < 0.0 && side(f, e.0) * side(f, e.1) < 0.0
    };
    (0..n).all(|i| (i + 2..n).all(|j| (j + 1) % n == i || !cross(edge(i), edge(j))))
}

/// A regular outline of `n` corners round `middle`, the first at the turn
/// `from` (radians).
pub(super) fn ngon(n: usize, r: f32, from: f32, [x, y]: [f32; 2]) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = from + std::f32::consts::TAU * i as f32 / n as f32;
            [x + r * a.cos(), y + r * a.sin()]
        })
        .collect()
}

/// A painter at work on one figure: its place on the canvas.
pub(super) struct Brush<'a> {
    pub(super) canvas: &'a Canvas,
    pub(super) patch: Patch,
}

impl<'a> Brush<'a> {
    /// A brush at the middle of the painter's `table`.
    pub(super) fn at_table(table: &'a Canvas) -> Self {
        Self {
            canvas: table,
            patch: Patch::LEVEL,
        }
    }

    /// The `outline` of the figure, in metres, on the layer `over`.
    pub(super) fn fill(&self, coat: Coat, outline: &[[f32; 2]], over: usize) {
        let k = self.canvas.k;
        let placed: Vec<Vec2> = outline
            .iter()
            .map(|p| self.patch.on(p.map(|v| v * k)))
            .collect();
        self.canvas.paint(coat, &placed, LIFT[over] * k);
    }

    /// The box from corner to corner.
    pub(super) fn oblong(&self, coat: Coat, [x0, y0]: [f32; 2], [x1, y1]: [f32; 2], over: usize) {
        self.fill(coat, &[[x0, y0], [x1, y0], [x1, y1], [x0, y1]], over);
    }

    /// A star of `n` points round `middle`, each point half `light` and half
    /// `dark`, as a quilter sews it.
    pub(super) fn star(
        &self,
        [light, dark]: [Coat; 2],
        [n, over]: [usize; 2],
        [long, waist]: [f32; 2],
        [x, y]: [f32; 2],
    ) {
        let step = std::f32::consts::PI / n as f32;
        if light == dark {
            let outline: Vec<[f32; 2]> = (0..2 * n)
                .map(|i| {
                    let a = std::f32::consts::FRAC_PI_2 + step * i as f32;
                    let r = if i % 2 == 0 { long } else { waist };
                    [x + r * a.cos(), y + r * a.sin()]
                })
                .collect();
            return self.fill(light, &outline, over);
        }
        for i in 0..n {
            let a = std::f32::consts::FRAC_PI_2 + 2.0 * step * i as f32;
            let tip = [x + long * a.cos(), y + long * a.sin()];
            for (side, coat) in [(1.0, light), (-1.0, dark)] {
                let h = a + side * step;
                let hip = [x + waist * h.cos(), y + waist * h.sin()];
                self.fill(coat, &[[x, y], tip, hip], over);
            }
        }
    }

    /// A ribbon through the points `[x, y, wide]` of the figure.
    pub(super) fn ribbon(&self, coat: Coat, path: &[[f32; 3]], over: usize) {
        let point = |p: [f32; 3]| Vec2::new(p[0], p[1]);
        // At a bend, the way across is the mean of its two stretches'.
        let way = |i: usize| {
            let ahead = path.get(i + 1).map(|p| point(*p) - point(path[i]));
            let behind = i.checked_sub(1).map(|h| point(path[i]) - point(path[h]));
            let sum = ahead.map_or(Vec2::ZERO, Vec2::normalize_or_zero)
                + behind.map_or(Vec2::ZERO, Vec2::normalize_or_zero);
            sum.normalize_or(Vec2::X).perp()
        };
        let banks: Vec<[Vec2; 2]> = (0..path.len())
            .map(|i| {
                let off = way(i) * path[i][2] / 2.0;
                [point(path[i]) + off, point(path[i]) - off]
            })
            .collect();
        // One piece as far as it does not run into itself.
        let outline = |from: usize, to: usize| -> Vec<Vec2> {
            let left = banks[from..=to].iter().map(|b| b[0]);
            left.chain(banks[from..=to].iter().rev().map(|b| b[1]))
                .collect()
        };
        let mut from = 0;
        while from + 1 < path.len() {
            let to = run_of(from + 1, path.len(), |to| simple(&outline(from, to)));
            let piece: Vec<[f32; 2]> = outline(from, to).iter().map(|p| p.to_array()).collect();
            self.fill(coat, &piece, over);
            from = to;
        }
    }

    /// Sews the flat drawing `what`, `half` as wide and as high as that to
    /// each side, on the figure's point `at`: a flower or a bee that comes
    /// more than once is cut once.
    pub(super) fn sew(&self, what: &Work, half: f32, [x, y]: [f32; 2]) {
        let k = self.canvas.k;
        let there = self.patch.on([x * k, y * k]).to_array();
        let place = self.canvas.patch(there, self.patch.stand.y_axis);
        let (at, turn) = self.canvas.seat([half * k; 2], &place);
        let mut sewn = self.canvas.sewn.borrow_mut();
        sewn.push((what.clone(), at, turn));
    }

    /// A cord couched along the points of the figure, half sunk in the cloth:
    /// what a line costs least as.
    pub(super) fn cord(&self, w: &mut Work, coat: Coat, path: &[[f32; 2]], radius: f32) {
        let k = self.canvas.k;
        let on = |p: &[f32; 2]| self.patch.on(p.map(|v| v * k)).to_array();
        for pair in path.windows(2) {
            let [a, b] = [&pair[0], &pair[1]].map(on);
            self.canvas.rope(w, coat, [a, b], 2, radius * k);
        }
    }

    /// `mood`'s own figure, `half` across from its middle at `[x, y]` to its
    /// edge.
    pub(super) fn figure(&self, mood: Mood, coat: Coat, half: f32, [x, y]: [f32; 2], over: usize) {
        for piece in device::pieces(mood) {
            let outline: Vec<[f32; 2]> = piece
                .iter()
                .map(|p| [x + p[0] * half, y + p[1] * half])
                .collect();
            self.fill(coat, &outline, over);
        }
    }

    /// A patch sewn over the figure's middle, `[wide, high]` half across and
    /// a little `askew` (radians), two big stitches over each edge.
    pub(super) fn patch(&self, [coat, thread]: [Coat; 2], [wide, high]: [f32; 2], askew: f32) {
        let mut table = Canvas::table(self.canvas.k);
        table.stitch = self.canvas.stitch;
        let b = Brush::at_table(&table);
        b.oblong(coat, [-wide, -high], [wide, high], 1);
        for t in [-0.5f32, 0.5] {
            for (x, y, upright) in [
                (t * wide, high, true),
                (t * wide, -high, true),
                (wide, t * high, false),
                (-wide, t * high, false),
            ] {
                let [hx, hy] = if upright {
                    [0.003, 0.012]
                } else {
                    [0.012, 0.003]
                };
                b.oblong(thread, [x - hx, y - hy], [x + hx, y + hy], 2);
            }
        }
        let mut sewn = Work::new();
        table.hang(&mut sewn);
        let half = [wide, high].map(|v| v * self.canvas.k);
        let (at, turn) = self.canvas.seat(half, &self.patch.turned(askew));
        self.canvas.sewn.borrow_mut().push((sewn, at, turn));
    }
}
