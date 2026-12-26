//! The gaff rig - a gaff main and a single jib on a bowsprit. The rig the
//! sloop was agreed on in #1363, and the floor every theme can reach.

use super::super::super::super::craftwork::sail::Sail;
use super::{Aloft, Rig, Rigging};

pub(super) struct Gaff;

impl Rigging for Gaff {
    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail {
        rig.spars(a);
        let main = rig.gaff(a);
        rig.jib(a);
        rig.rope(a, &main);
        rig.pennant(a, rig.masthead());
        main
    }
}
