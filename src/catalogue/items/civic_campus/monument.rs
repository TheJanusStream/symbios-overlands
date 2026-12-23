//! The owner's monument of the university town (#972): a small temple with
//! the owner's portrait in it.
//!
//! `civic_monument.cga` builds it: two steps, a brick wall between white
//! columns, a blue pediment with the open book under a copper roof, and a
//! garden door at its back. The portrait hangs in a gilt frame on a dark
//! slab; before it a lamp of learning burns on either side, and on the roof
//! an owl looks after it.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use crate::catalogue::items::util::{carried, firm, id_quat, pfp_panel, quat_x, quat_y, slab};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::emblems::{fallen, oil_lamp, open_book, owl};
use super::halls::{FLOOR, on_flags, raised};
use super::street_college::college_rules;

pub struct CivicCampusMonument;

impl CatalogueEntry for CivicCampusMonument {
    fn slug(&self) -> &'static str {
        "civic_campus_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Dedication"
    }
    fn description(&self) -> &'static str {
        "Small brick temple with white columns, the owner's portrait in a gilt frame between two burning lamps."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::CivicCampus]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.0,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The temple's lot (m).
const LOT: [f32; 2] = [5.0, 2.4];

const RULES: &str = college_rules!(
    "street_signs.cga",
    "street_book.cga",
    "hall_turned.cga",
    "civic_monument.cga"
);

/// The portrait's side and the height of its middle (m).
const PANEL: f32 = 1.8;
const PANEL_Y: f32 = 2.56;

/// The portrait on its dark slab in a gilt frame; the wall's face stands at
/// z = -0.30.
fn portrait(did: &str) -> Vec<Generator> {
    let mut parts = vec![
        firm(slab(
            [PANEL + 0.30, PANEL + 0.30, 0.10],
            [0.0, PANEL_Y, -0.33],
            Coat::Blue,
        )),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, -0.395]),
    ];
    let out = PANEL / 2.0 + 0.10;
    for e in [-1.0_f32, 1.0] {
        parts.push(firm(slab(
            [0.15, 2.0 * out + 0.19, 0.17],
            [e * out, PANEL_Y, -0.35],
            Coat::Gilt,
        )));
        parts.push(firm(slab(
            [2.0 * out - 0.10, 0.15, 0.15],
            [0.0, PANEL_Y + e * out, -0.35],
            Coat::Gilt,
        )));
    }
    parts
}

fn build_tree(did: &str) -> Generator {
    let mut parts = vec![raised(RULES, LOT, 6)];
    parts.extend(portrait(did));
    for e in [-1.0_f32, 1.0] {
        parts.extend(carried(
            oil_lamp(1.3),
            [e * 2.14, 1.19, -0.92],
            quat_y(if e > 0.0 { std::f32::consts::PI } else { 0.0 }),
            0.62,
        ));
    }
    // The owl on the ridge, and a book left open on the step below.
    parts.extend(carried(
        owl(Coat::Gilt, Coat::Stone),
        [0.0, 6.10, -0.45],
        id_quat(),
        0.80,
    ));
    parts.extend(carried(
        open_book(Coat::Wine, true),
        [-0.72, 0.62, -0.72],
        crate::catalogue::items::util::quat_mul(quat_y(-0.2), quat_x(-0.42)),
        0.52,
    ));
    parts.extend(fallen(
        &[
            [0.5, 0.52, -0.8],
            [1.1, 0.28, -1.15],
            [-1.3, 0.28, -1.1],
            [0.1, FLOOR, -1.5],
            [-2.2, FLOOR, -1.55],
            [2.7, FLOOR, 0.9],
        ],
        10,
    ));
    on_flags([5.6, 3.3], [0.0, -0.1], 3.0, parts)
}
