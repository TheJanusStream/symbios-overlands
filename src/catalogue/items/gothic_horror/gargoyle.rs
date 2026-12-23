//! Gargoyle - a Gothic Horror prop. A winged beast fallen from some
//! cathedral's gutter and set on a pier of its stone: crouched, its neck
//! stretched out, wings half open, its throat still a waterspout.

use crate::catalogue::items::util::{
    battered, blob_ellipsoid, blob_group, boss, carved, cone, firm, id_quat, limb, nest, prim,
    quat_mul, quat_x, quat_y, quat_z, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{bat_wing, ivy};
use super::tracery::{Arch, Tracery, foil};

pub struct Gargoyle;

impl CatalogueEntry for Gargoyle {
    fn slug(&self) -> &'static str {
        "gargoyle"
    }
    fn name(&self) -> &'static str {
        "Gargoyle"
    }
    fn description(&self) -> &'static str {
        "Winged stone beast crouched on a traceried pier, neck stretched out, its open throat a waterspout."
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
            clearance: 0.8,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The top of its pier.
const PERCH: f32 = 1.06;

/// The pier: a moulded foot, a pointed panel in each side, a moulded head.
fn pier() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [0.86, 0.72, 0.82],
            0.03,
            [0.0, 0.56, 0.0],
            Coat::Stone,
        )),
        firm(battered(
            [0.98, 0.14, 0.94],
            [0.0, 0.29, 0.0],
            [0.10; 2],
            0.03,
            Coat::Trim,
        )),
        firm(worn(
            [1.02, 0.14, 0.98],
            0.045,
            [0.0, 0.96, 0.0],
            Coat::Trim,
        )),
        firm(worn(
            [0.94, 0.09, 0.90],
            0.03,
            [0.0, PERCH - 0.035, 0.0],
            Coat::Carved,
        )),
    ];
    let mut panels = Tracery::new();
    for x in [-0.20, 0.20] {
        let arch = Arch {
            half: 0.145,
            spring: 0.64,
            sharp: 1.0,
        };
        let outline = super::tracery::moved(&arch.opening(0.44, 4), [x, 0.0]);
        panels.plate(Coat::Lichened, &outline, -0.004);
        panels.roll(Coat::Trim, &outline, 0.036, -0.004, true);
        panels.roll(
            Coat::Trim,
            &foil([x, 0.69], 0.085, 3, 4, std::f32::consts::FRAC_PI_2),
            0.022,
            -0.008,
            true,
        );
    }
    let mut all = Tracery::new();
    let panels = all.motif(panels);
    for side in 0..4 {
        let turn = quat_y(side as f32 * std::f32::consts::FRAC_PI_2);
        let out = if side % 2 == 0 { 0.41 } else { 0.43 };
        let at = crate::catalogue::items::util::turned(turn, [0.0, 0.0, -out]);
        all.set(panels, at, turn);
    }
    parts.push(all.at([0.0; 3]));
    parts
}

/// The beast's body, neck and head in one skin.
fn body() -> Generator {
    let y = PERCH;
    let mut lumps = vec![
        blob_ellipsoid([0.0, y + 0.25, 0.20], [0.22, 0.24, 0.22], 0.08),
        blob_ellipsoid([0.0, y + 0.46, 0.00], [0.17, 0.23, 0.19], 0.09),
        blob_ellipsoid([0.0, y + 0.62, -0.13], [0.18, 0.17, 0.16], 0.08),
        blob_ellipsoid([0.0, y + 0.80, -0.28], [0.095, 0.11, 0.16], 0.07),
        blob_ellipsoid([0.0, y + 0.93, -0.42], [0.125, 0.095, 0.135], 0.05),
        blob_ellipsoid([0.0, y + 0.925, -0.60], [0.080, 0.048, 0.125], 0.04),
        blob_ellipsoid([0.0, y + 0.795, -0.55], [0.062, 0.030, 0.125], 0.03),
        blob_ellipsoid([0.0, y + 0.955, -0.71], [0.045, 0.034, 0.035], 0.03),
    ];
    for e in [-1.0, 1.0] {
        lumps.push(blob_ellipsoid(
            [e * 0.17, y + 0.66, -0.10],
            [0.085, 0.10, 0.10],
            0.05,
        ));
        lumps.push(blob_ellipsoid(
            [e * 0.24, y + 0.22, 0.04],
            [0.095, 0.17, 0.22],
            0.05,
        ));
        lumps.push(blob_ellipsoid(
            [e * 0.068, y + 1.000, -0.51],
            [0.055, 0.026, 0.060],
            0.03,
        ));
        lumps.push(carved(blob_ellipsoid(
            [e * 0.085, y + 0.955, -0.545],
            [0.034, 0.022, 0.040],
            0.01,
        )));
    }
    prim(
        blob_group(lumps, 46, Coat::Carved.into()),
        [0.0; 3],
        id_quat(),
    )
}

fn beast() -> Vec<Generator> {
    let y = PERCH;
    let mut parts = vec![firm(body())];
    for e in [-1.0, 1.0] {
        // A foreleg down to the pier's edge, and a hind foot beside it.
        parts.push(limb(
            &[
                [e * 0.17, y + 0.66, -0.12, 0.080],
                [e * 0.27, y + 0.40, -0.25, 0.062],
                [e * 0.22, y + 0.16, -0.33, 0.045],
                [e * 0.21, y + 0.045, -0.38, 0.055],
            ],
            [9, 4],
            Coat::Carved,
        ));
        for (k, spread) in [-0.050, 0.0, 0.050].into_iter().enumerate() {
            let x = e * 0.21 + spread;
            parts.push(limb(
                &[
                    [x, y + 0.050, -0.38, 0.026],
                    [
                        x + spread * 0.5,
                        y + 0.045,
                        -0.465 - 0.012 * (k % 2) as f32,
                        0.022,
                    ],
                    [
                        x + spread * 0.7,
                        y - 0.055,
                        -0.515 - 0.012 * (k % 2) as f32,
                        0.010,
                    ],
                ],
                [6, 3],
                Coat::Trim,
            ));
            parts.push(limb(
                &[
                    [e * 0.32 + spread, y + 0.030, -0.02, 0.028],
                    [e * 0.35 + spread * 1.4, y + 0.030, -0.155, 0.022],
                    [e * 0.355 + spread * 1.5, y + 0.002, -0.205, 0.010],
                ],
                [6, 3],
                Coat::Trim,
            ));
        }
        // Horns, ears and what teeth the rain has left.
        parts.push(limb(
            &[
                [e * 0.070, y + 1.000, -0.40, 0.040],
                [e * 0.125, y + 1.110, -0.33, 0.032],
                [e * 0.150, y + 1.180, -0.20, 0.022],
                [e * 0.120, y + 1.190, -0.08, 0.010],
            ],
            [8, 4],
            Coat::Trim,
        ));
        parts.push(limb(
            &[
                [e * 0.105, y + 0.955, -0.40, 0.040],
                [e * 0.200, y + 0.995, -0.35, 0.034],
                [e * 0.285, y + 1.060, -0.27, 0.010],
            ],
            [6, 3],
            Coat::Carved,
        ));
        for (z, up) in [(-0.68, 1.0), (-0.62, 1.0), (-0.65, -1.0), (-0.56, 1.0)] {
            let tooth = cone(0.013, 0.050, 5, Coat::Trim.into());
            let [mid, turn] = if up > 0.0 {
                [0.868, std::f32::consts::PI]
            } else {
                [0.836, 0.0]
            };
            parts.push(prim(tooth, [e * 0.046, y + mid, z], quat_x(turn)));
        }
        parts.push(boss(
            [0.014, 0.012, 0.012],
            [6, 8],
            [e * 0.090, y + 0.955, -0.558],
            Coat::Gilt,
        ));
        let wing = bat_wing(Coat::Carved, Coat::Trim, e, 0.92);
        parts.push(wing.at_turned(
            [e * 0.10, y + 0.66, 0.08],
            quat_mul(quat_y(-e * 0.62), quat_mul(quat_x(0.22), quat_z(-e * 0.05))),
        ));
    }
    // The tail, round the pier and down its front, and spines down its back.
    parts.push(limb(
        &[
            [0.0, y + 0.13, 0.36, 0.070],
            [0.16, y + 0.045, 0.44, 0.052],
            [0.38, y + 0.045, 0.36, 0.044],
            [0.47, y + 0.040, 0.14, 0.038],
            [0.52, y - 0.04, -0.06, 0.034],
            [0.525, y - 0.22, -0.18, 0.028],
            [0.500, y - 0.36, -0.30, 0.020],
        ],
        [8, 4],
        Coat::Carved,
    ));
    let mut spines = Tracery::new();
    spines.cut(
        Coat::Trim,
        &[
            [-0.075, 0.0],
            [0.0, -0.05],
            [0.075, 0.0],
            [0.05, 0.06],
            [0.0, 0.17],
            [-0.05, 0.06],
        ],
        [-0.012, 0.012],
    );
    let spade = spines;
    parts.push(spade.at_turned(
        [0.495, y - 0.37, -0.31],
        quat_mul(quat_y(1.35), quat_z(2.6)),
    ));
    let mut back = Tracery::new();
    for (i, [at_y, z, lean]) in [
        [1.02, -0.30, 0.6],
        [0.90, -0.17, 0.75],
        [0.79, -0.03, 0.85],
        [0.68, 0.09, 1.0],
        [0.55, 0.20, 1.1],
        [0.42, 0.32, 1.35],
    ]
    .into_iter()
    .enumerate()
    {
        let h = [0.10, 0.13, 0.14, 0.14, 0.12, 0.10][i];
        back.spike(
            Coat::Trim,
            [0.030, h, 0.075],
            [0.0, y + at_y - 0.045, z - 0.01],
            quat_x(lean),
            0.85,
        );
    }
    parts.push(back.at([0.0; 3]));
    parts
}

fn build_tree() -> Generator {
    let foot = firm(battered(
        [1.16, 0.62, 1.10],
        [0.0, -0.32, 0.0],
        [0.05; 2],
        0.05,
        Coat::Lichened,
    ));
    let mut parts = pier();
    parts.extend(beast());
    parts.push(
        ivy(
            &[
                &[[-0.40, 0.25], [-0.36, 0.60], [-0.28, 0.98]],
                &[[-0.36, 0.5], [-0.10, 0.62]],
            ],
            0.10,
            0.07,
            9.0,
        )
        .at([0.0, 0.0, -0.435]),
    );
    nest(foot, parts)
}
