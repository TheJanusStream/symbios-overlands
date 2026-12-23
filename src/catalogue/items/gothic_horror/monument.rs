//! Owner Memorial - the Gothic-Horror identity monument (#975): a tall
//! canopied shrine. The room owner's portrait hangs in a pointed screen of
//! pale stone under a winged hourglass; candles burn on the step, and thorned
//! roses have climbed one side.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::Lamp;
use crate::catalogue::items::util::{
    attach, battered, firm, footing, id_quat, nest, pfp_panel, quat_y, quat_z, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::haunts::{candle, feathered_wing, hourglass, ivy, raven, rose};
use super::stonework::{Window, arcade, cresting, pinnacle, rakes, windows_in};
use super::tracery::{Arch, P, Tracery, foil};

/// The portrait: its side, its middle's height, its plane.
const PANEL: f32 = 1.70;
const PANEL_Y: f32 = 2.95;
const PANEL_Z: f32 = -0.52;
/// The shrine: half its width, its shoulders and its point; the step.
const HALF: f32 = 1.20;
const SHOULDER: f32 = 4.15;
const PEAK: f32 = 7.10;
const STEP: f32 = 0.72;

pub struct GothicHorrorMonument;

impl CatalogueEntry for GothicHorrorMonument {
    fn slug(&self) -> &'static str {
        "gothic_horror_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Memorial"
    }
    fn description(&self) -> &'static str {
        "Canopied shrine with the room owner's portrait in a pointed stone screen, a winged hourglass over it, candles below."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::GothicHorror]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 2.7,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

/// The screen before the shrine's body: a gabled sheet of carved stone with
/// the portrait's square cut out of it and a niche over it.
fn screen() -> Generator {
    let mut t = Tracery::new();
    let z = [PANEL_Z - 0.03, PANEL_Z + 0.13];
    let outline = [
        [-HALF, STEP - 0.04],
        [HALF, STEP - 0.04],
        [HALF, SHOULDER],
        [0.0, PEAK],
        [-HALF, SHOULDER],
    ];
    let half = PANEL / 2.0 + 0.02;
    let square: Vec<P> = vec![
        [-half, PANEL_Y - half],
        [half, PANEL_Y - half],
        [half, PANEL_Y + half],
        [-half, PANEL_Y + half],
    ];
    let niche = Arch {
        half: 0.52,
        spring: 4.62,
        sharp: 1.05,
    };
    let eye = foil([0.0, 6.12], 0.17, 3, 3, FRAC_PI_2);
    t.cut_with(
        Coat::Carved,
        &outline,
        &[square.clone(), niche.opening(4.05, 6), eye],
        z,
    );
    t.plate(
        Coat::Ruby,
        &super::tracery::ring([0.0, 6.12], 0.19, 10),
        z[1] - 0.02,
    );
    // Mouldings: a square one round the portrait, thorned iron outside it.
    let round = |by: f32| -> Vec<P> {
        square
            .iter()
            .map(|&[x, y]| [x + by * x.signum(), y + by * (y - PANEL_Y).signum()])
            .collect()
    };
    t.roll(Coat::Trim, &round(0.045), 0.10, z[0], true);
    t.bars(Coat::Gilt, &round(0.115), [0.028, 0.04], z[0] - 0.01, true);
    t.roll(Coat::Trim, &niche.inset(-0.05).head(6), 0.09, z[0], false);
    // Under it a course of blind arches, and lines nobody can read.
    t.add(
        arcade(2.0 * HALF - 0.2, 8, 0.34),
        [0.0, 1.46, z[0]],
        id_quat(),
    );
    t.block(
        Coat::Trim,
        [2.0 * HALF + 0.10, 0.12, 0.20],
        [0.0, 1.835, z[0] + 0.03],
    );
    t.plate(
        Coat::Sunk,
        &[[-0.95, 0.98], [0.95, 0.98], [0.95, 1.42], [-0.95, 1.42]],
        z[0] - 0.012,
    );
    for (i, w) in [1.45, 1.10, 1.30].into_iter().enumerate() {
        t.block(
            Coat::Trim,
            [w, 0.030, 0.02],
            [0.0, 1.33 - 0.12 * i as f32, z[0] - 0.012],
        );
    }
    t.add(
        rakes(HALF, SHOULDER, PEAK, 0.34, 7),
        [0.0, 0.0, PANEL_Z + 0.06],
        id_quat(),
    );
    // Wings on either side of the niche.
    for e in [-1.0, 1.0] {
        let wing = feathered_wing(Coat::Trim, e, 0.86);
        t.add(wing, [e * 0.20, 4.16, z[0] - 0.05], quat_z(e * 0.10));
    }
    t.at([0.0; 3])
}

/// The body behind it, its back, and the piers at its corners.
fn body() -> Generator {
    let mut t = Tracery::new();
    let back = 0.42;
    let gable: Vec<P> = vec![
        [-HALF + 0.03, STEP],
        [HALF - 0.03, STEP],
        [HALF - 0.03, SHOULDER],
        [0.0, PEAK - 0.12],
        [-HALF + 0.03, SHOULDER],
    ];
    let blind = Window {
        arch: Arch {
            half: 0.34,
            spring: 3.0,
            sharp: 1.2,
        },
        sill: 1.35,
        lights: 1,
        deep: 0.10,
        glass: Some([Coat::Cobalt, Coat::Amber]),
    };
    let windows = [(-0.52, blind), (0.52, blind)];
    let eye = foil([0.0, 4.85], 0.36, 4, 4, FRAC_PI_2);
    let mut rear = Tracery::new();
    let mut holes: Vec<Vec<P>> = windows.iter().map(|&(x, w)| w.hole(x)).collect();
    holes.push(eye.clone());
    rear.pierced(Coat::Stone, &gable, &holes, 0.0);
    windows_in(&mut rear, &windows);
    rear.reveal(Coat::Trim, &eye, [0.0, 0.14], true);
    rear.plate(
        Coat::Ruby,
        &super::tracery::ring([0.0, 4.85], 0.40, 10),
        0.12,
    );
    rear.roll(
        Coat::Trim,
        &foil([0.0, 4.85], 0.43, 4, 4, FRAC_PI_2),
        0.08,
        0.0,
        true,
    );
    t.add(rear, [0.0, 0.0, back], quat_y(PI));
    t.solid(
        Coat::Dark,
        [2.0 * HALF - 0.4, 3.6, 0.38],
        [0.0, STEP + 1.7, 0.02],
    );
    t.solid(Coat::Dark, [0.8, 1.20, 0.40], [0.0, 4.70, 0.02]);
    for (k, e) in [-1.0, 1.0].into_iter().enumerate() {
        // Its sides and the two slopes of its roof.
        t.solid(
            Coat::Stone,
            [0.18, SHOULDER - STEP, 0.76],
            [e * (HALF - 0.12), (SHOULDER + STEP) / 2.0, 0.01],
        );
        let run = [HALF + 0.05, PEAK - SHOULDER];
        t.solid_turned(
            Coat::Slate,
            [
                0.10 + 0.004 * k as f32,
                run[0].hypot(run[1]) - 0.05,
                0.86 - 0.006 * k as f32,
            ],
            [e * run[0] / 2.0, (PEAK + SHOULDER) / 2.0 - 0.10, 0.03],
            quat_z(e * run[0].atan2(run[1])),
        );
    }
    t.add(
        cresting(0.80, 0.30),
        [0.0, PEAK - 0.02, 0.10],
        quat_y(FRAC_PI_2),
    );
    let mut pier = Tracery::new();
    pier.solid(Coat::Stone, [0.40, 2.75, 0.40], [0.0, STEP + 1.30, 0.0]);
    pier.block(Coat::Trim, [0.50, 0.26, 0.50], [0.0, STEP + 0.08, 0.0]);
    pier.block(Coat::Trim, [0.47, 0.10, 0.47], [0.0, STEP + 1.38, 0.0]);
    pier.add(pinnacle(0.40, 2.9), [0.0, STEP + 2.62, 0.0], id_quat());
    let pier = t.motif(pier);
    for e in [-1.0, 1.0] {
        t.set(pier, [e * (HALF + 0.14), 0.0, -0.36], id_quat());
        t.set(pier, [e * (HALF + 0.14), 0.0, 0.32], id_quat());
    }
    t.at([0.0; 3])
}

fn build_tree(did: &str) -> Generator {
    let sole = firm(battered(
        [3.5, 0.90, 2.5],
        [0.0, -0.45, -0.12],
        [0.05; 2],
        0.07,
        Coat::Rubble,
    ));
    let mut parts = vec![
        firm(battered(
            [3.05, 0.36, 2.0],
            [0.0, 0.38, -0.08],
            [0.04; 2],
            0.04,
            Coat::Lichened,
        )),
        body(),
        screen(),
        // The slab right behind the portrait.
        slab(
            [PANEL + 0.16, PANEL + 0.16, 0.08],
            [0.0, PANEL_Y, PANEL_Z + 0.06],
            Coat::Sunk,
        ),
        pfp_panel(did, PANEL, [0.0, PANEL_Y, PANEL_Z]),
    ];
    // Time, in its niche.
    parts.push(firm(worn(
        [0.90, 0.12, 0.30],
        0.02,
        [0.0, 4.03, PANEL_Z - 0.10],
        Coat::Trim,
    )));
    parts.extend(hourglass([0.0, 4.09, PANEL_Z - 0.08], 0.78, Coat::Gilt));
    parts.push(slab(
        [1.0, 1.75, 0.06],
        [0.0, 4.80, PANEL_Z + 0.15],
        Coat::Sunk,
    ));
    // Candles on the step.
    for (i, (x, z, h)) in [
        (-0.52, -0.86, 0.30),
        (-0.34, -0.92, 0.18),
        (-0.70, -0.94, 0.14),
        (0.46, -0.88, 0.22),
        (0.64, -0.92, 0.12),
        (0.28, -0.94, 0.10),
    ]
    .into_iter()
    .enumerate()
    {
        let lamp = (i == 0).then_some(Lamp::Flame { over: 1.0 });
        parts.extend(candle([x, STEP + 0.015, z], h, lamp));
    }
    let mut flower = Tracery::new();
    flower.strut(
        Coat::Ivy,
        [0.0; 3],
        [0.34, 0.015, 0.0],
        [0.014, 0.014],
        0.0,
        0.0,
    );
    flower.add(rose(Coat::Rose, 0.075), [0.0, 0.02, 0.0], quat_y(1.2));
    parts.push(flower.at_turned([-0.14, STEP + 0.05, -0.92], quat_y(0.35)));
    let climb: [&[P]; 2] = [
        &[
            [1.42, 0.5],
            [1.25, 1.2],
            [1.48, 2.0],
            [1.26, 2.8],
            [1.42, 3.5],
            [1.25, 4.1],
        ],
        &[[1.30, 1.1], [1.02, 1.55]],
    ];
    let mut wall = ivy(&climb, 0.14, 0.12, 6.5);
    let bloom = wall.motif(rose(Coat::Rose, 0.085));
    for [x, y] in [
        [1.32, 0.95],
        [1.12, 1.45],
        [1.45, 1.75],
        [1.30, 2.55],
        [1.42, 3.25],
        [1.30, 3.95],
    ] {
        wall.set(bloom, [x, y, -0.09], id_quat());
    }
    parts.push(wall.at([0.0, 0.0, -0.60]));
    parts.extend(raven([-1.28, 0.735, -0.82], 0.8, 0.95));
    let mut shrine = nest(sole, parts);
    attach(&mut shrine, footing(3.4, 2.4, [0.0, -0.12], 2.7));
    shrine
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&GothicHorrorMonument, "did:plc:test");
    }
}
