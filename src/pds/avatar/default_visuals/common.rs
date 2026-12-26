//! Shared primitive vocabulary for the seeded craft types.
//!
//! Pure geometry plumbing: axis-rotation quaternion helpers and
//! primitive-kind constructors (torture triple zeroed). Material *finish*
//! lives in [`crate::seeded_defaults::MaterialKit`]; every family's builders
//! ([`super`]) build from this bin so geometry plumbing lives in exactly one
//! place. The part catalogue that built from it too, and the placement
//! helpers its assembler mounted slots with, retired in #1657.

use crate::pds::PrimCommon;
use crate::pds::generator::{Generator, GeneratorKind, LathePoint, SpinePoint};
use crate::pds::texture::SovereignMaterialSettings;
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, TransformData};

// ---------------------------------------------------------------------------
// Quaternion helpers
// ---------------------------------------------------------------------------

/// Rotation around X as a normalised `[x, y, z, w]` quaternion - points a
/// cone apex (local +Y) along ±Z, e.g. a forward-pointing prow ram.
pub(crate) fn quat_x(angle_rad: f32) -> [f32; 4] {
    let half = angle_rad * 0.5;
    [half.sin(), 0.0, 0.0, half.cos()]
}

/// Rotation around Y as a normalised `[x, y, z, w]` quaternion - yaws a part
/// in plan view, e.g. the root flip that turns a chassis to face −Z.
pub(crate) fn quat_y(angle_rad: f32) -> [f32; 4] {
    let half = angle_rad * 0.5;
    [0.0, half.sin(), 0.0, half.cos()]
}

/// Rotation around Z - lays wheel cylinders onto their axle and rolls hair
/// tufts / stabiliser fins off vertical.
pub(crate) fn quat_z(angle_rad: f32) -> [f32; 4] {
    let half = angle_rad * 0.5;
    [0.0, 0.0, half.sin(), half.cos()]
}

/// Hamilton product of two `[x, y, z, w]` quaternions: the rotation that
/// applies `b` first and then `a`.
///
/// Compose two rotations, `a` after `b`. Test-only from #1364, when the
/// redesigned skiff stopped laying its wheels with two; the airplane's
/// airscrew needs it again (#1617), its lower blade turned half round about
/// the shaft after its pitch.
pub(crate) fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub(crate) fn quat_xyzw(q: [f32; 4]) -> Fp4 {
    Fp4(q)
}

/// Identity rotation for transforms that don't turn their child.
pub(crate) fn id_quat() -> Fp4 {
    Fp4([0.0, 0.0, 0.0, 1.0])
}

// ---------------------------------------------------------------------------
// Node assembly
// ---------------------------------------------------------------------------

/// Wrap a [`GeneratorKind`] into a childless [`Generator`] node at
/// `translation` with `rotation`. Children are pushed onto the returned node
/// by the caller where needed.
pub(crate) fn prim(kind: GeneratorKind, translation: [f32; 3], rotation: Fp4) -> Generator {
    Generator {
        kind,
        transform: TransformData {
            translation: Fp3(translation),
            rotation,
            scale: Fp3([1.0, 1.0, 1.0]),
        },
        children: Vec::new(),
        audio: crate::pds::SovereignAudioConfig::None,
        spin: None,
        slide: None,
        swell: None,
        light: None,
        sound: None,
    }
}

// ---------------------------------------------------------------------------
// Primitive-kind constructors (torture triple zeroed)
// ---------------------------------------------------------------------------

pub(crate) fn cuboid(size: [f32; 3], material: SovereignMaterialSettings) -> GeneratorKind {
    GeneratorKind::Cuboid {
        size: Fp3(size),
        common: PrimCommon::with_material(material),
    }
}

/// A right-triangular prism in its `size` box: the slope rises from the
/// front-bottom edge (`+Z`, `-Y`) to the back-top one (`-Z`, `+Y`) across
/// the full width, so the `-Z` face is the upright one. The steam tug's
/// forefoot and stem are two (#1370): a sweep's end cap tilts with its path,
/// and a keel line rising as steeply as a bow's tilted it into a ram.
pub(crate) fn wedge(size: [f32; 3], material: SovereignMaterialSettings) -> GeneratorKind {
    GeneratorKind::Wedge {
        size: Fp3(size),
        common: PrimCommon::with_material(material),
    }
}

pub(crate) fn sphere(
    radius: f32,
    resolution: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Sphere {
        radius: Fp(radius),
        resolution,
        common: PrimCommon::with_material(material),
    }
}

pub(crate) fn cylinder(
    radius: f32,
    height: f32,
    resolution: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Cylinder {
        radius: Fp(radius),
        height: Fp(height),
        resolution,
        common: PrimCommon::with_material(material),
    }
}

// The smooth-blend SDF vocabulary (`blob_group` and its elements) lived here
// until #1363. It existed for the boat hull, which was a blob iso-surface
// nobody could predict - which is exactly why rails floated off it and every
// mount needed an embed fudge factor - and the redesign's owner decision 4 is
// that machines are built from swept and turned shapes, never blobs, because a
// blob reads as organic. Nothing left in this crate assembles one, so it is
// gone rather than kept warm; git history has it if a genuinely organic avatar
// part ever wants it back.

pub(crate) fn spine(
    points: &[([f32; 3], f32)],
    resolution: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Spine {
        points: points
            .iter()
            .map(|(p, r)| SpinePoint {
                position: Fp3(*p),
                radius: Fp(*r),
            })
            .collect(),
        resolution,
        samples_per_segment: 8,
        common: PrimCommon::with_material(material),
    }
}

/// A sweep through `points` (drawn frame), `samples` facets to a segment -
/// the fleet's sweep, sampled as a prototype sampled each part rather than
/// at the fleet's eight, and never under the sanitiser's two. The
/// airplane's (#1617) and the trainer's (#1621).
pub(crate) fn sweep(
    points: &[([f32; 3], f32)],
    res: u32,
    samples: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    let mut kind = spine(points, res, material);
    if let GeneratorKind::Spine {
        samples_per_segment,
        ..
    } = &mut kind
    {
        *samples_per_segment = samples;
    }
    kind
}

/// A straight round rod from `a` to `b` (drawn frame): a two-station sweep,
/// at the fewest samples a segment the sanitiser keeps.
pub(crate) fn rod(
    a: [f32; 3],
    b: [f32; 3],
    radius: f32,
    material: SovereignMaterialSettings,
) -> Generator {
    prim(
        sweep(&[(a, radius), (b, radius)], 8, 2, material),
        [0.0; 3],
        id_quat(),
    )
}

/// Box with rounded **vertical** edges - a pressed panel. Its chamfer runs
/// parallel to the Y extrusion axis, so `size` is `[width, depth, height]` and
/// a radiator shell standing across the nose wants a quarter turn about X;
/// authored the other way it lies flat like a tray (#1359's owner-steer
/// comment, found by render).
pub(crate) fn bevel(
    size: [f32; 3],
    bevel_radius: f32,
    segments: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Bevel {
        size: Fp3(size),
        bevel: Fp(bevel_radius),
        bevel_segments: segments,
        common: PrimCommon::with_material(material),
    }
}

/// Profile-revolve prim (#689): `points` are `(radius, height)` silhouette
/// stations bottom-to-top; `smooth` splines them.
pub(crate) fn lathe(
    points: &[(f32, f32)],
    resolution: u32,
    smooth: bool,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Lathe {
        points: points
            .iter()
            .map(|(r, h)| LathePoint {
                radius: Fp(*r),
                height: Fp(*h),
            })
            .collect(),
        resolution,
        smooth,
        common: PrimCommon::with_material(material),
    }
}

/// A Barr superellipsoid - the one prim that is a pressed panel with rounded
/// edges all round. `exponent_ns` shapes the vertical profile and
/// `exponent_ew` the horizontal section: small exponents are boxy (a flat roof
/// on upright sides), `1.0` is an ellipsoid. The roadster's hardtop cabin is
/// one (#1367), because a swept dome has no upright side for a window band to
/// face the chase camera from.
pub(crate) fn superellipsoid(
    half_extents: [f32; 3],
    exponent_ns: f32,
    exponent_ew: f32,
    latitudes: u32,
    longitudes: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Superellipsoid {
        half_extents: Fp3(half_extents),
        exponent_ns: Fp(exponent_ns),
        exponent_ew: Fp(exponent_ew),
        latitudes,
        longitudes,
        common: PrimCommon::with_material(material),
    }
}

#[cfg(test)]
pub(crate) fn cone(
    radius: f32,
    height: f32,
    resolution: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Cone {
        radius: Fp(radius),
        height: Fp(height),
        resolution,
        common: PrimCommon::with_material(material),
    }
}

pub(crate) fn torus(
    minor_radius: f32,
    major_radius: f32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Torus {
        minor_radius: Fp(minor_radius),
        major_radius: Fp(major_radius),
        minor_resolution: 12,
        major_resolution: 24,
        common: PrimCommon::with_material(material),
    }
}

/// Per-axis shaping for box bodies, for when the X and Z taper differ (a cabin greenhouse that narrows more across than
/// fore-aft) or a top-shear lean is wanted. `taper` scales `[x, z]` toward the
/// top (`1 - taper·t`, so `0.0` = straight, positive draws the top in,
/// negative flares it); `bend` is the quadratic top displacement; `shear`
/// slides the top linearly in `[x, z]` (a parallelepiped, edges stay straight).
/// On an 8-corner cuboid this turns the box into a frustum / wedge / leaning
/// prism - the cheapest de-blocking deform. Non-primitive kinds pass through.
pub(crate) fn with_shape(
    mut kind: GeneratorKind,
    taper: [f32; 2],
    bend: [f32; 3],
    shear: [f32; 2],
) -> GeneratorKind {
    if let Some(t) = kind.torture_mut() {
        t.taper = Fp2(taper);
        t.bend = Fp3(bend);
        t.shear = Fp2(shear);
    }
    kind
}

/// Per-axis taper at BOTH ends - [`with_shape`]'s sibling for a form that
/// narrows toward its top AND toward its base independently. `taper` scales
/// `[x, z]` toward the top (`1 - taper·t`) and `taper_bottom` toward the base
/// (`1 - taper_bottom·(1 - t)`), and the two compose, so one prim can be a
/// frustum, a lens or a spearhead.
///
/// The armoured car's hull plates are the first caller (#1375): a Bevel with
/// one bevel segment is an octagonal prism, and these two sliders cut it to
/// the hexagonal section its [`BodyPlan`](super::skiffs::BodyPlan)
/// publishes (`taper` 0.5 over the datum and `taper_bottom` 0.5 under it),
/// so an armour plate is one node with flat faces and hard edges. Nothing in
/// the family had ever written `taper_bottom`, which is why this sits beside
/// [`with_shape`] rather than inside it: adding it there would rewrite the
/// field on every part that has ever asked for a plain taper, and those dumps
/// are pinned.
pub(crate) fn with_taper(
    mut kind: GeneratorKind,
    taper: [f32; 2],
    taper_bottom: [f32; 2],
) -> GeneratorKind {
    if let Some(t) = kind.torture_mut() {
        t.taper = Fp2(taper);
        t.taper_bottom = Fp2(taper_bottom);
    }
    kind
}

/// Stamp the SL-style topology cuts onto a swept primitive (Sphere / Cylinder /
/// Cone / Torus / Tube): `path_cut` (`[begin, end]` kept angular fraction),
/// `profile_cut` (`[begin, end]` kept latitude band - domes / bowls), and
/// `hollow` (bore fraction). Non-swept kinds pass through unchanged. Honoured
/// by the unified sweep mesher in `crate::world_builder::prim`.
pub(crate) fn with_cut(
    mut kind: GeneratorKind,
    path_cut: [f32; 2],
    profile_cut: [f32; 2],
    hollow: f32,
) -> GeneratorKind {
    if let Some(t) = kind.torture_mut() {
        t.path_cut = Fp2(path_cut);
        t.profile_cut = Fp2(profile_cut);
        t.hollow = Fp(hollow);
    }
    kind
}

// ---------------------------------------------------------------------------
// Connectedness (test-only)
// ---------------------------------------------------------------------------

#[cfg(test)]
/// Where two trees first disagree, as a path plus what moved - so a
/// sanitiser rewrite names the part it touched instead of printing two
/// whole machines.
pub(crate) fn first_difference(a: &Generator, b: &Generator, path: &str) -> Option<String> {
    if a.kind != b.kind {
        return Some(format!(
            "{path} ({}): kind\n  {:?}\n  {:?}",
            a.kind.kind_tag(),
            a.kind,
            b.kind
        ));
    }
    // Rotations are compared with an epsilon: the sanitiser renormalises
    // every quaternion, which moves the last ulp of an already-normalised
    // one. `quat_x(FRAC_PI_2)` is exactly that case - sin and cos of a
    // quarter turn are both 0.70710677 and the pair's norm is a hair under
    // one - where a car is nothing but rotated nodes, and a runabout has her
    // wheel, her seat backs and her pods (#1372). The SLOOP met it for the
    // first time in #1379: unkitted she still authors no rotated node and
    // round-trips bit for bit, but a Pirate's gunports lie on the skin's own
    // normal and her roger's bones are laid over. Shared by both families'
    // round-trip guards.
    let turned =
        (0..4).any(|i| (a.transform.rotation.0[i] - b.transform.rotation.0[i]).abs() > 1e-5);
    if turned
        || a.transform.translation != b.transform.translation
        || a.transform.scale != b.transform.scale
    {
        return Some(format!(
            "{path} ({}): transform {:?} -> {:?}",
            a.kind.kind_tag(),
            a.transform,
            b.transform
        ));
    }
    // How a part moves is drawn too: a turn, a slide or a swell (#1944, the
    // floater's pulse) the sanitiser clamped would move it otherwise than
    // it was built to.
    if a.spin != b.spin || a.slide != b.slide || a.swell != b.swell {
        return Some(format!(
            "{path} ({}): motion {:?} {:?} {:?} -> {:?} {:?} {:?}",
            a.kind.kind_tag(),
            a.spin,
            a.slide,
            a.swell,
            b.spin,
            b.slide,
            b.swell
        ));
    }
    if a.children.len() != b.children.len() {
        return Some(format!("{path}: child count"));
    }
    a.children
        .iter()
        .zip(b.children.iter())
        .enumerate()
        .find_map(|(i, (ca, cb))| first_difference(ca, cb, &format!("{path}/{i}")))
}

/// What a vehicle DRAWS, read off its generator tree: whether every part
/// meets another ([`report`], [`assert_one_machine`]) and how far the whole
/// reaches ([`highest`], [`lowest`], [`widest`]).
///
/// A guard asks this rather than the arithmetic that placed a part, because
/// a part placed by a formula is exactly what the formula cannot check -
/// and it cannot be judged by eye either: a 2 cm gap between a strut and a
/// plate is invisible at the chase camera's distance and still a part that
/// floats. Least of all under a craft: the chase camera looks DOWN, at
/// `ORBIT_PITCH`, so nothing there is in frame at play distance - which is
/// how the owner found the roadster prototype's parts "not all properly
/// connected" after it had been judged by render (#1364). And a craft is
/// sound only as ONE connected component: a machine in two halves passes a
/// per-node check and is still not one machine.
///
/// Each node is read as the solid its mesher draws, from the mesher's own
/// code where that matters (#1393, #1577). Exact: a box; a Bevel's
/// rounded footprint, only its upright edges rounded; a Wedge under its
/// slope; a tube's flat end caps and its rings' own planes; the polygon
/// every round prim is drawn as - a cylinder, cone, torus, sweep and lathe
/// of resolution `n` is an `n`-gon, its faces as far in as `cos(pi / n)` of
/// its radius - with a sweep's rings in the mesher's own stations and
/// frames; a cone tapering to its apex; every cut, a path cut as the open
/// wedge it draws and a profile cut as the band or arc it keeps; and a
/// vertex deform (taper, bend, shear, twist, bulge, s-bend) through the
/// mesher's own map and its inverse - exact for a taper alone or a shear,
/// whose faces stay flat, and within a row's sag for a curving one (a bend,
/// a bulge, a taper at both ends), which the mesher draws in straight rows.
///
/// Within a facet's sag: a ball, read round - a whole one's icosphere is
/// round within half a percent, a cut one's UV sphere within its facets'
/// sag; and a Superellipsoid, read as its own surface - a hair generous
/// where its faces are chords inside it, a hair short past exponent 2,
/// where they bow out past it.
///
/// A hollow's bore is read as drawn too since #1723 - the last generous
/// reading #1577 left - at `hollow` of the radius, clamped as each mesher
/// clamps it, on a sweep, cylinder, cone, torus and lathe. Read solid, it
/// had hidden four craft whose parts sat in a bore clear of its wall: the
/// roadster's steering column, the ox-cart's roof, the autogyro's cowl ring
/// and the hybrid airship's ducted fans. A ball keeps its bore solid: its
/// drawn inner shell is chords inside a round bore, and no craft hollows a
/// ball. A bend that LIFTS a prim's top (`bend.y`) is refused outright - its
/// inverse is a root solve no craft has needed (#1393).
///
/// A grammar is read as the terminals it derives, each a part of its own
/// (`terminals`): a box or a frustum exactly, a turned one as the prism it is
/// drawn as, a cut sheet as its outline a millimetre thick either way. So
/// what a craft binds into one node must still touch, piece by piece.
///
/// Two parts meet when a sample of one - a point of its drawn surface - lies
/// inside the other, or when a witness does: where two of its sweeps,
/// cylinders, cones or square bars, or a block or a sheet and one of those,
/// face each other across the line their axes pass closest on (see [`meet`]).
/// The controls are `touch_reads_each_prim_as_the_mesher_draws_it`, against
/// `build_primitive_mesh` itself, and
/// `touch_reads_a_grammar_as_the_spawner_draws_it`, against the terminals the
/// spawner places.
#[cfg(test)]
pub(crate) mod touch {
    use std::cell::OnceCell;
    use std::collections::HashMap;
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    use std::fmt::Write;
    use std::hash::{DefaultHasher, Hasher};
    use std::sync::{Arc, LazyLock, Mutex};

    use bevy::math::{Quat, Vec2, Vec3};

    use crate::pds::generator::{Generator, GeneratorKind};
    use crate::world_builder::TerminalSolid;
    use crate::world_builder::for_touch::{
        DEFORM_ROWS, SpineStation, Torture, base_mesh, bevel_outline, deform_vertex, kept_stations,
        lathe_stations, spine_stations, torture_of, trim_profile_stations, undeform_vertex,
    };

    /// Stride through a resampled centreline, a profile or a ring of rings
    /// when sampling it for contact - every station would be far more samples
    /// than the question needs. The extents read every one.
    const STRIDE: usize = 2;
    /// Bands a deformed block is sampled in for contact (its extents read the
    /// mesher's own [`DEFORM_ROWS`]): a bend curves a block between its ends,
    /// so its corners alone would miss a side it meets mid-height.
    const SAMPLE_ROWS: u32 = 4;
    /// Windows of a tube under one chunk box: a point skips a chunk whole
    /// before it is asked about any window in it (#1393).
    const CHUNK: usize = 8;

    /// The solid of one node, in its own local frame.
    #[derive(Clone)]
    enum Shape {
        /// Half-extents.
        Block(Vec3),
        /// A Bevel: its mesher's own rounded-rectangle footprint
        /// ([`bevel_outline`], convex, counter-clockwise in x and z), upright
        /// through `half_h` either side of its middle - only its upright
        /// edges are rounded (#1577).
        Prism { half_h: f32, outline: Vec<Vec2> },
        /// A Wedge: its box, by half-extents, under its slope - the plane
        /// through its bottom-front and top-back edges, `y / h + z / d = 0`
        /// (`prisms.rs`, #1577).
        Wedge(Vec3),
        /// A Superellipsoid: the solid its mesher's parametric surface
        /// bounds, `(|x/a|^(2/ew) + |z/c|^(2/ew))^(ew/ns) + |y/b|^(2/ns) <= 1`
        /// (`superellipsoid.rs`, #1577) - read within its chord sag, as the
        /// round ball is, and past exponent 2, where its faces bow out past
        /// its surface, a hair short of them. `points` are the vertices it
        /// is drawn through and the centre of every face it draws.
        Lobe {
            half: Vec3,
            ns: f32,
            ew: f32,
            points: Vec<Vec3>,
        },
        /// A ball, read round - the icosphere a whole one is drawn as is
        /// round within half a percent, a cut one's UV sphere within its
        /// facets' sag - over `band`, the heights of the flat caps a profile
        /// cut closes it with, in its [`Section`]'s longitude wedge
        /// (`cuts::build_uv_sphere`, #1577).
        Ball {
            radius: f32,
            band: [f32; 2],
            section: Section,
        },
        /// Axis along local Y: Bevy's cylinder, a prism on its [`Section`],
        /// over `band`, the heights of its ends - those a profile cut keeps
        /// (#1577).
        Cylinder {
            radius: f32,
            band: [f32; 2],
            section: Section,
        },
        /// Bevy's cone: its [`Section`] of `radius` at `-half_h`, its apex at
        /// `+half_h`, over `band`, the heights a profile cut keeps (#1577).
        /// It was read as a cylinder before #1393 - a whole base radius of
        /// phantom solid round its tip.
        Cone {
            radius: f32,
            half_h: f32,
            band: [f32; 2],
            section: Section,
        },
        /// Bevy's torus: its minor [`Section`] swept round its major one - a
        /// cut torus's (`cuts::build_torus`) over the arcs its path and
        /// profile cuts keep (#1577).
        Ring {
            minor: f32,
            major: f32,
            major_section: Section,
            minor_section: Section,
        },
        /// The mesher's own stations (`sweeps::spine_stations`), each drawn
        /// as its [`Section`] in its parallel-transported frame, and each
        /// window's box - the segment's own, grown by its larger radius - so
        /// a point is tested only against the windows it could be inside, and
        /// the box round each [`CHUNK`] of windows, so it skips most of them
        /// in a few comparisons (#1393: a long hull sweep's far windows were
        /// most of the containment cost).
        Tube {
            stations: Vec<SpineStation>,
            section: Section,
            boxes: Vec<(Vec3, Vec3)>,
            chunks: Vec<(Vec3, Vec3)>,
        },
        /// The mesher's own `(radius, height)` profile stations
        /// (`sweeps::lathe_stations`), revolved about local Y on its
        /// [`Section`]. `dense` when they are a smooth profile's resample,
        /// whose stations the contact samples may stride; a raw profile's
        /// are every one a corner, and the one a stride skipped was the rim
        /// a roadster's tail lamp is set into its tail by.
        Revolve {
            profile: Vec<Vec2>,
            section: Section,
            dense: bool,
        },
        /// A sheet a grammar cuts: its outline, counter-clockwise in x and y,
        /// in the plane `z = 0`, drawn from both sides and without a
        /// thickness of its own.
        Sheet(Vec<Vec2>),
    }

    /// One node, or one terminal of a node's grammar, resolved into the
    /// root's frame.
    struct Part {
        name: String,
        translation: Vec3,
        rotation: Quat,
        scale: Vec3,
        shape: Shape,
        /// The deform the mesher moves this node's vertices with, and the
        /// undeformed height band it reads each vertex's `t` over - `None`
        /// when it draws the shape as authored (#1393 T1).
        deform: Option<(Torture, f32, f32)>,
        samples: Vec<Vec3>,
        /// A round prim's axis, window by window, for [`meet`]'s witnesses -
        /// empty for any other node, and for a round one under a deform or a
        /// non-uniform scale, whose sections are not the polygons drawn.
        axes: Vec<Axis>,
        /// [`edges_of`] it, once they are asked for.
        edges: OnceCell<Vec<[Vec3; 2]>>,
        /// The bounds of every vertex the node is drawn through - its extents.
        lo: Vec3,
        hi: Vec3,
        /// Those bounds grown past [`Part::contains`]' tolerance and a deformed
        /// row's sag, and for a tube the same box round each [`CHUNK`] of its
        /// windows: [`holds`] turns a point away on these before carrying it
        /// into the node's frame.
        reach: (Vec3, Vec3),
        chunk_reach: Vec<(Vec3, Vec3)>,
    }

    /// A stretch of a round prim's axis in the root's frame - one window of
    /// a tube, or a cylinder's or a cone's whole length - with the radius,
    /// the section and the section's frame at each end, and its box.
    struct Axis {
        ends: [Vec3; 2],
        radii: [f32; 2],
        frames: [(Vec3, Vec3); 2],
        section: Section,
        lo: Vec3,
        hi: Vec3,
    }

    impl Part {
        /// A world point in this node's own frame.
        fn local(&self, p: Vec3) -> Vec3 {
            (self.rotation.inverse() * (p - self.translation)) / self.scale
        }

        /// A point in this node's own frame, in the world's.
        fn world(&self, q: Vec3) -> Vec3 {
            self.translation + self.rotation * (self.scale * q)
        }

        fn contains(&self, p: Vec3) -> bool {
            const EPS: f32 = 1e-4;
            let q = self.local(p);
            // A deformed node holds a point exactly when its shape as
            // authored holds the point the deform carries there.
            let q = match self.deform {
                Some((torture, y_min, y_range)) => undeform_vertex(q, y_min, y_range, torture)
                    .expect("walk refuses a deform it cannot undo"),
                None => q,
            };
            match &self.shape {
                Shape::Block(h) => {
                    q.x.abs() <= h.x + EPS && q.y.abs() <= h.y + EPS && q.z.abs() <= h.z + EPS
                }
                Shape::Prism { half_h, outline } => {
                    let p = Vec2::new(q.x, q.z);
                    q.y.abs() <= half_h + EPS
                        && outline
                            .iter()
                            .zip(outline.iter().cycle().skip(1))
                            .all(|(&a, &b)| (b - a).perp_dot(p - a) >= -EPS * a.distance(b))
                }
                Shape::Wedge(h) => {
                    q.x.abs() <= h.x + EPS
                        && q.y.abs() <= h.y + EPS
                        && q.z.abs() <= h.z + EPS
                        && q.y * h.z + q.z * h.y <= EPS * h.y.hypot(h.z)
                }
                Shape::Lobe { half, ns, ew, .. } => {
                    // Asked a tolerance in toward its middle, as every other
                    // shape takes a point that near its surface.
                    let r = q.length();
                    let q = if r > EPS {
                        q * (1.0 - EPS / r)
                    } else {
                        Vec3::ZERO
                    };
                    lobe(q, *half, *ns, *ew) <= 1.0
                }
                Shape::Ball {
                    radius,
                    band,
                    section,
                } => {
                    let r = q.length();
                    r <= radius + EPS
                        && (band[0] - EPS..=band[1] + EPS).contains(&q.y)
                        && section.in_wedge(q.x, q.z, EPS)
                        && r >= section.hollow * radius - EPS
                }
                Shape::Cylinder {
                    radius,
                    band,
                    section,
                } => {
                    let reach = section.reach(q.x, q.z, EPS);
                    (band[0] - EPS..=band[1] + EPS).contains(&q.y)
                        && reach <= radius + EPS
                        && reach >= section.hollow * radius - EPS
                }
                Shape::Cone {
                    radius,
                    half_h,
                    band,
                    section,
                } => {
                    // Its section at any height is the base ring shrunk toward
                    // the apex: every lateral face runs from the tip to a base
                    // edge - and its bore's, the bore's.
                    let k = ((half_h - q.y) / (2.0 * half_h)).clamp(0.0, 1.0);
                    let reach = section.reach(q.x, q.z, EPS);
                    (band[0] - EPS..=band[1] + EPS).contains(&q.y)
                        && reach <= radius * k + EPS
                        && reach >= section.hollow * radius * k - EPS
                }
                Shape::Ring {
                    minor,
                    major,
                    major_section,
                    minor_section,
                } => {
                    // Between two vertices of the major ring every minor
                    // vertex runs along a chord, so in that face's own
                    // measure - its reach against the major ring - the
                    // section is the minor ring laid at the major radius.
                    let u = major_section.reach(q.x, q.z, EPS);
                    let reach = minor_section.reach(u - major, q.y, EPS);
                    reach <= minor + EPS && reach >= minor_section.hollow * minor - EPS
                }
                Shape::Tube {
                    stations,
                    section,
                    boxes,
                    chunks,
                } => {
                    let last = boxes.len().saturating_sub(1);
                    let window = |k: usize| {
                        let (sa, sb) = (&stations[k], &stations[k + 1]);
                        // Where between its two rings the point lies: on the
                        // plane through the centre, square to the tangent,
                        // both carried linearly from one ring to the next.
                        // The mesher joins the rings vertex to vertex, so
                        // that plane sweeps its wall, and a ring vertex lies
                        // on its own ring's plane and no other - where the
                        // chord's square, which a bend tilts off a ring's,
                        // read the rings of a bend half outside the tube.
                        let (dc, dt) = (sb.pos - sa.pos, sb.tangent - sa.tangent);
                        let rel = q - sa.pos;
                        let (qa, qb, qc) = (
                            -dc.dot(dt),
                            rel.dot(dt) - dc.dot(sa.tangent),
                            rel.dot(sa.tangent),
                        );
                        let disc = qb * qb - 4.0 * qa * qc;
                        let u = if qa.abs() < 1e-9 || disc < 0.0 {
                            if qb.abs() > 1e-12 { -qc / qb } else { 0.0 }
                        } else {
                            2.0 * qc / (-qb - qb.signum() * disc.sqrt())
                        };
                        // Behind this window's first ring or past its second
                        // the neighbouring window holds the point - and past
                        // a tube's first or last ring nothing does: the
                        // mesher closes a spine with FLAT caps on those rings
                        // (`sweeps.rs`). Clamped into a round cap, an end
                        // window read a whole end radius past the drawn one -
                        // over 100 mm on 13.8 % of the fleet's sweep ends,
                        // 856 mm at worst (#1393 T2b).
                        // The caps are asked whatever `u` came out as: a window
                        // too short to place a point in is no way past one.
                        let behind = qc < -EPS;
                        let beyond = (q - sb.pos).dot(sb.tangent) > EPS;
                        if (k == 0 && behind)
                            || (k == last && beyond)
                            || (u < 0.0 && behind)
                            || (u > 1.0 && beyond)
                        {
                            return false;
                        }
                        let u = u.clamp(0.0, 1.0);
                        let d = q - (sa.pos + dc * u);
                        let (n, b) = blended(
                            (sa.normal, sa.binormal, sa.radius),
                            (sb.normal, sb.binormal, sb.radius),
                            u,
                        );
                        // The section in the rings' own frames (#1393 T2a), in
                        // the units of a unit ring.
                        let r = sa.radius + (sb.radius - sa.radius) * u;
                        let tol = EPS / r.max(EPS);
                        match on_ring(d, n, b) {
                            Some((x, y)) => {
                                let reach = section.reach(x, y, tol);
                                reach <= 1.0 + tol && reach >= section.hollow - tol
                            }
                            None => d.length() <= EPS && section.hollow == 0.0,
                        }
                    };
                    // Boxes first, chunk then window: a point outside a box is
                    // outside every window under it, so the far reaches of a
                    // long sweep cost a few comparisons rather than a segment
                    // distance each.
                    let outside = |(lo, hi): &(Vec3, Vec3)| outside(q, *lo, *hi);
                    chunks.iter().enumerate().any(|(c, chunk)| {
                        !outside(chunk)
                            && (c * CHUNK..((c + 1) * CHUNK).min(boxes.len()))
                                .any(|k| !outside(&boxes[k]) && window(k))
                    })
                }
                // Point in the silhouette polygon, closed down the axis: the
                // lathe's caps are exactly that closure. Every face between two
                // profile stations is flat, so the section at any height is
                // the ring at the profile's radius there, and the point's
                // distance out is its reach. Hollow, its bore is the same
                // profile at `hollow` of its radius, open at either end
                // through its annular caps (#1577): a point in it is in the
                // profile at its reach over `hollow`, and not on it.
                Shape::Revolve {
                    profile, section, ..
                } => {
                    let reach = section.reach(q.x, q.z, EPS);
                    let (inside, on) = in_silhouette(profile, Vec2::new(reach, q.y), EPS);
                    let k = section.hollow;
                    let bored = k > 0.0 && {
                        let (inside, on) =
                            in_silhouette(profile, Vec2::new(reach / k, q.y), EPS / k);
                        inside && !on
                    };
                    (inside || on) && !bored
                }
                Shape::Sheet(outline) => {
                    q.z.abs() <= SHEET_HALF + EPS && in_outline(outline, Vec2::new(q.x, q.y), EPS)
                }
            }
        }
    }

    /// How far to either side of itself a sheet reaches for what it is on (m).
    ///
    /// A grammar's sheet has no thickness, and it is what paint, bunting and
    /// leaves are cut from: a figure painted on a sail has to stand a few
    /// millimetres off the cloth, or the two would flicker. That is on it, to
    /// anyone who looks - but no further than this is.
    const SHEET_HALF: f32 = 6e-3;

    /// Whether `p` lies in the simple polygon `outline`, or within `eps` of
    /// one of its edges.
    fn in_outline(outline: &[Vec2], p: Vec2, eps: f32) -> bool {
        let mut inside = false;
        for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            if (p - (a + ab * t)).length() <= eps {
                return true;
            }
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
    }

    /// How a mesher lays one ring of a round prim: `sides` faces across
    /// `span` radians from `a0` - the whole turn, or a path cut's kept arc,
    /// closed through the axis - with vertex `j` at `a0 + span * j / sides`.
    /// Every mesher starts a ring there: `sweeps.rs` from a station's normal
    /// toward its binormal, Bevy's cylinder, cone and torus and `cuts.rs`
    /// from `+X` toward `+Z`. Read round, a ring of resolution `n` stands
    /// `1 - cos(pi / n)` of its radius proud of the faces it is drawn with -
    /// half its radius at resolution 3 - and 60 % of the fleet's sweeps and
    /// 43 % of its cylinders are under resolution 8 (#1393 T2a). A path cut
    /// is part of the layout, not a trim of it: a half-pipe of three faces
    /// is half a hexagon, which no whole ring of resolution 3 draws.
    ///
    /// A hollow draws the same ring again inside it, scaled by `hollow`, and
    /// the solid is the band between the two (#1577).
    #[derive(Clone, Copy)]
    struct Section {
        a0: f32,
        span: f32,
        sides: u32,
        hollow: f32,
    }

    impl Section {
        fn whole(sides: u32) -> Self {
            Self {
                a0: 0.0,
                span: TAU,
                sides,
                hollow: 0.0,
            }
        }

        /// The ring a prim's resolution, path cut and hollow lay, the cut read
        /// as `cuts::path_cut_angles` reads it.
        fn of(sides: u32, kind: &GeneratorKind) -> Self {
            let [lo, hi] = kind.torture().map_or([0.0, 1.0], |t| t.path_cut.0);
            let (a0, span) = if hi >= lo {
                (lo * TAU, (hi - lo) * TAU)
            } else {
                (hi * TAU, (lo - hi) * TAU)
            };
            let hollow = bore_of(kind);
            if span >= TAU - 1e-3 {
                Self {
                    hollow,
                    ..Self::whole(sides)
                }
            } else {
                Self {
                    a0,
                    span,
                    sides,
                    hollow,
                }
            }
        }

        /// Whether `(x, y)` lies in the arc the ring keeps, or within `eps`
        /// of either cut face - as [`Self::reach`] reads it, without the
        /// polygon: what a ball, read round, is cut by.
        fn in_wedge(&self, x: f32, y: f32, eps: f32) -> bool {
            if self.is_whole() {
                return true;
            }
            let phi = (y.atan2(x) - self.a0).rem_euclid(TAU);
            let (past, back) = (phi - self.span, TAU - phi);
            phi <= self.span || x.hypot(y) * past.min(back).min(FRAC_PI_2).sin() <= eps
        }

        fn is_whole(&self) -> bool {
            self.span >= TAU - 1e-3
        }

        /// The circumradius of the ring whose boundary passes through
        /// `(x, y)`: a point lies inside the ring of circumradius `r` exactly
        /// when this is at most `r`, and the round reading, `hypot(x, y)`, is
        /// this with infinitely many sides. Infinite in a path cut's open
        /// wedge, except within `eps` of either cut face, which bounds it.
        fn reach(&self, x: f32, y: f32, eps: f32) -> f32 {
            let step = self.span / self.sides as f32;
            let mut phi = (y.atan2(x) - self.a0).rem_euclid(TAU);
            if phi > self.span {
                let (past, back) = (phi - self.span, TAU - phi);
                if x.hypot(y) * past.min(back).min(FRAC_PI_2).sin() > eps {
                    return f32::INFINITY;
                }
                phi = if past < back { self.span } else { 0.0 };
            }
            let face = self.a0 + ((phi / step).floor().min(self.sides as f32 - 1.0) + 0.5) * step;
            (x * face.cos() + y * face.sin()) / (step * 0.5).cos()
        }

        /// Every vertex the ring is drawn through, as `(cos, sin)` on the unit
        /// ring: the whole ring's `sides`, or a cut ring's `sides + 1` and,
        /// solid, the axis its cut faces run to - hollow, they run to its
        /// bore ([`Self::bore_corners`]).
        fn corners(&self) -> Vec<(f32, f32)> {
            let last = if self.is_whole() {
                self.sides - 1
            } else {
                self.sides
            };
            let mut out: Vec<(f32, f32)> = (0..=last)
                .map(|j| {
                    let (s, c) = (self.a0 + self.span * (j as f32 / self.sides as f32)).sin_cos();
                    (c, s)
                })
                .collect();
            if !self.is_whole() && self.hollow == 0.0 {
                out.push((0.0, 0.0));
            }
            out
        }

        /// Every vertex its bore is drawn through, as [`Self::corners`] gives
        /// them: none for a solid ring.
        fn bore_corners(&self) -> Vec<(f32, f32)> {
            if self.hollow == 0.0 {
                return Vec::new();
            }
            self.corners()
                .into_iter()
                .map(|(c, s)| (c * self.hollow, s * self.hollow))
                .collect()
        }
    }

    /// Whether `pt` - `(reach, height)` - lies in a lathe's silhouette, its
    /// `profile` closed down the axis as its caps close it; and whether it
    /// lies within `eps` of that outline, which counts as in, as on every
    /// other shape's surface: a crossing count alone says nothing there, and
    /// every vertex the lathe is drawn through lies on it.
    fn in_silhouette(profile: &[Vec2], pt: Vec2, eps: f32) -> (bool, bool) {
        let mut poly: Vec<Vec2> = profile.to_vec();
        poly.push(Vec2::new(0.0, profile[profile.len() - 1].y));
        poly.push(Vec2::new(0.0, profile[0].y));
        let mut inside = false;
        let mut on = false;
        for (&a, &b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
            let ab = b - a;
            let t = ((pt - a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0);
            on |= (pt - (a + ab * t)).length() <= eps;
            if (a.y > pt.y) != (b.y > pt.y) {
                let x = a.x + (pt.y - a.y) / (b.y - a.y) * (b.x - a.x);
                if pt.x < x {
                    inside = !inside;
                }
            }
        }
        (inside, on)
    }

    /// The band of its height a profile cut keeps, `0..1` from its bottom
    /// up, as the meshers clamp it (#1577).
    fn kept_band(kind: &GeneratorKind) -> [f32; 2] {
        let [t0, t1] = kind.torture().map_or([0.0, 1.0], |t| t.profile_cut.0);
        let t0 = t0.clamp(0.0, 1.0);
        [t0, t1.clamp(0.0, 1.0).max(t0 + 1e-3)]
    }

    /// The hollow `kind`'s mesher draws, as a share of its radius: as it
    /// clamps it, and nothing under a ten-thousandth (#1577).
    fn bore_of(kind: &GeneratorKind) -> f32 {
        let most = match kind {
            GeneratorKind::Cylinder { .. } | GeneratorKind::Cone { .. } => 0.999,
            _ => 0.99,
        };
        let k = kind.torture().map_or(0.0, |t| t.hollow.0).clamp(0.0, most);
        if k > 1e-4 { k } else { 0.0 }
    }

    /// The ring a window draws at `u` between two rings, each given as its
    /// frame's normal and binormal and its radius: the images of the unit
    /// ring's two axes. The mesher joins two rings vertex to vertex, so the
    /// ring between them is their linear blend, radius and frame together and
    /// never renormalised - a bent window's blended axes are SHORTER than
    /// either ring's, and its wall stands that much in from the radius.
    fn blended(a: (Vec3, Vec3, f32), b: (Vec3, Vec3, f32), u: f32) -> (Vec3, Vec3) {
        (
            (a.0 * a.2).lerp(b.0 * b.2, u),
            (a.1 * a.2).lerp(b.1 * b.2, u),
        )
    }

    /// The coordinates `(x, y)` that put `x * n + y * b` nearest `d`, on the
    /// ring whose axes are `n` and `b` - `None` for a ring collapsed to a point.
    fn on_ring(d: Vec3, n: Vec3, b: Vec3) -> Option<(f32, f32)> {
        let (nn, nb, bb) = (n.dot(n), n.dot(b), b.dot(b));
        let det = nn * bb - nb * nb;
        if det <= 1e-12 {
            return None;
        }
        let (dn, db) = (d.dot(n), d.dot(b));
        Some(((dn * bb - db * nb) / det, (db * nn - dn * nb) / det))
    }

    /// The points a shape is drawn through, in its local frame: every ring
    /// vertex of every `stride`-th station, profile station or major vertex
    /// (and the last station, so a tube's far cap is always read); a block's
    /// or a Bevel's corners at `rows + 1` heights, its side faces' centres
    /// between them and its end faces' centres; a Wedge's corners at `rows +
    /// 1` heights and its faces' centres; every `stride`-th of a
    /// Superellipsoid's points; a cylinder's or a cone's rings at `rows + 1`
    /// heights; a whole ball's six poles, and a cut one's rims and equator at
    /// its axes' and cut faces' bearings and whichever poles it keeps.
    fn vertices(shape: &Shape, stride: usize, rows: u32) -> Vec<Vec3> {
        let ring =
            |c: Vec3, u: Vec3, v: Vec3, r: f32, corners: &[(f32, f32)], out: &mut Vec<Vec3>| {
                for &(k, s) in corners {
                    out.push(c + (u * k + v * s) * r);
                }
            };
        let taken = |i: usize, n: usize| i.is_multiple_of(stride) || i + 1 == n;
        let mut out = Vec::new();
        match shape {
            Shape::Block(h) => {
                let at = |k: f32| -h.y + 2.0 * h.y * k / rows as f32;
                for k in 0..=rows {
                    for (sx, sz) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                        out.push(Vec3::new(sx * h.x, at(k as f32), sz * h.z));
                    }
                }
                for k in 0..rows {
                    let y = at(k as f32 + 0.5);
                    for (x, z) in [(h.x, 0.0), (-h.x, 0.0), (0.0, h.z), (0.0, -h.z)] {
                        out.push(Vec3::new(x, y, z));
                    }
                }
                out.push(Vec3::Y * h.y);
                out.push(-Vec3::Y * h.y);
            }
            Shape::Ball {
                radius,
                band,
                section,
            } => {
                let whole = section.is_whole() && section.hollow == 0.0;
                if whole && band[0] <= -radius && band[1] >= *radius {
                    for a in [Vec3::X, Vec3::Y, Vec3::Z] {
                        out.push(a * *radius);
                        out.push(-a * *radius);
                    }
                } else {
                    // Cut: its caps' rims and its equator where it keeps it,
                    // at its axes' bearings and its cut faces' within its
                    // wedge; its poles where it keeps them; its caps'
                    // middles.
                    let mut ys = vec![band[0], band[1]];
                    if band[0] < 0.0 && band[1] > 0.0 {
                        ys.push(0.0);
                    }
                    let bearings: Vec<(f32, f32)> = [0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2]
                        .into_iter()
                        .chain([section.a0, section.a0 + section.span])
                        .map(|a| (a.cos(), a.sin()))
                        .filter(|&(c, sn)| section.in_wedge(c, sn, 1e-6))
                        .collect();
                    for &y in &ys {
                        let rim = (radius * radius - y * y).max(0.0).sqrt();
                        if rim > 0.0 {
                            ring(Vec3::Y * y, Vec3::X, Vec3::Z, rim, &bearings, &mut out);
                        }
                    }
                    for y in [-*radius, *radius] {
                        if (band[0] - 1e-6..=band[1] + 1e-6).contains(&y) {
                            out.push(Vec3::Y * y);
                        }
                    }
                    out.push(Vec3::Y * band[0]);
                    out.push(Vec3::Y * band[1]);
                }
            }
            // In `rows` bands, as a block is, with its sides' centres.
            Shape::Prism { half_h, outline } => {
                let at = |k: f32| -half_h + 2.0 * half_h * k / rows as f32;
                let sides = || outline.iter().zip(outline.iter().cycle().skip(1));
                for k in 0..=rows {
                    let y = at(k as f32);
                    out.extend(outline.iter().map(|p| Vec3::new(p.x, y, p.y)));
                }
                for k in 0..rows {
                    let y = at(k as f32 + 0.5);
                    out.extend(sides().map(|(a, b)| {
                        let mid = (*a + *b) * 0.5;
                        Vec3::new(mid.x, y, mid.y)
                    }));
                }
                out.push(Vec3::Y * *half_h);
                out.push(-Vec3::Y * *half_h);
            }
            Shape::Wedge(h) => {
                for k in 0..=rows {
                    let y = -h.y + 2.0 * h.y * k as f32 / rows as f32;
                    for x in [-h.x, h.x] {
                        out.push(Vec3::new(x, y, -h.z));
                        out.push(Vec3::new(x, y, -h.z * y / h.y));
                    }
                }
                // Its five faces' centres: floor, back, slope and two ends.
                out.extend([
                    Vec3::new(0.0, -h.y, 0.0),
                    Vec3::new(0.0, 0.0, -h.z),
                    Vec3::ZERO,
                    Vec3::new(-h.x, -h.y / 3.0, -h.z / 3.0),
                    Vec3::new(h.x, -h.y / 3.0, -h.z / 3.0),
                ]);
            }
            // Its base mesh is drawn in the rows a deform wants already.
            Shape::Lobe { points, .. } => out.extend(points.iter().step_by(stride).copied()),
            // In `rows` bands when deformed, as their meshers draw them, so a
            // bulge or an s-bend reaches the extents.
            Shape::Cylinder {
                radius,
                band,
                section,
            } => {
                let (corners, bore) = (section.corners(), section.bore_corners());
                for k in 0..=rows {
                    let y = band[0] + (band[1] - band[0]) * k as f32 / rows as f32;
                    ring(Vec3::Y * y, Vec3::X, Vec3::Z, *radius, &corners, &mut out);
                    ring(Vec3::Y * y, Vec3::X, Vec3::Z, *radius, &bore, &mut out);
                }
            }
            Shape::Cone {
                radius,
                half_h,
                band,
                section,
            } => {
                let (corners, bore) = (section.corners(), section.bore_corners());
                for k in 0..=rows {
                    let y = band[0] + (band[1] - band[0]) * k as f32 / rows as f32;
                    let at = radius * ((half_h - y) / (2.0 * half_h)).clamp(0.0, 1.0);
                    if at <= 1e-6 {
                        // Its apex.
                        out.push(Vec3::Y * y);
                        continue;
                    }
                    ring(Vec3::Y * y, Vec3::X, Vec3::Z, at, &corners, &mut out);
                    ring(Vec3::Y * y, Vec3::X, Vec3::Z, at, &bore, &mut out);
                }
            }
            Shape::Ring {
                minor,
                major,
                major_section,
                minor_section,
            } => {
                let mut minor_ring = minor_section.corners();
                minor_ring.extend(minor_section.bore_corners());
                // A cut major arc ends in caps across the tube, never at the
                // ring's axis.
                let majors: Vec<(f32, f32)> = major_section
                    .corners()
                    .into_iter()
                    .filter(|&corner| corner != (0.0, 0.0))
                    .collect();
                for (j, &(k, s)) in majors.iter().enumerate() {
                    if taken(j, majors.len()) {
                        let dir = Vec3::new(k, 0.0, s);
                        ring(dir * *major, dir, Vec3::Y, *minor, &minor_ring, &mut out);
                    }
                }
            }
            Shape::Tube {
                stations, section, ..
            } => {
                let corners = section.corners();
                for (i, st) in stations.iter().enumerate() {
                    if taken(i, stations.len()) {
                        ring(
                            st.pos,
                            st.normal,
                            st.binormal,
                            st.radius,
                            &corners,
                            &mut out,
                        );
                    }
                }
            }
            Shape::Revolve {
                profile,
                section,
                dense,
            } => {
                let (corners, bore) = (section.corners(), section.bore_corners());
                for (i, s) in profile.iter().enumerate() {
                    if !dense || taken(i, profile.len()) {
                        ring(Vec3::Y * s.y, Vec3::X, Vec3::Z, s.x, &corners, &mut out);
                        ring(Vec3::Y * s.y, Vec3::X, Vec3::Z, s.x, &bore, &mut out);
                    }
                }
            }
            // Its corners, the middles of its edges and its own middle.
            Shape::Sheet(outline) => {
                let middle = outline.iter().sum::<Vec2>() / outline.len() as f32;
                if in_outline(outline, middle, 0.0) {
                    out.push(middle.extend(0.0));
                }
                for (&a, &b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                    out.push(a.extend(0.0));
                    out.push(a.midpoint(b).extend(0.0));
                }
            }
        }
        out
    }

    /// The hash of what is written to it.
    struct Spelt(DefaultHasher);

    impl Write for Spelt {
        fn write_str(&mut self, words: &str) -> std::fmt::Result {
            self.0.write(words.as_bytes());
            Ok(())
        }
    }

    /// One of a grammar's terminals in its own frame in metres, and where
    /// that frame lies in the node's.
    type Terminal = (Shape, Torture, Vec3, Quat);

    /// [`derived`], each grammar parsed once: the guards of a family measure
    /// the same craft again and again - her lowest point, her highest, what
    /// she touches - and reading her grammars was half of their time (#2049).
    /// Kept by the hash of the node's own numbers, not of its record: a craft
    /// as built and as saved differ by the wire's 0.1 mm, and are read apart.
    fn terminals(kind: &GeneratorKind, path: &str) -> Arc<Vec<Terminal>> {
        static READ: LazyLock<Mutex<HashMap<u64, Arc<Vec<Terminal>>>>> =
            LazyLock::new(Default::default);
        let mut spelt = Spelt(DefaultHasher::new());
        write!(spelt, "{kind:?}").expect("a hasher takes every word");
        let key = spelt.0.finish();
        // Not held while a grammar is read: another test's is not waited for,
        // and a grammar that draws nothing leaves the rest of the suite its lock.
        let read = READ.lock().expect("no reader panics").get(&key).cloned();
        read.unwrap_or_else(|| {
            let out = Arc::new(derived(kind, path));
            let mut read = READ.lock().expect("no reader panics");
            read.insert(key, Arc::clone(&out));
            out
        })
    }

    /// What a grammar's terminals are: derived and placed exactly as the
    /// spawner does it (`ShapeDef::derive`, `ShapeDef::bake`).
    fn derived(kind: &GeneratorKind, path: &str) -> Vec<Terminal> {
        let def = kind.shape_def().expect("a Shape node");
        let model = def
            .derive()
            .unwrap_or_else(|e| panic!("{path}: a craft's grammar draws nothing: {}", e.message()));
        let still = torture_of(kind);
        let mut out = Vec::with_capacity(model.terminals.len());
        for terminal in &model.terminals {
            let bake = def.bake(terminal);
            let half = bake.transform.scale.abs() * 0.5;
            let narrowed = |taper: f32| Torture {
                // A pyramid's tip is a point, which no deform can undo.
                taper: Vec2::splat(taper.min(0.98)),
                ..still
            };
            let (shape, torture) = match bake.solid() {
                TerminalSolid::Block(taper) => (Shape::Block(half), narrowed(taper)),
                TerminalSolid::Turned(taper, sides) => {
                    assert!(
                        (half.x - half.z).abs() < 1e-3,
                        "{path}: touch reads a grammar's turned terminal round, not oval - \
                         teach it the oval before a craft turns one"
                    );
                    // Its two rings, as the mesher joins them: a frustum is
                    // a sweep of one window, and keeps its axis for `meet`.
                    let ring = |end: f32, radius: f32| SpineStation {
                        pos: Vec3::Y * (end * half.y),
                        radius,
                        tangent: Vec3::Y,
                        normal: Vec3::X,
                        binormal: Vec3::Z,
                        slope: 0.0,
                    };
                    let stations = vec![ring(-1.0, half.x), ring(1.0, half.x * (1.0 - taper))];
                    (tube(stations, Section::whole(sides)), still)
                }
                TerminalSolid::Sheet(outline) => {
                    let size = bake.transform.scale;
                    let outline = outline
                        .iter()
                        .map(|p| Vec2::new((p.x - 0.5) * size.x, (p.y - 0.5) * size.y));
                    (Shape::Sheet(outline.collect()), still)
                }
            };
            out.push((
                shape,
                torture,
                bake.transform.translation,
                bake.transform.rotation,
            ));
        }
        out
    }

    /// The tube through `stations`, each drawn as its `section`.
    fn tube(stations: Vec<SpineStation>, section: Section) -> Shape {
        // Grown by the contains test's own EPS too, so the box never
        // turns away a point the test would take.
        let boxes: Vec<(Vec3, Vec3)> = stations
            .windows(2)
            .map(|w| {
                let reach = Vec3::splat(w[0].radius.max(w[1].radius) + 1e-3);
                (
                    w[0].pos.min(w[1].pos) - reach,
                    w[0].pos.max(w[1].pos) + reach,
                )
            })
            .collect();
        let chunks = boxes
            .chunks(CHUNK)
            .map(|run| {
                run.iter()
                    .fold(run[0], |(lo, hi), (l, h)| (lo.min(*l), hi.max(*h)))
            })
            .collect();
        Shape::Tube {
            stations,
            section,
            boxes,
            chunks,
        }
    }

    fn shape_of(kind: &GeneratorKind) -> Shape {
        match kind {
            GeneratorKind::Cuboid { size, .. } => Shape::Block(Vec3::from(size.0) * 0.5),
            GeneratorKind::Bevel {
                size,
                bevel,
                bevel_segments,
                ..
            } => {
                let half = Vec3::from(size.0) * 0.5;
                Shape::Prism {
                    half_h: half.y,
                    outline: bevel_outline(half.x, half.z, bevel.0, *bevel_segments),
                }
            }
            GeneratorKind::Wedge { size, .. } => Shape::Wedge(Vec3::from(size.0) * 0.5),
            GeneratorKind::Superellipsoid {
                half_extents,
                exponent_ns,
                exponent_ew,
                ..
            } => {
                let (drawn, faces) = base_mesh(kind);
                let mut points: Vec<Vec3> = faces
                    .iter()
                    .map(|&[a, b, c]| (drawn[a] + drawn[b] + drawn[c]) / 3.0)
                    .collect();
                points.extend(drawn);
                points.sort_unstable_by(|a, b| a.to_array().partial_cmp(&b.to_array()).unwrap());
                points.dedup();
                Shape::Lobe {
                    half: Vec3::from(half_extents.0),
                    ns: exponent_ns.0,
                    ew: exponent_ew.0,
                    points,
                }
            }
            GeneratorKind::Sphere { radius, .. } => {
                // A profile cut keeps a band of latitudes, from the south
                // pole at 0 to the north at 1.
                let [t0, t1] = kept_band(kind);
                let at = |t: f32| radius.0 * (-FRAC_PI_2 + t * PI).sin();
                // Its bore stays solid: the drawn inner shell's faces are
                // chords INSIDE a round bore, which would read the shell
                // thinner than it is drawn - and no craft hollows a ball.
                Shape::Ball {
                    radius: radius.0,
                    band: [at(t0), at(t1)],
                    section: Section {
                        hollow: 0.0,
                        ..Section::of(4, kind)
                    },
                }
            }
            GeneratorKind::Cylinder {
                radius,
                height,
                resolution,
                ..
            } => Shape::Cylinder {
                radius: radius.0,
                band: kept_band(kind).map(|t| height.0 * (t - 0.5)),
                section: Section::of((*resolution).max(3), kind),
            },
            GeneratorKind::Cone {
                radius,
                height,
                resolution,
                ..
            } => Shape::Cone {
                radius: radius.0,
                half_h: height.0 * 0.5,
                band: kept_band(kind).map(|t| height.0 * (t - 0.5)),
                section: Section::of((*resolution).max(3), kind),
            },
            GeneratorKind::Torus {
                minor_radius,
                major_radius,
                minor_resolution,
                major_resolution,
                ..
            } => {
                let (minor_sides, major_sides) =
                    ((*minor_resolution).max(3), (*major_resolution).max(3));
                let cut = kind.torture().is_some_and(|t| !t.cuts_are_identity());
                // Cut, the torus is `build_torus`'s, its minor arc kept from
                // the tube's top pole round - a quarter turn on from the
                // outer equator Bevy's whole ring starts its minor ring at.
                let minor_section = if cut {
                    let [t0, t1] = kind.torture().map_or([0.0, 1.0], |t| t.profile_cut.0);
                    Section {
                        a0: t0 * TAU + FRAC_PI_2,
                        span: ((t1 - t0) * TAU).min(TAU),
                        sides: minor_sides,
                        hollow: bore_of(kind),
                    }
                } else {
                    Section::whole(minor_sides)
                };
                Shape::Ring {
                    minor: minor_radius.0,
                    major: major_radius.0,
                    major_section: Section {
                        hollow: 0.0,
                        ..Section::of(major_sides, kind)
                    },
                    minor_section,
                }
            }
            GeneratorKind::Spine {
                points,
                resolution,
                samples_per_segment,
                ..
            } => {
                // Only the stations the mesher keeps under the path trim: a
                // sail drawn in bands is a band each, not the whole sail.
                let all = spine_stations(
                    &points
                        .iter()
                        .map(|p| (Vec3::from(p.position.0), p.radius.0))
                        .collect::<Vec<_>>(),
                    *samples_per_segment,
                );
                let [t0, t1] = kind.torture().map_or([0.0, 1.0], |t| t.profile_cut.0);
                let kept = kept_stations(&all, t0, t1);
                let stations: Vec<SpineStation> = all
                    .into_iter()
                    .skip(*kept.start())
                    .take(kept.end() - kept.start() + 1)
                    .collect();
                tube(stations, Section::of((*resolution).clamp(3, 64), kind))
            }
            GeneratorKind::Lathe {
                points,
                resolution,
                smooth,
                ..
            } => {
                // As much of the profile as its profile cut keeps (#1577).
                let [t0, t1] = kind.torture().map_or([0.0, 1.0], |t| t.profile_cut.0);
                Shape::Revolve {
                    profile: trim_profile_stations(
                        lathe_stations(
                            &points
                                .iter()
                                .map(|p| (p.radius.0, p.height.0))
                                .collect::<Vec<_>>(),
                            *smooth,
                        ),
                        t0,
                        t1,
                    ),
                    section: Section::of((*resolution).clamp(3, 128), kind),
                    dense: *smooth,
                }
            }
            other => panic!(
                "touch: no solid for {} - teach this helper the prim before \
                 a craft uses it",
                other.kind_tag()
            ),
        }
    }

    /// `node` and every node under it, resolved into the root's frame - with
    /// what [`meet`] asks of a node (its samples, its chunk boxes, its axes)
    /// only when `contact` wants it: the extents read nothing but a node's
    /// vertices, and the air-draft and gateway sweeps read nothing but those.
    fn walk(
        node: &Generator,
        t: Vec3,
        r: Quat,
        s: Vec3,
        path: String,
        out: &mut Vec<Part>,
        contact: bool,
    ) {
        let lt = Vec3::from(node.transform.translation.0);
        let lr = Quat::from_array(node.transform.rotation.0).normalize();
        let ls = Vec3::from(node.transform.scale.0);
        let wt = t + r * (s * lt);
        let wr = r * lr;
        let ws = s * ls;
        debug_assert!(
            (s.x - s.y).abs() < 1e-4 && (s.y - s.z).abs() < 1e-4 || lr.is_near_identity(),
            "{path}: a non-uniform scale over a rotation is not a similarity, \
             so this helper cannot resolve it exactly"
        );
        if matches!(node.kind, GeneratorKind::Shape { .. }) {
            // A grammar is a part for each terminal it draws, so a rope that
            // hangs in the air is told of by its own number, and what is
            // bound into one node is held together by touching and not by
            // being written down together.
            assert!(
                (ws.x - ws.y).abs() < 1e-4 && (ws.y - ws.z).abs() < 1e-4,
                "{path}: a grammar under a scale that is not the same every way \
                 shears its turned terminals, so this helper cannot resolve them"
            );
            let drawn = terminals(&node.kind, &path);
            for (i, (shape, torture, at, turn)) in drawn.iter().cloned().enumerate() {
                let name = format!("{path}:Shape[{i}]");
                let (wt, wr) = (wt + wr * (ws * at), wr * turn);
                out.push(resolved(name, [wt, ws], wr, shape, torture, contact));
            }
        } else {
            let name = format!("{path}:{}", node.kind.kind_tag());
            let (shape, torture) = (shape_of(&node.kind), torture_of(&node.kind));
            out.push(resolved(name, [wt, ws], wr, shape, torture, contact));
        }
        for (i, child) in node.children.iter().enumerate() {
            walk(child, wt, wr, ws, format!("{path}/{i}"), out, contact);
        }
    }

    /// `shape` as the part `name`, at the place, scale and turn it has in the
    /// root's frame, its vertices moved by `torture`.
    fn resolved(
        name: String,
        [wt, ws]: [Vec3; 2],
        wr: Quat,
        shape: Shape,
        torture: Torture,
        contact: bool,
    ) -> Part {
        let path = &name;
        // The mesher deforms a prim over the height band its undeformed
        // vertices span (`torture::apply_vertex_torture`).
        let deform = (!torture.is_identity()).then(|| {
            let (y_min, y_max) = vertices(&shape, 1, 1)
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    (lo.min(p.y), hi.max(p.y))
                });
            let y_range = (y_max - y_min).max(1e-6);
            assert!(
                undeform_vertex(Vec3::ZERO, y_min, y_range, torture).is_some(),
                "{path}: touch cannot undo a bend that lifts a prim's top \
                 (bend.y) - teach it the root solve before a craft authors one"
            );
            assert!(
                !matches!(shape, Shape::Ball { .. }),
                "{path}: touch reads a ball by its six poles, which a deform \
                 does not carry to its extents - teach it the icosphere first"
            );
            (torture, y_min, y_range)
        });
        let to_root = |p: Vec3| {
            let p = match deform {
                Some((torture, y_min, y_range)) => deform_vertex(p, y_min, y_range, torture),
                None => p,
            };
            wt + wr * (ws * p)
        };
        let (rows, sample_rows) = match deform {
            Some(_) => (DEFORM_ROWS, SAMPLE_ROWS),
            None => (1, 1),
        };
        // The extents read every vertex the mesher draws, not the samples:
        // a polygon reaches furthest at a vertex, and the station a sweep
        // reaches highest at need not be one the contact samples take.
        let outline: Vec<Vec3> = match (&shape, deform) {
            // Undeformed, a tube's rings are carried into the root's frame by
            // their stations: the frame is affine, so a ring point is its
            // station's carried centre plus its carried axes, three
            // transforms a station rather than one a vertex - most of the
            // walk's cost in an unoptimised build (#1393).
            (
                Shape::Tube {
                    stations, section, ..
                },
                None,
            ) => {
                let corners = section.corners();
                let carry = |v: Vec3| wr * (ws * v);
                let mut out = Vec::with_capacity(stations.len() * corners.len());
                for st in stations {
                    let (c, n, b) = (
                        wt + carry(st.pos),
                        carry(st.normal * st.radius),
                        carry(st.binormal * st.radius),
                    );
                    out.extend(corners.iter().map(|&(k, s)| c + n * k + b * s));
                }
                out
            }
            _ => vertices(&shape, 1, rows).into_iter().map(to_root).collect(),
        };
        // A tube cut to a band is drawn through its bore's corners as well, and
        // they lie outside the hull of its outer ring; a whole ring's do not.
        let bores: Vec<Vec3> = match &shape {
            Shape::Tube {
                stations, section, ..
            } if !section.is_whole() => {
                let bore = section.bore_corners();
                let ring = |st: &SpineStation| {
                    let (c, n, b, r) = (st.pos, st.normal, st.binormal, st.radius);
                    bore.iter()
                        .map(move |&(k, s)| c + (n * k + b * s) * r)
                        .collect::<Vec<_>>()
                };
                stations.iter().flat_map(ring).map(to_root).collect()
            }
            _ => Vec::new(),
        };
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for &p in outline.iter().chain(&bores) {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        // A tube's outline is its rings in station order, so its samples -
        // every `STRIDE`-th ring and the last - and the box round each chunk
        // of windows are read off it rather than built again. A window is the
        // solid between two rings, inside the hull of their vertices, so the
        // box round a chunk's rings bounds the chunk.
        const MARGIN: Vec3 = Vec3::splat(1e-3);
        let (samples, chunk_reach) = match &shape {
            _ if !contact => (Vec::new(), Vec::new()),
            Shape::Tube {
                stations, section, ..
            } => {
                let m = section.corners().len();
                let rings: Vec<&[Vec3]> = outline.chunks(m).collect();
                debug_assert_eq!(rings.len(), stations.len(), "{path}: a ring per station");
                let taken = |i: usize| i.is_multiple_of(STRIDE) || i + 1 == rings.len();
                let mut samples: Vec<Vec3> = rings
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| taken(i))
                    .flat_map(|(_, r)| r.iter().copied())
                    .collect();
                // A hollow tube's bore wall too (#1577), each sampled ring
                // drawn in to its bore in the tube's own frame and carried as
                // its vertices are.
                let bore = section.bore_corners();
                for (_, st) in stations.iter().enumerate().filter(|&(i, _)| taken(i)) {
                    samples.extend(bore.iter().map(|&(c, sn)| {
                        to_root(st.pos + (st.normal * c + st.binormal * sn) * st.radius)
                    }));
                }
                let inner = bores.len() / rings.len();
                let chunks = (0..rings.len() - 1)
                    .collect::<Vec<_>>()
                    .chunks(CHUNK)
                    .map(|run| {
                        let (mut clo, mut chi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                        for &k in run {
                            let bore = &bores[k * inner..(k + 2) * inner];
                            for &p in rings[k].iter().chain(rings[k + 1]).chain(bore) {
                                clo = clo.min(p);
                                chi = chi.max(p);
                            }
                        }
                        (clo - MARGIN, chi + MARGIN)
                    })
                    .collect();
                (samples, chunks)
            }
            // A sheet lies ON what is within its reach to either side of it,
            // so it is asked there too: a small figure amid a broad board has
            // no corner of the board under it to tell of the contact.
            Shape::Sheet(_) => (
                vertices(&shape, 1, 1)
                    .into_iter()
                    .flat_map(|p| {
                        [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(|s| p + Vec3::Z * s * SHEET_HALF)
                    })
                    .map(to_root)
                    .collect(),
                Vec::new(),
            ),
            _ => (
                vertices(&shape, STRIDE, sample_rows)
                    .into_iter()
                    .map(to_root)
                    .collect(),
                Vec::new(),
            ),
        };
        let uniform = (ws.x - ws.y).abs() < 1e-4 && (ws.y - ws.z).abs() < 1e-4;
        let axes = match deform {
            None if uniform && contact => axes_of(&shape, |p| wt + wr * (ws * p), wr, ws.x),
            _ => Vec::new(),
        };
        let reach = MARGIN
            + match &shape {
                Shape::Sheet(_) if contact => Vec3::splat(SHEET_HALF),
                _ => Vec3::ZERO,
            };
        let reach = (lo - reach, hi + reach);
        Part {
            name,
            translation: wt,
            rotation: wr,
            scale: ws,
            shape,
            deform,
            samples,
            axes,
            edges: OnceCell::new(),
            lo,
            hi,
            reach,
            chunk_reach,
        }
    }

    /// The axis of a round shape, window by window, carried into the root's
    /// frame by `to_root`, its rotation `rot` and its uniform scale `s`.
    fn axes_of(shape: &Shape, to_root: impl Fn(Vec3) -> Vec3, rot: Quat, s: f32) -> Vec<Axis> {
        let axis =
            |ends: [Vec3; 2], radii: [f32; 2], frames: [(Vec3, Vec3); 2], section: Section| {
                let reach = Vec3::splat(radii[0].max(radii[1]) + 1e-3);
                Axis {
                    ends,
                    radii,
                    frames,
                    section,
                    lo: ends[0].min(ends[1]) - reach,
                    hi: ends[0].max(ends[1]) + reach,
                }
            };
        let upright = (rot * Vec3::X, rot * Vec3::Z);
        match shape {
            Shape::Cylinder {
                radius,
                band,
                section,
            } => vec![axis(
                [to_root(Vec3::Y * band[0]), to_root(Vec3::Y * band[1])],
                [radius * s, radius * s],
                [upright, upright],
                *section,
            )],
            Shape::Cone {
                radius,
                half_h,
                band,
                section,
            } => {
                let at = |y: f32| radius * s * ((half_h - y) / (2.0 * half_h)).clamp(0.0, 1.0);
                vec![axis(
                    [to_root(Vec3::Y * band[0]), to_root(Vec3::Y * band[1])],
                    [at(band[0]), at(band[1])],
                    [upright, upright],
                    *section,
                )]
            }
            Shape::Tube {
                stations, section, ..
            } => stations
                .windows(2)
                .map(|w| {
                    axis(
                        [to_root(w[0].pos), to_root(w[1].pos)],
                        [w[0].radius * s, w[1].radius * s],
                        [
                            (rot * w[0].normal, rot * w[0].binormal),
                            (rot * w[1].normal, rot * w[1].binormal),
                        ],
                        *section,
                    )
                })
                .collect(),
            // A square bar is a rod of four sides: two that cross meet in
            // the middle of neither, where no corner of either lies.
            Shape::Block(h) if h.y > 2.0 * h.x && (h.x - h.z).abs() < 1e-4 => {
                let reach = h.x * std::f32::consts::SQRT_2 * s;
                vec![axis(
                    [to_root(Vec3::NEG_Y * h.y), to_root(Vec3::Y * h.y)],
                    [reach, reach],
                    [upright, upright],
                    Section {
                        a0: std::f32::consts::FRAC_PI_4,
                        ..Section::whole(4)
                    },
                )]
            }
            _ => Vec::new(),
        }
    }

    /// Where two segments pass closest, as each one's parameter along
    /// itself (Ericson, Real-Time Collision Detection 5.1.9).
    fn closest_params([p1, q1]: [Vec3; 2], [p2, q2]: [Vec3; 2]) -> (f32, f32) {
        let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
        let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
        if a <= 1e-12 && e <= 1e-12 {
            return (0.0, 0.0);
        }
        if a <= 1e-12 {
            return (0.0, (f / e).clamp(0.0, 1.0));
        }
        let c = d1.dot(r);
        if e <= 1e-12 {
            return ((-c / a).clamp(0.0, 1.0), 0.0);
        }
        let b = d1.dot(d2);
        let denom = a * e - b * b;
        let mut s = if denom > 1e-12 {
            ((b * f - c * e) / denom).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mut t = (b * s + f) / e;
        if t < 0.0 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else if t > 1.0 {
            t = 1.0;
            s = ((b - c) / a).clamp(0.0, 1.0);
        }
        (s, t)
    }

    /// The point of `w`'s drawn surface at `s` along it, out from its axis
    /// toward `toward` taken in the section's own plane - `None` when that
    /// direction runs along the axis or into a path cut's open wedge.
    fn facing(w: &Axis, s: f32, toward: Vec3) -> Option<Vec3> {
        let (n, b) = blended(
            (w.frames[0].0, w.frames[0].1, w.radii[0]),
            (w.frames[1].0, w.frames[1].1, w.radii[1]),
            s,
        );
        let (x, y) = on_ring(toward, n, b)?;
        let reach = w.section.reach(x, y, 0.0);
        if !reach.is_finite() || reach < 1e-9 {
            return None;
        }
        Some(w.ends[0].lerp(w.ends[1], s) + (n * x + b * y) / reach)
    }

    /// Whether `q` lies outside the box `lo..hi`. Spelt out lane by lane: in
    /// an unoptimised build - CI's `cargo test` is one - glam's lane compares
    /// are function calls of their own, and box tests were the largest part
    /// of the vehicle sweeps' cost there (#1393).
    fn outside(q: Vec3, lo: Vec3, hi: Vec3) -> bool {
        q.x < lo.x || q.y < lo.y || q.z < lo.z || q.x > hi.x || q.y > hi.y || q.z > hi.z
    }

    /// Whether two boxes are disjoint, spelt out as [`outside`] is.
    fn apart(a_lo: Vec3, a_hi: Vec3, b_lo: Vec3, b_hi: Vec3) -> bool {
        a_lo.x > b_hi.x
            || a_lo.y > b_hi.y
            || a_lo.z > b_hi.z
            || b_lo.x > a_hi.x
            || b_lo.y > a_hi.y
            || b_lo.z > a_hi.z
    }

    /// Whether `part` holds `p`, a point of another node: first against the
    /// box round every vertex `part` is drawn through and, for a tube, round
    /// each chunk of its windows (both grown past [`Part::contains`]' own
    /// tolerance and a deformed row's sag), which turn away most of another
    /// node's samples before any of them is carried into `part`'s frame.
    fn holds(part: &Part, p: Vec3) -> bool {
        if outside(p, part.reach.0, part.reach.1) {
            return false;
        }
        if !part.chunk_reach.is_empty()
            && part.chunk_reach.iter().all(|&(lo, hi)| outside(p, lo, hi))
        {
            return false;
        }
        part.contains(p)
    }

    /// Whether two nodes meet: a sample of either inside the other, or a
    /// witness where they face each other.
    ///
    /// The samples are vertices, and two solids can overlap by millimetres
    /// with no vertex of either inside the other - a junk's batten crossing
    /// her mast, both drawn as polygons, overlaps in a lens no ring vertex
    /// reaches (#1393: it read as a second piece of the junk once the round
    /// tubes, which put a sample there by luck, were gone). So two sweeps,
    /// cylinders or cones are also asked where their axes pass closest,
    /// window against window: the point of each one's surface facing the
    /// other along that line, which the overlap holds if the polygons overlap
    /// there at all. And a block against one of those, at the axis point
    /// nearest the block: the block's own point nearest it, and the surface
    /// facing the block. A witness is a point ON one drawn surface, so it
    /// can find only contact that is there. A torus and a lathe carry no
    /// axis, and meet by their samples alone. And two flat things that cross
    /// are asked by their edges: [`an_edge_runs_through`].
    fn meet(a: &Part, b: &Part) -> bool {
        meet_at_samples(a, b) || meet_between_samples(a, b)
    }

    /// The first half of [`meet`]: a sample of either inside the other.
    fn meet_at_samples(a: &Part, b: &Part) -> bool {
        a.samples.iter().any(|&p| holds(b, p)) || b.samples.iter().any(|&p| holds(a, p))
    }

    /// The other half: a witness where they face or cross each other.
    fn meet_between_samples(a: &Part, b: &Part) -> bool {
        // Only a window inside the box the two parts share can face the other.
        let (o_lo, o_hi) = (a.reach.0.max(b.reach.0), a.reach.1.min(b.reach.1));
        let near = |axes: &'_ [Axis]| -> Vec<usize> {
            (0..axes.len())
                .filter(|&k| !apart(axes[k].lo, axes[k].hi, o_lo, o_hi))
                .collect()
        };
        let (near_a, near_b) = (near(&a.axes), near(&b.axes));
        for wa in near_a.iter().map(|&k| &a.axes[k]) {
            for wb in near_b.iter().map(|&k| &b.axes[k]) {
                if apart(wa.lo, wa.hi, wb.lo, wb.hi) {
                    continue;
                }
                let (s, t) = closest_params(wa.ends, wb.ends);
                let (ca, cb) = (
                    wa.ends[0].lerp(wa.ends[1], s),
                    wb.ends[0].lerp(wb.ends[1], t),
                );
                // Two axes that cross have no way to face each other: a point
                // of one inside both solids says it all.
                if (holds(a, ca) && holds(b, ca))
                    || facing(wa, s, cb - ca).is_some_and(|p| holds(b, p))
                    || facing(wb, t, ca - cb).is_some_and(|p| holds(a, p))
                {
                    return true;
                }
            }
        }
        block_meets_axes(a, b)
            || block_meets_axes(b, a)
            || sheet_meets_axes(a, b)
            || sheet_meets_axes(b, a)
            || an_edge_runs_through(a, b)
            || an_edge_runs_through(b, a)
    }

    /// [`meet`]'s witness for what crosses: an edge `a` is drawn with that
    /// runs through `b`. A plank laid over an iron, or a patch sewn across a
    /// hoop, overlaps it between the corners of both, where no sample of
    /// either lies. Asked of the shapes with straight edges - a block, a
    /// sheet, a turned piece of one stretch - none of them under a deform.
    fn an_edge_runs_through(a: &Part, b: &Part) -> bool {
        if a.deform.is_some() || b.deform.is_some() {
            return false;
        }
        let half = match &b.shape {
            Shape::Block(h) => *h,
            Shape::Sheet(_) => Vec3::new(f32::MAX, f32::MAX, SHEET_HALF),
            _ if !b.axes.is_empty() => Vec3::splat(f32::MAX),
            _ => return false,
        };
        a.edges.get_or_init(|| edges_of(a)).iter().any(|&[p, q]| {
            let (lo, hi) = (p.min(q), p.max(q));
            if apart(lo, hi, b.reach.0, b.reach.1) {
                return false;
            }
            // Nor does a tube hold any of it that is clear of its windows.
            let clear = |chunk: &(Vec3, Vec3)| apart(lo, hi, chunk.0, chunk.1);
            if !b.chunk_reach.is_empty() && b.chunk_reach.iter().all(clear) {
                return false;
            }
            match &b.shape {
                Shape::Block(_) => stretch_inside(b.local(p), b.local(q), half).is_some(),
                Shape::Sheet(outline) => {
                    let (p, q) = (b.local(p), b.local(q));
                    // What of it runs within the sheet's reach, asked at five
                    // points: it may cross the outline and end outside.
                    stretch_inside(p, q, half).is_some_and(|[s, t]| {
                        (0..=4).any(|k| {
                            let on = p.lerp(q, s + (t - s) * k as f32 / 4.0);
                            in_outline(outline, on.truncate(), 1e-4)
                        })
                    })
                }
                // A round thing is asked where the edge passes its axis, and
                // all along the edge too: a wagon's tilt is a bored pipe, and
                // what is sewn on it or nailed through it meets its wall.
                _ => {
                    // Past most windows it is one and the same end of the
                    // edge that comes nearest: that is asked once.
                    let mut last = f32::NAN;
                    b.axes.iter().any(|w| {
                        let (_, t) = closest_params(w.ends, [p, q]);
                        t != std::mem::replace(&mut last, t) && holds(b, p.lerp(q, t))
                    }) || (1..8).any(|k| holds(b, p.lerp(q, k as f32 / 8.0)))
                }
            }
        })
    }

    /// Where the way from `p` to `q` enters the box of half-extents `half`
    /// round the origin and where it leaves it, as shares of the way.
    fn stretch_inside(p: Vec3, q: Vec3, half: Vec3) -> Option<[f32; 2]> {
        let d = q - p;
        let (mut s, mut t) = (0.0f32, 1.0f32);
        for i in 0..3 {
            if d[i].abs() < 1e-9 {
                if p[i].abs() > half[i] {
                    return None;
                }
                continue;
            }
            let (a, b) = ((-half[i] - p[i]) / d[i], (half[i] - p[i]) / d[i]);
            s = s.max(a.min(b));
            t = t.min(a.max(b));
        }
        (s <= t).then_some([s, t])
    }

    /// The straight edges `part` is drawn with, in the root's frame: a
    /// block's twelve, a sheet's outline at its middle and at its reach to
    /// either side, the walls of a turned piece of one stretch.
    fn edges_of(part: &Part) -> Vec<[Vec3; 2]> {
        let local: Vec<[Vec3; 2]> = match &part.shape {
            Shape::Block(h) => (0..3)
                .flat_map(|i| {
                    [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)].map(|(u, v)| {
                        let mut p = *h;
                        p[(i + 1) % 3] *= u;
                        p[(i + 2) % 3] *= v;
                        let mut q = p;
                        q[i] = -q[i];
                        [p, q]
                    })
                })
                .collect(),
            Shape::Sheet(outline) => [-SHEET_HALF, 0.0, SHEET_HALF]
                .into_iter()
                .flat_map(|z| {
                    outline
                        .iter()
                        .zip(outline.iter().cycle().skip(1))
                        .map(move |(a, b)| [a.extend(z), b.extend(z)])
                })
                .collect(),
            Shape::Tube {
                stations, section, ..
            } if stations.len() == 2 => section
                .corners()
                .iter()
                .map(|&(k, s)| {
                    [0, 1].map(|i| {
                        let st = &stations[i];
                        st.pos + (st.normal * k + st.binormal * s) * st.radius
                    })
                })
                .collect(),
            _ => Vec::new(),
        };
        local
            .into_iter()
            .map(|e| e.map(|p| part.world(p)))
            .collect()
    }

    /// [`meet`]'s sheet witness: along the stretch of each of `other`'s
    /// windows that comes within its radius of the sheet's plane, the point
    /// of the sheet square under it. A rope lies along a sail between the
    /// sail's corners, and no corner of either tells of it.
    fn sheet_meets_axes(sheet: &Part, other: &Part) -> bool {
        const ALONG: usize = 8;
        let Shape::Sheet(outline) = &sheet.shape else {
            return false;
        };
        other.axes.iter().any(|w| {
            if apart(w.lo, w.hi, sheet.reach.0, sheet.reach.1) {
                return false;
            }
            let [a, b] = w.ends.map(|p| sheet.local(p));
            // Where between its ends the axis runs nearest the plane.
            let near = if (a.z - b.z).abs() > 1e-6 {
                (a.z / (a.z - b.z)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            (0..=ALONG)
                .map(|k| k as f32 / ALONG as f32)
                .chain([near])
                .any(|t| {
                    let on = a.lerp(b, t).truncate();
                    in_outline(outline, on, 1e-4) && holds(other, sheet.world(on.extend(0.0)))
                })
        })
    }

    /// [`meet`]'s block witness: at the point of each of `other`'s windows
    /// nearest `block`'s centre, the block's own point nearest it - found in
    /// the block as authored, so a deformed block is asked at a point on its
    /// drawn surface - and the window's surface facing that point. A Bevel's
    /// prism, a Wedge and a Superellipsoid are asked the same (#1577), each
    /// at a point of its own solid near the window's.
    fn block_meets_axes(block: &Part, other: &Part) -> bool {
        let nearest = |q: Vec3| match &block.shape {
            Shape::Block(h) => q.clamp(-*h, *h),
            Shape::Prism { half_h, outline } => prism_nearest(q, *half_h, outline),
            Shape::Wedge(h) => wedge_nearest(q, *h),
            Shape::Lobe { half, ns, ew, .. } => lobe_nearest(q, *half, *ns, *ew),
            _ => unreachable!("only a block's kin is asked"),
        };
        if !matches!(
            block.shape,
            Shape::Block(_) | Shape::Prism { .. } | Shape::Wedge(_) | Shape::Lobe { .. }
        ) {
            return false;
        }
        other.axes.iter().any(|w| {
            if apart(w.lo, w.hi, block.lo, block.hi) {
                return false;
            }
            let (s, _) = closest_params(w.ends, [block.translation; 2]);
            let c = w.ends[0].lerp(w.ends[1], s);
            let near = match block.deform {
                Some((torture, y_min, y_range)) => {
                    let q = undeform_vertex(block.local(c), y_min, y_range, torture)
                        .expect("walk refuses a deform it cannot undo");
                    deform_vertex(nearest(q), y_min, y_range, torture)
                }
                None => nearest(block.local(c)),
            };
            let p = block.world(near);
            holds(other, p) || facing(w, s, p - c).is_some_and(|f| holds(block, f))
        })
    }

    /// A superellipsoid's implicit value at `q`: 1 on the surface its mesher
    /// draws its vertices on, under 1 inside it (#1577).
    fn lobe(q: Vec3, half: Vec3, ns: f32, ew: f32) -> f32 {
        let term = |v: f32, h: f32, e: f32| (v / h).abs().powf(2.0 / e);
        (term(q.x, half.x, ew) + term(q.z, half.z, ew)).powf(ew / ns) + term(q.y, half.y, ns)
    }

    /// `q`, or where the line from a superellipsoid's middle to it crosses
    /// the surface: its implicit value grows as the `2 / ns`th power of
    /// distance along that line.
    fn lobe_nearest(q: Vec3, half: Vec3, ns: f32, ew: f32) -> Vec3 {
        let f = lobe(q, half, ns, ew);
        if f <= 1.0 { q } else { q * f.powf(-0.5 * ns) }
    }

    /// The point of a prism `half_h` either side of its middle, on the
    /// convex `outline`, nearest `q`.
    fn prism_nearest(q: Vec3, half_h: f32, outline: &[Vec2]) -> Vec3 {
        let p = Vec2::new(q.x, q.z);
        let sides = || outline.iter().zip(outline.iter().cycle().skip(1));
        let flat = if sides().all(|(&a, &b)| (b - a).perp_dot(p - a) >= 0.0) {
            p
        } else {
            sides()
                .map(|(&a, &b)| {
                    let edge = b - a;
                    a + edge
                        * ((p - a).dot(edge) / edge.length_squared().max(1e-12)).clamp(0.0, 1.0)
                })
                .min_by(|x, y| x.distance_squared(p).total_cmp(&y.distance_squared(p)))
                .unwrap_or(p)
        };
        Vec3::new(flat.x, q.y.clamp(-half_h, half_h), flat.y)
    }

    /// A point of the wedge of half-extents `h` near `q`: in its box, and
    /// from over its slope straight down onto it, held to the slope's own
    /// width - from its bottom-front edge to its top-back one.
    fn wedge_nearest(q: Vec3, h: Vec3) -> Vec3 {
        let p = q.clamp(-h, h);
        let n = Vec3::new(0.0, h.z, h.y).normalize();
        let over = p.dot(n);
        if over <= 0.0 {
            return p;
        }
        let on = p - n * over;
        let t = (0.5 + 0.5 * on.y / h.y).clamp(0.0, 1.0);
        Vec3::new(on.x, -h.y + 2.0 * h.y * t, h.z - 2.0 * h.z * t)
    }

    /// Every node of `root`, resolved into its frame - ready for [`meet`]
    /// when `contact` asks.
    fn parts_of(root: &Generator, contact: bool) -> Vec<Part> {
        let mut parts = Vec::new();
        walk(
            root,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ONE,
            "0".to_string(),
            &mut parts,
            contact,
        );
        parts
    }

    /// What the touch graph of `root` looks like: the number of connected
    /// components, and the name of every node that meets nothing at all.
    pub(crate) fn report(root: &Generator) -> (usize, Vec<String>) {
        let (piece, names, met) = pieces_of(root);
        let mut roots = piece.clone();
        roots.sort_unstable();
        roots.dedup();
        let loose = (0..names.len())
            .filter(|&i| !met[i])
            .map(|i| names[i].clone())
            .collect();
        (roots.len(), loose)
    }

    /// The pieces `root` is drawn in: each part's piece (a representative
    /// part's index), each part's name, and whether it meets anything.
    fn pieces_of(root: &Generator) -> (Vec<usize>, Vec<String>, Vec<bool>) {
        let parts = parts_of(root, true);
        let n = parts.len();
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(parent: &mut [usize], mut a: usize) -> usize {
            while parent[a] != a {
                parent[a] = parent[parent[a]];
                a = parent[a];
            }
            a
        }
        let mut met = vec![false; n];
        // Every pair whose boxes meet - grown, as [`holds`]' are, past the
        // contains test's own tolerance. A fitting set exactly on a deck
        // plank, its floor the plank's top, has a box apart from the plank's
        // by a rounding (#1577), and was never asked.
        let mut near: Vec<(f32, usize, usize)> = Vec::new();
        for (i, a) in parts.iter().enumerate() {
            for (j, b) in parts.iter().enumerate().skip(i + 1) {
                if !apart(a.reach.0, a.reach.1, b.reach.0, b.reach.1) {
                    let size = |lo: Vec3, hi: Vec3| (hi - lo).element_product();
                    let shared = size(a.reach.0.max(b.reach.0), a.reach.1.min(b.reach.1));
                    let less = size(a.reach.0, a.reach.1).min(size(b.reach.0, b.reach.1));
                    near.push((shared / less, i, j));
                }
            }
        }
        // A pair that can change neither answer is not tested (#1393): both
        // of its parts already meet something, and they are already one piece,
        // so their touching would join nothing and mark nothing - and a part
        // is never skipped before it meets something. The answer is the same
        // in whatever order the pairs are asked, so those come first that
        // most likely meet, the smaller deepest in the box of the larger, and
        // of each what its samples say: by the time the costly witnesses are
        // asked she is nearly one piece, and few pairs are left to ask.
        near.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        for asked in [meet_at_samples, meet_between_samples] {
            for &(_, i, j) in &near {
                let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                if met[i] && met[j] && ri == rj {
                    continue;
                }
                if asked(&parts[i], &parts[j]) {
                    met[i] = true;
                    met[j] = true;
                    parent[ri] = rj;
                }
            }
        }
        let piece = (0..n).map(|i| find(&mut parent, i)).collect();
        let names = parts.iter().map(|p| p.name.clone()).collect();
        (piece, names, met)
    }

    /// The highest point `root` draws, in its own frame (m): the top of every
    /// vertex its nodes are drawn through.
    ///
    /// What an air-draft guard checks a DRAWN rig against, rather than the
    /// arithmetic that placed it - a spar standing over the height its rig
    /// was resolved to is exactly what a derivation cannot see (#1366). Every
    /// cut is read as drawn (#1577) and a deform through the mesher's own map
    /// (#1393 T1); a ball, read round, can only over-read a height, by its
    /// facets' sag at most.
    pub(crate) fn highest(root: &Generator) -> f32 {
        parts_of(root, false)
            .iter()
            .map(|p| p.hi.y)
            .fold(f32::MIN, f32::max)
    }

    /// The points every piece `root` draws is sampled by, in its own frame -
    /// of a grammar, every terminal's: what a guard holds one drawing to
    /// another with, such as a far flank to the mirror image of the near one.
    pub(crate) fn points(root: &Generator) -> Vec<Vec3> {
        parts_of(root, true)
            .into_iter()
            .flat_map(|p| p.samples)
            .collect()
    }

    /// The lowest point `root` draws, in its own frame (m): [`highest`]'s
    /// mirror. A low-resolution hull sweep is read as the polygon it is
    /// drawn as (#1393 T2a), so a res-3 sweep's bottom is where its lowest
    /// vertex lies, not a round tube's radius under its centreline.
    pub(crate) fn lowest(root: &Generator) -> f32 {
        parts_of(root, false)
            .iter()
            .map(|p| p.lo.y)
            .fold(f32::MAX, f32::min)
    }

    /// How wide `root` draws, in its own frame (m): the full `x` extent of
    /// every vertex its nodes are drawn through.
    ///
    /// [`highest`]'s sideways twin, and as exact: a ball, read round, can
    /// only read WIDER than the craft is drawn, so a gateway-mouth guard
    /// written against this can only be pessimistic.
    pub(crate) fn widest(root: &Generator) -> f32 {
        let parts = parts_of(root, false);
        let hi = parts.iter().map(|p| p.hi.x).fold(f32::MIN, f32::max);
        let lo = parts.iter().map(|p| p.lo.x).fold(f32::MAX, f32::min);
        hi - lo
    }

    /// Every part of `root` that is not joined to the piece most of her is:
    /// its name, the middle of its box and the box's size (m), for a sweep
    /// that wants to say all that is wrong with a craft at once.
    pub(crate) fn astray(root: &Generator) -> Vec<(String, Vec3, Vec3)> {
        let (piece, _, _) = pieces_of(root);
        let count = |k: usize| piece.iter().filter(|&&p| p == k).count();
        let main = piece.iter().copied().max_by_key(|&k| count(k));
        parts_of(root, false)
            .into_iter()
            .zip(&piece)
            .filter(|(_, k)| Some(**k) != main)
            .map(|(p, _)| (p.name, (p.lo + p.hi) / 2.0, p.hi - p.lo))
            .collect()
    }

    /// The box of every part of `root` as it is drawn, a grammar's pieces with
    /// the rest: its name and its two corners (m), for a guard that asks
    /// whether something drawn is where nothing may be.
    pub(crate) fn boxes(root: &Generator) -> Vec<(String, Vec3, Vec3)> {
        parts_of(root, false)
            .into_iter()
            .map(|p| (p.name, p.lo, p.hi))
            .collect()
    }

    /// Assert that `root` is one machine: every node meets another and the
    /// whole tree is a single connected component.
    pub(crate) fn assert_one_machine(root: &Generator, what: &str) {
        let (components, loose) = report(root);
        assert!(
            loose.is_empty(),
            "{what}: {} part(s) touch nothing at all: {loose:?}",
            loose.len()
        );
        if components > 1 {
            // Name every piece but the largest, which is the machine the
            // others came off.
            let (piece, names, _) = pieces_of(root);
            let mut groups: Vec<Vec<&str>> = Vec::new();
            let mut keys: Vec<usize> = piece.clone();
            keys.sort_unstable();
            keys.dedup();
            for k in keys {
                groups.push(
                    (0..names.len())
                        .filter(|&i| piece[i] == k)
                        .map(|i| names[i].as_str())
                        .collect(),
                );
            }
            groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
            panic!(
                "{what}: the craft is in {components} pieces - every part meets \
                 something, but not all of them meet each other; off the main \
                 one: {:?}",
                &groups[1..]
            );
        }
    }

    /// What `report` answers on trees small enough to read, and on real
    /// craft: the pieces and the loose parts a guard is told about come out
    /// of the skip, the boxes and the prefilters (#1393) exactly as every
    /// pair asked the costly way gives them.
    mod tests {
        use super::super::{cuboid, id_quat, prim, spine};
        use super::report;
        use crate::pds::SovereignMaterialSettings;
        use crate::pds::generator::Generator;

        fn block(size: f32, at: [f32; 3]) -> Generator {
            prim(
                cuboid([size; 3], SovereignMaterialSettings::default()),
                at,
                id_quat(),
            )
        }

        fn with(mut root: Generator, children: Vec<Generator>) -> Generator {
            root.children = children;
            root
        }

        /// The far block touches nothing; the root keeps its neighbour, so
        /// only the far block is loose (with no neighbour the root would be
        /// loose too - "meets nothing at all" is said of every such node).
        #[test]
        fn a_part_touching_nothing_is_loose_and_a_piece_of_its_own() {
            let tree = with(
                block(1.0, [0.0; 3]),
                vec![block(0.5, [0.75, 0.0, 0.0]), block(0.5, [5.0, 0.0, 0.0])],
            );
            assert_eq!(report(&tree), (2, vec!["0/1:Cuboid".to_string()]));
        }

        #[test]
        fn two_groups_that_touch_within_are_two_pieces_and_nothing_loose() {
            let tree = with(
                block(1.0, [0.0; 3]),
                vec![
                    block(0.5, [0.75, 0.0, 0.0]),
                    block(1.0, [10.0, 0.0, 0.0]),
                    block(0.5, [10.75, 0.0, 0.0]),
                ],
            );
            assert_eq!(report(&tree), (2, Vec::<String>::new()));
        }

        /// The far block meets only the middle one: the root and the far
        /// block never touch, so one piece is the skip keeping every pair
        /// that could still join something.
        #[test]
        fn a_chain_joined_only_through_its_middle_is_one_piece() {
            let tree = with(
                block(1.0, [0.0; 3]),
                vec![block(1.0, [1.0, 0.0, 0.0]), block(1.0, [2.0, 0.0, 0.0])],
            );
            assert_eq!(report(&tree), (1, Vec::<String>::new()));
        }

        /// A tube ends at a FLAT cap square to its end station, as the mesher
        /// draws it (#1393 T2b): a point 0.1 m past either cap's plane is
        /// outside, though the old reading - each end clamped into a round
        /// cap - took anything within the end radius of the end point. Asked
        /// of `contains` itself: in `report` the box test already turns away
        /// a part lying wholly past a cap (the tube's box ends at its end
        /// ring), so the round cap only ever reached a part straddling the
        /// cap's plane, and no guard in the fleet moved when it went.
        #[test]
        fn a_tube_ends_at_its_flat_caps() {
            use bevy::math::{Quat, Vec3};
            let tube = prim(
                spine(
                    &[([0.0, 0.0, 0.0], 0.3), ([5.0, 0.0, 0.0], 0.3)],
                    8,
                    SovereignMaterialSettings::default(),
                ),
                [0.0; 3],
                id_quat(),
            );
            let mut parts = Vec::new();
            super::walk(
                &tube,
                Vec3::ZERO,
                Quat::IDENTITY,
                Vec3::ONE,
                "0".into(),
                &mut parts,
                true,
            );
            let inside = |x: f32| parts[0].contains(Vec3::new(x, 0.1, 0.0));
            assert!(inside(4.9) && inside(0.1), "inside, by either end");
            assert!(inside(5.0) && inside(0.0), "on either cap's plane");
            assert!(!inside(5.1), "past the far cap");
            assert!(!inside(-0.1), "past the near cap");
        }

        /// A tube forty points long resamples into dozens of chunks; a block
        /// at its far end is met through the last of them, and one a metre
        /// off it is met by none.
        #[test]
        fn a_long_tube_is_met_at_its_far_end_and_nowhere_off_it() {
            let points: Vec<([f32; 3], f32)> =
                (0..40).map(|i| ([i as f32 * 0.5, 0.0, 0.0], 0.2)).collect();
            let tube = || {
                prim(
                    spine(&points, 8, SovereignMaterialSettings::default()),
                    [0.0; 3],
                    id_quat(),
                )
            };
            let met = with(tube(), vec![block(0.3, [19.5, 0.3, 0.0])]);
            assert_eq!(report(&met), (1, Vec::<String>::new()));
            let off = with(tube(), vec![block(0.3, [19.5, 1.0, 0.0])]);
            assert_eq!(report(&off).0, 2);
        }

        /// A ring's reach on numbers that can be checked by hand (#1393
        /// T2a): a whole res-3 ring reaches its vertices and its faces'
        /// midpoints alike - half its radius out, where the round reading
        /// saw a whole radius - and a half-pipe of three faces is half a
        /// hexagon, open above its cut faces but closed on them.
        #[test]
        fn a_ring_reaches_its_polygon_and_a_cut_ring_its_wedge() {
            use super::Section;
            use std::f32::consts::{FRAC_PI_3, PI};
            let close = |a: f32, b: f32| (a - b).abs() < 1e-5;
            let tri = Section::whole(3);
            assert!(close(tri.reach(1.0, 0.0, 0.0), 1.0), "a vertex");
            let (s, c) = FRAC_PI_3.sin_cos();
            assert!(
                close(tri.reach(0.5 * c, 0.5 * s, 0.0), 1.0),
                "a face's midpoint"
            );
            assert!(tri.reach(0.6 * c, 0.6 * s, 0.0) > 1.0, "past that face");
            let gutter = Section {
                a0: PI,
                span: PI,
                sides: 3,
                hollow: 0.0,
            };
            let apothem = (PI / 6.0).cos();
            assert!(
                close(gutter.reach(0.0, -apothem, 0.0), 1.0),
                "its bottom face"
            );
            assert!(close(gutter.reach(-1.0, 0.0, 0.0), 1.0), "a cut vertex");
            assert!(gutter.reach(0.0, 0.5, 1e-4).is_infinite(), "the open top");
            assert!(gutter.reach(0.5, 5e-5, 1e-4).is_finite(), "on a cut face");
        }

        /// A cone tapers to its apex: near the tip, a point at most of the
        /// base radius is outside it, where the cylinder it used to be read
        /// as held it.
        #[test]
        fn a_cone_is_read_to_its_apex() {
            use super::super::cone;
            use bevy::math::{Quat, Vec3};
            let tip = prim(
                cone(0.5, 1.0, 12, SovereignMaterialSettings::default()),
                [0.0; 3],
                id_quat(),
            );
            let mut parts = Vec::new();
            super::walk(
                &tip,
                Vec3::ZERO,
                Quat::IDENTITY,
                Vec3::ONE,
                "0".into(),
                &mut parts,
                true,
            );
            assert!(parts[0].contains(Vec3::new(0.4, -0.45, 0.0)), "by its base");
            assert!(parts[0].contains(Vec3::new(0.02, 0.45, 0.0)), "by its tip");
            assert!(
                !parts[0].contains(Vec3::new(0.4, 0.4, 0.0)),
                "round the tip"
            );
        }

        /// A dome is read to its cut (#1577): a ball's profile cut keeps its
        /// latitudes from its equator up, flat across, and a path cut half of
        /// its longitudes, where it was read as the whole ball - a part under
        /// the dome's floor, or behind its cut face, met a solid nobody drew.
        #[test]
        fn a_dome_is_read_to_its_cuts() {
            use super::super::{sphere, with_cut};
            use bevy::math::{Quat, Vec3};
            let read = |path: [f32; 2]| {
                let dome = prim(
                    with_cut(
                        sphere(0.5, 3, SovereignMaterialSettings::default()),
                        path,
                        [0.5, 1.0],
                        0.0,
                    ),
                    [0.0; 3],
                    id_quat(),
                );
                let mut parts = Vec::new();
                super::walk(
                    &dome,
                    Vec3::ZERO,
                    Quat::IDENTITY,
                    Vec3::ONE,
                    "0".into(),
                    &mut parts,
                    true,
                );
                parts.remove(0)
            };
            let dome = read([0.0, 1.0]);
            assert!(dome.contains(Vec3::new(0.3, 0.1, 0.0)), "under its roof");
            assert!(dome.contains(Vec3::new(0.0, 0.0, 0.2)), "on its floor");
            assert!(
                !dome.contains(Vec3::new(0.0, -0.02, 0.2)),
                "under its floor"
            );
            let half = read([0.0, 0.5]);
            assert!(half.contains(Vec3::new(0.1, 0.2, 0.1)), "in its kept half");
            assert!(
                !half.contains(Vec3::new(0.1, 0.2, -0.1)),
                "behind its cut face"
            );
        }

        /// Every kind of terminal a grammar draws, turned and set off its
        /// node's middle, under a node that is turned, moved and scaled
        /// itself: each vertex the spawner places lies in that terminal's
        /// part, its extents are the vertices' own bounds, and a point off
        /// its middle past its faces lies outside.
        #[test]
        #[cfg(unix)]
        fn touch_reads_a_grammar_as_the_spawner_draws_it() {
            use crate::pds::generator::GeneratorKind;
            use crate::pds::types::Fp3;
            use bevy::math::{Quat, Vec3};
            let kind = GeneratorKind::Shape {
                grammar_source: "Lot --> Size(1, 1, .0001) Split(Z) { ~1: A | ~1: B | ~1: C | \
                                 ~1: D | ~1: E | ~1: F }\n\
                    A --> Translate(.4, .1, 0) Size(.3, .2, .1) I(\"Bar\")\n\
                    B --> Translate(0, .5, .2) Rotate(.9239, .3827, 0, 0) Size(.1, .9, .1) \
                          Taper(.5) I(\"Bar\")\n\
                    C --> Translate(-.5, 0, .1) Rotate(.9239, 0, 0, .3827) Size(.02, 1.2, .02) \
                          I(\"Disc\")\n\
                    D --> Translate(-.5, .4, .6) Size(.4, .5, .4) Taper(1) I(\"Disc\")\n\
                    E --> Translate(1, 0, 0) Rotate(.9239, 0, .3827, 0) Size(.6, .5, .002) \
                          Polygon((0,0),(1,0),(.4,.4),(0,1)) I(\"Sheet\")\n\
                    F --> Translate(1, 1, 0) Size(.6, .5, .6) Taper(.3) I(\"Disc\")"
                    .to_string(),
                root_rule: "Lot".to_string(),
                footprint: Fp3([0.001, 0.0, 0.001]),
                seed: 1,
                materials: Default::default(),
                round_meshes: vec!["Disc".to_string()],
                solid_meshes: vec!["None".to_string()],
            };
            let placed = kind
                .shape_def()
                .expect("a grammar")
                .spawned()
                .expect("it derives");
            let mut node = prim(kind, [0.3, -0.2, 1.0], id_quat());
            node.transform.rotation = crate::pds::types::Fp4([0.0, 0.3827, 0.0, 0.9239]);
            node.transform.scale = Fp3([0.7; 3]);
            let parts = super::parts_of(&node, true);
            assert_eq!(parts.len(), placed.len(), "a part for each terminal");
            let turn = Quat::from_array(node.transform.rotation.0).normalize();
            let shift = Vec3::from(node.transform.translation.0);
            for (part, (at, points)) in parts.iter().zip(&placed) {
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for p in points {
                    let p = shift + turn * (0.7 * at.transform_point(*p));
                    assert!(part.contains(p), "{}: {p} is drawn", part.name);
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
                assert!(
                    lo.distance(part.lo) < 1e-4 && hi.distance(part.hi) < 1e-4,
                    "{}: {lo}..{hi} read as {}..{}",
                    part.name,
                    part.lo,
                    part.hi
                );
                assert!(!part.contains(hi + 0.01), "{}: past a corner", part.name);
                assert!(!part.contains(lo - 0.01), "{}: past a corner", part.name);
            }
        }

        /// What is bound into one node is still asked to touch: a rope along
        /// a sheet between the sheet's corners, a square bar across another
        /// where neither has a corner, and a rod that hangs in the air.
        #[test]
        fn a_grammars_parts_meet_where_they_are_drawn_to() {
            use crate::pds::generator::GeneratorKind;
            use crate::pds::types::Fp3;
            let drawn = |rules: &str| GeneratorKind::Shape {
                grammar_source: format!(
                    "Lot --> Size(1, 1, .0001) Split(Z) {{ ~1: A | ~1: B }}\n{rules}"
                ),
                root_rule: "Lot".to_string(),
                footprint: Fp3([0.001, 0.0, 0.001]),
                seed: 1,
                materials: Default::default(),
                round_meshes: vec!["Disc".to_string()],
                solid_meshes: vec!["None".to_string()],
            };
            let ask = |rules: &str| report(&prim(drawn(rules), [0.0; 3], id_quat())).0;
            let sheet = "A --> Size(1, 1, .002) Polygon((0,0),(1,0),(1,1),(0,1)) I(\"Sheet\")";
            let rope = |z: &str| {
                format!("{sheet}\nB --> Translate(.3, -.2, {z}) Size(.01, 1.4, .01) I(\"Disc\")")
            };
            assert_eq!(ask(&rope("-.005")), 1, "a rope sewn along a sheet");
            assert_eq!(ask(&rope("-.03")), 2, "a rope that hangs beside it");
            // Paint amid a board none of whose corners is under it.
            let paint = |z: &str| {
                format!(
                    "A --> Size(1, 1, .02) I(\"Bar\")\n\
                     B --> Translate(.4, .3, {z}) Size(.05, .05, .002) \
                     Polygon((0,0),(1,0),(.5,1)) I(\"Sheet\")"
                )
            };
            assert_eq!(
                ask(&paint(".022")),
                1,
                "paint a few millimetres off a board"
            );
            assert_eq!(ask(&paint(".034")), 2, "a sheet that hangs before it");
            let bar = |z: &str| {
                format!(
                    "A --> Translate(-.01, -.5, 0) Size(.02, 1, .02) I(\"Bar\")\n\
                     B --> Translate(-.5, .31, {z}) Rotate(.70711, 0, 0, -.70711) \
                     Size(.02, 1, .02) I(\"Bar\")"
                )
            };
            assert_eq!(ask(&bar(".01")), 1, "two bars that cross");
            assert_eq!(ask(&bar(".03")), 2, "one that passes a centimetre off");
            // An anchor's stock through its shank, both on one line.
            let stock = |z: &str| {
                format!(
                    "A --> Translate(-.01, -.5, -.01) Size(.02, 1, .02) I(\"Disc\")\n\
                     B --> Translate(-.5, .31, {z}) Rotate(.70711, 0, 0, -.70711) \
                     Size(.02, 1, .02) I(\"Disc\")"
                )
            };
            assert_eq!(ask(&stock("-.01")), 1, "two rods through each other");
            assert_eq!(ask(&stock(".02")), 2, "two that pass a centimetre apart");
        }

        /// Touch reads each prim the way the real mesher draws it - the
        /// control #1393 asks for, against `build_primitive_mesh` itself.
        /// Every vertex the mesher draws is inside touch's solid; touch's
        /// extents are the vertices' own bounds; and every face's centre
        /// stood 2 mm out along the face's outward normal is OUTSIDE - which
        /// the round reading failed on every low-resolution face, the chord
        /// windows on a bend's rings, and the undeformed one on every face a
        /// deform moved. A Bevel, a Wedge, a Superellipsoid and the cuts
        /// among them since #1577; only a Superellipsoid and a ball are
        /// spared the faces, read within their facets' sag as the module
        /// says.
        #[test]
        fn touch_reads_each_prim_as_the_mesher_draws_it() {
            use super::super::{
                bevel, cone, cylinder, lathe, sphere, superellipsoid, torus, wedge, with_cut,
                with_shape, with_taper,
            };
            use crate::pds::generator::GeneratorKind;
            use crate::pds::types::Fp2;
            use bevy::math::{Quat, Vec3};
            use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
            let m = SovereignMaterialSettings::default;
            let line = |points: &[([f32; 3], f32)], res: u32| spine(points, res, m());
            let bent = || {
                line(
                    &[
                        ([0.0, 0.0, -0.6], 0.1),
                        ([0.2, 0.3, 0.0], 0.12),
                        ([0.0, 0.1, 0.6], 0.08),
                    ],
                    4,
                )
            };
            let bulged = |mut kind: GeneratorKind, bulge: [f32; 2]| {
                if let Some(t) = kind.torture_mut() {
                    t.bulge = Fp2(bulge);
                }
                kind
            };
            let raw_lathe = || lathe(&[(0.3, -0.4), (0.4, 0.0), (0.2, 0.4)], 8, false, m());
            let cases: Vec<(&str, GeneratorKind)> = vec![
                (
                    "a res-3 sweep",
                    line(&[([0.0, 0.0, -0.6], 0.25), ([0.0, 0.1, 0.6], 0.2)], 3),
                ),
                (
                    "a res-5 sweep along y",
                    line(&[([0.1, -0.5, 0.0], 0.15), ([0.1, 0.5, 0.0], 0.15)], 5),
                ),
                (
                    "a half-pipe of three faces",
                    with_cut(
                        line(&[([0.0, 0.0, -0.6], 0.3), ([0.0, 0.0, 0.6], 0.3)], 3),
                        [0.5, 1.0],
                        [0.0, 1.0],
                        0.0,
                    ),
                ),
                ("a bent res-4 sweep", bent()),
                (
                    "a band of a bent sweep",
                    with_cut(bent(), [0.0, 1.0], [0.2, 0.7], 0.0),
                ),
                ("a res-6 cylinder", cylinder(0.3, 0.8, 6, m())),
                (
                    "a cut cylinder",
                    with_cut(cylinder(0.3, 0.8, 6, m()), [0.1, 0.6], [0.0, 1.0], 0.0),
                ),
                (
                    "a bulged cylinder",
                    bulged(cylinder(0.3, 0.8, 8, m()), [0.3, 0.2]),
                ),
                ("a res-8 cone", cone(0.4, 0.9, 8, m())),
                (
                    "a cut cone",
                    with_cut(cone(0.4, 0.9, 8, m()), [0.0, 0.75], [0.0, 1.0], 0.0),
                ),
                ("a res-8 lathe", raw_lathe()),
                (
                    "a smooth lathe",
                    lathe(
                        &[(0.2, -0.4), (0.35, -0.1), (0.3, 0.2), (0.1, 0.4)],
                        12,
                        true,
                        m(),
                    ),
                ),
                (
                    "a cut lathe",
                    with_cut(raw_lathe(), [0.25, 1.0], [0.0, 1.0], 0.0),
                ),
                ("a torus", torus(0.08, 0.4, m())),
                (
                    "a sail's taper, bend and shear",
                    with_shape(
                        cuboid([0.02, 1.2, 0.9], m()),
                        [0.0, 0.97],
                        [0.07, 0.0, 0.0],
                        [0.0, -0.55],
                    ),
                ),
                (
                    "a tapered and sheared box",
                    with_shape(
                        cuboid([0.5, 0.8, 0.6], m()),
                        [0.4, 0.2],
                        [0.0; 3],
                        [0.1, -0.2],
                    ),
                ),
                (
                    "a plate tapered at both ends",
                    with_taper(bevel([0.6, 0.4, 0.2], 0.03, 1, m()), [0.5, 0.0], [0.5, 0.0]),
                ),
                ("a chamfered bevel", bevel([0.6, 0.4, 0.5], 0.12, 1, m())),
                ("a rounded bevel", bevel([0.3, 0.8, 0.5], 0.1, 4, m())),
                ("a wedge", wedge([0.5, 0.3, 0.8], m())),
                (
                    "a hollow sweep",
                    with_cut(
                        line(&[([0.0, 0.0, -0.6], 0.3), ([0.0, 0.1, 0.6], 0.25)], 6),
                        [0.0, 1.0],
                        [0.0, 1.0],
                        0.5,
                    ),
                ),
                (
                    "a hollow half-pipe",
                    with_cut(
                        line(&[([0.0, 0.0, -0.6], 0.3), ([0.0, 0.0, 0.6], 0.3)], 5),
                        [0.25, 1.0],
                        [0.0, 1.0],
                        0.4,
                    ),
                ),
                (
                    "a hollow lathe",
                    with_cut(raw_lathe(), [0.0, 1.0], [0.0, 1.0], 0.5),
                ),
                (
                    "a sliced smooth lathe",
                    with_cut(
                        lathe(
                            &[(0.2, -0.4), (0.35, -0.1), (0.3, 0.2), (0.1, 0.4)],
                            12,
                            true,
                            m(),
                        ),
                        [0.0, 1.0],
                        [0.2, 0.8],
                        0.0,
                    ),
                ),
                (
                    "a hollow cylinder",
                    with_cut(cylinder(0.3, 0.8, 8, m()), [0.0, 1.0], [0.0, 1.0], 0.6),
                ),
                (
                    "a sliced cylinder",
                    with_cut(cylinder(0.3, 0.8, 6, m()), [0.0, 1.0], [0.25, 0.75], 0.0),
                ),
                (
                    "a hollow sliced cone",
                    with_cut(cone(0.4, 0.9, 8, m()), [0.0, 1.0], [0.0, 0.6], 0.5),
                ),
                (
                    "a cut torus",
                    with_cut(torus(0.08, 0.4, m()), [0.0, 0.6], [0.0, 1.0], 0.0),
                ),
                (
                    "a hollow channel torus",
                    with_cut(torus(0.08, 0.4, m()), [0.0, 1.0], [0.25, 0.75], 0.5),
                ),
                (
                    "a dome",
                    with_cut(sphere(0.5, 3, m()), [0.0, 1.0], [0.5, 1.0], 0.0),
                ),
                (
                    "a half dome",
                    with_cut(sphere(0.5, 3, m()), [0.0, 0.5], [0.5, 1.0], 0.0),
                ),
                (
                    "a tapered wedge",
                    with_taper(wedge([0.5, 0.3, 0.8], m()), [0.4, 0.2], [0.0, 0.0]),
                ),
                (
                    "a superellipsoid",
                    superellipsoid([0.3, 0.4, 0.5], 0.6, 1.2, 12, 16, m()),
                ),
                (
                    "a pinched superellipsoid",
                    superellipsoid([0.3, 0.4, 0.5], 2.5, 2.5, 12, 16, m()),
                ),
            ];
            for (what, kind) in cases {
                let node = prim(kind.clone(), [0.0; 3], id_quat());
                let mut parts = Vec::new();
                super::walk(
                    &node,
                    Vec3::ZERO,
                    Quat::IDENTITY,
                    Vec3::ONE,
                    "0".into(),
                    &mut parts,
                    true,
                );
                let part = &parts[0];
                let mesh = crate::world_builder::build_primitive_mesh(&kind).mesh;
                let Some(VertexAttributeValues::Float32x3(pos)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("{what}: no positions");
                };
                let pos: Vec<Vec3> = pos.iter().map(|p| Vec3::from(*p)).collect();
                let Some(VertexAttributeValues::Float32x3(nor)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("{what}: no normals");
                };
                let nor: Vec<Vec3> = nor.iter().map(|n| Vec3::from(*n)).collect();
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for p in &pos {
                    assert!(part.contains(*p), "{what}: the drawn vertex {p} is outside");
                    lo = lo.min(*p);
                    hi = hi.max(*p);
                }
                // A ball is read round, so it reaches past its facets: its
                // extents hold the mesh's rather than meet them.
                if matches!(kind, GeneratorKind::Sphere { .. }) {
                    assert!(
                        part.lo.cmple(lo + 1e-4).all() && part.hi.cmpge(hi - 1e-4).all(),
                        "{what}: touch spans {}..{}, short of the mesh's {lo}..{hi}",
                        part.lo,
                        part.hi
                    );
                    continue;
                }
                assert!(
                    part.lo.distance(lo) < 1e-4 && part.hi.distance(hi) < 1e-4,
                    "{what}: touch spans {}..{}, the mesh {lo}..{hi}",
                    part.lo,
                    part.hi
                );
                if matches!(kind, GeneratorKind::Superellipsoid { .. }) {
                    continue;
                }
                let idx: Vec<usize> = match mesh.indices().expect("indexed") {
                    Indices::U32(v) => v.iter().map(|&i| i as usize).collect(),
                    Indices::U16(v) => v.iter().map(|&i| i as usize).collect(),
                };
                for t in idx.chunks(3) {
                    let (a, b, c) = (pos[t[0]], pos[t[1]], pos[t[2]]);
                    let n = (b - a).cross(c - a);
                    if n.length() < 1e-9 {
                        continue;
                    }
                    // Outward as the mesher's own normals say, whichever
                    // way its triangles happen to be wound.
                    let shade = nor[t[0]] + nor[t[1]] + nor[t[2]];
                    let n = n.normalize() * n.dot(shade).signum();
                    let centre = (a + b + c) / 3.0;
                    assert!(
                        !part.contains(centre + n * 2e-3),
                        "{what}: 2 mm off the face at {centre} is still inside"
                    );
                }
            }
        }

        /// The skip, the box reject and [`super::holds`]' prefilters change no
        /// answer (#1393), on real craft and their drawings: every pair asked through
        /// [`super::meet`] with no skip and no box gives the pieces and the
        /// loose parts `report` gives, and every sample of one node that the
        /// prefilters turn away from another is one that node's solid turns
        /// away too.
        #[test]
        fn report_answers_as_every_pair_asked_the_costly_way() {
            use super::{holds, meet, parts_of};
            use crate::pds::generator::GeneratorKind;
            // The seeded craft's primitives, less its particle FX, which are not
            // solids; its drawings go to `drawn`, for asked in full a whole
            // craft of several hundred pieces takes minutes. A tree carrying a
            // prim touch has no solid for is passed.
            fn bare(mut g: Generator, drawn: &mut Vec<Generator>) -> Option<Generator> {
                let solid = matches!(
                    g.kind,
                    GeneratorKind::Cuboid { .. }
                        | GeneratorKind::Bevel { .. }
                        | GeneratorKind::Wedge { .. }
                        | GeneratorKind::Superellipsoid { .. }
                        | GeneratorKind::Sphere { .. }
                        | GeneratorKind::Cylinder { .. }
                        | GeneratorKind::Cone { .. }
                        | GeneratorKind::Torus { .. }
                        | GeneratorKind::Spine { .. }
                        | GeneratorKind::Lathe { .. }
                );
                let mut children = Vec::new();
                for c in g.children.drain(..) {
                    if c.kind.shape_def().is_some() {
                        drawn.push(c);
                    } else if !matches!(c.kind, GeneratorKind::ParticleSystem(..)) {
                        children.push(bare(c, drawn)?);
                    }
                }
                g.children = children;
                solid.then_some(g)
            }
            // Three craft, and of each the smallest drawing that is more than a
            // few pieces.
            let trees: Vec<Generator> = (0u64..60)
                .filter_map(|seed| {
                    let craft = crate::pds::avatar::default_visuals::build_for_seed(seed)
                        .0
                        .visuals()
                        .cloned()?;
                    let mut drawn = Vec::new();
                    let prims = bare(craft, &mut drawn)?;
                    let small = drawn
                        .into_iter()
                        .map(|d| (parts_of(&d, true).len(), d))
                        .filter(|(n, _)| *n > 30)
                        .min_by_key(|(n, _)| *n)?;
                    Some([prims, small.1])
                })
                .take(3)
                .flatten()
                .collect();
            assert_eq!(trees.len(), 6, "too few vehicle seeds under 60");
            for tree in &trees {
                let parts = parts_of(tree, true);
                let n = parts.len();
                let mut parent: Vec<usize> = (0..n).collect();
                fn find(parent: &mut [usize], mut a: usize) -> usize {
                    while parent[a] != a {
                        a = parent[a];
                    }
                    a
                }
                let mut met = vec![false; n];
                for i in 0..n {
                    for j in (i + 1)..n {
                        if meet(&parts[i], &parts[j]) {
                            met[i] = true;
                            met[j] = true;
                            let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                            parent[ri] = rj;
                        }
                    }
                }
                let mut roots: Vec<usize> = (0..n).map(|i| find(&mut parent, i)).collect();
                roots.sort_unstable();
                roots.dedup();
                let loose: Vec<String> = (0..n)
                    .filter(|&i| !met[i])
                    .map(|i| parts[i].name.clone())
                    .collect();
                assert_eq!(report(tree), (roots.len(), loose));
                for a in &parts {
                    for b in &parts {
                        for &p in &a.samples {
                            assert_eq!(
                                holds(b, p),
                                b.contains(p),
                                "{} at {p}: the prefilter and {}'s solid disagree",
                                a.name,
                                b.name
                            );
                        }
                    }
                }
            }
        }

        /// Two planks laid across one another overlap where no corner of
        /// either lies; a hair apart, they do not.
        #[test]
        fn two_crossing_planks_meet_and_a_gap_between_them_is_one() {
            use crate::pds::avatar::default_visuals::craftwork::{Coat, Work, bound, stock};
            let red = Coat::new([0.5, 0.1, 0.1], 0.9);
            let laid = |y: f32| {
                let mut w = Work::new();
                w.block(stock::LIME, [2.0, 0.02, 0.1], [0.0; 3])
                    .block(stock::IRON, [0.1, 0.02, 1.0], [0.3, y, 0.0])
                    .strip(
                        red,
                        [bevy::math::Vec3::ZERO, bevy::math::Vec3::X * 0.8],
                        [0.02, 0.01],
                        bevy::math::Vec3::Z,
                    );
                super::report(&bound(&[w])[0]).0
            };
            assert_eq!(laid(0.018), 1, "2 mm into one another");
            assert_eq!(laid(0.022), 2, "2 mm of air between");
        }

        /// Two res-6 sweeps crossing at right angles, their axes 0.17 m
        /// apart: their facing flats overlap by 3.2 mm, in a lens no ring
        /// vertex reaches - each one's samples lie a station off the
        /// crossing - so only [`super::meet`]'s witness finds it. 0.18 m
        /// apart they miss by 6.8 mm, which the round reading (radii 0.1 m
        /// each) took for an overlap.
        #[test]
        fn two_crossing_sweeps_meet_where_their_flats_overlap() {
            use crate::pds::generator::GeneratorKind;
            let bar = |a: [f32; 3], b: [f32; 3]| {
                let mut kind = spine(
                    &[(a, 0.1), (b, 0.1)],
                    6,
                    SovereignMaterialSettings::default(),
                );
                if let GeneratorKind::Spine {
                    samples_per_segment,
                    ..
                } = &mut kind
                {
                    *samples_per_segment = 2;
                }
                prim(kind, [0.0; 3], id_quat())
            };
            let crossing = |gap: f32| {
                with(
                    bar([-0.3, 0.0, 0.0], [0.3, 0.0, 0.0]),
                    vec![bar([0.0, gap, -0.3], [0.0, gap, 0.3])],
                )
            };
            assert_eq!(report(&crossing(0.17)), (1, Vec::<String>::new()));
            assert_eq!(report(&crossing(0.18)).0, 2);
        }
    }
}

/// What of a vehicle can be SEEN, read off its generator tree (#1619): how
/// much of each lit part shows past the rest of her - a ray out of each of
/// its vertices along the mesher's own normal, blocked by any other part's
/// drawn triangle ([`lit_shares`]).
///
/// A lamp drawn inside its host shows nothing, and no other guard can see
/// it: [`touch`] reads a part inside another as one that meets it. Twice an
/// agreed prototype buried one - the coaxial's beacon in her fairing
/// (#1628) and the tandem's in her aft pylon (#1630) - where the owner's
/// sheets showed no beacon and nothing asked why.
///
/// The blades a turning hub carries are not in the way: they sweep, and a
/// lamp under a disc shows between them. Every other part is, its triangles
/// culled by its own box so a ray is tested only against what it could
/// meet.
#[cfg(test)]
pub(crate) mod sight {
    use bevy::math::{Affine3A, Quat, Vec3};
    use bevy::mesh::{Indices, Mesh, VertexAttributeValues};

    use crate::pds::generator::{Generator, GeneratorKind};
    use crate::world_builder::build_primitive_mesh;

    /// How far off its surface a ray starts (m), so it does not meet the
    /// face it leaves.
    const LIFT: f32 = 1e-4;

    /// One part's drawn triangles in the root's frame, and their box.
    struct Drawn {
        lo: Vec3,
        hi: Vec3,
        triangles: Vec<[Vec3; 3]>,
    }

    /// `part`'s transform under `parent`.
    fn placed(part: &Generator, parent: Affine3A) -> Affine3A {
        let t = &part.transform;
        parent
            * Affine3A::from_scale_rotation_translation(
                Vec3::from(t.scale.0),
                Quat::from_array(t.rotation.0).normalize(),
                Vec3::from(t.translation.0),
            )
    }

    /// Every triangle `part` and what it carries draw, under `parent` - but
    /// a turning hub's blades.
    fn triangles(part: &Generator, parent: Affine3A, out: &mut Vec<[Vec3; 3]>) {
        if matches!(part.kind, GeneratorKind::ParticleSystem(_)) {
            return;
        }
        let world = placed(part, parent);
        if let Some(def) = part.kind.shape_def() {
            let drawn = def.triangles().into_iter();
            out.extend(drawn.map(|t| t.map(|p| world.transform_point3(p))));
        }
        // A grammar has no mesh of its own: the primitives' mesher would
        // answer for it with a cube a metre wide, and hide all behind it.
        let mesh = (part.kind.shape_def().is_none()).then(|| build_primitive_mesh(&part.kind).mesh);
        let mesh = mesh.as_ref();
        if let Some((Some(VertexAttributeValues::Float32x3(at)), Some(indices))) =
            mesh.map(|m| (m.attribute(Mesh::ATTRIBUTE_POSITION), m.indices()))
        {
            let at: Vec<Vec3> = at
                .iter()
                .map(|p| world.transform_point3(Vec3::from(*p)))
                .collect();
            let corner: Vec<usize> = match indices {
                Indices::U16(i) => i.iter().map(|&i| usize::from(i)).collect(),
                Indices::U32(i) => i.iter().map(|&i| i as usize).collect(),
            };
            out.extend(corner.chunks(3).map(|c| [at[c[0]], at[c[1]], at[c[2]]]));
        }
        let turning = part.spin.is_some();
        for child in &part.children {
            if turning && matches!(child.kind, GeneratorKind::Cuboid { .. }) && child.spin.is_none()
            {
                continue;
            }
            triangles(child, world, out);
        }
    }

    /// Whether the ray from `o` along `d` passes through the box `lo..hi`
    /// ahead of it - the slab test.
    fn crosses(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> bool {
        let (mut near, mut far) = (0.0f32, f32::MAX);
        for axis in 0..3 {
            if d[axis].abs() < 1e-12 {
                if o[axis] < lo[axis] || o[axis] > hi[axis] {
                    return false;
                }
                continue;
            }
            let (a, b) = (
                (lo[axis] - o[axis]) / d[axis],
                (hi[axis] - o[axis]) / d[axis],
            );
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return false;
            }
        }
        true
    }

    /// Whether the ray from `o` along `d` meets the triangle ahead of it -
    /// Moller and Trumbore's test.
    fn meets(o: Vec3, d: Vec3, [a, b, c]: &[Vec3; 3]) -> bool {
        let (e1, e2) = (*b - *a, *c - *a);
        let p = d.cross(e2);
        let det = e1.dot(p);
        if det.abs() < 1e-12 {
            return false;
        }
        let inv = 1.0 / det;
        let s = o - *a;
        let u = s.dot(p) * inv;
        if !(0.0..=1.0).contains(&u) {
            return false;
        }
        let q = s.cross(e1);
        let v = d.dot(q) * inv;
        v >= 0.0 && u + v <= 1.0 && e2.dot(q) * inv > 0.0
    }

    /// Whether `g` glows.
    fn lit(g: &Generator) -> bool {
        g.kind
            .material()
            .is_some_and(|m| m.emission_strength.0 > 0.0)
    }

    /// Every lit part among `root`'s children - each one whose material
    /// glows - with the share of its vertices that see out past the rest of
    /// her: a ray along the vertex's own normal that meets no other part.
    ///
    /// A lamp is measured where the root hangs it, so a lit part hung under
    /// another would go unread: it panics on one rather than pass it, and
    /// on a lamp whose mesh carries no normals to cast along.
    pub(crate) fn lit_shares(root: &Generator) -> Vec<(usize, f32)> {
        fn no_lamp_under(g: &Generator, path: &str) {
            for (i, child) in g.children.iter().enumerate() {
                assert!(
                    !lit(child),
                    "a lit part hangs under another at {path}/{i}: hang it on the root"
                );
                no_lamp_under(child, &format!("{path}/{i}"));
            }
        }
        for (i, part) in root.children.iter().enumerate() {
            no_lamp_under(part, &format!("0/{i}"));
        }
        let parts: Vec<Drawn> = root
            .children
            .iter()
            .map(|part| {
                let mut tris = Vec::new();
                triangles(part, Affine3A::IDENTITY, &mut tris);
                let (lo, hi) = tris.iter().flatten().fold(
                    (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                    |(lo, hi), p| (lo.min(*p), hi.max(*p)),
                );
                Drawn {
                    lo,
                    hi,
                    triangles: tris,
                }
            })
            .collect();
        let mut out = Vec::new();
        for (i, lamp) in root.children.iter().enumerate() {
            if !lit(lamp) {
                continue;
            }
            let world = placed(lamp, Affine3A::IDENTITY);
            let scale = Vec3::from(lamp.transform.scale.0);
            let mesh = build_primitive_mesh(&lamp.kind).mesh;
            let (
                Some(VertexAttributeValues::Float32x3(at)),
                Some(VertexAttributeValues::Float32x3(normals)),
            ) = (
                mesh.attribute(Mesh::ATTRIBUTE_POSITION),
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
            )
            else {
                panic!("lit part {i} is drawn with no normals to look out along");
            };
            let (mut out_of_sight, mut all) = (0usize, 0usize);
            for (p, n) in at.iter().zip(normals) {
                // A normal goes by the inverse of the scale its surface was
                // stretched by: the node's linear part is R S, and
                // R S (n / S^2) is R (n / S).
                let n = world
                    .transform_vector3(Vec3::from(*n) / (scale * scale))
                    .normalize_or_zero();
                if n == Vec3::ZERO {
                    continue;
                }
                all += 1;
                let o = world.transform_point3(Vec3::from(*p)) + n * LIFT;
                let blocked = parts.iter().enumerate().any(|(j, part)| {
                    j != i
                        && crosses(o, n, part.lo, part.hi)
                        && part.triangles.iter().any(|t| meets(o, n, t))
                });
                if blocked {
                    out_of_sight += 1;
                }
            }
            let shows = (all - out_of_sight) as f32 / all.max(1) as f32;
            out.push((i, shows));
        }
        out
    }
}
