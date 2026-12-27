//! Putting on one of the figures, and the way back.
//!
//! What is tried on is made beside the frames and then takes the place of the
//! avatar that is worn, in one step of the Avatar editor's undo and unsaved, as
//! an avatar from the inventory does. What its owner made themselves comes
//! along where that is asked for: what a person or an animal wears, which is
//! never rolled, and the parts somebody put on a craft, which are told from its
//! own by holding it against the craft its recipe says. Undo has the avatar
//! from before the first one back, whole.

use std::sync::Arc;

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task};

use super::{Candidate, NewAvatar};
use crate::pds::avatar::EngineAvatarRecord;
use crate::pds::avatar::body::AvatarBody;
use crate::pds::{AvatarRecord, Generator};
use crate::seeded::{AvatarKind, AvatarRecipe};
use crate::state::{LiveAvatarRecord, LocalSettings};
use crate::ui::undo::PendingUndoLabels;

/// How many avatars worn from the window it knows again, and how many of them
/// the next day: to know a craft again she is made once, and all of these are
/// while the window opens.
const REMEMBERED: usize = 12;
const NEXT_DAY: usize = 3;

/// What the window or its bar asked for.
#[derive(Clone)]
pub(super) enum Ask {
    /// Put it on: to try it, or for good.
    Wear {
        candidate: Candidate,
        name: String,
        for_good: bool,
    },
    /// Have the avatar back that was worn before.
    Undo,
}

/// An avatar being made.
struct Making {
    task: Task<Made>,
    candidate: Candidate,
    name: String,
    for_good: bool,
    before: Before,
}

/// An avatar as it is put on, and as its recipe alone makes it.
pub(super) struct Made {
    pub record: AvatarRecord,
    pub bare: Arc<AvatarRecord>,
}

/// What was worn before.
#[derive(Clone)]
struct Before {
    record: Box<AvatarRecord>,
    /// Whether what its owner made came along from it.
    kept: bool,
    mine: Mine,
}

struct Trying {
    name: String,
    before: Before,
}

#[derive(Default)]
pub(super) struct Wearing {
    making: Option<Making>,
    trying: Option<Trying>,
}

impl Wearing {
    /// The name of the avatar being made, while one is.
    pub fn making(&self) -> Option<&str> {
        self.making.as_ref().map(|making| making.name.as_str())
    }

    /// The name of the one that is tried on.
    pub fn trying(&self) -> Option<&str> {
        self.trying.as_ref().map(|trying| trying.name.as_str())
    }

    /// It is theirs from now on: there is no way back but the editor's undo.
    pub fn keep(&mut self) {
        self.trying = None;
    }
}

/// How much of what is worn its owner made, and what can be told of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum Mine {
    /// So many things a person or an animal wears.
    Held(usize),
    /// So many parts put on a craft, and whether her own were changed as well.
    Parts { added: usize, changed: bool },
    /// A craft that says nothing of what she was rolled from.
    #[default]
    Unknown,
}

impl Mine {
    /// Whether it is of the sort that goes on `made`: a hat on a head, a lamp
    /// on a boat.
    pub fn goes_on(&self, made: &Candidate) -> bool {
        match self {
            Self::Held(_) => made.has_a_face(),
            Self::Parts { .. } => !made.has_a_face(),
            Self::Unknown => false,
        }
    }
}

impl NewAvatar {
    /// What of their own would go along to `made`, or stay behind: of what is
    /// worn, or of the first avatar where another sort is tried on now.
    pub(super) fn mine_for(&self, made: &Candidate) -> &Mine {
        let now = &self.worn.mine;
        let first = self.wear.trying.as_ref().map(|trying| &trying.before.mine);
        first
            .filter(|first| !now.goes_on(made) && first.goes_on(made))
            .unwrap_or(now)
    }
}

/// The avatar its owner wears, as far as the window asks.
#[derive(Default)]
pub(super) struct Worn {
    /// Which of the figures it is.
    pub candidate: Option<Candidate>,
    pub mine: Mine,
    read: Option<bevy::ecs::change_detection::Tick>,
    /// The avatars that were made here, and the one the account draws, as they
    /// were made: a record does not say its recipe, so it is held against them.
    known: Vec<(AvatarRecipe, Arc<AvatarRecord>)>,
    /// What was put on last on another day.
    before: Vec<AvatarRecipe>,
}

impl Worn {
    /// Take in the recipes `settings` have of other days.
    pub fn remember(&mut self, settings: &LocalSettings) {
        let lines = settings.avatar_recipes.iter().rev();
        let read = lines.filter_map(|line| AvatarRecipe::read(line).ok());
        self.before = read.take(NEXT_DAY).collect();
    }

    /// Read `record`, somebody's whose account draws `salt`.
    pub fn read(&mut self, record: &AvatarRecord, salt: u64) {
        let named = self.named(record, salt);
        self.mine = match (&record.body, &named) {
            (AvatarBody::Rigged(rigged), _) => Mine::Held(rigged.attachments.len()),
            (_, Some((_, original))) => added(record, original),
            _ => Mine::Unknown,
        };
        let recipe = named
            .filter(|_| !matches!(self.mine, Mine::Parts { changed: true, .. }))
            .map(|(recipe, _)| recipe);
        let candidate = match recipe {
            Some(recipe) => Candidate::Rolled(recipe),
            None => Candidate::own(record),
        };
        self.candidate = Some(candidate);
    }

    /// The recipe `record` was made from, and the avatar as it was made.
    fn named(
        &mut self,
        record: &AvatarRecord,
        salt: u64,
    ) -> Option<(AvatarRecipe, Arc<AvatarRecord>)> {
        let known = |known: &Self| {
            let all = known.known.iter().rev();
            all.filter_map(|one| Some((unlike(record, &one.1)?, one)))
                .min_by_key(|(unlike, _)| *unlike)
                .map(|(unlike, one)| (unlike, one.clone()))
        };
        if let Some((0, known)) = known(self) {
            return Some(known);
        }
        // Those of other days, the account's own, and the one a body's number
        // draws: made once each, until one is it to the last part.
        let own = AvatarRecipe::for_seed(salt);
        let of_the_body = resolved(record).map(|body| AvatarRecipe::for_seed(body.seed as u64));
        let others = [Some(own), of_the_body].into_iter().flatten();
        let all: Vec<AvatarRecipe> = self.before.iter().copied().chain(others).collect();
        for recipe in all {
            let is_craft = matches!(recipe.kind, AvatarKind::Craft(_));
            if is_craft == record.body.visuals().is_some()
                && !self.known.iter().any(|(known, _)| *known == recipe)
            {
                let made = crate::vehicles::avatar_for_recipe(&recipe);
                self.know(recipe, Arc::new(made));
                if let Some((0, known)) = known(self) {
                    return Some(known);
                }
            }
        }
        known(self).map(|(_, known)| known)
    }

    pub(super) fn know(&mut self, recipe: AvatarRecipe, made: Arc<AvatarRecord>) {
        self.known.retain(|(known, _)| *known != recipe);
        self.known.push((recipe, made));
        if self.known.len() > REMEMBERED {
            self.known.remove(0);
        }
    }
}

fn resolved(record: &AvatarRecord) -> Option<&EngineAvatarRecord> {
    let rigged = record.body.rigged_ref()?;
    rigged.resolved.as_ref().map(|resolved| &resolved.body)
}

/// Whether two bodies are one but for what a save writes on it.
fn is_one_body(a: &EngineAvatarRecord, b: &EngineAvatarRecord) -> bool {
    let bare = |body: &EngineAvatarRecord| {
        let mut body = body.clone();
        body.name = String::new();
        body.created_at = None;
        body
    };
    bare(a) == bare(b)
}

/// How many parts of `made` are not on `record` any more, whatever its owner
/// put on it; `None` where it was not made from that: a rigged body is to the
/// last hair, of a craft the most of her is there.
fn unlike(record: &AvatarRecord, made: &AvatarRecord) -> Option<usize> {
    match (resolved(record), resolved(made)) {
        (Some(worn), Some(made)) => is_one_body(worn, made).then_some(0),
        _ => {
            let (worn, made) = (record.body.visuals()?, made.body.visuals()?);
            let (_, missing) = differing(worn, made);
            let is_hers = worn.kind_tag() == made.kind_tag();
            (is_hers && missing * 2 <= made.children.len()).then_some(missing)
        }
    }
}

/// The parts of `worn` that `made` does not have, and how many of `made`'s are
/// not there any more.
fn differing<'a>(worn: &'a Generator, made: &Generator) -> (Vec<&'a Generator>, usize) {
    let mut own: Vec<&Generator> = made.children.iter().collect();
    let mut others = Vec::new();
    for part in &worn.children {
        match own.iter().position(|own| *own == part) {
            Some(at) => {
                own.remove(at);
            }
            None => others.push(part),
        }
    }
    (others, own.len())
}

/// The parts somebody added to a craft. A part of her own that they changed is
/// one that is missing and one that is new, and the new come after hers.
fn parts_added<'a>(worn: &'a Generator, made: &Generator) -> &'a [Generator] {
    let (others, missing) = differing(worn, made);
    let added = others.len().saturating_sub(missing);
    &worn.children[worn.children.len() - added.min(worn.children.len())..]
}

fn added(record: &AvatarRecord, made: &AvatarRecord) -> Mine {
    let (Some(worn), Some(made)) = (record.body.visuals(), made.body.visuals()) else {
        return Mine::Unknown;
    };
    let bare = |craft: &Generator| {
        let mut craft = craft.clone();
        craft.children.clear();
        craft
    };
    let (_, missing) = differing(worn, made);
    Mine::Parts {
        added: parts_added(worn, made).len(),
        changed: missing > 0 || bare(worn) != bare(made),
    }
}

/// Follow what is worn, for the window; and forget the trying once something
/// else is worn than what was tried on - an undo in the editor, or an avatar of
/// the inventory's.
pub fn follow_new_avatar(
    mut state: ResMut<NewAvatar>,
    live: Option<Res<LiveAvatarRecord>>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    panels: Option<Res<crate::ui::toolbar::UiPanels>>,
) {
    let wanted = panels.is_some_and(|panels| panels.new_avatar) || state.wear.trying.is_some();
    let (Some(live), Some(session)) = (live.filter(|_| wanted), session) else {
        return;
    };
    let tick = live.last_changed();
    if state.worn.read == Some(tick) {
        return;
    }
    let state = &mut *state;
    let had = state.worn.candidate.take();
    state
        .worn
        .read(&live.0, crate::seeded::fnv1a_64(&session.did));
    state.worn.read = Some(tick);
    if state.wear.trying.is_some() && had.is_some() && had != state.worn.candidate {
        state.wear.trying = None;
    }
}

/// Begin what was asked for, and put on what is made.
#[allow(clippy::too_many_arguments)]
pub fn wear_new_avatar(
    mut state: ResMut<NewAvatar>,
    live: Option<ResMut<LiveAvatarRecord>>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    mut editor: Option<ResMut<crate::ui::avatar::AvatarEditorState>>,
    mut labels: ResMut<PendingUndoLabels>,
    mut toasts: ResMut<crate::notify::Toasts>,
    settings: Option<ResMut<LocalSettings>>,
    mut log: Option<ResMut<crate::diagnostics::SessionLog>>,
    time: Res<Time>,
) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if state.asked.is_none() && state.wear.making.is_none() {
        return;
    }
    let (Some(mut live), Some(session)) = (live, session) else {
        state.asked = None;
        state.wear = Wearing::default();
        return;
    };
    let now = time.elapsed_secs_f64();
    let state = &mut *state;
    let salt = crate::seeded::fnv1a_64(&session.did);
    let mut put_on = |state: &mut NewAvatar,
                      live: &mut ResMut<LiveAvatarRecord>,
                      record: AvatarRecord,
                      label: String| {
        if let Some(editor) = &mut editor {
            // The whole body is replaced: nothing they were aimed at is there
            // any more.
            editor.clear_gizmo_selections();
            editor.close_parts_editor();
        }
        live.0 = record;
        labels.set_avatar(label);
        // Read here, so that it is known for what was tried on and not taken
        // for a change from elsewhere.
        state.worn.read(&live.0, salt);
        state.worn.read = Some(live.last_changed());
    };
    match state.asked.take() {
        Some(Ask::Wear {
            candidate,
            name,
            for_good,
        }) if state.wear.making.is_none() => {
            if state.worn.read != Some(live.last_changed()) {
                state.worn.read(&live.0, salt);
                state.worn.read = Some(live.last_changed());
            }
            let before = match &state.wear.trying {
                Some(trying) => trying.before.clone(),
                None => Before {
                    record: Box::new(live.0.clone()),
                    kept: state.keeps_own,
                    mine: state.worn.mine.clone(),
                },
            };
            let mine = state.keeps_own.then(|| {
                // What came along is on the one that is worn. What did not is on
                // the first one still: because it was not to, or because a boat
                // has no head for a hat.
                if state.wear.trying.is_none() {
                    return Brought::of(&live.0, &mut state.worn, salt);
                }
                let first = Brought::of(&before.record, &mut state.worn, salt);
                match before.kept {
                    true => Brought::of(&live.0, &mut state.worn, salt).or(first),
                    false => first,
                }
            });
            let what = candidate.clone();
            let task = AsyncComputeTaskPool::get().spawn(async move { made(&what, mine) });
            state.wear.making = Some(Making {
                task,
                candidate,
                name,
                for_good,
                before: Before {
                    kept: state.keeps_own,
                    ..before
                },
            });
        }
        Some(Ask::Undo) => {
            if let Some(trying) = state.wear.trying.take() {
                put_on(
                    state,
                    &mut live,
                    *trying.before.record,
                    "undo trying on".to_owned(),
                );
                toasts.info("Your avatar from before is back.", now);
            }
        }
        _ => {}
    }
    let done = state.wear.making.as_mut().and_then(|making| {
        futures_lite::future::block_on(futures_lite::future::poll_once(&mut making.task))
    });
    if let Some(Made { record, bare }) = done
        && let Some(making) = state.wear.making.take()
    {
        if let Candidate::Rolled(recipe) = &making.candidate {
            state.worn.know(*recipe, bare);
            if let Some(mut settings) = settings {
                let line = recipe.line();
                let lines = &mut settings.avatar_recipes;
                lines.retain(|known| *known != line);
                lines.push(line);
                let old = lines.len().saturating_sub(NEXT_DAY);
                lines.drain(..old);
            }
            if let Some(log) = &mut log {
                let seed = recipe.seed;
                log.info(
                    now,
                    crate::diagnostics::event::EventPayload::AvatarReseeded { seed },
                );
            }
        }
        put_on(state, &mut live, record, format!("wear {}", making.name));
        state.wear.trying = (!making.for_good).then_some(Trying {
            name: making.name,
            before: making.before,
        });
    }
}

/// What of somebody's own goes along.
#[derive(Clone, Default)]
pub(super) struct Brought {
    /// What a rigged body wears, its references with it.
    worn: Option<crate::pds::avatar::body::RiggedBody>,
    /// What was put on a craft.
    parts: Option<Vec<Generator>>,
}

impl Brought {
    pub fn of(record: &AvatarRecord, known: &mut Worn, salt: u64) -> Self {
        if let Some(rigged) = record.body.rigged_ref() {
            return Self {
                worn: Some(rigged.clone()),
                parts: None,
            };
        }
        let made = known.named(record, salt);
        let parts = match (record.body.visuals(), &made) {
            (Some(worn), Some((_, made))) => made
                .body
                .visuals()
                .map_or(&[][..], |made| parts_added(worn, made)),
            _ => &[],
        };
        Self {
            worn: None,
            parts: Some(parts.to_vec()),
        }
    }

    /// This, and what `first` has of the sort there is none of here.
    fn or(self, first: Self) -> Self {
        Self {
            worn: self.worn.or(first.worn),
            parts: self.parts.or(first.parts),
        }
    }
}

/// The avatar `candidate` is, with what its owner `brought`.
pub(super) fn made(candidate: &Candidate, brought: Option<Brought>) -> Made {
    let recipe = match candidate {
        Candidate::Rolled(recipe) => recipe,
        // Their own has everything of theirs on it.
        Candidate::Own(own) => {
            return Made {
                record: (*own.record).clone(),
                bare: own.record.clone(),
            };
        }
    };
    let bare = Arc::new(crate::vehicles::avatar_for_recipe(recipe));
    let mut record = (*bare).clone();
    let brought = brought.unwrap_or_default();
    if let (Some(rigged), Some(worn)) = (record.body.rigged_mut(), brought.worn) {
        // By their references too: an avatar saved with them writes the same
        // records again and deletes none.
        rigged.attachments = worn.attachments;
        if let (Some(on), Some(from)) = (&mut rigged.resolved, worn.resolved) {
            on.attachments = from.attachments;
        }
    } else if let Some(parts) = brought.parts.filter(|parts| !parts.is_empty())
        && let Some(craft) = record.body.visuals_mut()
    {
        craft.children.extend(parts);
        record.sanitize();
    }
    Made { record, bare }
}
