//! The house of the brochure: one storey of mint boards under a butterfly
//! roof, its wings lifted off the walls by a band of high glass. A chimney of
//! split sandstone goes up through it, the living room shows itself behind a
//! picture window, and the front door is tangerine. In front a kidney lawn
//! with its flamingos and a sprinkler, behind it the pool.
//!
//! The front is at `-Z`. The roof is one part with everything it carries, so
//! a ruin loses it whole.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, cushion, drum, firm, footing, id_quat, limb, nest, quat_x,
    quat_z, slab, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, MINT, WHITE, card};
use super::fx;
use super::garden::{
    Neck, ball, beach_ball, cutout, flamingo, kidney, lounger, parasol, screen, sheet, starburst,
    stood, tub,
};
use super::house::{
    FALLS_LEFT, FALLS_RIGHT, FRONT, LEFT, REAR, RIGHT, chimney, door, doorstep, high_glass,
    number_plate, porch_lamp, tray, window_at,
};

pub struct SuburbanHouse;

impl CatalogueEntry for SuburbanHouse {
    fn slug(&self) -> &'static str {
        "suburban_house"
    }
    fn name(&self) -> &'static str {
        "Suburban House"
    }
    fn description(&self) -> &'static str {
        "Mint house under a butterfly roof: sandstone chimney, tangerine door, a picture window, and a pool behind."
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
            clearance: 7.0,
            min_spawn_dist: 28.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor, the walls' faces, and the height of the walls' head.
const FLOOR: f32 = 0.24;
const EAST: f32 = 5.9;
const WEST: f32 = -5.9;
const FACE: f32 = -2.6;
const BACK: f32 = 3.0;
const HEAD: f32 = 2.75;
/// The butterfly: where its valley runs, how high, and how it climbs.
const VALLEY: f32 = -1.5;
const LIFT: f32 = 0.10;
const SLOPE: f32 = 0.21;
const EAVES: f32 = 0.55;
/// The living room's window: its middle, its width, its sill and its head.
const ROOM: f32 = 3.95;
const WIDE: f32 = 3.3;
const SILL: f32 = 0.72;
const LINTEL: f32 = 2.50;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [EAST - WEST + 0.9, FLOOR + 0.06, BACK - FACE + 1.5],
        [0.0, FLOOR / 2.0 - 0.03, 0.1],
        Coat::Terrazzo,
    ));
    let mut root = nest(floor, vec![roof()]);
    let mut parts = walls();
    parts.extend(parlour());
    parts.extend(front());
    parts.extend(rear());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    attach(&mut root, fx::sprinkler_mist([2.2, 0.50, -4.7], 0x5EDA));
    attach(&mut root, footing(12.2, 6.6, [0.0, 0.2], 7.0));
    root.audio = fx::birdsong();
    root
}

/// How high the roof's underside is over `x`.
fn under(x: f32) -> f32 {
    HEAD + LIFT + SLOPE * (x - VALLEY).abs()
}

/// The roof: two trays, the glass under them front and back, the beams that
/// show, and the aerial.
fn roof() -> Generator {
    let deep = [FACE - 1.35, BACK + 0.95];
    let [w, e] = [WEST - EAVES, EAST + EAVES];
    let mut parts = tray(
        [w, under(w)],
        [VALLEY + 0.05, HEAD + LIFT],
        deep,
        Coat::Shakes,
    );
    let deep = [deep[0] - 0.01, deep[1] + 0.01];
    parts.extend(tray(
        [VALLEY - 0.05, HEAD + LIFT],
        [e, under(e)],
        deep,
        Coat::Shakes,
    ));
    for z in [FACE + 0.06, BACK - 0.06] {
        let rise = |x: f32| under(x) - HEAD + 0.03;
        parts.push(high_glass(
            &FALLS_RIGHT,
            [WEST + 0.1, VALLEY],
            HEAD,
            rise(WEST),
            z,
        ));
        parts.push(high_glass(
            &FALLS_LEFT,
            [VALLEY, EAST - 0.1],
            HEAD,
            rise(EAST),
            z,
        ));
    }
    // Bars in the high glass, and the rafters that run out over the door.
    for x in [-4.4, -2.9, 0.4, 2.2, 4.0] {
        let high = under(x) - HEAD;
        parts.push(slab(
            [0.09, high, 0.12],
            [x, HEAD + high / 2.0, FACE + 0.03],
            Coat::White,
        ));
        parts.push(slab(
            [0.09, high, 0.12],
            [x, HEAD + high / 2.0, BACK - 0.03],
            Coat::White,
        ));
    }
    for x in [-5.6, -3.6, 0.3, 2.9, 5.6] {
        let y = under(x) - 0.075;
        parts.push(slab([0.13, 0.17, 1.45], [x, y, FACE - 0.55], Coat::Wood));
    }
    let beam = firm(slab(
        [EAST - WEST - 0.02, 0.20, 0.30],
        [0.0, HEAD - 0.08, FACE + 0.14],
        Coat::White,
    ));
    parts.push(slab(
        [EAST - WEST - 0.02, 0.20, 0.30],
        [0.0, HEAD - 0.08, BACK - 0.14],
        Coat::White,
    ));
    parts.extend(super::house::aerial(1.9, [-4.2, under(-4.2) + 0.1, 1.6]));
    nest(beam, bind_walls(parts))
}

/// The four walls round the rooms.
fn walls() -> Vec<Generator> {
    let mint = Coat::Boards(MINT);
    let deep = BACK - FACE;
    let mid = (BACK + FACE) / 2.0;
    let front = |from: f32, to: f32, low: f32, high: f32, coat: Coat| {
        firm(slab(
            [to - from, high - low, 0.20],
            [(from + to) / 2.0, (low + high) / 2.0, FACE + 0.10],
            coat,
        ))
    };
    let [a, b] = [ROOM - WIDE / 2.0, ROOM + WIDE / 2.0];
    let mut parts = vec![
        front(WEST + 0.02, 1.0, FLOOR, HEAD - 0.17, mint),
        front(1.0, a, FLOOR, HEAD - 0.17, mint),
        front(b, EAST - 0.02, FLOOR, HEAD - 0.17, mint),
        front(a, b, FLOOR, SILL, Coat::Sandstone),
        front(a, b, LINTEL, HEAD - 0.17, mint),
        firm(slab(
            [EAST - WEST - 0.04, HEAD - 0.17 - FLOOR, 0.20],
            [0.0, (HEAD - 0.17 + FLOOR) / 2.0, BACK - 0.10],
            mint,
        )),
    ];
    // The end walls run up to the roof's underside.
    for (x, s) in [(WEST, 1.0), (EAST, -1.0)] {
        let high = under(x) - FLOOR - 0.03;
        parts.push(firm(slab(
            [0.20, high, deep - 0.02],
            [x + s * 0.10, FLOOR + high / 2.0, mid],
            mint,
        )));
        for z in [FACE + 0.02, BACK - 0.02] {
            parts.push(slab(
                [0.24, high - 0.01, 0.16],
                [x + s * 0.09, FLOOR + high / 2.0, z],
                Coat::White,
            ));
        }
    }
    parts.extend(window_at(
        [EAST, 1.65, 0.6],
        RIGHT,
        [2.0, 1.2],
        2,
        Some(Coat::White),
    ));
    parts.extend(window_at(
        [WEST, 1.80, 0.2],
        LEFT,
        [2.6, 0.8],
        3,
        Some(Coat::Coral),
    ));
    parts
}

/// The living room one sees into: curtains, the sofa and its lamp, a clock
/// like a star on the far wall, the television warming up.
fn parlour() -> Vec<Generator> {
    let far = FACE + 1.9;
    let floor = FLOOR + 0.02;
    let glass = FACE + 0.07;
    let mut parts = vec![
        slab(
            [WIDE + 0.5, HEAD - 0.6, 0.06],
            [ROOM, 1.35, far],
            Coat::Room,
        ),
        slab(
            [WIDE + 0.5, 0.04, 1.7],
            [ROOM, floor, FACE + 1.05],
            Coat::Wood,
        ),
        sheet(
            [WIDE, LINTEL - SILL],
            [ROOM, (SILL + LINTEL) / 2.0, glass],
            id_quat(),
            card(WHITE, [3, 1], [0.02, 0.018, 0.0]),
            true,
        ),
        slab(
            [WIDE + 0.34, 0.08, 0.40],
            [ROOM, SILL - 0.03, FACE - 0.03],
            Coat::White,
        ),
        slab(
            [WIDE + 0.20, 0.10, 0.16],
            [ROOM, LINTEL + 0.04, FACE - 0.03],
            Coat::White,
        ),
        // The sofa on its plinth, a cushion in each corner.
        worn(
            [1.65, 0.24, 0.62],
            0.07,
            [ROOM - 0.35, 0.62, far - 0.46],
            Coat::Coral,
        ),
        worn(
            [1.65, 0.50, 0.18],
            0.07,
            [ROOM - 0.35, 0.92, far - 0.19],
            Coat::Coral,
        ),
        tipped(
            worn(
                [0.32, 0.32, 0.12],
                0.05,
                [ROOM - 0.95, 0.90, far - 0.40],
                Coat::Lemon,
            ),
            quat_x(0.3),
        ),
        tipped(
            worn(
                [0.32, 0.32, 0.12],
                0.05,
                [ROOM + 0.25, 0.90, far - 0.40],
                Coat::Turquoise,
            ),
            quat_x(0.3),
        ),
        slab(
            [1.45, 0.29, 0.05],
            [ROOM - 0.35, 0.39, far - 0.30],
            Coat::Dark,
        ),
        // The lamp beside it.
        drum(0.02, 1.35, 8, [ROOM + 0.86, 0.93, far - 0.40], Coat::Chrome),
        drum(
            0.15,
            0.04,
            14,
            [ROOM + 0.86, 0.29, far - 0.40],
            Coat::Chrome,
        ),
        tipped(
            boss(
                [0.24, 0.17, 0.24],
                [8, 16],
                [ROOM + 0.86, 1.72, far - 0.40],
                Coat::Lamp,
            ),
            id_quat(),
        ),
        // A rubber plant.
        drum(
            0.13,
            0.26,
            12,
            [ROOM - 1.45, 0.38, FACE + 0.75],
            Coat::White,
        ),
    ];
    for (i, turn) in [0.2, 1.5, 2.9, 4.2, 5.4].into_iter().enumerate() {
        let up = 0.95 + 0.14 * i as f32;
        let (s, c) = f32::sin_cos(turn);
        let [x, z] = [ROOM - 1.45, FACE + 0.75];
        parts.push(limb(
            &[
                [x, 0.48, z, 0.012],
                [x + 0.05 * c, up, z + 0.05 * s, 0.020],
                [x + 0.24 * c, up + 0.10, z + 0.18 * s, 0.045],
                [x + 0.36 * c, up - 0.02, z + 0.24 * s, 0.012],
            ],
            [6, 2],
            Coat::Box,
        ));
    }
    parts.extend(starburst(
        0.34,
        [ROOM - 0.35, 1.78, far - 0.06],
        Coat::Turquoise,
        Coat::Lemon,
    ));
    for s in [-1.0, 1.0] {
        let x = ROOM + s * (WIDE / 2.0);
        parts.push(slab(
            [0.10, LINTEL - SILL, 0.26],
            [x, (SILL + LINTEL) / 2.0, FACE + 0.05],
            Coat::White,
        ));
        for i in 0..4 {
            let x = x - s * (0.11 + 0.11 * i as f32);
            parts.push(slab(
                [0.10, LINTEL - SILL - 0.03, 0.05 + 0.03 * (i % 2) as f32],
                [x, (SILL + LINTEL) / 2.0, FACE + 0.22],
                Coat::Butter,
            ));
        }
    }
    parts
}

/// What stands before the house.
fn front() -> Vec<Generator> {
    let mut parts = chimney([0.95, 5.35, 1.05], [1.55, 0.0, FACE - 0.18]);
    parts.extend(stood(door(Coat::Tangerine), [0.10, FLOOR, FACE], FRONT));
    parts.push(slab(
        [0.42, 1.95, 0.06],
        [-0.92, FLOOR + 1.05, FACE - 0.01],
        Coat::Pane,
    ));
    for x in [-1.17, -0.67] {
        parts.push(slab(
            [0.08, 2.08, 0.13],
            [x, FLOOR + 1.04, FACE - 0.03],
            Coat::White,
        ));
    }
    parts.push(slab(
        [0.63, 0.09, 0.15],
        [-0.92, FLOOR + 2.09, FACE - 0.03],
        Coat::White,
    ));
    parts.extend(stood(porch_lamp(1.9), [-1.62, FLOOR + 1.75, FACE], FRONT));
    parts.extend(stood(
        number_plate(Coat::Iron),
        [-1.62, FLOOR + 1.25, FACE],
        FRONT,
    ));
    parts.extend(stood(doorstep(), [0.10, FLOOR, FACE - 0.1], FRONT));
    parts.extend(window_at(
        [-3.75, 1.80, FACE],
        FRONT,
        [2.5, 0.95],
        3,
        Some(Coat::Coral),
    ));
    // A box of geraniums under it.
    parts.push(slab(
        [2.5, 0.22, 0.26],
        [-3.75, 1.10, FACE - 0.15],
        Coat::Turquoise,
    ));
    for i in 0..5 {
        let x = -4.75 + 0.5 * i as f32;
        parts.push(boss(
            [0.27, 0.13, 0.15],
            [6, 10],
            [x, 1.23, FACE - 0.16],
            Coat::Box,
        ));
        parts.push(boss(
            [0.08, 0.06, 0.07],
            [5, 8],
            [x + 0.08, 1.35, FACE - 0.20],
            Coat::Flamingo,
        ));
    }
    // The posts under the wings' corners, the screen that hides the bins.
    for x in [WEST - 0.35, EAST + 0.35] {
        parts.push(firm(drum(
            0.055,
            under(x),
            10,
            [x, under(x) / 2.0, FACE - 1.12],
            Coat::White,
        )));
    }
    parts.extend(stood(screen(1.9, 1.7), [-3.0, 0.0, FACE - 1.35], 0.0));
    for (i, r) in [0.34, 0.27].into_iter().enumerate() {
        parts.push(ball(
            r,
            [-4.6 - 0.75 * i as f32, 0.0, FACE - 1.35 + 0.1 * i as f32],
        ));
    }
    // Round stones to the street.
    for (i, z) in [-3.98, -4.86, -5.74].into_iter().enumerate() {
        let x = 0.10 + 0.12 * [0.0, 1.0, -0.6][i];
        let low = 0.012 * i as f32;
        parts.push(firm(drum(
            0.36,
            0.24,
            18,
            [x, 0.06 - low, z],
            Coat::Terrazzo,
        )));
    }
    // The lawn that is a kidney, in its white curb.
    parts.extend(kidney([4.2, 1.8], [3.55, -4.75], 0.24, Coat::Lawn));
    parts.extend(flamingo(Neck::High, [4.75, 0.16, -4.85], 0.3, 0.95));
    parts.extend(flamingo(Neck::Feeding, [3.75, 0.16, -5.10], 2.9, 0.95));
    parts.push(ball(0.36, [5.05, 0.15, -4.40]));
    parts.push(drum(0.05, 0.26, 8, [2.2, 0.28, -4.7], Coat::Chrome));
    parts
}

/// The terrace and the pool.
fn rear() -> Vec<Generator> {
    let mut parts = window_at([2.6, 1.42, BACK], REAR, [3.6, 2.0], 3, Some(Coat::Butter));
    parts.extend(window_at(
        [-3.6, 1.75, BACK],
        REAR,
        [2.0, 1.0],
        2,
        Some(Coat::White),
    ));
    parts.extend(stood(door(Coat::Lemon), [-0.6, FLOOR, BACK], REAR));
    parts.push(firm(slab(
        [8.0, 0.21, 1.6],
        [1.4, 0.075, BACK + 1.3],
        Coat::Redwood,
    )));
    parts.extend(kidney([4.2, 1.95], [2.7, 5.15], 0.36, Coat::Pool));
    parts.extend(beach_ball(0.20, [3.6, 0.25, 5.3], Coat::Tangerine));
    parts.extend(stood(lounger(Coat::Turquoise), [-0.6, 0.18, 4.5], 2.6));
    parts.extend(stood(parasol(1.15, Coat::Lemon), [-3.6, 0.0, 4.75], 0.4));
    parts.extend(stood(kettle(), [-5.35, 0.0, 4.25], 0.0));
    parts.extend(tub(0.34, [5.5, 0.0, 3.7]));
    parts.push(cutout(
        &[
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 0.86],
            [0.86, 1.0],
            [0.14, 1.0],
            [0.0, 0.86],
        ],
        [0.62, 1.15],
        [-5.35, 0.62, BACK + 0.12],
        quat_x(0.12),
        Coat::Coral,
    ));
    parts
}

/// The kettle barbecue on its three legs, its lid leaning off.
fn kettle() -> Vec<Generator> {
    let mut parts = vec![
        firm(cushion(
            [0.30, 0.20, 0.30],
            [0.9, 1.0],
            [10, 18],
            [0.0, 0.82, 0.0],
            Coat::Tangerine,
        )),
        drum(0.315, 0.03, 18, [0.0, 0.84, 0.0], Coat::Iron),
        tipped(
            drum(0.03, 0.12, 8, [0.0, 1.05, 0.0], Coat::Wood),
            quat_z(FRAC_PI_2),
        ),
    ];
    for i in 0..3 {
        let (s, c) = (i as f32 * 2.094).sin_cos();
        parts.push(limb(
            &[
                [0.15 * c, 0.68, 0.15 * s, 0.017],
                [0.30 * c, 0.0, 0.30 * s, 0.014],
            ],
            [6, 2],
            Coat::Iron,
        ));
    }
    parts
}
