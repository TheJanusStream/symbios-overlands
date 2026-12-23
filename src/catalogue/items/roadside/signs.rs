//! The sign painters and the tube benders of the strip (#972): boards in the
//! shapes of 1956, arrows, starbursts, and pictures in neon, never words.
//!
//! Everything here is drawn as one stands before it: x to the right, y up,
//! and z toward the viewer, the board's face in the plane z = 0. [`front`]
//! turns a drawing to a piece's front (-Z), where the viewer's right is -X.
//!
//! A [`Pen`] is one drawing in bars, rods and cut sheets, and becomes one
//! part. What blinks is a part of its own that slides through its board
//! ([`blinking`]): a tube behind an opaque board is a tube that is out.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::steampunk::wrought::{P, Wrought};
use crate::catalogue::items::util::{
    aim_y, firm, id_quat, plus, quat_mul, quat_x, quat_y, slab, tipped, turned,
};
use crate::pds::{Fp, Fp3, Fp4, Generator, Slide, SlideTerm};

use super::coats::Coat;

/// A drawing in the strip's own paints.
pub(super) type Pen = Wrought<Coat>;

/// The turn of what is seen from a piece's front, and from its back.
pub(super) fn front() -> Fp4 {
    quat_y(PI)
}
pub(super) fn back() -> Fp4 {
    id_quat()
}

// ---------------------------------------------------------------------------
// Lines
// ---------------------------------------------------------------------------

/// The points of a circle, the first at the top, on clockwise.
pub(super) fn circle([x, y]: P, r: f32, n: usize) -> Vec<P> {
    ellipse([x, y], [r, r], n)
}

pub(super) fn ellipse([x, y]: P, [a, b]: P, n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let turn = TAU * i as f32 / n as f32;
            [x + a * turn.sin(), y + b * turn.cos()]
        })
        .collect()
}

/// `path` as large as `by`, its origin moved to `at`.
pub(super) fn sized(path: &[P], by: f32, at: P) -> Vec<P> {
    path.iter()
        .map(|[x, y]| [at[0] + x * by, at[1] + y * by])
        .collect()
}

/// `path` and its first point again.
pub(super) fn closed(path: &[P]) -> Vec<P> {
    let mut path = path.to_vec();
    path.push(path[0]);
    path
}

fn between(a: P, b: P, share: f32) -> P {
    [0, 1].map(|k| a[k] + (b[k] - a[k]) * share)
}

fn apart(a: P, b: P) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The point `t` of the way from `b` to `c` on the curve through all four.
fn curved([a, b, c, d]: [P; 4], t: f32) -> P {
    [0, 1].map(|k| {
        let [a, b, c, d] = [a[k], b[k], c[k], d[k]];
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    })
}

/// A smooth closed line through `corners`, each stretch in `per` steps.
pub(super) fn smooth(corners: &[P], per: usize) -> Vec<P> {
    let n = corners.len();
    let at = |i: usize| corners[i % n];
    (0..n * per)
        .map(|k| {
            let i = k / per + n;
            let run = [at(i - 1), at(i), at(i + 1), at(i + 2)];
            curved(run, (k % per) as f32 / per as f32)
        })
        .collect()
}

/// A smooth line from the first of `stations` to the last.
pub(super) fn flowing(stations: &[P], per: usize) -> Vec<P> {
    let last = stations.len() - 1;
    let mut path: Vec<P> = (0..last * per)
        .map(|k| {
            let i = k / per;
            let before = stations[i.saturating_sub(1)];
            let after = stations[(i + 2).min(last)];
            let run = [before, stations[i], stations[i + 1], after];
            curved(run, (k % per) as f32 / per as f32)
        })
        .collect();
    path.push(stations[last]);
    path
}

/// `n` points spaced evenly along `path`, both ends among them.
pub(super) fn spaced(path: &[P], n: usize) -> Vec<P> {
    let long: f32 = path.windows(2).map(|p| apart(p[0], p[1])).sum();
    let mut out = Vec::new();
    let (mut leg, mut before) = (0, 0.0);
    for i in 0..n {
        let want = long * i as f32 / (n - 1) as f32;
        while leg + 2 < path.len() && before + apart(path[leg], path[leg + 1]) < want {
            before += apart(path[leg], path[leg + 1]);
            leg += 1;
        }
        let here = apart(path[leg], path[leg + 1]).max(1.0e-4);
        out.push(between(path[leg], path[leg + 1], (want - before) / here));
    }
    out
}

/// The outline of a ribbon along `path`, from the first of `wide` to the
/// second; with a `head`, it ends in an arrow's: how far it reaches past the
/// path's end and how far to each side.
pub(super) fn ribbon(path: &[P], wide: [f32; 2], head: Option<P>) -> Vec<P> {
    let n = path.len() - 1;
    let way = |i: usize| {
        let [a, b] = [path[i.saturating_sub(1)], path[(i + 1).min(n)]];
        let long = apart(a, b);
        [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
    };
    let side = |i: usize, by: f32| {
        let [x, y] = way(i);
        let half = by * (wide[0] + (wide[1] - wide[0]) * i as f32 / n as f32) / 2.0;
        [path[i][0] - y * half, path[i][1] + x * half]
    };
    let mut out: Vec<P> = (0..=n).map(|i| side(i, 1.0)).collect();
    if let Some([reach, half]) = head {
        let ([x, y], [px, py]) = (way(n), path[n]);
        out.push([px - y * half, py + x * half]);
        out.push([px + x * reach, py + y * reach]);
        out.push([px + y * half, py - x * half]);
    }
    out.extend((0..=n).rev().map(|i| side(i, -1.0)));
    out
}

/// `path` without the points at which it hardly turns: two bars or two tubes
/// that run straight on into each other would have their sides in one plane.
fn taut(path: &[P], closed: bool) -> Vec<P> {
    let n = path.len();
    let turns = |a: P, b: P, c: P| {
        let [u, v] = [[b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]];
        let (cross, dot) = (u[0] * v[1] - u[1] * v[0], u[0] * v[0] + u[1] * v[1]);
        cross.atan2(dot).abs() > 0.06
    };
    let mut out: Vec<P> = Vec::new();
    for (i, &p) in path.iter().enumerate() {
        let next = path[(i + 1) % n];
        let end = !closed && (i == 0 || i == n - 1);
        let last = out.last().copied().unwrap_or(path[n - 1]);
        if end || turns(last, p, next) {
            out.push(p);
        }
    }
    out
}

/// `outline` with an even number of points: the bars round it take turns.
fn evened(outline: &[P]) -> Vec<P> {
    let mut out = outline.to_vec();
    if out.len() % 2 == 1 {
        let n = out.len();
        let leg = |i: &usize| apart(out[*i], out[(i + 1) % n]);
        let longest = (0..n).max_by(|a, b| leg(a).total_cmp(&leg(b))).unwrap_or(0);
        // Bent a little, for the same reason.
        let [a, b] = [out[longest], out[(longest + 1) % n]];
        let [x, y] = between(a, b, 0.5);
        let by = 0.018;
        out.insert(
            longest + 1,
            [x - by * (b[1] - a[1]), y + by * (b[0] - a[0])],
        );
    }
    out
}

// ---------------------------------------------------------------------------
// Boards
// ---------------------------------------------------------------------------

/// `outline` as a band goes round it.
pub(super) fn rim(outline: &[P]) -> Vec<P> {
    evened(&taut(outline, true))
}

/// A sign's box: `outline` enamelled before and behind, `deep` from the face
/// to the back, and a bright band round it that stands a little proud.
pub(super) fn board(pen: &mut Pen, outline: &[P], deep: f32, [face, rear, edge]: [Coat; 3]) {
    let outline = &rim(outline)[..];
    pen.sheet(face, outline, 0.0);
    pen.sheet(rear, outline, -deep);
    let wide = (deep * 0.35).clamp(0.03, 0.07);
    pen.ring(edge, outline, wide, deep + 0.03, -deep / 2.0);
}

/// The soft boomerang of every counter top of the year, about `wide` across,
/// pointing down.
pub(super) fn boomerang(wide: f32, high: f32) -> Vec<P> {
    const CORNERS: [P; 8] = [
        [-0.50, 0.32],
        [-0.36, 0.50],
        [0.00, 0.20],
        [0.38, 0.46],
        [0.50, 0.22],
        [0.24, -0.20],
        [-0.02, -0.50],
        [-0.26, -0.16],
    ];
    smooth(&CORNERS.map(|[x, y]| [x * wide, y * high]), 4)
}

/// A painter's palette, about `wide` across.
pub(super) fn palette(wide: f32, high: f32) -> Vec<P> {
    const CORNERS: [P; 8] = [
        [-0.50, 0.02],
        [-0.33, 0.43],
        [0.08, 0.49],
        [0.46, 0.27],
        [0.47, -0.12],
        [0.20, -0.20],
        [0.00, -0.46],
        [-0.36, -0.40],
    ];
    smooth(&CORNERS.map(|[x, y]| [x * wide, y * high]), 4)
}

/// A plate with round corners.
pub(super) fn plate(wide: f32, high: f32, corner: f32) -> Vec<P> {
    let [x, y] = [wide / 2.0 - corner, high / 2.0 - corner];
    let mut out = Vec::new();
    for (i, [cx, cy]) in [[x, y], [x, -y], [-x, -y], [-x, y]].into_iter().enumerate() {
        for k in 0..4 {
            let turn = PI / 2.0 * (i as f32 + k as f32 / 3.0);
            out.push([cx + corner * turn.sin(), cy + corner * turn.cos()]);
        }
    }
    out
}

/// A star of `points` rays, its first upright.
pub(super) fn star(points: usize, [far, near]: P) -> Vec<P> {
    (0..2 * points)
        .map(|i| {
            let turn = PI * i as f32 / points as f32;
            let r = [far, near][i % 2];
            [r * turn.sin(), r * turn.cos()]
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Light
// ---------------------------------------------------------------------------

/// How far the tubes of a board's pictures stand off its face.
const TUBE_Z: f32 = 0.026;

/// A tube bent along `path`, `r` its radius.
pub(super) fn tube(pen: &mut Pen, coat: Coat, path: &[P], r: f32) {
    let path = taut(path, false).into_iter();
    let path: Vec<[f32; 4]> = path.map(|[x, y]| [x, y, TUBE_Z, r]).collect();
    pen.cane(coat, &path);
}

/// Bulbs of radius `r` at `points`, their glass toward the viewer and `tall`.
pub(super) fn bulbs(pen: &mut Pen, coat: Coat, points: &[P], r: f32, tall: f32) {
    let ahead = aim_y([0.0, 0.0, 1.0]);
    for &[x, y] in points {
        pen.drum(coat, [r, tall], [x, y, tall * 0.3], ahead, 0.4);
    }
}

/// How far a blinking part swings: a tube comes out of its board by this and
/// a half, and goes in by three quarters of it.
const OUT: f32 = 0.05;

/// `part`, one of `of` (two or three) that take turns, each seen for its share
/// of `seconds`. A board needs 6 cm behind its face to hide it.
///
/// Two swings, the second twice as fast and half as wide, add up to a wave
/// that stands above its middle for a third of its time.
pub(super) fn blinking(mut part: Generator, turn: usize, of: usize, seconds: f32) -> Generator {
    let late = 360.0 * turn as f32 / of as f32;
    let swing = |amplitude: f32, period: f32, phase: f32| SlideTerm::Swing {
        amplitude: Fp(amplitude),
        period: Fp(period),
        phase: Fp(phase % 360.0),
    };
    let mut terms = vec![swing(OUT, seconds, 90.0 + late)];
    if of > 2 {
        terms.push(swing(OUT / 2.0, seconds / 2.0, 90.0 + 2.0 * late));
    }
    part.slide = Some(Slide {
        axis: Fp3([0.0, 0.0, 1.0]),
        terms,
    });
    part
}

/// A run of bulbs that chase one another along `points`: the glass of all of
/// them in `pen`, and the three parts that light in turn, each set down at
/// `at` and turned by `turn` as the pen's own part is.
pub(super) fn chasing(
    pen: &mut Pen,
    points: &[P],
    r: f32,
    at: [f32; 3],
    turn: Fp4,
) -> Vec<Generator> {
    bulbs(pen, Coat::Unlit, points, r, 0.035);
    (0..3)
        .map(|third| {
            let mut lit = Pen::new();
            let own: Vec<P> = points.iter().copied().skip(third).step_by(3).collect();
            bulbs(&mut lit, Coat::Bulb, &own, r * 1.06, 0.045);
            // The light runs toward the end of the points.
            blinking(lit.part(at, turn), (3 - third) % 3, 3, 1.5)
        })
        .collect()
}

/// A drop of glass or brass, `r` across half: two short cones.
pub(super) fn gem(pen: &mut Pen, coat: Coat, r: f32, at: [f32; 3]) {
    let [x, y, z] = at;
    let up = aim_y([0.0, 1.0, 0.0]);
    pen.drum(coat, [r, 0.8 * r], [x, y + 0.4 * r, z], up, 0.5);
    let down = aim_y([0.0, -1.0, 0.0]);
    pen.drum(coat, [r, 0.8 * r], [x, y - 0.4 * r, z], down, 0.5);
}

/// A star with rays all round it, `r` the longest: rods with a drop at every
/// tip, two lengths and two coats by turns.
pub(super) fn sputnik(
    pen: &mut Pen,
    at: [f32; 3],
    r: f32,
    rays: usize,
    [rod, tip, other]: [Coat; 3],
) {
    let thick = (0.022 * r).max(0.012);
    for i in 0..rays {
        // Even over the whole ball, by the golden angle.
        let up = 1.0 - (2.0 * i as f32 + 1.0) / rays as f32;
        let flat = (1.0 - up * up).sqrt();
        let turn = i as f32 * 2.399_963;
        let long = r * [1.0, 0.66][i % 2];
        let way = [flat * turn.cos(), up, flat * turn.sin()];
        let far = |by: f32| [0, 1, 2].map(|k| at[k] + way[k] * by);
        pen.rod(rod, far(0.1 * r), far(long), thick, 0.3);
        gem(
            pen,
            [tip, other][i % 2],
            r * [0.075, 0.055][i % 2],
            far(long),
        );
    }
    gem(pen, rod, r * 0.2, at);
}

/// A sun going down, painted on a wall that `at` lies in and that faces
/// either way along z: bands of the `wall`'s own colour cut it, wider and
/// wider toward its foot.
pub(super) fn sundown(pen: &mut Pen, [sun, wall]: [Coat; 2], r: f32, at: [f32; 3]) {
    let [x, y, z] = at;
    pen.coin(sun, [r, 0.030], at);
    for (down, high) in [(0.10, 0.050), (0.34, 0.085), (0.60, 0.130)] {
        let half = (1.0 - (down + high / 2.0_f32).powi(2)).sqrt();
        pen.block(
            wall,
            [2.0 * r * half, r * high, 0.042],
            [x, y - r * (down + high / 2.0), z],
        );
    }
}

// ---------------------------------------------------------------------------
// Pictures
// ---------------------------------------------------------------------------

/// A picture about one unit tall round the origin: enamel shapes, each over
/// the one before it, and the tubes bent along them.
#[derive(Default)]
pub(super) struct Picture {
    pub fills: Vec<(Coat, Vec<P>)>,
    pub tubes: Vec<(Coat, Vec<P>)>,
}

impl Picture {
    fn fill(mut self, coat: Coat, outline: Vec<P>) -> Self {
        self.fills.push((coat, outline));
        self
    }

    fn line(mut self, coat: Coat, path: Vec<P>) -> Self {
        self.tubes.push((coat, path));
        self
    }

    /// Painted and lit on a board's face, `size` tall, its middle at `at`,
    /// in tubes of radius `r`.
    pub fn draw(&self, pen: &mut Pen, size: f32, at: P, r: f32) {
        self.paint(pen, size, at, 0.0);
        self.light(pen, size, at, r);
    }

    /// Its enamel alone, the first shape 5 mm over the plane at `z`.
    pub fn paint(&self, pen: &mut Pen, size: f32, at: P, z: f32) {
        for (i, (coat, outline)) in self.fills.iter().enumerate() {
            let z = z + 0.005 * (i + 1) as f32;
            pen.sheet(*coat, &sized(outline, size, at), z);
        }
    }

    /// Its tubes alone.
    pub fn light(&self, pen: &mut Pen, size: f32, at: P, r: f32) {
        for (coat, path) in &self.tubes {
            tube(pen, *coat, &sized(path, size, at), r);
        }
    }
}

/// A cup of coffee on its saucer; its steam is [`steam`].
pub(super) fn cup() -> Picture {
    let bowl = vec![
        [-0.34, 0.12],
        [0.28, 0.12],
        [0.25, -0.10],
        [0.13, -0.29],
        [-0.19, -0.29],
        [-0.31, -0.10],
    ];
    let handle = flowing(
        &[[0.27, 0.06], [0.44, 0.05], [0.42, -0.12], [0.21, -0.17]],
        3,
    );
    Picture::default()
        .fill(Coat::Sunset, ellipse([-0.03, -0.34], [0.46, 0.055], 16))
        .fill(Coat::Cream, bowl.clone())
        .fill(Coat::Wood, ellipse([-0.03, 0.12], [0.31, 0.045], 16))
        .line(Coat::Gold, closed(&bowl))
        .line(Coat::Gold, handle)
        .line(
            Coat::Pink,
            vec![
                [-0.48, -0.335],
                [-0.34, -0.395],
                [0.28, -0.395],
                [0.42, -0.335],
            ],
        )
}

/// The steam over a cup, curling one way or the other.
pub(super) fn steam(way: f32) -> Picture {
    let mut steam = Picture::default();
    for (x, tall) in [(-0.22, 0.30), (-0.03, 0.38), (0.16, 0.30)] {
        let at = |t: f32, side: f32| [x + way * 0.055 * side, 0.21 + tall * t];
        let curl = [at(0.0, -0.4), at(0.3, 1.0), at(0.66, -1.0), at(1.0, 0.6)];
        steam = steam.line(Coat::Green, flowing(&curl, 3));
    }
    steam
}

/// A saguaro before the setting sun.
pub(super) fn saguaro() -> Picture {
    let cactus = vec![
        [-0.085, -0.46],
        [-0.085, -0.245],
        [-0.25, -0.245],
        [-0.30, -0.19],
        [-0.30, 0.10],
        [-0.25, 0.145],
        [-0.20, 0.10],
        [-0.20, -0.14],
        [-0.085, -0.14],
        [-0.085, 0.38],
        [-0.045, 0.45],
        [0.045, 0.45],
        [0.085, 0.38],
        [0.085, 0.0],
        [0.195, 0.0],
        [0.195, 0.24],
        [0.245, 0.285],
        [0.295, 0.24],
        [0.295, -0.045],
        [0.24, -0.10],
        [0.085, -0.10],
        [0.085, -0.46],
    ];
    let sun = circle([0.0, 0.02], 0.40, 20);
    Picture::default()
        .fill(Coat::Sunset, sun.clone())
        .fill(Coat::Paint([0.045, 0.25, 0.13]), cactus.clone())
        .line(Coat::Green, cactus)
        .line(Coat::Gold, sun[2..19].to_vec())
}

/// The new moon and two stars over it.
pub(super) fn moon() -> Picture {
    let mut crescent = Vec::new();
    for i in 0..13 {
        let turn = -0.55 + (PI + 1.1) * i as f32 / 12.0;
        crescent.push([0.10 - 0.42 * turn.sin(), 0.42 * turn.cos()]);
    }
    // The inner bow stops short of the horns, or its line runs back on itself.
    for i in 1..10 {
        let turn = PI + 0.42 - (PI + 0.84) * i as f32 / 10.0;
        crescent.push([0.24 - 0.33 * turn.sin(), 0.02 + 0.355 * turn.cos()]);
    }
    let spark = |at: P, r: f32| sized(&star(4, [1.0, 0.24]), r, at);
    Picture::default()
        .fill(Coat::Amber, crescent.clone())
        .fill(Coat::Cream, spark([0.26, 0.14], 0.17))
        .fill(Coat::Cream, spark([0.44, -0.20], 0.10))
        .line(Coat::Gold, closed(&crescent))
        .line(Coat::Green, closed(&spark([0.26, 0.14], 0.17)))
        .line(Coat::Green, closed(&spark([0.44, -0.20], 0.10)))
}

/// A doughnut, iced and sprinkled.
pub(super) fn doughnut() -> Picture {
    let icing: Vec<P> = (0..24)
        .map(|i| {
            let turn = TAU * i as f32 / 24.0;
            let r = 0.375 + 0.028 * (turn * 6.0).sin();
            [r * turn.sin(), r * turn.cos()]
        })
        .collect();
    let mut picture = Picture::default()
        .fill(Coat::Amber, circle([0.0, 0.0], 0.45, 24))
        .fill(Coat::Rose, icing.clone())
        .fill(Coat::Dusk, circle([0.0, 0.0], 0.15, 14))
        .line(Coat::Gold, closed(&circle([0.0, 0.0], 0.46, 20)))
        .line(Coat::Pink, closed(&circle([0.0, 0.0], 0.15, 12)));
    for i in 0..9 {
        let turn = TAU * (i as f32 + 0.3) / 9.0;
        let r = [0.22, 0.31, 0.26][i % 3];
        let lean = turn * 2.7;
        let [x, y] = [r * turn.sin(), r * turn.cos()];
        let [a, b] = [0.032 * lean.sin(), 0.032 * lean.cos()];
        let coat = [Coat::Green, Coat::Gold][i % 2];
        picture = picture.line(coat, vec![[x - a, y - b], [x + a, y + b]]);
    }
    picture
}

/// A leaping trout.
pub(super) fn trout() -> Picture {
    let body = smooth(
        &[
            [-0.50, -0.02],
            [-0.30, 0.17],
            [0.02, 0.21],
            [0.30, 0.04],
            [0.40, -0.04],
            [0.26, -0.12],
            [0.0, -0.17],
            [-0.32, -0.14],
        ],
        3,
    );
    let tail = vec![[0.34, -0.03], [0.58, 0.18], [0.50, -0.05], [0.56, -0.28]];
    let fin = vec![[-0.10, 0.19], [0.06, 0.36], [0.16, 0.14]];
    Picture::default()
        .fill(Coat::Cherry, tail.clone())
        .fill(Coat::Cherry, fin.clone())
        .fill(Coat::Mint, body.clone())
        .fill(Coat::Cream, circle([-0.33, 0.045], 0.04, 8))
        .line(Coat::Green, closed(&body))
        .line(Coat::Pink, closed(&tail))
        .line(Coat::Pink, fin)
        .line(Coat::Gold, closed(&circle([-0.33, 0.045], 0.035, 6)))
        .line(
            Coat::Gold,
            flowing(&[[-0.19, 0.12], [-0.15, 0.0], [-0.20, -0.10]], 2),
        )
}

/// A spanner crossed with a screwdriver.
pub(super) fn spanner() -> Picture {
    let jaw = vec![
        [-0.07, -0.40],
        [-0.07, 0.16],
        [-0.17, 0.25],
        [-0.17, 0.42],
        [-0.075, 0.49],
        [-0.075, 0.31],
        [0.075, 0.31],
        [0.075, 0.49],
        [0.17, 0.42],
        [0.17, 0.25],
        [0.07, 0.16],
        [0.07, -0.40],
        [0.0, -0.47],
    ];
    let lean = |path: &[P], turn: f32| -> Vec<P> {
        let (s, c) = turn.sin_cos();
        path.iter()
            .map(|[x, y]| [x * c - y * s, x * s + y * c])
            .collect()
    };
    let shaft = [[-0.03, 0.46], [0.03, 0.46], [0.03, -0.05], [-0.03, -0.05]];
    let grip = [
        [-0.075, -0.05],
        [0.075, -0.05],
        [0.075, -0.42],
        [-0.075, -0.42],
    ];
    let [jaw, shaft, grip] = [lean(&jaw, 0.62), lean(&shaft, -0.62), lean(&grip, -0.62)];
    Picture::default()
        .fill(Coat::Steel, shaft.clone())
        .fill(Coat::Cherry, grip.clone())
        .fill(Coat::Cream, jaw.clone())
        .line(Coat::Green, closed(&jaw))
        .line(Coat::Pink, closed(&grip))
}

/// How a swimmer holds herself: where her hips are, and which way her back,
/// her legs and her arms run, in turns of the clock's hand from upright.
struct Pose {
    hips: P,
    back: f32,
    legs: f32,
    arms: f32,
}

/// The diving girl in her swimsuit and cap, in the three poses of her dive:
/// up on her toes, out over the water, and straight in. The frame is one
/// unit wide and one and a half high.
pub(super) fn diver(pose: usize) -> Picture {
    const POSES: [Pose; 3] = [
        Pose {
            hips: [-0.36, 0.30],
            back: 0.03,
            legs: 3.15,
            arms: 0.10,
        },
        Pose {
            hips: [0.02, 0.42],
            back: 1.75,
            legs: 4.05,
            arms: 1.95,
        },
        Pose {
            hips: [0.30, -0.18],
            back: 3.02,
            legs: 6.10,
            arms: 3.05,
        },
    ];
    let Pose {
        hips,
        back,
        legs,
        arms,
    } = &POSES[pose];
    let along = |from: P, turn: f32, far: f32, side: f32| {
        let (s, c) = turn.sin_cos();
        [from[0] + far * s + side * c, from[1] + far * c - side * s]
    };
    let on = |far: f32, side: f32| along(*hips, *back, far, side);
    let suit = vec![
        on(0.265, -0.060),
        on(0.215, 0.0),
        on(0.265, 0.060),
        on(0.13, 0.042),
        on(0.0, 0.075),
        along(*hips, *legs, 0.055, 0.0),
        on(0.0, -0.075),
        on(0.13, -0.042),
    ];
    let hands = along(on(0.27, 0.0), *arms, 0.30, 0.0);
    let toes = along(*hips, *legs, 0.47, 0.0);
    let head = on(0.375, 0.0);
    let cap: Vec<P> = (0..6)
        .map(|i| {
            let turn = back + 1.75 * (i as f32 / 5.0 * 2.0 - 1.0);
            along(head, turn, 0.066, 0.0)
        })
        .collect();
    let mut girl = Picture::default()
        .line(Coat::Pink, closed(&suit))
        .line(Coat::Gold, closed(&circle(head, 0.050, 8)))
        .line(Coat::Green, cap)
        .line(Coat::Gold, vec![on(0.265, -0.075), hands, on(0.265, 0.075)])
        .line(
            Coat::Gold,
            vec![on(-0.03, -0.080), along(toes, *legs, -0.03, -0.018), toes],
        )
        .line(
            Coat::Gold,
            vec![on(-0.03, 0.080), along(toes, *legs, -0.03, 0.018)],
        );
    if pose == 2 {
        // The splash where she goes in.
        for (out, up) in [(0.14, 0.12), (0.26, 0.07)] {
            for s in [-1.0, 1.0] {
                let from = [0.33 + s * out * 0.45, -0.68];
                let tip = [0.33 + s * out, -0.68 + up];
                girl = girl.line(Coat::Green, vec![from, tip]);
            }
        }
    }
    girl
}

/// A dial's hand from `at`, `long`, its turn the clock's.
pub(super) fn hand(pen: &mut Pen, coat: Coat, [x, y]: P, turn: f32, long: f32) {
    let (s, c) = turn.sin_cos();
    pen.rod(
        coat,
        [x, y, 0.014],
        [x + long * s, y + long * c, 0.014],
        0.008,
        0.5,
    );
}

/// The turn that lays a board flat as a roof: its face looks down, its y runs
/// to the front and rises by `tilt`, its x to the viewer's right.
pub(super) fn laid(tilt: f32) -> Fp4 {
    quat_mul(quat_x(tilt - FRAC_PI_2), front())
}

/// A roof cut like a sign: `plan` seen by one who looks up at it from the
/// road, y toward the front, risen by `tilt`, `at` its face's origin. Its
/// coats are the soffit's, the top's and the edge's; `core` is how wide and
/// how long the solid slab inside it is.
pub(super) fn wing(
    plan: &[P],
    deep: f32,
    coats: [Coat; 3],
    at: [f32; 3],
    tilt: f32,
    core: P,
) -> Vec<Generator> {
    let mut pen = Pen::new();
    board(&mut pen, plan, deep, coats);
    let turn = laid(tilt);
    let inside = turned(turn, [0.0, 0.0, -deep / 2.0]);
    let slab = slab([core[0], core[1], deep - 0.03], plus(at, inside), coats[1]);
    vec![firm(tipped(slab, turn)), pen.part(at, turn)]
}
