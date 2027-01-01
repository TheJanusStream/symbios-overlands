//! What stands in the yards between Berlin's houses (#2162): a playground, a
//! washing green, a table for tennis, a chestnut with a bench round it, a
//! gardener's hut and a row of cabbages.
//!
//! The city's data says nothing of them. It says where the houses stand and
//! how each block is built up, and a yard is furnished as such a yard is in
//! Berlin ([`Life`]): the courtyard of a closed block, the lawn between an
//! estate's slabs, the garden behind a house, a school's grounds, a works'
//! yard. Each yard has a middle - where its walls are farthest off
//! ([`middles`]) - with one thing in it, and a few more about that, each
//! turned to it; by the walls stand the bins and the bicycles. What a yard
//! is for hangs on where it lies and on the room's seed, so each visit finds
//! the same.
//!
//! One thing in [`OWN_ONE_IN`] is a prop of the room's own theme, where one
//! fits. Nothing stands nearer a wall than it is wide, on a carriageway or
//! on a surveyed tree.

use geodata::berlin::{Development, LandUse};

use crate::catalogue::StructureRole;
use crate::seeded::fnv1a_64;
use crate::terrain::geo::city::CityGround;
use crate::terrain::geo::street_level::CoreTree;

use super::super::fit::{RoomScene, fitted, sized_pool};
use super::super::plan::Plan;
use super::Kept;
use super::pieces::{Flat, Free, Piece, Pieces};

/// The salt of the yards' own picks.
const STREAM_SALT: u64 = 0x21A2_7A2D_0000_0003;

/// The steps the yards are looked for in (m).
const STEP_M: f32 = 3.0;

/// The most pieces the yards of a square take: those nearest the landing.
pub(crate) const MOST_PIECES: usize = 700;

/// How many of them, the nearest, stand each by itself, so that what moves in
/// them moves.
const MOST_ALONE: usize = 24;

/// One thing in so many is the room's own.
const OWN_ONE_IN: u32 = 5;

/// How far a themed prop may reach in a yard (m).
const OWN_REACH_M: f32 = 2.0;

/// How far from a wall a yard's middle lies at least (m), and how far it is
/// looked for: a lawn's middle is not its farthest point, but any.
const YARD_WALL_M: f32 = 4.5;
const LAWN_WALL_M: f32 = 13.0;

/// What a yard's list calls a prop of the room's own theme.
const OWN: &str = "the room's own";

/// What a yard is for, its thing in the middle first. A name of a genus is a
/// tree of it, with its height (m).
struct Use {
    middle: &'static str,
    about: &'static [&'static str],
}

const fn of(middle: &'static str, about: &'static [&'static str]) -> Use {
    Use { middle, about }
}

/// How the yards of one way of building are.
struct Life {
    /// How far apart their middles lie (m).
    apart: f32,
    uses: &'static [Use],
    /// What stands by the wall, one of them a yard.
    by_wall: &'static [&'static str],
}

/// The trees a yard is planted with, by the name its use gives them: their
/// genus and how tall they stand (m).
const TREES: [(&str, &str, f32); 6] = [
    ("a chestnut", "Aesculus", 13.0),
    ("a birch", "Betula", 10.0),
    ("a maple", "Acer", 9.0),
    ("an apple tree", "Malus", 5.0),
    ("a cherry tree", "Prunus", 5.5),
    ("an acacia", "Robinia", 11.0),
];

const COURTYARD: Life = Life {
    apart: 23.0,
    uses: &[
        of(
            "yard_sandpit",
            &["bench", "yard_spring_bear", "a birch", "bench"],
        ),
        of("yard_washing_green", &["yard_carpet_bar", "a cherry tree"]),
        of("yard_table_tennis", &["bench", "a maple", "bench"]),
        of(
            "a chestnut",
            &["square_tree_bench", "garden_bed", "square_bicycles"],
        ),
        of(
            "square_chess_table",
            &["planter", "a birch", "bench", "planter"],
        ),
        of("garden_bed", &["square_pump", "bench", "an apple tree"]),
        of("yard_swing", &["yard_sandpit", "bench", "an acacia"]),
        of(
            "square_cafe_table",
            &["square_flower_tub", "a cherry tree", "garden_bed"],
        ),
    ],
    by_wall: &[
        "yard_bin_house",
        "square_bicycles",
        "yard_bin_house",
        "yard_carpet_bar",
    ],
};

const LAWNS: Life = Life {
    apart: 31.0,
    uses: &[
        of(
            "yard_climber",
            &[
                "yard_swing",
                "yard_sandpit",
                "yard_spring_bear",
                "bench",
                "a maple",
                "bench",
            ],
        ),
        of(
            "yard_washing_green",
            &["yard_washing_green", "yard_carpet_bar", "a birch"],
        ),
        of("yard_table_tennis", &["bench", "a birch", "a birch"]),
        of("an acacia", &["bench", "a maple", "garden_bed"]),
        of(
            "square_playing_stones",
            &["bench", "a chestnut", "yard_spring_bear"],
        ),
        of(
            "a chestnut",
            &["square_tree_bench", "a cherry tree", "a cherry tree"],
        ),
    ],
    by_wall: &["yard_bin_house", "square_bicycles"],
};

const GARDENS: Life = Life {
    apart: 15.0,
    uses: &[
        of("yard_vegetables", &["an apple tree", "garden_bed"]),
        of("yard_garden_hut", &["yard_vegetables", "a cherry tree"]),
        of("yard_swing", &["an apple tree"]),
        of("yard_washing_green", &["a cherry tree"]),
        of("square_cafe_table", &["an apple tree", "square_flower_tub"]),
        of("an apple tree", &["bench", "garden_bed"]),
        of("yard_sandpit", &["a birch", "bench"]),
    ],
    by_wall: &["square_bicycle", "garden_bed", "yard_bin_house"],
};

const GROUNDS: Life = Life {
    apart: 28.0,
    uses: &[
        of("yard_climber", &["yard_swing", "bench", "a maple"]),
        of(
            "yard_table_tennis",
            &["yard_table_tennis", "bench", "a birch"],
        ),
        of("square_playing_stones", &["a chestnut", "bench"]),
        of("a chestnut", &["square_tree_bench", "planter", "planter"]),
        of("garden_bed", &["garden_bed", "bench", "a cherry tree"]),
    ],
    by_wall: &["square_bicycles", "square_bicycles", "yard_bin_house"],
};

const WORKS: Life = Life {
    apart: 34.0,
    uses: &[
        of(OWN, &[OWN, OWN]),
        of(OWN, &[OWN, "square_bicycles"]),
        of("a birch", &["bench", OWN]),
    ],
    by_wall: &["yard_bin_house", "square_bicycles", OWN],
};

/// Every piece a yard may hold, by its slug.
#[cfg(test)]
pub(super) fn named() -> Vec<&'static str> {
    [&COURTYARD, &LAWNS, &GARDENS, &GROUNDS, &WORKS]
        .into_iter()
        .flat_map(|life| {
            let of_uses = life.uses.iter();
            of_uses
                .flat_map(|of| std::iter::once(&of.middle).chain(of.about))
                .chain(life.by_wall)
        })
        .copied()
        .filter(|name| *name != OWN && TREES.iter().all(|(tree, ..)| tree != name))
        .collect()
}

/// How the yards at `at` are, where houses stand about them.
fn life(city: &CityGround, cover: Option<LandUse>, at: Flat) -> Option<&'static Life> {
    use Development as D;
    match cover? {
        LandUse::Commercial | LandUse::Utility => Some(&WORKS),
        LandUse::PublicSpecial => Some(&GROUNDS),
        LandUse::Cottage | LandUse::Allotment => Some(&GARDENS),
        LandUse::Housing | LandUse::Mixed | LandUse::Core => {
            match city.development_at(at.0, at.1) {
                Some(D::Perimeter) | None => Some(&COURTYARD),
                Some(D::Estate) => Some(&LAWNS),
                Some(D::Houses | D::RowHouses | D::Gardens) => Some(&GARDENS),
                Some(D::Civic) => Some(&GROUNDS),
                Some(D::Works) => Some(&WORKS),
                Some(D::Open) => None,
            }
        }
        _ => None,
    }
}

/// The ground the yards are planned on.
pub(super) struct Site<'a> {
    pub city: &'a CityGround,
    pub cover: &'a dyn Fn(f32, f32) -> Option<LandUse>,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
}

/// A yard: its middle, the way from its nearest wall, and how it is.
struct Yard {
    at: Flat,
    out: Flat,
    life: &'static Life,
}

/// Where a yard's middle may be on `site`, nearest `from` first: places with
/// the walls at least as far off as all about them.
fn middles(site: &Site, from: Flat) -> Vec<(f32, Flat, &'static Life)> {
    let city = site.city;
    let steps = ((city.half() - 8.0) / STEP_M).max(0.0) as i32;
    let wall = |x: f32, z: f32| city.wall_at(x, z).min(LAWN_WALL_M);
    let mut found: Vec<(f32, Flat, &'static Life)> = Vec::new();
    for row in -steps..=steps {
        for col in -steps..=steps {
            let (x, z) = (col as f32 * STEP_M, row as f32 * STEP_M);
            let here = wall(x, z);
            if here < YARD_WALL_M || city.kerb_at(x, z) < 7.0 {
                continue;
            }
            let Some(life) = life(city, (site.cover)(x, z), (x, z)) else {
                continue;
            };
            let on_ridge = [(STEP_M, 0.0), (-STEP_M, 0.0), (0.0, STEP_M), (0.0, -STEP_M)]
                .into_iter()
                .filter(|(dx, dz)| wall(x + dx, z + dz) > here + 0.2)
                .count()
                <= 1;
            // A lawn with no wall in reach of the map is no yard.
            if !on_ridge || city.wall_at(x, z) >= 25.0 {
                continue;
            }
            let (dx, dz) = (x - from.0, z - from.1);
            found.push((dx * dx + dz * dz, (x, z), life));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

/// The way from the nearest wall at `at`, a unit long; none where no wall is
/// nearer one way than another.
fn away(city: &CityGround, (x, z): Flat) -> Option<Flat> {
    const BY: f32 = 1.5;
    let (dx, dz) = (
        city.wall_at(x + BY, z) - city.wall_at(x - BY, z),
        city.wall_at(x, z + BY) - city.wall_at(x, z - BY),
    );
    let long = (dx * dx + dz * dz).sqrt();
    if long > 0.3 {
        Some((dx / long, dz / long))
    } else {
        None
    }
}

/// What a yard's list names.
enum Thing {
    Piece(Piece),
    Tree(&'static str, f32),
}

/// The yards' pieces, for `room`, and the trees they are planted with, which
/// the trees' plan draws with the surveyed ones.
pub(super) fn plan(
    site: &Site,
    room: &RoomScene,
    kept: &Kept,
    free: &mut Free,
) -> (Plan, Vec<CoreTree>) {
    let (theme, character) = room.theme();
    let own: Vec<Piece> = sized_pool(theme, StructureRole::Prop, character)
        .into_iter()
        .filter(|entry| entry.street().is_none())
        .filter_map(|entry| {
            let scale = fitted(entry, OWN_REACH_M)?;
            Some(Piece::of(entry, scale))
        })
        .collect();
    let mut pieces = Pieces::new(room, kept, site.ground, MOST_ALONE);
    let mut trees: Vec<CoreTree> = Vec::new();
    let mut taken: Vec<Flat> = Vec::new();
    for (_, at, life) in middles(site, kept.landing()) {
        if pieces.count() >= MOST_PIECES {
            break;
        }
        // No nearer another than its life says: one taken lately, if any, as
        // the next place is mostly beside the last.
        if taken.iter().rev().any(|yard| {
            let (dx, dz) = (yard.0 - at.0, yard.1 - at.1);
            dx * dx + dz * dz < life.apart * life.apart
        }) {
            continue;
        }
        taken.push(at);
        let out = away(site.city, at).unwrap_or((0.0, 1.0));
        let yard = Yard { at, out, life };
        // Its own, by where it lies to the metre.
        let name = format!(
            "yard {} {} {}",
            yard.at.0 as i32, yard.at.1 as i32, room.seed
        );
        let mut roll = Roll(fnv1a_64(&name));
        let wanted = &yard.life.uses[roll.pick(yard.life.uses.len())];
        let mut thing = |name: &str, roll: &mut Roll| -> Option<Thing> {
            if let Some(&(_, genus, tall)) = TREES.iter().find(|(known, ..)| *known == name) {
                return Some(Thing::Tree(genus, tall * (0.8 + 0.4 * roll.unit())));
            }
            let themed = name == OWN || roll.pick(OWN_ONE_IN as usize) == 0;
            if themed && !own.is_empty() {
                return Some(Thing::Piece(own[roll.pick(own.len())]));
            }
            Piece::named(name).map(Thing::Piece)
        };
        let mut set =
            |thing: Thing, at: Flat, front: Flat, pieces: &mut Pieces, free: &mut Free| {
                let reach = match &thing {
                    Thing::Piece(piece) => piece.reach(),
                    Thing::Tree(..) => 1.2,
                };
                if site.city.wall_at(at.0, at.1) < reach + 1.0
                    || site.city.kerb_at(at.0, at.1) < reach + 1.5
                    || (site.cover)(at.0, at.1).is_none()
                {
                    return false;
                }
                match thing {
                    Thing::Piece(piece) => pieces.stand(free, piece, at, front),
                    Thing::Tree(genus, tall) => {
                        let grows = free.is(at, reach)
                            && site.city.wall_at(at.0, at.1) > 3.0
                            && kept.clear(at.0, at.1, reach);
                        if grows {
                            free.disc(at, 0.7);
                            trees.push(CoreTree {
                                id: format!("{STREAM_SALT:x} {:.1} {:.1}", at.0, at.1).into(),
                                x: at.0,
                                z: at.1,
                                genus: Some(genus.to_owned()),
                                height: Some(tall),
                                crown: None,
                                girth: None,
                            });
                        }
                        grows
                    }
                }
            };
        let tree_bench = wanted.about.first() == Some(&"square_tree_bench");
        let Some(middle) = thing(wanted.middle, &mut roll) else {
            continue;
        };
        let wide = match &middle {
            Thing::Piece(piece) => piece.reach(),
            Thing::Tree(..) => 1.0,
        };
        if !set(middle, yard.at, yard.out, &mut pieces, free) {
            continue;
        }
        let first = roll.unit() * std::f32::consts::TAU;
        for (k, name) in wanted.about.iter().enumerate() {
            if k == 0 && tree_bench {
                // Round its trunk.
                if let Some(bench) = Piece::named(name) {
                    let y = (site.ground)(yard.at.0, yard.at.1);
                    pieces.set(
                        bench,
                        bevy::math::Vec3::new(yard.at.0, y, yard.at.1),
                        yard.out,
                    );
                    free.disc(yard.at, bench.reach());
                }
                continue;
            }
            let Some(next) = thing(name, &mut roll) else {
                continue;
            };
            let reach = match &next {
                Thing::Piece(piece) => piece.reach(),
                Thing::Tree(..) => 3.0,
            };
            let out =
                wide.max(if tree_bench { 1.6 } else { 0.0 }) + reach + 0.9 + 1.5 * roll.unit();
            // Round the middle from its own side, until there is room.
            let mut next = Some(next);
            for turn in 0..10 {
                let share = (k as f32 + 0.5 * turn as f32) / wanted.about.len() as f32;
                let angle = first + share * std::f32::consts::TAU;
                let way = (libm::cosf(angle), libm::sinf(angle));
                let at = (yard.at.0 + way.0 * out, yard.at.1 + way.1 * out);
                let Some(thing) = next.take() else {
                    break;
                };
                let again = match &thing {
                    Thing::Piece(piece) => Thing::Piece(*piece),
                    Thing::Tree(genus, tall) => Thing::Tree(genus, *tall),
                };
                if !set(thing, at, (-way.0, -way.1), &mut pieces, free) {
                    next = Some(again);
                }
            }
        }
        by_the_wall(site, &yard, &mut roll, &mut pieces, free, &mut thing);
    }
    (pieces.done(), trees)
}

/// Stands what `yard` keeps by its wall there, its back to it: the bins, the
/// bicycles.
fn by_the_wall(
    site: &Site,
    yard: &Yard,
    roll: &mut Roll,
    pieces: &mut Pieces,
    free: &mut Free,
    thing: &mut impl FnMut(&str, &mut Roll) -> Option<Thing>,
) {
    let name = yard.life.by_wall[roll.pick(yard.life.by_wall.len())];
    let Some(Thing::Piece(piece)) = thing(name, roll) else {
        return;
    };
    let along = (-yard.out.1, yard.out.0);
    let first = if roll.unit() < 0.5 { 1.0 } else { -1.0 };
    for aside in [5.0, -5.0, 8.0, -8.0, 2.5] {
        // Down to the wall from beside the middle.
        let (mut x, mut z) = (
            yard.at.0 + along.0 * aside * first,
            yard.at.1 + along.1 * aside * first,
        );
        let wanted = piece.reach() * 0.75 + 0.5;
        for _ in 0..12 {
            let over = site.city.wall_at(x, z) - wanted;
            let Some(out) = away(site.city, (x, z)) else {
                break;
            };
            if over.abs() < 0.3 {
                if (site.cover)(x, z).is_some()
                    && site.city.kerb_at(x, z) > piece.reach() + 1.5
                    && pieces.stand(free, piece, (x, z), out)
                {
                    return;
                }
                break;
            }
            (x, z) = (x - out.0 * over, z - out.1 * over);
        }
    }
}

/// A yard's own small choices, one after the other (splitmix64).
pub(super) struct Roll(pub u64);

impl Roll {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// One of `count`.
    pub(super) fn pick(&mut self, count: usize) -> usize {
        (self.next() % count.max(1) as u64) as usize
    }

    /// Somewhere in `0..1`.
    pub(super) fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}
