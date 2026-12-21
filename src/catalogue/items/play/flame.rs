//! A flame: a small fire on an ember bed, glowing and lit (#2021), sized to
//! sit in a lantern or on a brazier - what a game shows and hides. Part of
//! the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{assemble, cone, cylinder_tapered, glow, id_quat, prim, solid};
use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::Generator;

pub struct Flame;

/// The flame's colour.
const FLAME: [f32; 3] = [1.0, 0.55, 0.18];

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
        super::read_back(assemble(vec![
            // The ember bed - the root, on what it is set on.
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
            ),
            // The flame, its foot 1 cm into the bed: a light that wavers,
            // lighting what stands about a metre round it.
            lit(
                prim(
                    cone(0.06, 0.24, 8, glow(FLAME, 5.0)),
                    [0.0, 0.14, 0.0],
                    id_quat(),
                ),
                Lamp::Flame { over: 1.0 },
            ),
        ]))
    }
}

/// The Flame as built: what [`super::keeps_its_own_item`] knows it by.
///
/// It knows a flame by its whole tree, so a change to this tree - a new
/// size, a new colour - makes every flame already stored in a world a
/// stranger: placed again, it shares the item of the one placed before
/// it. Keep the old tree as a second form the check knows when this one
/// changes (#2021 critic D3).
pub(super) fn tree() -> Generator {
    Flame.build("")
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
}
