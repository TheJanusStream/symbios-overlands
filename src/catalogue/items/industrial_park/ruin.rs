//! What a closed works turns into (#972): birches come up through its
//! floors, grass along its walls. The poor pieces of the kit share these.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::util::{id_quat, jitter, limb, numbers, prim, quat_y};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;

/// How a birch's twigs carry their leaves, all in one grammar: `B` is a limb
/// from a point along a run, `T` a twig at a point, turned, its own +X the way
/// it hangs, and `L` a few leaves on it as one ragged clump. `q` is the
/// clump's measure (m). Each rule is one line: a book copies them by lines.
const TWIGS: &str = r#"
B(x, y, z, a, b, c, r) --> Translate(x, y, z) BL(a, b, c, sqrt(a * a + b * b + c * c), r)
BL(a, b, c, l, r) --> Rotate(l + b, c, 0, -a) Translate(-r, 0, -r) Size(2 * r, l, 2 * r) Mat("Bark") I("Disc")
T(x, y, z, w, i, j, k, q) --> Translate(x, y, z) Rotate(w, i, j, k) TwigOf(q)
TwigOf(q) --> 50% TwigA(q) | 50% TwigB(q)
TwigS(q) --> Translate(0, -0.025 * q, -0.025 * q) Size(3.2 * q, 0.05 * q, 0.05 * q) Mat("Bark") I("Bar")
TwigA(q) --> Split(Z) { ~1: TwigS(q) | ~1: L(0.45, 0.14, 0.49, -0.56, -0.15, -0.48, 0.78, q) | ~1: L(0.79, -0.16, 0.59, 0.59, 0.42, 0.37, 0.84, q) | ~1: L(1.14, 0.06, 0.67, -0.31, -0.46, -0.55, 0.84, q) | ~1: L(1.48, 0.14, 0.91, 0.46, 0.43, 0.42, 0.83, q) | ~1: L(1.82, -0.16, 0.54, 0.18, 0.32, 0.5, 1.1, q) | ~1: L(2.17, 0.06, 0.4, 0.15, 0.24, 0.01, 0.82, q) | ~1: L(2.51, 0.14, 0.63, -0.57, 0.61, 0.51, 0.97, q) | ~1: L(2.86, -0.16, 0.53, 0.57, 0.1, 0.54, 1.09, q) | ~1: L(3.20, 0.06, 0.66, -0.12, 0.14, -0.1, 0.81, q) }
TwigB(q) --> Split(Z) { ~1: TwigS(q) | ~1: L(0.45, -0.16, 0.53, 0.44, -0.64, -0.64, 1.0, q) | ~1: L(0.84, 0.06, 0.52, 0.05, -0.04, -0.22, 1.15, q) | ~1: L(1.24, 0.14, 0.47, -0.12, -0.42, 0.19, 0.86, q) | ~1: L(1.63, -0.16, 0.56, 0.35, -0.25, 0.08, 1.11, q) | ~1: L(2.02, 0.06, 0.41, -0.61, -0.38, 0.37, 1.0, q) | ~1: L(2.41, 0.14, 0.49, -0.24, -0.45, -0.06, 0.77, q) | ~1: L(2.81, -0.16, 0.77, 0.55, 0.64, 0.33, 1.13, q) | ~1: L(3.20, 0.06, 0.36, -0.3, 0.65, 0.39, 0.91, q) }
L(x, y, w, i, j, k, s, q) --> Translate(x * q, y * q, 0) Rotate(w, i, j, k) Translate(-s * q / 2, -s * q / 2, 0) Size(s * q, s * q, 0.012) LeafOf
LeafOf --> 50% Mat("Gold") Leaf | 34% Mat("Amber") Leaf | 16% Mat("Green") Leaf
Leaf --> Polygon((0.05, 0.35), (0.4, 0), (0.62, 0.28), (1, 0.32), (0.74, 0.6), (0.58, 1), (0.22, 0.72)) I("Sheet")"#;

/// A birch `height` high on `foot`: a white stem, limbs that rise and hang
/// over at their tips, and leaves in small ragged clumps along them, two
/// yellows and a little green, with the sky between. `salt` makes one unlike
/// another.
pub(super) fn birch(foot: [f32; 3], height: f32, salt: usize) -> Vec<Generator> {
    let h = height;
    let sway = |t: f32, k: usize| 0.05 * h * jitter(k, salt) * t;
    let stem: Vec<[f32; 4]> = (0..6)
        .map(|i| {
            let t = i as f32 / 5.0;
            let thick = h * (0.020 * (1.0 - t) + 0.0045);
            [
                foot[0] + sway(t, i),
                foot[1] + h * t,
                foot[2] + sway(t, i + 20),
                thick.max(0.012),
            ]
        })
        .collect();
    // A point of the stem, as the crown's own frame has it.
    let on_stem = |t: f32| {
        let at = (t * 5.0).clamp(0.0, 4.999);
        let (i, part) = (at as usize, at.fract());
        let [a, b] = [stem[i], stem[i + 1]].map(|[x, y, z, _]| Vec3::new(x, y, z));
        a.lerp(b, part) - Vec3::from(foot)
    };
    let leaves = 0.07 + 0.024 * h;
    let mut calls = Vec::new();
    let mut twig = |at: Vec3, toward: Vec3, roll: f32| {
        let turn =
            Quat::from_rotation_arc(Vec3::X, toward.normalize()) * Quat::from_rotation_x(roll);
        let put = numbers(&[at.x, at.y, at.z, turn.w, turn.x, turn.y, turn.z, leaves]);
        calls.push(format!("~1: T({put})"));
    };
    let mut limbs = Vec::new();
    // A small tree has fewer of them.
    let count = (6.0 + h * 0.5).min(10.0) as usize;
    for i in 0..count {
        let t = 0.34 + 0.58 / count as f32 * i as f32;
        let a = TAU * (0.382 * i as f32 + 0.08 * jitter(i, salt + 3));
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos());
        // The lower ones reach furthest; all rise first and then lean out.
        let reach =
            h * (0.235 - 0.15 / count as f32 * i as f32) * (1.0 + 0.2 * jitter(i, salt + 5));
        let from = on_stem(t);
        let bend = from + out * reach * 0.48 + Vec3::Y * reach * 0.62;
        let tip = from + out * reach + Vec3::Y * reach * 0.92;
        for (a, b, r) in [(from, bend, 0.0042), (bend, tip, 0.0026)] {
            let run = b - a;
            let r = (r * h).max(0.008);
            let put = numbers(&[a.x, a.y, a.z, run.x, run.y, run.z, r]);
            limbs.push(format!("~1: B({put})"));
        }
        let fall = |k: usize| 0.35 + 0.35 * jitter(i * 3 + k, salt + 7).abs();
        twig(bend, out * 0.3 + side - Vec3::Y * fall(0), i as f32);
        twig(
            from.lerp(bend, 0.6),
            out - side * 0.8 - Vec3::Y * fall(1),
            2.0 + i as f32,
        );
        twig(tip, out - Vec3::Y * fall(2), 1.3 * i as f32);
        if h > 7.0 {
            twig(
                from.lerp(bend, 0.85),
                out - side - Vec3::Y * 0.2,
                3.1 * i as f32,
            );
            twig(
                bend.lerp(tip, 0.5),
                side - out * 0.2 + Vec3::Y * 0.3,
                1.7 * i as f32,
            );
        }
        if i % 2 == 0 {
            twig(tip, side * 0.9 + out * 0.3 + Vec3::Y * 0.5, 0.7 * i as f32);
        }
    }
    for (k, (x, z)) in [(0.5, 0.2), (-0.4, 0.4), (0.0, -0.5)]
        .into_iter()
        .enumerate()
    {
        twig(
            on_stem(0.90 + 0.04 * k as f32),
            Vec3::new(x, 1.0, z),
            k as f32,
        );
    }
    limbs.extend(calls);
    let crown = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}{TWIGS}",
            limbs.join(" | ")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: salt as u64 + 1,
        materials: HashMap::from(
            [
                ("Bark", Coat::White),
                ("Gold", Coat::Gold),
                ("Amber", Coat::Amber),
                ("Green", Coat::Fresh),
            ]
            .map(|(slot, coat)| (slot.to_string(), coat.into())),
        ),
        round_meshes: vec!["Disc".to_string()],
        solid_meshes: vec!["None".to_string()],
    };
    vec![
        limb(&stem, [8, 2], Coat::Birch),
        prim(crown, foot, id_quat()),
    ]
}

/// A tuft of tall grass on `foot`: blades that arch away from it, each a
/// sickle in the plane it leans in, some of them gone to straw.
pub(super) fn tuft(foot: [f32; 3], height: f32, salt: usize) -> Generator {
    const BLADES: usize = 9;
    let blades: Vec<String> = (0..BLADES)
        .map(|k| {
            let a = TAU * (k as f32 / BLADES as f32) + 0.5 * jitter(k, salt);
            let high = height * (1.0 + 0.35 * jitter(k, salt + 9));
            let wide = high * (0.55 + 0.3 * jitter(k, salt + 21));
            let put = numbers(&[(a / 2.0).cos(), (a / 2.0).sin(), wide, high]);
            format!("~1: G({put})")
        })
        .collect();
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}\n\
             G(w, j, a, b) --> Rotate(w, 0, j, 0) Translate(0.02, -0.02, 0) Size(a, b, 0.014) GOf\n\
             GOf --> 60% Mat(\"Grass\") Blade | 40% Mat(\"Straw\") Blade\n\
             Blade --> Polygon((0, 0), (0.16, 0), (0.26, 0.4), (0.54, 0.74), (1, 0.9), (0.44, 0.9), (0.1, 0.52)) I(\"Sheet\")",
            blades.join(" | ")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: salt as u64 + 1,
        materials: HashMap::from(
            [("Grass", Coat::Grass), ("Straw", Coat::Fresh)]
                .map(|(slot, coat)| (slot.to_string(), coat.into())),
        ),
        round_meshes: Vec::new(),
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, foot, id_quat())
}

/// What stands of a brick wall `size` large (its length, height and
/// thickness), its lower left corner seen from the front at `corner`, facing
/// the front once turned about Y.
///
/// `steps` is its broken top from left to right, each step from where the
/// last one ended to a share of the length, and its height as a share: brick
/// breaks in steps. `windows` are its openings in shares, from, to, sill and
/// head.
pub(super) fn broken(
    steps: &[[f32; 2]],
    windows: &[[f32; 4]],
    size: [f32; 3],
    corner: [f32; 3],
    yaw: f32,
) -> Generator {
    let [w, h, thick] = size;
    let mut cuts: Vec<f32> = steps.iter().map(|step| step[0]).collect();
    cuts.push(0.0);
    cuts.extend(windows.iter().flat_map(|window| [window[0], window[1]]));
    cuts.sort_by(f32::total_cmp);
    cuts.dedup();
    let mut blocks = Vec::new();
    for pair in cuts.windows(2) {
        let [from, to] = [pair[0], pair[1]];
        let mid = (from + to) / 2.0;
        let top = steps
            .iter()
            .find(|step| mid < step[0])
            .map_or(1.0, |s| s[1]);
        let mut stand = |low: f32, high: f32| {
            if high > low {
                let put = numbers(&[from * w, low * h, (to - from) * w, (high - low) * h]);
                blocks.push(format!("~1: B({put})"));
            }
        };
        match windows.iter().find(|o| o[0] < mid && mid < o[1]) {
            Some([_, _, sill, head]) => {
                stand(0.0, sill.min(top));
                stand(*head, top);
            }
            None => stand(0.0, top),
        }
    }
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}\n\
             B(x, y, a, b) --> Translate(x, y, 0) Size(a, b, {thick}) Mat(\"Wall\") I(\"Wall\")",
            blocks.join(" | ")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, thick]),
        seed: 1,
        materials: HashMap::from([("Wall".to_string(), Coat::Oxblood.into())]),
        round_meshes: Vec::new(),
        solid_meshes: vec!["Wall".to_string()],
    };
    prim(kind, corner, quat_y(yaw))
}
