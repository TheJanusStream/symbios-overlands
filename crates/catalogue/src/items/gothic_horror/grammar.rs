//! How the drowned parish's ornament is written down (#972): a [`Tracery`]
//! as shape grammars in as few bytes as say it, for a record holds little.
//!
//! - **A rule for what comes back**: boxes of one size, bars of one section,
//!   sheets of one outline and whole motifs are each a rule once, and a call
//!   says only the numbers that differ ([`Book`]).
//! - **Runs**: a moulding or the lining of an opening is a chain of steps, up
//!   to [`LINKS`] to a call, each from where the last one ended (`C..`, `V`),
//!   an arch's two sides told once (`D..`).
//! - **In pieces**: a grammar past [`SOURCE`] is cut in two or more nodes, a
//!   motif never written in two of them where that can be helped.
//!
//! A rule is called from a split into parts 1 m wide, the only way a grammar
//! draws several things in one place; `-split.i` takes that way back.

use std::collections::HashMap;

use crate::items::util::{decimals, id_quat, plus, prim, turned};
use crate::pds::{Fp3, Fp4, Generator, GeneratorKind};

use super::coats::Coat;
use super::tracery::{Bit, Mesh, P, Tracery, renumbered};

/// The longest a grammar gets: a record cuts one off at 16384 bytes.
const SOURCE: usize = 16_000;
/// How much two grammars may save by being one.
const SHARED: usize = 5_000;
/// The most rules one split calls.
const CHUNK: usize = 200;
/// The most steps of a run one call draws: a call takes 16 numbers.
const LINKS: usize = 6;
/// Steps that meet lie in planes of their own, or they would flicker: a call
/// carries its ply in the fraction of its section's number, and a whole one
/// is worth 15 mm.
const PLY: f32 = 0.08;
/// The most sections of runs one grammar knows: a rule takes 64 cases.
const SECTIONS: usize = 60;
const SLOTS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
/// The names of its rules, less the letters the grammar reads in a way of
/// its own (`scope.x`, `split.i`).
const RULES: &[u8] = b"abcdefghjklmopqrstuvw";

/// `v` in as few letters as keep it to `places`.
fn short(v: f32, places: usize) -> String {
    decimals(&[v], places, true)
}

/// A turn, its largest part 1: the grammar brings it back to size.
fn round(turn: &Fp4) -> [String; 4] {
    let [x, y, z, w] = turn.0;
    let most = [w, x, y, z].into_iter().fold(
        0.0,
        |most: f32, v| if v.abs() > most.abs() { v } else { most },
    );
    [w, x, y, z].map(|v| short(v / most, 3))
}

/// An outline's lowest corner and its size.
fn bounds(outline: &[P]) -> [P; 2] {
    let low = [0, 1].map(|i| outline.iter().map(|p| p[i]).fold(f32::MAX, f32::min));
    let high = [0, 1].map(|i| outline.iter().map(|p| p[i]).fold(f32::MIN, f32::max));
    [low, [high[0] - low[0], high[1] - low[1]]]
}

/// The ply of the last step in a chain of `long`.
fn last_ply(long: usize) -> usize {
    [0, 0, 1, 2, 1, 1, 2][long]
}

/// The depth `z` with the step's ply on it.
fn plied(z: f32) -> String {
    match short(z, 3) {
        z if z == "0" => "e".to_string(),
        z if z.starts_with('-') => format!("e{z}"),
        z => format!("e+{z}"),
    }
}

/// `calls` made side by side in one place.
fn split(calls: &[String]) -> String {
    let calls: Vec<String> = calls.iter().map(|call| format!("1:{call}")).collect();
    format!("Size({},1,1) Split(X){{{}}}", calls.len(), calls.join("|"))
}

// ---------------------------------------------------------------------------
// The node
// ---------------------------------------------------------------------------

impl Tracery {
    /// The part standing at `at`.
    pub(in crate::items) fn at(self, at: [f32; 3]) -> Generator {
        self.at_turned(at, id_quat())
    }

    /// The part at `at`, turned by `turn`. What does not fit one grammar
    /// stands on it as a second and a third.
    pub fn at_turned(self, at: [f32; 3], turn: Fp4) -> Generator {
        let mut parts = self.sheets().into_iter();
        let (first, text) = parts.next().expect("one sheet at least");
        let mut node = first.node(text, at, turn);
        node.children
            .extend(parts.map(|(part, text)| part.node(text, [0.0; 3], id_quat())));
        node
    }

    /// The part in as many pieces as a grammar's length asks for. All that
    /// sets one motif stays in one piece, so that the motif is written once.
    /// Each comes with its grammar, which weighing it has written already.
    fn sheets(mut self) -> Vec<(Tracery, String)> {
        let whole = self.clone().with_its_own_motifs();
        let (length, text) = whole.written();
        if length <= SOURCE {
            // The whole part keeps the motifs nothing of it sets.
            let text = match whole.motifs.len() == self.motifs.len() {
                true => text,
                false => self.rules(&self.coats()),
            };
            return vec![(self, text)];
        }
        let mut left: Vec<Vec<Bit>> = Vec::new();
        for bit in std::mem::take(&mut self.bits).into_iter().rev() {
            let with = left.iter_mut().find(|unit| match (&unit[0], &bit) {
                (Bit::Set { motif: a, .. }, Bit::Set { motif: b, .. }) => a == b,
                (Bit::Set { .. }, _) | (_, Bit::Set { .. }) => false,
                _ => true,
            });
            match with {
                Some(unit) => unit.push(bit),
                None => left.push(vec![bit]),
            }
        }
        // Neighbours in the list share coats, and so the pieces do.
        let coats = self.coats();
        left.sort_by_key(|unit| {
            let of = self.sheet(unit.clone()).with_its_own_motifs().coats();
            let nth = of.iter().map(|c| coats.iter().position(|o| o == c));
            nth.flatten().fold(0_u32, |key, nth| key | 1 << nth)
        });
        let mut sheets: Vec<(Tracery, usize, String)> = Vec::new();
        while let Some(unit) = left.pop() {
            let (long, text) = self.sheet(unit.clone()).with_its_own_motifs().written();
            if long > SOURCE {
                left.extend(self.halved(unit));
                continue;
            }
            // Into the first piece with room for it: the two have at most
            // the shared rules in common.
            let room = sheets.iter_mut().find_map(|(sheet, so_far, so_written)| {
                if *so_far + long > SOURCE + SHARED {
                    return None;
                }
                let mut bits = sheet.bits.clone();
                bits.extend(unit.iter().cloned());
                let more = self.sheet(bits);
                let (both, text) = more.clone().with_its_own_motifs().written();
                (both <= SOURCE).then(|| {
                    *sheet = more;
                    *so_far = both;
                    *so_written = text;
                })
            });
            if room.is_none() {
                sheets.push((self.sheet(unit), long, text));
            }
        }
        sheets
            .into_iter()
            .map(|(sheet, _, text)| (sheet.with_its_own_motifs(), text))
            .collect()
    }

    /// Its grammar and how long that is: past every bound where it knows
    /// more sections than a rule takes.
    fn written(&self) -> (usize, String) {
        let text = self.rules(&self.coats());
        let length = match text.matches("when(").count() > SECTIONS {
            true => usize::MAX,
            false => text.len(),
        };
        (length, text)
    }

    fn sheet(&self, bits: Vec<Bit>) -> Tracery {
        Tracery {
            bits,
            motifs: self.motifs.clone(),
        }
    }

    /// A unit too long for one grammar in two: half of its bits each, or
    /// half of the motif that all of them set.
    fn halved(&mut self, mut unit: Vec<Bit>) -> [Vec<Bit>; 2] {
        let Bit::Set { motif, .. } = unit[0] else {
            let back = unit.split_off(unit.len() / 2);
            return [unit, back];
        };
        let mut front = self.motifs[motif].clone();
        let back = front.split_off(front.len() / 2);
        [front, back].map(|bits| {
            let half = self.keep(bits);
            let mut unit = unit.clone();
            for bit in &mut unit {
                if let Bit::Set { motif, .. } = bit {
                    *motif = half;
                }
            }
            unit
        })
    }

    /// Without the motifs that nothing of it sets.
    fn with_its_own_motifs(self) -> Self {
        let mut wanted = vec![false; self.motifs.len()];
        let mut look: Vec<&[Bit]> = vec![&self.bits];
        while let Some(bits) = look.pop() {
            for bit in bits {
                if let Bit::Set { motif, .. } = bit
                    && !std::mem::replace(&mut wanted[*motif], true)
                {
                    look.push(&self.motifs[*motif]);
                }
            }
        }
        let place: Vec<usize> = (0..wanted.len())
            .map(|m| wanted[..m].iter().filter(|&&w| w).count())
            .collect();
        let motifs = self.motifs.into_iter().zip(&wanted);
        Tracery {
            bits: renumbered(self.bits, &place),
            motifs: motifs
                .filter(|&(_, &wanted)| wanted)
                .map(|(bits, _)| renumbered(bits, &place))
                .collect(),
        }
    }

    fn every_bit(&self) -> impl Iterator<Item = &Bit> {
        self.motifs.iter().flatten().chain(&self.bits)
    }

    fn coats(&self) -> Vec<Coat> {
        let mut coats: Vec<Coat> = Vec::new();
        for bit in self.every_bit() {
            let (Bit::Block { coat, .. }
            | Bit::Strut { coat, .. }
            | Bit::Run { coat, .. }
            | Bit::Plate { coat, .. }) = bit
            else {
                continue;
            };
            if !coats.contains(coat) {
                coats.push(*coat);
            }
        }
        coats
    }

    /// Its node, `text` being its grammar.
    fn node(self, text: String, at: [f32; 3], turn: Fp4) -> Generator {
        let coats = self.coats();
        let materials: HashMap<_, _> = coats
            .iter()
            .zip(SLOTS)
            .map(|(coat, &slot)| ((slot as char).to_string(), (*coat).into()))
            .collect();
        let drawn = |wanted: Mesh, other: Vec<String>| {
            let has = |bit: &Bit| matches!(bit, Bit::Block { mesh, .. } if *mesh == wanted);
            if self.every_bit().any(has) {
                vec![wanted.name().to_string()]
            } else {
                other
            }
        };
        let kind = GeneratorKind::Shape {
            grammar_source: text,
            root_rule: "Lot".to_string(),
            footprint: Fp3([1.0, 0.0, 1.0]),
            seed: 1,
            materials,
            round_meshes: drawn(Mesh::Round, vec![]),
            // Never drawn: an empty list would say that nobody has thought
            // about what is solid here.
            solid_meshes: drawn(Mesh::Solid, vec!["None".to_string()]),
        };
        prim(kind, at, turn)
    }

    fn rules(&self, coats: &[Coat]) -> String {
        let mut book = Book::new(coats);
        let groups: Vec<&[Bit]> = std::iter::once(&self.bits)
            .chain(&self.motifs)
            .map(Vec::as_slice)
            .collect();
        for bit in groups.iter().copied().flatten() {
            if let Some(own) = book.own_size(bit) {
                *book.sizes.entry(own).or_default() += 1;
            }
        }
        let calls: Vec<Vec<Call>> = groups
            .iter()
            .map(|bits| bits.iter().flat_map(|bit| book.calls(bit)).collect())
            .collect();
        book.weigh();
        let mut rules: Vec<String> = Vec::new();
        let lot = book.together(&calls[0], "Lot", &mut rules);
        rules.insert(0, format!("Lot --> {lot}"));
        for (r, page) in book.pages.iter().enumerate() {
            if !page.shared {
                continue;
            }
            let args = page.sees();
            let body = match page.of {
                Bit::Set { motif, .. } => {
                    let name = format!("M{motif}");
                    let set = book.together(&calls[motif + 1], &name, &mut rules);
                    format!("{} {set}", placed(&args, "split.i%4/700"))
                }
                Bit::Plate { outline, .. } => {
                    let points = &page.text;
                    debug_assert!(outline.len() <= 256, "a sheet of too many corners");
                    format!(
                        "{} Size({},{},0) {points}",
                        placed(&args, ""),
                        args[7],
                        args[8]
                    )
                }
                _ => page.bare(&args),
            };
            rules.push(format!("{} --> {body}", page.told(r, &args)));
        }
        rules.extend(book.shared_rules());
        rules.join("\n")
    }
}

/// Where a sheet or a motif stands. Copies of one motif that cross, as the
/// courses round a tower do, `lift` a hair higher each than the last.
fn placed(v: &[String], lift: &str) -> String {
    let x = if v[0] == "0" { "" } else { v[0].as_str() };
    let y = match (v[1].as_str(), lift) {
        ("0", lift) if !lift.is_empty() => lift.to_string(),
        (y, "") => y.to_string(),
        (y, lift) => format!("{y}+{lift}"),
    };
    let turn = if v[3..7] == ["1", "0", "0", "0"].map(String::from) {
        String::new()
    } else {
        format!(" Rotate({})", v[3..7].join(","))
    };
    format!("Translate({x}-split.i,{y},{}){turn}", v[2])
}

// ---------------------------------------------------------------------------
// The book of rules
// ---------------------------------------------------------------------------

/// What a split calls: a rule of the book by its number and the call's, or
/// something said outright.
enum Call {
    Page(usize, usize),
    Said(String),
}

/// The rules one grammar gets, and who calls them with what.
struct Book<'a> {
    coats: &'a [Coat],
    /// How often a box or a bar of one size comes back.
    sizes: HashMap<String, usize>,
    pages: Vec<Page<'a>>,
    known: HashMap<String, usize>,
    /// The sections of its runs: a coat, and the call that draws a step of
    /// it but for its last bracket.
    sections: Vec<(char, String)>,
    /// How long the chains are that it needs.
    links: [bool; LINKS + 1],
    /// The same for chains drawn with their mirror image.
    mirrored: [bool; LINKS + 1],
    /// The meshes of its boxes.
    meshes: Vec<Mesh>,
    /// How many runs it has drawn.
    runs: usize,
}

/// One rule: what it draws, and the numbers of every call.
struct Page<'a> {
    of: &'a Bit,
    /// The start of the shared rule that draws it, or a sheet's corners.
    text: String,
    calls: Vec<Vec<String>>,
    /// Whether it is worth a rule of its own.
    shared: bool,
}

const PARAMS: &[u8] = b"abcdefghijk";

impl Page<'_> {
    /// Whether every call says the same as its `k`th number: the rule says
    /// it for them.
    fn same(&self, k: usize) -> bool {
        self.calls.iter().all(|args| args[k] == self.calls[0][k])
    }

    /// What the rule's body reads in the place of each number.
    fn sees(&self) -> Vec<String> {
        let first = &self.calls[0];
        (0..first.len())
            .map(|k| match self.same(k) {
                true => first[k].clone(),
                false => (PARAMS[k] as char).to_string(),
            })
            .collect()
    }

    /// The rule's name with those of the numbers that differ.
    fn told(&self, nth: usize, of: &[String]) -> String {
        let letter = RULES[nth % RULES.len()] as char;
        let name = match nth / RULES.len() {
            0 => letter.to_string(),
            n => format!("{letter}{n}"),
        };
        let told: Vec<&str> = (0..of.len())
            .filter(|&k| !self.same(k))
            .map(|k| of[k].as_str())
            .collect();
        match told.is_empty() {
            true => name,
            false => format!("{name}({})", told.join(",")),
        }
    }

    /// The call of the shared rule behind it.
    fn whole(&self, of: &[String]) -> String {
        format!("{}({})", self.text, of.join(","))
    }

    /// The same said in a rule, which may name the coat itself: the name
    /// without its last letter, the coat's.
    fn bare(&self, of: &[String]) -> String {
        let (rule, slot) = self.text.split_at(self.text.len() - 1);
        format!("Mat(\"{slot}\") {rule}({})", of.join(","))
    }
}

fn note<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}

impl<'a> Book<'a> {
    fn new(coats: &'a [Coat]) -> Self {
        Self {
            coats,
            sizes: HashMap::new(),
            pages: Vec::new(),
            known: HashMap::new(),
            sections: Vec::new(),
            links: [false; LINKS + 1],
            mirrored: [false; LINKS + 1],
            meshes: Vec::new(),
            runs: 0,
        }
    }

    fn slot(&self, coat: &Coat) -> char {
        let i = self.coats.iter().position(|c| c == coat);
        SLOTS[i.expect("its coat")] as char
    }

    /// What a box or a bar shares with others of its very size.
    fn own_size(&self, bit: &Bit) -> Option<String> {
        let numbers = |v: &[f32]| -> String { v.iter().map(|&v| short(v, 3) + ",").collect() };
        match bit {
            Bit::Block {
                coat,
                size,
                taper,
                mesh,
                ..
            } => Some(format!(
                "{}{}{}{}",
                self.slot(coat),
                mesh.name(),
                numbers(size),
                short(*taper, 2)
            )),
            Bit::Strut {
                coat,
                a,
                b,
                wide,
                deep,
                roll,
                taper,
            } => Some(format!(
                "{}{}{}",
                self.slot(coat),
                numbers(&[a[2], b[2], *wide, *deep, *roll]),
                short(*taper, 2)
            )),
            _ => None,
        }
    }

    /// The calls that draw `bit`.
    fn calls(&mut self, bit: &'a Bit) -> Vec<Call> {
        let three = |v: [f32; 3]| v.map(|v| short(v, 3));
        let (key, text, args) = match bit {
            Bit::Run { .. } => return self.run(bit),
            Bit::Block {
                coat,
                at,
                turn,
                size,
                taper,
                mesh,
            } => {
                let slot = self.slot(coat);
                note(&mut self.meshes, *mesh);
                let text = format!("B{}{slot}", mesh.letter());
                let args = [
                    &three(*at)[..],
                    &round(turn),
                    &three(*size),
                    &[short(*taper, 2)],
                ];
                (text.clone(), text, args.concat())
            }
            Bit::Strut {
                coat,
                a,
                b,
                wide,
                deep,
                roll,
                taper,
            } => {
                let text = format!("H{}", self.slot(coat));
                let args = [
                    &three(*a)[..],
                    &three([0, 1, 2].map(|i| b[i] - a[i])),
                    &[
                        short(*wide, 3),
                        short(*deep, 3),
                        short((roll / 2.0).tan(), 3),
                        short(*taper, 2),
                    ],
                ];
                (text.clone(), text, args.concat())
            }
            Bit::Plate {
                coat,
                at,
                turn,
                outline,
            } => {
                let [low, size] = bounds(outline);
                let at = plus(*at, turned(*turn, [low[0], low[1], 0.0]));
                // To a millimetre or two, whatever its size: the mesher
                // stumbles where rounding puts corners in one line.
                let places = size.map(|v| match v {
                    v if v < 0.30 => 2,
                    v if v < 3.20 => 3,
                    _ => 4,
                });
                let points: Vec<String> = outline
                    .iter()
                    .map(|p| {
                        let [x, y] = [0, 1].map(|i| short((p[i] - low[i]) / size[i], places[i]));
                        format!("({x},{y})")
                    })
                    .collect();
                let text = format!(
                    "Mat(\"{}\") Polygon({}) I(\"Leaf\")",
                    self.slot(coat),
                    points.join(",")
                );
                let size = size.map(|v| short(v, 3));
                let args = [&three(at)[..], &round(turn), &size];
                (text.clone(), text, args.concat())
            }
            Bit::Set { motif, at, turn } => {
                // Far out a centimetre is near enough along and up.
                let far = |v: f32| if v.abs() > 2.0 { 2 } else { 3 };
                let at = [
                    short(at[0], far(at[0])),
                    short(at[1], far(at[1])),
                    short(at[2], 3),
                ];
                let args = [&at[..], &round(turn)].concat();
                (format!("M{motif}"), String::new(), args)
            }
        };
        let key = match self.own_size(bit) {
            Some(own) if self.sizes[&own] > 2 => format!("{key} {own}"),
            _ => key,
        };
        let pages = &mut self.pages;
        let nth = *self.known.entry(key).or_insert_with(|| {
            pages.push(Page {
                of: bit,
                text,
                calls: Vec::new(),
                shared: true,
            });
            pages.len() - 1
        });
        pages[nth].calls.push(args);
        vec![Call::Page(nth, pages[nth].calls.len() - 1)]
    }

    /// A run in chains, each step from where the last one ended. Where its
    /// one side is the other's mirror image, as in every arch, only the one
    /// is told (`D..`).
    fn run(&mut self, bit: &Bit) -> Vec<Call> {
        let Bit::Run {
            coat,
            path,
            closed,
            z,
            wide,
            deep,
            roll,
            over,
            side,
        } = bit
        else {
            return Vec::new();
        };
        let slot = self.slot(coat);
        // A moulding on its edge has a square section and a short rule.
        let edge = wide == deep && *side == 0.0 && *roll > 0.0;
        let section = match edge {
            true => format!("R(x,y,a,b,l,{},{}", plied(*z), short(*wide, 3)),
            false => {
                // What lines an opening stays between the sheets it joins: its
                // ply makes it shallower, where another bar's moves it.
                let lines = *side != 0.0;
                let z = if lines { short(*z, 3) } else { plied(*z) };
                let deep = match lines {
                    true => format!("{}-2*e", short(deep - 0.017, 3)),
                    false => short(*deep, 3),
                };
                let [wide, over, side] = [*wide, *over, *side].map(|v| short(v, 3));
                let roll = short((roll / 2.0).tan(), 3);
                format!("K(x,y,a,b,l,{z},{wide},{deep},{over},{side},{roll}")
            }
        };
        let section = (slot, section);
        let known = self.sections.iter().position(|s| *s == section);
        let nth = known.unwrap_or(self.sections.len());
        if known.is_none() {
            self.sections.push(section);
        }
        // On a grid round its middle, so that a long chain does not drift
        // and its two sides round alike.
        let [low, size] = bounds(path);
        let places = if size[0].max(size[1]) > 1.4 { 2 } else { 3 };
        let grid = 10.0_f32.powi(places as i32);
        let middle = low[0] + size[0] / 2.0;
        let mut path: Vec<[i32; 2]> = path
            .iter()
            .map(|p| [p[0] - middle, p[1]].map(|v| (v * grid).round() as i32))
            .collect();
        if *closed {
            path.push(path[0]);
        }
        path.dedup();
        let x = |v: i32| short(middle + v as f32 / grid, 3);
        let y = |v: i32| short(v as f32 / grid, places);
        let steps: Vec<[i32; 2]> = path
            .windows(2)
            .map(|step| [0, 1].map(|k| step[1][k] - step[0][k]))
            .collect();
        let n = steps.len();
        let starts = if *closed { n } else { 1 };
        let mirror = (0..starts).find(|r| {
            (0..n).all(|i| {
                let [a, b] = [steps[(r + i) % n], steps[(r + n - 1 - i) % n]];
                a[0] == b[0] && a[1] == -b[1]
            })
        });
        // One step after the other from the `from`th corner on.
        // Runs that may cross one another start half a round apart.
        let base = nth as f32
            + if *side == 0.0 && self.runs % 2 == 1 {
                0.5
            } else {
                0.0
            };
        self.runs += usize::from(*side == 0.0);
        let mut chain = |rule: char, from: usize, long: usize, sides: i32, ply: usize| -> Call {
            let at = path[from % n];
            let ply = short(base + ply as f32 * PLY, 2);
            let mut args = vec![ply, x(at[0]), y(at[1])];
            if rule == 'D' {
                args.push(x(sides - at[0]));
            }
            for k in 0..long {
                args.extend(steps[(from + k) % n].map(y));
            }
            let args = args.join(",");
            if long == 1 {
                return Call::Said(format!("V({args})"));
            }
            self.links[long] = true;
            self.mirrored[long] |= rule == 'D';
            Call::Said(format!("{rule}{long}({args})"))
        };
        let Some(start) = mirror.filter(|_| n > 3) else {
            return (0..n)
                .step_by(LINKS)
                .map(|first| {
                    let long = LINKS.min(n - first);
                    // A ring's last step meets its first.
                    let ply = usize::from(*closed && long == 1);
                    chain('C', first, long, 0, ply)
                })
                .collect();
        };
        let sides = path[start][0] + path[(start + n - 1) % n][0] + steps[(start + n - 1) % n][0];
        let half = n / 2;
        let mut calls = Vec::new();
        for first in (0..half).step_by(LINKS) {
            match LINKS.min(half - first) {
                1 => {
                    calls.push(chain('C', start + first, 1, 0, 0));
                    calls.push(chain('C', start + n - 1 - first, 1, 0, 4));
                }
                long => calls.push(chain('D', start + first, long, sides, 0)),
            }
        }
        if n % 2 == 1 {
            let last = last_ply(half - (half - 1) / LINKS * LINKS);
            calls.push(chain('C', start + half, 1, 0, (last + 1) % 3));
        }
        calls
    }

    /// Whether each rule for boxes or bars saves more than it takes.
    fn weigh(&mut self) {
        for (nth, page) in self.pages.iter_mut().enumerate() {
            if !matches!(page.of, Bit::Block { .. } | Bit::Strut { .. }) {
                continue;
            }
            let args = page.sees();
            let rule = page.told(nth, &args).len() + page.bare(&args).len() + 6;
            let short: usize = page.calls.iter().map(|v| page.told(nth, v).len()).sum();
            let whole: usize = page.calls.iter().map(|v| page.whole(v).len()).sum();
            page.shared = rule + short < whole;
        }
    }

    /// `calls` in one place, and the rules `name_0`, `name_1` where they are
    /// more than one split holds.
    fn together(&self, calls: &[Call], name: &str, rules: &mut Vec<String>) -> String {
        let calls: Vec<String> = calls
            .iter()
            .map(|call| match call {
                Call::Said(text) => text.clone(),
                Call::Page(page, nth) => {
                    let of = &self.pages[*page];
                    match of.shared {
                        true => of.told(*page, &of.calls[*nth]),
                        false => of.whole(&of.calls[*nth]),
                    }
                }
            })
            .collect();
        if calls.len() <= CHUNK {
            return split(&calls);
        }
        let chunks: Vec<String> = calls
            .chunks(CHUNK)
            .enumerate()
            .map(|(c, chunk)| {
                let body = split(chunk);
                rules.push(format!("{name}_{c} --> Translate(-split.i,0,0) {body}"));
                format!("{name}_{c}")
            })
            .collect();
        split(&chunks)
    }

    /// The rules behind the others: how a chain, a bar and a box are drawn.
    fn shared_rules(&self) -> Vec<String> {
        let mut rules = Vec::new();
        // A long chain is two shorter ones.
        let mut links = self.links;
        for n in (3..=LINKS).rev().filter(|&n| self.links[n] || n < LINKS) {
            if links[n] {
                links[n - n / 2] = true;
                links[n / 2] = true;
            }
        }
        let step = |k: usize| ["abcdefghijkl", "bcdefghijkl"].map(|names| &names[2 * k..2 * k + 1]);
        let told = |steps: std::ops::Range<usize>| -> String {
            steps
                .flat_map(|k| step(k).map(|v| format!(",{v}")))
                .collect()
        };
        let moved = |k: usize, i: usize, by: char| -> String {
            (0..k).map(|k| format!("{by}{}", step(k)[i])).collect()
        };
        let chain = |n: usize| match n {
            1 => "V".to_string(),
            n => format!("C{n}"),
        };
        for n in (2..=LINKS).filter(|&n| links[n]) {
            let front = n - n / 2;
            rules.push(format!(
                "C{n}(q,x,y{}) --> Size(2,1,1) \
                 Split(X){{1:{}(q,x-split.i,y{})|1:{}(q{},x-split.i{},y{}{})}}",
                told(0..n),
                chain(front),
                told(0..front),
                chain(n / 2),
                ["", "", "+.08", "+.16", "", "", ""][n],
                moved(front, 0, '+'),
                moved(front, 1, '+'),
                told(front..n),
            ));
            if self.mirrored[n] {
                let back: String = (0..n)
                    .rev()
                    .map(|k| format!(",{},-{}", step(k)[0], step(k)[1]))
                    .collect();
                rules.push(format!(
                    "D{n}(q,x,y,z{}) --> Size(2,1,1) \
                     Split(X){{1:C{n}(q,x-split.i,y{})|1:C{n}(q+.24,z-split.i{},y{}{back})}}",
                    told(0..n),
                    told(0..n),
                    moved(n, 0, '-'),
                    moved(n, 1, '+'),
                ));
            }
        }
        let cases: Vec<String> = self
            .sections
            .iter()
            .enumerate()
            .map(|(q, (slot, section))| {
                let when = match q + 1 == self.sections.len() {
                    true if q == 0 => String::new(),
                    true => "else: ".to_string(),
                    false => format!("when(q<{}): ", q + 1),
                };
                format!("{when}Mat(\"{slot}\") {section})")
            })
            .collect();
        if !cases.is_empty() {
            rules.push("V(q,x,y,a,b) --> W(q,x,y,a,b,sqrt(a*a+b*b),q%1*.015-.007)".to_string());
            rules.push(format!("W(q,x,y,a,b,l,e) --> {}", cases.join("|")));
            // A step may lead any way in its plane: the turn has two forms,
            // and each is sound where the other fails.
            rules.push(
                "K(x,y,a,b,l,z,w,d,o,s,r) --> Translate(x-split.i,y,z) \
                 Rotate((b<0)*-a+(b>=0)*(l+b),0,0,(b<0)*(l-b)-(b>=0)*a) Rotate(1,0,r,0) \
                 Translate(s*w/2,-o,0) J(w,l+2*o,d,abs(x*37+y*53)%1)"
                    .to_string(),
            );
            if cases.iter().any(|case| case.contains("R(")) {
                rules.push("R(x,y,a,b,l,z,w) --> K(x,y,a,b,l,z,w,w,w*.22,0,.414)".to_string());
            }
            rules.push("J(w,l,d,j) --> Fe(w-j*min(.008,w/12),l,d)".to_string());
        }
        let bars = |page: &&Page| matches!(page.of, Bit::Strut { .. });
        if self.pages.iter().any(|page| bars(&page)) {
            rules.push(
                "H(x,y,z,a,b,c,w,d,r,t) --> Translate(x-split.i,y,z) \
                 Rotate(sqrt(a*a+b*b+c*c)+b,c,0,-a) Rotate(1,0,r,0) Taper(t) \
                 F(w,sqrt(a*a+b*b+c*c),d)"
                    .to_string(),
            );
        }
        if self.pages.iter().any(|page| bars(&page)) || !cases.is_empty() {
            rules.extend(ends("F", Mesh::Bar, "0"));
        }
        for &mesh in &self.meshes {
            let m = mesh.letter();
            rules.push(format!(
                "B{m}(x,y,z,w,i,j,k,a,l,b,t) --> Translate(x-split.i,y,z) Rotate(w,i,j,k) \
                 Taper(t) E{m}(a,l,b)"
            ));
            rules.extend(ends(&format!("E{m}"), mesh, "-l/2"));
        }
        // What is called from a split cannot say its coat there.
        let mut said: Vec<&str> = Vec::new();
        for page in self.pages.iter().filter(|page| !page.shared) {
            if !said.contains(&page.text.as_str()) {
                said.push(&page.text);
                let args = match page.of {
                    Bit::Strut { .. } => "x,y,z,a,b,c,w,d,r,t",
                    _ => "x,y,z,w,i,j,k,a,l,b,t",
                };
                let args = [args.to_string()];
                rules.push(format!("{} --> {}", page.whole(&args), page.bare(&args)));
            }
        }
        rules
    }
}

/// What every box ends with, its coat named on the way here. Its faces draw back by a hair that
/// differs from one box to the next, so that no two that cross lie in one
/// plane; a solid one keeps its size.
fn ends(name: &str, mesh: Mesh, up: &str) -> Vec<String> {
    let end = |name: String| {
        format!(
            "{name}(a,l,b) --> Translate(-a/2,{up},-b/2) Size(a,l,b) I(\"{}\")",
            mesh.name()
        )
    };
    if mesh == Mesh::Solid {
        return vec![end(name.to_string())];
    }
    let less = |v: &str| format!("{v}-split.i%5*min(.0025,{v}/25)");
    let long = if up == "0" {
        "l".to_string()
    } else {
        less("l")
    };
    vec![
        format!(
            "{name}(a,l,b) --> {name}e({},{long},{})",
            less("a"),
            less("b")
        ),
        end(format!("{name}e")),
    ]
}
