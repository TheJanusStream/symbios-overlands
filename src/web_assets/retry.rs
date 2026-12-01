//! When a shipped file is asked for again, and how long to wait first (#1958).
//!
//! A server or network failure says nothing about the file, so the file is
//! asked for again: a `5xx` (the Pages CDN's `503` above all), `408`, `429`,
//! and a fetch that failed before any answer ([`AssetReaderError::Io`]).
//! Anything else is an answer about the file and stands.
//!
//! The waits double from [`FIRST_RETRY_DELAY`] to at most
//! [`MAX_RETRY_DELAY`], [`MAX_ATTEMPTS`] attempts in all - about eight seconds
//! of waiting - and then the last failure goes to Bevy, which reports it as it
//! always did.

use std::future::Future;
use std::path::Path;
use std::time::Duration;

use bevy::asset::io::AssetReaderError;

/// Attempts at one file, the first included.
pub(super) const MAX_ATTEMPTS: u32 = 6;

/// The wait before the second attempt. Each later wait doubles it.
pub(super) const FIRST_RETRY_DELAY: Duration = Duration::from_millis(250);

/// The longest wait between two attempts.
pub(super) const MAX_RETRY_DELAY: Duration = Duration::from_secs(4);

/// Is this failure about the server or the network rather than the file?
pub(super) fn is_transient(error: &AssetReaderError) -> bool {
    match error {
        AssetReaderError::HttpError(status) => is_transient_status(*status),
        AssetReaderError::Io(_) => true,
        AssetReaderError::NotFound(_) => false,
    }
}

/// `5xx`, `408 Request Timeout` and `429 Too Many Requests`.
fn is_transient_status(status: u16) -> bool {
    matches!(status, 408 | 429) || (500..=599).contains(&status)
}

/// The wait after `failed` failed attempts, or `None` once the budget is
/// spent.
pub(super) fn backoff(failed: u32) -> Option<Duration> {
    if failed == 0 || failed >= MAX_ATTEMPTS {
        return None;
    }
    let doubling = 2u32.saturating_pow(failed - 1);
    Some(
        FIRST_RETRY_DELAY
            .saturating_mul(doubling)
            .min(MAX_RETRY_DELAY),
    )
}

/// Run `attempt` until it succeeds, fails with an answer about the file, or
/// the budget is spent, waiting through `sleep` between attempts. `path`
/// names the file in the log.
pub(crate) async fn retrying<T, Attempt, Fetch, Sleep, Wait>(
    path: &Path,
    mut attempt: Attempt,
    mut sleep: Sleep,
) -> Result<T, AssetReaderError>
where
    Attempt: FnMut() -> Fetch,
    Fetch: Future<Output = Result<T, AssetReaderError>>,
    Sleep: FnMut(Duration) -> Wait,
    Wait: Future<Output = ()>,
{
    let mut failed = 0;
    loop {
        let error = match attempt().await {
            Err(error) if is_transient(&error) => error,
            outcome => return outcome,
        };
        failed += 1;
        let Some(delay) = backoff(failed) else {
            // Said here because the WESL loader drops a dependency it cannot
            // read without a word, and a lost shared module leaves the world
            // undrawn with nothing else in the console to say why.
            bevy::log::error!(
                "asset {}: {error}, {failed} attempts in a row; giving up on it",
                path.display(),
            );
            return Err(error);
        };
        bevy::log::warn!(
            "asset {}: {error}; asking again in {} ms (attempt {} of {MAX_ATTEMPTS})",
            path.display(),
            delay.as_millis(),
            failed + 1,
        );
        sleep(delay).await;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::sync::Arc;

    use futures_lite::future::block_on;

    use super::*;

    type Outcome = Result<u32, AssetReaderError>;

    /// Drive [`retrying`] through a scripted server. Returns what it gave
    /// back, how many attempts it made, and every wait it asked for.
    fn run(script: Vec<Outcome>) -> (Outcome, u32, Vec<Duration>) {
        let script = RefCell::new(VecDeque::from(script));
        let attempts = Cell::new(0);
        let waits = RefCell::new(Vec::new());
        // A made-up path: `tests/shader_compose.rs` takes every shader path
        // written in src/ for one the game loads.
        let outcome = block_on(retrying(
            Path::new("pieces/common.wesl"),
            || {
                attempts.set(attempts.get() + 1);
                let next = script.borrow_mut().pop_front();
                std::future::ready(next.expect("asked once more than the script answers"))
            },
            |delay| {
                waits.borrow_mut().push(delay);
                std::future::ready(())
            },
        ));
        (outcome, attempts.get(), waits.into_inner())
    }

    fn ms(values: &[u64]) -> Vec<Duration> {
        values.iter().copied().map(Duration::from_millis).collect()
    }

    fn unavailable() -> Outcome {
        Err(AssetReaderError::HttpError(503))
    }

    #[test]
    fn a_server_or_network_failure_is_transient_and_an_answer_is_not() {
        for status in [500, 502, 503, 504, 408, 429] {
            assert!(
                is_transient(&AssetReaderError::HttpError(status)),
                "{status}"
            );
        }
        for status in [400, 401, 410, 418] {
            assert!(
                !is_transient(&AssetReaderError::HttpError(status)),
                "{status}"
            );
        }
        let io = std::io::Error::other("fetch rejected");
        assert!(is_transient(&AssetReaderError::Io(Arc::new(io))));
        assert!(!is_transient(&AssetReaderError::NotFound("x.wesl".into())));
    }

    #[test]
    fn the_waits_double_to_their_cap_and_the_budget_ends() {
        let waits: Vec<Duration> = (1..=MAX_ATTEMPTS).filter_map(backoff).collect();
        assert_eq!(waits, ms(&[250, 500, 1000, 2000, 4000]));
        assert_eq!(backoff(0), None);
        assert_eq!(backoff(MAX_ATTEMPTS), None);
    }

    /// The live site's shape: a 503 or two, then the file.
    #[test]
    fn a_503_that_clears_is_ridden_out() {
        let (outcome, attempts, waits) = run(vec![unavailable(), unavailable(), Ok(7)]);
        assert_eq!(outcome, Ok(7));
        assert_eq!(attempts, 3);
        assert_eq!(waits, ms(&[250, 500]));
    }

    #[test]
    fn a_file_the_server_keeps_failing_fails_after_the_budget() {
        let script = (0..MAX_ATTEMPTS).map(|_| unavailable()).collect();
        let (outcome, attempts, waits) = run(script);
        assert_eq!(outcome, unavailable());
        assert_eq!(attempts, MAX_ATTEMPTS);
        assert_eq!(waits, ms(&[250, 500, 1000, 2000, 4000]));
    }

    #[test]
    fn a_missing_file_is_answered_at_once() {
        let missing = Err(AssetReaderError::NotFound("pieces/missing.wesl".into()));
        let (outcome, attempts, waits) = run(vec![missing.clone()]);
        assert_eq!(outcome, missing);
        assert_eq!(attempts, 1);
        assert!(waits.is_empty());
    }

    #[test]
    fn a_fetch_that_failed_before_any_answer_is_asked_again() {
        let io = std::io::Error::other("fetch rejected");
        let (outcome, attempts, waits) = run(vec![Err(AssetReaderError::Io(Arc::new(io))), Ok(1)]);
        assert_eq!(outcome, Ok(1));
        assert_eq!(attempts, 2);
        assert_eq!(waits, ms(&[250]));
    }
}
