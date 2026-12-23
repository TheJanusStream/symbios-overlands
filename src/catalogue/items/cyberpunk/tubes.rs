//! The night market's signs (#972): pictures in neon tube, never words. A
//! koi, a fan, a bowl of noodles, a crane, an eye, a fox's mask; and the
//! holograms, a whale and a dancer drawn in thin lines in the air.
//!
//! A sign of forty bends would cost a record forty parts and the renderer
//! forty draws. A [`Sketch`] writes them as one `Shape` node instead: a list
//! of rods, drums and boxes, each in its coat, which costs one draw a coat.
//! It has nothing solid in it, so [`bind`](crate::catalogue::items::util::bind)
//! writes several of them into one node again.
//!
//! A [`Picture`] is drawn in a square one unit wide, its middle at the
//! origin: x to the right and y up **as one stands before it**, which is
//! toward -X of a piece whose front is -Z.

use std::collections::HashMap;

use crate::catalogue::items::util::{id_quat, number, plus, prim};
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::Coat;

/// What a [`Sketch`] can call, and the rules that say how, each call's own
/// first. All but the last of a call's numbers are lengths, its first three
/// the place; `true` marks a last one that is a share.
///
/// `J` and `Q` are a paper lantern and its rings by the end of its string,
/// `H` and `G` a long one's; `N` is a rod from a point along a run and `K`
/// one that narrows; `D` an upright drum that narrows upward and `U` one
/// that narrows downward, `E` and `V` the same drawn out into ovals; `B` a
/// box and `P` a plate that faces the front.
const SHAPES: [(&str, bool, &[&str]); 12] = [
    (
        "J",
        false,
        &[
            "J(x,y,z,r)-->Translate(x-split.i,y,z) JP(r)",
            "JP(r)-->Size(3,1,1) Split(X) {1:D(0,-r*0.8,0,r,r*0.58,0.42)|1:D(0,-r*1.36,0,r*1.02,r*0.57,0)|1:U(0,-r*1.93,0,r,r*0.58,0.42)}",
        ],
    ),
    (
        "Q",
        false,
        &[
            "Q(x,y,z,r)-->Translate(x-split.i,y,z) QC(r)",
            "QC(r)-->Size(3,1,1) Split(X) {1:D(0,-r*0.24,0,r*0.48,r*0.26,0.2)|1:D(0,-r*2.12,0,r*0.48,r*0.22,0)|1:D(0,-r*2.9,0,r*0.1,r*0.8,0)}",
        ],
    ),
    (
        "H",
        false,
        &[
            "H(x,y,z,r)-->Translate(x-split.i,y,z) HP(r)",
            "HP(r)-->Size(3,1,1) Split(X) {1:D(0,-r*0.62,0,r,r*0.4,0.32)|1:D(0,-r*2.4,0,r*1.02,r*1.8,0)|1:U(0,-r*2.78,0,r,r*0.4,0.32)}",
        ],
    ),
    (
        "G",
        false,
        &[
            "G(x,y,z,r)-->Translate(x-split.i,y,z) GC(r)",
            "GC(r)-->Size(2,1,1) Split(X) {1:D(0,-r*0.24,0,r*0.6,r*0.26,0.1)|1:D(0,-r*3,0,r*0.6,r*0.26,0)}",
        ],
    ),
    (
        "N",
        false,
        &[
            "N(x,y,z,a,b,c,r)-->Translate(x-split.i,y,z) NL(a,b,c,sqrt(a*a+b*b+c*c),r)",
            "NL(a,b,c,l,r)-->Rotate(l+b,c,0,-a) Translate(-r,-r*0.4,-r) Size(2*r,l+r*0.8,2*r) I(\"Disc\")",
        ],
    ),
    (
        "K",
        true,
        &[
            "K(x,y,z,a,b,c,r,t)-->Translate(x-split.i,y,z) KL(a,b,c,sqrt(a*a+b*b+c*c),r,t)",
            "KL(a,b,c,l,r,t)-->Rotate(l+b,c,0,-a) Translate(-r,0,-r) Size(2*r,l,2*r) Taper(t) I(\"Disc\")",
        ],
    ),
    (
        "D",
        true,
        &["D(x,y,z,r,h,t)-->Translate(x-split.i-r,y,z-r) Size(2*r,h,2*r) Taper(t) I(\"Disc\")"],
    ),
    (
        "U",
        true,
        &[
            "U(x,y,z,r,h,t)-->Translate(x-split.i-r,y+h,z+r) Rotate(0,1,0,0) Size(2*r,h,2*r) Taper(t) I(\"Disc\")",
        ],
    ),
    (
        "E",
        true,
        &["E(x,y,z,a,h,c,t)-->Translate(x-split.i-a,y,z-c) Size(2*a,h,2*c) Taper(t) I(\"Disc\")"],
    ),
    (
        "V",
        true,
        &[
            "V(x,y,z,a,h,c,t)-->Translate(x-split.i-a,y+h,z+c) Rotate(0,1,0,0) Size(2*a,h,2*c) Taper(t) I(\"Disc\")",
        ],
    ),
    (
        "B",
        false,
        &["B(x,y,z,w,h,d)-->Translate(x-split.i-w/2,y-h/2,z-d/2) Size(w,h,d) I(\"Bar\")"],
    ),
    (
        "P",
        false,
        &[
            "P(x,y,z,r,t)-->Translate(x-split.i-r,y+r,z-t/2) Rotate(1,1,0,0) Size(2*r,t,2*r) I(\"Disc\")",
        ],
    ),
];

/// The longest list one rule may hold.
const LISTED: usize = 200;

/// One of a sketch's shapes: which, and its numbers.
#[derive(Clone, Debug)]
pub(super) struct Call {
    pub(super) shape: &'static str,
    pub(super) given: Vec<f32>,
}

impl Call {
    fn text(&self) -> String {
        let given: Vec<String> = self.given.iter().map(|v| number(*v)).collect();
        format!("1:{}({})", self.shape, given.join(","))
    }

    /// The same shape `by` as large.
    pub(super) fn sized(&self, by: f32) -> Self {
        let share = SHAPES
            .iter()
            .any(|(s, share, _)| *s == self.shape && *share);
        let lengths = self.given.len() - usize::from(share);
        let mut sized = self.clone();
        sized.given[..lengths].iter_mut().for_each(|v| *v *= by);
        sized
    }

    /// The same shape carried along `by`.
    pub(super) fn moved(mut self, by: [f32; 3]) -> Self {
        for (v, by) in self.given.iter_mut().zip(by) {
            *v += by;
        }
        self
    }
}

/// Rods, drums and boxes in one part.
#[derive(Clone, Default)]
pub(super) struct Sketch {
    coats: Vec<(SovereignMaterialSettings, Vec<Call>)>,
}

impl Sketch {
    /// One more shape in `coat`.
    pub(super) fn push(&mut self, coat: &SovereignMaterialSettings, call: Call) {
        match self.coats.iter_mut().find(|(known, _)| known == coat) {
            Some((_, calls)) => calls.push(call),
            None => self.coats.push((coat.clone(), vec![call])),
        }
    }

    fn call(&mut self, coat: Coat, shape: &'static str, given: &[f32]) {
        let given = given.to_vec();
        self.push(&coat.into(), Call { shape, given });
    }

    /// Every shape with its coat.
    pub(super) fn calls(&self) -> impl Iterator<Item = (&SovereignMaterialSettings, &Call)> {
        let coats = self.coats.iter();
        coats.flat_map(|(coat, calls)| calls.iter().map(move |call| (coat, call)))
    }

    /// The shapes a sketch's own rules call, or `None` for any other rules.
    pub(super) fn read(
        source: &str,
        materials: &HashMap<String, SovereignMaterialSettings>,
    ) -> Option<Vec<(SovereignMaterialSettings, Call)>> {
        let mut out = Vec::new();
        for page in source.lines().filter(|line| line.starts_with('L')).skip(1) {
            let (head, list) = page.split_once("Split(X) {")?;
            let coat = materials.get(head.split('"').nth(1)?)?;
            for call in list.strip_suffix('}')?.split('|') {
                let (name, given) = call.strip_prefix("1:")?.split_once('(')?;
                let (shape, ..) = SHAPES.iter().find(|(shape, ..)| *shape == name)?;
                let given = given.strip_suffix(')')?.split(',');
                let given = given.map(|v| v.parse().ok()).collect::<Option<_>>()?;
                out.push((coat.clone(), Call { shape, given }));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// A sketch of one coat for each coat, or several where its calls are
    /// more than `most` bytes.
    pub(super) fn by_coat(&self, most: usize) -> Vec<(SovereignMaterialSettings, Sketch)> {
        let mut out: Vec<(SovereignMaterialSettings, Sketch)> = Vec::new();
        for (coat, calls) in &self.coats {
            let mut long = most;
            for call in calls {
                let more = call.text().len() + 1;
                if long + more > most {
                    out.push((coat.clone(), Sketch::default()));
                    long = 0;
                }
                long += more;
                if let Some((_, open)) = out.last_mut() {
                    open.push(coat, call.clone());
                }
            }
        }
        out
    }

    /// A round rod from `a` to `b`.
    pub(super) fn rod(&mut self, coat: Coat, a: [f32; 3], b: [f32; 3], r: f32) -> &mut Self {
        self.tapered(&coat.into(), [a, b], [r; 2]);
        self
    }

    /// A round rod between `ends`, `radii` thick at each.
    pub(super) fn tapered(
        &mut self,
        coat: &SovereignMaterialSettings,
        ends: [[f32; 3]; 2],
        radii: [f32; 2],
    ) {
        let [a, b] = ends;
        let even = (radii[0] - radii[1]).abs() < 0.03 * radii[0].max(radii[1]);
        // A turn's quaternion has no size for a rod that runs straight down.
        let turned_round = if even {
            b[1] < a[1]
        } else {
            radii[1] > radii[0]
        };
        let (a, b, r) = if turned_round {
            (b, a, radii[1])
        } else {
            (a, b, radii[0])
        };
        let [x, y, z] = a;
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let narrower = 1.0 - radii[0].min(radii[1]) / r.max(1e-6);
        let [p, q, s] = run;
        let (shape, given) = if even {
            ("N", vec![x, y, z, p, q, s, r])
        } else if q < -0.97 * long {
            (
                "U",
                vec![x + p / 2.0, y - long, z + s / 2.0, r, long, narrower],
            )
        } else {
            ("K", vec![x, y, z, p, q, s, r, narrower])
        };
        self.push(coat, Call { shape, given });
    }

    /// A lump about `at`, `half` its three radii: a round one in four drums,
    /// a square one - a cushion - in two boxes.
    pub(super) fn lump(
        &mut self,
        coat: &SovereignMaterialSettings,
        at: [f32; 3],
        half: [f32; 3],
        round: bool,
    ) {
        let [x, y, z] = at;
        let [a, b, c] = half;
        let mut add = |shape, given: Vec<f32>| self.push(coat, Call { shape, given });
        if !round {
            add("B", vec![x, y, z, 2.0 * a, 1.3 * b, 2.0 * c]);
            add("B", vec![x, y, z, 1.84 * a, 2.0 * b, 1.84 * c]);
            return;
        }
        let (waist, up) = (0.835, 0.55);
        add("E", vec![x, y, z, a, up * b, c, 1.0 - waist]);
        add("V", vec![x, y - up * b, z, a, up * b, c, 1.0 - waist]);
        let (a, c, tip) = (a * waist, c * waist, (1.0 - up) * b);
        add("E", vec![x, y + up * b, z, a, tip, c, 0.75]);
        add("V", vec![x, y - b, z, a, tip, c, 0.75]);
    }

    /// Rods from point to point.
    pub(super) fn line(&mut self, coat: Coat, points: &[[f32; 3]], r: f32) -> &mut Self {
        for pair in points.windows(2) {
            self.rod(coat, pair[0], pair[1], r);
        }
        self
    }

    /// An upright drum standing on `foot`, narrower at its top by `taper`;
    /// a negative one is narrower at its foot by as much.
    pub(super) fn drum(
        &mut self,
        coat: Coat,
        foot: [f32; 3],
        r: f32,
        h: f32,
        taper: f32,
    ) -> &mut Self {
        let [x, y, z] = foot;
        let shape = if taper < 0.0 { "U" } else { "D" };
        self.call(coat, shape, &[x, y, z, r, h, taper.abs()]);
        self
    }

    /// A paper lantern `r` wide on the end of its string at `at`, `long`
    /// or round, between two iron rings.
    pub(super) fn paper(&mut self, coat: Coat, at: [f32; 3], r: f32, long: bool) -> &mut Self {
        let [x, y, z] = at;
        let [paper, rings] = if long { ["H", "G"] } else { ["J", "Q"] };
        self.call(coat, paper, &[x, y, z, r]);
        self.call(Coat::Iron, rings, &[x, y, z, r]);
        self
    }

    /// A box about its middle.
    pub(super) fn bar(&mut self, coat: Coat, at: [f32; 3], size: [f32; 3]) -> &mut Self {
        let [x, y, z] = at;
        let [w, h, d] = size;
        self.call(coat, "B", &[x, y, z, w, h, d]);
        self
    }

    /// A round plate about its middle that faces the front.
    pub(super) fn plate(&mut self, coat: Coat, at: [f32; 3], r: f32, thick: f32) -> &mut Self {
        let [x, y, z] = at;
        self.call(coat, "P", &[x, y, z, r, thick]);
        self
    }

    /// `picture`, `size` wide, about `at`, in tubes `cord` thick, its three
    /// gases `gas`; it faces the front, or the back if `size` is negative.
    pub(super) fn picture(
        &mut self,
        picture: &Picture,
        at: [f32; 3],
        size: f32,
        cord: f32,
        gas: [Coat; 3],
    ) -> &mut Self {
        for (which, smooth, points) in picture.0 {
            let run: Vec<[f32; 3]> = bends(points, *smooth)
                .iter()
                .map(|[x, y]| [at[0] - x * size, at[1] + y * size.abs(), at[2]])
                .collect();
            self.line(gas[*which], &run, cord);
        }
        self
    }

    /// The part, set down in the middle of what it draws, which stays where
    /// it is: a book of many asks each how far it reaches.
    pub(super) fn centred(&self) -> Generator {
        let middle = [0, 1, 2].map(|k| {
            let along = || self.calls().map(|(_, call)| call.given[k]);
            (along().fold(f32::MAX, f32::min) + along().fold(f32::MIN, f32::max)) / 2.0
        });
        let mut moved = Sketch::default();
        for (coat, call) in self.calls() {
            moved.push(coat, call.clone().moved(middle.map(|v| -v)));
        }
        moved.at(plus(middle, [0.0; 3]))
    }

    /// The part, its origin at `at`.
    pub(super) fn at(&self, at: [f32; 3]) -> Generator {
        let slot = |i: usize| char::from(b'A' + i as u8).to_string();
        let mut names = Vec::new();
        let mut rules = String::new();
        for (i, (_, calls)) in self.coats.iter().enumerate() {
            for some in calls.chunks(LISTED) {
                let n = names.len();
                let list: Vec<String> = some.iter().map(Call::text).collect();
                names.push(format!("1:L{n}({n})"));
                rules.push_str(&format!(
                    "\nL{n}(n)-->Translate(-n,0,0) Mat(\"{}\") Size({},1,1) Split(X) {{{}}}",
                    slot(i),
                    list.len(),
                    list.join("|")
                ));
            }
        }
        // The lanterns come first, for they call the drums.
        for (shape, _, how) in SHAPES {
            if rules.contains(&format!("1:{shape}(")) {
                for rule in how {
                    rules.push('\n');
                    rules.push_str(rule);
                }
            }
        }
        let round = rules.contains("I(\"Disc\")");
        let kind = GeneratorKind::Shape {
            grammar_source: format!(
                "Lot-->Size({},1,1) Split(X) {{{}}}{rules}",
                names.len(),
                names.join("|")
            ),
            root_rule: "Lot".to_string(),
            footprint: Fp3([1.0, 0.0, 1.0]),
            seed: 1,
            materials: self
                .coats
                .iter()
                .enumerate()
                .map(|(i, (coat, _))| (slot(i), coat.clone()))
                .collect(),
            round_meshes: if round {
                vec!["Disc".to_string()]
            } else {
                Vec::new()
            },
            solid_meshes: vec!["None".to_string()],
        };
        prim(kind, at, id_quat())
    }
}

/// A drawing in strokes: which of its three gases, whether it bends smoothly,
/// and its points.
pub(super) struct Picture(&'static [(usize, bool, &'static [[f32; 2]])]);

/// The points of a stroke to lay straight tubes between: a smooth one is a
/// curve through them, cut where it bends.
fn bends(points: &[[f32; 2]], smooth: bool) -> Vec<[f32; 2]> {
    const FINE: usize = 8;
    /// How far a tube may lie beside its curve.
    const NEAR: f32 = 0.0055;
    if !smooth {
        return points.to_vec();
    }
    let last = points.len() - 1;
    let round = points[0] == points[last];
    let get = |i: isize| -> [f32; 2] {
        let n = last as isize;
        let i = if round {
            i.rem_euclid(n)
        } else {
            i.clamp(0, n)
        };
        points[i as usize]
    };
    let mut run = Vec::new();
    for i in 0..last as isize {
        let [a, b, c, d] = [get(i - 1), get(i), get(i + 1), get(i + 2)];
        for k in 0..FINE {
            let t = k as f32 / FINE as f32;
            run.push([0, 1].map(|j| {
                0.5 * (2.0 * b[j]
                    + (c[j] - a[j]) * t
                    + (2.0 * a[j] - 5.0 * b[j] + 4.0 * c[j] - d[j]) * t * t
                    + (3.0 * b[j] - a[j] - 3.0 * c[j] + d[j]) * t * t * t)
            }));
        }
    }
    run.push(points[last]);
    let mut kept = vec![run[0]];
    kept.extend(cut(&run, NEAR));
    kept
}

/// The points of `run` after its first that a line within `near` of it needs.
fn cut(run: &[[f32; 2]], near: f32) -> Vec<[f32; 2]> {
    let (a, b) = (run[0], run[run.len() - 1]);
    let [p, q] = [b[0] - a[0], b[1] - a[1]];
    let long = p.hypot(q);
    let off = |v: &[f32; 2]| {
        let [x, y] = [v[0] - a[0], v[1] - a[1]];
        if long < 1e-4 {
            x.hypot(y)
        } else {
            ((x * q - y * p) / long).abs()
        }
    };
    let mut most = (0, near);
    for (i, v) in run.iter().enumerate() {
        if off(v) > most.1 {
            most = (i, off(v));
        }
    }
    if most.0 == 0 {
        return vec![b];
    }
    let mut kept = cut(&run[..=most.0], near);
    kept.extend(cut(&run[most.0..], near));
    kept
}

/// A carp leaping upward: its body, its fins, its scales.
pub(super) const KOI: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.14, 0.46],
            [0.04, 0.42],
            [0.20, 0.27],
            [0.28, 0.04],
            [0.19, -0.16],
            [0.04, -0.28],
            [-0.08, -0.33],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.14, 0.46],
            [-0.17, 0.32],
            [-0.06, 0.19],
            [0.01, 0.04],
            [0.01, -0.10],
            [-0.04, -0.20],
            [-0.11, -0.28],
        ],
    ),
    (
        1,
        true,
        &[
            [-0.11, -0.28],
            [-0.22, -0.19],
            [-0.38, -0.20],
            [-0.48, -0.32],
            [-0.36, -0.31],
            [-0.23, -0.35],
        ],
    ),
    (
        1,
        true,
        &[
            [-0.23, -0.35],
            [-0.31, -0.43],
            [-0.29, -0.52],
            [-0.15, -0.47],
            [-0.08, -0.33],
        ],
    ),
    (
        1,
        true,
        &[
            [0.20, 0.27],
            [0.33, 0.25],
            [0.40, 0.10],
            [0.38, -0.05],
            [0.28, 0.00],
        ],
    ),
    (
        1,
        true,
        &[
            [-0.07, 0.19],
            [-0.21, 0.16],
            [-0.33, 0.03],
            [-0.29, -0.05],
            [-0.13, -0.01],
            [0.0, 0.06],
        ],
    ),
    (
        2,
        true,
        &[[-0.16, 0.27], [-0.04, 0.26], [0.05, 0.33], [0.06, 0.41]],
    ),
    (
        2,
        true,
        &[
            [0.0, 0.16],
            [0.06, 0.23],
            [0.11, 0.16],
            [0.17, 0.22],
            [0.23, 0.15],
        ],
    ),
    (
        2,
        true,
        &[
            [0.03, 0.02],
            [0.09, 0.09],
            [0.15, 0.02],
            [0.21, 0.08],
            [0.27, 0.01],
        ],
    ),
    (
        2,
        true,
        &[
            [0.02, -0.12],
            [0.08, -0.05],
            [0.13, -0.12],
            [0.18, -0.06],
            [0.22, -0.11],
        ],
    ),
    (2, false, &[[-0.08, 0.35], [-0.05, 0.39]]),
    (1, true, &[[-0.14, 0.46], [-0.25, 0.47], [-0.31, 0.38]]),
]);

/// A folding fan, open, with its tassel.
pub(super) const FAN: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.48, 0.05],
            [-0.38, 0.27],
            [-0.21, 0.41],
            [0.0, 0.46],
            [0.21, 0.41],
            [0.38, 0.27],
            [0.48, 0.05],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.21, -0.12],
            [-0.12, 0.0],
            [0.0, 0.04],
            [0.12, 0.0],
            [0.21, -0.12],
        ],
    ),
    (1, false, &[[-0.48, 0.05], [0.0, -0.32], [0.48, 0.05]]),
    (1, false, &[[-0.35, 0.29], [0.0, -0.32], [0.35, 0.29]]),
    (1, false, &[[-0.18, 0.41], [0.0, -0.32], [0.18, 0.41]]),
    (1, false, &[[0.0, 0.45], [0.0, -0.32]]),
    (2, true, &[[0.0, -0.32], [0.05, -0.40], [0.0, -0.49]]),
    (
        2,
        true,
        &[
            [-0.33, 0.12],
            [-0.19, 0.27],
            [0.0, 0.32],
            [0.19, 0.27],
            [0.33, 0.12],
        ],
    ),
]);

/// A bowl of noodles, two sticks over it and its steam.
pub(super) const BOWL: Picture = Picture(&[
    (0, false, &[[-0.40, 0.0], [0.40, 0.0]]),
    (
        0,
        true,
        &[
            [-0.40, 0.0],
            [-0.35, -0.20],
            [-0.18, -0.36],
            [0.18, -0.36],
            [0.35, -0.20],
            [0.40, 0.0],
        ],
    ),
    (
        0,
        false,
        &[[-0.17, -0.36], [-0.14, -0.45], [0.14, -0.45], [0.17, -0.36]],
    ),
    (
        1,
        true,
        &[
            [-0.32, -0.12],
            [-0.21, -0.18],
            [-0.11, -0.11],
            [0.0, -0.17],
            [0.11, -0.11],
            [0.21, -0.18],
            [0.32, -0.12],
        ],
    ),
    (1, false, &[[0.03, 0.03], [0.44, 0.40]]),
    (1, false, &[[0.12, 0.02], [0.48, 0.33]]),
    (
        2,
        true,
        &[[-0.27, 0.0], [-0.33, 0.14], [-0.23, 0.27], [-0.30, 0.39]],
    ),
    (
        2,
        true,
        &[[-0.10, 0.0], [-0.16, 0.17], [-0.05, 0.30], [-0.12, 0.46]],
    ),
]);

/// A crane on the wing, its neck stretched out.
pub(super) const CRANE: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.47, 0.10],
            [-0.36, 0.13],
            [-0.24, 0.05],
            [-0.10, 0.02],
            [0.08, -0.02],
            [0.20, -0.10],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.36, 0.09],
            [-0.22, -0.05],
            [-0.05, -0.12],
            [0.10, -0.12],
            [0.20, -0.10],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.14, 0.03],
            [-0.06, 0.24],
            [0.08, 0.40],
            [0.27, 0.48],
            [0.24, 0.35],
            [0.30, 0.31],
            [0.23, 0.22],
            [0.26, 0.15],
            [0.16, 0.09],
            [0.08, -0.02],
        ],
    ),
    (1, true, &[[-0.05, 0.10], [0.02, 0.23], [0.13, 0.34]]),
    (1, true, &[[0.02, 0.06], [0.08, 0.16], [0.16, 0.23]]),
    (1, false, &[[0.20, -0.10], [0.46, -0.24]]),
    (1, false, &[[0.17, -0.11], [0.43, -0.29]]),
    (2, true, &[[-0.42, 0.13], [-0.37, 0.155], [-0.32, 0.12]]),
    (
        2,
        true,
        &[
            [0.44, 0.06],
            [0.33, 0.0],
            [0.22, 0.05],
            [0.33, 0.10],
            [0.44, 0.06],
        ],
    ),
]);

/// An open eye under its brow.
pub(super) const EYE: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.48, 0.0],
            [-0.27, 0.19],
            [0.0, 0.26],
            [0.27, 0.19],
            [0.48, 0.0],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.48, 0.0],
            [-0.27, -0.16],
            [0.0, -0.21],
            [0.27, -0.16],
            [0.48, 0.0],
        ],
    ),
    (
        1,
        true,
        &[
            [0.0, 0.17],
            [0.12, 0.12],
            [0.17, 0.0],
            [0.12, -0.12],
            [0.0, -0.17],
            [-0.12, -0.12],
            [-0.17, 0.0],
            [-0.12, 0.12],
            [0.0, 0.17],
        ],
    ),
    (
        2,
        true,
        &[
            [0.0, 0.07],
            [0.07, 0.0],
            [0.0, -0.07],
            [-0.07, 0.0],
            [0.0, 0.07],
        ],
    ),
    (2, false, &[[-0.33, 0.24], [-0.40, 0.35]]),
    (2, false, &[[-0.12, 0.33], [-0.15, 0.46]]),
    (2, false, &[[0.12, 0.33], [0.15, 0.46]]),
    (2, false, &[[0.33, 0.24], [0.40, 0.35]]),
    (0, true, &[[-0.20, -0.27], [0.0, -0.32], [0.20, -0.27]]),
]);

/// The mask of a fox.
pub(super) const MASK: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.37, 0.10],
            [-0.33, -0.08],
            [-0.17, -0.27],
            [0.0, -0.42],
            [0.17, -0.27],
            [0.33, -0.08],
            [0.37, 0.10],
        ],
    ),
    (
        0,
        false,
        &[
            [-0.37, 0.10],
            [-0.39, 0.48],
            [-0.14, 0.24],
            [0.0, 0.21],
            [0.14, 0.24],
            [0.39, 0.48],
            [0.37, 0.10],
        ],
    ),
    (2, false, &[[-0.31, 0.21], [-0.32, 0.35], [-0.21, 0.24]]),
    (2, false, &[[0.31, 0.21], [0.32, 0.35], [0.21, 0.24]]),
    (
        1,
        true,
        &[
            [-0.27, 0.09],
            [-0.18, 0.09],
            [-0.09, -0.02],
            [-0.19, -0.02],
            [-0.27, 0.09],
        ],
    ),
    (
        1,
        true,
        &[
            [0.27, 0.09],
            [0.18, 0.09],
            [0.09, -0.02],
            [0.19, -0.02],
            [0.27, 0.09],
        ],
    ),
    (
        2,
        false,
        &[[-0.05, -0.24], [0.05, -0.24], [0.0, -0.31], [-0.05, -0.24]],
    ),
    (
        2,
        true,
        &[
            [0.0, 0.16],
            [0.05, 0.08],
            [0.0, 0.01],
            [-0.05, 0.08],
            [0.0, 0.16],
        ],
    ),
    (2, false, &[[-0.27, -0.12], [-0.13, -0.17]]),
    (2, false, &[[0.27, -0.12], [0.13, -0.17]]),
]);

/// A cat that beckons, its paw up.
pub(super) const CAT: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.24, 0.10],
            [-0.28, -0.06],
            [-0.25, -0.30],
            [-0.10, -0.46],
            [0.12, -0.46],
            [0.27, -0.32],
            [0.28, -0.10],
            [0.22, 0.08],
        ],
    ),
    (
        0,
        false,
        &[
            [-0.24, 0.10],
            [-0.27, 0.42],
            [-0.13, 0.32],
            [0.09, 0.32],
            [0.23, 0.42],
            [0.22, 0.08],
        ],
    ),
    (
        0,
        true,
        &[
            [0.27, -0.02],
            [0.38, 0.12],
            [0.36, 0.30],
            [0.45, 0.32],
            [0.48, 0.14],
            [0.40, -0.10],
            [0.28, -0.18],
        ],
    ),
    (1, true, &[[-0.15, 0.16], [-0.10, 0.21], [-0.05, 0.16]]),
    (1, true, &[[0.03, 0.16], [0.08, 0.21], [0.13, 0.16]]),
    (
        1,
        true,
        &[
            [-0.07, 0.07],
            [-0.03, 0.03],
            [-0.01, 0.07],
            [0.01, 0.03],
            [0.05, 0.07],
        ],
    ),
    (2, true, &[[-0.22, -0.04], [0.0, -0.09], [0.21, -0.04]]),
    (
        2,
        true,
        &[
            [0.0, -0.09],
            [0.06, -0.15],
            [0.0, -0.21],
            [-0.06, -0.15],
            [0.0, -0.09],
        ],
    ),
    (1, false, &[[-0.23, 0.09], [-0.40, 0.12]]),
    (1, false, &[[-0.23, 0.05], [-0.39, 0.02]]),
]);

/// A lotus over its water.
pub(super) const LOTUS: Picture = Picture(&[
    (
        0,
        true,
        &[
            [0.0, 0.42],
            [0.12, 0.20],
            [0.10, -0.02],
            [0.0, -0.14],
            [-0.10, -0.02],
            [-0.12, 0.20],
            [0.0, 0.42],
        ],
    ),
    (
        0,
        true,
        &[
            [0.10, 0.20],
            [0.28, 0.30],
            [0.28, 0.05],
            [0.16, -0.10],
            [0.0, -0.14],
        ],
    ),
    (
        0,
        true,
        &[
            [-0.10, 0.20],
            [-0.28, 0.30],
            [-0.28, 0.05],
            [-0.16, -0.10],
            [0.0, -0.14],
        ],
    ),
    (
        2,
        true,
        &[
            [0.29, 0.13],
            [0.47, 0.12],
            [0.36, -0.08],
            [0.18, -0.15],
            [0.0, -0.14],
        ],
    ),
    (
        2,
        true,
        &[
            [-0.29, 0.13],
            [-0.47, 0.12],
            [-0.36, -0.08],
            [-0.18, -0.15],
            [0.0, -0.14],
        ],
    ),
    (
        1,
        true,
        &[
            [-0.44, -0.26],
            [-0.30, -0.21],
            [-0.15, -0.27],
            [0.0, -0.21],
            [0.15, -0.27],
            [0.30, -0.21],
            [0.44, -0.26],
        ],
    ),
    (
        1,
        true,
        &[
            [-0.28, -0.37],
            [-0.14, -0.33],
            [0.0, -0.38],
            [0.14, -0.33],
            [0.28, -0.37],
        ],
    ),
]);

/// A low car, seen from its side.
pub(super) const CAR: Picture = Picture(&[
    (
        0,
        true,
        &[
            [-0.48, -0.10],
            [-0.47, 0.0],
            [-0.33, 0.05],
            [-0.18, 0.20],
            [0.08, 0.21],
            [0.25, 0.07],
            [0.45, 0.03],
            [0.48, -0.10],
        ],
    ),
    (0, false, &[[-0.48, -0.10], [-0.40, -0.10]]),
    (0, false, &[[-0.16, -0.10], [0.16, -0.10]]),
    (0, false, &[[0.40, -0.10], [0.48, -0.10]]),
    (
        1,
        true,
        &[
            [-0.28, 0.02],
            [-0.16, -0.10],
            [-0.28, -0.22],
            [-0.40, -0.10],
            [-0.28, 0.02],
        ],
    ),
    (
        1,
        true,
        &[
            [0.28, 0.02],
            [0.40, -0.10],
            [0.28, -0.22],
            [0.16, -0.10],
            [0.28, 0.02],
        ],
    ),
    (
        2,
        false,
        &[
            [-0.22, 0.07],
            [-0.13, 0.15],
            [0.05, 0.15],
            [0.16, 0.07],
            [-0.22, 0.07],
        ],
    ),
    (2, false, &[[0.55, 0.12], [0.80, 0.12]]),
    (2, false, &[[0.55, 0.0], [0.72, 0.0]]),
]);

/// A crescent moon behind a cloud.
pub(super) const MOON: Picture = Picture(&[
    (
        0,
        true,
        &[[0.12, 0.45], [-0.17, 0.38], [-0.36, 0.14], [-0.34, -0.14]],
    ),
    (
        0,
        true,
        &[[0.12, 0.45], [-0.07, 0.26], [-0.10, 0.04], [0.0, -0.10]],
    ),
    (
        1,
        true,
        &[
            [-0.44, -0.30],
            [-0.46, -0.17],
            [-0.32, -0.13],
            [-0.24, -0.02],
            [-0.08, -0.05],
            [0.02, -0.14],
            [0.18, -0.10],
            [0.24, -0.21],
            [0.40, -0.21],
            [0.42, -0.30],
        ],
    ),
    (1, false, &[[-0.44, -0.30], [0.42, -0.30]]),
    (2, false, &[[-0.24, -0.40], [0.26, -0.40]]),
    (2, false, &[[0.24, 0.12], [0.24, 0.28]]),
    (2, false, &[[0.16, 0.20], [0.32, 0.20]]),
]);

/// A dancer with a ribbon.
pub(super) const DANCER: Picture = Picture(&[
    (
        0,
        true,
        &[
            [0.0, 0.50],
            [0.045, 0.455],
            [0.0, 0.41],
            [-0.045, 0.455],
            [0.0, 0.50],
        ],
    ),
    (
        0,
        true,
        &[[0.0, 0.41], [0.03, 0.30], [0.0, 0.18], [0.03, 0.06]],
    ),
    (
        0,
        true,
        &[
            [-0.20, 0.42],
            [-0.13, 0.31],
            [0.02, 0.34],
            [0.15, 0.29],
            [0.26, 0.36],
        ],
    ),
    (0, true, &[[0.03, 0.30], [0.09, 0.18], [0.09, 0.06]]),
    (
        1,
        true,
        &[
            [-0.02, 0.17],
            [-0.10, 0.02],
            [-0.25, -0.10],
            [-0.12, -0.12],
            [0.02, -0.07],
            [0.15, -0.13],
            [0.28, -0.08],
            [0.16, 0.03],
            [0.09, 0.14],
        ],
    ),
    (0, true, &[[0.0, -0.08], [0.0, -0.28], [0.03, -0.49]]),
    (0, true, &[[0.10, -0.10], [0.20, -0.22], [0.06, -0.30]]),
    (
        2,
        true,
        &[
            [-0.20, 0.42],
            [-0.34, 0.36],
            [-0.27, 0.22],
            [-0.40, 0.10],
            [-0.32, -0.04],
            [-0.42, -0.18],
        ],
    ),
    (
        2,
        true,
        &[
            [0.26, 0.36],
            [0.38, 0.42],
            [0.35, 0.24],
            [0.45, 0.12],
            [0.36, -0.02],
        ],
    ),
]);

/// A whale swimming to the viewer's left and `yaw` from there about the
/// upright, its middle at `at`, `long` from its brow to its flukes: hoops
/// round it and lines along it, with nothing between.
pub(super) fn whale(at: [f32; 3], yaw: f32, long: f32, cord: f32, coats: [Coat; 2]) -> Generator {
    /// Along it, its back, its belly and half its breadth, in lengths.
    const RIBS: [[f32; 4]; 9] = [
        [-0.50, 0.020, -0.050, 0.030],
        [-0.46, 0.075, -0.115, 0.075],
        [-0.36, 0.118, -0.150, 0.112],
        [-0.22, 0.135, -0.150, 0.125],
        [-0.06, 0.125, -0.118, 0.110],
        [0.10, 0.100, -0.060, 0.080],
        [0.24, 0.085, 0.000, 0.050],
        [0.36, 0.090, 0.045, 0.026],
        [0.44, 0.112, 0.085, 0.014],
    ];
    const SIDES: usize = 10;
    let mut sketch = Sketch::default();
    // Seen from the front, +X is on the left: its brow lies there.
    let (sin, cos) = yaw.sin_cos();
    let put = |x: f32, y: f32, z: f32| {
        [
            (z * sin - x * cos) * long,
            y * long,
            (z * cos + x * sin) * long,
        ]
    };
    let ring = |[x, back, belly, half]: [f32; 4]| -> Vec<[f32; 3]> {
        (0..=SIDES)
            .map(|k| {
                let turn = std::f32::consts::TAU * k as f32 / SIDES as f32;
                let middle = (back + belly) / 2.0;
                put(
                    x,
                    middle + (back - belly) / 2.0 * turn.cos(),
                    half * turn.sin(),
                )
            })
            .collect()
    };
    for rib in &RIBS[1..] {
        sketch.line(coats[0], &ring(*rib), cord);
    }
    for k in (0..SIDES).step_by(2) {
        let keel: Vec<[f32; 3]> = RIBS.iter().map(|rib| ring(*rib)[k]).collect();
        sketch.line(coats[0], &keel, cord);
    }
    for side in [-1.0, 1.0] {
        let flukes = [
            [0.43, 0.10, 0.0],
            [0.49, 0.135, 0.09],
            [0.56, 0.165, 0.17],
            [0.52, 0.130, 0.07],
            [0.50, 0.115, 0.0],
        ];
        let fin = [
            [-0.27, -0.085, 0.112],
            [-0.18, -0.150, 0.20],
            [-0.06, -0.185, 0.27],
            [-0.10, -0.130, 0.19],
            [-0.16, -0.060, 0.115],
        ];
        for run in [flukes, fin] {
            let run = run.map(|[x, y, z]| put(x, y, z * side));
            sketch.line(coats[1], &run, cord * 1.2);
        }
        let [x, y, z] = put(-0.38, -0.005, 0.118 * side);
        sketch.drum(coats[1], [x, y, z], long * 0.012, long * 0.02, 0.0);
        let mouth = [[-0.475, -0.060], [-0.38, -0.052], [-0.30, -0.030]];
        let mouth = mouth.map(|[x, y]| put(x, y, (0.075 + (x + 0.475) * 0.29) * side));
        sketch.line(coats[1], &mouth, cord);
    }
    sketch.at(at)
}
