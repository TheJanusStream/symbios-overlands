//! The source as text, for the tests that hold a rule over it.

/// The folder the paths of these tests start at: the repository.
pub fn root() -> &'static std::path::Path {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Every `.rs` file under `rel`, recursively.
///
/// One walk for all of them: the OAuth transport scan in
/// `oauth::capped_fetch` walks the whole of `src` rather than `src/ui`, and
/// a second copy of this walk is how two scans drift apart.
pub fn rust_sources_under(rel: &str) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut stack = vec![root.join(rel)];
    // What was cut out of `src` into crates of its own is still asked with it.
    if rel == "src" {
        let cut_out = std::fs::read_dir(root.join("crates")).expect("crates/ is readable");
        let cut_out = cut_out.map(|entry| entry.expect("dir entry").path());
        let before = stack.len();
        stack.extend(cut_out.filter_map(|of| {
            let manifest = std::fs::read_to_string(of.join("Cargo.toml")).ok()?;
            manifest
                .contains("\nname = \"overlands-")
                .then(|| of.join("src"))
        }));
        assert!(
            stack.len() >= before + 7,
            "the crates cut out of src were not found"
        );
    }
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{rel} readable: {e}")) {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    out
}

/// `source` with its test modules blanked: from a column-0
/// `#[cfg(test)]` whose next line declares a module, through that
/// module's closing brace (or the `;` of an out-of-line `mod name;`),
/// every line is emptied. Everything else is kept - production code
/// after a mid-file test module included - and every line keeps its
/// number.
///
/// Needed because a scan that bans a string is itself a file
/// containing that string - both scans below found their own needles
/// before this existed. Test code draws no widgets and ships no copy,
/// so blanking it is not a compromise.
pub fn non_test_source(source: &str) -> std::borrow::Cow<'_, str> {
    // The blank starts at the `#[cfg(test)]` that introduces a test
    // MODULE, not at the first one in the file.
    //
    // It used to be the first one, on the reasoning that an attribute
    // at column 0 is the crate's convention for a top-level test
    // module. That stopped being true, and silently: `toolbar.rs`
    // carries a `#[cfg(test)] const` at line 250 of 1900, and
    // `room/placements.rs` and `room/generators/tree.rs` each carry a
    // `#[cfg(test)] thread_local!` counter - so for those three files
    // every scan built on this helper (the four vocabulary scans, the
    // glyph law, the raw-number-widget ban, the panel-flag guard) had
    // been reading the first few hundred lines and calling it the
    // file. A blind scan passes, which is the failure mode none of
    // them can report.
    //
    // Found by `every_panel_flag_write_is_guarded`'s floor assertion -
    // the guard count fell by one when a fourth such item was added.
    // That floor is the only reason this was visible at all.
    //
    // And the blank ends where that module ends (#1967). It used to run
    // to the end of the file, on the reasoning that the test module is
    // the last thing in it. Twelve files said otherwise, silently again:
    // `player/mod.rs` declares `#[cfg(test)] mod air_fleet;` at line 79,
    // `ui/login/mod.rs` keeps `mirror_login_activity` after its test
    // module, `network/lifecycle.rs` its `liveness` - and every scan
    // built on this helper read none of what followed.
    //
    // Braces are counted on `code_only`'s output, so one inside a
    // string, a char or a comment does not count; that output keeps
    // every newline, so its line numbers are the source's. A source
    // that is nothing but tests comes back as empty lines: no file in
    // the tree looks like that, but a caller's synthetic control does.
    let code = code_only(source);
    let code_lines: Vec<&str> = code.split('\n').collect();
    let mut blank = vec![false; code_lines.len()];
    let mut line = 0;
    while line < code_lines.len() {
        let opens = code_lines[line].starts_with("#[cfg(test)]")
            && code_lines
                .get(line + 1)
                .is_some_and(|next| declares_a_module(next));
        if !opens {
            line += 1;
            continue;
        }
        let end = test_module_end(&code_lines, line + 1);
        blank[line..=end].fill(true);
        line = end + 1;
    }
    if !blank.contains(&true) {
        return std::borrow::Cow::Borrowed(source);
    }
    let mut kept = String::with_capacity(source.len());
    for (n, text) in source.split('\n').enumerate() {
        if n > 0 {
            kept.push('\n');
        }
        if !blank.get(n).copied().unwrap_or(false) {
            kept.push_str(text);
        }
    }
    std::borrow::Cow::Owned(kept)
}

/// `source` with every comment and string/char literal blanked to
/// spaces, newlines kept.
///
/// For a scan that has to read Rust's PUNCTUATION rather than its
/// words - matching brackets, finding the `;` that ends a statement.
/// The disabled-control scan in [`super::super::affordances`] does
/// exactly that, and without this it read the `;` in
///
/// ```text
/// // field is already tinted `status.error`; this says why.
/// ```
///
/// as the end of the statement above it, and reported a control that
/// states its reason perfectly well as missing one. A scan that cries
/// wolf is a scan somebody deletes, so the lexing is shared rather
/// than re-derived per scan - the same reasoning as
/// [`non_test_source`] and [`string_literals`].
///
/// Blanked rather than removed, like the log-line cut below, so byte
/// offsets and line numbers still point at the source.
///
/// Raw strings (`r"…"`, `r#"…"#`) are NOT special-cased: none appear
/// in the production halves of `src/ui` or `src/editor_gizmo`, and the
/// failure mode if one arrives is a desynced lexer, which shows up as
/// a spurious report rather than a silent pass. That is the trade the
/// literal lexer already makes.
pub fn code_only(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                out.push_str("  ");
                chars.next();
                for c in chars.by_ref() {
                    out.push(if c == '\n' { '\n' } else { ' ' });
                    if c == '\n' {
                        break;
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                out.push_str("  ");
                chars.next();
                let mut depth = 1usize;
                while depth > 0 {
                    let Some(c) = chars.next() else { break };
                    match (c, chars.peek()) {
                        ('*', Some('/')) => {
                            chars.next();
                            out.push_str("  ");
                            depth -= 1;
                        }
                        ('/', Some('*')) => {
                            chars.next();
                            out.push_str("  ");
                            depth += 1;
                        }
                        ('\n', _) => out.push('\n'),
                        _ => out.push(' '),
                    }
                }
            }
            // Same lifetime-vs-literal care `string_literals` takes:
            // `'a` opening a lifetime is not a literal, and eating one
            // would desync everything after it.
            '\'' if is_char_literal(&chars) => {
                out.push(' ');
                if chars.peek() == Some(&'\\') {
                    chars.next();
                    out.push(' ');
                }
                chars.next();
                chars.next();
                out.push_str("  ");
            }
            '"' => {
                out.push(' ');
                loop {
                    match chars.next() {
                        None => break,
                        Some('"') => {
                            out.push(' ');
                            break;
                        }
                        Some('\\') => {
                            out.push(' ');
                            if let Some(c) = chars.next() {
                                out.push(if c == '\n' { '\n' } else { ' ' });
                            }
                        }
                        Some(c) => out.push(if c == '\n' { '\n' } else { ' ' }),
                    }
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether the `'` just consumed opens a char literal rather than a
/// lifetime. `rest` starts at the character after the quote.
pub fn is_char_literal(rest: &std::iter::Peekable<std::str::Chars<'_>>) -> bool {
    let mut probe = rest.clone();
    match probe.next() {
        Some('\\') => {
            probe.next();
            probe.next() == Some('\'')
        }
        Some(_) => probe.next() == Some('\''),
        None => false,
    }
}

/// The last line of the test module declared on `mod_line` of
/// `code_lines` (`code_only`'s output, split into lines): the line its
/// braces close on, the declaration itself for an out-of-line
/// `mod name;`, or the last line of the file for braces that never
/// close - the rest of the file goes, which is what the old cut did.
fn test_module_end(code_lines: &[&str], mod_line: usize) -> usize {
    let mut depth = 0usize;
    let mut opened = false;
    for (n, line) in code_lines.iter().enumerate().skip(mod_line) {
        for c in line.chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            if opened && depth == 0 {
                return n;
            }
        }
        if !opened && line.trim_end().ends_with(';') {
            return n;
        }
    }
    code_lines.len().saturating_sub(1)
}

/// Whether `line` declares a module - the shape that makes the
/// `#[cfg(test)]` above it a test module rather than one test-only
/// item among the production code.
fn declares_a_module(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("mod ")
        || line.starts_with("pub mod ")
        || line.starts_with("pub(crate) mod ")
        || line.starts_with("pub(super) mod ")
}
