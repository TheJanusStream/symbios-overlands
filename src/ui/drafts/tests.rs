//! The drafts, from the cut to the answer.

use super::*;
use crate::pds::records_differ;
use crate::pds::{Generator, InventoryRecord, Placement, RoomRecord, TransformData};

const ALICE: &str = "did:plc:drafts-alice";

fn room() -> RoomRecord {
    let mut room = crate::seeded_defaults::build_room_for_did(ALICE);
    room.sanitize();
    room
}

fn boxed(room: &RoomRecord) -> Record {
    Record::Room(Box::new(room.clone()))
}

/// A thing brought in from the catalogue: what it is and where it stands.
fn place(room: &mut RoomRecord, name: &str, x: f32) {
    room.generators
        .insert(name.into(), Generator::default_cuboid());
    room.placements.push(stand(name, x));
}

fn stand(name: &str, x: f32) -> Placement {
    serde_json::from_value(serde_json::json!({
        "$type": "network.symbios.place.absolute",
        "generator_ref": name,
        "transform": serde_json::to_value(TransformData {
            translation: crate::pds::Fp3([x, 0.0, 0.0]),
            ..Default::default()
        }).expect("a transform"),
        "snap_to_terrain": true,
    }))
    .expect("a placement")
}

fn mended(record: Record) -> Record {
    let kind = record.kind();
    let cut = Cutter::whole(record).expect("cut");
    mend(kind, cut.lines.iter().map(String::as_str)).expect("mended")
}

/// What is taken apart comes together as it was: every kind of record, with
/// the parts that never go over the wire.
#[test]
fn a_record_comes_back_from_its_draft_whole() {
    for did in [ALICE, "did:plc:drafts-bob", "did:web:carol.example"] {
        let mut whole = crate::seeded_defaults::build_room_for_did(did);
        whole.sanitize();
        place(&mut whole, "a \"quoted\"\tname\nof two lines", 3.0);
        let Record::Room(back) = mended(boxed(&whole)) else {
            panic!("a world stays a world");
        };
        assert!(!records_differ(&whole, &*back), "{did}'s world");
    }
    let mut rigged = 0;
    for seed in 0..12 {
        let mut whole = crate::vehicles::avatar_for_seed(seed);
        whole.sanitize();
        rigged += usize::from(whole.body.rigged_ref().is_some());
        let Record::Avatar(back) = mended(Record::Avatar(Box::new(whole.clone()))) else {
            panic!("an avatar stays an avatar");
        };
        assert!(
            !crate::pds::avatar::avatar_is_dirty(&whole, &back),
            "the avatar of seed {seed}, its fetched body included"
        );
    }
    assert!(rigged > 0, "some of them have a body beside the record");

    let mut stash = InventoryRecord::default();
    stash
        .generators
        .insert("lamp".into(), Generator::default_cuboid());
    let world = crate::pds::inventory::world::WorldItem::snapshot(&room()).expect("a world item");
    stash.put_world("a whole world".into(), world.clone());
    let Record::Inventory(back) = mended(Record::Inventory(Box::new(stash.clone()))) else {
        panic!("an inventory stays one");
    };
    assert!(!records_differ(&stash, &*back));
    assert_eq!(
        back.worlds["a whole world"].slices().map(|s| s.to_vec()),
        world.slices().map(|s| s.to_vec()),
        "a world not saved yet is in this session alone, so the draft has its text"
    );
}

/// The number on the button is what a person did.
#[test]
fn changes_are_counted_as_a_person_counts_them() {
    let start = {
        let mut room = room();
        place(&mut room, "bench", 1.0);
        room
    };
    let pieces = |room: &RoomRecord| Cutter::whole(boxed(room)).expect("cut").pieces;
    let base = pieces(&start);
    let count = |room: &RoomRecord| pieces(room).changes_since(&base);
    assert_eq!(count(&start), 0);
    assert_eq!(
        count(&start.clone()),
        0,
        "a clone's maps have another order"
    );

    let mut edited = start.clone();
    place(&mut edited, "oak", 5.0);
    assert_eq!(count(&edited), 1, "a new thing, placed");
    edited.placements.push(stand("oak", 9.0));
    assert_eq!(count(&edited), 2, "and a second of it");
    *edited
        .placements
        .iter_mut()
        .rev()
        .nth(2)
        .expect("the bench") = stand("bench", 2.0);
    assert_eq!(count(&edited), 3, "the bench moved");
    edited
        .generators
        .get_mut("bench")
        .expect("there")
        .children
        .push(Generator::default_cuboid());
    assert_eq!(count(&edited), 4, "and altered");
    edited.default_landing = None;
    let landing = usize::from(start.default_landing.is_some());
    assert_eq!(count(&edited), 4 + landing, "a setting");

    let mut gone = start.clone();
    gone.generators.remove("bench");
    gone.placements.pop();
    assert_eq!(count(&gone), 1, "a thing deleted with the place it stood");
}

fn judged(kind: RecordKind, base: Record, mine: Record, stored: Record) -> Judged {
    block_on(judge(kind, ALICE, draft_of(ALICE, &base, mine), stored))
}

fn draft_of(account: &str, base: &Record, mine: Record) -> Texts {
    let kind = mine.kind();
    let was = Cutter::whole(base.clone()).expect("cut");
    let cut = Cutter::whole(mine).expect("cut");
    let head = Head {
        draft: FORMAT,
        account: account.into(),
        record: record_word(kind).into(),
        written: 7,
        changes: cut.pieces.changes_since(&was.pieces),
        base: "one".into(),
        held: held(base),
        session: "an earlier one".into(),
        written_by: crate::pds::save_guard::THIS_BUILD.into(),
    };
    Texts {
        draft: text(&head, &cut.lines),
        base: Some(text(&BaseHead { id: "one".into() }, &was.lines)),
    }
}

fn marked(mut room: RoomRecord, cid: &str) -> RoomRecord {
    room.saved = Default::default();
    room.saved
        .note("room/self".into(), RecordMark::of_cid(Some(cid.into())));
    room
}

/// The one thing a draft must never do is go over a newer saved copy
/// unasked, and the question has to say what that copy holds.
#[test]
fn a_newer_saved_copy_is_named_and_a_known_one_is_not() {
    let start = marked(room(), "first");
    let mut mine = start.clone();
    place(&mut mine, "my bench", 1.0);

    let Judged::Ask(question) =
        judged(RecordKind::Room, boxed(&start), boxed(&mine), boxed(&start))
    else {
        panic!("there is something to go on with");
    };
    assert_eq!((question.changes, question.lost.len()), (1, 0));
    assert!(!question.newer);

    let mut theirs = marked(room(), "second");
    place(&mut theirs, "their fountain", 8.0);
    let Judged::Ask(question) = judged(
        RecordKind::Room,
        boxed(&start),
        boxed(&mine),
        boxed(&theirs),
    ) else {
        panic!("still a question");
    };
    assert!(
        question
            .lost
            .iter()
            .any(|name| name.contains("their fountain")),
        "{:?}",
        question.lost
    );
    assert!(
        !question.lost.iter().any(|name| name.contains("my bench")),
        "one's own work is no loss: {:?}",
        question.lost
    );

    // Its save landed and only the answer was lost: nothing to ask.
    assert!(matches!(
        judged(RecordKind::Room, boxed(&start), boxed(&mine), boxed(&mine)),
        Judged::Saved(_)
    ));

    // The base went missing: everything of theirs is named, none is hidden.
    let mut texts = draft_of(ALICE, &boxed(&start), boxed(&mine));
    texts.base = None;
    let Judged::Ask(question) = block_on(judge(RecordKind::Room, ALICE, texts, boxed(&theirs)))
    else {
        panic!("still a question");
    };
    assert!(!question.lost.is_empty());
}

/// A world nobody ever saved is built by the program, and a newer program
/// may build it otherwise. That is no other session's work.
#[test]
fn a_never_saved_world_built_otherwise_by_an_update_is_not_a_newer_copy() {
    let mut start = room();
    place(&mut start, "of the old version", 4.0);
    let mut mine = start.clone();
    place(&mut mine, "my bench", 1.0);
    let Judged::Ask(question) = judged(
        RecordKind::Room,
        boxed(&start),
        boxed(&mine),
        boxed(&room()),
    ) else {
        panic!("a question");
    };
    assert!(question.lost.is_empty(), "{:?}", question.lost);
    assert!(!question.newer);
}

/// What the other session took away has no name any more, so it can only be
/// said that there is a newer copy - and it is said.
#[test]
fn a_newer_copy_that_only_took_things_away_is_still_a_newer_copy() {
    let mut start = marked(room(), "first");
    place(&mut start, "old bench", 4.0);
    let mut mine = start.clone();
    place(&mut mine, "my lamp", 1.0);
    let theirs = marked(room(), "second");
    let Judged::Ask(question) = judged(
        RecordKind::Room,
        boxed(&start),
        boxed(&mine),
        boxed(&theirs),
    ) else {
        panic!("a question");
    };
    assert!(question.newer);
    assert!(question.lost.is_empty(), "{:?}", question.lost);
}

/// A copy this session wrote is known by what it said, a fetched one of some
/// kinds by its number alone. The two have nothing in common to compare, and
/// that is no proof they are the same.
#[test]
fn marks_with_nothing_in_common_prove_nothing() {
    let mut start = room();
    start.saved = Default::default();
    start.saved.note(
        "room/self".into(),
        RecordMark::wrote(&serde_json::json!({"any": "thing"})),
    );
    let mut mine = start.clone();
    place(&mut mine, "my bench", 1.0);
    let mut theirs = marked(room(), "second");
    place(&mut theirs, "their fountain", 8.0);
    let Judged::Ask(question) = judged(
        RecordKind::Room,
        boxed(&start),
        boxed(&mine),
        boxed(&theirs),
    ) else {
        panic!("a question");
    };
    assert!(question.newer && !question.lost.is_empty());
    // The same copy fetched again says the same, and that is proof.
    let Judged::Ask(question) = judged(
        RecordKind::Room,
        boxed(&start),
        boxed(&mine),
        boxed(&marked(start.clone(), "its number")),
    ) else {
        panic!("a question");
    };
    assert!(!question.newer);
}

/// Text found in one account's slot that names another is not offered.
#[test]
fn a_draft_that_names_somebody_else_is_not_offered() {
    let mut mine = room();
    place(&mut mine, "bench", 1.0);
    let texts = draft_of("did:plc:somebody-else", &boxed(&room()), boxed(&mine));
    assert!(matches!(
        block_on(judge(RecordKind::Room, ALICE, texts, boxed(&room()))),
        Judged::Unreadable(_)
    ));
    let half = Texts {
        draft: "{\"draft\":1".into(),
        base: None,
    };
    assert!(matches!(
        block_on(judge(RecordKind::Room, ALICE, half, boxed(&room()))),
        Judged::Unreadable(_)
    ));
}

/// The inventory's items stand each for itself: what only the other session
/// changed is taken over, and what both did is asked about.
#[test]
fn an_inventory_draft_loses_nothing_the_other_session_added() {
    let of = |names: &[(&str, usize)]| {
        let mut stash = InventoryRecord::default();
        for (name, parts) in names {
            let mut thing = Generator::default_cuboid();
            thing.children = vec![Generator::default_cuboid(); *parts];
            stash.generators.insert((*name).into(), thing);
        }
        Record::Inventory(Box::new(stash))
    };
    let base = of(&[("lamp", 0), ("chair", 0), ("old", 0)]);
    let mine = of(&[("lamp", 1), ("chair", 0), ("old", 0), ("mine", 0)]);
    let theirs = of(&[("lamp", 2), ("chair", 3), ("theirs", 0)]);
    let Judged::Ask(question) = judged(
        RecordKind::Inventory,
        base.clone(),
        mine.clone(),
        theirs.clone(),
    ) else {
        panic!("a question");
    };
    assert_eq!(question.lost, ["\"lamp\""]);
    assert_eq!(question.adopt, ["chair", "old", "theirs"]);

    // The copy it was made on is gone - the machine stopped between the two
    // files. One's own work stays, what differs is named, theirs is added.
    let mut texts = draft_of(ALICE, &base, mine);
    texts.base = None;
    let Judged::Ask(question) = block_on(judge(RecordKind::Inventory, ALICE, texts, theirs)) else {
        panic!("a question");
    };
    assert!(question.newer);
    assert_eq!(question.lost, ["\"chair\"", "\"lamp\""]);
    assert_eq!(
        question.adopt,
        ["theirs"],
        "and nothing of one's own is let go"
    );
}

// ---------------------------------------------------------------------------
// The whole way, over a storage in a folder
// ---------------------------------------------------------------------------

struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        Self(std::env::temp_dir().join(format!(
            "overlands-drafts-way-{name}-{}",
            std::process::id()
        )))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A session of `did` at home, over `folder`, with `saved` on the account.
fn session(folder: &Folder, did: &str, saved: &RoomRecord) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(100),
        ))
        .init_resource::<crate::notify::Toasts>()
        .init_resource::<crate::ui::room::RoomEditorState>()
        .insert_resource(Drafts::with(|| Store::at(folder.0.clone())))
        .insert_resource(crate::oauth::stand_in::stand_in_session(did, "alice").expect("a session"))
        .insert_resource(CurrentRoomDid(did.into()))
        .insert_resource(LiveRoomRecord(saved.clone()))
        .insert_resource(StoredRoomRecord(saved.clone()))
        .add_systems(Last, keep_drafts);
    app
}

fn run(app: &mut App, until: impl Fn(&Drafts) -> bool) {
    for _ in 0..600 {
        app.update();
        if until(app.world().resource::<Drafts>()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!(
        "never came: {:?}",
        app.world().resource::<Drafts>().room.stage
    );
}

/// Let the game's clock stand while a background task is waited for, or let
/// it run on. What lies between two of its moments then does not hang on how
/// busy the machine is.
fn clock(app: &mut App, runs: bool) {
    let step = Duration::from_millis(if runs { 100 } else { 0 });
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
}

fn ours(drafts: &Drafts) -> bool {
    matches!(drafts.room.stage, Stage::Ours)
}

fn asking(drafts: &Drafts) -> bool {
    matches!(drafts.room.stage, Stage::Asking(_))
}

fn edit(app: &mut App, change: impl FnOnce(&mut RoomRecord)) {
    change(&mut app.world_mut().resource_mut::<LiveRoomRecord>().0);
}

/// THE SEQUENCE the piece is for: build, lose the program, come back, go on
/// - and then save, after which there is nothing to come back to.
#[test]
fn work_lost_with_the_program_is_offered_and_goes_on() {
    let folder = Folder::new("on");
    let saved = marked(room(), "first");

    let mut before = session(&folder, ALICE, &saved);
    run(&mut before, ours);
    edit(&mut before, |room| place(room, "my bench", 1.0));
    run(&mut before, |drafts| {
        drafts.room.on_disk && drafts.all_kept()
    });
    assert_eq!(
        before
            .world()
            .resource::<Drafts>()
            .changes()
            .collect::<Vec<_>>(),
        [(RecordKind::Room, 1)]
    );
    drop(before);

    let mut after = session(&folder, ALICE, &saved);
    run(&mut after, asking);
    let live = |app: &App| app.world().resource::<LiveRoomRecord>().0.clone();
    assert!(
        !live(&after).generators.contains_key("my bench"),
        "nothing is put back unasked"
    );
    answer(after.world_mut(), &[RecordKind::Room], true);
    assert!(live(&after).generators.contains_key("my bench"));
    assert!(
        !after
            .world()
            .resource::<StoredRoomRecord>()
            .0
            .generators
            .contains_key("my bench"),
        "and the saved copy is what the account holds, still"
    );
    run(&mut after, |drafts| drafts.room.changes == 1);

    // The save lands.
    let now = live(&after);
    after.world_mut().resource_mut::<StoredRoomRecord>().0 = marked(now.clone(), "second");
    run(&mut after, |drafts| {
        drafts.room.changes == 0 && drafts.all_kept()
    });
    drop(after);

    let mut later = session(&folder, ALICE, &marked(now, "second"));
    run(&mut later, ours);
}

/// While the question stands, nothing writes over the draft it is about;
/// discarded, it is gone for good.
#[test]
fn a_question_keeps_the_draft_and_discard_ends_it() {
    let folder = Folder::new("off");
    let saved = marked(room(), "first");
    let mut before = session(&folder, ALICE, &saved);
    run(&mut before, ours);
    edit(&mut before, |room| place(room, "my bench", 1.0));
    run(&mut before, |drafts| {
        drafts.room.on_disk && drafts.all_kept()
    });
    drop(before);

    let mut after = session(&folder, ALICE, &saved);
    run(&mut after, asking);
    edit(&mut after, |room| place(room, "something else", 2.0));
    for _ in 0..80 {
        after.update();
    }
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    let kept =
        |folder: &Folder| block_on(Store::at(folder.0.clone()).read(&slot)).expect("readable");
    assert!(kept(&folder).expect("there").draft.contains("my bench"));

    // The two buttons say nothing about the edit made meanwhile.
    after.world_mut().resource_mut::<LiveRoomRecord>().0 = saved.clone();
    answer(after.world_mut(), &[RecordKind::Room], false);
    run(&mut after, |drafts| drafts.all_kept());
    assert_eq!(kept(&folder), None);
}

/// Another account on this machine, and another's world, see nothing of it.
#[test]
fn a_draft_is_offered_to_its_own_account_at_home_alone() {
    let folder = Folder::new("whose");
    let saved = marked(room(), "first");
    let mut before = session(&folder, ALICE, &saved);
    run(&mut before, ours);
    edit(&mut before, |room| place(room, "my bench", 1.0));
    run(&mut before, |drafts| {
        drafts.room.on_disk && drafts.all_kept()
    });
    drop(before);

    let mut bob = session(&folder, "did:plc:drafts-bob", &saved);
    run(&mut bob, ours);

    // Alice abroad: the world she stands in is not hers to keep.
    let mut abroad = session(&folder, ALICE, &saved);
    abroad.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:drafts-bob".into();
    for _ in 0..40 {
        abroad.update();
    }
    assert!(matches!(
        abroad.world().resource::<Drafts>().room.stage,
        Stage::Away
    ));
    // And home again, she is asked.
    abroad.world_mut().resource_mut::<CurrentRoomDid>().0 = ALICE.into();
    run(&mut abroad, asking);
}

/// "Discard & travel" lets the draft go when the world is left, not when it
/// is said: a journey that fails brings its traveller back to their work.
#[test]
fn changes_let_go_are_forgotten_on_leaving_only() {
    let folder = Folder::new("leave");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.on_disk && drafts.all_kept());
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    let kept = || block_on(Store::at(folder.0.clone()).read(&slot)).expect("readable");
    app.world_mut()
        .resource_mut::<Drafts>()
        .let_go_on_leaving([RecordKind::Room]);
    for _ in 0..40 {
        app.update();
    }
    assert!(kept().is_some(), "still at home");
    app.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:drafts-bob".into();
    for _ in 0..200 {
        app.update();
        if kept().is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the draft was let go and is still there");
}

/// The journey failed, its traveller went on building, and leaves later by
/// another way: what "Discard" was said to is not what is there now.
#[test]
fn work_done_after_a_failed_journey_is_kept() {
    let folder = Folder::new("failed-journey");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.on_disk && drafts.all_kept());
    app.world_mut()
        .resource_mut::<Drafts>()
        .let_go_on_leaving([RecordKind::Room]);
    edit(&mut app, |room| place(room, "my lamp", 2.0));
    run(&mut app, |drafts| {
        drafts.room.edited.is_some() || !drafts.room.let_go
    });
    run(&mut app, |drafts| drafts.all_kept());
    app.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:drafts-bob".into();
    for _ in 0..40 {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    let kept = block_on(Store::at(folder.0.clone()).read(&slot)).expect("readable");
    assert!(kept.is_some_and(|texts| texts.draft.contains("my lamp")));
}

fn kept_text(folder: &Folder) -> Option<String> {
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    block_on(Store::at(folder.0.clone()).read(&slot))
        .expect("readable")
        .map(|texts| texts.draft)
}

/// Leaving while one write is still held back: the newest work is what is
/// kept, not what the last write had.
#[test]
fn leaving_keeps_the_newest_work() {
    let folder = Folder::new("newest");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.cutting.is_some());
    clock(&mut app, false);
    run(&mut app, |drafts| drafts.room.on_disk);
    edit(&mut app, |room| place(room, "my lamp", 2.0));
    clock(&mut app, true);
    run(&mut app, |drafts| drafts.room.cutting.is_some());
    clock(&mut app, false);
    run(&mut app, |drafts| drafts.room.unwritten.is_some());
    clock(&mut app, true);
    app.world_mut().resource_mut::<CurrentRoomDid>().0 = "did:plc:drafts-bob".into();
    for _ in 0..2_000 {
        app.update();
        if kept_text(&folder).is_some_and(|text| text.contains("my lamp")) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the lamp was not kept");
}

/// Save and leave at once: the save covers everything, and a draft from a
/// moment before it must not be there to take the newest of it back out.
#[test]
fn a_save_and_a_departure_leave_no_older_draft() {
    let folder = Folder::new("save-and-go");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.on_disk);
    edit(&mut app, |room| place(room, "my lamp", 2.0));
    let now = app.world().resource::<LiveRoomRecord>().0.clone();
    app.world_mut().resource_mut::<StoredRoomRecord>().0 = marked(now, "second");
    app.update();
    let_go(crate::ui::unsaved_guard::GuardedAction::Quit)(app.world_mut());
    assert_eq!(kept_text(&folder), None);
}

/// A save that lands while the changes are being counted is counted from:
/// the button goes, and no draft of saved work stays.
#[test]
fn a_save_during_the_count_is_counted_from() {
    let folder = Folder::new("during");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.cutting.is_some());
    let now = app.world().resource::<LiveRoomRecord>().0.clone();
    app.world_mut().resource_mut::<StoredRoomRecord>().0 = marked(now, "second");
    // Until nothing is counted, written or taken back any more.
    run(&mut app, |drafts| {
        drafts.room.kept() && drafts.room.changes == 0
    });
    assert_eq!(kept_text(&folder), None);
}

/// The saved copy could not be read on arrival: changes are counted, and
/// nobody is told that they are kept.
#[test]
fn work_on_an_unread_world_is_not_called_kept() {
    let folder = Folder::new("unread");
    let saved = room();
    let mut app = session(&folder, ALICE, &saved);
    app.insert_resource(RoomRecordRecovery {
        cause: crate::state::RecoveryCause::Unreachable,
        reason: "no answer".into(),
    });
    for _ in 0..20 {
        app.update();
    }
    assert!(
        app.world().resource::<Drafts>().keeps(),
        "nothing is at stake yet"
    );
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.changes == 1);
    assert!(!app.world().resource::<Drafts>().keeps());
    assert_eq!(kept_text(&folder), None);
    // Read after all: kept from here on.
    app.world_mut().remove_resource::<RoomRecordRecovery>();
    run(&mut app, |drafts| drafts.room.on_disk && drafts.keeps());
}

/// Put `draft` into Alice's slot for her world, as a session before did.
fn left_behind(folder: &Folder, draft: &str) {
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    let store = Store::at(folder.0.clone());
    let texts = Texts {
        draft: draft.into(),
        base: None,
    };
    block_on(store.write(&slot, texts, store.epoch())).expect("written");
}

/// Two windows of one account, and the one that changed nothing signs out:
/// the other's evening is still there.
#[test]
fn a_window_that_changed_nothing_throws_nothing_away() {
    let folder = Folder::new("two-windows");
    let saved = marked(room(), "first");
    let mut idle = session(&folder, ALICE, &saved);
    run(&mut idle, ours);
    let mut busy = session(&folder, ALICE, &saved);
    run(&mut busy, ours);
    edit(&mut busy, |room| place(room, "my bench", 1.0));
    run(&mut busy, |drafts| drafts.room.on_disk && drafts.all_kept());

    use crate::ui::unsaved_guard::GuardedAction;
    idle.world_mut()
        .resource_mut::<Drafts>()
        .let_go_on_leaving([RecordKind::Room]);
    idle.world_mut().remove_resource::<AtprotoSession>();
    for _ in 0..40 {
        idle.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(kept_text(&folder).is_some_and(|text| text.contains("my bench")));

    // Nor by closing the program, which does not wait for a task.
    let mut idle = session(&folder, "did:plc:drafts-bob", &saved);
    run(&mut idle, ours);
    idle.world_mut().resource_mut::<Drafts>().room.account = Some(ALICE.into());
    let_go(GuardedAction::Quit)(idle.world_mut());
    assert!(kept_text(&folder).is_some());
    // The one who wrote it does.
    let_go(GuardedAction::Quit)(busy.world_mut());
    assert_eq!(kept_text(&folder), None);
}

/// Both windows build, the second has the slot, and the first saves: what is
/// in the slot was not in that save.
#[test]
fn a_save_in_one_window_leaves_the_others_draft() {
    let folder = Folder::new("two-builders");
    let saved = marked(room(), "first");
    let mut one = session(&folder, ALICE, &saved);
    run(&mut one, ours);
    let mut other = session(&folder, ALICE, &saved);
    run(&mut other, ours);
    edit(&mut one, |room| place(room, "my bench", 1.0));
    run(&mut one, |drafts| drafts.room.on_disk && drafts.all_kept());
    edit(&mut other, |room| place(room, "my lamp", 2.0));
    run(&mut other, |drafts| {
        drafts.room.on_disk && drafts.all_kept()
    });

    let now = one.world().resource::<LiveRoomRecord>().0.clone();
    one.world_mut().resource_mut::<StoredRoomRecord>().0 = marked(now, "second");
    run(&mut one, |drafts| {
        drafts.room.changes == 0 && drafts.all_kept()
    });
    assert!(kept_text(&folder).is_some_and(|text| text.contains("my lamp")));
}

/// A disk that is full for a minute: the next try keeps everything done
/// since, and nobody is left with a warning that no longer holds.
#[test]
fn a_write_that_failed_is_tried_again() {
    let folder = Folder::new("full");
    // A file where the folder should be: nothing can be written.
    std::fs::write(&folder.0, "in the way").expect("a file");
    let saved = marked(room(), "first");
    let mut app = session(&folder, ALICE, &saved);
    // The slot was looked at before the disk was full.
    app.update();
    app.world_mut().resource_mut::<Drafts>().room.stage = Stage::Ours;
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.failed.is_some());
    assert!(!app.world().resource::<Drafts>().keeps());
    app.update();
    assert!(app.world().resource::<Drafts>().complained);

    edit(&mut app, |room| place(room, "my lamp", 2.0));
    std::fs::remove_file(&folder.0).expect("out of the way");
    run(&mut app, |drafts| {
        drafts.keeps() && drafts.room.on_disk && drafts.all_kept()
    });
    app.update();
    assert!(!app.world().resource::<Drafts>().complained);
    drop(app);

    let mut after = session(&folder, ALICE, &saved);
    run(&mut after, asking);
    let Stage::Asking(question) = &after.world().resource::<Drafts>().room.stage else {
        panic!("just so");
    };
    let Record::Room(mine) = &question.mine else {
        panic!("a world");
    };
    assert!(mine.generators.contains_key("my bench") && mine.generators.contains_key("my lamp"));
    assert_eq!(question.changes, 2);
    assert!(!question.newer, "its base was written anew as well");
}

/// A storage that does not answer may hold an evening's work: it is asked
/// again, and then nothing is written where nobody could look.
#[test]
fn what_could_not_be_read_is_never_written_over() {
    let folder = Folder::new("refused");
    let slot = Slot {
        account: ALICE.into(),
        kind: RecordKind::Room,
    };
    left_behind(&folder, "whatever it was");
    // A folder in its place can be neither read nor written over.
    let account = std::fs::read_dir(&folder.0)
        .expect("a folder")
        .next()
        .expect("one")
        .expect("Alice's")
        .path();
    let place_of_it = account.join("world.draft");
    std::fs::remove_file(&place_of_it).expect("gone");
    std::fs::create_dir(&place_of_it).expect("a folder");
    assert!(matches!(
        block_on(Store::at(folder.0.clone()).read(&slot)),
        Err(Unread::Refused(_))
    ));

    let mut app = session(&folder, ALICE, &marked(room(), "first"));
    run(&mut app, |drafts| {
        matches!(drafts.room.stage, Stage::Waiting(_))
    });
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.changes == 1);
    let drafts = app.world().resource::<Drafts>();
    assert!(drafts.room.sealed && !drafts.keeps() && !drafts.room.on_disk);
    for _ in 0..400 {
        app.update();
    }
    assert!(place_of_it.is_dir(), "nothing was put in its place");
    assert_eq!(
        std::fs::read_dir(&account).expect("a folder").count(),
        1,
        "nor beside it"
    );
}

/// What a later version keeps, this one would strip of all it does not know
/// and write back: it leaves it alone, whatever its owner does here.
#[test]
fn a_later_versions_draft_is_left_as_it_is() {
    let start = marked(room(), "first");
    let mut mine = start.clone();
    place(&mut mine, "my bench", 1.0);
    let known = draft_of(ALICE, &boxed(&start), boxed(&mine)).draft;
    let this = format!("\"written_by\":\"{}\"", crate::pds::save_guard::THIS_BUILD);
    let signed_later = known.replace(&this, "\"written_by\":\"99.0.0\"");
    assert_ne!(known, signed_later);
    let of_another_shape = "{\"draft\":99,\"account\":[\"x\"]}\nwords of tomorrow";
    for (name, later) in [
        ("signed", signed_later.as_str()),
        ("shape", of_another_shape),
    ] {
        let folder = Folder::new(name);
        left_behind(&folder, later);
        let mut app = session(&folder, ALICE, &start);
        run(&mut app, ours);
        edit(&mut app, |room| place(room, "my lamp", 2.0));
        run(&mut app, |drafts| drafts.room.changes == 1);
        assert!(!app.world().resource::<Drafts>().keeps(), "and it is said");
        let_go(crate::ui::unsaved_guard::GuardedAction::Quit)(app.world_mut());
        assert_eq!(kept_text(&folder).as_deref(), Some(later));
    }
}

/// A draft nobody can read is moved out of the way of the next one, not lost
/// under it.
#[test]
fn a_draft_that_is_broken_is_put_aside() {
    let folder = Folder::new("aside");
    let newer = "half a line, and then the light went ou";
    left_behind(&folder, newer);
    let mut app = session(&folder, ALICE, &marked(room(), "first"));
    run(&mut app, ours);
    edit(&mut app, |room| place(room, "my bench", 1.0));
    run(&mut app, |drafts| drafts.room.on_disk && drafts.all_kept());
    let mut files = Vec::new();
    for account in std::fs::read_dir(&folder.0).expect("a folder") {
        for file in std::fs::read_dir(account.expect("one").path()).expect("a folder") {
            files.push(std::fs::read_to_string(file.expect("one").path()).unwrap_or_default());
        }
    }
    assert!(files.iter().any(|text| text == newer), "it is still there");
}

/// What a draft costs, on this machine, for a large world. Run by hand:
/// `cargo test --lib --profile test-release drafts_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn drafts_cost() {
    let mut large = room();
    let things: Vec<Generator> = large.generators.values().cloned().collect();
    let mut n = 0;
    while crate::pds::record_size::serialized_record_bytes(&large).unwrap_or(0) < 3_000_000 {
        large
            .generators
            .insert(format!("copy {n}"), things[n % things.len()].clone());
        large.placements.push(stand(&format!("copy {n}"), n as f32));
        n += 1;
    }
    let bytes = crate::pds::record_size::serialized_record_bytes(&large);
    let time = |what: &str, work: &mut dyn FnMut()| {
        let mut best = Duration::MAX;
        for _ in 0..5 {
            let started = std::time::Instant::now();
            work();
            best = best.min(started.elapsed());
        }
        println!("{what}: {best:?}");
    };
    println!(
        "a world of {bytes:?} bytes, {} things",
        large.generators.len()
    );
    time("clone, on the frame", &mut || {
        std::hint::black_box(large.clone());
    });
    time("cut whole, off the frame", &mut || {
        std::hint::black_box(Cutter::whole(boxed(&large)).expect("cut").lines.len());
    });
    let mut cutter = Cutter::new(boxed(&large)).expect("cut");
    let mut worst = Duration::ZERO;
    loop {
        let started = std::time::Instant::now();
        let more = cutter.step().expect("a step");
        worst = worst.max(started.elapsed());
        if !more {
            break;
        }
    }
    println!("the longest single step of a cut: {worst:?}");
    let cut = Cutter::whole(boxed(&large)).expect("cut");
    time("mend, once on coming back", &mut || {
        std::hint::black_box(mend(RecordKind::Room, cut.lines.iter().map(String::as_str)).is_ok());
    });
}
