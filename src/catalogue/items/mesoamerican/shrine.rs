//! Shrine - a Mesoamerican secondary. A small sanctum in the Chenes manner:
//! its whole front is the face of an earth monster, with scrolled eyes, a
//! curled nose and a row of teeth, and its door is the mouth. It stands on
//! one painted terrace, copal smoking before it, under a steep palm roof.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, battered, boss, cushion, firm, id_quat, limb, nest, quat_x, tooth, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Crest, SERPENT, SerpentHead, flare};
use super::fx;
use super::masonry::{Stair, Tier, brazier, palm_roof};

/// The terrace it stands on.
const TERRACE: Tier = Tier {
    width: 6.0,
    depth: 6.0,
    sole: -0.35,
    z: 0.0,
    talud: 0.80,
    tablero: 0.62,
    batter: 0.18,
};
/// The sanctum's width, height and depth, and the middle of it on Z.
const CELLA: [f32; 3] = [4.2, 2.55, 3.4];
const CELLA_Z: f32 = 0.25;
/// Its front wall.
const FRONT: f32 = CELLA_Z - CELLA[2] / 2.0;

pub struct Shrine;

impl CatalogueEntry for Shrine {
    fn slug(&self) -> &'static str {
        "shrine"
    }
    fn name(&self) -> &'static str {
        "Shrine"
    }
    fn description(&self) -> &'static str {
        "Small shrine whose front is a monster's face, its door the mouth, under a steep palm roof wreathed in copal smoke."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terrace's bosses, seven to a side, and the stair with a serpent's
/// head at the foot of either cheek.
fn approach() -> Vec<Generator> {
    const RADIUS: f32 = 0.105;
    let [w, d] = TERRACE.frame();
    let y = TERRACE.top() - TERRACE.tablero / 2.0;
    let mut parts = Vec::new();
    for i in 0..7 {
        let along = (i as f32 + 0.5) / 7.0 - 0.5;
        let coat = [Coat::BluePaint, Coat::OchrePaint][i % 2];
        parts.push(TERRACE.boss(along * (w - 0.6), RADIUS, coat));
        for e in [-1.0, 1.0] {
            parts.push(boss(
                [0.06, RADIUS, RADIUS],
                [6, 12],
                [e * (w / 2.0 - 0.07), y, along * (d - 0.6)],
                coat,
            ));
        }
    }
    let stair = Stair {
        foot: [0.0, 0.0, -3.72],
        run: 1.37,
        rise: TERRACE.top(),
        steps: 5,
        width: 2.1,
        cheek: [0.36, 0.20],
        block: 0.40,
    };
    parts.extend(stair.build());
    let head = SerpentHead { ruff: 7, ..SERPENT };
    for e in [-1.0, 1.0] {
        parts.extend(head.at([e * 1.21, 0.167, -3.82], id_quat(), 0.62));
    }
    parts
}

/// Lime walls on a red foot, leaning in a little, under a carved frieze
/// between two red cords.
fn cella() -> Vec<Generator> {
    let [w, h, d] = CELLA;
    let y = TERRACE.top();
    let mut parts = vec![
        firm(battered(
            [w + 0.25, 0.34, d + 0.25],
            [0.0, y, CELLA_Z],
            [0.02; 2],
            0.05,
            Coat::Red,
        )),
        firm(battered(
            CELLA,
            [0.0, y, CELLA_Z],
            [0.05; 2],
            0.10,
            Coat::Lime,
        )),
        worn(
            [w + 0.10, 0.52, d + 0.10],
            0.04,
            [0.0, y + h - 0.12, CELLA_Z],
            Coat::CarvedBlue,
        ),
    ];
    for up in [-0.40, 0.17] {
        parts.push(worn(
            [w + 0.32, 0.13, d + 0.32],
            0.04,
            [0.0, y + h + up, CELLA_Z],
            Coat::RedPaint,
        ));
    }
    parts
}

/// One scrolled eye of the monster, on the side `e`.
fn eye([x, y, z]: [f32; 3], r: f32, e: f32) -> [Generator; 4] {
    let brow = [
        [x - r * 1.35, y + r * 0.75, z - 0.03, 0.05],
        [x - r * 0.6, y + r * 1.18, z - 0.06, 0.075],
        [x + r * 0.4, y + r * 1.20, z - 0.06, 0.075],
        [x + r * 1.35, y + r * 0.70, z - 0.03, 0.05],
    ];
    [
        cushion(
            [r * 1.25, r, 0.07],
            [0.35; 2],
            [8, 14],
            [x, y, z],
            Coat::BluePaint,
        ),
        cushion(
            [r * 0.80, r * 0.62, 0.06],
            [0.8; 2],
            [8, 14],
            [x, y, z - 0.045],
            Coat::LimePaint,
        ),
        boss(
            [r * 0.36, r * 0.36, 0.05],
            [8, 12],
            [x + e * r * 0.05, y - r * 0.12, z - 0.085],
            Coat::Obsidian,
        ),
        limb(&brow, [8, 3], Coat::RedPaint),
    ]
}

/// The monster's face round the door.
fn monster() -> Vec<Generator> {
    let at = |x: f32, up: f32, out: f32| [x, TERRACE.top() + up, FRONT - out];
    let on = |x: f32, up: f32, out: f32, thick: f32| {
        let [x, y, z] = at(x, up, out);
        [x, y, z, thick]
    };
    let mut parts = vec![
        cushion(
            [0.66, 1.02, 0.16],
            [0.35, 0.30],
            [10, 16],
            at(0.0, 0.92, -0.02),
            Coat::Dark,
        ),
        limb(
            &[
                on(-0.80, 0.05, 0.06, 0.15),
                on(-0.84, 0.65, 0.05, 0.16),
                on(-0.80, 1.25, 0.04, 0.17),
                on(-0.56, 1.72, 0.05, 0.18),
                on(0.0, 1.86, 0.07, 0.19),
                on(0.56, 1.72, 0.05, 0.18),
                on(0.80, 1.25, 0.04, 0.17),
                on(0.84, 0.65, 0.05, 0.16),
                on(0.80, 0.05, 0.06, 0.15),
            ],
            [10, 4],
            Coat::RedPaint,
        ),
        // Its nose, curled up over the lintel.
        limb(
            &[
                on(0.0, 2.02, 0.02, 0.13),
                on(0.0, 1.98, 0.22, 0.12),
                on(0.0, 2.10, 0.42, 0.10),
                on(0.0, 2.28, 0.44, 0.065),
                on(0.0, 2.32, 0.32, 0.03),
            ],
            [9, 4],
            Coat::BluePaint,
        ),
    ];
    for (x, long) in [(0.45_f32, 0.30), (0.27, 0.22), (0.09, 0.20)] {
        for x in [-x, x] {
            let up = 1.70 - long / 2.0 - x.abs() * 0.12;
            parts.push(tooth(0.075, long, 8, at(x, up, 0.12), Coat::Bone));
        }
    }
    for e in [-1.0, 1.0] {
        let tusk = [
            on(e * 0.62, 0.10, 0.18, 0.075),
            on(e * 0.60, 0.30, 0.24, 0.055),
            on(e * 0.50, 0.44, 0.22, 0.012),
        ];
        parts.push(limb(&tusk, [8, 3], Coat::Bone));
        parts.extend(eye(at(e * 1.18, 1.42, 0.02), 0.30, e));
        parts.push(flare(
            at(e * 1.55, 0.72, -0.02),
            quat_x(-FRAC_PI_2),
            [0.24, 0.13],
            Coat::OchrePaint,
        ));
        parts.push(boss(
            [0.09, 0.09, 0.06],
            [8, 12],
            at(e * 1.55, 0.72, 0.06),
            Coat::Jade,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let top = TERRACE.top();
    let [w, h, d] = CELLA;
    let mut terrace = TERRACE.build();
    let base = terrace.remove(0);
    let mut parts = terrace;
    parts.extend(approach());
    parts.extend(cella());
    parts.extend(monster());
    let eaves = [0.0, top + h + 0.12, CELLA_Z];
    parts.extend(palm_roof([w + 1.3, 2.5, d + 1.3], eaves, 5));
    let crest = Crest {
        at: [0.0, top + h + 2.60, CELLA_Z],
        hub: 0.05,
        feathers: 7,
        long: 0.95,
        half: 0.12,
        spread: 1.05,
        bend: 0.0,
    };
    parts.extend(crest.of(&[Coat::Green, Coat::Teal, Coat::Scarlet]));
    // The copal burner before the mouth.
    parts.extend(brazier([0.0, top, -2.15], 0.62, None));
    parts.push(fx::copal_smoke([0.0, top + 0.75, -2.15], 0.8, 0xC0A1_5E11));
    let mut shrine = nest(base, parts);
    attach(&mut shrine, TERRACE.footing(6.0));
    shrine
}
