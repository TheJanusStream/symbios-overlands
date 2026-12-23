//! The land the road runs through (#972): red dust in the lee of everything
//! that stands, and what grows in it. The plants are the frontier's own
//! (`wild_west/desert.rs`), for it is the same desert.

use crate::catalogue::items::util::{blob_ellipsoid, blob_group, carried, id_quat, prim, quat_y};
use crate::catalogue::items::wild_west;
use crate::pds::Generator;

use super::coats::Coat;

pub(super) use crate::catalogue::items::wild_west::desert::{agave, prickly_pear, saguaro, tuft};

/// The pink of a cactus in flower.
pub(super) const BLOOM: wild_west::coats::Coat = wild_west::coats::Coat::Pink;

/// Dust the wind has laid in a low drift, `half` its half width and depth and
/// its height, turned by `turn`; its edge runs out into the ground.
pub(super) fn drift([wide, high, deep]: [f32; 3], at: [f32; 3], turn: f32) -> Generator {
    // One long hump and three that lap over its edge.
    let hump = |x: f32, z: f32, share: [f32; 3]| {
        let half = [wide * share[0], high * share[1], deep * share[2]];
        blob_ellipsoid([wide * x, 0.0, deep * z], half, 0.10)
    };
    let humps = vec![
        hump(0.0, 0.0, [0.86, 1.0, 0.82]),
        hump(-0.52, 0.36, [0.46, 0.72, 0.60]),
        hump(0.55, -0.30, [0.45, 0.60, 0.66]),
        hump(0.30, 0.48, [0.36, 0.46, 0.44]),
    ];
    prim(
        blob_group(humps, 26, Coat::DustFlat.into()),
        at,
        quat_y(turn),
    )
}

/// `parts`, grown at the origin, moved to `at`.
pub(super) fn set_down(parts: Vec<Generator>, at: [f32; 3]) -> Vec<Generator> {
    carried(parts, at, id_quat(), 1.0)
}
