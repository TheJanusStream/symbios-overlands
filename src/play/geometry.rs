//! The play kit's detection geometry (#1988): where along one physics
//! step's path the local body's centre enters a zone's volume or a token's
//! pickup sphere.
//!
//! Detection is a segment test, not a point test and not an avian sensor:
//! a body at speed crosses a thin zone between two steps (an airplane at
//! 120 m/s moves about 1.9 m a step at 64 Hz, past a 0.25 m doorway or a
//! 2 m gate), so each step's whole path - from where the body stood after
//! the previous step to where it stands now - is tested against each
//! volume. The answer is the **entry parameter** `t` in `[0, 1]`: how far
//! along the step the body crossed in, `0` when it was already inside at
//! the step's start. The clock reads it for its sub-step precision, and a
//! step's several entries are taken in its order.
//!
//! Every function here is pure and works in the volume's own frame: the
//! caller maps the segment's two endpoints there first
//! ([`ZoneVolume::test`] does, through the inverse of the zone's affine
//! world transform). An affine map keeps the ratios along a line, so the
//! `t` found in the volume's frame is the `t` of the world segment - and a
//! node's scale, a rotation, even a mirror, scale, turn or mirror the volume
//! with it.

use bevy::math::{Affine3A, Vec3};

use crate::pds::ZoneShape;

/// Below this a direction component counts as zero: the segment runs
/// parallel to that slab (or does not move), and the slab is a plain
/// in-or-out test of the start point.
const PARALLEL_EPSILON: f32 = 1e-9;

/// Where the segment `a`-`b` first touches the axis-aligned box of
/// half extents `half` centred on the origin: the entry parameter in
/// `[0, 1]`, `0` when `a` is inside, or `None` when the segment misses the
/// box. The slab method: the segment's interval inside each pair of
/// parallel faces, intersected.
pub fn segment_box_entry(a: Vec3, b: Vec3, half: Vec3) -> Option<f32> {
    let d = b - a;
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    for axis in 0..3 {
        let (start, step, h) = (a[axis], d[axis], half[axis]);
        if step.abs() < PARALLEL_EPSILON {
            if start < -h || start > h {
                return None;
            }
            continue;
        }
        let t0 = (-h - start) / step;
        let t1 = (h - start) / step;
        let (near, far) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        enter = enter.max(near);
        leave = leave.min(far);
        if enter > leave {
            return None;
        }
    }
    Some(enter)
}

/// Where the segment `a`-`b` first touches the upright cylinder of
/// `radius` round the Y axis, from `-half_height` to `half_height`: the
/// entry parameter in `[0, 1]` (`0` when `a` is inside), or `None` on a
/// miss. The segment's interval inside the two caps' slab, intersected with
/// its interval inside the infinite cylinder (a quadratic in X and Z).
pub fn segment_cylinder_entry(a: Vec3, b: Vec3, radius: f32, half_height: f32) -> Option<f32> {
    let d = b - a;
    let mut enter = 0.0_f32;
    let mut leave = 1.0_f32;
    // The caps.
    if d.y.abs() < PARALLEL_EPSILON {
        if a.y < -half_height || a.y > half_height {
            return None;
        }
    } else {
        let t0 = (-half_height - a.y) / d.y;
        let t1 = (half_height - a.y) / d.y;
        let (near, far) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        enter = enter.max(near);
        leave = leave.min(far);
    }
    // The side, in the horizontal plane.
    let (near, far) = disc_interval(
        bevy::math::Vec2::new(a.x, a.z),
        bevy::math::Vec2::new(d.x, d.z),
        radius,
    )?;
    enter = enter.max(near);
    leave = leave.min(far);
    (enter <= leave).then_some(enter)
}

/// Where the segment `a`-`b` first touches the sphere of `radius` round
/// `centre`: the entry parameter in `[0, 1]` (`0` when `a` is inside), or
/// `None` on a miss.
pub fn segment_sphere_entry(a: Vec3, b: Vec3, centre: Vec3, radius: f32) -> Option<f32> {
    let start = a - centre;
    let d = b - a;
    let (near, far) = quadratic_interval(d.length_squared(), start.dot(d), start, radius)?;
    let enter = near.max(0.0);
    let leave = far.min(1.0);
    (enter <= leave).then_some(enter)
}

/// The interval of `t` (unclamped) over which `start + t * d` lies within
/// `radius` of the origin in the plane, or `None` when it never does. A
/// segment that does not move horizontally is in the disc for every `t`
/// or for none.
fn disc_interval(start: bevy::math::Vec2, d: bevy::math::Vec2, radius: f32) -> Option<(f32, f32)> {
    let a = d.length_squared();
    if a < PARALLEL_EPSILON {
        return (start.length_squared() <= radius * radius)
            .then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let half_b = start.dot(d);
    let c = start.length_squared() - radius * radius;
    let disc = half_b * half_b - a * c;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    Some(((-half_b - root) / a, (-half_b + root) / a))
}

/// [`disc_interval`]'s three-dimensional twin, for the sphere: `a` is
/// `|d|^2`, `half_b` is `start . d`.
fn quadratic_interval(a: f32, half_b: f32, start: Vec3, radius: f32) -> Option<(f32, f32)> {
    let c = start.length_squared() - radius * radius;
    if a < PARALLEL_EPSILON {
        return (c <= 0.0).then_some((f32::NEG_INFINITY, f32::INFINITY));
    }
    let disc = half_b * half_b - a * c;
    if disc < 0.0 {
        return None;
    }
    let root = disc.sqrt();
    Some(((-half_b - root) / a, (-half_b + root) / a))
}

/// A zone's volume in its node's own frame: the shape and the extent the
/// record gives it, standing on the node's origin - from `y = 0` up to its
/// height, centred across X and Z - so a zone placed on the ground stands
/// on it, and none of it is spent under the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneVolume {
    /// Box or upright cylinder. Only the two known shapes reach here: a
    /// zone of an `Unknown` shape is inert and never becomes a volume.
    pub shape: ZoneShape,
    /// Metres along the node's X, Y and Z: a box's width, height and depth,
    /// or a cylinder's diameter, height and diameter again.
    pub size: Vec3,
}

impl ZoneVolume {
    /// The volume's centre in its node's frame: half its height above the
    /// origin it stands on.
    pub fn centre_local(&self) -> Vec3 {
        Vec3::new(0.0, self.size.y * 0.5, 0.0)
    }

    /// Whether `local` (a point in the node's frame) is inside the volume,
    /// its surface included.
    pub fn contains_local(&self, local: Vec3) -> bool {
        let half = self.size * 0.5;
        let local = local - self.centre_local();
        match self.shape {
            ZoneShape::Cylinder => {
                local.y.abs() <= half.y && local.x * local.x + local.z * local.z <= half.x * half.x
            }
            _ => local.abs().cmple(half).all(),
        }
    }

    /// Where the segment `a`-`b` (in the node's frame) first touches the
    /// volume: see [`segment_box_entry`] and [`segment_cylinder_entry`].
    pub fn entry_local(&self, a: Vec3, b: Vec3) -> Option<f32> {
        let half = self.size * 0.5;
        let (a, b) = (a - self.centre_local(), b - self.centre_local());
        match self.shape {
            ZoneShape::Cylinder => segment_cylinder_entry(a, b, half.x, half.y),
            _ => segment_box_entry(a, b, half),
        }
    }

    /// One step's test against the volume placed in the world by
    /// `world_from_node` (the zone's affine `GlobalTransform`): the entry
    /// parameter of the world segment `a`-`b`, and whether `b` - where the
    /// body ends the step - is inside. `None` for a transform with no
    /// inverse (a node scaled to nothing has no volume to enter).
    pub fn test(
        &self,
        world_from_node: &Affine3A,
        a: Vec3,
        b: Vec3,
    ) -> Option<(Option<f32>, bool)> {
        let node_from_world = world_from_node.inverse();
        if !node_from_world.is_finite() {
            return None;
        }
        let (la, lb) = (
            node_from_world.transform_point3(a),
            node_from_world.transform_point3(b),
        );
        Some((self.entry_local(la, lb), self.contains_local(lb)))
    }

    /// Whether the world point `at` is inside the volume placed by
    /// `world_from_node`: how an inside-state is seeded without an entry.
    pub fn contains(&self, world_from_node: &Affine3A, at: Vec3) -> bool {
        let node_from_world = world_from_node.inverse();
        node_from_world.is_finite() && self.contains_local(node_from_world.transform_point3(at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Quat;

    const EPS: f32 = 1e-5;

    fn close(got: Option<f32>, want: f32) -> bool {
        got.is_some_and(|t| (t - want).abs() < EPS)
    }

    #[test]
    fn a_segment_into_a_box_enters_where_it_crosses_the_face() {
        // From x = -3 to x = 1 through a box 2 m wide: in at x = -1, half
        // way along.
        let half = Vec3::splat(1.0);
        let t = segment_box_entry(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), half);
        assert!(close(t, 0.5), "{t:?}");
    }

    #[test]
    fn a_segment_starting_inside_enters_at_zero() {
        let half = Vec3::splat(1.0);
        assert!(close(
            segment_box_entry(Vec3::ZERO, Vec3::X * 5.0, half),
            0.0
        ));
        assert!(close(
            segment_cylinder_entry(Vec3::ZERO, Vec3::X * 5.0, 1.0, 1.0),
            0.0
        ));
        assert!(close(
            segment_sphere_entry(Vec3::ZERO, Vec3::X * 5.0, Vec3::ZERO, 1.0),
            0.0
        ));
    }

    /// The case point tests and sensors miss: a fast body crosses a thin
    /// zone wholly between two steps, neither end inside.
    #[test]
    fn a_segment_passing_through_within_one_step_enters() {
        // A 0.25 m deep doorway, crossed by a 1.9 m step.
        let half = Vec3::new(3.0, 2.0, 0.125);
        let (a, b) = (Vec3::new(0.0, 0.0, -0.9), Vec3::new(0.0, 0.0, 1.0));
        let t = segment_box_entry(a, b, half);
        assert!(close(t, (0.9 - 0.125) / 1.9), "{t:?}");
        let volume = ZoneVolume {
            shape: ZoneShape::Box,
            size: half * 2.0,
        };
        assert!(!volume.contains_local(a) && !volume.contains_local(b));
        // A thin cylinder and a token's sphere, crossed the same way.
        assert!(
            segment_cylinder_entry(
                Vec3::new(-2.0, 0.0, 0.0),
                Vec3::new(2.0, 0.0, 0.0),
                0.5,
                1.0
            )
            .is_some()
        );
        assert!(
            segment_sphere_entry(
                Vec3::new(-2.0, 0.0, 0.0),
                Vec3::new(2.0, 0.0, 0.0),
                Vec3::ZERO,
                0.5
            )
            .is_some()
        );
    }

    #[test]
    fn segments_that_miss_do_not_enter() {
        let half = Vec3::splat(1.0);
        // Beside the box, parallel to it.
        assert_eq!(
            segment_box_entry(Vec3::new(-3.0, 1.5, 0.0), Vec3::new(3.0, 1.5, 0.0), half),
            None
        );
        // Short of it.
        assert_eq!(
            segment_box_entry(Vec3::new(-3.0, 0.0, 0.0), Vec3::new(-1.5, 0.0, 0.0), half),
            None
        );
        // Past the box's corner diagonally.
        assert_eq!(
            segment_box_entry(Vec3::new(0.0, 2.5, 0.0), Vec3::new(2.5, 0.0, 0.0), half),
            None
        );
        // A cylinder's corner region: inside its bounding box, outside it.
        assert_eq!(
            segment_cylinder_entry(
                Vec3::new(0.95, 0.0, 0.95),
                Vec3::new(0.9, 0.0, 0.9),
                1.0,
                1.0
            ),
            None
        );
        // Over its top.
        assert_eq!(
            segment_cylinder_entry(
                Vec3::new(-2.0, 1.2, 0.0),
                Vec3::new(2.0, 1.2, 0.0),
                1.0,
                1.0
            ),
            None
        );
        // Past a sphere.
        assert_eq!(
            segment_sphere_entry(
                Vec3::new(-2.0, 1.1, 0.0),
                Vec3::new(2.0, 1.1, 0.0),
                Vec3::ZERO,
                1.0
            ),
            None
        );
        // Standing still outside.
        assert_eq!(segment_box_entry(Vec3::X * 2.0, Vec3::X * 2.0, half), None);
        assert_eq!(
            segment_sphere_entry(Vec3::X * 2.0, Vec3::X * 2.0, Vec3::ZERO, 1.0),
            None
        );
    }

    #[test]
    fn a_segment_enters_a_cylinder_through_its_side_and_its_cap() {
        // Through the side: from x = -3 to x = 1, radius 1, in at x = -1.
        let t = segment_cylinder_entry(
            Vec3::new(-3.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            1.0,
            2.0,
        );
        assert!(close(t, 0.5), "{t:?}");
        // Down through the top cap: from y = 4 to y = 0, half height 2.
        let t =
            segment_cylinder_entry(Vec3::new(0.3, 4.0, 0.0), Vec3::new(0.3, 0.0, 0.0), 1.0, 2.0);
        assert!(close(t, 0.5), "{t:?}");
    }

    #[test]
    fn a_segment_enters_a_sphere_where_it_reaches_the_radius() {
        let t = segment_sphere_entry(
            Vec3::new(10.0, 5.0, 0.0),
            Vec3::new(10.0, 1.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            2.0,
        );
        // From 5 m above to 1 m above the centre: in at 2 m, 3/4 along.
        assert!(close(t, 0.75), "{t:?}");
    }

    /// A zone placed turned and scaled: the volume turns and scales with
    /// its node, and the world segment's `t` is the local one.
    #[test]
    fn a_turned_and_scaled_zone_is_entered_in_its_own_frame() {
        let volume = ZoneVolume {
            shape: ZoneShape::Box,
            // 6 wide (X), 4 tall, 2 deep (Z).
            size: Vec3::new(6.0, 4.0, 2.0),
        };
        // Turned 90 degrees about Y (its depth now runs along world X) and
        // scaled twice: 4 m deep along world X, 12 m wide along world Z.
        let world = Affine3A::from_scale_rotation_translation(
            Vec3::splat(2.0),
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            Vec3::new(100.0, 0.0, 0.0),
        );
        // Along world X from 90 to 110: in at x = 98, 0.4 along.
        let (t, inside) = volume
            .test(
                &world,
                Vec3::new(90.0, 1.0, 0.0),
                Vec3::new(110.0, 1.0, 0.0),
            )
            .expect("an invertible transform");
        assert!(close(t, 0.4), "{t:?}");
        assert!(!inside, "it ends past the zone");
        // 5 m along world Z from its centre is inside a 12 m wide zone,
        // though outside the unscaled one.
        assert!(volume.contains(&world, Vec3::new(100.0, 1.0, 5.0)));
        assert!(!volume.contains(&world, Vec3::new(100.0, 1.0, 7.0)));
        // It stands on its origin: 8 m tall (scaled), none of it below.
        assert!(volume.contains(&world, Vec3::new(100.0, 7.5, 0.0)));
        assert!(!volume.contains(&world, Vec3::new(100.0, -0.5, 0.0)));
        // Along world Z at x = 103, past its 4 m depth: beside the zone.
        let (t, _) = volume
            .test(
                &world,
                Vec3::new(103.0, 1.0, -20.0),
                Vec3::new(103.0, 1.0, 20.0),
            )
            .expect("an invertible transform");
        assert_eq!(t, None);
    }

    /// The mirrored case (memory: test it): a node scaled by -1 along X is
    /// the same volume, entered at the same place.
    #[test]
    fn a_mirrored_zone_is_entered_where_the_unmirrored_one_is() {
        for shape in [ZoneShape::Box, ZoneShape::Cylinder] {
            let volume = ZoneVolume {
                shape,
                size: Vec3::new(4.0, 2.0, 4.0),
            };
            let turned = Quat::from_rotation_y(0.7);
            let plain = Affine3A::from_scale_rotation_translation(
                Vec3::ONE,
                turned,
                Vec3::new(5.0, 1.0, -3.0),
            );
            let mirrored = Affine3A::from_scale_rotation_translation(
                Vec3::new(-1.0, 1.0, 1.0),
                turned,
                Vec3::new(5.0, 1.0, -3.0),
            );
            let (a, b) = (Vec3::new(-5.0, 2.2, -3.0), Vec3::new(15.0, 1.8, -3.0));
            let p = volume.test(&plain, a, b).expect("invertible");
            let m = volume.test(&mirrored, a, b).expect("invertible");
            assert!(p.0.is_some(), "{shape:?}: the plain zone is crossed");
            assert!(
                (p.0.unwrap() - m.0.expect("the mirrored zone is crossed")).abs() < EPS,
                "{shape:?}: {p:?} against {m:?}"
            );
            assert_eq!(p.1, m.1);
        }
    }

    /// A rotated cylinder stays upright in its node's frame: tipped on its
    /// side by its node, its axis runs along the world's X - from its
    /// origin towards -X, where the turn takes the node's up.
    #[test]
    fn a_tipped_cylinder_turns_its_axis_with_its_node() {
        let volume = ZoneVolume {
            shape: ZoneShape::Cylinder,
            size: Vec3::new(2.0, 10.0, 2.0),
        };
        let tipped = Affine3A::from_rotation_z(std::f32::consts::FRAC_PI_2);
        // 4 m along world -X is inside the 10 m long axis; 4 m along +X is
        // behind the origin it stands on.
        assert!(volume.contains(&tipped, Vec3::new(-4.0, 0.0, 0.0)));
        assert!(!volume.contains(&tipped, Vec3::new(4.0, 0.0, 0.0)));
        // 4 m up is outside its 1 m radius.
        assert!(!volume.contains(&tipped, Vec3::new(0.0, 4.0, 0.0)));
    }

    #[test]
    fn a_zone_scaled_to_nothing_has_no_volume() {
        let volume = ZoneVolume {
            shape: ZoneShape::Box,
            size: Vec3::ONE,
        };
        let flat = Affine3A::from_scale(Vec3::new(1.0, 0.0, 1.0));
        assert_eq!(volume.test(&flat, Vec3::NEG_X, Vec3::X), None);
        assert!(!volume.contains(&flat, Vec3::ZERO));
    }
}
