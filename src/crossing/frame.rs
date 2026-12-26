//! Where an opening stands, when a body has gone into it, and where on the
//! far side that body comes out. Geometry alone: no world, no records.
//!
//! An opening's own frame has its origin on the middle of its floor, X along
//! its width, Y up from its floor and its **front at -Z**. One goes in from
//! the front, toward +Z, and comes out of the far one's front, toward its -Z:
//! so the way from one frame into the other is a half turn about Y.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec2, Vec3};
use bevy::prelude::GlobalTransform;

/// Shallower than this (m) an opening is a line to cross, not a space.
const LINE_M: f32 = 0.05;

/// How far under an opening's floor (m) a body's middle still counts as in
/// it: an opening stood a little too high over uneven ground.
const UNDER_FLOOR_M: f32 = 0.25;

/// How far out of an opening (m) a body has to have come before that opening
/// takes it in again.
const LEFT_BY_M: f32 = 0.3;

/// The least height of a frame's up for it to count as standing (the cosine
/// of about 37 degrees): a steep ramp stands, a hole in the ground lies.
const STANDS_Y: f32 = 0.8;

/// An opening where it stands in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// The middle of its floor.
    pub floor: Vec3,
    pub turn: Quat,
    /// Its width, height and depth (m), as drawn.
    pub size: Vec3,
}

impl Frame {
    /// The frame of an opening of `size` whose node stands at `at` - turned,
    /// tilted, scaled and nested as it may be: the axes are squared up and
    /// the lengths go into the size. `None` for one flattened to nothing.
    pub fn of(at: &GlobalTransform, size: Vec3) -> Option<Self> {
        let axes = at.affine().matrix3;
        let (x, y, z) = (
            Vec3::from(axes.x_axis),
            Vec3::from(axes.y_axis),
            Vec3::from(axes.z_axis),
        );
        let up = y.try_normalize()?;
        let back = (z - up * z.dot(up)).try_normalize()?;
        let right = up.cross(back);
        let frame = Self {
            floor: at.translation(),
            turn: Quat::from_mat3(&bevy::math::Mat3::from_cols(right, up, back)).normalize(),
            size: size * Vec3::new(x.length(), y.length(), z.length()),
        };
        (frame.floor.is_finite() && frame.turn.is_finite() && frame.size.min_element() >= 0.0)
            .then_some(frame)
            .filter(|frame| frame.size.x > 0.01 && frame.size.y > 0.01)
    }

    /// Whether it is a space one is in, rather than a line one crosses.
    pub fn is_space(&self) -> bool {
        self.size.z > LINE_M
    }

    /// Whether it stands on its floor, rather than lying as a hole does.
    pub fn stands(&self) -> bool {
        (self.turn * Vec3::Y).y >= STANDS_Y
    }

    /// The way out of its front.
    pub fn out(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }

    pub fn to_local(&self, point: Vec3) -> Vec3 {
        self.turn.inverse() * (point - self.floor)
    }

    pub fn to_world(&self, local: Vec3) -> Vec3 {
        self.floor + self.turn * local
    }

    /// The yaw its front faces, 0 being -Z and a positive turn to the left. A
    /// hole that lies has the yaw of the edge its height runs toward, which
    /// is as good as any and always the same one.
    fn yaw(&self) -> f32 {
        let level = |way: Vec3| (Vec2::new(way.x, way.z).length() > 0.2).then_some(way);
        let way = level(self.out())
            .or_else(|| level(self.turn * Vec3::Y))
            .unwrap_or(Vec3::NEG_Z);
        (-way.x).atan2(-way.z)
    }

    /// The box a space fills: its middle over the floor and its half sides,
    /// grown by `by` on every side.
    fn half(&self, by: f32) -> Vec3 {
        let deep = if self.is_space() { self.size.z } else { 0.0 };
        Vec3::new(self.size.x, self.size.y, deep) * 0.5 + Vec3::splat(by)
    }

    /// The middle and the half sides, in the frame's own axes, of the space a
    /// body's middle is in: a little under its floor as well.
    fn space(&self) -> (Vec3, Vec3) {
        (
            Vec3::Y * (self.size.y - UNDER_FLOOR_M) * 0.5,
            self.half(0.0) + Vec3::Y * UNDER_FLOOR_M * 0.5,
        )
    }

    /// Whether a body whose middle is at `point` is in this space. Nobody is
    /// in a line.
    pub fn within(&self, point: Vec3) -> bool {
        let (middle, half) = self.space();
        self.is_space() && (self.to_local(point) - middle).abs().cmple(half).all()
    }

    /// How far along the step from `last` to `now` (0 to 1) a body's middle
    /// went in, if it did: over the line from the front, between the sides
    /// and under the top; or from outside into the space, from anywhere.
    pub fn entered(&self, last: Vec3, now: Vec3) -> Option<f32> {
        let (a, b) = (self.to_local(last), self.to_local(now));
        if self.is_space() {
            if self.within(last) {
                return None;
            }
            let (middle, half) = self.space();
            return crate::play::geometry::segment_box_entry(a - middle, b - middle, half);
        }
        if a.z >= 0.0 || b.z < 0.0 {
            return None;
        }
        let along = a.z / (a.z - b.z);
        let at = a.lerp(b, along);
        (at.x.abs() <= self.size.x * 0.5 && (-UNDER_FLOOR_M..=self.size.y).contains(&at.y))
            .then_some(along)
    }

    /// Whether a body that came out here with its middle at `point` has left
    /// it: a step before the line, or beside it, or out of the space.
    ///
    /// Out of one that lies one comes flying, and falls back towards it: that
    /// has let go of whoever is no longer over it.
    pub fn left(&self, point: Vec3) -> bool {
        let local = self.to_local(point);
        if !self.stands() && !self.is_space() {
            let off = (local - Vec3::Y * self.size.y * 0.5).abs() - self.half(LEFT_BY_M);
            return off.x > 0.0 || off.y > 0.0;
        }
        let middle = Vec3::Y * self.size.y * 0.5;
        let beside = !(local - middle)
            .abs()
            .cmple(self.half(LEFT_BY_M) + Vec3::Z * f32::from(!self.is_space()))
            .all();
        beside || (!self.is_space() && local.z < -LEFT_BY_M)
    }

    /// The point of the opening that is nearest to `point`.
    pub fn nearest(&self, point: Vec3) -> Vec3 {
        let (middle, half) = (Vec3::Y * self.size.y * 0.5, self.half(0.0));
        self.to_world((self.to_local(point) - middle).clamp(-half, half) + middle)
    }

    /// How far `point` is from the opening (m), 0 in it.
    pub fn distance(&self, point: Vec3) -> f32 {
        self.nearest(point).distance(point)
    }

    /// A space, turned in quarters so that the side `point` is at is its
    /// front: whoever stepped in there came in from the front.
    pub(super) fn faced(self, point: Vec3) -> Self {
        let local = self.to_local(point) / self.half(0.0).max(Vec3::splat(0.01));
        let (quarters, across) = if local.x.abs() > local.z.abs() {
            (if local.x > 0.0 { -0.5 } else { 0.5 }, true)
        } else {
            (if local.z > 0.0 { 1.0 } else { 0.0 }, false)
        };
        let Vec3 { x, y, z } = self.size;
        Self {
            turn: self.turn * Quat::from_rotation_y(quarters * PI),
            size: if across {
                Vec3::new(z, y, x)
            } else {
                self.size
            },
            ..self
        }
    }

    /// Whether a body `reach` metres round its middle at `point` is in the way
    /// of a pane that fills this opening.
    pub fn holds(&self, point: Vec3, reach: f32) -> bool {
        let middle = Vec3::Y * self.size.y * 0.5;
        (self.to_local(point) - middle)
            .abs()
            .cmple(self.half(reach))
            .all()
    }
}

/// What the crossing needs to know of a body: how far it reaches from its
/// middle to each side, along its own axes - half its width, half its length
/// - and from its middle to its feet and its top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub side: f32,
    pub ahead: f32,
    pub feet: f32,
    pub top: f32,
}

/// The way out of one opening for whoever went into the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub from: Frame,
    pub to: Frame,
}

/// The least that two sizes may differ (m) and still be the same size: under
/// it nothing is shared out and a crossing is exact.
const SAME_M: f32 = 0.01;

impl Way {
    /// The way of a body that went into `from` with its middle at `point`.
    ///
    /// A space has no front to whoever steps into it, and a line has: so into
    /// a line one comes out of its front from whichever side one stepped in.
    pub fn of(from: Frame, to: Frame, point: Vec3) -> Self {
        let from = if from.is_space() && !to.is_space() {
            from.faced(point)
        } else {
            from
        };
        Self { from, to }
    }

    /// Whether both ends stand: then the way between them turns a body about
    /// Y alone, and up stays up.
    pub fn level(&self) -> bool {
        self.from.stands() && self.to.stands()
    }

    /// How far a body turns about Y on the way (radians, in -PI to PI): the
    /// view turns by the same, so nothing on the screen does.
    pub fn yaw(&self) -> f32 {
        let turn = self.to.yaw() - self.from.yaw() + PI;
        (turn + PI).rem_euclid(2.0 * PI) - PI
    }

    /// The way's own turn, tilt and all.
    pub fn whole_turn(&self) -> Quat {
        self.to.turn * Quat::from_rotation_y(PI) * self.from.turn.inverse()
    }

    /// What a speed becomes: turned with the body between two openings that
    /// stand - a slope under the far one is the ground's to deal with - and
    /// along the way itself where one of them lies.
    pub fn velocity(&self, velocity: Vec3) -> Vec3 {
        if self.level() {
            Quat::from_rotation_y(self.yaw()) * velocity
        } else {
            self.whole_turn() * velocity
        }
    }

    /// Where a body whose middle is at `point` comes out, before the ground
    /// there is asked.
    ///
    /// Between two openings of one size exactly where it went in. Between
    /// unlike ones its place across is taken in shares of the width; its
    /// height over the floor is kept where the far one is as high, and shared
    /// where it is lower - never stretched, or a hop would end in a fall. And
    /// it is kept within the sides by its own width.
    pub fn point(&self, point: Vec3, body: Reach) -> Vec3 {
        let (from, to) = (&self.from, &self.to);
        let local = from.to_local(point);
        let share = |from: f32, to: f32| {
            if (from - to).abs() < SAME_M {
                1.0
            } else {
                to / from
            }
        };
        let room = (to.size.x * 0.5 - body.side).max(0.0);
        let x = (-local.x * share(from.size.x, to.size.x)).clamp(-room, room);
        let lower = share(from.size.y, to.size.y).min(1.0);
        let y = if self.level() {
            let over = (local.y - body.feet) * lower;
            let highest = (to.size.y - body.top - body.feet).max(0.0);
            body.feet + over.clamp(-UNDER_FLOOR_M, highest)
        } else {
            local.y * lower
        };
        let z = match (from.is_space(), to.is_space()) {
            (false, false) => -local.z,
            // Over a line into a space: in its middle.
            (false, true) => -local.z.min(to.size.z * 0.5),
            (true, false) => 0.0,
            (true, true) => {
                let deep = (to.size.z * 0.5 - body.ahead).max(0.0);
                (-local.z * to.size.z / from.size.z).clamp(-deep, deep)
            }
        };
        // Out of a hole that lies, clear of its edge at once.
        let z = if to.stands() { z } else { z.min(-body.feet) };
        to.to_world(Vec3::new(x, y, z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Transform;

    const BODY: Reach = Reach {
        side: 0.35,
        ahead: 0.35,
        feet: 0.9,
        top: 0.9,
    };

    fn at(x: f32, z: f32, yaw: f32, size: Vec3) -> Frame {
        let transform = Transform::from_xyz(x, 0.0, z).with_rotation(Quat::from_rotation_y(yaw));
        Frame::of(&GlobalTransform::from(transform), size).expect("it stands")
    }

    fn door(x: f32, z: f32, yaw: f32) -> Frame {
        at(x, z, yaw, Vec3::new(3.0, 3.0, 0.0))
    }

    fn near(a: Vec3, b: Vec3) {
        assert!(a.distance(b) < 1e-3, "{a} is not {b}");
    }

    /// The body's middle over the line, from the front alone, between the
    /// sides: not a touch, and not from behind.
    #[test]
    fn one_goes_in_from_the_front_with_ones_middle() {
        // Front at -Z: whoever goes in walks toward +Z.
        let door = door(0.0, 0.0, 0.0);
        let step = |x: f32, y: f32, z0: f32, z1: f32| {
            door.entered(Vec3::new(x, y, z0), Vec3::new(x, y, z1))
        };
        assert_eq!(step(0.0, 0.9, -0.1, 0.1), Some(0.5));
        assert_eq!(step(0.0, 0.9, -0.3, -0.05), None, "a touch is not it");
        assert_eq!(step(0.0, 0.9, 0.1, -0.1), None, "from behind");
        assert_eq!(step(1.6, 0.9, -0.1, 0.1), None, "beside it");
        assert_eq!(step(0.0, 3.2, -0.1, 0.1), None, "over it");
        assert_eq!(step(0.0, -0.1, -0.1, 0.1), Some(0.5), "a high threshold");
        // However fast: a step of 5 m goes through it all the same.
        assert!(step(0.0, 0.9, -2.0, 3.0).is_some());
    }

    #[test]
    fn a_space_is_entered_from_any_side_and_once() {
        let ring = at(0.0, 0.0, 0.0, Vec3::new(4.0, 2.0, 4.0));
        for (from, to) in [
            (Vec3::new(-2.1, 0.9, 0.0), Vec3::new(-1.9, 0.9, 0.0)),
            (Vec3::new(0.0, 0.9, 2.1), Vec3::new(0.0, 0.9, 1.9)),
            (Vec3::new(0.0, 2.1, 0.0), Vec3::new(0.0, 1.9, 0.0)),
        ] {
            assert!(ring.entered(from, to).is_some(), "{from}");
        }
        assert_eq!(ring.entered(Vec3::new(0.0, 0.9, 0.0), Vec3::Y), None);
        assert!(!ring.left(Vec3::new(2.1, 0.9, 0.0)));
        assert!(ring.left(Vec3::new(2.4, 0.9, 0.0)));
    }

    /// Into a ring from any side, and out of a door's front.
    #[test]
    fn out_of_a_space_into_a_line_one_comes_out_of_the_front() {
        let ring = at(0.0, 0.0, 0.0, Vec3::new(4.0, 2.0, 6.0));
        let far = door(50.0, 9.0, 0.7);
        for (point, going) in [
            (Vec3::new(0.5, 0.9, -2.9), Vec3::Z),
            (Vec3::new(0.5, 0.9, 2.9), Vec3::NEG_Z),
            (Vec3::new(-1.9, 0.9, 0.5), Vec3::X),
            (Vec3::new(1.9, 0.9, 0.5), Vec3::NEG_X),
        ] {
            let way = Way::of(ring, far, point);
            near(way.velocity(going), far.out());
            let out = far.to_local(way.point(point, BODY));
            assert!(out.z.abs() < 1e-3 && out.x.abs() < 0.7, "{point}: {out}");
        }
    }

    /// Thrown up out of a hole one falls back over it, and it holds one till
    /// one is beside it.
    #[test]
    fn a_hole_lets_go_of_whoever_is_beside_it() {
        let lies =
            Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_x(0.5 * PI));
        let hole = Frame::of(&GlobalTransform::from(lies), Vec3::new(2.0, 2.0, 0.0)).expect("lies");
        assert!(hole.out().y > 0.99, "{}", hole.out());
        let middle = hole.to_world(Vec3::Y);
        assert!(!hole.left(middle + Vec3::Y * 2.0));
        assert!(hole.left(middle + Vec3::new(1.4, 0.5, 0.0)));
        assert!(hole.left(middle + Vec3::new(0.0, 0.5, 1.4)));
    }

    /// Two openings that face each other, one after the other in a line: the
    /// way between them is a step straight on, so nothing turns.
    #[test]
    fn straight_on_through_two_openings_that_look_apart() {
        // One walks toward -Z into the near one (its front faces +Z) and out
        // of the far one's front, which faces -Z.
        let way = Way {
            from: door(0.0, 0.0, PI),
            to: door(40.0, 7.0, 0.0),
        };
        assert!(way.yaw().abs() < 1e-5, "{}", way.yaw());
        near(
            way.point(Vec3::new(0.5, 0.9, -0.1), BODY),
            Vec3::new(40.5, 0.9, 6.9),
        );
        near(
            way.velocity(Vec3::new(1.0, 2.0, -5.0)),
            Vec3::new(1.0, 2.0, -5.0),
        );
    }

    /// The far half turned: what was straight ahead is out of its front, and
    /// left stays left.
    #[test]
    fn a_turned_far_opening_turns_the_body_with_it() {
        for turned in [0.0, 0.5, 1.0, -1.0, 0.77] {
            let way = Way {
                from: door(3.0, -2.0, PI),
                to: door(40.0, 7.0, turned * PI),
            };
            // In: over the line toward -Z, half a metre to its walker's right.
            let point = way.point(Vec3::new(3.5, 0.9, -2.1), BODY);
            let out = way.to.out();
            let right = out.cross(Vec3::Y);
            near(point, Vec3::new(40.0, 0.9, 7.0) + out * 0.1 + right * 0.5);
            near(way.velocity(Vec3::NEG_Z * 5.0), out * 5.0);
            near(Quat::from_rotation_y(way.yaw()) * Vec3::NEG_Z, out);
        }
    }

    /// There and back again is where one began.
    #[test]
    fn there_and_back_is_where_one_was() {
        let (a, b) = (door(1.0, 2.0, 0.4), door(-30.0, 9.0, 2.2));
        let start = a.to_world(Vec3::new(0.7, 1.1, 0.08));
        let there = Way { from: a, to: b }.point(start, BODY);
        near(Way { from: b, to: a }.point(there, BODY), start);
    }

    /// Unlike sizes: the place across in shares, never past the sides, and a
    /// height that is never stretched.
    #[test]
    fn between_unlike_sizes_the_place_is_shared_out() {
        let small = at(0.0, 0.0, PI, Vec3::new(2.0, 2.5, 0.0));
        let gate = at(50.0, 0.0, 0.0, Vec3::new(8.0, 10.0, 0.0));
        let out = Way {
            from: small,
            to: gate,
        };
        near(
            out.point(Vec3::new(0.5, 0.9, 0.0), BODY),
            Vec3::new(52.0, 0.9, 0.0),
        );
        near(
            out.point(Vec3::new(0.0, 1.5, 0.0), BODY),
            Vec3::new(50.0, 1.5, 0.0),
        );
        let back = Way {
            from: gate,
            to: small,
        };
        // Going back in walks toward +Z, so its right is at -X.
        let edge = back.point(Vec3::new(53.9, 0.9, 0.0), BODY);
        near(edge, Vec3::new(0.65, 0.9, 0.0));
        let high = back.point(Vec3::new(50.0, 8.0, 0.0), BODY);
        assert!(high.y <= 2.5 - 0.9 + 1e-4, "under its top: {high}");
    }

    /// A half inside a thing that is turned, scaled and stretched keeps its
    /// axes square, and its size is as drawn.
    #[test]
    fn a_scaled_and_stretched_frame_is_squared_up() {
        let outer = Transform::from_xyz(5.0, 1.0, 0.0)
            .with_rotation(Quat::from_rotation_y(0.6))
            .with_scale(Vec3::new(2.0, 1.0, 0.5));
        let inner = Transform::from_xyz(0.0, 0.0, 1.0).with_rotation(Quat::from_rotation_y(0.9));
        let global = GlobalTransform::from(outer) * GlobalTransform::from(inner);
        let frame = Frame::of(&global, Vec3::new(3.0, 3.0, 0.0)).expect("it stands");
        assert!((frame.turn.length() - 1.0).abs() < 1e-5);
        assert!((frame.size.y - 3.0).abs() < 1e-4);
        near(frame.to_world(Vec3::ZERO), global.translation());
        let flat = Transform::from_scale(Vec3::new(1.0, 0.0, 1.0));
        assert_eq!(Frame::of(&GlobalTransform::from(flat), Vec3::ONE), None);
    }

    /// Down a hole that lies in the ground and out of a door: the fall
    /// becomes the way out.
    #[test]
    fn a_fall_into_a_hole_comes_out_of_a_door_forward() {
        // Its front looks up.
        let hole = Frame {
            floor: Vec3::ZERO,
            turn: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            size: Vec3::new(3.0, 3.0, 0.0),
        };
        near(hole.out(), Vec3::Y);
        let way = Way {
            from: hole,
            to: door(20.0, 0.0, 0.0),
        };
        assert!(!way.level());
        near(way.velocity(Vec3::NEG_Y * 6.0), Vec3::NEG_Z * 6.0);
        // And back: out of the hole upward, clear of its edge.
        let back = Way {
            from: way.to,
            to: hole,
        };
        near(back.velocity(Vec3::Z * 6.0), Vec3::Y * 6.0);
        let out = back.point(Vec3::new(20.0, 0.9, 0.0), BODY);
        assert!(out.y >= BODY.feet - 1e-4, "{out}");
    }
}
