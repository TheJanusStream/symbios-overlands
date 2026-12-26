//! What the fair's buildings stand on and are banded by (#972): steps,
//! mouldings, tiled storeys with their quoins, doors under a glass shell.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{block, firm, id_quat, plus, quat_mul, quat_x, quat_y, slab};
use crate::pds::{Fp4, Generator};

use super::coats::Coat;
use super::flora::{bracket, fan};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc};

/// Courses of a moulding round a block of `plan` about `middle`, from `y` up:
/// how high each is, how far it stands out, and its coat.
pub(in crate::catalogue::items) fn moulding(
    middle: [f32; 2],
    plan: [f32; 2],
    y: f32,
    courses: &[(f32, f32, Coat)],
) -> Vec<Generator> {
    let mut y = y;
    courses
        .iter()
        .map(|&(high, out, coat)| {
            let size = [plan[0] + 2.0 * out, high, plan[1] + 2.0 * out];
            y += high;
            firm(slab(size, [middle[0], y - high / 2.0, middle[1]], coat))
        })
        .collect()
}

/// `n` steps, `wide`, that come down toward the front from a floor at `top`
/// whose edge is at `z`, each `tread` deep.
pub(in crate::catalogue::items) fn steps(
    x: f32,
    wide: f32,
    z: f32,
    top: f32,
    n: usize,
    tread: f32,
    coat: Coat,
) -> Vec<Generator> {
    (0..n)
        .map(|i| {
            let high = top * (n - i) as f32 / (n + 1) as f32;
            // Each runs in under the one above it, and is a little wider.
            let deep = tread + 0.12;
            // Its foot goes a hair deeper than the last one's.
            let sunk = 0.004 * (i + 1) as f32;
            let size = [wide + 0.16 * i as f32, high + sunk, deep];
            let y = (high - sunk) / 2.0;
            let at = [x, y, z - tread * i as f32 - tread / 2.0 + 0.06];
            firm(slab(size, at, coat))
        })
        .collect()
}

/// Quoins up the corners of a block of `plan` about the middle, from `foot` to
/// `top`: blocks in turn long and short.
pub(in crate::catalogue::items) fn quoins(
    plan: [f32; 2],
    [foot, top]: [f32; 2],
    n: usize,
    coat: Coat,
) -> Generator {
    let high = (top - foot) / n as f32;
    // One corner's, seen from the corner itself.
    let mut pile = Wrought::new();
    for i in 0..n {
        let side = [0.56, 0.42][i % 2];
        let in_from = [0.050, 0.035][i % 2] - side / 2.0;
        pile.block(
            coat,
            [side, high - 0.015, side],
            [in_from, foot + high * (i as f32 + 0.5), in_from],
        );
    }
    let mut all = Wrought::new();
    for (i, (x, z)) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
        .into_iter()
        .enumerate()
    {
        let corner = [x * plan[0] / 2.0, 0.0, z * plan[1] / 2.0];
        all.set(&pile, corner, quat_y(FRAC_PI_2 * i as f32));
    }
    all.here()
}

/// A double door with a round head, `wide` and up to `spring` straight,
/// standing on the origin and facing the front: walnut leaves with whiplash
/// brass, the fan in its head, a frame of `frame`.
pub(in crate::catalogue::items) fn door(wide: f32, spring: f32, frame: Coat) -> Wrought {
    let r = wide / 2.0;
    let mut w = Wrought::new();
    for side in [-1.0, 1.0] {
        let x = side * r / 2.0;
        w.block(
            Coat::Walnut,
            [r - 0.02, spring, 0.10],
            [x, spring / 2.0, 0.0],
        );
        for (y, high) in [(0.21, 0.30), (0.62, 0.42)] {
            w.block(
                Coat::Boards(0.09),
                [r * 0.68, spring * high, 0.13],
                [x, spring * y, 0.0],
            );
        }
        w.coin(Coat::Brass, [0.05, 0.24], [side * 0.11, spring * 0.42, 0.0]);
    }
    let pull = super::flora::curl(Coat::Brass, spring * 0.36, 0.026);
    w.pair(&pull, [r * 0.42, spring * 0.45, -0.075]);
    w.block(Coat::Iron, [wide, 0.12, 0.18], [0.0, spring + 0.04, 0.0]);
    w.set(
        &fan(r, 5, FRAC_PI_2, 0.0),
        [0.0, spring + 0.08, 0.0],
        id_quat(),
    );
    let band = (wide * 0.12).clamp(0.14, 0.26);
    let mut path: Vec<P> = vec![[r + band * 0.35, 0.0], [r + band * 0.35, spring + 0.08]];
    let head = arc([0.0, spring + 0.08], r + band * 0.35, [0.0, PI], 11);
    path.extend(head.into_iter().skip(1));
    path.push([-r - band * 0.35, 0.0]);
    w.strap(frame, &path, [band; 2], 0.42, 0.0);
    w
}

/// A shell of glass over a door: the peacock's fan laid out from the wall at
/// `at`, `r` deep, its rim lifted, on two brackets of `apart`.
pub(in crate::catalogue::items) fn marquise(
    at: [f32; 3],
    r: f32,
    apart: f32,
    turn: Fp4,
) -> Vec<Generator> {
    let glass = fan(r, 7, FRAC_PI_2 * 0.96, 0.10);
    let mut arms = Wrought::new();
    let arm = bracket(Coat::Iron, r * 0.72, r * 0.62, 0.055);
    let out = quat_y(FRAC_PI_2);
    for x in [-apart / 2.0, apart / 2.0] {
        arms.set(&arm, [x, 0.0, 0.0], out);
    }
    arms.block(Coat::Iron, [apart + 0.5, 0.10, 0.12], [0.0, -0.02, 0.0]);
    let lift = quat_x(-1.30);
    vec![
        glass.part(plus(at, [0.0, 0.02, 0.0]), quat_mul(turn, lift)),
        arms.part(at, turn),
    ]
}

/// How an open arcade is laid out: its bays and how wide each is, where
/// their arches spring over its foot and how high the wall over them goes, and
/// how thick it is.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Arcade {
    pub bays: usize,
    pub wide: f32,
    pub pier: f32,
    pub spring: f32,
    pub top: f32,
    pub thick: f32,
}

impl Arcade {
    pub fn long(&self) -> f32 {
        self.bays as f32 * (self.wide + self.pier) + self.pier
    }

    /// The middle of the bay `i`.
    pub fn bay(&self, i: usize) -> f32 {
        (self.wide + self.pier) * (i as f32 + 0.5) + self.pier / 2.0 - self.long() / 2.0
    }

    /// Its piers and the wall over its arches, solid, about the middle of its
    /// foot at `at`, facing the front once turned by `turn`.
    pub fn piers(&self, at: [f32; 3], turn: Fp4, coat: Coat) -> Vec<Generator> {
        use crate::catalogue::items::util::turned;
        let place = |size: [f32; 3], v: [f32; 3]| {
            let mut part = firm(block(size, plus(at, turned(turn, v)), coat));
            part.transform.rotation = turn;
            part
        };
        let mut parts = Vec::new();
        for i in 0..=self.bays {
            let x = -self.long() / 2.0 + self.pier / 2.0 + i as f32 * (self.wide + self.pier);
            let size = [self.pier, self.top, self.thick];
            parts.push(place(size, [x, self.top / 2.0, 0.0]));
        }
        let crown = self.spring + self.wide / 2.0;
        for i in 0..self.bays {
            let high = self.top - crown - 0.05;
            let size = [self.wide + 0.02, high, self.thick - 0.01];
            parts.push(place(size, [self.bay(i), self.top - high / 2.0, 0.0]));
        }
        parts
    }

    /// Its arches: what fills their corners, their soffits, and a ring of
    /// `ring` on their front, drawn about the middle of its foot.
    pub fn arches(&self, fill: Coat, ring: Coat) -> Wrought {
        let r = self.wide / 2.0;
        let mut one = Wrought::new();
        let mut corner = arc([0.0, self.spring], r, [PI, 0.0], 15);
        corner.push([r, self.spring + r + 0.06]);
        corner.push([-r, self.spring + r + 0.06]);
        for z in [-0.5, 0.5] {
            one.sheet(fill, &corner, z * (self.thick - 0.02));
        }
        let soffit = arc([0.0, self.spring], r - 0.02, [0.0, PI], 13);
        one.strap(ring, &soffit, [0.05; 2], self.thick + 0.02, 0.0);
        let band = (self.wide * 0.11).clamp(0.12, 0.24);
        let face = arc([0.0, self.spring], r + band * 0.42, [0.0, PI], 13);
        one.strap(ring, &face, [band; 2], 0.10, -self.thick / 2.0 - 0.02);
        for side in [-1.0, 1.0] {
            one.block(
                ring,
                [band * 1.5, band * 0.8, 0.16],
                [
                    side * (r + band * 0.42),
                    self.spring - band * 0.3,
                    -self.thick / 2.0 - 0.02,
                ],
            );
        }
        let mut w = Wrought::new();
        for i in 0..self.bays {
            w.set(&one, [self.bay(i), 0.0, 0.0], id_quat());
        }
        w
    }
}
