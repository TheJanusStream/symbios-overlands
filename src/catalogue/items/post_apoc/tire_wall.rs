//! Tyre wall - a Post-Apocalypse prop: a barrier that turned into a garden
//! (#972). Old tyres lie in five columns, every other one painted with what
//! was left in the tins; earth fills them, and each column is the pot of
//! whatever grows best in it. One tyre stands on edge on top, as a swing
//! for the birds.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    cushion, firm, id_quat, jitter, nest, plus, quat_mul, quat_x, quat_y, quat_z,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BONE, CORAL, Coat, Hue, SUN, TURQUOISE};
use super::garden::{bush, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{bound, ring, rod, tyre};
use super::stencils::{Sign, sign};

pub struct TireWall;

impl CatalogueEntry for TireWall {
    fn slug(&self) -> &'static str {
        "tire_wall"
    }
    fn name(&self) -> &'static str {
        "Tyre Wall"
    }
    fn description(&self) -> &'static str {
        "Barrier of old tyres in columns, half of them painted, each column a pot for flowers or greens."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::PostApoc]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::POSTAPOC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A tyre lying down: its half width and how high it lies.
const R: f32 = 0.345;
const W: f32 = 0.215;

fn build_tree() -> Generator {
    let bare = Coat::Rubber;
    let columns: [(&[Coat], f32); 5] = [
        (&[bare, SUN, bare], 0.03),
        (&[TURQUOISE, bare], -0.04),
        (&[bare, CORAL, bare, BONE], 0.05),
        (&[bare, TURQUOISE, bare], -0.03),
        (&[SUN, bare], 0.02),
    ];
    let mut tyres = Vec::new();
    let mut parts = Vec::new();
    for (i, (coats, z)) in columns.into_iter().enumerate() {
        // Every other column lies 2 cm deeper: no two sides in one plane.
        let sunk = 0.02 * (i % 2) as f32;
        let x = 0.655 * (2.0 - i as f32);
        let mut top = [x, 0.0, z];
        for (k, coat) in coats.iter().enumerate() {
            let off = |salt: usize| 0.022 * jitter(3 * i + k, salt);
            let at = [x + off(1), W * (k as f32 + 0.5) - sunk, z + off(2)];
            // The first one carries the rest and lies square.
            let lean = if i + k == 0 {
                id_quat()
            } else {
                quat_mul(quat_y(1.1 * k as f32), quat_x(0.025 * jitter(i + k, 3)))
            };
            tyres.push(firm(tyre(R, W, at, lean, *coat)));
            top = plus(at, [0.0, 0.5 * W, 0.0]);
        }
        parts.push(cushion(
            [0.66 * R, 0.09, 0.66 * R],
            [0.6, 1.0],
            [6, 16],
            plus(top, [0.0, -0.035, 0.0]),
            Coat::Soil,
        ));
        let bed = plus(top, [0.0, 0.03, 0.0]);
        match i {
            0 => parts.extend(tomato(bed, 0.72, 6, 1)),
            1 => {
                parts.extend(lettuce(plus(bed, [0.05, 0.0, -0.04]), 0.20, 1));
                parts.extend(lettuce(plus(bed, [-0.12, 0.0, 0.10]), 0.15, 4));
            }
            2 => {
                parts.extend(flowers(bed, 0.24, 0.34, 9, [CORAL, SUN], 1));
                parts.extend(bush(bed, 0.20, 0.24, 6, 2));
            }
            3 => {
                parts.extend(sunflower(plus(bed, [0.05, 0.0, 0.05]), 0.78, 0.19, 0.2));
                parts.extend(bush(plus(bed, [-0.04, 0.0, -0.05]), 0.22, 0.26, 7, 3));
            }
            _ => {
                parts.extend(bush(bed, 0.26, 0.34, 9, 1));
                parts.extend(flowers(
                    bed,
                    0.20,
                    0.38,
                    5,
                    [BONE, Coat::Paint(Hue::Rose)],
                    3,
                ));
            }
        }
    }
    // One on edge between the columns' feet, and the sign that says so.
    tyres.push(firm(ring(
        0.31,
        0.20,
        [1.46, 0.285, -0.40],
        quat_mul(quat_y(0.55), quat_mul(quat_x(FRAC_PI_2), quat_z(0.12))),
        BONE,
    )));
    parts.push(rod(
        [-0.98, -0.2, 0.40],
        [-1.02, 1.62, 0.42],
        0.028,
        Coat::Steel,
    ));
    parts.extend(sign(Sign::Hill, 0.50, [-1.02, 1.42, 0.375], quat_z(-0.10)));

    for (i, [x, z]) in [
        [1.70, 0.05],
        [1.02, -0.38],
        [0.32, -0.34],
        [-0.34, -0.40],
        [-0.98, -0.36],
        [-1.66, 0.0],
        [0.66, 0.38],
        [-0.66, 0.38],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, 0.0, z], 0.24 + 0.05 * (i % 2) as f32, i % 3));
    }
    let root = tyres.remove(0);
    tyres.extend(bound(parts));
    nest(root, tyres)
}
