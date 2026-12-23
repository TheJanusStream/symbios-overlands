//! What the site's props share (#972): one volcanic glass, one written sign
//! and the claws and cut blocks they are built from. The six props are one
//! family - the sign on the [`glyph_stone`](super::glyph_stone) comes back
//! under the [`floating_cube`](super::floating_cube) and on the
//! [`light_disc`](super::light_disc), and lies dark on the
//! [`glyph_rubble`](super::glyph_rubble).
//!
//! The texture alone carries the glass's colour, over a near-white base:
//! multiplied by a base of the same near-black it is flat black at a prop's
//! distance. So the glass shows its flow bands and its edges catch the light.
//! The larger pieces are cut from the same glass ([`cuts`](super::cuts)).

use bevy::math::{Quat, Vec3};
use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    cuboid_tapered, cylinder_tapered, id_quat, prim, quat_mul, quat_y, spine, tile,
    tiles_per_metre, torus, with_cut,
};
use crate::pds::{
    Fp, Fp2, Fp3, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings,
    SovereignObsidianConfig, SovereignTextureConfig,
};

/// A volcanic glass of its own `color`, its flow bands in `sheen`.
fn flow_glass(
    color: [f32; 3],
    sheen: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.92, 0.94, 1.0]),
        roughness: Fp(roughness),
        metallic: Fp(metallic),
        uv_scale: tiles_per_metre(tile::OBSIDIAN),
        texture: SovereignTextureConfig::Obsidian(SovereignObsidianConfig {
            color: Fp3(color),
            color_sheen: Fp3(sheen),
            gloss_roughness: Fp(roughness),
            metallic: Fp(metallic),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The polished glass: slabs, claws, blades.
pub(super) fn polished() -> SovereignMaterialSettings {
    flow_glass([0.026, 0.030, 0.062], [0.049, 0.062, 0.129], 0.13, 0.25)
}

/// The same glass honed rather than polished: plinths and stands.
pub(super) fn honed() -> SovereignMaterialSettings {
    flow_glass([0.05, 0.055, 0.095], [0.085, 0.102, 0.182], 0.34, 0.15)
}

/// The glass with its light long gone: dull, greyer, its bands dusted over.
pub(super) fn dead_glass() -> SovereignMaterialSettings {
    flow_glass([0.085, 0.088, 0.115], [0.13, 0.135, 0.165], 0.58, 0.05)
}

/// The colour of a small star, and so of the light it throws: bluer and
/// paler than the kit's glyph cyan, which turns yellow grass green.
pub(super) const STAR: [f32; 3] = [0.28, 0.60, 1.0];

/// A plain finish: dust, dead ink, the dark a sign is written on.
pub(super) fn plain(color: [f32; 3], roughness: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(roughness),
        ..Default::default()
    }
}

/// The still black pool a lit sign lies in.
pub(super) fn pool() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        metallic: Fp(0.4),
        ..plain([0.010, 0.011, 0.022], 0.08)
    }
}

/// A block whose four upright edges are cut (`segments` 1) or rounded.
pub(super) fn bevelled(
    size: [f32; 3],
    bevel: f32,
    segments: u32,
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    GeneratorKind::Bevel {
        size: Fp3(size),
        bevel: Fp(bevel),
        bevel_segments: segments,
        common: PrimCommon::with_material(material),
    }
}

/// `kind` drawn in toward its top by these shares of its width and depth,
/// and its top slid `lean` metres along X.
pub(super) fn drawn_in(mut kind: GeneratorKind, taper: [f32; 2], lean: f32) -> GeneratorKind {
    if let Some(t) = kind.torture_mut() {
        t.taper = Fp2(taper);
        t.shear = Fp2([lean, 0.0]);
    }
    kind
}

/// `parts`, authored round their own origin, turned by `turn` and set down
/// at `at`. The parts must be leaves: they come back a flat list, each
/// turned itself, so no turned parent carries an offset child.
pub(super) fn turned(parts: Vec<Generator>, turn: crate::pds::Fp4, at: [f32; 3]) -> Vec<Generator> {
    let q = Quat::from_array(turn.0);
    parts
        .into_iter()
        .map(|mut p| {
            debug_assert!(p.children.is_empty(), "only leaves are turned");
            let t = &mut p.transform;
            t.translation = Fp3((Vec3::from(at) + q * Vec3::from(t.translation.0)).to_array());
            t.rotation = quat_mul(turn, t.rotation);
            p
        })
        .collect()
}

/// A ring lying flat round `at`, `stroke` thick (at least the 1 cm the
/// sanitiser keeps), kept from turn `from` to turn `to`.
pub(super) fn ring(
    radius: f32,
    stroke: f32,
    [from, to]: [f32; 2],
    at: [f32; 3],
    material: SovereignMaterialSettings,
) -> Generator {
    let mut kind = torus(stroke.max(0.01), radius, material);
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        *minor_resolution = 6;
        // A step of at most 7.5 degrees, and 9 cm on the widest rings.
        let steps = (radius * TAU / 0.09).max(48.0) * (to - from);
        *major_resolution = (steps.ceil() as u32).clamp(8, 128);
    }
    if [from, to] != WHOLE {
        kind = with_cut(kind, [from, to], WHOLE, 0.0);
    }
    prim(kind, at, id_quat())
}

/// A ring's whole turn.
pub(super) const WHOLE: [f32; 2] = [0.0, 1.0];

/// The point `radius` out at `turn` round the Y axis, at height `y`.
pub(super) fn round(radius: f32, turn: f32, y: f32) -> [f32; 3] {
    let (sin, cos) = (turn * TAU).sin_cos();
    [radius * cos, y, radius * sin]
}

/// The site's one written sign, lying flat round the origin and facing up:
/// two broken rings round a whole one, joined by spokes and marked with
/// dots. `line` writes the outer rings, `heart` the inner one.
pub(super) fn sign(
    radius: f32,
    stroke: f32,
    line: SovereignMaterialSettings,
    heart: SovereignMaterialSettings,
) -> Vec<Generator> {
    const INNER: f32 = 0.74;
    const HEART: f32 = 0.40;
    let origin = [0.0; 3];
    let mut parts = Vec::new();
    for span in [[0.04, 0.60], [0.66, 0.97]] {
        parts.push(ring(radius, stroke, span, origin, line.clone()));
    }
    for span in [[0.30, 0.86], [0.92, 1.0]] {
        parts.push(ring(
            radius * INNER,
            stroke * 0.8,
            span,
            origin,
            line.clone(),
        ));
    }
    parts.push(ring(
        radius * HEART,
        stroke * 1.1,
        WHOLE,
        origin,
        heart.clone(),
    ));
    // Dots in the rings' gaps, and one at the heart.
    for (out, turn, size, material) in [
        (1.0, 0.63, 2.6, &heart),
        (1.0, 0.005, 2.6, &heart),
        (INNER, 0.18, 3.2, &line),
        (INNER, 0.245, 2.0, &line),
        (0.0, 0.0, 4.0, &heart),
    ] {
        parts.push(prim(
            cylinder_tapered(stroke * size, 0.02, 12, 0.0, material.clone()),
            round(radius * out, turn, 0.0),
            id_quat(),
        ));
    }
    for (from, to, turn) in [
        (INNER, 1.0, 0.12),
        (HEART, INNER, 0.36),
        (HEART, INNER, 0.58),
        (INNER, 1.16, 0.80),
        (HEART, 0.62, 0.02),
    ] {
        let wide = (stroke * 1.7).max(0.01);
        parts.push(prim(
            cuboid_tapered([radius * (to - from), wide, wide], 0.0, line.clone()),
            round(radius * (from + to) * 0.5, turn, 0.0),
            quat_y(-turn * TAU),
        ));
    }
    parts
}

/// A claw standing at `turn` round the Y axis: `stations` are how far out,
/// how high and how thick it is, from its foot to its tip.
pub(super) fn claw(
    turn: f32,
    stations: &[(f32, f32, f32)],
    sides: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let points: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&(out, y, thick)| (round(out, turn, y), thick))
        .collect();
    prim(spine(&points, sides, 6, material), [0.0; 3], id_quat())
}

/// The pool a flat sign lies in stands high enough over the prop's own
/// ground to show on any slope. A seeded prop is set at most the
/// settlement's sink below the highest ground under it (#2034), so ground
/// can cover a pad lower than that on its uphill side.
#[cfg(test)]
pub(super) fn assert_no_slope_covers_the_pool(tree: &Generator, slug: &str) {
    use crate::catalogue::items::util::placed;
    use crate::seeded_defaults::room::settlement::MEMBER_SINK;
    let top = placed(tree)
        .iter()
        .filter(|p| p.node.kind.material() == Some(&pool()))
        .filter_map(|p| p.drawn.as_ref())
        .map(|b| b.max.y)
        .fold(f32::MIN, f32::max);
    assert!(
        top > MEMBER_SINK + 0.01,
        "{slug}: its pool stands {top} m up, where a slope can cover it"
    );
}
