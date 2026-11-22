//! The list of files the web build ships (#1958): every file under `assets/`,
//! the folder deploy.yml copies beside the page.
//!
//! Shared by `build.rs`, which writes the list into the web build, and the
//! tests below, which walk the real folder, so the rule is tested where it
//! runs. Plain `std` only: a build script has none of the crate's
//! dependencies.

use std::io;
use std::path::Path;

/// Every file under `root`, as a path relative to it with `/` between the
/// parts, sorted.
pub fn shipped_files(root: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    collect(root, root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect(root: &Path, dir: &Path, files: &mut Vec<String>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        // `file_type` does not follow links, so a linked folder is neither
        // walked nor listed: following links could recurse forever.
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &path, files)?;
            continue;
        }
        if kind.is_symlink() && path.is_dir() {
            continue;
        }
        let relative = path.strip_prefix(root).map_err(io::Error::other)?;
        let parts = relative
            .components()
            .map(|part| part.as_os_str().to_str())
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| io::Error::other(format!("{} is not UTF-8", relative.display())))?;
        files.push(parts.join("/"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Vec<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        shipped_files(&root).expect("assets/ can be listed")
    }

    /// The list names files as the reader is asked for them: relative to
    /// `assets/`, `/` between the parts, nested files included, in order.
    /// (No shader is named here: `tests/shader_compose.rs` takes every shader
    /// path written in src/ for one the game loads. The shaders are read by
    /// `every_module_a_shader_imports_is_shipped`.)
    #[test]
    fn the_list_names_every_file_relative_to_assets() {
        let files = shipped();
        for file in ["client-metadata.json", "fonts/NotoSans-Regular.ttf"] {
            assert!(
                files.iter().any(|f| f == file),
                "{file} missing from {files:?}"
            );
        }
        assert!(
            files
                .iter()
                .all(|f| !f.contains('\\') && !f.starts_with('/')),
            "{files:?}"
        );
        let mut sorted = files.clone();
        sorted.sort();
        assert_eq!(files, sorted);
    }

    /// The module an `import` line of `shader` names, as a shipped file - for
    /// the two spellings our shaders' own modules take: `super::name`, a
    /// sibling of the importing file, and `package::shaders::name`. `None`
    /// for anything else (`bevy_pbr::...` and the rest of Bevy's own, which
    /// the binary registers).
    fn imported_file(shader: &str, line: &str) -> Option<String> {
        let path = line.trim_start().strip_prefix("import ")?;
        let (dir, rest) = if let Some(rest) = path.strip_prefix("super::") {
            (shader.rsplit_once('/').map_or("", |(dir, _)| dir), rest)
        } else {
            ("shaders", path.strip_prefix("package::shaders::")?)
        };
        let module: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        Some(if dir.is_empty() {
            format!("{module}.wesl")
        } else {
            format!("{dir}/{module}.wesl")
        })
    }

    /// Every module a shipped shader imports is shipped too. A module the
    /// list lacked would be "not found" on the web without a request, and
    /// every material importing it would stop drawing there, as they all did
    /// when the server lost one (#1958).
    #[test]
    fn every_module_a_shader_imports_is_shipped() {
        let files = shipped();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let shaders: Vec<&String> = files.iter().filter(|f| f.ends_with(".wesl")).collect();
        assert!(!shaders.is_empty(), "no shaders in {files:?}");
        let mut imports = 0;
        for shader in shaders {
            let source = std::fs::read_to_string(root.join(shader)).expect("a shader reads");
            for file in source
                .lines()
                .filter_map(|line| imported_file(shader, line))
            {
                assert!(
                    files.contains(&file),
                    "{shader} imports {file}, which is not shipped"
                );
                imports += 1;
            }
        }
        assert!(imports > 0, "no shader import was read: the scan is broken");
    }

    /// Made-up paths under `pieces/`, and the one answer that must name the
    /// shaders folder is joined rather than written: `tests/shader_compose.rs`
    /// takes every shader path written in src/ for one the game loads.
    #[test]
    fn an_import_line_names_its_module_file() {
        let terrain = "pieces/terrain.wesl";
        assert_eq!(
            imported_file(terrain, "import super::common::{snow_settled, puddle_at};"),
            Some("pieces/common.wesl".to_string())
        );
        assert_eq!(
            imported_file(
                terrain,
                "  import package::shaders::storm_common::storm_gust;"
            ),
            Some(["shaders", "storm_common.wesl"].join("/"))
        );
        assert_eq!(
            imported_file(terrain, "import bevy_pbr::prepass::utils as prepass_utils;"),
            None
        );
        assert_eq!(
            imported_file(terrain, "let wet = super::common::puddle_at(uv);"),
            None
        );
    }
}
