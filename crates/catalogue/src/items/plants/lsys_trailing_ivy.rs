//! Trailing ivy - a fan of juvenile ivy shoots that runs out from its crown and
//! hangs over whatever edge it reaches (#972), with ivy's five-pointed leaf since
//! #2155.
//!
//! **Why it trails.** Nothing in the grammar says "hang". The shoots are launched
//! above the level and gravity bends each drawn length, so eleven short
//! internodes arc over and fall. A shoot's first length is its oldest, stiffest
//! wood and is drawn as one piece (`F(rise)`): it climbs over a container's rim
//! before gravity wins.
//!
//! **Growth.** One internode a step (`V(n)` carries its own count), so the
//! iteration count is the shoots' length. The seed is spent on where they rest
//! and branch, and the trailing edge comes out ragged. Side shoots break only
//! from the third node on, past a rim, where they have room.
//!
//! **Leaves.** Alternate and in two ranks: each node rolls half a turn. A leaf is
//! yawed off the stem and not pitched, which keeps it in the stem's plane: on a
//! shoot hanging down a wall every leaf lies flat against the wall. Each node has
//! a second, smaller leaf, and they are smaller toward the shoot's end.
//!
//! The fan is authored toward the plant's own `-Z`; a container turns the node to
//! aim it.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBroadleafConfig,
    SovereignMaterialSettings, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct TrailingIvy;

impl CatalogueEntry for TrailingIvy {
    fn slug(&self) -> &'static str {
        "lsys_trailing_ivy"
    }
    fn name(&self) -> &'static str {
        "Trailing Ivy"
    }
    fn description(&self) -> &'static str {
        "Ivy whose leafy shoots run out from one crown and hang over an edge."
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
    // 0 - the stems.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([0.1, 0.085, 0.035]),
            roughness: Fp(0.9),
            ..Default::default()
        },
    );
    // 2 - a leaf of five points, pale along the veins.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.8),
            texture: SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
                color_base: Fp3([0.01, 0.05, 0.012]),
                color_edge: Fp3([0.05, 0.1, 0.035]),
                lobe_count: Fp64(5.0),
                lobe_depth: Fp64(0.34),
                fan_angle: Fp64(84.0),
                base_notch: Fp64(0.2),
                vein_width: Fp64(0.045),
                ..Default::default()
            }),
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
        elasticity: Fp(0.3),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The fan of nine shoots, then a shoot that grows (`v1`), rests (`v2`) or
/// branches (`v3`).
const SOURCE_CODE: &str = "\
    #define il 0.05\n\
    #define rise 0.15\n\
    #define nmax 11\n\
    omega: !(0.004)[^(38)+(-46) F(rise) L(1)/(180) V(0)][^(34)+(-35) F(rise) L(1)/(180) V(0)][^(40)+(-23) F(rise) L(1)/(180) V(0)][^(36)+(-12) F(rise) L(1)/(180) V(0)][^(39)+(0) F(rise) L(1)/(180) V(0)][^(35)+(11) F(rise) L(1)/(180) V(0)][^(40)+(22) F(rise) L(1)/(180) V(0)][^(34)+(34) F(rise) L(1)/(180) V(0)][^(37)+(45) F(rise) L(1)/(180) V(0)]\n\
    v1: 0.62 : V(n) : n < nmax -> F(il) L(1.05-n*0.035)/(180) V(n+1)\n\
    v2: 0.14 : V(n) : n < nmax -> V(n)\n\
    v3: 0.24 : V(n) : n > 2 & n < nmax - 3 -> F(il) L(1.05-n*0.035)[-(38) V(n+3)]/(180) V(n+1)";

/// A leaf and a smaller one at every node, a pair at every tip.
const FINALIZATION_CODE: &str = "\
    L(q) : * -> [,(2)[+(58)~(0,0.17*q,0.115*q,1)][/(24)-(76)~(0,0.13*q,0.088*q,1)]]\n\
    V(n) : * -> [,(2)[+(40)~(0,0.09,0.06,1)][-(40)~(0,0.08,0.055,1)]]";
