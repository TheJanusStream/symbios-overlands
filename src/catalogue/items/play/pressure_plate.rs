//! A pressure plate: a low stone slab with an area over it (#2021), for a
//! game's rules to answer a visitor stepping on it. Part of the play kit's
//! ready pieces (see the folder's module docs).

use crate::catalogue::items::util::{assemble, cuboid_tapered, id_quat, prim, solid};
use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::Generator;

pub struct PressurePlate;

/// The slab's footprint (m): the area's too, so a walker whose body centre
/// is over the slab is in it.
const SIDE_M: f32 = 1.3;

impl CatalogueEntry for PressurePlate {
    fn slug(&self) -> &'static str {
        "play_pressure_plate"
    }
    fn name(&self) -> &'static str {
        "Pressure Plate"
    }
    fn description(&self) -> &'static str {
        "A low stone plate with an area over it: a game's rules answer a visitor stepping on \
         it. Each one placed is a piece of its own, so rules can name every plate."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::read_back(assemble(vec![
            // The frame the plate is set in - the root, on the ground.
            prim(
                solid(cuboid_tapered(
                    [SIDE_M, 0.06, SIDE_M],
                    0.0,
                    super::stone(super::STONE_DARK),
                )),
                [0.0, 0.03, 0.0],
                id_quat(),
            ),
            // The plate, sunk into its frame and standing 4 cm proud of it.
            prim(
                solid(cuboid_tapered(
                    [SIDE_M - 0.2, 0.06, SIDE_M - 0.2],
                    0.0,
                    super::stone(super::STONE_PALE),
                )),
                [0.0, 0.07, 0.0],
                id_quat(),
            ),
            // The area, from the ground up past a walker's chest.
            prim(
                super::area(crate::pds::ZoneShape::Box, [SIDE_M, 2.0, SIDE_M]),
                [0.0, 0.0, 0.0],
                id_quat(),
            ),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{area_of, built, guarded};
    use super::*;

    #[test]
    fn it_is_a_plate_with_an_area_a_walker_passes_through() {
        let tree = built(&PressurePlate);
        guarded(&tree, "play_pressure_plate");
        let area = area_of(&tree, "play_pressure_plate");
        assert_eq!(area.size.0, [SIDE_M, 2.0, SIDE_M]);
        // A walker's body centre, about a metre over the ground, is inside
        // it with room to jump.
        assert!(area.size.0[1] >= 2.0);
    }
}
