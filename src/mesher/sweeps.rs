//! Spline-sweep meshers (#689): the Spine tube (circular profile swept along
//! a Catmull-Rom path with per-point radius) and the Lathe revolve (a
//! bottom-to-top silhouette spun around Y, with the SL-style path-cut /
//! hollow closures). Both interpolate with `bevy_curve::cubic_splines`, so
//! the serialized recipe is just the control points.

use bevy::curve::cubic_splines::{CubicCardinalSpline, CubicGenerator};
use bevy::prelude::*;

use crate::pds::generator::FaceKey;

use super::base::mesh_from_parts;
use super::faces::{FaceSpans, PrimMesh};

/// One sampled station along a spine: centreline point, tube radius, the
/// parallel-transported frame, and the radius slope `dr/ds` that tilts the
/// surface normal on a tapering tube.
#[derive(Clone)]
pub(crate) struct SpineStation {
    pub pos: Vec3,
    pub radius: f32,
    pub tangent: Vec3,
    pub normal: Vec3,
    pub binormal: Vec3,
    pub slope: f32,
}

/// Sample a spine's Catmull-Rom curve (positions and radii ride one `Vec4`
/// spline) into parallel-transport-framed stations. Shared by the mesh
/// builder and the coarse collider-hull sampler so physics can never
/// diverge from the visible tube, and by the vehicle guards' touch helper
/// so a guard reads the tube that is drawn (#1393). Falls back to a
/// straight 2-station rod when the point list is degenerate (the sanitizer
/// prevents that on any networked record).
pub(crate) fn spine_stations(
    points: &[(Vec3, f32)],
    samples_per_segment: u32,
) -> Vec<SpineStation> {
    let fallback = [
        (Vec3::new(0.0, -0.5, 0.0), 0.15),
        (Vec3::new(0.0, 0.5, 0.0), 0.15),
    ];
    let points = if points.len() >= 2 { points } else { &fallback };

    let ctrl: Vec<Vec4> = points.iter().map(|(p, r)| p.extend(r.max(0.005))).collect();
    let n_seg = (ctrl.len() - 1) as u32;
    let per = samples_per_segment.clamp(2, 64);
    let n_samples = n_seg * per;

    // The spline passes through every control point (mirrored endpoints);
    // ctrl.len() >= 2 makes to_curve infallible here.
    let curve = CubicCardinalSpline::new_catmull_rom(ctrl)
        .to_curve()
        .expect("spine spline needs 2+ points");

    // Sample positions / radii / tangents along the whole domain.
    let mut raw: Vec<(Vec3, f32, Vec3)> = Vec::with_capacity(n_samples as usize + 1);
    for i in 0..=n_samples {
        let t = i as f32 / per as f32;
        let v = curve.position(t);
        let vel = curve.velocity(t);
        raw.push((v.truncate(), v.w.max(0.005), vel.truncate()));
    }

    // Tangents: normalized velocity, falling back to the chord (then +Y) so
    // a coincident control point can't produce a zero frame.
    let chord = |i: usize| -> Vec3 {
        let next = raw.get(i + 1).map(|s| s.0).unwrap_or(raw[i].0);
        let prev = if i > 0 { raw[i - 1].0 } else { raw[i].0 };
        (next - prev).normalize_or_zero()
    };
    let tangents: Vec<Vec3> = (0..raw.len())
        .map(|i| {
            let t = raw[i].2.normalize_or_zero();
            if t != Vec3::ZERO {
                t
            } else {
                let c = chord(i);
                if c != Vec3::ZERO { c } else { Vec3::Y }
            }
        })
        .collect();

    // Parallel transport: seed a normal perpendicular to the first tangent,
    // then rotate it by the minimal rotation between consecutive tangents -
    // the rotation-minimizing frame that keeps the tube from spiralling.
    let seed_axis = if tangents[0].dot(Vec3::Y).abs() < 0.9 {
        Vec3::Y
    } else {
        Vec3::X
    };
    let mut normal = seed_axis.cross(tangents[0]).normalize_or_zero();
    if normal == Vec3::ZERO {
        normal = Vec3::X;
    }

    let mut stations = Vec::with_capacity(raw.len());
    for i in 0..raw.len() {
        if i > 0 {
            let q = Quat::from_rotation_arc(tangents[i - 1], tangents[i]);
            normal = q * normal;
        }
        // Re-orthogonalize against drift.
        normal = (normal - tangents[i] * normal.dot(tangents[i])).normalize_or_zero();
        if normal == Vec3::ZERO {
            normal = tangents[i].any_orthonormal_vector();
        }
        let binormal = tangents[i].cross(normal).normalize_or_zero();

        // Radius slope vs arc length, from neighbours (central difference).
        let (p_prev, r_prev) = {
            let j = i.saturating_sub(1);
            (raw[j].0, raw[j].1)
        };
        let (p_next, r_next) = {
            let j = (i + 1).min(raw.len() - 1);
            (raw[j].0, raw[j].1)
        };
        let ds = (p_next - p_prev).length().max(1e-5);
        let slope = (r_next - r_prev) / ds;

        stations.push(SpineStation {
            pos: raw[i].0,
            radius: raw[i].1,
            tangent: tangents[i],
            normal,
            binormal,
            slope,
        });
    }
    stations
}

/// The stations a spine keeps under its path trim: those inside the
/// `[t0, t1]` arc-length band (stations are dense - 2..64 per segment - so
/// snapping to the nearest station is visually exact), never fewer than two.
/// Shared by the mesher and the vehicle guards' touch helper (#1393), which
/// read a trimmed band - a sail drawn in strips - as the strip it is.
pub(crate) fn kept_stations(
    all: &[SpineStation],
    t0: f32,
    t1: f32,
) -> std::ops::RangeInclusive<usize> {
    let mut full_arc = vec![0.0f32; all.len()];
    for i in 1..all.len() {
        full_arc[i] = full_arc[i - 1] + (all[i].pos - all[i - 1].pos).length();
    }
    let total = full_arc.last().copied().unwrap_or(0.0).max(1e-5);
    let (t0, t1) = (t0.clamp(0.0, 1.0), t1.clamp(0.0, 1.0).max(t0 + 1e-3));
    let i0 = full_arc.partition_point(|a| *a < t0 * total - 1e-6);
    let i1 = full_arc
        .partition_point(|a| *a <= t1 * total + 1e-6)
        .saturating_sub(1);
    let (i0, i1) = if i1 > i0 {
        (i0, i1)
    } else {
        (i0.min(all.len() - 2), i0.min(all.len() - 2) + 1)
    };
    i0..=i1
}

/// How far a texture may lean where a shape tapers, as the tangent of the
/// lean: past it the surface is cut into one more gore.
const MOST_SHEAR: f32 = 0.35;
/// The most gores a surface is cut into: forty degrees each for a full turn.
const MOST_GORES: u32 = 9;
/// Two neighbouring stretches of a profile that turn by more than this
/// (forty degrees, as a cosine) meet in a crease, where a texture may break.
const CREASE: f32 = 0.766;
/// A stretch that climbs less than its radius changes by this share of its
/// length (fourteen degrees off level) lies flat.
const FLAT: f32 = 0.97;
/// The share of a run's length that may taper more than its gores allow for.
const NOSE: f32 = 0.2;

/// One smooth stretch of a round surface and how its texture goes round it
/// (#2038).
///
/// U is metres around the surface. Where the radius changes along the shape,
/// no single measure does: with one circumference for all of it a cone's
/// brim is stretched and its tip crushed, and with each ring's own (#938 to
/// #2038) a line of equal U leans by its angle times the taper - nothing
/// where the wrap starts, a full turn's worth at its end, which drew every
/// tapering roof with slanted slates. So the surface is cut into gores, as a
/// balloon is: each ring keeps its own radius, measured from the middle of
/// the gore, and a gore is narrow enough that nothing in it leans by more
/// than [`MOST_SHEAR`]. The seams between gores are the price; a surface
/// whose radius does not change has one gore and no seam, and a slight taper
/// has one too.
///
/// A crease in the profile starts a new run, so that a drum's wall keeps
/// its one gore whatever its chamfer needs.
struct TextureRun {
    from: usize,
    to: usize,
    segments: u32,
    gores: u32,
    /// The run's mean radius, on which the gores' middles are laid out.
    radius: f32,
    /// The kept angle.
    turn: f32,
    /// Whether it lies as flat as a cap.
    flat: bool,
}

impl TextureRun {
    /// Its stations: the last is the next run's first.
    fn stations(&self) -> std::ops::RangeInclusive<usize> {
        self.from..=self.to
    }

    /// The segment its `gore`th gore starts at.
    fn border(&self, gore: u32) -> u32 {
        (gore * self.segments + self.gores / 2) / self.gores
    }

    /// One ring's vertices at radius `r`: which segment's edge each stands
    /// on and its U. A border between two gores has one for either side.
    fn columns(&self, r: f32) -> impl Iterator<Item = (u32, f32)> + '_ {
        let step = self.turn / self.segments as f32;
        (0..self.gores).flat_map(move |g| {
            let (from, to) = (self.border(g), self.border(g + 1));
            let middle = (from + to) as f32 * 0.5 * step;
            (from..=to).map(move |j| {
                let u = middle * self.radius + (j as f32 * step - middle) * r;
                (j, u)
            })
        })
    }

    /// The triangles between its rings, ring by ring and around, the first
    /// of its vertices being `base`.
    fn stitch(&self, base: u32, idx: &mut Vec<u32>) {
        let row = self.segments + self.gores;
        for ring in 0..(self.to - self.from) as u32 {
            for g in 0..self.gores {
                for j in self.border(g)..self.border(g + 1) {
                    let a = base + ring * row + j + g;
                    idx.extend_from_slice(&[a, a + row, a + row + 1, a, a + row + 1, a + 1]);
                }
            }
        }
    }
}

/// The length along a profile of `(radius, height)` stations at each of them.
fn profile_lengths(profile: &[Vec2]) -> Vec<f32> {
    let mut along = vec![0.0f32; profile.len()];
    for i in 1..profile.len() {
        along[i] = along[i - 1] + (profile[i] - profile[i - 1]).length();
    }
    along
}

/// A profile of `(radius, height)` stations as its [`TextureRun`]s, turned
/// by `turn` in `segments` steps.
fn texture_runs(profile: &[Vec2], segments: u32, turn: f32) -> Vec<TextureRun> {
    let way = |i: usize| (profile[i + 1] - profile[i]).normalize_or_zero();
    let last = profile.len() - 1;
    let mut runs = Vec::new();
    let mut from = 0;
    // The last stretch with a length and so a direction: two stations may
    // stand in one place.
    let mut before = Vec2::ZERO;
    for i in 0..last {
        let now = way(i);
        if now == Vec2::ZERO {
            continue;
        }
        if before != Vec2::ZERO && before.dot(now) < CREASE {
            runs.push(texture_run(profile, from, i, segments, turn));
            from = i;
        }
        before = now;
    }
    runs.push(texture_run(profile, from, last, segments, turn));
    runs
}

/// The run between two stations of a profile.
fn texture_run(profile: &[Vec2], from: usize, to: usize, segments: u32, turn: f32) -> TextureRun {
    let (mut slopes, mut length, mut area) = (Vec::new(), 0.0f32, 0.0f32);
    for pair in profile[from..=to].windows(2) {
        let long = (pair[1] - pair[0]).length();
        if long < 1e-6 {
            continue;
        }
        slopes.push(((pair[1].x - pair[0].x).abs() / long, long));
        length += long;
        area += long * (pair[0].x + pair[1].x) * 0.5;
    }
    slopes.sort_by(|a, b| b.0.total_cmp(&a.0));
    let level = slopes.last().map_or(0.0, |s| s.0);
    // The taper that counts is the one its steepest fifth reaches: the round
    // nose of a long limb does not cut the limb into gores.
    let mut left = length * NOSE;
    let taper = slopes
        .iter()
        .find(|(_, long)| {
            left -= long;
            left <= 0.0
        })
        .map_or(0.0, |s| s.0);
    let wanted = (turn * 0.5 * taper / MOST_SHEAR).ceil() as u32;
    TextureRun {
        from,
        to,
        segments,
        gores: wanted.clamp(1, MOST_GORES.min((segments / 2).max(1))),
        radius: if length > 0.0 {
            area / length
        } else {
            profile[from].x
        },
        turn,
        flat: level > FLAT,
    }
}

/// Build the Spine tube mesh: a circular profile of `resolution` segments
/// stitched over the [`spine_stations`] rings. SL-style cuts (#691):
/// `a0..a1` is the kept **angular range** of the ring (an open gutter /
/// half-pipe along the curve, closed by two edge strips), `t0..t1` trims
/// the kept **path range** (end caps move to the trimmed ends), and
/// `inner_frac > 0` hollows the tube into a shell (caps become annular).
/// Vertex torture rides on top via the shared post-pass.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_spine_mesh(
    points: &[(Vec3, f32)],
    resolution: u32,
    samples_per_segment: u32,
    a0: f32,
    a1: f32,
    t0: f32,
    t1: f32,
    inner_frac: f32,
) -> PrimMesh {
    use std::f32::consts::TAU;
    let res = resolution.clamp(3, 64);
    let full = (a1 - a0).abs() >= TAU - 1e-3;
    let k = inner_frac.clamp(0.0, 0.99);
    let hollow = k > 1e-4;
    let all = spine_stations(points, samples_per_segment);
    let stations = &all[kept_stations(&all, t0, t1)];
    let n_rings = stations.len() as u32;

    // Texture coordinates in metres of the surface (#938), U around the tube
    // in gores and V along it: see `TextureRun`. A cut face's V is the length
    // of the centre line it lies on.
    let mut arc = vec![0.0f32; stations.len()];
    for i in 1..stations.len() {
        arc[i] = arc[i - 1] + (stations[i].pos - stations[i - 1].pos).length();
    }
    let v_of = |i: usize| arc[i];
    let profile: Vec<Vec2> = stations
        .iter()
        .zip(&arc)
        .map(|(st, along)| Vec2::new(st.radius, *along))
        .collect();
    let along = profile_lengths(&profile);
    let runs = texture_runs(&profile, res, (a1 - a0).abs());
    let ang = |j: u32| a0 + (a1 - a0) * (j as f32 / res as f32);

    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut nor: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut spans = FaceSpans::new();

    // Tube surface grid - outer, plus an inner shell when hollow. The
    // surface normal of a tapering tube tilts along the tangent by the
    // radius slope (`dr/ds`), same as a cone's wall.
    let mut shells = vec![(1.0f32, false)];
    if hollow {
        shells.push((k, true));
    }
    for (scale, inward) in shells {
        let sgn = if inward { -1.0 } else { 1.0 };
        for run in &runs {
            let base = pos.len() as u32;
            for ri in run.stations() {
                let st = &stations[ri];
                for (j, u) in run.columns(st.radius) {
                    let (sn, cs) = ang(j).sin_cos();
                    let dir = st.normal * cs + st.binormal * sn;
                    let p = st.pos + dir * (st.radius * scale);
                    let n = (dir - st.tangent * (st.slope * scale)).normalize_or_zero() * sgn;
                    pos.push(p.to_array());
                    nor.push(n.to_array());
                    uv.push([u * scale, along[ri]]);
                }
            }
            run.stitch(base, &mut idx);
        }
        spans.mark(&idx, if inward { FaceKey::Bore } else { FaceKey::Wall });
    }

    // End caps, normal along ∓tangent: a disc fan over the kept arc when
    // solid (a pie for an open ring - the centre lies on the cut plane), an
    // annular band outer → inner when hollow.
    for (st, sgn, face) in [
        (&stations[0], -1.0f32, FaceKey::Bottom),
        (
            stations.last().expect("stations non-empty"),
            1.0f32,
            FaceKey::Top,
        ),
    ] {
        let nrm = (st.tangent * sgn).to_array();
        let base = pos.len() as u32;
        if hollow {
            for j in 0..=res {
                let (sn, cs) = ang(j).sin_cos();
                let dir = st.normal * cs + st.binormal * sn;
                pos.push((st.pos + dir * st.radius).to_array());
                nor.push(nrm);
                uv.push([0.5 + 0.5 * cs, 0.5 + 0.5 * sn]);
                pos.push((st.pos + dir * (st.radius * k)).to_array());
                nor.push(nrm);
                uv.push([0.5 + 0.5 * k * cs, 0.5 + 0.5 * k * sn]);
            }
            for j in 0..res {
                let b = base + j * 2;
                idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
            }
        } else {
            pos.push(st.pos.to_array());
            nor.push(nrm);
            uv.push([0.5, 0.5]);
            for j in 0..=res {
                let (sn, cs) = ang(j).sin_cos();
                let dir = st.normal * cs + st.binormal * sn;
                pos.push((st.pos + dir * st.radius).to_array());
                nor.push(nrm);
                uv.push([0.5 + 0.5 * cs, 0.5 + 0.5 * sn]);
            }
            for j in 0..res {
                idx.extend_from_slice(&[base, base + 1 + j, base + 2 + j]);
            }
        }
        spans.mark(&idx, face);
    }

    // Edge strips closing an open angular ring (path-cut): one strip per
    // cut angle, running the whole path from the outer surface to the axis
    // (solid) or the inner shell (hollow). The face normal is the ring
    // tangent at the cut angle.
    if !full {
        for (j_edge, sgn, face) in [
            (0u32, -1.0f32, FaceKey::PathCutStart),
            (res, 1.0f32, FaceKey::PathCutEnd),
        ] {
            let a = ang(j_edge);
            let (sn, cs) = a.sin_cos();
            let base = pos.len() as u32;
            for (ri, st) in stations.iter().enumerate() {
                let dir = st.normal * cs + st.binormal * sn;
                let edge_n = ((st.normal * -sn + st.binormal * cs) * sgn).normalize_or_zero();
                // The cut face spans the shell radially, so its U is that
                // radial extent in metres.
                pos.push((st.pos + dir * st.radius).to_array());
                nor.push(edge_n.to_array());
                uv.push([st.radius, v_of(ri)]);
                let inner_r = if hollow { st.radius * k } else { 0.0 };
                if hollow {
                    pos.push((st.pos + dir * (st.radius * k)).to_array());
                } else {
                    pos.push(st.pos.to_array());
                }
                nor.push(edge_n.to_array());
                uv.push([inner_r, v_of(ri)]);
            }
            for ri in 0..n_rings - 1 {
                let b = base + ri * 2;
                idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
            }
            spans.mark(&idx, face);
        }
    }

    mesh_from_parts(pos, nor, uv, idx, spans)
}

/// Coarse analytic point cloud for the Spine's convex-hull collider: a few
/// ring directions at every station of a low-rate resample. The hull fills
/// the concave side of a bent spine - the usual standoff trade, matching
/// every other tortured prim.
pub(super) fn spine_hull_points(points: &[(Vec3, f32)]) -> Vec<Vec3> {
    const HULL_DIRS: u32 = 6;
    use std::f32::consts::TAU;
    let stations = spine_stations(points, 3);
    let mut out = Vec::with_capacity(stations.len() * HULL_DIRS as usize);
    for st in &stations {
        for j in 0..HULL_DIRS {
            let a = j as f32 / HULL_DIRS as f32 * TAU;
            let (s, c) = a.sin_cos();
            out.push(st.pos + (st.normal * c + st.binormal * s) * st.radius);
        }
    }
    out
}

/// Trim `stations` to the `[t0, t1]` arc-length band of the profile
/// polyline (the Lathe's **profile-cut**): exact endpoint stations are
/// interpolated in, so the cut lands where the slider says instead of
/// snapping to the nearest authored station. The identity band returns the
/// stations untouched.
pub(crate) fn trim_profile_stations(stations: Vec<Vec2>, t0: f32, t1: f32) -> Vec<Vec2> {
    let (t0, t1) = (t0.clamp(0.0, 1.0), t1.clamp(0.0, 1.0));
    if t0 <= 1e-4 && t1 >= 1.0 - 1e-4 {
        return stations;
    }
    let t1 = t1.max(t0 + 1e-3);
    let mut arc = vec![0.0f32; stations.len()];
    for i in 1..stations.len() {
        arc[i] = arc[i - 1] + (stations[i] - stations[i - 1]).length();
    }
    let total = arc.last().copied().unwrap_or(0.0);
    if total <= 1e-6 {
        return stations;
    }
    let sample = |s: f32| -> Vec2 {
        let s = s.clamp(0.0, total);
        let i = arc.partition_point(|a| *a < s).clamp(1, stations.len() - 1);
        let span = (arc[i] - arc[i - 1]).max(1e-6);
        stations[i - 1].lerp(stations[i], ((s - arc[i - 1]) / span).clamp(0.0, 1.0))
    };
    let (s0, s1) = (t0 * total, t1 * total);
    let mut out = vec![sample(s0)];
    for (i, st) in stations.iter().enumerate() {
        if arc[i] > s0 + 1e-6 && arc[i] < s1 - 1e-6 {
            out.push(*st);
        }
    }
    out.push(sample(s1));
    out
}

/// Resolve a lathe's profile points into meshing stations: the raw polyline
/// when `smooth` is off, or a Catmull-Rom resample through every station
/// when it's on. Radii are floored at zero (a spline overshoot below the
/// axis pinches to a pole instead of crossing it). Shared by the mesher,
/// the collider-hull sampler and the vehicle guards' touch helper (#1393).
/// Falls back to a unit cone profile on a degenerate list (sanitize
/// prevents that on networked records).
pub(crate) fn lathe_stations(points: &[(f32, f32)], smooth: bool) -> Vec<Vec2> {
    let fallback = [(0.3, -0.5), (0.0, 0.5)];
    let points = if points.len() >= 2 {
        points
    } else {
        &fallback[..]
    };
    let ctrl: Vec<Vec2> = points.iter().map(|(r, h)| Vec2::new(*r, *h)).collect();

    let mut stations: Vec<Vec2> = if smooth {
        const PER_SEGMENT: u32 = 6;
        let n_samples = (ctrl.len() as u32 - 1) * PER_SEGMENT;
        let curve = CubicCardinalSpline::new_catmull_rom(ctrl)
            .to_curve()
            .expect("lathe spline needs 2+ points");
        (0..=n_samples)
            .map(|i| curve.position(i as f32 / PER_SEGMENT as f32))
            .collect()
    } else {
        ctrl
    };
    for s in stations.iter_mut() {
        s.x = s.x.max(0.0);
    }
    stations
}

/// Build the Lathe mesh: the profile stations revolved around Y over the
/// `a0..a1` angular range (path-cut), optionally **hollow** (`inner_frac >
/// 0` → a proportional inner shell), with `t0..t1` the kept arc-length band
/// of the silhouette (profile-cut - slice a vase's top off without
/// re-authoring its stations). Open ends with a non-zero radius are closed
/// by disc / annulus caps; an open angular wedge by two flat cut faces
/// spanning profile → bore (or axis).
#[allow(clippy::too_many_arguments)]
pub(super) fn build_lathe_mesh(
    points: &[(f32, f32)],
    resolution: u32,
    smooth: bool,
    inner_frac: f32,
    a0: f32,
    a1: f32,
    t0: f32,
    t1: f32,
) -> PrimMesh {
    use std::f32::consts::TAU;
    let segs = resolution.clamp(3, 128);
    let full = (a1 - a0).abs() >= TAU - 1e-3;
    let k = inner_frac.clamp(0.0, 0.99);
    let hollow = k > 1e-4;
    let stations = trim_profile_stations(lathe_stations(points, smooth), t0, t1);
    let n_st = stations.len() as u32;
    let ang = |i: u32| a0 + (a1 - a0) * (i as f32 / segs as f32);
    // Texture coordinates in metres of the surface (#938), U around it in
    // gores and V down the silhouette: see `TextureRun`. What lies flat
    // wears its texture from above, as the caps do.
    let prof_arc = profile_lengths(&stations);
    let prof_total = prof_arc.last().copied().unwrap_or(0.0);
    let mut runs = texture_runs(&stations, segs, (a1 - a0).abs());
    for run in runs.iter_mut().filter(|run| run.flat) {
        run.gores = 1;
    }

    // Per-station outward 2D profile normal `(radial, y)`: perpendicular to
    // the local profile tangent, averaged across neighbours so a smooth
    // silhouette shades smoothly.
    let prof_normal = |i: usize| -> Vec2 {
        let prev = stations[i.saturating_sub(1)];
        let next = stations[(i + 1).min(stations.len() - 1)];
        let tang = next - prev;
        let n = Vec2::new(tang.y, -tang.x).normalize_or_zero();
        if n == Vec2::ZERO { Vec2::X } else { n }
    };

    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut nor: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut spans = FaceSpans::new();

    // Outer (+ inner, when hollow) revolved surface. The inner shell scales
    // radii proportionally (same convention as the frustum bore), keeping
    // the profile normals reusable, flipped inward.
    let mut shells = vec![(1.0f32, false)];
    if hollow {
        shells.push((k, true));
    }
    for (scale, inward) in shells {
        let sgn = if inward { -1.0 } else { 1.0 };
        for run in &runs {
            let base = pos.len() as u32;
            for si in run.stations() {
                let (st, pn) = (stations[si], prof_normal(si));
                for (i, u) in run.columns(st.x) {
                    let (s, c) = ang(i).sin_cos();
                    let at = [scale * st.x * c, st.y, scale * st.x * s];
                    pos.push(at);
                    nor.push([sgn * pn.x * c, sgn * pn.y, sgn * pn.x * s]);
                    uv.push(if run.flat {
                        [at[0], at[2]]
                    } else {
                        [u * scale, prof_total - prof_arc[si]]
                    });
                }
            }
            run.stitch(base, &mut idx);
        }
        spans.mark(&idx, if inward { FaceKey::Bore } else { FaceKey::Wall });
    }

    // End caps at any non-pole profile end: fan disc (solid) or annulus
    // (hollow).
    let last = stations.len() - 1;
    for (si, ny, face) in [
        (0usize, -1.0f32, FaceKey::Bottom),
        (last, 1.0f32, FaceKey::Top),
    ] {
        let st = stations[si];
        if st.x <= 1e-4 {
            continue;
        }
        let nrm = [0.0, ny, 0.0];
        let base = pos.len() as u32;
        if hollow {
            for i in 0..=segs {
                let a = ang(i);
                let (s, c) = a.sin_cos();
                pos.push([st.x * c, st.y, st.x * s]);
                nor.push(nrm);
                uv.push([st.x * c, st.x * s]);
                pos.push([k * st.x * c, st.y, k * st.x * s]);
                nor.push(nrm);
                uv.push([k * st.x * c, k * st.x * s]);
            }
            for i in 0..segs {
                let b = base + i * 2;
                idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
            }
        } else {
            pos.push([0.0, st.y, 0.0]);
            nor.push(nrm);
            uv.push([0.0, 0.0]);
            for i in 0..=segs {
                let a = ang(i);
                let (s, c) = a.sin_cos();
                pos.push([st.x * c, st.y, st.x * s]);
                nor.push(nrm);
                uv.push([st.x * c, st.x * s]);
            }
            for i in 0..segs {
                idx.extend_from_slice(&[base, base + 1 + i, base + 2 + i]);
            }
        }
        spans.mark(&idx, face);
    }

    // Flat cut faces when the sweep is angularly open (path-cut): one strip
    // per edge, spanning outer profile → bore (hollow) or axis (solid).
    if !full {
        for (i_edge, sgn, face) in [
            (0u32, -1.0f32, FaceKey::PathCutStart),
            (segs, 1.0f32, FaceKey::PathCutEnd),
        ] {
            let a = ang(i_edge);
            let (s, c) = a.sin_cos();
            let nrm = [sgn * -s, 0.0, sgn * c];
            let base = pos.len() as u32;
            for (si, st) in stations.iter().enumerate() {
                // The cut face spans the shell radially at this station.
                pos.push([st.x * c, st.y, st.x * s]);
                nor.push(nrm);
                uv.push([st.x, prof_arc[si]]);
                let inner_x = if hollow { k * st.x } else { 0.0 };
                if hollow {
                    pos.push([k * st.x * c, st.y, k * st.x * s]);
                } else {
                    pos.push([0.0, st.y, 0.0]);
                }
                nor.push(nrm);
                uv.push([inner_x, prof_arc[si]]);
            }
            for si in 0..n_st - 1 {
                let b = base + si * 2;
                idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
            }
            spans.mark(&idx, face);
        }
    }

    mesh_from_parts(pos, nor, uv, idx, spans)
}

/// Coarse analytic point cloud for the Lathe's convex-hull collider: every
/// profile station revolved at a few angles. Concave silhouettes (a vase's
/// waist) hull-fill - the standard standoff trade.
pub(super) fn lathe_hull_points(points: &[(f32, f32)], smooth: bool) -> Vec<Vec3> {
    const HULL_DIRS: u32 = 8;
    use std::f32::consts::TAU;
    let stations = lathe_stations(points, smooth);
    let mut out = Vec::with_capacity(stations.len() * HULL_DIRS as usize);
    for st in &stations {
        for i in 0..HULL_DIRS {
            let a = i as f32 / HULL_DIRS as f32 * TAU;
            let (s, c) = a.sin_cos();
            out.push(Vec3::new(st.x * c, st.y, st.x * s));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::{Indices, VertexAttributeValues};
    use std::f32::consts::TAU;

    /// The witch hat the fault was seen on (#2038): a wide flat brim, a
    /// steep crown, a tip.
    const HAT: [(f32, f32); 6] = [
        (3.35, 0.0),
        (2.45, 0.57),
        (1.57, 1.84),
        (1.29, 2.53),
        (0.69, 3.80),
        (0.32, 4.95),
    ];

    /// A mesh's positions, its texture coordinates and its triangles.
    struct Parts {
        pos: Vec<[f32; 3]>,
        uv: Vec<[f32; 2]>,
        triangles: Vec<[u32; 3]>,
    }

    fn parts(built: &PrimMesh) -> Parts {
        let Some(VertexAttributeValues::Float32x3(pos)) =
            built.mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let Some(VertexAttributeValues::Float32x2(uv)) = built.mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("texture coordinates");
        };
        let Some(Indices::U32(idx)) = built.mesh.indices() else {
            panic!("indices");
        };
        Parts {
            pos: pos.clone(),
            uv: uv.clone(),
            triangles: idx.as_chunks::<3>().0.to_vec(),
        }
    }

    /// The least and the most a texture is stretched on any triangle of the
    /// first `walls`, metres of texture to a metre of surface along the
    /// direction that fares worst.
    fn stretch(built: &PrimMesh, walls: usize) -> (f32, f32) {
        let Parts { pos, uv, triangles } = parts(built);
        let (mut least, mut most) = (f32::MAX, 0.0f32);
        for t in &triangles[..walls] {
            let [a, b, c] = t.map(|i| Vec3::from_array(pos[i as usize]));
            let [ta, tb, tc] = t.map(|i| Vec2::from_array(uv[i as usize]));
            let (e, f) = (b - a, c - a);
            let along = e.normalize_or_zero();
            let across = (f - along * f.dot(along)).normalize_or_zero();
            let surface = Mat2::from_cols(
                Vec2::new(e.dot(along), 0.0),
                Vec2::new(f.dot(along), f.dot(across)),
            );
            if surface.determinant().abs() < 1e-5 {
                continue;
            }
            let map = Mat2::from_cols(tb - ta, tc - ta) * surface.inverse();
            // The singular values of a two by two matrix.
            let (half, det) = (
                (map.x_axis.length_squared() + map.y_axis.length_squared()) * 0.5,
                map.determinant(),
            );
            let apart = (half * half - det * det).max(0.0).sqrt();
            least = least.min((half - apart).max(0.0).sqrt());
            most = most.max((half + apart).sqrt());
        }
        (least, most)
    }

    #[test]
    fn a_tapering_surface_wears_its_texture_without_slant_or_stretch() {
        let spine: Vec<(Vec3, f32)> = HAT.iter().map(|&(r, y)| (Vec3::Y * y, r)).collect();
        let swept = build_spine_mesh(&spine, 28, 2, 0.0, TAU, 0.0, 1.0, 0.0);
        let turned = build_lathe_mesh(&HAT, 28, false, 0.0, 0.0, TAU, 0.0, 1.0);
        for (built, rings, what) in [(swept, 10, "swept"), (turned, 5, "turned")] {
            let (least, most) = stretch(&built, rings * 28 * 2);
            // Without gores the brim leans by its taper, 0.84, times the
            // angle: a tangent of more than five at the wrap's end.
            assert!(
                least > 0.70 && most < 1.45,
                "{what}: the texture runs from {least} to {most} of its size"
            );
        }
    }

    #[test]
    fn a_surface_that_does_not_taper_has_no_seam() {
        for (built, radius) in [
            (
                build_lathe_mesh(
                    &[(1.5, 0.0), (1.5, 4.0)],
                    24,
                    false,
                    0.0,
                    0.0,
                    TAU,
                    0.0,
                    1.0,
                ),
                1.5,
            ),
            (
                build_spine_mesh(
                    &[(Vec3::ZERO, 0.5), (Vec3::Y * 4.0, 0.5)],
                    24,
                    1,
                    0.0,
                    TAU,
                    0.0,
                    1.0,
                    0.0,
                ),
                0.5,
            ),
        ] {
            let uv = parts(&built).uv;
            for (j, at) in uv[..25].iter().enumerate() {
                let whole = TAU * radius * j as f32 / 24.0;
                assert!((at[0] - whole).abs() < 1e-3, "{j}: {} for {whole}", at[0]);
            }
        }
    }

    #[test]
    fn a_crease_keeps_the_gores_of_one_stretch_from_the_next() {
        // A drum with a chamfered, flat top.
        let drum = [
            Vec2::new(2.0, 0.0),
            Vec2::new(2.0, 1.0),
            Vec2::new(1.8, 1.2),
            Vec2::new(0.0, 1.2),
        ];
        let runs = texture_runs(&drum, 24, TAU);
        let read: Vec<_> = runs.iter().map(|r| (r.from, r.to, r.flat)).collect();
        assert_eq!(read, [(0, 1, false), (1, 2, false), (2, 3, true)]);
        assert_eq!(runs[0].gores, 1, "its wall has no seam");
        assert!(runs[1].gores > 1, "its chamfer has");
        // Every segment belongs to one gore, and the borders are the ends.
        for run in &runs {
            assert_eq!(run.border(0), 0);
            assert_eq!(run.border(run.gores), 24);
        }
    }

    #[test]
    fn a_round_nose_does_not_cut_a_limb_into_gores() {
        let limb = [
            Vec2::new(0.0, 0.0),
            Vec2::new(0.14, 0.05),
            Vec2::new(0.2, 0.2),
            Vec2::new(0.2, 3.0),
        ];
        assert_eq!(texture_run(&limb, 0, 3, 16, TAU).gores, 1);
    }
}
