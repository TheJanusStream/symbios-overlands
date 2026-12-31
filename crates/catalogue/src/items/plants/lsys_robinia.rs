//! False acacia (Robinia pseudoacacia) (#2155), 9.9 m tall: the light, feathered
//! crown of Berlin's dry streets, which its honey locusts and pagoda trees wear
//! too. They drew as the acacia, whose flat top is the savanna's.
//!
//! **Outline.** The [maple](super::lsys_maple)'s way, a taller ellipsoid (7.6 by
//! 4 m) and boughs that fork in unequal pairs, so the crown is open and uneven.
//!
//! **Leaves.** Pinnate: a Needle card of eight pairs of broad, rounded leaflets.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Robinia;

impl CatalogueEntry for Robinia {
    fn slug(&self) -> &'static str {
        "lsys_robinia"
    }
    fn name(&self) -> &'static str {
        "False Acacia"
    }
    fn description(&self) -> &'static str {
        "A false acacia - an open, airy crown of feathered leaves on a deeply furrowed trunk."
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
    // 0 - the trunk: a grey-brown bark in deep, long furrows.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(0.7),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.17, 0.145, 0.11]),
                color_dark: Fp3([0.04, 0.032, 0.024]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a pinnate leaf.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 8,
                color_base: Fp3([0.035, 0.13, 0.02]),
                color_tip: Fp3([0.08, 0.21, 0.04]),
                color_shoot: Fp3([0.09, 0.1, 0.035]),
                needle_angle: Fp64(66.0),
                needle_length: Fp64(0.3),
                needle_width: Fp64(0.03),
                length_taper: Fp64(0.25),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.006),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 3,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.03),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The bole and its limbs, then the unequal fork, in the bough's plane (`b1`)
/// or across it (`b2`).
const SOURCE_CODE: &str = "\
    omega: ;(0.5)!(0.5) F(0.25)!(0.33) F(0.7)!(0.28) F(1.3)&(4) F(0.9)[/(0)&(8) B(2.47,0,0.14)][/(40)&(24) B(2.12,0,0.14)][/(160)&(30) B(1.97,0,0.14)][/(280)&(27) B(2.04,0,0.14)][/(100)&(48) B(1.62,0,0.11)][/(220)&(52) B(1.56,0,0.11)][/(340)&(50) B(1.59,0,0.11)]\n\
    b1: 0.5 : B(l,n,w) : n < 3 -> $!(w) F(l*0.55) K(n)&(4) F(l*0.55)[+(34)^(10) B(l*0.8,n+1,w*0.6)][-(38)&(4) B(l*0.76,n+1,w*0.6)]\n\
    b2: 0.5 : B(l,n,w) : n < 3 -> /(75)$!(w) F(l*0.5) K(n)&(3) F(l*0.5)[+(40)&(6) B(l*0.8,n+1,w*0.6)][-(32)^(12) B(l*0.82,n+1,w*0.6)]/(80)^(8) B(l*0.7,n+1,w*0.6)";

/// Eight leaves round every tip and three round the fork before it.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [!(0.012) F(l*0.4) [,(1)[&(16)~(0,1.00,1.00,1)]/(40)/(90)[&(56)~(0,1.00,1.00,1)]/(90)[&(56)~(0,1.00,1.00,1)]/(90)[&(56)~(0,1.00,1.00,1)]/(90)[&(56)~(0,1.00,1.00,1)]/(40)/(120)[&(100)~(0,1.00,1.00,1)]/(120)[&(100)~(0,1.00,1.00,1)]/(120)[&(100)~(0,1.00,1.00,1)]]]\n\
    K(n) : n >= 1 -> [[,(1)/(40)/(120)[&(66)~(0,1.00,0.98,1)]/(120)[&(66)~(0,1.00,0.98,1)]/(120)[&(66)~(0,1.00,0.98,1)]]]\n\
    K(n) : n < 1 -> ";
