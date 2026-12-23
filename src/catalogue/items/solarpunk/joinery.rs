//! What the set is joined of (#972): ribs of laminated timber bent like the
//! stalks of a leaf, whorls of glass petals, sheets cut to an outline, tubs
//! and kerbs turned on a wheel.
//!
//! Everything here is drawn round its own foot or where it is told to stand;
//! nothing is solid until it is made [`firm`](crate::catalogue::items::util::firm).

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    blade, id_quat, limb, number, numbers, plus, prim, prim_scaled, quat_mul, quat_x, quat_y,
    round, thrown, turned, turns,
};
use crate::pds::{Fp, Fp3, Fp4, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};

use super::coats::Coat;

/// `n` stations on the curve that leaves the first of `through` toward the
/// second and comes to the fourth from the third, its thickness going evenly
/// from the first of `thick` to the last.
pub(in crate::catalogue::items) fn swept(
    through: [[f32; 3]; 4],
    thick: [f32; 2],
    n: usize,
) -> Vec<[f32; 4]> {
    (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let s = 1.0 - t;
            let share = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
            let [x, y, z] =
                [0, 1, 2].map(|axis| (0..4).map(|k| share[k] * through[k][axis]).sum::<f32>());
            [x, y, z, thick[0] * s + thick[1] * t]
        })
        .collect()
}

/// A bent rib: [`swept`] and drawn, seven stations of six sides.
pub(in crate::catalogue::items) fn rib(
    through: [[f32; 3]; 4],
    thick: [f32; 2],
    coat: Coat,
) -> Generator {
    limb(&swept(through, thick, 7), [6, 3], coat)
}

/// `n` petals round the upright through the origin, the first at `turn`: each
/// runs out through `run` (how far out, how high, half how thick) and is
/// `wide` times as wide as thick. The `coats` go round in their order.
pub(in crate::catalogue::items) fn whorl(
    n: usize,
    turn: f32,
    run: &[[f32; 3]],
    wide: f32,
    coats: &[Coat],
) -> Vec<Generator> {
    turns(n)
        .map(|(i, a)| blade(turn + a, run, wide, [8, 4], coats[i % coats.len()].into()))
        .collect()
}

/// A level sheet cut to `outline` (x and z, in metres), its face at `y`:
/// water, a lawn, a flat pane. It is seen from both sides.
pub(in crate::catalogue::items) fn flat(
    outline: &[[f32; 2]],
    y: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    cutout(outline, [0.0, y, 0.0], quat_x(FRAC_PI_2), coat)
}

/// A sheet cut to `outline`, whose corners are metres from `at` across and
/// up; it faces the front once turned by `turn`, and is seen from both sides.
pub(in crate::catalogue::items) fn cutout(
    outline: &[[f32; 2]],
    at: [f32; 3],
    turn: Fp4,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let ends = |axis: usize| {
        let all = outline.iter().map(|corner| corner[axis]);
        all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
    };
    let ([x0, x1], [y0, y1]) = (ends(0), ends(1));
    let (w, h) = (x1 - x0, y1 - y0);
    let corners: Vec<String> = outline
        .iter()
        .map(|[x, y]| format!("({},{})", number((x - x0) / w), number((y - y0) / h)))
        .collect();
    let rules = format!(
        "Lot --> Size({}, 0) Cut\nCut --> Mat(\"A\") Polygon({}) I(\"Sheet\")",
        numbers(&[w, h]),
        corners.join(",")
    );
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, 0.02]),
        seed: 1,
        materials: HashMap::from([("A".to_string(), coat.into())]),
        round_meshes: Vec::new(),
        // Never drawn: an empty list would say that nobody has thought about
        // what is solid here.
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, plus(at, turned(turn, [x0, y0, 0.0])), turn)
}

/// `n` petals of two sheets each, folded along their middle, round the
/// upright through the origin, the first at `turn`: each stands `out` from it
/// and leans outward by `lean` (radians, 0 upright). `half` is the right half
/// of one, from its foot to its tip. Light enough to have many of: they are
/// made for [`bind`](crate::catalogue::items::util::bind).
pub(in crate::catalogue::items) fn petals(
    n: usize,
    turn: f32,
    [out, lean]: [f32; 2],
    half: &[[f32; 2]],
    coats: &[Coat],
) -> Vec<Generator> {
    turns(n)
        .flat_map(|(k, a)| {
            let a = a + turn;
            let stands = quat_mul(quat_y(FRAC_PI_2 - a), quat_x(lean));
            [-1.0_f32, 1.0].map(|side| {
                let sheet: Vec<[f32; 2]> = half.iter().map(|&[x, y]| [side * x, y]).collect();
                cutout(
                    &sheet,
                    round(a, out, 0.0),
                    quat_mul(stands, quat_y(-0.30 * side)),
                    coats[k % coats.len()],
                )
            })
        })
        .collect()
}

/// A tub turned like a pot and drawn out along X by `long`: radius and height
/// up the outside, over the rim and down inside.
pub(in crate::catalogue::items) fn tub(
    outline: &[(f32, f32)],
    long: f32,
    sides: u32,
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let round = thrown(outline, sides, foot, coat);
    prim_scaled(round.kind, foot, round.transform.rotation, [long, 1.0, 1.0])
}

/// A net of thin bars: every run of `runs` through its corners, and once
/// more at each of its turns round the upright through the origin (radians,
/// as [`round`] counts them). All of it
/// is one L-system, so one mesh and one draw, whatever hangs in it.
pub(in crate::catalogue::items) fn net(
    runs: &[(Vec<[f32; 3]>, Vec<f32>)],
    thick: f32,
    coat: Coat,
) -> Generator {
    let mut axiom = String::new();
    let mut rules = String::new();
    for (k, (corners, turned_by)) in runs.iter().enumerate() {
        let name = format!("W{}", char::from(b'a' + (k / 26) as u8))
            + &char::from(b'a' + (k % 26) as u8).to_string();
        for turn in turned_by {
            axiom += &format!("[/({}){name}]", number(turn.to_degrees()));
        }
        rules += &format!("{name} : * -> ");
        // The turtle starts at the origin with its head up.
        let (mut at, mut frame) = ([0.0_f32; 3], id_quat());
        for (i, corner) in corners.iter().enumerate() {
            let way = [0, 1, 2].map(|axis| corner[axis] - at[axis]);
            let long = way.iter().map(|v| v * v).sum::<f32>().sqrt();
            let back = Fp4([-frame.0[0], -frame.0[1], -frame.0[2], frame.0[3]]);
            let [x, y, z] = turned(back, way.map(|v| v / long));
            let (roll, pitch) = ((-x).atan2(z), y.clamp(-1.0, 1.0).acos());
            if pitch > 0.0005 {
                let [r, p] = [roll, pitch].map(f32::to_degrees);
                rules += &format!("/({})&({})/({})", number(r), number(p), number(-r));
                let about = quat_mul(quat_mul(quat_y(-roll), quat_x(pitch)), quat_y(roll));
                frame = quat_mul(frame, about);
            }
            if i == 0 {
                rules += &format!("f({})!({})", number(long), number(thick));
            } else {
                rules += &format!("F({})", number(long));
            }
            at = *corner;
        }
        rules.push('\n');
    }
    let kind = GeneratorKind::LSystem {
        source_code: format!("omega: {axiom}\n{rules}"),
        finalization_code: String::new(),
        iterations: 1,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(thick),
        elasticity: Fp(0.0),
        tropism: None,
        materials: HashMap::from([(0, coat.into())]),
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    };
    prim(kind, [0.0; 3], id_quat())
}

/// A fiddlehead, the way a young frond ends: `n` stations on a curl round
/// `middle` in the plane that faces the front. It starts at the angle `from`
/// (radians, 0 to the right, up a quarter turn), goes round by `sweep`, and
/// its radius and its thickness go evenly from the first of their pair to
/// the last.
pub(in crate::catalogue::items) fn curl(
    middle: [f32; 3],
    [from, sweep]: [f32; 2],
    radius: [f32; 2],
    thick: [f32; 2],
    n: usize,
) -> Vec<[f32; 4]> {
    (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let r = radius[0] + (radius[1] - radius[0]) * t;
            let a = from + sweep * t;
            let [x, y, z] = plus(middle, [r * a.cos(), r * a.sin(), 0.0]);
            [x, y, z, thick[0] + (thick[1] - thick[0]) * t]
        })
        .collect()
}
