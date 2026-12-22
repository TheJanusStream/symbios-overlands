//! Glow-mushroom - a High-Fantasy prop. A clump of tall violet mushrooms,
//! their gills and spots alight with mana. The stem of the greatest is a
//! pixie's house, with a round door, a step and a lantern.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{attach, cushion, firm, id_quat, nest};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::growth::{NIGHT, Toadstool, tuft};
use super::ornament::{Door, bracket, lantern, round_window};

pub struct GlowMushroom;

impl CatalogueEntry for GlowMushroom {
    fn slug(&self) -> &'static str {
        "glow_mushroom"
    }
    fn name(&self) -> &'static str {
        "Glow-Mushroom"
    }
    fn description(&self) -> &'static str {
        "Tall violet mushrooms with gills of shining mana, a pixie's door and lantern in the stem of the greatest."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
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

/// The greatest of them.
const HOUSE: Toadstool = Toadstool {
    foot: [0.0, 0.05, 0.08],
    height: 1.12,
    radius: 0.60,
    turn: 0.6,
    lean: 0.16,
    stout: 1.45,
    spots: 11,
    ..NIGHT
};

fn build_tree() -> Generator {
    let ground = cushion(
        [0.80, 0.12, 0.76],
        [0.8, 1.0],
        [8, 20],
        [0.0; 3],
        Coat::Moss,
    );
    let mut house = HOUSE.build();
    house[0] = firm(house[0].clone());
    // Its cap, and the gills that light the moss under it.
    house[2] = firm(house[2].clone());
    house[3] = lit(house[3].clone(), Lamp::Bulb { over: 1.1 });
    house[3].audio = fx::fae_chime();
    let mut parts = house;
    let clump = [
        ([0.50, 0.05, 0.26], 0.74, 0.30, 0.2, 0.26, 1.10),
        ([-0.46, 0.05, 0.20], 0.90, 0.27, 3.0, 0.24, 1.25),
        ([-0.52, 0.05, -0.24], 0.40, 0.17, 3.9, 0.30, 1.0),
        ([0.44, 0.05, -0.30], 0.33, 0.15, 5.6, 0.32, 0.9),
        ([0.10, 0.05, 0.56], 0.50, 0.20, 1.6, 0.25, 1.0),
        ([0.62, 0.05, -0.08], 0.21, 0.09, 6.0, 0.3, 0.9),
        ([-0.30, 0.05, -0.50], 0.20, 0.085, 4.4, 0.3, 0.9),
    ];
    for (foot, height, radius, turn, lean, dome) in clump {
        let stool = Toadstool {
            foot,
            height,
            radius,
            turn,
            lean,
            dome,
            spots: if radius > 0.18 { 8 } else { 4 },
            ..NIGHT
        };
        parts.extend(stool.build());
    }
    // The pixie's front: a door in the stem, a step of stone, a window over
    // it, and a lantern on its hook.
    let front = 0.08 - 0.255;
    let door = Door {
        half: 0.125,
        tall: 0.24,
        round: true,
        frame: Coat::Smooth,
    };
    parts.extend(door.at([0.0, 0.12, front], id_quat()));
    parts.push(cushion(
        [0.15, 0.045, 0.10],
        [0.5, 0.9],
        [6, 12],
        [0.0, 0.09, front - 0.11],
        Coat::Rock,
    ));
    parts.push(cushion(
        [0.10, 0.030, 0.07],
        [0.5, 0.9],
        [6, 12],
        [0.03, 0.105, front - 0.27],
        Coat::Rock,
    ));
    parts.extend(round_window([0.03, 0.66, front + 0.075], 0.085, id_quat()));
    let (arm, hook) = bracket([-0.17, 0.42, front + 0.05], 0.15);
    parts.push(arm);
    parts.extend(lantern(hook, 0.17, None));
    parts.push(tuft(
        [0.34, 0.09, -0.46],
        [0.18, 0.08, 0.14],
        5,
        3,
        Coat::Leaf,
    ));
    parts.push(tuft(
        [-0.60, 0.09, 0.02],
        [0.14, 0.09, 0.16],
        5,
        4,
        Coat::Leaf,
    ));
    let mut clump = nest(firm(ground), parts);
    attach(&mut clump, fx::mana_motes([0.0, 0.5, 0.0], 0x6105_0301));
    clump
}
