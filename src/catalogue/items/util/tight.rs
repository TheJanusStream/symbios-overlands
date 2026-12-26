//! The same drawing in fewer bytes (#972). What a smith or a
//! [`book`](super::book) writes is a grammar of one rule a line, and most of
//! its bytes are numbers said again and again: thirty balusters each call
//! their rule with the size all thirty have. [`tight`] rewrites such a
//! grammar and draws what it drew:
//!
//! - a turn is three numbers instead of four, for a turn need not be of unit
//!   length: all four are divided by the first;
//! - an argument that many calls of a rule share is written into a rule of
//!   their own, wherever that is shorter;
//! - a rule that only names another, or is called once, is written where it
//!   is called;
//! - what is all of one coat is painted as a whole, so that the same knob in
//!   gold and in white is one knob;
//! - a list within a list is thin already and does not say so again;
//! - names are one letter or two, the shortest for what is called most.
//!
//! A grammar in any other form is left as it is.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use crate::pds::{Generator, GeneratorKind};

use super::book::{decimal, words};

/// How a list lays its drawings one over the other, with nothing before it.
pub(super) const LIST: &str = "Size(1,1,.0001)Split(Z)";
/// How a book lays its pages and what is on them: a metre apart, for each to
/// step back as many.
const APART: &str = ",1,1)Split(X)";
const BACK: [&str; 2] = ["Translate(x-split.i,y,z)", "Translate(-n,0,0)"];
/// The most calls in one list, under the parser's own limit.
const LISTED: usize = 240;
/// What is left out of a rule once its numbers are known.
const IDLE: [&str; 3] = ["Translate(0,0,0)", "Translate(-0,0,0)", "Rotate(1,0,0,0)"];

#[derive(Clone, Copy)]
struct Call<'a> {
    /// A list's `~1:`, or nothing.
    share: &'a str,
    rule: usize,
    /// Its arguments: where they start in [`Rules::given`], and how many.
    given: (u32, u32),
}

/// A rule is what it does, and then what it calls.
#[derive(Clone)]
struct Rule<'a> {
    takes: Vec<&'a str>,
    does: String,
    calls: Vec<Call<'a>>,
    list: bool,
}

/// One call: the rule it stands in, and the how manieth it is there.
#[derive(Clone, Copy)]
struct Place {
    by: usize,
    nth: usize,
}

struct Rules<'a> {
    /// The first is the root; what is no longer called is `None`.
    all: Vec<Option<Rule<'a>>>,
    /// The arguments of every call, each a number out of `numbers`. A call
    /// that is given others has them written at the end.
    given: Vec<u32>,
    numbers: Vec<Cow<'a, str>>,
    known: Known<Cow<'a, str>, u32>,
}

/// A map whose keys are a grammar's own words, which nobody chose to be slow
/// to look up.
pub(super) type Known<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;

/// `part` with its rules tightened, if it is a drawing with nothing solid,
/// and with those of everything that hangs on it.
pub(in crate::catalogue::items) fn tight(mut part: Generator) -> Generator {
    if let GeneratorKind::Shape {
        grammar_source,
        solid_meshes,
        round_meshes,
        root_rule,
        ..
    } = &mut part.kind
        && solid_meshes[..] == ["None"]
        && root_rule == "Lot"
        && let Some(short) = tightened(grammar_source)
    {
        *grammar_source = lettered(short, round_meshes);
    }
    part.children = part.children.into_iter().map(tight).collect();
    part
}

/// `source` with a letter for each mesh, as `round` then has it too.
fn lettered(mut source: String, round: &mut [String]) -> String {
    const DRAWN: &str = "I(\"";
    let mut names: Vec<String> = Vec::new();
    for text in source.split(DRAWN).skip(1) {
        let name = text.split('"').next().unwrap_or_default();
        if !names.iter().any(|known| known == name) {
            names.push(name.to_string());
        }
    }
    for (name, letter) in names.iter().zip('a'..='z') {
        source = source.replace(&format!("I(\"{name}\")"), &format!("I(\"{letter}\")"));
        for round in round.iter_mut().filter(|round| *round == name) {
            *round = letter.to_string();
        }
    }
    source
}

/// The rules of `source` in fewer bytes; `None` where they are not of the
/// form a smith writes.
pub(super) fn tightened(source: &str) -> Option<String> {
    let close = source.replace(' ', "");
    let mut rules = Rules::read(&close)?;
    rules.turns();
    rules.dyed();
    while rules.same() {}
    rules.unnamed();
    rules.shared();
    rules.once();
    rules.thin();
    rules.steps();
    let short = rules.written();
    (short.len() < source.len()).then_some(short)
}

/// `text` with the words of `with` in place of those of `names`.
fn said(text: &str, names: &[&str], with: &[&str]) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    // What is not in `out` yet, up to the word that is read.
    let (mut from, mut at) = (0, 0);
    let mut before = "";
    for word in words(text) {
        let next = at + word.len();
        if let Some(known) = names.iter().position(|name| *name == word)
            && before != "."
        {
            out.push_str(&text[from..at]);
            out.push_str(with[known]);
            from = next;
        }
        before = word;
        at = next;
    }
    out.push_str(&text[from..]);
    // All of them end alike.
    if out.contains(",0,0)") {
        for idle in IDLE {
            out = out.replace(idle, "");
        }
    }
    out
}

/// A name and what is in the brackets after it.
fn call(text: &str) -> Option<(&str, Option<&str>)> {
    match text.split_once('(') {
        Some((name, given)) => Some((name, Some(given.strip_suffix(')')?))),
        None => Some((text, None)),
    }
}

/// What the commas in `given` part.
fn parted(given: Option<&str>) -> impl Iterator<Item = &str> {
    let mut rest = given;
    std::iter::from_fn(move || {
        let all = rest?;
        let comma = all.bytes().position(|c| c == b',');
        rest = comma.map(|comma| &all[comma + 1..]);
        Some(&all[..comma.unwrap_or(all.len())])
    })
}

/// `v` as a part of a turn whose first number is 1.
fn slant(v: f64) -> String {
    let places = match v.abs() {
        v if v < 3.0 => 4,
        v if v < 30.0 => 3,
        v if v < 300.0 => 2,
        _ => 0,
    };
    written(v, places)
}

/// `v` with that many places, less what need not be said.
fn written(v: f64, places: usize) -> String {
    let mut out = String::new();
    decimal(&mut out, v, places, true);
    out
}

/// Two parts of a step as one.
fn sum(a: &str, b: &str) -> String {
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(a), Ok(b)) => written(a + b, 4),
        (Ok(0.0), _) => b.to_string(),
        (_, Ok(0.0)) => a.to_string(),
        _ if b.starts_with('-') => format!("{a}{b}"),
        _ => format!("{a}+{b}"),
    }
}

/// A text's or a rule's own number, twice over: no two of a grammar's few
/// hundred rules have one by chance.
struct Mark([u64; 2]);

impl Default for Mark {
    fn default() -> Self {
        Self([0x243F_6A88_85A3_08D3, 0x1319_8A2E_0370_7344])
    }
}

impl Mark {
    fn count(&mut self, v: u64) {
        let [a, b] = self.0;
        let mixed = |a: u64, by: u64| {
            let all = u128::from(a ^ v) * u128::from(by);
            (all as u64) ^ (all >> 64) as u64
        };
        self.0 = [
            mixed(a, 0x9E37_79B9_7F4A_7C15).wrapping_add(b),
            mixed(b, 0xD6E8_FEB8_6659_FD93).wrapping_add(a.rotate_left(23)),
        ];
    }

    fn text(&mut self, text: &str) {
        self.count(text.len() as u64);
        eights(text.as_bytes(), |v| self.count(v));
    }
}

/// `text` eight bytes at a time.
#[inline]
fn eights(text: &[u8], mut each: impl FnMut(u64)) {
    let (all, rest) = text.as_chunks::<8>();
    for some in all {
        each(u64::from_le_bytes(*some));
    }
    if !rest.is_empty() {
        each(rest.iter().fold(0, |all, byte| all << 8 | u64::from(*byte)));
    }
}

/// Finds a word's place in a [`Known`]; the words themselves are compared.
#[derive(Default)]
pub(super) struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, text: &[u8]) {
        eights(text, |v| self.write_u64(v));
    }

    fn write_u8(&mut self, v: u8) {
        self.write_u64(v.into());
    }

    fn write_u32(&mut self, v: u32) {
        self.write_u64(v.into());
    }

    fn write_u64(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517C_C1B7_2722_0A95);
    }

    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
}

/// How many bytes a head's or a call's brackets take with `n` arguments of a
/// letter each.
fn head(n: usize) -> i64 {
    if n > 0 { 2 * n as i64 + 1 } else { 0 }
}

/// Which of its arguments the calls of one rule share: a search for the set
/// of them that saves most as a rule of its own, that keeps what it learned
/// when the calls it found are gone. Fewer calls never save more, so what a
/// set saved once is the most it will ever.
struct Sharing {
    /// How many arguments the rule takes, and how many calls are left.
    n: usize,
    calls: usize,
    /// Each call's arguments: a mark for each, so that a set of them is
    /// their sum, and how long it is said, with its comma.
    marks: Vec<u64>,
    long: Vec<i64>,
    /// Which arguments of each call another one says as well: only in a set
    /// of those can it be like another.
    twice: Vec<u32>,
    /// The longest that two calls say each argument alike.
    longest: Vec<i64>,
    /// The rule's text once more, less the arguments' names.
    body: i64,
    /// The arguments that are parts of a turn.
    turn: u32,
    /// For each set the most calls that can be alike in it.
    alike: Vec<u32>,
    /// The most that each set can save, for those that can save anything.
    open: BinaryHeap<(i64, Reverse<u32>)>,
    /// Scratch: the calls that are alike by the sum of their marks, how many
    /// there are and the first of them.
    found: Vec<(u64, u32, u32)>,
}

/// Where to look for `mark` first in a table with room for twice as many.
fn slot(mark: u64, found: &[(u64, u32, u32)]) -> usize {
    (mark >> 32) as usize & (found.len() - 1)
}

/// Leaves out of `all`, `n` to a call, the calls that `gone` says are.
fn left<T: Copy>(all: &mut Vec<T>, n: usize, gone: &[bool]) {
    let mut to = 0;
    for at in (0..gone.len()).filter(|&at| !gone[at]) {
        all.copy_within(at * n..(at + 1) * n, to * n);
        to += 1;
    }
    all.truncate(to * n);
}

/// `calls` of `n` arguments each without those that are `known`.
fn without(calls: &[u32], n: usize, known: impl Fn(usize) -> bool) -> Vec<u32> {
    let all = calls.iter().enumerate();
    all.filter(|(at, _)| !known(at % n))
        .map(|(_, id)| *id)
        .collect()
}

impl Sharing {
    fn of(rules: &Rules, rule: &Rule, calls: &[u32]) -> Self {
        let n = rule.takes.len();
        let words = |call: &Call| 8 + 5 * i64::from(call.given.1);
        let turn = |i: &usize| ["p", "q", "r"].contains(&rule.takes[*i]);
        let mark = |(i, id): (usize, &u32)| {
            let seed = (i as u64 + 1) << 32 | u64::from(*id);
            let seed = (seed ^ seed >> 29).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            (seed ^ seed >> 32).wrapping_mul(0x94D0_49BB_1331_11EB)
        };
        let long = |id: &u32| rules.numbers[*id as usize].len() as i64 + 1;
        let mut new = Self {
            n,
            calls: calls.len() / n,
            marks: (calls.chunks_exact(n))
                .flat_map(|given| given.iter().enumerate().map(mark))
                .collect(),
            long: calls.iter().map(long).collect(),
            twice: vec![0; calls.len() / n],
            longest: vec![0; n],
            body: rule.does.len() as i64 + rule.calls.iter().map(words).sum::<i64>() + 6,
            turn: (0..n).filter(turn).map(|i| 1 << i).sum(),
            alike: Vec::new(),
            open: BinaryHeap::new(),
            found: Vec::new(),
        };
        new.opened();
        new
    }

    /// What a set of arguments saves that `alike` calls say in `said` bytes.
    fn saves(&self, set: u32, alike: u32, said: i64) -> i64 {
        let known = set.count_ones();
        let open = self.n - known as usize;
        let new = self.body + head(open) + said - 2 * i64::from(known);
        i64::from(alike) * (said + i64::from(open == 0)) - new
    }

    /// Whether a turn is shared whole, or but for the one number it has.
    fn whole(&self, set: u32) -> bool {
        self.n <= 6 || (set & self.turn).count_ones() != 1
    }

    /// The first bound of every set.
    fn opened(&mut self) {
        let mut open = Vec::new();
        // The arguments that any two calls say alike.
        let mut any = 0;
        let mut singles = vec![0; self.n];
        for (i, single) in singles.iter_mut().enumerate() {
            *single = self.alike(i);
            if *single > 1 {
                any |= 1 << i;
            }
        }
        // Where no two are alike but in what all are, there is no other set.
        if any & !self.common() == 0 {
            return;
        }
        self.alike = vec![0; 1 << self.n];
        for (i, single) in singles.into_iter().enumerate() {
            self.alike[1 << i] = single;
        }
        let mut set = 0_u32;
        loop {
            set = set.wrapping_sub(any) & any;
            if set == 0 {
                break;
            }
            let (mut few, mut said, mut rest) = (u32::MAX, 0, set);
            while rest != 0 {
                let i = rest.trailing_zeros();
                rest &= rest - 1;
                said += self.longest[i as usize];
                let less = if set == 1 << i { set } else { set ^ 1 << i };
                few = few.min(self.alike[less as usize]);
            }
            self.alike[set as usize] = few;
            if few > 1 && self.whole(set) {
                let most = self.saves(set, few, said);
                if most > 0 {
                    open.push((most, Reverse(set)));
                }
            }
        }
        self.open = open.into();
    }

    /// How many calls are alike in argument `i`, at most.
    fn alike(&mut self, i: usize) -> u32 {
        let n = self.n;
        let mut most = 1;
        let mut long = 0;
        if self.calls > 12 {
            most = self.look(1 << i, |new, first, _, _| {
                long = long.max(new.long[first * n + i]);
            });
            for (at, twice) in self.twice.iter_mut().enumerate() {
                let mark = self.marks[at * n + i];
                let mut slot = slot(mark, &self.found);
                while self.found[slot].0 != mark {
                    slot = (slot + 1) & (self.found.len() - 1);
                }
                *twice |= u32::from(self.found[slot].1 > 1) << i;
            }
        } else {
            for at in 0..self.calls {
                let mut alike = 1;
                for other in at + 1..self.calls {
                    if self.marks[other * n + i] == self.marks[at * n + i] {
                        alike += 1;
                        self.twice[other] |= 1 << i;
                    }
                }
                if alike > 1 {
                    self.twice[at] |= 1 << i;
                    long = long.max(self.long[at * n + i]);
                }
                most = most.max(alike);
            }
        }
        self.longest[i] = long;
        most
    }

    /// The arguments that all calls say alike.
    fn common(&self) -> u32 {
        let same = |i: &usize| {
            let mut all = self.marks.iter().skip(*i).step_by(self.n);
            let first = all.next();
            all.all(|mark| Some(mark) == first)
        };
        (0..self.n).filter(same).map(|i| 1 << i).sum()
    }

    /// Tells `each` of the calls that are alike in `set`, if there are two or
    /// more: the first of them, how many and their mark. The most there are.
    fn look(&mut self, set: u32, mut each: impl FnMut(&mut Self, usize, u32, u64)) -> u32 {
        let room = (2 * self.calls).next_power_of_two();
        let mut found = std::mem::take(&mut self.found);
        found.clear();
        found.resize(room, (0, 0, 0));
        // An argument by itself is what tells which are said twice.
        let all = set.count_ones() == 1;
        for (at, marks) in self.marks.chunks_exact(self.n).enumerate() {
            if !all && set & !self.twice[at] != 0 {
                continue;
            }
            let (mut mark, mut rest) = (0_u64, set);
            while rest != 0 {
                mark = mark.wrapping_add(marks[rest.trailing_zeros() as usize]);
                rest &= rest - 1;
            }
            let mut slot = slot(mark, &found);
            loop {
                let one = &mut found[slot];
                if one.1 == 0 {
                    *one = (mark, 1, at as u32);
                    break;
                }
                if one.0 == mark {
                    one.1 += 1;
                    break;
                }
                slot = (slot + 1) & (room - 1);
            }
        }
        let mut most = 0;
        for &(mark, alike, first) in &found {
            most = most.max(alike);
            if alike > 1 {
                each(self, first as usize, alike, mark);
            }
        }
        self.found = found;
        most
    }

    /// Which arguments to write into a rule of its own, as bits, with one of
    /// the calls that have them, and whether all have: what saves most. Of
    /// two that save as much it is the lower set, and then the lower mark.
    fn best(&mut self) -> Option<(u32, usize, bool)> {
        let mut best = None;
        let mut most = 0;
        // What all calls share is best shared whole, and the rule itself is
        // no longer needed.
        let common = self.common();
        let whole = if self.whole(common) {
            common
        } else {
            common & !self.turn
        };
        if whole != 0 {
            let said = self.said(whole, 0);
            most = self.saves(whole, self.calls as u32, said) + self.body + head(self.n);
            best = Some((whole, 0, true));
        }
        // The rest from the top: what has to be looked at falls to what it
        // truly saves, until the best one stays where it is.
        while let Some(&(bound, Reverse(set))) = self.open.peek() {
            let better = |most: i64, best: &Option<(u32, usize, bool)>| {
                bound > most || bound == most && best.is_some_and(|best| set < best.0)
            };
            if !better(most, &best) {
                break;
            }
            self.open.pop();
            if set & !common == 0 {
                continue;
            }
            let (mut few, mut said, mut rest) = (self.alike[set as usize], 0, set);
            while rest != 0 {
                let i = rest.trailing_zeros();
                rest &= rest - 1;
                said += self.longest[i as usize];
                if set != 1 << i {
                    few = few.min(self.alike[(set ^ 1 << i) as usize]);
                }
            }
            if few < 2 {
                continue;
            }
            let now = self.saves(set, few, said);
            if now < bound {
                self.alike[set as usize] = few;
                if now > 0 {
                    self.open.push((now, Reverse(set)));
                }
                continue;
            }
            let mut top: Option<(i64, u64, usize)> = None;
            let alike = self.look(set, |new, first, alike, mark| {
                let gain = new.saves(set, alike, new.said(set, first));
                let above = |(most, least, _)| gain > most || gain == most && mark < least;
                if top.is_none_or(above) {
                    top = Some((gain, mark, first));
                }
            });
            self.alike[set as usize] = alike;
            let Some((gain, _, first)) = top.filter(|top| top.0 > 0) else {
                continue;
            };
            self.open.push((gain, Reverse(set)));
            if gain > most || gain == most && best.is_some_and(|best| set < best.0) {
                most = gain;
                best = Some((set, first, false));
            }
        }
        best
    }

    /// How long the call `at` says the arguments of `set`.
    fn said(&self, set: u32, at: usize) -> i64 {
        let long = &self.long[at * self.n..][..self.n];
        let within = |(i, long): (usize, &i64)| if set >> i & 1 == 1 { *long } else { 0 };
        long.iter().enumerate().map(within).sum()
    }

    /// Leaves out the calls that `gone` says are.
    fn without(&mut self, gone: &[bool]) {
        left(&mut self.marks, self.n, gone);
        left(&mut self.long, self.n, gone);
        left(&mut self.twice, 1, gone);
        self.calls -= gone.iter().filter(|gone| **gone).count();
    }
}

impl<'a> Rules<'a> {
    /// The rules of `source`, which has no spaces.
    fn read(source: &'a str) -> Option<Self> {
        let mut lines = Vec::new();
        for line in source.lines().filter(|line| !line.is_empty()) {
            let (head, body) = line.split_once("-->")?;
            let (name, takes) = call(head)?;
            lines.push((name, parted(takes).collect::<Vec<_>>(), body));
        }
        (lines.first()?.0 == "Lot").then_some(())?;
        let names: Known<&str, usize> = (lines.iter().enumerate())
            .map(|(at, line)| (line.0, at))
            .collect();
        let mut rules = Self {
            all: Vec::new(),
            given: Vec::new(),
            numbers: Vec::new(),
            known: Known::default(),
        };
        // Where a rule passes on exactly what it was given, by the rule it
        // calls.
        let mut passes = Vec::new();
        for (name, takes, body) in lines {
            let mut rule = Rule {
                takes,
                does: String::new(),
                calls: Vec::new(),
                list: false,
            };
            let mut passed = None;
            if let Some(list) = body.strip_suffix('}') {
                let (does, list) = list.split_once('{')?;
                rule.does = does.to_string();
                rule.list = true;
                for item in list.split('|') {
                    let (share, item) = item.split_at(item.find(':')? + 1);
                    let (to, given) = call(item)?;
                    rule.calls.push(Call {
                        share,
                        rule: *names.get(to)?,
                        given: rules.all_numbers(parted(given))?,
                    });
                }
            } else {
                // The last word outside of any bracket.
                let (mut deep, mut at, mut last) = (0, 0, 0);
                for word in words(body) {
                    match word {
                        "(" => deep += 1,
                        ")" => deep -= 1,
                        _ if deep == 0 => last = at,
                        _ => {}
                    }
                    at += word.len();
                }
                let (to, given) = call(&body[last..])?;
                let to = names.get(to);
                rule.does = body[..if to.is_some() { last } else { body.len() }].to_string();
                if let Some(&to) = to {
                    let given: Vec<&str> = parted(given).collect();
                    if !given.is_empty() && given == rule.takes {
                        passed = Some(to);
                    } else {
                        rule.calls.push(Call {
                            share: "",
                            rule: to,
                            given: rules.all_numbers(given.into_iter())?,
                        });
                    }
                }
            }
            // Two of a name would be two chances of one rule.
            (names[name] == rules.all.len()).then_some(())?;
            passes.push(passed);
            rules.all.push(Some(rule));
        }
        for at in 0..passes.len() {
            let mut next = passes[at];
            while let Some(to) = next {
                let does = rules.all[to].clone()?;
                let rule = rules.all[at].as_mut()?;
                (does.takes == rule.takes).then_some(())?;
                rule.does += &does.does;
                rule.calls = does.calls;
                rule.list = does.list;
                next = passes[to];
            }
        }
        rules.forget();
        rules.gathered()?;
        Some(rules)
    }

    /// Lays what a book lays apart as a list does, one over the other: only
    /// then may a call change its place among the others. `None` where a
    /// list is of neither kind.
    fn gathered(&mut self) -> Option<()> {
        const ONE: &str = "1:";
        let mut apart = vec![false; self.all.len()];
        for at in 0..self.all.len() {
            let Some(mut rule) = self.all[at].clone().filter(|rule| rule.list) else {
                continue;
            };
            if rule.does.ends_with(LIST) && rule.calls.iter().all(|call| call.share == "~1:") {
                continue;
            }
            let (before, wide) = rule.does.strip_suffix(APART)?.rsplit_once("Size(")?;
            (wide.parse().ok() == Some(rule.calls.len())).then_some(())?;
            rule.does = format!("{before}{LIST}");
            for (i, call) in rule.calls.iter_mut().enumerate() {
                (call.share == ONE).then_some(())?;
                call.share = "~1:";
                apart[call.rule] = true;
                // A page is told how far to step back.
                if self.all[call.rule].as_ref()?.takes == ["n"] {
                    let given = self.given_to(call).first()?;
                    let back: f64 = self.numbers[*given as usize].parse().ok()?;
                    (back == i as f64).then_some(())?;
                    call.given.1 = 0;
                }
            }
            self.all[at] = Some(rule);
        }
        for rule in (self.all.iter_mut().zip(&apart))
            .filter_map(|(rule, apart)| rule.as_mut().filter(|_| *apart))
        {
            let [counted, told] = BACK;
            if rule.does.starts_with(counted) {
                rule.does = rule.does.replacen("x-split.i", "x", 1);
            } else {
                rule.does = rule.does.strip_prefix(told)?.to_string();
                rule.takes.clear();
            }
        }
        // Everything is where its numbers say, and nobody was told of a step
        // that is no longer there.
        let sound = |rule: &Rule| {
            let calls = (rule.calls.iter()).all(|call| {
                let to = self.all[call.rule].as_ref();
                to.is_some_and(|to| to.takes.len() == call.given.1 as usize)
            });
            calls && !rule.does.contains("split.i")
        };
        self.rules().all(sound).then_some(())
    }

    fn number(&mut self, text: Cow<'a, str>) -> u32 {
        let next = self.numbers.len() as u32;
        match self.known.entry(text) {
            Entry::Occupied(known) => *known.get(),
            Entry::Vacant(new) => {
                self.numbers.push(new.key().clone());
                *new.insert(next)
            }
        }
    }

    /// `given` as numbers, each written as short as it goes.
    fn all_numbers(&mut self, given: impl Iterator<Item = &'a str>) -> Option<(u32, u32)> {
        let from = self.given.len();
        for text in given {
            // What is known already is a number.
            let known = self.known.get(text).copied();
            let id = match known {
                Some(id) => id,
                None => {
                    text.parse::<f64>().ok()?;
                    let short = match text.split_once("0.") {
                        Some(("", _)) => Cow::Borrowed(&text[1..]),
                        Some(("-", rest)) => Cow::Owned(format!("-.{rest}")),
                        _ => Cow::Borrowed(text),
                    };
                    self.number(short)
                }
            };
            self.given.push(id);
        }
        Some((from as u32, (self.given.len() - from) as u32))
    }

    /// The arguments of `call`.
    fn given_to(&self, call: &Call) -> &[u32] {
        let (from, n) = call.given;
        &self.given[from as usize..][..n as usize]
    }

    /// `given` as a call's arguments.
    fn give(&mut self, given: impl IntoIterator<Item = u32>) -> (u32, u32) {
        let from = self.given.len();
        self.given.extend(given);
        (from as u32, (self.given.len() - from) as u32)
    }

    fn rules(&self) -> impl Iterator<Item = &Rule<'a>> {
        self.all.iter().flatten()
    }

    /// Where each rule is called: the rule that does, and which of its calls
    /// it is, in the order they stand in.
    fn callers(&self) -> Vec<Vec<Place>> {
        let mut callers = vec![Vec::new(); self.all.len()];
        for (by, rule) in self.all.iter().enumerate() {
            let calls = rule.iter().flat_map(|rule| &rule.calls);
            for (nth, call) in calls.enumerate() {
                callers[call.rule].push(Place { by, nth });
            }
        }
        callers
    }

    fn call(&mut self, place: Place) -> &mut Call<'a> {
        let rule = self.all[place.by].as_mut().expect("a rule that calls");
        &mut rule.calls[place.nth]
    }

    /// Leaves out every rule that nobody calls.
    fn forget(&mut self) {
        let mut seen = vec![false; self.all.len()];
        let mut next = vec![0];
        while let Some(at) = next.pop() {
            if !std::mem::replace(&mut seen[at], true)
                && let Some(rule) = &self.all[at]
            {
                next.extend(rule.calls.iter().map(|call| call.rule));
            }
        }
        for (rule, seen) in self.all.iter_mut().zip(seen) {
            if !seen {
                *rule = None;
            }
        }
    }

    /// Three numbers to a turn instead of four.
    fn turns(&mut self) {
        let callers = self.callers();
        // What was worked out once: one turn is said by many.
        let mut slants: Known<(u32, u32), u32> = Known::default();
        for (at, callers) in callers.iter().enumerate() {
            let Some(rule) = &mut self.all[at] else {
                continue;
            };
            let Some(w) = rule.takes.iter().position(|word| *word == "w") else {
                continue;
            };
            let turns = [
                ("Rotate(w,p,q,r)", "Rotate(1,p,q,r)", &["p", "q", "r"][..]),
                ("Rotate(w,0,0,k)", "Rotate(1,0,0,k)", &["k"]),
            ];
            let turn = turns.iter().find(|turn| rule.does.contains(turn.0));
            let Some((four, three, others)) = turn else {
                continue;
            };
            rule.does = rule.does.replace(four, three);
            let place = |word: &&str| rule.takes.iter().position(|takes| takes == word);
            let others: Vec<usize> = others.iter().filter_map(place).collect();
            rule.takes.remove(w);
            for &caller in callers {
                let call = *self.call(caller);
                // Another rule may be given the very same.
                let from = self.given.len();
                let (old, n) = (call.given.0 as usize, call.given.1);
                self.given.extend_from_within(old..old + n as usize);
                let by = self.given[from + w];
                for &other in &others {
                    let pair = (self.given[from + other], by);
                    self.given[from + other] = match slants.get(&pair) {
                        Some(&known) => known,
                        None => {
                            let value =
                                |id: u32| self.numbers[id as usize].parse::<f64>().unwrap_or(0.0);
                            let by = value(by);
                            let by = if by.abs() < 1.0e-4 { 1.0e-4 } else { by };
                            let share = self.number(slant(value(pair.0) / by).into());
                            slants.insert(pair, share);
                            share
                        }
                    };
                }
                self.given.remove(from + w);
                self.call(caller).given = (from as u32, n - 1);
            }
        }
    }

    /// Calls what a rule names where the rule itself does nothing, and draws
    /// a list's list where the list is.
    fn unnamed(&mut self) {
        let named = |rule: &Rule| {
            let bare = rule.does.is_empty() || rule.list && rule.does == LIST;
            bare && rule.takes.is_empty() && rule.calls.len() == 1
        };
        // What each of them names: calling that instead changes no rule into
        // one of them.
        let mut names: Vec<Option<Call>> = vec![None; self.all.len()];
        let mut any = false;
        for (rule, names) in self.all.iter_mut().zip(&mut names).skip(1) {
            if rule.as_ref().is_some_and(named) {
                *names = rule.take().map(|mut rule| rule.calls.remove(0));
                any = true;
            }
        }
        if !any {
            return;
        }
        for call in self.all.iter_mut().flatten().flat_map(|r| &mut r.calls) {
            let Some(mut to) = names[call.rule].as_ref() else {
                continue;
            };
            while let Some(next) = names[to.rule].as_ref() {
                to = next;
            }
            call.rule = to.rule;
            call.given = to.given;
        }
    }

    /// Rules of their own for the calls of every rule that share arguments.
    /// The new ones stand at the end and get their turn.
    fn shared(&mut self) {
        let mut callers = self.callers();
        let mut at = 0;
        while at < self.all.len() {
            let own = std::mem::take(&mut callers[at]);
            self.shared_of(at, own, &mut callers);
            at += 1;
        }
    }

    /// The same for rule `at`, which is called at `places`.
    fn shared_of(&mut self, at: usize, mut places: Vec<Place>, callers: &mut Vec<Vec<Place>>) {
        let Some(mut rule) = self.all[at].take() else {
            return;
        };
        // The arguments of all its calls, one after the other.
        let mut calls: Vec<u32> = Vec::with_capacity(places.len() * rule.takes.len());
        for &place in &places {
            let call = *self.call(place);
            calls.extend(self.given_to(&call));
        }
        let mut n = rule.takes.len();
        let mut sharing = None;
        while n > 0 && !calls.is_empty() {
            // Two arguments that are always the same are one.
            let twins = (0..n)
                .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
                .filter(|_| calls.len() > n)
                .find(|&(i, j)| calls.chunks_exact(n).all(|given| given[i] == given[j]));
            if let Some((i, j)) = twins {
                let one = rule.takes[i];
                let two = rule.takes.remove(j);
                rule.does = said(&rule.does, &[two], &[one]);
                calls = without(&calls, n, |i| i == j);
                n -= 1;
                sharing = None;
                continue;
            }
            let search = sharing.get_or_insert_with(|| Sharing::of(self, &rule, &calls));
            let Some((set, one, all)) = search.best() else {
                break;
            };
            let known = |i: usize| set >> i & 1 == 1;
            let one = calls[one * n..][..n].to_vec();
            let names: Vec<&str> = (0..n)
                .filter(|&i| known(i))
                .map(|i| rule.takes[i])
                .collect();
            let with: Vec<&str> = (0..n)
                .filter(|&i| known(i))
                .map(|i| &*self.numbers[one[i] as usize])
                .collect();
            let does = said(&rule.does, &names, &with);
            let takes: Vec<&str> = (0..n)
                .filter(|&i| !known(i))
                .map(|i| rule.takes[i])
                .collect();
            if all {
                calls = without(&calls, n, known);
                n = takes.len();
                rule.does = does;
                rule.takes = takes;
                sharing = None;
                continue;
            }
            let to = self.all.len();
            let like: Vec<bool> = (calls.chunks_exact(n))
                .map(|given| (0..n).all(|i| !known(i) || given[i] == one[i]))
                .collect();
            let mut moved = Vec::new();
            for ((given, &place), _) in
                (calls.chunks_exact(n).zip(&places).zip(&like)).filter(|(_, like)| **like)
            {
                let given = self.give((0..n).filter(|&i| !known(i)).map(|i| given[i]));
                let call = self.call(place);
                call.rule = to;
                call.given = given;
                moved.push(place);
            }
            callers.push(moved);
            for (nth, call) in rule.calls.iter().enumerate() {
                callers[call.rule].push(Place { by: to, nth });
            }
            self.all.push(Some(Rule {
                takes,
                does,
                calls: rule.calls.clone(),
                list: rule.list,
            }));
            left(&mut calls, n, &like);
            left(&mut places, 1, &like);
            search.without(&like);
        }
        for (i, place) in places.into_iter().enumerate() {
            let given = self.give(calls[i * n..][..n].iter().copied());
            self.call(place).given = given;
        }
        self.all[at] = Some(rule);
    }

    /// Paints whole drawings instead of every box in them. What is of many
    /// coats draws those of one coat together.
    fn dyed(&mut self) {
        // The coat of all that a rule draws, if it is one.
        let mut coats: Vec<Option<Option<String>>> = vec![None; self.all.len()];
        fn coat_of(
            all: &[Option<Rule>],
            coats: &mut Vec<Option<Option<String>>>,
            at: usize,
            deep: usize,
        ) -> Option<Option<String>> {
            if let Some(known) = &coats[at] {
                return Some(known.clone());
            }
            let rule = all[at].as_ref().filter(|_| deep < 60)?;
            let own: Vec<&str> = rule.does.split("Mat(\"").skip(1).collect();
            let mut coat = None;
            if rule.calls.is_empty() {
                // One coat to a box, or nothing here is as a smith writes it.
                let [own] = own[..] else {
                    return None;
                };
                coat = own.split_once("\")").map(|(name, _)| name.to_string());
                coat.as_ref()?;
            } else if !own.is_empty() {
                return None;
            }
            let mut one = true;
            for call in &rule.calls {
                let next = coat_of(all, coats, call.rule, deep + 1)?;
                one &= next.is_some() && (coat.is_none() || coat == next);
                coat = coat.or(next);
            }
            let coat = coat.filter(|_| one);
            coats[at] = Some(coat.clone());
            Some(coat)
        }
        let Some(whole) = coat_of(&self.all, &mut coats, 0, 0) else {
            return;
        };
        let paint = |coat: &str| format!("Mat(\"{coat}\")");
        let coats: Vec<Option<String>> = coats.into_iter().map(Option::flatten).collect();
        for at in 0..coats.len() {
            let Some(rule) = self.all[at].as_mut() else {
                continue;
            };
            if let Some(coat) = &coats[at] {
                rule.does = rule.does.replace(&paint(coat), "");
                continue;
            }
            if !rule.list {
                continue;
            }
            let mut by_coat: BTreeMap<&str, Vec<Call>> = BTreeMap::new();
            let mut mixed = Vec::new();
            for call in std::mem::take(&mut rule.calls) {
                match &coats[call.rule] {
                    Some(coat) => by_coat.entry(coat).or_default().push(call),
                    None => mixed.push(call),
                }
            }
            for (coat, mut calls) in by_coat {
                let own = self.all.len();
                let list = calls.len() > 1;
                if !list {
                    calls[0].share = "";
                }
                self.all.push(Some(Rule {
                    takes: Vec::new(),
                    does: paint(coat) + if list { LIST } else { "" },
                    calls,
                    list,
                }));
                mixed.push(Call {
                    share: "~1:",
                    rule: own,
                    given: (0, 0),
                });
            }
            self.all[at].as_mut().expect("just seen").calls = mixed;
        }
        if let (Some(coat), Some(root)) = (whole, &mut self.all[0]) {
            root.does.insert_str(0, &paint(&coat));
        }
    }

    /// Keeps one of two rules that say the same; whether there were any.
    fn same(&mut self) -> bool {
        // The rule that is called in place of each.
        let mut kept: Vec<usize> = (0..self.all.len()).collect();
        let mut done = false;
        let mut same: Known<[u64; 2], usize> = Known::default();
        for at in 1..self.all.len() {
            let Some(rule) = &self.all[at] else {
                continue;
            };
            let mut says = Mark::default();
            for word in &rule.takes {
                says.text(word);
            }
            says.text(&rule.does);
            says.count(rule.list.into());
            for call in &rule.calls {
                says.text(call.share);
                says.count(kept[call.rule] as u64);
                let given = self.given_to(call);
                says.count(given.len() as u64);
                given.iter().for_each(|&id| says.count(id.into()));
            }
            match same.entry(says.0) {
                Entry::Occupied(first) => {
                    kept[at] = *first.get();
                    self.all[at] = None;
                    done = true;
                }
                Entry::Vacant(new) => {
                    new.insert(at);
                }
            }
        }
        if done {
            for call in self.all.iter_mut().flatten().flat_map(|r| &mut r.calls) {
                call.rule = kept[call.rule];
            }
        }
        done
    }

    /// Writes what is called once where it is called, and keeps one of two
    /// rules that say the same.
    fn once(&mut self) {
        loop {
            self.unnamed();
            let mut done = self.same();
            let mut called = vec![0; self.all.len()];
            for call in self.rules().flat_map(|rule| &rule.calls) {
                called[call.rule] += 1;
            }
            let mut forgotten = false;
            for at in 0..self.all.len() {
                let Some(mut rule) = self.all[at].take() else {
                    continue;
                };
                if !rule.list && rule.calls.len() == 1 && called[rule.calls[0].rule] == 1 {
                    let call = rule.calls.remove(0);
                    let to = self.all[call.rule].take().expect("a rule that is called");
                    let with: Vec<&str> = (self.given_to(&call).iter())
                        .map(|&id| &*self.numbers[id as usize])
                        .collect();
                    rule.does += &said(&to.does, &to.takes, &with);
                    rule.calls = to.calls;
                    rule.list = to.list;
                    done = true;
                } else if rule.list && rule.does.ends_with(LIST) {
                    let mut room = LISTED.saturating_sub(rule.calls.len());
                    let mut flat = Vec::new();
                    for (nth, call) in rule.calls.iter().enumerate() {
                        let to = self.all[call.rule].as_ref().expect("a rule that is called");
                        let plain = to.list && to.does == LIST && to.takes.is_empty();
                        if plain && called[call.rule] == 1 && to.calls.len() <= room {
                            room -= to.calls.len();
                            flat.push(nth);
                        }
                    }
                    if !flat.is_empty() {
                        done = true;
                        let mut flat = flat.into_iter().peekable();
                        for (nth, call) in std::mem::take(&mut rule.calls).into_iter().enumerate() {
                            if flat.next_if_eq(&nth).is_some() {
                                let to = self.all[call.rule].take();
                                rule.calls.extend(to.into_iter().flat_map(|to| to.calls));
                            } else {
                                rule.calls.push(call);
                            }
                        }
                        // Nobody calls those lists any more, and after the
                        // first time that is all there is to forget.
                        if !std::mem::replace(&mut forgotten, true) {
                            self.all[at] = Some(rule);
                            self.forget();
                            continue;
                        }
                    }
                }
                self.all[at] = Some(rule);
            }
            if !done {
                return;
            }
        }
    }

    /// One list thin enough to lay its drawings over each other makes every
    /// list in it as thin.
    fn thin(&mut self) {
        let sizes = |rule: &Rule, of: &str| rule.does.matches(of).count();
        let lists = |rule: &Rule| sizes(rule, LIST);
        let calling = |rule: &&Rule| !rule.calls.is_empty();
        let known = |rule: &Rule| sizes(rule, "Size(") == lists(rule);
        let root = self.rules().next().is_some_and(|root| lists(root) > 0);
        if !root || !self.rules().filter(calling).all(known) {
            return;
        }
        for (at, rule) in self.all.iter_mut().enumerate() {
            let Some(rule) = rule.as_mut().filter(|rule| !rule.calls.is_empty()) else {
                continue;
            };
            if at > 0 {
                rule.does = rule.does.replace(LIST, "Split(Z)");
            }
        }
    }

    /// Two steps in a row are one.
    fn steps(&mut self) {
        for rule in self.all.iter_mut().flatten() {
            let mut from = 0;
            while let Some(at) = rule.does[from..].find(")Translate(") {
                let next = from + at + ")Translate(".len();
                let one = rule.does[..from + at].rfind('(').map(|open| open + 1);
                let two = rule.does[next..].find(')').map(|close| next + close);
                let (Some(one), Some(two)) = (one, two) else {
                    break;
                };
                let step = rule.does[..one].ends_with("Translate(").then(|| {
                    let first = rule.does[one..from + at].split(',');
                    let sums = first.zip(rule.does[next..two].split(','));
                    sums.map(|(a, b)| sum(a, b)).collect::<Vec<_>>().join(",")
                });
                match step {
                    Some(step) => rule.does.replace_range(one..two, &step),
                    None => from = next,
                }
            }
        }
    }

    fn written(&self) -> String {
        let mut called = vec![0; self.all.len()];
        for call in self.rules().flat_map(|rule| &rule.calls) {
            called[call.rule] += 1;
        }
        let mut order: Vec<usize> = (1..self.all.len())
            .filter(|&at| self.all[at].is_some())
            .collect();
        order.sort_by_key(|&at| (std::cmp::Reverse(called[at]), at));
        // Never `I`, which draws a mesh.
        let letters = || ('A'..='Z').filter(|c| *c != 'I');
        let more = letters().flat_map(|a| ('0'..='9').map(move |b| format!("{a}{b}")));
        let rest = (0..).map(|n| format!("R{n}_"));
        let short = letters().map(String::from).chain(more).chain(rest);
        let mut names = vec!["Lot".to_string(); self.all.len()];
        for (at, name) in order.into_iter().zip(short) {
            names[at] = name;
        }
        let mut text = String::new();
        for (rule, name) in self.all.iter().zip(&names) {
            let Some(rule) = rule else {
                continue;
            };
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(name);
            if !rule.takes.is_empty() {
                text.push('(');
                text.push_str(&rule.takes.join(","));
                text.push(')');
            }
            text.push_str("-->");
            text.push_str(&rule.does);
            if rule.list {
                text.push('{');
            }
            for (nth, call) in rule.calls.iter().enumerate() {
                if nth > 0 {
                    text.push('|');
                }
                text.push_str(call.share);
                text.push_str(&names[call.rule]);
                for (nth, &id) in self.given_to(call).iter().enumerate() {
                    text.push(if nth == 0 { '(' } else { ',' });
                    text.push_str(&self.numbers[id as usize]);
                }
                if call.given.1 > 0 {
                    text.push(')');
                }
            }
            if rule.list {
                text.push('}');
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::ENTRIES;
    use bevy::math::DVec3;
    use symbios_shape::FaceProfile;

    /// What a drawing draws: each box by its coat, its eight corners and the
    /// line it is cut to.
    fn drawn(kind: &GeneratorKind) -> Vec<(String, [DVec3; 8], Vec<[f64; 2]>)> {
        let model = kind.shape_def().expect("a Shape").derive();
        let model = model.unwrap_or_else(|_| panic!("a drawing derives"));
        let each = model.terminals.iter().map(|one| {
            let of = |v: symbios_shape::Vec3| DVec3::new(v.x, v.y, v.z);
            let corner = |i: usize| {
                let share = |bit: usize| (i >> bit & 1) as f64;
                of(one.scope.world_point(share(0), share(1), share(2)))
            };
            let coat = one.material.as_ref().map(|coat| coat.id.clone());
            let cut = match &one.face_profile {
                FaceProfile::Polygon(line) => line.iter().map(|p| [p.x, p.y]).collect(),
                FaceProfile::Taper(by) => vec![[*by; 2]],
                _ => Vec::new(),
            };
            (coat.unwrap_or_default(), std::array::from_fn(corner), cut)
        });
        each.collect()
    }

    /// A tightened drawing of a rich piece is the same drawing in fewer
    /// bytes: as many boxes, each in its coat and within a few millimetres of
    /// where it was. A book whose pages are not of a form it knows stays word
    /// for word.
    #[test]
    fn a_tightened_drawing_draws_the_same() {
        const FAR: f64 = 0.006;
        let mut seen = 0;
        for slug in ["steampunk_monument", "steampunk_gateway"] {
            let entry = ENTRIES.iter().find(|entry| entry.slug() == slug);
            let mut nodes = vec![entry.expect(slug).build("")];
            while let Some(mut node) = nodes.pop() {
                nodes.append(&mut node.children);
                let before = node.kind.clone();
                let GeneratorKind::Shape { solid_meshes, .. } = &before else {
                    continue;
                };
                if solid_meshes[..] != ["None"] {
                    continue;
                }
                let after = tight(node).kind;
                let said = |kind: &GeneratorKind| match kind {
                    GeneratorKind::Shape { grammar_source, .. } => grammar_source.clone(),
                    _ => String::new(),
                };
                let [was, is] = [said(&before), said(&after)];
                if was == is {
                    continue;
                }
                assert!(is.len() < was.len(), "{slug}: no shorter");
                let [old, mut new] = [drawn(&before), drawn(&after)];
                assert_eq!(old.len(), new.len(), "{slug}");
                for (coat, corners, cut) in old {
                    let same = new.iter().position(|(other, at, line)| {
                        let near = |(a, b): (&DVec3, &DVec3)| a.distance(*b) < FAR;
                        *other == coat && *line == cut && corners.iter().zip(at).all(near)
                    });
                    let same = same.unwrap_or_else(|| panic!("{slug}: lost {coat} {corners:?}"));
                    new.swap_remove(same);
                }
                seen += 1;
            }
        }
        assert!(
            seen > 5,
            "only {seen} drawings of these pieces were tightened"
        );
    }

    /// What is not as a smith writes it stays as it is.
    #[test]
    fn a_grammar_by_hand_is_left_alone() {
        for source in [
            "Lot --> Extrude(3) Split(Y) { 1: Foot | ~1: Wall }\nFoot --> I(\"Wall\")",
            "House --> I(\"Wall\")",
            "",
        ] {
            assert_eq!(tightened(source), None, "{source}");
        }
    }
}
