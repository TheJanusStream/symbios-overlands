//! Hedge hut - the High-Fantasy *poor* landmark. A hedge-witch lives in the
//! stump of a great tree: a round door between its roots, a candle in its
//! window, and a hat of old thatch pulled down over it, bent like its owner's.
//! The stove pipe comes out at the side, a bough of the tree still blossoms,
//! and the cat waits by the brew.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cone, cushion, cut_round, finish, firm, footing, hoop, id_quat, limb, nest, plus, prim,
    quat_mul, quat_x, quat_y, quat_z, round, thrown, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::Coat;
use super::fx;
use super::growth::{RED, Toadstool, cat, root, tuft};
use super::ornament::{Door, lantern, round_window};

pub struct HedgeHut;

impl CatalogueEntry for HedgeHut {
    fn slug(&self) -> &'static str {
        "hedge_hut"
    }
    fn name(&self) -> &'static str {
        "Hedge Hut"
    }
    fn description(&self) -> &'static str {
        "Witch's hut in a great stump: round door between the roots, bent hat of thatch, crooked smoking stove pipe."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Old iron: the stove pipe and the pot.
fn iron() -> SovereignMaterialSettings {
    finish([0.060, 0.055, 0.070], 0.6, 0.45)
}

/// The stump and its roots, spread where the door does not stand.
fn stump() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..9 {
        let turn = TAU * (i as f32 + 0.5) / 9.0 - TAU / 4.0;
        let thick = 0.36 + 0.07 * (i % 3) as f32;
        let reach = 1.05 + 0.25 * ((i * 2) % 3) as f32;
        parts.push(firm(root(
            turn,
            [1.78, 1.05 + 0.15 * (i % 2) as f32],
            reach,
            thick,
            i,
        )));
    }
    // Shelves of fungus on the shady side.
    for (i, [turn, y]) in [[2.75, 1.25], [2.95, 1.55], [2.70, 1.85], [0.35, 1.70]]
        .into_iter()
        .enumerate()
    {
        let r = 0.26 - 0.03 * i as f32;
        parts.push(cushion(
            [r, 0.055, r],
            [0.8, 1.0],
            [6, 14],
            round(turn, 1.86, y),
            Coat::Cream,
        ));
    }
    parts
}

/// The bough that would not die, its blossom, and the lantern on it.
fn bough() -> Vec<Generator> {
    let mut parts = vec![
        limb(
            &[
                [1.35, 1.50, -0.70, 0.24],
                [1.85, 1.95, -1.00, 0.19],
                [2.35, 2.15, -1.25, 0.145],
                [2.70, 2.60, -1.40, 0.105],
                [3.10, 2.80, -1.72, 0.070],
                [3.35, 3.15, -1.90, 0.030],
            ],
            [9, 3],
            Coat::Bark,
        ),
        limb(
            &[
                [2.60, 2.42, -1.35, 0.075],
                [2.78, 2.30, -1.75, 0.055],
                [2.72, 2.42, -2.10, 0.030],
            ],
            [7, 3],
            Coat::Bark,
        ),
        tuft(
            [3.20, 3.18, -1.80],
            [0.62, 0.42, 0.58],
            12,
            4,
            Coat::Blossom,
        ),
        tuft([2.62, 2.95, -1.35], [0.42, 0.28, 0.40], 9, 7, Coat::Leaf),
        tuft([2.72, 2.52, -2.15], [0.30, 0.20, 0.30], 8, 9, Coat::Blossom),
        limb(
            &[[2.76, 2.32, -1.78, 0.012], [2.76, 2.00, -1.78, 0.012]],
            [5, 2],
            Coat::Wood,
        ),
    ];
    parts.extend(lantern(
        [2.76, 2.02, -1.78],
        0.52,
        Some(Lamp::Flame { over: 1.6 }),
    ));
    parts
}

/// The stove pipe: out of the thatch, up, and never straight.
fn pipe() -> Vec<Generator> {
    const MOUTH: [f32; 3] = [-2.02, 4.72, 0.42];
    let [x, y, z] = MOUTH;
    let mut parts = vec![
        limb(
            &[
                [-0.95, 3.25, 0.25, 0.17],
                [-1.65, 3.30, 0.32, 0.17],
                [-1.86, 3.50, 0.35, 0.17],
                [-1.80, 3.95, 0.37, 0.165],
                [-2.02, 4.30, 0.40, 0.165],
                [x, y, z, 0.165],
            ],
            [12, 4],
            iron(),
        ),
        limb(
            &[[x, y - 0.05, z, 0.02], [x, y + 0.26, z, 0.02]],
            [5, 2],
            iron(),
        ),
        prim(cone(0.33, 0.22, 12, iron()), [x, y + 0.30, z], quat_z(0.14)),
    ];
    for (at, turn) in [([-1.84, 3.68, 0.355], 0.0), ([-2.02, 4.60, 0.42], 0.0)] {
        parts.push(tipped(
            hoop([0.175, 0.026], [6, 14], at, Coat::OldGold),
            quat_z(turn),
        ));
    }
    parts.push(fx::chimney_smoke([x, y + 0.35, z], 0x0A5C_5304));
    parts
}

/// The pot on its fire, its brew the one bit of mana the house has.
fn brew() -> Vec<Generator> {
    const AT: [f32; 3] = [-1.75, 0.0, -2.75];
    let pot = [
        (0.0, 0.14),
        (0.22, 0.17),
        (0.34, 0.34),
        (0.33, 0.52),
        (0.26, 0.60),
        (0.30, 0.65),
        (0.25, 0.64),
        (0.0, 0.55),
    ];
    let mut parts = vec![
        firm(thrown(&pot, 18, AT, iron())),
        lit(
            cut_round(
                &[(0.0, 0.52), (0.27, 0.55), (0.265, 0.595), (0.0, 0.605)],
                16,
                AT,
                Coat::Mana,
            ),
            Lamp::Bulb { over: 0.7 },
        ),
        // The ladle left in it.
        limb(
            &[
                [AT[0] + 0.02, 0.56, AT[2], 0.018],
                [AT[0] + 0.26, 0.92, AT[2] - 0.06, 0.016],
                [AT[0] + 0.32, 0.93, AT[2] - 0.07, 0.016],
            ],
            [6, 2],
            Coat::Wood,
        ),
    ];
    for i in 0..5 {
        let turn = TAU * i as f32 / 5.0;
        let log = limb(
            &[
                {
                    let [x, y, z] = plus(AT, round(turn, 0.42, 0.04));
                    [x, y, z, 0.060]
                },
                {
                    let [x, y, z] = plus(AT, round(turn, 0.06, 0.12));
                    [x, y, z, 0.052]
                },
            ],
            [7, 2],
            Coat::Bark,
        );
        parts.push(log);
    }
    for i in 0..3 {
        let bubble = plus(AT, round(2.2 * i as f32, 0.13, 0.61));
        let r = 0.05 - 0.01 * i as f32;
        parts.push(boss([r; 3], [6, 8], bubble, Coat::ManaGem));
    }
    parts
}

/// What stands and hangs about the door.
fn yard() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, [x, z]) in [[0.02, -2.42], [0.12, -2.95], [-0.08, -3.45]]
        .into_iter()
        .enumerate()
    {
        let r = 0.40 - 0.05 * i as f32;
        parts.push(firm(cushion(
            [r, 0.09, r * 0.72],
            [0.4, 0.9],
            [6, 14],
            [x, 0.03, z],
            Coat::Rock,
        )));
    }
    // The broom.
    parts.push(limb(
        &[
            [0.98, 0.42, -2.42, 0.028],
            [0.90, 1.05, -2.22, 0.026],
            [0.86, 1.75, -1.98, 0.024],
        ],
        [6, 2],
        Coat::Wood,
    ));
    let twigs = [
        (0.0, -0.44),
        (0.135, -0.42),
        (0.125, -0.22),
        (0.055, -0.04),
        (0.0, 0.0),
    ];
    parts.push(tipped(
        thrown(&twigs, 9, [0.98, 0.47, -2.44], Coat::Thatch),
        quat_mul(quat_x(0.28), quat_z(0.10)),
    ));
    // Herbs drying in a row under the eaves.
    for i in 0..4 {
        let turn = -TAU / 4.0 - 0.62 - 0.19 * i as f32;
        let [x, _, z] = round(turn, 2.22, 0.0);
        let long = 0.36 + 0.07 * (i % 2) as f32;
        parts.push(limb(
            &[[x, 2.72, z, 0.011], [x, 2.36, z, 0.011]],
            [5, 2],
            Coat::Rope,
        ));
        let bundle = [
            (0.0, -long),
            (0.10, -long * 0.85),
            (0.075, -long * 0.4),
            (0.025, -0.02),
            (0.0, 0.03),
        ];
        let coat = [Coat::Leaf, Coat::Wisteria, Coat::Moss, Coat::Blossom][i];
        parts.push(thrown(&bundle, 8, [x, 2.40, z], coat));
    }
    // Firewood, and the cat's stump.
    for (i, [x, y]) in [
        [0.0, 0.10],
        [0.24, 0.10],
        [0.48, 0.10],
        [0.12, 0.29],
        [0.36, 0.29],
    ]
    .into_iter()
    .enumerate()
    {
        let long = 0.62 + 0.05 * (i % 2) as f32;
        let x = 2.12 + x;
        parts.push(limb(
            &[[x, y, 0.45, 0.115], [x + 0.02, y, 0.45 + long, 0.110]],
            [9, 2],
            Coat::Bark,
        ));
    }
    let block = [(0.30, -0.10), (0.25, 0.10), (0.25, 0.40), (0.0, 0.41)];
    parts.push(firm(cut_round(&block, 14, [-1.02, 0.0, -2.52], Coat::Bark)));
    parts.extend(cat([-1.02, 0.40, -2.52], 0.45, 0.52));
    for (foot, height, radius, turn) in [
        ([1.55, 0.0, -2.35], 0.52, 0.26, 5.6),
        ([1.90, 0.0, -2.25], 0.30, 0.15, 5.9),
        ([1.42, 0.0, -2.68], 0.22, 0.11, 4.6),
        ([-2.55, 0.0, -1.30], 0.40, 0.20, 3.4),
    ] {
        parts.extend(
            Toadstool {
                foot,
                height,
                radius,
                turn,
                spots: 6,
                ..RED
            }
            .build(),
        );
    }
    parts
}

fn build_tree() -> Generator {
    let trunk = firm(limb(
        &[
            [0.0, -0.30, 0.0, 2.10],
            [0.0, 0.30, 0.0, 1.98],
            [0.0, 1.10, 0.0, 1.84],
            [0.0, 2.00, 0.0, 1.80],
            [0.0, 2.70, 0.0, 1.84],
        ],
        [26, 2],
        Coat::Bark,
    ));
    let hat = Hat {
        eaves: [0.0, 2.52, 0.0],
        radius: 2.72,
        height: 3.55,
        lean: [1.05, -0.20],
        slates: Coat::Thatch,
        trim: Coat::Rope,
    };
    let mut parts = stump();
    parts.extend(hat.build());
    parts.push(hat.band(0.20));
    parts.push(hat.band(0.52));
    for (i, [turn, out, up]) in [[-2.2, 1.95, 0.34], [-0.7, 1.55, 0.72], [1.6, 1.75, 0.50]]
        .into_iter()
        .enumerate()
    {
        let at = plus(hat.eaves, round(turn, out, up));
        parts.push(tuft(at, [0.50, 0.12, 0.44], 8, i + 2, Coat::Moss));
    }
    let door = Door {
        half: 0.50,
        tall: 1.30,
        round: true,
        frame: Coat::Wood,
    };
    parts.extend(door.at([0.0, 0.16, -2.00], id_quat()));
    for (turn, y, r) in [
        (0.72_f32, 1.45, 0.36),
        (-1.35, 1.55, 0.30),
        (2.7, 1.5, 0.30),
    ] {
        let out = 1.86;
        let at = [-out * turn.sin(), y, -out * turn.cos()];
        parts.extend(round_window(at, r, quat_y(turn)));
    }
    parts.extend(bough());
    parts.extend(pipe());
    parts.extend(brew());
    parts.extend(yard());
    parts.push(footing(3.7, 3.6, [0.0, 0.0], 6.0));
    nest(trunk, parts)
}
