//! How the great buildings of the night market are raised (#972): from the
//! rules their street neighbours share (`street_market.cga` and its
//! sisters) and rules of their own, as one Shape, so that a
//! landmark and the street before it are of one concrete and one glass.
//!
//! The street's rules hang their choices on a fit, which these buildings
//! have not: what they are declared with here only picks a paint (`Dye`),
//! and says how high the storeys of a court wall are. Of the shared rules a
//! record keeps those that its building reaches, and of the palette the
//! slots those name.

use std::collections::HashSet;

use crate::catalogue::items::street::{OPENINGS, statements};
use crate::catalogue::items::util::{firm, foundation_block, nest, slab};
use crate::pds::{Fp3, Generator, GeneratorKind};

use super::coats::Coat;
use super::street_market::{ROUND, SOLID, materials};
use super::tubes::{Picture, Sketch};

/// A building of the market: its rules, the lot they stand on, and the
/// figures the shared rules ask for.
pub(super) struct Tower {
    pub rules: &'static str,
    /// Its lot's width and depth (m), its corner the rules' origin.
    pub lot: [f32; 2],
    /// Storeys, frontage and depth as the shared rules count them.
    pub fit: [u32; 3],
    /// The height of its ground storey and of each over it (m).
    pub storey_m: [f32; 2],
    /// The plinth it stands on (m).
    pub plinth: [f32; 3],
    /// How far its footing reaches into the ground (m).
    pub founded: f32,
}

impl Tower {
    /// Where a point of its rules lies in the piece's frame: they count from
    /// a corner of the lot's front, along it, up from the plinth and out to
    /// the street.
    pub(super) fn place(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let [w, d] = self.lot;
        [w / 2.0 - x, self.plinth[1] + y, -d / 2.0 - z]
    }

    /// The building on its plinth. The footing
    /// carries the building and what is `kept` with it, its signs, so a ruin
    /// takes neither, nor knocks a sign off its wall into the air; the
    /// `pieces` it may.
    pub(super) fn built(&self, kept: Vec<Generator>, pieces: Vec<Generator>) -> Generator {
        let [w, h, d] = self.plinth;
        let root = firm(slab(self.plinth, [0.0, h / 2.0, 0.0], Coat::Stone));
        let foot = foundation_block(w + 0.2, d + 0.2, [0.0, 0.0], self.founded);
        let mut trunk = vec![raised(self)];
        trunk.extend(kept);
        let mut parts = vec![nest(foot, trunk)];
        parts.extend(pieces);
        nest(root, parts)
    }
}

/// `picture` as a sign `size` wide about `at` - facing the back where that
/// is negative - on a rack of iron rods held off a wall `back` behind it.
pub(super) fn sign(
    sketch: &mut Sketch,
    picture: &Picture,
    at: [f32; 3],
    size: f32,
    cord: f32,
    back: f32,
) {
    let gas = [Coat::Magenta, Coat::Cyan, Coat::Acid];
    sketch.picture(picture, at, size, cord, gas);
    let (wide, inward) = (size.abs(), size.signum());
    let rail = at[2] + inward * (cord + 0.02);
    let point = |x: f32, y: f32, z: f32| [at[0] + x * wide, at[1] + y * wide, z];
    for x in [-0.27, 0.27] {
        let post = 0.045 + wide * 0.004;
        sketch.rod(Coat::Iron, point(x, -0.5, rail), point(x, 0.5, rail), post);
        for y in [-0.38, 0.38] {
            let wall = at[2] + inward * back;
            sketch.rod(Coat::Iron, point(x, y, rail), point(x, y, wall), 0.05);
        }
    }
    for k in 0..7 {
        let y = -0.42 + 0.14 * k as f32;
        sketch.rod(
            Coat::Iron,
            point(-0.46, y, rail),
            point(0.46, y, rail),
            0.022 + wide * 0.002,
        );
    }
}

/// `tower` with the middle of its lot on the middle of its plinth.
fn raised(tower: &Tower) -> Generator {
    let [w, d] = tower.lot;
    let [storeys, frontage, depth] = tower.fit;
    let [ground, floor] = tower.storey_m;
    let given = [
        format!("const Storeys = {storeys}"),
        format!("const Frontage = {frontage}"),
        format!("const Depth = {depth}"),
        format!("const GroundH = {ground}"),
        format!("const FloorH = {floor}"),
    ];
    let all: Vec<String> = statements(tower.rules)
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
        round_meshes: drawn(&ROUND),
        solid_meshes: drawn(&SOLID),
        grammar_source,
    };
    let mut building = Generator::from_kind(kind);
    building.transform.translation = Fp3([-w / 2.0, tower.plinth[1], -d / 2.0]);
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
