//! How the painted town is built (#972): its columns, what they carry, and
//! the tiled roof over it.
//!
//! **The order** is an [`Order`]: a swelling fluted shaft on a turned base,
//! under an Ionic head whose scrolls are painted blue and gold, or a
//! Corinthian one of three rows of leaves. On it lies an [`Entablature`]: a
//! cream beam in two steps, a painted frieze, a row of dentils and a
//! cornice. Over that a [`Gable`]: low, tiled, its field painted, a row of
//! leaf-shaped tiles along its eaves and gilded palmettes on its corners.
//!
//! Every part is authored where it stands and is drawn but not solid until
//! [`firm`] makes it so.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    cuboid_tapered_xz, cut_round, drum, firm, id_quat, limb, nest, plus, prim, quat_mul, quat_x,
    quat_y, quat_z, slab, thrown, turned, worn,
};
use crate::pds::Generator;
use crate::pds::generator::UvMapping;

use super::coats::Coat;
use super::relief::{Band, Relief, cover_tiles};
use crate::catalogue::items::util::bind_walls;

// ---------------------------------------------------------------------------
// Columns
// ---------------------------------------------------------------------------

/// A column's head.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Head {
    /// A plain cushion under a slab, a red ring round its neck.
    Doric,
    /// Two pairs of scrolls, seen from the front and the back.
    Ionic,
    /// A bell of leaves.
    Corinthian,
}

/// A column: how thick it is at its foot and how high it stands, its base
/// and head included.
#[derive(Clone, Copy)]
pub(super) struct Order {
    pub radius: f32,
    pub height: f32,
    pub head: Head,
    /// The lower third stuccoed red, as in the houses of the rich.
    pub dressed: bool,
}

/// A shaft's outline from its foot at y = 0: it swells as it rises, and is
/// at its top this share of its foot.
const NARROWS: f32 = 0.84;

fn swelling(t: f32) -> f32 {
    // Straight for a third, then in by a curve.
    let up = ((t - 0.30) / 0.70).max(0.0);
    1.0 - (1.0 - NARROWS) * up.powf(1.6)
}

/// A shaft from the share `from` of its height to the share `to`, in a coat
/// made for its mean radius.
fn shaft(
    radius: f32,
    height: f32,
    [from, to]: [f32; 2],
    foot: [f32; 3],
    coat: impl Fn(f32) -> Coat,
) -> Generator {
    const RINGS: usize = 4;
    const SIDES: u32 = 24;
    let outline: Vec<(f32, f32)> = (0..=RINGS)
        .map(|i| {
            let t = from + (to - from) * i as f32 / RINGS as f32;
            // On the wire's grid, or the seam of its flutes would open.
            let r = (radius * swelling(t) * 1e4).round() / 1e4;
            (r, (t - from) * height)
        })
        .collect();
    // The mean radius as the mesher takes it: over the wall's corners and
    // both caps', whose middles lie on the axis.
    let ring = (SIDES + 1) as f32;
    let wall: f32 = outline.iter().map(|(r, _)| r * ring).sum();
    let caps = (outline[0].0 + outline[RINGS].0) * ring;
    let mean = (wall + caps) / (ring * (RINGS + 3) as f32 + 2.0);
    let mut part = cut_round(&outline, SIDES, foot, coat(mean));
    if let Some(common) = part.kind.common_mut() {
        common.uv_mapping = Some(UvMapping::Cylindrical);
    }
    firm(part)
}

impl Order {
    fn base_height(&self) -> f32 {
        if self.head == Head::Doric {
            0.0
        } else {
            self.radius * 0.95
        }
    }

    fn head_height(&self) -> f32 {
        self.radius
            * match self.head {
                Head::Doric => 0.95,
                Head::Ionic => 1.10,
                Head::Corinthian => 2.35,
            }
    }

    /// The plinth and the turned base at the origin.
    fn base(&self) -> Relief {
        let r = self.radius;
        Relief::new(r)
            .bar(Coat::Cream, [0.0, 0.14, 0.0], [2.80, 0.30, 2.80], 0.0)
            .tube(
                Coat::Cream,
                [0.0, 0.27, 0.0],
                [0.0, 0.52, 0.0],
                [1.36, 1.34],
            )
            .tube(Coat::Blue, [0.0, 0.50, 0.0], [0.0, 0.68, 0.0], [1.12, 1.08])
            .tube(Coat::Gold, [0.0, 0.66, 0.0], [0.0, 0.74, 0.0], [1.20, 1.20])
            .tube(
                Coat::Cream,
                [0.0, 0.72, 0.0],
                [0.0, 0.96, 0.0],
                [1.20, 1.10],
            )
    }

    /// The head, its foot at the origin.
    fn head(&self) -> Relief {
        let r = self.radius;
        let ring = |relief: Relief, coat, y: f32, high: f32, wide: f32| {
            relief.tube(coat, [0.0, y, 0.0], [0.0, y + high, 0.0], [wide, wide])
        };
        match self.head {
            Head::Doric => {
                let relief = ring(Relief::new(r), Coat::Red, 0.0, 0.12, 0.90);
                ring(relief, Coat::Blue, 0.10, 0.10, 0.96)
                    .tube(
                        Coat::Cream,
                        [0.0, 0.18, 0.0],
                        [0.0, 0.58, 0.0],
                        [0.90, 1.30],
                    )
                    .bar(Coat::Cream, [0.0, 0.76, 0.0], [2.70, 0.38, 2.70], 0.0)
            }
            Head::Ionic => {
                let mut relief = ring(Relief::new(r), Coat::Red, -0.02, 0.16, 0.90);
                relief = ring(relief, Coat::Gold, 0.12, 0.12, 0.96);
                relief = relief
                    .bar(Coat::Cream, [0.0, 0.66, 0.0], [2.30, 0.46, 1.84], 0.0)
                    .bar(Coat::Blue, [0.0, 0.62, 0.0], [1.60, 0.20, 1.98], 0.0)
                    .bar(Coat::Cream, [0.0, 0.99, 0.0], [2.66, 0.24, 2.30], 0.0);
                for e in [-1.0, 1.0] {
                    let x = e * 1.16;
                    let scroll = |relief: Relief, coat, wide: f32, deep: f32| {
                        relief.tube(coat, [x, 0.42, -deep], [x, 0.42, deep], [wide, wide])
                    };
                    relief = scroll(relief, Coat::Cream, 0.60, 0.96);
                    relief = scroll(relief, Coat::Blue, 0.44, 1.02);
                    relief = scroll(relief, Coat::Cream, 0.32, 1.07);
                    relief = scroll(relief, Coat::Gold, 0.17, 1.13);
                }
                relief
            }
            Head::Corinthian => {
                let mut relief = ring(Relief::new(r), Coat::Red, -0.02, 0.14, 0.92);
                relief = relief.tube(Coat::Blue, [0.0, 0.10, 0.0], [0.0, 2.05, 0.0], [0.82, 1.14]);
                for (leaves, foot, long, wide, lean, off, coat) in [
                    (8, 0.10, 0.98, 0.36, 0.34, 0.0, Coat::Gold),
                    (8, 0.55, 1.20, 0.34, 0.40, 0.5, Coat::Cream),
                ] {
                    for i in 0..leaves {
                        let turn = TAU * (i as f32 + off) / leaves as f32;
                        let (sin, cos) = turn.sin_cos();
                        let out = 0.98 + 0.14 * off;
                        let mid = foot + long / 2.0;
                        relief = relief.leaf(
                            coat,
                            [out * sin, mid, -out * cos],
                            [wide, 0.05, long / 2.0],
                            quat_mul(quat_y(-turn), quat_x(-lean)),
                        );
                    }
                }
                for i in 0..4 {
                    let turn = TAU * (i as f32 + 0.5) / 4.0;
                    let (sin, cos) = turn.sin_cos();
                    let across = [cos * 0.13, 0.0, sin * 0.13];
                    let at = [1.42 * sin, 1.80, -1.42 * cos];
                    relief = relief.tube(
                        Coat::Gold,
                        [0, 1, 2].map(|k| at[k] - across[k]),
                        plus(at, across),
                        [0.27, 0.27],
                    );
                }
                relief
                    .bar(Coat::Cream, [0.0, 2.19, 0.0], [2.70, 0.32, 2.70], 0.0)
                    .oval(Coat::Red, [0.0, 2.10, 0.0], [0.22, 0.24], 2.86, 0.0)
            }
        }
    }

    /// Columns on the floor `y` at each of `spots` (X and Z), their heads'
    /// scrolls to the front and back once turned by `turn`.
    pub fn stand(&self, y: f32, spots: &[[f32; 2]], turn: f32) -> Vec<Generator> {
        let at =
            |up: f32| -> Vec<[f32; 3]> { spots.iter().map(|[x, z]| [*x, y + up, *z]).collect() };
        let head = self.height - self.head_height();
        let mut parts = vec![self.head().each(&at(head), quat_y(turn))];
        if self.base_height() > 0.0 {
            parts.push(self.base().each(&at(0.0), quat_y(turn)));
        }
        let foot = self.base_height() - 0.01;
        let long = head - foot + 0.02;
        for spot in at(foot) {
            if self.dressed {
                // The lower third is all but straight.
                parts.push(firm(drum(
                    self.radius,
                    long * 0.36 + 0.02,
                    24,
                    plus(spot, [0.0, long * 0.18 + 0.01, 0.0]),
                    Coat::Red,
                )));
                let up = plus(spot, [0.0, long * 0.36, 0.0]);
                parts.push(shaft(self.radius, long, [0.36, 1.0], up, Coat::Fluted));
            } else {
                parts.push(shaft(self.radius, long, [0.0, 1.0], spot, Coat::Fluted));
            }
        }
        if self.dressed {
            let r = self.radius;
            parts.push(
                Relief::new(r)
                    .tube(
                        Coat::Gold,
                        [0.0, -0.06, 0.0],
                        [0.0, 0.10, 0.0],
                        [1.05, 1.05],
                    )
                    .each(&at(foot + long * 0.36), id_quat()),
            );
        }
        parts
    }
}

/// A broken shaft: what is left of a column of `radius` and full `height`
/// when it is `left` metres high, in weathered stone.
pub(super) fn stump(radius: f32, height: f32, left: f32, foot: [f32; 3]) -> Generator {
    shaft(radius, height, [0.0, left / height], foot, Coat::OldFluted)
}

// ---------------------------------------------------------------------------
// What the columns carry
// ---------------------------------------------------------------------------

/// The beam, frieze and cornice over a row of columns or a wall: a box of
/// `plan` (X and Z, the beam's own), its foot `at`, `height` in all.
#[derive(Clone, Copy)]
pub(super) struct Entablature {
    pub plan: [f32; 2],
    pub at: [f32; 3],
    pub height: f32,
    pub frieze: Band,
    /// How far its cornice stands out.
    pub reach: f32,
}

impl Entablature {
    pub fn top(&self) -> f32 {
        self.at[1] + self.height
    }

    /// The width and depth of the cornice.
    pub fn cornice(&self) -> [f32; 2] {
        self.plan.map(|side| side + 2.0 * self.reach)
    }

    pub fn build(&self) -> Vec<Generator> {
        let [w, d] = self.plan;
        let h = self.height;
        let tier = |from: f32, to: f32, out: f32, coat: Coat| {
            slab(
                [w + 2.0 * out, (to - from) * h, d + 2.0 * out],
                plus(self.at, [0.0, (from + to) / 2.0 * h, 0.0]),
                coat,
            )
        };
        let mut parts = vec![
            firm(tier(0.0, 0.18, 0.0, Coat::Marble)),
            firm(tier(0.17, 0.345, 0.025, Coat::Marble)),
            tier(0.33, 0.38, 0.06, Coat::Red),
            firm(tier(0.37, 0.80, -0.04, Coat::Marble)),
            firm(worn(
                [w + 2.0 * self.reach, 0.20 * h, d + 2.0 * self.reach],
                0.03 * h,
                plus(self.at, [0.0, 0.90 * h, 0.0]),
                Coat::Marble,
            )),
        ];
        let deep = 0.09;
        let band = [0.33 * h, deep];
        let over = |up: f32| plus(self.at, [0.0, up * h, 0.0]);
        parts.push(
            self.frieze
                .round_box([w - 0.03, d - 0.03], band, 0.0, over(0.545)),
        );
        parts.push(Band::Dentils(Coat::Cream).round_box(
            [w, d],
            [0.10 * h, self.reach * 0.62],
            self.reach * 0.30,
            over(0.755),
        ));
        parts
    }
}

/// A gilded palmette: seven leaves in a fan over two scrolls, on a cream
/// foot. It stands 1 m high at a scale of 1.
pub(super) fn palmette(scale: f32) -> Relief {
    let mut fan = Relief::new(scale);
    for i in 0..7 {
        let lean = (i as f32 - 3.0) * 0.40;
        let long = 0.36 - 0.035 * (i as f32 - 3.0).abs();
        let (sin, cos) = lean.sin_cos();
        let out = 0.14 + long;
        let coat = [Coat::Gold, Coat::Red][i % 2];
        // None as thick as the next, for they lie over each other.
        let thick = 0.10 + 0.012 * i as f32;
        fan = fan.oval(
            coat,
            [out * sin, 0.26 + out * cos, 0.0],
            [0.085, long],
            thick,
            lean,
        );
    }
    for e in [-1.0, 1.0] {
        fan = fan
            .oval(Coat::Cream, [e * 0.20, 0.17, 0.0], [0.17, 0.17], 0.16, 0.0)
            .oval(Coat::Gold, [e * 0.20, 0.17, 0.0], [0.08, 0.08], 0.20, 0.0);
    }
    fan.oval(Coat::Blue, [0.0, 0.32, 0.0], [0.11, 0.13], 0.18, 0.0)
        .bar(Coat::Cream, [0.0, 0.03, 0.0], [0.62, 0.12, 0.24], 0.0)
}

/// A low tiled gable. Its ridge runs along Z, and its painted field faces
/// the front and the back, until it is turned by `turn`.
#[derive(Clone, Copy)]
pub(super) struct Gable {
    /// Its width over the eaves, its rise, and its length along the ridge.
    pub size: [f32; 3],
    /// The middle of its foot.
    pub at: [f32; 3],
    pub turn: f32,
    /// What its field is painted.
    pub field: Coat,
    /// Courses of cover tiles from eave to ridge.
    pub courses: usize,
    /// The palmettes on its corners and peaks; none at 0.
    pub crown: f32,
}

impl Gable {
    /// The roof as one part, so that in a town at war it falls as one.
    pub fn build(&self) -> Vec<Generator> {
        vec![roof(self.parts())]
    }

    /// Its parts one by one, the roll on its ridge first.
    pub fn parts(&self) -> Vec<Generator> {
        let [w, rise, long] = self.size;
        let turn = quat_y(self.turn);
        let on = |local: [f32; 3]| plus(self.at, turned(turn, local));
        let slope = rise.atan2(w / 2.0);
        let run = (w / 2.0).hypot(rise);
        // The rake's depth down from its face, and how far the field lies
        // back behind it.
        let rake = (0.07 * w).clamp(0.10, 0.30);
        let back = 0.22_f32.min(long * 0.1);
        let mut parts = vec![firm(prim(
            cuboid_tapered_xz(
                [w - 0.10, rise, long - 2.0 * back],
                [0.99, 0.0],
                self.field.into(),
            ),
            on([0.0, rise / 2.0, 0.0]),
            turn,
        ))];
        for e in [-1.0, 1.0] {
            // The slope: a slab of tiles, cream at the rake's edges.
            let lean = quat_mul(turn, quat_z(-e * slope));
            let deck = |down: f32, thick: f32, [over, wide]: [f32; 2], coat: Coat| {
                let mid = [
                    e * (w / 4.0 - (down + thick / 2.0) * slope.sin()),
                    rise / 2.0 - (down + thick / 2.0) * slope.cos() + rake * 0.55,
                    0.0,
                ];
                prim(
                    crate::catalogue::items::util::cuboid_tapered(
                        [run + over, thick, wide + 0.006 * e],
                        0.0,
                        coat.into(),
                    ),
                    on(mid),
                    lean,
                )
            };
            parts.push(firm(deck(
                0.0,
                rake * 0.45,
                [0.06, long + 0.10],
                Coat::Tiles,
            )));
            parts.push(deck(rake * 0.40, rake * 0.60, [0.02, long], Coat::Cream));
            parts.push(deck(
                rake * 0.95,
                rake * 0.22,
                [-0.03, long - 0.10],
                Coat::Blue,
            ));
            // The covers climb from the eave: the slope's own front is
            // turned to the eave's side.
            let eave = [e * (w / 2.0 + 0.01), rake * 0.55 - 0.01, 0.0];
            let side = quat_mul(turn, quat_mul(quat_y(-e * FRAC_PI_2), quat_x(-slope)));
            let pitch = 0.42;
            parts.push(cover_tiles(
                [long - 0.04, 0.065, run - 0.02],
                pitch,
                self.courses,
                on(eave),
                side,
            ));
            parts.push(Band::Antefixes.run(
                [long - 0.06, 0.30, 0.08],
                on([e * (w / 2.0 + 0.02), rake * 0.55 + 0.10, 0.0]),
                quat_mul(turn, quat_y(-e * FRAC_PI_2)),
            ));
        }
        let ridge = rise + rake * 0.62;
        let roll = [-1.0, 1.0].map(|e| {
            let [x, y, z] = on([0.0, ridge, e * (long / 2.0 + 0.04)]);
            [x, y, z, 0.12]
        });
        parts.insert(0, limb(&roll, [10, 2], Coat::Tile));
        if self.crown > 0.0 {
            let z = long / 2.0 - 0.10;
            let foot = rake * 0.4;
            let peak = palmette(self.crown * 1.35);
            // Its foot a hand over the roll.
            let over = ridge + 0.135 - 0.09 * self.crown * 1.35;
            let corner = palmette(self.crown);
            for e in [-1.0, 1.0] {
                parts.push(peak.at(on([0.0, over, e * z]), turn));
            }
            let mut spots = Vec::new();
            for e in [-1.0, 1.0] {
                for side in [-1.0, 1.0] {
                    spots.push(on([side * (w / 2.0 - 0.12), foot, e * z]));
                }
            }
            parts.push(corner.each(&spots, turn));
        }
        parts
    }
}

/// One part of the `parts` of one gable or of several that meet.
pub(super) fn roof(mut parts: Vec<Generator>) -> Generator {
    let roll = parts.remove(0);
    nest(roll, bind_walls(parts))
}

/// `n` broad steps round a platform: the lowest is `plan` over its edges,
/// each `rise` high and `tread` further in. The first part is the lowest.
pub(super) fn steps(
    plan: [f32; 2],
    at: [f32; 3],
    n: usize,
    [rise, tread]: [f32; 2],
    coat: Coat,
) -> Vec<Generator> {
    (0..n)
        .map(|i| {
            let i = i as f32;
            let [w, d] = plan.map(|side| side - 2.0 * tread * i);
            // Each is sunk into the one below it.
            let sink = if i > 0.0 { 0.10 } else { 0.0 };
            firm(worn(
                [w, rise + sink, d],
                0.025,
                plus(at, [0.0, rise * (i + 0.5) - sink / 2.0, 0.0]),
                coat,
            ))
        })
        .collect()
}

/// An arch over an opening: a ring of voussoirs, cream and `other` by turns,
/// `inner` its radius, `[thick, deep]` a stone's, sprung from `at`.
pub(super) fn arch(
    inner: f32,
    [thick, deep]: [f32; 2],
    stones: usize,
    other: Coat,
    at: [f32; 3],
    turn: f32,
) -> Generator {
    let mid = inner + thick / 2.0;
    // Wide enough to close the ring at its outer edge.
    let wide = PI * (inner + thick) / stones as f32;
    let mut ring = Relief::new(1.0);
    for i in 0..stones {
        let lean = PI * ((i as f32 + 0.5) / stones as f32 - 0.5);
        let (sin, cos) = lean.sin_cos();
        let key = i == stones / 2;
        let odd = i % 2 == 1;
        let (tall, out) = match (key, odd) {
            (true, _) => (thick * 1.25, 0.05),
            (_, true) => (thick, 0.015),
            _ => (thick * 0.97, 0.0),
        };
        ring = ring.bar(
            if odd && !key { other } else { Coat::Cream },
            [mid * sin, mid * cos, 0.0],
            [wide * 1.01, tall, deep + 2.0 * out],
            lean,
        );
    }
    ring.at(at, quat_y(turn))
}

/// Something turned that the whole kit pours its water, oil and wine into.
pub(super) fn bowl(radius: f32, foot: [f32; 3], coat: Coat) -> Generator {
    let outline = [
        (0.0, 0.0),
        (0.46, 0.0),
        (0.50, 0.08),
        (0.24, 0.20),
        (0.26, 0.34),
        (0.74, 0.62),
        (1.0, 0.92),
        (1.04, 1.0),
        (0.92, 0.98),
        (0.60, 0.72),
        (0.0, 0.60),
    ]
    .map(|(r, y)| (r * radius, y * radius));
    thrown(&outline, 24, foot, coat)
}
