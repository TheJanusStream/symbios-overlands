//! mikktspace's own arithmetic, a face and a vertex at a time.
//!
//! Two meshers fold it their own way: a part's vertices are matched first
//! ([`super::tangents`]), the ground's are known from its grid
//! (`terrain::tangents`). The sums are the same, to the bit, and live once.

/// A face's tangent and bitangent as mikktspace first works them out (its
/// eqs. 18 and 19), turned by the face's orientation in UV space - before
/// they are normalised - and that orientation.
pub(crate) fn face_frame(v: [[f32; 3]; 3], tx: [[f32; 2]; 3]) -> ([f32; 3], [f32; 3], bool) {
    // Spelled out rather than `map`ped: the hot loop is twice as fast with
    // nothing left behind a closure the optimiser declines to inline.
    let d_tx = [
        [tx[1][0] - tx[0][0], tx[1][1] - tx[0][1]],
        [tx[2][0] - tx[0][0], tx[2][1] - tx[0][1]],
    ];
    let d_v = [sub(v[1], v[0]), sub(v[2], v[0])];
    let preserving = d_tx[0][0] * d_tx[1][1] - d_tx[0][1] * d_tx[1][0] > 0.0;
    let s = sub(scale(d_tx[1][1], d_v[0]), scale(d_tx[0][1], d_v[1]));
    let t = add(scale(-d_tx[1][0], d_v[0]), scale(d_tx[0][0], d_v[1]));
    (s, t, preserving)
}

/// `a` normalised, then turned by `preserving` as mikktspace turns a face's
/// frame (a multiplication by -1, for its NaNs' sake).
pub(crate) fn signed(a: [f32; 3], preserving: bool) -> [f32; 3] {
    scale(if preserving { 1.0 } else { -1.0 }, normalised(a))
}

pub(crate) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn scale(k: f32, a: [f32; 3]) -> [f32; 3] {
    [k * a[0], k * a[1], k * a[2]]
}

/// `a` less its part along the unit `n`.
pub(crate) fn off_normal(a: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    sub(a, scale(dot(n, a), n))
}

/// `a` at unit length, or as it is where every component is zero or
/// subnormal.
pub(crate) fn normalised(a: [f32; 3]) -> [f32; 3] {
    let not_zero = |c: f32| c.abs() > f32::MIN_POSITIVE;
    if not_zero(a[0]) || not_zero(a[1]) || not_zero(a[2]) {
        scale(dot(a, a).sqrt().recip(), a)
    } else {
        a
    }
}
