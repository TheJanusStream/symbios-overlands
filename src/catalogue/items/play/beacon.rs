//! A beacon: a post with a glowing, lit top (#2021), handy as a tour
//! marker or a reward a game shows. Part of the play kit's ready pieces
//! (see the folder's module docs).

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    assemble, cone, cuboid_tapered, cylinder_tapered, glow, id_quat, prim, solid, sphere,
};
use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::Generator;

pub struct Beacon;

/// The lamp's colour: a warm gold.
const LAMP: [f32; 3] = [1.0, 0.78, 0.35];

impl CatalogueEntry for Beacon {
    fn slug(&self) -> &'static str {
        "play_beacon"
    }
    fn name(&self) -> &'static str {
        "Beacon"
    }
    fn description(&self) -> &'static str {
        "A post with a glowing, lit top: a tour marker, or a reward a game's rules show. Each \
         one placed is a piece of its own, so rules can name every beacon."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::read_back(assemble(vec![
            // The foot - the root, on the ground.
            prim(
                solid(cuboid_tapered(
                    [0.4, 0.1, 0.4],
                    0.0,
                    super::stone(super::STONE_DARK),
                )),
                [0.0, 0.05, 0.0],
                id_quat(),
            ),
            // The post, 2 cm into the foot.
            prim(
                solid(cylinder_tapered(
                    0.06,
                    1.5,
                    8,
                    0.0,
                    super::stone(super::STONE_PALE),
                )),
                [0.0, 0.83, 0.0],
                id_quat(),
            ),
            // The lamp, round the post's top: a light that breathes.
            lit(
                prim(
                    sphere(0.14, 4, glow(LAMP, 3.0)),
                    [0.0, 1.68, 0.0],
                    id_quat(),
                ),
                Lamp::Beacon { over: 1.7 },
            ),
            // Its cap, set onto the lamp.
            prim(
                solid(cone(0.16, 0.12, 10, super::stone(super::STONE_DARK))),
                [0.0, 1.84, 0.0],
                id_quat(),
            ),
        ]))
    }
}

/// The Beacon as built: what [`super::keeps_its_own_item`] knows it by.
///
/// It knows a beacon by its whole tree, so a change to this tree - a new
/// height, a new colour - makes every beacon already stored in a world a
/// stranger: placed again, it shares the item of the one placed before
/// it. Keep the old tree as a second form the check knows when this one
/// changes (#2021 critic D3).
pub(super) fn tree() -> Generator {
    Beacon.build("")
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, guarded};
    use super::*;

    #[test]
    fn it_is_a_post_with_a_lit_top() {
        let tree = built(&Beacon);
        guarded(&tree, "play_beacon");
        let lamp = &tree.children[1];
        let light = lamp.light.as_ref().expect("the lamp is lit");
        assert!(light.flicker.is_some(), "a beacon breathes");
    }
}
