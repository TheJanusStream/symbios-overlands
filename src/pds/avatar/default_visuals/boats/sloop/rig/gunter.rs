//! The standing gunter: a yard hoisted almost vertically up a SHORT mast, so
//! the mainsail is a bermudan triangle that comes down in two pieces.
//!
//! The yard is the top of the rig, so the mast is under two thirds of the air
//! draft and the boat looks lighter for the same sail plan. The yard overlaps
//! the mast from a third of the way up, which is what a gunter's jaws do.

use super::super::super::super::craftwork::sail::Sail;
use super::super::super::dim;
use super::{Aloft, Head, Rig, Rigging};

pub(super) struct Gunter;

/// Where the heel of the yard sits on the mast, over the mast's own height.
const YARD_HEEL: f32 = 0.30;

impl Rigging for Gunter {
    fn top_per_loa(&self) -> f32 {
        0.90
    }

    fn truck_of_span(&self) -> f32 {
        0.62
    }

    fn laced_of_mast(&self) -> f32 {
        YARD_HEEL
    }

    /// Her yard is hoisted almost up the mast, not peaked aft, so there is no
    /// peak on this rig - see [`Rigging::has_gaff_peak`].
    fn has_gaff_peak(&self) -> bool {
        false
    }

    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail {
        let loa = rig.loa;
        rig.spars(a);
        // The yard: heel seated on the mast a third of the way up, head at the
        // top of the rig, raked a little aft so it does not read as a second
        // mast.
        let heel_y = rig.heel + (rig.truck - rig.heel) * YARD_HEEL;
        let head = Head {
            y: rig.top,
            z: rig.mast_z - loa * 0.030,
            r: dim(loa * 0.0052),
        };
        let yard = [
            (rig.jaw(heel_y, 0.0), dim(loa * 0.0075)),
            ([0.0, head.y, head.z], head.r),
        ];
        a.kids.push(Rig::spar(&yard, 8, a.c));
        rig.band(a, heel_y, 0.026);
        // ONE triangle: the luff runs up the mast and on up the yard. The
        // head is put on the YARD rather than straight over the mast, so the
        // luff leans with the spar it is laced to instead of standing in air
        // ahead of it above the masthead.
        let corner = [head.z - 0.004 * a.k, rig.top - loa * 0.02];
        let main = rig.triangle(a, corner);
        rig.jib(a);
        rig.rope(a, &main);
        rig.pennant(a, head);
        main
    }
}
