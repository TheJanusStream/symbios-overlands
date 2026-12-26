//! Gas lamp - a Steampunk prop (#972): an iron stem that grows out of a ring
//! of brass leaves, leans, and bows over like a fern, with one amber lily
//! hanging from its tip. It stands slim enough to line a path.
//!
//! The stem's plane is turned out of both axes, so that it is seen to bow
//! from the path's length and from across it.

use crate::catalogue::items::util::{carried, drum, firm, id_quat, plus, quat_y, quat_z, thrown};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::making::light::Lamp;
use crate::pds::Generator;
use crate::seeded::ThemeArchetype;

use super::coats::Coat;
use super::flora::{curl, leaves, lily, stand, stem};
use super::fx;
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{leaf, moved, whip};

/// Where the lily hangs from, in the stem's own plane.
const NECK: [f32; 3] = [0.56, 3.46, 0.0];
/// How far the stem's plane is turned from facing the path.
const TURN: f32 = 0.85;

pub struct GasLamp;

impl CatalogueEntry for GasLamp {
    fn slug(&self) -> &'static str {
        "gas_lamp"
    }
    fn name(&self) -> &'static str {
        "Gas Lamp"
    }
    fn description(&self) -> &'static str {
        "Iron stem in brass leaves that bows like a fern, an amber glass lily at its tip."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        Some(Lining::Post {
            stride: 16.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Steampunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::STEAM_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.6,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

fn build_tree() -> Generator {
    let mut parts = vec![
        firm(thrown(
            &[
                (0.24, 0.0),
                (0.25, 0.05),
                (0.15, 0.12),
                (0.115, 0.34),
                (0.15, 0.44),
                (0.095, 0.52),
                (0.075, 0.80),
                (0.0, 0.80),
            ],
            12,
            [0.0, 0.16, 0.0],
            Coat::Iron,
        )),
        leaves(Coat::Brass, 0.125, 0.46, 6, 0.2).part([0.0, 0.24, 0.0], id_quat()),
    ];
    let mut plane = vec![stem(
        &[
            [0.0, 0.85, 0.0, 0.072],
            [-0.02, 1.55, 0.0, 0.054],
            [-0.10, 2.35, 0.0, 0.046],
            [-0.10, 3.00, 0.0, 0.042],
            [0.02, 3.48, 0.0, 0.038],
            [0.24, 3.74, 0.0, 0.034],
            [0.46, 3.72, 0.0, 0.030],
            [0.56, 3.58, 0.0, 0.026],
            [NECK[0], NECK[1] - 0.02, 0.0, 0.022],
        ],
        3,
    )];
    let mut iron = Wrought::new();
    // Sword leaves up the stem, and the tendrils that leave it.
    for (foot, lean, long, sweep) in [
        ([0.03, 0.95], 1.42, 0.95, -0.16),
        ([-0.03, 1.00], 1.78, 0.72, 0.14),
    ] {
        iron.sheet(
            Coat::Iron,
            &moved(&leaf(long, 0.12, sweep), lean, foot),
            0.0,
        );
    }
    let back = whip([-0.09, 2.35], 1.75, 1.25, [0.25, 6.4, 2.4], 12);
    iron.strap(Coat::Iron, &back, [0.036, 0.020], 0.036, 0.0);
    let under = whip([-0.10, 2.90], 1.35, 0.95, [-0.4, -6.6, 2.2], 11);
    iron.strap(Coat::Iron, &under, [0.032, 0.018], 0.030, 0.0);
    iron.set(
        &curl(Coat::Iron, 0.24, 0.018),
        [0.20, 3.76, 0.0],
        quat_z(0.35),
    );
    for (y, r, x) in [
        (1.55, 0.082, -0.02),
        (2.35, 0.070, -0.10),
        (2.92, 0.060, -0.10),
    ] {
        iron.drum(Coat::Brass, [r, 0.055], [x, y, 0.0], id_quat(), 0.0);
    }
    plane.push(iron.here());
    let lamp = Lamp::Bulb { over: 2.95 };
    plane.extend(lily(NECK, 0.52, Coat::Amber, Some(lamp)));
    parts.extend(carried(plane, [0.0; 3], quat_y(TURN), 1.0));
    let mut foot = firm(drum(
        0.32,
        0.18,
        12,
        plus([0.0; 3], [0.0, 0.09, 0.0]),
        Coat::Stone,
    ));
    foot.audio = fx::gas_mantle_hiss();
    stand(foot, parts)
}
