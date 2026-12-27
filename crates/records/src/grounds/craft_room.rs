//! The room a place for a craft keeps round it (#1798, #1905, #1910): which
//! generators of a record are such places, and how wide their craft swings.

use crate::seeded::names::{LANDMARK, MAST, PAD};

/// The room the scatters keep round a place for a craft (#1798, #1905): a
/// helicopter's rotor round its pad, an airship swinging round its mast
/// ([`crate::catalogue::Craft::room`]), past the place's own ground, as its
/// siting keeps that room clear (`overlands_worlds::room::crafts`). Its water
/// clearance stays its own ground, the disc it snaps to and the water walks
/// it off: the mast's 3 m kept a tree's trunk out of its lattice and not
/// the tree's crown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CraftRoom {
    /// The ground its catalogue entry stands on (m, at scale 1), which a
    /// placement recording less clearance keeps all the same - a helipad
    /// placed by hand records none. `None` for a seeded place - a world's
    /// pad or mast, a settlement's own dock or landing pad - whose
    /// placement records the ground it stands on itself.
    pub ground: Option<f32>,
    /// Its craft's room past that ground (m).
    pub room: f32,
}

impl CraftRoom {
    /// The clearance the scatters keep round a placement recording
    /// `clearance`: its own, or its entry's ground where that is wider.
    pub fn clearance(&self, clearance: f32) -> f32 {
        self.ground
            .map_or(clearance, |ground| clearance.max(ground))
    }
}

/// The place for a craft `generator_ref` places in `record`, with the room
/// its craft takes (see [`CraftRoom`]), or none for anything else.
///
/// A seeded world's pad and mast by their names ([`PAD`], [`MAST`]) - the
/// cross-theme helipad and mooring mast and a theme's own (a space
/// outpost's landing pad, a steampunk airship dock) alike - exactly as
/// they always were. Any other placement by the catalogue entry its
/// generator is, where that entry serves a craft that takes room
/// ([`crate::catalogue::CatalogueEntry::serves`]): named by the entry's
/// slug, as a drop from the Catalogue names it (`helipad`, or `helipad_2`
/// beside another), or built as the entry builds it, whatever its name - a
/// renamed pad, or one dropped from an inventory.
///
/// A seeded settlement's own building ([`settlement_member`]) is such a
/// place where it stands on such an entry's prim (#1910,
/// [`craft_entry_stood_on`]): a steampunk settlement that is not poor can
/// stand an airship dock among its buildings and such a space outpost a
/// landing pad, and their world then sites no mast or pad of its own, so
/// that dock is where its airship swings. It was left out until then, trees standing in the
/// swing, so that no seeded world's scatters moved. Its tree is not the
/// one its entry builds - the seeder weathers it, scales it and, in a
/// world at odds, leans and fells its parts - so neither its name nor its
/// tree tells it, and the prim it stands on does. Its placement records
/// the ground it stands on at the size it is drawn, as a seeded pad's does.
pub fn craft_room(record: &crate::pds::RoomRecord, generator_ref: &str) -> Option<CraftRoom> {
    use crate::catalogue::Craft;
    let seeded = |craft: Craft| CraftRoom {
        ground: None,
        room: craft.room(),
    };
    match generator_ref {
        PAD => return Some(seeded(Craft::Helicopter)),
        MAST => return Some(seeded(Craft::Airship)),
        _ if settlement_member(generator_ref) => {
            return record
                .generators
                .get(generator_ref)
                .and_then(craft_entry_stood_on)
                .map(seeded);
        }
        _ => {}
    }
    let (craft, ground) = craft_entry_named(generator_ref).or_else(|| {
        record
            .generators
            .get(generator_ref)
            .and_then(craft_entry_built)
    })?;
    Some(CraftRoom {
        ground: Some(ground),
        room: craft.room(),
    })
}

/// [`craft_room`] once per generator for one pass over a record's
/// placements: a generator matched by its tree is written out to compare
/// (`craft_entry_built`), and a world can stand a thousand copies of one
/// generator, which the editor re-reads on every change of the record.
pub struct CraftRooms<'a> {
    record: &'a crate::pds::RoomRecord,
    known: std::collections::HashMap<&'a str, Option<CraftRoom>>,
}

/// Whether `generator_ref` names one of a seeded settlement's own members
/// (`overlands_worlds::room::build`): its landmarks (`landmark`,
/// `landmark_1`, ...), secondaries and props (`settlement_...`). An owner's
/// own generator under such a name is read as one, as [`craft_room`] tells
/// it.
fn settlement_member(generator_ref: &str) -> bool {
    generator_ref.starts_with(LANDMARK) || generator_ref.starts_with("settlement_")
}

/// The craft and the ground of the catalogue entry `name` names, where it
/// serves a craft that takes room: its slug, or its slug with the `_2`,
/// `_3`, ... a drop beside a different generator of that name is given, as
/// is every drop of a course gate after the first
/// (`ui::inventory::drop::choose_room_generator_key`).
fn craft_entry_named(name: &str) -> Option<(crate::catalogue::Craft, f32)> {
    let unsuffixed = name
        .rsplit_once('_')
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map(|(base, _)| base);
    [Some(name), unsuffixed]
        .into_iter()
        .flatten()
        .filter_map(crate::catalogue::by_slug)
        .find_map(|entry| {
            let craft = entry.serves().filter(|craft| craft.room() > 0.0)?;
            Some((craft, entry.footprint().clearance))
        })
}

/// A catalogue entry that serves a craft that takes room, as a generator is
/// told from it: by its whole tree ([`craft_entry_built`]) or by the prim
/// it stands on ([`craft_entry_stood_on`]).
pub struct CraftEntry {
    /// Its root's kind and how many children that has: what a generator is
    /// compared by before anything of it is written out.
    kind: std::mem::Discriminant<crate::pds::GeneratorKind>,
    children: usize,
    /// The tree it builds, as the wire writes it.
    tree: serde_json::Value,
    /// The prim it stands on ([`standing_prim`]).
    pub stands_on: serde_json::Value,
    pub craft: crate::catalogue::Craft,
    /// The ground it stands on (m, at scale 1).
    ground: f32,
}

/// Every [`CraftEntry`] of the catalogue, each one's tree built once.
pub fn craft_entries() -> &'static [CraftEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<CraftEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        crate::catalogue::entries()
            .iter()
            .filter_map(|entry| {
                let craft = entry.serves().filter(|craft| craft.room() > 0.0)?;
                // Every such entry builds the same tree for every owner.
                let tree = entry.build("");
                Some(CraftEntry {
                    kind: std::mem::discriminant(&tree.kind),
                    children: tree.children.len(),
                    stands_on: standing_prim(&tree)?,
                    tree: serde_json::to_value(&tree).ok()?,
                    craft,
                    ground: entry.footprint().clearance,
                })
            })
            .collect()
    })
}

/// The craft and the ground of the catalogue entry that builds `generator`,
/// where it serves a craft that takes room: the same tree as the entry
/// builds it, compared as the wire writes it. One whose kind or count of
/// children differs is not written out to compare.
fn craft_entry_built(generator: &crate::pds::Generator) -> Option<(crate::catalogue::Craft, f32)> {
    let kind = std::mem::discriminant(&generator.kind);
    let mut written = None;
    craft_entries()
        .iter()
        .filter(|entry| entry.kind == kind && entry.children == generator.children.len())
        .find(|entry| {
            written
                .get_or_insert_with(|| serde_json::to_value(generator).ok())
                .as_ref()
                == Some(&entry.tree)
        })
        .map(|entry| (entry.craft, entry.ground))
}

/// The prim `generator` stands on, as the wire writes it: its root's own
/// kind - its shape alone - and nothing of its transform or of what stands
/// on it. What is not its shape is put back to what a bare primitive has:
/// every material of it, each face's own paint, how a texture is laid on
/// it and whether it is solid. Its dimensions and its torture are its
/// shape.
///
/// It is what a seeded settlement leaves of a member's entry
/// (`overlands_worlds::room::build`): the finish that weathers it by its
/// world's wealth and strife repaints every material, the ruin leans,
/// sinks, shrinks and fells the parts above and scatters rubble among
/// them, a calm world lights its hearths and its own scale is set on the
/// root's transform - and none of them reshapes the root's prim or takes it
/// away. Nor does an owner who repaints it afterwards, one face or all: a
/// face's override keeps its key on the wire once its material is the
/// default, so the faces go rather than their materials alone.
pub fn standing_prim(generator: &crate::pds::Generator) -> Option<serde_json::Value> {
    let mut kind = generator.kind.clone();
    for material in crate::pds::material_finish::node_materials_mut(&mut kind) {
        *material = Default::default();
    }
    if let Some(common) = kind.common_mut() {
        common.faces.clear();
        common.uv_mapping = None;
        common.solid = false;
    }
    serde_json::to_value(&kind).ok()
}

/// The craft of the catalogue entry a seeded settlement's member
/// `generator` was built from, where that entry serves a craft that takes
/// room (#1910): the entry that stands on the same prim ([`standing_prim`]).
/// One whose root is of another kind is not written out to compare.
///
/// The catalogue holds it to that (`tests::no_other_entry_stands_on_a_crafts_prim`):
/// no entry stands on the prim of one that serves another craft, or none.
pub fn craft_entry_stood_on(generator: &crate::pds::Generator) -> Option<crate::catalogue::Craft> {
    let kind = std::mem::discriminant(&generator.kind);
    let mut stands_on = None;
    craft_entries()
        .iter()
        .filter(|entry| entry.kind == kind)
        .find(|entry| {
            stands_on
                .get_or_insert_with(|| standing_prim(generator))
                .as_ref()
                == Some(&entry.stands_on)
        })
        .map(|entry| entry.craft)
}

impl<'a> CraftRooms<'a> {
    pub fn new(record: &'a crate::pds::RoomRecord) -> Self {
        Self {
            record,
            known: std::collections::HashMap::new(),
        }
    }

    /// The place for a craft `generator_ref` places, as [`craft_room`]
    /// answers it, resolved the first time this pass asks.
    pub fn of(&mut self, generator_ref: &'a str) -> Option<CraftRoom> {
        let record = self.record;
        *self
            .known
            .entry(generator_ref)
            .or_insert_with(|| craft_room(record, generator_ref))
    }
}
