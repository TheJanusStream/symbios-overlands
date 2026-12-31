//! Dead shrub (#2155): a bush of the dry country without its leaves, 1.4 m tall
//! and 2.4 m wide, bleached grey-brown.
//!
//! Ten stems fork from one root three times and end on a dome, as the
//! [bush](super::lsys_bush)'s do; a side shoot here and there stands off at a
//! right angle. The last twigs are not tubes: a spray of bare twigs is a Needle
//! card with four thin pairs, which costs four triangles where the wood costs
//! eighty.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct DeadShrub;

impl CatalogueEntry for DeadShrub {
    fn slug(&self) -> &'static str {
        "lsys_dead_shrub"
    }
    fn name(&self) -> &'static str {
        "Dead Shrub"
    }
    fn description(&self) -> &'static str {
        "A bleached, leafless bush, forked down to bare twigs - what dry or scorched ground leaves."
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
    // 0 - the wood: bleached, grey-brown.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(2.0),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.33, 0.27, 0.2]),
                color_dark: Fp3([0.14, 0.105, 0.075]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a spray of bare twigs.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 4,
                color_base: Fp3([0.2, 0.155, 0.11]),
                color_tip: Fp3([0.34, 0.28, 0.2]),
                color_shoot: Fp3([0.2, 0.155, 0.11]),
                needle_angle: Fp64(34.0),
                needle_length: Fp64(0.42),
                needle_width: Fp64(0.004),
                length_taper: Fp64(0.3),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.008),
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
        elasticity: Fp(0.1),
        tropism: Some(Fp3([0.0, 1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The root's stems, then the fork in the plane of the stem (`a1`, `a2`) or a
/// spur to the side (`a3`).
const SOURCE_CODE: &str = "\
    omega: !(0.03)[/(0)&(8) A(0.429,0,0.02)][/(40)&(30) A(0.404,0,0.02)][/(165)&(34) A(0.397,0,0.02)][/(285)&(32) A(0.401,0,0.02)][/(95)&(56) A(0.366,0,0.02)][/(220)&(60) A(0.361,0,0.02)][/(335)&(57) A(0.365,0,0.02)][/(20)&(70) A(0.352,0,0.02)][/(150)&(72) A(0.351,0,0.02)][/(265)&(70) A(0.352,0,0.02)]\n\
    a1: 0.5 : A(l,n,w) : n < 3 -> !(w) F(l*0.45)&(9) F(l*0.4)[&(28)/(75) A(l*0.84,n+1,w*0.7)][^(24)/(190) A(l*0.8,n+1,w*0.66)]\n\
    a2: 0.3 : A(l,n,w) : n < 3 -> !(w) F(l*0.5)^(12) F(l*0.45)[&(34)/(110) A(l*0.8,n+1,w*0.68)][^(18)/(40) A(l*0.86,n+1,w*0.7)]\n\
    a3: 0.2 : A(l,n,w) : n < 3 -> !(w) F(l*0.5)[&(64)/(30) F(l*0.4) S]&(14) F(l*0.5)/(137.5) A(l*0.92,n+1,w*0.78)";

/// Three sprays of bare twig at every tip, one at a spur's.
const FINALIZATION_CODE: &str = "\
    A(l,n,w) : * -> [!(0.005) F(0.04) [,(1)~(0,0.34,0.36,1)/(90)~(0,0.3,0.32,1)]/(90)[&(30) [,(1)~(0,0.34,0.36,1)/(90)~(0,0.3,0.32,1)]]]\n\
    S -> [,(1)~(0,0.34,0.36,1)/(90)~(0,0.3,0.32,1)]";
