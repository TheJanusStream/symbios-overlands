//! Guest viewing (#1962): walking into a world without signing in.
//!
//! **A guest holds no [`AtprotoSession`] at all.** What it holds instead is a
//! [`GuestVisit`]: a synthetic per-visit identifier, `did:guest:<16 hex>`,
//! used for one thing only - seeding what is drawn locally for the guest, its
//! body above all. Two promises then hold by construction rather than by a
//! guard at every site:
//!
//! - **Nothing is saved.** Every save path needs the session, and there is
//!   none to hand it.
//! - **Nobody is met.** The relay starts only when something inserts its
//!   config, and nothing inserts `RelayHost`, `TokenSourceRes` or
//!   `SymbiosMultiuserConfig` for a guest.
//!
//! `did:guest:` names no account anywhere: it fails both
//! [`is_resolvable_did`](crate::pds::xrpc::is_resolvable_did) and
//! [`is_did_syntax`](crate::pds::xrpc::is_did_syntax), so no lookup is ever
//! made for it, as for the login backdrop's `did:attract:`.
//!
//! A domain module, outside `src/ui`, so the world and the player may read
//! the visit without importing the ui layer
//! (`ui::tests::the_mirrored_consumers_do_not_import_the_ui_layer`). The
//! installer that starts a visit sits beside the sign-in's, in the login
//! layer; the loading gate's two per-player records come from
//! [`guest_avatar`] and an empty stash while a visit stands.

use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::pds::{AvatarRecord, GaitParams};

/// The method every guest identifier is written under.
const GUEST_DID_PREFIX: &str = "did:guest:";

/// A visit without an account: present exactly while a guest is in a world
/// (or loading one), and torn down with the rest of a session's resources.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct GuestVisit {
    /// The per-visit identifier ([`guest_did`]): a seed for what is drawn
    /// locally, never sent anywhere and never looked up.
    pub did: String,
    /// Whether pictures and sounds from other websites load for this visit.
    /// Off unless the guest switches it on in Settings for the visit (owner
    /// decision 4 of 2026-12-01).
    pub external_media: bool,
}

impl GuestVisit {
    /// A visit under `did`, with external media off.
    pub fn new(did: String) -> Self {
        Self {
            did,
            external_media: false,
        }
    }
}

/// The guest identifier for the wall-clock millisecond `ms`: `did:guest:`
/// and sixteen hex digits, so two visits a millisecond apart are two bodies.
pub fn guest_did(ms: i64) -> String {
    format!("{GUEST_DID_PREFIX}{ms:016x}")
}

/// The body a guest walks in: a person seeded from the visit's identifier,
/// whatever family that seed would roll for an account (the owner's default:
/// humanoid only). Deterministic - the same identifier is the same person.
///
/// The gait is the seed's own [`GaitParams::for_seed`], which is what
/// `default_visuals::seeded_gait` gives every seed whose family is the
/// person; the craft idles it folds in for a boat or a skiff seed would set a
/// person heaving like a hull.
pub fn guest_avatar(did: &str) -> AvatarRecord {
    let seed = crate::seeded_defaults::fnv1a_64(did);
    let (body, locomotion) = crate::pds::avatar::default_visuals::build_humanoid_for_seed(seed);
    AvatarRecord {
        lex_type: crate::pds::AVATAR_COLLECTION.into(),
        body,
        locomotion,
        gait: Some(GaitParams::for_seed(seed)),
    }
}

/// Run condition: a guest visit stands.
pub fn is_guest(guest: Option<Res<GuestVisit>>) -> bool {
    guest.is_some()
}

/// The identifier the local player's locally drawn details are seeded from:
/// the account's DID when signed in, the visit's when a guest, and none on
/// the login screen.
pub fn local_seed_did<'a>(
    session: Option<&'a AtprotoSession>,
    guest: Option<&'a GuestVisit>,
) -> Option<&'a str> {
    session
        .map(|s| s.did.as_str())
        .or_else(|| guest.map(|g| g.did.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The account wins, the visit stands in for it, and with neither there
    /// is nobody to seed from. The session is the shared signed-in fixture
    /// (`ui::room::placement_focus_tests::session`).
    #[test]
    fn the_local_seed_is_the_account_then_the_visit_then_nobody() {
        let guest = GuestVisit::new(guest_did(7));
        assert_eq!(
            local_seed_did(None, Some(&guest)),
            Some("did:guest:0000000000000007")
        );
        assert_eq!(local_seed_did(None, None), None);
        let session = crate::ui::room::placement_focus_tests::session("did:plc:alice");
        assert_eq!(
            local_seed_did(Some(&session), Some(&guest)),
            Some("did:plc:alice")
        );
        assert_eq!(local_seed_did(Some(&session), None), Some("did:plc:alice"));
    }

    /// A visit starts with pictures and sounds from other websites off.
    #[test]
    fn a_visit_starts_with_external_media_off() {
        assert!(!GuestVisit::new(guest_did(1)).external_media);
    }
}
