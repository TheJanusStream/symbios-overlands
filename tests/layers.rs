//! The layers of `src/`, held: a module reads only what lies below it.
//!
//! The program is being cut into crates, so that a change to one part no longer
//! rebuilds and retests all of them. The records and the vehicles are crates
//! already (`crates/`), and the compiler holds them; the catalogue and the
//! seeded worlds are still modules of the game. A crate cannot name one above
//! it; a module can, and nobody notices. This reads the source and notices.
//!
//! [`LAYERS`] is the map. A module that is not on it belongs to the game, the
//! top layer, which may read everything. Tests are held to the same rule, but
//! not all of them keep it yet: [`TESTS_THAT_REACH_UP`] counts what is left,
//! file by file, and its numbers only ever go down.
//!
//! What is read is the source's words, not its meaning: every path that starts
//! at `crate`, `self` or `super`, in a `use` or in the code. Comments, doc links
//! and strings are not looked at. One thing paths do not show: a method that a
//! higher module adds to a lower one's type (`impl GeneratorKind { .. }` in the
//! world builder) is called from below without naming anybody. So a type gets
//! its own methods in its own layer, and that is held as well.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

struct Layer {
    name: &'static str,
    modules: &'static [&'static str],
    /// The layers below that it may read, itself aside.
    reads: &'static [&'static str],
}

/// From the bottom up, on top of the records, which every layer may read and
/// which are a crate of their own. What two layers beside each other need lies
/// there.
const LAYERS: &[Layer] = &[
    Layer {
        name: "catalogue",
        modules: &["catalogue"],
        reads: &[],
    },
    Layer {
        name: "worlds",
        modules: &["seeded_defaults"],
        reads: &["catalogue"],
    },
];

const GAME: &str = "game";

/// How many times the tests of a file still name a layer above their own. Such
/// a test cannot come along when its layer becomes a crate: it moves up to the
/// layer it asks about, or makes do with something small and made up.
const TESTS_THAT_REACH_UP: &[(&str, usize)] = &[
    ("catalogue/items/alien_monolithic/relic.rs", 1),
    ("catalogue/items/civic/world_banner.rs", 2),
    ("catalogue/items/cyberpunk/tests.rs", 2),
    ("catalogue/items/industrial_park/crate_conveyor.rs", 1),
    ("catalogue/items/industrial_park/gantry_crane.rs", 1),
    ("catalogue/items/plants/groundcover.rs", 2),
    ("catalogue/items/util/checks.rs", 2),
    ("seeded_defaults/room/audio/tests.rs", 1),
    ("seeded_defaults/room/climate.rs", 1),
    ("seeded_defaults/room/grass.rs", 1),
];

fn layer_of(module: &str) -> &'static str {
    LAYERS
        .iter()
        .find(|layer| layer.modules.contains(&module))
        .map_or(GAME, |layer| layer.name)
}

fn may_read(from: &str, to: &str) -> bool {
    from == to
        || from == GAME
        || LAYERS
            .iter()
            .any(|layer| layer.name == from && layer.reads.contains(&to))
}

/// One word or sign of the source and the line it stands on; the source's
/// comments, strings and characters are left out.
#[derive(Clone, Copy)]
struct Token<'a> {
    text: &'a str,
    line: usize,
}

fn tokens(source: &str) -> Vec<Token<'_>> {
    let bytes = source.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80;
    let (mut found, mut at, mut line) = (Vec::new(), 0, 1);
    while at < bytes.len() {
        let start = at;
        let rest = &source.as_bytes()[at..];
        let b = bytes[at];
        if rest.starts_with(b"//") {
            at += rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
        } else if rest.starts_with(b"/*") {
            at += block_comment(rest);
        } else if let Some(length) = raw_string(rest) {
            at += length;
        } else if b == b'"' {
            at += quoted(rest);
        } else if b == b'\'' {
            at += character(source, at);
        } else if word(b) {
            at += rest.iter().position(|&b| !word(b)).unwrap_or(rest.len());
            found.push(Token {
                text: &source[start..at],
                line,
            });
        } else {
            at += if rest.starts_with(b"::") { 2 } else { 1 };
            if !b.is_ascii_whitespace() {
                found.push(Token {
                    text: &source[start..at],
                    line,
                });
            }
        }
        line += bytes[start..at].iter().filter(|&&b| b == b'\n').count();
    }
    found
}

/// The length of the block comment `rest` starts with; they nest.
fn block_comment(rest: &[u8]) -> usize {
    let (mut depth, mut at) = (1, 2);
    while at < rest.len() && depth > 0 {
        let step = &rest[at..];
        if step.starts_with(b"/*") {
            depth += 1;
            at += 2;
        } else if step.starts_with(b"*/") {
            depth -= 1;
            at += 2;
        } else {
            at += 1;
        }
    }
    at
}

/// The length of the raw string `rest` starts with, if it starts with one.
fn raw_string(rest: &[u8]) -> Option<usize> {
    let after_r = match rest {
        [b'r', ..] => 1,
        [b'b', b'r', ..] => 2,
        _ => return None,
    };
    let hashes = rest[after_r..].iter().take_while(|&&b| b == b'#').count();
    let open = after_r + hashes;
    if rest.get(open) != Some(&b'"') {
        return None;
    }
    let mut at = open + 1;
    while at < rest.len() {
        let closes = rest[at] == b'"'
            && rest[at + 1..].len() >= hashes
            && rest[at + 1..at + 1 + hashes].iter().all(|&b| b == b'#');
        at += 1;
        if closes {
            return Some(at + hashes);
        }
    }
    Some(rest.len())
}

/// The length of the string `rest` starts with.
fn quoted(rest: &[u8]) -> usize {
    let mut at = 1;
    while at < rest.len() && rest[at] != b'"' {
        at += if rest[at] == b'\\' { 2 } else { 1 };
    }
    (at + 1).min(rest.len())
}

/// The length of the character that starts at `at`, or of the lone quote of a
/// lifetime.
fn character(source: &str, at: usize) -> usize {
    let mut after = source[at + 1..].chars();
    match after.next() {
        Some('\\') => {
            let close = source[at + 3..].find('\'').unwrap_or(0);
            close + 4
        }
        Some(c) if after.next() == Some('\'') => c.len_utf8() + 2,
        _ => 1,
    }
}

/// A path out of the source, from the crate's root, and the line it starts on.
struct Named {
    path: Vec<String>,
    line: usize,
    in_test: bool,
}

/// What a file names, and which of its child modules are there for tests only.
#[derive(Default)]
struct Read {
    named: Vec<Named>,
    test_children: Vec<Vec<String>>,
    /// The types it gives methods of their own (`impl T {`), with the line.
    own_methods: Vec<(String, usize)>,
}

/// Reads the file of `module`; `is_test` when the file itself is a test's.
fn read(source: &str, module: &[String], is_test: bool) -> Read {
    let tokens = tokens(source);
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text);
    let mut out = Read::default();
    // The inline modules open at this point: name, and the token that closes them.
    let mut open: Vec<(String, usize)> = Vec::new();
    let mut test_until = 0;
    let mut at = 0;
    while at < tokens.len() {
        open.retain(|(_, end)| at < *end);
        let here = || -> Vec<String> {
            let inline = open.iter().map(|(name, _)| name.clone());
            module.iter().cloned().chain(inline).collect()
        };
        let in_test = is_test || at < test_until;
        if text(at) == "#" && text(at + 1) == "[" {
            let end = closing(&tokens, at + 1);
            if text(at + 2) == "cfg" && asks_for_test(&tokens[at..end]) {
                test_until = test_until.max(item_end(&tokens, end + 1));
            }
            at = end + 1;
            continue;
        }
        if text(at) == "mod" && text(at + 2) == ";" && in_test {
            let mut child = here();
            child.push(text(at + 1).to_owned());
            out.test_children.push(child);
        }
        if text(at) == "mod" && text(at + 2) == "{" {
            open.push((text(at + 1).to_owned(), closing(&tokens, at + 2)));
            at += 3;
            continue;
        }
        if text(at) == "impl" {
            let line = tokens[at].line;
            let of = own_methods_of(&tokens, at);
            out.own_methods
                .extend(of.map(|name| (name.to_owned(), line)));
        }
        let starts = matches!(text(at), "crate" | "self" | "super")
            && text(at + 1) == "::"
            && (at == 0 || text(at - 1) != "::");
        if starts {
            let mut leaves = Vec::new();
            let line = tokens[at].line;
            at = tree(&tokens, at, &mut Vec::new(), &mut leaves);
            out.named.extend(leaves.into_iter().filter_map(|leaf| {
                Some(Named {
                    path: from_root(&leaf, here())?,
                    line,
                    in_test,
                })
            }));
            continue;
        }
        at += 1;
    }
    out
}

/// The token closing the bracket at `open`.
fn closing(tokens: &[Token], open: usize) -> usize {
    let mut depth = 0;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.text {
            "{" | "[" | "(" => depth += 1,
            "}" | "]" | ")" => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    tokens.len()
}

/// Whether a `cfg` holds in tests only: it names `test`, and not as `not(test)`.
fn asks_for_test(attribute: &[Token]) -> bool {
    (0..attribute.len())
        .any(|i| attribute[i].text == "test" && !(i >= 2 && attribute[i - 2].text == "not"))
}

/// The type an `impl` at `at` gives methods of its own; none for a trait's, and
/// none for the `impl Trait` of a signature.
fn own_methods_of<'a>(tokens: &[Token<'a>], at: usize) -> Option<&'a str> {
    let before = at.checked_sub(1).map_or("}", |i| tokens[i].text);
    if !matches!(before, "}" | ";" | "]" | "{" | "unsafe") {
        return None;
    }
    let (mut name, mut depth, mut last) = (None, 0, "");
    for token in &tokens[at + 1..] {
        match token.text {
            "<" => depth += 1,
            ">" if last != "-" => depth -= 1,
            "for" if depth == 0 => return None,
            "{" | "where" if depth == 0 => return name,
            word if depth == 0 && word.starts_with(char::is_alphabetic) => name = Some(word),
            _ => {}
        }
        last = token.text;
    }
    None
}

/// Just past the item that starts at `from`: its `;` or its closing brace.
fn item_end(tokens: &[Token], from: usize) -> usize {
    let mut at = from;
    while at < tokens.len() {
        match tokens[at].text {
            ";" => return at + 1,
            "{" => return closing(tokens, at) + 1,
            "(" | "[" => at = closing(tokens, at) + 1,
            "}" | ")" | "]" => return at,
            _ => at += 1,
        }
    }
    at
}

/// Reads the path at `at`, or the tree of paths a `use` writes, into `leaves`;
/// gives the first token after it.
fn tree<'a>(
    tokens: &[Token<'a>],
    mut at: usize,
    path: &mut Vec<&'a str>,
    leaves: &mut Vec<Vec<&'a str>>,
) -> usize {
    let text = |i: usize| tokens.get(i).map_or("", |t| t.text);
    let depth = path.len();
    loop {
        if text(at) == "{" {
            let end = closing(tokens, at);
            at += 1;
            while at < end {
                at = tree(tokens, at, path, leaves).max(at + 1);
            }
            at += 1;
            break;
        }
        let word = text(at).starts_with(|c: char| c.is_alphabetic() || c == '_');
        if word {
            path.push(text(at));
            at += 1;
        } else if text(at) == "*" {
            at += 1;
        }
        let goes_on = text(at + 1) == "{"
            || text(at + 1) == "*"
            || text(at + 1).starts_with(|c: char| c.is_alphabetic() || c == '_');
        if word && text(at) == "::" && goes_on {
            at += 1;
            continue;
        }
        if path.len() > depth {
            leaves.push(path.clone());
        }
        if text(at) == "as" {
            at += 2;
        }
        break;
    }
    path.truncate(depth);
    at
}

/// `super::super::x` as module `here` means it, from the crate's root.
fn from_root(path: &[&str], mut here: Vec<String>) -> Option<Vec<String>> {
    let mut rest = path;
    if path[0] == "crate" {
        here.clear();
        rest = &path[1..];
    } else {
        if path[0] == "self" {
            rest = &path[1..];
        }
        while rest.first() == Some(&"super") {
            here.pop()?;
            rest = &rest[1..];
        }
    }
    here.extend(rest.iter().map(|&s| s.to_owned()));
    Some(here)
}

fn source_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a folder of src lists") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|e| e == "rs") {
            into.push(path);
        }
    }
}

/// `pds/room/wire.rs` as `pds`, `room`, `wire`.
fn module_of(relative: &Path) -> Vec<String> {
    let mut parts: Vec<String> = relative
        .with_extension("")
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    if parts.last().is_some_and(|last| last == "mod") {
        parts.pop();
    }
    parts
}

/// The names of the modules `src/` has at its top.
fn top_modules() -> BTreeSet<String> {
    std::fs::read_dir(source_root())
        .expect("src lists")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.is_dir() || path.extension().is_some_and(|e| e == "rs"))
        .map(|path| {
            let name = path.file_stem().expect("a name");
            name.to_string_lossy().into_owned()
        })
        .filter(|name| name != "lib" && name != "main" && name != "bin")
        .collect()
}

/// One place that names a layer it may not.
struct Upward {
    file: String,
    line: usize,
    path: String,
    from: &'static str,
    to: &'static str,
    in_test: bool,
}

/// Every file of `src/`, its module and what it says.
fn read_source() -> Vec<(PathBuf, Vec<String>, Read)> {
    let root = source_root();
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files.sort();
    let workers = std::thread::available_parallelism().map_or(4, usize::from);
    let share = files.len().div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        let root = &root;
        let parts: Vec<_> = files
            .chunks(share)
            .map(|chunk| scope.spawn(move || chunk.iter().map(|f| read_file(root, f)).collect()))
            .collect();
        let done = parts.into_iter();
        done.flat_map(|part| -> Vec<_> { part.join().expect("a file reads") })
            .collect()
    })
}

/// Every upward reference of the layers under the game.
fn upward() -> Vec<Upward> {
    let tops = top_modules();
    let mut read_all = read_source();
    read_all.retain(|(_, module, _)| module.first().is_some_and(|top| layer_of(top) != GAME));
    let test_modules: BTreeSet<&[String]> = read_all
        .iter()
        .flat_map(|(_, _, read)| read.test_children.iter().map(Vec::as_slice))
        .collect();
    let mut found = Vec::new();
    for (path, module, read) in &read_all {
        let is_test = (1..=module.len()).any(|n| test_modules.contains(&module[..n]));
        let from = layer_of(&module[0]);
        for named in &read.named {
            let Some(top) = named.path.first().filter(|top| tops.contains(*top)) else {
                continue;
            };
            let to = layer_of(top);
            if !may_read(from, to) {
                found.push(Upward {
                    file: shown(path),
                    line: named.line,
                    path: named.path.join("::"),
                    from,
                    to,
                    in_test: named.in_test || is_test,
                });
            }
        }
    }
    found
}

/// A path under `src/` with the slashes of any system.
fn shown(relative: &Path) -> String {
    relative.to_string_lossy().replace('\\', "/")
}

fn read_file(root: &Path, file: &Path) -> (PathBuf, Vec<String>, Read) {
    let relative = file.strip_prefix(root).expect("under src");
    let module = module_of(relative);
    let source = std::fs::read_to_string(file).expect("a source file reads");
    let read = read(&source, &module, false);
    (relative.to_owned(), module, read)
}

/// What a layer may read, in words.
fn allowed(from: &str) -> String {
    let reads = LAYERS
        .iter()
        .find(|l| l.name == from)
        .map_or(&[][..], |l| l.reads);
    let mut names = vec![from];
    names.extend(reads);
    names.join(" and ")
}

const WHAT_TO_DO: &str = "\
The modules of src/ stand in layers, and each reads only what lies below it: a change up here must not rebuild what
lies down there, and one day the layers are crates, which could not name each other upwards at all. Three ways out:
  - what both need moves down: into the lower of the two, or into the records when neither may read the other
    (docs/architecture.md, \"Project layout\");
  - what the lower one needs to know is handed to it, as an argument or a small trait that the upper one implements;
  - the code that needs both moves up, a test as well.
A new module that belongs below the game goes onto LAYERS in tests/layers.rs.";

/// No module names one above its layer, outside tests.
#[test]
fn a_module_reads_only_what_lies_below_it() {
    let lines: Vec<String> = upward()
        .iter()
        .filter(|up| !up.in_test)
        .map(|up| {
            format!(
                "  src/{}:{} names crate::{}, which is {}; {} may read {}",
                up.file,
                up.line,
                up.path,
                up.to,
                up.from,
                allowed(up.from)
            )
        })
        .collect();
    assert!(
        lines.is_empty(),
        "{} upward:\n{}\n\n{WHAT_TO_DO}",
        lines.len(),
        lines.join("\n")
    );
}

/// The tests that still reach up are the ones counted, and no more: a file's
/// number is held from above, and from below so that it is lowered when one of
/// them is turned round.
#[test]
fn the_tests_that_reach_up_only_get_fewer() {
    let mut now: BTreeMap<String, Vec<Upward>> = BTreeMap::new();
    for up in upward().into_iter().filter(|up| up.in_test) {
        now.entry(up.file.clone()).or_default().push(up);
    }
    let listed: BTreeMap<&str, usize> = TESTS_THAT_REACH_UP.iter().copied().collect();
    let mut wrong = Vec::new();
    for (file, ups) in &now {
        let most = listed.get(file.as_str()).copied().unwrap_or(0);
        if ups.len() > most {
            wrong.push(format!(
                "  the tests of src/{file} name a higher layer {} times, {most} are allowed:",
                ups.len()
            ));
            wrong.extend(ups.iter().map(|up| {
                format!(
                    "    line {}: crate::{} ({} to {})",
                    up.line, up.path, up.from, up.to
                )
            }));
        }
    }
    for (file, most) in listed {
        let count = now.get(file).map_or(0, Vec::len);
        if count < most {
            wrong.push(format!(
                "  the tests of src/{file} are down from {most} to {count}: write that into \
                 TESTS_THAT_REACH_UP in tests/layers.rs{}",
                if count == 0 {
                    ", or take the line out"
                } else {
                    ""
                }
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}\n\n{WHAT_TO_DO}", wrong.join("\n"));
}

/// A type gets its own methods in its own layer. Elsewhere a trait of one's own
/// or a function does the same, and says at the call where it comes from; and a
/// crate may not write `impl` for another's type at all.
#[test]
fn a_type_gets_its_own_methods_in_its_own_layer() {
    let mut wrong = Vec::new();
    for (path, module, read) in read_source() {
        let here = module.first().map_or(GAME, |top| layer_of(top));
        for (name, line) in &read.own_methods {
            let mut imports = read.named.iter().map(|named| &named.path);
            let Some(from) = imports.find(|path| path.len() > 1 && path.last() == Some(name))
            else {
                continue;
            };
            let home = layer_of(&from[0]);
            if home != here {
                wrong.push(format!(
                    "  src/{}:{line} gives methods to {name}, a type of the layer {home}, in {here}",
                    shown(&path)
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "\n{}\n\nWhoever calls such a method leans on this module and no path shows it. Make it a function or a trait \
         of\nthis layer, or move it down to the type, with what it needs.",
        wrong.join("\n")
    );
}

/// Every module on the map is there.
#[test]
fn the_layers_name_modules_that_exist() {
    let tops = top_modules();
    for module in LAYERS.iter().flat_map(|layer| layer.modules) {
        assert!(
            tops.contains(*module),
            "LAYERS in tests/layers.rs names `{module}`, and src/ has no such module"
        );
    }
}

/// The reader itself: what it takes for a path, whose module a `super` means,
/// and what it takes for a test.
#[test]
fn the_reader_finds_paths_and_leaves_words_alone() {
    let source = r##"
        //! crate::ui::in_a_comment
        use crate::{pds::{Fp, room::*}, ui::toast as t};
        fn f<'a>(c: char) -> &'a str { let _ = '"'; super::up::one(); self::own::two(); "crate::ui::text" }
        const R: &str = r#"crate::ui::"raw"#; /* crate::ui::a /* nested */ crate::ui::b */
        mod inner { fn g() { super::super::x::y::<u8>(); } }
        #[cfg(not(test))] fn h() { crate::a::b() }
        #[cfg(all(test, unix))] mod tests { fn i(x: [u8; 2]) { crate::c::d() } }
        #[cfg(test)] mod elsewhere;
        fn j() { crate::e::f() }
        impl<'a, T: Fn(u8) -> u8> up::Grown<'a, T> where T: Copy { fn k(x: impl Into<u8>) {} }
        impl From<Grown> for u8 {}
    "##;
    let module = ["pds".to_owned(), "room".to_owned()];
    let read = read(source, &module, false);
    let of = |in_test: bool| -> Vec<String> {
        let named = read.named.iter().filter(|n| n.in_test == in_test);
        named.map(|n| n.path.join("::")).collect()
    };
    assert_eq!(
        of(false),
        [
            "pds::Fp",
            "pds::room",
            "ui::toast",
            "pds::up::one",
            "pds::room::own::two",
            "pds::x::y",
            "a::b",
            "e::f"
        ]
    );
    assert_eq!(of(true), ["c::d"]);
    assert_eq!(read.test_children, [["pds", "room", "elsewhere"]]);
    assert_eq!(read.named[0].line, 3);
    assert_eq!(read.own_methods, [("Grown".to_owned(), 11)]);
}

/// The crates the game was cut into are tested, linted and documented by the
/// bare commands of the gate and of CI, which take `default-members`; and what
/// they keep for tests above them (their feature `test-kit`) is asked for by
/// `[dev-dependencies]` alone, so that no program is ever built with it.
#[test]
fn the_crates_are_tested_and_ship_nothing_made_for_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let top = std::fs::read_to_string(root.join("Cargo.toml")).expect("the manifest reads");
    let tested = top
        .lines()
        .find(|line| line.starts_with("default-members = "))
        .expect("default-members, on one line");
    let mut manifests = vec![(String::from("Cargo.toml"), top.clone())];
    let mut ours = 0;
    for entry in std::fs::read_dir(root.join("crates")).expect("crates/ is readable") {
        let of = entry.expect("an entry reads").file_name();
        let of = format!("crates/{}", of.to_string_lossy());
        let manifest = std::fs::read_to_string(root.join(&of).join("Cargo.toml"))
            .expect("every folder of crates/ is a crate");
        if manifest.contains("\nname = \"overlands-") {
            ours += 1;
            assert!(
                tested.contains(&format!("\"{of}\"")),
                "{of} is not among the default-members of Cargo.toml: no gate would run its tests"
            );
        }
        manifests.push((format!("{of}/Cargo.toml"), manifest));
    }
    assert!(ours >= 3, "only {ours} of our crates were found");

    let mut asked_by_tests = 0;
    for (file, manifest) in &manifests {
        let mut section = "";
        for line in manifest.lines().map(str::trim) {
            if line.starts_with('[') {
                section = line;
            } else if line.contains("test-kit") && !line.starts_with('#') {
                let for_tests = section.ends_with("dev-dependencies]");
                asked_by_tests += usize::from(for_tests);
                assert!(
                    for_tests || (section == "[features]" && line.starts_with("test-kit = ")),
                    "{file} switches `test-kit` on for more than tests, under {section}: {line}"
                );
            }
        }
    }
    assert!(
        asked_by_tests >= 3,
        "only {asked_by_tests} uses of `test-kit` were seen"
    );
}

/// Bevy looks for `assets/` in the folder of the package a program belongs to,
/// and the programs belong to `crates/programs`, which has none: `cargo run`
/// would draw without a shader or a picture. `.cargo/config.toml` names the right
/// folder for everything cargo starts, this test among it.
#[test]
fn what_cargo_starts_finds_the_assets() {
    let root = std::env::var_os("BEVY_ASSET_ROOT")
        .expect("BEVY_ASSET_ROOT, from the [env] table of .cargo/config.toml");
    let shaders = Path::new(&root).join("assets/shaders");
    assert!(shaders.is_dir(), "no such folder: {}", shaders.display());
}
