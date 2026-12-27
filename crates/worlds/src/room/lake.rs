//! A seeded world's lake up in its land (#1793): water standing over the sea,
//! a second terrain water layer, which the compile fills round its point to
//! its level within its rectangle (`water::bodies::lake`, #1760).
//!
//! It is dug where it goes (#2116): a level place with a hollow in it, sited
//! as the other features are ([`super::feature`]) on gentle ground well over
//! the sea. It used to stand in a dip the land happened to hold, and the
//! composed lands hold none: what the probe took for one between two of its
//! samples was dry on the full map in five of six. The place is made level at
//! a height over the sea that is known ([`Lake::dug`]), so its rim is
//! whole and its water stands where the record says.

use rand_chacha::ChaCha8Rng;

use super::siting::TerrainProbe;
use crate::pds::types::Fp;
use crate::pds::{LandShapeKind, ShapedPiece};
use crate::seeded::scene::range_f32;

/// How deep its floor lies under its rim, and how far under the rim its
/// water stands (m).
const DEPTH: f32 = 5.0;
const FREEBOARD: f32 = 0.7;

/// How wide its floor is, and how far its banks run up from it (m).
const FLOOR: f32 = 10.0;
const BANKS: f32 = 14.0;

/// How wide its shore is, level, before the land begins again, and how far
/// that runs in to it (m).
const SHORE: f32 = 4.0;
const SIDES: f32 = 20.0;

/// How much its ground may rise and fall for it, and how high over the sea
/// all of that lies at the least (m).
const RELIEF: f32 = 8.0;
const OVER_THE_SEA: f32 = 4.0;

/// How calm a lake is beside the sea: its waves and foam this share of the
/// sea's.
pub const CALM: f32 = 0.3;

/// How opaque a lake reads from above at the least: a clear one a few metres
/// deep is a pit with a gloss.
pub const DEEP: f32 = 0.9;

/// A lake's water layer: its level and its rectangle about its point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LakeLayer {
    /// Its water's level (world Y).
    pub level: f32,
    /// How far its rectangle reaches from its point along X and along Z
    /// (m).
    pub half: [f32; 2],
}

/// A lake to be dug: how long it is, how it bends and how it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lake {
    /// Half its middle line's length, and how far that bows aside (m).
    half: f32,
    bow: f32,
    /// The way it lies (radians).
    turn: f32,
}

impl Lake {
    pub fn drawn(rng: &mut ChaCha8Rng) -> Self {
        Self {
            half: range_f32(rng, 7.0, 20.0),
            bow: range_f32(rng, 4.0, 12.0),
            turn: range_f32(rng, 0.0, std::f32::consts::TAU),
        }
    }

    /// How far round its middle its made ground reaches (m).
    pub fn reach(&self) -> f32 {
        self.half + FLOOR * 0.5 + BANKS + SHORE + SIDES * 0.5
    }

    /// Whether the ground of `probe` at `at` takes it.
    pub fn fits(&self, probe: &TerrainProbe, at: [f32; 2]) -> bool {
        let ground = probe.footprint(at, self.reach());
        ground.relief <= RELIEF && ground.above_water >= OVER_THE_SEA
    }

    /// The shapes that dig it at `at`, and its water: the ground there raised
    /// far out of the sea, sunk to the sea and levelled over that, so that
    /// its height is known whatever lay there; and the hollow in it.
    pub fn dug(&self, probe: &TerrainProbe, at: [f32; 2]) -> ([ShapedPiece; 4], LakeLayer) {
        let (sin, cos) = (libm::sinf(self.turn), libm::cosf(self.turn));
        let line = [(-self.half, 0.0), (0.0, self.bow), (self.half, 0.0)].map(|(x, z)| {
            // Its middle lies in the middle of its bow.
            let z = z - self.bow * 0.5;
            [at[0] + x * cos + z * sin, at[1] - x * sin + z * cos]
        });
        let rim = probe.height_between(at) - probe.water_y();
        let shape = |kind, width: f32, sides: f32, height: f32| {
            let mut shape = ShapedPiece::new(kind, line);
            shape.width = Fp(width);
            shape.sides = Fp(sides);
            shape.height = Fp(height);
            shape.weathered = Fp(0.0);
            shape.seeded = true;
            shape
        };
        let wide = FLOOR + 2.0 * (BANKS + SHORE);
        let shapes = [
            shape(LandShapeKind::Hill, wide - 4.0, 1.5, 45.0),
            shape(LandShapeKind::Bay, wide * 0.9, wide * 0.05 + 1.0, 0.2),
            shape(LandShapeKind::Level, wide, SIDES, rim + 0.13),
            shape(LandShapeKind::Hill, FLOOR, BANKS, -DEPTH),
        ];
        let half = self.half + self.bow * 0.5 + FLOOR * 0.5 + BANKS + 2.0;
        let layer = LakeLayer {
            level: probe.water_y() + rim - FREEBOARD,
            half: [half; 2],
        };
        (shapes, layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand_chacha::rand_core::SeedableRng;

    /// A hillside that rises a tenth from west to east, the sea at `sea`.
    fn hillside(sea: f32) -> TerrainProbe {
        const GRID: usize = 160;
        const CELL: f32 = 6.0;
        let map = gen_jobs::HeightmapData {
            width: GRID as u32,
            height: GRID as u32,
            scale: CELL,
            data: (0..GRID * GRID)
                .map(|i| 5.0 + (i % GRID) as f32 * CELL * 0.1)
                .collect(),
        };
        TerrainProbe::new(&map, sea)
    }

    /// Dug into a hillside a lake is closed all round: its floor well under
    /// its water, its rim over it, its rectangle past its banks.
    #[test]
    fn a_dug_lake_holds_its_water() {
        let probe = hillside(0.0);
        for seed in 0..40 {
            let lake = Lake::drawn(&mut ChaCha8Rng::seed_from_u64(seed));
            let at = [20.0, -35.0];
            assert!(lake.fits(&probe, at) == (probe.footprint(at, lake.reach()).relief <= RELIEF));
            let (shapes, layer) = lake.dug(&probe, at);
            let dug = probe.shaped(&shapes);
            let floor = dug.height_between(at);
            assert!(layer.level - floor > 2.0, "{lake:?}: {floor}, {layer:?}");
            // Round it, a step outside its banks.
            let round = lake.half + lake.bow * 0.5 + FLOOR * 0.5 + BANKS;
            for k in 0..24 {
                let turn = k as f32 / 24.0 * std::f32::consts::TAU;
                let highest = (0..12)
                    .map(|out| round * out as f32 / 11.0)
                    .map(|out| [at[0] + out * turn.sin(), at[1] + out * turn.cos()])
                    .map(|p| dug.height_between(p))
                    .fold(f32::MIN, f32::max);
                assert!(highest > layer.level + 0.3, "{lake:?}: {highest} at {turn}");
            }
        }
    }

    /// The sea's edge takes none, nor does a slope too long for it.
    #[test]
    fn a_lake_lies_over_the_sea_on_gentle_ground() {
        let short = Lake {
            half: 7.0,
            bow: 6.0,
            turn: 0.0,
        };
        let far_up = [300.0, 0.0];
        assert!(short.fits(&hillside(0.0), far_up));
        assert!(!short.fits(&hillside(80.0), far_up), "at the sea's edge");
        let long = Lake {
            half: 20.0,
            ..short
        };
        assert!(!long.fits(&hillside(0.0), far_up), "too much of a slope");
    }
}
