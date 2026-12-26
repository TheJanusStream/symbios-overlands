//! Coal hopper - a Steampunk prop (#972): a bunker shaped as a tulip, oxblood
//! enamel between iron ribs that sweep down into its legs, heaped with coal,
//! and under its spout the walnut barrow that fetches it.

use crate::catalogue::items::util::{
    boss, cuboid_tapered_xz, firm, hoop, id_quat, prim, quat_mul, quat_x, quat_y, quat_z, thrown,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::coats::Coat;
use super::flora::{leaves, stand};
use crate::catalogue::items::steampunk::coats::Wrought;

pub struct CoalHopper;

impl CatalogueEntry for CoalHopper {
    fn slug(&self) -> &'static str {
        "coal_hopper"
    }
    fn name(&self) -> &'static str {
        "Coal Hopper"
    }
    fn description(&self) -> &'static str {
        "A tulip of oxblood enamel on iron stems, heaped with coal, a barrow under its spout."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let tulip = [
        (0.15, 0.0),
        (0.17, 0.10),
        (0.42, 0.28),
        (0.74, 0.56),
        (0.87, 0.90),
        (0.84, 1.18),
        (0.83, 1.32),
        (0.90, 1.46),
        (0.86, 1.46),
        (0.78, 1.30),
        (0.0, 1.26),
    ];
    const SPOUT: f32 = 1.14;
    let mut parts = vec![
        firm(thrown(&tulip, 20, [0.0, SPOUT, 0.0], Coat::Garnet)),
        hoop(
            [0.885, 0.034],
            [6, 20],
            [0.0, SPOUT + 1.455, 0.0],
            Coat::Brass,
        ),
        boss(
            [0.79, 0.30, 0.79],
            [8, 18],
            [0.0, SPOUT + 1.30, 0.0],
            Coat::Coal,
        ),
        thrown(
            &[
                (0.20, 0.0),
                (0.21, 0.03),
                (0.175, 0.10),
                (0.175, 0.20),
                (0.0, 0.20),
            ],
            14,
            [0.0, SPOUT - 0.10, 0.0],
            Coat::Brass,
        ),
    ];
    // An iron rib, and the leg it runs down into; petals of brass between.
    let mut leg = Wrought::new();
    leg.cane(
        Coat::Iron,
        &[
            [0.90, SPOUT + 1.43, 0.0, 0.022],
            [0.855, SPOUT + 1.18, 0.0, 0.030],
            [0.885, SPOUT + 0.90, 0.0, 0.035],
            [0.765, SPOUT + 0.54, 0.0, 0.040],
            [0.62, SPOUT + 0.22, 0.0, 0.046],
            [0.60, SPOUT - 0.20, 0.0, 0.048],
            [0.72, SPOUT - 0.62, 0.0, 0.050],
            [0.94, 0.16, 0.0, 0.052],
            [1.04, 0.05, 0.0, 0.060],
        ],
    );
    leg.drum(
        Coat::Iron,
        [0.115, 0.05],
        [1.04, 0.026, 0.0],
        id_quat(),
        0.0,
    );
    leg.cane(
        Coat::Iron,
        &[
            [0.60, SPOUT - 0.12, 0.0, 0.026],
            [0.44, SPOUT + 0.02, 0.0, 0.024],
            [0.19, SPOUT + 0.03, 0.0, 0.022],
        ],
    );
    let mut iron = Wrought::new();
    iron.round(&leg, 4, FRAC_PI_4);
    let mut petal = Wrought::new();
    petal.petal(
        Coat::Garnet,
        &[
            [0.24, SPOUT + 0.10, 0.10],
            [0.52, SPOUT + 0.30, 0.25],
            [0.82, SPOUT + 0.56, 0.38],
            [0.925, SPOUT + 0.90, 0.44],
            [0.905, SPOUT + 1.22, 0.40],
            [0.95, SPOUT + 1.48, 0.28],
            [1.04, SPOUT + 1.66, 0.12],
            [1.12, SPOUT + 1.74, 0.0],
        ],
    );
    petal.cane(
        Coat::Brass,
        &[
            [0.55, SPOUT + 0.31, 0.0, 0.020],
            [0.835, SPOUT + 0.56, 0.0, 0.022],
            [0.945, SPOUT + 0.90, 0.0, 0.022],
            [0.925, SPOUT + 1.22, 0.0, 0.020],
            [0.97, SPOUT + 1.48, 0.0, 0.017],
            [1.12, SPOUT + 1.75, 0.0, 0.012],
        ],
    );
    // The peacock's eye on every petal.
    let mut eye = Wrought::new();
    eye.coin(Coat::Brass, [0.140, 0.060], [0.0; 3]);
    eye.coin(Coat::Enamel, [0.108, 0.076], [0.0; 3]);
    eye.coin(Coat::Brass, [0.046, 0.092], [0.0; 3]);
    petal.set(&eye, [0.945, SPOUT + 0.93, 0.0], quat_y(-FRAC_PI_2));
    iron.round(&petal, 4, 0.0);
    parts.push(iron.here());
    parts.push(leaves(Coat::Iron, 0.15, 0.30, 6, 0.0).part([0.0, SPOUT - 0.02, 0.0], id_quat()));
    // The valve in the spout, and the lever that opens it.
    let mut lever = Wrought::new();
    lever.rod(
        Coat::Steel,
        [0.0, SPOUT - 0.02, 0.10],
        [0.0, SPOUT - 0.02, -0.52],
        0.018,
        0.0,
    );
    lever.rod(
        Coat::Brass,
        [0.0, SPOUT - 0.02, -0.50],
        [0.0, SPOUT - 0.34, -0.56],
        0.024,
        0.0,
    );
    parts.push(lever.here());
    // The barrow.
    let tub = [0.0, 0.62, -0.10];
    let mut cart = Wrought::new();
    cart.block(Coat::Steel, [1.02, 0.045, 0.045], [0.0, 0.31, tub[2]]);
    for x in [-0.36, 0.36] {
        cart.block(Coat::Iron, [0.045, 0.06, 1.42], [x, 0.385, tub[2] - 0.12]);
        cart.rod(Coat::Brass, [x, 0.40, -0.82], [x, 0.45, -1.08], 0.030, 0.15);
        cart.block(Coat::Iron, [0.05, 0.36, 0.05], [x, 0.20, -0.66]);
    }
    for z in [-0.42, 0.42] {
        cart.block(
            Coat::Brass,
            [0.92, 0.05, 0.035],
            [0.0, 0.76, tub[2] + z * 1.02],
        );
    }
    for x in [-0.46, 0.46] {
        cart.block(Coat::Brass, [0.035, 0.05, 0.86], [x, 0.76, tub[2]]);
    }
    let mut spoke = Wrought::new();
    spoke.block(Coat::Garnet, [0.030, 0.26, 0.026], [0.0, 0.13, 0.0]);
    let mut wheel = Wrought::new();
    for i in 0..8 {
        wheel.set(&spoke, [0.0; 3], quat_z(i as f32 * FRAC_PI_4 + 0.2));
    }
    let rim = crate::making::wrought::arc([0.0, 0.0], 0.27, [0.0, 2.0 * PI * 15.0 / 16.0], 16);
    wheel.ring(Coat::Iron, &rim, 0.045, 0.055, 0.0);
    wheel.coin(Coat::Brass, [0.055, 0.10], [0.0; 3]);
    for x in [-0.52, 0.52] {
        cart.set(&wheel, [x, 0.31, tub[2]], quat_y(FRAC_PI_2));
    }
    parts.push(cart.here());
    let body = cuboid_tapered_xz([0.84, 0.36, 0.78], [0.18, 0.18], Coat::Boards(0.12).into());
    // It widens upward: a tub stood on its head.
    parts.push(firm(prim(
        body,
        [tub[0], 0.59, tub[2]],
        quat_mul(quat_y(0.0), quat_x(PI)),
    )));
    parts.push(boss(
        [0.37, 0.15, 0.34],
        [6, 12],
        [0.0, 0.745, tub[2]],
        Coat::Coal,
    ));
    let hearth = firm(super::super::util::drum(
        1.18,
        0.10,
        20,
        [0.0, 0.02, 0.0],
        Coat::Setts,
    ));
    stand(hearth, parts)
}
