//! Campus lamp - a Civic/Campus prop (#972). A slender iron column on a
//! stone foot, a six-sided lantern on its top with its light on at every
//! hour, and from one arm the university's blue banner with its gilt owl,
//! stirring in the wind. Scarlet ivy has begun to climb it. It lines the
//! paths of a quarter and the streets of Berlin, so it is slim and good from
//! every side.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    blade, carried, cut_round, disc, firm, hoop, id_quat, limb, nest, planted, quat_z, slab,
    tipped, turning, windblown,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, lantern};

pub struct CampusLamp;

impl CatalogueEntry for CampusLamp {
    fn slug(&self) -> &'static str {
        "campus_lamp"
    }
    fn name(&self) -> &'static str {
        "Campus Lamp"
    }
    fn description(&self) -> &'static str {
        "A slim iron lamp with a brass-bound lantern, a blue owl banner on one arm and ivy at its foot."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 16.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::CAMPUS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The banner, which hangs from its arm by the top and sways a little.
fn banner() -> Generator {
    let arm = limb(
        &[
            [0.03, 0.0, 0.0, 0.016],
            [0.30, 0.03, 0.0, 0.016],
            [0.60, 0.0, 0.0, 0.012],
        ],
        [6, 4],
        Coat::Iron,
    );
    let cloth = |size: [f32; 3], y: f32, coat: Coat| slab(size, [0.33, y, 0.0], coat);
    let mut parts = vec![
        cloth([0.44, 0.92, 0.014], -0.50, Coat::BlueCloth),
        cloth([0.46, 0.05, 0.024], -0.05, Coat::Gilt),
        cloth([0.46, 0.05, 0.020], -0.96, Coat::RedCloth),
    ];
    // An owl's round face, each part of it right through the cloth, so that
    // both sides show it.
    let [x, y] = [0.33, -0.50];
    parts.push(disc(0.150, 0.034, 20, [x, y, 0.0], Coat::Gilt));
    for e in [-1.0_f32, 1.0] {
        parts.push(tipped(
            slab(
                [0.085, 0.085, 0.030],
                [x + e * 0.098, y + 0.112, 0.0],
                Coat::Gilt,
            ),
            quat_z(e * 0.35),
        ));
        let eye = [x + e * 0.062, y + 0.030, 0.0];
        parts.push(disc(0.058, 0.042, 14, eye, Coat::White));
        parts.push(disc(0.030, 0.050, 10, eye, Coat::Blue));
    }
    parts.push(tipped(
        slab([0.045, 0.045, 0.046], [x, y - 0.042, 0.0], Coat::RedCloth),
        quat_z(std::f32::consts::FRAC_PI_4),
    ));
    turning(
        planted(arm, [0.0, 2.92, 0.0], id_quat()),
        [1.0, 0.0, 0.0],
        windblown(5.0),
        carried(parts, [0.0, 2.92, 0.0], id_quat(), 1.0),
    )
}

fn build_tree() -> Generator {
    let foot = firm(cut_round(
        &[
            (0.0, 0.0),
            (0.27, 0.0),
            (0.27, 0.10),
            (0.22, 0.16),
            (0.19, 0.16),
            (0.0, 0.16),
        ],
        8,
        [0.0; 3],
        Coat::OldStone,
    ));
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.10),
            (0.150, 0.10),
            (0.150, 0.22),
            (0.105, 0.28),
            (0.095, 0.80),
            (0.125, 0.84),
            (0.125, 0.90),
            (0.060, 0.98),
            (0.045, 2.78),
            (0.070, 2.82),
            (0.070, 2.88),
            (0.040, 2.94),
            (0.030, 3.12),
            (0.095, 3.20),
            (0.095, 3.23),
            (0.0, 3.23),
        ],
        10,
        [0.0; 3],
        Coat::Iron,
    ))];
    for y in [0.87_f32, 2.85] {
        parts.push(hoop(
            [0.110 - 0.050 * (y - 0.87) / 1.98, 0.016],
            [6, 12],
            [0.0, y, 0.0],
            Coat::Gilt,
        ));
    }
    parts.push(banner());
    // The scroll that carries the arm, and one that answers it.
    for e in [-1.0_f32, 1.0] {
        parts.push(limb(
            &[
                [0.0, 2.62, 0.0, 0.013],
                [e * 0.13, 2.68, 0.0, 0.013],
                [e * 0.21, 2.82, 0.0, 0.012],
                [e * 0.15, 2.90, 0.0, 0.010],
                [e * 0.11, 2.83, 0.0, 0.010],
            ],
            [5, 4],
            Coat::Iron,
        ));
    }
    parts.extend(carried(
        lantern(Coat::Iron, Some(3.4)),
        [0.0, 3.20, 0.0],
        id_quat(),
        1.15,
    ));
    // Ivy winds up the column, a leaf at every turn.
    let climb = |t: f32| {
        let turn = 0.6 + 1.7 * TAU * t;
        let out = 0.135 - 0.055 * (t * 3.0).min(1.0);
        [out * turn.cos(), 0.14 + 1.75 * t, out * turn.sin()]
    };
    let stem: Vec<[f32; 4]> = (0..14)
        .map(|i| {
            let [x, y, z] = climb(i as f32 / 13.0);
            [x, y, z, 0.012]
        })
        .collect();
    parts.push(limb(&stem, [5, 2], Coat::Oak));
    for i in 0..9 {
        let t = 0.06 + 0.115 * i as f32;
        let turn = 0.6 + 1.7 * TAU * t;
        let coat = if i % 4 == 3 {
            Coat::Russet
        } else {
            Coat::Scarlet
        };
        parts.push(planted(
            blade(
                turn,
                &[
                    [0.0, 0.0, 0.006],
                    [0.05, 0.035, 0.010],
                    [0.10, 0.030, 0.008],
                    [0.145, -0.015, 0.002],
                ],
                6.0,
                [6, 2],
                coat.into(),
            ),
            climb(t),
            id_quat(),
        ));
    }
    parts.extend(fallen(
        &[[0.34, 0.0, 0.16], [-0.30, 0.0, 0.26], [0.12, 0.0, -0.38]],
        1,
    ));
    nest(foot, parts)
}
