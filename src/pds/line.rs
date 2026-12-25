//! Things laid along a line (#2084): a fence, a hedge, a row of trees, lamps
//! every eight metres.
//!
//! A row is an instance set ([`crate::pds::Placement::Instances`]) that also
//! remembers how it was laid: the points somebody clicked, how far apart its
//! things stand and how they stand ([`LaidLine`]). The copies are written out
//! beside the line, as any set's are, so nothing that draws a world has to
//! know about lines - and a program older than the line draws the row as it
//! stands and simply cannot move its points.
//!
//! The line is what an editor works on: whoever moves a point, adds one or
//! changes the spacing lays the row anew ([`LaidLine::copies`]) and writes
//! both. A copy somebody moved by hand stays where they put it until then.

use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer, Serialize};

use super::instances::InstanceCopy;
use super::types::{Fp, Fp2};

/// The most points one line has.
pub const MAX_LINE_POINTS: usize = 128;
/// The most things one line lays: far more than anybody lays by hand, and
/// an eighth of what a set may hold.
pub const MAX_LINE_COPIES: usize = 1_024;
/// How far apart a line's things may stand (m).
pub const LINE_EVERY: std::ops::RangeInclusive<f32> = 0.25..=200.0;

/// How a line's things stand along it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStyle {
    /// End to end, corner to corner, each stretch filled exactly: a fence's
    /// panels, a hedge's bushes. Each is made a little bigger or smaller so
    /// that a whole number of them reaches the corner.
    Joined,
    /// Roughly so far apart, each turned and sized a little differently:
    /// trees, bushes, stones.
    Loose,
    /// Evenly apart, one at each end: lamps. Also what a word this build
    /// does not know is read as.
    #[default]
    #[serde(other)]
    Spaced,
}

/// How a row was laid: see the module docs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LaidLine {
    /// Its points in the set's frame, along the anchor's X and Z (m).
    pub points: Vec<Fp2>,
    /// How far apart its things stand; for a joined line, how long one of
    /// them is (m).
    pub every: Fp,
    pub style: LineStyle,
}

impl LaidLine {
    /// The points as metres.
    pub fn metres(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.points.iter().map(|p| p.0)
    }

    /// Bounded as a record keeps it; `false` where it is no line.
    pub(crate) fn sanitize(&mut self) -> bool {
        const REACH: f32 = 4_000.0;
        self.points.retain(|p| p.0.iter().all(|v| v.is_finite()));
        self.points.truncate(MAX_LINE_POINTS);
        for point in &mut self.points {
            point.0 = point.0.map(|v| v.clamp(-REACH, REACH));
        }
        self.every = Fp(if self.every.0.is_finite() {
            self.every.0.clamp(*LINE_EVERY.start(), *LINE_EVERY.end())
        } else {
            4.0
        });
        self.points.len() >= 2
    }

    /// The copies this line lays, in the set's frame: each across the line,
    /// its own left-to-right along it, at most [`MAX_LINE_COPIES`].
    pub fn copies(&self) -> Vec<InstanceCopy> {
        let points: Vec<[f32; 2]> = self.metres().collect();
        lay(&points, self.every.0, self.style)
    }
}

/// A row's line as the record reads it: anything that is not one is a set
/// without a line (#1119), its copies as they stand.
pub(crate) fn deserialize_line<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<LaidLine>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Wire {
        Read(LaidLine),
        Other(IgnoredAny),
    }
    Ok(match Wire::deserialize(d)? {
        Wire::Read(line) if line.points.len() >= 2 => Some(line),
        Wire::Read(_) | Wire::Other(_) => None,
    })
}

/// How far `a` is from `b` (m).
fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// How long the line through `points` is (m).
pub fn length(points: &[[f32; 2]]) -> f32 {
    points.windows(2).map(|run| apart(run[0], run[1])).sum()
}

/// The turn that lays a thing's left-to-right (its X) along the way from `a`
/// to `b`, clockwise seen from above (degrees).
fn turn_along(a: [f32; 2], b: [f32; 2]) -> f32 {
    libm::atan2f(b[1] - a[1], b[0] - a[0]).to_degrees()
}

/// A share in `-1..1` that is always the same for the `n`th thing of a line,
/// so that a tree keeps its turn and its size while the line grows.
fn share(n: usize, salt: u32) -> f32 {
    let mut z = (n as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B));
    z = (z ^ (z >> 15)).wrapping_mul(0x2C1B_3C6D);
    z = (z ^ (z >> 12)).wrapping_mul(0x297A_2D39);
    z ^= z >> 15;
    z as f32 / u32::MAX as f32 * 2.0 - 1.0
}

/// `points` laid with things `every` metres apart as `style` says.
pub fn lay(points: &[[f32; 2]], every: f32, style: LineStyle) -> Vec<InstanceCopy> {
    let every = if every.is_finite() {
        every.clamp(*LINE_EVERY.start(), *LINE_EVERY.end())
    } else {
        return Vec::new();
    };
    // Two clicks on one spot are one point: a stretch without length has no
    // direction to face.
    let mut line: Vec<[f32; 2]> = Vec::with_capacity(points.len());
    for &point in points {
        if point.iter().all(|v| v.is_finite())
            && line.last().is_none_or(|&l| apart(l, point) > 0.05)
        {
            line.push(point);
        }
    }
    if line.len() < 2 {
        return Vec::new();
    }
    let mut copies = Vec::new();
    match style {
        LineStyle::Joined => {
            for run in line.windows(2) {
                let (a, b) = (run[0], run[1]);
                let long = apart(a, b);
                let count = ((long / every).round() as usize).clamp(1, MAX_LINE_COPIES);
                let step = long / count as f32;
                let turn = turn_along(a, b);
                for n in 0..count {
                    if copies.len() >= MAX_LINE_COPIES {
                        return copies;
                    }
                    let along = (n as f32 + 0.5) / count as f32;
                    let mut copy = InstanceCopy::at(
                        a[0] + (b[0] - a[0]) * along,
                        a[1] + (b[1] - a[1]) * along,
                        turn,
                    );
                    copy.scale_pm = ((step / every * 1_000.0).round() as u32).max(1);
                    copies.push(copy);
                }
            }
        }
        LineStyle::Spaced | LineStyle::Loose => {
            let long = length(&line);
            let count = ((long / every).round() as usize).clamp(1, MAX_LINE_COPIES - 1);
            let step = long / count as f32;
            for n in 0..=count {
                let (mut at, turn) = along(&line, step * n as f32);
                let mut yaw = turn;
                let mut scale = 1.0;
                if style == LineStyle::Loose {
                    // The ends stay where they were clicked.
                    if n > 0 && n < count {
                        at[0] += share(n, 1) * step * 0.14;
                        at[1] += share(n, 2) * step * 0.14;
                    }
                    yaw = share(n, 3) * 180.0;
                    scale = 1.0 + share(n, 4) * 0.16;
                }
                let mut copy = InstanceCopy::at(at[0], at[1], yaw);
                copy.scale_pm = (scale * 1_000.0).round() as u32;
                copies.push(copy);
            }
        }
    }
    copies
}

/// The point `metres` along `line`, with the turn of the stretch it is on.
fn along(line: &[[f32; 2]], metres: f32) -> ([f32; 2], f32) {
    let mut left = metres;
    let last = line.len() - 2;
    for (i, run) in line.windows(2).enumerate() {
        let (a, b) = (run[0], run[1]);
        let long = apart(a, b);
        if left <= long + 1e-3 || i == last {
            let share = (left / long).clamp(0.0, 1.0);
            let at = [a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share];
            return (at, turn_along(a, b));
        }
        left -= long;
    }
    (line[0], 0.0)
}

/// `points` with as many as can be left out left out: none further than
/// `off` metres from the line the rest draw. A path routed by the world has
/// a point every few steps, more than anybody could take hold of.
pub fn thinned(points: &[[f32; 2]], off: f32) -> Vec<[f32; 2]> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let (a, b) = (points[0], points[points.len() - 1]);
    let (at, far) = points
        .iter()
        .enumerate()
        .map(|(i, &p)| (i, off_the_way(p, a, b)))
        .fold(
            (0, 0.0),
            |best, now| if now.1 > best.1 { now } else { best },
        );
    if far <= off {
        return vec![a, b];
    }
    let mut kept = thinned(&points[..=at], off);
    kept.pop();
    kept.extend(thinned(&points[at..], off));
    kept
}

/// How far `p` is from the stretch from `a` to `b` (m).
pub fn off_the_way(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let long2 = dx * dx + dz * dz;
    let t = if long2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / long2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    apart(p, [a[0] + dx * t, a[1] + dz * t])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ends(copy: &InstanceCopy, every: f32) -> ([f32; 2], [f32; 2]) {
        let half = copy.rotation() * bevy::prelude::Vec3::X * (every * copy.scale() / 2.0);
        let [x, _, z] = copy.position();
        ([x - half.x, z - half.z], [x + half.x, z + half.z])
    }

    #[test]
    fn a_fence_reaches_every_corner_with_no_gap() {
        let points = [[0.0, 0.0], [10.0, 0.0], [10.0, 7.3], [2.0, 12.0]];
        let copies = lay(&points, 3.0, LineStyle::Joined);
        let mut at = points[0];
        for copy in &copies {
            let (from, to) = ends(copy, 3.0);
            assert!(
                apart(at, from) < 0.05,
                "a gap at {at:?}: the next starts at {from:?}"
            );
            at = to;
        }
        assert!(apart(at, points[3]) < 0.05, "it stops at {at:?}");
        assert!(copies.iter().all(|c| (0.8..1.25).contains(&c.scale())));
    }

    #[test]
    fn lamps_stand_evenly_with_one_at_each_end() {
        let points = [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0]];
        let copies = lay(&points, 8.0, LineStyle::Spaced);
        assert_eq!(copies.len(), 6, "forty metres, one every eight");
        assert_eq!(copies[0].position(), [0.0, 0.0, 0.0]);
        assert_eq!(copies[5].position(), [20.0, 0.0, 20.0]);
        assert!(copies.iter().all(|c| c.scale_pm == 1_000));
    }

    #[test]
    fn a_tree_keeps_its_looks_while_the_line_grows() {
        let short = lay(&[[0.0, 0.0], [40.0, 0.0]], 10.0, LineStyle::Loose);
        let long = lay(&[[0.0, 0.0], [80.0, 0.0]], 10.0, LineStyle::Loose);
        for (a, b) in short.iter().zip(&long) {
            assert_eq!((a.yaw_ddeg, a.scale_pm), (b.yaw_ddeg, b.scale_pm));
        }
        assert_ne!(short[0].yaw_ddeg, short[1].yaw_ddeg);
    }

    #[test]
    fn nothing_is_laid_on_one_spot_and_never_too_many() {
        assert!(lay(&[[1.0, 1.0], [1.0, 1.0]], 3.0, LineStyle::Joined).is_empty());
        for style in [LineStyle::Joined, LineStyle::Spaced, LineStyle::Loose] {
            let copies = lay(&[[0.0, 0.0], [3_000.0, 0.0]], 0.25, style);
            assert!(copies.len() <= MAX_LINE_COPIES, "{}", copies.len());
            assert!(lay(&[[0.0, f32::NAN], [3.0, 0.0]], 1.0, style).is_empty());
        }
    }

    #[test]
    fn a_straight_path_thins_to_its_ends_and_a_bent_one_keeps_its_bend() {
        let straight: Vec<[f32; 2]> = (0..20).map(|n| [n as f32, 0.0]).collect();
        assert_eq!(thinned(&straight, 0.2), vec![[0.0, 0.0], [19.0, 0.0]]);
        let bent = [[0.0, 0.0], [5.0, 0.1], [10.0, 0.0], [10.0, 10.0]];
        assert_eq!(
            thinned(&bent, 0.3),
            vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]
        );
    }
}
