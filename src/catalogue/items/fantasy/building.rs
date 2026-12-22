//! How the storybook quarter builds (#972): the witch's hat that covers all
//! that is round, and the towers under it.
//!
//! A [`Hat`] is one swept skin of slates: wide at its eaves, drawn in at
//! once, leaning as it climbs and bent over at its tip, where something
//! gilded hangs.

use crate::catalogue::items::util::{boss, cut_round, firm, hoop, limb, plus, tipped, up_along};
use crate::pds::Generator;

use super::coats::Coat;

/// A witch's hat of a roof.
#[derive(Clone, Copy)]
pub(super) struct Hat {
    /// The middle of its eaves.
    pub eaves: [f32; 3],
    /// Its radius there, and how high it climbs before it bends over.
    pub radius: f32,
    pub height: f32,
    /// How far its top stands to the side, on X and Z.
    pub lean: [f32; 2],
    pub slates: Coat,
    /// What its hem and its bands are bound with.
    pub trim: Coat,
}

/// How a hat narrows: the share of its height, and of its radius there. The
/// bulge at half its height is the fold of an old hat.
const BRIM: [[f32; 2]; 10] = [
    [0.00, 1.00],
    [0.035, 0.90],
    [0.10, 0.73],
    [0.20, 0.575],
    [0.32, 0.47],
    [0.44, 0.385],
    [0.55, 0.275],
    [0.66, 0.205],
    [0.76, 0.150],
    [0.86, 0.095],
];

impl Hat {
    /// Its middle at the share `t` of its height.
    pub fn axis(&self, t: f32) -> [f32; 3] {
        let out = t.powf(2.1);
        plus(
            self.eaves,
            [self.lean[0] * out, self.height * t, self.lean[1] * out],
        )
    }

    /// The way it leans, and how large the bend at its tip is.
    fn bend(&self) -> ([f32; 2], f32) {
        let [x, z] = self.lean;
        let long = x.hypot(z).max(1e-3);
        ([x / long, z / long], self.height * 0.075)
    }

    /// Where its tip ends, after it has bent over: what hangs there hangs
    /// from this point.
    pub fn tip(&self) -> [f32; 3] {
        let ([x, z], c) = self.bend();
        plus(self.axis(0.86), [x * c * 2.9, c * 0.05, z * c * 2.9])
    }

    pub fn build(&self) -> Vec<Generator> {
        let r = self.radius;
        let few = r < 1.6;
        let mut stations: Vec<[f32; 4]> = BRIM
            .iter()
            .enumerate()
            .filter(|(i, _)| !few || ![1, 3, 5, 7].contains(i))
            .map(|(_, at)| at)
            .map(|&[t, share]| {
                let [x, y, z] = self.axis(t);
                [x, y, z, r * share]
            })
            .collect();
        let ([dx, dz], c) = self.bend();
        let crook = self.axis(0.86);
        for [out, up, share] in [
            [0.75, 0.95, 0.070],
            [1.75, 1.35, 0.050],
            [2.60, 0.90, 0.034],
            [2.90, 0.05, 0.016],
        ] {
            let [x, y, z] = plus(crook, [dx * c * out, c * up, dz * c * out]);
            stations.push([x, y, z, (r * share).max(0.012)]);
        }
        let sides = (12.0 + r * 5.0).min(30.0) as u32;
        // Under the eaves: old timber, drawn up to the wall.
        let soffit = [
            (r * 0.40, 0.10),
            (r * 0.70, -r * 0.10),
            (r * 0.93, -0.03),
            (r * 0.90, 0.06),
        ];
        vec![
            firm(limb(&stations, [sides, 2], self.slates)),
            cut_round(&soffit, sides, self.eaves, Coat::Wood),
            hoop(
                [r * 0.965, (r * 0.028).max(0.02)],
                [6, sides],
                plus(self.eaves, [0.0, 0.005, 0.0]),
                self.trim,
            ),
        ]
    }

    /// A gold band round it at the share `t` of its height, square to the
    /// way it leans there.
    pub fn band(&self, t: f32) -> Generator {
        let i = BRIM.iter().rposition(|&[at, _]| at <= t).unwrap_or(0);
        let [from, to] = [BRIM[i], BRIM[(i + 1).min(BRIM.len() - 1)]];
        let along = if to[0] > from[0] {
            (t - from[0]) / (to[0] - from[0])
        } else {
            0.0
        };
        let r = self.radius * (from[1] + (to[1] - from[1]) * along);
        let [a, b] = [self.axis(t - 0.02), self.axis(t + 0.02)];
        let way = [0, 1, 2].map(|i| b[i] - a[i]);
        tipped(
            hoop(
                [r + 0.012, (self.radius * 0.030).max(0.016)],
                [6, 18],
                self.axis(t),
                self.trim,
            ),
            up_along(way),
        )
    }

    /// A gilded drop at the end of its tip.
    pub fn drop(&self) -> Generator {
        let s = (self.radius * 0.075).max(0.035);
        boss(
            [s, s * 1.5, s],
            [8, 10],
            plus(self.tip(), [0.0, -s, 0.0]),
            Coat::Gold,
        )
    }
}
