//! Cross-theme socio-political prop kit - small scatter clutter that
//! belongs to a room's *socio-political tier* rather than its theme.
//!
//! Unlike the per-theme structure kits (`ancient`, `cyberpunk`, …), these
//! props read in any setting: a barricade, a fountain, a barrel fire, a
//! park bench say something about a settlement's prosperity or its state
//! of conflict regardless of whether it's medieval or cyberpunk. They are
//! therefore tagged with **every** theme ([`all_themes`]) but with a
//! non-default socio-political band
//! ([`prosperity_band`](crate::CatalogueEntry::prosperity_band) /
//! [`escalation_band`](crate::CatalogueEntry::escalation_band)),
//! so the room-aware query
//! ([`entries_for_room`](overlands_records::catalogue::entries_for_room)) only surfaces
//! them when the room's tier matches:
//!
//! | band | props |
//! |------|-------|
//! | prosperity **Poor** | shanty, scrap pile, laundry line, barrel fire |
//! | prosperity **Rich** | fountain, statue, banner, planter |
//! | escalation **Conflict** | barricade, sandbag wall, wreckage, watch post |
//! | escalation **Calm** | market stall, bench, lantern, garden bed |
//!
//! They are drawn to be at home beside a turf hall, a pagoda and a colony's
//! domes alike (#972): timeless craft in one palette (`coats`) - weathered
//! limestone, bronze gone green, oiled oak, forged iron, linen, terracotta -
//! with one ornament between them, the bud (`craft::bud`), and no theme's
//! own sign. Each keeps one small surprise for whoever comes close
//! (`life`). The poor and the fought-over sets are made of the same things
//! grown old, and somebody looks after them.
//!
//! They stand by the dozen in one world, so they are slim, light in
//! triangles and short in record, and small-footprint, so the settlement
//! deriver can append several without crowding the themed structures.

// Shared emitter recipes (fire, smoke) the props hang their FX on.
mod fx;
// What the pieces are finished in, the shapes they have in common, and what
// lives in and round them (#972).
mod coats;
mod craft;
mod life;
mod shared;

// Cross-theme fallback gateway (a Gateway, not a socio-political prop).
pub mod gateway;
pub mod monument;
// The world's own banner on a standard (#1783), an identity monument too.
pub mod world_banner;
// What carries its owner's words (#2084), themeless as well.
pub mod message_board;
pub mod note;
pub mod signpost;
mod words;
// What a square of Berlin's is furnished with (#2162), themeless as well.
pub mod squares;
pub mod yards;
// Prosperity Poor.
pub mod barrel_fire;
pub mod laundry_line;
pub mod scrap_pile;
pub mod shanty;
// Prosperity Rich.
pub mod banner;
pub mod fountain;
pub mod planter;
pub mod statue;
// Escalation Conflict.
pub mod barricade;
pub mod sandbag_wall;
pub mod watch_post;
pub mod wreckage;
// Escalation Calm.
pub mod bench;
pub mod garden_bed;
pub mod lantern;
pub mod market_stall;

use crate::seeded::ThemeArchetype;

pub(super) use shared::marble;
use shared::{LANTERN_WARM, WATER_BLUE, cloth};

/// Every theme - the cross-theme props belong to a tier, not a theme, so
/// they advertise membership in all of them. Returned as the shared
/// [`CatalogueEntry::themes`](crate::CatalogueEntry::themes)
/// value for every entry in this module.
pub(super) fn all_themes() -> &'static [ThemeArchetype] {
    &ThemeArchetype::ALL
}

#[cfg(test)]
mod tests;
