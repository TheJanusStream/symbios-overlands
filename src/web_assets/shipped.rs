//! Which paths the deploy ships (#1958): the files under `assets/` when the
//! build was made. A path outside the list is never fetched.
//!
//! What this spares the network is probing. The asset server asks for a
//! `.meta` beside every asset, and the WESL shader loader asks for each
//! imported item as a module of its own (`shaders/ground_common/hash21.wesl`
//! before `shaders/ground_common.wesl`). The deploy has neither, so every one
//! was a `404` at best, and on GitHub Pages now and then a `503` that Bevy
//! took as final.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

/// The files a build ships, as paths relative to `assets/` with `/` between
/// the parts.
pub(super) struct ShippedAssets(HashSet<&'static str>);

impl ShippedAssets {
    pub(super) fn new(files: &[&'static str]) -> Self {
        Self(files.iter().copied().collect())
    }

    /// Does the deploy ship `path`, relative to `assets/`? A path that climbs
    /// out of the folder never is.
    pub(super) fn contains(&self, path: &Path) -> bool {
        key_of(path).is_some_and(|key| self.0.contains(key.as_str()))
    }
}

/// `path` as the list spells it, or `None` for a path that is not plainly
/// inside the folder.
fn key_of(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.join("/"))
}

/// Where the asset server looks for `path`'s meta file: `.meta` after the
/// whole name, as Bevy's own `get_meta_path` (private to bevy_asset) puts it.
pub(super) fn meta_path_of(path: &Path) -> PathBuf {
    let mut extension = path.extension().unwrap_or_default().to_os_string();
    if !extension.is_empty() {
        extension.push(".");
    }
    extension.push("meta");
    path.with_extension(extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The paths here are made up, under `pieces/`: the rule does not care
    // which folder it reads, and `tests/shader_compose.rs` takes every
    // shader path written in src/ for one the game loads.
    fn shipped() -> ShippedAssets {
        ShippedAssets::new(&["pieces/common.wesl", "pieces/terrain.wesl"])
    }

    #[test]
    fn a_listed_file_is_shipped() {
        assert!(shipped().contains(Path::new("pieces/terrain.wesl")));
        assert!(shipped().contains(Path::new("./pieces/terrain.wesl")));
    }

    /// The shape of the probe the live site answered with a 503 on
    /// 2026-11-22 (`shaders/ground_common/hash21.wesl`): an item of a module
    /// asked for as a module of its own.
    #[test]
    fn an_imported_items_guessed_module_is_not_shipped() {
        assert!(!shipped().contains(Path::new("pieces/common/hash21.wesl")));
    }

    #[test]
    fn a_meta_file_is_shipped_only_when_listed() {
        let meta = meta_path_of(Path::new("pieces/terrain.wesl"));
        assert_eq!(meta, Path::new("pieces/terrain.wesl.meta"));
        assert!(!shipped().contains(&meta));
        assert!(ShippedAssets::new(&["pieces/terrain.wesl.meta"]).contains(&meta));
    }

    /// Bevy's own cases for `get_meta_path`.
    #[test]
    fn the_meta_path_is_the_one_bevy_asks_for() {
        assert_eq!(meta_path_of(Path::new("foo")), Path::new("foo.meta"));
        assert_eq!(
            meta_path_of(Path::new("foo.bar")),
            Path::new("foo.bar.meta")
        );
    }

    #[test]
    fn a_path_that_climbs_out_of_the_folder_is_not_shipped() {
        assert!(!shipped().contains(Path::new("../pieces/terrain.wesl")));
        assert!(!shipped().contains(Path::new("/pieces/terrain.wesl")));
        assert!(!shipped().contains(Path::new("pieces/../pieces/terrain.wesl")));
    }
}
