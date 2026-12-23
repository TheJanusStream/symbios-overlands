//! What is laid on the painted town's stones (#972): bands that repeat along
//! a wall, and single ornaments.
//!
//! Both are shape grammars, for a frieze is a rhythm and a grammar says one
//! in a line, where parts of their own would fill the record. A [`Band`]
//! repeats a rule along its length; a [`Relief`] is a list of plates, bars
//! and tubes, each its own rule, turned as it likes.
//!
//! Everything faces the front (-Z) of its own frame, and nothing is solid.

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::street::statements;
use crate::catalogue::items::util::{
    aim_y, id_quat, number, numbers, plus, prim, quat_mul, quat_x, quat_y, turned,
};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind};

use super::coats::Coat;

/// A node of the grammar `rules`, a box of `size` round `at` once turned:
/// its start rule is `Lot`, on a footprint of `size`'s X and Z.
fn shaped(
    rules: String,
    coats: &[(&str, Coat)],
    round: &[&str],
    size: [f32; 3],
    at: [f32; 3],
    turn: Fp4,
) -> Generator {
    let materials: HashMap<_, _> = coats
        .iter()
        .map(|(slot, coat)| (slot.to_string(), (*coat).into()))
        .collect();
    let kind = GeneratorKind::Shape {
        grammar_source: rules,
        root_rule: "Lot".to_string(),
        footprint: Fp3([size[0], 0.0, size[2]]),
        seed: 1,
        materials,
        round_meshes: round.iter().map(|mesh| mesh.to_string()).collect(),
        // Never drawn: an empty list would say that nobody has thought
        // about what is solid here.
        solid_meshes: vec!["None".to_string()],
    };
    let corner = turned(turn, size.map(|side| -side / 2.0));
    prim(kind, plus(at, corner), turn)
}

// ---------------------------------------------------------------------------
// Bands
// ---------------------------------------------------------------------------

/// What repeats along a wall.
#[derive(Clone, Copy)]
pub(super) enum Band {
    /// A running key of the first coat, standing on the second.
    Meander(Coat, Coat),
    /// Small square blocks under a cornice.
    Dentils(Coat),
    /// The Doric frieze: grooved blocks of the first coat, and between them
    /// plates of the second with a gold rosette.
    Triglyphs(Coat, Coat),
    /// Lotus and palmette by turns, in gold and the first coat, on the
    /// second.
    Lotus(Coat, Coat),
    /// Eggs of the first coat between darts, on the second.
    Eggs(Coat, Coat),
    /// Leaf-shaped tiles along the eaves, painted.
    Antefixes,
    /// Discs of the first coat, the second in their middle.
    Rosettes(Coat, Coat),
    /// Stepped merlons.
    Merlons(Coat),
    /// Flat piers this far apart, a third of that wide.
    Piers(Coat, f32),
}

/// A plate facing the front: a disc or an oval, its foot at (x, y), `t`
/// thick from z back.
const OVAL: &str = "Oval(x, y, z, rx, ry, t) --> Translate(x - rx, y + 2 * ry, z) \
     Rotate(1, 1, 0, 0) Size(2 * rx, t, 2 * ry) I(\"Disc\")";

impl Band {
    /// Its rules under `Row`, whose scope is the whole band; the coats they
    /// name; and which of their meshes are round. `h` is its height and `d`
    /// its depth.
    fn rules(self, h: f32, d: f32) -> (String, Vec<(&'static str, Coat)>, Vec<&'static str>) {
        let on_ground = |rows: &str| {
            format!(
                "Row --> Split(Z) {{ ~0.35: Fore | ~0.65: Ground }}\nGround --> Mat(\"G\") I(\"Slab\")\n{rows}"
            )
        };
        match self {
            Band::Meander(line, ground) => (
                on_ground(&format!(
                    "Fore --> Mat(\"A\") Split(Y) {{ ~0.6: NIL | ~1: Bit | ~5: Keys | ~0.6: NIL }}\n\
                     Bit --> I(\"Bit\")\n\
                     Keys --> Repeat(X, {:.3}) {{ Key }}\n\
                     Key --> Split(X) {{ ~1: Bit | ~1: Top | ~1: Hook | ~1: Down | ~1: NIL }}\n\
                     Top --> Split(Y) {{ ~4: NIL | ~1: Bit }}\n\
                     Hook --> Split(Y) {{ ~1.6: NIL | ~1: Bit | ~1.4: NIL | ~1: Bit }}\n\
                     Down --> Split(Y) {{ ~1.6: NIL | ~3.4: Bit }}",
                    h * 0.80
                )),
                vec![("A", line), ("G", ground)],
                vec![],
            ),
            Band::Dentils(coat) => (
                format!(
                    "Row --> Mat(\"A\") Repeat(X, {:.3}) {{ Dent }}\n\
                     Dent --> Split(X) {{ ~1: NIL | ~1.5: Bit | ~1: NIL }}\n\
                     Bit --> I(\"Bit\")",
                    h * 1.5
                ),
                vec![("A", coat)],
                vec![],
            ),
            Band::Triglyphs(coat, field) => (
                on_ground(&format!(
                    "{OVAL}\n\
                     Fore --> Split(X) {{ {g:.3}: Glyph | {{ {m:.3}: Metope | {g:.3}: Glyph }}* }}\n\
                     Metope --> Mat(\"R\") Oval(scope.x / 2, {h:.3} * 0.22, 0, {h:.3} * 0.26, {h:.3} * 0.26, scope.z)\n\
                     Glyph --> Mat(\"A\") Split(Y) {{ ~1: Bars | ~0.18: Head }}\n\
                     Head --> I(\"Bit\")\n\
                     Bars --> Split(X) {{ ~2: Head | ~1: NIL | ~2: Head | ~1: NIL | ~2: Head }}",
                    g = h * 0.62,
                    m = h * 0.95,
                )),
                vec![("A", coat), ("G", field), ("R", Coat::Gold)],
                vec!["Disc"],
            ),
            Band::Lotus(leaf, ground) => (
                on_ground(&format!(
                    "{OVAL}\n\
                     Fore --> Repeat(X, {w:.3}) {{ Pair }}\n\
                     Pair --> Split(X) {{ ~1: Bloom | ~1: Palm }}\n\
                     Palm --> Split(Z) {{ ~1: Tip | ~1: Fan | ~1: NIL }}\n\
                     Tip --> Mat(\"A\") Oval(scope.x / 2, {h:.3} * 0.08, 0, {h:.3} * 0.10, {h:.3} * 0.13, scope.z * 3)\n\
                     Fan --> Mat(\"L\") Oval(scope.x / 2, {h:.3} * 0.12, 0, {h:.3} * 0.30, {h:.3} * 0.38, scope.z * 2)\n\
                     Bloom --> Split(Z) {{ ~1: Bud | ~1: Cup | ~1: NIL }}\n\
                     Bud --> Mat(\"L\") Oval(scope.x / 2, {h:.3} * 0.30, 0, {h:.3} * 0.10, {h:.3} * 0.30, scope.z * 3)\n\
                     Cup --> Mat(\"A\") Oval(scope.x / 2, {h:.3} * 0.10, 0, {h:.3} * 0.24, {h:.3} * 0.27, scope.z * 2)",
                    w = h * 1.7
                )),
                vec![("A", Coat::Gold), ("L", leaf), ("G", ground)],
                vec!["Disc"],
            ),
            Band::Eggs(egg, ground) => (
                on_ground(&format!(
                    "{OVAL}\n\
                     Fore --> Repeat(X, {:.3}) {{ Egg }}\n\
                     Egg --> Mat(\"A\") Oval(scope.x / 2, {h:.3} * 0.08, 0, {h:.3} * 0.30, {h:.3} * 0.42, scope.z)",
                    h * 0.86
                )),
                vec![("A", egg), ("G", ground)],
                vec!["Disc"],
            ),
            Band::Antefixes => (
                format!(
                    "{OVAL}\n\
                     Row --> Repeat(X, {:.3}) {{ Leaf }}\n\
                     Leaf --> Split(Z) {{ ~1: Drop | ~1: Heart | ~2: Blade }}\n\
                     Drop --> Mat(\"A\") Oval(scope.x / 2, {h:.3} * 0.20, 0, {h:.3} * 0.11, {h:.3} * 0.16, {d:.3} * 0.5)\n\
                     Heart --> Mat(\"R\") Oval(scope.x / 2, {h:.3} * 0.12, 0, {h:.3} * 0.24, {h:.3} * 0.34, {d:.3} * 0.5)\n\
                     Blade --> Mat(\"L\") Oval(scope.x / 2, 0, 0, {h:.3} * 0.36, {h:.3} * 0.5, scope.z)",
                    h * 1.18
                ),
                vec![("A", Coat::Gold), ("R", Coat::Red), ("L", Coat::Cream)],
                vec!["Disc"],
            ),
            Band::Rosettes(petal, heart) => (
                format!(
                    "{OVAL}\n\
                     Row --> Repeat(X, {:.3}) {{ Rose }}\n\
                     Rose --> Split(Z) {{ ~0.3: Heart | ~0.7: Petal }}\n\
                     Heart --> Mat(\"R\") Oval(scope.x / 2, {h:.3} * 0.32, 0, {h:.3} * 0.18, {h:.3} * 0.18, {d:.3} * 0.7)\n\
                     Petal --> Mat(\"A\") Oval(scope.x / 2, 0, 0, {h:.3} * 0.5, {h:.3} * 0.5, scope.z)",
                    h * 1.7
                ),
                vec![("A", petal), ("R", heart)],
                vec!["Disc"],
            ),
            Band::Merlons(coat) => (
                format!(
                    "Row --> Mat(\"A\") Repeat(X, {:.3}) {{ Merlon }}\n\
                     Merlon --> Split(X) {{ ~0.35: NIL | ~3: Steps | ~0.35: NIL }}\n\
                     Steps --> Split(Y) {{ ~1: Step(1) | ~1: Step(0.66) | ~1: Step(0.33) }}\n\
                     Step(k) --> Size(scope.x * k, scope.y, scope.z) Center(X) I(\"Bit\")",
                    h * 1.35
                ),
                vec![("A", coat)],
                vec![],
            ),
            Band::Piers(coat, apart) => (
                format!(
                    "Row --> Mat(\"A\") Repeat(X, {apart:.3}) {{ Bay }}\n\
                     Bay --> Split(X) {{ ~1: NIL | ~1: Bit | ~1: NIL }}\n\
                     Bit --> I(\"Bit\")"
                ),
                vec![("A", coat)],
                vec![],
            ),
        }
    }

    /// A run of it: `size` its length, height and depth, `at` its middle,
    /// facing the front once turned back by `turn`.
    pub fn run(self, size: [f32; 3], at: [f32; 3], turn: Fp4) -> Generator {
        let [_, h, d] = size;
        let (rows, coats, round) = self.rules(h, d);
        let rules = format!("Lot --> Size({}) Row\n{rows}", numbers(&size));
        shaped(
            statements(&rules).join("\n"),
            &coats,
            &round,
            size,
            at,
            turn,
        )
    }

    /// Four runs round a box of `plan` (X and Z) whose middle is `at`, each
    /// `out` from its faces to the middle of the band, as one part. The runs
    /// of the front and the back go round the corners, the others end at
    /// them.
    pub fn round_box(self, plan: [f32; 2], [h, d]: [f32; 2], out: f32, at: [f32; 3]) -> Generator {
        let runs: Vec<Run> = (0..4).map(|side| Run::beside(plan, d, out, side)).collect();
        self.runs(&runs, [h, d], at)
    }

    /// Runs of it round `at`, each where its own [`Run`] says, as one part.
    pub fn runs(self, runs: &[Run], [h, d]: [f32; 2], at: [f32; 3]) -> Generator {
        let (rows, coats, round) = self.rules(h, d);
        let calls: Vec<String> = runs
            .iter()
            .map(|run| {
                let (sin, cos) = (run.turn / 2.0).sin_cos();
                let [x, y, z] = run.at;
                format!("1:Run({})", numbers(&[x, y, z, cos, sin, run.long]))
            })
            .collect();
        let rules = format!(
            "Lot --> Size({}, 1, 1) Split(X) {{{}}}\n\
             Run(x, y, z, c, s, l) --> Translate(x - split.i, y, z) Rotate(c, 0, s, 0) \
             Translate(-l / 2, {}, {}) Size(l, {h:.3}, {d:.3}) Row\n{rows}",
            runs.len(),
            calls.join("|"),
            number(-h / 2.0),
            number(-d / 2.0),
        );
        let turn = id_quat();
        let rules = statements(&rules).join("\n");
        shaped(rules, &coats, &round, [1.0, 0.0, 1.0], at, turn).shifted(turn)
    }
}

/// One of several runs of a [`Band`]: its middle, its turn about Y, and its
/// length.
#[derive(Clone, Copy)]
pub(super) struct Run {
    pub at: [f32; 3],
    pub turn: f32,
    pub long: f32,
}

impl Run {
    /// The run along side `side` of a box of `plan` round the origin, a
    /// quarter turn from one side to the next, the front first.
    pub fn beside([w, l]: [f32; 2], d: f32, out: f32, side: usize) -> Self {
        let (long, off) = if side.is_multiple_of(2) {
            (w + 2.0 * out + d, l)
        } else {
            (l + 2.0 * out - d, w)
        };
        let turn = side as f32 * FRAC_PI_2;
        Self {
            at: turned(quat_y(turn), [0.0, 0.0, -off / 2.0 - out]),
            turn,
            long,
        }
    }
}

/// The covers of a tiled slope: rows of round tiles from the eave up over
/// the joints of the flat ones, each course's butt over the one below.
/// `size` is the slope's width, how thick the covers stand, and its length;
/// `eave` the middle of its lower edge, `turn` turns the slope, which rises
/// toward +Z from the front.
pub(super) fn cover_tiles(
    [w, tall, long]: [f32; 3],
    pitch: f32,
    courses: usize,
    eave: [f32; 3],
    turn: Fp4,
) -> Generator {
    let rules = format!(
        "Lot --> Size({w:.3}, {tall:.4}, {long:.3}) Mat(\"A\") Repeat(X, {pitch:.3}) {{ Row }}\n\
         Row --> Repeat(Z, {:.4}) {{ Joint }}\n\
         Joint --> Cover(scope.z, scope.x / 2)\n\
         Cover(l, x) --> Translate(x - {tall:.4}, {tall:.4}, -0.02) Rotate(1, 1, 0, 0) \
         Size({:.4}, l + 0.04, {:.4}) Taper(0.24) I(\"Tube\")",
        long / courses as f32,
        2.0 * tall,
        2.0 * tall,
    );
    let middle = turned(turn, [0.0, tall / 2.0, long / 2.0]);
    shaped(
        rules,
        &[("A", Coat::Tile)],
        &["Tube"],
        [w, tall, long],
        plus(eave, middle),
        turn,
    )
}

// ---------------------------------------------------------------------------
// Single ornaments
// ---------------------------------------------------------------------------

/// What an ornament is put together from. Each is one short rule, called
/// with its middle, its turn as far as it has one, and its size: a record
/// holds thousands of them.
#[derive(Clone, Copy, PartialEq)]
enum Bit {
    Bar,
    LeaningBar,
    Oval,
    LeaningOval,
    Tube,
    Leaf,
    Blade,
}

impl Bit {
    const ALL: [Self; 7] = [
        Self::Bar,
        Self::LeaningBar,
        Self::Oval,
        Self::LeaningOval,
        Self::Tube,
        Self::Leaf,
        Self::Blade,
    ];

    /// The figure its rule is called by after the letter of its coat, the
    /// rule's arguments, and what it does with them. Each stands in its own
    /// slice of a split and steps back over the slices before it.
    fn rule(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Bar => (
                "1",
                "x,y,z,a,b,c",
                "Translate(x-split.i-a/2,y-b/2,z-c/2) Size(a,b,c) I(\"Bar\")",
            ),
            Self::LeaningBar => (
                "2",
                "x,y,z,w,r,a,b,c",
                "Translate(x-split.i,y,z) Rotate(w,0,0,r) Translate(-a/2,-b/2,-c/2) Size(a,b,c) I(\"Bar\")",
            ),
            Self::Oval => (
                "3",
                "x,y,z,a,b,c",
                "Translate(x-split.i-a/2,y+c/2,z-b/2) Rotate(1,1,0,0) Size(a,b,c) I(\"Disc\")",
            ),
            Self::LeaningOval => (
                "4",
                "x,y,z,w,r,a,b,c",
                "Translate(x-split.i,y,z) Rotate(w,w,r,r) Translate(-a/2,-b/2,-c/2) Size(a,b,c) I(\"Disc\")",
            ),
            Self::Tube => (
                "5",
                "x,y,z,w,p,r,a,b,k",
                "Translate(x-split.i,y,z) Rotate(w,p,0,r) Translate(-a/2,-b/2,-a/2) Size(a,b,a) Taper(k) I(\"Disc\")",
            ),
            Self::Leaf => (
                "6",
                "x,y,z,w,p,q,r,a,b,c",
                "Translate(x-split.i,y,z) Rotate(w,p,q,r) Translate(-a/2,-b/2,-c/2) Size(a,b,c) I(\"Disc\")",
            ),
            Self::Blade => (
                "7",
                "x,y,z,w,p,q,r,a,b,c",
                "Translate(x-split.i,y,z) Rotate(w,p,q,r) Translate(-a/2,-b/2,-c/2) Size(a,b,c) I(\"Bar\")",
            ),
        }
    }
}

/// An ornament put together from plates, bars and tubes, drawn round the
/// origin and set down by [`at`](Relief::at).
pub(super) struct Relief {
    /// Each bit's kind, the slot of its coat and its rule's arguments.
    bits: Vec<(Bit, usize, String)>,
    coats: Vec<Coat>,
    scale: f32,
    /// -1 where left and right change places.
    hand: f32,
}

/// The slots a relief may name; more coats than these are never on one.
const SLOTS: [&str; 10] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];

impl Relief {
    /// An ornament that will stand `scale` times as large as it is drawn.
    pub fn new(scale: f32) -> Self {
        Self::mirrored(scale, 1.0)
    }

    /// The same, its left and right changed over for a `hand` of -1. Only
    /// ovals, bars and tubes know how; a leaf's turn stays as it is given.
    pub fn mirrored(scale: f32, hand: f32) -> Self {
        Self {
            bits: Vec::new(),
            coats: Vec::new(),
            scale,
            hand,
        }
    }

    fn handed(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        [x * self.hand, y, z]
    }

    /// A bit round `at`, turned by the numbers of `turn` its rule reads, and
    /// its size.
    fn bit(mut self, bit: Bit, coat: Coat, at: [f32; 3], turn: &[f32], size: &[f32]) -> Self {
        let slot = self.coats.iter().position(|c| *c == coat);
        let slot = slot.unwrap_or_else(|| {
            self.coats.push(coat);
            self.coats.len() - 1
        });
        let scaled = |v: &f32| v * self.scale;
        let mut all: Vec<f32> = at.iter().map(scaled).collect();
        all.extend(turn);
        all.extend(size.iter().map(scaled));
        self.bits.push((bit, slot, numbers(&all)));
        self
    }

    /// An oval plate facing the front, `half` its half width and height,
    /// leaned by `lean` toward +X.
    pub fn oval(self, coat: Coat, at: [f32; 3], [rx, ry]: [f32; 2], thick: f32, lean: f32) -> Self {
        let at = self.handed(at);
        let size = [2.0 * rx, thick, 2.0 * ry];
        if lean == 0.0 || rx == ry {
            return self.bit(Bit::Oval, coat, at, &[], &size);
        }
        let (sin, cos) = (-lean * self.hand / 2.0).sin_cos();
        self.bit(Bit::LeaningOval, coat, at, &[cos, sin], &size)
    }

    /// A box, leaned by `lean` toward +X.
    pub fn bar(self, coat: Coat, at: [f32; 3], size: [f32; 3], lean: f32) -> Self {
        let at = self.handed(at);
        if lean == 0.0 {
            return self.bit(Bit::Bar, coat, at, &[], &size);
        }
        let (sin, cos) = (-lean * self.hand / 2.0).sin_cos();
        self.bit(Bit::LeaningBar, coat, at, &[cos, sin], &size)
    }

    /// A round bar from `a` to `b`, `ra` and `rb` thick.
    pub fn tube(self, coat: Coat, a: [f32; 3], b: [f32; 3], [ra, rb]: [f32; 2]) -> Self {
        let [a, b] = [a, b].map(|end| self.handed(end));
        let run = [0, 1, 2].map(|i| b[i] - a[i]);
        let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
        let middle = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        // A frustum narrows upward, so the thicker end is its foot.
        let (thick, thin, up) = if ra >= rb {
            (ra, rb, run)
        } else {
            (rb, ra, run.map(|v| -v))
        };
        let Fp4([x, _, z, w]) = aim_y(up.map(|v| v / long));
        let mut tube = self.bit(Bit::Tube, coat, middle, &[w, x, z], &[2.0 * thick, long]);
        if let Some((_, _, all)) = tube.bits.last_mut() {
            all.push(',');
            all.push_str(&number(1.0 - thin / thick));
        }
        tube
    }

    /// A leaf-shaped oval turned any way: `half` its half width, thickness
    /// and length, the length along the turned Y.
    pub fn leaf(self, coat: Coat, at: [f32; 3], [rx, t, ry]: [f32; 3], turn: Fp4) -> Self {
        let Fp4([x, y, z, w]) = quat_mul(turn, quat_x(FRAC_PI_2));
        let size = [2.0 * rx, 2.0 * t, 2.0 * ry];
        self.bit(Bit::Leaf, coat, at, &[w, x, y, z], &size)
    }

    /// A narrow flat leaf, a box of `size`, its length along the turned Y
    /// and its flat side to the turned Z.
    pub fn blade(self, coat: Coat, at: [f32; 3], size: [f32; 3], turn: Fp4) -> Self {
        let Fp4([x, y, z, w]) = turn;
        self.bit(Bit::Blade, coat, at, &[w, x, y, z], &size)
    }

    /// The ornament's rules, `Bits` its start rule.
    fn rules(&self) -> String {
        // Bits that differ only in their place call one rule that knows the
        // rest, where three or more share it.
        let mut cuts: Vec<(String, usize)> = Vec::new();
        let split: Vec<(&str, String)> = self
            .bits
            .iter()
            .map(|(bit, slot, all)| {
                let third = all.match_indices(',').nth(2).map_or(all.len(), |(i, _)| i);
                let (place, rest) = all.split_at(third);
                (
                    place,
                    format!("{}{}(x,y,z{rest})", SLOTS[*slot], bit.rule().0),
                )
            })
            .collect();
        for (_, cut) in &split {
            match cuts.iter_mut().find(|(known, _)| known == cut) {
                Some((_, times)) => *times += 1,
                None => cuts.push((cut.clone(), 1)),
            }
        }
        cuts.retain(|(cut, times)| *times > 2 && cut.len() > 20);
        let calls: Vec<String> = split
            .iter()
            .map(
                |(place, cut)| match cuts.iter().position(|(known, _)| known == cut) {
                    Some(i) => format!("1:Cut{i}({place})"),
                    None => format!("1:{}", cut.replacen("x,y,z", place, 1)),
                },
            )
            .collect();
        let mut rules = format!(
            "Bits --> Size({}, 1, 1) Split(X) {{{}}}",
            self.bits.len(),
            calls.join("|")
        );
        for (i, (cut, _)) in cuts.iter().enumerate() {
            rules.push_str(&format!("\nCut{i}(x,y,z) --> {cut}"));
        }
        for bit in Bit::ALL {
            let (name, given, does) = bit.rule();
            let of_it = |slot: usize| self.bits.iter().any(|(b, s, _)| *b == bit && *s == slot);
            for slot in (0..self.coats.len()).filter(|slot| of_it(*slot)) {
                let slot = SLOTS[slot];
                rules.push_str(&format!(
                    "\n{slot}{name}({given}) --> Mat(\"{slot}\") Bit{name}({given})"
                ));
            }
            if self.bits.iter().any(|(b, _, _)| *b == bit) {
                rules.push_str(&format!("\nBit{name}({given}) --> {does}"));
            }
        }
        rules
    }

    fn slots(&self) -> Vec<(&'static str, Coat)> {
        SLOTS.into_iter().zip(self.coats.iter().copied()).collect()
    }

    /// The ornament set down at `at`, turned by `turn`.
    pub fn at(&self, at: [f32; 3], turn: Fp4) -> Generator {
        self.each(&[at], turn)
    }

    /// The same ornament at every one of `spots`, each turned by `turn`, as
    /// one part.
    pub fn each(&self, spots: &[[f32; 3]], turn: Fp4) -> Generator {
        // Spots are given in the item's frame and laid out in the node's.
        let back = Fp4([-turn.0[0], -turn.0[1], -turn.0[2], turn.0[3]]);
        let home = spots[0];
        let lot = if spots.len() == 1 {
            "Lot --> Bits\n".to_string()
        } else {
            let calls: Vec<String> = spots
                .iter()
                .map(|spot| {
                    let by = turned(back, [0, 1, 2].map(|k| spot[k] - home[k]));
                    format!("1:Spot({})", numbers(&by))
                })
                .collect();
            format!(
                "Lot --> Size({}, 1, 1) Split(X) {{{}}}\nSpot(x,y,z) --> Translate(x-split.i,y,z) Bits\n",
                spots.len(),
                calls.join("|")
            )
        };
        let rules = lot + &self.rules();
        shaped(rules, &self.slots(), &["Disc"], [1.0, 0.0, 1.0], home, turn).shifted(turn)
    }
}

/// A relief is drawn round its own origin, not from its box's corner.
trait Shifted {
    fn shifted(self, turn: Fp4) -> Self;
}

impl Shifted for Generator {
    fn shifted(mut self, turn: Fp4) -> Self {
        let back = turned(turn, [0.5, 0.0, 0.5]);
        self.transform.translation = Fp3(plus(self.transform.translation.0, back));
        self
    }
}
