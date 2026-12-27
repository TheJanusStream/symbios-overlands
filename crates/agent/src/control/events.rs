//! What the agent has seen happen, in order (#1416).
//!
//! Filled by the daemon's systems and read by `agent events` on the control
//! socket's own threads, so a client can wait for the next thing to happen
//! without the world waiting with it. Bounded: an agent that stops asking is
//! told how many events it missed, rather than the daemon keeping them all.
//!
//! Chat reaches this log from the agent's admin alone; anyone else's line
//! is recorded as having been said, never as what was said (#1427). What
//! other players' names still carry - a handle, or a `did:web`, is a DNS
//! name and can spell words - arrives as a field of a typed event beside
//! their DID, and nothing here treats it as anything but data.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;

/// One thing that happened, numbered.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct AgentEvent {
    /// Increasing from 1 across the daemon's life; pass the last one seen as
    /// `since` to get only what came after it.
    pub seq: u64,
    /// When it happened, as Unix seconds.
    pub at: i64,
    #[serde(flatten)]
    pub what: EventKind,
}

/// What happened.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    /// The agent arrived in a world: its own, or someone else's.
    EnteredWorld { room_did: String },
    /// Another player is in the agent's world.
    PeerJoined { did: String, handle: Option<String> },
    /// A player left the agent's world - or the agent left theirs.
    PeerLeft { did: String, handle: Option<String> },
    /// The agent's admin said something in the room (#1427). `text` is the
    /// admin's words, as data.
    Chat {
        from_did: String,
        from: String,
        text: String,
    },
    /// Someone other than the admin said something, and it was dropped
    /// unread (#1427): who spoke, never what. One per line.
    ChatDropped { from_did: String },
    /// A trip the agent started did not arrive.
    TravelFailed { to_did: String, reason: String },
    /// A walk, follow, turn or drive the agent started has ended, one way
    /// or another. `distance_left_m` is to the point, the player or - for a
    /// turn or a drive - 0.
    MovementEnded {
        goal_id: u64,
        outcome: MoveOutcome,
        position: [f64; 3],
        distance_left_m: f64,
        /// A turn only: how far the body still faces from the direction
        /// asked, in degrees clockwise.
        #[serde(skip_serializing_if = "Option::is_none")]
        facing_off_deg: Option<f64>,
        /// A body that flies only: how high its underside is above what is
        /// below it - about nothing once it has landed.
        #[serde(skip_serializing_if = "Option::is_none")]
        height_m: Option<f64>,
        /// A `drive` only (#1527): what the run did - its speed, each jump
        /// and how it landed, how far the body tipped.
        #[serde(skip_serializing_if = "Option::is_none")]
        report: Option<DriveReport>,
        /// Through an opening only (#2113): why the agent did not get there.
        #[serde(skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// A follow has closed no distance on its player for a while: something
    /// is in the way. It keeps trying until it is halted; this is said once
    /// per blockage.
    FollowBlocked {
        goal_id: u64,
        position: [f64; 3],
        distance_m: f64,
    },
    /// A standing follow (#1852) started again by itself: the player it
    /// follows came back into the agent's world, or the errand that replaced
    /// it - a walk, a turn, a drive, a trip - ended. `goal_id` is the new
    /// follow's.
    FollowResumed { goal_id: u64, did: String },
    /// A save of the agent's `record` - `room` or `avatar` - landed on its
    /// account, where every visitor now sees it (#1422).
    Saved { record: String },
    /// A save did not land. `terminal` when the session has expired, so no
    /// retry can work until the account is signed in again.
    SaveFailed {
        record: String,
        reason: String,
        terminal: bool,
    },
    /// A world item `agent load` asked for landed over the agent's own
    /// world (#1843): one step of the world's undo history, unsaved until
    /// `agent save`. `name` is the item's.
    WorldLoaded { name: String },
    /// A world item's load did not land, and the world is as it was:
    /// `reason` says why, in the game's own words.
    WorldLoadFailed { name: String, reason: String },
    /// The agent's admin offered it a gift (#1423). It waits for `agent gift
    /// accept|decline <offer_id>` for `answer_within_s`, then goes back to
    /// them as unanswered. `item` is its name in the admin's words, as data.
    /// `is` says what it is (#1847) - a `thing`, an `avatar` or a `world` -
    /// and `item_kind` its kind: a thing's ("Shape grammar"), an avatar's
    /// ("a beast") or a world's ("a procedural world"); `bytes` a world's
    /// saved size. `cannot_accept` says why the agent's sign-in cannot take
    /// it, in the game's words - a world, on a grant from before world items.
    GiftOffered {
        offer_id: u64,
        from_did: String,
        from: String,
        item: String,
        is: String,
        item_kind: String,
        wearable: bool,
        bytes: Option<u64>,
        cannot_accept: Option<String>,
        answer_within_s: u64,
    },
    /// A world the agent accepted from its admin (#1847) was fetched from
    /// their saved copy and is in the inventory, `as` the name it took -
    /// the offered `item`, or that with a suffix when the name was taken.
    /// `saving` when its save started; otherwise it is unsaved.
    GiftWorldLanded {
        offer_id: u64,
        from_did: String,
        /// When the offer arrived, wall-clock seconds (#1845): what tells
        /// two offers of one id apart - an admin who signs in again counts
        /// their offer ids from 0 again. `gift accept`'s answer names it.
        offer_arrived_epoch: i64,
        item: String,
        #[serde(rename = "as")]
        landed_as: String,
        saving: bool,
    },
    /// A world the agent accepted did not land: `reason` says why, in the
    /// game's words - its saved copy could not be fetched, or the inventory
    /// filled meanwhile. The giver was told.
    GiftWorldNotLanded {
        offer_id: u64,
        from_did: String,
        /// As [`Self::GiftWorldLanded`]'s.
        offer_arrived_epoch: i64,
        item: String,
        reason: String,
    },
    /// Someone other than the admin offered the agent a gift, and it was
    /// declined unread (#1423): who, never what. One per offer.
    GiftDeclined { from_did: String },
    /// A gift offer the agent had not answered went away: its time ran
    /// out, and it went back as unanswered - or its sender was muted.
    GiftOfferClosed { offer_id: u64, from_did: String },
    /// A gift the agent offered was answered - `accepted`, or `answer` says
    /// why not: `declined`, `busy` (another offer was on their screen),
    /// `unavailable` (their inventory could not take it), `unanswered`
    /// (their time to answer ran out), `not_fetched` (the agent's saved copy
    /// of a world it gave could not be fetched, #1844), or `no_answer`
    /// (nothing came back). A world is answered once it has landed with
    /// them, or failed to.
    GiftAnswered {
        offer_id: u64,
        to_did: String,
        accepted: bool,
        answer: String,
    },
    /// A run of `course` began (#2012): it has `gates` gates.
    RunStarted { course: String, gates: u32 },
    /// The `passed`th of the `gates` gates of `course` was passed.
    GatePassed {
        course: String,
        passed: u32,
        gates: u32,
    },
    /// A run of `course` reached the finish after its last gate, in
    /// `seconds` (to the millisecond). `new_best` as `status.play`'s
    /// `finished` says it: `null` where no best is kept.
    RunFinished {
        course: String,
        seconds: f64,
        new_best: Option<bool>,
    },
    /// A run of `course` ended without a time: `reason` is `travel`,
    /// `body_swap`, `relocated` (a respawn, a go-to, a portal within the
    /// world, `play start`), `world_rebuilt` (an edit) or `left_world`.
    RunAbandoned { course: String, reason: String },
    /// The start of `course` admits only `allowed` bodies (`foot`, `car`,
    /// `boat`, `air`), and the agent's is not one; `winged` when it is a
    /// body on its feet that can fly, which counts as air.
    RunRefused {
        course: String,
        allowed: String,
        winged: bool,
    },
    /// The finish of `course` was entered with `gates_left` gates still to
    /// pass: nothing happened.
    FinishTooEarly { course: String, gates_left: u32 },
    /// A piece of `hunt` was found: `found` of its `pieces`.
    PieceFound {
        hunt: String,
        found: u32,
        pieces: u32,
    },
    /// The last of the `pieces` of `hunt` was found, `seconds` after the
    /// first (to the millisecond). `new_best` as for a run; `null` for a
    /// hunt of one piece, which is found, not timed.
    HuntCompleted {
        hunt: String,
        seconds: f64,
        pieces: u32,
        new_best: Option<bool>,
    },
    /// Rule `rule` (counted from 1) of the game `game` fired (#2021): its
    /// actions, or with `wrong` its actions for a wrong step of an order.
    RuleFired {
        game: String,
        rule: u32,
        wrong: bool,
    },
    /// The timer `timer` started, or started again, to run `seconds`.
    TimerStarted { timer: String, seconds: u32 },
    /// The timer `timer` ran out.
    TimerRanOut { timer: String },
    /// The timer `timer` was stopped before it ran out: by a rule, or by
    /// its game starting over.
    TimerStopped { timer: String },
}

/// How a movement ended.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoveOutcome {
    /// Within arm's reach of the point.
    Arrived,
    /// Turned to face the way asked.
    Faced,
    /// No closer for a while: something is in the way.
    Stuck,
    /// The agent was told to halt.
    Halted,
    /// Another movement replaced this one.
    Replaced,
    /// The player being followed left the world.
    PeerLeft,
    /// Travel, or leaving the world, cut it short.
    Interrupted,
    /// The body went through an opening (#2101) and came out elsewhere in this
    /// same world: its point, or the way it was turning to, lies behind it. A
    /// `through` ends so in another world as well (#2113).
    WentThrough,
    /// A `through` that found the opening takes nobody in (#2113): `why` says
    /// what it was.
    TurnedAway,
    /// Every segment of a `drive` was held for its time (#1527).
    Driven,
    /// The agent's body changed under it (#1851) - a `wear`, a locomotion
    /// edit - to one that cannot carry the movement on: an airplane, which
    /// cannot follow; or any new way of moving under a `drive`'s keys, which
    /// were meant for the body on wheels it began with. Any other movement
    /// carries on under the new body.
    BodyChanged,
}

/// What a `drive` did (#1527), measured every frame it ran. Lengths in
/// metres, speeds in metres a second, angles in degrees, times in seconds
/// from the drive's start - all to the hundredth.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct DriveReport {
    /// How long it ran, and how far the body went over the ground.
    pub duration_s: f64,
    pub distance_m: f64,
    /// The fastest the body went over the ground.
    pub max_speed_ms: f64,
    /// The furthest its up leaned from straight up, and whether that was
    /// past 90 degrees: on its side or its roof at some point.
    pub max_tilt_deg: f64,
    pub rolled_over: bool,
    /// How far its up leans from straight up as the drive ends.
    pub end_tilt_deg: f64,
    /// Every time it left the ground, in order.
    pub jumps: Vec<JumpReport>,
}

/// One time a `drive` left the ground (#1527), and came back to it. A car is
/// off the ground while none of its wheels is down - the count its traction
/// uses, a wheel counting while its ray meets the ground within the
/// suspension's rest length and 15 cm and the car is within 70 degrees of
/// upright - and its underside is more than 10 cm up; a hover-boat, while
/// its underside is higher than its suspension's rest length and 5 cm. Either for
/// two frames running.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct JumpReport {
    /// When it left the ground and when it came back - or `None` while it
    /// was still in the air as the drive ended.
    pub off_s: f64,
    pub landed_s: Option<f64>,
    pub airtime_s: f64,
    /// Where it left the ground and where it came back, (x, z), and how far
    /// apart those are.
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub distance_m: f64,
    /// How far the body rose above where it left the ground, and the most
    /// it had under it at any moment in the air.
    pub rise_m: f64,
    pub max_clearance_m: f64,
    /// Its speed over the ground as it left, and as it landed, and how fast
    /// it was coming down.
    pub off_speed_ms: f64,
    pub landing_speed_ms: f64,
    pub landing_sink_ms: f64,
    /// Its attitude as it landed: nose up positive, right side up positive.
    /// Each is an arcsine, so it folds at 90: a landing on the roof reads
    /// as a level one here, and only `landing_tilt_deg` tells them apart.
    pub landing_pitch_deg: f64,
    pub landing_roll_deg: f64,
    /// How far its up leaned from straight up as it landed: 0 on its
    /// wheels, 90 on a side or its nose, 180 on its roof.
    pub landing_tilt_deg: f64,
}

/// A batch of events for one `agent events` call.
#[derive(Serialize, Debug, PartialEq)]
pub struct Batch {
    /// Which run of the daemon numbered these. Sequence numbers start again
    /// at 1 each time a daemon starts, so a client that sees this change
    /// starts again from `since` 0.
    pub instance: String,
    /// The `since` was ahead of anything this daemon has numbered - a
    /// cursor from an earlier run - so the batch starts from the beginning.
    pub restarted: bool,
    pub events: Vec<AgentEvent>,
    /// What to pass as `since` next time.
    pub next: u64,
    /// Events that came after `since` but were dropped before anyone asked,
    /// because the log only keeps its most recent ones.
    pub missed: u64,
}

/// The daemon's event log: a bounded queue a client can wait on.
pub struct EventLog {
    state: Mutex<Log>,
    arrived: Condvar,
    capacity: usize,
    instance: String,
}

struct Log {
    events: VecDeque<AgentEvent>,
    last_seq: u64,
}

impl EventLog {
    /// A log keeping the most recent `capacity` events, for the daemon run
    /// named `instance`.
    pub fn new(capacity: usize, instance: String) -> Self {
        Self {
            state: Mutex::new(Log {
                events: VecDeque::new(),
                last_seq: 0,
            }),
            arrived: Condvar::new(),
            capacity: capacity.max(1),
            instance,
        }
    }

    /// Record `what`, stamped now, and wake anyone waiting.
    pub fn push(&self, what: EventKind) {
        let mut log = self.lock();
        log.last_seq += 1;
        let event = AgentEvent {
            seq: log.last_seq,
            at: crate::state::now_epoch_secs(),
            what,
        };
        log.events.push_back(event);
        while log.events.len() > self.capacity {
            log.events.pop_front();
        }
        drop(log);
        self.arrived.notify_all();
    }

    /// The `seq` of the latest event, 0 before the first: a cursor that
    /// sees only what happens from now on.
    pub fn last_seq(&self) -> u64 {
        self.lock().last_seq
    }

    /// The events after `since`, waiting up to `wait` for the first one when
    /// there are none yet.
    pub fn after(&self, since: u64, wait: Duration) -> Batch {
        let deadline = Instant::now() + wait;
        let mut log = self.lock();
        let restarted = since > log.last_seq;
        let since = if restarted { 0 } else { since };
        while log.last_seq <= since {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            log = self
                .arrived
                .wait_timeout(log, deadline - now)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        let events: Vec<AgentEvent> = log
            .events
            .iter()
            .filter(|event| event.seq > since)
            .cloned()
            .collect();
        let oldest_kept = log.events.front().map_or(log.last_seq + 1, |e| e.seq);
        Batch {
            instance: self.instance.clone(),
            restarted,
            next: events.last().map_or(since, |e| e.seq),
            missed: oldest_kept.saturating_sub(since + 1),
            events,
        }
    }

    /// The log is plain data, so a panic while it was held cannot have left
    /// it half-written in any way that matters; carry on with it.
    fn lock(&self) -> MutexGuard<'_, Log> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn joined(did: &str) -> EventKind {
        EventKind::PeerJoined {
            did: did.into(),
            handle: None,
        }
    }

    #[test]
    fn events_after_since_are_returned_in_order() {
        let log = EventLog::new(10, "run-1".into());
        log.push(joined("did:plc:a"));
        log.push(joined("did:plc:b"));
        log.push(joined("did:plc:c"));

        let batch = log.after(1, Duration::ZERO);

        let seqs: Vec<u64> = batch.events.iter().map(|e| e.seq).collect();
        assert_eq!(seqs, [2, 3]);
        assert_eq!(batch.next, 3);
        assert_eq!(batch.missed, 0);
    }

    /// Nothing new: an empty batch whose `next` is the `since` asked with, so
    /// a client polling in a loop never goes backwards.
    #[test]
    fn nothing_new_keeps_the_cursor_where_it_was() {
        let log = EventLog::new(10, "run-1".into());
        log.push(joined("did:plc:a"));

        let batch = log.after(1, Duration::ZERO);

        assert!(batch.events.is_empty());
        assert_eq!(batch.next, 1);
    }

    /// A client that fell behind the log's capacity is told how much it
    /// lost, not handed a batch that silently skips.
    #[test]
    fn events_dropped_before_anyone_asked_are_counted() {
        let log = EventLog::new(2, "run-1".into());
        for did in ["did:plc:a", "did:plc:b", "did:plc:c", "did:plc:d"] {
            log.push(joined(did));
        }

        let batch = log.after(0, Duration::ZERO);

        let seqs: Vec<u64> = batch.events.iter().map(|e| e.seq).collect();
        assert_eq!(seqs, [3, 4]);
        assert_eq!(batch.missed, 2);
    }

    /// The wait ends when something happens, not when the timeout does.
    #[test]
    fn a_waiting_reader_wakes_when_an_event_arrives() {
        let log = Arc::new(EventLog::new(10, "run-1".into()));
        let writer = Arc::clone(&log);
        let pushed = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            writer.push(joined("did:plc:late"));
        });

        let started = Instant::now();
        let batch = log.after(0, Duration::from_secs(30));

        assert_eq!(batch.events.len(), 1, "woken by the push");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "long before the timeout"
        );
        pushed.join().expect("the writer finished");
    }

    #[test]
    fn a_wait_with_nothing_happening_times_out_empty() {
        let log = EventLog::new(10, "run-1".into());
        let batch = log.after(0, Duration::from_millis(20));
        assert!(batch.events.is_empty());
        assert_eq!(batch.next, 0);
    }

    /// A cursor from an earlier run of the daemon is ahead of everything
    /// this run has numbered. Waiting for this run to catch up to it would
    /// hide every event until then, so the batch starts over and says so.
    #[test]
    fn a_cursor_from_an_earlier_run_starts_over() {
        let log = EventLog::new(10, "run-2".into());
        log.push(joined("did:plc:a"));

        let batch = log.after(40, Duration::from_secs(30));

        assert!(batch.restarted);
        assert_eq!(batch.instance, "run-2");
        assert_eq!(batch.events.len(), 1, "without waiting out the timeout");
        assert_eq!(batch.next, 1);
    }

    /// The wire form an agent reads.
    #[test]
    fn an_event_serialises_flat_with_its_kind() {
        let log = EventLog::new(10, "run-1".into());
        log.push(EventKind::EnteredWorld {
            room_did: "did:plc:home".into(),
        });
        let batch = log.after(0, Duration::ZERO);
        let json = serde_json::to_value(&batch.events[0]).unwrap();
        assert_eq!(json["seq"], 1);
        assert_eq!(json["kind"], "entered_world");
        assert_eq!(json["room_did"], "did:plc:home");
        assert!(json["at"].is_i64());
    }
}
