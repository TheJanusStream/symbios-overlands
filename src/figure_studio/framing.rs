//! Where a figure's camera stands: arithmetic alone, no world.
//!
//! The camera looks at the studio's site from the site's `+Z` and never goes round: the figure turns, in the light it
//! was set up in, as somebody turns on a stool. All points here are the figure's own, its feet or its keel at zero and
//! its middle over the origin.

use bevy::prelude::*;

/// The vertical opening of a figure's lens. A long lens from further back: a face seen from two metres through a wide
/// one is all nose.
pub(super) const FOV: f32 = 0.38;
/// The air round a figure, of the picture's edge.
const MARGIN: f32 = 1.09;
/// A person shorter than this stands in the frame of somebody this tall, so that a child beside a grown person is small.
const STATURE: f32 = 1.8;
/// The same for birds, which stand to a person's knee.
const PERCH: f32 = 0.9;

/// How a figure is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct View {
    /// How far round from its face or its bow the camera stands, in radians.
    pub round: f32,
    /// How far above it, in radians.
    pub above: f32,
    /// The height it is framed by if its own is less.
    pub stature: Option<f32>,
}

impl View {
    /// A person.
    pub const UPRIGHT: Self = Self {
        round: 0.5,
        above: 0.1,
        stature: Some(STATURE),
    };
    /// A bird, which stands up as a person does.
    pub const BIRD: Self = Self {
        stature: Some(PERCH),
        ..Self::UPRIGHT
    };
    /// What goes on four legs: from further round, so that its length is seen, and not so far that a head hides another.
    pub const ON_FOUR: Self = Self {
        round: 0.72,
        above: 0.2,
        stature: None,
    };
    /// A craft: from above enough to see her deck, near enough to her bow to fill an upright picture.
    pub const CRAFT: Self = Self {
        round: 0.7,
        above: 0.34,
        stature: None,
    };
}

/// Where a camera stands and what it looks at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Aim {
    pub eye: Vec3,
    pub at: Vec3,
}

impl Aim {
    /// The place of a camera with this aim, `site` the studio's ground under the figure.
    pub fn placed(self, site: Vec3) -> Transform {
        Transform::from_translation(site + self.eye).looking_at(site + self.at, Vec3::Y)
    }
}

/// How a figure stands to be seen from `round` its front, `turned` further by whoever drags it. The game's bodies and
/// its craft face their own `-Z`.
pub(super) fn facing(view: View, turned: f32) -> Quat {
    Quat::from_rotation_y(std::f32::consts::PI - view.round + turned)
}

/// The nearest place that has every one of `points` in a picture `aspect` times as wide as high, looking down by
/// `above`.
///
/// Exact, and not round the points' middle: what is nearer the camera needs more room, so the middle of a long hull is
/// not the middle of her picture. Along each axis of the picture a point asks for a line the camera may not pass, and
/// the two outermost lines cross where it stands.
pub(super) fn fit(points: impl IntoIterator<Item = Vec3>, above: f32, aspect: f32) -> Aim {
    let back = Vec3::new(0.0, above.sin(), above.cos());
    let up = back.cross(Vec3::X);
    let high = (FOV * 0.5).tan() / MARGIN;
    let wide = high * aspect;
    let (mut right, mut left, mut top, mut bottom) = (f32::MIN, f32::MIN, f32::MIN, f32::MIN);
    for point in points {
        let (x, y, z) = (point.x, point.dot(up), point.dot(back));
        right = right.max(x + wide * z);
        left = left.max(-x + wide * z);
        top = top.max(y + high * z);
        bottom = bottom.max(-y + high * z);
    }
    if right == f32::MIN {
        // Nothing to see: anywhere sane.
        return Aim {
            eye: back * 3.0,
            at: Vec3::ZERO,
        };
    }
    let away = ((right + left) / (2.0 * wide)).max((top + bottom) / (2.0 * high));
    let at = Vec3::X * ((right - left) * 0.5) + up * ((top - bottom) * 0.5);
    Aim {
        // Never inside something that has no size.
        eye: at + back * away.max(0.2),
        at,
    }
}

/// The points a view frames: the figure's own, and for a person the top of somebody of ordinary height.
pub(super) fn framed(view: View, points: &[Vec3]) -> impl Iterator<Item = Vec3> {
    points
        .iter()
        .copied()
        .chain(view.stature.map(|tall| Vec3::Y * tall))
}

/// The room `points` take while they turn all the way round: rings, one for each slice of their height, so that a
/// picture that is turned is not framed anew with every step.
pub(super) fn swept(points: &[Vec3]) -> Vec<Vec3> {
    const SLICES: usize = 12;
    const ROUND: usize = 16;
    let (low, high) = points.iter().fold((f32::MAX, f32::MIN), |(low, high), p| {
        (low.min(p.y), high.max(p.y))
    });
    let mut rings: [Option<(f32, f32, f32)>; SLICES] = [None; SLICES];
    for p in points {
        let slice = ((p.y - low) / (high - low).max(1e-4) * SLICES as f32) as usize;
        let ring = &mut rings[slice.min(SLICES - 1)];
        let (r, l, h) = ring.unwrap_or((0.0, p.y, p.y));
        *ring = Some((r.max(p.xz().length()), l.min(p.y), h.max(p.y)));
    }
    rings
        .into_iter()
        .flatten()
        .flat_map(|(r, l, h)| {
            (0..ROUND).flat_map(move |i| {
                let (sin, cos) = (i as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
                [l, h].map(|y| Vec3::new(r * sin, y, r * cos))
            })
        })
        .collect()
}

/// The way from the whole figure to its head, `near` from 0 to 1: `head` is where it is, as it stands turned, and how
/// large. What has none is only come closer to.
pub(super) fn closer(whole: Aim, head: Option<(Vec3, f32)>, near: f32) -> Aim {
    let near = near.clamp(0.0, 1.0);
    if near == 0.0 {
        return whole;
    }
    let back = whole.eye - whole.at;
    let from = back.length();
    let (at, to) = match head {
        Some((middle, radius)) => (middle, radius * MARGIN / (FOV * 0.5).sin()),
        None => (whole.at, from * 0.45),
    };
    // By the same share of the way with every step, as a lens is drawn out.
    let away = from * (to / from).powf(near);
    let gone = if (from - to).abs() < 1e-3 {
        near
    } else {
        (from - away) / (from - to)
    };
    let looks_at = whole.at.lerp(at, gone);
    Aim {
        eye: looks_at + back / from * away,
        at: looks_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a point lands in the picture: -1 to 1 along both edges.
    fn seen(aim: Aim, aspect: f32, point: Vec3) -> Vec2 {
        let camera = aim.placed(Vec3::ZERO);
        let p = camera.rotation.inverse() * (point - camera.translation);
        assert!(p.z < 0.0, "in front of the camera: {p}");
        let high = (FOV * 0.5).tan();
        Vec2::new(p.x / -p.z / (high * aspect), p.y / -p.z / high)
    }

    fn hull() -> Vec<Vec3> {
        let mut points = Vec::new();
        for x in [-0.8, 0.8] {
            for y in [0.0, 1.0] {
                for z in [-3.5, 2.5] {
                    points.push(Vec3::new(x, y, z));
                }
            }
        }
        points.push(Vec3::new(0.0, 5.0, 0.5));
        points
    }

    /// Everything is in the picture, and something of it reaches the margin on both sides of one axis at least: no
    /// nearer place would do.
    #[test]
    fn a_figure_fills_its_picture_and_no_more() {
        for aspect in [0.75, 1.0, 1.6] {
            for view in [View::UPRIGHT, View::BIRD, View::ON_FOUR, View::CRAFT] {
                let turn = facing(view, 0.0);
                let points: Vec<Vec3> = hull().into_iter().map(|p| turn * p).collect();
                let aim = fit(points.iter().copied(), view.above, aspect);
                let (mut low, mut high) = (Vec2::splat(9.0), Vec2::splat(-9.0));
                for &p in &points {
                    let at = seen(aim, aspect, p);
                    low = low.min(at);
                    high = high.max(at);
                }
                let edge = 1.0 / MARGIN;
                assert!(low.min_element() >= -edge - 1e-3 && high.max_element() <= edge + 1e-3);
                let filled =
                    |i: usize| (low[i] + edge).abs() < 1e-3 && (high[i] - edge).abs() < 1e-3;
                assert!(filled(0) || filled(1), "{low} {high}");
            }
        }
    }

    /// The front is towards the camera, a little round.
    #[test]
    fn a_figure_shows_its_face() {
        let nose = facing(View::UPRIGHT, 0.0) * Vec3::NEG_Z;
        assert!(nose.z > 0.8, "{nose}");
    }

    /// Turned any way, a hull stays in the frame made for her turning.
    #[test]
    fn a_turned_figure_stays_in_the_frame() {
        let points = hull();
        let aim = fit(swept(&points), View::CRAFT.above, 0.9);
        for step in 0..40 {
            let turn = facing(View::CRAFT, step as f32 * 0.17);
            for &p in &points {
                let at = seen(aim, 0.9, turn * p).abs().max_element();
                assert!(at <= 1.0, "step {step}: {at}");
            }
        }
    }

    /// All the way in, the head fills the picture and is its middle.
    #[test]
    fn coming_closer_ends_at_the_head() {
        let whole = fit(
            framed(View::UPRIGHT, &[Vec3::ZERO, Vec3::Y * 1.7]),
            0.1,
            0.9,
        );
        let head = (Vec3::new(0.05, 1.6, 0.1), 0.18);
        assert_eq!(closer(whole, Some(head), 0.0), whole);
        let close = closer(whole, Some(head), 1.0);
        assert!(close.at.distance(head.0) < 1e-3);
        assert!(close.eye.distance(close.at) < whole.eye.distance(whole.at) * 0.4);
    }

    /// A child is small in the frame a grown person fills.
    #[test]
    fn a_child_stands_small_beside_a_grown_person() {
        let height = |tall: f32| {
            let points = [Vec3::ZERO, Vec3::Y * tall];
            let aim = fit(framed(View::UPRIGHT, &points), 0.1, 0.75);
            seen(aim, 0.75, Vec3::Y * tall).y - seen(aim, 0.75, Vec3::ZERO).y
        };
        assert!(height(1.1) < height(1.75) * 0.7);
        assert!(
            (height(1.9) - height(2.3)).abs() < 0.02,
            "taller than most fills it"
        );
    }
}
