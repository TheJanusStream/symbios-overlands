//! Where a room's record puts its water: what can be read of it before there
//! is any ground.

use bevy::prelude::Transform;

use super::RoomRecord;
use crate::pds::GeneratorKind;

/// A room's terrain water layers (see `water::bodies`): the Water children
/// of its Terrain generators, each as the transform its plane is drawn
/// with - its height the level, its place the point - the terrain standing
/// at the origin, as `room_water_level` reads them. In the order of the
/// generators' names and of the children, so every peer lists them alike.
pub fn terrain_layers(record: &RoomRecord) -> Vec<Transform> {
    let mut terrains: Vec<_> = record
        .generators
        .iter()
        .filter(|(_, g)| matches!(g.kind, GeneratorKind::Terrain(_)))
        .collect();
    terrains.sort_by(|a, b| a.0.cmp(b.0));
    terrains
        .into_iter()
        .flat_map(|(_, g)| g.children.iter())
        .filter(|c| matches!(c.kind, GeneratorKind::Water { .. }))
        .map(|c| Transform::from(&c.transform))
        .collect()
}

/// The lowest of `layers`' levels: the sea's, where there is water at all.
pub fn sea_level(layers: &[Transform]) -> Option<f32> {
    layers
        .iter()
        .map(|t| t.translation.y)
        .fold(None, |low: Option<f32>, y| {
            Some(low.map_or(y, |l| l.min(y)))
        })
}

/// The room's sea level: the lowest Water child under any Terrain-rooted
/// generator (the canonical homeworld layout puts the room's water plane
/// there, and a higher one is a lake, #1760), or `None` for dry rooms.
/// Water world Y is the child's translation because the terrain anchor
/// sits at the origin unsnapped.
pub(crate) fn room_water_level(record: &RoomRecord) -> Option<f32> {
    sea_level(&terrain_layers(record))
}
