//! A sign-in the page lost in the middle of its code exchange, and the words
//! the next load's form gives it (#1719).
//!
//! On the web the exchange starts on the callback page's first frame, after
//! the page has scrubbed `?code=` from the address and taken the pending
//! login out of `sessionStorage` - both so that a reload cannot replay the
//! single-use code. When the page dies before the exchange answers, the
//! code and the pending login die with it. The way that happens most is
//! Firefox WebGPU's startup out-of-memory (#1682): the card asks for a
//! reload, or a new tab after a lost device (#1720), and the next load
//! found nothing in progress and showed a bare sign-in form, with no word of
//! why the visitor had to sign in again.
//!
//! So the exchange leaves a mark in this tab's `sessionStorage` while it
//! runs ([`INTERRUPTED_SIGN_IN_KEY`]), and a graphics failure answered while
//! it stands says so on it. The mark goes as soon as nothing would be lost:
//! when the session is saved (the exchange saves it before its last round
//! trip; the same tab resumes it on the next load, a tab copied from it is
//! offered it), or when the exchange ends - refused or cancelled. A load that
//! finds the mark clears it and tells the visitor: a mark still standing
//! means the session was never saved, so whatever that load resumes or
//! offers is an older one. A sign-in that succeeds afterwards takes the
//! words off the form (`ui::login::complete::install_completed_session`).
//! The page's own lost-device card writes the graphics word too, for a
//! device lost while the tab draws no more frames (index.html,
//! `noteSignInGraphicsFailure`); the test below holds the two to the same
//! key and words.
//!
//! Target-neutral over [`KeyValue`], as [`super::session_store`] is, so the
//! tests reach it: the browser adapter is a line each in `oauth::wasm`.

use super::{INTERRUPTED_SIGN_IN_KEY, KeyValue};

/// The mark while a code exchange is under way.
pub const SIGN_IN_EXCHANGING: &str = "exchanging";

/// The mark once the graphics failed while the exchange was under way.
pub const SIGN_IN_GRAPHICS_FAILED: &str = "graphics";

/// The form's words for a sign-in the graphics cut short.
pub const GRAPHICS_FAILED_NOTICE: &str =
    "Your sign-in was interrupted when the browser's graphics failed - please sign in again.";

/// The form's words for a sign-in cut short any other way: a crash, or a
/// reload before the exchange answered.
pub const INTERRUPTED_NOTICE: &str =
    "Your sign-in was interrupted before it finished - please sign in again.";

/// A code exchange has started in this tab.
pub fn sign_in_exchange_started(tab: &dyn KeyValue) {
    tab.set(INTERRUPTED_SIGN_IN_KEY, SIGN_IN_EXCHANGING);
}

/// Nothing would be lost any more - the session is saved, or the exchange
/// was refused or cancelled - so there is nothing left to explain.
pub fn sign_in_exchange_ended(tab: &dyn KeyValue) {
    tab.remove(INTERRUPTED_SIGN_IN_KEY);
}

/// The graphics failed. Only an exchange under way is marked: a failure
/// with no sign-in in progress has nothing to explain on the form.
pub fn sign_in_graphics_failed(tab: &dyn KeyValue) {
    if tab.get(INTERRUPTED_SIGN_IN_KEY).as_deref() == Some(SIGN_IN_EXCHANGING) {
        tab.set(INTERRUPTED_SIGN_IN_KEY, SIGN_IN_GRAPHICS_FAILED);
    }
}

/// What the form should say about a sign-in the last load in this tab lost,
/// if anything. Read once: the mark is cleared whatever it held.
pub fn take_interrupted_sign_in(tab: &dyn KeyValue) -> Option<&'static str> {
    let mark = tab.get(INTERRUPTED_SIGN_IN_KEY)?;
    tab.remove(INTERRUPTED_SIGN_IN_KEY);
    match mark.as_str() {
        SIGN_IN_GRAPHICS_FAILED => Some(GRAPHICS_FAILED_NOTICE),
        SIGN_IN_EXCHANGING => Some(INTERRUPTED_NOTICE),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use super::*;

    /// One tab's `sessionStorage`.
    #[derive(Default)]
    struct Tab(RefCell<HashMap<String, String>>);

    impl KeyValue for Tab {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }
        fn set(&self, key: &str, value: &str) {
            self.0
                .borrow_mut()
                .insert(key.to_string(), value.to_string());
        }
        fn remove(&self, key: &str) {
            self.0.borrow_mut().remove(key);
        }
    }

    #[test]
    fn a_finished_exchange_leaves_nothing_to_say() {
        let tab = Tab::default();
        sign_in_exchange_started(&tab);
        sign_in_exchange_ended(&tab);
        assert_eq!(take_interrupted_sign_in(&tab), None);
    }

    #[test]
    fn a_page_lost_mid_exchange_is_explained_once() {
        let tab = Tab::default();
        sign_in_exchange_started(&tab);
        assert_eq!(take_interrupted_sign_in(&tab), Some(INTERRUPTED_NOTICE));
        assert_eq!(take_interrupted_sign_in(&tab), None, "said twice");
    }

    #[test]
    fn graphics_failing_mid_exchange_says_so() {
        let tab = Tab::default();
        sign_in_exchange_started(&tab);
        sign_in_graphics_failed(&tab);
        assert_eq!(take_interrupted_sign_in(&tab), Some(GRAPHICS_FAILED_NOTICE));
    }

    #[test]
    fn graphics_failing_with_no_exchange_under_way_says_nothing() {
        let idle = Tab::default();
        sign_in_graphics_failed(&idle);
        assert_eq!(take_interrupted_sign_in(&idle), None);

        let signed_in = Tab::default();
        sign_in_exchange_started(&signed_in);
        sign_in_exchange_ended(&signed_in);
        sign_in_graphics_failed(&signed_in);
        assert_eq!(take_interrupted_sign_in(&signed_in), None);
    }

    #[test]
    fn a_mark_this_build_does_not_know_is_cleared_without_a_word() {
        let tab = Tab::default();
        tab.set(INTERRUPTED_SIGN_IN_KEY, "something-newer");
        assert_eq!(take_interrupted_sign_in(&tab), None);
        assert_eq!(tab.get(INTERRUPTED_SIGN_IN_KEY), None);
    }

    /// The page marks a device lost while the tab draws no more frames
    /// (#1720), where none of this crate's code runs: it must write the key
    /// this module reads, over the mark this module writes, with the word
    /// this module knows.
    #[test]
    fn the_page_marks_a_lost_device_the_way_the_form_reads_it() {
        let page = include_str!("../../index.html");
        for needle in [
            format!("const INTERRUPTED_SIGN_IN_KEY = '{INTERRUPTED_SIGN_IN_KEY}';"),
            format!("=== '{SIGN_IN_EXCHANGING}'"),
            format!("setItem(INTERRUPTED_SIGN_IN_KEY, '{SIGN_IN_GRAPHICS_FAILED}')"),
            "noteSignInGraphicsFailure();".to_string(),
        ] {
            assert!(page.contains(&needle), "index.html lacks `{needle}`");
        }
    }
}
