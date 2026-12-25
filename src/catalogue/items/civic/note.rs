//! Note (#2084): a sheet of paper on a small slanted desk at a hand's
//! height, for something said to whoever stops here - who planted this bed,
//! what the house was, a thank-you. Its words are its owner's.

use crate::catalogue::items::util::{assemble, boss, firm, quat_x, slab, tipped, worn};
use crate::catalogue::{CatalogueEntry, Footprint};
use crate::pds::Generator;
use crate::pds::sign_words::{SignWords, WordsAlign};

use super::coats::{Coat, Wood};
use super::words::{PROUD, Under, panel};

/// The desk: its size, the height of its middle, and how far it leans back
/// from upright (radians).
const DESK: [f32; 2] = [0.46, 0.34];
const THICK: f32 = 0.026;
const MIDDLE: f32 = 1.02;
const LEAN: f32 = 0.75;
/// The sheet.
const PAPER: [f32; 2] = [0.40, 0.28];

pub struct PaperNote;

impl CatalogueEntry for PaperNote {
    fn slug(&self) -> &'static str {
        "paper_note"
    }
    fn name(&self) -> &'static str {
        "Note"
    }
    fn description(&self) -> &'static str {
        "A sheet of paper on a little stand, to tell something to whoever stops and reads it."
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.5,
            min_spawn_dist: 6.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        paper_note()
    }
}

/// The point `out` before the desk's middle and `up` along its slope.
fn on_desk(x: f32, up: f32, out: f32) -> [f32; 3] {
    let (sin, cos) = LEAN.sin_cos();
    [x, MIDDLE + up * cos + out * sin, up * sin - out * cos]
}

fn paper_note() -> Generator {
    let lean = quat_x(LEAN);
    let mut parts = vec![
        firm(worn(
            [0.07, MIDDLE + 0.40, 0.07],
            0.010,
            [0.0, (MIDDLE - 0.42) / 2.0, 0.012],
            Coat::Plain(Wood::Oak),
        )),
        worn([0.24, 0.50, 0.24], 0.024, [0.0, -0.205, 0.012], Coat::Stone),
        firm(tipped(
            slab(
                [DESK[0], DESK[1], THICK],
                [0.0, MIDDLE, 0.0],
                Coat::Boards(Wood::Oak, 0.115),
            ),
            lean,
        )),
        // The lip that would hold a pencil.
        tipped(
            slab(
                [DESK[0], 0.022, 0.030],
                on_desk(0.0, -DESK[1] / 2.0 - 0.008, THICK / 2.0 + 0.004),
                Coat::Plain(Wood::Oak),
            ),
            lean,
        ),
        panel(
            SignWords {
                align: WordsAlign::Left,
                ..SignWords::new("I made this place for you.\nStay as long as you like.")
            },
            PAPER,
            Under::Sheet([0.90, 0.86, 0.75]),
            on_desk(0.0, 0.004, THICK / 2.0 + PROUD),
            lean,
        ),
    ];
    for x in [-1.0_f32, 1.0] {
        parts.push(tipped(
            boss(
                [0.01, 0.01, 0.01],
                [5, 10],
                on_desk(x * 0.182, 0.126, THICK / 2.0 + PROUD - 0.005),
                Coat::Bronze,
            ),
            lean,
        ));
    }
    assemble(parts)
}
