//! How many frames the graphics card may be behind in the WebGL2 build
//! (#2111).
//!
//! Everything a frame sends to the card stays in the page's memory until the
//! card is through with it: with a few thousand things in view that is about
//! 15 MB a frame. Nothing there keeps the frames from getting ahead of the
//! card. A visit to a large hall held steady for minutes, until another
//! program began to use the same card. The waiting frames then took the page
//! from 1.9 GB to the 4 GB a page may have within twelve seconds, and it froze.
//!
//! So the frames are counted. While more than [`MAY_WAIT`] of them wait, the
//! next one is begun later, and later still the more there are
//! ([`pause`]). A card that is merely slow settles a frame or two above the
//! limit; one that does nothing at all gets one more frame a second.
//!
//! WebGL2 only: the desktop's window hands out no further picture to draw
//! into while the card is behind, and in the WebGPU build the browser itself
//! holds what is sent.

use std::time::Duration;

/// This many frames may wait for the card before the next one is put off.
/// One or two always do: a finished frame is only noticed at the next one.
const MAY_WAIT: u32 = 4;

/// The longest a frame is put off. The card is asked again with each frame, so
/// this is also how soon a picture that stood still moves again.
const LONGEST: Duration = Duration::from_secs(1);

/// From the beginning of one frame to that of the next while `waiting` frames
/// wait for the card, or `None` where they may follow as fast as they come:
/// 50 ms for the first over the limit, twice that for each further one.
fn pause(waiting: u32) -> Option<Duration> {
    let over = waiting.checked_sub(MAY_WAIT + 1)?;
    // Past a few doublings the longest has long been reached.
    Some((Duration::from_millis(50) * (1 << over.min(8))).min(LONGEST))
}

#[cfg(all(target_arch = "wasm32", webgl2))]
pub use web::FramesWaitingPlugin;

#[cfg(all(target_arch = "wasm32", webgl2))]
mod web {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use bevy::prelude::*;
    use bevy::render::renderer::RenderQueue;
    use bevy::winit::{UpdateMode, WinitSettings};

    use crate::diagnostics::{MetricsRegistry, names};

    /// Counts the frames the card has not finished, and holds the next one
    /// back while there are too many.
    pub struct FramesWaitingPlugin;

    impl Plugin for FramesWaitingPlugin {
        fn build(&self, app: &mut App) {
            app.init_resource::<FramesWaiting>()
                .add_systems(Last, wait_for_the_card);
        }
    }

    #[derive(Resource, Default)]
    struct FramesWaiting {
        /// Sent to the card and not finished by it.
        count: Arc<AtomicU32>,
        /// How frames followed each other before they were held back.
        before: Option<WinitSettings>,
        /// The most that waited since the reading was last written down.
        most: u32,
        written: f64,
    }

    /// Asks to be told when the frame before this one is through, and sets
    /// when the next one begins by how many are not.
    fn wait_for_the_card(
        queue: Option<Res<RenderQueue>>,
        mut frames: ResMut<FramesWaiting>,
        mut window_loop: ResMut<WinitSettings>,
        mut metrics: ResMut<MetricsRegistry>,
        time: Res<Time<Real>>,
    ) {
        let Some(queue) = queue else {
            return;
        };
        let waiting = frames.count.fetch_add(1, Ordering::Relaxed) + 1;
        let count = frames.count.clone();
        queue.on_submitted_work_done(move || {
            count.fetch_sub(1, Ordering::Relaxed);
        });
        frames.most = frames.most.max(waiting);
        if time.elapsed_secs_f64() - frames.written >= 1.0 {
            frames.written = time.elapsed_secs_f64();
            let most = std::mem::take(&mut frames.most);
            metrics.observe_gauge(names::RUNTIME_FRAMES_WAITING, f64::from(most));
        }

        match super::pause(waiting) {
            Some(wait) => {
                if frames.before.is_none() {
                    frames.before = Some(window_loop.clone());
                }
                // Nothing cuts the pause short, a moved mouse least of all.
                let held = UpdateMode::Reactive {
                    wait,
                    react_to_device_events: false,
                    react_to_user_events: false,
                    react_to_window_events: false,
                };
                window_loop.focused_mode = held;
                window_loop.unfocused_mode = held;
            }
            None => {
                if let Some(before) = frames.before.take() {
                    *window_loop = before;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_that_keeps_up_is_never_waited_for() {
        for waiting in 0..=MAY_WAIT {
            assert_eq!(pause(waiting), None, "{waiting} waiting");
        }
    }

    /// What keeps the page's memory bounded: each further frame is put off
    /// for longer, up to the longest, whatever the count.
    #[test]
    fn the_further_behind_the_card_the_later_the_next_frame() {
        let ms = |waiting| pause(waiting).expect("put off").as_millis();
        assert_eq!(ms(MAY_WAIT + 1), 50);
        assert_eq!(ms(MAY_WAIT + 2), 100);
        assert_eq!(ms(MAY_WAIT + 5), 800);
        assert_eq!(ms(MAY_WAIT + 6), 1000);
        assert_eq!(ms(u32::MAX), 1000);
    }
}
