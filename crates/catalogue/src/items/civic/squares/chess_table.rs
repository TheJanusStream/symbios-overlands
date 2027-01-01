//! The chess table (#2162) - a stone table in the shade with a board let
//! into its top, two stone stools, and a game that was left at the thirtieth
//! move. Whoever sits down may go on with it.
//!
//! The men are turned of a few drums each, all in one drawing with the
//! board. Two taken pawns stand beside it.
//!
//! One of the black rooks is long lost. A snail is standing in.

use std::f32::consts::FRAC_PI_2;

use crate::items::util::{
    assemble, cut_round, firm, quat_mul, quat_x, quat_y, quat_z, seat, tipped, worn,
};
use crate::making::tight::tight;
use crate::making::wrought::Wrought;
use crate::pds::Generator;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::super::coats::{Coat, Wood};
use super::super::life;
use super::coats::Finish;

/// The table's top, half its width, and the face of the board in it.
const TOP: f32 = 0.740;
const HALF: f32 = 0.390;
const BOARD: f32 = TOP + 0.0080;
/// A square of the board.
const SQUARE: f32 = 0.058;
/// The stools.
const PERCH: f32 = 0.450;
const STOOL_X: f32 = 0.640;

const WHITE: Finish = Finish::Of(Coat::Plain(Wood::New));
const BLACK: Finish = Finish::Of(Coat::Dark);

pub struct ChessTable;

impl CatalogueEntry for ChessTable {
    fn slug(&self) -> &'static str {
        "square_chess_table"
    }
    fn name(&self) -> &'static str {
        "Chess Table"
    }
    fn description(&self) -> &'static str {
        "A board let into stone, two stools, a game half played and a snail for a rook."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Yard
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.9,
            min_spawn_dist: 0.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Man {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

/// One man on the origin, a knight looking along +X.
fn man(kind: Man, coat: Finish) -> Wrought<Finish> {
    let mut piece = Wrought::new();
    let level = quat_y(0.0);
    let over = quat_x(std::f32::consts::PI);
    // The foot and the waist, as high as the man is important.
    let waist = match kind {
        Man::King => 0.056,
        Man::Queen => 0.052,
        Man::Bishop => 0.040,
        Man::Rook => 0.030,
        Man::Knight => 0.022,
        Man::Pawn => 0.026,
    };
    piece.drum(coat, [0.021, 0.009], [0.0, 0.0045, 0.0], level, 0.15);
    piece.drum(
        coat,
        [0.015, waist],
        [0.0, 0.007 + waist / 2.0, 0.0],
        level,
        0.45,
    );
    let y = 0.005 + waist;
    match kind {
        Man::King => {
            piece.drum(coat, [0.016, 0.018], [0.0, y + 0.009, 0.0], over, 0.40);
            piece.block(coat, [0.005, 0.020, 0.005], [0.0, y + 0.026, 0.0]);
            piece.block(coat, [0.005, 0.005, 0.016], [0.0, y + 0.028, 0.0]);
        }
        Man::Queen => {
            piece.drum(coat, [0.017, 0.016], [0.0, y + 0.008, 0.0], over, 0.45);
            piece.drum(coat, [0.011, 0.010], [0.0, y + 0.020, 0.0], level, 0.60);
        }
        Man::Bishop => {
            piece.drum(coat, [0.013, 0.006], [0.0, y, 0.0], level, 0.0);
            piece.drum(coat, [0.012, 0.024], [0.0, y + 0.014, 0.0], level, 0.85);
        }
        Man::Rook => {
            piece.drum(coat, [0.016, 0.016], [0.0, y + 0.007, 0.0], level, 0.0);
        }
        Man::Knight => {
            // The neck leans forward, the head looks down it.
            piece.block_turned(
                coat,
                [0.017, 0.034, 0.013],
                [0.000, y + 0.010, 0.0],
                quat_z(-0.18),
            );
            piece.block_turned(
                coat,
                [0.030, 0.014, 0.012],
                [0.010, y + 0.022, 0.0],
                quat_z(-0.45),
            );
        }
        Man::Pawn => {
            piece.drum(coat, [0.012, 0.016], [0.0, y + 0.005, 0.0], level, 0.35);
        }
    }
    piece
}

/// Where a square's middle is: White sits at -X and has the first rank.
fn square([file, rank]: [usize; 2]) -> [f32; 3] {
    let at = |n: usize| (n as f32 - 3.5) * SQUARE;
    [at(rank), BOARD, at(file)]
}

/// The board, and the game on it.
fn game() -> Wrought<Finish> {
    let mut all = Wrought::new();
    all.block(BLACK, [0.500, 0.006, 0.500], [0.0, TOP, 0.0]);
    all.block(
        Finish::Of(Coat::Paper),
        [8.0 * SQUARE - 0.002, 0.006, 8.0 * SQUARE - 0.002],
        [0.0, TOP + 0.0018, 0.0],
    );
    let mut field = Wrought::new();
    field.block(BLACK, [SQUARE, 0.006, SQUARE], [0.0, TOP + 0.0050, 0.0]);
    let mut rank = Wrought::new();
    for i in 0..4 {
        rank.set(&field, [0.0, 0.0, 2.0 * SQUARE * i as f32], quat_y(0.0));
    }
    for i in 0..8 {
        let [x, _, z] = square([i % 2, i]);
        all.set(&rank, [x, 0.0, z], quat_y(0.0));
    }

    // White has castled and attacks on the king's side; Black holds.
    let white: &[(Man, &[[usize; 2]])] = &[
        (Man::King, &[[6, 0]]),
        (Man::Queen, &[[3, 2]]),
        (Man::Rook, &[[4, 0]]),
        (Man::Bishop, &[[2, 3]]),
        (Man::Knight, &[[5, 2]]),
        (Man::Pawn, &[[5, 1], [6, 1], [7, 2], [4, 3]]),
    ];
    let black: &[(Man, &[[usize; 2]])] = &[
        (Man::King, &[[6, 7]]),
        (Man::Queen, &[[4, 6]]),
        (Man::Knight, &[[5, 5]]),
        (Man::Bishop, &[[3, 5]]),
        (Man::Pawn, &[[5, 6], [6, 6], [7, 5], [4, 4]]),
    ];
    for (men, coat, turn) in [(white, WHITE, 0.0), (black, BLACK, 2.0 * FRAC_PI_2)] {
        for (kind, places) in men {
            let drawn = man(*kind, coat);
            for (i, place) in places.iter().enumerate() {
                // No hand sets a man down quite in the middle.
                let [x, y, z] = square(*place);
                let off = 0.006 * ((place[0] * 3 + place[1] * 5 + i) % 3) as f32 - 0.006;
                all.set(
                    &drawn,
                    [x + off, y, z - off * 0.7],
                    quat_y(turn + off * 20.0),
                );
            }
        }
    }
    // What is off the board stands beside it.
    let taken = man(Man::Pawn, BLACK);
    all.set(&taken, [-0.120, TOP, -0.300], quat_y(0.0));
    all.set(&taken, [-0.172, TOP, -0.312], quat_y(0.0));
    let lies = quat_mul(quat_y(0.6), quat_z(FRAC_PI_2 + 0.06));
    all.set(&man(Man::Pawn, WHITE), [0.140, TOP + 0.020, 0.310], lies);
    all
}

fn stool(side: f32) -> Vec<Generator> {
    let at = [side * STOOL_X, 0.0, 0.0];
    vec![
        firm(cut_round(
            &[
                (0.0, -0.300),
                (0.150, -0.300),
                (0.150, 0.030),
                (0.115, 0.080),
                (0.115, 0.330),
                (0.185, 0.385),
                (0.185, PERCH - 0.012),
                (0.170, PERCH),
                (0.0, PERCH),
            ],
            16,
            at,
            Finish::Granite,
        )),
        tipped(seat([at[0], PERCH, 0.0], 1), quat_y(side * FRAC_PI_2)),
    ]
}

fn build_tree() -> Generator {
    let mut parts = vec![
        firm(worn(
            [2.0 * HALF, 0.075, 2.0 * HALF],
            0.014,
            [0.0, TOP - 0.0375, 0.0],
            Finish::Granite,
        )),
        firm(cut_round(
            &[
                (0.0, -0.300),
                (0.270, -0.300),
                (0.270, 0.060),
                (0.235, 0.095),
                (0.150, 0.125),
                (0.135, 0.560),
                (0.300, 0.675),
                (0.0, 0.680),
            ],
            8,
            [0.0; 3],
            Finish::Granite,
        )),
    ];
    parts.extend(stool(-1.0));
    parts.extend(stool(1.0));
    parts.push(tight(game().here()));
    let [x, y, z] = square([3, 7]);
    parts.extend(life::snail([x, y, z], 1.9, 0.052));
    assemble(parts)
}
