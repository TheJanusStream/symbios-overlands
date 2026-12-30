//! The guard in front of every save (#2068): a save must never delete what
//! another session of the same account saved.
//!
//! A save writes whole records and sweeps what they no longer name, so one
//! planned from a copy that has gone stale - yesterday's browser tab, still
//! open beside today's desktop - used to replace the newer world and delete
//! its items, and report success. Three things together close that:
//!
//! - **A mark** ([`SavedMark`]) rides with every record fetched from an
//!   account: which version of it the data server held. It is a claim about
//!   the server's copy, so a save compares the server's copy NOW with the
//!   mark of the STORED record, never the live one's.
//! - **A read before the write.** A save reads what the account holds first;
//!   where that is neither what the mark names nor something this session
//!   wrote itself, nothing is written and the outcome is a
//!   [`SaveOutcome::Changed`], which the UI asks a person about
//!   (`ui::other_session`) and the agent is told in words.
//! - **`swapCommit`** on the write: the data server refuses a batch when the
//!   account moved on since the read ([`WriteRefusal::Swapped`]), so a save
//!   landing between the read and the write is refused rather than lost. The
//!   account moves on for unrelated reasons too - a post, a like - so a
//!   refused save starts over from the read ([`MAX_SWAP_ATTEMPTS`]) and asks
//!   only if the record itself changed.
//!
//! A save of several batches moves the account itself with each one; it
//! follows its own writes by the commit each answer names ([`Committer`]).
//!
//! The same read answers a second question (finding 5 of the 2026-12-24
//! safety review): whether the saved copy holds fields a NEWER build wrote
//! and this one would drop. Each save signs what it writes with its build
//! ([`WRITTEN_BY`]), and [`lost_fields`] names what this build's own reader
//! and writer lose of a record signed by the same or a newer one.

use crate::pds::signed_post::SignedPost;
use std::collections::BTreeMap;

use bevy_symbios_multiuser::auth::AtprotoSession;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::xrpc::{
    FetchError, RepoWrite, WriteRefusal, XrpcError, apply_writes_on, decode_record_json,
};

/// How often one save starts over because the account moved under it. Each
/// round reads and plans again, so a busy account costs requests, never
/// work; past this the save fails like any other and stays retryable.
pub(crate) const MAX_SWAP_ATTEMPTS: usize = 4;

/// What a save that was refused [`MAX_SWAP_ATTEMPTS`] times over says.
pub(crate) const ACCOUNT_BUSY: &str = "Your account was being written to by something else the \
     whole time, so nothing was saved here. Try again in a moment.";

/// The field a save signs its records with: the version of the build that
/// wrote them. Written into the wire value alone, never into a record type:
/// it says who wrote the copy on the server, which no copy in memory is.
pub(crate) const WRITTEN_BY: &str = "written_by";

/// This build's own signature.
pub const THIS_BUILD: &str = env!("CARGO_PKG_VERSION");

// ---------------------------------------------------------------------------
// Marks
// ---------------------------------------------------------------------------

/// Which version of one record: the CID the data server gave it, and a
/// fingerprint of its content where this client had the whole of it.
///
/// Two halves because neither side always has both. The server names a CID
/// for what it holds; this client cannot compute one for what it just wrote,
/// so its own writes are known by content.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RecordMark {
    cid: Option<String>,
    print: Option<u64>,
}

impl RecordMark {
    /// The mark of a record as the server answered it.
    pub(crate) fn read(cid: Option<String>, value: &Value) -> Self {
        Self {
            cid,
            print: Some(print_of(value)),
        }
    }

    /// The mark of a record known by its CID alone, its content not kept.
    pub fn of_cid(cid: Option<String>) -> Self {
        Self { cid, print: None }
    }

    /// The mark of a record this client wrote.
    pub fn wrote(value: &Value) -> Self {
        Self {
            cid: None,
            print: Some(print_of(value)),
        }
    }

    /// The fingerprint of the content, where this client had it.
    pub(crate) fn print(&self) -> Option<u64> {
        self.print
    }

    /// Whether the two are known to say the same, word for word.
    pub(crate) fn same_content(&self, other: &Self) -> bool {
        self.print.is_some() && self.print == other.print
    }

    /// Whether two sets of marks are known to name the same saved copy, record
    /// by record. Not when one names a record the other does not, not when
    /// neither names any - and, other than for a save, not when two marks
    /// have nothing in common to compare: a question too many is asked once,
    /// a newer copy hidden is lost (#2082).
    pub fn same_copies(a: &BTreeMap<String, Self>, b: &BTreeMap<String, Self>) -> bool {
        !a.is_empty()
            && a.len() == b.len()
            && a.iter()
                .all(|(key, mark)| b.get(key).is_some_and(|other| mark.known_same(other)))
    }

    fn known_same(&self, other: &Self) -> bool {
        let common = (self.cid.is_some() && other.cid.is_some())
            || (self.print.is_some() && other.print.is_some());
        common && self.same(other)
    }

    /// Whether the two name the same version. By CID where both have one,
    /// else by content; two marks with nothing in common to compare say
    /// nothing, and a guard that asked on nothing would ask on every save to
    /// a server that leaves the CIDs out.
    fn same(&self, other: &Self) -> bool {
        match (&self.cid, &other.cid) {
            (Some(a), Some(b)) => a == b,
            _ => match (self.print, other.print) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            },
        }
    }
}

/// What this session knows of the copy its account holds: which version of
/// each record it read or last wrote, by `collection/rkey`, and what it has
/// tried to write since.
///
/// It rides on the record it describes (`serde(skip)`), so whatever replaces
/// `StoredRoomRecord` from a fetch - the loader, a journey, a reload -
/// replaces the mark in the same move and none of them can forget to. A
/// default mark is "never read a saved copy": a first save goes out under
/// it, and a save that then finds one asks.
#[derive(Clone, Debug, Default)]
pub struct SavedMark {
    held: BTreeMap<String, RecordMark>,
    /// Fingerprints of what this session tried to write since `held` was
    /// true. A save whose answer was lost may have landed; without these the
    /// retry would take this session's own write for another's.
    tried: Vec<u64>,
    /// The person was told what this build drops of the saved copy and said
    /// to save anyway. Holds for this copy: a fresh fetch asks again.
    accepts_loss: bool,
}

/// Where a copy came from is no part of what it says: two records that say
/// the same are equal, whichever read brought them.
impl PartialEq for SavedMark {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl SavedMark {
    /// The key a record's mark is kept under.
    pub(crate) fn key(collection: &str, rkey: &str) -> String {
        format!("{collection}/{rkey}")
    }

    /// What the server is known to hold, by `collection/rkey`: what a draft
    /// remembers of the copy it was made on (#2082).
    pub fn held(&self) -> &BTreeMap<String, RecordMark> {
        &self.held
    }

    /// Note that the server holds `mark` at `key`.
    pub fn note(&mut self, key: String, mark: RecordMark) {
        self.held.insert(key, mark);
    }

    /// Take over what `read` knows of the wardrobe body at `rkey`: this
    /// record wears that one from now on, as the list held it (#2088). A body
    /// `read` does not know is not known here either.
    pub fn note_wardrobe_body(&mut self, read: &Self, rkey: &str) {
        let key = Self::key(super::WARDROBE_COLLECTION, rkey);
        match read.held.get(&key) {
            Some(mark) => self.held.insert(key, mark.clone()),
            None => self.held.remove(&key),
        };
    }

    /// Note a write this session is about to try, whose answer may be lost.
    pub fn note_attempt(&mut self, prints: impl IntoIterator<Item = u64>) {
        /// Enough for a long evening of failed saves; the oldest go first.
        const KEPT: usize = 2048;
        self.tried.extend(prints);
        let over = self.tried.len().saturating_sub(KEPT);
        self.tried.drain(..over);
    }

    /// Whether `print` is something this session tried to write.
    pub(crate) fn tried(&self, print: u64) -> bool {
        self.tried.contains(&print)
    }

    /// Whether anything was tried since the server's copy was last known.
    pub(crate) fn has_tried(&self) -> bool {
        !self.tried.is_empty()
    }

    /// Whether no saved copy was ever read or written: a first save is
    /// still to come. A save that was tried and failed leaves it so.
    pub fn is_blank(&self) -> bool {
        self.held.is_empty()
    }

    /// What a save leaves behind, for the tests of what asks for it.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn of_a_save() -> Self {
        let mut mark = Self::default();
        mark.note(Self::key("world", "self"), RecordMark::of_cid(None));
        mark
    }

    /// Whether this session has read (or written) the record at `key`.
    pub(crate) fn knows(&self, key: &str) -> bool {
        self.held.contains_key(key)
    }

    /// Whether `found`, the server's copy at `key` now, is one this session
    /// knows: the one it read, or one it wrote.
    pub(crate) fn is_ours(&self, key: &str, found: &RecordMark) -> bool {
        self.held.get(key).is_some_and(|held| held.same(found))
            || found.print.is_some_and(|print| self.tried.contains(&print))
    }

    /// Say that saving over fields only a newer build knows is accepted.
    pub fn accept_loss(&mut self) {
        self.accepts_loss = true;
    }

    pub fn accepts_loss(&self) -> bool {
        self.accepts_loss
    }
}

/// A fingerprint of a record's content, the same whichever order its keys
/// were written in.
pub fn print_of(value: &Value) -> u64 {
    fn write(value: &Value, out: &mut String) {
        match value {
            Value::Object(map) => {
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort_unstable();
                out.push('{');
                for key in keys {
                    out.push_str(&Value::from(key.as_str()).to_string());
                    out.push(':');
                    write(&map[key], out);
                    out.push(',');
                }
                out.push('}');
            }
            Value::Array(items) => {
                out.push('[');
                for item in items {
                    write(item, out);
                    out.push(',');
                }
                out.push(']');
            }
            leaf => out.push_str(&leaf.to_string()),
        }
    }
    let mut canonical = String::new();
    write(value, &mut canonical);
    crate::seeded::fnv1a_64(&canonical)
}

// ---------------------------------------------------------------------------
// Outcomes
// ---------------------------------------------------------------------------

/// How a save that met no error ended.
#[derive(Debug)]
pub enum SaveOutcome<R> {
    /// It landed (or the account already held exactly this).
    Landed {
        /// What the server holds now.
        mark: SavedMark,
        /// What another session had changed and this one had not touched:
        /// left as it is on the account, for this session to take up. The
        /// inventory's alone, whose items stand each for itself.
        adopted: Option<Box<R>>,
    },
    /// Nothing was written: another session saved since this one loaded.
    Changed(Box<ChangedElsewhere<R>>),
    /// Nothing was written: the saved copy holds fields from a newer build
    /// that this one would drop.
    Newer(NewerCopy),
}

impl<R> Default for SaveOutcome<R> {
    fn default() -> Self {
        Self::landed(SavedMark::default())
    }
}

impl<R> SaveOutcome<R> {
    /// Landed, with nothing of another session's to take up.
    pub(crate) fn landed(mark: SavedMark) -> Self {
        Self::Landed {
            mark,
            adopted: None,
        }
    }
}

/// The copy another session saved, as the refused save found it.
#[derive(Clone, Debug)]
pub struct ChangedElsewhere<R> {
    /// The mark of what was found: answering "keep mine" is saving over
    /// exactly this copy, and a further change asks again.
    pub mark: SavedMark,
    /// The copy itself, or why this build could not read it.
    pub theirs: Result<R, String>,
}

/// What a save would drop of a copy a newer build wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewerCopy {
    /// The build that wrote it.
    pub version: String,
    /// What this build would drop, each named by where it sits.
    pub fields: Vec<String>,
}

impl NewerCopy {
    /// The first few of the fields, and how many more there are.
    pub fn named(&self) -> String {
        name_some(&self.fields, 4)
    }
}

/// `items`, at most `most` of them, and how many more there are.
pub fn name_some(items: &[String], most: usize) -> String {
    let shown = items
        .iter()
        .take(most)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    match items.len().saturating_sub(most) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

/// One record as the server holds it now, whole.
pub(crate) struct Found {
    pub value: Value,
    pub mark: RecordMark,
}

impl Found {
    /// The build that signed it, if one did.
    pub(crate) fn written_by(&self) -> Option<&str> {
        self.value.get(WRITTEN_BY).and_then(Value::as_str)
    }
}

#[derive(Deserialize)]
struct FoundWire {
    #[serde(default)]
    cid: Option<String>,
    value: Value,
}

/// Read `collection/rkey` from `did`'s data server, `None` when there is no
/// such record. As [`super::xrpc::record_exists`], anything but a clear "no
/// such record" is an error: a guess of "absent" would write over a copy.
pub(crate) async fn read_found(
    client: &reqwest::Client,
    (pds, did): (&str, &str),
    collection: &str,
    rkey: &str,
) -> Result<Option<Found>, String> {
    let resp = client
        .get(format!("{pds}/xrpc/com.atproto.repo.getRecord"))
        .query(&[("repo", did), ("collection", collection), ("rkey", rkey)])
        .send()
        .await
        .map_err(|e| format!("reading the saved copy ({collection}/{rkey}): {e}"))?;
    let status = resp.status();
    if status.is_success() {
        let found: FoundWire = decode_record_json(resp)
            .await
            .map_err(|e: FetchError| format!("reading the saved copy ({collection}): {e}"))?;
        let mark = RecordMark::read(found.cid, &found.value);
        return Ok(Some(Found {
            value: found.value,
            mark,
        }));
    }
    if status.as_u16() == 404 {
        return Ok(None);
    }
    let body = super::xrpc::read_capped_text(resp).await;
    if body.contains("RecordNotFound") {
        return Ok(None);
    }
    Err(format!(
        "reading the saved copy ({collection}/{rkey}) failed: {status} - {body}"
    ))
}

#[derive(Deserialize)]
struct LatestCommit {
    cid: String,
}

/// The commit `did`'s repo stands at, to be read BEFORE the records a save
/// is planned from: whatever lands after it makes the write be refused.
///
/// `None` from a server that does not offer the question. The write then
/// goes out without a swap guard, as every write did before #2068 - the
/// comparison of the records themselves still stands, and refusing to save
/// at all would be a worse answer to a missing endpoint.
async fn latest_commit(
    client: &reqwest::Client,
    (pds, did): (&str, &str),
) -> Result<Option<String>, String> {
    let resp = client
        .get(format!("{pds}/xrpc/com.atproto.sync.getLatestCommit"))
        .query(&[("did", did)])
        .send()
        .await
        .map_err(|e| format!("asking your account's data server where it stands: {e}"))?;
    let status = resp.status();
    if status.is_success() {
        let commit: LatestCommit = decode_record_json(resp)
            .await
            .map_err(|e| format!("asking your account's data server where it stands: {e}"))?;
        return Ok(Some(commit.cid));
    }
    let body = super::xrpc::read_capped_text(resp).await;
    let unknown = matches!(status.as_u16(), 404 | 501)
        || serde_json::from_str::<XrpcError>(&body)
            .ok()
            .and_then(|e| e.error)
            .is_some_and(|e| e == "MethodNotImplemented" || e == "XRPCNotSupported");
    if unknown {
        bevy::log::warn!("{pds} does not say where a repo stands; saving without a swap guard");
        return Ok(None);
    }
    Err(format!(
        "asking your account's data server where it stands failed: {status} - {body}"
    ))
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

/// One round of a save: the commit it was planned at, followed through its
/// own batches.
pub(crate) struct Committer<'a, P> {
    client: &'a reqwest::Client,
    pds: &'a str,
    session: &'a AtprotoSession,
    refresh: &'a P,
    at: Option<String>,
}

impl<'a, P: SignedPost> Committer<'a, P> {
    /// Ask where the account stands. Everything the round is planned from is
    /// read after this.
    pub(crate) async fn begin(
        client: &'a reqwest::Client,
        pds: &'a str,
        session: &'a AtprotoSession,
        refresh: &'a P,
    ) -> Result<Self, String> {
        let at = latest_commit(client, (pds, &session.did)).await?;
        Ok(Self {
            client,
            pds,
            session,
            refresh,
            at,
        })
    }

    /// Commit one batch on top of what this round has seen, and stand at the
    /// commit it made. A server that does not name that commit in its answer
    /// is asked for it.
    pub(crate) async fn commit(&mut self, batch: Vec<RepoWrite>) -> Result<(), WriteRefusal> {
        let made = apply_writes_on(
            self.pds,
            self.session,
            self.refresh,
            batch,
            self.at.as_deref(),
        )
        .await?;
        if self.at.is_some() {
            self.at = match made {
                Some(made) => Some(made),
                None => latest_commit(self.client, (self.pds, &self.session.did))
                    .await
                    .map_err(WriteRefusal::Failed)?,
            };
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Fields from a newer build
// ---------------------------------------------------------------------------

/// Whether a record signed `by` came from this build's version or a later
/// one. Only then does a field this build cannot carry mean anything: an
/// older build's record can hold fields that were since retired, and those
/// are meant to go.
pub(crate) fn may_hold_newer_fields(by: Option<&str>) -> bool {
    against_this_build(by).is_some_and(std::cmp::Ordering::is_ge)
}

/// Whether `by` names a later version than this build's.
pub fn is_later_build(by: &str) -> bool {
    against_this_build(Some(by)).is_some_and(std::cmp::Ordering::is_gt)
}

/// How the version `by` stands to this build's; `None` where it is none.
fn against_this_build(by: Option<&str>) -> Option<std::cmp::Ordering> {
    fn parts(version: &str) -> Option<[u64; 3]> {
        let core = version.split(['-', '+']).next()?;
        let mut out = [0; 3];
        let mut given = core.split('.');
        for slot in &mut out {
            *slot = given.next()?.parse().ok()?;
        }
        Some(out)
    }
    Some(parts(by?)?.cmp(&parts(THIS_BUILD)?))
}

/// Sign `value`, a record about to be written, with this build.
pub(crate) fn sign(value: &mut Value) {
    if let Value::Object(map) = value {
        map.insert(WRITTEN_BY.into(), THIS_BUILD.into());
    }
}

/// The fields of `raw` that reading it as a `T` and writing it again drops,
/// each named `at` plus its path. Nothing for a record this build cannot
/// read or write at all: saving over those is refused elsewhere (#1111).
pub(crate) fn lost_fields<T: DeserializeOwned + Serialize>(
    raw: &Value,
    at: &str,
    out: &mut Vec<String>,
) {
    let Ok(read) = T::deserialize(raw) else {
        return;
    };
    let Ok(back) = serde_json::to_value(&read) else {
        return;
    };
    missing_in(raw, &back, at, out);
}

/// Every key of `raw` that `back` lacks, by path. Arrays are compared
/// position by position: this build's readers keep their order.
fn missing_in(raw: &Value, back: &Value, at: &str, out: &mut Vec<String>) {
    match (raw, back) {
        (Value::Object(raw), Value::Object(back)) => {
            for (key, value) in raw {
                if key == WRITTEN_BY {
                    continue;
                }
                match back.get(key) {
                    Some(kept) => missing_in(value, kept, at, out),
                    None => out.push(format!("\"{key}\" in {at}")),
                }
            }
        }
        (Value::Array(raw), Value::Array(back)) => {
            for (raw, back) in raw.iter().zip(back) {
                missing_in(raw, back, at, out);
            }
        }
        _ => {}
    }
}
