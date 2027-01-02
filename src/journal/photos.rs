//! The photos in the travel journal (#2175): a small copy of each one that is saved.

use bevy::prelude::*;

use super::book::Journal;
use crate::notify::Toasts;
use crate::prefs::{PrefsOwner, PrefsStore};
use crate::state::CurrentRoomDid;

/// A photo was saved: its small copy ([`crate::photo::Developed::small`]), a JPEG, for the
/// page of the world one is in.
#[derive(Message, Clone, Debug)]
pub struct KeptPhoto(pub Vec<u8>);

/// How much a browser's storage must have left for other things once a photo is in it
/// (bytes): for the journal itself, the settings, and above all a sign-in renewed.
const LEFT: usize = 300_000;

/// Puts the photos that were saved on the page of the world one is in. A guest's are not
/// kept: a guest has no slot for them. Those that go for a new one are let go of where the
/// journal is saved ([`super::keep`]).
pub(super) fn take_in(
    mut photos: MessageReader<KeptPhoto>,
    owner: Res<PrefsOwner>,
    store: Res<PrefsStore>,
    room: Option<Res<CurrentRoomDid>>,
    time: Res<Time>,
    mut toasts: ResMut<Toasts>,
    mut journal: ResMut<Journal>,
) {
    for KeptPhoto(packed) in photos.read() {
        let (Some(did), Some(room)) = (&owner.0, &room) else {
            continue;
        };
        let now = chrono::Utc::now()
            .timestamp()
            .try_into()
            .unwrap_or_default();
        let number = journal.keep_photo(&room.0, now);
        let kept = store.keep_photo(did, number, packed);
        if let Err(why) = kept.and_then(|()| store.has_room(LEFT)) {
            warn!("the journal has no room for a photo: {why}");
            store.drop_photo(did, number);
            journal.let_go(number);
            let now = time.elapsed_secs_f64();
            toasts.info(
                "The journal has no room for this photo. The saved file is there.",
                now,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    const ALICE: &str = "did:plc:alice";

    /// A saved photo is on the page of its world, and one a guest saves is not.
    #[test]
    fn a_saved_photo_is_on_its_worlds_page() {
        let packed = b"a small JPEG".to_vec();
        for (owner, kept) in [(None, 0), (Some(ALICE.to_owned()), 1)] {
            let store = PrefsStore::memory();
            let mut world = World::new();
            world.insert_resource(store.clone());
            world.insert_resource(PrefsOwner(owner));
            world.insert_resource(CurrentRoomDid("did:plc:world".into()));
            world.init_resource::<Journal>();
            world.init_resource::<Toasts>();
            world.init_resource::<Time>();
            world.init_resource::<Messages<KeptPhoto>>();
            world.write_message(KeptPhoto(packed.clone()));
            world.run_system_once(take_in).expect("it runs");
            let journal = world.resource::<Journal>();
            let numbers: Vec<u32> = journal.photos().collect();
            assert_eq!(numbers.len(), kept);
            if let [number] = numbers[..] {
                assert_eq!(store.photo(ALICE, number).as_ref(), Some(&packed));
                store.drop_photo(ALICE, number);
                assert!(store.photo(ALICE, number).is_none());
            }
        }
    }
}
