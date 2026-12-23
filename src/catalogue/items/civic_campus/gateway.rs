//! The gate of the university town (#972).
//!
//! `civic_gate.cga` builds it: two brick piers banded with limestone, each
//! under a copper dome, a lintel between them, and over it a round gable with
//! a blue clock to each side; iron gates with gilt points stand open. On the
//! gable sits the university's gilt owl, a lantern hangs on each pier, and
//! leaves blow through. The veil's edges lie 4 cm deep in the piers, the
//! lintel and the sill.

use crate::catalogue::items::util::{carried, firm, id_quat, limb, prim, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, lantern, owl};
use super::fx;
use super::halls::{FLOOR, on_flags, pumpkins, raised};
use super::street_college::college_rules;

pub struct CivicCampusGateway;

impl CatalogueEntry for CivicCampusGateway {
    fn slug(&self) -> &'static str {
        "civic_campus_gateway"
    }
    fn name(&self) -> &'static str {
        "Campus Gateway"
    }
    fn description(&self) -> &'static str {
        "Brick campus gate: two piers under copper domes, a clock in the gable, a gilt owl over open iron gates."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    // No prosperity_band(): the gateway is the theme's per-theme fallback
    // matched by role, so it must place in a civic room of any prosperity -
    // the underfunded quad gets the same ceremonial gate near spawn.
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.5,
            min_spawn_dist: 8.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The gate's lot (m).
const LOT: [f32; 2] = [5.4, 2.0];

const RULES: &str = college_rules!("street_signs.cga", "hall_turned.cga", "civic_gate.cga");

/// The opening: its half width between the limestone jambs, its sill and its
/// lintel (m), and how deep the veil's edges lie in them.
const HALF: f32 = 1.45;
const SILL: f32 = 0.26;
const LINTEL: f32 = 4.2;
const BED: f32 = 0.05;

fn build_tree() -> Generator {
    let mut parts = vec![
        raised(RULES, LOT, 1),
        prim(
            GeneratorKind::Gateway {
                size: Fp3([2.0 * (HALF + BED), LINTEL - SILL + 2.0 * BED, 0.72]),
            },
            [0.0, (SILL + LINTEL) / 2.0, 0.0],
            id_quat(),
        ),
        firm(slab(
            [3.24, 0.24, 1.5],
            [0.0, SILL - 0.12, 0.0],
            Coat::Stone,
        )),
        firm(slab(
            [3.04, 0.42, 1.0],
            [0.0, LINTEL + 0.21, 0.0],
            Coat::Stone,
        )),
        fx::leaf_drift([0.0, 2.4, -2.4], 0x0C1F_6A73),
    ];
    for e in [-1.0_f32, 1.0] {
        parts.push(firm(slab(
            [0.15, LINTEL - SILL + 0.04, 0.9],
            [e * (HALF + 0.075), (SILL + LINTEL) / 2.0, 0.0],
            Coat::Stone,
        )));
    }
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [0.0, 6.55, 0.0],
        id_quat(),
        0.95,
    ));
    for e in [-1.0_f32, 1.0] {
        let x = e * 2.1;
        // A lantern before each pier, under a scrolled bracket.
        parts.push(limb(
            &[
                [x, 3.30, -0.60, 0.024],
                [x, 3.72, -0.74, 0.022],
                [x, 3.84, -0.98, 0.020],
                [x, 3.70, -1.08, 0.020],
            ],
            [8, 4],
            Coat::Iron,
        ));
        parts.extend(carried(
            lantern(Coat::Iron, Some(2.9)),
            [x, 2.92, -1.08],
            id_quat(),
            1.2,
        ));
        // The university's owl in stone on each pier's front.
        parts.extend(carried(
            owl(Coat::Stone, Coat::Gilt),
            [x, 2.02, -0.60],
            quat_y(0.0),
            0.62,
        ));
    }
    parts.extend(pumpkins(&[
        ([2.62, FLOOR, -1.02], 0.21),
        ([2.22, FLOOR, -1.18], 0.14),
    ]));
    parts.extend(fallen(
        &[
            [-0.7, SILL, -0.5],
            [0.9, SILL, 0.4],
            [0.3, FLOOR, -1.2],
            [-1.0, FLOOR, -1.25],
            [1.8, FLOOR, 1.1],
            [-2.6, FLOOR, 1.0],
        ],
        1,
    ));
    let mut gate = on_flags([6.2, 2.9], [0.0, 0.0], 3.5, parts);
    gate.audio = fx::campus_calm();
    gate
}
