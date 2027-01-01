//! What is parked along Berlin's streets (#2162): cars in the cities of
//! today, each in a paint of its own, and elsewhere whatever that world's
//! people leave by the kerb - a handcart, a tractor, a rover, a wreck.
//!
//! They stand on the edge of the walk beside the carriageway, between the
//! trees and the lamps, and point the way their side of it drives. Where a
//! slot is taken, by a tree or a crossing street, none stands: so a street
//! is parked as full as its trees leave room for.

use geodata::berlin::LandUse;

use crate::seeded::{ThemeArchetype, fnv1a_64};

use super::super::fit::RoomScene;
use super::super::plan::{Paint, Plan};
use super::Kept;
use super::pieces::{Flat, Free, Piece, Pieces};
use super::yards::{Roll, Site};

/// The most that are parked: those nearest the landing.
pub(crate) const MOST: usize = 110;

/// How long a slot is, and how far its middle lies off the kerb (m).
const SLOT_M: f32 = 5.4;
const OFF_KERB_M: f32 = 1.05;

/// Half as long as what stands in a slot (m), and how near a wall it stands
/// at the nearest: a body still passes.
const HALF_LONG_M: f32 = 1.9;
const TO_WALL_M: f32 = 2.0;

/// The catalogue's car and the coat it wears.
const CAR: &str = "parked_car";
const ITS_COAT: [f32; 3] = [0.20, 0.50, 0.52];

const fn coat(name: &'static str, with: [f32; 3]) -> Option<Paint> {
    Some(Paint {
        name,
        over: ITS_COAT,
        with,
    })
}

/// What a car is painted, its own teal among it.
pub(super) const COATS: [Option<Paint>; 6] = [
    None,
    coat("red", [0.46, 0.09, 0.07]),
    coat("mustard", [0.60, 0.38, 0.09]),
    coat("blue", [0.10, 0.20, 0.42]),
    coat("green", [0.12, 0.26, 0.15]),
    coat("ivory", [0.66, 0.60, 0.47]),
];

/// What a world's people park: its slugs, a car as [`CAR`] in any of its
/// coats, and how many slots of a hundred are taken.
fn parked(theme: ThemeArchetype) -> (&'static [&'static str], usize) {
    use ThemeArchetype as T;
    match theme {
        T::ModernCity => (&[CAR], 62),
        T::Suburban => (&[CAR, CAR, CAR, CAR, "minivan"], 50),
        T::Roadside | T::CoastalResort => (&[CAR], 45),
        T::CivicCampus | T::SportsRec | T::IndustrialPark | T::Cyberpunk => (&[CAR], 35),
        T::PostApoc => (&["wrecked_car"], 16),
        T::SpaceOutpost => (&["rover"], 14),
        T::RuralFarmland => (&["tractor", "handcart"], 9),
        T::WildWest | T::Steampunk => (&["wagon"], 9),
        T::Medieval
        | T::Fantasy
        | T::Nordic
        | T::AncientClassical
        | T::FeudalJapan
        | T::GothicHorror
        | T::Pirate
        | T::Solarpunk => (&["handcart"], 8),
        T::Mesoamerican | T::AlienOrganic | T::AlienMonolithic => (&[], 0),
    }
}

/// Every slug [`parked`] names.
#[cfg(test)]
pub(super) fn named() -> Vec<&'static str> {
    let all = ThemeArchetype::ALL.into_iter();
    all.flat_map(|theme| parked(theme).0).copied().collect()
}

/// What is parked along `site`'s streets, for `room`.
pub(super) fn plan(site: &Site, room: &RoomScene, kept: &Kept, free: &mut Free) -> Plan {
    let mut pieces = Pieces::new(room, kept, site.ground, 0);
    let (what, taken) = parked(room.theme().0);
    if what.is_empty() {
        return pieces.done();
    }
    // Every slot along every kerb, nearest the landing first.
    let mut slots: Vec<(f32, usize, Flat, Flat)> = Vec::new();
    for (i, &(a, b, half)) in site.city.streets().iter().enumerate() {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dz * dz).sqrt();
        let many = (long / SLOT_M) as usize;
        for side in [1.0, -1.0] {
            // Right of the way it drives: seen from above, +Z right of +X.
            let along = (dx / long.max(1e-3) * side, dz / long.max(1e-3) * side);
            let right = (-along.1, along.0);
            for k in 0..many {
                let on = (k as f32 + 0.5) * long / many as f32;
                let off = half + OFF_KERB_M;
                let at = (
                    a.0 + dx / long * on + right.0 * off,
                    a.1 + dz / long * on + right.1 * off,
                );
                slots.push((kept.landing_distance2(at.0, at.1), i, at, along));
            }
        }
    }
    slots.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.0.total_cmp(&b.2.0))
            .then(a.2.1.total_cmp(&b.2.1))
    });
    for (_, _, at, along) in slots {
        if pieces.count() >= MOST {
            break;
        }
        // Its own, by where it lies to the decimetre.
        let name = format!(
            "parked {} {} {}",
            (at.0 * 10.0) as i32,
            (at.1 * 10.0) as i32,
            room.seed
        );
        let mut roll = Roll(fnv1a_64(&name));
        if roll.pick(100) >= taken {
            continue;
        }
        let Some(mut piece) = Piece::named(what[roll.pick(what.len())]) else {
            continue;
        };
        if piece.entry.slug() == CAR {
            piece.paint = COATS[roll.pick(COATS.len())];
        }
        // Clear of a wall and of every kerb but its own from end to end, and
        // on no green.
        let fits = [-HALF_LONG_M, 0.0, HALF_LONG_M].into_iter().all(|on| {
            let (x, z) = (at.0 + along.0 * on, at.1 + along.1 * on);
            site.city.kerb_at(x, z) > OFF_KERB_M - 0.35
                && site.city.wall_at(x, z) > TO_WALL_M
                && matches!(
                    (site.cover)(x, z),
                    None | Some(
                        LandUse::Housing
                            | LandUse::Mixed
                            | LandUse::Core
                            | LandUse::Commercial
                            | LandUse::PublicSpecial
                            | LandUse::Utility
                            | LandUse::Square
                    )
                )
                && free.is((x, z), 0.75)
        });
        if fits {
            // Its nose is its +X.
            pieces.stand_close(free, piece, at, (along.1, -along.0), 0.75);
        }
    }
    pieces.done()
}
