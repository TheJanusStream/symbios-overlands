//! The shore of a land (#2165): where the ground goes into the sea it does so
//! at a slope.
//!
//! A quiet land is almost level, and where the sea happens to stand at the
//! height of one of its plains, a tenth of a world lies within a hand's
//! breadth of the water. No picture of that holds still: a wave a few
//! centimetres high wets ten metres of it, and from afar land and water
//! flicker through each other. So the land is set off from the sea: from its
//! shoreline it rises at least as steeply as it is told and falls as steeply
//! under the water, up to a height no wave reaches. The shoreline stays where
//! it was, but level ground that lies just under the sea is dry. Ground that
//! stands higher than that, or is steeper, is left as it was to the last bit,
//! and so is a deep sea's floor.
//!
//! Every peer works out the same ground: nothing here rounds otherwise in a
//! browser than it does elsewhere (`+ - * /` and `sqrt` alone).

/// How high the land stands over the sea at least, away from the shore (m),
/// and how deep the sea is there.
const RISES: f32 = 1.2;
const FALLS: f32 = 1.6;

/// A water or an island that is smaller than this (m²), and nowhere further
/// than this from the sea's level (m), is none: a level land is full of them.
const SPECK: f32 = 400.0;
const SHALLOW: f32 = 0.45;

/// How far the level ground along the shore is smoothed (m, the spread of a
/// bell curve): rain leaves it rough, and its shoreline with it.
const CALMED: f32 = 2.7;

/// Ground this close to the sea's level is smoothed, all of it up to the
/// first and none from the second on (m).
const LEVEL: (f32, f32) = (0.3, 0.9);

/// Level ground no deeper under the sea than this (m) is land. The land about
/// a sunken bay lies at the sea's own level for a stone's throw, give or take
/// a few centimetres: on which side of it was another thing on the coarse map
/// a world is laid out on than on the one it is drawn from, and what was laid
/// out on a beach stood in the water.
const JUST_UNDER: f32 = 0.08;

/// Sets the `land`, `width` samples to a row and `scale` metres from one to
/// the next, off from a sea that stands at `sea`: at `slope` (m a metre) at
/// least. Nothing moves where no sea meets it.
pub fn set_off(land: &mut [f32], width: usize, scale: f32, sea: f32, slope: f32) {
    if width < 3 || land.len() < 3 * width || !land.len().is_multiple_of(width) {
        return;
    }
    if !(slope > 0.0 && scale > 0.0 && sea.is_finite()) {
        return;
    }
    let mut over: Vec<f32> = land.iter().map(|height| height - sea).collect();
    calm(&mut over, width, scale, slope);
    for wet in [true, false] {
        drop_specks(&mut over, width, scale, wet);
    }
    let Some(off) = shore_distances(&over, width, scale, 2.0 * FALLS / slope) else {
        return;
    };
    for ((height, over), off) in land.iter_mut().zip(over).zip(off) {
        let (most, side) = if over < 0.0 {
            (FALLS, -1.0)
        } else {
            (RISES, 1.0)
        };
        let over = over * side;
        // At the slope it is told to begin with, and level where it ends.
        let left = (1.0 - off * slope / (2.0 * most)).max(0.0);
        let least = most * (1.0 - left * left);
        if over < FAR * least {
            *height = sea + side * larger(over, least);
        }
    }
}

/// From this many times the other on, the larger of two counts alone.
const FAR: f32 = 3.0;

/// The larger of the two, neither under zero, without a crease where they
/// meet.
fn larger(a: f32, b: f32) -> f32 {
    if b >= FAR * a {
        return b;
    }
    let to_the_eighth = |v: f32| {
        let v = v * v;
        let v = v * v;
        v * v
    };
    (to_the_eighth(a) + to_the_eighth(b)).sqrt().sqrt().sqrt()
}

/// `0` up to `from`, `1` from `to` on.
fn ease(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Smooths what is almost level and about as high as the sea, and lifts it out
/// of what is [just under](JUST_UNDER) it.
fn calm(over: &mut [f32], width: usize, scale: f32, slope: f32) {
    // Each time spreads it by one sample more, squared.
    let times = ((CALMED / scale) * (CALMED / scale)).round().min(8.0) as usize;
    if times == 0 {
        return;
    }
    let rows = over.len() / width;
    let mut smooth = over.to_vec();
    let mut across = vec![0.0f32; over.len()];
    for _ in 0..times {
        blur(&smooth, &mut across, rows, width, width, 1);
        blur(&across, &mut smooth, width, rows, 1, width);
    }
    for z in 0..rows {
        for x in 0..width {
            let i = z * width + x;
            let level = 1.0 - ease(LEVEL.0, LEVEL.1, smooth[i].abs());
            if level <= 0.0 {
                continue;
            }
            let along =
                |a: usize, b: usize, apart: usize| (smooth[b] - smooth[a]) / (apart as f32 * scale);
            let (x0, x1) = (x.saturating_sub(1), (x + 1).min(width - 1));
            let (z0, z1) = (z.saturating_sub(1), (z + 1).min(rows - 1));
            let dx = along(z * width + x0, z * width + x1, x1 - x0);
            let dz = along(z0 * width + x, z1 * width + x, z1 - z0);
            let steep = (dx * dx + dz * dz).sqrt();
            let share = level * (1.0 - ease(slope, 2.0 * slope, steep));
            over[i] += (smooth[i] + JUST_UNDER - over[i]) * share;
        }
    }
}

/// `from` blurred along lines of `long` samples, `step` apart, into `to`:
/// `lines` of them, whose first samples lie `next` apart.
fn blur(from: &[f32], to: &mut [f32], lines: usize, long: usize, next: usize, step: usize) {
    for line in 0..lines {
        let at = |n: usize| from[line * next + n.min(long - 1) * step];
        for n in 0..long {
            let (a, b) = (at(n.saturating_sub(2)), at(n.saturating_sub(1)));
            let (c, d) = (at(n + 1), at(n + 2));
            to[line * next + n * step] = (a + d + 4.0 * (b + c) + 6.0 * at(n)) / 16.0;
        }
    }
}

/// The samples beside sample `i`, along the rows and across them.
fn beside(i: usize, width: usize, len: usize) -> impl Iterator<Item = usize> {
    let x = i % width;
    [
        (x > 0).then(|| i - 1),
        (x + 1 < width).then_some(i + 1),
        i.checked_sub(width),
        Some(i + width).filter(|&down| down < len),
    ]
    .into_iter()
    .flatten()
}

/// Dries every small puddle where `wet`, and sinks every small bank where
/// not: to the sea's level, a hair to the other side of it.
fn drop_specks(over: &mut [f32], width: usize, scale: f32, wet: bool) {
    const A_HAIR: f32 = 1.0e-3;
    let most = (SPECK / (scale * scale)) as usize;
    let mut seen = vec![false; over.len()];
    let mut all = Vec::new();
    for first in 0..over.len() {
        if seen[first] || (over[first] < 0.0) != wet {
            continue;
        }
        seen[first] = true;
        all.clear();
        all.push(first);
        let mut next = 0;
        let mut furthest = 0.0f32;
        while let Some(&i) = all.get(next) {
            next += 1;
            furthest = furthest.max(over[i].abs());
            for j in beside(i, width, over.len()) {
                if !seen[j] && (over[j] < 0.0) == wet {
                    seen[j] = true;
                    all.push(j);
                }
            }
        }
        if all.len() <= most && furthest < SHALLOW {
            for &i in &all {
                over[i] = if wet { A_HAIR } else { -A_HAIR };
            }
        }
    }
}

/// How far each sample lies from the shoreline (m), which runs between the
/// samples where the ground crosses zero; anything further than `reach` is
/// only known to be. `None` where there is no shore.
fn shore_distances(over: &[f32], width: usize, scale: f32, reach: f32) -> Option<Vec<f32>> {
    let len = over.len();
    let rows = len / width;
    let mut off = vec![f32::INFINITY; len];
    let mut fixed = vec![false; len];
    // Beside it: as far as the straight line through where it crosses.
    for i in 0..len {
        let here = over[i];
        let crossed = |j: usize| {
            let there = over[j];
            ((there < 0.0) != (here < 0.0))
                .then(|| scale * here.abs() / (here.abs() + there.abs()).max(1.0e-9))
        };
        let nearest = |sides: [Option<usize>; 2]| {
            sides
                .into_iter()
                .flatten()
                .filter_map(crossed)
                .reduce(f32::min)
        };
        let x = i % width;
        let along = nearest([(x > 0).then(|| i - 1), (x + 1 < width).then_some(i + 1)]);
        let down = nearest([i.checked_sub(width), Some(i + width).filter(|&j| j < len)]);
        off[i] = match (along, down) {
            (None, None) => continue,
            (Some(a), None) | (None, Some(a)) => a,
            (Some(a), Some(b)) => a * b / (a * a + b * b).sqrt().max(1.0e-9),
        };
        fixed[i] = true;
    }
    if !fixed.contains(&true) {
        return None;
    }
    // And on from there, over the grid in each of its four directions.
    for turn in 0..8 {
        for row in 0..rows {
            let z = if turn & 1 == 0 { row } else { rows - 1 - row };
            for column in 0..width {
                let x = if turn & 2 == 0 {
                    column
                } else {
                    width - 1 - column
                };
                let i = z * width + x;
                if fixed[i] {
                    continue;
                }
                let least = |sides: [Option<usize>; 2]| {
                    sides
                        .into_iter()
                        .flatten()
                        .map(|j| off[j])
                        .fold(f32::INFINITY, f32::min)
                };
                let a = least([(x > 0).then(|| i - 1), (x + 1 < width).then_some(i + 1)]);
                let b = least([i.checked_sub(width), Some(i + width).filter(|&j| j < len)]);
                let near = a.min(b);
                if near >= reach {
                    continue;
                }
                let apart = (a - b).abs();
                let here = if apart >= scale {
                    near + scale
                } else {
                    0.5 * (a + b + (2.0 * scale * scale - apart * apart).sqrt())
                };
                off[i] = off[i].min(here);
            }
        }
    }
    Some(off)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: usize = 128;
    const SCALE: f32 = 1.9;
    const SEA: f32 = 2.25;
    const SLOPE: f32 = 0.09;

    /// A land of `height` at each place (m).
    fn land(height: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        (0..WIDE * WIDE)
            .map(|i| height((i % WIDE) as f32 * SCALE, (i / WIDE) as f32 * SCALE))
            .collect()
    }

    fn set(mut land: Vec<f32>) -> Vec<f32> {
        set_off(&mut land, WIDE, SCALE, SEA, SLOPE);
        land
    }

    /// Where row `z` of `land` crosses the sea (m).
    fn shoreline(land: &[f32], z: usize) -> Vec<f32> {
        let row = &land[z * WIDE..][..WIDE];
        (1..WIDE)
            .filter(|&x| (row[x - 1] < SEA) != (row[x] < SEA))
            .map(|x| {
                let (a, b) = (row[x - 1] - SEA, row[x] - SEA);
                (x as f32 - 1.0 + a / (a - b)) * SCALE
            })
            .collect()
    }

    /// A plain that falls a centimetre a metre: its shore goes out to where it is
    /// clearly under the sea, rises and falls as steeply as it is told, and its dry
    /// land is dry.
    #[test]
    fn a_level_shore_gets_its_slope_where_it_is() {
        let before = land(|x, _| SEA + (x - 117.3) * 0.01);
        let after = set(before.clone());
        for z in [3, 64, 120] {
            let (was, is) = (shoreline(&before, z), shoreline(&after, z));
            assert_eq!((was.len(), is.len()), (1, 1));
            let out = was[0] - is[0];
            assert!((6.0..8.1).contains(&out), "{was:?} moved to {is:?}");
        }
        let shore = shoreline(&after, 64)[0];
        let row = &after[64 * WIDE..][..WIDE];
        let at = |x: f32| row[(x / SCALE).round() as usize] - SEA;
        assert!((at(shore + 8.0) - at(shore - 8.0)) / 16.0 > 0.75 * SLOPE);
        assert!(at(shore + 32.0) > RISES - 0.02 && at(shore - 40.0) < -FALLS + 0.02);
        for x in 1..WIDE {
            let slope = (row[x] - row[x - 1]) / SCALE;
            assert!((-1.0e-4..1.3 * SLOPE).contains(&slope), "{slope} at {x}");
        }
    }

    /// Steep and high ground keeps every bit, a quay's edge and a deep floor
    /// as well.
    #[test]
    fn steep_and_high_ground_is_left_alone() {
        let before = land(|x, z| {
            if x < 90.0 {
                SEA - 6.0
            } else {
                SEA + 8.0 + 0.2 * z
            }
        });
        let after = set(before.clone());
        let bits = |land: &[f32]| land.iter().map(|h| h.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&before), bits(&after));
        let dry = land(|x, _| SEA + 0.1 + x * 0.001);
        assert_eq!(bits(&dry), bits(&set(dry.clone())), "no sea, no shore");
    }

    /// Puddles and banks a few steps wide are gone from a level shore; a pond
    /// somebody dug stays, and so does a lake, however shallow.
    #[test]
    fn a_level_land_is_not_full_of_puddles() {
        let round = |x: f32, z: f32, at: [f32; 2], wide: f32| {
            let off = ((x - at[0]) * (x - at[0]) + (z - at[1]) * (z - at[1])).sqrt();
            (1.0 - off / wide).max(0.0)
        };
        let after = set(land(|x, z| {
            SEA + 0.1
                - 0.2 * round(x, z, [40.0, 40.0], 9.0)
                - 3.0 * round(x, z, [120.0, 40.0], 9.0)
                - 0.5 * round(x, z, [120.0, 150.0], 60.0)
        }));
        let at = |x: f32, z: f32| {
            after[(z / SCALE).round() as usize * WIDE + (x / SCALE).round() as usize] - SEA
        };
        assert!(at(40.0, 40.0) > 0.3, "a puddle: {}", at(40.0, 40.0));
        assert!(at(120.0, 40.0) < -2.0, "the pond: {}", at(120.0, 40.0));
        assert!(at(120.0, 150.0) < -1.5, "the lake: {}", at(120.0, 150.0));
    }

    /// Ground that wavers about the sea's level is land, whichever side of it each
    /// place is on: a coarse map and a fine one agree about it.
    #[test]
    fn what_lies_at_the_seas_level_is_land() {
        let after = set(land(|x, z| {
            let bay = (40.0 - x).max(0.0) * 0.2;
            SEA - 0.01 + 0.03 * (x * 0.05).sin() * (z * 0.04).cos() - bay
        }));
        for z in [10, 64, 110] {
            let shore = shoreline(&after, z);
            assert_eq!(shore.len(), 1, "one shore: {shore:?}");
            assert!((35.0..43.0).contains(&shore[0]), "at the bay: {shore:?}");
        }
    }

    /// Numbers no land has do no harm.
    #[test]
    fn nonsense_moves_nothing() {
        let before = land(|x, _| SEA + (x - 100.0) * 0.01);
        for (scale, sea, slope) in [
            (SCALE, f32::NAN, SLOPE),
            (SCALE, SEA, 0.0),
            (SCALE, SEA, f32::NAN),
            (0.0, SEA, SLOPE),
        ] {
            let mut after = before.clone();
            set_off(&mut after, WIDE, scale, sea, slope);
            assert_eq!(before, after);
        }
        set_off(&mut [1.0, 2.0], 2, SCALE, SEA, SLOPE);
    }
}
