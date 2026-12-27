//! A gaff main with a square topsail crossed above it - the historic themes'
//! rig, and the only one whose highest point is a spar other than the mast.
//!
//! A real gaff boat carrying a square topsail carries a TOPMAST fidded above
//! her lower mast, and the yard crosses that. Without it the yard crosses thin
//! air a third of a metre over the masthead - the prototype's first draw did
//! exactly that (#1366 defect 5). The topmast truck is the top of this rig and
//! the lower mast comes down to four fifths of the span to pay for it.

use bevy::math::Vec3;

use super::super::super::super::craftwork::{
    sail::{Sail, square},
    stock,
};
use super::super::super::dim;
use super::{Aloft, Head, Rig, Rigging};

pub(super) struct SquareTopsail;

/// How far under the topmast truck the yard is crossed, as a fraction of the
/// overall length - a pennant's hoist, so the flag flies clear above it.
const YARD_UNDER_TRUCK: f32 = 0.032;

impl Rigging for SquareTopsail {
    fn top_per_loa(&self) -> f32 {
        0.92
    }

    fn truck_of_span(&self) -> f32 {
        0.80
    }

    fn build(&self, rig: &Rig, a: &mut Aloft) -> Sail {
        let (loa, k) = (rig.loa, a.k);
        // Everything the gaff rig carries, except that the pennant flies from
        // the topmast rather than the lower masthead.
        rig.spars(a);
        let main = rig.gaff(a);
        rig.jib(a);
        rig.rope(a, &main);
        // The topmast, fidded over the lower masthead and standing to the top
        // of the rig.
        let topmast = Head {
            y: rig.top,
            z: rig.mast_z,
            r: dim(loa * 0.0042),
        };
        let spar = [
            (
                [0.0, rig.truck - loa * 0.030, rig.mast_z],
                dim(loa * 0.0058),
            ),
            ([0.0, topmast.y, topmast.z], topmast.r),
        ];
        a.kids.push(Rig::spar(&spar, 8, a.c));
        rig.band(a, rig.truck - loa * 0.004, 0.030);
        // The yard, athwartships, a touch shorter than the beam so it stays
        // inside the hull's silhouette, slung on the topmast's fore side.
        let yard = Vec3::new(
            0.0,
            rig.top - loa * YARD_UNDER_TRUCK,
            rig.mast_z + 0.010 * k,
        );
        let half = a.hull.half_beam * 0.86;
        let end = |side: f32| yard + Vec3::new(side * half, -loa * 0.004, 0.0);
        let spar = [
            (end(-1.0).to_array(), dim(loa * 0.0045)),
            (yard.to_array(), dim(loa * 0.0064)),
            (end(1.0).to_array(), dim(loa * 0.0045)),
        ];
        a.kids.push(Rig::spar(&spar, 8, a.c));
        // The square sail, bent to the yard and bellied ahead of the mast,
        // hanging to just over the gaff's throat: its head is let into the
        // yard, so the two are one.
        let drop = yard.y - rig.throat - loa * 0.04;
        a.kids.push(square(
            &a.p.main,
            yard,
            [half * 0.93, half * 0.97],
            drop,
            0.13,
        ));
        // Lifts to the truck, braces to the hounds and sheets from the clews
        // to the gaff's throat.
        let truck = Vec3::new(0.0, rig.top - 0.012 * k, rig.mast_z);
        let throat = Vec3::new(0.0, rig.throat + 0.030 * k, rig.mast_z);
        for side in [-1.0f32, 1.0] {
            let clew = yard + Vec3::new(side * half * 0.97, -drop, 0.0);
            a.work
                .line(stock::HEMP, &[truck, end(side)], 0.0045 * k)
                .line(stock::HEMP, &[clew, throat], 0.0045 * k)
                .line(stock::HEMP, &[end(side), clew], 0.0055 * k);
        }
        rig.pennant(a, topmast);
        main
    }
}
