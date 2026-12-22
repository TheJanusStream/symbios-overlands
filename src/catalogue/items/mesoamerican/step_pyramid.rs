//! Step pyramid - the Mesoamerican landmark. Five terraces of the city's
//! own order, painted and carved, a long stair with two feathered serpents
//! lying down its cheeks, and at the top a red temple under a roof comb with
//! the sun in it and a crest of quetzal feathers. The sacred fire burns
//! before its doors.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, boss, cushion, firm, footing, limb, nest, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Crest, SERPENT, serpent, sun};
use super::fx;
use super::masonry::{Stair, Tier, blaze, brazier};

/// The five terraces, bottom up: width, talud, tablero, and bosses across
/// the front.
const TERRACES: [(f32, f32, f32, usize); 5] = [
    (20.0, 1.65, 0.85, 8),
    (17.0, 1.60, 0.82, 7),
    (14.0, 1.55, 0.80, 6),
    (11.2, 1.50, 0.78, 5),
    (8.6, 1.45, 0.76, 4),
];
/// The temple on the top: its width, height and depth, and its middle on Z.
const CELLA: [f32; 3] = [6.5, 3.0, 4.8];
const CELLA_Z: f32 = 1.05;

pub struct StepPyramid;

impl CatalogueEntry for StepPyramid {
    fn slug(&self) -> &'static str {
        "step_pyramid"
    }
    fn name(&self) -> &'static str {
        "Step Pyramid"
    }
    fn description(&self) -> &'static str {
        "Painted pyramid of five terraces: two feathered serpents down its stair, a red temple, and the sun in the comb."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 18.0,
            min_spawn_dist: 60.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terraces, each on the one below.
fn terraces() -> [Tier; 5] {
    let mut sole = -0.3;
    TERRACES.map(|(width, talud, tablero, _)| {
        let tier = Tier {
            width,
            depth: width,
            sole,
            z: 0.0,
            talud,
            tablero,
            batter: 0.30,
        };
        sole = tier.top();
        tier
    })
}

/// The bosses on the front of terrace `i`, clear of the stair.
fn bosses(i: usize, tier: &Tier) -> Vec<Generator> {
    let half = tier.frame()[0] / 2.0;
    if half < 4.6 {
        return Vec::new();
    }
    let count = TERRACES[i].3;
    let side = count.div_ceil(2);
    (0..count)
        .map(|j| {
            let across = 3.6 + ((j % side) as f32 + 0.5) * (half - 3.9) / side as f32;
            let across = if j >= side { across } else { -across };
            let coat = [Coat::BluePaint, Coat::OchrePaint][(i + j) % 2];
            tier.boss(across, 0.23, coat)
        })
        .collect()
}

/// The stair up the front, its cheeks and the serpents that lie down them.
fn ascent(top: &Tier) -> Vec<Generator> {
    let front = top.front();
    let summit = top.top();
    let run = (summit - 0.1) * 0.98 + 0.05;
    let foot = front + 0.05 - run;
    let stair = Stair {
        foot: [0.0, 0.0, foot],
        run,
        rise: summit,
        steps: 30,
        width: 4.6,
        cheek: [0.80, 0.38],
        block: 0.95,
    };
    let mut parts = stair.build();
    for e in [-1.0, 1.0] {
        let path: Vec<[f32; 3]> = (0..15)
            .map(|i| {
                let t = i as f32 / 14.0;
                let z = front - 0.45 + (foot - front + 0.40) * t;
                let sway = t * TAU * 3.5;
                let rest = (z - foot) / (front - foot) * summit + 0.80;
                [
                    e * 2.68 + 0.17 * sway.sin(),
                    (rest + 0.07 * sway.cos()).max(0.62),
                    z,
                ]
            })
            .collect();
        parts.extend(serpent(&path, [0.12, 0.36], 11, SERPENT, 1.45));
        // The stone its head lies on.
        parts.push(firm(battered(
            [1.7, 0.55, 2.2],
            [e * 2.72, -0.30, foot - 0.75],
            [0.06; 2],
            0.06,
            Coat::Stone,
        )));
    }
    parts
}

/// The temple: red walls on a lime foot, three doors, a blue frieze.
fn temple(summit: f32) -> Vec<Generator> {
    let [w, h, d] = CELLA;
    let front = CELLA_Z - d / 2.0;
    let mut parts = vec![
        firm(battered(
            CELLA,
            [0.0, summit - 0.05, CELLA_Z],
            [0.04; 2],
            0.08,
            Coat::Red,
        )),
        firm(battered(
            [w + 0.26, 0.42, d + 0.26],
            [0.0, summit - 0.05, CELLA_Z],
            [0.02; 2],
            0.05,
            Coat::Lime,
        )),
        cushion(
            [0.72, 1.22, 0.16],
            [0.22; 2],
            [8, 16],
            [0.0, summit + 1.15, front + 0.05],
            Coat::Dark,
        ),
        worn(
            [2.70, 0.36, 0.46],
            0.05,
            [0.0, summit + 2.52, front - 0.07],
            Coat::Lime,
        ),
        worn(
            [w + 0.34, 0.20, d + 0.34],
            0.04,
            [0.0, summit + h - 0.10, CELLA_Z],
            Coat::Lime,
        ),
        slab(
            [w + 0.10, 1.0, d + 0.10],
            [0.0, summit + h + 0.45, CELLA_Z],
            Coat::CarvedBlue,
        ),
        firm(worn(
            [w + 0.46, 0.26, d + 0.46],
            0.05,
            [0.0, summit + h + 1.02, CELLA_Z],
            Coat::Lime,
        )),
    ];
    for x in [-2.1, 2.1] {
        parts.push(cushion(
            [0.44, 0.92, 0.14],
            [0.22; 2],
            [8, 16],
            [x, summit + 1.02, front + 0.05],
            Coat::Dark,
        ));
    }
    for e in [-1.0, 1.0] {
        let x = e * 0.98;
        parts.push(worn(
            [0.34, 2.45, 0.34],
            0.05,
            [x, summit + 1.20, front - 0.06],
            Coat::Lime,
        ));
        for (up, coat) in [(1.7, Coat::BluePaint), (1.0, Coat::OchrePaint)] {
            parts.push(boss(
                [0.13, 0.13, 0.07],
                [6, 12],
                [x, summit + up, front - 0.24],
                coat,
            ));
        }
    }
    for i in 0..6 {
        parts.push(boss(
            [0.25, 0.25, 0.08],
            [6, 14],
            [-2.75 + 1.1 * i as f32, summit + h + 0.45, front - 0.03],
            [Coat::OchrePaint, Coat::LimePaint][i % 2],
        ));
    }
    parts
}

/// The comb on the temple's roof: an open frame with the sun in it, a scroll
/// either side and the crest over it.
fn comb(roof: f32) -> Vec<Generator> {
    const Z: f32 = CELLA_Z + 0.35;
    let mut parts = vec![firm(worn(
        [5.6, 0.55, 0.95],
        0.05,
        [0.0, roof + 0.25, Z],
        Coat::Red,
    ))];
    for e in [-1.0, 1.0] {
        parts.push(battered(
            [0.62, 3.6, 0.72],
            [e * 2.25, roof + 0.45, Z],
            [0.10; 2],
            0.06,
            Coat::Red,
        ));
        parts.push(worn(
            [0.52, 2.9, 0.62],
            0.05,
            [e * 1.42, roof + 1.95, Z + 0.02],
            Coat::BluePaint,
        ));
        for i in 0..3 {
            parts.push(worn(
                [1.0, 0.28, 0.56],
                0.04,
                [e * 1.85, roof + 1.05 + 1.05 * i as f32, Z],
                Coat::Lime,
            ));
        }
        let scroll = [
            [e * 2.55, roof + 0.9, Z, 0.17],
            [e * 3.05, roof + 1.15, Z, 0.17],
            [e * 3.25, roof + 1.7, Z, 0.15],
            [e * 2.95, roof + 2.05, Z, 0.12],
            [e * 2.70, roof + 1.80, Z, 0.08],
            [e * 2.85, roof + 1.60, Z, 0.04],
        ];
        parts.push(limb(&scroll, [9, 4], Coat::Teal));
    }
    parts.push(worn(
        [5.1, 0.45, 0.86],
        0.05,
        [0.0, roof + 4.05, Z],
        Coat::Lime,
    ));
    parts.push(worn(
        [3.8, 0.34, 0.74],
        0.05,
        [0.0, roof + 4.42, Z],
        Coat::Red,
    ));
    parts.extend(sun([0.0, roof + 2.35, Z - 0.42], 1.12));
    let tall = Crest {
        at: [0.0, roof + 4.40, Z],
        hub: 0.12,
        feathers: 11,
        long: 1.85,
        half: 0.22,
        spread: 1.18,
        bend: 0.10,
    };
    parts.extend(tall.of(&[Coat::Green, Coat::Green, Coat::Teal]));
    let short = Crest {
        at: [0.0, roof + 4.45, Z - 0.12],
        hub: 0.10,
        feathers: 7,
        long: 1.05,
        half: 0.17,
        spread: 1.0,
        bend: 0.06,
    };
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts
}

/// The sacred fire before the temple, and a brazier behind either cheek of
/// the stair.
fn fires(summit: f32) -> Vec<Generator> {
    let hearth = [0.0, summit - 0.02, -2.75];
    let mut parts = brazier(hearth, 1.45, Some(Lamp::Fire { over: 2.0 }));
    parts.extend(blaze(hearth, 1.45, 0x5AC0_F1E0));
    for e in [-1.0, 1.0] {
        parts.extend(brazier([e * 3.35, summit - 0.02, -3.35], 0.95, None));
    }
    parts
}

fn build_tree() -> Generator {
    let tiers = terraces();
    let summit = tiers[4].top();
    let mut parts = Vec::new();
    for (i, tier) in tiers.iter().enumerate() {
        parts.extend(tier.build());
        parts.extend(bosses(i, tier));
    }
    let base = parts.remove(0);
    parts.extend(ascent(&tiers[4]));
    parts.extend(temple(summit));
    parts.extend(comb(summit + CELLA[1] + 1.10));
    parts.extend(fires(summit));
    let mut pyramid = nest(base, parts);
    // Buried footings under the base course and under the stair, which
    // reaches the ground well before it.
    attach(&mut pyramid, tiers[0].footing(18.0));
    attach(&mut pyramid, footing(6.0, 5.4, [0.0, -12.35], 18.0));
    pyramid.audio = fx::ritual_drum();
    pyramid
}
