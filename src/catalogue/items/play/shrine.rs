//! A shrine: a stone pedestal in a ring of standing stones, with an area
//! round it (#2021), for a game's rules to answer a visitor reaching it.
//! Part of the play kit's ready pieces (see the folder's module docs).

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    assemble, cuboid_tapered, cylinder_tapered, id_quat, prim, quat_y, solid,
};
use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::Generator;

pub struct Shrine;

/// The ring of standing stones' radius (m), and the area's diameter: the
/// ring and a little more.
const RING_M: f32 = 1.6;
const AREA_M: f32 = 4.0;

impl CatalogueEntry for Shrine {
    fn slug(&self) -> &'static str {
        "play_shrine"
    }
    fn name(&self) -> &'static str {
        "Shrine"
    }
    fn description(&self) -> &'static str {
        "A stone pedestal in a ring of standing stones, with an area round it: a game's rules \
         answer a visitor reaching it. Each one placed is a piece of its own, so rules can \
         name every shrine."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        let mut prims = vec![
            // The round footing - the root, on the ground.
            prim(
                solid(cylinder_tapered(
                    1.0,
                    0.2,
                    16,
                    0.0,
                    super::stone(super::STONE_DARK),
                )),
                [0.0, 0.1, 0.0],
                id_quat(),
            ),
            // The pedestal, sunk 5 cm into the footing, narrowing upward.
            prim(
                solid(cylinder_tapered(
                    0.3,
                    0.9,
                    10,
                    0.15,
                    super::stone(super::STONE_PALE),
                )),
                [0.0, 0.6, 0.0],
                id_quat(),
            ),
            // Its top stone, sunk 2 cm onto it.
            prim(
                solid(cuboid_tapered(
                    [0.7, 0.1, 0.7],
                    0.0,
                    super::stone(super::STONE_DARK),
                )),
                [0.0, 1.08, 0.0],
                id_quat(),
            ),
        ];
        // Six standing stones round it, each set 3 cm into the ground and
        // turned to face the pedestal.
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            prims.push(prim(
                solid(cuboid_tapered(
                    [0.3, 0.6, 0.2],
                    0.15,
                    super::stone(super::STONE_PALE),
                )),
                [a.cos() * RING_M, 0.27, a.sin() * RING_M],
                quat_y(-a + TAU / 4.0),
            ));
        }
        // The area round it all, from the ground up past a walker's chest.
        prims.push(prim(
            super::area(crate::pds::ZoneShape::Cylinder, [AREA_M, 2.5, AREA_M]),
            [0.0, 0.0, 0.0],
            id_quat(),
        ));
        super::read_back(assemble(prims))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{area_of, built, guarded};
    use super::*;

    #[test]
    fn it_is_a_shrine_with_an_area_round_its_ring() {
        let tree = built(&Shrine);
        guarded(&tree, "play_shrine");
        let area = area_of(&tree, "play_shrine");
        assert_eq!(area.shape, crate::pds::ZoneShape::Cylinder);
        // The ring's stones stand inside the area.
        assert!(area.size.0[0] / 2.0 > RING_M + 0.2);
    }
}
