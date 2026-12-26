//! An airlock cabin (#2099): a cabin of ribs and glass with a round door at each
//! end, both rolled aside, so that one walks straight through.
//!
//! It is the starting piece for a made way from one region to another, of no
//! theme, for everybody: a lock, a lift, a small station, or a place for a
//! portal. (The [space outpost](super::space_outpost) has a small lock of its
//! own, a prop with its door shut.) Two that stand in two regions look alike from inside, which is
//! what makes a step from one into the other pass for a walk down one room.
//!
//! A grammar (`airlock_cabin.cga`) draws it, for the merging: a ring is sixteen
//! boxes and there are nineteen of them, and drawn by a grammar they are one
//! mesh for each coat. Its panes are walls as well as glass. A collider is a
//! convex hull, which would stop up a hollow part, but every flat of a ring
//! is a box of its own.
//!
//! The doors do not move. A motion runs by the clock and a rule only hides
//! and shows, so a door that opens for whoever comes is made in a region,
//! with an area before it and a leaf that a rule hides.

use std::collections::HashMap;

use bevy_symbios_texture::metal::MetalStyle;

use super::street::statements;
use super::util::{assemble, finish, glow, slab, textured, window_card};
use crate::catalogue::{CatalogueEntry, Footprint};
use crate::making::light::{Lamp, lit};
use crate::pds::{
    Fp, Fp3, Generator, GeneratorKind, SovereignMaterialSettings, SovereignMetalConfig,
    SovereignTextureConfig,
};

/// The axis over the ground, and from it to the panes (m); how far from the
/// middle an end stands: `Axis`, `Inner` and `End` of the grammar.
const AXIS: f32 = 1.85;
const INNER: f32 = 2.6;
const END: f32 = 3.75;

const LIGHT: [f32; 3] = [0.93, 0.97, 1.0];

pub struct AirlockCabin;

impl CatalogueEntry for AirlockCabin {
    fn slug(&self) -> &'static str {
        "airlock_cabin"
    }
    fn name(&self) -> &'static str {
        "Airlock Cabin"
    }
    fn description(&self) -> &'static str {
        "A glass cabin with a big round door at each end, both rolled open. Walk straight \
         through: a lock, a lift, a small station, or a place for a portal."
    }
    fn footprint(&self) -> Footprint {
        Footprint {
            clearance: 8.6,
            min_spawn_dist: 20.0,
        }
    }
    fn build(&self, _local_did: &str) -> Generator {
        // The strip under the roof is the root: level, unscaled, and in the
        // middle of the plan.
        let mut parts = vec![lit(
            slab([0.22, 0.07, 5.8], [0.0, AXIS + INNER - 0.065, 0.0], lamp()),
            Lamp::Bulb { over: AXIS + INNER },
        )];
        parts.push(Generator::from_kind(build_kind()));
        for e in [-1.0, 1.0] {
            let at = [0.0, AXIS + INNER + 0.47, e * (END + 0.6)];
            parts.push(lit(
                slab([0.9, 0.1, 0.26], at, lamp()),
                Lamp::Street { over: at[1] },
            ));
        }
        assemble(parts)
    }
}

fn lamp() -> SovereignMaterialSettings {
    glow(LIGHT, 1.6)
}

/// The palette, keyed by the `Mat("...")` names the grammar emits.
fn materials() -> HashMap<String, SovereignMaterialSettings> {
    let glass = SovereignMaterialSettings {
        roughness: Fp(0.12),
        metallic: Fp(0.0),
        ..window_card([1.0; 3], 1, 1, 0.1, 0.0)
    };
    let plate = textured(
        0.8,
        0.2,
        0.5,
        SovereignTextureConfig::Metal(SovereignMetalConfig {
            style: MetalStyle::DiamondPlate,
            color_metal: Fp3([0.133, 0.214, 0.342]),
            ..Default::default()
        }),
    );
    [
        ("Panel", finish([0.78, 0.78, 0.73], 0.7, 0.0)),
        ("Dark", finish([0.07, 0.08, 0.1], 0.8, 0.0)),
        ("Accent", finish([0.8, 0.3, 0.08], 0.55, 0.0)),
        ("Frame", finish([0.27, 0.33, 0.4], 0.5, 0.0)),
        ("Lit", lamp()),
        ("Go", glow([0.25, 1.0, 0.45], 1.6)),
        ("Glass", glass),
        ("Plate", plate),
    ]
    .map(|(slot, material)| (slot.to_string(), material))
    .into()
}

fn build_kind() -> GeneratorKind {
    GeneratorKind::Shape {
        grammar_source: statements(include_str!("airlock_cabin.cga")).join("\n"),
        root_rule: "Lot".to_string(),
        // The rules measure from the middle, not from a lot.
        footprint: Fp3([0.001, 0.0, 0.001]),
        seed: 1,
        materials: materials(),
        round_meshes: vec!["Round".to_string()],
        solid_meshes: ["Pane", "Round", "Wall"].map(str::to_string).to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
    use crate::catalogue::items::shape_grammar_test::assert_grammar_parses_and_derives;
    use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
    use symbios_shape::grammar::parse_statement;
    use symbios_shape::{Interpreter, Quat as SQuat, Scope, ShapeModel, Vec3 as SVec3};

    const SET: RedrawnSet = RedrawnSet {
        pieces: &[&AirlockCabin],
        reaching: &[],
        floating: &[],
    };
    redrawn_set_tests!(SET);

    fn derived() -> ShapeModel {
        let mut interp = Interpreter::new();
        for line in statements(include_str!("airlock_cabin.cga")) {
            interp
                .add_statement(parse_statement(&line).expect("statement parses"))
                .expect("statement accepted");
        }
        interp
            .derive(
                Scope::new(SVec3::ZERO, SQuat::IDENTITY, SVec3::new(0.001, 0.0, 0.001)),
                "Lot",
            )
            .expect("the airlock derives")
    }

    /// Whether something solid holds `at`.
    fn in_a_solid(model: &ShapeModel, at: SVec3) -> bool {
        model
            .terminals
            .iter()
            .filter(|t| ["Wall", "Pane", "Round"].contains(&t.mesh_id.as_str()))
            .any(|t| {
                let on = t.scope.rotation.inverse() * (at - t.scope.position);
                (0..3).all(|axis| (0.0..=t.scope.size[axis]).contains(&on[axis]))
            })
    }

    #[test]
    fn grammar_parses_and_derives() {
        assert_grammar_parses_and_derives(build_kind(), "airlock_cabin");
    }

    /// The way through is clear from door to door, for a crowd two abreast
    /// and for a body 3.4 m wide on hovering skirts; the floor bears, and
    /// neither side nor the roof lets anybody out.
    #[test]
    fn a_visitor_walks_through_and_nowhere_else() {
        let model = derived();
        for step in -60..=60 {
            let z = f64::from(step) * 0.1 + 0.03;
            for (x, y) in [
                (0.0, 0.15),
                (0.0, 3.6),
                (-1.6, 0.8),
                (1.6, 0.8),
                (-1.7, 1.9),
                (1.7, 1.9),
            ] {
                assert!(
                    !in_a_solid(&model, SVec3::new(x, y, z)),
                    "something solid stands at ({x}, {y}, {z})"
                );
            }
            if z.abs() > 4.0 {
                continue;
            }
            assert!(
                in_a_solid(&model, SVec3::new(0.0, -0.1, z)),
                "no floor at {z}"
            );
            for turn in 0..=18 {
                let turn = f64::from(turn * 10).to_radians();
                // From within the seat's edge outward: a wall somewhere.
                assert!(
                    (0..60).any(|out| {
                        let r = 2.0 + f64::from(out) * 0.02;
                        let at = SVec3::new(r * turn.cos(), 1.85 + r * turn.sin(), z);
                        in_a_solid(&model, at)
                    }),
                    "a gap at z {z}, {turn} round"
                );
            }
        }
    }

    /// It is made to be added to a region that already holds much: a tenth
    /// of the record a piece may take.
    #[test]
    fn it_is_a_light_piece() {
        let bytes = serialized_record_bytes(&AirlockCabin.build("")).expect("serialises");
        println!("{bytes} B");
        assert!(bytes < SOFT_RECORD_BUDGET_BYTES / 10, "{bytes} B");
    }
}
