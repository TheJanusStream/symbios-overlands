//! What the light ring gate and the holo pillar are made of (#1796): a dark
//! disc before a light, as a planet stands before its sun. They stand in
//! outposts, among monoliths and in neon streets, so they say nothing of
//! any of the three: black stone cut in blocks, light in the seams between
//! them, a star map inlaid in gold.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    drum, finish, glow, hoop, limb, plus, quat_mul, quat_x, quat_z, slab, tipped, upright,
};
use crate::pds::{Generator, SovereignMaterialSettings};

use super::coats::Coat;

/// The light behind the disc.
const AQUA: [f32; 3] = [0.06, 0.62, 0.80];

/// The black stone; neighbours differ by a shade.
pub(in crate::catalogue::items) fn stone(i: usize) -> SovereignMaterialSettings {
    let shade = [0.050, 0.066, 0.042][i % 3];
    finish([0.86 * shade, 0.96 * shade, 1.45 * shade], 0.62, 0.05)
}

/// The light in its seams.
pub(in crate::catalogue::items) fn light() -> SovereignMaterialSettings {
    glow(AQUA, 2.4)
}

/// The gold of the map and of what is thin.
pub(in crate::catalogue::items) fn gold() -> SovereignMaterialSettings {
    Coat::Gold.into()
}

/// A lamp that burns at every hour.
pub(in crate::catalogue::items) fn lamp() -> SovereignMaterialSettings {
    Coat::Lamp.into()
}

/// The ring round a disc: `n` blocks `wide` and `deep` round `middle`, the
/// light that stands in the gaps between them and along their inner edge,
/// and golden rays. Nothing is drawn below `floor`.
pub(in crate::catalogue::items) fn corona(
    middle: [f32; 3],
    r: f32,
    [wide, deep]: [f32; 2],
    n: usize,
    floor: f32,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    let at = |turn: f32, out: f32| plus(middle, [out * turn.cos(), out * turn.sin(), 0.0]);
    let out = r + wide / 2.0;
    for i in 0..n {
        let turn = TAU * i as f32 / n as f32;
        let place = at(turn, r);
        if place[1] + wide < floor {
            continue;
        }
        let more = 0.003 * (i % 3) as f32;
        let long = 2.0 * out * (TAU / n as f32 / 2.0).tan() - 0.055;
        parts.push(tipped(
            slab([wide + more, long, deep + more], place, stone(i)),
            quat_z(turn),
        ));
    }
    for z in [-1.0, 1.0] {
        parts.push(tipped(
            hoop(
                [r - wide / 2.0 - 0.02, 0.032],
                [6, 64],
                plus(middle, [0.0, 0.0, z * (deep / 2.0 - 0.02)]),
                light(),
            ),
            upright(),
        ));
    }
    parts.push(tipped(
        hoop([r + 0.12 * wide, 0.30 * deep], [8, 64], middle, light()),
        upright(),
    ));
    for i in 0..2 * n {
        let turn = TAU * (i as f32 + 0.5) / (2 * n) as f32;
        let long = wide * [0.78, 0.30, 0.52, 0.30][i % 4];
        let [a, b] = [at(turn, out - 0.02), at(turn, out + long)];
        if a[1] < floor + 0.30 {
            continue;
        }
        parts.push(limb(
            &[[a[0], a[1], a[2], 0.030], [b[0], b[1], b[2], 0.010]],
            [6, 2],
            gold(),
        ));
    }
    parts
}

/// A star map in gold on both faces of a stone round `middle`: its stars -
/// how far to the right, how high, how large - and which of them are
/// joined. `half` is how deep the stone is from its middle.
pub(in crate::catalogue::items) fn star_map(
    middle: [f32; 3],
    half: f32,
    stars: &[[f32; 3]],
    joined: &[[usize; 2]],
) -> Vec<Generator> {
    let mut parts = Vec::new();
    for face in [-1.0, 1.0] {
        let on = |[x, y, _]: [f32; 3], proud: f32| plus(middle, [-x, y, face * (half + proud)]);
        for star in stars {
            let turn = quat_mul(quat_z(0.4 * star[0]), quat_x(std::f32::consts::FRAC_PI_2));
            parts.push(tipped(
                drum(star[2], 0.034, 8, on(*star, 0.0), gold()),
                turn,
            ));
        }
        for &[a, b] in joined {
            let [a, b] = [on(stars[a], 0.004), on(stars[b], 0.004)];
            parts.push(limb(
                &[[a[0], a[1], a[2], 0.010], [b[0], b[1], b[2], 0.010]],
                [4, 2],
                gold(),
            ));
        }
    }
    parts
}
