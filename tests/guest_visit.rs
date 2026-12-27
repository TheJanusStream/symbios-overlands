//! Guest viewing's identity and body ([`symbios_overlands::guest`], #1966).
//!
//! A guest holds no session: a per-visit `did:guest:` identifier seeds what is
//! drawn locally for it, and it must never be taken for an account - no
//! lookup is made for it, and nothing that checks a DID's shape passes it on.
//! Its body is a seeded person, whatever family its seed would roll for an
//! account. Who may be visited is the owner's opt-out label alone (#1969).

use symbios_overlands::guest::{
    GuestRefusal, NO_UNAUTHENTICATED, ProfileLabel, admission, guest_avatar, guest_did,
};
use symbios_overlands::pds::avatar::LocomotionConfig;
use symbios_overlands::pds::xrpc::{is_did_syntax, is_resolvable_did};
use symbios_overlands::seeded::{ChassisFamily, fnv1a_64};

/// A guest identifier names no account: no lookup is made for it, it fails
/// the syntax check a peer-supplied DID must pass, and it is written as
/// `did:guest:` and sixteen hex digits.
#[test]
fn a_guest_did_is_unresolvable_and_fails_the_syntax_check() {
    for ms in [0, 1, 1_764_633_600_000, i64::MAX, -1] {
        let did = guest_did(ms);
        assert!(!is_resolvable_did(&did), "{did} would be looked up");
        assert!(!is_did_syntax(&did), "{did} passes the DID syntax check");
        let hex = did
            .strip_prefix("did:guest:")
            .unwrap_or_else(|| panic!("{did} is not a guest DID"));
        assert_eq!(hex.len(), 16, "{did}");
        assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()), "{did}");
    }
}

/// Two visits a millisecond apart are two identifiers, so two bodies.
#[test]
fn a_guest_did_differs_per_millisecond() {
    let base = 1_764_633_600_000;
    let dids: std::collections::HashSet<String> = (base..base + 1_000).map(guest_did).collect();
    assert_eq!(dids.len(), 1_000);
}

/// The guest's body is a person, deterministically: the same identifier is
/// the same record, and every identifier walks on foot in a rigged human
/// body - including those whose seed would roll a boat, a beast or an
/// aircraft for an account, which the premise checks are among them.
#[test]
fn the_guest_avatar_is_a_deterministic_humanoid() {
    symbios_overlands::vehicles::install(&overlands_vehicles::BODIES);
    let base = 1_764_633_600_000;
    let mut other_families = 0;
    for ms in base..base + 64 {
        let did = guest_did(ms);
        if ChassisFamily::for_seed(fnv1a_64(&did)) != ChassisFamily::Humanoid {
            other_families += 1;
        }
        let record = guest_avatar(&did);
        assert_eq!(record, guest_avatar(&did), "{did}: not deterministic");
        let rig = record
            .body
            .rigged_ref()
            .unwrap_or_else(|| panic!("{did}: not a rigged body"));
        let resolved = rig
            .resolved
            .as_ref()
            .unwrap_or_else(|| panic!("{did}: the body is not resolved locally"));
        assert!(
            matches!(
                resolved.body.archetype,
                symbios_avatar::Archetype::Humanoid(_)
            ),
            "{did}: not a person"
        );
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("{did}: not on foot");
        };
        assert!(!params.is_lying(), "{did}: lies along its capsule");
    }
    assert!(
        other_families > 0,
        "the premise: some of these seeds roll another family for an account"
    );
}

/// **Admission is the owner's opt-out label and nothing else** (#1969, owner
/// decisions 1 and 2): a profile with `!no-unauthenticated` set refuses a
/// guest; a negated one (`neg: true`) counts as not set; other labels, an
/// empty list and near misses of the value admit - whether or not the owner
/// has a saved world is no part of it.
#[test]
fn admission_refuses_only_the_owners_opt_out_label() {
    let label = |val: &str, neg: Option<bool>| ProfileLabel {
        val: val.into(),
        neg,
    };
    let refused = Err(GuestRefusal::OptedOut);
    let table: Vec<(Vec<ProfileLabel>, Result<(), GuestRefusal>)> = vec![
        (vec![], Ok(())),
        (vec![label(NO_UNAUTHENTICATED, None)], refused),
        (vec![label(NO_UNAUTHENTICATED, Some(false))], refused),
        (vec![label(NO_UNAUTHENTICATED, Some(true))], Ok(())),
        (vec![label("porn", None), label("!hide", None)], Ok(())),
        (
            vec![label("porn", None), label(NO_UNAUTHENTICATED, None)],
            refused,
        ),
        // A withdrawal beside a standing label: the standing one still asks.
        (
            vec![
                label(NO_UNAUTHENTICATED, Some(true)),
                label(NO_UNAUTHENTICATED, None),
            ],
            refused,
        ),
        // Near misses are other values.
        (vec![label("no-unauthenticated", None)], Ok(())),
        (vec![label("!No-Unauthenticated", None)], Ok(())),
        (vec![label(" !no-unauthenticated", None)], Ok(())),
    ];
    for (labels, want) in table {
        assert_eq!(admission(&labels), want, "{labels:?}");
    }
    assert_eq!(NO_UNAUTHENTICATED, "!no-unauthenticated");
}
