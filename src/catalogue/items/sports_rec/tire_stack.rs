//! Training tyres of a poor ground (#972). Somebody had four ends of paint:
//! a stack of tyres in the festival's order is a planter now, three more are
//! dug in upright for the little ones to hop along, and one is still black
//! and waits for its colour.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, drum, firm, hoop, jitter, nest, quat_mul, quat_y, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, OLD_BANDS};
use super::kit::{ball, tub};

pub struct TireStack;

impl CatalogueEntry for TireStack {
    fn slug(&self) -> &'static str {
        "tire_stack"
    }
    fn name(&self) -> &'static str {
        "Tyre Stack"
    }
    fn description(&self) -> &'static str {
        "Old tyres painted in bright colours: a stack with flowers in it, three in the ground to hop over."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SPORTS_POOR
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

/// A tyre lying on its side round the origin, 0.44 m to its tread.
fn tyre(at: [f32; 3], coat: Coat) -> Generator {
    hoop([0.322, 0.114], [12, 28], at, coat)
}

fn build_tree() -> Generator {
    const HIGH: f32 = 0.226;
    // The lowest tyre is dug in, so the stack stands on any slope.
    let root = firm(drum(0.33, 1.02, 16, [0.32, 0.12, 0.25], Coat::Rubber));
    let mut parts = Vec::new();
    let mut order = OLD_BANDS;
    order.reverse();
    for (i, coat) in order.into_iter().enumerate() {
        let off = |salt: usize| 0.028 * jitter(i, salt);
        parts.push(tyre(
            [0.32 + off(3), 0.02 + HIGH * i as f32, 0.25 + off(11)],
            coat,
        ));
    }
    // Flowers in the top one; only they stand out of it.
    let mut flowers = tub([0.32, 0.50, 0.25], 0.33, 5);
    flowers.remove(0);
    parts.extend(flowers);
    // Three to hop over, each half in the ground.
    for (i, [x, z]) in [[-0.92, -0.42], [-0.38, -0.60], [0.18, -0.66]]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::OldYellow, Coat::OldSky, Coat::OldOrange][i];
        let turn = quat_mul(quat_y(0.18 - 0.16 * i as f32), quat_z(FRAC_PI_2));
        parts.push(tipped(tyre([x, 0.05 + 0.02 * i as f32, z], coat), turn));
    }
    // The black one leans on the stack, and a paint pot stands by.
    parts.push(tipped(
        tyre([-0.36, 0.37, 0.42], Coat::Rubber),
        quat_mul(quat_y(-0.25), quat_z(1.25)),
    ));
    parts.push(drum(0.085, 0.42, 12, [0.92, -0.02, -0.30], Coat::Silver));
    parts.push(drum(0.074, 0.02, 12, [0.92, 0.19, -0.30], Coat::OldLeaf));
    parts.push(tipped(
        slab([0.026, 0.34, 0.026], [0.95, 0.27, -0.30], Coat::Ash),
        quat_z(-0.35),
    ));
    parts.extend(ball(
        [-0.98, 0.10, 0.28],
        0.15,
        &[
            Coat::OldWhite,
            Coat::OldOrange,
            Coat::OldWhite,
            Coat::OldSky,
        ],
    ));
    nest(root, bind(parts))
}
