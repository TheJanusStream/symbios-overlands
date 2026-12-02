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

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_symbios_multiuser::auth::AtprotoSession;

use crate::diagnostics::event::FetchStatus;
use crate::pds::{AvatarRecord, GaitParams};
use crate::state::LocalSettings;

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

/// [`local_seed_did`] as one system parameter (#1967): the systems that seed
/// the local body's gait, its lights and the lights of what it wears read
/// nothing else from the session, and several of them sit near Bevy's
/// sixteen-parameter ceiling, so the visit rides in the slot the session
/// took.
#[derive(SystemParam)]
pub struct LocalSeed<'w> {
    session: Option<Res<'w, AtprotoSession>>,
    guest: Option<Res<'w, GuestVisit>>,
}

impl LocalSeed<'_> {
    /// The identifier the local player's details are seeded from.
    pub fn did(&self) -> Option<&str> {
        local_seed_did(self.session.as_deref(), self.guest.as_deref())
    }
}

/// Whether pictures and sounds from other websites load right now (#1967):
/// the visit's own switch for a guest, and the viewer's saved setting
/// otherwise. A guest's choice lives on the [`GuestVisit`], not in
/// [`LocalSettings`], because the setting defaults to on and belongs to the
/// login screen or an account - and a guest's settings last for the visit
/// (owner decision 4 of 2026-12-01).
pub fn effective_external(settings: &LocalSettings, guest: Option<&GuestVisit>) -> bool {
    match guest {
        Some(visit) => visit.external_media,
        None => settings.load_external_assets,
    }
}

/// What a guest is told on the sign-in card when the world it tried to visit
/// could not be opened (#1967), or `None` when the fetch's outcome opens a
/// world after all.
///
/// A signed-in visitor whose fetch fails is shown the owner's generated
/// default world under a recovery banner; a guest cannot act on that banner,
/// and the default would stand in front of them as the owner's world. So
/// each FAILURE sends a guest back instead, saying which failure it was. No
/// saved world (`NotFound`, `NotBuiltYet`) is not a failure: the generated
/// default is that account's world as everyone sees it (owner decision 1 of
/// 2026-12-01).
pub fn refused_world(status: FetchStatus) -> Option<&'static str> {
    match status {
        FetchStatus::Exhausted => Some(
            "The server that keeps this world did not answer, so the world could not be \
             opened. Try again later.",
        ),
        FetchStatus::DecodeError => Some(
            "This world is saved in a form this version of Overlands cannot read, so it \
             could not be opened.",
        ),
        FetchStatus::NoSuchIdentity => {
            Some("There is no account with that identifier, so there is no world to visit.")
        }
        FetchStatus::Ok
        | FetchStatus::NotFound
        | FetchStatus::NotBuiltYet
        | FetchStatus::TransientError
        | FetchStatus::BestEffortFallback => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A guest's external media follows the visit, never the saved
    /// setting** (#1967). The setting defaults to on, so a guest who read it
    /// would fetch from hosts the world's owner chose from the first frame
    /// of every visit; a signed-in viewer keeps reading it exactly as
    /// before.
    #[test]
    fn external_media_follows_the_visit_for_a_guest_and_the_setting_otherwise() {
        let setting = |on: bool| LocalSettings {
            load_external_assets: on,
            ..LocalSettings::default()
        };
        let visit = |on: bool| GuestVisit {
            external_media: on,
            ..GuestVisit::new(guest_did(3))
        };
        for (settings, guest, want) in [
            (setting(true), None, true),
            (setting(false), None, false),
            (setting(true), Some(visit(false)), false),
            (setting(false), Some(visit(false)), false),
            (setting(false), Some(visit(true)), true),
            (setting(true), Some(visit(true)), true),
        ] {
            assert_eq!(
                effective_external(&settings, guest.as_ref()),
                want,
                "setting {} visit {:?}",
                settings.load_external_assets,
                guest.as_ref().map(|g| g.external_media)
            );
        }
        // The premise the table leans on: the setting starts on, a visit off.
        assert!(LocalSettings::default().load_external_assets);
        assert!(!effective_external(
            &LocalSettings::default(),
            Some(&GuestVisit::new(guest_did(4)))
        ));
    }

    /// Each failure has its own sentence, and nothing else refuses: no saved
    /// world opens the generated default for a guest as for anyone (owner
    /// decision 1). The sentences are shown on the sign-in card as given, so
    /// none may carry a needle `friendly_login_error` would swap for a
    /// sign-in sentence, and none may speak the wire's words.
    #[test]
    fn only_a_failed_fetch_turns_a_guest_away_and_each_says_which() {
        let failures = [
            FetchStatus::Exhausted,
            FetchStatus::DecodeError,
            FetchStatus::NoSuchIdentity,
        ];
        let mut said = Vec::new();
        for status in failures {
            let sentence = refused_world(status).unwrap_or_else(|| panic!("{status:?}"));
            assert_eq!(
                crate::ui::login::friendly_login_error(sentence),
                (sentence.to_string(), None),
                "{status:?} is rewritten on the card"
            );
            for word in ["PDS", "record", "room", "fetch", "decode", "DID"] {
                assert!(
                    !sentence.contains(word),
                    "{status:?} says {word}: {sentence}"
                );
            }
            assert!(sentence.contains("world"), "{sentence}");
            said.push(sentence);
        }
        said.sort_unstable();
        said.dedup();
        assert_eq!(said.len(), failures.len(), "two failures share a sentence");
        for status in [
            FetchStatus::Ok,
            FetchStatus::NotFound,
            FetchStatus::NotBuiltYet,
            FetchStatus::TransientError,
            FetchStatus::BestEffortFallback,
        ] {
            assert_eq!(refused_world(status), None, "{status:?}");
        }
    }

    /// Lines of `source`'s production half that take the session as a bare
    /// `Res` or `ResMut`, or read it with `World::resource`/`resource_mut`
    /// (#1967), and how many take it behind `Option`.
    ///
    /// A system whose `Res<AtprotoSession>` is missing fails parameter
    /// validation - a panic in every debug-assertion build (#1738) - and a
    /// guest holds no session at all, so that shape is a crash on the first
    /// frame a guest reaches it; `World::resource` panics the same way.
    /// Comments, literals and test modules are blanked by the shared lexer
    /// (`fonts::glyph_coverage_tests::non_test_source` and `code_only`);
    /// whitespace is dropped, so a parameter split over lines reads as one.
    fn session_params(source: &str) -> (Vec<usize>, usize) {
        use crate::ui::fonts::glyph_coverage_tests::{code_only, non_test_source};
        let code = code_only(&non_test_source(source));
        let mut flat = String::new();
        let mut line_of = Vec::new();
        for (n, line) in code.lines().enumerate() {
            for c in line.chars().filter(|c| !c.is_whitespace()) {
                flat.push(c);
                line_of.push(n + 1);
            }
        }
        let mut bare = Vec::new();
        let mut optional = 0;
        for wrapper in ["Res<", "ResMut<"] {
            for (at, _) in flat.match_indices(wrapper) {
                // `MyRes<`, `GuestRes<`: another name.
                if flat[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_')
                {
                    continue;
                }
                let mut args = &flat[at + wrapper.len()..];
                if let Some(rest) = args.strip_prefix('\'') {
                    let Some(comma) = rest.find(',') else {
                        continue;
                    };
                    args = &rest[comma + 1..];
                }
                let Some(close) = args.find(['>', ',']) else {
                    continue;
                };
                let path = &args[..close];
                if path != "AtprotoSession" && !path.ends_with("::AtprotoSession") {
                    continue;
                }
                if flat[..at].ends_with("Option<") {
                    optional += 1;
                } else {
                    bare.push(line_of[flat[..at].chars().count()]);
                }
            }
        }
        // The exclusive-system and command-closure shape. The leading `.`
        // keeps `get_resource`, `contains_resource` and `remove_resource`
        // out: none of them panics on a missing session.
        for call in [".resource::<", ".resource_mut::<"] {
            for (at, _) in flat.match_indices(call) {
                let args = &flat[at + call.len()..];
                let Some(close) = args.find('>') else {
                    continue;
                };
                let path = &args[..close];
                if path == "AtprotoSession" || path.ends_with("::AtprotoSession") {
                    bare.push(line_of[flat[..at].chars().count()]);
                }
            }
        }
        bare.sort_unstable();
        (bare, optional)
    }

    /// The matcher on the shapes it must see and the ones it must not, so the
    /// scan below cannot pass by seeing nothing.
    #[test]
    fn the_session_param_matcher_tells_bare_from_optional() {
        let bare = "fn a(session: Res<AtprotoSession>) {}\n\
                    fn b(s: Res<'w, AtprotoSession>) {}\n\
                    fn c(s: ResMut<bevy_symbios_multiuser::auth::AtprotoSession>) {}\n\
                    fn d(\n    s: Res<\n        'w,\n        AtprotoSession,\n    >,\n) {}\n\
                    fn e(app: &App) -> String { app.world().resource::<AtprotoSession>().did.clone() }\n\
                    fn f(w: &mut World) { w.resource_mut::<bevy_symbios_multiuser::auth::AtprotoSession>(); }\n";
        assert_eq!(session_params(bare), (vec![1, 2, 3, 5, 10, 11], 0));
        let fine = "fn a(s: Option<Res<AtprotoSession>>) {}\n\
                    fn b(s: Option<Res<'w, bevy_symbios_multiuser::auth::AtprotoSession>>) {}\n\
                    fn c(s: Option<\n    ResMut<AtprotoSession>,\n>) {}\n\
                    // fn d(s: Res<AtprotoSession>) {}\n\
                    fn e() { let _ = \"Res<AtprotoSession>\"; }\n\
                    fn f(s: Res<AtprotoSessionCache>, t: MyRes<AtprotoSession>) {}\n\
                    fn g(s: Res<OauthRefreshCtx>) {}\n\
                    fn h(w: &World) { w.get_resource::<AtprotoSession>(); w.contains_resource::<AtprotoSession>(); }\n\
                    fn i(mut c: Commands) { c.remove_resource::<AtprotoSession>(); }\n";
        assert_eq!(session_params(fine), (Vec::new(), 3));
        let tested = "fn a(s: Option<Res<AtprotoSession>>) {}\n\
                      #[cfg(test)]\nmod tests {\n    fn t(s: Res<AtprotoSession>) {}\n}\n";
        assert_eq!(session_params(tested), (Vec::new(), 1));
    }

    /// **No production system takes the session unconditionally** (#1967).
    /// A guest holds none, so a bare `Res<AtprotoSession>` anywhere outside
    /// the tests fails parameter validation on the first frame it runs for a
    /// guest - a panic in the dev loop, the agent's daemon and the suite
    /// (#1738). The floor on the `Option` count keeps the walk honest: a
    /// lexer that desynced, or a walk that read nothing, would report no
    /// bare site either.
    #[test]
    fn no_production_system_takes_the_session_unconditionally() {
        use crate::ui::fonts::glyph_coverage_tests::rust_sources_under;
        // Sanctioned bare reads, by file and count, so a second one or a
        // stale entry both fail. The render tool's avatar editor builds its
        // App around the stand-in session it has just inserted, and no guest
        // ever runs the render tool.
        const SANCTIONED: &[(&str, usize)] = &[("src/render_tool/editor.rs", 1)];
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut offenders = Vec::new();
        let mut optional = 0;
        for path in rust_sources_under("src") {
            let source = std::fs::read_to_string(&path).expect("source is readable");
            let (bare, seen) = session_params(&source);
            optional += seen;
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            let allowed = SANCTIONED
                .iter()
                .find(|(file, _)| *file == rel)
                .map_or(0, |(_, count)| *count);
            if bare.len() != allowed {
                offenders.push(format!("{rel}:{bare:?} (sanctioned: {allowed})"));
            }
        }
        assert!(
            offenders.is_empty(),
            "a system takes the session as a bare Res, and a guest has none: {offenders:?}"
        );
        assert!(
            optional >= 40,
            "only {optional} optional session params seen: the scan is not reading the tree"
        );
    }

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
