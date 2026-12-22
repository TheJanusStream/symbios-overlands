//! Skull rack (tzompantli) - a Mesoamerican prop. Three poles strung with
//! skulls between two painted, plumed posts, on an altar with more skulls
//! carved along its front.

use crate::catalogue::items::util::{firm, id_quat, jitter, nest, quat_mul, quat_y, quat_z, strut};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::figures::{Crest, skull};
use super::masonry::{block, boss, drum, thrown};

/// The heights of the three poles.
const POLES: [f32; 3] = [2.13, 1.71, 1.29];

pub struct SkullRack;

impl CatalogueEntry for SkullRack {
    fn slug(&self) -> &'static str {
        "skull_rack"
    }
    fn name(&self) -> &'static str {
        "Skull Rack"
    }
    fn description(&self) -> &'static str {
        "Skull rack: three poles strung with skulls between plumed posts, on an altar carved with more."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A post, its bands, and the plumed gold knob on its top.
fn post(x: f32) -> Vec<Generator> {
    let shaft = [
        (0.155, 0.0),
        (0.13, 0.10),
        (0.105, 0.6),
        (0.10, 1.55),
        (0.115, 1.62),
    ];
    let mut parts = vec![
        firm(thrown(&shaft, 10, [x, 0.93, 0.0], Coat::Timber(0.10))),
        drum(0.135, 0.10, 12, [x, 2.38, 0.0], Coat::BluePaint),
        drum(0.130, 0.09, 12, [x, 1.10, 0.0], Coat::RedPaint),
        boss([0.15, 0.13, 0.15], [8, 12], [x, 2.60, 0.0], Coat::Gold),
    ];
    let crest = Crest {
        at: [x, 2.58, 0.03],
        hub: 0.06,
        feathers: 5,
        long: 0.62,
        half: 0.075,
        spread: 1.05,
        bend: 0.0,
    };
    parts.extend(crest.of(&[Coat::Green, Coat::Teal]));
    parts
}

fn build_tree() -> Generator {
    let step = firm(block([3.6, 0.34, 1.30], [0.0, 0.17, 0.0], Coat::Stone));
    let mut parts = vec![
        firm(block([3.30, 0.50, 0.98], [0.0, 0.56, 0.0], Coat::CarvedRed)),
        firm(block([3.52, 0.15, 1.16], [0.0, 0.86, 0.0], Coat::Lime)),
    ];
    for i in 0..5 {
        let at = [-1.26 + 0.63 * i as f32, 0.585, -0.45];
        parts.extend(skull(at, id_quat(), 1.40));
    }
    for x in [-1.38, 1.38] {
        parts.extend(post(x));
    }
    for (row, y) in POLES.into_iter().enumerate() {
        let ends = [-1.62, 1.62].map(|x| [x, y, 0.0]);
        parts.push(strut(ends[0], ends[1], 0.034, 8, Coat::Timber(0.07).into()));
        // Five and four by turns, each a little askew on its pole.
        let (count, first) = if row % 2 == 0 {
            (5, -0.98)
        } else {
            (4, -0.735)
        };
        for i in 0..count {
            let salt = 11 * row + i;
            let at = [
                first + 0.49 * i as f32,
                y + 0.01 + 0.012 * jitter(salt, 3),
                -0.02,
            ];
            let askew = quat_mul(
                quat_y(0.35 * jitter(salt, 1)),
                quat_z(0.16 * jitter(salt, 2)),
            );
            parts.extend(skull(at, askew, 1.20 + 0.06 * jitter(salt, 5)));
        }
    }
    nest(step, parts)
}
