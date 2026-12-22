//! Maize granary (cuexcomate) - a poor Mesoamerican secondary. A clay jar
//! taller than a person on a drum of field stone, under a hat of palm: maize
//! shows at its hatch, a ladder of two poles leans under it, and cobs hang
//! to dry from the eaves.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use crate::catalogue::items::util::{
    attach, finish, firm, footing_disc, nest, quat_mul, quat_x, quat_y, round, strut, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, maize, render, straw};
use super::figures::{JAR, Jar, PLUME, Plume, cob, hung_cob};
use super::masonry::{battered, boss, cushion, cut_round, hoop, thrown, tipped};

/// Where the jar stands on its drum.
const JAR_Y: f32 = 0.80;

pub struct MaizeGranary;

impl CatalogueEntry for MaizeGranary {
    fn slug(&self) -> &'static str {
        "maize_granary"
    }
    fn name(&self) -> &'static str {
        "Maize Granary"
    }
    fn description(&self) -> &'static str {
        "Clay grain jar on a stone drum under a palm hat, a ladder at its hatch and maize drying from the eaves."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_POOR
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 4.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The drum of field stone and the great jar on it, ribbed by the hands
/// that raised it.
fn jar() -> Vec<Generator> {
    let drum = [
        (1.05, 0.0),
        (0.98, 0.30),
        (0.90, 0.62),
        (0.82, 0.66),
        (0.0, 0.66),
    ];
    let clay = [
        (0.70, 0.0),
        (1.02, 0.30),
        (1.22, 0.80),
        (1.24, 1.25),
        (1.10, 1.75),
        (0.90, 2.08),
        (0.86, 2.22),
        (0.96, 2.32),
        (0.92, 2.40),
        (0.70, 2.38),
    ];
    let foot = [0.0, JAR_Y, 0.0];
    let mut parts = vec![
        firm(thrown(&drum, 20, [0.0, 0.20, 0.0], Coat::FieldStone)),
        firm(thrown(&clay, 28, foot, Coat::Adobe)),
    ];
    for (up, radius) in [(0.42, 1.105), (0.92, 1.262), (1.42, 1.225)] {
        let rib = render(
            [0.50, 0.27, 0.13],
            [0.36, 0.18, 0.08],
            [0.95, 1.0, 6.0, 1.5],
        );
        let ring = [radius - 0.02, 0.035];
        parts.push(hoop(ring, [6, 28], [0.0, JAR_Y + up, 0.0], rib));
    }
    // A painted belt, and red dots along it.
    let belt = [(1.18, 0.62), (1.262, 0.68), (1.262, 0.80), (1.18, 0.86)];
    parts.push(cut_round(&belt, 28, [0.0, 0.92, 0.0], Coat::LimePaint));
    for (_, turn) in turns(10) {
        let dot = boss(
            [0.055, 0.055, 0.02],
            [6, 8],
            round(turn, 1.262, 1.655),
            Coat::RedPaint,
        );
        parts.push(tipped(dot, quat_y(FRAC_PI_2 - turn)));
    }
    parts
}

/// The hatch in its frame of four poles, and the maize that shows in it.
fn hatch() -> Vec<Generator> {
    let dark = cushion(
        [0.24, 0.26, 0.10],
        [0.35; 2],
        [8, 14],
        [0.0, 2.30, -1.13],
        Coat::Dark,
    );
    let frame = hoop(
        [0.27, 0.045],
        [6, 4],
        [0.0, 2.30, -1.19],
        Coat::Timber(0.08),
    );
    let mut parts = vec![
        tipped(dark, quat_x(0.28)),
        tipped(frame, quat_mul(quat_x(FRAC_PI_2 + 0.28), quat_y(FRAC_PI_4))),
    ];
    for i in 0..4 {
        let along = i as f32;
        parts.push(cob(
            [-0.12 + 0.08 * along, 2.19 + 0.03 * (i % 2) as f32, -1.20],
            0.2 * along - 0.3,
            0.2,
            0.9,
            maize(i),
        ));
    }
    parts
}

/// The hat: three skirts of palm, a knot on top with three stalks in it.
fn hat() -> Vec<Generator> {
    let palm = || straw([0.60, 0.42, 0.17], 0.7);
    let mut parts = Vec::new();
    for [low, high, y, tall] in [
        [1.62, 1.00, 2.98, 0.62],
        [1.20, 0.62, 3.40, 0.62],
        [0.82, 0.10, 3.86, 0.80],
    ] {
        let skirt = [
            (low * 0.80, 0.02),
            (low, -0.10),
            (low * 0.93, 0.06),
            (high, tall),
            (0.0, tall + 0.02),
        ];
        parts.push(firm(cut_round(&skirt, 20, [0.0, y, 0.0], palm())));
    }
    parts.push(hoop([0.17, 0.045], [6, 14], [0.0, 4.46, 0.0], Coat::Rope));
    for (turn, lean) in [(0.0, -0.35), (2.0, 0.3), (4.0, 0.0)] {
        parts.push(
            Plume {
                foot: round(turn, 0.03, 4.55),
                lean,
                long: 0.42,
                half: 0.035,
                thick: 0.5,
                mesh: [5, 2],
                ..PLUME
            }
            .of(finish([0.60, 0.42, 0.17], 0.95, 0.0)),
        );
    }
    parts
}

/// The ladder to the hatch, the cobs hung from the eaves on their strings,
/// and a jar in the yard.
fn yard() -> Vec<Generator> {
    const FOOT: [f32; 3] = [0.65, -0.05, -2.13];
    const HEAD: [f32; 3] = [0.36, 2.62, -1.22];
    let mut parts = Vec::new();
    let pole = |from, to, radius, sides| strut(from, to, radius, sides, Coat::Timber(0.07).into());
    for e in [-1.0, 1.0] {
        parts.push(pole(
            [FOOT[0] + e * 0.20, FOOT[1], FOOT[2]],
            [HEAD[0] + e * 0.16, HEAD[1], HEAD[2]],
            0.035,
            7,
        ));
    }
    for i in 0..6 {
        let t = (i as f32 + 0.8) / 7.0;
        let [x, y, z] = [0, 1, 2].map(|axis| FOOT[axis] + (HEAD[axis] - FOOT[axis]) * t);
        parts.push(pole([x - 0.24, y, z], [x + 0.24, y, z], 0.026, 6));
    }
    for (side, count) in [(-1.0, 5), (1.0, 4)] {
        for i in 0..count {
            let turn = -FRAC_PI_2 + side * (0.62 + 0.17 * i as f32);
            let [x, y, z] = round(turn, 1.40, 2.68 - 0.05 * (i % 2) as f32);
            parts.push(hung_cob([x, y, z], maize(i + usize::from(side > 0.0))));
            parts.push(strut(
                [x, y + 0.10, z],
                [x * 0.985, y + 0.42, z * 0.985],
                0.012,
                5,
                finish([0.55, 0.40, 0.18], 0.95, 0.0),
            ));
        }
    }
    let water = Jar {
        foot: [-1.05, 0.20, -0.98],
        radius: 0.26,
        height: 0.44,
        ..JAR
    };
    parts.extend(water.of(Coat::Clay, &[(0.36, 0.50, Coat::LimePaint.into())]));
    parts
}

fn build_tree() -> Generator {
    let earth = render(
        [0.40, 0.30, 0.19],
        [0.26, 0.18, 0.11],
        [0.95, 0.8, 5.0, 2.0],
    );
    let pad = firm(battered(
        [3.0, 0.34, 3.0],
        [0.0, -0.12, 0.0],
        [0.05; 2],
        0.10,
        earth,
    ));
    let mut parts = jar();
    parts.extend(hatch());
    parts.extend(hat());
    parts.extend(yard());
    let mut granary = nest(pad, parts);
    attach(&mut granary, footing_disc(1.4, 4.0));
    granary
}
