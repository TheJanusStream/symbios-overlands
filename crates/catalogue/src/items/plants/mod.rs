//! Plant-role catalogue entries - L-system trees used both as
//! standalone catalogue items and as the species behind seeded
//! tree-scatters (see `overlands_worlds::room::scatters`).
//!
//! **How a species is built** (#2154): the grammar grows the wood and drops
//! a mark where leaves stand; the finalization dresses each mark. It does so
//! inside brackets of its own, so that the leaves' material and turns end
//! with the leaves and the wood goes on as wood. Lengths are metres, and the
//! axiom sets the first tube's width. `docs/lsystem-playbook.md` has the
//! rest.

pub mod variant;

/// Ground-cover props (#911) - the cheap card/decal scatter tier below the
/// trees, consuming the WS1 vegetation textures.
pub mod groundcover;

/// The plants of beds, planters and fields by themselves (#2157).
pub mod garden;

pub mod lsys_linden;
pub mod lsys_monopodial_tree;
pub mod lsys_sympodial_tree;
pub mod lsys_weeping_willow;
// Biome-specific species (epic #458 biome overhaul) - distinctive
// silhouettes the four generic ABOP trees can't supply.
pub mod lsys_acacia;
pub mod lsys_cactus;
pub mod lsys_dead_shrub;
pub mod lsys_mangrove;
pub mod lsys_palm;
// WS2 expansion species (epic #907, #910) - understory, grove and
// ornamental silhouettes rounding the pool out to the teens.
pub mod lsys_bamboo;
pub mod lsys_birch;
pub mod lsys_bush;
pub mod lsys_fern;
pub mod lsys_flowering_tree;
// Ashmere's species (#1496) - the trees and shrubs of the agent Reeve's
// region, a Norfolk manor village of about 1300, each the generator saved
// in its room record. Its birch replaced `lsys_birch`'s tree above.
pub mod lsys_apple;
pub mod lsys_gorse;
pub mod lsys_hazel;
pub mod lsys_oak;
pub mod lsys_yew;
// Civic planting species (#972) - small, gardened plants the civic planter
// and garden bed nest inside their own containers.
pub mod lsys_coneflower;
pub mod lsys_topiary_standard;
pub mod lsys_trailing_ivy;
// Berlin's street trees: the poplars (#1713), a columnar broadleaf where the
// inventory's Populus drew as the spruce, and the maples and false acacias
// (#2155).
pub mod lsys_maple;
pub mod lsys_poplar;
pub mod lsys_robinia;
// A large fern grown frond by frond (#2155), beside the card for strewing.
pub mod lsys_wood_fern;
// The jungle's, the desert's and the savanna's own (#2158).
pub mod lsys_agave;
pub mod lsys_banana;
pub mod lsys_baobab;
pub mod lsys_kapok;
pub mod lsys_prickly_pear;
// Invented growths for the enchanted and the alien themes (#2158).
pub mod lsys_fiddlehead;
pub mod lsys_glass_reed;
pub mod lsys_lantern_tree;
pub mod lsys_nerve_fan;
pub mod lsys_siphon_lily;

#[cfg(test)]
mod tests {
    use super::variant::split_colours;
    use crate::pds::{GeneratorKind, sanitize_generator};
    use crate::{CatalogueEntry, StructureRole};

    fn grown_from_a_grammar() -> impl Iterator<Item = &'static &'static dyn CatalogueEntry> {
        crate::ENTRIES.iter().filter(|e| {
            e.role() == StructureRole::Plant
                && matches!(e.build("").kind, GeneratorKind::LSystem { .. })
        })
    }

    /// Every plant is already what a record keeps, in every variant: the
    /// sanitiser has nothing to clamp, cut or drop.
    #[test]
    fn every_plant_is_kept_as_built() {
        let mut seen = 0;
        for entry in grown_from_a_grammar() {
            let names = entry.variants().iter().map(|v| Some(v.name));
            for name in names.chain([None]) {
                let mut built = entry.build("");
                if let (Some(name), GeneratorKind::LSystem { materials, .. }) =
                    (name, &mut built.kind)
                {
                    super::variant::apply_named(entry.variants(), name, materials);
                }
                let mut kept = built.clone();
                sanitize_generator(&mut kept);
                assert_eq!(kept, built, "{} {name:?}", entry.slug());
                seen += 1;
            }
        }
        assert!(seen > 30, "{seen} plants and variants");
    }

    /// The species drawn anew (#2154, #2155), whose colours lie in their
    /// textures: a re-skin turns at least one texture's colours, and nothing
    /// in a texture but its colours.
    #[test]
    fn a_re_skin_turns_colours_and_nothing_else() {
        for slug in ["lsys_ternary_props", "lsys_maple", "lsys_coneflower"] {
            let entry = crate::by_slug(slug).expect("a plant of the catalogue");
            let GeneratorKind::LSystem { materials, .. } = entry.build("").kind else {
                panic!("{slug} is an L-system");
            };
            assert!(!entry.variants().is_empty(), "{slug}");
            for variant in entry.variants() {
                let mut worn = materials.clone();
                (variant.apply)(&mut worn);
                let mut turned = 0;
                for (slot, authored) in &materials {
                    let (before, rest) = split_colours(&authored.texture);
                    let (after, kept) = split_colours(&worn[slot].texture);
                    assert_eq!(kept, rest, "{slug} {}: slot {slot}", variant.name);
                    turned += usize::from(after != before);
                }
                assert!(turned > 0, "{slug} {}: no colour turned", variant.name);
            }
        }
    }
}
