//! Acacia - the umbrella thorn (Vachellia tortilis) of the African savanna
//! (#2154), 5.3 m tall and 8 m wide.
//!
//! **The flat top.** A limb's length is the height it has to reach divided by the
//! cosine of its lean, so that all five end at one height, however far they
//! lean. There each spreads into plates `P`: boughs that fork flat, three times.
//! A side bough `O` halfway up makes a second, lower storey.
//!
//! **Leaves.** Twice-feathered and tiny: a Needle card of fifteen pairs of short
//! leaflets, standing up a little from the plate.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Acacia;

impl CatalogueEntry for Acacia {
    fn slug(&self) -> &'static str {
        "lsys_acacia"
    }
    fn name(&self) -> &'static str {
        "Acacia"
    }
    fn description(&self) -> &'static str {
        "Umbrella thorn - flat, layered plates of feathery leaves on wide-flung limbs, the savanna's tree."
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
    // 0 - the trunk and the limbs: a dark, rough bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(1.5),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.17, 0.13, 0.085]),
                color_dark: Fp3([0.05, 0.037, 0.024]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a feathered leaf.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 15,
                color_base: Fp3([0.03, 0.085, 0.02]),
                color_tip: Fp3([0.09, 0.16, 0.045]),
                color_shoot: Fp3([0.08, 0.07, 0.03]),
                needle_angle: Fp64(62.0),
                needle_length: Fp64(0.42),
                needle_width: Fp64(0.02),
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
        iterations: 5,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.0),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 5,
    }
}

/// The trunk, the limbs `M` of length `l` and lean `a`, and the flat boughs
/// `B`.
const SOURCE_CODE: &str = "\
    omega: !(0.42) F(0.2)!(0.32) F(0.7)&(5)!(0.29) F(0.8)^(9)[/(0)&(18) M(2.63,18)] [/(70)&(36) M(3.09,36)] [/(160)&(40) M(3.13,40)] [/(235)&(35) M(3.14,35)] [/(310)&(42) M(3.16,42)]\n\
    m1: M(l,a) -> $!(0.17) F(l*0.4)^(7) F(l*0.32)[+(50)&(4) O(l*0.3,a+3)]&(9)!(0.13) F(l*0.28) P(l,a-2)\n\
    o1: O(l,a) -> $!(0.09) F(l)[^(66-a) B(0.6,0,0.05)][+(75)^(60-a) B(0.55,0,0.05)]\n\
    p1: P(l,a) -> $[^(74-a) B(0.8,0,0.09)][+(80)^(70-a) B(0.74,0,0.08)][-(80)^(70-a) B(0.74,0,0.08)][+(165)^(40) B(0.55,1,0.06)]\n\
    b1: 0.5 : B(l,n,w) : n < 3 -> $!(w) F(l*0.5) L(1)&(3) F(l*0.5) L(-1)[+(30)^(5) B(l*0.82,n+1,w*0.62)][-(34) B(l*0.78,n+1,w*0.6)]\n\
    b2: 0.5 : B(l,n,w) : n < 3 -> $!(w) F(l*0.5) L(-1)^(3) F(l*0.5) L(1)[+(38) B(l*0.78,n+1,w*0.6)][-(26)&(4) B(l*0.82,n+1,w*0.62)]";

/// Three leaves at the end of a bough, two at every mark along it.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [$,(1)[&(16)~(0,0.62,0.56,1)][+(50)&(28)~(0,0.6,0.52,1)][-(50)&(24)~(0,0.6,0.52,1)]]\n\
    L(s) : * -> [$,(1)[+(60*s)&(30)~(0,0.6,0.52,1)][-(40*s)&(52)~(0,0.56,0.5,1)]]";
