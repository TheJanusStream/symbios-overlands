//! Hunts (#1988): the count of one hunt's pieces the local visitor has
//! found, and the time from the first find to the last.
//!
//! Pure logic, as [`super::run`] is: the runtime ([`super::runtime`])
//! detects the touches, hides the pieces found and tells the book which
//! hunt each find belongs to and how many pieces that hunt has standing;
//! the book counts and keeps the clock. A hunt is its world plus its hunt
//! name, never an entity.
//!
//! **The clock** counts fixed physics steps from the first find, paused
//! while the body is frozen (such steps are never handed in), with the same
//! sub-step precision a course run has: the first find's step counts
//! `1 - t`, every later counted step 1, and the last find's step `t`.
//!
//! **A hunt resets on a world rebuild or edit and on leaving the world**
//! ([`HuntBook::reset`]; the found pieces come back with it), and one hunt
//! alone when the visitor starts it over (#2013, [`HuntBook::forget`]). A
//! respawn, a teleport or a body swap leaves it be: a hunt can last many
//! minutes, and a world's own portals, or a swap to flight, may be how it
//! is meant to be played. Several hunts run at once.

use std::collections::BTreeMap;

use super::{HuntProgress, PlayEvent};

/// One hunt's state.
#[derive(Clone, Debug, Default, PartialEq)]
struct Hunt {
    /// Pieces found so far.
    found: u32,
    /// Fixed steps counted since the first find, sub-step fractions
    /// included; `None` before it.
    steps: Option<f64>,
    /// Whether every piece is found: the clock has stopped.
    complete: bool,
}

/// Every hunt of the world, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HuntBook {
    hunts: BTreeMap<String, Hunt>,
}

impl HuntBook {
    /// A piece of `hunt` was found `t` of the way through this step;
    /// `pieces` of that hunt stand in the world. Events go to `events`.
    pub fn find(&mut self, hunt: &str, t: f32, pieces: u32, dt: f64, events: &mut Vec<PlayEvent>) {
        let state = match self.hunts.get_mut(hunt) {
            Some(state) => state,
            None => self.hunts.entry(hunt.to_owned()).or_default(),
        };
        if state.complete {
            return;
        }
        state.found += 1;
        // The step's own end adds 1, so the first find's step counts 1 - t.
        let steps = state.steps.get_or_insert(-f64::from(t));
        events.push(PlayEvent::PieceFound {
            hunt: hunt.to_owned(),
            found: state.found,
            pieces,
        });
        if state.found >= pieces {
            // The clock stops here: the last find's step counts `t`.
            *steps += f64::from(t);
            state.complete = true;
            events.push(PlayEvent::HuntCompleted {
                hunt: hunt.to_owned(),
                seconds: *steps * dt,
                pieces,
            });
        }
    }

    /// The end of a counted step: every hunt under way counts it.
    pub fn end_step(&mut self) {
        for hunt in self.hunts.values_mut() {
            if !hunt.complete
                && let Some(steps) = hunt.steps.as_mut()
            {
                *steps += 1.0;
            }
        }
    }

    /// Forget every hunt: a rebuild, an edit, or leaving the world.
    pub fn reset(&mut self) {
        self.hunts.clear();
    }

    /// Forget `hunt` alone (#2013): its count, its clock and its
    /// completion, as if nothing of it had been found; every other hunt goes
    /// on. How many finds were forgotten.
    pub fn forget(&mut self, hunt: &str) -> u32 {
        self.hunts.remove(hunt).map_or(0, |state| state.found)
    }

    /// How many pieces of `hunt` are found.
    pub fn found(&self, hunt: &str) -> u32 {
        self.hunts.get(hunt).map_or(0, |state| state.found)
    }

    /// Each hunt standing in the world - `pieces` gives each hunt's count
    /// of standing pieces - with what is found of it, for the HUD.
    pub fn progress(&self, pieces: &BTreeMap<String, u32>, dt: f64) -> Vec<HuntProgress> {
        pieces
            .iter()
            .map(|(hunt, &pieces)| {
                let state = self.hunts.get(hunt);
                HuntProgress {
                    hunt: hunt.clone(),
                    found: state.map_or(0, |state| state.found),
                    pieces,
                    seconds: state
                        .and_then(|state| state.steps)
                        .map_or(0.0, |steps| steps.max(0.0) * dt),
                    complete: state.is_some_and(|state| state.complete),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 64.0;

    fn completed(events: &[PlayEvent]) -> Option<f64> {
        events.iter().find_map(|event| match event {
            PlayEvent::HuntCompleted { seconds, .. } => Some(*seconds),
            _ => None,
        })
    }

    #[test]
    fn finds_are_counted_and_the_last_one_completes_the_hunt_with_its_time() {
        let mut book = HuntBook::default();
        let mut events = Vec::new();
        book.find("gold", 0.5, 3, DT, &mut events);
        assert_eq!(
            events,
            vec![PlayEvent::PieceFound {
                hunt: "gold".into(),
                found: 1,
                pieces: 3
            }]
        );
        book.end_step();
        for _ in 0..9 {
            book.end_step();
        }
        events.clear();
        book.find("gold", 0.0, 3, DT, &mut events);
        book.end_step();
        assert_eq!(completed(&events), None);
        events.clear();
        book.find("gold", 0.25, 3, DT, &mut events);
        // 0.5 of the first step, 10 whole steps, then 0.25.
        let seconds = completed(&events).expect("the third find completes it");
        assert!((seconds - 10.75 * DT).abs() < 1e-9, "{seconds}");
        book.end_step();
        let progress = book.progress(&BTreeMap::from([("gold".to_string(), 3)]), DT);
        assert!(progress[0].complete);
        assert!(
            (progress[0].seconds - 10.75 * DT).abs() < 1e-9,
            "the clock stopped at the last find"
        );
    }

    #[test]
    fn two_hunts_run_at_once() {
        let mut book = HuntBook::default();
        let mut events = Vec::new();
        book.find("gold", 0.0, 2, DT, &mut events);
        book.end_step();
        book.find("seeds", 0.0, 1, DT, &mut events);
        book.end_step();
        assert_eq!(book.found("gold"), 1);
        assert_eq!(book.found("seeds"), 1);
        assert_eq!(
            completed(&events),
            Some(0.0),
            "a one-piece hunt is done at once"
        );
        let progress = book.progress(
            &BTreeMap::from([("gold".to_string(), 2), ("seeds".to_string(), 1)]),
            DT,
        );
        assert!(!progress[0].complete && progress[1].complete);
        assert!((progress[0].seconds - 2.0 * DT).abs() < 1e-9);
    }

    #[test]
    fn a_reset_forgets_every_find() {
        let mut book = HuntBook::default();
        let mut events = Vec::new();
        book.find("gold", 0.0, 2, DT, &mut events);
        book.reset();
        assert_eq!(book.found("gold"), 0);
        let progress = book.progress(&BTreeMap::from([("gold".to_string(), 2)]), DT);
        assert_eq!((progress[0].found, progress[0].seconds), (0, 0.0));
    }

    /// #2013: starting one hunt over forgets its finds, its clock and its
    /// completion, and leaves every other hunt as it was.
    #[test]
    fn forgetting_one_hunt_leaves_the_others() {
        let mut book = HuntBook::default();
        let mut events = Vec::new();
        book.find("gold", 0.0, 2, DT, &mut events);
        book.end_step();
        book.find("gold", 0.0, 2, DT, &mut events);
        book.find("seeds", 0.0, 3, DT, &mut events);
        book.end_step();
        assert_eq!(book.forget("gold"), 2, "both finds forgotten");
        assert_eq!(book.forget("gold"), 0, "nothing left to forget");
        assert_eq!(book.forget("nowhere"), 0);
        let pieces = BTreeMap::from([("gold".to_string(), 2), ("seeds".to_string(), 3)]);
        let progress = book.progress(&pieces, DT);
        assert_eq!(
            (progress[0].found, progress[0].seconds, progress[0].complete),
            (0, 0.0, false)
        );
        assert_eq!(progress[1].found, 1, "the other hunt goes on");
        // Found again from the start: counted from one, timed afresh.
        events.clear();
        book.find("gold", 0.0, 2, DT, &mut events);
        assert_eq!(
            events,
            vec![PlayEvent::PieceFound {
                hunt: "gold".into(),
                found: 1,
                pieces: 2
            }]
        );
    }
}
