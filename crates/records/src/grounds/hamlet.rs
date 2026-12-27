//! The ground a seeded world's houses stand on - a hamlet's (#1797), a
//! town's (#2117) - read off the world's record: the seeder places them,
//! the compile and the scatters keep to what is written.

use bevy::math::{Vec2, Vec3};

use crate::entry::{StreetKind, waterside};
use crate::pds::{InstanceVariant, Placement};
use crate::seeded::names::{HAMLET, QUAY, is_house_set};

/// How many of a seeded world's houses the scatters keep off at the most
/// (#1797): its largest towns stand under a hundred (#2117).
const MAX_KEPT_HOUSES: usize = 128;

/// How many of an older world's hamlet: what grows round the houses past
/// these, which its owner copied, stays.
const MAX_KEPT_OF_A_HAMLET: usize = 32;

/// The furthest a house is taken to reach (m, #1797): a detached house on
/// its broadest lot reaches 11 m, a hall 30 m.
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
            } if is_house_set(generator_ref) => {
                let most = match generator_ref == HAMLET {
                    true => MAX_KEPT_OF_A_HAMLET,
                    false => MAX_KEPT_HOUSES,
                };
                Some((transform, variants, copies, most))
            }
            _ => None,
        })
        .flat_map(|(transform, variants, copies, most)| {
            let anchor = bevy::prelude::Transform::from(transform);
            copies.iter().take(most).map(move |copy| {
                let [x, _, z] = copy.position();
                let at = anchor.translation + anchor.rotation * Vec3::new(x, 0.0, z);
                let (frontage, depth) = hamlet_lot(variants.get(copy.variant as usize));
                let reach = house_reach(frontage, depth) * copy.scale();
                (at.x, at.z, reach.clamp(0.0, MAX_HOUSE_REACH))
            })
        })
        .take(MAX_KEPT_HOUSES)
        .collect()
}

/// How many lengths of quay the scatters keep off at the most (#2117): the
/// longest a seeded town builds has some forty.
const MAX_KEPT_QUAYS: usize = 96;

/// The stones of each length of a seeded town's quay (#2117): the middle, the
/// unit direction along the wall, and half their length and half their depth.
/// A length's front looks out over the water, its face
/// [`QUAY_STANDS`](waterside::QUAY_STANDS) before its origin.
pub fn quay_grounds(record: &crate::pds::RoomRecord) -> Vec<(Vec2, Vec2, [f32; 2])> {
    let half = [waterside::QUAY * 0.5, waterside::QUAY_STANDS * 0.5];
    record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            Placement::Instances {
                generator_ref,
                transform,
                copies,
                ..
            } if generator_ref == QUAY => Some((transform, copies)),
            _ => None,
        })
        .flat_map(|(transform, copies)| {
            let anchor = bevy::prelude::Transform::from(transform);
            copies.iter().map(move |copy| {
                // libm (#1132): it decides where copies grow, on every peer.
                let turn = -(copy.yaw_ddeg as f32 / 10.0).to_radians();
                let (sin, cos) = (libm::sinf(turn), libm::cosf(turn));
                let [x, _, z] = copy.position();
                let size = copy.scale();
                let back = waterside::QUAY_STANDS * 0.5 * size;
                let middle = Vec3::new(x - sin * back, 0.0, z - cos * back);
                let at = anchor.translation + anchor.rotation * middle;
                let along = anchor.rotation * Vec3::new(cos, 0.0, -sin);
                let flat = Vec2::new(along.x, along.z).normalize_or(Vec2::X);
                (Vec2::new(at.x, at.z), flat, half.map(|half| half * size))
            })
        })
        .take(MAX_KEPT_QUAYS)
        .collect()
}
