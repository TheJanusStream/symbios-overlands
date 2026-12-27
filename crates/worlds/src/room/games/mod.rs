//! The game of a seeded world (#2120): every second one has something to play,
//! laid out through its town, its trails and its places to find.
//!
//! A world's recipe says which ([`Game`]); this module finds the ground for
//! it, and where that has none - no hill to climb - another game takes its
//! place ([`lay`]). All of it is what anybody could build with the play kit:
//! zones, tokens and one list of rules, which every visitor runs by
//! themselves.
//!
//! What every game keeps to:
//!
//! * a board by the arrival says its name and what to do, and the same words
//!   come up as one arrives;
//! * all of it is on ground one gets to on foot ([`Afoot`]): the way from
//!   piece to piece is found before a piece is laid;
//! * it ends with something to see ([`prize`]), and can be played again;
//! * everything it brings is named after [`GAME`], and its rules name nothing
//!   else: so it can be found again and taken away whole
//!   (`RoomRecord::take_away_game`).

mod beacons;
mod climb;
mod flame;
mod hunt;
mod kit;
mod prize;
mod race;
#[cfg(test)]
mod tests;
mod wisp;

use super::afoot::{Afoot, Reached, Under};
use super::finds::made::{self, Coats};
use super::finds::stand::Known;
use super::finds::{Find, Finds};
use super::land::{Roll, apart, unit};
use super::siting::{RIM, TerrainProbe};
use super::town::{Town, along, length};
use crate::pds::generator::{Generator, Placement};
use crate::seeded::names::GAME;
use crate::seeded::{Aspect, Game, Recipe};
pub use kit::Laid;
use kit::Table;

/// How fast one runs on the level, and what one needs besides (m/s, s): what
/// a clock is set by, for somebody who sees the way for the first time.
const PACE: f32 = 3.4;
const GRACE: f32 = 12.0;

/// How long `metres` take somebody who hurries (s).
fn seconds(metres: f32) -> u32 {
    (metres / PACE + GRACE) as u32
}

/// What a game is laid out on.
pub struct Asked<'a> {
    pub recipe: &'a Recipe,
    pub town: &'a Town,
    pub probe: &'a TerrainProbe,
    /// The ground round all that stands, the places to find with it.
    pub walked: &'a Afoot,
    /// All that stands beside the houses, those places with it, and how wide
    /// (m).
    pub stood: &'a [([f32; 2], f32)],
    pub finds: &'a Finds,
    pub known: &'a [Known],
    pub coats: Coats,
}

/// The ground as whoever plays sees it.
struct Field<'a> {
    probe: &'a TerrainProbe,
    walked: &'a Afoot,
    stood: &'a [([f32; 2], f32)],
    town: &'a Town,
    /// Where the visitor sets out, and how far all lies from there.
    home: [f32; 2],
    /// Where they arrive, which may be in a yard the ways do not show, and
    /// what they look towards.
    arrival: [f32; 2],
    toward: [f32; 2],
    reached: Reached,
    /// The places one walks to, and what they are called.
    places: Vec<Place>,
    finds: &'a Finds,
}

/// A place to find, as a game uses it.
#[derive(Clone, Debug)]
struct Place {
    name: &'static str,
    /// Before what stands there, where one comes in.
    at: [f32; 2],
    /// The way back from there, a unit vector.
    back: [f32; 2],
    /// Its floor, where it is not the land's (m).
    floor: Option<f32>,
    /// Where the way to it ends on the land: a cave's mouth.
    door: [f32; 2],
    /// How far it lies from the arrival (m).
    far: f32,
}

impl Field<'_> {
    /// The place `down` metres along `way` and the way it runs there; `None`
    /// in a tunnel, which is one long step of it, and between the houses of a
    /// narrow street.
    fn spot(&self, way: &[[f32; 2]], down: f32) -> Option<([f32; 2], [f32; 2])> {
        let (at, _) = along(way, down);
        let near = way.iter().map(|&p| apart(p, at)).fold(f32::MAX, f32::min);
        let before = along(way, (down - 5.0).max(0.0)).0;
        let after = along(way, down + 5.0).0;
        let run = unit([after[0] - before[0], after[1] - before[1]]);
        let open = near <= 4.0 && self.walked.under(at) == Under::Land;
        open.then_some((at, run))
    }

    /// The way from `from` to `to` on foot, and how long it is (m).
    fn way(&self, from: [f32; 2], to: [f32; 2]) -> Option<(Vec<[f32; 2]>, f32)> {
        let reached = self.walked.reach(&[from], false);
        let far = self.walked.far(&reached, to)?;
        Some((self.walked.way(&reached, to), far))
    }

    /// Points of `way` about `gap` metres apart, from `from` metres down it
    /// on, each with the way it runs there; none in a tunnel, and its end
    /// always.
    fn spots(&self, way: &[[f32; 2]], from: f32, gap: f32) -> Vec<([f32; 2], [f32; 2])> {
        let mut spots: Vec<([f32; 2], [f32; 2])> = Vec::new();
        let long = length(way);
        if long < from + 1.0 {
            return spots;
        }
        let count = ((long - from) / gap).round().max(1.0) as usize;
        for k in 0..=count {
            let down = from + (long - from) * k as f32 / count as f32;
            spots.extend(self.spot(way, down));
        }
        spots
    }

    /// Where `p` is for somebody who has just arrived.
    fn side(&self, p: [f32; 2]) -> &'static str {
        let way = unit([p[0] - self.arrival[0], p[1] - self.arrival[1]]);
        let [ax, az] = self.toward;
        let (on, right) = (way[0] * ax + way[1] * az, way[1] * ax - way[0] * az);
        match () {
            () if on > 0.75 => "ahead of you",
            () if on < -0.7 => "behind you",
            () if right > 0.0 => "to your right",
            () => "to your left",
        }
    }

    /// Whether something `r` metres wide has room at `p` between all that
    /// stands, measured and not read off the map of the ways: in a narrow
    /// street no point of that is four metres off a wall.
    fn free(&self, p: [f32; 2], r: f32) -> bool {
        let plots = self.town.plots.iter().chain(&self.town.broken);
        let ground = self.probe.footprint(p, r.max(1.5));
        ground.relief < 1.6
            && ground.above_water > 0.4
            && plots.map(|plot| plot.lot).all(|lot| lot.off(p) > r + 0.6)
            && self.town.fields.iter().all(|lot| lot.off(p) > r)
            && self
                .stood
                .iter()
                .all(|&(there, wide)| apart(there, p) > wide + r + 0.4)
    }

    /// The nearest free ground for something `r` metres wide to `at`, from
    /// `least` to `most` metres off, in the streets.
    fn street_by(&self, at: [f32; 2], r: f32, least: f32, most: f32) -> Option<[f32; 2]> {
        let rings = (0..).map(|k| least + k as f32 * 1.5);
        rings.take_while(|&out| out <= most).find_map(|out| {
            RIM.iter()
                .map(|[dx, dz]| [at[0] + dx * out, at[1] + dz * out])
                .find(|&p| self.free(p, r))
        })
    }

    /// Room for something `r` metres wide within `most` metres of `at`, the
    /// nearest to `best` metres off: open ground, about level.
    fn room_by(&self, at: [f32; 2], r: f32, best: f32, most: f32) -> Option<[f32; 2]> {
        self.room_where(at, r, best, most, |_| true)
    }

    /// [`Self::room_by`], where `fits` holds.
    fn room_where(
        &self,
        at: [f32; 2],
        r: f32,
        best: f32,
        most: f32,
        fits: impl Fn([f32; 2]) -> bool,
    ) -> Option<[f32; 2]> {
        let mut found: Option<(f32, [f32; 2])> = None;
        for ring in 1..=(most / 2.0) as usize {
            let out = ring as f32 * 2.0;
            for &[dx, dz] in &RIM {
                let p = [at[0] + dx * out, at[1] + dz * out];
                let score = (out - best).abs();
                if found.is_some_and(|(kept, _)| kept <= score) || !fits(p) {
                    continue;
                }
                let ground = self.probe.footprint(p, r.max(1.5));
                if self.walked.under(p) == Under::Land
                    && ground.relief < 1.6
                    && ground.above_water > 0.4
                    && self.walked.straight(at, p)
                {
                    found = Some((score, p));
                }
            }
        }
        found.map(|(_, p)| p)
    }
}

/// The ground before what stands at `find`.
fn before(find: &Find) -> [f32; 2] {
    let out = match &find.cave {
        Some(cave) => cave.hall * 0.4,
        None => 3.4,
    };
    [
        find.at[0] + find.back[0] * out,
        find.at[1] + find.back[1] * out,
    ]
}

/// Where the way to `find` ends: at its edge, for what stands in it is walked
/// round, or at a cave's mouth.
fn door(walked: &Afoot, find: &Find) -> Option<[f32; 2]> {
    let first = find.cave.as_ref().map_or(before(find), |cave| cave.mouth);
    (0..=4)
        .map(|k| {
            let out = 2.5 * k as f32;
            [first[0] + find.back[0] * out, first[1] + find.back[1] * out]
        })
        .find(|&p| walked.under(p) == Under::Land)
}

/// Where one stands at `find` clear of all that `stood` there: at `at`, or
/// the nearest to it. What is to be picked up lies nowhere else.
fn clear(find: &Find, at: [f32; 2], stood: &[([f32; 2], f32)]) -> [f32; 2] {
    /// Half a body, and an arm's length (m).
    const ELBOWS: f32 = 0.9;
    let room = |p: [f32; 2]| {
        stood
            .iter()
            .map(|&(there, r)| apart(there, p) - r)
            .fold(ELBOWS, f32::min)
    };
    let within = |p: &[f32; 2]| {
        let cave = find.cave.as_ref();
        cave.is_none_or(|cave| apart(cave.middle, *p) < cave.hall - 1.2)
    };
    let mut best = (room(at), at);
    for ring in 1..=16 {
        if best.0 >= ELBOWS {
            break;
        }
        let out = ring as f32 * 0.5;
        for &[dx, dz] in &RIM {
            let p = [at[0] + dx * out, at[1] + dz * out];
            if within(&p) && room(p) > best.0 {
                best = (room(p), p);
            }
        }
    }
    best.1
}

/// Lays out the game of a world, or another where its ground has no room for
/// that one; `None` where the recipe says none.
pub fn lay(asked: &Asked) -> Option<Laid> {
    let recipe = asked.recipe;
    if recipe.game == Game::None {
        return None;
    }
    let walked = asked.walked;
    let arrival = asked.town.arrival;
    // Where one lands, or ground near it that the ways to the places begin
    // at: a landing in a narrow yard has walls all round, as the map of the
    // ways sees it. A few steps more for each place that is reached from there.
    const WORTH: f32 = 45.0;
    let doors: Vec<[f32; 2]> = asked
        .finds
        .finds
        .iter()
        .filter_map(|find| door(walked, find))
        .collect();
    let home = doors
        .iter()
        .filter_map(|&from| {
            let round = walked.reach(&[from], false);
            let near = walked
                .points()
                .filter(|&p| walked.far(&round, p).is_some())
                .map(|p| (apart(p, arrival.at), p))
                .filter(|&(off, _)| off < 120.0)
                .min_by(|a, b| a.0.total_cmp(&b.0))?;
            let met = doors.iter().filter(|&&p| walked.far(&round, p).is_some());
            Some((near.0 - WORTH * met.count() as f32, near.1))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    let reached = walked.reach(&[home], false);
    let places = asked
        .finds
        .finds
        .iter()
        .zip(asked.known)
        .filter_map(|(find, known)| {
            let door = door(walked, find)?;
            let far = walked.far(&reached, door)?;
            // Some of what stands there takes the ground before it too.
            let free = find.cave.is_some() || walked.under(before(find)) == Under::Land;
            Some(Place {
                name: known.name,
                at: clear(find, if free { before(find) } else { door }, asked.stood),
                back: find.back,
                floor: find.cave.as_ref().map(|cave| cave.floor),
                door,
                far,
            })
        })
        .collect();
    let field = Field {
        probe: asked.probe,
        walked,
        stood: asked.stood,
        town: asked.town,
        home,
        arrival: arrival.at,
        toward: unit([
            arrival.toward[0] - arrival.at[0],
            arrival.toward[1] - arrival.at[1],
        ]),
        reached,
        places,
        finds: asked.finds,
    };
    let seed = recipe.seed_of(Aspect::Game);
    std::iter::once(recipe.game)
        .chain([Game::Hunt, Game::Wisp, Game::Flame, Game::Race, Game::Climb])
        .find_map(|game| {
            // Each on dice of its own: what one tried moves no other.
            let mut table = Table::new(game, Roll::new(seed), asked.coats);
            let laid = match game {
                Game::None => None,
                Game::Hunt => hunt::lay(&field, &mut table),
                Game::Race => race::lay(&field, &mut table),
                Game::Climb => climb::lay(&field, &mut table),
                Game::Beacons => beacons::lay(&field, &mut table),
                Game::Flame => flame::lay(&field, &mut table),
                Game::Wisp => wisp::lay(&field, &mut table),
            };
            laid.map(|()| table.laid())
        })
}
