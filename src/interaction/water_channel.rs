//! Hands every water the wakes that lie on it ([`super::wake`]), for its
//! shader to draw.
//!
//! [`crate::water::WaterPlaneIndex`], on every water of the world, says which
//! of [`crate::water::WaterSurfaces::planes`] it is; a trail and a ring know
//! the same number of the water they are on. A material that is written is
//! bound anew, so a water with nothing on it, now or a frame ago, is left
//! alone: a still pond costs nothing.

use bevy::prelude::*;

use crate::camera::WorldCamera;
use crate::terrain::WaterVolume;
use crate::water::{WAKE_PARTS_MAX, WakePart, WaterMaterial, WaterPlaneIndex};

use super::wake::Wakes;

/// Write each water's wakes into its uniforms, those nearest the eye first.
pub fn feed_water_wakes(
    wakes: Res<Wakes>,
    eyes: Query<&GlobalTransform, With<WorldCamera>>,
    waters: Query<(&WaterPlaneIndex, &MeshMaterial3d<WaterMaterial>), With<WaterVolume>>,
    mut materials: ResMut<Assets<WaterMaterial>>,
) {
    let eye = eyes
        .iter()
        .next()
        .map_or(Vec2::ZERO, |eye| eye.translation().xz());
    for (plane, material) in &waters {
        let (parts, around) = wakes.parts(plane.0, eye);
        let had = (materials.get(&material.0)).map_or(0, |m| m.extension.uniforms.wakes.count);
        if parts.is_empty() && had == 0 {
            continue;
        }
        let Some(mut material) = materials.get_mut(&material.0) else {
            continue;
        };
        let on_it = &mut material.extension.uniforms.wakes;
        on_it.parts = [WakePart::default(); WAKE_PARTS_MAX];
        for (slot, part) in on_it.parts.iter_mut().zip(&parts) {
            *slot = *part;
        }
        on_it.count = parts.len().min(WAKE_PARTS_MAX) as u32;
        on_it.around = around;
    }
}
