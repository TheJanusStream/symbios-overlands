//! The ground a seeded hamlet's houses stand on (#1797), read off the world's record: the seeder places them
//! (`overlands_worlds::room::hamlet`), the compile and the scatters keep to what is written.

use crate::entry::StreetKind;
use crate::pds::{InstanceVariant, Placement};
use crate::seeded::names::HAMLET;

/// How many of a seeded hamlet's houses the scatters keep off at the most
/// (#1797): a seeded world stands eight at the most.
const MAX_KEPT_HOUSES: usize = 32;

/// The furthest a hamlet's house is taken to reach (m, #1797): a detached
/// house on its broadest lot reaches 11 m.
const MAX_HOUSE_REACH: f32 = 40.0;

/// How far a detached house on a lot `frontage` by `depth` metres reaches
/// from its lot's middle, turned any way (m, #1797): half its lot's
/// diagonal with the steps and porch its front and back stand out
/// (`street::MAX_REACH_M`) - `StreetFit::reach_m`, by a square root rather
/// than `hypot` (#1132), as it decides where copies grow on every peer.
pub fn house_reach(frontage: f32, depth: f32) -> f32 {
    let depth = depth + 2.0 * crate::entry::MAX_REACH_M;
    (frontage * frontage + depth * depth).sqrt() / 2.0
}

/// The broadest a hamlet's house's lot is taken to be either way (m,
/// #1797): a detached house's broadest is 16 m.
const MAX_HAMLET_LOT: f32 = 64.0;

/// The lot a seeded hamlet's house of `variant` stands on, its frontage and
/// its depth (m, #1797): by its grammar values, its kind's own where it
/// names none.
pub fn hamlet_lot(variant: Option<&InstanceVariant>) -> (f32, f32) {
    let own = StreetKind::Detached.default_fit();
    let value = |name: &str, or: f32| {
        variant
            .and_then(|variant| variant.params.0.get(name))
            .map_or(or, |value| value.0)
            .clamp(0.0, MAX_HAMLET_LOT)
    };
    (
        value("Frontage", own.frontage_m()),
        value("Depth", own.depth_m()),
    )
}

/// The ground each house of a seeded hamlet stands on (#1797), as
/// `(x, z, radius)`: where its copy stands on the plan, and its reach by its
/// variant's lot ([`house_reach`], [`hamlet_lot`]) at its copy's size.
pub fn hamlet_grounds(record: &crate::pds::RoomRecord) -> Vec<(f32, f32, f32)> {
    record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            Placement::Instances {
                generator_ref,
                transform,
                variants,
                copies,
                ..
            } if generator_ref == HAMLET => Some((transform, variants, copies)),
            _ => None,
        })
        .flat_map(|(transform, variants, copies)| {
            let anchor = bevy::prelude::Transform::from(transform);
            copies.iter().map(move |copy| {
                let [x, _, z] = copy.position();
                let at = anchor.translation + anchor.rotation * bevy::math::Vec3::new(x, 0.0, z);
                let (frontage, depth) = hamlet_lot(variants.get(copy.variant as usize));
                let reach = house_reach(frontage, depth) * copy.scale();
                (at.x, at.z, reach.clamp(0.0, MAX_HOUSE_REACH))
            })
        })
        .take(MAX_KEPT_HOUSES)
        .collect()
}
