//! The stumpy bermudan: one triangle on one spar, the whole rig on the mast.
//!
//! The rig for the Sleek stance. Nothing crosses the mast, so the silhouette
//! is a single sweep, and the mast can take the whole air draft because it IS
//! the whole air draft. The price is that a bermudan main of the same area
//! wants a longer foot, so the boom reaches past the gaff rig's, the way a
//! real stumpy rig's does.

use super::super::super::super::craftwork::sail::Sail;
use super::{Aloft, Rig, Rigging};

pub(super) struct Bermuda;

impl Rigging for Bermuda {
    fn top_per_loa(&self) -> f32 {
        0.93
    }

    fn boom_reach(&self) -> (f32, f32) {
        (0.045, 0.012)
    }

    fn laced_of_mast(&self) -> f32 {
        1.0
    }

    /// One triangle on one spar: nothing is peaked, so there is no peak -
    /// see [`Rigging::has_gaff_peak`].
    fn has_gaff_peak(&self) -> bool {
        false
    }

    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail {
        rig.spars(a);
        // The head a little under the truck, the luff straight up the mast.
        let head = [rig.mast_z - 0.014 * a.k, rig.truck - rig.loa * 0.03];
        let main = rig.triangle(a, head);
        rig.jib(a);
        rig.rope(a, &main);
        rig.pennant(a, rig.masthead());
        main
    }
}
