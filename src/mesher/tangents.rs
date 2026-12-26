//! Tangents for the parts of the world: mikktspace's sums without its search
//! (#2067).
//!
//! A bumpy surface is lit in a frame of its own at every vertex, and the
//! tangent is one axis of it. Bevy's `Mesh::generate_tangents` runs mikktspace,
//! which first has to find out, for any mesh at all, which faces belong
//! together: it sorts every edge, pairs neighbours and walks each vertex's
//! faces into groups. That search was 95 % of what shaping a part cost - 13.2
//! of 14.0 seconds for the 14,404 different parts of the catalogue, half of
//! them for a first result nobody read - and in the browser nine tenths of the
//! time a planted world took to build (2026-12-24). The ground went the same
//! way before (#1904, `terrain::tangents`).
//!
//! What a part needs of it is short:
//!
//! 1. **Vertices at one place are one.** Two with the same position, normal and
//!    UV share a tangent, however often a mesher wrote them down.
//! 2. **Each face adds its own**, laid into the vertex's tangent plane and
//!    weighted by the face's angle there, to the vertices it touches.
//! 3. **Mirrored faces are kept apart.** Where a mapping turns over at a seam,
//!    the faces left and right of it have opposite handedness; a vertex takes
//!    the sum of those that agree with the last face that names it, which is
//!    the one whose answer Bevy keeps.
//!
//! That is mikktspace's own arithmetic ([`super::tangent_sums`], which the
//! ground's tangents are made of too). What is left out is its rule that two fans of faces meeting in
//! nothing but a point stay apart. The tests below hold the two against each
//! other on every kind of part.

use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::platform::collections::HashMap;
use bevy::platform::hash::FixedHasher;
use bevy::prelude::*;

use super::tangent_sums::{add, dot, face_frame, normalised, off_normal, scale, signed, sub};

/// Give `mesh` its tangents. A mesh without the positions, normals and UVs they
/// are made of, or not made of triangles, is left as it is: it is drawn without
/// a normal map, as Bevy draws any mesh without them.
///
/// Call it once, last: every pass that moves a vertex or a UV makes it stale.
pub(crate) fn generate(mesh: &mut Mesh) {
    let Some(tangents) = of(mesh) else {
        return;
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
}

/// The tangents [`generate`] writes, or `None` for a mesh it leaves alone.
fn of(mesh: &Mesh) -> Option<Vec<[f32; 4]>> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let floats3 = |id| match mesh.attribute(id) {
        Some(VertexAttributeValues::Float32x3(values)) => Some(values.as_slice()),
        _ => None,
    };
    let positions = floats3(Mesh::ATTRIBUTE_POSITION)?;
    let normals = floats3(Mesh::ATTRIBUTE_NORMAL)?;
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        return None;
    };
    if normals.len() != positions.len() || uvs.len() != positions.len() {
        return None;
    }
    let faces: Vec<[usize; 3]> = match mesh.indices() {
        Some(Indices::U32(at)) => at
            .as_chunks::<3>()
            .0
            .iter()
            .map(|face| face.map(|i| i as usize))
            .collect(),
        Some(Indices::U16(at)) => at
            .as_chunks::<3>()
            .0
            .iter()
            .map(|face| face.map(usize::from))
            .collect(),
        None => (0..positions.len() / 3)
            .map(|f| [3 * f, 3 * f + 1, 3 * f + 2])
            .collect(),
    };
    Some(sum(positions, normals, uvs, &faces))
}

/// What the faces of one handedness have added up to at a place.
type Sides = [[f32; 3]; 2];

fn sum(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    faces: &[[usize; 3]],
) -> Vec<[f32; 4]> {
    let place = places(positions, normals, uvs);
    let mut sums: Vec<Sides> = vec![[[0.0; 3]; 2]; positions.len()];
    // The handedness of the last face to name each vertex, and that face's own
    // tangent: what is left where the faces round a point cancel out.
    let mut last: Vec<Option<(bool, [f32; 3])>> = vec![None; positions.len()];
    for face in faces {
        let v = face.map(|i| positions[i]);
        let (s, t, preserving) = face_frame(v, face.map(|i| uvs[i]));
        // A face with no area, or whose UVs have none, points nowhere.
        if dot(s, s) <= 0.0 || dot(t, t) <= 0.0 {
            continue;
        }
        let s = signed(s, preserving);
        for corner in 0..3 {
            let at = face[corner];
            let n = normals[at];
            let mine = normalised(off_normal(s, n));
            let edge = |to: usize| normalised(off_normal(sub(v[to], v[corner]), n));
            let (next, prev) = (edge((corner + 1) % 3), edge((corner + 2) % 3));
            let angle = dot(next, prev).clamp(-1.0, 1.0).acos();
            let side = &mut sums[place[at] as usize][usize::from(preserving)];
            *side = add(*side, scale(angle, mine));
            last[at] = Some((preserving, mine));
        }
    }
    (0..positions.len())
        .map(|at| {
            let (preserving, mine) = last[at].unwrap_or((false, [0.0; 3]));
            let total = sums[place[at] as usize][usize::from(preserving)];
            let [x, y, z] = [total, mine]
                .into_iter()
                .find(|&a| dot(a, a) > 1e-12)
                .map_or_else(|| across(normals[at]), normalised);
            // Bevy flips mikktspace's sign to its own handedness.
            [x, y, z, if preserving { -1.0 } else { 1.0 }]
        })
        .collect()
}

/// For every vertex, the first one at its place: with the same position, normal
/// and UV.
fn places(positions: &[[f32; 3]], normals: &[[f32; 3]], uvs: &[[f32; 2]]) -> Vec<u32> {
    let mut first: HashMap<[u32; 8], u32> =
        HashMap::with_capacity_and_hasher(positions.len(), FixedHasher);
    positions
        .iter()
        .zip(normals)
        .zip(uvs)
        .enumerate()
        .map(|(at, (([px, py, pz], [nx, ny, nz]), [u, v]))| {
            // `+ 0.0` makes -0.0 and 0.0, which are the same place, one key.
            let key = [px, py, pz, nx, ny, nz, u, v].map(|c| (c + 0.0).to_bits());
            *first.entry(key).or_insert(at as u32)
        })
        .collect()
}

/// Some direction across the normal `n`: for a vertex no face gives one to.
fn across(n: [f32; 3]) -> [f32; 3] {
    let n = Vec3::from(n).normalize_or(Vec3::Y);
    n.any_orthonormal_vector().to_array()
}

#[cfg(test)]
mod tests {
    use bevy::mesh::PlaneMeshBuilder;

    use super::*;
    use crate::mesher::build_primitive_mesh;
    use crate::pds::generator::{UvMapping, primitive_kind_tags};
    use crate::pds::{Fp, Fp2, Fp3, Generator, GeneratorKind};

    /// How a mesh's tangents stand against the ones Bevy would have made.
    #[derive(Default, Debug)]
    struct Against {
        corners: usize,
        /// Turned the same way and within a degree.
        same: usize,
        /// The other handedness: a bump would read as a dent.
        mirrored: usize,
        /// The same handedness, more than ten degrees apart.
        turned: usize,
    }

    impl Against {
        fn share(&self, of: usize) -> f32 {
            of as f32 / self.corners.max(1) as f32
        }
        fn add(&mut self, other: &Self) {
            self.corners += other.corners;
            self.same += other.same;
            self.mirrored += other.mirrored;
            self.turned += other.turned;
        }
    }

    fn tangents(mesh: &Mesh) -> &[[f32; 4]] {
        match mesh.attribute(Mesh::ATTRIBUTE_TANGENT) {
            Some(VertexAttributeValues::Float32x4(values)) => values,
            _ => panic!("no tangents"),
        }
    }

    /// Corner by corner: only where a corner is drawn does its tangent count.
    /// A corner of a face without area or texture is not.
    fn against_mikktspace(mesh: &Mesh) -> Against {
        let mut theirs = mesh.clone();
        theirs.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
        theirs.generate_tangents().expect("a mesh with UVs");
        let (ours, theirs) = (tangents(mesh), tangents(&theirs));
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let at = at.as_float3().unwrap();
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no UVs");
        };
        let corners: Vec<usize> = match mesh.indices() {
            Some(indices) => indices.iter().collect(),
            None => (0..at.len()).collect(),
        };
        let mut found = Against::default();
        for face in corners.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|i| Vec3::from(at[i]));
            let [ua, ub, uc] = face.map(|i| Vec2::from(uv[i]));
            if (b - a).cross(c - a).length() < 1e-7 || (ub - ua).perp_dot(uc - ua).abs() < 1e-7 {
                continue;
            }
            for &i in face {
                let (o, t) = (Vec4::from(ours[i]), Vec4::from(theirs[i]));
                assert!(o.is_finite(), "a tangent that is no direction: {o}");
                let apart = o.truncate().dot(t.truncate()).clamp(-1.0, 1.0).acos();
                found.corners += 1;
                if o.w != t.w {
                    found.mirrored += 1;
                } else if apart > 10f32.to_radians() {
                    found.turned += 1;
                } else if apart <= 1f32.to_radians() {
                    found.same += 1;
                }
            }
        }
        found
    }

    /// Every kind of part as it comes, bent and tapered, cut open, and under
    /// each way of laying a texture on it.
    fn parts() -> Vec<(String, GeneratorKind)> {
        let mut out = Vec::new();
        for tag in primitive_kind_tags() {
            let plain = GeneratorKind::default_primitive_for_tag(tag).expect("a default");
            let mut bent = plain.clone();
            let torture = bent.torture_mut().expect("a primitive");
            torture.twist = Fp(0.7);
            torture.taper = Fp2([0.35, 0.2]);
            torture.bend = Fp3([0.2, 0.0, 0.1]);
            let mut cut = plain.clone();
            let torture = cut.torture_mut().expect("a primitive");
            torture.path_cut = Fp2([0.1, 0.8]);
            torture.hollow = Fp(0.5);
            for (how, kind) in [("plain", plain), ("bent", bent), ("cut", cut)] {
                for mapping in [
                    None,
                    Some(UvMapping::Box),
                    Some(UvMapping::Cylindrical),
                    Some(UvMapping::PlanarY),
                ] {
                    let mut kind = kind.clone();
                    kind.common_mut().expect("a primitive").uv_mapping = mapping;
                    out.push((format!("{tag} {how} {mapping:?}"), kind));
                }
            }
        }
        out
    }

    /// The two methods agree on all but a sliver of what is drawn: on every
    /// kind of part, whatever is done to it. What is left are points where fans
    /// of faces meet in nothing but a corner, which mikktspace keeps apart and
    /// this adds up - the tip of a dome seen from above, a cap's rim - and
    /// corners where a mapping folds: Bevy keeps the answer of the last face
    /// that names a corner even where that face has no area, this the last one
    /// that is drawn.
    #[test]
    fn every_kind_of_part_takes_mikktspaces_tangents() {
        let mut all = Against::default();
        for (name, kind) in parts() {
            let found = against_mikktspace(&build_primitive_mesh(&kind).mesh);
            assert!(
                found.share(found.turned) < 0.2,
                "{name} is lit from elsewhere: {found:?}"
            );
            all.add(&found);
        }
        assert!(all.corners > 400_000, "{all:?}");
        assert!(all.share(all.same) > 0.99, "{all:?}");
        assert!(all.share(all.mirrored) < 0.001, "{all:?}");
        assert!(all.share(all.turned) < 0.002, "{all:?}");
    }

    /// And on what the catalogue is really made of, a twenty-fifth of its
    /// 14,500 different parts.
    #[test]
    fn the_catalogues_parts_take_mikktspaces_tangents() {
        let mut all = Against::default();
        let mut seen = std::collections::HashSet::new();
        for entry in crate::catalogue::ENTRIES {
            let mut stack = vec![entry.build("did:test:tangents")];
            while let Some(Generator { kind, children, .. }) = stack.pop() {
                stack.extend(children);
                if !kind.is_primitive() || !seen.insert(format!("{kind:?}")) || seen.len() % 25 != 0
                {
                    continue;
                }
                let found = against_mikktspace(&build_primitive_mesh(&kind).mesh);
                assert!(
                    found.share(found.mirrored + found.turned) < 0.1,
                    "a {} of {} is lit from elsewhere: {found:?}",
                    kind.kind_tag(),
                    entry.slug()
                );
                all.add(&found);
            }
        }
        assert!(all.corners > 300_000, "{all:?}");
        assert!(all.share(all.same) > 0.995, "{all:?}");
        assert!(all.share(all.mirrored + all.turned) < 0.001, "{all:?}");
    }

    /// A mesh this module cannot read keeps what it has: no tangents.
    #[test]
    fn a_mesh_without_uvs_is_left_alone() {
        let mut mesh: Mesh = PlaneMeshBuilder::default().into();
        mesh.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        generate(&mut mesh);
        assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
    }
}
