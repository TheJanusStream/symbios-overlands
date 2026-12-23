//! Quay capstan - a pirate prop. The capstan of a first-rate, set up on a
//! round of old deck to warp the prizes in: a red drumhead with a compass
//! rose on it, six bars shipped, a hawser three turns round the barrel and
//! away to an old gun sunk in the quay for a bollard.

use crate::catalogue::items::util::{
    attach, boss, cut_round, drum, firm, footing_disc, hoop, limb, nest, quat_y, slab, tipped,
    turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::bottle;
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED};
use super::port::bollard;
use super::rig::{bound, coil, rod, sag};
use super::{PORT_BAND, fx};

pub struct QuayCapstan;

impl CatalogueEntry for QuayCapstan {
    fn slug(&self) -> &'static str {
        "quay_capstan"
    }
    fn name(&self) -> &'static str {
        "Quay Capstan"
    }
    fn description(&self) -> &'static str {
        "A great ship's capstan with its bars shipped, a hawser round it and an old gun for a bollard."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.2,
            min_spawn_dist: 12.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The round of coral stone, and the deck laid on it.
const STONE: f32 = 0.34;
const DECK: f32 = 0.46;
/// Its radius, and the drumhead's middle.
const ROUND: f32 = 2.45;
const HEAD: f32 = DECK + 1.30;
const GUN: [f32; 3] = [1.55, DECK - 0.03, -1.25];

/// The barrel with its whelps, the hawser round it and the pawls at its foot.
fn barrel() -> Vec<Generator> {
    let line = [
        (0.0, 0.0),
        (0.62, 0.0),
        (0.62, 0.10),
        (0.50, 0.13),
        (0.36, 0.20),
        (0.29, 0.62),
        (0.33, 1.02),
        (0.42, 1.10),
        (0.0, 1.10),
    ];
    let mut parts = vec![firm(cut_round(&line, 16, [0.0, DECK, 0.0], OAK))];
    for (i, turn) in turns(8) {
        let (s, c) = turn.sin_cos();
        let at = |out: f32, y: f32, thick: f32| [out * c, DECK + y, out * s, thick];
        parts.push(limb(
            &[
                at(0.46, 0.12, 0.085),
                at(0.37, 0.34, 0.075),
                at(0.35, 0.72, 0.070),
                at(0.43, 1.08, 0.080),
            ],
            [6, 2],
            [CREAM, BLUE][i % 2],
        ));
    }
    for i in 0..4 {
        parts.push(hoop(
            [0.455 - 0.006 * (i % 2) as f32, 0.052],
            [7, 26],
            [0.0, DECK + 0.33 + 0.098 * i as f32, 0.0],
            Coat::Rope,
        ));
    }
    parts.push(hoop(
        [0.625, 0.030],
        [6, 24],
        [0.0, DECK + 0.09, 0.0],
        Coat::Brass,
    ));
    parts
}

/// The drumhead: two red cheeks with the bars between them, a rose of brass
/// and paint on top.
fn head() -> Vec<Generator> {
    let line = [
        (0.0, -0.19),
        (0.72, -0.19),
        (0.76, -0.15),
        (0.76, -0.07),
        (0.66, -0.055),
        (0.66, 0.055),
        (0.76, 0.07),
        (0.76, 0.15),
        (0.70, 0.20),
        (0.0, 0.22),
    ];
    let mut parts = vec![
        firm(cut_round(&line, 24, [0.0, HEAD, 0.0], RED)),
        drum(0.50, 0.05, 24, [0.0, HEAD + 0.222, 0.0], CREAM),
        hoop(
            [0.51, 0.026],
            [6, 24],
            [0.0, HEAD + 0.235, 0.0],
            Coat::Brass,
        ),
        hoop(
            [0.765, 0.022],
            [6, 28],
            [0.0, HEAD + 0.11, 0.0],
            Coat::Brass,
        ),
        hoop(
            [0.765, 0.022],
            [6, 28],
            [0.0, HEAD - 0.11, 0.0],
            Coat::Brass,
        ),
        boss(
            [0.10, 0.07, 0.10],
            [7, 14],
            [0.0, HEAD + 0.265, 0.0],
            Coat::Brass,
        ),
    ];
    for (i, turn) in turns(8) {
        let (s, c) = turn.sin_cos();
        let (long, wide, coat) = if i % 2 == 0 {
            (0.46, 0.060, RED)
        } else {
            (0.32, 0.048, BLUE)
        };
        parts.push(limb(
            &[
                [0.06 * c, HEAD + 0.235, 0.06 * s, wide],
                [long * c, HEAD + 0.235, long * s, 0.012],
            ],
            [6, 2],
            coat,
        ));
    }
    // Six bars in their pigeonholes, their grips bound with cord.
    for (i, turn) in turns(6) {
        let turn = turn + 0.30;
        let (s, c) = turn.sin_cos();
        let at = |out: f32| [out * c, HEAD, out * s];
        parts.push(tipped(
            firm(worn(
                [1.62, 0.085, 0.085],
                0.03,
                at(1.36),
                Coat::Plain(Hue::Sun),
            )),
            quat_y(-turn),
        ));
        parts.push(rod(at(1.88), at(2.12), 0.055, [Coat::Rope, RED][i % 2]));
    }
    parts
}

fn build_tree() -> Generator {
    let stone = firm(cut_round(
        &[
            (0.0, -0.30),
            (ROUND, -0.30),
            (ROUND, STONE - 0.10),
            (ROUND + 0.06, STONE - 0.08),
            (ROUND + 0.04, STONE),
            (0.0, STONE),
        ],
        20,
        [0.0; 3],
        Coat::Coral,
    ));
    // The deck is planks from a ship, their ends cut to the round.
    let mut parts = vec![firm(drum(
        ROUND - 0.22,
        DECK - STONE + 0.10,
        20,
        [0.0, (DECK + STONE - 0.10) / 2.0, 0.0],
        Coat::Lying(Hue::Sun, 0.20),
    ))];
    parts.push(hoop(
        [ROUND - 0.21, 0.045],
        [6, 30],
        [0.0, DECK - 0.03, 0.0],
        BLUE,
    ));
    parts.extend(barrel());
    parts.extend(head());
    parts.push(bollard(GUN, 0.92));
    // The hawser: off the barrel, a turn round the old gun, over the edge.
    let grip = [GUN[0], GUN[1] + 0.52, GUN[2]];
    parts.push(sag(
        [0.42, DECK + 0.45, -0.20],
        [grip[0] + 0.05, grip[1], grip[2] + 0.18],
        0.06,
        0.050,
    ));
    for i in 0..2 {
        parts.push(hoop(
            [0.195, 0.050],
            [7, 18],
            [grip[0], grip[1] - 0.05 + 0.098 * i as f32, grip[2]],
            Coat::Rope,
        ));
    }
    parts.push(limb(
        &[
            [grip[0] - 0.18, grip[1], grip[2] - 0.04, 0.050],
            [grip[0] - 0.42, DECK + 0.16, grip[2] - 0.34, 0.050],
            [grip[0] - 0.70, DECK + 0.05, grip[2] - 0.52, 0.050],
            [grip[0] - 0.88, DECK - 0.02, grip[2] - 0.86, 0.050],
            [grip[0] - 0.92, 0.02, grip[2] - 0.98, 0.050],
        ],
        [8, 3],
        Coat::Rope,
    ));
    parts.extend(coil([-1.62, DECK, -0.95], 0.34, 3));
    // Somebody's seat, and what they had with them.
    parts.push(firm(worn(
        [0.46, 0.36, 0.40],
        0.03,
        [-0.85, DECK + 0.17, -1.62],
        Coat::Lying(Hue::Teal, 0.09),
    )));
    parts.push(slab(
        [0.50, 0.04, 0.44],
        [-0.85, DECK + 0.365, -1.62],
        CREAM,
    ));
    parts.extend(bottle([-0.72, DECK + 0.38, -1.58], 0.30, Coat::Leaf));
    let hat = |line: &[(f32, f32)]| cut_round(line, 16, [-0.95, DECK + 0.385, -1.66], RED);
    parts.push(hat(&[
        (0.0, 0.0),
        (0.10, 0.0),
        (0.105, 0.05),
        (0.09, 0.10),
        (0.0, 0.14),
    ]));
    let mut root = nest(stone, bound(parts));
    attach(&mut root, footing_disc(ROUND - 0.12, 3.2));
    root.audio = fx::rigging_creak();
    root
}
