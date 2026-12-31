//! Kapok (Ceiba pentandra) (#2158), 16 m tall and 15 m wide: the tree that stands
//! above a jungle's roof, and the lianas that use it.
//!
//! **Wood.** Five plank roots run out from the foot. The bole is bare for eight
//! metres, then come six limbs, a length of trunk, and six more: two flat tiers
//! with sky between them.
//!
//! **Lianas.** Seven hang from the lower tier and one from the upper, each `V` a
//! strand that sways as it falls, two lengths a step, with a pair of leaves at
//! every other joint. They end above the ground, high enough to walk under.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignBroadleafConfig, SovereignLeafConfig, SovereignMaterialSettings,
    SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Kapok;

impl CatalogueEntry for Kapok {
    fn slug(&self) -> &'static str {
        "lsys_kapok"
    }
    fn name(&self) -> &'static str {
        "Kapok"
    }
    fn description(&self) -> &'static str {
        "The giant of the jungle: plank roots, a bare pale bole and a flat head in two tiers, with lianas hanging from it."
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
    // 0 - the bark: pale and smooth.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(0.7),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.36, 0.33, 0.27]),
                color_dark: Fp3([0.19, 0.17, 0.13]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of dark leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.016, 0.075, 0.012]),
                    color_edge: Fp3([0.04, 0.13, 0.02]),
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
                leaf_pairs: 6,
                leaf_angle: Fp64(1.7),
                leaf_scale: Fp64(0.36),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 2 - a liana's leaf.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.8),
            texture: SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
                color_base: Fp3([0.03, 0.12, 0.015]),
                color_edge: Fp3([0.09, 0.21, 0.035]),
                lobe_count: Fp64(1.0),
                lobe_depth: Fp64(0.0),
                fan_angle: Fp64(70.0),
                base_notch: Fp64(0.3),
                vein_width: Fp64(0.05),
                ..Default::default()
            }),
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
        elasticity: Fp(0.015),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 7,
    }
}

/// The roots, the bole, the two tiers of limbs `B` with the lianas `V` between
/// them.
const SOURCE_CODE: &str = "\
    omega: ;(0.6)[[f(2.3)/(0)&(158)!(0.42) F(1.0)&(-9)!(0.36) F(0.9)&(-17)!(0.28) F(0.7)&(-24)!(0.18) F(0.7)][f(2.3)/(74)&(158)!(0.42) F(1.0)&(-9)!(0.36) F(0.9)&(-17)!(0.28) F(0.7)&(-24)!(0.18) F(0.7)][f(2.3)/(140)&(158)!(0.42) F(1.0)&(-9)!(0.36) F(0.9)&(-17)!(0.28) F(0.7)&(-24)!(0.18) F(0.7)][f(2.3)/(213)&(158)!(0.42) F(1.0)&(-9)!(0.36) F(0.9)&(-17)!(0.28) F(0.7)&(-24)!(0.18) F(0.7)][f(2.3)/(286)&(158)!(0.42) F(1.0)&(-9)!(0.36) F(0.9)&(-17)!(0.28) F(0.7)&(-24)!(0.18) F(0.7)]]!(1.15) F(0.4)!(0.92) F(2.2)!(0.84) F(3.0)!(0.76) F(3.2)[[/(0)&(72) B(3.1,0,0.26)][/(65)&(66) B(2.7,0,0.23)][/(125)&(70) B(3.3,0,0.28)][/(190)&(68) B(2.8,0,0.24)][/(245)&(74) B(2.9,0,0.25)][/(305)&(66) B(2.7,0,0.23)][!(0.07)/(0)&(90)f(2.1)&(90)f(-0.3) V(0,1)][!(0.07)/(3)&(90)f(3.6)&(90)f(-0.3) V(0,0.7)][!(0.07)/(125)&(90)f(1.6)&(90)f(-0.3) V(0,0.9)][!(0.07)/(128)&(90)f(3.2)&(90)f(-0.3) V(0,0.72)][!(0.07)/(188)&(90)f(2.4)&(90)f(-0.3) V(0,1)][!(0.07)/(245)&(90)f(1.9)&(90)f(-0.3) V(0,0.9)][!(0.07)/(303)&(90)f(2.6)&(90)f(-0.3) V(0,0.8)]]!(0.66) F(1.9)[!(0.07)/(60)&(90)f(0.45)&(90)f(-0.3) V(0,1.15)][/(60)&(20) B(2.4,0,0.20)][/(0)&(55) B(3.0,0,0.26)][/(75)&(58) B(2.8,0,0.24)][/(150)&(54) B(3.1,0,0.26)][/(220)&(57) B(2.9,0,0.25)][/(290)&(56) B(3.0,0,0.26)]\n\
    b1: 0.55 : B(l,n,w) : n < 3 -> $!(w) F(l*0.5) K(n)^(5) F(l*0.45)[+(36)^(4) B(l*0.74,n+1,w*0.6)][-(38)&(4) B(l*0.74,n+1,w*0.6)]\n\
    b2: 0.45 : B(l,n,w) : n < 3 -> $!(w) F(l*0.5) K(n)^(6) F(l*0.4)[+(44)^(8) B(l*0.72,n+1,w*0.6)][-(32) B(l*0.76,n+1,w*0.6)] B(l*0.6,n+1,w*0.6)\n\
    v1: 0.5 : V(n,q) : n < 6 -> !(0.06)&(5) F(0.75*q) R(n)/(70)&(-7) F(0.7*q) R(n+3) V(n+1,q)\n\
    v2: 0.5 : V(n,q) : n < 6 -> !(0.06)+(6) F(0.7*q) R(n+1)/(40)-(8) F(0.75*q) V(n+1,q)";

/// The leaves at a tip and at a mark `K`; the end of a liana and its leaves `R`.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [[!(0.014) F(l*0.3),(1)[&(16)~(0,1.60,1.10,1)]/(40)/(90)[&(64)~(0,1.60,1.10,1)]/(90)[&(64)~(0,1.60,1.10,1)]/(90)[&(64)~(0,1.60,1.10,1)]/(90)[&(64)~(0,1.60,1.10,1)]/(40)/(180)[&(96)~(0,1.60,1.10,1)]/(180)[&(96)~(0,1.60,1.10,1)]]]\n\
    K(n) : n >= 1 -> [[,(1)/(40)/(120)[&(66)~(0,1.45,1.05,1)]/(120)[&(66)~(0,1.45,1.05,1)]/(120)[&(66)~(0,1.45,1.05,1)]]]\n\
    K(n) : n < 1 -> \n\
    V(n,q) : * -> [&(30) F(0.3)^(50) F(0.25)]\n\
    R(n) : * -> [[,(2)[/(n*100)&(60)f(0.42)+(180)~(0,0.58,0.42,1)][/(n*100+170)&(75)f(0.38)+(180)~(0,0.52,0.38,1)]]]";
