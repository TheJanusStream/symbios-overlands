//! What is left of a house: its outer walls on its own lot, high at one
//! corner and down to a sill at the others, a doorway, a window here and
//! there, and what fell inside. Its walls are of the stuff its theme's
//! houses are of, so a ruin is of the town that stands beside it.

use std::collections::HashMap;

use crate::catalogue::Street;
use crate::pds::{Fp3, Generator, GeneratorKind, SovereignMaterialSettings};

/// The rules: a lot as wide and as deep as its copy's values say, each wall
/// in pieces whose heights run from corner to corner. A height is a share of
/// `WallH`; `Down` is how far a wall goes into the ground.
const RULES: &str = r#"const WallD = 0.5
const WallH = 5.2
const Down = 0.7
Lot --> Translate(-Frontage / 2, -Down, -Depth / 2) Size(Frontage, Down, Depth) Wash
Body --> 34% Round(1, 0.42, 0.1, 0.5) | 33% Round(0.5, 1, 0.45, 0.08) | 33% Round(0.12, 0.4, 1, 0.55)
Round(a, b, c, d) --> Split(Z) { WallD: Front(a, b) | ~1: Sides(a, b, c, d) | WallD: Rear(d, c) }
Front(a, b) --> Split(X) { ~1: Piece(a) | ~1: Piece(a * 0.8 + b * 0.2) | 1.5: NIL | ~1: Piece(a * 0.2 + b * 0.8) | ~1: Piece(b) }
Rear(a, b) --> Split(X) { ~1: Piece(a) | ~1: Hole(a * 0.75 + b * 0.25) | ~1: Piece((a + b) / 2) | ~1: Hole(a * 0.25 + b * 0.75) | ~1: Piece(b) }
Sides(a, b, c, d) --> Split(X) { WallD: Side(a, d) | ~1: Floor | WallD: Side(b, c) }
Side(a, b) --> Split(Z) { ~1: Piece(a * 0.9 + b * 0.1) | ~1: Hole(a * 0.7 + b * 0.3) | ~1: Piece((a + b) / 2) | ~1: Hole(a * 0.3 + b * 0.7) | ~1: Piece(a * 0.1 + b * 0.9) }
Piece(h) --> Size(scope.x, Down + max(0.2, WallH * h * rand(0.82, 1.12) - 0.25), scope.z) I("Wall")
Hole(h) --> when(h < 0.58): Piece(h) | else: Size(scope.x, Down + WallH * h * rand(0.88, 1.02), scope.z) Split(Y) { Down + 0.95: Solid | 1.35: Open | ~1: Solid }
Open --> when(scope.x > scope.z): Split(X) { 0.45: Solid | ~1: NIL | 0.45: Solid } | else: Split(Z) { 0.45: Solid | ~1: NIL | 0.45: Solid }
Solid --> I("Wall")
Floor --> Split(X) { ~1: Fell(0.2) | ~1: Fell(0.5) | ~1: Fell(0.8) }
Fell(at) --> 45% NIL | 55% Translate(scope.x * 0.15, 0, scope.z * at * rand(0.5, 1)) Size(rand(0.7, 1.7), Down + rand(0.2, 0.75), rand(0.6, 1.3)) I("Wall")"#;

/// The most colours the walls of one kind of house are left in.
const MOST_COLOURS: usize = 3;

/// The first colours of a house's walls its rules name: what most of the
/// lot's walls are of. Nothing that shines: nobody lit a lamp here.
fn walls_of(rules: &str, stuff: &HashMap<String, SovereignMaterialSettings>) -> Vec<String> {
    // The house's own rules begin at its lot; what its theme shares stands
    // ahead of them, ornaments first.
    let own = &rules[rules.find("\nLot -->").unwrap_or(0)..];
    let mut found: Vec<String> = Vec::new();
    for text in [own, rules] {
        for (at, _) in text.match_indices("Mat(\"") {
            let name = text[at + 5..].split('"').next().unwrap_or_default();
            let open = ["Glass", "Room", "Shop"]
                .iter()
                .any(|word| name.contains(word));
            let new = !open && !found.iter().any(|other| other == name);
            if new && found.len() < MOST_COLOURS && stuff.get(name).is_some_and(dull) {
                found.push(name.to_string());
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    found
}

/// Whether it neither shines nor is a metal.
fn dull(stuff: &SovereignMaterialSettings) -> bool {
    let glow = stuff.emission_color.0.iter().sum::<f32>() * stuff.emission_strength.0;
    glow < 0.01 && stuff.metallic.0 < 0.6
}

/// The one generator every ruin among `house`'s kind is drawn from: a copy's
/// values are its `Frontage` and its `Depth`, and its seed says what stands.
pub fn walls(house: &dyn Street) -> Option<Generator> {
    let whole = house.generator();
    let body = whole.children.first()?;
    let GeneratorKind::Shape {
        grammar_source,
        footprint,
        materials,
        ..
    } = &body.kind
    else {
        return None;
    };
    let slots = walls_of(grammar_source, materials);
    let kept: HashMap<_, _> = materials
        .iter()
        .filter(|(slot, _)| slots.contains(slot))
        .map(|(slot, stuff)| (slot.clone(), stuff.clone()))
        .collect();
    let share = 100 / slots.len().max(1);
    let wash = slots
        .iter()
        .map(|slot| format!("{share}% Mat(\"{slot}\") Body"))
        .collect::<Vec<_>>()
        .join(" | ");
    let mut root = Generator::from_kind(GeneratorKind::Shape {
        grammar_source: [
            format!("const Frontage = {}", footprint.0[0]),
            format!("const Depth = {}", footprint.0[2]),
            RULES.to_string(),
            format!("Wash --> {wash}"),
        ]
        .join("\n"),
        root_rule: "Lot".to_string(),
        footprint: Fp3([footprint.0[0], 0.0, footprint.0[2]]),
        seed: 0,
        materials: kept,
        round_meshes: Vec::new(),
        solid_meshes: vec!["Wall".to_string()],
    });
    root.transform = whole.transform;
    Some(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::entries;

    /// Every street house of every theme leaves walls behind, of a few of
    /// its own colours.
    #[test]
    fn every_house_leaves_walls() {
        for entry in entries() {
            let Some(street) = entry.street() else {
                continue;
            };
            let left = walls(street).unwrap_or_else(|| panic!("{}: nothing left", entry.slug()));
            let GeneratorKind::Shape { materials, .. } = &left.kind else {
                panic!("{}: no grammar", entry.slug());
            };
            let mut slots: Vec<_> = materials.keys().collect();
            slots.sort();
            assert!(
                (1..=MOST_COLOURS).contains(&slots.len()),
                "{}: {slots:?}",
                entry.slug()
            );
        }
    }
}
