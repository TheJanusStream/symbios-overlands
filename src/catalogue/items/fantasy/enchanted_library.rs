//! Enchanted library - a High-Fantasy secondary. A great book lies open face
//! down over the reading hall and is its roof, pages under violet covers; the
//! buttresses are tomes as tall as the wall, and a smaller book keeps the
//! rain off the portal. At the corner stands the star tower under a dome of
//! gilded constellations, and what is out on loan flies home by itself.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, battered, boss, carried, cushion, firm, footing, hoop, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, round, slab, thrown, tipped, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::{Fp4, Generator};
use crate::seeded_defaults::ThemeArchetype;

use super::building::Hat;
use super::coats::Coat;
use super::fx;
use super::growth::{cat, owl, root, tuft, wisteria};
use super::ornament::{
    Door, Lancet, armillary, book, bracket, flying_book, glint, lantern, moon_window, rune,
};

pub struct EnchantedLibrary;

impl CatalogueEntry for EnchantedLibrary {
    fn slug(&self) -> &'static str {
        "enchanted_library"
    }
    fn name(&self) -> &'static str {
        "Enchanted Library"
    }
    fn description(&self) -> &'static str {
        "Hall roofed by a giant open book, tomes for buttresses, a dome of gilded stars, and books that fly home."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    /// Leads a settlement of its theme as its landmark (#1783).
    fn leads(&self) -> bool {
        true
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Fantasy]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::FANTASY_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 9.0,
            min_spawn_dist: 42.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// The floor, the wall's head, and the roof's ridge.
const FLOOR: f32 = 0.90;
const EAVES: f32 = 5.10;
const RIDGE: f32 = 9.30;
/// The hall: half its width, its front and its back.
const HALF: f32 = 3.60;
const FRONT: f32 = -2.90;
const BACK: f32 = 3.20;
/// The middle of the star tower, and its radius.
const TOWER: [f32; 3] = [4.30, FLOOR, -1.35];
const ROUND: f32 = 1.55;

fn looking(turn: f32) -> Fp4 {
    quat_y(-turn - FRAC_PI_2)
}

/// A book standing open, face down: its spine along Z on top. `half` is how
/// far its covers reach out and `drop` how far down, `deep` its length; the
/// spine's top is at the origin.
fn open_book(half: f32, drop: f32, deep: f32, thick: f32, cover: Coat) -> Vec<Generator> {
    let long = half.hypot(drop);
    let slope = drop.atan2(half);
    let mut parts = Vec::new();
    for e in [-1.0_f32, 1.0] {
        let turn = quat_z(-e * slope);
        // A point `along` the cover from the spine and `under` it.
        let on = |along: f32, under: f32, z: f32| {
            [
                e * (along * slope.cos() - under * slope.sin()),
                -along * slope.sin() - under * slope.cos(),
                z,
            ]
        };
        let mut lay = |size: [f32; 3], at: [f32; 3], edge: f32, coat: Coat| {
            parts.push(firm(tipped(worn(size, edge, at, coat), turn)));
        };
        lay(
            [long, thick, deep],
            on(long / 2.0, thick / 2.0, 0.0),
            0.03,
            cover,
        );
        // The pages, in two gatherings that fan a little at the edge.
        let gather = |to: f32, under: f32| {
            let from = thick * under * slope.tan() + 0.02;
            (long * to - from, (long * to + from) / 2.0)
        };
        let (wide, mid) = gather(0.955, 2.6);
        lay(
            [wide, thick * 1.7, deep - thick * 2.4],
            on(mid, thick * 1.75, 0.0),
            0.05,
            Coat::Paper,
        );
        let (wide, mid) = gather(0.915, 3.95);
        lay(
            [wide, thick * 1.5, deep - thick * 3.4],
            on(mid, thick * 3.20, 0.0),
            0.05,
            Coat::Cream,
        );
        // Gilding: along the foot of the cover, and at both ends of it.
        lay(
            [thick * 1.0, thick * 1.25, deep + 0.05],
            on(long - thick * 0.4, thick * 0.5, 0.0),
            0.02,
            Coat::Gold,
        );
        for end in [-1.0, 1.0] {
            lay(
                [long * 0.985, thick * 1.18, thick * 0.9],
                on(long * 0.495, thick * 0.5, end * (deep / 2.0 - thick * 0.25)),
                0.02,
                Coat::Gold,
            );
        }
    }
    let ridge = |z: f32, r: f32| [0.0, -thick * 0.7, z, r];
    let end = deep / 2.0 + 0.10;
    parts.push(limb(
        &[ridge(-end, thick * 1.5), ridge(end, thick * 1.5)],
        [12, 2],
        Coat::IndigoPaint,
    ));
    for i in 0..5 {
        let z = (deep / 2.0 - 0.35 * thick) * (i as f32 - 2.0) / 2.0;
        parts.push(limb(
            &[
                ridge(z - thick * 0.5, thick * 1.72),
                ridge(z + thick * 0.5, thick * 1.72),
            ],
            [12, 2],
            Coat::Gold,
        ));
    }
    parts
}

/// A tome for a buttress: it stands on its foot at the origin, its spine to
/// the front.
fn tome([w, h, d]: [f32; 3], coat: Coat, mark: usize) -> Vec<Generator> {
    let back = -d / 2.0;
    let mut parts = vec![
        firm(worn([w, h, d], 0.04, [0.0, h / 2.0, 0.0], coat)),
        cushion(
            [w * 0.50, h * 0.497, 0.17],
            [1.0, 0.25],
            [6, 14],
            [0.0, h / 2.0, back],
            coat,
        ),
        worn(
            [w * 0.74, 0.16, d * 0.9],
            0.03,
            [0.0, h + 0.02, 0.03],
            Coat::Paper,
        ),
    ];
    for t in [0.14, 0.86] {
        parts.push(cushion(
            [w * 0.495, 0.055, 0.205],
            [1.0, 0.25],
            [4, 14],
            [0.0, h * t, back],
            Coat::Gold,
        ));
    }
    parts.extend(rune(
        mark,
        [0.0, h * 0.51, back - 0.185],
        w * 0.52,
        Coat::Gold,
    ));
    parts
}

fn tomes() -> Vec<Generator> {
    const RED: Coat = Coat::Cap;
    let mut parts = Vec::new();
    // At the sides, between the windows; and two at each side of the portal.
    for (i, (at, turn, h, coat)) in [
        ([-HALF - 0.22, -1.05], FRAC_PI_2, 3.55, Coat::VioletPaint),
        ([-HALF - 0.22, 1.05], FRAC_PI_2, 3.20, RED),
        ([HALF + 0.22, 1.05], -FRAC_PI_2, 3.45, RED),
        ([HALF + 0.22, 2.85], -FRAC_PI_2, 3.20, Coat::VioletPaint),
        ([-2.86, FRONT - 0.22], 0.0, 3.75, Coat::IndigoPaint),
        ([-1.96, FRONT - 0.20], 0.0, 3.15, RED),
        ([1.96, FRONT - 0.20], 0.0, 3.45, Coat::VioletPaint),
    ]
    .into_iter()
    .enumerate()
    {
        let [x, z] = at;
        let w = 0.80 - 0.07 * (i % 3) as f32;
        parts.extend(carried(
            tome([w, h, 0.72], coat, [2, 4, 1, 3][i % 4]),
            [x, FLOOR, z],
            quat_y(turn),
            1.0,
        ));
    }
    parts
}

/// The hall under its book, its windows, and its portal.
fn hall() -> Vec<Generator> {
    let deep = BACK - FRONT;
    let mid = (FRONT + BACK) / 2.0;
    let mut parts = vec![
        firm(slab(
            [2.0 * HALF, EAVES - FLOOR + 0.3, deep],
            [0.0, (EAVES + FLOOR) / 2.0, mid],
            Coat::Stone,
        )),
        worn(
            [2.0 * HALF + 0.24, 0.50, deep + 0.24],
            0.06,
            [0.0, FLOOR + 0.20, mid],
            Coat::Smooth,
        ),
        firm(battered(
            [2.0 * HALF - 0.02, RIDGE - EAVES - 0.45, deep - 0.06],
            [0.0, EAVES - 0.02, mid],
            [0.97, 0.0],
            0.02,
            Coat::Smooth,
        )),
    ];
    parts.extend(carried(
        open_book(4.75, 5.10, deep + 1.5, 0.21, Coat::Violet),
        [0.0, RIDGE + 0.32, mid],
        quat_y(0.0),
        1.0,
    ));
    let tall = Lancet {
        half: 0.44,
        tall: 1.90,
        rows: 3,
        glass: 0,
    };
    for (i, (x, z, turn)) in [
        (-HALF, 0.0, FRAC_PI_2),
        (-HALF, 1.95, FRAC_PI_2),
        (HALF, 1.95, -FRAC_PI_2),
        (0.0, BACK, TAU / 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        let out = 0.02;
        let [nx, _, nz] = [-turn.sin(), 0.0, -turn.cos()];
        parts.extend(
            Lancet {
                glass: i + 2,
                ..tall
            }
            .at([x + nx * out, FLOOR + 0.95, z + nz * out], quat_y(turn)),
        );
    }
    parts.extend(moon_window([0.0, 6.45, FRONT + 0.0], 0.92, quat_y(0.0)));
    parts.extend(moon_window(
        [0.0, 6.45, BACK + 0.0],
        0.70,
        quat_y(TAU / 2.0),
    ));
    // The portal under its own book, and its two brackets.
    let door = Door {
        half: 0.82,
        tall: 1.75,
        round: false,
        frame: Coat::Smooth,
    };
    parts.extend(door.at([0.0, FLOOR, FRONT - 0.04], quat_y(0.0)));
    parts.extend(carried(
        open_book(1.55, 0.95, 1.55, 0.10, Coat::IndigoPaint),
        [0.0, 5.02, FRONT - 0.72],
        quat_y(0.0),
        1.0,
    ));
    for (e, light) in [(-1.0_f32, true), (1.0, false)] {
        parts.push(limb(
            &[
                [e * 1.36, 2.55, FRONT + 0.05, 0.10],
                [e * 1.36, 3.05, FRONT - 0.35, 0.09],
                [e * 1.30, 3.98, FRONT - 1.12, 0.075],
            ],
            [8, 4],
            Coat::Wood,
        ));
        let (arm, hook) = bracket([e * 2.42, 4.70, FRONT + 0.05], 0.66);
        parts.push(arm);
        parts.extend(lantern(
            hook,
            0.62,
            light.then_some(Lamp::Flame { over: 3.2 }),
        ));
    }
    parts
}

/// The star tower: a round stair, its windows, and the dome with the
/// constellations on it.
fn star_tower() -> Vec<Generator> {
    const TOP: f32 = 7.15;
    let wall = [
        (ROUND + 0.18, -0.02),
        (ROUND + 0.18, 0.38),
        (ROUND, 0.50),
        (ROUND, TOP - 0.55),
        (ROUND + 0.30, TOP - 0.10),
        (ROUND + 0.30, TOP),
        (0.0, TOP),
    ];
    let mut parts = vec![firm(thrown(&wall, 26, TOWER, Coat::Stone))];
    let up = |y: f32| plus(TOWER, [0.0, y, 0.0]);
    parts.push(hoop([ROUND + 0.02, 0.055], [6, 28], up(3.35), Coat::Gold));
    parts.push(hoop(
        [ROUND + 0.33, 0.07],
        [6, 30],
        up(TOP - 0.03),
        Coat::Gold,
    ));
    let window = Lancet {
        half: 0.32,
        tall: 1.15,
        rows: 2,
        glass: 1,
    };
    for (turn, y) in [
        (-FRAC_PI_2, 4.05),
        (-0.55, 4.35),
        (-1.15, 1.05),
        (0.75, 4.60),
    ] {
        parts.extend(window.at(plus(TOWER, round(turn, ROUND + 0.015, y)), looking(turn)));
    }
    // The dome, drawn in at its foot like an onion's.
    const DOME: [(f32, f32); 9] = [
        (1.66, 0.0),
        (1.86, 0.35),
        (1.92, 0.80),
        (1.78, 1.35),
        (1.42, 1.85),
        (0.92, 2.22),
        (0.45, 2.48),
        (0.18, 2.80),
        (0.0, 2.95),
    ];
    parts.push(firm(thrown(&DOME, 30, up(TOP - 0.02), Coat::IndigoPaint)));
    let skin = |high: f32| {
        let i = DOME
            .iter()
            .rposition(|&(_, y)| y <= high)
            .unwrap_or(0)
            .min(DOME.len() - 2);
        let [(r0, y0), (r1, y1)] = [DOME[i], DOME[i + 1]];
        let out = r0 + (r1 - r0) * (high - y0) / (y1 - y0);
        // How far the skin leans back there.
        (out, ((r0 - r1) / (y1 - y0)).atan())
    };
    for i in 0..13 {
        let high = [0.55, 1.05, 1.55, 0.80, 1.95, 1.30][i % 6];
        let turn = 2.399 * i as f32;
        let (out, back) = skin(high);
        let at = plus(TOWER, round(turn, out + 0.03, TOP + high));
        let size = [0.27, 0.16, 0.21][i % 3];
        parts.push(tipped(
            glint([0.0; 3], size, Coat::Gold),
            quat_mul(looking(turn), quat_x(-back)),
        ));
        if let Some(part) = parts.last_mut() {
            part.transform.translation.0 = at;
        }
    }
    parts.push(limb(
        &[
            {
                let [x, y, z] = up(TOP + 2.70);
                [x, y, z, 0.10]
            },
            {
                let [x, y, z] = up(TOP + 3.25);
                [x, y, z, 0.05]
            },
        ],
        [8, 2],
        Coat::Gold,
    ));
    let mut sphere = armillary(up(TOP + 3.75), 0.72, Coat::Violetlight);
    sphere = lit(sphere, Lamp::Bulb { over: 3.0 });
    parts.push(sphere);
    parts
}

/// The little turret at the other corner, where the oldest books are kept.
fn turret() -> Vec<Generator> {
    const AT: [f32; 3] = [-4.05, 1.30, -2.55];
    let wall = [
        (0.0, 2.10),
        (0.14, 2.20),
        (0.30, 2.60),
        (0.92, 3.55),
        (0.96, 3.70),
        (0.84, 3.80),
        (0.80, 6.15),
        (0.0, 6.15),
    ];
    let mut parts = vec![firm(thrown(
        &wall,
        20,
        plus(AT, [0.0, FLOOR, 0.0]),
        Coat::Smooth,
    ))];
    parts.push(hoop(
        [0.965, 0.045],
        [6, 22],
        plus(AT, [0.0, FLOOR + 3.66, 0.0]),
        Coat::Gold,
    ));
    parts.push(boss(
        [0.13, 0.2, 0.13],
        [8, 10],
        plus(AT, [0.0, FLOOR + 2.06, 0.0]),
        Coat::Gold,
    ));
    let window = Lancet {
        half: 0.22,
        tall: 0.95,
        rows: 2,
        glass: 0,
    };
    for turn in [-1.35, -2.75] {
        parts.extend(window.at(plus(AT, round(turn, 0.835, FLOOR + 4.25)), looking(turn)));
    }
    let hat = Hat {
        eaves: plus(AT, [0.0, FLOOR + 6.12, 0.0]),
        radius: 1.35,
        height: 3.60,
        lean: [-0.95, -0.15],
        slates: Coat::Indigo,
        trim: Coat::Gold,
    };
    parts.extend(hat.build());
    parts.push(hat.band(0.46));
    parts.push(hat.drop());
    parts
}

/// The forecourt: round steps, books left out, a reader's lamp, the cat,
/// and the tree that leans on the wall behind.
fn court() -> Vec<Generator> {
    let mut parts = Vec::new();
    for i in 0..2 {
        let top = FLOOR * (i + 1) as f32 / 3.0;
        let grow = 0.38 * (2 - i) as f32;
        parts.push(firm(worn(
            [3.3 + 2.0 * grow, top + 0.34 + 0.03 * i as f32, 1.0 + grow],
            0.30,
            [
                0.0,
                (top - 0.34 - 0.03 * i as f32) / 2.0,
                -4.0 - grow / 2.0 + 0.10,
            ],
            [Coat::Smooth, Coat::Stone][i % 2],
        )));
    }
    let pile = [-3.75, FLOOR, -3.65];
    let mut y = 0.0;
    for (i, (size, coat)) in [
        ([1.05, 0.20, 0.75], Coat::Cap),
        ([0.80, 0.18, 0.60], Coat::VioletPaint),
    ]
    .into_iter()
    .enumerate()
    {
        parts.extend(book(
            plus(pile, [0.0, y, 0.0]),
            size,
            quat_y(0.35 - 0.4 * i as f32),
            coat,
        ));
        y += size[1] + 0.005;
    }
    parts.extend(cat(plus(pile, [0.0, y - 0.01, 0.0]), -0.2, 0.50));

    parts.extend(owl([0.0, RIDGE + 0.42, FRONT - 0.45], 0.2, 0.62));
    // The tree.
    let trunk = [
        [-4.75, 0.70, 3.10, 0.42],
        [-4.60, 1.70, 2.70, 0.29],
        [-4.85, 2.80, 2.20, 0.25],
        [-4.95, 3.90, 1.90, 0.21],
        [-5.20, 4.90, 1.20, 0.17],
        [-5.10, 5.60, 0.40, 0.12],
        [-4.75, 6.05, -0.40, 0.06],
    ];
    parts.push(limb(&trunk, [9, 3], Coat::Bark));
    for (i, turn) in [0.6_f32, 2.2, 3.7].into_iter().enumerate() {
        let mut leg = root(turn, [0.16, 0.75], 0.95, 0.19, i + 4);
        leg.transform.translation.0 = plus(leg.transform.translation.0, [-4.70, FLOOR, 3.05]);
        parts.push(leg);
    }
    for (i, (at, half)) in [
        ([-5.15, 5.35, 1.05], [0.85, 0.50, 0.90]),
        ([-4.95, 6.20, -0.25], [0.75, 0.42, 0.80]),
        ([-5.05, 3.95, 2.20], [0.55, 0.36, 0.55]),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Blossom, Coat::Blossom, Coat::Leaf][i];
        parts.push(tuft(at, half, 5, i + 3, coat));
        parts.push(wisteria(
            plus(at, [-0.10, -half[1] * 0.5, -0.25]),
            0.85,
            0.15,
        ));
    }
    parts
}

fn build_tree() -> Generator {
    let base = firm(worn(
        [12.0, FLOOR + 0.30, 8.0],
        0.60,
        [0.0, (FLOOR - 0.30) / 2.0, 0.0],
        Coat::Stone,
    ));
    let mut parts = hall();
    parts.extend(tomes());
    parts.extend(star_tower());
    parts.extend(turret());
    parts.extend(court());
    parts.push(footing(11.8, 7.8, [0.0, 0.0], 9.0));
    // Out on loan, and on the way home. These are meant to hang in the air.
    for (i, (at, size)) in [
        ([1.35, 7.10, -4.60], 0.95),
        ([-1.70, 6.20, -4.95], 0.75),
        ([-2.90, 10.40, -0.60], 0.85),
    ]
    .into_iter()
    .enumerate()
    {
        let coat = [Coat::Cap, Coat::VioletPaint, Coat::IndigoPaint, Coat::Cap][i];
        parts.push(flying_book(at, size, 90.0 * i as f32, coat));
    }
    let mut library = nest(base, parts);
    attach(
        &mut library,
        fx::mana_motes([0.0, 4.6, FRONT - 1.2], 0x0E1C_4A17),
    );
    library
}
