//! What stands on the square a visitor arrives on (#2162, [`super::platz`]):
//! a tree in either opening ahead and flowers in the two beside the visitor,
//! whose trees would hide the gate, a lamp of the room's theme at each
//! corner, and round its edge what such a square is for ([`SQUARES`]): a café's
//! tables and a kiosk, a market, a fountain with benches, stones to climb,
//! beds and a pump. Which one it is hangs on the room's seed.
//!
//! Each thing stands by itself ([`super::pieces`]), so its water runs and its
//! lamps shine. None stands where the record's own gate, monument or banner
//! does, nor in the view between them.

use bevy::prelude::*;
use geodata::berlin::FurnitureKind;

use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::terrain::geo::street_level::CoreTree;

use super::super::fit::RoomScene;
use super::super::plan::Plan;
use super::Kept;
use super::furniture::{ARM_ON_X, matches_for};
use super::pieces::{Flat, Free, Piece, Pieces};
use super::platz::Platz;
use super::yards::Roll;

/// The salt of the square's own picks.
const STREAM_SALT: u64 = 0x2AA2_91A7_2000_0005;

/// Where the paving is open for a tree: so far either way from its middle
/// (m).
const OPENING_M: f32 = 6.5;

/// A thing of a square: its name, where it stands - to the gate's side of the
/// way through and ahead of the middle (m) - and which way it looks, the
/// visitor's own way being `(0, 1)`.
type Stand = (&'static str, Flat, Flat);

/// Towards whoever arrives, and towards the middle from either side.
const TO_VISITOR: Flat = (0.0, -1.0);
const FROM_GATE: Flat = (-1.0, 0.0);
const TO_GATE: Flat = (1.0, 0.0);

/// Where a square's lamps stand: to either side of its middle, before and
/// beyond it (m).
const LAMPS: [Flat; 4] = [(-8.3, 8.9), (8.3, 8.9), (-8.5, -8.5), (8.5, -8.5)];

/// The lamp of a theme that has none that shines: a street light where the
/// world is of today or later, a lantern on its post before.
const fn lamp(theme: ThemeArchetype) -> &'static str {
    use ThemeArchetype as T;
    match theme {
        T::ModernCity
        | T::Suburban
        | T::IndustrialPark
        | T::CoastalResort
        | T::Roadside
        | T::CivicCampus
        | T::SportsRec
        | T::Cyberpunk
        | T::SpaceOutpost
        | T::AlienOrganic
        | T::AlienMonolithic
        | T::PostApoc => "street_lamp",
        _ => "lantern",
    }
}

/// Whether `node` or anything on it gives light.
fn shines(node: &Generator) -> bool {
    node.light.is_some() || node.children.iter().any(shines)
}

/// What every square has: somewhere to sit by its edge, and a bench round
/// the trees ahead.
const ALWAYS: &[Stand] = &[
    ("square_tree_bench", (-OPENING_M, OPENING_M), TO_VISITOR),
    ("square_tree_bench", (OPENING_M, OPENING_M), TO_VISITOR),
    ("square_flower_tub", (-OPENING_M, -OPENING_M), TO_VISITOR),
    ("square_flower_tub", (OPENING_M, -OPENING_M), TO_VISITOR),
    ("bench", (9.9, -3.4), FROM_GATE),
    ("bench", (-9.9, 1.9), TO_GATE),
];

/// The kinds of square there are.
const SQUARES: [&[Stand]; 6] = [
    // A café's.
    &[
        ("square_kiosk", (-2.9, 9.2), TO_VISITOR),
        ("square_cafe_table", (0.4, 9.3), TO_VISITOR),
        ("square_cafe_table", (3.0, 9.4), TO_VISITOR),
        ("square_flower_tub", (-5.0, 9.9), TO_VISITOR),
        ("square_bicycles", (9.6, 2.6), FROM_GATE),
        ("square_advertising_column", (-9.3, 4.6), TO_GATE),
    ],
    // A market's.
    &[
        ("market_stall", (-3.4, 9.5), TO_VISITOR),
        ("market_stall", (0.0, 9.7), TO_VISITOR),
        ("market_stall", (3.4, 9.5), TO_VISITOR),
        ("market_stall", (9.6, 2.4), FROM_GATE),
        ("square_pump", (-9.4, 4.7), TO_GATE),
        ("square_bicycle", (-9.9, -2.6), TO_GATE),
    ],
    // A fountain's.
    &[
        ("fountain", (0.0, 8.0), TO_VISITOR),
        ("square_flower_tub", (-3.1, 9.8), TO_VISITOR),
        ("square_flower_tub", (3.1, 9.8), TO_VISITOR),
        ("bench", (9.8, 2.6), FROM_GATE),
        ("square_bicycle", (-9.9, 4.9), TO_GATE),
        ("square_flower_tub", (9.6, 4.9), FROM_GATE),
    ],
    // The children's.
    &[
        ("square_playing_stones", (-1.6, 8.6), TO_VISITOR),
        ("yard_spring_bear", (2.0, 8.9), TO_VISITOR),
        ("square_chess_table", (9.3, 2.5), FROM_GATE),
        ("square_bicycles", (-9.6, 4.9), TO_GATE),
        ("square_flower_tub", (4.0, 10.1), TO_VISITOR),
    ],
    // A garden's.
    &[
        ("garden_bed", (-3.2, 9.3), TO_VISITOR),
        ("garden_bed", (3.2, 9.3), TO_VISITOR),
        ("square_pump", (0.0, 9.5), TO_VISITOR),
        ("garden_bed", (9.5, 2.5), FROM_GATE),
        ("garden_bed", (-9.5, 4.8), TO_GATE),
        ("bench", (-9.9, -2.4), TO_GATE),
    ],
    // The players'.
    &[
        ("square_advertising_column", (3.2, 9.6), TO_VISITOR),
        ("square_chess_table", (-3.0, 9.0), TO_VISITOR),
        ("square_chess_table", (0.2, 9.3), TO_VISITOR),
        ("yard_table_tennis", (9.2, 2.9), FROM_GATE),
        ("square_kiosk", (-9.2, 4.8), TO_GATE),
        ("square_bicycle", (-9.9, -2.6), TO_GATE),
    ],
];

/// The trees a square may have: their genus, and how tall they stand (m).
const TREES: [(&str, f32); 4] = [
    ("Tilia", 9.5),
    ("Platanus", 10.0),
    ("Robinia", 9.0),
    ("Prunus", 6.5),
];

/// Everything a square may hold, by its slug.
#[cfg(test)]
pub(super) fn named() -> Vec<&'static str> {
    let all = ALWAYS.iter().chain(SQUARES.into_iter().flatten());
    all.map(|(name, ..)| *name)
        .chain(ThemeArchetype::ALL.into_iter().map(lamp))
        .collect()
}

/// `platz`'s things, for `room`, and its trees, which the trees' plan draws.
pub(super) fn plan(
    platz: &Platz,
    room: &RoomScene,
    kept: &Kept,
    free: &mut Free,
    ground: &dyn Fn(f32, f32) -> f32,
) -> (Plan, Vec<CoreTree>) {
    let mut pieces = Pieces::new(room, kept, ground, usize::MAX);
    let mut roll = Roll(room.seed ^ STREAM_SALT);
    for &(x, z, reach) in platz.receiving.iter().filter(|(.., reach)| *reach > 0.0) {
        free.disc((x, z), reach);
    }
    let side = platz.gate_side;
    let mut lamps = matches_for(room)
        .remove(&FurnitureKind::Lamp)
        .unwrap_or_default();
    lamps.retain(|(entry, _)| shines(&entry.build(&room.did)));
    let lamp = match lamps.len() {
        0 => Piece::named(lamp(room.theme().0)),
        many => {
            let (entry, scale) = lamps[roll.pick(many)];
            Some(Piece::of(entry, scale))
        }
    };
    for (aside, ahead) in LAMPS {
        let Some(lamp) = lamp else {
            break;
        };
        let at = platz.out(aside, ahead);
        // Its light towards the middle, by whichever side that is on.
        let (x, z) = platz.along((-aside, -ahead));
        let front = if ARM_ON_X.contains(&lamp.entry.slug()) {
            (z, -x)
        } else {
            (x, z)
        };
        if free.is(at, 0.6) {
            free.disc(at, 0.6);
            pieces.set(lamp, Vec3::new(at.0, platz.top, at.1), front);
        }
    }
    let things = SQUARES[roll.pick(SQUARES.len())];
    for &(name, (aside, ahead), (to, on)) in ALWAYS.iter().chain(things) {
        let Some(piece) = Piece::named(name) else {
            continue;
        };
        let at = platz.out(aside * side, ahead);
        let room_about = piece.reach() * 0.8;
        if !free.is(at, room_about) {
            continue;
        }
        free.disc(at, room_about);
        let front = platz.along((to * side, on));
        pieces.set(piece, Vec3::new(at.0, platz.top, at.1), front);
    }
    let (genus, tall) = TREES[roll.pick(TREES.len())];
    let trees = [-1.0, 1.0]
        .into_iter()
        .map(|aside: f32| {
            let (x, z) = platz.out(aside * OPENING_M, OPENING_M);
            CoreTree {
                id: format!("platz {aside}").into(),
                x,
                z,
                genus: Some(genus.to_owned()),
                height: Some(tall * (0.92 + 0.16 * roll.unit())),
                crown: None,
                girth: None,
            }
        })
        .collect();
    // The ground beyond its edge is the city's again.
    free.lot(
        platz.at,
        crate::terrain::geo::street_level::yaw_towards(platz.way),
        (super::platz::HALF_M, super::platz::HALF_M),
    );
    (pieces.done(), trees)
}
