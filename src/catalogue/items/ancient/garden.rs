//! What stands about in the painted town (#972): cypresses and laurels in
//! terracotta pots, amphorae, doves, poppies, garlands and wreaths, and the
//! bronze tripods its fires burn in.
//!
//! Like all the kit's parts these face the front (-Z), and none is solid
//! until [`firm`] makes it so.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    aim_y, blade, blob_cone, blob_ellipsoid, blob_group, boss, carried, firm, hoop, id_quat,
    jitter, limb, planted, plus, prim, quat_mul, quat_x, quat_y, quat_z, round, thrown, tipped,
    tooth, turned, turns, upright,
};
use crate::pds::{Fp4, Generator, SovereignMaterialSettings};

use super::coats::Coat;
use super::relief::Relief;

// ---------------------------------------------------------------------------
// Plants
// ---------------------------------------------------------------------------

/// A terracotta pot of `radius` at its lip, a painted band round it, its
/// earth at [`pot_top`].
pub(super) fn pot(radius: f32, foot: [f32; 3], band: Coat) -> Vec<Generator> {
    let outline = [
        (0.0, 0.0),
        (0.60, 0.0),
        (0.78, 0.48),
        (0.88, 1.10),
        (1.00, 1.22),
        (1.02, 1.36),
        (0.90, 1.38),
        (0.82, 1.18),
    ]
    .map(|(r, y)| (r * radius, y * radius));
    vec![
        firm(thrown(&outline, 20, foot, Coat::Clay)),
        // A painted band round it, and the soil.
        Relief::new(radius)
            .tube(band, [0.0, 0.74, 0.0], [0.0, 0.86, 0.0], [0.875, 0.895])
            .tube(Coat::Bark, [0.0, 1.10, 0.0], [0.0, 1.25, 0.0], [0.86, 0.90])
            .at(foot, id_quat()),
    ]
}

/// How high the earth lies in a [`pot`].
pub(super) fn pot_top(radius: f32) -> f32 {
    1.24 * radius
}

/// A cypress, `height` high on its foot: a slim body running out in a tip,
/// and flames of leaves that hug it, none like the next, all of one skin.
pub(super) fn cypress(foot: [f32; 3], height: f32, salt: usize) -> Vec<Generator> {
    let r = height * 0.115;
    let h = height;
    let lean = [jitter(salt, 1), jitter(salt, 2)].map(|v| v * 0.02 * h);
    let blend = 0.10 * r;
    let mut lumps = vec![
        blob_ellipsoid([0.0, -0.10 * h, 0.0], [0.86 * r, 0.36 * h, 0.86 * r], blend),
        blob_cone(
            [lean[0], 0.24 * h, lean[1]],
            0.62 * r,
            0.26 * h,
            0.03 * r,
            1.5 * blend,
        ),
    ];
    for (i, turn) in turns(6) {
        let turn = 2.4 * i as f32 + 0.2 * turn + 0.4 * jitter(i, salt);
        let up = [-0.22, -0.04, 0.13][i % 3] + 0.03 * jitter(i, salt + 3);
        let wide = [0.46, 0.42, 0.32][i % 3] * r;
        let long = (0.20 + 0.03 * jitter(i, salt + 4)) * h;
        let mut flame = blob_ellipsoid(
            round(turn, (0.62 - 0.9 * up.max(0.0)) * r, up * h),
            [wide, long, wide],
            blend,
        );
        // Its tip leans in to the body.
        flame.rotation = quat_mul(quat_y(-turn), quat_z(0.06));
        lumps.push(flame);
    }
    let [x, y, z] = foot;
    vec![
        prim(
            blob_group(lumps, 44, Coat::Cypress.into()),
            plus(foot, [0.0, 0.5 * h, 0.0]),
            id_quat(),
        ),
        limb(
            &[
                [x, y - 0.05, z, r * 0.26],
                [x, y + 0.12 * height, z, r * 0.22],
            ],
            [8, 2],
            Coat::Bark,
        ),
    ]
}

/// A cypress in its pot.
pub(super) fn potted_cypress(
    foot: [f32; 3],
    radius: f32,
    height: f32,
    salt: usize,
) -> Vec<Generator> {
    let band = [Coat::Blue, Coat::Cream][salt % 2];
    let mut parts = pot(radius, foot, band);
    let top = plus(foot, [0.0, pot_top(radius), 0.0]);
    parts.extend(cypress(top, height, salt));
    parts
}

/// A clipped laurel: a round head on a bare stem, `height` from its foot to
/// its crown.
pub(super) fn laurel(foot: [f32; 3], height: f32, crown: f32, salt: usize) -> Vec<Generator> {
    let middle = plus(foot, [0.0, height - crown, 0.0]);
    let mut lumps = vec![blob_ellipsoid([0.0; 3], [crown * 0.84; 3], 0.06)];
    for (i, turn) in turns(6) {
        let up = [0.42, -0.10, -0.50][i % 3] + 0.12 * jitter(i, salt);
        let at = round(
            2.4 * i as f32 + 0.2 * turn,
            crown * (0.60 - 0.2 * up.abs()),
            crown * up,
        );
        lumps.push(blob_ellipsoid(at, [crown * 0.44; 3], 0.05));
    }
    lumps.push(blob_ellipsoid(
        [0.0, crown * 0.62, 0.0],
        [crown * 0.40; 3],
        0.05,
    ));
    let [x, y, z] = foot;
    vec![
        prim(
            blob_group(lumps, 22, Coat::Laurel.into()),
            middle,
            id_quat(),
        ),
        limb(
            &[
                [x, y - 0.04, z, 0.045 * height.sqrt()],
                [x, y + height - crown, z, 0.034 * height.sqrt()],
            ],
            [8, 2],
            Coat::Bark,
        ),
    ]
}

/// A tuft of poppies round `foot`, `n` blooms, up to `tall` high, turned by
/// its `salt`: tufts alike in the rest are one rule in the record.
pub(super) fn poppies(foot: [f32; 3], n: usize, tall: f32, salt: usize) -> Generator {
    let mut tuft = Relief::new(1.0);
    for i in 0..n {
        let turn = i as f32 * 2.4 + jitter(i, 1);
        let out = 0.09 * tall.sqrt() * (i as f32 + 0.6).sqrt() * 1.5;
        let up = tall * (0.78 + 0.22 * jitter(i, 2));
        let base = round(turn, out * 0.55, -0.03);
        let top = round(turn, out, up);
        let nod = quat_mul(quat_y(-turn), quat_z(-0.55));
        let flat = quat_mul(nod, quat_x(FRAC_PI_2));
        tuft = tuft
            .tube(Coat::Laurel, base, top, [0.009, 0.007])
            .leaf(
                Coat::Red,
                plus(top, [0.0, 0.012, 0.0]),
                [0.062, 0.012, 0.062],
                flat,
            )
            .leaf(
                Coat::Red,
                plus(top, [0.0, 0.030, 0.0]),
                [0.040, 0.014, 0.044],
                flat,
            )
            .leaf(
                Coat::Black,
                plus(top, [0.0, 0.042, 0.0]),
                [0.015, 0.010, 0.015],
                flat,
            );
        if i % 2 == 0 {
            // A leaf from the stem's foot, leaning out.
            let lean = quat_mul(quat_y(-turn), quat_z(-0.5));
            let half = up * 0.30;
            let middle = plus(base, turned(lean, [0.0, half * 0.92, 0.0]));
            tuft = tuft.leaf(Coat::Laurel, middle, [0.022, 0.006, half], lean);
        }
    }
    tuft.at(foot, quat_y(salt as f32 * 1.3))
}

/// Ivy down a wall that faces the front: a stem through `stations`, and
/// leaves along it.
pub(super) fn ivy(stations: &[[f32; 3]], leaves: usize, salt: usize) -> Vec<Generator> {
    let stem: Vec<[f32; 4]> = stations
        .iter()
        .map(|&[x, y, z]| [x, y, z - 0.01, 0.014])
        .collect();
    let home = stations[0];
    let mut leaf = Relief::new(1.0);
    let spans = stations.len() - 1;
    for i in 0..leaves {
        let along = (i as f32 + 0.5) / leaves as f32 * spans as f32;
        let k = (along as usize).min(spans - 1);
        let t = along - k as f32;
        let at = [0, 1, 2].map(|c| stations[k][c] + (stations[k + 1][c] - stations[k][c]) * t);
        let off = [0.13 * jitter(i, salt), 0.09 * jitter(i, salt + 1), -0.025];
        // Six cuts of leaf, two of them dark.
        let cut = i % 6;
        let size = 0.075 + 0.025 * jitter(cut, 2);
        leaf = leaf.leaf(
            [Coat::Laurel, Coat::Cypress][cut % 2],
            [0, 1, 2].map(|c| at[c] - home[c] + off[c]),
            [size * 0.85, 0.012, size],
            quat_mul(quat_z(1.4 * jitter(cut, 3)), quat_x(0.35 * jitter(cut, 4))),
        );
    }
    vec![limb(&stem, [6, 3], Coat::Bark), leaf.at(home, id_quat())]
}

/// A swag of laurel from `a` to `b`, hanging `sag` in the middle, tied with
/// red at its ends.
pub(super) fn garland(a: [f32; 3], b: [f32; 3], sag: f32, thick: f32) -> Vec<Generator> {
    let at = |t: f32| {
        let line = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        plus(line, [0.0, -4.0 * sag * t * (1.0 - t), 0.0])
    };
    let from_a = |t: f32| [0, 1, 2].map(|k| at(t)[k] - a[k]);
    let girth = |t: f32| thick * (0.50 + 1.7 * t * (1.0 - t));
    let mut trim = Relief::new(1.0);
    // Its body, and leaves that stand off it, up and down by turns.
    for i in 0..8 {
        let [t, u] = [i, i + 1].map(|i| i as f32 / 8.0);
        let [p, q] = [from_a(t), from_a(u)];
        trim = trim.tube(Coat::Laurel, p, q, [girth(t), girth(u)]);
        let run = [0, 1, 2].map(|k| q[k] - p[k]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let e = [-1.0, 1.0][i % 2];
        trim = trim.leaf(
            [Coat::Cypress, Coat::Laurel][i / 2 % 2],
            plus(
                [0, 1, 2].map(|k| (p[k] + q[k]) / 2.0),
                [0.0, e * girth(t) * 0.55, -girth(t) * 0.55],
            ),
            [thick * 0.42, thick * 0.12, thick * 1.05],
            quat_mul(aim_y(run.map(|v| v / long)), quat_z(e * 0.55)),
        );
    }
    for i in 0..7 {
        let t = 0.14 + 0.12 * i as f32;
        let coat = [Coat::Gold, Coat::Red, Coat::Cream][i % 3];
        let to = from_a(t);
        let size = thick * 0.42;
        trim = trim.oval(
            coat,
            plus(to, [0.0, thick * 0.3 * jitter(i, 7), -thick * 0.92]),
            [size, size],
            thick * 0.5,
            0.0,
        );
    }
    for (end, e) in [(a, -1.0), (b, 1.0)] {
        let to = [0, 1, 2].map(|k| end[k] - a[k]);
        trim = trim
            .oval(
                Coat::Red,
                plus(to, [0.0, 0.0, -0.02 + 0.006 * e]),
                [thick * (1.1 + 0.05 * e); 2],
                thick * 1.6,
                0.0,
            )
            .tube(
                Coat::Red,
                plus(to, [0.0, 0.0, 0.012 * e]),
                plus(to, [e * thick * 1.2, -sag - thick * 3.0, 0.0]),
                [thick * 0.42, thick * 0.55],
            );
    }
    vec![trim.at(a, id_quat())]
}

/// A wreath of laurel facing the front, gold leaves on it.
pub(super) fn wreath(at: [f32; 3], radius: f32, turn: Fp4) -> Vec<Generator> {
    let mut leaves = Relief::new(radius);
    for (i, a) in turns(16) {
        let (sin, cos) = a.sin_cos();
        // The leaves climb both sides from the foot to the crown.
        let lean = if sin >= 0.0 { a + 2.2 } else { a - 2.2 };
        leaves = leaves.oval(
            [Coat::Gold, Coat::Laurel][i % 2],
            [0.98 * sin, 0.98 * cos, -0.12],
            [0.085, 0.23],
            0.14,
            lean,
        );
    }
    leaves = leaves
        .oval(Coat::Red, [0.0, -1.0, -0.14], [0.16, 0.14], 0.20, 0.0)
        .bar(Coat::Red, [-0.14, -1.30, -0.10], [0.11, 0.55, 0.06], 0.35)
        .bar(Coat::Red, [0.14, -1.30, -0.10], [0.11, 0.55, 0.06], -0.35);
    vec![
        tipped(
            hoop([radius, radius * 0.13], [8, 24], at, Coat::Laurel),
            quat_mul(turn, upright()),
        ),
        leaves.at(at, turn),
    ]
}

// ---------------------------------------------------------------------------
// Vessels
// ---------------------------------------------------------------------------

/// How thick an amphora is at a share of its height, its widest being 1.
const AMPHORA: [(f32, f32); 11] = [
    (0.0, 0.0),
    (0.44, 0.0),
    (0.42, 0.030),
    (0.24, 0.060),
    (0.62, 0.22),
    (1.00, 0.50),
    (0.86, 0.68),
    (0.36, 0.80),
    (0.32, 0.92),
    (0.52, 0.985),
    (0.44, 1.0),
];

/// An amphora of `radius` and `height` on its foot, with two handles.
#[derive(Clone, Copy)]
pub(super) struct Amphora {
    pub foot: [f32; 3],
    pub radius: f32,
    pub height: f32,
}

impl Amphora {
    /// Its radius at the share `t` of its height: a painted band lies on it.
    pub fn girth(&self, t: f32) -> f32 {
        let at = |i: isize| {
            let last = AMPHORA.len() as isize - 1;
            let (r, y) = AMPHORA[i.clamp(0, last) as usize];
            [r, y]
        };
        let i = (1..AMPHORA.len() - 2)
            .find(|&i| AMPHORA[i + 1].1 >= t)
            .unwrap_or(AMPHORA.len() - 2) as isize;
        let around = [-1, 0, 1, 2].map(|k| at(i + k));
        // The curve `thrown` draws through its outline: Catmull and Rom's.
        let on = |u: f32| {
            [0, 1].map(|k| {
                let [a, b, c, d] = around.map(|p| p[k]);
                b + 0.5
                    * u
                    * ((c - a)
                        + u * ((2.0 * a - 5.0 * b + 4.0 * c - d) + u * (3.0 * (b - c) + d - a)))
            })
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..16 {
            let mid = (low + high) / 2.0;
            if on(mid)[1] < t {
                low = mid
            } else {
                high = mid
            }
        }
        on(low)[0] * self.radius
    }

    pub fn of(&self, coat: impl Into<SovereignMaterialSettings> + Copy) -> Vec<Generator> {
        let outline = AMPHORA.map(|(r, y)| (r * self.radius, y * self.height));
        let [x, y, z] = self.foot;
        let (r, h) = (self.radius, self.height);
        let mut parts = vec![firm(thrown(&outline, 28, self.foot, coat))];
        for e in [-1.0, 1.0] {
            let handle = [
                [0.36, 0.93],
                [0.62, 0.95],
                [0.92, 0.88],
                [0.96, 0.78],
                [0.82, 0.70],
            ]
            .map(|[out, up]| [x + e * out * r, y + up * h, z, 0.085 * r]);
            parts.push(limb(&handle, [8, 3], coat));
        }
        parts
    }
}

/// A plain jar with a pointed foot, lying or leaning by `lean`: what wine
/// and oil travel in.
pub(super) fn jar(foot: [f32; 3], height: f32, lean: Fp4, coat: Coat) -> Vec<Generator> {
    let r = height * 0.21;
    let outline = [
        (0.0, 0.0),
        (0.22, 0.02),
        (0.30, 0.10),
        (0.86, 0.36),
        (1.00, 0.60),
        (0.80, 0.74),
        (0.36, 0.82),
        (0.32, 0.94),
        (0.42, 0.95),
        (0.42, 1.0),
        (0.28, 0.995),
    ]
    .map(|(w, y)| (w * r, y * height));
    let mut parts = vec![firm(thrown(&outline, 18, [0.0; 3], coat))];
    for e in [-1.0, 1.0] {
        let handle = [[0.34, 0.93], [0.70, 0.93], [0.80, 0.84], [0.72, 0.74]]
            .map(|[out, up]| [e * out * r, up * height, 0.0, 0.13 * r]);
        parts.push(limb(&handle, [6, 3], coat));
    }
    carried(parts, foot, lean, 1.0)
}

// ---------------------------------------------------------------------------
// Birds
// ---------------------------------------------------------------------------

/// A dove sitting at `at`, its head to the front once turned by `turn`.
pub(super) fn dove(at: [f32; 3], turn: f32, coat: Coat) -> Vec<Generator> {
    let body = [
        [0.0, 0.085, 0.250, 0.012],
        [0.0, 0.080, 0.170, 0.030],
        [0.0, 0.085, 0.060, 0.062],
        [0.0, 0.110, -0.030, 0.072],
        [0.0, 0.165, -0.085, 0.045],
        [0.0, 0.205, -0.100, 0.036],
        [0.0, 0.225, -0.110, 0.030],
    ];
    let mut parts = vec![
        limb(&body, [9, 3], coat),
        tipped(
            tooth(0.013, 0.05, 6, [0.0, 0.216, -0.155], Coat::Ochre),
            quat_x(-FRAC_PI_2),
        ),
    ];
    for e in [-1.0, 1.0] {
        let wing = blade(
            FRAC_PI_2,
            &[
                [-0.06, 0.0, 0.016],
                [0.02, 0.0, 0.020],
                [0.12, 0.012, 0.014],
                [0.21, 0.018, 0.004],
            ],
            3.0,
            [8, 3],
            Coat::Cream.into(),
        );
        parts.push(planted(wing, [e * 0.052, 0.112, 0.0], quat_z(-e * 1.25)));
        parts.push(limb(
            &[
                [e * 0.025, 0.06, -0.005, 0.010],
                [e * 0.025, -0.005, -0.012, 0.010],
            ],
            [5, 2],
            Coat::Red,
        ));
    }
    carried(parts, at, quat_y(turn), 1.0)
}

// ---------------------------------------------------------------------------
// Fires
// ---------------------------------------------------------------------------

/// A bronze tripod with a bowl of embers, 1 m high at a `size` of 1, lighting
/// what is round it if it is given a `light`.
pub(super) fn tripod(foot: [f32; 3], size: f32, light: Option<Lamp>) -> Vec<Generator> {
    let mut leg = Relief::new(size);
    for ends in [
        [0.20, 0.03, 0.036],
        [0.27, 0.03, 0.030],
        [0.215, 0.13, 0.026],
        [0.145, 0.28, 0.024],
        [0.125, 0.44, 0.022],
        [0.150, 0.62, 0.024],
        [0.205, 0.76, 0.027],
        [0.280, 0.87, 0.030],
    ]
    .windows(2)
    {
        let [p, q] = [ends[0], ends[1]];
        leg = leg.tube(
            Coat::Bronze,
            [p[0], p[1], 0.0],
            [q[0], q[1], 0.0],
            [p[2], q[2]],
        );
    }
    let mut parts = Vec::new();
    let outline = [
        (0.0, 0.66),
        (0.12, 0.67),
        (0.27, 0.76),
        (0.33, 0.90),
        (0.36, 0.93),
        (0.33, 0.95),
        (0.27, 0.86),
        (0.0, 0.84),
    ];
    parts.push(firm(thrown(&outline, 22, [0.0; 3], Coat::Verdigris)));
    parts.push(hoop([0.345, 0.022], [6, 22], [0.0, 0.935, 0.0], Coat::Gold));
    parts.push(hoop([0.125, 0.018], [6, 14], [0.0, 0.41, 0.0], Coat::Gold));
    let embers = boss([0.28, 0.12, 0.28], [6, 14], [0.0, 0.89, 0.0], Coat::Coals);
    parts.push(match light {
        Some(lamp) => lit(embers, lamp),
        None => embers,
    });
    let mut parts = carried(parts, foot, id_quat(), size);
    for (i, turn) in turns(3) {
        parts.insert(i, leg.at(foot, quat_y(turn + FRAC_PI_2)));
    }
    parts
}

/// Points on a ring of `n`, level.
pub(super) fn ring(n: usize, radius: f32, y: f32) -> impl Iterator<Item = (f32, [f32; 3])> {
    (0..n).map(move |i| {
        let turn = TAU * i as f32 / n as f32;
        (turn, round(turn, radius, y))
    })
}
