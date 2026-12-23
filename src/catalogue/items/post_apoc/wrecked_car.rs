//! Wrecked car - a Post-Apocalypse prop: the round-shouldered saloon of the
//! old city, where it ran out of petrol, and what has been planted in it
//! since (#972). Its bonnet stands open over a bed of sunflowers and
//! poppies, tomatoes climb out through the roofless windows, a creeper has
//! taken the boot. One wheel has gone to somebody who needed it - a pile of
//! bricks stands in for it - and one front door is another car's, yellow.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    firm, id_quat, jitter, nest, plus, quat_mul, quat_x, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::bodies::{BODY, Bonnet, CABIN, Saloon, TYRE, WHEEL};
use super::coats::{BONE, CORAL, Coat, Hue, SUN};
use super::garden::{bush, creeper, flowers, grass, lettuce, sunflower, tomato};
use super::salvage::{bound, tyre};
use super::stencils::{fish, sun};
use crate::catalogue::items::util::cushion;

pub struct WreckedCar;

impl CatalogueEntry for WreckedCar {
    fn slug(&self) -> &'static str {
        "wrecked_car"
    }
    fn name(&self) -> &'static str {
        "Wrecked Car"
    }
    fn description(&self) -> &'static str {
        "Old turquoise saloon on three wheels, sunflowers and poppies growing under its open bonnet."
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
            clearance: 2.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const CAR: Saloon = Saloon {
    paint: Hue::Turquoise,
    roof: Hue::Bone,
    bonnet: Bonnet::Up,
    glass: false,
    wheels: [false, true, true, true],
    doors: [Some(Hue::Sun), None],
};

fn build_tree() -> Generator {
    let mut parts = CAR.parts();
    let body = parts.remove(0);
    let flank = |x: f32, y: f32| -BODY.half_width(x, y) - 0.014;

    // The bed where the engine was.
    parts.push(cushion(
        [0.56, 0.07, 0.48],
        [0.4, 0.5],
        [6, 24],
        [1.10, 0.86, 0.0],
        Coat::Soil,
    ));
    let bed = [1.10, 0.90, 0.0];
    parts.extend(sunflower(plus(bed, [-0.24, 0.0, 0.18]), 0.98, 0.20, 0.25));
    parts.extend(sunflower(plus(bed, [0.10, 0.0, 0.26]), 0.72, 0.17, -0.45));
    parts.extend(sunflower(plus(bed, [-0.30, 0.0, -0.20]), 0.66, 0.16, 0.05));
    parts.extend(flowers(
        plus(bed, [0.18, 0.0, -0.18]),
        0.24,
        0.30,
        8,
        [CORAL, BONE],
        1,
    ));
    parts.extend(bush(plus(bed, [0.30, 0.0, 0.14]), 0.20, 0.30, 7, 1));
    parts.extend(lettuce(plus(bed, [0.02, 0.0, -0.32]), 0.13, 2));

    // The cabin is a greenhouse whose glass has gone.
    parts.push(cushion(
        [0.86, 0.06, 0.54],
        [0.4, CABIN.plan],
        [6, 28],
        [CABIN.at[0], 0.90, 0.0],
        Coat::Soil,
    ));
    parts.extend(tomato([0.10, 0.92, -0.20], 0.42, 5, 1));
    parts.extend(tomato([-0.50, 0.92, -0.22], 0.40, 5, 4));
    parts.extend(bush([-0.22, 0.92, 0.10], 0.40, 0.42, 11, 2));
    parts.extend(bush([-0.62, 0.92, 0.16], 0.36, 0.40, 9, 4));

    // A creeper up over the tail and along the flank.
    let tail = [-1.30, 0.99, -0.30];
    parts.extend(creeper(
        &[[0.45, 0.0], [0.10, 0.10], [-0.30, 0.0], [-0.55, 0.20]],
        0.34,
        tail,
        quat_mul(quat_y(0.2), quat_x(PI / 2.0 - 0.15)),
        3,
    ));
    parts.extend(creeper(
        &[[-1.52, 0.86], [-1.36, 0.62], [-1.42, 0.40]],
        0.30,
        [0.0, 0.0, flank(-1.40, 0.66)],
        id_quat(),
        6,
    ));

    // A sun on the odd door and a shoal along the wing behind it.
    parts.extend(sun(
        0.19,
        [-0.02, 0.62, flank(0.0, 0.62) - 0.004],
        CORAL,
        BONE,
    ));
    parts.extend(fish(
        0.34,
        [-0.80, 0.70, flank(-0.8, 0.70) + 0.006],
        quat_y(PI),
        BONE,
    ));

    // Bricks for a wheel.
    let [x, z] = [WHEEL[0], -WHEEL[1] - 0.03];
    for k in 0..4 {
        let across = k % 2 == 1;
        for e in [-1.0, 1.0] {
            let off = 0.062 * e;
            let [dx, dz] = if across {
                [off * 1.05, 0.0]
            } else {
                [0.0, off]
            };
            let size = if across {
                [0.118, 0.066, 0.246]
            } else {
                [0.244, 0.066, 0.116]
            };
            let coat = if (k + (e > 0.0) as usize).is_multiple_of(3) {
                CORAL
            } else {
                Coat::Paint(Hue::Rust)
            };
            let turn = quat_y(0.06 * jitter(k, 3));
            parts.push(tipped(
                slab(size, [x + dx, 0.032 + 0.065 * k as f32, z + dz], coat),
                turn,
            ));
        }
    }
    // Its tyre lies before the car, painted, with a cabbage in it.
    let ring = [1.42, 0.0, -1.38];
    let [r, w] = TYRE;
    parts.push(firm(tyre(
        r,
        w,
        plus(ring, [0.0, 0.5 * w - 0.01, 0.0]),
        id_quat(),
        SUN,
    )));
    parts.push(cushion(
        [0.20, 0.05, 0.20],
        [0.5, 1.0],
        [6, 14],
        plus(ring, [0.0, 0.12, 0.0]),
        Coat::Soil,
    ));
    parts.extend(lettuce(plus(ring, [0.0, 0.15, 0.0]), 0.19, 1));
    // The hub cap somebody means to come back for.
    parts.push(super::salvage::hub_cap(
        0.14,
        [0.52, 0.12, -0.98],
        quat_mul(quat_z(0.1), quat_x(-1.15)),
    ));
    for (i, [x, z]) in [
        [-1.62, -0.72],
        [-0.72, -0.80],
        [0.62, -0.78],
        [1.72, -0.50],
        [-1.40, 0.92],
        [0.30, 0.84],
        [1.50, 0.86],
        [-1.95, 0.20],
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(grass([x, 0.0, z], 0.24 + 0.05 * (i % 2) as f32, i % 3));
    }
    nest(body, bound(parts))
}
