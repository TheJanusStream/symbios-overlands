//! Maple - the Norway maple (Acer platanoides) (#2155), 8.8 m tall and wider
//! than it is tall.
//!
//! **Outline.** Seven limbs leave a short bole at every lean, each as long as an
//! ellipsoid of 6.2 by 4.5 m is far in its direction: a round head on a short
//! trunk.
//!
//! **Growth.** A maple's buds are opposite, so a bough goes on and sends out a
//! pair, and the next pair stands across the last. Two forks for the head, the
//! third for its leaves.

use std::collections::HashMap;

use crate::items::plants::variant::{PlantVariant, tint_twig};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBarkConfig,
    SovereignLeafConfig, SovereignMaterialSettings, SovereignTextureConfig, SovereignTwigConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Maple;

impl CatalogueEntry for Maple {
    fn slug(&self) -> &'static str {
        "lsys_maple"
    }
    fn name(&self) -> &'static str {
        "Maple"
    }
    fn description(&self) -> &'static str {
        "A Norway maple - a broad, round head of lobed leaves that turns gold and red."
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
        label: "Autumn (gold and orange)",
        apply: |m| {
            // A Norway maple's own autumn.
            tint_twig(
                m,
                1,
                [1.0, 1.0, 1.0],
                [0.55, 0.2, 0.008],
                [0.75, 0.36, 0.02],
            );
        },
    },
    PlantVariant {
        name: "crimson",
        label: "Autumn (crimson)",
        apply: |m| {
            // The red maple's.
            tint_twig(
                m,
                1,
                [1.0, 1.0, 1.0],
                [0.33, 0.022, 0.012],
                [0.52, 0.06, 0.02],
            );
        },
    },
];

fn build_kind() -> GeneratorKind {
    let mut materials = HashMap::new();
    // 0 - the trunk: a dark grey bark in narrow ridges.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.95),
            uv_scale: Fp(0.9),
            texture: SovereignTextureConfig::Bark(SovereignBarkConfig {
                color_light: Fp3([0.15, 0.125, 0.1]),
                color_dark: Fp3([0.045, 0.036, 0.028]),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 1 - a twig of lobed, pointed leaves in pairs.
    materials.insert(
        1,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(1.0),
            texture: SovereignTextureConfig::Twig(SovereignTwigConfig {
                leaf: SovereignLeafConfig {
                    color_base: Fp3([0.024, 0.11, 0.012]),
                    color_edge: Fp3([0.055, 0.19, 0.024]),
                    serration_strength: Fp64(0.2),
                    vein_angle: Fp64(2.0),
                    micro_detail: Fp64(0.2),
                    normal_strength: Fp(0.3),
                    lobe_count: Fp64(2.0),
                    lobe_depth: Fp64(0.62),
                    lobe_sharpness: Fp64(1.3),
                    petiole_length: Fp64(0.1),
                    petiole_width: Fp64(0.02),
                    midrib_width: Fp64(0.05),
                    vein_count: Fp64(7.0),
                    venule_strength: Fp64(0.1),
                    ..Default::default()
                },
                stem_color: Fp3([0.11, 0.07, 0.03]),
                stem_half_width: Fp64(0.008),
                leaf_pairs: 5,
                leaf_angle: Fp64(1.75),
                leaf_scale: Fp64(0.44),
                stem_curve: Fp64(0.01),
                sympodial: false,
            }),
            ..Default::default()
        },
    );

    GeneratorKind::LSystem {
        source_code: SOURCE_CODE.to_string(),
        finalization_code: FINALIZATION_CODE.to_string(),
        iterations: 3,
        seed: 1,
        angle: Fp(30.0),
        step: Fp(1.0),
        width: Fp(0.1),
        elasticity: Fp(0.02),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Twig)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 4,
    }
}

/// The bole and its limbs, then the fork with its pair in the plane of the
/// bough (`b1`) and the one that turned first (`b2`).
const SOURCE_CODE: &str = "\
    omega: ;(0.6)!(0.5) F(0.25)!(0.34) F(0.6)!(0.29) F(1.2)&(3) F(0.6)[/(0)&(5) B(2.06,0,0.15)][/(30)&(30) B(1.87,0,0.15)][/(150)&(34) B(1.83,0,0.15)][/(270)&(32) B(1.85,0,0.15)][/(85)&(60) B(1.60,0,0.12)][/(205)&(64) B(1.57,0,0.12)][/(325)&(62) B(1.58,0,0.12)]\n\
    b1: 0.55 : B(l,n,w) : n < 3 -> $!(w) F(l*0.55) K(n)^(3) F(l*0.5)[+(40)^(8) B(l*0.8,n+1,w*0.6)][-(40)&(6) B(l*0.8,n+1,w*0.6)]/(90) B(l*0.84,n+1,w*0.66)\n\
    b2: 0.45 : B(l,n,w) : n < 3 -> /(65)$!(w) F(l*0.5) K(n)^(3) F(l*0.5)[+(44)&(8) B(l*0.8,n+1,w*0.6)][-(36)^(10) B(l*0.82,n+1,w*0.6)] B(l*0.72,n+1,w*0.6)";

/// Six twigs round every tip and three round the fork before it.
const FINALIZATION_CODE: &str = "\
    B(l,n,w) : * -> [!(0.014) F(l*0.4) [,(1)[&(14)~(0,1.10,0.95,1)]/(40)/(120)[&(54)~(0,1.10,0.95,1)]/(120)[&(54)~(0,1.10,0.95,1)]/(120)[&(54)~(0,1.10,0.95,1)]/(40)/(180)[&(90)~(0,1.10,0.95,1)]/(180)[&(90)~(0,1.10,0.95,1)]]]\n\
    K(n) : n >= 1 -> [[,(1)/(40)/(120)[&(62)~(0,1.05,0.92,1)]/(120)[&(62)~(0,1.05,0.92,1)]/(120)[&(62)~(0,1.05,0.92,1)]]]\n\
    K(n) : n < 1 -> ";
