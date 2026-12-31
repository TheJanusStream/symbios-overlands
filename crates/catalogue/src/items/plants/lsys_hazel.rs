//! Hazel (Corylus avellana) as a coppice stool (#2154): ten straight rods from
//! one root, 4.7 m tall, that lean apart and arch a little at the top.
//!
//! **Growth.** A rod `H` puts on one length a step. Bare for its first two, it
//! carries two side shoots a length after that, shorter toward the top; a side
//! shoot `B` is flat and leafy and forks twice. The iteration count is the
//! stool's age since it was last cut.
//!
//! **Leaves.** Broad, toothed and few on a twig: four pairs to a card that is
//! nearly as wide as it is long.
//!
//! It was the bush's own grammar in other colours before, stretched by its root
//! transform. A world that saved one keeps its own.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Hazel;

impl CatalogueEntry for Hazel {
    fn slug(&self) -> &'static str {
        "lsys_hazel"
    }
    fn name(&self) -> &'static str {
        "Hazel"
    }
    fn description(&self) -> &'static str {
        "Coppiced hazel - a fan of straight rods from one stool, broad leaves all the way up."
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
    // 0 - the rods: a smooth brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(1.2),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.2, 0.15, 0.095]),
                color_dark: Fp3([0.085, 0.06, 0.036]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of broad, toothed leaves in a light green.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.028, 0.105, 0.014]),
                    color_edge: Fp3([0.07, 0.165, 0.026]),
                    serration_strength: Fp64(0.2),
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
                leaf_pairs: 4,
                leaf_angle: Fp64(1.85),
                leaf_scale: Fp64(0.46),
                stem_curve: Fp64(0.01),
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
        elasticity: Fp(0.02),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The stool's rods and their side shoots. `q` is a rod's vigour, `k` its
/// lengths so far, `m` a shoot's.
const SOURCE_CODE: &str = "\
    #define s 0.62\n\
    omega: [/(0)f(0.0)&(3) H(1,0)] [/(60)f(0.0)&(9) H(0.94,0)] [/(150)f(0.0)&(10) H(1,0)] [/(235)f(0.0)&(9) H(0.9,0)] [/(320)f(0.0)&(11) H(0.97,0)] [/(20)f(0.0)&(17) H(0.85,0)] [/(95)f(0.0)&(18) H(0.9,0)] [/(175)f(0.0)&(19) H(0.82,0)] [/(250)f(0.0)&(17) H(0.88,0)] [/(300)f(0.0)&(18) H(0.8,0)]\n\
    h1: H(q,k) : k < 2 -> !(0.034*q-k*0.003) F(s*q)&(1.5) H(q,k+1)\n\
    h2: 0.6 : H(q,k) : k >= 2 & k < 7 -> !(0.034*q-k*0.004) F(s*q*0.5)[/(137.5*k)&(46) B(q*(1.15-k*0.1),0)] F(s*q*0.4)[/(137.5*k+70)&(40) B(q*(1.05-k*0.1),0)]&(3) H(q,k+1)\n\
    h3: 0.4 : H(q,k) : k >= 2 & k < 7 -> !(0.034*q-k*0.004) F(s*q*0.5)[/(137.5*k+30)&(48) B(q*(1.2-k*0.1),0)] F(s*q*0.4)&(4) H(q,k+1)\n\
    b1: B(m,n) : n < 2 & m > 0.3 -> !(0.011)$F(0.3*m) L(1)^(6) F(0.26*m) L(-1)[+(38) B(m*0.72,n+1)]-(16) B(m*0.8,n+1)";

/// The tip of a rod is a tuft, the end of a side shoot a spray of three twigs,
/// and each mark along it one more.
const FINALIZATION_CODE: &str = "\
    H(q,k) : * -> [,(1)[&(12)~(0,0.66,0.52,1)]/(120)[&(36)~(0,0.62,0.5,1)]/(120)[&(38)~(0,0.62,0.5,1)]]\n\
    B(m,n) : * -> [$,(1)[^(22)/(20)~(0,0.62,0.54,1)][+(48)^(30)/(-35)~(0,0.56,0.48,1)][-(48)^(30)/(35)~(0,0.56,0.48,1)]]\n\
    L(s) : * -> [$,(1)[+(60*s)^(26)/(-30*s)~(0,0.56,0.48,1)]]";
