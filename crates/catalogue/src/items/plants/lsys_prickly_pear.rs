//! Prickly pear (Opuntia) (#2158), 1.2 m tall and 1.8 m wide: the low cactus of
//! the dry country, beside the tall [saguaro](super::lsys_cactus).
//!
//! **Growth.** A pad buds two more from its upper rim, or one, each turned out of
//! the plane of the one below. The step count is how many pads stand on each other.
//!
//! **Pads** are flattened balls in a cactus's skin, the fruits small drums on the
//! rims of the last ones.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignCactusSkinConfig,
    SovereignMaterialSettings, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct PricklyPear;

impl CatalogueEntry for PricklyPear {
    fn slug(&self) -> &'static str {
        "lsys_prickly_pear"
    }
    fn name(&self) -> &'static str {
        "Prickly Pear"
    }
    fn description(&self) -> &'static str {
        "Flat round pads that bud from each other's rims, with red fruit along the last ones."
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
    // 0 - unused by the shape: a pad has no stem.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.6),
            ..Default::default()
        },
    );
    // 1 - a pad's skin, ribbed and dotted with spines.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 0.9]),
            roughness: Fp(0.7),
            texture: SovereignTextureConfig::CactusSkin(SovereignCactusSkinConfig {
                rib_count: 9,
                areole_rows: 12,
                color_skin: Fp3([0.21, 0.37, 0.23]),
                color_valley: Fp3([0.07, 0.16, 0.1]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 2 - the fruit.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([0.5, 0.045, 0.09]),
            roughness: Fp(0.55),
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
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([
            (0, PropMeshType::Leaf),
            (1, PropMeshType::Sphere),
            (2, PropMeshType::Cylinder),
        ]),
        prop_scale: Fp(1.0),
        mesh_resolution: 6,
    }
}

/// Three first pads from one root; `P` buds two (`p1`, `p2`) or one (`p3`), and
/// leaves the pad `Q` it stood on.
const SOURCE_CODE: &str = "\
    omega: [&(6) P(0,1.05)][/(130)&(40) P(0,1)][/(250)&(46) P(0,0.95)]\n\
    p1: 0.3 : P(n,s) : n < 3 -> Q(s)f(0.30*s)[+(34)^(12)/(35) P(n+1,s*0.93)][-(30)&(10)/(-50) P(n+1,s*0.9)]\n\
    p2: 0.3 : P(n,s) : n < 3 -> Q(s)f(0.30*s)[+(8)&(12)/(60) P(n+1,s*0.95)][-(48)^(6)/(20) P(n+1,s*0.86)]\n\
    p3: 0.4 : P(n,s) : n < 3 -> Q(s)f(0.30*s)[-(12)^(10)/(70) P(n+1,s*0.94)]";

/// A pad inside the plant, and a last pad with its fruit.
const FINALIZATION_CODE: &str = "\
    Q(s) : * -> [,(1)f(0.16*s)~(1,0.66*s,0.92*s,0.16*s)]\n\
    P(n,s) : * -> [[,(1)[f(0.16*s)~(1,0.66*s,0.92*s,0.14*s)],(2)[+(3)f(0.322*s+0.026)~(2,0.27,0.115,0.27)][+(-24)f(0.312*s+0.026)~(2,0.24,0.115,0.24)]]]";
