//! Seeded tree-scatter specs.
//!
//! Emits 0–4 large-radius scatter specs per room, biased by biome -
//! lush / coastal rooms get a forested feel, arid / volcanic rooms
//! stay sparse, tundra / alpine sit in the middle. Each scatter picks
//! a [`TreeSpecies`] from a biome-weighted pool (conifers on alpine
//! ridges, saguaros and dead scrub in deserts, broadleaf mixes in
//! lush valleys), with its iteration count optionally bumped by ±1 so
//! two scatters of the same species read as different ages.
//!
//! The wiring layer ([`crate::build_room_for_did`]) reads
//! these specs to build one named generator per scatter (so the
//! species and `iterations_delta` actually affect what gets compiled)
//! and emits a matching `Placement::Scatter` referencing each
//! generator with a grass-and-dirt-above-water biome filter.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::pds::{Fp, Fp2, ScatterNaturalness};
use crate::seeded::scene::{BiomeArchetype, SceneCharacter, range_f32, unit_f32};

/// Sub-stream salt for the scatter deriver, distinct from palette /
/// terrain / textures / atmosphere so a future scatter-knob change
/// can't drift the rest of the room.
const SCATTER_STREAM_SALT: u64 = 0x5CA7_0000_5CA7_5CA7;

/// Per-placement local seed offset. Mixed with the scatter index so
/// each scatter has a deterministic but distinct RNG stream when the
/// world compiler samples instance positions.
const SCATTER_LOCAL_SEED_SALT: u64 = 0x7E55_7E55_7E55_7E55;

/// Tree species available to seeded scatters - each maps onto one of
/// the catalogue's L-system plant entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeSpecies {
    /// Linden, an egg-shaped head on a straight trunk (`lsys_ternary_props`,
    /// whose slug is older than the tree, #2155).
    Linden,
    /// Norway maple, a broad round head (`lsys_maple`, #2155).
    Maple,
    /// Conifer-like single leader (`lsys_monopodial_tree`).
    Monopodial,
    /// London plane, a high broad dome on a mottled bole
    /// (`lsys_sympodial_tree`, #1764).
    Sympodial,
    /// Weeping willow, a curtain of whips (`lsys_ternary_gravity`, whose slug
    /// is older than the tree, #2154) - wet ground only.
    WeepingWillow,
    /// Columnar saguaro cactus (`lsys_cactus`) - desert succulent.
    Cactus,
    /// Leafless gnarled deadwood (`lsys_dead_shrub`) - dry / scorched scrub.
    DeadShrub,
    /// Tall bare trunk + frond crown (`lsys_palm`) - coastal / tropical.
    Palm,
    /// Stilt-rooted wetland tree (`lsys_mangrove`).
    Mangrove,
    /// Flat-crowned umbrella tree (`lsys_acacia`) - savanna.
    Acacia,
    /// Pale-barked slender broadleaf (`lsys_birch`) - boreal / temperate.
    Birch,
    /// Rounded leafy shrub (`lsys_bush`) - woody understory filler.
    Bush,
    /// Coppiced hazel (`lsys_hazel`) - the understory of a broadleaf wood.
    Hazel,
    /// Spiny shrub in yellow flower (`lsys_gorse`) - the first on poor ground.
    Gorse,
    /// Low fern rosette (`lsys_fern`) - shade floors. One turned card, not
    /// an L-system, since #1711: its stand's age delta passes it by.
    Fern,
    /// Large grown fern (`lsys_wood_fern`, #2155) - a damp wood's floor.
    WoodFern,
    /// Clump of green canes (`lsys_bamboo`) - jungle groves.
    Bamboo,
    /// Japanese cherry in full blossom (`lsys_flowering_tree`, #1763).
    Blossom,
}

impl TreeSpecies {
    /// Catalogue slug for [`crate::catalogue::by_slug`].
    pub fn slug(self) -> &'static str {
        match self {
            Self::Linden => "lsys_ternary_props",
            Self::Maple => "lsys_maple",
            Self::Monopodial => "lsys_monopodial_tree",
            Self::Sympodial => "lsys_sympodial_tree",
            Self::WeepingWillow => "lsys_ternary_gravity",
            Self::Cactus => "lsys_cactus",
            Self::DeadShrub => "lsys_dead_shrub",
            Self::Palm => "lsys_palm",
            Self::Mangrove => "lsys_mangrove",
            Self::Acacia => "lsys_acacia",
            Self::Birch => "lsys_birch",
            Self::Bush => "lsys_bush",
            Self::Hazel => "lsys_hazel",
            Self::Gorse => "lsys_gorse",
            Self::Fern => "lsys_fern",
            Self::WoodFern => "lsys_wood_fern",
            Self::Bamboo => "lsys_bamboo",
            Self::Blossom => "lsys_flowering_tree",
        }
    }
}

/// One pool entry: a species plus the **material variant** it wears in this
/// biome (#910). The variant re-skins bark/foliage without touching the
/// grammar, so one conifer skeleton is a blue-green spruce in the taiga, a
/// warm olive pine on an alpine ridge and a gold larch in the tundra. `""`
/// means the species' authored default materials. Names are resolved
/// against [`crate::catalogue::CatalogueEntry::variants`]; an unknown one
/// falls back to the default rather than failing the room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlantPick {
    pub species: TreeSpecies,
    pub variant: &'static str,
}

/// Pool entry with the species' own default materials.
const fn plain(species: TreeSpecies) -> PlantPick {
    PlantPick {
        species,
        variant: "",
    }
}

/// Pool entry wearing a named re-skin.
const fn skin(species: TreeSpecies, variant: &'static str) -> PlantPick {
    PlantPick { species, variant }
}

/// Biome-weighted species pools, one const table per biome. Repetition is
/// weighting - lush rooms roll broadleaf twice as often as conifer; tundra is
/// conifer-only. These are `const` items rather than inline slice literals
/// because a slice built from `const fn` calls is not promoted to `'static`.
const POOL_LUSH: &[PlantPick] = &[
    plain(TreeSpecies::Linden),
    plain(TreeSpecies::Maple),
    plain(TreeSpecies::Sympodial),
    plain(TreeSpecies::Monopodial),
    plain(TreeSpecies::Bush),
    plain(TreeSpecies::Blossom),
];

// Palms over the broadleaf shore (#491).
const POOL_COASTAL: &[PlantPick] = &[
    plain(TreeSpecies::Palm),
    plain(TreeSpecies::Palm),
    plain(TreeSpecies::Sympodial),
    plain(TreeSpecies::Linden),
    plain(TreeSpecies::Bush),
];

// Warm-olive pine reads as a different conifer from the taiga
// spruce, off the same skeleton (#910), and the mountain's maple.
const POOL_ALPINE: &[PlantPick] = &[
    skin(TreeSpecies::Monopodial, "pine"),
    skin(TreeSpecies::Monopodial, "pine"),
    plain(TreeSpecies::Maple),
];

// Frost-bleached needles + the odd gold larch: the treeline.
const POOL_TUNDRA: &[PlantPick] = &[
    skin(TreeSpecies::Monopodial, "frosted"),
    skin(TreeSpecies::Monopodial, "frosted"),
    skin(TreeSpecies::Monopodial, "larch_gold"),
];

// Saguaro + dead scrub under the odd thorn tree (#487).
const POOL_ARID: &[PlantPick] = &[
    plain(TreeSpecies::Cactus),
    plain(TreeSpecies::DeadShrub),
    plain(TreeSpecies::Acacia),
];

// Scorched near-bare: deadwood, and gorse, the first shrub to settle on
// young rock (#490).
const POOL_VOLCANIC: &[PlantPick] = &[plain(TreeSpecies::DeadShrub), plain(TreeSpecies::Gorse)];

// Tropical wall - palms over deep-green broadleaf + bamboo groves
// and floor ferns (#910).
const POOL_JUNGLE: &[PlantPick] = &[
    plain(TreeSpecies::Palm),
    skin(TreeSpecies::Linden, "deep_jungle"),
    skin(TreeSpecies::Linden, "deep_jungle"),
    plain(TreeSpecies::Sympodial),
    plain(TreeSpecies::Bamboo),
    plain(TreeSpecies::Fern),
];

// Mixed broadleaf woodland with birch edges and bush understory.
// A minority of the stand carries autumn colour so the woodland
// reads mixed-age rather than uniformly green.
const POOL_TEMPERATE_FOREST: &[PlantPick] = &[
    plain(TreeSpecies::Linden),
    skin(TreeSpecies::Linden, "autumn"),
    skin(TreeSpecies::Maple, "autumn"),
    plain(TreeSpecies::Sympodial),
    skin(TreeSpecies::Sympodial, "autumn"),
    plain(TreeSpecies::Monopodial),
    plain(TreeSpecies::Birch),
    skin(TreeSpecies::Birch, "autumn_gold"),
    plain(TreeSpecies::Hazel),
    plain(TreeSpecies::Bush),
];

// Conifer-dominant taiga with pioneer birch stands.
const POOL_BOREAL: &[PlantPick] = &[
    plain(TreeSpecies::Monopodial),
    plain(TreeSpecies::Monopodial),
    skin(TreeSpecies::Monopodial, "larch_gold"),
    plain(TreeSpecies::Birch),
    skin(TreeSpecies::Birch, "autumn_gold"),
];

// Stilt-rooted mangroves, willows trailing in the shallows, floor ferns;
// the river-birch skin suits wet ground better than chalk-white.
const POOL_WETLAND: &[PlantPick] = &[
    plain(TreeSpecies::Mangrove),
    plain(TreeSpecies::Mangrove),
    plain(TreeSpecies::WeepingWillow),
    plain(TreeSpecies::Sympodial),
    skin(TreeSpecies::Birch, "dark_bark"),
    plain(TreeSpecies::WoodFern),
];

// Few trees over the grass - broad crowns, blossom ornamentals and
// the odd bush where they stand.
const POOL_MEADOW: &[PlantPick] = &[
    plain(TreeSpecies::Sympodial),
    skin(TreeSpecies::Sympodial, "blossom_pale"),
    plain(TreeSpecies::Linden),
    plain(TreeSpecies::Maple),
    plain(TreeSpecies::Blossom),
    plain(TreeSpecies::Blossom),
    plain(TreeSpecies::Bush),
];

// Scattered flat-crowned acacia over bleached scrub (#488).
const POOL_SAVANNA: &[PlantPick] = &[
    plain(TreeSpecies::Acacia),
    plain(TreeSpecies::Acacia),
    plain(TreeSpecies::DeadShrub),
];

// Only the most stubborn dead scrub clings to the rock (#489).
const POOL_BADLANDS: &[PlantPick] = &[plain(TreeSpecies::DeadShrub)];

// No vegetation; `count_range` keeps the count at zero so this
// pool is never indexed.
const POOL_GLACIAL: &[PlantPick] = &[plain(TreeSpecies::Monopodial)];

fn species_pool(biome: BiomeArchetype) -> &'static [PlantPick] {
    match biome {
        BiomeArchetype::Lush => POOL_LUSH,
        BiomeArchetype::Coastal => POOL_COASTAL,
        BiomeArchetype::Alpine => POOL_ALPINE,
        BiomeArchetype::Tundra => POOL_TUNDRA,
        BiomeArchetype::Arid => POOL_ARID,
        BiomeArchetype::Volcanic => POOL_VOLCANIC,
        BiomeArchetype::Jungle => POOL_JUNGLE,
        BiomeArchetype::TemperateForest => POOL_TEMPERATE_FOREST,
        BiomeArchetype::Boreal => POOL_BOREAL,
        BiomeArchetype::Wetland => POOL_WETLAND,
        BiomeArchetype::Meadow => POOL_MEADOW,
        BiomeArchetype::Savanna => POOL_SAVANNA,
        BiomeArchetype::Badlands => POOL_BADLANDS,
        BiomeArchetype::Glacial => POOL_GLACIAL,
    }
}

/// One seeded tree scatter - what the wiring layer turns into a
/// catalogue-built generator for [`TreeScatter::species`] plus a
/// matching `Placement::Scatter` referencing it.
#[derive(Clone, Copy, Debug)]
pub struct TreeScatter {
    /// Which catalogue plant this scatter instantiates.
    pub species: TreeSpecies,
    /// Material re-skin worn by this stand (#910), resolved against the
    /// species' [`crate::catalogue::CatalogueEntry::variants`]. Empty means
    /// the species' authored default materials. Geometry is unaffected -
    /// only bark/foliage colour and texture config change.
    pub variant: &'static str,
    /// Added to the species' own iteration count. The
    /// deriver only samples `{-1, 0, +1}` - anything wider risks
    /// compile times spiking on a stray `+2` roll, or empty stubs on
    /// `-2`. The wiring layer is responsible for clamping the final
    /// `iterations` to its own minimum.
    pub iterations_delta: i32,
    /// How many tree instances to place. The scatter compiler may
    /// drop some samples to the biome filter, so the rendered count
    /// is typically lower than this.
    pub count: u32,
    /// Scatter circle centre in world XZ.
    pub center: [f32; 2],
    /// Scatter circle radius in world units.
    pub radius: f32,
    /// Per-scatter RNG seed handed to `Placement::Scatter::local_seed`.
    /// Distinct from `room_seed` so two scatters in the same room
    /// sample independent instance layouts.
    pub local_seed: u64,
}

/// How many individuals of its species a seeded stand mixes (#2156): three
/// trees, each turned and sized its own way, are not found out as copies.
const INDIVIDUALS: u32 = 3;

/// Placement naturalness for a tree stand (#912).
///
/// Restrained next to the ground-cover tier's numbers, and each restraint
/// is for a reason:
///
/// * **Clumping** is mild. Canopy trees compete for light, so a real stand
///   is patchy but nowhere near as matted as turf - overdo it and the
///   trunks interpenetrate.
/// * **Tilt** is barely there. Roughly 3° reads as a tree that grew on
///   uneven ground; much past that reads as storm damage, and every trunk
///   in the stand leaning says "bug".
/// * **Scale** matters more here than anywhere else, because a stand shares
///   one generator: before this, `iterations_delta` varied trees between
///   *stands* but every tree within a stand was a pixel-identical clone.
/// * **Individuals** (#2156) took the rest of that away: a stand is of three
///   trees that forked differently.
/// * **Slope** is the gap this issue closed. The biome allow-list keeps
///   trees off the Rock layer, but the Grass and Dirt bands still cover
///   plenty of ground too steep to hold a mature canopy.
///
/// It also carries the stand's **microbiome bands** (#913): a treeline, and
/// the wetland band that puts mangroves in the water they belong in.
///
/// The treeline is a fraction of the room's **dry relief** - water line up
/// to terrain amplitude - not a fixed number of metres and not a fraction
/// of `height_scale` alone. Measured across seeds, dry land spans only
/// ~0-40 m above water even in rooms whose amplitude is far larger, so a
/// ceiling taken off `height_scale` lands above the tallest ground and
/// never binds.
pub fn stand_naturalness(
    species: TreeSpecies,
    height_scale: f32,
    water_y: f32,
) -> ScatterNaturalness {
    let relief = (height_scale - water_y).max(1.0);
    // Mangroves are the one seeded tree that belongs AT the water: stilt
    // roots in the shallows, not on the bank above them. Everything else
    // simply keeps its feet dry, which the biome filter's `Above` relation
    // already handles.
    let above_water_band = match species {
        TreeSpecies::Mangrove => Some(Fp2([0.0, 2.5])),
        _ => None,
    };
    // A treeline. Canopy trees stop partway up the relief, which is what
    // makes a mountain read as a mountain rather than as a green cone - and
    // it is the altitude zonation this work stream exists for. Broadleaves
    // stop around two-thirds of the way up the dry ground.
    //
    // Conifers go higher: a frost-bleached spruce at the treeline is the
    // whole point of the species. Cactus and deadwood get no ceiling at all
    // - neither is a canopy tree, and both belong on bare high ground.
    let ceiling = match species {
        TreeSpecies::Monopodial => 0.88,
        TreeSpecies::Cactus | TreeSpecies::DeadShrub => 1.0,
        _ => 0.65,
    };
    ScatterNaturalness {
        clumping: Fp(0.35),
        edge_falloff: Fp(0.8),
        // ≈0.84×–1.20×: a mixed-age stand, not a plantation.
        scale_jitter: Fp(0.18),
        tilt_jitter: Fp(0.05),
        // A tree grows upright whatever the slope (#1765): a stand leaning
        // with its hillside reads as wind-thrown.
        ground_tilt: Fp(0.0),
        max_slope_deg: Some(Fp(30.0)),
        above_water_band,
        // `-10_000` rather than 0: terrain dips below the origin plane, and
        // a floor at 0 would silently strip every stand in a low valley.
        altitude_band: (ceiling < 1.0).then_some(Fp2([-10_000.0, water_y + ceiling * relief])),
        individuals: INDIVIDUALS,
    }
}

/// Full set of seeded tree scatters for a room - empty for arid /
/// volcanic worlds on an unlucky roll, up to 4 entries for lush /
/// coastal worlds.
#[derive(Clone, Debug, Default)]
pub struct TreeScatters {
    pub scatters: Vec<TreeScatter>,
}

impl TreeScatters {
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(room_seed ^ SCATTER_STREAM_SALT);
        derive(scene, &mut rng, room_seed)
    }
}

/// Biome-weighted scatter-count range. Tighter at the dry / harsh
/// end, broader at the verdant end. Both bounds are inclusive.
fn count_range(biome: BiomeArchetype) -> (u32, u32) {
    match biome {
        // Densest canopies on the planet.
        BiomeArchetype::Jungle => (4, 4),
        BiomeArchetype::Lush
        | BiomeArchetype::Coastal
        | BiomeArchetype::TemperateForest
        | BiomeArchetype::Boreal => (3, 4),
        // Mangroves cluster but never fully forest the open water.
        BiomeArchetype::Wetland => (2, 4),
        BiomeArchetype::Alpine | BiomeArchetype::Tundra => (0, 2),
        // Open grassland with the odd stand of trees.
        BiomeArchetype::Savanna => (1, 3),
        BiomeArchetype::Meadow => (1, 2),
        BiomeArchetype::Arid | BiomeArchetype::Volcanic | BiomeArchetype::Badlands => (0, 1),
        // No trees on the ice.
        BiomeArchetype::Glacial => (0, 0),
    }
}

fn derive(scene: &SceneCharacter, rng: &mut ChaCha8Rng, room_seed: u64) -> TreeScatters {
    let (lo, hi) = count_range(scene.biome);
    let n = sample_inclusive(rng, lo, hi);

    let pool = species_pool(scene.biome);
    // A world that rolls no stand still grows a few of what its biome has
    // (#2090) - deadwood on the lava, a cactus on the dunes: its groves are
    // planted from it.
    let n = n.max(1).min(hi);
    let mut scatters = Vec::with_capacity(n as usize);
    for i in 0..n {
        let pick = pool[((unit_f32(rng) * pool.len() as f32) as usize).min(pool.len() - 1)];
        // Centre is held inside a 200 m square so a 300 m radius
        // scatter still fits comfortably inside the ~1024 m playable
        // terrain plane.
        let cx = range_f32(rng, -200.0, 200.0);
        let cz = range_f32(rng, -200.0, 200.0);
        let radius = range_f32(rng, 250.0, 400.0);
        // Raised from (5, 50) in WS7 (#915): with the prop/mesh-bucket merge
        // (#812) a placed tree costs a handful of entities, and the measured
        // worst seed used ~4% of the shared vegetation budget - the stands
        // read as thickets now instead of scattered specimens. The #810
        // two-pass budget fit still bounds the pathological seeds.
        let count = sample_inclusive(rng, 10, 70);
        let iterations_delta = match (unit_f32(rng) * 3.0) as u32 {
            0 => -1,
            1 => 0,
            _ => 1,
        };
        // Mix the scatter index back into the seed so two scatters in
        // the same room don't share a placement stream.
        let local_seed = room_seed
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((i as u64).wrapping_mul(SCATTER_LOCAL_SEED_SALT));
        scatters.push(TreeScatter {
            species: pick.species,
            variant: pick.variant,
            iterations_delta,
            count,
            center: [cx, cz],
            radius,
            local_seed,
        });
    }

    TreeScatters { scatters }
}

/// `[lo, hi]` inclusive uniform sample. Mirrors the inclusive-end
/// convention used by `sample_u32` in the sibling derivers.
fn sample_inclusive(rng: &mut ChaCha8Rng, lo: u32, hi: u32) -> u32 {
    if lo >= hi {
        return lo;
    }
    let span = (hi - lo) + 1;
    let v = (unit_f32(rng) * span as f32) as u32;
    lo + v.min(hi - lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let scene = SceneCharacter::for_seed(42);
        let a = TreeScatters::from_scene(&scene, 42);
        let b = TreeScatters::from_scene(&scene, 42);
        assert_eq!(a.scatters.len(), b.scatters.len());
        for (lhs, rhs) in a.scatters.iter().zip(b.scatters.iter()) {
            assert_eq!(lhs.species, rhs.species);
            assert_eq!(lhs.count, rhs.count);
            assert_eq!(lhs.iterations_delta, rhs.iterations_delta);
            assert_eq!(lhs.center, rhs.center);
            assert_eq!(lhs.radius, rhs.radius);
            assert_eq!(lhs.local_seed, rhs.local_seed);
        }
    }

    #[test]
    fn fields_in_range_across_biomes() {
        for biome in BiomeArchetype::ALL {
            for s in 0u64..32 {
                let mut scene = SceneCharacter::for_seed(s);
                scene.biome = biome;
                let ts = TreeScatters::from_scene(&scene, s);
                let (lo, hi) = count_range(biome);
                assert!(
                    ts.scatters.len() as u32 >= lo && ts.scatters.len() as u32 <= hi,
                    "{biome:?} seed {s}: scatter count {} not in [{lo}, {hi}]",
                    ts.scatters.len()
                );
                for sc in &ts.scatters {
                    assert!(
                        species_pool(biome)
                            .iter()
                            .any(|p| p.species == sc.species && p.variant == sc.variant),
                        "{biome:?} rolled out-of-pool pick {:?}/{:?}",
                        sc.species,
                        sc.variant
                    );
                    assert!(sc.count >= 10 && sc.count <= 70, "count {} OOR", sc.count);
                    assert!(
                        sc.iterations_delta >= -1 && sc.iterations_delta <= 1,
                        "iter delta {} OOR",
                        sc.iterations_delta
                    );
                    assert!(sc.radius >= 250.0 && sc.radius <= 400.0);
                    assert!(sc.center[0].abs() <= 200.0 && sc.center[1].abs() <= 200.0);
                }
            }
        }
    }

    #[test]
    fn every_pool_species_resolves_in_the_catalogue() {
        // A scatter references its species by slug; if a pool names a species
        // whose catalogue plant isn't registered, the wiring layer would
        // build nothing. Guard every species used by every biome's pool.
        for biome in BiomeArchetype::ALL {
            for pick in species_pool(biome) {
                let sp = pick.species;
                assert!(
                    crate::catalogue::by_slug(sp.slug()).is_some(),
                    "{biome:?} pool species {sp:?} (slug {}) has no catalogue entry",
                    sp.slug()
                );
                // A named variant that no longer exists resolves to the
                // species' default materials - silently repainting a biome
                // rather than failing. Names are part of the pool contract,
                // so guard them (#910).
                if !pick.variant.is_empty() {
                    let entry = crate::catalogue::by_slug(sp.slug()).expect("checked above");
                    // The build re-skins an L-system's material slots
                    // only, so a skin named for a species that is not a
                    // grammar (the fern, #1711) would silently paint
                    // nothing.
                    assert!(
                        matches!(
                            entry.build("").kind,
                            crate::pds::GeneratorKind::LSystem { .. }
                        ),
                        "{biome:?} pool names variant {:?} for {sp:?}, which is not an \
                         L-system: the stand's re-skin would find no slot",
                        pick.variant
                    );
                    assert!(
                        entry.variants().iter().any(|v| v.name == pick.variant),
                        "{biome:?} pool names variant {:?} for {sp:?}, which the catalogue \
                         entry does not define",
                        pick.variant
                    );
                }
            }
        }
    }

    #[test]
    fn lush_more_forested_than_arid() {
        // Across many seeds, lush rooms should average a higher
        // scatter count than arid rooms - the biome bias is the whole
        // point of `count_range`.
        let mut lush_total = 0u32;
        let mut arid_total = 0u32;
        for s in 0u64..64 {
            let mut lush = SceneCharacter::for_seed(s);
            lush.biome = BiomeArchetype::Lush;
            lush_total += TreeScatters::from_scene(&lush, s).scatters.len() as u32;

            let mut arid = SceneCharacter::for_seed(s);
            arid.biome = BiomeArchetype::Arid;
            arid_total += TreeScatters::from_scene(&arid, s).scatters.len() as u32;
        }
        assert!(
            lush_total > arid_total,
            "lush should average more scatters than arid (lush={lush_total} arid={arid_total})"
        );
    }

    /// Diagnostic-only: enumerate candidate DIDs the local user might be
    /// authenticated as and dump the biome + scatter count `build_room_for_did`
    /// would produce for each. Run with
    /// `cargo test --lib -p overlands-worlds room::scatters::tests::dump_local_did_scatters -- --nocapture`.
    /// Not an assertion test - exists so we can verify wiring deterministically
    /// when a freshly-seeded room "appears" empty of trees.
    #[test]
    fn dump_local_did_scatters() {
        use crate::seeded::hash::fnv1a_64;
        let candidates = [
            "",
            "did:plc:thejanusstream",
            "did:plc:janus",
            "thejanusstream@gmail.com",
            "thejanusstream.bsky.social",
            "TheJanusStream",
        ];
        for did in candidates {
            let seed = fnv1a_64(did);
            let scene = SceneCharacter::for_seed(seed);
            let ts = TreeScatters::from_scene(&scene, seed);
            let (lo, hi) = count_range(scene.biome);
            println!(
                "DID {did:?} → biome={:?} landform={:?} scatters={} (allowed range [{lo}, {hi}])",
                scene.biome,
                scene.landform,
                ts.scatters.len()
            );
            for (i, sc) in ts.scatters.iter().enumerate() {
                println!(
                    "  [{i}] count={} iter_delta={} center=({:.1}, {:.1}) radius={:.1}",
                    sc.count, sc.iterations_delta, sc.center[0], sc.center[1], sc.radius
                );
            }
        }
    }

    #[test]
    fn each_scatter_has_distinct_local_seed() {
        // Two scatters in the same room must not share a placement
        // stream - otherwise the world compiler would lay them down on
        // identical sample positions.
        for s in 0u64..32 {
            let mut scene = SceneCharacter::for_seed(s);
            scene.biome = BiomeArchetype::Lush;
            let ts = TreeScatters::from_scene(&scene, s);
            for i in 0..ts.scatters.len() {
                for j in (i + 1)..ts.scatters.len() {
                    assert_ne!(ts.scatters[i].local_seed, ts.scatters[j].local_seed);
                }
            }
        }
    }
}
