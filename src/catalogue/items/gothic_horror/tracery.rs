//! The drowned parish's mason and smith (#972): what is cut to a template.
//!
//! Tracery is the set's signature: pointed openings with cusps, roses,
//! crockets, iron like lace. A [`Tracery`] is a list of plates (any outline,
//! with holes), blocks, bars and runs of them, written as shape grammars
//! ([`grammar`](super::grammar)): a record holds a rose window in the bytes
//! of three plain parts, and a building's stones of one coat draw as one
//! mesh. What comes back many times on a piece, such as a pinnacle, is cut
//! once as a [`Motif`] and set where it is wanted.
//!
//! It is drawn in metres round its own origin, its front toward -Z.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{aim_y, id_quat, plus, quat_mul, quat_y, quat_z, turned};
use crate::pds::Fp4;

use super::coats::Coat;

/// A point of an outline: how far along X, how high.
pub(super) type P = [f32; 2];

// ---------------------------------------------------------------------------
// Outlines
// ---------------------------------------------------------------------------

/// A two-centred pointed arch over the middle of its opening.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arch {
    /// Half the opening's width.
    pub half: f32,
    /// How high its two arcs spring.
    pub spring: f32,
    /// The arcs' radius as a share of the width: 1 is equilateral, more is
    /// steeper.
    pub sharp: f32,
}

impl Arch {
    fn radius(self) -> f32 {
        2.0 * self.half * self.sharp
    }

    /// How high its point is.
    pub fn apex(self) -> f32 {
        let r = self.radius();
        self.spring + (r * r - (r - self.half).powi(2)).sqrt()
    }

    /// The arch `by` inside this one, struck from the same centres.
    pub fn inset(self, by: f32) -> Self {
        let half = self.half - by;
        Self {
            half,
            sharp: (self.radius() - by) / (2.0 * half),
            ..self
        }
    }

    /// From the right springer over the point to the left one, `n` steps to
    /// an arc.
    pub fn head(self, n: usize) -> Vec<P> {
        let r = self.radius();
        let end = ((r - self.half) / r).acos();
        let right: Vec<P> = (0..=n)
            .map(|i| {
                let a = end * i as f32 / n as f32;
                [self.half - r + r * a.cos(), self.spring + r * a.sin()]
            })
            .collect();
        let left = right.iter().rev().skip(1).map(|&[x, y]| [-x, y]);
        right.iter().copied().chain(left).collect()
    }

    /// The whole opening over a sill at `sill`, counterclockwise from its
    /// foot on the left.
    pub fn opening(self, sill: f32, n: usize) -> Vec<P> {
        let mut outline = vec![[-self.half, sill], [self.half, sill]];
        outline.extend(self.head(n));
        outline
    }

    /// The band between this arch and the one `by` inside it, down to
    /// `sill` on both sides.
    pub fn band(self, by: f32, sill: f32, n: usize) -> Vec<P> {
        let inner = self.inset(by);
        let mut outline = vec![[self.half, sill]];
        outline.extend(self.head(n));
        outline.push([-self.half, sill]);
        outline.push([-inner.half, sill]);
        outline.extend(inner.head(n).into_iter().rev());
        outline.push([inner.half, sill]);
        outline
    }
}

/// `outline` moved by `by`.
pub(super) fn moved(outline: &[P], by: P) -> Vec<P> {
    outline
        .iter()
        .map(|&[x, y]| [x + by[0], y + by[1]])
        .collect()
}

/// `outline` sized by `by` about the origin, then turned by `turn`.
pub(super) fn spun(outline: &[P], by: f32, turn: f32) -> Vec<P> {
    let (s, c) = turn.sin_cos();
    outline
        .iter()
        .map(|&[x, y]| [by * (x * c - y * s), by * (x * s + y * c)])
        .collect()
}

/// A round outline.
pub(super) fn ring(at: P, r: f32, n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = TAU * (i as f32 + 0.5) / n as f32;
            [at[0] + r * a.cos(), at[1] + r * a.sin()]
        })
        .collect()
}

/// A trefoil, a quatrefoil: `lobes` round lobes with cusps between them,
/// `r` from its middle to a lobe's edge, `steps` to a lobe, its first lobe
/// at `turn`.
pub(super) fn foil(at: P, r: f32, lobes: usize, steps: usize, turn: f32) -> Vec<P> {
    let half = PI / lobes as f32;
    // Lobes a little larger than what makes neighbours touch.
    let share = half.sin() * 1.12;
    let out = r / (1.0 + share);
    let lobe = out * share;
    // Where two neighbours meet, on the line between them.
    let meet = out * half.cos() + (lobe * lobe - (out * half.sin()).powi(2)).sqrt();
    let open = (meet * half.sin()).atan2(meet * half.cos() - out);
    let mut outline = Vec::new();
    for i in 0..lobes {
        let to = turn + TAU * i as f32 / lobes as f32;
        for k in 0..steps {
            let a = to - open + 2.0 * open * k as f32 / steps as f32;
            outline.push([
                at[0] + out * to.cos() + lobe * a.cos(),
                at[1] + out * to.sin() + lobe * a.sin(),
            ]);
        }
    }
    outline
}

// ---------------------------------------------------------------------------
// Holes
// ---------------------------------------------------------------------------

fn cross(a: P, b: P, c: P) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn area(outline: &[P]) -> f32 {
    let n = outline.len();
    (0..n)
        .map(|i| {
            let [a, b] = [outline[i], outline[(i + 1) % n]];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum()
}

/// Whether the open segments `a`-`b` and `c`-`d` cross.
fn crosses(a: P, b: P, c: P, d: P) -> bool {
    let apart = |p, q, r, s| {
        let sides = [cross(p, q, r), cross(p, q, s)];
        sides[0].min(sides[1]) < -1.0e-7 && sides[0].max(sides[1]) > 1.0e-7
    };
    apart(a, b, c, d) && apart(c, d, a, b)
}

/// Whether `to` lies on the inner side of the corner `at` of a ring that is
/// walked with its inside to the left. A corner already cut to stands in the
/// outline twice, and only one of the two looks towards `to`.
fn faces(ring: &[P], at: usize, to: P) -> bool {
    let n = ring.len();
    let [a, b, c] = [ring[(at + n - 1) % n], ring[at], ring[(at + 1) % n]];
    let left = |a: P, b: P, p: P| (b[0] - a[0]) * (p[1] - a[1]) > (b[1] - a[1]) * (p[0] - a[0]);
    if left(a, b, c) {
        left(a, b, to) && left(b, c, to)
    } else {
        left(a, b, to) || left(b, c, to)
    }
}

/// `hole` turned by a few millimetres: the mesher stumbles over the corners
/// of two holes that lie in one line.
fn askew(hole: &[P], nth: usize) -> Vec<P> {
    let n = hole.len() as f32;
    let middle = [0, 1].map(|k| hole.iter().map(|p| p[k]).sum::<f32>() / n);
    let from = moved(hole, middle.map(|v| -v));
    let wide = from.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f32::max);
    let turn = 0.005 * (1.0 + 0.35 * (nth % 3) as f32) / wide;
    moved(&spun(&from, 1.0, turn), middle)
}

/// One outline that runs round `outer` and every one of `holes`, each
/// reached by a cut from the nearest corner that sees it: the mesher knows
/// no holes, but it does know a cut.
fn cut_out(outer: &[P], holes: &[Vec<P>]) -> Vec<P> {
    let wound = |points: &[P], left: bool| -> Vec<P> {
        if (area(points) > 0.0) == left {
            points.to_vec()
        } else {
            points.iter().rev().copied().collect()
        }
    };
    let mut outline = wound(outer, true);
    let mut left: Vec<Vec<P>> = holes
        .iter()
        .enumerate()
        .map(|(i, hole)| wound(&askew(hole, i), false))
        .collect();
    while !left.is_empty() {
        let mut best: Option<(f32, usize, usize, usize)> = None;
        for (h, hole) in left.iter().enumerate() {
            for (i, &from) in hole.iter().enumerate() {
                for (j, &to) in outline.iter().enumerate() {
                    let far = (from[0] - to[0]).powi(2) + (from[1] - to[1]).powi(2);
                    if best.is_some_and(|(least, ..)| far >= least) {
                        continue;
                    }
                    let free = |ring: &[P]| {
                        (0..ring.len())
                            .all(|k| !crosses(from, to, ring[k], ring[(k + 1) % ring.len()]))
                    };
                    if faces(&outline, j, from)
                        && faces(hole, i, to)
                        && free(&outline)
                        && left.iter().all(|other| free(other))
                    {
                        best = Some((far, h, i, j));
                    }
                }
            }
        }
        let Some((_, h, i, j)) = best else { break };
        let hole = left.swap_remove(h);
        let round = (0..=hole.len()).map(|k| hole[(i + k) % hole.len()]);
        let tail = outline.split_off(j);
        outline.extend([tail[0]]);
        outline.extend(round);
        outline.extend(tail);
    }
    outline
}

// ---------------------------------------------------------------------------
// The template
// ---------------------------------------------------------------------------

/// How a block is drawn and met.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mesh {
    Bar,
    Solid,
    Round,
}

impl Mesh {
    pub fn name(self) -> &'static str {
        match self {
            Mesh::Bar => "Bar",
            Mesh::Solid => "Solid",
            Mesh::Round => "Round",
        }
    }

    pub fn letter(self) -> char {
        self.name().as_bytes()[0] as char
    }
}

#[derive(Clone, PartialEq)]
pub(super) enum Bit {
    Block {
        coat: Coat,
        at: [f32; 3],
        turn: Fp4,
        size: [f32; 3],
        taper: f32,
        mesh: Mesh,
    },
    /// A bar between two points, `roll` its turn about its own length.
    Strut {
        coat: Coat,
        a: [f32; 3],
        b: [f32; 3],
        wide: f32,
        deep: f32,
        roll: f32,
        taper: f32,
    },
    /// Bars along a path in the plane at `z`, each drawn out by `over` at
    /// both ends, so that neighbours close their corner.
    Run {
        coat: Coat,
        path: Vec<P>,
        closed: bool,
        z: f32,
        wide: f32,
        deep: f32,
        roll: f32,
        over: f32,
        side: f32,
    },
    Plate {
        coat: Coat,
        at: [f32; 3],
        turn: Fp4,
        outline: Vec<P>,
    },
    Set {
        motif: usize,
        at: [f32; 3],
        turn: Fp4,
    },
}

/// A group cut once and set many times.
#[derive(Clone, Copy, Debug)]
pub(in crate::catalogue::items) struct Motif(usize);

/// See the module docs.
#[derive(Clone, Default)]
pub(in crate::catalogue::items) struct Tracery {
    pub(super) bits: Vec<Bit>,
    pub(super) motifs: Vec<Vec<Bit>>,
}

/// `bits` with their motifs called by their `place`.
pub(super) fn renumbered(bits: Vec<Bit>, place: &[usize]) -> Vec<Bit> {
    bits.into_iter()
        .map(|bit| match bit {
            Bit::Set { motif, at, turn } => Bit::Set {
                motif: place[motif],
                at,
                turn,
            },
            bit => bit,
        })
        .collect()
}

impl Tracery {
    pub(in crate::catalogue::items) fn new() -> Self {
        Self::default()
    }

    // -- blocks --

    fn block_as(
        &mut self,
        mesh: Mesh,
        coat: Coat,
        size: [f32; 3],
        at: [f32; 3],
        turn: Fp4,
        taper: f32,
    ) {
        self.bits.push(Bit::Block {
            coat,
            at,
            turn,
            size,
            taper,
            mesh,
        });
    }

    /// A box round `at`.
    pub fn block(&mut self, coat: Coat, size: [f32; 3], at: [f32; 3]) {
        self.block_as(Mesh::Bar, coat, size, at, id_quat(), 0.0);
    }

    /// A box round `at` that a visitor walks into.
    pub fn solid(&mut self, coat: Coat, size: [f32; 3], at: [f32; 3]) {
        self.block_as(Mesh::Solid, coat, size, at, id_quat(), 0.0);
    }

    /// A solid box round `at`, turned.
    pub fn solid_turned(&mut self, coat: Coat, size: [f32; 3], at: [f32; 3], turn: Fp4) {
        self.block_as(Mesh::Solid, coat, size, at, turn, 0.0);
    }

    /// A solid box round `at`, narrowed to its top by the share `taper`.
    pub fn solid_tapered(&mut self, coat: Coat, size: [f32; 3], at: [f32; 3], taper: f32) {
        self.block_as(Mesh::Solid, coat, size, at, id_quat(), taper);
    }

    /// A drum about the upright through the origin, `r` its radius, from
    /// `foot` to `top`, narrowed to its top by the share `taper`.
    pub(in crate::catalogue::items) fn round(
        &mut self,
        coat: Coat,
        r: f32,
        [foot, top]: [f32; 2],
        taper: f32,
    ) {
        let size = [2.0 * r, top - foot, 2.0 * r];
        let at = [0.0, (foot + top) / 2.0, 0.0];
        self.block_as(Mesh::Round, coat, size, at, id_quat(), taper);
    }

    /// A box round `at`, turned.
    pub fn block_turned(&mut self, coat: Coat, size: [f32; 3], at: [f32; 3], turn: Fp4) {
        self.block_as(Mesh::Bar, coat, size, at, turn, 0.0);
    }

    /// A box standing on `foot`, narrowed to its top by the share `taper`
    /// and leaned by `turn` about its foot.
    pub fn spike(&mut self, coat: Coat, size: [f32; 3], foot: [f32; 3], turn: Fp4, taper: f32) {
        let up = turned(turn, [0.0, size[1] / 2.0, 0.0]);
        self.block_as(Mesh::Bar, coat, size, plus(foot, up), turn, taper);
    }

    /// A bar from `a` to `b`, `wide` across and `deep`, turned by `roll`
    /// about its own length and narrowed to `b` by the share `taper`.
    pub fn strut(
        &mut self,
        coat: Coat,
        a: [f32; 3],
        b: [f32; 3],
        [wide, deep]: [f32; 2],
        roll: f32,
        taper: f32,
    ) {
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let flat = run[2].abs() < 1.0e-4;
        if flat && run[1] < 0.0 && taper == 0.0 {
            // The grammar turns a bar up from its foot.
            return self.strut(coat, b, a, [wide, deep], -roll, taper);
        }
        if run[1] < -0.9 * long {
            let turn = if flat {
                quat_z(-run[0].atan2(run[1]))
            } else {
                aim_y(run.map(|v| v / long))
            };
            let turn = quat_mul(turn, quat_y(roll));
            let middle = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
            self.block_as(Mesh::Bar, coat, [wide, long, deep], middle, turn, taper);
            return;
        }
        self.bits.push(Bit::Strut {
            coat,
            a,
            b,
            wide,
            deep,
            roll: if wide == deep { roll.abs() } else { roll },
            taper,
        });
    }

    /// A moulding set on edge along `path` in the plane at `z`: its section
    /// is a square of side `w` standing on its corner. `closed` joins its
    /// ends.
    pub fn roll(&mut self, coat: Coat, path: &[P], w: f32, z: f32, closed: bool) {
        self.run(coat, path, closed, z, [w, w], [FRAC_PI_4, w * 0.22, 0.0]);
    }

    /// A flat bar along `path` round the plane at `z`.
    pub fn bars(&mut self, coat: Coat, path: &[P], [w, d]: [f32; 2], z: f32, closed: bool) {
        self.run(coat, path, closed, z, [w, d], [0.0, w * 0.12, 0.0]);
    }

    /// `side` puts the run on the right side of its path, 0 on its middle.
    fn run(
        &mut self,
        coat: Coat,
        path: &[P],
        closed: bool,
        z: f32,
        [wide, deep]: [f32; 2],
        [roll, over, side]: [f32; 3],
    ) {
        self.bits.push(Bit::Run {
            coat,
            path: path.to_vec(),
            closed,
            z,
            wide,
            deep,
            roll,
            over,
            side,
        });
    }

    // -- plates --

    /// A sheet with no thickness, seen from both sides, in the plane at
    /// `z`.
    pub fn plate(&mut self, coat: Coat, outline: &[P], z: f32) {
        self.plate_turned(coat, outline, [0.0, 0.0, z], id_quat());
    }

    /// The same, turned by `turn` round the origin and moved to `at`.
    pub fn plate_turned(&mut self, coat: Coat, outline: &[P], at: [f32; 3], turn: Fp4) {
        self.bits.push(Bit::Plate {
            coat,
            at,
            turn,
            outline: outline.to_vec(),
        });
    }

    /// A sheet with `holes` in it.
    pub fn pierced(&mut self, coat: Coat, outline: &[P], holes: &[Vec<P>], z: f32) {
        self.plate(coat, &cut_out(outline, holes), z);
    }

    /// The inside of an opening through a wall, from `front` to `back`:
    /// blocks laid along `outline` (counterclockwise) on its outer side.
    pub fn reveal(&mut self, coat: Coat, outline: &[P], sides: [f32; 2], closed: bool) {
        self.lining(coat, outline, sides, closed, 0.05);
    }

    fn lining(
        &mut self,
        coat: Coat,
        outline: &[P],
        [front, back]: [f32; 2],
        closed: bool,
        thick: f32,
    ) {
        // Behind the sheets by a hair, and past its corners by one.
        let deep = back - front - 0.003;
        let z = (front + back) / 2.0;
        self.run(coat, outline, closed, z, [thick, deep], [0.0, 0.0015, 1.0]);
    }

    /// A wall of `outline` from `front` to `back` with `holes` through it:
    /// a sheet for either face, and the inside of every opening. Its own
    /// ends and top are left to what trims them.
    pub fn wall(&mut self, coat: Coat, outline: &[P], holes: &[Vec<P>], [front, back]: [f32; 2]) {
        let cut = cut_out(outline, holes);
        self.plate(coat, &cut, front);
        self.plate(coat, &cut, back);
        for hole in holes {
            self.lining(coat, hole, [front, back], true, 0.03);
        }
    }

    /// A stone cut to `outline` (counterclockwise), from `front` to `back`:
    /// its two faces and its edge all round.
    pub fn cut(&mut self, coat: Coat, outline: &[P], [front, back]: [f32; 2]) {
        self.plate(coat, outline, front);
        self.plate(coat, outline, back);
        let inward: Vec<P> = outline.iter().rev().copied().collect();
        self.lining(coat, &inward, [front, back], true, 0.02);
    }

    /// The edge of such a stone along a part of its outline, walked
    /// clockwise.
    pub fn edge(&mut self, coat: Coat, inward: &[P], sides: [f32; 2]) {
        self.lining(coat, inward, sides, false, 0.02);
    }

    /// The same with `holes` through it.
    pub fn cut_with(&mut self, coat: Coat, outline: &[P], holes: &[Vec<P>], sides: [f32; 2]) {
        self.wall(coat, outline, holes, sides);
        let inward: Vec<P> = outline.iter().rev().copied().collect();
        self.lining(coat, &inward, sides, true, 0.02);
    }

    // -- motifs --

    /// Keep `part` to be set by [`set`](Self::set). What is kept already is
    /// not kept twice.
    pub(in crate::catalogue::items) fn motif(&mut self, part: Tracery) -> Motif {
        let mut place: Vec<usize> = Vec::new();
        for bits in part.motifs {
            let kept = self.keep(renumbered(bits, &place));
            place.push(kept);
        }
        Motif(self.keep(renumbered(part.bits, &place)))
    }

    pub(super) fn keep(&mut self, bits: Vec<Bit>) -> usize {
        let known = self.motifs.iter().position(|kept| *kept == bits);
        known.unwrap_or_else(|| {
            self.motifs.push(bits);
            self.motifs.len() - 1
        })
    }

    pub(in crate::catalogue::items) fn set(&mut self, motif: Motif, at: [f32; 3], turn: Fp4) {
        self.bits.push(Bit::Set {
            motif: motif.0,
            at,
            turn,
        });
    }

    /// Set `part` once, where it will not come back.
    pub fn add(&mut self, part: Tracery, at: [f32; 3], turn: Fp4) {
        let motif = self.motif(part);
        self.set(motif, at, turn);
    }

    /// Set `part` once and what it sets itself beside it: two buildings that
    /// share a pinnacle say it once, whichever grammar they end in.
    pub(in crate::catalogue::items) fn join(&mut self, part: Tracery, at: [f32; 3], turn: Fp4) {
        let mut place: Vec<usize> = Vec::new();
        for bits in part.motifs {
            let kept = self.keep(renumbered(bits, &place));
            place.push(kept);
        }
        let (sets, loose): (Vec<Bit>, Vec<Bit>) = renumbered(part.bits, &place)
            .into_iter()
            .partition(|bit| matches!(bit, Bit::Set { .. }));
        if !loose.is_empty() {
            let loose = Motif(self.keep(loose));
            self.set(loose, at, turn);
        }
        for bit in sets {
            if let Bit::Set {
                motif,
                at: own,
                turn: by,
            } = bit
            {
                let at = plus(at, turned(turn, own));
                self.set(Motif(motif), at, quat_mul(turn, by));
            }
        }
    }

    /// Draw `part` at `at` as if it had been drawn here: what it has in
    /// common with this one is written once.
    pub fn merge(&mut self, part: Tracery, at: [f32; 3]) {
        let mut place: Vec<usize> = Vec::new();
        for bits in part.motifs {
            let kept = self.keep(renumbered(bits, &place));
            place.push(kept);
        }
        for mut bit in renumbered(part.bits, &place) {
            match &mut bit {
                Bit::Block { at: own, .. }
                | Bit::Plate { at: own, .. }
                | Bit::Set { at: own, .. } => *own = plus(*own, at),
                Bit::Strut { a, b, .. } => [*a, *b] = [plus(*a, at), plus(*b, at)],
                Bit::Run { path, z, .. } => {
                    *path = moved(path, [at[0], at[1]]);
                    *z += at[2];
                }
            }
            self.bits.push(bit);
        }
    }
}
