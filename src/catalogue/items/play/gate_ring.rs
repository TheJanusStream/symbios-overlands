//! A course's gate at order 1, drawn as a ring 8 m across in a zone 8 m wide,
//! 8 m tall and 2 m deep: room to steer a flying body through. Part of the
//! play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Generator, ZoneLook, ZoneRole};

pub struct GateRing;

impl CatalogueEntry for GateRing {
    fn slug(&self) -> &'static str {
        "play_gate_ring"
    }
    fn name(&self) -> &'static str {
        "Gate Ring"
    }
    fn description(&self) -> &'static str {
        "A big amber ring on a timed course: visitors fly or drive through it. Raise it into \
         the air for a flying course."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::zone(ZoneRole::Gate, ZoneLook::Ring, [8.0, 8.0, 2.0])
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, zone_of};
    use super::*;
    use crate::pds::ZoneShape;

    #[test]
    fn it_is_a_gate_with_a_ring_of_the_course() {
        let tree = built(&GateRing);
        let zone = zone_of(&tree, "play_gate_ring");
        assert_eq!(zone.role, ZoneRole::Gate);
        assert_eq!(zone.look, ZoneLook::Ring);
        assert_eq!(zone.shape, ZoneShape::Box);
        assert_eq!(zone.course, super::super::COURSE);
        assert_eq!(zone.order, 1);
        assert!(tree.children.is_empty());
    }
}
