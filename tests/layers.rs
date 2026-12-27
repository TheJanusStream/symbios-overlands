//! The parts of the program, held where the compiler does not hold them.
//!
//! The program is several crates (`crates/`, and the game in `src/`), so that a
//! change to one no longer rebuilds and retests all of them. A crate cannot name
//! one above it, but nothing keeps it from naming one below that it was cut loose
//! from on purpose; docs/architecture.md, "Project layout", has the map. What is
//! left to look after is that the map stays as it is, that every crate is
//! tested, that nothing made for tests is shipped, and that a program finds its
//! files though it belongs to another package.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Which of our crates each is built with, and which its tests ask besides. The
/// vehicles, the catalogue and the worlds stand beside the game: they are handed
/// to it in tables, so that a change to one of them does not build it again.
/// One line in a manifest would undo that, and every test would still pass.
const BUILT_WITH: &[(&str, &[&str], &[&str])] = &[
    ("records", &[], &[]),
    ("vehicles", &["records"], &[]),
    ("catalogue", &["records"], &["game", "worlds"]),
    ("worlds", &["records"], &["catalogue", "game"]),
    ("game", &["records"], &["catalogue", "vehicles", "worlds"]),
    ("render", &["catalogue", "game", "worlds"], &["vehicles"]),
    ("agent", &["game"], &["catalogue", "vehicles", "worlds"]),
];

/// What the tests of the crates below the game still ask it for: what the game
/// makes of a piece or of a world, and the land it digs, on which a seeded
/// world's places and games are walked to (#2120). Better less than more: a
/// change to the game links these tests again.
const ASKED_ABOVE_BY_TESTS: &[(&str, &str)] = &[
    (
        "crates/catalogue/src/lib.rs",
        "use symbios_overlands::{banner, wind, world_builder};",
    ),
    (
        "crates/worlds/src/lib.rs",
        "use symbios_overlands::{grass, play, sound_clock, terrain, weather};",
    ),
];

#[test]
fn a_crate_is_built_with_what_the_map_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (name, built_with, tests_ask) in BUILT_WITH {
        let of = match *name {
            "game" => String::from("Cargo.toml"),
            name => format!("crates/{name}/Cargo.toml"),
        };
        let manifest = std::fs::read_to_string(root.join(&of)).expect("the manifest reads");
        let (mut built, mut asked) = (BTreeSet::new(), BTreeSet::new());
        let mut section = "";
        for line in manifest.lines().map(str::trim) {
            if line.starts_with('[') {
                section = line;
                continue;
            }
            let other = match line.split(['.', ' ', '=']).next() {
                Some("symbios-overlands") => "game",
                Some(word) => match word.strip_prefix("overlands-") {
                    Some(other) => other,
                    None => continue,
                },
                None => continue,
            };
            if section.ends_with("dev-dependencies]") {
                asked.insert(other);
            } else if section.ends_with("dependencies]") && !section.starts_with("[workspace") {
                built.insert(other);
            }
        }
        let asked: Vec<&str> = asked.difference(&built).copied().collect();
        assert_eq!(
            built.into_iter().collect::<Vec<_>>(),
            *built_with,
            "{of}, [dependencies]: what goes beyond the map is built again with every change to it"
        );
        assert_eq!(
            asked, *tests_ask,
            "{of}, [dev-dependencies]: what its tests ask besides"
        );
    }
}

#[test]
fn the_tests_below_the_game_ask_it_for_no_more_than_this() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for below in ["catalogue", "records", "vehicles", "worlds"] {
        let mut stack = vec![root.join("crates").join(below).join("src")];
        while let Some(folder) = stack.pop() {
            for entry in std::fs::read_dir(folder).expect("a folder of source lists") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let source = std::fs::read_to_string(&path).expect("a source file reads");
                    let file = path.strip_prefix(root).expect("under the root");
                    let file = file.to_string_lossy().replace('\\', "/");
                    let named = source.lines().map(str::trim).filter(|line| {
                        line.contains("symbios_overlands") && !line.starts_with("//")
                    });
                    found.extend(named.map(|line| (file.clone(), line.to_owned())));
                }
            }
        }
    }
    found.sort();
    let found: Vec<(&str, &str)> = found.iter().map(|(f, l)| (&**f, &**l)).collect();
    assert_eq!(
        found, ASKED_ABOVE_BY_TESTS,
        "a test that needs more of the game belongs into the game; one that needs less, take it off the list"
    );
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
    let gate = std::fs::read_to_string(root.join("scripts/gate.sh")).expect("the gate reads");
    let swept = gate
        .lines()
        .find(|line| line.starts_with("anew="))
        .expect("anew=, on one line");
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
            let built_as = format!("overlands_{}", of.trim_start_matches("crates/"));
            assert!(
                of == "crates/programs" || swept.contains(&built_as),
                "{built_as} is not among `anew` in scripts/gate.sh: its old results would stay for ever"
            );
        }
        manifests.push((format!("{of}/Cargo.toml"), manifest));
    }
    assert!(ours >= 7, "only {ours} of our crates were found");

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

/// The game asks what it was not built with through tables, and a program hands
/// them in first thing: one it forgets stops it at the first question, which may
/// be minutes in. This asks the source of each program for every table there is.
#[test]
fn every_program_hands_in_every_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: PathBuf| std::fs::read_to_string(path).expect("a source file reads");
    let mut doors = Vec::new();
    for folder in ["src", "crates/records/src"] {
        for file in std::fs::read_dir(root.join(folder)).expect("a folder of source lists") {
            let path = file.expect("an entry").path();
            if path.extension().is_some_and(|e| e == "rs")
                && read(path.clone()).contains("\npub fn install(")
            {
                let name = path.file_stem().expect("a name");
                doors.push(name.to_string_lossy().into_owned());
            }
        }
    }
    assert!(doors.len() >= 3, "only these tables were found: {doors:?}");
    for program in ["main.rs", "bin/render.rs", "bin/agent.rs"] {
        let source = read(root.join("crates/programs/src").join(program));
        for door in &doors {
            assert!(
                source.contains(&format!("::{door}::install(&overlands_")),
                "{program} does not hand in the table of `{door}`"
            );
        }
    }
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
