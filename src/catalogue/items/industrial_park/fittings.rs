//! The works' fittings (#972): what more than one piece of the kit is
//! plumbed, lit and labelled with. Painted pipes with their flanges and
//! bends, a valve's wheel, an enamel lamp, a banded chimney, a ladder and a
//! rail, the striped board of a place to mind, and the pictures that stand
//! where another town would write.
//!
//! Rods and plain boxes are written so that
//! [`bind`](crate::catalogue::items::util::bind) can put a piece's whole
//! ironwork into one part.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Vec3;

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    aim_y, boss, cut_round, hoop, limb, plus, prim, quat_y, slab, thrown, tipped, turned,
};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind};

use super::coats::Coat;

/// A straight round bar between two points.
pub(super) fn rod(from: [f32; 3], to: [f32; 3], radius: f32, coat: Coat) -> Generator {
    let station = |[x, y, z]: [f32; 3]| [x, y, z, radius];
    limb(&[station(from), station(to)], [8, 2], coat)
}

/// A round plate `thick` deep about `at`, its axis along `along`: a flange, a
/// hub, a wheel's tyre.
pub(super) fn collar(
    at: [f32; 3],
    along: [f32; 3],
    [radius, thick]: [f32; 2],
    coat: Coat,
) -> Generator {
    let half = Vec3::from(along).normalize() * (thick / 2.0);
    let at = Vec3::from(at);
    let end = |p: Vec3| [p.x, p.y, p.z, radius];
    let sides = (12.0 + 18.0 * radius).min(40.0) as u32;
    limb(&[end(at - half), end(at + half)], [sides, 2], coat)
}

/// A pipe through `path`, bent at every corner in an arc of `bend`, with a
/// flange at both ends of each arc and at its own two ends.
pub(super) fn pipe(path: &[[f32; 3]], bend: f32, radius: f32, coat: Coat) -> Vec<Generator> {
    let p: Vec<Vec3> = path.iter().map(|at| Vec3::from(*at)).collect();
    let mut out = Vec::new();
    let flange = |at: Vec3, along: Vec3| {
        let size = [radius * 1.45, radius * 0.5];
        collar(at.to_array(), along.to_array(), size, Coat::Steel)
    };
    let mut start = p[0];
    out.push(flange(start, p[1] - p[0]));
    for corner in p.windows(3) {
        let [a, c, b] = [corner[0], corner[1], corner[2]];
        let (come, go) = ((c - a).normalize(), (b - c).normalize());
        let (from, to) = (c - come * bend, c + go * bend);
        // An arc of a quarter turn, with a station a little before and after
        // it: a sweep overshoots where its stations stand unevenly.
        let centre = from + go * bend;
        let arc = |turn: f32| centre - go * bend * turn.cos() + come * bend * turn.sin();
        let step = bend * 0.5;
        let stations = [
            from - come * step,
            from,
            arc(PI / 6.0),
            arc(PI / 3.0),
            to,
            to + go * step,
        ]
        .map(|at| [at.x, at.y, at.z, radius]);
        out.push(limb(&stations, [10, 2], coat));
        out.push(rod(
            start.to_array(),
            (from - come * step * 0.5).to_array(),
            radius,
            coat,
        ));
        out.push(flange(from - come * step, come));
        out.push(flange(to + go * step, go));
        start = to + go * step * 0.5;
    }
    let end = p[p.len() - 1];
    out.push(rod(start.to_array(), end.to_array(), radius, coat));
    out.push(flange(end, end - start));
    out
}

/// A valve on a pipe at `at`: a body, a stem along `out` and a red wheel
/// on it.
pub(super) fn valve(at: [f32; 3], out: [f32; 3], radius: f32) -> Vec<Generator> {
    let turn = aim_y(Vec3::from(out).normalize().to_array());
    let reach = |far: f32| plus(at, turned(turn, [0.0, far * radius, 0.0]));
    let rim = |a: f32| {
        let spoke = [
            a.cos() * radius * 0.95,
            1.9 * radius,
            a.sin() * radius * 0.95,
        ];
        plus(at, turned(turn, spoke))
    };
    let mut wheel = hoop([radius, radius * 0.13], [6, 14], reach(1.9), Coat::Red);
    wheel.transform.rotation = turn;
    vec![
        wheel,
        rod(rim(0.4), rim(0.4 + PI), radius * 0.08, Coat::Red),
        rod(
            rim(0.4 + FRAC_PI_2),
            rim(0.4 + 1.5 * PI),
            radius * 0.08,
            Coat::Red,
        ),
        rod(at, reach(2.05), radius * 0.12, Coat::Bright),
        collar(reach(0.7), out, [radius * 0.36, radius * 0.7], Coat::Steel),
    ]
}

/// The pictures of the works, as its street buildings wear them.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Picture {
    Gear,
    Flame,
    Hand,
    Drop,
}

impl Picture {
    /// Its outline in a square of side 1, and its paint.
    fn drawn(self) -> (&'static str, Coat) {
        match self {
            Picture::Gear => (
                "(0.88,0.4),(1,0.42),(1,0.58),(0.88,0.6),(0.84,0.7),(0.91,0.8),(0.8,0.91),(0.7,0.84),\
                 (0.6,0.88),(0.58,1),(0.42,1),(0.4,0.88),(0.3,0.84),(0.2,0.91),(0.09,0.8),(0.16,0.7),\
                 (0.12,0.6),(0,0.58),(0,0.42),(0.12,0.4),(0.16,0.3),(0.09,0.2),(0.2,0.09),(0.3,0.16),\
                 (0.4,0.12),(0.42,0),(0.49,0),(0.49,0.3),(0.36,0.36),(0.3,0.5),(0.36,0.64),(0.5,0.7),\
                 (0.64,0.64),(0.7,0.5),(0.64,0.36),(0.51,0.3),(0.51,0),(0.58,0),(0.6,0.12),(0.7,0.16),\
                 (0.8,0.09),(0.91,0.2),(0.84,0.3)",
                Coat::Blue,
            ),
            Picture::Flame => (
                "(0.5,0),(0.76,0.07),(0.9,0.27),(0.84,0.5),(0.74,0.66),(0.7,0.5),(0.6,0.7),(0.54,1),\
                 (0.4,0.8),(0.36,0.58),(0.28,0.68),(0.14,0.46),(0.1,0.26),(0.24,0.07)",
                Coat::Red,
            ),
            Picture::Hand => (
                "(0.3,0),(0.7,0),(0.76,0.26),(0.98,0.5),(0.88,0.6),(0.72,0.44),(0.7,0.86),(0.6,0.86),\
                 (0.58,0.52),(0.56,1),(0.45,1),(0.44,0.52),(0.41,0.96),(0.31,0.94),(0.31,0.5),\
                 (0.26,0.82),(0.17,0.8),(0.2,0.3)",
                Coat::Green,
            ),
            Picture::Drop => (
                "(0.5,0),(0.72,0.06),(0.84,0.22),(0.82,0.42),(0.7,0.64),(0.5,1),(0.3,0.64),(0.18,0.42),\
                 (0.16,0.22),(0.28,0.06)",
                Coat::Blue,
            ),
        }
    }
}

/// A picture `side` high about `at`, facing the front once turned by `turn`: a
/// flat sheet, seen from both sides.
pub(super) fn picture(of: Picture, side: f32, at: [f32; 3], turn: Fp4) -> Generator {
    let (outline, coat) = of.drawn();
    painted(of, &[(outline, coat)], side, at, turn)
}

/// The same in another paint, as a stencil on a wall is.
pub(super) fn stencil(of: Picture, coat: Coat, side: f32, at: [f32; 3], turn: Fp4) -> Generator {
    painted(of, &[(of.drawn().0, coat)], side, at, turn)
}

fn painted(of: Picture, sheets: &[(&str, Coat)], side: f32, at: [f32; 3], turn: Fp4) -> Generator {
    let name = match of {
        Picture::Gear => "Gear",
        Picture::Flame => "Flame",
        Picture::Hand => "Hand",
        Picture::Drop => "Drop",
    };
    let (outline, coat) = &sheets[0];
    let rules = format!(
        "Lot --> Size({side:.3}, {side:.3}, 0.02) {name}\n{name} --> Mat(\"Ink\") Polygon({outline}) I(\"Sheet\")"
    );
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([side, 0.0, 0.02]),
        seed: 1,
        materials: HashMap::from([("Ink".to_string(), (*coat).into())]),
        round_meshes: Vec::new(),
        // Never drawn: an empty list would say that nobody has thought about
        // what is solid here.
        solid_meshes: vec!["None".to_string()],
    };
    let corner = turned(turn, [-side / 2.0, -side / 2.0, -0.01]);
    prim(kind, plus(at, corner), turn)
}

/// A cogwheel of `teeth` teeth about `at`, `radius` to their tips and `thick`
/// deep, facing the front once turned by `turn`.
pub(super) fn cog(
    at: [f32; 3],
    [radius, thick]: [f32; 2],
    teeth: usize,
    turn: Fp4,
    coat: Coat,
) -> Generator {
    let foot = radius * (1.0 - 2.4 / teeth as f32);
    let wide = PI * radius / teeth as f32;
    let calls: Vec<String> = (0..teeth)
        .map(|i| {
            let half = PI * i as f32 / teeth as f32;
            format!("~1: T({:.5}, {:.5})", half.cos(), half.sin())
        })
        .collect();
    let kind = GeneratorKind::Shape {
        // Two blocks to a tooth, the inner one wider, and all their faces a
        // little behind the wheel's own.
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ ~1: Hub | {} }}\n\
             Hub --> Rotate(1, 1, 0, 0) Translate(-{foot:.3}, -{:.4}, -{foot:.3}) Size({:.3}, {thick:.3}, {:.3}) Mat(\"Ink\") I(\"Disc\")\n\
             T(w, k) --> Rotate(w, 0, 0, k) Split(Z) {{ ~1: ToA | ~1: ToB }}\n\
             ToA --> Translate(-{:.3}, {:.3}, -{:.4}) Size({:.3}, {:.3}, {:.4}) Mat(\"Ink\") I(\"Bar\")\n\
             ToB --> Translate(-{:.3}, {:.3}, -{:.4}) Size({:.3}, {:.3}, {:.4}) Mat(\"Ink\") I(\"Bar\")",
            calls.join(" | "),
            thick / 2.0,
            2.0 * foot,
            2.0 * foot,
            wide * 0.45,
            foot * 0.90,
            thick / 2.0 - 0.008,
            wide * 0.9,
            radius - foot * 0.90,
            thick - 0.016,
            wide * 0.62,
            foot * 0.96,
            thick / 2.0 - 0.004,
            wide * 1.24,
            (radius - foot) * 0.5 + foot * 0.04,
            thick - 0.008,
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: HashMap::from([("Ink".to_string(), coat.into())]),
        round_meshes: vec!["Disc".to_string()],
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, at, turn)
}

/// An enamel plate with its picture, `radius` across half, its back at `at`,
/// facing the front once turned by `turn`.
pub(super) fn plate(of: Picture, radius: f32, at: [f32; 3], turn: Fp4) -> Vec<Generator> {
    let out = |far: f32| plus(at, turned(turn, [0.0, 0.0, -far]));
    let along = turned(turn, [0.0, 0.0, -1.0]);
    vec![
        collar(out(0.02), along, [radius * 1.08, 0.04], Coat::Steel),
        collar(out(0.035), along, [radius, 0.05], Coat::White),
        picture(of, radius * 1.4, out(0.062), turn),
    ]
}

/// A lamp under a green enamel shade, white inside, its bulb at `at`: the
/// shade opens downward and is `radius` across half. `lamp` is the light it
/// gives, if it is one of the piece's few.
pub(super) fn shade(at: [f32; 3], radius: f32, lamp: Option<Lamp>) -> Vec<Generator> {
    let r = radius;
    let bell = [
        (r * 0.90, 0.10 * r),
        (r, -0.02 * r),
        (r * 1.02, 0.02 * r),
        (r * 0.72, 0.42 * r),
        (r * 0.28, 0.66 * r),
        (r * 0.20, 0.95 * r),
        (0.0, 0.95 * r),
    ];
    let bulb = boss(
        [r * 0.42, r * 0.36, r * 0.42],
        [6, 10],
        plus(at, [0.0, r * 0.16, 0.0]),
        Coat::Lamp,
    );
    vec![
        thrown(&bell, 14, at, Coat::Green),
        match lamp {
            Some(lamp) => lit(bulb, lamp),
            None => bulb,
        },
    ]
}

/// A round brick chimney `height` high on `foot`, narrowing by a third,
/// banded in white and red about its head under a steel lip.
pub(super) fn chimney(foot: [f32; 3], radius: f32, height: f32, brick: Coat) -> Vec<Generator> {
    let at = |t: f32| radius * (1.0 - 0.34 * t);
    let mut parts = vec![cut_round(
        &[
            (radius * 1.22, 0.0),
            (radius * 1.22, 0.05 * height),
            (radius, 0.062 * height),
            (at(1.0), height),
            (at(1.0) * 0.72, height),
            (at(1.0) * 0.72, height - 0.5),
            (0.0, height - 0.5),
        ],
        20,
        foot,
        brick,
    )];
    let band = |from: f32, to: f32, proud: f32, coat: Coat| {
        let outline = [
            (at(from) + proud - 0.05, from * height),
            (at(from) + proud, from * height),
            (at(to) + proud, to * height),
            (at(to) + proud - 0.05, to * height),
        ];
        cut_round(&outline, 20, foot, coat)
    };
    parts.extend([
        band(0.70, 0.76, 0.03, Coat::White),
        band(0.76, 0.82, 0.025, Coat::Red),
        band(0.82, 0.88, 0.03, Coat::White),
        band(0.965, 1.012, 0.09, Coat::Steel),
    ]);
    parts
}

/// A ladder's rails and rungs from `foot` to `head`, its rungs along `side`.
pub(super) fn ladder(foot: [f32; 3], head: [f32; 3], side: [f32; 3], coat: Coat) -> Vec<Generator> {
    let across = |at: [f32; 3], by: f32| plus(at, side.map(|v| v * by));
    let long = Vec3::from(foot).distance(Vec3::from(head));
    let rungs = (long / 0.36).floor().max(1.0) as usize;
    let mut out = vec![
        rod(across(foot, -0.22), across(head, -0.22), 0.026, coat),
        rod(across(foot, 0.22), across(head, 0.22), 0.026, coat),
    ];
    out.extend((1..rungs).map(|i| {
        let t = i as f32 / rungs as f32;
        let at = std::array::from_fn(|k| foot[k] + (head[k] - foot[k]) * t);
        rod(across(at, -0.22), across(at, 0.22), 0.018, coat)
    }));
    out
}

/// A rail through `path` at the height of a hand, on posts.
pub(super) fn rail(path: &[[f32; 3]], coat: Coat) -> Vec<Generator> {
    const HIGH: f32 = 1.0;
    let mut out = Vec::new();
    for (i, pair) in path.windows(2).enumerate() {
        let [a, b] = [pair[0], pair[1]];
        let long = Vec3::from(a).distance(Vec3::from(b));
        let posts = (long / 1.5).ceil().max(1.0) as usize;
        for k in usize::from(i > 0)..=posts {
            let t = k as f32 / posts as f32;
            let at: [f32; 3] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
            out.push(rod(at, plus(at, [0.0, HIGH, 0.0]), 0.03, coat));
        }
        for high in [0.5, HIGH] {
            out.push(rod(
                plus(a, [0.0, high, 0.0]),
                plus(b, [0.0, high, 0.0]),
                0.024,
                coat,
            ));
        }
    }
    out
}

/// A yellow board with slanting black stripes, `size` large about `at`,
/// facing the front once turned about Y.
pub(super) fn hazard(size: [f32; 2], at: [f32; 3], yaw: f32) -> Generator {
    let [w, h] = size;
    let count = (w / (h * 0.9)).round().max(1.0);
    let rules = format!(
        "Lot --> Size({w:.3}, {h:.3}, 0.03) Split(Z) {{ ~1: Dark | ~2: Bright }}\n\
         Bright --> Mat(\"A\") I(\"Bit\")\n\
         Dark --> Repeat(X, {:.4}) {{ Stripe }}\n\
         Stripe --> Mat(\"B\") Polygon((0.02,0),(0.5,0),(0.98,1),(0.5,1)) I(\"Sheet\")",
        w / count - 0.0002,
    );
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, 0.03]),
        seed: 1,
        materials: HashMap::from([
            ("A".to_string(), Coat::Yellow.into()),
            ("B".to_string(), Coat::Steel.into()),
        ]),
        round_meshes: Vec::new(),
        solid_meshes: vec!["None".to_string()],
    };
    let turn = quat_y(yaw);
    let corner = turned(turn, [-w / 2.0, -h / 2.0, -0.015]);
    prim(kind, plus(at, corner), turn)
}

/// A case of deal boards, its corners shod in steel, standing on `sole`.
pub(super) fn case(size: [f32; 3], sole: [f32; 3], yaw: f32) -> Vec<Generator> {
    let [w, h, d] = size;
    let turn = quat_y(yaw);
    let put = |at: [f32; 3]| plus(sole, turned(turn, at));
    let mut out = vec![crate::catalogue::items::util::firm(tipped(
        slab(size, put([0.0, h / 2.0, 0.0]), Coat::Deal(h / 4.0)),
        turn,
    ))];
    // Its battens stand a centimetre clear of its own planes.
    for y in [0.07, h - 0.05] {
        for z in [-1.0, 1.0] {
            let at = put([0.0, y, z * (d / 2.0 + 0.012)]);
            out.push(tipped(slab([w + 0.03, 0.12, 0.05], at, Coat::Wood), turn));
        }
    }
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let at = put([x * (w / 2.0 - 0.04), h / 2.0, z * (d / 2.0 + 0.012)]);
            out.push(tipped(slab([0.1, h - 0.2, 0.056], at, Coat::Wood), turn));
        }
        let at = put([x * (w / 2.0 + 0.012), h / 2.0, 0.0]);
        out.push(tipped(slab([0.05, 0.1, d - 0.02], at, Coat::Wood), turn));
    }
    out
}

/// An oil drum painted `coat`, with its two rolled hoops, on `foot`.
pub(super) fn barrel(foot: [f32; 3], coat: Coat) -> Generator {
    let (r, h) = (0.29, 0.88);
    cut_round(
        &[
            (0.0, 0.0),
            (r, 0.0),
            (r, h * 0.31),
            (r + 0.022, h * 0.335),
            (r, h * 0.36),
            (r, h * 0.64),
            (r + 0.022, h * 0.665),
            (r, h * 0.69),
            (r, h),
            (r - 0.03, h),
            (r - 0.03, h - 0.025),
            (0.0, h - 0.025),
        ],
        16,
        foot,
        coat,
    )
}

/// A lamp that hangs on a wall or a post by a bent arm: `at` is the arm's
/// root, `out` how far the bulb stands from it along `yaw` (0 to the front).
pub(super) fn bracket(at: [f32; 3], yaw: f32, out: f32, lamp: Option<Lamp>) -> Vec<Generator> {
    let turn = quat_y(yaw);
    let put = |p: [f32; 3]| plus(at, turned(turn, p));
    let station = |p: [f32; 3]| {
        let [x, y, z] = put(p);
        [x, y, z, 0.028]
    };
    let arm = [
        station([0.0, 0.0, 0.03]),
        station([0.0, 0.26 * out, -0.18 * out]),
        station([0.0, 0.42 * out, -0.55 * out]),
        station([0.0, 0.32 * out, -0.92 * out]),
        station([0.0, 0.08 * out, -out]),
    ];
    let mut parts = vec![limb(&arm, [6, 2], Coat::Steel)];
    parts.extend(shade(put([0.0, 0.08 * out - 0.27, -out]), 0.27, lamp));
    parts
}

/// A tidy pile of short lengths of bar, their axis along X: `rows` of them,
/// the lowest `rows` wide.
pub(super) fn bars(
    at: [f32; 3],
    long: f32,
    radius: f32,
    rows: usize,
    coat: Coat,
) -> Vec<Generator> {
    let mut out = Vec::new();
    for row in 0..rows {
        for i in 0..rows - row {
            let z = (i as f32 - (rows - row - 1) as f32 / 2.0) * radius * 2.02;
            let y = radius * (1.0 + row as f32 * 1.74);
            let off = 0.03 * ((row * 3 + i) % 3) as f32;
            let end = |x: f32| plus(at, [x + off, y, z]);
            out.push(rod(end(-long / 2.0), end(long / 2.0), radius, coat));
        }
    }
    out
}
