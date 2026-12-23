//! The painted figure of each mood group, cut out of flat pieces in a square
//! of -1 to 1, X across and Y up.
//!
//! None of them is an emblem of anybody, and none is a letter: a cog, a
//! wheatsheaf, a scallop, a moth. Some would be one in the wrong paint, so
//! ask [`worn`] what to lay a figure in on a fin, a flank or a sail. A craft shows hers where a real one is
//! painted - transom and bows, a door, the head of a sail - at whatever size
//! the place has.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6, PI, TAU};

use crate::catalogue::items::steampunk::wrought::P;
use crate::seeded_defaults::avatar::mood::Mood;

use bevy::math::Vec3;

use super::{Coat, Work, faced, stock};

/// A regular polygon.
fn round([x, y]: P, r: f32, n: usize, from: f32) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = from + TAU * i as f32 / n as f32;
            [x + r * a.cos(), y + r * a.sin()]
        })
        .collect()
}

/// A leaf that grows from `[x, y]` along the angle `way`.
fn blade([x, y]: P, long: f32, half: f32, way: f32) -> Vec<P> {
    let (s, c) = way.sin_cos();
    [
        [0.0, 0.0],
        [long * 0.55, -half],
        [long, 0.0],
        [long * 0.55, half],
    ]
    .map(|[u, v]| [x + u * c - v * s, y + u * s + v * c])
    .to_vec()
}

fn bar(a: P, b: P, wide: f32) -> Vec<P> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    let n = [-d[1] / l * wide / 2.0, d[0] / l * wide / 2.0];
    vec![
        [a[0] - n[0], a[1] - n[1]],
        [b[0] - n[0], b[1] - n[1]],
        [b[0] + n[0], b[1] + n[1]],
        [a[0] + n[0], a[1] + n[1]],
    ]
}

/// A ring of `n` bars.
fn ring(r: f32, n: usize, from: f32, wide: f32) -> Vec<Vec<P>> {
    let p = round([0.0; 2], r, n, from);
    (0..n).map(|i| bar(p[i], p[(i + 1) % n], wide)).collect()
}

fn polar(r: f32, a: f32) -> P {
    [r * a.cos(), r * a.sin()]
}

/// The pieces of `mood`'s figure, each of them convex.
pub(crate) fn pieces(mood: Mood) -> Vec<Vec<P>> {
    let sides = [-1.0f32, 1.0];
    match mood {
        // A cell with a core and three struts.
        Mood::Neon => {
            let mut o = ring(0.88, 6, FRAC_PI_2, 0.15);
            o.push(round([0.0; 2], 0.32, 6, FRAC_PI_2));
            o.extend(
                [FRAC_PI_6, 5.0 * FRAC_PI_6, 1.5 * PI]
                    .map(|a| bar(polar(0.42, a), polar(0.74, a), 0.12)),
            );
            o
        }
        // A cog.
        Mood::Steam => {
            let mut o = ring(0.56, 8, PI / 8.0, 0.26);
            o.extend((0..8).map(|i| {
                let a = i as f32 * FRAC_PI_4;
                bar(polar(0.55, a), polar(0.95, a), 0.25)
            }));
            o.push(round([0.0; 2], 0.18, 6, 0.0));
            o
        }
        // Three gables, one over the other.
        Mood::Martial => [0.80f32, 0.22, -0.36]
            .into_iter()
            .flat_map(|y| {
                [
                    vec![
                        [-0.82, y - 0.86],
                        [0.0, y - 0.32],
                        [0.0, y],
                        [-0.82, y - 0.54],
                    ],
                    vec![
                        [0.0, y - 0.32],
                        [0.82, y - 0.86],
                        [0.82, y - 0.54],
                        [0.0, y],
                    ],
                ]
            })
            .collect(),
        // A sun.
        Mood::Regal => {
            let mut o = vec![round([0.0; 2], 0.38, 10, 0.0)];
            o.extend((0..12).map(|i| {
                let a = i as f32 * TAU / 12.0;
                blade(polar(0.44, a), [0.52, 0.36][i % 2], 0.09, a)
            }));
            o
        }
        // What the cat left of a fish.
        Mood::Grubby => {
            let mut o = vec![
                bar([-0.55, 0.0], [0.62, 0.0], 0.10),
                vec![[-0.96, 0.0], [-0.62, -0.32], [-0.42, 0.0], [-0.62, 0.32]],
                vec![[0.58, 0.0], [0.94, -0.38], [0.82, 0.0], [0.94, 0.38]],
            ];
            o.extend(
                [(-0.28, 0.42), (-0.05, 0.38), (0.18, 0.30), (0.38, 0.21)]
                    .map(|(x, h): (f32, f32)| bar([x, -h], [x + 0.10, h], 0.085)),
            );
            o
        }
        // A stepped mound and the disc over it.
        Mood::Historic => {
            let mut o: Vec<Vec<P>> = [(-0.90f32, 0.95f32), (-0.56, 0.72), (-0.22, 0.48)]
                .into_iter()
                .map(|(y, w)| vec![[-w, y], [w, y], [w, y + 0.28], [-w, y + 0.28]])
                .collect();
            o.push(round([0.0, 0.50], 0.32, 8, PI / 8.0));
            o
        }
        // A scallop: ribs with round ends and a gap between them. Pointed ones
        // make a leaf of it.
        Mood::Coastal => {
            let from = |r: f32, a: f32| {
                let [x, y] = polar(r, a);
                [x, y - 0.66]
            };
            let mut o: Vec<Vec<P>> = (-3i32..=3)
                .map(|i| {
                    let long = [1.58, 1.52, 1.36, 1.10][i.unsigned_abs() as usize];
                    let a = FRAC_PI_2 + i as f32 * 0.35;
                    vec![
                        from(0.06, a),
                        from(long * 0.86, a - 0.155),
                        from(long * 0.99, a - 0.078),
                        from(long * 0.99, a + 0.078),
                        from(long * 0.86, a + 0.155),
                    ]
                })
                .collect();
            o.push(vec![
                [-0.38, -0.94],
                [0.38, -0.94],
                [0.20, -0.58],
                [-0.20, -0.58],
            ]);
            o
        }
        // A stag's head. Never a moon with a star by it: that is on the flags of
        // the real world, and a fin or a sail is where flags are looked for.
        Mood::NorseFey => {
            let mut o = vec![vec![
                [-0.13, -0.92],
                [0.13, -0.92],
                [0.27, -0.22],
                [0.17, 0.02],
                [-0.17, 0.02],
                [-0.27, -0.22],
            ]];
            for e in sides {
                let mut ear = vec![
                    [e * 0.22, -0.20],
                    [e * 0.62, -0.22],
                    [e * 0.50, -0.02],
                    [e * 0.20, -0.06],
                ];
                // Wound the same way on either side.
                if e < 0.0 {
                    ear.reverse();
                }
                o.push(ear);
                // The beam of an antler, bent once, and its two tines.
                for (from, to, wide) in [
                    ([0.10, -0.02], [0.46, 0.30], 0.13),
                    ([0.43, 0.25], [0.62, 0.90], 0.12),
                    ([0.30, 0.14], [0.18, 0.62], 0.11),
                    ([0.48, 0.36], [0.90, 0.56], 0.11),
                ] {
                    let [a, b]: [P; 2] = [from, to].map(|[x, y]: P| [e * x, y]);
                    o.push(bar(a, b, wide));
                }
            }
            o
        }
        // Three lozenges between two bands.
        Mood::Working => {
            let mut o: Vec<Vec<P>> = [(-0.66f32, 0.44f32), (0.0, 0.62), (0.66, 0.44)]
                .into_iter()
                .map(|(x, h)| vec![[x - 0.31, 0.0], [x, -h], [x + 0.31, 0.0], [x, h]])
                .collect();
            o.extend([-0.82, 0.82].map(|y| bar([-0.98, y], [0.98, y], 0.13)));
            o
        }
        // A moth.
        Mood::Sepulchral => {
            let mut o = vec![blade([0.0, -0.64], 1.20, 0.10, FRAC_PI_2)];
            for e in sides {
                // Wound the same way on either side.
                let wing = |mut p: Vec<P>| {
                    if e < 0.0 {
                        p.reverse();
                    }
                    p
                };
                o.push(wing(vec![
                    [e * 0.08, 0.12],
                    [e * 0.32, -0.08],
                    [e * 0.88, 0.16],
                    [e * 0.97, 0.72],
                ]));
                o.push(wing(vec![
                    [e * 0.08, -0.06],
                    [e * 0.15, -0.42],
                    [e * 0.52, -0.74],
                    [e * 0.64, -0.16],
                ]));
                o.push(bar([e * 0.04, 0.46], [e * 0.28, 0.88], 0.07));
            }
            o
        }
        // An hourglass.
        Mood::Buccaneer => {
            let mut o = vec![
                vec![[-0.08, 0.0], [0.08, 0.0], [0.50, 0.74], [-0.50, 0.74]],
                vec![[-0.50, -0.74], [0.50, -0.74], [0.08, 0.0], [-0.08, 0.0]],
            ];
            for e in sides {
                o.push(bar([-0.70, e * 0.84], [0.70, e * 0.84], 0.19));
                o.push(bar([e * 0.60, -0.76], [e * 0.60, 0.76], 0.10));
            }
            o
        }
        // An ear of wheat.
        Mood::Agrarian => {
            let mut o = vec![
                bar([0.0, -0.95], [0.0, 0.45], 0.08),
                blade([0.0, 0.40], 0.56, 0.13, FRAC_PI_2),
            ];
            for e in sides {
                for y in [-0.28, 0.04, 0.36] {
                    o.push(blade([0.0, y], 0.46, 0.12, FRAC_PI_2 - e * 0.72));
                }
                o.push(blade([0.0, -0.76], 0.62, 0.08, FRAC_PI_2 - e * 1.0));
            }
            o
        }
    }
}

/// `mood`'s figure, `half` across from its middle at the origin to its edge,
/// facing +Z.
pub(crate) fn figure(mood: Mood, coat: Coat, half: f32) -> Work {
    let mut w = Work::new();
    for piece in pieces(mood) {
        let outline: Vec<P> = piece.iter().map(|p| p.map(|v| v * half)).collect();
        w.sheet(coat, &outline, 0.0);
    }
    w
}

/// The same on a face that is not flat, piece by piece: `on` says where the
/// point `[across, up]` of the figure lies, in metres from its middle, and
/// which way the face looks there.
pub(crate) fn laid(
    mood: Mood,
    coat: Coat,
    half: f32,
    on: impl Fn([f32; 2]) -> (Vec3, Vec3),
) -> Work {
    let mut w = Work::new();
    for piece in pieces(mood) {
        let n = piece.len() as f32;
        let middle = [0, 1].map(|k| piece.iter().map(|p| p[k]).sum::<f32>() / n);
        let (at, out) = on(middle.map(|v| v * half));
        let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
        let outline: Vec<P> = piece
            .iter()
            .map(|p| [0, 1].map(|k| (p[k] - middle[k]) * half))
            .collect();
        w.sheet_turned(coat, &outline, at.to_array(), faced(up, out));
    }
    w
}

/// Whether a figure in `a` on `b` is in the colours of flags and of air
/// forces' marks: white, red and blue, any two of them. A leaf in red on
/// white or a sun in white on blue is read as a state's, whoever drew it.
pub(crate) fn flags(a: Coat, b: Coat) -> bool {
    /// 0 white, 1 red, 2 blue.
    fn hue(c: Coat) -> Option<u8> {
        let [r, g, b] = c.rgb();
        let most = r.max(g).max(b);
        let strong = most - r.min(g).min(b) > 0.30 * most;
        if !strong {
            (c.luma() > 0.45).then_some(0)
        } else if r == most && g < 0.45 * r && b < 0.60 * r {
            Some(1)
        } else {
            (b == most && r < 0.75 * b).then_some(2)
        }
    }
    matches!((hue(a), hue(b)), (Some(a), Some(b)) if a != b)
}

/// What `mood`'s figure is laid in on `ground`: in `coat`, unless that makes
/// a real emblem of it, and then in brass. It takes two of white, red and
/// blue and one of two shapes: a light sun on navy is a state's, and so is
/// something like a leaf in red on white. A cog or a stag is nobody's in any
/// paint.
pub(crate) fn worn(mood: Mood, coat: Coat, ground: Coat) -> Coat {
    if matches!(mood, Mood::Regal | Mood::Coastal) && flags(coat, ground) {
        stock::BRASS
    } else {
        coat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sun and a scallop give way to brass where their paint would make a
    /// flag of them, and there only, and the brass can be told from what it
    /// lies on; any other figure keeps its paint.
    #[test]
    fn a_sun_or_a_scallop_is_never_painted_as_a_flags() {
        let coat = |rgb| Coat::new(rgb, 0.5);
        let state = [
            stock::LIME,
            coat([0.55, 0.06, 0.05]),
            coat([0.04, 0.08, 0.30]),
        ];
        let others = [
            coat([0.90, 0.68, 0.10]),
            coat([0.06, 0.26, 0.08]),
            stock::SHADE,
        ];
        for (i, a) in state.into_iter().enumerate() {
            for (j, b) in state.into_iter().enumerate() {
                assert_eq!(flags(a, b), i != j, "{a:?} on {b:?}");
                for mood in [Mood::Regal, Mood::Coastal] {
                    let on = worn(mood, a, b);
                    assert!(!flags(on, b), "{mood:?}: {on:?} on {b:?}");
                    assert_eq!(on == a, i == j);
                    assert!(i == j || (on.luma() - b.luma()).abs() > 0.16);
                }
                assert!(worn(Mood::NorseFey, a, b) == a && worn(Mood::Steam, a, b) == a);
            }
            for c in others {
                assert!(worn(Mood::Regal, c, a) == c && worn(Mood::Coastal, a, c) == a);
            }
        }
    }
}
