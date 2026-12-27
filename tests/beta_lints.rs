//! What the next toolchain's clippy refuses, and ours does not see yet.
//!
//! CI lints with the beta compiler as well, and whoever works without one hears
//! of it from a red check after the push. One lint of its kind has done that
//! four times (#1908, 75e74f8c, d13b4af9, 15de8902): a closure round a sum of
//! floats that costs nothing. It stops at the first crate that has one, so the
//! rest of the workspace is not looked at either. This looks at all of it.
//!
//! It goes once the pinned toolchain refuses these by itself.

use std::path::{Path, PathBuf};

/// Closures that are right although they look like it: the sums in them are of
/// vectors, whose operators are calls.
const OF_VECTORS: &[&str] = &[
    "((a + b) * 0.5, (b - a) / len, len)",
    "(world_pos - tracker.last_translation) / dt",
    "Approach { tau: hit.distance / speed, point: hit.point1 + inward * wings.radius, }",
];

/// Every `.rs` file of ours under `dir`.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a folder of ours reads") {
        let path = entry.expect("an entry reads").path();
        if path.is_dir() {
            if path.file_name().is_none_or(|name| name != "target") {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|end| end == "rs") {
            found.push(path);
        }
    }
}

/// What stands from the start of `text` to the bracket that closes it, on one
/// line.
fn body(text: &str) -> String {
    let mut depth = 0;
    let end = text.find(|c: char| {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        depth < 0
    });
    let inside = &text[..end.unwrap_or(text.len())];
    inside.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `body` is worked out from floats and calls nothing. A sum of whole
/// numbers may overflow and an index may miss, so clippy leaves the closure
/// there; a division or a number with a point is what tells floats here.
fn is_cheap(body: &str) -> bool {
    let bytes = body.as_bytes();
    let before = |at: usize| at.checked_sub(1).map_or(b' ', |at| bytes[at]);
    let calls = body.char_indices().any(|(at, c)| match c {
        '(' | '[' => before(at).is_ascii_alphanumeric() || b"_)]>!".contains(&before(at)),
        ';' | '?' => true,
        _ => false,
    });
    let number = |at: usize| {
        before(at).is_ascii_digit() && bytes.get(at + 1).is_some_and(u8::is_ascii_digit)
    };
    let floats = body.contains(" / ") || body.match_indices('.').any(|(at, _)| number(at));
    floats && !calls && !OF_VECTORS.contains(&body)
}

#[test]
fn no_closure_stands_round_a_sum_of_floats() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "crates", "tests"] {
        sources(&root.join(dir), &mut files);
    }
    assert!(files.len() > 500, "only {} sources were found", files.len());
    let (mut looked_at, mut wrong) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a source reads");
        for lazy in [
            ".then(||",
            ".unwrap_or_else(||",
            ".or_else(||",
            ".ok_or_else(||",
        ] {
            for (at, _) in text.match_indices(lazy) {
                looked_at += 1;
                let body = body(&text[at + lazy.len()..]);
                if is_cheap(&body) {
                    let line = text[..at].lines().count();
                    wrong.push(format!("{}:{line}: {lazy} {body}", file.display()));
                }
            }
        }
    }
    assert!(looked_at > 500, "only {looked_at} closures were found");
    assert!(
        wrong.is_empty(),
        "clippy on beta wants `then_some`, `unwrap_or` or their like here:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn a_cheap_body_is_told_from_one_that_does_something() {
    for cheap in [
        "[east / off, north / off]",
        "y0 + (y1 - y0) * (r0 - out) / (r0 - r1)",
        "along * 0.5",
    ] {
        assert!(is_cheap(cheap), "{cheap}");
    }
    for not in [
        "i - 1",
        "i + nx * ny",
        "rows[k] / 2.0",
        "off.sqrt() / 2.0",
        "vec![1.5]",
        "",
    ] {
        assert!(!is_cheap(not), "{not}");
    }
}
