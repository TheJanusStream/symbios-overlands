//! Wood fern (Dryopteris) (#2155), 0.6 m tall and 1.8 m wide: the large fern of
//! a damp wood's floor. The [fern](super::lsys_fern) beside it is one turned card
//! for strewing by the hundred; this one is grown, to be looked at from close by.
//!
//! **Growth.** Fourteen fronds `N` stand round a crown at every lean from 8 to 58
//! degrees, the upright ones young and short. A frond puts on one length a step
//! and bends outward with each, so it arches further the older it is.
//!
//! **Leaves.** A pair of leaflets `P` at every joint, cards of twenty needles that
//! taper; how long a pair is, is read from its place on the frond.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings,
    SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct WoodFern;

impl CatalogueEntry for WoodFern {
    fn slug(&self) -> &'static str {
        "lsys_wood_fern"
    }
    fn name(&self) -> &'static str {
        "Wood Fern"
    }
    fn description(&self) -> &'static str {
        "A shuttlecock of long arching fronds, each a feather that is widest a third of the way out."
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
    // 0 - the ribs.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([0.12, 0.17, 0.035]),
            roughness: Fp(0.8),
            ..Default::default()
        },
    );
    // 1 - a leaflet, feathered.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 20,
                color_base: Fp3([0.02, 0.1, 0.012]),
                color_tip: Fp3([0.07, 0.22, 0.028]),
                color_shoot: Fp3([0.07, 0.13, 0.02]),
                needle_angle: Fp64(64.0),
                needle_length: Fp64(0.42),
                needle_width: Fp64(0.026),
                length_taper: Fp64(0.75),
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
        mesh_resolution: 4,
    }
}

/// The crown of fronds, then a frond's next length with its pair of leaflets.
const SOURCE_CODE: &str = "\
    omega: !(0.012)[/(0)&(18) N(1,0)][/(137)&(30) N(0.98,0)][/(275)&(22) N(1.06,0)][/(52)&(38) N(0.92,0)][/(190)&(26) N(1.02,0)][/(328)&(46) N(0.88,0)][/(105)&(20) N(1,0)][/(242)&(36) N(0.94,0)][/(20)&(54) N(0.82,0)][/(157)&(28) N(1.02,0)][/(295)&(44) N(0.9,0)][/(72)&(58) N(0.78,0)][/(210)&(8) N(0.7,0)][/(330)&(12) N(0.64,0)]\n\
    n1: N(s,k) : k < 8 -> !((0.011-k*0.0012)*s) F(0.105*s)&(9) P(s,k) N(s,k+1)";

/// The leaflets, longest a third of the way out (`k`), and a frond's tip.
const FINALIZATION_CODE: &str = "\
    P(s,k) : * -> [,(1)[+(66-k*3)/(-14)~(0,0.26*s,s*(0.34-0.0125*(k-2)*(k-2)),1)][-(66-k*3)/(14)~(0,0.26*s,s*(0.34-0.0125*(k-2)*(k-2)),1)]]\n\
    N(s,k) : * -> [,(1)~(0,0.24*s,0.16*s,1)]";
