//! What the visitor is told of a course or a hunt (#1989, Group 30 slice
//! C): the toasts, the results the run panel holds for a moment, the
//! panel's lines, and the bests each finish is weighed against.
//!
//! Pure functions do the deciding - [`toast_for`] maps a [`PlayEvent`] and
//! the best-time outcome to a toast, [`panel_lines`] lays out what the run
//! panel shows, [`format_clock`] writes a time - so the egui half
//! (`ui::play_panel`) is a thin shell that draws lines, and every sentence
//! is tested here without a window.
//!
//! [`record_results`] is the one reader of the events that weighs them: a
//! run finished or a hunt completed is kept as a best if it is one
//! ([`super::best`]), held on the panel for [`RESULT_HOLD_SECS`], and
//! toasted with the outcome. One system for the three, so the toast, the
//! panel and the stored best can never disagree about whether a time was a
//! new best.
//!
//! **What is toasted**: a run started, a run finished (its time, and
//! whether it is a new best), a hunt completed (the same), a start that
//! refused the body (which bodies the course admits), a finish entered too
//! early (how many gates are left), and a run abandoned (why) - except for
//! leaving the world or travel, which change the world anyway. Never a
//! gate passed or a piece found: the chime and the panel cover those. A
//! circuit's next lap, started in the step that finished the last, is not
//! toasted as a new run: the panel shows it under the lap's result.
//!
//! **A one-piece hunt has no time**: its only find completes it, so it is
//! toasted as found, and neither weighed nor held - a 0:00.00 best would
//! be one nobody could beat, and would take a place on the board.

use bevy::prelude::*;

use crate::notify::{ToastKind, Toasts};
use crate::pds::ZoneVehicles;
use crate::state::CurrentRoomDid;

use super::best::{BestOutcome, BestTimes, Board, millis};
use super::{AbandonReason, PlayEvent, PlayProgress};

/// How long the panel holds a finished run's or a completed hunt's result
/// (s): the toast's own life, so the two leave together.
pub const RESULT_HOLD_SECS: f64 = crate::config::ui::toast::DURATION_SECS;

/// What a guest is told after a finish: their times last only the visit,
/// unless they sign in from it, which carries them into the account
/// (#1994). The owner's wording (plan section 4).
pub const GUEST_NOTE: &str = "Sign in to keep your best time";

/// A time as the panel and the toasts write it, `m:ss.cc`: minutes, then
/// seconds and hundredths, cut (not rounded) as a stopwatch is. Minutes
/// run on past 59.
pub fn format_clock(ms: u32) -> String {
    let hundredths = ms / 10;
    format!(
        "{}:{:02}.{:02}",
        hundredths / 6000,
        (hundredths / 100) % 60,
        hundredths % 100
    )
}

/// How a refused start names the bodies its course admits, finishing
/// "can only be run ...". `None` for a value that refuses no known body.
fn admitted(allowed: ZoneVehicles) -> Option<&'static str> {
    match allowed {
        ZoneVehicles::Foot => Some("on foot"),
        ZoneVehicles::Car => Some("by car"),
        ZoneVehicles::Boat => Some("by boat"),
        ZoneVehicles::Air => Some("by air"),
        ZoneVehicles::Any | ZoneVehicles::Unknown => None,
    }
}

/// How many hunts under way the panel lists before it sums up the rest.
pub const MAX_HUNT_LINES: usize = 4;

/// " - new best", with what it beat, or " (best m:ss.cc)".
fn verdict(outcome: Option<BestOutcome>) -> String {
    match outcome {
        Some(BestOutcome::First) => " - new best".to_owned(),
        Some(BestOutcome::Better { previous }) => {
            format!(" - new best (was {})", format_clock(previous))
        }
        Some(BestOutcome::NotBetter { best }) => format!(" (best {})", format_clock(best)),
        None => String::new(),
    }
}

/// The toast for `event`, given what its time did to the bests
/// (`outcome`, for a finish or a completed hunt in a known world), or
/// `None` for an event that is not toasted. See the module docs.
pub fn toast_for(event: &PlayEvent, outcome: Option<BestOutcome>) -> Option<(ToastKind, String)> {
    Some(match event {
        PlayEvent::RunStarted { course, .. } => (ToastKind::Info, format!("Run started: {course}")),
        PlayEvent::RunFinished { course, seconds } => (
            ToastKind::Success,
            format!(
                "Finished {course} in {}{}",
                format_clock(millis(*seconds)),
                verdict(outcome)
            ),
        ),
        PlayEvent::HuntCompleted { hunt, pieces, .. } if *pieces <= 1 => {
            (ToastKind::Success, format!("Found {hunt}"))
        }
        PlayEvent::HuntCompleted { hunt, seconds, .. } => (
            ToastKind::Success,
            format!(
                "Found every piece of {hunt} in {}{}",
                format_clock(millis(*seconds)),
                verdict(outcome)
            ),
        ),
        // A winged body on its feet is refused at a foot start (#1993):
        // say why, as it is on foot.
        PlayEvent::RunRefused {
            course,
            allowed: ZoneVehicles::Foot,
            winged: true,
        } => (
            ToastKind::Warn,
            format!("{course} can only be run on foot - a winged body counts as flying"),
        ),
        PlayEvent::RunRefused {
            course, allowed, ..
        } => (
            ToastKind::Warn,
            match admitted(*allowed) {
                Some(bodies) => format!("{course} can only be run {bodies}"),
                None => format!("{course} cannot be run with this body"),
            },
        ),
        PlayEvent::FinishTooEarly { course, gates_left } => (
            ToastKind::Warn,
            format!(
                "{course}: {gates_left} {} left before the finish",
                if *gates_left == 1 { "gate" } else { "gates" }
            ),
        ),
        PlayEvent::RunAbandoned { course, reason } => {
            let why = match reason {
                AbandonReason::BodySwap => "the body changed",
                AbandonReason::Relocated => "you were moved",
                AbandonReason::WorldRebuilt => "the world was rebuilt",
                AbandonReason::StoppedByWorld => "stopped by the world",
                AbandonReason::GameStartedOver => "its game started over",
                // The world changes anyway: the journey says enough.
                AbandonReason::Travel | AbandonReason::LeftWorld => return None,
            };
            (ToastKind::Info, format!("Run ended: {course} - {why}"))
        }
        PlayEvent::GatePassed { .. } | PlayEvent::PieceFound { .. } => return None,
    })
}

/// A result the panel holds for a moment: a finished run or a completed
/// hunt.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    /// The course or hunt.
    pub name: String,
    /// Its time (ms).
    pub ms: u32,
    /// What it did to the bests; `None` outside a known world.
    pub outcome: Option<BestOutcome>,
    /// When the hold ends (`Time::elapsed_secs_f64`).
    pub until: f64,
}

/// The results the run panel is holding: the last run finished and the
/// hunts completed, each shown until its hold ends. The last finish itself
/// stays until the next one or a new world, after the panel has let it go:
/// an agent's `status.play` reads it (#1990 critic L6), and a drive that
/// ends a few seconds past the finish must still find its time.
///
/// Session-scoped (`ui::logout::session_scoped_resources!`): installed with
/// the runtime's own on entering a world, removed at logout, so a result
/// never greets the next session.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PanelHold {
    /// The last run finished.
    pub finish: Option<Held>,
    /// The hunts completed, oldest first, one per hunt.
    pub hunts: Vec<Held>,
}

impl PanelHold {
    /// Drop every hunt whose hold has ended by `now`; the last finish stays
    /// (see the type's docs), shown only while `until` is ahead.
    fn prune(&mut self, now: f64) {
        self.hunts.retain(|held| held.until > now);
    }

    /// Whether anything is held at `now`.
    fn holds_anything(&self, now: f64) -> bool {
        self.finish.as_ref().is_some_and(|held| held.until > now)
            || self.hunts.iter().any(|held| held.until > now)
    }
}

/// How a panel line is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle {
    /// A course's name.
    Title,
    /// A clock or a result time, large and in figures of one width.
    Clock,
    /// An ordinary line.
    Plain,
    /// A new best, in the theme's success colour.
    Good,
    /// A quiet note.
    Note,
    /// A rule between the course and the hunts (no text).
    Rule,
}

/// One line of the run panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelLine {
    /// How it is drawn.
    pub style: LineStyle,
    /// What it says.
    pub text: String,
}

impl PanelLine {
    fn new(style: LineStyle, text: impl Into<String>) -> Self {
        Self {
            style,
            text: text.into(),
        }
    }
}

/// "New best", or "Best m:ss.cc" for the best that stands; nothing outside
/// a known world.
fn verdict_line(outcome: Option<BestOutcome>) -> Option<PanelLine> {
    match outcome? {
        BestOutcome::First | BestOutcome::Better { .. } => {
            Some(PanelLine::new(LineStyle::Good, "New best"))
        }
        BestOutcome::NotBetter { best } => Some(PanelLine::new(
            LineStyle::Plain,
            format!("Best {}", format_clock(best)),
        )),
    }
}

/// What the run panel shows at `now`, top to bottom; empty when there is
/// nothing to show, and the panel is not drawn.
///
/// - The run going: its course, its clock, the gate to pass next ("Gate k
///   of N", k counting the one ahead) or, every gate passed, that the
///   finish is next - no gate line on a course without gates - and the
///   visitor's best for it in `world`, if there is one.
/// - The last run finished, while held: its course (unless it is the one
///   running again, a circuit's next lap), its time, and "New best" or the
///   best that stands.
/// - Each timer of the world's games running (#2020): its name and the
///   time it has left, under a rule.
/// - Each hunt started in this visit (a piece found, not complete): its
///   name, "k of N" and its clock, the first [`MAX_HUNT_LINES`] of them and
///   then how many more; and each completed hunt while held: its time and
///   "New best" or its best.
/// - For a `guest` holding a result, [`GUEST_NOTE`].
pub fn panel_lines(
    progress: &PlayProgress,
    hold: &PanelHold,
    bests: &BestTimes,
    world: Option<&str>,
    guest: bool,
    now: f64,
) -> Vec<PanelLine> {
    let mut lines = Vec::new();
    let running = progress.run.as_ref();
    if let Some(run) = running {
        lines.push(PanelLine::new(LineStyle::Title, run.course.clone()));
        lines.push(PanelLine::new(
            LineStyle::Clock,
            format_clock(millis(run.seconds)),
        ));
        if run.gates > 0 {
            lines.push(PanelLine::new(
                LineStyle::Plain,
                if run.passed < run.gates {
                    format!("Gate {} of {}", run.passed + 1, run.gates)
                } else {
                    "Finish next".to_owned()
                },
            ));
        }
        if let Some(best) = world.and_then(|world| bests.best(Board::Course, world, &run.course)) {
            lines.push(PanelLine::new(
                LineStyle::Plain,
                format!("Best {}", format_clock(best)),
            ));
        }
    }
    if let Some(held) = hold.finish.as_ref().filter(|held| held.until > now) {
        if running.is_none_or(|run| run.course != held.name) {
            lines.push(PanelLine::new(LineStyle::Title, held.name.clone()));
        }
        lines.push(PanelLine::new(
            LineStyle::Clock,
            format!("Finished in {}", format_clock(held.ms)),
        ));
        lines.extend(verdict_line(held.outcome));
    }

    if !lines.is_empty() && !progress.timers.is_empty() {
        lines.push(PanelLine::new(LineStyle::Rule, ""));
    }
    for timer in &progress.timers {
        lines.push(PanelLine::new(
            LineStyle::Plain,
            format!(
                "{}: {} left",
                timer.timer,
                format_clock(millis(timer.seconds_left))
            ),
        ));
    }

    let mut hunts = Vec::new();
    let under_way: Vec<_> = progress
        .hunts
        .iter()
        .filter(|hunt| hunt.found > 0 && !hunt.complete)
        .collect();
    for hunt in under_way.iter().take(MAX_HUNT_LINES) {
        hunts.push(PanelLine::new(
            LineStyle::Plain,
            format!(
                "{}: {} of {} - {}",
                hunt.hunt,
                hunt.found,
                hunt.pieces,
                format_clock(millis(hunt.seconds))
            ),
        ));
    }
    let more = under_way.len().saturating_sub(MAX_HUNT_LINES);
    if more > 0 {
        hunts.push(PanelLine::new(
            LineStyle::Note,
            format!("+{more} more {}", if more == 1 { "hunt" } else { "hunts" }),
        ));
    }
    for held in hold.hunts.iter().filter(|held| held.until > now) {
        hunts.push(PanelLine::new(
            LineStyle::Plain,
            format!("{}: all found in {}", held.name, format_clock(held.ms)),
        ));
        hunts.extend(verdict_line(held.outcome));
    }
    if !lines.is_empty() && !hunts.is_empty() {
        lines.push(PanelLine::new(LineStyle::Rule, ""));
    }
    lines.extend(hunts);

    if guest && hold.holds_anything(now) {
        lines.push(PanelLine::new(LineStyle::Note, GUEST_NOTE));
    }
    lines
}

/// Weigh each finished run and completed hunt against the bests, hold it on
/// the panel and toast every event that is toasted: see the module docs.
///
/// The bests are borrowed bypassed and marked changed only on a new best
/// (#879), so the prefs layer saves them exactly then. Without a world
/// ([`CurrentRoomDid`]) a time is shown but weighed against nothing.
///
/// A new world (`world_seen` is the last frame's) lets go of what the panel
/// held: a result belongs to the world it was set in, and a journey can be
/// shorter than the hold.
pub(crate) fn record_results(
    mut messages: MessageReader<PlayEvent>,
    room: Option<Res<CurrentRoomDid>>,
    mut bests: ResMut<BestTimes>,
    mut hold: Option<ResMut<PanelHold>>,
    mut toasts: Option<ResMut<Toasts>>,
    time: Res<Time>,
    mut world_seen: Local<Option<String>>,
) {
    let now = time.elapsed_secs_f64();
    let world = room.as_deref().map(|room| room.0.as_str());
    if world_seen.as_deref() != world {
        *world_seen = world.map(str::to_owned);
        if let Some(hold) = hold.as_deref_mut() {
            *hold = PanelHold::default();
        }
    }
    if let Some(hold) = hold.as_deref_mut() {
        hold.prune(now);
    }
    let mut lap_finished: Option<&str> = None;
    for event in messages.read() {
        let finished = match event {
            PlayEvent::RunFinished { course, seconds } => Some((Board::Course, course, seconds)),
            PlayEvent::HuntCompleted {
                hunt,
                seconds,
                pieces,
            } if *pieces > 1 => Some((Board::Hunt, hunt, seconds)),
            _ => None,
        };
        // A circuit's next lap starts in the step that finished the last.
        let next_lap = match event {
            PlayEvent::RunFinished { course, .. } => {
                lap_finished = Some(course.as_str());
                false
            }
            PlayEvent::RunStarted { course, .. } => lap_finished == Some(course.as_str()),
            _ => false,
        };
        let mut outcome = None;
        if let Some((board, name, &seconds)) = finished {
            let ms = millis(seconds);
            outcome = world.map(|world| {
                bests
                    .bypass_change_detection()
                    .record(board, world, name, ms)
            });
            if outcome.is_some_and(BestOutcome::is_new_best) {
                bests.set_changed();
            }
            if let Some(hold) = hold.as_deref_mut() {
                let held = Held {
                    name: name.clone(),
                    ms,
                    outcome,
                    until: now + RESULT_HOLD_SECS,
                };
                match board {
                    Board::Course => hold.finish = Some(held),
                    Board::Hunt => {
                        hold.hunts.retain(|other| other.name != held.name);
                        hold.hunts.push(held);
                    }
                }
            }
        }
        if next_lap {
            continue;
        }
        if let (Some(toasts), Some((kind, text))) =
            (toasts.as_deref_mut(), toast_for(event, outcome))
        {
            toasts.push(kind, text, now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::{HuntProgress, RunProgress, TimerProgress};
    use bevy::ecs::message::Messages;

    const W: &str = "did:plc:world";

    #[test]
    fn a_clock_reads_minutes_seconds_and_hundredths() {
        assert_eq!(format_clock(0), "0:00.00");
        assert_eq!(format_clock(9), "0:00.00", "cut, not rounded");
        assert_eq!(format_clock(83_412), "1:23.41");
        assert_eq!(format_clock(59_999), "0:59.99");
        assert_eq!(format_clock(60_000), "1:00.00");
        assert_eq!(format_clock(3_725_050), "62:05.05", "minutes run on");
    }

    fn finished(seconds: f64) -> PlayEvent {
        PlayEvent::RunFinished {
            course: "Dune Loop".into(),
            seconds,
        }
    }

    fn text(event: &PlayEvent, outcome: Option<BestOutcome>) -> Option<(ToastKind, String)> {
        toast_for(event, outcome)
    }

    #[test]
    fn a_finish_toasts_its_time_and_whether_it_is_a_new_best() {
        assert_eq!(
            text(&finished(83.412), Some(BestOutcome::First)),
            Some((
                ToastKind::Success,
                "Finished Dune Loop in 1:23.41 - new best".into()
            ))
        );
        assert_eq!(
            text(
                &finished(83.412),
                Some(BestOutcome::Better { previous: 85_000 })
            ),
            Some((
                ToastKind::Success,
                "Finished Dune Loop in 1:23.41 - new best (was 1:25.00)".into()
            ))
        );
        assert_eq!(
            text(
                &finished(83.412),
                Some(BestOutcome::NotBetter { best: 80_100 })
            ),
            Some((
                ToastKind::Success,
                "Finished Dune Loop in 1:23.41 (best 1:20.10)".into()
            ))
        );
        assert_eq!(
            text(&finished(83.412), None),
            Some((ToastKind::Success, "Finished Dune Loop in 1:23.41".into()))
        );
        let hunt = PlayEvent::HuntCompleted {
            hunt: "Gold".into(),
            seconds: 121.337,
            pieces: 12,
        };
        assert_eq!(
            text(&hunt, Some(BestOutcome::First)),
            Some((
                ToastKind::Success,
                "Found every piece of Gold in 2:01.33 - new best".into()
            ))
        );
        // A one-piece hunt has no time to tell.
        let single = PlayEvent::HuntCompleted {
            hunt: "Lost Ring".into(),
            seconds: 0.0,
            pieces: 1,
        };
        assert_eq!(
            text(&single, None),
            Some((ToastKind::Success, "Found Lost Ring".into()))
        );
    }

    #[test]
    fn a_start_a_refusal_an_early_finish_and_an_abandon_are_toasted() {
        assert_eq!(
            text(
                &PlayEvent::RunStarted {
                    course: "Dune Loop".into(),
                    gates: 3
                },
                None
            ),
            Some((ToastKind::Info, "Run started: Dune Loop".into()))
        );
        let refused_body = |allowed, winged| {
            text(
                &PlayEvent::RunRefused {
                    course: "Dune Loop".into(),
                    allowed,
                    winged,
                },
                None,
            )
            .map(|(_, text)| text)
        };
        let refused = |allowed| refused_body(allowed, false);
        assert_eq!(
            refused(ZoneVehicles::Foot).as_deref(),
            Some("Dune Loop can only be run on foot")
        );
        // A winged body is on foot, so it is told why (#1993); at any other
        // start the plain sentence says enough.
        assert_eq!(
            refused_body(ZoneVehicles::Foot, true).as_deref(),
            Some("Dune Loop can only be run on foot - a winged body counts as flying")
        );
        assert_eq!(
            refused_body(ZoneVehicles::Car, true).as_deref(),
            Some("Dune Loop can only be run by car")
        );
        assert_eq!(
            refused(ZoneVehicles::Car).as_deref(),
            Some("Dune Loop can only be run by car")
        );
        assert_eq!(
            refused(ZoneVehicles::Boat).as_deref(),
            Some("Dune Loop can only be run by boat")
        );
        assert_eq!(
            refused(ZoneVehicles::Air).as_deref(),
            Some("Dune Loop can only be run by air")
        );
        assert_eq!(
            refused(ZoneVehicles::Unknown).as_deref(),
            Some("Dune Loop cannot be run with this body")
        );
        let early = |gates_left| {
            text(
                &PlayEvent::FinishTooEarly {
                    course: "Dune Loop".into(),
                    gates_left,
                },
                None,
            )
        };
        assert_eq!(
            early(2),
            Some((
                ToastKind::Warn,
                "Dune Loop: 2 gates left before the finish".into()
            ))
        );
        assert_eq!(
            early(1).map(|(_, text)| text).as_deref(),
            Some("Dune Loop: 1 gate left before the finish")
        );
        let abandoned = |reason| {
            text(
                &PlayEvent::RunAbandoned {
                    course: "Dune Loop".into(),
                    reason,
                },
                None,
            )
            .map(|(_, text)| text)
        };
        assert_eq!(
            abandoned(AbandonReason::BodySwap).as_deref(),
            Some("Run ended: Dune Loop - the body changed")
        );
        assert_eq!(
            abandoned(AbandonReason::Relocated).as_deref(),
            Some("Run ended: Dune Loop - you were moved")
        );
        assert_eq!(
            abandoned(AbandonReason::WorldRebuilt).as_deref(),
            Some("Run ended: Dune Loop - the world was rebuilt")
        );
        assert_eq!(
            abandoned(AbandonReason::StoppedByWorld).as_deref(),
            Some("Run ended: Dune Loop - stopped by the world")
        );
        assert_eq!(
            abandoned(AbandonReason::GameStartedOver).as_deref(),
            Some("Run ended: Dune Loop - its game started over")
        );
    }

    #[test]
    fn travel_leaving_a_gate_and_a_piece_are_not_toasted() {
        for reason in [AbandonReason::Travel, AbandonReason::LeftWorld] {
            assert_eq!(
                text(
                    &PlayEvent::RunAbandoned {
                        course: "c".into(),
                        reason
                    },
                    None
                ),
                None
            );
        }
        assert_eq!(
            text(
                &PlayEvent::GatePassed {
                    course: "c".into(),
                    passed: 1,
                    gates: 2
                },
                None
            ),
            None
        );
        assert_eq!(
            text(
                &PlayEvent::PieceFound {
                    hunt: "h".into(),
                    found: 1,
                    pieces: 2
                },
                None
            ),
            None
        );
    }

    fn run(passed: u32, gates: u32, seconds: f64) -> RunProgress {
        RunProgress {
            course: "Dune Loop".into(),
            passed,
            gates,
            next_gate: (passed < gates).then_some(passed + 1),
            seconds,
        }
    }

    fn texts(lines: &[PanelLine]) -> Vec<&str> {
        lines.iter().map(|line| line.text.as_str()).collect()
    }

    #[test]
    fn the_panel_shows_the_run_going() {
        let mut bests = BestTimes::default();
        let hold = PanelHold::default();
        let progress = PlayProgress {
            run: Some(run(1, 3, 12.345)),
            hunts: vec![],
            timers: Vec::new(),
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 0.0);
        assert_eq!(texts(&lines), ["Dune Loop", "0:12.34", "Gate 2 of 3"]);
        assert_eq!(lines[0].style, LineStyle::Title);
        assert_eq!(lines[1].style, LineStyle::Clock);
        bests.record(Board::Course, W, "Dune Loop", 80_100);
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 0.0);
        assert_eq!(
            texts(&lines),
            ["Dune Loop", "0:12.34", "Gate 2 of 3", "Best 1:20.10"]
        );
        // Every gate passed: the finish is next. No gates: no gate line.
        let progress = PlayProgress {
            run: Some(run(3, 3, 12.345)),
            hunts: vec![],
            timers: Vec::new(),
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 0.0);
        assert_eq!(lines[2].text, "Finish next");
        let progress = PlayProgress {
            run: Some(run(0, 0, 1.0)),
            hunts: vec![],
            timers: Vec::new(),
        };
        let lines = panel_lines(&progress, &hold, &BestTimes::default(), Some(W), false, 0.0);
        assert_eq!(texts(&lines), ["Dune Loop", "0:01.00"]);
        // Nothing going, nothing held: nothing drawn.
        assert!(
            panel_lines(&PlayProgress::default(), &hold, &bests, Some(W), true, 0.0).is_empty()
        );
    }

    fn held(name: &str, ms: u32, outcome: Option<BestOutcome>) -> Held {
        Held {
            name: name.into(),
            ms,
            outcome,
            until: 6.0,
        }
    }

    #[test]
    fn the_panel_holds_a_finish_for_a_moment() {
        let bests = BestTimes::default();
        let hold = PanelHold {
            finish: Some(held("Dune Loop", 83_412, Some(BestOutcome::First))),
            hunts: vec![],
        };
        let none = PlayProgress::default();
        let lines = panel_lines(&none, &hold, &bests, Some(W), false, 1.0);
        assert_eq!(
            texts(&lines),
            ["Dune Loop", "Finished in 1:23.41", "New best"]
        );
        assert_eq!(lines[2].style, LineStyle::Good);
        let slower = PanelHold {
            finish: Some(held(
                "Dune Loop",
                83_412,
                Some(BestOutcome::NotBetter { best: 80_100 }),
            )),
            hunts: vec![],
        };
        let lines = panel_lines(&none, &slower, &bests, Some(W), false, 1.0);
        assert_eq!(lines[2].text, "Best 1:20.10");
        // A guest is told the time lasts the visit.
        let lines = panel_lines(&none, &hold, &bests, Some(W), true, 1.0);
        assert_eq!(lines.last().map(|l| l.text.as_str()), Some(GUEST_NOTE));
        assert_eq!(GUEST_NOTE, "Sign in to keep your best time");
        // The hold ends.
        assert!(panel_lines(&none, &hold, &bests, Some(W), true, 6.0).is_empty());
        // A circuit's next lap runs under the last lap's result, without
        // naming the course twice.
        let lap = PlayProgress {
            run: Some(run(0, 1, 0.5)),
            hunts: vec![],
            timers: Vec::new(),
        };
        let lines = panel_lines(&lap, &hold, &bests, Some(W), false, 1.0);
        assert_eq!(
            texts(&lines),
            [
                "Dune Loop",
                "0:00.50",
                "Gate 1 of 1",
                "Finished in 1:23.41",
                "New best"
            ]
        );
    }

    fn hunt(name: &str, found: u32, pieces: u32, complete: bool) -> HuntProgress {
        HuntProgress {
            hunt: name.into(),
            found,
            pieces,
            seconds: 45.2,
            complete,
        }
    }

    #[test]
    fn the_panel_lists_the_hunts_started_and_holds_the_completed() {
        let bests = BestTimes::default();
        let progress = PlayProgress {
            run: Some(run(0, 0, 3.0)),
            hunts: vec![
                hunt("Gold", 3, 12, false),
                hunt("Seeds", 0, 4, false),
                hunt("Gems", 5, 5, true),
            ],
            timers: Vec::new(),
        };
        let hold = PanelHold {
            finish: None,
            hunts: vec![held(
                "Gems",
                121_337,
                Some(BestOutcome::NotBetter { best: 110_000 }),
            )],
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 1.0);
        assert_eq!(
            texts(&lines),
            [
                "Dune Loop",
                "0:03.00",
                "",
                "Gold: 3 of 12 - 0:45.20",
                "Gems: all found in 2:01.33",
                "Best 1:50.00"
            ]
        );
        assert_eq!(lines[2].style, LineStyle::Rule);
        // After its hold the completed hunt leaves; with no run there is
        // no rule.
        let progress = PlayProgress {
            run: None,
            ..progress
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 7.0);
        assert_eq!(texts(&lines), ["Gold: 3 of 12 - 0:45.20"]);
    }

    /// A world's timers (#2020) show under the run, each with the time it
    /// has left, and over the hunts; alone, they need no rule.
    #[test]
    fn the_panel_shows_the_timers_running() {
        let bests = BestTimes::default();
        let hold = PanelHold::default();
        let timers = vec![
            TimerProgress {
                timer: "Escape".into(),
                seconds_left: 42.5,
            },
            TimerProgress {
                timer: "Fuse".into(),
                seconds_left: 0.0,
            },
        ];
        let progress = PlayProgress {
            run: Some(run(0, 0, 3.0)),
            hunts: vec![hunt("Gold", 3, 12, false)],
            timers: timers.clone(),
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 0.0);
        assert_eq!(
            texts(&lines),
            [
                "Dune Loop",
                "0:03.00",
                "",
                "Escape: 0:42.50 left",
                "Fuse: 0:00.00 left",
                "",
                "Gold: 3 of 12 - 0:45.20"
            ]
        );
        let progress = PlayProgress {
            run: None,
            hunts: vec![],
            timers,
        };
        let lines = panel_lines(&progress, &hold, &bests, Some(W), false, 0.0);
        assert_eq!(
            texts(&lines),
            ["Escape: 0:42.50 left", "Fuse: 0:00.00 left"]
        );
    }

    /// The panel's height has a limit (#1989 critic L4): past
    /// [`MAX_HUNT_LINES`] hunts under way, one line counts the rest.
    #[test]
    fn the_panel_lists_four_hunts_under_way_then_counts_the_rest() {
        let under_way = |names: &[&str]| PlayProgress {
            run: None,
            hunts: names.iter().map(|name| hunt(name, 1, 3, false)).collect(),
            timers: Vec::new(),
        };
        let lines = |progress: &PlayProgress| {
            panel_lines(
                progress,
                &PanelHold::default(),
                &BestTimes::default(),
                Some(W),
                false,
                0.0,
            )
        };
        let six = lines(&under_way(&["A", "B", "C", "D", "E", "F"]));
        assert_eq!(
            texts(&six),
            [
                "A: 1 of 3 - 0:45.20",
                "B: 1 of 3 - 0:45.20",
                "C: 1 of 3 - 0:45.20",
                "D: 1 of 3 - 0:45.20",
                "+2 more hunts"
            ]
        );
        assert_eq!(six[4].style, LineStyle::Note);
        let five = lines(&under_way(&["A", "B", "C", "D", "E"]));
        assert_eq!(five.last().map(|l| l.text.as_str()), Some("+1 more hunt"));
        assert_eq!(lines(&under_way(&["A", "B", "C", "D"])).len(), 4);
    }

    fn results_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<PlayEvent>()
            .insert_resource(CurrentRoomDid(W.into()))
            .init_resource::<BestTimes>()
            .init_resource::<PanelHold>()
            .init_resource::<Toasts>()
            .add_systems(Update, record_results);
        app.update();
        app
    }

    /// Write `events` as one step's, then run a frame.
    fn send_all(app: &mut App, events: impl IntoIterator<Item = PlayEvent>) {
        let mut messages = app.world_mut().resource_mut::<Messages<PlayEvent>>();
        for event in events {
            messages.write(event);
        }
        app.update();
    }

    fn started(course: &str) -> PlayEvent {
        PlayEvent::RunStarted {
            course: course.into(),
            gates: 1,
        }
    }

    /// The system: a finish is weighed, kept, held and toasted, and the
    /// bests are marked changed only on a new best.
    #[test]
    fn a_finish_is_kept_held_and_toasted_once() {
        let mut app = results_app();
        let stamped = |app: &App| app.world().resource_ref::<BestTimes>().last_changed();
        let send = |app: &mut App, seconds: f64| send_all(app, [finished(seconds)]);
        send(&mut app, 83.412);
        assert_eq!(
            app.world()
                .resource::<BestTimes>()
                .best(Board::Course, W, "Dune Loop"),
            Some(83_412)
        );
        assert_eq!(
            app.world()
                .resource::<PanelHold>()
                .finish
                .as_ref()
                .map(|held| held.outcome),
            Some(Some(BestOutcome::First))
        );
        assert_eq!(
            app.world().resource::<Toasts>().shown(),
            vec![(
                ToastKind::Success,
                "Finished Dune Loop in 1:23.41 - new best"
            )]
        );
        // A frame with nothing new, and a slower run, stamp nothing.
        let before = stamped(&app);
        app.update();
        send(&mut app, 90.0);
        assert_eq!(
            stamped(&app),
            before,
            "a time that is not a best does not stamp the bests"
        );
        assert_eq!(app.world().resource::<Toasts>().shown().len(), 2);
        // A faster one does.
        send(&mut app, 80.0);
        assert_ne!(stamped(&app), before);
        assert_eq!(
            app.world()
                .resource::<BestTimes>()
                .best(Board::Course, W, "Dune Loop"),
            Some(80_000)
        );
    }

    /// The last finish outlives its hold, for `status.play` (critic L6),
    /// while the panel shows it no longer; a held hunt goes when its hold
    /// ends.
    #[test]
    fn the_last_finish_outlives_its_hold() {
        let mut hold = PanelHold {
            finish: Some(held("Dune Loop", 83_412, Some(BestOutcome::First))),
            hunts: vec![held("Gold", 45_200, None)],
        };
        hold.prune(7.0);
        assert!(hold.finish.is_some());
        assert!(hold.hunts.is_empty());
        assert!(!hold.holds_anything(7.0));
        assert!(
            panel_lines(
                &PlayProgress::default(),
                &hold,
                &BestTimes::default(),
                Some(W),
                true,
                7.0
            )
            .is_empty()
        );
    }

    /// A one-piece hunt is toasted as found and neither weighed nor held
    /// (#1989 critic L3): its only find is its time, 0:00.00, a best nobody
    /// could beat. A hunt of more pieces is both.
    #[test]
    fn a_one_piece_hunt_is_found_not_timed() {
        let mut app = results_app();
        send_all(
            &mut app,
            [PlayEvent::HuntCompleted {
                hunt: "Lost Ring".into(),
                seconds: 0.0,
                pieces: 1,
            }],
        );
        assert!(app.world().resource::<BestTimes>().hunts.is_empty());
        assert_eq!(*app.world().resource::<PanelHold>(), PanelHold::default());
        assert_eq!(
            app.world().resource::<Toasts>().shown(),
            vec![(ToastKind::Success, "Found Lost Ring")]
        );
        send_all(
            &mut app,
            [PlayEvent::HuntCompleted {
                hunt: "Gold".into(),
                seconds: 45.2,
                pieces: 3,
            }],
        );
        assert_eq!(
            app.world()
                .resource::<BestTimes>()
                .best(Board::Hunt, W, "Gold"),
            Some(45_200)
        );
        assert_eq!(app.world().resource::<PanelHold>().hunts.len(), 1);
    }

    /// A circuit's lap finishes and starts the next in one step (#1989
    /// critic L6): the finish is toasted, the next lap is not toasted as a
    /// new run. Another course started in the same step still is.
    #[test]
    fn a_circuits_next_lap_is_not_toasted_as_a_new_run() {
        let mut app = results_app();
        send_all(&mut app, [started("Dune Loop")]);
        send_all(&mut app, [finished(83.412), started("Dune Loop")]);
        assert_eq!(
            app.world().resource::<Toasts>().shown(),
            vec![
                (ToastKind::Info, "Run started: Dune Loop"),
                (
                    ToastKind::Success,
                    "Finished Dune Loop in 1:23.41 - new best"
                ),
            ]
        );
        send_all(&mut app, [finished(90.0), started("Ridge Run")]);
        assert_eq!(
            app.world().resource::<Toasts>().shown().last(),
            Some(&(ToastKind::Info, "Run started: Ridge Run"))
        );
    }

    /// A new world lets go of what the panel held (#1989 critic L6): a
    /// journey can be shorter than the hold.
    #[test]
    fn a_new_world_lets_go_of_what_the_panel_held() {
        let mut app = results_app();
        send_all(&mut app, [finished(83.412)]);
        assert!(app.world().resource::<PanelHold>().finish.is_some());
        app.update();
        assert!(
            app.world().resource::<PanelHold>().finish.is_some(),
            "the same world keeps it"
        );
        app.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:elsewhere".into();
        app.update();
        assert_eq!(*app.world().resource::<PanelHold>(), PanelHold::default());
    }
}
