//! Light pylon - an Alien-Monolithic secondary, the beacon of the site. A
//! needle of volcanic glass thirteen metres high, split down its middle, the
//! joint a line of light with writing read outward from it. High up the two
//! halves part in two great arcs and meet again under the tip, and a small
//! star hangs in the eye between them, a ring tumbling round it. Every light
//! on it is trim the ruin pass can darken.
//!
//! [`half()`] is shared with the [`dead_pylon`](super::dead_pylon).

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    attach, cylinder_tapered, footing_disc, glow, id_quat, limb, nest, prim, quat_x, solid, steady,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings, Spin};
use crate::seeded_defaults::ThemeArchetype;

use super::cuts::{Ink, inks, mirror, satin, seam, shaft, star, thread};
use super::relic::{WHOLE, claw, drawn_in, polished, ring};
use super::{ENERGY_BLUE, GLYPH_CYAN, fx};

pub struct LightPylon;

impl CatalogueEntry for LightPylon {
    fn slug(&self) -> &'static str {
        "light_pylon"
    }
    fn name(&self) -> &'static str {
        "Light Pylon"
    }
    fn description(&self) -> &'static str {
        "A needle of black glass split from foot to tip, its halves parting high up round a small star."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienMonolithic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MONOLITH_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One half of the needle, station by station from its foot: how high, how
/// far its inner and its outer face stand from the middle, and its depth.
pub(super) const HALF: [[f32; 4]; 9] = [
    [0.55, 0.030, 0.640, 1.12],
    [6.60, 0.030, 0.400, 0.72],
    [7.50, 0.280, 0.590, 0.66],
    [8.30, 0.420, 0.690, 0.60],
    [9.10, 0.465, 0.710, 0.54],
    [9.90, 0.420, 0.640, 0.46],
    [10.70, 0.270, 0.470, 0.37],
    [11.60, 0.030, 0.215, 0.27],
    [13.60, 0.012, 0.022, 0.03],
];
/// The star in the eye, and the ring that tumbles round it.
const STAR_Y: f32 = 9.10;
const STAR_R: f32 = 0.20;
const RING_R: f32 = 0.345;
/// The stand.
const STAND: f32 = 1.45;

/// The pieces of the half needle toward `side` of X, between its stations
/// `from` and `to`.
pub(super) fn half(
    side: f32,
    [from, to]: [usize; 2],
    coat: &SovereignMaterialSettings,
) -> Vec<Generator> {
    let level =
        |[y, near, far, deep]: [f32; 4]| [side * (near + far) * 0.5, y, 0.0, far - near, deep];
    HALF[from..=to]
        .windows(2)
        .map(|pair| shaft(level(pair[0]), level(pair[1]), 0.03, coat.clone()))
        .collect()
}

/// The stand's two eight-sided steps.
pub(super) fn foot(coats: [SovereignMaterialSettings; 2]) -> [Generator; 2] {
    let [low, high] = coats;
    [(STAND, 0.0, 0.34, low), (1.08, 0.33, 0.25, high)].map(|(radius, y, tall, coat)| {
        let kind = drawn_in(cylinder_tapered(radius, tall, 8, 0.0, coat), [0.10; 2], 0.0);
        prim(solid(kind), [0.0, y + tall * 0.5, 0.0], id_quat())
    })
}

fn build_tree() -> Generator {
    let [root, step] = foot([satin(), polished()]);
    let mut parts = vec![step, thread(1.12, 0.018, 8, [0.0, 0.345, 0.0])];
    let mut light = Ink::default();
    let [low, mid] = [HALF[0], HALF[1]];
    let tall = mid[0] - low[0];
    for side in [-1.0, 1.0] {
        // One part from foot to tip: a war leans it as a whole.
        let mut lengths = half(side, [0, HALF.len() - 1], &mirror());
        let base = lengths.remove(0);
        // A thread of light round the eye.
        let mut eye: Vec<[f32; 4]> = HALF[1..=7]
            .windows(2)
            .flat_map(|pair| {
                (0..2).map(move |k| {
                    let along = |i: usize| pair[0][i] + (pair[1][i] - pair[0][i]) * k as f32 / 2.0;
                    [side * (along(1) - 0.004).max(0.012), along(0), 0.0, 0.016]
                })
            })
            .collect();
        eye.push([side * (HALF[7][1] - 0.004), HALF[7][0], 0.0, 0.012]);
        lengths.push(limb(&eye, [5, 2], glow(GLYPH_CYAN, 2.4)));
        parts.push(nest(base, lengths));
    }
    // The light between the halves, seen front and back.
    let sheet = |[y, _, _, deep]: [f32; 4]| [0.0, y, 0.0, 0.066, deep - 0.05];
    let mut core = shaft(sheet(low), sheet(mid), 0.004, glow(GLYPH_CYAN, 2.0));
    if let Some(common) = core.kind.common_mut() {
        common.solid = false;
    }
    parts.push(core);
    // Writing read outward from the joint, on both faces.
    let lean = (low[3] - mid[3]) * 0.5 / tall;
    for out in [-1.0, 1.0] {
        let top = 5.9;
        let deep = low[3] * 0.5 - lean * (top - low[0]);
        light.lines([0.0, top, out * deep], [out, lean], 24, 2.3, |_| 0.36);
    }
    parts.push(light.dry(inks()));
    for k in 0..4 {
        let turn = k as f32 / 4.0 + 0.125;
        let stations = [
            (1.16, 0.26, 0.11),
            (1.34, 0.62, 0.095),
            (1.30, 0.98, 0.065),
            (1.10, 1.28, 0.012),
        ];
        parts.push(claw(turn, &stations, 6, polished()));
    }
    // The lamp stands for the star: its light hangs lower, to reach the
    // ground.
    parts.push(lit_at(
        ring(0.80, 0.02, WHOLE, [0.0, 0.585, 0.0], glow(ENERGY_BLUE, 2.4)),
        Lamp::Bulb { over: 3.0 },
        [0.0, 2.9, -1.1],
    ));
    let at = [0.0, STAR_Y, 0.0];
    let mut heart = star(STAR_R, at);
    heart.audio = fx::power_shimmer();
    parts.push(heart);
    let mut tumbling = ring(RING_R, 0.014, WHOLE, at, seam());
    tumbling.transform.rotation = quat_x(0.95);
    tumbling.spin = Some(Spin::about([1.0, 0.0, 0.0], steady(24.0)));
    parts.push(tumbling);
    let mut root = nest(root, parts);
    attach(&mut root, footing_disc(STAND, 5.0));
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ring turns clear of the star and of the eye, whichever way it
    /// stands.
    #[test]
    fn the_ring_turns_clear() {
        const { assert!(RING_R - 0.03 > STAR_R) };
        for pair in HALF.windows(2) {
            for k in 0..=10 {
                let t = k as f32 / 10.0;
                let [y, near] = [0, 1].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t);
                if (y - STAR_Y).abs() < RING_R {
                    assert!(near > RING_R + 0.03, "the eye is {near} m wide at {y}");
                }
            }
        }
    }
}
