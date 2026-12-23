//! Owner Figurehead - a family monument for seafaring worlds (#1796):
//! Nordic, Pirate and Coastal-Resort.
//!
//! A ship's figurehead saved from a broken hull and stood up on the quay: out
//! of a carved stem with gilt scrolls leans a painted lady, her hair blown
//! back, and holds before her a round, gilt-rimmed board whose face is the
//! room owner's portrait. A ship's lantern hangs off a bracket behind her
//! shoulder.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::nordic::carving::{Carving, curl};
use crate::catalogue::items::nordic::coats::Coat;
use crate::catalogue::items::pirate::{IRON_BLACK, iron, lantern};
use crate::catalogue::items::util::{
    attach, blob_ellipsoid, blob_group, boss, cushion, cylinder_tapered, disc, finish, firm,
    footing, hoop, id_quat, limb, nest, pfp_panel, prim, quat_x, quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded_defaults::ThemeArchetype;

/// The portrait's side, its middle's height, the board behind it and that
/// board's face.
const PANEL: f32 = 1.45;
const PANEL_Y: f32 = 2.30;
const BOARD: f32 = 1.13;
const FACE: f32 = -0.46;
const CLEARANCE: f32 = 2.7;
/// The middle of her head.
const HEAD: [f32; 3] = [0.0, 4.72, -0.42];

pub struct FigureheadMonument;

impl CatalogueEntry for FigureheadMonument {
    fn slug(&self) -> &'static str {
        "figurehead_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Figurehead"
    }
    fn description(&self) -> &'static str {
        "A painted ship's lady with wind-blown hair leans from a scrolled stem, holding the owner's portrait."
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

fn skin() -> SovereignMaterialSettings {
    finish([0.80, 0.52, 0.36], 0.6, 0.0)
}

/// Her hair, a red chestnut.
fn hair() -> SovereignMaterialSettings {
    finish([0.42, 0.115, 0.030], 0.6, 0.0)
}

/// The stem she grew from: a timber that rises from the quay and leans
/// forward, scrolls cut on both its sides.
fn stem() -> Vec<Generator> {
    let mut parts = vec![firm(limb(
        &[
            [0.0, 0.20, 0.62, 0.36],
            [0.0, 1.10, 0.52, 0.32],
            [0.0, 2.10, 0.34, 0.31],
            [0.0, 3.00, 0.14, 0.32],
            [0.0, 3.55, -0.02, 0.30],
        ],
        [14, 4],
        Coat::TarStaves(0.10),
    ))];
    for e in [-1.0, 1.0] {
        // Two great scrolls under the board, one over the other, and a leaf.
        for (y, out, thick, start, coat) in [
            (0.98, 0.44, 0.115, FRAC_PI_2, Coat::Gilt),
            (1.12, 0.26, 0.075, -FRAC_PI_2, Coat::Red),
        ] {
            let x = if start > 0.0 { 0.52 } else { 1.08 };
            let turns = if e * start > 0.0 { -1.3 } else { 1.3 };
            parts.push(curl([e * x, y, 0.06], [out, thick], start, turns, coat));
        }
        parts.push(limb(
            &[
                [e * 0.10, 0.56, 0.12, 0.10],
                [e * 0.40, 0.44, 0.04, 0.12],
                [e * 0.86, 0.60, 0.02, 0.10],
                [e * 1.18, 0.86, 0.04, 0.04],
            ],
            [8, 4],
            Coat::Gilt,
        ));
    }
    // Ropes of gilt and paint wind round it, and up its back climb leaves.
    for (k, [y, z, r]) in [
        [0.52, 0.585, 0.345],
        [1.62, 0.43, 0.322],
        [2.62, 0.235, 0.322],
    ]
    .into_iter()
    .enumerate()
    {
        for (up, coat) in [(-0.065, Coat::Gilt), (0.0, Coat::Red), (0.065, Coat::Gilt)] {
            parts.push(tipped(
                hoop([r, 0.045], [7, 22], [0.0, y + up, z - 0.17 * up], coat),
                quat_x(-0.16),
            ));
        }
        if k < 2 {
            for e in [-1.0, 1.0] {
                parts.push(limb(
                    &[
                        [0.0, y + 0.12, z + 0.30, 0.050],
                        [e * 0.17, y + 0.36, z + 0.20, 0.075],
                        [e * 0.20, y + 0.60, z + 0.13, 0.060],
                        [e * 0.06, y + 0.78, z + 0.18, 0.020],
                    ],
                    [8, 4],
                    if k == 0 { Coat::Gilt } else { Coat::Woad },
                ));
            }
        }
    }
    parts
}

/// The board with its rope of gilt and the portrait square on it.
fn board(did: &str) -> Vec<Generator> {
    let stand = quat_x(FRAC_PI_2);
    let mut parts = vec![
        firm(disc(
            BOARD,
            0.14,
            36,
            [0.0, PANEL_Y, FACE + 0.07],
            Coat::Blue,
        )),
        tipped(
            hoop(
                [BOARD, 0.075],
                [8, 36],
                [0.0, PANEL_Y, FACE + 0.02],
                Coat::Gilt,
            ),
            stand,
        ),
        tipped(
            hoop(
                [BOARD - 0.10, 0.026],
                [6, 36],
                [0.0, PANEL_Y, FACE - 0.005],
                Coat::Red,
            ),
            stand,
        ),
        slab(
            [PANEL + 0.06, PANEL + 0.06, 0.05],
            [0.0, PANEL_Y, FACE + 0.005],
            Coat::Black,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, FACE - 0.040]),
    ];
    let mut frame = Carving::new();
    let half = PANEL / 2.0;
    for e in [-1.0, 1.0] {
        let far = e * (half + 0.035);
        frame.bar(
            Coat::Gilt,
            [far, PANEL_Y - half - 0.07, FACE - 0.03],
            [far, PANEL_Y + half + 0.07, FACE - 0.03],
            [0.07, 0.08],
        );
        frame.bar(
            Coat::Gilt,
            [-half, PANEL_Y + far, FACE - 0.026],
            [half, PANEL_Y + far, FACE - 0.026],
            [0.07, 0.08],
        );
        // A star in each side's field.
        for i in 0..4 {
            let a = PI * i as f32 / 4.0;
            let (s, c) = a.sin_cos();
            let at = [e * (half + 0.17), PANEL_Y, FACE - 0.012 - 0.003 * i as f32];
            frame.bar(
                Coat::Yellow,
                [at[0] - 0.065 * c, at[1] - 0.065 * s, at[2]],
                [at[0] + 0.065 * c, at[1] + 0.065 * s, at[2]],
                [0.022, 0.02],
            );
        }
    }
    parts.push(frame.at([0.0; 3], id_quat()));
    parts
}

/// The lady: a madder gown laced with gilt, bare arms down to the board's
/// rim, and her head up into the wind.
fn lady() -> Vec<Generator> {
    let [_, hy, hz] = HEAD;
    let mut parts = vec![
        // Gown from the stem to the breast.
        firm(limb(
            &[
                [0.0, 2.85, 0.10, 0.42],
                [0.0, 3.30, -0.02, 0.33],
                [0.0, 3.62, -0.12, 0.27],
                [0.0, 3.86, -0.20, 0.33],
                [0.0, 4.08, -0.20, 0.30],
                [0.0, 4.20, -0.20, 0.17],
            ],
            [16, 4],
            Coat::Madder,
        )),
        prim(
            blob_group(
                vec![
                    blob_ellipsoid([-0.14, 0.0, -0.18], [0.165, 0.17, 0.16], 0.08),
                    blob_ellipsoid([0.14, 0.0, -0.18], [0.165, 0.17, 0.16], 0.08),
                    blob_ellipsoid([0.0, 0.04, 0.02], [0.34, 0.20, 0.22], 0.10),
                ],
                20,
                Coat::Madder.into(),
            ),
            [0.0, 3.92, -0.20],
            id_quat(),
        ),
        // Shoulders, throat and head.
        limb(
            &[
                [-0.36, 4.12, -0.16, 0.105],
                [-0.18, 4.20, -0.19, 0.115],
                [0.0, 4.21, -0.20, 0.135],
                [0.18, 4.20, -0.19, 0.115],
                [0.36, 4.12, -0.16, 0.105],
            ],
            [10, 3],
            skin(),
        ),
        limb(
            &[
                [0.0, 4.16, -0.20, 0.135],
                [0.0, 4.36, -0.27, 0.100],
                [0.0, 4.58, -0.36, 0.110],
            ],
            [12, 3],
            skin(),
        ),
        boss([0.195, 0.255, 0.215], [12, 20], HEAD, skin()),
        cushion(
            [0.115, 0.095, 0.10],
            [0.9; 2],
            [8, 12],
            [0.0, hy - 0.185, hz - 0.075],
            skin(),
        ),
        limb(
            &[
                [0.0, hy + 0.05, hz - 0.205, 0.020],
                [0.0, hy - 0.02, hz - 0.235, 0.026],
                [0.0, hy - 0.065, hz - 0.240, 0.034],
            ],
            [7, 3],
            skin(),
        ),
        boss(
            [0.050, 0.018, 0.020],
            [6, 10],
            [0.0, hy - 0.130, hz - 0.185],
            Coat::Red,
        ),
        boss(
            [0.040, 0.014, 0.018],
            [6, 10],
            [0.0, hy - 0.152, hz - 0.180],
            Coat::Red,
        ),
        // A diadem with a stone.
        tipped(
            hoop(
                [0.212, 0.026],
                [7, 22],
                [0.0, hy + 0.125, hz + 0.01],
                Coat::Gilt,
            ),
            quat_x(-0.22),
        ),
        boss(
            [0.036, 0.046, 0.026],
            [6, 10],
            [0.0, hy + 0.175, hz - 0.215],
            Coat::Blue,
        ),
        // Her hair's crown.
        cushion(
            [0.225, 0.235, 0.215],
            [0.95; 2],
            [9, 18],
            [0.0, hy + 0.075, hz + 0.065],
            hair(),
        ),
    ];
    let mut face = Carving::new();
    for e in [-1.0, 1.0] {
        let [x, y, z] = [e * 0.080, hy + 0.020, hz - 0.186];
        parts.push(boss([0.040, 0.026, 0.018], [6, 12], [x, y, z], Coat::Chalk));
        face.plate(Coat::Blue, [x, y, z - 0.012], [0.018, 0.020], 0.018);
        face.plate(Coat::Black, [x, y, z - 0.016], [0.009, 0.010], 0.018);
        parts.push(limb(
            &[
                [e * 0.030, y + 0.052, z - 0.008, 0.011],
                [e * 0.085, y + 0.072, z - 0.002, 0.013],
                [e * 0.140, y + 0.045, z + 0.040, 0.010],
            ],
            [5, 3],
            hair(),
        ));
        // Locks streaming back and down past her shoulders.
        for (k, [x0, y0, z0, out, down, back]) in [
            [0.13, 0.17, -0.10, 0.10, 0.62, 0.42],
            [0.17, 0.05, 0.00, 0.26, 0.85, 0.52],
            [0.10, 0.14, 0.12, 0.10, 0.95, 0.62],
        ]
        .into_iter()
        .enumerate()
        {
            let wave = 0.05 * (k as f32 - 1.0);
            parts.push(limb(
                &[
                    [e * x0, hy + y0, hz + z0, 0.085],
                    [
                        e * (x0 + out * 0.45),
                        hy + y0 - down * 0.28,
                        hz + z0 + back * 0.35,
                        0.095,
                    ],
                    [
                        e * (x0 + out * 0.55 + wave),
                        hy + y0 - down * 0.58,
                        hz + z0 + back * 0.55,
                        0.085,
                    ],
                    [
                        e * (x0 + out + 0.02),
                        hy + y0 - down * 0.86,
                        hz + z0 + back * 0.95,
                        0.060,
                    ],
                    [
                        e * (x0 + out * 1.3),
                        hy + y0 - down * 0.92,
                        hz + z0 + back * 1.25,
                        0.018,
                    ],
                ],
                [9, 4],
                hair(),
            ));
        }
        // Puffed sleeves, arms down to the rim, hands over it.
        parts.push(cushion(
            [0.155, 0.165, 0.155],
            [0.9; 2],
            [8, 14],
            [e * 0.40, 4.03, -0.16],
            Coat::Linen,
        ));
        let a = 0.66_f32;
        let grip = [e * BOARD * a.sin(), PANEL_Y + BOARD * a.cos(), FACE + 0.02];
        parts.push(limb(
            &[
                [e * 0.42, 3.98, -0.16, 0.088],
                [e * 0.64, 3.66, -0.17, 0.080],
                [e * 0.76, 3.46, -0.26, 0.066],
                [grip[0], grip[1] + 0.03, grip[2] + 0.02, 0.055],
            ],
            [10, 4],
            skin(),
        ));
        parts.push(tipped(
            cushion([0.060, 0.105, 0.105], [0.8; 2], [7, 12], grip, skin()),
            quat_z(-e * a),
        ));
        parts.push(tipped(
            hoop(
                [0.070, 0.018],
                [6, 12],
                [e * 0.745, 3.49, -0.248],
                Coat::Gilt,
            ),
            quat_z(e * 0.55),
        ));
        // Folds of the gown that part round the board.
        parts.push(limb(
            &[
                [e * 0.16, 3.45, -0.14, 0.11],
                [e * 0.36, 3.05, 0.05, 0.15],
                [e * 0.42, 2.40, 0.22, 0.16],
                [e * 0.34, 1.70, 0.42, 0.10],
                [e * 0.40, 1.35, 0.56, 0.03],
            ],
            [9, 4],
            Coat::Madder,
        ));
        // Gilt lace crossed on her bodice.
        for k in 0..3 {
            let y = 3.46 + 0.11 * k as f32;
            let z = -0.335 - 0.012 * k as f32 - 0.002 * e;
            face.bar(
                Coat::Yellow,
                [e * 0.09, y, z],
                [-e * 0.09, y + 0.09, z],
                [0.022, 0.05],
            );
        }
    }
    parts.push(face.at([0.0; 3], id_quat()));
    parts.push(tipped(
        hoop([0.335, 0.035], [7, 24], [0.0, 3.60, -0.10], Coat::Gilt),
        quat_x(-0.28),
    ));
    parts
}

/// An iron bracket off the stem behind her, with a ship's lantern hung from
/// it - for the stone and the paint, which go flat at dusk; the portrait is
/// unlit and reads on its own.
fn bracket() -> Generator {
    let arm = firm(slab(
        [1.30, 0.08, 0.08],
        [0.74, 3.72, 0.30],
        iron(IRON_BLACK, 0x63),
    ));
    nest(
        arm,
        vec![
            limb(
                &[
                    [0.10, 3.10, 0.30, 0.030],
                    [0.70, 3.20, 0.30, 0.030],
                    [1.02, 3.66, 0.30, 0.028],
                ],
                [6, 4],
                Coat::Iron,
            ),
            prim(
                cylinder_tapered(0.02, 0.20, 6, 0.0, iron(IRON_BLACK, 0x64)),
                [1.32, 3.60, 0.30],
                id_quat(),
            ),
            lantern([1.32, 3.20, 0.30], 0.6, 0x65),
        ],
    )
}

fn build_tree(did: &str) -> Generator {
    let block = firm(worn(
        [2.6, 0.46, 2.0],
        0.08,
        [0.0, 0.23, 0.0],
        Coat::Granite,
    ));
    let mut parts = stem();
    parts.push(firm(worn(
        [1.7, 0.30, 1.35],
        0.06,
        [0.0, 0.58, 0.10],
        Coat::FieldStone,
    )));
    parts.extend(board(did));
    parts.extend(lady());
    parts.push(bracket());
    // A coil of rope and an old anchor at her feet.
    for k in 0..3 {
        parts.push(hoop(
            [0.24 - 0.02 * k as f32, 0.042],
            [6, 18],
            [-0.98, 0.50 + 0.075 * k as f32, -0.62],
            Coat::Rope,
        ));
    }
    let mut monument = nest(block, parts);
    attach(&mut monument, footing(2.4, 1.8, [0.0, 0.0], CLEARANCE));
    monument
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&FigureheadMonument, "did:plc:test");
    }
}
