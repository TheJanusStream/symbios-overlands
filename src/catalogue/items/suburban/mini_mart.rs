//! The market on the corner, built to be seen from a moving car: one roof
//! that sweeps up to the street, glass that leans out under it, a sandstone
//! wall that goes through both and carries the sign. An ice-cream cone taller
//! than any customer stands on the roof.
//!
//! The front is at `-Z`. Shelves and counter are really there, behind real
//! glass.

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, cushion, drum, firm, footing, hoop, id_quat, jitter, limb,
    nest, quat_x, slab, thrown, tipped, tooth, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{BUTTER, Coat, WHITE, card};
use super::garden::{cutout, screen, sheet, starburst, stood, tub};
use super::house::{LEFT, REAR, RIGHT, can, door, slope, window_at};

pub struct MiniMart;

impl CatalogueEntry for MiniMart {
    fn slug(&self) -> &'static str {
        "mini_mart"
    }
    fn name(&self) -> &'static str {
        "Mini-Mart"
    }
    fn description(&self) -> &'static str {
        "Corner market under one roof that sweeps up to the street, a giant ice-cream cone on top."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.0,
            min_spawn_dist: 30.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

const FLOOR: f32 = 0.18;
const HALF: f32 = 4.1;
const FACE: f32 = -2.4;
const BACK: f32 = 2.9;
/// The roof's underside at the back wall, at the glass, and at its lip.
const LOW: f32 = 2.75;
const HIGH: f32 = 4.10;
const LIP: f32 = 4.55;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [2.0 * HALF + 0.9, FLOOR + 0.06, 7.6],
        [0.0, FLOOR / 2.0 - 0.03, -0.55],
        Coat::Terrazzo,
    ));
    let mut root = nest(floor, vec![roof()]);
    let mut parts = walls();
    parts.extend(glass());
    parts.extend(shelves());
    parts.extend(forecourt());
    parts.extend(sign());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, footing(8.6, 7.1, [0.0, -0.4], 6.0));
    root
}

/// How high the roof's underside is at `z`.
fn under(z: f32) -> f32 {
    LOW + (HIGH - LOW) * (BACK - z) / (BACK - FACE)
}

/// The roof that sweeps up: one tray, its lip lit from below, the cone.
fn roof() -> Generator {
    let wide = [-HALF - 0.55, HALF + 0.55];
    let mut parts = slope(
        [-BACK - 0.6, under(BACK + 0.6)],
        [4.15, under(-4.15)],
        wide,
        Coat::RoseTiles,
    );
    // Tapered ribs under the overhang, white, out to the lip.
    for x in [-3.9, -2.0, 0.0, 2.0, 3.9] {
        let end = [x, under(-4.0) - 0.05, -4.0, 0.035];
        parts.push(limb(
            &[[x, under(FACE) - 0.16, FACE + 0.1, 0.13], end],
            [6, 2],
            Coat::White,
        ));
    }
    // The lip: a deep fascia with a tube along it.
    let y = LIP - 0.02;
    parts.push(firm(slab(
        [2.0 * HALF + 1.2, 0.46, 0.10],
        [0.0, y, -4.19],
        Coat::White,
    )));
    parts.push(slab(
        [2.0 * HALF + 0.9, 0.055, 0.05],
        [0.0, y - 0.10, -4.255],
        Coat::Neon,
    ));
    for i in 0..13 {
        let x = -3.9 + 0.65 * i as f32;
        let coat = [Coat::Tangerine, Coat::Turquoise, Coat::Lemon][i % 3];
        parts.push(slab([0.17, 0.17, 0.05], [x, y + 0.08, -4.245], coat));
    }
    parts.extend(cone([2.4, under(-3.3) + 0.20, -3.3], 2.45));
    // The canopy over the walk.
    parts.push(firm(slab(
        [4.6, 0.16, 1.9],
        [1.75, 2.72, FACE - 0.85],
        Coat::White,
    )));
    parts.push(slab(
        [4.3, 0.05, 0.05],
        [1.75, 2.66, FACE - 1.80],
        Coat::Neon,
    ));
    for x in [-0.30, 3.80] {
        parts.push(firm(drum(
            0.045,
            2.70,
            10,
            [x, 1.35, FACE - 1.62],
            Coat::White,
        )));
    }
    let beam = firm(slab(
        [2.0 * HALF, 0.24, 0.26],
        [0.0, HIGH - 0.18, FACE + 0.13],
        Coat::White,
    ));
    nest(beam, bind_walls(parts))
}

/// A cone `h` high standing on its tip in a chrome cup: wafer, two scoops, a
/// cherry.
fn cone(foot: [f32; 3], h: f32) -> Vec<Generator> {
    let [x, y, z] = foot;
    let r = h * 0.20;
    let brim = y + h * 0.55;
    vec![
        firm(tooth(r, h * 0.55, 16, [x, y + h * 0.275, z], Coat::Shakes)),
        hoop([r * 0.98, r * 0.12], [6, 20], [x, brim, z], Coat::Lemon),
        firm(boss(
            [r * 1.10, r * 0.95, r * 1.10],
            [10, 18],
            [x, brim + r * 0.60, z],
            Coat::Flamingo,
        )),
        boss(
            [r * 0.88, r * 0.80, r * 0.88],
            [10, 16],
            [x, brim + r * 1.65, z],
            Coat::White,
        ),
        boss(
            [r * 0.24; 3],
            [8, 12],
            [x, brim + r * 2.50, z],
            Coat::Tangerine,
        ),
        limb(
            &[
                [x, brim + r * 2.65, z, 0.016],
                [x + 0.05, brim + r * 2.95, z, 0.013],
                [x + 0.14, brim + r * 3.1, z, 0.012],
            ],
            [5, 2],
            Coat::Box,
        ),
        drum(0.17, 0.32, 14, [x, y + 0.10, z], Coat::Chrome),
    ]
}

fn walls() -> Vec<Generator> {
    let boards = Coat::Boards(BUTTER);
    let mut parts = vec![firm(slab(
        [2.0 * HALF, LOW - FLOOR + 0.02, 0.22],
        [0.0, (LOW + FLOOR) / 2.0, BACK - 0.11],
        boards,
    ))];
    // The end walls: solid to the back wall's height, a sloping cheek over.
    let deep = BACK - FACE;
    for s in [-1.0, 1.0] {
        let x = s * (HALF - 0.11);
        parts.push(firm(slab(
            [0.22, LOW - FLOOR, deep - 0.02],
            [x, (LOW + FLOOR) / 2.0, (BACK + FACE) / 2.0],
            boards,
        )));
        let rise = HIGH - LOW + 0.02;
        parts.push(cutout(
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
            [deep - 0.04, rise],
            [x, LOW - 0.01 + rise / 2.0, (BACK + FACE) / 2.0],
            crate::catalogue::items::util::quat_y(LEFT),
            Coat::Pane,
        ));
        parts.push(slab(
            [0.26, HIGH - FLOOR - 0.1, 0.18],
            [x, (HIGH + FLOOR) / 2.0 - 0.05, FACE + 0.08],
            Coat::White,
        ));
        parts.push(slab(
            [0.25, LOW - FLOOR - 0.02, 0.18],
            [x, (LOW + FLOOR) / 2.0, BACK - 0.08],
            Coat::White,
        ));
        parts.push(slab(
            [0.27, 0.10, deep - 0.04],
            [x, LOW - 0.02, (BACK + FACE) / 2.0],
            Coat::White,
        ));
    }
    parts.extend(window_at([-HALF, 1.70, 0.8], LEFT, [2.0, 0.9], 3, None));
    parts.extend(window_at([HALF, 1.70, 0.8], RIGHT, [2.0, 0.9], 3, None));
    parts.extend(window_at([-1.9, 1.95, BACK], REAR, [1.6, 0.7], 2, None));
    parts.extend(stood(door(Coat::Turquoise), [1.6, FLOOR, BACK], REAR));
    // At the back: crates and two bins, for deliveries.
    for (i, [x, y]) in [[-0.1, 0.0], [-0.72, 0.0], [-0.38, 0.36]]
        .into_iter()
        .enumerate()
    {
        let coat = [Coat::Wood, Coat::Lemon, Coat::Wood][i];
        parts.push(firm(slab(
            [0.56, 0.35, 0.42],
            [x, y + 0.175, BACK + 0.36],
            coat,
        )));
    }
    parts.extend(can(0.25, 0.80, [3.1, 0.0, BACK + 0.36], Coat::Turquoise));
    parts.extend(can(0.25, 0.80, [3.7, 0.0, BACK + 0.40], Coat::White));
    parts
}

/// The front: leaning glass in white bars over a sandstone foot, the double
/// door in the middle.
fn glass() -> Vec<Generator> {
    let foot = 0.66;
    let head = 2.62;
    let lean = 0.17_f32;
    let mut parts = Vec::new();
    let bays = [(-4.0, -1.55, 2), (0.85, 4.0, 3)];
    for (from, to, panes) in bays {
        let [mid, wide] = [(from + to) / 2.0, to - from];
        parts.push(firm(slab(
            [wide - 0.03, foot - FLOOR, 0.42],
            [mid, (foot + FLOOR) / 2.0, FACE + 0.10],
            Coat::Sandstone,
        )));
        parts.push(slab(
            [wide, 0.07, 0.56],
            [mid, foot + 0.02, FACE + 0.08],
            Coat::White,
        ));
        let long = (head - foot) / lean.cos();
        let y = (head + foot) / 2.0;
        let glass = card(WHITE, [panes, 1], [0.02, 0.02, 0.0]);
        let at = [mid, y, FACE - 0.02];
        parts.push(sheet([wide - 0.02, long], at, quat_x(-lean), glass, true));
        for i in 0..=panes {
            let x = from + wide * i as f32 / panes as f32;
            let bar = slab([0.09, long, 0.11], [x, y, FACE - 0.02], Coat::White);
            parts.push(tipped(bar, quat_x(-lean)));
        }
    }
    // The door: two leaves of glass in chrome, tangerine pulls.
    let [from, to] = [-1.45, 0.75];
    let mid = (from + to) / 2.0;
    for s in [-1.0, 1.0] {
        let x = mid + s * 0.55;
        let leaf = card([0.62, 0.64, 0.66], [1, 1], [0.07, 0.0, 0.0]);
        let at = [x, FLOOR + 1.07, FACE + 0.06];
        parts.push(sheet([1.02, 2.12], at, id_quat(), leaf, true));
        parts.push(slab(
            [0.07, 0.62, 0.10],
            [mid + s * 0.13, FLOOR + 1.10, FACE - 0.01],
            Coat::Tangerine,
        ));
        parts.push(slab(
            [0.11, 2.4, 0.20],
            [mid + s * 1.13, FLOOR + 1.2, FACE + 0.06],
            Coat::White,
        ));
    }
    parts.push(slab(
        [2.2, 0.10, 0.18],
        [mid, FLOOR + 2.18, FACE + 0.06],
        Coat::White,
    ));
    // High glass from the head of all that up to the roof.
    let low = head - 0.02;
    let rise = HIGH - 0.28 - low;
    parts.push(slab(
        [2.0 * HALF - 0.4, rise, 0.06],
        [0.0, low + rise / 2.0, FACE + 0.12],
        Coat::Pane,
    ));
    parts.push(slab(
        [2.0 * HALF - 0.3, 0.14, 0.20],
        [0.0, low, FACE + 0.10],
        Coat::White,
    ));
    for x in [-2.6, -1.3, 0.0, 1.3, 2.6] {
        parts.push(slab(
            [0.08, rise, 0.12],
            [x, low + rise / 2.0, FACE + 0.10],
            Coat::White,
        ));
    }
    parts
}

/// What is for sale: shelves of tins in rows, the counter with its till, a
/// lit wall behind them.
fn shelves() -> Vec<Generator> {
    let far = 1.1;
    let mut parts = vec![
        slab([2.0 * HALF - 0.5, 2.35, 0.06], [0.0, 1.38, far], Coat::Room),
        firm(slab(
            [1.7, 0.92, 0.55],
            [-2.75, FLOOR + 0.46, -0.6],
            Coat::Turquoise,
        )),
        slab([1.8, 0.06, 0.65], [-2.75, FLOOR + 0.95, -0.6], Coat::White),
        worn(
            [0.38, 0.32, 0.34],
            0.05,
            [-2.95, FLOOR + 1.14, -0.6],
            Coat::Chrome,
        ),
    ];
    let coats = [
        Coat::Tangerine,
        Coat::Lemon,
        Coat::Turquoise,
        Coat::Coral,
        Coat::Mint,
        Coat::White,
    ];
    for shelf in 0..4 {
        let y = 0.62 + 0.48 * shelf as f32;
        parts.push(slab([5.2, 0.05, 0.36], [1.05, y, far - 0.22], Coat::White));
        let mut x = -1.45;
        let mut i = 0;
        while x < 3.5 {
            let wide = 0.24 + 0.07 * jitter(i, shelf);
            let high = 0.27 + 0.07 * jitter(i, shelf + 9);
            let coat = coats[(i * 5 + shelf * 2) % 6];
            parts.push(slab(
                [wide, high, 0.20],
                [x + wide / 2.0, y + 0.02 + high / 2.0, far - 0.24],
                coat,
            ));
            x += wide + 0.05;
            i += 1;
        }
    }
    parts
}

/// Under the canopy: oranges and melons in crates, a gum-ball machine, the
/// ice chest, a bench.
fn forecourt() -> Vec<Generator> {
    // The lamp under the canopy.
    let mut parts = vec![
        drum(0.012, 0.30, 6, [0.55, 2.56, FACE - 0.85], Coat::Iron),
        lit(
            boss(
                [0.15, 0.13, 0.15],
                [8, 14],
                [0.55, 2.36, FACE - 0.85],
                Coat::Lamp,
            ),
            Lamp::Bulb { over: 2.2 },
        ),
    ];
    for (i, x) in [1.35, 2.15, 2.95].into_iter().enumerate() {
        let z = FACE - 0.55;
        let tilt = quat_x(-0.35);
        parts.push(firm(slab(
            [0.72, 0.42, 0.50],
            [x, FLOOR + 0.21, z],
            Coat::Wood,
        )));
        parts.push(tipped(
            slab([0.74, 0.16, 0.56], [x, FLOOR + 0.52, z - 0.02], Coat::Lemon),
            tilt,
        ));
        let fruit = [Coat::Tangerine, Coat::Box, Coat::Coral][i];
        for k in 0..6 {
            let [dx, dz] = [(k % 3) as f32 * 0.22 - 0.22, (k / 3) as f32 * 0.22 - 0.12];
            let at = [x + dx, FLOOR + 0.66 + dz * 0.36, z + dz];
            parts.push(boss([0.105, 0.095, 0.105], [6, 9], at, fruit));
        }
    }
    // The gum-ball machine.
    let [x, z] = [-1.75, FACE - 0.42];
    parts.extend([
        firm(thrown(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.17, 0.04),
                (0.04, 0.10),
                (0.04, 0.62),
                (0.13, 0.70),
                (0.13, 0.86),
                (0.0, 0.86),
            ],
            14,
            [x, FLOOR, z],
            Coat::Tangerine,
        )),
        boss(
            [0.19, 0.19, 0.19],
            [10, 16],
            [x, FLOOR + 1.03, z],
            Coat::Lemon,
        ),
        drum(0.09, 0.07, 14, [x, FLOOR + 1.22, z], Coat::Tangerine),
    ]);
    // The ice chest, its lid frosted.
    parts.extend([
        firm(cushion(
            [0.68, 0.48, 0.36],
            [0.25, 0.25],
            [10, 20],
            [-2.95, FLOOR + 0.48, FACE - 0.55],
            Coat::Powder,
        )),
        slab(
            [1.30, 0.07, 0.68],
            [-2.95, FLOOR + 0.95, FACE - 0.55],
            Coat::White,
        ),
        slab(
            [0.70, 0.20, 0.02],
            [-2.95, FLOOR + 0.55, FACE - 0.915],
            Coat::White,
        ),
    ]);
    parts.extend(tub(0.34, [-4.25, FLOOR - 0.02, FACE - 1.35]));
    parts.extend(stood(screen(1.4, 1.5), [4.75, 0.0, FACE - 0.6], RIGHT));
    parts
}

/// The wall that goes up through the roof, and the sign on it: three panels
/// set out of line, an arrow that points at the door, a star.
fn sign() -> Vec<Generator> {
    let [x, z] = [-4.45, -3.05];
    let top = 6.6;
    let mut parts = vec![
        firm(slab([0.62, top, 1.35], [x, top / 2.0, z], Coat::Sandstone)),
        slab([0.74, 0.12, 1.47], [x, top + 0.02, z], Coat::White),
    ];
    let face = z - 0.72;
    for (i, [dx, y, w, h]) in [
        [0.55, 5.75, 2.3, 0.85],
        [0.85, 4.98, 1.9, 0.62],
        [0.45, 6.42, 1.5, 0.46],
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Tangerine, Coat::Turquoise, Coat::Lemon][i];
        let out = face - 0.05 * i as f32;
        parts.push(firm(worn([w, h, 0.22], 0.04, [x + dx, y, out], coat)));
        // A line of light on each, and marks nobody can read.
        parts.push(slab(
            [w - 0.4, 0.06, 0.05],
            [x + dx, y - h * 0.30, out - 0.12],
            Coat::Neon,
        ));
        for k in 0..4 {
            let at = x + dx - w * 0.30 + w * 0.20 * k as f32;
            let wide = 0.10 + 0.05 * jitter(k, i).abs();
            parts.push(slab(
                [wide * w * 0.5, h * 0.34, 0.04],
                [at, y + h * 0.10, out - 0.12],
                Coat::White,
            ));
        }
    }
    parts.push(drum(0.03, 1.1, 8, [x + 0.2, top + 0.55, z], Coat::White));
    parts.extend(starburst(
        0.72,
        [x + 0.2, top + 1.25, z],
        Coat::Lemon,
        Coat::Tangerine,
    ));
    // The arrow, a hoop of lamps that bends down to the door.
    parts.push(limb(
        &[
            [x + 1.75, 5.80, face - 0.02, 0.05],
            [x + 2.15, 5.70, face - 0.02, 0.05],
            [x + 2.35, 5.30, face - 0.02, 0.05],
            [x + 2.35, 4.95, face - 0.02, 0.05],
        ],
        [8, 3],
        Coat::White,
    ));
    let tip = tooth(
        0.19,
        0.34,
        4,
        [x + 2.35, 4.80, face - 0.02],
        Coat::Tangerine,
    );
    parts.push(tip);
    parts
}
