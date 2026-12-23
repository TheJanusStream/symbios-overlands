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

use std::collections::{BTreeMap, HashMap};

use crate::pds::{Generator, GeneratorKind};

use super::book::words;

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

#[derive(Clone, PartialEq)]
struct Call {
    /// A list's `~1:`, or nothing.
    share: String,
    rule: usize,
    /// Each a number out of [`Rules::numbers`].
    given: Vec<u32>,
}

/// A rule is what it does, and then what it calls.
#[derive(Clone, PartialEq)]
struct Rule {
    takes: Vec<String>,
    does: String,
    calls: Vec<Call>,
    list: bool,
}

struct Rules {
    /// The first is the root; what is no longer called is `None`.
    all: Vec<Option<Rule>>,
    numbers: Vec<String>,
    known: HashMap<String, u32>,
}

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
    let mut names: Vec<String> = Vec::new();
    for text in source.split("I(\"").skip(1) {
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
    let mut rules = Rules::read(source)?;
    rules.turns();
    rules.dyed();
    while rules.same() {}
    rules.unnamed();
    for at in 0.. {
        if at >= rules.all.len() {
            break;
        }
        rules.shared(at);
    }
    rules.once();
    rules.thin();
    rules.steps();
    let short = rules.written();
    (short.len() < source.len()).then_some(short)
}

/// `text` with the words of `with` in place of those of `names`.
fn said(text: &str, names: &[String], with: &[&str]) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut before = "";
    for word in words(text) {
        match names.iter().position(|name| name == word) {
            Some(at) if before != "." => out.push_str(with[at]),
            _ => out.push_str(word),
        }
        before = word;
    }
    for idle in IDLE {
        out = out.replace(idle, "");
    }
    out
}

/// A name and what is in the brackets after it.
fn call(text: &str) -> Option<(&str, Vec<&str>)> {
    match text.split_once('(') {
        Some((name, given)) => Some((name, given.strip_suffix(')')?.split(',').collect())),
        None => Some((text, Vec::new())),
    }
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
    let text = format!("{v:.places$}");
    let text = match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.'),
        false => &text,
    };
    match text.split_once("0.") {
        Some((sign @ ("" | "-"), rest)) => format!("{sign}.{rest}"),
        _ if text == "-0" => "0".to_string(),
        _ => text.to_string(),
    }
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

impl Rules {
    fn read(source: &str) -> Option<Self> {
        let source: String = source.chars().filter(|c| *c != ' ').collect();
        let mut lines = Vec::new();
        for line in source.lines().filter(|line| !line.is_empty()) {
            let (head, body) = line.split_once("-->")?;
            let (name, takes) = call(head)?;
            lines.push((name, takes, body));
        }
        (lines.first()?.0 == "Lot").then_some(())?;
        let names: HashMap<&str, usize> = (lines.iter().enumerate())
            .map(|(at, line)| (line.0, at))
            .collect();
        let mut rules = Self {
            all: Vec::new(),
            numbers: Vec::new(),
            known: HashMap::new(),
        };
        // Where a rule passes on exactly what it was given, by the rule it
        // calls.
        let mut passes = Vec::new();
        for (name, takes, body) in &lines {
            let mut rule = Rule {
                takes: takes.iter().map(|word| word.to_string()).collect(),
                does: body.to_string(),
                calls: Vec::new(),
                list: false,
            };
            let mut passed = None;
            if let Some(list) = body.strip_suffix('}') {
                let (does, list) = list.split_once('{')?;
                rule.does = does.to_string();
                rule.list = true;
                for item in list.split('|') {
                    let (share, item) = item.split_once(':')?;
                    let (to, given) = call(item)?;
                    rule.calls.push(Call {
                        share: format!("{share}:"),
                        rule: *names.get(to)?,
                        given: rules.all_numbers(&given)?,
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
                if let Some(&to) = names.get(to) {
                    rule.does = body[..last].to_string();
                    if !given.is_empty() && given == *takes {
                        passed = Some(to);
                    } else {
                        rule.calls.push(Call {
                            share: String::new(),
                            rule: to,
                            given: rules.all_numbers(&given)?,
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
                call.share = "~1:".to_string();
                apart[call.rule] = true;
                // A page is told how far to step back.
                if self.all[call.rule].as_ref()?.takes == ["n"] {
                    let back: f64 = self.numbers[*call.given.first()? as usize].parse().ok()?;
                    (back == i as f64).then_some(())?;
                    call.given.clear();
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
                to.is_some_and(|to| to.takes.len() == call.given.len())
            });
            calls && !rule.does.contains("split.i")
        };
        self.rules().all(sound).then_some(())
    }

    fn number(&mut self, text: &str) -> u32 {
        if let Some(at) = self.known.get(text) {
            return *at;
        }
        let at = self.numbers.len() as u32;
        self.numbers.push(text.to_string());
        self.known.insert(text.to_string(), at);
        at
    }

    /// `given` as numbers, each written as short as it goes.
    fn all_numbers(&mut self, given: &[&str]) -> Option<Vec<u32>> {
        let mut all = Vec::with_capacity(given.len());
        for text in given {
            text.parse::<f64>().ok()?;
            let short = match text.split_once("0.") {
                Some((sign @ ("" | "-"), rest)) => format!("{sign}.{rest}"),
                _ => text.to_string(),
            };
            all.push(self.number(&short));
        }
        Some(all)
    }

    fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.all.iter().flatten()
    }

    fn calls_of(&mut self, at: usize) -> impl Iterator<Item = &mut Call> {
        let calls = self.all.iter_mut().flatten().flat_map(|r| &mut r.calls);
        calls.filter(move |call| call.rule == at)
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
        for at in 0..self.all.len() {
            let Some(rule) = &mut self.all[at] else {
                continue;
            };
            let Some(w) = rule.takes.iter().position(|word| word == "w") else {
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
            let mut calls: Vec<Vec<u32>> = self.calls_of(at).map(|c| c.given.clone()).collect();
            for given in &mut calls {
                let value = |id: u32| self.numbers[id as usize].parse::<f64>().unwrap_or(0.0);
                let by = value(given[w]);
                let by = if by.abs() < 1.0e-4 { 1.0e-4 } else { by };
                let shares: Vec<String> = (others.iter())
                    .map(|&other| slant(value(given[other]) / by))
                    .collect();
                for (&other, share) in others.iter().zip(&shares) {
                    given[other] = self.number(share);
                }
                given.remove(w);
            }
            for (call, given) in self.calls_of(at).zip(calls) {
                call.given = given;
            }
        }
    }

    /// Calls what a rule names where the rule itself does nothing, and draws
    /// a list's list where the list is.
    fn unnamed(&mut self) {
        loop {
            let named = |rule: &Rule| {
                let bare = rule.does.is_empty() || rule.list && rule.does == LIST;
                bare && rule.takes.is_empty() && rule.calls.len() == 1
            };
            let found = (1..self.all.len()).find(|&at| self.all[at].as_ref().is_some_and(named));
            let Some(at) = found else {
                break;
            };
            let to = self.all[at].take().expect("just found").calls.remove(0);
            for call in self.calls_of(at) {
                call.rule = to.rule;
                call.given.clone_from(&to.given);
            }
        }
    }

    /// Rules of their own for the calls of rule `at` that share arguments.
    /// The new ones stand at the end and get their turn.
    fn shared(&mut self, at: usize) {
        while let Some(rule) = self.all[at].clone() {
            let n = rule.takes.len();
            let calls: Vec<Vec<u32>> = self.calls_of(at).map(|c| c.given.clone()).collect();
            if n == 0 || calls.is_empty() || calls.iter().any(|given| given.len() != n) {
                return;
            }
            // Two arguments that are always the same are one.
            let twins = (0..n)
                .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
                .find(|&(i, j)| calls.len() > 1 && calls.iter().all(|given| given[i] == given[j]));
            if let Some((i, j)) = twins {
                let rule = self.all[at].as_mut().expect("just cloned");
                let one = rule.takes[i].clone();
                let two = rule.takes.remove(j);
                rule.does = said(&rule.does, &[two], &[&one]);
                for call in self.calls_of(at) {
                    call.given.remove(j);
                }
                continue;
            }
            let Some((set, one, all)) = self.best(&rule, &calls) else {
                return;
            };
            let (known, open): (Vec<usize>, Vec<usize>) = (0..n).partition(|i| set >> i & 1 == 1);
            let names: Vec<String> = known.iter().map(|&i| rule.takes[i].clone()).collect();
            let with: Vec<&str> = (known.iter())
                .map(|&i| self.numbers[calls[one][i] as usize].as_str())
                .collect();
            let own = Rule {
                takes: open.iter().map(|&i| rule.takes[i].clone()).collect(),
                does: said(&rule.does, &names, &with),
                calls: rule.calls.clone(),
                list: rule.list,
            };
            let like = |given: &[u32]| known.iter().all(|&i| given[i] == calls[one][i]);
            let to = if all { at } else { self.all.len() };
            for call in self.calls_of(at) {
                if like(&call.given) {
                    call.rule = to;
                    call.given = open.iter().map(|&i| call.given[i]).collect();
                }
            }
            if all {
                self.all[at] = Some(own);
            } else {
                self.all.push(Some(own));
            }
        }
    }

    /// Which arguments of `rule` to write into a rule of its own, as bits,
    /// with one of the `calls` that have them, and whether all have: what
    /// saves most.
    fn best(&self, rule: &Rule, calls: &[Vec<u32>]) -> Option<(u32, usize, bool)> {
        let n = rule.takes.len();
        let long = |id: u32| self.numbers[id as usize].len() as i64;
        let head = |n: i64| if n > 0 { 2 * n + 1 } else { 0 };
        // Its text once more, less the arguments' names.
        let body = rule.does.len() as i64
            + rule
                .calls
                .iter()
                .map(|call| 8 + 5 * call.given.len() as i64)
                .sum::<i64>()
            + 6;
        let turn: u32 = (0..n)
            .filter(|&i| ["p", "q", "r"].contains(&rule.takes[i].as_str()))
            .map(|i| 1 << i)
            .sum();
        // A mark for every argument, so that a set of them is their sum.
        let marks: Vec<Vec<u64>> = (calls.iter())
            .map(|given| {
                let mark = |(i, id): (usize, &u32)| {
                    let seed = (i as u64 + 1) << 32 | u64::from(*id);
                    let seed = (seed ^ seed >> 29).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    (seed ^ seed >> 32).wrapping_mul(0x94D0_49BB_1331_11EB)
                };
                given.iter().enumerate().map(mark).collect()
            })
            .collect();
        let mut keys: Vec<(u64, usize)> = Vec::with_capacity(calls.len());
        // The longest any call says each argument.
        let longest: Vec<i64> = (0..n)
            .map(|i| {
                calls
                    .iter()
                    .map(|given| long(given[i]) + 1)
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        // The most calls that can be alike in a set: no more than are alike
        // in the set less any one argument, which came before it.
        let mut alike: Vec<usize> = vec![calls.len(); 1 << n];
        let mut best = None;
        let mut most = 0;
        for set in 1..1_u32 << n {
            let within = |i: &usize| set >> i & 1 == 1;
            let open = (n - set.count_ones() as usize) as i64;
            let few = (0..n)
                .filter(within)
                .map(|i| alike[(set ^ 1 << i) as usize])
                .min()
                .unwrap_or(0);
            alike[set as usize] = few;
            // A turn is shared whole, or but for the one number it has.
            if n > 6 && (set & turn).count_ones() == 1 {
                continue;
            }
            // Nearly every set is told by this alone: were that many alike in
            // it and all of them said at their longest, it would save no more
            // than what is found already.
            let said: i64 = (0..n).filter(within).map(|i| longest[i]).sum();
            let new = body + head(open) + said - 2 * i64::from(set.count_ones());
            let bound = few as i64 * (said + i64::from(open == 0)) - new
                + if few == calls.len() {
                    body + head(n as i64)
                } else {
                    0
                };
            if few < 2 && few < calls.len() || bound <= most {
                continue;
            }
            keys.clear();
            keys.extend(marks.iter().enumerate().map(|(at, marks)| {
                let key = (0..n)
                    .filter(within)
                    .fold(0_u64, |key, i| key.wrapping_add(marks[i]));
                (key, at)
            }));
            keys.sort_unstable();
            alike[set as usize] = 0;
            for like in keys.chunk_by(|a, b| a.0 == b.0) {
                alike[set as usize] = alike[set as usize].max(like.len());
                let all = like.len() == calls.len();
                if like.len() < 2 && !all {
                    continue;
                }
                let at = like[0].1;
                let said: i64 = (0..n).filter(within).map(|i| long(calls[at][i]) + 1).sum();
                let saves = like.len() as i64 * (said + i64::from(open == 0));
                let new = body + head(open) + said - 2 * i64::from(set.count_ones());
                let gain = saves - new + if all { body + head(n as i64) } else { 0 };
                if gain > most {
                    most = gain;
                    best = Some((set, at, all));
                }
            }
        }
        best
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
                    calls[0].share.clear();
                }
                self.all.push(Some(Rule {
                    takes: Vec::new(),
                    does: paint(coat) + if list { LIST } else { "" },
                    calls,
                    list,
                }));
                mixed.push(Call {
                    share: "~1:".to_string(),
                    rule: own,
                    given: Vec::new(),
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
        let mut done = false;
        let mut same: BTreeMap<String, usize> = BTreeMap::new();
        for at in 1..self.all.len() {
            let Some(rule) = &self.all[at] else {
                continue;
            };
            let calls: Vec<_> = (rule.calls.iter())
                .map(|call| (&call.share, call.rule, &call.given))
                .collect();
            let says = format!("{:?}{}{calls:?}{}", rule.takes, rule.does, rule.list);
            if let Some(&first) = same.get(&says) {
                self.all[at] = None;
                self.calls_of(at).for_each(|call| call.rule = first);
                done = true;
            } else {
                same.insert(says, at);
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
            for at in 0..self.all.len() {
                let Some(mut rule) = self.all[at].clone() else {
                    continue;
                };
                if !rule.list && rule.calls.len() == 1 && called[rule.calls[0].rule] == 1 {
                    let call = rule.calls.remove(0);
                    let to = self.all[call.rule].take().expect("a rule that is called");
                    let with: Vec<&str> = (call.given.iter())
                        .map(|&id| self.numbers[id as usize].as_str())
                        .collect();
                    rule.does += &said(&to.does, &to.takes, &with);
                    rule.calls = to.calls;
                    rule.list = to.list;
                    self.all[at] = Some(rule);
                    done = true;
                } else if rule.list && rule.does.ends_with(LIST) {
                    let mut calls = Vec::new();
                    let mut flat = false;
                    let mut room = LISTED.saturating_sub(rule.calls.len());
                    for call in &rule.calls {
                        let to = self.all[call.rule].as_ref().expect("a rule that is called");
                        let plain = to.list && to.does == LIST && to.takes.is_empty();
                        if plain && called[call.rule] == 1 && to.calls.len() <= room {
                            room -= to.calls.len();
                            calls.extend(to.calls.iter().cloned());
                            flat = true;
                        } else {
                            calls.push(call.clone());
                        }
                    }
                    if flat {
                        done = true;
                        rule.calls = calls;
                        self.all[at] = Some(rule);
                        self.forget();
                    }
                }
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
                text.push_str(&format!("({})", rule.takes.join(",")));
            }
            text.push_str("-->");
            text.push_str(&rule.does);
            let calls: Vec<String> = (rule.calls.iter())
                .map(|call| {
                    let given: Vec<&str> = (call.given.iter())
                        .map(|&id| self.numbers[id as usize].as_str())
                        .collect();
                    let given = match given.is_empty() {
                        true => String::new(),
                        false => format!("({})", given.join(",")),
                    };
                    format!("{}{}{given}", call.share, names[call.rule])
                })
                .collect();
            let calls = calls.join("|");
            text.push_str(&if rule.list {
                format!("{{{calls}}}")
            } else {
                calls
            });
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
