//! What every type is trimmed with in the same way: doped cloth, the lines
//! and the figure of a tail, patches, the discs of her wheels, and a scarf
//! that has got loose.

use std::f32::consts::PI;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::spin::SpinTerm;
use crate::pds::texture::SovereignMaterialSettings;

use super::super::craftwork::air_loads::{Shell, blade_paint, steps};
use super::super::craftwork::{Coat, Grain, Work, along, stock};
use super::fit::Fit;
use super::foil::Foil;

/// `m` as doped cloth sewn over ribs: the seams run along the chord, `n` to
/// the metre.
pub(super) fn cloth(m: &SovereignMaterialSettings, n: f32) -> SovereignMaterialSettings {
    Grain::Cloth.over(m.clone(), n, 0.0)
}

/// How far round toward an edge paint goes.
pub(super) const EDGE: f32 = 0.97;

/// A gap or a hinge line: how wide, how thick, and how far off the skin.
pub(super) const SEAM: [f32; 2] = [0.007, 0.005];
pub(super) const SEAM_OFF: f32 = 0.0015;

/// Where a tail's drawings go, as drawn: the span stations of the foot and
/// the top of her fin, half the span of her stabiliser, and half the height
/// of her figure.
pub(super) struct Tail {
    pub(super) fin: [f32; 2],
    pub(super) stab: f32,
    pub(super) figure: f32,
}

/// What is on a tail: the hinge lines of her elevators and her rudder, wires
/// from the one to the other, and her figure on both faces of the fin.
pub(super) fn tail<C>(
    w: &mut Work,
    f: &Fit<'_, C>,
    [stab, fin]: [&Foil; 2],
    at: &Tail,
    [stab_ground, fin_ground]: [Coat; 2],
) {
    let y = |up: f32| at.fin[0] + (at.fin[1] - at.fin[0]) * up;
    for side in [1.0f32, -1.0] {
        let run = [
            [side * at.stab * 0.16, -0.30],
            [side * at.stab * 0.84, -0.30],
        ];
        stab.line(w, f.p.dark, run, 1.0, SEAM, (1, SEAM_OFF));
        fin.line(
            w,
            f.p.dark,
            [[y(0.10), -0.36], [y(0.84), -0.36]],
            side,
            SEAM,
            (3, SEAM_OFF),
        );
        fin.emblem(
            w,
            (f.out.mood, f.p.on(fin_ground), at.figure),
            [y(0.33), 0.24],
            side,
        );
        for t in [0.45f32, -0.10] {
            let a = fin.at([y(0.62), t], side, -0.004);
            let b = stab.at([side * at.stab * 0.62, t], 1.0, -0.004);
            w.bar(f.p.metal, a.to_array(), b.to_array(), 0.004);
        }
    }
    patches(w, f, stab, stab_ground, 0.115, &[(-at.stab * 0.54, 0.10)]);
}

/// What wear has had sewn over on a surface of the coat `ground`: a patch
/// `size` across (the prototype's) about each place `[s, t]`, as many as her
/// wear has brought her, in two cloths by turns and each sewn on a little
/// askew.
pub(super) fn patches<C>(
    w: &mut Work,
    f: &Fit<'_, C>,
    foil: &Foil,
    ground: Coat,
    size: f32,
    all: &[(f32, f32)],
) {
    let wide = size * f.k;
    let cloths = [stock::LIME.shade(0.80), f.p.second].map(|cloth| {
        let mut one = Work::new();
        let coat = cloth.clear_of(ground, f.p.dark.shade(2.0));
        // Half of it in her skin: over so little of a round, flat is near enough.
        one.block(coat, [wide, 0.007, wide * 0.9], [0.0, 0.0015, 0.0]);
        for e in [-1.0f32, 1.0] {
            let [x, z] = [wide, wide * 0.9].map(|v| e * v * 0.42);
            one.block(f.p.dark, [0.004, 0.004, wide * 0.76], [x, 0.0045, 0.0])
                .block(f.p.dark, [wide * 0.84, 0.004, 0.004], [0.0, 0.0045, z]);
        }
        one
    });
    for (i, &p) in all.iter().take(f.mended(all.len())).enumerate() {
        let askew = [0.06f32, -0.10, 0.12][i % 3];
        foil.stamp(w, &cloths[i % 2], p.into(), askew);
    }
}

/// A rod: from where, to where, and how thick.
pub(super) type Rod = ([f32; 3], [f32; 3], f32);

/// Struts, legs and wires, in one coat: what a drawing carries for less than a
/// node each. What is no thicker than a finger is square: nobody sees it, and
/// it has a third of the triangles.
pub(super) fn rods(w: &mut Work, coat: Coat, all: &[Rod]) {
    for &(a, b, r) in all {
        if r < 0.014 {
            w.bar(coat, a, b, 1.8 * r);
        } else {
            w.rod(coat, a, b, r, 0.0);
        }
    }
}

/// A line round both her flanks at the station `z`, from `up` to `up` in `n`
/// pieces a side: drawn on the port one, and turned about on the other. For
/// where she narrows slowly; a windscreen's hoop leans too far for it.
pub(super) fn hoop(
    w: &mut Work,
    shell: &Shell,
    coat: Coat,
    (z, [from, to], n): (f32, [f32; 2], usize),
    size: [f32; 2],
    off: f32,
) {
    let mut port = Work::new();
    shell.line(
        &mut port,
        coat,
        &steps([z, from], [z, to], n),
        1.0,
        size,
        off,
    );
    w.put(&port, Vec3::ZERO, Quat::IDENTITY).put(
        &port,
        Vec3::Z * 2.0 * z,
        Quat::from_rotation_y(PI),
    );
}

/// Hang on the hub of every main wheel the disc that turns with it, `r`
/// across half and `wide`: two rings of paint, a cap, and the hole one pumps
/// it up through, which is seen to turn.
pub(super) fn discs<C>(kids: &mut [Generator], f: &Fit<'_, C>, r: f32, wide: f32) {
    let mut w = Work::new();
    let across = along(Vec3::X);
    for (coat, r, wide) in [
        (f.p.second, r, wide * 0.80),
        (f.p.accent, r * 0.74, wide * 0.92),
        (f.p.second, r * 0.34, wide * 1.22),
    ] {
        w.drum(coat, [r, wide], [0.0; 3], across, 0.0);
    }
    for side in [1.0f32, -1.0] {
        w.drum(
            f.p.accent,
            [r * 0.15, 0.010],
            [side * wide * 0.40, r * 0.86, 0.0],
            across,
            0.0,
        );
    }
    let rolls = |g: &Generator| {
        g.spin
            .as_ref()
            .is_some_and(|s| matches!(s.terms[..], [SpinTerm::Roll { .. }]))
    };
    for hub in kids.iter_mut().filter(|g| rolls(g)) {
        hub.children.push(w.here());
    }
}

/// The bands and the brass on an airscrew's blades, which stand along `+Y`
/// and `-Y` from the hub it is drawn about: out to `tip`, `chord` wide and
/// `thick` there, pitched by `pitch` and `ahead` of the hub.
pub(super) fn blades<C>(
    f: &Fit<'_, C>,
    n: usize,
    [tip, chord, thick]: [f32; 3],
    (pitch, ahead): (f32, f32),
) -> Work {
    let mut w = Work::new();
    let paint = blade_paint([stock::LIME, f.p.accent], tip, chord, thick);
    // The paint lies along +X with its edge to +Z: stood up on its blade.
    let stand = Quat::from_rotation_z(PI / 2.0) * Quat::from_rotation_x(PI / 2.0);
    for i in 0..n {
        let turn = Quat::from_rotation_z(2.0 * PI * i as f32 / n as f32);
        let blade = Quat::from_rotation_y(pitch);
        w.put(&paint, Vec3::Z * ahead, turn * blade * stand);
    }
    w
}

/// A ribbon tied in a bow as large as a chair, its knot over the origin, its
/// ends aft.
pub(super) fn bow(ribbon: Coat, knot: Coat) -> Work {
    let mut w = Work::new();
    let up = Vec3::Y * 0.030;
    for e in [-1.0f32, 1.0] {
        let side = |x: f32, y: f32, z: f32| up + Vec3::new(e * x, y, z);
        for (p, q) in [
            (side(0.0, 0.0, 0.0), side(0.170, 0.095, 0.010)),
            (side(0.164, 0.098, 0.010), side(0.196, 0.030, 0.0)),
            (side(0.198, 0.036, 0.0), side(0.0, -0.006, 0.0)),
        ] {
            w.strip(ribbon, [p, q], [0.105, 0.010], Vec3::new(-e, 1.0, 0.0));
        }
        w.strip(
            ribbon,
            [up, side(0.150, -0.026, -0.200)],
            [0.075, 0.010],
            Vec3::Y,
        );
    }
    w.block(
        knot,
        [0.066, 0.062, 0.090],
        (up + Vec3::Y * 0.004).to_array(),
    );
    w
}
