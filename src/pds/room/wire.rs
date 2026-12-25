//! The room record on the wire: how it is fetched from and published to a
//! PDS, and the #697 split-wire plan that decides what a publish actually
//! writes.
//!
//! A room that fits inside one record is written as one record. A room that
//! does not is written as a **manifest** - the `self` record carrying the
//! environment plus a map of generator name to child rkey - with one
//! content-addressed child record per generator ([`child_rkey`]). The read
//! side ([`fetch_room_record`]) joins them back into the single
//! [`RoomRecord`] the rest of the app knows, so nothing downstream can tell
//! which shape a room arrived in.
//!
//! Split out of `pds/room.rs` by #1159, which was the record lexicon, this
//! planner and a six-hundred-line seeded-world assembler in one file. The
//! record's shape and the transport that carries it are related; the
//! *derivation* of a seeded world is not, and it now lives in
//! [`crate::seeded_defaults::room::build`].
//!
//! The manifest is the source of truth for what a room references - a
//! reference set recomputed from `generators` would miss the opaque refs a
//! newer client wrote and this one cannot decode.
//!
//! A long instance set's copies ride beside the manifest the same way
//! (#1645): in content-addressed parts in
//! [`crate::pds::ROOM_COPIES_COLLECTION`], named in order by the set, which
//! the manifest writes as a placement type of its own ([`super::parts`]).
//! The read side joins them back too.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;
use serde::{Deserialize, Serialize};

use super::parts::{self, ManifestPlacement, RoomCopiesRecord};
use super::{DefaultLanding, Environment, RoomRecord};
use crate::pds::COLLECTION;
use crate::pds::GeoSource;
use crate::pds::contact_effects::ContactEffects;
use crate::pds::generator::{Generator, Placement};
use crate::pds::instances::InstanceCopy;
use crate::pds::save_guard::{
    ACCOUNT_BUSY, ChangedElsewhere, Committer, Found, MAX_SWAP_ATTEMPTS, NewerCopy, RecordMark,
    SaveOutcome, SavedMark, lost_fields, may_hold_newer_fields, print_of, read_found, sign,
};
use crate::pds::xrpc::{
    FetchError, RepoWrite, WriteRefusal, XrpcError, decode_record_json, resolve_pds,
    resolve_pds_outcome,
};

#[derive(Deserialize)]
struct GetRecordResponse {
    /// Which version this is, for the save that may follow (#2068).
    #[serde(default)]
    cid: Option<String>,
    /// Captured raw so both `room/self` shapes - the legacy monolith and
    /// the #697 manifest - decode through [`RoomSelfWire`].
    value: serde_json::Value,
}

// ---------------------------------------------------------------------------
// Split wire format (#697): manifest + content-addressed child generators
// ---------------------------------------------------------------------------

/// One named generator on the wire: a record in
/// [`crate::pds::ROOM_GENERATOR_COLLECTION`] at `rkey =` [`child_rkey`].
/// Immutable by construction - the rkey is a hash of this exact content,
/// so editing a generator publishes a *new* child and retires the old one.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RoomGeneratorRecord {
    #[serde(rename = "$type")]
    pub lex_type: String,
    /// The manifest name pointing here. It is part of the hashed body, so
    /// it participates in [`child_rkey`]: two names holding identical
    /// generator content get two children, not one. That is deliberate -
    /// renaming a generator must re-key its child, or a peer that fetched
    /// the old manifest and the new child would render the room under
    /// stale names.
    pub name: String,
    pub generator: Generator,
}

impl RoomGeneratorRecord {
    fn new(name: &str, generator: &Generator) -> Self {
        Self {
            lex_type: crate::pds::ROOM_GENERATOR_COLLECTION.into(),
            name: name.into(),
            generator: generator.clone(),
        }
    }
}

/// Content-addressed record key for a child generator: lowercase hex of
/// `fnv1a_64` over the child's canonical serialized body.
///
/// `Err` when the generator has no body to address - a union arm this build
/// decoded as `Unknown` and cannot write back (#1111). The message is
/// [`unserializable_reason`](crate::pds::record_size::unserializable_reason)'s,
/// so a caller can show it to the owner unchanged.
///
/// "Canonical" is a property the wire types have to earn, not one
/// `serde_json` supplies: it emits struct fields in declaration order but
/// `HashMap` entries in iteration order, which `RandomState` re-seeds per
/// map. Until #1118 the map-bearing generators (LSystem's `materials` and
/// `prop_mappings`, Shape's `materials`) therefore hashed differently on
/// every decode. The fix belongs in the *serializers* - see
/// [`sorted_string_map`](crate::pds::types::sorted_string_map) - because
/// this function must hash the same bytes the batch actually writes; a hash
/// canonicalised on its own would address content nobody stored.
///
/// Content-addressing is what keeps non-atomic reads safe:
/// a manifest can only ever point at children whose bytes cannot change,
/// so a visitor racing a publish sees a fully consistent old or new room,
/// never a half-updated child. It also makes unchanged generators free to
/// republish - same content, same rkey, no write.
pub fn child_rkey(name: &str, generator: &Generator) -> Result<String, String> {
    // Fallible because there is a real answer and it is not a key: a
    // generator this build cannot write back - a union arm decoded to
    // `Unknown` and marked `skip_serializing` (#1111) - has no content to
    // address. Until #1315 this swallowed the error and hashed a sentinel,
    // which meant the one caller that reaches this arm on purpose
    // (`measure_publish`, building a manifest to show the owner the refusal)
    // got a key back that addressed nothing, and every other caller trusted
    // it. The refusal now travels to whoever asked.
    let canonical =
        serde_json::to_string(&RoomGeneratorRecord::new(name, generator)).map_err(|e| {
            crate::pds::record_size::unserializable_reason(
                &format!("room generator \"{name}\""),
                &e.to_string(),
            )
        })?;
    Ok(format!(
        "{:016x}",
        crate::seeded_defaults::fnv1a_64(&canonical)
    ))
}

/// Both shapes `room/self` takes on the wire (#697 version-by-shape): the
/// legacy monolith carries inline `generators`; the manifest instead
/// carries `generator_refs` (name → child rkey). Every field defaults so
/// either shape - or a forward-compat superset - decodes.
#[derive(Deserialize, Default)]
#[serde(default)]
struct RoomSelfWire {
    environment: Environment,
    generators: HashMap<String, Generator>,
    generator_refs: HashMap<String, String>,
    /// Read as they are written, so a set whose copies are kept in parts
    /// can be joined before it is read as a placement ([`parts::join`]).
    placements: Vec<serde_json::Value>,
    traits: HashMap<String, Vec<String>>,
    contact_effects: ContactEffects,
    default_landing: Option<DefaultLanding>,
    geo_source: Option<GeoSource>,
    identity: Option<crate::pds::WorldIdentity>,
}

/// The manifest written to `room/self` since #697: the full record minus
/// generator bodies, which live in content-addressed child records.
/// `generator_refs` and `traits` are `BTreeMap`s so the manifest bytes are
/// canonical - the manifest is not content-addressed, but a peer diffing a
/// re-broadcast room should see byte-equality when nothing changed.
#[derive(Serialize)]
struct RoomManifestOut {
    #[serde(rename = "$type")]
    lex_type: String,
    environment: Environment,
    generator_refs: std::collections::BTreeMap<String, String>,
    placements: Vec<ManifestPlacement>,
    traits: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "ContactEffects::is_default")]
    contact_effects: ContactEffects,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_landing: Option<DefaultLanding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    geo_source: Option<GeoSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    identity: Option<crate::pds::WorldIdentity>,
    /// The parts a long set's copies are kept in (#1645), each with its
    /// set's index and its record key: written beside the manifest, never
    /// in it.
    #[serde(skip)]
    parts: Vec<(usize, String, RoomCopiesRecord)>,
}

impl RoomManifestOut {
    fn from_record(record: &RoomRecord) -> Result<Self, String> {
        // Refs this build could not decode go in FIRST, so a live generator
        // authored under the same name wins (#1175). That collision is the
        // one case where dropping an opaque ref is right: the owner has
        // deliberately put something else at that name, and a manifest must
        // not point two ways at once. Everywhere else the opaque ref rides
        // through untouched, which is what keeps the child referenced and so
        // out of the orphan sweep.
        let mut generator_refs: std::collections::BTreeMap<String, String> =
            record.opaque_refs.clone();
        for (name, generator) in &record.generators {
            generator_refs.insert(name.clone(), child_rkey(name, generator)?);
        }
        let mut placements = Vec::with_capacity(record.placements.len());
        let mut kept_apart = Vec::new();
        let in_parts = parts::kept_in_parts(&record.placements);
        for (index, (placement, in_parts)) in record.placements.iter().zip(in_parts).enumerate() {
            if matches!(placement, Placement::Unknown) {
                return Err(unreadable_placement(index));
            }
            let (written, its_parts) = parts::split(placement, in_parts)?;
            placements.push(written);
            kept_apart.extend(its_parts.into_iter().map(|(key, part)| (index, key, part)));
        }
        Ok(Self {
            lex_type: COLLECTION.into(),
            environment: record.environment.clone(),
            generator_refs,
            placements,
            traits: record
                .traits
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            contact_effects: record.contact_effects.clone(),
            default_landing: record.default_landing,
            geo_source: record.geo_source.clone(),
            identity: record.identity.clone(),
            parts: kept_apart,
        })
    }
}

/// Why this build cannot write `record` whole, or `None` when it can: a
/// placement it read only as `Unknown` (named by its index), or anything
/// else that will not serialize ([`crate::pds::record_size::wire_ready`]).
/// The room's own save asks it first, and so does a world copied into the
/// Inventory (#1839), which must hold the world whole or not at all.
pub(crate) fn write_refused(record: &RoomRecord) -> Option<String> {
    if let Some(index) = record
        .placements
        .iter()
        .position(|placement| matches!(placement, Placement::Unknown))
    {
        return Some(unreadable_placement(index));
    }
    crate::pds::record_size::wire_ready(record, "world").err()
}

/// Why a room holding placement `index`, which this build could not read in
/// full, is not saved (#1111): it would be written back without what this
/// build could not read - for a set kept in parts (#1645), its copies.
fn unreadable_placement(index: usize) -> String {
    format!(
        "placement #{index} could not be read in full: it was saved by a newer version of \
         Overlands, or a record holding its copies is damaged. Update, or remove placement \
         #{index}, and try again."
    )
}

/// Join a decoded `room/self` with the child-generator listing (rkey →
/// `Some(generator)` when this build decoded it, `None` when the record is
/// there but opaque to us) fetched from
/// [`crate::pds::ROOM_GENERATOR_COLLECTION`].
///
/// A ref resolves one of three ways, and the difference matters on the way
/// back out (#1175):
///
/// * **decoded** - merges into `generators` alongside the inline legacy ones.
/// * **listed but undecodable** - recorded in
///   [`RoomRecord::opaque_refs`] so the next publish keeps pointing at it.
///   The room loads without that generator, which is unavoidable; what is
///   avoidable is this client then deleting somebody else's content because
///   it could not read it.
/// * **absent from the listing** - skipped with a warning, as before. A ref
///   pointing at nothing is a torn historical write (or a hostile PDS
///   dropping records); preserving it would carry a dangling ref forever.
///
/// A set whose copies are kept in parts is joined from `copy_parts` (rkey →
/// its copies, `None` where this build cannot read the record) the same
/// three ways ([`parts::join`]), except that a part it cannot read leaves
/// the whole set unread rather than preserved: it is written back whole or
/// not at all. No set is joined past what the sanitiser keeps of it and of
/// the room. A placement that will not read fails the whole room, as it
/// always has.
fn assemble_room(
    wire: RoomSelfWire,
    children: &HashMap<String, Option<Generator>>,
    copy_parts: &HashMap<String, Option<Vec<InstanceCopy>>>,
) -> Result<RoomRecord, serde_json::Error> {
    let RoomSelfWire {
        environment,
        mut generators,
        generator_refs,
        placements,
        traits,
        contact_effects,
        default_landing,
        geo_source,
        identity,
    } = wire;
    let mut opaque_refs = std::collections::BTreeMap::new();
    for (name, rkey) in generator_refs {
        match children.get(&rkey) {
            Some(Some(generator)) => {
                generators.insert(name, generator.clone());
            }
            Some(None) => {
                warn!(
                    "room child generator {rkey} for '{name}' is not decodable by \
                     this build - preserving the reference so a newer client can \
                     still read it"
                );
                opaque_refs.insert(name, rkey);
            }
            None => warn!(
                "room manifest references missing child generator {rkey} for '{name}' - skipping"
            ),
        }
    }
    let mut room_left = crate::pds::sanitize::limits::MAX_ROOM_INSTANCE_COPIES;
    let mut joined = Vec::with_capacity(placements.len());
    for placement in placements {
        let placement = parts::join(placement, copy_parts, room_left)?;
        if let Placement::Instances { copies, .. } = &placement {
            room_left = room_left.saturating_sub(copies.len());
        }
        joined.push(placement);
    }
    let placements = joined;
    Ok(RoomRecord {
        lex_type: COLLECTION.into(),
        environment,
        generators,
        placements,
        traits,
        contact_effects,
        default_landing,
        geo_source,
        identity,
        opaque_refs,
        saved: SavedMark::default(),
    })
}

/// `com.atproto.repo.listRecords` envelope for the child walk. Values stay
/// raw so one foreign / undecodable record degrades instead of failing a
/// page; the rkey is recovered from the record's `at://` URI tail and is
/// kept whether or not the value decodes (#1175).
#[derive(Deserialize)]
struct ListChildrenResponse {
    #[serde(default)]
    records: Vec<ListedChild>,
    cursor: Option<String>,
}

#[derive(Deserialize)]
struct ListedChild {
    uri: String,
    value: serde_json::Value,
}

/// Fold one page of listed children into the rkey → decode-outcome map.
///
/// Split out of the walk so the decode half is testable without a PDS: it
/// is the half that decides whether a child is content we can render or
/// content we must merely preserve, and that decision is the whole of
/// #1175.
///
/// The rkey is keyed from the listed `at://` URI, never from the value -
/// that is the point. `list_attachments` (avatar/wardrobe.rs) takes
/// the same shape for the same reason: a record we cannot read still has
/// to count as PRESENT, or the publish planner will try to create over it
/// and the orphan sweep will delete it.
fn fold_listed_children(records: Vec<ListedChild>, out: &mut HashMap<String, Option<Generator>>) {
    fold_listed(records, out, |value| {
        serde_json::from_value::<RoomGeneratorRecord>(value)
            .ok()
            .map(|child| child.generator)
    });
}

/// Fold one page of listed copy parts (#1645) as the children are folded -
/// a part this build cannot read kept as present, `None` - keeping only the
/// parts in `named`: a fetch reads what the manifest's sets name, and
/// nothing a repo lists beside them.
fn fold_listed_parts(
    records: Vec<ListedChild>,
    out: &mut HashMap<String, Option<Vec<InstanceCopy>>>,
    named: &std::collections::HashSet<String>,
) {
    fold_listed(
        records.into_iter().filter(|rec| {
            rec.uri
                .rsplit('/')
                .next()
                .is_some_and(|rkey| named.contains(rkey))
        }),
        out,
        |value| {
            serde_json::from_value::<RoomCopiesRecord>(value)
                .ok()
                .map(|part| part.copies)
        },
    );
}

/// Fold one page of listed records into rkey → `decode`'s outcome.
fn fold_listed<T>(
    records: impl IntoIterator<Item = ListedChild>,
    out: &mut HashMap<String, Option<T>>,
    decode: impl Fn(serde_json::Value) -> Option<T>,
) {
    for rec in records {
        let Some(rkey) = rec.uri.rsplit('/').next() else {
            continue;
        };
        out.insert(rkey.to_string(), decode(rec.value));
    }
}

/// Walk the child-generator collection for `did`, returning rkey →
/// `Some(generator)` for every child this build decoded and `None` for
/// every child that is there but opaque to us (#1175). Bounded by
/// [`crate::config::state::MAX_ROOM_GENERATOR_PAGES`] pages of 100 so a
/// hostile PDS handing out endless cursors cannot keep the client paging.
///
/// The walk is not reported as complete-or-truncated the way the
/// attachment listing is (#1185), because the room never uses it as
/// evidence of ABSENCE for a delete: every delete in `plan_room_writes`
/// comes out of this listing, so a short walk can only under-delete. It
/// *is* evidence of absence for the create half, and a truncated walk
/// there would emit `#create` over a record that exists - an opaque 500
/// that fails the whole save (#1186). That cannot happen for a legal room:
/// four pages hold 400 records against `sanitize`'s
/// `MAX_GENERATORS = 256` cap, and the surplus is orphan-swept on every
/// publish. It would take a repo that had already accumulated >400
/// children - i.e. a GC that had already failed - to get there.
async fn list_room_children(
    client: &reqwest::Client,
    pds: &str,
    did: &str,
) -> Result<HashMap<String, Option<Generator>>, FetchError> {
    list_records(
        client,
        (pds, did),
        crate::pds::ROOM_GENERATOR_COLLECTION,
        crate::config::state::MAX_ROOM_GENERATOR_PAGES,
        fold_listed_children,
    )
    .await
}

/// Walk the copy-part collection for `did` (#1645) as the children are
/// walked, reading the parts in `named` alone ([`fold_listed_parts`]).
/// Bounded by [`crate::config::state::MAX_ROOM_COPY_PAGES`], which covers
/// the parts of a room at its copy cap twice over: once for its own and
/// once for a torn publish's orphans.
///
/// A walk cut short at that bound is warned of. As the generator walk's
/// (see [`list_room_children`]), a save planned from a short walk could
/// create a part the repo already holds, which fails the save (#1186); it
/// would take a repo already holding more than twice the parts a room at
/// its copy cap keeps - publishes that failed partway, more than once.
async fn list_room_parts(
    client: &reqwest::Client,
    pds: &str,
    did: &str,
    named: &std::collections::HashSet<String>,
) -> Result<HashMap<String, Option<Vec<InstanceCopy>>>, FetchError> {
    list_records(
        client,
        (pds, did),
        crate::pds::ROOM_COPIES_COLLECTION,
        crate::config::state::MAX_ROOM_COPY_PAGES,
        |records, out| fold_listed_parts(records, out, named),
    )
    .await
}

/// The keys of every copy part in `did`'s repo (#1645), read and nothing
/// more: what a save sweeps and a delete removes.
async fn list_room_part_keys(
    client: &reqwest::Client,
    pds: &str,
    did: &str,
) -> Result<std::collections::HashSet<String>, FetchError> {
    let listed = list_records(
        client,
        (pds, did),
        crate::pds::ROOM_COPIES_COLLECTION,
        crate::config::state::MAX_ROOM_COPY_PAGES,
        |records, out| fold_listed(records, out, |_| Some(())),
    )
    .await?;
    Ok(listed.into_keys().collect())
}

/// Walk `collection` in `did`'s repo, at most `max_pages` pages of 100,
/// folding each page into rkey → decode outcome with `fold`.
async fn list_records<T>(
    client: &reqwest::Client,
    (pds, did): (&str, &str),
    collection: &str,
    max_pages: usize,
    fold: impl Fn(Vec<ListedChild>, &mut HashMap<String, Option<T>>),
) -> Result<HashMap<String, Option<T>>, FetchError> {
    let mut children: HashMap<String, Option<T>> = HashMap::new();
    let mut cursor: Option<String> = None;
    for _ in 0..max_pages {
        let url = format!("{}/xrpc/com.atproto.repo.listRecords", pds);
        let mut query: Vec<(&str, String)> = vec![
            ("repo", did.to_string()),
            ("collection", collection.to_string()),
            ("limit", "100".to_string()),
        ];
        if let Some(c) = cursor.take() {
            query.push(("cursor", c));
        }
        let resp = client
            .get(&url)
            .query(&query)
            .send()
            .await
            .map_err(|e| FetchError::Network(e.to_string()))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(FetchError::PdsError(status.as_u16()));
        }
        let page: ListChildrenResponse = decode_record_json(resp).await?;
        let empty_page = page.records.is_empty();
        fold(page.records, &mut children);
        cursor = page.cursor;
        if cursor.is_none() || empty_page {
            return Ok(children);
        }
    }
    warn!("listing {collection} stopped after {max_pages} pages with more to read");
    Ok(children)
}

/// Fetch the room customisation record from the given DID's PDS.
///
/// * `Ok(Some(record))` - the owner has published a record.
/// * `Ok(None)` - the PDS reported there is no record yet (the caller may
///   substitute the default homeworld).
/// * `Err(FetchError)` - transient or permanent failure; the caller must
///   **not** fall through to the default, because doing so risks the user
///   publishing the blank default over their real room on the next save.
///
/// Shape-agnostic since #697: a legacy monolith is returned as-is, while a
/// manifest triggers one additional `listRecords` walk over the
/// child-generator collection before assembly - and one over the copy
/// parts, when a set keeps its copies in them (#1645).
///
/// Note: ATProto's `com.atproto.repo.getRecord` returns `400 RecordNotFound` -
/// NOT `404` - when the record does not exist. We detect that payload
/// explicitly and convert it to `Ok(None)` so the loading state can advance
/// onto the default homeworld instead of hammering the PDS with retries.
pub async fn fetch_room_record(
    client: &reqwest::Client,
    did: &str,
) -> Result<Option<RoomRecord>, FetchError> {
    let pds = resolve_pds_outcome(client, did).await?;
    let url = format!(
        "{}/xrpc/com.atproto.repo.getRecord?repo={}&collection={}&rkey=self",
        pds, did, COLLECTION
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| FetchError::Network(e.to_string()))?;
    let status = resp.status();
    if status.as_u16() == 404 {
        return Ok(None);
    }
    if !status.is_success() {
        // Inspect the error body before surfacing as PdsError - ATProto
        // signals "no such record" via 400 + `error: "RecordNotFound"` in
        // the body, and we must not treat that as a transient retry case.
        // Capped (#1124): a room is fetched from its owner's PDS, which
        // for a portal or gateway visit is a stranger's.
        let body = crate::pds::xrpc::read_capped_text(resp).await;
        if let Ok(xrpc) = serde_json::from_str::<XrpcError>(&body)
            && let Some(err) = xrpc.error.as_deref()
            && (err == "RecordNotFound"
                || (err == "InvalidRequest" && body.contains("RecordNotFound")))
        {
            return Ok(None);
        }
        return Err(FetchError::PdsError(status.as_u16()));
    }
    let wrapper: GetRecordResponse = decode_record_json(resp).await?;
    let mut saved = SavedMark::default();
    saved.note(room_key(), RecordMark::read(wrapper.cid, &wrapper.value));
    let wire: RoomSelfWire =
        serde_json::from_value(wrapper.value).map_err(|e| FetchError::Decode(e.to_string()))?;
    let children = if wire.generator_refs.is_empty() {
        HashMap::new()
    } else {
        list_room_children(client, &pds, did).await?
    };
    let named = parts::named_parts(&wire.placements);
    let copy_parts = if named.is_empty() {
        HashMap::new()
    } else {
        list_room_parts(client, &pds, did, &named).await?
    };
    let mut record = assemble_room(wire, &children, &copy_parts)
        .map_err(|e| FetchError::Decode(e.to_string()))?;
    record.sanitize();
    record.saved = saved;
    Ok(Some(record))
}

/// The key a room's manifest is marked under ([`SavedMark`]). The manifest
/// alone stands for the whole world: every child and copy part it names is
/// addressed by its content, so none can change without it changing.
fn room_key() -> String {
    SavedMark::key(COLLECTION, "self")
}

// ---------------------------------------------------------------------------
// Write: publish room record to the authenticated user's PDS
// ---------------------------------------------------------------------------

/// Serialized size of the largest single record a publish of `record`
/// would write - the manifest, the biggest child generator or the biggest
/// part of a long set's copies. This is the per-record figure the #694 size
/// budget applies to now that the room is split across records (#697).
pub fn max_publish_record_bytes(record: &RoomRecord) -> Option<usize> {
    measure_publish(record).bytes
}

/// Everything the size readout shows for a room (#1207): the largest of
/// the manifest and the child generator records, named the way
/// [`plan_manifest_writes`] names them when it refuses one, and the refusal
/// sentence if any of them cannot be serialized (a generator, placement or
/// material from a newer build - `wire_ready` refuses the same save).
pub fn measure_publish(record: &RoomRecord) -> crate::pds::record_size::SizeReadout {
    let mut readout = crate::pds::record_size::SizeReadout::default();
    // The manifest can only fail to build for one reason - a generator whose
    // body will not serialize - and that is a refusal to *show*, not to
    // propagate: this function exists so the owner sees why Save is disabled.
    // `SizeReadout::refuse` is the seam for exactly that (a refusal decided
    // without serializing), and the per-child loop below names the offender.
    match RoomManifestOut::from_record(record) {
        Ok(manifest) => {
            readout.consider(&manifest, "room manifest");
            for (index, _, part) in &manifest.parts {
                readout.consider(part, &part_label(*index));
            }
        }
        Err(reason) => readout.refuse(reason),
    }
    for (name, generator) in &record.generators {
        readout.consider(
            &RoomGeneratorRecord::new(name, generator),
            &format!("room generator \"{name}\""),
        );
    }
    readout
}

/// How the size readout and the preflight name a part of placement
/// `index`'s copies.
fn part_label(index: usize) -> String {
    format!("copies of placement #{index}")
}

/// `manifest` as a save writes it, signed with this build (#2068).
fn signed_manifest(manifest: &RoomManifestOut) -> Result<serde_json::Value, String> {
    let mut value = serde_json::to_value(manifest).map_err(|e| format!("serialize: {e}"))?;
    sign(&mut value);
    Ok(value)
}

/// The fingerprint of what a save of `record` writes at `room/self`, for a
/// save whose answer never came ([`SavedMark::note_attempt`]). Empty for a
/// record this build cannot write, whose save wrote nothing.
pub fn attempt_prints(record: &RoomRecord) -> Vec<u64> {
    RoomManifestOut::from_record(record)
        .and_then(|manifest| signed_manifest(&manifest))
        .map(|value| vec![print_of(&value)])
        .unwrap_or_default()
}

/// [`plan_manifest_writes`] of `record`'s own manifest.
#[cfg(test)]
fn plan_room_writes(
    record: &RoomRecord,
    existing: (
        &std::collections::HashSet<String>,
        &std::collections::HashSet<String>,
    ),
    manifest_exists: bool,
) -> Result<Vec<Vec<RepoWrite>>, String> {
    let manifest = RoomManifestOut::from_record(record)?;
    let value = signed_manifest(&manifest)?;
    plan_manifest_writes(record, (&manifest, value), existing, manifest_exists)
}

/// Build the ordered `applyWrites` batches that publish `record` as a
/// manifest + content-addressed children (#697) and copy parts (#1645),
/// given the child and part rkeys currently on the PDS and whether
/// `room/self` already exists.
///
/// The plan is: child creates, then the manifest put, then orphan deletes -
/// chunked by [`crate::pds::xrpc::chunk_writes`] to both the write-count
/// commit cap and the request-body byte budget, in that order, so a
/// visitor reading between commits always sees a manifest whose refs all
/// resolve (new children land before the manifest points at them; orphans
/// are only deleted after nothing references them). Unchanged generators
/// cost nothing: same content → same rkey → already in `existing`.
/// Every record written is size-checked against the hard ceiling first.
///
/// The sweep deletes what the manifest being written does not name, another
/// session's new children among them - which is why nothing calls this
/// before [`publish_room_record`] has seen that the saved manifest is the
/// one this session read or wrote (#2068).
fn plan_manifest_writes(
    record: &RoomRecord,
    (manifest, manifest_value): (&RoomManifestOut, serde_json::Value),
    (existing_children, existing_parts): (
        &std::collections::HashSet<String>,
        &std::collections::HashSet<String>,
    ),
    manifest_exists: bool,
) -> Result<Vec<Vec<RepoWrite>>, String> {
    crate::pds::record_size::preflight(manifest, "room manifest")?;

    // Desired child set, deduped by rkey (identical content under two
    // names shares one record) and sorted for a deterministic plan.
    let mut desired: std::collections::BTreeMap<String, RepoWrite> =
        std::collections::BTreeMap::new();
    for (name, generator) in &record.generators {
        let rkey = child_rkey(name, generator)?;
        if existing_children.contains(&rkey) || desired.contains_key(&rkey) {
            continue;
        }
        let child = RoomGeneratorRecord::new(name, generator);
        crate::pds::record_size::preflight(&child, &format!("room generator \"{name}\""))?;
        let value = serde_json::to_value(&child).map_err(|e| format!("serialize: {e}"))?;
        desired.insert(
            rkey.clone(),
            RepoWrite::Create {
                collection: crate::pds::ROOM_GENERATOR_COLLECTION.into(),
                rkey,
                value,
            },
        );
    }
    // A long set's parts (#1645) the same way: each new key once, sorted.
    let mut desired_parts: std::collections::BTreeMap<String, RepoWrite> =
        std::collections::BTreeMap::new();
    for (index, rkey, part) in &manifest.parts {
        if existing_parts.contains(rkey) || desired_parts.contains_key(rkey) {
            continue;
        }
        crate::pds::record_size::preflight(part, &part_label(*index))?;
        let value = serde_json::to_value(part).map_err(|e| format!("serialize: {e}"))?;
        desired_parts.insert(
            rkey.clone(),
            RepoWrite::Create {
                collection: crate::pds::ROOM_COPIES_COLLECTION.into(),
                rkey: rkey.clone(),
                value,
            },
        );
    }
    let creates: Vec<RepoWrite> = desired
        .into_values()
        .chain(desired_parts.into_values())
        .collect();

    // Orphaned means "the manifest we are about to write does not point at
    // it" - read off `manifest.generator_refs`, not recomputed from
    // `record.generators`. The two differ by exactly the opaque refs
    // (#1175): children this build could not decode, which the manifest
    // still names and which must therefore survive the sweep. Deriving the
    // set from the thing actually being written means there is no second
    // place to keep in step.
    //
    // Deletes are still sourced purely from `existing_children`, so a short
    // listing can only leave an orphan for a later sweep - never delete a
    // record the repo does not have. That asymmetry is why this sweep needs
    // no completeness gate, unlike `attachment_retirements`, whose delete
    // set has a derived half the listing cannot vouch for.
    let referenced: std::collections::HashSet<&String> = manifest.generator_refs.values().collect();
    let mut orphans: Vec<&String> = existing_children
        .iter()
        .filter(|rkey| !referenced.contains(*rkey))
        .collect();
    orphans.sort();
    // A part no set names any more goes the same way, read off the parts
    // the manifest being written names.
    let named: std::collections::HashSet<&String> =
        manifest.parts.iter().map(|(_, rkey, _)| rkey).collect();
    let mut orphan_parts: Vec<&String> = existing_parts
        .iter()
        .filter(|rkey| !named.contains(*rkey))
        .collect();
    orphan_parts.sort();
    let deletes: Vec<RepoWrite> = orphans
        .into_iter()
        .map(|rkey| RepoWrite::Delete {
            collection: crate::pds::ROOM_GENERATOR_COLLECTION.into(),
            rkey: rkey.clone(),
        })
        .chain(orphan_parts.into_iter().map(|rkey| RepoWrite::Delete {
            collection: crate::pds::ROOM_COPIES_COLLECTION.into(),
            rkey: rkey.clone(),
        }))
        .collect();

    let manifest_write = if manifest_exists {
        RepoWrite::Update {
            collection: COLLECTION.into(),
            rkey: "self".into(),
            value: manifest_value,
        }
    } else {
        RepoWrite::Create {
            collection: COLLECTION.into(),
            rkey: "self".into(),
            value: manifest_value,
        }
    };

    // Chunk in read-safe order: creates → manifest (+ deletes that fit) →
    // remaining deletes.
    let ordered: Vec<RepoWrite> = creates
        .into_iter()
        .chain(std::iter::once(manifest_write))
        .chain(deletes)
        .collect();
    // Sharing a batch across the create/manifest/delete phases is fine -
    // each applyWrites batch commits atomically, so only the ordering at
    // CHUNK boundaries matters, and the linear order above provides it.
    crate::pds::xrpc::chunk_writes(ordered)
}

/// `true` when `room/self` exists on the PDS in either shape. Publish uses
/// this to pick `applyWrites#create` vs `#update` for the manifest.
async fn room_self_exists(client: &reqwest::Client, pds: &str, did: &str) -> Result<bool, String> {
    let url = format!(
        "{}/xrpc/com.atproto.repo.getRecord?repo={}&collection={}&rkey=self",
        pds, did, COLLECTION
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("existence check: {e}"))?;
    let status = resp.status();
    if status.is_success() {
        return Ok(true);
    }
    if status.as_u16() == 404 {
        return Ok(false);
    }
    let body = crate::pds::xrpc::read_capped_text(resp).await;
    if body.contains("RecordNotFound") {
        return Ok(false);
    }
    Err(format!("existence check failed: {} - {}", status, body))
}

/// Publish the room to the authenticated user's own PDS as a slim manifest
/// plus content-addressed child generator records (#697).
///
/// The write plan diffs the desired child set against a `listRecords` walk
/// of what is actually on the PDS (authoritative - orphans from older
/// writes are GC'd in the same plan) and commits via
/// `com.atproto.repo.applyWrites` in read-safe order: children first, then
/// the manifest, then orphan deletes. A plan that fits one batch (the
/// overwhelmingly common case) is fully atomic; a chunked plan is safe at
/// every commit boundary because manifests only ever reference
/// already-committed, immutable children.
///
/// This replaces the old `putRecord` + delete-then-put 5xx recovery: the
/// manifest is small and schema-stable, and `applyWrites` sidesteps the
/// stale-CID diffing that path worked around.
///
/// `base` is the STORED record's mark: what this session last knew the
/// account to hold. The saved manifest is read before anything is written
/// and compared with it (#2068, [`crate::pds::save_guard`]): another
/// session's save since then ends in [`SaveOutcome::Changed`] with nothing
/// written, and so does one that lands while this save is under way, up to
/// the batch that carries the manifest. After that batch the world IS this
/// session's, and a refused sweep only leaves orphans for a later save.
pub async fn publish_room_record(
    client: &reqwest::Client,
    session: &AtprotoSession,
    refresh: &crate::oauth::OauthRefreshCtx,
    record: &RoomRecord,
    base: &SavedMark,
) -> Result<SaveOutcome<RoomRecord>, String> {
    // Refused before any network I/O, and before `child_rkey` hashes a body
    // it could not write (#1111): a generator, placement or material this
    // build decoded as `Unknown` cannot be re-serialized, and saving anyway
    // would replace the owner's newer content with a husk - the split-wire
    // publish would even GC the original child as an orphan. A placement
    // is named, as a set read without its copies (#1645) can be one.
    if let Some(reason) = write_refused(record) {
        return Err(reason);
    }
    let pds = resolve_pds(client, &session.did)
        .await
        .ok_or_else(|| "Failed to resolve PDS".to_string())?;
    let manifest = RoomManifestOut::from_record(record)?;
    let manifest_value = signed_manifest(&manifest)?;
    let ours = print_of(&manifest_value);

    for _ in 0..MAX_SWAP_ATTEMPTS {
        // Where the account stands, BEFORE what it holds is read: a save
        // landing after this makes the write below be refused.
        let mut round = Committer::begin(client, &pds, session, refresh).await?;
        let found = read_found(client, (&pds, &session.did), COLLECTION, "self").await?;
        if let Some(found) = &found
            && print_of(&found.value) == ours
        {
            // Already there, word for word: an earlier save of this one
            // whose answer was lost, or another session's of the same edits.
            return Ok(SaveOutcome::landed(landed(found.mark.clone())));
        }
        if let Some(found) = &found
            && !base.is_ours(&room_key(), &found.mark)
        {
            match changed_elsewhere(client, &session.did, found).await? {
                Some(changed) => return Ok(SaveOutcome::Changed(Box::new(changed))),
                // Gone again since: look afresh.
                None => continue,
            }
        }

        // What the saved copy holds that this build would drop is read off
        // the same listing the plan needs, and only when it can matter.
        let signed_by = found.as_ref().and_then(Found::written_by);
        let look = may_hold_newer_fields(signed_by) && !base.accepts_loss();
        let children = list_records(
            client,
            (&pds, &session.did),
            crate::pds::ROOM_GENERATOR_COLLECTION,
            crate::config::state::MAX_ROOM_GENERATOR_PAGES,
            |records, out| {
                fold_listed(records, out, |value| {
                    let mut lost = Vec::new();
                    if look {
                        lost_in_child(&value, &mut lost);
                    }
                    Some(lost)
                });
            },
        )
        .await
        // `Display`, whole: the owner's own world, and `Debug` leaves a
        // decoder's message out (#1432).
        .map_err(|e| format!("child listing failed: {e}"))?;
        if look
            && let Some(found) = &found
            && let fields = lost_in_room(&found.value, &children, record)
            && !fields.is_empty()
        {
            return Ok(SaveOutcome::Newer(NewerCopy {
                version: signed_by.unwrap_or_default().to_owned(),
                fields,
            }));
        }
        let existing: std::collections::HashSet<String> = children.into_keys().collect();
        // Listed whether or not a set keeps its copies in parts now: a set that
        // shrank or went leaves parts to sweep (#1645).
        let existing_parts = list_room_part_keys(client, &pds, &session.did)
            .await
            .map_err(|e| format!("copies listing failed: {e}"))?;

        // Plan construction runs every per-record size preflight BEFORE any
        // write lands, so an oversized generator can never leave the room
        // half-published.
        let batches = plan_manifest_writes(
            record,
            (&manifest, manifest_value.clone()),
            (&existing, &existing_parts),
            found.is_some(),
        )?;
        // And a plan that writes copy parts a sign-in may not write is refused
        // before its first batch, not halfway through.
        let writes_parts = batches
            .iter()
            .flatten()
            .any(|write| write.key().0 == crate::pds::ROOM_COPIES_COLLECTION);
        if writes_parts && !may_write_parts(session) {
            return Err(SIGN_IN_AGAIN.into());
        }

        let mut ours_stands = false;
        let mut swapped = false;
        for batch in batches {
            let writes_manifest = batch
                .iter()
                .any(|write| write.key() == (COLLECTION, "self"));
            match round.commit(batch).await {
                Ok(()) => ours_stands |= writes_manifest,
                Err(WriteRefusal::Swapped) => {
                    swapped = true;
                    break;
                }
                Err(WriteRefusal::Failed(reason)) => return Err(reason),
            }
        }
        if ours_stands || !swapped {
            return Ok(SaveOutcome::landed(landed(RecordMark::wrote(
                &manifest_value,
            ))));
        }
    }
    Err(ACCOUNT_BUSY.into())
}

/// The mark of a world whose manifest is `mark`.
fn landed(mark: RecordMark) -> SavedMark {
    let mut saved = SavedMark::default();
    saved.note(room_key(), mark);
    saved
}

/// The world another session saved, for the person to choose about: read
/// whole, as a visit reads it. `None` when it is gone by now. One this build
/// cannot read is still one it must not write over unasked, so its reason
/// goes along in its place; a failed connection is a failed save.
async fn changed_elsewhere(
    client: &reqwest::Client,
    did: &str,
    found: &Found,
) -> Result<Option<ChangedElsewhere<RoomRecord>>, String> {
    match fetch_room_record(client, did).await {
        Ok(Some(theirs)) => Ok(Some(ChangedElsewhere {
            mark: theirs.saved.clone(),
            theirs: Ok(theirs),
        })),
        Ok(None) => Ok(None),
        Err(e) if e.left_unanswered() => Err(format!(
            "another session saved this world since you opened it, and reading that copy \
             failed: {e}"
        )),
        Err(e) => Ok(Some(ChangedElsewhere {
            mark: landed(found.mark.clone()),
            theirs: Err(e.to_string()),
        })),
    }
}

/// What this build drops of one listed child generator, named by the thing
/// it belongs to.
fn lost_in_child(value: &serde_json::Value, out: &mut Vec<String>) {
    let name = value["name"].as_str().unwrap_or("a thing");
    lost_fields::<RoomGeneratorRecord>(value, &format!("\"{name}\""), out);
}

/// Everything a save of `record` by this build would drop of the saved
/// world `raw` that a newer build put there (finding 5 of the 2026-12-24
/// safety review): fields of the manifest, of what it keeps inline, and of
/// the children it names - a child this build reads short is written back
/// short under a new key, and the whole one swept. A thing the owner has
/// since deleted is not counted; it was going anyway.
fn lost_in_room(
    raw: &serde_json::Value,
    children: &HashMap<String, Option<Vec<String>>>,
    record: &RoomRecord,
) -> Vec<String> {
    /// What [`RoomSelfWire`] reads and [`RoomManifestOut`] writes.
    const KNOWN: &[&str] = &[
        "$type",
        "environment",
        "generators",
        "generator_refs",
        "placements",
        "traits",
        "contact_effects",
        "default_landing",
        "geo_source",
        "identity",
        crate::pds::save_guard::WRITTEN_BY,
    ];
    let mut out = Vec::new();
    let Some(map) = raw.as_object() else {
        return out;
    };
    for key in map.keys().filter(|key| !KNOWN.contains(&key.as_str())) {
        out.push(format!("\"{key}\" of the world"));
    }
    let world = "the world's settings";
    lost_fields::<Environment>(&raw["environment"], world, &mut out);
    lost_fields::<ContactEffects>(&raw["contact_effects"], world, &mut out);
    lost_fields::<Option<DefaultLanding>>(&raw["default_landing"], world, &mut out);
    lost_fields::<Option<GeoSource>>(&raw["geo_source"], world, &mut out);
    lost_fields::<Option<crate::pds::WorldIdentity>>(&raw["identity"], world, &mut out);
    for (index, placement) in raw["placements"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        // A set kept in parts reads as `Unknown` here and is passed over:
        // its copies are typed whole or not at all (`parts::join`).
        lost_fields::<Placement>(placement, &format!("placement #{index}"), &mut out);
    }
    for (name, rkey) in raw["generator_refs"].as_object().into_iter().flatten() {
        if record.generators.contains_key(name)
            && let Some(Some(lost)) = rkey.as_str().and_then(|rkey| children.get(rkey))
        {
            out.extend(lost.iter().cloned());
        }
    }
    out
}

/// What a save or a delete that must write copy parts (#1645) says to a
/// sign-in whose grant predates them.
const SIGN_IN_AGAIN: &str = "This sign-in predates a permission saving this world needs - a long \
     set's copies are kept in records of their own: sign out and in again, then try again.";

/// Whether `session` may write copy parts, as far as its grant says
/// ([`grant_covers`]).
fn may_write_parts(session: &AtprotoSession) -> bool {
    grant_covers(
        &session.session.token_set().scope,
        crate::pds::ROOM_COPIES_COLLECTION,
    )
}

/// Whether the grant `scope` covers writing `collection`, as far as it
/// says: a scope that names the collections it may write one by one (#736)
/// must name this one, or every one; a scope naming none - an older broad
/// grant, or a form this build does not read - is left for the PDS to
/// judge, with [`crate::pds::xrpc`]'s hint if it refuses.
pub(crate) fn grant_covers(scope: &str, collection: &str) -> bool {
    let mut named = scope
        .split_whitespace()
        .filter_map(|grant| grant.strip_prefix("repo:"))
        .map(|grant| grant.split('?').next().unwrap_or(grant))
        .peekable();
    if named.peek().is_none() {
        return true;
    }
    named.any(|nsid| nsid == collection || nsid == "*")
}

/// Delete the room from the authenticated user's PDS - the `room/self`
/// manifest (whichever shape it holds) **and** every record in the
/// child-generator and copy-part collections, so a reset cannot strand
/// orphaned children (#697) or parts (#1645). Deletes only what a
/// `listRecords` walk + existence check say is actually there (an
/// `applyWrites#delete` on a missing record fails the whole batch), and
/// deletes the manifest FIRST so an interrupted wipe never leaves a
/// manifest pointing at removed children. A repo with nothing to delete is
/// a clean no-op. A repo holding parts a sign-in may not delete is refused
/// before anything is deleted, so a reset never wipes a room it cannot then
/// finish wiping.
pub async fn delete_room_record(
    client: &reqwest::Client,
    session: &AtprotoSession,
    refresh: &crate::oauth::OauthRefreshCtx,
) -> Result<(), String> {
    let pds = resolve_pds(client, &session.did)
        .await
        .ok_or_else(|| "Failed to resolve PDS".to_string())?;

    let mut deletes: Vec<RepoWrite> = Vec::new();
    if room_self_exists(client, &pds, &session.did).await? {
        deletes.push(RepoWrite::Delete {
            collection: COLLECTION.into(),
            rkey: "self".into(),
        });
    }
    let mut children: Vec<String> = list_room_children(client, &pds, &session.did)
        .await
        .map_err(|e| format!("child listing failed: {e}"))?
        .into_keys()
        .collect();
    children.sort();
    deletes.extend(children.into_iter().map(|rkey| RepoWrite::Delete {
        collection: crate::pds::ROOM_GENERATOR_COLLECTION.into(),
        rkey,
    }));
    let mut copy_parts: Vec<String> = list_room_part_keys(client, &pds, &session.did)
        .await
        .map_err(|e| format!("copies listing failed: {e}"))?
        .into_iter()
        .collect();
    if !copy_parts.is_empty() && !may_write_parts(session) {
        return Err(SIGN_IN_AGAIN.into());
    }
    copy_parts.sort();
    deletes.extend(copy_parts.into_iter().map(|rkey| RepoWrite::Delete {
        collection: crate::pds::ROOM_COPIES_COLLECTION.into(),
        rkey,
    }));

    for batch in crate::pds::xrpc::chunk_writes(deletes)? {
        crate::pds::xrpc::apply_writes(&pds, session, refresh, batch).await?;
    }
    Ok(())
}

/// Force-overwrite the room by wiping manifest + children first, then
/// publishing fresh. Used by the recovery banner's "Reset PDS to default"
/// button, which must work even when the stored record is
/// schema-incompatible with the current build.
pub async fn reset_room_record(
    client: &reqwest::Client,
    session: &AtprotoSession,
    refresh: &crate::oauth::OauthRefreshCtx,
    record: &RoomRecord,
) -> Result<SaveOutcome<RoomRecord>, String> {
    // Size-guard BEFORE the delete: this path removes the stored record
    // first, so an oversized replacement refused only at publish time would
    // already have destroyed the owner's saved room. The publish below
    // re-checks per record; this early manifest-level check just fails fast
    // on the worst case.
    crate::pds::record_size::preflight(&RoomManifestOut::from_record(record)?, "room manifest")?;
    delete_room_record(client, session, refresh).await?;
    publish_room_record(client, session, refresh, record, &SavedMark::default()).await
}

#[cfg(test)]
mod split_wire_tests {
    //! #697 manifest + content-addressed children: the write plan and the
    //! read-side join must be exact inverses, in read-safe order, across
    //! both wire shapes.
    use super::*;
    use crate::pds::generator::GeneratorKind;
    use crate::pds::sanitize::limits;
    use crate::pds::types::{Fp, Fp3};
    use std::collections::HashSet;

    fn cuboid_at(x: f32) -> Generator {
        let mut g = Generator::default_cuboid();
        g.transform.translation.0[0] = x;
        g
    }

    /// #1207, finding 208. Sequence: the readout turns red at "912.4 KiB -
    /// too large to save" and the only guidance is "remove or shrink
    /// content" - nothing says which of forty generators holds the budget,
    /// and the preflight that names it is behind the very Save the ceiling
    /// disables. The measurement names the winner in preflight's words.
    #[test]
    fn measure_publish_names_the_record_that_holds_the_budget() {
        let mut record = RoomRecord::default_for_did("did:plc:measure-test");
        let mut grove = cuboid_at(0.0);
        grove.children = vec![cuboid_at(1.0); 1_500];
        record.generators.insert(String::from("oak_grove"), grove);
        let readout = measure_publish(&record);
        assert_eq!(
            readout.largest.as_deref(),
            Some("room generator \"oak_grove\"")
        );
        assert_eq!(readout.bytes, max_publish_record_bytes(&record));
        assert_eq!(readout.unserializable, None);
        // And when the manifest is the biggest record, it says so - which
        // is when deleting placements DOES move the number.
        record.generators.remove("oak_grove");
        let readout = measure_publish(&record);
        assert!(readout.largest.is_some());
    }

    /// A generator carrying an audio node kind newer than this build's
    /// mirror - the value `SovereignNodeKind::from_native`'s wildcard
    /// produces (#1305 / #1170 finding 105) - is refused everywhere it
    /// could be written, and the one place it is deliberately *not*
    /// refused still keeps its rkeys apart.
    ///
    /// The finding read this as silent data loss. It is not:
    /// `SovereignNodeKind::Unknown` is `skip_serializing`, so the record
    /// stops being writable rather than quietly writing silence, and every
    /// write path says so in the owner's words. What was genuinely
    /// unguarded was the address: `child_rkey` used to hash the empty
    /// string for every such generator, so two of them under different
    /// names addressed one record. Since #1315 there is no address at all,
    /// which is the true answer.
    #[test]
    fn a_generator_this_build_cannot_write_is_refused_and_has_no_address() {
        use crate::pds::audio::{
            SovereignAudioConfig, SovereignAudioPatch, SovereignGraphNode, SovereignNodeGraph,
            SovereignNodeKind,
        };

        fn from_a_newer_build(x: f32) -> Generator {
            let mut g = cuboid_at(x);
            g.audio = SovereignAudioConfig::Patch {
                patch: SovereignAudioPatch {
                    graph: SovereignNodeGraph {
                        nodes: vec![SovereignGraphNode {
                            kind: SovereignNodeKind::Unknown,
                            ..Default::default()
                        }],
                        ..Default::default()
                    },
                    ..Default::default()
                },
            };
            g
        }

        let mut record = RoomRecord::default_for_did("did:plc:unmirrored-node");
        record
            .generators
            .insert(String::from("hum"), from_a_newer_build(0.0));

        // 1. `publish_room_record`'s first act, before any network I/O and
        //    before anything is hashed.
        let refusal = crate::pds::record_size::wire_ready(&record, "world")
            .expect_err("a world holding an unmirrored node kind cannot be written");
        assert!(
            refusal.contains("newer version of Overlands"),
            "save refusal should be the #1111 sentence, got: {refusal}"
        );

        // 2. The owner sees the same refusal in the size gauge rather than
        //    only on a failed Save (#1207) - which is why `measure_publish`
        //    builds a manifest over an unwritable record on purpose, and so
        //    why `child_rkey` must return rather than panic.
        let readout = measure_publish(&record);
        let shown = readout.unserializable.expect("the readout refuses too");
        assert!(
            shown.contains("newer version of Overlands"),
            "readout refusal should be the #1111 sentence, got: {shown}"
        );

        // 3. There is no key for an unwritable child, and since #1315 that
        //    is what the type says. It used to hash a sentinel - first the
        //    empty string, under which every unwritable generator collided
        //    on one rkey and the manifest pointed two names at whichever
        //    won, then a name-keyed one that could not collide but still
        //    addressed nothing. A `Result` says the true thing: ask for the
        //    address of content that cannot be written and you get the
        //    reason, not a number.
        let reason = child_rkey("hum", &from_a_newer_build(0.0))
            .expect_err("an unwritable generator has no address");
        assert!(
            reason.contains("newer version of Overlands"),
            "rkey refusal should be the #1111 sentence, got: {reason}"
        );
        // The plan refuses for the same reason, at the manifest, before any
        // child is written - so a caller that skipped `wire_ready` still
        // cannot half-publish the room.
        let planned = plan_room_writes(&record, (&HashSet::new(), &HashSet::new()), false)
            .expect_err("the plan cannot address the child");
        assert!(planned.contains("newer version of Overlands"), "{planned}");
        // A writable sibling is unaffected.
        assert_eq!(
            child_rkey("hum", &cuboid_at(0.0))
                .expect("a writable generator has an address")
                .len(),
            16
        );
    }

    #[test]
    fn child_rkey_is_content_addressed_hex() {
        let a = cuboid_at(1.0);
        let key = child_rkey("tree", &a).expect("test fixtures are addressable");
        assert_eq!(
            key,
            child_rkey("tree", &a).expect("test fixtures are addressable"),
            "deterministic"
        );
        assert_ne!(
            key,
            child_rkey("bush", &a).expect("test fixtures are addressable"),
            "name participates"
        );
        assert_ne!(
            key,
            child_rkey("tree", &cuboid_at(2.0)).expect("test fixtures are addressable"),
            "content participates"
        );
        assert_eq!(key.len(), 16);
        assert!(
            key.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    /// Build an LSystem generator whose two maps are filled in the order
    /// `rotation` dictates. Same content every time; only the `HashMap`
    /// insertion sequence - and therefore its iteration order - differs.
    fn lsystem_with_maps(rotation: usize) -> Generator {
        let slots: Vec<u16> = vec![7, 1, 900, 42, 3, 250, 11, 65535];
        let props: Vec<u16> = vec![5, 2, 9, 1];
        let mut materials = HashMap::new();
        for i in 0..slots.len() {
            let slot = slots[(i + rotation) % slots.len()];
            materials.insert(
                slot,
                crate::pds::texture::SovereignMaterialSettings {
                    roughness: Fp(slot as f32 / 65535.0),
                    ..Default::default()
                },
            );
        }
        let mut prop_mappings = HashMap::new();
        for i in 0..props.len() {
            let id = props[(i + rotation) % props.len()];
            prop_mappings.insert(id, crate::pds::prim::PropMeshType::Leaf);
        }
        Generator::from_kind(GeneratorKind::LSystem {
            source_code: "A --> F[+A][-A]".into(),
            finalization_code: String::new(),
            iterations: 3,
            seed: 12,
            angle: Fp(25.0),
            step: Fp(1.0),
            width: Fp(0.1),
            elasticity: Fp(0.0),
            tropism: None,
            materials,
            prop_mappings,
            prop_scale: Fp(1.0),
            mesh_resolution: 4,
        })
    }

    /// The whole split-wire scheme rests on same-content-same-rkey, and
    /// before #1118 that silently failed for every generator carrying a map:
    /// `RandomState` re-seeds per map, so two equal `HashMap`s built in one
    /// process iterate differently, serialize to different bytes, and hash
    /// to different rkeys. The room would then re-create every tree on every
    /// save and GC the identical child it had just replaced.
    ///
    /// The sequence that produced it: decode a room, edit anything, publish -
    /// the decode rebuilt `materials` as a fresh map, so no LSystem child
    /// ever matched `existing_children`.
    #[test]
    fn child_rkey_ignores_hashmap_insertion_order() {
        let baseline =
            child_rkey("tree", &lsystem_with_maps(0)).expect("test fixtures are addressable");
        for rotation in 0..50 {
            assert_eq!(
                baseline,
                child_rkey("tree", &lsystem_with_maps(rotation))
                    .expect("test fixtures are addressable"),
                "rotation {rotation} minted a different rkey for identical content"
            );
        }
    }

    /// The rkey is only an address if it addresses the bytes the batch
    /// actually writes. Assert the serialized child - the exact value
    /// `plan_room_writes` hands to `applyWrites` - is byte-identical across
    /// independently built maps, not merely equal-hashing.
    #[test]
    fn child_bytes_are_byte_identical_across_rebuilds() {
        let canonical =
            serde_json::to_string(&RoomGeneratorRecord::new("tree", &lsystem_with_maps(0)))
                .unwrap();
        for rotation in 0..50 {
            let again = serde_json::to_string(&RoomGeneratorRecord::new(
                "tree",
                &lsystem_with_maps(rotation),
            ))
            .unwrap();
            assert_eq!(
                canonical, again,
                "rotation {rotation} wrote different bytes"
            );
        }
        // And the keys really are sorted, not merely stable.
        let mats = canonical
            .split("\"materials\":{")
            .nth(1)
            .expect("materials object");
        let order: Vec<u16> = mats
            .split('}')
            .next()
            .unwrap()
            .split(',')
            .filter_map(|entry| entry.split(':').next())
            .filter_map(|k| k.trim().trim_matches('"').parse::<u16>().ok())
            .collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(order, sorted, "material slots must serialize in key order");
    }

    /// The same defect in the `String`-keyed half: `Shape::materials` is
    /// keyed on the grammar's `Mat("...")` names and derives its serializer,
    /// so it needs the explicit `sorted_string_map` rather than the
    /// `map_u16_as_string` module.
    #[test]
    fn shape_material_names_serialize_sorted() {
        let names = ["stone", "glass", "trim", "roof", "brick"];
        let build = |rotation: usize| {
            let mut materials = HashMap::new();
            for i in 0..names.len() {
                let name = names[(i + rotation) % names.len()];
                materials.insert(
                    name.to_string(),
                    crate::pds::texture::SovereignMaterialSettings::default(),
                );
            }
            Generator::from_kind(GeneratorKind::Shape {
                grammar_source: "Lot --> Extrude(3) Roof".into(),
                root_rule: "Lot".into(),
                footprint: Fp3([4.0, 0.0, 4.0]),
                seed: 3,
                materials,
                round_meshes: Vec::new(),
                solid_meshes: Vec::new(),
            })
        };
        let baseline = child_rkey("hut", &build(0)).expect("test fixtures are addressable");
        for rotation in 0..names.len() {
            assert_eq!(
                baseline,
                child_rkey("hut", &build(rotation)).expect("test fixtures are addressable")
            );
        }
    }

    /// The manifest is not content-addressed, but a peer diffing a
    /// re-broadcast room compares bytes, so `traits` must not shuffle either.
    #[test]
    fn manifest_traits_serialize_sorted() {
        let mut record = RoomRecord::default_for_did("did:plc:traits");
        for name in ["zeta", "alpha", "mid", "beta", "omega"] {
            record
                .traits
                .insert(name.into(), vec![format!("{name}-trait")]);
        }
        let once = serde_json::to_string(
            &RoomManifestOut::from_record(&record).expect("test fixtures are addressable"),
        )
        .unwrap();
        let traits = once.split("\"traits\":{").nth(1).expect("traits object");
        let order: Vec<&str> = traits
            .split('}')
            .next()
            .unwrap()
            .split("],")
            .filter_map(|entry| entry.split(':').next())
            .map(|k| k.trim().trim_matches('"'))
            .collect();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(order, sorted, "trait keys must serialize in key order");
    }

    #[test]
    fn plan_creates_new_skips_existing_and_deletes_orphans() {
        let record = RoomRecord::default_for_did("did:plc:plan");
        // Make one generator "already published": seed the existing set
        // with its content-addressed rkey.
        let (unchanged_name, unchanged_gen) = record
            .generators
            .iter()
            .next()
            .map(|(n, g)| (n.clone(), g.clone()))
            .unwrap();
        let unchanged_rkey =
            child_rkey(&unchanged_name, &unchanged_gen).expect("test fixtures are addressable");
        let orphan_rkey = "00000000deadbeef".to_string();
        let existing: HashSet<String> = [unchanged_rkey.clone(), orphan_rkey.clone()]
            .into_iter()
            .collect();

        // The order asserted below is a property of the whole plan, not of
        // one batch. A default room can sit a few hundred bytes under the
        // request cap and chunk into two (#1347: this DID's room had 245 B of
        // headroom), and chunking must keep children before the manifest
        // before the deletes across the batch boundary too.
        let writes: Vec<RepoWrite> = plan_room_writes(&record, (&existing, &HashSet::new()), true)
            .unwrap()
            .into_iter()
            .flatten()
            .collect();

        // Creates for every generator EXCEPT the unchanged one.
        let creates: Vec<_> = writes
            .iter()
            .filter(|w| matches!(w, RepoWrite::Create { collection, .. } if collection == crate::pds::ROOM_GENERATOR_COLLECTION))
            .collect();
        assert_eq!(creates.len(), record.generators.len() - 1);
        assert!(
            !writes
                .iter()
                .any(|w| matches!(w, RepoWrite::Create { rkey, .. } if *rkey == unchanged_rkey)),
            "unchanged content is free - no rewrite"
        );

        // Manifest is an update (room/self exists) and sits after every
        // create and before every delete.
        let manifest_idx = writes
            .iter()
            .position(|w| matches!(w, RepoWrite::Update { collection, rkey, .. } if collection == COLLECTION && rkey == "self"))
            .expect("manifest update present");
        let last_create = writes
            .iter()
            .rposition(|w| matches!(w, RepoWrite::Create { .. }))
            .unwrap();
        let first_delete = writes
            .iter()
            .position(|w| matches!(w, RepoWrite::Delete { .. }))
            .expect("orphan delete present");
        assert!(last_create < manifest_idx && manifest_idx < first_delete);
        assert!(
            writes
                .iter()
                .any(|w| matches!(w, RepoWrite::Delete { rkey, .. } if *rkey == orphan_rkey)),
            "orphan is GC'd"
        );

        // Fresh repo → the manifest write is a create instead.
        let batches = plan_room_writes(&record, (&HashSet::new(), &HashSet::new()), false).unwrap();
        assert!(batches.iter().flatten().any(|w| matches!(
            w,
            RepoWrite::Create { collection, rkey, .. } if collection == COLLECTION && rkey == "self"
        )));
    }

    #[test]
    fn plan_dedups_identical_content_under_two_names() {
        let mut record = RoomRecord::default_for_did("did:plc:dedup");
        record.generators.clear();
        // The child body embeds the name, so true dedup needs identical
        // (name, content) - which two map keys can't produce. What CAN
        // happen is the same rkey appearing twice via map iteration of
        // equal content+name pairs after a merge; assert the guard holds
        // for the reachable case: one name, one child, and the ref map
        // still covers every generator.
        record.generators.insert("a".into(), cuboid_at(1.0));
        record.generators.insert("b".into(), cuboid_at(1.0));
        let batches = plan_room_writes(&record, (&HashSet::new(), &HashSet::new()), false).unwrap();
        let creates = batches[0]
            .iter()
            .filter(|w| matches!(w, RepoWrite::Create { collection, .. } if collection == crate::pds::ROOM_GENERATOR_COLLECTION))
            .count();
        // Different names → different child bodies → two creates.
        assert_eq!(creates, 2);
    }

    #[test]
    fn plan_chunks_past_the_commit_cap_in_read_safe_order() {
        let mut record = RoomRecord::default_for_did("did:plc:chunk");
        record.generators.clear();
        for i in 0..limits::MAX_GENERATORS {
            record
                .generators
                .insert(format!("g{i:03}"), cuboid_at(i as f32));
        }
        // 256 stale children on the PDS, none referenced.
        let existing: HashSet<String> = (0..limits::MAX_GENERATORS)
            .map(|i| format!("{i:016x}"))
            .collect();

        let batches = plan_room_writes(&record, (&existing, &HashSet::new()), true).unwrap();
        assert!(
            batches
                .iter()
                .all(|b| b.len() <= crate::pds::xrpc::MAX_APPLY_WRITES)
        );
        let flat: Vec<&RepoWrite> = batches.iter().flatten().collect();
        assert_eq!(flat.len(), limits::MAX_GENERATORS * 2 + 1);

        let manifest_idx = flat
            .iter()
            .position(|w| matches!(w, RepoWrite::Update { rkey, .. } if rkey == "self"))
            .unwrap();
        let last_create = flat
            .iter()
            .rposition(|w| matches!(w, RepoWrite::Create { .. }))
            .unwrap();
        let first_delete = flat
            .iter()
            .position(|w| matches!(w, RepoWrite::Delete { .. }))
            .unwrap();
        assert!(
            last_create < manifest_idx && manifest_idx < first_delete,
            "creates → manifest → deletes even across chunk boundaries"
        );
    }

    #[test]
    fn split_publish_reassembles_to_the_same_record() {
        for seed in [0u64, 1, 42, 0xDEAD_BEEF] {
            let record = RoomRecord::default_for_seed(seed, "did:plc:split");
            // Write side.
            let manifest =
                RoomManifestOut::from_record(&record).expect("test fixtures are addressable");
            let children: HashMap<String, Option<Generator>> = record
                .generators
                .iter()
                .map(|(name, g)| {
                    (
                        child_rkey(name, g).expect("test fixtures are addressable"),
                        Some(g.clone()),
                    )
                })
                .collect();
            // Read side: decode the manifest bytes and join the children.
            let wire: RoomSelfWire =
                serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
            assert!(wire.generators.is_empty(), "manifest carries no bodies");
            assert_eq!(wire.generator_refs.len(), record.generators.len());
            let assembled = assemble_room(wire, &children, &HashMap::new()).expect("assembles");
            assert_eq!(
                serde_json::to_value(&assembled).unwrap(),
                serde_json::to_value(&record).unwrap(),
                "seed {seed}: split round-trip diverged"
            );
        }
    }

    /// A geodata source (#1583) rides both shapes `room/self` takes: the
    /// manifest a split publish writes, and the monolith.
    #[test]
    fn a_geo_source_survives_both_wire_shapes() {
        let mut record = RoomRecord::default_for_did("did:plc:geo");
        record.geo_source = Some(crate::pds::GeoSource::berlin(geodata::GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        }));
        let manifest = RoomManifestOut::from_record(&record).expect("addressable");
        let children: HashMap<String, Option<Generator>> = record
            .generators
            .iter()
            .map(|(name, g)| (child_rkey(name, g).expect("addressable"), Some(g.clone())))
            .collect();
        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
        assert_eq!(
            assemble_room(wire, &children, &HashMap::new())
                .expect("assembles")
                .geo_source,
            record.geo_source
        );

        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&record).unwrap()).unwrap();
        assert_eq!(
            assemble_room(wire, &HashMap::new(), &HashMap::new())
                .expect("assembles")
                .geo_source,
            record.geo_source
        );
    }

    #[test]
    fn legacy_monolith_decodes_through_the_wire_shape() {
        let record = RoomRecord::default_for_did("did:plc:legacy");
        // `RoomRecord::serialize` still emits the legacy inline shape - the
        // in-memory model IS the old wire format.
        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&record).unwrap()).unwrap();
        assert!(wire.generator_refs.is_empty());
        let assembled = assemble_room(wire, &HashMap::new(), &HashMap::new()).expect("assembles");
        assert_eq!(
            serde_json::to_value(&assembled).unwrap(),
            serde_json::to_value(&record).unwrap(),
        );
    }

    #[test]
    fn missing_child_skips_that_generator_only() {
        let mut record = RoomRecord::default_for_did("did:plc:missing");
        record.generators.clear();
        record.generators.insert("kept".into(), cuboid_at(1.0));
        record.generators.insert("lost".into(), cuboid_at(2.0));
        let manifest =
            RoomManifestOut::from_record(&record).expect("test fixtures are addressable");
        let children: HashMap<String, Option<Generator>> = [(
            child_rkey("kept", &record.generators["kept"]).expect("test fixtures are addressable"),
            Some(record.generators["kept"].clone()),
        )]
        .into_iter()
        .collect();
        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
        let assembled = assemble_room(wire, &children, &HashMap::new()).expect("assembles");
        assert_eq!(assembled.generators.len(), 1);
        assert!(assembled.generators.contains_key("kept"));
        assert_eq!(assembled.placements.len(), record.placements.len());
    }

    /// #1175 - the whole sequence, end to end: a newer client's child
    /// record lands in the listing in a shape this build cannot decode, and
    /// the next publish from this build must leave it exactly where it is.
    ///
    /// Before the fix the listing dropped the rkey entirely, so
    /// `existing_children` never held it, `assemble_room` never mentioned
    /// it, the manifest was rewritten without its ref, and the owner's
    /// generator was gone from the room with the bytes stranded on the PDS
    /// - invisible to the very orphan sweep that would have tidied them.
    #[test]
    fn an_undecodable_child_is_preserved_across_a_publish() {
        let mut record = RoomRecord::default_for_did("did:plc:opaque");
        record.generators.clear();
        record.generators.insert("mine".into(), cuboid_at(1.0));

        // What the PDS hands back: our own child, plus one written by a
        // client whose child schema this build cannot parse (here: no
        // `name`, which `RoomGeneratorRecord` requires). This is a listing
        // response, not a hand-built map - the decode is the defect.
        let ours =
            child_rkey("mine", &record.generators["mine"]).expect("test fixtures are addressable");
        let theirs = "0123456789abcdef".to_string();
        let did = "did:plc:opaque";
        let coll = crate::pds::ROOM_GENERATOR_COLLECTION;
        let listed = vec![
            ListedChild {
                uri: format!("at://{did}/{coll}/{ours}"),
                value: serde_json::to_value(RoomGeneratorRecord::new(
                    "mine",
                    &record.generators["mine"],
                ))
                .unwrap(),
            },
            ListedChild {
                uri: format!("at://{did}/{coll}/{theirs}"),
                value: serde_json::json!({
                    "$type": coll,
                    "generator": { "$type": "network.symbios.gen.future2027" },
                }),
            },
        ];
        let mut children: HashMap<String, Option<Generator>> = HashMap::new();
        fold_listed_children(listed, &mut children);
        assert_eq!(
            children.get(&theirs),
            Some(&None),
            "the undecodable child is PRESENT with no body, not absent"
        );

        // The manifest the newer client wrote names both.
        let mut manifest =
            RoomManifestOut::from_record(&record).expect("test fixtures are addressable");
        manifest
            .generator_refs
            .insert("theirs".into(), theirs.clone());
        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
        let assembled = assemble_room(wire, &children, &HashMap::new()).expect("assembles");

        // The room loads with one renderable generator and still REFERENCES
        // the other. Losing it from `generators` is unavoidable; losing it
        // from the record is not.
        assert_eq!(assembled.generators.len(), 1);
        assert_eq!(assembled.opaque_refs.get("theirs"), Some(&theirs));
        assert_eq!(
            RoomManifestOut::from_record(&assembled)
                .expect("test fixtures are addressable")
                .generator_refs
                .get("theirs"),
            Some(&theirs),
            "the republished manifest still points at the child we could not read"
        );

        // Now publish it back. `existing_children` is every LISTED rkey,
        // opaque ones included - that is what the fix keys on.
        let existing: HashSet<String> = children.keys().cloned().collect();
        let batches = plan_room_writes(&assembled, (&existing, &HashSet::new()), true).unwrap();
        let writes: Vec<&RepoWrite> = batches.iter().flatten().collect();
        assert!(
            !writes.iter().any(|w| matches!(
                w,
                RepoWrite::Delete { rkey, .. } if *rkey == theirs
            )),
            "the orphan sweep must not delete a child it merely failed to read"
        );
        assert!(
            !writes.iter().any(|w| matches!(
                w,
                RepoWrite::Create { rkey, .. } if *rkey == theirs
            )),
            "and must not #create over it - the record is already there, and \
             applyWrites answers that with an opaque 500 that fails the save"
        );
        // Nothing else regressed: our own unchanged child is still free.
        assert!(!writes.iter().any(|w| matches!(
            w,
            RepoWrite::Create { rkey, .. } if *rkey == ours
        )));
    }

    /// A live generator authored under an opaque ref's name wins, and the
    /// now-unreferenced child becomes a normal orphan. This is the one case
    /// where #1175 deliberately lets the child go: the owner has put
    /// something else at that name, and a manifest cannot point two ways.
    #[test]
    fn a_reused_name_overrides_its_opaque_ref() {
        let mut record = RoomRecord::default_for_did("did:plc:reuse");
        record.generators.clear();
        record.generators.insert("shared".into(), cuboid_at(3.0));
        record
            .opaque_refs
            .insert("shared".into(), "deadbeefdeadbeef".into());

        let refs = RoomManifestOut::from_record(&record)
            .expect("test fixtures are addressable")
            .generator_refs;
        assert_eq!(
            refs.get("shared"),
            Some(
                &child_rkey("shared", &record.generators["shared"])
                    .expect("test fixtures are addressable")
            ),
            "the live generator's rkey, not the opaque one"
        );
        let existing: HashSet<String> = ["deadbeefdeadbeef".to_string()].into_iter().collect();
        let batches = plan_room_writes(&record, (&existing, &HashSet::new()), true).unwrap();
        assert!(batches.iter().flatten().any(|w| matches!(
            w,
            RepoWrite::Delete { rkey, .. } if rkey == "deadbeefdeadbeef"
        )));
    }

    #[test]
    fn max_publish_record_bytes_covers_manifest_and_children() {
        let record = RoomRecord::default_for_did("did:plc:bytes");
        let max = max_publish_record_bytes(&record).unwrap();
        let manifest_bytes = crate::pds::record_size::serialized_record_bytes(
            &RoomManifestOut::from_record(&record).expect("test fixtures are addressable"),
        )
        .unwrap();
        assert!(max >= manifest_bytes);
        for (name, g) in &record.generators {
            let child = crate::pds::record_size::serialized_record_bytes(
                &RoomGeneratorRecord::new(name, g),
            )
            .unwrap();
            assert!(max >= child);
        }
    }

    /// A room of nothing but a set of `n` copies of `post`, each its own
    /// (#1645).
    fn room_with_set(n: usize) -> RoomRecord {
        let mut record = RoomRecord::default_for_did("did:plc:parts");
        record.generators.clear();
        record.placements.clear();
        record.generators.insert("post".into(), cuboid_at(0.0));
        record
            .placements
            .push(crate::pds::generator::Placement::Instances {
                generator_ref: "post".into(),
                transform: crate::pds::TransformData::default(),
                snap_to_terrain: true,
                solid: crate::pds::InstanceSolid::Shell,
                variants: Vec::new(),
                copies: (0..n as i32)
                    .map(|i| InstanceCopy {
                        x_cm: i * 53,
                        z_cm: -i * 17,
                        yaw_ddeg: (i * 11) % 3_600,
                        variant: 0,
                        scale_pm: 1_000,
                        y_cm: 0,
                    })
                    .collect(),
                line: None,
            });
        record
    }

    /// The copies of the set `record` holds last.
    fn last_copies(record: &mut RoomRecord) -> &mut Vec<InstanceCopy> {
        match record.placements.last_mut() {
            Some(crate::pds::generator::Placement::Instances { copies, .. }) => copies,
            _ => panic!("a set"),
        }
    }

    /// The parts a plan creates, by record key, read as the listing reads
    /// them.
    fn created_parts(batches: &[Vec<RepoWrite>]) -> HashMap<String, Option<Vec<InstanceCopy>>> {
        batches
            .iter()
            .flatten()
            .filter_map(|write| match write {
                RepoWrite::Create {
                    collection,
                    rkey,
                    value,
                } if collection == crate::pds::ROOM_COPIES_COLLECTION => {
                    let part: RoomCopiesRecord =
                        serde_json::from_value(value.clone()).expect("a part");
                    Some((rkey.clone(), Some(part.copies)))
                }
                _ => None,
            })
            .collect()
    }

    /// The parts a plan sweeps, by record key.
    fn swept_parts(batches: &[Vec<RepoWrite>]) -> Vec<String> {
        batches
            .iter()
            .flatten()
            .filter_map(|write| match write {
                RepoWrite::Delete { collection, rkey }
                    if collection == crate::pds::ROOM_COPIES_COLLECTION =>
                {
                    Some(rkey.clone())
                }
                _ => None,
            })
            .collect()
    }

    fn children_of(record: &RoomRecord) -> HashMap<String, Option<Generator>> {
        record
            .generators
            .iter()
            .map(|(name, g)| (child_rkey(name, g).expect("addressable"), Some(g.clone())))
            .collect()
    }

    /// #1645: a long set is published as parts created before the manifest
    /// that names them, and the manifest and its parts read back to the
    /// record; a room with no long set writes its placements as it did.
    #[test]
    fn a_long_set_publishes_in_parts_and_reads_back_whole() {
        let plain = RoomRecord::default_for_did("did:plc:parts");
        let manifest = RoomManifestOut::from_record(&plain).expect("addressable");
        assert!(manifest.parts.is_empty());
        assert_eq!(
            serde_json::to_value(&manifest.placements).unwrap(),
            serde_json::to_value(&plain.placements).unwrap(),
            "no long set, no change"
        );

        let record = room_with_set(5_000);
        let batches = plan_room_writes(&record, (&HashSet::new(), &HashSet::new()), false).unwrap();
        let flat: Vec<&RepoWrite> = batches.iter().flatten().collect();
        let manifest_at = flat
            .iter()
            .position(|w| matches!(w, RepoWrite::Create { rkey, .. } if rkey == "self"))
            .expect("the manifest");
        let last_part = flat
            .iter()
            .rposition(|w| matches!(w, RepoWrite::Create { collection, .. } if collection == crate::pds::ROOM_COPIES_COLLECTION))
            .expect("parts");
        assert!(
            last_part < manifest_at,
            "parts land before the manifest names them"
        );
        let parts_written = created_parts(&batches);
        assert!(parts_written.len() >= 2, "{}", parts_written.len());

        let manifest = RoomManifestOut::from_record(&record).expect("addressable");
        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
        assert!(parts::is_in_parts(wire.placements.last().expect("the set")));
        let assembled =
            assemble_room(wire, &children_of(&record), &parts_written).expect("assembles");
        assert_eq!(
            serde_json::to_value(&assembled).unwrap(),
            serde_json::to_value(&record).unwrap()
        );
    }

    /// An edit to one copy of a long set writes the part holding it and
    /// sweeps the part it replaces; the set's other parts are not written
    /// again. A set cut short again keeps its copies inline, and all its
    /// parts are swept.
    #[test]
    fn an_edited_long_set_rewrites_the_part_it_touched() {
        let record = room_with_set(10_000);
        let before: HashSet<String> = RoomManifestOut::from_record(&record)
            .expect("addressable")
            .parts
            .into_iter()
            .map(|(_, rkey, _)| rkey)
            .collect();
        assert!(before.len() >= 4, "{}", before.len());

        let mut edited = record.clone();
        last_copies(&mut edited)[4_000].x_cm += 250;
        let batches = plan_room_writes(&edited, (&HashSet::new(), &before), true).unwrap();
        let created = created_parts(&batches);
        assert!((1..=2).contains(&created.len()), "{}", created.len());
        let swept = swept_parts(&batches);
        assert!((1..=2).contains(&swept.len()), "{}", swept.len());
        assert!(swept.iter().all(|rkey| before.contains(rkey)));

        let mut short = record.clone();
        last_copies(&mut short).truncate(10);
        let batches = plan_room_writes(&short, (&HashSet::new(), &before), true).unwrap();
        assert!(created_parts(&batches).is_empty());
        assert_eq!(swept_parts(&batches).len(), before.len());
    }

    /// A part this build cannot read is present in the listing but unread,
    /// it leaves its set unread, and a room holding a set it cannot read is
    /// not saved: the set is never written back without its copies (#1111).
    #[test]
    fn a_part_this_build_cannot_read_keeps_the_room_from_saving() {
        let record = room_with_set(3_000);
        let manifest = RoomManifestOut::from_record(&record).expect("addressable");
        let unreadable = manifest.parts[0].1.clone();
        let (did, coll) = ("did:plc:parts", crate::pds::ROOM_COPIES_COLLECTION);
        let mut listed: Vec<ListedChild> = manifest
            .parts
            .iter()
            .map(|(_, rkey, part)| ListedChild {
                uri: format!("at://{did}/{coll}/{rkey}"),
                value: if *rkey == unreadable {
                    serde_json::json!({ "$type": coll, "packed": "AAEC" })
                } else {
                    serde_json::to_value(part).unwrap()
                },
            })
            .collect();
        // A part no set names is not read at all.
        listed.push(ListedChild {
            uri: format!("at://{did}/{coll}/feedfacefeedface"),
            value: serde_json::to_value(&manifest.parts[1].2).unwrap(),
        });
        let named: HashSet<String> = manifest
            .parts
            .iter()
            .map(|(_, rkey, _)| rkey.clone())
            .collect();
        let mut listed_parts = HashMap::new();
        fold_listed_parts(listed, &mut listed_parts, &named);
        assert_eq!(
            listed_parts.get(&unreadable),
            Some(&None),
            "present, unread"
        );
        assert!(!listed_parts.contains_key("feedfacefeedface"));

        let wire: RoomSelfWire =
            serde_json::from_value(serde_json::to_value(&manifest).unwrap()).unwrap();
        let assembled =
            assemble_room(wire, &children_of(&record), &listed_parts).expect("assembles");
        assert!(matches!(
            assembled.placements.last(),
            Some(crate::pds::generator::Placement::Unknown)
        ));
        assert!(crate::pds::record_size::wire_ready(&assembled, "world").is_err());
        // The refusal names the placement.
        let why = RoomManifestOut::from_record(&assembled)
            .err()
            .expect("refused");
        assert!(why.contains("placement #0"), "{why}");
    }

    /// A grant that names the collections it may write one by one must name
    /// the copy parts' (or every one); a grant naming none is left for the
    /// PDS to judge.
    #[test]
    fn a_grant_covers_copy_parts_only_where_it_says_so() {
        let copies = crate::pds::ROOM_COPIES_COLLECTION;
        let before = "atproto repo:network.symbios.overlands.room \
                      repo:network.symbios.overlands.room.generator rpc:x?aud=*";
        assert!(!grant_covers(before, copies));
        assert!(grant_covers(&format!("{before} repo:{copies}"), copies));
        assert!(grant_covers(
            &format!("atproto repo:{copies}?action=create"),
            copies
        ));
        assert!(grant_covers("atproto repo:*", copies));
        assert!(grant_covers("atproto transition:generic", copies));
        assert!(grant_covers("", copies));
    }

    /// The size readout weighs each part and names the set whose part is
    /// the largest record.
    #[test]
    fn the_size_readout_names_a_sets_part_when_it_is_the_largest() {
        let record = room_with_set(8_000);
        let readout = measure_publish(&record);
        assert_eq!(readout.largest.as_deref(), Some("copies of placement #0"));
        assert_eq!(readout.bytes, max_publish_record_bytes(&record));
    }
}
