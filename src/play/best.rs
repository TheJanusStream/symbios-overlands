//! Best times (#1989, Group 30 slice C): the visitor's fastest run of each
//! course and fastest completion of each hunt, kept on this computer.
//!
//! **Whose and where.** [`BestTimes`] is one of the live resources an
//! account's settings are installed into (`prefs::AccountPrefs::best_times`):
//! saved with the rest of the account's prefs to its own slot (a native
//! file, the browser's `localStorage`), swapped with them when another
//! account signs in, and written only after a real new best (the
//! guarded-dirty contract of #879: the recording system borrows the
//! resource bypassed and marks it changed only when a time beats the one
//! kept). A guest holds no prefs owner, so a guest's bests live in the same
//! resource for the visit and nothing writes them; the visit's end installs
//! the login screen's empty set. A guest who signs in mid-visit (#1979)
//! keeps nothing from the visit: the visit ends on the way to the sign-in
//! card, and the account's own set is installed on arrival.
//!
//! **What a best is keyed by.** A course is its world plus its name, never
//! an entity (every edit rebuilds the entities): the world is the
//! [`CurrentRoomDid`](crate::state::CurrentRoomDid), the owner's DID, and
//! the name is the course or hunt name the record carries. A course and a
//! hunt of the same name in the same world are two boards, never one.
//!
//! **What is stored.** Whole milliseconds ([`millis`]), never a float on
//! disk. A new best is faster at the resolution the visitor reads, the
//! hundredths [`format_clock`](super::hud::format_clock) cuts to: a time
//! that would read the same as the best is a tie, which keeps the time that
//! set it, so no toast says "new best (was 1:23.41)" of a 1:23.41.
//!
//! **Read leniently, merged on every write** (critic M2 and M1). The bests
//! ride in the account's one prefs slot beside its mute list and settings,
//! and a slot that fails to parse is started over whole. So they are read
//! as #1119 reads a record's numbers: an entry that does not parse (a hand
//! edit, a shape a newer build wrote) is dropped alone, `ms` is read wide
//! and saturated, a board of the wrong shape reads empty, duplicates keep
//! their fastest, and a board past its cap keeps its most recent - never a
//! failure of the slot. And as a best only ever improves, the prefs layer
//! writes the account's slot with the bests already in it merged in
//! ([`BestTimes::merged`]): a second session of the same account (#1203)
//! holding an older copy cannot write a best away. A feature that clears
//! bests would have to clear the slot's too.
//!
//! **The cap.** The browser's `localStorage` quota is about 5 MiB per
//! origin, shared by every account's prefs slot, the OAuth session blob and
//! the crash log. Each board keeps at most [`MAX_COURSES`] or [`MAX_HUNTS`]
//! entries, in the order they were last bettered (the most recent last), so
//! a new board past the cap evicts the entry bettered longest ago - no wall
//! clock is needed, as the list's own order is the recency. A sanitised
//! name is at most 32 characters and a `did:plc` 32, so an entry is about
//! 120 bytes of pretty JSON, and the 400 at the cap about 50 KB per
//! account: one percent of the quota.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use bevy::prelude::*;

use crate::pds::limits::MAX_PLAY_NAME_CHARS;

/// The most course bests one account keeps.
pub const MAX_COURSES: usize = 200;
/// The most hunt bests one account keeps.
pub const MAX_HUNTS: usize = 200;

/// The longest world DID an entry read from a slot may carry, in bytes:
/// the DID syntax's own ceiling. A longer one names no world and is
/// dropped, as a name longer than a sanitised name can be is.
const MAX_WORLD_BYTES: usize = 2048;

/// Which board a best is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// A course's fastest run, start to finish.
    Course,
    /// A hunt's fastest completion, first find to last.
    Hunt,
}

/// One best: a world, a course or hunt name in it, and its time. Read from
/// a slot only through [`BestTimes`]'s lenient reading.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct BestTime {
    /// The world, by its owner's DID.
    pub world: String,
    /// The course or hunt name.
    pub name: String,
    /// The time, in whole milliseconds.
    pub ms: u32,
}

/// What a finished time did to its board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BestOutcome {
    /// The first time kept for it: a new best.
    First,
    /// Faster than the best kept, which was `previous` ms: a new best.
    Better {
        /// The best it beat (ms).
        previous: u32,
    },
    /// Not faster than the best kept, `best` ms, which stands.
    NotBetter {
        /// The best that stands (ms).
        best: u32,
    },
}

impl BestOutcome {
    /// Whether the time is the new best.
    pub fn is_new_best(self) -> bool {
        !matches!(self, BestOutcome::NotBetter { .. })
    }
}

/// The local visitor's best times, per course and per hunt, in the order
/// each was last bettered (oldest first). See the module docs.
///
/// Prefs-owned: installed and saved by `prefs`, never removed at logout.
/// Deserialising never fails on well-formed JSON: see
/// [`BestTimes::from_stored`].
#[derive(Resource, Serialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct BestTimes {
    /// The courses' bests.
    pub courses: Vec<BestTime>,
    /// The hunts' bests.
    pub hunts: Vec<BestTime>,
}

impl<'de> Deserialize<'de> for BestTimes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let stored = serde_json::Value::deserialize(deserializer)?;
        Ok(Self::from_stored(&stored))
    }
}

/// One entry as a slot holds it, or `None` for one this build cannot use:
/// a missing or non-text world or name, a name longer than a sanitised
/// name can be, a world longer than a DID can be, or a time that is not a
/// number of zero or more. The time is read wide - an integer of any size
/// or a fraction - rounded, and saturated at `u32::MAX` ms (#1119).
fn stored_entry(entry: &serde_json::Value) -> Option<BestTime> {
    let world = entry.get("world")?.as_str()?;
    let name = entry.get("name")?.as_str()?;
    if world.is_empty()
        || world.len() > MAX_WORLD_BYTES
        || name.is_empty()
        || name.chars().count() > MAX_PLAY_NAME_CHARS
    {
        return None;
    }
    let ms = entry.get("ms")?.as_f64()?;
    if !ms.is_finite() || ms < 0.0 {
        return None;
    }
    Some(BestTime {
        world: world.to_owned(),
        name: name.to_owned(),
        ms: ms.round().min(f64::from(u32::MAX)) as u32,
    })
}

/// `list` with one entry per world and name - the fastest time kept, at
/// the place of its last entry, the most recent - and, past `cap`, the
/// most recent `cap` alone. One pass, newest first, so a slot of any size
/// costs its length and no more.
fn normalised(list: Vec<BestTime>, cap: usize) -> Vec<BestTime> {
    let mut newest_first: Vec<BestTime> = Vec::new();
    let mut place: HashMap<(String, String), usize> = HashMap::new();
    for entry in list.into_iter().rev() {
        let key = (entry.world.clone(), entry.name.clone());
        match place.get(&key) {
            Some(&at) => newest_first[at].ms = newest_first[at].ms.min(entry.ms),
            None => {
                place.insert(key, newest_first.len());
                newest_first.push(entry);
            }
        }
    }
    newest_first.truncate(cap);
    newest_first.reverse();
    newest_first
}

/// `seconds` as whole milliseconds, rounded; a negative or non-finite time
/// counts as 0, and one past `u32::MAX` ms (49 days) as that.
pub fn millis(seconds: f64) -> u32 {
    if !seconds.is_finite() {
        return 0;
    }
    (seconds * 1000.0).round().clamp(0.0, f64::from(u32::MAX)) as u32
}

impl BestTimes {
    /// Whether no best is kept on either board.
    pub fn is_empty(&self) -> bool {
        self.courses.is_empty() && self.hunts.is_empty()
    }

    /// The bests a slot holds, read leniently (see the module docs): what
    /// cannot be used is dropped entry by entry, never the whole set, and
    /// each board comes back with one entry per world and name and no more
    /// than its cap.
    pub fn from_stored(stored: &serde_json::Value) -> Self {
        let board = |key: &str, cap: usize| {
            let entries = stored
                .get(key)
                .and_then(serde_json::Value::as_array)
                .map(|list| list.iter().filter_map(stored_entry).collect())
                .unwrap_or_default();
            normalised(entries, cap)
        };
        Self {
            courses: board("courses", MAX_COURSES),
            hunts: board("hunts", MAX_HUNTS),
        }
    }

    /// `stored` (a slot's) and `live` (this session's) as one set, for the
    /// slot's next write: every best either holds, the fastest where both
    /// do, in the order each was last bettered - the slot's own entries
    /// first, then this session's, which are its most recent - and each
    /// board within its cap. Nothing either holds is lost but what the cap
    /// evicts, as a best only ever improves.
    pub fn merged(stored: &Self, live: &Self) -> Self {
        let both = |stored: &[BestTime], live: &[BestTime], cap| {
            normalised(stored.iter().chain(live).cloned().collect(), cap)
        };
        Self {
            courses: both(&stored.courses, &live.courses, MAX_COURSES),
            hunts: both(&stored.hunts, &live.hunts, MAX_HUNTS),
        }
    }

    fn board(&self, board: Board) -> &Vec<BestTime> {
        match board {
            Board::Course => &self.courses,
            Board::Hunt => &self.hunts,
        }
    }

    /// The best kept for `name` in `world` on `board`, in ms.
    pub fn best(&self, board: Board, world: &str, name: &str) -> Option<u32> {
        self.board(board)
            .iter()
            .find(|best| best.world == world && best.name == name)
            .map(|best| best.ms)
    }

    /// Whether `ms` for `name` in `world` would be a new best, without
    /// keeping it: the first, or faster in the hundredths the visitor reads
    /// (a time that reads the same is a tie).
    pub fn outcome(&self, board: Board, world: &str, name: &str, ms: u32) -> BestOutcome {
        match self.best(board, world, name) {
            None => BestOutcome::First,
            Some(best) if ms / 10 < best / 10 => BestOutcome::Better { previous: best },
            Some(best) => BestOutcome::NotBetter { best },
        }
    }

    /// Keep `ms` for `name` in `world` if it is a new best - faster in the
    /// hundredths shown than the one kept, or the first. A new best moves
    /// to the end of its board, and a board past its cap drops the entry
    /// bettered longest ago. A time that is not a new best changes nothing,
    /// so a caller that borrowed the resource bypassed marks it changed
    /// exactly when [`BestOutcome::is_new_best`].
    pub fn record(&mut self, board: Board, world: &str, name: &str, ms: u32) -> BestOutcome {
        let outcome = self.outcome(board, world, name, ms);
        if !outcome.is_new_best() {
            return outcome;
        }
        let (list, cap) = match board {
            Board::Course => (&mut self.courses, MAX_COURSES),
            Board::Hunt => (&mut self.hunts, MAX_HUNTS),
        };
        list.retain(|best| !(best.world == world && best.name == name));
        list.push(BestTime {
            world: world.to_owned(),
            name: name.to_owned(),
            ms,
        });
        if list.len() > cap {
            let excess = list.len() - cap;
            list.drain(..excess);
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &str = "did:plc:world";

    #[test]
    fn a_new_best_is_strictly_fewer_milliseconds() {
        let mut bests = BestTimes::default();
        assert_eq!(
            bests.record(Board::Course, W, "loop", 83_412),
            BestOutcome::First
        );
        assert_eq!(
            bests.record(Board::Course, W, "loop", 83_412),
            BestOutcome::NotBetter { best: 83_412 },
            "a tie keeps the time that set it"
        );
        assert_eq!(
            bests.record(Board::Course, W, "loop", 90_000),
            BestOutcome::NotBetter { best: 83_412 }
        );
        // Critic L2: 1:23.41 again, though a millisecond faster, is a tie;
        // 1:23.40 is a new best.
        assert_eq!(
            bests.record(Board::Course, W, "loop", 83_410),
            BestOutcome::NotBetter { best: 83_412 },
            "a time that reads the same is a tie"
        );
        assert_eq!(
            bests.record(Board::Course, W, "loop", 83_409),
            BestOutcome::Better { previous: 83_412 }
        );
        assert_eq!(bests.best(Board::Course, W, "loop"), Some(83_409));
        assert_eq!(bests.courses.len(), 1, "one entry per course");
    }

    /// Critic M2 and L1: a slot is read entry by entry. What cannot be used
    /// goes alone - never the slot, whose mute list rides beside the bests -
    /// `ms` is read wide, duplicates keep their fastest at their most
    /// recent place, and a board past its cap keeps its most recent.
    #[test]
    fn a_slot_is_read_leniently_entry_by_entry() {
        let good = serde_json::json!({"world": W, "name": "loop", "ms": 83412});
        let stored = serde_json::json!({
            "courses": [
                good,
                {"world": W, "name": "neg", "ms": -1},
                {"world": W, "name": "none"},
                {"world": W, "name": "text", "ms": "fast"},
                {"world": W, "ms": 5},
                {"world": W, "name": "x".repeat(33), "ms": 5},
                {"world": W, "name": "huge", "ms": 5_000_000_000_u64},
                {"world": W, "name": "half", "ms": 1.5},
                {"world": W, "name": "dup", "ms": 80000},
                {"world": W, "name": "dup", "ms": 90000, "lap": 2},
            ],
            "hunts": "not a list",
        });
        let bests: BestTimes = serde_json::from_value(stored).expect("never fails");
        let kept: Vec<(&str, u32)> = bests
            .courses
            .iter()
            .map(|best| (best.name.as_str(), best.ms))
            .collect();
        assert_eq!(
            kept,
            vec![
                ("loop", 83_412),
                ("huge", u32::MAX),
                ("half", 2),
                ("dup", 80_000)
            ]
        );
        assert!(bests.hunts.is_empty());
        for odd in [
            serde_json::json!(5),
            serde_json::json!([1, 2]),
            serde_json::json!({}),
        ] {
            let bests: BestTimes = serde_json::from_value(odd).expect("never fails");
            assert_eq!(bests, BestTimes::default());
        }

        let crowded = serde_json::json!({
            "courses": (0..MAX_COURSES + 50)
                .map(|i| serde_json::json!({"world": W, "name": format!("c{i}"), "ms": 1000}))
                .collect::<Vec<_>>(),
        });
        let bests: BestTimes = serde_json::from_value(crowded).expect("never fails");
        assert_eq!(bests.courses.len(), MAX_COURSES);
        assert_eq!(bests.courses[0].name, "c50", "the oldest went");
    }

    /// Critic M1: a slot written by another session of the same account is
    /// merged, never overwritten - every best either holds, the fastest
    /// where both do, this session's entries the most recent.
    #[test]
    fn merging_keeps_every_best_either_session_holds() {
        let mut stored = BestTimes::default();
        stored.record(Board::Course, W, "theirs", 83_412);
        stored.record(Board::Course, W, "both", 70_000);
        stored.record(Board::Hunt, W, "gold", 9_000);
        let mut live = BestTimes::default();
        live.record(Board::Course, W, "both", 75_000);
        live.record(Board::Course, W, "mine", 60_000);
        let merged = BestTimes::merged(&stored, &live);
        let courses: Vec<(&str, u32)> = merged
            .courses
            .iter()
            .map(|best| (best.name.as_str(), best.ms))
            .collect();
        assert_eq!(
            courses,
            vec![("theirs", 83_412), ("both", 70_000), ("mine", 60_000)]
        );
        assert_eq!(merged.best(Board::Hunt, W, "gold"), Some(9_000));
        assert_eq!(BestTimes::merged(&merged, &merged), merged, "idempotent");
    }

    /// A course is its world plus its name, and a course and a hunt of one
    /// name are two boards.
    #[test]
    fn bests_are_keyed_by_world_name_and_board() {
        let mut bests = BestTimes::default();
        bests.record(Board::Course, W, "gold", 1_000);
        assert_eq!(bests.best(Board::Course, "did:plc:other", "gold"), None);
        assert_eq!(bests.best(Board::Hunt, W, "gold"), None);
        assert_eq!(
            bests.record(Board::Hunt, W, "gold", 5_000),
            BestOutcome::First
        );
        assert_eq!(bests.best(Board::Course, W, "gold"), Some(1_000));
        assert_eq!(bests.best(Board::Hunt, W, "gold"), Some(5_000));
    }

    /// Past the cap the entry bettered longest ago goes; bettering an
    /// entry makes it the most recent, and a time that is not a best does
    /// not.
    #[test]
    fn a_full_board_evicts_the_least_recently_bettered() {
        let mut bests = BestTimes::default();
        for i in 0..MAX_COURSES {
            bests.record(Board::Course, W, &format!("c{i}"), 10_000);
        }
        assert_eq!(bests.courses.len(), MAX_COURSES);
        // c0 is bettered, so it is the most recent; c1 is run slower,
        // which changes nothing.
        bests.record(Board::Course, W, "c0", 9_000);
        bests.record(Board::Course, W, "c1", 11_000);
        bests.record(Board::Course, W, "new", 5_000);
        assert_eq!(bests.courses.len(), MAX_COURSES);
        assert_eq!(bests.best(Board::Course, W, "c1"), None, "evicted");
        assert_eq!(bests.best(Board::Course, W, "c0"), Some(9_000));
        assert_eq!(bests.best(Board::Course, W, "new"), Some(5_000));
        assert_eq!(bests.courses.last().map(|b| b.name.as_str()), Some("new"));
        // The hunts' board has a cap of its own.
        for i in 0..=MAX_HUNTS {
            bests.record(Board::Hunt, W, &format!("h{i}"), 1);
        }
        assert_eq!(bests.hunts.len(), MAX_HUNTS);
        assert_eq!(bests.best(Board::Hunt, W, "h0"), None);
        assert_eq!(bests.courses.len(), MAX_COURSES, "untouched");
    }

    #[test]
    fn times_are_kept_in_whole_milliseconds() {
        assert_eq!(millis(83.4116), 83_412);
        assert_eq!(millis(0.0004), 0);
        assert_eq!(millis(-1.0), 0);
        assert_eq!(millis(f64::NAN), 0);
        assert_eq!(millis(f64::INFINITY), 0);
        assert_eq!(millis(1e12), u32::MAX);
    }

    /// The wire shape: integers on disk, and a slot missing either board
    /// (or both) loads.
    #[test]
    fn the_stored_shape_is_integer_milliseconds() {
        let mut bests = BestTimes::default();
        bests.record(Board::Course, W, "loop", 83_412);
        let json = serde_json::to_value(&bests).expect("serialises");
        assert_eq!(
            json,
            serde_json::json!({
                "courses": [{"world": W, "name": "loop", "ms": 83412}],
                "hunts": []
            })
        );
        let empty: BestTimes = serde_json::from_str("{}").expect("loads");
        assert_eq!(empty, BestTimes::default());
    }

    /// The cap's arithmetic, against the quota it protects: a full set of
    /// long entries stays far under 5 MiB.
    #[test]
    fn a_full_set_is_a_small_share_of_the_quota() {
        let mut bests = BestTimes::default();
        let name = "\u{00e9}".repeat(32);
        let world = format!("did:plc:{}", "a".repeat(24));
        for i in 0..MAX_COURSES {
            bests.record(Board::Course, &world, &format!("{i}{name}"), u32::MAX - 1);
        }
        for i in 0..MAX_HUNTS {
            bests.record(Board::Hunt, &world, &format!("{i}{name}"), u32::MAX - 1);
        }
        let bytes = serde_json::to_string_pretty(&bests)
            .expect("serialises")
            .len();
        assert!(bytes < 100_000, "{bytes} bytes");
    }
}
