//! Where one gets to on foot in a seeded world, how far that is, and the way:
//! what its trails run along, what says whether a place to find can be found,
//! and what a game is timed by.
//!
//! The ground is read about every two and a half metres, finer than the sites
//! are, and walked in steps of five: a bank a few steps wide is a wall to
//! whoever stands before it, and reads as a gentle rise from farther apart.
//! What is built is walked round. Everything is added, multiplied and
//! compared, in an order that is the same for every peer: the ways are painted
//! into the record.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::land::apart;
use super::siting::TerrainProbe;
use super::town::Lot;

/// How far apart the points one walks between lie (m).
pub const STEP: f32 = 5.0;

/// The steepest a step may be (rise over run).
const STEEP: f32 = 0.55;

/// The steepest ground one sets a foot on, whichever way one goes over it: a
/// body takes what is steeper than nine in ten for a wall, at a slant as well,
/// and is slow on what comes near it.
const WALL: f32 = 0.74;

/// The same for the few steps to one side of a point.
const EDGED: f32 = 0.88;

/// How far apart the points the ground is read at lie (m).
const HALF: f32 = STEP * 0.5;

/// How deep one wades and does not swim yet (m).
const WADE: f32 = 0.4;

/// How many times as long a stroke takes as a step.
const STROKE: f32 = 3.0;

/// How far off the world's edge one stays (m).
const EDGE: f32 = 18.0;

/// How far off a wall one walks (m): half a trail's width, a shoulder, and what
/// cutting a corner between two points comes nearer.
const SHOULDER: f32 = 4.0;

/// What lies under one's feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    Land,
    Water,
    /// A wall, a field, or past the edge.
    Shut,
}

/// A way that is not on the ground: a tunnel, from mouth to mouth.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub ends: [[f32; 2]; 2],
    /// How long it is (m).
    pub long: f32,
}

/// A world's ground, for whoever walks it.
pub struct Afoot {
    /// How many points to a side, and how far the first lies from the middle.
    n: usize,
    half: f32,
    /// How high the ground lies at each point and half way between them, `2n -
    /// 1` to a side, and whether it is too steep there.
    height: Vec<f32>,
    wall: Vec<bool>,
    under: Vec<Under>,
    /// Where a street runs: one walks there, however near its houses stand.
    street: Vec<bool>,
    doors: Vec<Door>,
}

/// How far everything lies from somewhere, on foot.
pub struct Reached {
    /// What it costs to get to each point: metres on the level (m); infinite
    /// where one does not.
    far: Vec<f32>,
    /// The point before each.
    back: Vec<u32>,
}

const NOWHERE: u32 = u32::MAX;

/// The next point to walk on from, the nearest first and the first laid of
/// two as near.
#[derive(PartialEq)]
struct Next(f32, u32);

impl Eq for Next {}

impl Ord for Next {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .total_cmp(&self.0)
            .then_with(|| other.1.cmp(&self.1))
    }
}

impl PartialOrd for Next {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Afoot {
    /// The ground of `probe`, with `lots` and `rounds` - each a middle and a
    /// radius (m) - built on.
    pub fn new(probe: &TerrainProbe, lots: &[Lot], rounds: &[([f32; 2], f32)]) -> Self {
        let half = probe.half_extent();
        let n = (2.0 * half / STEP) as usize + 1;
        let sea = probe.water_y();
        let fine = 2 * n - 1;
        let read = |c: usize| {
            let on = |k: usize| k as f32 * HALF - half;
            [on(c % fine), on(c / fine)]
        };
        let height: Vec<f32> = (0..fine * fine)
            .map(|c| probe.height_between(read(c)))
            .collect();
        let wall = (0..fine * fine)
            .map(|c| {
                const REACH: f32 = HALF * 0.5;
                let [x, z] = read(c);
                let h = |dx: f32, dz: f32| probe.height_between([x + dx, z + dz]);
                let (here, sides) = (h(0.0, 0.0), [h(-REACH, 0.0), h(REACH, 0.0)]);
                let ends = [h(0.0, -REACH), h(0.0, REACH)];
                let across = (sides[1] - sides[0]) / HALF;
                let down = (ends[1] - ends[0]) / HALF;
                // Neither about it, nor a bank narrower than that beside it.
                across * across + down * down > WALL * WALL
                    || sides
                        .iter()
                        .chain(&ends)
                        .any(|side| (side - here).abs() > EDGED * REACH)
            })
            .collect();
        let under = (0..n * n)
            .map(|c| {
                let p = point(c, n, half);
                if p[0].abs().max(p[1].abs()) > half - EDGE {
                    Under::Shut
                } else if height[(c / n * fine + c % n) * 2] < sea - WADE {
                    Under::Water
                } else {
                    Under::Land
                }
            })
            .collect();
        let mut walked = Self {
            n,
            half,
            height,
            wall,
            under,
            street: vec![false; n * n],
            doors: Vec::new(),
        };
        for lot in lots {
            let [w, d] = lot.half;
            let reach = (w * w + d * d).sqrt() + SHOULDER;
            walked.shut(lot.frame.at, reach, |p| lot.off(p) < SHOULDER);
        }
        for &(at, r) in rounds {
            walked.shut(at, r + SHOULDER, |p| apart(p, at) < r + SHOULDER);
        }
        walked
    }

    /// A street runs along `line`: whoever set the houses left it free.
    pub fn pave(&mut self, line: &[[f32; 2]]) {
        for two in line.windows(2) {
            let steps = apart(two[0], two[1]).ceil().max(1.0) as usize;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let c = self.cell([0, 1].map(|i| two[0][i] + (two[1][i] - two[0][i]) * t));
                self.street[c] = true;
            }
        }
    }

    /// What one finds at point `c` who walks there, and does not build.
    fn way_at(&self, c: usize) -> Under {
        match self.under[c] {
            Under::Shut if self.street[c] => Under::Land,
            under => under,
        }
    }

    /// Shuts what `within` says of the points about `at`.
    fn shut(&mut self, at: [f32; 2], reach: f32, within: impl Fn([f32; 2]) -> bool) {
        let last = self.n as f32 - 1.0;
        let from = |v: f32| ((v - reach + self.half) / STEP).clamp(0.0, last) as usize;
        let to = |v: f32| ((v + reach + self.half) / STEP + 1.0).clamp(0.0, last) as usize;
        for z in from(at[1])..=to(at[1]) {
            for x in from(at[0])..=to(at[0]) {
                let c = z * self.n + x;
                if within(point(c, self.n, self.half)) {
                    self.under[c] = Under::Shut;
                }
            }
        }
    }

    /// Something small of radius `r` stands at `at` as well: one passes close
    /// by it.
    pub fn stand(&mut self, at: [f32; 2], r: f32) {
        const ELBOW: f32 = 0.6;
        self.shut(at, r + ELBOW, |p| apart(p, at) < r + ELBOW);
    }

    /// A tunnel is dug through it.
    pub fn open(&mut self, door: Door) {
        self.doors.push(door);
    }

    fn cell(&self, p: [f32; 2]) -> usize {
        let last = self.n as f32 - 1.0;
        let one = |v: f32| ((v + self.half) / STEP + 0.5).clamp(0.0, last) as usize;
        one(p[1]) * self.n + one(p[0])
    }

    /// What lies at `p`.
    pub fn under(&self, p: [f32; 2]) -> Under {
        self.under[self.cell(p)]
    }

    /// Where every point is, its number with it.
    pub fn points(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        (0..self.n * self.n).map(|c| point(c, self.n, self.half))
    }

    /// What the step from `a` to `b`, `long` metres apart, costs; `None`
    /// where nobody takes it.
    fn step(&self, a: usize, b: usize, long: f32, swims: bool) -> Option<f32> {
        match (self.way_at(a), self.way_at(b)) {
            (Under::Shut, _) | (_, Under::Shut) => None,
            (Under::Land, Under::Land) => {
                let (from, to) = (self.fine(a), self.fine(b));
                let slope = (self.height[to] - self.height[from]).abs() / long;
                // Its end, and half way there.
                let wall = self.wall[to] || self.wall[(from + to) / 2];
                (slope <= STEEP && !wall).then_some(long * (1.0 + 2.5 * slope))
            }
            _ => swims.then_some(long * STROKE),
        }
    }

    /// Which of the points the ground is read at `c` is.
    fn fine(&self, c: usize) -> usize {
        (c / self.n * (2 * self.n - 1) + c % self.n) * 2
    }

    /// How far everything lies from `from`, the nearest of them, by land
    /// alone or swimming where one `swims`.
    pub fn reach(&self, from: &[[f32; 2]], swims: bool) -> Reached {
        let n = self.n as i32;
        let mut far = vec![f32::INFINITY; self.under.len()];
        let mut back = vec![NOWHERE; self.under.len()];
        let mut next = BinaryHeap::new();
        for &p in from {
            let c = self.cell(p);
            if self.way_at(c) != Under::Shut && far[c] > 0.0 {
                far[c] = 0.0;
                next.push(Next(0.0, c as u32));
            }
        }
        let doors: Vec<([usize; 2], f32)> = self
            .doors
            .iter()
            .map(|door| (door.ends.map(|end| self.cell(end)), door.long))
            .collect();
        const DIAGONAL: f32 = STEP * std::f32::consts::SQRT_2;
        const ROUND: [(i32, i32, f32); 8] = [
            (1, 0, STEP),
            (-1, 0, STEP),
            (0, 1, STEP),
            (0, -1, STEP),
            (1, 1, DIAGONAL),
            (-1, 1, DIAGONAL),
            (1, -1, DIAGONAL),
            (-1, -1, DIAGONAL),
        ];
        while let Some(Next(so_far, c)) = next.pop() {
            let at = c as usize;
            if so_far > far[at] {
                continue;
            }
            let (x, z) = (at as i32 % n, at as i32 / n);
            let mut go = |to: usize, cost: f32| {
                let there = so_far + cost;
                if there < far[to] {
                    far[to] = there;
                    back[to] = c;
                    next.push(Next(there, to as u32));
                }
            };
            for (dx, dz, long) in ROUND {
                let (tx, tz) = (x + dx, z + dz);
                if tx < 0 || tz < 0 || tx >= n || tz >= n {
                    continue;
                }
                let to = (tz * n + tx) as usize;
                if let Some(cost) = self.step(at, to, long, swims) {
                    go(to, cost);
                }
            }
            for &(ends, long) in &doors {
                for (here, there) in [(ends[0], ends[1]), (ends[1], ends[0])] {
                    if here == at && self.way_at(there) != Under::Shut {
                        go(there, long);
                    }
                }
            }
        }
        Reached { far, back }
    }

    /// Whether one walks straight from `a` to `b` on dry land, past
    /// everything that is built and up nothing too steep.
    pub fn straight(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let long = apart(a, b);
        let steps = (long / (STEP * 0.5)).ceil().max(1.0) as usize;
        let at = |k: usize| {
            let t = k as f32 / steps as f32;
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        (0..=steps).all(|k| self.under(at(k)) == Under::Land && !self.wall_at(at(k)))
            && (1..=steps).all(|k| {
                let rise = self.height_at(at(k)) - self.height_at(at(k - 1));
                rise.abs() <= WALL * long / steps as f32
            })
    }

    /// Whether the ground about `p` is too steep.
    fn wall_at(&self, p: [f32; 2]) -> bool {
        let last = (2 * self.n - 2) as f32;
        let on = |v: f32| ((v + self.half) / HALF + 0.5).clamp(0.0, last) as usize;
        self.wall[on(p[1]) * (2 * self.n - 1) + on(p[0])]
    }

    /// The ground's height at `p`, between the points it is read at (m).
    fn height_at(&self, p: [f32; 2]) -> f32 {
        let fine = 2 * self.n - 1;
        let last = (fine - 1) as f32;
        let (gx, gz) = (
            ((p[0] + self.half) / HALF).clamp(0.0, last),
            ((p[1] + self.half) / HALF).clamp(0.0, last),
        );
        let (x, z) = ((gx as usize).min(fine - 2), (gz as usize).min(fine - 2));
        let (tx, tz) = (gx - x as f32, gz - z as f32);
        let h = |x: usize, z: usize| self.height[z * fine + x];
        let near = h(x, z) + (h(x + 1, z) - h(x, z)) * tx;
        let far = h(x, z + 1) + (h(x + 1, z + 1) - h(x, z + 1)) * tx;
        near + (far - near) * tz
    }

    /// How far `p` lies, as `reached` has it (m); `None` where nobody gets
    /// there.
    pub fn far(&self, reached: &Reached, p: [f32; 2]) -> Option<f32> {
        Some(reached.far[self.cell(p)]).filter(|far| far.is_finite())
    }

    /// The way to `p`, from where `reached` begins, point by point; empty
    /// where there is none. A tunnel is one long step of it.
    pub fn way(&self, reached: &Reached, p: [f32; 2]) -> Vec<[f32; 2]> {
        let mut c = self.cell(p);
        if !reached.far[c].is_finite() {
            return Vec::new();
        }
        let mut way = vec![point(c, self.n, self.half)];
        while reached.back[c] != NOWHERE {
            c = reached.back[c] as usize;
            way.push(point(c, self.n, self.half));
        }
        way.reverse();
        way
    }

    /// The parts of `way` that lie on the open ground: what is left of it
    /// without its tunnels.
    pub fn outdoors(&self, way: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
        let mut parts = vec![Vec::new()];
        for (k, &p) in way.iter().enumerate() {
            if k > 0 && apart(way[k - 1], p) > STEP * 1.5 {
                parts.push(Vec::new());
            }
            parts.last_mut().expect("never none").push(p);
        }
        parts.retain(|part| part.len() > 1);
        parts
    }

    /// `way` as people wear it into the ground: straight where nothing is in
    /// the way, its corners cut.
    pub fn worn(&self, way: &[[f32; 2]]) -> Vec<[f32; 2]> {
        /// The longest leg between two of its points (m).
        const LEG: f32 = 46.0;
        let Some(&first) = way.first() else {
            return Vec::new();
        };
        let mut line = vec![first];
        let mut at = 0;
        while at + 1 < way.len() {
            let mut to = at + 1;
            while to + 1 < way.len()
                && apart(way[at], way[to + 1]) <= LEG
                && self.straight(way[at], way[to + 1])
            {
                to += 1;
            }
            line.push(way[to]);
            at = to;
        }
        for _ in 0..2 {
            line = self.cut(&line);
        }
        line
    }

    /// `line` with each corner cut a quarter of the way in, where one can
    /// walk so.
    fn cut(&self, line: &[[f32; 2]]) -> Vec<[f32; 2]> {
        if line.len() < 3 {
            return line.to_vec();
        }
        let part =
            |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let mut round = vec![line[0]];
        for corner in line.windows(3) {
            let (a, b, c) = (corner[0], corner[1], corner[2]);
            let (before, after) = (part(b, a, 0.25), part(b, c, 0.25));
            if self.straight(before, after) {
                round.extend([before, after]);
            } else {
                round.push(b);
            }
        }
        round.push(line[line.len() - 1]);
        round
    }
}

/// Where point `c` of a square of `n` by `n` is, world XZ.
fn point(c: usize, n: usize, half: f32) -> [f32; 2] {
    [(c % n) as f32 * STEP - half, (c / n) as f32 * STEP - half]
}
