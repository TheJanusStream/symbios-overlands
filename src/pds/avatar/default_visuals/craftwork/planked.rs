//! A swept hull in courses: shell over shell through the same stations, each
//! a little prouder than the one above it and beginning a little lower.
//!
//! That is how a clinker hull is laid, and it is also the only way to draw a
//! line along a swept hull that cannot leave it: a Spine is splined between
//! its stations, so a strip laid from station to station sinks into the
//! planking wherever the hull turns fast, while a shell through the same
//! stations follows it exactly. A painted cove line, a strake with its lap, a
//! boot top and the bottom paint are all one [`course`] each, one draw for
//! both sides of the craft.

use bevy::math::Vec3;

use crate::pds::generator::Generator;
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::Fp3;
use crate::world_builder::{SpineStation, spine_stations};

use super::super::common::{id_quat, prim, sweep, with_cut};

/// How many rings a course is drawn with from one station to the next.
pub(crate) const SAMPLES: u32 = 2;

/// How much of a shell is bored out: the most a sweep may be.
const HOLLOW: f32 = 0.95;

/// One course of a hull whose sections hang under `stations` - each a point
/// on the sheer line's middle and the half beam there - `section` times as
/// deep as they are wide.
///
/// It begins `from` turns under the deck edge (0 is the edge, 0.25 the keel)
/// and wraps the bottom from there to the other side, `proud` times the
/// hull's own size.
pub(crate) fn course(
    stations: &[([f32; 3], f32)],
    section: f32,
    proud: f32,
    from: f32,
    facets: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let path: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&([x, y, z], r)| ([x, y / section, z], r * proud))
        .collect();
    let mut node = prim(
        with_cut(
            sweep(&path, facets, SAMPLES, material),
            [0.5 + from, 1.0 - from],
            [0.0, 1.0],
            HOLLOW,
        ),
        [0.0; 3],
        id_quat(),
    );
    node.transform.scale = Fp3([1.0, section, 1.0]);
    node
}

/// The planking as the courses draw it, for what is fitted to it: a figure on
/// the bows, a port, a fender, the board across the stern.
///
/// The rings of a sweep stand square to its path, so where the sheer rises
/// they lean, and a point under the deck edge belongs to a ring that stands
/// some way off along her. Read off the plan at its own station instead, a
/// point on a bow lies up to a centimetre inside the planking.
pub(crate) struct Skin {
    rings: Vec<SpineStation>,
    section: f32,
}

impl Skin {
    /// The skin of the courses laid through `stations` at `section`.
    pub(crate) fn new(stations: &[([f32; 3], f32)], section: f32) -> Self {
        let path: Vec<(Vec3, f32)> = stations
            .iter()
            .map(|&([x, y, z], r)| (Vec3::new(x, y / section, z), r))
            .collect();
        Self {
            rings: spine_stations(&path, SAMPLES),
            section,
        }
    }

    /// The point `theta` radians down from the deck edge on `side`, at the
    /// station `z`, on a course that is `proud` times the hull's size.
    pub(crate) fn at(&self, z: f32, theta: f32, side: f32, proud: f32) -> Vec3 {
        let on = |ring: &SpineStation| {
            let r = ring.radius * proud;
            let up = Vec3::new(0.0, ring.tangent.z, -ring.tangent.y);
            let p = ring.pos + Vec3::X * side * r * theta.cos() - up * r * theta.sin();
            Vec3::new(p.x, p.y * self.section, p.z)
        };
        let points: Vec<Vec3> = self.rings.iter().map(on).collect();
        let pair = points
            .windows(2)
            .find(|pair| z <= pair[1].z)
            .unwrap_or(&points[points.len() - 2..]);
        let (a, b) = (pair[0], pair[1]);
        a.lerp(b, ((z - a.z) / (b.z - a.z).max(1e-6)).clamp(0.0, 1.0))
    }

    /// The height over the point `x` to the side at the station `z` of a
    /// crown laid through the same stations, which is what a deck is: the
    /// squashed upper half of a sweep, whose rings lean the more the flatter
    /// it is drawn.
    pub(crate) fn over(&self, x: f32, z: f32) -> f32 {
        let on = |ring: &SpineStation| {
            let h = (ring.radius * ring.radius - x * x).max(0.0).sqrt();
            [
                ring.pos.z - ring.tangent.y * h,
                (ring.pos.y + ring.tangent.z * h) * self.section,
            ]
        };
        let points: Vec<[f32; 2]> = self.rings.iter().map(on).collect();
        let near = |a: &[f32; 2], b: &[f32; 2]| (a[0] - z).abs().total_cmp(&(b[0] - z).abs());
        points
            .windows(2)
            .filter(|p| (p[0][0] - z) * (p[1][0] - z) <= 0.0)
            .map(|p| p[0][1] + (p[1][1] - p[0][1]) * (z - p[0][0]) / (p[1][0] - p[0][0]))
            .filter(|y| y.is_finite())
            .reduce(f32::max)
            // Past either end of her, the end's own height.
            .unwrap_or_else(|| points.iter().copied().min_by(near).map_or(0.0, |p| p[1]))
    }

    /// The first ring's middle, `d` ahead along her own path: where the
    /// after ends of the courses are, and so where a board across them is.
    pub(crate) fn stern(&self, d: f32) -> [f32; 3] {
        let p = self.rings[0].pos + self.rings[0].tangent * d;
        [p.x, p.y * self.section, p.z]
    }

    /// The point `x` to the side and `y` up on the plane that the after ends
    /// of the courses lie in, moved `d` ahead, and the way it looks aft.
    pub(crate) fn across_stern(&self, x: f32, y: f32, d: f32) -> (Vec3, Vec3) {
        let along = self.rings[0].tangent;
        let [_, my, mz] = self.stern(d);
        let z = mz - (y - my) / self.section * along.y / along.z;
        let out = -Vec3::new(0.0, along.y / self.section, along.z);
        (Vec3::new(x, y, z), out.normalize_or(Vec3::NEG_Z))
    }

    /// The point `f` of the way down the flared side of a hull swept with
    /// three facets - a junk's, a scow's - from the deck edge to the chine,
    /// and the way that side looks there.
    pub(crate) fn flank(&self, z: f32, f: f32, side: f32) -> (Vec3, Vec3) {
        let down = |z: f32, f: f32| {
            let edge = self.at(z, 0.0, side, 1.0);
            edge.lerp(self.at(z, std::f32::consts::FRAC_PI_3, side, 1.0), f)
        };
        let ahead = down(z + 0.02, f) - down(z - 0.02, f);
        let out = ahead.cross(down(z, 1.0) - down(z, 0.0));
        (
            down(z, f),
            (out * (out.x * side).signum()).normalize_or(Vec3::X * side),
        )
    }
}
