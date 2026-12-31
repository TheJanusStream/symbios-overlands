//! Coneflower (Echinacea purpurea) (#2155) - a clump-forming prairie perennial:
//! a basal rosette of long leaves, and upright stems with alternate leaves and
//! one flower head each, 0.6 m tall. Pink by default; [`VARIANTS`] re-skin it
//! gold (rudbeckia) or white.
//!
//! **Growth.** The crown `C(n)` is the whole plant's clock. Its first two steps
//! are the rosette; after that each step bolts a flowering stem, or rests and
//! puts out one more leaf. A stem `S(k)` grows one internode a step with a leaf
//! at its node, and heads (`H`) from the sixth on, so the heads stand at
//! different heights; a third of the time a side stem `P` breaks below the head
//! and carries a smaller one.
//!
//! **Heads.** What names the flower is its cone: a small dome of tube, rust-red.
//! Eight petals on cards of their own hang back from under it.

use std::collections::HashMap;

use crate::items::plants::variant::PlantVariant;
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignLeafConfig,
    SovereignMaterialSettings, SovereignPetalConfig, SovereignTextureConfig,
};
use crate::{CatalogueEntry, StructureRole};

pub struct Coneflower;

impl CatalogueEntry for Coneflower {
    fn slug(&self) -> &'static str {
        "lsys_coneflower"
    }
    fn name(&self) -> &'static str {
        "Coneflower"
    }
    fn description(&self) -> &'static str {
        "Clump of upright stems over a rosette of leaves, each with a domed cone and petals that hang back."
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
        name: "gold",
        label: "Gold (rudbeckia)",
        apply: |m| {
            // Black-eyed Susan: golden petals round a dark brown cone.
            tint_flower_head(
                m,
                [[0.85, 0.42, 0.01], [0.9, 0.55, 0.03], [0.6, 0.18, 0.005]],
                [0.045, 0.018, 0.008],
            );
        },
    },
    PlantVariant {
        name: "white",
        label: "White",
        apply: |m| {
            // The white echinacea: petals tinged green at the throat.
            tint_flower_head(
                m,
                [[0.78, 0.78, 0.7], [0.88, 0.88, 0.82], [0.5, 0.58, 0.32]],
                [0.42, 0.2, 0.02],
            );
        },
    },
];

/// Re-colour the flower heads: the petals of slot 3 - their base, edge and
/// throat - and the cone of slot 4.
fn tint_flower_head(
    materials: &mut HashMap<u16, SovereignMaterialSettings>,
    [petal, edge, throat]: [[f32; 3]; 3],
    cone: [f32; 3],
) {
    if let Some(m) = materials.get_mut(&3)
        && let SovereignTextureConfig::Petal(sprite) = &mut m.texture
    {
        sprite.color_base = Fp3(petal);
        sprite.color_edge = Fp3(edge);
        sprite.color_throat = Fp3(throat);
    }
    if let Some(m) = materials.get_mut(&4) {
        m.base_color = Fp3(cone);
    }
}

fn build_kind() -> GeneratorKind {
    let mut materials = HashMap::new();
    // 0 - the stems.
    materials.insert(
        0,
        SovereignMaterialSettings {
            base_color: Fp3([0.045, 0.11, 0.02]),
            roughness: Fp(0.8),
            ..Default::default()
        },
    );
    // 2 - a long, narrow leaf.
    materials.insert(
        2,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.85),
            texture: SovereignTextureConfig::Leaf(SovereignLeafConfig {
                color_base: Fp3([0.02, 0.09, 0.012]),
                color_edge: Fp3([0.05, 0.15, 0.024]),
                serration_strength: Fp64(0.12),
                lobe_depth: Fp64(0.0),
                petiole_length: Fp64(0.06),
                venule_strength: Fp64(0.1),
                midrib_width: Fp64(0.08),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 3 - one petal.
    materials.insert(
        3,
        SovereignMaterialSettings {
            base_color: Fp3([1.0, 1.0, 1.0]),
            roughness: Fp(0.85),
            texture: SovereignTextureConfig::Petal(SovereignPetalConfig {
                color_base: Fp3([0.72, 0.13, 0.42]),
                color_edge: Fp3([0.8, 0.24, 0.52]),
                color_throat: Fp3([0.42, 0.05, 0.2]),
                length: Fp64(0.98),
                width: Fp64(0.72),
                peak: Fp64(0.6),
                tip_notch: Fp64(0.06),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    // 4 - the cone.
    materials.insert(
        4,
        SovereignMaterialSettings {
            base_color: Fp3([0.34, 0.075, 0.012]),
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
        elasticity: Fp(0.05),
        tropism: Some(Fp3([0.0, -1.0, 0.0])),
        materials,
        prop_mappings: HashMap::from([(0, PropMeshType::Leaf)]),
        prop_scale: Fp(1.0),
        mesh_resolution: 7,
    }
}

/// The rosette and the stems of the crown `C`, a stem `S` and its side stem
/// `P`.
const SOURCE_CODE: &str = "\
    #define il 0.085\n\
    omega: !(0.004) R/(137.5) R/(137.5) R/(137.5) C(1)\n\
    c1: C(n) : n < 2 -> R/(137.5) R/(137.5) R/(137.5) C(n+1)\n\
    c2: 0.85 : C(n) : n >= 2 & n < 8 -> [&(8+n*3) S(0)]/(137.5) C(n+1)\n\
    c3: 0.15 : C(n) : n >= 2 & n < 8 -> R/(137.5) C(n+1)\n\
    s1: S(k) : k < 6 -> !(0.0065) F(il) L/(137.5) S(k+1)\n\
    s2: 0.4 : S(k) : k >= 6 -> H(1)\n\
    s3: 0.35 : S(k) : k >= 6 -> [&(38) P(0)]/(180) F(il) H(1)\n\
    s4: 0.25 : S(k) : k >= 6 & k < 9 -> !(0.0065) F(il) L/(137.5) S(k+1)\n\
    p1: P(k) : k < 2 -> !(0.005) F(il*0.8) P(k+1)\n\
    p2: P(k) : k >= 2 -> H(0.8)";

/// `R` is a leaf of the rosette, `L` one on a stem, `H` a flower head: the
/// petals, then the cone.
const FINALIZATION_CODE: &str = "\
    R -> [,(2)[&(58)~(0,0.13,0.3,1)]]\n\
    L -> [,(2)[&(50)~(0,0.1,0.17,1)]]\n\
    H(q) : * -> [,(3) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]/(45) [&(116)f(0.008)~(0,0.11*q,0.1*q,1)]]f(-0.004),(4)!(0.027*q) F(0.012*q)!(0.025*q) F(0.014*q)!(0.014*q) F(0.01*q)!(0.001) F(0.002)\n\
    S(k) : * -> [,(2)~(0,0.06,0.1,1)]\n\
    P(k) : * -> [,(2)~(0,0.05,0.08,1)]\n\
    C(n) : * -> ";
