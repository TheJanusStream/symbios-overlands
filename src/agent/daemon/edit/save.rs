//! `agent save` (#1422): the agent's world or avatar, saved to its account
//! through the pipeline the editors' Save buttons use.
//!
//! Refused unless the operator allowed saving when the agent was started;
//! then refused for the Save button's own reasons, in its own words - a
//! save already under way, an expired session, a record too big to write,
//! nothing to save, an inventory holding a world item that a sign-in from
//! before world items cannot write (#1843) - and, where the editor would
//! stop to ask a person, for
//! a record whose saved copy could not be read when the agent arrived:
//! saving over it could overwrite work the agent never saw.
//!
//! A save is a round trip to the account's server, so the answer says only
//! that it started, and how long the game waits for it before giving it up
//! (`gives_up_after_secs`, #1845): a minute for the world and the avatar,
//! longer for the inventory, whose save is bounded per request
//! ([`crate::pds::inventory::SaveBound`]). How it ends arrives as a
//! `saved` or `save_failed` event, which `agent save --wait` waits for that
//! long and a margin.

use std::time::Duration;

use bevy::ecs::world::CommandQueue;
use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde_json::{Value, json};

use crate::basis::http::PUBLISH_TASK_DEADLINE;
use crate::diagnostics::event::RecordKind;
use crate::oauth::OauthRefreshCtx;
use crate::pds::avatar::avatar_is_dirty;
use crate::pds::record_size::{SizeClass, SizeReadout};
use crate::pds::records_differ;
use crate::pds::{AvatarRecord, InventoryRecord, RoomRecord};
use crate::state::{
    AvatarRecordRecovery, CurrentRoomDid, InventoryRecordRecovery, LiveAvatarRecord,
    LiveInventoryRecord, LiveRoomRecord, PublishFeedback, PublishStatus, RoomRecordRecovery,
    StoredAvatarRecord, StoredInventoryRecord, StoredRoomRecord,
};
use crate::ui::editable::save_refusal;
use crate::ui::other_session::Choice;

use super::super::super::control::events::EventKind;
use super::super::super::control::protocol::{EditRecord, SaveAnswer};
use super::super::observe::EventSink;
use super::EditProfile;

/// Start saving `record` to the agent's account.
pub(in crate::agent::daemon) fn save(
    world: &mut World,
    record: EditRecord,
) -> Result<Value, String> {
    let profile = world
        .get_resource::<EditProfile>()
        .copied()
        .unwrap_or_default();
    if let Some(why) = profile.save_refused() {
        return Err(why.to_owned());
    }
    let (size, gives_up) = match record {
        EditRecord::Room => (save_room(world)?, PUBLISH_TASK_DEADLINE),
        EditRecord::Avatar => (save_avatar(world)?, PUBLISH_TASK_DEADLINE),
        EditRecord::Inventory => save_inventory(world)?,
    };
    let events_seq = world.resource::<EventSink>().0.last_seq();
    Ok(json!({
        "saving": record.word(),
        "events_seq": events_seq,
        "gives_up_after_secs": gives_up.as_secs(),
        "largest_record": size.largest,
        "largest_bytes": size.bytes,
        "over_soft_budget": size.class() == Some(SizeClass::OverSoftBudget),
    }))
}

/// Answer a save that was held back over another session's copy, or a newer
/// version's (#2068): what the dialog's buttons do for a person. Keeping the
/// agent's copy starts the save again, under every rule a save is under;
/// taking the other one writes nothing to the account.
pub(in crate::agent::daemon) fn answer_save(
    world: &mut World,
    record: EditRecord,
    what: SaveAnswer,
) -> Result<Value, String> {
    let profile = world
        .get_resource::<EditProfile>()
        .copied()
        .unwrap_or_default();
    if let Some(why) = profile.save_refused() {
        return Err(why.to_owned());
    }
    let kind = match record {
        EditRecord::Room => RecordKind::Room,
        EditRecord::Avatar => RecordKind::Avatar,
        EditRecord::Inventory => RecordKind::Inventory,
    };
    let choice = match what {
        SaveAnswer::KeepMine => Choice::KeepMine,
        SaveAnswer::TakeTheirs => Choice::TakeTheirs,
    };
    crate::ui::save_question::answer(world, kind, choice)?;
    match what {
        SaveAnswer::KeepMine => save(world, record),
        SaveAnswer::TakeTheirs => Ok(json!({ "taken": record.word() })),
    }
}

fn save_room(world: &mut World) -> Result<SizeReadout, String> {
    super::own_room(world)?;
    if let Some(recovery) = world.get_resource::<RoomRecordRecovery>() {
        return Err(recovery_refusal("world", &recovery.reason));
    }
    let saving = super::room_saving(world);
    let (Some(live), Some(stored)) = (
        world.get_resource::<LiveRoomRecord>(),
        world.get_resource::<StoredRoomRecord>(),
    ) else {
        return Err("the agent's world has no record yet".to_owned());
    };
    let dirty = records_differ(&live.0, &stored.0);
    let size = crate::pds::room::measure_publish(&live.0);
    let status = &world.resource::<PublishFeedback<RoomRecord>>().status;
    if let Some(why) = save_refusal(dirty, true, &size, saving, status) {
        return Err(why);
    }
    let (record, base) = (live.0.clone(), stored.0.saved.clone());
    let room_did = world
        .get_resource::<CurrentRoomDid>()
        .map(|room| room.0.clone())
        .unwrap_or_default();
    let now = world.resource::<Time>().elapsed_secs_f64();
    with_session(world, |commands, session, refresh| {
        crate::ui::room::spawn_room_publish_task(
            commands, session, refresh, record, base, room_did, now,
        );
    })?;
    world.resource_mut::<PublishFeedback<RoomRecord>>().status =
        PublishStatus::Publishing { since_secs: now };
    Ok(size)
}

fn save_avatar(world: &mut World) -> Result<SizeReadout, String> {
    super::in_world(world)?;
    if let Some(recovery) = world.get_resource::<AvatarRecordRecovery>() {
        return Err(recovery_refusal("avatar", &recovery.reason));
    }
    let saving = super::avatar_saving(world);
    let (Some(live), Some(stored)) = (
        world.get_resource::<LiveAvatarRecord>(),
        world.get_resource::<StoredAvatarRecord>(),
    ) else {
        return Err("the agent has no avatar record yet".to_owned());
    };
    let dirty = avatar_is_dirty(&live.0, &stored.0);
    let size = crate::pds::avatar::wardrobe::measure_publish(&live.0);
    let status = &world.resource::<PublishFeedback<AvatarRecord>>().status;
    if let Some(why) = save_refusal(dirty, true, &size, saving, status) {
        return Err(why);
    }
    // What the save takes off is what the saved avatar wears and this one
    // does not, as the editor's own Save derives it (#1110).
    let (record, stored) = (live.0.clone(), stored.0.clone());
    let now = world.resource::<Time>().elapsed_secs_f64();
    with_session(world, |commands, session, refresh| {
        crate::ui::avatar::spawn_publish_avatar_task(
            commands,
            session,
            refresh,
            record,
            Some(&stored),
            now,
        );
    })?;
    world.resource_mut::<PublishFeedback<AvatarRecord>>().status =
        PublishStatus::Publishing { since_secs: now };
    Ok(size)
}

/// Start the inventory's save; with what it measured, how long the game
/// waits for it before giving it up - longer than a minute, by the
/// requests the save can make, most for one that writes a world (#1845,
/// [`crate::pds::inventory::SaveBound`]).
fn save_inventory(world: &mut World) -> Result<(SizeReadout, Duration), String> {
    super::in_world(world)?;
    if let Some(recovery) = world.get_resource::<InventoryRecordRecovery>() {
        return Err(recovery_refusal("inventory", &recovery.reason));
    }
    let saving = super::inventory_saving(world);
    let (Some(live), Some(stored)) = (
        world.get_resource::<LiveInventoryRecord>(),
        world.get_resource::<StoredInventoryRecord>(),
    ) else {
        return Err("the agent's inventory has not loaded yet".to_owned());
    };
    // The Inventory window's Save stands down past the cap too (#841).
    let cap = crate::basis::bounds::MAX_INVENTORY_ITEMS;
    if live.0.item_count() > cap {
        return Err(format!(
            "the inventory holds {} items, past the {cap} it may save; `agent unstash` some",
            live.0.item_count()
        ));
    }
    // A failed save may have left `stored` behind the data server: the
    // Save row's own rule, saveable until a save lands (#1845).
    let dirty = world.contains_resource::<crate::state::InventorySaveUnsettled>()
        || records_differ(&live.0, &stored.0);
    let (size, item_bytes) = crate::pds::inventory::measure_publish_and_total(&live.0);
    let status = &world.resource::<PublishFeedback<InventoryRecord>>().status;
    if let Some(why) = save_refusal(dirty, true, &size, saving, status) {
        return Err(why);
    }
    // A save that writes or deletes a world item writes its parts, which a
    // sign-in made before #1839 has no grant for: the save itself refuses
    // that before any write, and so does this, in its words (#1843).
    let scope = world
        .get_resource::<AtprotoSession>()
        .map(|session| session.session.token_set().scope.clone())
        .unwrap_or_default();
    if let Some(why) =
        crate::pds::inventory::world::world_grant_refusal(&live.0.worlds, &stored.0.worlds, &scope)
    {
        return Err(why.to_owned());
    }
    let (record, stored) = (live.0.clone(), stored.0.clone());
    // The bound the spawn gives the task, from the same two records.
    let gives_up = crate::pds::inventory::SaveBound::of(&record, &stored, item_bytes).deadline();
    let now = world.resource::<Time>().elapsed_secs_f64();
    with_session(world, |commands, session, refresh| {
        crate::ui::inventory::spawn_publish_inventory_task(
            commands, session, refresh, record, stored, now,
        );
    })?;
    world
        .resource_mut::<PublishFeedback<InventoryRecord>>()
        .status = PublishStatus::Publishing { since_secs: now };
    Ok((size, gives_up))
}

/// Run `spawn` with the session a save writes as, and apply what it
/// spawned.
fn with_session(
    world: &mut World,
    spawn: impl FnOnce(&mut Commands, &AtprotoSession, &OauthRefreshCtx),
) -> Result<(), String> {
    let mut queue = CommandQueue::default();
    {
        let (Some(session), Some(refresh)) = (
            world.get_resource::<AtprotoSession>(),
            world.get_resource::<OauthRefreshCtx>(),
        ) else {
            return Err("the agent's session cannot write right now".to_owned());
        };
        let mut commands = Commands::new(&mut queue, world);
        spawn(&mut commands, session, refresh);
    }
    queue.apply(world);
    Ok(())
}

/// Why a record whose saved copy never loaded is not saved over. The
/// editor asks a person first; nobody is here to ask.
fn recovery_refusal(what: &str, reason: &str) -> String {
    format!(
        "the agent's saved {what} could not be read when it arrived ({reason}), so saving \
         now could overwrite it with what the agent has instead; a person can check it \
         in the game's editor"
    )
}

/// Each save that ends - the agent's own, or the one a trip made before
/// leaving - becomes a `saved` or `save_failed` event, read off the status
/// line the editors' Save rows show. A status only moves on a frame its
/// resource changed in, so a frame where neither did is not looked at.
pub(in crate::agent::daemon) fn record_saves(
    room: Option<Res<PublishFeedback<RoomRecord>>>,
    avatar: Option<Res<PublishFeedback<AvatarRecord>>>,
    inventory: Option<Res<PublishFeedback<InventoryRecord>>>,
    mut last: Local<[PublishStatus; 3]>,
    sink: Res<EventSink>,
) {
    let room_moved = room.as_ref().is_some_and(|feedback| feedback.is_changed());
    let avatar_moved = avatar
        .as_ref()
        .is_some_and(|feedback| feedback.is_changed());
    let inventory_moved = inventory
        .as_ref()
        .is_some_and(|feedback| feedback.is_changed());
    if !room_moved && !avatar_moved && !inventory_moved {
        return;
    }
    let statuses = [
        (EditRecord::Room, room.map(|f| f.status.clone())),
        (EditRecord::Avatar, avatar.map(|f| f.status.clone())),
        (EditRecord::Inventory, inventory.map(|f| f.status.clone())),
    ];
    for ((record, status), last) in statuses.into_iter().zip(last.iter_mut()) {
        let Some(status) = status.filter(|status| status != last) else {
            continue;
        };
        match &status {
            PublishStatus::Success { .. } => sink.0.push(EventKind::Saved {
                record: record.word().to_owned(),
            }),
            PublishStatus::Failed {
                message, terminal, ..
            } => sink.0.push(EventKind::SaveFailed {
                record: record.word().to_owned(),
                reason: crate::ui::save_question::agent_reason(record.word(), message),
                terminal: *terminal,
            }),
            PublishStatus::Idle | PublishStatus::Publishing { .. } => {}
        }
        *last = status;
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::{OTHER, UNRESOLVABLE, app_as, app_in, placeable_slug};
    use super::*;
    use crate::agent::control::events::EventLog;
    use crate::agent::control::protocol::EditRequest;
    use crate::ui::room::PublishRoomTask;

    fn place(world: &mut World) {
        super::super::answer(
            world,
            EditRequest::Place {
                slug: placeable_slug().to_owned(),
                at: Some([3.0, 4.0]),
                yaw_deg: None,
                inventory: false,
            },
        )
        .expect("placed");
    }

    fn published(app: &mut App) -> Vec<RoomRecord> {
        app.world_mut()
            .query::<&PublishRoomTask>()
            .iter(app.world())
            .map(|task| task.published.clone())
            .collect()
    }

    /// What the operator did not allow is refused before anything else is
    /// looked at: offline there is no account, and without --allow-save
    /// the agent may not write to it.
    #[test]
    fn a_save_the_operator_did_not_allow_is_refused() {
        for (profile, says) in [
            (
                EditProfile {
                    allow_save: false,
                    offline: false,
                },
                "--allow-save",
            ),
            (
                EditProfile {
                    allow_save: true,
                    offline: true,
                },
                "offline",
            ),
        ] {
            // A save that got past the gate would start, with nowhere to go.
            bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
            let (mut app, _) = app_as(UNRESOLVABLE, UNRESOLVABLE);
            place(app.world_mut());
            app.world_mut().insert_resource(profile);
            for record in [EditRecord::Room, EditRecord::Avatar] {
                let why = save(app.world_mut(), record).expect_err("refused");
                assert!(why.contains(says), "{why}");
            }
            assert!(published(&mut app).is_empty());
        }
    }

    /// THE SEQUENCE: an edit, a save - which writes the live record and
    /// says so on the Save row's own status - and a second save while the
    /// first is under way, refused in the Save button's words.
    #[test]
    fn a_save_writes_the_live_record_once() {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let (mut app, _) = app_as(UNRESOLVABLE, UNRESOLVABLE);
        let nothing = save(app.world_mut(), EditRecord::Room).expect_err("refused");
        assert!(nothing.contains("nothing to save"), "{nothing}");
        place(app.world_mut());

        let started = save(app.world_mut(), EditRecord::Room).expect("saving");

        assert_eq!(started["saving"], "room");
        // How long the game waits for it (#1845): the fixed deadline.
        assert_eq!(
            started["gives_up_after_secs"],
            PUBLISH_TASK_DEADLINE.as_secs()
        );
        let live = app.world().resource::<LiveRoomRecord>().0.clone();
        let written = published(&mut app);
        assert_eq!(written.len(), 1);
        assert!(!records_differ(&written[0], &live));
        assert!(matches!(
            app.world().resource::<PublishFeedback<RoomRecord>>().status,
            PublishStatus::Publishing { .. }
        ));
        let again = save(app.world_mut(), EditRecord::Room).expect_err("refused");
        assert!(again.contains("already in flight"), "{again}");
    }

    /// Where the editor would stop to ask a person - a saved record that
    /// could not be read on arrival - the agent does not save over it.
    #[test]
    fn a_record_that_never_loaded_is_not_saved_over() {
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        let (mut app, _) = app_as(UNRESOLVABLE, UNRESOLVABLE);
        place(app.world_mut());
        app.world_mut().insert_resource(RoomRecordRecovery {
            cause: crate::state::RecoveryCause::Unreachable,
            reason: "the fetch failed".into(),
        });

        let why = save(app.world_mut(), EditRecord::Room).expect_err("refused");

        assert!(
            why.contains("the fetch failed") && why.contains("overwrite"),
            "{why}"
        );
        assert!(published(&mut app).is_empty());
    }

    /// #2068: a save held back over another session's copy waits for one of
    /// two answers. Without a question there is nothing to answer; taking
    /// theirs writes nothing; keeping mine starts the save again.
    #[test]
    fn a_held_back_save_is_answered_in_words() {
        use crate::state::{SaveQuestion, SaveQuestionCause, SaveQuestions};
        bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::default);
        for (what, saves) in [(SaveAnswer::KeepMine, 1), (SaveAnswer::TakeTheirs, 0)] {
            let (mut app, _) = app_as(UNRESOLVABLE, UNRESOLVABLE);
            place(app.world_mut());
            let none = answer_save(app.world_mut(), EditRecord::Room, what).expect_err("none");
            assert!(none.contains("waiting for an answer"), "{none}");

            let mut theirs = app.world().resource::<StoredRoomRecord>().0.clone();
            theirs.traits.insert("Theirs".into(), vec!["sensor".into()]);
            app.world_mut().insert_resource(SaveQuestions {
                room: Some(SaveQuestion {
                    cause: SaveQuestionCause::Changed(crate::pds::ChangedElsewhere {
                        mark: Default::default(),
                        theirs: Ok(theirs.clone()),
                    }),
                    lost: Vec::new(),
                }),
                ..Default::default()
            });

            answer_save(app.world_mut(), EditRecord::Room, what).expect("answered");

            assert_eq!(published(&mut app).len(), saves, "{what:?}");
            let live = &app.world().resource::<LiveRoomRecord>().0;
            assert_eq!(!records_differ(live, &theirs), saves == 0, "{what:?}");
        }
    }

    /// A save writes its saver's own account whatever world they stand in,
    /// so a world that is not the agent's is never saved.
    #[test]
    fn a_world_that_is_not_the_agents_is_never_saved() {
        let (mut app, _) = app_in(OTHER);
        let why = save(app.world_mut(), EditRecord::Room).expect_err("refused");
        assert!(why.contains("not the agent's world"), "{why}");
    }

    /// Each save's end is one event: landing, or failing - with whether a
    /// retry can work - and a status that does not change says nothing.
    #[test]
    fn each_save_that_ends_is_one_event() {
        let log = std::sync::Arc::new(EventLog::new(16, "test".into()));
        let mut app = App::new();
        app.insert_resource(EventSink(std::sync::Arc::clone(&log)))
            .init_resource::<PublishFeedback<RoomRecord>>()
            .init_resource::<PublishFeedback<AvatarRecord>>()
            .init_resource::<PublishFeedback<InventoryRecord>>()
            .add_systems(Update, record_saves);
        let set = |app: &mut App, status: PublishStatus| {
            app.world_mut()
                .resource_mut::<PublishFeedback<RoomRecord>>()
                .status = status;
            app.update();
            app.update();
        };

        set(&mut app, PublishStatus::Publishing { since_secs: 1.0 });
        set(&mut app, PublishStatus::Success { at_secs: 2.0 });
        set(&mut app, PublishStatus::Publishing { since_secs: 3.0 });
        set(
            &mut app,
            PublishStatus::Failed {
                at_secs: 4.0,
                message: "refused".into(),
                terminal: true,
            },
        );
        app.world_mut()
            .resource_mut::<PublishFeedback<AvatarRecord>>()
            .status = PublishStatus::Success { at_secs: 5.0 };
        app.update();
        app.world_mut()
            .resource_mut::<PublishFeedback<InventoryRecord>>()
            .status = PublishStatus::Success { at_secs: 6.0 };
        app.update();

        let events: Vec<EventKind> = log
            .after(0, std::time::Duration::ZERO)
            .events
            .into_iter()
            .map(|e| e.what)
            .collect();
        assert_eq!(
            events,
            [
                EventKind::Saved {
                    record: "room".into()
                },
                EventKind::SaveFailed {
                    record: "room".into(),
                    reason: "refused".into(),
                    terminal: true
                },
                EventKind::Saved {
                    record: "avatar".into()
                },
                EventKind::Saved {
                    record: "inventory".into()
                },
            ]
        );
    }
}
