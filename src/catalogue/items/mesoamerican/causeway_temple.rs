//! Causeway temple - a Mesoamerican secondary by a lake. Three terraces of
//! the city's order carry a lime shrine with three doors between painted
//! pillars, under a tall palm roof, the sacred fire burning before it. A
//! stair with serpents on its cheeks comes down to a raised causeway that
//! runs out toward the water, and at its end stand two feathered serpents as
//! columns, their heads on the ground and the lintel of a gate that is long
//! gone on their tails.
//!
//! Where the [step pyramid](super::step_pyramid) climbs, this one spreads:
//! lower, broader, tied to the lake. The settlement turns a shore building's
//! front to the water, so the causeway and the stair are the -Z hero face.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{attach, firm, id_quat};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::MESO_BAND;
use super::coats::Coat;
use super::figures::{Crest, PLUME, Plume, SERPENT, SerpentHead, serpent};
use super::masonry::{
    Stair, Tier, battered, blaze, boss, brazier, cushion, disc, drum, hoop, limb, palm_roof, slab,
    worn,
};

/// Spacing circle the settlement keeps round the temple.
const CLEARANCE: f32 = 14.0;

/// The middle of the platform on Z, and its three terraces, bottom up:
/// width, talud, tablero, and bosses on either side of the stair.
const PLATFORM_Z: f32 = 3.0;
const TERRACES: [(f32, f32, f32, usize); 3] = [
    (15.0, 1.25, 0.80, 3),
    (12.2, 1.05, 0.76, 2),
    (9.5, 0.95, 0.72, 1),
];

/// The top of the causeway's core, where the stair begins on Z, and the
/// causeway's middle.
const WAY_TOP: f32 = 0.90;
const STAIR_FOOT: f32 = -8.9;
const WAY_Z: f32 = -12.08;

/// The shrine's width, height and depth, and its middle on Z.
const CELLA: [f32; 3] = [6.6, 2.7, 4.7];
const CELLA_Z: f32 = PLATFORM_Z + 0.95;

pub struct CausewayTemple;

impl CatalogueEntry for CausewayTemple {
    fn slug(&self) -> &'static str {
        "causeway_temple"
    }
    fn name(&self) -> &'static str {
        "Causeway Temple"
    }
    fn description(&self) -> &'static str {
        "Three painted terraces and a palm-roofed shrine by a lake, its causeway ending between two serpent columns."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    /// A lake temple stands where its causeway can run out to the water.
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Shore
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The terraces, each on the one below.
fn terraces() -> [Tier; 3] {
    // Below grade, so the platform counts as footing for the ruin pass and
    // stands level in a fought-over room.
    let mut sole = -0.6;
    TERRACES.map(|(width, talud, tablero, _)| {
        let tier = Tier {
            width,
            depth: width,
            sole,
            z: PLATFORM_Z,
            talud,
            tablero,
            batter: 0.30,
        };
        sole = tier.top();
        tier
    })
}

/// The platform: the terraces, their bosses, and the stair with a serpent
/// down either cheek.
fn platform(tiers: &[Tier; 3]) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (tier, (.., count)) in tiers.iter().zip(TERRACES) {
        parts.extend(tier.build());
        for i in 0..count {
            let across = 3.15 + (tier.frame()[0] / 2.0 - 3.6) * (i as f32 + 0.5) / count as f32;
            let coat = [Coat::BluePaint, Coat::OchrePaint][i % 2];
            parts.push(tier.boss(-across, 0.19, coat));
            parts.push(tier.boss(across, 0.19, coat));
        }
    }
    let front = tiers[2].front();
    let rise = tiers[2].top() - WAY_TOP;
    let stair = Stair {
        foot: [0.0, WAY_TOP, STAIR_FOOT],
        run: front + 0.05 - STAIR_FOOT,
        rise,
        steps: 15,
        width: 4.0,
        cheek: [0.62, 0.34],
        block: 0.70,
    };
    parts.extend(stair.build());
    let head = SerpentHead { ruff: 7, ..SERPENT };
    for e in [-1.0, 1.0] {
        let path: Vec<[f32; 3]> = (0..13)
            .map(|i| {
                let t = i as f32 / 12.0;
                let z = front - 0.35 + (STAIR_FOOT - 0.05 - front + 0.35) * t;
                let sway = t * TAU * 2.5;
                let rest = WAY_TOP + (z - STAIR_FOOT) / (front - STAIR_FOOT) * rise + 0.62;
                [
                    e * 2.30 + 0.13 * sway.sin(),
                    (rest + 0.05 * sway.cos()).max(1.42),
                    z,
                ]
            })
            .collect();
        parts.extend(serpent(&path, [0.10, 0.25], 10, head, 0.95));
    }
    parts
}

/// A painted pillar on `foot`, `tall`, under a square cap.
fn pillar(foot: [f32; 3], tall: f32) -> [Generator; 4] {
    const RADIUS: f32 = 0.20;
    let [x, y, z] = foot;
    [
        firm(drum(
            RADIUS,
            tall,
            14,
            [x, y + tall / 2.0, z],
            Coat::RedPaint,
        )),
        worn(
            [RADIUS * 3.0, 0.20, RADIUS * 3.0],
            0.03,
            [x, y + tall + 0.05, z],
            Coat::LimePaint,
        ),
        drum(
            RADIUS * 1.12,
            0.16,
            14,
            [x, y + tall - 0.16, z],
            Coat::BluePaint,
        ),
        drum(RADIUS * 1.15, 0.20, 14, [x, y + 0.10, z], Coat::OchrePaint),
    ]
}

/// The shrine: three doors between four pillars, a blue frieze with a gold
/// disc, a tall palm roof with a crest on its ridge, and the fire before it.
fn shrine(top: f32) -> Vec<Generator> {
    let [w, _, d] = CELLA;
    let front = CELLA_Z - d / 2.0;
    let mut parts = vec![
        firm(battered(
            CELLA,
            [0.0, top - 0.05, CELLA_Z],
            [0.03; 2],
            0.08,
            Coat::Lime,
        )),
        firm(battered(
            [w + 0.22, 0.36, d + 0.22],
            [0.0, top - 0.05, CELLA_Z],
            [0.02; 2],
            0.05,
            Coat::Red,
        )),
        worn(
            [w + 0.30, 0.20, d + 0.75],
            0.04,
            [0.0, top + 2.62, CELLA_Z - 0.16],
            Coat::RedPaint,
        ),
        slab(
            [w + 0.18, 0.62, d + 0.40],
            [0.0, top + 3.02, CELLA_Z - 0.10],
            Coat::CarvedBlue,
        ),
        worn(
            [w + 0.44, 0.18, d + 0.72],
            0.04,
            [0.0, top + 3.40, CELLA_Z - 0.10],
            Coat::RedPaint,
        ),
        disc(0.44, 0.14, 24, [0.0, top + 3.02, front - 0.32], Coat::Gold),
        boss(
            [0.18, 0.18, 0.09],
            [8, 14],
            [0.0, top + 3.02, front - 0.40],
            Coat::Jade,
        ),
    ];
    for x in [-1.95, 0.0, 1.95] {
        parts.push(cushion(
            [0.56, 1.02, 0.14],
            [0.22; 2],
            [8, 16],
            [x, top + 1.0, front + 0.04],
            Coat::Dark,
        ));
        parts.push(worn(
            [1.42, 0.24, 0.30],
            0.04,
            [x, top + 2.08, front - 0.02],
            Coat::BluePaint,
        ));
    }
    for x in [-2.95, -0.975, 0.975, 2.95] {
        parts.extend(pillar([x, top - 0.02, front - 0.34], 2.36));
    }
    for x in [-2.4_f32, -1.2, 1.2, 2.4] {
        let coat = if x.abs() > 2.0 {
            Coat::LimePaint
        } else {
            Coat::OchrePaint
        };
        parts.push(boss(
            [0.22, 0.22, 0.08],
            [6, 12],
            [x, top + 3.02, front - 0.30],
            coat,
        ));
    }
    let eaves = [0.0, top + 3.45, CELLA_Z];
    parts.extend(palm_roof([w + 1.7, 3.6, d + 1.9], eaves, 6));
    let crest = Crest {
        at: [0.0, top + 7.05, CELLA_Z],
        hub: 0.08,
        feathers: 9,
        long: 1.25,
        half: 0.16,
        spread: 1.15,
        bend: 0.05,
    };
    parts.extend(crest.of(&[Coat::Green, Coat::Teal, Coat::Green, Coat::Scarlet]));
    let hearth = [0.0, top - 0.02, PLATFORM_Z - 2.75];
    parts.extend(brazier(hearth, 1.25, Some(Lamp::Fire { over: 2.0 })));
    parts.extend(blaze(hearth, 1.25, 0xCA05_E7A1));
    parts
}

/// The raised causeway from the stair's foot out toward the water: a stone
/// core, a lime road, and a red kerb with knobs along either edge.
fn causeway() -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [3.8, 2.4, 7.85],
            [0.0, WAY_TOP - 1.2, WAY_Z],
            Coat::Stone,
        )),
        firm(worn(
            [4.1, 0.24, 8.05],
            0.05,
            [0.0, 0.82, WAY_Z],
            Coat::Lime,
        )),
    ];
    for e in [-1.0, 1.0] {
        parts.push(firm(worn(
            [0.36, 0.34, 7.6],
            0.05,
            [e * 1.80, 1.08, -12.2],
            Coat::RedPaint,
        )));
        for i in 0..4 {
            parts.push(cushion(
                [0.20, 0.17, 0.20],
                [0.6, 1.0],
                [6, 12],
                [e * 1.80, 1.30, -9.2 - 1.9 * i as f32],
                [Coat::BluePaint, Coat::OchrePaint][i % 2],
            ));
        }
    }
    parts
}

/// A column that is a feathered serpent standing on its head, on the side
/// `e` of the causeway's end.
fn serpent_column(e: f32) -> Vec<Generator> {
    const Z: f32 = -14.9;
    let x = e * 3.25;
    let body = [
        [1.45, -0.45, 0.30],
        [1.52, 0.0, 0.36],
        [2.0, 0.28, 0.34],
        [2.9, 0.30, 0.31],
        [3.8, 0.28, 0.28],
        [4.5, 0.10, 0.24],
        [4.75, -0.35, 0.18],
        [4.55, -0.62, 0.10],
        [4.40, -0.60, 0.03],
    ]
    .map(|[y, along, thick]| [x, y, Z + along, thick]);
    let mut parts = vec![
        firm(battered(
            [1.5, 1.50, 1.7],
            [x, -0.60, Z],
            [0.06; 2],
            0.06,
            Coat::CarvedRed,
        )),
        firm(worn([1.65, 0.18, 1.85], 0.04, [x, 0.96, Z], Coat::Lime)),
        limb(&body, [14, 4], Coat::Green),
    ];
    for (i, (y, coat)) in [
        (2.3, Coat::OchrePaint),
        (2.95, Coat::RedPaint),
        (3.6, Coat::OchrePaint),
    ]
    .into_iter()
    .enumerate()
    {
        let ring = [0.33 - 0.02 * i as f32, 0.045];
        parts.push(hoop(ring, [6, 18], [x, y, Z + 0.29], coat));
    }
    parts.extend(SERPENT.at([x, 1.30, Z - 0.55], id_quat(), 1.25));
    for (i, coat) in [Coat::Teal, Coat::Scarlet, Coat::OchrePaint]
        .into_iter()
        .enumerate()
    {
        let i = i as f32;
        parts.push(
            Plume {
                foot: [x, 4.72, Z - 0.20 + 0.12 * i],
                long: 0.75 - 0.1 * i,
                half: 0.10,
                thick: 0.35,
                bend: 0.25,
                mesh: [6, 3],
                ..PLUME
            }
            .of(coat),
        );
    }
    parts
}

fn build_tree() -> Generator {
    let tiers = terraces();
    let mut root = tiers[0].footing(CLEARANCE);
    let mut parts = platform(&tiers);
    parts.extend(shrine(tiers[2].top()));
    parts.extend(causeway());
    for e in [-1.0, 1.0] {
        parts.extend(serpent_column(e));
    }
    for part in parts {
        attach(&mut root, part);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The causeway hands a visitor to the stair's first step without a
    /// ledge, and the stair runs up to the terrace.
    #[test]
    fn the_causeway_meets_the_stair() {
        let near = WAY_Z + 8.05 / 2.0;
        assert!(near > STAIR_FOOT, "a gap before the stair: {near}");
        let [.., top] = terraces();
        assert!(top.front() > STAIR_FOOT);
        assert!((top.top() - WAY_TOP - 4.03).abs() < 0.01, "{}", top.top());
    }
}
