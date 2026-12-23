//! Stone Cross - a Gothic Horror prop. A tall ringed cross on three steps,
//! plaited cords cut up its shaft, a small roof on its head; ivy climbs it, a
//! raven keeps its arm, and candles burn on its steps.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{battered, boss, firm, id_quat, nest, quat_y, worn};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{candle, ivy, raven};
use super::tracery::{P, Tracery, ring};

pub struct StoneCross;

impl CatalogueEntry for StoneCross {
    fn slug(&self) -> &'static str {
        "stone_cross"
    }
    fn name(&self) -> &'static str {
        "Stone Cross"
    }
    fn description(&self) -> &'static str {
        "Tall ringed cross on three mossy steps, plaited cords up its shaft, a raven on its arm and candles below."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::GOTHIC_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The middle of its ring.
const HEAD: f32 = 3.42;

/// Two cords plaited up a face, from `foot` to `top`, `half` to either side.
pub(super) fn plait(t: &mut Tracery, coat: Coat, [foot, top]: [f32; 2], half: f32, w: f32, z: f32) {
    let n = ((top - foot) / (half * 0.72)).round() as usize;
    for e in [-1.0, 1.0] {
        let cord: Vec<P> = (0..=n)
            .map(|i| {
                let u = i as f32 / n as f32;
                let x = e * half * (i as f32 * TAU / 6.0 + 0.5).sin();
                [x, foot + (top - foot) * u]
            })
            .collect();
        t.roll(coat, &cord, w, z - 0.004 * e, false);
    }
}

/// The ringed head round the origin: four arms with hollowed corners, a ring
/// behind them.
pub(super) fn ringed_head(arm: f32, up: f32, coat: Coat, trim: Coat) -> Tracery {
    let mut t = Tracery::new();
    // One corner between two arms, a quarter circle hollowed out of it.
    let half = arm * 0.21;
    let corner: Vec<P> = (0..5)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / 4.0;
            let r = arm * 0.13;
            let c = half + r * 0.72;
            [c - r * a.sin(), c - r * a.cos()]
        })
        .collect();
    let mut outline = Vec::new();
    for (k, long) in [(0, arm), (1, up), (2, arm), (3, arm * 1.15)] {
        let (s, c) = (k as f32 * FRAC_PI_2).sin_cos();
        let mut quarter = vec![[long, -half * 1.12], [long, half * 1.12]];
        quarter.extend(corner.iter().copied());
        outline.extend(
            quarter
                .into_iter()
                .map(|[x, y]| [x * c - y * s, x * s + y * c]),
        );
    }
    t.cut(coat, &outline, [-0.13, 0.13]);
    let (out, inner) = (arm * 0.80, arm * 0.60);
    t.wall(
        coat,
        &ring([0.0; 2], out, 24),
        &[ring([0.0; 2], inner, 20)],
        [-0.075, 0.075],
    );
    let rim: Vec<P> = ring([0.0; 2], out, 24).into_iter().rev().collect();
    t.reveal(coat, &rim, [-0.075, 0.075], true);
    for z in [-0.078, 0.078] {
        t.roll(
            trim,
            &ring([0.0; 2], (out + inner) / 2.0, 20),
            arm * 0.075,
            z,
            true,
        );
    }
    for z in [-0.13, 0.13] {
        t.roll(trim, &ring([0.0; 2], arm * 0.17, 12), arm * 0.055, z, true);
        for (k, long) in [(0, arm), (1, up), (2, arm)] {
            let (s, c) = (k as f32 * FRAC_PI_2).sin_cos();
            let at = [long * 0.74 * c, long * 0.74 * s];
            t.roll(
                trim,
                &super::tracery::foil(at, arm * 0.13, 4, 3, 0.0),
                arm * 0.04,
                z,
                true,
            );
        }
    }
    t
}

fn build_tree() -> Generator {
    let step = |w: f32, h: f32, y: f32, turn: f32, coat: Coat| {
        let mut step = firm(battered([w, h, w], [0.0, y, 0.0], [0.04; 2], 0.06, coat));
        step.transform.rotation = quat_y(turn);
        step
    };
    let base = step(1.62, 0.62, -0.30, 0.0, Coat::Lichened);
    let mut parts = vec![
        step(1.22, 0.32, 0.30, 0.03, Coat::Rubble),
        step(0.86, 0.30, 0.60, -0.02, Coat::Lichened),
        firm(battered(
            [0.56, 0.40, 0.50],
            [0.0, 0.88, 0.0],
            [0.24, 0.22],
            0.04,
            Coat::Carved,
        )),
        firm(battered(
            [0.36, 2.10, 0.238],
            [0.0, 1.20, 0.0],
            [0.16, 0.06],
            0.03,
            Coat::Carved,
        )),
        ringed_head(0.66, 0.62, Coat::Carved, Coat::Trim).at([0.0, HEAD, 0.0]),
    ];
    let mut cords = Tracery::new();
    for (turn, z) in [(0.0, -0.131), (std::f32::consts::PI, -0.131)] {
        let mut face = Tracery::new();
        plait(&mut face, Coat::Trim, [1.34, 2.68], 0.095, 0.036, z);
        cords.add(face, [0.0; 3], quat_y(turn));
    }
    // The small roof on its head.
    cords.block(Coat::Trim, [0.40, 0.07, 0.36], [0.0, HEAD + 0.63, 0.0]);
    cords.spike(
        Coat::Carved,
        [0.36, 0.30, 0.32],
        [0.0, HEAD + 0.655, 0.0],
        id_quat(),
        0.82,
    );
    parts.push(cords.at([0.0; 3]));
    for z in [-0.14, 0.14] {
        parts.push(boss(
            [0.085, 0.085, 0.055],
            [8, 14],
            [0.0, HEAD, z],
            Coat::Trim,
        ));
    }
    parts.push(firm(worn(
        [1.24, 0.24, 0.20],
        0.02,
        [0.0, HEAD, 0.0],
        Coat::Carved,
    )));
    parts.push(
        ivy(
            &[
                &[
                    [-0.30, 0.62],
                    [-0.17, 1.05],
                    [-0.13, 1.7],
                    [0.02, 2.2],
                    [0.10, 2.65],
                ],
                &[[-0.14, 1.5], [0.12, 1.75]],
            ],
            0.10,
            0.08,
            9.0,
        )
        .at([0.0, 0.0, -0.165]),
    );
    parts.extend(raven([-0.52, HEAD + 0.150, 0.0], 0.9, 0.9));
    for (i, (x, z, h)) in [
        (0.30, -0.52, 0.16),
        (0.42, -0.47, 0.10),
        (0.20, -0.46, 0.09),
    ]
    .into_iter()
    .enumerate()
    {
        let lamp = (i == 0).then_some(Lamp::Flame { over: 0.8 });
        parts.extend(candle([x, 0.612, z], h, lamp));
    }
    nest(base, parts)
}
