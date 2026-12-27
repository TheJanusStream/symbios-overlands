//! What openings another region has (#2101), for whoever joins one to them:
//! the World Editor's list and the agent's `openings`.
//!
//! Asked for when somebody opens that list or gives that command and at no
//! other time - never for looking at a region, never for selecting an opening.
//! The question is the one a journey asks
//! ([`crate::player::ask_for_region`]), a guest's owner's leave first.
//! What an opening one walks up to needs to know it has from
//! [`crate::next_region`], which goes by where one walks.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use bevy::prelude::*;
use bevy::tasks::Task;
use futures_lite::future;

use super::door::Why;
use crate::guest::GuestVisit;
use crate::pds::{FetchError, PlacedHalf, halves_of};
use crate::player::TravelOutcome;

/// How long an answer is shown before the next look asks again (s): the other
/// owner may be building the far half at this moment.
const KEEPS_SECS: f64 = 20.0;

/// How many regions are asked at once, and how many are remembered.
const ASKS_AT_ONCE: usize = 4;
const REMEMBERS: usize = 32;

/// What a region that was asked for says of its halves.
pub(crate) fn halves_there(outcome: TravelOutcome) -> Result<Vec<PlacedHalf>, Why> {
    match outcome {
        Ok(Ok(Some(mut record))) => {
            record.sanitize();
            Ok(halves_of(&record))
        }
        // No saved world: the one that is made for them has none.
        Ok(Ok(None)) => Ok(Vec::new()),
        Ok(Err(failure)) => Err(unread(&failure)),
        Err(refusal) => Err(Why::Guests(refusal)),
    }
}

/// Why a region that could not be read lets nobody in.
pub(crate) fn unread(failure: &FetchError) -> Why {
    match failure {
        FetchError::NoSuchIdentity | FetchError::Decode(_) => Why::NoWorldThere,
        _ => Why::OutOfReach,
    }
}

pub(crate) type Said = Result<Vec<PlacedHalf>, Why>;

/// The openings of the regions somebody looked into. Forgotten with the
/// session. One board with many readers: a clone reads and writes the same.
#[derive(Resource, Clone, Default)]
pub struct OverThere(Arc<Mutex<Board>>);

#[derive(Default)]
struct Board {
    /// Asked for, and not taken up by [`ask_over_there`] yet.
    wanted: BTreeSet<String>,
    known: BTreeMap<String, (f64, Said)>,
}

impl OverThere {
    /// Look into the region `did`: what is known of it, asking where that is
    /// nothing or old. `None` while the first answer is on its way.
    pub fn look(&self, did: &str) -> Option<Said> {
        let mut board = self.board();
        board.wanted.insert(did.to_owned());
        board.known.get(did).map(|(_, said)| said.clone())
    }

    /// What is known of `did`, asking nobody.
    pub fn known(&self, did: &str) -> Option<Said> {
        self.board().known.get(did).map(|(_, said)| said.clone())
    }

    fn board(&self) -> MutexGuard<'_, Board> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(any(test, feature = "test-kit"))]
    pub fn told(did: &str, said: Said) -> Self {
        let there = Self::default();
        there.board().known.insert(did.to_owned(), (0.0, said));
        there
    }

    #[cfg(any(test, feature = "test-kit"))]
    pub fn asked(&self) -> Vec<String> {
        self.board().wanted.iter().cloned().collect()
    }
}

/// Ask what was wished for, and take in what has come.
pub(crate) fn ask_over_there(
    there: Res<OverThere>,
    guest: Option<Res<GuestVisit>>,
    time: Res<Time<Real>>,
    mut asking: Local<BTreeMap<String, Task<TravelOutcome>>>,
) {
    let now = time.elapsed_secs_f64();
    let mut told = Vec::new();
    asking.retain(|did, task| {
        let Some(outcome) = future::block_on(future::poll_once(task)) else {
            return true;
        };
        told.push((did.clone(), (now, halves_there(outcome))));
        false
    });
    let mut board = there.board();
    board.known.extend(told);
    for did in std::mem::take(&mut board.wanted) {
        let fresh = board
            .known
            .get(&did)
            .is_some_and(|(at, _)| now - at < KEEPS_SECS);
        // One too many is asked for again by whoever still looks.
        if fresh || asking.contains_key(&did) || asking.len() >= ASKS_AT_ONCE {
            continue;
        }
        if board.known.len() >= REMEMBERS {
            board.known.clear();
        }
        let ask = crate::player::ask_for_region(did.clone(), guest.is_some());
        asking.insert(did, ask);
    }
}
