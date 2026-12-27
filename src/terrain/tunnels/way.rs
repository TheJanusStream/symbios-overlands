//! Where a tunnel runs: its rings, one behind the other from mouth to mouth,
//! and the floor under each - or why there can be none.

use bevy::math::DVec2;

use crate::pds::{ShapedPiece, TunnelEnd, TunnelMade, limits};

/// How much land has to lie over a vault for the hill to hold it (m).
const COVER: f64 = 0.3;
/// The steepest a way through may be before it is a cave instead: one in
/// three, which a person walks and most cars climb.
const STEEP: f64 = 0.34;
/// How far over the sea a mouth has to lie (m).
const DRY: f64 = 0.2;
/// The shortest way worth digging (m).
const SHORTEST: f64 = 6.0;
/// How many places across a ring the land is read at.
const ACROSS: usize = 9;

/// Why a tunnel is not there, each a sentence for whoever dug it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    TooShort,
    TooLong,
    PastTheEdge,
    TooSharp,
    NoHill,
    Drowned,
    TooMany,
}

impl Why {
    /// It in words.
    pub fn words(self) -> &'static str {
        match self {
            Self::TooShort => "Too short for a tunnel: put its ends further apart.",
            Self::TooLong => "Too long: a tunnel can be a kilometre at most.",
            Self::PastTheEdge => "It runs out of the world: keep it on the land.",
            Self::TooSharp => "It bends too sharply: spread its points, or make it narrower.",
            Self::NoHill => {
                "There is not enough hill over it: put it through higher land, or make it lower."
            }
            Self::Drowned => "Its mouth would be under water: begin it higher up.",
            Self::TooMany => "This world has as many tunnels as it can hold.",
        }
    }
}

/// One cross-section of a tunnel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    pub at: DVec2,
    /// The way on, level and of length one.
    pub on: DVec2,
    /// How far along the way (m).
    pub along: f64,
    /// Half its width, its floor and its headroom at the crown (m).
    pub half: f64,
    pub floor: f64,
    pub high: f64,
    /// How much of it lies under the open sky, 0 to 1.
    pub open: f64,
    /// How much of the day gets here, 0 to 1.
    pub light: f64,
}

impl Ring {
    /// Its place `u` across: -1 at the left wall, 1 at the right one.
    pub fn across(&self, u: f64) -> DVec2 {
        self.at + self.on.perp() * (u * self.half)
    }

    /// How high its vault is over its floor at `u` (m), its walls standing
    /// upright to the share `spring` of its headroom.
    pub fn vault(&self, u: f64, spring: f64) -> f64 {
        self.high * (spring + (1.0 - spring) * (1.0 - u * u).max(0.0).sqrt())
    }
}

/// A tunnel's way.
#[derive(Clone, Debug)]
pub(super) struct Way {
    pub rings: Vec<Ring>,
    /// Whether it ends in the hill.
    pub cave: bool,
    /// How steep its floor is, a rise over a run.
    pub steep: f64,
}

/// The share of the headroom its walls stand upright.
pub(super) fn spring(made: TunnelMade) -> f64 {
    match made {
        TunnelMade::Rock => 0.45,
        TunnelMade::Stone => 0.55,
        TunnelMade::Timber => 0.86,
        TunnelMade::Concrete => 0.7,
        TunnelMade::Metal => 0.4,
    }
}

/// The land a tunnel is dug through.
pub(super) struct Land<'a> {
    pub height: &'a dyn Fn(DVec2) -> f64,
    /// From its middle to its edge (m).
    pub half: f64,
    pub sea: Option<f64>,
}

impl Land<'_> {
    /// The highest ground across `at`, `half` to each side.
    fn highest(&self, at: DVec2, on: DVec2, half: f64) -> f64 {
        let steps = (half / 0.4).ceil().max(2.0) as i32;
        (-steps..=steps)
            .map(|n| (self.height)(at + on.perp() * (half * f64::from(n) / f64::from(steps))))
            .fold(f64::MIN, f64::max)
    }
}

/// The numbers of a tunnel's record as the wire holds them (#1704), so an
/// owner digs what their visitors do.
struct Numbers {
    half: f64,
    high: f64,
    chamber: f64,
    spring: f64,
}

/// Where `piece` runs through `land`.
pub(super) fn of(piece: &ShapedPiece, land: &Land) -> Result<Way, Why> {
    let wire = |v: crate::pds::Fp| f64::from(v.on_wire().0);
    let numbers = Numbers {
        half: wire(piece.width) / 2.0,
        high: wire(piece.height),
        chamber: wire(piece.sides),
        spring: spring(piece.made),
    };
    let mut line: Vec<DVec2> = Vec::new();
    for p in piece.line() {
        let p = DVec2::new(f64::from(p[0]), f64::from(p[1]));
        if line.last().is_none_or(|last| last.distance(p) > 0.05) {
            line.push(p);
        }
    }
    let long = length(&line);
    if long < SHORTEST.max(numbers.half * 1.5) {
        return Err(Why::TooShort);
    }
    if long > f64::from(limits::MAX_TUNNEL_LENGTH) {
        return Err(Why::TooLong);
    }

    let ends = [end(&line, false), end(&line, true)]
        .map(|(at, on)| land.highest(at, on, numbers.half) + 0.02);
    let steep = (ends[1] - ends[0]).abs() / long;
    let through = || {
        let line = smooth(&line, numbers.half)?;
        let rings = rings(&line, &numbers, None, land, |share| {
            ends[0] + (ends[1] - ends[0]) * share
        });
        let rings = opened(rings, &numbers, land, true)?;
        finish(rings, false, numbers.half, steep, land)
    };
    let cave = || {
        // The mouth is the lower end; of two alike the one laid first.
        let mut line = line.clone();
        let mut floor = ends[0];
        if ends[1] < ends[0] - 1.0 {
            line.reverse();
            floor = ends[1];
        }
        burrow(line, floor, &numbers, land)
    };
    match piece.end {
        TunnelEnd::Through => through(),
        TunnelEnd::Cave => cave(),
        TunnelEnd::Ground if steep <= STEEP => match through() {
            Err(Why::NoHill) => cave(),
            way => way,
        },
        TunnelEnd::Ground => match cave() {
            Err(Why::NoHill) => through(),
            way => way,
        },
    }
}

/// A cave along `line`, its floor level at `floor`: as deep as it was drawn,
/// or as far in as the hill still covers its chamber.
fn burrow(line: Vec<DVec2>, floor: f64, numbers: &Numbers, land: &Land) -> Result<Way, Why> {
    let long = length(&line);
    let mut deep = long;
    let mut why = Why::NoHill;
    while deep >= SHORTEST {
        let round = (numbers.half + numbers.chamber).min(deep * 0.6);
        let round = round.max(numbers.half);
        let drawn = cut_to(&line, deep);
        match smooth(&with_a_chamber(&drawn, round), numbers.half) {
            Ok(line) => {
                let rings = rings(&line, numbers, Some(round), land, |_| floor);
                match opened(rings, numbers, land, false) {
                    Ok(rings) => return finish(rings, true, round, 0.0, land),
                    Err(no) => why = no,
                }
            }
            Err(no) => why = no,
        }
        deep -= (long / 24.0).max(1.0);
    }
    Err(why)
}

fn length(line: &[DVec2]) -> f64 {
    line.windows(2).map(|run| run[0].distance(run[1])).sum()
}

/// One end of `line`, and the way it goes there.
fn end(line: &[DVec2], last: bool) -> (DVec2, DVec2) {
    let (at, before) = match (line, last) {
        ([first, second, ..], false) => (*first, *second),
        ([.., before, last], true) => (*last, *before),
        _ => return (line.first().copied().unwrap_or_default(), DVec2::X),
    };
    (at, (at - before).normalize_or(DVec2::X))
}

/// The place `along` metres down `line`.
fn place(line: &[DVec2], along: f64) -> DVec2 {
    let mut left = along.max(0.0);
    for run in line.windows(2) {
        let far = run[0].distance(run[1]);
        if left <= far && far > 0.0 {
            return run[0].lerp(run[1], left / far);
        }
        left -= far;
    }
    line.last().copied().unwrap_or_default()
}

/// The first `long` metres of `line`.
fn cut_to(line: &[DVec2], long: f64) -> Vec<DVec2> {
    let mut kept: Vec<DVec2> = Vec::new();
    let mut left = long;
    for run in line.windows(2) {
        kept.push(run[0]);
        let far = run[0].distance(run[1]);
        if left <= far {
            break;
        }
        left -= far;
    }
    kept.push(place(line, long));
    kept
}

/// `line` with room for a round chamber about its last point: straight for
/// as far as the chamber reaches, before that point and past it.
fn with_a_chamber(line: &[DVec2], round: f64) -> Vec<DVec2> {
    let long = length(line);
    let mut kept = cut_to(line, (long - round).max(0.0));
    let last = place(line, long);
    let from = kept.last().copied().unwrap_or_default();
    let on = (last - from).normalize_or(end(line, true).1);
    kept.push(last);
    kept.push(last + on * round);
    kept
}

/// `line` in even steps, and as smooth as its inner wall needs it: a bend
/// tighter than the tunnel is wide would fold it.
fn smooth(line: &[DVec2], half: f64) -> Result<Vec<DVec2>, Why> {
    let long = length(line);
    let step = (half * 0.6).clamp(1.2, 3.0);
    let count = (long / step).ceil().max(4.0) as usize;
    let mut at: Vec<DVec2> = (0..=count)
        .map(|n| place(line, long * n as f64 / count as f64))
        .collect();
    let room = half + 0.6;
    for _ in 0..60 {
        if !folds(&at, room) {
            return Ok(at);
        }
        for _ in 0..10 {
            let was = at.clone();
            for n in 1..count {
                at[n] = was[n].lerp((was[n - 1] + was[n + 1]) / 2.0, 0.6);
            }
        }
    }
    Err(Why::TooSharp)
}

/// The way on at each of `line`'s points.
fn headings(line: &[DVec2]) -> Vec<DVec2> {
    let last = line.len() - 1;
    (0..=last)
        .map(|n| (line[(n + 1).min(last)] - line[n.saturating_sub(1)]).normalize_or(DVec2::X))
        .collect()
}

/// Whether a wall `room` to either side of `line` runs backwards somewhere.
fn folds(line: &[DVec2], room: f64) -> bool {
    let on = headings(line);
    (1..line.len()).any(|n| {
        [-room, room].into_iter().any(|side| {
            let walls = [n - 1, n].map(|n| line[n] + on[n].perp() * side);
            let far = line[n].distance(line[n - 1]);
            (walls[1] - walls[0]).dot((on[n] + on[n - 1]) / 2.0) < 0.12 * far
        })
    })
}

/// The rings along `line`, a chamber of radius `chamber` about the point that
/// far before its end, their floor at `floor(share of the way)`.
fn rings(
    line: &[DVec2],
    numbers: &Numbers,
    chamber: Option<f64>,
    land: &Land,
    floor: impl Fn(f64) -> f64,
) -> Vec<Ring> {
    let long = length(line);
    let on = headings(line);
    let mut along = 0.0;
    let mut stops: Vec<(DVec2, DVec2, f64)> = Vec::new();
    for n in 0..line.len() {
        if n > 0 {
            along += line[n].distance(line[n - 1]);
        }
        stops.push((line[n], on[n], along));
    }
    if let Some(round) = chamber {
        // Its round wall in even turns, not in even steps: the way is
        // straight there.
        let middle = long - round;
        let last = end(line, true).1;
        let centre = place(line, middle);
        let from = libm::acos((numbers.half / round).clamp(0.0, 1.0));
        stops.retain(|(_, _, along)| *along < middle - round * libm::sin(from) - 0.3);
        let turns = 14;
        for n in 0..=turns {
            let turn = -from + (from + 1.52) * f64::from(n) / f64::from(turns);
            let out = round * libm::sin(turn);
            if stops.last().is_none_or(|(_, _, a)| middle + out > a + 0.2) {
                stops.push((centre + last * out, last, middle + out));
            }
        }
    }
    stops
        .into_iter()
        .map(|(at, on, along)| {
            let floor = floor(along / long.max(1e-6));
            let mut ring = Ring {
                at,
                on,
                along,
                half: numbers.half,
                floor,
                high: numbers.high,
                open: 0.0,
                light: 0.0,
            };
            if let Some(round) = chamber {
                let out = along - (long - round);
                let dome = (1.0 - (out / round).powi(2)).max(0.0).sqrt();
                ring.half = if out > 0.0 {
                    round * dome
                } else {
                    numbers.half.max(round * dome)
                };
                // Higher where it is wider, as far as the hill allows.
                let lift = (round - numbers.half) * 0.45 * dome;
                let room = across(&ring, land)
                    .map(|(_, ground)| ground)
                    .fold(f64::MAX, f64::min)
                    - floor
                    - COVER
                    - 0.7;
                ring.high = (ring.high + lift).min(room.max(ring.high));
            }
            ring
        })
        .collect()
}

/// The places across `ring` the land is read at, and its height there.
fn across<'a>(ring: &'a Ring, land: &'a Land) -> impl Iterator<Item = (f64, f64)> + 'a {
    (0..ACROSS).map(move |n| {
        let u = n as f64 / (ACROSS - 1) as f64 * 2.0 - 1.0;
        (u, (land.height)(ring.across(u)))
    })
}

/// `rings` from the mouth on, and to the other mouth where there are `two`:
/// what lies before the land last meets the floor is left as it is.
fn opened(
    mut rings: Vec<Ring>,
    numbers: &Numbers,
    land: &Land,
    two: bool,
) -> Result<Vec<Ring>, Why> {
    let covered: Vec<bool> = rings
        .iter()
        .map(|ring| {
            across(ring, land)
                .all(|(u, ground)| ground > ring.floor + ring.vault(u, numbers.spring) + COVER)
        })
        .collect();
    let first = covered.iter().position(|&is| is).ok_or(Why::NoHill)?;
    let last = covered.iter().rposition(|&is| is).ok_or(Why::NoHill)?;
    // One ring under the land is no tunnel, and a chamber without a roof no
    // cave.
    if last - first < 2 || (!two && last + 3 < rings.len()) {
        return Err(Why::NoHill);
    }
    let bare = |ring: &Ring| across(ring, land).all(|(_, ground)| ground <= ring.floor + 0.01);
    let end = if two {
        (last..rings.len())
            .find(|&n| bare(&rings[n]))
            .unwrap_or(rings.len() - 1)
    } else {
        rings.len() - 1
    };
    let begin = (0..=first).rev().find(|&n| bare(&rings[n])).unwrap_or(0);
    rings.truncate(end + 1);
    rings.drain(..begin);
    for ring in &mut rings {
        let open = across(ring, land)
            .filter(|(u, ground)| *ground < ring.floor + ring.vault(*u, numbers.spring))
            .count();
        ring.open = open as f64 / ACROSS as f64;
    }
    Ok(rings)
}

/// The last word on `rings`: whether they are on dry land, and how light it
/// is in each.
fn finish(
    mut rings: Vec<Ring>,
    cave: bool,
    widest: f64,
    steep: f64,
    land: &Land,
) -> Result<Way, Why> {
    let edge = land.half - 1.0;
    if rings.iter().any(|ring| {
        let far = ring.at.abs() + widest;
        far.x > edge || far.y > edge
    }) {
        return Err(Why::PastTheEdge);
    }
    if land
        .sea
        .is_some_and(|sea| rings.iter().any(|ring| ring.floor < sea + DRY))
    {
        return Err(Why::Drowned);
    }
    // The day falls in at every opening and is lost to the walls on the way.
    let mut light = 0.0_f64;
    let mut before = 0.0;
    let mut carry = |ring: &mut Ring| {
        let reach = (ring.half + ring.high / 2.0) * 2.0;
        light *= libm::exp(-(ring.along - before).abs() / reach);
        light = light.max(ring.open);
        before = ring.along;
        ring.light = ring.light.max(light);
    };
    rings.iter_mut().for_each(&mut carry);
    rings.iter_mut().rev().for_each(&mut carry);
    Ok(Way { rings, cave, steep })
}
