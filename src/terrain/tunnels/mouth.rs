//! What stands in a tunnel's mouths, and along it: hewn blocks, an arch of
//! cut stones, a mine's props, a concrete collar, rings of steel.
//!
//! None of it covers a gap, for there is none. It stands outside the clear
//! way - all but a mine's props, which stand along its walls - and is made of
//! blocks of six faces.

use bevy::math::{DVec2, DVec3};

use super::dig::{Grid, hash};
use super::way::{Ring, Way, spring};
use crate::pds::TunnelMade;

/// A block's corners, its colour (linear) and the daylight on it.
pub(super) struct Block {
    pub corners: [DVec3; 8],
    pub colour: [f32; 3],
    pub light: f64,
    /// Whether one can run into it: not into a rib no thicker than a hand.
    pub solid: bool,
}

impl Block {
    /// Its faces, four corners each and turned out, with the way each faces.
    pub fn faces(&self) -> impl Iterator<Item = ([DVec3; 4], DVec3)> + '_ {
        // Bit 0 is one way through it, bit 1 the second, bit 2 the third.
        const FACES: [[usize; 4]; 6] = [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ];
        let middle = self.corners.iter().sum::<DVec3>() / 8.0;
        FACES.into_iter().filter_map(move |face| {
            let mut quad = face.map(|n| self.corners[n]);
            let mut out = (quad[2] - quad[0]).cross(quad[3] - quad[1]);
            if out.length_squared() < 1e-10 {
                return None;
            }
            if out.dot(quad.iter().sum::<DVec3>() / 4.0 - middle) < 0.0 {
                quad.reverse();
                out = -out;
            }
            Some((quad, out.normalize()))
        })
    }
}

/// A mouth: the ring the hill closes over, and which way is out.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mouth {
    pub ring: Ring,
    pub out: DVec2,
    /// How far out of the hill a built mouth stands (m): to where its arch
    /// is seen down to its knees, and no further than it is high.
    pub stands: f64,
}

/// How far out of `ring` along `out` the land falls under `y`, in steps of a
/// hand's breadth and at most `far`; from `aside` off the ring's middle.
fn out_to(grid: &Grid, ring: &Ring, out: DVec2, aside: f64, y: f64, far: f64) -> f64 {
    let from = ring.at + ring.on.perp() * aside;
    let mut along = 0.0;
    while along < far && grid.height(from + out * along) > y {
        along += 0.2;
    }
    along
}

/// The mouths of `way`: one of a cave, two of a way through.
pub(super) fn mouths(way: &Way, grid: &Grid) -> Vec<Mouth> {
    let over = |ring: &Ring| grid.height(ring.at) - (ring.floor + ring.high);
    let find = |rings: &mut dyn Iterator<Item = &Ring>, sign: f64| {
        let mut before: Option<(Ring, f64)> = None;
        for ring in rings {
            let here = over(ring);
            if here > 0.0 {
                let ring = before.map_or(*ring, |(was, under)| {
                    between(&was, ring, under / (under - here))
                });
                let out = ring.on * sign;
                let knees = ring.floor + 0.3 * ring.high;
                return Some(Mouth {
                    ring,
                    out,
                    stands: out_to(grid, &ring, out, 0.0, knees, ring.high),
                });
            }
            before = Some((*ring, here));
        }
        None
    };
    let first = find(&mut way.rings.iter(), -1.0);
    let last = (!way.cave)
        .then(|| find(&mut way.rings.iter().rev(), 1.0))
        .flatten();
    first.into_iter().chain(last).collect()
}

fn between(a: &Ring, b: &Ring, share: f64) -> Ring {
    let mix = |a: f64, b: f64| a + (b - a) * share;
    Ring {
        at: a.at.lerp(b.at, share),
        on: a.on.lerp(b.on, share).normalize_or(a.on),
        along: mix(a.along, b.along),
        half: mix(a.half, b.half),
        floor: mix(a.floor, b.floor),
        high: mix(a.high, b.high),
        open: mix(a.open, b.open),
        light: mix(a.light, b.light),
    }
}

/// A ring's outline from its left foot over its crown to its right one, in
/// `count` even stretches: each place, sideways and up, and the way out of
/// the tunnel there.
fn outline(ring: &Ring, made: TunnelMade, count: usize) -> Vec<(DVec2, DVec2)> {
    let spring = spring(made);
    let mut line = vec![DVec2::new(-ring.half, 0.0)];
    for n in 0..=24 {
        let u = -(std::f64::consts::PI * f64::from(n) / 24.0).cos();
        line.push(DVec2::new(u * ring.half, ring.vault(u, spring)));
    }
    line.push(DVec2::new(ring.half, 0.0));
    let long: f64 = line.windows(2).map(|r| r[0].distance(r[1])).sum();
    let place = |along: f64| {
        let mut left = along;
        for run in line.windows(2) {
            let far = run[0].distance(run[1]);
            if left <= far && far > 0.0 {
                let way = (run[1] - run[0]) / far;
                return (run[0] + way * left, way.perp());
            }
            left -= far;
        }
        (line[line.len() - 1], DVec2::X)
    };
    (0..=count)
        .map(|n| place(long * n as f64 / count as f64))
        .collect()
}

fn outline_length(ring: &Ring, made: TunnelMade) -> f64 {
    outline(ring, made, 64)
        .windows(2)
        .map(|r| r[0].0.distance(r[1].0))
        .sum()
}

/// A block of an arch: the stretch between two of an outline's places, from
/// `inner` to `outer` metres off it, and from `back` to `front` metres out of
/// the mouth.
struct Stretch {
    inner: f64,
    outer: [f64; 2],
    back: f64,
    front: f64,
}

fn arch(mouth: &Mouth, ends: [(DVec2, DVec2); 2], stretch: &Stretch) -> [DVec3; 8] {
    let side = mouth.ring.on.perp();
    let mut corners = [DVec3::ZERO; 8];
    for (n, corner) in corners.iter_mut().enumerate() {
        let (at, off) = ends[n & 1];
        let away = if n & 2 == 0 {
            stretch.inner
        } else {
            stretch.outer[n & 1]
        };
        let out = if n & 4 == 0 {
            stretch.back
        } else {
            stretch.front
        };
        let p = at + off * away;
        // Its feet stand in the ground.
        let y = if at.y <= 1e-9 { -0.6 } else { p.y };
        let plan = mouth.ring.at + side * p.x + mouth.out * out;
        *corner = DVec3::new(plan.x, mouth.ring.floor + y, plan.y);
    }
    corners
}

/// A beam from `from` to `to`, `thick` metres square, `level` the way across
/// it that lies level.
fn beam(from: DVec3, to: DVec3, level: DVec3, thick: f64) -> [DVec3; 8] {
    let other = (to - from).normalize_or(DVec3::Y).cross(level);
    let mut corners = [DVec3::ZERO; 8];
    for (n, corner) in corners.iter_mut().enumerate() {
        let end = if n & 1 == 0 { from } else { to };
        let sign = |bit: usize| if n & bit == 0 { -0.5 } else { 0.5 };
        *corner = end + (level * sign(2) + other * sign(4)) * thick;
    }
    corners
}

/// A boulder of radius `big` about `at`: a block whose corners `luck` pulls
/// about, turned so that `away` runs through it.
fn boulder(at: DVec3, away: DVec3, big: f64, luck: impl Fn(usize) -> f64) -> [DVec3; 8] {
    let up = if away.y.abs() < 0.9 {
        DVec3::Y
    } else {
        DVec3::X
    };
    let across = away.cross(up).normalize_or(DVec3::X);
    let other = away.cross(across);
    let turn = luck(24) * 1.5;
    let (across, other) = (
        across * turn.cos() + other * turn.sin(),
        other * turn.cos() - across * turn.sin(),
    );
    let mut corners = [DVec3::ZERO; 8];
    for (n, corner) in corners.iter_mut().enumerate() {
        let reach = |bit: usize, most: f64| {
            let far = most * (0.7 + 0.3 * luck(n * 3 + bit / 2));
            if n & bit == 0 { -far } else { far }
        };
        *corner =
            at + (away * reach(1, 0.85) + across * reach(2, 1.0) + other * reach(4, 0.9)) * big;
    }
    corners
}

fn shade(colour: [f32; 3], by: f64) -> [f32; 3] {
    colour.map(|c| c * by as f32)
}

const STONE: [f32; 3] = [0.34, 0.31, 0.27];
const TIMBER: [f32; 3] = [0.17, 0.10, 0.055];
pub(super) const CONCRETE: [f32; 3] = [0.40, 0.40, 0.385];
pub(super) const STEEL: [f32; 3] = [0.22, 0.24, 0.25];

/// Everything that stands in and before `way`, whose record's seed is `seed`.
pub(super) fn frames(way: &Way, grid: &Grid, made: TunnelMade, seed: u32) -> Vec<Block> {
    let mouths = mouths(way, grid);
    let mut blocks = Vec::new();
    for (which, mouth) in mouths.iter().enumerate() {
        let ring = &mouth.ring;
        let luck = |n: usize, salt: u32| hash([seed, which as u32, n as u32, salt]);
        let long = outline_length(ring, made);
        let size = (ring.high / 4.0).clamp(0.7, 2.0);
        let mut lay = |count: usize, block: &dyn Fn(usize) -> (Stretch, [f32; 3], f64)| {
            let line = outline(ring, made, count);
            for n in 0..count {
                let (stretch, colour, gap) = block(n);
                let mut ends = [line[n], line[n + 1]];
                let (a, b) = (ends[0].0, ends[1].0);
                let share = gap / a.distance(b).max(1e-3);
                if n > 0 {
                    ends[0].0 = a.lerp(b, share);
                }
                if n + 1 < count {
                    ends[1].0 = b.lerp(a, share);
                }
                blocks.push(Block {
                    corners: arch(mouth, ends, &stretch),
                    colour,
                    light: 1.0,
                    solid: true,
                });
            }
        };
        match made {
            TunnelMade::Rock => {
                // Boulders round the edge of the hole, half in the hill.
                let mut along = 0.0;
                let line = outline(ring, made, 60);
                let side = ring.on.perp();
                let mut n = 0;
                let mut before: Option<DVec3> = None;
                for (at, off) in line {
                    let y = ring.floor + at.y;
                    let far = out_to(grid, ring, mouth.out, at.x, y, 3.0 * ring.high);
                    let plan = ring.at + side * at.x + mouth.out * far;
                    let edge = DVec3::new(plan.x, y, plan.y);
                    along += before.map_or(0.0, |before| before.distance(edge));
                    before = Some(edge);
                    if along < 0.0 {
                        continue;
                    }
                    let big = (0.32 + 0.4 * luck(n, 1)) * size;
                    along = -big * 1.5;
                    let away = side * off.x;
                    let away = DVec3::new(away.x, off.y, away.y);
                    blocks.push(Block {
                        corners: boulder(edge + away * big * 0.85, away, big, |k| {
                            luck(n * 32 + k, 2)
                        }),
                        colour: [1.0; 3],
                        light: 1.0,
                        solid: true,
                    });
                    n += 1;
                }
            }
            TunnelMade::Stone => {
                // An odd number, so that one of them is the keystone.
                let count = (long / (0.55 * size)).ceil() as usize | 1;
                // The vault behind them, as far as it stands out of the hill.
                lay(count, &|n| {
                    let stretch = Stretch {
                        inner: 0.0,
                        outer: [0.4 * size; 2],
                        back: -0.7 * size,
                        front: mouth.stands - 0.25 * size,
                    };
                    (stretch, shade(STONE, 0.7 + 0.15 * luck(n, 6)), 0.0)
                });
                lay(count, &|n| {
                    let key = n == count / 2;
                    let deep = if key { 0.8 } else { 0.55 } * size;
                    let stretch = Stretch {
                        inner: 0.0,
                        outer: [deep; 2],
                        back: mouth.stands - 0.25 * size,
                        front: mouth.stands
                            + (if key { 0.42 } else { 0.3 }) * size
                            + 0.05 * luck(n, 4),
                    };
                    (stretch, shade(STONE, 0.8 + 0.4 * luck(n, 5)), 0.012)
                });
            }
            TunnelMade::Concrete => lay(28, &|_| {
                let stretch = Stretch {
                    inner: 0.0,
                    outer: [0.5 * size; 2],
                    back: -0.6 * size,
                    front: mouth.stands + 0.45 * size,
                };
                (stretch, shade(CONCRETE, 1.1), 0.0)
            }),
            TunnelMade::Metal => lay(28, &|_| {
                let stretch = Stretch {
                    inner: 0.0,
                    outer: [0.16 * size; 2],
                    back: -0.5 * size,
                    front: mouth.stands + 0.35 * size,
                };
                (stretch, STEEL, 0.0)
            }),
            TunnelMade::Timber => {}
        }
    }
    along(way, &mouths, made, seed, &mut blocks);
    blocks
}

/// What a mine's way and a pipe have every few metres, from mouth to mouth
/// or to the end.
fn along(way: &Way, mouths: &[Mouth], made: TunnelMade, seed: u32, blocks: &mut Vec<Block>) {
    let every = match made {
        TunnelMade::Timber => 3.2,
        TunnelMade::Metal => 2.4,
        _ => return,
    };
    let (Some(first), Some(last)) = (mouths.first(), way.rings.last()) else {
        return;
    };
    let begin = first.ring.along;
    let end = mouths.get(1).map_or(last.along, |mouth| mouth.ring.along);
    // A chamber stands by itself: its props would stand in its middle.
    let normal = way.rings.first().map_or(0.0, |ring| ring.half);
    let count = ((end - begin) / every).round().max(1.0) as usize;
    for n in 0..=count {
        let along = begin + (end - begin) * n as f64 / count as f64;
        let at = way
            .rings
            .windows(2)
            .find(|run| along <= run[1].along + 1e-6)
            .map(|run| {
                let far = (run[1].along - run[0].along).max(1e-6);
                between(
                    &run[0],
                    &run[1],
                    ((along - run[0].along) / far).clamp(0.0, 1.0),
                )
            });
        let Some(ring) = at.filter(|ring| (ring.half - normal).abs() < 0.05) else {
            continue;
        };
        let luck = |salt: u32| hash([seed, 77, n as u32, salt]);
        if made == TunnelMade::Metal {
            let mouth = Mouth {
                ring,
                out: ring.on,
                stands: 0.0,
            };
            let line = outline(&ring, made, 20);
            for ends in line.windows(2) {
                let stretch = Stretch {
                    inner: -0.05,
                    outer: [0.03; 2],
                    back: -0.07,
                    front: 0.07,
                };
                blocks.push(Block {
                    corners: arch(&mouth, [ends[0], ends[1]], &stretch),
                    colour: shade(STEEL, 0.7),
                    light: ring.light,
                    solid: false,
                });
            }
            continue;
        }
        let thick = 0.26 * (ring.high / 4.0).clamp(0.7, 1.6);
        let side = ring.on.perp();
        let place = |x: f64, y: f64| {
            let plan = ring.at + side * x;
            DVec3::new(plan.x, ring.floor + y, plan.y)
        };
        let level = DVec3::new(ring.on.x, 0.0, ring.on.y);
        let head = ring.high * spring(made) + thick / 2.0;
        let mut put = |corners, salt| {
            blocks.push(Block {
                corners,
                colour: shade(TIMBER, 0.75 + 0.5 * luck(salt)),
                light: ring.light,
                solid: true,
            });
        };
        for (salt, sign) in [(1, -1.0), (2, 1.0)] {
            // Leaning in a little at the top, as props are set.
            let foot = sign * (ring.half - 0.02);
            let top = sign * (ring.half - 0.1 - 0.06 * luck(salt + 4));
            put(
                beam(
                    place(foot, -0.3),
                    place(top, head - thick / 2.0),
                    level,
                    thick,
                ),
                salt,
            );
        }
        put(
            beam(
                place(-ring.half - 0.35, head),
                place(ring.half + 0.35, head),
                level,
                thick * 1.1,
            ),
            3,
        );
    }
}
