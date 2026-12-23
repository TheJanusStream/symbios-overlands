//! Bone Arch Gateway - a family gate for the uncanny (#1796), stood by
//! alien organic and gothic horror worlds beside their own. Two great pale
//! thigh bones stand on dark flags under a third laid across their heads,
//! lashed with cord; a long horned skull watches from the lintel. Behind it a
//! ribcage arches over the way on a spine of winged vertebrae, and a cold
//! light hangs in the ribs in a cage of finger bones.
//!
//! `themes()` stays empty, as `civic_gateway`'s does: the gate reaches the
//! alien organic and gothic horror pools through `kindred_gates`.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::gothic_horror::coats::Coat;
use crate::catalogue::items::gothic_horror::tracery::Tracery;
use crate::catalogue::items::util::{
    attach, blob_box, blob_ellipsoid, blob_group, boss, carved, cushion, finish, firm, footing,
    glow, hoop, id_quat, jitter, lathe, limb, nest, prim, quat_mul, quat_x, quat_y, quat_z,
    textured, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, SovereignCobblestoneConfig, SovereignMaterialSettings,
    SovereignStuccoConfig, SovereignTextureConfig,
};

pub struct BoneArchGateway;

impl CatalogueEntry for BoneArchGateway {
    fn slug(&self) -> &'static str {
        "bone_arch_gateway"
    }
    fn name(&self) -> &'static str {
        "Bone Arch Gateway"
    }
    fn description(&self) -> &'static str {
        "Two great thigh bones carry a third under a long horned skull; behind it a ribcage arches over the way."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn footprint(&self) -> Footprint {
        super::gate_footprint()
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the upright bones stand, out from the way's middle (m).
const BONE_X: f32 = 1.65;
/// Top of the flagstones.
const FLAG_TOP: f32 = 0.3;
/// The lintel bone's axis height.
const LINTEL_Y: f32 = 4.12;
/// The spine's height along the top of the ribcage.
const SPINE_Y: f32 = 4.55;

/// Bone that has lain in the rain and been carved since: paler where it is
/// rubbed, brown in its pores.
fn bone(tone: f32) -> SovereignMaterialSettings {
    textured(
        0.7,
        0.0,
        1.1,
        SovereignTextureConfig::Stucco(SovereignStuccoConfig {
            color_base: Fp3([0.74, 0.68, 0.53].map(|c| c * tone)),
            color_shadow: Fp3([0.36, 0.29, 0.19].map(|c| c * tone)),
            scale: Fp64(5.0),
            normal_strength: Fp(2.2),
            ..Default::default()
        }),
    )
}

fn dark() -> SovereignMaterialSettings {
    finish([0.016, 0.014, 0.018], 0.9, 0.0)
}

fn cord() -> SovereignMaterialSettings {
    finish([0.17, 0.095, 0.055], 0.9, 0.0)
}

fn flags() -> SovereignMaterialSettings {
    textured(
        0.75,
        0.0,
        0.42,
        SovereignTextureConfig::Cobblestone(SovereignCobblestoneConfig {
            scale: Fp64(4.0),
            roundness: Fp64(0.55),
            color_stone: Fp3([0.25, 0.24, 0.205]),
            color_mud: Fp3([0.045, 0.060, 0.045]),
            ..Default::default()
        }),
    )
}

/// The light nobody lit.
fn witchlight(strength: f32) -> SovereignMaterialSettings {
    glow([0.14, 0.78, 0.50], strength)
}

fn build_tree() -> Generator {
    let flag_z = 0.8;
    let sole = firm(worn(
        [5.2, 0.80, 4.0],
        0.10,
        [0.0, FLAG_TOP - 0.40, flag_z],
        flags(),
    ));
    let mut parts = Vec::new();
    let mut small = Tracery::new();
    // The two uprights, carved with a band of rings, their feet lashed.
    for e in [-1.0_f32, 1.0] {
        let foot = [e * BONE_X, FLAG_TOP - 0.06, 0.0];
        parts.push(firm(tipped(
            prim(thigh_bone(3.72), foot, id_quat()),
            quat_y(e * 0.4),
        )));
        // The two knuckles its head ends in.
        for z in [-0.17, 0.17] {
            parts.push(boss(
                [0.25, 0.22, 0.22],
                [10, 16],
                [e * BONE_X, FLAG_TOP + 3.50, z],
                bone(1.0),
            ));
        }
        for i in 0..3 {
            let y = 1.62 + 0.13 * i as f32;
            parts.push(hoop(
                [0.200, 0.020],
                [6, 20],
                [e * BONE_X, y, 0.0],
                bone(0.62),
            ));
        }
        for i in 0..4 {
            let y = LINTEL_Y - 0.24 + 0.07 * i as f32;
            let wrap = hoop(
                [0.275, 0.030],
                [6, 18],
                [e * (BONE_X - 0.02), y, 0.0],
                cord(),
            );
            parts.push(tipped(
                wrap,
                quat_mul(quat_z(e * 0.32), quat_x(0.10 * jitter(i, 1))),
            ));
        }
        // What fell off, or was left, at its foot.
        parts.extend(small_skull([e * 2.16, FLAG_TOP - 0.01, -0.68], e * 0.45));
        parts.push(limb(
            &[
                [e * 1.95, FLAG_TOP - 0.02, -0.92, 0.035],
                [e * 2.10, FLAG_TOP + 0.10, -1.02, 0.040],
                [e * 2.32, FLAG_TOP + 0.09, -0.94, 0.036],
                [e * 2.46, FLAG_TOP - 0.02, -0.80, 0.025],
            ],
            [6, 4],
            bone(0.85),
        ));
    }
    // The third laid across their heads.
    let span = 4.5;
    parts.push(firm(prim(
        thigh_bone(span),
        [-span / 2.0, LINTEL_Y, 0.0],
        quat_z(-FRAC_PI_2),
    )));
    // Teeth and small bones on strings, outside the way.
    for (i, x) in [-2.12_f32, 2.10].into_iter().enumerate() {
        for k in 0..2 {
            let x = x + 0.12 * (k as f32 - 0.5);
            let drop = 0.62 + 0.24 * ((i + k) % 2) as f32;
            let mut string = Tracery::new();
            string.round(Coat::Wood, 0.010, [-0.18 - drop, -0.10], 0.0);
            small.join(string, [x, LINTEL_Y, 0.0], id_quat());
            let end = [x, LINTEL_Y - 0.14 - drop, 0.0];
            spike(&mut small, end, [x, end[1] - 0.20, 0.0], [0.042, 0.004]);
        }
    }
    parts.extend(great_skull([0.0, 4.42, -0.42], &mut small));
    parts.extend(ribcage(&mut small));
    parts.push(small.at([0.0, 0.0, 0.0]));
    // The walk-in zone between the bones, as thin a pane as a veil may be
    // (0.25 m) so its edges stay in their round shafts, bedded in the lintel
    // bone and the flags (#1006).
    let top = 4.0;
    let veil_h = top - FLAG_TOP + 0.04;
    parts.push(prim(
        GeneratorKind::Gateway {
            size: Fp3([3.08, veil_h, 0.25]),
        },
        [0.0, FLAG_TOP - 0.04 + veil_h * 0.5, 0.0],
        id_quat(),
    ));
    let mut gate = nest(sole, parts);
    attach(&mut gate, footing(5.1, 3.9, [0.0, flag_z], 3.5));
    gate
}

/// A splinter of bone from `a` to `b`, as thick (radii) as `r` says at each.
fn spike(small: &mut Tracery, a: [f32; 3], b: [f32; 3], r: [f32; 2]) {
    let [x, y, z] = [0, 1, 2].map(|i| b[i] - a[i]);
    let long = (x * x + y * y + z * z).sqrt();
    let mut one = Tracery::new();
    one.round(Coat::Bone, r[0], [0.0, long], 1.0 - r[1] / r[0]);
    let lean = quat_mul(quat_y(x.atan2(z)), quat_x((y / long).acos()));
    small.join(one, a, lean);
}

/// A thigh bone `len` metres long, turned about its own axis from a knobbed
/// head at its base to a knobbed head at its far end, both ends closed.
fn thigh_bone(len: f32) -> GeneratorKind {
    let profile: Vec<(f32, f32)> = [
        (0.0, 0.0),
        (0.19, 0.004),
        (0.30, 0.022),
        (0.325, 0.050),
        (0.285, 0.085),
        (0.220, 0.135),
        (0.182, 0.22),
        (0.166, 0.36),
        (0.160, 0.50),
        (0.186, 0.78),
        (0.226, 0.865),
        (0.290, 0.915),
        (0.325, 0.950),
        (0.300, 0.978),
        (0.19, 0.996),
        (0.0, 1.0),
    ]
    .map(|(r, h)| (r, h * len))
    .to_vec();
    lathe(&profile, 18, true, bone(1.0))
}

/// A clean skull no larger than a man's, its jaw on the ground at `at`.
fn small_skull(at: [f32; 3], turn: f32) -> Vec<Generator> {
    let mut lumps = vec![
        blob_ellipsoid([0.0, 0.19, 0.03], [0.120, 0.112, 0.148], 0.03),
        blob_ellipsoid([0.0, 0.145, -0.07], [0.098, 0.062, 0.070], 0.03),
        blob_box([0.0, 0.055, -0.090], [0.052, 0.060, 0.048], 0.03),
    ];
    for e in [-1.0, 1.0] {
        lumps.push(carved(blob_ellipsoid(
            [e * 0.048, 0.145, -0.142],
            [0.034, 0.032, 0.056],
            0.008,
        )));
    }
    vec![
        tipped(
            prim(blob_group(lumps, 26, bone(0.95)), at, id_quat()),
            quat_y(turn),
        ),
        tipped(
            cushion(
                [0.085, 0.035, 0.02],
                [0.7; 2],
                [6, 10],
                [
                    at[0] - 0.092 * turn.sin(),
                    at[1] + 0.145,
                    at[2] - 0.092 * turn.cos(),
                ],
                dark(),
            ),
            quat_y(turn),
        ),
    ]
}

/// The horned skull on the lintel, centred at `at`: a long muzzle, a row of
/// teeth, a cold spark deep in each socket, two ridged horns and two short.
fn great_skull(at: [f32; 3], small: &mut Tracery) -> Vec<Generator> {
    let [x, y, z] = at;
    let mut lumps = vec![
        blob_ellipsoid([0.0, 0.16, 0.10], [0.40, 0.30, 0.42], 0.10),
        blob_ellipsoid([0.0, 0.10, -0.28], [0.33, 0.21, 0.30], 0.10),
        blob_ellipsoid([0.0, -0.10, -0.62], [0.200, 0.150, 0.34], 0.10),
        blob_box([0.0, -0.17, -0.78], [0.135, 0.085, 0.20], 0.07),
        // Brows and cheekbones.
        blob_ellipsoid([-0.24, 0.22, -0.30], [0.13, 0.055, 0.17], 0.05),
        blob_ellipsoid([0.24, 0.22, -0.30], [0.13, 0.055, 0.17], 0.05),
        blob_ellipsoid([-0.27, -0.06, -0.26], [0.08, 0.07, 0.24], 0.05),
        blob_ellipsoid([0.27, -0.06, -0.26], [0.08, 0.07, 0.24], 0.05),
    ];
    for e in [-1.0, 1.0] {
        lumps.push(carved(blob_ellipsoid(
            [e * 0.215, 0.085, -0.46],
            [0.105, 0.090, 0.17],
            0.02,
        )));
        lumps.push(carved(blob_ellipsoid(
            [e * 0.062, -0.055, -0.955],
            [0.036, 0.055, 0.09],
            0.015,
        )));
    }
    let mut parts = vec![firm(prim(blob_group(lumps, 44, bone(1.05)), at, id_quat()))];
    for e in [-1.0, 1.0] {
        parts.push(boss(
            [0.085, 0.072, 0.05],
            [8, 12],
            [x + e * 0.205, y + 0.085, z - 0.325],
            dark(),
        ));
        parts.push(boss(
            [0.034, 0.034, 0.026],
            [8, 10],
            [x + e * 0.212, y + 0.082, z - 0.378],
            witchlight(1.8),
        ));
        // The great horn: back, out, and up to its tip.
        parts.push(limb(
            &[
                [x + e * 0.26, y + 0.26, z + 0.06, 0.150],
                [x + e * 0.52, y + 0.44, z + 0.14, 0.140],
                [x + e * 0.86, y + 0.52, z + 0.20, 0.120],
                [x + e * 1.18, y + 0.66, z + 0.14, 0.098],
                [x + e * 1.40, y + 0.94, z + 0.02, 0.074],
                [x + e * 1.44, y + 1.28, z - 0.08, 0.048],
                [x + e * 1.32, y + 1.58, z - 0.10, 0.014],
            ],
            [12, 4],
            bone(0.62),
        ));
        for (k, (dx, dy, dz, r)) in [
            (0.44, 0.395, 0.12, 0.146),
            (0.62, 0.465, 0.165, 0.137),
            (0.80, 0.505, 0.195, 0.126),
            (0.98, 0.560, 0.185, 0.114),
        ]
        .into_iter()
        .enumerate()
        {
            let ridge = hoop(
                [r, 0.018],
                [5, 14],
                [x + e * dx, y + dy, z + dz],
                bone(0.45),
            );
            let lean = [1.05, 1.28, 1.36, 1.15][k];
            parts.push(tipped(ridge, quat_mul(quat_y(-e * 0.2), quat_z(-e * lean))));
        }
        parts.push(limb(
            &[
                [x + e * 0.15, y + 0.36, z - 0.16, 0.055],
                [x + e * 0.21, y + 0.52, z - 0.24, 0.036],
                [x + e * 0.20, y + 0.66, z - 0.38, 0.011],
            ],
            [8, 3],
            bone(0.62),
        ));
        for i in 0..4 {
            let u = i as f32;
            let long = 0.13 - 0.018 * u + if i == 1 { 0.05 } else { 0.0 };
            let root = [
                x + e * (0.105 + 0.016 * u),
                y - 0.21 + 0.004 * u,
                z - 0.93 + 0.125 * u,
            ];
            let tip = [root[0], root[1] - long, root[2]];
            spike(small, root, tip, [0.026 - 0.002 * u, 0.004]);
        }
    }
    parts
}

/// The ribcage over the way: ten winged vertebrae, four pairs of ribs that
/// come down to the flags, and the light in its cage.
fn ribcage(small: &mut Tracery) -> Vec<Generator> {
    let mut parts = Vec::new();
    // The bodies in two rows of beads, and their wings in one motif.
    let pitch = 0.295;
    for half in [0.0, 5.0] {
        let beads: Vec<[f32; 4]> = (0..15)
            .map(|k| {
                let r = if k % 3 == 2 { 0.085 } else { 0.150 };
                let along = (k / 3) as f32 + [-0.26, 0.26, 0.5][k % 3];
                [0.0, SPINE_Y, 0.10 + pitch * (half + along), r]
            })
            .collect();
        parts.push(limb(&beads, [12, 2], bone(1.0)));
    }
    let mut wings = Tracery::new();
    spike(
        &mut wings,
        [0.0, 0.06, 0.0],
        [0.0, 0.25, 0.07],
        [0.060, 0.036],
    );
    spike(
        &mut wings,
        [0.0, 0.24, 0.066],
        [0.0, 0.41, 0.19],
        [0.036, 0.008],
    );
    for e in [-1.0, 1.0] {
        let bend = [e * 0.28, 0.07, 0.03];
        spike(&mut wings, [e * 0.08, 0.02, 0.0], bend, [0.050, 0.034]);
        spike(&mut wings, bend, [e * 0.40, 0.02, 0.08], [0.034, 0.010]);
    }
    let wings = small.motif(wings);
    for k in 0..10 {
        let z = 0.10 + pitch * k as f32;
        small.set(wings, [0.0, SPINE_Y, z], id_quat());
    }
    for (i, z) in [0.69_f32, 1.28, 1.87, 2.46].into_iter().enumerate() {
        let wide = 1.0 - 0.035 * i as f32;
        for e in [-1.0_f32, 1.0] {
            parts.push(limb(
                &[
                    [e * 0.10, SPINE_Y - 0.03, z, 0.075],
                    [e * 0.62 * wide, 4.62, z + 0.03, 0.088],
                    [e * 1.28 * wide, 4.22, z + 0.06, 0.094],
                    [e * 1.80 * wide, 3.35, z + 0.07, 0.094],
                    [e * 2.02 * wide, 2.35, z + 0.04, 0.088],
                    [e * 1.96 * wide, 1.35, z, 0.080],
                    [e * 1.74 * wide, 0.62, z - 0.05, 0.072],
                    [e * 1.62 * wide, FLAG_TOP - 0.05, z - 0.08, 0.055],
                ],
                [10, 4],
                bone(0.92),
            ));
        }
    }
    // The light: a glass drop in five finger bones, hung from the spine.
    let (z, y) = (1.575, 3.42);
    parts.push(limb(
        &[
            [0.0, SPINE_Y - 0.08, z, 0.016],
            [0.015, 4.12, z, 0.016],
            [0.0, y + 0.19, z, 0.016],
        ],
        [6, 2],
        cord(),
    ));
    let drop = [
        (0.0, -0.21),
        (0.09, -0.17),
        (0.145, -0.05),
        (0.125, 0.08),
        (0.055, 0.19),
        (0.0, 0.22),
    ];
    parts.push(lit(
        thrown(&drop, 14, [0.0, y, z], witchlight(1.7)),
        Lamp::Flame { over: 3.1 },
    ));
    for i in 0..5 {
        let (s, c) = (TAU * i as f32 / 5.0).sin_cos();
        let out = |r: f32, dy: f32, thick: f32| [r * s, y + dy, z + r * c, thick];
        parts.push(limb(
            &[
                out(0.02, 0.35, 0.026),
                out(0.13, 0.22, 0.018),
                out(0.19, 0.06, 0.024),
                out(0.19, -0.10, 0.017),
                out(0.10, -0.26, 0.022),
                out(0.02, -0.31, 0.012),
            ],
            [6, 3],
            bone(0.95),
        ));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_a_family_gate() {
        super::super::assert_family_gate(&BoneArchGateway);
    }
}
