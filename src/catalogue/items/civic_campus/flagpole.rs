//! Flagpole - a Civic/Campus prop (#972). A white pole on three round steps
//! of stone, a gilt owl on its truck, and the university's flag: college
//! blue with a scarlet hoist and an owl's face in a cream round. The truck
//! turns with the room's wind, so the flag flies downwind.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    blade, boss, carried, cut_round, disc, firm, hoop, limb, nest, planted, quat_x, quat_y, slab,
    thrown, turning, vane,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, owl};

pub struct Flagpole;

impl CatalogueEntry for Flagpole {
    fn slug(&self) -> &'static str {
        "flagpole"
    }
    fn name(&self) -> &'static str {
        "Flagpole"
    }
    fn description(&self) -> &'static str {
        "A white pole on stone steps, a gilt owl on its tip and the blue flag of the university in the wind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The flag's length and height, and its middle's height.
const FLY: [f32; 2] = [2.1, 1.30];
const FLIES: f32 = 5.95;

/// How far the cloth stands out of its plane `out` along it.
fn wave(out: f32) -> f32 {
    0.075 * out * (out * 4.1).sin()
}

/// The flag about the pole, flying along +X: one cloth in waves, its hoist,
/// and the owl on both its faces.
fn flag() -> Vec<Generator> {
    const THICK: f32 = 0.0115;
    let run: Vec<[f32; 3]> = (0..13)
        .map(|i| {
            let out = 0.05 + FLY[0] * i as f32 / 12.0;
            [out, wave(out), THICK]
        })
        .collect();
    let mut parts = vec![
        planted(
            blade(
                0.0,
                &run,
                FLY[1] / (2.0 * THICK),
                [8, 2],
                Coat::BlueCloth.into(),
            ),
            [0.0, FLIES, 0.0],
            quat_x(FRAC_PI_2),
        ),
        slab(
            [0.17, FLY[1] - 0.02, 0.030],
            [0.115, FLIES, 0.0],
            Coat::RedCloth,
        ),
    ];
    let x = 0.76;
    // `quat_x` lays the wave's rise to -Z.
    let z = wave(x);
    for e in [-1.0_f32, 1.0] {
        let face = |r: f32, dx: f32, y: f32, proud: f32, coat: Coat| {
            disc(r, 0.03, 20, [x + dx, FLIES + y, z + e * proud], coat)
        };
        parts.push(face(0.34, 0.0, 0.0, 0.050, Coat::Paper));
        parts.push(face(0.23, 0.0, -0.02, 0.058, Coat::Gilt));
        for dx in [-0.095_f32, 0.095] {
            parts.push(face(0.085, dx, 0.03, 0.066, Coat::Paper));
            parts.push(face(0.040, dx, 0.03, 0.074, Coat::Blue));
        }
        parts.push(face(0.030, 0.0, -0.075, 0.068, Coat::Scarlet));
    }
    parts
}

fn build_tree() -> Generator {
    let steps = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.86, 0.0),
            (0.86, 0.18),
            (0.60, 0.18),
            (0.60, 0.38),
            (0.34, 0.38),
            (0.30, 0.66),
            (0.0, 0.66),
        ],
        8,
        [0.0; 3],
        Coat::OldStone,
    ));
    let truck = thrown(
        &[
            (0.0, 0.0),
            (0.07, 0.0),
            (0.085, 0.05),
            (0.05, 0.10),
            (0.0, 0.10),
        ],
        12,
        [0.0, 6.72, 0.0],
        Coat::Gilt,
    );
    let mut flown = flag();
    flown.extend(carried(
        owl(Coat::Gilt, Coat::Gilt),
        [0.0, 6.80, 0.0],
        quat_y(FRAC_PI_2),
        0.42,
    ));
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.60),
                (0.16, 0.60),
                (0.16, 0.74),
                (0.095, 0.82),
                (0.085, 1.40),
                (0.045, 6.74),
                (0.0, 6.74),
            ],
            12,
            [0.0; 3],
            Coat::White,
        )),
        hoop([0.098, 0.022], [6, 14], [0.0, 0.84, 0.0], Coat::Gilt),
        // The halyard on its cleat.
        limb(
            &[
                [0.0, 1.30, -0.13, 0.010],
                [0.0, 3.6, -0.115, 0.010],
                [0.0, 6.70, -0.06, 0.010],
            ],
            [4, 2],
            Coat::Canvas,
        ),
        slab([0.03, 0.20, 0.03], [0.0, 1.32, -0.12], Coat::Brass),
        boss(
            [0.05, 0.075, 0.035],
            [6, 8],
            [0.0, 1.30, -0.145],
            Coat::Canvas,
        ),
        // The flag turns about the truck.
        turning(truck, [0.0, 1.0, 0.0], vane([1.0, 0.0, 0.0]), flown),
    ];
    // A shield on the plinth's front: blue, with the open book's two leaves.
    parts.push(slab([0.24, 0.17, 0.03], [0.0, 0.52, -0.315], Coat::Blue));
    for e in [-1.0_f32, 1.0] {
        parts.push(slab(
            [0.075, 0.10, 0.02],
            [e * 0.042, 0.52, -0.335],
            Coat::Gilt,
        ));
    }
    parts.extend(fallen(
        &[
            [0.45, 0.18, -0.55],
            [-0.38, 0.38, -0.28],
            [-0.66, 0.18, 0.20],
            [0.2, 0.18, 0.70],
        ],
        3,
    ));
    nest(steps, parts)
}
