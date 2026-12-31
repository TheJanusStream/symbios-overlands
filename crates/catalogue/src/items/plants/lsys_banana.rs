//! Banana (Musa) (#2158), 3.5 m tall: the great-leaved herb of a jungle's
//! clearings and of every garden near the equator.
//!
//! **Growth.** The bud `A` opens a leaf `L` a step. A leaf is as old as the steps
//! since: it is born upright, leans out and grows as it ages, hangs brown for two
//! steps and is dropped, so the crown is always the last seven. The stem is what
//! the sheaths of the fallen ones leave, and only that part `S` is long.
//!
//! **Leaves** are blades: a leaf two metres long that arches over and is folded
//! along its midrib is a thing no flat card can be.
//!
//! **Fruit.** After its last leaf the bud bends over and hangs down, with four
//! hands of fruit `G` that turn up, and the red bud under them.

use std::collections::HashMap;

use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PropMeshType, SovereignMaterialSettings};
use crate::{CatalogueEntry, StructureRole};

pub struct Banana;

impl CatalogueEntry for Banana {
    fn slug(&self) -> &'static str {
        "lsys_banana"
    }
    fn name(&self) -> &'static str {
        "Banana"
    }
    fn description(&self) -> &'static str {
        "A stout green stem of leaf sheaths, a crown of great arching leaves, a bunch of fruit and two young shoots at its foot."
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
    // 0 - the stem and the fruit, coloured by the rules.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.7),
            ..Default::default()
        },
    );
    // 1 - a green leaf.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([0.2, 0.46, 0.07]),
            roughness: Fp(0.45),
            ..Default::default()
        },
    );
    // 2 - a leaf gone brown.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([0.36, 0.24, 0.1]),
            roughness: Fp(0.9),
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
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf), (1, PropMeshType::Blade)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 8,
    }
}

/// Two shoots `D` that wait before they grow, and the plant itself: leaf after
/// leaf, and the bent stalk with the fruit at the end.
const SOURCE_CODE: &str = "\
    omega: [/(70)&(90)f(0.42)^(94) D(3,0.62)][/(215)&(90)f(0.36)^(97) D(5,0.5)]'(0.34,0.36,0.13)!(0.25)f(0) F(0.12) A(0,1)\n\
    a1: 0.5 : A(k,s) : k < 10 -> [/(151*k) L(0,s)] S(0,s) A(k+1,s)\n\
    a3: 0.5 : A(k,s) : k < 10 -> [/(151*k+26)&(3) L(0,s*1.07)] S(0,s*0.97)&(1.2) A(k+1,s)\n\
    a2: A(k,s) : k >= 10 -> /(20)&(30)'(0.30,0.36,0.10)!(0.07) F(0.3)&(56) F(0.28)&(38) F(0.2)&(26) F(0.12) G(1,0) F(0.13) G(0.96,28) F(0.13) G(0.86,5) F(0.12) G(0.72,33) F(0.2)'(0.30,0.04,0.07)!(0.05)f(0)!(0.13) F(0.05)!(0.12) F(0.08)!(0.02) F(0.12)\n\
    l1: L(p,s) -> L(p+1,s)\n\
    s1: S(p,s) -> S(p+1,s)\n\
    d1: D(t,s) : t > 0 -> D(t-1,s)\n\
    d2: D(t,s) : t <= 0 -> '(0.36,0.42,0.14)!(0.24*s)f(0) F(0.1) A(0,s)";

/// `G` is a hand of six fruit, `L` a leaf by its age, `S` the stem below it.
const FINALIZATION_CODE: &str = "\
    A(k,s) : * -> \n\
    D(t,s) : * -> \n\
    G(q,r) : * -> [[/(r)'(0.62,0.60,0.10)[/(0)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)][/(60)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)][/(120)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)][/(180)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)][/(240)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)][/(300)&(62)!(0.02)f(0.02)!(0.042*q) F(0.05*q)&(26)!(0.044*q) F(0.07*q)&(26)!(0.03*q) F(0.06*q)]]]\n\
    L(p,s) : p < 1 -> [!(0.05*s)f(0),(1)~(1,0.09*s,1.15*s,0.1)]\n\
    L(p,s) : p >= 1 & p < 8 -> [&(3+p*8.5)!(0.06*s) F(0.26*s),(1)~(1,s*min(0.66,0.28+0.10*p),s*min(2.15,1.35+0.22*p),s*(0.2+0.17*p))]\n\
    L(p,s) : p >= 8 & p < 10 -> [&(64+p*4)!(0.04*s) F(0.2*s)&(40),(2)~(1,0.30*s,1.4*s,0.8*s)]\n\
    L(p,s) : p >= 10 ->\n\
    S(p,s) : * -> '(0.36+0.012*p,0.40-0.008*p,0.14-0.002*p)!(s*(0.13+0.0095*p))F(s*(0.05+0.95*min(1,max(0,p-8))*0.8))";
