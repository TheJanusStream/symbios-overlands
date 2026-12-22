//! Pod cluster - an Alien-Organic secondary. The colony's clutch: in the
//! middle one pod has opened, its petals laid back round the beating heart
//! it held, and five more stand round it on bent necks in cups of shell,
//! with the smallest of the brood at their feet.
//!
//! The heart lights the clutch rose at night.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{attach, footing_disc, id_quat, lathe, nest, prim, solid};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use std::f32::consts::TAU;

use super::fx;
use super::growth::{
    bead, blade, breathing, brood, creep, egg, either_shell, firm, flesh, lamp, lump, mound, petal,
    planted, round, sepals, shell, shining, skirt, step, turns, up_along, veined, vine,
};

/// Spacing circle the settlement keeps round the clutch.
const CLEARANCE: f32 = 5.0;

/// The mound: its radius and height.
const MOUND: [f32; 2] = [1.75, 0.62];

/// A pod on its neck: which way it stands from the middle and how far, its
/// radius and height, how high its neck lifts it, how far it leans out, and
/// whether its skin has thinned enough to show its veins.
struct Pod {
    turn: f32,
    out: f32,
    size: [f32; 2],
    neck: f32,
    lean: f32,
    ripe: bool,
}

const fn pod(turn: f32, out: f32, size: [f32; 2], neck: f32, lean: f32, ripe: bool) -> Pod {
    Pod {
        turn,
        out,
        size,
        neck,
        lean,
        ripe,
    }
}

const PODS: [Pod; 5] = [
    pod(0.35, 1.75, [0.50, 1.42], 0.75, 0.30, true),
    pod(1.55, 1.85, [0.42, 1.20], 0.45, 0.34, false),
    pod(2.75, 1.70, [0.54, 1.55], 1.00, 0.26, true),
    pod(3.85, 1.85, [0.40, 1.12], 0.38, 0.36, true),
    pod(5.15, 1.80, [0.47, 1.32], 0.62, 0.30, false),
];

pub struct PodCluster;

impl CatalogueEntry for PodCluster {
    fn slug(&self) -> &'static str {
        "pod_cluster"
    }
    fn name(&self) -> &'static str {
        "Pod Cluster"
    }
    fn description(&self) -> &'static str {
        "Clutch of veined pods on bent necks round one that has opened on its beating heart."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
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
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The one that has opened: a cup of flesh, its petals laid back over the
/// shell that held it, and the heart in it among its feelers.
fn opened() -> Vec<Generator> {
    let foot = [0.0, 0.42, 0.0];
    let cup = [
        (0.0, 0.0),
        (0.62, 0.05),
        (0.86, 0.40),
        (0.92, 0.85),
        (0.80, 1.22),
        (0.70, 1.30),
        (0.62, 1.24),
        (0.70, 0.88),
        (0.55, 0.62),
        (0.0, 0.55),
    ];
    let mut parts = vec![prim(solid(lathe(&cup, 28, true, petal())), foot, id_quat())];
    for (i, turn) in turns(6) {
        let g = 1.0 + 0.10 * (i % 2) as f32;
        let laid_back = [
            [0.72, 1.05, 0.050],
            [0.92, 1.42 * g, 0.075],
            [1.22, 1.72 * g, 0.070],
            [1.52, 1.76 * g, 0.045],
            [1.74, 1.58 * g, 0.0],
        ];
        let sepal = [
            [0.30, 0.05, 0.06],
            [0.93, 0.20, 0.11],
            [1.08, 0.68, 0.095],
            [1.02, 1.10, 0.06],
            [1.18, 1.42, 0.0],
        ];
        for part in [
            blade(turn, &laid_back, 4.6, [12, 6], petal()),
            blade(turn + TAU / 12.0, &sepal, 4.6, [12, 6], shell()),
        ] {
            parts.push(planted(part, foot, id_quat()));
        }
    }
    let heart = lump([0.0, 1.68, 0.0], [0.56, 0.50, 0.56], [14, 22], veined());
    let heart = breathing(heart, 0.05, 4.0, 0.0);
    parts.push(shining(heart, Lamp::Beacon { over: 2.4 }, 0.9));
    for (i, turn) in turns(7) {
        let up = 0.1 * (i % 2) as f32;
        let feeler = [
            (0.58, 1.55, 0.022),
            (0.66, 2.05, 0.018),
            (0.82, 2.36 + up, 0.0),
        ]
        .map(|(out, y, thick)| {
            let [x, y, z] = round(turn, out, y);
            [x, y, z, thick]
        });
        parts.push(vine(&feeler, [6, 4], petal()));
        parts.push(bead(round(turn, 0.82, 2.38 + up), 0.05, lamp()));
    }
    parts
}

/// A pod in its cup of shell, on the neck that grew it, `phase` degrees
/// into its breath.
fn on_its_neck(pod: &Pod, phase: f32) -> Vec<Generator> {
    let Pod {
        turn, out, neck, ..
    } = *pod;
    let [radius, height] = pod.size;
    let foot = round(turn, out, 0.18 + neck);
    let stem = [
        (0.55 * out, 0.20, 0.20),
        (0.95 * out, 0.22 + neck * 0.25, 0.15),
        (0.99 * out, 0.16 + neck * 0.7, 0.15),
        (out + 0.03, 0.26 + neck, 0.22),
    ]
    .map(|(out, y, thick)| {
        let [x, y, z] = round(turn, out, y);
        [x, y, z, thick]
    });
    let lean = up_along(round(turn, pod.lean, 1.0));
    let skin = if pod.ripe { veined() } else { petal() };
    let body = planted(egg(radius, height, 22, skin), foot, lean);
    let mut parts = vec![
        firm(vine(&stem, [9, 4], flesh())),
        breathing(body, 0.025, 4.8, phase),
    ];
    let shells = either_shell(pod.ripe as usize);
    parts.extend(sepals(foot, lean, pod.size, 5, 5.0, turn, shells));
    parts
}

fn build_tree() -> Generator {
    let mut parts = skirt(MOUND, 13, 1.62, 0.17, 200);
    parts.extend(opened());
    for (i, pod) in PODS.iter().enumerate() {
        parts.extend(on_its_neck(pod, 72.0 * i as f32));
    }
    for (i, turn) in turns(9) {
        let a = turn + 0.15;
        let size = 0.22 + 0.05 / 3.0 * ((i * 7) % 4) as f32;
        let skin = match i % 3 {
            0 => brood(),
            1 => veined(),
            _ => petal(),
        };
        parts.push(planted(
            egg(size * 0.72, size * 2.0, 14, skin),
            round(a, 2.28 + 0.22 * step(i, 5, 3, 1.0), 0.02),
            up_along([0.2 * (a * 3.0).cos(), 1.0, 0.2 * (a * 5.0).sin()]),
        ));
    }
    let mut clutch = nest(mound(MOUND, 0.60, 12, 31, 34, creep()), parts);
    // Buried footing under the mound, so a clutch on a slope shows plinth,
    // not daylight, under its downhill edge.
    attach(&mut clutch, footing_disc(1.0, CLEARANCE));
    attach(&mut clutch, fx::spore_drift([0.0, 1.0, 0.0], 0x0A11_9012));
    clutch.audio = fx::bio_pulse();
    clutch
}
