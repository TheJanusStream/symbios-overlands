//! Yew - the churchyard yew (Taxus baccata) (#2155), 7.6 m tall, dense and dark
//! nearly to the ground.
//!
//! **Outline.** An old yew is several stems grown into one. Three leaders `A`
//! lean out of one bole; along each stand limbs whose length and lean are read
//! from their place on it, long and level below, short and steep above.
//!
//! **Needles.** Broad flat sprays, as many needles as a card holds.
//!
//! It was the young oak's tree in a yew's colours before; a world that saved
//! one keeps its own.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Yew;

impl CatalogueEntry for Yew {
    fn slug(&self) -> &'static str {
        "lsys_yew"
    }
    fn name(&self) -> &'static str {
        "Yew"
    }
    fn description(&self) -> &'static str {
        "Churchyard yew - a broad, dense, near-black crown down to the ground, on red-brown stems."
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
    // 0 - the stems: a red-brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.19, 0.11, 0.075]),
                color_dark: Fp3([0.06, 0.032, 0.022]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a flat spray of needles, near black at the shoot.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 24,
                color_base: Fp3([0.007, 0.045, 0.011]),
                color_tip: Fp3([0.024, 0.095, 0.026]),
                color_shoot: Fp3([0.03, 0.05, 0.015]),
                needle_angle: Fp64(60.0),
                needle_length: Fp64(0.44),
                needle_width: Fp64(0.016),
                length_taper: Fp64(0.55),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.014),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 10,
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

/// The bole, the three leaders and their limbs `L`.
const SOURCE_CODE: &str = "\
    #define lm 2.6\n\
    omega: ;(0.6)!(0.46) F(0.3)!(0.36) F(0.2)[/(10)&(7) A(0,1)][/(140)&(13) A(0,0.88)][/(255)&(16) A(0,0.8)]\n\
    a1: 0.55 : A(k,q) : k < 9 -> !((0.2-k*0.017)*q) F(0.62*q)[/(137.5*k)&(84-k*6) L(lm*q*max(0.3,1-(k-2)*(k-2)*0.017))][/(137.5*k+150)&(76-k*5) L(lm*q*max(0.3,0.92-(k-2)*(k-2)*0.017))] A(k+1,q)\n\
    a2: 0.45 : A(k,q) : k < 9 -> !((0.2-k*0.017)*q) F(0.6*q)[/(137.5*k+40)&(80-k*6) L(lm*q*max(0.32,1.05-(k-2)*(k-2)*0.017))][/(137.5*k+200)&(74-k*5) L(lm*q*max(0.3,0.8-(k-2)*(k-2)*0.017))]/(30)&(4) A(k+1,q)\n\
    l1: 0.5 : L(l) -> !(0.022*l) F(l*0.36)$[+(44) T(l*0.44)]^(4) F(l*0.26)$[-(42) T(l*0.36)] T(l*0.4)\n\
    l2: 0.5 : L(l) -> !(0.022*l) F(l*0.34)$[-(46) T(l*0.46)]^(4) F(l*0.28)$[+(40) T(l*0.36)] T(l*0.4)";

/// Seven sprays round the end of every branch.
const FINALIZATION_CODE: &str = "\
    A(k,q) : * -> [!(0.03) F(0.2) [,(1)[&(16)~(0,1.10,0.86,1)]/(40)/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(40)/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]]]\n\
    L(l) : * -> [!(0.02) F(l*0.4) [,(1)[&(16)~(0,1.10,0.86,1)]/(40)/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(40)/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]]]\n\
    T(l) : * -> [!(0.012) F(l*0.8) [,(1)[&(16)~(0,1.10,0.86,1)]/(40)/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(120)[&(52)~(0,1.10,0.86,1)]/(40)/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]/(120)[&(88)~(0,1.10,0.86,1)]]]";
