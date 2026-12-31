//! Bus shelter - a Civic/Campus *poor* secondary (#972). A swept copper roof
//! on four iron posts with curled brackets, sashes over a dark red
//! wainscot, a slatted bench and the timetable; the paint is worn, and
//! somebody forgot an umbrella and two books. It stands along the streets
//! of Berlin too, so it is light, and good from the back.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::util::{
    blade, boss, carried, cut_round, disc, firm, footing, id_quat, limb, nest, planted, quat_mul,
    quat_x, quat_y, quat_z, slab, thrown, tipped, turned,
};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::Coat;
use super::emblems::{fallen, open_book};

pub struct BusShelter;

impl CatalogueEntry for BusShelter {
    fn slug(&self) -> &'static str {
        "bus_shelter"
    }
    fn name(&self) -> &'static str {
        "Bus Shelter"
    }
    fn description(&self) -> &'static str {
        "An old iron shelter with a swept copper roof and a bench, on it two books and an umbrella left behind."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CAMPUS_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 26.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor's top, the posts' places and the eaves' height at the back.
const FLOOR: f32 = 0.16;
const POSTS: [f32; 2] = [1.62, 0.66];

/// The roof's height over the floor's plan at `z`: low at the back, swept up
/// over the kerb.
fn roof(z: f32) -> f32 {
    let t = (z - 0.95) / -1.9;
    2.40 + 0.30 * t + 0.16 * (PI * t).sin()
}

/// One wall of `wide` metres about x = 0 on z = 0: a wainscot under two
/// sashes, white bars between.
fn wall(wide: f32, sashes: u32) -> Vec<Generator> {
    vec![
        firm(slab(
            [wide, 0.66, 0.045],
            [0.0, FLOOR + 0.10 + 0.33, 0.0],
            Coat::Wine,
        )),
        slab([wide, 0.06, 0.10], [0.0, FLOOR + 0.79, 0.0], Coat::White),
        firm(slab(
            [wide, 1.18, 0.014],
            [0.0, FLOOR + 1.41, 0.0],
            Coat::Sash(sashes, 3),
        )),
        slab([wide, 0.07, 0.07], [0.0, FLOOR + 2.03, 0.0], Coat::White),
    ]
}

fn build_tree() -> Generator {
    let floor = firm(slab(
        [3.7, FLOOR, 1.75],
        [0.0, FLOOR / 2.0, 0.0],
        Coat::Flags,
    ));
    let [x, z] = POSTS;
    let mut parts = vec![footing(3.5, 1.55, [0.0, 0.0], 2.5)];
    // The roof: one sheet of copper, a white edge along its front.
    let run: Vec<[f32; 3]> = (0..9)
        .map(|i| {
            let along = 0.95 - 1.9 * i as f32 / 8.0;
            [0.95 - along, roof(along) - roof(0.95), 0.024]
        })
        .collect();
    parts.push(firm(planted(
        blade(-FRAC_PI_2, &run, 3.95 / 0.048, [10, 2], Coat::Seamed.into()),
        [0.0, roof(0.95), 0.95],
        id_quat(),
    )));
    parts.push(slab(
        [3.72, 0.10, 0.05],
        [0.0, roof(-0.90) - 0.035, -0.90],
        Coat::White,
    ));
    parts.push(slab(
        [3.72, 0.08, 0.05],
        [0.0, roof(0.90) - 0.045, 0.90],
        Coat::White,
    ));
    for ex in [-1.0_f32, 1.0] {
        for ez in [-1.0_f32, 1.0] {
            let [px, pz] = [ex * x, ez * z];
            let top = roof(pz) - 0.01;
            parts.push(firm(cut_round(
                &[
                    (0.0, 0.0),
                    (0.085, 0.0),
                    (0.085, 0.12),
                    (0.045, 0.18),
                    (0.038, top - FLOOR - 0.10),
                    (0.062, top - FLOOR - 0.06),
                    (0.062, top - FLOOR),
                    (0.0, top - FLOOR),
                ],
                8,
                [px, FLOOR, pz],
                Coat::Iron,
            )));
        }
        // The curl that carries the roof out over the kerb.
        parts.push(limb(
            &[
                [ex * x, 1.98, -z, 0.018],
                [ex * x, 2.20, -z - 0.05, 0.018],
                [ex * x, 2.42, -z - 0.17, 0.017],
                [ex * x, roof(-0.88) - 0.05, -0.89, 0.016],
            ],
            [6, 4],
            Coat::Iron,
        ));
        parts.push(limb(
            &[
                [ex * x, 2.24, -z - 0.05, 0.013],
                [ex * x, 2.31, -z - 0.17, 0.013],
                [ex * x, 2.22, -z - 0.20, 0.012],
                [ex * x, 2.21, -z - 0.13, 0.011],
            ],
            [5, 4],
            Coat::Iron,
        ));
    }
    parts.extend(carried(
        wall(2.0 * x - 0.06, 6),
        [0.0, 0.0, z],
        id_quat(),
        1.0,
    ));
    for e in [-1.0_f32, 1.0] {
        parts.extend(carried(
            wall(0.80, 2),
            [e * x, 0.0, z - 0.45],
            quat_y(FRAC_PI_2),
            1.0,
        ));
    }
    // The bench: three slats on iron feet that curl.
    for (i, at) in [0.20_f32, 0.34, 0.48].into_iter().enumerate() {
        parts.push(firm(slab(
            [2.3, 0.04, 0.12],
            [-0.30, 0.62 - 0.012 * i as f32, at],
            Coat::Oak,
        )));
    }
    parts.push(crate::items::util::seat([-0.30, 0.635, 0.35], 3));
    parts.push(tipped(
        slab([2.3, 0.14, 0.03], [-0.30, 0.93, 0.585], Coat::Oak),
        quat_x(0.12),
    ));
    for bx in [-1.30_f32, 0.70] {
        parts.push(limb(
            &[
                [bx, FLOOR, 0.18, 0.020],
                [bx, 0.40, 0.26, 0.020],
                [bx, 0.585, 0.20, 0.020],
                [bx, 0.585, 0.52, 0.020],
                [bx, 0.98, 0.60, 0.018],
            ],
            [6, 4],
            Coat::Iron,
        ));
    }
    // The timetable, inside on the back.
    parts.push(slab(
        [0.62, 0.86, 0.04],
        [1.18, FLOOR + 1.40, z - 0.045],
        Coat::Paper,
    ));
    parts.push(slab(
        [0.64, 0.17, 0.02],
        [1.18, FLOOR + 1.755, z - 0.070],
        Coat::Blue,
    ));
    for (i, wide) in [0.50_f32, 0.44, 0.50, 0.36, 0.47].into_iter().enumerate() {
        parts.push(slab(
            [wide, 0.022, 0.02],
            [
                1.18 - (0.50 - wide) / 2.0,
                FLOOR + 1.58 - 0.12 * i as f32,
                z - 0.062,
            ],
            Coat::Iron,
        ));
    }
    parts.push(disc(
        0.055,
        0.02,
        12,
        [1.38, FLOOR + 1.755, z - 0.082],
        Coat::Gilt,
    ));
    // The stop's sign over the front: a blue round with a bus in it.
    for e in [-1.0_f32, 1.0] {
        let at = |dx: f32, y: f32, proud: f32| [1.62 + dx, 2.98 + y, -0.66 + e * proud];
        parts.push(disc(0.25, 0.03, 24, at(0.0, 0.0, 0.012), Coat::Blue));
        parts.push(slab([0.28, 0.15, 0.02], at(0.0, 0.015, 0.028), Coat::Paper));
        parts.push(slab([0.24, 0.05, 0.02], at(0.0, 0.040, 0.034), Coat::Blue));
        for dx in [-0.08_f32, 0.08] {
            parts.push(disc(0.030, 0.02, 10, at(dx, -0.065, 0.033), Coat::Paper));
        }
    }
    parts.push(limb(
        &[[1.62, 2.40, -0.66, 0.022], [1.62, 2.80, -0.66, 0.022]],
        [6, 2],
        Coat::Iron,
    ));
    // What was left behind: a book lying open on a closed one, an umbrella.
    parts.push(tipped(
        slab([0.24, 0.045, 0.17], [-0.92, 0.655, 0.33], Coat::Wine),
        quat_y(0.3),
    ));
    parts.extend(carried(
        open_book(Coat::Blue, true),
        [-0.92, 0.676, 0.33],
        quat_y(-0.2),
        0.30,
    ));
    let lean = quat_mul(quat_z(-0.22), quat_x(0.10));
    let foot = [0.98, FLOOR, 0.30];
    parts.push(planted(
        thrown(
            &[
                (0.0, 0.0),
                (0.012, 0.02),
                (0.020, 0.14),
                (0.050, 0.42),
                (0.042, 0.60),
                (0.014, 0.66),
                (0.012, 0.80),
                (0.0, 0.80),
            ],
            9,
            [0.0; 3],
            Coat::RedCloth,
        ),
        foot,
        lean,
    ));
    let crook: Vec<[f32; 4]> = [
        [0.0, 0.79],
        [0.0, 0.88],
        [0.035, 0.92],
        [0.075, 0.88],
        [0.075, 0.84],
    ]
    .map(|[cx, cy]| {
        let [px, py, pz] = turned(lean, [cx, cy, 0.0]);
        [foot[0] + px, foot[1] + py, foot[2] + pz, 0.011]
    })
    .to_vec();
    parts.push(limb(&crook, [6, 3], Coat::Oak));
    // Leaves blew into the corner and onto the roof.
    parts.push(boss(
        [0.30, 0.09, 0.20],
        [6, 12],
        [-1.32, FLOOR + 0.01, 0.42],
        Coat::Ivy,
    ));
    let on = |x: f32, z: f32| [x, roof(z) + 0.025, z];
    parts.extend(fallen(
        &[
            on(-0.9, 0.3),
            on(0.5, 0.55),
            on(1.1, -0.1),
            on(-1.4, -0.3),
            [-0.5, FLOOR, -0.4],
            [0.6, FLOOR, -0.55],
            [-1.1, FLOOR, -0.2],
        ],
        5,
    ));
    nest(floor, parts)
}
