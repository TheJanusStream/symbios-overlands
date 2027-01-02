//! Where the travel journal is kept (#2175): on this computer, for each account its own,
//! in a slot beside the account's settings ([`PrefsStore`]). A slot of its own, as the
//! settings are written whole at every window that is moved.
//!
//! A guest's journal lasts as long as the visit. Who signs in from it takes it along, as
//! their best times are ([`CarriedJournal`], put in by `prefs::carry_what_a_guest_has`).

use bevy::prelude::*;

use super::book::Journal;
use crate::guest::GuestVisit;
use crate::prefs::{PrefsOwner, PrefsStore};

/// Whose journal is open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Whose {
    #[default]
    Nobodys,
    /// A guest's, by the visit's own name.
    Guests(String),
    /// An account's, by its DID.
    Accounts(String),
}

/// What a guest's visit wrote down, on its way into the account `to`: taken at the next
/// sign-in, and by no other account.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct CarriedJournal {
    pub journal: Journal,
    /// The account it goes to (its DID).
    pub to: String,
}

/// The state of [`keep_the_journal`].
#[derive(Default)]
pub(super) struct Keeper {
    whose: Whose,
    /// What the slot held when it was read or written last.
    slot: Journal,
}

/// Writes `journal` with `write`: whether there was room for it. Where there is little
/// room at all (`is_small`), its oldest photos go for it one by one, each let go by
/// `drop_photo`.
fn written(
    journal: &mut Journal,
    is_small: bool,
    drop_photo: impl Fn(u32),
    write: impl Fn(&Journal) -> bool,
) -> bool {
    while !write(journal) {
        let Some(oldest) = journal.photos().min().filter(|_| is_small) else {
            return false;
        };
        journal.let_go(oldest);
        drop_photo(oldest);
    }
    true
}

/// Saves `live` as the account `did`'s, with all that its slot has from another tab or
/// window of the same account, and holds on to both. `slot` is what this session knows
/// of it. Photos on no page any more are let go of.
fn save(store: &PrefsStore, did: &str, slot: &mut Journal, live: &mut Journal) {
    let stored = store.journal(did);
    let mut both = match &stored {
        Some(stored) => Journal::merged(slot, stored, live),
        // Nothing there, or nothing one can read: what is here is all there is.
        None => live.clone(),
    };
    let drop_photo = |number| store.drop_photo(did, number);
    let is_kept = written(&mut both, store.is_small(), drop_photo, |both| {
        store.keep_journal(did, both)
    });
    if !is_kept {
        return;
    }
    let kept: Vec<u32> = both.photos().collect();
    let known = slot.photos().chain(live.photos());
    for photo in known.chain(stored.iter().flat_map(Journal::photos)) {
        if !kept.contains(&photo) {
            drop_photo(photo);
        }
    }
    slot.clone_from(&both);
    *live = both;
}

/// Opens the journal of whoever is here, and keeps what is written into it.
///
/// Runs after the settings have followed the account ([`PrefsOwner`]). Whoever writes
/// into [`Journal`] borrows it bypassed and marks it changed when something was written
/// (the contract of `crate::prefs`). That is seldom, so it is saved at once: a browser's
/// tab is closed without a word, and what was not saved by then is gone.
pub(super) fn keep_the_journal(
    owner: Res<PrefsOwner>,
    visit: Option<Res<GuestVisit>>,
    store: Res<PrefsStore>,
    carried: Option<Res<CarriedJournal>>,
    mut journal: ResMut<Journal>,
    mut keeper: Local<Keeper>,
    mut commands: Commands,
) {
    let whose = match (&owner.0, &visit) {
        (Some(did), _) => Whose::Accounts(did.clone()),
        (None, Some(visit)) => Whose::Guests(visit.did.clone()),
        (None, None) => Whose::Nobodys,
    };
    let is_written = journal.is_changed() && !journal.is_added();
    let Keeper { whose: open, slot } = &mut *keeper;
    if let (Whose::Accounts(did), true) = (&*open, is_written) {
        save(&store, did, slot, journal.bypass_change_detection());
    }
    if whose != *open {
        let mut opened = match &whose {
            Whose::Accounts(did) => store.journal(did).unwrap_or_default(),
            _ => Journal::default(),
        };
        slot.clone_from(&opened);
        if let (Whose::Accounts(did), Some(carried)) = (&whose, &carried) {
            if carried.to == *did {
                // At once: nobody else has it any more.
                *slot = Journal::default();
                opened = carried.journal.clone();
                save(&store, did, slot, &mut opened);
            }
            commands.remove_resource::<CarriedJournal>();
        }
        *journal.bypass_change_detection() = opened;
        *open = whose;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: &str = "did:plc:alice";
    const BOB: &str = "did:plc:bob";
    const W: &str = "did:plc:world";

    fn app(store: &PrefsStore) -> App {
        let mut app = App::new();
        app.insert_resource(store.clone())
            .init_resource::<PrefsOwner>()
            .init_resource::<Journal>()
            .add_systems(Update, keep_the_journal);
        app.update();
        app
    }

    fn sign_in(app: &mut App, did: Option<&str>) {
        app.world_mut().resource_mut::<PrefsOwner>().0 = did.map(str::to_owned);
        app.update();
    }

    fn find(app: &mut App, place: &str) {
        let mut journal = app.world_mut().resource_mut::<Journal>();
        journal.find(W, place);
    }

    fn places(journal: &Journal) -> Vec<String> {
        journal
            .page(W)
            .map(|page| page.places.clone())
            .unwrap_or_default()
    }

    /// Each account has its own, saved as soon as something is written into it, and with
    /// what was written last when it is closed.
    #[test]
    fn each_account_keeps_its_own() {
        let store = PrefsStore::memory();
        let mut app = app(&store);
        sign_in(&mut app, Some(ALICE));
        app.update();
        assert!(store.journal(ALICE).is_none(), "nothing was written");
        find(&mut app, "a");
        app.update();
        assert_eq!(places(&store.journal(ALICE).unwrap()), ["a"]);
        find(&mut app, "b");
        sign_in(&mut app, Some(BOB));
        assert_eq!(places(&store.journal(ALICE).unwrap()), ["a", "b"]);
        assert!(app.world().resource::<Journal>().is_empty());
        sign_in(&mut app, None);
        assert!(store.journal(BOB).is_none());
        sign_in(&mut app, Some(ALICE));
        assert_eq!(places(app.world().resource::<Journal>()), ["a", "b"]);
    }

    /// A photo on no page any more is let go of: one that had to make room, and those of a
    /// page torn out, here or in another window.
    #[test]
    fn photos_go_with_their_pages() {
        let store = PrefsStore::memory();
        let (mut one, mut other) = (app(&store), app(&store));
        let take = |app: &mut App, world: &str, number: u32| {
            store.keep_photo(ALICE, number, b"JPEG").expect("kept");
            let mut journal = app.world_mut().resource_mut::<Journal>();
            assert_eq!(journal.keep_photo(world, number), number);
            app.update();
        };
        let are_kept = |numbers: &[u32]| {
            let kept = numbers.iter().map(|&one| store.photo(ALICE, one).is_some());
            kept.collect::<Vec<_>>()
        };
        sign_in(&mut one, Some(ALICE));
        for number in 1..=40 {
            take(&mut one, if number < 30 { W } else { BOB }, number);
        }
        sign_in(&mut other, Some(ALICE));
        take(&mut one, W, 41);
        assert_eq!(are_kept(&[1, 2, 41]), [false, true, true]);
        // The other window still has the first on its page.
        find(&mut other, "a");
        other.update();
        assert_eq!(are_kept(&[1, 2, 41]), [false, true, true]);
        assert_eq!(other.world().resource::<Journal>().photos().count(), 40);
        other.world_mut().resource_mut::<Journal>().forget(W);
        other.update();
        assert_eq!(
            are_kept(&[2, 29, 41, 30, 40]),
            [false, false, false, true, true]
        );
        // And the first window, which had that page open, lets it go as well.
        find(&mut one, "b");
        one.update();
        let journal = one.world().resource::<Journal>();
        assert_eq!(places(journal), ["b"]);
        assert_eq!(journal.photos().count(), 11);
    }

    /// Where a browser has no room for the journal its oldest photos go for it; a disk
    /// that cannot be written on costs none.
    #[test]
    fn the_journal_goes_before_its_photos() {
        let mut journal = Journal::default();
        for number in 1..=5 {
            journal.keep_photo(W, number);
        }
        for (is_small, kept) in [(false, 5), (true, 3)] {
            let gone = std::cell::RefCell::new(Vec::new());
            let drop_photo = |number| gone.borrow_mut().push(number);
            let fits = |journal: &Journal| journal.photos().count() <= 3;
            assert_eq!(written(&mut journal, is_small, drop_photo, fits), is_small);
            assert_eq!(journal.photos().count(), kept);
            assert_eq!(gone.borrow().len(), 5 - kept);
        }
        assert_eq!(journal.photos().min(), Some(3));
        assert!(!written(&mut journal, true, |_| {}, |_| false));
    }

    /// Two windows of one account lose nothing to one another, and learn of it.
    #[test]
    fn two_windows_of_one_account_write_into_one() {
        let store = PrefsStore::memory();
        let (mut one, mut other) = (app(&store), app(&store));
        sign_in(&mut one, Some(ALICE));
        sign_in(&mut other, Some(ALICE));
        find(&mut one, "a");
        find(&mut other, "b");
        one.update();
        other.update();
        assert_eq!(places(&store.journal(ALICE).unwrap()), ["a", "b"]);
        assert_eq!(places(other.world().resource::<Journal>()), ["a", "b"]);
    }

    /// A guest's lasts as long as the visit, and goes to the account they sign in with
    /// and to no other.
    #[test]
    fn a_guests_goes_along_into_their_account() {
        let store = PrefsStore::memory();
        let mut app = app(&store);
        app.insert_resource(GuestVisit::new("did:guest:1".into()));
        app.update();
        find(&mut app, "a");
        app.update();
        let journal = app.world().resource::<Journal>().clone();
        assert_eq!(places(&journal), ["a"]);
        app.world_mut().remove_resource::<GuestVisit>();
        app.update();
        assert!(app.world().resource::<Journal>().is_empty());

        for (to, has) in [(BOB, false), (ALICE, true)] {
            app.insert_resource(CarriedJournal {
                journal: journal.clone(),
                to: to.into(),
            });
            sign_in(&mut app, Some(ALICE));
            assert!(!app.world().contains_resource::<CarriedJournal>());
            assert_eq!(!app.world().resource::<Journal>().is_empty(), has);
            assert_eq!(store.journal(ALICE).is_some(), has, "kept at once");
            sign_in(&mut app, None);
        }
    }
}
