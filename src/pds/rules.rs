//! A game's rules (#2019, Play Kit 2 phase A, Group 34): the body of
//! [`GeneratorKind::Rules`](super::generator::GeneratorKind::Rules).
//!
//! A **game** is one piece of this kind, named in the World Editor's list by
//! the game's name ("Tower", "Garden"). It holds up to
//! [`MAX_RULES_PER_GAME`](crate::pds::sanitize::limits::MAX_RULES_PER_GAME)
//! [`Rule`]s, each a trigger ([`RuleTrigger`], `when`) and the actions it
//! runs ([`RuleAction`], `then`), picked from fixed lists rather than
//! written in a language, so a hostile record still cannot crash anyone. A
//! game draws nothing and needs no placement: what runs it is
//! [`crate::play`]'s (round 2, #2020), and [`crate::play::check`] says what
//! is missing or wrong in it. This module is only the record.
//!
//! **Names.** A rule names other pieces by their names in the World Editor's
//! list - the keys of [`RoomRecord::generators`](super::room::RoomRecord),
//! the only stable handle a piece has: a `piece` to show or hide, the
//! `areas` and `area` (pieces holding a zone of the role
//! [`ZoneRole::Area`](super::play::ZoneRole::Area)), a `game` to start
//! over. These are cleaned and capped as the keys are, and follow a key
//! when the sanitiser or the editor renames it. A `hunt`, a `course` and a
//! `timer` are play names, cleaned and capped as a course's or a hunt's
//! name is.
//!
//! **Open, and loud rather than lossy**, as the play pieces are
//! ([`super::play`]): the trigger and the action are open unions tagged by
//! `on` and `do`, and every value with a choice (`mode`, `repeat`,
//! `seen_by`, `sound`) a plain lower-case string with an `Unknown` arm, so
//! one a newer client adds decodes here as `Unknown`; a field this build
//! does not know, at any level, is kept by name in an [`UnknownFields`].
//! Either makes the whole game inert in this build
//! ([`RulesParams::is_inert`]) - never a guess at the newer meaning - and
//! stops the piece serialising, so the world's save and broadcast are
//! refused with a sentence (#1111) instead of dropping what the newer
//! client wrote.
//!
//! **A known field is kept where it means nothing** (`wrong` on a trigger
//! that is not an order of areas): a later build may give it a meaning, and
//! a build that dropped it on save would lose it silently. The check says
//! where one stands.
//!
//! Defaults stay off the wire (#695): a rule's `repeat` (`"once"`), its
//! `seen_by` (`"visitor"`), an `entered` trigger's `mode` (`"any"`), a
//! `gate_passed` trigger's absent `gate` (any gate), and every empty name
//! or list. A timer's `seconds` and a sound's `sound` are always written.

use serde::{Deserialize, Deserializer, Serialize};

use super::generator::Generator;
use super::play::{FieldsOf, UnknownFields};

/// The owner of the [`UnknownFields`] at every level of a game's rules, for
/// the refusal's sentence: "the rules piece field `x` cannot be
/// serialized".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RulesPiece;

impl FieldsOf for RulesPiece {
    const NOUN: &'static str = "rules piece";
}

/// The fields a part of a game's rules carried that this build does not
/// know.
pub type RuleFields = UnknownFields<RulesPiece>;

/// How an `entered` trigger reads its list of areas.
///
/// An `Unknown` mode (one a newer client added) makes the game inert.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum EnterMode {
    /// Entering any one of them. The default, left off the wire.
    #[default]
    Any,
    /// Having entered every one of them, in any order.
    All,
    /// Entering them in the listed order; entering a listed area out of
    /// order resets the progress and runs the rule's `wrong` actions.
    Order,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl EnterMode {
    /// Wire elision predicate: the default mode stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// How often a rule fires.
///
/// An `Unknown` value makes the game inert.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuleRepeat {
    /// Once a visit (until the game starts over). The default, left off
    /// the wire.
    #[default]
    Once,
    /// Every time its trigger happens.
    Every,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl RuleRepeat {
    /// Wire elision predicate: the default stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Who sees a rule's effects.
///
/// Only the visitor who set it off, in this build: phase F (#2016) brings
/// "everyone", which this build reads as `Unknown`, making the game inert
/// rather than showing one visitor what was meant for all.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuleSeenBy {
    /// The visitor who set it off, locally; nothing goes over the relay.
    /// The default, left off the wire.
    #[default]
    Visitor,
    #[serde(other, skip_serializing)]
    Unknown,
}

impl RuleSeenBy {
    /// Wire elision predicate: the default stays off the wire.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// A sound a rule plays, from a short built-in list.
///
/// An `Unknown` sound makes the game inert.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum RuleSound {
    /// The default (always written).
    #[default]
    Chime,
    Bell,
    Gong,
    Door,
    Click,
    Buzz,
    Fanfare,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// The parts of a trigger or an action that has none of its own
/// (`visit_began`, `stop_run`): only the fields this build does not know.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct NoParts {
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// An `entered` trigger's parts.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct EnteredParts {
    /// The areas, by piece name, at most
    /// [`MAX_RULE_AREAS`](crate::pds::sanitize::limits::MAX_RULE_AREAS).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub areas: Vec<String>,
    /// Any of them, all of them, or in order. Default any, left off the
    /// wire.
    #[serde(default, skip_serializing_if = "EnterMode::is_default")]
    pub mode: EnterMode,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A `left` trigger's parts: any one of the areas left.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct LeftParts {
    /// The areas, by piece name, at most
    /// [`MAX_RULE_AREAS`](crate::pds::sanitize::limits::MAX_RULE_AREAS).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub areas: Vec<String>,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A hunt's name, for `piece_found` and `hunt_completed`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct HuntParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hunt: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A course's name, for `run_started`, `run_finished` and the
/// `back_to_gate` action.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct CourseParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub course: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A `gate_passed` trigger's parts.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct GateParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub course: String,
    /// The gate with this order, 1 to
    /// [`MAX_GATE_ORDER`](crate::pds::sanitize::limits::MAX_GATE_ORDER);
    /// absent (the default, off the wire) means any gate. Read wide, as a
    /// zone's order is.
    #[serde(
        default,
        deserialize_with = "gate_wide",
        skip_serializing_if = "Option::is_none"
    )]
    pub gate: Option<u32>,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A timer's name, for `timer_ran_out` and the `stop_timer` action.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct TimerParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub timer: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A piece's name, for `show` and `hide`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct PieceParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub piece: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A `sound` action's parts.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SoundParts {
    /// Always written: no sound is more the default than another.
    #[serde(default)]
    pub sound: RuleSound,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A `message` action's parts.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct MessageParts {
    /// A line on the screen, cleaned as a name is and at most
    /// [`MAX_RULE_TEXT_CHARS`](crate::pds::sanitize::limits::MAX_RULE_TEXT_CHARS)
    /// characters.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// An area's name, for `move_to`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct AreaParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub area: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

/// A `start_timer` action's parts.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StartTimerParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub timer: String,
    /// How long it runs, in whole seconds,
    /// [`MIN_RULE_TIMER_S`](crate::pds::sanitize::limits::MIN_RULE_TIMER_S)
    /// to [`MAX_RULE_TIMER_S`](crate::pds::sanitize::limits::MAX_RULE_TIMER_S).
    /// Always written; a minute when left out. Read wide, so a count out of
    /// a `u32`'s range is the sanitiser's to clamp.
    #[serde(default = "default_timer_seconds", deserialize_with = "seconds_wide")]
    pub seconds: u32,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

impl Default for StartTimerParts {
    fn default() -> Self {
        Self {
            timer: String::new(),
            seconds: default_timer_seconds(),
            unknown: RuleFields::default(),
        }
    }
}

/// A game's name, for `start_over`.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct GameParts {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub game: String,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

fn default_timer_seconds() -> u32 {
    60
}

/// A count read wide, then saturating (the rule of #1119), as a zone's
/// order is: never a parse failure that throws the whole world away.
fn saturating_u32(wide: i64) -> u32 {
    u32::try_from(wide.max(0)).unwrap_or(u32::MAX)
}

fn seconds_wide<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    Ok(saturating_u32(i64::deserialize(d)?))
}

fn gate_wide<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    Ok(Option::<i64>::deserialize(d)?.map(saturating_u32))
}

/// What sets a rule off: one of a fixed list, tagged by `on`.
///
/// An `Unknown` trigger (one a newer client added) makes the game inert;
/// its parts are not kept, and it cannot be written back.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "on", rename_all = "snake_case")]
pub enum RuleTrigger {
    /// The visit begins: on arrival, after an edit rebuilds the world, and
    /// when the game starts over. Where a game says what starts hidden.
    VisitBegan(NoParts),
    /// An area entered: any of them, all of them, or in order.
    Entered(EnteredParts),
    /// One of the areas left.
    Left(LeftParts),
    /// A piece of the hunt found.
    PieceFound(HuntParts),
    /// The last piece of the hunt found.
    HuntCompleted(HuntParts),
    /// A run of the course started.
    RunStarted(CourseParts),
    /// A run of the course finished.
    RunFinished(CourseParts),
    /// A gate of the course passed: any gate, or the one of `gate`'s order.
    GatePassed(GateParts),
    /// A timer ran out.
    TimerRanOut(TimerParts),
    #[serde(other, skip_serializing)]
    Unknown,
}

impl RuleTrigger {
    /// The trigger's `on`, as the record spells it (`"unknown"` for one
    /// this build does not know).
    pub fn word(&self) -> &'static str {
        match self {
            Self::VisitBegan(_) => "visit_began",
            Self::Entered(_) => "entered",
            Self::Left(_) => "left",
            Self::PieceFound(_) => "piece_found",
            Self::HuntCompleted(_) => "hunt_completed",
            Self::RunStarted(_) => "run_started",
            Self::RunFinished(_) => "run_finished",
            Self::GatePassed(_) => "gate_passed",
            Self::TimerRanOut(_) => "timer_ran_out",
            Self::Unknown => "unknown",
        }
    }

    /// The fields of the trigger this build does not know, by name.
    pub fn unknown_fields(&self) -> &[String] {
        match self {
            Self::VisitBegan(p) => p.unknown.names(),
            Self::Entered(p) => p.unknown.names(),
            Self::Left(p) => p.unknown.names(),
            Self::PieceFound(p) | Self::HuntCompleted(p) => p.unknown.names(),
            Self::RunStarted(p) | Self::RunFinished(p) => p.unknown.names(),
            Self::GatePassed(p) => p.unknown.names(),
            Self::TimerRanOut(p) => p.unknown.names(),
            Self::Unknown => &[],
        }
    }

    /// The areas an `entered` or a `left` trigger names; empty for any
    /// other.
    pub fn areas(&self) -> &[String] {
        match self {
            Self::Entered(p) => &p.areas,
            Self::Left(p) => &p.areas,
            _ => &[],
        }
    }

    /// The hunt a hunt's trigger names.
    pub fn hunt(&self) -> Option<&str> {
        match self {
            Self::PieceFound(p) | Self::HuntCompleted(p) => Some(&p.hunt),
            _ => None,
        }
    }

    /// The course a course's trigger names.
    pub fn course(&self) -> Option<&str> {
        match self {
            Self::RunStarted(p) | Self::RunFinished(p) => Some(&p.course),
            Self::GatePassed(p) => Some(&p.course),
            _ => None,
        }
    }

    /// The timer a `timer_ran_out` trigger waits for.
    pub fn timer(&self) -> Option<&str> {
        match self {
            Self::TimerRanOut(p) => Some(&p.timer),
            _ => None,
        }
    }

    /// Whether this is an `entered` trigger of the mode order: the only
    /// trigger a rule's `wrong` actions run for.
    pub fn is_order(&self) -> bool {
        matches!(self, Self::Entered(p) if p.mode == EnterMode::Order)
    }

    /// Whether the trigger holds anything this build does not know: it is
    /// one, or it has a field or a mode this build cannot read.
    pub fn holds_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
            || matches!(self, Self::Entered(p) if p.mode == EnterMode::Unknown)
            || !self.unknown_fields().is_empty()
    }

    /// Visit each piece name the trigger holds (its areas).
    fn root_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Self::Entered(p) => p.areas.iter_mut().for_each(f),
            Self::Left(p) => p.areas.iter_mut().for_each(f),
            _ => {}
        }
    }

    /// Visit each play name the trigger holds (a hunt, a course, a timer).
    fn play_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Self::PieceFound(p) | Self::HuntCompleted(p) => f(&mut p.hunt),
            Self::RunStarted(p) | Self::RunFinished(p) => f(&mut p.course),
            Self::GatePassed(p) => f(&mut p.course),
            Self::TimerRanOut(p) => f(&mut p.timer),
            _ => {}
        }
    }
}

/// What a rule does: one of a fixed list, tagged by `do`.
///
/// An `Unknown` action (one a newer client added) makes the game inert;
/// its parts are not kept, and it cannot be written back.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum RuleAction {
    /// Show a piece.
    Show(PieceParts),
    /// Hide a piece: not drawn, not colliding, not entered, not found.
    Hide(PieceParts),
    /// Play a built-in sound at the visitor.
    Sound(SoundParts),
    /// A line on the screen.
    Message(MessageParts),
    /// Move the visitor to an area.
    MoveTo(AreaParts),
    /// Move the visitor back to the last gate of the course's run under
    /// way; the run goes on.
    BackToGate(CourseParts),
    /// Start a timer, or start it again.
    StartTimer(StartTimerParts),
    /// Stop a timer.
    StopTimer(TimerParts),
    /// Stop the run under way, without a time.
    StopRun(NoParts),
    /// Start a game over.
    StartOver(GameParts),
    #[serde(other, skip_serializing)]
    Unknown,
}

impl RuleAction {
    /// The action's `do`, as the record spells it (`"unknown"` for one this
    /// build does not know).
    pub fn word(&self) -> &'static str {
        match self {
            Self::Show(_) => "show",
            Self::Hide(_) => "hide",
            Self::Sound(_) => "sound",
            Self::Message(_) => "message",
            Self::MoveTo(_) => "move_to",
            Self::BackToGate(_) => "back_to_gate",
            Self::StartTimer(_) => "start_timer",
            Self::StopTimer(_) => "stop_timer",
            Self::StopRun(_) => "stop_run",
            Self::StartOver(_) => "start_over",
            Self::Unknown => "unknown",
        }
    }

    /// The fields of the action this build does not know, by name.
    pub fn unknown_fields(&self) -> &[String] {
        match self {
            Self::Show(p) | Self::Hide(p) => p.unknown.names(),
            Self::Sound(p) => p.unknown.names(),
            Self::Message(p) => p.unknown.names(),
            Self::MoveTo(p) => p.unknown.names(),
            Self::BackToGate(p) => p.unknown.names(),
            Self::StartTimer(p) => p.unknown.names(),
            Self::StopTimer(p) => p.unknown.names(),
            Self::StopRun(p) => p.unknown.names(),
            Self::StartOver(p) => p.unknown.names(),
            Self::Unknown => &[],
        }
    }

    /// The piece a `show` or a `hide` names.
    pub fn piece(&self) -> Option<&str> {
        match self {
            Self::Show(p) | Self::Hide(p) => Some(&p.piece),
            _ => None,
        }
    }

    /// The area a `move_to` names.
    pub fn area(&self) -> Option<&str> {
        match self {
            Self::MoveTo(p) => Some(&p.area),
            _ => None,
        }
    }

    /// The course a `back_to_gate` names.
    pub fn course(&self) -> Option<&str> {
        match self {
            Self::BackToGate(p) => Some(&p.course),
            _ => None,
        }
    }

    /// The timer a `start_timer` or a `stop_timer` names.
    pub fn timer(&self) -> Option<&str> {
        match self {
            Self::StartTimer(p) => Some(&p.timer),
            Self::StopTimer(p) => Some(&p.timer),
            _ => None,
        }
    }

    /// The game a `start_over` names.
    pub fn game(&self) -> Option<&str> {
        match self {
            Self::StartOver(p) => Some(&p.game),
            _ => None,
        }
    }

    /// Whether the action holds anything this build does not know: it is
    /// one, or it has a field or a sound this build cannot read.
    pub fn holds_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
            || matches!(self, Self::Sound(p) if p.sound == RuleSound::Unknown)
            || !self.unknown_fields().is_empty()
    }

    /// Visit each piece name the action holds (a piece, an area, a game).
    fn root_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Self::Show(p) | Self::Hide(p) => f(&mut p.piece),
            Self::MoveTo(p) => f(&mut p.area),
            Self::StartOver(p) => f(&mut p.game),
            _ => {}
        }
    }

    /// Visit each play name the action holds (a course, a timer).
    fn play_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        match self {
            Self::BackToGate(p) => f(&mut p.course),
            Self::StartTimer(p) => f(&mut p.timer),
            Self::StopTimer(p) => f(&mut p.timer),
            _ => {}
        }
    }
}

/// One rule of a game: when its trigger happens, its actions run in their
/// listed order.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Rule {
    /// The trigger. Required: a rule without one would have to guess.
    pub when: RuleTrigger,
    /// The actions, at most
    /// [`MAX_RULE_ACTIONS`](crate::pds::sanitize::limits::MAX_RULE_ACTIONS).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<RuleAction>,
    /// The actions run on a wrong step of an order of areas, at most
    /// [`MAX_RULE_ACTIONS`](crate::pds::sanitize::limits::MAX_RULE_ACTIONS).
    /// Kept on any other trigger, where they never run (see the module
    /// docs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrong: Vec<RuleAction>,
    /// Once a visit, or every time. Default once, left off the wire.
    #[serde(default, skip_serializing_if = "RuleRepeat::is_default")]
    pub repeat: RuleRepeat,
    /// Who sees its effects. Default the visitor, left off the wire.
    #[serde(default, skip_serializing_if = "RuleSeenBy::is_default")]
    pub seen_by: RuleSeenBy,
    #[serde(flatten)]
    pub unknown: RuleFields,
}

impl Rule {
    /// A rule of `when` running `then`, every other part at its default.
    pub fn new(when: RuleTrigger, then: Vec<RuleAction>) -> Self {
        Self {
            when,
            then,
            wrong: Vec::new(),
            repeat: RuleRepeat::default(),
            seen_by: RuleSeenBy::default(),
            unknown: RuleFields::default(),
        }
    }

    /// Its actions: `then`, then `wrong`.
    pub fn actions(&self) -> impl Iterator<Item = &RuleAction> {
        self.then.iter().chain(&self.wrong)
    }

    /// The actions that can run: `then`, and `wrong` only where the trigger
    /// is an order of areas, the one trigger with a wrong step. A `wrong`
    /// elsewhere is kept but never runs (critic L2 of #2019).
    pub fn live_actions(&self) -> impl Iterator<Item = &RuleAction> {
        let wrong: &[RuleAction] = if self.when.is_order() {
            &self.wrong
        } else {
            &[]
        };
        self.then.iter().chain(wrong)
    }

    /// Whether the rule holds anything this build does not know, at any
    /// level.
    pub fn holds_unknown(&self) -> bool {
        !self.unknown.is_empty()
            || self.repeat == RuleRepeat::Unknown
            || self.seen_by == RuleSeenBy::Unknown
            || self.when.holds_unknown()
            || self.actions().any(RuleAction::holds_unknown)
    }
}

/// The body of a [`GeneratorKind::Rules`](super::generator::GeneratorKind::Rules):
/// one game's rules. Every member but a rule's `when` reads leniently, as a
/// zone's do.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct RulesParams {
    /// The rules, at most
    /// [`MAX_RULES_PER_GAME`](crate::pds::sanitize::limits::MAX_RULES_PER_GAME).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    /// Fields this build does not know: empty unless a newer client (or a
    /// typo) wrote one, and then the piece refuses to be written back.
    #[serde(flatten)]
    pub unknown: RuleFields,
}

impl RulesParams {
    /// Whether this build ignores the game: it holds a trigger, an action,
    /// a value or a field this build does not know, anywhere. An inert game
    /// runs none of its rules - never a guess at what the newer client
    /// meant - and cannot be saved.
    pub fn is_inert(&self) -> bool {
        !self.unknown.is_empty() || self.rules.iter().any(Rule::holds_unknown)
    }

    /// What the game holds that this build does not know, each in a short
    /// phrase saying what and where - "the field `x` (rule 2's trigger)",
    /// "a `do` value (rule 1's then, action 3)" - in record order. Empty
    /// when it holds nothing of the kind ([`Self::is_inert`] is false).
    pub fn unknowns(&self) -> Vec<String> {
        fn fields(out: &mut Vec<String>, names: &[String], place: &str) {
            if names.is_empty() {
                return;
            }
            let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
            let noun = if names.len() == 1 { "field" } else { "fields" };
            out.push(format!("the {noun} {} ({place})", quoted.join(", ")));
        }
        let mut out = Vec::new();
        fields(&mut out, self.unknown.names(), "the game");
        for (r, rule) in self.rules.iter().enumerate() {
            let n = r + 1;
            fields(&mut out, rule.unknown.names(), &format!("rule {n}"));
            if rule.repeat == RuleRepeat::Unknown {
                out.push(format!("a `repeat` value (rule {n})"));
            }
            if rule.seen_by == RuleSeenBy::Unknown {
                out.push(format!("a `seen_by` value (rule {n})"));
            }
            let trigger = format!("rule {n}'s trigger");
            match &rule.when {
                RuleTrigger::Unknown => out.push(format!("an `on` value ({trigger})")),
                RuleTrigger::Entered(p) if p.mode == EnterMode::Unknown => {
                    out.push(format!("a `mode` value ({trigger})"));
                }
                _ => {}
            }
            fields(&mut out, rule.when.unknown_fields(), &trigger);
            for (list, actions) in [("then", &rule.then), ("wrong", &rule.wrong)] {
                for (a, action) in actions.iter().enumerate() {
                    let place = format!("rule {n}'s {list}, action {}", a + 1);
                    match action {
                        RuleAction::Unknown => out.push(format!("a `do` value ({place})")),
                        RuleAction::Sound(p) if p.sound == RuleSound::Unknown => {
                            out.push(format!("a `sound` value ({place})"));
                        }
                        _ => {}
                    }
                    fields(&mut out, action.unknown_fields(), &place);
                }
            }
        }
        out
    }

    /// Visit each piece name the game's rules hold: every `piece`, `areas`
    /// entry, `area` and `game`. Names the keys of the room's generators,
    /// so the sanitiser cleans them as it cleans the keys, and a rename
    /// carries them ([`retarget_rule_refs`]).
    pub(crate) fn root_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        for rule in &mut self.rules {
            rule.when.root_names_mut(f);
            for action in rule.then.iter_mut().chain(rule.wrong.iter_mut()) {
                action.root_names_mut(f);
            }
        }
    }

    /// Visit each play name the game's rules hold: every `hunt`, `course`
    /// and `timer`.
    pub(crate) fn play_names_mut(&mut self, f: &mut impl FnMut(&mut String)) {
        for rule in &mut self.rules {
            rule.when.play_names_mut(f);
            for action in rule.then.iter_mut().chain(rule.wrong.iter_mut()) {
                action.play_names_mut(f);
            }
        }
    }
}

/// Point every rule reference to the piece `from` at `to`, in every game of
/// `generators` - a game nested in another piece's tree included, and the
/// game renamed itself, which may name itself in a `start_over`. The
/// RENAME half of the rule references' share in the room's reference rule:
/// the sanitiser's renames of keys it cleans (`RoomRecord::sanitize`) and
/// the World Editor's renames (`retarget_root_refs`) both come here. A
/// delete leaves rule references alone: the check names the piece that is
/// gone ([`crate::play::check::check_game`]).
pub(crate) fn retarget_rule_refs<'a>(
    generators: impl IntoIterator<Item = &'a mut Generator>,
    from: &str,
    to: &str,
) {
    fn walk(node: &mut Generator, from: &str, to: &str) {
        if let super::generator::GeneratorKind::Rules(game) = &mut node.kind {
            game.root_names_mut(&mut |name| {
                if name == from {
                    *name = to.to_owned();
                }
            });
        }
        for child in &mut node.children {
            walk(child, from, to);
        }
    }
    for generator in generators {
        walk(generator, from, to);
    }
}
