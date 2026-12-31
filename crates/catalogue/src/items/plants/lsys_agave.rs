//! Agave (Agave americana) (#2158), a rosette 1.9 m wide and 0.8 m tall, with a
//! mast of 4.7 m once in its life.
//!
//! **Growth.** Three leaves a step at the golden angle. A young one stands upright
//! in the heart, and each older one lies lower and is broader and longer. A leaf is
//! a flattened cone, thick at its foot and drawn out to a spine.
//!
//! **The mast.** An agave flowers once, after many years, and dies of it. At its
//! last step the heart decides (`a1`, `a2`): in three of ten it is not a leaf that
//! comes but the mast `M`, with flat trays of yellow flower on arms that get
//! shorter toward the top. So a stand has a mast here and there.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignLeafConfig,
    SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Agave;

impl CatalogueEntry for Agave {
    fn slug(&self) -> &'static str {
        "lsys_agave"
    }
    fn name(&self) -> &'static str {
        "Agave"
    }
    fn description(&self) -> &'static str {
        "A rosette of stiff blue-green blades, each ending in a spine; one in a few has sent up its tall flowering mast."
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
    // 0 - the mast, coloured by the rules.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.8),
            ..Default::default()
        },
    );
    // 1 - the leaves: a blue-green with a bloom on it.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([0.31, 0.5, 0.42]),
            roughness: Fp(0.6),
            ..Default::default()
        },
    );
    // 2 - a tray of yellow flower.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.62, 0.45, 0.05]),
                    color_edge: Fp3([0.8, 0.62, 0.12]),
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
                leaf_pairs: 8,
                leaf_angle: Fp64(1.3),
                leaf_scale: Fp64(0.34),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 11,
        seed: 4,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig), (1, PropMeshType::Cone)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    }
}

/// Leaves `L` in threes, two ways of setting them, and the heart's choice at
/// the end: more leaves or the mast.
const SOURCE_CODE: &str = "\
    omega: A(0)\n\
    a1: 0.7 : A(k) : k == 9 -> A(k+1)\n\
    a2: 0.3 : A(k) : k == 9 -> M\n\
    a3: 0.5 : A(k) : k != 9 -> /(137.5) L(0,1)/(137.5) L(0,0.9)/(137.5) L(0,1.05) A(k+1)\n\
    a4: 0.5 : A(k) : k != 9 -> /(142) L(0,0.88)/(133) L(0,1.06)/(139) L(0,0.96) A(k+1)\n\
    l1: L(p,s) -> L(p+1,s)\n\
    m1: M -> '(0.33,0.36,0.17)!(0.11)f(0) F(0.8)!(0.095) F(1.2)!(0.08) F(1.1) T(1)!(0.07) F(0.34)/(70) T(0.9)!(0.06) F(0.32)/(70) T(0.78)!(0.05) F(0.3)/(70) T(0.62)!(0.04) F(0.26)/(70) T(0.45) F(0.2) Y";

/// `L` is a leaf by its age `p` and its vigour `s`, `T` a tier of the mast with
/// its trays, `Y` the flower at its top.
const FINALIZATION_CODE: &str = "\
    A(k) : * -> [[!(0.03)f(0.35),(1)~(1,0.42,1.9,0.16)][&(4)f(0.31),(1)~(1,0.44,1.7,0.2)]]\n\
    L(p,s) : p < 12 -> [&(8+p*6.4/s)f(s*min(0.56,0.36+0.02*p)),(1)~(1,min(0.86,0.50+0.05*p),s*min(2.75,1.8+0.10*p),0.24)]\n\
    T(q) : * -> [[[/(0)&(64)!(0.028) F(0.34*q)^(26) F(0.16*q),(2)~(0,0.72*q,0.36*q,1)/(90)~(0,0.72*q,0.36*q,1)][/(122)&(66)!(0.028) F(0.34*q)^(26) F(0.16*q),(2)~(0,0.72*q,0.36*q,1)/(90)~(0,0.72*q,0.36*q,1)][/(241)&(62)!(0.028) F(0.34*q)^(26) F(0.16*q),(2)~(0,0.72*q,0.36*q,1)/(90)~(0,0.72*q,0.36*q,1)]]]\n\
    Y -> [,(2)~(0,0.29,0.14,1)/(90)~(0,0.29,0.14,1)]";
