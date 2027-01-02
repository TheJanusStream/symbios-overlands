//! Whale Noodle Bar - a Cyberpunk secondary building one walks into (#2174).
//! One storey of petrol enamel under a striped awning, a yellow container on
//! its roof with a swept one of its own, and a bowl in neon that steams.
//! Within, bowls ride a belt along the counter from one red gate to another,
//! and a whale of light swims to and fro over who eats.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::items::indoors::{
    Joinery, OVER, Opening, Wall, burning, keeper, massed, pane, row, slid, stoop,
};
use crate::items::util::{
    boss, carried, cut_round, drum, firm, footing, id_quat, nest, plus, quat_x, quat_y, quat_z,
    seat, slab, thrown, tipped, turns, window_card,
};
use crate::making::light::{Lamp, lit, lit_at};
use crate::making::wrought::{P, Wrought, arc};
use crate::making::{Emitter, bind_tight};
use crate::pds::{
    EmitterShape, Fp, Fp3, Generator, ParticleBlendMode, Slide, SlideTerm, SovereignPuffConfig,
    SovereignTextureConfig,
};
use crate::seeded::ThemeArchetype;
use crate::{CatalogueEntry, Footprint, StructureRole};

use super::coats::{Coat, IRON, MINT, PETROL, panels, ribbed, tiles};
use super::market::{awning, cat, clump, cooler, duct, eaves, long_lantern, pagoda, shrine, tank};
use super::tubes::{BOWL, KOI, Sketch, whale};

type Draw = Wrought<Coat>;

pub struct NoodleBar;

impl CatalogueEntry for NoodleBar {
    fn slug(&self) -> &'static str {
        "noodle_bar"
    }
    fn name(&self) -> &'static str {
        "Whale Noodle Bar"
    }
    fn description(&self) -> &'static str {
        "Walk in out of the rain: bowls ride a belt along the counter, and a whale of light swims over who eats."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Secondary
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Cyberpunk]
    }
    fn prosperity_band(&self) -> crate::seeded::ProsperityBand {
        super::CYBER_BAND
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

const CLEARANCE: f32 = 6.5;
/// The floor over the ground. Heights are over the floor from here on.
const FLOOR: f32 = 0.34;
/// Half the house over its walls, how thick they are, and how high the
/// ceiling is; what stands on the roof stands on `DECK`.
const HALF: [f32; 2] = [4.25, 3.35];
const THICK: f32 = 0.22;
const CEILING: f32 = 3.20;
const DECK: f32 = 3.38;

/// The holes of the front, the right wall's window, and the moon in the left
/// one: a round window in a square hole.
const SHOP: Opening = Opening::window(-1.35, 4.60, [0.85, 2.45]);
const DOOR: Opening = Opening::door(2.55, 1.46, 2.30);
const SIDE: Opening = Opening::window(-1.10, 1.70, [1.10, 2.40]);
const MOON: Opening = Opening::window(2.40, 1.12, [1.46, 2.58]);

/// The belt: its middle, half of it that one sees, how long a gate hides it,
/// how far apart the bowls ride, and how high.
const BELT: [f32; 2] = [-0.55, 1.10];
const SEEN: f32 = 2.17;
const GATE: f32 = 0.72;
const APART: f32 = 0.46;
const COUNTER: f32 = 1.04;

const WARM: [f32; 3] = super::coats::WARM;

/// A rising breath of steam about `at`, `wide` at its foot.
fn steam(at: [f32; 3], wide: f32, high: f32, seed: u64) -> Generator {
    Emitter {
        shape: EmitterShape::Box {
            half_extents: Fp3([wide, 0.03, 0.10]),
        },
        rate: 7.0,
        burst: 0,
        max: 28,
        life: (1.4, 2.6),
        speed: (0.10, 0.25),
        gravity: -0.03,
        accel: [0.0, 0.10 * high, 0.0],
        drag: 0.5,
        size: (0.16, 0.55 * high),
        start_color: [0.92, 0.90, 0.88, 0.22],
        end_color: [0.95, 0.93, 0.92, 0.0],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::Puff(SovereignPuffConfig {
            seed: seed as u32,
            color_base: Fp3([0.92, 0.91, 0.90]),
            color_shadow: Fp3([0.66, 0.64, 0.66]),
            ..Default::default()
        }),
    }
    .at(at, seed)
}

/// What the rain leaves running off the awning's edge.
fn drips(at: [f32; 3], wide: f32) -> Generator {
    Emitter {
        shape: EmitterShape::Box {
            half_extents: Fp3([wide, 0.01, 0.01]),
        },
        rate: 34.0,
        burst: 0,
        max: 30,
        life: (0.62, 0.70),
        speed: (0.0, 0.02),
        gravity: 1.0,
        accel: [0.0; 3],
        drag: 0.0,
        size: (0.030, 0.022),
        start_color: [0.70, 0.84, 0.95, 0.75],
        end_color: [0.80, 0.92, 1.0, 0.6],
        blend: ParticleBlendMode::Alpha,
        sprite: SovereignTextureConfig::None,
    }
    .at(at, 0xD21)
}

/// The walls and what frames their holes.
fn walls() -> Vec<Generator> {
    let [x, z] = HALF;
    let foot = FLOOR - 0.03;
    let wall = |wide: f32, openings: &[Opening]| {
        Wall {
            wide,
            tall: DECK + 0.03,
            thick: THICK,
            openings,
        }
        .of(panels(PETROL), Coat::Rose)
    };
    let mut front = wall(2.0 * x - 0.012, &[SHOP, DOOR]);
    front.extend(shop_front());
    let mut parts = carried(front, [0.0, foot, -z], id_quat(), 1.0);
    parts.extend(carried(
        wall(2.0 * x - 0.012, &[]),
        [0.0, foot, z],
        quat_y(PI),
        1.0,
    ));
    // The ends stand a little within the sides, whose panels close the corner.
    let deep = 2.0 * (z - THICK) + 0.05;
    let mut right = wall(deep, &[SIDE]);
    right.extend(framed(&SIDE, 3));
    parts.extend(carried(right, [x, foot, 0.0], quat_y(-FRAC_PI_2), 1.0));
    let mut left = wall(deep, &[MOON]);
    left.extend(moon());
    parts.extend(carried(left, [-x, foot, 0.0], quat_y(FRAC_PI_2), 1.0));
    // Red posts at the corners, a red band round under the roof's edge, and
    // one at the foot.
    let mut trim = Draw::new();
    for (e, f) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        trim.block(
            Coat::Red,
            [0.20, DECK + 0.10, 0.20],
            [e * (x - 0.05), DECK / 2.0, f * (z - 0.05)],
        );
    }
    for f in [-1.0, 1.0] {
        trim.block(
            Coat::Red,
            [2.0 * x + 0.22, 0.20, 0.14],
            [0.0, DECK + 0.13, f * (z + 0.02)],
        );
        trim.block(
            Coat::Red,
            [0.14, 0.19, 2.0 * z],
            [f * (x + 0.02), DECK + 0.13, 0.0],
        );
        trim.block(
            Coat::Iron,
            [0.06, 0.24, 2.0 * z - 0.1],
            [f * (x + 0.005), 0.14, 0.0],
        );
    }
    trim.block(
        Coat::Iron,
        [2.0 * x - 0.1, 0.24, 0.06],
        [0.0, 0.14, z + 0.005],
    );
    parts.push(trim.part([0.0, FLOOR, 0.0], id_quat()));
    parts
}

/// A window in a frame of iron, `across` panes wide, with a small hood.
fn framed(hole: &Opening, across: u32) -> Vec<Generator> {
    let [wide, tall] = hole.size();
    let [hx, hy, _] = hole.middle();
    let mut w = Draw::new();
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Iron,
            [0.07, tall + 0.05, THICK + 0.07],
            [hx + e * (wide / 2.0 - 0.02), hy, THICK / 2.0],
        );
        w.block(
            Coat::Iron,
            [wide + 0.05, 0.07, THICK + 0.09],
            [hx, hy + e * (tall / 2.0 - 0.02), THICK / 2.0],
        );
    }
    w.block_turned(
        Coat::Red,
        [wide + 0.3, 0.04, 0.42],
        [hx, hole.head + 0.14, -0.17],
        quat_x(-0.35),
    );
    vec![
        w.here(),
        pane(
            [hx, hy, 0.10],
            [wide - 0.10, tall - 0.10],
            window_card(IRON, across, 2, 0.10, 0.03),
        ),
    ]
}

/// The round window: a wheel of red lattice in a ring, the square's corners
/// closed.
fn moon() -> Vec<Generator> {
    let r = MOON.wide / 2.0;
    let corner: Vec<P> = {
        let mut line = vec![[r + 0.01, 0.0], [r + 0.01, r + 0.01], [0.0, r + 0.01]];
        let mut round = arc([0.0; 2], r - 0.05, [0.0, FRAC_PI_2], 7);
        round.reverse();
        line.extend(round);
        line
    };
    let mut w = Draw::new();
    for (z, coat) in [(0.03, Coat::Enamel), (THICK - 0.03, Coat::Rose)] {
        let mut one = Draw::new();
        one.sheet(coat, &corner, z);
        w.dialled(&one, 4);
    }
    w.annulus(Coat::Red, [r - 0.05, 0.09, THICK + 0.08], 20, THICK / 2.0);
    for e in [-1.0, 1.0] {
        for off in [0.13, 0.30] {
            let long = 2.0 * ((r - 0.05_f32).powi(2) - off * off).sqrt();
            w.block(Coat::Red, [0.030, long, 0.040], [e * off, 0.0, 0.10]);
            w.block(Coat::Red, [long, 0.030, 0.034], [0.0, e * off, 0.10]);
        }
    }
    vec![w.part(MOON.middle(), id_quat())]
}

/// The great window with its board, and the door in two leaves.
fn shop_front() -> Vec<Generator> {
    let [wide, tall] = SHOP.size();
    let [sx, sy, _] = SHOP.middle();
    let mut w = Draw::new();
    for bx in row(4, (wide - 0.05) / 3.0) {
        w.block(
            Coat::Iron,
            [0.08, tall + 0.05, THICK + 0.06],
            [sx + bx, sy, THICK / 2.0],
        );
    }
    w.block(
        Coat::Iron,
        [wide + 0.1, 0.08, THICK + 0.08],
        [sx, SHOP.head - 0.01, THICK / 2.0],
    );
    // A board to eat from stands through the window.
    w.block(
        Coat::Wood,
        [wide + 0.12, 0.06, 0.72],
        [sx, SHOP.sill + 0.02, -0.10],
    );
    for bx in row(3, 1.9) {
        w.block_turned(
            Coat::Iron,
            [0.05, 0.05, 0.42],
            [sx + bx, SHOP.sill - 0.16, -0.17],
            quat_x(0.75),
        );
    }
    // Red panels under it.
    for bx in row(4, 1.14) {
        w.block(Coat::Red, [1.02, 0.56, 0.05], [sx + bx, 0.42, -0.01]);
    }
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Red,
            [0.14, DOOR.head + 0.08, THICK + 0.10],
            [
                DOOR.x + e * (DOOR.wide / 2.0 + 0.03),
                DOOR.head / 2.0,
                THICK / 2.0,
            ],
        );
    }
    w.block(
        Coat::Red,
        [DOOR.wide + 0.40, 0.16, THICK + 0.14],
        [DOOR.x, DOOR.head + 0.074, THICK / 2.0],
    );
    let mut parts = vec![w.here()];
    let each = (wide - 0.05) / 3.0;
    for bx in row(3, each) {
        parts.push(pane(
            [sx + bx, sy + 0.02, 0.10],
            [each - 0.06, tall - 0.06],
            window_card(IRON, 1, 1, 0.08, 0.012),
        ));
    }
    parts
}

/// Two leaves of green enamel and glass that part for who comes, and the
/// ring of light they carry with them, half on either.
fn door() -> Vec<Generator> {
    let wide = DOOR.wide / 2.0 + 0.03;
    let high = DOOR.head + 0.05;
    let z = -HALF[1] + THICK + 0.055;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let at = |x: f32, y: f32, dz: f32| [DOOR.x + e * x, FLOOR + 0.016 + y, z + dz];
        let mut w = Draw::new();
        for x in [0.045, wide - 0.045] {
            w.block(
                Coat::Enamel,
                [0.08, high - 0.006, 0.045],
                at(x, high / 2.0 + 0.003, 0.0),
            );
        }
        w.block(
            Coat::Enamel,
            [wide - 0.1, 0.12, 0.040],
            at(wide / 2.0, high - 0.06, 0.0),
        );
        w.block(
            Coat::Enamel,
            [wide - 0.1, 0.44, 0.030],
            at(wide / 2.0, 0.46, 0.0),
        );
        for dz in [-0.035, 0.035] {
            w.block(Coat::Chrome, [0.028, 0.50, 0.028], at(0.10, 1.12, dz));
        }
        let mut ring = Sketch::default();
        let bow: Vec<[f32; 3]> = (0..=8)
            .map(|i| {
                let turn = -FRAC_PI_2 + PI * i as f32 / 8.0;
                at(0.03 + 0.42 * turn.cos(), 1.46 + 0.42 * turn.sin(), -0.035)
            })
            .collect();
        ring.line(Coat::Magenta, &bow, 0.014);
        parts.push(slid(
            slab(
                [wide - 0.1, 0.25, 0.036],
                at(wide / 2.0, 0.125, 0.0),
                Coat::Enamel,
            ),
            e * (wide - 0.03),
            vec![
                w.here(),
                ring.at([0.0; 3]),
                pane(
                    at(wide / 2.0, (high + 0.56) / 2.0, 0.0),
                    [wide - 0.12, high - 0.80],
                    window_card(PETROL, 1, 1, 0.08, 0.012),
                ),
            ],
        ));
    }
    // The rail they hang on, over the door within.
    parts.push(slab(
        [2.95, 0.12, 0.13],
        [DOOR.x - 0.02, FLOOR + high + 0.075, z],
        Coat::Zinc,
    ));
    parts
}

/// The ceiling and the deck of the roof, and what somebody keeps up there: a
/// container to live in under a swept roof, its plants, the tank.
fn roof() -> Vec<Generator> {
    let [x, z] = HALF;
    let deck = FLOOR + DECK;
    let mut parts = vec![
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.10, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR + CEILING + 0.05, 0.0],
            Coat::Cream,
        )),
        firm(slab(
            [2.0 * x - 0.05, 0.10, 2.0 * z - 0.05],
            [0.0, deck + 0.02, 0.0],
            Coat::Gravel,
        )),
    ];
    let mut beams = Draw::new();
    for bx in row(4, 2.35) {
        beams.block(
            Coat::Red,
            [0.15, 0.17, 2.0 * (z - THICK) + 0.06],
            [bx, CEILING - 0.07, 0.0],
        );
    }
    parts.push(beams.part([0.0, FLOOR, 0.0], id_quat()));

    // The container.
    let size = [5.0, 2.30, 2.80];
    let at = [-1.45, deck + 0.05 + size[1] / 2.0, 1.05];
    let mustard = ribbed([0.74, 0.43, 0.055], 0.22);
    parts.push(firm(slab(size, at, mustard)));
    let mut w = Draw::new();
    let [hw, hh, hd] = size.map(|side| side / 2.0);
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            w.block(
                Coat::Iron,
                [0.13, size[1] + 0.06, 0.13],
                [e * hw, 0.0, f * hd],
            );
            w.block(Coat::Iron, [size[0], 0.11, 0.115], [0.0, e * hh, f * hd]);
            w.block(Coat::Iron, [0.115, 0.10, size[2]], [e * hw, f * hh, 0.0]);
        }
    }
    // Its windows, lit from dusk, a door, and a bench of green before them.
    for (wx, wide) in [(-1.35, 1.2), (0.45, 1.2)] {
        w.block(Coat::Room, [wide, 0.90, 0.03], [wx, 0.12, -hd - 0.01]);
        for e in [-1.0, 1.0] {
            w.block(
                Coat::Red,
                [0.07, 1.04, 0.09],
                [wx + e * wide / 2.0, 0.12, -hd - 0.03],
            );
            w.block(
                Coat::Red,
                [wide + 0.06, 0.07, 0.10],
                [wx, 0.12 + e * 0.48, -hd - 0.03],
            );
        }
        w.block(Coat::Red, [0.035, 0.92, 0.05], [wx, 0.12, -hd - 0.03]);
        w.block(Coat::Red, [wide, 0.035, 0.045], [wx, 0.20, -hd - 0.03]);
        w.block(
            Coat::Wood,
            [wide + 0.1, 0.20, 0.24],
            [wx, -0.50, -hd - 0.14],
        );
    }
    w.block(Coat::Mint, [0.78, 1.86, 0.06], [1.86, -0.17, -hd - 0.01]);
    w.block(Coat::Iron, [0.90, 0.07, 0.10], [1.86, 0.80, -hd - 0.02]);
    // At the back, the same once more, blind.
    w.block(Coat::Enamel, [1.5, 0.95, 0.05], [0.8, 0.10, hd + 0.01]);
    w.block(Coat::Iron, [1.6, 0.06, 0.09], [0.8, 0.10, hd + 0.02]);
    parts.push(w.part(at, id_quat()));
    for (i, px) in [-1.75, -1.35, -0.95, 0.05, 0.45, 0.85]
        .into_iter()
        .enumerate()
    {
        parts.push(clump(
            plus(at, [px, -0.36, -hd - 0.16]),
            0.17 + 0.02 * (i % 3) as f32,
            if i % 3 == 1 {
                Coat::Blossom
            } else {
                Coat::Frond
            },
        ));
    }
    parts.extend(pagoda(
        plus(at, [0.0, hh + 0.10, 0.0]),
        [5.7, 1.05, 3.5],
        5,
        Coat::Enamel,
        Coat::Iron,
    ));
    parts.extend(tank(
        [2.95, deck + 0.06, 1.85],
        0.72,
        1.15,
        0.75,
        Coat::Cream,
    ));
    parts
}

/// The sign: a bowl in tubes on a rack at the roof's edge, and its steam.
fn sign() -> Vec<Generator> {
    let at = [2.35, FLOOR + DECK + 1.42, -2.75];
    let size = 2.15;
    let mut w = Sketch::default();
    w.picture(
        &BOWL,
        at,
        size,
        0.032,
        [Coat::Magenta, Coat::Cyan, Coat::Acid],
    );
    for x in [-0.55, 0.55] {
        w.rod(
            Coat::Iron,
            plus(at, [x, -1.45, 0.07]),
            plus(at, [x, 0.55, 0.07]),
            0.035,
        );
        w.rod(
            Coat::Iron,
            plus(at, [x, -1.42, 0.95]),
            plus(at, [x, -0.2, 0.10]),
            0.028,
        );
    }
    for k in 0..5 {
        let y = -0.75 + 0.30 * k as f32;
        w.rod(
            Coat::Iron,
            plus(at, [-0.95, y, 0.045]),
            plus(at, [0.95, y, 0.045]),
            0.020,
        );
    }
    vec![
        w.at([0.0; 3]),
        steam(plus(at, [0.0, 0.25, 0.05]), 0.5, 2.0, 0xB0),
    ]
}

/// The way in under the awning: stools at the window's board, lanterns, a
/// machine of cold drinks, and the wet on the ground.
fn street() -> Vec<Generator> {
    let [x, z] = HALF;
    let mut parts = Vec::new();
    let stripes: Vec<Coat> = (0..11)
        .map(|i| if i % 2 == 0 { Coat::Red } else { Coat::Cream })
        .collect();
    parts.extend(awning(
        [0.0, FLOOR + 3.16, -z - 0.02],
        [0.0, FLOOR + 2.72, -z - 1.10],
        2.0 * x + 0.1,
        &stripes,
    ));
    parts.push(drips([0.0, FLOOR + 2.52, -z - 1.13], x));
    let mut w = Sketch::default();
    for sx in row(3, 2.0) {
        w.rod(
            Coat::Iron,
            [sx * 2.05, FLOOR + 2.70, -z - 0.05],
            [sx * 2.05, FLOOR + 2.66, -z - 1.08],
            0.022,
        );
    }
    for (i, lx) in [-3.6, -2.5, -1.4, -0.3, 0.8].into_iter().enumerate() {
        w.rod(
            Coat::Iron,
            [lx, FLOOR + 2.86, -z - 0.80],
            [lx, FLOOR + 2.60, -z - 0.80],
            0.006,
        );
        w.paper(
            if i % 2 == 0 {
                Coat::Lantern
            } else {
                Coat::Bulb
            },
            [lx, FLOOR + 2.60, -z - 0.80],
            0.12,
            false,
        );
    }
    for lx in [1.52, 3.58] {
        let top = [lx, FLOOR + 2.62, -z - 0.62];
        w.rod(Coat::Iron, plus(top, [0.0, 0.31, 0.0]), top, 0.007);
        long_lantern(&mut w, top, 0.17, Coat::Lantern);
    }
    parts.push(w.at([0.0; 3]));
    // The one that lights the door.
    parts.push(lit_at(
        boss(
            [0.07, 0.30, 0.07],
            [6, 10],
            [1.52, FLOOR + 2.34, -z - 0.62],
            crate::items::util::glow(super::coats::EMBER, 1.8),
        ),
        Lamp::Bulb { over: 2.2 },
        [2.0, FLOOR + 2.15, -z - 0.72],
    ));
    for sx in [-3.1, -2.1, -0.6, 0.4] {
        parts.extend(stool([sx, FLOOR, -z - 0.72], 0.62, true));
    }
    let mut w = Draw::new();
    w.set(&bowl(), [-2.15, SHOP.sill + 0.02, -0.26], id_quat());
    w.drum(
        Coat::Black,
        [0.035, 0.12],
        [-2.6, SHOP.sill + 0.08, -0.22],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Red,
        [0.030, 0.13],
        [0.0, SHOP.sill + 0.08, -0.22],
        id_quat(),
        0.0,
    );
    parts.push(w.part([0.0, FLOOR, -z], id_quat()));
    parts.extend(carried(machine(), [3.78, FLOOR, -z - 0.36], id_quat(), 1.0));
    // Puddles on the flags.
    for (px, pz, r) in [
        (-1.3, -1.16, 0.42),
        (-0.75, -1.22, 0.27),
        (2.9, -1.12, 0.36),
    ] {
        parts.push(tipped(
            drum(
                r,
                0.012,
                14,
                [px, FLOOR + 0.006 - 0.012 * r, -z + pz],
                Coat::Black,
            ),
            quat_y(r),
        ));
    }
    parts
}

/// Cans behind glass in a tall red case with a tube of light round it.
fn machine() -> Vec<Generator> {
    let mut w = Draw::new();
    w.block(Coat::Room, [0.60, 1.02, 0.02], [0.0, 1.26, -0.305]);
    for k in 0..3 {
        for (i, x) in row(5, 0.115).enumerate() {
            let coat =
                [Coat::Red, Coat::Mint, Coat::Yellow, Coat::Blue, Coat::Pink][(i + 2 * k) % 5];
            w.drum(
                coat,
                [0.040, 0.17],
                [x, 0.90 + 0.33 * k as f32, -0.34],
                id_quat(),
                0.0,
            );
        }
        w.block(
            Coat::Zinc,
            [0.62, 0.025, 0.10],
            [0.0, 0.80 + 0.33 * k as f32, -0.335],
        );
    }
    w.block(Coat::Black, [0.56, 0.20, 0.03], [0.0, 0.44, -0.305]);
    let mut tube = Sketch::default();
    tube.line(
        Coat::Cyan,
        &[
            [-0.35, 0.74, -0.33],
            [-0.35, 1.82, -0.33],
            [0.35, 1.82, -0.33],
            [0.35, 0.74, -0.33],
            [-0.35, 0.74, -0.33],
        ],
        0.014,
    );
    vec![
        firm(slab([0.84, 1.94, 0.60], [0.0, 0.97, 0.0], Coat::Red)),
        w.here(),
        tube.at([0.0; 3]),
    ]
}

/// A stool on a chrome leg, `high` to its seat; who sits on it looks along
/// +Z if it stands `turned`.
fn stool([x, y, z]: [f32; 3], high: f32, turned: bool) -> Vec<Generator> {
    let mut w = Draw::new();
    w.drum(Coat::Iron, [0.17, 0.03], [0.0, 0.015, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Chrome,
        [0.028, high - 0.06],
        [0.0, high / 2.0, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(Coat::Chrome, [0.14, 0.02], [0.0, 0.22, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Chrome,
        [0.185, 0.03],
        [0.0, high - 0.055, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Red,
        [0.18, 0.05],
        [0.0, high - 0.02, 0.0],
        id_quat(),
        0.0,
    );
    let mut sits = seat([x, y + high + 0.005, z], 1);
    if turned {
        sits = tipped(sits, quat_y(PI));
    }
    vec![w.part([x, y, z], id_quat()), sits]
}

/// A bowl of noodles on the origin: red lacquer, broth, an egg, greens, and
/// sticks laid over it.
fn bowl() -> Draw {
    let mut w = Draw::new();
    w.drum(Coat::Red, [0.055, 0.02], [0.0, 0.010, 0.0], id_quat(), 0.0);
    w.drum(
        Coat::Red,
        [0.115, 0.075],
        [0.0, 0.056, 0.0],
        quat_x(PI),
        0.42,
    );
    w.drum(
        Coat::Yellow,
        [0.100, 0.010],
        [0.0, 0.092, 0.0],
        id_quat(),
        0.0,
    );
    w.drum(
        Coat::Cream,
        [0.034, 0.016],
        [0.045, 0.099, -0.02],
        id_quat(),
        0.3,
    );
    w.block(Coat::Frond, [0.07, 0.014, 0.035], [-0.035, 0.102, 0.02]);
    for dz in [0.0, 0.020] {
        w.block_turned(
            Coat::Wood,
            [0.25, 0.008, 0.009],
            [0.01, 0.112 + 0.1 * dz, 0.045 + dz],
            quat_y(0.28),
        );
    }
    w
}

/// The counter, the belt on it between its two gates, and the bowls that
/// ride from the one to the other.
fn counter() -> Vec<Generator> {
    let [bx, bz] = BELT;
    let long = 5.90;
    let mut parts = vec![
        firm(slab(
            [long, COUNTER - 0.05, 0.62],
            [bx, (COUNTER - 0.05) / 2.0, 1.02],
            Coat::Plum,
        )),
        firm(slab(
            [long + 0.10, 0.06, 0.84],
            [bx, COUNTER - 0.03, 0.94],
            Coat::Wood,
        )),
    ];
    let mut w = Draw::new();
    for x in row(7, 0.83) {
        w.block(Coat::Red, [0.74, 0.62, 0.03], [bx + x, 0.55, 0.705]);
        w.block(Coat::Plum, [0.58, 0.46, 0.03], [bx + x, 0.55, 0.698]);
    }
    w.block(Coat::Iron, [long + 0.02, 0.13, 0.60], [bx, 0.065, 1.00]);
    w.rod(
        Coat::Chrome,
        [bx - long / 2.0, 0.20, 0.60],
        [bx + long / 2.0, 0.20, 0.60],
        0.022,
        0.0,
    );
    for x in [-2.9, -1.0, 1.0, 2.9] {
        w.block(Coat::Chrome, [0.03, 0.03, 0.14], [bx + x, 0.20, 0.655]);
    }
    // The belt and its rails.
    let run = 2.0 * (SEEN + GATE) - 0.1;
    w.block(Coat::Zinc, [run, 0.05, 0.36], [bx, COUNTER + 0.022, bz]);
    w.block(
        Coat::Rubber,
        [run - 0.02, 0.05, 0.27],
        [bx, COUNTER + 0.030, bz],
    );
    for e in [-1.0, 1.0] {
        w.block(
            Coat::Chrome,
            [run - 0.01, 0.065, 0.022],
            [bx, COUNTER + 0.040, bz + e * 0.165],
        );
    }
    // What stands before who sits.
    for (i, x) in row(6, 0.85).enumerate() {
        if i % 2 == 0 {
            w.set(
                &bowl(),
                [bx + x + 0.05, COUNTER, 0.70],
                quat_y(0.4 * i as f32),
            );
        } else {
            w.drum(
                Coat::Mint,
                [0.035, 0.07],
                [bx + x - 0.12, COUNTER + 0.035, 0.72],
                id_quat(),
                0.0,
            );
            w.drum(
                Coat::Black,
                [0.028, 0.13],
                [bx + x + 0.42, COUNTER + 0.065, 0.78],
                id_quat(),
                0.35,
            );
            w.drum(
                Coat::Red,
                [0.024, 0.11],
                [bx + x + 0.35, COUNTER + 0.055, 0.77],
                id_quat(),
                0.35,
            );
        }
    }
    parts.push(w.here());
    for e in [-1.0, 1.0] {
        parts.extend(carried(
            gate(e),
            [bx + e * (SEEN + GATE / 2.0), COUNTER, bz],
            id_quat(),
            1.0,
        ));
    }
    let mut wave = Sketch::default();
    let bends: Vec<[f32; 3]> = (0..=28)
        .map(|i| {
            let up = [0.0, 0.035, 0.0, -0.035][i % 4];
            [bx - 2.87 + 0.205 * i as f32, 0.935 + up, 0.685]
        })
        .collect();
    wave.line(Coat::Cyan, &bends, 0.011);
    parts.push(wave.at([0.0; 3]));

    // One train of them jumps back by one place where a gate hides its ends.
    let mut train = Draw::new();
    for k in 0..12 {
        let mut one = Draw::new();
        one.drum(
            Coat::Cream,
            [0.135, 0.014],
            [0.0, 0.007, 0.0],
            id_quat(),
            0.0,
        );
        one.set(&bowl(), [0.0, 0.012, 0.0], id_quat());
        train.set(&one, [APART * k as f32, 0.0, 0.0], quat_y(1.3 * k as f32));
    }
    let mut train = train.part([bx - SEEN - GATE + 0.145, COUNTER + 0.056, bz], id_quat());
    train.slide = Some(Slide::along(
        [1.0, 0.0, 0.0],
        SlideTerm::Belt {
            speed: Fp(0.14),
            length: Fp(APART),
            start: Fp(0.0),
        },
    ));
    parts.push(train);
    parts
}

/// A gate the belt runs under: a red house with a swept roof, its mouth hung
/// with strips of cloth, toward -X if `e` is positive.
fn gate(e: f32) -> Vec<Generator> {
    let mut w = Draw::new();
    for z in [-0.205, 0.205] {
        w.block(Coat::Red, [GATE, 0.40, 0.035], [0.0, 0.20, z]);
    }
    w.block(
        Coat::Red,
        [0.04, 0.39, 0.40],
        [e * (GATE / 2.0 - 0.026), 0.20, 0.0],
    );
    w.block(Coat::Yellow, [GATE + 0.04, 0.05, 0.47], [0.0, 0.405, 0.0]);
    for (i, z) in row(5, 0.074).enumerate() {
        w.block(
            [Coat::Enamel, Coat::Cream][i % 2],
            [0.012, 0.15, 0.072],
            [-e * (GATE / 2.0 - 0.02), 0.31, z],
        );
    }
    w.block(Coat::Dark, [0.02, 0.30, 0.36], [-e * 0.08, 0.235, 0.0]);
    let mut parts = vec![w.here()];
    parts.extend(eaves(
        [0.0, 0.47, 0.0],
        [GATE + 0.22, 0.34, 0.66],
        Coat::Enamel,
    ));
    parts
}

/// The stoves along the back wall, pots on them, steamers, shelves of
/// bottles and bowls, the hood with its duct.
fn kitchen() -> Vec<Generator> {
    let back = HALF[1] - THICK;
    let long = 6.10;
    let cx = -0.95;
    let mut parts = vec![
        firm(slab(
            [long, 0.90, 0.58],
            [cx, 0.45, back - 0.29],
            Coat::Zinc,
        )),
        firm(slab(
            [long + 0.05, 0.05, 0.64],
            [cx, 0.92, back - 0.31],
            Coat::Iron,
        )),
        // The hood.
        slab([2.5, 0.12, 0.74], [-2.55, 1.98, back - 0.36], Coat::Chrome),
        slab([2.1, 0.34, 0.50], [-2.55, 2.20, back - 0.26], Coat::Zinc),
    ];
    parts.extend(duct(
        &[
            [-2.55, 2.30, back - 0.30],
            [-2.55, CEILING + 0.05, back - 0.30],
        ],
        0.17,
        Coat::Zinc,
    ));
    let mut w = Draw::new();
    for x in row(5, 1.16) {
        w.block(
            Coat::Chrome,
            [1.04, 0.56, 0.02],
            [cx + x, 0.47, back - 0.585],
        );
        w.block(Coat::Iron, [0.60, 0.03, 0.05], [cx + x, 0.67, back - 0.61]);
    }
    for x in [-3.25, -2.55, -1.85] {
        w.drum(
            Coat::Black,
            [0.25, 0.03],
            [x, 0.955, back - 0.32],
            id_quat(),
            0.0,
        );
    }
    // Steamers of bamboo, stacked.
    for (x, n) in [(-1.10, 4), (-0.62, 3)] {
        for k in 0..n {
            let y = 0.945 + 0.115 * k as f32;
            w.drum(
                Coat::Cream,
                [0.20, 0.085],
                [x, y + 0.045, back - 0.30],
                id_quat(),
                0.0,
            );
            w.drum(
                Coat::Wood,
                [0.208, 0.026],
                [x, y + 0.098, back - 0.30],
                id_quat(),
                0.0,
            );
        }
    }
    // Shelves.
    for (y, from) in [(1.50, 0.0_f32), (1.92, 1.0)] {
        w.block(Coat::Wood, [3.25, 0.045, 0.26], [0.48, y, back - 0.13]);
        for x in row(3, 1.45) {
            w.block(
                Coat::Iron,
                [0.04, 0.14, 0.20],
                [0.48 + x, y - 0.08, back - 0.10],
            );
        }
        for (i, x) in row(13, 0.235).enumerate() {
            let k = i * 7 + from as usize * 3;
            let at = [0.48 + x, y + 0.022, back - 0.13];
            if k.is_multiple_of(4) {
                for j in 0..3 {
                    w.drum(
                        [Coat::Red, Coat::Cream][j % 2],
                        [0.088, 0.045],
                        plus(at, [0.0, 0.028 + 0.040 * j as f32, 0.0]),
                        quat_x(PI),
                        0.35,
                    );
                }
            } else {
                let coat = [Coat::Mint, Coat::Yellow, Coat::Pink, Coat::Blue, Coat::Red][k % 5];
                let high = 0.20 + 0.03 * (k % 3) as f32;
                w.drum(
                    coat,
                    [0.045, high],
                    plus(at, [0.0, high / 2.0, 0.0]),
                    id_quat(),
                    0.0,
                );
                w.drum(
                    coat,
                    [0.018, 0.08],
                    plus(at, [0.0, high + 0.035, 0.0]),
                    id_quat(),
                    0.0,
                );
            }
        }
    }
    // Ladles along the hood.
    for (i, x) in row(5, 0.24).enumerate() {
        let drop = 0.26 + 0.05 * (i % 2) as f32;
        w.block(
            Coat::Wood,
            [0.018, drop, 0.012],
            [-2.55 + x, 1.93 - drop / 2.0, back - 0.68],
        );
        w.drum(
            Coat::Chrome,
            [0.05, 0.04],
            [-2.55 + x, 1.92 - drop, back - 0.68],
            id_quat(),
            0.0,
        );
    }
    parts.push(w.here());
    // Three pots, each as wide as a stool is high.
    for (x, r, coat) in [
        (-3.25, 0.24, Coat::Chrome),
        (-2.55, 0.27, Coat::Yellow),
        (-1.85, 0.23, Coat::Chrome),
    ] {
        parts.push(cut_round(
            &[
                (0.0, 0.0),
                (r, 0.0),
                (r, 0.36),
                (r + 0.02, 0.37),
                (r - 0.02, 0.37),
                (r - 0.025, 0.31),
                (0.0, 0.31),
            ],
            18,
            [x, 0.965, back - 0.32],
            coat,
        ));
    }
    parts
}

/// Two booths at the window, back to back.
fn booths(joinery: &Joinery) -> Vec<Generator> {
    let z = -HALF[1] + THICK + 0.74;
    let mut parts = Vec::new();
    for (x, turn) in [
        (-3.70, -FRAC_PI_2),
        (-1.99, FRAC_PI_2),
        (-1.35, -FRAC_PI_2),
        (0.36, FRAC_PI_2),
    ] {
        parts.extend(carried(
            joinery.settle(1.28, 2),
            [x, 0.0, z],
            quat_y(turn),
            1.0,
        ));
    }
    for (i, x) in [-2.84, -0.50].into_iter().enumerate() {
        parts.push(firm(slab([0.72, 0.05, 1.20], [x, 0.735, z], Coat::Black)));
        let mut w = Draw::new();
        w.block(Coat::Chrome, [0.75, 0.035, 1.23], [x, 0.732, z]);
        w.block(Coat::Iron, [0.10, 0.70, 0.10], [x, 0.36, z]);
        w.block(Coat::Iron, [0.44, 0.03, 0.60], [x, 0.016, z]);
        let on = |dx: f32, dz: f32| [x + dx, 0.760, z + dz];
        w.set(&bowl(), on(-0.18, -0.28 + 0.5 * i as f32), quat_y(0.8));
        w.set(&bowl(), on(0.19, 0.24 - 0.45 * i as f32), quat_y(-2.0));
        // Sticks in a jar, sauces, a pot of tea.
        w.drum(
            Coat::Plum,
            [0.040, 0.11],
            plus(on(0.02, -0.48), [0.0, 0.055, 0.0]),
            id_quat(),
            0.0,
        );
        for (dx, lean) in [(0.0, 0.14), (0.012, -0.10), (-0.012, 0.03)] {
            w.block_turned(
                Coat::Wood,
                [0.008, 0.22, 0.008],
                plus(on(0.02 + dx, -0.48), [0.0, 0.16, 0.0]),
                quat_z(lean),
            );
        }
        w.drum(
            Coat::Black,
            [0.026, 0.13],
            plus(on(0.12, -0.50), [0.0, 0.065, 0.0]),
            id_quat(),
            0.35,
        );
        w.drum(
            Coat::Mint,
            [0.075, 0.10],
            plus(on(-0.10, 0.46), [0.0, 0.05, 0.0]),
            id_quat(),
            0.25,
        );
        w.drum(
            Coat::Mint,
            [0.032, 0.05],
            plus(on(0.12, 0.44), [0.0, 0.025, 0.0]),
            id_quat(),
            0.0,
        );
        parts.push(w.here());
    }
    parts
}

/// A shade over a table on a cord from the ceiling, its bulb a real light if
/// `real`.
fn pendant([x, z]: [f32; 2], y: f32, real: bool) -> Vec<Generator> {
    let bulb = boss(
        [0.075; 3],
        [8, 12],
        [x, y - 0.02, z],
        crate::items::util::glow(WARM, 1.9),
    );
    vec![
        drum(
            0.008,
            CEILING - y,
            5,
            [x, (CEILING + y) / 2.0 + 0.05, z],
            Coat::Iron,
        ),
        cut_round(
            &[
                (0.21, 0.0),
                (0.215, 0.012),
                (0.10, 0.13),
                (0.03, 0.17),
                (0.0, 0.17),
            ],
            18,
            [x, y, z],
            Coat::Red,
        ),
        if real {
            lit(bulb, Lamp::Bulb { over: 1.9 })
        } else {
            bulb
        },
    ]
}

/// Everything in the room, over its floor.
fn furniture(joinery: &Joinery) -> Vec<Generator> {
    let [x, z] = HALF.map(|half| half - THICK);
    let mut parts = counter();
    for sx in row(6, 0.85) {
        parts.extend(stool([BELT[0] + sx, 0.012, 0.24], 0.70, true));
    }
    parts.extend(kitchen());
    parts.extend(booths(joinery));

    // Tiles round the room, mint and high behind the stoves, and a red line
    // over them.
    let mint = tiles(MINT);
    parts.push(firm(slab(
        [2.0 * x, 2.30, 0.04],
        [0.0, 1.15, z],
        mint.clone(),
    )));
    parts.push(firm(slab(
        [2.0 * x, 0.90, 0.036],
        [0.0, 2.72, z],
        Coat::Plum,
    )));
    let mut line = Draw::new();
    line.block(Coat::Red, [2.0 * x + 0.04, 0.07, 0.07], [0.0, 2.31, z]);
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.04, 1.05, 2.0 * z],
            [e * x, 0.525, 0.0],
            mint.clone(),
        )));
        line.block(Coat::Red, [0.07, 0.06, 2.0 * z + 0.04], [e * x, 1.06, 0.0]);
    }
    parts.push(line.here());

    // The koi over the shelves.
    let mut neon = Sketch::default();
    neon.picture(
        &KOI,
        [3.05, 2.02, z - 0.035],
        1.55,
        0.018,
        [Coat::Cyan, Coat::Magenta, Coat::Acid],
    );
    parts.push(neon.at([0.0; 3]));

    parts.extend(burning(pendant([-2.84, -2.42], 2.12, false)));
    parts.extend(burning(pendant([-0.50, -2.42], 2.12, true)));
    // Lanterns over the counter; one of them lights it.
    let mut w = Sketch::default();
    for (i, lx) in row(5, 1.25).enumerate() {
        let at = [BELT[0] + lx, 2.86, 1.05];
        w.rod(Coat::Iron, [at[0], CEILING, at[2]], at, 0.007);
        w.paper([Coat::Lantern, Coat::Bulb][i % 2], at, 0.17, false);
    }
    parts.push(w.at([0.0; 3]));
    parts.extend(burning(pendant([BELT[0] + 0.625, 1.62], 2.36, true)));
    parts.extend(mural(x));

    // The shrine on the right wall, and the cat that watches the door.
    parts.extend(carried(
        shrine([0.0; 3], 0.62),
        [x - 0.20, 1.42, 1.25],
        quat_y(FRAC_PI_2),
        1.0,
    ));
    parts.push(slab(
        [0.44, 0.05, 0.56],
        [x - 0.21, 1.395, 1.25],
        Coat::Wood,
    ));
    parts.extend(cat([1.02, 0.90, -z + 0.10], 0.34, PI - 0.6, Coat::Black));
    parts.extend(carried(
        fridge(),
        [x - 0.36, 0.012, z - 0.50],
        quat_y(0.0),
        1.0,
    ));

    // The whale: two cords hold what throws it, and run on a rail.
    let at = [0.0, 2.52, -0.62];
    parts.push(slab(
        [4.2, 0.05, 0.12],
        [0.0, CEILING - 0.17, at[2]],
        Coat::Iron,
    ));
    let mut cords = Sketch::default();
    for e in [-1.0, 1.0] {
        cords.rod(
            Coat::Iron,
            [e * 0.42, 0.20, e * 0.03],
            [e * 0.42, CEILING - 0.17 - at[1], e * 0.03],
            0.006,
        );
    }
    cords.rod(Coat::Iron, [0.0, 0.0, 0.0], [0.42, 0.34, 0.03], 0.006);
    cords.rod(Coat::Iron, [0.0, 0.0, 0.0], [-0.42, 0.34, -0.03], 0.006);
    // What carries its two fins.
    let fins = [[0.495, -0.174, 0.286], [0.428, -0.174, -0.378]];
    cords.rod(Coat::Cyan, fins[0], fins[1], 0.008);
    cords.rod(Coat::Cyan, [0.0; 3], [0.462, -0.174, -0.046], 0.006);
    let mut swims = whale(at, 0.10, 2.9, 0.0085, [Coat::Cyan, Coat::Magenta]);
    swims.children.push(cords.at([0.0; 3]));
    swims.children.push(lit(
        boss(
            [0.035; 3],
            [6, 8],
            [0.0; 3],
            crate::items::util::glow(super::coats::CYAN, 2.4),
        ),
        Lamp::Bulb { over: 2.2 },
    ));
    swims.slide = Some(Slide::along(
        [1.0, 0.0, 0.0],
        SlideTerm::Swing {
            amplitude: Fp(1.1),
            period: Fp(46.0),
            phase: Fp(0.0),
        },
    ));
    parts.extend(burning(vec![swims]));
    parts.push(steam([-2.55, 1.36, z - 0.32], 0.85, 1.0, 0xA7));
    parts
}

/// A red sun over the sea, painted on the left wall at `x`: crests in two
/// rows with foam along them.
fn mural(x: f32) -> Vec<Generator> {
    let mut w = Draw::new();
    w.sheet(
        Coat::Red,
        &arc([0.35, 2.22], 0.66, [0.0, 2.0 * PI - 0.2], 31),
        0.012,
    );
    for (z, coat, foam, [foot, high], crests) in [
        (0.018, Coat::Petrol, Coat::Cream, [1.86, 0.44], 4),
        (0.026, Coat::Mint, Coat::Yellow, [1.44, 0.34], 6),
    ] {
        // Six stretches to a crest, one of their corners at its tip.
        let n = 6 * crests;
        let crest: Vec<P> = (0..=n)
            .map(|i| {
                let swell = (PI * (i + crests / 2) as f32 / 6.0).sin().abs();
                [
                    -3.04 + 4.76 * i as f32 / n as f32,
                    foot + high * (1.0 - swell).powf(1.3),
                ]
            })
            .collect();
        let mut sea = vec![[1.72, 1.085], [-3.04, 1.085]];
        sea.extend(&crest);
        w.sheet(coat, &sea, z);
        w.strap(foam, &crest, [0.045; 2], 0.008, z + 0.009);
    }
    vec![w.part([-x, 0.0, 0.0], quat_y(FRAC_PI_2))]
}

/// A tall case of bottles with a cold light in it.
fn fridge() -> Vec<Generator> {
    let mut w = Draw::new();
    w.block(Coat::Cream, [0.56, 1.42, 0.02], [0.0, 1.10, -0.335]);
    for k in 0..4 {
        let y = 0.50 + 0.345 * k as f32;
        w.block(Coat::Chrome, [0.58, 0.02, 0.10], [0.0, y - 0.01, -0.37]);
        for (i, x) in row(5, 0.108).enumerate() {
            let coat = [Coat::Pink, Coat::Blue, Coat::Yellow, Coat::Frond, Coat::Red][(i + k) % 5];
            w.drum(coat, [0.036, 0.19], [x, y + 0.095, -0.375], id_quat(), 0.0);
            w.drum(coat, [0.015, 0.07], [x, y + 0.22, -0.375], id_quat(), 0.0);
        }
    }
    let mut tube = Sketch::default();
    for e in [-1.0, 1.0] {
        tube.rod(
            Coat::Cyan,
            [e * 0.315, 0.42, -0.36],
            [e * 0.315, 1.84, -0.36],
            0.013,
        );
    }
    vec![
        firm(slab([0.72, 2.00, 0.66], [0.0, 1.0, 0.0], Coat::Plum)),
        w.here(),
        tube.at([0.0; 3]),
    ]
}

/// The back: coolers, the kitchen's flue up the wall, gas, a door for the
/// bins, and leaves that grow out of a drum.
fn yard() -> Vec<Generator> {
    let z = HALF[1];
    let mut parts = Vec::new();
    let mut wall = cooler([-0.9, 2.55, -0.20], Coat::Zinc);
    wall.extend(cooler([0.35, 2.55, -0.20], Coat::Cream));
    wall.extend(duct(
        &[
            [2.55, 2.30, 0.30],
            [2.55, 2.30, -0.32],
            [2.55, DECK + 1.6, -0.32],
        ],
        0.17,
        Coat::Zinc,
    ));
    let mut w = Draw::new();
    w.block(Coat::Red, [0.98, 2.02, 0.08], [-2.9, 1.01, -0.02]);
    w.block(Coat::Iron, [1.14, 0.08, 0.14], [-2.9, 2.06, -0.02]);
    w.block(Coat::Chrome, [0.04, 0.20, 0.06], [-2.55, 1.0, -0.08]);
    w.drum(
        Coat::Zinc,
        [0.24, 0.06],
        [2.55, DECK + 1.66, -0.32],
        id_quat(),
        0.5,
    );
    for (i, x) in [0.9, 1.25, 1.60].into_iter().enumerate() {
        let coat = [Coat::Yellow, Coat::Blue, Coat::Yellow][i];
        w.drum(coat, [0.15, 0.95], [x, 0.47, -0.20], id_quat(), 0.0);
        w.drum(Coat::Iron, [0.06, 0.10], [x, 0.99, -0.20], id_quat(), 0.0);
    }
    w.block(Coat::Wood, [0.62, 0.50, 0.50], [-1.5, 0.25, -0.30]);
    w.block(Coat::Wood, [0.50, 0.38, 0.42], [-1.45, 0.69, -0.28]);
    w.block(Coat::Bulb, [0.16, 0.09, 0.10], [-2.9, 2.24, -0.08]);
    wall.push(w.here());
    parts.extend(carried(wall, [0.0, FLOOR, z], quat_y(PI), 1.0));
    for (k, (_, turn)) in turns(5).enumerate() {
        parts.push(clump(
            [
                -3.55 + 0.20 * turn.cos(),
                FLOOR + 0.62 + 0.07 * (k % 3) as f32,
                z + 0.38 + 0.13 * turn.sin(),
            ],
            0.19,
            [Coat::Leaf, Coat::Frond, Coat::Blossom][k % 3],
        ));
    }
    parts.push(thrown(
        &[
            (0.0, 0.0),
            (0.24, 0.0),
            (0.29, 0.5),
            (0.24, 0.5),
            (0.0, 0.46),
        ],
        14,
        [-3.55, FLOOR, z + 0.38],
        Coat::Mint,
    ));
    parts
}

fn build_tree() -> Generator {
    let [x, z] = HALF;
    let size = [2.0 * x + 0.34, 2.0 * z + 2.10];
    let mid = -0.36;
    let sole = firm(slab(
        [size[0], FLOOR + 0.05, size[1]],
        [0.0, (FLOOR - 0.05) / 2.0, mid],
        Coat::Stone,
    ));
    let joinery = Joinery {
        board: Coat::Enamel.into(),
        leg: Coat::Chrome.into(),
        pad: Some(Coat::Red.into()),
    };
    let mut parts = vec![
        footing(size[0], size[1], [0.0, mid], CLEARANCE),
        firm(slab(
            [2.0 * (x - THICK) + 0.04, 0.02, 2.0 * (z - THICK) + 0.04],
            [0.0, FLOOR + 0.002, 0.0],
            tiles([0.34, 0.20, 0.19]),
        )),
    ];
    parts.extend(carried(
        stoop(FLOOR, 2.1, Coat::Stone),
        [DOOR.x, 0.0, mid - size[1] / 2.0],
        id_quat(),
        1.0,
    ));
    parts.extend(walls());
    parts.extend(door());
    parts.extend(roof());
    parts.extend(sign());
    parts.extend(street());
    parts.extend(carried(
        furniture(&joinery),
        [0.0, FLOOR, 0.0],
        id_quat(),
        1.0,
    ));
    parts.extend(yard());
    parts.push(keeper(
        [-0.6, FLOOR, 1.95],
        1.0,
        ThemeArchetype::Cyberpunk,
        0x0D1E,
    ));
    nest(sole, bind_tight(massed(parts)))
}
