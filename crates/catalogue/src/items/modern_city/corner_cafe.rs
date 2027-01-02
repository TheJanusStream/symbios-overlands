//! Corner Café - a Modern City secondary building one walks into (#2174). Two
//! storeys of buff brick with its corner cut off for the doors: two leaves
//! of bronze and glass under a gilded sunburst, that open for who comes. In
//! there a chequered floor, marble tables along a red bench in the windows,
//! a counter with its brass coffee machine, and a cat that lives there.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, keeper, pane, row, stoop,
};
use crate::items::util::{
    boss, carried, cut_round, drum, face_uv_offset, firm, footing, glow, hoop, id_quat, nest, plus,
    prim, quat_mul, quat_x, quat_y, quat_z, seat, slab, tipped, wedge, window_card, worn,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit};
use crate::pds::generator::FaceKey;
use crate::pds::{Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{BRONZE_GREEN, BUFF, Coat, brickwork};
use super::ornament::{cat, roundel, sunburst, wall_globe};

/// The floor; half the house over its walls, how much of its corner is cut
/// off, how thick its walls are.
const FLOOR: f32 = 0.17;
const HALF: [f32; 2] = [4.50, 3.70];
const CUT: f32 = 1.80;
const THICK: f32 = 0.30;
/// The underside of the ceiling, the floor above it, the roof.
const CEILING: f32 = 3.45;
const STOREY: f32 = 3.72;
const ROOF: f32 = 6.75;

/// The shop's windows, along each wall from its own middle.
const FRONT: [Opening; 2] = [
    Opening::window(-1.60, 2.70, [0.58, 2.72]),
    Opening::window(1.55, 2.70, [0.58, 2.72]),
];
const SIDE: [Opening; 1] = [Opening::window(1.00, 2.70, [0.58, 2.72])];
const DOORS: [Opening; 1] = [Opening::door(0.0, 1.66, 2.62)];

pub struct CornerCafe;

impl CatalogueEntry for CornerCafe {
    fn slug(&self) -> &'static str {
        "corner_cafe"
    }
    fn name(&self) -> &'static str {
        "Corner Café"
    }
    fn description(&self) -> &'static str {
        "Walk in by the corner: marble tables along a red bench, a brass coffee machine, and a cat in the window."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::ModernCity]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CITY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 6.4,
            min_spawn_dist: 24.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(FLOOR - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// Carry what is drawn on the front of the origin to where each wall stands:
/// the front, the side with a window, the cut corner, the blind side and the
/// back. `y` is its foot.
fn on(wall: Side, y: f32, parts: Vec<Generator>) -> Vec<Generator> {
    let [x, z] = HALF;
    let (at, turn) = match wall {
        Side::Front => ([CUT / 2.0, y, -z], 0.0),
        Side::Left => ([-x, y, CUT / 2.0], FRAC_PI_2),
        Side::Corner => ([-x + CUT / 2.0, y, -z + CUT / 2.0], FRAC_PI_4),
        Side::Right => ([x, y, 0.0], -FRAC_PI_2),
        Side::Back => ([0.0, y, z], PI),
    };
    carried(parts, at, quat_y(turn), 1.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Front,
    Left,
    Corner,
    Right,
    Back,
}

impl Side {
    const ALL: [Self; 5] = [
        Self::Front,
        Self::Left,
        Self::Corner,
        Self::Right,
        Self::Back,
    ];

    /// How long a wall is.
    fn long(self) -> f32 {
        let [x, z] = HALF;
        match self {
            Self::Front => 2.0 * x - CUT,
            Self::Left => 2.0 * z - CUT,
            Self::Corner => CUT * std::f32::consts::SQRT_2,
            Self::Right => 2.0 * z - 0.02,
            Self::Back => 2.0 * x - 0.02,
        }
    }
}

/// A pane of one sheet of glass in a bronze frame, with a row of small
/// lights over it.
fn glazing([wide, tall]: [f32; 2], at: [f32; 3]) -> Vec<Generator> {
    let small = 0.46;
    let card = |across: u32, up: u32| window_card(BRONZE_GREEN, across, up, 0.10, 0.035);
    let low = tall - small;
    vec![
        pane(
            plus(at, [0.0, -small / 2.0, 0.0]),
            [wide, low],
            card((wide / 1.3).round().max(1.0) as u32, 1),
        ),
        pane(
            plus(at, [0.0, low / 2.0, 0.0]),
            [wide, small],
            card((wide / 0.45).round() as u32, 1),
        ),
        slab(
            [wide, 0.07, 0.11],
            plus(at, [0.0, tall / 2.0 - small, 0.0]),
            Coat::Bronze,
        ),
    ]
}

/// The ground floor's walls: brick outside, cream plaster within, and the
/// bronze of its shop windows.
fn shop() -> Vec<Generator> {
    let tall = STOREY - FLOOR;
    let mut parts = Vec::new();
    for side in Side::ALL {
        let openings: &[Opening] = match side {
            Side::Front => &FRONT,
            Side::Left => &SIDE,
            Side::Corner => &DOORS,
            Side::Right | Side::Back => &[],
        };
        let mut wall = Wall {
            wide: side.long(),
            tall,
            thick: THICK,
            openings,
        }
        .of(brickwork(BUFF), Coat::Cream);
        if side != Side::Corner {
            for hole in openings {
                let [wide, high] = hole.size();
                wall.extend(glazing([wide, high], plus(hole.middle(), [0.0, 0.0, 0.14])));
                // The stall under it, and its sill.
                wall.push(slab(
                    [wide + 0.16, hole.sill, 0.08],
                    [hole.x, hole.sill / 2.0 - 0.005, -0.03],
                    Coat::Fluted,
                ));
                wall.push(slab(
                    [wide + 0.24, 0.07, 0.48],
                    [hole.x, hole.sill + 0.005, 0.12],
                    Coat::Stone,
                ));
                for e in [-1.0, 1.0] {
                    wall.push(slab(
                        [0.12, high, 0.14],
                        [hole.x + e * (wide / 2.0 + 0.02), hole.middle()[1], 0.02],
                        Coat::Bronze,
                    ));
                }
            }
        }
        // A fascia over it all, where the street sees it.
        if !matches!(side, Side::Right | Side::Back) {
            wall.push(slab(
                [side.long() + 0.10, 0.52, 0.16],
                [0.0, 3.06, -0.05],
                Coat::Bronze,
            ));
            wall.push(slab(
                [side.long() + 0.22, 0.10, 0.28],
                [0.0, 3.37, -0.08],
                Coat::Stone,
            ));
        }
        parts.extend(on(side, FLOOR - 0.02, wall));
    }
    parts
}

/// The two leaves of the door in the cut corner, and the sunburst over them.
fn entrance() -> Vec<Generator> {
    let door = DOORS[0];
    let high = 2.12;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.11, door.head, 0.26],
            [e * (door.wide / 2.0 - 0.02), door.head / 2.0, 0.14],
            Coat::Bronze,
        ));
        let wide = door.wide / 2.0 - 0.085;
        let hinge = [e * (door.wide / 2.0 - 0.08), 0.03, 0.15];
        let at = |x: f32, y: f32, z: f32| plus(hinge, [-e * x, y, z]);
        let mut leaf = vec![
            pane(
                at(wide / 2.0, high / 2.0 + 0.10, 0.0),
                [wide, high - 0.22],
                window_card(BRONZE_GREEN, 1, 2, 0.10, 0.10),
            ),
            slab(
                [wide - 0.01, 0.30, 0.050],
                at(wide / 2.0, 0.15, 0.0),
                Coat::Bronze,
            ),
        ];
        for z in [-0.055, 0.055] {
            leaf.push(slab(
                [0.035, 0.62, 0.03],
                at(wide - 0.07, 1.08, z),
                Coat::Brass,
            ));
        }
        parts.push(hung(hinge, high, -e, Swing::Inward, Coat::Brass, leaf));
    }
    parts.push(slab(
        [door.wide, 0.10, 0.22],
        [0.0, high + 0.08, 0.14],
        Coat::Bronze,
    ));
    parts.push(pane(
        [0.0, (high + door.head) / 2.0 + 0.06, 0.15],
        [door.wide - 0.1, door.head - high - 0.12],
        window_card(BRONZE_GREEN, 5, 1, 0.10, 0.05),
    ));
    parts.extend(sunburst(0.62, 9, [0.0, 3.46, -0.24], Coat::Bronze));
    let mut parts = on(Side::Corner, FLOOR - 0.02, parts);
    for e in [-1.0, 1.0] {
        parts.extend(on(
            Side::Corner,
            FLOOR,
            wall_globe(0.11, [e * 1.12, 2.28, -0.30], 0.30, None),
        ));
    }
    parts
}

/// The red and cream cloths over the two shop fronts.
fn awnings() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (side, openings) in [(Side::Front, &FRONT[..]), (Side::Left, &SIDE[..])] {
        let from = openings[0].x - 1.5;
        let to = openings[openings.len() - 1].x + 1.5;
        let n = ((to - from) / 0.50).round() as usize;
        let wide = (to - from) / n as f32;
        let (out, fall) = (1.15_f32, 0.52_f32);
        let long = out.hypot(fall);
        let turn = quat_x(-(fall / out).atan());
        let mut cloth = Vec::new();
        for i in 0..n {
            let x = from + wide * (i as f32 + 0.5);
            let coat = [Coat::Red, Coat::Cream][i % 2];
            cloth.push(tipped(
                slab(
                    [wide, 0.03, long],
                    [x, 2.90 - fall / 2.0, -0.12 - out / 2.0],
                    coat,
                ),
                turn,
            ));
            cloth.push(slab(
                [wide, 0.20, 0.025],
                [x, 2.90 - fall - 0.09, -0.12 - out],
                coat,
            ));
        }
        parts.extend(on(side, FLOOR, cloth));
    }
    parts
}

/// The storey over the shop: brick piers, sash windows with a room behind
/// each, a cornice and a low parapet round a gravelled roof.
fn upstairs() -> Vec<Generator> {
    let tall = ROOF - STOREY;
    let mut parts = Vec::new();
    for side in Side::ALL {
        let long = side.long();
        let mut wall = Vec::new();
        let at = [0.0, tall / 2.0, THICK / 2.0];
        let mut coat = brickwork(BUFF);
        coat.uv_offset = face_uv_offset(FaceKey::SideNz, at);
        wall.push(firm(slab([long, tall, THICK], at, coat)));
        let windows: &[f32] = match side {
            Side::Front => &[-2.45, -0.82, 0.82, 2.45],
            Side::Left => &[-1.55, 0.0, 1.55],
            Side::Corner => &[0.0],
            Side::Back => &[-2.2, 2.2],
            Side::Right => &[],
        };
        for &x in windows {
            wall.extend(sash([x, 1.42, 0.0]));
        }
        wall.push(slab(
            [long + 0.24, 0.30, 0.34],
            [0.0, tall + 0.02, 0.02],
            Coat::Stone,
        ));
        wall.push(firm(slab(
            [long + 0.02, 0.62, 0.24],
            [0.0, tall + 0.45, 0.14],
            brickwork(BUFF),
        )));
        wall.push(slab(
            [long + 0.16, 0.09, 0.36],
            [0.0, tall + 0.79, 0.13],
            Coat::Stone,
        ));
        parts.extend(on(side, STOREY, wall));
    }
    // The blind side wears the house's sign.
    let mut sign = roundel(0.95, [0.0, 2.2, -0.05], Coat::Green);
    sign.extend(carried(cup(), [0.0, 1.92, -0.16], id_quat(), 1.5));
    parts.extend(on(Side::Right, 2.2, sign));
    parts
}

/// A sash window on a wall's face, a room behind its glass.
fn sash(at: [f32; 3]) -> Vec<Generator> {
    let [wide, tall] = [0.94, 1.66];
    vec![
        slab([wide, tall, 0.05], plus(at, [0.0, 0.0, -0.01]), Coat::Room),
        slab(
            [wide, 0.07, 0.10],
            plus(at, [0.0, 0.06, -0.03]),
            Coat::Bronze,
        ),
        slab(
            [wide + 0.22, 0.14, 0.16],
            plus(at, [0.0, tall / 2.0 + 0.05, -0.03]),
            Coat::Stone,
        ),
        slab(
            [wide + 0.22, 0.10, 0.22],
            plus(at, [0.0, -tall / 2.0 - 0.04, -0.05]),
            Coat::Stone,
        ),
        slab(
            [0.07, tall, 0.10],
            plus(at, [-wide / 2.0 + 0.02, 0.0, -0.025]),
            Coat::Bronze,
        ),
        slab(
            [0.07, tall, 0.10],
            plus(at, [wide / 2.0 - 0.02, 0.0, -0.025]),
            Coat::Bronze,
        ),
    ]
}

/// A cup on its saucer, 0.3 m wide, standing on the origin.
fn cup() -> Vec<Generator> {
    vec![
        drum(0.17, 0.025, 16, [0.0, 0.012, 0.0], Coat::Cream),
        cut_round(
            &[
                (0.0, 0.02),
                (0.055, 0.02),
                (0.105, 0.09),
                (0.115, 0.17),
                (0.0, 0.17),
            ],
            16,
            [0.0; 3],
            Coat::Cream,
        ),
        tipped(
            hoop([0.042, 0.012], [5, 12], [0.125, 0.10, 0.0], Coat::Cream),
            quat_x(FRAC_PI_2),
        ),
    ]
}

/// A round marble table on an iron foot.
fn marble_table() -> Vec<Generator> {
    vec![
        firm(drum(0.36, 0.035, 20, [0.0, 0.735, 0.0], Coat::Ivory)),
        drum(0.372, 0.022, 20, [0.0, 0.728, 0.0], Coat::Brass),
        drum(0.032, 0.70, 8, [0.0, 0.36, 0.0], Coat::Iron),
        drum(0.20, 0.03, 14, [0.0, 0.016, 0.0], Coat::Iron),
    ]
}

/// The red bench along the windows, `wide`, with room for `places`.
fn banquette(wide: f32, places: u32) -> Vec<Generator> {
    vec![
        firm(slab([wide, 0.36, 0.50], [0.0, 0.18, 0.0], Coat::Wood)),
        firm(worn(
            [wide - 0.01, 0.12, 0.52],
            0.035,
            [0.0, 0.41, -0.005],
            Coat::Red,
        )),
        seat([0.0, 0.47, -0.02], places),
    ]
}

/// The coffee machine: an upright boiler of brass with its dome, two taps,
/// and the tray they stand over.
fn machine() -> Vec<Generator> {
    let mut parts = vec![
        slab([0.62, 0.07, 0.42], [0.0, 0.035, 0.0], Coat::Steel),
        drum(0.17, 0.52, 18, [0.0, 0.33, 0.04], Coat::Brass),
        boss([0.17, 0.13, 0.17], [8, 18], [0.0, 0.59, 0.04], Coat::Brass),
        boss([0.035, 0.05, 0.035], [6, 8], [0.0, 0.74, 0.04], Coat::Gilt),
    ];
    for y in [0.12, 0.34, 0.57] {
        parts.push(drum(0.18, 0.025, 18, [0.0, y, 0.04], Coat::Steel));
    }
    for e in [-1.0, 1.0] {
        parts.push(slab(
            [0.05, 0.05, 0.20],
            [e * 0.10, 0.27, 0.22],
            Coat::Steel,
        ));
        parts.push(drum(0.045, 0.05, 10, [e * 0.10, 0.23, 0.30], Coat::Black));
    }
    parts
}

/// Three rounds of a cake stand, each with what is on it.
fn cakes() -> Vec<Generator> {
    let mut parts = vec![drum(0.014, 0.56, 6, [0.0, 0.28, 0.0], Coat::Brass)];
    for (i, (y, r)) in [(0.05, 0.21), (0.25, 0.17), (0.45, 0.13)]
        .into_iter()
        .enumerate()
    {
        parts.push(drum(r, 0.016, 16, [0.0, y, 0.0], Coat::Ivory));
        parts.push(drum(
            r * 0.70,
            0.085,
            14,
            [0.0, y + 0.05, 0.0],
            [Coat::Wood, Coat::Red, Coat::Taxi][i],
        ));
        parts.push(drum(r * 0.71, 0.018, 14, [0.0, y + 0.10, 0.0], Coat::Cream));
    }
    parts
}

/// The counter along the blind side with all that stands on it and behind
/// it.
fn counter(joinery: &Joinery) -> Vec<Generator> {
    // Drawn along X, whoever serves toward +Z, and then turned to look at
    // the tables.
    let high = 1.08;
    let mut parts = vec![
        firm(slab(
            [3.90, high - 0.05, 0.52],
            [0.0, (high - 0.05) / 2.0, 0.04],
            Coat::Green,
        )),
        firm(slab(
            [4.04, 0.055, 0.68],
            [0.0, high - 0.027, 0.0],
            Coat::Ivory,
        )),
        slab([3.94, 0.11, 0.56], [0.0, 0.055, 0.04], Coat::Brass),
    ];
    for x in row(5, 0.78) {
        parts.push(slab([0.62, 0.66, 0.02], [x, 0.56, -0.222], Coat::Wood));
    }
    parts.extend(carried(machine(), [-0.95, high, 0.02], quat_y(PI), 1.0));
    parts.extend(carried(cakes(), [0.95, high, -0.02], id_quat(), 1.0));
    for x in [0.0, 0.16] {
        parts.extend(carried(cup(), [x, high, -0.05 + x], quat_y(0.6), 0.62));
    }
    // Shelves of bottles and tins against the wall behind.
    let back = 1.52;
    for (i, y) in [1.30, 1.72, 2.14].into_iter().enumerate() {
        parts.push(slab(
            [3.5, 0.045, 0.26],
            [0.0, y, back],
            joinery.board.clone(),
        ));
        for (k, x) in row(6, 0.56).enumerate() {
            let coat =
                [Coat::Red, Coat::Green, Coat::Taxi, Coat::Cream, Coat::Blue][(i * 2 + k) % 5];
            parts.push(if (i + k) % 2 == 0 {
                drum(0.075, 0.22, 10, [x, y + 0.13, back], coat)
            } else {
                slab([0.17, 0.20, 0.13], [x, y + 0.12, back], coat)
            });
        }
    }
    parts.push(slab(
        [3.5, 0.92, 0.34],
        [0.0, 0.46, back],
        joinery.board.clone(),
    ));
    carried(parts, [2.55, FLOOR, 0.55], quat_y(FRAC_PI_2), 1.0)
}

/// A globe of milk glass that hangs `drop` under `hook`.
fn pendant(hook: [f32; 3], drop: f32, lamp: Lamp) -> Vec<Generator> {
    let glass = boss(
        [0.17; 3],
        [9, 14],
        plus(hook, [0.0, -drop - 0.17, 0.0]),
        // Paler than the street's globes: a room lit by those is orange.
        glow([1.0, 0.76, 0.46], 1.6),
    );
    vec![
        drum(
            0.012,
            drop,
            5,
            plus(hook, [0.0, -drop / 2.0, 0.0]),
            Coat::Brass,
        ),
        drum(
            0.075,
            0.07,
            10,
            plus(hook, [0.0, -drop - 0.01, 0.0]),
            Coat::Brass,
        ),
        lit(glass, lamp),
    ]
}

/// The tables with their chairs and the bench in the windows.
fn tables(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF;
    let front = -z + THICK + 0.30;
    let mut parts = carried(banquette(4.90, 6), [0.75, FLOOR, front], quat_y(PI), 1.0);
    parts.extend(carried(
        banquette(2.50, 3),
        [-x + THICK + 0.30, FLOOR, 1.95],
        quat_y(-FRAC_PI_2),
        1.0,
    ));
    let chair = joinery.chair();
    for (i, [tx, tz, cx, cz, turn]) in [
        [-0.55, front + 0.72, 0.0, 0.66, 0.0_f32],
        [1.75, front + 0.72, 0.0, 0.66, 0.15],
        [-x + THICK + 1.02, 1.95, 0.66, 0.0, FRAC_PI_2],
    ]
    .into_iter()
    .enumerate()
    {
        let table = [tx, FLOOR, tz];
        parts.extend(carried(marble_table(), table, id_quat(), 1.0));
        parts.extend(carried(
            chair.clone(),
            plus(table, [cx, 0.0, cz]),
            quat_y(turn),
            1.0,
        ));
        parts.extend(carried(
            cup(),
            plus(table, [0.12, 0.752, [-0.10, 0.10, 0.05][i]]),
            quat_y(i as f32),
            0.62,
        ));
    }
    parts
}

/// The floor's chequer, cream and green-black.
fn chequer() -> SovereignMaterialSettings {
    super::coats::chequer([0.66, 0.60, 0.48], [0.050, 0.085, 0.075])
}

/// A ceiling or a roof over the house, its corner cut off, from `y` up by
/// `tall`, `inset` from the walls' faces.
fn deck(
    y: f32,
    tall: f32,
    inset: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat = coat.into();
    let [x, z] = HALF.map(|half| half - inset);
    let cut = CUT - inset * (2.0 - std::f32::consts::SQRT_2);
    let mid = y + tall / 2.0;
    vec![
        // Behind the cut, beside it, and half the corner itself: a wedge
        // whose right angle is the corner's inner one.
        firm(slab(
            [2.0 * x, tall, 2.0 * z - cut],
            [0.0, mid, cut / 2.0],
            coat.clone(),
        )),
        firm(slab(
            [2.0 * x - cut, tall, cut],
            [cut / 2.0, mid, -z + cut / 2.0],
            coat.clone(),
        )),
        firm(prim(
            wedge([tall, cut, cut], coat),
            [-x + cut / 2.0, mid, -z + cut / 2.0],
            quat_mul(quat_z(-FRAC_PI_2), quat_x(PI)),
        )),
    ]
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 2.0, 2.0 * z + 2.4];
    let pavement = firm(worn(
        [size[0], FLOOR + 0.03, size[1]],
        0.04,
        [0.0, (FLOOR - 0.03) / 2.0, -0.3],
        Coat::Flags,
    ));
    let joinery = Joinery {
        board: Coat::Wood.into(),
        leg: Coat::Iron.into(),
        pad: Some(Coat::Red.into()),
    };
    let mut parts = vec![footing(size[0], size[1], [0.0, -0.3], 7.0)];
    // The chequer runs out under the doors to a step of its own.
    parts.push(slab(
        [2.0 * (x - THICK) + 0.04, 0.025, 2.0 * (z - THICK) + 0.04],
        [0.0, FLOOR + 0.0025, 0.0],
        chequer(),
    ));
    parts.extend(deck(CEILING, STOREY - CEILING - 0.02, 0.05, Coat::Cream));
    parts.extend(deck(
        ROOF - 0.20,
        0.22,
        0.05,
        super::coats::gravel([0.50, 0.46, 0.40]),
    ));
    parts.extend(shop());
    parts.extend(entrance());
    // Off the pavement's own corner, the way the doors look.
    parts.extend(carried(
        stoop(FLOOR, 1.8, Coat::Stone),
        [-size[0] / 2.0 + 0.55, 0.0, -0.3 - size[1] / 2.0 + 0.55],
        quat_y(FRAC_PI_4),
        1.0,
    ));
    parts.extend(awnings());
    parts.extend(upstairs());
    parts.extend(counter(&joinery));
    parts.extend(tables(&joinery));
    for at in [[-1.75, -1.45], [1.15, -1.10], [-1.55, 1.90]] {
        parts.extend(burning(pendant(
            [at[0], CEILING, at[1]],
            0.72,
            Lamp::Bulb { over: 2.3 },
        )));
    }
    // A mirror and a board of what there is on the back wall.
    parts.push(slab(
        [1.9, 1.1, 0.05],
        [-1.9, FLOOR + 1.75, z - THICK - 0.03],
        Coat::Brass,
    ));
    parts.push(slab(
        [1.78, 0.98, 0.05],
        [-1.9, FLOOR + 1.75, z - THICK - 0.045],
        Coat::Black,
    ));
    for (i, y) in [0.26, 0.10, -0.06, -0.22].into_iter().enumerate() {
        parts.push(slab(
            [1.2 - 0.17 * (i % 3) as f32, 0.035, 0.05],
            [-1.75 - 0.05 * i as f32, FLOOR + 1.75 + y, z - THICK - 0.05],
            Coat::Cream,
        ));
    }
    parts.extend(cat([2.75, FLOOR + 0.62, -z + 0.18], 0.35, Coat::Black));
    parts.push(keeper(
        [3.55, FLOOR, 0.9],
        1.0,
        ThemeArchetype::ModernCity,
        0xCAFE,
    ));
    nest(pavement, bind_tight(parts))
}
