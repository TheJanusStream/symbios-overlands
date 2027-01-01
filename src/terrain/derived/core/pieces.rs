//! What the planners of a city's yards, walks and squares stand their pieces
//! down with (#2162): what ground is taken already ([`Free`]), and the plan
//! the pieces are gathered in ([`Pieces`]).

use std::collections::HashMap;

use bevy::prelude::*;

use crate::catalogue::CatalogueEntry;
use crate::terrain::geo::street_level::yaw_towards;
use crate::terrain::lots::scale_e4;

use super::super::fit::{RoomScene, footing, radius};
use super::super::plan::{Grow, Paint, Plan, PlannedBuilding, PlannedCopy, Solid};
use super::Kept;

/// The salt of what the pieces are grown from, one for every plan of them
/// and for the surveyed furniture: the bicycles of a yard and those of a walk
/// are then copies of one piece, and a world holds it once.
pub(super) const GROWN_SALT: u64 = 0x91EC_E500_0000_0007;

/// A place or a way on the ground, in the world.
pub(super) type Flat = (f32, f32);

/// The side of the buckets taken ground is kept in (m).
const BUCKET_M: f32 = 16.0;

/// The most a piece may reach that is asked for (m).
const MOST_REACH_M: f32 = 8.0;

/// A piece of ground something stands on.
#[derive(Clone, Copy)]
struct Taken {
    at: Flat,
    /// The sine and cosine of its turn, and half its sides; nothing for a
    /// disc, whose `reach` is its radius.
    turn: (f32, f32),
    half: Flat,
    reach: f32,
}

impl Taken {
    /// How far `(x, z)` lies outside it (m), nothing inside.
    fn from(&self, (x, z): Flat) -> f32 {
        let (dx, dz) = (x - self.at.0, z - self.at.1);
        let (sin, cos) = self.turn;
        let across = ((dx * cos - dz * sin).abs() - self.half.0).max(0.0);
        let down = ((dx * sin + dz * cos).abs() - self.half.1).max(0.0);
        ((across * across + down * down).sqrt() - self.reach).max(0.0)
    }
}

/// The ground that is taken, by houses, trees and pieces.
#[derive(Default)]
pub(super) struct Free {
    buckets: HashMap<(i32, i32), Vec<Taken>>,
}

impl Free {
    fn bucket((x, z): Flat) -> (i32, i32) {
        ((x / BUCKET_M).floor() as i32, (z / BUCKET_M).floor() as i32)
    }

    fn take(&mut self, taken: Taken) {
        // In every bucket a piece may be asked for in that could touch it.
        let (across, down) = taken.half;
        let out = (across * across + down * down).sqrt() + taken.reach + MOST_REACH_M;
        let (x, z) = taken.at;
        let (x0, z0) = Self::bucket((x - out, z - out));
        let (x1, z1) = Self::bucket((x + out, z + out));
        for row in z0..=z1 {
            for col in x0..=x1 {
                self.buckets.entry((col, row)).or_default().push(taken);
            }
        }
    }

    /// Takes a disc of `reach` about `at`.
    pub(super) fn disc(&mut self, at: Flat, reach: f32) {
        self.take(Taken {
            at,
            turn: (0.0, 1.0),
            half: (0.0, 0.0),
            reach,
        });
    }

    /// Takes a lot about `at`, its front turned by `yaw`, `half` of it either
    /// way across that and down its depth.
    pub(super) fn lot(&mut self, at: Flat, yaw: f32, half: Flat) {
        self.take(Taken {
            at,
            turn: (libm::sinf(yaw), libm::cosf(yaw)),
            half,
            reach: 0.0,
        });
    }

    /// Whether nothing is taken within `reach` of `at`.
    pub(super) fn is(&self, at: Flat, reach: f32) -> bool {
        self.buckets
            .get(&Self::bucket(at))
            .is_none_or(|taken| taken.iter().all(|taken| taken.from(at) >= reach))
    }
}

/// What a walker meets of the pieces whose box would not do: a slender one's
/// trunk, a building's walls, and nothing of what one walks into - a sandpit,
/// under a line of sheets, among the beds.
const SOLIDS: [(&str, Solid); 14] = [
    ("yard_sandpit", Solid::None),
    ("yard_swing", Solid::None),
    ("yard_spring_bear", Solid::None),
    ("yard_washing_green", Solid::None),
    ("yard_carpet_bar", Solid::None),
    ("yard_vegetables", Solid::None),
    ("yard_climber", Solid::Shell),
    ("yard_bin_house", Solid::Shell),
    ("yard_garden_hut", Solid::Shell),
    ("square_tree_bench", Solid::None),
    ("square_cafe_table", Solid::Trunk),
    ("square_advertising_column", Solid::Trunk),
    ("square_pump", Solid::Trunk),
    ("square_kiosk", Solid::Trunk),
];

/// The pieces [`SOLIDS`] names.
#[cfg(test)]
pub(super) fn with_a_solid() -> impl Iterator<Item = &'static str> {
    SOLIDS.into_iter().map(|(slug, _)| slug)
}

/// A catalogue entry as it is stood down.
#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub entry: &'static dyn CatalogueEntry,
    pub scale: f32,
    /// The colour it is painted, where not its own.
    pub paint: Option<Paint>,
}

impl Piece {
    /// The entry `slug` names, at its own size.
    pub(super) fn named(slug: &str) -> Option<Self> {
        crate::catalogue::by_slug(slug).map(|entry| Piece::of(entry, 1.0))
    }

    /// `entry` at `scale`, in its own colours.
    pub(super) fn of(entry: &'static dyn CatalogueEntry, scale: f32) -> Self {
        Piece {
            entry,
            scale,
            paint: None,
        }
    }

    /// How far it reaches from where it stands (m).
    pub(super) fn reach(&self) -> f32 {
        radius(self.entry) * self.scale
    }
}

/// A plan being gathered, on ground that is taken as it grows.
pub(super) struct Pieces<'a> {
    plan: Plan,
    by_key: HashMap<(&'static str, Option<&'static str>, i64), usize>,
    kept: &'a Kept,
    ground: &'a dyn Fn(f32, f32) -> f32,
    /// How many more stand each by itself ([`PlannedCopy::alone`]).
    alone: usize,
}

impl<'a> Pieces<'a> {
    /// An empty plan for `room`.
    pub(super) fn new(
        room: &RoomScene,
        kept: &'a Kept,
        ground: &'a dyn Fn(f32, f32) -> f32,
        alone: usize,
    ) -> Self {
        Pieces {
            plan: Plan {
                buildings: Vec::new(),
                copies: Vec::new(),
                did: room.did.clone(),
                character: room.theme().1,
                seed: room.seed ^ GROWN_SALT,
            },
            by_key: HashMap::new(),
            kept,
            ground,
            alone,
        }
    }

    /// Stands `piece` at `at`, its front looking `front`, and takes its
    /// ground, where that is free; whether it was.
    pub(super) fn stand(&mut self, free: &mut Free, piece: Piece, at: Flat, front: Flat) -> bool {
        self.stand_close(free, piece, at, front, piece.reach())
    }

    /// [`Self::stand`] of a piece that wants only `room` metres about it: one
    /// that leans on a wall, or stands in a row.
    pub(super) fn stand_close(
        &mut self,
        free: &mut Free,
        piece: Piece,
        at: Flat,
        front: Flat,
        room: f32,
    ) -> bool {
        let reach = piece.reach();
        if !free.is(at, room) || !self.kept.clear(at.0, at.1, reach) {
            return false;
        }
        free.disc(at, room);
        let y = footing(at.0, at.1, reach.min(1.5), self.ground);
        self.set(piece, Vec3::new(at.0, y, at.1), front);
        true
    }

    /// Sets `piece` down at `at`, whatever stands there.
    pub(super) fn set(&mut self, piece: Piece, at: Vec3, front: Flat) {
        let slug = piece.entry.slug();
        let key = (
            slug,
            piece.paint.map(|paint| paint.name),
            scale_e4(piece.scale),
        );
        let solid = SOLIDS
            .iter()
            .find(|(known, _)| *known == slug)
            .map_or(Solid::Box, |&(_, solid)| solid);
        let alone = self.alone > 0;
        self.alone = self.alone.saturating_sub(1);
        let plan = &mut self.plan;
        let building = *self.by_key.entry(key).or_insert_with(|| {
            plan.buildings.push(PlannedBuilding::new(
                piece.entry,
                piece.scale,
                piece
                    .paint
                    .map_or(Grow::Built, |paint| Grow::Painted { paint }),
                solid,
            ));
            plan.buildings.len() - 1
        });
        plan.copies.push(PlannedCopy {
            building,
            at,
            yaw: yaw_towards(front),
            height: None,
            alone,
        });
    }

    /// How many pieces stand.
    pub(super) fn count(&self) -> usize {
        self.plan.copies.len()
    }

    /// The plan.
    pub(super) fn done(self) -> Plan {
        self.plan
    }
}
