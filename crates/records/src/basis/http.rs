//! The HTTP client every request is made with, how long one may take, and what bounds the rest.

use std::time::Duration;
/// Maximum time to wait for a TCP + TLS handshake. A tarpit peer that
/// accepts the connection but never negotiates would otherwise hold
/// the spawned task open forever, and on an `IoTaskPool` with a
/// small thread budget a handful of such tasks can starve every
/// subsequent HTTP request (avatar fetches, social resonance queries,
/// room record reloads).
#[cfg(not(target_arch = "wasm32"))]
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Whole-request wall-clock limit, including connection, TLS,
/// request body, and response body. Any request that exceeds this
/// returns an error the caller can log and recover from.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Attempt to build a reqwest `Client` with connect + total-request
/// timeouts and the project's User-Agent. Falls back to the default
/// client on builder failure - reqwest's default has no timeouts, so
/// this is a conservative hardening rather than a correctness gate.
pub fn default_client() -> reqwest::Client {
    let builder = reqwest::Client::builder().user_agent(crate::basis::http::USER_AGENT);
    // Neither `timeout` nor `connect_timeout` are available on the WASM
    // reqwest client: it routes through the browser's fetch API, which
    // exposes no timeout controls on the builder. Per-request timeouts
    // are enforced by `run_or`, which every fetch site goes through.
    //
    // The redirect policy is native-only for the same reason: on wasm
    // the browser follows redirects itself and exposes no hook. That is
    // the target where a beacon is least useful anyway (CORS blocks the
    // read, and mixed content blocks plain http outright); the native
    // client is the one that will happily follow a stranger's record
    // onto a corporate intranet.
    #[cfg(not(target_arch = "wasm32"))]
    let builder = builder
        .timeout(REQUEST_TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .redirect(redirect_policy())
        // Name the TLS backend rather than letting feature unification
        // pick it (#1154). The manifest asks for reqwest with
        // `default-features = false, features = ["rustls-tls"]`, but
        // proto-blue-common/oauth/xrpc depend on reqwest WITH defaults,
        // which unifies `default-tls` back into the graph - and
        // reqwest's `TlsBackend::default()` prefers native-tls whenever
        // `default-tls` is present. So every native PDS and OAuth
        // request went through OpenSSL while rustls sat linked and
        // unused, and the manifest's stated posture was false on the
        // one target where TLS features do anything (wasm ignores them
        // entirely, which is why this went unseen).
        //
        // This makes the runtime choice explicit. It does not remove
        // OpenSSL from the binary - that needs proto-blue to declare
        // `default-features = false` upstream. `cargo tree -i openssl`
        // is in the doc-verification checklist so its return is noticed.
        .use_rustls_tls();
    // Not `unwrap_or_default()`: that silently substituted
    // `Client::new()` - no timeout, no redirect policy, and default-tls
    // - for the client this function is entirely about configuring.
    // A builder failure here is a broken build, not a runtime
    // condition to paper over, and every caller of this is on a path
    // where a silently unconfigured client is worse than a loud stop.
    builder
        .build()
        .expect("HTTP client builder rejected its own configuration")
}

/// Follow at most three redirects, and never onto a scheme or host the
/// reference itself would have been refused for (#1127).
///
/// The default ten-hop policy made the URL checks in
/// `pds::sanitize` advisory: a record could name a compliant
/// `https://` address whose only job is to answer `302` with
/// `http://192.168.0.1/`, and the client would follow it. Checking the
/// origin and re-checking every hop is what makes the up-front check
/// mean something.
#[cfg(not(target_arch = "wasm32"))]
fn redirect_policy() -> reqwest::redirect::Policy {
    /// Enough for the CDN and PDS shapes in use (a canonical-host hop
    /// plus a signed-URL hop); far short of a chain used to launder a
    /// destination past a one-shot check.
    const MAX_HOPS: usize = 3;

    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_HOPS {
            return attempt.error("too many redirects");
        }
        if crate::pds::sanitize::is_fetchable_endpoint(attempt.url().as_str()) {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

/// Process-wide shared Tokio runtime, lazily constructed on first
/// use and reused for every native HTTP `block_on` call. Replaces
/// the per-request `Builder::new_current_thread().build()…block_on`
/// boilerplate that used to be duplicated across ~18 fetch sites -
/// each of which paid for a fresh `mio` reactor, an epoll fd,
/// and a timer wheel only to drop them at the end of the call.
///
/// `multi_thread` (not `current_thread`) so concurrent `block_on`s
/// from multiple `IoTaskPool` workers can drive their futures in
/// parallel; `current_thread` would serialise them through the one
/// driver thread.
#[cfg(not(target_arch = "wasm32"))]
static SHARED_RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> =
    std::sync::LazyLock::new(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("symbios-http")
            .build()
            .expect("failed to build shared Tokio runtime for HTTP block_on")
    });

/// Run `fut` to completion on the shared HTTP Tokio runtime,
/// blocking the calling thread until it resolves. Use from inside an
/// `IoTaskPool::spawn(async move { … })` task on native - the pool
/// worker thread has no Tokio reactor of its own, and reqwest's
/// async machinery needs one. On WASM the browser's fetch event
/// loop drives futures directly, so this helper is native-only;
/// call sites already cfg-gate the native/WASM split.
#[cfg(not(target_arch = "wasm32"))]
pub fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    SHARED_RUNTIME.block_on(fut)
}

/// Start `fut` on the shared HTTP runtime and return at once. The handle
/// resolves to its output and can be awaited from any executor - an
/// `IoTaskPool` task included - without holding that executor's thread,
/// which [`block_on`] does for the whole request. For fetches that run
/// several at a time (#1582): Bevy's I/O pool has as few as one thread,
/// and each one a request blocks is an asset fetch that cannot start.
/// Bounded, like every native request, by [`default_client`]'s timeout.
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn<F>(fut: F) -> tokio::task::JoinHandle<F::Output>
where
    F: std::future::Future + Send + 'static,
    F::Output: Send + 'static,
{
    SHARED_RUNTIME.spawn(fut)
}

/// Drive one HTTP future to completion inside an `IoTaskPool` task,
/// bounded on both targets, yielding `on_timeout` if it never settles.
///
/// **This helper exists to make the timeout unforgettable** (#1129).
/// Before it, twenty call sites each hand-wrote the same
/// `#[cfg(wasm32)] { fut.await } #[cfg(not)] { block_on(fut) }` fork,
/// and the doc on [`default_client`] assigned wasm timeout enforcement
/// to "the caller" - which two of twenty callers actually did. The
/// other eighteen awaited a bare browser fetch, and a browser fetch has
/// no idle-body timeout: a PDS that accepts a connection and then drips
/// nothing leaves the corresponding task pending forever, while the
/// native client self-heals at [`REQUEST_TIMEOUT`]. Since any DID you
/// share a room with points the client at that user's PDS, a tarpit
/// host could wedge avatar icons, terrain textures, inventory and the
/// login completion flow - on the deployed target, silently.
///
/// A `with_timeout` helper callers must *remember* to wrap around the
/// wasm arm would have the same failure mode as the doc comment did.
/// This one absorbs the whole fork, so a new fetch site cannot be
/// written without a bound.
///
/// `on_timeout` is eager rather than a closure because every caller's
/// timeout value is a cheap constant, and it is unused on native, where
/// reqwest's own builder timeout has already bounded the request.
/// How long a publish task may sit unresolved before a poll system
/// declares it dead and frees the editor (#1129).
///
/// Belt and braces behind [`run_or`]'s per-request bound: that races a
/// browser timer inside the task, this watches the wall clock from
/// outside it. Twice [`REQUEST_TIMEOUT`] so the inner bound always wins
/// a fair race - reaching this one means the task itself stopped
/// making progress, which no amount of waiting will fix, and an editor
/// stuck on `Publishing` cannot save, log out or travel.
pub const PUBLISH_TASK_DEADLINE: Duration = Duration::from_secs(REQUEST_TIMEOUT.as_secs() * 2);

/// The sentence a timed-out call reports, so the status line, the
/// toast and the log all name the same limit rather than each
/// inventing its own wording.
pub fn timed_out(what: &str) -> String {
    timed_out_after(what, REQUEST_TIMEOUT)
}

/// The same sentence for a different bound. The outer
/// [`PUBLISH_TASK_DEADLINE`] reports its own number through this
/// (#1206): it used to borrow [`timed_out`] and tell the owner their
/// save gave up "after 30s" a full minute after they pressed it.
pub fn timed_out_after(what: &str, after: Duration) -> String {
    format!("{what} timed out after {}s", after.as_secs())
}

pub async fn run_or<F: std::future::Future>(fut: F, on_timeout: F::Output) -> F::Output {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Native is bounded by `default_client`'s builder timeout, so
        // this arm can never produce `on_timeout`.
        drop(on_timeout);
        // A bounded call may run inside another (#1853): an inventory
        // save once ran under one bound over the whole as well as one
        // per request (#1845 removed the outer one), and a probe window
        // is driven on the shared runtime with its requests inside it
        // (`pds::inventory::world::join_window`). The outer call's
        // `block_on` has entered the shared runtime, so awaiting drives
        // this future there; a second `block_on` would panic ("Cannot
        // start a runtime from within a runtime") and take the client
        // down with the task.
        if tokio::runtime::Handle::try_current().is_ok() {
            fut.await
        } else {
            block_on(fut)
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        // Race the fetch against a browser timer; the loser is dropped,
        // which aborts the underlying fetch.
        let work = async { Some(fut.await) };
        let timer = async {
            gloo_timers::future::TimeoutFuture::new(REQUEST_TIMEOUT.as_millis() as u32).await;
            None
        };
        futures_lite::future::or(work, timer)
            .await
            .unwrap_or(on_timeout)
    }
}

/// User-Agent header sent to the ATProto API.
pub const USER_AGENT: &str = "SymbiosOverlands/1.0";

#[cfg(test)]
mod tests {
    //! #1154: the shared client must actually carry the configuration this
    //! module spends fifty lines describing.

    /// The regression this closes is not a wrong value but a silent one.
    /// `default_client` ended in `builder.build().unwrap_or_default()`, so
    /// any builder failure produced `Client::new()` instead - no request
    /// timeout, no redirect policy, and reqwest's default TLS backend,
    /// which is the OpenSSL path this function exists to steer away from.
    /// Every hardening choice above would have been discarded without a
    /// word. Building must therefore succeed, and it must succeed on the
    /// configuration as written.
    #[test]
    fn the_shared_client_builds_with_its_configuration_intact() {
        // Panics rather than degrading if the builder ever rejects the
        // combination of timeouts, redirect policy and rustls backend.
        let client = super::default_client();
        // A second build proves it is not a one-shot: every fetch site
        // calls this per task.
        let again = super::default_client();
        drop((client, again));
    }

    /// #1853: a bounded call inside another returns what it returns. On
    /// native `run_or` blocked on the shared runtime even when the outer
    /// call's `block_on` already had, and tokio panicked: "Cannot start a
    /// runtime from within a runtime". The inner call also sleeps on the
    /// runtime's timer, so the nested await is driven by the shared runtime.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_bounded_call_nested_in_another_returns_its_value() {
        use super::run_or;
        let inner = async {
            let seven = async {
                tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                7
            };
            run_or(seven, 0).await + 1
        };
        assert_eq!(futures_lite::future::block_on(run_or(inner, 0)), 8);
    }

    /// `use_rustls_tls` is feature-gated in reqwest, so this is really a
    /// compile-time assertion with a runtime shell: if someone resolves
    /// #1154 the other way - dropping `rustls-tls` from the manifest and
    /// accepting OpenSSL - this stops compiling rather than quietly
    /// changing which TLS stack the client speaks.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn rustls_is_compiled_in_and_selectable() {
        let built = reqwest::Client::builder().use_rustls_tls().build();
        assert!(
            built.is_ok(),
            "the rustls backend must remain available to `default_client`"
        );
    }
}
