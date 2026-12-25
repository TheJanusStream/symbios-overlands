//! Message Board (#2084): a sheet of paper under a little roof, between two
//! oak posts, big enough to be read from the other side of a square. What
//! stands on the sheet is for its owner to write.

use crate::catalogue::items::util::{assemble, boss, firm, id_quat, quat_x, slab, tipped, worn};
use crate::catalogue::{CatalogueEntry, Footprint};
use crate::pds::Generator;
use crate::pds::sign_words::SignWords;

use super::coats::{Coat, Wood};
use super::words::{PROUD, Under, panel};

/// The back board's size and the height of its middle.
const BOARD: [f32; 2] = [1.70, 1.05];
const MIDDLE: f32 = 1.45;
const THICK: f32 = 0.04;
/// The posts': where they stand, how wide and how high.
const POST_X: f32 = 0.92;
const POST: f32 = 0.13;
const HIGH: f32 = 2.12;
/// The paper's size.
const PAPER: [f32; 2] = [1.46, 0.84];

pub struct MessageBoard;

impl CatalogueEntry for MessageBoard {
    fn slug(&self) -> &'static str {
        "message_board"
    }
    fn name(&self) -> &'static str {
        "Message Board"
    }
    fn description(&self) -> &'static str {
        "A big sheet of paper under a small roof, to say anything on: a welcome, a rule, a story."
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.3,
            min_spawn_dist: 6.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        message_board()
    }
}

fn message_board() -> Generator {
    let face = -THICK / 2.0;
    let mut parts = vec![firm(slab(
        [BOARD[0], BOARD[1], THICK],
        [0.0, MIDDLE, 0.0],
        Coat::Boards(Wood::Oak, 0.175),
    ))];
    for side in [-1.0_f32, 1.0] {
        parts.push(firm(worn(
            [POST, HIGH + 0.5, POST],
            0.016,
            [side * POST_X, (HIGH - 0.5) / 2.0, 0.0],
            Coat::Plain(Wood::Oak),
        )));
        parts.push(worn(
            [POST + 0.09, 0.62, POST + 0.09],
            0.02,
            [side * POST_X, -0.19, 0.0],
            Coat::Stone,
        ));
        // The roof, two boards that meet over the posts and rest on their
        // edges, one a finger longer:
        // cut alike, their ends would lie in one face.
        parts.push(firm(tipped(
            slab(
                [2.0 * POST_X + 0.42 + side * 0.008, 0.036, 0.36],
                [0.0, HIGH - 0.035, side * 0.145],
                Coat::Boards(Wood::Grey, 0.12),
            ),
            quat_x(side * 0.52),
        )));
    }
    // Under the board and over it, a rail from post to post.
    for up in [-1.0_f32, 1.0] {
        parts.push(slab(
            [2.0 * POST_X, 0.075, 0.075],
            [0.0, MIDDLE + up * (BOARD[1] / 2.0 + 0.03), 0.0],
            Coat::Plain(Wood::Oak),
        ));
    }
    parts.push(panel(
        SignWords::new("Welcome!\nCome in and look around."),
        PAPER,
        Under::Sheet([0.90, 0.86, 0.75]),
        [0.0, MIDDLE, face - PROUD],
        id_quat(),
    ));
    for x in [-1.0_f32, 1.0] {
        for y in [-1.0_f32, 1.0] {
            parts.push(boss(
                [0.016, 0.016, 0.010],
                [5, 10],
                [
                    x * (PAPER[0] / 2.0 - 0.035),
                    MIDDLE + y * (PAPER[1] / 2.0 - 0.035),
                    face - PROUD,
                ],
                Coat::Bronze,
            ));
        }
    }
    assemble(parts)
}
