//! Wasm Web Worker backend for [`crate::offload`].
//!
//! Runs each [`GenJob`] on a [`gen_worker`] one-shot worker (spawned via
//! `gloo-worker`), off the main thread. The worker JS (`gen-worker.js`,
//! emitted by `wasm-bindgen --target web` from the `gen-worker` crate) must be
//! deployed beside the app's JS - see `deploy.yml`.
//!
//! Workers are **pooled and bounded**, not spawned per job (#802/#807): a
//! fresh `Worker` costs worker-thread creation + `gen-worker.js` module
//! fetch/eval + wasm instantiation, which the audio diagnostics measured at
//! 130 ms–1.0 s per voice bake - dwarfing the ~ms of actual synth compute. A
//! finished bridge goes back to a small idle pool and the next job reuses it,
//! so steady-state jobs pay only the round-trip + compute.
//!
//! Concurrency is capped at [`MAX_WORKERS`]: once that many workers exist,
//! further jobs wait for a bridge instead of spawning more (a re-rolled
//! avatar dispatches dozens of texture bakes at once - unbounded spawn-on-
//! demand would flood the browser with worker instantiations, reintroducing
//! the very cost the pool removes). Idle bridges beyond [`MAX_IDLE_WORKERS`]
//! are dropped - the bridge `Drop` sends `Destroy`, terminating that worker
//! exactly as the old spawn-per-job path did.
//!
//! Waiting is **two-lane**, not one FIFO: audio bakes and heightmaps are
//! latency-sensitive (a region re-seed's ambient bed was measured waiting
//! 5 s behind a 50-job surface-texture flood - silent world), while texture
//! bakes are a bulk stream whose only cost is pop-in. [`release`] hands a
//! freed bridge to the urgent lane first, so an audio bake waits at most one
//! in-flight job even mid-flood.

use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;

use gen_jobs::{GenJob, GenResult};

use super::bundle_version;
use gloo_worker::Spawnable;
use gloo_worker::oneshot::OneshotBridge;

/// Ceiling on concurrently-live workers (running + idle). Sized so the boot
/// burst (heightmap + four splat layers) mostly runs in parallel while a
/// texture-bake flood from an avatar re-roll queues instead of instantiating
/// a worker per material.
const MAX_WORKERS: usize = 4;

/// Idle workers kept warm for the next job; the rest are dropped on release.
/// Each idle worker retains its wasm instance (a few MB at the peak job it
/// ran), so the cap keeps the residual footprint bounded while voice bakes
/// and one-off textures always find a warm worker.
const MAX_IDLE_WORKERS: usize = 3;

type Bridge = OneshotBridge<gen_worker::GenWorker>;

/// Pool bookkeeping. Main-thread only (wasm is single-threaded and `offload` +
/// its `spawn_local` continuations all run there); borrows are scoped strictly
/// around pool ops, never held across an await.
struct Pool {
    /// Warm bridges awaiting a job.
    idle: Vec<Bridge>,
    /// Live workers: running + idle. Spawning is allowed while `live <
    /// MAX_WORKERS`; a released bridge that is dropped (pool full) decrements.
    live: usize,
    /// Latency-sensitive jobs (audio bakes, heightmaps) waiting for a bridge -
    /// served FIFO, ahead of every bulk waiter.
    urgent_waiters: VecDeque<futures_channel::oneshot::Sender<Bridge>>,
    /// Bulk jobs (texture bakes) waiting for a bridge - served FIFO once the
    /// urgent lane is empty.
    bulk_waiters: VecDeque<futures_channel::oneshot::Sender<Bridge>>,
}

thread_local! {
    static POOL: RefCell<Pool> = const {
        RefCell::new(Pool {
            idle: Vec::new(),
            live: 0,
            urgent_waiters: VecDeque::new(),
            bulk_waiters: VecDeque::new(),
        })
    };
}

/// Latency-sensitive job kinds jump the bulk queue: an ambient / voice bake
/// is the difference between a silent and a sounding world, and a heightmap
/// gates terrain (and everything seated on it) after a region re-seed.
/// Texture bakes only delay their own pop-in. So does the laying of a land's
/// shapes (#2119): it is the second half of that ground, and what a new world
/// that somebody looks at waits for.
///
/// An avatar build joins them (#1061), and it is the most visible of the
/// four: until it lands the wearer is a bare chassis - a person shaped like
/// nothing, walking around a room. A texture that arrives late is a surface
/// that sharpens; a body that arrives late is somebody missing. It is also
/// the heaviest job in the roster, which is the argument *against* the
/// urgent lane, and the reason the lane exists is exactly that trade: one
/// in-flight job of waiting, rather than a whole re-roll's texture flood.
fn is_urgent(job: &GenJob) -> bool {
    matches!(
        job,
        GenJob::AudioBake(_)
            | GenJob::Voice(_)
            | GenJob::Heightmap(_)
            | GenJob::ShapeLand { .. }
            | GenJob::ShapeCoast { .. }
            | GenJob::AvatarBuild { .. }
    )
}

/// Spawn a fresh gen-worker.
///
/// **There is no error path here, and it cannot be given one from this crate**
/// (#1143). A 404 or CSP refusal on `./gen-worker.js` surfaces as an `error`
/// event on the underlying `web_sys::Worker`, which `gloo-worker` 0.6 keeps
/// private: `WorkerBridge` holds it as `native_worker` and exposes only `send`
/// and `fork`, and the `#[oneshot]` wrapper adds another layer over that.
/// Attaching a listener would mean spawning the worker by hand via `web_sys`
/// and re-implementing the bridge, which is out of proportion to the signal.
///
/// The symptom is covered instead: a worker that never answers leaves its job
/// in the offload census, and
/// [`sample_offload_census`](crate::diagnostics::offload_watch::sample_offload_census)
/// emits `OffloadTaskTimeout` for it. The `WorkerSpawnFailed` variant remains
/// unemitted - its delete-or-keep decision belongs to the dead-variant sweep.
///
/// The worker starts from the app's own module ([`versioned_loader`]), which
/// imports `gen-worker.js` and hands it `gen-worker_bg.wasm`, both carrying
/// this build's sha (#1918); `with_loader(true)` tells gloo-worker the URL is
/// that module. Should the module not be made, gloo's own starter takes the
/// bare names, as every worker did before. Messages use
/// [`gen_worker::MsgpackCodec`] (not gloo's default Bincode, which can't decode
/// the audio cores' internally-tagged enums).
fn spawn_worker() -> Bridge {
    let spawner = gen_worker::GenWorker::spawner().encoding::<gen_worker::MsgpackCodec>();
    match versioned_loader() {
        Some(loader) => spawner.with_loader(true).spawn(&loader),
        None => spawner.spawn(bundle_version::WORKER_GLUE),
    }
}

thread_local! {
    /// The `blob:` URL of the module every gen-worker starts from: made on
    /// the first spawn and kept for the page's life, `None` if it could not
    /// be made.
    static LOADER: OnceCell<Option<String>> = const { OnceCell::new() };
}

/// The module a gen-worker starts from, as a `blob:` URL
/// ([`bundle_version::loader_source`] has why the app writes it). Made once:
/// one URL serves every spawn, as the glue and wasm it names are the same.
fn versioned_loader() -> Option<String> {
    LOADER.with(|loader| {
        loader
            .get_or_init(|| {
                let made = make_loader();
                if made.is_none() {
                    bevy::log::warn!(
                        "could not make the gen-worker's versioned starter; \
                         workers start from the bare file names (#1918)"
                    );
                }
                made
            })
            .clone()
    })
}

fn make_loader() -> Option<String> {
    let page = web_sys::window()?.location().href().ok()?;
    let (glue, wasm) = bundle_version::worker_files(crate::build_info::git_sha());
    let glue = web_sys::Url::new_with_base(&glue, &page).ok()?.href();
    let wasm = web_sys::Url::new_with_base(&wasm, &page).ok()?.href();
    let source = bundle_version::loader_source(&glue, &wasm);
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(&source));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("text/javascript");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

/// Take a warm worker, spawn one (under the cap), or wait in the lane for a
/// release.
async fn acquire(urgent: bool) -> Bridge {
    let (bridge, rx) = POOL.with(|pool| {
        let mut pool = pool.borrow_mut();
        if let Some(bridge) = pool.idle.pop() {
            return (Some(bridge), None);
        }
        if pool.live < MAX_WORKERS {
            pool.live += 1;
            return (Some(spawn_worker()), None);
        }
        let (tx, rx) = futures_channel::oneshot::channel();
        if urgent {
            pool.urgent_waiters.push_back(tx);
        } else {
            pool.bulk_waiters.push_back(tx);
        }
        (None, Some(rx))
    });
    match (bridge, rx) {
        (Some(bridge), _) => bridge,
        // The sender lives in the pool until a release hands this waiter a
        // bridge; it is only dropped by that hand-off, so the await cannot
        // fail while the pool exists (thread-local, never torn down).
        (None, Some(rx)) => rx.await.expect("gen-worker pool dropped a waiter"),
        (None, None) => unreachable!("acquire yields a bridge or a waiter"),
    }
}

/// Hand a finished worker to the next waiter (urgent lane first), park it
/// warm, or drop it (terminating the worker) once the idle pool is full.
fn release(mut bridge: Bridge) {
    POOL.with(|pool| {
        let mut pool = pool.borrow_mut();
        // A waiter whose future was dropped (cancelled task) rejects the
        // hand-off; skip to the next, draining urgent before bulk.
        while let Some(tx) = pool
            .urgent_waiters
            .pop_front()
            .or_else(|| pool.bulk_waiters.pop_front())
        {
            match tx.send(bridge) {
                Ok(()) => return,
                Err(rejected) => bridge = rejected,
            }
        }
        if pool.idle.len() < MAX_IDLE_WORKERS {
            pool.idle.push(bridge);
        } else {
            // Dropped here - the last bridge's Drop destroys the worker.
            pool.live -= 1;
        }
    });
}

/// Take a worker that fell silent out of the pool, and let the next waiter go
/// on with a fresh one in its place.
fn give_up(bridge: Bridge) {
    // Its `Drop` asks the worker to end. One that never loaded, or whose
    // module panicked, holds nothing; one still computing reads the message
    // when it is done and ends then. `gloo-worker` keeps the native worker
    // private, so it cannot be ended from here at once.
    drop(bridge);
    let waited_for = POOL.with(|pool| {
        let mut pool = pool.borrow_mut();
        let waiting = !(pool.urgent_waiters.is_empty() && pool.bulk_waiters.is_empty());
        if !waiting {
            pool.live -= 1;
        }
        waiting
    });
    if waited_for {
        release(spawn_worker());
    }
}

/// Run one job on a pooled gen-worker and await its result, for as long as a
/// job of its kind is given ([`super::time_limit`]).
///
/// A bridge is exclusively owned while its job runs - a concurrent job takes a
/// different pooled bridge, spawns its own worker under the cap, or waits in
/// its lane. The time starts with the bridge, not in the lane: a job is not
/// held to account for the ones before it.
///
/// **A silent worker gives its place back** (#2069). A panic in a worker ends
/// the worker and not the page, and a `gen-worker.js` that did not load never
/// answers at all; either used to keep one of the [`MAX_WORKERS`] places for
/// good, so four such jobs ended every texture, body and sound of the visit.
pub async fn run_on_worker(job: GenJob) -> GenResult {
    let urgent = is_urgent(&job);
    let limit = super::time_limit(&job);
    let kind = super::census::label(&job);
    let mut bridge = acquire(urgent).await;
    let answer = futures_lite::future::or(async { Some(bridge.run(job).await) }, async {
        // By the second, so that a machine that slept over a job does not
        // wake to find its whole time gone.
        for _ in 0..limit.as_secs() {
            gloo_timers::future::TimeoutFuture::new(1_000).await;
        }
        None
    })
    .await;
    match answer {
        Some(result) => {
            release(bridge);
            result
        }
        None => {
            bevy::log::error!(
                "a {kind} job got no answer in {} s - its worker is given up",
                limit.as_secs()
            );
            give_up(bridge);
            GenResult::Unanswered
        }
    }
}
