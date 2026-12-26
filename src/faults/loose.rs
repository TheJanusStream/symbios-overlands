//! Parts that hang free of the thing they belong to (#1477).
//!
//! Two parts touch when their surfaces come within
//! [`CONTACT_M`] of each other or one lies wholly
//! inside the other's closed solid ([`super::body`]); what the ground holds up
//! holds up all it touches. A world's own ground is `--floating-report`'s
//! (`render_tool::floating`); here a thing is asked by itself, on a level
//! plane, as a catalogue entry is checked.

use super::body::{Body, CONTACT_M};

/// Which of a body's parts it stands by, and so which are free of it.
pub(crate) struct Anchoring {
    /// Each part's group of touching parts ([`Body::components`]).
    pub(crate) component: Vec<usize>,
    /// Whether each part is in a group the generator stands by.
    pub(crate) anchored: Vec<bool>,
    /// Whether it was the ground that held them, rather than the first
    /// part's group where no part reaches the ground.
    pub(crate) by_ground: bool,
}

/// What the body stands by: every group of touching parts that reaches the
/// ground (`grounded`, one flag a part), or, where no part does, the first
/// part's group. Class a is every part outside them - in the world report
/// and in the catalogue's per-item check alike (the test-only `free_parts`).
pub(crate) fn anchoring(body: &Body, grounded: &[bool]) -> Anchoring {
    let component = body.components();
    let by_ground = grounded.iter().any(|g| *g);
    let mut held = vec![false; grounded.len()];
    for (i, &c) in component.iter().enumerate() {
        if (by_ground && grounded[i]) || (!by_ground && i == 0) {
            held[c] = true;
        }
    }
    let anchored = component.iter().map(|&c| held[c]).collect();
    Anchoring {
        component,
        anchored,
        by_ground,
    }
}

/// How far a lone generator reaches along the ground from its own origin,
/// in x or in z, with what it draws higher than `over` (m): the terminals of
/// its shape grammars with its primitives, which is all that
/// `measure` sees. For a guard on the lot a building fits.
#[cfg(test)]
pub(crate) fn plan_reach(root: &crate::pds::Generator, over: f32) -> f32 {
    Body::of(root)
        .parts
        .iter()
        .filter(|part| part.max.y > over)
        .map(|part| {
            let far = part.min.abs().max(part.max.abs());
            far.x.max(far.z)
        })
        .fold(0.0, f32::max)
}

/// The parts of a lone generator that float free of it, each by its node's
/// path and as one line naming it: class a as the report reads a snapped
/// placement, the ground the generator's own plane, y = 0. For the
/// catalogue's overhaul guard and census (#1575,
/// `catalogue::items::overhaul`): a catalogue item is checked as it is
/// built, with no world under it, so class b - over falling ground - is not
/// asked, and what the report cannot see it cannot judge here either
/// (`render_tool::floating::NOT_CHECKED`): a part resting on an L-system or a sign reads as free.
/// A street building's check asks it too (#1598).
pub(crate) fn free_parts(root: &crate::pds::Generator) -> Vec<(Vec<usize>, String)> {
    let body = Body::of(root);
    let grounded: Vec<bool> = body
        .parts
        .iter()
        .map(|part| part.min.y <= CONTACT_M)
        .collect();
    let Anchoring { anchored, .. } = anchoring(&body, &grounded);
    body.parts
        .iter()
        .zip(&anchored)
        .filter(|(_, held)| !**held)
        .map(|(part, _)| {
            let centre = (part.min + part.max) * 0.5;
            let mut line = format!(
                "{} at children{:?}, centred [{:.2}, {:.2}, {:.2}]",
                part.kind, part.path, centre.x, centre.y, centre.z
            );
            if let Some(terminal) = &part.terminal {
                line.push_str(&format!(" terminal {}", terminal.json()));
            }
            (part.path.clone(), line)
        })
        .collect()
}
