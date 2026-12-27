//! A flat polygon in space, cut by planes: all the carving a tunnel needs.
//!
//! The land is triangles and the inside of a tunnel is cells, each a piece of
//! its floor plan with a flat floor under it and a flat vault over it. So the
//! hole in the land is each triangle less the cells it meets, and the tunnel's
//! own walls are their polygons less what lies over the land: both are
//! [`less`] and [`within`], and both cut along the same planes, which is why
//! no gap is left between them.

use bevy::math::{DVec2, DVec3};

/// How near a plane counts as on it (m).
const ON: f64 = 1e-6;
/// The smallest piece worth keeping (m²): a sliver a hair wide.
const SLIVER: f64 = 1e-7;

/// A corner of a polygon, with what runs evenly across its face.
#[derive(Clone, Copy, Debug)]
pub(super) struct Corner {
    pub at: DVec3,
    pub normal: DVec3,
    /// Daylight, then two numbers of whoever draws it.
    pub has: [f64; 3],
}

impl Corner {
    pub fn new(at: DVec3, normal: DVec3, has: [f64; 3]) -> Self {
        Self { at, normal, has }
    }

    /// One of the land's, which is given its looks by the triangle it is cut
    /// from.
    pub fn bare(at: DVec3) -> Self {
        Self::new(at, DVec3::Y, [1.0, 0.0, 0.0])
    }

    fn toward(&self, to: &Self, share: f64) -> Self {
        Self {
            at: self.at.lerp(to.at, share),
            normal: self.normal.lerp(to.normal, share),
            has: [0, 1, 2].map(|n| self.has[n] + (to.has[n] - self.has[n]) * share),
        }
    }
}

pub(super) type Poly = Vec<Corner>;

/// Twice the area of `poly` as a vector along the way it faces.
pub(super) fn facing(poly: &[Corner]) -> DVec3 {
    let Some(first) = poly.first() else {
        return DVec3::ZERO;
    };
    poly.windows(2)
        .map(|run| (run[0].at - first.at).cross(run[1].at - first.at))
        .sum()
}

fn is_sliver(poly: &[Corner]) -> bool {
    poly.len() < 3 || facing(poly).length_squared() < (2.0 * SLIVER).powi(2)
}

/// A half of space: where `out · p` is no more than `far`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Half {
    pub out: DVec3,
    pub far: f64,
}

impl Half {
    /// Left of the upright plane through the plan's line from `a` to `b`, the
    /// plan's corners going round so that the inside is there.
    pub fn beside(a: DVec2, b: DVec2) -> Self {
        let out = -(b - a).perp().normalize_or_zero();
        Self {
            out: DVec3::new(out.x, 0.0, out.y),
            far: out.dot(a),
        }
    }

    fn off(&self, p: DVec3) -> f64 {
        self.out.dot(p) - self.far
    }
}

/// The plane through three places, as a height over the plan:
/// `y = x·a + z·b + c`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slope(DVec3);

impl Slope {
    /// Through heights `y` over the plan's corners `at`; level at the lowest
    /// where those are one line.
    pub fn through(at: [DVec2; 3], y: [f64; 3]) -> Self {
        let (u, v) = (at[1] - at[0], at[2] - at[0]);
        let area = u.perp_dot(v);
        if area.abs() < 1e-12 {
            return Self(DVec3::new(0.0, 0.0, y[0].min(y[1]).min(y[2])));
        }
        let (du, dv) = (y[1] - y[0], y[2] - y[0]);
        let a = (du * v.y - dv * u.y) / area;
        let b = (dv * u.x - du * v.x) / area;
        Self(DVec3::new(a, b, y[0] - a * at[0].x - b * at[0].y))
    }

    pub fn at(&self, p: DVec2) -> f64 {
        self.0.dot(p.extend(1.0))
    }

    /// What lies under it.
    pub fn under(&self) -> Half {
        let out = DVec3::new(-self.0.x, 1.0, -self.0.y);
        let long = out.length();
        Half {
            out: out / long,
            far: self.0.z / long,
        }
    }

    /// What lies over it.
    pub fn over(&self) -> Half {
        let under = self.under();
        Half {
            out: -under.out,
            far: -under.far,
        }
    }

    /// The same, `by` metres higher.
    pub fn raised(&self, by: f64) -> Self {
        Self(self.0 + DVec3::Z * by)
    }
}

/// `poly` in two: what lies in `half`, and what does not.
fn split(poly: &[Corner], half: &Half) -> (Poly, Poly) {
    let off: Vec<f64> = poly.iter().map(|c| half.off(c.at)).collect();
    if off.iter().all(|&d| d <= ON) {
        return (poly.to_vec(), Vec::new());
    }
    if off.iter().all(|&d| d >= -ON) {
        return (Vec::new(), poly.to_vec());
    }
    let (mut kept, mut cut) = (Vec::new(), Vec::new());
    for n in 0..poly.len() {
        let next = (n + 1) % poly.len();
        let (a, b) = (off[n], off[next]);
        if a <= ON {
            kept.push(poly[n]);
        }
        if a >= -ON {
            cut.push(poly[n]);
        }
        if (a < -ON && b > ON) || (a > ON && b < -ON) {
            let corner = poly[n].toward(&poly[next], a / (a - b));
            kept.push(corner);
            cut.push(corner);
        }
    }
    (kept, cut)
}

/// What of `poly` lies in all of `halves`.
pub(super) fn within(poly: &[Corner], halves: &[Half]) -> Option<Poly> {
    let mut left = poly.to_vec();
    for half in halves {
        left = split(&left, half).0;
        if left.len() < 3 {
            return None;
        }
    }
    (!is_sliver(&left)).then_some(left)
}

/// `poly` less what of it lies in all of `halves`; what that was, where
/// anything did. Whole into `out`, where nothing did.
pub(super) fn less(poly: Poly, halves: &[Half], out: &mut Vec<Poly>) -> Option<Poly> {
    let Some(taken) = within(&poly, halves) else {
        out.push(poly);
        return None;
    };
    let mut left = poly;
    for half in halves {
        let (inside, outside) = split(&left, half);
        if !is_sliver(&outside) {
            out.push(outside);
        }
        left = inside;
    }
    Some(taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(side: f64) -> Poly {
        [[0.0, 0.0], [0.0, side], [side, side], [side, 0.0]]
            .map(|[x, z]| Corner::bare(DVec3::new(x, 1.0, z)))
            .to_vec()
    }

    fn area(polys: &[Poly]) -> f64 {
        polys.iter().map(|p| facing(p).length() / 2.0).sum()
    }

    /// A post through a floor: what is left and what was in it are the floor.
    #[test]
    fn a_floor_less_a_post_is_all_but_the_post() {
        let plan = [
            DVec2::new(1.0, 1.0),
            DVec2::new(3.0, 1.0),
            DVec2::new(1.0, 2.0),
        ];
        let halves = |top: f64| {
            let turn = (plan[1] - plan[0]).perp_dot(plan[2] - plan[0]);
            assert!(turn > 0.0);
            vec![
                Half::beside(plan[0], plan[1]),
                Half::beside(plan[1], plan[2]),
                Half::beside(plan[2], plan[0]),
                Slope::through(plan, [0.0; 3]).over(),
                Slope::through(plan, [top; 3]).under(),
            ]
        };
        let mut left = Vec::new();
        let taken = less(square(4.0), &halves(2.0), &mut left).expect("the post meets it");
        assert!((area(&[taken]) - 1.0).abs() < 1e-9);
        assert!((area(&left) - 15.0).abs() < 1e-9, "{}", area(&left));
        assert!(left.iter().all(|p| facing(p).y > 0.0), "it still faces up");
        // A post that ends under the floor leaves it in one piece.
        let mut whole = Vec::new();
        assert!(less(square(4.0), &halves(0.5), &mut whole).is_none());
        assert_eq!((whole.len(), whole[0].len()), (1, 4));
    }

    /// A slope goes through the places it was laid through.
    #[test]
    fn a_slope_is_where_its_corners_are() {
        let plan = [
            DVec2::new(2.0, 0.0),
            DVec2::new(0.0, 5.0),
            DVec2::new(-3.0, 1.0),
        ];
        let slope = Slope::through(plan, [1.0, 4.0, -2.0]);
        for (at, y) in plan.into_iter().zip([1.0, 4.0, -2.0]) {
            assert!((slope.at(at) - y).abs() < 1e-12);
            let p = DVec3::new(at.x, y + 0.5, at.y);
            assert!(slope.over().off(p) < 0.0 && slope.under().off(p) > 0.0);
            assert!(slope.raised(0.5).under().off(p).abs() < 1e-12);
        }
    }
}
