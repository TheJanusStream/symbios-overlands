//! The community center: one shell of concrete in the shape of a saddle,
//! copper on its back and redwood on its belly, that comes down to the
//! ground at two points and flies up at the other two. Under it a hall of
//! glass between two walls of sandstone, its doors open, a lamp like a star
//! over the ping-pong table.
//!
//! The front is at `-Z`. The shell is a hyperbolic paraboloid, so every
//! board of it is a straight one: [`shell`] is the whole architecture.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    attach, bind, bind_walls, boss, drum, firm, footing, hoop, id_quat, limb, nest, plus, quat_mul,
    quat_x, quat_y, quat_z, slab, tipped, turning, windblown, worn,
};
use crate::catalogue::{CatalogueEntry, Footprint, StructureRole};
use crate::pds::Generator;
use crate::seeded_defaults::ThemeArchetype;

use super::coats::{Coat, WHITE, card};
use super::fx;
use super::garden::{
    Neck, ball, cutout, flamingo, kidney, lounger, parasol, screen, sheet, starburst, stood, tub,
};

pub struct CommunityCenter;

impl CatalogueEntry for CommunityCenter {
    fn slug(&self) -> &'static str {
        "community_center"
    }
    fn name(&self) -> &'static str {
        "Community Center"
    }
    fn description(&self) -> &'static str {
        "Saddle-shaped copper shell on two points over a hall of glass, with pennants, a pool and a ping-pong table."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Landmark
    }
    fn themes(&self) -> &'static [ThemeArchetype] {
        &[ThemeArchetype::Suburban]
    }
    fn prosperity_band(&self) -> crate::seeded_defaults::ProsperityBand {
        super::SUB_BAND
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 12.0,
            min_spawn_dist: 45.0,
        }
    }

    fn build(&self, _local_did: &str) -> Generator {
        build_tree()
    }
}

/// How far the shell reaches from its middle to each of its four corners,
/// and how high it is there: front, back, and the two it stands on.
const REACH: f32 = 10.4;
const NOSE: f32 = 8.4;
const TAIL: f32 = 7.0;
const HEEL: f32 = 0.75;
/// The hall under it: its floor, half its width, and its two glass walls.
const FLOOR: f32 = 0.24;
const HALF: f32 = 4.6;
const FACE: f32 = -4.2;
const BACK: f32 = 4.2;
/// The bar over the doors.
const BAR: f32 = 2.75;

fn build_tree() -> Generator {
    let floor = firm(slab(
        [10.6, FLOOR + 0.06, 12.2],
        [0.0, FLOOR / 2.0 - 0.03, -0.3],
        Coat::Terrazzo,
    ));
    let mut root = nest(floor, vec![roof()]);
    let mut parts = walls();
    parts.extend(hall());
    parts.extend(plaza());
    parts.extend(terrace());
    for part in bind(parts) {
        attach(&mut root, part);
    }
    for (i, z) in [-7.9, -6.9, -5.9].into_iter().enumerate() {
        for part in pennant([-6.3 - 0.45 * i as f32, z], 6.6 - 0.7 * i as f32, i) {
            attach(&mut root, part);
        }
    }
    attach(&mut root, fx::sprinkler_mist([4.55, 0.75, -7.2], 0xC0DE));
    attach(&mut root, footing(10.2, 11.8, [0.0, -0.3], 12.0));
    for s in [-1.0, 1.0] {
        attach(
            &mut root,
            footing(1.55, 1.65, [s * (REACH - 0.18), 0.0], 12.0),
        );
    }
    root.audio = fx::birdsong();
    root
}

/// The shell's height at a point of the plan, from the shares of the way
/// along its two straight families.
fn saddle(u: f32, v: f32) -> f32 {
    (1.0 - u) * (1.0 - v) * NOSE + u * v * TAIL + (u * (1.0 - v) + v * (1.0 - u)) * HEEL
}

/// The same from the plan itself.
fn shell(x: f32, z: f32) -> f32 {
    let half = 2.0 * REACH;
    saddle((x + z) / half + 0.5, (z - x) / half + 0.5)
}

/// One layer of the shell: `strips` boards side by side, each laid in
/// pieces from edge to edge, `over` metres off the middle of the shell.
fn layer(strips: usize, over: f32, thick: f32, coats: [Coat; 2], solid: bool) -> Vec<Generator> {
    const PIECES: usize = 6;
    let side = REACH * std::f32::consts::SQRT_2;
    let mut parts = Vec::new();
    for i in 0..strips {
        for j in 0..PIECES {
            let u = (i as f32 + 0.5) / strips as f32;
            let v = (j as f32 + 0.5) / PIECES as f32;
            // How steeply the shell climbs along each family, in metres a metre.
            let along = ((1.0 - u) * (HEEL - NOSE) + u * (TAIL - HEEL)) / side;
            let across = ((1.0 - v) * (HEEL - NOSE) + v * (TAIL - HEEL)) / side;
            let up = (1.0 + along * along + across * across).sqrt();
            let long = (1.0 + along * along).sqrt();
            let turn = quat_mul(
                quat_y(-FRAC_PI_4),
                quat_mul(quat_x(-along.atan()), quat_z((across / long).atan())),
            );
            let lift = over * up;
            let at = [REACH * (u - v), saddle(u, v) + lift, REACH * (u + v - 1.0)];
            let wide = side / strips as f32 * (1.0 + across * across).sqrt();
            let size = [wide + 0.012, thick, side / PIECES as f32 * long + 0.02];
            let part = tipped(slab(size, at, coats[(i + j) % 2]), turn);
            parts.push(if solid { firm(part) } else { part });
        }
    }
    parts
}

/// The shell: copper over redwood, a white beam along each of its four
/// edges, and the two feet it stands on.
fn roof() -> Generator {
    let green = [
        Coat::Paint([0.07, 0.33, 0.31]),
        Coat::Paint([0.10, 0.39, 0.35]),
    ];
    let mut parts = layer(20, 0.06, 0.12, green, true);
    parts.extend(layer(
        12,
        -0.07,
        0.10,
        [Coat::Wood, Coat::Paint([0.40, 0.165, 0.075])],
        false,
    ));
    let [nose, tail] = [[0.0, NOSE, -REACH], [0.0, TAIL, REACH]];
    for s in [-1.0, 1.0] {
        let heel = [s * REACH, HEEL, 0.0];
        for end in [nose, tail] {
            let point = |p: [f32; 3]| [p[0], p[1], p[2], 0.19];
            parts.push(limb(&[point(heel), point(end)], [8, 2], Coat::White));
        }
        parts.push(boss([0.42, 0.36, 0.42], [8, 14], heel, Coat::White));
    }
    for end in [nose, tail] {
        parts.push(boss([0.24; 3], [8, 12], end, Coat::Tangerine));
    }
    // Two courses of stone: the lower one upright, for what hangs on it.
    let foot = |s: f32| {
        let at = [s * (REACH - 0.18), 0.22, 0.0];
        firm(slab([1.65, 0.62, 1.75], at, Coat::White))
    };
    for s in [-1.0, 1.0] {
        let at = [s * (REACH - 0.30), 0.62, 0.0];
        let stone = slab([1.25, 0.95, 1.30], at, Coat::Sandstone);
        parts.push(firm(tipped(stone, quat_z(s * 0.35))));
    }
    parts.push(foot(-1.0));
    nest(foot(1.0), bind_walls(parts))
}

/// How high a pane may stand under the shell.
fn under(x: f32, z: f32) -> f32 {
    shell(x, z) - 0.16
}

/// Glass from `foot` up to the shell between two points of the plan, on a
/// wall that faces `yaw`.
fn pane(a: [f32; 2], b: [f32; 2], foot: f32, yaw: f32) -> Generator {
    let [ha, hb] = [under(a[0], a[1]) - foot, under(b[0], b[1]) - foot];
    let top = ha.max(hb);
    let wide = (b[0] - a[0]).hypot(b[1] - a[1]);
    let at = [(a[0] + b[0]) / 2.0, foot + top / 2.0, (a[1] + b[1]) / 2.0];
    let outline = [[0.0, 0.0], [1.0, 0.0], [1.0, hb / top], [0.0, ha / top]];
    cutout(&outline, [wide, top], at, quat_y(yaw), Coat::Pane)
}

/// Two walls of sandstone, two of glass, a star over the doors.
fn walls() -> Vec<Generator> {
    let mut parts = Vec::new();
    const BAYS: usize = 8;
    let step = 2.0 * HALF / BAYS as f32;
    for (z, front) in [(FACE, true), (BACK, false)] {
        for i in 0..BAYS {
            let [a, b] = [-HALF + step * i as f32, -HALF + step * (i + 1) as f32];
            parts.push(pane([a, z], [b, z], BAR, 0.0));
            // The doors stand open in the middle, front and back.
            if !(3..5).contains(&i) {
                let mid = (a + b) / 2.0;
                let glass = card(WHITE, [1, 2], [0.015, 0.02, 0.0]);
                let at = [mid, (BAR + FLOOR) / 2.0, z];
                parts.push(sheet([step, BAR - FLOOR], at, id_quat(), glass, true));
            }
        }
        for i in 0..=BAYS {
            let x = -HALF + step * i as f32;
            let top = under(x, z);
            let foot = if i == BAYS / 2 { BAR } else { FLOOR };
            let bar = slab(
                [0.12, top - foot, 0.20],
                [x, (top + foot) / 2.0, z],
                Coat::White,
            );
            parts.push(if foot > FLOOR { bar } else { firm(bar) });
        }
        parts.push(firm(slab(
            [2.0 * HALF, 0.18, 0.26],
            [0.0, BAR, z],
            Coat::White,
        )));
        for s in [-1.0, 1.0] {
            // A leaf swung out, tangerine.
            let out = if front { -1.0 } else { 1.0 };
            let at = [
                s * (step + 0.04),
                (BAR + FLOOR) / 2.0 - 0.05,
                z + out * 0.62,
            ];
            parts.push(firm(slab(
                [0.07, BAR - FLOOR - 0.16, 1.02],
                at,
                Coat::Tangerine,
            )));
            parts.push(slab([0.10, 0.9, 0.55], at, Coat::Pane));
        }
    }
    let star = [0.0, 4.02, FACE - 0.14];
    parts.extend(starburst(0.86, star, Coat::Lemon, Coat::Tangerine));
    for s in [-1.0, 1.0] {
        let x = s * HALF;
        let head = 2.55;
        let deep = BACK - FACE;
        parts.push(firm(slab(
            [0.44, head - FLOOR, deep + 1.5],
            [x, (head + FLOOR) / 2.0, 0.0],
            Coat::Sandstone,
        )));
        parts.push(slab(
            [0.52, 0.10, deep + 1.58],
            [x, head + 0.03, 0.0],
            Coat::White,
        ));
        // Over the stone a strip of glass, tall at its ends, low in the middle.
        for i in 0..6 {
            let at = |k: usize| FACE + deep * k as f32 / 6.0;
            // Drawn so that its left is the visitor's left outside.
            let [a, b] = if s > 0.0 {
                [at(i), at(i + 1)]
            } else {
                [at(i + 1), at(i)]
            };
            parts.push(pane([x, a], [x, b], head + 0.06, -s * FRAC_PI_2));
            // The first bar is the corner's, which the front has.
            if i > 0 {
                let top = under(x, at(i));
                parts.push(slab(
                    [0.20, top - head, 0.09],
                    [x, (top + head) / 2.0, at(i)],
                    Coat::White,
                ));
            }
        }
    }
    parts
}

/// Under the shell: the star of lamps, ping-pong, the juke-box, chairs
/// along the wall.
fn hall() -> Vec<Generator> {
    let middle = [0.0, 3.0, 0.0];
    let mut parts = vec![
        drum(0.02, 1.0, 8, [0.0, 3.6, 0.0], Coat::Chrome),
        lit(
            boss([0.20; 3], [10, 16], middle, Coat::Lamp),
            Lamp::Bulb { over: 2.8 },
        ),
    ];
    for i in 0..14 {
        let turn = TAU * i as f32 / 14.0;
        let rise = [0.15, 0.55, -0.35][i % 3];
        let far = [0.95, 0.70, 0.80][i % 3];
        let tip = plus(middle, [far * turn.cos(), far * rise, far * turn.sin()]);
        parts.push(limb(
            &[
                [middle[0], middle[1], middle[2], 0.014],
                [tip[0], tip[1], tip[2], 0.011],
            ],
            [5, 2],
            Coat::Chrome,
        ));
        let globe = [Coat::Lamp, Coat::Tangerine, Coat::Turquoise][i % 3];
        parts.push(boss([0.075; 3], [6, 10], tip, globe));
    }
    // The table: turquoise, a white line down it, its net, a bat left lying.
    let y = FLOOR + 0.76;
    parts.extend([
        firm(slab([1.52, 0.05, 2.74], [2.2, y, 0.4], Coat::Turquoise)),
        slab([0.04, 0.02, 2.70], [2.2, y + 0.02, 0.4], Coat::White),
        slab([1.75, 0.16, 0.02], [2.2, y + 0.10, 0.4], Coat::White),
        drum(0.08, 0.02, 12, [1.85, y + 0.035, -0.45], Coat::Tangerine),
        slab([0.10, 0.018, 0.03], [1.72, y + 0.034, -0.45], Coat::Wood),
        boss([0.022; 3], [5, 8], [2.35, y + 0.047, -0.1], Coat::White),
    ]);
    for [x, z] in [[1.55, -0.75], [2.85, -0.75], [1.55, 1.55], [2.85, 1.55]] {
        parts.push(limb(
            &[[x, FLOOR, z, 0.02], [x, y, z, 0.026]],
            [6, 2],
            Coat::Iron,
        ));
    }
    // The juke-box: an arch of light round its records.
    let [x, z] = [-3.95, 0.6];
    parts.extend([
        firm(worn(
            [0.62, 1.05, 0.95],
            0.06,
            [x, FLOOR + 0.52, z],
            Coat::Redwood,
        )),
        tipped(
            drum(0.475, 0.60, 22, [x, FLOOR + 1.05, z], Coat::Tangerine),
            quat_z(FRAC_PI_2),
        ),
        tipped(
            drum(0.36, 0.64, 20, [x, FLOOR + 1.07, z], Coat::Dark),
            quat_z(FRAC_PI_2),
        ),
        tipped(
            hoop(
                [0.42, 0.035],
                [6, 24],
                [x + 0.31, FLOOR + 1.06, z],
                Coat::Neon,
            ),
            quat_z(FRAC_PI_2),
        ),
        slab([0.05, 0.45, 0.60], [x + 0.31, FLOOR + 0.42, z], Coat::Lemon),
    ]);
    for (i, z) in [-2.9, -2.1, -1.3, 2.3, 3.1].into_iter().enumerate() {
        let coat = [Coat::Coral, Coat::Mint, Coat::Lemon][i % 3];
        parts.push(firm(worn(
            [0.46, 0.06, 0.46],
            0.02,
            [-3.9, FLOOR + 0.46, z],
            coat,
        )));
        parts.push(tipped(
            worn([0.05, 0.46, 0.42], 0.02, [-4.13, FLOOR + 0.68, z], coat),
            quat_z(0.12),
        ));
        for s in [-1.0, 1.0] {
            parts.push(limb(
                &[
                    [-3.9, FLOOR + 0.44, z, 0.014],
                    [-3.9 + 0.2 * s, FLOOR, z + 0.18 * s, 0.012],
                ],
                [5, 2],
                Coat::Iron,
            ));
        }
    }
    parts
}

/// The way to the door between a pool and a bed, the wall with the star.
fn plaza() -> Vec<Generator> {
    let mut parts = Vec::new();
    for (i, z) in [-6.95, -8.05, -9.15].into_iter().enumerate() {
        let wide = 2.6 - 0.25 * i as f32;
        parts.push(firm(slab(
            [wide, 0.30, 0.96],
            [0.0, 0.05, z],
            Coat::Terrazzo,
        )));
    }
    parts.extend(kidney([4.4, 2.3], [4.4, -7.2], 0.42, Coat::Pool));
    for (i, [x, z]) in [[3.35, -7.45], [5.35, -7.5]].into_iter().enumerate() {
        let neck = [Neck::High, Neck::Feeding][i];
        parts.extend(flamingo(neck, [x, 0.30, z], 0.6 + 1.9 * i as f32, 1.1));
    }
    parts.push(drum(0.05, 0.55, 8, [4.55, 0.48, -7.2], Coat::Chrome));
    parts.extend(tub(0.42, [1.95, 0.0, -6.3]));
    parts.extend(tub(0.42, [-1.95, 0.0, -6.3]));
    // The screen and what is written on it, in no alphabet.
    let mut wall = screen(3.6, 1.9);
    wall.extend(starburst(
        0.78,
        [-0.95, 1.30, -0.09],
        Coat::Tangerine,
        Coat::Lemon,
    ));
    for (i, coat) in [
        Coat::Turquoise,
        Coat::Tangerine,
        Coat::Lemon,
        Coat::Turquoise,
    ]
    .into_iter()
    .enumerate()
    {
        let x = 0.25 + 0.36 * i as f32;
        let high = [0.50, 0.36, 0.50, 0.42][i];
        wall.push(slab(
            [0.22, high, 0.06],
            [x, 1.02 + high / 2.0, -0.085],
            coat,
        ));
    }
    parts.extend(stood(wall, [-4.35, 0.03, -6.75], 0.32));
    for (i, x) in [-5.6, -4.8, -4.0].into_iter().enumerate() {
        parts.push(ball(
            0.40 - 0.06 * i as f32,
            [x, 0.0, -7.65 + 0.27 * i as f32],
        ));
    }
    parts
}

/// Behind: the terrace, a shuffleboard court, somebody's lounger.
fn terrace() -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [7.6, 0.30, 2.9],
        [0.0, 0.05, 7.1],
        Coat::Redwood,
    ))];
    parts.extend(stood(
        parasol(1.25, Coat::Tangerine),
        [-2.3, 0.20, 7.1],
        0.2,
    ));
    parts.extend(stood(lounger(Coat::Turquoise), [1.6, 0.20, 7.3], 2.8));
    parts.extend(stood(lounger(Coat::Lemon), [2.8, 0.20, 7.2], 3.3));
    parts.extend(tub(0.38, [4.5, 0.0, 6.4]));
    parts.extend(tub(0.38, [-4.5, 0.0, 6.4]));
    parts.extend(starburst(
        0.86,
        [0.0, 3.9, BACK + 0.14],
        Coat::Turquoise,
        Coat::Lemon,
    ));
    parts
}

/// A pole with its long pennant, which hangs from the yard and swings.
fn pennant([x, z]: [f32; 2], high: f32, i: usize) -> Vec<Generator> {
    let coat = [Coat::Tangerine, Coat::Lemon, Coat::Turquoise][i];
    let y = high - 0.22;
    let mut hung = vec![limb(
        &[[x - 0.02, y, z, 0.02], [x + 0.86, y, z, 0.02]],
        [6, 2],
        Coat::White,
    )];
    hung.push(cutout(
        &[[0.0, 1.0], [0.0, 0.0], [0.5, 0.16], [1.0, 0.0], [1.0, 1.0]],
        [0.74, 2.3],
        [x + 0.45, y - 1.16, z],
        id_quat(),
        coat,
    ));
    hung.push(slab(
        [0.74, 0.16, 0.04],
        [x + 0.45, y - 0.42, z],
        Coat::White,
    ));
    let axle = boss([0.035; 3], [6, 8], [x + 0.40, y, z], Coat::White);
    vec![
        firm(drum(
            0.055,
            high + 0.5,
            10,
            [x, high / 2.0 - 0.25, z],
            Coat::White,
        )),
        boss([0.11; 3], [8, 12], [x, high + 0.05, z], coat),
        turning(axle, [1.0, 0.0, 0.0], windblown(24.0), hung),
    ]
}
