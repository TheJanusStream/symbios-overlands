//! The Wave (#972): four bands of colour that run in one long low swell
//! along everything the festival builds, sky over leaf over yellow over
//! orange. A band comes to each end at the height it left the other, so it
//! runs on from one building to the next.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    cuboid_tapered, id_quat, limb, number, numbers, prim, quat_mul, quat_y, quat_z, up_along,
};
use crate::pds::{Fp2, Fp3, Generator, GeneratorKind};

use super::coats::Coat;

/// The four bands on a flat face whose front looks along -Z once turned by
/// `yaw`: `at` the middle of them all, `long` their run, `band` how high one
/// is, `rise` how far the swell carries them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wave {
    pub at: [f32; 3],
    pub long: f32,
    pub band: f32,
    pub rise: f32,
    pub yaw: f32,
}

impl Wave {
    /// Boards `thick` through, the upper ones a hair the thicker.
    pub(super) fn boards(&self, thick: f32, coats: [Coat; 4]) -> Vec<Generator> {
        coats
            .into_iter()
            .enumerate()
            .map(|(i, coat)| {
                let size = [self.band, self.long, thick - 0.005 * i as f32];
                let mut kind = cuboid_tapered(size, 0.0, coat.into());
                if let Some(torture) = kind.torture_mut() {
                    torture.s_bend = Fp2([self.rise, 0.0]);
                }
                let [x, y, z] = self.at;
                let up = (1.5 - i as f32) * self.band;
                // Its length runs to the right hand of one who stands before
                // it, its first side up.
                let turn = quat_mul(quat_y(self.yaw), quat_z(FRAC_PI_2));
                prim(kind, [x, y + up, z], turn)
            })
            .collect()
    }
}

/// The four bands as round ropes of `thick` along a path: `path` gives the
/// middle of them all at a share of the way, and they lie one under the
/// other. Up to 16 `stations`.
pub(super) fn ropes(
    path: impl Fn(f32) -> [f32; 3],
    stations: usize,
    thick: f32,
    coats: [Coat; 4],
) -> Vec<Generator> {
    coats
        .into_iter()
        .enumerate()
        .map(|(i, coat)| {
            let up = (1.5 - i as f32) * 1.9 * thick;
            let run: Vec<[f32; 4]> = (0..stations)
                .map(|k| {
                    let [x, y, z] = path(k as f32 / (stations - 1) as f32);
                    [x, y + up, z, thick]
                })
                .collect();
            limb(&run, [8, 3], coat)
        })
        .collect()
}

/// The same in one part, for a long way: `pieces` straight lengths, each a
/// hair longer than its share, so that no gap shows at a bend.
pub(super) fn cords(
    path: impl Fn(f32) -> [f32; 3],
    pieces: usize,
    thick: f32,
    coats: [Coat; 4],
) -> Generator {
    let calls: Vec<String> = (0..pieces)
        .map(|k| {
            let [a, b] = [k, k + 1].map(|k| path(k as f32 / pieces as f32));
            let run = [0, 1, 2].map(|i| b[i] - a[i]);
            let long = run.iter().map(|v| v * v).sum::<f32>().sqrt() + 0.12 * thick;
            let [x, y, z] = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
            let [p, q, r, w] = up_along(run).0;
            format!("~1:P({})", numbers(&[x, y, z, w, p, q, r, long]))
        })
        .collect();
    let bands: Vec<String> = (0..4)
        .map(|i| {
            let up = number((1.5 - i as f32) * 1.9 * thick);
            let d = number(2.0 * thick);
            let slot = ["A", "B", "C", "D"][i];
            format!(
                "\nC{i}(w,p,q,r,l) --> Translate(0,{up},0) Rotate(w,p,q,r) Translate(-{d}/2,-l/2,-{d}/2) Size({d},l,{d}) Mat(\"{slot}\") I(\"Disc\")"
            )
        })
        .collect();
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Size(0.001,0.001,0.001) Split(Z) {{ {} }}\n\
             P(x,y,z,w,p,q,r,l) --> Translate(x,y,z) Split(Z) {{ ~1: C0(w,p,q,r,l) | ~1: C1(w,p,q,r,l) | ~1: C2(w,p,q,r,l) | ~1: C3(w,p,q,r,l) }}{}",
            calls.join(" | "),
            bands.concat(),
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: ["A", "B", "C", "D"]
            .into_iter()
            .zip(coats)
            .map(|(slot, coat)| (slot.to_string(), coat.into()))
            .collect(),
        round_meshes: vec!["Disc".to_string()],
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, [0.0; 3], id_quat())
}

/// How high the swell stands at a share of its way.
pub(super) fn swell(t: f32) -> f32 {
    (TAU * t).sin()
}

/// A flat outline of one coat, `size` large, in points of its own unit
/// square, drawn on both its sides. It stands on its lower left corner's
/// middle: its front looks along -Z.
pub(super) fn sheet(size: [f32; 2], outline: &[[f32; 2]], coat: Coat) -> Generator {
    let corners: Vec<String> = outline
        .iter()
        .map(|[x, y]| format!("({},{})", number(1.0 - x), number(*y)))
        .collect();
    let [w, h] = size.map(number);
    let kind = GeneratorKind::Shape {
        grammar_source: format!(
            "Lot --> Translate(-{w}/2,0,0) Size({w},{h},0.001) Mat(\"A\") Polygon({}) I(\"Sheet\")",
            corners.join(",")
        ),
        root_rule: "Lot".to_string(),
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: [("A".to_string(), coat.into())].into(),
        round_meshes: Vec::new(),
        solid_meshes: vec!["None".to_string()],
    };
    prim(kind, [0.0; 3], quat_y(0.0))
}
