//! Biolume stalk - an Alien-Organic prop. A slender stem arches up out of a
//! rosette of shell leaves and hangs five bells of living light over its
//! foot, each swaying on its own thread, with beads of the same light up
//! the stem.
//!
//! The largest bell but one lights the ground at night: one lamp stands for
//! all five.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::nest;
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    bead, bell, blade, creep, either_shell, firm, flesh, lamp, mound, root, swaying, turns, vine,
};

/// The stem, foot to tip: up, back a little, and over toward `+X`.
const STEM: [[f32; 4]; 10] = [
    [0.0, 0.05, 0.0, 0.105],
    [-0.09, 0.55, 0.0, 0.080],
    [-0.13, 1.05, 0.0, 0.066],
    [-0.11, 1.55, 0.0, 0.056],
    [0.02, 2.00, 0.0, 0.047],
    [0.24, 2.28, 0.0, 0.039],
    [0.50, 2.36, 0.0, 0.032],
    [0.76, 2.27, 0.0, 0.025],
    [0.95, 2.08, 0.0, 0.018],
    [1.03, 1.88, 0.0, 0.011],
];

/// The bells: the station of the stem each hangs from, and its size.
const BELLS: [(usize, f32); 5] = [(5, 1.0), (6, 1.12), (7, 1.0), (8, 0.80), (9, 0.58)];
/// The bell that carries the light and the voice.
const VOICE: usize = 3;

pub struct BiolumeStalk;

impl CatalogueEntry for BiolumeStalk {
    fn slug(&self) -> &'static str {
        "biolume_stalk"
    }
    fn name(&self) -> &'static str {
        "Biolume Stalk"
    }
    fn description(&self) -> &'static str {
        "Slender stem arching out of a rosette of shell leaves, five bells of living light swaying from it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut parts: Vec<Generator> = turns(5)
        .map(|(i, turn)| root(turn + 0.5, [0.25, 0.62], [0.05, 0.03, 0.05], i, 6, creep()))
        .collect();
    for (i, turn) in turns(5) {
        let g = 0.9 + 0.125 * ((i * 7) % 3) as f32;
        let run = [
            [0.05, 0.10, 0.016],
            [0.16, 0.34 * g, 0.028],
            [0.32, 0.56 * g, 0.030],
            [0.52, 0.62 * g, 0.022],
            [0.70, 0.50 * g, 0.0],
        ];
        parts.push(blade(turn + 0.2, &run, 5.2, [10, 6], either_shell(i + 1)));
    }
    parts.push(firm(vine(&STEM, [10, 5], flesh())));
    for (i, &(station, size)) in BELLS.iter().enumerate() {
        let [x, y, z, _] = STEM[station];
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let end = [x + 0.01, y - 0.02, z + side * 0.12 * size];
        let thread = [
            [x, y, z, 0.018],
            [x + 0.01, y + 0.05 * size, z + side * 0.07 * size, 0.014],
            [end[0], end[1], end[2], 0.0],
        ];
        parts.push(vine(&thread, [6, 4], flesh()));
        let light = (i == VOICE).then_some(Lamp::Bulb { over: y });
        let mut cup = bell(
            [end[0], y - 0.01, end[2]],
            [0.160 * size, 0.27 * size],
            1.45,
            either_shell(i),
            light,
        );
        if i == VOICE {
            cup.audio = fx::eerie_whine();
        }
        parts.push(swaying(cup, 4.4, 70.0 * i as f32));
    }
    // Beads up the stem, sunk to half in its flanks.
    for (i, &[x, y, z, r]) in STEM.iter().enumerate().take(5).skip(1) {
        let off = if i % 2 == 0 { 0.3 } else { -0.3 };
        for side in [-1.0, 1.0] {
            let size = 0.036 - 0.004 * i as f32;
            parts.push(bead([x + off * r, y, z + side * r * 0.88], size, lamp()));
        }
    }
    nest(mound([0.42, 0.20], 0.55, 6, 3, 18, creep()), parts)
}
