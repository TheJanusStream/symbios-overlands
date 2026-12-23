//! Hitching post - a Wild West prop. A rail worn smooth by reins between
//! two painted posts, each under a cast horse's head that holds a ring in
//! its teeth; a blanket airs on it, and behind it stands a trough.
//!
//! It stands by the hundred along the ways of a town, so it is slim and of
//! few parts, and looks well from either side.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, carried, drum, firm, hoop, id_quat, nest, plus, quat_x, quat_z, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, Lining, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::desert::tuft;
use super::joinery::{pail, rod, rods};

pub struct HitchingPost;

impl CatalogueEntry for HitchingPost {
    fn slug(&self) -> &'static str {
        "hitching_post"
    }
    fn name(&self) -> &'static str {
        "Hitching Post"
    }
    fn description(&self) -> &'static str {
        "Hitching rail with rings between two painted posts under cast horse heads, a trough behind it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn lines_paths(&self) -> Option<Lining> {
        // Its rail runs along X, beside the path.
        Some(Lining::Post {
            stride: 20.0,
            face: 0.0,
        })
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::WildWest]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FRONTIER_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far the posts stand from the middle, and the rail's height.
const OUT: f32 = 1.1;
const RAIL: f32 = 0.93;

/// A post's square shaft: the one part of it a visitor walks into.
fn shaft(x: f32) -> Generator {
    firm(slab([0.15, 1.06, 0.15], [x, 0.53, 0.0], Coat::Turquoise))
}

/// What a post wears: a foot, its rings, and the horse's head.
fn head() -> Vec<Generator> {
    let iron = Coat::Iron;
    let mut parts = vec![
        slab([0.21, 0.16, 0.21], [0.0, 0.084, 0.0], Coat::Oxblood),
        slab([0.18, 0.05, 0.18], [0.0, 0.62, 0.0], Coat::Mustard),
        slab([0.22, 0.05, 0.22], [0.0, 1.06, 0.0], Coat::Mustard),
        drum(0.075, 0.05, 14, [0.0, 1.10, 0.0], iron),
        rod([0.0, 1.30, -0.10], [0.0, 1.18, -0.20], [0.050, 0.036], iron),
    ];
    parts.extend(rods(
        &[
            [0.0, 1.10, 0.020, 0.068],
            [0.0, 1.22, 0.010, 0.056],
            [0.0, 1.31, -0.050, 0.050],
            [0.0, 1.30, -0.105, 0.050],
        ],
        iron,
    ));
    for e in [-1.0, 1.0] {
        let ear = [e * 0.026, 1.34, -0.035];
        parts.push(rod(ear, plus(ear, [0.0, 0.07, 0.01]), [0.017, 0.010], iron));
    }
    // Bridle and mane.
    parts.push(rod(
        [0.0, 1.235, -0.158],
        [0.0, 1.220, -0.170],
        [0.046; 2],
        Coat::Gilt,
    ));
    parts.extend(rods(
        &[
            [0.0, 1.36, -0.03, 0.016],
            [0.0, 1.30, 0.045, 0.020],
            [0.0, 1.17, 0.075, 0.018],
        ],
        Coat::Gilt,
    ));
    bind(parts)
}

/// A striped blanket over the rail, its middle at `x`.
fn blanket(x: f32) -> Vec<Generator> {
    let stripes = [
        (0.0, 0.52, Coat::Oxblood),
        (0.14, 0.08, Coat::Cream),
        (-0.14, 0.08, Coat::Cream),
        (0.0, 0.10, Coat::Turquoise),
    ];
    let mut parts = Vec::new();
    for (i, (at, wide, coat)) in stripes.into_iter().enumerate() {
        let more = 0.004 * i.min(1) as f32;
        parts.push(tipped(
            drum(0.072 + more, wide, 14, [x + at, RAIL, 0.0], coat),
            quat_z(FRAC_PI_2),
        ));
        for (z, long) in [(-0.066, 0.40), (0.066, 0.32)] {
            // The stripes end a little before the blanket does.
            let long = long - 0.01 * i.min(1) as f32;
            parts.push(slab(
                [wide, long, 0.012 + 2.0 * more],
                [x + at, RAIL - long / 2.0, z],
                coat,
            ));
        }
    }
    for i in 0..9 {
        let at = x - 0.24 + 0.06 * i as f32;
        parts.push(slab(
            [0.012, 0.05, 0.012],
            [at, RAIL - 0.42, -0.066],
            Coat::Cream,
        ));
    }
    parts
}

/// The trough behind the rail, brimful.
fn trough() -> Vec<Generator> {
    let z = 0.78;
    let mut parts = vec![firm(slab(
        [1.42, 0.34, 0.40],
        [0.0, 0.25, z],
        Coat::OldBoards(0.12),
    ))];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [1.54, 0.14, 0.05],
            [0.0, 0.42, z + e * 0.215],
            Coat::Silver,
        ));
        parts.push(slab([0.05, 0.13, 0.42], [e * 0.735, 0.42, z], Coat::Silver));
        parts.push(slab([0.12, 0.10, 0.56], [e * 0.52, 0.05, z], Coat::Raw));
        parts.push(slab([0.05, 0.36, 0.452], [e * 0.45, 0.25, z], Coat::Iron));
    }
    parts.push(slab([1.42, 0.02, 0.38], [0.0, 0.445, z], Coat::Water));
    parts.extend(carried(
        pail(0.13, Coat::Zinc, Coat::Water),
        [-0.98, 0.0, 0.70],
        id_quat(),
        1.0,
    ));
    parts
}

fn build_tree() -> Generator {
    let mut parts = vec![shaft(OUT)];
    for e in [-1.0, 1.0] {
        parts.extend(carried(head(), [e * OUT, 0.0, 0.0], id_quat(), 1.0));
        parts.push(tipped(
            hoop([0.052, 0.010], [6, 14], [e * OUT, 1.14, -0.21], Coat::Gilt),
            quat_x(1.35),
        ));
    }
    parts.push(firm(tipped(
        drum(0.052, 2.0 * OUT, 12, [0.0, RAIL, 0.0], Coat::Walnut),
        quat_z(FRAC_PI_2),
    )));
    for x in [-0.62, -0.05] {
        parts.push(drum(0.062, 0.03, 12, [x, RAIL, 0.0], Coat::Iron));
        let last = parts.len() - 1;
        parts[last].transform.rotation = quat_z(FRAC_PI_2);
        parts.push(tipped(
            hoop(
                [0.055, 0.010],
                [6, 14],
                [x, RAIL - 0.105, -0.01],
                Coat::Iron,
            ),
            quat_x(FRAC_PI_2),
        ));
    }
    parts.extend(blanket(0.48));
    parts.extend(trough());
    parts.extend(carried(tuft(0.24, 3), [0.95, 0.0, 0.62], id_quat(), 1.0));
    nest(shaft(-OUT), bind(parts))
}
