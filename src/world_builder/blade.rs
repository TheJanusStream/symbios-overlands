//! The arched blade an L-system prop can be (#2157): a long leaf that comes
//! up out of the stem, bends over by its own weight and is folded along its
//! midrib, as maize, banana and agave carry them.
//!
//! A flat card cannot be such a leaf. Two cards one after the other break at
//! the joint, and a texture cut out of a card costs the graphics card every
//! pixel it throws away; the blade's outline is its mesh, and its material
//! can be a plain colour.
//!
//! One mesh serves every blade. It is a metre wide and a metre long along its
//! arch, and a grammar's `~(id, width, length, arch)` stretches it: the third
//! number is how far it arches in metres, so `arch` = `length` is a tip that
//! hangs, a third of that a leaf that only leans, and 0 a flat one.
//!
//! It is drawn from both sides by triangles of its own for each: a plain
//! material shows a face from its front only.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Along the blade: where a row stands (0 the foot, 1 the tip) and how wide
/// the blade is there. The tip is a point.
const ROWS: [(f32, f32); 5] = [
    (0.0, 0.30),
    (0.16, 0.82),
    (0.36, 1.0),
    (0.6, 0.8),
    (0.82, 0.42),
];

/// How many triangles a blade is: two sides, each of two halves, each a strip
/// of quads and the triangle at the tip.
pub(super) const TRIANGLES: u64 = 2 * 2 * (2 * (ROWS.len() as u64 - 1) + 1);

/// How far the tip has turned over from the foot at an arch of 1 (radians).
const TURNED: f32 = 1.55;

/// How far the edges stand above the midrib where the blade is widest.
const FOLD: f32 = 0.06;

/// How dark the foot is against the rest of the blade: little light gets
/// down to it.
const FOOT_SHADE: f32 = 0.62;

/// Where the midrib is at `t` of its length, and which way is up there. The
/// blade grows along +Y and arches toward +Z: a grammar that leans it out
/// from a stem with `&` lets it fall away from the stem.
fn midrib(t: f32) -> (Vec3, Vec3) {
    // The bend grows toward the tip, where the blade is thin. Summed over
    // short steps; the integral has no closed form.
    const STEPS: usize = 24;
    let turn = |s: f32| TURNED * s * s.sqrt();
    let (mut y, mut z) = (0.0, 0.0);
    for i in 0..STEPS {
        let s = t * (i as f32 + 0.5) / STEPS as f32;
        y += turn(s).cos() * t / STEPS as f32;
        z += turn(s).sin() * t / STEPS as f32;
    }
    let here = turn(t);
    (
        Vec3::new(0.0, y, z),
        Vec3::new(0.0, here.sin(), -here.cos()),
    )
}

/// The left edge, the midrib and the right edge of a row.
fn row((t, wide): (f32, f32)) -> [Vec3; 3] {
    let (rib, up) = midrib(t);
    let edge = rib + up * (FOLD * wide);
    let aside = Vec3::X * (0.5 * wide);
    [edge - aside, rib, edge + aside]
}

/// The points a check of a plant measures a blade by.
pub fn outline() -> Vec<[f32; 3]> {
    ROWS.into_iter()
        .flat_map(row)
        .chain([midrib(1.0).0])
        .map(|at| at.to_array())
        .collect()
}

/// The blade, a metre by a metre at an arch of 1.
pub(super) fn mesh() -> Mesh {
    let (mut positions, mut colors, mut uvs, mut indices) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Each half has corners of its own, so the fold is a crease; and each
    // side has, so its light is its own.
    for (half, under) in [(0, false), (1, false), (0, true), (1, true)] {
        let first = positions.len() as u32;
        for at in ROWS {
            let (t, wide) = at;
            let points = row(at);
            for corner in [half, half + 1] {
                positions.push(points[corner]);
                uvs.push([0.5 + (corner as f32 - 1.0) * 0.5 * wide, 1.0 - t]);
                let light = FOOT_SHADE + (1.0 - FOOT_SHADE) * (t * 3.0).min(1.0);
                // The midrib is a little paler than the blade.
                let light = if corner == 1 { light } else { light * 0.9 };
                colors.push([light, light, light, 1.0]);
            }
        }
        positions.push(midrib(1.0).0);
        uvs.push([0.5, 0.0]);
        colors.push([1.0; 4]);
        let last = first + 2 * (ROWS.len() as u32 - 1);
        let faces = (first..last)
            .step_by(2)
            .flat_map(|r| [[r, r + 2, r + 3], [r, r + 3, r + 1]])
            .chain([[last, last + 2, last + 1]]);
        for [a, b, c] in faces {
            indices.extend(if under { [a, c, b] } else { [a, b, c] });
        }
    }
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for face in indices.as_chunks::<3>().0 {
        let [a, b, c] = face.map(|k| positions[k as usize]);
        // Weighed by the area, as the cross product comes.
        let out = (b - a).cross(c - a);
        for &corner in face {
            normals[corner as usize] += out;
        }
    }
    let normals: Vec<[f32; 3]> = normals
        .into_iter()
        .map(|n| n.normalize_or(Vec3::Y).to_array())
        .collect();
    let positions: Vec<[f32; 3]> = positions.into_iter().map(|at| at.to_array()).collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blade_is_the_triangles_it_is_counted_as() {
        let mesh = mesh();
        assert_eq!(mesh.indices().unwrap().len() as u64 / 3, TRIANGLES);
        assert_eq!(mesh.count_vertices(), 4 * (2 * ROWS.len() + 1));
    }

    #[test]
    fn a_blade_arches_over_and_keeps_its_length() {
        let points = outline();
        let tip = points[points.len() - 1];
        assert!(tip[2] > 0.45, "the tip hangs out: {tip:?}");
        assert!((0.5..0.85).contains(&tip[1]), "and has come over: {tip:?}");
        let rib: Vec<Vec3> = (0..=40).map(|i| midrib(i as f32 / 40.0).0).collect();
        let long: f32 = rib.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!((long - 1.0).abs() < 0.01, "{long}");
    }

    /// Its upper side is lit by the sky and its underside is not: the two
    /// halves of the vertices look opposite ways, point by point.
    #[test]
    fn a_blade_has_an_upper_side_and_an_underside() {
        let mesh = mesh();
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|n| n.as_float3())
            .unwrap();
        let (upper, under) = normals.split_at(normals.len() / 2);
        for (up, down) in upper.iter().zip(under) {
            assert!(up[2] < 0.0 || up[1] > 0.5, "{up:?}");
            assert!((0..3).all(|axis| (up[axis] + down[axis]).abs() < 1e-4));
        }
    }
}
