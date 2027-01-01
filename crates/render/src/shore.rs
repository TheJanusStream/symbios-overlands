//! `--focus shore`: the beach nearest the landing, where a picture of a
//! world's water is taken from.

use crate::terrain::FinishedHeightMap;
use bevy::prelude::*;

use crate::pds::RoomRecord;

/// How far from the landing a beach is looked for (m).
const REACH: f32 = 900.0;
/// From one ring of the search to the next (m).
const RING: f32 = 3.0;
/// How gently the ground must go into the water to be a beach.
const SLOPE: std::ops::RangeInclusive<f32> = 0.02..=0.4;
/// How far out there must be water still (m), and how deep it must be (m).
const OUT: (f32, f32) = (40.0, 1.5);

/// A place at the waterline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shore {
    /// On the still water's edge.
    pub(super) at: Vec3,
    /// The way out to sea, level, of length one.
    pub(super) seaward: Vec3,
}

/// The beach nearest `record`'s landing over `ground`; `None` where the world
/// has no sea, or nowhere goes gently into it.
pub(super) fn nearest(record: &RoomRecord, ground: &FinishedHeightMap) -> Option<Shore> {
    let sea = crate::pds::room::water::room_water_level(record)?;
    let from = record
        .default_landing
        .map_or(Vec2::ZERO, |landing| Vec2::from(landing.pos.0));
    nearest_to(from, sea, |at| ground.world_height_at(at.x, at.y))
}

fn nearest_to(from: Vec2, sea: f32, ground: impl Fn(Vec2) -> f32) -> Option<Shore> {
    let rings = (REACH / RING) as u32;
    (1..=rings).find_map(|ring| {
        let r = ring as f32 * RING;
        let spokes = (r * std::f32::consts::TAU / RING).ceil().min(360.0) as u32;
        (0..spokes).find_map(|spoke| {
            let turn = std::f32::consts::TAU * spoke as f32 / spokes as f32;
            let at = from + Vec2::from_angle(turn) * r;
            beach_at(at, sea, &ground)
        })
    })
}

/// The shore at `at`, if the ground there is a beach at the waterline.
fn beach_at(at: Vec2, sea: f32, ground: &impl Fn(Vec2) -> f32) -> Option<Shore> {
    let over = ground(at) - sea;
    if !(0.0..0.6).contains(&over) {
        return None;
    }
    let e = 3.0;
    let fall = Vec2::new(
        ground(at - Vec2::X * e) - ground(at + Vec2::X * e),
        ground(at - Vec2::Y * e) - ground(at + Vec2::Y * e),
    ) / (2.0 * e);
    let slope = fall.length();
    if !SLOPE.contains(&slope) {
        return None;
    }
    let out = fall / slope;
    let deep = |m: f32| sea - ground(at + out * m);
    let is_open = deep(OUT.0) > OUT.1 && deep(OUT.0 * 2.0) > OUT.1 && deep(-12.0) < -0.3;
    is_open.then(|| {
        let edge = at + out * (over / slope);
        Shore {
            at: Vec3::new(edge.x, sea, edge.y),
            seaward: Vec3::new(out.x, 0.0, out.y),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_beach_lies_on_the_waterline_and_looks_out_to_sea() {
        // A slope of 0.1 that goes down eastward and meets the water at x = 50.
        let shore = nearest_to(Vec2::ZERO, 5.0, |at| 10.0 - 0.1 * at.x).expect("a beach");
        assert!((shore.at.x - 50.0).abs() < 0.01, "{shore:?}");
        assert!((shore.seaward - Vec3::X).length() < 1e-3, "{shore:?}");
    }

    #[test]
    fn a_wall_into_the_water_is_no_beach() {
        assert_eq!(nearest_to(Vec2::ZERO, 5.0, |at| 10.0 - 2.0 * at.x), None);
    }
}
