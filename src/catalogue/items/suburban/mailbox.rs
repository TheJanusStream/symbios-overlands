//! A mailbox with a character: a dachshund. The box is his body, the door
//! behind his collar opens at the front, and his tail is the flag. He stands
//! on a turned post in a ring of stones and marigolds, today's letter still
//! in his mouth. His nose points to the street, `-Z`.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    bind, boss, cushion, cut_round, firm, hoop, jitter, limb, nest, quat_mul, quat_x, quat_z,
    round, slab, thrown, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;

pub struct Mailbox;

impl CatalogueEntry for Mailbox {
    fn slug(&self) -> &'static str {
        "mailbox"
    }
    fn name(&self) -> &'static str {
        "Mailbox"
    }
    fn description(&self) -> &'static str {
        "A dachshund for a mailbox: his long back is the box, his tail the flag, and a letter is in his mouth."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 0.8,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FUR: Coat = Coat::Paint([0.55, 0.155, 0.045]);
const EARS: Coat = Coat::Paint([0.17, 0.055, 0.025]);
/// The board he stands on, and the middle of his back.
const BOARD: f32 = 0.98;
const BACK: f32 = 1.22;

fn build_tree() -> Generator {
    let post = firm(thrown(
        &[
            (0.0, 0.0),
            (0.085, 0.0),
            (0.085, 0.30),
            (0.06, 0.36),
            (0.05, 0.62),
            (0.075, 0.70),
            (0.05, 0.76),
            (0.055, 0.90),
            (0.10, 0.96),
            (0.0, 0.97),
        ],
        12,
        [0.0; 3],
        Coat::White,
    ));
    let mut parts = vec![
        firm(worn(
            [0.30, 0.045, 0.74],
            0.015,
            [0.0, BOARD, 0.0],
            Coat::White,
        )),
        // The box: a long back, a white belly, a collar with its tag.
        firm(cushion(
            [0.135, 0.14, 0.36],
            [0.75, 0.55],
            [12, 20],
            [0.0, BACK, 0.02],
            FUR,
        )),
        tipped(
            hoop(
                [0.122, 0.022],
                [6, 18],
                [0.0, BACK + 0.005, -0.315],
                Coat::Turquoise,
            ),
            quat_x(FRAC_PI_2),
        ),
        tipped(
            cut_round(
                &[(0.0, -0.008), (0.032, -0.008), (0.032, 0.008), (0.0, 0.008)],
                10,
                [0.0, BACK - 0.145, -0.33],
                Coat::Lemon,
            ),
            quat_x(FRAC_PI_2),
        ),
        // Neck, skull and the long nose.
        limb(
            &[
                [0.0, BACK + 0.01, -0.28, 0.105],
                [0.0, BACK + 0.12, -0.39, 0.088],
                [0.0, BACK + 0.20, -0.45, 0.098],
                [0.0, BACK + 0.185, -0.54, 0.066],
                [0.0, BACK + 0.15, -0.65, 0.043],
                [0.0, BACK + 0.14, -0.70, 0.030],
            ],
            [10, 3],
            FUR,
        ),
        boss(
            [0.030, 0.026, 0.026],
            [6, 10],
            [0.0, BACK + 0.165, -0.715],
            Coat::Dark,
        ),
        // The letter between his teeth, its stamp showing.
        tipped(
            slab(
                [0.24, 0.15, 0.012],
                [0.0, BACK + 0.085, -0.635],
                Coat::White,
            ),
            quat_x(0.25),
        ),
        tipped(
            slab(
                [0.036, 0.042, 0.016],
                [-0.085, BACK + 0.115, -0.645],
                Coat::Tangerine,
            ),
            quat_x(0.25),
        ),
        // The tail that is the flag: up, for there is post.
        limb(
            &[
                [0.0, BACK + 0.05, 0.34, 0.040],
                [0.0, BACK + 0.13, 0.42, 0.028],
                [0.0, BACK + 0.27, 0.44, 0.020],
                [0.0, BACK + 0.42, 0.40, 0.012],
            ],
            [8, 3],
            FUR,
        ),
        slab(
            [0.015, 0.13, 0.20],
            [0.0, BACK + 0.36, 0.535],
            Coat::Tangerine,
        ),
    ];
    for s in [-1.0, 1.0] {
        let ear = boss(
            [0.022, 0.105, 0.058],
            [8, 10],
            [s * 0.104, BACK + 0.145, -0.43],
            EARS,
        );
        parts.push(tipped(ear, quat_mul(quat_z(s * 0.18), quat_x(0.25))));
        parts.push(boss(
            [0.021, 0.026, 0.018],
            [6, 8],
            [s * 0.052, BACK + 0.245, -0.515],
            Coat::White,
        ));
        parts.push(boss(
            [0.012, 0.016, 0.012],
            [6, 8],
            [s * 0.056, BACK + 0.247, -0.529],
            Coat::Dark,
        ));
        for z in [-0.22, 0.25] {
            parts.push(limb(
                &[
                    [s * 0.075, BACK - 0.07, z, 0.045],
                    [s * 0.085, BOARD + 0.05, z, 0.030],
                    [s * 0.085, BOARD + 0.035, z - 0.045, 0.030],
                ],
                [8, 2],
                FUR,
            ));
        }
    }
    parts.extend(bed());
    nest(post, bind(parts))
}

/// A ring of stones round his post, marigolds in it.
fn bed() -> Vec<Generator> {
    let mut parts = vec![boss(
        [0.27, 0.13, 0.27],
        [6, 14],
        [0.0, 0.02, 0.0],
        Coat::Box,
    )];
    for (i, turn) in turns(9) {
        let [x, _, z] = round(turn, 0.33, 0.0);
        let big = 0.075 + 0.015 * jitter(i, 1);
        parts.push(firm(cushion(
            [big, 0.06, big],
            [0.8; 2],
            [5, 8],
            [x, 0.045, z],
            Coat::Stone,
        )));
    }
    for (i, turn) in turns(7) {
        let out = 0.17 + 0.03 * jitter(i, 2);
        let [x, _, z] = round(turn + 0.3, out, 0.0);
        // On the green, which is a ball of 27 by 13 cm.
        let y = 0.035 + 0.13 * (1.0 - (out / 0.27).powi(2)).sqrt();
        let coat = [Coat::Tangerine, Coat::Lemon][i % 2];
        parts.push(boss([0.042, 0.032, 0.042], [5, 8], [x, y, z], coat));
    }
    parts
}
