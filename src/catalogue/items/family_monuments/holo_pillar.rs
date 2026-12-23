//! Owner Holo-Pillar - a family monument for worlds of machines and stars
//! (#1796): Space-Outpost, Cyberpunk and Alien-Monolithic.
//!
//! A pillar of black stone carries a black disc before a ring of light, as
//! a planet stands before its sun, and in the disc is the picture of the
//! room's owner in a thin golden frame. A star map in gold runs down the
//! pillar, and light rises in its seam from a round step.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::space_outpost::eclipse::{corona, gold, light, star_map, stone};
use crate::catalogue::items::util::{
    battered, bind, boss, drum, finish, firm, footing_disc, nest, pfp_panel, quat_x, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

/// The portrait's side, the disc's middle and the radius of its blocks.
const PANEL: f32 = 1.5;
const EYE: f32 = 3.70;
const R: f32 = 1.40;
/// Half how deep the disc is.
const DEEP: f32 = 0.16;
/// The top of the round step.
const STEP: f32 = 0.34;
const CLEARANCE: f32 = 2.5;

pub struct HoloPillarMonument;

impl CatalogueEntry for HoloPillarMonument {
    fn slug(&self) -> &'static str {
        "holo_pillar_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Holo-Pillar"
    }
    fn description(&self) -> &'static str {
        "A black pillar lifts a dark disc before a ring of light, and in the disc one sees who lives here."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let step = firm(drum(1.45, STEP, 40, [0.0, STEP / 2.0, 0.0], stone(1)));
    let mut parts = vec![
        footing_disc(1.35, CLEARANCE),
        drum(1.485, 0.055, 40, [0.0, 0.14, 0.0], light()),
        firm(drum(1.02, 0.26, 36, [0.0, STEP + 0.10, 0.0], stone(2))),
        drum(1.05, 0.035, 36, [0.0, STEP + 0.17, 0.0], gold()),
    ];
    // The pillar, two leaves of stone with the light between them.
    let foot = STEP + 0.20;
    let high = EYE - R - foot + 0.26;
    for e in [-1.0, 1.0] {
        parts.push(firm(battered(
            [0.40, high, 0.52],
            [e * 0.235, foot, 0.0],
            [0.12, 0.22],
            0.02,
            stone(0),
        )));
    }
    parts.push(slab(
        [0.10, high - 0.04, 0.34],
        [0.0, foot + high / 2.0, 0.0],
        light(),
    ));
    // The disc: one round stone, dark as the night, and the ring round it.
    let middle = [0.0, EYE, 0.0];
    parts.push(firm(tipped(
        drum(R - 0.06, 2.0 * DEEP, 48, middle, stone(0)),
        quat_x(std::f32::consts::FRAC_PI_2),
    )));
    parts.extend(corona(middle, R, [0.27, 0.42], 20, foot));
    parts.extend(portrait(did));
    parts.extend(star_map(
        [0.0, foot, 0.0],
        0.252,
        &[
            [-0.30, 0.22, 0.034],
            [-0.17, 0.52, 0.022],
            [-0.31, 0.86, 0.028],
            [-0.18, 1.22, 0.020],
            [0.18, 0.34, 0.022],
            [0.32, 0.64, 0.036],
            [0.19, 0.98, 0.022],
            [0.30, 1.30, 0.026],
        ],
        &[[0, 1], [1, 2], [2, 3], [4, 5], [5, 6], [6, 7]],
    ));
    // The star over it, which breathes.
    parts.push(drum(0.016, 0.44, 8, [0.0, EYE + R + 0.30, 0.0], gold()));
    parts.push(lit(
        boss([0.095; 3], [10, 14], [0.0, EYE + R + 0.56, 0.0], light()),
        Lamp::Beacon { over: 4.6 },
    ));
    nest(step, bind(parts))
}

/// The picture in its golden frame on a slab before the disc.
fn portrait(did: &str) -> Vec<Generator> {
    let face = -DEEP - 0.09;
    let mut parts = vec![
        firm(slab(
            [PANEL + 0.10, PANEL + 0.10, 0.10],
            [0.0, EYE, face + 0.080],
            finish([0.015, 0.018, 0.026], 0.5, 0.0),
        )),
        pfp_panel(did, PANEL, [0.0, EYE, face]),
    ];
    let off = PANEL / 2.0 + 0.045;
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.062, PANEL + 0.164, 0.13],
            [e * off, EYE, face + 0.040],
            gold(),
        ));
        parts.push(slab(
            [PANEL + 0.140, 0.062, 0.126],
            [0.0, EYE + e * off, face + 0.040],
            gold(),
        ));
    }
    // Stars on what is left of the disc round it.
    parts.extend(star_map(
        [0.0, EYE, 0.0],
        DEEP,
        &[
            [-0.98, 0.42, 0.030],
            [-1.10, -0.10, 0.042],
            [-0.96, -0.52, 0.024],
            [0.99, 0.30, 0.024],
            [1.12, -0.16, 0.036],
            [0.97, -0.48, 0.026],
            [-0.36, 1.03, 0.030],
            [0.18, 1.12, 0.040],
            [0.50, 0.98, 0.022],
            [-0.30, -1.06, 0.028],
            [0.34, -1.02, 0.036],
        ],
        &[[0, 1], [1, 2], [3, 4], [4, 5], [6, 7], [7, 8], [9, 10]],
    ));
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
    use crate::catalogue::items::util::{assert_owner_panel, assert_sanitize_stable};

    #[test]
    fn build_round_trips_through_sanitize() {
        assert_sanitize_stable(
            &HoloPillarMonument.build("did:plc:test"),
            "holo_pillar_monument",
        );
    }

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&HoloPillarMonument, "did:plc:test");
    }

    #[test]
    fn nothing_z_fights_or_floats() {
        let built = HoloPillarMonument.build("did:plc:test");
        assert_no_z_fighting(&built, "holo_pillar_monument");
        assert_nothing_floats(&built, "holo_pillar_monument");
    }
}
