//! Owner Trophy - a family monument for Sports-and-Rec worlds (#1796).
//!
//! The cup the club has won, on show: a round white column on two steps
//! carries a tall gold cup, a dancer on its lid, its handles curled like
//! ribbons. On the column's face hangs a medal in a wreath of laurel, and
//! its disc is the room owner's portrait; four ribbons fall from the cup's
//! foot down either side of it. Two uplighters at the foot light the cup at
//! dusk.
//!
//! See [`civic::monument`](crate::catalogue::items::civic::monument) for the
//! rules this family shares.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::civic::marble;
use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::sports_rec::coats::{BANDS, Coat};
use crate::catalogue::items::sports_rec::figures::Figure;
use crate::catalogue::items::util::{
    attach, bind, blade, carried, cut_round, disc, drum, firm, footing_disc, hoop, id_quat, limb,
    nest, pfp_panel, planted, quat_y, quat_z, slab, thrown, tipped, upright,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

const PANEL: f32 = 1.36;
/// The medal's middle, the column's radius and its top.
const MEDAL_Y: f32 = 2.02;
const COLUMN_R: f32 = 0.92;
const COLUMN_TOP: f32 = 3.42;
const STEP: f32 = 0.46;
const CLEARANCE: f32 = 2.7;
const WHITE_MARBLE: [f32; 3] = [0.84, 0.85, 0.86];

pub struct TrophyMonument;

impl CatalogueEntry for TrophyMonument {
    fn slug(&self) -> &'static str {
        "trophy_monument"
    }
    fn name(&self) -> &'static str {
        "Owner Trophy"
    }
    fn description(&self) -> &'static str {
        "A gold cup with a dancer on its lid; on the white column under it the owner's portrait in laurel."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Monument
    }
    // themes() stays empty: a family monument joins its themes' pools
    // through the kindred tables, never as a theme's own.
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[]
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 8.0,
        }
    }
    fn build(&self, local_did: &str) -> Generator {
        build_tree(local_did)
    }
}

fn build_tree(did: &str) -> Generator {
    let sole = firm(cut_round(
        &[
            (0.0, -0.35),
            (1.72, -0.35),
            (1.72, 0.20),
            (1.68, 0.24),
            (0.0, 0.24),
        ],
        40,
        [0.0; 3],
        marble(WHITE_MARBLE),
    ));
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, 0.0),
                (1.34, 0.0),
                (1.34, 0.24),
                (1.30, 0.28),
                (0.0, 0.28),
            ],
            40,
            [0.0, STEP - 0.27, 0.0],
            marble(WHITE_MARBLE),
        )),
        // The column, its foot and its head turned in one.
        firm(cut_round(
            &[
                (0.0, 0.0),
                (1.10, 0.0),
                (1.10, 0.10),
                (0.97, 0.22),
                (COLUMN_R, 0.28),
                (COLUMN_R, COLUMN_TOP - STEP - 0.30),
                (0.97, COLUMN_TOP - STEP - 0.24),
                (1.10, COLUMN_TOP - STEP - 0.12),
                (1.10, COLUMN_TOP - STEP),
                (0.0, COLUMN_TOP - STEP),
            ],
            40,
            [0.0, STEP, 0.0],
            marble(WHITE_MARBLE),
        )),
    ];
    parts.extend(medal(did));
    parts.extend(cup(COLUMN_TOP - 0.01));

    let mut trim = Vec::new();
    // Ribbons fall from under the cup's foot, two to either hand, and curl.
    for (i, coat) in BANDS.into_iter().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn = side * (1.02 + 0.30 * (i / 2) as f32);
        let at = |r: f32, y: f32, more: f32, thick: f32| {
            let a = turn + side * more;
            [-r * a.sin(), y, -r * a.cos(), thick]
        };
        let end = 1.55 + 0.32 * (i / 2) as f32;
        parts.push(limb(
            &[
                at(0.62, COLUMN_TOP + 0.02, 0.0, 0.05),
                at(1.02, COLUMN_TOP + 0.05, 0.02, 0.055),
                at(1.16, COLUMN_TOP - 0.10, 0.03, 0.06),
                at(1.06, COLUMN_TOP - 0.62, 0.08, 0.06),
                at(1.02, end + 0.50, -0.02, 0.06),
                at(1.10, end, 0.10, 0.058),
                at(1.26, end - 0.10, 0.20, 0.05),
                at(1.27, end + 0.10, 0.28, 0.035),
            ],
            [10, 4],
            coat,
        ));
    }
    // The Wave runs round the column's foot as four cords.
    for (i, coat) in BANDS.into_iter().enumerate() {
        let y = STEP + 0.70 - 0.095 * i as f32;
        parts.push(hoop(
            [COLUMN_R + 0.004 * i as f32, 0.05],
            [10, 44],
            [0.0, y, 0.0],
            coat,
        ));
    }
    // On the back a smaller medal: somebody runs.
    let back = COLUMN_R - 0.02;
    trim.push(tipped(
        drum(
            0.52,
            0.30,
            24,
            [0.0, MEDAL_Y + 0.1, back - 0.07],
            Coat::White,
        ),
        upright(),
    ));
    parts.push(disc(
        0.66,
        0.10,
        36,
        [0.0, MEDAL_Y + 0.1, back + 0.06],
        Coat::Gold,
    ));
    parts.push(disc(
        0.57,
        0.10,
        36,
        [0.0, MEDAL_Y + 0.1, back + 0.075],
        Coat::Deep,
    ));
    trim.push(Figure::Runner.drawn(
        [0.0, MEDAL_Y - 0.32, back + 0.128],
        quat_y(PI),
        0.82,
        [Coat::White, Coat::White],
    ));
    parts.extend(bind(trim));
    for side in [-1.0_f32, 1.0] {
        parts.push(uplighter(side * 1.12));
    }
    let mut root = nest(sole, parts);
    attach(&mut root, footing_disc(1.62, CLEARANCE));
    root
}

/// The cup standing at `base`: its body turned in one, two curled handles,
/// a lid, and a dancer on it.
fn cup(base: f32) -> Vec<Generator> {
    let mut parts = vec![
        firm(thrown(
            &[
                (0.0, 0.0),
                (0.56, 0.0),
                (0.54, 0.09),
                (0.30, 0.22),
                (0.13, 0.42),
                (0.12, 0.56),
                (0.24, 0.70),
                (0.50, 0.90),
                (0.68, 1.24),
                (0.70, 1.62),
                (0.76, 1.84),
                (0.70, 1.86),
                (0.0, 1.80),
            ],
            36,
            [0.0, base, 0.0],
            Coat::Gold,
        )),
        thrown(
            &[
                (0.0, 0.0),
                (0.66, 0.0),
                (0.64, 0.08),
                (0.42, 0.22),
                (0.16, 0.31),
                (0.12, 0.40),
                (0.0, 0.42),
            ],
            32,
            [0.0, base + 1.82, 0.0],
            Coat::Gold,
        ),
        hoop(
            [0.705, 0.030],
            [8, 40],
            [0.0, base + 1.50, 0.0],
            Coat::White,
        ),
        hoop(
            [0.150, 0.040],
            [8, 24],
            [0.0, base + 0.50, 0.0],
            Coat::White,
        ),
    ];
    for side in [-1.0_f32, 1.0] {
        let at = |x: f32, y: f32, r: f32| [side * x, base + y, 0.0, r];
        parts.push(limb(
            &[
                at(0.62, 1.02, 0.045),
                at(0.86, 1.00, 0.052),
                at(1.08, 1.18, 0.056),
                at(1.12, 1.50, 0.056),
                at(0.98, 1.76, 0.052),
                at(0.78, 1.72, 0.045),
                at(0.80, 1.55, 0.036),
                at(0.90, 1.54, 0.026),
            ],
            [10, 4],
            Coat::Gold,
        ));
    }
    parts.extend(carried(
        Figure::Dancer.modelled(1.10, [Coat::Gold, Coat::White]),
        [-0.02, base + 2.14, 0.0],
        id_quat(),
        1.0,
    ));
    parts
}

/// The medal on the column's face: a gold disc with a dark field, the
/// portrait, and laurel all round it.
fn medal(did: &str) -> Vec<Generator> {
    let front = -COLUMN_R - 0.02;
    let mut parts = vec![
        // A boss behind it fills the round of the column.
        tipped(
            drum(0.72, 0.62, 28, [0.0, MEDAL_Y, front + 0.28], Coat::White),
            upright(),
        ),
        disc(1.05, 0.12, 44, [0.0, MEDAL_Y, front - 0.02], Coat::Gold),
        slab(
            [PANEL + 0.08, PANEL + 0.08, 0.06],
            [0.0, MEDAL_Y, front - 0.075],
            Coat::Night,
        ),
        pfp_panel(did, PANEL, [0.0, MEDAL_Y, front - 0.125]),
        tipped(
            hoop(
                [1.02, 0.045],
                [8, 44],
                [0.0, MEDAL_Y, front - 0.07],
                Coat::Gold,
            ),
            upright(),
        ),
    ];
    // Two sprigs rise from the foot of the medal and nearly meet on top.
    const LEAVES: usize = 9;
    for side in [-1.0_f32, 1.0] {
        for i in 0..LEAVES {
            let a = PI - side * (0.20 + 0.285 * i as f32);
            for out in [0.0, 1.0] {
                let r = 1.02 + 0.03 * out;
                let tilt = side * (0.62 - 1.05 * out);
                let leaf = blade(
                    FRAC_PI_2,
                    &[
                        [0.0, 0.0, 0.012],
                        [0.0, 0.10, 0.020],
                        [0.0, 0.20, 0.017],
                        [0.0, 0.31, 0.010],
                    ],
                    3.2,
                    [6, 2],
                    if out > 0.5 { Coat::Leaf } else { Coat::Pine }.into(),
                );
                let at = [
                    -r * a.sin(),
                    MEDAL_Y + r * a.cos(),
                    front - 0.085 - 0.012 * out - 0.002 * (i % 3) as f32,
                ];
                parts.push(planted(leaf, at, quat_z(a - side * FRAC_PI_2 + tilt)));
            }
        }
    }
    parts
}

/// A white uplighter at the step's front corner, its lens turned to the cup.
fn uplighter(x: f32) -> Generator {
    let z = -1.02;
    let housing = firm(drum(0.17, 0.26, 16, [x, 0.35, z], Coat::White));
    nest(
        housing,
        vec![lit(
            drum(0.13, 0.04, 16, [x, 0.49, z], Coat::Flood),
            Lamp::Flood {
                over: 2.7,
                aim: [-x, COLUMN_TOP - 0.2, 0.85],
            },
        )],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::assert_owner_panel;

    #[test]
    fn carries_exactly_one_square_owner_panel() {
        assert_owner_panel(&TrophyMonument, "did:plc:test");
    }
}
