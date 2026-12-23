//! Fountain - a low stone basin, a turned pedestal and a bronze dish that
//! spills over in eight threads of water (#972). A prosperity-Rich scatter
//! prop: water given away.
//!
//! Every stone is one turned body with its mouldings in the outline, and
//! the basin's rim is as high and as broad as a seat. The water lies dark
//! and quiet, because it is deep and not because it is painted blue; only
//! what falls and springs is bright. The jet and its mist are particles
//! ([`super::fx`]) and the splash sounds from the jet.
//!
//! A dove drinks at the rim. Another waits its turn on the dish.

use crate::catalogue::items::util::{
    assemble, blade, boss, cut_round, disc, drum, firm, hoop, limb, nest, planted, quat_x, quat_y,
    round, thrown, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::fx;
use super::life::{self, Bird};

/// Every fountain throws the same jet, whatever world it stands in.
const FX_SEED: u64 = 0x0F00_47A1;
/// The rim's height, the water's, and the dish's lip.
const RIM: f32 = 0.690;
const POOL: f32 = 0.605;
const LIP: f32 = 1.530;
const LIP_R: f32 = 0.660;

pub struct Fountain;

impl CatalogueEntry for Fountain {
    fn slug(&self) -> &'static str {
        "fountain"
    }
    fn name(&self) -> &'static str {
        "Fountain"
    }
    fn description(&self) -> &'static str {
        "Stone basin under a bronze dish that spills in eight threads. A dove is drinking."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::only(ProsperityTier::Rich)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.0,
            min_spawn_dist: 22.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The basin: step, wall with its cove, broad worn rim, and the inside.
fn basin() -> Generator {
    firm(cut_round(
        &[
            (0.0, -0.32),
            (1.690, -0.32),
            (1.690, 0.155),
            (1.665, 0.180),
            (1.520, 0.180),
            (1.505, 0.210),
            (1.460, 0.240),
            (1.445, 0.535),
            (1.480, 0.575),
            (1.560, 0.605),
            (1.575, 0.640),
            (1.560, 0.678),
            (1.530, RIM),
            (1.300, RIM),
            (1.275, 0.670),
            (1.265, 0.420),
        ],
        44,
        [0.0; 3],
        Coat::Stone,
    ))
}

fn pedestal() -> Generator {
    firm(cut_round(
        &[
            (0.0, 0.200),
            (0.330, 0.200),
            (0.330, 0.685),
            (0.300, 0.715),
            (0.225, 0.735),
            (0.200, 0.770),
            (0.235, 0.850),
            (0.240, 0.915),
            (0.195, 1.015),
            (0.130, 1.115),
            (0.110, 1.190),
            (0.150, 1.225),
            (0.160, 1.255),
            (0.130, 1.285),
            (0.0, 1.285),
        ],
        20,
        [0.0; 3],
        Coat::Stone,
    ))
}

/// The dish on its cup of leaves.
fn dish() -> Vec<Generator> {
    let shell = thrown(
        &[
            (0.0, 1.270),
            (0.120, 1.285),
            (0.300, 1.340),
            (0.500, 1.425),
            (0.625, 1.500),
            (LIP_R, 1.532),
            (0.650, 1.548),
            (0.610, 1.535),
            (0.480, 1.460),
            (0.0, 1.430),
        ],
        32,
        [0.0; 3],
        Coat::Patina,
    );
    let mut parts = vec![
        shell,
        hoop([0.575, 0.013], [5, 32], [0.0, 1.466, 0.0], Coat::Patina),
        drum(0.592, 0.03, 28, [0.0, 1.503, 0.0], Coat::Water),
    ];
    // Leaves under the dish, their tips bent out.
    for (_, turn) in turns(8) {
        parts.push(planted(
            blade(
                turn + 0.39,
                &[
                    [0.095, 0.0, 0.014],
                    [0.165, 0.070, 0.017],
                    [0.265, 0.105, 0.014],
                    [0.350, 0.090, 0.004],
                ],
                4.2,
                [6, 2],
                Coat::Patina.into(),
            ),
            [0.0, 1.225, 0.0],
            quat_y(0.0),
        ));
    }
    // The bud the jet springs from, among four small leaves.
    parts.push(thrown(
        &[
            (0.0, 1.45),
            (0.105, 1.45),
            (0.090, 1.525),
            (0.050, 1.560),
            (0.075, 1.625),
            (0.070, 1.690),
            (0.030, 1.745),
            (0.018, 1.750),
            (0.0, 1.735),
        ],
        14,
        [0.0; 3],
        Coat::Bronze,
    ));
    for (_, turn) in turns(4) {
        parts.push(planted(
            blade(
                turn,
                &[
                    [0.045, 0.0, 0.012],
                    [0.105, 0.080, 0.013],
                    [0.150, 0.130, 0.010],
                    [0.200, 0.120, 0.004],
                ],
                3.6,
                [6, 2],
                Coat::Patina.into(),
            ),
            [0.0, 1.535, 0.0],
            quat_y(0.0),
        ));
    }
    parts
}

/// One thread of water from the lip to the pool, and the ring it draws.
fn thread(i: usize, turn: f32) -> Vec<Generator> {
    let slip = 0.012 * ((i * 3) % 4) as f32;
    let fall = [
        [0.560, LIP - 0.014, 0.018],
        [LIP_R + 0.004, LIP + 0.014, 0.016],
        [0.715, 1.430, 0.013],
        [0.755 + slip, 1.130, 0.012],
        [0.785 + slip, 0.760, 0.013],
        [0.800 + slip, POOL - 0.010, 0.019],
    ]
    .map(|[r, y, thick]| {
        let [x, y, z] = round(turn, r, y);
        [x, y, z, thick]
    });
    let foot = round(turn, 0.800 + slip, POOL + 0.004);
    vec![
        limb(&fall, [5, 2], Coat::Spray),
        boss([0.060, 0.022, 0.060], [4, 9], foot, Coat::Spray),
        hoop(
            [0.135 + slip, 0.010],
            [3, 14],
            [foot[0], POOL + 0.011, foot[2]],
            Coat::Spray,
        ),
    ]
}

fn build_tree() -> Generator {
    let mut parts = vec![
        basin(),
        drum(1.285, 0.06, 40, [0.0, POOL - 0.012, 0.0], Coat::Water),
        pedestal(),
    ];
    parts.extend(dish());
    for (i, turn) in turns(8) {
        parts.extend(thread(i, turn + 0.2));
    }
    // A bronze mouth in the wall for whoever comes with a jug, to the front.
    parts.push(disc(0.095, 0.030, 18, [0.0, 0.395, -1.452], Coat::Patina));
    parts.push(tipped(
        hoop([0.060, 0.012], [5, 14], [0.0, 0.395, -1.472], Coat::Patina),
        quat_x(std::f32::consts::FRAC_PI_2),
    ));
    parts.push(limb(
        &[
            [0.0, 0.398, -1.46, 0.022],
            [0.0, 0.402, -1.53, 0.021],
            [0.0, 0.372, -1.575, 0.018],
        ],
        [7, 2],
        Coat::Bronze,
    ));
    let drinks = round(-0.33, 1.375, RIM);
    parts.extend(life::bird(drinks, 1.90, 0.33, Bird::DOVE.bowed(0.85)));
    parts.extend(life::bird(
        round(-2.45, 0.632, LIP + 0.012),
        0.55,
        0.30,
        Bird::DOVE,
    ));

    // The splash rides the jet, so it is heard from where the water breaks.
    let mut jet = fx::water_jet([0.0, 1.74, 0.0], FX_SEED);
    jet.audio = fx::fountain_splash();
    parts.push(nest(
        jet,
        vec![fx::water_mist([0.0, 2.35, 0.0], FX_SEED ^ 0x55)],
    ));
    assemble(parts)
}
