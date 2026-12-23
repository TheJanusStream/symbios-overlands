//! Sandbag wall - a low bow of filled sacks (#972). An escalation-Conflict
//! scatter prop.
//!
//! It has stood long enough to be lived with. There were never enough
//! sacks, so some are flour bags and some are pillowcases; one has split,
//! and what blew into it has come up: a tuft of grass and daisies. Somebody
//! left a mug on the top.
//!
//! Each sack sags over the two below it, and the wall bows round whoever is
//! behind it (+Z), so it stands by its own weight.

use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    boss, carried, cushion, cut_round, firm, hoop, jitter, limb, plus, quat_mul, quat_x, quat_y,
    quat_z, tipped, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{EscalationBand, EscalationTier, ThemeArchetype};

use super::coats::{Coat, Dye};
use super::craft::held;

/// The bow's radius, and its middle behind the wall.
const BOW: f32 = 2.15;
/// How high a course lies on the one below, and how long a sack lies.
const COURSE: f32 = 0.152;
const SACK: f32 = 0.475;
/// How many sacks each course has, from the ground up.
const COURSES: [usize; 7] = [5, 4, 5, 4, 5, 4, 2];

pub struct SandbagWall;

impl CatalogueEntry for SandbagWall {
    fn slug(&self) -> &'static str {
        "sandbag_wall"
    }
    fn name(&self) -> &'static str {
        "Sandbag Wall"
    }
    fn description(&self) -> &'static str {
        "Sacks and stuffed pillowcases in a low bow, with daisies out of the one that split."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        super::all_themes()
    }
    fn escalation_band(&self) -> EscalationBand {
        EscalationBand::only(EscalationTier::Conflict)
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.5,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// A place along the bow: `along` it from the middle, `out` before its line.
fn on_bow(along: f32, out: f32, y: f32) -> ([f32; 3], f32) {
    let a = along / BOW;
    let (s, c) = a.sin_cos();
    ([(BOW + out) * s, y, 0.05 + BOW - (BOW + out) * c], a)
}

fn build_tree() -> Generator {
    let mut parts = Vec::new();
    let mut n = 0;
    for (row, count) in COURSES.into_iter().enumerate() {
        // The upper courses keep to the left: the wall steps down.
        let shift = if row + 1 == COURSES.len() { -0.44 } else { 0.0 };
        for i in 0..count {
            let along = (i as f32 - (count - 1) as f32 / 2.0) * SACK + shift;
            let y = 0.070 + COURSE * row as f32 + 0.007 * jitter(n, 3);
            let (at, turn) = on_bow(along, 0.012 * jitter(n, 4), y);
            let coat = match n {
                3 | 11 | 25 => Coat::Weave(Dye::Linen),
                16 => Coat::Weave(Dye::Indigo),
                21 => Coat::Weave(Dye::Sage),
                _ => Coat::Burlap([1.06, 0.76, 0.92][(n * 5 + row) % 3]),
            };
            let plump = 1.0 + 0.05 * jitter(n, 5);
            let sack = cushion(
                [SACK * 0.535, 0.092 * plump, 0.178],
                [0.84, 0.60],
                [7, 12],
                at,
                coat,
            );
            let lie = quat_mul(
                quat_y(-turn + 0.05 * jitter(n, 6)),
                quat_z(0.05 * jitter(n, 7)),
            );
            if n == 2 {
                // The middle sack lies straight: everything stands on it.
                parts.insert(0, firm(sack));
            } else {
                parts.push(firm(tipped(sack, lie)));
            }
            // Where it is tied off, to one side or the other.
            if [1, 9, 13, 18, 22, 27].contains(&n) {
                let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                let (tie, _) = on_bow(along + side * 0.10, 0.176, y + 0.010);
                parts.extend(carried(
                    vec![
                        limb(
                            &[
                                [0.0, 0.0, 0.02, 0.030],
                                [0.0, 0.004, -0.018, 0.015],
                                [0.0, -0.012, -0.055, 0.032],
                            ],
                            [7, 2],
                            coat,
                        ),
                        tipped(
                            hoop([0.017, 0.010], [4, 8], [0.0, 0.004, -0.018], Coat::Rope),
                            upright(),
                        ),
                    ],
                    tie,
                    quat_y(-turn),
                    1.0,
                ));
            }
            n += 1;
        }
    }
    // The split sack, on the low end of the wall: earth, and what came up.
    let top = 0.070 + COURSE * 5.0 + 0.082;
    let (split, turn) = on_bow(SACK * 1.5 - 0.02, 0.0, top);
    parts.push(tipped(
        boss(
            [0.135, 0.030, 0.070],
            [5, 12],
            split,
            crate::catalogue::items::util::soil(),
        ),
        quat_y(-turn),
    ));
    let mut bed = Garden::new(9);
    for (i, (x, z, size)) in [
        (-0.085, 0.010, 0.27),
        (-0.030, -0.020, 0.34),
        (0.035, 0.015, 0.30),
        (0.090, -0.008, 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        bed = bed.with(
            Plant::Tuft(size),
            plus(split, [x, 0.012, z]),
            i as f32 * 83.0,
        );
    }
    parts.push(bed.grown());
    // The mug.
    let (at, _) = on_bow(-0.225, 0.02, 0.070 + COURSE * 6.0 + 0.086);
    parts.extend(carried(
        vec![
            cut_round(
                &[
                    (0.0, 0.0),
                    (0.040, 0.0),
                    (0.043, 0.088),
                    (0.037, 0.088),
                    (0.035, 0.058),
                    (0.0, 0.058),
                ],
                12,
                [0.0; 3],
                Coat::Glaze([0.70, 0.68, 0.60]),
            ),
            tipped(
                hoop(
                    [0.025, 0.010],
                    [5, 9],
                    [0.047, 0.046, 0.0],
                    Coat::Glaze([0.70, 0.68, 0.60]),
                ),
                upright(),
            ),
        ],
        at,
        quat_mul(quat_y(0.5), quat_x(0.03)),
        1.0,
    ));
    let root = parts.remove(0);
    held(root, [0.60, 0.24], [0.0, 0.05], parts)
}
