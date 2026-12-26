//! The question a save asks instead of destroying another session's work
//! (#2068).
//!
//! `ui::other_session` asks the same thing while two sessions of one account
//! stand in the same world and can hear each other. This one needs nobody
//! listening: the save itself looked at the account before it wrote
//! ([`crate::pds::save_guard`]) and found a copy this session never read.
//! Nothing has been written when it is asked, and nothing is until it is
//! answered.
//!
//! **"Keep mine" is an informed answer.** The dialog names what the other
//! copy holds that this one does not, and the answer is given to exactly
//! that copy: `stored` becomes the copy that was shown, so the save that
//! follows goes over it and over nothing newer. A third save landing in the
//! meantime asks again.
//!
//! The agent is asked in words: its `save_failed` event carries
//! [`agent_reason`], and `agent save --keep-mine` / `--take-theirs` answer
//! through [`answer`], the same function the buttons call.

use bevy::ecs::world::CommandQueue;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde::Serialize;

use crate::diagnostics::SessionLog;
use crate::diagnostics::event::{EventPayload, RecordKind};
use crate::oauth::OauthRefreshCtx;
use crate::pds::records_differ;
use crate::pds::save_guard::{THIS_BUILD, name_some};
use crate::pds::{
    AvatarRecord, ChangedElsewhere, InventoryRecord, NewerCopy, RoomRecord, SaveOutcome, SavedMark,
};
use crate::state::{
    LiveAvatarRecord, LiveInventoryRecord, LiveRoomRecord, PublishFeedback, PublishStatus,
    RoomWriteSignals, SaveQuestion, SaveQuestionCause, SaveQuestions, StoredAvatarRecord,
    StoredInventoryRecord, StoredRoomRecord,
};
use crate::ui::other_session::Choice;

/// How a save held back over another session's copy begins its reason. The
/// agent's events key on it ([`agent_reason`]).
const SAVED_ELSEWHERE: &str = "Not saved: ";

/// How many things a sentence names before it counts the rest.
const NAMED: usize = 6;

/// The noun a record goes by.
fn noun(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Room => "world",
        RecordKind::Avatar => "avatar",
        RecordKind::Inventory => "inventory",
    }
}

// ---------------------------------------------------------------------------
// What the other copy holds that this one does not
// ---------------------------------------------------------------------------

/// Whether `theirs` was changed by the other session and would go missing if
/// `mine` were saved: neither what this session started from nor what it
/// holds now.
fn theirs_alone<T: Serialize>(stored: &T, mine: &T, theirs: &T) -> bool {
    records_differ(stored, theirs) && records_differ(mine, theirs)
}

/// What saving `mine` would remove from the world `theirs`, in words.
/// `stored` is what this session started from: a thing the owner changed or
/// deleted HERE and nobody touched there is no loss, it is the edit.
pub(crate) fn lost_from_world(
    stored: &RoomRecord,
    mine: &RoomRecord,
    theirs: &RoomRecord,
) -> Vec<String> {
    let mut names: Vec<&String> = theirs.generators.keys().collect();
    names.sort();
    let mut lost = Vec::new();
    for name in names {
        let was = stored.generators.get(name);
        if theirs_alone(
            &was,
            &mine.generators.get(name),
            &theirs.generators.get(name),
        ) {
            lost.push(match was {
                Some(_) => format!("the changes to \"{name}\""),
                None => format!("\"{name}\""),
            });
        }
    }
    // Placements have no names and no keys: count the ones neither copy here
    // has, each as often as it stands there.
    let wire = |record: &RoomRecord| -> Vec<String> {
        record
            .placements
            .iter()
            .filter_map(|placement| serde_json::to_value(placement).ok())
            .map(|value| value.to_string())
            .collect()
    };
    let mut here = std::collections::HashMap::new();
    for placement in wire(mine) {
        *here.entry(placement).or_insert(0usize) += 1;
    }
    let mut started = std::collections::HashMap::new();
    for placement in wire(stored) {
        *started.entry(placement).or_insert(0usize) += 1;
    }
    let mut gone = 0usize;
    for placement in wire(theirs) {
        let known = [&mut here, &mut started].into_iter().any(|seen| {
            seen.get_mut(&placement)
                .filter(|left| **left > 0)
                .map(|left| *left -= 1)
                .is_some()
        });
        gone += usize::from(!known);
    }
    if gone > 0 {
        lost.push(format!(
            "{gone} placed {}",
            crate::text::plural(gone, "thing", "things")
        ));
    }
    let settings = [
        (
            "the sky, light, weather and water settings",
            theirs_alone(&stored.environment, &mine.environment, &theirs.environment),
        ),
        (
            "the traits given to things",
            theirs_alone(&stored.traits, &mine.traits, &theirs.traits),
        ),
        (
            "the effects of touching things",
            theirs_alone(
                &stored.contact_effects,
                &mine.contact_effects,
                &theirs.contact_effects,
            ),
        ),
        (
            "the place where visitors arrive",
            theirs_alone(
                &stored.default_landing,
                &mine.default_landing,
                &theirs.default_landing,
            ),
        ),
        (
            "the piece of the real map",
            theirs_alone(&stored.geo_source, &mine.geo_source, &theirs.geo_source),
        ),
        (
            "the world's name and banner",
            theirs_alone(&stored.identity, &mine.identity, &theirs.identity),
        ),
    ];
    lost.extend(
        settings
            .into_iter()
            .filter(|(_, gone)| *gone)
            .map(|(what, _)| what.to_owned()),
    );
    lost
}

/// What saving `mine` would remove from the avatar `theirs`, in words.
pub(crate) fn lost_from_avatar(
    stored: &AvatarRecord,
    mine: &AvatarRecord,
    theirs: &AvatarRecord,
) -> Vec<String> {
    let resolved = |record: &AvatarRecord| {
        record
            .body
            .rigged_ref()
            .and_then(|rig| rig.resolved.as_ref())
            .map(|resolved| (resolved.body.clone(), resolved.attachments.clone()))
    };
    let (was, now, there) = (resolved(stored), resolved(mine), resolved(theirs));
    let mut lost = Vec::new();
    let body = |of: &Option<(crate::pds::EngineAvatarRecord, _)>| {
        of.as_ref()
            .and_then(|(body, _): &(_, Vec<_>)| serde_json::to_value(body).ok())
    };
    // A generator body is in the record itself, a rigged one beside it.
    if theirs_alone(&stored.body, &mine.body, &theirs.body)
        || theirs_alone(&body(&was), &body(&now), &body(&there))
    {
        lost.push(String::from("the body"));
    }
    let worn = |of: &Option<(_, Vec<crate::pds::avatar::body::ResolvedAttachment>)>, rkey: &str| {
        of.as_ref()
            .and_then(|(_, worn)| worn.iter().find(|item| item.rkey == rkey))
            .and_then(|item| serde_json::to_value(&item.record).ok())
    };
    for item in there.iter().flat_map(|(_, worn)| worn) {
        let rkey = item.rkey.as_str();
        if theirs_alone(&worn(&was, rkey), &worn(&now, rkey), &worn(&there, rkey)) {
            lost.push(match &item.record.source {
                Some(name) => format!("the worn \"{name}\""),
                None => String::from("a worn thing"),
            });
        }
    }
    if theirs_alone(&stored.locomotion, &mine.locomotion, &theirs.locomotion)
        || theirs_alone(&stored.gait, &mine.gait, &theirs.gait)
    {
        lost.push(String::from("how it moves"));
    }
    lost
}

/// The names of the contested inventory items: every one of them differs.
pub(crate) fn lost_from_inventory(theirs: &InventoryRecord) -> Vec<String> {
    let mut names: Vec<String> = theirs.names().map(|name| format!("\"{name}\"")).collect();
    names.sort();
    names
}

// ---------------------------------------------------------------------------
// Holding a save back
// ---------------------------------------------------------------------------

/// What a save that landed brings: its mark, and what it left to take up.
pub(crate) type Landed<R> = (SavedMark, Option<Box<R>>);

/// Sort a save's outcome into landed and held back, the latter as the
/// question it raises. `lost` says what saving this session's copy would
/// have removed from the copy that was found.
pub(crate) fn sort_out<R>(
    outcome: SaveOutcome<R>,
    lost: impl FnOnce(&R) -> Vec<String>,
) -> Result<Landed<R>, Box<SaveQuestion<R>>> {
    match outcome {
        SaveOutcome::Landed { mark, adopted } => Ok((mark, adopted)),
        SaveOutcome::Changed(changed) => Err(Box::new(SaveQuestion {
            lost: changed.theirs.as_ref().map(lost).unwrap_or_default(),
            cause: SaveQuestionCause::Changed(*changed),
        })),
        SaveOutcome::Newer(newer) => Err(Box::new(SaveQuestion {
            cause: SaveQuestionCause::Newer(newer),
            lost: Vec::new(),
        })),
    }
}

/// What a held-back save hands to [`hold`].
pub(crate) struct Held<'a, R: Send + Sync + 'static> {
    pub kind: RecordKind,
    pub did: String,
    pub now: f64,
    pub session_log: &'a mut SessionLog,
    pub feedback: &'a mut PublishFeedback<R>,
}

/// A save found another session's copy, or a newer build's: put the question
/// and say on the status line why nothing was saved. No toast and no window
/// thrown open, as a failure gets - the dialog is in front of the person.
pub(crate) fn hold<R: Send + Sync + 'static>(
    commands: &mut Commands,
    question: Box<SaveQuestion<R>>,
    held: Held<'_, R>,
    put: impl FnOnce(&mut SaveQuestions, SaveQuestion<R>) + Send + 'static,
) {
    let message = sentence(held.kind, &question);
    warn!("{message}");
    held.session_log.warn(
        held.now,
        EventPayload::RecordWriteFailed {
            record: held.kind,
            did: held.did,
            reason: message.clone(),
        },
    );
    held.feedback.status = PublishStatus::Failed {
        at_secs: held.now,
        message,
        terminal: false,
    };
    commands.queue(move |world: &mut World| {
        put(
            &mut world.get_resource_or_init::<SaveQuestions>(),
            *question,
        );
    });
}

/// Why nothing was saved, whole: for the status line, the session log and
/// the agent's event.
fn sentence<R: Send + Sync + 'static>(kind: RecordKind, question: &SaveQuestion<R>) -> String {
    let noun = noun(kind);
    match &question.cause {
        SaveQuestionCause::Changed(ChangedElsewhere { theirs: Ok(_), .. }) => format!(
            "{SAVED_ELSEWHERE}another session saved this {noun} since it was opened here. {}",
            loss_line(kind, &question.lost)
        ),
        SaveQuestionCause::Changed(ChangedElsewhere {
            theirs: Err(reason),
            ..
        }) => format!(
            "{SAVED_ELSEWHERE}another session saved this {noun} since it was opened here, and \
             that copy can't be read by this version ({reason}). Saving yours would replace it."
        ),
        SaveQuestionCause::Newer(newer) => format!(
            "{SAVED_ELSEWHERE}this {noun} was last saved by Overlands {}, and this is \
             {THIS_BUILD}. Saving from here would drop what this version does not know: {}.",
            newer.version,
            newer.named()
        ),
    }
}

/// What keeping this session's copy costs, in one sentence.
fn loss_line(kind: RecordKind, lost: &[String]) -> String {
    match (kind, lost.is_empty()) {
        (RecordKind::Inventory, _) => format!(
            "Changed there and here: {}. Keeping yours replaces theirs.",
            name_some(lost, NAMED)
        ),
        (_, true) => String::from("Keeping yours would lose nothing that was added there."),
        (_, false) => format!(
            "Keeping yours removes what was added there: {}.",
            name_some(lost, NAMED)
        ),
    }
}

/// A failed save's reason as the agent reads it: a held-back one with what
/// to do about it, any other as it stands.
#[cfg(any(unix, test))] // the agent's, and so is its module
pub(crate) fn agent_reason(record: &str, message: &str) -> String {
    if !message.starts_with(SAVED_ELSEWHERE) {
        return message.to_owned();
    }
    format!(
        "{message} Nothing was written. `agent save {record} --take-theirs` drops the unsaved \
         edits here and takes the saved copy; `agent save {record} --keep-mine` saves over it. \
         Ask the admin before either, unless the work that goes is your own."
    )
}

// ---------------------------------------------------------------------------
// Answering
// ---------------------------------------------------------------------------

/// Apply `choice` to the open question about `kind` and take it off the
/// table; the text says what happened. Keeping mine makes the copy that was
/// shown the one the next save goes over; the caller starts that save.
/// `Err` when there is no such question, or no copy to take.
pub(crate) fn answer(
    world: &mut World,
    kind: RecordKind,
    choice: Choice,
) -> Result<&'static str, String> {
    let none = || format!("no save of the {} is waiting for an answer", noun(kind));
    let mut questions = world.remove_resource::<SaveQuestions>().ok_or_else(none)?;
    let done = match kind {
        RecordKind::Room => questions
            .room
            .take()
            .ok_or_else(none)
            .and_then(|question| answer_room(world, question, choice)),
        RecordKind::Avatar => questions
            .avatar
            .take()
            .ok_or_else(none)
            .and_then(|question| answer_avatar(world, question, choice)),
        RecordKind::Inventory => questions
            .inventory
            .take()
            .ok_or_else(none)
            .and_then(|question| answer_inventory(world, question, choice)),
    };
    if !questions.is_empty() {
        world.insert_resource(questions);
    }
    done
}

const KEPT: &str = "Saving your copy over the other one.";
const NEWER_KEPT: &str = "Saving without what this version does not know.";
const TOOK: &str = "Took the copy saved in the other session. Your unsaved edits here are gone.";

/// Why the other copy cannot be taken.
fn nothing_to_take(reason: &str) -> String {
    format!(
        "the other copy can't be taken here ({reason}): open it in an up to date version of \
         Overlands"
    )
}

/// What a newer build's copy answers to "take theirs": it is what this
/// session already started from.
const NOTHING_NEWER_TO_TAKE: &str = "this session already holds that copy as far as it can read \
     it; update Overlands (in a browser, reload the page) and make the edit there";

fn answer_room(
    world: &mut World,
    question: SaveQuestion<RoomRecord>,
    choice: Choice,
) -> Result<&'static str, String> {
    if !world.contains_resource::<LiveRoomRecord>()
        || !world.contains_resource::<StoredRoomRecord>()
    {
        return Err("no world is loaded".into());
    }
    match (question.cause, choice) {
        (SaveQuestionCause::Newer(_), Choice::KeepMine) => {
            world
                .resource_mut::<StoredRoomRecord>()
                .0
                .saved
                .accept_loss();
            Ok(NEWER_KEPT)
        }
        (SaveQuestionCause::Newer(_), Choice::TakeTheirs) => Err(NOTHING_NEWER_TO_TAKE.into()),
        (SaveQuestionCause::Changed(changed), Choice::KeepMine) => {
            let mut stored = world.resource_mut::<StoredRoomRecord>();
            match changed.theirs {
                Ok(theirs) => stored.0 = theirs,
                Err(_) => stored.0.saved = changed.mark,
            }
            Ok(KEPT)
        }
        (SaveQuestionCause::Changed(changed), Choice::TakeTheirs) => {
            let theirs = changed.theirs.map_err(|reason| nothing_to_take(&reason))?;
            world.resource_mut::<StoredRoomRecord>().0 = theirs.clone();
            world.resource_mut::<LiveRoomRecord>().0 = theirs;
            // A wholesale foreign write: the undo history cannot walk back
            // across the other session's (#862).
            if let Some(mut signals) = world.get_resource_mut::<RoomWriteSignals>() {
                signals.foreign = true;
            }
            settle::<RoomRecord>(world);
            Ok(TOOK)
        }
    }
}

fn answer_avatar(
    world: &mut World,
    question: SaveQuestion<AvatarRecord>,
    choice: Choice,
) -> Result<&'static str, String> {
    if !world.contains_resource::<LiveAvatarRecord>()
        || !world.contains_resource::<StoredAvatarRecord>()
    {
        return Err("no avatar is loaded".into());
    }
    match (question.cause, choice) {
        (SaveQuestionCause::Newer(_), Choice::KeepMine) => {
            world
                .resource_mut::<StoredAvatarRecord>()
                .0
                .saved
                .accept_loss();
            Ok(NEWER_KEPT)
        }
        (SaveQuestionCause::Newer(_), Choice::TakeTheirs) => Err(NOTHING_NEWER_TO_TAKE.into()),
        (SaveQuestionCause::Changed(changed), Choice::KeepMine) => {
            let mut stored = world.resource_mut::<StoredAvatarRecord>();
            match changed.theirs {
                Ok(theirs) => stored.0 = theirs,
                Err(_) => stored.0.saved = changed.mark,
            }
            Ok(KEPT)
        }
        (SaveQuestionCause::Changed(changed), Choice::TakeTheirs) => {
            let theirs = changed.theirs.map_err(|reason| nothing_to_take(&reason))?;
            world.resource_mut::<StoredAvatarRecord>().0 = theirs.clone();
            world.resource_mut::<LiveAvatarRecord>().0 = theirs;
            if let Some(mut labels) = world.get_resource_mut::<crate::ui::undo::PendingUndoLabels>()
            {
                labels.set_avatar("take the other session's copy");
            }
            settle::<AvatarRecord>(world);
            Ok(TOOK)
        }
    }
}

fn answer_inventory(
    world: &mut World,
    question: SaveQuestion<InventoryRecord>,
    choice: Choice,
) -> Result<&'static str, String> {
    if !world.contains_resource::<LiveInventoryRecord>()
        || !world.contains_resource::<StoredInventoryRecord>()
    {
        return Err("no inventory is loaded".into());
    }
    match (question.cause, choice) {
        (SaveQuestionCause::Newer(_), Choice::KeepMine) => {
            world
                .resource_mut::<StoredInventoryRecord>()
                .0
                .saved
                .accept_loss();
            Ok(NEWER_KEPT)
        }
        (SaveQuestionCause::Newer(_), Choice::TakeTheirs) => Err(NOTHING_NEWER_TO_TAKE.into()),
        (SaveQuestionCause::Changed(changed), choice) => {
            let theirs = changed.theirs.map_err(|reason| nothing_to_take(&reason))?;
            let names: Vec<String> = theirs.names().cloned().collect();
            // `stored` holds theirs either way: it is what the account has.
            let mut stored = world.resource_mut::<StoredInventoryRecord>();
            for name in &names {
                stored.0.adopt(&theirs, name);
            }
            if choice == Choice::KeepMine {
                return Ok(KEPT);
            }
            let mut live = world.resource_mut::<LiveInventoryRecord>();
            for name in &names {
                live.0.adopt(&theirs, name);
            }
            settle::<InventoryRecord>(world);
            Ok("Took the other session's copy of those items.")
        }
    }
}

/// The held-back save is over and its reason with it.
fn settle<R: Send + Sync + 'static>(world: &mut World) {
    if let Some(mut feedback) = world.get_resource_mut::<PublishFeedback<R>>() {
        feedback.status = PublishStatus::Idle;
    }
}

/// Start the save an answer asked for, as the Save button does. Quietly
/// nothing without a session, as the button is not there either.
pub(crate) fn save_again(world: &mut World, kind: RecordKind) {
    let now = world.resource::<Time>().elapsed_secs_f64();
    let mut queue = CommandQueue::default();
    {
        let (Some(session), Some(refresh)) = (
            world.get_resource::<AtprotoSession>(),
            world.get_resource::<OauthRefreshCtx>(),
        ) else {
            return;
        };
        let mut commands = Commands::new(&mut queue, world);
        match kind {
            RecordKind::Room => {
                let (Some(live), Some(stored), Some(room)) = (
                    world.get_resource::<LiveRoomRecord>(),
                    world.get_resource::<StoredRoomRecord>(),
                    world.get_resource::<crate::state::CurrentRoomDid>(),
                ) else {
                    return;
                };
                crate::ui::room::spawn_room_publish_task(
                    &mut commands,
                    session,
                    refresh,
                    live.0.clone(),
                    stored.0.saved.clone(),
                    room.0.clone(),
                    now,
                );
            }
            RecordKind::Avatar => {
                let (Some(live), Some(stored)) = (
                    world.get_resource::<LiveAvatarRecord>(),
                    world.get_resource::<StoredAvatarRecord>(),
                ) else {
                    return;
                };
                crate::ui::avatar::spawn_publish_avatar_task(
                    &mut commands,
                    session,
                    refresh,
                    live.0.clone(),
                    Some(&stored.0),
                    now,
                );
            }
            RecordKind::Inventory => {
                let (Some(live), Some(stored)) = (
                    world.get_resource::<LiveInventoryRecord>(),
                    world.get_resource::<StoredInventoryRecord>(),
                ) else {
                    return;
                };
                crate::ui::inventory::spawn_publish_inventory_task(
                    &mut commands,
                    session,
                    refresh,
                    live.0.clone(),
                    stored.0.clone(),
                    now,
                );
            }
        }
    }
    queue.apply(world);
    let publishing = PublishStatus::Publishing { since_secs: now };
    match kind {
        RecordKind::Room => {
            world.resource_mut::<PublishFeedback<RoomRecord>>().status = publishing;
        }
        RecordKind::Avatar => {
            world.resource_mut::<PublishFeedback<AvatarRecord>>().status = publishing;
        }
        RecordKind::Inventory => {
            world
                .resource_mut::<PublishFeedback<InventoryRecord>>()
                .status = publishing;
        }
    }
}

// ---------------------------------------------------------------------------
// The dialog
// ---------------------------------------------------------------------------

/// A click in the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Click {
    Answer(Choice),
    /// Leave everything as it is; Save asks again.
    Later,
}

/// What the dialog says and offers for one question.
struct Wording {
    heading: String,
    body: Vec<String>,
    keep: &'static str,
    /// Whether keeping mine destroys something, for the button's colour.
    keep_loses: bool,
    take: Option<&'static str>,
}

fn wording<R: Send + Sync + 'static>(kind: RecordKind, question: &SaveQuestion<R>) -> Wording {
    let noun = noun(kind);
    match &question.cause {
        SaveQuestionCause::Newer(NewerCopy { version, .. }) => Wording {
            heading: format!("Your {noun} was saved by a newer version"),
            body: vec![
                format!(
                    "Overlands {version} saved it, and this is {THIS_BUILD}. Nothing has been \
                     saved from here. Saving would drop what this version does not know:"
                ),
                match &question.cause {
                    SaveQuestionCause::Newer(newer) => newer.named(),
                    SaveQuestionCause::Changed(_) => String::new(),
                },
                String::from(
                    "Better: update first - in a browser, reload the page - and make your \
                     change there. Reloading drops the unsaved edits here.",
                ),
            ],
            keep: "Save anyway",
            keep_loses: true,
            take: None,
        },
        SaveQuestionCause::Changed(changed) => {
            let mut body = vec![format!(
                "Since you opened it here, your {noun} was saved somewhere else - in another \
                 tab or on another computer. Nothing has been saved from here. Which copy do \
                 you want to keep?"
            )];
            match &changed.theirs {
                Ok(_) => {
                    body.push(loss_line(kind, &question.lost));
                    body.push(String::from(match kind {
                        RecordKind::Inventory => {
                            "Taking theirs drops your unsaved changes to these items and \
                             saves the rest."
                        }
                        _ => "Taking theirs drops your unsaved edits here.",
                    }));
                }
                Err(reason) => body.push(format!(
                    "That copy can't be shown here ({reason}). Keeping yours replaces it."
                )),
            }
            Wording {
                heading: format!("Your {noun} was saved in another session"),
                body,
                keep: "Keep mine",
                keep_loses: !question.lost.is_empty() || changed.theirs.is_err(),
                take: changed.theirs.is_ok().then_some("Take theirs"),
            }
        }
    }
}

/// Draw the first open question. Runs while [`SaveQuestions`] exists (see
/// the registration in `crate::run`), never in the agent's daemon, which is
/// asked in words.
pub fn save_question_ui(
    mut contexts: EguiContexts,
    mut commands: Commands,
    questions: Res<SaveQuestions>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let (kind, wording) = if let Some(question) = &questions.room {
        (RecordKind::Room, wording(RecordKind::Room, question))
    } else if let Some(question) = &questions.avatar {
        (RecordKind::Avatar, wording(RecordKind::Avatar, question))
    } else if let Some(question) = &questions.inventory {
        (
            RecordKind::Inventory,
            wording(RecordKind::Inventory, question),
        )
    } else {
        commands.remove_resource::<SaveQuestions>();
        return;
    };
    crate::ui::confirm::note_modal_open(ctx);
    let mut click = None;
    let modal = egui::Modal::new(egui::Id::new("save-question")).show(ctx, |ui| {
        let theme = crate::ui::theme::current(ui.ctx());
        ui.set_max_width(460.0);
        ui.heading(&wording.heading);
        for line in &wording.body {
            ui.add_space(4.0);
            ui.label(line);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            // The one answer that changes nothing is first and plain; the
            // two that drop something are apart from it.
            if ui
                .button("Decide later")
                .on_hover_text("Saves nothing and changes nothing. Save asks again.")
                .clicked()
            {
                click = Some(Click::Later);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(take) = wording.take
                    && ui
                        .add(crate::ui::confirm::danger_button(take, &theme))
                        .clicked()
                {
                    click = Some(Click::Answer(Choice::TakeTheirs));
                }
                let keep = if wording.keep_loses {
                    crate::ui::confirm::danger_button(wording.keep, &theme)
                } else {
                    egui::Button::new(wording.keep)
                };
                if ui.add(keep).clicked() {
                    click = Some(Click::Answer(Choice::KeepMine));
                }
            });
        });
    });
    if modal.should_close() && click.is_none() {
        click = Some(Click::Later);
    }
    match click {
        None => {}
        Some(Click::Later) => commands.queue(move |world: &mut World| {
            if let Some(mut questions) = world.get_resource_mut::<SaveQuestions>() {
                questions.drop_one(kind);
            }
        }),
        Some(Click::Answer(choice)) => {
            commands.queue(move |world: &mut World| apply(world, kind, choice));
        }
    }
}

/// An answer given in the dialog: applied, said, and followed by the save
/// the person asked for in the first place - after "take theirs" only where
/// something of theirs is left to save, the inventory's other items.
fn apply(world: &mut World, kind: RecordKind, choice: Choice) {
    let now = world.resource::<Time>().elapsed_secs_f64();
    let said = answer(world, kind, choice);
    if let Some(mut toasts) = world.get_resource_mut::<crate::notify::Toasts>() {
        match &said {
            Ok(text) => toasts.info(*text, now),
            Err(reason) => toasts.warn(reason.clone(), now),
        };
    }
    let more_to_save = kind == RecordKind::Inventory
        && world
            .get_resource::<LiveInventoryRecord>()
            .zip(world.get_resource::<StoredInventoryRecord>())
            .is_some_and(|(live, stored)| records_differ(&live.0, &stored.0));
    if said.is_ok() && (choice == Choice::KeepMine || more_to_save) {
        save_again(world, kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::save_guard::RecordMark;
    use crate::pds::{Generator, GeneratorKind, Placement};

    fn world_of(names: &[&str]) -> RoomRecord {
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:savequestion");
        for name in names {
            record.generators.insert(
                (*name).to_owned(),
                Generator::from_kind(GeneratorKind::default_primitive_for_tag("Cuboid").unwrap()),
            );
        }
        record
    }

    fn mark(cid: &str) -> SavedMark {
        let mut mark = SavedMark::default();
        mark.note("self".into(), RecordMark::of_cid(Some(cid.to_owned())));
        mark
    }

    fn found(theirs: RoomRecord) -> SaveOutcome<RoomRecord> {
        SaveOutcome::Changed(Box::new(ChangedElsewhere {
            mark: mark("theirs"),
            theirs: Ok(theirs),
        }))
    }

    /// An app holding `live` over `stored`, with the question a save of it
    /// raises on finding `theirs`.
    fn asked(stored: &RoomRecord, live: &RoomRecord, theirs: &RoomRecord) -> World {
        let mut world = World::new();
        let question = sort_out(found(theirs.clone()), |theirs| {
            lost_from_world(stored, live, theirs)
        })
        .expect_err("held back");
        world.insert_resource(StoredRoomRecord(stored.clone()));
        world.insert_resource(LiveRoomRecord(live.clone()));
        world.init_resource::<PublishFeedback<RoomRecord>>();
        world.init_resource::<RoomWriteSignals>();
        world.insert_resource(SaveQuestions {
            room: Some(*question),
            ..Default::default()
        });
        world
    }

    /// What is lost is what the OTHER session did: a thing deleted here and
    /// untouched there is the edit, not a loss, and so is one changed here.
    #[test]
    fn only_the_other_sessions_work_counts_as_lost() {
        let stored = world_of(&["Fountain", "Bench", "Gate"]);
        let mut live = stored.clone();
        live.generators.remove("Bench");
        let mut theirs = stored.clone();
        assert!(lost_from_world(&stored, &live, &theirs).is_empty());

        theirs
            .generators
            .insert("Tower".into(), stored.generators["Gate"].clone());
        theirs.generators.insert(
            "Fountain".into(),
            Generator::from_kind(GeneratorKind::default_primitive_for_tag("Sphere").unwrap()),
        );
        theirs.placements.push(Placement::Absolute {
            generator_ref: "Tower".into(),
            transform: Default::default(),
            snap_to_terrain: true,
            avoid_water: false,
            avoid_water_clearance: Default::default(),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
        let lost = lost_from_world(&stored, &live, &theirs);
        assert_eq!(
            lost,
            ["the changes to \"Fountain\"", "\"Tower\"", "1 placed thing"]
        );
    }

    /// The sentence names the loss, and the dialog colours the button by it.
    #[test]
    fn the_question_says_what_keeping_mine_removes() {
        let stored = world_of(&["Fountain"]);
        let question = sort_out(found(world_of(&["Fountain", "Tower"])), |theirs| {
            lost_from_world(&stored, &stored, theirs)
        })
        .expect_err("held back");
        let said = sentence(RecordKind::Room, &question);
        assert!(said.starts_with(SAVED_ELSEWHERE), "{said}");
        assert!(said.contains("\"Tower\""), "{said}");
        let shown = wording(RecordKind::Room, &question);
        assert!(shown.keep_loses);
        assert_eq!(shown.take, Some("Take theirs"));
        assert!(shown.body.iter().any(|line| line.contains("\"Tower\"")));

        let agent = agent_reason("room", &said);
        assert!(agent.contains("agent save room --take-theirs"), "{agent}");
        assert!(agent.contains("agent save room --keep-mine"), "{agent}");
        assert_eq!(
            agent_reason("room", "the server is down"),
            "the server is down"
        );
    }

    /// Keeping mine moves only what the next save is compared against: the
    /// edits stay, and the copy that was shown is the one it goes over.
    #[test]
    fn keeping_mine_goes_over_the_copy_that_was_shown() {
        let stored = world_of(&["Fountain"]);
        let live = world_of(&["Fountain", "Mine"]);
        let mut theirs = world_of(&["Fountain", "Theirs"]);
        theirs.saved = mark("theirs");
        let mut world = asked(&stored, &live, &theirs);

        answer(&mut world, RecordKind::Room, Choice::KeepMine).expect("answered");

        assert!(!records_differ(
            &world.resource::<LiveRoomRecord>().0,
            &live
        ));
        let stored = &world.resource::<StoredRoomRecord>().0;
        assert!(stored.generators.contains_key("Theirs"));
        assert!(!world.resource::<RoomWriteSignals>().foreign);
        assert!(!world.contains_resource::<SaveQuestions>());
        let again = answer(&mut world, RecordKind::Room, Choice::KeepMine);
        assert!(again.is_err(), "one question, one answer");
    }

    /// Taking theirs leaves nothing unsaved and no history that could walk
    /// back across the other session's work.
    #[test]
    fn taking_theirs_replaces_both_copies() {
        let theirs = world_of(&["Fountain", "Theirs"]);
        let mut world = asked(
            &world_of(&["Fountain"]),
            &world_of(&["Fountain", "Mine"]),
            &theirs,
        );
        world.resource_mut::<PublishFeedback<RoomRecord>>().status = PublishStatus::Failed {
            at_secs: 1.0,
            message: "held back".into(),
            terminal: false,
        };

        answer(&mut world, RecordKind::Room, Choice::TakeTheirs).expect("answered");

        assert!(!records_differ(
            &world.resource::<LiveRoomRecord>().0,
            &theirs
        ));
        assert!(!records_differ(
            &world.resource::<StoredRoomRecord>().0,
            &theirs
        ));
        assert!(world.resource::<RoomWriteSignals>().foreign);
        assert_eq!(
            world.resource::<PublishFeedback<RoomRecord>>().status,
            PublishStatus::Idle
        );
    }

    /// A copy a newer version wrote is no other copy to take; saving
    /// anyway is the only answer, and it is remembered for that save.
    #[test]
    fn a_newer_versions_copy_is_asked_about_and_not_taken() {
        let mine = world_of(&["Fountain"]);
        for (choice, goes) in [(Choice::KeepMine, true), (Choice::TakeTheirs, false)] {
            let mut world = asked(&mine, &mine, &mine);
            world.resource_mut::<SaveQuestions>().room = Some(
                *sort_out(
                    SaveOutcome::<RoomRecord>::Newer(NewerCopy {
                        version: "99.0.0".into(),
                        fields: vec!["weather".into()],
                    }),
                    |_| Vec::new(),
                )
                .expect_err("held back"),
            );
            let shown = wording(
                RecordKind::Room,
                world.resource::<SaveQuestions>().room.as_ref().unwrap(),
            );
            assert_eq!((shown.keep, shown.take), ("Save anyway", None));
            assert_eq!(answer(&mut world, RecordKind::Room, choice).is_ok(), goes);
            assert_eq!(
                world.resource::<StoredRoomRecord>().0.saved.accepts_loss(),
                goes
            );
        }
    }
}
