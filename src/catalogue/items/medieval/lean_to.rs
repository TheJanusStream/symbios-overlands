//! Lean-to - a poor Medieval outbuilding. A single slope of old straw on
//! crooked poles against a wall of woven hazel, open to the front: hay, a
//! patched sack, a basket, and a rake and a sickle hung up.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    boss, carried, drum, firm, footing, id_quat, jitter, limb, nest, prim, quat_mul, quat_x,
    quat_y, quat_z, slab, tipped, torus, with_cut, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::carpentry::{Roof, drape};
use super::coats::Coat;
use super::stores::{basket, bucket, sack, sheaf};

/// The trodden floor, and the back wall's face on Z.
const FLOOR: f32 = 0.20;
const BACK: f32 = 1.18;

pub struct LeanTo;

impl CatalogueEntry for LeanTo {
    fn slug(&self) -> &'static str {
        "lean_to"
    }
    fn name(&self) -> &'static str {
        "Lean-To"
    }
    fn description(&self) -> &'static str {
        "A slope of old straw on crooked poles against woven hazel, with hay, a sack and a rake kept dry."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Medieval]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MEDIEVAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A pole that never grew straight, from `foot` to `head`.
fn pole(foot: [f32; 3], head: [f32; 3], thick: f32, salt: usize) -> Generator {
    let at = |t: f32| {
        let bow = 0.09 * (t * PI).sin();
        [
            foot[0] + (head[0] - foot[0]) * t + bow * jitter(salt, 1),
            foot[1] + (head[1] - foot[1]) * t,
            foot[2] + (head[2] - foot[2]) * t + bow * jitter(salt, 2),
            thick * (1.0 - 0.25 * t),
        ]
    };
    limb(
        &[at(0.0), at(0.35), at(0.7), at(1.0)],
        [7, 3],
        Coat::GreyPost,
    )
}

/// A hurdle of woven hazel between stakes, standing on the origin.
fn hurdle(wide: f32, tall: f32, salt: usize) -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [wide, tall, 0.07],
        [0.0, tall / 2.0 + 0.03, 0.0],
        Coat::Wattle,
    ))];
    let n = (wide / 0.42).round() as usize + 1;
    for i in 0..n {
        let x = wide * (i as f32 / (n - 1) as f32 - 0.5);
        let over = 0.10 + 0.05 * jitter(i, salt);
        parts.push(limb(
            &[
                [x, -0.05, 0.0, 0.044],
                [x + 0.02 * jitter(i, salt + 1), tall * 0.5, 0.0, 0.041],
                [x, tall + over, 0.0, 0.034],
            ],
            [6, 2],
            Coat::GreyPost,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let ground = firm(worn(
        [4.2, FLOOR + 0.04, 3.2],
        0.05,
        [0.0, (FLOOR - 0.04) / 2.0, 0.0],
        Coat::Earth,
    ));
    let mut parts = vec![footing(4.2, 3.2, [0.0, 0.0], 3.0)];
    // The hazel walls: the whole back, half of each side, daubed at the back
    // where the wind comes in.
    parts.extend(carried(
        hurdle(3.7, 1.75, 3),
        [0.0, FLOOR, BACK],
        id_quat(),
        1.0,
    ));
    for (e, tall) in [(-1.0, 1.35), (1.0, 1.05)] {
        parts.extend(carried(
            hurdle(1.5, tall, 8),
            [e * 1.85, FLOOR, BACK - 0.78],
            quat_y(FRAC_PI_2),
            1.0,
        ));
    }
    // Mud daubed along its foot, against the draught.
    parts.push(worn(
        [3.66, 0.52, 0.17],
        0.08,
        [0.0, FLOOR + 0.24, BACK],
        Coat::Mud,
    ));

    // Poles, plates and rafters.
    for (i, x) in [-1.82, 0.08, 1.80].into_iter().enumerate() {
        parts.push(pole([x, 0.05, -1.22], [x + 0.05, 1.86, -1.18], 0.075, i));
        parts.push(pole(
            [x, 0.05, BACK + 0.09],
            [x, 2.78, BACK + 0.06],
            0.070,
            i + 4,
        ));
    }
    for (y, z) in [(1.84, -1.18), (2.68, BACK + 0.06)] {
        parts.push(limb(
            &[
                [-2.10, y + 0.03, z, 0.062],
                [-0.7, y - 0.045, z, 0.066],
                [0.7, y - 0.055, z, 0.064],
                [2.10, y + 0.03, z, 0.058],
            ],
            [7, 3],
            Coat::GreyPost,
        ));
    }
    for i in 0..6 {
        let x = -1.85 + 0.74 * i as f32;
        parts.push(limb(
            &[
                [x, 1.80, -1.42, 0.038],
                [x + 0.03, 2.73, BACK + 0.12, 0.044],
            ],
            [6, 2],
            Coat::GreyPost,
        ));
    }
    // One slope of old straw, ragged at its foot, held down by withies and
    // two stones.
    let roof = Roof {
        at: [0.0, 1.80, BACK + 0.24],
        long: 4.30,
        run: 2.98,
        rise: 1.06,
        sag: 0.13,
        thick: 0.20,
    };
    let mut straw = roof.slopes(Coat::OldThatch, true);
    straw.truncate(2);
    parts.extend(straw);
    parts.push(roof.ridge(0.12, Coat::OldThatch));
    let on = |x: f32, t: f32, up: f32| {
        // A point on the straw, `t` of the way down it.
        [
            x,
            roof.ridge_at(x) - roof.rise * t + 0.21 + up,
            roof.at[2] - roof.run * t,
        ]
    };
    for (t, thick) in [(0.30, 0.026), (0.72, 0.026)] {
        parts.push(limb(
            &[-2.12_f32, -1.4, -0.7, 0.0, 0.7, 1.4, 2.12].map(|x| {
                let [x, y, z] = on(x, t, 0.0);
                [x, y, z, thick]
            }),
            [6, 2],
            Coat::Withy,
        ));
    }
    for x in [-1.3, 0.1, 1.4] {
        let [a, b] = [on(x, 0.08, 0.0), on(x + 0.10, 0.94, 0.0)];
        parts.push(limb(
            &[[a[0], a[1], a[2], 0.022], [b[0], b[1], b[2], 0.022]],
            [6, 2],
            Coat::Withy,
        ));
    }
    for (x, t) in [(-0.62, 0.52), (0.85, 0.50)] {
        parts.push(boss(
            [0.15, 0.09, 0.12],
            [7, 10],
            on(x, t, 0.04),
            Coat::FieldStone,
        ));
    }

    // Hay heaped in the corner, a sheaf, a sack with a patch, a basket.
    parts.push(boss(
        [0.95, 0.72, 0.62],
        [10, 16],
        [-0.95, FLOOR + 0.12, 0.55],
        Coat::Hay,
    ));
    parts.push(boss(
        [0.50, 0.42, 0.45],
        [8, 14],
        [-0.20, FLOOR + 0.06, 0.40],
        Coat::Hay,
    ));
    parts.extend(sheaf([0.52, FLOOR, 0.86], 0.95, Coat::Hay, Coat::Withy));
    parts.extend(carried(
        sack(0.27, 0.74),
        [1.32, FLOOR, 0.62],
        quat_y(-0.3),
        1.0,
    ));
    parts.push(tipped(
        drape(
            [0.17, 0.17, 0.03],
            [1.27, FLOOR + 0.30, 0.402],
            0.01,
            Coat::RedCloth,
        ),
        quat_z(0.2),
    ));
    parts.extend(carried(
        basket(0.27, 0.27, Some(Coat::Leaf)),
        [0.72, FLOOR, 0.02],
        id_quat(),
        1.0,
    ));
    parts.extend(bucket([1.45, FLOOR, -0.35], 0.16, Coat::Water));

    // A rake leans on the front pole; a sickle hangs from it.
    let rake = [
        limb(
            &[[0.0, 0.0, 0.0, 0.020], [0.0, 1.75, 0.0, 0.017]],
            [6, 2],
            Coat::Withy,
        ),
        slab([0.46, 0.045, 0.045], [0.0, 1.75, 0.0], Coat::GreyWood),
    ];
    let mut rake = rake.to_vec();
    for i in 0..6 {
        rake.push(drum(
            0.010,
            0.11,
            5,
            [-0.19 + 0.076 * i as f32, 1.69, -0.01],
            Coat::Withy,
        ));
    }
    parts.extend(carried(
        rake,
        [-1.52, FLOOR - 0.02, -1.42],
        quat_mul(quat_z(0.17), quat_x(0.10)),
        1.0,
    ));
    let blade = with_cut(
        torus(0.017, 0.19, Coat::Steel.into()),
        [0.0, 0.62],
        [0.0, 1.0],
        0.0,
    );
    parts.push(prim(blade, [1.82, 1.38, -1.272], quat_x(-FRAC_PI_2)));
    parts.push(limb(
        &[[2.01, 1.38, -1.272, 0.024], [2.02, 1.21, -1.272, 0.027]],
        [6, 2],
        Coat::Withy,
    ));
    parts.push(drum(0.012, 0.16, 5, [1.82, 1.60, -1.262], Coat::Rope));
    nest(ground, parts)
}
