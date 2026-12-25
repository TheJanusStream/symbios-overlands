//! Avatar record - player vessel / body definition.
//!
//! Each player's avatar is published to their own PDS at
//! `collection = network.symbios.overlands.avatar, rkey = self`. The record
//! is split into disjoint halves:
//!
//!   - `body` - which body the avatar wears (#1056), as the open union
//!     [`AvatarBody`]: a **rigged** engine body referenced out of the
//!     cross-app wardrobe (see [`wardrobe`]) plus worn attachment records,
//!     or a **generator** body - a hierarchical
//!     [`super::generator::Generator`] tree (cuboids, capsules, lsystems, …)
//!     using identical machinery to room generators, with avatar-specific
//!     allowed kinds enforced by
//!     [`super::sanitize::sanitize_avatar_visuals`] (no Terrain/Water/
//!     Portal). Remote peers render this.
//!   - `locomotion` - a tagged-union [`LocomotionConfig`] selecting one of
//!     five physics presets (HoverBoat / Humanoid / Airplane / Helicopter /
//!     Car), each carrying its own collider dimensions + tuning. Remote
//!     peers *deserialize but ignore* this - only the local player's
//!     locomotion drives the rigid body.
//!   - `gait` - optional idle-motion tuning for generator bodies.
//!
//! Locomotion presets live in the [`locomotion`] submodule, one file per
//! preset; each parameter struct impls
//! [`locomotion::LocomotionPreset`] so the central enum's `kind_tag`,
//! `display_label`, `sanitize`, and `pickers` dispatch through the trait
//! rather than a hand-maintained `match` ladder.
//!
//! There is no automatic migration, for any generation of this schema: a
//! pre-#1056 record (whose looks lived in a `visuals` field) decodes with
//! [`AvatarBody::Absent`] and the fetch path treats it as "no record",
//! falling through to the cross-app profile and then to
//! [`AvatarRecord::default_for_did`]. Older still - the legacy
//! `network.symbios.avatar.hover_rover` / `…humanoid` era - lands the same
//! place. Old records require a manual republish.

pub mod body;
pub(crate) mod colour;
pub mod default_visuals;
pub mod gait;
pub mod kind;
pub mod livery;
pub mod locomotion;
pub mod parts;
pub mod wardrobe;

pub use body::{
    AvatarBody, GeneratorBody, MAX_AVATAR_ATTACHMENTS, ResolvedAttachment, ResolvedRig, RiggedBody,
};
pub use gait::GaitParams;
pub use kind::RiggedKind;
pub use locomotion::{
    AirplaneParams, CarParams, FlightParams, HelicopterParams, HoverBoatParams, HumanoidParams,
    LocomotionConfig, LocomotionPickerEntry, LocomotionPreset, OnFootShape, fit_on_foot,
};
pub use wardrobe::{
    AttachmentRecord, BEAST_SOCKETS, EngineAvatarRecord, EngineProfileRecord, WINGED_SOCKETS,
    cut_wearers, dresses, offers_socket, socket_label,
};

use super::AVATAR_COLLECTION;
use super::save_guard::RecordMark;
use super::xrpc::{FetchError, XrpcError, decode_record_json, resolve_pds_outcome};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// The root segment every path into an avatar's generator body is
/// addressed under (#1297).
///
/// [`AvatarBody`] carries a single ANONYMOUS root, but the tree widget,
/// the gizmo's face picking and the world compiler's grammar-diagnostic
/// cache all key on `(root, path)` - so they need a stable string, and
/// this is it. It was an associated const on
/// `ui::room::generators::AvatarVisualsTreeSource`, which meant
/// `world_builder::compile` had to reach into a panel module to build a
/// cache key for a record field. The name belongs to the record.
pub const VISUALS_ROOT_NAME: &str = "visuals";

// ---------------------------------------------------------------------------
// AvatarRecord
// ---------------------------------------------------------------------------

/// The top-level avatar record. Stored at
/// `network.symbios.overlands.avatar / self` on the player's PDS.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Resource)]
pub struct AvatarRecord {
    #[serde(rename = "$type")]
    pub lex_type: String,
    /// Which body the avatar wears (#1056): a rigged engine body by
    /// wardrobe reference, or a `Generator` tree. Field-level default so a
    /// pre-#1056 record (which has `visuals` instead) decodes to
    /// [`AvatarBody::Absent`] and the fetch path treats it as "no record" -
    /// the standing no-automatic-migration rule.
    #[serde(default)]
    pub body: AvatarBody,
    /// Physics preset selecting the player's chassis collider + control
    /// scheme + tuning. Local-only - remote peers ignore this.
    pub locomotion: LocomotionConfig,
    /// Idle-motion tuning (bounce / sway / head-turn amplitudes). Optional
    /// on the wire: records published before the field existed (or by
    /// clients that never touched the sliders) omit it, and every peer
    /// falls back to the DID-seeded [`GaitParams::for_seed`] derivation -
    /// identical to the pre-#874 behavior. Field-level `default` (not a
    /// container default) so a present-but-partial record still fails
    /// loudly instead of half-deserializing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gait: Option<GaitParams>,
    /// Which saved copy this record was read from - the record itself, the
    /// worn body and every worn prop (#2068): what a save compares the
    /// account with before it writes, read off the STORED record. Never on
    /// the wire, and no part of what makes two avatars equal.
    #[serde(skip)]
    pub saved: super::SavedMark,
}

impl AvatarRecord {
    /// Synthesise a starting avatar derived entirely from the owner's
    /// DID - every fresh player gets a unique chassis without ever
    /// touching the editor.
    ///
    /// The DID first resolves to the [`crate::seeded_defaults::AvatarCharacter`]
    /// anchor - one of eight visual families
    /// ([`crate::seeded_defaults::ChassisFamily`]: hover-boat, airship,
    /// humanoid figure, four-legged beast, winged body, land-skiff,
    /// helicopter, airplane) plus a style + ornateness / wear.
    /// [`default_visuals`] then draws that family: a vehicle from its own
    /// seeded craft type's builder over one profile (#1363, #1364, #1614,
    /// #1617, #1657), a humanoid, a beast or a winged body as a rigged
    /// `symbios-avatar` record. Colours come from
    /// [`crate::seeded_defaults::AvatarPalette`] and finishes from
    /// [`crate::seeded_defaults::MaterialKit`]. Locomotion follows the family
    /// (boat → HoverBoat, airship and helicopter → Helicopter, humanoid,
    /// beast and winged → Humanoid, skiff → Car, airplane → Airplane) so the
    /// chassis drives like it looks.
    pub fn default_for_did(did: &str) -> Self {
        Self::default_for_seed(crate::seeded_defaults::fnv1a_64(did))
    }

    /// Build the seeded default avatar from a pre-computed seed - the
    /// manual re-roll path. `seed` chooses the chassis family and drives
    /// every derived value (avatars carry no identity sign since #733).
    /// `default_for_did` is exactly `default_for_seed(fnv1a_64(did))`.
    pub fn default_for_seed(seed: u64) -> Self {
        let (body, locomotion) = default_visuals::build_for_seed(seed);
        Self {
            lex_type: AVATAR_COLLECTION.into(),
            body,
            locomotion,
            // Explicit rather than None so a re-roll re-rolls the idle
            // motion with the same seed as the visuals - peers rendering
            // the published record see the identical gait.
            //
            // Craft-aware since #1381: a seeded boat or skiff has her
            // type's heave, list, shiver and bank folded in here, because
            // the record is the ONLY thing a peer receives - it carries no
            // craft type, no propulsion and no seed - so this is the one
            // place a per-type idle can be said. `GaitParams::for_seed`
            // stays the craft-blind fallback for a record with no gait
            // section at all. See `default_visuals::seeded_gait`.
            gait: Some(default_visuals::seeded_gait(seed)),
            saved: Default::default(),
        }
    }

    /// Clamp every numeric field so a malicious PDS (or a forward-compat
    /// client shipping a record we cannot fully model) cannot weaponise the
    /// record to panic Bevy primitive constructors.
    pub fn sanitize(&mut self) {
        self.body.sanitize();
        self.locomotion.sanitize();
        if let Some(gait) = &mut self.gait {
            gait.sanitize();
        }
    }

    /// A record wearing the identity's cross-app default body (#1056): the
    /// fallback for an identity with no overlands avatar record but a
    /// wardrobe published by another symbios application. Locomotion is the
    /// humanoid preset - a rigged body walks - and gait is `None` because a
    /// skinned body's motion comes from the engine's procedural layer, not
    /// the generator-visual bobber.
    pub fn wearing(wardrobe_rkey: impl Into<String>) -> Self {
        Self {
            lex_type: AVATAR_COLLECTION.into(),
            body: AvatarBody::rigged(wardrobe_rkey),
            locomotion: locomotion::HumanoidParams::default_config(),
            gait: None,
            saved: Default::default(),
        }
    }
}

/// **The** answer to "does this avatar record hold unsaved work?" (#1138).
///
/// [`crate::state::records_differ`] compares serialised forms, which is right
/// for every other record - but a rigged body's payload lives on
/// `RiggedBody::resolved`, which is deliberately `serde(skip)` (#1059).
/// Sculpting a body or nudging a worn prop's offset is therefore invisible to
/// a plain serde compare. So this asks the wire question about the record
/// *and* a value question about the resolution the publish bundle carries
/// alongside it.
///
/// Every avatar dirty gate routes through here - the editor's Save row, the
/// Ctrl+S shortcut, and the unsaved-edits guard. It is a free function and
/// not a method precisely so no site can reach for `records_differ` by
/// habit: two derivations of "avatar dirty" is what left Ctrl+S a silent
/// no-op for exactly the edits the rigged-body epic added, while the green
/// Save button beside it worked.
///
/// `stored` is whatever the comparison is against - the last published
/// record for a dirty check, the seeded default for "is Reset meaningful?".
pub fn avatar_is_dirty(live: &AvatarRecord, stored: &AvatarRecord) -> bool {
    avatar_dirty_against(
        live,
        &serde_json::to_value(live).ok(),
        stored,
        &serde_json::to_value(stored).ok(),
    )
}

/// [`avatar_is_dirty`] with both wire forms supplied by the caller
/// (#1270 f273).
///
/// The editor asks this question three times a frame - for the Save row,
/// for "would Reset change anything?", and for the recovery banner's
/// reload button - against two baselines that change far less often than
/// once a frame. Serialising all six records per frame is what the
/// finding was; the editor caches the live value on its change tick and
/// the two baselines on theirs, and this is the shape that lets it.
///
/// The values must be `serde_json::to_value(record).ok()` of the records
/// beside them, which is what `crate::state::records_differ` compares -
/// `the_cached_and_uncached_dirty_checks_agree` pins that the two entry
/// points answer identically.
///
/// The resolution half compares by REFERENCE. It used to clone both
/// `ResolvedRig`s - a whole `symbios_avatar::AvatarRecord` plus every
/// resolved attachment, twice, per call - to compare them and drop them
/// again.
pub fn avatar_dirty_against(
    live: &AvatarRecord,
    live_value: &Option<serde_json::Value>,
    stored: &AvatarRecord,
    stored_value: &Option<serde_json::Value>,
) -> bool {
    if live_value != stored_value {
        return true;
    }
    fn resolved(record: &AvatarRecord) -> Option<&super::avatar::body::ResolvedRig> {
        record
            .body
            .rigged_ref()
            .and_then(|rig| rig.resolved.as_ref())
    }
    resolved(live) != resolved(stored)
}

// ---------------------------------------------------------------------------
// Avatar record fetch / publish
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct GetAvatarResponse {
    /// Which version this is, for the save that may follow (#2068).
    #[serde(default)]
    cid: Option<String>,
    value: AvatarRecord,
}

/// Fetch a player's avatar record from their PDS, resolving a rigged body's
/// wardrobe + attachment references in the same pass (#1056). Result
/// semantics mirror [`super::fetch_room_record`]: `Ok(None)` is a clean
/// "nothing anywhere" (no record, no cross-app profile either) and the
/// caller synthesises the seeded default; any other failure returns an `Err`
/// the caller distinguishes so it does not silently overwrite a live record
/// with the default.
///
/// Two shapes fall through to the profile lookup: a true 404, and a record
/// that decodes with [`AvatarBody::Absent`] - the pre-#1056 schema, which
/// this module's standing rule leaves unmigrated. An identity that published
/// a wardrobe through another symbios app comes back as a record
/// [`AvatarRecord::wearing`] their profile's default body.
pub async fn fetch_avatar_record(
    client: &reqwest::Client,
    did: &str,
) -> Result<Option<AvatarRecord>, FetchError> {
    let pds = resolve_pds_outcome(client, did).await?;
    let url = format!(
        "{}/xrpc/com.atproto.repo.getRecord?repo={}&collection={}&rkey=self",
        pds, did, AVATAR_COLLECTION
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| FetchError::Network(e.to_string()))?;
    let status = resp.status();
    if status.as_u16() == 404 {
        return fallback_from_profile(client, &pds, did).await;
    }
    if !status.is_success() {
        // Capped (#1124): peer avatar fetches fire automatically when
        // anyone joins the room, so this body is chosen by a stranger.
        let body = super::xrpc::read_capped_text(resp).await;
        if let Ok(xrpc) = serde_json::from_str::<XrpcError>(&body)
            && let Some(err) = xrpc.error.as_deref()
            && (err == "RecordNotFound"
                || (err == "InvalidRequest" && body.contains("RecordNotFound")))
        {
            return fallback_from_profile(client, &pds, did).await;
        }
        return Err(FetchError::PdsError(status.as_u16()));
    }
    let wrapper: GetAvatarResponse = decode_record_json(resp).await?;
    let mut record = wrapper.value;
    record.sanitize();
    if record.body.is_absent() {
        return fallback_from_profile(client, &pds, did).await;
    }
    if let Some(rig) = record.body.rigged_mut() {
        // The local user's own body: a partial resolve shows up in the editor,
        // so the report is not worth an event here. It is the PEER path that
        // needed one (#1144).
        let report = wardrobe::resolve_rigged_body(client, &pds, did, rig).await;
        record.saved = report.saved;
    }
    record.saved.note(
        super::SavedMark::key(AVATAR_COLLECTION, "self"),
        RecordMark::of_cid(wrapper.cid),
    );
    Ok(Some(record))
}

/// The cross-app fallback behind every "no overlands record" answer: an
/// identity whose `network.symbios.avatar.profile` names a default body
/// spawns wearing it instead of a seeded vehicle. Only a *fully resolved*
/// body is returned - a profile pointing at a deleted wardrobe record falls
/// through to `Ok(None)` (seeded default), because a bare humanoid chassis
/// with no geometry says less about the identity than the vehicle would.
/// Transport errors propagate as `Err` - the profile's, and since #1493 the
/// wardrobe record's - keeping the caller's don't-overwrite-on-transient-
/// failure rule intact.
async fn fallback_from_profile(
    client: &reqwest::Client,
    pds: &str,
    did: &str,
) -> Result<Option<AvatarRecord>, FetchError> {
    let profile = wardrobe::fetch_avatar_profile_at(client, pds, did).await?;
    let Some(rkey) = profile.and_then(|p| p.default_avatar) else {
        return Ok(None);
    };
    let mut record = AvatarRecord::wearing(rkey);
    if let Some(rig) = record.body.rigged_mut() {
        let report = wardrobe::resolve_rigged_body(client, pds, did, rig).await;
        // A wardrobe fetch that timed out or met a server error has not
        // said the record is gone (#1493). Reading it as `Ok(None)` made a
        // first meeting settle on the DID-seeded default - `Landed`, never
        // retried - for a peer whose body was merely slow to arrive; as an
        // `Err` it is a failed fetch, and the caller's retry fetches it.
        if let Some(err) = report.body_fetch_error.filter(FetchError::left_unanswered) {
            return Err(err);
        }
        if rig.resolved.is_none() {
            return Ok(None);
        }
        // The body is marked, the overlands record is not: there is none,
        // and a save that finds one asks (#2068).
        record.saved = report.saved;
    }
    Ok(Some(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seeded_default_wears_a_generator_body_and_round_trips() {
        let rolled = AvatarRecord::default_for_seed(42);
        assert!(
            rolled.body.visuals().is_some(),
            "seeded defaults stay Generator until #1060"
        );
        assert!(rolled.body.wire_ready().is_ok());
        // Quantisation happens IN serde (scaled-int wire types), so a fresh
        // roll only lands on the wire grid after one pass; the stability
        // claim is grid → grid.
        let json = serde_json::to_string(&rolled).expect("serializes");
        let mut once: AvatarRecord = serde_json::from_str(&json).expect("decodes");
        once.sanitize();
        let again = serde_json::to_string(&once).expect("re-serializes");
        let mut twice: AvatarRecord = serde_json::from_str(&again).expect("re-decodes");
        twice.sanitize();
        assert_eq!(once, twice, "the record did not survive its own JSON");
    }

    #[test]
    fn a_pre_1056_record_decodes_with_an_absent_body() {
        // The old schema had `visuals` where `body` now stands. The field is
        // simply unknown to the current shape, so the record decodes - with
        // an Absent body the fetch path converts to "no record". This is the
        // no-automatic-migration rule made testable.
        let mut value =
            serde_json::to_value(AvatarRecord::default_for_seed(7)).expect("serializes");
        let object = value.as_object_mut().expect("an object");
        let body = object.remove("body").expect("current shape has a body");
        object.insert(
            String::from("visuals"),
            body.get("visuals").cloned().expect("generator body"),
        );
        let record: AvatarRecord = serde_json::from_value(value).expect("old records still parse");
        assert!(record.body.is_absent());
        assert!(
            record.body.wire_ready().is_err(),
            "and cannot be republished as-is"
        );
    }

    #[test]
    fn a_sculpted_body_reads_dirty_even_though_the_wire_form_is_identical() {
        // The trap #1059 walked into: `resolved` is serde-skipped, so the
        // shared serde dirty-check calls a sculpted body clean and the Save
        // button sits disabled over unsaved work.
        let mut saved = AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = saved.body.rigged_mut() {
            rig.resolved = Some(body::ResolvedRig {
                body: wardrobe::engine_default_for_did("did:plc:dirty-test"),
                attachments: Vec::new(),
            });
        }
        let mut edited = saved.clone();
        if let Some(resolved) = edited
            .body
            .rigged_mut()
            .and_then(|rig| rig.resolved.as_mut())
        {
            resolved.body.composites.femininity += 0.25;
        }

        assert!(
            !crate::state::records_differ(&saved, &edited),
            "the wire form is identical - which is exactly why the plain check is not enough"
        );
        assert!(
            avatar_is_dirty(&edited, &saved),
            "a sculpted body is unsaved work"
        );
        assert!(!avatar_is_dirty(&saved, &saved.clone()));
    }

    /// The cached entry point answers exactly what the uncached one does
    /// (#1270 f273).
    ///
    /// The editor stopped calling `avatar_is_dirty` per frame and started
    /// handing `avatar_dirty_against` cached wire forms; Ctrl+S and the
    /// unsaved-edits guard still call the plain one. Two derivations of
    /// "avatar dirty" is the exact defect #1138 was filed for, so the fact
    /// that matters is that these two remain one - including on the
    /// serde-skipped resolution half, which no cached `Value` can see.
    #[test]
    fn the_cached_and_uncached_dirty_checks_agree() {
        let mut saved = AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = saved.body.rigged_mut() {
            rig.resolved = Some(body::ResolvedRig {
                body: wardrobe::engine_default_for_did("did:plc:cached-test"),
                attachments: Vec::new(),
            });
        }
        // A sculpt (invisible to the wire), a wire edit, and no edit at
        // all - the three shapes the two entry points have to agree on.
        let mut sculpted = saved.clone();
        if let Some(resolved) = sculpted
            .body
            .rigged_mut()
            .and_then(|rig| rig.resolved.as_mut())
        {
            resolved.body.composites.femininity += 0.25;
        }
        let mut reworn = saved.clone();
        if let Some(rig) = reworn.body.rigged_mut() {
            rig.attachments.push(String::from("3jzfcijpj2z2b"));
        }
        let unchanged = saved.clone();

        for (what, live) in [
            ("a sculpt", &sculpted),
            ("a wire edit", &reworn),
            ("no edit", &unchanged),
        ] {
            let cached = avatar_dirty_against(
                live,
                &serde_json::to_value(live).ok(),
                &saved,
                &serde_json::to_value(&saved).ok(),
            );
            assert_eq!(
                cached,
                avatar_is_dirty(live, &saved),
                "the two entry points disagree on {what}"
            );
        }
        assert!(
            avatar_is_dirty(&sculpted, &saved),
            "and the sculpt is dirty"
        );
        assert!(
            avatar_is_dirty(&reworn, &saved),
            "and the wire edit is dirty"
        );
        assert!(!avatar_is_dirty(&unchanged, &saved), "and no edit is clean");
    }

    #[test]
    fn a_rigged_record_round_trips_its_references() {
        let mut record = AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = record.body.rigged_mut() {
            rig.attachments.push(String::from("3jzfcijpj2z2b"));
        }
        record.sanitize();
        let json = serde_json::to_string(&record).expect("serializes");
        assert!(json.contains("#rigged"));
        let mut back: AvatarRecord = serde_json::from_str(&json).expect("decodes");
        back.sanitize();
        assert_eq!(record, back);
        assert!(
            matches!(back.locomotion, LocomotionConfig::Humanoid(_)),
            "a rigged body walks"
        );
    }
}

/// #1493 against a real socket, as #1124's tests serve theirs: a mock-server
/// crate would be a new dependency for one fixture.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod profile_fallback_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const DID: &str = "did:plc:slowwardrobe";
    const BODY: &str = "3jzfcijpj2z2a";

    /// A PDS that answers the profile with a pointer to [`BODY`] and the
    /// wardrobe fetch with `wardrobe_status` and an empty body, one request
    /// a connection, until both have been asked for.
    fn serve(wardrobe_status: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let mut profile = serde_json::to_value(wardrobe::EngineProfileRecord::pointing_at(
            BODY,
            "2026-10-05T00:00:00Z",
        ))
        .expect("a profile serialises");
        profile["$type"] = serde_json::json!(crate::pds::AVATAR_PROFILE_COLLECTION);
        let profile = serde_json::json!({ "value": profile }).to_string();
        std::thread::spawn(move || {
            for _ in 0..2 {
                let Ok((mut sock, _)) = listener.accept() else {
                    return;
                };
                let mut request = [0u8; 4096];
                let read = sock.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let (status, body) = if request.contains("avatar.profile") {
                    ("200 OK", profile.clone())
                } else {
                    (wardrobe_status, String::new())
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(response.as_bytes());
                let _ = sock.flush();
            }
        });
        format!("http://{addr}")
    }

    fn fall_back(pds: &str) -> Result<Option<AvatarRecord>, FetchError> {
        crate::config::http::block_on(async {
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("client");
            fallback_from_profile(&client, pds, DID).await
        })
    }

    /// #1493: the profile names a body and its wardrobe record cannot be
    /// fetched just now. That is a failed fetch - the caller retries it -
    /// and not "no record", which a first meeting settled on as the peer's
    /// appearance for good.
    #[test]
    fn a_wardrobe_the_server_failed_to_send_is_a_failed_fetch() {
        let answer = fall_back(&serve("503 Service Unavailable"));
        assert!(
            matches!(answer, Err(FetchError::PdsError(503))),
            "{answer:?}"
        );
    }

    /// The other half: a wardrobe record that is not there, or one the
    /// server refuses outright, IS an answer, and it is still the seeded
    /// default's to stand in.
    #[test]
    fn a_wardrobe_record_that_is_not_there_is_still_no_record() {
        for status in ["404 Not Found", "400 Bad Request"] {
            let answer = fall_back(&serve(status));
            assert!(matches!(answer, Ok(None)), "{status}: {answer:?}");
        }
    }
}
