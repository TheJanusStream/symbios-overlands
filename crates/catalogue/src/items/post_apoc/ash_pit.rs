//! Ash pit - a Post-Apocalypse prop of its poor end: the hearth of people
//! who own little and share it (#972). The fire burns low in the wheel of a
//! lorry, a dented blue kettle hangs over it from three pipes, two mugs
//! stand on the stones, and a bench out of a bus is pulled up to it.

use std::f32::consts::TAU;

use crate::items::util::{
    boss, cushion, cut_round, drum, firm, hoop, jitter, limb, nest, plus, quat_mul, quat_x, quat_y,
    slab, tipped, turned, turns,
};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BONE, CORAL, Coat, Hue, SUN, TURQUOISE};
use super::garden::{flowers, grass};
use super::salvage::{bound, pot, rod};

pub struct AshPit;

impl CatalogueEntry for AshPit {
    fn slug(&self) -> &'static str {
        "ash_pit"
    }
    fn name(&self) -> &'static str {
        "Ash Pit"
    }
    fn description(&self) -> &'static str {
        "Hearth in a lorry's wheel: a kettle on three pipes, mugs on the stones, a bus seat beside it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::POSTAPOC_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the hearth lies, before the bench.
const HEARTH: [f32; 3] = [0.0, 0.0, -0.30];

fn build_tree() -> Generator {
    // The wheel of a lorry, its tyre long gone, on a bed of sand.
    let wheel = [
        (0.0, 0.10),
        (0.30, 0.10),
        (0.34, 0.30),
        (0.40, 0.33),
        (0.43, 0.30),
        (0.38, 0.26),
        (0.38, 0.06),
        (0.43, 0.02),
        (0.40, -0.02),
        (0.0, -0.02),
    ];
    let root = firm(cut_round(&wheel, 26, HEARTH, Coat::Worn(Hue::Rust)));
    let at = |turn: f32, out: f32, y: f32| plus(HEARTH, [out * turn.cos(), y, out * turn.sin()]);
    let mut parts = vec![drum(0.295, 0.11, 26, at(0.0, 0.0, 0.15), Coat::Dark)];
    // Embers between charred billets.
    for (i, turn) in turns(7) {
        let out = 0.08 + 0.10 * (i % 2) as f32;
        let half = [0.055, 0.035, 0.05].map(|v| v * (1.0 + 0.25 * jitter(i, 1)));
        parts.push(boss(half, [6, 10], at(turn, out, 0.205), Coat::Ember));
    }
    for (i, turn) in turns(5) {
        let turn = turn + 0.35;
        parts.push(rod(
            at(turn, 0.27, 0.20),
            at(turn + 2.7, 0.07, 0.29 + 0.025 * i as f32),
            0.032,
            if i == 3 { Coat::Wood } else { Coat::Dark },
        ));
    }
    // Stones round it, no two alike.
    let stones: Vec<(f32, f32)> = turns(9)
        .map(|(i, turn)| (turn + 0.12 * jitter(i, 3), 1.0 + 0.22 * jitter(i, 4)))
        .collect();
    for (i, &(turn, s)) in stones.iter().enumerate() {
        let stone = cushion(
            [0.115 * s, 0.085 * s, 0.10 * s],
            [0.75; 2],
            [6, 10],
            at(turn, 0.555, 0.045),
            if i % 3 == 1 { BONE } else { Coat::Broken },
        );
        parts.push(tipped(stone, quat_y(-turn + 0.3 * jitter(i, 5))));
    }

    // Three pipes tied at the top, and the kettle on its chain.
    let crown = [HEARTH[0], 1.30, HEARTH[2]];
    for (i, turn) in turns(3) {
        let turn = turn + 0.62;
        let foot = at(turn, 0.70, -0.06);
        let past = [0, 1, 2].map(|k| crown[k] + (crown[k] - foot[k]) * (0.08 + 0.02 * i as f32));
        parts.push(rod(foot, past, 0.021, Coat::Steel));
    }
    parts.push(drum(0.050, 0.07, 10, crown, Coat::Rubber));
    parts.push(rod(
        crown,
        plus(crown, [0.0, -0.52, 0.0]),
        0.010,
        Coat::Iron,
    ));
    let pot_at = plus(crown, [0.0, -0.80, 0.0]);
    let kettle = [
        (0.0, 0.0),
        (0.13, 0.0),
        (0.165, 0.05),
        (0.155, 0.13),
        (0.10, 0.19),
        (0.10, 0.205),
        (0.03, 0.225),
        (0.0, 0.225),
    ];
    parts.push(cut_round(&kettle, 20, pot_at, TURQUOISE));
    parts.push(boss(
        [0.026; 3],
        [6, 8],
        plus(pot_at, [0.0, 0.242, 0.0]),
        Coat::Dark,
    ));
    parts.push(drum(
        0.168,
        0.022,
        20,
        plus(pot_at, [0.0, 0.055, 0.0]),
        BONE,
    ));
    let hook = |x: f32, y: f32| plus(pot_at, [x, y, 0.0]);
    let [a, b, c, d, e] = [
        [-0.13, 0.15],
        [-0.14, 0.26],
        [0.0, 0.33],
        [0.14, 0.26],
        [0.13, 0.15],
    ]
    .map(|[x, y]| {
        let [x, y, z] = hook(x, y);
        [x, y, z, 0.011]
    });
    parts.push(limb(&[a, b, c, d, e], [6, 3], Coat::Iron));
    parts.push(rod(
        plus(pot_at, [0.10, 0.07, -0.08]),
        plus(pot_at, [0.20, 0.17, -0.16]),
        0.022,
        TURQUOISE,
    ));

    // Mugs on two of the stones.
    for (i, coat) in [(6, SUN), (8, CORAL)] {
        let (turn, s) = stones[i];
        let foot = at(turn, 0.555, 0.035 + 0.085 * s);
        parts.push(drum(0.042, 0.10, 12, plus(foot, [0.0, 0.05, 0.0]), coat));
        parts.push(drum(
            0.036,
            0.012,
            12,
            plus(foot, [0.0, 0.098, 0.0]),
            Coat::Seeds,
        ));
        parts.push(tipped(
            hoop(
                [0.030, 0.010],
                [5, 10],
                plus(foot, [0.050, 0.052, 0.0]),
                coat,
            ),
            quat_x(TAU / 4.0),
        ));
    }

    // The bench from a bus, its cloth faded, on its own two feet.
    let seat = [0.02, 0.0, 0.64];
    let turn = quat_y(0.08);
    let on = |x: f32, y: f32, z: f32| plus(seat, turned(turn, [x, y, z]));
    let pad = |half: [f32; 3], place: [f32; 3], lean: f32, coat: Coat| {
        tipped(
            cushion(half, [0.35, 0.30], [10, 20], place, coat),
            quat_mul(turn, quat_x(lean)),
        )
    };
    for x in [-0.235, 0.235] {
        parts.push(firm(pad(
            [0.225, 0.075, 0.21],
            on(x, 0.42, -0.02),
            0.04,
            Coat::Cloth(Hue::Denim),
        )));
        parts.push(firm(pad(
            [0.222, 0.27, 0.060],
            on(x, 0.73, 0.20),
            0.16,
            Coat::Cloth(Hue::Denim),
        )));
        parts.push(pad([0.19, 0.07, 0.066], on(x, 0.915, 0.222), 0.16, CORAL));
    }
    for x in [-0.40, 0.40] {
        parts.push(rod(
            on(x, 0.0, -0.14),
            on(x, 0.37, -0.12),
            0.020,
            Coat::Steel,
        ));
        parts.push(rod(on(x, 0.0, 0.17), on(x, 0.40, 0.17), 0.020, Coat::Steel));
        parts.push(rod(
            on(x, 0.36, -0.15),
            on(x, 0.37, 0.22),
            0.020,
            Coat::Steel,
        ));
    }
    parts.push(rod(
        on(-0.36, 1.00, 0.255),
        on(0.36, 1.00, 0.255),
        0.020,
        Coat::Chrome,
    ));
    for x in [-0.36, 0.36] {
        parts.push(rod(
            on(x, 1.005, 0.255),
            on(x, 0.86, 0.225),
            0.018,
            Coat::Chrome,
        ));
    }
    parts.push(slab([0.80, 0.03, 0.32], on(0.0, 0.345, 0.0), Coat::Iron));
    parts.push(tipped(
        crate::items::util::seat(on(0.0, 0.485, -0.03), 2),
        turn,
    ));

    // A tin of poppies: there is always somebody.
    let tin = [0.68, 0.0, 0.40];
    parts.extend(pot(0.09, 0.19, tin, BONE));
    parts.extend(flowers(
        plus(tin, [0.0, 0.20, 0.0]),
        0.08,
        0.24,
        5,
        [CORAL, SUN],
        1,
    ));
    for (i, [x, z]) in [[-0.74, 0.30], [0.80, -0.10], [-0.66, -0.74], [0.52, 0.80]]
        .into_iter()
        .enumerate()
    {
        parts.extend(grass([x, 0.0, z], 0.20 + 0.04 * (i % 2) as f32, i % 3));
    }
    nest(root, bound(parts))
}
