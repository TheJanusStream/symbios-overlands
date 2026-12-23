//! Buildings of the kit raised by the street's own rules (#972): the shapes
//! and openings of `street_metropolis.cga` and a piece's rules after them,
//! as one `Shape` node in the street's palette. So the terrace, the walk-up
//! and the towers are laid from the same bricks as the streets they stand
//! in, at the record cost of their rules.

use crate::catalogue::items::street::{OPENINGS, statements};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::street_metropolis::materials;

/// The meshes the shared rules turn, and the ones a visitor walks into.
const ROUND: [&str; 2] = ["Disc", "Tube"];
const SOLID: [&str; 8] = [
    "Disc", "Door", "Pane", "Rail", "Roof", "Trim", "Tube", "Wall",
];

/// `rules` raised on a lot of `[frontage, depth]`, its middle over the
/// origin and its front to -Z. The rules start at `Lot`, whose origin is the
/// lot's corner; along a front face x runs from +X to -X.
pub(super) fn raised(rules: &str, [frontage, depth]: [f32; 2], seed: u64) -> Generator {
    let grammar_source = statements(rules)
        .into_iter()
        .chain(OPENINGS.iter().map(|rule| rule.to_string()))
        .collect::<Vec<_>>()
        .join("\n");
    let mut palette = materials();
    palette.retain(|slot, _| grammar_source.contains(&format!("Mat(\"{slot}\"")));
    let drawn = |meshes: &[&str]| {
        meshes
            .iter()
            .filter(|mesh| grammar_source.contains(&format!("I(\"{mesh}\")")))
            .map(|mesh| mesh.to_string())
            .collect()
    };
    let (round_meshes, solid_meshes) = (drawn(&ROUND), drawn(&SOLID));
    let mut building = Generator::from_kind(GeneratorKind::Shape {
        grammar_source,
        root_rule: "Lot".to_string(),
        footprint: Fp3([frontage, 0.0, depth]),
        seed,
        materials: palette,
        round_meshes,
        solid_meshes,
    });
    building.transform.translation = Fp3([-frontage / 2.0, 0.0, -depth / 2.0]);
    building
}
