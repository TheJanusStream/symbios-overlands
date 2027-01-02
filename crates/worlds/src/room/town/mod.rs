//! The place of a seeded world: its streets, its square, its houses and what
//! stands between them (#2117).
//!
//! A place is laid out on the ground its land made for it
//! ([`super::land::Seat`]), before anything is built: a [`PlaceKind`] has a
//! plan in a file of its own, and a plan speaks of a [`Site`] - "a street from
//! here to there", "a row of houses along it", "room for a building here" -
//! which keeps every lot off every other, off the streets, and on ground that
//! carries it. What stands on the lots is the theme's ([`style`]), and
//! [`dress`] turns the plan into the buildings and the sets of houses a
//! record holds.
//!
//! **Plans know no theme.** The village round its square is a Norse one, a
//! solarpunk one or an alien one by the houses its style answers with, so
//! ten plans and twenty-four themes make two hundred and forty places.
//!
//! Whoever writes a plan works in the seat's frame - `x` to the right, `z`
//! towards the visitor - and keeps to a few rules that the first pictures of
//! old worlds taught:
//!
//! * the visitor stands *in* something: before a street with houses on both
//!   sides, on a quay, at a gate - never on a meadow before one building;
//! * the way they look ends at the landmark, and the land rises behind it;
//! * houses stand close, in rows, their fronts to the way.

mod camp;
mod castle;
mod compound;
mod crossroads;
pub mod doorways;
pub mod dress;
mod farm;
mod harbour_front;
mod main_street;
pub mod paving;
mod remains;
mod ruins;
mod steps;
pub mod style;
mod village;
mod vista;

pub use vista::Brow;
pub mod waterside;

use super::land::{Frame, Land, Roll, Seat, apart, unit};
use super::layout::Layout;
use super::siting::TerrainProbe;
use crate::catalogue::{StreetFit, StreetKind};
use crate::seeded::{Aspect, PlaceKind, Recipe, Sliders};
use style::{Front, Style};
use waterside::Work;

/// How far off a street's edge a row of houses stands (m), its steps and
/// porches before it.
const SETBACK: f32 = 2.6;

/// How far a lot keeps off a street that is not its own, and off a square.
const CLEAR: f32 = 1.2;

/// The steepest ground a house stands on (rise over run).
const HOUSE_SLOPE: f32 = 0.24;

/// How far over the water its ground lies at the least (m).
const FREEBOARD: f32 = 1.2;

/// The most fields a place ploughs: as many as a world's ground is painted
/// with.
const MOST_FIELDS: usize = 4;

/// How wide the land's own ways are painted (m).
const LAND_WAY: f32 = 4.5;

/// The most houses a place has, those along the land's ways with them.
const MOST_HOUSES: usize = 88;

/// Ground something stands on: an oblong, its front ahead.
#[derive(Clone, Copy, Debug)]
pub struct Lot {
    pub frame: Frame,
    /// Half its width, and half its depth (m).
    pub half: [f32; 2],
}

impl Lot {
    /// Its four corners, world XZ, `more` metres past its edges.
    fn corners(&self, more: f32) -> [[f32; 2]; 4] {
        let [w, d] = [self.half[0] + more, self.half[1] + more];
        [[-w, -d], [w, -d], [w, d], [-w, d]].map(|p| self.frame.out(p))
    }

    /// Whether it comes nearer than `gap` to `other`: two oblongs lie apart
    /// where some side of one has all of the other past it.
    fn meets(&self, other: &Lot, gap: f32) -> bool {
        let past = |a: &Lot, b: &Lot| {
            let corners = b.corners(0.0).map(|p| a.frame.own(p));
            let [w, d] = [a.half[0] + gap, a.half[1] + gap];
            corners.iter().all(|p| p[0] >= w)
                || corners.iter().all(|p| p[0] <= -w)
                || corners.iter().all(|p| p[1] >= d)
                || corners.iter().all(|p| p[1] <= -d)
        };
        !past(self, other) && !past(other, self)
    }

    /// Discs that cover it, each `(middle, radius)`: for what is kept off by
    /// the round.
    pub fn discs(&self) -> Vec<([f32; 2], f32)> {
        let [w, d] = self.half;
        let (short, long) = (w.min(d).max(1.0), w.max(d));
        let count = (long / short).ceil() as usize;
        (0..count)
            .map(|k| {
                let step = long * ((2 * k + 1) as f32 / count as f32 - 1.0);
                let at = if w > d { [step, 0.0] } else { [0.0, step] };
                (self.frame.out(at), short * std::f32::consts::SQRT_2)
            })
            .collect()
    }

    /// How far `p` lies outside it (m); nought within.
    pub fn off(&self, p: [f32; 2]) -> f32 {
        let [x, z] = self.frame.own(p);
        let (dx, dz) = (
            (x.abs() - self.half[0]).max(0.0),
            (z.abs() - self.half[1]).max(0.0),
        );
        (dx * dx + dz * dz).sqrt()
    }
}

/// A way through the place.
#[derive(Clone, Debug)]
pub struct Street {
    /// World XZ.
    pub line: Vec<[f32; 2]>,
    pub width: f32,
    /// How wide its paving is painted (m): to the doors, where a theme's
    /// people pave so far.
    pub painted: f32,
    /// Paved, or trodden earth.
    pub paved: bool,
}

/// A house on its lot.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    pub lot: Lot,
    pub kind: StreetKind,
    pub fit: StreetFit,
}

/// Room for one building of the Catalogue.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub frame: Frame,
    /// The radius it may take (m).
    pub room: f32,
}

/// What a small thing is there for: [`dress`] finds the theme's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Use {
    /// In the middle of a square: a fountain, a well, a statue.
    Centre,
    /// Round a square: a stall, a table, a cart.
    Market,
    /// Beside a street: a lamp, a bench, a post.
    Wayside,
    /// A light beside the way to the place, each like the others.
    Light,
    /// Behind and between houses: wood, barrels, washing.
    Yard,
    /// On the edge of a broad street, along it: a wagon, a car.
    Kerb,
    /// Over a way, which goes through it: a gate, wires with lanterns. Its
    /// room is half the way's width.
    Arch,
    /// Somewhere to sleep: a hut, a shelter, a wagon.
    Hut,
    /// A sail on poles over a corner of a market.
    Sail,
    /// What they sit on, and look into the fire.
    Seat,
    /// What people sit round at night, as large as its room.
    Fire,
    /// One length of fence, wall or hedge, along its frame's sides.
    Fence,
}

/// Room for one small thing.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub stand: Stand,
    pub used: Use,
}

/// Where a visitor lands and what they look at.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    /// World XZ.
    pub at: [f32; 2],
    /// What they look at, world XZ.
    pub toward: [f32; 2],
    /// How the gate, the monument and the banner stand round them.
    pub layout: Layout,
    /// Whether the gate stands on the right.
    pub gate_right: bool,
}

impl Arrival {
    /// The way a visitor looks, a unit vector.
    fn way(&self) -> [f32; 2] {
        unit([self.toward[0] - self.at[0], self.toward[1] - self.at[1]])
    }
}

/// A place laid out.
#[derive(Clone, Debug)]
pub struct Town {
    pub streets: Vec<Street>,
    pub squares: Vec<Lot>,
    pub plots: Vec<Plot>,
    /// Houses of which some walls are left.
    pub broken: Vec<Plot>,
    /// Where the landmark stands: on its perch, or where the plan put it.
    pub landmark: Stand,
    /// Room for further buildings, the best first.
    pub stands: Vec<Stand>,
    /// Room at the water's edge for what is built for a shore, its front to
    /// the water.
    pub shore_stands: Vec<Stand>,
    pub things: Vec<Thing>,
    /// Trees in gardens and along ways: where, world XZ, and how large one
    /// is against its kind.
    pub trees: Vec<([f32; 2], f32)>,
    /// Ground under the plough.
    pub fields: Vec<Lot>,
    /// What is built and moored at the water: its quay, its piers, its boats.
    pub works: Vec<Work>,
    pub arrival: Arrival,
    /// The rise in the ground its arrival is on, where it wants one: the
    /// land's last shapes ([`crate::room::build`]).
    pub brow: Option<Brow>,
}

/// The ground a plan is laid out on, and what it has laid out so far.
#[derive(Clone)]
pub struct Site<'a> {
    pub probe: &'a TerrainProbe,
    pub land: &'a Land,
    pub seat: Seat,
    pub style: &'a Style,
    pub sliders: Sliders,
    pub roll: Roll,
    place: PlaceKind,
    /// The ground each thing laid out takes, and how far others keep off it.
    taken: Vec<(Lot, f32)>,
    streets: Vec<Street>,
    squares: Vec<Lot>,
    plots: Vec<Plot>,
    broken: Vec<Plot>,
    landmark: Option<Stand>,
    stands: Vec<Stand>,
    shore_stands: Vec<Stand>,
    things: Vec<Thing>,
    trees: Vec<([f32; 2], f32)>,
    fields: Vec<Lot>,
    works: Vec<Work>,
    /// How far one sees well in its climate (m).
    sight: f32,
    brow: Option<Brow>,
}

/// Which side of a line, seen along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const BOTH: [Self; 2] = [Self::Left, Self::Right];

    /// The unit vector out to it from a line that runs along `run`.
    fn out(self, run: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Right => [-run[1], run[0]],
            Self::Left => [run[1], -run[0]],
        }
    }

    /// The one across from it.
    fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// How houses stand along a way.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    /// How far down the line the first may start, and where the last ends (m).
    pub from: f32,
    pub to: f32,
    /// The gaps between two of them, at the least and at the most (m).
    pub gap: (f32, f32),
    /// The share of lots that are built on.
    pub filled: f32,
    /// How much further off the way a house may stand than its neighbour (m).
    pub ragged: f32,
    pub front: Front,
}

impl Row {
    /// Close houses along the whole of a way.
    pub fn close(front: Front) -> Self {
        Self {
            from: 0.0,
            to: f32::MAX,
            gap: (0.8, 2.4),
            filled: 1.0,
            ragged: 0.0,
            front,
        }
    }

    /// Houses with gardens between them.
    pub fn open(front: Front) -> Self {
        Self {
            gap: (3.0, 9.0),
            filled: 0.85,
            ragged: 2.0,
            ..Self::close(front)
        }
    }
}

/// A point `down` metres along `line`, and the way the line runs there; its
/// end past its end.
pub fn along(line: &[[f32; 2]], down: f32) -> ([f32; 2], [f32; 2]) {
    let mut left = down.max(0.0);
    let mut last = ([0.0, 0.0], [0.0, -1.0]);
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = apart(a, b);
        if length <= 1e-4 {
            continue;
        }
        let run = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        if left <= length {
            return ([a[0] + run[0] * left, a[1] + run[1] * left], run);
        }
        left -= length;
        last = (b, run);
    }
    last
}

/// How long `line` is (m).
pub fn length(line: &[[f32; 2]]) -> f32 {
    line.windows(2).map(|pair| apart(pair[0], pair[1])).sum()
}

impl<'a> Site<'a> {
    /// The seat's point `p`, in the world.
    pub fn out(&self, p: [f32; 2]) -> [f32; 2] {
        self.seat.frame.out(p)
    }

    /// A frame at the seat's point `at`, looking along its `ahead`.
    pub fn frame(&self, at: [f32; 2], ahead: [f32; 2]) -> Frame {
        self.seat.frame.sub(at, ahead)
    }

    fn take(&mut self, lot: Lot, clear: f32) {
        self.taken.push((lot, clear));
    }

    /// A street through `points` of the seat, `width` wide. It ends where the
    /// ground falls away under it.
    pub fn street(&mut self, points: &[[f32; 2]], width: f32, paved: bool) -> Vec<[f32; 2]> {
        let line: Vec<[f32; 2]> = points.iter().map(|&p| self.out(p)).collect();
        let line = self.sound(line);
        self.way(line, width, paved)
    }

    /// The longest stretch of `line` that can be walked dry, from which of its
    /// steps of four metres to which, and how many it has.
    fn stretch(&self, line: &[[f32; 2]]) -> (usize, usize, usize) {
        let steps = (length(line) / 4.0) as usize;
        let height = |k: usize| self.probe.height_between(along(line, k as f32 * 4.0).0);
        let dry = self.probe.water_y() + 0.6;
        // The one that runs, and the longest there was.
        let (mut from, mut best) = (0, (0, 0));
        for k in 0..=steps {
            let here = height(k);
            let steep = k >= 2 && (here - height(k - 2)).abs() > 0.24 * 8.0;
            if steep || here < dry {
                from = k + usize::from(here < dry);
            }
            if k + best.0 > best.1 + from {
                best = (from, k);
            }
        }
        (best.0, best.1, steps)
    }

    /// Whether all of `line` can be walked dry.
    fn walked(&self, line: &[[f32; 2]]) -> bool {
        let (from, to, steps) = self.stretch(line);
        (from, to) == (0, steps)
    }

    /// `line` as far as it can be walked: nearly always all of it.
    fn sound(&self, line: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
        let (from, to, steps) = self.stretch(&line);
        if (from, to) == (0, steps) {
            return line;
        }
        let ends = [from, to.max(from + 1)].map(|k| k as f32 * 4.0);
        let mut kept = vec![along(&line, ends[0]).0];
        let mut down = 0.0;
        for pair in line.windows(2) {
            down += apart(pair[0], pair[1]);
            if down > ends[0] + 1.0 && down < ends[1] - 1.0 {
                kept.push(pair[1]);
            }
        }
        kept.push(along(&line, ends[1]).0);
        kept
    }

    /// Where the visitor stands before a street that begins at `start` and
    /// runs along `run`, world XZ: `far` metres off, or nearer where the
    /// ground falls away there.
    fn before(&self, start: [f32; 2], run: [f32; 2], far: f32) -> [f32; 2] {
        let at = |share: f32| [0, 1].map(|i| start[i] - run[i] * far * share);
        [1.0, 0.8, 0.62, 0.46]
            .map(at)
            .into_iter()
            .find(|&p| {
                let ground = self.probe.footprint(p, 4.0);
                ground.above_water > 1.0 && ground.steepest < 0.2 && self.walked(&[p, start])
            })
            .unwrap_or_else(|| at(0.32))
    }

    /// A street along `line`, world XZ.
    pub fn way(&mut self, line: Vec<[f32; 2]>, width: f32, paved: bool) -> Vec<[f32; 2]> {
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let run = [b[0] - a[0], b[1] - a[1]];
            let long = apart(a, b);
            if long > 1e-3 {
                let middle = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                let lot = Lot {
                    frame: Frame::new(middle, run),
                    half: [width * 0.5, long * 0.5],
                };
                self.take(lot, CLEAR);
            }
        }
        let apron = if paved { self.style.look.apron } else { 0.0 };
        self.streets.push(Street {
            line: line.clone(),
            width,
            painted: width + 2.0 * apron,
            paved,
        });
        line
    }

    /// A square round the seat's point `at`, `half` to its sides and back.
    pub fn square(&mut self, at: [f32; 2], half: [f32; 2]) -> Lot {
        let lot = Lot {
            frame: self.frame(at, [0.0, -1.0]),
            half,
        };
        self.squares.push(lot);
        self.take(lot, CLEAR);
        lot
    }

    /// Keeps `lot` for something the plan does not lay out itself.
    pub fn keep(&mut self, lot: Lot) {
        self.take(lot, 0.0);
    }

    /// Whether `lot` is free, on ground that carries a building.
    fn free(&self, lot: &Lot) -> bool {
        self.taken
            .iter()
            .all(|(other, clear)| !lot.meets(other, *clear))
            && self.carries(lot)
    }

    /// Whether the ground under `lot` is level and dry enough.
    fn carries(&self, lot: &Lot) -> bool {
        let reach = (lot.half[0] * lot.half[0] + lot.half[1] * lot.half[1]).sqrt();
        let depth = crate::foundation::required_depth(reach) + crate::foundation::MEMBER_SINK;
        let ground = self.probe.footprint(lot.frame.at, reach);
        ground.relief * 1.5 <= depth
            && ground.steepest <= HOUSE_SLOPE
            && ground.above_water >= FREEBOARD
            && lot
                .frame
                .at
                .iter()
                .all(|v| v.abs() + reach <= self.probe.half_extent() - 8.0)
    }

    /// A row of houses along `line` (world XZ), `width` wide, on `side`:
    /// each with its front to it, as close as `row` has them, wherever the
    /// ground is free. How many stand.
    pub fn row(&mut self, line: &[[f32; 2]], width: f32, side: Side, row: Row) -> usize {
        let end = length(line).min(row.to);
        let (mut at, mut stood) = (row.from, 0);
        // Every lot takes the same dice whether it is built on or not.
        while at < end {
            let house = self.style.house(row.front, self.sliders, &mut self.roll);
            let gap = self.roll.between(row.gap.0, row.gap.1) * self.style.look.airy;
            let back = self.roll.between(0.0, row.ragged.max(1e-3));
            let built = self.roll.chance(row.filled);
            let half = [house.fit.frontage_m() * 0.5, house.fit.depth_m() * 0.5];
            if !built {
                at += half[0] * 2.0 + gap;
                continue;
            }
            // Down the line until it fits, or the way ends.
            let mut found = None;
            while at + half[0] * 2.0 <= end + 1.0 {
                let (spot, run) = along(line, at + half[0]);
                let out = side.out(run);
                let off = width * 0.5 + SETBACK + half[1] + back;
                let lot = Lot {
                    frame: Frame::new(
                        [spot[0] + out[0] * off, spot[1] + out[1] * off],
                        [-out[0], -out[1]],
                    ),
                    half,
                };
                if self.free(&lot) {
                    found = Some(lot);
                    break;
                }
                at += 1.5;
            }
            let Some(lot) = found else {
                break;
            };
            self.take(lot, 0.6);
            self.plots.push(Plot {
                lot,
                kind: house.kind,
                fit: house.fit,
            });
            stood += 1;
            at += half[0] * 2.0 + gap;
        }
        stood
    }

    /// One house of a kind a plan asks for itself, at the seat's point `at`,
    /// its front along `ahead`, where the ground is free.
    pub fn house_at(
        &mut self,
        at: [f32; 2],
        ahead: [f32; 2],
        kind: StreetKind,
        fit: StreetFit,
    ) -> bool {
        let lot = Lot {
            frame: self.frame(at, ahead),
            half: [fit.frontage_m() * 0.5, fit.depth_m() * 0.5],
        };
        let free = self.free(&lot);
        if free {
            self.take(lot, 0.6);
            self.plots.push(Plot { lot, kind, fit });
        }
        free
    }

    /// Rows round a square, their fronts to it.
    pub fn round_square(&mut self, square: Lot, row: Row) {
        let [w, d] = square.half;
        let corners = [[-w, d], [-w, -d], [w, -d], [w, d]].map(|p| square.frame.out(p));
        for k in 0..4 {
            let line = [corners[k], corners[(k + 1) % 4]];
            // The square lies on one hand of every side; the houses go on
            // the other.
            let run = unit([line[1][0] - line[0][0], line[1][1] - line[0][1]]);
            let middle = [
                (line[0][0] + line[1][0]) * 0.5,
                (line[0][1] + line[1][1]) * 0.5,
            ];
            let right = Side::Right.out(run);
            let probe = [middle[0] + right[0], middle[1] + right[1]];
            let side = if square.off(probe) > 0.0 {
                Side::Right
            } else {
                Side::Left
            };
            self.row(&line, 0.0, side, row);
        }
    }

    /// Room for a building of the Catalogue at the seat's point `at`, looking
    /// along `ahead`, up to `most` across its middle: as much as there is, if
    /// that is `least` or more.
    pub fn stand(&mut self, at: [f32; 2], ahead: [f32; 2], least: f32, most: f32) -> Option<Stand> {
        let frame = self.frame(at, ahead);
        let mut room = most;
        while room >= least {
            let lot = Lot {
                frame,
                half: [room * 0.86; 2],
            };
            if self.free(&lot) {
                self.take(lot, 0.5);
                let stand = Stand { frame, room };
                self.stands.push(stand);
                return Some(stand);
            }
            room -= 0.75;
        }
        None
    }

    /// The landmark at the seat's point `at`, looking along `ahead`, where
    /// the land made no perch for it.
    pub fn landmark(&mut self, at: [f32; 2], ahead: [f32; 2]) {
        let stand = Stand {
            frame: self.frame(at, ahead),
            room: self.style.landmark.radius,
        };
        let lot = Lot {
            frame: stand.frame,
            half: [stand.room * 0.92; 2],
        };
        self.take(lot, 1.5);
        self.landmark = Some(stand);
    }

    /// Whether the landmark goes on a perch of the land's.
    pub fn perched(&self) -> bool {
        !self.land.perches.is_empty() && self.style.perched
    }

    /// Room for something small at the seat's point `at`; on a square or
    /// beside a way, where it keeps off nothing but other things.
    pub fn thing(&mut self, at: [f32; 2], ahead: [f32; 2], room: f32, used: Use) {
        let frame = self.frame(at, ahead);
        self.thing_at(frame, room, used);
    }

    /// [`Self::thing`] in the world.
    pub fn thing_at(&mut self, frame: Frame, room: f32, used: Use) {
        let near_other = self
            .things
            .iter()
            .any(|other| apart(other.stand.frame.at, frame.at) < other.stand.room + room);
        let in_house = self
            .plots
            .iter()
            .any(|plot| plot.lot.off(frame.at) < room.min(1.2));
        let in_building = self
            .stands
            .iter()
            .chain(&self.landmark)
            .any(|stand| apart(stand.frame.at, frame.at) < stand.room + room);
        let dry = self.probe.height_between(frame.at) > self.probe.water_y() + 0.8;
        // A lane one walks is kept free of all but what goes over it.
        let mut lanes = self.streets.iter().filter(|way| way.width < paving::WIDE);
        let on_a_lane = used != Use::Arch
            && lanes.any(|way| {
                way.line.windows(2).any(|run| {
                    super::paths::off_segment(frame.at, run[0], run[1]) < room.max(1.7) + 0.1
                })
            });
        if !near_other && !in_house && !in_building && dry && !on_a_lane {
            self.things.push(Thing {
                stand: Stand { frame, room },
                used,
            });
        }
    }

    /// Lamps and benches down both sides of `line`, one side after the other.
    pub fn wayside(&mut self, line: &[[f32; 2]], width: f32, stride: f32) {
        let end = length(line);
        let mut at = self.roll.between(0.3, 0.8) * stride;
        let mut side = Side::Left;
        while at < end - 3.0 {
            let (spot, run) = along(line, at);
            let out = side.out(run);
            let off = width * 0.5 + 0.9;
            let frame = Frame::new(
                [spot[0] + out[0] * off, spot[1] + out[1] * off],
                [-out[0], -out[1]],
            );
            // Not on another way that crosses here.
            let on_way = self
                .taken
                .iter()
                .filter(|(_, clear)| *clear == CLEAR)
                .any(|(lot, _)| lot.off(frame.at) < 0.4);
            if !on_way {
                self.thing_at(frame, 0.9, Use::Wayside);
            }
            side = if side == Side::Left {
                Side::Right
            } else {
                Side::Left
            };
            at += stride * self.roll.between(0.8, 1.25);
        }
    }

    /// What stands on the edges of a broad street, along it, `stride` metres
    /// apart on either side; nothing on one too narrow to pass it.
    pub fn kerbs(&mut self, line: &[[f32; 2]], width: f32, stride: f32) {
        if width < 7.0 {
            return;
        }
        let end = length(line);
        for side in Side::BOTH {
            let mut at = self.roll.between(0.4, 1.2) * stride;
            while at < end - 6.0 {
                let (spot, run) = along(line, at);
                let out = side.out(run);
                let (off, turn) = (width * 0.5 - 1.5, self.roll.near(0.0, 0.12));
                let frame = Frame::new(
                    [spot[0] + out[0] * off, spot[1] + out[1] * off],
                    [run[0] + out[0] * turn, run[1] + out[1] * turn],
                );
                if !self.held(frame.at, 1.5) {
                    self.thing_at(frame, 2.4, Use::Kerb);
                }
                at += stride * self.roll.between(0.7, 1.6);
            }
        }
    }

    /// What the style hangs over a way, `down` metres along `line`: nothing,
    /// where it hangs none.
    pub fn arch(&mut self, line: &[[f32; 2]], width: f32, down: f32) {
        let (spot, run) = along(line, down);
        if self.style.arch().is_some() {
            let frame = Frame::new(spot, [-run[0], -run[1]]);
            self.thing_at(frame, width * 0.5, Use::Arch);
        }
    }

    /// The style's fence along `line`, world XZ, its front to the right of
    /// it; open where a way goes through, and where something stands.
    pub fn fence(&mut self, line: &[[f32; 2]]) {
        let Some(entry) = self.style.fence() else {
            return;
        };
        let half = entry.footprint().clearance;
        let end = length(line);
        let mut at = half;
        while at <= end - half * 0.8 {
            let (spot, run) = along(line, at);
            let blocked = self.taken.iter().any(|(lot, _)| lot.off(spot) < half * 0.9)
                || self
                    .things
                    .iter()
                    .any(|other| apart(other.stand.frame.at, spot) < other.stand.room + half * 0.4);
            let ground = self.probe.footprint(spot, half);
            if !blocked && ground.above_water > 0.6 && ground.steepest < 0.3 {
                self.things.push(Thing {
                    stand: Stand {
                        frame: Frame::new(spot, Side::Right.out(run)),
                        // Lengths stand end to end.
                        room: half * 0.5,
                    },
                    used: Use::Fence,
                });
            }
            at += half * 1.94;
        }
    }

    /// Ground under the plough round the seat's point `at`, its strips along
    /// `run`, half as long and as deep as `half` says: at that size or
    /// smaller, where the land is level, dry and free.
    pub fn field(&mut self, at: [f32; 2], run: [f32; 2], half: [f32; 2]) -> bool {
        let frame = self.frame(at, [run[1], -run[0]]);
        for share in [1.0, 0.82, 0.66, 0.5] {
            let lot = Lot {
                frame,
                half: [half[0] * share, half[1] * share],
            };
            if self.taken.iter().all(|(other, _)| !lot.meets(other, 2.0)) && self.sown(&lot) {
                self.take(lot, 1.0);
                self.fields.push(lot);
                return true;
            }
        }
        false
    }

    /// Whether the ground under `lot` can be ploughed: read every few
    /// metres, dry, inside the world and nowhere steeper than a horse pulls.
    fn sown(&self, lot: &Lot) -> bool {
        let steps = lot.half.map(|half| (half / 5.0).ceil().max(1.0) as i32);
        let edge = self.probe.half_extent() - 10.0;
        (-steps[0]..=steps[0]).all(|i| {
            (-steps[1]..=steps[1]).all(|j| {
                let p = lot.frame.out([
                    lot.half[0] * i as f32 / steps[0] as f32,
                    lot.half[1] * j as f32 / steps[1] as f32,
                ]);
                let ground = self.probe.footprint(p, 3.0);
                p[0].abs().max(p[1].abs()) < edge
                    && ground.above_water > 0.8
                    && ground.steepest < 0.16
            })
        })
    }

    /// Fruit trees in rows on `half` round the seat's point `at`, `gap`
    /// metres apart.
    pub fn orchard(&mut self, at: [f32; 2], half: [f32; 2], gap: f32) {
        let count = half.map(|half| (half / gap).floor() as i32);
        for i in -count[0]..=count[0] {
            for j in -count[1]..=count[1] {
                let size = self.roll.between(0.5, 0.66);
                let spot = self.out([at[0] + i as f32 * gap, at[1] + j as f32 * gap]);
                self.tree(spot, size);
            }
        }
    }

    /// One house of `kind` at the seat's point `at`, its front `ahead`, if
    /// the ground there is free.
    pub fn house(
        &mut self,
        at: [f32; 2],
        ahead: [f32; 2],
        kind: StreetKind,
        fit: StreetFit,
    ) -> bool {
        let fit = fit.snapped(kind);
        let lot = Lot {
            frame: self.frame(at, ahead),
            half: [fit.frontage_m() * 0.5, fit.depth_m() * 0.5],
        };
        let free = self.free(&lot);
        if free {
            self.take(lot, 0.6);
            self.plots.push(Plot { lot, kind, fit });
        }
        free
    }

    /// Trees in two rows on a broad street itself, a step in from its edges.
    pub fn boulevard(&mut self, line: &[[f32; 2]], width: f32, stride: f32) {
        let end = length(line);
        let mut at = stride * 0.8;
        while at < end - 4.0 {
            let (spot, run) = along(line, at);
            for side in Side::BOTH {
                let out = side.out(run);
                let (off, size) = (width * 0.5 - 0.7, self.roll.between(0.42, 0.56));
                let tree = [spot[0] + out[0] * off, spot[1] + out[1] * off];
                let clear = self
                    .things
                    .iter()
                    .all(|thing| apart(thing.stand.frame.at, tree) > thing.stand.room + 0.8);
                if clear && !self.held(tree, 2.2) {
                    self.trees.push((tree, size));
                }
            }
            at += stride;
        }
    }

    /// Whether `p` lies within `more` metres of something that is no way and
    /// no square: what stands at the arrival, the landmark, a building, a
    /// house.
    fn held(&self, p: [f32; 2], more: f32) -> bool {
        self.taken
            .iter()
            .any(|(lot, clear)| *clear != CLEAR && lot.off(p) < more)
    }

    /// Whether `p` lies on a way or a square, or within `more` metres of one.
    fn on_way(&self, p: [f32; 2], more: f32) -> bool {
        self.taken
            .iter()
            .any(|(lot, clear)| *clear == CLEAR && lot.off(p) < more)
    }

    /// A shelter at the seat's point `at`, looking along `ahead`, where there
    /// is room for it: whether there was.
    pub fn hut(&mut self, at: [f32; 2], ahead: [f32; 2], room: f32) -> bool {
        let lot = Lot {
            frame: self.frame(at, ahead),
            half: [room * 0.66; 2],
        };
        let near =
            |other: &Thing| apart(other.stand.frame.at, lot.frame.at) < other.stand.room + room;
        let free = self.free(&lot) && !self.things.iter().any(near);
        if free {
            self.thing_at(lot.frame, room, Use::Hut);
            self.take(lot, 0.3);
        }
        free
    }

    /// The arrival at `landing`, looking at `toward`, both of the world:
    /// keeps the ground its gate, its monument and its banner stand on, so
    /// that houses come as near as they may.
    pub fn arrival(
        &mut self,
        landing: [f32; 2],
        toward: [f32; 2],
        layout: Layout,
        gate_right: bool,
    ) -> Arrival {
        let way = unit([toward[0] - landing[0], toward[1] - landing[1]]);
        let stands = layout.stands(landing, way, gate_right, &self.style.court);
        for (at, clear) in stands.all() {
            self.take(
                Lot {
                    frame: Frame::new(at, way),
                    half: [clear * 0.95; 2],
                },
                0.4,
            );
        }
        // Nor does a trunk stand between them and what they are shown.
        for (at, _) in stands.all() {
            let (x, z) = (at[0] - landing[0], at[1] - landing[1]);
            let sight = Lot {
                frame: Frame::new([landing[0] + x * 0.5, landing[1] + z * 0.5], [x, z]),
                half: [0.8, apart(at, landing) * 0.5],
            };
            self.take(sight, 0.4);
        }
        // And the steps before the visitor, whether a street runs there or
        // not.
        let before = Lot {
            frame: Frame::new([landing[0] + way[0] * 7.0, landing[1] + way[1] * 7.0], way),
            half: [2.2, 11.0],
        };
        self.take(before, CLEAR);
        Arrival {
            at: landing,
            toward,
            layout,
            gate_right,
        }
    }

    /// Something beside every few houses: behind them, or at a corner.
    pub fn yards(&mut self, share: f32) {
        for k in 0..self.plots.len() {
            let (take, side, back) = (
                self.roll.chance(share),
                self.roll.side(),
                self.roll.between(0.2, 0.9),
            );
            let lot = self.plots[k].lot;
            if !take {
                continue;
            }
            let at = [side * (lot.half[0] + 1.7), lot.half[1] * back];
            let frame = lot.frame.sub(at, [side, 0.0]);
            let near = self.plots.iter().any(|plot| plot.lot.off(frame.at) < 1.3)
                || self
                    .taken
                    .iter()
                    .filter(|(_, clear)| *clear == CLEAR)
                    .any(|(lot, _)| lot.off(frame.at) < 1.3);
            if !near {
                self.thing_at(frame, 1.4, Use::Yard);
            }
        }
    }

    /// A tree at the world's point `at`, `size` of its kind, where it stands
    /// in no house, on no way, in no other's crown, and before nobody's eyes.
    pub fn tree(&mut self, at: [f32; 2], size: f32) {
        let free = self.taken.iter().all(|(lot, clear)| {
            let off = lot.off(at);
            off > if *clear == CLEAR { 2.2 } else { 1.6 }
        }) && self.trees.iter().all(|(other, _)| apart(*other, at) > 6.0)
            && self
                .things
                .iter()
                .all(|thing| apart(thing.stand.frame.at, at) > thing.stand.room + 0.8);
        let ground = self.probe.footprint(at, 1.5);
        if free && ground.above_water > 0.8 && ground.steepest < 0.5 {
            self.trees.push((at, size));
        }
    }

    /// Trees in the gardens behind `share` of the houses, and in the gaps
    /// between them.
    pub fn gardens(&mut self, share: f32) {
        self.gardens_from(0, share);
    }

    /// [`Self::gardens`] behind the houses from the `first` on.
    fn gardens_from(&mut self, first: usize, share: f32) {
        for k in first..self.plots.len() {
            let lot = self.plots[k].lot;
            for side in [-1.0, 1.0] {
                let (take, x, z, size) = (
                    self.roll.chance(share),
                    self.roll.between(0.2, 1.3),
                    self.roll.between(3.0, 9.0),
                    self.roll.between(0.5, 0.9),
                );
                if take {
                    self.tree(
                        lot.frame.out([side * lot.half[0] * x, lot.half[1] + z]),
                        size,
                    );
                }
            }
        }
    }

    /// Trees down both sides of `line`, `stride` metres apart, wherever no
    /// house stands.
    pub fn avenue(&mut self, line: &[[f32; 2]], width: f32, stride: f32) {
        let end = length(line);
        let mut at = stride * 0.5;
        while at < end {
            let (spot, run) = along(line, at);
            for side in Side::BOTH {
                let out = side.out(run);
                let (off, size) = (
                    width * 0.5 + self.roll.between(2.6, 3.4),
                    self.roll.between(0.6, 0.85),
                );
                self.tree([spot[0] + out[0] * off, spot[1] + out[1] * off], size);
            }
            at += stride;
        }
    }

    /// Joins the start of each of the land's ways to the nearest street of
    /// the place, where nothing stands between them.
    fn join_ways(&mut self, landing: [f32; 2]) {
        let starts: Vec<[f32; 2]> = self
            .land
            .all_ways()
            .filter(|way| way.len() > 1)
            .map(|way| way[0])
            .collect();
        let own = starts.len();
        for start in starts {
            let mut spots = vec![landing];
            for street in &self.streets[own..] {
                let steps = (length(&street.line) / 6.0) as usize + 1;
                spots.extend((0..=steps).map(|k| along(&street.line, k as f32 * 6.0).0));
            }
            spots.sort_by(|a, b| apart(*a, start).total_cmp(&apart(*b, start)));
            let open = |spot: &[f32; 2]| {
                let steps = (apart(*spot, start) / 2.0) as usize + 1;
                self.walked(&[*spot, start])
                    && (0..=steps).all(|k| {
                        let share = k as f32 / steps as f32;
                        let p = [0, 1].map(|i| spot[i] + (start[i] - spot[i]) * share);
                        self.plots
                            .iter()
                            .chain(&self.broken)
                            .all(|plot| plot.lot.off(p) > 2.0)
                            && self
                                .stands
                                .iter()
                                .chain(&self.landmark)
                                .all(|stand| apart(stand.frame.at, p) > stand.room)
                    })
            };
            let to = spots.iter().take(60).find(|spot| open(spot));
            if let Some(&to) = to.filter(|to| (4.0..90.0).contains(&apart(**to, start))) {
                self.way(vec![to, start], 3.6, false);
            }
        }
    }

    /// Houses along the ways the land widened for them, and a light now and
    /// then along every way of the land's.
    fn line_ways(&mut self) {
        let filled = match self.place {
            // These have no street of houses to go on with, and ruins see to
            // theirs themselves.
            PlaceKind::Camp | PlaceKind::Farm | PlaceKind::Compound | PlaceKind::Ruins => 0.0,
            _ => 0.5 + 0.5 * self.sliders.settled,
        };
        let land = self.land;
        let first = self.plots.len();
        for (line, _) in land.lined.iter().filter(|_| filled > 0.0) {
            // Some fourteen metres a house, on either side.
            let left = MOST_HOUSES.saturating_sub(self.plots.len()) as f32;
            let row = Row {
                from: 10.0,
                to: (left * 7.0).min(length(line) - 6.0),
                gap: (0.9, 7.5 - 5.0 * self.sliders.settled),
                filled,
                ragged: 0.8,
                front: Front::Street,
            };
            for side in Side::BOTH {
                self.row(line, LAND_WAY, side, row);
            }
        }
        for way in land.perches.iter().map(|perch| &perch.way) {
            self.wayside(way, LAND_WAY, 32.0);
        }
        self.gardens_from(first, 0.3);
    }

    fn done(mut self, arrival: Arrival) -> Town {
        self.join_ways(arrival.at);
        self.line_ways();
        // Seen whole from outside, or from the midst of it as the plan has it.
        let (arrival, leads) = match self.outlook() {
            Some((arrival, leads)) => (arrival, Some(leads)),
            // In the midst of it there is something to see already, as a rule.
            None => {
                let arrival = self.opened(arrival);
                let leads = self.bare(&arrival).then(|| self.road_ahead(&arrival));
                (arrival, leads)
            }
        };
        self.hamlets();
        // Nothing small stands at the visitor's elbow, nor between them and
        // the eye that looks over their shoulder: from there a lamp post is
        // as tall as the mountain behind it.
        let way = arrival.way();
        self.things.retain(|thing| {
            let [x, z] = [0, 1].map(|k| thing.stand.frame.at[k] - arrival.at[k]);
            let (ahead, beside) = (x * way[0] + z * way[1], x * way[1] - z * way[0]);
            matches!(thing.used, Use::Arch | Use::Hut | Use::Fence)
                || !(-11.0..7.5).contains(&ahead)
                || beside.abs() > 5.5
        });
        // Nor a crown before their eyes, or before what they are shown.
        let shown = arrival
            .layout
            .stands(arrival.at, way, arrival.gate_right, &self.style.court)
            .all();
        self.trees.retain(|&(tree, _)| {
            let (x, z) = (tree[0] - arrival.at[0], tree[1] - arrival.at[1]);
            let (ahead, beside) = (x * way[0] + z * way[1], x * way[1] - z * way[0]);
            let near = (-13.0..5.0).contains(&ahead) && beside.abs() < 6.0;
            // As near a line of sight as a crown reaches.
            let hides = shown.iter().any(|&(at, _)| {
                let far = apart(at, arrival.at).max(1.0);
                let run = [0, 1].map(|k| (at[k] - arrival.at[k]) / far);
                let along = x * run[0] + z * run[1];
                (0.0..far).contains(&along) && (x * run[1] - z * run[0]).abs() < 3.5
            });
            !near && !hides
        });
        if let Some(leads) = leads {
            self.welcome(&arrival, &leads);
        }
        let landmark = if self.perched() {
            let perch = &self.land.perches[0];
            Stand {
                frame: perch.frame,
                room: perch.room,
            }
        } else {
            self.landmark
                .expect("a plan stands the landmark no perch takes")
        };
        Town {
            streets: self.streets,
            squares: self.squares,
            plots: self.plots,
            broken: self.broken,
            landmark,
            stands: self.stands,
            shore_stands: self.shore_stands,
            things: self.things,
            trees: self.trees,
            fields: self.fields,
            works: self.works,
            arrival,
            brow: self.brow,
        }
    }
}

/// How far the place `recipe` says reaches from its middle, to either side,
/// and ahead and back (m): what its land levels for it.
pub fn reach(recipe: &Recipe, style: &Style) -> [f32; 2] {
    match recipe.place {
        PlaceKind::Village => village::reach(recipe.sliders, style),
        PlaceKind::MainStreet => main_street::reach(recipe.sliders, style),
        PlaceKind::Steps => steps::reach(recipe.land, recipe.sliders, style),
        PlaceKind::HarbourFront => harbour_front::reach(recipe.sliders, style),
        PlaceKind::Castle => castle::reach(recipe.sliders, style),
        PlaceKind::Crossroads => crossroads::reach(recipe.sliders, style),
        PlaceKind::Compound => compound::reach(recipe.sliders, style),
        PlaceKind::Camp => camp::reach(recipe.sliders, style),
        PlaceKind::Farm => farm::reach(recipe.sliders, style),
        PlaceKind::Ruins => ruins::reach(recipe.sliders, style),
    }
}

/// The place `recipe` says, laid out on `land`'s first seat.
pub fn plan(recipe: &Recipe, land: &Land, probe: &TerrainProbe, style: &Style) -> Town {
    let mut site = Site {
        probe,
        land,
        seat: land.seats[0],
        style,
        sliders: recipe.sliders,
        roll: Roll::new(recipe.seed_of(Aspect::Place)),
        place: recipe.place,
        taken: Vec::new(),
        streets: Vec::new(),
        squares: Vec::new(),
        plots: Vec::new(),
        broken: Vec::new(),
        landmark: None,
        stands: Vec::new(),
        shore_stands: Vec::new(),
        things: Vec::new(),
        trees: Vec::new(),
        fields: Vec::new(),
        works: Vec::new(),
        sight: vista::sight(recipe.biome),
        brow: None,
    };
    // The land's own ways first: nothing is built on them.
    for way in land.all_ways().filter(|way| way.len() > 1) {
        site.way(way.clone(), LAND_WAY, false);
    }
    for (k, perch) in land.perches.iter().enumerate() {
        site.keep(Lot {
            frame: perch.frame,
            half: [perch.room; 2],
        });
        // The landmark has the best; a building of the theme's stands on
        // each that is left.
        if k > 0 || !style.perched {
            site.stands.push(Stand {
                frame: perch.frame,
                room: perch.room,
            });
        }
    }
    match recipe.place {
        PlaceKind::Village => village::plan(site),
        PlaceKind::MainStreet => main_street::plan(site),
        PlaceKind::Steps => steps::plan(site),
        PlaceKind::HarbourFront => harbour_front::plan(site),
        PlaceKind::Castle => castle::plan(site),
        PlaceKind::Crossroads => crossroads::plan(site),
        PlaceKind::Compound => compound::plan(site),
        PlaceKind::Camp => camp::plan(site),
        PlaceKind::Farm => farm::plan(site),
        PlaceKind::Ruins => ruins::plan(site),
    }
}

#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod proof;

#[cfg(test)]
mod tests {
    use super::*;

    fn lot(at: [f32; 2], ahead: [f32; 2], half: [f32; 2]) -> Lot {
        Lot {
            frame: Frame::new(at, ahead),
            half,
        }
    }

    /// Two oblongs meet where they lie over each other, turned or not, and
    /// where they come nearer than the gap; not where only the circles round
    /// them do.
    #[test]
    fn lots_meet_as_oblongs() {
        let long = lot([0.0, 0.0], [0.0, -1.0], [20.0, 4.0]);
        assert!(long.meets(&lot([0.0, 7.0], [0.0, -1.0], [5.0, 5.0]), 0.0));
        assert!(!long.meets(&lot([0.0, 10.0], [0.0, -1.0], [5.0, 5.0]), 0.5));
        assert!(long.meets(&lot([0.0, 9.6], [0.0, -1.0], [5.0, 5.0]), 1.0));
        // Turned by an eighth: its corner reaches in.
        assert!(long.meets(&lot([0.0, 10.0], [1.0, -1.0], [5.0, 5.0]), 0.0));
        assert!((long.off([25.0, 4.0]) - 5.0).abs() < 1e-4);
    }

    /// A point along a bent line, and past its end.
    #[test]
    fn a_line_is_walked() {
        let line = [[0.0, 0.0], [10.0, 0.0], [10.0, 5.0]];
        assert_eq!(length(&line), 15.0);
        let (at, run) = along(&line, 12.0);
        assert!(apart(at, [10.0, 2.0]) < 1e-5 && apart(run, [0.0, 1.0]) < 1e-5);
        assert!(apart(along(&line, 99.0).0, [10.0, 5.0]) < 1e-5);
    }
}
