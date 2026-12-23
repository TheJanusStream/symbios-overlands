//! Headland redoubt - a pirate leader for the crest. A low arrowhead of
//! coral stone whose point looks out to sea (-Z), four guns run out over its
//! two faces, and behind them a white round tower with a ship's mast set
//! through it: shrouds, a crow's nest with the lookout's lantern, a pennant.
//! The powder is kept dry under a turned-over longboat.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{
    attach, battered, bind_walls, boss, carried, cut_round, firm, footing, hoop, limb, nest,
    quat_y, slab, tipped, turns, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, SitePreference, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::cargo::{cask, crate_box};
use super::coats::{BLUE, CREAM, Coat, Hue, OAK, RED, TEAL};
use super::figures::{Mark, parrot, sun};
use super::guns::{gun, shot};
use super::hull::Hull;
use super::port::{creeper, door, merlon, tuft, window};
use super::rig::{band, bound, coil, knob, pennant, rod, rope, ship_lantern, shrouds, spar};
use super::{PORT_BAND, fx};

pub struct HeadlandRedoubt;

/// Spacing circle: the footing's half diagonal.
const CLEARANCE: f32 = 15.0;

impl CatalogueEntry for HeadlandRedoubt {
    fn slug(&self) -> &'static str {
        "headland_redoubt"
    }
    fn name(&self) -> &'static str {
        "Headland Redoubt"
    }
    fn description(&self) -> &'static str {
        "An arrowhead rampart with four guns, a white tower with a ship's mast through it, a crow's-nest light."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1796).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Pirate]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        PORT_BAND
    }
    fn site(&self) -> SitePreference {
        SitePreference::Crest
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
            min_spawn_dist: 40.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The rampart: half its width at the foot, its rear block's front and back,
/// the middle of the square set on its corner that makes the point, the
/// deck's height, and how far the walls lean in up to it.
const HALF: f32 = 9.0;
const REAR: [f32; 2] = [-2.0, 8.2];
const POINT: f32 = -2.0;
const DECK: f32 = 3.0;
const LEAN: f32 = 0.55;
/// Half a side of the point's square.
const SIDE: f32 = HALF * std::f32::consts::FRAC_1_SQRT_2;
/// The tower on the deck.
const TOWER: [f32; 2] = [0.0, 4.0];
const TOP: f32 = DECK + 5.9;
/// The crow's nest.
const NEST: f32 = 13.6;

fn rampart() -> Vec<Generator> {
    let deep = REAR[1] - REAR[0];
    let mid = (REAR[0] + REAR[1]) / 2.0;
    let mut parts = vec![firm(tipped(
        battered(
            [2.0 * SIDE, DECK + 0.33, 2.0 * SIDE],
            [0.0, -0.30, POINT],
            [LEAN / SIDE; 2],
            0.08,
            Coat::Coral,
        ),
        quat_y(FRAC_PI_4),
    ))];
    // The deck's paving, over the seam of the two blocks.
    let w = HALF - LEAN;
    parts.push(firm(slab(
        [2.0 * w - 0.6, 0.10, deep - LEAN - 0.4],
        [0.0, DECK + 0.045, mid + 0.1],
        Coat::Flags,
    )));
    parts.push(firm(tipped(
        slab(
            [2.0 * (SIDE - LEAN) - 0.5, 0.10, 2.0 * (SIDE - LEAN) - 0.5],
            [0.0, DECK + 0.052, POINT],
            Coat::Flags,
        ),
        quat_y(FRAC_PI_4),
    )));
    // The rear's parapet: low walls to either side, open at the stairs.
    let mut walls = Vec::new();
    for e in [-1.0, 1.0] {
        walls.push(firm(slab(
            [0.62, 0.72, deep - 1.1],
            [e * (w - 0.30), DECK + 0.33, mid + 0.25],
            Coat::White,
        )));
        walls.push(firm(slab(
            [w - 1.35, 0.715, 0.62],
            [e * (w + 1.35) / 2.0, DECK + 0.33, REAR[1] - LEAN - 0.32],
            Coat::White,
        )));
        for z in [0.6, 3.1, 5.6] {
            walls.extend(merlon(
                [e * (w - 0.30), DECK + 0.68, z],
                FRAC_PI_2,
                [1.24, 0.86, 0.68],
                Coat::White,
            ));
        }
        walls.push(rod(
            [e * (w + 0.12), DECK - 0.28, REAR[0] + 0.3],
            [e * (w + 0.12), DECK - 0.28, REAR[1] - LEAN + 0.1],
            0.14,
            CREAM,
        ));
        walls.push(rod(
            [e * (w + 0.10), DECK - 0.281, REAR[1] - LEAN + 0.10],
            [e * 1.3, DECK - 0.281, REAR[1] - LEAN + 0.10],
            0.138,
            CREAM,
        ));
    }
    parts.extend(bind_walls(walls));
    parts
}

/// One face of the point in its own frame - its wall's face at z = 0, the
/// deck behind it - with its parapet and its two guns.
fn face(e: f32) -> (Vec<Generator>, Vec<Generator>) {
    let half = SIDE - LEAN;
    let mut wall = vec![firm(slab(
        [2.0 * half, 0.50, 0.72],
        [0.0, DECK + 0.23, 0.34],
        Coat::White,
    ))];
    for (x, wide) in [(-half + 0.55, 1.15), (0.0, 1.75), (half - 0.75, 1.55)] {
        wall.extend(merlon(
            [x, DECK + 0.46, 0.34],
            0.0,
            [wide, 1.12, 0.78],
            Coat::White,
        ));
    }
    wall.push(rod(
        [-half - 0.1, DECK - 0.28, -0.13],
        [half + 0.1, DECK - 0.28, -0.13],
        0.145,
        CREAM,
    ));
    wall.push(rod(
        [-half - 0.1, DECK - 0.60, -0.10],
        [half + 0.1, DECK - 0.60, -0.10],
        0.080,
        Coat::Plain(Hue::Pink),
    ));
    // Between the merlons, clear of the other face's guns behind the point.
    let guns = [-2.55, 2.50]
        .into_iter()
        .flat_map(|x| gun([x, DECK + 0.09, 1.65], 0.0, 1.05))
        .collect();
    // The face looks half to the front, half to its side.
    let turn = quat_y(-e * FRAC_PI_4);
    let out = half * std::f32::consts::FRAC_1_SQRT_2;
    let at = [e * out, 0.0, POINT - out];
    (
        carried(bind_walls(wall), at, turn, 1.0),
        carried(guns, at, turn, 1.0),
    )
}

/// The tower: white, a pink band, a gallery with a roof of tiles round the
/// mast that stands up through it.
fn tower() -> Vec<Generator> {
    let [x, z] = TOWER;
    let foot = [x, DECK, z];
    let h = TOP - DECK;
    let mut parts = vec![
        firm(cut_round(
            &[
                (0.0, -0.1),
                (2.42, -0.1),
                (2.42, 0.42),
                (2.28, 0.50),
                (1.98, h - 0.95),
                (2.10, h - 0.88),
                (2.42, h - 0.42),
                (2.50, h - 0.38),
                (2.50, h),
                (0.0, h),
            ],
            22,
            foot,
            Coat::White,
        )),
        cut_round(
            &[(0.0, 0.0), (2.195, 0.0), (2.140, 0.92), (0.0, 0.92)],
            22,
            [x, DECK + 1.95, z],
            Coat::Plain(Hue::Pink),
        ),
    ];
    for (y, r, thick, coat) in [
        (DECK + 1.95, 2.17, 0.060, CREAM),
        (DECK + 2.87, 2.12, 0.060, CREAM),
        (TOP - 0.02, 2.48, 0.090, CREAM),
        (DECK + 0.45, 2.36, 0.070, Coat::Plain(Hue::Pink)),
    ] {
        parts.push(hoop([r, thick], [6, 30], [x, y, z], coat));
    }
    parts.extend(door([x, DECK + 0.08, z - 2.32], 0.0, [1.10, 2.05], TEAL));
    parts.extend(sun([x, DECK + 3.65, z - 2.13], 0.42, 14));
    for (yaw, y) in [
        (FRAC_PI_2, 3.35),
        (-FRAC_PI_2, 3.35),
        (PI, 3.35),
        (PI - 0.9, 1.35),
        (PI + 0.9, 1.35),
    ] {
        let r = 2.07 + 0.17 * (3.35 - y) / 2.0;
        let (s, c) = yaw.sin_cos();
        parts.extend(window(
            [x - r * s, DECK + y, z - r * c],
            yaw,
            [0.66, 0.95],
            Some(TEAL),
        ));
    }
    // The gallery's posts, its rail, its hat of tiles.
    for (i, turn) in turns(8) {
        let (s, c) = (turn + PI / 8.0).sin_cos();
        let at = |r: f32, y: f32| [x + r * c, y, z + r * s];
        parts.push(rod(at(2.22, TOP - 0.05), at(2.10, TOP + 1.95), 0.070, OAK));
        let next = turn + PI / 8.0 + TAU / 8.0;
        for (y, thick, coat) in [(TOP + 0.80, 0.050, RED), (TOP + 0.42, 0.035, CREAM)] {
            let [ns, nc] = [next.sin(), next.cos()];
            parts.push(rod(
                at(2.18, y),
                [x + 2.18 * nc, y, z + 2.18 * ns],
                thick - 0.001 * (i % 2) as f32,
                coat,
            ));
        }
    }
    parts.push(firm(cut_round(
        &[
            (0.0, 0.0),
            (2.62, -0.05),
            (2.68, 0.06),
            (1.70, 0.62),
            (0.85, 1.35),
            (0.42, 2.05),
            (0.0, 2.10),
        ],
        24,
        [x, TOP + 1.92, z],
        Coat::Tile,
    )));
    parts.push(hoop([2.66, 0.055], [6, 30], [x, TOP + 1.93, z], RED));
    parts
}

/// The mast through the tower, its nest and its light.
fn mast() -> Vec<Generator> {
    let [x, z] = TOWER;
    let head = NEST + 3.5;
    let mut parts = vec![
        spar([x, TOP + 3.4, z], [x, NEST + 1.3, z], [0.21, 0.15], CREAM),
        spar(
            [x, NEST - 0.3, z - 0.22],
            [x, head, z - 0.22],
            [0.10, 0.055],
            RED,
        ),
        boss([0.14; 3], [8, 12], [x, head + 0.08, z - 0.22], Coat::Gold),
        pennant([x, head - 0.25, z - 0.22], 3.0, RED),
        cut_round(
            &[
                (0.0, 0.0),
                (0.62, 0.0),
                (0.84, 0.92),
                (0.77, 0.92),
                (0.57, 0.12),
                (0.0, 0.12),
            ],
            18,
            [x, NEST, z],
            Coat::Upright(Hue::Sun, 0.16),
        ),
    ];
    for (y, r, coat) in [
        (0.04, 0.64, Coat::Gold),
        (0.48, 0.755, RED),
        (0.92, 0.815, Coat::Gold),
    ] {
        parts.push(hoop([r, 0.036], [6, 24], [x, NEST + y, z], coat));
    }
    for i in 0..2 {
        parts.push(band(
            [x, TOP + 4.1 + 0.55 * i as f32 * 2.0, z],
            0.45,
            0.205,
            BLUE,
        ));
    }
    parts.push(limb(
        &[
            [x - 2.3, NEST - 1.15, z - 0.20, 0.045],
            [x, NEST - 1.05, z - 0.24, 0.085],
            [x + 2.3, NEST - 1.15, z - 0.20, 0.045],
        ],
        [8, 3],
        OAK,
    ));
    for e in [-1.0, 1.0] {
        parts.extend(knob(
            [x + e * 2.3, NEST - 1.15, z - 0.20],
            0.075,
            Coat::Gold,
        ));
        // Shrouds from the nest to the rampart's corners.
        let feet = [-0.55, 0.35, 1.25].map(|d| [x + e * 6.9, DECK + 0.68, z + 0.2 + d]);
        parts.extend(shrouds([x + e * 0.2, NEST - 0.15, z], &feet, 12, 0.028));
    }
    // The lookout's lantern on an iron arm out of the nest.
    let lamp = [x, NEST + 1.02, z - 0.92];
    parts.push(limb(
        &[
            [x, NEST + 0.35, z - 0.68, 0.035],
            [x, NEST + 0.62, z - 0.90, 0.035],
            [x, NEST + 1.04, z - 0.92, 0.040],
        ],
        [6, 3],
        Coat::Iron,
    ));
    parts.extend(ship_lantern(lamp, 0.95, Some(NEST + 1.4 - DECK)));
    parts
}

/// The boat over the powder house.
const BOAT: Hull = Hull {
    fore: 2.75,
    aft: 2.45,
    beam: 1.45,
    depth: 1.05,
    sheer: [0.42, 0.18],
    rocker: [0.34, 0.12],
    rake: 0.20,
    transom: 0.68,
    bilge: 1.40,
    strakes: 5,
    over: true,
};

fn powder_house() -> Vec<Generator> {
    let blue = Coat::Plain(Hue::Blue);
    let mut parts = vec![
        firm(slab([4.0, 1.62, 2.3], [0.0, 0.77, 0.0], Coat::Rose)),
        firm(slab([1.0, 1.35, 0.10], [0.3, 0.70, -1.16], RED)),
        slab([1.3, 0.14, 0.24], [0.3, 1.45, -1.18], CREAM),
    ];
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.13, 1.42, 0.2],
            [0.3 + e * 0.55, 0.70, -1.17],
            CREAM,
        ));
        parts.push(slab(
            [1.02, 0.06, 0.05],
            [0.3, 0.70 + e * 0.4, -1.215],
            Coat::Iron,
        ));
        for z in [-1.0, 1.0] {
            parts.push(firm(battered(
                [0.5, 1.5, 0.5],
                [e * 2.0, -0.02, z],
                [0.35; 2],
                0.05,
                Coat::White,
            )));
        }
    }
    let white = [CREAM, Coat::Plain(Hue::Bone)];
    let mut roof = BOAT.laid(
        7,
        [-1.0, 1.0],
        &[white, white, white, white, [blue; 2], [blue; 2], [blue; 2]],
    );
    roof.push(BOAT.core(OAK));
    roof.extend(BOAT.quarters(0.06, RED));
    roof.extend(BOAT.wale(0.62, 0.04, [-1.0, 0.985], Coat::Gold));
    roof.extend(BOAT.wale(1.0, 0.065, [-1.01, 0.99], RED));
    roof.push(BOAT.keelson(0.085, 0.18, OAK));
    roof.extend(BOAT.board(0.10, &[CREAM, blue]));
    parts.extend(super::hull::moved(roof, [-0.05, 1.60, 0.0]));
    carried(parts, [-5.35, DECK + 0.08, 4.6], quat_y(0.35), 1.0)
}

/// Seven solid steps up to the open back.
fn stairs() -> Vec<Generator> {
    const STEPS: usize = 8;
    let back = REAR[1] - LEAN + 0.25;
    (0..STEPS)
        .map(|i| {
            let top = (DECK + 0.06) * (STEPS - i) as f32 / STEPS as f32;
            firm(slab(
                [2.5 - 0.004 * i as f32, top + 0.40, 0.50],
                [0.0, top / 2.0 - 0.20, back + 0.42 * i as f32],
                Coat::White,
            ))
        })
        .collect()
}

fn build_tree() -> Generator {
    let deep = REAR[1] - REAR[0];
    let root = firm(battered(
        [2.0 * HALF, DECK + 0.30, deep],
        [0.0, -0.30, (REAR[0] + REAR[1]) / 2.0],
        [LEAN / HALF, 2.0 * LEAN / deep],
        0.08,
        Coat::Coral,
    ));
    let mut parts = rampart();
    for e in [-1.0, 1.0] {
        let (wall, guns) = face(e);
        parts.extend(wall);
        parts.extend(guns);
    }
    // A little sentry's bell and a sun on the very point.
    let tip = POINT - (SIDE - LEAN) * std::f32::consts::SQRT_2;
    parts.push(firm(worn(
        [0.95, 1.55, 0.95],
        0.12,
        [0.0, DECK + 0.72, tip + 0.62],
        Coat::White,
    )));
    parts.push(boss(
        [0.42, 0.36, 0.42],
        [8, 14],
        [0.0, DECK + 1.62, tip + 0.62],
        Coat::Copper,
    ));
    parts.extend(knob([0.0, DECK + 2.05, tip + 0.62], 0.10, Coat::Gold));
    parts.extend(tower());
    parts.extend(mast());
    parts.extend(powder_house());
    parts.extend(stairs());
    let floor = DECK + 0.09;
    for (x, z) in [(0.0, -4.4), (-3.0, -1.3)] {
        parts.extend(shot([x, floor, z], 0.125));
    }
    parts.extend(cask([4.3, floor, 5.4], [0.36, 0.9], Hue::Sun, Coat::Brass));
    parts.extend(cask([5.15, floor, 5.1], [0.36, 0.9], Hue::Red, Coat::Brass));
    parts.extend(crate_box(
        [5.9, floor, 6.2],
        [1.1, 0.85, 0.9],
        0.2,
        Hue::Sun,
    ));
    parts.extend(coil([3.2, floor, 3.0], 0.36, 3));
    parts.extend(parrot(
        Mark::yawed([5.9, floor + 0.88, 6.2], 0.5, 1.0),
        true,
    ));
    parts.push(rope(
        [2.3, NEST - 1.12, TOWER[1] - 0.2],
        [3.2, floor + 0.2, 3.0],
        0.018,
    ));
    parts.extend(creeper(
        [HALF - 0.1, 0.0, 6.9],
        &[
            [HALF - 0.6, 2.7, 6.2],
            [HALF - 0.55, 2.5, 7.4],
            [HALF - 0.4, 1.6, 5.0],
        ],
        0.30,
    ));
    for (x, z) in [(-7.4, -4.6), (7.0, -5.2), (-2.6, -9.8), (3.4, 9.3)] {
        parts.extend(tuft([x, -0.05, z], 0.6, 8));
    }
    let mut root = nest(root, bound(parts));
    attach(&mut root, footing(17.4, 9.6, [0.0, 3.2], CLEARANCE));
    // The point has a footing of its own, turned as it is.
    attach(
        &mut root,
        tipped(
            footing(12.2, 12.2, [0.0, POINT], CLEARANCE),
            quat_y(FRAC_PI_4),
        ),
    );
    root.audio = fx::harbour_swell();
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::util::has_emissive;

    /// The lantern on the crest is seen from the sea: it is on at every
    /// hour.
    #[test]
    fn its_lookout_is_lit() {
        assert!(has_emissive(&HeadlandRedoubt.build("")));
    }
}
