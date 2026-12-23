//! Bone Pile - a poor Gothic Horror prop. What a sexton did with the dead
//! when the ground was full: long bones laid crosswise like cordwood, clean
//! skulls on top of them, a marsh light burning in the highest one.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    cushion, firm, jitter, limb, nest, quat_mul, quat_x, quat_y, quat_z,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{candle, long_bone, skull};

pub struct BonePile;

impl CatalogueEntry for BonePile {
    fn slug(&self) -> &'static str {
        "bone_pile"
    }
    fn name(&self) -> &'static str {
        "Bone Pile"
    }
    fn description(&self) -> &'static str {
        "Long bones stacked like cordwood under clean skulls, a green marsh light in the highest one."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_POOR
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

/// The stack: bones along Z, then along X, then along Z.
fn stack() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut i = 0;
    for (layer, (n, wide, long, y)) in [
        (7, 0.98, 0.74, 0.20),
        (5, 0.62, 0.92, 0.295),
        (6, 0.80, 0.62, 0.39),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..n {
            i += 1;
            let along = wide * ((k as f32 + 0.5) / n as f32 - 0.5);
            let slip = 0.035 * jitter(i, 1);
            let skew = 0.09 * jitter(i, 2);
            let flip = if i % 2 == 0 { 0.0 } else { PI };
            let coat = [Coat::Bone, Coat::OldBone, Coat::Bone][i % 3];
            let half = if i % 2 == 0 { -long / 2.0 } else { long / 2.0 };
            let (at, turn) = if layer % 2 == 0 {
                (
                    [along, y, half + slip],
                    quat_mul(quat_y(skew), quat_x(FRAC_PI_2 + flip)),
                )
            } else {
                (
                    [half + slip, y, along],
                    quat_mul(quat_y(skew), quat_z(-FRAC_PI_2 + flip)),
                )
            };
            parts.push(long_bone(
                at,
                turn,
                long,
                0.030 + 0.004 * jitter(i, 4),
                coat,
            ));
        }
    }
    parts
}

/// Ten skulls looking out, and one over them with the light in it.
fn skulls() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, [x, y, z, turn]) in [
        [-0.27, 0.415, -0.17, 0.35],
        [0.0, 0.42, -0.21, -0.06],
        [0.27, 0.415, -0.16, -0.4],
        [-0.17, 0.42, 0.13, 2.7],
        [0.17, 0.42, 0.14, -2.6],
        [0.56, 0.10, -0.30, -0.7],
        [-0.45, 0.10, -0.36, 0.5],
        [-0.14, 0.11, -0.43, 0.15],
        [0.17, 0.11, -0.42, -0.2],
        [0.50, 0.11, 0.22, -2.1],
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Bone, Coat::OldBone][i % 2];
        let turn = quat_mul(quat_y(turn), quat_z(0.12 * jitter(i, 6)));
        parts.extend(skull([x, y, z], turn, 0.92, coat, Coat::Dark));
    }
    let mut top = skull(
        [0.0, 0.625, -0.03],
        quat_y(0.10),
        1.05,
        Coat::Bone,
        Coat::Marsh,
    );
    top[1] = lit(top[1].clone(), Lamp::Flame { over: 0.8 });
    parts.extend(top);
    parts.extend(candle([0.02, 0.885, 0.02], 0.07, None));
    parts
}

fn build_tree() -> Generator {
    let mound = firm(cushion(
        [0.80, 0.22, 0.66],
        [0.8, 0.7],
        [10, 22],
        [0.0, 0.0, 0.0],
        Coat::Sward,
    ));
    let mut parts = vec![firm(cushion(
        [0.36, 0.13, 0.25],
        [0.4, 0.3],
        [8, 14],
        [0.0, 0.28, 0.0],
        Coat::Earth,
    ))];
    parts.extend(stack());
    parts.extend(skulls());
    // Ribs stuck in the turf at its side.
    for i in 0..4 {
        let z = 0.36 - 0.13 * i as f32;
        let r = 0.23 - 0.015 * i as f32;
        parts.push(limb(
            &[
                [-0.52, 0.04, z, 0.018],
                [-0.60 - r * 0.45, 0.24, z + 0.01, 0.019],
                [-0.60 - r * 0.25, 0.42, z + 0.03, 0.016],
                [-0.60 + r * 0.30, 0.50, z + 0.04, 0.010],
            ],
            [6, 4],
            [Coat::OldBone, Coat::Bone][i % 2],
        ));
    }
    nest(mound, parts)
}
