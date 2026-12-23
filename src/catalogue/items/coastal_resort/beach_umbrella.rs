//! Beach umbrella - a resort prop (#972): somebody's afternoon. A parasol
//! in aqua and white with a scalloped rim leans over a striped towel; a ball
//! has rolled to the edge of its shade, and a castle of sand with a shell over
//! its gate and a flag on its keep waits for the tide.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    firm, id_quat, limb, nest, quat_mul, quat_x, quat_y, quat_z, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::RESORT_BAND;
use super::beach::{ball, canopy, heap, pail, pennant};
use super::coats::{CORAL, Coat, Hue, LEMON, TURQUOISE, WHITE};
use super::icing::{Icing, bound, knob, shaft, shell, starfish};

pub struct BeachUmbrella;

impl CatalogueEntry for BeachUmbrella {
    fn slug(&self) -> &'static str {
        "beach_umbrella"
    }
    fn name(&self) -> &'static str {
        "Beach Umbrella"
    }
    fn description(&self) -> &'static str {
        "A scalloped parasol in aqua and white over a towel, a ball and a castle of sand."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CoastalResort]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        RESORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far the parasol leans, toward the back and a little to its side.
const LEAN: f32 = 0.16;

/// Six towers and a keep on the origin, half a metre across.
fn castle() -> Icing {
    let wall = Coat::Sand;
    let mut w = Icing::new();
    let mut tower = Icing::new();
    tower.set(&shaft(wall, 0.070, 0.20, 0.22), [0.0; 3], id_quat());
    let mut tooth = Icing::new();
    tooth.block(wall, [0.034, 0.034, 0.030], [0.0, 0.210, -0.047]);
    tower.round(&tooth, 5, 0.0);
    for (i, [x, z]) in [[-0.20, -0.15], [0.20, -0.16], [0.21, 0.16], [-0.20, 0.17]]
        .into_iter()
        .enumerate()
    {
        w.set(&tower, [x, 0.0, z], quat_y(0.4 * i as f32));
    }
    w.block(wall, [0.40, 0.13, 0.060], [0.0, 0.065, -0.155]);
    w.block(wall, [0.39, 0.13, 0.062], [0.0, 0.064, 0.165]);
    w.block(wall, [0.060, 0.128, 0.31], [-0.200, 0.064, 0.0]);
    w.block(wall, [0.062, 0.127, 0.31], [0.205, 0.064, 0.0]);
    w.set(&shaft(wall, 0.115, 0.34, 0.20), [0.0, 0.0, 0.02], id_quat());
    let mut large = Icing::new();
    large.block(wall, [0.046, 0.050, 0.036], [0.0, 0.355, -0.080]);
    let mut crown = Icing::new();
    crown.round(&large, 6, 0.2);
    w.set(&crown, [0.0, 0.0, 0.02], id_quat());
    w.sheet(
        Coat::Dark,
        &[
            [-0.040, 0.0],
            [0.040, 0.0],
            [0.040, 0.060],
            [0.0, 0.090],
            [-0.040, 0.060],
        ],
        -0.188,
    );
    w.set(
        &shell(0.060, 5, [Coat::Paint(Hue::Shell), WHITE], WHITE),
        [0.0, 0.092, -0.190],
        id_quat(),
    );
    w.bar(WHITE, [0.0, 0.33, 0.02], [0.0, 0.60, 0.02], 0.010);
    w.set(
        &pennant(CORAL, 0.10, 0.15),
        [0.004, 0.545, 0.02],
        quat_z(PI / 2.0),
    );
    w
}

/// A towel lying on the ground, its head at +Z: stripes across it, a
/// fringe at either end.
fn towel(long: f32, wide: f32) -> Icing {
    const STRIPES: usize = 9;
    let step = long / STRIPES as f32;
    let mut w = Icing::new();
    for i in 0..STRIPES {
        let coat = [Coat::Cloth(Hue::Lemon), Coat::Cloth(Hue::White)][i % 2];
        let z = (i as f32 - (STRIPES as f32 - 1.0) / 2.0) * step;
        // It lies in soft folds, no two stripes level.
        let y = 0.010 + 0.007 * (1.9 * i as f32).sin();
        w.block_turned(
            coat,
            [wide - 0.012 * (i % 2) as f32, 0.022, step * 1.06],
            [0.0, y, z],
            quat_x(0.06 * (2.3 * i as f32).cos()),
        );
    }
    let mut thread = Icing::new();
    thread.block(WHITE, [0.014, 0.008, 0.055], [0.0, 0.006, 0.0]);
    let row = super::icing::row(&thread, 16, wide / 16.0);
    for e in [-1.0, 1.0] {
        w.set(&row, [0.0, 0.0, e * (long / 2.0 + 0.020)], id_quat());
    }
    w
}

fn build_tree() -> Generator {
    let sand = 0.10;
    let mut parts = vec![heap([1.52, 1.40], sand)];
    let lean = quat_mul(quat_x(LEAN), quat_z(-0.45 * LEAN));
    let foot = [0.10, 0.0, 0.42];
    let at = |up: f32| {
        let by = turned(lean, [0.0, up, 0.0]);
        [foot[0] + by[0], foot[1] + by[1], foot[2] + by[2]]
    };
    let station = |up: f32, thick: f32| {
        let [x, y, z] = at(up);
        [x, y, z, thick]
    };
    // The pole in two lengths with a brass sleeve between them.
    parts.push(firm(limb(
        &[station(-0.15, 0.034), station(1.25, 0.030)],
        [10, 2],
        WHITE,
    )));
    parts.push(limb(
        &[station(1.18, 0.040), station(1.36, 0.040)],
        [10, 2],
        Coat::Brass,
    ));
    parts.push(limb(
        &[station(1.30, 0.025), station(2.42, 0.022)],
        [8, 2],
        WHITE,
    ));
    parts.push(
        canopy(
            1.26,
            0.50,
            12,
            0.20,
            [Coat::Cloth(Hue::Aqua), Coat::Cloth(Hue::White)],
        )
        .part(at(1.92), lean),
    );
    parts.push(super::domes::finial(at(2.40), 0.24));
    parts.push(towel(1.45, 0.66).part([-0.42, sand - 0.022, -0.30], quat_y(0.22)));
    let mut pillow = Icing::new();
    pillow.set(&knob(TURQUOISE, 0.12), [0.0; 3], quat_z(PI / 2.0));
    pillow.block(TURQUOISE, [0.40, 0.17, 0.17], [0.0, 0.0, 0.0]);
    parts.push(pillow.part([-0.56, sand + 0.078, 0.22], quat_y(0.22)));
    parts.push(ball(0.17).part(
        [0.26, sand + 0.135, -0.86],
        quat_mul(quat_y(0.6), quat_x(0.7)),
    ));
    parts.push(castle().part([0.72, sand - 0.035, -0.22], quat_y(-0.35)));
    parts.extend(pail([1.02, sand - 0.045, 0.38], 0.085, CORAL));
    let mut spade = Icing::new();
    spade.bar(LEMON, [0.0, 0.10, 0.0], [0.0, 0.42, 0.0], 0.022);
    spade.bar(LEMON, [-0.045, 0.42, 0.0], [0.045, 0.42, 0.0], 0.024);
    spade.block(TURQUOISE, [0.11, 0.17, 0.012], [0.0, 0.075, 0.0]);
    parts.push(spade.part(
        [0.78, sand - 0.02, 0.52],
        quat_mul(quat_y(0.5), quat_x(0.28)),
    ));
    parts.push(starfish(0.085, Coat::Paint(Hue::Rose)).part(
        [0.42, sand - 0.002, 0.62],
        quat_mul(quat_y(0.4), quat_x(PI / 2.0)),
    ));
    let root = parts.remove(0);
    nest(root, bound(parts))
}
