//! Siphon lily (#2158), an invented flower, 3 m tall, for alien ground that is
//! alive.
//!
//! **Growth.** Five stalks leave one foot; `S` waits its turn, `R` is the stalk: it
//! sways out and back as it rises and swells under its flower.
//!
//! **Flower.** Two wheels of seven blades, the inner one steeper, round a throat
//! that is lit from inside, with three threads that end in lights.

use std::collections::HashMap;

use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};
use crate::{CatalogueEntry, StructureRole};

pub struct SiphonLily;

impl CatalogueEntry for SiphonLily {
    fn slug(&self) -> &'static str {
        "lsys_siphon_lily"
    }
    fn name(&self) -> &'static str {
        "Siphon Lily"
    }
    fn description(&self) -> &'static str {
        "Pale swaying stalks that open into wheels of crimson blades round a glowing throat."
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
    // 0 - the stalks, coloured by the rules.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.5),
            ..Default::default()
        },
    );
    // 1 - the petals, as blades.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([0.52, 0.055, 0.26]),
            roughness: Fp(0.45),
            ..Default::default()
        },
    );
    // 2 - the light of the throat and the threads.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([0.35, 1.0, 0.7]),
            roughness: Fp(0.5),
            emission_color: Fp3([0.35, 1.0, 0.7]),
            emission_strength: Fp(2.4),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 5,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(1, PropMeshType::Blade), (2, PropMeshType::Sphere)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    }
}

/// Five stalks of different size and age, each with its own bend `b`.
const SOURCE_CODE: &str = "\
    omega: '(0.42,0.20,0.34)[S(0,1,7)][/(95)&(12) S(1,0.78,8)][/(190)&(17) S(2,0.6,9)][/(265)&(10) S(1,0.88,7)][/(330)&(24) S(3,0.42,10)]\n\
    s1: S(t,s,b) : t > 0 -> S(t-1,s,b)\n\
    s2: 0.5 : S(t,s,b) : t <= 0 -> R(s,b)\n\
    s3: 0.5 : S(t,s,b) : t <= 0 -> /(140) R(s*0.94,b)\n\
    r1: R(s,b) -> !(0.17*s)f(0) F(0.12*s)!(0.10*s) F(0.45*s)&(b)!(0.085*s) F(0.5*s)&(b)'(0.62,0.34,0.46)!(0.075*s) F(0.5*s)^(b)!(0.075*s) F(0.45*s)^(b)'(0.80,0.52,0.60)!(0.09*s) F(0.3*s)!(0.15*s) F(0.14*s) H(s) I(s)";

/// The two wheels of petals `H` and what stands inside them, `I`.
const FINALIZATION_CODE: &str = "\
    H(s) : * -> [[,(1)[/(0)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(51)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(103)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(154)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(206)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(257)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(309)&(46)~(1,0.34*s,1.05*s,0.95*s)][/(26)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(77)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(129)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(180)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(232)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(283)&(20)~(1,0.24*s,0.72*s,0.5*s)][/(335)&(20)~(1,0.24*s,0.72*s,0.5*s)]]]\n\
    I(s) : * -> [[,(2)f(0.08*s)~(2,0.60*s,0.85*s,0.60*s),(0)'(0.9,0.75,0.45)[/(0)&(18)!(0.012*s) F(0.34*s)&(14) F(0.22*s),(2)!(0.05*s)f(0) F(0.05*s)][/(120)&(22)!(0.012*s) F(0.34*s)&(14) F(0.22*s),(2)!(0.05*s)f(0) F(0.05*s)][/(240)&(16)!(0.012*s) F(0.34*s)&(14) F(0.22*s),(2)!(0.05*s)f(0) F(0.05*s)]]]\n\
    S(t,s,b) : * -> \n\
    R(s,b) : * ->";
