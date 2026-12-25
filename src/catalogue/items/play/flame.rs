//! A flame: one still leaf of fire on an ember bed, moving and lit (#2021),
//! sized to sit in a lantern or on a brazier - what a game shows and hides.
//! Part of the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::items::fx::fire::{Blaze, Fire};
use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{assemble, cone, cylinder_tapered, glow, id_quat, prim, solid};
use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::Generator;

pub struct Flame;

/// How high it leaps (m): a little over the solid flame it was, for a drawn
/// one thins toward its tip.
const HIGH: f32 = 0.30;

impl CatalogueEntry for Flame {
    fn slug(&self) -> &'static str {
        "play_flame"
    }
    fn name(&self) -> &'static str {
        "Flame"
    }
    fn description(&self) -> &'static str {
        "A small lit flame on an ember bed, to set in a lantern or on a brazier: a game's \
         rules show it and hide it. Each one placed is a piece of its own, so rules can name \
         every flame."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        // One node for its fire, so a rule that hides the piece hides its
        // light with its flame, as before.
        super::read_back(assemble(vec![
            ember_bed(),
            Fire::of(Blaze::Candle, HIGH)
                .lit(Lamp::Flame { over: 1.0 })
                .at([0.0, 0.03, 0.0], 0x0002_1F1A),
        ]))
    }
}

/// The ember bed - the root, on what it is set on.
fn ember_bed() -> Generator {
    prim(
        solid(cylinder_tapered(
            0.08,
            0.03,
            10,
            0.0,
            super::stone(super::EMBER),
        )),
        [0.0, 0.015, 0.0],
        id_quat(),
    )
}

/// The Flame as built: what [`super::keeps_its_own_item`] knows it by.
///
/// It knows a flame by its whole tree, so a change to this tree - a new
/// size, a new colour - makes every flame already stored in a world a
/// stranger: placed again, it shares the item of the one placed before
/// it. Keep the old tree as a further form the check knows when this one
/// changes (#2021 critic D3), as [`solid_tree`] is.
pub(in crate::catalogue::items) fn tree() -> Generator {
    Flame.build("")
}

/// The Flame as it was built until the flame books: a solid cone, glowing.
/// Worlds hold it and keep it, and one placed again is still a piece of its
/// own.
pub(crate) fn solid_tree() -> Generator {
    super::read_back(assemble(vec![
        ember_bed(),
        // Its foot 1 cm into the bed.
        lit(
            prim(
                cone(0.06, 0.24, 8, glow([1.0, 0.55, 0.18], 5.0)),
                [0.0, 0.14, 0.0],
                id_quat(),
            ),
            Lamp::Flame { over: 1.0 },
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, guarded};
    use super::*;

    #[test]
    fn it_is_a_small_lit_flame() {
        let tree = built(&Flame);
        guarded(&tree, "play_flame");
        let flame = &tree.children[0];
        let light = flame.light.as_ref().expect("the flame is lit");
        assert!(light.flicker.is_some(), "a flame wavers");
        // Two parts, small enough to sit in a lantern.
        assert_eq!(tree.children.len(), 1);
    }

    /// The solid Flame as worlds hold it: read out of one written before the
    /// books came.
    const SOLID: &str = r#"{"$type":"network.symbios.gen.cylinder","radius":800,"height":300,"resolution":10,"solid":true,
        "material":{"base_color":[1800,1000,700],"roughness":9000},
        "transform":{"translation":[0,150,0]},
        "children":[{"$type":"network.symbios.gen.cone","radius":600,"height":2400,"resolution":8,"solid":false,
        "material":{"base_color":[10000,5500,1800],"emission_color":[10000,5500,1800],"emission_strength":50000,"roughness":4000,"metallic":1000},
        "transform":{"translation":[0,1250,0]},
        "light":{"color":[10000,5500,1800],"brightness":160000,"range":30000,"flicker":{"$type":"network.symbios.light.flicker","amount":1500,"rate":30000}}}]}"#;

    /// A flame placed before the books came is still known as the kit's: the
    /// solid tree a world stored, to the letter as the last build wrote it.
    #[test]
    fn a_solid_flame_of_an_older_world_keeps_its_own_item() {
        assert_ne!(solid_tree(), tree());
        assert!(super::super::keeps_its_own_item(&solid_tree()));
        assert!(super::super::keeps_its_own_item(&tree()));
        let stored: Generator = serde_json::from_str(SOLID).expect("reads");
        assert_eq!(stored, solid_tree());
    }
}
