//! A carport of whatever was to hand: four posts of four sorts, a roof of
//! three odd sheets, a string of lamps, and under it the wagon that will run
//! again one day. Until then its bonnet is a table.
//!
//! The front is at `-Z`, where the wagon's nose looks out.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, boss, drum, firm, footing, jitter, limb, nest, quat_mul, quat_x, quat_z, slab,
    tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cars::{Kept, wagon};
use super::coats::Coat;
use super::garden::{Neck, flamingo, stood};
use super::house::{LEFT, can};

pub struct Carport;

impl CatalogueEntry for Carport {
    fn slug(&self) -> &'static str {
        "carport"
    }
    fn name(&self) -> &'static str {
        "Carport"
    }
    fn description(&self) -> &'static str {
        "A roof of odd tin sheets on four odd posts, lamps strung under it, and a wagon waiting on blocks."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.14;
/// The posts, and how high the roof is over the front and the back pair.
const HALF: f32 = 1.75;
const DEEP: f32 = 2.45;
const FRONT_UP: f32 = 2.72;
const BACK_UP: f32 = 2.28;

const RUST: Coat = Coat::Paint([0.33, 0.115, 0.045]);
const FADED: Coat = Coat::Paint([0.16, 0.36, 0.36]);

fn build_tree() -> Generator {
    let floor = firm(slab(
        [4.6, FLOOR, 6.2],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Terrazzo,
    ));
    let mut root = nest(floor, vec![roof()]);
    let car = wagon(&Kept {
        paint: FADED,
        roof: Coat::Butter,
        panels: Coat::Wood,
        runs: false,
    });
    // Its nose to the street.
    let mut parts = stood(car, [0.0, FLOOR, 0.15], LEFT);
    // The driver's door came from another wagon.
    parts.push(slab(
        [0.03, 0.46, 0.78],
        [-0.905, FLOOR + 0.67, 0.05],
        Coat::Coral,
    ));
    parts.extend(garden_side());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, footing(4.4, 5.9, [0.0, 0.0], 5.0));
    root
}

/// Posts, beams, three sheets of tin and the lamps on their string.
fn roof() -> Generator {
    let mut parts = Vec::new();
    let coats = [Coat::Wood, Coat::White, Coat::Iron];
    for (i, [x, z]) in [[HALF, -DEEP], [-HALF, DEEP], [HALF, DEEP]]
        .into_iter()
        .enumerate()
    {
        let up = if z < 0.0 { FRONT_UP } else { BACK_UP };
        parts.push(firm(drum(
            0.07 - 0.01 * i as f32,
            up,
            9,
            [x, up / 2.0, z],
            coats[i],
        )));
    }
    for (z, up) in [(-DEEP, FRONT_UP), (DEEP, BACK_UP)] {
        parts.push(slab(
            [2.0 * HALF + 0.7, 0.14, 0.10],
            [0.0, up - 0.02, z],
            Coat::Wood,
        ));
    }
    let fall = quat_x((FRONT_UP - BACK_UP).atan2(2.0 * DEEP));
    let sheets = [
        (-1.42, FADED, 0.0),
        (0.02, Coat::White, 0.035),
        (1.45, RUST, 0.0),
    ];
    for (i, (x, coat, up)) in sheets.into_iter().enumerate() {
        let mid = (FRONT_UP + BACK_UP) / 2.0 + 0.10 + up;
        let skew = quat_z(0.012 * jitter(i, 3));
        parts.push(firm(tipped(
            slab([1.50, 0.03, 6.0], [x, mid, 0.0], coat),
            quat_mul(fall, skew),
        )));
        // The tin's waves.
        for k in 0..6 {
            let rib = drum(
                0.025,
                5.98,
                6,
                [x - 0.62 + 0.25 * k as f32, mid + 0.018, 0.0],
                coat,
            );
            parts.push(tipped(
                rib,
                quat_mul(fall, quat_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }
    // A patch, and the tyre that keeps it down.
    parts.push(tipped(
        slab([0.8, 0.03, 0.7], [0.75, 2.70, 0.4], Coat::Lemon),
        fall,
    ));
    parts.push(crate::catalogue::items::util::hoop(
        [0.24, 0.09],
        [8, 18],
        [0.75, 2.78, 0.4],
        Coat::Rubber,
    ));
    // The lamps hang from post to post along the front.
    let sag = |t: f32| {
        [
            -HALF + 2.0 * HALF * t,
            FRONT_UP - 0.16 - 0.9 * t * (1.0 - t),
            -DEEP - 0.12,
        ]
    };
    let line: Vec<[f32; 4]> = (0..7)
        .map(|i| {
            let [x, y, z] = sag(i as f32 / 6.0);
            [x, y, z, 0.010]
        })
        .collect();
    parts.push(limb(&line, [4, 2], Coat::Iron));
    let shades = [Coat::Lamp, Coat::Neon];
    for i in 1..8 {
        let [x, y, z] = sag(i as f32 / 8.0);
        let bulb = boss(
            [0.045, 0.06, 0.045],
            [6, 10],
            [x, y - 0.06, z],
            shades[i % 2],
        );
        parts.push(if i == 4 {
            lit(
                boss([0.05, 0.07, 0.05], [6, 10], [x, y - 0.06, z], Coat::Lamp),
                Lamp::Bulb { over: 2.2 },
            )
        } else {
            bulb
        });
    }
    // The fourth post is a tree that did not mind.
    let trunk = firm(limb(
        &[
            [-HALF, 0.0, -DEEP, 0.15],
            [-HALF + 0.06, 0.9, -DEEP + 0.04, 0.105],
            [-HALF - 0.04, 1.8, -DEEP, 0.095],
            [-HALF, FRONT_UP, -DEEP, 0.085],
        ],
        [9, 3],
        Coat::Wood,
    ));
    parts.push(trunk);
    let sill = firm(slab(
        [2.0 * HALF + 0.3, 0.10, 0.16],
        [0.0, 0.17, DEEP],
        Coat::Wood,
    ));
    nest(sill, bind(parts))
}

/// The deck chair, the cool box, the tools on the bonnet, one flamingo.
fn garden_side() -> Vec<Generator> {
    let bonnet = FLOOR + 1.10;
    let mut parts = vec![
        // On the bonnet: a chequered cloth, a jug, two glasses.
        slab([0.85, 0.012, 0.70], [0.0, bonnet, -1.25], Coat::Butter),
        drum(0.065, 0.20, 12, [-0.12, bonnet + 0.10, -1.22], Coat::Lemon),
        drum(0.035, 0.10, 10, [0.14, bonnet + 0.055, -1.34], Coat::White),
        drum(0.035, 0.10, 10, [0.24, bonnet + 0.055, -1.12], Coat::White),
        // The cool box and the toolbox.
        firm(worn(
            [0.62, 0.40, 0.40],
            0.04,
            [1.62, FLOOR + 0.20, -1.35],
            Coat::Coral,
        )),
        slab([0.65, 0.07, 0.43], [1.62, FLOOR + 0.42, -1.35], Coat::White),
        firm(worn(
            [0.50, 0.24, 0.24],
            0.03,
            [-1.55, FLOOR + 0.12, 1.2],
            Coat::Tangerine,
        )),
    ];
    parts.extend(can(0.22, 0.70, [1.75, FLOOR, 1.7], RUST));
    parts.extend(flamingo(Neck::High, [2.15, FLOOR - 0.04, -2.75], 2.6, 0.9));
    parts
}
