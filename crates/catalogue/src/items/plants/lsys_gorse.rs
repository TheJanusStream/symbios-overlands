//! Gorse (Ulex europaeus) in flower (#2154): a dense, spiny cushion, 1.4 m
//! tall and 2 m wide, dark green under yellow.
//!
//! **Outline.** As the [bush](super::lsys_bush)'s: fourteen stems from one root,
//! each as long as a low dome is far in its direction, the low ones turning up.
//!
//! **Spines and flowers.** Gorse has no leaves to speak of. A shoot is a Needle
//! card, short stiff spines all round it, and the flowers stand on the outermost
//! shoots only, as a twig card whose leaves are yellow petals.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
    SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Gorse;

impl CatalogueEntry for Gorse {
    fn slug(&self) -> &'static str {
        "lsys_gorse"
    }
    fn name(&self) -> &'static str {
        "Gorse"
    }
    fn description(&self) -> &'static str {
        "Dense cushion of dark green spines, lit up by yellow flowers - the heathland shrub."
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
                color_light: Fp3([0.15, 0.12, 0.07]),
                color_dark: Fp3([0.05, 0.04, 0.022]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a shoot of green spines.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 15,
                color_base: Fp3([0.02, 0.075, 0.018]),
                color_tip: Fp3([0.07, 0.15, 0.04]),
                color_shoot: Fp3([0.035, 0.075, 0.02]),
                needle_angle: Fp64(48.0),
                needle_length: Fp64(0.34),
                needle_width: Fp64(0.013),
                length_taper: Fp64(0.45),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.014),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 2 - a spike of yellow flowers.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.8, 0.5, 0.01]),
                    color_edge: Fp3([0.92, 0.68, 0.03]),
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
                stem_color: Fp3([0.05, 0.09, 0.02]),
                stem_half_width: Fp64(0.008),
                leaf_pairs: 8,
                leaf_angle: Fp64(2.2),
                leaf_scale: Fp64(0.34),
                stem_curve: Fp64(0.01),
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
        elasticity: Fp(0.14),
        tropism: Some(Fp3([0.0, 1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The root's stems, then the fork in two (`s1`) or three (`s2`) and the stem
/// that only bends (`s3`).
const SOURCE_CODE: &str = "\
    omega: [/(0)&(3) S(0.333,0.024,0)] [/(20)&(28) S(0.329,0.024,0)] [/(140)&(30) S(0.329,0.024,0)] [/(262)&(29) S(0.329,0.024,0)] [/(75)&(54) S(0.322,0.024,0)] [/(150)&(56) S(0.322,0.024,0)] [/(215)&(53) S(0.322,0.024,0)] [/(290)&(57) S(0.321,0.024,0)] [/(350)&(55) S(0.322,0.024,0)] [/(40)&(68) S(0.271,0.024,0)] [/(112)&(70) S(0.271,0.024,0)] [/(185)&(69) S(0.271,0.024,0)] [/(255)&(70) S(0.271,0.024,0)] [/(325)&(68) S(0.271,0.024,0)]\n\
    s1: 0.55 : S(l,w,n) : n < 3 -> !(w) F(l*0.5) K(n) F(l*0.5) K(n)[&(26)/(85) S(l*0.8,w*0.72,n+1)][^(26)/(200) S(l*0.78,w*0.7,n+1)]\n\
    s2: 0.25 : S(l,w,n) : n < 3 -> !(w) F(l*0.5) K(n) F(l*0.5) K(n)[&(28)/(20) S(l*0.8,w*0.72,n+1)][&(26)/(140) S(l*0.78,w*0.7,n+1)][&(27)/(260) S(l*0.76,w*0.7,n+1)]\n\
    s3: 0.2 : S(l,w,n) : n < 3 -> !(w) F(l*0.55) K(n) F(l*0.5) K(n)/(137.5) S(l*0.88,w*0.8,n+1)";

/// Five shoots and two or three flower spikes at every tip, two shoots at every
/// mark on the wood.
const FINALIZATION_CODE: &str = "\
    S(l,w,n) : * -> [[,(1)[&(8)~(0,0.36,0.34,1)]/(120)[&(34)~(0,0.36,0.32,1)]/(120)[&(34)~(0,0.36,0.32,1)]/(60)[&(62)~(0,0.4,0.3,1)]/(180)[&(62)~(0,0.4,0.3,1)]],(2)/(40)[&(20)f(0.1)~(0,0.24,0.26,1)/(90)~(0,0.24,0.26,1)]/(150)[&(48)f(0.1)~(0,0.24,0.24,1)]]\n\
    K(n) : n >= 1 -> [,(1)/(50)[&(42)~(0,0.38,0.34,1)]/(180)[&(54)~(0,0.38,0.34,1)]]\n\
    K(n) : n < 1 ->";
