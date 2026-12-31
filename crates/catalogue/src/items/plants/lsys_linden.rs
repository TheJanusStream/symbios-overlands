//! Linden (Tilia cordata) (#2155), the lime of streets and village greens: a
//! straight trunk through an egg-shaped head, 12.4 m tall.
//!
//! **Slug.** `lsys_ternary_props`: a tree forking in three, after a figure of the
//! Algorithmic Beauty of Plants, stood here first, and was no species. The seeded
//! broadleaf woods and Berlin's streets name it, so the slug stays.
//!
//! **Outline.** The leader `A` carries whorls of three limbs, turned from whorl to
//! whorl. How long a limb is and how far it leans are read from the whorl's place
//! on the leader, so the head is widest a third of the way up and closes over the
//! top. That is positional information: the shape is said once, for the tree,
//! and no branch has to know of another. A limb's second fork stands across its
//! first, which fills the head between the whorls, and the leader wears leaves
//! of its own.

use std::collections::HashMap;

use crate::items::plants::variant::{PlantVariant, tint_bark, tint_twig};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Linden;

impl CatalogueEntry for Linden {
    fn slug(&self) -> &'static str {
        "lsys_ternary_props"
    }
    fn name(&self) -> &'static str {
        "Linden"
    }
    fn description(&self) -> &'static str {
        "A street and village linden - an egg-shaped, leafy head on a straight trunk."
    }
    fn role(&self) -> StructureRole {
        StructureRole::Plant
    }
    fn variants(&self) -> &'static [PlantVariant] {
        VARIANTS
    }
    fn build(&self, _local_did: &str) -> Generator {
        Generator::from_kind(build_kind())
    }
}

static VARIANTS: &[PlantVariant] = &[
    PlantVariant {
        name: "autumn",
        label: "Autumn (clear yellow)",
        apply: |m| {
            // A linden turns yellow, and not red.
            tint_twig(
                m,
                1,
                [1.0, 1.0, 1.0],
                [0.42, 0.27, 0.02],
                [0.62, 0.4, 0.045],
            );
        },
    },
    PlantVariant {
        name: "dry",
        label: "Dry-season olive",
        apply: |m| {
            // The same broadleaf short of water: olive leaves over a paler bark.
            tint_twig(
                m,
                1,
                [1.0, 1.0, 1.0],
                [0.09, 0.105, 0.028],
                [0.17, 0.18, 0.06],
            );
            tint_bark(
                m,
                0,
                [1.0, 1.0, 1.0],
                [0.27, 0.22, 0.15],
                [0.09, 0.068, 0.045],
            );
        },
    },
    PlantVariant {
        name: "deep_jungle",
        label: "Deep jungle green",
        apply: |m| {
            // Leaves of the shade: darker and bluer than a park's.
            tint_twig(
                m,
                1,
                [1.0, 1.0, 1.0],
                [0.008, 0.062, 0.011],
                [0.02, 0.11, 0.022],
            );
        },
    },
];

fn build_kind() -> GeneratorKind {
    let mut materials = HashMap::new();
    // 0 - the trunk: a grey, finely furrowed bark.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.17, 0.145, 0.11]),
                color_dark: Fp3([0.05, 0.04, 0.03]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of small heart-shaped leaves.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.022, 0.11, 0.012]),
                    color_edge: Fp3([0.05, 0.18, 0.024]),
                    serration_strength: Fp64(0.12),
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
                leaf_angle: Fp64(1.8),
                leaf_scale: Fp64(0.3),
                stem_curve: Fp64(0.01),
                ..Default::default()
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 8,
        seed: 3,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.03),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The trunk, the leader `A` and its whorls, then a limb's forks `B`.
const SOURCE_CODE: &str = "\
    #define r 0.8\n\
    omega: ;(0.6)!(0.54) F(0.25)!(0.37) F(0.55)!(0.32) F(1.0) A(0)\n\
    a1: A(k) : k < 6 -> !(0.3-k*0.040) F(0.45)[/(47*k+0)&(62-k*7) B(1.85-(k-1.4)*(k-1.4)*0.075,0,0.12-k*0.01)] C(k) F(0.45)[/(47*k+124)&(58-k*7) B(1.81-(k-1.4)*(k-1.4)*0.075,0,0.12-k*0.01)] F(0.45)[/(47*k+238)&(54-k*7) B(1.75-(k-1.4)*(k-1.4)*0.075,0,0.11-k*0.01)] C(k) /(20)&(1.5) A(k+1)\n\
    b1: 0.55 : B(l,n,w) : n < 2 -> $/(90*n)!(w) F(l*0.5) K(n)^(3) F(l*0.5)[+(42)^(10) B(l*r,n+1,w*0.6)][-(38)&(4) B(l*r,n+1,w*0.6)]/(90) B(l*0.84,n+1,w*0.66)\n\
    b2: 0.45 : B(l,n,w) : n < 2 -> /(60)$!(w) F(l*0.45) K(n)^(3) F(l*0.5)[+(46)&(6) B(l*r,n+1,w*0.6)][-(38)^(10) B(l*r,n+1,w*0.6)]&(6) B(l*0.76,n+1,w*0.6)";

/// A tuft of eight twigs at every tip, five or two at the marks on older and on
/// the oldest wood, and three at a mark on the leader (`C`).
const FINALIZATION_CODE: &str = "\
    A(k) : * -> [!(0.05) F(0.5) [,(1)[&(14)~(0,1.24,1.02,1)]/(40)/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(40)/(120)[&(98)~(0,1.24,1.02,1)]/(120)[&(98)~(0,1.24,1.02,1)]/(120)[&(98)~(0,1.24,1.02,1)]]]\n\
    B(l,n,w) : * -> [!(0.014) F(l*0.35) [,(1)[&(14)~(0,1.24,1.02,1)]/(40)/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(90)[&(56)~(0,1.24,1.02,1)]/(40)/(120)[&(98)~(0,1.24,1.02,1)]/(120)[&(98)~(0,1.24,1.02,1)]/(120)[&(98)~(0,1.24,1.02,1)]]]\n\
    C(k) : k > 0 -> [,(1)/(47*k)[&(62)~(0,1.2,1,1)]/(120)[&(62)~(0,1.2,1,1)]/(120)[&(62)~(0,1.2,1,1)]]\n\
    C(k) : k < 1 -> \n\
    K(n) : n >= 1 -> [[,(1)/(40)/(120)[&(66)~(0,1.20,1.00,1)]/(120)[&(66)~(0,1.20,1.00,1)]/(120)[&(66)~(0,1.20,1.00,1)]/(40)/(180)[&(100)~(0,1.20,1.00,1)]/(180)[&(100)~(0,1.20,1.00,1)]]]\n\
    K(n) : n < 1 -> [[,(1)/(40)/(180)[&(60)~(0,1.10,0.95,1)]/(180)[&(60)~(0,1.10,0.95,1)]]]";
