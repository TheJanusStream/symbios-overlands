//! Brazier - an AncientClassical prop and the kit's lit hero. A temple's
//! tripod on a marble round with a key about it: three legs on lion feet, a
//! bronze bowl gone green, three griffins' heads looking out over its rim,
//! and the fire.

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, boss, carried, drum, firm, hoop, id_quat, limb, nest, quat_y, tipped, tooth, turns,
    upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fx;
use super::garden::tripod;
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct Brazier;

impl CatalogueEntry for Brazier {
    fn slug(&self) -> &'static str {
        "brazier"
    }
    fn name(&self) -> &'static str {
        "Brazier"
    }
    fn description(&self) -> &'static str {
        "Bronze tripod on lion feet, three griffins looking out over its bowl of fire, on a painted marble round."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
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

/// The round's top, and the tripod's size on it.
const ROUND: f32 = 0.30;
const SIZE: f32 = 1.32;
/// The bowl's rim.
const RIM: f32 = ROUND + 0.94 * SIZE;

/// A griffin's head on its neck, rising from the rim and looking out along
/// the front.
fn griffin() -> Vec<Generator> {
    let neck = [
        [0.0, -0.10, -0.36, 0.062],
        [0.0, 0.00, -0.46, 0.064],
        [0.0, 0.12, -0.47, 0.054],
        [0.0, 0.21, -0.44, 0.052],
        [0.0, 0.265, -0.47, 0.070],
        [0.0, 0.275, -0.55, 0.054],
        [0.0, 0.255, -0.635, 0.040],
        [0.0, 0.195, -0.675, 0.012],
    ];
    let mut parts = vec![
        limb(&neck, [9, 4], Coat::Gold),
        // The open beak's lower half, and the knob on its brow.
        limb(
            &[
                [0.0, 0.215, -0.52, 0.030],
                [0.0, 0.170, -0.575, 0.022],
                [0.0, 0.150, -0.615, 0.010],
            ],
            [7, 3],
            Coat::Gold,
        ),
        boss(
            [0.016, 0.045, 0.016],
            [6, 8],
            [0.0, 0.355, -0.49],
            Coat::Gold,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [e * 0.045, 0.30, -0.435, 0.026],
                [e * 0.070, 0.37, -0.405, 0.022],
                [e * 0.080, 0.44, -0.385, 0.010],
            ],
            [6, 3],
            Coat::Gold,
        ));
        parts.push(boss(
            [0.012, 0.013, 0.013],
            [6, 8],
            [e * 0.054, 0.290, -0.530],
            Coat::Red,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    // Two rounds of marble and a drum between them with a painted band.
    let base = firm(drum(0.70, 0.40, 36, [0.0, -0.12, 0.0], Coat::Marble));
    let mut parts = vec![
        firm(drum(0.55, 0.20, 36, [0.0, 0.17, 0.0], Coat::Marble)),
        firm(drum(0.62, 0.06, 36, [0.0, ROUND - 0.03, 0.0], Coat::Marble)),
        hoop([0.555, 0.025], [6, 36], [0.0, 0.095, 0.0], Coat::Red),
        hoop([0.555, 0.020], [6, 36], [0.0, 0.238, 0.0], Coat::Gold),
    ];
    let mut key = Relief::new(1.0);
    for (_, turn) in turns(16) {
        let (sin, cos) = turn.sin_cos();
        let on = quat_y(-turn);
        let at =
            |along: f32, y: f32, out: f32| [out * sin + along * cos, y, -out * cos + along * sin];
        key = key
            .leaf(Coat::Blue, at(0.0, 0.168, 0.548), [0.100, 0.020, 0.050], on)
            .leaf(Coat::Gold, at(0.0, 0.168, 0.566), [0.050, 0.012, 0.034], on)
            .leaf(Coat::Blue, at(0.0, 0.168, 0.574), [0.028, 0.012, 0.018], on);
    }
    parts.push(key.at([0.0; 3], id_quat()));
    let mut stand = tripod(
        [0.0, ROUND - 0.01, 0.0],
        SIZE,
        Some(Lamp::Fire { over: 1.8 }),
    );
    let fire = stand.len() - 1;
    stand[fire].audio = fx::fire_crackle();
    parts.extend(stand);
    for (i, turn) in turns(3) {
        parts.extend(carried(griffin(), [0.0, RIM, 0.0], quat_y(turn), 1.0));
        // A ring handle between each two.
        let mid = turn + std::f32::consts::PI / 3.0;
        let ring = tipped(
            hoop([0.115, 0.016], [6, 18], [0.0, 0.085, -0.455], Coat::Gold),
            upright(),
        );
        parts.extend(carried(vec![ring], [0.0, RIM, 0.0], quat_y(mid), 1.0));
        // A lion's paw under every leg.
        let leg = quat_y(-(i as f32) * std::f32::consts::TAU / 3.0);
        let paw = boss(
            [0.075, 0.050, 0.095],
            [6, 12],
            [0.0, 0.045, 0.31],
            Coat::Gold,
        );
        parts.extend(carried(vec![paw], [0.0, ROUND, 0.0], leg, 1.0));
    }
    // The boss under the bowl drips to a point.
    parts.push(tooth(
        0.09,
        0.20,
        10,
        [0.0, ROUND + 0.62 * SIZE, 0.0],
        Coat::Gold,
    ));
    let mut brazier = nest(base, bind(parts));
    attach(
        &mut brazier,
        fx::brazier_flame([0.0, RIM + 0.05, 0.0], 0x00F1_A3E0),
    );
    attach(
        &mut brazier,
        fx::brazier_embers([0.0, RIM + 0.15, 0.0], 0x0E3B_E0A1),
    );
    brazier
}
