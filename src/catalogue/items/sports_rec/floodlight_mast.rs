//! A floodlight (#972) that is pretty by day too: a slender white mast with
//! the four colours wound round its lower part like a maypole's ribbons, and
//! at its top seven lamps in a flower inside a white ring. It stands beside
//! pitches and along streets by the hundred, so it has few parts.

use std::f32::consts::TAU;

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{bind, boss, cut_round, drum, firm, limb, nest, quat_x};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cloth::mast;
use super::coats::{BANDS, Coat};
use super::kit::flower;
use crate::catalogue::items::fx::ballast_buzz;

pub struct FloodlightMast;

impl CatalogueEntry for FloodlightMast {
    fn slug(&self) -> &'static str {
        "floodlight_mast"
    }
    fn name(&self) -> &'static str {
        "Floodlight Mast"
    }
    fn description(&self) -> &'static str {
        "Slender white mast, four ribbons wound round its foot like a maypole's, seven lamps in a flower on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    const HEAD: f32 = 9.45;
    // The foot goes deep, for the ground slopes.
    let mut foot = firm(cut_round(
        &[
            (0.0, -0.5),
            (0.42, -0.5),
            (0.42, 0.34),
            (0.34, 0.44),
            (0.0, 0.44),
        ],
        20,
        [0.0; 3],
        Coat::Paving,
    ));
    foot.audio = ballast_buzz();
    let mut parts = vec![
        firm(drum(0.15, 3.2, 12, [0.0, 1.9, 0.0], Coat::White)),
        mast([0.0, 0.2, 0.0], [0.0, 10.25, 0.0], 0.165, Coat::White),
        boss([0.085; 3], [8, 12], [0.0, 10.28, 0.0], Coat::Yellow),
    ];
    // The ribbons go once and a quarter round while they climb.
    for (i, coat) in BANDS.into_iter().enumerate() {
        let run: Vec<[f32; 4]> = (0..13)
            .map(|k| {
                let t = k as f32 / 12.0;
                let a = TAU * (1.25 * t + i as f32 / 4.0);
                let r = 0.158;
                [r * a.sin(), 0.42 + 3.0 * t, -r * a.cos(), 0.042]
            })
            .collect();
        parts.push(limb(&run, [6, 3], coat));
    }
    parts.push(drum(0.19, 0.10, 14, [0.0, 3.44, 0.0], Coat::White));
    // The head looks out and down over the pitch in front of it.
    const TILT: f32 = 0.42;
    let light = Lamp::Flood {
        over: HEAD,
        aim: [0.0, -1.0, -0.75],
    };
    parts.extend(flower(0.92, [0.0, HEAD, -0.34], quat_x(-TILT), Some(light)));
    for x in [-0.3, 0.3] {
        parts.push(limb(
            &[[0.0, HEAD - 0.55, 0.0, 0.035], [x, HEAD, -0.30, 0.030]],
            [8, 2],
            Coat::White,
        ));
    }
    nest(foot, bind(parts))
}
