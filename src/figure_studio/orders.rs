//! What a figure goes through before it can stand: its record made from its recipe, its body built.
//!
//! Both away from the frame where there are threads. In the browser a record is made in the page's own thread, one at a
//! time, and a body in the worker, as every body there is.

use std::sync::Arc;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};

use super::Sitter;
use super::sitting::Ready;
use crate::offload::GenResult;
use crate::pds::AvatarRecord;
use crate::pds::avatar::words::AvatarWords;
use crate::player::headgear::hat_worn;
use crate::player::visuals::rigged_build_job;

/// What a sitter's recipe gives: the avatar, and what is said of it.
pub(super) struct Made {
    pub record: Arc<AvatarRecord>,
    pub words: AvatarWords,
}

pub(super) enum Order {
    Waiting,
    Making(Task<Made>),
    Building(Arc<AvatarRecord>, Task<GenResult>),
    Ready(Arc<AvatarRecord>, Ready),
    /// The engine could not build this body.
    Failed,
}

/// How much of the machine the studio may still take this frame.
pub(super) struct Hands {
    /// Records that may still be begun.
    pub making: usize,
    /// Bodies that may still be begun. One that is built and waits for its turn counts: it is some megabytes.
    pub building: usize,
}

impl Hands {
    /// All there are. Three bodies at a time leave a small machine a processor to play with, and the browser a worker for
    /// everybody else's.
    pub fn free() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self {
                making: 1,
                building: 2,
            }
        } else {
            Self {
                making: 4,
                building: 3,
            }
        }
    }
}

impl Order {
    /// Whether it takes up a hand.
    pub fn takes(&self, hands: &mut Hands) {
        match self {
            Self::Making(_) => hands.making = hands.making.saturating_sub(1),
            Self::Building(..) | Self::Ready(..) => {
                hands.building = hands.building.saturating_sub(1);
            }
            Self::Waiting | Self::Failed => {}
        }
    }

    /// The next step, if there is a hand for it: a body is built with a skin as wide as `atlas` has it. Answers what is
    /// said of the avatar once, when that is known.
    pub fn go_on(
        &mut self,
        sitter: &Sitter,
        atlas: fn(&symbios_avatar::AvatarRecord) -> u32,
        hands: &mut Hands,
    ) -> Option<AvatarWords> {
        match self {
            Self::Waiting if hands.making > 0 => {
                hands.making -= 1;
                let sitter = sitter.clone();
                *self =
                    Self::Making(AsyncComputeTaskPool::get().spawn(async move { sitter.make() }));
                None
            }
            Self::Making(task) => {
                // Built only when there is a hand, and landed only then: an avatar that waits here is a small one.
                if hands.building == 0 {
                    return None;
                }
                let Made { record, words } = block_on(future::poll_once(task))?;
                hands.building -= 1;
                let rigged = record
                    .body
                    .rigged_ref()
                    .and_then(|rig| rig.resolved.as_ref());
                *self = match rigged {
                    Some(rigged) => {
                        let hat = hat_worn(&rigged.body, &rigged.attachments);
                        let job = rigged_build_job(&rigged.body, atlas(&rigged.body), hat);
                        Self::Building(record, crate::offload::offload(job))
                    }
                    None => Self::Ready(record, Ready::Craft),
                };
                Some(words)
            }
            Self::Building(record, task) => {
                let (body, hat_line) = match block_on(future::poll_once(task))? {
                    GenResult::Avatar(body) => (body, None),
                    GenResult::MeasuredAvatar { body, hat_line } => (body, hat_line),
                    _ => {
                        error!("a figure's build returned another job's result");
                        (None, None)
                    }
                };
                *self = match body {
                    Some(body) => Self::Ready(record.clone(), Ready::Body(body, hat_line)),
                    None => Self::Failed,
                };
                None
            }
            Self::Waiting | Self::Ready(..) | Self::Failed => None,
        }
    }

    /// The figure, if it is ready to stand; it is somebody else's from then on.
    pub fn take(&mut self) -> Option<(Arc<AvatarRecord>, Ready)> {
        if !matches!(self, Self::Ready(..)) {
            return None;
        }
        match std::mem::replace(self, Self::Waiting) {
            Self::Ready(record, ready) => Some((record, ready)),
            _ => None,
        }
    }
}

/// A clock for the log: how long somebody waited for a picture.
#[derive(Clone, Copy)]
pub(super) struct Since(Instant);

impl Since {
    pub fn now() -> Self {
        Self(Instant::now())
    }

    pub fn millis(self) -> u128 {
        self.0.elapsed().as_millis()
    }
}
