mod stand_in_server;

use crate::pds::avatar::wardrobe::plan_avatar_publish;
use crate::pds::generator::Generator;
use crate::pds::*;
use stand_in_server::Server;
// The whole file is a test (see its `mod` line); said again here because what
// a question names is worked out by the dialog, and only a test may ask it.
#[cfg(test)]
use crate::ui::save_question::lost_from_world;

fn run<T>(future: impl Future<Output = T>) -> T {
    crate::basis::http::block_on(future)
}

/// An owner's world to edit, small.
fn world(did: &str) -> RoomRecord {
    let mut world = crate::worlds::build_room_for_did(did);
    world.placements.clear();
    world.generators.clear();
    world
}

fn save_world(
    server: &Server,
    world: &RoomRecord,
    base: &SavedMark,
) -> Result<SaveOutcome<RoomRecord>, String> {
    run(publish_room_record(
        &server.client,
        &server.session,
        &server.refresh,
        world,
        base,
    ))
}

fn load_world(server: &Server) -> RoomRecord {
    run(fetch_room_record(&server.client, &server.session.did))
        .expect("reads")
        .expect("a saved world")
}

/// The mark of a save that landed.
fn landed<R: std::fmt::Debug>(outcome: Result<SaveOutcome<R>, String>) -> SavedMark {
    match outcome.expect("saves") {
        SaveOutcome::Landed { mark, .. } => mark,
        held => panic!("held back: {held:?}"),
    }
}

/// The copy a held-back save found.
fn changed<R: std::fmt::Debug>(outcome: Result<SaveOutcome<R>, String>) -> R {
    match outcome.expect("answers") {
        SaveOutcome::Changed(changed) => changed.theirs.expect("readable"),
        other => panic!("not held back: {other:?}"),
    }
}

fn add(world: &mut RoomRecord, name: &str) {
    world
        .generators
        .insert(name.into(), Generator::default_cuboid());
}

/// The things a saved world holds, by name.
fn things(server: &Server) -> Vec<String> {
    let mut names: Vec<String> = load_world(server).generators.into_keys().collect();
    names.sort();
    names
}

/// A session with a world of one thing saved, as it stands after the save:
/// the server, and the world with its mark.
fn a_saved_world(did: &str) -> (Server, RoomRecord) {
    let server = Server::start(did);
    let mut mine = world(did);
    add(&mut mine, "bench");
    landed(save_world(&server, &mine, &SavedMark::default()));
    let loaded = load_world(&server);
    (server, loaded)
}

/// What another session does: load, add `name`, save.
fn elsewhere(server: &Server, name: &str) {
    let mut theirs = load_world(server);
    add(&mut theirs, name);
    let base = theirs.saved.clone();
    landed(save_world(server, &theirs, &base));
}

/// The first save of an empty account, then one after another by the same
/// session, each from the mark the one before it left.
#[test]
fn a_first_save_and_the_ones_after_it_go_through() {
    let did = "did:plc:guardfirst2222222222222a";
    let server = Server::start(did);
    let mut mine = world(did);
    let mut mark = SavedMark::default();
    for name in ["bench", "lamp", "well"] {
        add(&mut mine, name);
        mark = landed(save_world(&server, &mine, &mark));
    }
    assert_eq!(things(&server), ["bench", "lamp", "well"]);
}

/// Nothing changed since the load: the save lands, sweep and all.
#[test]
fn a_save_over_the_copy_it_loaded_lands_and_sweeps() {
    let (server, loaded) = a_saved_world("did:plc:guardquiet222222222222a");
    let mut mine = loaded.clone();
    mine.generators.clear();
    add(&mut mine, "lamp");
    landed(save_world(&server, &mine, &loaded.saved));
    assert_eq!(things(&server), ["lamp"]);
    let children = server
        .records()
        .keys()
        .filter(|(collection, _)| collection == ROOM_GENERATOR_COLLECTION)
        .count();
    assert_eq!(children, 1, "the bench's record is swept");
}

/// **#2068.** Yesterday's tab, still open: the desktop saved a lamp since.
/// Before this the tab's save deleted the lamp and reported success.
#[test]
fn a_save_over_another_sessions_save_writes_nothing_and_names_what_would_go() {
    let (server, loaded) = a_saved_world("did:plc:guardstale222222222222a");
    elsewhere(&server, "lamp");
    let before = server.records();
    let batches = server.batches();

    let mut mine = loaded.clone();
    add(&mut mine, "well");
    let theirs = changed(save_world(&server, &mine, &loaded.saved));

    assert_eq!(server.records(), before, "nothing was written");
    assert_eq!(server.batches(), batches, "nor tried");
    assert_eq!(lost_from_world(&loaded, &mine, &theirs), ["\"lamp\""]);
}

/// Keeping mine is saving over the copy that was shown - and only over that
/// one: a third save in the meantime asks again.
#[test]
fn keeping_mine_saves_over_the_copy_that_was_shown_and_no_newer_one() {
    let (server, loaded) = a_saved_world("did:plc:guardkeep2222222222222a");
    elsewhere(&server, "lamp");
    let mut mine = loaded.clone();
    add(&mut mine, "well");
    let shown = changed(save_world(&server, &mine, &loaded.saved));

    elsewhere(&server, "gate");
    let again = changed(save_world(&server, &mine, &shown.saved));
    assert_eq!(lost_from_world(&shown, &mine, &again), ["\"gate\""]);
    assert_eq!(things(&server), ["bench", "gate", "lamp"]);

    landed(save_world(&server, &mine, &again.saved));
    assert_eq!(things(&server), ["bench", "well"]);
}

/// Taking theirs leaves this session holding it, and its next save goes out.
#[test]
fn taking_theirs_goes_on_from_their_copy() {
    let (server, loaded) = a_saved_world("did:plc:guardtake2222222222222a");
    elsewhere(&server, "lamp");
    let mut mine = loaded.clone();
    add(&mut mine, "well");
    let mut theirs = changed(save_world(&server, &mine, &loaded.saved));

    add(&mut theirs, "gate");
    let base = theirs.saved.clone();
    landed(save_world(&server, &theirs, &base));
    assert_eq!(things(&server), ["bench", "gate", "lamp"]);
}

/// The other session saves between this one's look and its write. The data
/// server refuses the write (`swapCommit`), and this one looks again.
#[test]
fn a_save_landing_in_between_is_not_lost() {
    let (server, loaded) = a_saved_world("did:plc:guardrace2222222222222a");
    let mut theirs = loaded.clone();
    add(&mut theirs, "lamp");
    // What the other session's save leaves, made on a server of its own.
    let other = Server::start("did:plc:guardraceother222222222a");
    landed(save_world(&other, &theirs, &SavedMark::default()));
    let after = other.records();
    server.before_write(server.batches() + 1, move |records| *records = after);

    let mut mine = loaded.clone();
    add(&mut mine, "well");
    let found = changed(save_world(&server, &mine, &loaded.saved));
    assert_eq!(lost_from_world(&loaded, &mine, &found), ["\"lamp\""]);
    assert_eq!(things(&server), ["bench", "lamp"]);
}

/// Something else of the account moved it - a post, a like: the save starts
/// over and lands without a question.
#[test]
fn an_unrelated_write_in_between_is_no_question() {
    let (server, loaded) = a_saved_world("did:plc:guardpost2222222222222a");
    server.before_write(server.batches() + 1, |records| {
        records.insert(
            ("app.bsky.feed.post".into(), "1".into()),
            serde_json::json!({}),
        );
    });
    let mut mine = loaded.clone();
    add(&mut mine, "well");
    landed(save_world(&server, &mine, &loaded.saved));
    assert_eq!(things(&server), ["bench", "well"]);
}

/// A world of `n` things too heavy for one request each batch.
fn heavy(did: &str, n: usize) -> RoomRecord {
    let mut mine = world(did);
    for i in 0..n {
        let mut thing = Generator::default_cuboid();
        thing.children = (0..60).map(|_| Generator::default_cuboid()).collect();
        mine.generators.insert(format!("thing {i}"), thing);
    }
    mine
}

/// A save of several batches moves the account with each one and follows
/// its own: it neither refuses itself nor asks about itself.
#[test]
fn a_save_of_several_batches_follows_its_own_writes() {
    let did = "did:plc:guardbatches2222222222a";
    let server = Server::start(did);
    let mine = heavy(did, 24);
    let mark = landed(save_world(&server, &mine, &SavedMark::default()));
    assert!(server.batches() > 1, "{} batch", server.batches());
    let mut next = mine.clone();
    add(&mut next, "lamp");
    landed(save_world(&server, &next, &mark));
    assert_eq!(things(&server).len(), 25);
}

/// And another session's save landing between two of its batches is found,
/// though the first batch was already in.
#[test]
fn a_save_landing_between_two_batches_is_not_lost() {
    let (server, loaded) = a_saved_world("did:plc:guardmiddle22222222222a");
    let mut theirs = loaded.clone();
    add(&mut theirs, "lamp");
    let other = Server::start("did:plc:guardmiddleother22222222");
    landed(save_world(&other, &theirs, &SavedMark::default()));
    let after = other.records();
    server.before_write(server.batches() + 2, move |records| {
        records.extend(after);
    });

    let mut mine = loaded.clone();
    mine.generators
        .extend(heavy("did:plc:guardmiddle22222222222a", 24).generators);
    let found = changed(save_world(&server, &mine, &loaded.saved));
    assert!(found.generators.contains_key("lamp"));
    assert_eq!(things(&server), ["bench", "lamp"]);
}

/// A save lands and its answer is lost. The next one knows its own copy: it
/// neither asks about it nor fails on it.
#[test]
fn a_save_whose_answer_was_lost_is_not_taken_for_another_sessions() {
    let (server, loaded) = a_saved_world("did:plc:guardlost2222222222222a");
    let mut mine = loaded.clone();
    add(&mut mine, "well");
    server.lose_answer(server.batches() + 1);
    save_world(&server, &mine, &loaded.saved).expect_err("the answer is lost");

    let mut base = loaded.saved.clone();
    base.note_attempt(room::attempt_prints(&mine));
    add(&mut mine, "gate");
    landed(save_world(&server, &mine, &base));
    assert_eq!(things(&server), ["bench", "gate", "well"]);
}

/// Finding 5: the saved world holds a field a newer build wrote. The old
/// one's save would drop it, so it says which and holds; told to go on, it
/// goes on.
#[test]
fn an_older_build_asks_before_it_drops_what_a_newer_one_wrote() {
    let (server, loaded) = a_saved_world("did:plc:guardnewer222222222222a");
    let newer_fields = |version: &str| {
        let version = version.to_owned();
        move |records: &mut stand_in_server::Records| {
            for ((collection, _), value) in records.iter_mut() {
                if collection == COLLECTION {
                    value["written_by"] = version.clone().into();
                    value["environment"]["aurora"] = 3.into();
                } else if collection == ROOM_GENERATOR_COLLECTION {
                    value["generator"]["glow"] = 5.into();
                }
            }
        }
    };
    server.edit(newer_fields("999.0.0"));
    let loaded_newer = load_world(&server);
    let mut mine = loaded_newer.clone();
    add(&mut mine, "well");
    let before = server.records();
    let held = save_world(&server, &mine, &loaded_newer.saved).expect("answers");
    let SaveOutcome::Newer(newer) = held else {
        panic!("not held back: {held:?}");
    };
    assert_eq!(newer.version, "999.0.0");
    assert_eq!(
        newer.fields,
        [
            "\"aurora\" in the world's settings",
            "\"glow\" in \"bench\""
        ]
    );
    assert_eq!(server.records(), before);

    let mut told = loaded_newer.saved.clone();
    told.accept_loss();
    landed(save_world(&server, &mine, &told));
    assert_eq!(things(&server), ["bench", "well"]);

    // An OLDER build's extra field is one that was since retired.
    server.edit(newer_fields("0.0.1"));
    let old = load_world(&server);
    landed(save_world(&server, &loaded, &old.saved));
}

/// A world saved and read back loses nothing by this build's own account:
/// the check above is quiet about every seeded world.
#[test]
fn a_build_never_warns_about_its_own_worlds() {
    for (i, did) in [
        "did:plc:guardownaaaaaaaaaaaaaaaaa",
        "did:plc:guardownbbbbbbbbbbbbbbbbb",
        "did:plc:guardownccccccccccccccccc",
    ]
    .into_iter()
    .enumerate()
    {
        let server = Server::start(did);
        let mut mine = crate::worlds::build_room_for_did(did);
        landed(save_world(&server, &mine, &SavedMark::default()));
        let loaded = load_world(&server);
        add(&mut mine, &format!("extra {i}"));
        landed(save_world(&server, &mine, &loaded.saved));
    }
}

// ---------------------------------------------------------------------------
// The avatar
// ---------------------------------------------------------------------------

fn save_avatar(
    server: &Server,
    mine: &AvatarRecord,
    stored: &AvatarRecord,
) -> Result<SaveOutcome<AvatarRecord>, String> {
    let worn = avatar::wardrobe::attachment_rkeys(stored);
    let plan = plan_avatar_publish(mine, &worn, "2026-12-24T12:00:00.000Z");
    run(avatar::wardrobe::publish_avatar_bundle(
        &server.client,
        &server.session,
        &server.refresh,
        &plan,
        &stored.saved,
    ))
}

fn load_avatar(server: &Server) -> AvatarRecord {
    run(fetch_avatar_record(&server.client, &server.session.did))
        .expect("reads")
        .expect("a saved avatar")
}

fn a_saved_avatar(did: &str) -> (Server, AvatarRecord) {
    let server = Server::start(did);
    let mut mine = crate::vehicles::avatar_for_seed(1);
    avatar::wardrobe::wear_new_engine_body(&mut mine, did);
    landed(save_avatar(
        &server,
        &mine,
        &crate::vehicles::avatar_for_seed(1),
    ));
    let loaded = load_avatar(&server);
    assert!(
        loaded
            .body
            .rigged_ref()
            .is_some_and(|r| r.resolved.is_some())
    );
    (server, loaded)
}

fn rename_body(record: &mut AvatarRecord, name: &str) {
    let rig = record.body.rigged_mut().expect("rigged");
    rig.resolved.as_mut().expect("resolved").body.name = name.into();
}

fn body_name(record: &AvatarRecord) -> String {
    let rig = record.body.rigged_ref().expect("rigged");
    rig.resolved.as_ref().expect("resolved").body.name.clone()
}

/// A sculpt saved elsewhere changes the body's record and not the avatar's:
/// the stale save is held back all the same, and keeping mine goes over it.
#[test]
fn an_avatar_save_over_a_body_sculpted_elsewhere_asks() {
    let (server, loaded) = a_saved_avatar("did:plc:guardbody2222222222222a");
    let mut theirs = loaded.clone();
    rename_body(&mut theirs, "Theirs");
    landed(save_avatar(&server, &theirs, &loaded));

    let mut mine = loaded.clone();
    rename_body(&mut mine, "Mine");
    let found = changed(save_avatar(&server, &mine, &loaded));
    assert_eq!(body_name(&found), "Theirs");
    assert_eq!(body_name(&load_avatar(&server)), "Theirs");
    assert_eq!(
        crate::ui::save_question::lost_from_avatar(&loaded, &mine, &found),
        ["the body"]
    );

    landed(save_avatar(&server, &mine, &found));
    assert_eq!(body_name(&load_avatar(&server)), "Mine");
}

/// A body picked from the wardrobe list and sculpted elsewhere since the list
/// was read (#2088): the save stops and says so, whether the body was edited
/// here or not. A list read again, and a key of its own, both save.
#[test]
fn a_listed_body_sculpted_elsewhere_is_not_saved_over() {
    use crate::pds::avatar::wardrobe::{WardrobeList, list_wardrobe};
    const DID: &str = "did:plc:guardlisted22222222222a";
    const SECOND: &str = "3jzfcijpj2zb2";
    const COPY: &str = "3jzfcijpj2zc2";
    /// `mine` in the body the list holds at [`SECOND`].
    fn pick(mine: &AvatarRecord, list: &WardrobeList) -> AvatarRecord {
        let (rkey, body) = list
            .bodies
            .iter()
            .find(|(rkey, _)| rkey == SECOND)
            .expect("listed");
        let mut picked = mine.clone();
        let rig = picked.body.rigged_mut().expect("rigged");
        rig.avatar = rkey.clone();
        rig.resolved.as_mut().expect("resolved").body = body.clone();
        picked.saved.note_wardrobe_body(&list.read, rkey);
        picked
    }
    let list = |server: &Server| run(list_wardrobe(&server.client, DID)).expect("a list");
    let saved_name = |server: &Server| {
        let key = (WARDROBE_COLLECTION.to_owned(), SECOND.to_owned());
        server.records()[&key]["name"].as_str().map(str::to_owned)
    };

    // Two bodies in the wardrobe, the first of them worn.
    let (server, loaded) = a_saved_avatar(DID);
    let mut second = loaded.clone();
    second.body.rigged_mut().expect("rigged").avatar = SECOND.into();
    rename_body(&mut second, "Second");
    second.saved = landed(save_avatar(&server, &second, &loaded));
    let mut mine = loaded;
    mine.saved = landed(save_avatar(&server, &mine, &second));
    let stale = list(&server);
    assert_eq!(stale.bodies.len(), 2);

    // Nobody touched it: it is saved as picked, and edited.
    let mut picked = pick(&mine, &stale);
    rename_body(&mut picked, "Picked");
    picked.saved = landed(save_avatar(&server, &picked, &mine));
    assert_eq!(saved_name(&server).as_deref(), Some("Picked"));
    mine.saved = landed(save_avatar(&server, &mine, &picked));

    // Sculpted elsewhere after the list was read.
    let stale = list(&server);
    server.edit(|records| {
        let key = (WARDROBE_COLLECTION.to_owned(), SECOND.to_owned());
        records.get_mut(&key).expect("there")["name"] = "Theirs".into();
    });
    for name in ["Picked", "Mine"] {
        let mut picked = pick(&mine, &stale);
        rename_body(&mut picked, name);
        let why = save_avatar(&server, &picked, &mine).expect_err("held back");
        assert!(
            why.contains(name) && why.contains("another session"),
            "{why}"
        );
        assert_eq!(saved_name(&server).as_deref(), Some("Theirs"));
    }

    // Kept beside it, and taken from a list read again.
    let mut copy = pick(&mine, &stale);
    copy.body.rigged_mut().expect("rigged").avatar = COPY.into();
    copy.saved = landed(save_avatar(&server, &copy, &mine));
    let mut again = pick(&copy, &list(&server));
    assert_eq!(body_name(&again), "Theirs");
    rename_body(&mut again, "Both");
    landed(save_avatar(&server, &again, &copy));
    assert_eq!(saved_name(&server).as_deref(), Some("Both"));
}

/// Saves of one session, one after another, never ask.
#[test]
fn an_avatar_saved_twice_by_one_session_is_no_question() {
    let (server, loaded) = a_saved_avatar("did:plc:guardagain222222222222a");
    let mut stored = loaded;
    for name in ["First", "Second"] {
        let mut mine = stored.clone();
        rename_body(&mut mine, name);
        mine.saved = landed(save_avatar(&server, &mine, &stored));
        stored = mine;
    }
    assert_eq!(body_name(&load_avatar(&server)), "Second");
}

// ---------------------------------------------------------------------------
// The inventory
// ---------------------------------------------------------------------------

fn save_stash(
    server: &Server,
    live: &InventoryRecord,
    stored: &InventoryRecord,
) -> Result<SaveOutcome<InventoryRecord>, String> {
    run(publish_inventory_record(
        &server.client,
        &server.session,
        &server.refresh,
        live,
        stored,
    ))
}

fn load_stash(server: &Server) -> InventoryRecord {
    run(fetch_inventory_record(&server.client, &server.session.did))
        .expect("reads")
        .expect("a saved stash")
}

/// A cuboid with `n` children: an item to tell from another by.
fn item(n: usize) -> Generator {
    let mut item = Generator::default_cuboid();
    item.children = vec![Generator::default_cuboid(); n];
    item
}

fn put(stash: &mut InventoryRecord, name: &str, n: usize) {
    assert!(stash.put_item(name.into(), item(n), None));
}

fn size_of(stash: &InventoryRecord, name: &str) -> Option<usize> {
    stash.generators.get(name).map(|item| item.children.len())
}

fn a_saved_stash(did: &str) -> (Server, InventoryRecord) {
    let server = Server::start(did);
    let mut mine = InventoryRecord::default();
    put(&mut mine, "chair", 1);
    put(&mut mine, "table", 1);
    landed(save_stash(&server, &mine, &InventoryRecord::default()));
    let loaded = load_stash(&server);
    (server, loaded)
}

/// The other session changed one item and added one; this one touched
/// neither. Both stay as they are there, and this session takes them up.
#[test]
fn an_item_changed_elsewhere_and_untouched_here_is_left_and_taken_up() {
    let (server, loaded) = a_saved_stash("did:plc:guardstash222222222222a");
    let mut theirs = loaded.clone();
    put(&mut theirs, "chair", 3);
    put(&mut theirs, "vase", 2);
    landed(save_stash(&server, &theirs, &loaded));

    let mut mine = loaded.clone();
    put(&mut mine, "table", 5);
    let outcome = save_stash(&server, &mine, &loaded).expect("saves");
    let SaveOutcome::Landed {
        adopted: Some(adopted),
        ..
    } = outcome
    else {
        panic!("nothing taken up: {outcome:?}");
    };
    assert_eq!(size_of(&adopted, "chair"), Some(3));
    let now = load_stash(&server);
    assert_eq!(size_of(&now, "chair"), Some(3), "theirs");
    assert_eq!(size_of(&now, "table"), Some(5), "mine");
    assert_eq!(size_of(&now, "vase"), Some(2), "theirs");
}

/// One item changed in both, and one changed there that this session
/// deleted: nothing is written, and the question is about those two alone.
#[test]
fn an_item_changed_in_both_sessions_asks() {
    let (server, loaded) = a_saved_stash("did:plc:guardboth2222222222222a");
    let mut theirs = loaded.clone();
    put(&mut theirs, "chair", 3);
    put(&mut theirs, "table", 3);
    landed(save_stash(&server, &theirs, &loaded));

    let mut mine = loaded.clone();
    put(&mut mine, "chair", 5);
    assert!(mine.remove_item("table"));
    let before = server.records();
    let found = changed(save_stash(&server, &mine, &loaded));
    assert_eq!(server.records(), before);
    assert_eq!(
        crate::ui::save_question::lost_from_inventory(&found),
        ["\"chair\"", "\"table\""]
    );

    // Keep mine: the shown copies are what the next save goes over.
    let mut stored = loaded.clone();
    for name in ["chair", "table"] {
        stored.adopt(&found, name);
    }
    landed(save_stash(&server, &mine, &stored));
    let now = load_stash(&server);
    assert_eq!(size_of(&now, "chair"), Some(5));
    assert_eq!(size_of(&now, "table"), None);
}

/// The inventory's save is refused by the data server too when another one
/// lands under it, and plans again from what is there then.
#[test]
fn an_inventory_save_landing_in_between_is_not_lost() {
    let (server, loaded) = a_saved_stash("did:plc:guardstashrace2222222a");
    let other = Server::start("did:plc:guardstashraceother2222");
    let mut theirs = loaded.clone();
    put(&mut theirs, "chair", 3);
    landed(save_stash(&other, &theirs, &InventoryRecord::default()));
    let after = other.records();
    server.before_write(server.batches() + 1, move |records| *records = after);

    let mut mine = loaded.clone();
    put(&mut mine, "chair", 5);
    let found = changed(save_stash(&server, &mine, &loaded));
    assert_eq!(size_of(&found, "chair"), Some(3));
    assert_eq!(size_of(&load_stash(&server), "chair"), Some(3));
}

/// #1853: the save bounds each of its requests (`run_or`), and once ran
/// under one more bound over the whole as well. On native both were
/// `block_on` on the shared runtime: the inner one panicked ("Cannot
/// start a runtime from within a runtime") and the panic took the client
/// down with its task - Kairos's first save of a thing, live. Since
/// #1845 there is no outer bound, but a save still runs its bounded
/// requests from a pool thread with no runtime AND from inside the
/// shared one without panicking. Here the save gets as far as its first
/// request, resolving the data server of a `did:key`, which answers at
/// once with no network.
#[test]
fn a_save_runs_its_bounded_requests_with_or_without_a_runtime() {
    let mut live = InventoryRecord::default();
    assert!(live.put_item(
        String::from("Cat Cottage"),
        Generator::default_cuboid(),
        None
    ));
    let stored = InventoryRecord::default();
    let session = crate::oauth::stand_in::stand_in_session(
        "did:key:zkairoswhosesavegoesnowhere",
        "kairos.example",
    )
    .expect("builds");
    let refresh = crate::oauth::stand_in::stand_in_refresh_ctx().expect("builds");
    let client = reqwest::Client::new();
    let save = publish_inventory_record(&client, &session, &refresh, &live, &stored);
    let answer = futures_lite::future::block_on(save);
    assert_eq!(answer.err().as_deref(), Some("Failed to resolve PDS"));
    let save = publish_inventory_record(&client, &session, &refresh, &live, &stored);
    let answer = crate::basis::http::block_on(save);
    assert_eq!(answer.err().as_deref(), Some("Failed to resolve PDS"));
}

/// A sign-in whose grant predates the parts collection is refused BEFORE any write - before anything is read, even -
/// where a world item would be written. The rule itself is tested beside `world_grant_refusal`.
#[test]
fn a_save_without_the_parts_grant_reads_and_writes_nothing() {
    use crate::pds::inventory::{InventoryRecord, WorldItem, publish_inventory_record, world};
    let home = crate::for_tests::seeded_world(7);
    let mut with_world = InventoryRecord::default();
    with_world.put_world(
        String::from("home"),
        WorldItem::snapshot(&home).expect("copies"),
    );
    let empty = InventoryRecord::default();
    let old_grant = format!("atproto repo:{INVENTORY_ITEM_COLLECTION}");
    // Through the save itself: it answers before resolving the data
    // server, so nothing is read and nothing is written.
    let mut session = crate::oauth::stand_in::stand_in_session("did:plc:worlds", "worlds.example")
        .expect("builds");
    let mut tokens = session.session.token_set();
    tokens.scope = old_grant.clone();
    session.session =
        std::sync::Arc::new(proto_blue_oauth::session::OAuthSession::with_fetch_handler(
            tokens,
            proto_blue_oauth::DpopKey::generate().expect("DPoP key"),
            proto_blue_oauth::DpopNonceCache::new(),
            std::sync::Arc::new(crate::oauth::capped_fetch::CappedFetcher::new()),
        ));
    let refresh = crate::oauth::stand_in::stand_in_refresh_ctx().expect("builds");
    let answer = futures_lite::future::block_on(publish_inventory_record(
        &reqwest::Client::new(),
        &session,
        &refresh,
        &with_world,
        &empty,
    ));
    assert_eq!(answer.err().as_deref(), Some(world::SIGN_IN_AGAIN));
}
