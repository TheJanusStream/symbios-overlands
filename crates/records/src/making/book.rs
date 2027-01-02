//! Many ornaments in few parts (#972). A rich piece wears dozens of friezes,
//! shields, timbers and tufts, and each part of its own costs a record its
//! wrapper, its coats and its rules once more. [`bind`] writes them into one
//! or two books of rules instead: rules that say the same are kept once, and
//! each ornament is one call with its place.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::ops::Range;

use crate::pds::{
    Fp3, Fp4, Generator, GeneratorKind, PrimCommon, SovereignAudioConfig,
    SovereignMaterialSettings, SovereignTextureConfig, TransformData,
};

use super::meant::{NOTHING, does};
use super::tight::{Known, LIST};
use crate::making::placing::{aim_y, id_quat, prim, quat_mul};
use crate::making::placing::{plus, turned};

/// The most bytes of rules in one book; the sanitiser cuts a grammar off a
/// little later.
const FULL: usize = 14_500;
/// The same for books that are [`tightened`](mod@crate::making::tight), which takes a
/// third to a half off them: the first that leaves none over `LONGEST` is it,
/// or else `FULL`.
const ROOMY: [usize; 5] = [30_000, 27_000, 24_000, 21_000, 18_000];
/// The longest a tightened grammar gets.
const LONGEST: usize = 16_200;
/// The most calls in one list of a book, under the parser's own limit.
const LISTED: usize = 240;

/// The words of a rule: a name, a quoted text, or a sign.
pub(super) fn words(rule: &str) -> impl Iterator<Item = &str> {
    let mut rest = rule;
    std::iter::from_fn(move || {
        let name = |c: char| c.is_alphanumeric() || c == '_';
        let long = match rest.chars().next()? {
            '"' => rest[1..].find('"').map_or(rest.len(), |end| end + 2),
            c if name(c) && !c.is_numeric() => {
                let plain = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
                let long = rest.bytes().take_while(plain).count();
                let more = &rest[long..];
                long + more.find(|c| !name(c)).unwrap_or(more.len())
            }
            c => c.len_utf8(),
        };
        let (word, tail) = rest.split_at(long);
        rest = tail;
        Some(word)
    })
}

/// Whether a word outside of any bracket, with `rest` after it, stands where
/// a rule is called: last of all, or last in its place in a list, but for
/// what it is given. A size or a face in a list has a colon after it.
fn is_last(rest: &str) -> bool {
    let (mut deep, mut at) = (0, 0);
    for word in words(rest) {
        match word {
            " " => {}
            "(" => deep += 1,
            ")" if deep > 0 => {
                deep -= 1;
                if deep == 0 {
                    at += 1;
                    break;
                }
            }
            _ if deep == 0 => break,
            _ => {}
        }
        at += word.len();
    }
    matches!(
        rest[at..].trim_start().as_bytes().first(),
        None | Some(b'|' | b'}')
    )
}

/// One word of a drawing's rule, as a book writes it.
enum Word<'a> {
    Said(String),
    /// A coat, by the name the book has for it.
    Coat(Option<&'a SovereignMaterialSettings>),
    /// Another rule of the drawing.
    Rule(usize),
}

/// A drawing's rules, read once and written into every book it is tried in.
/// A rule may have the name of an argument, or of a word of the language:
/// where it stands says which is meant, and not what it is called.
struct Drawing<'a> {
    /// The arguments and the body of each.
    rules: Vec<(&'a str, Vec<Word<'a>>)>,
    root: usize,
    round: &'a [String],
}

impl<'a> Drawing<'a> {
    fn read(
        source: &'a str,
        root: &str,
        coats: &'a HashMap<String, SovereignMaterialSettings>,
        round: &'a [String],
    ) -> Self {
        // Of two rules of a name the later one is it.
        let mut names: Known<&str, usize> = Known::default();
        let mut read: Vec<(&str, &str)> = Vec::new();
        for (head, body) in source.lines().filter_map(|line| line.split_once("-->")) {
            let head = head.trim();
            let (name, given) = head.split_at(head.find('(').unwrap_or(head.len()));
            names.insert(name, read.len());
            read.push((given, body.trim()));
        }
        // How long the names are that start with each letter: most words are
        // none of them.
        let mut long = [0_u64; 128];
        let kind = |word: &str| (word.as_bytes()[0] as usize & 127, 1 << (word.len() & 63));
        for name in names.keys().filter(|name| !name.is_empty()) {
            let (first, bit) = kind(name);
            long[first] |= bit;
        }
        let name = |word: &str| {
            let (first, bit) = kind(word);
            let may = long[first] & bit != 0;
            may.then(|| names.get(word).copied()).flatten()
        };
        let told = |(given, body): (&'a str, &'a str)| {
            let mut all = Vec::new();
            let mut text = String::new();
            // What is not in `text` yet, up to the word that is read.
            let (mut from, mut at) = (0, 0);
            let shut = |text: &mut String, all: &mut Vec<Word<'a>>| {
                if !text.is_empty() {
                    all.push(Word::Said(std::mem::take(text)));
                }
            };
            let mut before = "";
            // How many brackets are open, and how many lists.
            let (mut deep, mut listed) = (0, 0);
            for word in words(body) {
                let next = at + word.len();
                match word {
                    "(" => deep += 1,
                    ")" => deep -= 1,
                    "{" => listed += 1,
                    "}" => listed -= 1,
                    _ => {}
                }
                if word == " " {
                    // None next to a list's signs, and one of two.
                    let last = body.as_bytes()[from..at].last();
                    let last = last.or(text.as_bytes().last());
                    let after = body[next..].trim_start_matches(' ').as_bytes().first();
                    if matches!(last, Some(b' ' | b'|' | b'{' | b',' | b':'))
                        || matches!(after, Some(b'|' | b'}' | b'{'))
                    {
                        text.push_str(&body[from..at]);
                        from = next;
                    }
                } else if word.starts_with('"') && before == "Mat" {
                    text.push_str(&body[from..at]);
                    text.push('"');
                    shut(&mut text, &mut all);
                    all.push(Word::Coat(coats.get(word.trim_matches('"'))));
                    text.push('"');
                    from = next;
                } else if deep == 0
                    && let Some(rule) = name(word)
                    // In a list a rule is called, whatever it is named.
                    && (listed > 0 || !does(word))
                    && word != NOTHING
                    && is_last(&body[next..])
                {
                    text.push_str(&body[from..at]);
                    shut(&mut text, &mut all);
                    all.push(Word::Rule(rule));
                    from = next;
                }
                if word != "(" {
                    before = word;
                }
                at = next;
            }
            text.push_str(&body[from..]);
            shut(&mut text, &mut all);
            (given, all)
        };
        Self {
            root: names[root],
            rules: read.into_iter().map(told).collect(),
            round,
        }
    }
}

/// What is solid in a book of walls ([`bind_walls`]). It hangs at its lowest
/// part's middle, which may lie in the ground.
pub const BOUND_WALLS: [&str; 2] = ["Post", "Wall"];

#[derive(Default)]
struct Book {
    /// Each rule's text after its name, and the name.
    names: Known<String, String>,
    rules: String,
    /// Where the text of each rule starts in `rules`.
    starts: Vec<usize>,
    calls: Vec<String>,
    /// How long the calls are, with a sign after each.
    said: usize,
    coats: Vec<SovereignMaterialSettings>,
    round: Vec<String>,
    /// Whether it holds walls as well.
    firm: bool,
    /// Whether [`tight`](mod@crate::making::tight) goes over it: its pages lie on each
    /// other as a smith's lists do, and no place counts its own number off.
    thin: bool,
}

impl Book {
    fn slot(&mut self, coat: &SovereignMaterialSettings) -> char {
        let at = self.coats.iter().position(|c| c == coat);
        let at = at.unwrap_or_else(|| {
            self.coats.push(coat.clone());
            self.coats.len() - 1
        });
        char::from(b'A' + at as u8)
    }

    fn is_round(&mut self, mesh: &str) {
        if !self.round.iter().any(|known| known == mesh) {
            self.round.push(mesh.to_string());
        }
    }

    /// The name of the rule that says `given --> body`, written down if it
    /// is new.
    fn name(&mut self, given: &str, body: &str) -> String {
        let text = format!("{given}-->{body}");
        if let Some(name) = self.names.get(&text) {
            return name.clone();
        }
        let name = format!("R{}", self.names.len());
        self.rules.push('\n');
        self.rules.push_str(&name);
        self.starts.push(self.rules.len());
        self.rules.push_str(&text);
        self.names.insert(text, name.clone());
        name
    }

    /// The name of the rule that does it in this coat.
    fn painted(&mut self, given: &str, coat: &str, does: &str) -> String {
        let shape = self.name(given, does);
        self.name(given, &format!("{coat} {shape}{given}"))
    }

    /// The rule `at` of a drawing, and every rule it calls, in the book.
    fn copied(&mut self, from: &Drawing, at: usize, done: &mut [Option<String>]) -> String {
        if let Some(done) = &done[at] {
            return done.clone();
        }
        let (given, body) = &from.rules[at];
        let mut text = String::new();
        for word in body {
            match word {
                Word::Said(said) => text.push_str(said),
                Word::Coat(coat) => text.push(self.slot(coat.expect("a coat for its name"))),
                Word::Rule(rule) => text.push_str(&self.copied(from, *rule, done)),
            }
        }
        // A rule that only names another one is that one.
        let alone = given.is_empty() && text.starts_with('R');
        let plain = alone && text[1..].chars().all(|c| c.is_ascii_digit());
        let name_now = if plain { text } else { self.name(given, &text) };
        done[at] = Some(name_now.clone());
        name_now
    }

    /// What a rule of a page starts with, and how a call of it is written.
    fn step(&self) -> [&'static str; 2] {
        if self.thin {
            ["Translate(x,y,z)", "~1:"]
        } else {
            ["Translate(x-split.i,y,z)", "1:"]
        }
    }

    fn write(&mut self, bit: &Ornament) {
        let by = match &bit.what {
            What::Drawing(from) => {
                let mut done = vec![None; from.rules.len()];
                let rule = self.copied(from, from.root, &mut done);
                for mesh in from.round {
                    self.is_round(mesh);
                }
                self.placed(bit, &rule)
            }
            What::Plain(plain) => self.drawn(bit, plain),
        };
        let [_, one] = self.step();
        let call = format!("{one}{by}({})", bit.given);
        self.said += call.len() + 1;
        self.calls.push(call);
    }

    /// The name of the rule that does `rule` where it is told to.
    fn placed(&mut self, bit: &Ornament, rule: &str) -> String {
        let [step, _] = self.step();
        if bit.turned {
            let does = format!("{step} Rotate(w,p,q,r) {rule}");
            self.name("(x,y,z,w,p,q,r)", &does)
        } else {
            self.name("(x,y,z)", &format!("{step} {rule}"))
        }
    }

    /// The name of the rule that draws a box or a rod.
    fn drawn(&mut self, bit: &Ornament, plain: &Plain) -> String {
        let slot = self.slot(plain.coat);
        let (more, mesh) = match plain.rod {
            None if plain.firm => ("", "I(\"Wall\")"),
            None => ("", "I(\"Bar\")"),
            Some(_) if plain.firm => (",k", "Taper(k) I(\"Post\")"),
            Some(_) => (",k", "Taper(k) I(\"Disc\")"),
        };
        self.firm |= plain.firm;
        if plain.rod.is_some() {
            let round = if plain.firm { "Post" } else { "Disc" };
            self.is_round(round);
        }
        let [step, _] = self.step();
        let (turn, turns) = if bit.turned {
            (" Rotate(w,p,q,r)", "w,p,q,r,")
        } else {
            ("", "")
        };
        let coat = format!("Mat(\"{slot}\")");
        let does = format!("{step}{turn} Translate(-a/2,-b/2,-c/2) Size(a,b,c) {mesh}");
        self.painted(&format!("(x,y,z,{turns}a,b,c{more})"), &coat, &does)
    }

    /// Writes `bit` down if the book is no longer than `full` with it.
    /// What it shares with the book costs nothing there, so only writing it
    /// says whether it fits.
    fn takes(&mut self, bit: &Ornament, full: usize) -> bool {
        let was = [self.starts.len(), self.coats.len(), self.round.len()];
        let firm = self.firm;
        self.write(bit);
        if self.long() <= full && self.coats.len() <= 26 {
            return true;
        }
        let [rules, coats, round] = was;
        for at in (rules..self.starts.len()).rev() {
            let text = &self.rules[self.starts[at]..];
            self.names.remove(text);
            // The name before it and the line's end.
            let name = format!("\nR{at}").len();
            self.rules.truncate(self.starts[at] - name);
        }
        self.starts.truncate(rules);
        self.coats.truncate(coats);
        self.round.truncate(round);
        self.firm = firm;
        let call = self.calls.pop().unwrap_or_default();
        self.said -= call.len() + 1;
        false
    }

    /// How long the book is, with room for one ornament's call.
    fn long(&self) -> usize {
        self.rules.len() + self.said + 200
    }

    /// The book as one part at `home`, which takes up `room` over it.
    fn closed(mut self, home: [f32; 3], room: [f32; 3]) -> Generator {
        let mut lists = String::new();
        self.round.sort();
        let mut names = Vec::new();
        for (i, calls) in self.calls.chunks(LISTED).enumerate() {
            let calls = [calls.len().to_string(), calls.join("|")];
            if self.thin {
                lists.push_str(&format!("\nPage{i}-->{LIST}{{{}}}", calls[1]));
                names.push(format!("~1:Page{i}"));
            } else {
                let does = format!("Size({},1,1) Split(X) {{{}}}", calls[0], calls[1]);
                lists.push_str(&format!("\nPage{i}(n)-->Translate(-n,0,0) {does}"));
                names.push(format!("1:Page{i}({i})"));
            }
        }
        let all = names.join("|");
        let lot = if self.thin {
            format!("Lot-->{LIST}{{{all}}}")
        } else {
            format!("Lot-->Size({},1,1) Split(X) {{{all}}}", names.len())
        };
        let slot = |i: usize| char::from(b'A' + i as u8).to_string();
        let kind = GeneratorKind::Shape {
            grammar_source: lot + &lists + &self.rules,
            root_rule: "Lot".to_string(),
            footprint: Fp3(room),
            seed: 1,
            materials: self
                .coats
                .into_iter()
                .enumerate()
                .map(|(i, coat)| (slot(i), coat))
                .collect(),
            round_meshes: self.round,
            // A mesh nobody draws where nothing is solid: an empty list
            // would say that nobody has thought about it.
            solid_meshes: if self.firm {
                BOUND_WALLS.map(String::from).to_vec()
            } else {
                vec!["None".to_string()]
            },
        };
        prim(kind, home, id_quat())
    }
}

/// Writes `v` with `places` places, less the noughts at its end, and less
/// the one before the point where a grammar does without (`bare`).
pub(crate) fn decimal(out: &mut String, v: f64, places: usize, bare: bool) {
    // Nearly every number is so far from the middle between two that it
    // needs no exact arithmetic to round it.
    let by = [1.0, 10.0, 100.0, 1000.0, 10_000.0, 100_000.0][places];
    let all = v.abs() * by;
    let near = all.round();
    if all < 1.0e9 && (all - near).abs() < 0.499_999 {
        let (near, by) = (near as u64, by as u64);
        if v < 0.0 && near > 0 {
            out.push('-');
        }
        let (whole, mut part) = (near / by, near % by);
        let mut digits = [0; 20];
        let mut written = |out: &mut String, mut v: u64, long: usize| {
            let mut at = digits.len();
            while v > 0 || digits.len() - at < long {
                at -= 1;
                digits[at] = b'0' + (v % 10) as u8;
                v /= 10;
            }
            out.extend(digits[at..].iter().map(|digit| char::from(*digit)));
        };
        if whole > 0 || part == 0 || !bare {
            written(out, whole, 1);
        }
        if part > 0 {
            let mut places = places;
            while part % 10 == 0 {
                part /= 10;
                places -= 1;
            }
            out.push('.');
            written(out, part, places);
        }
        return;
    }
    let text = format!("{v:.places$}");
    let text = match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.'),
        false => &text,
    };
    match text.split_once("0.") {
        Some((sign @ ("" | "-"), rest)) if bare => {
            out.push_str(sign);
            out.push('.');
            out.push_str(rest);
        }
        _ => out.push_str(if text == "-0" { "0" } else { text }),
    }
}

/// `all` with commas between them, as [`decimal`] writes each.
pub fn decimals(all: &[f32], places: usize, bare: bool) -> String {
    let mut out = String::with_capacity(8 * all.len());
    for (nth, v) in all.iter().enumerate() {
        if nth > 0 {
            out.push(',');
        }
        decimal(&mut out, f64::from(*v), places, bare);
    }
    out
}

/// A number as short as three places write it: a grammar has 16 KiB.
pub fn number(v: f32) -> String {
    numbers(&[v])
}

/// `all` as a rule's arguments.
pub fn numbers(all: &[f32]) -> String {
    decimals(all, 3, false)
}

/// A turn's numbers, finer than a place's: a long frieze shows a coarse one.
fn turns(all: &[f32]) -> String {
    decimals(all, 5, false)
}

/// Whether a part is only a shape at a place: nothing hangs on it, and
/// nothing moves, sounds or shines.
fn still(part: &Generator) -> bool {
    let Generator {
        kind: _,
        transform: _,
        children,
        audio,
        sound,
        spin,
        slide,
        swell,
        light,
    } = part;
    let hung = !children.is_empty() || light.is_some() || spin.is_some();
    let moved = slide.is_some() || swell.is_some();
    let heard = *audio != SovereignAudioConfig::None || sound.is_some();
    !(hung || moved || heard)
}

/// A part a grammar can draw as well: a box, a cylinder or a straight rod.
struct Plain<'a> {
    /// Whether it stands in a visitor's way.
    firm: bool,
    coat: &'a SovereignMaterialSettings,
    /// Its middle and its turn within its own frame.
    middle: [f32; 3],
    turn: Fp4,
    size: [f32; 3],
    /// How much narrower a rod gets along its length; `None` is a box.
    rod: Option<f32>,
}

impl<'a> Plain<'a> {
    fn of(kind: &'a GeneratorKind, scale: [f32; 3]) -> Option<Self> {
        let by = scale[0];
        let (common, middle, turn, size, rod) = match kind {
            GeneratorKind::Cuboid { size, common } => (common, [0.0; 3], id_quat(), size.0, None),
            GeneratorKind::Spine { points, common, .. } if points.len() == 2 => {
                let [a, b] = [&points[0], &points[1]];
                // A frustum narrows upward, so the thicker end is its foot.
                let (a, b) = if a.radius.0 >= b.radius.0 {
                    (a, b)
                } else {
                    (b, a)
                };
                let run = [0, 1, 2].map(|i| b.position.0[i] - a.position.0[i]);
                let long = run.iter().map(|v| v * v).sum::<f32>().sqrt();
                let middle = [0, 1, 2].map(|i| (a.position.0[i] + b.position.0[i]) / 2.0);
                let wide = 2.0 * a.radius.0;
                let turn = aim_y(run.map(|v| v / long));
                let narrower = 1.0 - b.radius.0 / a.radius.0;
                (common, middle, turn, [wide, long, wide], Some(narrower))
            }
            GeneratorKind::Cylinder {
                radius,
                height,
                common,
                ..
            } => {
                let wide = 2.0 * radius.0;
                let size = [wide, height.0, wide];
                (common, [0.0; 3], id_quat(), size, Some(0.0))
            }
            _ => return None,
        };
        let coat = &common.material;
        // A grammar's solid is a box: too much of one round a slanting rod.
        let straight = !matches!(kind, GeneratorKind::Spine { .. });
        let firm = common.solid && straight;
        let bare = PrimCommon {
            solid: firm,
            ..PrimCommon::with_material(coat.clone())
        };
        let plain = *common == bare
            && (firm || coat.texture == SovereignTextureConfig::None)
            && coat.emission_strength.0 == 0.0;
        (plain && scale == [by; 3]).then_some(Self {
            firm,
            coat,
            middle: middle.map(|v| v * by),
            turn,
            size: size.map(|v| v * by),
            rod,
        })
    }
}

/// The middle of `part` if it is an ornament: a grammar without anything
/// solid, or a plain box or straight rod nobody walks into.
///
/// With `walls`, a solid box is one too.
fn ornament(part: &Generator, walls: bool) -> Option<[f32; 3]> {
    let TransformData {
        translation,
        rotation,
        scale,
    } = &part.transform;
    if !still(part) {
        return None;
    }
    match &part.kind {
        GeneratorKind::Shape { solid_meshes, .. } => {
            (scale.0 == [1.0; 3] && solid_meshes[..] == ["None"]).then_some(translation.0)
        }
        kind => {
            let bit = Plain::of(kind, scale.0).filter(|bit| walls || !bit.firm)?;
            Some(plus(translation.0, turned(*rotation, bit.middle)))
        }
    }
}

/// One ornament as every book writes it.
struct Ornament<'a> {
    what: What<'a>,
    /// Whether it is turned.
    turned: bool,
    /// What its call says.
    given: String,
}

enum What<'a> {
    Drawing(Drawing<'a>),
    /// A box or a rod.
    Plain(Plain<'a>),
}

impl<'a> Ornament<'a> {
    /// `part`, one that [`ornament`] knows, in a book at `home`.
    fn of(part: &'a Generator, home: [f32; 3]) -> Option<Self> {
        let at = [0, 1, 2].map(|k| part.transform.translation.0[k] - home[k]);
        let turn = part.transform.rotation;
        let (what, at, turn, size) = match &part.kind {
            GeneratorKind::Shape {
                grammar_source,
                root_rule,
                materials,
                round_meshes,
                ..
            } => {
                let from = Drawing::read(grammar_source, root_rule, materials, round_meshes);
                (What::Drawing(from), at, turn, Vec::new())
            }
            kind => {
                let bit = Plain::of(kind, part.transform.scale.0)?;
                let at = plus(at, turned(turn, bit.middle));
                let turn = quat_mul(turn, bit.turn);
                let mut size = bit.size.to_vec();
                size.extend(bit.rod);
                (What::Plain(bit), at, turn, size)
            }
        };
        let turned = turn != id_quat();
        let mut given = numbers(&at);
        if turned {
            let Fp4([p, q, r, w]) = turn;
            given = format!("{given},{}", turns(&[w, p, q, r]));
        }
        if !size.is_empty() {
            given = format!("{given},{}", numbers(&size));
        }
        Some(Self {
            what,
            turned,
            given,
        })
    }
}

/// Ornaments on their way into books.
struct Binding<'a> {
    all: Vec<Ornament<'a>>,
    home: [f32; 3],
    room: [f32; 3],
}

impl<'a> Binding<'a> {
    /// `parts`, ornaments all of them, with their middles.
    fn of(parts: &'a [Generator], spots: &[[f32; 3]]) -> Self {
        let ends = |axis: usize| {
            let all = spots.iter().map(|spot| spot[axis]);
            all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
        };
        let round_off = |v: f32| (v * 100.0).round() / 100.0;
        let [x, y, z] = [ends(0), ends(1), ends(2)];
        let home = [(x[0] + x[1]) / 2.0, y[0], (z[0] + z[1]) / 2.0].map(round_off);
        Self {
            all: (parts.iter())
                .filter_map(|part| Ornament::of(part, home))
                .collect(),
            home,
            room: [x, y, z].map(|[lo, hi]| round_off(hi - lo).max(0.2)),
        }
    }

    /// The books of at most `full` bytes that hold them, each with which of
    /// them it holds.
    fn books(&self, full: usize, thin: bool) -> Vec<(Range<usize>, Generator)> {
        let mut books: Vec<(Range<usize>, Book)> = Vec::new();
        for (at, bit) in self.all.iter().enumerate() {
            if let Some((held, open)) = books.last_mut()
                && open.takes(bit, full)
            {
                held.end = at + 1;
                continue;
            }
            let mut next = Book {
                thin,
                ..Book::default()
            };
            next.write(bit);
            books.push((at..at + 1, next));
        }
        let closed = |(held, book): (_, Book)| (held, book.closed(self.home, self.room));
        books.into_iter().map(closed).collect()
    }
}

/// `parts` in two: what is no ornament, and the ornaments with their middles.
/// One ornament is no book, and stays with the others.
fn sorted(parts: Vec<Generator>, walls: bool) -> (Vec<Generator>, Vec<Generator>, Vec<[f32; 3]>) {
    let known: Vec<_> = parts.iter().map(|part| ornament(part, walls)).collect();
    let spots: Vec<[f32; 3]> = known.iter().copied().flatten().collect();
    if spots.len() < 2 {
        return (parts, Vec::new(), Vec::new());
    }
    let mut others = Vec::with_capacity(parts.len() - spots.len());
    let mut ornaments = Vec::with_capacity(spots.len());
    for (part, known) in parts.into_iter().zip(known) {
        if known.is_some() {
            ornaments.push(part);
        } else {
            others.push(part);
        }
    }
    (others, ornaments, spots)
}

/// `parts` with their ornaments in a few parts instead of one each. Every
/// place is one of the piece's own frame still, for the parts have no
/// parent yet.
///
/// A fought-over town loses parts and knocks others askew by how they stand
/// on each other, so a book says how much room its ornaments take up, and
/// what may fall by itself - a gable - binds its own.
pub fn bind(parts: Vec<Generator>) -> Vec<Generator> {
    bound(parts, false)
}

/// `parts` with what is stamped more than once side by side: [`bind`] then
/// writes its rules in one book and not in each. What is no drawing comes
/// first, and either keeps its order.
pub fn side_by_side(mut parts: Vec<Generator>) -> Vec<Generator> {
    fn stamp(part: &Generator) -> &str {
        match &part.kind {
            GeneratorKind::Shape { grammar_source, .. } => grammar_source,
            _ => "",
        }
    }
    parts.sort_by(|a, b| stamp(a).cmp(stamp(b)));
    parts
}

/// [`bind`] with the rules of every book, and of every drawing that hangs on
/// a part, in fewer bytes ([`tight`](mod@crate::making::tight)). The books are fuller for
/// it, and there are fewer.
pub fn bind_tight(parts: Vec<Generator>) -> Vec<Generator> {
    let parts = side_by_side(parts);
    let long = |part: &Generator| match &part.kind {
        GeneratorKind::Shape { grammar_source, .. } => grammar_source.len(),
        _ => 0,
    };
    let fits = |part: &Generator| long(part) <= LONGEST;
    let (others, ornaments, spots) = sorted(parts, false);
    let mut out: Vec<Generator> = others.into_iter().map(super::tight::tight).collect();
    if ornaments.is_empty() {
        return out;
    }
    let binding = Binding::of(&ornaments, &spots);
    // What is too long already is so beside books of any size.
    let sizes = if out.iter().all(fits) {
        &ROOMY[..]
    } else {
        &[]
    };
    // Books of two sizes often hold the same: each is tightened once.
    let mut known: HashMap<Range<usize>, Generator> = HashMap::new();
    for (last, full) in sizes
        .iter()
        .map(|full| (false, *full))
        .chain([(true, FULL)])
    {
        let mut books = binding.books(full, true);
        let held: Vec<Range<usize>> = books.iter().map(|(held, _)| held.clone()).collect();
        // One that does not fit is enough, and it will be the longest.
        books.sort_by_key(|(held, book)| (known.get(held).is_none_or(fits), Reverse(long(book))));
        let fit = books.into_iter().all(|(held, book)| {
            let tight = || super::tight::tight(book);
            fits(known.entry(held).or_insert_with(tight)) || last
        });
        if fit {
            let books: Vec<_> = (held.iter().filter_map(|held| known.remove(held))).collect();
            #[cfg(feature = "test-kit")]
            super::watch::bound(&ornaments, &books);
            out.extend(books);
            break;
        }
    }
    out
}

/// The same with the solid boxes too: what is built of many blocks is one
/// mass, which stays when a town at war loses parts.
pub fn bind_walls(parts: Vec<Generator>) -> Vec<Generator> {
    bound(parts, true)
}

fn bound(parts: Vec<Generator>, walls: bool) -> Vec<Generator> {
    let (mut out, ornaments, spots) = sorted(parts, walls);
    if !ornaments.is_empty() {
        let books = Binding::of(&ornaments, &spots).books(FULL, false);
        let books: Vec<_> = books.into_iter().map(|(_, book)| book).collect();
        #[cfg(feature = "test-kit")]
        super::watch::bound(&ornaments, &books);
        out.extend(books);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quick way to write a number writes what the language's own does,
    /// less the noughts that say nothing: a digit off would redraw every
    /// piece and every craft by a hair, and no world would be its saved self.
    #[test]
    fn a_number_is_written_as_the_language_writes_it() {
        let plainly = |v: f64, places: usize, bare: bool| {
            let text = format!("{v:.places$}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            match text
                .strip_prefix('-')
                .map_or(("", text), |rest| ("-", rest))
            {
                ("-", "0") => "0".to_string(),
                (sign, size) if bare && size.starts_with("0.") => format!("{sign}{}", &size[1..]),
                _ => text.to_string(),
            }
        };
        let halves = (-40_000..40_000).flat_map(|i| [8.0, 64.0, 2000.0].map(|by| i as f32 / by));
        let odd = [
            0.0,
            -0.0,
            0.0004,
            -0.0004,
            1.0e9,
            -3.0e12,
            f32::MIN_POSITIVE,
        ];
        for v in halves.chain(odd) {
            for (places, bare) in [(3, false), (5, false), (3, true), (4, true)] {
                let mut quick = String::new();
                decimal(&mut quick, f64::from(v), places, bare);
                assert_eq!(quick, plainly(f64::from(v), places, bare), "{v}");
            }
        }
    }

    /// A rule is known by where it stands: one called `i` is not `split.i`,
    /// one called `c` is not the argument `c` of the rule that calls it, and
    /// one with the name of an axis, a mesh or a size is neither.
    #[test]
    fn a_rule_is_told_from_what_only_has_its_name() {
        let read = |source: &str| {
            let (coats, round) = (HashMap::new(), Vec::new());
            let drawing = Drawing::read(source, "Lot", &coats, &round);
            let heads: Vec<&str> = (source.lines().filter_map(|line| line.split_once("-->")))
                .map(|(head, _)| head.split('(').next().unwrap_or_default().trim())
                .collect();
            let calls = drawing.rules.iter().map(|(_, body)| {
                let calls = body.iter().filter_map(|word| match word {
                    Word::Rule(rule) => Some(heads[*rule]),
                    _ => None,
                });
                calls.collect::<Vec<_>>().join(" ")
            });
            calls.collect::<Vec<_>>()
        };
        let source = [
            "Lot --> Size(3,1,1) Split(X){1:i(0)|1: b(1, 2) |1:X}",
            "i(a) --> Translate(a-split.i,0,0) c(a)",
            "b(c,i) --> Translate(c-split.i,i,0) Split(X){1:c(c)|1:i(i)}",
            "c(x) --> Size(x,1,1) I(\"c\")",
            "X --> when(split.i<1): i(1)|else: I(\"X\")",
            "I --> Split(Y){w:I|~1:NIL|'1:c(min(1,2))}",
            "w --> Size(1,w,1)",
        ]
        .join("\n");
        assert_eq!(read(&source), ["i b X", "c", "c i", "", "i", "I c", ""]);
    }
}
