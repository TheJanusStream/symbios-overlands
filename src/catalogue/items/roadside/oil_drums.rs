//! Oil Drums - a poor Roadside prop. Two old drums somebody has made a place
//! of: one is a table with a game of draughts in bottle caps on it, a crate
//! and a tyre to sit on; out of the other, painted once in mint, grows a
//! saguaro in flower.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    bind, cut_round, drum, firm, hoop, id_quat, nest, quat_y, slab, tipped,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::desert;
use super::signs::Pen;

pub struct OilDrums;

impl CatalogueEntry for OilDrums {
    fn slug(&self) -> &'static str {
        "oil_drums"
    }
    fn name(&self) -> &'static str {
        "Oil Drums"
    }
    fn description(&self) -> &'static str {
        "Rusty drums put to use: a table with a game of draughts in bottle caps, a planter for a saguaro."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_POOR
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

fn build_tree() -> Generator {
    let table = [-0.32, 0.0, -0.10];
    let mut parts = barrel(
        [0.52, 0.0, 0.36],
        Coat::Faded([0.30, 0.47, 0.38]),
        Some(Coat::Faded(coats::CREAM)),
    );
    parts.extend(desert::set_down(
        desert::saguaro(1.05, &[(2.9, 0.30, 0.74), (0.3, 0.42, 0.88)]),
        [0.52, 0.80, 0.36],
    ));
    parts.push(drum(0.262, 0.05, 20, [0.52, 0.835, 0.36], Coat::DustFlat));
    parts.push(draughts([table[0], 0.90, table[2]]));
    // A tyre on a tyre, and a crate on its end.
    for (y, turn, thick) in [(0.105, 0.0, 0.105), (0.305, 0.5, 0.100)] {
        let tyre = hoop([0.235, thick], [10, 22], [-0.98, y, 0.22], Coat::Rubber);
        parts.push(firm(tipped(tyre, quat_y(turn))));
    }
    parts.push(crate_seat([0.12, 0.0, -0.74]));
    parts.push(firm(tipped(
        slab([0.29, 0.43, 0.29], [0.12, 0.222, -0.74], Coat::Dark),
        quat_y(-0.3),
    )));
    parts.push(desert::drift([0.62, 0.12, 0.34], [0.42, 0.0, 0.52], 0.3));
    parts.push(desert::drift([0.45, 0.08, 0.26], [-0.50, 0.0, 0.20], -0.2));
    parts.extend(desert::set_down(desert::tuft(0.30, 5), [0.92, 0.02, 0.12]));
    let mut drums = barrel(table, Coat::Rust, Some(Coat::Faded([0.42, 0.07, 0.05])));
    let root = drums.remove(0);
    parts.extend(drums);
    nest(root, bind(parts))
}

/// A drum on its foot at `at`, two rolled hoops round it; `band` is what is
/// left of the paint between them. The first part is its body.
fn barrel(at: [f32; 3], coat: Coat, band: Option<Coat>) -> Vec<Generator> {
    const R: f32 = 0.29;
    let mut parts = vec![firm(cut_round(
        &[
            (0.0, 0.0),
            (R, 0.0),
            (R, 0.27),
            (R + 0.014, 0.29),
            (R, 0.31),
            (R, 0.57),
            (R + 0.014, 0.59),
            (R, 0.61),
            (R, 0.86),
            (R + 0.010, 0.875),
            (R - 0.012, 0.88),
            (R - 0.016, 0.85),
            (0.0, 0.85),
        ],
        24,
        at,
        coat,
    ))];
    if let Some(band) = band {
        let [x, y, z] = at;
        let r = R + 0.005;
        parts.push(cut_round(
            &[(0.0, 0.33), (r, 0.33), (r, 0.55), (0.0, 0.55)],
            24,
            [x, y, z],
            band,
        ));
    }
    parts
}

/// The board and the game on it.
fn draughts(at: [f32; 3]) -> Generator {
    let mut pen = Pen::new();
    pen.block(Coat::Board, [0.60, 0.035, 0.60], [0.0, -0.012, 0.0]);
    const CELL: f32 = 0.062;
    let place = |i: usize| (i as f32 - 3.5) * CELL;
    pen.block(
        Coat::Faded(coats::CREAM),
        [8.3 * CELL, 0.010, 8.3 * CELL],
        [0.0, 0.009, 0.0],
    );
    let mut row = Pen::new();
    for i in 0..4 {
        row.block(
            Coat::Faded([0.33, 0.045, 0.035]),
            [CELL, 0.006, CELL],
            [place(2 * i), 0.0, 0.0],
        );
    }
    for z in 0..8 {
        pen.set(&row, [CELL * (z % 2) as f32, 0.015, place(z)], id_quat());
    }
    let up = |x: f32, z: f32| ([x, 0.018, z], [x, 0.030, z]);
    for (i, &(x, z)) in [
        (1, 0),
        (3, 0),
        (4, 1),
        (2, 3),
        (5, 2),
        (3, 4),
        (6, 5),
        (5, 6),
        (1, 6),
        (2, 7),
    ]
    .iter()
    .enumerate()
    {
        let (a, b) = up(place(x), place(z));
        let coat = if i < 5 { Coat::Chrome } else { Coat::Amber };
        pen.rod(coat, a, b, 0.023, 0.15);
    }
    // Whoever sat here has left a bottle.
    let glass = Coat::Paint([0.30, 0.10, 0.02]);
    pen.rod(glass, [0.26, 0.0, 0.16], [0.26, 0.14, 0.16], 0.030, 0.0);
    pen.rod(glass, [0.26, 0.14, 0.16], [0.26, 0.23, 0.16], 0.030, 0.6);
    pen.part(at, quat_y(0.25))
}

/// A fruit crate on its end: slats round a dark hollow.
fn crate_seat(at: [f32; 3]) -> Generator {
    let mut side = Pen::new();
    for (i, y) in [0.045, 0.155, 0.265, 0.375].into_iter().enumerate() {
        let coat = [Coat::Board, Coat::Faded([0.52, 0.25, 0.10])][usize::from(i == 2)];
        side.block(
            coat,
            [0.37 - 0.004 * (i % 2) as f32, 0.085, 0.016],
            [0.0, y, 0.163],
        );
    }
    for x in [-0.185, 0.185] {
        side.block(Coat::Board, [0.032, 0.45, 0.032], [x, 0.225, 0.158]);
    }
    let mut pen = Pen::new();
    for i in 0..4 {
        pen.set(
            &side,
            [0.0, -0.001 * i as f32, 0.0],
            quat_y(PI / 2.0 * i as f32),
        );
    }
    for x in [-0.12, 0.0, 0.12] {
        pen.block(Coat::Board, [0.108, 0.018, 0.37], [x, 0.459, 0.0]);
    }
    pen.part(at, quat_y(-0.3))
}
