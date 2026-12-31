//! Glass reed (#2158), an invented growth, 4.1 m tall, for alien ground that was
//! built: nothing in it bends.
//!
//! **Growth.** Seven stems, each a Fibonacci number of joints high and set round
//! the first at the golden angle. A joint is a length of stem, a lit ring and one
//! square plate `L`, turned by the golden angle from the one below, the lower ones
//! longer.

use std::collections::HashMap;

use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};
use crate::{CatalogueEntry, StructureRole};

pub struct GlassReed;

impl CatalogueEntry for GlassReed {
    fn slug(&self) -> &'static str {
        "lsys_glass_reed"
    }
    fn name(&self) -> &'static str {
        "Glass Reed"
    }
    fn description(&self) -> &'static str {
        "Plumb black stems with square plates at even heights and a cold lit joint under each: a plant drawn with a ruler."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Plant
    }
    fn build(&self, _local_did: &str) -> Generator {
        Generator::from_kind(build_kind())
    }
}

fn build_kind() -> GeneratorKind {
    let mut materials = HashMap::new();
    // 0 - the stems: black glass.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([0.018, 0.02, 0.03]),
            roughness: Fp(0.18),
            ..Default::default()
        },
    );
    // 1 - the plates.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([0.05, 0.06, 0.09]),
            roughness: Fp(0.12),
            ..Default::default()
        },
    );
    // 2 - the lit joints.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([0.25, 0.75, 1.0]),
            roughness: Fp(0.5),
            emission_color: Fp3([0.25, 0.75, 1.0]),
            emission_strength: Fp(3.0),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 9,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(1, PropMeshType::Cube)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// Seven stems; each is as it is written or one joint shorter and turned (`x1`,
/// `x2`).
const SOURCE_CODE: &str = "\
    omega: [X(8,1)][&(90)f(0.34)^(90) X(5,0.85)][/(137.5)&(90)f(0.42)^(90) X(5,0.8)][/(275)&(90)f(0.38)^(90) X(3,0.9)][/(52)&(90)f(0.72)^(90) X(3,0.7)][/(190)&(90)f(0.76)^(90) X(3,0.72)][/(327)&(90)f(0.70)^(90) X(2,0.8)]\n\
    x1: 0.5 : X(n,s) -> G(n,s)\n\
    x2: 0.5 : X(n,s) -> /(43) G(n-1,s*1.1)\n\
    g1: G(n,s) : n > 0 -> !(0.10*s),(0) F(0.42*s),(2)!(0.115*s)f(0) F(0.035*s),(0)!(0.10*s)f(0)/(137.5) L(n,s) G(n-1,s)";

/// The point of a stem, and a plate by how many joints stand above it.
const FINALIZATION_CODE: &str = "\
    G(n,s) : * -> [!(0.10*s)f(0) F(0.2*s)!(0.004) F(0.3*s)]\n\
    L(n,s) : * -> [&(82)f(0.05*s),(1)f((0.16+0.022*n)*s)~(1,(0.55+0.06*n)*s,(1.07+0.147*n)*s,0.07*s)]";
