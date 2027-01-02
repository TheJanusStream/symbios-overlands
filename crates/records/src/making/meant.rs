//! The words a shape grammar gives a meaning of its own, as `symbios-shape`
//! reads them. Whoever writes rules names none of them so, and whoever reads
//! rules by their words knows one of these from a call.

/// What does something by itself where a rule could be called
/// (`symbios_shape::grammar`, `parse_op`).
const DOES: [&str; 30] = [
    "Align",
    "Attach",
    "Center",
    "Comp",
    "Extrude",
    "Fit",
    "I",
    "IfClear",
    "IfInside",
    "IfOccluded",
    "IfTouches",
    "Label",
    "Mat",
    "Mirror",
    "Offset",
    "Pick",
    "Polygon",
    "RegSnap",
    "Repeat",
    "Roof",
    "Rotate",
    "Scale",
    "Scatter",
    "ShapeL",
    "ShapeU",
    "Size",
    "Split",
    "SplitArea",
    "Taper",
    "Translate",
];
/// What draws nothing, wherever it is called.
pub(super) const NOTHING: &str = "NIL";
/// What a line or one of its choices starts with.
const STARTS: [&str; 6] = ["attr", "const", "else", "extends", "style", "when"];
/// What a split goes along; what a number may be asked of, and by which
/// names (`scope.x`, `split.i`); and what is worked out of numbers.
const COUNTS: [&str; 21] = [
    "X", "Y", "Z", "scope", "split", "depth", "x", "y", "z", "i", "n", "rand", "floor", "ceil",
    "rint", "abs", "sqrt", "pow", "clamp", "min", "max",
];

/// Whether `word` does something by itself at the end of a rule, where a
/// rule's name would call that rule.
pub(super) fn does(word: &str) -> bool {
    DOES.contains(&word)
}

/// Whether the grammar gives `word` a meaning of its own, so that no rule is
/// called so.
pub fn meant(word: &str) -> bool {
    does(word) || word == NOTHING || STARTS.contains(&word) || COUNTS.contains(&word)
}

#[cfg(test)]
mod tests {
    use symbios_shape::grammar::parse_ops;
    use symbios_shape::ops::ShapeOp;

    use super::*;

    /// The list is the parser's own: none of them is read as a rule's name,
    /// and a name beside them is.
    #[test]
    fn what_does_something_by_itself_calls_no_rule() {
        let calls = |word: &str| {
            let read = parse_ops(&format!("{word}(1)"));
            matches!(read.as_deref(), Ok([ShapeOp::Rule(_)]))
        };
        for word in DOES {
            assert!(!calls(word), "{word} is read as a rule");
        }
        for word in ["Inner", "Sizes", "i", "A"] {
            assert!(calls(word), "{word} is read as no rule");
        }
    }
}
