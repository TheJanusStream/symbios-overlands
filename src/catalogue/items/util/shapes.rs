//! Free shapes of the [`util`](super) vocabulary: limbs swept along a path,
//! flat blades, rounded masses, and the small sums that scatter and turn them.
//! The kits drawn before they were built (the alien colony, the painted
//! city) are made of these; what only one of them grows or carves stays
//! with that kit.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use super::build::{
    aim_y, cone, cuboid_tapered, cylinder_tapered, id_quat, lathe, prim, prim_scaled, quat_mul,
    quat_x, quat_y, spine, superellipsoid, torus,
};
use crate::pds::generator::UvMapping;
use crate::pds::{
    Fp, Fp2, Fp3, Fp4, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings,
    SovereignTextureConfig, TortureParams,
};

/// A plain finish.
pub(in crate::catalogue::items) fn finish(
    color: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(roughness),
        metallic: Fp(metallic),
        ..Default::default()
    }
}

/// A surface whose texture carries its colour, `scale` tiles to a metre.
pub(in crate::catalogue::items) fn textured(
    roughness: f32,
    metallic: f32,
    scale: f32,
    texture: SovereignTextureConfig,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        uv_scale: Fp(scale),
        texture,
        ..finish([1.0; 3], roughness, metallic)
    }
}

/// `n` even turns round the Y axis, numbered.
pub(in crate::catalogue::items) fn turns(n: usize) -> impl Iterator<Item = (usize, f32)> {
    (0..n).map(move |i| (i, TAU * i as f32 / n as f32))
}

/// A fixed scatter in `[-1, 1]`: no two roots of a mound run alike, and the
/// same root runs the same way on every machine.
pub(in crate::catalogue::items) fn jitter(i: usize, salt: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (salt as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h >> 16) as f32 / 32767.5 - 1.0
}

/// The point `out` from the Y axis along `turn`, at height `y`.
pub(in crate::catalogue::items) fn round(turn: f32, out: f32, y: f32) -> [f32; 3] {
    [out * turn.cos(), y, out * turn.sin()]
}

/// `point` moved by `by`.
pub(in crate::catalogue::items) fn plus(point: [f32; 3], by: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| point[i] + by[i])
}

/// `v` turned by `turn`.
pub(in crate::catalogue::items) fn turned(turn: Fp4, v: [f32; 3]) -> [f32; 3] {
    (Quat::from_array(turn.0) * Vec3::from(v)).to_array()
}

/// The turn that stands a part up along `toward`, of any length.
pub(in crate::catalogue::items) fn up_along(toward: [f32; 3]) -> Fp4 {
    aim_y(Vec3::from(toward).normalize().to_array())
}

/// `part`, grown round the origin, set down at `foot` and leaned by `lean`.
pub(in crate::catalogue::items) fn planted(
    mut part: Generator,
    foot: [f32; 3],
    lean: Fp4,
) -> Generator {
    let t = &mut part.transform;
    t.translation = Fp3(foot);
    t.rotation = quat_mul(lean, t.rotation);
    part
}

/// `part` made solid, whatever its shape: what a visitor walks into. Its
/// collider is the hull of the whole part, so one that bends round an
/// opening closes it and stays open instead. (The shared `solid` leaves a
/// spine and a blob group as they are.)
pub(in crate::catalogue::items) fn firm(mut part: Generator) -> Generator {
    if let Some(common) = part.kind.common_mut() {
        common.solid = true;
    }
    part
}

/// The thinnest a spine's station may be; the sanitiser raises a thinner.
const THINNEST: f32 = 0.01;

/// A round limb through `stations` - x, y, z and thickness - authored where
/// it grows. `mesh` is its sides and its rings from station to station.
pub(in crate::catalogue::items) fn vine(
    stations: &[[f32; 4]],
    [sides, rings]: [u32; 2],
    material: SovereignMaterialSettings,
) -> Generator {
    let points: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&[x, y, z, thick]| ([x, y, z], thick.max(THINNEST)))
        .collect();
    prim(spine(&points, sides, rings, material), [0.0; 3], id_quat())
}

/// A petal, a plate, a leaf: a flat spine that runs out along `turn` from
/// the origin through `run` - how far out, how high, half how thick - and
/// is `wide` times as wide as it is thick.
///
/// It is authored four times too large and scaled back, so that its tip can
/// be thinner than a spine's thinnest and end in a point. Its texture is
/// laid flat over its broad side, for a spine's own mapping runs round a
/// limb. Give it its widest station well before its tip, or it looks cut
/// off.
pub(in crate::catalogue::items) fn blade(
    turn: f32,
    run: &[[f32; 3]],
    wide: f32,
    [sides, rings]: [u32; 2],
    mut material: SovereignMaterialSettings,
) -> Generator {
    const LARGER: f32 = 4.0;
    const TIP: f32 = 0.003;
    let last = run.len() - 1;
    let points: Vec<([f32; 3], f32)> = run
        .iter()
        .enumerate()
        .map(|(i, &[out, up, thick])| {
            let thick = if i == last && thick < 0.011 {
                TIP
            } else {
                thick
            };
            (
                [0.0, up * LARGER, out * LARGER],
                (thick * LARGER).max(THINNEST),
            )
        })
        .collect();
    let span = |axis: usize| {
        let of = run.iter().map(|station| station[axis]);
        of.clone().fold(f32::MIN, f32::max) - of.fold(f32::MAX, f32::min)
    };
    material.uv_scale = Fp(material.uv_scale.0 / LARGER);
    let mut kind = spine(&points, sides, rings, material);
    if let Some(common) = kind.common_mut() {
        common.uv_mapping = Some(if span(1) >= span(0) {
            UvMapping::PlanarZ
        } else {
            UvMapping::PlanarY
        });
    }
    prim_scaled(
        kind,
        [0.0; 3],
        quat_y(FRAC_PI_2 - turn),
        [wide / LARGER, 1.0 / LARGER, 1.0 / LARGER],
    )
}

/// An ellipsoid in `mesh` rings by segments.
pub(in crate::catalogue::items) fn lump(
    at: [f32; 3],
    half: [f32; 3],
    mesh: [u32; 2],
    material: SovereignMaterialSettings,
) -> Generator {
    prim(pad(half, [1.0, 1.0], mesh, material), at, id_quat())
}

/// A superellipsoid in `mesh` rings by segments, `square` its two exponents:
/// 1 is round, toward 0 a box.
pub(in crate::catalogue::items) fn pad(
    half: [f32; 3],
    [rise, plan]: [f32; 2],
    [rings, segments]: [u32; 2],
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    let mut kind = superellipsoid(half, rise, plan, material);
    if let GeneratorKind::Superellipsoid {
        latitudes,
        longitudes,
        ..
    } = &mut kind
    {
        (*latitudes, *longitudes) = (rings, segments);
    }
    kind
}

// ---------------------------------------------------------------------------
// Parts, authored where they stand: drawn, but not solid until [`firm`]
// ---------------------------------------------------------------------------

/// A plain box.
pub(in crate::catalogue::items) fn slab(
    size: [f32; 3],
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(cuboid_tapered(size, 0.0, coat.into()), at, id_quat())
}

/// A box whose upright edges are worn round, by `edge`.
pub(in crate::catalogue::items) fn worn(
    size: [f32; 3],
    edge: f32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let [x, y, z] = at;
    battered(size, [x, y - size[1] / 2.0, z], [0.0; 2], edge, coat)
}

/// A [`worn`] box standing on `sole` that leans in as it rises: its top is
/// narrower by the share `lean` on X and on Z.
pub(in crate::catalogue::items) fn battered(
    size: [f32; 3],
    sole: [f32; 3],
    lean: [f32; 2],
    edge: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let thinnest = size.into_iter().fold(f32::MAX, f32::min);
    let kind = GeneratorKind::Bevel {
        size: Fp3(size),
        bevel: Fp(edge.min(thinnest * 0.45)),
        bevel_segments: 2,
        common: PrimCommon {
            torture: TortureParams {
                taper: Fp2(lean),
                ..Default::default()
            },
            ..PrimCommon::with_material(coat.into())
        },
    };
    prim(kind, plus(sole, [0.0, size[1] / 2.0, 0.0]), id_quat())
}

/// A stone with worn corners.
pub(in crate::catalogue::items) fn block(
    size: [f32; 3],
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    cushion(size.map(|side| side / 2.0), [0.2; 2], [8, 16], at, coat)
}

/// A superellipsoid in `mesh` rings by segments, `square` its two exponents:
/// 1 is round, toward 0.2 a box.
pub(in crate::catalogue::items) fn cushion(
    half: [f32; 3],
    square: [f32; 2],
    mesh: [u32; 2],
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(pad(half, square, mesh, coat.into()), at, id_quat())
}

/// A round boss: an ellipsoid in `mesh` rings by segments.
pub(in crate::catalogue::items) fn boss(
    half: [f32; 3],
    mesh: [u32; 2],
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    cushion(half, [1.0; 2], mesh, at, coat)
}

/// An upright cylinder.
pub(in crate::catalogue::items) fn drum(
    radius: f32,
    height: f32,
    sides: u32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(
        cylinder_tapered(radius, height, sides, 0.0, coat.into()),
        at,
        id_quat(),
    )
}

/// A cone that points down: a tooth, a foot.
pub(in crate::catalogue::items) fn tooth(
    radius: f32,
    height: f32,
    sides: u32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(cone(radius, height, sides, coat.into()), at, quat_x(PI))
}

/// Turned as a pot is, its outline smooth: radius and height from the
/// bottom up on the outside, then down on the inside.
pub(in crate::catalogue::items) fn thrown(
    outline: &[(f32, f32)],
    sides: u32,
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(lathe(outline, sides, true, coat.into()), foot, id_quat())
}

/// Turned as a column drum is, every corner of its outline sharp.
pub(in crate::catalogue::items) fn cut_round(
    outline: &[(f32, f32)],
    sides: u32,
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    prim(lathe(outline, sides, false, coat.into()), foot, id_quat())
}

/// A disc that faces the front (-Z), its rim worn.
pub(in crate::catalogue::items) fn disc(
    radius: f32,
    thick: f32,
    sides: u32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let face = radius - 0.25 * thick;
    let outline = [
        (0.0, -0.5 * thick),
        (face, -0.5 * thick),
        (radius, -0.15 * thick),
        (radius, 0.15 * thick),
        (face, 0.5 * thick),
        (0.0, 0.5 * thick),
    ];
    tipped(cut_round(&outline, sides, at, coat), quat_x(-FRAC_PI_2))
}

/// A ring of `radius`, `thick` its cord's own radius, in `mesh` sides of the
/// cord by sides of the ring. It lies level; [`upright`] stands it up.
pub(in crate::catalogue::items) fn hoop(
    [radius, thick]: [f32; 2],
    mesh: [u32; 2],
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let mut kind = torus(thick, radius, coat.into());
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        [*minor_resolution, *major_resolution] = mesh;
    }
    prim(kind, at, id_quat())
}

/// A round limb through `stations` of x, y, z and thickness.
pub(in crate::catalogue::items) fn limb(
    stations: &[[f32; 4]],
    mesh: [u32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    vine(stations, mesh, coat.into())
}

/// `part` with its rotation set to `turn`.
pub(in crate::catalogue::items) fn tipped(mut part: Generator, turn: Fp4) -> Generator {
    part.transform.rotation = turn;
    part
}

/// The turn that stands a level [`hoop`] up to face the front.
pub(in crate::catalogue::items) fn upright() -> Fp4 {
    quat_x(FRAC_PI_2)
}

/// The turn that stands a level [`hoop`] up round a limb along X.
pub(in crate::catalogue::items) fn round_x() -> Fp4 {
    quat_mul(quat_y(FRAC_PI_2), upright())
}

/// A group of parts drawn round the origin, sized, turned and set down at
/// `to`. The parts stay beside one another: a parent's scale would stretch
/// what is nested in it.
pub(in crate::catalogue::items) fn carried(
    parts: Vec<Generator>,
    to: [f32; 3],
    turn: Fp4,
    size: f32,
) -> Vec<Generator> {
    parts
        .into_iter()
        .map(|mut part| {
            let t = &mut part.transform;
            let from = t.translation.0.map(|along| along * size);
            t.translation = Fp3(plus(to, turned(turn, from)));
            t.rotation = quat_mul(turn, t.rotation);
            t.scale = Fp3(t.scale.0.map(|side| side * size));
            part
        })
        .collect()
}
