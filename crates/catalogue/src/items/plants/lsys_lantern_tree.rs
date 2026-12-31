//! Lantern tree (#2158), an invented tree, 5.3 m tall, for enchanted woods: it
//! fruits in lights.
//!
//! **Wood.** The trunk bends one way and then another on its way up; six arms arch
//! over and fork three times.
//!
//! **Lanterns.** At its last step an end chooses (`b3`, `b4`, `b5`): four in ten
//! let down a lantern on a thread, one or two in ten a longer one, and the others
//! only leaf. They are lit, not lamps: they light nothing round them.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct LanternTree;

impl CatalogueEntry for LanternTree {
    fn slug(&self) -> &'static str {
        "lsys_lantern_tree"
    }
    fn name(&self) -> &'static str {
        "Lantern Tree"
    }
    fn description(&self) -> &'static str {
        "A crooked dark trunk under violet leaves, with warm lights that hang from its boughs on threads."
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
    // 0 - the bark: nearly black, with a violet cast.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.23, 0.19, 0.27]),
                color_dark: Fp3([0.09, 0.07, 0.12]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of violet leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.13, 0.05, 0.24]),
                    color_edge: Fp3([0.3, 0.14, 0.46]),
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
                stem_color: Fp3([0.1, 0.06, 0.12]),
                stem_half_width: Fp64(0.008),
                leaf_pairs: 6,
                leaf_angle: Fp64(1.5),
                leaf_scale: Fp64(0.36),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 2 - a lantern, lit.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 0.58, 0.16]),
            roughness: Fp(0.5),
            emission_color: Fp3([1.0, 0.58, 0.16]),
            emission_strength: Fp(3.0),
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
        elasticity: Fp(0.05),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig), (2, PropMeshType::Sphere)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 6,
    }
}

/// The crooked trunk and its arms `B`; at the third fork an end lets down a
/// thread with a lantern `E` or not.
const SOURCE_CODE: &str = "\
    omega: ;(0.6)!(0.60) F(0.16)!(0.38) F(0.3)&(20)!(0.33) F(0.42)^(26) F(0.4)/(60)^(16)!(0.30) F(0.42)&(30) F(0.42)/(50)^(18)!(0.27) F(0.36)[/(0)&(48) B(1.1,0,0.19)][/(72)&(56) B(1.0,0,0.17)][/(144)&(46) B(1.15,0,0.20)][/(216)&(58) B(0.95,0,0.16)][/(288)&(50) B(1.05,0,0.18)][/(40)&(16) B(0.85,0,0.14)]\n\
    b3: 0.42 : B(l,n,w) : n >= 3 & n < 9 -> [B(l,9,w)]$^(78)!(0.012)f(0) F(0.46) E\n\
    b4: 0.16 : B(l,n,w) : n >= 3 & n < 9 -> [B(l,9,w)]$^(80)!(0.012)f(0) F(0.95) E\n\
    b5: 0.42 : B(l,n,w) : n >= 3 & n < 9 -> B(l,9,w)\n\
    b1: 0.5 : B(l,n,w) : n < 3 -> $!(w) F(l*0.5)&(14) F(l*0.4) K(n)[+(34)&(6) B(l*0.76,n+1,w*0.58)][-(36)^(4) B(l*0.76,n+1,w*0.58)]\n\
    b2: 0.5 : B(l,n,w) : n < 3 -> $!(w) F(l*0.45)&(10) F(l*0.45) K(n)[+(40)^(6) B(l*0.74,n+1,w*0.58)][-(30)&(10) B(l*0.78,n+1,w*0.58)]";

/// The leaves at a tip and at a mark `K`, and the lantern.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [[!(0.016) F(l*0.3),(1)[&(16)~(0,0.92,0.80,1)]/(40)/(120)[&(60)~(0,0.92,0.80,1)]/(120)[&(60)~(0,0.92,0.80,1)]/(120)[&(60)~(0,0.92,0.80,1)]/(40)/(180)[&(96)~(0,0.92,0.80,1)]/(180)[&(96)~(0,0.92,0.80,1)]]]\n\
    E -> [,(2)f(0.12)~(2,0.62,0.86,0.62)]\n\
    K(n) : n >= 1 -> [[$,(1)[+(70)&(20)~(0,0.8,0.7,1)][-(70)&(20)~(0,0.8,0.7,1)]]]\n\
    K(n) : n < 1 ->";
