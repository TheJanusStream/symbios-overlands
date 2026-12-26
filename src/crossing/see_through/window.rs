//! What an opening is as a window: where the eye stands on the far side,
//! which piece of the opening is on the screen, and the lens that draws
//! exactly that piece. Geometry alone.
//!
//! The far region is drawn as through a pane of glass one looks at from
//! aside: the camera there looks straight out of the far opening, whichever
//! way the eye looks here, and its lens is cut to the opening's own edges
//! ([`WindowLens`]). So its near plane lies **in** the opening: nothing that
//! stands behind the far opening - the wall it is let into, the rock behind a
//! burrow - gets into the picture, with no clipping by the materials. And what
//! it draws lies on the opening like a photograph printed to size.

use bevy::camera::CameraProjection;
use bevy::math::{Mat4, Quat, Vec2, Vec3, Vec3A, Vec4};
use bevy::prelude::Transform;

use crate::crossing::frame::Frame;

/// Two lengths this near (m) are the same: as a crossing has it.
const SAME_M: f32 = 0.01;
/// The nearest (m) the eye counts as being to an opening: at the line itself
/// there is no lens.
const LEAST_M: f32 = 0.02;
/// The least piece of an opening worth a picture (m).
const LEAST_PIECE_M: f32 = 0.005;

/// The pane one looks at, and the one one looks out of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// Its floor's middle is on the pane, its front (-Z) is towards the eye.
    pub near: Frame,
    /// The same of the far pane; one looks out of its front.
    pub far: Frame,
    /// What a place across and up the near opening is times to be one in the
    /// far one, as a crossing shares it out (`frame::Way::point`).
    share: Vec2,
}

/// A piece of the pane, in metres from its floor's middle: across and up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub low: Vec2,
    pub high: Vec2,
    /// How much of the screen it takes (its share of the width and height).
    pub screen: Vec2,
}

impl Window {
    /// The window of `from` into `to` for a body that stands at `stand`. `None`
    /// for one within a space, which has gone into it by then.
    ///
    /// A space keeps its own inside, which its owner built: the far region is
    /// seen behind it, at the side away from the body. So a cabin or an airlock
    /// that is closed there shows what is in it and no more, and behind a ring
    /// on the grass the other place goes on. One is in the far one from the
    /// step into this one, and has as much of it before them as of this one.
    ///
    /// The body and not the eye says which side that is: an eye that goes
    /// round the body, or comes into the space before it or after it, sees the
    /// same pane, and never one that stands between it and the body.
    pub fn of(from: Frame, to: Frame, stand: Vec3) -> Option<Self> {
        let (mut near, mut far) = (from, to);
        if from.is_space() {
            if from.within(stand) {
                return None;
            }
            near = from.faced(stand);
            if to.is_space() {
                // The same side of the far one.
                let quarters = from.turn.inverse() * near.turn;
                far.turn = to.turn * quarters;
                if (near.size.x - from.size.x).abs() > f32::EPSILON {
                    far.size = Vec3::new(to.size.z, to.size.y, to.size.x);
                }
            }
            near.floor -= near.out() * near.size.z * 0.5;
        }
        if from.is_space() && to.is_space() {
            // In at this side, so out of the far one's back into it. (Over a
            // line one comes into its middle, where its frame is.)
            far.floor -= far.out() * far.size.z * 0.5;
        }
        if from.is_space() {
            far.floor += far.out() * near.size.z;
        }
        let share = |near: f32, far: f32| {
            if (near - far).abs() < SAME_M {
                1.0
            } else {
                far / near
            }
        };
        Some(Self {
            near,
            far,
            share: Vec2::new(
                share(near.size.x, far.size.x),
                share(near.size.y, far.size.y).min(1.0),
            ),
        })
    }

    /// Whether `eye` is at the side the pane is looked at from. From behind it
    /// there is nothing to see: this region goes on there.
    pub fn is_before(&self, eye: Vec3) -> bool {
        self.near.to_local(eye).z < 0.0
    }

    /// Whether `eye` has gone through the pane before the body at `body` has:
    /// the eyes of a person are a hand's breadth ahead of their middle, a
    /// beast's or a car's a metre and more, and it is the middle that goes
    /// through (`crossing::pass`). One that touches the pane on its way counts:
    /// so near there is no lens any more, and nothing of the pane to draw.
    pub fn has_let_through(&self, body: Vec3, eye: Vec3) -> bool {
        let mut at = self.near.to_local(eye);
        if !self.is_reached_by(eye) || at.z < self.near.to_local(body).z {
            return false;
        }
        at.z = at.z.max(LEAST_M);
        let mut line = self.near;
        line.size.z = 0.0;
        line.entered(body, self.near.to_world(at)).is_some()
    }

    /// Whether `eye` touches the pane or is past it.
    pub fn is_reached_by(&self, eye: Vec3) -> bool {
        self.near.to_local(eye).z > -LEAST_M
    }

    /// All that an eye at `eye`, turned `turn`, sees once it is through: a pane
    /// that goes with the eye and fills whatever screen it has. From there on
    /// no wall behind the far opening is in the way.
    pub fn whole(&self, eye: Vec3, turn: Quat) -> Self {
        /// How far before the eye (m): where the game's own lens begins.
        const AT_M: f32 = 0.1;
        /// Its sides (m), for the widest lens and the longest screen.
        const SIDE_M: f32 = 4.0;
        let at = self.near.to_local(eye);
        let there = Vec3::new(-at.x * self.share.x, at.y * self.share.y, -at.z);
        let there = self.far.to_world(there);
        let turned = self.turned(turn);
        let pane = |turn: Quat, middle: Vec3| Frame {
            floor: middle - turn * Vec3::Y * SIDE_M * 0.5,
            turn,
            size: Vec3::new(SIDE_M, SIDE_M, 0.0),
        };
        Self {
            near: pane(
                turn * Quat::from_rotation_y(std::f32::consts::PI),
                eye + turn * Vec3::NEG_Z * AT_M,
            ),
            far: pane(turned, there + turned * Vec3::NEG_Z * AT_M),
            share: Vec2::ONE,
        }
    }

    /// The same window with its pane carried along before an eye that has gone
    /// through it.
    pub fn carried_before(&self, eye: Vec3) -> Self {
        let past = self.near.to_local(eye).z + LEAST_M;
        let mut moved = *self;
        if past > 0.0 {
            moved.near.floor = self.near.to_world(Vec3::Z * past);
            moved.far.floor = self.far.to_world(Vec3::NEG_Z * past);
        }
        moved
    }

    /// How far `eye` stands before the pane (m).
    pub fn before(&self, eye: Vec3) -> f32 {
        (-self.near.to_local(eye).z).max(LEAST_M)
    }

    /// Where the eye at `eye` stands in the far region, looking out of the
    /// opening there.
    pub fn eye_there(&self, eye: Vec3) -> Transform {
        let at = self.near.to_local(eye);
        let there = Vec3::new(-at.x * self.share.x, at.y * self.share.y, self.before(eye));
        Transform::from_translation(self.far.to_world(there)).with_rotation(self.far.turn)
    }

    /// The same window in a wall of glass `wide` to every side.
    pub fn widened(&self, wide: f32) -> Self {
        let mut wider = *self;
        for (frame, share) in [(&mut wider.near, 1.0), (&mut wider.far, self.share.y)] {
            frame.floor = frame.to_world(Vec3::NEG_Y * wide * share);
            frame.size = Vec3::new(wide * 2.0, wide * 2.0, frame.size.z);
        }
        wider
    }

    /// The same window with its pane nearer to `eye`, by as much as it takes for
    /// a look at `lowest` on it, up from its floor, to meet the ground beyond
    /// the pane and not before it: where a wide one is looked through, the ground between
    /// the eye and the opening has to be there too. No nearer than that, since
    /// what stands behind the far opening comes in with it - unless the eye is
    /// higher than the opening, and has the roof or the hill over it before it.
    pub fn down_to_the_floor(&self, eye: Vec3, lowest: f32) -> Self {
        /// The nearest it comes (m).
        const NEAREST_M: f32 = 0.3;
        /// The floor may rise a little towards the eye.
        const TO_SPARE: f32 = 0.85;
        let at = self.near.to_local(eye);
        let before = self.before(eye);
        let drop = (at.y - lowest) / before;
        if at.y <= 0.0 || lowest >= 0.0 || before <= NEAREST_M {
            return *self;
        }
        let stands = if at.y > self.near.size.y {
            NEAREST_M
        } else {
            (at.y / drop * TO_SPARE).clamp(NEAREST_M, before)
        };
        let nearer = before - stands;
        let mut moved = *self;
        moved.near.floor = self.near.to_world(Vec3::NEG_Z * nearer);
        moved.far.floor = self.far.to_world(Vec3::Z * nearer);
        moved
    }

    /// The window as it stands before an eye at `at`, turned `turn`, when it
    /// stands before that eye as this one does before one at `from`, turned
    /// `was`: both see the same in it.
    pub fn as_before(&self, from: Vec3, was: Quat, at: Vec3, turn: Quat) -> Self {
        let mut local = self.near.to_local(from);
        local.z = -self.before(from);
        let mut moved = *self;
        moved.near.turn = turn * was.inverse() * self.near.turn;
        moved.near.floor = at - moved.near.turn * local;
        moved
    }

    /// The way `way` points once one is through: what the eye looks along.
    pub fn turned(&self, way: Quat) -> Quat {
        self.far.turn * Quat::from_rotation_y(std::f32::consts::PI) * self.near.turn.inverse() * way
    }

    /// The piece of the pane that is on the screen of a camera with
    /// `clip_from_world`, if any is.
    pub fn piece(&self, clip_from_world: &Mat4) -> Option<Piece> {
        let (half, high) = (self.near.size.x * 0.5, self.near.size.y);
        let mut shape: Vec<(Vec4, Vec2)> = [(-half, 0.0), (half, 0.0), (half, high), (-half, high)]
            .into_iter()
            .map(|(x, y)| {
                let world = self.near.to_world(Vec3::new(x, y, 0.0));
                (*clip_from_world * world.extend(1.0), Vec2::new(x, y))
            })
            .collect();
        // Behind the eye, and past the screen's four edges.
        let within: [fn(Vec4) -> f32; 5] = [
            |p| p.w - 1.0e-3,
            |p| p.w + p.x,
            |p| p.w - p.x,
            |p| p.w + p.y,
            |p| p.w - p.y,
        ];
        for inside in within {
            shape = cut(&shape, inside);
        }
        if shape.len() < 3 {
            return None;
        }
        let bounds = |points: &mut dyn Iterator<Item = Vec2>| {
            points.fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(low, high), p| (low.min(p), high.max(p)),
            )
        };
        let (low, high) = bounds(&mut shape.iter().map(|(_, local)| *local));
        let (left, right) = bounds(&mut shape.iter().map(|(p, _)| Vec2::new(p.x, p.y) / p.w));
        ((high - low).min_element() > LEAST_PIECE_M).then_some(Piece {
            low,
            high,
            screen: (right - left) * 0.5,
        })
    }

    /// The lens that draws `piece` of the pane for `eye`, over the whole of
    /// the picture it draws into.
    pub fn lens(&self, eye: Vec3, piece: &Piece, far: f32) -> WindowLens {
        let there = self.near.to_local(eye);
        let near = self.before(eye);
        // What lies to the left there lies to the right here: one looks at the
        // pane from the other side than it is measured from.
        let across = |x: f32| -(x - there.x) * self.share.x;
        let up = |y: f32| (y - there.y) * self.share.y;
        WindowLens {
            left: across(piece.high.x),
            right: across(piece.low.x),
            bottom: up(piece.low.y),
            top: up(piece.high.y),
            near,
            far: far.max(near + 1.0),
        }
    }
}

/// The part of a convex `shape` on which `inside` is not negative.
fn cut(shape: &[(Vec4, Vec2)], inside: fn(Vec4) -> f32) -> Vec<(Vec4, Vec2)> {
    let mut kept = Vec::with_capacity(shape.len() + 1);
    for (i, &(a, at)) in shape.iter().enumerate() {
        let (b, bt) = shape[(i + 1) % shape.len()];
        let (da, db) = (inside(a), inside(b));
        if da >= 0.0 {
            kept.push((a, at));
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            kept.push((a.lerp(b, t), at.lerp(bt, t)));
        }
    }
    kept
}

/// A lens cut to a window: the edges of what it draws, measured on its near
/// plane, which is the window's pane. Reversed depth without end, as the
/// game's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowLens {
    left: f32,
    right: f32,
    bottom: f32,
    top: f32,
    near: f32,
    /// As far as anything is drawn; the depth itself has no end.
    far: f32,
}

impl CameraProjection for WindowLens {
    fn get_clip_from_view(&self) -> Mat4 {
        let (wide, high) = (self.right - self.left, self.top - self.bottom);
        Mat4::from_cols(
            Vec4::new(2.0 * self.near / wide, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 * self.near / high, 0.0, 0.0),
            Vec4::new(
                (self.right + self.left) / wide,
                (self.top + self.bottom) / high,
                0.0,
                -1.0,
            ),
            Vec4::new(0.0, 0.0, self.near, 0.0),
        )
    }

    fn get_clip_from_view_for_sub(&self, _: &bevy::camera::SubCameraView) -> Mat4 {
        self.get_clip_from_view()
    }

    /// The window has its shape from the opening, not from the picture.
    fn update(&mut self, _: f32, _: f32) {}

    fn far(&self) -> f32 {
        self.far
    }

    fn get_frustum_corners(&self, z_near: f32, z_far: f32) -> [Vec3A; 8] {
        let corner = |x: f32, y: f32, z: f32| {
            let out = z.abs() / self.near;
            Vec3A::new(x * out, y * out, z)
        };
        let four = |z: f32| {
            [
                corner(self.right, self.bottom, z),
                corner(self.right, self.top, z),
                corner(self.left, self.top, z),
                corner(self.left, self.bottom, z),
            ]
        };
        let ([a, b, c, d], [e, f, g, h]) = (four(z_near), four(z_far));
        [a, b, c, d, e, f, g, h]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crossing::frame::{Reach, Way};
    use bevy::prelude::{EulerRot, GlobalTransform, PerspectiveProjection};
    use std::f32::consts::FRAC_PI_2;

    fn frame(at: Vec3, yaw: f32, size: Vec3) -> Frame {
        let at = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        Frame::of(&GlobalTransform::from(at), size).expect("it stands")
    }

    /// The game's camera at `eye`, looking at `to`: its clip from world.
    fn looking(eye: Vec3, to: Vec3) -> Mat4 {
        let lens = PerspectiveProjection {
            aspect_ratio: 16.0 / 9.0,
            ..Default::default()
        };
        let camera = Transform::from_translation(eye).looking_at(to, Vec3::Y);
        lens.get_clip_from_view() * camera.to_matrix().inverse()
    }

    /// Where on the pane, in shares of `piece`, the picture shows `point` of
    /// the far region: 0 to 1 from the left and from the bottom.
    fn shown(window: &Window, eye: Vec3, piece: &Piece, point: Vec3) -> (Vec2, f32) {
        let clip = window.lens(eye, piece, 500.0).get_clip_from_view()
            * window.eye_there(eye).to_matrix().inverse()
            * point.extend(1.0);
        (
            Vec2::new(clip.x / clip.w, clip.y / clip.w) * 0.5 + 0.5,
            clip.z / clip.w,
        )
    }

    /// Two openings of one size turned any way against each other: what
    /// stands beyond the far one is seen exactly where it would be seen if the
    /// two regions were one.
    #[test]
    fn the_far_region_goes_on_where_this_one_ends() {
        let size = Vec3::new(3.0, 2.5, 0.0);
        for (yaw, there) in [(0.0, 0.0), (0.7, 2.2), (-2.0, FRAC_PI_2)] {
            let from = frame(Vec3::new(4.0, 1.0, -7.0), yaw, size);
            let to = frame(Vec3::new(100.0, 3.0, 50.0), there, size);
            let eye = from.to_world(Vec3::new(0.6, 1.7, -4.0));
            let window = Window::of(from, to, eye).expect("it is in front");
            let clip = looking(eye, from.to_world(Vec3::new(0.0, 1.2, 0.0)));
            let piece = window.piece(&clip).expect("it is on the screen");
            assert!((piece.low - Vec2::new(-1.5, 0.0)).length() < 1e-3);
            assert!((piece.high - Vec2::new(1.5, 2.5)).length() < 1e-3);
            for beyond in [Vec3::new(0.3, 1.0, 2.0), Vec3::new(-1.0, 0.4, 9.0)] {
                // The point in this region's own space, past the line, and the
                // same point where the way through takes it.
                let here = from.to_world(beyond);
                let far = to.to_world(Vec3::new(-beyond.x, beyond.y, -beyond.z));
                // The ray to it, where it meets the pane.
                let way = from.to_local(here) - from.to_local(eye);
                let meets = from.to_local(eye) + way * (-from.to_local(eye).z / way.z);
                // From the left of who looks: that is the pane's high side.
                let expected = Vec2::new(
                    (piece.high.x - meets.x) / (piece.high.x - piece.low.x),
                    (meets.y - piece.low.y) / (piece.high.y - piece.low.y),
                );
                let (got, depth) = shown(&window, eye, &piece, far);
                assert!((got - expected).length() < 1e-3, "{got} {expected}");
                assert!(depth > 0.0 && depth < 1.0, "{depth}");
            }
            // What is behind the far opening is in front of the near plane.
            let (_, behind) = shown(&window, eye, &piece, to.to_world(Vec3::new(0.0, 1.0, 0.5)));
            assert!(behind > 1.0, "{behind}");
        }
    }

    /// The eye goes over where a body goes over: nothing jumps in the step.
    /// Whoever has gone through sees the same wherever they are put down in the
    /// meantime: a point of the screen shows the same point of the pane.
    #[test]
    fn a_window_stands_before_another_eye_as_before_the_first() {
        let from = frame(Vec3::new(3.0, 1.0, 2.0), 0.4, Vec3::new(3.0, 3.0, 0.0));
        let to = frame(Vec3::new(9.0, 2.0, 1.0), -1.0, Vec3::new(3.0, 3.0, 0.0));
        let eye = from.to_world(Vec3::new(0.4, 1.7, -3.0));
        let was = Transform::from_translation(eye).looking_at(from.to_world(Vec3::Y), Vec3::Y);
        let window = Window::of(from, to, eye).expect("in front").widened(20.0);
        let now = Transform::from_xyz(-70.0, 12.0, 5.0).with_rotation(Quat::from_euler(
            EulerRot::YXZ,
            2.0,
            -0.4,
            0.0,
        ));
        let moved = window.as_before(eye, was.rotation, now.translation, now.rotation);
        for way in [
            Vec3::NEG_Z,
            Vec3::new(0.3, 0.2, -1.0),
            Vec3::new(-0.4, -0.1, -1.0),
        ] {
            let meets = |window: &Window, eye: &Transform| {
                let at = window.near.to_local(eye.translation);
                let along = window.near.to_local(eye.transform_point(way)) - at;
                at + along * (-at.z / along.z)
            };
            let (first, second) = (meets(&window, &was), meets(&moved, &now));
            assert!(first.distance(second) < 1e-3, "{first} {second}");
        }
        // Wider, it is the same window: the eye there stands where it stood.
        let narrow = Window::of(from, to, eye).expect("in front");
        let there = narrow.eye_there(eye).translation;
        assert!(there.distance(window.eye_there(eye).translation) < 1e-4);
    }

    /// From behind the body one sees the ground before the opening too, and
    /// with the pane come nearer the eye there stands where it stood.
    #[test]
    fn a_wide_window_comes_down_to_the_ground() {
        let size = Vec3::new(3.0, 3.0, 0.0);
        let from = frame(Vec3::new(3.0, 1.0, 2.0), 0.4, size);
        let to = frame(Vec3::new(9.0, 2.0, 1.0), -1.0, size);
        let eye = from.to_world(Vec3::new(0.4, 2.5, -5.0));
        let window = Window::of(from, to, eye).expect("in front");
        let nearer = window.down_to_the_floor(eye, -2.5);
        assert!((nearer.before(eye) - 2.5 * 0.85).abs() < 1e-3);
        let (was, is) = (window.eye_there(eye), nearer.eye_there(eye));
        assert!(was.translation.distance(is.translation) < 1e-3);
        assert_eq!(window.down_to_the_floor(eye, 0.4), window, "it is above");
        let over = from.to_world(Vec3::new(0.4, 6.0, -5.0));
        let hill = window.down_to_the_floor(over, -2.5);
        assert!((hill.before(over) - 0.3).abs() < 1e-3, "over the roof");
    }

    #[test]
    fn at_the_line_the_eye_is_where_the_body_comes_out() {
        let thin = Reach {
            side: 0.0,
            ahead: 0.0,
            feet: 0.0,
            top: 0.0,
        };
        let from = frame(Vec3::ZERO, 0.4, Vec3::new(3.0, 3.0, 0.0));
        let to = frame(Vec3::new(9.0, 2.0, 1.0), -1.0, Vec3::new(2.0, 2.4, 0.0));
        let eye = from.to_world(Vec3::new(0.9, 1.5, -LEAST_M));
        let window = Window::of(from, to, eye).expect("in front");
        let there = window.eye_there(eye).translation;
        let out = Way::of(from, to, eye).point(eye, thin);
        assert!(there.distance(out) < 1e-3, "{there} {out}");
        // And looks where the body looks.
        let turned = window.turned(from.turn * Quat::from_rotation_y(std::f32::consts::PI));
        assert!(turned.angle_between(to.turn) < 1e-3);
    }

    #[test]
    fn a_line_has_no_window_from_behind_and_a_space_has_one_from_each_side() {
        let line = frame(Vec3::ZERO, 0.0, Vec3::new(3.0, 3.0, 0.0));
        let front = Vec3::new(0.0, 1.0, -2.0);
        let window = Window::of(line, line, front).expect("a line");
        assert!(window.is_before(front) && !window.is_before(-front));
        let space = frame(Vec3::ZERO, 0.0, Vec3::new(4.0, 3.0, 8.0));
        let there = frame(Vec3::new(50.0, 0.0, 0.0), 0.0, Vec3::new(4.0, 3.0, 8.0));
        assert!(Window::of(space, there, Vec3::new(0.0, 1.0, 3.0)).is_none());
        for (eye, wide) in [
            (Vec3::new(0.0, 1.0, -9.0), 4.0),
            (Vec3::new(0.0, 1.0, 9.0), 4.0),
            (Vec3::new(9.0, 1.0, 0.0), 8.0),
            (Vec3::new(-9.0, 1.0, 0.0), 8.0),
        ] {
            let window = Window::of(space, there, eye).expect("a side");
            assert_eq!(window.near.size.x, wide);
            // A step in from that side, and the same step in the far one.
            let middle = window.eye_there(eye).translation;
            assert!(there.floor.distance(middle) < 9.2);
            assert!(!there.within(middle));
            let ahead = window.eye_there(eye).forward();
            assert!(ahead.dot(there.floor + Vec3::Y - middle) > 0.0);
            // Both panes are the spaces' sides away from the eye, half their
            // depth from the middle.
            let behind = window.near.floor.dot(eye.with_y(0.0));
            assert!(behind < 0.0, "{behind}");
            let off = (window.far.floor - there.floor).length();
            assert!((off - if wide == 4.0 { 4.0 } else { 2.0 }).abs() < 1e-4);
        }
    }

    /// Only the piece on the screen is drawn, and none where none is.
    #[test]
    fn what_is_off_the_screen_is_not_drawn() {
        let from = frame(Vec3::ZERO, 0.0, Vec3::new(3.0, 3.0, 0.0));
        let eye = Vec3::new(0.0, 1.5, -1.0);
        let window = Window::of(from, from, eye).expect("in front");
        let piece = window
            .piece(&looking(eye, Vec3::new(0.0, 1.5, 0.0)))
            .expect("before it");
        // 45 degrees high from a metre off: 83 cm of three metres.
        assert!(
            (piece.high.y - piece.low.y - 0.828).abs() < 0.01,
            "{piece:?}"
        );
        assert!((piece.screen - Vec2::ONE).length() < 1e-3);
        assert!(
            window
                .piece(&looking(eye, Vec3::new(0.0, 1.5, -9.0)))
                .is_none()
        );
        assert!(
            window
                .piece(&looking(eye, Vec3::new(-9.0, 1.5, -2.0)))
                .is_none()
        );
    }

    /// An eye goes through the pane ahead of its body: what it sees goes on
    /// from the last step before the pane to the first behind it, whichever
    /// way it looks, and is what it sees once the body has been set down over
    /// there.
    #[test]
    fn an_eye_just_past_the_pane_sees_on() {
        let size = Vec3::new(3.0, 3.0, 0.0);
        let from = frame(Vec3::new(3.0, 1.0, 2.0), 0.4, size);
        let to = frame(Vec3::new(90.0, 2.0, 1.0), -1.0, size);
        let body = from.to_world(Vec3::new(0.3, 0.9, -0.1));
        let window = Window::of(from, to, body).expect("a line");
        let ahead = from.turn * Quat::from_rotation_y(std::f32::consts::PI);
        // Where on the screen a point of the far region is shown, through the
        // pane `through` that is drawn for `eye`.
        let on_screen = |through: &Window, eye: &Transform, point: Vec3| {
            let lens = PerspectiveProjection {
                aspect_ratio: 16.0 / 9.0,
                ..Default::default()
            };
            let clip = lens.get_clip_from_view() * eye.to_matrix().inverse();
            let piece = through.piece(&clip).expect("it is on the screen");
            let (at, _) = shown(through, eye.translation, &piece, point);
            let across = piece.high.x - at.x * (piece.high.x - piece.low.x);
            let up = piece.low.y + at.y * (piece.high.y - piece.low.y);
            let world = through.near.to_world(Vec3::new(across, up, 0.0));
            let seen = clip * world.extend(1.0);
            (Vec2::new(seen.x, seen.y) / seen.w, piece.screen)
        };
        for (yaw, pitch) in [(0.0, 0.0), (0.5, -0.3), (-0.2, 0.4)] {
            let turn = ahead * Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
            let eye = |z: f32| {
                Transform::from_translation(from.to_world(Vec3::new(0.3, 1.6, z)))
                    .with_rotation(turn)
            };
            let (before, past) = (eye(-LEAST_M), eye(0.0));
            assert!(window.is_before(before.translation));
            assert!(!window.is_before(past.translation));
            assert!(window.has_let_through(body, past.translation));
            let whole = window.whole(past.translation, turn);
            let point = window.eye_there(before.translation).translation
                + window.turned(turn) * Vec3::new(1.0, 0.5, -30.0);
            let (was, _) = on_screen(&window, &before, point);
            let (is, screen) = on_screen(&whole, &past, point);
            assert!(was.distance(is) < 0.01, "{was} {is}");
            assert!((screen - Vec2::ONE).length() < 1e-3, "it fills the screen");
            // Where the body comes out, the game's own eye sees the same.
            let way = Way::of(from, to, body).whole_turn();
            let out = to.floor + way * (past.translation - from.floor);
            let there = Transform::from_translation(out).with_rotation(way * turn);
            let clip =
                looking(there.translation, there.transform_point(Vec3::NEG_Z)) * point.extend(1.0);
            let own = Vec2::new(clip.x, clip.y) / clip.w;
            assert!(own.distance(is) < 0.01, "{own} {is}");
        }
        // Beside the opening, over it, or with a body that is no nearer to it
        // than its back, nothing has let it through.
        for (body, eye) in [
            (Vec3::new(2.0, 0.9, -0.1), Vec3::new(2.0, 1.6, 0.1)),
            (Vec3::new(0.0, 2.9, -0.1), Vec3::new(0.0, 3.6, 0.1)),
            (Vec3::new(0.0, 0.9, 0.3), Vec3::new(0.0, 1.6, 0.1)),
            (Vec3::new(0.0, 0.9, -0.3), Vec3::new(0.0, 1.6, -0.1)),
        ] {
            assert!(!window.has_let_through(from.to_world(body), from.to_world(eye)));
        }
        let past = from.to_world(Vec3::new(0.3, 1.6, 0.2));
        let carried = window.carried_before(past);
        assert!((carried.before(past) - LEAST_M).abs() < 1e-5);
    }

    /// The body says at which side of a space the far region is: an eye within
    /// it, ahead of the body or behind it, has the same pane as one outside.
    #[test]
    fn the_eye_in_a_space_keeps_the_pane_of_its_body() {
        let space = frame(Vec3::ZERO, 0.0, Vec3::new(4.0, 3.0, 3.0));
        let there = frame(Vec3::new(50.0, 0.0, 0.0), 1.0, Vec3::new(4.0, 3.0, 3.0));
        let body = Vec3::new(0.2, 0.9, -1.6);
        let window = Window::of(space, there, body).expect("it stands outside");
        assert!(
            (window.near.floor.z - 1.5).abs() < 1e-4,
            "away from the body"
        );
        // First person, a hand's breadth in; an orbit's camera behind the body
        // and before it.
        let within = Vec3::new(0.2, 1.6, -1.4);
        assert!(space.within(within) && window.is_before(within));
        assert!(
            window
                .piece(&looking(within, Vec3::new(0.0, 1.5, 9.0)))
                .is_some()
        );
        assert!(
            window.piece(&looking(within, body)).is_none(),
            "looking back"
        );
        assert!(!window.is_before(Vec3::new(0.0, 2.0, 4.0)), "beyond it");
    }
}
