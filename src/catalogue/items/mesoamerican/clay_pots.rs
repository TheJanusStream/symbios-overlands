//! Clay pots - a poor Mesoamerican prop. A corner of a market on a straw
//! mat: a great water jar with a strap's two loops, two smaller ones, a
//! three-footed bowl of chillies, and maize in a basket and beside it.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    blade, finish, firm, id_quat, jitter, nest, planted, plus, round, textured,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Fp64, Generator, SovereignFabricConfig, SovereignTextureConfig};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, maize, straw};
use super::figures::{JAR, Jar, cob};
use super::masonry::{cushion, hoop, round_x, thrown, tipped, tooth};

/// The top of the mat.
const MAT: f32 = 0.02;

pub struct ClayPots;

impl CatalogueEntry for ClayPots {
    fn slug(&self) -> &'static str {
        "clay_pots"
    }
    fn name(&self) -> &'static str {
        "Clay Pots"
    }
    fn description(&self) -> &'static str {
        "Painted water jars, a bowl of chillies and a basket of maize on a straw mat."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Mesoamerican]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::MESO_POOR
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

/// The three jars, belted with slip: cream, red and brown.
fn jars() -> Vec<Generator> {
    let cream = finish([0.80, 0.66, 0.44], 0.85, 0.0);
    let red = finish([0.40, 0.070, 0.035], 0.8, 0.0);
    let brown = finish([0.13, 0.055, 0.035], 0.85, 0.0);
    let great = Jar {
        foot: [-0.18, MAT, 0.16],
        radius: 0.36,
        height: 0.66,
        ..JAR
    };
    let squat = Jar {
        foot: [0.42, MAT, 0.20],
        radius: 0.235,
        height: 0.40,
        neck: 0.55,
        lip: 0.70,
    };
    let dark = Jar {
        foot: [-0.60, MAT, -0.10],
        radius: 0.185,
        height: 0.30,
        neck: 0.5,
        lip: 0.66,
    };
    let mut parts = great.of(
        Coat::Clay,
        &[
            (0.28, 0.33, cream.clone()),
            (0.36, 0.50, red),
            (0.53, 0.57, cream.clone()),
        ],
    );
    for e in [-1.0, 1.0] {
        let strap = hoop(
            [0.062, 0.020],
            [6, 12],
            [-0.18 + e * 0.355, 0.36, 0.16],
            Coat::Clay,
        );
        parts.push(tipped(strap, round_x()));
    }
    parts.extend(squat.of(
        Coat::PaleClay,
        &[(0.40, 0.46, brown.clone()), (0.52, 0.56, brown)],
    ));
    parts.extend(dark.of(
        finish([0.17, 0.085, 0.06], 0.55, 0.0),
        &[(0.36, 0.46, cream)],
    ));
    for jar in [0, 4, 7] {
        parts[jar] = firm(parts[jar].clone());
    }
    parts
}

/// A bowl on three feet, heaped with chillies.
fn chillies() -> Vec<Generator> {
    const AT: [f32; 3] = [0.12, 0.11, -0.30];
    let outline = [
        (0.0, 0.0),
        (0.13, 0.02),
        (0.215, 0.11),
        (0.225, 0.13),
        (0.205, 0.128),
        (0.12, 0.05),
        (0.0, 0.04),
    ];
    let mut parts = vec![
        thrown(&outline, 20, AT, Coat::Clay),
        hoop(
            [0.215, 0.014],
            [6, 20],
            plus(AT, [0.0, 0.115, 0.0]),
            finish([0.80, 0.66, 0.44], 0.85, 0.0),
        ),
    ];
    for i in 0..3 {
        let foot = round(TAU * i as f32 / 3.0 + 0.5, 0.13, -0.035);
        parts.push(tooth(0.045, 0.13, 8, plus(AT, foot), Coat::Clay));
    }
    let pod = [
        [0.0, 0.0, 0.020],
        [0.06, 0.014, 0.022],
        [0.12, 0.004, 0.012],
        [0.16, 0.02, 0.004],
    ];
    for i in 0..7 {
        let turn = i as f32 * 2.4;
        let red = [0.55, 0.50][i % 2];
        let chilli = blade(
            turn + 1.2,
            &pod,
            1.0,
            [6, 3],
            finish([red, 0.03, 0.02], 0.35, 0.0),
        );
        let at = round(turn, 0.03 + 0.018 * i as f32, 0.075 + 0.008 * i as f32);
        parts.push(planted(
            chilli,
            plus(AT, plus(at, [-0.04, 0.0, 0.0])),
            id_quat(),
        ));
    }
    parts
}

/// A basket of maize, and three cobs that rolled away from it.
fn harvest() -> Vec<Generator> {
    const AT: [f32; 3] = [0.56, MAT, -0.24];
    let wicker = textured(
        0.9,
        0.0,
        2.2,
        SovereignTextureConfig::Fabric(SovereignFabricConfig {
            thread_count: Fp64(9.0),
            fuzz: Fp64(0.3),
            color_warp: Fp3([0.58, 0.40, 0.17]),
            color_weft: Fp3([0.36, 0.23, 0.09]),
            ..Default::default()
        }),
    );
    let outline = [
        (0.15, 0.0),
        (0.19, 0.06),
        (0.215, 0.16),
        (0.20, 0.23),
        (0.185, 0.23),
        (0.17, 0.12),
        (0.0, 0.10),
    ];
    let mut parts = vec![
        firm(thrown(&outline, 18, AT, wicker)),
        hoop(
            [0.198, 0.018],
            [6, 20],
            plus(AT, [0.0, 0.23, 0.0]),
            Coat::Rope,
        ),
    ];
    for i in 0..7 {
        let turn = i as f32 * 2.39;
        let at = round(
            turn,
            0.045 * (i as f32).sqrt(),
            0.215 + 0.02 * (i % 3) as f32,
        );
        parts.push(cob(
            plus(AT, at),
            turn * 1.7,
            0.35 + 0.3 * jitter(i, 2),
            1.0,
            maize(i),
        ));
    }
    for (i, [x, z, turn]) in [
        [-0.36, -0.34, 0.5],
        [-0.22, -0.42, 1.3],
        [-0.48, -0.44, -0.4],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(cob([x, 0.066, z], turn, 0.0, 1.0, maize(i + 1)));
    }
    parts
}

fn build_tree() -> Generator {
    // The mat is walked on, not into: it has no edge to stumble over.
    let mat = cushion(
        [0.86, 0.022, 0.66],
        [0.3, 0.2],
        [6, 18],
        [0.0, 0.012, 0.0],
        straw([0.52, 0.38, 0.18], 1.4),
    );
    let mut parts = jars();
    parts.extend(chillies());
    parts.extend(harvest());
    nest(mat, parts)
}
