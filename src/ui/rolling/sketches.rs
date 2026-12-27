//! The pictures and the words of what is rolled, made beside the frames.
//!
//! Each frame a window says what it shows, the most wanted first
//! ([`Sketches::tend`]): what is not made yet is begun, a few at a time, and
//! what is done comes in. While a slider is dragged the same tile wants
//! another sketch in every frame; the one under way is let finish and shown,
//! and the newest is begun after it, so the tile follows the hand as fast as
//! the machine draws and ends on where the hand stopped.
//!
//! What has been out of sight the longest is let go of past [`KEEP_BYTES`],
//! and is made again when somebody goes back to it.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

use bevy::tasks::{AsyncComputeTaskPool, BoxedFuture, Task};
use bevy_egui::egui;

/// The most the pictures kept take on the graphics card (bytes).
const KEEP_BYTES: usize = 48 << 20;

/// How many frames a new picture takes to the graphics card. Drawn sooner it is
/// an empty tile, and a tile that follows a slider would flicker.
const ON_ITS_WAY: u64 = 2;

/// The place of a sketch that stands in none: nothing takes its place when
/// it is let go of.
pub(crate) const NOWHERE: usize = usize::MAX;

/// What a job makes: what there is to say, and the pictures it was asked for.
pub(crate) type Sketched<T> = (T, Vec<egui::ColorImage>);

/// What names a sketch: the same text, the same sketch.
pub(crate) type Key = Arc<str>;

/// A sketch that is there.
pub(crate) struct Shown<T> {
    pub said: T,
    pub pictures: Vec<egui::TextureHandle>,
    bytes: usize,
    seen: u64,
    /// The frame it can be drawn from.
    from: u64,
}

/// A sketch a window wants.
pub(crate) struct Wanted<J> {
    pub key: Key,
    /// Where it is shown. What was last made for a place stands there until
    /// its own is done, if the place was not cleared.
    pub place: usize,
    pub job: J,
}

/// A job that ends early once nobody waits for it: a task let go of still
/// runs in the browser.
struct Stoppable<T> {
    work: BoxedFuture<'static, T>,
    stopped: Arc<AtomicBool>,
}

impl<T> Future for Stoppable<T> {
    type Output = Option<T>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<T>> {
        if self.stopped.load(Ordering::Relaxed) {
            return Poll::Ready(None);
        }
        self.work.as_mut().poll(context).map(Some)
    }
}

struct Running<T> {
    key: Key,
    place: usize,
    task: Task<Option<Sketched<T>>>,
    stopped: Arc<AtomicBool>,
}

impl<T> Drop for Running<T> {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
    }
}

pub(crate) struct Sketches<T> {
    done: HashMap<Key, Shown<T>>,
    running: Vec<Running<T>>,
    /// The sketch each place showed last.
    last: HashMap<usize, Key>,
    /// What is on its way to the graphics card, and to its place.
    coming: Vec<(usize, Key)>,
    frame: u64,
}

impl<T> Default for Sketches<T> {
    fn default() -> Self {
        Self {
            done: HashMap::new(),
            running: Vec::new(),
            last: HashMap::new(),
            coming: Vec::new(),
            frame: 0,
        }
    }
}

/// How many are made at once: in the browser it is one thread that draws the
/// frames as well.
fn lanes() -> usize {
    if cfg!(target_arch = "wasm32") {
        1
    } else {
        AsyncComputeTaskPool::get().thread_num().clamp(1, 4)
    }
}

impl<T: Send + 'static> Sketches<T> {
    /// Other things are shown in the places from `places` on: nothing of what
    /// they had is to stand there, and nothing is made for them any more.
    pub fn clear(&mut self, places: std::ops::Range<usize>) {
        self.last.retain(|place, _| !places.contains(place));
        self.coming.retain(|(place, _)| !places.contains(place));
        self.running.retain(|one| !places.contains(&one.place));
    }

    /// Bring in what is done and begin what is `wanted`, the first first.
    /// Whether anything is still to come.
    pub fn tend<J>(
        &mut self,
        ctx: &egui::Context,
        wanted: &[Wanted<J>],
        begin: impl Fn(&J) -> BoxedFuture<'static, Sketched<T>>,
    ) -> bool {
        self.frame += 1;
        let (frame, done, last) = (self.frame, &self.done, &mut self.last);
        self.coming.retain(|(place, key)| {
            let Some(shown) = done.get(key) else {
                return false;
            };
            if shown.from <= frame && *place != NOWHERE {
                last.insert(*place, key.clone());
            }
            shown.from > frame
        });
        let mut at = 0;
        while at < self.running.len() {
            let task = &mut self.running[at].task;
            let done = futures_lite::future::block_on(futures_lite::future::poll_once(task));
            let Some(sketched) = done else {
                at += 1;
                continue;
            };
            let one = self.running.remove(at);
            if let Some((said, images)) = sketched {
                let bytes = images.iter().map(|image| image.pixels.len() * 4).sum();
                let load =
                    |image| ctx.load_texture(one.key.as_ref(), image, egui::TextureOptions::LINEAR);
                let shown = Shown {
                    said,
                    pictures: images.into_iter().map(load).collect(),
                    bytes,
                    seen: self.frame,
                    from: self.frame + ON_ITS_WAY,
                };
                self.done.insert(one.key.clone(), shown);
                self.coming.push((one.place, one.key.clone()));
            }
        }
        for want in wanted {
            if let Some(shown) = self.done.get_mut(&want.key) {
                shown.seen = self.frame;
                let there = shown.from <= self.frame && want.place != NOWHERE;
                if there && self.last.get(&want.place) != Some(&want.key) {
                    self.last.insert(want.place, want.key.clone());
                }
                continue;
            }
            // One at a time for each place: what is under way is let finish.
            let busy = |one: &Running<T>| one.place == want.place || one.key == want.key;
            if self.running.len() >= lanes() || self.running.iter().any(busy) {
                continue;
            }
            let stopped = Arc::new(AtomicBool::new(false));
            let job = Stoppable {
                work: begin(&want.job),
                stopped: stopped.clone(),
            };
            self.running.push(Running {
                key: want.key.clone(),
                place: want.place,
                task: AsyncComputeTaskPool::get().spawn(job),
                stopped,
            });
        }
        self.let_go();
        !self.coming.is_empty() || !self.running.is_empty()
    }

    /// Drop what was out of sight the longest while there is too much.
    fn let_go(&mut self) {
        let mut bytes: usize = self.done.values().map(|shown| shown.bytes).sum();
        while bytes > KEEP_BYTES {
            let still = |key: &Key| {
                let mut coming = self.coming.iter().map(|(_, key)| key);
                self.last.values().any(|last| last == key) || coming.any(|one| one == key)
            };
            let oldest = self
                .done
                .iter()
                .filter(|(key, shown)| shown.seen < self.frame && !still(key))
                .min_by_key(|(_, shown)| shown.seen)
                .map(|(key, _)| key.clone());
            let Some(oldest) = oldest else { return };
            bytes -= self.done.remove(&oldest).map_or(0, |shown| shown.bytes);
        }
    }

    /// The sketch by `key`, if it is made.
    pub fn get(&self, key: &str) -> Option<&Shown<T>> {
        self.done.get(key).filter(|shown| shown.from <= self.frame)
    }

    /// What to show at `place`, where `key` belongs: that, or what was there
    /// before it, and then `true` beside it.
    pub fn at(&self, place: usize, key: &str) -> Option<(&Shown<T>, bool)> {
        if let Some(shown) = self.get(key) {
            return Some((shown, false));
        }
        let last = self.last.get(&place)?;
        self.done.get(last).map(|shown| (shown, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LARGE: u32 = 1000;

    fn job(n: &u32) -> BoxedFuture<'static, Sketched<u32>> {
        let n = *n;
        Box::pin(async move {
            // The large ones weigh six megabytes each.
            let size = if n < LARGE {
                [n as usize, 1]
            } else {
                [1500, 1000]
            };
            (n, vec![egui::ColorImage::filled(size, egui::Color32::RED)])
        })
    }

    fn want(place: usize, n: u32) -> Wanted<u32> {
        Wanted {
            key: n.to_string().into(),
            place,
            job: n,
        }
    }

    fn until_done(sketches: &mut Sketches<u32>, ctx: &egui::Context, wanted: &[Wanted<u32>]) {
        for _ in 0..5_000 {
            if !sketches.tend(ctx, wanted, job) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the sketches never came");
    }

    #[test]
    fn what_is_wanted_comes_and_a_place_keeps_its_last_till_then() {
        AsyncComputeTaskPool::get_or_init(Default::default);
        let ctx = egui::Context::default();
        let mut sketches = Sketches::default();
        assert!(sketches.at(0, "3").is_none());
        until_done(&mut sketches, &ctx, &[want(0, 3), want(1, 4)]);
        assert_eq!(
            sketches.at(1, "4").map(|(s, old)| (s.said, old)),
            Some((4, false))
        );
        // Another belongs there: the one before stands in for it.
        assert_eq!(
            sketches.at(1, "5").map(|(s, old)| (s.said, old)),
            Some((4, true))
        );
        sketches.clear(0..2);
        assert!(sketches.at(1, "5").is_none());
        assert!(
            sketches.at(1, "4").is_some(),
            "made, so it is there at once"
        );
    }

    /// However much was looked at, what is kept has its limit, and what is on
    /// the screen stays.
    #[test]
    fn what_is_long_out_of_sight_is_let_go() {
        AsyncComputeTaskPool::get_or_init(Default::default);
        let ctx = egui::Context::default();
        let mut sketches = Sketches::default();
        let large = |place, n: u32| want(place, LARGE + n);
        for n in 0..12 {
            until_done(&mut sketches, &ctx, &[large(0, n), large(1, 100)]);
        }
        assert!(sketches.done.len() <= 9, "{}", sketches.done.len());
        assert!(sketches.get("1011").is_some());
        assert!(sketches.get("1100").is_some());
        assert!(sketches.get("1000").is_none());
    }
}
