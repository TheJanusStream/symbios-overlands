//! The season's skyline (#972): tiled domes that swell over their rim and
//! end in a gilded spike, slender minarets with a balcony, and the kiosk of
//! many-foiled arches under a dome that stands on the pier, on the hotel's
//! corners and over the ices.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{cut_round, drum, firm, hoop, id_quat, plus, quat_y, thrown};
use crate::pds::Generator;

use super::coats::{Coat, Hue, WHITE};
use super::icing::{Arch, Head, Icing, column, scallops};

/// How a dome of the kit swells: its shares of the radius and the height.
const ONION: [[f32; 2]; 9] = [
    [0.90, 0.0],
    [1.06, 0.10],
    [1.10, 0.23],
    [1.00, 0.40],
    [0.76, 0.56],
    [0.46, 0.70],
    [0.22, 0.82],
    [0.09, 0.93],
    [0.045, 1.0],
];
/// The flatter one of a broad roof, its rim swept out.
const BELL: [[f32; 2]; 9] = [
    [1.0, 0.0],
    [0.92, 0.05],
    [0.86, 0.16],
    [0.80, 0.34],
    [0.66, 0.55],
    [0.44, 0.74],
    [0.22, 0.88],
    [0.09, 0.96],
    [0.045, 1.0],
];

/// Which of the two a dome is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::catalogue::items) enum Swell {
    Onion,
    Bell,
}

impl Swell {
    fn line(self) -> [[f32; 2]; 9] {
        match self {
            Swell::Onion => ONION,
            Swell::Bell => BELL,
        }
    }
}

/// A gilded spike `high` over `foot`: a cup, two balls and a point, turned in
/// one.
pub(in crate::catalogue::items) fn finial(foot: [f32; 3], high: f32) -> Generator {
    let line = [
        (0.13, 0.0),
        (0.10, 0.05),
        (0.045, 0.10),
        (0.11, 0.18),
        (0.135, 0.25),
        (0.11, 0.32),
        (0.035, 0.40),
        (0.035, 0.45),
        (0.075, 0.51),
        (0.075, 0.57),
        (0.025, 0.64),
        (0.0, 1.0),
    ]
    .map(|(r, y)| (r * high, y * high));
    cut_round(&line, 10, foot, Coat::Gold)
}

/// A tiled dome on `foot`, `r` across half at its rim and `h` high, white
/// `ribs` along it, a spike on it `spike` of its height.
pub(in crate::catalogue::items) fn dome(
    foot: [f32; 3],
    [r, h]: [f32; 2],
    swell: Swell,
    sides: u32,
    ribs: usize,
    tiles: Hue,
) -> Vec<Generator> {
    let shell: Vec<(f32, f32)> = swell.line().iter().map(|[x, y]| (x * r, y * h)).collect();
    let mut parts = vec![thrown(&shell, sides, foot, Coat::Scales(tiles))];
    if ribs > 0 {
        let thick = (0.055 * r).clamp(0.025, 0.12);
        let mut rib = Icing::new();
        for pair in swell.line().windows(2) {
            let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
            let slim = thick * (0.45 + 0.55 * x1);
            rib.bar(WHITE, [x0 * r, y0 * h, 0.0], [x1 * r, y1 * h, 0.0], slim);
        }
        let mut all = Icing::new();
        all.round(&rib, ribs, PI / ribs as f32);
        parts.push(all.part(foot, id_quat()));
    }
    let spike = (0.42 * h).max(0.5 * r);
    parts.push(finial(plus(foot, [0.0, h * 0.985, 0.0]), spike));
    parts
}

/// A white ring round something upright: a moulding of three steps, `out`
/// proud of the radius `r`, its foot at `at`.
pub(in crate::catalogue::items) fn ring(
    at: [f32; 3],
    r: f32,
    [out, high]: [f32; 2],
    sides: u32,
) -> Generator {
    cut_round(
        &[
            (0.0, 0.0),
            (r + 0.25 * out, 0.0),
            (r + 0.45 * out, 0.30 * high),
            (r + 0.85 * out, 0.42 * high),
            (r + out, 0.62 * high),
            (r + out, high),
            (0.0, high),
        ],
        sides,
        at,
        WHITE,
    )
}

/// `n` tongues round a ring of the radius `r`, hanging from `at`.
pub(in crate::catalogue::items) fn fringe(
    at: [f32; 3],
    r: f32,
    drop: f32,
    n: usize,
    coats: [Coat; 2],
) -> Generator {
    let mut w = Icing::new();
    let wide = 2.0 * r * (PI / n as f32).tan() * 1.002;
    // Two by two, for they go by turns.
    let mut pair = Icing::new();
    for (i, coat) in coats.into_iter().enumerate() {
        let mut one = Icing::new();
        one.set(
            &scallops(wide, drop, 1, [coat; 2]),
            [0.0, 0.0, -r],
            id_quat(),
        );
        pair.set(&one, [0.0; 3], quat_y(TAU * i as f32 / n as f32));
    }
    w.round(&pair, n / 2, 0.0);
    w.part(at, id_quat())
}

/// A round pavilion open on all sides: `sides` columns under arches of many
/// foils, a cornice with tongues under it, and a dome.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Kiosk {
    /// To its columns, and how thick one is.
    pub r: f32,
    pub column: f32,
    pub sides: usize,
    /// Where its arches spring, and the top of the wall over them.
    pub spring: f32,
    pub top: f32,
    pub foils: usize,
    pub dome: [f32; 2],
    pub swell: Swell,
    pub ribs: usize,
    pub wall: Coat,
    pub bead: Coat,
    pub tiles: Hue,
}

impl Kiosk {
    /// One side of it as wide as its columns stand apart.
    pub fn side(&self) -> f32 {
        2.0 * self.r * (PI / self.sides as f32).sin()
    }

    /// All of it on `at`. Its columns are one drawing, solid if `solid`.
    pub fn build(&self, at: [f32; 3], solid: bool) -> Vec<Generator> {
        let n = self.sides as f32;
        let side = self.side();
        // The middle of a side, nearer than its columns.
        let near = self.r * (PI / n).cos();
        let arch = Arch {
            long: side,
            wide: side - 2.3 * self.column,
            spring: self.spring,
            top: self.top,
            thick: 0.13,
            head: Head::Foils(self.foils),
        };
        let mut round = Icing::new();
        let mut one = Icing::new();
        one.set(
            &arch.draw(self.wall, self.bead),
            [0.0, 0.0, -near],
            id_quat(),
        );
        round.round(&one, self.sides, 0.0);
        let mut post = Icing::new();
        post.set(
            &column(WHITE, self.column, self.spring + 0.02),
            [0.0, 0.0, -self.r],
            id_quat(),
        );
        // Over its head a pilaster runs on to the cornice.
        let up = self.top - self.spring;
        post.block(
            WHITE,
            [2.3 * self.column, up, 2.3 * self.column],
            [0.0, self.spring + up / 2.0, -self.r + 0.01],
        );
        let mut posts = Icing::new();
        posts.round(&post, self.sides, PI / n);
        let mut parts = vec![round.part(at, id_quat()), posts.part(at, id_quat())];
        if solid {
            for i in 0..self.sides {
                let turn = PI / n * (2.0 * i as f32 + 1.0);
                let foot = [
                    -self.r * turn.sin(),
                    self.spring / 2.0,
                    -self.r * turn.cos(),
                ];
                parts.push(firm(drum(
                    self.column * 0.7,
                    self.spring - 0.1,
                    6,
                    plus(at, foot),
                    WHITE,
                )));
            }
        }
        let eaves = plus(at, [0.0, self.top - 0.03, 0.0]);
        let sides = (self.sides as u32 * 4).max(20);
        let high = (0.16 * self.r).clamp(0.12, 0.40);
        parts.push(ring(eaves, self.r + 0.05, [high * 0.9, high], sides));
        parts.push(fringe(
            plus(eaves, [0.0, 0.42 * high, 0.0]),
            self.r + 0.05 + 0.80 * high,
            high * 0.95,
            self.sides * 4,
            [WHITE, self.bead],
        ));
        parts.extend(dome(
            plus(eaves, [0.0, high - 0.02, 0.0]),
            self.dome,
            self.swell,
            sides,
            self.ribs,
            self.tiles,
        ));
        parts
    }
}

/// A minaret on `foot`: a slender tapering shaft in `wall` with a white foot
/// and rings, a balcony, an open lantern of six arches and an onion dome.
/// `r` is its shaft's radius below, `high` its height to the lantern.
pub(in crate::catalogue::items) fn minaret(
    foot: [f32; 3],
    r: f32,
    high: f32,
    wall: Coat,
    tiles: Hue,
) -> Vec<Generator> {
    let top = 0.74 * r;
    let shaft = [
        (r * 1.28, -0.02),
        (r * 1.28, 0.16 * r + 0.10),
        (r * 1.0, 0.45 * r + 0.14),
        (top, high - 0.02),
    ];
    let mut parts = vec![firm(cut_round(&shaft, 12, foot, wall))];
    let up = |y: f32| plus(foot, [0.0, y, 0.0]);
    for share in [0.36, 0.68] {
        let at = r + (top - r) * share;
        parts.push(ring(up(high * share), at, [0.16 * r, 0.22 * r], 16));
    }
    // The balcony, its fringe, its little balusters.
    let deck = 0.40 * r;
    parts.push(ring(up(high - deck), top, [0.62 * r, deck], 20));
    parts.push(fringe(
        up(high - 0.36 * deck),
        top + 0.58 * r,
        0.42 * r,
        16,
        [WHITE; 2],
    ));
    let kiosk = Kiosk {
        r: top * 0.92,
        column: 0.085 * r + 0.012,
        sides: 6,
        spring: 1.15 * r,
        top: 1.85 * r,
        foils: 3,
        dome: [top * 0.98, 2.1 * r],
        swell: Swell::Onion,
        ribs: 0,
        wall: WHITE,
        bead: Coat::Paint(tiles),
        tiles,
    };
    parts.extend(kiosk.build(up(high - 0.02), false));
    let mut fence = Icing::new();
    let mut post = Icing::new();
    let out = top + 0.48 * r;
    post.block(WHITE, [0.10 * r, 0.62 * r, 0.10 * r], [0.0, 0.30 * r, -out]);
    fence.round(&post, 16, 0.0);
    parts.push(fence.part(up(high - 0.02), id_quat()));
    parts.push(hoop(
        [out, 0.055 * r + 0.006],
        [6, 20],
        up(high + 0.60 * r),
        WHITE,
    ));
    parts
}

/// A turret on a roof's corner or a front's end, seen all round: a round
/// room of `wall` with `windows` about it, a cornice and a dome.
pub(in crate::catalogue::items) fn lantern_room(
    foot: [f32; 3],
    [r, high]: [f32; 2],
    windows: usize,
    wall: Coat,
    dome_high: f32,
    tiles: Hue,
) -> Vec<Generator> {
    let mut parts = vec![firm(cut_round(
        &[(0.0, 0.0), (r, 0.0), (r, high), (0.0, high)],
        20,
        foot,
        wall,
    ))];
    let wide = (TAU * r / windows as f32 * 0.55).min(1.1);
    let pane = super::icing::window([wide, high * 0.52], Head::Round, 3, None);
    let mut one = Icing::new();
    // Its flat panes lie before the round wall.
    let near = -r - 0.012;
    one.set(&pane, [0.0, high * 0.16, near], id_quat());
    let mut all = Icing::new();
    all.round(&one, windows, 0.0);
    parts.push(all.part(foot, id_quat()));
    let lip = (0.17 * r).clamp(0.14, 0.4);
    let eaves = plus(foot, [0.0, high - 0.03, 0.0]);
    parts.push(ring(eaves, r, [lip, lip * 1.2], 24));
    parts.push(fringe(
        plus(eaves, [0.0, 0.5 * lip, 0.0]),
        r + 0.82 * lip,
        lip * 1.0,
        (windows * 4).max(16),
        [WHITE; 2],
    ));
    parts.extend(dome(
        plus(eaves, [0.0, 1.18 * lip, 0.0]),
        [r * 0.98, dome_high],
        Swell::Onion,
        24,
        8,
        tiles,
    ));
    parts
}
