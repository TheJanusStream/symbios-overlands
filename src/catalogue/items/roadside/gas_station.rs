//! Gas Station - the Roadside landmark and the lit hero of its nights. One
//! great wing of a canopy, cut like a boomerang, climbs from the office out
//! over the road on slanting legs; its whole underside is lamps, and neon
//! runs round its edge. Under it stand three round-shouldered pumps and a
//! convertible; behind them the office, glass and cherry enamel round a
//! tower of glass brick. A sign with a sunset, an arrow whose bulbs chase
//! one another to the pumps, and a star that turns stands at the road.
//!
//! The road is on its front (-Z); the lot is open on that side.

use std::f32::consts::{PI, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind_walls, boss, carried, cut_round, drum, firm, footing, id_quat, limb, nest,
    planted, quat_y, slab, steady, turning, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::{ProsperityBand, ThemeArchetype};

use super::coats::{self, Coat};
use super::signs::{self, Pen, back, front};
use super::streamline::{self, Body};
use super::{cars, desert, fuel_pump, fx};

pub struct GasStation;

impl CatalogueEntry for GasStation {
    fn slug(&self) -> &'static str {
        "gas_station"
    }
    fn name(&self) -> &'static str {
        "Gas Station"
    }
    fn description(&self) -> &'static str {
        "Filling station under one great slanting wing of light: three pumps, a glass-brick tower, a neon sunset."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Roadside]
    }
    fn prosperity_band(&self) -> ProsperityBand {
        super::ROADSIDE_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 16.0,
            min_spawn_dist: 52.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The lot's top, and the plane of the office's front.
const LOT: f32 = 0.18;
const OFFICE: Body = Body {
    size: [7.6, 4.8],
    corner: 1.2,
    at: [0.7, 4.75],
    gap: 1.16,
};
const FLOOR: f32 = 0.34;
const SILL: f32 = 0.95;
const HEAD: f32 = 2.85;
const TOP: f32 = 3.60;

/// The wing: where its face's middle hangs, and how it climbs.
const WING: [f32; 3] = [-0.6, 5.45, -2.0];
const TILT: f32 = 0.235;

/// The wing's underside at `x` and `z`.
fn soffit(z: f32) -> f32 {
    WING[1] + (WING[2] - z) * TILT.tan()
}

fn build_tree() -> Generator {
    let mut root = footing(20.4, 16.4, [0.0, 0.0], 16.0);
    let mut lot = firm(worn(
        [21.0, 0.22, 17.0],
        0.6,
        [0.0, LOT - 0.11, 0.0],
        Coat::Asphalt,
    ));
    lot.audio = fx::highway_drone();
    let mut parts = office();
    // Pale concrete under the wing: it is what the lamps light at night.
    parts.push(firm(worn(
        [12.4, 0.10, 9.0],
        1.6,
        [WING[0], LOT - 0.03, -2.7],
        Coat::Concrete,
    )));
    parts.extend(garage());
    parts.extend(canopy());
    parts.extend(island());
    parts.extend(about());
    let lamps = lamps();
    let car = carried(
        cars::convertible(Coat::Cherry, Coat::Cream),
        [2.4, LOT, -5.35],
        quat_y(PI - 0.10),
        1.0,
    );
    parts.extend(car);
    let mut lot = nest(lot, bind_walls(parts));
    for part in lamps.into_iter().chain(sign()) {
        attach(&mut lot, part);
    }
    attach(&mut lot, fx::road_dust([-6.0, 0.35, -7.0], 0x6A5));
    attach(&mut root, lot);
    root
}

/// The office: enamel and steel in bands, a ribbon of windows, shelves and a
/// counter behind them, and the tower of glass brick at its corner.
fn office() -> Vec<Generator> {
    let whole = OFFICE.whole();
    let [x, z] = OFFICE.at;
    let mut parts = vec![
        firm(whole.plate([LOT - 0.06, FLOOR], 0.40, Coat::Concrete)),
        OFFICE.band([FLOOR - 0.02, SILL], 0.0, coats::panels(coats::CHERRY)),
        OFFICE.band([SILL - 0.02, SILL + 0.05], 0.05, Coat::Chrome),
        whole.band([HEAD, TOP], 0.0, coats::panels(coats::CREAM)),
        whole.band([HEAD - 0.03, HEAD + 0.04], 0.06, Coat::Chrome),
        whole.band([HEAD + 0.18, HEAD + 0.27], 0.025, Coat::Cherry),
        whole.band([HEAD + 0.34, HEAD + 0.41], 0.025, Coat::Sunset),
        whole.band([HEAD + 0.48, HEAD + 0.54], 0.025, Coat::Amber),
        firm(whole.plate([TOP - 0.08, TOP + 0.05], 0.07, Coat::Steel)),
        // Inside.
        firm(slab(
            [6.6, HEAD - FLOOR, 0.12],
            [x, (HEAD + FLOOR) / 2.0, z + 1.20],
            Coat::Room,
        )),
        firm(slab(
            [2.3, 0.92, 0.55],
            [x - 1.7, FLOOR + 0.46, z - 0.35],
            coats::checker(coats::MINT),
        )),
        firm(slab(
            [2.42, 0.06, 0.68],
            [x - 1.7, FLOOR + 0.95, z - 0.35],
            Coat::Cherry,
        )),
        firm(slab(
            [7.3, HEAD - SILL + 0.1, 0.09],
            [x, (HEAD + SILL) / 2.0, z + 2.30],
            coats::panels(coats::MINT),
        )),
    ];
    parts.extend(OFFICE.core([FLOOR - 0.02, SILL - 0.01], 0.09, Coat::Cherry));
    let mut pen = Pen::new();
    let face = OFFICE.front() + 0.06;
    let mut spots = vec![
        [x + 0.62, face],
        [x - 0.62, face],
        [x + 1.75, face],
        [x - 1.75, face],
    ];
    for side in [1.0, -1.0] {
        spots.extend(OFFICE.corner_points(side, -1.0, -0.06, 4));
        spots.push([x + side * 3.74, z + 0.2]);
        pen.block(
            Coat::Mint,
            [0.10, HEAD - SILL, 2.1],
            [x + side * 3.74, (HEAD + SILL) / 2.0, z + 1.25],
        );
    }
    for [px, pz] in spots {
        pen.rod(
            Coat::Steel,
            [px, SILL, pz],
            [px, HEAD + 0.02, pz],
            0.036,
            0.0,
        );
    }
    // The door stands shut: glass in a mint frame, a bar across it.
    for (y, high) in [(FLOOR + 0.17, 0.36), (HEAD - 0.12, 0.26)] {
        pen.block(Coat::Mint, [1.17, high, 0.054], [x, y, face]);
    }
    for side in [1.0, -1.0] {
        pen.block(
            Coat::Mint,
            [0.12, HEAD - FLOOR, 0.062],
            [x + side * 0.50, (HEAD + FLOOR) / 2.0, face],
        );
    }
    pen.rod(
        Coat::Chrome,
        [x - 0.5, FLOOR + 1.02, face - 0.06],
        [x + 0.5, FLOOR + 1.02, face - 0.06],
        0.025,
        0.0,
    );
    // Cans of oil along two shelves and in a pyramid, a till.
    let wall = z + 1.10;
    let mut cans = Pen::new();
    cans.block(Coat::Chrome, [3.0, 0.03, 0.26], [0.0; 3]);
    for i in 0..9 {
        let at = [0.33 * i as f32 - 1.32, 0.012, -0.02];
        let coat = [Coat::Cherry, Coat::Amber, Coat::Mint][i % 3];
        cans.rod(coat, at, [at[0], 0.23, at[2]], 0.095, 0.0);
    }
    for (y, turn) in [(1.35, id_quat()), (1.85, front())] {
        pen.set(&cans, [x + 1.65, y, wall], turn);
    }
    for k in 0..3 {
        for i in 0..3 - k {
            let at = [
                x + 2.2 + 0.24 * i as f32 + 0.12 * k as f32,
                FLOOR - 0.01 + 0.255 * k as f32,
                z - 1.35,
            ];
            let coat = [Coat::Cherry, Coat::Amber][k % 2];
            pen.rod(coat, at, [at[0], at[1] + 0.25, at[2]], 0.114, 0.0);
        }
    }
    pen.block(
        Coat::Rose,
        [0.34, 0.30, 0.30],
        [x - 1.2, FLOOR + 1.12, z - 0.35],
    );
    for dx in [-2.3, 0.0, 2.3] {
        let hook = [x + dx, HEAD + 0.02, z - 0.7];
        streamline::pendant(&mut pen, Coat::Sunset, hook, 0.22);
        pen.rod(Coat::Dark, hook, [hook[0], TOP - 0.06, hook[2]], 0.012, 0.0);
    }
    // The back: a door, a window, the stripes.
    let rear = z + 2.40;
    pen.block(
        Coat::Chrome,
        [1.02, 2.14, 0.05],
        [x + 1.9, 1.41, rear - 0.02],
    );
    pen.block(
        Coat::Cherry,
        [0.88, 2.04, 0.07],
        [x + 1.9, 1.38, rear - 0.02],
    );
    pen.set(
        &streamline::porthole(0.20),
        [x + 1.9, 1.95, rear + 0.03],
        back(),
    );
    pen.block(
        Coat::Chrome,
        [1.74, 0.78, 0.06],
        [x - 1.1, 2.05, rear - 0.02],
    );
    pen.block(Coat::Pane, [1.60, 0.64, 0.08], [x - 1.1, 2.05, rear - 0.02]);
    pen.block(
        Coat::Chrome,
        [0.05, 0.66, 0.10],
        [x - 1.1, 2.05, rear - 0.02],
    );
    parts.push(pen.here());
    parts.extend(tower([x - 3.75, z - 2.05]));
    parts
}

/// The tower: glass brick lit from within, three bright fins over its cap.
fn tower([x, z]: [f32; 2]) -> Vec<Generator> {
    const R: f32 = 1.12;
    const HIGH: f32 = 7.3;
    let mut parts = vec![
        firm(drum(R + 0.12, 0.85, 24, [x, LOT + 0.36, z], Coat::Cherry)),
        firm(drum(
            R,
            HIGH - 0.6,
            24,
            [x, HIGH / 2.0 + 0.3, z],
            Coat::GlassBrick,
        )),
        cut_round(
            &[
                (0.0, 0.0),
                (R + 0.10, 0.0),
                (R + 0.24, 0.14),
                (R + 0.24, 0.24),
                (R - 0.10, 0.40),
                (0.50, 0.52),
                (0.36, 0.80),
                (0.0, 0.86),
            ],
            24,
            [x, HIGH, z],
            Coat::Chrome,
        ),
    ];
    let mut pen = Pen::new();
    pen.rod(Coat::Chrome, [x, 0.95, z], [x, 1.03, z], R + 0.15, 0.0);
    for y in [2.1, 3.4, 4.7, 6.0] {
        pen.rod(Coat::Chrome, [x, y, z], [x, y + 0.09, z], R + 0.05, 0.0);
    }
    // Bars between the hoops: by night the glass stands in lit squares.
    for y in [1.55, 2.79, 4.09, 5.39] {
        pen.rod(Coat::Chrome, [x, y, z], [x, y + 0.035, z], R + 0.02, 0.0);
    }
    for k in 0..12 {
        let a = TAU * (k as f32 + 0.5) / 12.0;
        let [px, pz] = [x + (R + 0.005) * a.cos(), z + (R + 0.005) * a.sin()];
        pen.rod(
            Coat::Chrome,
            [px, 0.99, pz],
            [px, HIGH + 0.05, pz],
            0.022,
            0.0,
        );
    }
    // Three fins like a rocket's over the front.
    for (k, dx) in [-0.42_f32, 0.0, 0.42].into_iter().enumerate() {
        let tall = [1.25, 1.75, 1.25][k];
        let fin = [
            [-0.62, 0.0],
            [1.02, 0.0],
            [1.02, 0.10],
            [0.80, 0.55],
            [0.18, tall],
            [-0.05, tall + 0.05],
            [-0.30, 0.62],
        ];
        // Drawn along the depth of the tower: x of the drawing is to the road.
        for (thick, coat) in [(-0.022, Coat::Cherry), (0.022, Coat::Cherry)] {
            pen.sheet_turned(
                coat,
                &fin,
                [x + dx + thick, HIGH + 0.30, z],
                quat_y(PI / 2.0),
            );
        }
        let rim: Vec<[f32; 4]> = fin[1..]
            .iter()
            .map(|[a, y]| [x + dx, HIGH + 0.30 + y, z - a, 0.032])
            .collect();
        pen.cane(Coat::Chrome, &rim);
    }
    parts.push(pen.here());
    parts
}

/// The bay beside the office: a folding door in mint with round lights, and
/// what a mechanic leaves outside it.
fn garage() -> Vec<Generator> {
    const AT: [f32; 2] = [7.0, 4.85];
    let front_ = AT[1] - 2.25;
    let mut parts = vec![
        firm(slab(
            [4.9, 3.72, 4.5],
            [AT[0], 1.98, AT[1]],
            coats::panels(coats::CREAM),
        )),
        firm(slab([5.1, 0.14, 4.7], [AT[0], 3.88, AT[1]], Coat::Steel)),
    ];
    let mut pen = Pen::new();
    pen.block(Coat::Chrome, [3.72, 3.02, 0.10], [AT[0], 1.68, front_]);
    for i in 0..5 {
        let coat = if i == 1 { Coat::Cream } else { Coat::Mint };
        pen.block(
            coat,
            [3.48, 0.545, 0.15 + 0.006 * (i % 2) as f32],
            [AT[0], 0.50 + 0.56 * i as f32, front_],
        );
    }
    for i in 0..4 {
        let at = [AT[0] - 1.26 + 0.84 * i as f32, 2.18, front_ - 0.075];
        pen.set(&streamline::porthole(0.20), at, front());
    }
    pen.block(
        Coat::Chrome,
        [0.5, 0.05, 0.05],
        [AT[0], 0.72, front_ - 0.09],
    );
    let mut lines = Pen::new();
    streamline::stripes(&mut lines, 4.93, 0.085, [0.0; 3]);
    pen.set(&lines, [AT[0], 3.40, front_ - 0.002], front());
    pen.set(&lines, [AT[0], 3.40, AT[1] + 2.252], id_quat());
    pen.set(&lines, [AT[0] + 2.452, 3.40, AT[1]], quat_y(PI / 2.0));
    // Its back is seen from the desert: a sun going down on the wall.
    signs::sundown(
        &mut pen,
        [Coat::Sunset, Coat::Cream],
        1.15,
        [AT[0], 1.95, AT[1] + 2.25],
    );
    // The spanner over the door says what is done here.
    let mut badge = Pen::new();
    badge.coin(Coat::Sunset, [0.80, 0.12], [0.0, 0.0, -0.06]);
    badge.coin(Coat::Dusk, [0.71, 0.14], [0.0, 0.0, -0.06]);
    let mut tools = Pen::new();
    signs::spanner().draw(&mut tools, 1.12, [0.0, 0.0], 0.020);
    badge.set(&tools, [0.0, 0.0, 0.010], id_quat());
    pen.set(&badge, [AT[0], 4.55, front_ + 0.10], front());
    pen.rod(
        Coat::Chrome,
        [AT[0] - 0.5, 3.9, front_ + 0.22],
        [AT[0] - 0.5, 4.4, front_ + 0.22],
        0.05,
        0.0,
    );
    pen.rod(
        Coat::Chrome,
        [AT[0] + 0.5, 3.9, front_ + 0.22],
        [AT[0] + 0.5, 4.4, front_ + 0.22],
        0.05,
        0.0,
    );
    // Tyres in a stack, a trolley jack, a fan of spare hubcaps on the wall.
    for i in 0..4 {
        let y = LOT + 0.10 + 0.20 * i as f32;
        let dx = [0.0, 0.03, -0.02, 0.02][i];
        pen.rod(
            Coat::Rubber,
            [9.05 + dx, y - 0.095, front_ - 0.45],
            [9.05 + dx, y + 0.095, front_ - 0.45],
            0.335,
            0.0,
        );
        pen.rod(
            Coat::Cream,
            [9.05 + dx, y - 0.055, front_ - 0.45],
            [9.05 + dx, y + 0.055, front_ - 0.45],
            0.340,
            0.0,
        );
    }
    pen.rod(
        Coat::Dark,
        [9.07, LOT + 0.70, front_ - 0.45],
        [9.07, LOT + 0.80, front_ - 0.45],
        0.19,
        0.0,
    );
    parts.push(pen.here());
    parts
}

/// The wing and its legs. Seen from the road, `y` of its plan runs toward
/// the viewer: two tips over the road, a narrow waist over the office.
fn canopy() -> Vec<Generator> {
    let plan = signs::smooth(
        &[
            [-2.9, -6.1],
            [-3.4, -1.8],
            [-5.0, 0.9],
            [-7.4, 3.9],
            [-7.0, 4.7],
            [-3.5, 3.55],
            [0.0, 3.2],
            [3.5, 3.55],
            [7.0, 4.7],
            [7.4, 3.9],
            [5.0, 0.9],
            [3.4, -1.8],
            [2.9, -6.1],
            [0.0, -6.4],
        ],
        2,
    );
    let mut parts = signs::wing(
        &plan,
        0.42,
        [Coat::Soffit, Coat::Cream, Coat::Cherry],
        WING,
        TILT,
        [5.8, 6.0],
    );
    let turn = signs::laid(TILT);
    // Outer slabs: the wing is as solid over its tips.
    let inside = |x: f32, y: f32| {
        let [dx, dy, dz] = crate::catalogue::items::util::turned(turn, [x, y, -0.21]);
        [WING[0] + dx, WING[1] + dy, WING[2] + dz]
    };
    for side in [1.0, -1.0] {
        let tip = slab([1.9, 1.7, 0.38], inside(side * 4.35, 2.55), Coat::Cream);
        parts.push(firm(crate::catalogue::items::util::tipped(tip, turn)));
    }
    let mut face = Pen::new();
    // A line of neon round its edge.
    signs::tube(
        &mut face,
        Coat::Pink,
        &signs::sized(&signs::closed(&plan), 0.95, [0.0, 0.02]),
        0.040,
    );
    // Long lamps fan out from the waist.
    for (x0, y0, x1, y1) in [
        (0.0, -3.6, 0.0, 2.1),
        (1.3, -3.4, 2.0, 2.65),
        (2.2, -2.3, 3.8, 3.0),
        (3.4, -0.7, 5.5, 3.4),
    ] {
        for side in [1.0_f32, -1.0] {
            if x0 == 0.0 && side < 0.0 {
                continue;
            }
            face.rod(
                Coat::Opal,
                [side * x0, y0, 0.02],
                [side * x1, y1, 0.02],
                0.070,
                0.0,
            );
            face.rod(
                Coat::Chrome,
                [side * x0, y0 - 0.06, 0.006],
                [side * x1, y1 + 0.06, 0.006],
                0.095,
                0.0,
            );
        }
    }
    parts.push(face.part(WING, turn));
    // Four pairs of slanting legs from two plinths each side.
    let mut legs = Pen::new();
    for side in [1.0_f32, -1.0] {
        let foot = [WING[0] + side * 4.45, LOT + 0.45, -2.6];
        parts.push(firm(cut_round(
            &[
                (0.0, 0.0),
                (0.52, 0.0),
                (0.52, 0.30),
                (0.36, 0.48),
                (0.0, 0.52),
            ],
            20,
            [foot[0], LOT - 0.02, foot[2]],
            Coat::Concrete,
        )));
        for (k, (x, z)) in [(3.0, -4.6), (3.0, -0.6), (5.2, -4.4)]
            .into_iter()
            .enumerate()
        {
            let head = [WING[0] + side * x, soffit(z) + 0.05, z];
            let thick = [0.115, 0.115, 0.10][k];
            legs.rod(Coat::Cherry, foot, head, thick, 0.25);
            legs.rod(
                Coat::Chrome,
                [head[0], head[1] - 0.12, head[2]],
                head,
                0.17,
                0.0,
            );
        }
        // At the office it rests on two short posts.
        let z = 1.9;
        legs.rod(
            Coat::Cherry,
            [side * 1.9, TOP, z + 0.8],
            [WING[0] + side * 1.9, soffit(z) + 0.05, z],
            0.09,
            0.0,
        );
    }
    parts.push(legs.here());
    parts
}

/// The three lamps that light the forecourt, sunk in the soffit's fan.
fn lamps() -> Vec<Generator> {
    let mut parts = Vec::new();
    for [x, z] in [[-3.3, -3.6], [0.0, -4.55], [3.3, -3.6]] {
        let x = WING[0] + x;
        let y = soffit(z) - 0.10;
        let glass = cut_round(
            &[
                (0.0, -0.10),
                (0.22, -0.08),
                (0.40, 0.0),
                (0.44, 0.26),
                (0.0, 0.26),
            ],
            20,
            [x, y, z],
            Coat::Bulb,
        );
        parts.push(lit(glass, Lamp::Street { over: y - LOT }));
    }
    parts
}

/// The island: its kerb, the pumps, and what belongs beside them.
fn island() -> Vec<Generator> {
    let mut parts = vec![firm(worn(
        [7.2, 0.24, 1.36],
        0.45,
        [WING[0], LOT + 0.10, -2.6],
        Coat::Concrete,
    ))];
    for x in [-2.0, 0.0, 2.0] {
        parts.extend(fuel_pump::pump([WING[0] + x, LOT + 0.21, -2.6]));
    }
    let mut pen = Pen::new();
    // Cans of oil on a rack, a bin, a can for water with a rose on it.
    for (i, x) in [-1.12_f32, -0.88].into_iter().enumerate() {
        for k in 0..3 {
            let y = LOT + 0.22 + 0.25 * k as f32;
            let coat = [Coat::Amber, Coat::Cherry, Coat::Mint][(i + k) % 3];
            pen.rod(coat, [x, y, -2.6], [x, y + 0.20, -2.6], 0.085, 0.0);
        }
    }
    for y in [0.0, 0.25, 0.50, 0.75] {
        pen.block(
            Coat::Chrome,
            [0.50, 0.018, 0.24],
            [-1.0, LOT + 0.212 + y, -2.6],
        );
    }
    for x in [-1.25, -0.75] {
        pen.block(Coat::Chrome, [0.02, 0.98, 0.22], [x, LOT + 0.70, -2.6]);
    }
    pen.rod(
        Coat::Mint,
        [1.0, LOT + 0.62, -2.6],
        [1.0, LOT + 0.21, -2.6],
        0.17,
        0.2,
    );
    pen.rod(
        Coat::Chrome,
        [1.0, LOT + 0.60, -2.6],
        [1.0, LOT + 0.65, -2.6],
        0.18,
        0.0,
    );
    // Yellow lines on the kerb's ends.
    for x in [-3.36, 3.36] {
        pen.rod(
            Coat::Amber,
            [x, LOT + 0.21, -2.6],
            [x, LOT + 0.232, -2.6],
            0.36,
            0.0,
        );
    }
    parts.push(pen.part([WING[0], 0.0, 0.0], id_quat()));
    parts
}

/// The corners of the lot: desert in a low bed by the sign, the air hose,
/// a saguaro where the asphalt ends.
fn about() -> Vec<Generator> {
    let mut parts = vec![
        firm(worn(
            [3.9, 0.36, 1.9],
            0.8,
            [8.35, LOT + 0.10, -7.35],
            Coat::Concrete,
        )),
        desert::drift([1.70, 0.24, 0.76], [8.35, LOT + 0.26, -7.35], 0.05),
        desert::drift([1.9, 0.24, 0.75], [-8.2, LOT - 0.04, 5.8], 0.9),
        planted(desert::agave(0.62), [9.6, LOT + 0.42, -7.7], id_quat()),
        planted(desert::agave(0.62), [7.2, LOT + 0.35, -7.70], quat_y(0.7)),
        planted(desert::agave(0.62), [-8.0, LOT + 0.12, 5.3], quat_y(0.3)),
    ];
    parts.extend(desert::set_down(
        desert::saguaro(3.4, &[(0.2, 0.34, 0.74), (3.3, 0.46, 0.90)]),
        [-8.6, LOT, 6.1],
    ));
    // Air and water: a drum-headed stand with its hoses on their hooks.
    let [x, z] = [-6.3, 0.6];
    parts.push(firm(drum(0.24, 1.15, 14, [x, LOT + 0.57, z], Coat::Mint)));
    parts.push(boss(
        [0.30, 0.30, 0.17],
        [10, 16],
        [x, LOT + 1.42, z],
        Coat::Cherry,
    ));
    let mut pen = Pen::new();
    pen.coin(Coat::Chrome, [0.21, 0.37], [x, LOT + 1.42, z]);
    pen.coin(Coat::Cream, [0.18, 0.385], [x, LOT + 1.42, z]);
    pen.rod(
        Coat::Dark,
        [x, LOT + 1.42, z - 0.20],
        [x + 0.09, LOT + 1.53, z - 0.20],
        0.012,
        0.5,
    );
    pen.rod(
        Coat::Chrome,
        [x, LOT + 1.10, z],
        [x, LOT + 1.18, z],
        0.27,
        0.0,
    );
    parts.push(pen.here());
    parts.push(limb(
        &[
            [x - 0.20, LOT + 0.95, z - 0.12, 0.022],
            [x - 0.42, LOT + 0.70, z - 0.16, 0.022],
            [x - 0.38, LOT + 0.25, z - 0.18, 0.022],
            [x - 0.62, LOT + 0.022, z - 0.35, 0.022],
            [x - 1.05, LOT + 0.022, z - 0.15, 0.022],
            [x - 1.10, LOT + 0.022, z - 0.70, 0.022],
        ],
        [6, 4],
        Coat::Rubber,
    ));
    parts
}

/// The sign at the road, on two fins: a sunset as wide as a car is long, the
/// arrow that brings you in, and the star.
fn sign() -> Vec<Generator> {
    const AT: [f32; 3] = [8.4, 0.0, -7.4];
    const DEEP: f32 = 0.22;
    let mut pen = Pen::new();
    // The sunset disc, a dusk sky let into both its faces.
    pen.coin(Coat::Sunset, [2.0, DEEP], [-0.15, 8.75, -DEEP / 2.0]);
    pen.coin(Coat::Dusk, [1.86, DEEP + 0.02], [-0.15, 8.75, -DEEP / 2.0]);
    // A mint boomerang under it with the cup.
    let shield: Vec<[f32; 2]> = signs::boomerang(3.5, 2.5)
        .into_iter()
        .map(|[x, y]| [x + 0.35, y + 5.65])
        .collect();
    let mut second = Pen::new();
    signs::board(
        &mut second,
        &shield,
        DEEP - 0.05,
        [Coat::Mint, Coat::Mint, Coat::Chrome],
    );
    pen.set(&second, [0.0, 0.0, -0.025], id_quat());
    // The pictures, drawn once and hung on both faces.
    let mut sunset = Pen::new();
    signs::saguaro().draw(&mut sunset, 3.35, [0.0, 0.0], 0.034);
    let ring = signs::closed(&signs::circle([0.0, 0.0], 1.72, 24));
    signs::tube(&mut sunset, Coat::Pink, &ring, 0.030);
    let mut coffee = Pen::new();
    signs::cup().draw(&mut coffee, 1.25, [0.0, 0.0], 0.024);
    signs::steam(1.0).light(&mut coffee, 1.15, [0.0, 0.0], 0.020);
    for (z, turn) in [(0.010, id_quat()), (-DEEP - 0.010, front())] {
        pen.set(&sunset, [-0.15, 8.75, z], turn);
    }
    for (z, turn) in [(-0.025, id_quat()), (0.025 - DEEP, front())] {
        pen.set(&coffee, [0.30, 5.72, z], turn);
    }
    // The arrow sweeps out over the disc's shoulder and down to the pumps,
    // which lie to the right of who comes from the road.
    let spine = signs::flowing(
        &[
            [-2.9, 9.6],
            [-2.2, 10.95],
            [-0.2, 11.6],
            [2.0, 10.8],
            [3.05, 8.8],
            [3.15, 7.3],
        ],
        3,
    );
    let cut = signs::ribbon(&spine, [0.50, 0.80], Some([1.05, 0.95]));
    let mut arrow = Pen::new();
    signs::board(
        &mut arrow,
        &cut,
        DEEP + 0.06,
        [Coat::Cherry, Coat::Cherry, Coat::Cream],
    );
    pen.set(&arrow, [0.0, 0.0, 0.03], id_quat());
    let points = signs::spaced(&spine, 21);
    // The bulbs run on the side of the road and stand still behind.
    let near = [AT[0], AT[1], AT[2] - 0.03];
    let mut glass = Pen::new();
    let mut parts = signs::chasing(&mut glass, &points, 0.085, near, front());
    parts.push(glass.part(near, front()));
    let mut still = Pen::new();
    let away: Vec<[f32; 2]> = points.iter().step_by(2).map(|[x, y]| [-x, *y]).collect();
    signs::bulbs(&mut still, Coat::Bulb, &away, 0.085, 0.045);
    pen.set(&still, [0.0, 0.0, -0.03 - DEEP], front());
    // Two fins carry it, joined by bars; they run on inside the boards.
    let mut masts = Pen::new();
    for (x, top) in [(-0.62, 10.4), (0.75, 10.2)] {
        masts.block(
            Coat::Cream,
            [0.14, top - 4.0, DEEP - 0.06],
            [x, (top + 4.0) / 2.0, -DEEP / 2.0],
        );
        masts.block(Coat::Cherry, [0.06, 3.9, 0.44], [x, 2.35, -DEEP / 2.0]);
    }
    for i in 0..6 {
        masts.block(
            Coat::Chrome,
            [1.3, 0.07, 0.12],
            [0.065, 1.05 + 0.60 * i as f32, -DEEP / 2.0],
        );
    }
    // Struts from the disc hold the arrow out.
    for [x, y] in [[-1.95, 10.85], [2.35, 10.25], [2.95, 8.80]] {
        let from = [-0.15 + 0.62 * (x + 0.15), 8.75 + 0.62 * (y - 8.75)];
        masts.rod(
            Coat::Chrome,
            [from[0], from[1], -DEEP / 2.0],
            [x, y, -DEEP / 2.0],
            0.055,
            0.0,
        );
    }
    pen.set(&masts, [0.0; 3], id_quat());
    let mut frame = pen.part(AT, front());
    frame.audio = fx::neon_buzz();
    parts.push(frame);
    for x in [0.62, -0.75] {
        parts.push(firm(slab(
            [0.22, 4.4, 0.38],
            [AT[0] + x, 2.2, AT[2] + DEEP / 2.0],
            Coat::Cream,
        )));
    }
    // The star on its spindle, turning slowly.
    let hub = [AT[0] - 0.1, 12.5, AT[2] + DEEP / 2.0];
    let mut spindle = Pen::new();
    spindle.rod(Coat::Chrome, [hub[0], 10.5, hub[2]], hub, 0.06, 0.3);
    parts.push(spindle.here());
    let mut star = Pen::new();
    signs::sputnik(
        &mut star,
        [0.0; 3],
        1.15,
        13,
        [Coat::Chrome, Coat::Gold, Coat::Cherry],
    );
    let ball = boss([0.20, 0.20, 0.20], [8, 12], hub, Coat::Chrome);
    parts.push(turning(
        ball,
        [0.0, 1.0, 0.0],
        steady(12.0),
        vec![star.part(hub, id_quat())],
    ));
    parts
}
