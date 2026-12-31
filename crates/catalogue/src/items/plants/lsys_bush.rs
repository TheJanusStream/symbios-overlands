//! Bush - a rounded leafy shrub of the hedge and the woodland's edge (#2154),
//! 1.9 m tall and 2.5 m wide.
//!
//! **Outline.** Fourteen stems leave one stool at every lean from upright to
//! 64 degrees, and each is as long as an ellipsoid of 1.5 by 1.2 m is far in
//! its direction. So the shoots end on a dome whatever the seed does further
//! out. The low ones turn up as they grow (tropism points up).
//!
//! **Growth.** A stem forks four times, one iteration a fork, so the iteration
//! count is the bush's age. Leaves are whole twigs of six pairs on a card, not
//! one leaf blown up to the size of a twig: that is what made the shrub before
//! it a heap of blades.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Bush;

impl CatalogueEntry for Bush {
    fn slug(&self) -> &'static str {
        "lsys_bush"
    }
    fn name(&self) -> &'static str {
        "Bush"
    }
    fn description(&self) -> &'static str {
        "Rounded leafy shrub - multi-stemmed woody understory filler."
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
    // 0 - the stems: a grey-brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(2.0),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.16, 0.12, 0.075]),
                color_dark: Fp3([0.05, 0.037, 0.02]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of small, pointed, mid-green leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.018, 0.085, 0.012]),
                    color_edge: Fp3([0.05, 0.15, 0.022]),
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
                leaf_angle: Fp64(1.95),
                leaf_scale: Fp64(0.32),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 4,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.14),
        tropism: Some(Fp3([0.0, 1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The stool's stems, then the fork (`s1`, `s2`) and the stem that only bends
/// (`s3`). `n` counts the forks, `K` marks where leaves stand along the wood.
const SOURCE_CODE: &str = "\
    omega: [/(0)&(4) S(0.447,0.03,0)] [/(20)&(24) S(0.428,0.03,0)] [/(140)&(26) S(0.425,0.03,0)] [/(262)&(25) S(0.427,0.03,0)] [/(75)&(46) S(0.394,0.03,0)] [/(150)&(48) S(0.391,0.03,0)] [/(215)&(44) S(0.397,0.03,0)] [/(290)&(49) S(0.390,0.03,0)] [/(350)&(46) S(0.394,0.03,0)] [/(40)&(63) S(0.343,0.03,0)] [/(112)&(65) S(0.341,0.03,0)] [/(185)&(64) S(0.342,0.03,0)] [/(325)&(66) S(0.340,0.03,0)]\n\
    s1: 0.5 : S(l,w,n) : n < 4 -> !(w) F(l*0.5) K(n) F(l*0.5) K(n)[&(24)/(85) S(l*0.8,w*0.72,n+1)][^(24)/(200) S(l*0.78,w*0.7,n+1)]\n\
    s2: 0.3 : S(l,w,n) : n < 4 -> !(w) F(l*0.5) K(n) F(l*0.45) K(n)[&(30)/(70) S(l*0.8,w*0.72,n+1)][^(18)/(190) S(l*0.76,w*0.7,n+1)]\n\
    s3: 0.2 : S(l,w,n) : n < 4 -> !(w) F(l*0.55) K(n) F(l*0.5) K(n)/(137.5) S(l*0.88,w*0.8,n+1)";

/// Three twigs at every tip, two at every mark on wood that is a year old.
const FINALIZATION_CODE: &str = "\
    S(l,w,n) : * -> [,(1)[&(14)~(0,0.46,0.42,1)]/(120)[&(34)~(0,0.46,0.42,1)]/(120)[&(34)~(0,0.44,0.4,1)]]\n\
    K(n) : n >= 1 -> [,(1)/(50)[&(48)~(0,0.42,0.4,1)]/(180)[&(56)~(0,0.42,0.4,1)]]\n\
    K(n) : n < 1 ->";
