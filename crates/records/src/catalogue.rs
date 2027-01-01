//! The catalogue, as everything above the records asks for it: by slug, by theme and role, and for the few pieces that
//! something other than a piece is made of.
//!
//! The pieces themselves are the crate `overlands-catalogue`, which nobody but the programs names: a change to a piece
//! builds the catalogue and links the programs, and leaves the worlds and the game as they are. A program hands the table in
//! once, first thing, with [`install`]; the tests of a crate hand it in with one line, `ForTests`.

pub use crate::entry::{
    CatalogueCategory, CatalogueEntry, Craft, Footprint, HouseDials, Lining, MAX_REACH_M,
    SitePreference, Street, StreetFit, StreetKind, StructureRole, apply_named,
};
use crate::pds::{Generator, GeneratorKind, RoomRecord};
use crate::seeded::{EscalationTier, ProsperityTier, ThemeArchetype};

/// What the catalogue answers. What each function does is said where it is written.
pub struct Catalogue {
    /// Every entry, in the order it is shown in.
    pub entries: &'static [&'static dyn CatalogueEntry],
    pub keeps_its_own_item: fn(&Generator) -> bool,
    pub house_in: fn(&Generator) -> Option<Box<dyn HouseDials>>,
    pub shape_to_start_from: fn() -> GeneratorKind,
    pub old_fires: fn(&Generator) -> usize,
    pub old_fires_of_world: fn(&RoomRecord) -> usize,
    pub renew_fires: fn(&mut Generator) -> usize,
    pub renew_world: fn(&mut RoomRecord) -> usize,
    pub open_fire: fn(&OpenFire) -> Generator,
    pub chimney_smoke: fn([f32; 3], u64) -> Generator,
    pub gull_flock: fn(u64) -> Generator,
    pub moored_jetty: fn(f32, &[(f32, bool)]) -> Generator,
    pub waterside: fn(ThemeArchetype, crate::entry::waterside::Piece) -> Generator,
    pub tyre_stack: fn() -> Generator,
    pub windsock: fn() -> Generator,
}

/// A fire to be lit in a world: in a bowl, on logs, on a mast.
#[derive(Clone, Copy, Debug)]
pub struct OpenFire {
    /// Its colour: a wood fire with its smoke where that is burning wood's, and a
    /// flame that burns nothing in any other.
    pub hue: [f32; 3],
    /// How high its tallest flame is, and how far its bed reaches from the middle (m).
    pub high: f32,
    pub bed: f32,
    /// What it lights about it.
    pub lamp: crate::making::light::Lamp,
    /// Whether it is heard to crackle.
    pub voiced: bool,
    /// The top of its fuel.
    pub at: [f32; 3],
    pub seed: u64,
}

static CATALOGUE: std::sync::OnceLock<&'static Catalogue> = std::sync::OnceLock::new();

/// Hands the catalogue in. The first call counts. Panics on an empty one, for the reason [`table`] gives.
pub fn install(catalogue: &'static Catalogue) {
    assert!(
        !catalogue.entries.is_empty(),
        "the catalogue handed in is empty"
    );
    let _ = CATALOGUE.set(catalogue);
}

/// Panics where a program forgot to hand it in: an empty answer would be a world without its buildings, and saved as one.
fn table() -> &'static Catalogue {
    CATALOGUE.get().copied().or_else(handed_to_tests).expect(
        "no catalogue: the program must call `overlands_records::catalogue::install` before anything else",
    )
}

/// The catalogue a test program is linked with. It has no beginning of its own to [`install`] it at: each of its tests may
/// be the first. `inventory::submit! { ForTests(&overlands_catalogue::CATALOGUE) }` in the crate is there before all of them.
#[cfg(feature = "test-kit")]
pub struct ForTests(pub &'static Catalogue);

#[cfg(feature = "test-kit")]
inventory::collect!(ForTests);

fn handed_to_tests() -> Option<&'static Catalogue> {
    #[cfg(feature = "test-kit")]
    return inventory::iter::<ForTests>().next().map(|handed| handed.0);
    #[cfg(not(feature = "test-kit"))]
    None
}

/// Every entry the client ships with, in the order it is shown in.
pub fn entries() -> &'static [&'static dyn CatalogueEntry] {
    table().entries
}

/// Resolve a slug to its entry. Returns `None` if the slug doesn't
/// match any current entry - the drop handler treats that as a
/// silently-dropped stale drag (renaming a slug between sessions, or
/// a record referencing a removed entry, both land here).
pub fn by_slug(slug: &str) -> Option<&'static dyn CatalogueEntry> {
    entries().iter().copied().find(|e| e.slug() == slug)
}

/// Every entry of `role` tagged with `theme`, in registry order. The
/// seeded settlement deriver builds its landmark / secondary / prop
/// pools from this rather than a hardcoded slug list, so dropping a
/// themed entry into [`entries`] grows the settlements automatically -
/// unless it is listed in the Catalogue alone
/// ([`CatalogueEntry::seeds_worlds`]). A settlement's pools, a lot's, a
/// path's linings, a gate's and a monument's all read their entries
/// through here; a place for a craft is found by what it
/// [serves](CatalogueEntry::serves) instead.
pub fn entries_for(
    theme: ThemeArchetype,
    role: StructureRole,
) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    entries()
        .iter()
        .copied()
        .filter(move |e| e.seeds_worlds() && e.role() == role && e.themes().contains(&theme))
}

/// [`entries_for`] further gated by the room's socio-political tiers: an
/// entry is kept only if its [`CatalogueEntry::prosperity_band`] and
/// [`CatalogueEntry::escalation_band`] both accept the room's tiers. Since
/// both bands default to `ANY`, this returns exactly the same set as
/// [`entries_for`] until entries opt into a band - letting the settlement
/// deriver thread the room's prosperity/escalation through without any
/// selection change for untagged content.
pub fn entries_for_room(
    theme: ThemeArchetype,
    role: StructureRole,
    prosperity: ProsperityTier,
    escalation: EscalationTier,
) -> impl Iterator<Item = &'static dyn CatalogueEntry> {
    entries_for(theme, role).filter(move |e| {
        e.prosperity_band().accepts(prosperity) && e.escalation_band().accepts(escalation)
    })
}

/// Whether an item is one of those that must not be shared by two placements.
pub fn keeps_its_own_item(generator: &Generator) -> bool {
    (table().keeps_its_own_item)(generator)
}

/// The street building `item` is, if it is one as the catalogue draws it.
pub fn house_in(item: &Generator) -> Option<Box<dyn HouseDials>> {
    (table().house_in)(item)
}

/// The grammar a new Shape starts from.
pub fn shape_to_start_from() -> GeneratorKind {
    (table().shape_to_start_from)()
}

/// A fire such as the catalogue's own pieces burn with.
pub fn open_fire(fire: &OpenFire) -> Generator {
    (table().open_fire)(fire)
}

/// "Renew this fire": the fires a world already holds, exchanged for the ones the catalogue places today.
pub mod renew {
    use super::{Generator, RoomRecord, table};

    /// How many old fires `tree` holds.
    pub fn old_fires(tree: &Generator) -> usize {
        (table().old_fires)(tree)
    }

    /// How many old fires the items of `record` hold.
    pub fn old_fires_of_world(record: &RoomRecord) -> usize {
        (table().old_fires_of_world)(record)
    }

    /// Exchange every old fire of `tree` for one of today's. How many there were.
    pub fn renew(tree: &mut Generator) -> usize {
        (table().renew_fires)(tree)
    }

    /// Renew every old fire of `record`. How many there were.
    pub fn renew_world(record: &mut RoomRecord) -> usize {
        (table().renew_world)(record)
    }
}

/// The smoke of a hearth, its mouth at `pos`.
pub fn chimney_smoke(pos: [f32; 3], seed: u64) -> Generator {
    (table().chimney_smoke)(pos, seed)
}

/// A flock of gulls wheeling.
pub fn gull_flock(seed: u64) -> Generator {
    (table().gull_flock)(seed)
}

/// The stack of tyres at a track's edge.
pub fn tyre_stack() -> Generator {
    (table().tyre_stack)()
}

/// The windsock of a landing strip.
pub fn windsock() -> Generator {
    (table().windsock)()
}

/// What a seeded town builds and moors at its water.
pub mod waterside {
    use super::{Generator, ThemeArchetype, table};
    pub use crate::entry::waterside::{Boat, PIER_WIDE, PIERS, Piece, QUAY, QUAY_STANDS, QUAY_TOP};

    /// `piece` in the manner of `theme`.
    pub fn piece(theme: ThemeArchetype, piece: Piece) -> Generator {
        (table().waterside)(theme, piece)
    }
}

/// The jetty a seeded world stands at its shore.
pub mod jetty {
    use super::{Generator, table};
    pub use crate::entry::jetty::{BACK, BERTH_OFF, FREEBOARD, HEAD, SEEDED_LENGTH};

    /// A jetty `length` metres long with a boat at its head for each of `berths`: the side of the deck she lies on (-1 or
    /// +1), and whether her stem points out to sea.
    pub fn moored(length: f32, berths: &[(f32, bool)]) -> Generator {
        (table().moored_jetty)(length, berths)
    }
}
