//! Idol - a Mesoamerican prop. The rain god, seated on an altar with his
//! arms folded over his knees: rings for eyes, a cord of a nose, four long
//! teeth, a jade collar and two crests of feathers. At night his eyes watch
//! back, the one glow in the city that is not fire.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    firm, id_quat, lathe, nest, prim_scaled, quat_mul, quat_x, quat_y, quat_z, round,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, render};
use super::figures::{Crest, flare};
use super::masonry::{block, boss, cushion, cut_round, hoop, limb, tipped, tooth, upright};

/// The top of the altar, and the middle of the god's head.
const SEAT: f32 = 0.86;
const HEAD: f32 = 1.83;

pub struct Idol;

impl CatalogueEntry for Idol {
    fn slug(&self) -> &'static str {
        "idol"
    }
    fn name(&self) -> &'static str {
        "Idol"
    }
    fn description(&self) -> &'static str {
        "Seated rain god with ringed eyes that glow at night, a jade collar and two crests of quetzal feathers."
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
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The weathered stone he is carved from.
fn carving() -> SovereignMaterialSettings {
    render([0.46, 0.43, 0.36], [0.26, 0.23, 0.19], [0.9, 1.0, 5.0, 2.5])
}

/// The green behind his eyes.
fn gaze() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.10, 0.60, 0.38]),
        emission_color: Fp3([0.20, 1.0, 0.62]),
        emission_strength: Fp(1.1),
        roughness: Fp(0.25),
        ..Default::default()
    }
}

/// His body: the trunk, the knees drawn up, the arms folded over them, and
/// what he wears on both.
fn body() -> Vec<Generator> {
    let trunk = [
        (0.36, 0.0),
        (0.40, 0.10),
        (0.36, 0.32),
        (0.37, 0.50),
        (0.34, 0.62),
        (0.18, 0.70),
        (0.14, 0.76),
    ];
    let y = |up: f32| SEAT + up;
    let mut parts = vec![firm(prim_scaled(
        lathe(&trunk, 20, true, carving()),
        [0.0, SEAT, 0.12],
        id_quat(),
        [1.0, 1.0, 0.78],
    ))];
    for e in [-1.0, 1.0] {
        let leg = [
            [e * 0.23, y(0.06), -0.50, 0.072],
            [e * 0.23, y(0.06), -0.36, 0.098],
            [e * 0.235, y(0.20), -0.335, 0.108],
            [e * 0.24, y(0.38), -0.33, 0.122],
            [e * 0.25, y(0.44), -0.22, 0.135],
            [e * 0.27, y(0.34), -0.02, 0.150],
        ];
        parts.push(limb(&leg, [10, 4], carving()));
        let sandal = [e * 0.23, y(0.022), -0.42];
        parts.push(cushion(
            [0.110, 0.030, 0.165],
            [0.4, 0.6],
            [8, 14],
            sandal,
            Coat::OchrePaint,
        ));
        let ankle = [e * 0.232, y(0.17), -0.335];
        parts.push(hoop([0.115, 0.026], [6, 14], ankle, Coat::Gold));
        // One forearm lies over the other.
        let arm = [
            [e * 0.27, y(0.60), 0.06, 0.115],
            [e * 0.43, y(0.56), -0.04, 0.125],
            [e * 0.455, y(0.53), -0.22, 0.112],
            [e * 0.33, y(0.55), -0.38, 0.096],
            [e * 0.12, y(0.555 + 0.03 * e), -0.44, 0.082],
            [e * -0.08, y(0.555 + 0.05 * e), -0.43, 0.066],
        ];
        parts.push(limb(&arm, [10, 4], carving()));
        let band = [e * 0.445, y(0.545), -0.10];
        parts.push(tipped(
            hoop([0.128, 0.026], [6, 14], band, Coat::BluePaint),
            quat_x(FRAC_PI_2 - 0.12),
        ));
        let wrist = [e * 0.215, y(0.553 + 0.016 * e), -0.415];
        parts.push(tipped(
            hoop([0.098, 0.024], [6, 14], wrist, Coat::Gold),
            quat_mul(quat_y(e * 0.30), quat_z(FRAC_PI_2)),
        ));
    }
    // The end of his loincloth, hemmed in gold.
    parts.push(cushion(
        [0.105, 0.20, 0.030],
        [0.30, 0.35],
        [8, 14],
        [0.0, y(0.20), -0.40],
        Coat::RedPaint,
    ));
    parts.push(cushion(
        [0.11, 0.028, 0.036],
        [0.4, 0.6],
        [6, 12],
        [0.0, y(0.04), -0.405],
        Coat::Gold,
    ));
    // A collar of jade with beads of gold along its front.
    let collar = [(0.16, 0.02), (0.37, -0.06), (0.39, -0.12), (0.20, -0.05)];
    parts.push(cut_round(&collar, 26, [0.0, y(0.70), 0.05], Coat::Jade));
    for i in 0..7 {
        let turn = -FRAC_PI_2 + (i as f32 - 3.0) * 0.34;
        let [x, up, z] = round(turn, 0.375, y(0.595));
        parts.push(tipped(
            boss([0.040, 0.055, 0.030], [6, 8], [x, up, z + 0.05], Coat::Gold),
            quat_y(FRAC_PI_2 - turn),
        ));
    }
    parts
}

/// His face: ringed eyes, a twisted nose, a cord for a lip and four teeth.
fn head() -> Vec<Generator> {
    let y = |up: f32| HEAD + up;
    let mut parts = vec![firm(cushion(
        [0.285, 0.255, 0.245],
        [0.75, 0.8],
        [14, 22],
        [0.0, HEAD, 0.0],
        carving(),
    ))];
    for x in [-0.125, 0.125] {
        parts.push(tipped(
            hoop(
                [0.090, 0.032],
                [8, 18],
                [x, y(0.03), -0.225],
                Coat::BluePaint,
            ),
            upright(),
        ));
        parts.push(boss(
            [0.072, 0.072, 0.0315],
            [8, 14],
            [x, y(0.03), -0.215],
            gaze(),
        ));
    }
    let nose = [
        [0.0, y(0.13), -0.235, 0.030],
        [0.0, y(0.0), -0.285, 0.042],
        [0.0, y(-0.07), -0.290, 0.058],
    ];
    parts.push(limb(&nose, [8, 3], Coat::BluePaint));
    let lip = [
        [-0.215, y(-0.055), -0.175, 0.018],
        [-0.185, y(-0.125), -0.215, 0.034],
        [-0.10, y(-0.145), -0.265, 0.040],
        [0.0, y(-0.140), -0.285, 0.042],
        [0.10, y(-0.145), -0.265, 0.040],
        [0.185, y(-0.125), -0.215, 0.034],
        [0.215, y(-0.055), -0.175, 0.018],
    ];
    parts.push(limb(&lip, [8, 3], Coat::BluePaint));
    for (x, long) in [(-0.135, 0.14), (-0.05, 0.20), (0.05, 0.20), (0.135, 0.14)] {
        let at = [x, y(-0.155 - long / 2.0), -0.262 + f32::abs(x) * 0.22];
        parts.push(tooth(0.028, long, 8, at, Coat::Bone));
    }
    for e in [-1.0, 1.0] {
        parts.push(flare(
            [e * 0.27, y(-0.02), -0.02],
            quat_z(-e * FRAC_PI_2),
            [0.115, 0.07],
            Coat::Gold,
        ));
        parts.push(boss(
            [0.030, 0.065, 0.030],
            [8, 10],
            [e * 0.335, y(-0.19), -0.03],
            Coat::Jade,
        ));
    }
    parts
}

/// His hat, studded with jade and red, and the two crests behind it.
fn headdress() -> Vec<Generator> {
    let y = |up: f32| HEAD + up;
    let mut parts = vec![cushion(
        [0.32, 0.075, 0.28],
        [0.25; 2],
        [8, 16],
        [0.0, y(0.245), 0.0],
        Coat::Gold,
    )];
    for i in 0..5 {
        parts.push(boss(
            [0.045, 0.045, 0.030],
            [6, 10],
            [-0.24 + 0.12 * i as f32, y(0.245), -0.28],
            [Coat::Jade, Coat::RedPaint][i % 2],
        ));
    }
    let tall = Crest {
        at: [0.0, y(0.22), 0.02],
        hub: 0.10,
        feathers: 9,
        long: 0.80,
        half: 0.085,
        spread: 1.32,
        bend: 0.10,
    };
    parts.extend(tall.of(&[Coat::Green, Coat::Green, Coat::Teal]));
    let short = Crest {
        at: [0.0, y(0.25), -0.05],
        hub: 0.06,
        feathers: 6,
        long: 0.44,
        half: 0.065,
        spread: 1.05,
        bend: 0.04,
    };
    parts.extend(short.of(&[Coat::Scarlet, Coat::OchrePaint]));
    parts
}

fn build_tree() -> Generator {
    let step = firm(block([1.30, 0.34, 1.20], [0.0, 0.17, 0.0], Coat::Stone));
    let mut parts = vec![
        firm(block([1.10, 0.42, 0.98], [0.0, 0.54, 0.0], Coat::CarvedRed)),
        firm(block([1.22, 0.12, 1.10], [0.0, 0.80, 0.0], Coat::Lime)),
    ];
    parts.extend(body());
    parts.extend(head());
    parts.extend(headdress());
    nest(step, parts)
}
