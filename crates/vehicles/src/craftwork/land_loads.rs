//! What the land craft carry on their errands: books, bottles, pumpkins, a
//! puppet theatre, a sheep, a clock on its way to a new house.
//!
//! Each is a drawing that stands on `y = 0` about its own middle and looks
//! along `+Z`, at the size it has on a craft about three metres long, as in
//! [`load`](super::load), whose colours these are too: what is red here is
//! the red of the blanket there, so two errands' worth of goods share their
//! draws.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use super::load::Kit;
use super::{Coat, UPRIGHT, Work, along, fp4, stock};

pub(crate) const STRAW: Coat = Coat::new([0.62, 0.46, 0.20], 0.95);
pub(crate) const APPLE: Coat = Coat::new([0.60, 0.09, 0.05], 0.55);
pub(crate) const PUMPKIN: Coat = Coat::new([0.78, 0.30, 0.05], 0.60);
pub(crate) const LEAF: Coat = Coat::new([0.10, 0.22, 0.045], 0.85);
pub(crate) const RED: Coat = Coat::new([0.55, 0.09, 0.06], 0.90);
pub(crate) const BLUE: Coat = Coat::new([0.10, 0.20, 0.42], 0.90);
pub(crate) const YOLK: Coat = Coat::new([0.90, 0.66, 0.08], 0.55);
pub(crate) const FUR: Coat = Coat::new([0.70, 0.36, 0.12], 0.95);
pub(crate) const WOOL: Coat = Coat::new([0.80, 0.76, 0.66], 1.0);

/// A share from 0 to 1 that hops about with `i`.
fn hop(i: usize) -> f32 {
    (i as f32 * 0.618_034 + 0.31).fract()
}

fn turned(y: f32) -> Quat {
    Quat::from_rotation_y(y)
}

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A round thing of `[radius, high]` with its foot at `foot`, drawn as two
/// frustums, foot to foot: a gourd, a body, a head.
fn ball(w: &mut Work, coat: Coat, [r, h]: [f32; 2], foot: Vec3, squash: f32) {
    let half = h / 2.0;
    for (up, turn) in [(0.75, UPRIGHT), (0.25, fp4(Quat::from_rotation_x(PI)))] {
        w.drum(
            coat,
            [r, half + 0.003],
            (foot + Vec3::Y * h * up).to_array(),
            turn,
            squash,
        );
    }
}

/// A case of books, `wide` across and `rows` shelves high, its backs to +Z.
pub(crate) fn bookcase(kit: &Kit, wide: f32, rows: usize) -> Work {
    let (deep, row) = (0.11f32, 0.130f32);
    let high = row * rows as f32 + 0.012;
    let mut w = Work::new();
    w.block(
        kit.wood,
        [wide, high, 0.012],
        [0.0, high / 2.0, -deep / 2.0],
    );
    for e in [-1.0f32, 1.0] {
        w.block(
            kit.wood,
            [0.014, high + 0.004, deep],
            [e * wide / 2.0, high / 2.0, 0.0],
        );
    }
    for i in 0..=rows {
        w.block(
            kit.wood,
            [wide, 0.012, deep + 0.006],
            [0.0, 0.006 + row * i as f32, 0.0],
        );
    }
    // Its back is seen as often as its books: two battens crossed over it.
    let lean = high.atan2(wide);
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            kit.wood.shade(0.62),
            [high.hypot(wide) * 0.92, 0.026, 0.010],
            [0.0, high / 2.0, -deep / 2.0 - 0.007 - 0.001 * e],
            fp4(Quat::from_rotation_z(e * lean)),
        );
    }
    let coats = [RED, BLUE, LEAF, YOLK, stock::LIME];
    let mut n = 0;
    for r in 0..rows {
        let mut x = -wide / 2.0 + 0.012;
        while x < wide / 2.0 - 0.045 {
            let thick = 0.022 + 0.016 * hop(n);
            let tall = 0.082 + 0.030 * hop(n * 3 + 1);
            // One on every shelf leans, where a book has been taken out.
            let lean = if n % 7 == 4 { 0.16 } else { 0.0 };
            w.block_turned(
                coats[(n * 2 + r) % coats.len()],
                [thick, tall, 0.080],
                [x + thick / 2.0, 0.010 + row * r as f32 + tall / 2.0, 0.010],
                fp4(Quat::from_rotation_z(-lean)),
            );
            x += thick + 0.003 + lean * 0.09;
            n += 1;
        }
    }
    w
}

/// A pile of books, an open one on top of it.
pub(crate) fn bookpile() -> Work {
    let coats = [BLUE, RED, YOLK, LEAF, RED];
    let mut w = Work::new();
    let mut y = 0.0;
    for (i, coat) in coats.into_iter().enumerate() {
        let thick = 0.024 + 0.010 * hop(i);
        let turn = turned(0.9 * (hop(i * 2) - 0.5));
        w.block_turned(
            coat,
            [0.110, thick, 0.082],
            [0.0, y + thick / 2.0, 0.0],
            fp4(turn),
        )
        .block_turned(
            stock::LIME,
            [0.104, thick - 0.008, 0.086],
            [0.0, y + thick / 2.0, 0.002],
            fp4(turn),
        );
        // Each sinks a hair into the one under it.
        y += thick - 0.002;
    }
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            stock::LIME,
            [0.074, 0.010, 0.100],
            [e * 0.035, y + 0.010, 0.0],
            fp4(Quat::from_rotation_z(e * 0.22)),
        );
    }
    w
}

/// An owl, sitting.
pub(crate) fn owl(kit: &Kit) -> Work {
    let mut w = Work::new();
    ball(&mut w, kit.wood, [0.038, 0.100], Vec3::ZERO, 0.30);
    ball(
        &mut w,
        kit.wood,
        [0.035, 0.050],
        at(0.0, 0.082, 0.004),
        0.20,
    );
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::LIME,
            [0.015, 0.012],
            [e * 0.015, 0.108, 0.032],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.007, 0.018],
            [e * 0.015, 0.108, 0.032],
            along(Vec3::Z),
            0.0,
        )
        .stump(
            kit.wood,
            [0.014, 0.024, 0.010],
            [e * 0.022, 0.136, 0.004],
            UPRIGHT,
            0.7,
        );
    }
    w.block(YOLK, [0.008, 0.014, 0.018], [0.0, 0.098, 0.036]);
    w
}

/// A bottle of `coat`, `h` high.
fn bottle(coat: Coat, r: f32, h: f32) -> Work {
    let mut w = Work::new();
    w.drum(coat, [r, h * 0.62], [0.0, h * 0.31, 0.0], UPRIGHT, 0.0)
        .drum(coat, [r, h * 0.18], [0.0, h * 0.70, 0.0], UPRIGHT, 0.6)
        .drum(coat, [r * 0.4, h * 0.2], [0.0, h * 0.86, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::CORK,
            [r * 0.34, h * 0.10],
            [0.0, h * 0.98, 0.0],
            UPRIGHT,
            0.0,
        );
    w
}

/// An apothecary's cabinet: drawers with brass pulls, and bottles on top.
pub(crate) fn cabinet(kit: &Kit, wide: f32) -> Work {
    let (high, deep) = (0.235f32, 0.13f32);
    let mut w = Work::new();
    w.block(kit.wood, [wide, high, deep], [0.0, high / 2.0, 0.0]);
    for y in [0.012, high] {
        w.block(kit.dark, [wide + 0.024, 0.016, deep + 0.020], [0.0, y, 0.0]);
    }
    let across = (wide / 0.092).floor().max(2.0) as usize;
    let step = wide / across as f32;
    let mut front = Work::new();
    front
        .block(kit.pale, [step - 0.014, 0.056, 0.008], [0.0, 0.0, 0.0])
        .drum(
            stock::BRASS,
            [0.008, 0.016],
            [0.0, 0.0, 0.010],
            along(Vec3::Z),
            0.0,
        );
    for r in 0..3 {
        for c in 0..across {
            // One of them stands open.
            let out = if (r, c) == (1, across - 1) {
                0.030
            } else {
                0.0
            };
            let x = (c as f32 + 0.5) * step - wide / 2.0;
            let p = at(x, 0.056 + 0.068 * r as f32, deep / 2.0 + 0.002 + out);
            w.put(&front, p, Quat::IDENTITY);
            if out > 0.0 {
                w.block(
                    kit.pale,
                    [step - 0.020, 0.044, out + 0.010],
                    [x, p.y, deep / 2.0 + out / 2.0],
                );
            }
        }
    }
    let kinds = [
        bottle(LEAF, 0.022, 0.110),
        bottle(BLUE, 0.026, 0.085),
        bottle(APPLE, 0.020, 0.100),
        bottle(YOLK, 0.024, 0.075),
    ];
    let n = (wide / 0.062).floor() as usize;
    for i in 0..n {
        let x = (i as f32 + 0.5) * wide / n as f32 - wide / 2.0;
        let z = 0.030 * (hop(i) - 0.5);
        w.put(&kinds[i % 4], at(x, high + 0.006, z), Quat::IDENTITY);
    }
    w
}

/// A mortar with its pestle.
pub(crate) fn mortar() -> Work {
    let mut w = Work::new();
    let over = fp4(Quat::from_rotation_x(PI));
    w.drum(stock::LIME, [0.040, 0.014], [0.0, 0.007, 0.0], UPRIGHT, 0.2)
        .drum(stock::LIME, [0.054, 0.066], [0.0, 0.044, 0.0], over, 0.35)
        .drum(LEAF, [0.046, 0.006], [0.0, 0.076, 0.0], UPRIGHT, 0.0)
        .rod(
            stock::LIME,
            [0.0, 0.050, 0.0],
            [0.050, 0.135, 0.012],
            0.010,
            0.0,
        );
    w
}

/// A bunch of herbs or of flowers, hung by its stalks from `y = 0`.
pub(crate) fn bunch(heads: Coat) -> Work {
    let mut w = Work::new();
    w.rod(stock::HEMP, [0.0, 0.0, 0.0], [0.0, -0.040, 0.0], 0.004, 0.0)
        .stump(
            LEAF,
            [0.056, 0.090, 0.056],
            [0.0, -0.080, 0.0],
            UPRIGHT,
            0.75,
        )
        .stump(
            heads,
            [0.084, 0.056, 0.080],
            [0.0, -0.146, 0.0],
            UPRIGHT,
            0.35,
        )
        .drum(
            stock::HEMP,
            [0.014, 0.012],
            [0.0, -0.044, 0.0],
            UPRIGHT,
            0.0,
        );
    w
}

/// A string of onions or of gourds, hung from `y = 0`.
pub(crate) fn string_of(coat: Coat) -> Work {
    let mut w = Work::new();
    w.rod(stock::HEMP, [0.0; 3], [0.0, -0.20, 0.0], 0.004, 0.0);
    for i in 0..5 {
        let a = i as f32 * 2.4;
        let y = -0.050 - 0.034 * i as f32;
        w.drum(
            coat,
            [0.022, 0.036],
            [0.016 * a.cos(), y, 0.016 * a.sin()],
            along(at(a.cos(), 0.8, a.sin())),
            0.35,
        );
    }
    w
}

/// A pumpkin.
pub(crate) fn pumpkin(r: f32) -> Work {
    let mut w = Work::new();
    // Three drums turned to one another: the ribs are where they cross.
    ball(&mut w, PUMPKIN, [r, r * 1.35], Vec3::ZERO, 0.42);
    let mut rib = Work::new();
    rib.stump(
        PUMPKIN,
        [r * 1.62, r * 0.62, r * 0.62],
        [0.0, r * 0.95, 0.0],
        UPRIGHT,
        0.32,
    )
    .stump(
        PUMPKIN,
        [r * 1.62, r * 0.62, r * 0.62],
        [0.0, r * 0.38, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.32,
    );
    for i in 0..3 {
        w.put(&rib, Vec3::ZERO, turned(i as f32 * PI / 3.0));
    }
    w.rod(
        LEAF,
        [0.0, r * 1.2, 0.0],
        [r * 0.18, r * 1.72, 0.0],
        r * 0.11,
        0.3,
    );
    w
}

/// Pumpkins in a heap, `wide` across.
pub(crate) fn pumpkins(wide: f32) -> Work {
    let r = wide * 0.235;
    let one = pumpkin(r);
    let mut w = Work::new();
    for (x, z, y, by, turn) in [
        (-0.27, 0.10, 0.0, 1.0, 0.2),
        (0.24, 0.13, 0.0, 0.92, 1.1),
        (0.02, -0.19, 0.0, 1.08, 2.0),
        (0.0, 0.03, 1.08, 0.80, 0.7),
    ] {
        w.put(&one.scaled(by), at(x * wide, y * r, z * wide), turned(turn));
    }
    w
}

/// A sack, tied at its neck.
pub(crate) fn sack(cloth: Coat) -> Work {
    let mut w = Work::new();
    ball(&mut w, cloth, [0.078, 0.170], Vec3::ZERO, 0.24);
    w.drum(
        cloth,
        [0.036, 0.040],
        [0.0, 0.184, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.4,
    )
    .drum(stock::HEMP, [0.026, 0.010], [0.0, 0.168, 0.0], UPRIGHT, 0.0);
    w
}

/// A puppet theatre, `wide` across, its stage open to +Z: `cloth` is the
/// colour of its curtains, `stripe` that of every other stretch of its
/// valance.
pub(crate) fn theatre(kit: &Kit, wide: f32, high: f32, [cloth, stripe]: [Coat; 2]) -> Work {
    let (deep, sill) = (wide * 0.40, high * 0.36);
    let front = deep / 2.0;
    let half = wide / 2.0;
    let mut w = Work::new();
    for x in [-half, half] {
        for z in [-front, front] {
            w.block(kit.pale, [0.018, high, 0.018], [x, high / 2.0, z]);
        }
        w.block(cloth, [0.008, high * 0.96, deep], [x, high / 2.0, 0.0]);
    }
    // The skirt under the stage, the stage, and the night behind it.
    w.block(cloth, [wide, sill, 0.010], [0.0, sill / 2.0, front])
        .block(
            kit.pale,
            [wide + 0.040, 0.014, front + 0.060],
            [0.0, sill, front * 0.5 + 0.017],
        )
        .block(BLUE, [wide, high * 0.62, 0.008], [0.0, high * 0.66, -front]);
    // A painted moon on the backcloth.
    w.drum(
        YOLK,
        [wide * 0.10, 0.006],
        [wide * 0.20, high * 0.72, 0.006 - front],
        along(Vec3::Z),
        0.0,
    );
    // Curtains, drawn and tied.
    for e in [-1.0f32, 1.0] {
        let p = |x: f32, y: f32| [e * x * half, y * high];
        let mut curtain = vec![
            p(1.0, 0.36),
            p(0.72, 0.36),
            p(0.70, 0.52),
            p(0.34, 0.90),
            p(1.0, 0.90),
        ];
        if e < 0.0 {
            curtain.reverse();
        }
        w.sheet(cloth, &curtain, front - 0.004).block(
            YOLK,
            [half * 0.30, 0.012, 0.012],
            [e * half * 0.85, high * 0.52, front],
        );
    }
    // The valance: scallops of two colours, and a gable with a ball on it.
    let n = 6;
    for i in 0..n {
        let x = (i as f32 + 0.5) * wide / n as f32 - half;
        let s = wide / n as f32 / 2.0;
        let y = high * 0.90;
        w.sheet(
            if i % 2 == 0 { stripe } else { cloth },
            &[
                [x - s, y - 0.030],
                [x - s * 0.5, y - 0.052],
                [x + s * 0.5, y - 0.052],
                [x + s, y - 0.030],
                [x + s, y + high * 0.08],
                [x - s, y + high * 0.08],
            ],
            front + 0.012,
        );
    }
    w.block(
        kit.pale,
        [wide + 0.030, 0.014, deep + 0.030],
        [0.0, high * 0.985, 0.0],
    );
    w.sheet(
        cloth,
        &[
            [-half, high],
            [half, high],
            [half * 0.5, high * 1.10],
            [0.0, high * 1.17],
            [-half * 0.5, high * 1.10],
        ],
        front,
    )
    .drum(
        YOLK,
        [0.016, 0.026],
        [0.0, high * 1.19, front],
        UPRIGHT,
        0.0,
    );
    // The players: a king and a crocodile.
    w.put(
        &king(),
        at(-wide * 0.16, sill - 0.012, front * 0.45),
        turned(0.5),
    )
    .put(
        &crocodile(),
        at(wide * 0.15, sill - 0.004, front * 0.35),
        turned(-0.6),
    );
    w
}

fn king() -> Work {
    let mut w = Work::new();
    w.stump(RED, [0.064, 0.080, 0.044], [0.0, 0.040, 0.0], UPRIGHT, 0.45);
    ball(
        &mut w,
        Coat::new([0.72, 0.44, 0.30], 0.8),
        [0.024, 0.044],
        at(0.0, 0.076, 0.0),
        0.2,
    );
    w.drum(
        YOLK,
        [0.024, 0.020],
        [0.0, 0.121, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.15,
    )
    .block(stock::LIME, [0.034, 0.030, 0.010], [0.0, 0.082, 0.022]);
    for e in [-1.0f32, 1.0] {
        w.rod(
            RED,
            [e * 0.016, 0.066, 0.0],
            [e * 0.054, 0.092, 0.012],
            0.010,
            0.0,
        );
    }
    w
}

fn crocodile() -> Work {
    let mut w = Work::new();
    w.rod(LEAF, [0.0, 0.0, -0.010], [0.0, 0.092, 0.004], 0.022, 0.1);
    for (y, tip) in [(0.104f32, 0.124f32), (0.084, 0.070)] {
        w.rod(LEAF, [0.0, y, -0.006], [0.0, tip, 0.078], 0.016, 0.4);
    }
    w.block(stock::LIME, [0.018, 0.010, 0.052], [0.0, 0.098, 0.046]);
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::LIME,
            [0.007, 0.014],
            [e * 0.011, 0.122, 0.006],
            UPRIGHT,
            0.0,
        );
    }
    w
}

/// A sheep that stands and looks out along +Z.
pub(crate) fn sheep() -> Work {
    let mut w = Work::new();
    let lying = along(Vec3::Z);
    w.drum(WOOL, [0.086, 0.130], [0.0, 0.160, -0.010], lying, 0.0)
        .drum(WOOL, [0.086, 0.052], [0.0, 0.160, 0.080], lying, 0.35)
        .drum(
            WOOL,
            [0.086, 0.052],
            [0.0, 0.160, -0.100],
            along(-Vec3::Z),
            0.35,
        );
    // Curls.
    for i in 0..9 {
        let a = 0.35 + (i % 3) as f32 * 1.22;
        let z = 0.064 * (i / 3) as f32 - 0.074;
        w.drum(
            WOOL,
            [0.030, 0.040],
            [0.072 * a.cos(), 0.160 + 0.072 * a.sin(), z],
            along(at(a.cos(), a.sin(), 0.0)),
            0.4,
        );
    }
    for x in [-0.040f32, 0.040] {
        for z in [-0.070f32, 0.052] {
            w.rod(stock::SHADE, [x, 0.0, z], [x, 0.100, z], 0.011, 0.0);
        }
    }
    let nose = fp4(Quat::from_rotation_x(FRAC_PI_2 + 0.35));
    w.drum(
        stock::SHADE,
        [0.034, 0.090],
        [0.0, 0.226, 0.130],
        nose,
        0.30,
    );
    ball(&mut w, WOOL, [0.036, 0.040], at(0.0, 0.236, 0.092), 0.3);
    for e in [-1.0f32, 1.0] {
        w.rod(
            stock::SHADE,
            [e * 0.020, 0.244, 0.108],
            [e * 0.066, 0.228, 0.104],
            0.011,
            0.4,
        )
        .drum(
            stock::LIME,
            [0.006, 0.016],
            [e * 0.022, 0.236, 0.142],
            along(at(e, 0.3, 0.6)),
            0.0,
        );
    }
    w
}

/// A bale of wool in its cloth, the fleece bulging at both ends.
pub(crate) fn bale(cloth: Coat) -> Work {
    let mut w = Work::new();
    let lying = along(Vec3::X);
    w.drum(cloth, [0.074, 0.170], [0.0, 0.072, 0.0], lying, 0.0);
    for e in [-1.0f32, 1.0] {
        w.drum(
            WOOL,
            [0.066, 0.040],
            [e * 0.100, 0.072, 0.0],
            along(Vec3::X * e),
            0.35,
        )
        .drum(
            stock::HEMP,
            [0.077, 0.012],
            [e * 0.050, 0.072, 0.0],
            lying,
            0.0,
        );
    }
    w
}

/// A skein of yarn, hung from `y = 0`.
pub(crate) fn skein(coat: Coat) -> Work {
    let mut w = Work::new();
    w.rod(stock::HEMP, [0.0; 3], [0.0, -0.030, 0.0], 0.004, 0.0);
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            coat,
            [0.030, 0.150, 0.034],
            [e * 0.017, -0.098, 0.0],
            fp4(Quat::from_rotation_z(e * 0.10)),
        );
    }
    w.block(coat, [0.058, 0.024, 0.030], [0.0, -0.172, 0.0])
        .block(coat, [0.028, 0.024, 0.030], [0.0, -0.026, 0.0]);
    w
}

/// A long-case clock.
pub(crate) fn clock(kit: &Kit, h: f32) -> Work {
    let mut w = Work::new();
    w.block(kit.wood, [0.130, h * 0.24, 0.088], [0.0, h * 0.12, 0.0])
        .block(kit.wood, [0.092, h * 0.46, 0.070], [0.0, h * 0.46, 0.0])
        .block(kit.wood, [0.126, h * 0.27, 0.084], [0.0, h * 0.80, 0.0])
        .stump(
            kit.wood,
            [0.142, h * 0.09, 0.090],
            [0.0, h * 0.97, 0.0],
            UPRIGHT,
            0.55,
        )
        .block(
            stock::SHADE,
            [0.054, h * 0.36, 0.006],
            [0.0, h * 0.46, 0.036],
        )
        .drum(
            stock::BRASS,
            [0.020, 0.010],
            [0.006, h * 0.36, 0.038],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            stock::LIME,
            [0.050, 0.008],
            [0.0, h * 0.80, 0.043],
            along(Vec3::Z),
            0.0,
        )
        .bar(
            stock::SHADE,
            [0.0, h * 0.80, 0.049],
            [0.022, h * 0.80 + 0.018, 0.049],
            0.006,
        )
        .bar(
            stock::SHADE,
            [0.0, h * 0.80, 0.049],
            [-0.012, h * 0.80 + 0.036, 0.049],
            0.005,
        );
    w
}

/// A ladder-backed chair with a rush seat.
pub(crate) fn chair(kit: &Kit) -> Work {
    let mut w = Work::new();
    for x in [-0.062f32, 0.062] {
        w.block(kit.wood, [0.015, 0.260, 0.015], [x, 0.130, -0.060])
            .block(kit.wood, [0.015, 0.130, 0.015], [x, 0.065, 0.060]);
    }
    w.block(STRAW, [0.140, 0.014, 0.140], [0.0, 0.130, 0.0]);
    for y in [0.180, 0.220, 0.252] {
        w.block(kit.wood, [0.128, 0.020, 0.008], [0.0, y, -0.060]);
    }
    for z in [-0.060f32, 0.060] {
        w.block(kit.wood, [0.124, 0.010, 0.010], [0.0, 0.050, z]);
    }
    w
}

/// A mattress rolled up, with its ticking's stripes.
pub(crate) fn mattress(stripe: Coat, wide: f32) -> Work {
    let r = 0.066;
    let lying = along(Vec3::X);
    let mut w = Work::new();
    w.drum(stock::LIME, [r, wide], [0.0, r, 0.0], lying, 0.0);
    for i in 0..5 {
        let x = (i as f32 - 2.0) * wide * 0.2;
        w.drum(stripe, [r + 0.003, wide * 0.06], [x, r, 0.0], lying, 0.0);
    }
    for e in [-1.0f32, 1.0] {
        w.drum(
            stripe,
            [r * 0.55, 0.006],
            [e * wide / 2.0, r, 0.0],
            lying,
            0.0,
        )
        .drum(
            stock::HEMP,
            [r + 0.006, 0.010],
            [e * wide * 0.30, r, 0.0],
            lying,
            0.0,
        );
    }
    w
}

/// A kettle, hung by its bow from `y = 0`.
pub(crate) fn kettle(metal: Coat) -> Work {
    let mut w = Work::new();
    for e in [-1.0f32, 1.0] {
        w.bar(metal, [e * 0.036, -0.060, 0.0], [0.0, -0.002, 0.0], 0.006);
    }
    w.drum(metal, [0.048, 0.066], [0.0, -0.092, 0.0], UPRIGHT, 0.25)
        .drum(metal, [0.012, 0.012], [0.0, -0.054, 0.0], UPRIGHT, 0.0)
        .rod(
            metal,
            [0.0, -0.106, 0.036],
            [0.0, -0.068, 0.080],
            0.011,
            0.35,
        );
    w
}

/// A pan, hung by its handle from `y = 0`, its bottom to +Z.
pub(crate) fn pan(metal: Coat, r: f32) -> Work {
    let mut w = Work::new();
    w.block(metal, [0.014, r * 1.6, 0.006], [0.0, -r * 0.7, 0.0])
        .drum(
            metal,
            [r, 0.022],
            [0.0, -r * 2.3, 0.006],
            along(Vec3::Z),
            0.12,
        );
    w
}

/// A bucket with a brush in it.
pub(crate) fn bucket(kit: &Kit) -> Work {
    let mut w = Work::new();
    let over = fp4(Quat::from_rotation_x(PI));
    w.drum(kit.pale, [0.058, 0.090], [0.0, 0.045, 0.0], over, 0.22)
        .drum(stock::IRON, [0.056, 0.010], [0.0, 0.066, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::SHADE,
            [0.050, 0.004],
            [0.0, 0.089, 0.0],
            UPRIGHT,
            0.0,
        )
        .rod(
            kit.wood,
            [0.0, 0.030, 0.0],
            [0.040, 0.170, 0.016],
            0.008,
            0.0,
        );
    w
}

/// A broom, its head on the ground and its stick up.
pub(crate) fn broom(kit: &Kit, long: f32) -> Work {
    let mut w = Work::new();
    w.stump(
        STRAW,
        [0.092, 0.110, 0.034],
        [0.0, 0.055, 0.0],
        UPRIGHT,
        0.55,
    )
    .block(RED, [0.052, 0.012, 0.026], [0.0, 0.094, 0.0])
    .rod(kit.pale, [0.0, 0.090, 0.0], [0.0, long, 0.0], 0.009, 0.0);
    w
}

/// Flowers in a jug.
pub(crate) fn posy(kit: &Kit) -> Work {
    let mut w = Work::new();
    ball(&mut w, kit.cloth, [0.036, 0.066], Vec3::ZERO, 0.25);
    w.drum(
        kit.cloth,
        [0.026, 0.020],
        [0.0, 0.070, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.2,
    );
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let lean = 0.10 + 0.05 * (i % 3) as f32;
        let head = at(
            lean * 0.42 * a.cos(),
            0.150 + 0.022 * hop(i),
            lean * 0.42 * a.sin(),
        );
        w.rod(LEAF, [0.0, 0.070, 0.0], head.to_array(), 0.004, 0.0)
            .drum(
                [YOLK, RED, YOLK][i % 3],
                [0.019, 0.014],
                head.to_array(),
                along(at(a.cos() * 0.4, 1.0, a.sin() * 0.4)),
                0.0,
            );
    }
    w
}

/// A dog that sits and looks ahead, `h` at its ears.
pub(crate) fn dog(fur: Coat) -> Work {
    let white = stock::LIME;
    let mut w = Work::new();
    let back = Quat::from_rotation_x(-0.42);
    w.drum(fur, [0.050, 0.150], [0.0, 0.082, -0.008], fp4(back), 0.32)
        .drum(white, [0.032, 0.100], [0.0, 0.088, 0.024], fp4(back), 0.3);
    for e in [-1.0f32, 1.0] {
        w.rod(
            fur,
            [e * 0.024, 0.100, 0.026],
            [e * 0.026, 0.0, 0.056],
            0.013,
            0.1,
        )
        .drum(
            fur,
            [0.030, 0.034],
            [e * 0.034, 0.017, -0.012],
            UPRIGHT,
            0.2,
        )
        .block(white, [0.022, 0.016, 0.040], [e * 0.026, 0.008, 0.062])
        // Ears that flop.
        .block_turned(
            stock::SHADE,
            [0.010, 0.056, 0.030],
            [e * 0.036, 0.180, 0.010],
            fp4(Quat::from_rotation_z(e * 0.28)),
        )
        .drum(
            stock::SHADE,
            [0.005, 0.010],
            [e * 0.014, 0.200, 0.046],
            along(Vec3::Z),
            0.0,
        );
    }
    ball(&mut w, fur, [0.036, 0.062], at(0.0, 0.156, 0.014), 0.2);
    w.drum(
        white,
        [0.020, 0.044],
        [0.0, 0.180, 0.056],
        along(Vec3::Z),
        0.2,
    )
    .block(stock::SHADE, [0.014, 0.012, 0.010], [0.0, 0.190, 0.078])
    .block(RED, [0.012, 0.006, 0.024], [0.0, 0.168, 0.076])
    .drum(RED, [0.034, 0.012], [0.0, 0.150, 0.004], fp4(back), 0.0);
    let tail = [
        at(0.0, 0.030, -0.018),
        at(0.0, 0.052, -0.098),
        at(0.0, 0.102, -0.102),
    ];
    w.line(fur, &tail, 0.010);
    w
}

/// A hen, sitting.
pub(crate) fn hen(plumage: Coat) -> Work {
    let mut w = Work::new();
    w.drum(
        plumage,
        [0.048, 0.090],
        [0.0, 0.042, 0.0],
        along(at(0.0, 0.25, 1.0)),
        0.35,
    )
    .stump(
        plumage,
        [0.050, 0.070, 0.016],
        [0.0, 0.082, -0.052],
        fp4(Quat::from_rotation_x(-0.6)),
        0.0,
    )
    .rod(
        plumage,
        [0.0, 0.050, 0.030],
        [0.0, 0.104, 0.048],
        0.022,
        0.25,
    )
    .block(RED, [0.006, 0.020, 0.028], [0.0, 0.114, 0.047])
    .block(YOLK, [0.008, 0.008, 0.018], [0.0, 0.098, 0.070])
    .block(RED, [0.006, 0.014, 0.010], [0.0, 0.086, 0.064]);
    w
}

/// A parrot on its perch.
pub(crate) fn parrot() -> Work {
    let mut w = Work::new();
    let up = Quat::from_rotation_x(-0.25);
    w.drum(RED, [0.028, 0.090], [0.0, 0.055, 0.0], fp4(up), 0.2)
        .block_turned(
            BLUE,
            [0.018, 0.130, 0.012],
            [0.0, -0.010, -0.036],
            fp4(Quat::from_rotation_x(0.18)),
        );
    ball(&mut w, RED, [0.026, 0.042], at(0.0, 0.090, -0.008), 0.2);
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            LEAF,
            [0.012, 0.086, 0.036],
            [e * 0.027, 0.046, -0.010],
            fp4(up),
        )
        .drum(
            stock::LIME,
            [0.009, 0.010],
            [e * 0.020, 0.112, 0.004],
            along(Vec3::X),
            0.0,
        );
    }
    w.block(YOLK, [0.012, 0.022, 0.022], [0.0, 0.106, 0.022]);
    w
}

/// A spoked ring in the plane of X and Y: a ship's wheel, `r` across half,
/// with its handles.
pub(crate) fn ships_wheel(wood: Coat, metal: Coat, r: f32) -> Work {
    let mut w = Work::new();
    w.annulus(wood, [r * 0.74, r * 0.16, 0.024], 12, 0.0);
    let mut spoke = Work::new();
    spoke.rod(wood, [0.0, 0.0, 0.0], [0.0, r, 0.0], r * 0.05, 0.0);
    w.dialled(&spoke, 8)
        .coin(metal, [r * 0.20, 0.034], [0.0; 3])
        .annulus(metal, [r * 0.74, r * 0.04, 0.032], 12, 0.0);
    w
}

/// A puppet on its strings, hung from `y = 0`: the king, or his crocodile.
pub(crate) fn marionette(king_of: bool) -> Work {
    let mut w = Work::new();
    w.block(stock::HEMP, [0.090, 0.010, 0.012], [0.0, 0.0, 0.0]);
    for e in [-1.0f32, 1.0] {
        w.rod(
            stock::HEMP,
            [e * 0.036, 0.0, 0.0],
            [e * 0.010, -0.090, 0.004],
            0.003,
            0.0,
        );
    }
    let (one, foot) = if king_of {
        (king(), -0.205)
    } else {
        (crocodile(), -0.200)
    };
    w.put(&one, at(0.0, foot, 0.0), Quat::IDENTITY);
    w
}

/// A book satchel, hung by its strap from `y = 0`.
pub(crate) fn satchel(hide: Coat) -> Work {
    let mut w = Work::new();
    for e in [-1.0f32, 1.0] {
        w.bar(hide, [e * 0.050, -0.090, 0.0], [0.0, 0.0, 0.0], 0.008);
    }
    w.block(hide, [0.116, 0.092, 0.040], [0.0, -0.130, 0.0])
        .block(hide.shade(0.7), [0.120, 0.052, 0.048], [0.0, -0.110, 0.0])
        .block(stock::BRASS, [0.016, 0.018, 0.054], [0.0, -0.138, 0.0]);
    w
}

/// A strap with three horse brasses on it, hung from `y = 0`.
pub(crate) fn brasses(hide: Coat) -> Work {
    let mut w = Work::new();
    w.block(hide, [0.034, 0.200, 0.008], [0.0, -0.100, 0.0]);
    for i in 0..3 {
        let y = -0.040 - 0.060 * i as f32;
        w.drum(
            stock::BRASS,
            [0.024, 0.014],
            [0.0, y, 0.0],
            along(Vec3::Z),
            0.0,
        );
    }
    w
}

/// A tall milk churn.
pub(crate) fn churn(metal: Coat) -> Work {
    let mut w = Work::new();
    w.drum(metal, [0.054, 0.120], [0.0, 0.060, 0.0], UPRIGHT, 0.0)
        .drum(metal, [0.054, 0.040], [0.0, 0.138, 0.0], UPRIGHT, 0.42)
        .drum(
            metal,
            [0.038, 0.030],
            [0.0, 0.170, 0.0],
            fp4(Quat::from_rotation_x(PI)),
            0.2,
        )
        .drum(metal, [0.057, 0.008], [0.0, 0.030, 0.0], UPRIGHT, 0.0);
    for e in [-1.0f32, 1.0] {
        w.block(metal, [0.012, 0.040, 0.016], [e * 0.052, 0.140, 0.0]);
    }
    w
}

/// A sheet cut to the points `rim`, which lie in one plane that looks `out`;
/// the pen's own Y runs `way`, along which a laid coat's boards run.
pub(crate) fn pane(w: &mut Work, coat: Coat, rim: &[Vec3], way: Vec3, out: Vec3) {
    let turn = super::faced(way, out);
    let q = Quat::from_array(turn.0);
    let mut outline: Vec<[f32; 2]> = rim
        .iter()
        .map(|p| {
            let d = q.inverse() * (*p - rim[0]);
            [d.x, d.y]
        })
        .collect();
    let n = outline.len();
    let area: f32 = (0..n)
        .map(|i| {
            let ([a, b], [c, d]) = (outline[i], outline[(i + 1) % n]);
            a * d - c * b
        })
        .sum();
    if area < 0.0 {
        outline.reverse();
    }
    w.sheet_turned(coat, &outline, rim[0].to_array(), turn);
}

/// An amphora standing in an iron ring, `h` high.
pub(crate) fn amphora(clay: Coat, band: Coat, h: f32) -> Work {
    let mut w = Work::new();
    let over = fp4(Quat::from_rotation_x(PI));
    let r = h * 0.24;
    w.drum(
        stock::IRON,
        [r * 0.62, h * 0.06],
        [0.0, h * 0.03, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(clay, [r, h * 0.50], [0.0, h * 0.27, 0.0], over, 0.62)
    .drum(clay, [r, h * 0.24], [0.0, h * 0.64, 0.0], UPRIGHT, 0.58)
    .drum(
        clay,
        [r * 0.42, h * 0.20],
        [0.0, h * 0.84, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        clay,
        [r * 0.62, h * 0.05],
        [0.0, h * 0.955, 0.0],
        UPRIGHT,
        0.0,
    )
    .drum(
        band,
        [r * 1.03, h * 0.07],
        [0.0, h * 0.50, 0.0],
        UPRIGHT,
        0.0,
    );
    for e in [-1.0f32, 1.0] {
        let run = [
            at(e * r * 0.40, h * 0.90, 0.0),
            at(e * r * 0.95, h * 0.86, 0.0),
            at(e * r * 0.86, h * 0.62, 0.0),
        ];
        w.line(clay, &run, h * 0.028);
    }
    w
}

/// A raven that has sat down.
pub(crate) fn raven() -> Work {
    let black = stock::SHADE;
    let mut w = Work::new();
    let lean = Quat::from_rotation_x(0.95);
    w.drum(black, [0.030, 0.100], [0.0, 0.056, 0.0], fp4(lean), 0.3)
        .stump(
            black,
            [0.034, 0.090, 0.012],
            [0.0, 0.030, -0.070],
            fp4(Quat::from_rotation_x(-1.9)),
            0.0,
        )
        .drum(
            black,
            [0.022, 0.044],
            [0.0, 0.094, 0.040],
            along(Vec3::Z),
            0.2,
        )
        .stump(
            stock::IRON,
            [0.012, 0.040, 0.014],
            [0.0, 0.092, 0.078],
            along(Vec3::Z),
            0.6,
        );
    for e in [-1.0f32, 1.0] {
        w.rod(
            stock::IRON,
            [e * 0.012, 0.0, 0.004],
            [e * 0.012, 0.036, 0.0],
            0.004,
            0.0,
        )
        .drum(
            YOLK,
            [0.005, 0.006],
            [e * 0.019, 0.100, 0.050],
            along(Vec3::X),
            0.0,
        );
    }
    w
}

/// The bare skull of a steer, looking along +Z, its brow at the origin.
pub(crate) fn steer_skull() -> Work {
    let bone = stock::LIME;
    let mut w = Work::new();
    w.stump(
        bone,
        [0.094, 0.150, 0.040],
        [0.0, -0.050, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.52,
    )
    .block(bone, [0.110, 0.034, 0.044], [0.0, 0.012, 0.0]);
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::SHADE,
            [0.013, 0.050],
            [e * 0.028, -0.020, 0.0],
            along(Vec3::Z),
            0.0,
        )
        .cane(
            bone,
            &[
                [e * 0.050, 0.014, 0.0, 0.016],
                [e * 0.118, 0.020, 0.004, 0.014],
                [e * 0.160, 0.062, 0.010, 0.010],
                [e * 0.170, 0.108, 0.014, 0.004],
            ],
        );
    }
    w
}

/// Goggles for a [`dog`], in the dog's own place.
pub(crate) fn goggles(rim: Coat) -> Work {
    let mut w = Work::new();
    for e in [-1.0f32, 1.0] {
        w.drum(
            rim,
            [0.019, 0.016],
            [e * 0.018, 0.202, 0.046],
            along(Vec3::Z),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.014, 0.020],
            [e * 0.018, 0.202, 0.047],
            along(Vec3::Z),
            0.0,
        );
    }
    w.drum(rim, [0.0375, 0.012], [0.0, 0.200, 0.014], UPRIGHT, 0.0);
    w
}

/// A bear that sits and has seen better days, 0.24 high.
pub(crate) fn bear(fur: Coat) -> Work {
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    ball(&mut w, fur, [0.056, 0.120], Vec3::ZERO, 0.35);
    ball(&mut w, fur, [0.048, 0.086], at(0.0, 0.112, 0.004), 0.3);
    w.drum(stock::LIME, [0.034, 0.012], [0.0, 0.062, 0.050], ahead, 0.3)
        .drum(
            stock::LIME,
            [0.022, 0.028],
            [0.0, 0.146, 0.048],
            ahead,
            0.25,
        )
        .block(stock::SHADE, [0.014, 0.010, 0.010], [0.0, 0.152, 0.062])
        // Patched where the stuffing came out.
        .block_turned(
            RED,
            [0.030, 0.026, 0.008],
            [-0.026, 0.090, 0.046],
            fp4(Quat::from_rotation_z(0.3)),
        );
    for e in [-1.0f32, 1.0] {
        w.rod(
            fur,
            [e * 0.030, 0.026, 0.020],
            [e * 0.050, 0.022, 0.092],
            0.024,
            0.0,
        )
        .rod(
            fur,
            [e * 0.044, 0.098, 0.006],
            [e * 0.078, 0.050, 0.036],
            0.018,
            0.0,
        )
        .drum(fur, [0.020, 0.012], [e * 0.038, 0.192, 0.000], ahead, 0.0)
        .drum(
            stock::SHADE,
            [0.006, 0.010],
            [e * 0.018, 0.166, 0.044],
            ahead,
            0.0,
        );
    }
    w
}

/// A garden gnome, 0.34 to the tip of the hat.
pub(crate) fn gnome() -> Work {
    let mut w = Work::new();
    const SKIN: Coat = Coat::new([0.72, 0.42, 0.28], 0.80);
    let ahead = along(Vec3::Z);
    ball(&mut w, BLUE, [0.062, 0.140], at(0.0, 0.012, 0.0), 0.3);
    w.drum(SKIN, [0.044, 0.050], [0.0, 0.168, 0.0], UPRIGHT, 0.0)
        .drum(RED, [0.054, 0.150], [0.0, 0.262, -0.004], UPRIGHT, 0.94)
        .drum(RED, [0.057, 0.014], [0.0, 0.190, 0.0], UPRIGHT, 0.0)
        .drum(SKIN, [0.012, 0.022], [0.0, 0.166, 0.048], ahead, 0.2)
        // The beard, to the belt.
        .stump(
            stock::LIME,
            [0.080, 0.100, 0.034],
            [0.0, 0.108, 0.044],
            fp4(Quat::from_rotation_x(PI)),
            0.75,
        )
        .drum(
            stock::SHADE,
            [0.064, 0.014],
            [0.0, 0.058, 0.0],
            UPRIGHT,
            0.0,
        );
    for e in [-1.0f32, 1.0] {
        w.block(
            stock::SHADE,
            [0.034, 0.024, 0.062],
            [e * 0.028, 0.012, 0.030],
        )
        .rod(
            BLUE,
            [e * 0.052, 0.128, 0.006],
            [e * 0.056, 0.066, 0.046],
            0.017,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.005, 0.010],
            [e * 0.017, 0.180, 0.042],
            ahead,
            0.0,
        );
    }
    w
}

/// The skull of something very large and long dead, 0.62 from nape to snout,
/// looking along +Z with its teeth in.
pub(crate) fn great_skull() -> Work {
    let bone = stock::LIME;
    let old = stock::HEMP;
    let mut w = Work::new();
    // The jaw, a little open.
    let mut jaw = Work::new();
    for e in [-1.0f32, 1.0] {
        jaw.bar(bone, [e * 0.094, 0.0, 0.0], [e * 0.056, 0.0, 0.470], 0.036);
    }
    jaw.block(bone, [0.140, 0.036, 0.050], [0.0, 0.0, 0.462])
        .block(old, [0.120, 0.014, 0.330], [0.0, -0.006, 0.260]);
    w.put(&jaw, at(0.0, 0.022, 0.070), turned(0.0));
    // The brain-case, the cheeks and the snout.
    w.stump(
        bone,
        [0.230, 0.150, 0.180],
        at(0.0, 0.200, 0.080).to_array(),
        UPRIGHT,
        0.28,
    )
    .stump(
        bone,
        [0.180, 0.400, 0.150],
        [0.0, 0.160, 0.350],
        along(at(0.0, -0.08, 1.0)),
        0.30,
    );
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::SHADE,
            [0.036, 0.012],
            [e * 0.098, 0.212, 0.120],
            along(at(e, 0.28, 0.10)),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.022, 0.012],
            [e * 0.080, 0.190, 0.250],
            along(at(e, 0.12, 0.20)),
            0.0,
        )
        // A brow, which is what makes it cross.
        .bar(
            bone,
            [e * 0.090, 0.262, 0.030],
            [e * 0.092, 0.248, 0.190],
            0.030,
        )
        .drum(
            stock::SHADE,
            [0.012, 0.010],
            [e * 0.034, 0.196, 0.524],
            along(at(e * 0.4, 0.5, 0.6)),
            0.0,
        )
        .bar(
            bone,
            [e * 0.104, 0.160, 0.050],
            [e * 0.094, 0.030, 0.072],
            0.034,
        );
        for i in 0..6 {
            let t = i as f32 / 5.0;
            let (x, z) = (e * (0.084 - 0.024 * t), 0.220 + 0.310 * t);
            let long = 0.046 + 0.022 * hop(i);
            w.stump(
                bone,
                [0.020, long, 0.026],
                [x, 0.096 - long * 0.30, z],
                fp4(Quat::from_rotation_x(PI)),
                0.8,
            );
            if i % 2 == 0 {
                w.stump(
                    bone,
                    [0.016, 0.036, 0.022],
                    [x * 0.92, 0.052, z + 0.028 - 0.02 * t],
                    UPRIGHT,
                    0.8,
                );
            }
        }
    }
    w
}

/// A bone with its two knuckles, along Z, `long`.
pub(crate) fn thigh(long: f32) -> Work {
    let bone = stock::LIME;
    let mut w = Work::new();
    let r = long * 0.055;
    let e = long / 2.0 - r;
    w.rod(bone, [0.0, r, -e], [0.0, r, e], r, 0.0);
    for z in [-1.0f32, 1.0] {
        for x in [-1.0f32, 1.0] {
            ball(
                &mut w,
                bone,
                [r * 1.25, r * 2.3],
                at(x * r * 0.9, -r * 0.1, z * e),
                0.35,
            );
        }
    }
    w
}

/// An egg in a nest of straw, spotted, and cracked: somebody is looking out.
pub(crate) fn egg() -> Work {
    let shell = Coat::new([0.60, 0.72, 0.58], 0.60);
    let baby = Coat::new([0.30, 0.52, 0.14], 0.75);
    let mut w = Work::new();
    for i in 0..7 {
        let a = TAU * i as f32 / 7.0;
        w.block_turned(
            STRAW,
            [0.024, 0.030, 0.100],
            [0.070 * a.cos(), 0.014, 0.070 * a.sin()],
            fp4(Quat::from_rotation_y(-a) * Quat::from_rotation_z(0.25)),
        );
    }
    let up = fp4(Quat::from_rotation_x(PI));
    w.drum(shell, [0.070, 0.060], [0.0, 0.040, 0.0], up, 0.35)
        .drum(shell, [0.070, 0.070], [0.0, 0.105, 0.0], UPRIGHT, 0.12);
    // The broken rim.
    for i in 0..8 {
        let a = TAU * (i as f32 + 0.5) / 8.0;
        w.stump(
            shell,
            [0.046, 0.030, 0.008],
            [0.059 * a.cos(), 0.150, 0.059 * a.sin()],
            fp4(Quat::from_rotation_y(FRAC_PI_2 - a)),
            0.85,
        );
    }
    for i in 0..5 {
        let a = i as f32 * 2.4;
        w.drum(
            LEAF,
            [0.014, 0.010],
            [0.067 * a.cos(), 0.060 + 0.018 * i as f32, 0.067 * a.sin()],
            along(at(a.cos(), 0.1, a.sin())),
            0.0,
        );
    }
    // Who looks out, with a bit of the shell for a hat.
    ball(&mut w, baby, [0.042, 0.080], at(0.0, 0.130, 0.004), 0.25);
    w.stump(
        baby,
        [0.050, 0.030, 0.060],
        [0.0, 0.164, 0.044],
        UPRIGHT,
        0.2,
    )
    .drum(shell, [0.040, 0.030], [0.0, 0.218, 0.0], UPRIGHT, 0.5);
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::LIME,
            [0.013, 0.014],
            [e * 0.028, 0.188, 0.030],
            along(at(e * 0.6, 0.2, 1.0)),
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.007, 0.018],
            [e * 0.028, 0.188, 0.031],
            along(at(e * 0.6, 0.2, 1.0)),
            0.0,
        );
    }
    w
}

/// A swimming ring that is a flamingo, `r` across half, looking along +Z.
pub(crate) fn flamingo(r: f32) -> Work {
    const PINK: Coat = Coat::new([0.92, 0.30, 0.42], 0.45);
    let mut w = Work::new();
    let (thick, n) = (r * 0.27, 12);
    let mut link = Work::new();
    let half = r * 0.75 * (PI / n as f32).tan() * 1.12;
    link.rod(
        PINK,
        [-half, thick, r * 0.75],
        [half, thick, r * 0.75],
        thick,
        0.0,
    );
    w.round(&link, n, 0.0);
    // The neck, up and over, and the bill down.
    let k = r / 0.24;
    let neck = [
        at(0.0, 0.080, 0.190),
        at(0.0, 0.170, 0.250),
        at(0.0, 0.270, 0.240),
        at(0.0, 0.335, 0.215),
        at(0.0, 0.365, 0.250),
    ]
    .map(|p| p * k);
    w.line(PINK, &neck, 0.034 * k);
    ball(
        &mut w,
        PINK,
        [0.048 * k, 0.086 * k],
        neck[4] - Vec3::Y * 0.040 * k,
        0.3,
    );
    let bill = neck[4] + at(0.0, 0.004, 0.030) * k;
    w.rod(
        stock::LIME,
        bill.to_array(),
        (bill + at(0.0, -0.010, 0.050) * k).to_array(),
        0.022 * k,
        0.2,
    )
    .rod(
        stock::SHADE,
        (bill + at(0.0, -0.008, 0.044) * k).to_array(),
        (bill + at(0.0, -0.056, 0.068) * k).to_array(),
        0.018 * k,
        0.6,
    );
    for e in [-1.0f32, 1.0] {
        w.drum(
            stock::SHADE,
            [0.008 * k, 0.012 * k],
            (neck[4] + at(e * 0.043, 0.014, 0.014) * k).to_array(),
            along(Vec3::X),
            0.0,
        )
        // A wing on either side of the ring.
        .stump(
            PINK,
            [0.030 * k, 0.110 * k, 0.170 * k],
            [e * r * 0.92, 0.120 * k, -0.030 * k],
            fp4(Quat::from_rotation_z(-e * 0.30)),
            0.45,
        );
    }
    w
}

/// A cool box with two necks and a melon sticking out of it.
pub(crate) fn cool_box(paint: Coat) -> Work {
    let mut w = Work::new();
    w.block(paint, [0.190, 0.110, 0.130], [0.0, 0.055, 0.0])
        .block(stock::LIME, [0.196, 0.030, 0.136], [0.0, 0.110, 0.0])
        .block(stock::SHADE, [0.170, 0.006, 0.110], [0.0, 0.124, 0.0])
        // The lid stands open behind.
        .block_turned(
            stock::LIME,
            [0.196, 0.100, 0.014],
            [0.0, 0.166, -0.086],
            fp4(Quat::from_rotation_x(-0.35)),
        );
    for (x, h, coat) in [(-0.055f32, 0.110f32, LEAF), (-0.020, 0.090, PUMPKIN)] {
        w.drum(
            coat,
            [0.016, h * 0.7],
            [x, 0.110 + h * 0.35, 0.018],
            UPRIGHT,
            0.0,
        )
        .drum(
            coat,
            [0.016, h * 0.4],
            [x, 0.110 + h * 0.90, 0.018],
            UPRIGHT,
            0.6,
        );
    }
    // A slice of melon.
    for (r, z, coat) in [(0.052f32, 0.0f32, LEAF), (0.044, 0.002, RED)] {
        w.drum(
            coat,
            [r, 0.024 + 2.0 * z],
            [0.050, 0.130, 0.010],
            along(Vec3::Z),
            0.0,
        );
    }
    w
}

/// A ball with coloured gores, `r` across half, hung from `y = 0` by a cord.
pub(crate) fn ball_in_net(r: f32) -> Work {
    let mut w = Work::new();
    w.rod(stock::HEMP, [0.0, 0.0, 0.0], [0.0, -0.050, 0.0], 0.004, 0.0);
    let mid = -0.046 - r;
    for i in 0..3 {
        // Three drums across one another, each in its own colour.
        let turn = Quat::from_rotation_y(PI * i as f32 / 3.0) * Quat::from_rotation_z(FRAC_PI_2);
        let coat = [YOLK, RED, stock::LIME][i];
        for flip in [0.0f32, PI] {
            let q = turn * Quat::from_rotation_x(flip);
            w.drum(
                coat,
                [r, r * 0.80],
                (at(0.0, mid, 0.0) + q * Vec3::Y * r * 0.40).to_array(),
                fp4(q),
                0.45,
            );
        }
    }
    w
}

/// Two dice, hung on a cord from `y = 0`, their spots on.
pub(crate) fn dice(coat: Coat) -> Work {
    let mut w = Work::new();
    for (x, y, turn) in [(-0.026f32, -0.110f32, 0.3f32), (0.030, -0.145, -0.5)] {
        let mut die = Work::new();
        let s = 0.052;
        die.block(coat, [s, s, s], [0.0; 3]);
        for face in 0..4 {
            let q = turned(FRAC_PI_2 * face as f32);
            for (a, b) in [(-1.0f32, 1.0f32), (0.0, 0.0), (1.0, -1.0)] {
                let p = q * at(a * s * 0.27, b * s * 0.27, s * 0.5);
                die.block_turned(stock::SHADE, [0.010, 0.010, 0.004], p.to_array(), fp4(q));
            }
        }
        w.rod(
            stock::HEMP,
            [0.0, 0.0, 0.0],
            [x, y + 0.02, 0.0],
            0.0035,
            0.0,
        )
        .put(&die, at(x, y, 0.0), turned(turn));
    }
    w
}

/// A tent rolled up in its two straps, along X, `wide`.
pub(crate) fn roll(cloth: Coat, strap: Coat, wide: f32, r: f32) -> Work {
    let mut w = Work::new();
    let side = along(Vec3::X);
    w.drum(cloth, [r, wide], [0.0, r, 0.0], side, 0.0)
        .drum(
            cloth.shade(0.55),
            [r * 0.62, wide + 0.006],
            [0.0, r, 0.0],
            side,
            0.0,
        )
        .drum(cloth, [r * 0.34, wide + 0.012], [0.0, r, 0.0], side, 0.0);
    for x in [-0.30f32, 0.30] {
        w.drum(strap, [r * 1.05, 0.020], [x * wide, r, 0.0], side, 0.0);
    }
    w
}

/// A digger's sieve, hung by its rim from `y = 0`, its mesh to +Z.
pub(crate) fn sieve(wood: Coat) -> Work {
    let mut w = Work::new();
    let r = 0.080;
    let mut hung = Work::new();
    hung.annulus(wood, [r, 0.014, 0.034], 12, 0.0);
    for i in -2i32..=2 {
        let t = i as f32 * 0.030;
        let half = (r * r - t * t).sqrt();
        hung.block(stock::IRON, [0.004, 2.0 * half, 0.004], [t, 0.0, 0.0])
            .block(stock::IRON, [2.0 * half, 0.004, 0.004], [0.0, t, 0.001]);
    }
    w.rod(stock::HEMP, [0.0; 3], [0.0, -0.036, 0.0], 0.004, 0.0)
        .put(&hung, at(0.0, -0.030 - r, 0.0), Quat::IDENTITY);
    w
}

/// A sheet cut to `rim` at `z`, whichever way round it was written.
pub(crate) fn cut(w: &mut Work, coat: Coat, rim: &[[f32; 2]], z: f32) {
    let n = rim.len();
    let area: f32 = (0..n)
        .map(|i| {
            let ([a, b], [c, d]) = (rim[i], rim[(i + 1) % n]);
            a * d - c * b
        })
        .sum();
    let mut rim = rim.to_vec();
    if area < 0.0 {
        rim.reverse();
    }
    w.sheet(coat, &rim, z);
}

const CRUST: Coat = Coat::new([0.66, 0.36, 0.12], 0.80);
const CHINA: Coat = Coat::new([0.16, 0.34, 0.50], 0.35);

/// A basket of long loaves, 0.34 to their tips.
pub(crate) fn baguettes(kit: &Kit) -> Work {
    let mut w = Work::new();
    w.drum(
        kit.wood,
        [0.086, 0.150],
        [0.0, 0.075, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.22,
    );
    for y in [0.046f32, 0.100, 0.146] {
        w.drum(
            STRAW,
            [0.074 + 0.10 * y, 0.016],
            [0.0, y, 0.0],
            UPRIGHT,
            0.0,
        );
    }
    for i in 0..7 {
        let a = i as f32 * 2.4;
        let out = if i == 0 { 0.0 } else { 0.044 };
        let foot = at(out * a.cos(), 0.060, out * a.sin());
        let head = foot * 1.9 + at(0.0, 0.150 + 0.045 * hop(i), 0.0);
        w.rod(CRUST, foot.to_array(), head.to_array(), 0.021, 0.12);
        for t in [0.62f32, 0.84] {
            let p = foot.lerp(head, t);
            w.drum(
                kit.cloth,
                [0.0218, 0.008],
                p.to_array(),
                along(head - foot + at(0.05, 0.0, 0.03)),
                0.0,
            );
        }
    }
    w
}

/// A tray of round loaves, `wide` along X.
pub(crate) fn tray(kit: &Kit, wide: f32) -> Work {
    let mut w = Work::new();
    w.block(kit.wood, [wide, 0.034, 0.130], [0.0, 0.017, 0.0]);
    let n = (wide / 0.090).floor().max(1.0) as usize;
    let mut one = Work::new();
    ball(&mut one, CRUST, [0.044, 0.062], Vec3::ZERO, 0.4);
    one.block(kit.cloth, [0.050, 0.006, 0.008], [0.0, 0.060, 0.0])
        .block(kit.cloth, [0.008, 0.007, 0.050], [0.0, 0.060, 0.0]);
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * wide * 0.96;
        w.put(&one, at(x, 0.028, 0.006 * hop(i)), turned(i as f32));
    }
    w
}

/// A straw hive with its door to +Z, and three who live there.
pub(crate) fn hive() -> Work {
    let mut w = Work::new();
    w.block(CRUST.shade(0.55), [0.210, 0.024, 0.210], [0.0, 0.012, 0.0]);
    for (i, r) in [0.090f32, 0.098, 0.096, 0.086, 0.068, 0.040]
        .into_iter()
        .enumerate()
    {
        let coat = if i % 2 == 0 { STRAW } else { STRAW.shade(1.3) };
        w.drum(
            coat,
            [r, 0.038],
            [0.0, 0.040 + 0.034 * i as f32, 0.0],
            UPRIGHT,
            0.12,
        );
    }
    w.block(stock::SHADE, [0.040, 0.030, 0.012], [0.0, 0.038, 0.094]);
    for (x, y, z) in [
        (0.032f32, 0.090f32, 0.091f32),
        (-0.042, 0.140, 0.074),
        (0.010, 0.016, 0.100),
    ] {
        w.put(&bee(), at(x, y, z), turned(x * 20.0));
    }
    w
}

/// A bee the size of a thumb, looking along +Z: from where one stands, no
/// smaller one would be seen.
pub(crate) fn bee() -> Work {
    let mut w = Work::new();
    let ahead = along(Vec3::Z);
    w.drum(YOLK, [0.010, 0.030], [0.0, 0.010, 0.0], ahead, 0.15)
        .drum(
            stock::SHADE,
            [0.0108, 0.006],
            [0.0, 0.010, 0.004],
            ahead,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.0108, 0.006],
            [0.0, 0.010, -0.008],
            ahead,
            0.0,
        )
        .drum(
            stock::SHADE,
            [0.008, 0.008],
            [0.0, 0.010, 0.018],
            ahead,
            0.0,
        );
    for e in [-1.0f32, 1.0] {
        w.block_turned(
            stock::LIME,
            [0.024, 0.003, 0.012],
            [e * 0.012, 0.021, 0.0],
            fp4(Quat::from_rotation_z(e * 0.4)),
        );
    }
    w
}

/// A jar of honey under its cloth.
pub(crate) fn jar(cloth: Coat) -> Work {
    let mut w = Work::new();
    w.drum(YOLK, [0.030, 0.066], [0.0, 0.033, 0.0], UPRIGHT, 0.0)
        .drum(
            stock::LIME,
            [0.0308, 0.026],
            [0.0, 0.030, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(cloth, [0.036, 0.020], [0.0, 0.070, 0.0], UPRIGHT, 0.35);
    w
}

/// A sunflower in a tub, `h` high, its face to +Z.
pub(crate) fn sunflower(tub: Coat, h: f32) -> Work {
    let mut w = Work::new();
    w.drum(
        tub,
        [0.050, 0.080],
        [0.0, 0.040, 0.0],
        fp4(Quat::from_rotation_x(PI)),
        0.25,
    )
    .drum(
        stock::SHADE,
        [0.044, 0.004],
        [0.0, 0.080, 0.0],
        UPRIGHT,
        0.0,
    )
    .rod(LEAF, [0.0, 0.070, 0.0], [0.0, h - 0.060, 0.0], 0.009, 0.2);
    for (i, t) in [0.40f32, 0.58, 0.74].into_iter().enumerate() {
        let e = if i % 2 == 0 { 1.0 } else { -1.0 };
        w.block_turned(
            LEAF,
            [0.080, 0.006, 0.046],
            [e * 0.036, h * t, 0.0],
            fp4(Quat::from_rotation_z(e * 0.45)),
        );
    }
    let mut petal = Work::new();
    petal.sheet(
        YOLK,
        &[
            [-0.012, 0.024],
            [0.012, 0.024],
            [0.014, 0.050],
            [0.0, 0.070],
            [-0.014, 0.050],
        ],
        0.0,
    );
    let mut head = Work::new();
    head.dialled(&petal, 11).drum(
        CRUST.shade(0.35),
        [0.034, 0.016],
        [0.0, 0.0, 0.004],
        along(Vec3::Z),
        0.2,
    );
    w.put(
        &head,
        at(0.0, h - 0.060, 0.008),
        Quat::from_rotation_x(-0.30),
    );
    w
}

/// A box of flowers, `wide` along X.
pub(crate) fn flower_box(wood: Coat, wide: f32) -> Work {
    let mut w = Work::new();
    w.block(wood, [wide, 0.080, 0.110], [0.0, 0.040, 0.0])
        .block(LEAF, [wide * 0.94, 0.040, 0.100], [0.0, 0.092, 0.0]);
    let n = (wide / 0.055).floor().max(1.0) as usize;
    for i in 0..n {
        let x = ((i as f32 + 0.5) / n as f32 - 0.5) * wide * 0.94;
        let z = 0.030 * (i as f32 * 2.1).sin();
        let y = 0.120 + 0.022 * hop(i);
        w.drum(
            [RED, YOLK, stock::LIME][i % 3],
            [0.025, 0.022],
            [x, y, z],
            along(at(0.0, 1.0, 0.4)),
            0.35,
        )
        .drum(LEAF, [0.010, 0.030], [x, y - 0.018, z], UPRIGHT, 0.0);
    }
    w
}

/// Tea for two on a round table under a striped parasol, `h` to its point.
pub(crate) fn tea(h: f32, [cloth, stripe]: [Coat; 2]) -> Work {
    let mut w = Work::new();
    let top = 0.110;
    w.rod(stock::LIME, [0.0, 0.0, 0.0], [0.0, h, 0.0], 0.009, 0.0)
        .drum(stock::LIME, [0.150, 0.014], [0.0, top, 0.0], UPRIGHT, 0.0)
        .drum(
            stripe,
            [0.153, 0.020],
            [0.0, top - 0.006, 0.0],
            UPRIGHT,
            0.0,
        )
        .drum(stock::LIME, [0.060, 0.012], [0.0, 0.006, 0.0], UPRIGHT, 0.0);
    // The pot, with its spout and its handle.
    let mut pot = Work::new();
    ball(&mut pot, CHINA, [0.046, 0.072], Vec3::ZERO, 0.3);
    pot.rod(CHINA, [0.034, 0.026, 0.0], [0.078, 0.064, 0.0], 0.011, 0.35)
        .drum(CHINA, [0.022, 0.012], [0.0, 0.074, 0.0], UPRIGHT, 0.4)
        .drum(YOLK, [0.008, 0.014], [0.0, 0.086, 0.0], UPRIGHT, 0.0);
    let bow = [
        at(-0.036, 0.056, 0.0),
        at(-0.070, 0.052, 0.0),
        at(-0.070, 0.022, 0.0),
        at(-0.036, 0.016, 0.0),
    ];
    pot.line(CHINA, &bow, 0.006);
    w.put(&pot, at(0.020, top + 0.006, 0.074), turned(-0.5));
    for (x, z) in [(-0.086f32, 0.052f32), (0.082, -0.050)] {
        w.drum(CHINA, [0.028, 0.006], [x, top + 0.010, z], UPRIGHT, 0.0)
            .drum(
                CHINA,
                [0.019, 0.026],
                [x, top + 0.022, z],
                fp4(Quat::from_rotation_x(PI)),
                0.3,
            );
    }
    // A cake with one slice gone.
    w.drum(
        CRUST,
        [0.044, 0.034],
        [-0.040, top + 0.022, -0.070],
        UPRIGHT,
        0.0,
    )
    .drum(
        stock::LIME,
        [0.045, 0.012],
        [-0.040, top + 0.040, -0.070],
        UPRIGHT,
        0.0,
    )
    .drum(
        RED,
        [0.009, 0.012],
        [-0.040, top + 0.052, -0.070],
        UPRIGHT,
        0.0,
    );
    w.put(
        &parasol(0.250, [cloth, stripe]),
        at(0.0, h, 0.0),
        Quat::IDENTITY,
    );
    w
}

/// The cloth of a parasol, `r` across half, its point at the origin.
pub(crate) fn parasol(r: f32, coats: [Coat; 2]) -> Work {
    let mut w = Work::new();
    let n = 10;
    let half = r * (PI / n as f32).tan();
    let drop = r * 0.42;
    for (i, coat) in coats.into_iter().enumerate() {
        let mut gore = Work::new();
        let out = at(0.0, r, drop).normalize();
        pane(
            &mut gore,
            coat,
            &[at(0.0, 0.0, 0.0), at(-half, -drop, r), at(half, -drop, r)],
            at(0.0, drop, -r),
            out,
        );
        gore.sheet(
            coat,
            &[
                [-half, -drop + 0.002],
                [-half * 0.55, -drop - r * 0.13],
                [half * 0.55, -drop - r * 0.13],
                [half, -drop + 0.002],
            ],
            r - 0.001,
        );
        w.round(&gore, n / 2, TAU * i as f32 / n as f32);
    }
    w.drum(coats[1], [0.014, 0.024], [0.0, 0.004, 0.0], UPRIGHT, 0.5);
    w
}

/// A baker's hat, for whatever has a head: `r` across half at the band.
pub(crate) fn bakers_hat(r: f32) -> Work {
    let mut w = Work::new();
    let white = stock::LIME;
    w.drum(white, [r, r * 0.9], [0.0, r * 0.45, 0.0], UPRIGHT, 0.0);
    for i in 0..6 {
        let a = TAU * i as f32 / 6.0;
        ball(
            &mut w,
            white,
            [r * 0.60, r * 0.95],
            at(
                r * 0.72 * a.cos(),
                r * (0.80 + 0.10 * hop(i)),
                r * 0.72 * a.sin(),
            ),
            0.45,
        );
    }
    ball(
        &mut w,
        white,
        [r * 0.80, r * 1.10],
        at(0.0, r * 1.00, 0.0),
        0.45,
    );
    w
}

/// A straw hat with a ribbon, `r` across half at the brim.
pub(crate) fn straw_hat(r: f32, ribbon: Coat) -> Work {
    let mut w = Work::new();
    w.drum(STRAW, [r, r * 0.09], [0.0, r * 0.045, 0.0], UPRIGHT, 0.10)
        .drum(
            STRAW.shade(1.2),
            [r * 0.56, r * 0.52],
            [0.0, r * 0.30, 0.0],
            UPRIGHT,
            0.18,
        )
        .drum(
            ribbon,
            [r * 0.575, r * 0.14],
            [0.0, r * 0.15, 0.0],
            UPRIGHT,
            0.0,
        );
    w.put(&bee(), at(r * 0.30, r * 0.56, r * 0.20), turned(0.6));
    w
}

/// A bag of sand, `wide` along X, a little fatter in the middle.
pub(crate) fn sandbag(cloth: Coat, wide: f32) -> Work {
    let mut w = Work::new();
    let side = along(Vec3::X);
    w.block(cloth, [wide * 0.80, 0.066, 0.110], [0.0, 0.036, 0.0]);
    for e in [-1.0f32, 1.0] {
        w.stump(
            cloth,
            [0.064, wide * 0.16, 0.106],
            [e * wide * 0.44, 0.036, 0.0],
            if e > 0.0 {
                fp4(Quat::from_rotation_z(-FRAC_PI_2))
            } else {
                side
            },
            0.45,
        );
    }
    w.block(
        stock::HEMP,
        [0.010, 0.069, 0.113],
        [wide * 0.34, 0.036, 0.0],
    );
    w
}

/// An old helmet with a daisy in the band, `r` across half.
pub(crate) fn helmet(r: f32) -> Work {
    let olive = Coat::new([0.20, 0.23, 0.10], 0.75);
    let mut w = Work::new();
    w.drum(olive, [r, r * 0.55], [0.0, r * 0.30, 0.0], UPRIGHT, 0.16)
        .drum(
            olive,
            [r * 0.84, r * 0.34],
            [0.0, r * 0.72, 0.0],
            UPRIGHT,
            0.45,
        )
        .drum(
            olive,
            [r * 1.14, r * 0.08],
            [0.0, r * 0.05, 0.0],
            UPRIGHT,
            0.12,
        )
        .drum(
            stock::HEMP,
            [r * 1.00, r * 0.10],
            [0.0, r * 0.28, 0.0],
            UPRIGHT,
            0.0,
        );
    let mut petal = Work::new();
    petal.block(
        stock::LIME,
        [r * 0.12, r * 0.26, 0.006],
        [0.0, r * 0.18, 0.0],
    );
    let mut daisy = Work::new();
    daisy
        .dialled(&petal, 7)
        .drum(YOLK, [r * 0.11, 0.012], [0.0; 3], along(Vec3::Z), 0.0);
    w.rod(
        LEAF,
        [r * 0.4, r * 0.25, -r * 0.78],
        [r * 0.5, r * 1.08, -r * 0.99],
        0.005,
        0.0,
    )
    .put(&daisy, at(r * 0.5, r * 1.08, -r * 1.0), turned(PI));
    w
}

/// An open lamp of a searching kind on its fork, looking along +Z and a
/// little up, 0.2 high.
pub(crate) fn searchlight(shell: Coat, metal: Coat, glass: Coat) -> Work {
    let mut w = Work::new();
    let way = at(0.0, 0.35, 1.0).normalize();
    let mid = at(0.0, 0.112, 0.0);
    let on = |t: f32| (mid + way * t).to_array();
    w.drum(metal, [0.040, 0.016], [0.0, 0.008, 0.0], UPRIGHT, 0.0)
        .drum(shell, [0.072, 0.074], on(0.0), along(way), 0.0)
        .drum(shell, [0.070, 0.034], on(-0.052), along(-way), 0.5)
        .drum(metal, [0.077, 0.012], on(0.036), along(way), 0.0)
        .drum(stock::LIME, [0.066, 0.006], on(0.040), along(way), 0.0)
        .drum(glass, [0.018, 0.010], on(0.041), along(way), 0.0);
    for e in [-1.0f32, 1.0] {
        w.bar(
            metal,
            [e * 0.076, 0.112, 0.0],
            [e * 0.076, 0.030, 0.0],
            0.014,
        )
        .bar(metal, [e * 0.076, 0.034, 0.0], [0.0, 0.016, 0.0], 0.014);
    }
    for x in [-0.034f32, 0.0, 0.034] {
        let p = Vec3::from(on(0.0435));
        w.block_turned(
            metal,
            [0.006, 0.130, 0.004],
            [x, p.y, p.z],
            fp4(Quat::from_rotation_x(-0.336)),
        );
    }
    w
}

/// Two horns for a voice that carries, back to back along Z.
pub(crate) fn loud_horns(shell: Coat, metal: Coat) -> Work {
    let mut w = Work::new();
    w.rod(metal, [0.0, 0.0, 0.0], [0.0, 0.100, 0.0], 0.012, 0.0)
        .drum(metal, [0.036, 0.014], [0.0, 0.007, 0.0], UPRIGHT, 0.0)
        .drum(
            metal,
            [0.030, 0.070],
            [0.0, 0.112, 0.0],
            along(Vec3::Z),
            0.0,
        );
    for (z, k) in [(1.0f32, 1.0f32), (-1.0, 0.8)] {
        let mouth = [0.0, 0.112 + 0.02 * k, z * 0.150 * k];
        let root = [0.0, 0.112, z * 0.026];
        w.rod(shell, mouth, root, 0.066 * k, 0.70).drum(
            stock::SHADE,
            [0.052 * k, 0.008],
            mouth,
            along(at(0.0, 0.13, z)),
            0.0,
        );
    }
    w
}

/// A telescope on three legs, looking up at the stars ahead.
pub(crate) fn telescope() -> Work {
    let mut w = Work::new();
    let brass = stock::BRASS;
    let way = at(0.0, 0.80, 0.60).normalize();
    let mid = at(0.0, 0.150, 0.0);
    let on = |t: f32| (mid + way * t).to_array();
    for i in 0..3 {
        let a = TAU * i as f32 / 3.0 + 0.4;
        w.rod(
            CRUST.shade(0.6),
            [0.0, 0.150, 0.0],
            [0.085 * a.cos(), 0.0, 0.085 * a.sin()],
            0.008,
            0.0,
        );
    }
    w.rod(brass, on(-0.090), on(0.120), 0.024, 0.0)
        .rod(RED, on(-0.020), on(0.070), 0.027, 0.0)
        .rod(brass, on(0.110), on(0.140), 0.033, 0.0)
        .rod(brass, on(-0.130), on(-0.080), 0.016, 0.0);
    w
}
