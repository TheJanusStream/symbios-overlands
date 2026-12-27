//! A quay with its houses in a bow behind it: ships and boats at the piers,
//! a market on the stones, a street up from the water and another behind the
//! first row, the landmark over the roofs - or out at the end of the mole.
//!
//! The water's edge is the land's ([`crate::room::land::Shore`]), cut for a
//! quay; a land that says none has its nearest shore read off the probe, and
//! the place is laid along that strand without a wall.
//!
//! The visitor comes one of three ways: by sea, onto the mole's head, the
//! whole front before them across the harbour; down the street to the water
//! with the landmark at the mole's end; or along the quay, the masts on one
//! hand and the houses on the other.

use super::style::{Front, Style};
use super::waterside::{Boat, High, Piece, Work};
use super::{Arrival, Lot, Row, Side, Site, Town, Use, along, length, village};
use crate::catalogue::waterside::{PIER_WIDE, PIERS, QUAY, QUAY_STANDS, QUAY_TOP};
use crate::room::land::{FALL, Frame, MoleFor, apart, unit};
use crate::room::layout::Layout;
use crate::seeded::Sliders;

type Point = [f32; 2];

/// How far the wall's own deck reaches in from the edge (m).
const DECK: f32 = 3.0;

/// How far the back street lies behind the quay's street (m): a row to the
/// water, its yards, and a row to the back street.
const ROWS: f32 = 35.0;

fn broad(settled: f32) -> f32 {
    9.0 + 3.5 * settled
}

pub(super) fn reach(sliders: Sliders, style: &Style) -> [f32; 2] {
    let settled = sliders.settled;
    let radius = style.landmark.radius;
    let across = 62.0 + 56.0 * settled;
    let deep = 0.5 * (broad(settled) + ROWS + 13.0 + 9.0 * settled);
    if style.perched {
        [across, deep]
    } else if style.ashore() {
        [across + radius * 0.8, deep.max(radius + 8.0)]
    } else {
        let square = 0.5 * (broad(settled) + 2.0 * market(settled) + 2.0 * radius + 9.0);
        [across + radius * 0.3, deep.max(square)]
    }
}

/// Half the depth of the square on the quay (m).
fn market(settled: f32) -> f32 {
    9.0 + 3.5 * settled
}

/// The water's edge in the seat's frame: from the left of one who comes from
/// the water to the right.
struct Quay {
    edge: Vec<Point>,
    over: f32,
    behind: f32,
    /// Whether a wall is built along it, or it is a strand.
    built: bool,
    mole: Option<Mole>,
}

struct Mole {
    line: Vec<Point>,
    half: f32,
    room: f32,
    made_for: MoleFor,
}

impl Quay {
    fn long(&self) -> f32 {
        length(&self.edge)
    }

    /// The point `down` metres along the edge and `inland` of it, and the way
    /// the edge runs there.
    fn at(&self, down: f32, inland: f32) -> (Point, Point) {
        let long = self.long();
        let (spot, run) = along(&self.edge, down.clamp(0.0, long));
        let past = down - down.clamp(0.0, long);
        let back = back(run);
        (
            [
                spot[0] + run[0] * past + back[0] * inland,
                spot[1] + run[1] * past + back[1] * inland,
            ],
            run,
        )
    }

    /// The line `inland` of the edge from `from` to `to` metres along it.
    fn line(&self, from: f32, to: f32, inland: f32) -> Vec<Point> {
        let n = (((to - from) / 9.0) as usize).max(1);
        (0..=n)
            .map(|k| self.at(from + (to - from) * k as f32 / n as f32, inland).0)
            .collect()
    }

    /// How far along the edge the point nearest `p` lies.
    fn nearest(&self, p: Point) -> f32 {
        let long = self.long();
        let mut best = (f32::MAX, 0.0);
        for k in 0..=(long as usize) {
            let off = apart(self.at(k as f32, 0.0).0, p);
            if off < best.0 {
                best = (off, k as f32);
            }
        }
        best.1
    }
}

/// Inland of an edge that runs along `run`.
fn back(run: Point) -> Point {
    [run[1], -run[0]]
}

fn neg([x, z]: Point) -> Point {
    [-x, -z]
}

/// The quay the land cut for the place, or the strand nearest its seat.
fn find(s: &mut Site<'_>) -> Option<Quay> {
    let Some(shore) = &s.land.shore else {
        return strand(s);
    };
    let own =
        |line: &[Point]| -> Vec<Point> { line.iter().map(|&p| s.seat.frame.own(p)).collect() };
    Some(Quay {
        edge: own(&shore.edge),
        over: shore.over,
        behind: shore.behind,
        built: true,
        mole: shore.mole.as_ref().map(|mole| Mole {
            line: own(&mole.line),
            half: mole.half,
            room: mole.room,
            made_for: mole.made_for,
        }),
    })
}

/// How far from the seat a strand is looked for (m), and the shortest a place
/// is laid along.
const FAR: f32 = 190.0;
const SHORTEST: f32 = 60.0;

/// The nearest strand to the seat, which is turned to look away from it.
fn strand(s: &mut Site<'_>) -> Option<Quay> {
    let dry = s.probe.water_y() + 0.9;
    let height = |p: Point| s.probe.height_between(p);
    let from = s.seat.frame;
    let crossing = |frame: &Frame, x: f32| {
        (0..(FAR / 3.0) as usize)
            .map(|k| k as f32 * 3.0)
            .find(|&z| height(frame.out([x, z])) < dry && height(frame.out([x, z + 22.0])) < dry)
    };
    let mut best: Option<(f32, Frame)> = None;
    for k in 0..16 {
        let turn = k as f32 / 16.0 * std::f32::consts::TAU;
        let frame = from.sub([0.0, 0.0], [libm::sinf(turn), -libm::cosf(turn)]);
        if let Some(z) = crossing(&frame, 0.0)
            && best.is_none_or(|(far, _)| z < far - 1.0)
        {
            best = Some((z, frame));
        }
    }
    let (_, frame) = best?;
    let mut edge: Vec<Point> = Vec::new();
    let hx = s.seat.half[0].max(70.0);
    let steps = (hx / 8.0) as i32;
    for side in [-1, 1] {
        let mut last = crossing(&frame, 0.0)?;
        for k in i32::from(side > 0)..=steps {
            let x = (side * k) as f32 * 8.0;
            let Some(z) = crossing(&frame, x).filter(|z| (z - last).abs() <= 9.0) else {
                break;
            };
            last = z;
            edge.push([x, z]);
        }
        if side < 0 {
            edge.reverse();
        }
    }
    // As a strand runs, not as the cells of the probe do.
    let last = edge.len().checked_sub(1)?;
    let even: Vec<Point> = (0..=last)
        .map(|i| {
            let (from, to) = (i.saturating_sub(2), (i + 2).min(last));
            let sum: f32 = edge[from..=to].iter().map(|p| p[1]).sum();
            [edge[i][0], sum / (to - from + 1) as f32 - 1.0]
        })
        .collect();
    if last < 2 || length(&even) < SHORTEST {
        return None;
    }
    let behind = 2.0 * s.seat.half[1];
    s.seat.frame = frame;
    Some(Quay {
        edge: even,
        over: 1.2,
        behind,
        built: false,
        mole: None,
    })
}

/// How the visitor comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Comes {
    /// By sea, onto the mole.
    Mole,
    /// Down the street, the landmark out at the mole's end.
    Down,
    /// Along the quay.
    Along,
}

/// The fewest houses a strand has to have room for: on less the place is a
/// village like another, by the sea.
const FEWEST: usize = 7;

pub(super) fn plan(s: Site<'_>) -> Town {
    let otherwise = s.clone();
    let mut s = s;
    let quay = find(&mut s);
    let built = quay.as_ref().is_some_and(|quay| quay.built);
    match quay.map(|quay| lay_out(s, quay)) {
        Some(town) if built || town.plots.len() >= FEWEST => town,
        _ => village::plan(otherwise),
    }
}

fn lay_out(mut s: Site<'_>, quay: Quay) -> Town {
    let settled = s.sliders.settled;
    let long = quay.long();
    let wide = broad(settled) + s.roll.between(0.0, 1.5);
    let inland = if s.seat.frame.hand > 0.0 {
        Side::Left
    } else {
        Side::Right
    };
    let radius = s.style.landmark.radius;
    let perched = s.perched();
    let mole_at = quay.mole.as_ref().map(|mole| quay.nearest(mole.line[1]));
    let comes = match quay.mole.as_ref().map(|mole| mole.made_for) {
        Some(MoleFor::Landmark)
            if !perched && radius <= quay.mole.as_ref().map_or(0.0, |m| m.room) =>
        {
            Comes::Down
        }
        Some(MoleFor::Visitor) => Comes::Mole,
        _ => Comes::Along,
    };
    // Which end the visitor walks along from, or the mole does not leave.
    let start = match mole_at {
        Some(at) if at > long * 0.5 => -1.0,
        Some(_) => 1.0,
        None => s.roll.side(),
    };
    let ashore = s.style.ashore() && comes != Comes::Down;
    let mut ends = [4.0, long - 4.0];

    // The quay's own street, along all of it.
    // It is paved behind the wall's own deck: a way with an edge in the water
    // is not painted.
    let front = s.street(
        &quay.line(3.0, long - 3.0, 0.5 * (wide + DECK)),
        wide - DECK,
        true,
    );
    let mut ways = vec![front];

    // The square on the quay, somewhere near its middle, and off the street
    // the visitor comes down.
    let half = [
        s.roll.between(12.0, 16.0) + 5.0 * settled,
        market(settled) + s.roll.near(0.0, 1.0),
    ];
    let mut middle = long * 0.5 + s.roll.near(0.0, 0.09) * long;
    if let (Comes::Down, Some(at)) = (comes, mole_at) {
        let toward = if at > long * 0.5 { -1.0 } else { 1.0 };
        middle = at + toward * (half[0] + 17.0);
    }
    if ashore {
        // The landmark looks over the water from the far end.
        middle += start * radius * 0.6;
    }
    let middle = middle.clamp(half[0] + 8.0, long - half[0] - 8.0);
    let (centre, run) = quay.at(middle, wide + half[1]);
    let square = {
        let lot = Lot {
            frame: s.frame(centre, back(run)),
            half,
        };
        s.squares.push(lot);
        s.keep_clear(lot);
        lot
    };
    let on = |along: f32, inland: f32| {
        let back = back(run);
        [
            centre[0] + run[0] * along + back[0] * inland,
            centre[1] + run[1] * along + back[1] * inland,
        ]
    };

    // The landmark, where the land has no perch for it.
    let mut headed = false;
    if comes == Comes::Down {
        let mole = quay
            .mole
            .as_ref()
            .expect("the visitor comes down to a mole");
        let head = mole.line[mole.line.len() - 1];
        let (foot, _) = quay.at(mole_at.unwrap_or(0.0), 0.0);
        let to_land = unit([foot[0] - head[0], foot[1] - head[1]]);
        s.landmark(head, to_land);
    } else if ashore {
        // At the end the visitor does not walk along from.
        let near = start > 0.0;
        let at = if near {
            radius + 2.0
        } else {
            long - radius - 2.0
        };
        let (spot, run) = quay.at(at, radius + FALL + 2.5);
        s.landmark(spot, neg(back(run)));
        if near {
            ends[0] += 2.0 * radius;
        } else {
            ends[1] -= 2.0 * radius;
        }
    } else if !perched {
        headed = true;
        s.landmark(on(0.0, half[1] + radius + 2.0), neg(back(run)));
    }

    // The mole's way, and where the visitor stands.
    if let Some(mole) = &quay.mole {
        let (root, _) = quay.at(mole_at.unwrap_or(0.0), wide * 0.5);
        let mut line = vec![root];
        line.extend(mole.line[1..].iter().copied());
        if comes == Comes::Down {
            // To the landmark's door.
            line.retain(|&p| apart(p, mole.line[mole.line.len() - 1]) > radius - 1.0);
        }
        if comes == Comes::Mole {
            let paved = Lot {
                frame: s.frame(mole.line[mole.line.len() - 1], [0.0, -1.0]),
                half: [mole.room * 0.78; 2],
            };
            s.squares.push(paved);
        }
        if line.len() > 1 {
            s.street(&line, 2.0 * mole.half, true);
        }
    }
    let target = if perched {
        s.seat.frame.own(s.land.perches[0].frame.at)
    } else {
        let at = s.landmark.as_ref().map_or(square.frame.at, |l| l.frame.at);
        s.seat.frame.own(at)
    };
    let (landing, toward, layout, gate_right) =
        arrive(&mut s, &quay, comes, mole_at, start, wide, target);

    // What is made for the shore, at the quay's free ends.
    let rooms = s.style.shore_rooms();
    let count = (rooms.len()).min(1 + usize::from(settled > 0.4));
    let first = s.roll.count(0, rooms.len().max(1) - 1);
    let mut end = start;
    for k in 0..count {
        let room = rooms[(first + k) % rooms.len()] + 0.3;
        let which = usize::from(end > 0.0);
        let at = if which == 0 {
            ends[0] + room
        } else {
            ends[1] - room
        };
        let free = ends[1] - ends[0] > 2.0 * room + 2.0 * half[0] + 40.0;
        let court =
            comes == Comes::Along && (at - if start > 0.0 { long } else { 0.0 }).abs() < 60.0;
        if free && !court && 2.0 * room + FALL + 3.0 < quay.behind {
            let (spot, run) = quay.at(at, room + FALL + 2.5);
            if s.shore_stand(spot, neg(back(run)), room) {
                if which == 0 {
                    ends[0] += 2.0 * room + 3.0;
                } else {
                    ends[1] -= 2.0 * room + 3.0;
                }
            }
        }
        end = -end;
    }

    // Behind the square a great building of the theme's, where the landmark
    // is not.
    if !headed {
        s.stand(on(0.0, half[1] + 11.5), neg(back(run)), 6.0, 11.0);
    }

    // The street up from the water: past the landmark, or on from the
    // square, to the hill if there is one.
    let back_at = wide + ROWS + s.roll.between(0.0, 3.0);
    let side = s.roll.side();
    let aside = if headed { radius + 4.5 } else { half[0] - 3.0 };
    let top = quay.behind - 3.0;
    let mut up = vec![
        on(side * (half[0] - 3.0), half[1] - 2.0),
        on(side * aside, (back_at - wide - half[1]).max(half[1] + 8.0)),
    ];
    if perched {
        up.push(s.seat.frame.own(s.land.perches[0].way[0]));
    } else if top > back_at + 6.0 {
        up.push(on(side * (aside + 3.0), top - wide - half[1]));
    }
    let lane = 4.0 + settled;
    let up = s.street(&up, lane, settled > 0.35);

    // The street behind the first row, broken where the landmark stands.
    let (left, right) = if headed {
        (middle - radius - 3.0, middle + radius + 3.0)
    } else {
        (middle, middle)
    };
    let mut backs = Vec::new();
    if back_at + 8.0 < quay.behind {
        for (from, to) in [(ends[0] + 6.0, left), (right, ends[1] - 6.0)] {
            if to - from > 24.0 {
                let line = quay.line(from, to, back_at);
                backs.push(s.street(&line, lane, settled > 0.55));
            }
        }
    }
    // Lanes between the two.
    let mut lanes = Vec::new();
    for side in [-1.0, 1.0] {
        let mut at = middle + side * (half[0] + s.roll.between(30.0, 40.0));
        while at > ends[0] + 12.0 && at < ends[1] - 12.0 {
            let near_court = comes == Comes::Down && mole_at.is_some_and(|m| (m - at).abs() < 16.0);
            if !near_court && !backs.is_empty() {
                let line = [quay.at(at, wide - 1.0).0, quay.at(at, back_at).0];
                lanes.push(s.street(&line, 3.6, settled > 0.55));
            }
            at += side * s.roll.between(44.0, 60.0);
        }
    }

    // Houses: close along the water and round the square, close up the
    // street, opener behind.
    s.round_square(square, Row::close(Front::Square));
    let line = quay.line(ends[0], ends[1], wide);
    let line: Vec<Point> = line.iter().map(|&p| s.out(p)).collect();
    let row = Row {
        gap: (0.6, 2.0 + 5.0 * (1.0 - settled)),
        ragged: 0.6,
        ..Row::close(Front::Square)
    };
    s.row(&line, 0.0, inland, row);
    if let (Comes::Down, Some(at)) = (comes, mole_at) {
        let line = [quay.at(at, quay.behind - 26.0).0, quay.at(at, wide).0].map(|p| s.out(p));
        for side in Side::BOTH {
            s.row(&line, lane + 1.0, side, Row::close(Front::Street));
        }
    }
    for side in Side::BOTH {
        s.row(&up, lane, side, Row::close(Front::Street));
        for line in &backs {
            let row = Row {
                filled: 0.55 + 0.45 * settled,
                gap: (1.2, 6.0 - 3.0 * settled),
                ..Row::open(Front::Street)
            };
            s.row(line, lane, side, row);
        }
        for line in &lanes {
            s.row(line, 3.6, side, Row::close(Front::Street));
        }
    }
    // And one at the back street's far end.
    if let Some(line) = backs.last() {
        let (tip, run) = along(line, length(line));
        let spot = s
            .seat
            .frame
            .own([tip[0] + run[0] * 12.0, tip[1] + run[1] * 12.0]);
        let look = s.seat.frame.own([tip[0], tip[1]]);
        s.stand(spot, [look[0] - spot[0], look[1] - spot[1]], 5.0, 10.0);
    }
    ways.push(up);

    waterworks(&mut s, &quay, comes, mole_at, start, wide);
    let from = match comes {
        Comes::Along if start > 0.0 => long,
        Comes::Along => 0.0,
        _ => -100.0,
    };
    lively(&mut s, &quay, &square, middle, half, (wide, from));
    for line in ways[1..].iter().chain(&backs) {
        s.wayside(line, lane, 22.0);
    }
    s.yards(0.4);
    s.gardens(0.5);
    for line in &backs {
        s.avenue(line, lane, 13.0);
    }

    let at = s.out(landing);
    let toward = s.out(toward);
    s.done(Arrival {
        at,
        toward,
        layout,
        gate_right,
    })
}

/// Where the visitor lands, what they look at, how the gate stands by them
/// and on which hand - in the seat's frame.
fn arrive(
    s: &mut Site<'_>,
    quay: &Quay,
    comes: Comes,
    mole_at: Option<f32>,
    start: f32,
    wide: f32,
    target: Point,
) -> (Point, Point, Layout, bool) {
    let right = s.roll.side() > 0.0;
    let long = quay.long();
    match (comes, &quay.mole) {
        (Comes::Mole, Some(mole)) => {
            let head = mole.line[mole.line.len() - 1];
            let way = unit([target[0] - head[0], target[1] - head[1]]);
            let landing = [head[0] - way[0] * 4.0, head[1] - way[1] * 4.0];
            (landing, target, Layout::Forecourt, right)
        }
        (Comes::Down, Some(mole)) => {
            let at = mole_at.unwrap_or(long * 0.5);
            let (landing, _) = quay.at(at, quay.behind - 5.0);
            let (foot, _) = quay.at(at, wide * 0.5);
            s.street(&[landing, foot], 5.0 + s.sliders.settled, true);
            let way = unit([foot[0] - landing[0], foot[1] - landing[1]]);
            // A paved court about them.
            let court = Lot {
                frame: s.frame([landing[0] + way[0] * 8.0, landing[1] + way[1] * 8.0], way),
                half: [10.0, 13.0],
            };
            s.squares.push(court);
            s.keep(Lot {
                frame: s.frame([landing[0] + way[0] * 3.0, landing[1] + way[1] * 3.0], way),
                half: [19.0, 15.0],
            });
            (
                landing,
                mole.line[mole.line.len() - 1],
                Layout::Forecourt,
                right,
            )
        }
        _ => {
            // Along the quay from one end, a step in from the edge: the
            // gate, the banner and the monument in a row on the land's side.
            let (from, to) = if start > 0.0 {
                (long - 8.0, long * 0.42)
            } else {
                (8.0, long * 0.58)
            };
            let (landing, run) = quay.at(from, wide * 0.5 + 1.0);
            let (toward, _) = quay.at(to, wide + 3.0);
            let way = unit([toward[0] - landing[0], toward[1] - landing[1]]);
            let inland = back(run);
            s.keep(Lot {
                frame: s.frame(
                    [
                        landing[0] + way[0] * 14.0 + inland[0] * 8.0,
                        landing[1] + way[1] * 14.0 + inland[1] * 8.0,
                    ],
                    way,
                ),
                half: [9.0, 20.0],
            });
            // Which hand the land lies on, in the world.
            let a = s.seat.frame.way(way);
            let b = s.seat.frame.way(inland);
            (
                landing,
                toward,
                Layout::Shore,
                a[0] * b[1] - a[1] * b[0] > 0.0,
            )
        }
    }
}

/// The wall, the piers, and the boats.
fn waterworks(
    s: &mut Site<'_>,
    quay: &Quay,
    comes: Comes,
    mole_at: Option<f32>,
    start: f32,
    wide: f32,
) {
    let settled = s.sliders.settled;
    let long = quay.long();
    let deck = quay.over + QUAY_TOP;
    if quay.built {
        let n = (long / QUAY).ceil();
        for k in 0..n as usize {
            let (at, run) = quay.at(long * (k as f32 + 0.5) / n, QUAY_STANDS);
            s.work(Piece::Quay, at, neg(back(run)), High::Ground);
        }
    }
    if let Some(mole) = &quay.mole {
        mole_wall(s, quay, mole);
        let head = mole.line[mole.line.len() - 1];
        let before = mole.line[mole.line.len() - 2];
        let out = unit([head[0] - before[0], head[1] - before[1]]);
        if comes == Comes::Along {
            s.work(Piece::Beacon, head, out, High::Ground);
        }
        // Lamps down one side, on the stones.
        let far = length(&mole.line) - mole.room - 3.0;
        let mut down = 14.0;
        while down < far {
            let (at, run) = along(&mole.line, down);
            let side = back(run);
            let off = mole.half + 1.6;
            let at = [at[0] + side[0] * off, at[1] + side[1] * off];
            s.work(Piece::Lamp, at, side, High::Sea(deck));
            down += 17.0;
        }
    }

    let mut berths: Vec<Lot> = Vec::new();
    // Where along the quay something lies already, and how far to its sides.
    let mut kept: Vec<(f32, f32)> = mole_at.into_iter().map(|at| (at, 13.0)).collect();
    // The ship lies along the quay, or at anchor off it.
    let (has_ship, ship_at, ship_side) = (
        s.roll.chance(0.35 + 0.65 * settled),
        s.roll.between(0.12, 0.36),
        s.roll.side(),
    );
    let sails = s.roll.chance(0.4);
    if let (Comes::Mole, Some(mole)) = (comes, &quay.mole) {
        // Round its head, so that the visitor stands among masts.
        let head = mole.line[mole.line.len() - 1];
        let (town, _) = quay.at(long * 0.5, 0.0);
        let to = unit([town[0] - head[0], town[1] - head[1]]);
        let ship = s.roll.side();
        for side in [-1.0, 1.0] {
            for k in 0..2 {
                let (turn, colour, sails, there) = (
                    side * (0.66 + 0.62 * k as f32 + s.roll.near(0.0, 0.1)),
                    s.roll.count(0, 2),
                    s.roll.chance(0.6),
                    s.roll.chance(0.9),
                );
                let (sin, cos) = (libm::sinf(turn), libm::cosf(turn));
                let out = [to[0] * cos - to[1] * sin, to[0] * sin + to[1] * cos];
                // A ship on one side, her sails furled: they would be all
                // one sees.
                let size = if k == 1 && side == ship {
                    Boat::Large
                } else {
                    Boat::Middle
                };
                let off = mole.room + FALL + size.half()[1] + 1.1;
                let at = [head[0] + out[0] * off, head[1] + out[1] * off];
                if there {
                    s.moor(
                        quay,
                        &mut berths,
                        size,
                        at,
                        back(out),
                        colour,
                        sails && size == Boat::Middle,
                        0.0,
                    );
                }
            }
        }
    }
    if comes == Comes::Along {
        // Masts beside one who comes along the quay.
        for k in 0..2 {
            let (off, colour, sails) = (
                17.0 + 19.0 * k as f32 + s.roll.near(0.0, 3.0),
                s.roll.count(0, 2),
                s.roll.chance(0.4),
            );
            let at = if start > 0.0 {
                long - 8.0 - off
            } else {
                8.0 + off
            };
            let size = if k == 0 { Boat::Middle } else { Boat::Large };
            // A ship's sails, set, are all one would see.
            let sails = sails && k == 0;
            let (spot, run) = quay.at(at, -(size.half()[1] + 1.4));
            let wanted = k == 0 || settled > 0.3;
            if wanted && s.moor(quay, &mut berths, size, spot, run, colour, sails, 0.0) {
                kept.push((at, 16.0));
            }
        }
    }
    if has_ship {
        let at = long * (0.5 + ship_side * ship_at);
        let [_, beam] = Boat::Large.half();
        let (spot, run) = quay.at(at, -(beam + 1.9));
        let free = kept
            .iter()
            .all(|&(other, clear)| (at - other).abs() > clear + 14.0);
        let stem = if s.roll.side() > 0.0 { run } else { neg(run) };
        if free && s.moor(quay, &mut berths, Boat::Large, spot, stem, 0, sails, 0.0) {
            kept.push((at, 16.0));
        }
    }

    // Piers, the longest near the middle.
    let stride = s.roll.between(27.0, 38.0);
    let most = 1 + (4.0 * settled + s.roll.unit()) as usize;
    let from = s.roll.between(0.2, 0.8) * stride;
    let mut spots: Vec<f32> = (0..12)
        .map(|k| from + k as f32 * stride)
        .filter(|&at| at > 9.0 && at < long - 9.0)
        .collect();
    let favoured = long * s.roll.between(0.3, 0.7);
    spots.sort_by(|a, b| (a - favoured).abs().total_cmp(&(b - favoured).abs()));
    let mut piers = 0;
    for at in spots {
        let (skew, longer, turn) = (s.roll.near(0.0, 0.10), s.roll.unit(), s.roll.side());
        let clear = kept
            .iter()
            .all(|&(other, off)| (at - other).abs() > off + 4.0);
        if piers >= most || !clear {
            continue;
        }
        let (face, run) = quay.at(at, if quay.built { 0.0 } else { 3.0 });
        let sea = neg(back(run));
        let out = unit([sea[0] + run[0] * skew, sea[1] + run[1] * skew]);
        let longest =
            usize::from(longer + 0.4 * settled > 0.45) + usize::from(longer + 0.4 * settled > 0.95);
        let fits = (0..=longest).rev().find(|&k| {
            let far = PIERS[k];
            let lot = lot_along(
                s,
                face,
                out,
                far * 0.5 + 1.0,
                [PIER_WIDE * 0.5 + 1.0, far * 0.5],
            );
            berths.iter().all(|other| !lot.meets(other, 0.5))
                && [0.5, 0.75, 1.0].iter().all(|t| {
                    s.afloat(
                        quay,
                        [face[0] + out[0] * far * t, face[1] + out[1] * far * t],
                        1.0,
                        3.0,
                    )
                })
        });
        let Some(k) = fits else {
            continue;
        };
        piers += 1;
        kept.push((at, 12.0));
        let far = PIERS[k];
        let high = if quay.built {
            deck - 0.02
        } else {
            quay.over + 0.35
        };
        s.work(Piece::Pier(k), face, out, High::Sea(high));
        berths.push(lot_along(
            s,
            face,
            out,
            far * 0.5 + 1.0,
            [PIER_WIDE * 0.5, far * 0.5],
        ));
        let side = back(out);
        let lamp = [
            face[0] + out[0] * (far - 0.5) + side[0] * 1.1 * turn,
            face[1] + out[1] * (far - 0.5) + side[1] * 1.1 * turn,
        ];
        s.work(Piece::Lamp, lamp, out, High::Sea(high));
        // Boats on both sides, from its head back.
        for side_of in [turn, -turn] {
            let mut down = far - 1.0;
            loop {
                let (middle, colour, there, sails, about) = (
                    s.roll.chance(0.35 + 0.2 * k as f32),
                    s.roll.count(0, 2),
                    s.roll.chance(0.62 + 0.3 * settled),
                    s.roll.chance(0.3),
                    s.roll.chance(0.5),
                );
                let size = if middle { Boat::Middle } else { Boat::Small };
                let [half, beam] = size.half();
                down -= half + 0.6;
                if down < half + 2.0 {
                    break;
                }
                let off = side_of * (PIER_WIDE * 0.5 + beam + 0.45);
                let at = [
                    face[0] + out[0] * down + side[0] * off,
                    face[1] + out[1] * down + side[1] * off,
                ];
                let stem = if about { out } else { neg(out) };
                if there {
                    s.moor(quay, &mut berths, size, at, stem, colour, sails, 0.0);
                }
                down -= half + 0.8;
            }
        }
    }

    // Boats at the wall between them, and out on the water, all of these
    // turned as the wind has them.
    let along_wall = 2 + (3.0 * settled) as usize;
    for _ in 0..along_wall {
        let (at, colour, small) = (
            s.roll.between(8.0, long - 8.0),
            s.roll.count(0, 2),
            s.roll.chance(0.7),
        );
        let size = if small { Boat::Small } else { Boat::Middle };
        let (spot, run) = quay.at(at, -(size.half()[1] + if quay.built { 0.9 } else { 7.0 }));
        s.moor(quay, &mut berths, size, spot, run, colour, false, 0.6);
    }
    let wind = s.roll.between(0.0, std::f32::consts::TAU);
    let out = 5 + (6.0 * s.sliders.lively) as usize;
    for k in 0..out {
        let (down, off, yaw, colour, size, sails) = (
            s.roll.between(-0.1, 1.1) * long,
            s.roll.between(0.0, 1.0),
            wind + s.roll.near(0.0, 0.35),
            s.roll.count(0, 2),
            s.roll.unit(),
            s.roll.unit(),
        );
        // The nearer ones lie at anchor, the others sail.
        let sailing = k % 3 == 0;
        let off = if sailing {
            95.0 + 190.0 * off
        } else {
            30.0 + 60.0 * off
        };
        let (at, _) = quay.at(down, -off);
        let size = match size {
            u if u < 0.42 && !sailing => Boat::Small,
            u if u < 0.9 => Boat::Middle,
            _ => Boat::Large,
        };
        let stem = [libm::sinf(yaw), libm::cosf(yaw)];
        s.moor(
            quay,
            &mut berths,
            size,
            at,
            stem,
            colour,
            sailing || sails < 0.15,
            3.0,
        );
    }

    // On the stones: bollards along the edge, goods, a crane or two.
    if quay.built {
        let mut at = 5.0;
        while at < long - 4.0 {
            let (spot, run) = quay.at(at, 0.75);
            let clear = |&(other, off): &(f32, f32)| {
                off > 14.0 || (at - other).abs() > if off < 12.5 { 2.6 } else { 9.0 }
            };
            if kept.iter().all(clear) {
                s.work(Piece::Bollard, spot, neg(back(run)), High::Sea(deck));
            }
            at += 9.0;
        }
    }
    let cranes = usize::from(s.roll.chance(0.3 + 0.5 * settled))
        + usize::from(s.roll.chance(0.35 * settled));
    for _ in 0..cranes {
        let at = s.roll.between(0.1, 0.9) * long;
        if quay.built
            && kept
                .iter()
                .all(|&(other, off)| off > 14.0 || (at - other).abs() > 7.0)
        {
            let (spot, run) = quay.at(at, 3.1);
            s.work(Piece::Crane, spot, neg(back(run)), High::Sea(deck));
        }
    }
    let heaps = 3 + (9.0 * settled) as usize;
    for _ in 0..heaps {
        let (at, which, turn) = (
            s.roll.between(6.0, long - 6.0),
            s.roll.count(0, 2),
            s.roll.near(0.0, 0.4),
        );
        let inland = if quay.built { 2.7 } else { wide - 1.0 };
        let (spot, run) = quay.at(at, inland);
        let world = s.out(spot);
        let clear = kept
            .iter()
            .all(|&(other, off)| off > 14.0 || (at - other).abs() > 4.5);
        if clear && !s.works_near(world, 4.6) {
            let sea = neg(back(run));
            let look = [sea[0] + run[0] * turn, sea[1] + run[1] * turn];
            let high = if quay.built {
                High::Sea(deck)
            } else {
                High::Ground
            };
            s.work(Piece::Goods(which), spot, look, high);
        }
    }
}

/// An oblong of the world whose middle lies `ahead` metres from `from` along
/// `out`, `half` to its sides and its ends.
fn lot_along(s: &Site<'_>, from: Point, out: Point, ahead: f32, half: [f32; 2]) -> Lot {
    Lot {
        frame: s.frame([from[0] + out[0] * ahead, from[1] + out[1] * ahead], out),
        half,
    }
}

/// The wall round a mole: down both its sides and round its head.
fn mole_wall(s: &mut Site<'_>, quay: &Quay, mole: &Mole) {
    let head = mole.line[mole.line.len() - 1];
    let round = mole.room + FALL;
    let side_off = mole.half + FALL;
    let long = length(&mole.line);
    for side in [-1.0, 1.0] {
        let mut down = 0.0;
        while down < long {
            let (at, run) = along(&mole.line, down);
            let out = back(run).map(|v| v * side);
            let face = [at[0] + out[0] * side_off, at[1] + out[1] * side_off];
            let (near, along_edge) = quay.at(quay.nearest(face), 0.0);
            let inland = back(along_edge);
            let past = (near[0] - face[0]) * inland[0] + (near[1] - face[1]) * inland[1];
            if past > 2.5 && apart(face, head) > round - 1.0 {
                let stands = side_off - QUAY_STANDS;
                let at = [at[0] + out[0] * stands, at[1] + out[1] * stands];
                s.work(Piece::Quay, at, out, High::Ground);
            }
            down += QUAY * 0.94;
        }
    }
    let n = (std::f32::consts::TAU * round / QUAY).ceil();
    for k in 0..n as usize {
        let turn = k as f32 / n * std::f32::consts::TAU;
        let out = [libm::sinf(turn), libm::cosf(turn)];
        let face = [head[0] + out[0] * round, head[1] + out[1] * round];
        // Open where the mole comes in.
        let (mut down, mut off) = (0.0, f32::MAX);
        while down < long - mole.room {
            off = off.min(apart(along(&mole.line, down).0, face));
            down += 2.0;
        }
        if off > side_off + 1.0 {
            let stands = round - QUAY_STANDS;
            let at = [head[0] + out[0] * stands, head[1] + out[1] * stands];
            s.work(Piece::Quay, at, out, High::Ground);
        }
    }
}

/// What stands about on the quay and its square.
///
/// `wide` is the quay's street, and `from` where along it the visitor comes.
fn lively(
    s: &mut Site<'_>,
    quay: &Quay,
    square: &Lot,
    middle: f32,
    half: [f32; 2],
    (wide, from): (f32, f32),
) {
    let settled = s.sliders.settled;
    let long = quay.long();
    let centre = s.seat.frame.own(square.frame.at);
    s.thing(centre, [0.0, 1.0], 3.4, Use::Centre);
    let round = 3 + (4.0 * settled) as usize;
    for k in 0..round {
        let turn = (k as f32 + s.roll.between(0.1, 0.9)) / round as f32 * std::f32::consts::TAU;
        let out = [libm::sinf(turn), libm::cosf(turn)];
        let at = [out[0] * (half[0] - 4.0), out[1] * (half[1] - 3.4)];
        let frame = square.frame.sub(at, neg(out));
        s.thing_at(frame, 2.0, Use::Market);
    }
    // Stalls along the quay, and lamps and benches that look at the water.
    let stands = if quay.built {
        DECK + 0.9
    } else {
        QUAY_STANDS + 0.6
    };
    let mut at = s.roll.between(10.0, 18.0);
    let mut k = 0;
    while at < long - 8.0 {
        let (stall, step) = (
            s.roll.chance(0.15 + 0.2 * settled),
            s.roll.between(11.0, 16.0),
        );
        let (spot, run) = quay.at(at, stands);
        // Nothing in the first steps of one who comes this way.
        let met = (at - from).abs() < 27.0;
        if met {
            // Free.
        } else if k % 2 == 0 {
            s.thing(spot, neg(back(run)), 0.9, Use::Wayside);
        } else if stall && (at - middle).abs() > half[0] {
            let (spot, _) = quay.at(at, wide - 2.6);
            s.thing(spot, neg(back(run)), 2.0, Use::Market);
        }
        k += 1;
        at += step;
    }
}

impl Site<'_> {
    /// Keeps `lot` as a square is kept: a little room all round it.
    fn keep_clear(&mut self, lot: Lot) {
        self.take(lot, super::CLEAR);
    }

    /// Room at the water for a building made for it, at the seat's point
    /// `at`, looking along `ahead`: whether there is any.
    fn shore_stand(&mut self, at: Point, ahead: Point, room: f32) -> bool {
        let frame = self.frame(at, ahead);
        let lot = Lot {
            frame,
            half: [room * 0.9; 2],
        };
        // On the quay's own street, which ends here.
        let free = self
            .taken
            .iter()
            .skip(1)
            .all(|(other, clear)| !lot.meets(other, *clear));
        if free {
            self.take(lot, 0.5);
            self.shore_stands.push(super::Stand { frame, room });
        }
        free
    }

    fn work(&mut self, piece: Piece, at: Point, ahead: Point, high: High) {
        let frame = self.frame(at, ahead);
        self.works.push(Work { piece, frame, high });
    }

    /// Whether the water at the seat's point `p` is `deep` metres, the mole
    /// `clear` metres off.
    fn afloat(&self, quay: &Quay, p: Point, deep: f32, clear: f32) -> bool {
        let world = self.out(p);
        let half = self.probe.half_extent() - 14.0;
        let wet = world.iter().all(|v| v.abs() < half)
            && self.probe.height_between(world) < self.probe.water_y() - deep;
        wet && quay.mole.as_ref().is_none_or(|mole| {
            let head = mole.line[mole.line.len() - 1];
            apart(head, p) > mole.room + FALL + clear
                && mole
                    .line
                    .windows(2)
                    .all(|pair| off_line(p, pair[0], pair[1]) > mole.half + FALL + clear)
        })
    }

    /// A boat of `size` at the seat's point `at`, her stem along `stem`,
    /// where she floats free of the others: whether she does.
    #[allow(clippy::too_many_arguments)]
    fn moor(
        &mut self,
        quay: &Quay,
        berths: &mut Vec<Lot>,
        size: Boat,
        at: Point,
        stem: Point,
        colour: usize,
        under_sail: bool,
        clear: f32,
    ) -> bool {
        let [long, beam] = size.half();
        let stem = unit(stem);
        let deep = match size {
            Boat::Small => 0.5,
            Boat::Middle => 1.0,
            Boat::Large => 1.7,
        };
        // At the wall the probe reads the slope under it as shoal.
        let ends =
            [-0.9, 0.0, 0.9].map(|t| [at[0] + stem[0] * long * t, at[1] + stem[1] * long * t]);
        let floats = ends.iter().all(|&p| self.afloat(quay, p, deep, 0.8 + beam));
        let lot = Lot {
            frame: self.frame(at, stem),
            half: [beam, long],
        };
        let free = berths.iter().all(|other| !lot.meets(other, 0.3 + clear));
        if !(floats && free) {
            return false;
        }
        berths.push(lot);
        // The frame whose right hand is her stem.
        let ahead = [stem[1], -stem[0]];
        let piece = Piece::Boat {
            size,
            colour,
            under_sail,
        };
        self.work(piece, at, ahead, High::Sea(0.0));
        true
    }
}

/// How far `p` lies from the stretch from `a` to `b` (m).
fn off_line(p: Point, a: Point, b: Point) -> f32 {
    let (vx, vz) = (b[0] - a[0], b[1] - a[1]);
    let long = vx * vx + vz * vz;
    let t = if long > 0.0 {
        (((p[0] - a[0]) * vx + (p[1] - a[1]) * vz) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    apart(p, [a[0] + vx * t, a[1] + vz * t])
}
