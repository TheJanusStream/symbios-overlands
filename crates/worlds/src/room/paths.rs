//! How far apart points and segments on the ground are: what is sited round
//! a place keeps off its streets by them.

/// The square of the distance between `a` and `b`.
pub(super) fn distance2(a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dz * dz
}

/// The point of the segment `a`-`b` nearest `p`.
pub(super) fn closest_on(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let length2 = dx * dx + dz * dz;
    let t = if length2 > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    [a[0] + dx * t, a[1] + dz * t]
}

/// How far `p` stands from the segment `a`-`b`.
pub(super) fn off_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    distance2(p, closest_on(p, a, b)).sqrt()
}

/// How near the segments `a` and `b`, each `[from, to]`, come to each
/// other: none where they cross.
pub(super) fn segments_apart(a: [[f32; 2]; 2], b: [[f32; 2]; 2]) -> f32 {
    // Which side of the line through `p` and `q` the point `r` stands on.
    let side = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    if side(a[0], a[1], b[0]) * side(a[0], a[1], b[1]) < 0.0
        && side(b[0], b[1], a[0]) * side(b[0], b[1], a[1]) < 0.0
    {
        return 0.0;
    }
    // The least of the four squared, so that one root is taken and not four.
    [
        (a[0], b[0], b[1]),
        (a[1], b[0], b[1]),
        (b[0], a[0], a[1]),
        (b[1], a[0], a[1]),
    ]
    .into_iter()
    .map(|(p, from, to)| distance2(p, closest_on(p, from, to)))
    .fold(f32::INFINITY, f32::min)
    .sqrt()
    .min(f32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two segments are as far apart as their nearest ends reach, and none
    /// where they cross.
    #[test]
    fn segments_are_apart_by_their_nearest_reach() {
        let a = [[0.0, 0.0], [4.0, 0.0]];
        assert_eq!(segments_apart(a, [[2.0, -1.0], [2.0, 1.0]]), 0.0);
        assert!((segments_apart(a, [[4.1, 0.0], [8.0, 0.0]]) - 0.1).abs() < 1e-5);
        assert!((segments_apart(a, [[1.0, 2.0], [3.0, 1.5]]) - 1.5).abs() < 1e-6);
    }
}
