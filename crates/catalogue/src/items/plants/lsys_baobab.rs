//! Baobab (Adansonia) (#2158), 8.7 m tall on a trunk three metres thick: the
//! savanna's landmark, beside the [umbrella thorn](super::lsys_acacia).
//!
//! **Trunk.** A bottle in six lengths that bulges in the middle, for it is a store
//! of water. Six thick limbs leave its shoulder at once and taper within a few
//! metres, which is what makes them look like roots.
//!
//! **Crown.** A limb forks four times and flattens as it goes. The leaves stand on
//! the outer wood only and thinly, so that the limbs show between them.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Baobab;

impl CatalogueEntry for Baobab {
    fn slug(&self) -> &'static str {
        "lsys_baobab"
    }
    fn name(&self) -> &'static str {
        "Baobab"
    }
    fn description(&self) -> &'static str {
        "A vast bottle of a trunk under a small flat crown, as if the tree stood on its head."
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
    // 0 - the bark: grey-brown, in long folds.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(0.6),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.3, 0.235, 0.2]),
                color_dark: Fp3([0.16, 0.115, 0.095]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of small leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.05, 0.13, 0.02]),
                    color_edge: Fp3([0.1, 0.2, 0.04]),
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
                leaf_angle: Fp64(1.5),
                leaf_scale: Fp64(0.4),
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
        elasticity: Fp(0.02),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    }
}

/// The bottle, then the limbs `B`: `l` a length, `n` the forks so far, `w` its
/// width. `K` marks where leaves stand along the wood.
const SOURCE_CODE: &str = "\
    omega: ;(0.7)!(3.3) F(0.3)!(2.5) F(0.8)!(2.6) F(1.4)!(2.5) F(1.3)!(2.1) F(0.9)!(1.5) F(0.5)[/(10)&(24) B(1.3,0,0.55)][/(55)&(54) B(1.5,0,0.63)][/(130)&(40) B(1.45,0,0.61)][/(190)&(58) B(1.45,0,0.61)][/(245)&(34) B(1.35,0,0.57)][/(305)&(56) B(1.5,0,0.63)]\n\
    b1: 0.55 : B(l,n,w) : n < 4 -> $!(w) F(l*0.5) K(n)^(4)!(w*0.7) F(l*0.45)[+(38)^(6) B(l*0.76,n+1,w*0.52)][-(34)&(4) B(l*0.78,n+1,w*0.55)]\n\
    b2: 0.45 : B(l,n,w) : n < 4 -> /(70)$!(w) F(l*0.45) K(n)&(3)!(w*0.7) F(l*0.45)[+(32)&(8) B(l*0.78,n+1,w*0.55)][-(44)^(10) B(l*0.74,n+1,w*0.5)]";

/// Twigs at every tip, and two at a mark on young wood.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [[!(0.014) F(l*0.3),(1)[&(14)~(0,1.00,0.66,1)]/(40)/(120)[&(60)~(0,1.00,0.66,1)]/(120)[&(60)~(0,1.00,0.66,1)]/(120)[&(60)~(0,1.00,0.66,1)]]]\n\
    K(n) : n >= 2 -> [[,(1)/(40)/(180)[&(62)~(0,0.86,0.58,1)]/(180)[&(62)~(0,0.86,0.58,1)]]]\n\
    K(n) : n < 2 ->";
