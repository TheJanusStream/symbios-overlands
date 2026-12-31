//! Giant fiddlehead (#2158), an invented fern, 2.4 m tall, for enchanted woods.
//!
//! **Growth.** Six stalks `C` leave one root at every lean and size; those that
//! start below 0 wait and stay smaller. Each length bends more than the last, so a
//! stalk ends in the coil of a young fern - and stays that way.
//!
//! **Colour** runs along the stalk by its place on it, from a blue-green foot to a
//! violet tip, and in the coil sits a rosy light.

use std::collections::HashMap;

use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};
use crate::{CatalogueEntry, StructureRole};

pub struct Fiddlehead;

impl CatalogueEntry for Fiddlehead {
    fn slug(&self) -> &'static str {
        "lsys_fiddlehead"
    }
    fn name(&self) -> &'static str {
        "Giant Fiddlehead"
    }
    fn description(&self) -> &'static str {
        "Fronds taller than a person that never uncurl, each with a light in its coil."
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
    // 0 - the stalks, coloured by the rules.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.55),
            ..Default::default()
        },
    );
    // 1 - the leaflets, as blades.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([0.07, 0.38, 0.36]),
            roughness: Fp(0.5),
            ..Default::default()
        },
    );
    // 2 - the light in the coil.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 0.45, 0.75]),
            roughness: Fp(0.5),
            emission_color: Fp3([1.0, 0.45, 0.75]),
            emission_strength: Fp(2.2),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 11,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(1, PropMeshType::Blade), (2, PropMeshType::Sphere)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 7,
    }
}

/// The six stalks, two lengths a step (`c1`, and `c3` that twists a little), and
/// the wait of the younger ones (`c2`, `c4`).
const SOURCE_CODE: &str = "\
    omega: '(0.05,0.20,0.17)!(0.12)f(0)[&(8) C(0,1)][/(75)&(17) C(-2,0.82)][/(150)&(12) C(0,0.9)][/(220)&(22) C(-4,0.62)][/(290)&(15) C(-2,0.74)][/(330)&(34) C(-6,0.42)]\n\
    c1: 0.6 : C(k,s) : k >= 0 & k < 16 -> '(0.05+0.030*(k+0),0.20-0.004*(k+0),0.17+0.026*(k+0))!(max(0.018,0.115-0.0062*(k+0))*s) F(max(0.05,0.34-0.0185*(k+0))*s)&(1.2+max(0,k+0-4)*4.6) P(k+0,s)'(0.05+0.030*(k+1),0.20-0.004*(k+1),0.17+0.026*(k+1))!(max(0.018,0.115-0.0062*(k+1))*s) F(max(0.05,0.34-0.0185*(k+1))*s)&(1.2+max(0,k+1-4)*4.6) P(k+1,s) C(k+2,s)\n\
    c3: 0.4 : C(k,s) : k >= 0 & k < 16 -> /(7)'(0.05+0.030*(k+0),0.20-0.004*(k+0),0.17+0.026*(k+0))!(max(0.018,0.115-0.0062*(k+0))*s) F(max(0.05,0.34-0.0185*(k+0))*s)&(1.2+max(0,k+0-4)*4.6) P(k+0,s)/(-3)'(0.05+0.030*(k+1),0.20-0.004*(k+1),0.17+0.026*(k+1))!(max(0.018,0.115-0.0062*(k+1))*s) F(max(0.05,0.34-0.0185*(k+1))*s)&(1.2+max(0,k+1-4)*4.6) P(k+1,s) C(k+2,s)\n\
    c2: 0.5 : C(k,s) : k < 0 -> C(k+2,s)\n\
    c4: 0.5 : C(k,s) : k < 0 -> /(24)&(4) C(k+2,s*0.9)";

/// The light at the end of a stalk, and a pair of leaflets `P` by their place.
const FINALIZATION_CODE: &str = "\
    C(k,s) : k >= 0 -> [,(2)~(2,0.62*s,0.62*s,0.62*s)]\n\
    C(k,s) : k < 0 -> \n\
    P(k,s) : k > 2 & k < 15 -> [[,(1)[+(80)&(20)~(1,(0.10+0.012*k)*s,(0.44-0.017*k)*s,(0.16-0.006*k)*s)][-(80)&(20)~(1,(0.10+0.012*k)*s,(0.44-0.017*k)*s,(0.16-0.006*k)*s)]]]\n\
    P(k,s) : k <= 2 -> \n\
    P(k,s) : k >= 15 ->";
