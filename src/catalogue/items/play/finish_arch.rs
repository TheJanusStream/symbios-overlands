//! A course's finish: an arch with a chequered beam, 6 m wide and 4 m tall.
//! Part of the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Generator, ZoneRole};

pub struct FinishArch;

impl CatalogueEntry for FinishArch {
    fn slug(&self) -> &'static str {
        "play_finish_arch"
    }
    fn name(&self) -> &'static str {
        "Finish Arch"
    }
    fn description(&self) -> &'static str {
        "Ends a timed course: visitors pass under this chequered arch after the last gate to \
         stop the clock and keep their best time."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::arch(ZoneRole::Finish)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, zone_of};
    use super::*;
    use crate::pds::{ZoneLook, ZoneShape};

    #[test]
    fn it_is_a_finish_arch_of_the_course() {
        let tree = built(&FinishArch);
        let zone = zone_of(&tree, "play_finish_arch");
        assert_eq!(zone.role, ZoneRole::Finish);
        assert_eq!(zone.look, ZoneLook::Frame);
        assert_eq!(zone.shape, ZoneShape::Box);
        assert_eq!(zone.course, super::super::COURSE);
        assert!(tree.children.is_empty());
    }
}
