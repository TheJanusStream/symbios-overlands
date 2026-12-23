//! Rusted tank - an Industrial-Park secondary structure for the poor end: a
//! tank nobody has filled for thirty years. Its paint has let go in sheets
//! and shows the rust under it, one plate has fallen out and lies in the
//! puddle, its old picture still looks out from the wall, and birches stand
//! round it, one of them on its roof.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, cushion, cut_round, firm, footing, hoop, id_quat, jitter, nest, number, plus, prim,
    quat_mul, quat_x, quat_y, slab, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp3, Generator, GeneratorKind};
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, barrel, collar, ladder, pipe, rod, stencil, valve};
use super::ruin::{birch, tuft};

pub struct RustedTank;

impl CatalogueEntry for RustedTank {
    fn slug(&self) -> &'static str {
        "rusted_tank"
    }
    fn name(&self) -> &'static str {
        "Rusted Tank"
    }
    fn description(&self) -> &'static str {
        "A burst tank orange with rust, its white paint in rags, gold birches around it and one on its roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 5.0,
            min_spawn_dist: 24.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The pad's top; the tank's radius and height.
const TOP: f32 = 0.3;
const WIDE: f32 = 2.3;
const HIGH: f32 = 5.7;

/// A rag of old paint round part of the tank's wall, `[from, to]` round it
/// and up it: strips of the shell a little proud of it, their torn edges
/// running on from one to the next and closing towards the rag's two ends.
fn rag(turn: [f32; 2], up: [f32; 2], coat: Coat) -> Vec<Generator> {
    let steps = (((turn[1] - turn[0]) / 0.17).ceil() as usize).max(2);
    let step = (turn[1] - turn[0]) / steps as f32;
    let (mid, half) = ((up[0] + up[1]) / 2.0, (up[1] - up[0]) / 2.0);
    let salt = (up[0] * 7.0 + turn[0] * 11.0).abs() as usize;
    let edges: Vec<[f32; 2]> = (0..=steps)
        .map(|k| {
            let end = k.min(steps - k) as f32;
            let full = half * [0.45, 0.88, 1.0][(end as usize).min(2)];
            let torn = |salt: usize| 0.32 * half.min(1.0) * jitter(k, salt).abs();
            [mid - full + torn(salt), mid + full - torn(salt + 9)]
        })
        .collect();
    let out = WIDE + 0.028;
    let wide = 2.0 * out * (step / 2.0).tan() + 0.004;
    (0..steps)
        .map(|i| {
            let [[a, d], [b, c]] = [edges[i], edges[i + 1]];
            let (low, high) = (a.min(b), c.max(d));
            let tall = high - low;
            let part = |y: f32| number((y - low) / tall);
            let outline = format!(
                "(0,{}),(1,{}),(1,{}),(0,{})",
                part(a),
                part(b),
                part(c),
                part(d)
            );
            let kind = GeneratorKind::Shape {
                grammar_source: format!(
                    "Lot --> Size({wide:.3}, {tall:.3}, 0.05) Mat(\"Ink\") Polygon({outline}) I(\"Sheet\")"
                ),
                root_rule: "Lot".to_string(),
                footprint: Fp3([wide, 0.0, 0.05]),
                seed: 1,
                materials: HashMap::from([("Ink".to_string(), coat.into())]),
                round_meshes: Vec::new(),
                solid_meshes: vec!["None".to_string()],
            };
            let angle = turn[0] + step * (i as f32 + 0.5);
            let at = [angle.sin() * out, TOP + low, -angle.cos() * out];
            let facing = quat_y(-angle);
            let corner = turned(facing, [-wide / 2.0, 0.0, -0.025]);
            prim(kind, plus(at, corner), facing)
        })
        .collect()
}

fn build_tree() -> Generator {
    let pad = firm(slab([7.0, TOP, 7.0], [0.0, TOP / 2.0, 0.0], Coat::Setts));
    let mut parts = vec![footing(6.9, 6.9, [0.0, 0.0], 5.0)];
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (WIDE + 0.2, 0.0),
            (WIDE + 0.2, 0.16),
            (WIDE, 0.24),
            (WIDE, HIGH),
            (WIDE + 0.07, HIGH + 0.02),
            (WIDE + 0.07, HIGH + 0.14),
            (WIDE * 0.7, HIGH + 0.44),
            (0.4, HIGH + 0.70),
            (0.0, HIGH + 0.70),
        ],
        36,
        [0.0, TOP, 0.0],
        Coat::Rust,
    )));
    for y in [1.6, 3.15, 4.7] {
        parts.push(collar(
            [0.0, TOP + y, 0.0],
            [0.0, 1.0, 0.0],
            [WIDE + 0.05, 0.09],
            Coat::Wood,
        ));
    }
    // Paint: what is left of the white, and of the green band round the foot.
    parts.extend(rag([-0.75, 0.80], [1.75, 4.62], Coat::White));
    parts.extend(rag([1.5, 2.6], [3.25, 5.55], Coat::White));
    parts.extend(rag([2.9, 4.4], [1.75, 3.05], Coat::White));
    parts.extend(rag([-0.4, 0.75], [4.82, 5.5], Coat::Green));
    parts.extend(rag([1.0, 2.3], [0.35, 1.5], Coat::Green));
    parts.extend(rag([3.5, 4.9], [4.82, 5.5], Coat::Green));
    parts.push(stencil(
        Picture::Drop,
        Coat::Blue,
        1.25,
        [0.05, TOP + 3.2, -WIDE - 0.064],
        id_quat(),
    ));

    // The plate that has burst out, its hole, and the plate in the puddle.
    let a: f32 = -1.12;
    let out = WIDE + 0.02;
    let hole = [a.sin() * out, TOP + 1.0, -a.cos() * out];
    parts.push(tipped(
        slab([1.15, 1.35, 0.14], hole, Coat::Dark),
        quat_y(-a),
    ));
    for (w, h, deep, dx, dy) in [
        (1.45, 0.12, 0.24, 0.0, 0.72),
        (1.45, 0.12, 0.24, 0.0, -0.70),
        (0.12, 1.5, 0.22, 0.64, 0.0),
        (0.12, 1.5, 0.22, -0.64, 0.0),
    ] {
        let at = [hole[0] + a.cos() * dx, hole[1] + dy, hole[2] + a.sin() * dx];
        parts.push(tipped(slab([w, h, deep], at, Coat::Wood), quat_y(-a)));
    }
    let fallen = quat_mul(quat_y(0.75), quat_x(FRAC_PI_2 - 0.16));
    parts.push(firm(tipped(
        slab([1.3, 1.5, 0.05], [-2.85, TOP + 0.13, -1.95], Coat::Rust),
        fallen,
    )));
    parts.push(cushion(
        [0.95, 0.012, 0.62],
        [1.0, 1.0],
        [4, 20],
        [-2.35, TOP + 0.004, -2.35],
        Coat::Pane,
    ));

    // The ladder that has come away at its foot, the pipe that ends in air.
    parts.extend(ladder(
        [2.75, TOP, -1.35],
        [1.95, TOP + HIGH + 0.4, -1.32],
        [0.35, 0.0, 0.94],
        Coat::Wood,
    ));
    let y = TOP + 0.62;
    parts.extend(pipe(
        &[[1.4, y, 1.2], [2.95, y, 1.2], [2.95, y, 2.75]],
        0.3,
        0.16,
        Coat::Rust,
    ));
    parts.extend(valve([2.95, y, 2.2], [0.0, 1.0, 0.0], 0.3));
    parts.push(firm(slab(
        [0.4, 0.5, 0.4],
        [2.95, TOP + 0.24, 2.6],
        Coat::Stone,
    )));
    parts.push(hoop(
        [0.62, 0.05],
        [6, 20],
        [2.5, TOP + 0.05, -2.6],
        Coat::Rust,
    ));
    parts.push(firm(barrel([2.65, TOP, -2.55], Coat::Rust)));
    parts.push(rod(
        [-3.1, TOP + 0.05, 1.2],
        [-2.4, TOP + 0.07, 3.0],
        0.06,
        Coat::Yellow,
    ));

    // What has moved in.
    parts.extend(birch([-2.75, TOP - 0.05, 1.75], 5.4, 2));
    parts.extend(birch([2.95, TOP - 0.05, 0.05], 3.6, 11));
    parts.extend(birch([-0.6, TOP + HIGH + 0.45, 0.5], 2.0, 17));
    let grass = [
        [-3.1, TOP, -0.4],
        [-1.5, TOP, -2.95],
        [0.4, TOP, -2.75],
        [1.5, TOP, -2.4],
        [3.1, TOP, 1.75],
        [-1.6, TOP, 2.8],
        [0.9, TOP, 2.9],
        [0.4, TOP + HIGH + 0.52, -0.9],
    ];
    for (i, at) in grass.into_iter().enumerate() {
        parts.push(tuft(at, 0.42 + 0.12 * jitter(i, 6), i));
    }
    nest(pad, bind(parts))
}
