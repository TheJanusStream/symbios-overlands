//! Places to find: what lies out in a seeded world, away from its town, for
//! whoever goes and looks (#2120).
//!
//! A world has three to five of them, and each is on ground its land has
//! anyway - its highest top, the edge of a drop, a shore, an island nobody
//! walks to, a glade, a hollow, a cave in the hill ([`Spot`]) - so every land
//! has its own. A painted trail leads to each from the town's ways, or from
//! the trail to the one before; a signpost where it leaves the town says what
//! lies at its end; and what stands there is [`stand`]'s.
//!
//! A land with high ground across the way may get a tunnel through it, and a
//! hill a cave ([`hollow`]). Neither goes near the town.
//!
//! All of it is sited after everything else that stands, on dice of its own:
//! a world without it would be the same world.

pub mod hollow;
pub mod made;
pub mod stand;

use super::afoot::{Afoot, Reached, Under};
use super::land::{Roll, apart, unit};
use super::siting::{RIM, TerrainProbe};
use super::town::{Lot, Town, along, length};
use super::woods::{Crop, Grove};
use crate::pds::{Fp, LandShapeKind, ShapedPiece};
use crate::seeded::{Aspect, Recipe};
use hollow::{Cave, Through};

const FINDS_SALT: u64 = 0x2120_F1D5_2120_F1D5;

/// How far a place to find lies off everything the town has built (m).
const OFF_TOWN: f32 = 62.0;

/// How far two of them lie apart (m).
const APART: f32 = 85.0;

/// How long the way to one is, at the least and at the most, and best (m).
const NEAREST: f32 = 75.0;
const FARTHEST: f32 = 760.0;
const BEST: f32 = 260.0;

/// The ground one takes (m).
pub const ROOM: f32 = 7.5;

/// What the ground of one has to be like.
struct Fit {
    /// How long the way is at the least, and how far off the town it lies (m).
    nearest: f32,
    off_town: f32,
    /// How uneven it may be, as the sites are read and as feet have it (m).
    relief: [f32; 2],
}

const EVEN: Fit = Fit {
    nearest: NEAREST,
    off_town: OFF_TOWN,
    relief: [2.4, 3.6],
};

/// What a land has to do with that has hardly anything even.
const ROUGH: Fit = Fit {
    nearest: NEAREST * 0.7,
    off_town: OFF_TOWN * 0.6,
    relief: [4.2, 5.0],
};

/// Fewer spots than this to choose among are too few.
const FEW: usize = 40;

/// The most shapes a land may have with those of its places: what the
/// editor's list of shapes is made for.
const MOST_SHAPES: usize = 88;

/// What kind of ground a place to find lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Spot {
    /// The top of something.
    Summit,
    /// Where the ground falls away.
    Ledge,
    /// By the sea.
    Shore,
    /// Land one swims to.
    Island,
    /// A glade in a wood.
    Glade,
    /// Out in the open.
    Open,
    /// Lower than all round it.
    Hollow,
    /// In a hill.
    Cave,
}

impl Spot {
    pub const ALL: [Self; 8] = [
        Self::Summit,
        Self::Ledge,
        Self::Shore,
        Self::Island,
        Self::Glade,
        Self::Open,
        Self::Hollow,
        Self::Cave,
    ];

    /// How likely a world looks for one of these first.
    fn weight(self) -> u32 {
        match self {
            Self::Summit | Self::Cave => 5,
            Self::Ledge | Self::Island | Self::Glade => 4,
            Self::Shore | Self::Hollow => 3,
            Self::Open => 2,
        }
    }
}

/// A place to find.
#[derive(Clone, Debug)]
pub struct Find {
    pub spot: Spot,
    /// Its middle, world XZ.
    pub at: [f32; 2],
    /// What one looks at there: the drop, the water, the town; in a cave the
    /// way in, and where there is nothing to look at the way on. A unit
    /// vector.
    pub view: [f32; 2],
    /// The way back to where one came from, a unit vector.
    pub back: [f32; 2],
    /// The way to it, from the town's ways, point by point; through a tunnel
    /// it is one long step, and part of it may be water.
    pub way: Vec<[f32; 2]>,
    /// How long that is, as one tires of it (m).
    pub far: f32,
    /// How high its floor lies where that is not the land's own: in a cave.
    pub cave: Option<Cave>,
}

impl Find {
    /// How high one stands there, over the land's own ground at `probe` (m).
    pub fn height(&self, probe: &TerrainProbe) -> f32 {
        self.cave
            .as_ref()
            .map_or_else(|| probe.height_between(self.at), |cave| cave.floor)
    }
}

/// All that a world has to be found.
#[derive(Clone, Debug, Default)]
pub struct Finds {
    /// The nearest first.
    pub finds: Vec<Find>,
    pub through: Option<Through>,
    /// Where the visitor arrives.
    pub arrival: [f32; 2],
    /// The ways that are painted, world XZ.
    pub trails: Vec<Vec<[f32; 2]>>,
    /// What it asks of the ground.
    pub shapes: Vec<ShapedPiece>,
}

/// What a world has already.
pub struct Asked<'a> {
    pub recipe: &'a Recipe,
    pub town: &'a Town,
    pub probe: &'a TerrainProbe,
    /// The same, read as finely as feet have it.
    pub ground: &'a TerrainProbe,
    /// All that is built beside the town's houses: where, and how wide (m).
    pub built: &'a [([f32; 2], f32)],
    /// The ground its farms plough, and its lakes stand in.
    pub fields: &'a [Lot],
    pub woods: &'a [Grove],
    /// How many shapes its land has.
    pub shapes: usize,
}

impl Asked<'_> {
    /// The ground as one walks it round all that stands.
    pub fn afoot(&self) -> Afoot {
        let town = self.town;
        let lots: Vec<Lot> = town
            .plots
            .iter()
            .chain(&town.broken)
            .map(|plot| plot.lot)
            .chain(town.fields.iter().chain(self.fields).copied())
            .collect();
        let mut walked = Afoot::new(self.ground, &lots, self.built);
        for street in &town.streets {
            walked.pave(&street.line);
        }
        walked
    }

    /// Where one sets out from: the town's streets, and the land's ways.
    pub fn ways(&self) -> Vec<[f32; 2]> {
        let on = |line: &[[f32; 2]]| {
            let steps = (length(line) / 5.0) as usize;
            (0..=steps)
                .map(|k| along(line, k as f32 * 5.0).0)
                .collect::<Vec<_>>()
        };
        self.town
            .streets
            .iter()
            .flat_map(|street| on(&street.line))
            .collect()
    }

    /// How far `p` lies off all that the town has built (m).
    fn off_town(&self, p: [f32; 2]) -> f32 {
        let town = self.town;
        let plots = town.plots.iter().chain(&town.broken);
        let houses = plots.map(|plot| apart(plot.lot.frame.at, p) - 6.0);
        let built = self.built.iter().map(|&(at, r)| apart(at, p) - r);
        houses
            .chain(built)
            .chain([apart(town.arrival.at, p)])
            .fold(f32::MAX, f32::min)
    }

    /// The nearest points of the town's ways (m).
    fn off_ways(&self, ways: &[[f32; 2]], p: [f32; 2]) -> f32 {
        ways.iter().map(|&at| apart(at, p)).fold(f32::MAX, f32::min)
    }
}

/// Somewhere a place to find could be, and what speaks for it.
#[derive(Clone, Debug)]
struct Chance {
    spot: Spot,
    at: [f32; 2],
    view: Option<[f32; 2]>,
    score: f32,
    cave: Option<Cave>,
}

/// Whether one sees `b` from `a` over the land, both `up` metres over it.
fn sees(probe: &TerrainProbe, a: [f32; 2], b: [f32; 2], up: f32) -> bool {
    let steps = (apart(a, b) / 10.0) as usize;
    let (from, to) = (probe.height_between(a) + up, probe.height_between(b) + up);
    (1..steps).all(|k| {
        let t = k as f32 / steps as f32;
        let at = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        probe.height_between(at) < from + (to - from) * t
    })
}

/// What a world has to be found, and the ground as one walks it then.
pub fn choose(asked: &Asked) -> (Finds, Afoot) {
    let recipe = asked.recipe;
    let mut roll = Roll::new(
        recipe.seed_of(Aspect::Land) ^ recipe.seed_of(Aspect::Place).rotate_left(17) ^ FINDS_SALT,
    );
    let probe = asked.probe;
    let mut walked = asked.afoot();
    let ways = asked.ways();
    let mut finds = Finds {
        arrival: asked.town.arrival.at,
        ..Default::default()
    };
    if ways.is_empty() {
        return (finds, walked);
    }
    let mut room = MOST_SHAPES.saturating_sub(asked.shapes);
    let on_foot = walked.reach(&ways, false);

    // A way through the hill first: it is part of the land for what follows.
    let made = hollow::made(recipe.theme, &mut roll);
    let feet = hollow::feet(asked, &ways, &walked, &on_foot);
    let digs = roll.chance(0.7);
    let through = if digs && room >= 10 {
        hollow::through(probe, &mut walked, &on_foot, &feet, made)
    } else {
        None
    };
    let mut from = ways.clone();
    let mut on_foot = on_foot;
    if let Some(through) = &through {
        finds.shapes.extend(through.shapes(probe));
        room -= 5;
        on_foot = walked.reach(&from, false);
    }
    let swum = walked.reach(&from, true);

    let mut chances = chances(asked, &ways, &walked, [&on_foot, &swum], EVEN, &mut roll);
    if chances.len() < FEW {
        // A narrow land: nearer the town then, and on rougher ground.
        chances = self::chances(asked, &ways, &walked, [&on_foot, &swum], ROUGH, &mut roll);
    }
    // Not every hill is hollow.
    if room >= 8 && roll.chance(0.5) {
        let clear = |cave: &Cave| {
            through.as_ref().is_none_or(|through| {
                through.off(cave.mouth) > 45.0 && through.off(cave.middle) > 45.0
            })
        };
        chances.extend(
            hollow::caves(probe, &feet, made, recipe.sliders.dramatic)
                .into_iter()
                .filter(|(cave, _)| clear(cave))
                .map(|(cave, score)| Chance {
                    spot: Spot::Cave,
                    at: cave.mouth,
                    view: None,
                    score: score + roll.unit() * 0.4,
                    cave: Some(cave),
                }),
        );
    }
    // Past the tunnel is where one would like to find something.
    for chance in &mut chances {
        if let Some(through) = &through {
            let near = apart(chance.at, through.ends[1].at);
            chance.score += (1.0 - (near - 40.0).abs() / 90.0).max(0.0);
        }
    }

    // Rather three that are worth the walk than five.
    let many = roll.pick(&[3, 3, 4, 4, 5]);
    let mut order: Vec<Spot> = Vec::new();
    while order.len() < Spot::ALL.len() {
        let left: Vec<Spot> = Spot::ALL
            .into_iter()
            .filter(|spot| !order.contains(spot))
            .collect();
        order.extend(roll.weighted(&left, Spot::weight));
    }
    let mut chosen: Vec<Chance> = Vec::new();
    // Each kind once, and where a land has not enough of them, once more.
    for round in 0..4 {
        for &spot in &order {
            if chosen.len() >= if round == 0 { many } else { 3 } {
                break;
            }
            if spot == Spot::Cave && round > 0 {
                continue;
            }
            let gap = APART * [1.0, 1.0, 0.7, 0.45][round];
            let best = chances
                .iter()
                .filter(|chance| chance.spot == spot)
                .filter(|chance| chosen.iter().all(|c| apart(c.at, chance.at) >= gap))
                .map(|chance| {
                    let seen = chosen.iter().any(|c| sees(probe, c.at, chance.at, 2.0));
                    (chance.score + if seen { 0.3 } else { 0.0 }, chance)
                })
                .max_by(|a, b| a.0.total_cmp(&b.0));
            chosen.extend(best.map(|(_, chance)| chance.clone()));
        }
    }

    // The nearest first, each from the town or from a trail that is there.
    for chance in &chosen {
        if let Some(cave) = &chance.cave {
            finds.shapes.extend(cave.shapes(probe));
            room = room.saturating_sub(3);
        } else if room > 0 {
            finds.shapes.push(level(chance.at));
            room -= 1;
        }
    }
    let far = |reached: &Reached, chance: &Chance| {
        let island = chance.spot == Spot::Island;
        walked
            .far(if island { &swum } else { reached }, chance.at)
            .unwrap_or(f32::MAX)
    };
    chosen.sort_by(|a, b| far(&on_foot, a).total_cmp(&far(&on_foot, b)));
    for chance in chosen {
        let reached = walked.reach(&from, chance.spot == Spot::Island);
        let Some(more) = walked.far(&reached, chance.at) else {
            continue;
        };
        let way = walked.way(&reached, chance.at);
        for part in walked.outdoors(&way) {
            let mut line = walked.worn(&part);
            clear_of(&mut line, asked.built);
            if line.last() == way.last() && chance.cave.is_none() {
                short_of(&mut line, ROOM * 0.6);
            }
            from.extend(&part);
            if length(&line) > 12.0 {
                finds.trails.push(line);
            }
        }
        if chance.cave.is_none() {
            finds.trails.extend(trodden(chance.at));
        }
        let back = back_along(&way, 9.0);
        // Out of the town, and not from where the trail leaves the last.
        let whole = walked.reach(&ways, chance.spot == Spot::Island);
        finds.finds.push(Find {
            spot: chance.spot,
            at: chance.cave.as_ref().map_or(chance.at, |cave| cave.middle),
            view: match (chance.view, &chance.cave) {
                (Some(view), _) => view,
                (None, Some(_)) => back,
                (None, None) => back.map(|v| -v),
            },
            back: match &chance.cave {
                Some(cave) => unit([
                    cave.mouth[0] - cave.middle[0],
                    cave.mouth[1] - cave.middle[1],
                ]),
                None => back,
            },
            far: walked.far(&whole, chance.at).unwrap_or(more),
            way: walked.way(&whole, chance.at),
            cave: chance.cave,
        });
    }
    // The tunnel's own trail, where no place lies beyond it.
    if let Some(through) = &through {
        for end in &through.ends {
            let reached = walked.reach(&from, false);
            for part in walked.outdoors(&walked.way(&reached, end.at)) {
                from.extend(&part);
                let mut line = walked.worn(&part);
                clear_of(&mut line, asked.built);
                if length(&line) > 12.0 {
                    finds.trails.push(line);
                }
            }
        }
    }
    finds.through = through;
    (finds, walked)
}

/// The way back from the end of `way`, `far` metres of it.
pub fn back_along(way: &[[f32; 2]], far: f32) -> [f32; 2] {
    let Some(&end) = way.last() else {
        return [0.0, 1.0];
    };
    let before = way.iter().rev().find(|&&p| apart(p, end) >= far);
    let before = before.or(way.first()).copied().unwrap_or(end);
    unit([before[0] - end[0], before[1] - end[1]])
}

/// Lets `line` begin past what stands by the street it leaves: a street's own
/// lamps are nearer to it than a way across the land comes to anything.
fn clear_of(line: &mut Vec<[f32; 2]>, built: &[([f32; 2], f32)]) {
    /// Half as wide as a trail is painted (m).
    const HALF: f32 = 1.0;
    while let [first, second, ..] = line[..] {
        let grazes = built
            .iter()
            .any(|&(at, r)| crate::room::paths::off_segment(at, first, second) < r + HALF);
        if !grazes {
            break;
        }
        let long = apart(first, second);
        if long <= 1.0 {
            line.remove(0);
        } else {
            line[0] = [0, 1].map(|i| first[i] + (second[i] - first[i]) / long);
        }
    }
}

/// Takes the last `off` metres from `line`.
fn short_of(line: &mut Vec<[f32; 2]>, off: f32) {
    let left = length(line) - off;
    if left < 1.0 {
        return;
    }
    let (end, _) = along(line, left);
    let mut down = 0.0;
    let mut keep = 1;
    for pair in line.windows(2) {
        down += apart(pair[0], pair[1]);
        if down >= left {
            break;
        }
        keep += 1;
    }
    line.truncate(keep);
    line.push(end);
}

/// The ground where people stand about at `at`: a round, and what lies in it.
fn trodden(at: [f32; 2]) -> [Vec<[f32; 2]>; 2] {
    let out = |r: f32, k: usize| [at[0] + RIM[k % 24][0] * r, at[1] + RIM[k % 24][1] * r];
    [
        (0..=8).map(|k| out(3.4, k * 3)).collect(),
        vec![out(1.6, 2), out(1.6, 14)],
    ]
}

/// The ground of a place at `at` made even: whatever stands there stands
/// upright and on it.
fn level(at: [f32; 2]) -> ShapedPiece {
    let mut piece = ShapedPiece::new(LandShapeKind::Level, [at]);
    piece.width = Fp(ROOM * 1.7);
    piece.sides = Fp(5.0);
    piece.height = Fp(0.0);
    piece.weathered = Fp(0.0);
    piece.seeded = true;
    piece
}

/// Everywhere on the land that a place to find could be.
fn chances(
    asked: &Asked,
    ways: &[[f32; 2]],
    walked: &Afoot,
    [on_foot, swum]: [&Reached; 2],
    fit: Fit,
    roll: &mut Roll,
) -> Vec<Chance> {
    let probe = asked.probe;
    let mut found = Vec::new();
    let half = probe.half_extent() - 40.0;
    let steps = (2.0 * half / 10.0) as usize;
    let landmark = asked.town.landmark.frame.at;
    for c in 0..steps * steps {
        let luck = roll.unit() * 0.35;
        let at = [
            (c % steps) as f32 * 10.0 - half,
            (c / steps) as f32 * 10.0 - half,
        ];
        if walked.under(at) != Under::Land {
            continue;
        }
        let (far, island) = match (walked.far(on_foot, at), walked.far(swum, at)) {
            (Some(far), _) => (far, false),
            (None, Some(far)) => (far, true),
            _ => continue,
        };
        if !(fit.nearest..=FARTHEST).contains(&far) {
            continue;
        }
        let ground = probe.footprint(at, ROOM);
        if ground.relief > fit.relief[0] || ground.above_water < 0.9 {
            continue;
        }
        // The same read finely: a creek is narrower than the probe's cells,
        // and a place made level in one lies under water.
        let fine = asked.ground.footprint(at, ROOM);
        if fine.relief > fit.relief[1] || fine.above_water < 0.7 {
            continue;
        }
        if asked.off_town(at) < fit.off_town || asked.off_ways(ways, at) < 24.0 {
            continue;
        }
        let base = luck - (far - BEST).abs() / 420.0;
        let mut add = |spot: Spot, score: f32, view: Option<[f32; 2]>| {
            found.push(Chance {
                spot,
                at,
                view,
                score: base + score,
                cave: None,
            });
        };
        if island {
            add(Spot::Island, 1.0 - ground.relief * 0.1, None);
            continue;
        }
        let over = probe.prominence(at);
        if over > 5.0 {
            let seen = sees(probe, at, landmark, 3.0);
            let toward = unit([landmark[0] - at[0], landmark[1] - at[1]]);
            add(
                Spot::Summit,
                (over / 14.0).min(1.6) + if seen { 0.4 } else { 0.0 },
                seen.then_some(toward),
            );
        }
        let here = probe.height_between(at);
        let falls = |r: f32, [dx, dz]: [f32; 2]| {
            here - probe.height_between([at[0] + dx * r, at[1] + dz * r])
        };
        let drop = RIM
            .iter()
            .map(|&way| (falls(26.0, way).min(falls(40.0, way)), way))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((down, way)) = drop
            && down > 9.0
        {
            add(Spot::Ledge, (down / 18.0).min(1.5), Some(way));
        }
        let shore = probe.shore_distance(at);
        if (8.0..=26.0).contains(&shore)
            && ground.above_water < 5.0
            && let Some(way) = probe.toward_water(at, 40.0)
        {
            add(Spot::Shore, 0.6, Some(way));
        }
        let glade = asked.woods.iter().any(|grove| {
            matches!(grove.crop, Crop::Stand(_))
                && grove.radius >= 14.0
                && apart(grove.at, at) < grove.radius * 0.55
        });
        if glade {
            add(Spot::Glade, 0.6, None);
        }
        if over < -5.0 {
            add(Spot::Hollow, (-over / 16.0).min(1.0), None);
        }
        if over.abs() < 3.0 && ground.relief < 1.2 {
            add(Spot::Open, 0.2, None);
        }
    }
    found
}

#[cfg(test)]
mod tests;
