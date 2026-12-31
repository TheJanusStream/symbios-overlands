//! Palm - the coconut palm (Cocos nucifera) of a tropical shore (#2154),
//! 9.6 m tall.
//!
//! **Trunk.** It leaves the ground at a lean and rights itself, as a palm on a
//! beach does, over a swollen foot. The rings are the scars of its old fronds: a
//! short, slightly wider piece of tube after every length.
//!
//! **Crown.** One terminal bud opens fronds at the golden angle, the youngest
//! upright and each older one lower, down to past level. A frond is a midrib that
//! bends more with each length, and its leaflets are Needle cards laid in a V to
//! either side of it, longest in the middle. Under the crown hang the nuts, and
//! four dead fronds along the trunk.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Palm;

impl CatalogueEntry for Palm {
    fn slug(&self) -> &'static str {
        "lsys_palm"
    }
    fn name(&self) -> &'static str {
        "Palm"
    }
    fn description(&self) -> &'static str {
        "Coconut palm - a leaning, ringed trunk, a crown of long feathered fronds, nuts and a skirt of dead leaves."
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
    // 0 - the trunk and the ribs: a pale brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(1.5),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.25, 0.19, 0.12]),
                color_dark: Fp3([0.09, 0.065, 0.04]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - the leaflets along a frond.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 10,
                color_base: Fp3([0.012, 0.075, 0.01]),
                color_tip: Fp3([0.05, 0.17, 0.02]),
                color_shoot: Fp3([0.05, 0.06, 0.02]),
                needle_angle: Fp64(60.0),
                needle_length: Fp64(0.5),
                needle_width: Fp64(0.03),
                length_taper: Fp64(0.0),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.012),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 2 - the leaflets at its tip, shorter toward the end.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 12,
                color_base: Fp3([0.016, 0.085, 0.012]),
                color_tip: Fp3([0.06, 0.18, 0.025]),
                color_shoot: Fp3([0.05, 0.06, 0.02]),
                needle_angle: Fp64(46.0),
                needle_length: Fp64(0.5),
                needle_width: Fp64(0.03),
                length_taper: Fp64(0.6),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.012),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 3 - the nuts.
    materials.insert(
        3,
        SovereignMaterialSettings {
            base_color: Fp3([0.16, 0.13, 0.03]),
            roughness: Fp(0.6),
            ..Default::default()
        },
    );
    // 4 - a dead frond's leaflets.
    materials.insert(
        4,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 9,
                color_base: Fp3([0.2, 0.125, 0.05]),
                color_tip: Fp3([0.3, 0.2, 0.09]),
                color_shoot: Fp3([0.16, 0.1, 0.05]),
                needle_angle: Fp64(38.0),
                needle_length: Fp64(0.5),
                needle_width: Fp64(0.024),
                length_taper: Fp64(0.0),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.012),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 5 - the tip of a dead frond.
    materials.insert(
        5,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 10,
                color_base: Fp3([0.2, 0.125, 0.05]),
                color_tip: Fp3([0.3, 0.2, 0.09]),
                color_shoot: Fp3([0.16, 0.1, 0.05]),
                needle_angle: Fp64(34.0),
                needle_length: Fp64(0.5),
                needle_width: Fp64(0.024),
                length_taper: Fp64(0.6),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.012),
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
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 6,
    }
}

/// The foot, the ringed trunk `T`, then the nuts and the dead fronds `N` and
/// the crown `C`, five turns of three or four fronds `D`.
const SOURCE_CODE: &str = "\
    #define s 0.36\n\
    omega: /(30)&(14)!(0.26) F(0.16)!(0.19) F(0.2)!(0.155) F(0.2) T(0)\n\
    t1: T(n) : n < 4 -> ^(1.6)!(0.15-n*0.003) F(s)!(0.166-n*0.003) F(0.035)!(0.146-n*0.003) F(s)!(0.163-n*0.003) F(0.035)!(0.143-n*0.003) F(s)!(0.16-n*0.003) F(0.035) T(n+1)\n\
    t2: T(n) : n >= 4 -> ^(1.6)!(0.138) F(s)!(0.154) F(0.035)!(0.134) F(s)!(0.151) F(0.035)!(0.131) F(s)!(0.148) F(0.035) N C(0)\n\
    n1: N -> [/(20)&(105) P][/(95)&(112) P][/(160)&(100) P][/(235)&(110) P][/(300)&(104) P][/(50)&(158) W(1)][/(145)&(164) W(0.9)][/(215)&(155) W(1.05)][/(330)&(166) W(0.95)]\n\
    c1: 0.6 : C(n) : n < 5 -> /(137.5)[&(12+n*22) D(0,5+n*2.2)]/(137.5)[&(18+n*22) D(0,5.5+n*2.2)]/(137.5)[&(24+n*22) D(0,6+n*2.2)]/(137.5)[&(28+n*22) D(0,6+n*2.2)] C(n+1)\n\
    c2: 0.4 : C(n) : n < 5 -> /(137.5)[&(15+n*22) D(0,6+n*2.2)]/(137.5)[&(22+n*22) D(0,5+n*2.2)]/(137.5)[&(27+n*22) D(0,6.5+n*2.2)] C(n+1)\n\
    d1: D(k,b) : k < 3 -> !(0.034-k*0.009) F(0.48)&(b) L(k) F(0.48)&(b) L(k+0.5) D(k+1,b*1.22)";

/// `L` lays the leaflets of a frond by how far out they are (`k`), `P` is a nut
/// on its stalk, `W` a dead frond.
const FINALIZATION_CODE: &str = "\
    L(k) : k < 0.4 -> [,(1)[\\(20)~(0,1.3,0.6,1)][/(20)~(0,1.3,0.6,1)]]\n\
    L(k) : k >= 0.4 & k < 1.8 -> [,(1)[\\(24)~(0,1.7,0.6,1)][/(24)~(0,1.7,0.6,1)]]\n\
    L(k) : k >= 1.8 & k < 2.4 -> [,(1)[\\(24)~(0,1.45,0.6,1)][/(24)~(0,1.45,0.6,1)]]\n\
    L(k) : k >= 2.4 -> [,(2)[\\(18)~(0,1.2,0.9,1)][/(18)~(0,1.2,0.9,1)]]\n\
    P -> [f(0.12)!(0.012) F(0.16),(3)&(35)!(0.03) F(0.03)!(0.125) F(0.1)!(0.13) F(0.1)!(0.02) F(0.1)]\n\
    W(q) : * -> [!(0.022) F(0.5*q)&(5),(4)[\\(30)~(0,0.9,0.85*q,1)][/(30)~(0,0.9,0.85*q,1)],(0) F(0.7*q),(5)[\\(24)~(0,0.8,0.8*q,1)][/(24)~(0,0.8,0.8*q,1)]]";
