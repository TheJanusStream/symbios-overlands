//! Big Top Club Room - a Sports / Recreation secondary building one walks
//! into (#2174). Eight white walls under one pointed tent, which hangs in the
//! Wave's four colours from a mast in the middle of the room. Round the
//! mast's foot runs a sofa of eight, each place in a colour of its own, and
//! whoever leans back there looks up into the cloth as into a parasol.
//! Everything else stands along the walls: cups, lockers, a table of kickers,
//! a target for darts, a bar for what comes after the game.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI, TAU};

use crate::items::indoors::{
    Joinery, OVER, Opening, Swing, Wall, burning, hung, keeper, massed, pane, row, stoop,
};
use crate::items::util::{
    boss, carried, cushion, cut_round, drum, firm, footing_disc, glow, hoop, id_quat, nest, plus,
    quat_mul, quat_x, quat_y, quat_z, round, seat, slab, strut, thrown, tint, tipped, turned,
    turning, vane, window_card,
};
use crate::making::bind_tight;
use crate::making::light::{Lamp, lit, lit_at};
use crate::making::wrought::{Wrought, arc};
use crate::pds::{Fp, Fp3, Generator, SovereignMaterialSettings};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::bands::{self, sheet};
use super::cloth::{Tent, mast};
use super::coats::{BANDS, Coat, LEAF, ORANGE, SKY, WARM, YELLOW};
use super::figures::Figure;
use super::kit::{ball, banner, set, tub};

type Draw = Wrought<Coat>;

pub struct ClubRoom;

impl CatalogueEntry for ClubRoom {
    fn slug(&self) -> &'static str {
        "club_room"
    }
    fn name(&self) -> &'static str {
        "Big Top Club Room"
    }
    fn description(&self) -> &'static str {
        "A round club room under a striped tent: a sofa about the mast, cups, lockers, table football and a bar."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::SportsRec]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::SPORTS_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: CLEARANCE,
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

const CLEARANCE: f32 = 6.0;
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.34;
/// From the middle to the face of each of the eight walls, how wide each is
/// (one that fills its corner), how thick and how high.
const OUT: f32 = 4.10;
const WIDE: f32 = 3.397;
const THICK: f32 = 0.20;
const TALL: f32 = 2.55;
/// How far the terrace goes round them.
const SOLE: f32 = 5.15;

const DOOR: Opening = Opening::door(0.0, 1.24, 2.20);
const LIGHTS: [Opening; 3] = [
    Opening::window(-1.13, 0.56, [0.50, 2.20]),
    DOOR,
    Opening::window(1.13, 0.56, [0.50, 2.20]),
];
const GREAT: Opening = Opening::window(0.0, 2.64, [0.56, 2.24]);

const TENT: Tent = Tent {
    top: [0.0, FLOOR + 5.35, 0.0],
    neck: 0.12,
    eave: [4.95, FLOOR + 2.42],
    gores: 16,
    sag: 0.35,
};

/// How high the cloth hangs over the floor at `r` from the mast.
fn cloth_at(r: f32) -> f32 {
    let t = (TENT.eave[0] - r) / (TENT.eave[0] - TENT.neck);
    TENT.eave[1] - FLOOR + (TENT.top[1] - TENT.eave[1]) * t - 4.0 * TENT.sag * t * (1.0 - t)
}

/// What is drawn before wall `k` as if it were the front one, its face at the
/// origin and the room toward +Z. The front is 0, the next is the one to the
/// right of who stands before the house.
fn walled(k: usize, parts: Vec<Generator>) -> Vec<Generator> {
    let turn = FRAC_PI_4 * k as f32;
    carried(
        parts,
        [-OUT * turn.sin(), 0.0, -OUT * turn.cos()],
        quat_y(turn),
        1.0,
    )
}

/// Cloth with the day behind it: a little of it shines through, at noon as
/// by night with the lamps under it.
fn daylit(color: [f32; 3], lit: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(tint(color, [1.0, 0.94, 0.84])),
        emission_strength: Fp(lit),
        roughness: Fp(0.85),
        metallic: Fp(0.0),
        uv_scale: Fp(1.0),
        ..Default::default()
    }
}

/// The tent, its mast, and the pennant that turns on it.
fn roof() -> Vec<Generator> {
    let pale = [0.84, 0.88, 0.90];
    let hues = [pale, SKY, pale, LEAF, pale, YELLOW, pale, ORANGE];
    let mut parts: Vec<Generator> = TENT
        .cloth(&[Coat::White])
        .into_iter()
        .enumerate()
        .map(|(i, mut gore)| {
            if let Some(common) = gore.kind.common_mut() {
                let hue = hues[i % hues.len()];
                common.material = daylit(hue, if hue == pale { 0.10 } else { 0.30 });
            }
            firm(gore)
        })
        .collect();
    parts.extend(TENT.rim(0.032, Coat::White));
    // Struts from the corners of the house hold its eave out.
    for i in 0..8 {
        let corner = TENT.corner(2 * i + 1);
        let k = (OUT + 0.28) / TENT.eave[0];
        parts.push(strut(
            [corner[0] * k, corner[1] - 0.42, corner[2] * k],
            corner,
            0.024,
            6,
            Coat::White.into(),
        ));
    }
    let top = TENT.top[1];
    parts.push(firm(drum(
        0.075,
        top - FLOOR - 0.60,
        14,
        [0.0, (top + FLOOR - 0.60) / 2.0, 0.0],
        Coat::White,
    )));
    parts.push(mast(
        [0.0, top - 0.75, 0.0],
        [0.0, top + 1.10, 0.0],
        0.072,
        Coat::White,
    ));
    parts.push(boss([0.19, 0.12, 0.19], [8, 16], TENT.top, Coat::Orange));
    let pennant = sheet(
        [0.92, 0.42],
        &[[0.0, 0.0], [0.0, 1.0], [1.0, 0.5]],
        Coat::Yellow,
    );
    parts.push(turning(
        drum(0.040, 0.44, 8, [0.0, top + 0.80, 0.0], Coat::White),
        [0.0, 1.0, 0.0],
        vane([-1.0, 0.0, 0.0]),
        vec![set(pennant, [-0.48, top + 0.59, 0.0], quat_y(0.0))],
    ));
    parts
}

/// A great window of one wall: white posts, a deep board, four panes.
fn glazed(hole: &Opening, across: usize) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let [x, y, _] = hole.middle();
    let mut w = Draw::new();
    let each = (wide - 0.05) / across as f32;
    for dx in row(across + 1, each) {
        w.block(
            Coat::White,
            [0.07, tall + 0.05, THICK + 0.05],
            [x + dx, y, THICK / 2.0],
        );
    }
    for (at, deep) in [(hole.sill, THICK + 0.20), (hole.head, THICK + 0.09)] {
        w.block(Coat::White, [wide + 0.14, 0.07, deep], [x, at, THICK / 2.0]);
    }
    vec![
        w.here(),
        pane(
            [x, y, THICK / 2.0 + 0.02],
            [wide - 0.03, tall - 0.03],
            window_card([0.80, 0.83, 0.86], across as u32, 1, 0.05, 0.004),
        ),
    ]
}

/// The eight walls, what closes them to the cloth, and the posts between.
fn walls() -> Vec<Generator> {
    let foot = FLOOR - 0.03;
    let mut parts = Vec::new();
    for k in 0..8 {
        let openings: &[Opening] = match k {
            0 => &LIGHTS,
            1 | 5 | 7 => &[GREAT],
            _ => &[],
        };
        let mut wall = Wall {
            wide: WIDE,
            // No two that meet in a corner end in one plane.
            tall: TALL + 0.03 - 0.006 * (k % 2) as f32,
            thick: THICK,
            openings,
        }
        .of(Coat::Render, Coat::White);
        match k {
            0 => {
                wall.extend(glazed(&LIGHTS[0], 1));
                wall.extend(glazed(&LIGHTS[2], 1));
            }
            1 | 5 | 7 => wall.extend(glazed(&GREAT, 4)),
            _ => {}
        }
        // The cloth rises from corner to corner, and the head of a wall
        // follows it.
        let mut w = Draw::new();
        let high = cloth_at(OUT - 0.02) + 0.01;
        for z in [0.03, THICK - 0.03] {
            w.sheet(
                Coat::White,
                &[
                    [-1.60, TALL - 0.02],
                    [1.60, TALL - 0.02],
                    [0.5, high],
                    [-0.5, high],
                ],
                z,
            );
        }
        // A rope of the Wave's own colours ties the cloth down within.
        w.block(
            BANDS[k % 4],
            [3.18, 0.10, 0.05],
            [0.0, TALL - 0.06, THICK + 0.012],
        );
        wall.push(w.here());
        parts.extend(walled(k, carried(wall, [0.0, foot, 0.0], id_quat(), 1.0)));
    }
    for k in 0..8 {
        let [x, _, z] = round(FRAC_PI_4 * k as f32 + FRAC_PI_8, 4.40, 0.0);
        parts.push(firm(drum(
            0.085,
            TALL + 0.10,
            10,
            [x, FLOOR + TALL / 2.0, z],
            Coat::White,
        )));
    }
    parts
}

/// The Wave on a flat face, `long` metres of it, its middle on the origin:
/// four bands each `band` high, which swell by `rise`.
fn swell(long: f32, band: f32, rise: f32) -> Draw {
    const STEPS: usize = 14;
    let mut w = Draw::new();
    for (i, coat) in BANDS.into_iter().enumerate() {
        let edge = |k: usize, up: f32| {
            let t = k as f32 / STEPS as f32;
            [long * (t - 0.5), up + rise * bands::swell(t)]
        };
        let top = (2.0 - i as f32) * band;
        // Each laps a little under the one over it.
        let low = top - band - 0.01;
        let outline: Vec<[f32; 2]> = (0..=STEPS)
            .map(|k| edge(k, low))
            .chain((0..=STEPS).rev().map(|k| edge(k, top)))
            .collect();
        w.sheet(coat, &outline, -0.018 + 0.004 * i as f32);
    }
    w
}

/// What the walls wear outside: the Wave along the closed ones, a player on
/// each, and the festival's blue at the foot of the glazed ones.
fn wave() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (k, figure, ball) in [
        (2, Figure::Runner, Coat::Orange),
        (3, Figure::Swimmer, Coat::Sky),
        (4, Figure::Server, Coat::Yellow),
        (6, Figure::Dancer, Coat::Leaf),
    ] {
        let mut wall =
            vec![swell(WIDE - 0.10, 0.15, 0.065).part([0.0, FLOOR + 0.52, 0.0], id_quat())];
        wall.push(figure.drawn(
            [0.0, FLOOR + 1.02, -0.006],
            id_quat(),
            1.15,
            [Coat::Deep, ball],
        ));
        parts.extend(walled(k, wall));
    }
    for k in [0, 1, 5, 7] {
        let spans: &[[f32; 2]] = if k == 0 {
            &[[-1.60, -0.72], [0.72, 1.60]]
        } else {
            &[[-1.60, 1.60]]
        };
        let mut w = Draw::new();
        for &[a, b] in spans {
            for (i, coat) in BANDS.into_iter().enumerate() {
                w.block(
                    coat,
                    [b - a, 0.095, 0.050 - 0.004 * i as f32],
                    [(a + b) / 2.0, 0.40 - 0.095 * i as f32, 0.0],
                );
            }
        }
        parts.extend(walled(k, vec![w.part([0.0, FLOOR, 0.0], id_quat())]));
    }
    parts
}

/// The door: a frame of sky blue round one tall pane, and a bar to push.
fn door() -> Vec<Generator> {
    let wide = DOOR.wide - 0.06;
    let high = DOOR.head - 0.03;
    let hinge = [-wide / 2.0, FLOOR + 0.016, -OUT + THICK / 2.0 + 0.05];
    let at = |x: f32, y: f32, z: f32| plus(hinge, [x, y, z]);
    let mut w = Draw::new();
    for x in [0.065, wide - 0.065] {
        w.block(Coat::Sky, [0.13, high, 0.055], at(x, high / 2.0, 0.0));
    }
    w.block(
        Coat::Sky,
        [wide - 0.1, 0.16, 0.048],
        at(wide / 2.0, high - 0.08, 0.0),
    );
    for (i, coat) in BANDS.into_iter().enumerate() {
        w.block(
            coat,
            [wide - 0.1, 0.17, 0.046 - 0.004 * i as f32],
            at(wide / 2.0, 0.596 - 0.168 * i as f32, 0.0),
        );
    }
    for e in [-1.0, 1.0] {
        w.block(
            Coat::White,
            [0.035, 0.60, 0.035],
            at(wide - 0.15, 1.18, e * 0.075),
        );
        for y in [0.94, 1.42] {
            w.block(
                Coat::White,
                [0.028, 0.03, 0.07],
                at(wide - 0.15, y, e * 0.045),
            );
        }
    }
    let glass = pane(
        at(wide / 2.0, (0.67 + high - 0.15) / 2.0, 0.0),
        [wide - 0.22, high - 0.80],
        window_card([0.80, 0.83, 0.86], 1, 1, 0.05, 0.002),
    );
    let mut frame = Draw::new();
    for e in [-1.0, 1.0] {
        frame.block(
            Coat::White,
            [0.12, DOOR.head + 0.10, THICK + 0.10],
            [
                e * (DOOR.wide / 2.0 + 0.055),
                DOOR.head / 2.0 + 0.04,
                THICK / 2.0,
            ],
        );
    }
    frame.block(
        Coat::White,
        [DOOR.wide + 0.36, 0.13, THICK + 0.14],
        [0.0, DOOR.head + 0.06, THICK / 2.0],
    );
    vec![
        hung(
            hinge,
            high,
            1.0,
            Swing::Inward,
            Coat::Silver,
            vec![w.here(), glass],
        ),
        frame.part([0.0, FLOOR, -OUT], id_quat()),
    ]
}

/// The sign: a kicker with a ball on a round plate that stands on the eave.
fn sign() -> Vec<Generator> {
    let at = [0.0, FLOOR + 3.34, -4.70];
    let mut w = Draw::new();
    for (r, coat, z) in [(0.70, Coat::Deep, 0.0), (0.70, Coat::Deep, 0.05)] {
        w.sheet(coat, &arc([0.0; 2], r, [0.0, TAU * 31.0 / 32.0], 32), z);
    }
    w.annulus(Coat::White, [0.70, 0.075, 0.11], 28, 0.025);
    let mut parts = vec![w.part(at, id_quat())];
    parts.push(Figure::Kicker.drawn(
        plus(at, [0.0, -0.52, -0.004]),
        id_quat(),
        1.0,
        [Coat::White, Coat::Yellow],
    ));
    for e in [-1.0, 1.0] {
        parts.push(strut(
            [e * 0.34, FLOOR + 2.42, -4.86],
            plus(at, [e * 0.34, -0.55, 0.03]),
            0.026,
            6,
            Coat::White.into(),
        ));
        parts.push(strut(
            [e * 0.30, FLOOR + cloth_at(3.9), -3.9],
            plus(at, [e * 0.30, 0.10, 0.04]),
            0.020,
            6,
            Coat::White.into(),
        ));
    }
    parts
}

/// What stands about the house: a bench under either window, flowers, two
/// flags, the lamps by the door, a ball somebody left.
fn terrace(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = Vec::new();
    for k in [1, 7] {
        parts.extend(walled(
            k,
            carried(joinery.bench(2.0, 3), [0.0, FLOOR, -0.32], id_quat(), 1.0),
        ));
    }
    for e in [-1.0, 1.0] {
        parts.extend(tub([e * 1.42, FLOOR - 0.01, -4.62], 0.30, 4 + e as usize));
        parts.extend(banner(
            [e * 3.15, FLOOR - 0.05, -3.90],
            5.0,
            [0.58, 2.1],
            &[if e > 0.0 { Coat::Leaf } else { Coat::Orange }, Coat::White],
        ));
        let lamp = [e * 0.90, FLOOR + 2.02, -OUT - 0.17];
        let globe = boss([0.11; 3], [10, 16], lamp, glow(WARM, 1.8));
        parts.push(if e < 0.0 {
            lit(globe, Lamp::Bulb { over: 2.1 })
        } else {
            globe
        });
        parts.push(drum(
            0.07,
            0.05,
            12,
            plus(lamp, [0.0, 0.115, 0.0]),
            Coat::White,
        ));
        parts.push(strut(
            plus(lamp, [0.0, 0.125, 0.0]),
            plus(lamp, [0.0, 0.125, 0.20]),
            0.018,
            6,
            Coat::White.into(),
        ));
    }
    parts.extend(ball(
        [2.15, FLOOR + 0.145, -4.28],
        0.15,
        &[Coat::White, Coat::Leaf],
    ));
    parts
}

/// A cup on the origin, `high` to its rim.
fn cup(high: f32, coat: Coat) -> Draw {
    let mut w = Draw::new();
    let over = quat_x(PI);
    w.drum(
        Coat::Night,
        [0.19 * high, 0.14 * high],
        [0.0, 0.07 * high, 0.0],
        id_quat(),
        0.1,
    );
    w.drum(
        coat,
        [0.10 * high, 0.24 * high],
        [0.0, 0.25 * high, 0.0],
        id_quat(),
        0.55,
    );
    w.drum(
        coat,
        [0.16 * high, 0.16 * high],
        [0.0, 0.43 * high, 0.0],
        over,
        0.65,
    );
    w.drum(
        coat,
        [0.25 * high, 0.50 * high],
        [0.0, 0.75 * high, 0.0],
        over,
        0.36,
    );
    for e in [-1.0, 1.0] {
        let hand = [
            [e * 0.20 * high, 0.90 * high],
            [e * 0.36 * high, 0.88 * high],
            [e * 0.34 * high, 0.66 * high],
            [e * 0.17 * high, 0.56 * high],
        ];
        w.strap(coat, &hand, [0.045 * high; 2], 0.045 * high, 0.0);
    }
    w
}

/// The sofa about the mast, and over its back a shelf with the great cup and
/// the balls of three games.
fn heart() -> Vec<Generator> {
    let mut parts = vec![
        firm(drum(1.02, 0.30, 24, [0.0, 0.15, 0.0], Coat::Ash)),
        firm(thrown(
            &[
                (0.0, 0.28),
                (0.60, 0.28),
                (0.50, 0.90),
                (0.58, 0.93),
                (0.58, 0.98),
                (0.0, 0.98),
            ],
            24,
            [0.0; 3],
            Coat::Ash,
        )),
    ];
    for k in 0..8 {
        let turn = quat_y(FRAC_PI_4 * (k as f32 + 0.5));
        let at = |r: f32, y: f32| turned(turn, [0.0, y, -r]);
        let coat = BANDS[k % 4];
        parts.push(tipped(
            cushion(
                [0.315, 0.085, 0.235],
                [0.45, 0.35],
                [8, 20],
                at(0.82, 0.365),
                coat,
            ),
            turn,
        ));
        parts.push(tipped(
            cushion(
                [0.20, 0.20, 0.065],
                [0.5, 0.35],
                [8, 20],
                at(0.605, 0.66),
                coat,
            ),
            quat_mul(turn, quat_x(0.16)),
        ));
        parts.push(tipped(seat(at(0.84, 0.445), 1), turn));
    }
    let mut w = Draw::new();
    w.set(&cup(0.56, Coat::Gold), [0.0, 0.98, -0.34], id_quat());
    w.set(&cup(0.34, Coat::Silver), [0.26, 0.98, -0.25], quat_y(-0.8));
    parts.push(w.here());
    parts.extend(ball(
        [-0.34, 1.105, -0.04],
        0.125,
        &[Coat::Orange, Coat::Night],
    ));
    parts.extend(ball([0.05, 1.10, 0.33], 0.12, &[Coat::White, Coat::Sky]));
    parts.push(boss([0.065; 3], [8, 12], [0.33, 1.045, 0.12], Coat::Yellow));
    parts
}

/// The lamps: a hoop round the mast with eight globes, held by four cords.
fn crown() -> Vec<Generator> {
    let high = 3.02;
    let r = 1.05;
    let mut parts = vec![hoop([r, 0.028], [6, 32], [0.0, high, 0.0], Coat::White)];
    parts.push(drum(0.11, 0.07, 14, [0.0, 3.92, 0.0], Coat::Orange));
    for k in 0..8 {
        let [x, _, z] = round(FRAC_PI_4 * k as f32 + 0.2, r, 0.0);
        parts.push(drum(0.035, 0.07, 8, [x, high - 0.045, z], Coat::White));
        let globe = boss(
            [0.095; 3],
            [10, 14],
            [x, high - 0.16, z],
            glow([1.0, 0.74, 0.42], 1.7),
        );
        parts.push(if k == 0 {
            // One light stands for the eight, off the mast toward the door.
            lit_at(globe, Lamp::Bulb { over: 2.9 }, [0.45, high - 0.45, -0.85])
        } else {
            globe
        });
        if k % 2 == 0 {
            parts.push(strut(
                [x, high, z],
                [0.08 * x, 3.92, 0.08 * z],
                0.009,
                6,
                Coat::White.into(),
            ));
        }
    }
    parts
}

/// Table football, before the wall of cups.
fn kickers() -> Vec<Generator> {
    let (long, deep, top) = (1.36, 0.76, 0.90);
    let mut parts = vec![firm(slab(
        [long, 0.10, deep],
        [0.0, top - 0.20, 0.0],
        Coat::Deep,
    ))];
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            w.block(
                Coat::White,
                [0.09, top - 0.24, 0.09],
                [
                    e * (long / 2.0 - 0.07),
                    (top - 0.24) / 2.0,
                    f * (deep / 2.0 - 0.07),
                ],
            );
        }
        w.block(
            Coat::Deep,
            [long + 0.02, 0.24, 0.05],
            [0.0, top - 0.12, e * (deep / 2.0 - 0.02)],
        );
        w.block(
            Coat::Deep,
            [0.05, 0.236, deep - 0.06],
            [e * (long / 2.0 - 0.02), top - 0.12, 0.0],
        );
        w.block(
            Coat::White,
            [0.02, 0.006, 0.26],
            [e * 0.48, top - 0.146, 0.0],
        );
    }
    w.block(
        Coat::Turf,
        [long - 0.05, 0.02, deep - 0.06],
        [0.0, top - 0.158, 0.0],
    );
    w.block(
        Coat::White,
        [0.014, 0.008, deep - 0.08],
        [0.0, top - 0.145, 0.0],
    );
    let player = |coat: Coat| {
        let mut one = Draw::new();
        one.block(coat, [0.030, 0.085, 0.045], [0.0, -0.01, 0.0]);
        one.block(Coat::Ash, [0.026, 0.035, 0.028], [0.0, 0.050, 0.0]);
        one.block(Coat::White, [0.022, 0.05, 0.030], [0.0, -0.075, 0.0]);
        one
    };
    for (i, (x, men)) in [
        (-0.54, 1),
        (-0.36, 2),
        (-0.18, 3),
        (0.0, 4),
        (0.18, 3),
        (0.36, 2),
        (0.54, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let e = if i % 2 == 0 { 1.0 } else { -1.0 };
        let coat = if i % 2 == 0 { Coat::Orange } else { Coat::Sky };
        let y = top - 0.03;
        w.rod(
            Coat::Silver,
            [x, y, -e * (deep / 2.0 + 0.04)],
            [x, y, e * (deep / 2.0 + 0.20)],
            0.009,
            0.0,
        );
        w.rod(
            Coat::Rubber,
            [x, y, e * (deep / 2.0 + 0.10)],
            [x, y, e * (deep / 2.0 + 0.22)],
            0.018,
            0.0,
        );
        let mut line = Draw::new();
        for z in row(men, 0.60 / (men as f32 + 0.6)) {
            line.set(&player(coat), [0.0, 0.0, z], id_quat());
        }
        let lean = [0.3, -0.4, 0.0, 0.5, -0.25, 0.35, 0.0][i];
        w.set(&line, [x, y, 0.0], quat_z(lean));
    }
    w.drum(
        Coat::White,
        [0.017, 0.030],
        [0.09, top - 0.135, 0.11],
        id_quat(),
        0.2,
    );
    parts.push(w.here());
    parts
}

/// The wall of cups: a board of ash, three shelves, medals on their ribbons.
fn cups() -> Vec<Generator> {
    let z = THICK;
    let mut parts = vec![slab([2.70, 1.46, 0.03], [0.0, 1.62, z + 0.012], Coat::Ash)];
    let mut w = Draw::new();
    for (i, y) in [1.20, 1.66].into_iter().enumerate() {
        w.block(Coat::White, [2.56, 0.035, 0.20], [0.0, y, z + 0.115]);
        w.block(Coat::Lamp, [2.48, 0.014, 0.02], [0.0, y - 0.022, z + 0.19]);
        for (j, x) in row(6, 0.42).enumerate() {
            let high = [0.34, 0.24, 0.30, 0.34, 0.24, 0.30][(j + 2 * i) % 6];
            let coat = if (i + j) % 3 == 1 {
                Coat::Silver
            } else {
                Coat::Gold
            };
            w.set(
                &cup(high, coat),
                [x, y + 0.0175, z + 0.125],
                quat_y(0.25 * ((j * 3 + i) % 5) as f32 - 0.5),
            );
        }
    }
    // Medals in a row over them.
    for (j, x) in row(9, 0.28).enumerate() {
        let mut one = Draw::new();
        let coat = BANDS[j % 4];
        one.sheet(
            coat,
            &[[-0.045, 0.0], [-0.012, -0.15], [0.012, -0.15], [0.045, 0.0]],
            0.0,
        );
        one.coin(
            if j % 3 == 2 { Coat::Silver } else { Coat::Gold },
            [0.042, 0.014],
            [0.0, -0.18, 0.0],
        );
        w.set(&one, [x, 2.31, z + 0.038], quat_y(PI));
    }
    parts.push(w.here());
    parts
}

/// The lockers, one of them open with a shirt in it, bags on top, and a
/// bench before them.
fn lockers(joinery: &Joinery) -> Vec<Generator> {
    let (each, high, deep) = (0.46, 1.80, 0.42);
    let z = THICK + deep / 2.0;
    let front = THICK + deep;
    let mut parts = Vec::new();
    let mut w = Draw::new();
    let open = 3;
    for (i, x) in row(6, each).enumerate() {
        let coat = BANDS[i % 4];
        if i != open {
            parts.push(firm(slab(
                [each - 0.006, high, deep - 0.04],
                [x, high / 2.0, z - 0.02],
                Coat::White,
            )));
            w.block(
                coat,
                [each - 0.03, high - 0.14, 0.022],
                [x, high / 2.0 + 0.03, front - 0.034],
            );
            for k in 0..3 {
                w.block(
                    Coat::Night,
                    [0.20, 0.014, 0.012],
                    [x, 1.58 - 0.05 * k as f32, front - 0.025],
                );
            }
            w.block(
                Coat::Silver,
                [0.02, 0.13, 0.03],
                [x + 0.16, 1.04, front - 0.018],
            );
            continue;
        }
        for (size, at) in [
            ([0.03, high, deep - 0.05], [-0.212, high / 2.0, 0.0]),
            ([0.03, high, deep - 0.05], [0.212, high / 2.0, 0.0]),
            ([each - 0.05, 0.03, deep - 0.06], [0.0, high - 0.016, 0.0]),
            ([each - 0.05, 0.03, deep - 0.06], [0.0, 1.44, 0.0]),
            ([each - 0.05, 0.08, deep - 0.06], [0.0, 0.04, 0.0]),
        ] {
            w.block(Coat::White, size, plus([x, 0.0, z - 0.02], at));
        }
        w.block(
            Coat::Deep,
            [each - 0.066, high - 0.05, 0.02],
            [x, high / 2.0, THICK + 0.014],
        );
        // Its door stands open, and a shirt hangs within.
        let mut leaf = Draw::new();
        leaf.block(
            coat,
            [each - 0.03, high - 0.14, 0.022],
            [(each - 0.03) / 2.0, high / 2.0 + 0.03, 0.0],
        );
        w.set(&leaf, [x + 0.216, 0.0, front - 0.040], quat_y(-1.25));
        let mut shirt = Draw::new();
        shirt.sheet(
            Coat::White,
            &[
                [-0.10, 0.0],
                [0.10, 0.0],
                [0.19, -0.08],
                [0.16, -0.20],
                [0.11, -0.17],
                [0.12, -0.56],
                [-0.12, -0.56],
                [-0.11, -0.17],
                [-0.16, -0.20],
                [-0.19, -0.08],
            ],
            0.0,
        );
        shirt.block(Coat::Orange, [0.235, 0.05, 0.008], [0.0, -0.28, 0.0]);
        shirt.block(Coat::Orange, [0.24, 0.05, 0.009], [0.0, -0.40, 0.0]);
        w.set(&shirt, [x, 1.34, z + 0.02], id_quat());
        w.rod(
            Coat::Silver,
            [x - 0.20, 1.35, z + 0.02],
            [x + 0.20, 1.35, z + 0.02],
            0.010,
            0.0,
        );
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Orange,
                [0.085, 0.07, 0.24],
                [x + e * 0.07, 0.115, z + 0.02],
            );
            w.block(
                Coat::White,
                [0.089, 0.022, 0.25],
                [x + e * 0.07, 0.089, z + 0.02],
            );
        }
    }
    parts.push(w.here());
    // On top: a bag, a helmet's bowl, a rolled mat.
    parts.push(cushion(
        [0.31, 0.13, 0.15],
        [0.75, 0.9],
        [10, 18],
        [-0.82, high + 0.115, z - 0.02],
        Coat::Deep,
    ));
    parts.push(tipped(
        drum(0.095, 0.62, 14, [0.66, high + 0.088, z - 0.02], Coat::Leaf),
        quat_z(FRAC_PI_2),
    ));
    parts.extend(ball(
        [0.06, high + 0.12, z - 0.02],
        0.125,
        &[Coat::White, Coat::Orange],
    ));
    parts.extend(carried(
        joinery.bench(2.1, 3),
        [0.0, 0.0, 1.34],
        quat_y(PI),
        1.0,
    ));
    parts
}

/// The target for darts between its doors, a slate with the tally, and the
/// line one throws from.
fn darts() -> Vec<Generator> {
    let eye = [0.20, 1.70, THICK + 0.05];
    let mut w = Draw::new();
    w.block(
        Coat::Pine,
        [0.72, 0.72, 0.05],
        [eye[0], eye[1], THICK + 0.022],
    );
    for e in [-1.0, 1.0] {
        let mut leaf = Draw::new();
        leaf.block(Coat::Ash, [0.36, 0.72, 0.03], [e * 0.18, 0.0, 0.0]);
        w.set(
            &leaf,
            [eye[0] + e * 0.37, eye[1], THICK + 0.05],
            quat_y(-e * 0.35),
        );
    }
    // Rings, and the twenty fields in two coats.
    let mut face = Draw::new();
    face.coin(Coat::Night, [0.30, 0.04], [0.0, 0.0, -0.01]);
    for (coat, skip) in [(Coat::Chalk, 0), (Coat::Rubber, 1)] {
        let mut field = Draw::new();
        let half = PI / 20.0;
        field.sheet(
            coat,
            &[
                [0.0, 0.0],
                [0.235 * half.sin(), 0.235 * half.cos()],
                [-0.235 * half.sin(), 0.235 * half.cos()],
            ],
            -0.034,
        );
        let mut ring = Draw::new();
        ring.dialled(&field, 10);
        face.set(&ring, [0.0; 3], quat_z(PI / 10.0 * skip as f32));
    }
    face.annulus(Coat::Orange, [0.225, 0.018, 0.010], 20, -0.036);
    face.annulus(Coat::Leaf, [0.135, 0.018, 0.010], 20, -0.036);
    face.coin(Coat::Leaf, [0.030, 0.012], [0.0, 0.0, -0.036]);
    face.coin(Coat::Orange, [0.014, 0.018], [0.0, 0.0, -0.038]);
    for (x, y, coat) in [
        (0.03, 0.05, Coat::Yellow),
        (-0.09, 0.02, Coat::Sky),
        (0.05, -0.13, Coat::Yellow),
    ] {
        face.rod(
            Coat::Silver,
            [x, y, -0.03],
            [x + 0.01, y + 0.015, -0.11],
            0.005,
            0.0,
        );
        face.block(coat, [0.034, 0.034, 0.05], [x + 0.014, y + 0.022, -0.13]);
    }
    w.set(&face, eye, quat_y(PI));
    // The slate: five strokes, five strokes, three.
    let slate = [-0.98, 1.62, THICK + 0.02];
    w.block(Coat::Ash, [0.62, 0.80, 0.03], slate);
    w.block(Coat::Night, [0.54, 0.72, 0.034], slate);
    for (r, y) in [0.20, 0.0, -0.20].into_iter().enumerate() {
        for (g, x) in [-0.13, 0.13].into_iter().enumerate() {
            let strokes = [[5, 2], [5, 5], [3, 0]][r][g];
            for s in 0..strokes {
                let dx = -0.06 + 0.032 * s as f32;
                let size = [0.010, 0.11, 0.006];
                if s == 4 {
                    w.block_turned(
                        Coat::Chalk,
                        [0.010, 0.19, 0.008],
                        plus(slate, [x - 0.012, y, 0.018]),
                        quat_z(1.05),
                    );
                } else {
                    w.block(Coat::Chalk, size, plus(slate, [x + dx, y, 0.018]));
                }
            }
        }
    }
    w.block(
        Coat::Orange,
        [0.80, 0.006, 0.06],
        [eye[0], 0.014, THICK + 2.20],
    );
    vec![w.here()]
}

/// A small round table on one foot with what two people left on it.
fn cafe(joinery: &Joinery, coat: Coat) -> Vec<Generator> {
    let mut parts = vec![firm(thrown(
        &[
            (0.0, 0.0),
            (0.25, 0.0),
            (0.24, 0.03),
            (0.05, 0.07),
            (0.045, 0.66),
            (0.18, 0.70),
            (0.40, 0.71),
            (0.40, 0.74),
            (0.0, 0.74),
        ],
        22,
        [0.0; 3],
        Coat::White,
    ))];
    parts.push(drum(0.365, 0.012, 22, [0.0, 0.742, 0.0], coat));
    let mut w = Draw::new();
    for (e, full) in [(-1.0, Coat::Orange), (1.0, Coat::Leaf)] {
        w.set(&glassful(full), [e * 0.20, 0.748, e * 0.08], id_quat());
    }
    w.drum(
        Coat::White,
        [0.10, 0.02],
        [0.02, 0.758, -0.17],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Ash,
        [0.065, 0.045],
        [0.02, 0.788, -0.17],
        id_quat(),
        0.35,
    );
    parts.push(w.here());
    for (x, turn) in [(-0.72, -FRAC_PI_2), (0.72, FRAC_PI_2)] {
        parts.extend(carried(joinery.chair(), [x, 0.0, 0.0], quat_y(turn), 1.0));
    }
    parts
}

/// A glass with something bright in it, and a straw.
fn glassful(full: Coat) -> Draw {
    let mut w = Draw::new();
    w.drum(full, [0.032, 0.10], [0.0, 0.05, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::White,
        [0.036, 0.012],
        [0.0, 0.104, 0.0],
        id_quat(),
        0.0,
    );
    w.rod(
        Coat::Deep,
        [0.0, 0.06, 0.0],
        [0.025, 0.17, 0.01],
        0.004,
        0.0,
    );
    w
}

/// A stool of the bar on `foot`: a white stem, a round seat.
fn stool([x, z]: [f32; 2], coat: Coat) -> Vec<Generator> {
    const HIGH: f32 = 0.72;
    let mut w = Draw::new();
    w.drum(Coat::White, [0.19, 0.03], [x, 0.015, z], id_quat(), 0.1);
    w.drum(
        Coat::White,
        [0.032, HIGH - 0.06],
        [x, HIGH / 2.0, z],
        id_quat(),
        0.0,
    );
    let mut rest = Draw::new();
    rest.annulus(Coat::Silver, [0.15, 0.022, 0.022], 12, 0.0);
    for turn in [0.0, FRAC_PI_2] {
        rest.block_turned(Coat::Silver, [0.30, 0.018, 0.016], [0.0; 3], quat_z(turn));
    }
    w.set(&rest, [x, 0.27, z], quat_x(FRAC_PI_2));
    vec![
        w.here(),
        firm(drum(0.185, 0.08, 16, [x, HIGH - 0.04, z], coat)),
        seat_toward([x, HIGH, z], PI),
    ]
}

/// The bar along the back wall: a counter with the Wave along it, a tap, a
/// bowl of oranges, and behind it a cold case and the shelf of bottles.
fn bar() -> Vec<Generator> {
    let (wide, z) = (2.90, 2.42);
    let wall = OUT - THICK;
    let mut parts = vec![
        firm(slab([wide, 0.98, 0.42], [0.0, 0.49, z + 0.03], Coat::White)),
        firm(slab([wide + 0.14, 0.06, 0.58], [0.0, 1.01, z], Coat::Ash)),
        firm(slab(
            [2.70, 0.86, 0.26],
            [0.0, 0.43, wall - 0.13],
            Coat::White,
        )),
        slab([2.74, 0.05, 0.30], [0.0, 0.885, wall - 0.15], Coat::Ash),
    ];
    parts.push(swell(wide - 0.04, 0.13, 0.05).part([0.0, 0.50, z - 0.18], id_quat()));
    for (i, x) in row(4, 0.74).enumerate() {
        parts.extend(stool([x, z - 0.60], BANDS[(i + 1) % 4]));
    }
    let mut w = Draw::new();
    w.block(
        Coat::Night,
        [wide - 0.02, 0.08, 0.40],
        [0.0, 0.04, z + 0.03],
    );
    let on = |x: f32, dz: f32| [x, 1.04, z + dz];
    // The tap: a white arch with three handles.
    w.block(
        Coat::White,
        [0.44, 0.06, 0.12],
        plus(on(-0.62, 0.05), [0.0, 0.33, 0.0]),
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::White,
            [0.05, 0.33, 0.09],
            plus(on(-0.62 + 0.18 * e, 0.05), [0.0, 0.165, 0.0]),
        );
    }
    for (x, coat) in row(3, 0.13).zip([Coat::Orange, Coat::Yellow, Coat::Leaf]) {
        w.rod(
            Coat::Silver,
            plus(on(-0.62 + x, 0.10), [0.0, 0.33, 0.0]),
            plus(on(-0.62 + x, 0.13), [0.0, 0.23, 0.0]),
            0.012,
            0.0,
        );
        w.drum(
            coat,
            [0.022, 0.13],
            plus(on(-0.62 + x, 0.05), [0.0, 0.42, 0.0]),
            quat_x(PI),
            0.3,
        );
    }
    for (x, dz, coat) in [
        (0.02, -0.10, Coat::Orange),
        (0.16, -0.02, Coat::Yellow),
        (-1.12, -0.12, Coat::Leaf),
    ] {
        w.set(&glassful(coat), on(x, dz), id_quat());
    }
    // Oranges in a bowl.
    w.drum(
        Coat::Sky,
        [0.17, 0.10],
        plus(on(0.86, 0.02), [0.0, 0.05, 0.0]),
        quat_x(PI),
        0.4,
    );
    for (i, (x, dz)) in [(-0.07, -0.04), (0.07, -0.03), (0.0, 0.07)]
        .into_iter()
        .enumerate()
    {
        w.drum(
            Coat::Orange,
            [0.060, 0.10],
            plus(on(0.86 + x, 0.02 + dz), [0.0, 0.11, 0.0]),
            quat_y(i as f32),
            0.3,
        );
    }
    w.drum(
        Coat::Orange,
        [0.058, 0.10],
        plus(on(0.86, 0.02), [0.0, 0.19, 0.0]),
        id_quat(),
        0.3,
    );
    // Behind: two shelves of bottles over a board of the festival's blue.
    w.block(Coat::Deep, [2.70, 1.20, 0.03], [0.0, 1.52, wall - 0.012]);
    for (i, y) in [1.30, 1.74].into_iter().enumerate() {
        w.block(Coat::White, [2.58, 0.035, 0.18], [0.0, y, wall - 0.10]);
        w.block(
            Coat::Lamp,
            [2.50, 0.014, 0.02],
            [0.0, y - 0.022, wall - 0.17],
        );
        for (j, x) in row(13, 0.19).enumerate() {
            if (j * 5 + i * 3) % 7 == 0 {
                continue;
            }
            let coat = [
                Coat::Orange,
                Coat::Leaf,
                Coat::Yellow,
                Coat::Sky,
                Coat::White,
            ][(j * 3 + i * 2) % 5];
            let mut one = Draw::new();
            one.drum(coat, [0.036, 0.20], [0.0, 0.10, 0.0], id_quat(), 0.0);
            one.drum(coat, [0.030, 0.07], [0.0, 0.235, 0.0], id_quat(), 0.6);
            w.set(&one, [x, y + 0.0175, wall - 0.11], id_quat());
        }
    }
    // What stands on the low board: a toaster of pies, plates, a jug.
    let low = |x: f32| [x, 0.91, wall - 0.15];
    w.block(
        Coat::Silver,
        [0.40, 0.24, 0.22],
        plus(low(-0.95), [0.0, 0.12, 0.0]),
    );
    w.block(
        Coat::Lamp,
        [0.32, 0.15, 0.02],
        plus(low(-0.95), [0.0, 0.12, -0.108]),
    );
    for (k, y) in [0.0, 0.016, 0.032, 0.048].into_iter().enumerate() {
        w.drum(
            [Coat::White, Coat::Sky][k % 2],
            [0.11, 0.014],
            plus(low(-0.35), [0.0, y + 0.008, 0.0]),
            id_quat(),
            0.0,
        );
    }
    w.drum(
        Coat::Orange,
        [0.075, 0.20],
        plus(low(0.20), [0.0, 0.10, 0.0]),
        id_quat(),
        0.25,
    );
    w.set(&cup(0.26, Coat::Gold), low(0.95), quat_y(0.3));
    parts.push(w.here());
    // Two lamps over the counter, one of them real.
    for (x, real) in [(-0.75, false), (0.75, true)] {
        let y = 2.05;
        let globe = boss([0.085; 3], [10, 14], [x, y, z - 0.05], glow(WARM, 1.8));
        parts.push(if real {
            lit(globe, Lamp::Bulb { over: 2.0 })
        } else {
            globe
        });
        parts.push(cut_round(
            &[
                (0.20, 0.0),
                (0.205, 0.012),
                (0.15, 0.10),
                (0.05, 0.16),
                (0.0, 0.17),
            ],
            18,
            [x, y + 0.01, z - 0.05],
            Coat::Orange,
        ));
        let up = cloth_at(x.hypot(z - 0.05)) + 0.02;
        parts.push(drum(
            0.009,
            up - y - 0.15,
            6,
            [x, (up + y + 0.15) / 2.0, z - 0.05],
            Coat::White,
        ));
    }
    parts
}

fn seat_toward(at: [f32; 3], turn: f32) -> Generator {
    tipped(seat(at, 1), quat_y(turn))
}

/// The floor's lines, as of a court that was here before the tent.
fn lines() -> Generator {
    let mut w = Draw::new();
    let mut ring = Draw::new();
    ring.annulus(Coat::White, [1.95, 0.05, 0.006], 32, 0.0);
    w.set(&ring, [0.0, 0.006, 0.0], quat_x(-FRAC_PI_2));
    for (turn, coat) in [(0.0, Coat::Sky), (FRAC_PI_2, Coat::Orange)] {
        let mut one = Draw::new();
        for e in [-1.0, 1.0] {
            one.block(coat, [0.05, 0.006, 1.66], [0.0, 0.005, e * 2.83]);
        }
        w.set(&one, [0.0; 3], quat_y(FRAC_PI_4 + turn));
    }
    w.here()
}

fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let mut parts = heart();
    parts.extend(crown());
    parts.extend(bar());
    parts.push(lines());
    let at = |k: usize, z: f32, turn: f32, parts: Vec<Generator>| {
        walled(k, carried(parts, [0.0, 0.0, z], quat_y(turn), 1.0))
    };
    parts.extend(at(1, 1.20, 0.0, cafe(joinery, Coat::Sky)));
    parts.extend(at(7, 1.20, 0.0, cafe(joinery, Coat::Yellow)));
    parts.extend(at(2, 1.42, 0.0, kickers()));
    parts.extend(at(2, 0.0, 0.0, cups()));
    parts.extend(at(6, 0.0, 0.0, lockers(joinery)));
    parts.extend(at(3, 0.0, 0.0, darts()));
    parts.extend(at(5, 0.62, PI, joinery.bench(2.2, 3)));
    // Wainscot of ash along the closed walls.
    for k in 0..8 {
        if k == 0 {
            continue;
        }
        let high = if [1, 5, 7].contains(&k) { 0.50 } else { 0.96 };
        parts.extend(walled(
            k,
            vec![slab(
                [3.20, high, 0.024],
                [0.0, high / 2.0, THICK + 0.008],
                Coat::Ash,
            )],
        ));
    }
    burning(parts)
}

fn build_tree() -> Generator {
    let sole = firm(drum(
        SOLE,
        FLOOR + 0.05,
        40,
        [0.0, (FLOOR - 0.05) / 2.0, 0.0],
        Coat::Paving,
    ));
    let joinery = Joinery {
        board: Coat::Ash.into(),
        leg: Coat::White.into(),
        pad: Some(Coat::Orange.into()),
    };
    let mut parts = vec![
        footing_disc(SOLE - 0.05, CLEARANCE),
        firm(tipped(
            drum(4.18, 0.02, 8, [0.0, FLOOR + 0.002, 0.0], Coat::Ash),
            quat_y(FRAC_PI_8),
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 1.9, Coat::Paving),
        [0.0, 0.0, -SOLE + 0.04],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(wave());
    parts.extend(door());
    parts.extend(roof());
    parts.extend(sign());
    parts.extend(terrace(&joinery));
    parts.extend(carried(
        furniture(&joinery),
        [0.0, FLOOR + 0.012, 0.0],
        id_quat(),
        1.0,
    ));
    parts.push(keeper(
        [0.0, FLOOR, 3.15],
        1.0,
        ThemeArchetype::SportsRec,
        0xC1B,
    ));
    nest(sole, bind_tight(massed(parts)))
}
