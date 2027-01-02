//! The travel journal (#2175): which worlds one has been to, what one found there, whom
//! one met, what one won, and the photos one took. It writes itself as one walks about.
//!
//! [`book`] is what it holds, [`notes`] and [`photos`] write into it, [`keep`] keeps it -
//! on this computer, for each account its own, never in a repository and never told to
//! anybody - and `ui::journal` shows it.

mod book;
mod keep;
mod notes;
mod photos;

use bevy::prelude::*;

pub use book::{Journal, Met, Page};
pub use keep::CarriedJournal;
pub use notes::{Called, PLACE, PRIZE};
pub use photos::KeptPhoto;

use crate::state::AppState;

/// All that keeps the journal and writes into it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JournalSystems;

/// Keeps the journal, and writes into it while one is in a world.
pub struct JournalPlugin;

impl Plugin for JournalPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Journal>()
            .init_resource::<Called>()
            .init_resource::<notes::Stay>()
            .add_message::<KeptPhoto>()
            .add_systems(
                Update,
                (
                    keep::keep_the_journal.after(crate::prefs::PrefsSystems),
                    (notes::write_down, photos::take_in).run_if(in_state(AppState::InGame)),
                )
                    .chain()
                    .in_set(JournalSystems),
            )
            .add_systems(OnExit(AppState::InGame), notes::leave);
    }
}

#[cfg(test)]
mod tests {
    /// An agent keeps no journal: it would be told of places found in the words of a
    /// world's owner as if the game said them.
    #[test]
    fn an_agent_keeps_no_journal() {
        let lib: String = include_str!("../lib.rs").split_whitespace().collect();
        assert!(lib.contains(
            "journal::JournalSystems.run_if(not(resource_exists::<\
             ui::people::OffersAnsweredElsewhere>))"
        ));
    }
}
