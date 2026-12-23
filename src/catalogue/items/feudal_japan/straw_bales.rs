//! Straw bales - a poor Feudal-Japan prop (#972). The rice tax of a hamlet:
//! fat bales of plaited straw, roped and stacked, with a last sheaf, a
//! winnowing basket and a sickle leaning by them.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    bind, blade, cut_round, firm, hoop, jitter, limb, nest, plus, quat_mul, quat_y, quat_z, round,
    slab, thrown, tipped, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::roofs::bar;

pub struct StrawBales;

impl CatalogueEntry for StrawBales {
    fn slug(&self) -> &'static str {
        "straw_bales"
    }
    fn name(&self) -> &'static str {
        "Straw Bales"
    }
    fn description(&self) -> &'static str {
        "Rice in fat roped bales of plaited straw, stacked by a sheaf, a basket and a sickle."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::FeudalJapan]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FEUDAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.2,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A bale's radius and half its length.
const R: f32 = 0.27;
const HALF: f32 = 0.42;

/// One bale lying along X, `turn`ed on its own axis: a barrel of straw, a
/// plaited lid at each end, three ropes round it.
fn bale(at: [f32; 3], salt: usize) -> Vec<Generator> {
    let lie = quat_mul(quat_y(0.07 * jitter(salt, 1)), quat_z(FRAC_PI_2));
    let mut outline = vec![(0.0, -HALF)];
    outline.extend([
        (R * 0.72, -HALF),
        (R * 0.86, -HALF + 0.02),
        (R * 0.93, -HALF * 0.80),
        (R * 0.99, -HALF * 0.45),
        (R, 0.0),
        (R * 0.99, HALF * 0.45),
        (R * 0.93, HALF * 0.80),
        (R * 0.86, HALF - 0.02),
        (R * 0.72, HALF),
        (0.0, HALF),
    ]);
    let mut parts = vec![firm(tipped(cut_round(&outline, 14, at, Coat::Straw), lie))];
    for (k, x) in [-0.23, 0.0, 0.23].into_iter().enumerate() {
        let r = R * [0.985, 1.005, 0.982][k];
        parts.push(tipped(
            hoop(
                [r, 0.021],
                [5, 16],
                plus(at, [x, 0.0, 0.0]),
                Coat::OldBamboo,
            ),
            lie,
        ));
    }
    for e in [-1.0, 1.0] {
        for (r, thick) in [(R * 0.60, 0.018), (R * 0.30, 0.020)] {
            let to = plus(
                at,
                [e * (HALF + 0.002), 0.0, -e * 0.07 * jitter(salt, 1) * HALF],
            );
            parts.push(tipped(hoop([r, thick], [4, 14], to, Coat::StrawPlain), lie));
        }
    }
    parts
}

/// A sheaf standing on its cut ends, its ears hanging out over the band.
fn sheaf([x, z]: [f32; 2], high: f32) -> Vec<Generator> {
    let mut parts = vec![
        thrown(
            &[
                (0.0, 0.0),
                (0.20, 0.0),
                (0.13, high * 0.42),
                (0.10, high * 0.58),
                (0.17, high * 0.80),
                (0.12, high * 0.96),
                (0.0, high),
            ],
            12,
            [x, 0.0, z],
            Coat::Straw,
        ),
        hoop(
            [0.112, 0.026],
            [6, 14],
            [x, high * 0.56, z],
            Coat::OldBamboo,
        ),
    ];
    let mut ears = Vec::new();
    for (i, turn) in turns(11) {
        let tall = high * (0.96 + 0.05 * jitter(i, 5));
        let at = |out: f32, y: f32| plus([x, 0.0, z], round(turn + 0.2 * jitter(i, 6), out, y));
        ears.push(bar(
            at(0.11, high * 0.74),
            at(0.20, tall),
            [0.018, 0.018],
            Coat::OldBamboo,
        ));
        ears.push(bar(
            at(0.195, tall),
            at(0.285, tall - 0.11),
            [0.034, 0.034],
            Coat::StrawPlain,
        ));
    }
    parts.extend(bind(ears));
    parts
}

fn build_tree() -> Generator {
    // Two poles and a mat keep the rice off the wet ground.
    let root = firm(slab(
        [1.86, 0.09, 1.02],
        [-0.02, 0.045, 0.12],
        Coat::SilverPlain,
    ));
    let mut parts = Vec::new();
    let mut plain = Vec::new();
    for i in 0..6 {
        let x = -0.80 + 0.31 * i as f32;
        plain.push(slab(
            [0.09, 0.05, 1.12 + 0.03 * (i % 2) as f32],
            [x, 0.10, 0.12],
            Coat::CedarPlain,
        ));
    }
    let floor = 0.125;
    let mut salt = 0;
    let mut row = |parts: &mut Vec<Generator>, y: f32, spots: &[[f32; 2]]| {
        for &[x, z] in spots {
            salt += 1;
            parts.extend(bale([x, y, z], salt));
        }
    };
    let up = R * 1.70;
    row(
        &mut parts,
        floor + R,
        &[[-0.45, -0.18], [-0.43, 0.38], [0.45, -0.17], [0.46, 0.39]],
    );
    row(&mut parts, floor + R + up, &[[-0.42, 0.11], [0.45, 0.10]]);
    parts.extend(sheaf([-0.72, -0.72], 1.05));
    parts.extend(sheaf([-0.34, -0.80], 0.94));
    // The basket the grain is winnowed in, leaning on the stack.
    let mut basket = cut_round(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.31, 0.09),
            (0.29, 0.09),
            (0.225, 0.02),
            (0.0, 0.02),
        ],
        16,
        [0.42, 0.255, -0.50],
        Coat::OldBamboo,
    );
    basket.transform.rotation = crate::catalogue::items::util::quat_x(-1.18);
    parts.push(basket);
    for k in 0..5 {
        let x = 0.42 + 0.10 * (k as f32 - 2.0);
        let long = 0.21 - 0.03 * (k as f32 - 2.0).abs();
        plain.push(bar(
            [x, 0.255 - long * 0.92, -0.518 - long * 0.36],
            [x, 0.255 + long * 0.92, -0.518 + long * 0.36],
            [0.02, 0.012],
            Coat::CypressEdge,
        ));
    }
    // A sickle hooked over a bale's rope.
    plain.push(bar(
        [0.86, 0.13, -0.435],
        [0.82, 0.62, -0.365],
        [0.035, 0.035],
        Coat::SilverPlain,
    ));
    let mut steel = blade(
        FRAC_PI_2 + TAU / 2.0,
        &[
            [0.0, 0.0, 0.020],
            [0.10, 0.10, 0.024],
            [0.24, 0.10, 0.018],
            [0.32, 0.02, 0.003],
        ],
        0.35,
        [6, 3],
        Coat::Iron.into(),
    );
    steel.transform.translation = Fp3([0.82, 0.61, -0.365]);
    parts.push(steel);
    // Straw that fell.
    for i in 0..9 {
        let x = 0.95 * jitter(i, 21);
        let z = -0.72 + 0.22 * jitter(i, 22);
        let turn = 3.0 * jitter(i, 23);
        let (s, c) = turn.sin_cos();
        plain.push(bar(
            [x - 0.10 * c, 0.014, z - 0.10 * s],
            [x + 0.10 * c, 0.022, z + 0.10 * s],
            [0.016, 0.012],
            Coat::StrawPlain,
        ));
    }
    parts.push(limb(
        &[[0.92, 0.10, 0.55, 0.05], [0.90, 0.62, 0.52, 0.035]],
        [6, 2],
        Coat::SilverPlain,
    ));
    parts.extend(bind(plain));
    nest(root, parts)
}
