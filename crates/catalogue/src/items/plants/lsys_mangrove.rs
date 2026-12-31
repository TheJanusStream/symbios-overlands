//! Mangrove - the red mangrove (Rhizophora mangle) (#2154), 5.7 m tall.
//!
//! **Stilts.** Fourteen roots leave the trunk between 0.6 and 1.9 m up, arch out
//! and come down steeply into the mud; two in five fork on the way. The trunk
//! itself ends above the ground: a grown tree stands on its roots alone. Each is
//! as long as its own height asks for, and ends just under the ground.
//!
//! **Crown.** Boughs that fork five times, broad and low. The leaves are thick
//! and stand in rosettes at the ends of the shoots.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Mangrove;

impl CatalogueEntry for Mangrove {
    fn slug(&self) -> &'static str {
        "lsys_mangrove"
    }
    fn name(&self) -> &'static str {
        "Mangrove"
    }
    fn description(&self) -> &'static str {
        "Red mangrove - a low, glossy crown held over the shallows by a cage of arching roots."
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
    // 0 - the wood and the roots: a grey-brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(1.3),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.17, 0.13, 0.095]),
                color_dark: Fp3([0.07, 0.052, 0.036]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a rosette's twig: thick, shining, blunt leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.03, 0.1, 0.014]),
                    color_edge: Fp3([0.1, 0.19, 0.03]),
                    serration_strength: Fp64(0.0),
                    vein_angle: Fp64(2.0),
                    micro_detail: Fp64(0.2),
                    normal_strength: Fp(0.3),
                    lobe_depth: Fp64(0.0),
                    lobe_sharpness: Fp64(0.7),
                    petiole_length: Fp64(0.04),
                    petiole_width: Fp64(0.02),
                    midrib_width: Fp64(0.05),
                    vein_count: Fp64(9.0),
                    venule_strength: Fp64(0.1),
                    ..Default::default()
                },
                stem_color: Fp3([0.07, 0.06, 0.03]),
                stem_half_width: Fp64(0.008),
                leaf_pairs: 5,
                leaf_angle: Fp64(2.2),
                leaf_scale: Fp64(0.42),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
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
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 5,
    }
}

/// The stilts `R` (their height and their reach), the trunk, then the boughs
/// `B`.
const SOURCE_CODE: &str = "\
    omega: [f(0.95)/(0)&(54) R(0.95,0.95)] [f(1.2)/(48)&(68) R(1.2,1.1)] [f(0.7)/(100)&(64) R(0.7,0.75)] [f(1.35)/(148)&(55) R(1.35,1.2)] [f(0.85)/(196)&(69) R(0.85,0.9)] [f(1.25)/(244)&(60) R(1.25,1.05)] [f(0.6)/(290)&(60) R(0.6,0.7)] [f(1.45)/(330)&(64) R(1.45,1.3)] [f(1.75)/(25)&(68) R(1.75,1.5)] [f(1.6)/(120)&(66) R(1.6,1.35)] [f(1.85)/(175)&(60) R(1.85,1.6)] [f(1.9)/(265)&(69) R(1.9,1.5)] [f(1.05)/(310)&(62) R(1.05,0.85)] [f(1.5)/(75)&(73) R(1.5,1.2)] f(0.55)!(0.16) F(0.5)!(0.2) F(0.9)&(4)!(0.18) F(0.6)[/(30)&(44) B(0.7,0,0.11)][/(150)&(48) B(0.68,0,0.11)][/(265)&(42) B(0.72,0,0.11)]/(80)&(5) F(0.5)[/(20)&(46) B(0.68,1,0.09)][/(200)&(50) B(0.66,1,0.09)] F(0.4) B(0.56,1,0.1)\n\
    r1: 0.6 : R(h,q) : * -> !(0.08) F(0.3*q)&(20) F(0.28*q)&(26)!(0.066) F(0.28*q)&(28) F(0.26*q)&(24)!(0.054) F(h*0.5)&(8) F(h*0.4)\n\
    r2: 0.4 : R(h,q) : * -> !(0.08) F(0.3*q)&(20) F(0.28*q)[/(65)&(34)!(0.05) F(0.26*q)/(-40)&(30) F(0.26*q)&(24) F(h*0.5)&(8) F(h*0.42)]&(26)!(0.066) F(0.28*q)&(28) F(0.26*q)&(24)!(0.054) F(h*0.5)&(8) F(h*0.4)\n\
    b1: 0.5 : B(l,n,w) : n < 5 -> $!(w) F(l*0.55) K(n)&(6) F(l*0.5)[+(34)^(6) B(l*0.84,n+1,w*0.7)][-(34)&(8) B(l*0.82,n+1,w*0.7)]\n\
    b2: 0.5 : B(l,n,w) : n < 5 -> /(70)$!(w) F(l*0.5) K(n)^(4) F(l*0.55)[^(30) B(l*0.84,n+1,w*0.7)][&(34) B(l*0.82,n+1,w*0.7)]";

/// Five twigs round every shoot's end, two at every mark along it.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [,(1)[&(16)~(0,0.62,0.54,1)]/(120)[&(48)~(0,0.62,0.52,1)]/(120)[&(48)~(0,0.62,0.52,1)]/(60)[&(76)~(0,0.6,0.5,1)]/(180)[&(80)~(0,0.6,0.5,1)]]\n\
    K(n) : n >= 1 -> [,(1)[&(50)~(0,0.6,0.5,1)]/(180)[&(60)~(0,0.6,0.5,1)]]\n\
    K(n) : n < 1 ->";
