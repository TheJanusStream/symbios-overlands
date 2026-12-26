//! Pressure tank - a Steampunk prop (#972): a copper vessel shaped as a bud,
//! hooped in brass and held in the leaves of an iron calyx, with its gauge,
//! a weighted safety valve, and a pipe with its handwheel.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{cut_round, firm, hoop, id_quat, thrown};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{gauge, handwheel, pipe};
use super::flora::stand;
use super::fx;
use crate::catalogue::items::steampunk::coats::Wrought;

pub struct PressureTank;

impl CatalogueEntry for PressureTank {
    fn slug(&self) -> &'static str {
        "pressure_tank"
    }
    fn name(&self) -> &'static str {
        "Pressure Tank"
    }
    fn description(&self) -> &'static str {
        "A bud-shaped copper vessel in brass hoops, held by the leaves of an iron calyx."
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
            clearance: 1.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The vessel: its radius and its height over its foot.
const VESSEL: [(f32, f32); 10] = [
    (0.0, 0.0),
    (0.26, 0.02),
    (0.56, 0.20),
    (0.735, 0.50),
    (0.765, 0.80),
    (0.685, 1.16),
    (0.500, 1.44),
    (0.260, 1.62),
    (0.120, 1.69),
    (0.0, 1.69),
];
const FOOT: f32 = 0.62;

/// The vessel's radius at `y` over its foot.
fn wide(y: f32) -> f32 {
    let at = VESSEL.windows(2).find(|w| y <= w[1].1 && w[1].1 > w[0].1);
    let [(a, low), (b, high)] = at.map_or([VESSEL[8], VESSEL[9]], |w| [w[0], w[1]]);
    a + (b - a) * (y - low) / (high - low).max(1.0e-3)
}

fn build_tree() -> Generator {
    let mut parts = vec![
        thrown(
            &[(0.98, 0.0), (0.96, 0.07), (0.88, 0.07), (0.88, 0.08)],
            16,
            [0.0, 0.20, 0.0],
            Coat::Garnet,
        ),
        firm(thrown(
            &[
                (0.50, 0.0),
                (0.46, 0.05),
                (0.20, 0.14),
                (0.17, 0.26),
                (0.30, 0.40),
                (0.34, 0.50),
                (0.0, 0.50),
            ],
            14,
            [0.0, 0.26, 0.0],
            Coat::Iron,
        )),
        firm(thrown(&VESSEL, 22, [0.0, FOOT, 0.0], Coat::Copper)),
    ];
    let mut rivet = Wrought::new();
    for y in [0.52, 1.18] {
        let r = wide(y) + 0.022;
        parts.push(hoop([r, 0.030], [6, 22], [0.0, FOOT + y, 0.0], Coat::Brass));
        for side in [-0.075, 0.075] {
            rivet.rod(
                Coat::Brass,
                [wide(y + side) - 0.02, FOOT + y + side, 0.0],
                [wide(y + side) + 0.022, FOOT + y + side, 0.0],
                0.020,
                0.3,
            );
        }
    }
    let mut metal = Wrought::new();
    metal.round(&rivet, 20, 0.05);
    let mut leaf = Wrought::new();
    leaf.petal(
        Coat::Iron,
        &[
            [0.27, 0.62, 0.10],
            [0.61, 0.83, 0.25],
            [0.79, 1.14, 0.27],
            [0.83, 1.46, 0.18],
            [0.90, 1.66, 0.09],
            [1.04, 1.78, 0.0],
        ],
    );
    leaf.cane(
        Coat::Iron,
        &[
            [0.20, 0.52, 0.0, 0.034],
            [0.63, 0.80, 0.0, 0.032],
            [0.81, 1.14, 0.0, 0.028],
            [0.85, 1.46, 0.0, 0.022],
            [0.94, 1.68, 0.0, 0.015],
        ],
    );
    metal.round(&leaf, 6, TAU / 12.0);
    // The neck, and on it the safety valve: its lever and its weight.
    let top = FOOT + 1.69;
    let up = id_quat();
    metal.drum(Coat::Brass, [0.17, 0.06], [0.0, top - 0.02, 0.0], up, 0.0);
    metal.drum(Coat::Copper, [0.105, 0.16], [0.0, top + 0.07, 0.0], up, 0.0);
    metal.drum(
        Coat::Brass,
        [0.145, 0.045],
        [0.0, top + 0.155, 0.0],
        up,
        0.0,
    );
    metal.drum(Coat::Brass, [0.060, 0.12], [0.0, top + 0.22, 0.0], up, 0.35);
    metal.rod(
        Coat::Iron,
        [-0.17, top + 0.285, 0.0],
        [0.60, top + 0.315, 0.0],
        0.017,
        0.0,
    );
    metal.block(Coat::Iron, [0.035, 0.32, 0.05], [-0.12, top + 0.15, 0.0]);
    metal.rod(
        Coat::Iron,
        [0.54, top + 0.31, 0.0],
        [0.54, top + 0.20, 0.0],
        0.010,
        0.0,
    );
    metal.drum(
        Coat::Garnet,
        [0.085, 0.13],
        [0.54, top + 0.14, 0.0],
        up,
        0.0,
    );
    metal.drum(
        Coat::Brass,
        [0.092, 0.022],
        [0.54, top + 0.14, 0.0],
        up,
        0.0,
    );
    parts.push(metal.here());
    let face = -wide(0.98) - 0.10;
    parts.extend(gauge([0.0, FOOT + 1.02, face], 0.20, id_quat()));
    let mut stub = Wrought::new();
    stub.rod(
        Coat::Brass,
        [0.0, FOOT + 1.02, face + 0.2],
        [0.0, FOOT + 1.02, face - 0.01],
        0.055,
        0.0,
    );
    // The pipe that leaves the vessel's foot, and its handwheel.
    parts.extend(pipe(
        &[
            [0.62, FOOT + 0.34, -0.42],
            [0.86, FOOT + 0.38, -0.62],
            [1.06, FOOT + 0.24, -0.78],
            [1.10, FOOT - 0.10, -0.80],
            [1.10, 0.03, -0.80],
        ],
        0.062,
        [Coat::Copper, Coat::Brass],
    ));
    stub.rod(
        Coat::Brass,
        [1.10, 0.44, -0.80],
        [1.10, 0.44, -1.02],
        0.026,
        0.0,
    );
    stub.set(
        &handwheel(Coat::Garnet, 0.15),
        [1.10, 0.44, -1.01],
        id_quat(),
    );
    parts.push(stub.here());
    parts.push(fx::wisp([0.0, top + 0.30, 0.0], 0x5e02));
    let plinth = cut_round(
        &[(1.02, 0.0), (1.02, 0.20), (0.0, 0.20)],
        16,
        [0.0; 3],
        Coat::Cream,
    );
    stand(firm(plinth), parts)
}
