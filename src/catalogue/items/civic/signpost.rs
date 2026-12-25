//! Signpost (#2084): an oak post in a collar of stones, and on it two boards
//! sawn to a point, one each way, that say what their owner writes on them.
//!
//! The letters are painted on the wood itself, pale on dark, so that they are
//! read with the sun on them and in their own shade.

use std::f32::consts::FRAC_PI_4;

use crate::catalogue::items::util::{assemble, boss, firm, id_quat, quat_z, slab, tipped, worn};
use crate::catalogue::{CatalogueEntry, Footprint};
use crate::pds::Generator;
use crate::pds::sign_words::SignWords;

use super::coats::{Coat, Wood};
use super::words::{PROUD, Under, panel};

/// The post's width and how high it stands over the ground.
const POST: f32 = 0.11;
const HIGH: f32 = 2.25;
/// A board: how long its straight part is, how high and how thick.
const LONG: f32 = 1.02;
const WIDE: f32 = 0.27;
const THICK: f32 = 0.034;
/// The letters' paint.
const PAINT: [u8; 3] = [0xf6, 0xec, 0xd4];
/// How much thinner its point is than itself, so the two never share a face.
const STEP: f32 = 0.006;

pub struct Signpost;

impl CatalogueEntry for Signpost {
    fn slug(&self) -> &'static str {
        "signpost"
    }
    fn name(&self) -> &'static str {
        "Signpost"
    }
    fn description(&self) -> &'static str {
        "An oak post with two pointed boards, one each way. Write on them where they lead."
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.0,
            min_spawn_dist: 6.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        signpost()
    }
}

fn signpost() -> Generator {
    let mut parts = vec![
        firm(worn(
            [POST, HIGH + 0.5, POST],
            0.014,
            [0.0, (HIGH - 0.5) / 2.0, 0.0],
            Coat::Plain(Wood::Oak),
        )),
        boss(
            [POST * 0.62, 0.05, POST * 0.62],
            [6, 12],
            [0.0, HIGH, 0.0],
            Coat::Iron,
        ),
    ];
    for (turn, out, size) in [
        (0.3_f32, 0.15, 0.105),
        (1.6, 0.14, 0.085),
        (2.7, 0.16, 0.110),
        (3.9, 0.14, 0.090),
        (5.2, 0.15, 0.100),
    ] {
        parts.push(boss(
            [size, size * 0.62, size * 0.9],
            [6, 9],
            [out * turn.cos(), 0.01, out * turn.sin()],
            Coat::Rock,
        ));
    }
    parts.extend(board("The village", 1.0, 1.88));
    parts.extend(board("The sea", -1.0, 1.53));
    assemble(parts)
}

/// One board on the front of the post, at height `y`, its point to the
/// `side` a reader sees it on: 1 for their right.
fn board(text: &str, side: f32, y: f32) -> Vec<Generator> {
    // A reader in front looks along +Z, so their right is -X.
    let point = -side;
    let z = -(POST + THICK) / 2.0;
    let x = point * 0.16;
    let end = x + point * LONG / 2.0;
    // A square stood on its corner, as high as the board: half of it is the
    // point, and the other half is inside the board.
    let square = WIDE / std::f32::consts::SQRT_2;
    let mut parts = vec![
        firm(slab(
            [LONG, WIDE, THICK],
            [x, y, z],
            Coat::Boards(Wood::Oak, WIDE * 1.4),
        )),
        tipped(
            slab(
                [square, square, THICK - STEP],
                [end, y, z],
                Coat::Plain(Wood::Oak),
            ),
            quat_z(FRAC_PI_4),
        ),
        panel(
            SignWords {
                ink: PAINT,
                ..SignWords::new(text)
            },
            [LONG * 0.96, WIDE * 0.88],
            Under::Nothing([0.36, 0.22, 0.11]),
            [x, y, z - THICK / 2.0 - PROUD],
            id_quat(),
        ),
    ];
    // Two nails, clear of the words.
    for up in [-1.0_f32, 1.0] {
        parts.push(boss(
            [0.01, 0.01, 0.01],
            [4, 8],
            [0.0, y + up * WIDE * 0.455, z - THICK / 2.0 + 0.004],
            Coat::Iron,
        ));
    }
    parts
}
