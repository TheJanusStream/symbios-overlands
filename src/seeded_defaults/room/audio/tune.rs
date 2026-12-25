//! A small composer. The seed does not make the tune: it draws many, and
//! the rules of a tune one can sing choose among them.
//!
//! **Form.** Four phrases of four bars, A A' B A'. A asks - its last bar
//! rests away from home. A' says the same and answers: it comes home by
//! step. B lies higher and moves otherwise, and A' comes home again. Bar
//! three of a phrase says bar one once more, higher or lower, which is what
//! makes a tune of it: something one has met a moment ago.
//!
//! **Choice.** Each half starts from [`STARTS`] draws, and every one is
//! polished: a note, a bar or the repeat moves by a step or two and stays
//! moved if the phrase has got no worse, [`POLISH`] times. What is wrong
//! with a phrase is counted in points ([`faults`]): strong notes outside
//! their chord, leaps that do not turn back, two tops, no leap to remember,
//! an end that does not come home.
//!
//! All of it in whole numbers, so every machine draws and chooses the same
//! tune; and in place, without a copy a try, since a world is built while
//! somebody waits for it.

use rand_chacha::ChaCha8Rng;

use super::kit::{pick, stream, whole};

/// What a theme's tunes are made of.
pub(super) struct Style {
    /// Semitones of the scale's steps over the home note.
    pub scale: &'static [i32],
    /// Rhythms of a bar, in eighths: the pool a tune's three come from.
    pub cells: &'static [&'static [u8]],
    /// The rhythm of a phrase's last bar.
    pub close: &'static [u8],
    /// The chords of a phrase's four bars, by the scale step they stand on:
    /// where A asks, where it answers, and B's.
    pub ask: [i32; 4],
    pub answer: [i32; 4],
    pub away: [i32; 4],
    /// The lowest and the highest step the instrument goes to.
    pub range: (i32, i32),
}

/// One note of a tune, in eighths from its start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Note {
    pub at: u32,
    pub len: u32,
    /// Its step of the scale over the home note.
    pub step: i32,
}

/// A tune of sixteen bars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Tune {
    pub notes: Vec<Note>,
    /// Each bar's chord.
    pub chords: Vec<i32>,
    /// Eighths in a bar.
    pub bar: u32,
    /// What the rules still hold against it.
    pub faults: i32,
}

/// How many draws each half of a tune starts from, and how often each is
/// polished.
const STARTS: u32 = 24;
const POLISH: u32 = 600;

/// The most notes a bar has, and a phrase.
const BAR: usize = 8;
const PHRASE: usize = 4 * BAR;

impl Style {
    /// Semitones of `step` over the home note.
    pub fn semitones(&self, step: i32) -> i32 {
        let n = self.scale.len() as i32;
        self.scale[step.rem_euclid(n) as usize] + 12 * step.div_euclid(n)
    }

    /// Whether `step` belongs to the chord on `root`: every other step of a
    /// scale of seven; in a smaller one the root and its third, fourth and
    /// fifth, whichever of them the scale holds.
    fn chordal(&self, step: i32, root: i32) -> bool {
        if self.scale.len() == 7 {
            return matches!((step - root).rem_euclid(7), 0 | 2 | 4);
        }
        let apart = (self.semitones(step) - self.semitones(root)).rem_euclid(12);
        matches!(apart, 0 | 3 | 4 | 5 | 7)
    }
}

/// One bar as it is composed: its rhythm, and a step for each note.
#[derive(Clone, Copy)]
struct Bar {
    cell: &'static [u8],
    steps: [i32; BAR],
}

impl Bar {
    fn last(&self) -> i32 {
        self.steps[self.cell.len() - 1]
    }

    /// The same bar `by` steps higher.
    fn moved(mut self, by: i32) -> Self {
        self.steps.iter_mut().for_each(|step| *step += by);
        self
    }
}

/// A bar's rhythm filled by a walk from `from`, mostly by step.
fn drawn_bar(rng: &mut ChaCha8Rng, cell: &'static [u8], from: i32) -> Bar {
    let mut steps = [0; BAR];
    let mut at = from;
    for (k, step) in steps.iter_mut().enumerate().take(cell.len()) {
        if k > 0 {
            at += pick(rng, &[-3, -2, -1, -1, -1, 0, 1, 1, 1, 2, 3]);
        }
        *step = at;
    }
    Bar { cell, steps }
}

/// What is wrong with a phrase, in points; `home` for one that must come
/// home.
fn faults(style: &Style, bars: &[Bar; 4], chords: &[i32; 4], home: bool) -> i32 {
    let mut cost = 0;
    let mut steps = [0i32; PHRASE];
    let mut n = 0;
    for (b, (bar, &root)) in bars.iter().zip(chords).enumerate() {
        // The strong beats and every long note sit in the chord; only the
        // note before the last may lean on it.
        let eighths: i32 = bar.cell.iter().map(|&len| i32::from(len)).sum();
        let mut at = 0;
        for (k, &len) in bar.cell.iter().enumerate() {
            let step = bar.steps[k];
            if !style.chordal(step, root) {
                let leans = home && b == 3 && k + 1 < bar.cell.len();
                cost += if leans {
                    1
                } else if k == 0 {
                    14
                } else if (at == 4 && eighths == 8) || len >= 3 {
                    7
                } else {
                    0
                };
            }
            at += i32::from(len);
            steps[n] = step;
            n += 1;
        }
    }
    let steps = &steps[..n];
    for k in 1..n {
        let leap = steps[k] - steps[k - 1];
        cost += match leap.abs() {
            0 => 3,
            1 => 0,
            2 => 1,
            3 => 4,
            4 => 6,
            _ => 16,
        };
        let semitones = (style.semitones(steps[k]) - style.semitones(steps[k - 1])).abs();
        if semitones == 6 || semitones > 12 {
            cost += 14;
        }
        if k + 1 < n {
            let next = steps[k + 1] - steps[k];
            // After a leap a tune turns back by step; two leaps one way are
            // a siren.
            if leap.abs() >= 3 && (next.signum() == leap.signum() || next.abs() > 2) {
                cost += 8;
            }
            if leap == 0 && next == 0 {
                cost += 8;
            }
        }
    }
    // One top, not at the very start nor at the end, within a range a voice
    // can hold.
    let (mut low, mut high) = (steps[0], steps[0]);
    let (mut tops, mut top) = (0, 0);
    for (k, &step) in steps.iter().enumerate() {
        low = low.min(step);
        if step > high {
            (high, tops, top) = (step, 1, k);
        } else if step == high {
            tops += 1;
        }
    }
    cost += 5 * (tops - 1);
    if top == 0 || top + 2 >= n {
        cost += 6;
    }
    cost += match high - low {
        0..=3 => 12,
        4 => 4,
        5..=7 => 0,
        8 => 3,
        _ => 12,
    };
    if low < style.range.0 || high > style.range.1 {
        cost += 40;
    }
    // Something to remember: a leap of a third to a fifth in the first bar.
    let first = &steps[..bars[0].cell.len()];
    if !first
        .windows(2)
        .any(|pair| (2..=4).contains(&(pair[1] - pair[0]).abs()))
    {
        cost += 9;
    }
    let last = steps[n - 1];
    let at_home = last.rem_euclid(style.scale.len() as i32) == 0;
    if home {
        if !at_home {
            cost += 60;
        }
        // Home by step, from above or from below.
        if (steps[n - 2] - last).abs() != 1 {
            cost += 10;
        }
    } else if at_home {
        cost += 20;
    }
    cost
}

/// An idea under polish: its bars, and how much higher the first is said
/// again.
#[derive(Clone, Copy)]
struct Idea<const N: usize> {
    bars: [Bar; N],
    again: i32,
}

/// Move one note, one bar or the repeat at a time and keep what is not
/// worse.
fn polished<const N: usize>(
    rng: &mut ChaCha8Rng,
    mut idea: Idea<N>,
    judge: &dyn Fn(&Idea<N>) -> i32,
) -> (i32, Idea<N>) {
    let mut cost = judge(&idea);
    for _ in 0..POLISH {
        let before = idea;
        let by = *pick(rng, &[-2, -1, -1, 1, 1, 2]);
        let bar = whole(rng, 0, N as i32 - 1) as usize;
        match whole(rng, 0, 7) {
            0 => idea.again = (idea.again + by).clamp(-3, 3),
            1 => idea.bars[bar] = idea.bars[bar].moved(by),
            _ => {
                let note = whole(rng, 0, idea.bars[bar].cell.len() as i32 - 1) as usize;
                idea.bars[bar].steps[note] += by;
            }
        }
        let now = judge(&idea);
        if now <= cost {
            cost = now;
        } else {
            idea = before;
        }
    }
    (cost, idea)
}

/// The best of [`STARTS`] draws, each polished.
fn best_of<const N: usize>(
    rng: &mut ChaCha8Rng,
    draw: impl Fn(&mut ChaCha8Rng) -> Idea<N>,
    judge: &dyn Fn(&Idea<N>) -> i32,
) -> (i32, Idea<N>) {
    let mut best: Option<(i32, Idea<N>)> = None;
    for _ in 0..STARTS {
        let start = draw(rng);
        let found = polished(rng, start, judge);
        if best.as_ref().is_none_or(|(cost, _)| found.0 < *cost) {
            best = Some(found);
        }
    }
    best.expect("there is at least one start")
}

fn steps_of(bars: &[Bar]) -> impl Iterator<Item = i32> + '_ {
    bars.iter()
        .flat_map(|bar| &bar.steps[..bar.cell.len()])
        .copied()
}

/// Ten times the mean step of a phrase.
fn mean(bars: &[Bar]) -> i32 {
    steps_of(bars).sum::<i32>() * 10 / steps_of(bars).count() as i32
}

/// The tune of `seed` in `style`.
pub(super) fn compose(style: &Style, seed: u64) -> Tune {
    let rng = &mut stream(seed, "tune");
    // The rhythms are the tune's own: A has two, B begins with a third.
    let mut cells = style.cells.to_vec();
    let mut draw_cell = || cells.remove(whole(rng, 0, cells.len() as i32 - 1) as usize);
    let (one, two, three) = (draw_cell(), draw_cell(), draw_cell());
    let middle = (style.range.0 + style.range.1) / 2;
    let near = |rng: &mut ChaCha8Rng, bar: &Bar| bar.last() + whole(rng, -2, 2);

    // A and its answer: one idea, one reply, the idea again higher or lower,
    // and two endings.
    let phrases = |idea: &Idea<4>| {
        let [a, b, ask, answer] = idea.bars;
        let again = a.moved(idea.again);
        ([a, b, again, ask], [a, b, again, answer])
    };
    // Said again at the same height it is only said twice.
    let level = |again: i32| if again == 0 { 6 } else { 0 };
    let (cost, idea) = best_of(
        rng,
        |rng| {
            let from = middle + whole(rng, -3, 2);
            let a = drawn_bar(rng, one, from);
            let from = near(rng, &a);
            let b = drawn_bar(rng, two, from);
            let again = whole(rng, -3, 3);
            let c = a.moved(again);
            let from = near(rng, &c);
            let ask = drawn_bar(rng, style.close, from);
            let from = near(rng, &c);
            let answer = drawn_bar(rng, style.close, from);
            Idea {
                bars: [a, b, ask, answer],
                again,
            }
        },
        &|idea| {
            let (ask, answer) = phrases(idea);
            faults(style, &ask, &style.ask, false)
                + faults(style, &answer, &style.answer, true)
                + level(idea.again)
        },
    );
    let (ask, answer) = phrases(&idea);

    // B lies higher than the first idea, tops it, and one can get there from
    // the note before.
    let lies = mean(&ask);
    let top = steps_of(&ask).chain(steps_of(&answer)).max().unwrap_or(0);
    let leave = answer[3].last();
    let phrase = |idea: &Idea<3>| {
        let [a, b, end] = idea.bars;
        [a, a.moved(idea.again), b, end]
    };
    let (away_cost, idea) = best_of(
        rng,
        |rng| {
            let from = top + whole(rng, -2, 1);
            let a = drawn_bar(rng, three, from);
            let again = whole(rng, -2, 2);
            let from = near(rng, &a.moved(again));
            let b = drawn_bar(rng, two, from);
            let from = near(rng, &b);
            let end = drawn_bar(rng, style.close, from);
            Idea {
                bars: [a, b, end],
                again,
            }
        },
        &|idea| {
            let bars = phrase(idea);
            let up = mean(&bars) - lies;
            let tops = steps_of(&bars).max().unwrap_or(0) > top;
            faults(style, &bars, &style.away, false)
                + level(idea.again)
                + (15 - up).max(0) * 2
                + if tops { 0 } else { 6 }
                + if (bars[0].steps[0] - leave).abs() > 7 {
                    10
                } else {
                    0
                }
        },
    );
    let away = phrase(&idea);

    let mut tune = Tune {
        notes: Vec::new(),
        chords: Vec::new(),
        bar: one.iter().map(|&len| u32::from(len)).sum(),
        faults: cost + away_cost,
    };
    let mut at = 0;
    for (bars, chords) in [
        (&ask, style.ask),
        (&answer, style.answer),
        (&away, style.away),
        (&answer, style.answer),
    ] {
        for (bar, chord) in bars.iter().zip(chords) {
            tune.chords.push(chord);
            for (&len, &step) in bar.cell.iter().zip(&bar.steps) {
                let len = u32::from(len);
                tune.notes.push(Note { at, len, step });
                at += len;
            }
        }
    }
    tune
}

/// A slow waltz in dorian for a fiddle: minor, with the major chord on its
/// fourth step.
pub(super) const WALTZ: Style = Style {
    scale: &[0, 2, 3, 5, 7, 9, 10],
    cells: &[
        &[3, 1, 2],
        &[2, 1, 1, 2],
        &[4, 2],
        &[1, 1, 2, 2],
        &[2, 4],
        &[3, 1, 1, 1],
    ],
    close: &[2, 4],
    ask: [0, 3, 0, 4],
    answer: [0, 3, 6, 0],
    away: [2, 6, 3, 4],
    range: (-3, 9),
};

/// A temple's call: five steps, long notes.
pub(super) const CALL: Style = Style {
    scale: &[0, 3, 5, 7, 10],
    cells: &[
        &[3, 1, 4],
        &[4, 2, 2],
        &[1, 1, 2, 4],
        &[3, 3, 2],
        &[2, 2, 4],
    ],
    close: &[2, 6],
    ask: [0, 0, 3, 2],
    answer: [0, 0, 3, 0],
    away: [2, 3, 2, 3],
    range: (-2, 8),
};

/// A dance hall's tune in minor, pushed ahead of the beat.
pub(super) const NIGHT: Style = Style {
    scale: &[0, 2, 3, 5, 7, 8, 10],
    cells: &[
        &[3, 3, 2],
        &[1, 2, 1, 2, 2],
        &[2, 1, 3, 2],
        &[3, 1, 2, 2],
        &[1, 1, 1, 3, 2],
    ],
    close: &[3, 5],
    ask: [0, 5, 2, 6],
    answer: [0, 5, 6, 0],
    away: [3, 5, 2, 6],
    range: (-2, 10),
};

/// A saloon's rag: major, with the third beat always a little early.
pub(super) const RAG: Style = Style {
    scale: &[0, 2, 4, 5, 7, 9, 11],
    cells: &[
        &[1, 2, 1, 2, 2],
        &[2, 1, 2, 1, 2],
        &[1, 1, 1, 2, 1, 2],
        &[3, 1, 1, 1, 2],
        &[1, 2, 2, 1, 2],
    ],
    close: &[2, 2, 4],
    ask: [0, 0, 1, 4],
    answer: [0, 3, 4, 0],
    away: [3, 0, 1, 4],
    range: (0, 11),
};

/// A lute's measured dance, in dorian again but in four, and plainer: the
/// drone of its open strings carries it.
pub(super) const PAVANE: Style = Style {
    scale: &[0, 2, 3, 5, 7, 9, 10],
    cells: &[
        &[4, 2, 2],
        &[2, 2, 2, 2],
        &[3, 1, 2, 2],
        &[2, 1, 1, 4],
        &[4, 1, 1, 2],
        &[2, 2, 4],
    ],
    close: &[2, 6],
    ask: [0, 6, 0, 4],
    answer: [0, 6, 4, 0],
    away: [2, 6, 2, 4],
    range: (-2, 9),
};

/// A sailor's jig for a squeezebox: six quick eighths to a bar, mixolydian,
/// which is major with a tired seventh.
pub(super) const JIG: Style = Style {
    scale: &[0, 2, 4, 5, 7, 9, 10],
    cells: &[
        &[2, 1, 2, 1],
        &[1, 1, 1, 2, 1],
        &[2, 1, 1, 1, 1],
        &[3, 2, 1],
        &[1, 1, 1, 3],
        &[2, 1, 3],
    ],
    close: &[2, 1, 3],
    ask: [0, 0, 6, 4],
    answer: [0, 3, 6, 0],
    away: [3, 0, 3, 4],
    range: (-1, 9),
};

/// A koto's scale of five steps, two of them half steps from their
/// neighbours, and much room.
pub(super) const GARDEN: Style = Style {
    scale: &[0, 2, 3, 7, 8],
    cells: &[
        &[4, 4],
        &[6, 2],
        &[3, 1, 4],
        &[4, 2, 2],
        &[2, 2, 4],
        &[1, 1, 6],
    ],
    close: &[2, 6],
    ask: [0, 0, 3, 3],
    answer: [0, 3, 3, 0],
    away: [3, 2, 3, 3],
    range: (-3, 9),
};

/// A steel pan's tune for a warm evening: major, off the beat, and in no
/// hurry.
pub(super) const CALYPSO: Style = Style {
    scale: &[0, 2, 4, 5, 7, 9, 11],
    cells: &[
        &[3, 3, 2],
        &[1, 2, 3, 2],
        &[3, 1, 2, 2],
        &[2, 3, 1, 2],
        &[1, 2, 1, 2, 2],
        &[2, 2, 1, 3],
    ],
    close: &[3, 5],
    ask: [0, 3, 0, 4],
    answer: [0, 3, 4, 0],
    away: [3, 0, 3, 4],
    range: (-1, 10),
};

#[cfg(test)]
mod tests {
    use super::*;

    const STYLES: [(&str, &Style); 8] = [
        ("waltz", &WALTZ),
        ("call", &CALL),
        ("night", &NIGHT),
        ("rag", &RAG),
        ("pavane", &PAVANE),
        ("jig", &JIG),
        ("garden", &GARDEN),
        ("calypso", &CALYPSO),
    ];

    /// Every machine writes the same tunes: pinned as their notes, hashed.
    #[test]
    fn a_tune_is_the_same_on_every_platform() {
        const PINNED: u64 = 0x839d_d078_ddd2_61c0;
        let mut all = String::new();
        for (_, style) in STYLES {
            for seed in 1..=3 {
                all += &format!("{:?}", compose(style, seed));
            }
        }
        let got = crate::seeded_defaults::fnv1a_64(&all);
        assert_eq!(got, PINNED, "the tunes moved: {got:#018x}");
    }

    /// The rules a tune is chosen by, held on the tune itself, for seeds
    /// nobody picked: A A' B A', every bar full, home at the end by step,
    /// away at the question, B higher, and no wide leap that is not a rare
    /// thing.
    #[test]
    fn every_tune_keeps_its_form() {
        for (name, style) in STYLES {
            for (cell, eighths) in style
                .cells
                .iter()
                .chain([&style.close])
                .map(|cell| (cell, cell.iter().map(|&l| u32::from(l)).sum::<u32>()))
            {
                let bar = style.close.iter().map(|&l| u32::from(l)).sum::<u32>();
                assert_eq!(eighths, bar, "{name}: {cell:?} is no bar");
                assert!(cell.len() <= BAR);
            }
            let mut wide = 0;
            let mut leaps = 0;
            for seed in 1_000..1_016 {
                let tune = compose(style, seed);
                assert_eq!(tune.chords.len(), 16, "{name} {seed}");
                let mut at = 0;
                for note in &tune.notes {
                    assert_eq!(note.at, at, "{name} {seed}: a hole");
                    at += note.len;
                }
                assert_eq!(at, 16 * tune.bar);
                let phrase = |k: u32| -> Vec<Note> {
                    let span = 4 * tune.bar;
                    tune.notes
                        .iter()
                        .filter(|note| note.at / span == k)
                        .map(|note| Note {
                            at: note.at - k * span,
                            ..*note
                        })
                        .collect()
                };
                let (ask, answer, away, end) = (phrase(0), phrase(1), phrase(2), phrase(3));
                assert_eq!(answer, end, "{name} {seed}: the answer comes back");
                let three = 3 * tune.bar;
                let opening = |p: &[Note]| -> Vec<Note> {
                    p.iter().filter(|n| n.at < three).copied().collect()
                };
                assert_eq!(opening(&ask), opening(&answer), "{name} {seed}");
                let n = style.scale.len() as i32;
                let last = |p: &[Note]| p[p.len() - 1].step.rem_euclid(n);
                assert_eq!(last(&answer), 0, "{name} {seed}: it does not come home");
                assert_ne!(last(&ask), 0, "{name} {seed}: the question is no question");
                let mean = |p: &[Note]| p.iter().map(|n| n.step).sum::<i32>() * 10 / p.len() as i32;
                assert!(mean(&away) > mean(&ask), "{name} {seed}: B lies no higher");
                for pair in tune.notes.windows(2) {
                    leaps += 1;
                    wide += i32::from((pair[1].step - pair[0].step).abs() > 4);
                }
                for note in &tune.notes {
                    let (low, high) = style.range;
                    assert!(
                        (low..=high).contains(&note.step),
                        "{name} {seed}: out of range"
                    );
                }
                println!("{name} {seed}: {} faults", tune.faults);
            }
            assert!(wide * 40 < leaps, "{name}: {wide} wide leaps of {leaps}");
        }
    }

    /// Eight seeds, eight tunes.
    #[test]
    fn two_seeds_sing_two_tunes() {
        for (name, style) in STYLES {
            let tunes: Vec<Tune> = (1..=8).map(|seed| compose(style, seed)).collect();
            for (k, tune) in tunes.iter().enumerate() {
                assert!(!tunes[..k].contains(tune), "{name}: seed {k} again");
            }
        }
    }
}
