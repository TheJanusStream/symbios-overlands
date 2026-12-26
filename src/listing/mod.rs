//! What the Catalogue window lists: every item to place, and beside them the
//! ready-made avatars and worlds.
//!
//! The items are the catalogue's own ([`crate::catalogue`]). The two other
//! kinds of thing are not blueprints and place nothing: ready-made avatars
//! ([`avatars`], #1840) and ready-made worlds ([`worlds`], #1841), each drawn
//! by the seeded builders from a pinned seed hunt. Their slugs share the one
//! namespace (`avatar_`, `worlds_`), so a selection resolves to exactly one of
//! the three. [`finding`] searches all of them, [`shelves`] sorts them the way
//! a person looks, and [`pictures`] is their little pictures.
//!
//! It stands above the catalogue, the vehicles and the seeded worlds, since it
//! shows all three; none of them knows of it. The generators read the
//! catalogue itself and never this.

pub mod avatars;
pub mod finding;
pub mod pictures;
pub mod shelves;
pub mod worlds;

pub use finding::{Thing, search_all};

use crate::catalogue::CatalogueEntry;

/// The items a catalogue search finds, best first: [`search_all`]'s without
/// the avatars and the worlds. No words finds every entry, in registry order.
///
/// Behind the agent client's `catalogue` listing and the render tool's
/// `--catalogue-sizes` (#1466), so a search sizes exactly the entries it
/// lists; the Catalogue window asks [`search_all`] itself (#2081).
pub fn search(words: &str) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    search_all(words)
        .into_iter()
        .filter_map(|thing| match thing {
            Thing::Item(entry) => Some(entry),
            Thing::Avatar(_) | Thing::World(_) => None,
        })
}
