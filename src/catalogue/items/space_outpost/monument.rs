//! Owner Crew Marker - the Space-Outpost identity monument (#975). The bust
//! of an astronaut, three times life size, on a six-sided plinth with
//! flowers round it. The triple stripe runs over the helmet, and in the
//! golden frame of its visor is the picture of the room's owner.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, drum, firm, footing_disc, hoop, limb, nest, pfp_panel, plus,
    quat_x, quat_y, round, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::Garden;
use super::pictures::Picture;
use super::shells::{lying_x, rod, strap};

/// The portrait's side, the height of its middle, and its plane.
const PANEL: f32 = 1.6;
const EYE: f32 = 3.02;
const FACE: f32 = -1.70;
/// The helmet's radius and its middle.
const HELMET: f32 = 1.74;
const MIDDLE: [f32; 3] = [0.0, EYE, 0.12];
/// The top of the plinth.
const PLINTH: f32 = 0.55;

pub struct SpaceOutpostMonument;

impl CatalogueEntry for SpaceOutpostMonument {
    fn slug(&self) -> &'static str {
        "space_outpost_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Crew Marker"
    }
    fn description(&self) -> &'static str {
        "A giant astronaut's bust among flowers: in the golden visor of its helmet one sees who lives here."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SpaceOutpost]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// A closed loop with round corners in a plane that looks to the front.
fn loop_round(half: f32, z: f32, thick: f32, coat: Coat) -> Generator {
    let near = half - 0.30;
    let mut run = vec![[0.0, -half]];
    for [x, y] in [[1.0, -1.0], [1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0]] {
        let turn = f32::atan2(y, x);
        for by in [-0.25 * PI, 0.0, 0.25 * PI] {
            run.push([
                x * near + 0.30 * (turn + by).cos(),
                y * near + 0.30 * (turn + by).sin(),
            ]);
        }
    }
    run.push([0.0, -half]);
    let stations: Vec<[f32; 4]> = run
        .into_iter()
        .map(|[x, y]| [x, EYE + y, z, thick])
        .collect();
    limb(&stations, [8, 3], coat)
}

/// The visor: a deep golden frame, a dark field, the picture before it.
fn visor(did: &str) -> Vec<Generator> {
    let deep = |side: f32, long: f32, front: f32, coat: Coat| {
        // A box whose upright edges are worn round, laid on its back.
        tipped(
            worn(
                [side, long, side],
                0.28,
                [0.0, EYE, front + long / 2.0],
                coat,
            ),
            quat_x(FRAC_PI_2),
        )
    };
    vec![
        deep(2.18, 0.90, FACE + 0.22, Coat::White),
        deep(1.98, 0.90, FACE + 0.10, Coat::Gold),
        firm(slab(
            [PANEL + 0.12, PANEL + 0.12, 0.10],
            [0.0, EYE, FACE + 0.085],
            Coat::Navy,
        )),
        pfp_panel(did, PANEL, [0.0, EYE, FACE]),
        loop_round(1.10, FACE + 0.26, 0.075, Coat::Orange),
        loop_round(0.93, FACE + 0.05, 0.085, Coat::Gold),
    ]
}

/// The helmet with its stripe, its ear pieces and its aerial.
fn helmet() -> Vec<Generator> {
    let mut parts = vec![
        firm(boss([HELMET; 3], [20, 36], MIDDLE, Coat::White)),
        hoop([1.30, 0.15], [8, 36], [0.0, EYE - 1.42, 0.12], Coat::Silver),
        hoop([1.40, 0.10], [8, 36], [0.0, EYE - 1.60, 0.12], Coat::Orange),
    ];
    // The stripe from the visor over the crown and down the nape.
    for (x, wide, coat) in [
        (-0.27, 0.13, Coat::Amber),
        (0.0, 0.30, Coat::Orange),
        (0.27, 0.13, Coat::Red),
    ] {
        let level = (HELMET * HELMET - x * x).sqrt() + 0.012;
        const STEPS: usize = 12;
        let at = |i: usize| {
            let a = 0.68 * PI - 0.98 * PI * i as f32 / STEPS as f32;
            // Counted from the back's level up over the crown to the front.
            [x, a.sin(), -a.cos()]
        };
        for i in 0..STEPS {
            let [a, b] = [at(i), at(i + 1)];
            let mid = [0.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
            let put = |v: [f32; 3]| plus(MIDDLE, [v[0], level * v[1], level * v[2]]);
            parts.push(strap(
                put(a),
                put(b),
                mid,
                [wide + 0.002 * (i % 2) as f32, 0.034],
                coat,
            ));
        }
    }
    for e in [-1.0, 1.0] {
        let ear = [e * (HELMET - 0.06), EYE - 0.02, 0.12];
        parts.push(tipped(drum(0.56, 0.40, 28, ear, Coat::White), lying_x()));
        parts.push(tipped(drum(0.42, 0.52, 28, ear, Coat::Orange), lying_x()));
        parts.push(tipped(drum(0.24, 0.60, 24, ear, Coat::Amber), lying_x()));
    }
    // The aerial on its left ear, a red lamp at its tip.
    let foot = [HELMET + 0.06, EYE + 0.30, 0.12];
    parts.push(rod(
        foot,
        [foot[0] + 0.12, EYE + 2.25, 0.30],
        0.030,
        Coat::Silver,
    ));
    parts.push(drum(
        0.075,
        0.26,
        12,
        plus(foot, [0.01, 0.02, 0.0]),
        Coat::Red,
    ));
    parts.push(lit(
        boss(
            [0.115; 3],
            [10, 14],
            [foot[0] + 0.125, EYE + 2.33, 0.31],
            Coat::Signal,
        ),
        Lamp::Beacon { over: 5.0 },
    ));
    parts
}

/// The shoulders of the suit, its harness and its badge.
fn bust() -> Vec<Generator> {
    let mut parts = vec![
        firm(cushion(
            [1.92, 0.78, 1.10],
            [0.75, 0.85],
            [14, 32],
            [0.0, PLINTH + 0.40, 0.16],
            Coat::Orange,
        )),
        cut_round(
            &[
                (0.0, 0.0),
                (1.42, 0.0),
                (1.42, 0.16),
                (1.30, 0.30),
                (0.0, 0.30),
            ],
            32,
            [0.0, EYE - 1.86, 0.12],
            Coat::White,
        ),
    ];
    parts.extend(Picture::Planet.plate(
        [0.62, PLINTH + 0.36, -0.80],
        quat_x(0.10),
        0.52,
        Coat::Navy,
    ));
    // The box on its chest, with a hose to each side.
    parts.push(worn(
        [0.74, 0.44, 0.24],
        0.05,
        [-0.42, PLINTH + 0.30, -0.90],
        Coat::White,
    ));
    for (i, coat) in [Coat::Red, Coat::Amber, Coat::Sky].into_iter().enumerate() {
        parts.push(slab(
            [0.13, 0.13, 0.05],
            [-0.62 + 0.20 * i as f32, PLINTH + 0.38, -1.022],
            coat,
        ));
    }
    parts.push(slab(
        [0.52, 0.05, 0.04],
        [-0.42, PLINTH + 0.20, -1.021],
        Coat::Navy,
    ));
    parts.push(limb(
        &[
            [-0.74, PLINTH + 0.30, -0.88, 0.055],
            [-1.16, PLINTH + 0.36, -0.92, 0.055],
            [-1.30, PLINTH + 0.74, -0.76, 0.055],
            [-1.16, PLINTH + 0.98, -0.52, 0.055],
        ],
        [10, 4],
        Coat::Silver,
    ));
    // What it carries on its back.
    parts.push(firm(worn(
        [1.90, 1.55, 0.60],
        0.14,
        [0.0, PLINTH + 0.72, 1.32],
        Coat::White,
    )));
    parts.push(slab(
        [1.93, 0.10, 0.62],
        [0.0, PLINTH + 0.86, 1.32],
        Coat::Amber,
    ));
    parts.push(slab(
        [1.932, 0.20, 0.622],
        [0.0, PLINTH + 0.66, 1.32],
        Coat::Orange,
    ));
    parts.push(slab(
        [1.93, 0.10, 0.62],
        [0.0, PLINTH + 0.46, 1.32],
        Coat::Red,
    ));
    parts.extend(Picture::Rocket.plate([0.0, PLINTH + 1.17, 1.61], quat_y(PI), 0.50, Coat::Navy));
    parts
}

fn build_tree(did: &str) -> Generator {
    let plinth = firm(cut_round(
        &[
            (0.0, 0.0),
            (2.22, 0.0),
            (2.22, PLINTH - 0.06),
            (2.16, PLINTH),
            (0.0, PLINTH),
        ],
        6,
        [0.0; 3],
        Coat::Printed,
    ));
    let mut parts = vec![
        footing_disc(1.85, 2.5),
        cut_round(
            &[(0.0, 0.40), (2.255, 0.40), (2.255, 0.49), (0.0, 0.49)],
            6,
            [0.0; 3],
            Coat::White,
        ),
    ];
    parts.extend(bust());
    parts.extend(helmet());
    parts.extend(visor(did));
    // Flowers along the plinth's front edges.
    let mut green = Garden::new(191);
    for i in 0..9 {
        let turn = -FRAC_PI_2 + 0.265 * (i as f32 - 4.0);
        let foot = round(turn, 1.78, PLINTH - 0.01);
        if i % 2 == 0 {
            green.rosette(foot, 0.34, [Coat::Leaf, Coat::Fresh]);
        } else {
            green.flower(foot, 0.42, [Coat::Amber, Coat::Blossom][(i / 2) % 2]);
        }
    }
    parts.extend(green.grown());
    nest(plinth, bind(parts))
}
