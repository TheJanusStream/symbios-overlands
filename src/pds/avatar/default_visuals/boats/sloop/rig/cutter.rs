//! The gaff cutter: the gaff rig's spars with two headsails.
//!
//! The outer jib stays on the bowsprit end and a staysail is set inboard on
//! its own stay to the stemhead. That is a real mass in the foretriangle
//! rather than a fitting - the gap between the mast and the jib is the
//! emptiest part of the gaff rig's silhouette.

use bevy::math::Vec3;

use super::super::super::super::craftwork::sail::Sail;
use super::{Aloft, Rig, Rigging, SET, gaff::Gaff};

pub(super) struct GaffCutter;

impl Rigging for GaffCutter {
    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail {
        let main = Gaff.build(rig, a);
        let (loa, k) = (rig.loa, a.k);
        // The inner forestay, hounds to stemhead - what the staysail hangs on.
        let [_, stem_y, stem_z] = a.hull.bow_fitting();
        let foot = Vec3::new(0.0, stem_y + loa * 0.010, stem_z - loa * 0.010);
        a.work.line(a.p.tar, &[rig.hounds(), foot], 0.006 * k);
        // The staysail, set on the OTHER side of the mast from the jib, as a
        // real staysail sheeted to the opposite quarter would be: two
        // triangles on one side merge into one at 109 px/m. The cloth is the
        // mainsail's - only the jib carries the seeded accent.
        let clew = [0.115 * loa + 0.020 * k, foot.y + 0.120 * k];
        let sail = rig.stayed([foot, rig.hounds()], clew, 0.12, -SET * k);
        let cloth = a.p.main.clone();
        rig.headsail(a, &sail, cloth, -1.0, -0.06);
        main
    }
}
