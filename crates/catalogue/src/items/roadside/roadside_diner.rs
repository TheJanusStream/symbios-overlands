//! Roadside Diner - a Roadside secondary that leads a strip. A railway car
//! that stopped for good: round-ended and banded in fluted stainless steel,
//! with a ribbon of windows through which one sees the counter, seven
//! cherry stools and the pies. On its roof a coffee cup as large as a car,
//! drawn in neon, steams all night.
//!
//! Two steps lead up to the door in the middle of the front (-Z), which
//! opens for who comes; one can walk in and sit down at the counter. The
//! kitchen is the cream box behind.

use std::f32::consts::PI;

use crate::items::indoors::{OVER, Swing, burning, hung, keeper, pane, row};
use crate::items::util::{
    bind_walls, boss, carried, cut_round, drum, firm, footing, id_quat, nest, pad, planted, prim,
    quat_x, quat_y, seat, slab, window_card, with_cut, worn,
};
use crate::making::light::{Lamp, lit};
use crate::pds::Generator;
use crate::seeded::{ProsperityBand, ThemeArchetype};
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{self, Coat};
use super::signs::{self, Pen, back, blinking, front};
use super::streamline::{self, Body};
use super::{desert, fx};

pub struct RoadsideDiner;

impl CatalogueEntry for RoadsideDiner {
    fn slug(&self) -> &'static str {
        "roadside_diner"
    }
    fn name(&self) -> &'static str {
        "Roadside Diner"
    }
    fn description(&self) -> &'static str {
        "Stainless railway-car diner: cherry stools seen through the windows, a steaming neon cup on the roof."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 7.0,
            min_spawn_dist: 36.0,
        }
    }

    fn walk_in(&self) -> Option<f32> {
        Some(LOT - OVER)
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The car, and the heights it is built to: its floor, the sill and the head
/// of the ribbon of windows, and where the roof begins.
const CAR: Body = Body {
    size: [10.6, 3.9],
    corner: 1.25,
    at: [0.0, -0.45],
    gap: 1.24,
};
const FLOOR: f32 = 0.46;
/// The lot it stands on.
const LOT: f32 = 0.16;
const SILL: f32 = 1.34;
const HEAD: f32 = 2.36;
/// The foot of the little roof over the steps: with room for a head under it
/// also where a place draws the diner at 0.92 of its size.
const CANOPY: f32 = HEAD + 0.17;
const EAVES: f32 = 2.92;
/// The stools: how many, how high one sits, and the line they stand in.
const STOOLS: usize = 7;
const STOOL: f32 = 0.66;
const AT_THE_BAR: f32 = -0.72;

fn build_tree() -> Generator {
    let mut root = footing(11.7, 5.8, [0.0, 0.0], 7.0);
    let lot = firm(worn(
        [12.0, 0.18, 6.1],
        0.25,
        [0.0, LOT - 0.09, 0.0],
        Coat::Asphalt,
    ));
    let mut parts = shell();
    parts.extend(steps());

    parts.extend(inside());
    parts.extend(kitchen());
    parts.extend(foot());
    parts.extend(glass());
    let mut lot = nest(lot, bind_walls(parts));
    crate::items::util::attach(&mut lot, door());
    for part in guests() {
        crate::items::util::attach(&mut lot, part);
    }
    for part in sign() {
        crate::items::util::attach(&mut lot, part);
    }
    crate::items::util::attach(&mut root, lot);
    root
}

/// The car's skin: flutes, stripes, the ribbon's posts, the roof.
fn shell() -> Vec<Generator> {
    let whole = CAR.whole();
    let mut parts = vec![
        CAR.band([0.16, 0.40], -0.10, Coat::Iron),
        CAR.band([FLOOR - 0.10, SILL], 0.0, Coat::Fluted),
        CAR.band([SILL - 0.02, SILL + 0.045], 0.045, Coat::Chrome),
        CAR.band([FLOOR - 0.13, FLOOR - 0.06], 0.03, Coat::Chrome),
        CAR.band([0.80, 0.90], 0.022, Coat::Cherry),
        CAR.band([0.985, 1.045], 0.022, Coat::Cherry),
        whole.band([HEAD, EAVES], 0.0, Coat::Cream),
        whole.band([HEAD - 0.03, HEAD + 0.03], 0.035, Coat::Chrome),
        whole.band([2.475, 2.555], 0.020, Coat::Cherry),
        whole.band([2.60, 2.665], 0.020, Coat::Sunset),
        whole.band([2.71, 2.765], 0.020, Coat::Amber),
        // The eaves, with one line of neon under them all the way round.
        firm(whole.plate([EAVES - 0.04, EAVES + 0.07], 0.16, Coat::Steel)),
        whole.band([EAVES - 0.095, EAVES - 0.055], 0.10, Coat::Pink),
        // The ceiling under them, matt, or the lamp stands in it as a streak.
        whole.plate(
            [EAVES - 0.08, EAVES - 0.03],
            -0.06,
            Coat::Faded(coats::CREAM),
        ),
        firm(whole.plate([FLOOR - 0.14, FLOOR], -0.09, coats::checker(coats::CHERRY))),
    ];
    parts.extend(CAR.core([FLOOR - 0.02, SILL - 0.01], 0.09, Coat::Cherry));
    // The far wall has no windows: enamel within, porcelain without.
    let far = CAR.at[1] + CAR.size[1] / 2.0;
    parts.push(firm(slab(
        [8.2, HEAD - SILL + 0.1, 0.10],
        [0.0, (HEAD + SILL) / 2.0, far - 0.08],
        Coat::Room,
    )));
    parts.push(slab(
        [8.18, HEAD - SILL + 0.04, 0.03],
        [0.0, (HEAD + SILL) / 2.0, far - 0.012],
        coats::panels(coats::MINT),
    ));
    // The roof: a rolled barrel, and the raised deck along its spine.
    let [x, z] = CAR.at;
    let dome = |half: [f32; 3], y: f32, coat: Coat, mesh: [u32; 2]| {
        let kind = pad(half, [0.85, 0.42], mesh, coat.into());
        firm(prim(
            with_cut(kind, [0.0, 1.0], [0.5, 1.0], 0.0),
            [x, y, z],
            id_quat(),
        ))
    };
    parts.push(dome([5.36, 0.46, 2.02], EAVES + 0.06, Coat::Steel, [8, 40]));
    parts.push(dome([4.35, 0.34, 0.88], EAVES + 0.40, Coat::Cream, [8, 32]));
    // Posts of the ribbon, straight ones and those that go round the ends.
    let mut posts = Pen::new();
    let at_front = CAR.front() + 0.05;
    let up = |[x, z]: [f32; 2]| ([x, SILL, z], [x, HEAD, z]);
    let mut spots: Vec<[f32; 2]> = Vec::new();
    for x in [0.66, 1.90, 3.10] {
        spots.extend([[x, at_front], [-x, at_front]]);
    }
    for side in [1.0, -1.0] {
        for end in [-1.0, 1.0] {
            spots.extend(CAR.corner_points(side, end, -0.05, 4));
        }
    }
    for spot in spots {
        let (a, b) = up(spot);
        posts.rod(Coat::Steel, a, b, 0.036, 0.0);
    }
    // Ribs over the roof, as a car has where its sheets meet.
    for i in 0..7 {
        let x = -3.9 + 1.3 * i as f32;
        let rib: Vec<[f32; 4]> = [-1.0_f32, -0.8, -0.45, 0.0, 0.45, 0.8, 1.0]
            .into_iter()
            .map(|t| {
                let y = EAVES + 0.075 + 0.46 * (1.0 - t.abs().powf(2.35)).max(0.0).powf(0.62);
                [x, y, z + 1.98 * t, 0.018]
            })
            .collect();
        posts.cane(Coat::Chrome, &rib);
    }
    // Lights in the raised deck's flanks.
    for i in 0..6 {
        let x = -3.0 + 1.2 * i as f32;
        for side in [1.0, -1.0] {
            let toward = [0.0, 0.0, side];
            let at = [x, EAVES + 0.545, z + side * 0.835];
            let turn = crate::items::util::aim_y(toward);
            posts.drum(Coat::Pane, [0.085, 0.07], at, turn, 0.0);
        }
    }
    parts.push(posts.here());
    parts
}

/// The glass of the ribbon: from the door round both ends of the car to its
/// far wall, one pane from post to post where it is bent.
fn glass() -> Vec<Generator> {
    let mut parts = Vec::new();
    for side in [1.0, -1.0] {
        let mut line = vec![[side * 0.62, CAR.front() + 0.05]];
        line.extend(CAR.corner_points(side, -1.0, -0.05, 4));
        line.extend(CAR.corner_points(side, 1.0, -0.05, 4).into_iter().rev());
        for ends in line.windows(2) {
            let [[ax, az], [bx, bz]] = [ends[0], ends[1]];
            let [along, back] = [bx - ax, bz - az];
            parts.extend(carried(
                vec![pane(
                    [0.0; 3],
                    [along.hypot(back), HEAD - SILL],
                    window_card([0.62, 0.66, 0.68], 1, 1, 0.03, 0.0),
                )],
                [(ax + bx) / 2.0, (SILL + HEAD) / 2.0, (az + bz) / 2.0],
                quat_y(-back.atan2(along)),
                1.0,
            ));
        }
    }
    parts
}

/// The steps, the door's posts, and the little roof over both.
fn steps() -> Vec<Generator> {
    let z = CAR.front();
    // What of a round thing stands before the wall.
    let half = |mut round: Generator| {
        round.kind = with_cut(round.kind, [0.0, 0.5], [0.0, 1.0], 0.0);
        round.transform.rotation = quat_y(PI);
        round
    };
    let mut parts = vec![
        firm(drum(
            1.15,
            0.155,
            28,
            [0.0, 0.225, z + 0.02],
            Coat::Concrete,
        )),
        firm(drum(
            0.80,
            0.155,
            24,
            [0.0, 0.375, z + 0.02],
            Coat::Concrete,
        )),
        // The canopy: half a disc, striped at its edge.
        firm(half(cut_round(
            &[
                (0.0, 0.0),
                (1.00, 0.0),
                (1.06, 0.05),
                (1.06, 0.11),
                (0.90, 0.17),
                (0.0, 0.19),
            ],
            32,
            [0.0, CANOPY, z],
            Coat::Cherry,
        ))),
        half(drum(
            1.075,
            0.035,
            32,
            [0.0, CANOPY + 0.08, z],
            Coat::Chrome,
        )),
    ];
    // More of them under the lot, which come out of ground that falls away
    // before it: the first one's edge stands out over the lot's own.
    for k in 1..=4 {
        let n = k as f32;
        parts.push(firm(drum(
            1.15 + 0.32 * n,
            0.24,
            28,
            [0.0, 0.3025 - 0.17 * n - 0.12, z + 0.02 + 0.01 * n],
            Coat::Concrete,
        )));
    }
    let mut door = Pen::new();
    for x in [0.62, -0.62] {
        door.block(
            Coat::Chrome,
            [0.07, HEAD - FLOOR, 0.20],
            [x, (HEAD + FLOOR) / 2.0, z + 0.06],
        );
    }
    parts.push(door.here());
    parts
}

/// The door, a leaf of mint enamel with a porthole in it, which opens out
/// over the steps.
fn door() -> Generator {
    const WIDE: f32 = 1.14;
    const TALL: f32 = 1.84;
    let hinge = [WIDE / 2.0, FLOOR + 0.01, CAR.front() + 0.06];
    let mut leaf = Pen::new();
    leaf.block(Coat::Mint, [WIDE - 0.02, TALL, 0.05], [0.0; 3]);
    leaf.block(Coat::Chrome, [WIDE - 0.04, 0.16, 0.06], [0.0, -0.80, 0.0]);
    for (look, out) in [(front(), -1.0), (back(), 1.0)] {
        leaf.set(&streamline::porthole(0.20), [0.0, 0.42, out * 0.01], look);
        leaf.rod(
            Coat::Chrome,
            [-0.42, -0.20, out * 0.065],
            [-0.42, 0.20, out * 0.065],
            0.016,
            0.0,
        );
    }
    let middle = [0.0, hinge[1] + TALL / 2.0, hinge[2]];
    hung(
        hinge,
        TALL,
        -1.0,
        Swing::Outward,
        Coat::Chrome,
        vec![leaf.part(middle, id_quat())],
    )
}

/// Who serves, and the places of who comes: a seat on every stool.
fn guests() -> Vec<Generator> {
    let mut parts = carried(
        row(STOOLS, 1.05).map(|x| seat([x, 0.0, 0.0], 1)).collect(),
        [0.0, FLOOR + STOOL, AT_THE_BAR],
        quat_y(PI),
        1.0,
    );
    parts.push(keeper(
        [0.0, FLOOR, 0.62],
        1.0,
        ThemeArchetype::Roadside,
        0xD1E,
    ));
    parts
}

/// What one sees from the road: counter, stools, the pies under glass, the
/// urn, and three lamps.
fn inside() -> Vec<Generator> {
    let mut parts = Vec::new();
    let [counter, shelf] = [0.02, 1.16];
    parts.push(firm(slab(
        [7.2, 0.90, 0.46],
        [0.0, FLOOR + 0.45, counter],
        coats::checker(coats::MINT),
    )));
    parts.push(firm(slab(
        [7.4, 0.06, 0.66],
        [0.0, FLOOR + 0.93, counter - 0.03],
        Coat::Cherry,
    )));
    parts.push(firm(slab(
        [7.6, 1.00, 0.36],
        [0.0, FLOOR + 0.50, shelf - 0.02],
        Coat::Steel,
    )));
    let mut pen = Pen::new();
    pen.block(
        Coat::Chrome,
        [7.42, 0.028, 0.68],
        [0.0, FLOOR + 0.93, counter - 0.03],
    );
    pen.rod(
        Coat::Chrome,
        [-3.6, FLOOR + 0.18, -0.36],
        [3.6, FLOOR + 0.18, -0.36],
        0.025,
        0.0,
    );
    let stool = streamline::stool(Coat::Cherry, STOOL);
    for (i, x) in row(STOOLS, 1.05).enumerate() {
        pen.set(&stool, [x, FLOOR - 0.004, AT_THE_BAR], id_quat());
        if i < 4 {
            pen.rod(
                Coat::Chrome,
                [x, FLOOR + 0.16, -0.38],
                [x, FLOOR + 0.20, -0.20],
                0.012,
                0.0,
            );
        }
    }
    // Two shelves on the far wall with cups and glasses, and between them
    // the pictures of what there is to eat.
    for (row, y) in [1.62_f32, 1.98].into_iter().enumerate() {
        for x in [-2.75, 2.75] {
            pen.block(Coat::Chrome, [2.1, 0.025, 0.22], [x, y, 1.27]);
            for i in 0..9 {
                let at = [x - 0.92 + 0.23 * i as f32, y + 0.012, 1.26];
                let coat = [Coat::Cream, Coat::Mint, Coat::Rose][(i + row) % 3];
                pen.rod(coat, at, [at[0], at[1] + 0.11, at[2]], 0.045, 0.2);
            }
        }
    }
    let mut menu = Pen::new();
    signs::board(
        &mut menu,
        &signs::plate(2.5, 0.72, 0.14),
        0.05,
        [Coat::Dusk, Coat::Dusk, Coat::Chrome],
    );
    signs::doughnut().draw(&mut menu, 0.56, [-0.82, 0.0], 0.011);
    signs::cup().draw(&mut menu, 0.60, [0.02, 0.06], 0.011);
    signs::trout().draw(&mut menu, 0.62, [0.80, 0.0], 0.011);
    pen.set(&menu, [0.0, 1.86, 1.27], front());
    // The pie case, an urn, a till, napkins, two orders on the counter.
    let top = FLOOR + 0.96;
    pen.block(Coat::Opal, [0.86, 0.34, 0.26], [1.45, top + 0.19, 0.08]);
    for (y, coat) in [(0.05, Coat::Amber), (0.20, Coat::Rose)] {
        for x in [1.22, 1.68] {
            pen.rod(
                coat,
                [x, top + y, -0.10],
                [x, top + y + 0.055, -0.10],
                0.125,
                0.25,
            );
            pen.rod(
                Coat::Cream,
                [x, top + y + 0.054, -0.10],
                [x, top + y + 0.075, -0.10],
                0.085,
                0.4,
            );
        }
        pen.block(
            Coat::Chrome,
            [0.90, 0.014, 0.34],
            [1.45, top + y - 0.008, -0.05],
        );
    }
    for x in [1.0, 1.9] {
        pen.block(Coat::Chrome, [0.022, 0.40, 0.40], [x, top + 0.20, 0.0]);
    }
    pen.block(Coat::Chrome, [0.93, 0.024, 0.41], [1.45, top + 0.41, 0.0]);
    pen.rod(
        Coat::Chrome,
        [-1.2, FLOOR + 1.0, 1.10],
        [-1.2, FLOOR + 1.52, 1.10],
        0.16,
        0.0,
    );
    pen.rod(
        Coat::Cherry,
        [-1.2, FLOOR + 1.52, 1.10],
        [-1.2, FLOOR + 1.64, 1.10],
        0.165,
        0.6,
    );
    pen.block(Coat::Rose, [0.30, 0.26, 0.28], [-3.1, top + 0.12, 0.04]);
    pen.block_turned(
        Coat::Cream,
        [0.26, 0.14, 0.03],
        [-3.1, top + 0.27, -0.06],
        quat_x(0.5),
    );
    for (x, drink) in [(-2.1, Coat::Rose), (-0.3, Coat::Amber), (2.62, Coat::Cream)] {
        pen.rod(
            Coat::Cream,
            [x + 0.18, top, -0.10],
            [x + 0.18, top + 0.02, -0.10],
            0.115,
            0.0,
        );
        pen.rod(
            drink,
            [x, top, -0.12],
            [x, top + 0.17, -0.12],
            0.036,
            -0.001,
        );
        pen.rod(
            Coat::Wood,
            [x + 0.18, top + 0.018, -0.10],
            [x + 0.18, top + 0.075, -0.10],
            0.07,
            0.35,
        );
    }
    for x in [-2.6, 0.0, 2.6] {
        streamline::pendant(&mut pen, Coat::Sunset, [x, 2.90, -0.50], 0.34);
    }
    parts.push(pen.here());
    // The one lamp that lights the floor and, through the door, the steps.
    let bulb = boss([0.10, 0.07, 0.10], [6, 12], [0.0, 2.38, -0.50], Coat::Opal);
    parts.extend(burning(vec![lit(bulb, Lamp::Bulb { over: 1.9 })]));
    parts
}

/// The kitchen behind: a plain box with a door for deliveries, a fan, and
/// what is thrown out.
fn kitchen() -> Vec<Generator> {
    let at = [0.6, 1.53, 2.15];
    let mut parts = vec![
        firm(slab([6.2, 2.80, 1.42], at, coats::panels(coats::CREAM))),
        firm(slab(
            [6.4, 0.10, 1.56],
            [at[0], 2.97, at[2] + 0.02],
            Coat::Steel,
        )),
        cut_round(
            &[
                (0.0, 0.0),
                (0.16, 0.0),
                (0.16, 0.50),
                (0.27, 0.54),
                (0.24, 0.66),
                (0.0, 0.76),
            ],
            16,
            [2.7, 3.0, 2.25],
            Coat::Steel,
        ),
        cut_round(
            &[
                (0.0, 0.0),
                (0.11, 0.0),
                (0.11, 0.34),
                (0.20, 0.37),
                (0.17, 0.46),
                (0.0, 0.52),
            ],
            14,
            [1.9, 3.0, 2.35],
            Coat::Steel,
        ),
    ];
    let mut pen = Pen::new();
    let face = at[2] + 0.71;
    pen.block(Coat::Chrome, [1.02, 2.10, 0.05], [1.9, 1.22, face + 0.005]);
    pen.block(Coat::Cherry, [0.88, 2.00, 0.07], [1.9, 1.20, face + 0.008]);
    pen.set(
        &streamline::porthole(0.19),
        [1.9, 1.72, face + 0.05],
        back(),
    );
    pen.block(Coat::Pane, [1.5, 0.62, 0.04], [-0.9, 1.92, face + 0.004]);
    for x in [-1.67, -1.15, -0.65, -0.13] {
        pen.block(Coat::Chrome, [0.045, 0.70, 0.07], [x, 1.92, face + 0.01]);
    }
    for y in [1.585, 2.255] {
        pen.block(Coat::Chrome, [1.62, 0.05, 0.10], [-0.9, y, face + 0.01]);
    }
    let mut lines = Pen::new();
    streamline::stripes(&mut lines, 6.22, 0.075, [0.0, 0.0, 0.0]);
    pen.set(&lines, [at[0], 2.52, face + 0.004], id_quat());
    // Bins and a crate by the door.
    for (x, r, y) in [(3.05, 0.24, 0.80), (2.62, 0.21, 0.70)] {
        pen.rod(Coat::Steel, [x, y - 0.66, 2.84], [x, y, 2.84], r, 0.0);
        pen.rod(
            Coat::Steel,
            [x, y, 2.84],
            [x, y + 0.10, 2.84],
            r + 0.02,
            0.5,
        );
    }
    parts.push(pen.here());
    parts
}

/// At the foot of the wall: two cherry troughs of agave, and the desert.
fn foot() -> Vec<Generator> {
    let z = CAR.front() - 0.30;
    let mut parts = Vec::new();
    for side in [1.0, -1.0] {
        parts.push(firm(worn(
            [2.3, 0.34, 0.42],
            0.08,
            [side * 2.75, 0.32, z],
            Coat::Cherry,
        )));
        parts.push(slab(
            [2.14, 0.05, 0.28],
            [side * 2.75, 0.485, z],
            Coat::DustFlat,
        ));
        for (i, x) in [-0.72_f32, 0.02, 0.74].into_iter().enumerate() {
            let at = [side * 2.75 + x, 0.47, z];
            parts.push(planted(
                desert::agave(0.42),
                at,
                crate::items::util::quat_y(1.3 * i as f32),
            ));
        }
    }
    parts.push(desert::drift([1.15, 0.15, 0.55], [5.15, 0.14, -2.35], 0.5));
    parts.push(desert::drift([1.30, 0.13, 0.45], [-4.9, 0.14, 2.35], -0.35));
    parts
}

/// The cup on the roof: a board on struts, the picture on both its faces,
/// and the steam that curls one way and then the other.
fn sign() -> Vec<Generator> {
    const AT: [f32; 3] = [-2.2, 5.25, -0.45];
    const DEEP: f32 = 0.18;
    let mut pen = Pen::new();
    let outline: Vec<[f32; 2]> = signs::palette(3.7, 3.4);
    signs::board(
        &mut pen,
        &outline,
        DEEP,
        [Coat::Dusk, Coat::Dusk, Coat::Sunset],
    );
    let cup = signs::cup();
    let mut face = Pen::new();
    cup.draw(&mut face, 2.35, [-0.10, 0.02], 0.026);
    pen.set(&face, [0.0; 3], id_quat());
    // The back shows it too, the other way about.
    let mut rear = Pen::new();
    cup.draw(&mut rear, 2.35, [0.10, 0.02], 0.026);
    pen.set(&rear, [0.0, 0.0, -DEEP], front());
    // A line of bulbs round the edge.
    let edge = signs::sized(&outline, 0.93, [0.0, 0.0]);
    let bulbs = signs::spaced(&signs::closed(&edge), 34);
    signs::bulbs(&mut pen, Coat::Bulb, &bulbs[1..], 0.042, 0.05);
    let mut frame = pen.part(AT, front());
    frame.audio = fx::neon_buzz();
    let mut parts = vec![frame];
    for turn in 0..2 {
        for (far, way, look) in [(0.0, 1.0, front()), (DEEP, -1.0, back())] {
            let mut steam = Pen::new();
            let curl = signs::steam(way * [1.0, -1.0][turn]);
            curl.light(&mut steam, 2.35, [-0.10 * way, 0.02], 0.026);
            let part = steam.part([AT[0], AT[1], AT[2] + far], look);
            parts.push(blinking(part, turn, 2, 2.4));
        }
    }
    let mut struts = Pen::new();
    for x in [-1.1, 0.9] {
        let foot = [AT[0] + x, EAVES + 0.40, AT[2] + 0.09];
        struts.rod(
            Coat::Chrome,
            foot,
            [foot[0], AT[1] - 1.0, foot[2]],
            0.055,
            0.0,
        );
        struts.rod(
            Coat::Chrome,
            [foot[0], foot[1], 0.95],
            [foot[0], AT[1] - 0.55, foot[2] + 0.06],
            0.034,
            0.0,
        );
    }
    parts.push(struts.here());
    parts
}
