//! Owner Market Cross - a family monument for Medieval worlds (#1796).
//!
//! The cross a market town raises where its roads meet: three eight-sided
//! steps, a painted shaft, and on it a gabled shrine in blue and gold whose
//! niche holds the room owner's portrait. Four little spires stand round a
//! fifth, which bears a gilded cross, and a lantern hangs by the niche.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::PI;

use crate::catalogue::items::medieval::carpentry::{bracket, lantern};
use crate::catalogue::items::medieval::coats::{Coat, slates};
use crate::catalogue::items::medieval::heraldry::{Charge, shield};
use crate::catalogue::items::medieval::stonework::{gilded_point, pointed, spire};
use crate::catalogue::items::util::{
    carried, cuboid_tapered_xz, cut_round, drum, firm, footing, helix, id_quat, nest, pfp_panel,
    plus, prim, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

/// The owner's picture, and the shrine's face behind it.
const PANEL: f32 = 1.40;
const PANEL_AT: [f32; 3] = [0.0, 3.42, -0.36];
/// The shrine: half its width and depth, its floor and its plate.
const HALF: [f32; 2] = [0.98, 0.42];
const FOOT: f32 = 2.42;
const PLATE: f32 = 4.42;
const CLEARANCE: f32 = 2.8;

pub struct MarketCrossMonument;

impl CatalogueEntry for MarketCrossMonument {
    fn slug(&self) -> &'static str {
        "market_cross_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Market Cross"
    }
    fn description(&self) -> &'static str {
        "A town's market cross: the owner's portrait in a gabled shrine of blue and gold on a painted shaft."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // Empty: a family monument joins its themes' pools through the kindred
    // tables, never as a theme's own.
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
    let step = |r: f32, y: f32| firm(drum(r, 0.30, 8, [0.0, y, 0.0], Coat::Dressing));
    let mut parts = vec![
        footing(3.5, 3.5, [0.0, 0.0], CLEARANCE),
        step(1.40, 0.42),
        step(1.04, 0.70),
    ];
    // The socket, the shaft wound with gold, and the capital that opens
    // under the shrine.
    parts.push(firm(cut_round(
        &[
            (0.62, 0.0),
            (0.62, 0.16),
            (0.42, 0.30),
            (0.30, 0.36),
            (0.30, 0.42),
            (0.0, 0.42),
        ],
        8,
        [0.0, 0.83, 0.0],
        Coat::Dressing,
    )));
    parts.push(firm(drum(
        0.245,
        1.05,
        12,
        [0.0, 1.70, 0.0],
        Coat::Vermilion,
    )));
    parts.push(prim(
        helix(0.245, 0.030, 0.40, 2.1, 20, Coat::Gold.into()),
        [0.0, 1.66, 0.0],
        id_quat(),
    ));
    parts.push(firm(cut_round(
        &[
            (0.30, 0.0),
            (0.33, 0.05),
            (0.27, 0.10),
            (0.36, 0.22),
            (0.62, 0.34),
            (0.66, 0.42),
            (0.0, 0.42),
        ],
        8,
        [0.0, 1.98, 0.0],
        Coat::Dressing,
    )));

    // The shrine: a blue back between four stone piers, a floor and a head.
    let [x, z] = HALF;
    let tall = PLATE - FOOT;
    let mid = (PLATE + FOOT) / 2.0;
    parts.push(firm(slab(
        [2.0 * x + 0.34, 0.16, 2.0 * z + 0.34],
        [0.0, FOOT - 0.04, 0.0],
        Coat::Dressing,
    )));
    parts.push(firm(slab(
        [2.0 * x - 0.1, tall, 0.46],
        [0.0, mid, 0.0],
        Coat::Lapis,
    )));
    parts.push(firm(slab(
        [2.0 * x + 0.30, 0.18, 2.0 * z + 0.30],
        [0.0, PLATE + 0.02, 0.0],
        Coat::Dressing,
    )));
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let at = [e * x, FOOT + 0.02, f * z];
            parts.push(firm(slab(
                [0.23, tall, 0.23],
                plus(at, [0.0, tall / 2.0, 0.0]),
                Coat::Dressing,
            )));
            parts.push(slab(
                [0.30, 0.12, 0.30],
                plus(at, [0.0, 0.10, 0.0]),
                Coat::Vermilion,
            ));
            parts.push(slab(
                [0.30, 0.12, 0.30],
                plus(at, [0.0, tall - 0.18, 0.0]),
                Coat::Gold,
            ));
            // A pinnacle on each pier.
            let head = [e * (x + 0.02), PLATE + 0.10, f * (z + 0.02)];
            parts.push(slab(
                [0.22, 0.52, 0.22],
                plus(head, [0.0, 0.25, 0.0]),
                Coat::Dressing,
            ));
            parts.push(cut_round(
                &[(0.21, 0.0), (0.19, 0.04), (0.02, 0.62), (0.0, 0.62)],
                8,
                plus(head, [0.0, 0.50, 0.0]),
                slates(0.21),
            ));
            parts.push(gilded_point(plus(head, [0.0, 1.06, 0.0]), 0.34));
        }
    }
    // Before: the portrait in a gilded frame. Behind: the town's arms.
    let [px, py, pz] = PANEL_AT;
    parts.push(slab(
        [PANEL + 0.24, PANEL + 0.24, 0.14],
        [px, py, pz + 0.10],
        Coat::Gold,
    ));
    parts.push(slab(
        [PANEL + 0.08, PANEL + 0.08, 0.10],
        [px, py, pz + 0.055],
        Coat::Vermilion,
    ));
    parts.push(pfp_panel(did, PANEL, PANEL_AT));
    let mut back = shield(
        [0.0, mid + 0.02, -0.24],
        1.35,
        Coat::Vermilion,
        (Charge::Lion, Coat::Gold),
    );
    // A gable to each face, a pointed panel of blue with a star in it.
    let mut face = vec![prim(
        cuboid_tapered_xz(
            [2.0 * x + 0.12, 1.30, 0.20],
            [0.98, 0.0],
            Coat::Dressing.into(),
        ),
        [0.0, PLATE + 0.74, -z + 0.02],
        id_quat(),
    )];
    face.extend(pointed(
        [0.62, 0.72],
        0.10,
        [0.0, PLATE + 0.18, -z - 0.05],
        Coat::Lapis,
    ));
    face.extend(carried(
        Charge::Star.of(Coat::Gold),
        [0.0, PLATE + 0.45, -z - 0.11],
        id_quat(),
        0.42,
    ));
    face.push(gilded_point([0.0, PLATE + 1.32, -z + 0.02], 0.36));
    back.extend(face.clone());
    parts.extend(face);
    parts.extend(carried(back, [0.0; 3], quat_y(PI), 1.0));
    // The middle spire and its cross.
    parts.push(firm(drum(
        0.40,
        1.15,
        8,
        [0.0, PLATE + 0.62, 0.0],
        Coat::Dressing,
    )));
    parts.extend(spire([0.0, PLATE + 1.12, 0.0], 0.45, 1.75, 8));
    let top = [0.0, PLATE + 3.20, 0.0];
    parts.push(slab([0.065, 0.62, 0.065], top, Coat::Gold));
    parts.push(slab(
        [0.38, 0.065, 0.055],
        plus(top, [0.0, 0.08, 0.0]),
        Coat::Gold,
    ));

    let arm = [x + 0.10, 4.05, -z];
    let tip = plus(arm, [0.44, 0.0, 0.0]);
    parts.extend(bracket(arm, tip));
    parts.extend(lantern(plus(tip, [-0.04, 0.0, 0.0]), 0.12, 3.2));

    nest(step(1.75, 0.15), parts)
}
