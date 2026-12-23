//! Vending Machine - a Roadside prop. An iced drinks machine with the round
//! shoulders of a jukebox: an arch of neon over three racks of bottles, a
//! cherry chest with a chrome grille and the catcher below. Its front looks
//! to -Z.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::steampunk::wrought::arc;
use crate::catalogue::items::util::{
    bind, boss, cut_round, drum, firm, id_quat, nest, prim, quat_x, slab, tipped, tube, with_cut,
    worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::Coat;
use super::signs::{self, Pen, front};
use super::{desert, fx};

pub struct VendingMachine;

impl CatalogueEntry for VendingMachine {
    fn slug(&self) -> &'static str {
        "vending_machine"
    }
    fn name(&self) -> &'static str {
        "Vending Machine"
    }
    fn description(&self) -> &'static str {
        "Round-shouldered drinks machine: racks of bottles under a neon arch, a cherry chest, a chrome catcher."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.7,
            min_spawn_dist: 18.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Where the straight sides end and the arch begins, and its radius.
const SPRING: f32 = 1.42;
const R: f32 = 0.45;
/// The plane of the racks' back, and of the arch's front.
const BACK: f32 = -0.17;
const FACE: f32 = -0.36;

fn build_tree() -> Generator {
    let mut chest = firm(worn(
        [0.94, 0.80, 0.80],
        0.09,
        [0.0, 0.46, 0.0],
        Coat::Cherry,
    ));
    chest.audio = fx::compressor_hum();
    let deep = 0.40 - BACK;
    let middle = (0.40 + BACK) / 2.0;
    let mut parts = vec![
        slab([0.84, 0.12, 0.70], [0.0, 0.06, 0.0], Coat::Iron),
        // The cold box behind the racks, and the arch before them.
        firm(slab(
            [2.0 * R - 0.02, 0.60, deep],
            [0.0, 1.13, middle],
            Coat::Cherry,
        )),
        firm(tipped(
            drum(
                R - 0.01,
                deep - 0.012,
                32,
                [0.0, SPRING, middle],
                Coat::Cherry,
            ),
            quat_x(FRAC_PI_2),
        )),
        hood(),
    ];
    let rim = 0.10;
    for x in [R - rim / 2.0, rim / 2.0 - R] {
        parts.push(firm(slab(
            [rim, SPRING - 0.84, BACK - FACE],
            [x, (SPRING + 0.84) / 2.0, (BACK + FACE) / 2.0],
            Coat::Cream,
        )));
    }
    parts.push(racks().part([0.0, 0.0, BACK], front()));
    parts.push(chrome().here());
    // Two tubes run up one side, over the arch and down the other.
    let mut neon = Pen::new();
    for (coat, r) in [(Coat::Pink, R - 0.028), (Coat::Gold, R - 0.074)] {
        let mut run = vec![[r, 0.90]];
        run.extend(arc([0.0, SPRING], r, [0.0, PI], 17));
        run.push([-r, 0.90]);
        signs::tube(&mut neon, coat, &run, 0.014);
    }
    parts.push(neon.part([0.0, 0.0, FACE + 0.018], front()));
    // One lamp on the crown of the arch, in a chrome cup.
    let crown = [0.0, SPRING + R, (BACK + FACE) / 2.0];
    parts.push(cut_round(
        &[(0.0, -0.02), (0.065, -0.02), (0.045, 0.03), (0.0, 0.03)],
        12,
        crown,
        Coat::Chrome,
    ));
    let glass = [crown[0], crown[1] + 0.065, crown[2]];
    parts.push(boss([0.052; 3], [6, 10], glass, Coat::Bulb));
    parts.extend(crate_of_empties());
    nest(chest, bind(parts))
}

/// The arch that stands out over the racks.
fn hood() -> Generator {
    let ring = tube(R, R - 0.10, BACK - FACE, 32, Coat::Cream.into());
    let half = with_cut(ring, [0.0, 0.5], [0.0, 1.0], 0.0);
    let at = [0.0, SPRING, (BACK + FACE) / 2.0];
    prim(half, at, quat_x(-FRAC_PI_2))
}

/// The lit wall with three shelves of bottles on it, seen from the front.
fn racks() -> Pen {
    let mut bottles = Vec::new();
    for (glass, cap) in [
        (Coat::Paint([0.02, 0.30, 0.16]), Coat::Cream),
        (Coat::Paint([0.62, 0.17, 0.03]), Coat::Amber),
        (Coat::Paint([0.42, 0.02, 0.05]), Coat::Chrome),
    ] {
        let mut one = Pen::new();
        one.rod(glass, [0.0, 0.0, 0.0], [0.0, 0.125, 0.0], 0.030, 0.0);
        one.rod(glass, [0.0, 0.125, 0.0], [0.0, 0.215, 0.0], 0.030, 0.6);
        one.rod(cap, [0.0, 0.213, 0.0], [0.0, 0.232, 0.0], 0.016, 0.0);
        one.rod(
            Coat::Cream,
            [0.0, 0.045, 0.0],
            [0.0, 0.095, 0.0],
            0.0335,
            0.0,
        );
        bottles.push(one);
    }
    let mut racks = Pen::new();
    // The wall behind: an arch of light, warm at every hour of the night.
    let mut wall = vec![[-0.345, 0.865], [0.345, 0.865]];
    wall.extend(arc([0.0, SPRING], 0.345, [0.0, PI], 13));
    racks.sheet(Coat::Opal, &wall, 0.006);
    for (row, (y, count, half)) in [(0.885, 5, 0.26), (1.165, 5, 0.26), (1.445, 3, 0.14)]
        .into_iter()
        .enumerate()
    {
        let wide = if row == 2 { 0.66 } else { 0.70 };
        racks.block(Coat::Chrome, [wide, 0.016, 0.11], [0.0, y - 0.008, 0.055]);
        racks.block(Coat::Chrome, [wide, 0.010, 0.012], [0.0, y + 0.05, 0.106]);
        for i in 0..count {
            // One is always sold out.
            if (row, i) == (1, 3) {
                continue;
            }
            let x = half * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
            racks.set(&bottles[(row + i) % 3], [x, y, 0.06], id_quat());
        }
    }
    racks
}

/// The bright work on the chest: bands, the grille, the coin box, the
/// lever, and the catcher with its opener.
fn chrome() -> Pen {
    let mut pen = Pen::new();
    pen.block(Coat::Chrome, [0.955, 0.035, 0.815], [0.0, 0.835, 0.0]);
    pen.block(Coat::Chrome, [0.955, 0.022, 0.815], [0.0, 0.13, 0.0]);
    for i in 0..5 {
        let x = 0.05 + 0.062 * i as f32;
        pen.block(Coat::Chrome, [0.030, 0.40, 0.03], [x, 0.56, -0.405]);
    }
    pen.block(Coat::Dark, [0.36, 0.43, 0.012], [0.174, 0.56, -0.402]);
    // The coin box is on the visitor's right.
    pen.block(Coat::Chrome, [0.20, 0.26, 0.045], [-0.25, 0.65, -0.412]);
    pen.block(Coat::Dark, [0.012, 0.055, 0.006], [-0.21, 0.71, -0.436]);
    pen.coin(Coat::Cherry, [0.026, 0.02], [-0.29, 0.71, -0.442]);
    pen.rod(
        Coat::Iron,
        [-0.25, 0.60, -0.43],
        [-0.25, 0.565, -0.50],
        0.012,
        0.0,
    );
    signs::gem(&mut pen, Coat::Cherry, 0.026, [-0.25, 0.565, -0.505]);
    // Its back is painted, for it stands in the open.
    signs::sundown(
        &mut pen,
        [Coat::Amber, Coat::Cherry],
        0.30,
        [0.0, SPRING - 0.06, 0.398],
    );
    // The catcher.
    pen.block(Coat::Dark, [0.72, 0.13, 0.012], [0.0, 0.235, -0.403]);
    pen.block(Coat::Chrome, [0.76, 0.028, 0.11], [0.0, 0.165, -0.45]);
    pen.block(Coat::Chrome, [0.76, 0.055, 0.014], [0.0, 0.195, -0.502]);
    // Stripes on both flanks and across the back.
    for (y, coat) in [
        (0.60, Coat::Amber),
        (0.53, Coat::Sunset),
        (0.46, Coat::Cream),
    ] {
        pen.block(coat, [0.952, 0.045, 0.66], [0.0, y, 0.0]);
        pen.block(coat, [0.70, 0.045, 0.812], [0.0, y - 0.003, 0.0]);
    }
    pen
}

/// Empties somebody brought back, in the lee of the machine.
fn crate_of_empties() -> Vec<Generator> {
    let mut pen = Pen::new();
    pen.block(Coat::Amber, [0.05, 0.20, 0.42], [0.505, 0.10, 0.12]);
    pen.block(Coat::Amber, [0.05, 0.20, 0.42], [0.775, 0.10, 0.12]);
    for z in [-0.070, 0.310] {
        pen.block(Coat::Sunset, [0.29, 0.17, 0.03], [0.64, 0.09, z]);
    }
    pen.block(Coat::Board, [0.24, 0.02, 0.38], [0.64, 0.02, 0.12]);
    let mut empty = Pen::new();
    empty.rod(
        Coat::Paint([0.02, 0.30, 0.16]),
        [0.0; 3],
        [0.0, 0.13, 0.0],
        0.030,
        0.0,
    );
    empty.rod(
        Coat::Paint([0.02, 0.30, 0.16]),
        [0.0, 0.13, 0.0],
        [0.0, 0.225, 0.0],
        0.030,
        0.6,
    );
    for (i, [x, z]) in [
        [0.585, 0.0],
        [0.695, 0.01],
        [0.59, 0.12],
        [0.70, 0.23],
        [0.58, 0.25],
    ]
    .into_iter()
    .enumerate()
    {
        pen.set(&empty, [x, 0.028 + 0.001 * i as f32, z], id_quat());
    }
    vec![
        pen.here(),
        cut_round(
            &[(0.0, 0.0), (0.03, 0.0), (0.03, 0.006), (0.0, 0.010)],
            10,
            [-0.30, 0.0, -0.60],
            Coat::Chrome,
        ),
        desert::drift([0.44, 0.09, 0.24], [-0.30, 0.0, 0.42], 0.2),
    ]
}
