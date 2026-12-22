//! A world's games as pure logic (#2020): which rules fire on what a step
//! did, what their actions leave behind - the pieces shown and hidden, the
//! timers - and what they ask of the world, through [`RuleHost`].
//!
//! Pure, as [`super::super::run`] and [`super::super::hunt`] are: the
//! system ([`super::step_rules`]) hands each step's outcome in and answers
//! the host's calls - a sound, a line on the screen, a move, a run ended, a
//! hunt started over - against the ECS; the tests answer them with a
//! recording.
//!
//! **State by name**, never by entity, as every edit rebuilds the entities:
//! for each piece name the effects on it, at most one per game - the
//! latest, with its place in the sequence of the visit's effects - so the
//! piece's state is its latest effect, or as built (shown) with none, and a
//! game starting over takes its own effects away and leaves the others'.
//! Each rule keeps whether it has fired and the progress of an `all` or an
//! `order` of areas; each timer, its seconds and the counted steps it has
//! run.
//!
//! **Chains.** Each game answers each happening of a step - the visit
//! beginning, a start-over the visitor asked for, an event, an area
//! crossed, a timer run out - in a chain of its own: the rules it fires and
//! all they set off, as an action may set another rule off in the same step
//! (a start-over runs its game's "the visit begins" again). A chain is cut
//! at [`MAX_FIRINGS_PER_CHAIN`] firings, so a game that loops does not keep
//! another's rules from running (#2020, critic M2), and a step at
//! [`MAX_FIRINGS_PER_STEP`], which bounds a step's work and how deep its
//! start-overs nest.

use std::collections::{BTreeMap, BTreeSet};

use bevy::log::warn;

use crate::pds::{EnterMode, Rule, RuleAction, RuleRepeat, RuleSound, RuleTrigger, RulesParams};

use super::super::runtime::Crossing;
use super::super::{PlayEvent, TimerProgress};
use super::RuleEvent;

/// The most rules that fire in one chain (see the module docs), `then` and
/// wrong steps alike: past this many the rest of the chain is dropped, with
/// a warning in the log.
pub const MAX_FIRINGS_PER_CHAIN: u32 = 32;

/// The most rules that fire in one step, every chain together: past this
/// many nothing more runs in the step. Only a world of many games that loop
/// reaches it.
pub const MAX_FIRINGS_PER_STEP: u32 = 256;

/// What the games ask of the world: everything an action does outside the
/// book itself.
pub(crate) trait RuleHost {
    /// Play a built-in sound at the visitor.
    fn sound(&mut self, sound: RuleSound);
    /// Show a line on the screen.
    fn message(&mut self, text: &str);
    /// Set the body down in the area `area`; `hidden` says whether a piece
    /// is hidden as the step stands.
    fn move_to(&mut self, area: &str, hidden: &dyn Fn(&str) -> bool);
    /// Set the body down before the last gate passed of the run of `course`
    /// under way, or before its start.
    fn back_to_gate(&mut self, course: &str, hidden: &dyn Fn(&str) -> bool);
    /// End the run under way, stopped by the world.
    fn stop_run(&mut self);
    /// Start the hunt `hunt` over, as the visitor's own start-over does.
    fn start_hunt_over(&mut self, hunt: &str);
    /// End the run under way if it is one of `course`: a game listening to
    /// it started over.
    fn end_course_run(&mut self, course: &str);
    /// The visitor asked for the game `game` to start over, and it did.
    fn started_over(&mut self, game: &str);
    /// Something the agent will want to know (round 3).
    fn note(&mut self, event: RuleEvent);
}

/// One step's outcome, as the games read it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StepInput<'a> {
    /// Everything was started over: a new world, a rebuild, an edit.
    pub(crate) restart: bool,
    /// The names the visitor asked to start over: a game's, a hunt's, or
    /// both.
    pub(crate) asked: &'a [String],
    /// The courses the visitor went to the start of.
    pub(crate) course_starts: &'a [String],
    /// Whether the step was counted: only a counted step runs the timers.
    pub(crate) counted: bool,
    /// The fixed timestep (s).
    pub(crate) dt: f64,
    /// The step's events, each gate passed with its order.
    pub(crate) events: &'a [(PlayEvent, Option<u32>)],
    /// The areas entered and left.
    pub(crate) crossings: &'a [Crossing],
}

/// Something that happened, which a rule's trigger may name.
#[derive(Clone, Copy, Debug)]
enum Happening<'a> {
    Play(&'a PlayEvent, Option<u32>),
    Entered(&'a str),
    Left(&'a str),
    TimerRanOut(&'a str),
}

/// One rule's state.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mark {
    /// Whether it has fired since its game last started over.
    fired: bool,
    /// An `all`'s areas entered so far.
    entered: BTreeSet<String>,
    /// How many of an `order`'s areas are passed.
    done: usize,
    /// The `order`'s area passed last: entered again, it is no wrong step.
    just_passed: Option<String>,
}

/// One timer running.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Timer {
    seconds: u32,
    /// Counted steps run since it started.
    steps: u64,
}

impl Timer {
    fn left(&self, dt: f64) -> f64 {
        (f64::from(self.seconds) - self.steps as f64 * dt).max(0.0)
    }
}

/// Which of a rule's action lists a firing runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fire {
    Then,
    Wrong,
}

/// The hunts and the courses a game's triggers name: what starts over with
/// it, and what it shares with other games.
#[derive(Clone, Debug, Default)]
struct Listens {
    hunts: BTreeSet<String>,
    courses: BTreeSet<String>,
}

impl Listens {
    fn of(rules: &[Rule]) -> Self {
        let named = |part: fn(&RuleTrigger) -> Option<&str>| -> BTreeSet<String> {
            rules
                .iter()
                .filter_map(|rule| part(&rule.when))
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        };
        Self {
            hunts: named(RuleTrigger::hunt),
            courses: named(RuleTrigger::course),
        }
    }

    /// Whether a hunt or a course is named by both.
    fn shares(&self, other: &Listens) -> bool {
        !self.hunts.is_disjoint(&other.hunts) || !self.courses.is_disjoint(&other.courses)
    }

    fn extend(&mut self, other: &Listens) {
        self.hunts.extend(other.hunts.iter().cloned());
        self.courses.extend(other.courses.iter().cloned());
    }
}

/// What one step keeps while it runs.
#[derive(Debug, Default)]
struct Step {
    /// Firings in the chain under way.
    chain: u32,
    /// Firings in the step, every chain together.
    total: u32,
    /// The chain under way was cut: nothing more runs in it.
    cut: bool,
    /// A cut was reported in this step.
    warned: bool,
    /// Everything is starting over (arrival, a rebuild, an edit): no rule
    /// moves the body, which the world's landing has set down, or which
    /// stands where the visitor is editing.
    restarting: bool,
    /// The games started over in this step: none starts over again with
    /// another's.
    started: BTreeSet<String>,
    /// The hunts a game's start-over started over in this step, and the
    /// courses whose run it ended: each once.
    hunts_over: BTreeSet<String>,
    courses_over: BTreeSet<String>,
    /// The timers a rule or a start-over started or stopped in this step:
    /// one of them that ran out as the step began did not run out.
    touched: BTreeSet<String>,
}

/// The world's games and what they have done this visit.
#[derive(Debug, Default)]
pub(crate) struct RuleBook {
    /// The rules of each game, by the game's name.
    games: BTreeMap<String, Vec<Rule>>,
    /// What each game's triggers name.
    listens: BTreeMap<String, Listens>,
    /// Each game's rules' state, in their order.
    marks: BTreeMap<String, Vec<Mark>>,
    /// The timers running, by name: the world's, for this visitor.
    timers: BTreeMap<String, Timer>,
    /// Per piece name, per game, its latest effect: its place in the
    /// sequence, and whether it hides.
    effects: BTreeMap<String, BTreeMap<String, (u64, bool)>>,
    /// The next effect's place.
    seq: u64,
    /// The step under way.
    now: Step,
    /// A cut is not reported: the reconcile's preview of a visit's
    /// beginning, which the fixed step runs again and reports.
    quiet: bool,
}

impl RuleBook {
    /// Take `games` as the world's games: every rule's state cleared. What
    /// the old games left - effects, timers - stays until the restart that
    /// follows a load clears it.
    pub(crate) fn load(&mut self, games: &BTreeMap<String, RulesParams>) {
        self.games = games
            .iter()
            .map(|(name, game)| (name.clone(), game.rules.clone()))
            .collect();
        self.listens = self
            .games
            .iter()
            .map(|(name, rules)| (name.clone(), Listens::of(rules)))
            .collect();
        self.reset_marks();
    }

    /// A book that reports no cut: for working out what the games hide as a
    /// visit begins, which the fixed step's own book runs again.
    pub(crate) fn quiet() -> Self {
        Self {
            quiet: true,
            ..Self::default()
        }
    }

    fn reset_marks(&mut self) {
        self.marks = self
            .games
            .iter()
            .map(|(name, rules)| (name.clone(), vec![Mark::default(); rules.len()]))
            .collect();
    }

    /// Whether a step without happenings has nothing to do here: no timer
    /// to count.
    pub(crate) fn is_idle(&self) -> bool {
        self.timers.is_empty()
    }

    /// The game names, in the order they run.
    pub(crate) fn game_names(&self) -> impl Iterator<Item = &str> {
        self.games.keys().map(String::as_str)
    }

    /// One step: see the module docs of [`super`] for the order.
    pub(crate) fn step(&mut self, input: &StepInput, host: &mut impl RuleHost) {
        self.now = Step::default();
        // A restart stops every timer, so it counts none.
        let ran_out = if input.counted && !input.restart {
            self.tick(input.dt)
        } else {
            Vec::new()
        };
        if input.restart {
            self.restart_all(host);
        }
        for name in input.asked {
            if self.games.contains_key(name) && !self.now.started.contains(name) {
                self.chain();
                self.start_over(name, true, host);
            }
            // A hunt of the name started over: so do the games listening.
            self.listeners_over(|listens| listens.hunts.contains(name), host);
        }
        for course in input.course_starts {
            self.listeners_over(|listens| listens.courses.contains(course), host);
        }
        for (event, order) in input.events {
            self.happen(Happening::Play(event, *order), host);
        }
        for crossing in input.crossings {
            match crossing {
                Crossing::Entered(area) => self.happen(Happening::Entered(area), host),
                Crossing::Left(area) => self.happen(Happening::Left(area), host),
            }
        }
        for timer in ran_out {
            // Stopped, started again or its game started over in this step:
            // it did not run out (critic L2).
            if self.now.touched.contains(&timer) {
                continue;
            }
            self.timers.remove(&timer);
            host.note(RuleEvent::TimerRanOut {
                timer: timer.clone(),
            });
            self.happen(Happening::TimerRanOut(&timer), host);
        }
    }

    /// Begin a chain: its count from nought, and cut at once when the step
    /// has reached its cap.
    fn chain(&mut self) {
        self.now.chain = 0;
        self.now.cut = self.now.total >= MAX_FIRINGS_PER_STEP;
    }

    /// Start over each game not yet started over in this step whose
    /// triggers `listen`, each in a chain of its own (and with it those it
    /// starts over with: see [`Self::start_over`]).
    fn listeners_over(&mut self, listen: impl Fn(&Listens) -> bool, host: &mut impl RuleHost) {
        let games: Vec<String> = self
            .listens
            .iter()
            .filter(|(_, listens)| listen(listens))
            .map(|(name, _)| name.clone())
            .collect();
        for game in games {
            if !self.now.started.contains(&game) {
                self.chain();
                self.start_over(&game, false, host);
            }
        }
    }

    /// Count a step on every timer: the names of those that ran out, in
    /// name order. They run until the end of the step, which may yet stop
    /// them or start them again; one that is neither runs out then.
    fn tick(&mut self, dt: f64) -> Vec<String> {
        let mut ran_out = Vec::new();
        for (name, timer) in &mut self.timers {
            timer.steps += 1;
            // A hair of slack, so a whole number of steps of a timestep
            // that is no exact binary fraction lands on its second.
            if timer.steps as f64 * dt + 1e-9 >= f64::from(timer.seconds) {
                ran_out.push(name.clone());
            }
        }
        ran_out
    }

    /// Arrival and every edit: every effect and timer gone, every rule
    /// unfired, then each game's "the visit begins" in name order, each in
    /// a chain of its own. Nothing moves the body: the world's landing set
    /// it down, or the visitor is editing where it stands.
    fn restart_all(&mut self, host: &mut impl RuleHost) {
        self.effects.clear();
        for timer in std::mem::take(&mut self.timers).into_keys() {
            host.note(RuleEvent::TimerStopped { timer });
        }
        self.reset_marks();
        // Every game is fresh: none starts over again with another's.
        self.now.started = self.games.keys().cloned().collect();
        self.now.restarting = true;
        let names: Vec<String> = self.games.keys().cloned().collect();
        for game in names {
            self.chain();
            self.visit_began(&game, host);
        }
        self.now.restarting = false;
    }

    /// Start the game `game` over (plan section 5, the owner's answer), and
    /// with it every game not yet started over in this step that names a
    /// hunt or a course one of them names (critic M3): the hunt starting
    /// over, or the course's run ending, starts those games over too, so
    /// every game keeping count of it starts afresh. All of them are taken
    /// back first - their rules unfired and their progress cleared, the
    /// timers their rules start stopped, their effects taken away - then
    /// the hunts they name start over and a run of a course they name ends,
    /// each once a step, and then each one's "the visit begins" runs, in
    /// name order as at arrival: `game`'s in the chain under way, so a loop
    /// is still cut, the others' each in a chain of its own. `asked`: the
    /// visitor asked for `game` by name.
    fn start_over(&mut self, game: &str, asked: bool, host: &mut impl RuleHost) {
        if !self.games.contains_key(game) {
            return;
        }
        if asked {
            host.started_over(game);
        }
        let mut group = self.group_of(game);
        let mut named = Listens::default();
        for member in &group {
            self.take_back(member, host);
            if let Some(listens) = self.listens.get(member) {
                named.extend(listens);
            }
        }
        for hunt in named.hunts {
            if self.now.hunts_over.insert(hunt.clone()) {
                host.start_hunt_over(&hunt);
            }
        }
        for course in named.courses {
            if self.now.courses_over.insert(course.clone()) {
                host.end_course_run(&course);
            }
        }
        group.sort();
        for member in &group {
            if member == game {
                self.visit_began(member, host);
            } else {
                let (chain, cut) = (self.now.chain, self.now.cut);
                self.chain();
                self.visit_began(member, host);
                self.now.chain = chain;
                self.now.cut = cut || self.now.total >= MAX_FIRINGS_PER_STEP;
            }
        }
    }

    /// `game`, then every game not yet started over in this step that names
    /// a hunt or a course one of them names, in turn: the games that start
    /// over together.
    fn group_of(&self, game: &str) -> Vec<String> {
        let mut group = vec![game.to_owned()];
        let mut named = self.listens.get(game).cloned().unwrap_or_default();
        loop {
            let joining: Vec<String> = self
                .listens
                .iter()
                .filter(|(name, listens)| {
                    !group.contains(name)
                        && !self.now.started.contains(*name)
                        && listens.shares(&named)
                })
                .map(|(name, _)| name.clone())
                .collect();
            if joining.is_empty() {
                return group;
            }
            for name in joining {
                if let Some(listens) = self.listens.get(&name) {
                    named.extend(listens);
                }
                group.push(name);
            }
        }
    }

    /// Take `game` back to its start: its rules unfired and their progress
    /// cleared, the timers its rules start stopped, its effects taken away.
    fn take_back(&mut self, game: &str, host: &mut impl RuleHost) {
        let Some(rules) = self.games.get(game) else {
            return;
        };
        let count = rules.len();
        let timers: BTreeSet<String> = rules
            .iter()
            .flat_map(Rule::live_actions)
            .filter_map(|action| match action {
                RuleAction::StartTimer(parts) if !parts.timer.is_empty() => {
                    Some(parts.timer.clone())
                }
                _ => None,
            })
            .collect();
        self.marks
            .insert(game.to_owned(), vec![Mark::default(); count]);
        for timer in timers {
            if self.timers.remove(&timer).is_some() {
                host.note(RuleEvent::TimerStopped {
                    timer: timer.clone(),
                });
            }
            self.now.touched.insert(timer);
        }
        self.effects.retain(|_, games| {
            games.remove(game);
            !games.is_empty()
        });
        self.now.started.insert(game.to_owned());
    }

    /// Fire each of `game`'s "the visit begins" rules that may fire.
    fn visit_began(&mut self, game: &str, host: &mut impl RuleHost) {
        let count = self.games.get(game).map_or(0, Vec::len);
        for rule in 0..count {
            let Some(when) = self.games.get(game).map(|rules| &rules[rule]) else {
                return;
            };
            if matches!(when.when, RuleTrigger::VisitBegan(_)) && self.may_fire(game, rule) {
                self.fire(game, rule, Fire::Then, host);
            }
        }
    }

    /// Whether `game`'s rule `rule` may fire: every time, or once and not
    /// yet.
    fn may_fire(&self, game: &str, rule: usize) -> bool {
        let every = self
            .games
            .get(game)
            .is_some_and(|rules| rules[rule].repeat == RuleRepeat::Every);
        every
            || !self
                .marks
                .get(game)
                .and_then(|marks| marks.get(rule))
                .is_some_and(|mark| mark.fired)
    }

    /// Offer `what` to every rule: games in name order, each in a chain of
    /// its own, rules in list order.
    fn happen(&mut self, what: Happening, host: &mut impl RuleHost) {
        let names: Vec<String> = self.games.keys().cloned().collect();
        for game in names {
            self.chain();
            let count = self.games.get(&game).map_or(0, Vec::len);
            for rule in 0..count {
                if self.now.cut {
                    break;
                }
                if let Some(fire) = self.judge(&game, rule, what) {
                    self.fire(&game, rule, fire, host);
                }
            }
        }
    }

    /// Whether `what` fires `game`'s rule `rule`, and which of its lists;
    /// an `all`'s or an `order`'s progress moves on the way.
    fn judge(&mut self, game: &str, rule: usize, what: Happening) -> Option<Fire> {
        if !self.may_fire(game, rule) {
            return None;
        }
        let mark = self.marks.get_mut(game)?.get_mut(rule)?;
        judge_rule(self.games.get(game)?.get(rule)?, mark, what)
    }

    /// Fire `game`'s rule `rule`: its `then` or its `wrong` actions, in
    /// order, under the chain's cap and the step's.
    fn fire(&mut self, game: &str, rule: usize, fire: Fire, host: &mut impl RuleHost) {
        if self.now.cut {
            return;
        }
        if self.now.chain >= MAX_FIRINGS_PER_CHAIN || self.now.total >= MAX_FIRINGS_PER_STEP {
            self.now.cut = true;
            self.report_cut(game, rule);
            return;
        }
        self.now.chain += 1;
        self.now.total += 1;
        let Some(rules) = self.games.get(game) else {
            return;
        };
        let actions = match fire {
            Fire::Then => rules[rule].then.clone(),
            Fire::Wrong => rules[rule].wrong.clone(),
        };
        if fire == Fire::Then
            && let Some(mark) = self.marks.get_mut(game).and_then(|m| m.get_mut(rule))
        {
            mark.fired = true;
        }
        host.note(RuleEvent::RuleFired {
            game: game.to_owned(),
            rule: rule as u32 + 1,
            wrong: fire == Fire::Wrong,
        });
        for action in &actions {
            if self.now.cut {
                return;
            }
            self.act(game, action, host);
        }
    }

    /// Say in the log, once a step and not from a quiet book, that a chain
    /// was cut.
    fn report_cut(&mut self, game: &str, rule: usize) {
        if self.quiet || self.now.warned {
            return;
        }
        self.now.warned = true;
        if self.now.total >= MAX_FIRINGS_PER_STEP {
            warn!(
                "Play: the games' rules fired {MAX_FIRINGS_PER_STEP} times in one step; nothing \
                 more runs in it (loops? `{game}` rule {} was next)",
                rule + 1
            );
        } else {
            warn!(
                "Play: a chain of the games' rules fired {MAX_FIRINGS_PER_CHAIN} times; the rest \
                 of it is dropped (a loop? `{game}` rule {} was next)",
                rule + 1
            );
        }
    }

    /// Run one action of `game`'s.
    fn act(&mut self, game: &str, action: &RuleAction, host: &mut impl RuleHost) {
        match action {
            RuleAction::Show(parts) => self.set_effect(&parts.piece, game, false),
            RuleAction::Hide(parts) => self.set_effect(&parts.piece, game, true),
            RuleAction::Sound(parts) => host.sound(parts.sound),
            RuleAction::Message(parts) if !parts.text.is_empty() => host.message(&parts.text),
            RuleAction::MoveTo(parts) if !parts.area.is_empty() && !self.now.restarting => {
                host.move_to(&parts.area, &|name| self.is_hidden(name));
            }
            RuleAction::BackToGate(parts) if !parts.course.is_empty() && !self.now.restarting => {
                host.back_to_gate(&parts.course, &|name| self.is_hidden(name));
            }
            RuleAction::StartTimer(parts) if !parts.timer.is_empty() => {
                self.timers.insert(
                    parts.timer.clone(),
                    Timer {
                        seconds: parts.seconds,
                        steps: 0,
                    },
                );
                self.now.touched.insert(parts.timer.clone());
                host.note(RuleEvent::TimerStarted {
                    timer: parts.timer.clone(),
                    seconds: parts.seconds,
                });
            }
            RuleAction::StopTimer(parts) => {
                if self.timers.remove(&parts.timer).is_some() {
                    host.note(RuleEvent::TimerStopped {
                        timer: parts.timer.clone(),
                    });
                }
                self.now.touched.insert(parts.timer.clone());
            }
            RuleAction::StopRun(_) => host.stop_run(),
            RuleAction::StartOver(parts) => self.start_over(&parts.game, false, host),
            _ => {}
        }
    }

    fn set_effect(&mut self, piece: &str, game: &str, hides: bool) {
        if piece.is_empty() {
            return;
        }
        self.seq += 1;
        self.effects
            .entry(piece.to_owned())
            .or_default()
            .insert(game.to_owned(), (self.seq, hides));
    }

    /// Whether the piece named `piece` is hidden: its latest effect hides
    /// it.
    pub(crate) fn is_hidden(&self, piece: &str) -> bool {
        self.effects.get(piece).is_some_and(latest_hides)
    }

    /// Every piece name hidden.
    #[cfg(test)]
    pub(crate) fn hidden(&self) -> BTreeSet<String> {
        self.hiders().into_keys().collect()
    }

    /// Every piece name hidden, each with the game whose latest effect hid
    /// it (#2021): what the World Editor names over a hidden piece, and the
    /// agent's `status.play.hidden`.
    pub(crate) fn hiders(&self) -> BTreeMap<String, String> {
        self.effects
            .iter()
            .filter_map(|(piece, games)| {
                let (game, _) = games
                    .iter()
                    .max_by_key(|(_, (seq, _))| *seq)
                    .filter(|(_, (_, hides))| *hides)?;
                Some((piece.clone(), game.clone()))
            })
            .collect()
    }

    /// The timers running, by name, with the time each has left at `dt` a
    /// counted step.
    pub(crate) fn timers(&self, dt: f64) -> Vec<TimerProgress> {
        self.timers
            .iter()
            .map(|(name, timer)| TimerProgress {
                timer: name.clone(),
                seconds_left: timer.left(dt),
            })
            .collect()
    }
}

/// Whether one game's effects on a piece leave it hidden: the latest hides.
fn latest_hides(games: &BTreeMap<String, (u64, bool)>) -> bool {
    games
        .values()
        .max_by_key(|(seq, _)| *seq)
        .is_some_and(|(_, hides)| *hides)
}

/// Whether `what` fires `rule`, given its state `mark`: see the triggers in
/// [`super`]'s module docs.
fn judge_rule(rule: &Rule, mark: &mut Mark, what: Happening) -> Option<Fire> {
    use Happening as H;
    let fires = |yes: bool| yes.then_some(Fire::Then);
    match (&rule.when, what) {
        (RuleTrigger::Entered(parts), H::Entered(area)) => {
            if !parts.areas.iter().any(|listed| listed == area) {
                return None;
            }
            match parts.mode {
                EnterMode::Any => Some(Fire::Then),
                EnterMode::All => {
                    mark.entered.insert(area.to_owned());
                    let all = parts
                        .areas
                        .iter()
                        .all(|listed| mark.entered.contains(listed));
                    if all {
                        mark.entered.clear();
                    }
                    fires(all)
                }
                EnterMode::Order => {
                    let areas = &parts.areas;
                    if areas.get(mark.done).is_some_and(|next| next == area) {
                        mark.done += 1;
                        mark.just_passed = Some(area.to_owned());
                        if mark.done == areas.len() {
                            mark.done = 0;
                            return Some(Fire::Then);
                        }
                        None
                    } else if mark.just_passed.as_deref() == Some(area) {
                        // Back into the area just passed: no wrong step.
                        None
                    } else {
                        // A wrong step: the progress clears, and the list's
                        // first area counts as its first step.
                        let first = areas.first().is_some_and(|first| first == area);
                        mark.done = usize::from(first);
                        mark.just_passed = first.then(|| area.to_owned());
                        Some(Fire::Wrong)
                    }
                }
                EnterMode::Unknown => None,
            }
        }
        (RuleTrigger::Left(parts), H::Left(area)) => {
            fires(parts.areas.iter().any(|listed| listed == area))
        }
        (RuleTrigger::PieceFound(parts), H::Play(PlayEvent::PieceFound { hunt, .. }, _)) => {
            fires(parts.hunt == *hunt)
        }
        (RuleTrigger::HuntCompleted(parts), H::Play(PlayEvent::HuntCompleted { hunt, .. }, _)) => {
            fires(parts.hunt == *hunt)
        }
        (RuleTrigger::RunStarted(parts), H::Play(PlayEvent::RunStarted { course, .. }, _)) => {
            fires(parts.course == *course)
        }
        (RuleTrigger::RunFinished(parts), H::Play(PlayEvent::RunFinished { course, .. }, _)) => {
            fires(parts.course == *course)
        }
        (RuleTrigger::GatePassed(parts), H::Play(PlayEvent::GatePassed { course, .. }, order)) => {
            fires(parts.course == *course && parts.gate.is_none_or(|gate| Some(gate) == order))
        }
        (RuleTrigger::TimerRanOut(parts), H::TimerRanOut(timer)) => fires(parts.timer == timer),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{
        AreaParts, CourseParts, EnteredParts, GameParts, GateParts, HuntParts, LeftParts,
        MessageParts, NoParts, PieceParts, SoundParts, StartTimerParts, TimerParts,
    };

    const DT: f64 = 1.0 / 64.0;

    /// A host that writes down what it was asked, one line a call.
    #[derive(Default)]
    struct Log(Vec<String>);

    impl RuleHost for Log {
        fn sound(&mut self, sound: RuleSound) {
            self.0.push(format!("sound {sound:?}"));
        }
        fn message(&mut self, text: &str) {
            self.0.push(format!("message {text}"));
        }
        fn move_to(&mut self, area: &str, hidden: &dyn Fn(&str) -> bool) {
            self.0
                .push(format!("move_to {area} hidden={}", hidden(area)));
        }
        fn back_to_gate(&mut self, course: &str, _: &dyn Fn(&str) -> bool) {
            self.0.push(format!("back_to_gate {course}"));
        }
        fn stop_run(&mut self) {
            self.0.push("stop_run".into());
        }
        fn start_hunt_over(&mut self, hunt: &str) {
            self.0.push(format!("hunt over {hunt}"));
        }
        fn end_course_run(&mut self, course: &str) {
            self.0.push(format!("course over {course}"));
        }
        fn started_over(&mut self, game: &str) {
            self.0.push(format!("started over {game}"));
        }
        fn note(&mut self, event: RuleEvent) {
            self.0.push(match event {
                RuleEvent::RuleFired { game, rule, wrong } => {
                    format!("fired {game} {rule}{}", if wrong { " wrong" } else { "" })
                }
                RuleEvent::TimerStarted { timer, seconds } => format!("timer {timer} {seconds}"),
                RuleEvent::TimerRanOut { timer } => format!("ran out {timer}"),
                RuleEvent::TimerStopped { timer } => format!("stopped {timer}"),
            });
        }
    }

    impl Log {
        fn take(&mut self) -> Vec<String> {
            std::mem::take(&mut self.0)
        }
    }

    fn rule(when: RuleTrigger, then: Vec<RuleAction>) -> Rule {
        Rule::new(when, then)
    }

    fn every(mut rule: Rule) -> Rule {
        rule.repeat = RuleRepeat::Every;
        rule
    }

    fn begins() -> RuleTrigger {
        RuleTrigger::VisitBegan(NoParts::default())
    }

    fn entered(areas: &[&str], mode: EnterMode) -> RuleTrigger {
        RuleTrigger::Entered(EnteredParts {
            areas: areas.iter().map(|a| a.to_string()).collect(),
            mode,
            ..Default::default()
        })
    }

    fn show(piece: &str) -> RuleAction {
        RuleAction::Show(PieceParts {
            piece: piece.into(),
            ..Default::default()
        })
    }

    fn hide(piece: &str) -> RuleAction {
        RuleAction::Hide(PieceParts {
            piece: piece.into(),
            ..Default::default()
        })
    }

    fn say(text: &str) -> RuleAction {
        RuleAction::Message(MessageParts {
            text: text.into(),
            ..Default::default()
        })
    }

    fn start_over(game: &str) -> RuleAction {
        RuleAction::StartOver(GameParts {
            game: game.into(),
            ..Default::default()
        })
    }

    fn start_timer(timer: &str, seconds: u32) -> RuleAction {
        RuleAction::StartTimer(StartTimerParts {
            timer: timer.into(),
            seconds,
            ..Default::default()
        })
    }

    fn book(games: Vec<(&str, Vec<Rule>)>) -> RuleBook {
        let games: BTreeMap<String, RulesParams> = games
            .into_iter()
            .map(|(name, rules)| {
                (
                    name.to_owned(),
                    RulesParams {
                        rules,
                        ..Default::default()
                    },
                )
            })
            .collect();
        let mut book = RuleBook::default();
        book.load(&games);
        book
    }

    fn restart(book: &mut RuleBook, log: &mut Log) {
        book.step(
            &StepInput {
                restart: true,
                dt: DT,
                ..Default::default()
            },
            log,
        );
    }

    fn cross(book: &mut RuleBook, log: &mut Log, crossings: &[Crossing]) {
        book.step(
            &StepInput {
                counted: true,
                dt: DT,
                crossings,
                ..Default::default()
            },
            log,
        );
    }

    fn enter(book: &mut RuleBook, log: &mut Log, area: &str) {
        cross(book, log, &[Crossing::Entered(area.into())]);
    }

    fn event(book: &mut RuleBook, log: &mut Log, event: PlayEvent, order: Option<u32>) {
        book.step(
            &StepInput {
                counted: true,
                dt: DT,
                events: &[(event, order)],
                ..Default::default()
            },
            log,
        );
    }

    /// The visit begins: the pieces it hides are hidden, and a show after a
    /// hide wins by being later; a game's later effect wins over another's.
    #[test]
    fn the_visit_begins_hides_and_the_latest_effect_wins() {
        let mut book = book(vec![
            (
                "Garden",
                vec![rule(begins(), vec![hide("gold"), hide("gate")])],
            ),
            ("Tour", vec![rule(begins(), vec![show("gate"), hide("m2")])]),
        ]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        assert_eq!(
            book.hidden(),
            BTreeSet::from(["gold".to_owned(), "m2".to_owned()]),
            "Tour runs after Garden and shows the gate"
        );
        // Each hidden piece names the game whose latest effect hid it
        // (#2021); the gate, shown last, names none.
        assert_eq!(
            book.hiders(),
            BTreeMap::from([
                ("gold".to_owned(), "Garden".to_owned()),
                ("m2".to_owned(), "Tour".to_owned()),
            ])
        );
        assert_eq!(log.take(), ["fired Garden 1", "fired Tour 1"]);
    }

    /// An order fires in order; a wrong step clears it and runs `wrong`;
    /// the list's first area restarts it; the area just passed entered
    /// again is no wrong step.
    #[test]
    fn an_order_fires_in_order_and_a_wrong_step_clears_it() {
        let mut plates = rule(
            entered(&["p1", "p2", "p3"], EnterMode::Order),
            vec![hide("bars")],
        );
        plates.wrong = vec![RuleAction::Sound(SoundParts {
            sound: RuleSound::Buzz,
            ..Default::default()
        })];
        let mut book = book(vec![("Tower", vec![plates])]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        enter(&mut book, &mut log, "p1");
        enter(&mut book, &mut log, "p1");
        assert!(log.take().is_empty(), "p1 again is the area just passed");
        enter(&mut book, &mut log, "p3");
        assert_eq!(log.take(), ["fired Tower 1 wrong", "sound Buzz"]);
        // Cleared: p2 now is out of order too.
        enter(&mut book, &mut log, "p2");
        assert_eq!(log.take(), ["fired Tower 1 wrong", "sound Buzz"]);
        // p1 after a wrong step is the first step, and so is a wrong
        // step's p1.
        enter(&mut book, &mut log, "p1");
        enter(&mut book, &mut log, "p2");
        enter(&mut book, &mut log, "p1");
        assert_eq!(log.take(), ["fired Tower 1 wrong", "sound Buzz"]);
        enter(&mut book, &mut log, "p2");
        enter(&mut book, &mut log, "nowhere");
        assert!(log.take().is_empty(), "an area not listed is no step");
        enter(&mut book, &mut log, "p3");
        assert_eq!(log.take(), ["fired Tower 1"]);
        assert!(book.is_hidden("bars"));
        // Once: done until the game starts over, wrong steps and all.
        enter(&mut book, &mut log, "p2");
        assert!(log.take().is_empty());
    }

    /// An order of `every` clears when it fires; its last area entered
    /// again is no wrong step.
    #[test]
    fn an_order_every_time_starts_afresh_and_its_last_area_is_no_wrong_step() {
        let mut plates = every(rule(entered(&["a", "b"], EnterMode::Order), vec![]));
        plates.wrong = vec![say("no")];
        let mut book = book(vec![("G", vec![plates])]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        for area in ["a", "b", "b", "a", "b"] {
            enter(&mut book, &mut log, area);
        }
        assert_eq!(log.take(), ["fired G 1", "fired G 1"]);
    }

    /// `all` fires on the last of its areas, in any order, an area twice
    /// counting once; `any` on each; `left` on leaving.
    #[test]
    fn all_any_and_left() {
        let mut book = book(vec![(
            "Lanterns",
            vec![
                rule(
                    entered(&["s1", "s2", "s3"], EnterMode::All),
                    vec![show("bridge")],
                ),
                every(rule(
                    entered(&["s1", "s2"], EnterMode::Any),
                    vec![say("lit")],
                )),
                rule(
                    RuleTrigger::Left(LeftParts {
                        areas: vec!["s3".into()],
                        ..Default::default()
                    }),
                    vec![say("bye")],
                ),
            ],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        enter(&mut book, &mut log, "s2");
        enter(&mut book, &mut log, "s2");
        enter(&mut book, &mut log, "s3");
        assert_eq!(
            log.take(),
            [
                "fired Lanterns 2",
                "message lit",
                "fired Lanterns 2",
                "message lit"
            ]
        );
        enter(&mut book, &mut log, "s1");
        assert_eq!(
            log.take(),
            ["fired Lanterns 1", "fired Lanterns 2", "message lit"]
        );
        cross(&mut book, &mut log, &[Crossing::Left("s3".into())]);
        assert_eq!(log.take(), ["fired Lanterns 3", "message bye"]);
    }

    /// The kit's events set rules off: a hunt's piece and its completion, a
    /// run's start and finish, a gate by its order or any gate.
    #[test]
    fn the_kits_events_set_rules_off() {
        let hunt = |hunt: &str| HuntParts {
            hunt: hunt.into(),
            ..Default::default()
        };
        let course = |course: &str| CourseParts {
            course: course.into(),
            ..Default::default()
        };
        let gate = |gate| {
            RuleTrigger::GatePassed(GateParts {
                course: "Lava".into(),
                gate,
                ..Default::default()
            })
        };
        let mut book = book(vec![(
            "G",
            vec![
                every(rule(RuleTrigger::PieceFound(hunt("Seeds")), vec![])),
                rule(
                    RuleTrigger::HuntCompleted(hunt("Seeds")),
                    vec![show("gold")],
                ),
                rule(RuleTrigger::RunStarted(course("Lava")), vec![]),
                rule(RuleTrigger::RunFinished(course("Lava")), vec![]),
                every(rule(gate(None), vec![])),
                every(rule(gate(Some(5)), vec![])),
            ],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        let found = |hunt: &str| PlayEvent::PieceFound {
            hunt: hunt.into(),
            found: 1,
            pieces: 2,
        };
        event(&mut book, &mut log, found("Other"), None);
        event(&mut book, &mut log, found("Seeds"), None);
        event(
            &mut book,
            &mut log,
            PlayEvent::HuntCompleted {
                hunt: "Seeds".into(),
                seconds: 1.0,
                pieces: 2,
            },
            None,
        );
        assert_eq!(log.take(), ["fired G 1", "fired G 2"]);
        assert!(!book.is_hidden("gold"));
        event(
            &mut book,
            &mut log,
            PlayEvent::RunStarted {
                course: "Lava".into(),
                gates: 3,
            },
            None,
        );
        let passed = |passed| PlayEvent::GatePassed {
            course: "Lava".into(),
            passed,
            gates: 3,
        };
        event(&mut book, &mut log, passed(1), Some(1));
        event(&mut book, &mut log, passed(3), Some(5));
        event(
            &mut book,
            &mut log,
            PlayEvent::RunFinished {
                course: "Lava".into(),
                seconds: 9.0,
            },
            None,
        );
        assert_eq!(
            log.take(),
            [
                "fired G 3",
                "fired G 5",
                "fired G 5",
                "fired G 6",
                "fired G 4"
            ]
        );
    }

    /// A timer runs out after its seconds of counted steps, once; a step
    /// not counted does not count; stopped, it never runs out; started
    /// again, it starts from the whole of its seconds.
    #[test]
    fn a_timer_runs_out_after_its_counted_steps() {
        let tower = vec![
            rule(begins(), vec![start_timer("Escape", 1)]),
            every(rule(
                RuleTrigger::TimerRanOut(TimerParts {
                    timer: "Escape".into(),
                    ..Default::default()
                }),
                vec![say("Time is up")],
            )),
        ];
        let mut book = book(vec![("Tower", tower)]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        assert_eq!(log.take(), ["fired Tower 1", "timer Escape 1"]);
        for _ in 0..63 {
            cross(&mut book, &mut log, &[]);
        }
        // Frozen: not counted.
        for _ in 0..10 {
            book.step(
                &StepInput {
                    dt: DT,
                    ..Default::default()
                },
                &mut log,
            );
        }
        assert!(log.take().is_empty());
        let left = book.timers(DT);
        assert_eq!(left.len(), 1);
        assert!((left[0].seconds_left - DT).abs() < 1e-9, "{left:?}");
        cross(&mut book, &mut log, &[]);
        assert_eq!(
            log.take(),
            ["ran out Escape", "fired Tower 2", "message Time is up"]
        );
        assert!(book.timers(DT).is_empty() && book.is_idle());
        for _ in 0..100 {
            cross(&mut book, &mut log, &[]);
        }
        assert!(log.take().is_empty(), "it ran out once");
    }

    /// `stop_timer` keeps a timer from running out.
    #[test]
    fn a_timer_stopped_never_runs_out() {
        let mut book = book(vec![(
            "Tower",
            vec![
                rule(begins(), vec![start_timer("Escape", 1)]),
                rule(
                    entered(&["door"], EnterMode::Any),
                    vec![RuleAction::StopTimer(TimerParts {
                        timer: "Escape".into(),
                        ..Default::default()
                    })],
                ),
            ],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        enter(&mut book, &mut log, "door");
        for _ in 0..200 {
            cross(&mut book, &mut log, &[]);
        }
        assert_eq!(
            log.take(),
            [
                "fired Tower 1",
                "timer Escape 1",
                "fired Tower 2",
                "stopped Escape"
            ]
        );
    }

    /// A game's start-over: its effects go and the others' stay, its marks
    /// clear, its timers stop, the hunts and courses it listens to start
    /// over, and "the visit begins" runs again.
    #[test]
    fn a_game_started_over_takes_its_own_effects_and_begins_again() {
        let seeds = HuntParts {
            hunt: "Seeds".into(),
            ..Default::default()
        };
        let mut book = book(vec![
            (
                "Garden",
                vec![
                    rule(begins(), vec![hide("gold")]),
                    rule(
                        RuleTrigger::HuntCompleted(seeds.clone()),
                        vec![show("gold"), hide("gate"), start_timer("T", 5)],
                    ),
                    rule(
                        RuleTrigger::RunStarted(CourseParts {
                            course: "Lap".into(),
                            ..Default::default()
                        }),
                        vec![],
                    ),
                ],
            ),
            ("Other", vec![rule(begins(), vec![hide("rock")])]),
        ]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        event(
            &mut book,
            &mut log,
            PlayEvent::HuntCompleted {
                hunt: "Seeds".into(),
                seconds: 1.0,
                pieces: 8,
            },
            None,
        );
        assert_eq!(
            book.hidden(),
            BTreeSet::from(["gate".to_owned(), "rock".to_owned()])
        );
        log.take();
        book.step(
            &StepInput {
                asked: &["Garden".to_owned()],
                dt: DT,
                ..Default::default()
            },
            &mut log,
        );
        assert_eq!(
            log.take(),
            [
                "started over Garden",
                "stopped T",
                "hunt over Seeds",
                "course over Lap",
                "fired Garden 1"
            ]
        );
        assert_eq!(
            book.hidden(),
            BTreeSet::from(["gold".to_owned(), "rock".to_owned()]),
            "the gate shows again; Other's rock stays hidden"
        );
        // It can complete again: its marks are cleared.
        event(
            &mut book,
            &mut log,
            PlayEvent::HuntCompleted {
                hunt: "Seeds".into(),
                seconds: 1.0,
                pieces: 8,
            },
            None,
        );
        assert!(log.take().iter().any(|line| line == "fired Garden 2"));
    }

    /// A hunt's start-over starts over every game listening to it, and
    /// going to a course's start every game listening to the course; the
    /// visitor is told only of a game asked for by its name.
    #[test]
    fn a_hunt_or_a_course_started_over_starts_its_listeners_over() {
        let mut book = book(vec![
            (
                "Garden",
                vec![
                    rule(begins(), vec![]),
                    rule(
                        RuleTrigger::PieceFound(HuntParts {
                            hunt: "Seeds".into(),
                            ..Default::default()
                        }),
                        vec![],
                    ),
                ],
            ),
            (
                "Lava",
                vec![rule(
                    RuleTrigger::GatePassed(GateParts {
                        course: "Lava Run".into(),
                        ..Default::default()
                    }),
                    vec![],
                )],
            ),
        ]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        log.take();
        book.step(
            &StepInput {
                asked: &["Seeds".to_owned()],
                course_starts: &["Lava Run".to_owned()],
                dt: DT,
                ..Default::default()
            },
            &mut log,
        );
        assert_eq!(
            log.take(),
            ["hunt over Seeds", "fired Garden 1", "course over Lava Run"]
        );
    }

    /// Two games that start each other over when the visit begins are cut
    /// at [`MAX_FIRINGS_PER_CHAIN`] firings, the rest of their chain
    /// dropped; the step goes on for the others, and the next step runs
    /// afresh.
    #[test]
    fn a_chain_of_start_overs_is_cut_at_the_cap() {
        let mut book = book(vec![
            (
                "A",
                vec![rule(begins(), vec![start_over("B"), say("after")])],
            ),
            ("B", vec![rule(begins(), vec![start_over("A")])]),
            (
                "C",
                vec![every(rule(entered(&["x"], EnterMode::Any), vec![]))],
            ),
        ]);
        let mut log = Log::default();
        book.step(
            &StepInput {
                restart: true,
                dt: DT,
                crossings: &[Crossing::Entered("x".into())],
                ..Default::default()
            },
            &mut log,
        );
        let lines = log.take();
        let fired = |game: &str| {
            lines
                .iter()
                .filter(|line| line.starts_with(&format!("fired {game} ")))
                .count()
        };
        assert_eq!(
            fired("A") + fired("B"),
            MAX_FIRINGS_PER_CHAIN as usize,
            "{lines:?}"
        );
        assert!(
            !lines.iter().any(|line| line == "message after"),
            "the rest of the chain is dropped: {lines:?}"
        );
        assert_eq!(fired("C"), 1, "C answers in a chain of its own");
        enter(&mut book, &mut log, "x");
        assert_eq!(log.take(), ["fired C 1"], "the next step runs afresh");
    }

    /// A game that loops keeps no other from its rules (critic M2): each
    /// game answers the visit's beginning in a chain of its own, so one
    /// after the looping game in name order still hides what it hides.
    #[test]
    fn a_game_that_loops_keeps_no_other_from_its_rules() {
        let mut book = book(vec![
            ("Arena", vec![rule(begins(), vec![start_over("Arena")])]),
            ("Garden", vec![rule(begins(), vec![hide("gold")])]),
        ]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        let lines = log.take();
        let arena = lines
            .iter()
            .filter(|line| line.starts_with("fired Arena"))
            .count();
        assert_eq!(arena, MAX_FIRINGS_PER_CHAIN as usize, "{lines:?}");
        assert!(
            lines.iter().any(|line| line == "fired Garden 1"),
            "{lines:?}"
        );
        assert_eq!(book.hidden(), BTreeSet::from(["gold".to_owned()]));
    }

    /// A step is cut at [`MAX_FIRINGS_PER_STEP`] firings, every chain
    /// together: in a world of games that all loop, nothing more runs.
    #[test]
    fn a_step_is_cut_at_its_own_cap() {
        let names: Vec<String> = (0..16).map(|k| format!("L{k:02}")).collect();
        let mut book = book(
            names
                .iter()
                .map(|name| (name.as_str(), vec![rule(begins(), vec![start_over(name)])]))
                .collect(),
        );
        let mut log = Log::default();
        restart(&mut book, &mut log);
        let fired = log
            .take()
            .iter()
            .filter(|line| line.starts_with("fired"))
            .count();
        assert_eq!(fired, MAX_FIRINGS_PER_STEP as usize);
    }

    /// A game's start-over starts over the games that name a hunt or a
    /// course it names (critic M3): the hunt starts over once, and every
    /// game keeping count of it starts afresh - its effects taken away,
    /// "the visit begins" run in name order - and answers it again; a game
    /// naming none of them is left be.
    #[test]
    fn a_game_started_over_starts_over_the_games_sharing_its_hunt() {
        let completed = || {
            RuleTrigger::HuntCompleted(HuntParts {
                hunt: "Seeds".into(),
                ..Default::default()
            })
        };
        let mut book = book(vec![
            (
                "Fountain",
                vec![
                    rule(begins(), vec![hide("fountain")]),
                    rule(completed(), vec![show("fountain")]),
                ],
            ),
            (
                "Garden",
                vec![
                    rule(begins(), vec![hide("gold")]),
                    rule(completed(), vec![show("gold")]),
                ],
            ),
            ("Other", vec![rule(begins(), vec![hide("rock")])]),
        ]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        let complete = |book: &mut RuleBook, log: &mut Log| {
            event(
                book,
                log,
                PlayEvent::HuntCompleted {
                    hunt: "Seeds".into(),
                    seconds: 1.0,
                    pieces: 8,
                },
                None,
            );
        };
        complete(&mut book, &mut log);
        assert_eq!(book.hidden(), BTreeSet::from(["rock".to_owned()]));
        log.take();
        book.step(
            &StepInput {
                asked: &["Garden".to_owned()],
                dt: DT,
                ..Default::default()
            },
            &mut log,
        );
        assert_eq!(
            log.take(),
            [
                "started over Garden",
                "hunt over Seeds",
                "fired Fountain 1",
                "fired Garden 1"
            ]
        );
        assert_eq!(
            book.hidden(),
            BTreeSet::from(["fountain".to_owned(), "gold".to_owned(), "rock".to_owned()]),
            "Other is not started over"
        );
        complete(&mut book, &mut log);
        assert_eq!(
            log.take(),
            ["fired Fountain 2", "fired Garden 2"],
            "both answer it again"
        );
    }

    /// A timer stopped, or started again, in the step it runs out does not
    /// run out (critic L2): the plate solved in the last step stops the
    /// clock, and the bell rung then starts it afresh.
    #[test]
    fn a_timer_stopped_or_started_again_as_it_runs_out_does_not_run_out() {
        let escape = || TimerParts {
            timer: "Escape".into(),
            ..Default::default()
        };
        let mut book = book(vec![(
            "Tower",
            vec![
                rule(begins(), vec![start_timer("Escape", 1)]),
                rule(
                    entered(&["plate"], EnterMode::Any),
                    vec![RuleAction::StopTimer(escape())],
                ),
                every(rule(
                    entered(&["bell"], EnterMode::Any),
                    vec![start_timer("Escape", 1)],
                )),
                every(rule(
                    RuleTrigger::TimerRanOut(escape()),
                    vec![say("Time is up")],
                )),
            ],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        for _ in 0..63 {
            cross(&mut book, &mut log, &[]);
        }
        log.take();
        enter(&mut book, &mut log, "plate");
        assert_eq!(log.take(), ["fired Tower 2", "stopped Escape"]);
        assert!(book.is_idle());

        enter(&mut book, &mut log, "bell");
        for _ in 0..63 {
            cross(&mut book, &mut log, &[]);
        }
        log.take();
        enter(&mut book, &mut log, "bell");
        assert_eq!(log.take(), ["fired Tower 3", "timer Escape 1"]);
        assert_eq!(book.timers(DT).len(), 1, "running afresh");
        for _ in 0..64 {
            cross(&mut book, &mut log, &[]);
        }
        assert_eq!(
            log.take(),
            ["ran out Escape", "fired Tower 4", "message Time is up"]
        );
    }

    /// A restart of everything moves nobody: arrival, a rebuild or an edit
    /// runs "the visit begins" without its moves - the world's landing set
    /// the body down, or the visitor is editing where it stands - while
    /// the game started over moves the body as its rules say.
    #[test]
    fn a_restart_of_everything_moves_nobody() {
        let mut book = book(vec![(
            "Tower",
            vec![rule(
                begins(),
                vec![
                    RuleAction::MoveTo(AreaParts {
                        area: "hall".into(),
                        ..Default::default()
                    }),
                    RuleAction::BackToGate(CourseParts {
                        course: "Lap".into(),
                        ..Default::default()
                    }),
                    say("Welcome"),
                ],
            )],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        assert_eq!(log.take(), ["fired Tower 1", "message Welcome"]);
        book.step(
            &StepInput {
                asked: &["Tower".to_owned()],
                dt: DT,
                ..Default::default()
            },
            &mut log,
        );
        assert_eq!(
            log.take(),
            [
                "started over Tower",
                "fired Tower 1",
                "move_to hall hidden=false",
                "back_to_gate Lap",
                "message Welcome"
            ]
        );
    }

    /// The moves, the run's end and the sounds go to the host, the move
    /// told whether its area is hidden as the step stands.
    #[test]
    fn the_world_s_actions_go_to_the_host() {
        let mut book = book(vec![(
            "Lava",
            vec![every(rule(
                entered(&["lava"], EnterMode::Any),
                vec![
                    hide("door"),
                    RuleAction::MoveTo(AreaParts {
                        area: "door".into(),
                        ..Default::default()
                    }),
                    RuleAction::BackToGate(CourseParts {
                        course: "Lava Run".into(),
                        ..Default::default()
                    }),
                    RuleAction::StopRun(NoParts::default()),
                    RuleAction::Sound(SoundParts {
                        sound: RuleSound::Gong,
                        ..Default::default()
                    }),
                    say(""),
                ],
            ))],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        enter(&mut book, &mut log, "lava");
        assert_eq!(
            log.take(),
            [
                "fired Lava 1",
                "move_to door hidden=true",
                "back_to_gate Lava Run",
                "stop_run",
                "sound Gong"
            ]
        );
    }

    /// Arrival and every edit: every effect and timer gone, then each
    /// game's "the visit begins" again.
    #[test]
    fn a_restart_clears_every_effect_and_timer() {
        let mut book = book(vec![(
            "G",
            vec![
                rule(begins(), vec![hide("a")]),
                rule(
                    entered(&["x"], EnterMode::Any),
                    vec![hide("b"), show("a"), start_timer("T", 9)],
                ),
            ],
        )]);
        let mut log = Log::default();
        restart(&mut book, &mut log);
        enter(&mut book, &mut log, "x");
        assert_eq!(book.hidden(), BTreeSet::from(["b".to_owned()]));
        log.take();
        restart(&mut book, &mut log);
        assert_eq!(log.take(), ["stopped T", "fired G 1"]);
        assert_eq!(book.hidden(), BTreeSet::from(["a".to_owned()]));
        enter(&mut book, &mut log, "x");
        assert_eq!(log.take()[0], "fired G 2", "it may fire again");
    }
}
