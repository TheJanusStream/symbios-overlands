//! The players' bench (#972): a hood of clear panels bent over five white
//! ribs, and under it six shell seats, no two neighbours of one colour. It
//! stands beside pitches and along streets by the dozen, so it is slim, and
//! its back is as gay as its front: the panels there wear the four colours.

use crate::items::util::{bind, cushion, drum, firm, limb, nest, quat_x, slab, strut, tipped};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, Lining, StructureRole};

use super::cloth::{Sail, sail};
use super::coats::{BANDS, Coat};
use super::kit::ball;

pub struct PlayersBench;

impl CatalogueEntry for PlayersBench {
    fn slug(&self) -> &'static str {
        "players_bench"
    }
    fn name(&self) -> &'static str {
        "Players' Bench"
    }
    fn description(&self) -> &'static str {
        "Six coloured shell seats under a hood of clear panels on slender white ribs, for a team at rest."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 40.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.5,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Half its length, and how far apart its ribs stand.
const HALF: f32 = 1.92;
const BAY: f32 = 0.96;

fn build_tree() -> Generator {
    // The kerb the ribs grow from goes deep, for the ground slopes.
    let kerb = firm(slab(
        [2.0 * HALF + 0.2, 0.62, 0.20],
        [0.0, -0.13, 0.74],
        Coat::White,
    ));
    let mut parts = Vec::new();
    for i in 0..5 {
        let x = -HALF + BAY * i as f32;
        parts.push(limb(
            &[
                [x, 0.10, 0.74, 0.042],
                [x, 0.85, 0.80, 0.040],
                [x, 1.60, 0.68, 0.036],
                [x, 2.12, 0.28, 0.032],
                [x, 2.33, -0.30, 0.027],
                [x, 2.38, -0.92, 0.020],
            ],
            [8, 4],
            Coat::White,
        ));
    }
    for (i, coat) in BANDS.into_iter().enumerate() {
        let x = HALF - BAY * (i as f32 + 0.5);
        let panel = |from: [f32; 2], to: [f32; 2], sag: f32, coat: Coat| {
            let cloth = Sail {
                from: [x, from[0], from[1]],
                to: [x, to[0], to[1]],
                across: [[1.0, 0.0, 0.0]; 2],
                wide: [BAY - 0.09; 2],
                sag,
                belly: 0.0,
                thick: 0.018,
            };
            sail(cloth, coat)
        };
        parts.push(firm(panel(
            [0.24, 0.76],
            [1.42, 0.735],
            -0.055,
            coat.cloth(),
        )));
        parts.push(panel([1.50, 0.715], [2.31, -0.25], -0.24, Coat::Acrylic));
        parts.push(panel([2.325, -0.31], [2.375, -0.90], -0.015, coat.cloth()));
    }
    // The long rods the panels are clipped to.
    for [y, z, r] in [
        [1.46, 0.745, 0.018],
        [2.335, -0.28, 0.018],
        [2.38, -0.92, 0.022],
    ] {
        parts.push(strut([-HALF, y, z], [HALF, y, z], r, 8, Coat::White.into()));
    }
    // The beam and its seats.
    parts.push(firm(slab(
        [2.0 * HALF - 0.1, 0.08, 0.12],
        [0.0, 0.34, 0.18],
        Coat::Silver,
    )));
    for x in [-1.35, 1.35] {
        parts.push(firm(slab(
            [0.09, 0.62, 0.09],
            [x, 0.02, 0.18],
            Coat::Silver,
        )));
        parts.push(strut(
            [x, 0.34, 0.2],
            [x, 0.36, 0.76],
            0.025,
            8,
            Coat::Silver.into(),
        ));
    }
    let seats = [
        Coat::Sky,
        Coat::Yellow,
        Coat::Leaf,
        Coat::White,
        Coat::Orange,
        Coat::Deep,
    ];
    for (i, coat) in seats.into_iter().enumerate() {
        let x = 1.55 - 0.62 * i as f32;
        parts.push(firm(cushion(
            [0.255, 0.045, 0.23],
            [0.7, 0.45],
            [8, 20],
            [x, 0.42, 0.10],
            coat,
        )));
        parts.push(tipped(
            cushion(
                [0.250, 0.27, 0.040],
                [0.45, 0.7],
                [10, 20],
                [x, 0.67, 0.35],
                coat,
            ),
            quat_x(0.16),
        ));
    }
    parts.push(crate::items::util::seat([0.0, 0.455, 0.08], 6));
    // What a team leaves: a ball, a bottle, a towel over a seat's back.
    parts.extend(ball(
        [-1.55, 0.14, -0.28],
        0.14,
        &[Coat::White, Coat::Deep, Coat::White, Coat::Orange],
    ));
    parts.push(drum(0.045, 0.40, 10, [0.62, 0.05, -0.02], Coat::Leaf));
    parts.push(drum(0.022, 0.06, 8, [0.62, 0.28, -0.02], Coat::White));
    parts.push(tipped(
        slab([0.20, 0.36, 0.10], [-0.31, 0.80, 0.36], Coat::Chalk),
        quat_x(0.16),
    ));
    nest(kerb, bind(parts))
}
