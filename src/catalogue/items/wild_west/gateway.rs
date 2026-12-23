//! Frontier Gate - the way onto somebody's land, and like all of this town
//! it is front: two hewn posts on field stone carry a beam, and the beam
//! carries a painted false front of its own, a sunburst over a turquoise
//! board with gilt horseshoes, the same to whoever leaves. A longhorn looks
//! down from the beam, a coal-oil lantern hangs before either post, and what
//! grows here has crept up to the stones.
//!
//! The functional element is the single [`GeneratorKind::Gateway`] zone
//! child - walking into the opening between the posts opens the destination
//! picker. Its edges lie bedded in the posts, the beam and the threshold.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, bind, boss, carried, firm, footing, id_quat, prim, quat_x, quat_y, slab,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, TURQUOISE};
use super::desert::{agave, barrel_cactus, longhorn, prickly_pear, tuft};
use super::fx;
use super::joinery::{Wheel, arm, fretwork, lantern, rod};
use super::signs::{Picture, cutout, star, sunburst};

pub struct WildWestGateway;

impl CatalogueEntry for WildWestGateway {
    fn slug(&self) -> &'static str {
        "wild_west_gateway"
    }
    fn name(&self) -> &'static str {
        "Frontier Gate"
    }
    fn description(&self) -> &'static str {
        "Ranch gate: hewn posts and a longhorn under a painted sunburst front, lanterns, a wheel, cactus at its feet."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Gateway
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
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

/// The posts' middle on X, and the beam's lower face.
const POST: f32 = 1.70;
const BEAM: f32 = 4.56;
/// The threshold's top.
const SOLE: f32 = 0.3;

/// The false front over the beam, drawn for one side: a board with a sawn
/// edge, gilt horseshoes, and the half sun over it.
fn crown() -> Vec<Generator> {
    let foot = BEAM + 0.46;
    let mut parts = vec![
        slab([3.10, 0.07, 0.10], [0.0, foot + 0.10, -0.12], Coat::Cream),
        slab([3.10, 0.07, 0.10], [0.0, foot + 0.68, -0.12], Coat::Cream),
    ];
    for e in [-1.0, 1.0] {
        parts.extend(Picture::Horseshoe.of(
            [0.40, 0.40],
            [e * 0.98, foot + 0.18, -0.105],
            Coat::Gilt,
        ));
        parts.push(cutout(
            &star(0.13),
            [e * 0.50, foot + 0.38, -0.105],
            Coat::Mustard,
        ));
        parts.push(cutout(
            &star(0.13),
            [e * 1.40, foot + 0.38, -0.105],
            Coat::Mustard,
        ));
    }
    parts.extend(sunburst(
        0.98,
        11,
        [0.0, foot + 0.80, -0.045],
        [Coat::Mustard, Coat::Oxblood],
    ));
    parts
}

/// One post with what is fixed to it, drawn at the origin.
fn post(side: f32) -> Vec<Generator> {
    let top = BEAM + 0.50;
    let mut parts = vec![
        firm(slab(
            [0.92, 0.66, 1.02],
            [0.0, SOLE + 0.31, 0.0],
            Coat::FieldStone,
        )),
        firm(slab(
            [0.50, top - SOLE, 0.50],
            [0.0, (top + SOLE) / 2.0, 0.0],
            Coat::OldUpright(0.25),
        )),
    ];
    let mut small = vec![slab(
        [1.02, 0.10, 1.12],
        [0.0, SOLE + 0.69, 0.0],
        Coat::PaleRock,
    )];
    // Straps of iron and bands of paint round the timber.
    for (y, tall, wide, coat) in [
        (1.22, 0.16, 0.545, Coat::Oxblood),
        (1.40, 0.07, 0.56, Coat::Cream),
        (3.98, 0.07, 0.56, Coat::Cream),
        (4.16, 0.16, 0.545, Coat::Oxblood),
        (2.60, 0.07, 0.535, Coat::Iron),
    ] {
        small.push(slab([wide, tall, wide], [0.0, y, 0.0], coat));
    }
    small.push(slab(
        [0.66, 0.12, 0.66],
        [0.0, top + 0.05, 0.0],
        Coat::Oxblood,
    ));
    small.push(rod(
        [0.0, top + 0.10, 0.0],
        [0.0, top + 0.30, 0.0],
        [0.20, 0.07],
        Coat::Cream,
    ));
    parts.push(boss([0.13; 3], [8, 14], [0.0, top + 0.40, 0.0], Coat::Gilt));
    // A sawn bracket outward, under the beam's end.
    for z in [-0.12, 0.12] {
        small.push(fretwork(
            [side * 0.25, BEAM, z],
            [0.62, 0.70],
            side,
            Coat::Cream,
        ));
    }
    // The lantern hangs before the post.
    let tip = [0.0, 3.55, -0.92];
    small.extend(arm([0.0, 3.55, -0.24], tip));
    small.extend(lantern(tip, 0.10, Some(2.7)));
    // A length of the fence that starts here.
    let end = side * 0.86;
    small.push(slab(
        [0.17, 1.42, 0.17],
        [end, SOLE + 0.69, 0.0],
        Coat::Silver,
    ));
    small.push(slab(
        [0.23, 0.07, 0.23],
        [end, SOLE + 1.42, 0.0],
        Coat::Oxblood,
    ));
    for y in [0.86, 1.35] {
        small.push(slab([0.86, 0.15, 0.07], [side * 0.56, y, -0.03], Coat::Raw));
    }
    parts.extend(small);
    parts
}

fn build_tree() -> Generator {
    let mut root = firm(slab(
        [5.4, SOLE, 3.0],
        [0.0, SOLE / 2.0, 0.0],
        Coat::Boards(0.30),
    ));
    attach(&mut root, footing(5.3, 2.9, [0.0, 0.0], 3.5));
    let mut small = Vec::new();
    for side in [-1.0, 1.0] {
        small.extend(carried(post(side), [side * POST, 0.0, 0.0], id_quat(), 1.0));
    }
    small.push(firm(slab(
        [4.90, 0.46, 0.60],
        [0.0, BEAM + 0.23, 0.0],
        Coat::OldBoards(0.23),
    )));
    small.push(firm(slab(
        [3.00, 0.84, 0.18],
        [0.0, BEAM + 0.86, 0.0],
        Coat::Siding(TURQUOISE),
    )));
    for e in [-1.0, 1.0] {
        small.push(rod(
            [e * 2.45, BEAM + 0.23, 0.0],
            [e * 2.49, BEAM + 0.23, 0.0],
            [0.17; 2],
            Coat::Straw,
        ));
    }
    let crown = bind(crown());
    for turn in [0.0, PI] {
        small.extend(carried(crown.clone(), [0.0; 3], quat_y(turn), 1.0));
    }
    small.extend(carried(
        longhorn(1.35),
        [0.0, BEAM + 0.34, -0.36],
        id_quat(),
        1.0,
    ));
    // A wheel against the fence, seen from the road.
    let wheel = Wheel {
        radius: 0.52,
        spokes: 10,
        dish: 0.04,
        wood: Coat::Oxblood,
        hub: Coat::Mustard,
    };
    small.extend(carried(
        wheel.of(),
        [2.24, SOLE + 0.50, -0.30],
        quat_x(0.16),
        1.0,
    ));
    small.extend(carried(
        barrel_cactus(0.21),
        [-1.02 - POST + 0.28, SOLE, -0.74],
        id_quat(),
        1.0,
    ));
    small.extend(carried(
        prickly_pear(0.72, Coat::Pink),
        [-2.36, SOLE, 0.72],
        quat_y(0.6),
        1.0,
    ));
    small.extend(carried(
        vec![agave(0.42)],
        [2.30, SOLE, 0.92],
        id_quat(),
        1.0,
    ));
    for (x, z, salt) in [
        (-2.45, -1.15, 3),
        (1.50, -1.22, 5),
        (2.52, -1.0, 9),
        (-1.30, 1.22, 7),
    ] {
        small.extend(carried(
            tuft(0.26, salt),
            [x, SOLE, z],
            quat_y(salt as f32),
            1.0,
        ));
    }
    // A ring in either post to tie a horse to.
    for side in [-1.0, 1.0] {
        let x = side * POST;
        small.push(rod(
            [x, 1.95, -0.25],
            [x, 1.95, -0.34],
            [0.045; 2],
            Coat::Iron,
        ));
    }
    for part in bind(small) {
        attach(&mut root, part);
    }
    // The walk-in zone between the posts, its edges bedded in jamb, beam and
    // threshold so that none of them shows (#1006); `gateway_fit` measures it.
    let zone = GeneratorKind::Gateway {
        size: Fp3([2.98, 4.44, 0.50]),
    };
    attach(&mut root, prim(zone, [0.0, 2.42, 0.0], id_quat()));
    root.audio = fx::prairie_wind();
    root
}
