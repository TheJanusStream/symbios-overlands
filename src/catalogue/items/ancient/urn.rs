//! Urn - an AncientClassical prop. A prize amphora on a marble step, painted
//! as the potters of Athens did it: black glaze, a key round its shoulder,
//! and on its belly the two great eyes that keep bad luck away. An oil jar
//! stands beside it, and two wine jars lean where the carter left them.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    boss, firm, hoop, id_quat, limb, nest, plus, quat_mul, quat_x, quat_y, quat_z, slab, thrown,
    tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{Amphora, dove, jar};
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct Urn;

impl CatalogueEntry for Urn {
    fn slug(&self) -> &'static str {
        "urn"
    }
    fn name(&self) -> &'static str {
        "Urn"
    }
    fn description(&self) -> &'static str {
        "A painted amphora with watchful eyes on a marble step, a blue oil jar and two wine jars beside it."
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

/// The step's top.
const STEP: f32 = 0.20;
/// The great amphora.
const PRIZE: Amphora = Amphora {
    foot: [-0.16, STEP - 0.01, 0.12],
    radius: 0.40,
    height: 1.30,
};

/// A painted band round the great amphora, from the share `from` of its
/// height to `to`: it stands a hair proud of the glaze.
fn band(from: f32, to: f32, coat: Coat) -> Generator {
    let outline: Vec<(f32, f32)> = (0..=4)
        .map(|i| {
            let t = from + (to - from) * i as f32 / 4.0;
            (PRIZE.girth(t) + 0.006, t * PRIZE.height)
        })
        .collect();
    crate::catalogue::items::util::cut_round(&outline, 28, PRIZE.foot, coat)
}

/// What is painted on the great amphora: a key round its shoulder, rays from
/// its foot, and two eyes to the front and two to the back.
fn painting() -> Vec<Generator> {
    let mut parts = vec![
        band(0.40, 0.605, Coat::Clay),
        band(0.70, 0.765, Coat::Clay),
        band(0.625, 0.64, Coat::Red),
    ];
    let mut rays = Relief::new(1.0);
    for (_, turn) in turns(14) {
        let lean = 0.42;
        let (sin, cos) = turn.sin_cos();
        let out = PRIZE.girth(0.15) + 0.012;
        rays = rays.leaf(
            Coat::Clay,
            [out * sin, 0.15 * PRIZE.height, -out * cos],
            [0.030, 0.004, 0.115],
            quat_mul(quat_y(-turn), quat_x(-lean)),
        );
    }
    parts.push(rays.at(PRIZE.foot, id_quat()));
    // The eyes: rings of black, cream and black, a brow over each. The two
    // large ones are parts of their own, for they are looked at closest.
    let mut eyes = Relief::new(1.0);
    let y = 0.515 * PRIZE.height;
    for turn in [-0.44, 0.44, TAU / 2.0 - 0.44, TAU / 2.0 + 0.44_f32] {
        let (sin, cos) = turn.sin_cos();
        let on = |out: f32, up: f32| {
            let out = PRIZE.girth(0.5) + out;
            [out * sin, y + up, -out * cos]
        };
        let flat = |lean: f32| quat_mul(quat_y(-turn), quat_x(lean));
        for (coat, half, out) in [
            (Coat::Black, [0.155, 0.092], -0.014),
            (Coat::Cream, [0.133, 0.073], -0.004),
        ] {
            parts.push(tipped(
                boss(
                    [half[0], half[1], 0.022],
                    [8, 26],
                    plus(PRIZE.foot, on(out, 0.0)),
                    coat,
                ),
                flat(0.0),
            ));
        }
        for (coat, half, out) in [
            (Coat::Black, [0.066, 0.066], 0.012),
            (Coat::Red, [0.046, 0.046], 0.018),
            (Coat::Black, [0.022, 0.022], 0.024),
        ] {
            eyes = eyes.leaf(coat, on(out, 0.0), [half[0], 0.012, half[1]], flat(0.0));
        }
        // The brow follows the belly.
        let brow: Vec<[f32; 4]> = (0..5)
            .map(|i| {
                let along = i as f32 / 2.0 - 1.0;
                let (sin, cos) = (turn + 0.40 * along).sin_cos();
                let up = 0.118 - 0.030 * along * along;
                let out = PRIZE.girth(0.515 + up / PRIZE.height) + 0.004;
                let [x, y, z] = plus(PRIZE.foot, [out * sin, y + up, -out * cos]);
                [x, y, z, 0.013 - 0.006 * along.abs()]
            })
            .collect();
        parts.push(limb(&brow, [6, 3], Coat::Black));
    }
    parts.push(eyes.at(PRIZE.foot, id_quat()));
    // The key on the shoulder, hook by hook.
    let mut key = Relief::new(1.0);
    for (_, turn) in turns(18) {
        let (sin, cos) = turn.sin_cos();
        let out = PRIZE.girth(0.733) + 0.004;
        let turned = quat_mul(quat_y(-turn), quat_x(0.95));
        let at = |along: f32, up: f32| {
            let local = crate::catalogue::items::util::turned(turned, [along, up, 0.0]);
            plus([out * sin, 0.733 * PRIZE.height, -out * cos], local)
        };
        for (along, up, wide, tall) in [
            (0.0, -0.030, 0.105, 0.010),
            (-0.030, 0.0, 0.012, 0.055),
            (0.0, 0.026, 0.060, 0.012),
            (0.026, 0.010, 0.012, 0.040),
        ] {
            key = key.leaf(
                Coat::Black,
                at(along, up),
                [wide / 2.0, 0.006, tall / 2.0],
                turned,
            );
        }
    }
    parts.push(key.at(PRIZE.foot, id_quat()));
    parts
}

/// The oil jar: blue, with a gold neck and one handle.
fn oil_jar(foot: [f32; 3]) -> Vec<Generator> {
    let outline = [
        (0.0, 0.0),
        (0.10, 0.0),
        (0.105, 0.03),
        (0.075, 0.05),
        (0.135, 0.12),
        (0.165, 0.30),
        (0.145, 0.42),
        (0.050, 0.49),
        (0.042, 0.62),
        (0.085, 0.67),
        (0.070, 0.675),
        (0.0, 0.62),
    ];
    let mut parts = vec![firm(thrown(&outline, 22, foot, Coat::Blue))];
    for (radius, y, coat) in [
        (0.160, 0.22, Coat::Gold),
        (0.167, 0.31, Coat::Cream),
        (0.150, 0.41, Coat::Gold),
        (0.045, 0.52, Coat::Gold),
    ] {
        parts.push(hoop(
            [radius, 0.010],
            [6, 22],
            plus(foot, [0.0, y, 0.0]),
            coat,
        ));
    }
    let [x, y, z] = foot;
    parts.push(crate::catalogue::items::util::limb(
        &[
            [x + 0.04, y + 0.62, z, 0.014],
            [x + 0.12, y + 0.62, z, 0.016],
            [x + 0.15, y + 0.52, z, 0.016],
            [x + 0.13, y + 0.42, z, 0.014],
        ],
        [7, 3],
        Coat::Blue,
    ));
    parts
}

fn build_tree() -> Generator {
    let step = firm(worn(
        [1.62, 0.36, 1.17],
        0.03,
        [0.0, STEP - 0.29, 0.08],
        Coat::Marble,
    ));
    let mut parts = PRIZE.of(Coat::Black);
    // The slab the jars stand on, a red fillet under its lip.
    parts.push(firm(worn(
        [1.50, 0.11, 1.05],
        0.02,
        [0.0, STEP - 0.055, 0.08],
        Coat::Marble,
    )));
    parts.push(slab(
        [1.53, 0.035, 1.08],
        [0.0, STEP - 0.10, 0.08],
        Coat::Red,
    ));
    parts.extend(painting());
    parts.extend(oil_jar([0.46, STEP - 0.01, -0.12]));
    // Two wine jars on the ground lean on the step.
    parts.extend(jar(
        [0.98, -0.02, 0.10],
        0.92,
        quat_mul(quat_y(0.2), quat_z(0.30)),
        Coat::Clay,
    ));
    parts.extend(jar(
        [0.84, -0.02, 0.52],
        0.86,
        quat_mul(quat_y(-0.5), quat_z(0.32)),
        Coat::PaleClay,
    ));
    // Olives spilled on the step, and a dove come for them.
    for (i, [x, z]) in [[0.10, -0.30], [0.17, -0.36], [0.04, -0.38], [0.22, -0.29]]
        .into_iter()
        .enumerate()
    {
        parts.push(boss(
            [0.020, 0.017, 0.026],
            [6, 8],
            [x, STEP + 0.013, z],
            [Coat::Laurel, Coat::Black][i % 2],
        ));
    }
    parts.extend(dove([-0.52, STEP, -0.24], -0.7, Coat::Cream));
    nest(step, bind(parts))
}
