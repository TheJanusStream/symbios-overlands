//! Column drum - an AncientClassical prop. What is left of a column: its
//! base and a stump, two drums that rolled, and its Ionic head lying in the
//! poppies with the paint still in the scrolls. A dove has taken the top.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    boss, disc, drum, firm, hoop, id_quat, jitter, nest, plus, quat_mul, quat_x, quat_y, quat_z,
    tipped, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::Coat;
use super::garden::{dove, ivy, poppies};
use super::order::stump;
use super::relief::Relief;
use crate::catalogue::items::util::bind;

pub struct ColumnDrum;

impl CatalogueEntry for ColumnDrum {
    fn slug(&self) -> &'static str {
        "column_drum"
    }
    fn name(&self) -> &'static str {
        "Column Drum"
    }
    fn description(&self) -> &'static str {
        "A fallen column: one drum still on its base, two in the grass, a painted head among poppies."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::ANCIENT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 1.6,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How thick the column was at its foot.
const RADIUS: f32 = 0.42;

/// The base it stood on, the red still in its hollow.
fn base() -> Vec<Generator> {
    vec![
        firm(drum(0.56, 0.17, 26, [0.0, 0.32, 0.0], Coat::OldMarble)),
        drum(0.49, 0.12, 24, [0.0, 0.45, 0.0], Coat::Red),
        firm(drum(0.52, 0.12, 26, [0.0, 0.56, 0.0], Coat::OldMarble)),
        hoop([0.555, 0.070], [8, 26], [0.0, 0.32, 0.0], Coat::OldMarble),
        hoop([0.50, 0.045], [7, 26], [0.0, 0.57, 0.0], Coat::OldMarble),
    ]
}

/// A drum that fell on its side and rolled, `long` along its axis.
fn rolled(at: [f32; 3], turn: f32, radius: f32, long: f32) -> Vec<Generator> {
    let lie = quat_mul(quat_y(turn), quat_x(FRAC_PI_2));
    let foot = plus(at, turned(lie, [0.0, -long / 2.0, 0.0]));
    let stone = tipped(stump(radius, 3.4, long, foot), lie);
    // Its two faces, dressed plain, and the hole of the pin that held it to
    // the next.
    let plate = tipped(
        disc(
            0.93 * radius,
            long + 0.012,
            26,
            plus(at, [0.0; 3]),
            Coat::OldMarble,
        ),
        lie,
    );
    let face = plus(at, turned(lie, [0.0, -long / 2.0 - 0.010, 0.0]));
    let pin = tipped(worn([0.10, 0.03, 0.10], 0.01, face, Coat::Dark), lie);
    vec![stone, plate, pin]
}

/// The Ionic head, tipped over: old marble, and paint where the rain does
/// not reach.
fn head(at: [f32; 3], turn: crate::pds::Fp4) -> Vec<Generator> {
    let r = RADIUS;
    let mut scrolls = Relief::new(r);
    for e in [-1.0, 1.0] {
        let x = e * 1.12;
        for (coat, wide, deep) in [
            (Coat::OldMarble, 0.62, 0.92),
            (Coat::Blue, 0.46, 0.97),
            (Coat::OldMarble, 0.33, 1.01),
            (Coat::Gold, 0.15, 1.05),
        ] {
            scrolls = scrolls.tube(coat, [x, -0.18, -deep], [x, -0.18, deep], [wide, wide]);
        }
    }
    scrolls = scrolls
        .bar(Coat::Red, [0.0, 0.0, 0.0], [1.50, 0.24, 1.90], 0.0)
        .bar(Coat::OldMarble, [0.0, 0.40, 0.0], [2.60, 0.24, 2.24], 0.0);
    let body = firm(tipped(
        worn([2.24 * r, 0.62 * r, 1.78 * r], 0.05, at, Coat::OldMarble),
        turn,
    ));
    vec![body, scrolls.at(at, turn)]
}

fn build_tree() -> Generator {
    let plinth = firm(worn(
        [1.24, 0.60, 1.24],
        0.05,
        [0.0, -0.05, 0.0],
        Coat::OldMarble,
    ));
    let mut parts = base();
    parts.push(stump(RADIUS, 3.4, 0.99, [0.0, 0.60, 0.0]));
    // The break: a slope of raw stone on the stump.
    parts.push(tipped(
        firm(crate::catalogue::items::util::cushion(
            [0.37, 0.10, 0.36],
            [0.7, 0.8],
            [6, 14],
            [0.02, 1.58, 0.0],
            Coat::OldMarble,
        )),
        quat_mul(quat_z(0.17), quat_x(-0.10)),
    ));
    parts.extend(rolled([1.10, 0.38, 0.46], 0.55, 0.41, 0.74));
    parts.extend(rolled([-0.82, 0.36, 0.92], -1.05, 0.385, 0.50));
    parts.extend(head(
        [0.92, 0.345, -0.72],
        quat_mul(quat_y(-0.42), quat_z(0.16)),
    ));
    // Splinters in the grass.
    for i in 0..6 {
        let turn = i as f32 * 1.05 + 0.4;
        let out = 1.05 + 0.30 * jitter(i, 3);
        let size = 0.09 + 0.035 * jitter(i, 4);
        let [x, z] = [out * turn.cos(), out * turn.sin()];
        parts.push(tipped(
            crate::catalogue::items::util::block(
                [size * 1.6, size, size * 1.2],
                [x, size * 0.3, z],
                Coat::OldMarble,
            ),
            quat_y(turn * 1.7),
        ));
    }
    parts.push(poppies([-0.72, 0.0, -0.58], 7, 0.46, 1));
    parts.push(poppies([0.24, 0.0, -1.05], 6, 0.40, 5));
    parts.push(poppies([0.36, 0.0, 1.02], 5, 0.42, 9));
    parts.extend(ivy(
        &[
            [-0.30, 0.02, -0.66],
            [-0.24, 0.32, -0.65],
            [-0.18, 0.62, -0.545],
            [-0.05, 0.95, -0.45],
            [0.04, 1.30, -0.43],
        ],
        16,
        4,
    ));
    parts.extend(dove([-0.02, 1.655, 0.02], 0.5, Coat::Cream));
    parts.push(boss(
        [0.10, 0.05, 0.08],
        [6, 10],
        [-0.98, 0.03, -0.10],
        Coat::OldMarble,
    ));
    let mut piece = nest(plinth, bind(parts));
    piece.transform.rotation = id_quat();
    piece
}
