//! What was in the prizes' holds (#972): barrels, chests, crates, bales,
//! bottles, and the island's fruit.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::util::{
    blob_ellipsoid, blob_group, carried, cushion, cut_round, cylinder_tapered, drum, firm, id_quat,
    jitter, limb, prim, quat_mul, quat_x, quat_y, quat_z, slab, thrown, tipped, with_cut, worn,
};
use crate::pds::{Fp4, Generator};

use super::coats::{Coat, Hue, OAK, YELLOW};
use super::rig::{knob, ring, rod, stamped, turned_up};

/// A cask `r` thick at its bulge and `h` long, standing on `at`: staves
/// under four hoops. The first part is its body, solid.
pub(in crate::catalogue::items) fn cask(
    at: [f32; 3],
    [r, h]: [f32; 2],
    hue: Hue,
    hoops: Coat,
) -> Vec<Generator> {
    let line = [
        (0.0, 0.035 * h),
        (0.70 * r, 0.03 * h),
        (0.76 * r, 0.0),
        (0.80 * r, 0.0),
        (0.93 * r, 0.22 * h),
        (r, 0.5 * h),
        (0.93 * r, 0.78 * h),
        (0.80 * r, h),
        (0.76 * r, h),
        (0.70 * r, 0.97 * h),
        (0.0, 0.965 * h),
    ];
    // Staves about eleven to the round.
    let mut parts = vec![firm(cut_round(&line, 18, at, Coat::Upright(hue, 0.55 * r)))];
    let strap = |(up, wide): (f32, f32)| {
        let place = [0.0, up * h, 0.0];
        drum((wide + 0.035) * r, 0.075 * h, 18, place, hoops)
    };
    let bands = [(0.09, 0.845), (0.30, 0.965), (0.70, 0.965), (0.91, 0.845)];
    parts.extend(stamped(bands.map(strap).to_vec(), at, id_quat()));
    parts
}

/// A cask of plain staves nobody walks into, for `bind`: one among many,
/// or one far off.
pub(in crate::catalogue::items) fn keg(
    at: [f32; 3],
    [r, h]: [f32; 2],
    hue: Hue,
    hoops: Coat,
) -> Vec<Generator> {
    let line = [
        (0.80, 0.0),
        (0.95, 0.25),
        (1.0, 0.5),
        (0.95, 0.75),
        (0.80, 1.0),
    ];
    let line = line.map(|(a, b)| (a * r, b * h));
    let mut parts = turned_up([0.0; 3], &line, Coat::Plain(hue));
    parts.push(drum(0.70 * r, 1.01 * h, 14, [0.0, h / 2.0, 0.0], OAK));
    for (up, wide) in [(0.09, 0.90), (0.30, 1.0), (0.70, 1.0), (0.91, 0.90)] {
        parts.push(drum(
            (wide + 0.03) * r,
            0.075 * h,
            18,
            [0.0, up * h, 0.0],
            hoops,
        ));
    }
    stamped(parts, at, id_quat())
}

/// A crate with a frame of battens, a cross on its faces; plain bits but for
/// its body.
pub(in crate::catalogue::items) fn crate_box(
    at: [f32; 3],
    size: [f32; 3],
    yaw: f32,
    hue: Hue,
) -> Vec<Generator> {
    let [w, h, d] = size;
    let t = 0.07 * h.min(w);
    let trim = Coat::Plain(Hue::Sun);
    let mut parts = Vec::new();
    let body = firm(slab(
        [w - 0.02, h - 0.01, d - 0.02],
        [0.0, h / 2.0, 0.0],
        Coat::Lying(hue, h / 4.0),
    ));
    for e in [-1.0, 1.0] {
        for y in [t * 0.9, h - t * 0.9] {
            parts.push(slab(
                [w + 0.03, 2.0 * t, 0.05],
                [0.0, y, e * (d / 2.0 - 0.005)],
                trim,
            ));
            parts.push(slab(
                [0.05, 2.0 * t - 0.008, d + 0.02],
                [e * (w / 2.0 - 0.006), y, 0.0],
                trim,
            ));
        }
        let long = (w * 0.86).hypot(h * 0.62);
        let turn = quat_z(e * (h * 0.62).atan2(w * 0.86));
        parts.push(tipped(
            slab([long, 1.6 * t, 0.035], [0.0, h / 2.0, e * (d / 2.0)], trim),
            turn,
        ));
    }
    let mut parts = stamped(parts, at, quat_y(yaw));
    parts.extend(carried(vec![body], at, quat_y(yaw), 1.0));
    parts
}

/// A sea chest with its lid thrown back on a heap of gold.
pub(in crate::catalogue::items) fn chest(at: [f32; 3], yaw: f32, size: f32) -> Vec<Generator> {
    let mut parts = strongbox([0.0; 3], 0.0, 1.0);
    for i in 0..9 {
        let turn = TAU * jitter(i, 5);
        parts.push(prim(
            cylinder_tapered(0.035, 0.014, 10, 0.0, Coat::Gold.into()),
            [
                0.62 * jitter(i, 1),
                0.012 + 0.002 * i as f32,
                -0.42 - 0.20 * jitter(i, 2).abs(),
            ],
            quat_mul(quat_y(turn), quat_x(0.12)),
        ));
    }
    carried(parts, at, quat_y(yaw), size)
}

/// The same chest with none of its coins on the ground.
pub(in crate::catalogue::items) fn strongbox(at: [f32; 3], yaw: f32, size: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [0.92, 0.42, 0.54],
            0.03,
            [0.0, 0.21, 0.0],
            Coat::Lying(Hue::Oak, 0.12),
        )),
        prim(
            blob_group(
                vec![
                    blob_ellipsoid([0.0, 0.0, 0.0], [0.40, 0.09, 0.22], 0.05),
                    blob_ellipsoid([-0.14, 0.07, 0.02], [0.20, 0.09, 0.15], 0.05),
                    blob_ellipsoid([0.16, 0.05, -0.02], [0.16, 0.08, 0.13], 0.05),
                ],
                20,
                Coat::Gold.into(),
            ),
            [0.0, 0.42, 0.0],
            id_quat(),
        ),
        // The lid, half a drum, leaning back.
        prim(
            with_cut(
                cylinder_tapered(0.275, 0.92, 18, 0.0, Coat::Upright(Hue::Oak, 0.12).into()),
                [0.0, 0.5],
                [0.0, 1.0],
                0.0,
            ),
            [0.0, 0.62, 0.36],
            quat_mul(quat_x(1.15), quat_z(FRAC_PI_2)),
        ),
    ];
    for x in [-0.33, 0.0, 0.33] {
        parts.push(slab([0.07, 0.40, 0.57], [x, 0.21, 0.0], Coat::Brass));
    }
    parts.push(slab([0.96, 0.05, 0.58], [0.0, 0.405, 0.0], Coat::Brass));
    parts.push(slab([0.14, 0.14, 0.05], [0.0, 0.33, -0.30], Coat::Brass));
    carried(parts, at, quat_y(yaw), size)
}

/// A bale sewn in canvas and roped both ways, standing on `at`.
pub(in crate::catalogue::items) fn bale(
    at: [f32; 3],
    [w, h, d]: [f32; 3],
    coat: Coat,
) -> Vec<Generator> {
    let mid = [at[0], at[1] + h / 2.0, at[2]];
    let mut parts = vec![cushion(
        [w / 2.0, h / 2.0, d / 2.0],
        [0.42, 0.42],
        [10, 18],
        mid,
        coat,
    )];
    for u in [-0.45, 0.45] {
        parts.push(slab(
            [0.05, h * 1.01, d * 1.01],
            [mid[0] + u * w / 2.0, mid[1], mid[2]],
            Coat::Rope,
        ));
    }
    parts.push(slab([w * 1.01, h * 1.015, 0.05], mid, Coat::Rope));
    parts
}

/// A sack leaning a little, tied at its neck.
pub(in crate::catalogue::items) fn sack(at: [f32; 3], size: f32, coat: Coat) -> Vec<Generator> {
    let line = [
        (0.0, 0.0),
        (0.20, 0.0),
        (0.27, 0.10),
        (0.27, 0.28),
        (0.19, 0.44),
        (0.075, 0.52),
        (0.12, 0.60),
        (0.0, 0.58),
    ];
    let line = line.map(|(r, y)| (r * size, y * size));
    vec![
        thrown(&line, 14, at, coat),
        ring(
            [at[0], at[1] + 0.52 * size, at[2]],
            0.107 * size,
            0.044 * size,
            Coat::Rope,
        ),
    ]
}

/// A bottle of rum, `h` high, plain steps for `bind`.
pub(in crate::catalogue::items) fn bottle(at: [f32; 3], h: f32, coat: Coat) -> Vec<Generator> {
    let line = [(0.17, 0.0), (0.18, 0.50), (0.065, 0.68), (0.055, 0.97)];
    let line = line.map(|(r, y)| (r * h, y * h));
    stamped(turned_up([0.0; 3], &line, coat), at, id_quat())
}

/// A basket heaped with oranges and limes.
pub(in crate::catalogue::items) fn fruit(at: [f32; 3], r: f32) -> Vec<Generator> {
    let line = [
        (0.0, 0.0),
        (0.72, 0.0),
        (0.90, 0.35),
        (1.0, 0.72),
        (0.94, 0.72),
        (0.84, 0.50),
        (0.0, 0.46),
    ];
    let line = line.map(|(a, b)| (a * r, b * r));
    let mut parts = vec![
        thrown(&line, 16, at, Coat::Palm),
        ring(
            [at[0], at[1] + 0.72 * r, at[2]],
            1.05 * r,
            0.15 * r,
            Coat::Rope,
        ),
    ];
    for i in 0..9 {
        let turn = i as f32 * 2.4;
        let out = r * 0.22 * (i as f32).sqrt();
        let coat = [YELLOW, Coat::Plain(Hue::Yellow), Coat::LightLeaf][i % 3];
        parts.extend(knob(
            [
                at[0] + out * turn.cos(),
                at[1] + r * (0.92 - 0.05 * i as f32 * 0.5),
                at[2] + out * turn.sin(),
            ],
            0.235 * r,
            coat,
        ));
    }
    parts
}

/// A coconut palm: a trunk that leans out and up through `lean`, and a crown
/// of ragged fronds. Not solid but for its foot.
pub(in crate::catalogue::items) fn palm(at: [f32; 3], high: f32, lean: [f32; 2]) -> Vec<Generator> {
    let [lx, lz] = lean;
    let bend = |t: f32| {
        let u = t.powf(1.6);
        [at[0] + lx * u, at[1] + high * t, at[2] + lz * u]
    };
    let trunk: Vec<[f32; 4]> = (0..=6)
        .map(|i| {
            let t = i as f32 / 6.0;
            let [x, y, z] = bend(t);
            let thick = if i == 0 { 0.26 } else { 0.165 - 0.055 * t };
            [x, y - 0.05, z, thick]
        })
        .collect();
    let mut parts = vec![limb(&trunk, [10, 3], Coat::Lying(Hue::Grey, 0.14))];
    let crown = bend(1.0);
    let reach = if high < 5.0 { 1.75 } else { 2.25 };
    // Two fronds, each set down several times: none hangs or turns quite as
    // its twins do.
    for i in 0..9 {
        let turn = TAU * i as f32 / 9.0 + 0.22 * jitter(i, 3);
        let kind = i % 2;
        let long = reach * [1.08, 0.94][kind];
        let lift = [0.58, 0.32][kind];
        parts.extend(stamped(
            frond(long, lift, kind == 0),
            crown,
            quat_mul(quat_y(-turn), quat_z(0.20 * jitter(i, 8))),
        ));
    }
    for i in 0..4 {
        let (s, c) = (TAU * i as f32 / 4.0 + 0.4).sin_cos();
        parts.extend(knob(
            [crown[0] + 0.17 * c, crown[1] - 0.16, crown[2] + 0.17 * s],
            0.13,
            OAK,
        ));
    }
    parts
}

/// One frond out along +X from the origin: a rib that rises and falls over,
/// ragged leaflets to either side of it, longest a third of the way out.
fn frond(long: f32, lift: f32, light: bool) -> Vec<Generator> {
    const LEAVES: usize = 6;
    let rib = |t: f32| {
        Vec3::new(
            long * t * (1.0 - 0.10 * t),
            long * (lift * t - 0.95 * t * t),
            0.0,
        )
    };
    let coats = if light {
        [Coat::LightLeaf, Coat::Leaf]
    } else {
        [Coat::Leaf, Coat::LightLeaf]
    };
    let mut parts: Vec<Generator> = [(0.0, 0.45, 0.035), (0.45, 0.70, 0.027), (0.70, 0.93, 0.020)]
        .into_iter()
        .map(|(a, b, thick)| rod(rib(a).to_array(), rib(b).to_array(), thick, coats[0]))
        .collect();
    for i in 0..LEAVES {
        let t = 0.14 + 0.78 * i as f32 / (LEAVES - 1) as f32;
        let on = rib(t);
        let ahead = (rib(t + 0.05) - rib(t - 0.05)).normalize();
        let reach = long * (0.12 + 0.27 * (PI * (0.12 + 0.86 * t)).sin());
        for e in [-1.0, 1.0] {
            // Out to the side, onward, and hanging.
            let out = (Vec3::new(0.0, -0.42 - 0.12 * jitter(i, 71), e) + ahead * 0.75).normalize();
            let flat = out.cross(ahead).normalize();
            let turn = Quat::from_mat3(&Mat3::from_cols(out, flat, out.cross(flat)));
            let mut leaf = slab(
                [reach, 0.012, 0.150 * long * (1.0 - 0.35 * t)],
                (on + out * reach * 0.48).to_array(),
                coats[(i + (e > 0.0) as usize) % 2],
            );
            leaf.transform.rotation = Fp4(turn.to_array());
            parts.push(leaf);
        }
    }
    parts
}
