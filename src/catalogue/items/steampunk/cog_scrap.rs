//! Cog scrap - a Steampunk prop for the poor end of town (#972): what is left
//! of a clock. Rusted wheels lie half in the earth, the mainspring has
//! jumped out of its drum, the dial has stopped - and a poppy has found the
//! place, and a sparrow the poppy.

use crate::catalogue::items::util::{
    boss, cushion, firm, helix, id_quat, limb, plus, prim, quat_mul, quat_x, quat_y, quat_z, round,
    soil, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::flora::stand;
use super::gears::Wheel;
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::arc;

pub struct CogScrap;

impl CatalogueEntry for CogScrap {
    fn slug(&self) -> &'static str {
        "cog_scrap"
    }
    fn name(&self) -> &'static str {
        "Cog Scrap"
    }
    fn description(&self) -> &'static str {
        "What is left of a clock: rusted wheels, a sprung spring, a stopped dial and a poppy."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A sparrow on `foot`, looking along `turn`.
pub(super) fn sparrow(foot: [f32; 3], turn: f32) -> Vec<Generator> {
    let about = quat_y(turn);
    let at = |v: [f32; 3]| plus(foot, turned(about, v));
    let mut body = boss(
        [0.042, 0.045, 0.072],
        [6, 8],
        at([0.0, 0.062, 0.0]),
        Coat::Boards(0.02),
    );
    body.transform.rotation = quat_mul(about, quat_x(0.35));
    let mut small = Wrought::new();
    small.block_turned(
        Coat::Walnut,
        [0.032, 0.010, 0.085],
        [0.0, 0.052, 0.095],
        quat_x(0.30),
    );
    small.rod(
        Coat::Ink,
        [0.0, 0.118, -0.082],
        [0.0, 0.113, -0.108],
        0.010,
        0.7,
    );
    for x in [-0.014, 0.014] {
        small.rod(Coat::Ink, [x, 0.0, -0.008], [x, 0.03, 0.0], 0.0035, 0.0);
    }
    vec![
        body,
        boss(
            [0.032, 0.031, 0.034],
            [6, 8],
            at([0.0, 0.118, -0.056]),
            Coat::Walnut,
        ),
        small.part(foot, about),
    ]
}

fn build_tree() -> Generator {
    let wheel = |thick: f32, arms: usize, coats: [Coat; 3]| Wheel { thick, arms, coats };
    let mut parts = Vec::new();
    for (what, teeth, module, at, turn) in [
        // The great wheel, a third of it in the earth.
        (
            wheel(0.13, 5, [Coat::Rust, Coat::Rust, Coat::OldBrass]),
            28,
            0.052,
            [0.10, 0.42, 0.22],
            quat_mul(quat_y(0.30), quat_mul(quat_x(0.30), quat_z(0.2))),
        ),
        (
            wheel(0.11, 4, [Coat::OldBrass, Coat::Rust, Coat::Rust]),
            20,
            0.046,
            [-0.50, 0.21, -0.22],
            quat_mul(quat_y(-0.5), quat_x(1.24)),
        ),
        (
            wheel(0.10, 0, [Coat::OldBrass, Coat::OldBrass, Coat::Rust]),
            12,
            0.046,
            [0.60, 0.20, -0.42],
            quat_mul(quat_y(-0.4), quat_x(1.02)),
        ),
    ] {
        parts.push(what.drawn(teeth, module).part(at, turn));
    }
    // The dial, fallen on its side, its hands where they stopped.
    let mut dial = Wrought::new();
    let r = 0.31;
    dial.coin(Coat::Face, [r, 0.030], [0.0; 3]);
    let rim = arc(
        [0.0, 0.0],
        r,
        [0.0, std::f32::consts::TAU * 19.0 / 20.0],
        20,
    );
    dial.ring(Coat::Rust, &rim, 0.05, 0.06, 0.0);
    let mut hour = Wrought::new();
    hour.block(Coat::Ink, [0.018, 0.06, 0.006], [0.0, 0.225, -0.017]);
    for i in 0..12 {
        dial.set(
            &hour,
            [0.0; 3],
            quat_z(i as f32 * std::f32::consts::FRAC_PI_6),
        );
    }
    dial.strap(
        Coat::Ink,
        &[[0.02, -0.04], [-0.05, 0.13]],
        [0.024, 0.012],
        0.008,
        -0.024,
    );
    dial.strap(
        Coat::Ink,
        &[[-0.05, -0.01], [0.20, 0.06]],
        [0.018, 0.008],
        0.008,
        -0.030,
    );
    dial.coin(Coat::OldBrass, [0.026, 0.08], [0.0; 3]);
    parts.push(dial.part(
        [-0.02, 0.33, -0.56],
        quat_mul(quat_y(0.22), quat_mul(quat_x(0.52), quat_z(0.35))),
    ));
    // The mainspring.
    let coil = helix(0.105, 0.013, 0.085, 5.0, 8, Coat::OldBrass.into());
    parts.push(prim(
        coil,
        [-0.62, 0.42, 0.46],
        quat_mul(quat_z(0.34), quat_x(-0.22)),
    ));
    // Behind it a length of its steam pipe, and one more wheel, lying flat.
    parts.push(limb(
        &[
            [0.62, 0.02, 0.34, 0.062],
            [0.50, 0.24, 0.62, 0.062],
            [0.24, 0.34, 0.78, 0.062],
            [0.02, 0.33, 0.80, 0.062],
        ],
        [8, 4],
        Coat::Copper,
    ));
    let mut flange = Wrought::new();
    flange.drum(
        Coat::OldBrass,
        [0.105, 0.045],
        [0.03, 0.33, 0.80],
        quat_z(std::f32::consts::FRAC_PI_2),
        0.0,
    );
    parts.push(flange.here());
    let flat = wheel(0.08, 0, [Coat::OldBrass, Coat::Rust, Coat::Copper]);
    parts.push(
        flat.drawn(16, 0.034)
            .part([-0.24, 0.19, 0.62], quat_mul(quat_y(0.6), quat_x(1.32))),
    );
    // The poppy, and grass.
    let stalk = [0.40, 0.12, -0.10];
    parts.push(limb(
        &[
            [stalk[0], stalk[1], stalk[2], 0.010],
            [stalk[0] + 0.02, 0.45, stalk[2] - 0.03, 0.010],
            [stalk[0] + 0.07, 0.80, stalk[2] - 0.05, 0.010],
        ],
        [5, 3],
        Coat::Leaf,
    ));
    let bloom = [stalk[0] + 0.07, 0.80, stalk[2] - 0.05];
    let mut flower = Wrought::new();
    flower.petal(
        Coat::Garnet,
        &[
            [0.0, 0.0, 0.02],
            [0.065, 0.035, 0.065],
            [0.115, 0.10, 0.045],
        ],
    );
    let mut all = Wrought::new();
    all.round(&flower, 5, 0.0);
    all.drum(Coat::Ink, [0.030, 0.05], [0.0, 0.03, 0.0], id_quat(), 0.3);
    parts.push(all.part(bloom, quat_x(-0.35)));
    let mut tuft = Wrought::new();
    tuft.petal(
        Coat::Leaf,
        &[[0.01, 0.0, 0.016], [0.07, 0.17, 0.020], [0.19, 0.27, 0.0]],
    );
    let mut grass = Wrought::new();
    grass.round(&tuft, 6, 0.4);
    for (turn, out, up) in [
        (0.4, 0.70, 0.08),
        (2.5, 0.72, 0.08),
        (4.0, 0.62, 0.10),
        (5.4, 0.50, 0.12),
        (1.75, 0.80, 0.03),
    ] {
        parts.push(grass.part(round(turn, out, up), quat_y(turn * 1.7)));
    }
    parts.extend(sparrow([0.30, 1.075, 0.40], 0.9));
    let ground = firm(cushion(
        [0.92, 0.17, 0.88],
        [0.9, 0.95],
        [8, 20],
        [0.0, 0.0, 0.04],
        soil(),
    ));
    stand(ground, parts)
}
