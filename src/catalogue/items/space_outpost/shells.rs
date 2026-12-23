//! What a colony is put together from (#972): shells with rounded shoulders,
//! puffed modules in their straps, silver bellows between them, the triple
//! stripe, portholes, legs in gold foil, and the round lamps of its paths.
//!
//! A part is drawn upright round its foot, or looks to the front, and takes
//! the turn it is set down with. [`facing`] is the turn that looks outward
//! from a round wall.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    boss, cushion, cut_round, drum, firm, hoop, id_quat, limb, plus, prim, quat_mul, quat_x,
    quat_y, slab, thrown, tipped, turned, up_along, upright,
};
use crate::pds::{Fp4, Generator, SovereignMaterialSettings};

use super::coats::Coat;

/// The turn that looks outward at `turn` round the upright, as
/// [`round`](crate::catalogue::items::util::round) counts it.
pub(super) fn facing(turn: f32) -> Fp4 {
    quat_y((-turn.cos()).atan2(-turn.sin()))
}

/// The way a part turned by `turn` looks.
pub(super) fn ahead(turn: Fp4, by: f32) -> [f32; 3] {
    turned(turn, [0.0, 0.0, -by])
}

/// An upright shell: its radius, its height, and how round its foot and its
/// shoulder are.
#[derive(Clone, Copy)]
pub(super) struct Can {
    pub r: f32,
    pub h: f32,
    pub foot: f32,
    pub shoulder: f32,
}

impl Can {
    /// Its outline from the foot up: two rounded corners.
    pub fn outline(&self) -> Vec<(f32, f32)> {
        const STEPS: usize = 3;
        let corner = |round: f32, i: usize| {
            let a = FRAC_PI_2 * i as f32 / STEPS as f32;
            (round * (1.0 - a.sin()), round * (1.0 - a.cos()))
        };
        let mut out = vec![(0.0, 0.0)];
        for i in 0..=STEPS {
            let (short, up) = corner(self.foot, i);
            out.push((self.r - short, up));
        }
        for i in (0..=STEPS).rev() {
            let (short, up) = corner(self.shoulder, i);
            out.push((self.r - short, self.h - up));
        }
        out.push((0.0, self.h));
        out
    }

    /// The shell on `foot`, solid.
    pub fn at(&self, foot: [f32; 3], coat: impl Into<SovereignMaterialSettings>) -> Generator {
        firm(thrown(&self.outline(), 24, foot, coat))
    }
}

/// The triple stripe round an upright shell of radius `r`: amber, orange,
/// red from `y` up, `wide` in all.
pub(super) fn stripes([x, y, z]: [f32; 3], r: f32, wide: f32) -> Vec<Generator> {
    // Round parts of a book have 24 sides: what their flats lose, and a
    // finger more.
    let out = r * 1.009 + 0.018;
    [
        (0.00, 0.20, Coat::Amber),
        (0.27, 0.42, Coat::Orange),
        (0.76, 0.24, Coat::Red),
    ]
    .into_iter()
    .map(|(from, share, coat)| {
        let high = share * wide;
        drum(out, high, 24, [x, y + from * wide + high / 2.0, z], coat)
    })
    .collect()
}

/// The triple stripe straight along a flat front: `size` its length and its
/// height in all, standing `proud` of the plane through `at`, its lower left
/// corner's middle.
pub(super) fn bars(at: [f32; 3], [long, high]: [f32; 2], turn: Fp4) -> Vec<Generator> {
    [
        (0.10, 0.20, Coat::Amber),
        (0.48, 0.42, Coat::Orange),
        (0.88, 0.24, Coat::Red),
    ]
    .into_iter()
    .map(|(mid, share, coat)| {
        let up = [0.0, mid * high, 0.0];
        tipped(
            slab([long, share * high, 0.05], plus(at, turned(turn, up)), coat),
            turn,
        )
    })
    .collect()
}

/// A module of cloth blown up tight between its straps: `long` from `foot`
/// along `toward`, `r` at its fattest, `lobes` between the straps.
pub(super) fn puffed(
    foot: [f32; 3],
    toward: [f32; 3],
    [long, r]: [f32; 2],
    lobes: usize,
    [cloth, strap]: [Coat; 2],
) -> Vec<Generator> {
    const TUCK: f32 = 0.93;
    let end = 0.55 * r;
    let lobe = (long - 2.0 * end) / lobes as f32;
    let turn = up_along(toward);
    let mut parts = Vec::new();
    // A turned shape has at most 16 points: a long module is two of them,
    // which meet under a strap.
    let half = if lobes > 3 { lobes.div_ceil(2) } else { lobes };
    for (from, to) in [(0, half), (half, lobes)] {
        if from == to {
            continue;
        }
        let mut outline = Vec::new();
        if from == 0 {
            outline.extend([(0.0, 0.0), (0.45 * r, 0.05 * r), (0.78 * r, 0.24 * r)]);
        }
        for i in from..to {
            let y = end + lobe * i as f32;
            outline.push((TUCK * r, y));
            outline.push((r, y + 0.30 * lobe));
            outline.push((r, y + 0.70 * lobe));
        }
        outline.push((TUCK * r, end + lobe * to as f32));
        if to == lobes {
            outline.extend([
                (0.78 * r, long - 0.24 * r),
                (0.45 * r, long - 0.05 * r),
                (0.0, long),
            ]);
        }
        parts.push(firm(tipped(thrown(&outline, 24, foot, cloth), turn)));
    }
    for i in 0..=lobes {
        let up = [0.0, end + lobe * i as f32, 0.0];
        parts.push(tipped(
            hoop(
                [TUCK * r + 0.005, 0.05],
                [6, 24],
                plus(foot, turned(turn, up)),
                strap,
            ),
            turn,
        ));
    }
    parts
}

/// Silver bellows from `a` to `b`, open at both ends.
pub(super) fn bellows(a: [f32; 3], b: [f32; 3], r: f32, folds: usize) -> Generator {
    let run = [0, 1, 2].map(|i| b[i] - a[i]);
    let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
    let outline: Vec<(f32, f32)> = (0..=2 * folds)
        .map(|i| {
            let r = if i % 2 == 0 { 0.87 * r } else { r };
            (r, long * i as f32 / (2 * folds) as f32)
        })
        .collect();
    tipped(cut_round(&outline, 20, a, Coat::Silver), up_along(run))
}

/// A round window of radius `r` in a wall that looks along `turn`: a rim
/// that stands out, and behind it a warm room.
pub(super) fn porthole(at: [f32; 3], turn: Fp4, r: f32, rim: Coat) -> [Generator; 2] {
    let cord = (0.17 * r).max(0.022);
    [
        tipped(
            hoop([r + 0.5 * cord, cord], [6, 20], at, rim),
            quat_mul(turn, upright()),
        ),
        tipped(
            drum(r + 0.4 * cord, 1.2 * cord, 20, at, Coat::Room),
            quat_mul(turn, quat_x(-FRAC_PI_2)),
        ),
    ]
}

/// A round door shut in a wall that looks along `turn`: a white collar `deep`
/// before `at`, an orange rim, a leaf with a window and the wheel that
/// locks it.
pub(super) fn round_door(at: [f32; 3], turn: Fp4, r: f32, deep: f32) -> Vec<Generator> {
    let out = |v: [f32; 3]| plus(at, turned(turn, v));
    let lying = quat_mul(turn, quat_x(-FRAC_PI_2));
    let ring = quat_mul(turn, upright());
    let mut parts = vec![
        firm(tipped(
            drum(
                r + 0.12,
                deep + 0.30,
                28,
                out([0.0, 0.0, 0.15 - deep / 2.0]),
                Coat::White,
            ),
            lying,
        )),
        tipped(
            hoop(
                [r + 0.03, 0.055],
                [8, 32],
                out([0.0, 0.0, -deep]),
                Coat::Orange,
            ),
            ring,
        ),
        tipped(
            drum(r, 0.05, 28, out([0.0, 0.0, -deep - 0.012]), Coat::Sky),
            lying,
        ),
        tipped(
            hoop(
                [0.52 * r, 0.022],
                [6, 24],
                out([0.0, 0.0, -deep - 0.10]),
                Coat::Silver,
            ),
            ring,
        ),
        tipped(
            boss(
                [0.09, 0.05, 0.09],
                [8, 12],
                out([0.0, 0.0, -deep - 0.09]),
                Coat::Amber,
            ),
            lying,
        ),
    ];
    for i in 0..3 {
        let a = TAU * (i as f32 + 0.25) / 3.0;
        parts.push(rod(
            out([0.0, 0.0, -deep - 0.10]),
            out([0.52 * r * a.cos(), 0.52 * r * a.sin(), -deep - 0.10]),
            0.016,
            Coat::Silver,
        ));
    }
    for e in [-1.0, 1.0] {
        parts.push(tipped(
            slab(
                [0.20, 0.10, 0.10],
                out([0.94 * r, e * 0.36 * r, -deep - 0.03]),
                Coat::Silver,
            ),
            turn,
        ));
    }
    parts
}

/// The light on a pane of glass between its four corners, taken round from
/// its lower left: two slanting streaks that come down from its upper bar,
/// as a painter draws a window.
pub(super) fn glints([a, b, c, d]: [[f32; 3]; 4], out: [f32; 3]) -> [Generator; 2] {
    let at = |u: f32, v: f32| {
        [0, 1, 2]
            .map(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (d[k] * (1.0 - u) + c[k] * u) * v)
    };
    let across = [0, 1, 2].map(|k| b[k] - a[k]);
    let wide = across.iter().map(|v| v * v).sum::<f32>().sqrt();
    [
        strap(
            at(0.32, 0.36),
            at(0.57, 1.0),
            out,
            [0.115 * wide, 0.012],
            Coat::Glint,
        ),
        strap(
            at(0.53, 0.46),
            at(0.74, 1.0),
            out,
            [0.045 * wide, 0.011],
            Coat::Glint,
        ),
    ]
}

/// A leg from `hip` to `foot`: a strut in gold foil, a thin brace from
/// `brace` to its knee, and a dish to stand on.
pub(super) fn leg(hip: [f32; 3], foot: [f32; 3], brace: [f32; 3], thick: f32) -> Vec<Generator> {
    let [x, y, z] = foot;
    let ankle = [x, y + 0.5 * thick, z];
    let knee = [0, 1, 2].map(|i| ankle[i] + 0.36 * (hip[i] - ankle[i]));
    let rod = |a: [f32; 3], b: [f32; 3], r: [f32; 2], coat: Coat| {
        limb(
            &[[a[0], a[1], a[2], r[0]], [b[0], b[1], b[2], r[1]]],
            [10, 2],
            coat,
        )
    };
    vec![
        rod(hip, knee, [thick, thick], Coat::Gold),
        rod(knee, ankle, [0.62 * thick, 0.62 * thick], Coat::Silver),
        rod(brace, knee, [0.45 * thick, 0.45 * thick], Coat::Gold),
        cut_round(
            &[
                (0.0, 0.0),
                (2.6 * thick, 0.0),
                (3.2 * thick, 0.55 * thick),
                (2.9 * thick, 0.62 * thick),
                (0.0, 0.35 * thick),
            ],
            14,
            [x, y - 0.01, z],
            Coat::Gold,
        ),
    ]
}

/// A path's lamp: a white stem that swells out of the ground, an orange
/// collar and a globe of warm light. `burns` gives it a real light.
pub(super) fn globe_lamp([x, y, z]: [f32; 3], high: f32, burns: bool) -> Vec<Generator> {
    let r = 0.075 * high + 0.03;
    let stem = [
        (0.0, 0.0),
        (0.95 * r, 0.0),
        (0.85 * r, 0.05 * high),
        (0.30 * r, 0.22 * high),
        (0.26 * r, 0.70 * high),
        (0.62 * r, 0.86 * high),
        (0.0, 0.87 * high),
    ];
    let globe = boss(
        [r, r, r],
        [10, 16],
        [x, y + 0.86 * high + 0.86 * r, z],
        Coat::Lamp,
    );
    let globe = if burns {
        lit(globe, Lamp::Bulb { over: high })
    } else {
        globe
    };
    vec![
        firm(thrown(&stem, 12, [x, y, z], Coat::White)),
        cut_round(
            &[
                (0.55 * r, 0.80 * high),
                (0.86 * r, 0.86 * high),
                (0.90 * r, 0.90 * high),
                (0.70 * r, 0.90 * high),
            ],
            14,
            [x, y, z],
            Coat::Orange,
        ),
        globe,
    ]
}

/// A bottle, a tank, a small round-ended thing: upright on `foot`.
pub(super) fn bottle(
    [x, y, z]: [f32; 3],
    [r, high]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    cushion(
        [r, high / 2.0, r],
        [0.42, 1.0],
        [10, 16],
        [x, y + high / 2.0, z],
        coat,
    )
}

/// A round rod.
pub(super) fn rod(a: [f32; 3], b: [f32; 3], r: f32, coat: Coat) -> Generator {
    limb(
        &[[a[0], a[1], a[2], r], [b[0], b[1], b[2], r]],
        [8, 2],
        coat,
    )
}

/// The struts, the middles and the panes of a glass dome.
pub(super) struct Geodesic {
    pub knots: Vec<[f32; 3]>,
    pub struts: Vec<[usize; 2]>,
    pub panes: Vec<[usize; 3]>,
}

/// Half an icosahedron with every edge halved, blown up to a ball of radius
/// `r` round `middle`: 26 knots, 65 struts, 40 panes, its foot a
/// ten-sided ring with an even side to the front.
pub(super) fn geodesic(middle: [f32; 3], r: f32) -> Geodesic {
    // The twelve corners: a pole each, and two rings of five.
    let ring = |i: usize, up: f32, half: f32| {
        let a = TAU * (i as f32 + half) / 5.0 + FRAC_PI_2;
        let level = (1.0 - up * up).sqrt();
        [level * a.cos(), up, level * a.sin()]
    };
    let up = 1.0 / 5.0_f32.sqrt();
    let mut corners = vec![[0.0, 1.0, 0.0]];
    corners.extend((0..5).map(|i| ring(i, up, 0.0)));
    corners.extend((0..5).map(|i| ring(i, -up, 0.5)));
    let mut faces = Vec::new();
    for i in 0..5 {
        let next = (i + 1) % 5;
        faces.push([0, 1 + i, 1 + next]);
        faces.push([1 + i, 6 + i, 1 + next]);
        faces.push([1 + i, 6 + (i + 4) % 5, 6 + i]);
    }
    let mut out = Geodesic {
        knots: Vec::new(),
        struts: Vec::new(),
        panes: Vec::new(),
    };
    let knot = |out: &mut Geodesic, p: [f32; 3]| {
        let long = p.iter().map(|v| v * v).sum::<f32>().sqrt();
        let at = [0, 1, 2].map(|k| middle[k] + p[k] / long * r);
        let known = |q: &[f32; 3]| (0..3).all(|k| (q[k] - at[k]).abs() < 1e-3);
        out.knots.iter().position(known).unwrap_or_else(|| {
            out.knots.push(at);
            out.knots.len() - 1
        })
    };
    for [a, b, c] in faces {
        let half = |a: usize, b: usize| [0, 1, 2].map(|k| (corners[a][k] + corners[b][k]) / 2.0);
        let [p, q, s] = [corners[a], corners[b], corners[c]];
        let [pq, qs, sp] = [half(a, b), half(b, c), half(c, a)];
        for pane in [[p, pq, sp], [pq, q, qs], [sp, qs, s], [pq, qs, sp]] {
            if pane.iter().any(|corner| corner[1] < -0.01) {
                continue;
            }
            let pane = pane.map(|corner| knot(&mut out, corner));
            for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                let strut = [pane[a].min(pane[b]), pane[a].max(pane[b])];
                if !out.struts.contains(&strut) {
                    out.struts.push(strut);
                }
            }
            out.panes.push(pane);
        }
    }
    out
}

/// A flat band round the upright through `foot`, from the first of `ends` to
/// the second - how far out, how high - in `n` straight pieces. A turned
/// shape would close itself with a disc, for it always reaches its axis.
pub(super) fn flat_ring(
    foot: [f32; 3],
    ends: [(f32, f32); 2],
    n: usize,
    thick: f32,
    coat: Coat,
) -> Vec<Generator> {
    let [(r, y), (s, z)] = ends;
    let tilt = quat_x((z - y).atan2(s - r));
    let long = (s - r).hypot(z - y);
    let mid = (r + s) / 2.0;
    (0..n)
        .map(|i| {
            let turn = TAU * (i as f32 + 0.5) / n as f32;
            let more = 0.004 * (i % 2) as f32;
            let wide = 2.0 * r.max(s) * (TAU / n as f32 / 2.0).tan() + 0.004;
            tipped(
                slab(
                    [wide, thick + more, long - more],
                    plus(
                        foot,
                        crate::catalogue::items::util::round(turn, mid, (y + z) / 2.0),
                    ),
                    coat,
                ),
                quat_mul(facing(turn), tilt),
            )
        })
        .collect()
}

/// A round-topped passage along Z about `x`, from `front` to `back`: solid
/// sides, a vault of strips, the triple stripe along it and an orange bow
/// round its mouth. `sill` is what one walks on, `spring` where the vault
/// begins.
pub(super) fn passage(
    x: f32,
    [front, back]: [f32; 2],
    [sill, spring]: [f32; 2],
    r: f32,
) -> Vec<Generator> {
    const STRIPS: usize = 7;
    let mid = (front + back) / 2.0;
    let long = back - front;
    let arch = |turn: f32, z: f32| [x - r * turn.cos(), spring + r * turn.sin(), z];
    let mut parts = Vec::new();
    for i in 0..STRIPS {
        let [a, b] = [i, i + 1].map(|k| std::f32::consts::PI * k as f32 / STRIPS as f32);
        let turn = (a + b) / 2.0;
        parts.push(strap(
            arch(a, mid),
            arch(b, mid),
            [-turn.cos(), turn.sin(), 0.0],
            [long + 0.004 * (i % 2) as f32, 0.055],
            Coat::White,
        ));
    }
    let high = spring - sill + 0.10;
    for e in [-1.0, 1.0] {
        parts.push(firm(slab(
            [0.08, high, long - 0.02],
            [x + e * r, sill - 0.04 + high / 2.0, mid],
            Coat::White,
        )));
        for (up, high, coat) in [
            (0.52, 0.055, Coat::Amber),
            (0.595, 0.085, Coat::Orange),
            (0.675, 0.055, Coat::Red),
        ] {
            parts.push(slab(
                [0.11, high, long + 0.012],
                [x + e * r, sill + up, mid],
                coat,
            ));
        }
    }
    let mut bow = vec![[x - r, sill - 0.02, front, 0.065]];
    bow.extend((0..=8).map(|k| {
        let [x, y, z] = arch(std::f32::consts::PI * k as f32 / 8.0, front);
        [x, y, z, 0.065]
    }));
    bow.push([x + r, sill - 0.02, front, 0.065]);
    parts.push(limb(&bow, [8, 2], Coat::Orange));
    parts
}

/// The light on some panes of a dome: two slanting streaks that come down
/// from the pane's upper bar.
pub(super) fn gleams(pane: [[f32; 3]; 3], middle: [f32; 3]) -> [Generator; 2] {
    use bevy::math::Vec3;
    let [a, b, c, m] = [pane[0], pane[1], pane[2], middle].map(Vec3::from);
    let mid = (a + b + c) / 3.0;
    let out = (mid - m).normalize();
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Z);
    let side = up.cross(out);
    let slant = (up * 0.9 + side * 0.45).normalize();
    // How far it is from a point on the pane to the bar it slants up to.
    let bar = |at: Vec3| {
        [(a, b), (b, c), (c, a)]
            .into_iter()
            .filter_map(|(p, q)| {
                let away = (q - p).cross(out);
                let away = away * (p - mid).dot(away).signum();
                let toward = slant.dot(away);
                (toward > 1.0e-4).then(|| (p - at).dot(away) / toward)
            })
            .fold(f32::MAX, f32::min)
    };
    let streak = |off: f32, long: f32, wide: f32, thick: f32| {
        let at = mid + side * off;
        let at = at + slant * (bar(at) - long);
        strap(
            (at - slant * long).to_array(),
            (at + slant * long).to_array(),
            out.to_array(),
            [wide, thick],
            Coat::Glint,
        )
    };
    let size = (a - b).length();
    [
        streak(-0.05 * size, 0.24 * size, 0.075 * size, 0.012),
        streak(0.10 * size, 0.15 * size, 0.030 * size, 0.011),
    ]
}

/// A cat that sits and looks along `turn`.
pub(super) fn cat(foot: [f32; 3], turn: Fp4, coat: Coat) -> Vec<Generator> {
    let on = |v: [f32; 3]| plus(foot, turned(turn, v));
    let put = |part: Generator| tipped(part, turn);
    let mut parts = vec![
        put(boss(
            [0.085, 0.125, 0.115],
            [8, 12],
            on([0.0, 0.115, 0.03]),
            coat,
        )),
        put(boss(
            [0.072, 0.066, 0.070],
            [8, 12],
            on([0.0, 0.275, -0.045]),
            coat,
        )),
        put(boss(
            [0.040, 0.070, 0.030],
            [6, 10],
            on([0.0, 0.13, -0.075]),
            Coat::White,
        )),
        limb(
            &[
                [0.07, 0.03, 0.12],
                [0.16, 0.025, 0.09],
                [0.17, 0.03, -0.02],
                [0.12, 0.035, -0.08],
            ]
            .map(|v| {
                let [x, y, z] = on(v);
                [x, y, z, 0.020]
            }),
            [6, 3],
            coat,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(limb(
            &[
                on([e * 0.040, 0.315, -0.045]),
                on([e * 0.050, 0.372, -0.045]),
            ]
            .iter()
            .zip([0.026, 0.010])
            .map(|(&[x, y, z], r)| [x, y, z, r])
            .collect::<Vec<_>>(),
            [6, 2],
            coat,
        ));
        parts.push(put(slab(
            [0.014, 0.018, 0.010],
            on([e * 0.026, 0.285, -0.112]),
            Coat::Navy,
        )));
    }
    parts
}

/// A slope a visitor walks up: `wide`, from the ground at `from` along Z to
/// `to`, where it is `rise` high.
pub(super) fn ramp(x: f32, [from, to]: [f32; 2], rise: f32, wide: f32, coat: Coat) -> Generator {
    use crate::catalogue::items::util::wedge;
    let long = (to - from).abs();
    let turn = if to > from {
        quat_y(std::f32::consts::PI)
    } else {
        id_quat()
    };
    // Its foot lies in the ground, under that of what it leads to.
    const SUNK: f32 = 0.015;
    firm(prim(
        wedge([wide, rise + SUNK, long], coat.into()),
        [x, (rise - SUNK) / 2.0, (from + to) / 2.0],
        turn,
    ))
}

/// A flat strap from `a` to `b`, `wide` and `thick`, its broad side toward
/// `out`.
pub(super) fn strap(
    a: [f32; 3],
    b: [f32; 3],
    out: [f32; 3],
    [wide, thick]: [f32; 2],
    coat: Coat,
) -> Generator {
    use bevy::math::{Mat3, Quat, Vec3};
    let [a, b, out] = [a, b, out].map(Vec3::from);
    let long = (b - a).length();
    let along = (b - a) / long;
    let side = out.cross(along).normalize();
    let face = side.cross(along);
    let turn = Quat::from_mat3(&Mat3::from_cols(side, along, face));
    tipped(
        slab([wide, long, thick], ((a + b) / 2.0).to_array(), coat),
        Fp4(turn.to_array()),
    )
}

/// The turn that lays an upright drum down along X.
pub(super) fn lying_x() -> Fp4 {
    crate::catalogue::items::util::quat_z(-FRAC_PI_2)
}

/// A solar panel, `wide` along its X and `long` along its Z, its middle at
/// `at`, its cells to its own top: a gold frame, ribs at its back. Without
/// `cells` only the frame is left of it.
pub(super) fn panel(
    at: [f32; 3],
    turn: Fp4,
    [wide, long]: [f32; 2],
    cells: bool,
) -> Vec<Generator> {
    use crate::catalogue::items::util::with_face;
    use crate::pds::generator::FaceKey;
    let bar = |size: [f32; 3], v: [f32; 3], coat: Coat| {
        tipped(slab(size, plus(at, turned(turn, v)), coat), turn)
    };
    let mut parts = Vec::new();
    if cells {
        let mut field = bar([wide - 0.03, 0.045, long - 0.03], [0.0; 3], Coat::White);
        field.kind = with_face(field.kind, FaceKey::Top, Coat::Cells.into());
        parts.push(field);
    }
    for e in [-1.0, 1.0] {
        parts.push(bar(
            [wide + 0.05, 0.075, 0.06],
            [0.0, 0.004, e * long / 2.0],
            Coat::Gold,
        ));
        parts.push(bar(
            [0.06, 0.066, long - 0.02],
            [e * wide / 2.0, 0.003, 0.0],
            Coat::Gold,
        ));
        parts.push(bar(
            [0.05, 0.06, long - 0.05],
            [e * 0.24 * wide, -0.045, 0.0],
            Coat::Orange,
        ));
    }
    parts.push(bar(
        [wide - 0.05, 0.070, 0.05],
        [0.0, 0.003, 0.0],
        Coat::Gold,
    ));
    parts
}

/// A band that follows a turned shape's `outline` from `low` to `high`,
/// standing `proud` of it.
pub(super) fn girdle(
    outline: &[(f32, f32)],
    [low, high]: [f32; 2],
    proud: f32,
    foot: [f32; 3],
    coat: Coat,
) -> Generator {
    let wide = |y: f32| {
        let at = outline
            .windows(2)
            .find(|ends| ends[0].1 <= y && y <= ends[1].1);
        at.map_or(0.0, |ends| {
            let [(r, a), (s, b)] = [ends[0], ends[1]];
            r + (s - r) * (y - a) / (b - a).max(1e-4)
        })
    };
    let mid = (low + high) / 2.0;
    let out = [low, mid, high].map(|y| (wide(y) + proud, y));
    let back = [high, mid, low].map(|y| (wide(y) - 0.02, y));
    cut_round(&[out, back].concat(), 28, foot, coat)
}
