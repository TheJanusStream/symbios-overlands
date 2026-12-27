//! The fair's smith (#972): flat bars, rods and cut sheets drawn once and set
//! many times. A [`Wrought`] is a drawing that becomes one part - a grammar
//! of one rule a line, so that [`bind`](super::book::bind) packs a
//! piece's drawings into one book and keeps what they share once.
//!
//! All of it bends as a plant does: [`whip`] is the line of the whole kit, a
//! stem that runs nearly straight and curls ever tighter to its end.
//!
//! It works in any theme's finish: the resort's plasterers and the sign
//! painters of the old highway draw with it as well.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use bevy::math::{Mat3, Quat, Vec3};

use crate::making::book::decimals;
use crate::making::{aim_y, id_quat, plus, prim, quat_mul, quat_y, quat_z, turned};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

/// A point of a flat drawing: across and up.
pub type P = [f32; 2];

/// The most calls in one split, under the parser's own limit.
const LISTED: usize = 200;

#[derive(Clone, PartialEq)]
enum Bit<C> {
    /// A box or a drum round `at`, its length along its own Y.
    Bar {
        coat: C,
        size: [f32; 3],
        at: [f32; 3],
        turn: Fp4,
        taper: f32,
        round: bool,
    },
    /// A sheet with no thickness, seen from both sides.
    Sheet {
        coat: C,
        outline: Vec<P>,
        at: [f32; 3],
        turn: Fp4,
    },
    Set {
        what: Wrought<C>,
        at: [f32; 3],
        turn: Fp4,
    },
}

/// What a drawing is finished in: this theme's palette, or that of another
/// theme which draws with the same tool.
pub trait Finish: Copy + PartialEq + Into<SovereignMaterialSettings> {}

impl<C: Copy + PartialEq + Into<SovereignMaterialSettings>> Finish for C {}

/// See the module docs.
#[derive(Clone, PartialEq)]
pub struct Wrought<C> {
    bits: Vec<Bit<C>>,
}

impl<C: Finish> Default for Wrought<C> {
    fn default() -> Self {
        Self::new()
    }
}

impl<C: Finish> Wrought<C> {
    pub fn new() -> Self {
        Self { bits: Vec::new() }
    }

    /// Whether nothing has been drawn: such a drawing makes no part.
    pub fn is_empty(&self) -> bool {
        self.bits.is_empty()
    }

    /// A box round `at`.
    pub fn block(&mut self, coat: C, size: [f32; 3], at: [f32; 3]) -> &mut Self {
        self.block_turned(coat, size, at, id_quat())
    }

    /// The same, turned.
    pub fn block_turned(&mut self, coat: C, size: [f32; 3], at: [f32; 3], turn: Fp4) -> &mut Self {
        self.bits.push(Bit::Bar {
            coat,
            size,
            at,
            turn,
            taper: 0.0,
            round: false,
        });
        self
    }

    /// A box round `at` that narrows to its top by the share `taper`: turned
    /// over, to its foot.
    pub fn stump(
        &mut self,
        coat: C,
        size: [f32; 3],
        at: [f32; 3],
        turn: Fp4,
        taper: f32,
    ) -> &mut Self {
        self.bits.push(Bit::Bar {
            coat,
            size,
            at,
            turn,
            taper,
            round: false,
        });
        self
    }

    /// A square bar from `a` to `b`, `thick` across: what is merged with its
    /// like into one mesh, as a round [`rod`](Self::rod) is not.
    pub fn bar(&mut self, coat: C, a: [f32; 3], b: [f32; 3], thick: f32) -> &mut Self {
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let middle = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        let turn = aim_y(run.map(|v| v / long));
        self.block_turned(coat, [thick, long, thick], middle, turn)
    }

    /// A drum round `at`, its axis turned from the upright by `turn` and
    /// narrowed to its top by the share `taper`.
    pub fn drum(
        &mut self,
        coat: C,
        [radius, high]: [f32; 2],
        at: [f32; 3],
        turn: Fp4,
        taper: f32,
    ) -> &mut Self {
        self.bits.push(Bit::Bar {
            coat,
            size: [2.0 * radius, high, 2.0 * radius],
            at,
            turn,
            taper,
            round: true,
        });
        self
    }

    /// A coin round `at` that faces the front.
    pub fn coin(&mut self, coat: C, [radius, thick]: [f32; 2], at: [f32; 3]) -> &mut Self {
        let turn = aim_y([0.0, 0.0, -1.0]);
        self.drum(coat, [radius, thick], at, turn, 0.0)
    }

    /// A round rod from `a` to `b`, thinner at `b` by the share `taper`.
    pub fn rod(&mut self, coat: C, a: [f32; 3], b: [f32; 3], radius: f32, taper: f32) -> &mut Self {
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let middle = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        self.drum(
            coat,
            [radius, long],
            middle,
            aim_y(run.map(|v| v / long)),
            taper,
        )
    }

    /// A round rod along `path`, as thick as each station says.
    pub fn cane(&mut self, coat: C, path: &[[f32; 4]]) -> &mut Self {
        for pair in path.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|p| ([p[0], p[1], p[2]], p[3]));
            // A frustum narrows upward, so the thicker end is its foot.
            let (a, b) = if a.1 >= b.1 { (a, b) } else { (b, a) };
            self.rod(coat, a.0, b.0, a.1, 1.0 - b.1 / a.1);
        }
        self
    }

    /// A flat bar along `path` in the plane at `z`, narrowing from the first
    /// of `wide` to the second. Neighbours lap at their corner, and every
    /// other one is a hair thinner, or their faces would flicker.
    pub fn strap(&mut self, coat: C, path: &[P], wide: [f32; 2], deep: f32, z: f32) -> &mut Self {
        let n = path.len() - 1;
        for (i, pair) in path.windows(2).enumerate() {
            let [a, b] = [pair[0], pair[1]];
            let run = [b[0] - a[0], b[1] - a[1]];
            let share = (i as f32 + 0.5) / n as f32;
            let w = wide[0] + (wide[1] - wide[0]) * share;
            let long = run[0].hypot(run[1]) + w * 0.35;
            let at = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, z];
            let turn = quat_z(-run[0].atan2(run[1]));
            let deep = even(deep) - 0.004 * (i % 2) as f32;
            self.block_turned(coat, [w, long, deep], at, turn);
        }
        self
    }

    /// The same round and back to its first point.
    pub fn ring(&mut self, coat: C, path: &[P], wide: f32, deep: f32, z: f32) -> &mut Self {
        let mut path = path.to_vec();
        path.push(path[0]);
        self.strap(coat, &path, [wide; 2], deep, z)
    }

    /// A sheet cut to `outline` in the plane at `z`.
    pub fn sheet(&mut self, coat: C, outline: &[P], z: f32) -> &mut Self {
        self.sheet_turned(coat, outline, [0.0, 0.0, z], id_quat())
    }

    /// The same, turned round the origin and moved to `at`.
    pub fn sheet_turned(&mut self, coat: C, outline: &[P], at: [f32; 3], turn: Fp4) -> &mut Self {
        self.bits.push(Bit::Sheet {
            coat,
            outline: outline.to_vec(),
            at,
            turn,
        });
        self
    }

    /// A bent leaf that grows out along +X and up from the first of `run`'s
    /// stations - how far out, how high, half how wide - to the last.
    pub fn petal(&mut self, coat: C, run: &[[f32; 3]]) -> &mut Self {
        for pair in run.windows(2) {
            let [[x0, y0, a], [x1, y1, b]] = [pair[0], pair[1]];
            let [x, y] = [x1 - x0, y1 - y0];
            let long = x.hypot(y);
            let outline: &[P] = &[[-a, 0.0], [a, 0.0], [b, long], [-b, long]];
            let outline = if b < 0.002 { &outline[..3] } else { outline };
            let turn = quat_mul(quat_z(-x.atan2(y)), quat_y(PI / 2.0));
            self.sheet_turned(coat, outline, [x0, y0, 0.0], turn);
        }
        self
    }

    /// A flat strip from `a` to `b`, `[wide, thick]`, its flat side to `face`.
    pub fn strip(
        &mut self,
        coat: C,
        [a, b]: [Vec3; 2],
        [wide, thick]: [f32; 2],
        face: Vec3,
    ) -> &mut Self {
        let run = b - a;
        self.block_turned(
            coat,
            [wide, run.length(), thick],
            ((a + b) / 2.0).to_array(),
            faced(run, face),
        )
    }

    /// A rope of one thickness from point to point. Where it bends, each
    /// stretch runs a little into the next: written to the millimetre, two
    /// ends that only met would part.
    pub fn line(&mut self, coat: C, path: &[Vec3], radius: f32) -> &mut Self {
        let lap = (radius * 0.6).max(0.002);
        for (i, pair) in path.windows(2).enumerate() {
            let run = pair[1] - pair[0];
            // A stretch of nothing has no direction.
            if run.length() > 1.0e-3 {
                let over = run.normalize() * lap;
                let a = if i > 0 { pair[0] - over } else { pair[0] };
                let last = i + 2 == path.len();
                let b = if last { pair[1] } else { pair[1] + over };
                self.rod(coat, a.to_array(), b.to_array(), radius, 0.0);
            }
        }
        self
    }

    /// `what` set down at `at` and turned.
    pub fn put(&mut self, what: &Self, at: Vec3, turn: Quat) -> &mut Self {
        self.set(what, at.to_array(), fp4(turn))
    }

    /// `what`, set down at `at`.
    pub fn set(&mut self, what: &Self, at: [f32; 3], turn: Fp4) -> &mut Self {
        self.bits.push(Bit::Set {
            what: what.clone(),
            at,
            turn,
        });
        self
    }

    /// `what` and its mirror image, which is what a flat drawing seen from
    /// behind is.
    pub fn pair(&mut self, what: &Self, [x, y, z]: [f32; 3]) -> &mut Self {
        self.set(what, [x, y, z], id_quat());
        // A hair behind, for where the two cross.
        self.set(what, [-x, y, z + 0.004], quat_y(PI))
    }

    /// `what` set `n` times about the upright axis, the first at `from`.
    pub fn round(&mut self, what: &Self, n: usize, from: f32) -> &mut Self {
        self.about(what, n, from, quat_y)
    }

    /// `what` set `n` times about the axis that looks to the front, the first
    /// where it is drawn.
    pub fn dialled(&mut self, what: &Self, n: usize) -> &mut Self {
        self.about(what, n, 0.0, quat_z)
    }

    /// `n` copies of `what` all the way round, written as a few groups of a
    /// few each, for every copy costs a record fifty bytes.
    fn about(&mut self, what: &Self, n: usize, from: f32, turn: fn(f32) -> Fp4) -> &mut Self {
        let step = TAU / n as f32;
        let few = (2..n)
            .filter(|few| n.is_multiple_of(*few) && few + n / few + 1 < n)
            .min_by_key(|few| few + n / few);
        let (group, few) = match few {
            Some(few) => {
                let mut group = Self::new();
                for i in 0..few {
                    group.set(what, [0.0; 3], turn(step * i as f32));
                }
                (group, few)
            }
            None => (what.clone(), 1),
        };
        for i in 0..n / few {
            self.set(&group, [0.0; 3], turn(from + step * (i * few) as f32));
        }
        self
    }

    /// A flat ring of `n` bars, an even number, `r` across half to their
    /// middle, in the plane at `z`; every other one is a hair thinner.
    pub fn annulus(&mut self, coat: C, [r, wide, deep]: [f32; 3], n: usize, z: f32) -> &mut Self {
        let step = TAU / n as f32;
        let mut two = Self::new();
        for i in 0..2 {
            let turn = step * (i as f32 + 0.5);
            let far = r * (step / 2.0).cos();
            two.block_turned(
                coat,
                [
                    wide,
                    2.0 * r * (step / 2.0).sin() + wide * 0.35,
                    even(deep) - 0.004 * i as f32,
                ],
                [far * turn.cos(), far * turn.sin(), z],
                quat_z(turn),
            );
        }
        self.dialled(&two, n / 2)
    }

    /// The drawing `by` times as large.
    pub fn scaled(&self, by: f32) -> Self {
        let bits = self.bits.iter().cloned().map(|bit| match bit {
            Bit::Bar {
                coat,
                size,
                at,
                turn,
                taper,
                round,
            } => Bit::Bar {
                coat,
                size: size.map(|v| v * by),
                at: at.map(|v| v * by),
                turn,
                taper,
                round,
            },
            Bit::Sheet {
                coat,
                outline,
                at,
                turn,
            } => Bit::Sheet {
                coat,
                outline: outline.iter().map(|p| p.map(|v| v * by)).collect(),
                at: at.map(|v| v * by),
                turn,
            },
            Bit::Set { what, at, turn } => Bit::Set {
                what: what.scaled(by),
                at: at.map(|v| v * by),
                turn,
            },
        });
        Self {
            bits: bits.collect(),
        }
    }

    /// The drawing as one part at `at`.
    pub fn part(&self, at: [f32; 3], turn: Fp4) -> Generator {
        let mut book = Book::new();
        let root = book.group(self);
        let kind = GeneratorKind::Shape {
            grammar_source: format!("Lot --> {root}\n{}", book.rules.join("\n")),
            root_rule: "Lot".to_string(),
            footprint: Fp3([0.001, 0.0, 0.001]),
            seed: 1,
            materials: book
                .coats
                .iter()
                .enumerate()
                .map(|(i, &coat)| (slot(i), coat.into()))
                .collect(),
            round_meshes: if book.round {
                vec!["Disc".to_string()]
            } else {
                Vec::new()
            },
            // Never drawn: an empty list would say that nobody has thought
            // about what is solid here.
            solid_meshes: vec!["None".to_string()],
        };
        prim(kind, at, turn)
    }

    /// The drawing where it was drawn.
    pub fn here(&self) -> Generator {
        self.part([0.0; 3], id_quat())
    }
}

/// `deep` in whole steps of 2 mm: its half is then a whole millimetre, and
/// what a hair thinner is stays so once both are written.
fn even(deep: f32) -> f32 {
    ((deep * 500.0).round() / 500.0).max(0.006)
}

fn slot(i: usize) -> String {
    char::from(b'A' + i as u8).to_string()
}

/// Lengths as a rule's arguments.
fn numbers(all: &[f32]) -> String {
    short(all, 3)
}

/// A turn's numbers, finer than a place's.
fn fine(turn: Fp4) -> String {
    let Fp4([x, y, z, w]) = turn;
    short(&[w, x, y, z], 4)
}

/// `all` to so many `places`, without the noughts a reader can do without: a
/// piece has thousands of them.
fn short(all: &[f32], places: usize) -> String {
    decimals(all, places, true)
}

/// The rules of one grammar, each kept once.
struct Book<C> {
    known: HashMap<String, String>,
    rules: Vec<String>,
    coats: Vec<C>,
    round: bool,
}

impl<C: Finish> Book<C> {
    fn new() -> Self {
        Self {
            known: HashMap::new(),
            rules: Vec::new(),
            coats: Vec::new(),
            round: false,
        }
    }

    fn coat(&mut self, coat: C) -> String {
        let at = self.coats.iter().position(|c| *c == coat);
        slot(at.unwrap_or_else(|| {
            self.coats.push(coat);
            self.coats.len() - 1
        }))
    }

    /// The name of the rule that says `given --> body`.
    fn rule(&mut self, given: &str, body: &str) -> String {
        let text = format!("{given} --> {body}");
        if let Some(name) = self.known.get(&text) {
            return name.clone();
        }
        let name = format!("N{}", self.known.len());
        self.rules.push(format!("{name}{text}"));
        self.known.insert(text, name.clone());
        name
    }

    /// The name of the rule that draws all of `of` round the origin.
    fn group(&mut self, of: &Wrought<C>) -> String {
        let calls: Vec<String> = of.bits.iter().map(|bit| self.call(bit)).collect();
        let list = |calls: &[String]| {
            let calls: Vec<String> = calls.iter().map(|call| format!("~1: {call}")).collect();
            let calls = calls.join(" | ");
            // The split lays them one behind the other: so thin that no
            // number of splits adds up to anything.
            format!("Size(1, 1, .0001) Split(Z) {{ {calls} }}")
        };
        if calls.len() <= LISTED {
            return self.rule("", &list(&calls));
        }
        let pages: Vec<String> = calls
            .chunks(LISTED)
            .map(|page| self.rule("", &list(page)))
            .collect();
        self.rule("", &list(&pages))
    }

    /// `does` called at a place, turned: as few numbers as say it.
    fn placed(&mut self, at: [f32; 3], turn: Fp4, does: &str) -> String {
        if turn == id_quat() {
            let rule = self.rule("(x, y, z)", &format!("Translate(x, y, z) {does}"));
            format!("{rule}({})", numbers(&at))
        } else {
            let text = format!("Translate(x, y, z) Rotate(w, p, q, r) {does}");
            let rule = self.rule("(x, y, z, w, p, q, r)", &text);
            format!("{rule}({},{})", numbers(&at), fine(turn))
        }
    }

    fn call(&mut self, bit: &Bit<C>) -> String {
        let call = self.written(bit);
        // One number that is none costs a grammar all it draws.
        let odd = call.contains(['a', 'f']);
        assert!(
            !odd || !call.contains("NaN") && !call.contains("inf"),
            "{call}"
        );
        call
    }

    fn written(&mut self, bit: &Bit<C>) -> String {
        match bit {
            Bit::Bar {
                coat,
                size: [a, b, c],
                at,
                turn,
                taper,
                round,
            } => {
                self.round |= round;
                let mesh = if *round { "Disc" } else { "Bar" };
                let coat = self.coat(*coat);
                let taper = match taper {
                    t if t.abs() < 0.004 => String::new(),
                    t => format!("Taper({}) ", numbers(&[(t * 50.0).round() / 50.0])),
                };
                let paint = format!("{taper}Mat(\"{coat}\") I(\"{mesh}\")");
                let corner = turned(*turn, [-a / 2.0, -b / 2.0, -c / 2.0]);
                let [x, y, z] = plus(*at, corner);
                let Fp4([p, q, k, w]) = *turn;
                if *turn == id_quat() {
                    let does = format!("Translate(x, y, z) Size(a, b, c) {paint}");
                    let rule = self.rule("(x, y, z, a, b, c)", &does);
                    format!("{rule}({})", numbers(&[x, y, z, *a, *b, *c]))
                } else if p.abs() + q.abs() < 1.0e-5 {
                    let does =
                        format!("Translate(x, y, z) Rotate(w, 0, 0, k) Size(a, b, c) {paint}");
                    let rule = self.rule("(x, y, z, w, k, a, b, c)", &does);
                    let turn = short(&[w, k], 4);
                    format!(
                        "{rule}({},{turn},{})",
                        numbers(&[x, y, z]),
                        numbers(&[*a, *b, *c])
                    )
                } else {
                    let does =
                        format!("Translate(x, y, z) Rotate(w, p, q, r) Size(a, b, c) {paint}");
                    let rule = self.rule("(x, y, z, w, p, q, r, a, b, c)", &does);
                    format!(
                        "{rule}({},{},{})",
                        numbers(&[x, y, z]),
                        fine(*turn),
                        numbers(&[*a, *b, *c])
                    )
                }
            }
            Bit::Sheet {
                coat,
                outline,
                at,
                turn,
            } => {
                let ends = |k: usize| {
                    let all = outline.iter().map(|p| p[k]);
                    all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
                };
                let [x, y] = [ends(0), ends(1)];
                let size = [x[1] - x[0], y[1] - y[0]];
                assert!(
                    outline.iter().flatten().all(|v| v.is_finite()),
                    "{outline:?}"
                );
                let points: Vec<String> = outline
                    .iter()
                    .map(|p| {
                        let share = [(p[0] - x[0]) / size[0], (p[1] - y[0]) / size[1]];
                        format!("({})", numbers(&share))
                    })
                    .collect();
                let coat = self.coat(*coat);
                let does = format!(
                    "Size({}, .002) Mat(\"{coat}\") Polygon({}) I(\"Sheet\")",
                    numbers(&size),
                    points.join(",")
                );
                let corner = turned(*turn, [x[0], y[0], -0.001]);
                self.placed(plus(*at, corner), *turn, &does)
            }
            Bit::Set { what, at, turn } => {
                let rule = self.group(what);
                self.placed(*at, *turn, &rule)
            }
        }
    }
}

/// The turn that lays a drawing's Y along `y` and its Z as near to `z` as a
/// right angle lets it.
pub fn faced(y: Vec3, z: Vec3) -> Fp4 {
    let y = y.normalize_or(Vec3::Y);
    let x = y.cross(z).normalize_or(y.any_orthonormal_vector());
    fp4(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))))
}

/// `q` with its scalar part not negative, and a turn of nothing told apart
/// from a very small one.
pub fn fp4(q: Quat) -> Fp4 {
    if q.is_near_identity() {
        return Fp4([0.0, 0.0, 0.0, 1.0]);
    }
    let q = q.normalize();
    Fp4(if q.w < 0.0 { -q } else { q }.to_array())
}

/// The line of the kit: from `from` along `heading` (0 is to the right, a
/// quarter turn is up) for `long` metres, turning by `bend` evenly and by
/// `curl` ever faster toward its end; the higher `late`, the later.
pub fn whip(from: P, heading: f32, long: f32, [bend, curl, late]: [f32; 3], n: usize) -> Vec<P> {
    const FINE: usize = 12;
    // Shorter steps where it curls.
    let share = |i: usize| 1.0 - (1.0 - i as f32 / n as f32).powf(1.35);
    let mut path = vec![from];
    let mut at = from;
    for i in 0..n {
        let [a, b] = [share(i), share(i + 1)];
        let step = (b - a) / FINE as f32;
        for k in 0..FINE {
            let t = a + step * (k as f32 + 0.5);
            let way = heading + bend * t + curl * t.powf(late);
            at[0] += long * step * way.cos();
            at[1] += long * step * way.sin();
        }
        path.push(at);
    }
    path
}

/// `n` points along an arc about `middle`, both ends told.
pub fn arc(middle: P, radius: f32, [from, to]: [f32; 2], n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / (n - 1) as f32;
            [middle[0] + radius * a.cos(), middle[1] + radius * a.sin()]
        })
        .collect()
}

/// `path` turned by `turn` about 0 and moved by `by`.
pub fn moved(path: &[P], turn: f32, by: P) -> Vec<P> {
    let (s, c) = turn.sin_cos();
    path.iter()
        .map(|&[x, y]| [by[0] + x * c - y * s, by[1] + x * s + y * c])
        .collect()
}

/// A lance-shaped leaf that grows from 0 along +X, `long` and at its widest
/// `wide`, its tip swept to the side `sweep`.
pub fn leaf(long: f32, wide: f32, sweep: f32) -> Vec<P> {
    let half = |t: f32| wide / 2.0 * (PI * t.powf(0.72)).sin().max(0.0);
    let bow = |t: f32| sweep * t * t;
    let upper = [0.0, 0.14, 0.32, 0.55, 0.78, 1.0].map(|t| [t * long, bow(t) + half(t)]);
    let lower = [0.78, 0.55, 0.32, 0.14].map(|t| [t * long, bow(t) - half(t)]);
    upper.into_iter().chain(lower).collect()
}
