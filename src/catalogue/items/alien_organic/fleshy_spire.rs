//! Fleshy spire - an Alien-Organic secondary that leads a settlement. Three
//! strands of muscle wound round a core of light, shell shelves climbing
//! them like a bracket fungus, lit from below, and at the top a claw of
//! petals open round a breathing star.
//!
//! The star lights the ground from 8 m up, so the spire finds its colony
//! at night.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, footing_disc, id_quat, lathe, nest, prim, quat_mul, quat_y, quat_z,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::fx;
use super::growth::{
    Veins, bead, blade, breathing, creep, either_shell, faint_lamp, firm, flesh, lamp, lump, mound,
    petal, planted, round, seams, shell, shining, skirt, turns, vine,
};

/// Spacing circle the settlement keeps round the spire.
const CLEARANCE: f32 = 5.0;

const MOUND: [f32; 2] = [1.55, 0.62];
/// How high the strands climb, and how often they wind round on the way.
const HEIGHT: f32 = 6.9;
const WINDS: f32 = 1.55;
/// Where the crown stands.
const CROWN: f32 = HEIGHT + 0.05;

/// How far from the axis a strand's middle runs, `t` of the way up.
fn girth(t: f32) -> f32 {
    0.70 * (1.0 - t).powf(1.1) + 0.25
}

pub struct FleshySpire;

impl CatalogueEntry for FleshySpire {
    fn slug(&self) -> &'static str {
        "fleshy_spire"
    }
    fn name(&self) -> &'static str {
        "Fleshy Spire"
    }
    fn description(&self) -> &'static str {
        "Three strands of muscle wound round a core of light, a claw of petals open round a star on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The three strands and the light between them.
fn trunk() -> Vec<Generator> {
    let core = [
        (0.72, 0.10),
        (0.62, 1.2),
        (0.50, 2.4),
        (0.42, 3.6),
        (0.34, 4.8),
        (0.27, 6.0),
        (0.24, HEIGHT),
    ];
    let mut parts = vec![prim(
        lathe(&core, 16, true, seams()),
        [0.0, 0.1, 0.0],
        id_quat(),
    )];
    for (_, turn) in turns(3) {
        let mut strand = Vec::new();
        for i in 0..15 {
            let t = i as f32 / 14.0;
            let [x, y, z] = round(turn + TAU * WINDS * t, girth(t), 0.05 + HEIGHT * t);
            strand.push([x, y, z, 0.46 * (1.0 - t).powf(0.8) + 0.135]);
        }
        parts.push(firm(vine(&strand, [12, 4], flesh())));
    }
    parts
}

/// The shelves, each a lens of shell with its light on its underside.
fn shelves() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..11 {
        let t = 0.10 + 0.074 * i as f32;
        let turn = TAU * (0.17 + WINDS * t + 0.335 * i as f32);
        let size = 1.25 * (1.0 - t) + 0.42;
        let out = girth(t) + 0.10 * (1.0 - t) + size * 0.36;
        let y = HEIGHT * t + 0.25;
        let tilt = quat_mul(quat_y(-turn), quat_z(0.16));
        for (half, drop, mesh, skin) in [
            ([0.70, 0.13, 0.66], 0.0, [8, 20], either_shell(i)),
            ([0.62, 0.10, 0.58], 0.075, [6, 18], faint_lamp()),
        ] {
            let shelf = lump([0.0; 3], half.map(|h| h * size), mesh, skin);
            parts.push(planted(shelf, round(turn, out, y - size * drop), tilt));
        }
    }
    parts
}

/// The crown: a cup, seven petals of shell lined with flesh, a feeler
/// hanging between every two, and the star.
fn crown() -> Vec<Generator> {
    let cup = [
        (0.30, -0.25),
        (0.46, 0.0),
        (0.52, 0.22),
        (0.40, 0.40),
        (0.0, 0.44),
    ];
    let mut parts = vec![prim(
        lathe(&cup, 18, true, petal()),
        [0.0, CROWN, 0.0],
        id_quat(),
    )];
    for (i, turn) in turns(7) {
        let g = 1.0 + 0.12 * (i % 2) as f32;
        let claw = [
            [0.26, CROWN - 0.18, 0.06],
            [0.78, CROWN + 0.12, 0.085],
            [1.10 * g, CROWN + 0.72, 0.075],
            [1.06 * g, CROWN + 1.40 * g, 0.045],
            [0.74, CROWN + 1.98 * g, 0.0],
        ];
        parts.push(blade(turn, &claw, 4.2, [12, 6], shell()));
        let lining = [
            [0.30, CROWN, 0.04],
            [0.74, CROWN + 0.24, 0.055],
            [0.99 * g, CROWN + 0.76, 0.045],
            [0.95 * g, CROWN + 1.30 * g, 0.0],
        ];
        parts.push(blade(turn, &lining, 4.6, [10, 6], petal()));
        let hang = 0.3 * (i % 2) as f32;
        let feeler = [
            (0.55, 0.05, 0.035),
            (1.00, -0.10, 0.028),
            (1.18, -0.75, 0.02),
            (1.12, -1.45 - hang, 0.012),
        ]
        .map(|(out, up, thick)| {
            let [x, y, z] = round(turn + TAU / 14.0, out, CROWN + up);
            [x, y, z, thick]
        });
        parts.push(vine(&feeler, [6, 4], petal()));
        let end = round(turn + TAU / 14.0, 1.12, CROWN - 1.50 - hang);
        parts.push(bead(end, 0.085, lamp()));
    }
    let star = lump(
        [0.0, CROWN + 0.98, 0.0],
        [0.56, 0.62, 0.56],
        [14, 22],
        Veins::STAR.material(),
    );
    let star = breathing(star, 0.06, 5.0, 0.0);
    parts.push(shining(star, Lamp::Beacon { over: 7.0 }, 0.0));
    parts
}

fn build_tree() -> Generator {
    let mut parts = skirt(MOUND, 12, 1.75, 0.19, 240);
    parts.extend(trunk());
    parts.extend(shelves());
    parts.extend(crown());
    let mut spire = nest(mound(MOUND, 0.60, 11, 37, 32, creep()), parts);
    // Buried footing under the mound, so a spire on a slope shows plinth,
    // not daylight, under its downhill edge.
    attach(&mut spire, footing_disc(0.9, CLEARANCE));
    spire.audio = fx::eerie_whine();
    spire
}
