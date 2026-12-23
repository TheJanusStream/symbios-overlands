//! Tide-line bones - a poor pirate prop. What is left of a brig in the sand:
//! her ribs like a whale's, two strakes of blue paint still on them, her
//! stem with its gilt scroll, an anchor nobody could lift, and what the tide
//! brings: shells, stars, a bottle with a letter in it.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, boss, carried, cushion, firm, footing, hoop, limb, nest, plus, quat_mul, quat_x,
    quat_y, quat_z, tipped, turned,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::bottle;
use super::coats::{CREAM, Coat, Hue};
use super::figures::{Mark, parrot, scallop, scroll, starfish};
use super::hull::{Hull, moved};
use super::port::{bank, lie, tuft};
use super::rig::{bound, rod, sag};
use super::{PORT_POOR, fx};

pub struct TidelineBones;

impl CatalogueEntry for TidelineBones {
    fn slug(&self) -> &'static str {
        "tideline_bones"
    }
    fn name(&self) -> &'static str {
        "Tide-line Bones"
    }
    fn description(&self) -> &'static str {
        "The bleached ribs of a brig in the sand, blue paint still on two planks, her anchor beside her."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Prop
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_POOR
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 3.8,
            min_spawn_dist: 15.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const SAND: f32 = 0.36;
/// Her lines while she was whole; her keel lies in the sand.
const HULL: Hull = Hull {
    fore: 3.05,
    aft: 2.95,
    beam: 1.28,
    depth: 2.35,
    sheer: [0.55, 0.30],
    rocker: [0.42, 0.10],
    rake: 0.18,
    transom: 0.66,
    bilge: 2.15,
    strakes: 9,
    over: false,
};
/// What is left of her ribs: where along her, and how much of the girth on
/// the left and on the right.
const RIBS: [(f32, [f32; 2]); 7] = [
    (-0.86, [0.50, 0.86]),
    (-0.60, [0.92, 0.66]),
    (-0.33, [1.0, 1.0]),
    (-0.05, [0.62, 1.0]),
    (0.23, [0.96, 1.0]),
    (0.50, [1.0, 0.80]),
    (0.73, [0.74, 0.96]),
];
/// How deep her keel lies.
const DEEP: f32 = 0.22;

/// The anchor, and where its ring hangs.
fn anchor(at: [f32; 3]) -> (Vec<Generator>, [f32; 3]) {
    let mut parts = vec![
        limb(
            &[[0.0, 0.0, 0.0, 0.075], [0.0, 1.75, 0.0, 0.055]],
            [8, 2],
            Coat::Iron,
        ),
        tipped(
            hoop([0.17, 0.034], [6, 16], [0.0, 1.90, 0.0], Coat::Iron),
            quat_x(FRAC_PI_2),
        ),
        // The stock lies across the arms.
        limb(
            &[
                [0.0, 1.52, -0.72, 0.045],
                [0.0, 1.52, 0.0, 0.085],
                [0.0, 1.52, 0.72, 0.045],
            ],
            [8, 2],
            Coat::Plain(Hue::Grey),
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                [0.0, 0.02, 0.0, 0.080],
                [e * 0.34, 0.10, 0.0, 0.070],
                [e * 0.62, 0.36, 0.0, 0.055],
                [e * 0.74, 0.66, 0.0, 0.030],
            ],
            [8, 3],
            Coat::Iron,
        ));
        let mut fluke = boss(
            [0.15, 0.20, 0.035],
            [6, 12],
            [e * 0.62, 0.52, 0.0],
            Coat::Iron,
        );
        fluke.transform.rotation = quat_mul(quat_z(-e * 0.45), quat_y(FRAC_PI_2));
        parts.push(fluke);
    }
    // Fallen over on one arm.
    let turn = quat_mul(quat_y(-0.10), quat_mul(quat_z(-0.95), quat_x(-0.20)));
    let ring = plus(at, turned(turn, [0.0, 1.98, 0.0]));
    (carried(parts, at, turn, 1.0), ring)
}

/// The bank's own size, and how high it lies at `x`, `z`.
const BANK: [f32; 2] = [3.45, 2.25];
fn sand(x: f32, z: f32) -> f32 {
    lie(BANK, SAND, [x, z])
}

/// The head of a whole rib, where a bird would sit.
fn perch(t: f32, e: f32) -> [f32; 3] {
    let [x, y, z] = HULL.skin(t, 1.0, e);
    [x - 0.10, y + SAND - DEEP, z + 0.10]
}

/// The planks that still hold on, in what is left of their paint: by side,
/// strake and the lengths of it from and to.
const HELD: [(usize, usize, [usize; 2]); 9] = [
    (0, 4, [1, 5]),
    (0, 5, [1, 4]),
    (0, 7, [2, 3]),
    (1, 3, [0, 6]),
    (1, 4, [0, 6]),
    (1, 5, [1, 6]),
    (1, 6, [1, 5]),
    (1, 7, [2, 5]),
    (1, 10, [2, 4]),
];

fn planking() -> Vec<Generator> {
    const STRAKES: usize = 14;
    let blue = [Coat::Plain(Hue::Blue), Coat::Plain(Hue::OldBlue)];
    let bare = [Coat::Plain(Hue::Grey), Coat::Plain(Hue::Bone)];
    let red = [Coat::Plain(Hue::Red), Coat::Plain(Hue::OldRed)];
    let mut coats = [blue; STRAKES];
    coats[3] = bare;
    coats[6..10].copy_from_slice(&[bare, [CREAM; 2], bare, bare]);
    coats[10..].copy_from_slice(&[red; 4]);
    let boards = HULL.laid(STRAKES, [-0.90, 0.87], &coats);
    let lengths = boards.len() / (2 * STRAKES);
    boards
        .into_iter()
        .enumerate()
        .filter(|(i, _)| {
            let (side, strake) = (i / (lengths * STRAKES), i / lengths % STRAKES);
            HELD.iter().any(|(s, k, [a, b])| {
                (*s, *k) == (side, strake) && (*a..=*b).contains(&(i % lengths))
            })
        })
        .map(|(_, board)| board)
        .collect()
}

fn build_tree() -> Generator {
    let bone = Coat::Upright(Hue::Grey, 0.11);
    let mut parts = Vec::new();
    // The keel, the stem with its scroll, and the ribs.
    let mut wreck = vec![HULL.keelson(0.12, 0.35, bone)];
    let [x, y, _] = HULL.skin(1.0, 1.0, 1.0);
    wreck.push(scroll(
        [x - 0.12, y + 0.56, 0.0],
        [0.28, 0.085],
        -0.9,
        1.2,
        Coat::OldGold,
    ));
    for (i, (t, highs)) in RIBS.into_iter().enumerate() {
        for (e, high) in [-1.0, 1.0].into_iter().zip(highs) {
            let rib = HULL.rib(t, high, e, 0.115, bone);
            wreck.push(if i % 2 == 0 { firm(rib) } else { rib });
        }
    }
    wreck.extend(planking());
    parts.extend(moved(wreck, [-0.10, SAND - DEEP, 0.10]));
    let (iron, ring) = anchor([-1.15, SAND + 0.05, -1.42]);
    parts.extend(iron);
    parts.push(sag(ring, [1.55, sand(1.55, -1.70), -1.70], 0.25, 0.035));
    // A cannon ball or two, a broken spar, shells and stars.
    parts.push(rod(
        [1.05, sand(1.05, -1.05), -1.05],
        [2.55, sand(2.55, -1.25) + 0.04, -1.25],
        0.075,
        Coat::Plain(Hue::Grey),
    ));
    parts.extend(carried(
        scallop([0.0; 3], 0.24, 7),
        [0.42, sand(0.42, -1.80) - 0.03, -1.80],
        quat_mul(quat_y(0.3), quat_x(0.55)),
        1.0,
    ));
    parts.extend(starfish([1.95, sand(1.95, -1.55) - 0.01, -1.55], 0.19, 0.2));
    parts.extend(starfish([-2.40, sand(-2.40, 1.25) - 0.01, 1.25], 0.15, 0.9));
    parts.extend(carried(
        bottle([0.0; 3], 0.40, Coat::Leaf),
        [2.25, sand(2.25, -0.72) + 0.03, -0.72],
        quat_mul(quat_y(0.9), quat_z(1.15)),
        1.0,
    ));
    for (x, z, h) in [
        (-2.75, -0.55, 0.50),
        (2.55, 1.05, 0.55),
        (-1.05, 1.85, 0.45),
        (0.95, 1.80, 0.38),
    ] {
        parts.extend(tuft([x, sand(x, z) - 0.05, z], h, 7));
    }
    // Drifted sand against her lee side.
    parts.push(firm(cushion(
        [1.55, 0.34, 0.72],
        [0.9, 1.0],
        [9, 20],
        [-0.35, SAND - 0.06, 0.55],
        Coat::Sand,
    )));
    parts.extend(parrot(Mark::yawed(perch(-0.33, -1.0), 0.4, 0.85), false));
    let mut root = nest(bank(BANK, SAND), bound(parts));
    attach(&mut root, footing(3.4, 1.9, [0.0, 0.0], 3.8));
    root.audio = fx::harbour_swell();
    root
}
