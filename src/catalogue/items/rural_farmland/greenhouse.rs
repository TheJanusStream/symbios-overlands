//! Greenhouse - a Rural/Farmland secondary (#972). A barn made of glass: the
//! gambrel line of its neighbours in white bars on a dwarf wall of
//! fieldstone, so full of green that it stands against the panes. Tomatoes
//! and beans grow in the ground on one side, seedlings, lettuces and chard
//! stand in pots on a bench on the other, a lemon tree has the warm end.
//! Lamps burn over them at every hour: that is what makes the melons sweet.
//!
//! The glass is cards on flat quads between real bars: the panes are cut
//! away and the plants behind them are plants.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::solarpunk::plants::{Garden, Plant};
use crate::catalogue::items::util::{
    bind, bind_walls, boss, cut_round, drum, firm, footing, glow, id_quat, nest, plane, prim,
    quat_mul, quat_x, quat_y, quat_z, slab, textured,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::pds::{
    Fp, Fp3, Fp4, Fp64, SovereignMaterialSettings, SovereignTextureConfig, SovereignWindowConfig,
};
use crate::seeded_defaults::ThemeArchetype;

use super::beasts::cat;
use super::carpentry::{Bracing, Roof, brackets, hood, lantern, leaf, rod, stood};
use super::coats::{Coat, GREY, MILK, SLATE};
use super::quilts::Block;
use super::yard::{barrow, pail};

pub struct Greenhouse;

impl CatalogueEntry for Greenhouse {
    fn slug(&self) -> &'static str {
        "greenhouse"
    }
    fn name(&self) -> &'static str {
        "Greenhouse"
    }
    fn description(&self) -> &'static str {
        "Little glass barn full of tomatoes, beans and a lemon tree, grow lamps burning over them day and night."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::RuralFarmland]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FARM_BAND
    }
    fn site(&self) -> crate::catalogue::SitePreference {
        crate::catalogue::SitePreference::ValleyFloor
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

/// Half its width to the glass, half its length, the bays along it.
const W: f32 = 2.40;
const L: f32 = 3.80;
const BAYS: usize = 4;
const FLOOR: f32 = 0.22;
/// The dwarf wall's coping, and the eave.
const SILL: f32 = 0.86;
const EAVE: f32 = 2.42;
/// Half the roof's line over the eave.
const LINE: [[f32; 2]; 3] = [[0.0, 2.02], [1.42, 1.32], [W, 0.0]];
/// Half the width of the door's opening.
const DOOR: f32 = 0.78;

/// The panes of one card, `panes` across and up, their bars white. They glow
/// a little with the lamps behind them, at every hour, as those do.
fn panes(across: u32, up: u32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3([1.0, 0.52, 0.34]),
        emission_strength: Fp(0.12),
        ..textured(
            0.5,
            0.0,
            1.0,
            SovereignTextureConfig::Window(SovereignWindowConfig {
                panes_x: across,
                panes_y: up,
                frame_width: Fp64(0.012),
                mullion_thickness: Fp64(0.0065),
                corner_radius: Fp64(0.0),
                glass_opacity: Fp64(0.1),
                grime_level: Fp64(0.0),
                color_frame: Fp3(MILK),
                ..Default::default()
            }),
        )
    }
}

fn card(size: [f32; 2], count: [u32; 2], at: [f32; 3], turn: Fp4) -> Generator {
    prim(plane(size, panes(count[0], count[1])), at, turn)
}

/// The glass: a card a wall, a card a slope, and beside the doors.
fn glass() -> Vec<Generator> {
    let mut parts = Vec::new();
    let up = quat_x(-FRAC_PI_2);
    let high = EAVE - SILL;
    let mid = (EAVE + SILL) / 2.0;
    for e in [-1.0f32, 1.0] {
        let side = quat_mul(quat_y(-e * FRAC_PI_2), up);
        parts.push(card([2.0 * L, high], [16, 3], [e * W, mid, 0.0], side));
        for (i, run) in LINE.windows(2).enumerate() {
            let [[x0, y0], [x1, y1]] = [run[0], run[1]];
            let long = (x1 - x0).hypot(y1 - y0);
            let turn = quat_z(e * (y1 - y0).atan2(x1 - x0));
            let at = [e * (x0 + x1) / 2.0, EAVE + (y0 + y1) / 2.0, 0.0];
            parts.push(card([long, 2.0 * L], [3 + i as u32, 16], at, turn));
        }
        let wide = W - DOOR;
        parts.push(card(
            [wide, high],
            [3, 3],
            [e * (W + DOOR) / 2.0, mid, -L],
            up,
        ));
    }
    let back = quat_mul(quat_y(PI), up);
    parts.push(card([2.0 * W, high], [10, 3], [0.0, mid, L], back));
    parts
}

/// The white frame: a rib to every bay, purlins, the ridge.
fn frame() -> Vec<Generator> {
    let mut parts = Vec::new();
    let c = Coat::Milk;
    let bay = 2.0 * L / BAYS as f32;
    for i in 0..=BAYS {
        let z = -L + bay * i as f32;
        for e in [-1.0f32, 1.0] {
            parts.push(slab(
                [0.10, EAVE - SILL + 0.04, 0.10],
                [e * W, (EAVE + SILL) / 2.0, z],
                c,
            ));
            for run in LINE.windows(2) {
                let [a, b] = [run[0], run[1]];
                parts.push(rod(
                    [e * a[0], EAVE + a[1], z],
                    [e * b[0], EAVE + b[1], z],
                    [0.050; 2],
                    c,
                ));
            }
            // A tie with a brace, over the heads.
            parts.push(rod(
                [e * 0.40, EAVE + 1.82, z],
                [e * 1.75, EAVE + 0.72, z],
                [0.022; 2],
                c,
            ));
        }
    }
    let whole = 2.0 * L + 0.12;
    for e in [-1.0f32, 1.0] {
        parts.push(slab([0.14, 0.10, whole], [e * W, EAVE, 0.0], c));
        parts.push(slab(
            [0.09, 0.08, whole],
            [e * LINE[1][0], EAVE + LINE[1][1], 0.0],
            c,
        ));
        // The gutter.
        parts.push(rod(
            [e * (W + 0.12), EAVE - 0.02, -L - 0.08],
            [e * (W + 0.12), EAVE - 0.05, L + 0.08],
            [0.052; 2],
            Coat::Copper,
        ));
    }
    parts.push(slab(
        [0.16, 0.14, whole + 0.10],
        [0.0, EAVE + LINE[0][1] + 0.05, 0.0],
        c,
    ));
    // The ridge's cresting: a row of little copper knobs.
    for i in 0..=8 {
        let z = -L + 0.95 * i as f32;
        let big = if i % 8 == 0 { 0.075 } else { 0.040 };
        parts.push(rod(
            [0.0, EAVE + LINE[0][1] + 0.10, z],
            [0.0, EAVE + LINE[0][1] + 0.16 + big * 2.0, z],
            [0.022, 0.012],
            Coat::Copper,
        ));
        parts.push(boss(
            [big; 3],
            [6, 10],
            [0.0, EAVE + LINE[0][1] + 0.16 + big * 2.0, z],
            Coat::Copper,
        ));
    }
    bind(parts)
}

/// The dwarf wall with its coping, and the boarded gables with their star.
fn walls() -> Vec<Generator> {
    let mut parts = Vec::new();
    const T: f32 = 0.30;
    let mut run = |size: [f32; 2], at: [f32; 2], cope: f32| {
        parts.push(firm(slab(
            [size[0], SILL - 0.08, size[1]],
            [at[0], (SILL - 0.08) / 2.0 + 0.0, at[1]],
            Coat::Fieldstone,
        )));
        parts.push(firm(slab(
            [size[0] + 0.8 * cope, cope, size[1] + 0.08],
            [at[0], SILL - 0.045, at[1]],
            Coat::PaleStone,
        )));
    };
    for e in [-1.0f32, 1.0] {
        run([T, 2.0 * L - T], [e * W, 0.0], 0.088);
        let from = DOOR + 0.06;
        run(
            [W + T / 2.0 - from, T],
            [e * (W + T / 2.0 + from) / 2.0, -L],
            0.096,
        );
    }
    run([2.0 * W + T, T], [0.0, L], 0.096);
    let roof = Roof {
        line: &LINE,
        long: 2.0 * L + 0.06,
        out: 0.0,
        tiles: Coat::Milk,
        trim: Coat::Milk,
    };
    let [front, back] = roof.gables([0.0, EAVE + 0.02, 0.0], W - 0.02, 0.09, Coat::Lap(MILK));
    parts.extend(front);
    parts.extend(back);
    parts
}

/// The way in: a red frame, one leaf open, a little roof on brackets.
fn entrance() -> Vec<Generator> {
    let z = -L;
    let head = EAVE - 0.02;
    let mut parts = Vec::new();
    for e in [-1.0f32, 1.0] {
        parts.push(slab(
            [0.12, head - FLOOR, 0.16],
            [e * (DOOR + 0.05), (head + FLOOR) / 2.0, z],
            Coat::Red,
        ));
    }
    parts.push(slab(
        [2.0 * DOOR + 0.30, 0.16, 0.18],
        [0.0, head + 0.02, z],
        Coat::Red,
    ));
    let half = |parts: &mut Vec<Generator>, hinge: f32, yaw: f32| {
        let [w, h] = [DOOR - 0.03, head - FLOOR - 0.10];
        let mut door = leaf(
            [w, 0.95],
            [0.0, 0.0, 0.0],
            Bracing::Zed,
            Coat::Red,
            Coat::Milk,
        );
        for x in [-w / 2.0 + 0.045, w / 2.0 - 0.045, 0.0] {
            door.push(slab(
                [if x == 0.0 { 0.03 } else { 0.08 }, h - 0.92, 0.06],
                [x, (h + 0.92) / 2.0, 0.0],
                Coat::Red,
            ));
        }
        for y in [h - 0.04, (h + 0.92) / 2.0] {
            door.push(slab([w - 0.02, 0.06, 0.05], [0.0, y, 0.0], Coat::Red));
        }
        let door = crate::catalogue::items::util::carried(
            door,
            [-hinge.signum() * w / 2.0, 0.0, 0.0],
            id_quat(),
            1.0,
        );
        parts.extend(stood(door, [hinge, FLOOR + 0.02, z - 0.02], yaw));
    };
    half(&mut parts, DOOR - 0.01, 0.0);
    half(&mut parts, -DOOR + 0.01, 104.0);
    let mut parts = bind_walls(parts);
    parts.push(hood(
        [2.3, 0.86, 0.52],
        [0.0, EAVE + 0.12, z - 0.42],
        [Coat::Scales(SLATE), Coat::Milk],
    ));
    let mut holds = Vec::new();
    for e in [-1.0f32, 1.0] {
        // The one that looks out from the wall.
        let mut sawn = brackets([0.0; 3], 0.55, Coat::Red);
        sawn.truncate(1);
        holds.extend(stood(sawn, [e * 1.00, EAVE + 0.10, z - 0.05], 90.0));
    }
    parts.extend(bind(holds));
    parts.extend(lantern([0.0, EAVE + 0.63, z - 0.62], 0.33, Some(2.0)));
    parts
}

/// What grows inside: benches of pots on one side, a bed on the other, the
/// lemon tree at the end, baskets under the ridge, the lamps over it all.
fn inside() -> Vec<Generator> {
    let mut parts = Vec::new();
    // Two benches like stairs, on the visitor's right as they come in.
    let bench = -W + 0.62;
    let steps = [(bench - 0.06, 1.02, 0.62), (bench + 0.60, 0.66, 0.52)];
    for (x, y, wide) in steps {
        for i in 0..3 {
            let along = wide / 3.0;
            let x = x + along * (i as f32 - 1.0);
            parts.push(slab(
                [along - 0.04, 0.04, 2.0 * L - 1.2],
                [x, y, 0.10],
                Coat::Grey,
            ));
        }
        for z in [-3.1f32, -1.0, 1.1, 3.2] {
            parts.push(slab([wide, 0.06, 0.07], [x, y - 0.05, z], Coat::Oak));
            for e in [-1.0, 1.0] {
                let leg = [x + e * (wide / 2.0 - 0.04), (y + FLOOR) / 2.0 - 0.04, z];
                parts.push(slab([0.06, y - FLOOR, 0.06], leg, Coat::Oak));
            }
        }
    }
    // The bed across from them, edged with boards.
    let bed_x = W - 0.80;
    parts.push(slab(
        [0.06, 0.36, 2.0 * L - 0.8],
        [bed_x - 0.66, FLOOR + 0.17, 0.05],
        Coat::Oak,
    ));
    parts.push(slab(
        [1.30, 0.24, 2.0 * L - 0.82],
        [bed_x, FLOOR + 0.15, 0.05],
        Coat::Dark,
    ));
    let soil = FLOOR + 0.26;
    let pot = |parts: &mut Vec<Generator>, at: [f32; 3], r: f32, coat: Coat| {
        parts.push(rod(
            at,
            [at[0], at[1] + r * 1.55, at[2]],
            [r * 0.72, r],
            coat,
        ));
    };
    let mut garden = Garden::new(0x6EE4).sides(3);
    let upper = [
        Plant::Tomato(1.05),
        Plant::Rose(2.0),
        Plant::Fern(0.75),
        Plant::Tomato(0.95),
        Plant::Rose(1.8),
        Plant::Fern(0.70),
        Plant::Tomato(1.05),
        Plant::Lavender(1.6),
    ];
    let lower = [
        Plant::Lettuce(1.25),
        Plant::Chard(1.35),
        Plant::Lavender(1.35),
        Plant::Lettuce(1.15),
        Plant::Chard(1.45),
        Plant::Lettuce(1.25),
        Plant::Lavender(1.4),
        Plant::Chard(1.3),
    ];
    for i in 0..8 {
        let z = -2.95 + 0.86 * i as f32;
        let glaze = if i % 3 == 1 { Coat::Indigo } else { Coat::Rust };
        let turn = 90.0 + 37.0 * i as f32;
        pot(&mut parts, [bench - 0.06, 1.04, z], 0.19, glaze);
        garden = garden.with(upper[i], [bench - 0.06, 1.04 + 0.27, z], turn);
        pot(&mut parts, [bench + 0.60, 0.68, z + 0.30], 0.17, Coat::Rust);
        garden = garden.with(lower[i], [bench + 0.60, 0.68 + 0.25, z + 0.30], turn);
    }
    // Tomatoes and beans to the eaves, melons and lettuce at their feet.
    for i in 0..7 {
        let z = -3.05 + 1.02 * i as f32;
        let tall = if i % 2 == 0 {
            Plant::Tomato(2.05)
        } else {
            Plant::Bean(2.35)
        };
        garden = garden
            .with(tall, [bed_x + 0.36, soil, z], -90.0 + 20.0 * (i % 3) as f32)
            .with(Plant::Tomato(1.55), [bed_x - 0.10, soil, z + 0.50], -70.0);
    }
    for i in 0..4 {
        let z = -2.70 + 1.75 * i as f32;
        garden = garden
            .with(
                Plant::Lettuce(1.1),
                [bed_x - 0.46, soil, z],
                50.0 * i as f32,
            )
            .with(
                Plant::Gourd(0.26),
                [bed_x - 0.42, soil, z + 0.80],
                80.0 * i as f32,
            );
    }
    // The lemon tree in its tub at the end of the path.
    let tub = [0.12, FLOOR, 2.75];
    parts.push(rod(
        tub,
        [tub[0], FLOOR + 0.52, tub[2]],
        [0.30, 0.40],
        Coat::Indigo,
    ));
    parts.push(rod(
        [tub[0], FLOOR + 0.42, tub[2]],
        [tub[0], FLOOR + 0.49, tub[2]],
        [0.415; 2],
        Coat::Gold,
    ));
    parts.push(rod(
        [tub[0], FLOOR + 0.48, tub[2]],
        [tub[0], FLOOR + 0.54, tub[2]],
        [0.36; 2],
        Coat::Dark,
    ));
    garden = garden.with(Plant::Lemon(2.7), [tub[0], FLOOR + 0.52, tub[2]], 180.0);
    // Baskets that hang from the ridge, spilling over.
    for z in [-2.4f32, -0.1, 1.55] {
        let at = EAVE + 0.55;
        parts.push(rod(
            [0.0, EAVE + 2.0, z],
            [0.0, at + 0.12, z],
            [0.010; 2],
            Coat::Iron,
        ));
        parts.push(rod(
            [0.0, at - 0.08, z],
            [0.0, at + 0.13, z],
            [0.12, 0.27],
            Coat::Oak,
        ));
        for i in 0..5 {
            let yaw = 72.0 * i as f32 + 30.0;
            garden = garden.with(Plant::Nasturtium(7.0), [0.0, at + 0.13, z], yaw);
        }
    }
    // The lamps: a dark shade a bay on either side, its tube burning.
    let mut tubes = Vec::new();
    for i in 0..BAYS {
        let z = -L + 2.0 * L / BAYS as f32 * (i as f32 + 0.5);
        for e in [-1.0f32, 1.0] {
            // They hang from the purlins.
            let at = [e * 1.39, EAVE + 0.46, z];
            parts.push(rod(
                [at[0], EAVE + 1.31, z],
                [at[0], at[1] + 0.06, z],
                [0.010; 2],
                Coat::Iron,
            ));
            parts.push(slab(
                [0.20, 0.05, 1.16],
                [at[0], at[1] + 0.05, z],
                Coat::Iron,
            ));
            let tube = slab([0.13, 0.05, 1.10], at, glow([1.0, 0.36, 0.30], 1.6));
            // One of them is the light of all.
            let over = Lamp::Bulb { over: at[1] - SILL };
            let one = i == BAYS / 2 && e > 0.0;
            tubes.push(if one { lit(tube, over) } else { tube });
        }
    }
    let mut parts = bind(parts);
    parts.extend(tubes);
    parts.push(garden.grown());
    parts
}

/// What stands round it: cold frames, a water butt, a barrow of pumpkins.
fn outside() -> Vec<Generator> {
    let mut parts = Vec::new();
    let mut bed = Garden::new(0x6EE5).sides(4);
    // Two cold frames against the long wall, their lights propped open.
    let x = -W - 0.72;
    for (i, z) in [-2.0f32, 0.0].into_iter().enumerate() {
        let mut one = vec![
            firm(slab([1.70, 0.46, 0.06], [0.0, 0.23, 0.42], Coat::Oak)),
            slab([1.70, 0.30, 0.06], [0.0, 0.15, -0.42], Coat::Oak),
            slab([1.60, 0.14, 0.80], [0.0, 0.09, 0.0], Coat::Dark),
        ];
        for e in [-1.0f32, 1.0] {
            one.push(slab([0.06, 0.33, 0.82], [e * 0.815, 0.155, 0.0], Coat::Oak));
        }
        let open: f32 = 0.95;
        let on = |t: f32, x: f32| {
            [
                x,
                0.48 + 0.90 * t * open.sin(),
                0.44 - 0.90 * t * open.cos(),
            ]
        };
        for x in [-0.80f32, 0.0, 0.80] {
            one.push(rod(on(0.0, x), on(1.0, x), [0.026; 2], Coat::Milk));
        }
        for t in [0.02, 0.5, 0.98] {
            one.push(rod(on(t, -0.82), on(t, 0.82), [0.024; 2], Coat::Milk));
        }
        one.push(rod(
            [0.55, 0.30, -0.36],
            on(0.9, 0.55),
            [0.014; 2],
            Coat::Iron,
        ));
        parts.extend(stood(one, [x, 0.0, z], 90.0));
        for k in 0..6 {
            let at = [
                x - 0.18 + 0.36 * (k % 2) as f32,
                0.15,
                z - 0.55 + 0.54 * (k / 2) as f32,
            ];
            let what = if (k + i) % 3 == 0 {
                Plant::Chard(0.55)
            } else {
                Plant::Lettuce(0.75)
            };
            bed = bed.with(what, at, 70.0 * k as f32);
        }
    }
    let mut parts = bind(parts);
    // The butt under the gutter's end.
    let butt = [W + 0.62, 0.0, -L + 0.75];
    parts.push(firm(crate::catalogue::items::util::thrown(
        &[
            (0.0, 0.0),
            (0.30, 0.0),
            (0.37, 0.24),
            (0.38, 0.52),
            (0.33, 0.92),
            (0.30, 0.92),
            (0.30, 0.86),
            (0.0, 0.86),
        ],
        18,
        butt,
        Coat::OnEnd(GREY, 0.10),
    )));
    parts.push(drum(0.295, 0.02, 16, [butt[0], 0.87, butt[2]], Coat::Water));
    let mut small = vec![
        rod(
            [W + 0.12, EAVE - 0.03, -L + 0.45],
            [butt[0] - 0.05, 1.45, butt[2]],
            [0.036; 2],
            Coat::Copper,
        ),
        rod(
            [butt[0] - 0.05, 1.47, butt[2]],
            [butt[0] - 0.05, 1.05, butt[2]],
            [0.036; 2],
            Coat::Copper,
        ),
    ];
    for y in [0.20, 0.70] {
        small.push(cut_round(
            &[
                (0.30, y - 0.025),
                (0.383, y - 0.025),
                (0.378, y + 0.025),
                (0.30, y + 0.025),
            ],
            18,
            [butt[0], 0.0, butt[2]],
            Coat::Iron,
        ));
    }
    parts.extend(bind(small));
    // A watering can by the door, a pail; the barrow and its load.
    parts.extend(stood(can(), [1.28, 0.0, -L - 0.72], 130.0));
    parts.extend(stood(
        pail(0.14, Coat::Zinc, Coat::Water),
        [W + 0.30, 0.0, -L - 0.45],
        0.0,
    ));
    let at = [-1.62, 0.0, -L - 1.05];
    parts.extend(stood(barrow(Coat::Indigo), at, 32.0));
    let turn = quat_y(32f32.to_radians());
    for (size, x, y, z) in [
        (0.40, -0.10, 0.45, 0.22),
        (0.36, 0.12, 0.45, -0.14),
        (0.27, 0.02, 0.74, 0.08),
        (0.22, 0.18, 0.45, 0.32),
    ] {
        let on = crate::catalogue::items::util::turned(turn, [x, 0.0, z]);
        bed = bed.with(
            Plant::Gourd(size),
            [at[0] + on[0], y, at[2] + on[2]],
            80.0 * size * 10.0,
        );
    }
    parts.extend(stood(cat(Coat::Ginger), [1.72, SILL, -L - 0.02], 20.0));
    // Flowers along the wall that takes the sun, and at the door.
    for i in 0..6 {
        let z = -2.35 + 1.05 * i as f32;
        let plant = if i % 2 == 0 {
            Plant::Hollyhock(1.5 + 0.1 * i as f32)
        } else {
            Plant::Sunflower(1.7)
        };
        bed = bed.with(plant, [W + 0.42, 0.0, z], -90.0).with(
            Plant::Tuft(0.55),
            [W + 0.62, 0.0, z + 0.5],
            -60.0,
        );
    }
    bed = bed.all([
        (Plant::Pumpkin(4.0), [2.30, 0.0, -L - 0.95], -30.0),
        (Plant::Lavender(0.9), [1.15, 0.0, -L - 0.38], 0.0),
        (Plant::Tuft(0.6), [-2.75, 0.0, -L + 0.35], 60.0),
        (Plant::Sunflower(1.6), [-2.75, 0.0, 1.55], 90.0),
        (Plant::Sunflower(1.9), [-2.70, 0.0, 2.30], 90.0),
        (Plant::Hollyhock(1.5), [-2.72, 0.0, 3.05], 90.0),
        (Plant::Wheat(0.8), [-1.4, 0.0, L + 0.45], 180.0),
        (Plant::Wheat(0.9), [1.2, 0.0, L + 0.50], 180.0),
        (Plant::Tuft(0.6), [0.1, 0.0, L + 0.42], 180.0),
    ]);
    parts.push(bed.grown());
    parts
}

/// A watering can, its spout to the front.
fn can() -> Vec<Generator> {
    let c = Coat::Zinc;
    bind(vec![
        rod([0.0; 3], [0.0, 0.26, 0.0], [0.135, 0.115], c),
        rod([0.0, 0.06, -0.10], [0.0, 0.33, -0.36], [0.030, 0.016], c),
        rod(
            [0.0, 0.32, -0.35],
            [0.0, 0.36, -0.40],
            [0.018, 0.050],
            Coat::Copper,
        ),
        rod([0.0, 0.25, 0.09], [0.0, 0.36, 0.0], [0.013; 2], c),
        rod([0.0, 0.36, 0.0], [0.0, 0.25, -0.09], [0.013; 2], c),
        rod([0.0, 0.22, 0.10], [0.0, 0.20, 0.20], [0.013; 2], c),
        rod([0.0, 0.20, 0.20], [0.0, 0.05, 0.12], [0.013; 2], c),
    ])
}

fn build_tree() -> Generator {
    // The path of flags down the middle is the floor and the sole.
    let root = firm(slab(
        [2.0 * W + 0.10, FLOOR + 0.05, 2.0 * L + 0.10],
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = walls();
    parts.push(firm(slab(
        [1.9, 0.15, 0.85],
        [0.0, 0.05, -L - 0.52],
        Coat::PaleStone,
    )));
    parts.extend(frame());
    parts.extend(entrance());
    // A star in either gable, over the doors and at the back.
    for (at, yaw) in [
        ([0.0, EAVE + 1.18, -L - 0.03], 0.0),
        ([0.0, EAVE + 0.92, L + 0.03], 180.0),
    ] {
        let half = if yaw == 0.0 { 0.42 } else { 0.62 };
        let star = Block::EightStar.board(
            half,
            [0.0; 3],
            [Coat::Red, Coat::Indigo],
            [Coat::Gold, Coat::Milk, Coat::Red],
        );
        parts.extend(bind(stood(star, at, yaw)));
    }
    parts.extend(inside());
    parts.extend(outside());
    parts.push(footing(2.0 * W, 2.0 * L, [0.0; 2], 6.0));
    // The cards last: they are looked through.
    parts.extend(glass());
    nest(root, bind(parts))
}
