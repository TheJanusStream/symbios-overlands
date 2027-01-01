//! What the flowers look like (#2163): nine kinds of plants, each modelled
//! here of four-cornered pieces, and the ladybird that now and then sits on
//! one of them.
//!
//! A plant is a stalk, its leaves and its head. Its corners are given to the
//! vertex shader (`assets/shaders/flower.wesl`) as numbers in a uniform
//! block, not in a mesh, because which kind stands where is decided there:
//! every mesh of plants serves every kind ([`super`]). So each kind has the
//! same number of corners, [`CORNERS`], and one that needs fewer draws the
//! rest as nothing.
//!
//! **A corner lies off the stalk**: `up` says how far up the stalk its place
//! is (0 the ground, 1 the top), which the shader bends and sways, and its
//! three coordinates how far from there, in metres, `y` along the stalk. A
//! head is all at `up` 1, a leaf near the ground.
//!
//! **Three details in one list.** Further off a plant is drawn with the first
//! [`Detail::pieces`] of its pieces only. A piece that is drawn further off
//! says what shape it has there ([`Piece::middle`], [`Piece::far`]) - a petal
//! as wide as the two it stands for - and one that is not shrinks to a point.
//! The shader moves the corners from one shape to the next on the way to where
//! the pieces are left out, so leaving them out changes nothing drawn.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

/// Pieces a plant has close by, further off and far off, and the guest's.
const NEAR_PIECES: usize = 44;
const MIDDLE_PIECES: usize = 14;
const FAR_PIECES: usize = 8;
const GUEST_PIECES: usize = 14;
/// Corners a kind has in the shader's block (`flower.wesl`'s `CORNERS`).
pub const CORNERS: usize = 4 * NEAR_PIECES;
/// Corners the guest has, after the kinds'.
pub const GUEST_CORNERS: usize = 4 * GUEST_PIECES;
/// How far (m) a corner can lie from the stalk, along each axis: the range a
/// coordinate's ten bits are spread over, so its steps are 0.6 mm.
pub const REACH: f32 = 0.32;
/// How much smaller than it is modelled the guest is drawn, so that its
/// coordinates do not come out in steps one could see.
pub const GUEST_SCALE: f32 = 0.14;

/// How finely a plant is drawn, by how far its tile is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Detail {
    Near,
    Middle,
    Far,
}

impl Detail {
    pub const ALL: [Self; 3] = [Self::Near, Self::Middle, Self::Far];

    /// How many of its kind's pieces a plant draws.
    pub fn pieces(self) -> usize {
        match self {
            Self::Near => NEAR_PIECES,
            Self::Middle => MIDDLE_PIECES,
            Self::Far => FAR_PIECES,
        }
    }
}

/// What a piece is part of, which decides its colour. The shader reads the
/// number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Part {
    /// A stalk: a ribbon the shader turns to the eye and widens, its `tone`
    /// saying which edge.
    Stem = 0,
    Leaf = 1,
    /// `tone` runs from the throat's colour (0) over the petal's own (0.5) to
    /// a paler rim (1).
    Petal = 2,
    Eye = 3,
    Guest = 4,
}

/// A kind of flower.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A ring of petals round a domed eye.
    Daisy,
    /// Four broad petals in a bowl.
    Poppy,
    /// A ragged ring of forked florets, a darker tuft in it.
    Cornflower,
    /// Bells hanging from an arched stalk.
    Bellflower,
    /// A lupine's spike of blossoms.
    Spire,
    /// Cow parsley: a flat plate of small heads on rays.
    Umbel,
    /// A clover's or an onion's ball of florets.
    Ball,
    /// A closed cup between two broad leaves.
    Tulip,
    /// Three small bowls on a branching stalk, low in the grass.
    Buttercup,
}

/// How a kind stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stature {
    /// How tall it stands (m), before its own variation: this share of the
    /// world's grass height, and at least the second. A flower is as tall as
    /// what it has to look over.
    pub over: f32,
    pub least: f32,
    /// How far the stalk arches over, as a share of its height.
    pub arch: f32,
    /// How far what it carries turns with the stalk: 0 hangs plumb.
    pub follow: f32,
    /// How far its head is tipped to one side (radians).
    pub tilt: f32,
    /// How far its head shuts, 0 to 1.
    pub shuts: f32,
    /// Where a guest may sit: how far from the head's middle, and how far
    /// over it (m).
    pub perch: Option<(f32, f32)>,
}

impl Kind {
    pub const ALL: [Self; 9] = [
        Self::Daisy,
        Self::Poppy,
        Self::Cornflower,
        Self::Bellflower,
        Self::Spire,
        Self::Umbel,
        Self::Ball,
        Self::Tulip,
        Self::Buttercup,
    ];

    pub fn stature(self) -> Stature {
        let plain = Stature {
            over: 1.1,
            least: 0.24,
            arch: 0.05,
            follow: 0.8,
            tilt: 0.3,
            shuts: 0.0,
            perch: None,
        };
        match self {
            Self::Daisy => Stature {
                tilt: 0.42,
                shuts: 0.9,
                perch: Some((0.045, 0.011)),
                ..plain
            },
            Self::Poppy => Stature {
                over: 1.22,
                least: 0.28,
                arch: 0.14,
                tilt: 0.34,
                shuts: 0.75,
                perch: Some((0.050, 0.026)),
                ..plain
            },
            Self::Cornflower => Stature {
                over: 1.2,
                least: 0.27,
                arch: 0.1,
                tilt: 0.36,
                shuts: 0.5,
                ..plain
            },
            Self::Bellflower => Stature {
                over: 1.34,
                least: 0.34,
                arch: 0.42,
                follow: 0.25,
                tilt: 0.0,
                ..plain
            },
            Self::Spire => Stature {
                over: 1.5,
                least: 0.42,
                arch: 0.03,
                follow: 1.0,
                tilt: 0.0,
                ..plain
            },
            Self::Umbel => Stature {
                over: 1.5,
                least: 0.4,
                tilt: 0.12,
                perch: Some((0.008, 0.023)),
                ..plain
            },
            Self::Ball => Stature {
                over: 1.12,
                least: 0.24,
                tilt: 0.12,
                perch: Some((0.008, 0.063)),
                ..plain
            },
            Self::Tulip => Stature {
                over: 1.05,
                least: 0.26,
                arch: 0.03,
                tilt: 0.08,
                shuts: 0.0,
                ..plain
            },
            Self::Buttercup => Stature {
                over: 1.0,
                least: 0.2,
                tilt: 0.16,
                shuts: 0.6,
                perch: Some((0.014, 0.008)),
                ..plain
            },
        }
    }

    /// Its throat's and its eye's colours, linear RGB, under petals coloured
    /// `petal`.
    pub fn colours(self, petal: [f32; 3]) -> ([f32; 3], [f32; 3]) {
        let of = |share: f32| petal.map(|c| c * share);
        let golden = petal[0] > 0.5 && petal[2] < 0.35 * petal[0];
        // A yellow daisy has a brown eye, every other a yellow one.
        let yolk = if golden {
            [0.10, 0.035, 0.012]
        } else {
            [0.86, 0.50, 0.02]
        };
        match self {
            Self::Daisy => (of(0.72), yolk),
            Self::Poppy => ([0.025, 0.008, 0.02], [0.20, 0.25, 0.09]),
            Self::Cornflower => (of(0.55), of(0.38)),
            Self::Bellflower => (of(0.62), of(1.0)),
            Self::Spire => (of(0.62), of(1.2)),
            Self::Umbel => (
                [petal[0] * 0.5, petal[1] * 0.62, petal[2] * 0.4],
                [0.35, 0.45, 0.16],
            ),
            Self::Ball => (of(0.62), of(0.8)),
            Self::Tulip => (
                [petal[0] * 0.7 + 0.12, petal[1] * 0.7 + 0.13, petal[2] * 0.5],
                [0.05, 0.03, 0.02],
            ),
            Self::Buttercup => (of(0.7), [0.62, 0.52, 0.05]),
        }
    }

    /// Its corners, as the shader unpacks them.
    pub fn corners(self) -> Vec<UVec4> {
        pack(self.pieces(), NEAR_PIECES)
    }

    /// The farthest a corner of it lies off its stalk (m), at any detail.
    pub fn widest(self) -> f32 {
        self.pieces()
            .iter()
            .flat_map(|piece| [Some(piece.near), piece.middle, piece.far])
            .flatten()
            .flatten()
            .map(Vec3::length)
            .fold(0.0, f32::max)
    }

    /// Its pieces, those drawn far off first, then those drawn further off.
    fn pieces(self) -> Vec<Piece> {
        let pieces = match self {
            Self::Daisy => daisy(),
            Self::Poppy => poppy(),
            Self::Cornflower => cornflower(),
            Self::Bellflower => bellflower(),
            Self::Spire => spire(),
            Self::Umbel => umbel(),
            Self::Ball => ball(),
            Self::Tulip => tulip(),
            Self::Buttercup => buttercup(),
        };
        in_order(pieces)
    }
}

/// The ladybird's corners, larger than it is drawn ([`GUEST_SCALE`]).
pub fn guest_corners() -> Vec<UVec4> {
    pack(ladybird(), GUEST_PIECES)
}

/// A four-cornered piece of a plant: two triangles with the fold between its
/// first and its third corner.
#[derive(Clone, Debug)]
struct Piece {
    part: Part,
    near: [Vec3; 4],
    /// Its shape where fewer pieces are drawn, if it is one of those.
    middle: Option<[Vec3; 4]>,
    far: Option<[Vec3; 4]>,
    normals: [Vec3; 4],
    tones: [f32; 4],
    /// How far up the stalk each corner belongs.
    ups: [f32; 4],
}

impl Piece {
    fn new(part: Part, near: [Vec3; 4], normals: [Vec3; 4], tones: [f32; 4]) -> Self {
        Self {
            part,
            near,
            middle: None,
            far: None,
            normals,
            tones,
            ups: [1.0; 4],
        }
    }

    fn up(mut self, up: f32) -> Self {
        self.ups = [up; 4];
        self
    }

    fn middle(mut self, at: [Vec3; 4]) -> Self {
        self.middle = Some(at);
        self
    }

    /// Kept as it is further off.
    fn stays(self) -> Self {
        let at = self.near;
        self.middle(at)
    }

    fn far(mut self, at: [Vec3; 4]) -> Self {
        self.far = Some(at);
        self
    }

    /// Kept as it is further off however far.
    fn always(self) -> Self {
        let at = self.near;
        self.middle(at).far(at)
    }
}

/// Pieces sorted by how far off they are drawn, farthest first.
fn in_order(mut pieces: Vec<Piece>) -> Vec<Piece> {
    pieces.sort_by_key(|p| match (&p.middle, &p.far) {
        (_, Some(_)) => 0,
        (Some(_), None) => 1,
        (None, None) => 2,
    });
    pieces
}

/// `pieces` as the shader's block holds them, filled up to `count` with
/// nothing.
fn pack(pieces: Vec<Piece>, count: usize) -> Vec<UVec4> {
    debug_assert!(pieces.len() <= count, "{} pieces", pieces.len());
    let mut words = Vec::with_capacity(4 * count);
    for piece in pieces.iter().take(count) {
        for k in 0..4 {
            let near = piece.near[k];
            // What is left out shrinks to its first corner.
            let middle = piece.middle.map_or(piece.near[0], |at| at[k]);
            let far = piece
                .far
                .map_or(piece.middle.map_or(piece.near[0], |at| at[0]), |at| at[k]);
            let part = piece.part as u32;
            let normal = octahedral(piece.normals[k]);
            words.push(UVec4::new(
                place(near) | (part & 3) << 30,
                place(middle) | (part >> 2) << 30,
                place(far),
                byte(piece.ups[k])
                    | byte(piece.tones[k]) << 8
                    | byte(normal.x * 0.5 + 0.5) << 16
                    | byte(normal.y * 0.5 + 0.5) << 24,
            ));
        }
    }
    words.resize(
        4 * count,
        UVec4::new(place(Vec3::ZERO), place(Vec3::ZERO), place(Vec3::ZERO), 0),
    );
    words
}

fn byte(share: f32) -> u32 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u32
}

/// A place off the stalk in thirty bits, ten a coordinate.
fn place(at: Vec3) -> u32 {
    let step = |v: f32| ((v / REACH).clamp(-1.0, 1.0) * 0.5 + 0.5).mul_add(1023.0, 0.5) as u32;
    step(at.x) | step(at.y) << 10 | step(at.z) << 20
}

/// A unit vector on an octahedron's net, `y` its axis.
fn octahedral(normal: Vec3) -> Vec2 {
    let n = normal.normalize_or(Vec3::Y);
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs());
    if n.y >= 0.0 {
        return Vec2::new(n.x, n.z);
    }
    let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
    Vec2::new((1.0 - n.z.abs()) * sign(n.x), (1.0 - n.x.abs()) * sign(n.z))
}

// --- What the kinds are made of ---------------------------------------------

/// The point `r` from the axis at angle `a` round it, `y` along it.
fn at(r: f32, a: f32, y: f32) -> Vec3 {
    Vec3::new(r * a.cos(), y, r * a.sin())
}

/// A number in `[0, 1)` for `i`: what makes one petal unlike the next.
fn uneven(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.13).fract()
}

/// A stalk through `points`, each with how far up it lies.
fn stem(points: &[(Vec3, f32)]) -> Vec<Piece> {
    points
        .windows(2)
        .map(|w| {
            let ((a, from), (b, to)) = (w[0], w[1]);
            let mut piece =
                Piece::new(Part::Stem, [a, a, b, b], [Vec3::Y; 4], [0.0, 1.0, 1.0, 0.0]);
            piece.ups = [from, from, to, to];
            piece
        })
        .collect()
}

/// A plain stalk from the ground to the head, drawn however far.
fn stalk() -> Vec<Piece> {
    stem(&[(Vec3::ZERO, 0.0), (Vec3::ZERO, 0.55), (Vec3::ZERO, 1.0)])
        .into_iter()
        .map(Piece::always)
        .collect()
}

/// A lance-shaped leaf growing at `up` of the stalk toward angle `a`: `long`
/// metres out, rising `rise`, `wide` across.
fn leaf(up: f32, a: f32, long: f32, rise: f32, wide: f32) -> Piece {
    let across = at(0.5 * wide, a + 0.5 * PI, 0.0);
    let waist = at(0.45 * long, a, 0.72 * rise);
    let fold = Vec3::Y * 0.2 * wide;
    let out = at(1.0, a, 0.0);
    let face = (Vec3::Y * long - out * rise).normalize_or(Vec3::Y);
    let lean = across.normalize_or(Vec3::X) * 0.45;
    Piece::new(
        Part::Leaf,
        [
            at(0.004, a, 0.0),
            waist + across + fold,
            at(long, a, rise),
            waist - across + fold,
        ],
        [face, face - lean, face, face + lean],
        [0.15, 0.6, 0.95, 0.6],
    )
    .up(up)
}

/// An eight-sided plate of radius `r` at height `y` over `middle`, as three
/// pieces.
fn plate(middle: Vec3, r: f32, y: f32) -> [[Vec3; 4]; 3] {
    let rim = |k: usize| middle + at(r, TAU * (k as f32 + 0.5) / 8.0, y);
    [
        [rim(0), rim(1), rim(2), rim(3)],
        [rim(0), rim(3), rim(4), rim(7)],
        [rim(4), rim(5), rim(6), rim(7)],
    ]
}

/// A six-sided plate, as two pieces.
fn hexagon(middle: Vec3, r: f32, y: f32, turn: f32) -> [[Vec3; 4]; 2] {
    let rim = |k: usize| middle + at(r, turn + TAU * k as f32 / 6.0, y);
    [
        [rim(0), rim(1), rim(2), rim(3)],
        [rim(0), rim(3), rim(4), rim(5)],
    ]
}

/// A six-sided dome over `middle`, `r` wide and `high`: six sides and a cap of
/// two, the cap kept further off as wide as the whole.
fn dome(part: Part, middle: Vec3, r: f32, high: f32, tones: (f32, f32)) -> Vec<Piece> {
    let (foot, crown) = (0.15 * high, high);
    let top = 0.58 * r;
    let mut pieces = Vec::new();
    for (near, wide) in
        hexagon(middle, top, crown, 0.0)
            .into_iter()
            .zip(hexagon(middle, r, 0.75 * high, 0.0))
    {
        let normals =
            near.map(|p| (Vec3::Y + (p - middle) * Vec3::new(1.0, 0.0, 1.0) / r * 0.7).normalize());
        pieces.push(Piece::new(part, near, normals, [tones.1; 4]).middle(wide));
    }
    for k in 0..6 {
        let (a, b) = (TAU * k as f32 / 6.0, TAU * (k + 1) as f32 / 6.0);
        let out = |a: f32, up: f32| (at(1.0, a, up)).normalize();
        pieces.push(Piece::new(
            part,
            [
                middle + at(r, a, foot),
                middle + at(top, a, crown),
                middle + at(top, b, crown),
                middle + at(r, b, foot),
            ],
            [out(a, 0.6), out(a, 1.6), out(b, 1.6), out(b, 0.6)],
            [tones.0, tones.1, tones.1, tones.0],
        ));
    }
    pieces
}

/// The normals of a petal whose corners are `corners`, turned up and out to
/// either side of the way `a` it points, by `round`.
fn petal_normals(corners: &[Vec3; 4], a: f32, round: f32) -> [Vec3; 4] {
    let face = (corners[2] - corners[0])
        .cross(corners[1] - corners[3])
        .normalize_or(Vec3::Y);
    let face = if face.y < 0.0 { -face } else { face };
    let across = at(1.0, a + 0.5 * PI, 0.0);
    corners.map(|p| {
        let side = across.dot(p);
        let side = if side.abs() < 1.0e-5 {
            0.0
        } else {
            side.signum()
        };
        (face + across * side * round).normalize()
    })
}

fn daisy() -> Vec<Piece> {
    const PETALS: usize = 14;
    let mut pieces = stalk();
    let discs = plate(Vec3::ZERO, 0.058, 0.007);
    for i in 0..PETALS {
        let a = TAU * i as f32 / PETALS as f32 + 0.05 * (uneven(i) - 0.5);
        let odd = i % 2 == 1;
        let long = 0.061 + 0.007 * uneven(i + 3);
        // Every other petal lies a little lower, so that each has an edge.
        let y = if odd { 0.003 } else { 0.0075 };
        let rung = |r: f32, half: f32, y: f32| {
            let side = at(half, a + 0.5 * PI, 0.0);
            (at(r, a, y) + side, at(r, a, y) - side)
        };
        let (b0, b1) = rung(0.011, 0.0045, 0.004);
        let (m0, m1) = rung(0.040, 0.0118, y + 0.006);
        let (e0, e1) = rung(long, 0.0072, y);
        let shade = if odd { 0.06 } else { 0.0 };
        let inner = [b0, m0, m1, b1];
        let outer = [m0, e0, e1, m1];
        pieces.push(Piece::new(
            Part::Petal,
            inner,
            petal_normals(&inner, a, 0.3),
            [0.2, 0.62 - shade, 0.62 - shade, 0.2],
        ));
        let mut tip = Piece::new(
            Part::Petal,
            outer,
            petal_normals(&outer, a, 0.3),
            [0.62 - shade, 0.8 - shade, 0.8 - shade, 0.62 - shade],
        );
        if !odd {
            // Further off one petal for two.
            let (b0, b1) = rung(0.010, 0.0042, 0.004);
            let (e0, e1) = rung(0.060, 0.0205, 0.006);
            tip = tip.middle([b0, e0, e1, b1]);
            if let Some(disc) = discs.get(i / 2) {
                tip = tip.far(*disc);
            }
        }
        pieces.push(tip);
    }
    let mut eye = dome(Part::Eye, Vec3::ZERO, 0.0185, 0.0165, (0.5, 0.8));
    let square = [0, 1, 2, 3].map(|k| at(0.02, TAU * k as f32 / 4.0, 0.013));
    eye[0].far = Some(square);
    pieces.extend(eye);
    pieces.push(leaf(0.3, 0.6, 0.13, 0.10, 0.03).stays());
    pieces.push(leaf(0.12, 2.9, 0.15, 0.09, 0.036));
    pieces.push(leaf(0.2, 4.7, 0.13, 0.11, 0.03));
    pieces
}

fn poppy() -> Vec<Piece> {
    let mut pieces = stalk();
    // A petal's outline: how far out, how high and how wide (radians either
    // way) it is at each step from its foot.
    let steps = [
        (0.009, 0.000, 0.85),
        (0.038, 0.009, 0.90),
        (0.068, 0.030, 0.90),
        (0.080, 0.058, 0.60),
    ];
    let tones = [0.0, 0.10, 0.62, 0.84];
    for i in 0..4 {
        let inner = i % 2 == 1;
        let a = 0.25 * TAU * i as f32;
        let (wide, lift) = if inner { (0.92, 1.18) } else { (1.0, 0.92) };
        let point = |step: usize, side: f32| {
            let (r, y, half) = steps[step];
            let wave = if step == 3 {
                0.006 * side.abs() - 0.003
            } else {
                0.0
            };
            let r = r * if inner { 0.94 } else { 1.04 };
            at(r, a + side * half * wide, y * lift - wave)
        };
        for k in 0..3 {
            for (s, t) in [(0.0, 1.0), (0.0, -1.0)] {
                let corners = [point(k, s), point(k, t), point(k + 1, t), point(k + 1, s)];
                let normal = |p: Vec3, step: usize| {
                    // Into the bowl, the more the steeper its side.
                    let steep = [0.15, 0.55, 1.1, 1.5][step];
                    (Vec3::Y - Vec3::new(p.x, 0.0, p.z).normalize_or_zero() * steep).normalize()
                };
                let mut piece = Piece::new(
                    Part::Petal,
                    corners,
                    [
                        normal(corners[0], k),
                        normal(corners[1], k),
                        normal(corners[2], k + 1),
                        normal(corners[3], k + 1),
                    ],
                    [
                        tones[k],
                        tones[k],
                        tones[k + 1] - 0.06 * t.abs(),
                        tones[k + 1],
                    ],
                );
                // Further off each petal is two pieces, far off one.
                if t > 0.0 && k == 1 {
                    piece = piece.middle([
                        point(0, -1.0),
                        point(0, 1.0),
                        point(2, 1.0),
                        point(2, -1.0),
                    ]);
                }
                if t > 0.0 && k == 2 {
                    piece = piece
                        .middle([point(2, -1.0), point(2, 1.0), point(3, 1.0), point(3, -1.0)])
                        .far([point(0, -1.0), point(1, 1.2), point(3, 1.3), point(3, -1.3)]);
                }
                pieces.push(piece);
            }
        }
    }
    pieces.extend(
        dome(Part::Eye, Vec3::ZERO, 0.0135, 0.022, (0.35, 1.0))
            .into_iter()
            .enumerate()
            .map(|(k, mut piece)| {
                // One of the cap's two is enough further off.
                if k != 0 {
                    piece.middle = None;
                }
                piece
            }),
    );
    // Feathered leaves, low.
    for (k, a) in [0.4, 1.3, 3.4, 4.3, 5.6].into_iter().enumerate() {
        let up = [0.18, 0.18, 0.1, 0.1, 0.3][k];
        let leaf = leaf(up, a, 0.13, 0.08, 0.026);
        pieces.push(if k == 0 { leaf.stays() } else { leaf });
    }
    // A bud hanging beside it on a stalk of its own.
    let bud = at(0.075, 2.3, -0.03);
    pieces.extend(stem(&[(Vec3::ZERO, 0.5), (bud + Vec3::Y * 0.03, 1.0)]));
    for k in 0..2 {
        let across = at(0.0125, 2.3 + PI * (k as f32 + 0.5), 0.0);
        let out = across.normalize_or(Vec3::X);
        pieces.push(Piece::new(
            Part::Leaf,
            [
                bud + Vec3::Y * 0.032,
                bud + across + at(0.012, 2.3, 0.006),
                bud - Vec3::Y * 0.016,
                bud + across - at(0.012, 2.3, -0.006),
            ],
            [out; 4],
            [0.8, 0.6, 0.35, 0.6],
        ));
    }
    pieces
}

/// A forked floret from `foot` out to two tips, its fold along its middle.
fn floret(a: f32, from: (f32, f32), to: (f32, f32), half: f32, tones: (f32, f32)) -> Piece {
    let notch = (
        from.0 + (to.0 - from.0) * 0.74,
        from.1 + (to.1 - from.1) * 0.74 - 0.003,
    );
    let corners = [
        at(from.0, a, from.1),
        at(to.0, a + half, to.1),
        at(notch.0, a, notch.1),
        at(to.0, a - half, to.1),
    ];
    let normals = petal_normals(
        &[corners[0], corners[1], at(to.0, a, to.1), corners[3]],
        a,
        0.45,
    );
    Piece::new(
        Part::Petal,
        corners,
        normals,
        [tones.0, tones.1, tones.1 - 0.15, tones.1],
    )
}

fn cornflower() -> Vec<Piece> {
    let mut pieces = stalk();
    let discs = plate(Vec3::ZERO, 0.054, 0.016);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.0;
        let long = 0.058 + 0.010 * uneven(i);
        let high = 0.016 + 0.010 * uneven(i + 5);
        let mut piece = floret(a, (0.006, 0.0), (long, high), 0.235, (0.15, 0.82));
        if i % 2 == 0 {
            piece = piece.middle([
                at(0.005, a, 0.0),
                at(0.060, a + 0.40, 0.019),
                at(0.048, a, 0.014),
                at(0.060, a - 0.40, 0.019),
            ]);
            if let Some(disc) = discs.get(i / 4).filter(|_| i % 4 == 0) {
                piece = piece.far(*disc);
            }
        }
        pieces.push(piece);
    }
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.0;
        let high = 0.030 + 0.006 * uneven(i);
        pieces.push(floret(a, (0.004, 0.002), (0.034, high), 0.30, (0.05, 0.62)));
    }
    // The dark tuft in the middle.
    let crown = hexagon(Vec3::ZERO, 0.019, 0.026, 0.3);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0 + 0.3;
        let mut piece = floret(a, (0.001, 0.006), (0.015, 0.036), 0.5, (0.0, 0.9));
        piece.part = Part::Eye;
        if let Some(crown) = crown.get(i) {
            piece = piece.middle(*crown);
            if i == 0 {
                piece = piece.far([0, 1, 2, 3].map(|k| at(0.021, TAU * k as f32 / 4.0, 0.022)));
            }
        }
        pieces.push(piece);
    }
    // The scaly cup under it.
    for i in 0..5 {
        let (a, b) = (TAU * i as f32 / 5.0, TAU * (i + 1) as f32 / 5.0);
        let out = at(1.0, 0.5 * (a + b), 0.1);
        let corners = [
            at(0.004, 0.5 * (a + b), -0.034),
            at(0.0135, a, -0.014),
            at(0.008, 0.5 * (a + b), 0.004),
            at(0.0135, b, -0.014),
        ];
        let mut piece = Piece::new(Part::Leaf, corners, [out; 4], [0.3, 0.5, 0.2, 0.5]);
        if i == 0 {
            piece = piece.stays();
        }
        pieces.push(piece);
    }
    for (k, (up, a)) in [
        (0.15, 0.3),
        (0.28, 2.6),
        (0.42, 4.6),
        (0.6, 1.2),
        (0.1, 5.4),
    ]
    .into_iter()
    .enumerate()
    {
        let long = 0.15 - 0.09 * up;
        let leaf = leaf(up, a, long, 0.11, 0.016);
        pieces.push(if k < 2 { leaf.stays() } else { leaf });
    }
    pieces
}

fn bellflower() -> Vec<Piece> {
    let mut pieces: Vec<Piece> = stem(&[
        (Vec3::ZERO, 0.0),
        (Vec3::ZERO, 0.45),
        (Vec3::ZERO, 0.75),
        (Vec3::ZERO, 1.0),
    ])
    .into_iter()
    .map(Piece::always)
    .collect();
    for i in 0..6 {
        // Down the arch's outer side, the largest and most open lowest.
        let up = 1.0 - 0.088 * i as f32;
        let grown = 0.74 + 0.36 * (i as f32 / 4.0).min(1.0);
        let a = 0.9 * if i % 2 == 0 { 1.0 } else { -1.0 } + 0.15 * uneven(i);
        let apex = at(0.030 * grown, a, -0.004);
        let down = (Vec3::NEG_Y + at(0.55, a, 0.0)).normalize();
        let (e1, e2) = down.any_orthonormal_pair();
        let long = 0.062 * grown;
        let wide = 0.0235 * grown;
        let point = |t: f32, r: f32, b: f32| {
            apex + down * long * t + (e1 * b.cos() + e2 * b.sin()) * r * wide
        };
        let out = |b: f32| (e1 * b.cos() + e2 * b.sin() - down * 0.15).normalize();
        pieces.extend(
            stem(&[(Vec3::ZERO, up), (apex, up)])
                .into_iter()
                .take(if i < 5 { 1 } else { 0 }),
        );
        for k in 0..5 {
            let b = TAU * k as f32 / 5.0;
            let (l, r) = (b + TAU / 10.0, b - TAU / 10.0);
            let mut piece = Piece::new(
                Part::Petal,
                [
                    point(0.0, 0.42, b),
                    point(0.66, 1.12, l),
                    point(1.0, 1.42, b),
                    point(0.66, 1.12, r),
                ],
                [out(b), out(l), out(b), out(r)],
                [0.22, 0.6, 0.98, 0.6],
            )
            .up(up);
            // Further off a bell is two such pieces, crossed, far off one.
            if (k == 0 || k == 1) && i < 5 {
                let b = if k == 0 { 0.0 } else { 0.5 * PI };
                let crossed = [
                    point(0.0, 0.0, b),
                    point(0.8, 1.35, b),
                    point(1.0, 0.0, b),
                    point(0.8, 1.35, b + PI),
                ];
                piece = piece.middle(crossed);
                if k == 0 && i < 4 {
                    piece = piece.far(crossed);
                }
            }
            pieces.push(piece);
        }
    }
    for (k, (up, a)) in [(0.06, 0.5), (0.1, 2.5), (0.16, 4.4), (0.3, 1.5), (0.4, 3.6)]
        .into_iter()
        .enumerate()
    {
        let leaf = leaf(up, a, 0.13 - 0.1 * up, 0.08, 0.034);
        pieces.push(if k == 0 { leaf.stays() } else { leaf });
    }
    pieces
}

fn spire() -> Vec<Piece> {
    const WHORLS: usize = 6;
    const AROUND: usize = 5;
    let mut pieces = stalk();
    // The spike hangs from the stalk's top.
    let (foot, top) = (-0.235, 0.03);
    let wide = |t: f32| 0.040 * (1.0 - t).powf(0.62) + 0.007;
    for w in 0..WHORLS {
        let t = w as f32 / WHORLS as f32;
        let (y, r) = (foot + (top - foot) * t, wide(t));
        let tall = 0.060 - 0.022 * t;
        for k in 0..AROUND {
            let a = TAU * (k as f32 + 0.5 * (w % 2) as f32 + 0.15 * uneven(w)) / AROUND as f32;
            let half = TAU * 0.60 / AROUND as f32;
            let corners = [
                at(0.55 * r, a, y - 0.006),
                at(0.82 * r, a + half, y + 0.50 * tall),
                at(1.12 * r, a, y + tall),
                at(0.82 * r, a - half, y + 0.50 * tall),
            ];
            let normals = [
                at(1.0, a, -0.25).normalize(),
                at(1.0, a + half * 1.3, 0.1).normalize(),
                at(1.0, a, 0.7).normalize(),
                at(1.0, a - half * 1.3, 0.1).normalize(),
            ];
            let tip = 0.95 - 0.25 * t;
            let mut piece = Piece::new(
                Part::Petal,
                corners,
                normals,
                [0.22, 0.5 - 0.1 * t, tip, 0.5 - 0.1 * t],
            );
            // Further off three rings of three; far off three caps over each
            // other, a half of one a piece, so its outline keeps its steps.
            if w % 2 == 0 && k < 3 {
                let third = |k: f32| TAU * k / 3.0;
                let b = third(k as f32 + 0.5 * (w / 2) as f32);
                let tier = (top - foot) / 3.0;
                piece = piece.middle([
                    at(0.5 * r, b, y - 0.008),
                    at(1.15 * r, b + third(0.5), y + 0.55 * tier),
                    at(0.95 * r, b, y + 1.25 * tier),
                    at(1.15 * r, b - third(0.5), y + 0.55 * tier),
                ]);
                if k < 2 {
                    let cap = (w / 2) as f32;
                    let (rim, low) = (0.056 - 0.014 * cap, foot + 0.088 * cap);
                    let round = |quarter: f32| PI * (k as f32 + 0.5 * quarter) + 0.5 * cap;
                    piece = piece.far([
                        Vec3::Y * (low + 0.125),
                        at(rim, round(0.0), low),
                        at(rim, round(1.0), low),
                        at(rim, round(2.0), low),
                    ]);
                }
            }
            pieces.push(piece);
        }
    }
    // The buds at its tip.
    for k in 0..3 {
        let (a, b) = (TAU * k as f32 / 3.0, TAU * (k + 1) as f32 / 3.0);
        let middle = 0.5 * (a + b);
        pieces.push(Piece::new(
            Part::Petal,
            [
                at(0.007, middle, top - 0.012),
                at(0.0125, a, top + 0.008),
                at(0.0, middle, top + 0.042),
                at(0.0125, b, top + 0.008),
            ],
            [at(1.0, middle, 0.4).normalize(); 4],
            [0.1, 0.25, 0.45, 0.25],
        ));
    }
    // Hands of narrow leaves.
    for k in 0..7 {
        let a = TAU * k as f32 / 7.0;
        let leaf = leaf(0.24, a, 0.115 + 0.02 * uneven(k), 0.05, 0.026);
        pieces.push(if k % 3 == 0 && k < 6 {
            leaf.stays()
        } else {
            leaf
        });
    }
    pieces
}

fn umbel() -> Vec<Piece> {
    let mut pieces = stalk();
    let knot = Vec3::new(0.0, -0.10, 0.0);
    let discs = plate(Vec3::ZERO, 0.108, -0.004);
    for i in 0..8 {
        let middle = if i == 0 {
            Vec3::Y * 0.012
        } else {
            let a = TAU * i as f32 / 7.0;
            let r = 0.074 + 0.012 * uneven(i);
            at(r, a, 0.004 - 0.016 * uneven(i + 2))
        };
        pieces.extend(
            stem(&[(knot, 1.0), (middle - Vec3::Y * 0.004, 1.0)])
                .into_iter()
                .map(|p| if i == 1 || i == 4 { p.always() } else { p }),
        );
        // A head is a star of florets: three long pieces laid across each
        // other, their ends pale and their waists in the shade of the rest.
        let r = 0.033 + 0.004 * uneven(i + 1);
        let normals = |corners: &[Vec3; 4]| {
            corners
                .map(|p| (Vec3::Y + (p - middle) * Vec3::new(1.0, 0.0, 1.0) / r * 0.7).normalize())
        };
        let tone = 0.84 + 0.16 * uneven(i + 4);
        for k in 0..3 {
            let a = uneven(i) + PI * k as f32 / 3.0;
            let high = 0.004 * k as f32;
            let corners = [
                middle + at(r, a, high - 0.006),
                middle + at(0.44 * r, a + 0.5 * PI, high + 0.004),
                middle + at(r, a + PI, high - 0.006),
                middle + at(0.44 * r, a - 0.5 * PI, high + 0.004),
            ];
            let mut piece = Piece::new(
                Part::Petal,
                corners,
                normals(&corners),
                [tone, 0.3, tone, 0.3],
            );
            if k == 0 {
                // One four-cornered piece a head further off.
                let wide = [0, 1, 2, 3]
                    .map(|q| middle + at(0.98 * r, TAU * q as f32 / 4.0 + uneven(i), 0.0));
                piece = piece.middle(wide);
                if let Some(disc) = discs.get(i) {
                    piece = piece.far(*disc);
                }
            }
            pieces.push(piece);
        }
    }
    for (k, (up, a)) in [
        (0.1, 0.3),
        (0.1, 0.85),
        (0.16, 2.4),
        (0.16, 2.95),
        (0.3, 4.3),
        (0.3, 4.8),
        (0.55, 1.6),
        (0.55, 2.1),
        (0.05, 5.5),
        (0.05, 3.7),
    ]
    .into_iter()
    .enumerate()
    {
        let leaf = leaf(up, a, 0.18 - 0.14 * up, 0.07, 0.030);
        pieces.push(if k == 0 || k == 2 { leaf.stays() } else { leaf });
    }
    pieces
}

/// Direction `i` of `count` spread evenly over a ball, from its top down.
fn round_about(i: usize, count: usize) -> Vec3 {
    let y = 1.0 - 2.0 * (i as f32 + 0.5) / count as f32;
    let r = (1.0 - y * y).sqrt();
    at(r, i as f32 * 2.399_963, y)
}

fn ball() -> Vec<Piece> {
    const FLORETS: usize = 34;
    let mut pieces = stalk();
    let r = 0.044;
    let middle = Vec3::Y * 0.012;
    // A floret of a ball: a shingle `big` across, its top lifted off.
    let shingle = |d: Vec3, big: f32, lift: f32| -> [Vec3; 4] {
        let up = (Vec3::Y - d * d.y).normalize_or(Vec3::X);
        let side = d.cross(up);
        [
            middle + (d - up * 0.66 * big).normalize() * r * 0.90,
            middle + (d + side * 0.52 * big).normalize() * r,
            middle + (d + up * 0.72 * big).normalize() * r * lift,
            middle + (d - side * 0.52 * big).normalize() * r,
        ]
    };
    // Further off a closed body of ten faces, and far off one of six: each
    // grown from the floret nearest to it, so the ball fills as the others go.
    let shells = [middling_ball(), far_ball()].map(|faces| {
        faces
            .into_iter()
            .map(|face| face.map(|p| middle + p * r))
            .collect::<Vec<_>>()
    });
    let mut taken: [Vec<usize>; 2] = default();
    for (step, faces) in shells.iter().enumerate() {
        for face in faces {
            let towards = face.iter().sum::<Vec3>() / 4.0 - middle;
            // What is drawn far off is drawn in between as well.
            let floret = (0..FLORETS)
                .filter(|i| !taken[step].contains(i) && (step == 0 || taken[0].contains(i)))
                .max_by(|&i, &j| {
                    let along = |i| round_about(i, FLORETS).dot(towards);
                    along(i).total_cmp(&along(j))
                })
                .unwrap_or(0);
            taken[step].push(floret);
        }
    }
    for i in 0..FLORETS {
        let d = round_about(i, FLORETS);
        let corners = shingle(d, 0.94, 1.16);
        // The lower florets open first and fade.
        let fade = 0.10 * (1.0 - d.y);
        let normals = corners.map(|p| (d * 0.5 + (p - middle).normalize() * 0.8).normalize());
        let mut piece = Piece::new(
            Part::Petal,
            corners,
            normals,
            [0.2, 0.5 - fade, 1.0 - fade, 0.5 - fade],
        );
        let face = |step: usize| {
            let k = taken[step].iter().position(|&floret| floret == i)?;
            Some(turned_to(shells[step][k], &corners))
        };
        piece.middle = face(0);
        piece.far = face(1);
        pieces.push(piece);
    }
    // Leaves in threes.
    for (k, a) in [0.2, 0.2 + TAU / 3.0, 0.2 + 2.0 * TAU / 3.0]
        .into_iter()
        .enumerate()
    {
        let leaf = leaf(0.45, a, 0.062, 0.028, 0.044);
        pieces.push(if k < 2 { leaf.stays() } else { leaf });
    }
    for a in [1.0, 1.0 + TAU / 3.0, 1.0 + 2.0 * TAU / 3.0] {
        pieces.push(leaf(0.2, a, 0.075, 0.04, 0.05));
    }
    pieces
}

/// A four-cornered face, its corners begun and gone round so that they lie
/// nearest those of `near`: what grows into it does not turn over on the way.
fn turned_to(face: [Vec3; 4], near: &[Vec3; 4]) -> [Vec3; 4] {
    let ways = (0..8).map(|way| {
        [0, 1, 2, 3].map(|k| {
            face[if way < 4 {
                (way + k) % 4
            } else {
                (way - k) % 4
            }]
        })
    });
    let off = |at: &[Vec3; 4]| -> f32 { at.iter().zip(near).map(|(a, b)| a.distance(*b)).sum() };
    ways.min_by(|a, b| off(a).total_cmp(&off(b)))
        .unwrap_or(face)
}

/// A ball about as large as 1 of ten faces, open below: five kites down from
/// its top, and five more in the gaps between them.
fn middling_ball() -> Vec<[Vec3; 4]> {
    let round =
        |half: usize, up: f32| at(1.08 * up.cos(), TAU * half as f32 / 10.0, 1.08 * up.sin());
    (0..5)
        .flat_map(|i| {
            let k = 2 * i;
            let (upper, level, lower) = (0.58, -0.05, -0.85);
            [
                [
                    Vec3::Y * 1.08,
                    round(k, upper),
                    round(k + 1, level),
                    round(k + 2, upper),
                ],
                [
                    round(k, upper),
                    round(k + 9, level),
                    round(k, lower),
                    round(k + 1, level),
                ],
            ]
        })
        .collect()
}

/// A ball about as large as 1 of six faces: a cube stood on a corner, its
/// corners drawn out to six sides seen from the side as from above.
fn far_ball() -> Vec<[Vec3; 4]> {
    let round = |k: usize| {
        let high = if k.is_multiple_of(2) { 0.52 } else { -0.52 };
        at(1.05, TAU * k as f32 / 6.0, high)
    };
    (0..3)
        .flat_map(|i| {
            let k = 2 * i;
            [
                [Vec3::Y * 1.12, round(k), round(k + 1), round((k + 2) % 6)],
                [
                    Vec3::Y * -1.05,
                    round(k + 1),
                    round((k + 2) % 6),
                    round((k + 3) % 6),
                ],
            ]
        })
        .collect()
}

fn tulip() -> Vec<Piece> {
    let mut pieces = stalk();
    // A petal's outline, from its foot to its tip: how far out, how high, how
    // wide (radians either way).
    let steps = [
        (0.010, -0.006, 0.55),
        (0.036, 0.022, 0.62),
        (0.0385, 0.060, 0.60),
        (0.027, 0.104, 0.0),
    ];
    let tones = [0.0, 0.42, 0.62, 0.95];
    for i in 0..6 {
        let inner = i % 2 == 1;
        let a = TAU * i as f32 / 6.0;
        let (close, tall) = if inner { (0.86, 1.03) } else { (1.0, 1.0) };
        let point = |k: usize, side: f32| {
            let (r, y, half) = steps[k];
            // The middle of a petal stands out over its edges.
            let r = r * close * if side == 0.0 { 1.07 } else { 1.0 };
            at(r, a + side * half, y * tall)
        };
        let normal = |k: usize, side: f32| {
            let lift = [-0.7, -0.15, 0.15, 0.6][k];
            at(1.0, a + side * 0.75, lift).normalize()
        };
        for k in 0..3 {
            for t in [1.0, -1.0] {
                // The tip's two halves as one.
                if k == 2 && t < 0.0 {
                    continue;
                }
                let shade = 0.1;
                let mut piece = if k == 2 {
                    Piece::new(
                        Part::Petal,
                        [point(2, 0.0), point(2, 1.0), point(3, 0.0), point(2, -1.0)],
                        [
                            normal(2, 0.0),
                            normal(2, 1.0),
                            normal(3, 0.0),
                            normal(2, -1.0),
                        ],
                        [tones[2], tones[2] - shade, tones[3], tones[2] - shade],
                    )
                } else {
                    Piece::new(
                        Part::Petal,
                        [
                            point(k, 0.0),
                            point(k, t),
                            point(k + 1, t),
                            point(k + 1, 0.0),
                        ],
                        [
                            normal(k, 0.0),
                            normal(k, t),
                            normal(k + 1, t),
                            normal(k + 1, 0.0),
                        ],
                        [
                            tones[k],
                            (tones[k] - shade).max(0.0),
                            tones[k + 1] - shade,
                            tones[k + 1],
                        ],
                    )
                };
                if k == 2 {
                    let whole = [point(0, 0.0), point(2, 1.0), point(3, 0.0), point(2, -1.0)];
                    piece = piece.middle(whole);
                    if !inner {
                        let wide = |side: f32| at(0.040, a + side * TAU / 6.0, 0.052);
                        piece =
                            piece.far([point(0, 0.0), wide(1.0), at(0.016, a, 0.104), wide(-1.0)]);
                    }
                }
                pieces.push(piece);
            }
        }
    }
    // Two broad leaves from the ground, each bending over, and a third.
    for (k, a) in [0.3, 3.3, 1.9].into_iter().enumerate() {
        let long = [0.20, 0.17, 0.12][k];
        let out = |t: f32| {
            at(
                0.008 + 0.62 * long * t * t,
                a,
                long * 1.25 * t * (1.0 - 0.22 * t),
            )
        };
        let side = |w: f32| at(w, a + 0.5 * PI, 0.0);
        let face = at(-0.8, a, 1.0).normalize();
        let lean = side(1.0) * 0.5;
        let whole = [
            out(0.0),
            out(0.5) + side(0.026),
            out(1.0),
            out(0.5) - side(0.026),
        ];
        let waist = (out(0.45) + side(0.027), out(0.45) - side(0.027));
        let fold = out(0.45) + at(0.010, a, -0.004);
        for t in [1.0, -1.0] {
            let edge = if t > 0.0 { waist.0 } else { waist.1 };
            let mut piece = Piece::new(
                Part::Leaf,
                [out(0.0), edge, out(1.0), fold],
                [face, face - lean * t, face, face],
                [0.1, 0.55, 0.95, 0.4],
            )
            .up(0.02);
            if t > 0.0 {
                piece = piece.middle(whole);
                if k < 2 {
                    piece = piece.far(whole);
                }
            }
            pieces.push(piece);
        }
    }
    pieces
}

fn buttercup() -> Vec<Piece> {
    let mut pieces = stalk();
    let heads = [
        (Vec3::ZERO, 0.0f32),
        (Vec3::new(0.070, -0.045, 0.020), 0.5),
        (Vec3::new(-0.045, -0.085, -0.058), 1.1),
    ];
    for (i, &(middle, turn)) in heads.iter().enumerate() {
        if i > 0 {
            let branch = stem(&[(Vec3::ZERO, 0.55), (middle - Vec3::Y * 0.002, 1.0)]);
            pieces.extend(branch.into_iter().map(Piece::always));
        }
        let size = [1.0, 0.92, 0.8][i];
        // Further off a star of two long pieces, their ends held up.
        let wide = [0.0, 0.5 * PI].map(|a| {
            let tip = |a: f32| middle + at(0.037 * size, turn + a, 0.016);
            let waist = |a: f32| middle + at(0.024 * size, turn + a, 0.005);
            [
                tip(a),
                waist(a + 0.5 * PI),
                tip(a + PI),
                waist(a - 0.5 * PI),
            ]
        });
        for k in 0..5 {
            let a = turn + TAU * k as f32 / 5.0;
            let rung = |r: f32, half: f32, y: f32| {
                let side = at(half * size, a + 0.5 * PI, 0.0);
                let p = middle + at(r * size, a, y * size);
                (p + side, p - side)
            };
            let (b0, b1) = rung(0.003, 0.003, 0.0);
            let (m0, m1) = rung(0.022, 0.0155, 0.006);
            let (e0, e1) = rung(0.035, 0.0095, 0.017);
            let inner = [b0, m0, m1, b1];
            let outer = [m0, e0, e1, m1];
            let facing = |corners: &[Vec3; 4]| {
                corners.map(|p| {
                    let out = (p - middle) / (0.035 * size);
                    (Vec3::Y - Vec3::new(out.x, 0.0, out.z) * 0.75).normalize()
                })
            };
            let mut foot = Piece::new(Part::Petal, inner, facing(&inner), [0.1, 0.55, 0.55, 0.1]);
            if let Some(wide) = wide.get(k) {
                foot = foot.middle(*wide);
                if k == 0 {
                    let square = [0, 1, 2, 3].map(|q| {
                        middle
                            + at(
                                0.037 * size,
                                turn + TAU * q as f32 / 4.0,
                                0.016 * (q % 2) as f32,
                            )
                    });
                    foot = foot.far(square);
                }
            }
            pieces.push(foot);
            pieces.push(Piece::new(
                Part::Petal,
                outer,
                facing(&outer),
                [0.55, 0.9, 0.9, 0.55],
            ));
        }
        let eye = [0, 1, 2, 3].map(|q| middle + at(0.0085 * size, TAU * q as f32 / 4.0, 0.009));
        let piece = Piece::new(Part::Eye, eye, [Vec3::Y; 4], [0.9, 0.5, 0.9, 0.5]);
        pieces.push(if i < 2 { piece.stays() } else { piece });
    }
    for (k, (up, a)) in [
        (0.12, 0.2),
        (0.12, 2.2),
        (0.2, 4.1),
        (0.55, 3.0),
        (0.5, 5.4),
        (0.08, 1.2),
        (0.16, 5.0),
    ]
    .into_iter()
    .enumerate()
    {
        let leaf = leaf(up, a, 0.095 - 0.07 * up, 0.05, 0.036);
        pieces.push(if k < 2 { leaf.stays() } else { leaf });
    }
    pieces
}

/// A ladybird, its head along `z`, larger than it is drawn: two red wing cases with
/// a dark seam and spots, a dark head with two pale cheeks.
fn ladybird() -> Vec<Piece> {
    let (long, wide, high) = (0.105, 0.085, 0.072);
    let shell = |a: f32, t: f32| {
        // `a` round it, `t` from its rim (0) to its top (1).
        let r = (0.5 * PI * t).cos();
        Vec3::new(
            wide * r * a.cos(),
            high * (0.5 * PI * t).sin() + 0.008,
            long * r * a.sin(),
        )
    };
    let out = |p: Vec3| Vec3::new(p.x / wide, 1.1 * p.y / high, p.z / long).normalize_or(Vec3::Y);
    let piece = |corners: [Vec3; 4], tone: f32| {
        Piece::new(Part::Guest, corners, corners.map(out), [tone; 4])
    };
    let mut pieces = Vec::new();
    for k in 0..6 {
        let (a, b) = (TAU * k as f32 / 6.0, TAU * (k + 1) as f32 / 6.0);
        pieces.push(piece(
            [shell(a, 0.0), shell(a, 0.55), shell(b, 0.55), shell(b, 0.0)],
            1.0,
        ));
    }
    let crown = |k: usize| shell(TAU * k as f32 / 6.0, 0.55);
    for (side, a, b) in [(0, 1, 2), (3, 4, 5)] {
        pieces.push(piece(
            [crown(side), crown(a), crown(b), crown((side + 3) % 6)],
            1.0,
        ));
    }
    // The seam, and two spots a side, laid just over the shell.
    let over = |p: Vec3| p * 1.035 + Vec3::Y * 0.004;
    let seam = |x: f32, z: f32, y: f32| Vec3::new(x, y, z);
    pieces.push(piece(
        [
            seam(-0.005, -0.09, 0.055),
            seam(-0.005, 0.085, 0.062),
            seam(0.005, 0.085, 0.062),
            seam(0.005, -0.09, 0.055),
        ]
        .map(over),
        0.0,
    ));
    for (a, t) in [
        (0.35, 0.34),
        (PI - 0.35, 0.34),
        (-0.75, 0.36),
        (PI + 0.75, 0.36),
    ] {
        let spot = |da: f32, dt: f32| over(shell(a + da, t + dt));
        pieces.push(piece(
            [
                spot(-0.27, 0.0),
                spot(0.0, 0.17),
                spot(0.27, 0.0),
                spot(0.0, -0.17),
            ],
            0.0,
        ));
    }
    pieces.push(piece(
        [
            Vec3::new(-0.048, 0.012, 0.085),
            Vec3::new(-0.030, 0.052, 0.088),
            Vec3::new(0.030, 0.052, 0.088),
            Vec3::new(0.048, 0.012, 0.085),
        ]
        .map(|p| p + Vec3::Z * 0.03),
        0.0,
    ));
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind is made of no more pieces than the shader draws of it at each
    /// detail, those drawn farthest off first, and has some to draw at each.
    #[test]
    fn every_kind_keeps_to_its_pieces() {
        for kind in Kind::ALL {
            let pieces = kind.pieces();
            let far = pieces.iter().filter(|p| p.far.is_some()).count();
            let middle = pieces.iter().filter(|p| p.middle.is_some()).count();
            assert!(pieces.len() <= NEAR_PIECES, "{kind:?}: {}", pieces.len());
            assert!(pieces.len() >= 30, "{kind:?}: {}", pieces.len());
            assert!((4..=FAR_PIECES).contains(&far), "{kind:?}: {far} far");
            assert!(
                (far + 3..=MIDDLE_PIECES).contains(&middle),
                "{kind:?}: {middle} further off"
            );
            // Drawn far off is drawn further off too, and sorted so.
            assert!(
                pieces.iter().all(|p| p.far.is_none() || p.middle.is_some()),
                "{kind:?}"
            );
            assert!(pieces[..far].iter().all(|p| p.far.is_some()), "{kind:?}");
            assert!(
                pieces[..middle].iter().all(|p| p.middle.is_some()),
                "{kind:?}"
            );
            assert_eq!(kind.corners().len(), CORNERS);
        }
        assert!(ladybird().len() <= GUEST_PIECES);
        assert_eq!(guest_corners().len(), GUEST_CORNERS);
    }

    /// No corner lies past what its ten bits hold, at any detail, and the
    /// shader's unpacking gives it back to a millimetre; a kind's corners in
    /// the block hold its parts, tones and normals.
    #[test]
    fn corners_come_back_from_their_bits() {
        let back = |word: u32| {
            Vec3::new(
                (word & 1023) as f32,
                (word >> 10 & 1023) as f32,
                (word >> 20 & 1023) as f32,
            ) / 1023.0
                * 2.0
                * REACH
                - REACH
        };
        for kind in Kind::ALL {
            let pieces = kind.pieces();
            let words = kind.corners();
            for (piece, words) in pieces.iter().zip(words.chunks(4)) {
                for k in 0..4 {
                    let shapes = [Some(piece.near), piece.middle, piece.far];
                    for (shape, word) in shapes.iter().zip([words[k].x, words[k].y, words[k].z]) {
                        let Some(shape) = shape else { continue };
                        assert!(
                            shape[k].abs().max_element() < REACH,
                            "{kind:?} {:?}",
                            shape[k]
                        );
                        assert!((back(word) - shape[k]).length() < 1.0e-3, "{kind:?}");
                    }
                    let part = words[k].x >> 30 | (words[k].y >> 30) << 2;
                    assert_eq!(part, piece.part as u32);
                    assert_eq!(words[k].w & 255, byte(piece.ups[k]));
                }
            }
        }
    }

    /// A piece that is not drawn further off is one point there, so leaving it
    /// out changes nothing.
    #[test]
    fn what_is_left_out_has_shrunk_to_a_point() {
        for kind in Kind::ALL {
            let words = kind.corners();
            for (i, piece) in words.chunks(4).enumerate() {
                if i >= MIDDLE_PIECES {
                    assert!(
                        piece
                            .iter()
                            .all(|w| w.y & 0x3fff_ffff == piece[0].y & 0x3fff_ffff)
                    );
                }
                if i >= FAR_PIECES {
                    assert!(piece.iter().all(|w| w.z == piece[0].z), "{kind:?} {i}");
                }
            }
        }
    }
}
