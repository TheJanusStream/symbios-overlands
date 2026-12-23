//! How the two great buildings of the works are raised (#972): from the
//! rules their street neighbours share (`street_works.cga`,
//! `street_works_roof.cga`) and rules of their own, as one Shape, so that a
//! landmark and the street before it are of one brick and one glass.
//!
//! The street's rules hang their choices on a fit, which these buildings
//! have not: what they are declared with here only picks a paint (`Dye`),
//! and says how high the storeys of a court wall are. Of the shared rules a
//! record keeps those that its building reaches, and of the palette the
//! slots those name.

use std::collections::HashSet;

use crate::catalogue::items::street::{OPENINGS, statements};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::street_works::materials;

/// A building of the works: its rules, the lot they stand on, and the
/// figures the shared rules ask for.
pub(super) struct Works {
    pub rules: &'static str,
    /// Its lot's width and depth (m), its corner the rules' origin.
    pub lot: [f32; 2],
    /// Storeys, frontage and depth as the shared rules count them.
    pub fit: [u32; 3],
    /// The height of its ground storey and of each over it (m).
    pub storey_m: [f32; 2],
}

/// `works` with the middle of its lot at `at`, for a root in the ground's
/// frame.
pub(super) fn raised(works: &Works, at: [f32; 3]) -> Generator {
    let [w, d] = works.lot;
    let [storeys, frontage, depth] = works.fit;
    let [ground, floor] = works.storey_m;
    let given = [
        format!("const Storeys = {storeys}"),
        format!("const Frontage = {frontage}"),
        format!("const Depth = {depth}"),
        format!("const GroundH = {ground}"),
        format!("const FloorH = {floor}"),
    ];
    let all: Vec<String> = statements(works.rules)
        .into_iter()
        .chain(OPENINGS.iter().map(|rule| rule.to_string()))
        .collect();
    let grammar_source = given
        .into_iter()
        .chain(reached(all))
        .collect::<Vec<_>>()
        .join("\n");
    let drawn = |names: &[&str]| -> Vec<String> {
        names
            .iter()
            .filter(|name| grammar_source.contains(&format!("I(\"{name}\")")))
            .map(|name| name.to_string())
            .collect()
    };
    let mut slots = materials();
    slots.retain(|slot, _| grammar_source.contains(&format!("Mat(\"{slot}\")")));
    let kind = GeneratorKind::Shape {
        root_rule: "Lot".to_string(),
        footprint: Fp3([w, 0.0, d]),
        seed: 11,
        materials: slots,
        round_meshes: drawn(&["Disc", "Tube"]),
        solid_meshes: drawn(&["Disc", "Door", "Pane", "Roof", "Trim", "Tube", "Wall"]),
        grammar_source,
    };
    let [x, y, z] = at;
    let mut building = Generator::from_kind(kind);
    building.transform.translation = Fp3([x - w / 2.0, y, z - d / 2.0]);
    building
}

/// The statements that `Lot` leads to, in their order: a rule that is never
/// drawn would cost the record its bytes for nothing.
fn reached(all: Vec<String>) -> Vec<String> {
    let head = |statement: &str| -> String {
        statement
            .trim_start_matches("const ")
            .chars()
            .take_while(|c| c.is_alphanumeric())
            .collect()
    };
    let mut seen: HashSet<String> = HashSet::new();
    let mut open = vec!["Lot".to_string()];
    while let Some(name) = open.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        for statement in all.iter().filter(|s| head(s) == name) {
            open.extend(
                statement
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|word| word.starts_with(char::is_uppercase))
                    .map(str::to_string),
            );
        }
    }
    all.into_iter()
        .filter(|s| seen.contains(&head(s)))
        .collect()
}
