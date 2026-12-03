//! A course's gate at order 1: an amber arch, 6 m wide and 4 m tall. Part of
//! the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Generator, ZoneRole};

pub struct GateArch;

impl CatalogueEntry for GateArch {
    fn slug(&self) -> &'static str {
        "play_gate_arch"
    }
    fn name(&self) -> &'static str {
        "Gate Arch"
    }
    fn description(&self) -> &'static str {
        "An amber gate on a timed course: visitors pass under the gates in order on the way \
         to the finish."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::arch(ZoneRole::Gate)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, zone_of};
    use super::*;
    use crate::pds::{ZoneLook, ZoneShape};

    #[test]
    fn it_is_a_gate_arch_of_the_course() {
        let tree = built(&GateArch);
        let zone = zone_of(&tree, "play_gate_arch");
        assert_eq!(zone.role, ZoneRole::Gate);
        assert_eq!(zone.look, ZoneLook::Frame);
        assert_eq!(zone.shape, ZoneShape::Box);
        assert_eq!(zone.course, super::super::COURSE);
        assert_eq!(zone.order, 1);
        assert!(tree.children.is_empty());
    }
}
