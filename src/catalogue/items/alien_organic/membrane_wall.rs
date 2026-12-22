//! Membrane wall - an Alien-Organic secondary. Four ribs of ivory hook up
//! out of a sill of creep, and between them hangs the web of a wing: thin
//! skin with the light behind it, veins that fan out from its foot, and a
//! tendon along the top that sags from rib to rib.
//!
//! A bay's skin is laid in bands from rib to rib ([`web`]): each is a flat
//! spine stretched upright, and follows the sag of the tendon above it.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, footing, id_quat, nest, prim, prim_scaled, solid, spine,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::pds::generator::UvMapping;
use crate::seeded_defaults::ThemeArchetype;

use super::growth::{
    bead, creep, faint_lamp, firm, flesh, ivory, lamp, lump, pad, petal, sail, vine,
};

/// The ribs: where each stands along the wall, and its height.
const RIBS: [[f32; 2]; 4] = [[-3.15, 4.0], [-1.05, 4.75], [1.05, 4.6], [3.15, 3.9]];

/// Where a rib `height` tall runs, `t` of the way up: its height there, and
/// how far it bows back (`+Z`) before it hooks over to the front.
fn bow(height: f32, t: f32) -> [f32; 2] {
    let z = 0.20 * (t * 2.6).sin() - 0.52 * t.powi(3) - 0.04;
    [height * t, z]
}

/// A point of the web in the bay after rib `bay`: `along` it from rib to
/// rib, `up` from its foot to the tendon it hangs from.
fn web(bay: usize, along: f32, up: f32) -> [f32; 3] {
    const FOOT: f32 = 0.05;
    const HEAD: f32 = 0.80;
    let [x, h] = [0, 1].map(|k| RIBS[bay][k] + (RIBS[bay + 1][k] - RIBS[bay][k]) * along);
    let sag = 1.0 - 0.30 * (PI * along).sin().max(0.0).powf(0.8);
    let [y, z] = bow(h, FOOT + (HEAD * sag - FOOT) * up);
    [x, y, z]
}

pub struct MembraneWall;

impl CatalogueEntry for MembraneWall {
    fn slug(&self) -> &'static str {
        "membrane_wall"
    }
    fn name(&self) -> &'static str {
        "Membrane Wall"
    }
    fn description(&self) -> &'static str {
        "Web of thin lit skin hung between hooked ivory ribs, veins of light fanning through it."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AlienOrganic]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ORGANIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// One rib with its knuckles of flesh and a lamp at its foot.
fn rib([x, height]: [f32; 2]) -> Vec<Generator> {
    let stations = [
        (0.0, 0.25),
        (0.14, 0.21),
        (0.3, 0.18),
        (0.46, 0.155),
        (0.62, 0.13),
        (0.78, 0.10),
        (0.90, 0.066),
        (1.0, 0.0),
    ]
    .map(|(t, thick)| {
        let [y, z] = bow(height, t);
        [x, if t == 0.0 { y - 0.05 } else { y }, z, thick]
    });
    let mut parts = vec![firm(vine(&stations, [10, 4], ivory()))];
    for t in [0.08, 0.30, 0.50] {
        let [y, z] = bow(height, t);
        let r = 0.30 - 0.16 * t;
        parts.push(lump([x, y, z], [r, 0.13, r], [8, 14], flesh()));
    }
    let [y, z] = bow(height, 0.16);
    parts.push(bead([x, y + 0.1, z - 0.30], 0.13, lamp()));
    parts
}

/// The web of one bay: its skin, its tendon and its veins.
fn bay(bay: usize) -> Vec<Generator> {
    const BANDS: usize = 6;
    /// How far a band's thin section is stretched upright.
    const STRETCH: f32 = 24.0;
    let mut parts = Vec::new();
    let across = |up: f32| (0..9).map(move |i| web(bay, i as f32 / 8.0, up));
    for band in 0..BANDS {
        let stations: Vec<([f32; 3], f32)> = across((band as f32 + 0.5) / BANDS as f32)
            .enumerate()
            .map(|(i, [x, y, z])| {
                let along = i as f32 / 8.0;
                let tall = web(bay, along, 1.0)[1] - web(bay, along, 0.0)[1];
                // Wide enough to lap over its neighbours.
                let half = tall / BANDS as f32 * 0.80;
                ([x, y / STRETCH, z], half / STRETCH)
            })
            .collect();
        let mut kind = spine(&stations, 8, 3, sail());
        if let Some(common) = kind.common_mut() {
            common.uv_mapping = Some(UvMapping::PlanarZ);
        }
        parts.push(prim_scaled(kind, [0.0; 3], id_quat(), [1.0, STRETCH, 1.0]));
    }
    for (up, thick, sides, skin) in [
        (1.0, 0.062, 7, petal()),
        (0.36, 0.046, 6, faint_lamp()),
        (0.68, 0.046, 6, faint_lamp()),
    ] {
        let line: Vec<[f32; 4]> = across(up).map(|[x, y, z]| [x, y, z, thick]).collect();
        parts.push(vine(&line, [sides, 3], skin));
    }
    for along in [0.16, 0.33, 0.5, 0.67, 0.84] {
        let vein: Vec<[f32; 4]> = (0..5)
            .map(|j| {
                let up = j as f32 / 4.0;
                let spread = 0.25 + 0.75 * up;
                let [x, y, z] = web(bay, 0.5 + (along - 0.5) * spread, 0.99 * up);
                [x, y, z, 0.064 - 0.004 * j as f32]
            })
            .collect();
        parts.push(vine(&vein, [6, 3], faint_lamp()));
    }
    parts
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    // Roots, by turns to the back and to the front.
    for i in 0..14 {
        let x = -3.3 + 0.51 * i as f32;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let far = 1.18 + 0.12 * (i % 3) as f32;
        let stations = [
            [x, 0.16, side * 0.22, 0.14],
            [x + 0.10 * side, 0.12, side * 0.62, 0.10],
            [x - 0.12, 0.03, side * 0.98, 0.06],
            [x + 0.06, -0.02, side * far, 0.02],
        ];
        let skin = if i % 3 == 0 { flesh() } else { creep() };
        parts.push(vine(&stations, [7, 4], skin));
    }
    parts.extend(RIBS.into_iter().flat_map(rib));
    parts.extend((0..RIBS.len() - 1).flat_map(bay));
    let sill = prim(
        solid(pad([3.55, 0.34, 0.62], [1.0, 1.0], [10, 30], creep())),
        [0.0, 0.05, 0.0],
        id_quat(),
    );
    let mut wall = nest(sill, parts);
    // Buried footing under the sill, so a wall on a slope shows plinth, not
    // daylight, under its downhill edge.
    attach(&mut wall, footing(6.6, 0.7, [0.0, 0.0], 5.0));
    wall
}
