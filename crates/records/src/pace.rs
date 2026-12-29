//! A long piece of work on the web, done in steps with frames between them
//! (#2100).
//!
//! In the browser the task pools are the thread the frames are drawn on: a
//! task there stands in the way for as long as it runs without waiting. What
//! is made ready for the region behind a door is made while somebody walks,
//! so it pauses between its steps. The steps and their order are the same
//! either way, and so is what they make.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "wasm32")]
use bevy::platform::time::Instant;
use gen_jobs::{GenJob, GenResult};

/// Where a job is done beside the frames: the game's `offload`.
pub type Beside = fn(GenJob) -> bevy::tasks::Task<GenResult>;

/// Said to a piece of gentle work once somebody waits for it: from then on
/// it goes on in one go.
#[derive(Clone, Default)]
pub struct Hurry(Arc<AtomicBool>);

impl Hurry {
    pub fn now(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn is_on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// How a piece of work goes on: in one go, or with a pause wherever a step
/// has taken as much of a frame as it may.
pub struct Pace {
    /// When the step under way began. `None` in one go.
    #[cfg(target_arch = "wasm32")]
    step_began: Option<Instant>,
    #[cfg(target_arch = "wasm32")]
    hurry: Hurry,
    #[cfg(target_arch = "wasm32")]
    beside: Option<Beside>,
}

impl Pace {
    /// In one go: for somebody waiting for it, and for a thread of its own.
    /// [`rest`](Self::rest) never waits then.
    pub fn at_once() -> Self {
        Self {
            #[cfg(target_arch = "wasm32")]
            step_began: None,
            #[cfg(target_arch = "wasm32")]
            hurry: Hurry::default(),
            #[cfg(target_arch = "wasm32")]
            beside: None,
        }
    }

    /// Beside somebody walking, until `hurry` is said. Off the web this is
    /// [`at_once`](Self::at_once): the work has a thread of its own there.
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    pub fn gently(hurry: &Hurry) -> Self {
        Self {
            #[cfg(target_arch = "wasm32")]
            step_began: Some(Instant::now()),
            #[cfg(target_arch = "wasm32")]
            hurry: hurry.clone(),
            #[cfg(target_arch = "wasm32")]
            beside: None,
        }
    }

    /// With what is one long step in itself done by `beside` (#2119): some
    /// jobs are a tenth of a second on a slow machine, and no pause falls
    /// into one.
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut, unused_variables))]
    pub fn with(mut self, beside: Beside) -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            self.beside = Some(beside);
        }
        self
    }

    /// `job` of the land done, beside the frames where there is such a place
    /// and here where there is none or it does not answer. The same either way.
    pub async fn run(&mut self, job: GenJob) -> GenResult {
        #[cfg(target_arch = "wasm32")]
        if let Some(beside) = self.beside {
            let answer = beside(job.clone()).await;
            // The time it was waited for is none it took of a frame.
            self.step_began = self.step_began.map(|_| Instant::now());
            if !matches!(answer, GenResult::Unanswered) {
                return answer;
            }
        }
        self.rest().await;
        job.run_land()
    }

    /// Between two steps: let a frame go by if it is time to.
    pub async fn rest(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(began) = self.step_began {
            /// The most of a frame a step takes, plus the piece it ends on.
            const A_STEP: core::time::Duration = core::time::Duration::from_millis(8);
            /// A little over a frame at 60 a second: a timer of 0 would come
            /// back before the next frame is drawn, and the steps would add
            /// up to one long one after all.
            const A_FRAME_MS: u32 = 20;
            if began.elapsed() < A_STEP || self.hurry.is_on() {
                return;
            }
            gloo_timers::future::TimeoutFuture::new(A_FRAME_MS).await;
            self.step_began = Some(Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one who waits holds one end and the work the other.
    #[test]
    fn the_word_to_hurry_reaches_the_work() {
        let said = Hurry::default();
        let heard = said.clone();
        assert!(!heard.is_on());
        said.now();
        assert!(heard.is_on());
    }

    /// In one go nothing is waited for: the work ends the first time it is
    /// asked, which is what the callers that are not tasks rely on.
    #[test]
    fn work_in_one_go_never_waits() {
        bevy::tasks::block_on(async {
            let mut pace = Pace::at_once();
            for _ in 0..3 {
                pace.rest().await;
            }
        });
    }
}
