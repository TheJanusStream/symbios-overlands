//! Many ornaments in few parts (#972). A rich piece wears dozens of friezes,
//! shields, timbers and tufts, and each part of its own costs a record its
//! wrapper, its coats and its rules once more. [`bind`] writes them into one
//! or two books of rules instead: rules that say the same are kept once, and
//! each ornament is one call with its place.

use std::collections::HashMap;

use crate::pds::{
    Fp3, Fp4, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings,
    SovereignTextureConfig, TransformData,
};

use super::build::{aim_y, id_quat, prim, quat_mul};
use super::shapes::{plus, turned};
use super::tight::LIST;

/// The most bytes of rules in one book; the sanitiser cuts a grammar off a
/// little later.
const FULL: usize = 14_500;
/// The same for books that are [`tightened`](mod@super::tight), which takes a
/// third to a half off them: the first that leaves none over `LONGEST` is it.
const ROOMY: [usize; 6] = [30_000, 27_000, 24_000, 21_000, 18_000, FULL];
/// The longest a tightened grammar gets.
const LONGEST: usize = 16_200;
/// The most calls in one list of a book, under the parser's own limit.
const LISTED: usize = 240;

/// The words of a rule: a name, a quoted text, or a sign.
pub(super) fn words(rule: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = rule;
    while let Some(first) = rest.chars().next() {
        let long = if first == '"' {
            rest[1..].find('"').map_or(rest.len(), |end| end + 2)
        } else if first.is_alphabetic() || first == '_' {
            let past = |c: char| !(c.is_alphanumeric() || c == '_');
            rest.find(past).unwrap_or(rest.len())
        } else {
            first.len_utf8()
        };
        let (word, tail) = rest.split_at(long);
        out.push(word);
        rest = tail;
    }
    out
}

/// One grammar's rules by name: the arguments and the body of each.
fn by_name(source: &str) -> HashMap<&str, (&str, &str)> {
    let rules = source.lines().filter_map(|line| line.split_once("-->"));
    rules
        .map(|(head, body)| {
            let head = head.trim();
            let (name, given) = head.split_at(head.find('(').unwrap_or(head.len()));
            (name, (given, body.trim()))
        })
        .collect()
}

/// What is solid in a book of walls ([`bind_walls`]). It hangs at its lowest
/// part's middle, which may lie in the ground.
pub(in crate::catalogue::items) const BOUND_WALLS: [&str; 2] = ["Post", "Wall"];

#[derive(Clone, Default)]
struct Book {
    /// Each rule's text after its name, and the name.
    names: HashMap<String, String>,
    rules: String,
    calls: Vec<String>,
    coats: Vec<SovereignMaterialSettings>,
    round: Vec<String>,
    /// Whether it holds walls as well.
    firm: bool,
    /// Whether [`tight`](mod@super::tight) goes over it: its pages lie on each
    /// other as a smith's lists do, and no place counts its own number off.
    thin: bool,
}

impl Book {
    fn slot(&mut self, coat: &SovereignMaterialSettings) -> String {
        let at = self.coats.iter().position(|c| c == coat);
        let at = at.unwrap_or_else(|| {
            self.coats.push(coat.clone());
            self.coats.len() - 1
        });
        char::from(b'A' + at as u8).to_string()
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
        self.rules.push_str(&format!("\n{name}{text}"));
        self.names.insert(text, name.clone());
        name
    }

    /// The name of the rule that does it in this coat.
    fn painted(&mut self, given: &str, coat: &str, does: &str) -> String {
        let shape = self.name(given, does);
        self.name(given, &format!("{coat} {shape}{given}"))
    }

    /// The rule `name` of a grammar, and every rule it calls, in the book.
    fn copied(
        &mut self,
        name: &str,
        rules: &HashMap<&str, (&str, &str)>,
        coats: &HashMap<String, SovereignMaterialSettings>,
        done: &mut HashMap<String, String>,
    ) -> String {
        if let Some(done) = done.get(name) {
            return done.clone();
        }
        let (given, body) = rules[name];
        let own = words(given);
        let mut text = String::new();
        let mut before = "";
        for word in words(body) {
            if word.starts_with('"') && before == "Mat" {
                let slot = self.slot(&coats[word.trim_matches('"')]);
                text.push_str(&format!("\"{slot}\""));
            } else if rules.contains_key(word) && !own.contains(&word) {
                text.push_str(&self.copied(word, rules, coats, done));
            } else if word != " " || !(text.ends_with([' ', '|', '{', ',', ':'])) {
                text.push_str(word);
            }
            if word != "(" {
                before = word;
            }
        }
        let text = text
            .replace(" |", "|")
            .replace(" }", "}")
            .replace(" {", "{");
        // A rule that only names another one is that one.
        let alone = given.is_empty() && text.starts_with('R');
        let plain = alone && text[1..].chars().all(|c| c.is_ascii_digit());
        let name_now = if plain { text } else { self.name(given, &text) };
        done.insert(name.to_string(), name_now.clone());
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

    /// Call `rule` at `at`, turned by `turn`.
    fn place(&mut self, rule: &str, at: [f32; 3], turn: Fp4) {
        let [step, one] = self.step();
        let call = if turn == id_quat() {
            let by = self.name("(x,y,z)", &format!("{step} {rule}"));
            format!("{one}{by}({})", numbers(&at))
        } else {
            let Fp4([p, q, r, w]) = turn;
            let does = format!("{step} Rotate(w,p,q,r) {rule}");
            let by = self.name("(x,y,z,w,p,q,r)", &does);
            format!("{one}{by}({},{})", numbers(&at), turns(&[w, p, q, r]))
        };
        self.calls.push(call);
    }

    /// A box or a rod, `at` and `turn` its part's own place.
    fn draw(&mut self, bit: &Plain, at: [f32; 3], turn: Fp4) {
        let slot = self.slot(bit.coat);
        let at = plus(at, turned(turn, bit.middle));
        let turn = quat_mul(turn, bit.turn);
        let (more, mesh) = match bit.rod {
            None if bit.firm => ("", "I(\"Wall\")"),
            None => ("", "I(\"Bar\")"),
            Some(_) if bit.firm => (",k", "Taper(k) I(\"Post\")"),
            Some(_) => (",k", "Taper(k) I(\"Disc\")"),
        };
        self.firm |= bit.firm;
        if bit.rod.is_some() {
            let round = if bit.firm { "Post" } else { "Disc" };
            self.is_round(round);
        }
        let coat = format!("Mat(\"{slot}\")");
        let does = format!("Translate(-a/2,-b/2,-c/2) Size(a,b,c) {mesh}");
        let mut size = numbers(&bit.size);
        if let Some(narrower) = bit.rod {
            size = format!("{size},{}", numbers(&[narrower]));
        }
        let [step, one] = self.step();
        let call = if turn == id_quat() {
            let does = format!("{step} {does}");
            let by = self.painted(&format!("(x,y,z,a,b,c{more})"), &coat, &does);
            format!("{one}{by}({},{size})", numbers(&at))
        } else {
            let Fp4([p, q, r, w]) = turn;
            let does = format!("{step} Rotate(w,p,q,r) {does}");
            let given = format!("(x,y,z,w,p,q,r,a,b,c{more})");
            let by = self.painted(&given, &coat, &does);
            format!(
                "{one}{by}({},{},{size})",
                numbers(&at),
                turns(&[w, p, q, r])
            )
        };
        self.calls.push(call);
    }

    /// How long the book is, with room for one ornament's call.
    fn long(&self) -> usize {
        self.rules.len() + self.calls.iter().map(|c| c.len() + 1).sum::<usize>() + 200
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

/// A number as short as three places write it: a grammar has 16 KiB.
pub(in crate::catalogue::items) fn number(v: f32) -> String {
    let text = format!("{v:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

/// `all` as a rule's arguments.
pub(in crate::catalogue::items) fn numbers(all: &[f32]) -> String {
    let all: Vec<String> = all.iter().map(|v| number(*v)).collect();
    all.join(",")
}

/// A turn's numbers, finer than a place's: a long frieze shows a coarse one.
fn turns(all: &[f32]) -> String {
    let all: Vec<String> = all
        .iter()
        .map(|v| {
            let text = format!("{v:.5}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text == "-0" { "0" } else { text }.to_string()
        })
        .collect();
    all.join(",")
}

/// Whether a part is only a shape at a place: nothing hangs on it, and
/// nothing moves, sounds or shines.
fn still(part: &Generator) -> bool {
    let bare = Generator {
        transform: part.transform.clone(),
        ..Generator::from_kind(part.kind.clone())
    };
    *part == bare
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

/// `parts` with their ornaments in a few parts instead of one each. Every
/// place is one of the piece's own frame still, for the parts have no
/// parent yet.
///
/// A fought-over town loses parts and knocks others askew by how they stand
/// on each other, so a book says how much room its ornaments take up, and
/// what may fall by itself - a gable - binds its own.
pub(in crate::catalogue::items) fn bind(parts: Vec<Generator>) -> Vec<Generator> {
    bound(parts, false, FULL, false)
}

/// [`bind`] with the rules of every book, and of every drawing that hangs on
/// a part, in fewer bytes ([`tight`](mod@super::tight)). The books are fuller for
/// it, and there are fewer.
pub(in crate::catalogue::items) fn bind_tight(parts: Vec<Generator>) -> Vec<Generator> {
    let fits = |part: &Generator| match &part.kind {
        GeneratorKind::Shape { grammar_source, .. } => grammar_source.len() <= LONGEST,
        _ => true,
    };
    let tight = |full: usize| -> Vec<Generator> {
        let books = bound(parts.clone(), false, full, true);
        books.into_iter().map(super::tight::tight).collect()
    };
    let books = ROOMY.iter().map(|full| tight(*full));
    let mut last = Vec::new();
    for books in books {
        last = books;
        if last.iter().all(fits) {
            break;
        }
    }
    last
}

/// The same with the solid boxes too: what is built of many blocks is one
/// mass, which stays when a town at war loses parts.
pub(in crate::catalogue::items) fn bind_walls(parts: Vec<Generator>) -> Vec<Generator> {
    bound(parts, true, FULL, false)
}

fn bound(parts: Vec<Generator>, walls: bool, full: usize, thin: bool) -> Vec<Generator> {
    let known = |part: &Generator| ornament(part, walls);
    let fresh = || Book {
        thin,
        ..Book::default()
    };
    let spots: Vec<[f32; 3]> = parts.iter().filter_map(known).collect();
    if spots.len() < 2 {
        return parts;
    }
    let ends = |axis: usize| {
        let all = spots.iter().map(|spot| spot[axis]);
        all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
    };
    let round_off = |v: f32| (v * 100.0).round() / 100.0;
    let [x, y, z] = [ends(0), ends(1), ends(2)];
    let home = [(x[0] + x[1]) / 2.0, y[0], (z[0] + z[1]) / 2.0].map(round_off);
    let room = [x, y, z].map(|[lo, hi]| round_off(hi - lo).max(0.2));
    let mut out = Vec::new();
    let mut books: Vec<Book> = Vec::new();
    for part in parts {
        if known(&part).is_none() {
            out.push(part);
            continue;
        }
        let at = [0, 1, 2].map(|k| part.transform.translation.0[k] - home[k]);
        let turn = part.transform.rotation;
        let write = |book: &mut Book| match &part.kind {
            GeneratorKind::Shape {
                grammar_source,
                root_rule,
                materials,
                round_meshes,
                ..
            } => {
                let rules = by_name(grammar_source);
                let rule = book.copied(root_rule, &rules, materials, &mut HashMap::new());
                book.place(&rule, at, turn);
                for mesh in round_meshes {
                    book.is_round(mesh);
                }
            }
            kind => {
                if let Some(bit) = Plain::of(kind, part.transform.scale.0) {
                    book.draw(&bit, at, turn);
                }
            }
        };
        // What it shares with the open book costs nothing there, so only a
        // copy says whether it still fits.
        let mut longer = books.last().cloned().unwrap_or_else(fresh);
        write(&mut longer);
        if longer.long() <= full && longer.coats.len() <= 26 && !books.is_empty() {
            books.pop();
            books.push(longer);
        } else {
            let mut next = fresh();
            write(&mut next);
            books.push(next);
        }
    }
    out.extend(books.into_iter().map(|book| book.closed(home, room)));
    out
}
