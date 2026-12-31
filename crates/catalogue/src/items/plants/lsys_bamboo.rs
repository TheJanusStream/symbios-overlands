//! Bamboo - a clump of some fourteen green canes (#2154), 6.6 m tall.
//!
//! **Canes.** They come up round the middle of the clump at the golden angle, the
//! outer ones leaning. A cane `C` is straight for its first two thirds and arches
//! over at the top, always the way it leans; a joint is a short, wider piece of
//! tube after every length.
//!
//! **Leaves.** Three thin twigs at each upper joint, turned by the golden angle
//! from joint to joint, each with a few long narrow leaves that hang.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Bamboo;

impl CatalogueEntry for Bamboo {
    fn slug(&self) -> &'static str {
        "lsys_bamboo"
    }
    fn name(&self) -> &'static str {
        "Bamboo"
    }
    fn description(&self) -> &'static str {
        "A clump of jointed green canes, straight below and arching over under their leaves."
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
    // 0 - the canes: a green, faintly streaked.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(0.7),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.17, 0.27, 0.06]),
                color_dark: Fp3([0.1, 0.17, 0.035]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a few long, narrow leaves on a hair-thin twig.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 4,
                color_base: Fp3([0.03, 0.12, 0.015]),
                color_tip: Fp3([0.07, 0.2, 0.03]),
                color_shoot: Fp3([0.05, 0.06, 0.02]),
                needle_angle: Fp64(30.0),
                needle_length: Fp64(0.56),
                needle_width: Fp64(0.03),
                length_taper: Fp64(0.2),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.005),
                ..Default::default()
            }),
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
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 5,
    }
}

/// The clump `G`, then a cane `C` of vigour `q`: bare (`c1`), leafy (`c2`),
/// arching (`c3`).
const SOURCE_CODE: &str = "\
    omega: G(0)\n\
    g1: 0.5 : G(n) : n < 5 -> /(137.5)[&(90)f(0.12+n*0.1)^(90)&(1+n*0.8) C(0,1)]/(137.5)[&(90)f(0.18+n*0.1)^(90)&(1.5+n*0.8) C(0,0.84)]/(137.5)[&(90)f(0.24+n*0.1)^(90)&(1.5+n*0.9) C(0,0.93)] G(n+1)\n\
    g2: 0.5 : G(n) : n < 5 -> /(137.5)[&(90)f(0.14+n*0.11)^(90)&(1+n*0.8) C(0,0.9)]/(137.5)[&(90)f(0.2+n*0.1)^(90)&(1.5+n*0.9) C(0,1.06)] G(n+1)\n\
    c1: C(k,q) : k < 3 -> !(0.036*q) F(0.44*q)!(0.043*q) F(0.03)!(0.036*q) F(0.44*q)!(0.043*q) F(0.03)!(0.036*q) F(0.44*q)!(0.043*q) F(0.03) C(3,q)\n\
    c2: C(k,q) : k >= 3 & k < 6 -> &(1)!(0.033*q) F(0.55*q)!(0.039*q) F(0.03)[/(137.5*k) K(1)]&(1)!(0.028*q) F(0.55*q)[/(137.5*k+100) K(1)] C(k+1,q)\n\
    c3: C(k,q) : k >= 6 -> &(7)!(0.02*q) F(0.4*q)[/(137.5*k) K(0.9)]&(15)!(0.013*q) F(0.36*q)[/(137.5*k+110) K(0.85)]&(22)!(0.008) F(0.3)[/(40) K(0.8)]&(24)!(0.005) F(0.24) Z";

/// `K` is a joint's twigs, `Z` the leaves at the tip of a cane.
const FINALIZATION_CODE: &str = "\
    K(s) : * -> [!(0.006)[&(46) F(0.24),(1)$^(34)~(0,1*s,0.66*s,1)[+(50)^(16)~(0,0.9*s,0.56*s,1)][-(42)^(24)~(0,0.9*s,0.52*s,1)]][/(150)&(54) F(0.28),(1)$^(44)~(0,1*s,0.68*s,1)[-(50)^(12)~(0,0.9*s,0.56*s,1)]][/(260)&(40) F(0.2),(1)$^(56)~(0,1*s,0.62*s,1)]]\n\
    Z -> [,(1)$[+(24)^(20)~(0,0.9,0.62,1)][-(24)^(36)~(0,0.9,0.62,1)]]\n\
    C(k,q) : * -> [,(1)~(0,0.6)]";
