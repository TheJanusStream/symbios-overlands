//! The build's version in the URL of every bundle file the browser fetches
//! (#1918).
//!
//! GitHub Pages serves the site's files with a short `max-age`, and a normal
//! reload revalidates only the page itself. So for a while after every deploy
//! a browser asking for the same file names ran a mix of its cached old files
//! and the new ones - a wasm-bindgen glue beside another build's wasm, an app
//! beside another build's worker - and the world half-loaded until a forced
//! reload. Each bundle URL now carries the build's git sha as `?v=<sha>`, so
//! the files a deploy brings are URLs no cache has seen.
//!
//! The page versions the app's two files: `index.html` holds a `BUILD_SHA`
//! the deploy writes in (deploy.yml, "Assemble Site"). The app versions the
//! gen-worker's two from the sha it was built with
//! ([`crate::build_info::git_sha`], stamped by the same deploy). An unstamped
//! build - every local one - keeps the bare names. The web asset reader
//! versions the app's runtime assets (`assets/`, its shaders among them) by
//! the same [`version_query`] (`web_assets::version`, #1955). The packed copy
//! of the app's wasm and what unpacks it (#2126) are the page's, and the page
//! versions them; the worker's wasm is a tenth of the app's and has no such copy.
//!
//! A query rather than files named by their sha: GitHub Pages serves the
//! current file whatever the query, so a page left running across a deploy
//! that starts a worker afterwards fetches the new pair, which the job wire is
//! built to talk to (`gen_jobs`' `#[serde(default)]` fields over named
//! msgpack), where a file named by the old sha would answer 404. The trade
//! leaves one narrow mix open: a page served from its own cache within its
//! `max-age` after a deploy asks for its old sha's URLs, and where the browser
//! kept only part of that build - the glue, say, but not the wasm - the
//! server answers the rest with the new file. Files named by sha would fail
//! loudly there instead.
//!
//! Target-neutral so the tests reach it; only the wasm worker backend calls it.

/// The gen-worker's glue, relative to the page, without a version.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const WORKER_GLUE: &str = "./gen-worker.js";

/// The gen-worker's wasm, relative to the page, without a version.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) const WORKER_WASM: &str = "./gen-worker_bg.wasm";

/// `?v=<sha>` for a stamped build, nothing for an unstamped one.
///
/// Only hex digits go into a URL: `"unknown"`, what an unstamped build says,
/// and anything else leave the names bare.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn version_query(sha: &str) -> String {
    if !sha.is_empty() && sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        format!("?v={sha}")
    } else {
        String::new()
    }
}

/// The gen-worker's glue and wasm, relative to the page, both versioned by
/// [`version_query`].
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn worker_files(sha: &str) -> (String, String) {
    let version = version_query(sha);
    (
        format!("{WORKER_GLUE}{version}"),
        format!("{WORKER_WASM}{version}"),
    )
}

/// The module a gen-worker starts from: it imports the glue and hands the
/// glue's `init` the wasm by URL.
///
/// gloo-worker's own starter calls `init()` with no argument, and the glue
/// then fetches its wasm from a URL resolved against its own, which keeps
/// the path and drops the query. A versioned glue would still meet whatever
/// wasm the cache holds under the bare name - the mix this module exists to
/// end - so the app writes the starter itself.
///
/// Both URLs must be absolute: a module started from a `blob:` URL has no
/// base to resolve a relative one against. They go in as JSON strings, which
/// are JavaScript string literals, so no character of a page address can end
/// a literal early.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn loader_source(glue_url: &str, wasm_url: &str) -> String {
    let glue = serde_json::Value::from(glue_url);
    let wasm = serde_json::Value::from(wasm_url);
    format!("import init from {glue};\nawait init({{ module_or_path: {wasm} }});\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamped_build_versions_both_worker_files_alike() {
        let (glue, wasm) = worker_files("1a2b3c4");
        assert_eq!(glue, "./gen-worker.js?v=1a2b3c4");
        assert_eq!(wasm, "./gen-worker_bg.wasm?v=1a2b3c4");
    }

    #[test]
    fn an_unstamped_build_keeps_the_bare_names() {
        let (glue, wasm) = worker_files("unknown");
        assert_eq!(glue, WORKER_GLUE);
        assert_eq!(wasm, WORKER_WASM);
        assert_eq!(version_query(""), "");
    }

    #[test]
    fn only_hex_digits_go_into_a_url() {
        for odd in ["1a2b3c4&x=1", "../1a2b", "1a2b 3c4", "1a2b3c4#", "g1a2b3c"] {
            assert_eq!(version_query(odd), "", "{odd:?} reached a URL");
        }
    }

    #[test]
    fn the_loader_hands_init_the_versioned_wasm() {
        let source = loader_source(
            "https://example.org/overlands/gen-worker.js?v=1a2b3c4",
            "https://example.org/overlands/gen-worker_bg.wasm?v=1a2b3c4",
        );
        assert_eq!(
            source,
            "import init from \"https://example.org/overlands/gen-worker.js?v=1a2b3c4\";\n\
             await init({ module_or_path: \
             \"https://example.org/overlands/gen-worker_bg.wasm?v=1a2b3c4\" });\n"
        );
    }

    #[test]
    fn no_page_address_can_end_a_loader_literal_early() {
        let source = loader_source(
            "https://example.org/a\"b'c\\d/gen-worker.js",
            "https://example.org/a\"b'c\\d/gen-worker_bg.wasm",
        );
        assert!(
            source.starts_with(
                "import init from \"https://example.org/a\\\"b'c\\\\d/gen-worker.js\";"
            ),
            "{source}"
        );
    }

    /// The page and the deploy name the same line for the sha, and every
    /// bundle URL in the page carries it. The deploy refuses a page that did
    /// not take the stamp; this catches the two drifting apart before a
    /// deploy does.
    #[test]
    fn the_deploy_stamps_the_line_the_page_versions_its_bundles_by() {
        let page = include_str!("../../index.html");
        let deploy = include_str!("../../.github/workflows/deploy.yml");
        let placeholder = "const BUILD_SHA = '';";
        // The deploy's stamp matches the whole line, so the page must hold it
        // as one line of its own - not only in a comment beside a line the
        // stamp no longer finds.
        let named: Vec<&str> = page
            .lines()
            .filter(|line| line.contains("const BUILD_SHA"))
            .collect();
        assert_eq!(
            named.len(),
            1,
            "index.html must name BUILD_SHA on exactly one line: {named:?}"
        );
        assert_eq!(
            named[0].trim_start(),
            placeholder,
            "the deploy stamps only a line that is exactly `{placeholder}`"
        );
        assert!(
            deploy.contains("s/^([[:space:]]*)const BUILD_SHA = '';\\$/"),
            "deploy.yml no longer stamps the whole `{placeholder}` line"
        );
        assert!(
            page.contains("const VERSION = BUILD_SHA ? '?v=' + BUILD_SHA : '';"),
            "index.html no longer builds its query the way version_query does"
        );
        for name in [
            "symbios-overlands.js",
            "symbios-overlands_bg.wasm",
            "symbios-overlands-webgpu.js",
            "symbios-overlands-webgpu_bg.wasm",
        ] {
            assert!(
                page.contains(&format!("'./{name}' + VERSION")),
                "index.html loads {name} without the build's version"
            );
        }
        assert_eq!(version_query("1a2b3c4"), "?v=1a2b3c4");
    }

    /// The page takes the packed program, and what unpacks it, under names the
    /// deploy gives them; were one of them missing, the page would fall back on
    /// the plain program and be right in all but the wait. And the card a phone
    /// gets names a size the deploy holds the packed programs to.
    #[test]
    fn the_deploy_puts_what_the_page_unpacks_on_the_site() {
        let page = include_str!("../../index.html");
        let deploy = include_str!("../../.github/workflows/deploy.yml");
        for asked in [
            "import('./unpack.js' + VERSION)",
            "fetch('./unpacker.wasm' + VERSION)",
            "wasm.replace('.wasm', '.wasm.br')",
        ] {
            assert!(page.contains(asked), "index.html no longer has {asked}");
        }
        for made in [
            "cp crates/unpacker/unpack.js ./dist/",
            "release/unpacker.wasm ./dist/",
            "node scripts/pack_wasm.mjs ./dist/${{ matrix.out_name }}_bg.wasm",
            "node scripts/pack_wasm.mjs --check ./dist/unpacker.wasm",
        ] {
            assert!(deploy.contains(made), "deploy.yml no longer has {made}");
        }
        let budgets: Vec<f64> = deploy
            .lines()
            .filter_map(|line| line.trim().strip_prefix("check ./dist/symbios-overlands"))
            .filter_map(|line| line.split(' ').nth(2)?.parse().ok())
            .collect();
        assert_eq!(budgets.len(), 2, "a budget for each packed program");
        for budget in budgets {
            let about = format!("about {:.0} MB", budget / 1e6);
            assert_eq!(
                page.matches(&about).count(),
                2,
                "the phone card says {about}, in its first words and in a link's"
            );
        }
    }
}
