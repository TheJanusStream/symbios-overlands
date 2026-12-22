//! Fire bowl - a Mesoamerican prop, and the kit's lit hero. An offering
//! fire in a plastered bowl with blades of obsidian round its lip, on an
//! hourglass foot tied at the waist with a red bow, on two courses of stone.
//! Its embers are the light escalation's ruin pass snuffs to a cold bowl.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    blade, firm, id_quat, nest, planted, quat_mul, quat_x, quat_y, quat_z, round, strut, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::masonry::{block, boss, cushion, cut_round, drum, hoop, limb, thrown, tipped};

/// Where the bowl stands on its foot, and where the fire is.
const BOWL_Y: f32 = 1.20;
const FIRE_Y: f32 = 1.95;

pub struct FireBowl;

impl CatalogueEntry for FireBowl {
    fn slug(&self) -> &'static str {
        "fire_bowl"
    }
    fn name(&self) -> &'static str {
        "Fire Bowl"
    }
    fn description(&self) -> &'static str {
        "Offering fire in a plastered bowl ringed with obsidian blades, on an hourglass foot tied with a red bow."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hourglass the bowl stands on, a band at either end and a red cord
/// tied round its waist.
fn foot() -> Vec<Generator> {
    let hourglass = [
        (0.40, 0.0),
        (0.46, 0.03),
        (0.46, 0.10),
        (0.34, 0.22),
        (0.26, 0.38),
        (0.30, 0.52),
        (0.44, 0.64),
        (0.44, 0.70),
    ];
    let mut parts = vec![
        firm(block([1.02, 0.18, 1.02], [0.0, 0.45, 0.0], Coat::CarvedRed)),
        firm(cut_round(&hourglass, 20, [0.0, 0.52, 0.0], Coat::Lime)),
        drum(0.475, 0.07, 20, [0.0, 0.58, 0.0], Coat::Blue),
        drum(0.455, 0.07, 20, [0.0, 1.19, 0.0], Coat::Red),
        hoop([0.275, 0.045], [10, 20], [0.0, 0.90, 0.0], Coat::RedPaint),
    ];
    // The bow: two loops, their two ends, and the knot.
    for e in [-1.0, 1.0] {
        let loop_ = cushion(
            [0.125, 0.075, 0.045],
            [0.8, 0.9],
            [8, 12],
            [e * 0.12, 0.91, -0.31],
            Coat::RedPaint,
        );
        parts.push(tipped(loop_, quat_z(e * 0.25)));
        let end = [
            [e * 0.03, 0.90, -0.33, 0.028],
            [e * 0.07, 0.80, -0.345, 0.036],
            [e * 0.11, 0.68, -0.40, 0.040],
        ];
        parts.push(limb(&end, [6, 3], Coat::RedPaint));
    }
    parts.push(cushion(
        [0.050, 0.055, 0.050],
        [0.8; 2],
        [8, 10],
        [0.0, 0.905, -0.335],
        Coat::OchrePaint,
    ));
    parts
}

/// The bowl, studs of turquoise and gold round it, blades of obsidian at
/// its lip.
fn bowl() -> Vec<Generator> {
    let outline = [
        (0.24, 0.0),
        (0.52, 0.10),
        (0.72, 0.28),
        (0.78, 0.46),
        (0.70, 0.47),
        (0.60, 0.32),
        (0.0, 0.24),
    ];
    let lip = [0.0, 1.655, 0.0];
    let mut parts = vec![
        firm(thrown(&outline, 24, [0.0, BOWL_Y, 0.0], Coat::Lime)),
        hoop([0.745, 0.050], [8, 28], lip, Coat::Obsidian),
    ];
    for (i, turn) in turns(12) {
        let turn = turn + TAU / 24.0;
        let stud = boss(
            [0.062, 0.062, 0.040],
            [6, 10],
            round(turn, 0.695, 1.44),
            [Coat::BluePaint, Coat::Gold][i % 2],
        );
        parts.push(tipped(
            stud,
            quat_mul(quat_y(FRAC_PI_2 - turn), quat_x(0.55)),
        ));
    }
    let edge = [[0.0, 0.0, 0.036], [0.05, 0.13, 0.034], [0.02, 0.30, 0.006]];
    for (_, turn) in turns(8) {
        let turn = turn + TAU / 16.0;
        let shard = blade(turn, &edge, 2.2, [6, 3], Coat::Obsidian.into());
        parts.push(planted(shard, round(turn, 0.74, 1.66), id_quat()));
    }
    parts
}

/// The embers, four charred logs leaning together over them, and the fire.
fn fire() -> Vec<Generator> {
    let embers = boss([0.58, 0.20, 0.58], [8, 18], [0.0, 1.56, 0.0], Coat::Coals);
    let mut parts = vec![lit(embers, Lamp::Fire { over: 2.3 })];
    for i in 0..4 {
        let turn = 0.4 + i as f32 * 1.6;
        parts.push(strut(
            round(turn, 0.42, 1.66),
            round(turn + 0.4, -0.12, 1.98),
            0.045,
            7,
            Coat::Timber(0.08).into(),
        ));
    }
    let mut flame = fx::sacred_flame([0.0, FIRE_Y, 0.0], 1.0, 0xF1A0_B0E1);
    flame.audio = fx::fire_crackle();
    parts.push(flame);
    parts.push(fx::fire_embers([0.0, FIRE_Y + 0.3, 0.0], 1.0, 0xE3BE_B0E1));
    parts
}

fn build_tree() -> Generator {
    let step = firm(cushion(
        [0.62, 0.20, 0.62],
        [0.2; 2],
        [8, 16],
        [0.0, 0.20, 0.0],
        Coat::Stone,
    ));
    let mut parts = foot();
    parts.extend(bowl());
    parts.extend(fire());
    nest(step, parts)
}
