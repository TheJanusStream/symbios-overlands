//! A catalogue building as a district or a hamlet grows it: seeded, weathered
//! by its place's wealth and strife, and set at its size.

use crate::entry::CatalogueEntry;
use crate::pds::{Fp3, Generator, material_finish, ruin};

/// Per-instance entity ceiling for one seeded tree (#810). L-system
/// expansion is exponential in `iterations`, and the field census measured
/// 111 → 10,242 entities per tree across seeds - the deriver steps a
/// tree's iterations down until its measured expansion fits under this.
/// 1,600 keeps the lushest healthy species observed (~1,557/tree) intact
/// while amputating the order-of-magnitude outliers.
pub const TREE_ENTITY_BUDGET: u64 = 1_600;

/// One shared road-layer generator: the catalogue entry built, its grammars
/// reseeded, finished and ruined by the layer's prosperity and escalation -
/// one derivation per entry, shared by all its instances - and drawn at
/// `scale` by its root (#1553), about the ground point its placement stands
/// it on, as the seeded settlements' members are. Every Shape node takes the
/// entry's seed (#1514): it was stamped on the root only, and every grammar
/// entry roots on a footing box, so the seed reached none of them.
///
/// A geodata region's street level grows its buildings with it too
/// (#1588), so they are the lots' own.
pub fn grow_generator(
    entry: &dyn CatalogueEntry,
    did: &str,
    entry_seed: u64,
    character: (f32, f32),
    scale: f32,
) -> Generator {
    grow_built(entry, entry.build(did), entry_seed, character, scale)
}

/// [`grow_built`] for a building that stands flush in a row: a street
/// building on a Berlin footprint (#1598). Its ruin sinks and weathers it
/// as any other's, but leaves its size and its stance alone - a shrunken
/// copy opens a gap at both its party walls, and its entry bounds its lean
/// to nothing ([`CatalogueEntry::ruin_max_lean`]).
pub fn grow_flush(
    entry: &dyn CatalogueEntry,
    built: Generator,
    entry_seed: u64,
    (prosperity, escalation): (f32, f32),
    scale: f32,
) -> Generator {
    let mut tree = built.with_shape_seed(entry_seed);
    material_finish::apply_socio_finish(&mut tree, prosperity, escalation);
    let size = tree.transform.scale;
    let parts = tree.children.len();
    ruin::apply_ruin_bounded(&mut tree, escalation, entry_seed, entry.ruin_max_lean());
    tree.transform.scale = size;
    // Nor rubble, which a fought-over room scatters at the root: a street
    // building's root is its footing's grammar at the ground (#1646), no
    // longer a buried block that hid it, and the rubble would stand inside
    // its ground storey. Its one part, its body, is never collapsed, so the
    // rubble is what lies past it.
    tree.children.truncate(parts);
    scale_about_ground(&mut tree, scale);
    tree
}

/// [`grow_generator`] for `entry` as `built` rather than as it builds
/// itself, reseeded, finished, ruined and scaled as every other.
pub fn grow_built(
    entry: &dyn CatalogueEntry,
    built: Generator,
    entry_seed: u64,
    (prosperity, escalation): (f32, f32),
    scale: f32,
) -> Generator {
    let mut tree = built.with_shape_seed(entry_seed);
    material_finish::apply_socio_finish(&mut tree, prosperity, escalation);
    ruin::apply_ruin_bounded(&mut tree, escalation, entry_seed, entry.ruin_max_lean());
    scale_about_ground(&mut tree, scale);
    tree
}

/// Draw a member at `scale` (#1454): an item is scaled by its root prim, not
/// by its placement - the world compile leaves an absolute placement's scale
/// unapplied. The root's translation scales with it, so the tree grows about
/// the ground point the placement stands it on: a root that sits above its
/// own foot keeps that foot on the ground.
///
/// Shared with the road layer's lot buildings (#1553), which bake their
/// lot fit into the generator the same way.
pub fn scale_about_ground(generator: &mut Generator, scale: f32) {
    if scale == 1.0 {
        return;
    }
    let t = &mut generator.transform;
    t.scale = Fp3(t.scale.0.map(|c| c * scale));
    t.translation = Fp3(t.translation.0.map(|c| c * scale));
}
