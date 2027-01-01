//! The beds a land's rock lies in: hard ones that jut out of a cliff and soft
//! ones the weather has eaten back, one over the other through the whole
//! land, dipping a little and never quite level. Two cliffs on either side of
//! a valley show the same beds.

use bevy::prelude::*;

use crate::config::terrain::crags as cfg;
use crate::terrain::far::{hash, mix, noise, smoothstep};

/// One bed, between two levels of [`Beds::level`].
#[derive(Clone, Copy, Debug)]
pub(super) struct Bed {
    pub bottom: f32,
    pub top: f32,
    /// Which one it is, from the lowest up.
    pub of: i32,
    /// How far it juts, 0 to 1.
    pub out: f32,
    /// How light its stone is against the land's own, -1 to 1.
    pub tone: f32,
    /// How much of what grows on level ground grows on its ledge, 0 to 1.
    pub green: f32,
}

impl Bed {
    /// How high in the bed a level lies, 0 to 1.
    pub(super) fn share(&self, level: f32) -> f32 {
        ((level - self.bottom) / (self.top - self.bottom)).clamp(0.0, 1.0)
    }
}

/// All beds of a land, the lowest first.
#[derive(Clone, Debug)]
pub(super) struct Beds {
    seed: u32,
    dip: Vec2,
    beds: Vec<Bed>,
}

impl Beds {
    /// The beds of a land between `low` and `high`. They are counted from
    /// level 0 up and down, so that a hill raised somewhere moves none of the
    /// beds in the cliffs of another.
    pub(super) fn of(seed: u32, low: f32, high: f32) -> Self {
        let turn = hash(1, 7, seed) * std::f32::consts::TAU;
        let dip = Vec2::from_angle(turn) * mix(0.02, 0.09, hash(2, 7, seed));
        // As far as the land's own dip and roll take a level.
        let (low, high) = (low - 100.0, high + 100.0);
        let mut beds = Vec::new();
        for (way, end) in [(-1, -low), (1, high)] {
            let (mut from, mut soft) = (0.0, way < 0);
            let mut n = way;
            while from < end {
                let (bed, thickness) = Self::bed(seed, n, soft);
                let ends = [from, from + thickness].map(|at| at * way as f32);
                beds.push(Bed {
                    bottom: ends[0].min(ends[1]),
                    top: ends[0].max(ends[1]),
                    ..bed
                });
                from += thickness;
                // Two hard ones in a row now and then.
                soft = !soft && hash(n, 5, seed ^ 0xBED5) < 0.72;
                n += way;
            }
            if way < 0 {
                beds.reverse();
            }
        }
        Self { seed, dip, beds }
    }

    /// The `n`th bed, where it lies left out, and how thick it is.
    fn bed(seed: u32, n: i32, soft: bool) -> (Bed, f32) {
        let roll = |k: i32| hash(n, k, seed ^ 0xBED5);
        let (thin, thick) = if soft { cfg::SOFT_BED } else { cfg::HARD_BED };
        // Steep for a few beds, then gentle for a few.
        let run = noise(Vec2::new(n as f32 / 4.5, 0.5), seed);
        let run = smoothstep(0.25, 0.65, run);
        let bed = Bed {
            bottom: 0.0,
            top: 0.0,
            of: n,
            out: if soft {
                0.12 * roll(3)
            } else {
                mix(0.4, 1.0, roll(3)) * mix(0.45, 1.0, run)
            },
            tone: if soft {
                mix(-1.0, -0.3, roll(4))
            } else {
                mix(-0.35, 0.8, roll(4))
            },
            green: smoothstep(0.25, 0.75, roll(6)),
        };
        (bed, mix(thin, thick, roll(1) * mix(0.35, 1.0, roll(2))))
    }

    /// The level `p` lies at in the beds: its height, as they dip and roll.
    pub(super) fn level(&self, p: Vec3) -> f32 {
        let xz = p.xz();
        p.y + xz.dot(self.dip)
            + 5.0 * (noise(xz / 70.0, self.seed ^ 0x11) - 0.5)
            + 0.9 * (noise(xz / 11.0, self.seed ^ 0x12) - 0.5)
    }

    /// The beds from level `low` to level `high`.
    pub(super) fn between(&self, low: f32, high: f32) -> &[Bed] {
        let from = self.beds.partition_point(|bed| bed.top <= low);
        let to = self.beds.partition_point(|bed| bed.bottom < high);
        &self.beds[from..to.max(from)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The beds lie one on the other without a gap, hard and soft by turns,
    /// from under the lowest ground to over the highest.
    #[test]
    fn beds_lie_one_on_the_other() {
        let beds = Beds::of(7, -20.0, 140.0);
        let all = beds.between(-1.0e6, 1.0e6);
        assert!(all[0].bottom <= -20.0 && all.last().unwrap().top >= 140.0);
        for pair in all.windows(2) {
            assert_eq!(pair[0].top, pair[1].bottom);
            assert!(pair[0].of < pair[1].of);
            assert!(pair[0].out > 0.15 || pair[1].out > 0.15, "two soft beds");
        }
        let some = beds.between(10.0, 20.0);
        assert!(some[0].bottom <= 10.0 && some[0].top > 10.0);
        assert!(some.last().unwrap().top >= 20.0);
    }

    /// Where a land grows higher or is dug deeper, its beds stay where they
    /// were.
    #[test]
    fn beds_stay_when_the_land_grows() {
        let before = Beds::of(7, -20.0, 140.0);
        let after = Beds::of(7, -90.0, 400.0);
        let of = |beds: &Beds| -> Vec<(i32, f32, f32)> {
            let some = beds.between(-15.0, 130.0);
            some.iter().map(|b| (b.of, b.bottom, b.top)).collect()
        };
        assert_eq!(of(&before), of(&after));
    }
}
