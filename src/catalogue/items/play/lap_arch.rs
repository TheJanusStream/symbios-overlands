//! A circuit's start and finish in one arch: a finish zone with its
//! chequered frame and, as its one child at its own pose, a start zone of
//! the same size that draws nothing. Part of the play kit's ready pieces
//! (see the folder's module docs).
//!
//! The two volumes are one, so a visitor crossing the arch enters both at
//! the same instant, and the runtime takes the finish first on such a tie
//! (`play::run::sort_entries`): the first crossing starts a run (there is
//! none to finish), and each crossing after the course's gates records the
//! lap and starts the next. A crossing before the last gate is answered as
//! a finish too early, then starts the run again, as entering any start
//! does. With no gate it would time about 0 s, which the course check
//! warns of; the description asks for a gate.

use crate::catalogue::{CatalogueEntry, StructureRole};
use crate::pds::{Generator, ZoneLook, ZoneRole};

pub struct LapArch;

impl CatalogueEntry for LapArch {
    fn slug(&self) -> &'static str {
        "play_lap_arch"
    }
    fn name(&self) -> &'static str {
        "Lap Arch"
    }
    fn description(&self) -> &'static str {
        "Start and finish in one chequered arch, for a timed course that runs in a loop: each \
         time visitors come back through it they finish a lap and start the next. Place at \
         least one gate on the way round."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Tool
    }
    fn build(&self, _local_did: &str) -> Generator {
        let mut finish = super::arch(ZoneRole::Finish);
        let mut start = super::arch(ZoneRole::Start);
        if let crate::pds::GeneratorKind::Zone(params) = &mut start.kind {
            params.look = ZoneLook::None;
        }
        finish.children.push(start);
        finish
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{built, zone_of};
    use super::*;
    use crate::pds::{TransformData, ZoneShape};

    /// A finish with its frame at the root, and one start child of the same
    /// volume at the root's own pose, drawing nothing.
    #[test]
    fn it_is_a_finish_and_a_start_in_one_volume() {
        let tree = built(&LapArch);
        let finish = zone_of(&tree, "play_lap_arch");
        assert_eq!(finish.role, ZoneRole::Finish);
        assert_eq!(finish.look, ZoneLook::Frame);
        assert_eq!(finish.course, super::super::COURSE);
        assert_eq!(tree.children.len(), 1);
        let child = &tree.children[0];
        let start = zone_of(child, "play_lap_arch's start");
        assert_eq!(start.role, ZoneRole::Start);
        assert_eq!(start.look, ZoneLook::None, "the finish's frame is the look");
        assert_eq!(start.course, finish.course);
        assert_eq!(start.size, finish.size);
        assert_eq!(
            (start.shape, finish.shape),
            (ZoneShape::Box, ZoneShape::Box)
        );
        assert_eq!(
            child.transform,
            TransformData::default(),
            "at the finish's own pose, so the two volumes are one"
        );
        assert!(child.children.is_empty());
    }
}
