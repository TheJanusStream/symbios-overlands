//! What grows in the set (#972): real species, each with a form of its own,
//! and [`Garden`], which plants them.
//!
//! A garden is one L-system. Its rules are the species' own, from
//! `garden.lsys`; its axiom is the list of what stands where. The game bakes
//! every leaf, stem and fruit of it into one mesh per texture, so a border of
//! twenty plants is drawn in the eight or nine calls its species need, and a
//! record keeps it in a few kilobytes. It also bends in the wind.
//!
//! **Leaves are cards**: a frond's pinna, a bean's leaf, a daisy. **Stems,
//! strings, pods and fruit are tubes** with their colour in the vertices, all
//! in slot 0. The textures of a leaf and of a broad leaf hang from the top of
//! their card, so `D` lays the card the other way round; `C` lays it from its
//! foot and `O` round its middle, all in metres.
//!
//! **A leaf that bends is a blade** (#2157), `B(w,h,d)`: maize, chard, a head
//! of lettuce and a sunflower's leaves arch over and are folded along the
//! midrib, in a plain colour, for their outline is their mesh
//! ([`PropMeshType::Blade`]).
//!
//! Every species rolls its habit - how a frond arches, which node of a bean
//! flowers - from the garden's seed, so no two plants of a bed are alike.

use std::collections::{BTreeSet, HashMap};

use crate::items::util::{finish, id_quat, jitter, number, numbers, prim, textured};
use crate::pds::{
    Fp, Fp3, Fp64, Generator, GeneratorKind, PropMeshType, SovereignBroadleafConfig,
    SovereignFlowerConfig, SovereignFrondConfig, SovereignGrassTuftConfig, SovereignLeafConfig,
    SovereignMaterialSettings, SovereignNeedleConfig, SovereignPetalConfig, SovereignReedConfig,
    SovereignTextureConfig, SovereignTwigConfig,
};

/// The species' rules, a section each under `== name`.
const RULES: &str = include_str!("garden.lsys");

/// A plant and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::items) enum Plant {
    /// A rosette of arching fronds 0.8 m long at 1.
    Fern(f32),
    /// A tree fern: its bare stem in metres, and its crown at a fern's size.
    TreeFern(f32, f32),
    /// Runner beans up a pole of so many metres, in flower and pod.
    Bean(f32),
    /// Its height in metres; its head looks to the front of its turn.
    Sunflower(f32),
    /// So many nodes of 8 cm on its longest shoot, which runs to the front
    /// and hangs over an edge.
    Nasturtium(f32),
    /// Red, yellow or pink stalks, 0.5 m high at 1.
    Chard(f32),
    /// A head 0.45 m across at 1.
    Lettuce(f32),
    /// 0.45 m high at 1.
    Lavender(f32),
    /// On a stake, its height in metres.
    Tomato(f32),
    /// A tuft of meadow, with a daisy, a poppy or a cornflower in it or not.
    Tuft(f32),
    /// Two or three racemes that hang from a rib, with their leaves.
    Wisteria,
    /// Reed mace, its height in metres.
    Reed(f32),
    /// Pads on the water, 0.55 m across at 1, and a flower or not.
    Lily(f32),
    /// A lemon tree, its height in metres.
    Lemon(f32),
    /// A spray of leaves with coral flowers, 0.4 m across at 1.
    Rose(f32),
    /// A shoot over an edge to the front that hangs, 0.19 m to a node.
    Ivy(f32),
    /// A spire of coral flowers, its height in metres.
    Hollyhock(f32),
    /// Vines on the ground, 0.3 m to a node, and their pumpkins.
    Pumpkin(f32),
    /// One ripe pumpkin with its stem, its width in metres, on whatever it
    /// stands on.
    Gourd(f32),
    /// One picked apple, its width in metres.
    Apple(f32),
    /// An apple tree in fruit, its height in metres.
    AppleTree(f32),
    /// A clump of ripe wheat, its height in metres.
    Wheat(f32),
    /// A dry maize stalk with its cobs, its height in metres.
    Maize(f32),
    Butterfly(f32),
    Bee(f32),
}

impl Plant {
    /// Its module, with its sizes, and the sections it is written in.
    fn written(self) -> (String, &'static [&'static str]) {
        let (name, sizes, sections): (&str, &[f32], &'static [&'static str]) = match self {
            Plant::Fern(s) => ("Fern", &[s], &["fern"]),
            Plant::TreeFern(h, s) => ("Tree", &[h, s], &["fern", "treefern"]),
            Plant::Bean(h) => ("Bean", &[h], &["bean"]),
            Plant::Sunflower(h) => ("Sun", &[h], &["sunflower"]),
            Plant::Nasturtium(n) => ("Nas", &[n], &["nasturtium"]),
            Plant::Chard(s) => ("Chard", &[s], &["chard"]),
            Plant::Lettuce(s) => ("Let", &[s], &["lettuce"]),
            Plant::Lavender(s) => ("Lav", &[s], &["lavender"]),
            Plant::Tomato(h) => ("Tom", &[h], &["tomato"]),
            Plant::Tuft(s) => ("Tuft", &[s], &["grass"]),
            Plant::Wisteria => ("Wis", &[1.0], &["wisteria"]),
            Plant::Reed(h) => ("Reed", &[h], &["reed"]),
            Plant::Lily(s) => ("Lily", &[s], &["lily"]),
            Plant::Lemon(h) => ("Lem", &[h], &["lemon"]),
            Plant::Rose(s) => ("Ros", &[s], &["rose"]),
            Plant::Ivy(n) => ("Ivy", &[n], &["ivy"]),
            Plant::Hollyhock(h) => ("Hol", &[h], &["hollyhock"]),
            Plant::Pumpkin(n) => ("Pump", &[n], &["pumpkin"]),
            Plant::Gourd(s) => ("Gourd", &[s], &["gourd"]),
            Plant::Apple(s) => ("Apple", &[s], &["apple"]),
            Plant::AppleTree(h) => ("Apt", &[h], &["apple", "appletree"]),
            Plant::Wheat(h) => ("Wheat", &[h], &["wheat"]),
            Plant::Maize(h) => ("Maize", &[h], &["wheat", "maize"]),
            Plant::Butterfly(s) => ("Fly", &[s], &["butterfly"]),
            Plant::Bee(s) => ("Bee", &[s], &["bee"]),
        };
        (format!("{name}({})", numbers(sizes)), sections)
    }
}

/// Plants, each at its place in the piece they grow on.
#[derive(Clone)]
pub(in crate::items) struct Garden {
    seed: u64,
    planted: String,
    sections: BTreeSet<&'static str>,
    sides: u32,
}

impl Garden {
    /// An empty bed. Another seed grows another bed of the same plants.
    pub(in crate::items) fn new(seed: u64) -> Self {
        Self {
            seed,
            planted: String::new(),
            sections: BTreeSet::new(),
            sides: 5,
        }
    }

    /// Stems and fruit of `sides` sides instead of five: a bed one looks at
    /// from close by.
    pub(in crate::items) fn sides(mut self, sides: u32) -> Self {
        self.sides = sides;
        self
    }

    /// `plant` at `at`, its front turned from -Z by `turn` degrees toward +X.
    pub(in crate::items) fn with(self, plant: Plant, at: [f32; 3], turn: f32) -> Self {
        self.leaning(plant, at, turn, 0.0)
    }

    /// The same, leaned by `lean` degrees toward its front.
    pub(in crate::items) fn leaning(
        mut self,
        plant: Plant,
        [x, y, z]: [f32; 3],
        turn: f32,
        lean: f32,
    ) -> Self {
        let (module, sections) = plant.written();
        self.sections.extend(sections);
        let lean = if lean == 0.0 {
            String::new()
        } else {
            format!("^({})", number(lean))
        };
        self.planted += &format!(
            "[P({})/({}){lean}{module}]",
            numbers(&[x, y, z]),
            number(turn)
        );
        self
    }

    /// Every plant of `these`, with its place and its turn.
    pub(in crate::items) fn all(
        self,
        these: impl IntoIterator<Item = (Plant, [f32; 3], f32)>,
    ) -> Self {
        these
            .into_iter()
            .fold(self, |bed, (plant, at, turn)| bed.with(plant, at, turn))
    }

    /// A meadow: `n` tufts strewn evenly between `x` and `z`, `size` from the
    /// least to the tallest, each on the ground that `height` tells - and none
    /// where it tells none.
    pub(in crate::items) fn meadow(
        mut self,
        n: usize,
        [x, z]: [[f32; 2]; 2],
        size: [f32; 2],
        height: impl Fn(f32, f32) -> Option<f32>,
    ) -> Self {
        // Halton's sequence: strewn, yet never two on one spot.
        let strewn = |mut i: usize, base: usize| {
            let (mut share, mut at) = (1.0, 0.0);
            while i > 0 {
                share /= base as f32;
                at += share * (i % base) as f32;
                i /= base;
            }
            at
        };
        for i in 0..n {
            let [u, v] = [2, 3].map(|base| strewn(i + 3, base));
            let at = [x[0] + (x[1] - x[0]) * u, z[0] + (z[1] - z[0]) * v];
            if let Some(y) = height(at[0], at[1]) {
                let tall = size[0] + (size[1] - size[0]) * (0.5 + 0.5 * jitter(i, 71));
                self = self.with(Plant::Tuft(tall), [at[0], y, at[1]], (i * 67 % 360) as f32);
            }
        }
        self
    }

    /// The garden, drawn in the frame its places are written in.
    pub(in crate::items) fn grown(self) -> Generator {
        let rules: Vec<&str> = self.sections.iter().map(|name| section(name)).collect();
        let rules = rules.join("\n");
        let used = |slot: &u16| *slot == 0 || rules.contains(&format!(",({slot})"));
        let materials = (0..=25u16).filter(used).map(|slot| (slot, skin(slot)));
        let kind = GeneratorKind::LSystem {
            source_code: format!("omega: {}\n{rules}", self.planted),
            finalization_code: section("common").to_string(),
            iterations: 12,
            seed: self.seed,
            angle: Fp(30.0),
            step: Fp(1.0),
            width: Fp(0.02),
            elasticity: Fp(0.0),
            tropism: None,
            materials: materials.collect(),
            prop_mappings: HashMap::from([(0, PropMeshType::Leaf), (1, PropMeshType::Blade)]),
            prop_scale: Fp(1.0),
            mesh_resolution: self.sides,
        };
        prim(kind, [0.0; 3], id_quat())
    }
}

/// The turn of a plant that looks outward from the upright through the origin,
/// standing at `turn` radians round it (as `round` counts them).
pub(in crate::items) fn outward(turn: f32) -> f32 {
    90.0 + turn.to_degrees()
}

/// The rules under `== name`.
fn section(name: &str) -> &'static str {
    let (_, from) = RULES
        .split_once(&format!("== {name}\n"))
        .unwrap_or_else(|| panic!("garden.lsys grows no {name}"));
    from.split_once("\n== ")
        .map_or(from, |(rules, _)| rules)
        .trim_end()
}

fn green(base: [f32; 3], edge: [f32; 3], toothed: f64) -> SovereignLeafConfig {
    SovereignLeafConfig {
        color_base: Fp3(base),
        color_edge: Fp3(edge),
        serration_strength: Fp64(toothed),
        lobe_count: Fp64(0.0),
        lobe_depth: Fp64(0.0),
        petiole_length: Fp64(0.04),
        midrib_width: Fp64(0.06),
        normal_strength: Fp(0.6),
        ..Default::default()
    }
}

/// A twig with `pairs` of leaves, each `long` of its card.
fn twig(leaf: SovereignLeafConfig, pairs: u32, long: f64, angle: f64) -> SovereignTextureConfig {
    SovereignTextureConfig::Twig(SovereignTwigConfig {
        leaf,
        stem_color: Fp3([0.14, 0.22, 0.05]),
        leaf_pairs: pairs,
        leaf_scale: Fp64(long),
        stem_half_width: Fp64(0.011),
        leaf_angle: Fp64(angle),
        sympodial: false,
        ..Default::default()
    })
}

/// One flower to a card: `petals` round an eye.
fn flower(
    petals: u32,
    wide: f64,
    [base, edge, throat]: [[f32; 3]; 3],
    (eye, color): (f64, [f32; 3]),
) -> SovereignFlowerConfig {
    SovereignFlowerConfig {
        variant_rows: 1,
        variant_cols: 1,
        petal: SovereignPetalConfig {
            color_base: Fp3(base),
            color_edge: Fp3(edge),
            color_throat: Fp3(throat),
            width: Fp64(wide),
            length: Fp64(1.0),
            tip_notch: Fp64(0.0),
            curl: Fp64(0.1),
            ..Default::default()
        },
        petal_count: petals,
        center_radius: Fp64(eye),
        center_color: Fp3(color),
        ..Default::default()
    }
}

fn wing([base, edge, throat]: [[f32; 3]; 3], wide: f64) -> SovereignTextureConfig {
    SovereignTextureConfig::Petal(SovereignPetalConfig {
        variant_rows: 1,
        variant_cols: 1,
        color_base: Fp3(base),
        color_edge: Fp3(edge),
        color_throat: Fp3(throat),
        width: Fp64(wide),
        peak: Fp64(0.7),
        tip_notch: Fp64(0.04),
        ..Default::default()
    })
}

/// A leaf with veins like a hand: its colours, how many lobes and how deep, how
/// wide its fan opens and how deep the notch at its stalk is, and its veins.
fn broad(
    [base, edge]: [[f32; 3]; 2],
    (lobes, deep): (f64, f64),
    (fan, notch): (f64, f64),
    vein: f64,
) -> SovereignTextureConfig {
    SovereignTextureConfig::Broadleaf(SovereignBroadleafConfig {
        color_base: Fp3(base),
        color_edge: Fp3(edge),
        lobe_count: Fp64(lobes),
        lobe_depth: Fp64(deep),
        fan_angle: Fp64(fan),
        base_notch: Fp64(notch),
        vein_width: Fp64(vein),
        petiole_length: Fp64(0.0),
        radius: Fp64(0.95),
        ..Default::default()
    })
}

/// What slot `slot` of the rules is drawn in.
fn skin(slot: u16) -> SovereignMaterialSettings {
    use SovereignTextureConfig as T;
    let texture = match slot {
        // Stems, strings, pods, fruit: white, for the rules colour them.
        0 => return finish([1.0; 3], 0.75, 0.0),
        // A fern's pinna.
        1 => T::Needle(SovereignNeedleConfig {
            pair_count: 19,
            color_base: Fp3([0.035, 0.135, 0.018]),
            color_tip: Fp3([0.13, 0.33, 0.04]),
            color_shoot: Fp3([0.10, 0.20, 0.03]),
            needle_angle: Fp64(62.0),
            needle_length: Fp64(0.42),
            needle_width: Fp64(0.03),
            length_taper: Fp64(0.75),
            shoot_length: Fp64(0.95),
            shoot_width: Fp64(0.016),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
        // An oval leaf with veins: bean.
        2 => T::Frond(SovereignFrondConfig {
            color_base: Fp3([0.055, 0.17, 0.02]),
            color_edge: Fp3([0.14, 0.30, 0.045]),
            width: Fp64(0.30),
            tip_taper: Fp64(0.8),
            vein_count: Fp64(5.0),
            midrib_width: Fp64(0.05),
            ..Default::default()
        }),
        // Chard, as a blade.
        3 => return finish([0.085, 0.27, 0.045], 0.65, 0.0),
        // A sunflower's rays.
        4 => T::Flower(flower(
            12,
            0.30,
            [[0.98, 0.55, 0.02], [0.98, 0.68, 0.05], [0.90, 0.36, 0.01]],
            (0.30, [0.085, 0.036, 0.012]),
        )),
        // A round leaf with a pale eye: nasturtium.
        5 => T::Flower(SovereignFlowerConfig {
            dot_density: Fp64(0.0),
            ..flower(
                7,
                0.95,
                [[0.13, 0.30, 0.05], [0.21, 0.41, 0.08], [0.36, 0.50, 0.16]],
                (0.13, [0.42, 0.56, 0.20]),
            )
        }),
        // The outer leaves of a lettuce.
        6 => T::Broadleaf(SovereignBroadleafConfig {
            color_base: Fp3([0.34, 0.55, 0.08]),
            color_edge: Fp3([0.24, 0.47, 0.06]),
            lobe_count: Fp64(9.0),
            lobe_depth: Fp64(0.14),
            fan_angle: Fp64(66.0),
            base_notch: Fp64(0.0),
            petiole_length: Fp64(0.0),
            radius: Fp64(0.9),
            ..Default::default()
        }),
        7 => T::GrassTuft(SovereignGrassTuftConfig {
            variant_rows: 1,
            variant_cols: 1,
            color_base: Fp3([0.09, 0.19, 0.03]),
            color_tip: Fp3([0.26, 0.42, 0.07]),
            ..Default::default()
        }),
        // Tomato.
        8 => twig(
            green([0.05, 0.15, 0.025], [0.10, 0.22, 0.04], 0.25),
            4,
            0.36,
            1.05,
        ),
        // A daisy.
        9 => T::Flower(flower(
            12,
            0.34,
            [[0.92, 0.90, 0.84], [0.95, 0.94, 0.90], [0.90, 0.86, 0.60]],
            (0.2, [0.95, 0.58, 0.05]),
        )),
        // Wisteria and rose.
        10 => twig(
            green([0.10, 0.22, 0.03], [0.16, 0.31, 0.05], 0.03),
            5,
            0.30,
            1.1,
        ),
        // A raceme of wisteria.
        11 => T::Needle(SovereignNeedleConfig {
            pair_count: 15,
            color_base: Fp3([0.40, 0.20, 0.72]),
            color_tip: Fp3([0.70, 0.52, 0.92]),
            color_shoot: Fp3([0.30, 0.34, 0.22]),
            needle_angle: Fp64(74.0),
            needle_length: Fp64(0.40),
            needle_width: Fp64(0.03),
            length_taper: Fp64(0.92),
            shoot_length: Fp64(0.98),
            shoot_width: Fp64(0.01),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
        12 => T::Reed(SovereignReedConfig {
            blade_count: 7,
            color_base: Fp3([0.07, 0.17, 0.04]),
            color_tip: Fp3([0.24, 0.38, 0.08]),
            blade_width: Fp64(0.03),
            ..Default::default()
        }),
        // Lemon and apple.
        13 => twig(
            green([0.045, 0.16, 0.02], [0.095, 0.26, 0.035], 0.0),
            7,
            0.24,
            0.95,
        ),
        // The coral flowers.
        14 => T::Flower(flower(
            8,
            0.62,
            [[0.92, 0.20, 0.13], [0.96, 0.40, 0.28], [0.98, 0.62, 0.30]],
            (0.10, [0.98, 0.66, 0.12]),
        )),
        15 => wing(
            [[0.95, 0.38, 0.03], [0.10, 0.035, 0.02], [0.98, 0.62, 0.10]],
            0.8,
        ),
        // The leaves of a clump of wheat, and a maize's tassel.
        17 => T::GrassTuft(SovereignGrassTuftConfig {
            variant_rows: 1,
            variant_cols: 1,
            color_base: Fp3([0.42, 0.27, 0.07]),
            color_tip: Fp3([0.86, 0.60, 0.20]),
            ..Default::default()
        }),
        // A leaf of maize gone dry, as a blade.
        18 => return finish([0.66, 0.49, 0.21], 0.85, 0.0),
        // A hollyhock's flower.
        19 => T::Flower(flower(
            5,
            0.95,
            [[0.90, 0.16, 0.12], [0.96, 0.42, 0.32], [0.40, 0.02, 0.03]],
            (0.10, [0.97, 0.80, 0.25]),
        )),
        // Hollyhock and pumpkin.
        20 => broad(
            [[0.055, 0.17, 0.03], [0.13, 0.29, 0.055]],
            (7.0, 0.20),
            (110.0, 0.12),
            0.05,
        ),
        // Ivy.
        21 => broad(
            [[0.012, 0.055, 0.014], [0.05, 0.11, 0.035]],
            (3.0, 0.30),
            (74.0, 0.18),
            0.045,
        ),
        // A sunflower's leaf, as a blade.
        22 => return finish([0.105, 0.27, 0.035], 0.65, 0.0),
        // A lily's pad.
        23 => broad(
            [[0.045, 0.17, 0.035], [0.12, 0.30, 0.05]],
            (1.0, 0.0),
            (110.0, 0.42),
            0.03,
        ),
        // An ear of wheat.
        24 => T::Needle(SovereignNeedleConfig {
            pair_count: 9,
            color_base: Fp3([0.72, 0.47, 0.13]),
            color_tip: Fp3([0.93, 0.72, 0.33]),
            color_shoot: Fp3([0.62, 0.42, 0.13]),
            needle_angle: Fp64(24.0),
            needle_length: Fp64(0.42),
            needle_width: Fp64(0.03),
            length_taper: Fp64(0.25),
            shoot_length: Fp64(0.80),
            shoot_width: Fp64(0.04),
            normal_strength: Fp(0.8),
            ..Default::default()
        }),
        // The head of a lettuce, as blades.
        25 => return finish([0.40, 0.62, 0.13], 0.6, 0.0),
        _ => wing(
            [[0.86, 0.88, 0.84], [0.70, 0.74, 0.72], [0.8, 0.8, 0.7]],
            0.7,
        ),
    };
    textured(0.85, 0.0, 1.0, texture)
}
