//! Ground that is made for more than one land: a seat with room before it for
//! the visitor, a hill whose way up winds round it, and the far edge of a
//! country.

use super::{Draft, Perch, REACH, Seat, apart};
use crate::pds::LandShapeKind;
use crate::pds::types::Fp;

/// The steepest a street with houses along it climbs (rise over run): what
/// a house's footing still takes up.
pub(super) const STREET_CLIMB: f32 = 0.105;

/// The steepest a way without houses climbs: some ten degrees.
pub(super) const WAY_CLIMB: f32 = 0.17;

/// How much weather made ground has had: enough for crags at its sides.
const WORN: f32 = 0.45;

/// How far before a place a visitor lands, and the room behind them (m).
pub(super) const APRON: f32 = 56.0;

/// How far before a place's edge its road out begins: past the visitor, and
/// still on the ground made for them (m).
pub(super) const ROAD: f32 = 40.0;

/// How far behind its far edge a place's ground is still level (m).
const BEHIND: f32 = 10.0;

/// How long a line is (m).
pub(super) fn long(line: &[[f32; 2]]) -> f32 {
    line.windows(2).map(|pair| apart(pair[0], pair[1])).sum()
}

/// A line that winds round `middle`, drawn out `stretch` metres to either
/// side: from one `(turn, off)` to the other, a turn of nought being straight
/// ahead of the middle and a growing one going to the right.
pub(super) fn winding(
    middle: [f32; 2],
    stretch: f32,
    from: (f32, f32),
    to: (f32, f32),
    steps: usize,
) -> Vec<[f32; 2]> {
    (0..=steps)
        .map(|k| {
            let share = k as f32 / steps as f32;
            let turn = from.0 + (to.0 - from.0) * share;
            let off = from.1 + (to.1 - from.1) * share;
            [
                middle[0] + (stretch + off) * libm::sinf(turn),
                middle[1] - off * libm::cosf(turn),
            ]
        })
        .collect()
}

/// A hill for the landmark, and how one gets up it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mount {
    /// How high the ground at its foot lies over the sea, and how much
    /// higher its top is meant to stand (m); it stands lower where the way
    /// up would be too steep.
    pub foot: f32,
    pub up: f32,
    /// How far its top is drawn out to either side (m).
    pub stretch: f32,
    /// How far from its top's edge its sides run out (m).
    pub sides: f32,
    /// How far off the top's edge the way starts at the foot (m).
    pub out: f32,
    /// How wide the way's ground is, and whether houses line it.
    pub street: f32,
    pub lined: bool,
    /// Which side the way starts on.
    pub side: f32,
}

impl Mount {
    /// Where the way starts, as a turn from straight ahead.
    const START: f32 = std::f32::consts::PI - 0.72;
    /// Where it comes out on top: before the building's front, a little to
    /// the other side.
    const END: f32 = -std::f32::consts::PI + 0.42;

    /// The way round, without its height: outside the top's edge until its
    /// last stretch, which turns in.
    fn line(&self, at: [f32; 2], room: f32) -> Vec<[f32; 2]> {
        let (from, to) = (Self::START * self.side, Self::END * self.side);
        let beside = room + self.street * 0.5 + 3.0;
        let bend = from + (to - from) * 0.88;
        let mut line = winding(
            at,
            self.stretch,
            (from, room + self.out),
            (bend, beside),
            13,
        );
        line.push(
            winding(
                at,
                self.stretch,
                (from + (to - from) * 0.96, room + self.street * 0.3 + 2.0),
                (0.0, 0.0),
                1,
            )[0],
        );
        line
    }

    /// How far before its middle the ground at its foot has to begin, so
    /// that the way starts on it (m).
    pub(super) fn before(&self, room: f32) -> f32 {
        -(room + self.out) * libm::cosf(Self::START) + BEHIND + 5.0
    }
}

impl Draft {
    /// The radius of a perch's level ground (m).
    pub(super) fn room(&self) -> f32 {
        self.needs.landmark + 5.0
    }

    /// A seat with level ground before it, where a visitor lands,
    /// its sides running out over `sides` metres.
    pub(super) fn terrace(
        &mut self,
        middle: [f32; 2],
        half: [f32; 2],
        over: f32,
        sides: f32,
    ) -> Seat {
        let (hx, hz) = (half[0] + 5.0, half[1] + (APRON + BEHIND) * 0.5);
        let z = middle[1] + (APRON - BEHIND) * 0.5;
        // Once round inside its edge, so that its corners are level as well.
        let inset = hx.min(hz) * 0.5;
        let (x, dz) = (hx - inset, hz - inset);
        let ends = [
            [-x, -dz],
            [0.0, -dz],
            [x, -dz],
            [x, 0.0],
            [x, dz],
            [0.0, dz],
            [-x, dz],
            [-x, 0.0],
            [-x, -dz],
        ]
        .map(|p| [middle[0] + p[0], z + p[1]]);
        self.firm(&ends, 2.0 * inset + 8.0, sides, over);
        Seat {
            frame: self.frame.sub(middle, [0.0, -1.0]),
            half,
        }
    }

    /// Ground `over` metres above the sea, whatever lay there, under it or
    /// far over it: raised out of the sea first, then sunk to a known depth,
    /// and so its average is known, which a level goes by.
    pub(super) fn firm(&mut self, points: &[[f32; 2]], width: f32, sides: f32, over: f32) {
        // The weather makes a level wider than it is asked to be, by up to
        // half: here by a tenth either way. It also puts the land's own
        // grain on what lies beside, level or not: so a small pad, which
        // lies beside a larger one, has had none.
        let worn = if width < 30.0 { 0.0 } else { WORN };
        let width = width / (1.0 + 0.25 * worn);
        self.lay(LandShapeKind::Hill, points, width - 4.0, 1.5, 45.0)
            .weathered = Fp(0.0);
        self.lay(
            LandShapeKind::Bay,
            points,
            width * 0.9,
            width * 0.05 + 1.0,
            0.2,
        )
        .weathered = Fp(0.0);
        self.lay(LandShapeKind::Level, points, width, sides, over + 0.13)
            .weathered = Fp(worn);
    }

    /// The top of a hill made level again, after a way up cut into it, no
    /// wider than it is asked to be.
    pub(super) fn crown(&mut self, points: &[[f32; 2]], room: f32, over: f32) {
        self.firm(points, 2.0 * room - 2.0, 6.0, over);
    }

    /// Level ground from a place's middle, by its far edge, to where a way
    /// up begins.
    pub(super) fn approach(&mut self, from: [f32; 2], to: [f32; 2], wide: f32, over: f32) {
        let edge = from[1] - self.needs.place[1] * 0.62;
        let half = [from[0] + (to[0] - from[0]) * 0.2, edge.max(to[1])];
        self.firm(&[from, half, to], wide, 14.0, over);
    }

    /// Hills of some height all round `about`, one in each direction, none
    /// with its foot nearer than `clear`, nor on what `keep` names - points
    /// and how far round each: what fills a country to its edge.
    pub(super) fn knolls(
        &mut self,
        n: usize,
        about: [f32; 2],
        clear: f32,
        up: (f32, f32),
        keep: &[([f32; 2], f32)],
    ) {
        for k in 0..n {
            let turn = (k as f32 + self.roll.between(0.1, 0.9)) / n as f32 * std::f32::consts::TAU;
            let tall = self.roll.between(up.0, up.1);
            let sides = tall * self.roll.between(1.5, 3.4) + 12.0;
            let (far, long) = (self.roll.unit(), self.roll.between(0.0, 90.0));
            let lie = self.roll.between(0.0, std::f32::consts::TAU);
            let (dx, dz) = (libm::sinf(turn), -libm::cosf(turn));
            // As far out as the land goes that way.
            let edge = [(about[0], dx), (about[1], dz)]
                .into_iter()
                .map(|(at, d)| (REACH - 14.0 - at * d.signum()) / d.abs().max(0.05))
                .fold(f32::MAX, f32::min);
            let near = clear + sides * 0.8 + long * 0.5;
            if near < edge {
                let out = near + (edge - near) * far;
                let at = [about[0] + dx * out, about[1] + dz * out];
                let run = [long * 0.5 * libm::sinf(lie), long * 0.5 * libm::cosf(lie)];
                let ends = [
                    [at[0] - run[0], at[1] - run[1]],
                    [at[0] + run[0], at[1] + run[1]],
                ];
                let foot = sides + long * 0.5;
                if keep.iter().all(|&(p, round)| apart(p, at) > round + foot) {
                    self.hill(&ends, 14.0, sides, tall);
                }
            }
        }
    }

    /// The hill itself, its top level: before the ground at its foot, which
    /// cuts into it.
    pub(super) fn mount(&mut self, at: [f32; 2], mount: &mut Mount) {
        let room = self.room();
        let climb = if mount.lined { STREET_CLIMB } else { WAY_CLIMB };
        let most = long(&mount.line(at, room)) * climb;
        mount.up = mount.up.min(most);
        let ends = [
            [at[0] - mount.stretch, at[1]],
            [at[0] + mount.stretch, at[1]],
        ];
        self.hill(&ends, 2.0 * room + 10.0, mount.sides, mount.up);
        self.firm(&ends, 2.0 * room + 4.0, 13.0, mount.foot + mount.up);
    }

    /// The way up it, from the place whose middle is at `from`, whose ground
    /// is laid by now; and
    /// the ground on top that the landmark stands on, `aside` of its middle.
    pub(super) fn wind_up(
        &mut self,
        from: [f32; 2],
        at: [f32; 2],
        mount: &Mount,
        aside: f32,
    ) -> (Perch, Vec<[f32; 2]>) {
        let room = self.room();
        let line = mount.line(at, room);
        let sides = if mount.lined { 16.0 } else { 10.0 };
        self.approach(from, line[0], mount.street.max(20.0), mount.foot);
        // It comes out on ground as high as the top, beside it.
        let end = line[line.len() - 1];
        let stands = [at[0] + aside, at[1]];
        let on = [stands[0] - mount.side * room * 0.25, at[1] + room * 0.84];
        self.firm(&[end, on], 14.0, 9.0, mount.foot + mount.up);
        self.even(&line, mount.street, sides);
        let ends = [
            [at[0] - mount.stretch, at[1]],
            [at[0] + mount.stretch, at[1]],
        ];
        self.crown(&ends, room, mount.foot + mount.up);
        // Onto the top, and to before the building's steps.
        let mut way = line.clone();
        way.push(on);
        let way: Vec<[f32; 2]> = way.into_iter().map(|p| self.frame.out(p)).collect();
        let perch = Perch {
            frame: self.frame.sub(stands, [0.0, 1.0]),
            room,
            way: way.clone(),
        };
        (perch, way)
    }

    /// Ground `width` wide that rises evenly from its first point's height
    /// to its last's.
    pub(super) fn even(&mut self, points: &[[f32; 2]], width: f32, sides: f32) {
        // Without weather: see [`Self::firm`].
        self.lay(LandShapeKind::Ramp, points, width, sides, 0.0)
            .weathered = Fp(0.0);
    }

    /// A ridge along the country's edge, from one turn to another, as high as
    /// `up`: what the eye ends at.
    pub(super) fn far_ridge(&mut self, from: f32, to: f32, up: f32) {
        let mut line = Vec::new();
        for k in 0..5 {
            let turn = from + (to - from) * k as f32 / 4.0;
            let out = REACH * self.roll.between(0.86, 0.99);
            line.push([out * libm::sinf(turn), -out * libm::cosf(turn)]);
        }
        let sides = up * self.roll.between(1.9, 2.8) + 26.0;
        self.hill(&line, 18.0, sides, up);
    }
}
