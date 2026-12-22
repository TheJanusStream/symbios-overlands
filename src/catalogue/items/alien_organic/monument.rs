//! Owner Spore Bloom - the Alien-Organic identity monument (#975). A
//! flower the colony grew for its keeper: three strands of muscle rise out
//! of a rosette of shell and open into two rings of petals, shell behind
//! and flesh before, and the room owner's likeness is held in the middle of
//! it like the heart of a sunflower, framed in light.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, footing, id_quat, nest, pfp_panel, prim, quat_x, solid,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{
    bead, blade, breathing, creep, egg, either_shell, faint_lamp, firm, flesh, lamp, mound, pad,
    petal, planted, round, sepals, shell, shining, skirt, turns, up_along, veined, vine,
};

/// The likeness: its side, and where its middle hangs, facing `-Z`.
const PANEL: f32 = 1.8;
const PANEL_AT: [f32; 3] = [0.0, 3.25, -0.42];
/// Half the side of the light round it.
const FRAME: f32 = 1.0;

const MOUND: [f32; 2] = [1.25, 0.50];

/// The eggs at its foot: where each stands, its size, and where in a breath
/// it is.
const YOUNG: [([f32; 2], f32, f32); 3] = [
    ([-1.05, -0.72], 0.36, 270.0),
    ([1.12, -0.60], 0.30, 100.0),
    ([0.55, -1.02], 0.22, 50.0),
];

pub struct AlienOrganicMonument;

impl CatalogueEntry for AlienOrganicMonument {
    fn slug(&self) -> &'static str {
        "alien_organic_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Spore Bloom"
    }
    fn description(&self) -> &'static str {
        "Flower of shell and flesh on a twined stem, the room owner's likeness held in its heart."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.6,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The stem: three strands twined round one another, and the rosette they
/// rise from.
fn stem() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (_, turn) in turns(3) {
        let mut strand = Vec::new();
        for i in 0..10 {
            let t = i as f32 / 9.0;
            let [x, y, z] = round(turn + TAU * 1.1 * t, 0.30 - 0.20 * t, 0.15 + 3.0 * t);
            strand.push([x, y, z + 0.18, 0.26 - 0.10 * t]);
        }
        parts.push(firm(vine(&strand, [10, 4], flesh())));
    }
    let leaf = [
        [0.20, 0.32, 0.05],
        [0.62, 0.95, 0.085],
        [1.12, 1.25, 0.085],
        [1.62, 1.05, 0.055],
        [1.95, 0.62, 0.0],
    ];
    for (i, turn) in turns(5) {
        parts.push(blade(turn + 0.3, &leaf, 5.4, [12, 6], either_shell(i)));
    }
    parts
}

/// The bloom: its flat heart, two rings of eight petals round it, and the
/// likeness in its frame of light.
fn bloom(did: &str) -> Vec<Generator> {
    let [x, y, z] = PANEL_AT;
    let heart = pad([1.04, 1.04, 0.10], [0.2, 0.2], [12, 32], flesh());
    let mut parts = vec![prim(solid(heart), [x, y, z + 0.13], id_quat())];
    // A petal's own up is the way it opens: laid to the front.
    let forward = quat_x(-FRAC_PI_2);
    for (behind, skin, long, shift) in [(0.26, shell(), 2.15, 0.0), (0.14, petal(), 2.02, 0.5)] {
        for (i, turn) in turns(8) {
            let g = if i % 2 == 1 { 1.06 } else { 0.94 };
            let run = [
                [0.55, -0.02, 0.05],
                [1.00 * g, -0.02, 0.108],
                [1.34 * g, 0.05, 0.108],
                [(1.34 + 0.52 * (long - 1.34)) * g, 0.17, 0.068],
                [long * 1.04 * g, 0.36, 0.0],
            ];
            let turn = turn + (shift + 0.5) * TAU / 8.0;
            let petal = blade(turn, &run, 5.88, [12, 6], skin.clone());
            parts.push(planted(petal, [x, y, z + behind], forward));
        }
    }
    for side in [-FRAME, FRAME] {
        let along = |i: usize| (i as f32 * 0.4 - 1.0) * FRAME;
        let upright = [0, 1, 2, 3, 4, 5].map(|i| [x + side, y + along(i), z, 0.045]);
        let level = [0, 1, 2, 3, 4, 5].map(|i| [x + along(i), y + side, z, 0.045]);
        parts.push(vine(&upright, [7, 3], faint_lamp()));
        parts.push(vine(&level, [7, 3], faint_lamp()));
        for up in [-FRAME, FRAME] {
            parts.push(bead([x + side, y + up, z - 0.02], 0.10, lamp()));
        }
    }
    parts.push(pfp_panel(did, PANEL, PANEL_AT));
    parts
}

fn build_tree(did: &str) -> Generator {
    let mut parts = skirt(MOUND, 10, 1.65, 0.14, 600);
    parts.extend(stem());
    parts.extend(bloom(did));
    for (i, ([x, z], size, phase)) in YOUNG.into_iter().enumerate() {
        let foot = [x, 0.10, z];
        let lean = up_along([x * 0.2, 1.0, z * 0.2]);
        let shape = [size, size * 2.4];
        let young = planted(egg(size, size * 2.4, 16, veined()), foot, lean);
        let young = breathing(young, 0.03, 4.5, phase);
        parts.push(if i == 0 {
            shining(young, Lamp::Beacon { over: 1.0 }, 0.8)
        } else {
            young
        });
        parts.extend(sepals(foot, lean, shape, 4, 5.0, x, shell()));
    }
    let mut monument = nest(mound(MOUND, 0.58, 10, 71, 28, creep()), parts);
    // Buried footing under the mound, so a bloom on a slope shows plinth,
    // not daylight, under its downhill edge.
    attach(&mut monument, footing(1.7, 1.7, [0.0, 0.0], 2.6));
    monument
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&AlienOrganicMonument, "did:plc:test");
    }
}
