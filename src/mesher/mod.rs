//! Parametric primitive meshing and CPU-side vertex torture.
//!
//! Every parametric primitive `GeneratorKind` variant (Cuboid / Sphere /
//! Cylinder / Capsule / Cone / Torus / Plane / Tetrahedron / Tube / Bevel /
//! Wedge / Helix / Superellipsoid / Spine / Lathe / BlobGroup) routes through
//! [`build_primitive_mesh`] to
//! produce a Bevy `Mesh`. When the variant's
//! [`TortureParams`](crate::pds::TortureParams) are non-identity,
//! [`apply_vertex_torture`] mutates the mesh's `ATTRIBUTE_POSITION` buffer
//! (and re-derives normals from the deformation's Jacobian) before it lands
//! in `Assets<Mesh>`, so the visible geometry and the Avian collider stay in
//! lock-step.
//!
//! The tortured-collider path swaps the fast analytical collider (e.g.
//! `Collider::cuboid`) for a convex hull built from the mutated mesh - the
//! analytic shape would cut corners on a twisted/bent primitive, leaving the
//! visual mesh penetrating the world while the collider sits undisturbed.
//! Trimesh colliders are avoided for now because Avian rejects them on
//! dynamic rigid bodies; a child prim that later gains a dynamic body
//! trait would panic the physics step otherwise.

mod base;
mod blob;
mod colliders;
mod cuts;
mod faces;
mod prisms;
mod shapes;
mod split;
mod superellipsoid;
mod sweeps;
pub(crate) mod tangent_sums;
pub(crate) mod tangents;
mod torture;
mod uv;

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::pds::GeneratorKind;
use crate::pds::generator::{FaceKey, UvMapping};

use colliders::convex_hull;
pub use faces::{FaceTable, PrimMesh};
pub(crate) use shapes::prim_parts;
pub use split::{FacePlan, build_primitive_groups, group_material, plan_faces};
pub(crate) use sweeps::{SpineStation, spine_stations};
use torture::{apply_vertex_torture, torture_of, torture_points};

/// Where every vertex of a primitive [`GeneratorKind`] is drawn, in its own
/// frame: the base mesh's positions through its vertex torture, and none of
/// the rest of a mesh (#1612).
///
/// The positions [`build_primitive_mesh`] draws, to the bit - its UV
/// projection can split a vertex but never moves one - at a fraction of its
/// cost, since the projection and the tangents after it are most of the work.
/// What a reader that only needs where a shape reaches asks: an avatar sizing
/// its collider to what it draws, measured every time its record is built; a
/// solid copy of a part whose mesh is cached; the catalogue's bounds.
pub fn primitive_points(kind: &GeneratorKind) -> Vec<Vec3> {
    let base = match prim_parts(kind) {
        Some(parts) => parts.shape.base_mesh(),
        // As `build_primitive_raw`'s defensive unit cube.
        None => faces::classified(
            Cuboid::new(1.0, 1.0, 1.0).mesh().build(),
            FaceKey::Wall,
            faces::box_face,
        ),
    };
    let mut points: Vec<Vec3> = match base.mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) => {
            positions.iter().map(|p| Vec3::from_array(*p)).collect()
        }
        _ => Vec::new(),
    };
    let torture = torture_of(kind);
    if !torture.is_identity() {
        torture_points(&mut points, torture);
    }
    points
}

/// Where a primitive [`GeneratorKind`] is drawn, as [`primitive_points`]
/// reads it but without building a swept shape's mesh: a Spine's or a
/// Lathe's every distinct vertex - its rings, its bore, the centres its caps
/// and its cut faces close on - laid round the mesher's own stations as the
/// mesher lays them (`sweeps::build_spine_mesh`, `sweeps::build_lathe_mesh`),
/// through the same vertex torture; any other shape's [`primitive_points`].
///
/// The same positions to the bit, and so the same extents, without the
/// normals, UVs and faces a swept shape's mesh carries: a reader of where a
/// shape reaches needs none of them. What a craft that measures itself every
/// time its record is built reads (the autogyro, #1624).
pub fn primitive_outline(kind: &GeneratorKind) -> Vec<Vec3> {
    let mut out = match kind {
        GeneratorKind::Spine {
            points,
            resolution,
            samples_per_segment,
            common,
        } => spine_outline(points, *resolution, *samples_per_segment, &common.torture),
        GeneratorKind::Lathe {
            points,
            resolution,
            smooth,
            common,
        } => lathe_outline(points, *resolution, *smooth, &common.torture),
        _ => return primitive_points(kind),
    };
    let torture = torture_of(kind);
    if !torture.is_identity() {
        torture_points(&mut out, torture);
    }
    out
}

/// A swept shape's kept angular range, as each swept mesher's shape reads
/// it: its path cut's, or the whole turn.
fn swept_arc(cuts: &crate::pds::TortureParams) -> (f32, f32) {
    if cuts.cuts_are_identity() {
        (0.0, std::f32::consts::TAU)
    } else {
        cuts::path_cut_angles(cuts)
    }
}

/// A Spine's distinct vertices, before its torture's deform: what
/// `sweeps::build_spine_mesh` lays.
fn spine_outline(
    points: &[crate::pds::generator::SpinePoint],
    resolution: u32,
    samples_per_segment: u32,
    cuts: &crate::pds::TortureParams,
) -> Vec<Vec3> {
    let (a0, a1) = swept_arc(cuts);
    // `build_spine_mesh`'s own parameters: its ring's angles, its bore, the
    // stations its path trim keeps.
    let res = resolution.clamp(3, 64);
    let open = (a1 - a0).abs() < std::f32::consts::TAU - 1e-3;
    let k = cuts.hollow.0.clamp(0.0, 0.99);
    let hollow = k > 1e-4;
    let points: Vec<(Vec3, f32)> = points
        .iter()
        .map(|p| (Vec3::from_array(p.position.0), p.radius.0))
        .collect();
    let all = sweeps::spine_stations(&points, samples_per_segment);
    let stations = &all[sweeps::kept_stations(&all, cuts.profile_cut.0[0], cuts.profile_cut.0[1])];
    let shells: &[f32] = if hollow { &[1.0, k] } else { &[1.0] };
    let mut out = Vec::with_capacity(stations.len() * (res as usize + 2) * shells.len());
    for (i, st) in stations.iter().enumerate() {
        for &scale in shells {
            for j in 0..=res {
                let (sn, cs) = (a0 + (a1 - a0) * (j as f32 / res as f32)).sin_cos();
                let dir = st.normal * cs + st.binormal * sn;
                out.push(st.pos + dir * (st.radius * scale));
            }
        }
        // A solid tube's caps close on its end stations' centres, and an
        // open one's cut faces on every station's.
        let end = i == 0 || i + 1 == stations.len();
        if !hollow && (end || open) {
            out.push(st.pos);
        }
    }
    out
}

/// A Lathe's distinct vertices, before its torture's deform: what
/// `sweeps::build_lathe_mesh` lays.
fn lathe_outline(
    points: &[crate::pds::generator::LathePoint],
    resolution: u32,
    smooth: bool,
    cuts: &crate::pds::TortureParams,
) -> Vec<Vec3> {
    let (a0, a1) = swept_arc(cuts);
    // `build_lathe_mesh`'s own parameters, as `build_spine_mesh`'s above.
    let segs = resolution.clamp(3, 128);
    let open = (a1 - a0).abs() < std::f32::consts::TAU - 1e-3;
    let k = cuts.hollow.0.clamp(0.0, 0.99);
    let hollow = k > 1e-4;
    let profile: Vec<(f32, f32)> = points.iter().map(|p| (p.radius.0, p.height.0)).collect();
    let stations = sweeps::trim_profile_stations(
        sweeps::lathe_stations(&profile, smooth),
        cuts.profile_cut.0[0],
        cuts.profile_cut.0[1],
    );
    let shells: &[f32] = if hollow { &[1.0, k] } else { &[1.0] };
    let mut out = Vec::with_capacity(stations.len() * (segs as usize + 2) * shells.len());
    for (i, st) in stations.iter().enumerate() {
        for &scale in shells {
            for j in 0..=segs {
                let (s, c) = (a0 + (a1 - a0) * (j as f32 / segs as f32)).sin_cos();
                out.push(Vec3::new(scale * st.x * c, st.y, scale * st.x * s));
            }
        }
        // A solid lathe's caps close on the axis at an end off it, and an
        // open one's cut faces at every station.
        let end = (i == 0 || i + 1 == stations.len()) && st.x > 1e-4;
        if !hollow && (end || open) {
            out.push(Vec3::new(0.0, st.y, 0.0));
        }
    }
    out
}

/// Every solid part of `tree` as the game collides with it, and where it
/// stands under the tree's own origin: what a physics test puts in a body's
/// way (#2074).
#[cfg(test)]
pub(crate) fn solid_parts(
    tree: &crate::pds::Generator,
) -> Vec<(bevy::prelude::Transform, avian3d::prelude::Collider)> {
    fn walk(
        node: &crate::pds::Generator,
        under: bevy::prelude::Transform,
        out: &mut Vec<(bevy::prelude::Transform, avian3d::prelude::Collider)>,
    ) {
        let at = under * bevy::prelude::Transform::from(&node.transform);
        if prim_parts(&node.kind).is_some_and(|parts| parts.solid)
            && let Some(collider) = collider_for_primitive(&node.kind)
        {
            out.push((at, collider));
        }
        for child in &node.children {
            walk(child, at, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, bevy::prelude::Transform::IDENTITY, &mut out);
    out
}

/// What the vehicle guards' touch helper reads a prim with
/// (`vehicles::common::touch`, #1393): the mesher's own
/// stations, deform rows and deform, rather than copies of them that could
/// drift from what is drawn.
#[cfg(test)]
pub(crate) mod for_touch {
    pub(crate) use super::shapes::DEFORM_ROWS;
    #[cfg(test)]
    pub(crate) use super::sweeps::trim_profile_stations;
    pub(crate) use super::sweeps::{SpineStation, kept_stations, lathe_stations, spine_stations};
    pub(crate) use super::torture::{Torture, deform_vertex, torture_of, undeform_vertex};

    /// `kind`'s base mesh as its mesher draws it before any deform: its
    /// vertices, and its triangles as three indices into them - what the
    /// vehicle guards' touch helper reads a prim by when it has no simpler
    /// solid of its own (#1577). Empty for a kind that is not a primitive.
    #[cfg(test)]
    pub(crate) fn base_mesh(
        kind: &crate::pds::GeneratorKind,
    ) -> (Vec<bevy::math::Vec3>, Vec<[usize; 3]>) {
        use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
        let Some(parts) = super::shapes::prim_parts(kind) else {
            return (Vec::new(), Vec::new());
        };
        let mesh = parts.shape.base_mesh().mesh;
        let points = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(pos)) => {
                pos.iter().map(|&p| bevy::math::Vec3::from(p)).collect()
            }
            _ => Vec::new(),
        };
        let indices: Vec<usize> = match mesh.indices() {
            Some(Indices::U32(v)) => v.iter().map(|&i| i as usize).collect(),
            Some(Indices::U16(v)) => v.iter().map(|&i| usize::from(i)).collect(),
            None => (0..points.len()).collect(),
        };
        let (triangles, _) = indices.as_chunks::<3>();
        (points, triangles.to_vec())
    }

    /// A Bevel's footprint as its mesher draws it, `(x, z)` round its middle
    /// counter-clockwise: the rounded rectangle of half-extents `hx` by `hz`
    /// whose upright corners `bevel` rounds in `segments` (#1577).
    #[cfg(test)]
    pub(crate) fn bevel_outline(
        hx: f32,
        hz: f32,
        bevel: f32,
        segments: u32,
    ) -> Vec<bevy::math::Vec2> {
        super::cuts::rounded_rect_profile(hx, hz, bevel, segments)
            .into_iter()
            .map(|point| bevy::math::Vec2::new(point.x, point.z))
            .collect()
    }
}

/// Build the parametric mesh for a primitive [`GeneratorKind`] variant and
/// apply vertex torture when non-trivial. Returns the raw `Mesh` plus the
/// face each triangle belongs to (#958); the caller registers the mesh in
/// `Assets<Mesh>` so a single mesh can be reused when a material cache hit
/// bypasses the allocation hot path.
///
/// Every pass below preserves triangle order and count, so the table the
/// mesher emitted still names the right triangles on return - see the
/// [`faces`] module docs for why that holds pass by pass.
pub fn build_primitive_mesh(kind: &GeneratorKind) -> PrimMesh {
    let mut built = build_primitive_raw(kind);
    let projection = projection_for(kind, kind.uv_mapping().unwrap_or_default());
    finish_uvs(&mut built.mesh, projection);
    built
}

/// Mesher output plus vertex torture - everything *before* the UV
/// projection, and before the tangents [`finish_uvs`] ends with.
///
/// Split out for the per-face group build (#959), which applies a
/// *different* projection per group and so cannot start from a mesh that
/// has already been projected once.
fn build_primitive_raw(kind: &GeneratorKind) -> PrimMesh {
    let mut built = match prim_parts(kind) {
        Some(parts) => parts.shape.base_mesh(),
        // Non-primitive kinds never reach here on the spawn path (the
        // router gates on the variant list); a defensive unit cube keeps a
        // stray caller rendering something visible.
        None => faces::classified(
            Cuboid::new(1.0, 1.0, 1.0).mesh().build(),
            FaceKey::Wall,
            faces::box_face,
        ),
    };
    let torture = torture_of(kind);
    if !torture.is_identity() {
        apply_vertex_torture(&mut built.mesh, torture);
    }
    built
}

/// Apply a projection to a raw mesh, if any, and give it its tangents: here and
/// nowhere before, since every earlier pass would make them stale (#2067).
///
/// Metre-scale UVs for the kinds whose stock parameterisation lays one tile
/// across each face regardless of that face's size (#934). Runs *after*
/// torture so the projection follows the deformed surface. A projection can
/// split vertices, so the tangents come after it.
fn finish_uvs(mesh: &mut Mesh, projection: Option<UvMapping>) {
    if let Some(mapping) = projection {
        uv::reproject_mesh(mesh, mapping);
    }
    crate::mesher::tangents::generate(mesh);
}

/// Which projection to bake over a primitive's mesh for a given mapping
/// choice, or `None` to keep the mesher's own parameterisation.
///
/// The flat-faced family (Cuboid / Wedge / Bevel / Tetrahedron /
/// Superellipsoid) defaults to [`UvMapping::Box`] because their stock
/// parameterisations - Bevy's for the plain box, the swept rectangular
/// profile once a cut is active, hand-rolled per-face quads for the prisms -
/// all lay exactly one tile across *each face*, so an 8 × 4 × 0.35 wall slab
/// would wear one tile on the 8 × 4 face and another crammed into the
/// 0.35 × 4 end (#934). Box projection fixes every one of them the same way
/// and makes a kind's two meshers agree as a side effect.
///
/// Two mappings never project:
///
/// * [`UvMapping::Fit`] *is* "keep the mesher's own parameterisation" - the
///   default for `Plane` (an alpha card must span its quad exactly once) and
///   for the revolved family, whose analytic mappings follow their shape's
///   own topology and beat any projection (#935 / #938). An author who
///   nonetheless picks a projection on a revolved prim now gets it - that is
///   what makes a per-face mapping override meaningful on a cylinder.
/// * `BlobGroup`, whatever its mapping: surface nets has no analytic
///   parameterisation at all, so its *mesher* consumes the mapping
///   internally (`build_blob_mesh` → `project_uvs`) and projecting again
///   here would lay the pattern on twice.
///
/// UVs must stay a pure function of geometry: [`prim_geometry_fingerprint`]
/// drops the material from the mesh cache key, so anything material-derived
/// here would silently serve one prop's UVs to another.
///
/// [`prim_geometry_fingerprint`]: crate::world_builder::prim_cache::prim_geometry_fingerprint
fn projection_for(kind: &GeneratorKind, mapping: UvMapping) -> Option<UvMapping> {
    if matches!(kind, GeneratorKind::BlobGroup { .. }) || mapping == UvMapping::Fit {
        return None;
    }
    Some(mapping)
}

/// The faces a primitive currently presents, in mesh-emission order.
///
/// The editor's face picker lists these, and an override addressing a key
/// absent here is *dormant* rather than invalid - restoring the cut that
/// produced the face brings the override back (#955). Building the mesh is
/// the only honest way to answer: the face census depends on the whole
/// torture block (a hollow adds `Bore`, a path-cut adds two cut faces, a
/// zero-radius cone end drops its cap), and a second hand-written table
/// would be free to drift from what the mesher actually emits.
pub fn enumerate_faces(kind: &GeneratorKind) -> Vec<FaceKey> {
    // Neither the UVs nor the tangents add a face or take one away.
    build_primitive_raw(kind).faces.faces()
}

/// Build the Avian collider that matches a primitive's mesh - analytical
/// when the shape is untortured (cheap, allocates nothing), or a convex
/// hull of the mutated vertex cloud when torture is active (the analytical
/// hull would diverge from the visible geometry). Returns `None` for shapes
/// with no meaningful solid collider.
///
/// It takes no mesh: a hull needs the shape's points alone, and only a bent or
/// cut shape needs a hull (#2067). Every solid copy of a part asks here, long
/// after the part's mesh went to the graphics card.
pub(crate) fn collider_for_primitive(kind: &GeneratorKind) -> Option<Collider> {
    let torture = torture_of(kind);
    // A topology cut (path-cut / profile-cut / hollow) makes the analytical hull
    // diverge from the visible geometry just like a vertex deformation does, so
    // both route to a convex hull of the actual mesh. (A convex hull still fills
    // a hollow bore or an arch's opening - consistent with the Tube's "bore is
    // not a walk-through" standoff; true walk-throughs would want a trimesh.)
    let cuts_active = kind
        .torture()
        .map(|t| !t.cuts_are_identity())
        .unwrap_or(false);
    let analytical = || prim_parts(kind).and_then(|p| p.shape.analytical_collider());
    if torture.is_identity() && !cuts_active {
        analytical()
    } else {
        convex_hull(&primitive_points(kind)).or_else(analytical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::PrimCommon;
    use crate::pds::TortureParams;
    use crate::pds::texture::SovereignMaterialSettings;
    use crate::pds::types::{Fp, Fp2, Fp3};
    use bevy::mesh::VertexAttributeValues;

    fn cuboid(size: [f32; 3], twist: f32, taper: f32, bend: [f32; 3]) -> GeneratorKind {
        GeneratorKind::Cuboid {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                torture: TortureParams {
                    twist: Fp(twist),
                    taper: Fp2([taper, taper]),
                    bend: Fp3(bend),
                    ..Default::default()
                },
                ..Default::default()
            },
            size: Fp3(size),
        }
    }

    fn cylinder(radius: f32, height: f32, twist: f32, taper: f32, bend: [f32; 3]) -> GeneratorKind {
        GeneratorKind::Cylinder {
            radius: Fp(radius),
            height: Fp(height),
            resolution: 24,
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                torture: TortureParams {
                    twist: Fp(twist),
                    taper: Fp2([taper, taper]),
                    bend: Fp3(bend),
                    ..Default::default()
                },
                ..Default::default()
            },
        }
    }

    /// Every primitive on the [`crate::for_each_primitive!`] roster reaches
    /// a mesher arm and produces geometry.
    ///
    /// `prim_parts` is the seventeenth ladder - the one this module's own
    /// header calls "one impl + one constructor arm" - and it ends in
    /// `_ => None`. A primitive that joins the roster without an arm routes
    /// here from `compile::dispatch` (that router is macro-generated now, so
    /// it compiles), gets `None`, and spawns nothing at all: an invisible
    /// prim with no collider and no error anywhere.
    #[test]
    fn every_primitive_reaches_a_mesher_arm() {
        for tag in crate::pds::generator::primitive_kind_tags() {
            let kind = GeneratorKind::default_primitive_for_tag(tag).expect("roster has a default");
            assert!(
                super::shapes::prim_parts(&kind).is_some(),
                "{tag} is on the for_each_primitive! roster but prim_parts has no arm for it"
            );
            let mesh = build_primitive_mesh(&kind).mesh;
            let count = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|a| a.as_float3())
                .map_or(0, |p| p.len());
            assert!(count > 0, "{tag} meshes to nothing");
        }
    }

    /// A swept shape's outline is its mesh's vertices to the bit, both
    /// ways, and so reaches exactly as far: a Spine whole, path-cut to a
    /// half and to less than one (where the centre its cut faces close on
    /// stands outside the arc), trimmed, hollowed, tapered and twisted, and
    /// a Lathe smooth and raw, cut, trimmed, hollowed and twisted. Any other
    /// shape's outline is its points.
    #[test]
    fn a_swept_shapes_outline_is_its_meshs_vertices() {
        use crate::pds::generator::SpinePoint;
        let spine = |path: [f32; 2], profile: [f32; 2], hollow: f32, twist: f32, taper: f32| {
            GeneratorKind::Spine {
                points: [
                    ([0.0, 0.0, 0.0], 0.10),
                    ([0.3, 0.5, 0.1], 0.16),
                    ([0.1, 1.1, -0.4], 0.07),
                    ([-0.2, 1.4, -0.9], 0.12),
                ]
                .iter()
                .map(|&(p, r)| SpinePoint {
                    position: Fp3(p),
                    radius: Fp(r),
                })
                .collect(),
                resolution: 22,
                samples_per_segment: 7,
                common: PrimCommon {
                    torture: TortureParams {
                        path_cut: Fp2(path),
                        profile_cut: Fp2(profile),
                        hollow: Fp(hollow),
                        twist: Fp(twist),
                        taper: Fp2([taper, taper]),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }
        };
        let bounds = |pts: &[Vec3]| {
            pts.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
                (lo.min(*p), hi.max(*p))
            })
        };
        // A point's bits, a signed zero read as zero: the set a shape is
        // drawn through, to the bit, whichever way round it was built.
        let bits = |pts: &[Vec3]| {
            pts.iter()
                .map(|p| (*p + Vec3::ZERO).to_array().map(f32::to_bits))
                .collect::<std::collections::BTreeSet<_>>()
        };
        let same = |kind: &GeneratorKind| {
            let (outline, points) = (primitive_outline(kind), primitive_points(kind));
            assert_eq!(
                bounds(&outline),
                bounds(&points),
                "{:?}: the outline does not reach as far as the mesh",
                kind.torture()
            );
            assert_eq!(
                bits(&outline),
                bits(&points),
                "{:?}: the outline is not the mesh's vertices",
                kind.torture()
            );
        };
        for kind in [
            spine([0.0, 1.0], [0.0, 1.0], 0.0, 0.0, 0.0),
            spine([0.0, 0.5], [0.0, 1.0], 0.0, 0.0, 0.0),
            spine([0.1, 0.3], [0.0, 1.0], 0.0, 0.0, 0.0),
            spine([0.0, 1.0], [0.2, 0.8], 0.0, 0.0, 0.0),
            spine([0.2, 0.9], [0.1, 0.7], 0.5, 0.0, 0.0),
            spine([0.0, 1.0], [0.0, 1.0], 0.0, 40.0, 0.3),
            spine([0.05, 0.4], [0.3, 1.0], 0.0, 25.0, 0.2),
        ] {
            same(&kind);
        }
        let lathe = |smooth: bool, path: [f32; 2], profile: [f32; 2], hollow: f32, twist: f32| {
            GeneratorKind::Lathe {
                points: [
                    (0.20, 0.0),
                    (0.26, 0.3),
                    (0.12, 0.7),
                    (0.15, 1.0),
                    (0.0, 1.2),
                ]
                .iter()
                .map(|&(r, h)| crate::pds::generator::LathePoint {
                    radius: Fp(r),
                    height: Fp(h),
                })
                .collect(),
                resolution: 18,
                smooth,
                common: PrimCommon {
                    torture: TortureParams {
                        path_cut: Fp2(path),
                        profile_cut: Fp2(profile),
                        hollow: Fp(hollow),
                        twist: Fp(twist),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            }
        };
        for kind in [
            lathe(true, [0.0, 1.0], [0.0, 1.0], 0.0, 0.0),
            lathe(false, [0.0, 1.0], [0.0, 1.0], 0.0, 0.0),
            lathe(true, [0.1, 0.35], [0.0, 1.0], 0.0, 0.0),
            lathe(true, [0.0, 1.0], [0.2, 0.7], 0.0, 0.0),
            lathe(false, [0.2, 0.9], [0.1, 0.8], 0.4, 30.0),
        ] {
            same(&kind);
        }
        let other = cylinder(0.3, 1.2, 30.0, 0.2, [0.0; 3]);
        assert_eq!(primitive_outline(&other), primitive_points(&other));
    }

    /// The geometry half of [`build_primitive_mesh`], for the tests that
    /// only assert on vertices - the face table has its own tests below.
    fn mesh_of(kind: &GeneratorKind) -> Mesh {
        build_primitive_mesh(kind).mesh
    }

    fn normals(mesh: &Mesh) -> Vec<[f32; 3]> {
        let Some(VertexAttributeValues::Float32x3(n)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("mesh lost its normals");
        };
        n.clone()
    }

    fn len(n: [f32; 3]) -> f32 {
        (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
    }

    #[test]
    fn untortured_keeps_unit_normals() {
        let mesh = mesh_of(&cuboid([1.0, 1.0, 1.0], 0.0, 0.0, [0.0, 0.0, 0.0]));
        for n in normals(&mesh) {
            assert!((len(n) - 1.0).abs() < 1e-3, "non-unit normal {n:?}");
        }
    }

    #[test]
    fn tortured_normals_stay_unit_and_finite() {
        // A fully tortured frustum-ish cylinder: every normal must remain a
        // finite unit vector after the Jacobian transform.
        let mesh = mesh_of(&cylinder(0.5, 2.0, 1.2, 0.3, [0.4, 0.0, 0.2]));
        for n in normals(&mesh) {
            assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
            assert!((len(n) - 1.0).abs() < 1e-3, "non-unit normal {n:?}");
        }
    }

    #[test]
    fn taper_preserves_horizontal_cap_and_tilts_sides() {
        // A tapered cylinder is a frustum: the top cap stays horizontal so its
        // normal must remain ~+Y, while the slanted side normals gain a +Y
        // tilt (the bug the flat-normal recompute used to wash out).
        let mesh = mesh_of(&cylinder(0.6, 2.0, 0.0, 0.4, [0.0, 0.0, 0.0]));
        let ns = normals(&mesh);
        assert!(
            ns.iter().any(|n| n[1] > 0.99),
            "tapered cylinder lost its vertical top-cap normal"
        );
        assert!(
            ns.iter().any(|n| (0.02..0.95).contains(&n[1])),
            "tapered side normals were not tilted by the Jacobian"
        );
    }

    #[test]
    fn build_is_deterministic() {
        let kind = cuboid([1.5, 1.0, 0.8], 0.7, 0.2, [0.3, 0.0, 0.1]);
        let a = mesh_of(&kind);
        let b = mesh_of(&kind);
        let pos = |m: &Mesh| match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
            _ => panic!("no positions"),
        };
        assert_eq!(pos(&a), pos(&b), "positions not deterministic");
        assert_eq!(normals(&a), normals(&b), "normals not deterministic");
    }

    #[test]
    fn per_axis_taper_narrows_one_axis() {
        // Taper X only → a wedge: the top narrows in X but keeps full Z width.
        let kind = GeneratorKind::Cuboid {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                torture: TortureParams {
                    taper: Fp2([0.6, 0.0]),
                    ..Default::default()
                },
                ..Default::default()
            },
            size: Fp3([1.0, 1.0, 1.0]),
        };
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let top_x = pos
            .iter()
            .filter(|p| p[1] > 0.49)
            .map(|p| p[0].abs())
            .fold(0.0_f32, f32::max);
        let bot_x = pos
            .iter()
            .filter(|p| p[1] < -0.49)
            .map(|p| p[0].abs())
            .fold(0.0_f32, f32::max);
        let max_z = pos.iter().map(|p| p[2].abs()).fold(0.0_f32, f32::max);
        assert!(
            top_x < bot_x - 0.1,
            "X not tapered: top {top_x} bot {bot_x}"
        );
        assert!((max_z - 0.5).abs() < 1e-3, "Z width changed: {max_z}");
    }

    #[test]
    fn taper_bottom_narrows_the_base_without_flipping() {
        // The #688 two-ended taper: bottom narrows, top keeps full width -
        // the shape the old top-only taper needed upside-down authoring for.
        let kind = GeneratorKind::Cuboid {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                torture: TortureParams {
                    taper_bottom: Fp2([0.6, 0.6]),
                    ..Default::default()
                },
                ..Default::default()
            },
            size: Fp3([1.0, 1.0, 1.0]),
        };
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let width_at = |sel: fn(&&[f32; 3]) -> bool| {
            pos.iter()
                .filter(sel)
                .map(|p| p[0].abs())
                .fold(0.0_f32, f32::max)
        };
        let bot_x = width_at(|p| p[1] < -0.49);
        let top_x = width_at(|p| p[1] > 0.49);
        assert!(
            bot_x < top_x - 0.1,
            "base not tapered: bot {bot_x} top {top_x}"
        );
        assert!((top_x - 0.5).abs() < 1e-3, "top width changed: {top_x}");
    }

    #[test]
    fn bulge_swells_the_middle_and_pinch_floors_above_zero() {
        let with_bulge = |b: f32| GeneratorKind::Cylinder {
            radius: Fp(0.5),
            height: Fp(2.0),
            resolution: 24,
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                torture: TortureParams {
                    bulge: Fp2([b, b]),
                    ..Default::default()
                },
                ..Default::default()
            },
        };
        let mid_radius = |kind: &GeneratorKind| {
            let mesh = mesh_of(kind);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            pos.iter()
                .filter(|p| p[1].abs() < 0.2)
                .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
                .fold(0.0_f32, f32::max)
        };
        // Positive bulge swells the waist past the end radius.
        assert!(mid_radius(&with_bulge(0.5)) > 0.6, "no mid swell");
        // A hard pinch collapses toward the axis but never inverts: every
        // mid-height radius stays non-negative (the 1e-3 scale floor).
        let pinched = mesh_of(&with_bulge(-2.0));
        let Some(VertexAttributeValues::Float32x3(pos)) =
            pinched.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        for p in pos {
            assert!(p.iter().all(|c| c.is_finite()), "non-finite vertex {p:?}");
        }
        assert!(
            mid_radius(&with_bulge(-2.0)) < 0.05,
            "pinch did not collapse the waist"
        );
    }
    #[test]
    fn superellipsoid_stays_inside_extents_and_morphs() {
        let se = |e1: f32, e2: f32| GeneratorKind::Superellipsoid {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
            half_extents: Fp3([0.5, 0.5, 0.5]),
            exponent_ns: Fp(e1),
            exponent_ew: Fp(e2),
            latitudes: 16,
            longitudes: 24,
        };
        let corner_reach = |kind: &GeneratorKind| {
            let mesh = mesh_of(kind);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            let mut max_reach = 0.0f32;
            for p in pos {
                for c in p {
                    assert!(c.is_finite(), "non-finite vertex {p:?}");
                    assert!(c.abs() <= 0.5 + 1e-3, "vertex outside extents {p:?}");
                }
                max_reach = max_reach.max((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt());
            }
            max_reach
        };
        // Low exponents fill toward the box corner (√3·0.5 ≈ 0.866); high
        // exponents pull the corners in toward the octahedral form.
        assert!(corner_reach(&se(0.2, 0.2)) > 0.75, "boxy end not boxy");
        assert!(
            corner_reach(&se(2.0, 2.0)) < 0.55,
            "pinched end not pinched"
        );
        // Normals stay unit across the family, including the sphere middle.
        for kind in [se(0.2, 0.2), se(1.0, 1.0), se(2.5, 2.5), se(0.3, 2.0)] {
            let mesh = mesh_of(&kind);
            for n in normals(&mesh) {
                assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
                assert!((len(n) - 1.0).abs() < 1e-2, "non-unit normal {n:?}");
            }
        }
    }

    #[test]
    fn spine_passes_through_control_points_with_per_point_radius() {
        use crate::pds::generator::SpinePoint;
        // An L-bend with a fat base and thin tip: the tube must reach both
        // endpoints and the surface radius near each end must match its
        // control radius (Catmull-Rom passes through every point).
        let kind = GeneratorKind::Spine {
            points: vec![
                SpinePoint {
                    position: Fp3([0.0, -0.5, 0.0]),
                    radius: Fp(0.2),
                },
                SpinePoint {
                    position: Fp3([0.0, 0.3, 0.0]),
                    radius: Fp(0.12),
                },
                SpinePoint {
                    position: Fp3([0.5, 0.5, 0.0]),
                    radius: Fp(0.05),
                },
            ],
            resolution: 16,
            samples_per_segment: 8,
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
        };
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        for p in pos {
            assert!(p.iter().all(|c| c.is_finite()), "non-finite vertex {p:?}");
        }
        // Base ring: vertices near y=-0.5 sit ~0.2 from the start point.
        let base_r = pos
            .iter()
            .filter(|p| p[1] < -0.45)
            .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
            .fold(0.0_f32, f32::max);
        assert!((base_r - 0.2).abs() < 0.05, "base radius {base_r} != 0.2");
        // The tube reaches the bent tip at (0.5, 0.5, 0).
        assert!(
            pos.iter()
                .any(|p| (p[0] - 0.5).abs() < 0.1 && (p[1] - 0.5).abs() < 0.1),
            "spine never reached its final control point"
        );
        for n in normals(&mesh) {
            assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
            assert!((len(n) - 1.0).abs() < 1e-2, "non-unit normal {n:?}");
        }
    }

    #[test]
    fn lathe_profile_hits_its_stations_and_smooth_interpolates() {
        use crate::pds::generator::LathePoint;
        let lathe = |smooth: bool| GeneratorKind::Lathe {
            points: vec![
                LathePoint {
                    radius: Fp(0.1),
                    height: Fp(-0.5),
                },
                LathePoint {
                    radius: Fp(0.4),
                    height: Fp(0.0),
                },
                LathePoint {
                    radius: Fp(0.1),
                    height: Fp(0.5),
                },
            ],
            resolution: 24,
            smooth,
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
        };
        for smooth in [false, true] {
            let mesh = mesh_of(&lathe(smooth));
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            // The belly station (r 0.4 at y 0) is on the surface either way -
            // the spline passes through every control point.
            let belly = pos
                .iter()
                .filter(|p| p[1].abs() < 0.05)
                .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
                .fold(0.0_f32, f32::max);
            assert!(
                (belly - 0.4).abs() < 0.05,
                "belly radius {belly} != 0.4 (smooth={smooth})"
            );
            for n in normals(&mesh) {
                assert!((len(n) - 1.0).abs() < 1e-2, "non-unit normal {n:?}");
            }
        }
    }

    #[test]
    fn blob_group_blends_carves_and_survives_empt_field() {
        use crate::pds::generator::{BlobElement, BlobShape};
        use crate::pds::types::Fp4;
        let blob = |elements: Vec<BlobElement>| GeneratorKind::BlobGroup {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
            elements,
            resolution: 32,
        };
        let positions = |kind: &GeneratorKind| -> Vec<[f32; 3]> {
            let mesh = mesh_of(kind);
            match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => panic!("no positions"),
            }
        };

        // Two spheres with generous blend: one connected peanut - there is
        // material at the midpoint between them (the blend neck), which a
        // hard union of these disjoint spheres would NOT have.
        let a = BlobElement {
            position: Fp3([0.0, -0.25, 0.0]),
            radii: Fp3([0.2, 0.2, 0.2]),
            blend: Fp(0.3),
            ..Default::default()
        };
        let b = BlobElement {
            position: Fp3([0.0, 0.25, 0.0]),
            blend: Fp(0.3),
            radii: Fp3([0.2, 0.2, 0.2]),
            ..Default::default()
        };
        let peanut = positions(&blob(vec![a, b]));
        assert!(peanut.len() > 50, "peanut too sparse: {}", peanut.len());
        let waist = peanut
            .iter()
            .filter(|p| p[1].abs() < 0.05)
            .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
            .fold(0.0_f32, f32::max);
        assert!(waist > 0.05, "blend neck missing at the waist: {waist}");
        for p in &peanut {
            assert!(p.iter().all(|c| c.is_finite()), "non-finite vertex {p:?}");
        }

        // A carve element removes material: subtracting a sphere from the
        // top lobe pulls the mesh's top below the uncarved height.
        let carve = BlobElement {
            position: Fp3([0.0, 0.45, 0.0]),
            radii: Fp3([0.15, 0.15, 0.15]),
            subtract: true,
            blend: Fp(0.05),
            ..Default::default()
        };
        let carved = positions(&blob(vec![a, b, carve]));
        let top = |pts: &[[f32; 3]]| pts.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!(
            top(&carved) < top(&peanut) - 0.02,
            "carve did not remove the top: {} vs {}",
            top(&carved),
            top(&peanut)
        );

        // All-subtract group: no surface - must fall back to the marker
        // mesh, never panic or emit an empty mesh.
        let empty = positions(&blob(vec![BlobElement {
            subtract: true,
            ..Default::default()
        }]));
        assert!(!empty.is_empty(), "all-subtract blob lost its marker mesh");

        // A rotated capsule element meshes finite with unit normals.
        let tilted = blob(vec![BlobElement {
            shape: BlobShape::Capsule,
            rotation: Fp4(bevy::math::Quat::from_rotation_z(0.7).to_array()),
            radii: Fp3([0.12, 0.3, 0.0]),
            ..Default::default()
        }]);
        let mesh = mesh_of(&tilted);
        for n in normals(&mesh) {
            assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
            assert!((len(n) - 1.0).abs() < 1e-2, "non-unit normal {n:?}");
        }
    }

    #[test]
    fn lathe_profile_cut_trims_the_silhouette() {
        use crate::pds::generator::LathePoint;
        // Straight-walled drum, radius 0.3, y ∈ [-0.5, 0.5]: the profile's
        // arc length is its height, so the kept band maps linearly to y.
        let mut kind = GeneratorKind::Lathe {
            points: vec![
                LathePoint {
                    radius: Fp(0.3),
                    height: Fp(-0.5),
                },
                LathePoint {
                    radius: Fp(0.3),
                    height: Fp(0.5),
                },
            ],
            resolution: 24,
            smooth: false,
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
        };
        if let Some(t) = kind.torture_mut() {
            t.profile_cut = Fp2([0.25, 0.75]);
        }
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let y_min = pos.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let y_max = pos.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!((y_min + 0.25).abs() < 1e-3, "trim bottom at {y_min}");
        assert!((y_max - 0.25).abs() < 1e-3, "trim top at {y_max}");
        // The trimmed ends are open rings of radius 0.3 - both must be
        // capped (fan centre vertices on the axis).
        for y in [-0.25f32, 0.25] {
            assert!(
                pos.iter()
                    .any(|p| (p[1] - y).abs() < 1e-3 && p[0].abs() < 1e-3 && p[2].abs() < 1e-3),
                "no cap centre at y={y}"
            );
        }
    }

    #[test]
    fn blob_cuts_slice_wedge_and_hollow() {
        use crate::pds::generator::{BlobElement, BlobShape};
        let blob = |pc: [f32; 2], prc: [f32; 2], hollow: f32| {
            let mut kind = GeneratorKind::BlobGroup {
                common: PrimCommon {
                    solid: true,
                    material: SovereignMaterialSettings::default(),
                    ..Default::default()
                },
                elements: vec![BlobElement {
                    shape: BlobShape::Sphere,
                    radii: Fp3([0.4, 0.4, 0.4]),
                    blend: Fp(0.1),
                    ..Default::default()
                }],
                resolution: 32,
            };
            if let Some(t) = kind.torture_mut() {
                t.path_cut = Fp2(pc);
                t.profile_cut = Fp2(prc);
                t.hollow = Fp(hollow);
            }
            kind
        };
        let positions = |kind: &GeneratorKind| -> Vec<[f32; 3]> {
            let mesh = mesh_of(kind);
            match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => panic!("no positions"),
            }
        };

        // Slab (profile-cut [0, 0.5]): keeps the lower half of the tight
        // element bounds (y ≤ 0), with grid-cell slop.
        let sliced = positions(&blob([0.0, 1.0], [0.0, 0.5], 0.0));
        let y_max = sliced
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let y_min = sliced.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        assert!(y_max < 0.06, "slab kept material above the cut: {y_max}");
        assert!(y_min < -0.3, "slab lost the kept lobe: {y_min}");

        // Wedge (path-cut [0, 0.5]): keeps angles 0..π (from +X toward +Z),
        // i.e. the z ≥ 0 half.
        let wedged = positions(&blob([0.0, 0.5], [0.0, 1.0], 0.0));
        assert!(
            !wedged.iter().any(|p| p[2] < -0.06),
            "wedge kept the removed half"
        );
        assert!(
            wedged.iter().any(|p| p[2] > 0.1),
            "wedge lost the kept half"
        );

        // Hollow + slab: the kept hemisphere is a shell. Wall = (1 - 0.8) ×
        // half the tight extent = 0.08, so the inner surface sits at ~0.32 -
        // nothing may survive near the centre, while the solid slab above
        // fills its cut face all the way in.
        let shelled = positions(&blob([0.0, 1.0], [0.0, 0.5], 0.8));
        let r = |p: &[f32; 3]| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        assert!(
            !shelled.iter().any(|p| r(p) < 0.25),
            "hollow left material in the void"
        );
        assert!(
            shelled.iter().any(|p| r(p) < 0.36),
            "hollow grew no inner wall"
        );
        assert!(
            sliced.iter().any(|p| r(p) < 0.25),
            "solid slab unexpectedly hollow (cut face should span inward)"
        );
    }

    #[test]
    fn blob_new_shapes_mesh_true_to_form() {
        use crate::pds::generator::{BlobElement, BlobShape};
        let one = |shape: BlobShape, radii: [f32; 3]| GeneratorKind::BlobGroup {
            common: PrimCommon {
                solid: true,
                material: SovereignMaterialSettings::default(),
                ..Default::default()
            },
            elements: vec![BlobElement {
                shape,
                radii: Fp3(radii),
                blend: Fp(0.0),
                ..Default::default()
            }],
            resolution: 32,
        };
        let positions = |kind: &GeneratorKind| -> Vec<[f32; 3]> {
            let mesh = mesh_of(kind);
            for n in normals(&mesh) {
                assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
                assert!((len(n) - 1.0).abs() < 1e-2, "non-unit normal {n:?}");
            }
            match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => panic!("no positions"),
            }
        };
        const SLOP: f32 = 0.06;

        // Box: bounded by its half-extents per axis, and actually boxy -
        // the +Y face is flat at full footprint width, which a sphere or
        // ellipsoid of the same bounds could never fill.
        let box_pts = positions(&one(BlobShape::Box, [0.3, 0.2, 0.1]));
        for p in &box_pts {
            assert!(
                p[0].abs() < 0.3 + SLOP && p[1].abs() < 0.2 + SLOP && p[2].abs() < 0.1 + SLOP,
                "box vertex outside extents {p:?}"
            );
        }
        assert!(
            box_pts
                .iter()
                .any(|p| p[1] > 0.2 - SLOP && p[0].abs() > 0.2),
            "box top face is not flat/full-width"
        );

        // Cylinder: radial bound + a top rim at full radius.
        let cyl_pts = positions(&one(BlobShape::Cylinder, [0.25, 0.4, 0.0]));
        for p in &cyl_pts {
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            assert!(r < 0.25 + SLOP, "cylinder vertex outside radius {p:?}");
            assert!(
                p[1].abs() < 0.4 + SLOP,
                "cylinder vertex outside height {p:?}"
            );
        }
        assert!(
            cyl_pts.iter().any(|p| {
                let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
                p[1] > 0.4 - SLOP && r > 0.25 - SLOP
            }),
            "cylinder lost its top rim"
        );

        // Torus: tube stays in the minor-radius band around the ring, and
        // the hole is open.
        let tor_pts = positions(&one(BlobShape::Torus, [0.3, 0.1, 0.0]));
        for p in &tor_pts {
            let ring = ((p[0] * p[0] + p[2] * p[2]).sqrt() - 0.3).abs();
            let tube = (ring * ring + p[1] * p[1]).sqrt();
            assert!(tube < 0.1 + SLOP, "torus vertex off the tube {p:?}");
        }
        assert!(
            !tor_pts
                .iter()
                .any(|p| (p[0] * p[0] + p[2] * p[2]).sqrt() < 0.1),
            "torus hole is filled"
        );

        // Cone: wide base, pinched apex.
        let cone_pts = positions(&one(BlobShape::Cone, [0.3, 0.35, 0.0]));
        let r_at = |band: fn(&&[f32; 3]) -> bool| {
            cone_pts
                .iter()
                .filter(band)
                .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
                .fold(0.0f32, f32::max)
        };
        let base_r = r_at(|p| p[1] < -0.3);
        let tip_r = r_at(|p| p[1] > 0.25);
        assert!(base_r > 0.2, "cone base too narrow: {base_r}");
        assert!(
            tip_r < base_r * 0.5,
            "cone apex not pinched: {tip_r} vs {base_r}"
        );
    }

    /// Every UV mode (#739) meshes the same two-lobe group with agreeing
    /// attribute lengths, valid indices and finite UVs; the bounded-image
    /// modes stay in the unit square, and the discontinuous modes leave no
    /// triangle interpolating across their seam.
    #[test]
    fn blob_uv_modes_produce_sane_uvs() {
        use crate::pds::generator::{BlobElement, UvMapping};
        let group = |uv_mapping: UvMapping| {
            let mut kind = GeneratorKind::BlobGroup {
                elements: vec![
                    BlobElement {
                        position: Fp3([0.0, -0.3, 0.0]),
                        radii: Fp3([0.3, 0.3, 0.3]),
                        blend: Fp(0.2),
                        ..Default::default()
                    },
                    BlobElement {
                        position: Fp3([0.0, 0.35, 0.1]),
                        radii: Fp3([0.22, 0.22, 0.22]),
                        blend: Fp(0.2),
                        ..Default::default()
                    },
                ],
                resolution: 32,
                common: PrimCommon {
                    solid: true,
                    ..Default::default()
                },
            };
            kind.set_uv_mapping(uv_mapping);
            kind
        };
        for mode in [
            UvMapping::Spherical,
            UvMapping::Box,
            UvMapping::Cylindrical,
            UvMapping::PlanarX,
            UvMapping::PlanarY,
            UvMapping::PlanarZ,
            // A future client's mode must still mesh (as the default, Box).
            UvMapping::Unknown,
        ] {
            let mesh = mesh_of(&group(mode));
            let pos = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
                _ => panic!("{mode:?}: no positions"),
            };
            let uv = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(VertexAttributeValues::Float32x2(u)) => u.clone(),
                _ => panic!("{mode:?}: no UVs"),
            };
            assert_eq!(uv.len(), pos.len(), "{mode:?}: uv/pos length mismatch");
            assert!(
                uv.iter().flatten().all(|c| c.is_finite()),
                "{mode:?}: non-finite uv"
            );
            let idx: Vec<u32> = mesh
                .indices()
                .expect("indices")
                .iter()
                .map(|i| i as u32)
                .collect();
            assert_eq!(idx.len() % 3, 0, "{mode:?}: ragged index buffer");
            assert!(
                idx.iter().all(|&i| (i as usize) < pos.len()),
                "{mode:?}: index out of range"
            );
            // Metres about the bounds centre since #933, so the bounded-
            // image invariant is now "within the mass's own half-extent"
            // rather than "within the unit square".
            let (mut blo, mut bhi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            for p in &pos {
                for a in 0..3 {
                    blo[a] = blo[a].min(p[a]);
                    bhi[a] = bhi[a].max(p[a]);
                }
            }
            let half_span = (0..3)
                .map(|a| (bhi[a] - blo[a]) * 0.5)
                .fold(0.0f32, f32::max);
            match mode {
                // Unknown meshes as the default (Box since #742), so it
                // shares Box's bounded-image invariant.
                UvMapping::Box
                | UvMapping::Unknown
                | UvMapping::PlanarX
                | UvMapping::PlanarY
                | UvMapping::PlanarZ => {
                    assert!(
                        uv.iter().flatten().all(|c| c.abs() <= half_span + 0.01),
                        "{mode:?}: uv ran past the mass's half-extent ({half_span} m)"
                    );
                }
                UvMapping::Cylindrical => {
                    // The wrap seam must be split wherever azimuth is
                    // well-defined. Triangles hugging the axis (the caps)
                    // legitimately swirl - azimuth is degenerate there and
                    // no split can help - so only off-axis triangles are
                    // held to the no-seam invariant.
                    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
                    for p in &pos {
                        for (a, c) in [(0, p[0]), (1, p[2])] {
                            lo[a] = lo[a].min(c);
                            hi[a] = hi[a].max(c);
                        }
                    }
                    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
                    let radial_of = |p: [f32; 3], c: [f32; 2]| {
                        ((p[0] - c[0]).powi(2) + (p[2] - c[1]).powi(2)).sqrt()
                    };
                    let radial = |i: u32| radial_of(pos[i as usize], c);
                    let max_r = idx.iter().map(|&i| radial(i)).fold(0.0f32, f32::max);
                    // U is metres of arc since #933, so the seam period is
                    // the mean circumference the projection measures
                    // against - same definition `uv::cylindrical` uses.
                    let mean_r =
                        pos.iter().map(|&i| radial_of(i, c)).sum::<f32>() / pos.len() as f32;
                    let period = std::f32::consts::TAU * mean_r.max(1e-5);
                    let mut checked = 0;
                    for tri in idx.as_chunks::<3>().0 {
                        if tri.iter().any(|&i| radial(i) < 0.25 * max_r) {
                            continue;
                        }
                        checked += 1;
                        let us = tri.iter().map(|&i| uv[i as usize][0]);
                        let hi = us.clone().fold(f32::NEG_INFINITY, f32::max);
                        let lo = us.fold(f32::INFINITY, f32::min);
                        assert!(
                            hi - lo < period * 0.5,
                            "cylindrical seam not split (ΔU = {}, period {period})",
                            hi - lo
                        );
                    }
                    assert!(checked > 0, "off-axis filter left nothing to check");
                }
                _ => {}
            }
        }
    }

    #[test]
    fn cone_slice_yields_a_frustum_and_cylinder_slice_shortens() {
        // profile_cut on the frustum family is SL's vertical slice: the
        // kept band, with radii interpolated (a sliced cone gains a flat
        // top of the interpolated radius).
        let mut cone = GeneratorKind::default_primitive_for_tag("Cone").unwrap();
        if let Some(t) = cone.torture_mut() {
            t.profile_cut = Fp2([0.0, 0.5]);
        }
        let mesh = mesh_of(&cone);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        // Default cone: r 0.5, h 1.0 → slice [0, 0.5] keeps y ∈ [-0.5, 0],
        // top radius = lerp(0.5, 0, 0.5) = 0.25.
        let y_max = pos.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
        assert!((y_max - 0.0).abs() < 1e-3, "slice top at {y_max}");
        let top_r = pos
            .iter()
            .filter(|p| p[1] > -0.01)
            .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
            .fold(0.0_f32, f32::max);
        assert!((top_r - 0.25).abs() < 0.02, "frustum top radius {top_r}");
    }

    /// #934: a cuboid's UVs measure metres of face, not "one tile per face".
    ///
    /// The regression this pins is the corner store's brickwork: an 8 × 4 ×
    /// 0.35 slab used to wear one tile on its broad face and one on its
    /// 0.35 m end, so a pier and a lintel sharing a material could not match.
    /// Now every face's UV span equals its own metres, whatever the slab.
    #[test]
    fn cuboid_uv_span_measures_face_metres() {
        let slab = |size: [f32; 3]| {
            let mut k = GeneratorKind::default_primitive_for_tag("Cuboid").unwrap();
            if let GeneratorKind::Cuboid { size: s, .. } = &mut k {
                *s = Fp3(size);
            }
            mesh_of(&k)
        };

        // Per-face UV extent, keyed by the face's quantised normal, so each
        // of the six faces is measured independently.
        let face_spans = |mesh: &Mesh| -> Vec<(f32, f32)> {
            let Some(VertexAttributeValues::Float32x3(nor)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("no normals")
            };
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no uvs")
            };
            let mut by_face: std::collections::HashMap<[i8; 3], (f32, f32, f32, f32)> =
                std::collections::HashMap::new();
            for (n, t) in nor.iter().zip(uv) {
                let key = [n[0].round() as i8, n[1].round() as i8, n[2].round() as i8];
                let e = by_face.entry(key).or_insert((
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                ));
                e.0 = e.0.min(t[0]);
                e.1 = e.1.max(t[0]);
                e.2 = e.2.min(t[1]);
                e.3 = e.3.max(t[1]);
            }
            let mut out: Vec<(f32, f32)> =
                by_face.values().map(|e| (e.1 - e.0, e.3 - e.2)).collect();
            out.sort_by(|a, b| a.partial_cmp(b).unwrap());
            out
        };

        // A 4 × 2 × 0.5 slab: the six faces measure 4×2, 4×0.5 and 2×0.5,
        // and every UV span must equal one of those side lengths.
        let spans = face_spans(&slab([4.0, 2.0, 0.5]));
        assert_eq!(spans.len(), 6, "expected six distinct face normals");
        for (u, v) in &spans {
            for d in [*u, *v] {
                assert!(
                    [4.0_f32, 2.0, 0.5].iter().any(|s| (d - s).abs() < 1e-3),
                    "face UV span {d} is not one of the slab's side lengths"
                );
            }
        }

        // And the property that makes materials portable: double the slab,
        // double every span. Under the old per-face normalisation both were
        // 1.0 and a material could not tell the two apart.
        let small = face_spans(&slab([1.0, 1.0, 1.0]));
        let large = face_spans(&slab([2.0, 2.0, 2.0]));
        for ((su, sv), (lu, lv)) in small.iter().zip(&large) {
            assert!((lu - su * 2.0).abs() < 1e-3, "U span did not track size");
            assert!((lv - sv * 2.0).abs() < 1e-3, "V span did not track size");
        }
    }

    /// #935: the revolved family measures metres too, and - the part that
    /// used to be impossible - its two meshers agree. A cylinder is built by
    /// Bevy while untortured and by the swept-frustum mesher once any cut is
    /// active; before this the two disagreed on UV scale outright, so adding
    /// a hollow bore to a column visibly re-tiled its whole surface.
    #[test]
    fn cylinder_uv_metres_agree_across_both_meshers() {
        let wall_span = |mesh: &Mesh| -> (f32, f32) {
            let Some(VertexAttributeValues::Float32x3(nor)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!("no normals")
            };
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no uvs")
            };
            // Wall vertices only - caps carry a disc in their own plane.
            let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for (n, t) in nor.iter().zip(uv) {
                if n[1].abs() > 0.5 {
                    continue;
                }
                u0 = u0.min(t[0]);
                u1 = u1.max(t[0]);
                v0 = v0.min(t[1]);
                v1 = v1.max(t[1]);
            }
            (u1 - u0, v1 - v0)
        };

        let cyl = |hollow: f32| {
            let mut k = GeneratorKind::default_primitive_for_tag("Cylinder").unwrap();
            if let GeneratorKind::Cylinder {
                radius,
                height,
                common: PrimCommon { torture, .. },
                ..
            } = &mut k
            {
                *radius = Fp(0.75);
                *height = Fp(3.0);
                torture.hollow = Fp(hollow);
            }
            mesh_of(&k)
        };

        let circumference = std::f32::consts::TAU * 0.75;
        // Untortured: Bevy's mesher, rescaled.
        let (u, v) = wall_span(&cyl(0.0));
        assert!(
            (u - circumference).abs() < 1e-2,
            "wall U should span one circumference ({circumference}), got {u}"
        );
        assert!(
            (v - 3.0).abs() < 1e-2,
            "wall V should span the height, got {v}"
        );

        // Hollowed: the swept-frustum mesher. Its outer wall must land on
        // the same metres - the bore adds an inner shell but cannot change
        // what a metre of outer wall is worth.
        let (hu, hv) = wall_span(&cyl(0.4));
        assert!(
            (hu - circumference).abs() < 1e-2,
            "cut mesher disagreed on U ({hu} vs {circumference})"
        );
        assert!((hv - 3.0).abs() < 1e-2, "cut mesher disagreed on V ({hv})");
    }

    /// #938: capsule and sphere agree across their two meshers too.
    ///
    /// The capsule is the one where the meshers genuinely disagreed -
    /// Bevy distributes `V` by height, our swept profile by arc length -
    /// so `rescale_capsule_uvs` re-derives Bevy's from vertex height. On a
    /// stubby capsule the two conventions differ by ~19%, which is exactly
    /// the shift a cut would have caused before.
    #[test]
    fn capsule_and_sphere_uv_metres_agree_across_both_meshers() {
        let v_span = |mesh: &Mesh| -> f32 {
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no uvs")
            };
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for t in uv {
                lo = lo.min(t[1]);
                hi = hi.max(t[1]);
            }
            hi - lo
        };

        // Capsule: r = 0.5, L = 2.0 → profile arc = πr + L ≈ 3.571.
        let capsule = |hollow: f32| {
            let mut k = GeneratorKind::default_primitive_for_tag("Capsule").unwrap();
            if let GeneratorKind::Capsule {
                radius,
                length,
                common: PrimCommon { torture, .. },
                ..
            } = &mut k
            {
                *radius = Fp(0.5);
                *length = Fp(2.0);
                torture.hollow = Fp(hollow);
            }
            mesh_of(&k)
        };
        let profile_arc = std::f32::consts::PI * 0.5 + 2.0;
        let plain = v_span(&capsule(0.0));
        assert!(
            (plain - profile_arc).abs() < 0.05,
            "Bevy capsule V should span the profile arc ({profile_arc}), got {plain}"
        );
        // Height-proportional V would have spanned L + 2r = 3.0 - the wrong
        // answer this test exists to exclude.
        assert!(
            (plain - 3.0).abs() > 0.3,
            "capsule V still looks height-proportional ({plain})"
        );
        let cut = v_span(&capsule(0.4));
        assert!(
            (cut - plain).abs() < 0.05,
            "capsule meshers disagree on V ({cut} vs {plain})"
        );

        // Sphere: both paths are equirectangular, so V spans πr either way.
        let sphere = |hollow: f32| {
            let mut k = GeneratorKind::default_primitive_for_tag("Sphere").unwrap();
            if let GeneratorKind::Sphere {
                radius,
                common: PrimCommon { torture, .. },
                ..
            } = &mut k
            {
                *radius = Fp(1.5);
                torture.hollow = Fp(hollow);
            }
            mesh_of(&k)
        };
        let half_circ = std::f32::consts::PI * 1.5;
        for (label, h) in [("ico", 0.0), ("lat/lon", 0.4)] {
            let got = v_span(&sphere(h));
            assert!(
                (got - half_circ).abs() < 0.15,
                "{label} sphere V should span πr ({half_circ}), got {got}"
            );
        }
    }

    /// #963: the revolved family's `uv_mapping` is not decoration. It went
    /// live with [`projection_for`] in #959 and the editor now offers it on
    /// all sixteen kinds, so picking anything but the default `Fit` - which
    /// *means* "keep the mesher's own analytic layout" - must actually
    /// re-project. A silently ignored field would leave the new picker as
    /// dead UI that looks like it works.
    #[test]
    fn a_revolved_prim_honours_a_non_fit_mapping() {
        let uvs_of = |tag: &str, mapping: UvMapping| -> Vec<[f32; 2]> {
            let mut k = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            assert!(
                k.set_uv_mapping(mapping),
                "every primitive carries a mapping"
            );
            match mesh_of(&k).attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(VertexAttributeValues::Float32x2(uv)) => uv.clone(),
                _ => panic!("{tag}: no UVs"),
            }
        };
        // The nine kinds whose mesher has an analytic parameterisation, and
        // which therefore default to `Fit`.
        for tag in [
            "Sphere", "Cylinder", "Capsule", "Cone", "Torus", "Tube", "Helix", "Spine", "Lathe",
        ] {
            let fit = uvs_of(tag, UvMapping::fit());
            let projected = uvs_of(tag, UvMapping::PlanarY);
            assert!(
                projected.iter().flatten().all(|c| c.is_finite()),
                "{tag}: non-finite UV under PlanarY"
            );
            assert_ne!(
                fit, projected,
                "{tag}: uv_mapping changed nothing - the picker would be dead UI"
            );
        }
    }

    #[test]
    fn box_pie_cut_and_hollow_carve_the_footprint() {
        // Pie path-cut [0, 0.25]: kept quarter is the +X/+Z quadrant-ish
        // sweep - vertices with strongly negative x AND z must be gone.
        let mut cuboid = GeneratorKind::default_primitive_for_tag("Cuboid").unwrap();
        if let Some(t) = cuboid.torture_mut() {
            t.path_cut = Fp2([0.0, 0.25]);
        }
        let mesh = mesh_of(&cuboid);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert!(
            !pos.iter().any(|p| p[0] < -0.1 && p[2] < -0.1),
            "pie cut kept the opposite quadrant"
        );
        // Hollow box: a matching inner wall must exist (vertices strictly
        // inside the outer footprint).
        let mut hollow = GeneratorKind::default_primitive_for_tag("Cuboid").unwrap();
        if let Some(t) = hollow.torture_mut() {
            t.hollow = Fp(0.5);
        }
        let mesh = mesh_of(&hollow);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        // A hollow box has no cap-centre vertex (annular caps), so any
        // vertex strictly inside the outer footprint is bore wall.
        assert!(
            pos.iter().any(|p| p[0].abs().max(p[2].abs()) < 0.3),
            "hollow box grew no bore wall"
        );
    }

    #[test]
    fn wedge_and_tetra_gain_deform_vertices() {
        // Nonlinear deforms need interior vertices; the flat subdivision
        // pass provides them only when a deform is active.
        for tag in ["Wedge", "Tetrahedron"] {
            let plain = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            let mut bent = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            if let Some(t) = bent.torture_mut() {
                t.bend = Fp3([0.5, 0.0, 0.0]);
            }
            let count = |k: &GeneratorKind| {
                let mesh = mesh_of(k);
                match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                    Some(VertexAttributeValues::Float32x3(p)) => p.len(),
                    _ => 0,
                }
            };
            assert!(
                count(&bent) > count(&plain) * 16,
                "{tag} not subdivided for deforms"
            );
            // And the bend actually curves: some mid-height vertex is
            // displaced off the linear corner interpolation.
            let mesh = mesh_of(&bent);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions");
            };
            assert!(
                pos.iter().any(|p| p[1].abs() < 0.2),
                "{tag} has no mid-height vertices"
            );
        }
    }

    #[test]
    fn tube_mesh_is_finite_unit_and_bounded() {
        // Default tube: outer 0.5, height 1.0.
        let kind = GeneratorKind::default_primitive_for_tag("Tube").unwrap();
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        assert!(!pos.is_empty(), "tube produced no geometry");
        for n in normals(&mesh) {
            assert!(n.iter().all(|c| c.is_finite()), "non-finite normal {n:?}");
            assert!((len(n) - 1.0).abs() < 1e-3, "non-unit normal {n:?}");
        }
        for p in pos {
            let r = (p[0] * p[0] + p[2] * p[2]).sqrt();
            assert!(r <= 0.5 + 1e-3, "vertex outside outer radius: {r}");
            assert!(p[1].abs() <= 0.5 + 1e-3, "vertex outside height: {}", p[1]);
        }
    }

    #[test]
    fn bevel_mesh_is_bounded_and_chamfered() {
        // Default bevel: 1³ box, 0.15 corner, 3 segments.
        let kind = GeneratorKind::default_primitive_for_tag("Bevel").unwrap();
        let mesh = mesh_of(&kind);
        let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        for n in normals(&mesh) {
            assert!((len(n) - 1.0).abs() < 1e-3, "non-unit normal {n:?}");
        }
        let mut max_corner = 0.0f32;
        for p in pos {
            assert!(
                p[0].abs() <= 0.5 + 1e-3 && p[1].abs() <= 0.5 + 1e-3 && p[2].abs() <= 0.5 + 1e-3,
                "vertex out of size box: {p:?}"
            );
            max_corner = max_corner.max((p[0] * p[0] + p[2] * p[2]).sqrt());
        }
        // A square corner sits at √(0.5²+0.5²) ≈ 0.707; the bevel pulls it in.
        assert!(max_corner < 0.707, "corner not chamfered: {max_corner}");
    }

    /// Every combination in the cut matrix below, and both meshers of every
    /// two-mesher kind.
    fn cut_matrix() -> Vec<GeneratorKind> {
        let with_cut = |tag: &str, pc: [f32; 2], prc: [f32; 2], hollow: f32| {
            let mut k = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            if let Some(t) = k.torture_mut() {
                t.path_cut = Fp2(pc);
                t.profile_cut = Fp2(prc);
                t.hollow = Fp(hollow);
            }
            k
        };
        let tags = [
            "Cuboid",
            "Sphere",
            "Cylinder",
            "Capsule",
            "Cone",
            "Torus",
            "Plane",
            "Tetrahedron",
            "Tube",
            "Bevel",
            "Wedge",
            "Helix",
            "Superellipsoid",
            "Spine",
            "Lathe",
            "BlobGroup",
        ];
        let mut out = Vec::new();
        for tag in tags {
            out.push(GeneratorKind::default_primitive_for_tag(tag).unwrap());
            out.push(with_cut(tag, [0.0, 0.5], [0.0, 1.0], 0.0)); // pie wedge
            out.push(with_cut(tag, [0.0, 1.0], [0.25, 0.75], 0.0)); // slice
            out.push(with_cut(tag, [0.0, 1.0], [0.0, 1.0], 0.5)); // hollow
            out.push(with_cut(tag, [0.1, 0.8], [0.2, 0.9], 0.4)); // everything
        }
        out
    }

    /// #958: every mesher's spans tile its whole mesh exactly - the property
    /// the spawner's per-face split depends on, and the one a mis-marked
    /// emission block would break. Walks both meshers of every kind across
    /// the whole cut matrix (a bore shell, a skipped cap, a pair of cut
    /// faces are all distinct branches).
    #[test]
    fn face_spans_tile_every_prim_and_cut() {
        for kind in cut_matrix() {
            let tag = kind.kind_tag();
            let built = build_primitive_mesh(&kind);
            let tris = built
                .mesh
                .indices()
                .map(|i| (i.len() / 3) as u32)
                .expect("indexed mesh");
            assert_eq!(
                built.faces.triangle_count(),
                tris,
                "{tag}: face table covers {} of {tris} triangles",
                built.faces.triangle_count()
            );
            assert!(!built.faces.faces().is_empty(), "{tag}: no faces named");
            // Every triangle resolves, and no face is `Unknown` - that key
            // exists only for a record from a newer client.
            for t in 0..tris {
                let face = built.faces.face_of(t);
                assert!(face.is_some(), "{tag}: triangle {t} unaddressed");
                assert_ne!(face, Some(FaceKey::Unknown), "{tag}: triangle {t} unnamed");
            }
        }
    }

    /// #958: `enumerate_faces` answers with exactly the mesh's own
    /// vocabulary - the editor's picker cannot offer a face the mesh does
    /// not have, nor miss one it does.
    #[test]
    fn enumerate_faces_matches_the_built_mesh() {
        for kind in cut_matrix() {
            assert_eq!(
                enumerate_faces(&kind),
                build_primitive_mesh(&kind).faces.faces(),
                "{}: picker and mesh disagree",
                kind.kind_tag()
            );
        }
    }

    /// #958: the two meshers a kind may use must name faces the same way,
    /// or an override would evaporate the moment a cut was toggled.
    ///
    /// Hollowing is the cleanest probe: it swaps a Bevy stock builder for
    /// our swept one *without* trimming the sweep, so every face of the
    /// plain prim must still be there, plus the bore.
    #[test]
    fn faces_survive_the_cut_toggle() {
        let hollowed = |tag: &str| {
            let mut k = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            if let Some(t) = k.torture_mut() {
                t.hollow = Fp(0.5);
            }
            k
        };
        for tag in ["Cuboid", "Cylinder", "Sphere", "Capsule", "Superellipsoid"] {
            let plain = enumerate_faces(&GeneratorKind::default_primitive_for_tag(tag).unwrap());
            let cut = enumerate_faces(&hollowed(tag));
            for face in &plain {
                assert!(
                    cut.contains(face),
                    "{tag}: {face:?} vanished when the mesher changed \
                     (plain {plain:?} vs hollowed {cut:?})"
                );
            }
            assert!(
                cut.contains(&FaceKey::Bore),
                "{tag}: hollowing grew no bore ({cut:?})"
            );
        }

        // The box family names six sides either way - the headline case, and
        // the one where the swept mesher's profile tags have to reproduce
        // what the stock builder's normals say.
        let sides = [
            FaceKey::SidePx,
            FaceKey::SideNx,
            FaceKey::SidePz,
            FaceKey::SideNz,
            FaceKey::Top,
            FaceKey::Bottom,
        ];
        for kind in [
            GeneratorKind::default_primitive_for_tag("Cuboid").unwrap(),
            hollowed("Cuboid"),
        ] {
            let faces = enumerate_faces(&kind);
            for side in sides {
                assert!(faces.contains(&side), "cuboid lost {side:?}: {faces:?}");
            }
        }
    }

    /// #958: a box's four sides land on the triangles that actually face
    /// those directions. Aimed at the *swept* mesher (a hollow box), where
    /// the tags come from the profile rather than from the normals - so
    /// this catches a profile whose face labels are rotated or mirrored
    /// relative to the geometry, which no self-consistency check would.
    #[test]
    fn box_sides_match_their_triangle_normals() {
        let mut kind = GeneratorKind::default_primitive_for_tag("Cuboid").unwrap();
        if let Some(t) = kind.torture_mut() {
            t.hollow = Fp(0.5);
        }
        let built = build_primitive_mesh(&kind);
        let Some(VertexAttributeValues::Float32x3(nor)) =
            built.mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("no normals");
        };
        let Some(VertexAttributeValues::Float32x3(pos)) =
            built.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        let idx: Vec<usize> = built.mesh.indices().expect("indices").iter().collect();
        let mut checked = 0;
        for (t, tri) in idx.as_chunks::<3>().0.iter().enumerate() {
            let face = built.faces.face_of(t as u32).expect("addressed");
            if !matches!(
                face,
                FaceKey::SidePx | FaceKey::SideNx | FaceKey::SidePz | FaceKey::SideNz
            ) {
                continue;
            }
            // The rectangle profile repeats each corner with the two
            // adjoining face normals, so the quad *between* a corner pair is
            // zero-width: it renders nothing, and its averaged normal is the
            // diagonal between two sides rather than either one. It is
            // tagged with the side whose run it closes; only the triangles
            // that carry actual surface can be held to their normal.
            let (a, b, c) = (
                Vec3::from_array(pos[tri[0]]),
                Vec3::from_array(pos[tri[1]]),
                Vec3::from_array(pos[tri[2]]),
            );
            if (b - a).cross(c - a).length() < 1e-6 {
                continue;
            }
            let n = tri
                .iter()
                .fold(Vec3::ZERO, |acc, &i| acc + Vec3::from_array(nor[i]))
                .normalize_or_zero();
            assert_eq!(
                faces::box_face(n),
                face,
                "triangle {t} tagged {face:?} but its normal {n:?} faces elsewhere"
            );
            checked += 1;
        }
        assert!(checked > 0, "no side triangles found to check");
    }

    #[test]
    fn new_prims_and_cuts_build_valid_meshes() {
        let with_cut = |tag: &str, pc: [f32; 2], prc: [f32; 2], hollow: f32| {
            let mut k = GeneratorKind::default_primitive_for_tag(tag).unwrap();
            if let Some(t) = k.torture_mut() {
                t.path_cut = Fp2(pc);
                t.profile_cut = Fp2(prc);
                t.hollow = Fp(hollow);
            }
            k
        };
        let kinds = [
            GeneratorKind::default_primitive_for_tag("Wedge").unwrap(),
            GeneratorKind::default_primitive_for_tag("Helix").unwrap(),
            GeneratorKind::default_primitive_for_tag("Superellipsoid").unwrap(),
            GeneratorKind::default_primitive_for_tag("Spine").unwrap(),
            GeneratorKind::default_primitive_for_tag("Lathe").unwrap(),
            GeneratorKind::default_primitive_for_tag("BlobGroup").unwrap(),
            with_cut("Lathe", [0.0, 0.5], [0.0, 1.0], 0.0), // half-vase
            with_cut("Lathe", [0.0, 1.0], [0.0, 1.0], 0.5), // hollow vase shell
            with_cut("Lathe", [0.1, 0.9], [0.0, 1.0], 0.6), // cut hollow vase
            with_cut("Lathe", [0.0, 1.0], [0.2, 0.8], 0.0), // profile-trimmed band
            with_cut("Lathe", [0.1, 0.9], [0.3, 1.0], 0.5), // everything at once
            with_cut("BlobGroup", [0.0, 0.5], [0.0, 1.0], 0.0), // blob wedge
            with_cut("BlobGroup", [0.0, 1.0], [0.0, 0.5], 0.0), // blob slice
            with_cut("BlobGroup", [0.0, 0.75], [0.1, 0.9], 0.6), // blob everything
            with_cut("Cylinder", [0.0, 0.5], [0.0, 1.0], 0.0), // half-cylinder
            with_cut("Cylinder", [0.0, 1.0], [0.0, 1.0], 0.5), // pipe
            with_cut("Cylinder", [0.0, 0.5], [0.0, 1.0], 0.6), // gutter
            with_cut("Sphere", [0.0, 1.0], [0.5, 1.0], 0.0), // dome
            with_cut("Sphere", [0.0, 1.0], [0.0, 0.55], 0.7), // bowl
            with_cut("Sphere", [0.0, 0.5], [0.0, 1.0], 0.0), // half-sphere
            with_cut("Torus", [0.0, 0.5], [0.0, 1.0], 0.0), // arch
            with_cut("Torus", [0.0, 1.0], [0.0, 0.5], 0.0), // C-channel
            with_cut("Cone", [0.0, 0.5], [0.0, 1.0], 0.0),  // half-cone
            with_cut("Cone", [0.0, 1.0], [0.0, 1.0], 0.5),  // funnel shell
            with_cut("Cone", [0.25, 0.75], [0.0, 1.0], 0.4), // cut funnel
            with_cut("Capsule", [0.0, 1.0], [0.5, 1.0], 0.0), // pill top half
            with_cut("Capsule", [0.0, 0.5], [0.0, 1.0], 0.0), // capsule wedge
            with_cut("Capsule", [0.0, 1.0], [0.2, 0.8], 0.5), // hollow sleeve
            with_cut("Capsule", [0.0, 0.75], [0.1, 1.0], 0.3), // everything at once
            with_cut("Cuboid", [0.0, 0.75], [0.0, 1.0], 0.0), // pie-cut box
            with_cut("Cuboid", [0.0, 1.0], [0.0, 1.0], 0.5), // hollow box
            with_cut("Cuboid", [0.1, 0.6], [0.2, 0.9], 0.4), // box everything
            with_cut("Bevel", [0.0, 0.6], [0.0, 1.0], 0.5), // cut rounded box
            with_cut("Superellipsoid", [0.0, 0.5], [0.0, 1.0], 0.0), // pillow half
            with_cut("Superellipsoid", [0.0, 1.0], [0.4, 1.0], 0.6), // hollow dome
            with_cut("Spine", [0.0, 0.5], [0.0, 1.0], 0.0), // curved gutter
            with_cut("Spine", [0.0, 1.0], [0.2, 0.8], 0.5), // trimmed shell
            with_cut("Helix", [0.0, 1.0], [0.0, 0.5], 0.0), // coiled C-channel
            with_cut("Helix", [0.2, 0.8], [0.0, 1.0], 0.6), // hollow part-coil
            with_cut("Cylinder", [0.0, 1.0], [0.25, 0.75], 0.0), // vertical slice
            with_cut("Cone", [0.0, 1.0], [0.0, 0.6], 0.0),  // cone slice = frustum
        ];
        for k in &kinds {
            let tag = k.kind_tag();
            let mesh = mesh_of(k);
            let Some(VertexAttributeValues::Float32x3(pos)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("no positions for {tag}");
            };
            assert!(pos.len() >= 3, "too few verts for {tag}");
            for p in pos {
                assert!(
                    p[0].is_finite() && p[1].is_finite() && p[2].is_finite(),
                    "non-finite vertex in {tag}: {p:?}"
                );
            }
            assert!(
                mesh.indices().map(|i| i.len() >= 3).unwrap_or(false),
                "no indices for {tag}"
            );
            for n in normals(&mesh) {
                assert!(
                    (len(n) - 1.0).abs() < 1e-2,
                    "non-unit normal {n:?} in {tag}"
                );
            }
        }
    }
}
