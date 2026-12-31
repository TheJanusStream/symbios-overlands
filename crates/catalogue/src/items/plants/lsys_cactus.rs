//! Saguaro (Carnegiea gigantea) (#2155), 7.6 m tall.
//!
//! **Column.** A tube that swells a little to its middle and closes in a round
//! head: five short lengths of falling width. Its pleats and spines are the
//! CactusSkin texture's, sixteen ribs round.
//!
//! **Arms.** From a third of the way up, one or two at a height, turned by the
//! golden angle. An arm leaves level from a narrow neck, turns up through four
//! short bends and grows upright beside the column. The iteration count is the
//! cactus's age, and nobody says how long an arm is: the lowest is the oldest
//! and so the longest, and the column, a longer step a year, stays ahead of it.
//! No tropism: the bends say where an arm goes.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignCactusSkinConfig,
    SovereignMaterialSettings, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Cactus;

impl CatalogueEntry for Cactus {
    fn slug(&self) -> &'static str {
        "lsys_cactus"
    }
    fn name(&self) -> &'static str {
        "Saguaro Cactus"
    }
    fn description(&self) -> &'static str {
        "Tall pleated column with up-curving arms - the giant of the Sonoran desert."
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
    // 0 - the skin, ribbed and spined.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([0.85, 0.9, 0.85]),
            roughness: Fp(0.7),
            texture: SovereignTextureConfig::CactusSkin(SovereignCactusSkinConfig {
                rib_count: 16,
                areole_rows: 14,
                color_skin: Fp3([0.21, 0.37, 0.23]),
                color_valley: Fp3([0.07, 0.16, 0.1]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 8,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 14,
    }
}

/// The foot, the column `T` a length a step, and the arms `R` that turn up into
/// `U`.
const SOURCE_CODE: &str = "\
    omega: ;(0.7)!(0.27) F(0.3)!(0.3) F(0.7) T(0)\n\
    t1: T(k) : k < 2 -> !(0.32+0.02*k) F(0.5) T(k+1)\n\
    t2: 0.6 : T(k) : k >= 2 & k < 5 -> !(0.32+0.02*k-0.003*k*k) F(0.8)/(137.5)[R] T(k+1)\n\
    t3: 0.25 : T(k) : k >= 2 & k < 5 -> !(0.32+0.02*k-0.003*k*k) F(0.8)/(137.5)[R]/(160)[R] T(k+1)\n\
    t4: 0.15 : T(k) : k >= 2 & k < 5 -> !(0.32+0.02*k-0.003*k*k) F(0.8)/(137.5) T(k+1)\n\
    t5: T(k) : k >= 5 -> !(max(0.28,0.32+0.02*k-0.003*k*k)) F(0.8) T(k+1)\n\
    r1: R -> &(80)f(0.16)!(0.13) F(0.18)!(0.18) F(0.15)!(0.2) F(0.12)^(18) F(0.13)^(20) F(0.13)^(20)!(0.21) F(0.13)^(16) F(0.13)^(6) U\n\
    u1: 0.8 : U -> !(0.22) F(0.55) U\n\
    u2: 0.2 : U -> !(0.22) F(0.2) U";

/// The heads of the column and of the arms.
const FINALIZATION_CODE: &str = "\
    T(k) : * -> [!(0.31) F(0.5)!(0.31*0.97) F(0.31*0.34)!(0.31*0.88) F(0.31*0.3)!(0.31*0.7) F(0.31*0.24)!(0.31*0.42) F(0.31*0.13)!(0.31*0.12) F(0.31*0.03)]\n\
    U -> [!(0.215) F(0.05)!(0.215*0.97) F(0.215*0.34)!(0.215*0.88) F(0.215*0.3)!(0.215*0.7) F(0.215*0.24)!(0.215*0.42) F(0.215*0.13)!(0.215*0.12) F(0.215*0.03)]";
