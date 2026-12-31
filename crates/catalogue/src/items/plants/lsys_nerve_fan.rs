//! Nerve fan (#2158), an invented growth, 3.4 m tall, for alien ground that is
//! alive: a sea fan that left the sea, or a nerve that left its body.
//!
//! **Growth.** A branch forks in one plane only (`+` and `-`, never a roll), six
//! times, and thins by the same share each time. Two smaller fans stand at an angle
//! to the first. The colour climbs from near black to violet with the forks.
//!
//! **Lights** sit on the last twigs, two short beads to each.

use std::collections::HashMap;

use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};
use crate::{CatalogueEntry, StructureRole};

pub struct NerveFan;

impl CatalogueEntry for NerveFan {
    fn slug(&self) -> &'static str {
        "lsys_nerve_fan"
    }
    fn name(&self) -> &'static str {
        "Nerve Fan"
    }
    fn description(&self) -> &'static str {
        "A sea fan on dry land: violet branches spread in one plane, their last twigs alight."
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
    // 0 - the branches, coloured by the rules.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.6),
            ..Default::default()
        },
    );
    // 2 - the lights at the tips.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([0.75, 1.0, 0.25]),
            roughness: Fp(0.5),
            emission_color: Fp3([0.75, 1.0, 0.25]),
            emission_strength: Fp(2.0),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 6,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// Three fans; a branch forks to the left or the right first (`b1`, `b2`) or in
/// three (`b3`).
const SOURCE_CODE: &str = "\
    omega: '(0.10,0.04,0.16)[&(3)!(0.26)f(0) F(0.22) B(0.62,0,0.15)][/(64)&(16)!(0.16)f(0) F(0.12) B(0.44,2,0.10)][/(130)&(20)!(0.14)f(0) F(0.1) B(0.38,2,0.09)]\n\
    b1: 0.4 : B(l,n,w) : n < 6 -> '(0.20-0.012*n,0.07+0.01*n,0.30+0.05*n)!(w) F(l*0.5)+(5) F(l*0.5)[+(24) B(l*0.84,n+1,w*0.72)][-(26) B(l*0.8,n+1,w*0.7)]\n\
    b2: 0.35 : B(l,n,w) : n < 6 -> '(0.20-0.012*n,0.07+0.01*n,0.30+0.05*n)!(w) F(l*0.5)-(6) F(l*0.5)[+(30) B(l*0.76,n+1,w*0.68)][-(18) B(l*0.88,n+1,w*0.74)]\n\
    b3: 0.25 : B(l,n,w) : n < 6 -> '(0.20-0.012*n,0.07+0.01*n,0.30+0.05*n)!(w) F(l*0.9)[+(34) B(l*0.76,n+1,w*0.66)] B(l*0.84,n+1,w*0.72)[-(34) B(l*0.76,n+1,w*0.66)]";

/// The last twig and its light.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [!(w) F(l*0.4),(2)!(w*1.5)f(0) F(0.05)!(w*0.6) F(0.03)]";
