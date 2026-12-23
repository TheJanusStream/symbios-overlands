//! What the colony grows (#972): the orange tree under the dome, salads and
//! tomatoes in the beds, grass that came along in somebody's pocket.
//!
//! A [`Garden`] writes all its plants into one or two `Shape` nodes: leaves
//! are flat ragged sheets with several tips each, so that a crown has a
//! loose outline and sky between its leaves; stems are rods and fruit is
//! turned. Nothing in it is solid. A plant is written down once: its like
//! at another place is the same one, turned.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::util::{id_quat, jitter, limb, numbers, prim};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;

/// The most calls and bytes of one node.
const LISTED: usize = 200;
const FULL: usize = 11_000;

/// A sprig of leaves, a single blade, and a flower, in their own squares.
const SPRIG: &str = "Polygon((0.5,1),(0.58,0.68),(0.88,0.86),(0.74,0.58),(1,0.42),(0.7,0.38),(0.74,0.06),(0.5,0.3),(0.22,0.04),(0.32,0.36),(0,0.34),(0.28,0.54),(0.08,0.82),(0.42,0.68)) I(\"Sheet\")";
const BLADE: &str = "Polygon((0.5,0),(0.82,0.25),(1,0.58),(0.8,0.84),(0.5,1),(0.2,0.84),(0,0.58),(0.18,0.25)) I(\"Sheet\")";
const BLOOM: &str = "Polygon((0.5,1),(0.62,0.66),(0.98,0.65),(0.68,0.44),(0.79,0.1),(0.5,0.3),(0.21,0.1),(0.32,0.44),(0.02,0.65),(0.38,0.66)) I(\"Sheet\")";

/// One thing drawn: its coat, its shape's letter and its numbers. A whole
/// plant is `P`, and its coat says nothing.
type Call = (Coat, char, String);

/// Plants, each where it stands in the piece.
pub(super) struct Garden {
    salt: usize,
    calls: Vec<Call>,
    /// The plants drawn so far, each round its own foot, by what it is.
    kinds: Vec<(String, Vec<Call>)>,
}

/// Numbers to two places: a leaf shows no more.
fn short(all: &[f32]) -> String {
    let all: Vec<String> = all
        .iter()
        .map(|v| {
            let text = format!("{v:.2}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text == "-0" { "0" } else { text }.to_string()
        })
        .collect();
    all.join(",")
}

impl Garden {
    pub fn new(salt: usize) -> Self {
        Self {
            salt,
            calls: Vec::new(),
            kinds: Vec::new(),
        }
    }

    /// The plant called `kind` on `foot`, turned by `yaw`; `draw` draws it
    /// round the origin where it is the first of its kind.
    fn plant(&mut self, kind: String, foot: Vec3, yaw: f32, draw: impl FnOnce(&mut Self)) {
        let known = self.kinds.iter().position(|(name, _)| *name == kind);
        let known = known.unwrap_or_else(|| {
            let before = std::mem::take(&mut self.calls);
            draw(self);
            let drawn = std::mem::replace(&mut self.calls, before);
            self.kinds.push((kind, drawn));
            self.kinds.len() - 1
        });
        let (sin, cos) = (yaw / 2.0).sin_cos();
        let put = numbers(&[foot.x, foot.y, foot.z, cos, sin]);
        self.calls
            .push((Coat::Leaf, 'P', format!("{known}({put})")));
    }

    /// A turn nobody else in the bed has.
    fn any_way(&self) -> f32 {
        2.4 * self.calls.len() as f32
    }

    fn flat(&mut self, shape: char, coat: Coat, at: Vec3, turn: Quat, size: [f32; 2]) {
        let turn = [turn.w, turn.x, turn.y, turn.z];
        let put = if matches!(shape, 'L' | 'H') {
            format!("{},{}", short(&at.to_array()), short(&turn)) + "," + &short(&size[..1])
        } else {
            format!("{},{}", numbers(&at.to_array()), short(&turn)) + "," + &numbers(&size)
        };
        self.calls.push((coat, shape, put));
    }

    /// A straight stem.
    fn stem(&mut self, coat: Coat, a: Vec3, b: Vec3, r: f32) {
        let run = b - a;
        let put = numbers(&[a.x, a.y, a.z, run.x, run.y, run.z, r]);
        self.calls.push((coat, 'B', put));
    }

    /// A round fruit, its middle at `at`.
    pub fn fruit(&mut self, at: [f32; 3], r: f32, coat: Coat) {
        let [x, y, z] = at;
        self.calls.push((coat, 'F', numbers(&[x, y, z, r])));
    }

    /// Sprigs in a loose ball round the origin, `n` of them, darker below
    /// than above, each on a twig from its middle.
    fn ball(&mut self, r: f32, n: usize, leaf: f32) {
        let salt = self.salt;
        for i in 0..n {
            // Evenly round the ball, each a little out of its place.
            let up = 1.0 - 1.72 * (i as f32 + 0.5) / n as f32;
            let a = 2.399_963 * i as f32 + 0.5 * jitter(i, salt + 31);
            let level = (1.0 - up * up).max(0.0).sqrt();
            let out = Vec3::new(level * a.cos(), up, level * a.sin());
            let far = r * (0.90 + 0.16 * jitter(i, salt + 32));
            let lean = Vec3::new(
                jitter(i, salt + 33),
                0.5 * jitter(i, salt + 34),
                jitter(i, salt + 35),
            );
            let look = (out + 0.75 * lean).normalize_or(Vec3::Y);
            let turn = Quat::from_rotation_arc(Vec3::Z, look)
                * Quat::from_rotation_z(TAU * 0.5 * jitter(i, salt + 36));
            let coat = match (up * 2.0 + jitter(i, salt + 37)) as i32 {
                1.. => Coat::Fresh,
                0 => Coat::Leaf,
                _ => Coat::Shade,
            };
            let size = leaf * (1.0 + 0.25 * jitter(i, salt + 38));
            self.flat('L', coat, out * far, turn, [size, size]);
        }
        self.salt += 7;
    }

    /// A tree `high` on `foot`, its crown several loose balls, hung with
    /// fruit. Its trunk is a part of its own, given back.
    #[must_use]
    pub fn tree(&mut self, foot: [f32; 3], high: f32, fruit: usize) -> Generator {
        let h = high;
        let root = Vec3::from(foot);
        let bend = |t: f32| {
            Vec3::new(
                0.05 * h * (2.6 * t).sin(),
                h * t,
                0.03 * h * (3.4 * t).sin(),
            )
        };
        let trunk: Vec<[f32; 4]> = (0..5)
            .map(|i| {
                let t = 0.52 * i as f32 / 4.0;
                let p = root + bend(t);
                let flare = if i == 0 { 1.55 } else { 1.0 };
                [p.x, p.y, p.z, h * (0.026 - 0.018 * t) * flare]
            })
            .collect();
        let fork = root + bend(0.46);
        const BALLS: [[f32; 4]; 6] = [
            [0.0, 0.80, 0.02, 0.205],
            [0.19, 0.66, 0.08, 0.172],
            [-0.18, 0.67, 0.10, 0.172],
            [0.06, 0.63, -0.19, 0.172],
            [-0.14, 0.61, -0.13, 0.172],
            [0.04, 0.60, 0.21, 0.172],
        ];
        for (i, [x, y, z, r]) in BALLS.into_iter().enumerate() {
            let middle = root + Vec3::new(x, y, z) * h;
            self.stem(Coat::Bark, fork, middle, 0.0075 * h);
            // The top one, and the lower ones, which are alike.
            let (kind, n) = if i == 0 { ("crown", 46) } else { ("bough", 38) };
            self.plant(format!("{kind} {h}"), middle, 2.1 * i as f32, |g| {
                g.ball(r * h, n, 0.105 * h);
                for i in 0..fruit.div_ceil(BALLS.len()) {
                    let a = 2.4 * i as f32 + 0.4;
                    let up = 0.15 - 0.55 * ((i * 5) % 7) as f32 / 7.0;
                    let level = (1.0 - up * up).sqrt();
                    let out = Vec3::new(level * a.cos(), up, level * a.sin()) * r * h;
                    let put = numbers(&[out.x, out.y, out.z, 0.019 * h]);
                    g.calls.push((Coat::Fruit, 'G', put));
                }
            });
        }
        limb(&trunk, [9, 3], Coat::Bark)
    }

    /// A bush: sprigs in a ball that sits on the ground.
    pub fn bush(&mut self, foot: [f32; 3], r: f32) {
        let n = (18.0 + 14.0 * r) as usize;
        let way = self.any_way();
        let foot = Vec3::from(foot);
        let middle = foot + Vec3::Y * 0.62 * r;
        self.stem(Coat::Bark, foot, middle, 0.014);
        self.plant(format!("bush {r}"), middle, way, |g| {
            g.ball(0.80 * r, n, 0.72 * r);
        });
    }

    /// A head of blades that lean out from its middle, `long` each.
    pub fn rosette(&mut self, foot: [f32; 3], long: f32, coats: [Coat; 2]) {
        let way = self.any_way();
        let kind = format!("rosette {long} {coats:?}");
        self.plant(kind, foot.into(), way, |g| g.head(long, coats));
    }

    fn head(&mut self, long: f32, coats: [Coat; 2]) {
        let salt = self.salt;
        for i in 0..7 {
            let a = TAU * i as f32 / 7.0 + 0.4 * jitter(i, salt);
            let lean = 0.95 - 0.55 * (i % 2) as f32 + 0.15 * jitter(i, salt + 1);
            let size = long * (1.0 + 0.15 * jitter(i, salt + 2));
            let turn = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-lean);
            // A blade is broad across the way it leans.
            let turn = turn * Quat::from_rotation_y(FRAC_PI_2);
            let mid = turn * Vec3::Y * size * 0.5;
            self.flat('V', coats[i % 2], mid, turn, [size * 0.56, size]);
        }
        self.salt += 3;
    }

    /// Tall grass or young corn: narrow blades that arch.
    pub fn grass(&mut self, foot: [f32; 3], high: f32) {
        let way = self.any_way();
        self.plant(format!("grass {high}"), foot.into(), way, |g| g.tuft(high));
    }

    fn tuft(&mut self, high: f32) {
        let salt = self.salt;
        for i in 0..8 {
            let a = TAU * i as f32 / 8.0 + 0.5 * jitter(i, salt);
            let lean = 0.38 + 0.25 * jitter(i, salt + 1);
            let size = high * (0.85 + 0.25 * jitter(i, salt + 2));
            let turn = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-lean);
            let turn = turn * Quat::from_rotation_y(FRAC_PI_2);
            let mid = turn * Vec3::Y * size * 0.5;
            let coat = [Coat::Leaf, Coat::Fresh][i % 2];
            self.flat('V', coat, mid, turn, [size * 0.13, size]);
        }
        self.salt += 3;
    }

    /// A plant tied to its stake, `high`, with `fruit` in this coat.
    pub fn staked(&mut self, foot: [f32; 3], high: f32, fruit: Coat) {
        let way = self.any_way();
        let kind = format!("staked {high} {fruit:?}");
        self.plant(kind, foot.into(), way, |g| g.climber(high, fruit));
    }

    fn climber(&mut self, high: f32, fruit: Coat) {
        let salt = self.salt;
        self.stem(Coat::Amber, Vec3::ZERO, Vec3::Y * high, 0.011);
        let n = (high * 19.0) as usize;
        for i in 0..n {
            let t = (i as f32 + 0.8) / n as f32;
            let a = 2.4 * i as f32;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let far = 0.10 + 0.05 * jitter(i, salt);
            let look = (out + Vec3::Y * 0.6 * jitter(i, salt + 1)).normalize();
            let turn = Quat::from_rotation_arc(Vec3::Z, look)
                * Quat::from_rotation_z(3.0 * jitter(i, salt + 2));
            let at = out * far + Vec3::Y * high * t;
            let coat = [Coat::Leaf, Coat::Fresh, Coat::Leaf][i % 3];
            self.flat('H', coat, at, turn, [0.29, 0.29]);
            if i % 4 == 1 {
                let hang = at + out * 0.05 - Vec3::Y * 0.05;
                self.stem(Coat::Leaf, at - out * far, hang, 0.006);
                self.fruit(hang.to_array(), 0.038, fruit);
            }
        }
        self.salt += 3;
    }

    /// A flower on its stem, two blades at its foot.
    pub fn flower(&mut self, foot: [f32; 3], high: f32, coat: Coat) {
        // They look to the front, more or less.
        let way = 0.8 * jitter(self.calls.len(), 5);
        let kind = format!("flower {high} {coat:?}");
        self.plant(kind, foot.into(), way, |g| g.bloom(high, coat));
    }

    fn bloom(&mut self, high: f32, coat: Coat) {
        let salt = self.salt;
        let foot = Vec3::ZERO;
        let lean = Vec3::new(jitter(1, salt), 0.0, jitter(2, salt)) * 0.18 * high;
        let head = foot + lean + Vec3::Y * high;
        self.stem(Coat::Leaf, foot, head, 0.010);
        let look = (Vec3::new(jitter(3, salt), 0.9, jitter(4, salt) - 0.5)).normalize();
        let turn = Quat::from_rotation_arc(Vec3::Z, look);
        let wide = 0.42 * high.min(0.55);
        self.flat('O', coat, head + look * 0.012, turn, [wide, wide]);
        self.flat(
            'O',
            Coat::Amber,
            head + look * 0.020,
            turn,
            [0.36 * wide, 0.36 * wide],
        );
        for i in 0..2 {
            let a = 3.1 * i as f32 + salt as f32;
            let turn = Quat::from_rotation_y(-a)
                * Quat::from_rotation_z(-0.7)
                * Quat::from_rotation_y(FRAC_PI_2);
            let long = 0.55 * high;
            let mid = foot + turn * Vec3::Y * long * 0.5;
            self.flat('V', Coat::Fresh, mid, turn, [0.3 * long, long]);
        }
        self.salt += 3;
    }

    /// The plants as they stand, a node or two.
    pub fn grown(self) -> Vec<Generator> {
        let mut out = Vec::new();
        let mut page = Page::default();
        for call in &self.calls {
            if page.calls.len() == LISTED || page.long > FULL {
                out.push(std::mem::take(&mut page).bound(&self.kinds));
            }
            page.long += call.2.len() + 14;
            if let Some(kind) = plant_of(call).filter(|kind| !page.plants.contains(kind)) {
                page.plants.push(kind);
                let drawn = self.kinds[kind].1.iter();
                page.long += drawn.map(|(.., put)| put.len() + 14).sum::<usize>();
            }
            page.calls.push(call.clone());
        }
        if !page.calls.is_empty() {
            out.push(page.bound(&self.kinds));
        }
        out
    }
}

/// Which plant a call places, if it places one.
fn plant_of((_, shape, put): &Call) -> Option<usize> {
    (*shape == 'P')
        .then(|| put.split('(').next()?.parse().ok())
        .flatten()
}

/// What one node holds: calls, the plants among them, and how long it is.
#[derive(Default)]
struct Page {
    calls: Vec<Call>,
    plants: Vec<usize>,
    long: usize,
}

impl Page {
    /// One node with these plants.
    fn bound(self, kinds: &[(String, Vec<Call>)]) -> Generator {
        let list = |calls: &[Call]| {
            let all = calls.iter().map(|(coat, shape, put)| match shape {
                'P' => format!("~1: P{put}"),
                _ => format!("~1: {shape}{coat:?}({put})"),
            });
            all.collect::<Vec<_>>().join(" | ")
        };
        let mut shapes: Vec<(Coat, char)> = Vec::new();
        let mut coats: Vec<Coat> = Vec::new();
        let inside = self.plants.iter().flat_map(|kind| &kinds[*kind].1);
        for (coat, shape, _) in self.calls.iter().chain(inside) {
            if *shape == 'P' {
                continue;
            }
            if !coats.contains(coat) {
                coats.push(*coat);
            }
            if !shapes.contains(&(*coat, *shape)) {
                shapes.push((*coat, *shape));
            }
        }
        // What hangs on a twig is itself and the twig.
        let twigs = shapes.iter().any(|(_, s)| matches!(s, 'L' | 'H' | 'G'));
        if twigs && !coats.contains(&Coat::Bark) {
            coats.push(Coat::Bark);
        }
        for (hung, bare) in [('G', 'F'), ('L', 'M'), ('H', 'M')] {
            for i in 0..shapes.len() {
                let (coat, shape) = shapes[i];
                if shape == hung && !shapes.contains(&(coat, bare)) {
                    shapes.push((coat, bare));
                }
            }
        }
        let mut rules = String::new();
        for kind in &self.plants {
            rules.push_str(&format!(
                "\nP{kind}(x, y, z, c, s) --> Translate(x, y, z) Rotate(c, 0, s, 0) Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}",
                list(&kinds[*kind].1)
            ));
        }
        for (coat, shape) in &shapes {
            let mat = format!("Mat(\"{coat:?}\")");
            let name = format!("{shape}{coat:?}");
            rules.push_str(&match shape {
                'B' => format!(
                    "\n{name}(x, y, z, a, b, c, r) --> Translate(x, y, z) {mat} BL(a, b, c, sqrt(a * a + b * b + c * c), r)"
                ),
                'F' => format!("\n{name}(x, y, z, r) --> Translate(x, y, z) {mat} FP(r)"),
                'G' => format!(
                    "\n{name}(x, y, z, r) --> Split(Z) {{ ~1: F{coat:?}(x, y, z, r) | ~1: TW(x, y, z, sqrt(x * x + y * y + z * z)) }}"
                ),
                'L' => format!(
                    "\n{name}(x, y, z, w, i, j, k, a) --> Split(Z) {{ ~1: M{coat:?}(x, y, z, w, i, j, k, a) | ~1: TW(x, y, z, sqrt(x * x + y * y + z * z)) }}"
                ),
                'H' => format!(
                    "\n{name}(x, y, z, w, i, j, k, a) --> Split(Z) {{ ~1: M{coat:?}(x, y, z, w, i, j, k, a) | ~1: TH(x, y, z, sqrt(x * x + z * z)) }}"
                ),
                'M' => format!(
                    "\n{name}(x, y, z, w, i, j, k, a) --> Translate(x, y, z) {mat} LS(w, i, j, k, a, a)"
                ),
                _ => format!(
                    "\n{name}(x, y, z, w, i, j, k, a, b) --> Translate(x, y, z) {mat} {shape}S(w, i, j, k, a, b)"
                ),
            });
        }
        let drawn = |shape: char| shapes.iter().any(|(_, s)| *s == shape);
        if drawn('B') {
            rules.push_str("\nBL(a, b, c, l, r) --> Rotate(l + b, c, 0, -a) Translate(-r, 0, -r) Size(2 * r, l, 2 * r) I(\"Disc\")");
        }
        if drawn('F') {
            rules.push_str("\nFP(r) --> Split(Z) { ~1: FA(r) | ~1: FB(r) | ~1: FC(r) }\nFA(r) --> Translate(-r, 0.4 * r, -r) Size(2 * r, 0.55 * r, 2 * r) Taper(0.55) I(\"Disc\")\nFB(r) --> Translate(-r, -0.4 * r, r) Rotate(0, 1, 0, 0) Size(2 * r, 0.55 * r, 2 * r) Taper(0.55) I(\"Disc\")\nFC(r) --> Translate(-r, -0.4 * r, -r) Size(2 * r, 0.8 * r, 2 * r) I(\"Disc\")");
        }
        // A twig from the middle, or straight out from a stake.
        if drawn('L') || drawn('G') {
            rules.push_str("\nTW(x, y, z, l) --> Rotate(l + y, z, 0, -x) TI(l)");
        }
        if drawn('H') {
            rules.push_str("\nTH(x, y, z, l) --> Translate(0, y, 0) Rotate(l, z, 0, -x) TI(l)");
        }
        if twigs {
            rules.push_str("\nTI(l) --> Translate(-0.005, 0, -0.005) Size(0.01, l, 0.01) Mat(\"Bark\") I(\"Twig\")");
        }
        for (shape, name, outline) in [('M', 'L', SPRIG), ('V', 'V', BLADE), ('O', 'O', BLOOM)] {
            if drawn(shape) {
                rules.push_str(&format!(
                    "\n{name}S(w, i, j, k, a, b) --> Rotate(w, i, j, k) Translate(-a / 2, -b / 2, 0) Size(a, b, 0.001) {outline}"
                ));
            }
        }
        let kind = GeneratorKind::Shape {
            grammar_source: format!(
                "Lot --> Size(0.001, 0.001, 0.001) Split(Z) {{ {} }}{rules}",
                list(&self.calls)
            ),
            root_rule: "Lot".to_string(),
            footprint: Fp3([0.001, 0.0, 0.001]),
            seed: 1,
            materials: coats
                .into_iter()
                .map(|coat| (format!("{coat:?}"), coat.into()))
                .collect::<HashMap<_, _>>(),
            round_meshes: if drawn('B') || drawn('F') {
                vec!["Disc".to_string()]
            } else {
                Vec::new()
            },
            solid_meshes: vec!["None".to_string()],
        };
        prim(kind, [0.0; 3], id_quat())
    }
}
