//! How the painted city is built (#972): the few shapes all its pieces are
//! put together from, and the parts of a building they share.
//!
//! Every part is authored where it stands, in its item's own frame, and is
//! drawn but not solid until [`firm`] makes it so.
//!
//! **The city's order** is the [`Tier`]: a battered course, the *talud*, and
//! on it a framed and carved panel, the *tablero*, which oversails it. A
//! [`Stair`] climbs it between two cheeks, and [`palm_roof`] covers what
//! stands on top.

use std::f32::consts::PI;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    battered, boss, cuboid_tapered_xz, firm, footing, hoop, id_quat, limb, plus, prim, quat_x,
    quat_y, round_x, slab, thrown, tipped, wedge, worn,
};
use crate::pds::Generator;

use super::coats::Coat;
use super::fx;

// ---------------------------------------------------------------------------
// The parts of a building
// ---------------------------------------------------------------------------

/// How far a tablero oversails the top of the talud under it, on each side.
const OVERSAIL: f32 = 0.16;

/// One terrace: a battered course and the framed panel over it.
#[derive(Clone, Copy)]
pub(super) struct Tier {
    /// Its sole's width and depth, and where that lies.
    pub width: f32,
    pub depth: f32,
    pub sole: f32,
    pub z: f32,
    /// How high the course and the panel are.
    pub talud: f32,
    pub tablero: f32,
    /// How far the course leans in for every metre it rises.
    pub batter: f32,
}

impl Tier {
    /// Its top.
    pub fn top(&self) -> f32 {
        self.sole + self.talud + self.tablero
    }

    /// The width and depth of its panel's frame, its widest part above the
    /// foot.
    pub fn frame(&self) -> [f32; 2] {
        [self.width, self.depth].map(|side| side - 2.0 * self.batter * self.talud + 2.0 * OVERSAIL)
    }

    /// Where its panel's front is, on Z.
    pub fn front(&self) -> f32 {
        self.z - self.frame()[1] / 2.0
    }

    /// The buried footing under it. A footing shows a hand's breadth over
    /// the ground, where the course has leaned in already, so it is as much
    /// narrower than the course's sole and stays behind its face.
    pub fn footing(&self, clearance: f32) -> Generator {
        let lean = 2.0 * self.batter * (0.2 - self.sole);
        let [w, d] = [self.width, self.depth].map(|side| side - lean);
        footing(w, d, [0.0, self.z], clearance)
    }

    /// A round boss on its panel, `across` on X.
    pub fn boss(&self, across: f32, radius: f32, coat: Coat) -> Generator {
        let y = self.top() - self.tablero / 2.0;
        let mesh = if radius > 0.15 { [6, 14] } else { [6, 12] };
        boss(
            [radius, radius, 0.07],
            mesh,
            [across, y, self.front() + 0.07],
            coat,
        )
    }

    pub fn build(&self) -> Vec<Generator> {
        let [w, d] = self.frame();
        let lean = [self.width, self.depth].map(|side| 2.0 * self.batter * self.talud / side);
        let panel = self.sole + self.talud;
        let rail = self.tablero * 0.24;
        // The course, the panel, and the rails above and below it; a visitor
        // stands on the upper one.
        let bar = |y: f32| worn([w, rail, d], 0.035, [0.0, y, self.z], Coat::Lime);
        vec![
            firm(battered(
                [self.width, self.talud, self.depth],
                [0.0, self.sole, self.z],
                lean,
                0.05,
                Coat::Stone,
            )),
            firm(slab(
                [w - 0.16, self.tablero - 0.06, d - 0.16],
                [0.0, panel + self.tablero / 2.0, self.z],
                Coat::CarvedRed,
            )),
            bar(panel + rail / 2.0),
            firm(bar(panel + self.tablero - rail / 2.0)),
        ]
    }
}

/// A flight of steps between two cheeks, climbing toward +Z.
#[derive(Clone, Copy)]
pub(super) struct Stair {
    /// The middle of its foot, and how far it runs and climbs.
    pub foot: [f32; 3],
    pub run: f32,
    pub rise: f32,
    pub steps: usize,
    pub width: f32,
    /// How wide a cheek is, and how high it stands over the steps.
    pub cheek: [f32; 2],
    /// The side of the block that ends a cheek at its top.
    pub block: f32,
}

impl Stair {
    /// The steps, the cheeks, and the core under the steps. The steps are
    /// solid, one by one: a person walks up a flight to about 50 degrees, where
    /// a ramp steeper than 42 is a wall to them (#2036). The top step lies a
    /// finger under what it leads to, so the two share no face.
    pub fn build(&self) -> Vec<Generator> {
        let [x, y, z] = self.foot;
        let tread = self.run / self.steps as f32;
        let riser = self.rise / self.steps as f32;
        let mut parts: Vec<Generator> = (0..self.steps)
            .map(|i| {
                let i = i as f32;
                firm(slab(
                    [self.width, riser + 0.02, tread + 0.55],
                    [
                        x,
                        y + riser * (i + 0.5) - 0.02,
                        z + tread * i + (tread + 0.55) / 2.0,
                    ],
                    Coat::LimePaint,
                ))
            })
            .collect();
        let middle = [x, y + self.rise / 2.0, z + self.run / 2.0];
        // Solid too, or one walks in under the steps from the side.
        parts.push(firm(prim(
            wedge([self.width + 0.10, self.rise, self.run], Coat::Stone.into()),
            middle,
            quat_y(PI),
        )));

        const THICK: f32 = 0.75;
        let [wide, up] = self.cheek;
        let length = self.run.hypot(self.rise);
        let slope = self.rise.atan2(self.run);
        let out = up - THICK / 2.0;
        for side in [-1.0, 1.0] {
            let along = side * (self.width / 2.0 + wide / 2.0 - 0.02);
            let at = plus(middle, [along, out * slope.cos(), -out * slope.sin()]);
            let cheek = worn([wide, THICK, length + 0.10], 0.05, at, Coat::Red);
            parts.push(firm(tipped(cheek, quat_x(-slope))));
            // Its foot is always in the deck, and its face past the line where
            // the cheek comes up through it, however small the block is.
            let block = self.block;
            let face = (block / 2.0 + 0.12).max(up / slope.sin() + 0.08);
            let back = block / 2.0 - 0.12;
            let crown = up * slope.cos() + block * 0.68;
            let foot = (crown - block).min(-0.10);
            parts.push(firm(worn(
                [wide + 0.10, crown - foot, face + back],
                0.05,
                [
                    x + along,
                    y + self.rise + (crown + foot) / 2.0,
                    z + self.run + (back - face) / 2.0,
                ],
                Coat::Lime,
            )));
        }
        parts
    }
}

/// A roof of palm leaves in `courses` shaggy courses that steepen as they
/// rise to a short ridge along X, bound with red cord: `width` by `depth` at
/// its eaves, `eaves` the middle of them.
pub(super) fn palm_roof(
    [width, height, depth]: [f32; 3],
    eaves: [f32; 3],
    courses: usize,
) -> Vec<Generator> {
    let ridge = (width - depth).max(0.0) * 0.9 + 0.35;
    // Its width and depth at the share `t` of its height.
    let girth = |t: f32| {
        let left = (1.0 - t) * (1.0 - 0.434 * t * (1.0 - t));
        [ridge + (width - ridge) * left, 0.30 + (depth - 0.30) * left]
    };
    let mut parts = Vec::new();
    for i in 0..courses {
        let [from, to] = [i, i + 1].map(|n| n as f32 / courses as f32);
        // Each course hangs over the one below it.
        let (hang, over) = if i > 0 { (0.10, 0.22) } else { (0.0, 0.05) };
        let foot = girth(from).map(|side| side + over);
        let head = girth(to);
        let low = height * from - hang;
        let tall = height * to - low + 0.02;
        parts.push(firm(prim(
            cuboid_tapered_xz(
                [foot[0], tall, foot[1]],
                [0, 1].map(|side| (1.0 - head[side] / foot[side]).max(0.0)),
                Coat::Palm.into(),
            ),
            plus(eaves, [0.0, low + tall / 2.0, 0.0]),
            id_quat(),
        )));
    }
    let [x, y, z] = plus(eaves, [0.0, height + 0.02, 0.0]);
    let half = ridge / 2.0;
    let roll = [
        [x - half - 0.25, y + 0.10, z, 0.10],
        [x - half, y + 0.02, z, 0.15],
        [x, y, z, 0.15],
        [x + half, y + 0.02, z, 0.15],
        [x + half + 0.25, y + 0.10, z, 0.10],
    ];
    parts.push(limb(&roll, [9, 3], Coat::Rope));
    let bands = 2.max((ridge / 0.5) as usize + 1);
    for i in 0..bands {
        let along = (i as f32 / (bands - 1) as f32 - 0.5) * ridge * 0.9;
        let band = hoop([0.165, 0.028], [6, 14], [x + along, y, z], Coat::RedPaint);
        parts.push(tipped(band, round_x()));
    }
    parts
}

/// A stone bowl of embers on a waisted foot, `size` times its usual 0.67 m,
/// lighting the ground if it is given a `light`.
pub(in crate::catalogue::items) fn brazier(
    foot: [f32; 3],
    size: f32,
    light: Option<Lamp>,
) -> Vec<Generator> {
    let outline = [
        (0.0, 0.0),
        (0.26, 0.0),
        (0.28, 0.06),
        (0.15, 0.22),
        (0.17, 0.34),
        (0.36, 0.50),
        (0.40, 0.66),
        (0.34, 0.67),
        (0.0, 0.52),
    ]
    .map(|(r, h)| (r * size, h * size));
    let over = |up: f32| plus(foot, [0.0, up * size, 0.0]);
    let embers = boss(
        [0.30, 0.14, 0.30].map(|r| r * size),
        [6, 14],
        over(0.62),
        Coat::Coals,
    );
    vec![
        firm(thrown(&outline, 18, foot, Coat::Lime)),
        hoop(
            [0.375 * size, 0.035 * size],
            [6, 20],
            over(0.64),
            Coat::Obsidian,
        ),
        match light {
            Some(lamp) => lit(embers, lamp),
            None => embers,
        },
    ]
}

/// The fire over a [`brazier`] of `size` at `foot`: flames and what they
/// throw up.
pub(in crate::catalogue::items) fn blaze(foot: [f32; 3], size: f32, seed: u64) -> [Generator; 2] {
    let [x, y, z] = plus(foot, [0.0, 0.82 * size, 0.0]);
    [
        fx::sacred_flame([x, y, z], 0.8 * size, seed),
        fx::fire_embers([x, y + 0.3, z], 0.8 * size, seed),
    ]
}
