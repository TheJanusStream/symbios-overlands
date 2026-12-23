//! Clinker hulls (#972): planks that run from stem to stem, each lapped over
//! the one below, and the stems that sweep up out of the keel. The longship,
//! the boat in the boathouse and the one that roofs a shelter are all this
//! hull at different sizes.
//!
//! A hull lies along X on y = 0, its keel's lowest line there.

use crate::catalogue::items::util::limb;
use crate::pds::Generator;

use super::coats::Coat;

/// A hull's lines.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Hull {
    /// Half its length between the stems' feet.
    pub half: f32,
    /// Half its beam, and its depth from keel to gunwale, amidships.
    pub beam: f32,
    pub depth: f32,
    /// How much its gunwale and its keel have risen at the stems.
    pub sheer: f32,
    pub rocker: f32,
    pub strakes: usize,
}

/// How round the bilge is: the turn from the keel's foot to the gunwale.
const BILGE: f32 = 1.42;
const STATIONS: usize = 13;

impl Hull {
    /// How far along to the stem `x` lies, 0 to 1.
    fn way(&self, x: f32) -> f32 {
        (x.abs() / self.half).min(1.0)
    }

    pub fn keel(&self, x: f32) -> f32 {
        self.rocker * self.way(x).powf(3.6)
    }

    pub fn gunwale(&self, x: f32) -> f32 {
        self.depth + self.sheer * self.way(x).powf(2.8)
    }

    /// Half the beam at the gunwale at `x`.
    pub fn out(&self, x: f32) -> f32 {
        self.beam * (1.0 - self.way(x).powf(2.5)).max(0.0) + 0.02
    }

    /// A point of the skin at `x`, `up` its share of the girth from the keel
    /// to the gunwale: how high and how far out.
    pub fn skin(&self, x: f32, up: f32) -> [f32; 2] {
        let turn = up * BILGE;
        let (keel, rail) = (self.keel(x), self.gunwale(x));
        [
            keel + (rail - keel) * (1.0 - turn.cos()) / (1.0 - BILGE.cos()),
            self.out(x) * turn.sin() / BILGE.sin(),
        ]
    }

    /// One plank along the skin at the share `up` of its girth.
    pub fn plank(&self, up: f32, e: f32, thick: f32, coat: Coat) -> Generator {
        let stations: Vec<[f32; 4]> = (0..STATIONS)
            .map(|i| {
                // Closer together toward the stems, where the lines turn.
                let t = 2.0 * i as f32 / (STATIONS - 1) as f32 - 1.0;
                let x = self.half * t.signum() * (1.0 - (1.0 - t.abs()).powf(1.35));
                let [y, z] = self.skin(x, up);
                let thin = 1.0 - 0.38 * self.way(x).powf(2.0);
                [x, y, e * z, thick * thin]
            })
            .collect();
        limb(&stations, [8, 3], coat)
    }

    /// Every plank of both sides in `coats` by turns, and over them the
    /// sheer strake and the gunwale.
    pub fn planks(&self, coats: [Coat; 2], sheer: Coat, rail: Coat) -> Vec<Generator> {
        let girth = 0.5 * std::f32::consts::PI * (self.beam * 0.5 + self.depth * 0.5);
        let step = 1.0 / self.strakes as f32;
        let thick = girth * step * 0.64;
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            for k in 0..self.strakes {
                let last = k + 1 == self.strakes;
                let coat = if last { sheer } else { coats[k % 2] };
                parts.push(self.plank((k as f32 + 0.55) * step, e, thick, coat));
            }
            parts.push(self.plank(1.0, e, thick * 0.62, rail));
        }
        parts
    }

    /// The end `e` swept up from the keel through `lines` - how far past the
    /// stem's foot, how high, how thick - in one timber.
    pub fn stem(&self, e: f32, lines: &[[f32; 3]], coat: Coat) -> Generator {
        let mut stations = vec![
            [
                e * self.half * 0.70,
                self.keel(self.half * 0.70) - 0.02,
                0.0,
                0.085,
            ],
            [
                e * self.half * 0.90,
                self.keel(self.half * 0.90) - 0.01,
                0.0,
                0.105,
            ],
        ];
        stations.extend(
            lines
                .iter()
                .map(|[out, up, thick]| [e * (self.half + out), *up, 0.0, *thick]),
        );
        limb(&stations, [10, 4], coat)
    }
}
