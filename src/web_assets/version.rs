//! The build's version on every asset URL (#1955).
//!
//! #1918 put the build's git sha on the bundle URLs as `?v=<sha>`
//! ([`crate::offload::version_query`]), but Bevy's web reader still fetched
//! `assets/` by the bare names, which GitHub Pages serves with a short
//! `max-age`. A normal reload within it after a deploy could pair the new app
//! with a cached old shader, and a material whose bind group changed in Rust
//! together with its `.wesl` then failed pipeline validation or never drew.
//! The reader now asks for `assets/<path>?v=<sha>` on a stamped build - URLs
//! no cache has seen - and for the bare names on an unstamped (local) one.
//!
//! Pages serves the current file whatever the query, so a page left running
//! across a deploy gets the new file for its old version's URL, as the bundles
//! do (`crate::offload`'s bundle versioning has that trade).
//!
//! Every file the app loads from `assets/` through Bevy takes this path, the
//! shaders today. The CJK face is fetched beside the asset server
//! (`ui::fonts`) and keeps its bare name: a vendor face that does not change,
//! which a versioned URL would download again, all 16 MB of it, after every
//! deploy.

use std::borrow::Cow;

/// `path` with `version` appended - a [`crate::offload::version_query`],
/// empty for an unstamped build: the URL the web reader asks for.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn versioned<'a>(path: &'a str, version: &str) -> Cow<'a, str> {
    if version.is_empty() {
        Cow::Borrowed(path)
    } else {
        Cow::Owned(format!("{path}{version}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made-up paths: `tests/shader_compose.rs` takes every shader path written
    // in src/ for one the game loads.

    #[test]
    fn a_stamped_build_asks_for_every_asset_by_its_version() {
        let version = crate::offload::version_query("1a2b3c4");
        assert_eq!(
            versioned("assets/pieces/common.wesl", &version),
            "assets/pieces/common.wesl?v=1a2b3c4"
        );
    }

    #[test]
    fn an_unstamped_build_asks_for_the_bare_names() {
        let version = crate::offload::version_query("unknown");
        assert!(matches!(
            versioned("assets/pieces/common.wesl", &version),
            Cow::Borrowed("assets/pieces/common.wesl")
        ));
    }
}
