//! Where drafts are kept: on this machine, and nowhere else (#2082).
//!
//! On the desktop a draft is two files in the account's own folder beside
//! the preferences, readable by this user alone; in a browser two entries of
//! the site's own storage (`geodata::store_browser`, the Cache API,
//! which holds megabytes where `localStorage` holds five and does not stall
//! the page). Everything here runs on the IO pool, never in a frame.
//!
//! Two texts, because the second hardly ever changes: the *draft*, and the
//! *base* - the saved copy the draft was made on, which is what lets the
//! question name what a newer saved copy holds. The draft names its base,
//! so a pair torn by a crash between the two writes is seen for one.
//!
//! Two windows of one account share a slot, so a draft is signed by the
//! session that wrote it, and a session throws away what it knows alone: its
//! own, or the one it asked its owner about. A window that changed nothing
//! and signs out would otherwise take the other one's evening along.

use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;

use crate::diagnostics::event::RecordKind;

/// Which draft: an account's, of one of its records. A world's draft is its
/// owner's - nobody else can edit it - so the account names the world too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Slot {
    pub account: String,
    pub kind: RecordKind,
}

/// The two texts of a slot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Texts {
    pub draft: String,
    pub base: Option<String>,
}

/// Why a slot could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Unread {
    /// What is there is no text, and will not be one tomorrow.
    Garbled(String),
    /// The storage did not answer. What is there may be good, and nobody has
    /// seen it: nothing may be written over it.
    Refused(String),
}

/// What a write puts down: the draft, and the base where it is a new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Draft,
    Base,
}

/// Whether the draft whose first line is `head` was written by one of
/// `sessions`.
fn signed_by(head: &str, sessions: &[&str]) -> bool {
    #[derive(Deserialize)]
    struct Signed {
        session: String,
    }
    serde_json::from_str(head).is_ok_and(|Signed { session }| sessions.contains(&session.as_str()))
}

/// A name no other session has, on this machine or another.
fn new_session() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    let chance = {
        use std::hash::BuildHasher as _;
        std::hash::RandomState::new().hash_one(std::process::id())
    };
    // The browser's `RandomState` is the same in every tab.
    #[cfg(target_arch = "wasm32")]
    let chance = (js_sys::Math::random() * (1_u64 << 53) as f64) as u64;
    let now = crate::diagnostics::log::wall_now_ms().unwrap_or_default();
    format!("{now:x}-{chance:x}")
}

impl Slot {
    fn stem(&self) -> &'static str {
        match self.kind {
            RecordKind::Room => "world",
            RecordKind::Avatar => "avatar",
            RecordKind::Inventory => "inventory",
        }
    }
}

/// A handle on the storage. Cheap to clone into a task.
#[derive(Clone, Debug)]
pub(super) struct Store {
    #[cfg(not(target_arch = "wasm32"))]
    root: Option<std::path::PathBuf>,
    /// Raised by every forgetting: a write that began before it does not
    /// put back what was thrown away. Held while files are touched, so the
    /// two never interleave.
    epoch: Arc<Mutex<u64>>,
    /// What this session signs its drafts with.
    session: Arc<str>,
}

impl Store {
    /// This machine's own.
    pub fn platform() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            root: crate::prefs::config_dir().map(|dir| dir.join("drafts")),
            epoch: Arc::default(),
            session: new_session().into(),
        }
    }

    /// One in `root`: the tests' and the render tool's.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn at(root: std::path::PathBuf) -> Self {
        Self {
            root: Some(root),
            epoch: Arc::default(),
            session: new_session().into(),
        }
    }

    /// What this session signs its drafts with.
    pub fn session(&self) -> &str {
        &self.session
    }

    /// The number a write started now carries.
    pub fn epoch(&self) -> u64 {
        *self.epoch.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    fn path(&self, slot: &Slot, part: Part) -> Result<std::path::PathBuf, String> {
        let root = self
            .root
            .as_ref()
            .ok_or("this computer has no home folder")?;
        let name = match part {
            Part::Draft => format!("{}.draft", slot.stem()),
            Part::Base => format!("{}.base", slot.stem()),
        };
        // The stem alone could be `.` or `..`; with the ending it cannot.
        let account = format!("{}.d", crate::prefs::account_file_stem(&slot.account));
        Ok(root.join(account).join(name))
    }

    /// What the slot holds; `None` for nothing.
    pub async fn read(&self, slot: &Slot) -> Result<Option<Texts>, Unread> {
        use std::io::ErrorKind;
        let load = |part| -> Result<Option<String>, Unread> {
            match std::fs::read_to_string(self.path(slot, part).map_err(Unread::Refused)?) {
                Ok(text) => Ok(Some(text)),
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
                Err(e) if e.kind() == ErrorKind::InvalidData => Err(Unread::Garbled(e.to_string())),
                Err(e) => Err(Unread::Refused(e.to_string())),
            }
        };
        self.sweep(slot);
        let Some(draft) = load(Part::Draft)? else {
            return Ok(None);
        };
        // A base that cannot be read costs the question its detail, not the
        // person their draft.
        let base = load(Part::Base).unwrap_or(None);
        Ok(Some(Texts { draft, base }))
    }

    /// Put `texts` down, the base first. Nothing when the slot was forgotten
    /// since `epoch`.
    pub async fn write(&self, slot: &Slot, texts: Texts, epoch: u64) -> Result<(), String> {
        let now = self.epoch.lock().unwrap_or_else(PoisonError::into_inner);
        if *now != epoch {
            return Ok(());
        }
        if let Some(base) = &texts.base {
            write_private(&self.path(slot, Part::Base)?, base)?;
        }
        write_private(&self.path(slot, Part::Draft)?, &texts.draft)
    }

    /// Take away what a program that was stopped in the middle of a write
    /// left beside the slot: megabytes each, and nothing ever reads them. An
    /// hour old, for another window may be writing this moment.
    fn sweep(&self, slot: &Slot) {
        const LEFT_BEHIND: std::time::Duration = std::time::Duration::from_secs(3600);
        let Ok(path) = self.path(slot, Part::Draft) else {
            return;
        };
        let files = path.parent().and_then(|dir| std::fs::read_dir(dir).ok());
        for file in files.into_iter().flatten().flatten() {
            let old = || file.metadata().ok()?.modified().ok()?.elapsed().ok();
            if file.path().extension().is_some_and(|it| it == "tmp")
                && old().is_some_and(|age| age > LEFT_BEHIND)
            {
                let _ = std::fs::remove_file(file.path());
            }
        }
    }

    /// Put away what this version cannot read, where the next draft does not
    /// go over it: a person may still make something of it. Whether the slot
    /// is free now.
    pub async fn set_aside(&self, slot: &Slot) -> bool {
        let _files = self.epoch.lock().unwrap_or_else(PoisonError::into_inner);
        let mut free = true;
        for part in [Part::Draft, Part::Base] {
            let Ok(path) = self.path(slot, part) else {
                return false;
            };
            let mut aside = path.clone().into_os_string();
            // Beside an earlier one, not over it.
            aside.push(format!(".unreadable-{}", super::unix_now()));
            free &= match std::fs::rename(&path, aside) {
                Ok(()) => true,
                Err(e) => e.kind() == std::io::ErrorKind::NotFound,
            };
        }
        free
    }

    /// Throw the slot away if one of `sessions` wrote what is in it.
    pub async fn forget(&self, slot: &Slot, sessions: &[&str]) {
        self.forget_now(slot, sessions);
    }

    /// [`Self::forget`] before this returns: for a program about to end.
    pub fn forget_now(&self, slot: &Slot, sessions: &[&str]) {
        use std::io::BufRead as _;
        let mut now = self.epoch.lock().unwrap_or_else(PoisonError::into_inner);
        *now += 1;
        let Ok(draft) = self.path(slot, Part::Draft) else {
            return;
        };
        let mut head = String::new();
        let read = std::fs::File::open(&draft)
            .and_then(|file| std::io::BufReader::new(file).read_line(&mut head));
        if read.is_err() || !signed_by(&head, sessions) {
            return;
        }
        let _ = std::fs::remove_file(draft);
        if let Ok(base) = self.path(slot, Part::Base) {
            let _ = std::fs::remove_file(base);
        }
    }
}

/// Write `text` whole or not at all, for this user's eyes only: the world is
/// going to be public, but what somebody is still at is theirs.
#[cfg(not(target_arch = "wasm32"))]
fn write_private(path: &std::path::Path, text: &str) -> Result<(), String> {
    use std::io::Write as _;
    let dir = path.parent().ok_or("a draft has a folder")?;
    let mut make = std::fs::DirBuilder::new();
    make.recursive(true);
    let mut open = std::fs::OpenOptions::new();
    open.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
        make.mode(0o700);
        open.mode(0o600);
    }
    make.create(dir).map_err(|e| e.to_string())?;
    let mut beside = path.as_os_str().to_owned();
    beside.push(format!(".{}.tmp", std::process::id()));
    let written = open.open(&beside).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        // A rename may reach the disk before the bytes do; after a power cut
        // that is an empty draft where a good one was.
        file.sync_all()
    });
    written
        .and_then(|()| std::fs::rename(&beside, path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&beside);
            e.to_string()
        })
}

#[cfg(target_arch = "wasm32")]
impl Store {
    /// The site's cache for drafts. The number is the format's.
    const CACHE: &'static str = "symbios-drafts-1";

    fn url(slot: &Slot, part: Part) -> String {
        let account: String = js_sys::encode_uri_component(&slot.account).into();
        let part = match part {
            Part::Draft => "draft",
            Part::Base => "base",
        };
        // Never fetched: a cache entry's key has to be an address, and the
        // `.invalid` name can be nobody's.
        format!("https://drafts.invalid/{account}/{}/{part}", slot.stem())
    }

    /// What the slot holds; `None` for nothing.
    pub async fn read(&self, slot: &Slot) -> Result<Option<Texts>, Unread> {
        async fn load(url: &str) -> Result<Option<String>, Unread> {
            match crate::geodata::store_browser::look(Store::CACHE, url).await {
                Ok(Some((_, body))) => String::from_utf8(body)
                    .map(Some)
                    .map_err(|e| Unread::Garbled(e.utf8_error().to_string())),
                Ok(None) => Ok(None),
                Err(reason) => Err(Unread::Refused(reason.into())),
            }
        }
        let Some(draft) = load(&Self::url(slot, Part::Draft)).await? else {
            return Ok(None);
        };
        // A base that cannot be read costs the question its detail, not the
        // person their draft.
        let base = load(&Self::url(slot, Part::Base)).await.unwrap_or(None);
        Ok(Some(Texts { draft, base }))
    }

    /// Put `texts` down, the base first. Nothing when the slot was forgotten
    /// since `epoch`.
    pub async fn write(&self, slot: &Slot, texts: Texts, epoch: u64) -> Result<(), String> {
        for (part, text) in [(Part::Base, texts.base), (Part::Draft, Some(texts.draft))] {
            let Some(text) = text else { continue };
            if self.epoch() != epoch {
                return Ok(());
            }
            let kept = crate::geodata::store_browser::write(
                Self::CACHE,
                &Self::url(slot, part),
                text.as_bytes(),
                0,
            )
            .await;
            if !kept {
                return Err("this browser keeps nothing for this page".into());
            }
        }
        // Forgotten while the browser was writing: take it back out.
        if self.epoch() != epoch {
            self.remove(slot).await;
        }
        Ok(())
    }

    /// Put away what this version cannot read, where the next draft does not
    /// go over it. Whether the slot is free now: with the storage full there
    /// is no second place, and what is there stays there.
    pub async fn set_aside(&self, slot: &Slot) -> bool {
        use crate::geodata::store_browser::{look, write};
        let now = super::unix_now();
        for part in [Part::Draft, Part::Base] {
            let url = Self::url(slot, part);
            let aside = format!("{url}-unreadable-{now}");
            let copied = match look(Self::CACHE, &url).await {
                Ok(Some((at, body))) => write(Self::CACHE, &aside, &body, at).await,
                Ok(None) => true,
                Err(_) => false,
            };
            if !copied {
                return false;
            }
        }
        self.remove(slot).await;
        true
    }

    /// Throw the slot away if one of `sessions` wrote what is in it.
    pub async fn forget(&self, slot: &Slot, sessions: &[&str]) {
        *self.epoch.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        if let Ok(Some(texts)) = self.read(slot).await
            && signed_by(texts.draft.lines().next().unwrap_or_default(), sessions)
        {
            self.remove(slot).await;
        }
    }

    async fn remove(&self, slot: &Slot) {
        for part in [Part::Draft, Part::Base] {
            crate::geodata::store_browser::remove(Self::CACHE, &Self::url(slot, part)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::tasks::block_on;

    /// A folder of this test's own, gone with it.
    struct Folder(std::path::PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("overlands-drafts-{name}-{}", std::process::id()));
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn slot(account: &str, kind: RecordKind) -> Slot {
        Slot {
            account: account.into(),
            kind,
        }
    }

    fn texts(draft: &str, base: Option<&str>) -> Texts {
        Texts {
            draft: draft.into(),
            base: base.map(str::to_owned),
        }
    }

    /// Two accounts and three records on one machine: each finds its own
    /// draft and nobody else's, whatever is in the account's name.
    #[test]
    fn every_account_and_record_has_a_draft_of_its_own() {
        let folder = Folder::new("own");
        let store = Store::at(folder.0.clone());
        let slots = [
            slot("did:plc:alice", RecordKind::Room),
            slot("did:plc:alice", RecordKind::Avatar),
            slot("did:plc:bob", RecordKind::Room),
            slot("did:web:example.com:..:..:x", RecordKind::Inventory),
        ];
        let draft = |n| format!("{{\"session\":\"{}\"}}\ndraft {n}", store.session());
        for (n, slot) in slots.iter().enumerate() {
            assert_eq!(block_on(store.read(slot)), Ok(None), "nothing yet");
            let texts = texts(&draft(n), Some(&format!("base {n}")));
            block_on(store.write(slot, texts, store.epoch())).expect("written");
        }
        for (n, slot) in slots.iter().enumerate() {
            let found = block_on(store.read(slot)).expect("read").expect("there");
            assert_eq!(found, texts(&draft(n), Some(&format!("base {n}"))));
        }
        block_on(store.forget(&slots[0], &["another window"]));
        assert!(
            block_on(store.read(&slots[0])).expect("read").is_some(),
            "only who wrote a draft, or asked about it, throws it away"
        );
        block_on(store.forget(&slots[0], &[store.session()]));
        assert_eq!(block_on(store.read(&slots[0])), Ok(None));
        assert!(block_on(store.read(&slots[1])).expect("read").is_some());
        assert!(block_on(store.read(&slots[2])).expect("read").is_some());
    }

    /// A draft thrown away stays away, though a write of it was already on
    /// its way when the person said so.
    #[test]
    fn a_write_under_way_does_not_bring_a_discarded_draft_back() {
        let folder = Folder::new("race");
        let store = Store::at(folder.0.clone());
        let slot = slot("did:plc:alice", RecordKind::Room);
        let started = store.epoch();
        store.forget_now(&slot, &[store.session()]);
        block_on(store.write(&slot, texts("late", None), started)).expect("quietly nothing");
        assert_eq!(block_on(store.read(&slot)), Ok(None));
    }

    /// A draft is one person's unfinished work: nobody else on the machine
    /// reads it.
    #[cfg(unix)]
    #[test]
    fn a_draft_is_for_its_own_users_eyes() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = Folder::new("private");
        let store = Store::at(folder.0.clone());
        let slot = slot("did:plc:alice", RecordKind::Room);
        block_on(store.write(&slot, texts("mine", None), store.epoch())).expect("written");
        let path = store.path(&slot, Part::Draft).expect("a path");
        let mode = |path: &std::path::Path| {
            std::fs::metadata(path).expect("there").permissions().mode() & 0o777
        };
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().expect("a folder")), 0o700);
    }
}
