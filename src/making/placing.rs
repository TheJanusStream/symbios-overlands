//! A part at a place: one node, and the few turns and sums that stand it there.

use bevy::math::{Quat, Vec3};

use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, TransformData};

/// Wrap a kind into a childless node at `translation` / `rotation`.
pub(crate) fn prim(kind: GeneratorKind, translation: [f32; 3], rotation: Fp4) -> Generator {
    Generator {
        kind,
        transform: TransformData {
            translation: Fp3(translation),
            rotation,
            scale: Fp3([1.0, 1.0, 1.0]),
        },
        children: Vec::new(),
        audio: crate::pds::SovereignAudioConfig::None,
        spin: None,
        slide: None,
        swell: None,
        light: None,
        sound: None,
    }
}

pub(crate) fn id_quat() -> Fp4 {
    Fp4([0.0, 0.0, 0.0, 1.0])
}

/// Rotation around Y - yaws monoliths to face the circle centre.
pub(crate) fn quat_y(angle_rad: f32) -> Fp4 {
    let half = angle_rad * 0.5;
    Fp4([0.0, half.sin(), 0.0, half.cos()])
}

/// Rotation around Z - lays a Y-axis cylinder onto the horizontal X axis
/// (`FRAC_PI_2`), e.g. a conduit / pipe run spanning left-to-right.
pub(crate) fn quat_z(angle_rad: f32) -> Fp4 {
    let half = angle_rad * 0.5;
    Fp4([0.0, 0.0, half.sin(), half.cos()])
}

/// Hamilton product of two `[x, y, z, w]` rotations - the combined rotation
/// that applies `b` first, then `a`. Composing two unit quaternions stays
/// unit, so the result needs no renormalisation.
pub(crate) fn quat_mul(a: Fp4, b: Fp4) -> Fp4 {
    let [ax, ay, az, aw] = a.0;
    let [bx, by, bz, bw] = b.0;
    Fp4([
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ])
}

/// The rotation that turns a prim's own axis (`+Y`) onto the unit direction
/// `dir` - the one place this family converts "it points that way" into a
/// quaternion (#972 lesson 23 for authoring: a hand-rolled rotate is a coin
/// flip, and it was flipped three times in one file before `strut`
/// existed).
///
/// Axis-angle: axis = `Ŷ × d̂`, angle = `atan2(|Ŷ × d̂|, Ŷ · d̂)`, packed via
/// the half-angle. Straight up is the identity, straight down a half-turn
/// about X. `strut` uses it for a bar between two points; a steering wheel
/// or a dish aimed at a driver uses it directly, because a torus's ring
/// normal is its local `+Y` too.
pub(crate) fn aim_y(dir: [f32; 3]) -> Fp4 {
    let d = dir;
    // axis = Y × d = (d.z, 0, -d.x); its length is sin(angle), d.y is cos.
    let (ax, az) = (d[2], -d[0]);
    let sin_a = (ax * ax + az * az).sqrt();
    if sin_a < 1e-5 {
        if d[1] >= 0.0 {
            id_quat() // straight up: the prim's own axis already
        } else {
            Fp4([1.0, 0.0, 0.0, 0.0]) // straight down: half-turn about X
        }
    } else {
        let angle = sin_a.atan2(d[1]);
        let (half_s, half_c) = (angle * 0.5).sin_cos();
        Fp4([ax / sin_a * half_s, 0.0, az / sin_a * half_s, half_c])
    }
}

/// `point` moved by `by`.
pub(crate) fn plus(point: [f32; 3], by: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| point[i] + by[i])
}

/// `v` turned by `turn`.
pub(crate) fn turned(turn: Fp4, v: [f32; 3]) -> [f32; 3] {
    (Quat::from_array(turn.0) * Vec3::from(v)).to_array()
}
