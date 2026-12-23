//! Powder magazine - a pirate secondary. A low pink vault between white
//! buttresses with a cutter's coppered hull turned over it for a roof, its
//! door bound with iron. The blast wall that stands before it is where the
//! crew painted their kraken.

use std::f32::consts::PI;

use crate::catalogue::items::util::{
    attach, battered, boss, cut_round, firm, footing, limb, nest, slab, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::cargo::cask;
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, YELLOW};
use super::figures::{Mark, kraken_arm, parrot, sun};
use super::guns::shot;
use super::hull::{Hull, moved};
use super::port::{arch, creeper, door, quay, tuft, window};
use super::rig::{band, bound, bracket, hanging_lantern, knob, pennant, rod, rope, spar};
use super::{PORT_BAND, fx};

pub struct PowderMagazine;

impl CatalogueEntry for PowderMagazine {
    fn slug(&self) -> &'static str {
        "powder_magazine"
    }
    fn name(&self) -> &'static str {
        "Powder Magazine"
    }
    fn description(&self) -> &'static str {
        "A pink vault under a cutter's coppered hull, a kraken painted on the blast wall before its door."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        PORT_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.0,
            min_spawn_dist: 20.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const QUAY: f32 = 0.36;
/// The house: half its width and depth, its middle on Z, its walls' head.
const HALF: [f32; 2] = [3.45, 2.35];
const MID: f32 = 1.35;
const EAVES: f32 = 2.95;
/// The blast wall: its front face, its height, half its length.
const WALL: [f32; 3] = [-4.15, 2.25, 2.75];

const HULL: Hull = Hull {
    fore: 5.1,
    aft: 4.5,
    beam: 2.95,
    depth: 1.95,
    sheer: [0.75, 0.30],
    rocker: [0.60, 0.22],
    rake: 0.22,
    transom: 0.70,
    bilge: 1.38,
    strakes: 7,
    over: true,
};

fn house() -> Vec<Generator> {
    let [w, d] = HALF;
    let tall = EAVES - QUAY;
    let mut parts = vec![firm(slab(
        [2.0 * w, tall + 0.06, 2.0 * d],
        [0.0, QUAY + tall / 2.0, MID],
        Coat::Rose,
    ))];
    // White buttresses, thick at the foot, between them a white band.
    for x in [-3.2, -1.55, 1.55, 3.2] {
        for f in [-1.0, 1.0] {
            parts.push(firm(battered(
                [0.62, tall - 0.12, 0.80],
                [x, QUAY - 0.02, MID + f * (d + 0.10)],
                [0.12, 0.55],
                0.05,
                Coat::White,
            )));
        }
    }
    for e in [-1.0, 1.0] {
        for z in [-1.5, 0.0, 1.5] {
            parts.push(firm(battered(
                [0.80, tall - 0.12, 0.62],
                [e * (w + 0.10), QUAY - 0.02, MID + z],
                [0.55, 0.12],
                0.05,
                Coat::White,
            )));
        }
        // A slit between each pair, for air.
        for z in [-0.75, 0.75] {
            parts.push(slab(
                [0.08, 0.72, 0.20],
                [e * w, QUAY + 1.55, MID + z],
                Coat::Dark,
            ));
            parts.push(slab(
                [0.12, 0.12, 0.44],
                [e * (w + 0.01), QUAY + 1.13, MID + z],
                CREAM,
            ));
        }
        parts.push(slab(
            [0.12, 0.17, 2.0 * d + 0.12],
            [e * (w + 0.01), EAVES - 0.20, MID],
            Coat::Plain(Hue::Blue),
        ));
        parts.push(slab(
            [2.0 * w + 0.10, 0.17, 0.12],
            [0.0, EAVES - 0.202, MID + e * (d + 0.01)],
            Coat::Plain(Hue::Blue),
        ));
    }
    let face = MID - d;
    parts.extend(door([0.0, QUAY, face - 0.01], 0.0, [1.45, 1.75], RED));
    parts.extend(arch(
        [0.0, QUAY + 1.76, face - 0.02],
        0.74,
        [0.26, 0.24],
        [CREAM, Coat::Plain(Hue::Teal)],
    ));
    // A shell over the door, in the arch.
    parts.push(slab(
        [1.42, 0.62, 0.07],
        [0.0, QUAY + 2.05, face - 0.004],
        Coat::Plain(Hue::Blue),
    ));
    parts.extend(super::figures::scallop(
        [0.0, QUAY + 1.84, face - 0.08],
        0.52,
        9,
    ));
    for e in [-1.0, 1.0] {
        // Bands and studs across the door.
        for y in [0.40, 0.95, 1.45] {
            parts.extend(knob([e * 0.42, QUAY + y, face - 0.05], 0.045, Coat::Brass));
        }
        parts.extend(window(
            [e * 2.38, QUAY + 1.62, MID + d],
            PI,
            [0.62, 0.70],
            Some(Coat::Plain(Hue::Teal)),
        ));
    }
    parts
}

/// The cutter's hull over it all.
fn roof() -> Vec<Generator> {
    let copper = [Coat::Plain(Hue::Copper), Coat::Plain(Hue::Patina)];
    let blue = [BLUE, Coat::Plain(Hue::Sky)];
    let coats = [
        copper, copper, copper, copper, copper, [CREAM; 2], blue, blue, blue,
    ];
    let mut parts = HULL.laid(coats.len(), [-1.0, 1.0], &coats);
    parts.push(HULL.core(OAK));
    parts.extend(HULL.wale(0.64, 0.100, [-1.0, 0.985], Coat::Gold));
    parts.extend(HULL.wale(1.0, 0.095, [-1.01, 0.99], RED));
    parts.extend(HULL.quarters(0.09, RED));
    parts.push(HULL.keelson(0.12, 0.25, OAK));
    parts.extend(HULL.board(0.15, &[copper[0], copper[1], CREAM, BLUE, BLUE]));
    moved(parts, [-0.10, EAVES, MID])
}

/// The blast wall: battered, capped with white, the kraken over the front
/// of it with a small ship in its arms.
fn blast_wall() -> Vec<Generator> {
    let [z, high, half] = WALL;
    let mut parts = vec![
        firm(battered(
            [2.0 * half, high, 1.05],
            [0.0, QUAY - 0.04, z + 0.52],
            [0.04, 0.42],
            0.06,
            Coat::White,
        )),
        firm(worn(
            [2.0 * half - 0.05, 0.20, 0.78],
            0.06,
            [0.0, QUAY + high + 0.02, z + 0.52],
            Coat::Plain(Hue::Pink),
        )),
    ];
    for i in 0..7 {
        let x = -half + 0.38 + (2.0 * half - 0.76) * i as f32 / 6.0;
        parts.push(boss(
            [0.20, 0.17, 0.20],
            [7, 12],
            [x, QUAY + high + 0.17, z + 0.52],
            CREAM,
        ));
    }
    // Its face leans back; the figures lie on it.
    let lean = |y: f32| z + 0.012 + 0.21 * (y - QUAY) / high;
    let blue = Coat::Plain(Hue::Blue);
    let at = |x: f32, y: f32, r: f32| [x, QUAY + y, lean(QUAY + y) - 0.02, r];
    parts.push(boss(
        [0.52, 0.62, 0.17],
        [10, 20],
        [0.0, QUAY + 0.98, lean(QUAY + 0.98)],
        blue,
    ));
    for e in [-1.0, 1.0] {
        parts.push(boss(
            [0.13, 0.15, 0.06],
            [8, 12],
            [e * 0.20, QUAY + 0.80, lean(QUAY + 0.8) - 0.15],
            YELLOW,
        ));
        parts.push(boss(
            [0.05, 0.09, 0.04],
            [6, 10],
            [e * 0.19, QUAY + 0.79, lean(QUAY + 0.8) - 0.20],
            Coat::Dark,
        ));
        for (k, path) in [
            [
                at(e * 0.30, 0.52, 0.15),
                at(e * 0.85, 0.34, 0.13),
                at(e * 1.45, 0.62, 0.115),
                at(e * 1.72, 1.20, 0.095),
                at(e * 1.45, 1.68, 0.075),
                at(e * 1.08, 1.60, 0.060),
                at(e * 1.10, 1.30, 0.045),
                at(e * 1.30, 1.28, 0.030),
            ],
            [
                at(e * 0.25, 0.42, 0.13),
                at(e * 0.75, 0.13, 0.12),
                at(e * 1.50, 0.18, 0.105),
                at(e * 2.08, 0.42, 0.090),
                at(e * 2.36, 0.90, 0.072),
                at(e * 2.20, 1.32, 0.056),
                at(e * 1.98, 1.20, 0.042),
                at(e * 2.04, 1.02, 0.028),
            ],
        ]
        .into_iter()
        .enumerate()
        {
            let toward = if k == 0 {
                [0.0, 0.0, -1.0]
            } else {
                [0.0, 0.25, -0.97]
            };
            parts.extend(kraken_arm(&path, toward, blue));
        }
    }
    parts
}

fn build_tree() -> Generator {
    let (root, paving) = quay([8.6, 9.8], QUAY);
    let mut parts = vec![paving];
    parts.extend(house());
    parts.extend(roof());
    parts.extend(blast_wall());
    // Kegs under a tarpaulin by the door, shot, a red flag for danger.
    for (x, y, z, hue) in [
        (-2.35, 0.0, -1.55, Hue::Red),
        (-3.02, 0.0, -1.62, Hue::Red),
        (-2.70, 0.66, -1.58, Hue::Sun),
        (-2.62, 0.0, -2.20, Hue::Sun),
    ] {
        parts.extend(cask([x, QUAY + y, z], [0.29, 0.67], hue, Coat::Brass));
    }
    parts.extend(shot([2.75, QUAY - 0.01, -1.70], 0.125));
    let mast = [3.75, QUAY - 0.05, -2.9];
    parts.push(firm(spar(
        mast,
        [mast[0], 6.4, mast[2]],
        [0.10, 0.065],
        CREAM,
    )));
    parts.extend(knob([mast[0], 6.46, mast[2]], 0.12, Coat::Gold));
    parts.push(pennant([mast[0], 6.15, mast[2]], 2.0, RED));
    for y in [1.4, 2.6, 3.8] {
        parts.push(band([mast[0], y, mast[2]], 0.5, 0.106, RED));
    }
    // A lamp well away from the powder, behind its bracket on the mast.
    let (iron, end) = bracket([mast[0], 2.95, mast[2] - 0.08], 0.55);
    parts.extend(iron);
    parts.extend(hanging_lantern(end, 0.50, 0.05, Some(2.1)));
    // The keel's own weathercock: the sun on a rod against lightning.
    let ridge = [-1.6, EAVES + HULL.depth + 0.05, MID];
    parts.push(rod(
        ridge,
        [ridge[0], ridge[1] + 0.55, ridge[2]],
        0.035,
        Coat::Iron,
    ));
    parts.extend(sun([ridge[0], ridge[1] + 0.85, ridge[2]], 0.24, 10));
    parts.push(rope(
        [ridge[0], ridge[1] + 0.05, ridge[2]],
        [ridge[0] - 1.0, EAVES + 0.05, MID + 3.0],
        0.016,
    ));
    parts.extend(creeper(
        [3.62, QUAY - 0.02, 3.95],
        &[[3.70, 2.55, 3.0], [2.55, 2.35, 4.0], [3.72, 1.7, 1.9]],
        0.27,
    ));
    parts.extend(parrot(
        Mark::yawed([1.75, QUAY + WALL[1] + 0.34, WALL[0] + 0.50], -0.3, 0.9),
        true,
    ));
    for (x, z) in [(-3.9, 4.3), (4.0, -4.4), (-3.95, -4.35)] {
        parts.extend(tuft([x, QUAY - 0.04, z], 0.5, 7));
    }
    parts.push(limb(
        &[
            [-3.3, QUAY + 0.03, -3.1, 0.05],
            [-2.6, QUAY + 0.05, -2.95, 0.05],
        ],
        [7, 2],
        OAK,
    ));
    parts.push(cut_round(
        &[
            (0.0, 0.0),
            (0.18, 0.0),
            (0.22, 0.30),
            (0.19, 0.30),
            (0.16, 0.22),
            (0.0, 0.22),
        ],
        14,
        [2.0, QUAY - 0.01, -1.55],
        Coat::Upright(Hue::Teal, 0.08),
    ));
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing(8.2, 9.4, [0.0, 0.0], 8.0));
    root.audio = fx::harbour_swell();
    root
}
