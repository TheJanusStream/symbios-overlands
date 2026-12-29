//! Unsaved work, kept on this machine until it is saved or thrown away
//! (#2082).
//!
//! Until now an evening of building lived in the program's memory alone: a
//! closed tab, a flat battery or a session that expired took it along. Now a
//! *draft* of every changed record - the world, the avatar, the inventory -
//! is written a few seconds after each change, to a file on the desktop and
//! to the site's own storage in a browser, and offered when its owner is
//! back: continue, or discard.
//!
//! # What a draft may never do
//!
//! - **Overwrite or hide a newer saved copy.** A draft is only ever offered,
//!   never applied by itself, and never published by itself. It carries the
//!   mark of the saved copy it was made on ([`crate::pds::SavedMark`]) and
//!   that copy's text. When the account holds another one by now, the
//!   question says so and names what going on would cost
//!   ([`crate::ui::save_question`]'s own comparison). Going on puts the
//!   draft into the LIVE record alone; `stored` stays the copy just
//!   fetched, so the save that may follow is careful about it as about any
//!   other (#2068).
//! - **Mix two accounts or two worlds.** A slot is an account's and a
//!   record's ([`store::Slot`]), the text names both again, and only one's
//!   own world is ever kept: elsewhere there is nothing of one's own to
//!   lose.
//! - **Take a question for an answer.** Until a draft found on arrival is
//!   answered, nothing is written over it and nothing deletes it
//!   ([`Stage`]).
//! - **Be felt.** A cut of the record ([`crate::record_cut`]) runs on another thread on
//!   the desktop and in slices of [`SLICE`] in a browser, which has none.
//!
//! The agent's daemon keeps no drafts: it saves when it is told to, and a
//! person would be asked about work they never did.
//!
//! Two windows of one account on one machine share the slot, and the one that
//! changed something last has it. Both still save carefully, and neither
//! throws the other's draft away: each is signed ([`Head::session`]).
//!
//! A storage that does not answer is no empty one. What could not be read is
//! never written over ([`Keeper::seal`]), and neither is a later version's
//! draft, which this one would strip of what it does not know. A write that
//! failed is tried again: a disk that was full for a minute must not cost the
//! rest of the evening.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::tasks::{IoTaskPool, Task, block_on, poll_once};
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde::{Deserialize, Serialize};

use crate::diagnostics::event::RecordKind;
use crate::pds::save_guard::RecordMark;
#[cfg(test)]
use crate::record_cut::mend;
use crate::record_cut::{Copy as Record, Cut, Cutter, Mender, Pieces};
use crate::state::{
    AppState, AvatarRecordRecovery, CurrentRoomDid, InventoryRecordRecovery, LiveAvatarRecord,
    LiveInventoryRecord, LiveRoomRecord, RoomRecordRecovery, StoredAvatarRecord,
    StoredInventoryRecord, StoredRoomRecord,
};

mod question;
mod store;

use store::{Slot, Store, Texts, Unread};

#[cfg(test)]
pub(crate) use question::pretend_unsaved;
pub use question::{DraftQuestion, draft_question_ui, save_button, save_button_widths};

/// How long after the last change the record is looked at: long enough for a
/// drag to end, short enough that the Save button seems to answer it.
const QUIET: f64 = 0.4;
/// How long a change waits at most while others keep coming.
const PATIENCE: f64 = 4.0;
/// How far apart two writes of one draft are at least.
const BETWEEN_WRITES: f64 = 3.0;
/// How long after a write that failed the next is tried.
const TRY_AGAIN: f64 = 30.0;
/// How often a storage that does not answer is asked, and how long after one
/// another.
const LOOKS: u32 = 3;
const LOOK_AGAIN: f64 = 2.0;
/// What a frame gives to cutting a record where there is no other thread.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // the browser's
const SLICE: Duration = Duration::from_micros(1500);

/// The kept drafts of whoever is signed in.
#[derive(Resource, Debug)]
pub struct Drafts {
    room: Keeper,
    avatar: Keeper,
    inventory: Keeper,
    /// Said that changes are not kept here, and that still holds.
    complained: bool,
    /// A sound edit waits in its editor for its panel to be drawn (#1337): it
    /// is in no record yet, so in no draft.
    staged: bool,
}

impl Default for Drafts {
    fn default() -> Self {
        Self::with(Store::platform)
    }
}

impl Drafts {
    fn with(store: impl Fn() -> Store) -> Self {
        Self {
            room: Keeper::new(RecordKind::Room, store()),
            avatar: Keeper::new(RecordKind::Avatar, store()),
            inventory: Keeper::new(RecordKind::Inventory, store()),
            complained: false,
            staged: false,
        }
    }

    fn keepers(&self) -> [&Keeper; 3] {
        [&self.room, &self.avatar, &self.inventory]
    }

    fn keepers_mut(&mut self) -> [&mut Keeper; 3] {
        [&mut self.room, &mut self.avatar, &mut self.inventory]
    }

    fn keeper_mut(&mut self, kind: RecordKind) -> &mut Keeper {
        match kind {
            RecordKind::Room => &mut self.room,
            RecordKind::Avatar => &mut self.avatar,
            RecordKind::Inventory => &mut self.inventory,
        }
    }

    /// How many things are changed and not saved, by record.
    pub fn changes(&self) -> impl Iterator<Item = (RecordKind, usize)> {
        self.keepers()
            .into_iter()
            .filter(|keeper| keeper.changes > 0)
            .map(|keeper| (keeper.kind, keeper.changes))
    }

    /// Whether anything is changed that cannot be counted.
    pub fn uncounted(&self) -> bool {
        self.keepers().into_iter().any(|keeper| keeper.uncounted)
    }

    /// Whether unsaved changes outlive this program here.
    pub fn keeps(&self) -> bool {
        !self.staged && self.keepers().into_iter().all(Keeper::keeps)
    }

    /// Whether what is unsaved right now is all written down, so that this
    /// page may go away ([`crate::ui::reauth`], in a browser).
    pub fn all_kept(&self) -> bool {
        self.keepers().into_iter().all(Keeper::kept)
    }

    /// The person said these changes may go, and leaves the account or the
    /// world. Acted on as they do: a journey that fails brings them back to
    /// their changes, and the draft with them.
    pub fn let_go_on_leaving(&mut self, kinds: impl IntoIterator<Item = RecordKind>) {
        for kind in kinds {
            self.keeper_mut(kind).let_go = true;
        }
    }

    /// The person said all changes may go, and the program ends now.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn forget_now(&mut self) {
        for keeper in self.keepers_mut() {
            if let (Stage::Ours, Some(account)) = (&keeper.stage, &keeper.account) {
                let slot = Slot {
                    account: account.clone(),
                    kind: keeper.kind,
                };
                keeper
                    .store
                    .forget_now(&slot, &may_forget(&keeper.store, &keeper.found));
                keeper.stage = Stage::Away;
            }
        }
    }
}

/// Where one record's draft stands.
#[derive(Debug, Default)]
enum Stage {
    /// Nothing of this session's own to keep.
    #[default]
    Away,
    /// Asking the storage what an earlier session left.
    Looking(Task<Result<Option<Texts>, Unread>>),
    /// The storage did not answer; asked again at this time.
    Waiting(f64),
    /// Reading what it left, against the copy the account holds.
    Judging(Task<Judged>),
    /// A draft is found, and its owner is asked. Nothing touches the slot.
    Asking(Box<Question>),
    /// The slot is this session's to write.
    Ours,
}

/// What came of a draft that was found.
#[derive(Debug)]
enum Judged {
    /// It says what the account holds: its save landed after all. Whose it
    /// was ([`Head::session`]).
    Saved(String),
    /// A later version of the game wrote it, and knows more than this one.
    /// Left where that version finds it.
    Later,
    /// It cannot be read; the reason, for the log.
    Unreadable(String),
    /// And it could not be put aside either, so nothing goes over it.
    Stuck(String),
    /// Ask.
    Ask(Box<Question>),
}

/// A draft waiting for its owner's answer.
#[derive(Debug)]
struct Question {
    mine: Record,
    /// Who wrote it ([`Head::session`]).
    session: String,
    /// Unix seconds of the last write.
    written: u64,
    changes: usize,
    /// What the account holds by now that going on and saving would remove,
    /// in words; empty when nothing newer is there or nothing of it is lost.
    lost: Vec<String>,
    /// The items only the other session changed, taken over on going on.
    adopt: Vec<String>,
    /// The account holds another copy than the one the draft was made on.
    /// Always said, though nothing of it may be lost by name: what the other
    /// copy took away comes back with a save, and has no name any more.
    newer: bool,
    /// Read again when the saved copy changes under the question.
    texts: Texts,
}

/// The first line of a draft.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Head {
    /// The format's number.
    draft: u32,
    account: String,
    record: String,
    /// Unix seconds.
    written: u64,
    changes: usize,
    /// Which base it goes with ([`BaseHead::id`]).
    base: String,
    /// Which saved copy it was made on; empty for a record never saved, and
    /// for the inventory, whose items have no mark in common.
    held: BTreeMap<String, RecordMark>,
    /// The session that wrote it ([`Store::session`]).
    session: String,
    /// The version that wrote it. An older one drops what it does not know
    /// without a word, so it does not touch a later one's draft.
    written_by: String,
}

/// What of a first line every version understands.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Origin {
    draft: u32,
    written_by: String,
}

/// The first line of a base.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct BaseHead {
    id: String,
}

const FORMAT: u32 = 1;

fn record_word(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Room => "world",
        RecordKind::Avatar => "avatar",
        RecordKind::Inventory => "inventory",
    }
}

/// The copy changes are counted from.
#[derive(Debug)]
struct Base {
    id: String,
    pieces: Pieces,
    held: BTreeMap<String, RecordMark>,
    /// Its text until the first draft on it is written.
    lines: Option<Vec<String>>,
}

/// Cuts of the live record and, after a save or an arrival, of the stored.
struct Cuts {
    base: Option<Cutter>,
    base_done: Option<Cut>,
    live: Cutter,
}

/// What [`Cuts`] come to.
struct CutsDone {
    base: Option<Cut>,
    live: Cut,
}

impl Cuts {
    fn new(base: Option<Record>, live: Record) -> Result<Self, String> {
        Ok(Self {
            base: base.map(Cutter::new).transpose()?,
            base_done: None,
            live: Cutter::new(live)?,
        })
    }

    /// Cut until `enough` or done; `Some` when done.
    fn advance(mut self, mut enough: impl FnMut() -> bool) -> Result<Progress, String> {
        loop {
            let more = match &mut self.base {
                Some(base) => {
                    if !base.step()? {
                        self.base_done = self.base.take().map(Cutter::done);
                    }
                    true
                }
                None => self.live.step()?,
            };
            if !more {
                return Ok(Progress::Done(CutsDone {
                    base: self.base_done,
                    live: self.live.done(),
                }));
            }
            if enough() {
                return Ok(Progress::More(Box::new(self)));
            }
        }
    }
}

enum Progress {
    Done(CutsDone),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    More(Box<Cuts>),
}

/// A cut under way: elsewhere, or here a slice at a time.
enum Cutting {
    #[cfg(not(target_arch = "wasm32"))]
    Elsewhere(Task<Result<CutsDone, String>>),
    #[cfg(target_arch = "wasm32")]
    Here(Option<Cuts>),
}

impl std::fmt::Debug for Cutting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Cutting")
    }
}

impl Cutting {
    #[cfg(not(target_arch = "wasm32"))]
    fn start(base: Option<Record>, live: Record) -> Self {
        Self::Elsewhere(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
            match Cuts::new(base, live)?.advance(|| false)? {
                Progress::Done(done) => Ok(done),
                Progress::More(_) => Err("a cut that was never stopped stopped".into()),
            }
        }))
    }

    #[cfg(target_arch = "wasm32")]
    fn start(base: Option<Record>, live: Record) -> Self {
        // A record whose settings cannot be written is found out in `poll`,
        // where every other failure is.
        Self::Here(Cuts::new(base, live).ok())
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll(&mut self) -> Option<Result<CutsDone, String>> {
        let Self::Elsewhere(task) = self;
        block_on(poll_once(task))
    }

    #[cfg(target_arch = "wasm32")]
    fn poll(&mut self) -> Option<Result<CutsDone, String>> {
        let Self::Here(cuts) = self;
        let Some(taken) = cuts.take() else {
            return Some(Err("this version cannot write the record".into()));
        };
        let started = bevy::platform::time::Instant::now();
        match taken.advance(|| started.elapsed() >= SLICE) {
            Ok(Progress::Done(done)) => Some(Ok(done)),
            Ok(Progress::More(more)) => {
                *cuts = Some(*more);
                None
            }
            Err(reason) => Some(Err(reason)),
        }
    }
}

/// What is on its way to the storage.
#[derive(Debug)]
enum Errand {
    Write(Task<Result<(), String>>),
    Forget(Task<()>),
}

/// Keeps one record's draft.
#[derive(Debug)]
struct Keeper {
    kind: RecordKind,
    store: Store,
    /// Whose record this is about.
    account: Option<String>,
    stage: Stage,
    base: Option<Base>,
    /// The stored copy changed since `base` was cut.
    base_stale: bool,
    /// When the live record last changed, unlooked at.
    edited: Option<f64>,
    /// When the oldest unlooked-at change was made.
    since: Option<f64>,
    cutting: Option<Cutting>,
    /// The marks of the stored copy being cut.
    cutting_held: BTreeMap<String, RecordMark>,
    changes: usize,
    /// This version cannot write the record out, so there is no number to
    /// give and no draft to keep - but there are changes.
    uncounted: bool,
    /// The newest cut, not written yet.
    unwritten: Option<Vec<String>>,
    errand: Option<Errand>,
    wrote: Option<f64>,
    /// The slot holds something this session wrote or asked about.
    on_disk: bool,
    /// Who wrote what an earlier session left there, once that is known.
    found: Option<String>,
    /// Forget the draft as soon as the write under way is through.
    forget_due: bool,
    /// Forget the draft when its record is left.
    let_go: bool,
    /// Why nothing can be kept, for as long as that is so.
    failed: Option<String>,
    /// Not before this is another write tried, after one that failed.
    retry_at: Option<f64>,
    /// Something is in the slot that nothing may go over: `failed` for good.
    sealed: bool,
    /// How often the storage did not answer.
    refused: u32,
    /// The copy the account holds could not be read: changes are counted,
    /// but there is nothing sound to hold a draft of them against later.
    unread: bool,
    /// A draft was put aside unread; not said yet.
    put_aside: bool,
    /// A later version's draft was found; not said yet.
    of_later: bool,
}

/// A draft on its way out, not turned into text yet.
struct Outgoing {
    slot: Slot,
    head: Head,
    lines: Vec<String>,
    base: Option<Vec<String>>,
}

impl Outgoing {
    /// Its two texts: megabytes, so not on a frame.
    fn texts(self) -> (Slot, Texts) {
        let base = self.base.map(|lines| {
            let id = self.head.base.clone();
            text(&BaseHead { id }, &lines)
        });
        let draft = text(&self.head, &self.lines);
        (self.slot, Texts { draft, base })
    }
}

/// One record as a frame finds it.
struct Now<'a> {
    /// The account, where the record is its own and loaded.
    account: Option<&'a str>,
    /// The copy the account holds is unknown: what stands for it is a
    /// default, and nothing may be judged by it.
    unread: bool,
    live_changed: bool,
    stored_changed: bool,
    live: &'a dyn Fn() -> Option<Record>,
    stored: &'a dyn Fn() -> Option<Record>,
    secs: f64,
}

impl Keeper {
    fn new(kind: RecordKind, store: Store) -> Self {
        Self {
            kind,
            store,
            account: None,
            stage: Stage::Away,
            base: None,
            base_stale: true,
            edited: None,
            since: None,
            cutting: None,
            cutting_held: BTreeMap::new(),
            changes: 0,
            uncounted: false,
            unwritten: None,
            errand: None,
            wrote: None,
            on_disk: false,
            found: None,
            forget_due: false,
            let_go: false,
            failed: None,
            retry_at: None,
            sealed: false,
            refused: 0,
            unread: false,
            put_aside: false,
            of_later: false,
        }
    }

    fn slot(&self) -> Option<Slot> {
        Some(Slot {
            account: self.account.clone()?,
            kind: self.kind,
        })
    }

    /// Whether what is unsaved here outlives this program.
    fn keeps(&self) -> bool {
        self.failed.is_none() && !self.uncounted && !(self.unread && self.changes > 0)
    }

    /// Whether there is something unsaved here that ends with this program.
    fn loses(&self) -> bool {
        !self.keeps() && (self.changes > 0 || self.uncounted)
    }

    /// Whether there is nothing to wait for before the program may end:
    /// everything is written down, or nothing ever will be.
    fn kept(&self) -> bool {
        self.failed.is_some()
            || self.uncounted
            || self.unread
            || (self.edited.is_none()
                && self.cutting.is_none()
                && self.unwritten.is_none()
                && self.errand.is_none())
    }

    /// Leave this record: its draft goes if that was said, and stays for the
    /// next time otherwise.
    fn leave(&mut self) {
        if let (Stage::Ours, Some(slot)) = (&self.stage, self.slot()) {
            let errand = self.errand.take();
            let forget = self.let_go || self.forget_due;
            let newest = if forget { None } else { self.outgoing() };
            let store = self.store.clone();
            let found = self.found.clone();
            IoTaskPool::get()
                .spawn(async move {
                    // What is under way first - a task dropped is a task
                    // stopped - and then the last word on it.
                    match errand {
                        Some(Errand::Write(task)) => {
                            let _ = task.await;
                        }
                        Some(Errand::Forget(task)) => task.await,
                        None => {}
                    }
                    if forget {
                        store.forget(&slot, &may_forget(&store, &found)).await;
                    } else if let Some(newest) = newest {
                        let (slot, texts) = newest.texts();
                        if let Err(reason) = store.write(&slot, texts, store.epoch()).await {
                            warn!("The last changes could not be kept: {reason}");
                        }
                    }
                })
                .detach();
        }
        *self = Self::new(self.kind, self.store.clone());
    }

    /// One frame.
    fn follow(&mut self, now: &Now<'_>) {
        if self.account.as_deref() != now.account {
            self.leave();
            self.account = now.account.map(str::to_owned);
        }
        if self.account.is_none() {
            return;
        }
        if self.unread && !now.unread {
            // Readable after all, or saved over: count again, and keep.
            self.unwritten = None;
            self.edited.get_or_insert(now.secs);
        }
        self.unread = now.unread;
        if now.live_changed && (now.unread || !matches!(self.stage, Stage::Away)) {
            // Work done since "Discard" is not what was discarded: that
            // journey failed, and its owner is building again.
            self.let_go = false;
            self.edited = Some(now.secs);
            self.since.get_or_insert(now.secs);
        }
        if now.stored_changed {
            self.base_stale = true;
            // A save that landed, or another session's copy: count again -
            // a count under way too, for it is from the copy before.
            if self.changes > 0 || self.cutting.is_some() {
                self.edited.get_or_insert(now.secs);
                self.since.get_or_insert(now.secs);
            }
        }
        if !now.unread {
            self.stage(now);
        }
        if now.unread || matches!(self.stage, Stage::Ours) {
            self.keep(now);
        }
    }

    fn stage(&mut self, now: &Now<'_>) {
        match &mut self.stage {
            Stage::Ours => {}
            Stage::Waiting(until) if now.secs < *until => {}
            Stage::Away | Stage::Waiting(_) => {
                let Some(slot) = self.slot() else { return };
                let store = self.store.clone();
                self.stage = Stage::Looking(IoTaskPool::get().spawn(async move {
                    match store.read(&slot).await {
                        Err(Unread::Garbled(reason)) if !store.set_aside(&slot).await => {
                            Err(Unread::Refused(reason))
                        }
                        found => found,
                    }
                }));
            }
            Stage::Looking(task) => match block_on(poll_once(task)) {
                None => {}
                Some(Ok(None)) => self.stage = Stage::Ours,
                Some(Ok(Some(texts))) => self.judge(texts, now),
                Some(Err(Unread::Garbled(reason))) => self.is_aside(&reason),
                Some(Err(Unread::Refused(reason))) => {
                    self.refused += 1;
                    if self.refused < LOOKS {
                        self.stage = Stage::Waiting(now.secs + LOOK_AGAIN);
                    } else {
                        self.seal(reason);
                    }
                }
            },
            Stage::Judging(task) => match block_on(poll_once(task)) {
                None => {}
                Some(Judged::Saved(session)) => {
                    self.on_disk = true;
                    self.found = Some(session);
                    self.stage = Stage::Ours;
                    self.forget();
                }
                Some(Judged::Later) => {
                    self.of_later = true;
                    self.seal("a later version of the game keeps its own here".into());
                }
                Some(Judged::Unreadable(reason)) => self.is_aside(&reason),
                Some(Judged::Stuck(reason)) => self.seal(reason),
                Some(Judged::Ask(question)) => self.stage = Stage::Asking(question),
            },
            Stage::Asking(question) => {
                if now.stored_changed {
                    let texts = std::mem::take(&mut question.texts);
                    self.judge(texts, now);
                }
            }
        }
    }

    fn judge(&mut self, texts: Texts, now: &Now<'_>) {
        let (Some(stored), Some(slot)) = ((now.stored)(), self.slot()) else {
            return;
        };
        let store = self.store.clone();
        self.stage = Stage::Judging(IoTaskPool::get().spawn(async move {
            match judge(slot.kind, &slot.account, texts, stored).await {
                Judged::Unreadable(reason) if !store.set_aside(&slot).await => {
                    Judged::Stuck(reason)
                }
                judged => judged,
            }
        }));
    }

    /// What was in the slot can't be read and is out of the way.
    fn is_aside(&mut self, reason: &str) {
        warn!(
            "The kept {} can't be read: {reason}",
            record_word(self.kind)
        );
        self.put_aside = true;
        self.stage = Stage::Ours;
    }

    /// Follow this session's changes, and leave the slot as it is: what is in
    /// there is somebody's, and this session cannot say what.
    fn seal(&mut self, reason: String) {
        self.sealed = true;
        self.stage = Stage::Ours;
        self.fail(reason);
    }

    /// Follow this session's own changes into the slot.
    fn keep(&mut self, now: &Now<'_>) {
        match &mut self.errand {
            Some(Errand::Write(task)) => {
                if let Some(done) = block_on(poll_once(task)) {
                    self.errand = None;
                    match done {
                        Ok(()) => {
                            self.on_disk = true;
                            self.failed = None;
                        }
                        Err(reason) => {
                            // Both texts anew, for the next try: the ones
                            // that failed are gone.
                            self.base_stale = true;
                            self.edited.get_or_insert(now.secs);
                            self.retry_at = Some(now.secs + TRY_AGAIN);
                            self.fail(reason);
                        }
                    }
                }
            }
            Some(Errand::Forget(task)) => {
                if block_on(poll_once(task)).is_some() {
                    self.errand = None;
                }
            }
            None => {}
        }
        if let Some(cutting) = &mut self.cutting {
            if let Some(done) = cutting.poll() {
                self.cutting = None;
                match done {
                    Ok(cuts) => self.take_cuts(cuts),
                    Err(reason) => {
                        if !self.uncounted {
                            warn!(
                                "Nothing is kept of the {}: {reason}",
                                record_word(self.kind)
                            );
                        }
                        self.uncounted = true;
                        self.changes = 0;
                        self.base_stale = true;
                    }
                }
            }
        } else if self.edited.is_some_and(|at| now.secs - at >= QUIET)
            || self.since.is_some_and(|at| now.secs - at >= PATIENCE)
        {
            let base = self.base_stale.then(|| (now.stored)()).flatten();
            if let Some(live) = (now.live)() {
                if let Some(base) = &base {
                    self.cutting_held = held(base);
                    self.base = None;
                    self.base_stale = false;
                }
                self.cutting = Some(Cutting::start(base, live));
            }
            self.edited = None;
            self.since = None;
        }
        if self.forget_due && self.errand.is_none() {
            self.forget();
        }
        self.write(now.secs);
    }

    fn take_cuts(&mut self, cuts: CutsDone) {
        self.uncounted = false;
        if let Some(base) = cuts.base {
            self.base = Some(Base {
                id: format!("{:x}-{:x}", unix_now(), base.print),
                pieces: base.pieces,
                held: std::mem::take(&mut self.cutting_held),
                lines: Some(base.lines),
            });
        }
        let Some(base) = &self.base else { return };
        self.changes = cuts.live.pieces.changes_since(&base.pieces);
        if self.changes == 0 {
            self.unwritten = None;
            self.forget();
        } else {
            self.unwritten = Some(cuts.live.lines);
        }
    }

    fn write(&mut self, secs: f64) {
        if self.errand.is_some()
            || self.forget_due
            || self.wrote.is_some_and(|at| secs - at < BETWEEN_WRITES)
            || self.retry_at.is_some_and(|at| secs < at)
        {
            return;
        }
        let Some(outgoing) = self.outgoing() else {
            return;
        };
        let (store, epoch) = (self.store.clone(), self.store.epoch());
        self.wrote = Some(secs);
        self.errand = Some(Errand::Write(IoTaskPool::get().spawn(async move {
            let (slot, texts) = outgoing.texts();
            store.write(&slot, texts, epoch).await
        })));
    }

    /// The newest cut, to be written; `None` where there is none, or where
    /// nothing can be kept.
    fn outgoing(&mut self) -> Option<Outgoing> {
        if self.sealed || self.unread {
            return None;
        }
        let slot = self.slot()?;
        let base = self.base.as_mut()?;
        let lines = self.unwritten.take()?;
        let head = Head {
            draft: FORMAT,
            account: slot.account.clone(),
            record: record_word(self.kind).into(),
            written: unix_now(),
            changes: self.changes,
            base: base.id.clone(),
            held: base.held.clone(),
            session: self.store.session().to_owned(),
            written_by: crate::pds::save_guard::THIS_BUILD.to_owned(),
        };
        Some(Outgoing {
            slot,
            head,
            lines,
            base: base.lines.take(),
        })
    }

    fn forget(&mut self) {
        // After a write under way, never beside it: which of the two the
        // storage ends with would be chance.
        self.forget_due = matches!(self.errand, Some(Errand::Write(_)));
        if self.forget_due || !self.on_disk || self.unread {
            return;
        }
        let Some(slot) = self.slot() else { return };
        self.on_disk = false;
        // The base goes with it; the next draft brings its own.
        self.base_stale |= self.base.as_ref().is_none_or(|base| base.lines.is_none());
        let store = self.store.clone();
        let found = self.found.take();
        self.errand = Some(Errand::Forget(IoTaskPool::get().spawn(async move {
            store.forget(&slot, &may_forget(&store, &found)).await;
        })));
    }

    fn fail(&mut self, reason: String) {
        // Said once, however often it is tried.
        if self.failed.as_ref() != Some(&reason) {
            warn!(
                "Unsaved changes to the {} can't be kept here: {reason}",
                record_word(self.kind)
            );
        }
        self.failed = Some(reason);
    }
}

/// Whose drafts a keeper throws away: its own session's, and the one an
/// earlier session left and this one answered for.
fn may_forget<'a>(store: &'a Store, found: &'a Option<String>) -> Vec<&'a str> {
    [store.session()]
        .into_iter()
        .chain(found.as_deref())
        .collect()
}

fn unix_now() -> u64 {
    crate::diagnostics::log::wall_now_ms().unwrap_or_default() / 1000
}

/// The marks of the saved copy `record` was read from.
fn held(record: &Record) -> BTreeMap<String, RecordMark> {
    match record {
        Record::Room(room) => room.saved.held().clone(),
        Record::Avatar(avatar) => avatar.saved.held().clone(),
        Record::Inventory(_) => BTreeMap::new(),
    }
}

/// A head line and the record's lines under it.
fn text(head: &impl Serialize, lines: &[String]) -> String {
    let head = serde_json::to_string(head).unwrap_or_default();
    let size = head.len() + lines.iter().map(|line| line.len() + 1).sum::<usize>();
    let mut text = String::with_capacity(size);
    text.push_str(&head);
    for line in lines {
        text.push('\n');
        text.push_str(line);
    }
    text
}

/// Lets the browser draw between two steps of a long task: there a task runs
/// on the one thread there is. Elsewhere it costs nothing and does nothing.
struct Breath {
    #[cfg(target_arch = "wasm32")]
    since: bevy::platform::time::Instant,
}

impl Breath {
    fn new() -> Self {
        Self {
            #[cfg(target_arch = "wasm32")]
            since: bevy::platform::time::Instant::now(),
        }
    }

    #[cfg(target_arch = "wasm32")]
    async fn take(&mut self) {
        if self.since.elapsed() >= SLICE {
            crate::web_assets::sleep(Duration::ZERO).await;
            self.since = bevy::platform::time::Instant::now();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn take(&mut self) {}

    async fn cut(&mut self, copy: Record) -> Result<Pieces, String> {
        let mut cutter = Cutter::new(copy)?;
        while cutter.step()? {
            self.take().await;
        }
        Ok(cutter.done().pieces)
    }

    async fn mend(
        &mut self,
        kind: RecordKind,
        lines: std::str::Lines<'_>,
    ) -> Result<Record, String> {
        let mut mender = Mender::default();
        for line in lines {
            mender.line(line)?;
            self.take().await;
        }
        let record = settled(mender.done(kind)?);
        self.take().await;
        Ok(record)
    }
}

/// Read the draft in `texts` and hold it against `stored`, the copy the
/// account holds now.
async fn judge(kind: RecordKind, account: &str, texts: Texts, stored: Record) -> Judged {
    match try_judge(kind, account, texts, stored).await {
        Ok(judged) => judged,
        Err(reason) => Judged::Unreadable(reason),
    }
}

async fn try_judge(
    kind: RecordKind,
    account: &str,
    texts: Texts,
    stored: Record,
) -> Result<Judged, String> {
    let mut breath = Breath::new();
    let mut lines = texts.draft.lines();
    let first = lines.next().unwrap_or_default();
    let unclear = |e| format!("its first line: {e}");
    let origin: Origin = serde_json::from_str(first).map_err(unclear)?;
    if origin.draft > FORMAT || crate::pds::save_guard::is_later_build(&origin.written_by) {
        return Ok(Judged::Later);
    }
    let head: Head = serde_json::from_str(first).map_err(unclear)?;
    if head.draft != FORMAT {
        return Err(format!("it is of format {}", head.draft));
    }
    if head.account != account || head.record != record_word(kind) {
        return Err("it is somebody else's".into());
    }
    let mine = breath.mend(kind, lines).await?;
    // The copy it was made on, if the two texts belong together.
    let base_lines = texts.base.as_deref().and_then(|text| {
        let mut lines = text.lines();
        let named: BaseHead = serde_json::from_str(lines.next()?).ok()?;
        (named.id == head.base).then_some(lines)
    });
    let base = match base_lines {
        Some(lines) => breath.mend(kind, lines).await.ok(),
        None => None,
    };

    let now = breath.cut(stored.clone()).await?;
    let ours = breath.cut(mine.clone()).await?;
    if ours.changes_since(&now) == 0 {
        return Ok(Judged::Saved(head.session));
    }
    let was = match &base {
        Some(base) => Some(breath.cut(base.clone()).await?),
        None => None,
    };
    let marks = held(&stored);
    // The same copy: by its marks, by what it says - or because neither was
    // ever saved, where a new version may build the default otherwise and
    // still nothing newer is the person's own.
    let same_copy = was.as_ref() == Some(&now)
        || match kind {
            RecordKind::Inventory => false,
            _ if marks.is_empty() && head.held.is_empty() => true,
            _ => RecordMark::same_copies(&marks, &head.held),
        };
    let (mut lost, mut adopt) = (Vec::new(), Vec::new());
    if !same_copy {
        // Without a base every difference counts as theirs: too much is
        // named rather than too little.
        match (&stored, &mine) {
            (Record::Room(theirs), Record::Room(mine)) => {
                let from = match &base {
                    Some(Record::Room(base)) => base,
                    _ => mine,
                };
                lost = crate::ui::save_question::lost_from_world(from, mine, theirs);
            }
            (Record::Avatar(theirs), Record::Avatar(mine)) => {
                let from = match &base {
                    Some(Record::Avatar(base)) => base,
                    _ => mine,
                };
                lost = crate::ui::save_question::lost_from_avatar(from, mine, theirs);
            }
            _ => {
                let contested;
                (contested, adopt) = match &was {
                    Some(was) => (
                        ours.contested_items(was, &now),
                        ours.changed_only_there(was, &now),
                    ),
                    None => ours.without_a_base(&now),
                };
                lost = contested
                    .into_iter()
                    .map(|name| format!("\"{name}\""))
                    .collect();
            }
        }
    }
    Ok(Judged::Ask(Box::new(Question {
        mine,
        session: head.session,
        written: head.written,
        changes: head.changes,
        lost,
        adopt,
        newer: !same_copy,
        texts,
    })))
}

/// A record out of a draft, put through what a fetched one is: the file is
/// this machine's, but a version since may know a tighter bound.
fn settled(record: Record) -> Record {
    match record {
        Record::Room(mut room) => {
            room.sanitize();
            Record::Room(room)
        }
        Record::Avatar(mut avatar) => {
            crate::loading::settle_installed(&mut avatar);
            Record::Avatar(avatar)
        }
        Record::Inventory(mut stash) => {
            stash.sanitize();
            Record::Inventory(stash)
        }
    }
}

/// The six records and what is known of them.
#[derive(SystemParam)]
pub struct Records<'w> {
    live_room: Option<Res<'w, LiveRoomRecord>>,
    stored_room: Option<Res<'w, StoredRoomRecord>>,
    live_avatar: Option<Res<'w, LiveAvatarRecord>>,
    stored_avatar: Option<Res<'w, StoredAvatarRecord>>,
    live_inventory: Option<Res<'w, LiveInventoryRecord>>,
    stored_inventory: Option<Res<'w, StoredInventoryRecord>>,
    room_unread: Option<Res<'w, RoomRecordRecovery>>,
    avatar_unread: Option<Res<'w, AvatarRecordRecovery>>,
    inventory_unread: Option<Res<'w, InventoryRecordRecovery>>,
    room_editor: Option<Res<'w, crate::ui::room::RoomEditorState>>,
    avatar_editor: Option<Res<'w, crate::ui::avatar::AvatarEditorState>>,
}

fn changed<T: Resource>(resource: &Option<Res<T>>) -> bool {
    resource.as_ref().is_some_and(DetectChanges::is_changed)
}

/// Follow the three records, one frame. Runs in game only, after everything
/// that writes them.
pub fn keep_drafts(
    mut drafts: ResMut<Drafts>,
    records: Records,
    session: Option<Res<AtprotoSession>>,
    room: Option<Res<CurrentRoomDid>>,
    time: Res<Time>,
    mut toasts: ResMut<crate::notify::Toasts>,
) {
    // Nobody reads this resource by its change tick, and it moves each frame.
    let drafts = drafts.bypass_change_detection();
    let account = session.as_deref().map(|session| session.did.as_str());
    let secs = time.elapsed_secs_f64();
    let at_home = account.filter(|did| room.as_deref().is_some_and(|room| room.0 == *did));
    let loaded = |there: bool, account| if there { account } else { None };

    let live = || {
        Some(Record::Room(Box::new(
            records.live_room.as_ref()?.0.clone(),
        )))
    };
    let stored = || {
        Some(Record::Room(Box::new(
            records.stored_room.as_ref()?.0.clone(),
        )))
    };
    drafts.room.follow(&Now {
        account: loaded(
            records.live_room.is_some() && records.stored_room.is_some(),
            at_home,
        ),
        unread: records.room_unread.is_some(),
        live_changed: changed(&records.live_room),
        stored_changed: changed(&records.stored_room),
        live: &live,
        stored: &stored,
        secs,
    });
    let live = || {
        Some(Record::Avatar(Box::new(
            records.live_avatar.as_ref()?.0.clone(),
        )))
    };
    let stored = || {
        Some(Record::Avatar(Box::new(
            records.stored_avatar.as_ref()?.0.clone(),
        )))
    };
    drafts.avatar.follow(&Now {
        account: loaded(
            records.live_avatar.is_some() && records.stored_avatar.is_some(),
            account,
        ),
        unread: records.avatar_unread.is_some(),
        live_changed: changed(&records.live_avatar),
        stored_changed: changed(&records.stored_avatar),
        live: &live,
        stored: &stored,
        secs,
    });
    let live = || {
        Some(Record::Inventory(Box::new(
            records.live_inventory.as_ref()?.0.clone(),
        )))
    };
    let stored = || {
        Some(Record::Inventory(Box::new(
            records.stored_inventory.as_ref()?.0.clone(),
        )))
    };
    drafts.inventory.follow(&Now {
        account: loaded(
            records.live_inventory.is_some() && records.stored_inventory.is_some(),
            account,
        ),
        unread: records.inventory_unread.is_some(),
        live_changed: changed(&records.live_inventory),
        stored_changed: changed(&records.stored_inventory),
        live: &live,
        stored: &stored,
        secs,
    });
    let staged = |editor: Option<&crate::ui::room::audio::AudioEditorState>| {
        editor.is_some_and(|editor| !editor.pending_is_empty())
    };
    if drafts.keepers().into_iter().all(Keeper::keeps) {
        drafts.complained = false;
    } else if !drafts.complained && drafts.keepers().into_iter().any(Keeper::loses) {
        drafts.complained = true;
        toasts.warn(
            "Your unsaved changes are not kept on this computer. Save before you leave.",
            secs,
        );
    }
    drafts.staged = staged(records.room_editor.as_deref().map(|it| &it.audio_editor))
        || staged(records.avatar_editor.as_deref().map(|it| &it.audio_editor));
    for keeper in drafts.keepers_mut() {
        if std::mem::take(&mut keeper.of_later) {
            toasts.warn(
                format!(
                    "Unsaved changes to your {} were kept here by a newer version of Overlands. \
                     Open that version to go on with them.",
                    record_word(keeper.kind)
                ),
                secs,
            );
        }
        if std::mem::take(&mut keeper.put_aside) {
            toasts.warn(
                format!(
                    "Unsaved changes to your {} were kept here, but this version can't open \
                     them. They are put aside, not deleted.",
                    record_word(keeper.kind)
                ),
                secs,
            );
        }
    }
}

/// On leaving the game: what was let go goes, the rest stays for next time.
pub fn leave_drafts(mut drafts: ResMut<Drafts>, mut commands: Commands) {
    commands.remove_resource::<DraftQuestion>();
    for keeper in drafts.keepers_mut() {
        keeper.leave();
    }
}

/// Answer every open question about `kinds`: put the drafts back into the
/// live records, or throw them away.
fn answer(world: &mut World, kinds: &[RecordKind], go_on: bool) {
    for kind in kinds {
        let mut drafts = world.resource_mut::<Drafts>();
        let keeper = drafts.keeper_mut(*kind);
        if !matches!(keeper.stage, Stage::Asking(_)) {
            continue;
        }
        let Stage::Asking(question) = std::mem::replace(&mut keeper.stage, Stage::Ours) else {
            continue;
        };
        keeper.on_disk = true;
        keeper.found = Some(question.session.clone());
        if go_on {
            keeper.base_stale = true;
            put_back(world, *question);
        } else {
            keeper.forget();
        }
    }
}

/// Put a draft into the live record, as an edit like any other: one undo
/// step, and nobody's saved copy is touched.
fn put_back(world: &mut World, question: Question) {
    const LABEL: &str = "going on with unsaved changes";
    let Question { mine, adopt, .. } = question;
    match mine {
        Record::Room(room) => {
            if let Some(mut labels) = world.get_resource_mut::<crate::ui::undo::PendingUndoLabels>()
            {
                labels.set_room(LABEL);
            }
            if let Some(mut live) = world.get_resource_mut::<LiveRoomRecord>() {
                live.0 = *room;
            }
            let selection = crate::ui::undo::RoomSelection::default();
            world.resource_scope(|world, mut editor: Mut<crate::ui::room::RoomEditorState>| {
                if let Some(live) = world.get_resource::<LiveRoomRecord>() {
                    editor.restore_from_undo(&live.0, &selection);
                }
            });
        }
        Record::Avatar(avatar) => {
            if let Some(mut labels) = world.get_resource_mut::<crate::ui::undo::PendingUndoLabels>()
            {
                labels.set_avatar(LABEL);
            }
            if let Some(mut live) = world.get_resource_mut::<LiveAvatarRecord>() {
                live.0 = *avatar;
            }
            let selection = crate::ui::undo::AvatarSelection::default();
            world.resource_scope(
                |world, mut editor: Mut<crate::ui::avatar::AvatarEditorState>| {
                    if let Some(live) = world.get_resource::<LiveAvatarRecord>() {
                        editor.restore_from_undo(&live.0, &selection);
                    }
                },
            );
        }
        Record::Inventory(mut stash) => {
            if let Some(stored) = world.get_resource::<StoredInventoryRecord>() {
                for name in &adopt {
                    if stored.0.has_name(name) {
                        stash.adopt(&stored.0, name);
                    } else {
                        stash.remove_item(name);
                    }
                }
            }
            if let Some(mut live) = world.get_resource_mut::<LiveInventoryRecord>() {
                live.0 = *stash;
            }
        }
    }
}

/// "Discard & leave" was clicked, or all is saved and the person leaves: the
/// drafts go. After a save that landed a moment ago the last draft may still
/// be there, and older than what was saved; asked about, it would offer to
/// take the newest changes back out. At once where the program ends with it;
/// else as the world or the account is left ([`Drafts::let_go_on_leaving`]).
pub(crate) fn let_go(action: crate::ui::unsaved_guard::GuardedAction) -> impl FnOnce(&mut World) {
    use crate::ui::unsaved_guard::GuardedAction;
    move |world: &mut World| {
        let Some(mut drafts) = world.get_resource_mut::<Drafts>() else {
            return;
        };
        match action {
            GuardedAction::PortalTravel { .. } => drafts.let_go_on_leaving([RecordKind::Room]),
            GuardedAction::Logout => drafts.let_go_on_leaving([
                RecordKind::Room,
                RecordKind::Avatar,
                RecordKind::Inventory,
            ]),
            GuardedAction::Quit => {
                #[cfg(not(target_arch = "wasm32"))]
                drafts.forget_now();
            }
        }
    }
}

/// Keeps drafts and asks about them. The app's, not the agent's daemon's.
#[derive(Default)]
pub struct DraftsPlugin {
    /// Where, if not beside the preferences: the render tool's own folder,
    /// for it has no business with a player's drafts.
    #[cfg(not(target_arch = "wasm32"))]
    pub folder: Option<std::path::PathBuf>,
}

impl Plugin for DraftsPlugin {
    fn build(&self, app: &mut App) {
        use crate::ui::people::OffersAnsweredElsewhere;
        let at_the_screen = || not(resource_exists::<OffersAnsweredElsewhere>);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(folder) = &self.folder {
            app.insert_resource(Drafts::with(|| Store::at(folder.clone())));
        }
        app.init_resource::<Drafts>()
            .add_systems(
                Last,
                (keep_drafts, question::mark_question)
                    .chain()
                    .run_if(in_state(AppState::InGame))
                    .run_if(at_the_screen()),
            )
            .add_systems(OnExit(AppState::InGame), leave_drafts)
            .add_systems(
                bevy_egui::EguiPrimaryContextPass,
                (
                    question::show_state,
                    draft_question_ui.run_if(resource_exists::<DraftQuestion>),
                )
                    .in_set(crate::ui::photo::InGameUi)
                    .run_if(in_state(AppState::InGame))
                    .run_if(at_the_screen()),
            );
    }
}

#[cfg(test)]
mod tests;
