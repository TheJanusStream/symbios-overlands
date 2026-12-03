//! A course's start: an arch with a green beam, 6 m wide and 4 m tall. Part of
//! the play kit's ready pieces (see the folder's module docs).

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Generator, ZoneRole};

pub struct StartArch;

impl CatalogueEntry for StartArch {
    fn slug(&self) -> &'static str {
        "play_start_arch"
    }
    fn name(&self) -> &'static str {
        "Start Arch"
    }
    fn description(&self) -> &'static str {
        "Starts a timed course: visitors pass under this green-topped arch to set the clock \
         running."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        super::arch(ZoneRole::Start)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, zone_of};
    use super::*;
    use crate::pds::{ZoneLook, ZoneShape};

    #[test]
    fn it_is_a_start_arch_of_the_course() {
        let tree = built(&StartArch);
        let zone = zone_of(&tree, "play_start_arch");
        assert_eq!(zone.role, ZoneRole::Start);
        assert_eq!(zone.look, ZoneLook::Frame);
        assert_eq!(zone.shape, ZoneShape::Box);
        assert_eq!(zone.course, super::super::COURSE);
        assert!(tree.children.is_empty());
    }
}
