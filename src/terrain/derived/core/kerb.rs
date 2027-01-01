//! Life along Berlin's streets (#2162): tables before a café, bicycles
//! against a wall, a bench by a door, and hedges before the gardens of the
//! suburbs.
//!
//! The street survey has the city's own furniture ([`super::furniture`]); what
//! its people put out it does not. So each house with a walk before it wide
//! enough may have something there, by what its ground floor is for
//! ([`super::buildings::street_of`]) and by its own id: the same on every
//! visit. A block of houses in gardens has a hedge along its streets
//! ([`hedges`]), broken by gates.

use geodata::berlin::{Development, LandUse};

use crate::catalogue::{StreetKind, StructureRole};
use crate::seeded::fnv1a_64;
use crate::terrain::geo::street_level::{CoreBuilding, centroid};

use super::super::fit::{RoomScene, fitted, sized_pool};
use super::super::plan::Plan;
use super::Kept;
use super::buildings::{street_box, street_of};
use super::pieces::{Flat, Free, Piece, Pieces};
use super::yards::{Roll, Site};

/// The salt of the streets' own picks.
const STREAM_SALT: u64 = 0x5EE7_11FE_0000_0004;

/// The most pieces the walks take, and the most lengths of hedge: those
/// nearest the landing.
pub(crate) const MOST_PIECES: usize = 420;
pub(crate) const MOST_HEDGES: usize = 320;

/// How many pieces, the nearest, stand each by itself, so that what moves in
/// them moves.
const MOST_ALONE: usize = 16;

/// What the walks name of the catalogue.
#[cfg(test)]
pub(super) const NAMED: &[&str] = &[
    "square_cafe_table",
    "square_flower_tub",
    "square_bicycles",
    "square_bicycle",
    "bench",
    "planter",
    "yard_hedge",
];

/// How far a theme's own prop may reach on a walk (m).
const OWN_REACH_M: f32 = 1.3;

/// The front of a house: its middle on the street's side, the way along it
/// and the way out of it, and half its length (m).
struct Front {
    at: Flat,
    along: Flat,
    out: Flat,
    half: f32,
}

impl Front {
    /// `building`'s, where a street runs before it.
    fn of(building: &CoreBuilding) -> Option<Self> {
        let bx = street_box(&building.outline, building.street_yaw)?;
        let street = (
            -libm::sinf(building.street_yaw),
            -libm::cosf(building.street_yaw),
        );
        let across = (-bx.along.1, bx.along.0);
        let side = if across.0 * street.0 + across.1 * street.1 >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let out = (across.0 * side, across.1 * side);
        Some(Front {
            at: (
                bx.centre.0 + out.0 * bx.half_depth,
                bx.centre.1 + out.1 * bx.half_depth,
            ),
            along: bx.along,
            out,
            half: bx.half_length,
        })
    }

    /// The place `aside` metres along it and `off` metres before it.
    fn place(&self, aside: f32, off: f32) -> Flat {
        (
            self.at.0 + self.along.0 * aside + self.out.0 * off,
            self.at.1 + self.along.1 * aside + self.out.1 * off,
        )
    }
}

/// What the walks before `buildings` hold, for `room`.
pub(super) fn plan(
    buildings: &[CoreBuilding],
    site: &Site,
    room: &RoomScene,
    kept: &Kept,
    free: &mut Free,
) -> Plan {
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
    let mut nearest: Vec<(f32, &CoreBuilding)> = buildings
        .iter()
        .map(|building| {
            let (x, z) = centroid(&building.outline);
            (kept.landing_distance2(x, z), building)
        })
        .collect();
    nearest.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
    let named = |slug: &str| Piece::named(slug);
    for (_, building) in nearest {
        if pieces.count() >= MOST_PIECES {
            break;
        }
        let Some(front) = Front::of(building) else {
            continue;
        };
        // The walk before it, and how wide it is.
        let (x, z) = front.place(0.0, 2.0);
        let wide = site.city.kerb_at(x, z) + 2.0;
        if !(3.4..14.0).contains(&wide) || site.city.wall_at(x, z) < 1.2 {
            continue;
        }
        let (kind, _, trade) = street_of(building);
        let mut roll = Roll(fnv1a_64(&building.id) ^ room.seed ^ STREAM_SALT);
        let mut stand = |piece: Option<Piece>, aside: f32, off: f32, close: f32| -> bool {
            let Some(piece) = piece else {
                return false;
            };
            let at = front.place(aside, off);
            site.city.kerb_at(at.0, at.1) > piece.reach().min(1.0) + 0.3
                && pieces.stand_close(free, piece, at, front.out, close)
        };
        let some = roll.unit();
        let side = if roll.unit() < 0.5 { 1.0 } else { -1.0 };
        if trade && kind != StreetKind::Hall {
            if wide > 5.0 && some < 0.55 {
                // A café: its tables either side of the door, tubs at the ends.
                let many = ((front.half - 1.0) / 2.6).clamp(1.0, 2.0) as usize;
                for aside in [side, -side] {
                    for k in 0..many {
                        let aside = aside * (2.3 + 2.7 * k as f32);
                        stand(named("square_cafe_table"), aside, 2.0, 1.3);
                    }
                    let end = 2.3 + 2.7 * many as f32 - 0.7;
                    stand(named("square_flower_tub"), aside * end, 1.5, 0.5);
                }
            } else if some < 0.8 {
                stand(named("square_bicycles"), side * 3.0, 1.1, 0.6);
                stand(named("square_flower_tub"), -side * 2.0, 0.9, 0.5);
            } else if !own.is_empty() {
                let piece = own[roll.pick(own.len())];
                stand(Some(piece), side * 2.6, piece.reach() + 0.4, 0.6);
            }
        } else if kind != StreetKind::Hall {
            let aside = side * front.half * (0.3 + 0.4 * roll.unit());
            match (some * 20.0) as u32 {
                0..=5 => stand(named("square_bicycle"), aside, 0.6, 0.35),
                6 | 7 => stand(named("bench"), aside, 0.75, 0.5),
                8 => {
                    stand(named("square_flower_tub"), 1.7, 0.8, 0.5)
                        && stand(named("square_flower_tub"), -1.7, 0.8, 0.5)
                }
                9 if wide > 5.0 => stand(named("square_bicycles"), aside, 1.1, 0.6),
                10 => stand(named("planter"), aside, 1.2, 0.6),
                _ => false,
            };
        } else if some < 0.4 {
            stand(named("square_bicycles"), side * 4.0, 1.1, 0.6);
        }
    }
    hedges(site, kept, free, &mut pieces);
    pieces.done()
}

/// How far apart the lengths of a hedge stand (m): each is 4 m long, and two
/// of them end to end show a hair of light between them.
const HEDGE_M: f32 = 3.98;

/// Sets hedges before the gardens along the streets, in rows that follow a
/// carriageway, a gap here and there for a gate.
fn hedges(site: &Site, kept: &Kept, free: &mut Free, pieces: &mut Pieces) {
    let Some(hedge) = Piece::named("yard_hedge") else {
        return;
    };
    let garden = |(x, z): Flat| {
        matches!(
            (site.cover)(x, z),
            Some(LandUse::Housing | LandUse::Mixed | LandUse::Allotment | LandUse::Cottage)
        ) && matches!(
            site.city.development_at(x, z),
            Some(Development::Houses | Development::RowHouses | Development::Gardens)
        )
    };
    let mut streets: Vec<(f32, usize)> = site
        .city
        .streets()
        .iter()
        .enumerate()
        .map(|(i, (a, b, _))| {
            let (x, z) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            (kept.landing_distance2(x, z), i)
        })
        .collect();
    streets.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let before = pieces.count();
    for (_, i) in streets {
        let (a, b, half) = site.city.streets()[i];
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dz * dz).sqrt();
        let lengths = (long / HEDGE_M) as usize;
        if lengths < 2 {
            continue;
        }
        let along = (dx / long, dz / long);
        for side in [1.0, -1.0] {
            let out = (-along.1 * side, along.0 * side);
            let place = |k: usize, off: f32| {
                // The row about the street's middle.
                let on = long / 2.0 + (k as f32 + 0.5 - lengths as f32 / 2.0) * HEDGE_M;
                (
                    a.0 + along.0 * on + out.0 * off,
                    a.1 + along.1 * on + out.1 * off,
                )
            };
            // How far off the gardens begin along this stretch.
            let begins: Vec<Option<f32>> = (0..lengths)
                .map(|k| {
                    (2..20)
                        .map(|step| half + step as f32 * 0.5)
                        .find(|&off| garden(place(k, off)))
                })
                .collect();
            let mut known: Vec<f32> = begins.iter().flatten().copied().collect();
            if known.len() < 2 {
                continue;
            }
            known.sort_by(f32::total_cmp);
            let off = known[known.len() / 2] + 0.9;
            for (k, begin) in begins.iter().enumerate() {
                if pieces.count() - before >= MOST_HEDGES {
                    return;
                }
                let gate = fnv1a_64(&format!("gate {i} {side} {k}")).is_multiple_of(5);
                let at = place(k, off);
                if gate
                    || begin.is_none_or(|begin| (begin + 0.9 - off).abs() > 2.1)
                    || site.city.wall_at(at.0, at.1) < 2.2
                    || !garden(at)
                {
                    continue;
                }
                pieces.stand_close(free, hedge, at, (-out.0, -out.1), 0.6);
            }
        }
    }
}
