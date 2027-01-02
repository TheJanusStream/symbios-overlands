//! What was bound while a test looked on: the parts, and the books they went
//! into. A book is all a world ever sees of its parts, so only here can a
//! test ask whether it still draws them.

use std::cell::RefCell;

use crate::pds::Generator;

thread_local! {
    static SEEN: RefCell<Option<Vec<Bound>>> = const { RefCell::new(None) };
}

/// The parts of one binding, and the books that draw them now.
pub struct Bound {
    pub parts: Vec<Generator>,
    pub books: Vec<Generator>,
}

/// What `build` makes, and everything that was bound for it in this thread.
pub fn watched<T>(build: impl FnOnce() -> T) -> (T, Vec<Bound>) {
    SEEN.set(Some(Vec::new()));
    let made = build();
    (made, SEEN.take().unwrap_or_default())
}

pub(super) fn bound(parts: &[Generator], books: &[Generator]) {
    SEEN.with_borrow_mut(|seen| {
        if let Some(seen) = seen {
            seen.push(Bound {
                parts: parts.to_vec(),
                books: books.to_vec(),
            });
        }
    });
}
