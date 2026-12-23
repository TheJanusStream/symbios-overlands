//! Cooling tower - an Industrial-Park secondary landmark. A true hyperbola:
//! the shell is turned in one curve, narrow at its throat and flaring to its
//! rim, and stands clear of the ground on a ring of leaning legs over a basin
//! of green water. Two red bands ring its mouth, a blue drop as tall as a man
//! says what it is for, a ladder climbs it in a cage of hoops, and a little
//! brick pump house sends the hot water in by two painted pipes. Steam stands
//! over it at every hour.

use std::f32::consts::TAU;

use crate::catalogue::items::util::{
    bind, cut_round, firm, footing_disc, hoop, id_quat, nest, slab, thrown, turns,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::fittings::{Picture, bracket, collar, pipe, plate, rod, valve};
use super::fx;

pub struct CoolingTower;

impl CatalogueEntry for CoolingTower {
    fn slug(&self) -> &'static str {
        "cooling_tower"
    }
    fn name(&self) -> &'static str {
        "Cooling Tower"
    }
    fn description(&self) -> &'static str {
        "A pale hyperbola on leaning legs over a green basin, banded in red at its rim, breathing steam."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::IndustrialPark]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::INDUSTRIAL_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 34.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The hyperbola: its throat's radius and height, and how slowly it opens.
const THROAT: f32 = 2.95;
const THROAT_Y: f32 = 13.2;
const OPENING: f32 = 10.2;
/// The shell's lower edge and its rim.
const FOOT: f32 = 2.5;
const RIM: f32 = 18.0;

/// The shell's radius at height `y`.
fn shell(y: f32) -> f32 {
    THROAT * (1.0 + ((y - THROAT_Y) / OPENING).powi(2)).sqrt()
}

/// A painted band round the shell.
fn band(from: f32, to: f32, coat: Coat) -> Generator {
    let mid = (from + to) / 2.0;
    let outline = [
        (shell(from) - 0.05, from),
        (shell(from) + 0.035, from),
        (shell(mid) + 0.035, mid),
        (shell(to) + 0.035, to),
        (shell(to) - 0.05, to),
    ];
    cut_round(&outline, 40, [0.0; 3], coat)
}

fn build_tree() -> Generator {
    // The basin, painted at the height of the eye.
    let basin = firm(cut_round(
        &[
            (0.0, 0.0),
            (5.05, 0.0),
            (5.05, 0.18),
            (4.90, 0.24),
            (4.90, 1.12),
            (4.52, 1.12),
            (4.52, 0.55),
            (0.0, 0.55),
        ],
        40,
        [0.0; 3],
        Coat::Concrete,
    ));
    let mut parts = vec![
        footing_disc(4.85, 7.0),
        cut_round(
            &[(4.8, 0.62), (4.925, 0.62), (4.925, 0.98), (4.8, 0.98)],
            40,
            [0.0; 3],
            Coat::Blue,
        ),
        cut_round(
            &[(4.8, 0.985), (4.94, 0.985), (4.94, 1.06), (4.8, 1.06)],
            40,
            [0.0; 3],
            Coat::White,
        ),
        cut_round(
            &[(0.0, 0.84), (4.55, 0.84), (4.55, 0.7)],
            32,
            [0.0; 3],
            Coat::Pane,
        ),
        // The fill the water falls through, dark behind the legs.
        cut_round(
            &[(3.7, 0.6), (3.9, FOOT + 0.3), (0.0, FOOT + 0.3)],
            24,
            [0.0; 3],
            Coat::Dark,
        ),
    ];

    // The shell: outside up, over the rim, and down the throat.
    let mut outline: Vec<(f32, f32)> = (0..8)
        .map(|i| {
            let y = FOOT + (RIM - FOOT) * i as f32 / 7.0;
            (shell(y), y)
        })
        .collect();
    outline.extend([
        (shell(RIM) - 0.12, RIM + 0.06),
        (shell(RIM) - 0.26, RIM - 0.05),
    ]);
    outline.extend([(THROAT - 0.25, THROAT_Y), (THROAT - 0.1, THROAT_Y - 3.0)]);
    parts.push(firm(thrown(&outline, 40, [0.0; 3], Coat::Stone)));
    parts.push(band(RIM - 1.25, RIM - 0.45, Coat::Red));
    parts.push(band(RIM - 2.75, RIM - 1.95, Coat::Red));
    parts.push(cut_round(
        &[
            (shell(FOOT) - 0.1, FOOT - 0.06),
            (shell(FOOT) + 0.12, FOOT - 0.06),
            (shell(FOOT) + 0.10, FOOT + 0.24),
            (shell(FOOT) - 0.1, FOOT + 0.26),
        ],
        40,
        [0.0; 3],
        Coat::White,
    ));

    // Its legs, in pairs that lean together.
    const PAIRS: usize = 14;
    for (_, a) in turns(PAIRS) {
        let head = shell(FOOT) - 0.06;
        for lean in [-0.5, 0.5] {
            let foot = a + lean * TAU / PAIRS as f32 * 0.82;
            parts.push(rod(
                [foot.cos() * 4.7, 0.95, foot.sin() * 4.7],
                [a.cos() * head, FOOT + 0.05, a.sin() * head],
                0.10,
                Coat::White,
            ));
        }
    }

    // What it is for, on a plate as tall as a man.
    let y = 8.4;
    parts.extend(plate(
        Picture::Drop,
        1.25,
        [0.0, y, -shell(y) - 0.12],
        id_quat(),
    ));
    for (dx, dy) in [(-0.8, 0.7), (0.8, 0.7), (-0.8, -0.7), (0.8, -0.7)] {
        parts.push(rod(
            [dx * 0.8, y + dy, -THROAT + 0.2],
            [dx, y + dy, -shell(y) - 0.13],
            0.05,
            Coat::Steel,
        ));
    }

    // The ladder: rails that follow the curve, rungs, and a cage of hoops.
    let side = |y: f32, out: f32, z: f32| [shell(y) + out, y, z];
    const STEPS: usize = 7;
    for i in 0..STEPS {
        let at = |k: usize| 1.2 + (RIM + 0.5 - 1.2) * k as f32 / STEPS as f32;
        let (low, high) = (at(i), at(i + 1));
        for z in [-0.24, 0.24] {
            let below = if i == 0 {
                [4.95, low, z]
            } else {
                side(low, 0.22, z)
            };
            parts.push(rod(below, side(high, 0.22, z), 0.032, Coat::Yellow));
        }
        for k in 0..5 {
            let t = (k as f32 + 0.5) / 5.0;
            let y = low + (high - low) * t;
            let foot = if i == 0 { 4.95 } else { shell(low) + 0.22 };
            let x = foot + (shell(high) + 0.22 - foot) * t;
            parts.push(rod([x, y, -0.24], [x, y, 0.24], 0.02, Coat::Yellow));
        }
        if i > 0 {
            let x = shell(low) + 0.52;
            parts.push(hoop([0.36, 0.022], [5, 14], [x, low, 0.0], Coat::Yellow));
            parts.push(rod(
                side(low, -0.1, 0.0),
                side(low, 0.25, 0.0),
                0.03,
                Coat::Steel,
            ));
        }
    }

    // The pump house, and the two pipes that bring the water in.
    let house = [-4.55, 0.0, -3.9];
    let at = |x: f32, y: f32, z: f32| [house[0] + x, y, house[2] + z];
    parts.push(crate::catalogue::items::util::footing(
        2.2,
        2.0,
        [house[0], house[2]],
        7.0,
    ));
    parts.push(firm(slab([2.1, 2.5, 1.9], at(0.0, 1.25, 0.0), Coat::Buff)));
    parts.push(slab([2.16, 0.30, 1.96], at(0.0, 0.17, 0.0), Coat::Steel));
    parts.push(slab([2.15, 0.14, 1.95], at(0.0, 1.94, 0.0), Coat::Oxblood));
    parts.push(firm(slab(
        [2.5, 0.16, 2.3],
        at(0.0, 2.56, 0.0),
        Coat::White,
    )));
    parts.push(slab([2.2, 0.07, 2.0], at(0.0, 2.66, 0.0), Coat::Zinc));
    parts.push(firm(slab(
        [0.86, 1.75, 0.08],
        at(-0.4, 0.94, -0.95),
        Coat::Green,
    )));
    parts.push(collar(
        at(-0.4, 1.4, -0.99),
        [0.0, 0.0, 1.0],
        [0.17, 0.05],
        Coat::NightLamp,
    ));
    parts.push(slab(
        [0.62, 0.66, 0.06],
        at(0.52, 1.42, -0.95),
        Coat::GlassBrick,
    ));
    parts.extend(bracket(at(-0.4, 2.12, -0.95), 0.0, 0.42, None));
    parts.push(cut_round(
        &[(0.20, 0.0), (0.20, 0.62), (0.0, 0.62)],
        12,
        at(0.6, 2.66, 0.4),
        Coat::Steel,
    ));
    for (z, y, coat) in [(-3.55, 1.1, Coat::Red), (-3.05, 1.55, Coat::Blue)] {
        // From the house's side over the basin's wall and up into the shell.
        parts.extend(pipe(
            &[
                [house[0] + 1.0, y, z],
                [-1.6 + 0.5 * (z + 3.55), y, z],
                [-1.6 + 0.5 * (z + 3.55), FOOT + 1.1, z],
            ],
            0.3,
            0.15,
            coat,
        ));
    }
    parts.extend(valve([house[0] + 1.75, 1.1, -3.55], [0.0, 0.0, -1.0], 0.24));

    let mut steam = fx::cooling_steam([0.0, RIM + 0.6, 0.0], 0xC001_5EE0);
    steam.audio = fx::steam_hiss();
    parts.push(steam);
    nest(basin, bind(parts))
}
