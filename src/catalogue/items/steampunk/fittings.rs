//! What an engineer screws on (#972): dials whose hands go round, gauges,
//! handwheels, pipes with their flanges, windows with a fan in their head,
//! and ribbed domes.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    disc, id_quat, limb, planted, plus, quat_mul, quat_x, quat_z, steady, thrown, turned, wobbling,
};
use crate::making::light::{Lamp, lit};
use crate::pds::{Fp4, Generator, Spin};

use super::coats::Coat;
use super::flora::fan;
use super::gears::{Run, Wheel};
use crate::catalogue::items::steampunk::coats::Wrought;
use crate::making::wrought::{P, arc};

/// The front of a flat drawing: toward -Z.
const AHEAD: [f32; 3] = [0.0, 0.0, 1.0];

/// A hand of a clock, `long`, that points up from the origin: a leaf on a
/// stem with an eye in it, and a tail.
fn hand(long: f32, wide: f32) -> Wrought {
    let half = [
        (-0.24, 0.55),
        (-0.10, 0.30),
        (0.50, 0.34),
        (0.56, 0.95),
        (0.64, 1.30),
        (0.72, 0.95),
        (0.78, 0.40),
        (0.83, 0.62),
    ];
    let side = |s: f32| half.map(|(y, x)| [s * x * wide, y * long]);
    let mut outline = side(1.0).to_vec();
    outline.push([0.0, long]);
    outline.extend(side(-1.0).iter().rev());
    let mut w = Wrought::new();
    w.sheet(Coat::Ink, &outline, 0.0);
    w.coin(Coat::Dial, [0.78 * wide, 0.008], [0.0, 0.64 * long, 0.0]);
    w
}

/// A clock face `r` across half, its back at `at`, which faces the front once
/// turned by `turn`: a white glass lit from dusk, an iron ring with a brass
/// bead, twelve hours, and two hands that go round, the long one once a
/// minute.
pub(in crate::catalogue::items) fn dial(
    at: [f32; 3],
    r: f32,
    turn: Fp4,
    lamp: Option<Lamp>,
) -> Vec<Generator> {
    let out = |far: f32| plus(at, turned(turn, [0.0, 0.0, -far]));
    let deep = (0.10 * r).max(0.03);
    let face = planted(
        disc(r, deep, 28, [0.0; 3], Coat::Dial),
        out(deep / 2.0),
        turn,
    );
    let mut w = Wrought::new();
    w.annulus(Coat::Iron, [r * 1.03, r * 0.13, deep * 1.5], 24, 0.0);
    w.annulus(Coat::Brass, [r * 0.93, r * 0.05, deep * 1.9], 24, 0.0);
    w.annulus(Coat::Ink, [r * 0.60, r * 0.018, 0.012], 18, -deep * 0.5);
    let mut hour = Wrought::new();
    hour.block(
        Coat::Ink,
        [r * 0.055, r * 0.19, 0.014],
        [0.0, r * 0.76, -deep * 0.5],
    );
    let mut quarter = Wrought::new();
    quarter.sheet(
        Coat::Garnet,
        &[
            [-r * 0.085, r * 0.70],
            [0.0, r * 0.62],
            [r * 0.085, r * 0.70],
            [0.0, r * 0.88],
        ],
        -deep * 0.5 - 0.012,
    );
    // From one quarter to the next.
    let mut hours = quarter;
    for i in 1..3 {
        hours.set(&hour, [0.0; 3], quat_z(TAU * i as f32 / 12.0));
    }
    w.dialled(&hours, 4);
    w.coin(Coat::Brass, [r * 0.085, deep + 0.10], [0.0; 3]);
    let mut parts = vec![
        match lamp {
            Some(lamp) => lit(face, lamp),
            None => face,
        },
        w.part(out(deep / 2.0), turn),
    ];
    for (long, wide, far, rate, from) in [
        (0.56 * r, 0.085 * r, 0.022, 0.5, -2.0),
        (0.86 * r, 0.060 * r, 0.044, 6.0, 0.9),
    ] {
        let mut hand = hand(long, wide).part(out(deep + far), quat_mul(turn, quat_z(from)));
        hand.spin = Some(Spin::about(AHEAD, steady(rate)));
        parts.push(hand);
    }
    parts
}

/// A pressure gauge `r` across half, its back at `at`, its needle uneasy.
pub(in crate::catalogue::items) fn gauge(at: [f32; 3], r: f32, turn: Fp4) -> Vec<Generator> {
    let mut w = Wrought::new();
    w.coin(Coat::Brass, [r * 1.12, 0.07], [0.0, 0.0, -0.035]);
    w.coin(Coat::Face, [r * 0.96, 0.070], [0.0, 0.0, -0.045]);
    let mut mark = Wrought::new();
    mark.block(
        Coat::Ink,
        [r * 0.07, r * 0.20, 0.008],
        [0.0, r * 0.74, -0.081],
    );
    for i in 0..7 {
        w.set(&mark, [0.0; 3], quat_z(2.1 - 0.7 * i as f32));
    }
    let red = arc([0.0, 0.0], r * 0.74, [-0.5, 0.25], 4);
    w.strap(Coat::Garnet, &red, [r * 0.15; 2], 0.006, -0.081);
    let mut needle = Wrought::new();
    needle.strap(
        Coat::Ink,
        &[[0.0, -0.25 * r], [0.0, 0.78 * r]],
        [r * 0.10, r * 0.04],
        0.008,
        0.0,
    );
    needle.coin(Coat::Brass, [r * 0.13, 0.02], [0.0; 3]);
    let on = plus(at, turned(turn, [0.0, 0.0, -0.094]));
    let mut needle = needle.part(on, quat_mul(turn, quat_z(0.4)));
    needle.spin = Some(Spin::about(AHEAD, wobbling(24.0, 5.0)));
    vec![w.part(at, turn), needle]
}

/// A handwheel `r` across half round the origin, facing the front: a ring on
/// four curved spokes.
pub(in crate::catalogue::items) fn handwheel(coat: Coat, r: f32) -> Wrought {
    let mut w = Wrought::new();
    let rim: Vec<[f32; 4]> = (0..=12)
        .map(|i| {
            let a = TAU * i as f32 / 12.0;
            [r * a.cos(), r * a.sin(), 0.0, r * 0.11]
        })
        .collect();
    w.cane(coat, &rim);
    let bow: Vec<[f32; 4]> = [[0.0, 0.0], [0.30, 0.16], [0.68, 0.18], [1.0, 0.0]]
        .map(|[x, y]| [x * r, y * r, 0.0, r * 0.075])
        .to_vec();
    let mut spoke = Wrought::new();
    spoke.cane(coat, &bow);
    for i in 0..4 {
        w.set(&spoke, [0.0; 3], quat_z(FRAC_PI_2 * i as f32 + 0.3));
    }
    w.coin(Coat::Brass, [r * 0.20, r * 0.34], [0.0; 3]);
    w
}

/// A pipe of this radius through `points`, bent softly at each of them, with
/// a flange at both of its ends.
pub(in crate::catalogue::items) fn pipe(
    points: &[[f32; 3]],
    radius: f32,
    coats: [Coat; 2],
) -> Vec<Generator> {
    let stations: Vec<[f32; 4]> = points.iter().map(|&[x, y, z]| [x, y, z, radius]).collect();
    let mut ends = Wrought::new();
    let n = points.len();
    for (a, b) in [(points[0], points[1]), (points[n - 1], points[n - 2])] {
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let at = [0, 1, 2].map(|i| a[i] + run[i] / long * radius * 0.4);
        ends.drum(
            coats[1],
            [radius * 1.55, radius * 0.6],
            at,
            crate::catalogue::items::util::up_along(run),
            0.0,
        );
    }
    vec![limb(&stations, [10, 4], coats[0]), ends.here()]
}

/// A window with a round head, `wide` and up to `spring` straight, that
/// stands on the origin and faces the front: panes in iron bars, the
/// peacock's fan in its head, and a frame of `frame` round it, `proud` before
/// the glass.
pub(in crate::catalogue::items) fn window(
    wide: f32,
    spring: f32,
    lights: usize,
    [frame, sill]: [Coat; 2],
    proud: f32,
) -> Wrought {
    let r = wide / 2.0;
    let mut w = Wrought::new();
    w.sheet(
        Coat::Room,
        &[[-r, 0.0], [r, 0.0], [r, spring], [-r, spring]],
        0.0,
    );
    let bar = (wide * 0.035).clamp(0.035, 0.07);
    for i in 1..lights {
        let x = -r + wide * i as f32 / lights as f32;
        w.block(Coat::Iron, [bar, spring, bar], [x, spring / 2.0, 0.0]);
    }
    let rows = (spring / (wide / lights as f32 * 1.5)).round().max(1.0) as usize;
    for i in 1..rows {
        let y = spring * i as f32 / rows as f32;
        w.block(Coat::Iron, [wide, bar * 0.8, bar * 0.8], [0.0, y, 0.0]);
    }
    w.block(Coat::Iron, [wide, bar * 1.6, bar * 1.6], [0.0, spring, 0.0]);
    w.set(&fan(r, 5, FRAC_PI_2, 0.0), [0.0, spring, 0.0], id_quat());
    let band = (wide * 0.11).clamp(0.09, 0.22);
    let mut path: Vec<P> = vec![[r + band * 0.3, 0.0], [r + band * 0.3, spring]];
    path.extend(
        arc([0.0, spring], r + band * 0.3, [0.0, PI], 11)
            .into_iter()
            .skip(1),
    );
    path.push([-r - band * 0.3, 0.0]);
    w.strap(frame, &path, [band; 2], proud * 2.0, 0.0);
    w.block(
        sill,
        [wide + 3.0 * band, band * 0.8, proud * 2.0 + 0.10],
        [0.0, -band * 0.35, 0.0],
    );
    w
}

/// How a dome of this kit swells: its shares of the radius and the height.
pub(in crate::catalogue::items) const DOME: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [1.035, 0.13],
    [0.985, 0.32],
    [0.845, 0.53],
    [0.62, 0.72],
    [0.38, 0.86],
    [0.17, 0.955],
    [0.09, 1.0],
];

/// A dome of `coat` on `foot`, `r` across half and `h` high, with `ribs` of
/// iron along it.
pub(in crate::catalogue::items) fn dome(
    foot: [f32; 3],
    [r, h]: [f32; 2],
    sides: u32,
    ribs: usize,
    coat: Coat,
) -> Vec<Generator> {
    let shell: Vec<(f32, f32)> = DOME.iter().map(|[x, y]| (x * r, y * h)).collect();
    let mut rib = Wrought::new();
    let thick = (0.045 * r).clamp(0.03, 0.11);
    let run: Vec<[f32; 4]> = DOME
        .iter()
        .map(|[x, y]| [x * r + thick * 0.35, y * h, 0.0, thick])
        .collect();
    rib.cane(Coat::Iron, &run);
    let mut all = Wrought::new();
    all.round(&rib, ribs, 0.0);
    vec![thrown(&shell, sides, foot, coat), all.part(foot, id_quat())]
}

/// A clock with its works about it: the dial's own wheel shows round its rim,
/// a pinion to each side meshes with that, and with each pinion the wheel of
/// a winding drum. All of it in the plane at `at`, `module` its teeth'
/// measure. Returns the parts and how far out the drums are.
pub(in crate::catalogue::items) fn movement(
    at: [f32; 3],
    module: f32,
    lamp: Option<Lamp>,
) -> (Vec<Generator>, f32) {
    let [x, y, z] = at;
    let center = Run::new([x, y], 40, module, 3.0);
    let wheel = |arms: usize, coats: [Coat; 3]| Wheel {
        thick: 2.6 * module,
        arms,
        coats,
    };
    let red = [Coat::Brass, Coat::Garnet, Coat::Steel];
    let mut parts = vec![wheel(0, red).on(&center, z)];
    let mut drums = Wrought::new();
    let mut far = 0.0;
    for toward in [0.0, PI] {
        let pinion = center.meshed(16, toward);
        let drum = pinion.meshed(32, toward);
        parts.push(wheel(0, [Coat::Copper, Coat::Brass, Coat::Steel]).on(&pinion, z));
        parts.push(wheel(5, red).on(&drum, z));
        far = (drum.at[0] - x).abs();
        for run in [pinion, drum] {
            let [x, y] = run.at;
            drums.rod(
                Coat::Steel,
                [x, y, z - 2.2 * module],
                [x, y, z + 6.0 * module],
                1.1 * module,
                0.0,
            );
        }
        let ahead = quat_x(FRAC_PI_2);
        let [x, y] = drum.at;
        drums.drum(
            Coat::Walnut,
            [5.0 * module, 3.0 * module],
            [x, y, z + 3.2 * module],
            ahead,
            0.0,
        );
    }
    parts.push(drums.here());
    parts.extend(dial(
        [x, y, z - 1.35 * module],
        13.5 * module,
        id_quat(),
        lamp,
    ));
    (parts, far)
}
