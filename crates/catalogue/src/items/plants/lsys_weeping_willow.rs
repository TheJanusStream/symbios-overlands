//! Weeping willow (Salix babylonica) (#2154), 8.4 m tall and as wide.
//!
//! **Slug.** `lsys_ternary_gravity`, from the figure of the Algorithmic Beauty of
//! Plants that stood here first (a tree forking in three that gravity bends).
//! Every placed copy names it, so it stays.
//!
//! **Wood.** Three limbs and a leader leave a trunk of 2 m steeply; their boughs
//! `B` fork flat and sink outward, which rounds the head.
//!
//! **Whips.** Gravity is not left to do it: tropism is one number for the whole
//! plant, and what bends a whip straight down folds the limbs up too. A whip `U`
//! is drawn by its leaves alone, card after card, and pitches down by a share
//! of what is left until it hangs. Each card is turned a quarter against the one
//! before it, so a whip has a body from every side. A whip that rests a step
//! (`u2`) ends sooner, and the curtain's hem is uneven.
//!
//! After `$` the turtle's `^` pitches toward the ground and `&` away from it.

use std::collections::HashMap;

use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct WeepingWillow;

impl CatalogueEntry for WeepingWillow {
    fn slug(&self) -> &'static str {
        "lsys_ternary_gravity"
    }
    fn name(&self) -> &'static str {
        "Weeping Willow"
    }
    fn description(&self) -> &'static str {
        "A round head on a short trunk, from which leafy whips hang to the ground like a curtain."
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
    // 0 - the trunk and the boughs: a furrowed brown bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(1.6),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.2, 0.16, 0.1]),
                color_dark: Fp3([0.055, 0.042, 0.026]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a piece of whip: long narrow leaves that point along it.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.9),
            texture: SovereignTextureConfig::Needle(SovereignNeedleConfig {
                pair_count: 12,
                color_base: Fp3([0.05, 0.15, 0.025]),
                color_tip: Fp3([0.13, 0.26, 0.06]),
                color_shoot: Fp3([0.05, 0.06, 0.02]),
                needle_angle: Fp64(30.0),
                needle_length: Fp64(0.4),
                needle_width: Fp64(0.026),
                length_taper: Fp64(0.0),
                shoot_length: Fp64(0.98),
                shoot_width: Fp64(0.006),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 9,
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

/// The trunk, its limbs `M`, the boughs `B`, and the whips `U` that start at
/// every `V` along them.
const SOURCE_CODE: &str = "\
    omega: !(0.66) F(0.25)!(0.46) F(0.55)!(0.4) F(1.3)/(20)[&(24) M(1.35,2)]/(118)[&(30) M(1.2,2)]/(125)[&(20) M(1.6,2)]/(60)[&(5) M(1.95,2)]\n\
    m1: M(q,u) -> !(0.2*q) F(1.15*q)[/(200)&(46) B(0.1,1)]/(75)&(8) F(1.05*q)[&(28)/(60) B(0.15,0)][^(26)/(150) B(0.15,0)]\n\
    b1: 0.5 : B(w,n) : n < 3 -> $!(w) F(0.55) V(1) W^(5) F(0.45) V(-1) W[+(36)^(12) B(w*0.66,n+1)][-(32)^(18) B(w*0.66,n+1)]\n\
    b2: 0.5 : B(w,n) : n < 3 -> $!(w) F(0.5) V(-1) W^(8) F(0.5) V(1) W[+(28)^(18) B(w*0.66,n+1)][-(40)^(10) B(w*0.66,n+1)]\n\
    b3: B(w,n) : n >= 3 -> $!(0.03) F(0.2)[+(50) U(0,40)][-(50) U(0,44)] U(0,36)\n\
    v1: 0.45 : V(s) -> [+(68*s)^(14) U(0,42)]\n\
    v2: 0.3 : V(s) -> [+(88*s)^(30) U(1,36)]\n\
    v3: 0.25 : V(s) -> \n\
    u1: 0.68 : U(k,a) : k < 8 -> $^(a)f(0.36+min(k,2)*0.12) L(k)$^(a*0.6)f(0.42+min(k,1)*0.12) L(k+1) U(k+2,a*0.36)\n\
    u2: 0.32 : U(k,a) : k < 8 -> $^(a)f(0.36+min(k,2)*0.12) L(k) U(k+2,a*0.6)";

/// `L` is one card of a whip, `W` the leaves along the top of a bough.
const FINALIZATION_CODE: &str = "\
    U(k,a) : * -> [,(1)[/(80*k)~(0,0.56,0.66,1)]]\n\
    L(k) : * -> [,(1)[/(80*k)~(0,0.66,0.8,1)]]\n\
    W -> [$,(1)[+(70)^(10)~(0,0.7,0.8,1)][-(80)^(14)~(0,0.7,0.8,1)][+(20)&(24)~(0,0.6,0.6,1)]]";
