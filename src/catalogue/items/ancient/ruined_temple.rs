//! Ruined temple - the AncientClassical landmark of the poorer worlds. A
//! Doric temple nobody has roofed for a thousand years. One corner still
//! carries its frieze and half its gable, and up there, out of the rain, the
//! blue and the red are still to be seen. Elsewhere stumps, drums in a row
//! as they fell, poppies; an olive has grown up through the floor of the
//! inner room, before the goddess, who has stayed.
//!
//! The long axis runs along Z, the standing front faces -Z.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::util::{
    attach, blob_ellipsoid, blob_group, cushion, drum, firm, footing, id_quat, jitter, limb, nest,
    plus, prim, quat_mul, quat_x, quat_y, quat_z, slab, tipped, turned, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ProsperityTier, ThemeArchetype};

use super::coats::Coat;
use super::figures::{Goddess, Holds};
use super::garden::{dove, ivy, poppies};
use super::order::{steps, stump};
use super::relief::{Band, Relief};
use crate::catalogue::items::util::bind;

pub struct RuinedTemple;

impl CatalogueEntry for RuinedTemple {
    fn slug(&self) -> &'static str {
        "ruined_temple"
    }
    fn name(&self) -> &'static str {
        "Ruined Temple"
    }
    fn description(&self) -> &'static str {
        "Temple the roof has left: columns, half a gable with its last paint, a goddess in the open, an olive tree."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    /// Already decayed - fits the poorer end of the kit, never an affluent
    /// settlement's centrepiece.
    fn prosperity_band(&self) -> ProsperityBand {
        ProsperityBand::range(ProsperityTier::Poor, ProsperityTier::Modest)
    }

    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::AncientClassical]
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::Crest
    }

    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 14.5,
            min_spawn_dist: 45.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor, the columns' radius and height.
const FLOOR: f32 = 1.20;
const RADIUS: f32 = 0.52;
const TALL: f32 = 5.0;
/// The colonnade: half its width and length, and the spacing of its columns
/// on the short and on the long side.
const WIDE: f32 = 5.75;
const LONG: f32 = 10.6;
const ACROSS: f32 = 2.30;
const ALONG: f32 = 2.65;
/// The beam's foot.
const BEAM: f32 = FLOOR + TALL;

/// How high the column at `i` of the front row, or of a flank, still
/// stands: 1 is whole, 0 gone.
const FRONT: [f32; 6] = [1.0, 1.0, 1.0, 1.0, 0.62, 1.0];
const BACK: [f32; 6] = [0.30, 0.0, 1.0, 1.0, 0.45, 0.16];
const LEFT: [f32; 7] = [1.0, 1.0, 0.70, 0.22, 0.0, 0.42, 0.18];
const RIGHT: [f32; 7] = [0.34, 0.0, 0.52, 1.0, 1.0, 0.25, 0.80];

/// Every column: where it stands and how much of it.
fn columns() -> Vec<([f32; 2], f32)> {
    let mut all = Vec::new();
    for i in 0..6 {
        let x = -WIDE + ACROSS * i as f32;
        all.push(([x, -LONG], FRONT[i]));
        all.push(([x, LONG], BACK[i]));
    }
    for i in 0..7 {
        let z = -LONG + ALONG * (i as f32 + 1.0);
        all.push(([-WIDE, z], LEFT[i]));
        all.push(([WIDE, z], RIGHT[i]));
    }
    all
}

/// The head of a column: a cushion under a slab, the ring round its neck
/// still red.
fn head() -> Relief {
    Relief::new(RADIUS)
        .tube(Coat::Red, [0.0, 0.0, 0.0], [0.0, 0.10, 0.0], [0.90, 0.90])
        .tube(
            Coat::OldMarble,
            [0.0, 0.08, 0.0],
            [0.0, 0.52, 0.0],
            [0.88, 1.32],
        )
        .bar(Coat::OldMarble, [0.0, 0.70, 0.0], [2.74, 0.40, 2.74], 0.0)
}

fn colonnade() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut heads = Vec::new();
    let high = TALL - 0.88 * RADIUS;
    for (k, ([x, z], left)) in columns().into_iter().enumerate() {
        if left <= 0.0 {
            continue;
        }
        let foot = [x, FLOOR - 0.02, z];
        parts.push(stump(RADIUS, high, high * left, foot));
        if left == 1.0 {
            heads.push([x, FLOOR + high - 0.03, z]);
        } else {
            // The break is raw and slopes.
            let r = RADIUS * (0.97 - 0.10 * left);
            parts.push(tipped(
                cushion(
                    [r, 0.13, r * 0.97],
                    [0.8, 0.9],
                    [6, 18],
                    [x, FLOOR + high * left - 0.02, z],
                    Coat::OldMarble,
                ),
                quat_mul(quat_y(k as f32), quat_z(0.13)),
            ));
        }
    }
    parts.push(head().each(&heads, id_quat()));
    parts
}

/// A stretch of what the columns carried, along X once turned: the beam, a
/// red fillet, the painted frieze and the cornice, `long` in all.
fn entablature(at: [f32; 3], long: f32, turn: f32, salt: usize) -> Vec<Generator> {
    let facing = quat_y(turn);
    let tier = |size: [f32; 3], up: f32, coat: Coat| {
        firm(tipped(
            worn(size, 0.04, plus(at, [0.0, up, 0.0]), coat),
            facing,
        ))
    };
    let short = 0.12 * jitter(salt, 1);
    let mut parts = vec![
        tier([long, 0.66, 1.02], 0.32, Coat::OldMarble),
        tipped(
            slab(
                [long - 0.06, 0.09, 1.10],
                plus(at, [0.0, 0.66, 0.0]),
                Coat::Red,
            ),
            facing,
        ),
        tier([long - 0.10 + short, 0.72, 0.94], 1.02, Coat::OldMarble),
        tier([long - 0.02 + short, 0.26, 1.62], 1.50, Coat::OldMarble),
    ];
    for side in [0.0, PI] {
        let turn = quat_y(turn + side);
        let out = turned(turn, [0.0, 1.02, -0.49]);
        parts.push(Band::Triglyphs(Coat::Blue, Coat::Red).run(
            [long - 0.24, 0.62, 0.11],
            plus(at, out),
            turn,
        ));
    }
    parts
}

/// What is left of the gable: its left half, in three broken blocks, a gold
/// horse and the sun's wheel on its red field.
fn gable() -> Vec<Generator> {
    let foot = BEAM + 1.62;
    let z = -LONG;
    let slope = 0.27_f32;
    let mut parts = Vec::new();
    let left = -WIDE - 0.70;
    // The field in upright slices, as high as the slope lets them.
    for (from, to) in [(0.6, 2.2), (2.2, 3.9), (3.9, 5.5)] {
        let mid: f32 = (from + to) / 2.0;
        let high = from * slope.tan() + 0.26;
        parts.push(firm(slab(
            [to - from + 0.02, high, 0.42 + 0.02 * mid],
            [left + mid, foot + high / 2.0 - 0.02, z + 0.05],
            Coat::FadedRed,
        )));
    }
    // The sloping cornice over it, blue on its underside.
    let run = 6.1;
    let mid = [
        left + run / 2.0 * slope.cos() - 0.1,
        foot + run / 2.0 * slope.sin() + 0.26,
        z,
    ];
    let lean = quat_z(slope);
    parts.push(firm(tipped(
        worn([run, 0.26, 1.50], 0.04, mid, Coat::OldMarble),
        lean,
    )));
    parts.push(tipped(
        slab(
            [run - 0.2, 0.10, 1.30],
            plus(mid, [0.05, -0.16, 0.0]),
            Coat::FadedBlue,
        ),
        lean,
    ));
    parts.push(Band::Eggs(Coat::Cream, Coat::Blue).run(
        [run - 0.5, 0.15, 0.09],
        plus(mid, [0.02, -0.02, -0.76]),
        lean,
    ));
    // Tiles that have held on.
    let mut tiles = Relief::new(1.0);
    for i in 0..9 {
        if i == 3 || i == 7 {
            continue;
        }
        let along = -2.7 + 0.60 * i as f32;
        for row in 0..2 {
            tiles = tiles.tube(
                Coat::Tile,
                [along + 0.05 * row as f32, 0.15, -0.66 + 0.64 * row as f32],
                [along + 0.05 * row as f32, 0.15, 0.02 + 0.62 * row as f32],
                [0.10, 0.08],
            );
        }
    }
    parts.push(tiles.at(mid, lean));
    // The horse: the sun's own, rising out of the floor of the gable.
    let horse = Relief::new(1.0)
        .oval(Coat::Cream, [-0.30, 0.18, 0.0], [0.52, 0.24], 0.16, -0.30)
        .oval(Coat::Cream, [0.22, 0.52, -0.02], [0.17, 0.40], 0.15, 0.45)
        .oval(Coat::Cream, [0.52, 0.80, -0.03], [0.115, 0.24], 0.15, 1.95)
        .oval(Coat::Gold, [0.10, 0.66, -0.01], [0.085, 0.36], 0.19, 0.45)
        .oval(Coat::Gold, [0.40, 0.98, -0.02], [0.04, 0.09], 0.15, 0.2)
        .oval(Coat::Black, [0.50, 0.86, -0.04], [0.026, 0.026], 0.15, 0.0)
        .tube(
            Coat::Cream,
            [0.22, 0.22, -0.02],
            [0.66, 0.36, -0.04],
            [0.085, 0.055],
        )
        .tube(
            Coat::Cream,
            [0.66, 0.36, -0.04],
            [0.74, 0.10, -0.04],
            [0.052, 0.042],
        )
        .tube(
            Coat::Cream,
            [0.12, 0.12, 0.0],
            [0.42, 0.06, -0.01],
            [0.080, 0.050],
        );
    parts.push(horse.at([left + 4.15, foot + 0.02, z - 0.24], id_quat()));
    let mut wheel = Relief::new(1.0)
        .oval(Coat::Ochre, [0.0; 3], [0.30, 0.30], 0.10, 0.0)
        .oval(Coat::FadedRed, [0.0, 0.0, -0.01], [0.23, 0.23], 0.10, 0.0);
    for i in 0..3 {
        wheel = wheel.bar(
            Coat::Ochre,
            [0.0, 0.0, -0.02 - 0.004 * i as f32],
            [0.045, 0.50, 0.10],
            PI * i as f32 / 3.0,
        );
    }
    parts.push(wheel.at([left + 2.85, foot + 0.36, z - 0.22], id_quat()));
    parts
}

/// The inner room: walls broken down in steps, red within; the goddess on
/// her base at its end; the olive.
fn cella() -> Vec<Generator> {
    let mut parts = Vec::new();
    let half = 2.95;
    // Each run of wall: which side, from and to on Z, and how high.
    for (e, from, to, high) in [
        (-1.0, -5.4, -2.6, 3.7),
        (-1.0, -2.6, 0.4, 2.5),
        (-1.0, 0.4, 2.0, 1.2),
        (-1.0, 4.2, 6.6, 1.9),
        (1.0, -5.4, -4.2, 1.5),
        (1.0, -1.6, 1.4, 1.1),
        (1.0, 1.4, 4.4, 2.6),
        (1.0, 4.4, 6.6, 4.1),
    ] {
        let mid = (from + to) / 2.0;
        parts.push(firm(slab(
            [0.60 + 0.012 * high, high + 0.05, to - from + 0.01 * high],
            [e * half, FLOOR + high / 2.0, mid],
            Coat::Stone,
        )));
        // The plaster inside, where it has held.
        let up = (high * 0.78).min(2.7);
        parts.push(cushion(
            [0.045, up / 2.0, (to - from) * 0.46],
            [0.25, 0.3],
            [8, 16],
            [e * (half - 0.31), FLOOR + up / 2.0 - 0.06, mid],
            [Coat::RedWall, Coat::FadedRed][usize::from(high < 2.0)],
        ));
    }
    parts.push(firm(slab(
        [5.3, 3.35, 0.62],
        [0.36, FLOOR + 1.65, 6.35],
        Coat::Stone,
    )));
    parts.push(slab(
        [4.6, 2.3, 0.08],
        [0.36, FLOOR + 1.45, 6.02],
        Coat::RedWall,
    ));
    let mut line = Relief::new(1.0);
    for (y, coat, high) in [(0.42, Coat::Gold, 0.07), (2.36, Coat::Blue, 0.20)] {
        line = line.bar(coat, [0.0, y, 0.0], [4.62, high, 0.10], 0.0);
    }
    parts.push(line.at([0.36, FLOOR, 6.00], id_quat()));
    // The posts of the door she looks out through.
    for (x, high) in [(-1.35, 3.6), (1.35, 1.7)] {
        parts.push(firm(worn(
            [0.52, high, 0.60],
            0.04,
            [x, FLOOR + high / 2.0 - 0.02, -5.35],
            Coat::OldMarble,
        )));
    }
    // The goddess.
    parts.push(firm(worn(
        [1.9, 1.02, 1.5],
        0.05,
        [0.0, FLOOR + 0.48, 4.85],
        Coat::OldMarble,
    )));
    parts.push(Band::Meander(Coat::Gold, Coat::Blue).round_box(
        [1.91, 1.51],
        [0.20, 0.06],
        0.0,
        [0.0, FLOOR + 0.80, 4.85],
    ));
    let goddess = Goddess {
        gown: Coat::Cream,
        mantle: Coat::Red,
        holds: Holds::Wreath,
        wings: false,
    };
    parts.extend(goddess.at([0.0, FLOOR + 0.98, 4.85], 1.62, id_quat()));
    parts
}

/// An olive tree: a trunk of twisted strands, a silvery crown in clumps.
fn olive(foot: [f32; 3]) -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, turn) in [0.3_f32, 2.3, 4.3].into_iter().enumerate() {
        let on = |a: f32, out: f32, up: f32, thick: f32| {
            let [x, y, z] = plus(foot, [out * a.cos(), up, out * a.sin()]);
            [x, y, z, thick]
        };
        parts.push(limb(
            &[
                on(turn, 0.36, -0.1, 0.20),
                on(turn + 0.7, 0.17, 0.55, 0.19),
                on(turn + 1.5, 0.15, 1.15, 0.17),
                on(turn + 2.0, 0.42, 1.75, 0.13),
                on(turn + 2.2, 0.95, 2.45 + 0.2 * i as f32, 0.07),
            ],
            [9, 4],
            Coat::Bark,
        ));
    }
    let mut lumps = Vec::new();
    for i in 0..13 {
        let turn = i as f32 * 2.4;
        let out = 0.42 + 0.92 * (i as f32 / 13.0).sqrt();
        let at = [
            out * turn.cos(),
            0.55 * jitter(i, 5) - 0.20 * out + 0.4,
            out * turn.sin(),
        ];
        let r = 0.56 + 0.10 * jitter(i, 6);
        lumps.push(blob_ellipsoid(at, [r, r * 0.74, r], 0.09));
    }
    parts.push(prim(
        blob_group(lumps, 40, Coat::Olive.into()),
        plus(foot, [0.0, 2.85, 0.0]),
        id_quat(),
    ));
    parts
}

/// Drums as they fell: a row of them leaning on one another, and some that
/// rolled on their own.
fn fallen() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut lay = |at: [f32; 3], turn: f32, lean: f32, r: f32, long: f32| {
        let lie = quat_mul(quat_y(turn), quat_x(FRAC_PI_2 + lean));
        let foot = plus(at, turned(lie, [0.0, -long / 2.0, 0.0]));
        parts.push(tipped(stump(r, 9.0, long, foot), lie));
        parts.push(tipped(
            drum(r * 0.93, long + 0.02, 22, at, Coat::OldMarble),
            lie,
        ));
    };
    // The column that came down whole, off the right flank.
    let line = 1.30_f32;
    for i in 0..5 {
        let out = 0.95 * i as f32;
        lay(
            [
                6.9 + out * line.sin() * 0.36,
                0.50 + 0.16 * (i == 0) as u8 as f32,
                -6.6 + out * 0.96,
            ],
            0.34 + 0.05 * jitter(i, 9),
            0.10 + 0.05 * jitter(i, 8),
            0.50 - 0.012 * i as f32,
            0.86,
        );
    }
    lay([-7.4, 0.46, 1.6], 1.1, 0.02, 0.50, 0.80);
    lay([-7.0, 0.44, 3.7], 2.3, 0.0, 0.47, 0.72);
    lay([2.6, FLOOR + 0.46, -8.1], 0.7, 0.0, 0.48, 0.80);
    lay([-4.35, FLOOR + 0.44, 8.4], 1.9, 0.0, 0.46, 0.74);
    parts
}

fn build_tree() -> Generator {
    let mut treads = steps(
        [14.6, 24.4],
        [0.0; 3],
        3,
        [FLOOR / 3.0, 0.42],
        Coat::OldMarble,
    );
    let base = treads.remove(0);
    let mut parts = treads;
    parts.push(firm(slab(
        [10.2, 0.06, 19.6],
        [0.0, FLOOR, 0.0],
        Coat::Paving,
    )));
    parts.extend(colonnade());
    // The front beam from the left corner to the fourth column, two bays of
    // the left flank, and one alone at the back.
    let y = BEAM - 0.02;
    parts.extend(entablature([-WIDE / 2.0 + 0.50, y, -LONG], 7.75, 0.0, 1));
    parts.extend(entablature(
        [-WIDE, y - 0.004, -LONG + ALONG + 0.25],
        2.0 * ALONG - 0.55,
        FRAC_PI_2,
        2,
    ));
    parts.extend(entablature([-WIDE + 2.5 * ACROSS, y, LONG], 3.20, 0.0, 3));
    parts.extend(entablature(
        [WIDE, y, -LONG + 4.5 * ALONG],
        3.55,
        FRAC_PI_2,
        4,
    ));
    parts.extend(gable());
    parts.extend(cella());
    parts.extend(olive([1.25, FLOOR - 0.05, -0.6]));
    parts.extend(fallen());
    // Blocks of the frieze in the grass, their paint to the sky.
    for (k, ([x, z], turn)) in [
        ([-3.6, -13.0], 0.4),
        ([4.4, -12.7], -0.5),
        ([7.9, 6.2], 1.2),
    ]
    .into_iter()
    .enumerate()
    {
        let facing = quat_y(turn);
        let at = [x, 0.30, z];
        parts.push(firm(tipped(
            worn([1.5, 0.76, 0.80], 0.05, at, Coat::OldMarble),
            facing,
        )));
        parts.push(Band::Triglyphs(Coat::Blue, Coat::Red).run(
            [1.40, 0.56, 0.10],
            plus(at, turned(facing, [0.0, 0.04, -0.41])),
            facing,
        ));
        parts.push(poppies([x + 1.0, 0.0, z - 0.5], 7, 0.46, 30 + k));
    }
    for (i, [x, z]) in [
        [-6.6, -12.7],
        [6.9, -11.4],
        [-8.0, -4.4],
        [8.1, 1.0],
        [-7.9, 8.2],
        [5.6, 12.9],
        [-2.2, 12.8],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(poppies([x, 0.0, z], 7, 0.46, 40 + i));
    }
    for (i, [x, z]) in [[2.0, 1.2], [-1.6, -2.4], [-4.3, 3.2], [3.9, -5.0]]
        .into_iter()
        .enumerate()
    {
        parts.push(poppies([x, FLOOR, z], 7, 0.46, 50 + i));
    }
    // Ivy up a front column and over the cella's broken wall.
    let face = -LONG - RADIUS;
    parts.extend(ivy(
        &[
            [WIDE - 0.10, FLOOR, face - 0.02],
            [WIDE + 0.12, FLOOR + 1.1, face],
            [WIDE - 0.12, FLOOR + 2.2, face + 0.02],
            [WIDE + 0.10, FLOOR + 3.3, face + 0.05],
            [WIDE - 0.05, FLOOR + 4.3, face + 0.08],
        ],
        32,
        7,
    ));
    parts.extend(dove([-0.6, BEAM + 1.62, -LONG - 0.3], 0.5, Coat::Cream));
    parts.extend(dove([-0.1, BEAM + 1.62, -LONG - 0.2], -0.7, Coat::PaleClay));
    parts.extend(dove(
        [-WIDE + 2.4 * ACROSS, BEAM + 1.60, LONG],
        2.6,
        Coat::Cream,
    ));
    let mut temple = nest(base, bind(parts));
    attach(&mut temple, footing(14.4, 24.2, [0.0, 0.0], 14.5));
    temple
}
