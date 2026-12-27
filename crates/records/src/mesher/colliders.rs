//! Convex-hull collider fallback for tortured / cut meshes whose analytical
//! shape would diverge from the visible geometry. (The per-variant analytical
//! colliders live on each [`super::shapes::PrimitiveShape`] impl.)

use avian3d::prelude::*;
use bevy::prelude::*;

/// The hull of a shape's `points`, or `None` where they span no solid.
pub(super) fn convex_hull(points: &[Vec3]) -> Option<Collider> {
    (points.len() >= 4)
        .then(|| Collider::convex_hull(points))
        .flatten()
}
