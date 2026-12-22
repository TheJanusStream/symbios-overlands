//! What grows in the storybook quarter, and what lives there (#972): roots
//! that carry a wall, boughs in blossom, wisteria, toadstools, a cat, an owl
//! and a snail.
//!
//! The quarter is as much grown as built, so a root or a bough stands where
//! another town would set a buttress or a bracket.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::util::{
    blob_ellipsoid, blob_group, boss, carried, cone, cushion, cut_round, id_quat, jitter, limb,
    plus, prim, quat_y, round, thrown, up_along,
};
use crate::pds::{Fp4, Generator, SovereignMaterialSettings};

use super::coats::Coat;

/// A root that leaves a wall `out` from the Y axis at height `up`, along
/// `turn`, runs `reach` along the ground and goes under. `seed` bends it.
pub(super) fn root(
    turn: f32,
    [out, up]: [f32; 2],
    reach: f32,
    thick: f32,
    seed: usize,
) -> Generator {
    let bend = |i: usize| 0.16 * jitter(seed, 20 + i);
    let stations = [
        [out - thick * 0.6, up, 0.55, 0.0],
        [out + thick * 0.15, up * 0.62, 0.95, 0.0],
        [out + reach * 0.16, up * 0.26, 1.0, 0.25],
        [out + reach * 0.42, thick * 0.45, 0.80, 0.7],
        [out + reach * 0.70, thick * 0.30, 0.55, 1.0],
        [out + reach * 0.92, -thick * 0.10, 0.36, 0.6],
        [out + reach, -thick * 0.9, 0.20, 0.4],
    ];
    let line: Vec<[f32; 4]> = stations
        .into_iter()
        .enumerate()
        .map(|(i, [out, y, share, wander])| {
            let [x, y, z] = round(turn + bend(i) * wander, out, y);
            [x, y, z, thick * share]
        })
        .collect();
    limb(&line, [8, 3], Coat::Bark)
}

/// A cushion of leaves, blossom or moss: `n` lumps melted together within
/// `half` of `at`.
pub(super) fn tuft(at: [f32; 3], half: [f32; 3], n: usize, seed: usize, coat: Coat) -> Generator {
    let least = half.into_iter().fold(f32::MAX, f32::min);
    let n = n.min(7);
    let lumps = (0..n)
        .map(|i| {
            let turn = 2.399 * i as f32 + seed as f32;
            let out = 0.62 * ((i as f32 + 0.5) / n as f32).sqrt();
            let up = 0.34 * jitter(i, seed);
            let r = 0.50 + 0.12 * jitter(i, seed + 7);
            blob_ellipsoid(
                [
                    half[0] * out * turn.cos(),
                    half[1] * up,
                    half[2] * out * turn.sin(),
                ],
                half.map(|side| side * r),
                least * 0.16,
            )
        })
        .collect();
    prim(blob_group(lumps, 17, coat.into()), at, id_quat())
}

/// A raceme of wisteria hanging `long` from `top`.
pub(super) fn wisteria(top: [f32; 3], long: f32, r: f32) -> Generator {
    let outline = [
        (0.0, -1.0),
        (0.48, -0.72),
        (0.98, -0.25),
        (0.70, -0.03),
        (0.0, 0.03),
    ]
    .map(|(wide, y)| (wide * r, y * long));
    thrown(&outline, 7, top, Coat::Wisteria)
}

/// A toadstool, its stem bent and its cap tipped.
#[derive(Clone, Copy)]
pub(super) struct Toadstool {
    pub foot: [f32; 3],
    /// How high its cap's rim stands, and the cap's radius.
    pub height: f32,
    pub radius: f32,
    /// Which way it leans, and how far its cap has gone over, in radians.
    pub turn: f32,
    pub lean: f32,
    /// How high its cap is for its radius: 0.5 a parasol, 1.2 a bell.
    pub dome: f32,
    /// How many times as thick as its fellows' its stem is.
    pub stout: f32,
    pub cap: Coat,
    pub gills: Coat,
    /// The warts on its cap, or the lights.
    pub spots: usize,
    pub spot: Coat,
}

impl Toadstool {
    /// The middle of its cap's rim.
    pub fn neck(&self) -> [f32; 3] {
        let out = self.height * self.lean * 0.55;
        plus(self.foot, round(self.turn, out, self.height))
    }

    /// The turn its cap has taken.
    pub fn tilt(&self) -> Fp4 {
        up_along(round(self.turn, self.lean.sin(), self.lean.cos()))
    }

    pub fn build(&self) -> Vec<Generator> {
        let Self {
            foot,
            height: h,
            radius: r,
            dome,
            ..
        } = *self;
        let neck = self.neck();
        let out = [neck[0] - foot[0], neck[2] - foot[2]];
        let thick = (r * 0.17 + h * 0.035) * self.stout;
        let at = |t: f32, share: f32| {
            let along = t * t;
            [
                foot[0] + out[0] * along,
                foot[1] + h * t,
                foot[2] + out[1] * along,
                thick * share,
            ]
        };
        let stem = [
            at(-0.04, 1.35),
            at(0.10, 1.45),
            at(0.35, 1.0),
            at(0.70, 0.85),
            [neck[0], neck[1] + r * dome * 0.35, neck[2], thick * 0.9],
        ];
        let cap = [
            (r * 0.30, r * 0.06),
            (r * 0.96, -r * 0.06),
            (r * 0.97, r * dome * 0.32),
            (r * 0.62, r * dome * 0.82),
            (0.0, r * dome),
        ];
        let gills = [
            (0.0, r * 0.12),
            (r * 0.20, -r * 0.13),
            (r * 0.93, -r * 0.115),
            (r * 0.95, r * 0.02),
        ];
        let sides = (9.0 + r * 16.0).min(24.0) as u32;
        let mut head = vec![
            thrown(&cap, sides, [0.0; 3], self.cap),
            cut_round(&gills, sides, [0.0; 3], self.gills),
        ];
        for i in 0..self.spots {
            // Rings of warts: three near the crown, the rest lower.
            let (n, up) = if i < 3 {
                (3.0, 1.15)
            } else {
                ((self.spots - 3) as f32, 0.62)
            };
            let turn = TAU * i as f32 / n + 0.7 + 0.2 * jitter(i, 5);
            let rise = up + 0.08 * jitter(i, 6);
            let way = [rise.cos(), rise.sin() * dome];
            let size = r * (0.12 + 0.03 * jitter(i, 8));
            let on = round(turn, r * 0.955 * way[0], r * way[1]);
            let mut wart = boss(
                [size, (size * 0.42).max(0.0101), size].map(|half| half.max(0.0101)),
                [4, 7],
                on,
                self.spot,
            );
            wart.transform.rotation = up_along([on[0], on[1] / dome.max(0.3), on[2]]);
            head.push(wart);
        }
        let mut parts = vec![limb(&stem, [9, 2], Coat::Cream)];
        // The skirt under its cap.
        let skirt = [
            (thick * 0.6, h * 0.02),
            (thick * 1.35, -h * 0.03),
            (thick * 1.62, -h * 0.13),
            (thick * 0.7, -h * 0.05),
        ];
        let [x, y, z, _] = at(0.80, 1.0);
        parts.push(thrown(&skirt, sides.min(14), [x, y, z], Coat::Cream));
        parts.extend(carried(head, neck, self.tilt(), 1.0));
        parts
    }
}

/// A plain red toadstool of the hedge, for `..RED`.
pub(super) const RED: Toadstool = Toadstool {
    foot: [0.0; 3],
    height: 0.4,
    radius: 0.25,
    turn: 0.0,
    lean: 0.15,
    dome: 0.72,
    stout: 1.0,
    cap: Coat::Cap,
    gills: Coat::Cream,
    spots: 8,
    spot: Coat::Cream,
};

/// A violet mushroom over shining gills, for `..NIGHT`.
pub(super) const NIGHT: Toadstool = Toadstool {
    dome: 0.95,
    cap: Coat::VioletPaint,
    gills: Coat::Mana,
    spots: 9,
    spot: Coat::Mana,
    ..RED
};

/// A cat sitting up and looking the way `turn` turns it from the front,
/// `h` high to its ears.
pub(super) fn cat(foot: [f32; 3], turn: f32, h: f32) -> Vec<Generator> {
    let coat = || -> SovereignMaterialSettings {
        crate::catalogue::items::util::finish([0.030, 0.022, 0.040], 0.55, 0.0)
    };
    let mut parts = vec![
        limb(
            &[
                [0.0, 0.10, 0.16, 0.13],
                [0.0, 0.22, 0.12, 0.215],
                [0.0, 0.42, 0.02, 0.18],
                [0.0, 0.62, -0.05, 0.12],
                [0.0, 0.72, -0.07, 0.09],
            ],
            [9, 3],
            coat(),
        ),
        boss([0.155, 0.135, 0.14], [8, 12], [0.0, 0.80, -0.10], coat()),
        limb(
            &[
                [0.05, 0.05, 0.25, 0.045],
                [0.25, 0.04, 0.22, 0.045],
                [0.34, 0.05, 0.0, 0.042],
                [0.26, 0.05, -0.20, 0.035],
                [0.12, 0.06, -0.28, 0.022],
            ],
            [6, 3],
            coat(),
        ),
    ];
    for e in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [e * 0.075, 0.48, -0.09, 0.05],
                [e * 0.08, 0.22, -0.16, 0.042],
                [e * 0.08, 0.03, -0.20, 0.048],
            ],
            [6, 2],
            coat(),
        ));
        parts.push(prim(
            cone(0.055, 0.14, 5, coat()),
            [e * 0.095, 0.945, -0.09],
            id_quat(),
        ));
        parts.push(boss(
            [0.026, 0.030, 0.018],
            [5, 6],
            [e * 0.058, 0.815, -0.228],
            Coat::Candle,
        ));
    }
    carried(parts, foot, quat_y(turn), h)
}

/// An owl, `h` high, its wings folded.
pub(super) fn owl(foot: [f32; 3], turn: f32, h: f32) -> Vec<Generator> {
    let down = crate::catalogue::items::util::finish([0.62, 0.50, 0.40], 0.9, 0.0);
    let wing = crate::catalogue::items::util::finish([0.26, 0.17, 0.15], 0.9, 0.0);
    let mut parts = vec![
        cushion(
            [0.27, 0.38, 0.24],
            [0.9, 1.0],
            [10, 14],
            [0.0, 0.38, 0.0],
            down.clone(),
        ),
        cushion(
            [0.27, 0.21, 0.22],
            [0.8, 0.9],
            [8, 14],
            [0.0, 0.78, -0.02],
            wing.clone(),
        ),
        prim(
            cone(0.045, 0.12, 5, Coat::OldGold.into()),
            [0.0, 0.73, -0.25],
            crate::catalogue::items::util::quat_x(PI * 0.8),
        ),
    ];
    for e in [-1.0_f32, 1.0] {
        parts.push(boss(
            [0.115, 0.115, 0.05],
            [6, 12],
            [e * 0.105, 0.80, -0.20],
            down.clone(),
        ));
        parts.push(boss(
            [0.055, 0.055, 0.03],
            [5, 8],
            [e * 0.10, 0.80, -0.245],
            Coat::Gold,
        ));
        parts.push(boss(
            [0.075, 0.30, 0.19],
            [8, 8],
            [e * 0.25, 0.40, 0.05],
            wing.clone(),
        ));
        let ear = [
            [e * 0.14, 0.90, -0.06, 0.06],
            [e * 0.21, 1.00, -0.07, 0.035],
            [e * 0.25, 1.09, -0.05, 0.01],
        ];
        parts.push(limb(&ear, [6, 2], wing.clone()));
    }
    carried(parts, foot, quat_y(turn), h)
}

/// A snail, `long` from horns to tail, crawling the way `turn` turns it.
pub(super) fn snail(foot: [f32; 3], turn: f32, long: f32) -> Vec<Generator> {
    let mut parts = vec![limb(
        &[
            [0.0, 0.03, 0.50, 0.02],
            [0.0, 0.06, 0.20, 0.085],
            [0.0, 0.07, -0.15, 0.10],
            [0.0, 0.18, -0.38, 0.085],
            [0.0, 0.30, -0.46, 0.065],
        ],
        [7, 3],
        Coat::Cream,
    )];
    let coil: Vec<[f32; 4]> = (0..12)
        .map(|i| {
            let t = i as f32 / 11.0;
            let turn = -1.3 - TAU * 1.9 * t;
            let r = 0.215 * (1.0 - t).powf(0.8);
            [
                0.07 * t,
                0.34 + r * turn.sin(),
                0.08 + r * turn.cos(),
                0.125 * (1.0 - t) + 0.045,
            ]
        })
        .collect();
    parts.push(limb(&coil, [8, 3], Coat::VioletPaint));
    for e in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [e * 0.03, 0.32, -0.47, 0.018],
                [e * 0.09, 0.46, -0.52, 0.014],
                [e * 0.10, 0.50, -0.53, 0.03],
            ],
            [5, 2],
            Coat::Cream,
        ));
    }
    carried(parts, foot, quat_y(turn), long)
}
