//! Seeded ground-cover scatter specs (#911).
//!
//! The tier below the trees: grass tufts, wildflowers, ferns, reeds, heather
//! clumps and the encrusting moss / lichen cushions. Where a tree scatter
//! places tens of instances of an expensive grammar, a ground-cover scatter
//! places hundreds of a prop of one to four parts, most of them one (a
//! turned card, a cushion) - so the biome reads as *covered* rather than as
//! bare splat colour with trees standing on it.
//!
//! Species come from a biome-weighted pool, exactly as
//! [`scatters`](super::scatters) does for trees, and the per-scatter instance
//! count comes from a named density band so WS7 can retune the whole tier from
//! one place (see [`DENSITY_SPARSE`] and friends).
//!
//! The wiring layer ([`crate::build_room_for_did`])
//! turns each spec into one catalogue-built generator plus a matching
//! `Placement::Scatter`, and fits both vegetation tiers into the shared
//! room-wide entity budget.
//!
//! One deliberate gap: **Glacial stays lifeless** - its count range is
//! `(0, 0)`, so the pool is never indexed.
//!
//! Reeds *are* shoreline-bound as of #913. `WaterRelation` is only a
//! half-space test (above / below), which is why they originally scattered
//! across all dry land; [`ScatterNaturalness::above_water_band`] adds the
//! "within N metres of the waterline" predicate that was missing, and the
//! species table below sets it.

use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;

use crate::pds::{Fp, Fp2, ScatterNaturalness, WaterRelation};
use crate::seeded::scene::{BiomeArchetype, SceneCharacter, range_f32, unit_f32};

/// Sub-stream salt distinct from every sibling room deriver - sharing one
/// would correlate the ground-cover layout with the tree or boulder layout.
const GROUNDCOVER_STREAM_SALT: u64 = 0x6D05_6D05_6D05_6D05;

/// Per-placement local seed offset, mixed with the scatter index so each
/// scatter samples an independent instance layout.
const GROUNDCOVER_LOCAL_SEED_SALT: u64 = 0x51E7_51E7_51E7_51E7;

// --- density bands ---------------------------------------------------------
//
// Instances per scatter, inclusive. The epic's standing decision was
// "sparse-but-everywhere" for v1; WS7 (#915) raised the bands ~2× once the
// perf picture was measured - worst seed sat at ~4% of the 120k shared
// vegetation budget, entity handles were stable across re-rolls (#919), and
// the props batch by shared mesh + material (#918), so the room-budget
// two-pass fit remains the only thing that ever scales a scatter down.
// These four constants are the whole dial; nothing else in the tier
// hardcodes a count.

/// Harsh ground: the odd survivor clinging on.
pub const DENSITY_SPARSE: (u32, u32) = (120, 240);
/// Ordinary cover - most biomes sit here.
pub const DENSITY_MODERATE: (u32, u32) = (300, 550);
/// Verdant floor: jungle understory, meadow turf, wetland reed beds.
pub const DENSITY_LUSH: (u32, u32) = (550, 1000);
/// Nothing grows.
pub const DENSITY_NONE: (u32, u32) = (0, 0);

/// Ground-cover species - each maps onto one of the catalogue's `gc_*`
/// card / cushion props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundCoverSpecies {
    /// Flared grass clump, one turned card (#1711) - the workhorse.
    GrassTuft,
    /// Sun-bleached grass for arid and savanna ground, one turned card
    /// (#1715).
    DryGrassTuft,
    /// Grass tuft carrying a blossom.
    Wildflower,
    /// Arching fern clump, one turned card (#1711), for shaded floors.
    FernClump,
    /// Tall cattail reeds for wetland margins - wades into the shallows.
    ReedClump,
    /// Salt-bleached dune grass hugging the coastal waterline, one turned
    /// card (#1715).
    ShoreGrass,
    /// Floating lily pads on still wetland water (#914).
    LilyPad,
    /// Heather clump, a hummock of wiry shoots flecked with bloom (#1762) -
    /// tundra and alpine.
    DwarfShrub,
    /// Velvet moss cushion of melted domes.
    MossPatch,
    /// Crustose lichen crust of melted domes (#1715) - the tundra ground
    /// cover.
    LichenPatch,
}

impl GroundCoverSpecies {
    /// Catalogue slug for [`crate::catalogue::by_slug`].
    pub fn slug(self) -> &'static str {
        match self {
            Self::GrassTuft => "gc_grass_tuft",
            Self::DryGrassTuft => "gc_dry_grass_tuft",
            Self::Wildflower => "gc_wildflower",
            Self::FernClump => "gc_fern_clump",
            Self::ReedClump => "gc_reed_clump",
            Self::ShoreGrass => "gc_shore_grass",
            Self::LilyPad => "gc_lily_pad",
            Self::DwarfShrub => "gc_dwarf_shrub",
            Self::MossPatch => "gc_moss_patch",
            Self::LichenPatch => "gc_lichen_patch",
        }
    }

    /// Which side of the water surface this species' samples must land on -
    /// the `BiomeFilter::water` clause (#914).
    ///
    /// `Above` (with its dry-bank freeboard) is the tier default and stays
    /// the default: trees standing in water was a real bug (#335), so water
    /// placement is something a species *opts into*, never inherits.
    pub fn water_relation(self) -> WaterRelation {
        match self {
            // Rooted in the submerged bed; the pads float above it.
            Self::LilyPad => WaterRelation::Below,
            // Reeds wade: the stand straddles the waterline, standing both
            // in the shallows and on the damp bank. `Both` drops the Above
            // freeboard; the depth band below is what keeps the wading
            // honest.
            Self::ReedClump => WaterRelation::Both,
            _ => WaterRelation::Above,
        }
    }

    /// Whether instances spawn at the water surface rather than on the
    /// terrain under it - `Placement::Scatter::float_on_water`. Only the
    /// floating cover; emergent species (reeds) stand on the bed.
    pub fn floats_on_water(self) -> bool {
        matches!(self, Self::LilyPad)
    }

    /// Whether this species' water band is **habitat** rather than zoning -
    /// and must therefore never be relaxed away when it covers little of a
    /// scatter disc (#914).
    ///
    /// The relax pass exists because a zoning band (a damp skirt, a dry
    /// ridge) that a disc cannot satisfy deletes a patch that should merely
    /// have been mis-zoned. A habitat band is the opposite case: covering
    /// only a sliver of the disc is its *normal* state - a strand line or a
    /// shallows is always a thin ring of any disc that contains it - and
    /// relaxing it moves the species out of its habitat entirely (shore
    /// grass across the upland, pads over the deep lake). For these, a disc
    /// that misses the water placing nothing is the correct outcome.
    pub fn water_band_is_habitat(self) -> bool {
        matches!(self, Self::LilyPad | Self::ReedClump | Self::ShoreGrass)
    }

    /// Splat layers this species is allowed to grow on - the
    /// `BiomeFilter::biomes` allow-list (`0 = Grass, 1 = Dirt, 2 = Rock,
    /// 3 = Snow`).
    ///
    /// Per-species rather than one list for the whole tier, because the
    /// altitude bands (#913) made a uniform list actively contradictory:
    /// lichen was given a floor in the upper half of the relief while
    /// still restricted to Grass and Dirt, but the splat rules classify
    /// exactly that high ground as Rock. The two filters could not both be
    /// satisfied and the scatter placed nothing at all (measured: 0/230).
    ///
    /// Letting the rock-colonising cushions onto rock is also simply
    /// right: lichen on bare stone is what lichen is for.
    pub fn biome_layers(self) -> Vec<u8> {
        match self {
            // The rock colonisers. Lichen skips manicured grass entirely -
            // it belongs on stone and thin dirt.
            Self::LichenPatch => vec![1, 2],
            // Moss and dwarf shrub take soil where there is soil and rock
            // where there is not.
            Self::MossPatch | Self::DwarfShrub => vec![0, 1, 2],
            // The in-water species (#914) carry NO splat allow-list: their
            // ground is at or below the waterline, and the splat rules were
            // never written with submerged terrain in mind. Pairing a
            // below-water band with a walkable-land allow-list is the exact
            // contradictory-filter shape that silently emptied two WS5
            // scatters - the depth band and the slope cutoff are the real
            // constraints here, so the allow-list stays open.
            Self::LilyPad | Self::ReedClump => vec![],
            // Everything else keeps the walkable-land pair, so cover never
            // sprouts on rock faces or the seabed.
            _ => vec![0, 1],
        }
    }

    /// Placement naturalness for this species' scatters (#912).
    ///
    /// Ground cover is where these dials show most - it is the tier with
    /// the instance count - and the differences between species are real
    /// botany rather than decoration:
    ///
    /// * **Clumping** tracks how the plant spreads. Rhizomatous and
    ///   colonising growth (reeds, moss, lichen) arrives in dense mats with
    ///   bare ground between; seed-dispersed tufts and flowers are patchy
    ///   but far less so.
    /// * **Slope cutoff** tracks what the plant can hold onto. Soil-rooted
    ///   cover gives up on a steep face well before an encrusting moss or
    ///   lichen does - those two *prefer* the rock the others can't take.
    /// * **Tilt** is generous throughout: a card prop standing perfectly
    ///   plumb is the single most obvious tell that a field was stamped.
    ///
    /// It also carries the species' **microbiome bands** (#913) - where it
    /// can live, as opposed to how it is arranged.
    ///
    /// Bands are expressed against the room's **dry relief** - the span
    /// from the water line up to the terrain's amplitude - not against raw
    /// metres and not against `height_scale` alone. Measured across seeds,
    /// dry land spans roughly 0–40 m above water, but that figure moves
    /// with both `height_scale` and how much of it the water covers, so a
    /// band in fixed metres zones one room correctly and every other room
    /// by accident.
    pub fn naturalness(self, height_scale: f32, water_y: f32) -> ScatterNaturalness {
        // Height of the tallest dry ground above the water line. Floored so
        // a nearly-drowned room cannot produce a zero-width band that
        // silently accepts nothing.
        let relief = (height_scale - water_y).max(1.0);
        let (clumping, tilt, max_slope_deg) = match self {
            // Rhizome mats - the densest clumping in the tier.
            Self::ReedClump => (0.72, 0.10, 26.0),
            // Lily rafts: pads drift together into dense colonies on the
            // stillest water. NO tilt - a leaning card on a flat water
            // surface dips a corner under and reads broken, not natural.
            // The slope limit is the *bed* under the pads: lilies root in
            // it, and a steeply shelving bed carries no colony.
            Self::LilyPad => (0.78, 0.0, 18.0),
            // Dune grass: wind-combed drifts along the strand line.
            Self::ShoreGrass => (0.52, 0.16, 30.0),
            // Encrusting colonies that spread from a hold: very clumped,
            // and the only cover that belongs on a steep face.
            Self::MossPatch => (0.70, 0.06, 58.0),
            Self::LichenPatch => (0.68, 0.05, 62.0),
            // Shade-followers: patchy with the light gaps.
            Self::FernClump => (0.58, 0.13, 34.0),
            // Woody cushions, spaced by competition for thin soil.
            Self::DwarfShrub => (0.44, 0.09, 40.0),
            // Seed-dispersed: drifts rather than mats.
            Self::Wildflower => (0.50, 0.16, 32.0),
            Self::GrassTuft => (0.55, 0.15, 36.0),
            Self::DryGrassTuft => (0.48, 0.15, 38.0),
        };
        // Microbiome bands (#913). Only where the band MEANS something for
        // the species - an unnecessary band is not free, because each one
        // narrows the ground a scatter can land on and so cuts its yield.
        //
        // `above_water_band` is relative to the water line, so it needs no
        // scaling; `altitude_band` is absolute world Y and is therefore
        // built from `height_scale`.
        // Fractions of the dry relief, so the zoning holds in a 40 m room
        // and a 200 m one alike.
        let above_water_band = match self {
            // The flagship riparian band: reeds stand at the water's edge -
            // and as of #914 they wade past it, the stand straddling the
            // waterline into the shallows (ground to 0.6 m below the
            // surface; the 1.5 m clump keeps its head dry). Held to a few
            // metres rather than a fraction - a reed bed is a reed bed
            // whatever the surrounding relief.
            Self::ReedClump => Some(Fp2([-0.6, 3.5])),
            // Floating pads over the shallow bed only: lilies root in it,
            // so genuinely deep water carries no pads - that depth cutoff
            // is what keeps the colony hugging the pool margins instead of
            // tiling the whole lake. The shallow end stops just under the
            // surface so a pad never beaches itself on ground the waves
            // expose.
            Self::LilyPad => Some(Fp2([-3.0, -0.25])),
            // Dune grass owns the strand line itself - the band the
            // ordinary grasses' Above-freeboard never quite reaches.
            Self::ShoreGrass => Some(Fp2([0.0, 2.5])),
            // Ferns want damp, shaded low ground - a skirt above the
            // shoreline rather than a hug of it.
            Self::FernClump => Some(Fp2([0.0, 0.30 * relief])),
            // Moss is the damp-loving cushion; it also climbs rock, so it
            // reaches higher than the ferns and the real constraint stays
            // its slope tolerance.
            Self::MossPatch => Some(Fp2([0.0, 0.45 * relief])),
            // Sun-bleached grass is the one species that should visibly NOT
            // crowd the waterline - it starts where the damp stops, which
            // is what makes the riparian edge read as an edge.
            Self::DryGrassTuft => Some(Fp2([0.25 * relief, 10_000.0])),
            _ => None,
        };
        // NO altitude FLOOR on ground cover, deliberately (#913).
        //
        // A floor and the biome allow-list pull against each other: the
        // splat rules classify high ground as Rock and then Snow, so a
        // floor pushes a species onto exactly the layers its allow-list
        // rejects, and the two filters can only both be satisfied on a
        // shrinking sliver. Measured, that is not a thinner patch - it is
        // an empty one (0/230, then a second at 0/207 after widening the
        // allow-list to chase it).
        //
        // A *ceiling* has no such conflict, because low ground is reliably
        // Grass and Dirt; that is why the tree treeline works and lives on
        // in `scatters::stand_naturalness`. Altitude zonation for this tier
        // already comes from the biome pools - lichen and dwarf shrub are
        // Tundra/Alpine/Boreal species - and from their slope tolerance,
        // which reaches the crags a floor was reaching for.
        let altitude_band = None;
        // How far a copy leans with the slope under it (#1765). The cover
        // that grows as a mat lies on the ground; tufts, ferns and flowers
        // lean half way, their foot on the slope and their blades still
        // reaching up; reeds grow straight up out of the bank, and a pad
        // floats level on the water.
        let ground_tilt = match self {
            Self::MossPatch | Self::LichenPatch | Self::DwarfShrub => 1.0,
            Self::ReedClump | Self::LilyPad => 0.0,
            Self::GrassTuft
            | Self::DryGrassTuft
            | Self::ShoreGrass
            | Self::Wildflower
            | Self::FernClump => 0.5,
        };

        ScatterNaturalness {
            clumping: Fp(clumping),
            // Soft rim on every patch: the tier's whole job is to read as
            // continuous, and overlapping patches only blend if their
            // edges are not circular cutouts.
            edge_falloff: Fp(1.2),
            // ≈0.82×–1.22×. Cards are flat, so size is most of what
            // distinguishes one instance from the next.
            scale_jitter: Fp(0.2),
            tilt_jitter: Fp(tilt),
            ground_tilt: Fp(ground_tilt),
            max_slope_deg: Some(Fp(max_slope_deg)),
            above_water_band,
            altitude_band,
            // One drawing for the whole carpet: the patches are cards, and
            // a second drawing would double their draw calls.
            individuals: 0,
        }
    }
}

use GroundCoverSpecies as S;

// Biome-weighted pools. Repetition is weighting, matching the tree-pool
// idiom; these are `const` items rather than inline literals because a slice
// built from const expressions is not promoted to `'static`.

const POOL_LUSH: &[GroundCoverSpecies] = &[S::GrassTuft, S::GrassTuft, S::Wildflower, S::FernClump];

// Shore grass owns the strand line (#914); ordinary grass holds the hinterland.
const POOL_COASTAL: &[GroundCoverSpecies] = &[
    S::GrassTuft,
    S::GrassTuft,
    S::ShoreGrass,
    S::ShoreGrass,
    S::DryGrassTuft,
    S::ReedClump,
];

const POOL_ALPINE: &[GroundCoverSpecies] =
    &[S::GrassTuft, S::DwarfShrub, S::MossPatch, S::LichenPatch];

// Tundra gets the lichen-and-dwarf-shrub cover the epic calls for.
const POOL_TUNDRA: &[GroundCoverSpecies] =
    &[S::LichenPatch, S::LichenPatch, S::DwarfShrub, S::MossPatch];

const POOL_ARID: &[GroundCoverSpecies] = &[S::DryGrassTuft, S::DryGrassTuft];

const POOL_VOLCANIC: &[GroundCoverSpecies] = &[S::DryGrassTuft];

// Jungle floor is fern-dominated, mossed in the damp.
const POOL_JUNGLE: &[GroundCoverSpecies] =
    &[S::FernClump, S::FernClump, S::GrassTuft, S::MossPatch];

const POOL_TEMPERATE_FOREST: &[GroundCoverSpecies] = &[
    S::GrassTuft,
    S::GrassTuft,
    S::FernClump,
    S::Wildflower,
    S::MossPatch,
];

// Mossy taiga floor under the conifers.
const POOL_BOREAL: &[GroundCoverSpecies] = &[
    S::MossPatch,
    S::MossPatch,
    S::GrassTuft,
    S::DwarfShrub,
    S::LichenPatch,
];

// Reed beds wading past the waterline, lily rafts floating beyond them (#914).
const POOL_WETLAND: &[GroundCoverSpecies] = &[
    S::ReedClump,
    S::ReedClump,
    S::LilyPad,
    S::LilyPad,
    S::GrassTuft,
    S::MossPatch,
];

// Wildflower-heavy, per the epic's meadow decision.
const POOL_MEADOW: &[GroundCoverSpecies] =
    &[S::Wildflower, S::Wildflower, S::GrassTuft, S::GrassTuft];

const POOL_SAVANNA: &[GroundCoverSpecies] = &[S::DryGrassTuft, S::DryGrassTuft, S::GrassTuft];

const POOL_BADLANDS: &[GroundCoverSpecies] = &[S::DryGrassTuft];

/// Never indexed - Glacial's count range is `(0, 0)`.
const POOL_GLACIAL: &[GroundCoverSpecies] = &[S::LichenPatch];

fn species_pool(biome: BiomeArchetype) -> &'static [GroundCoverSpecies] {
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

/// How many ground-cover scatters a room rolls, inclusive. Higher than the
/// tree ranges - the props are one to four parts apiece, so several
/// overlapping patches are what "everywhere" costs.
fn count_range(biome: BiomeArchetype) -> (u32, u32) {
    match biome {
        BiomeArchetype::Glacial => (0, 0),
        BiomeArchetype::Volcanic | BiomeArchetype::Badlands => (1, 2),
        BiomeArchetype::Arid => (1, 3),
        BiomeArchetype::Tundra | BiomeArchetype::Alpine => (2, 4),
        BiomeArchetype::Jungle
        | BiomeArchetype::Lush
        | BiomeArchetype::Meadow
        | BiomeArchetype::Wetland => (4, 5),
        _ => (3, 5),
    }
}

/// Instances per scatter for this biome - see the density-band constants.
fn density_range(biome: BiomeArchetype) -> (u32, u32) {
    match biome {
        BiomeArchetype::Glacial => DENSITY_NONE,
        BiomeArchetype::Volcanic | BiomeArchetype::Badlands | BiomeArchetype::Arid => {
            DENSITY_SPARSE
        }
        BiomeArchetype::Jungle
        | BiomeArchetype::Lush
        | BiomeArchetype::Meadow
        | BiomeArchetype::Wetland => DENSITY_LUSH,
        _ => DENSITY_MODERATE,
    }
}

/// One seeded ground-cover scatter.
#[derive(Clone, Copy, Debug)]
pub struct GroundCoverScatter {
    /// Which catalogue ground-cover prop this scatter instantiates.
    pub species: GroundCoverSpecies,
    /// Instances to place. The biome filter drops some samples, so the
    /// rendered count is typically lower.
    pub count: u32,
    /// Scatter circle centre in world XZ.
    pub center: [f32; 2],
    /// Scatter circle radius in world units.
    pub radius: f32,
    /// Per-scatter RNG seed for `Placement::Scatter::local_seed`.
    pub local_seed: u64,
}

/// Full set of seeded ground-cover scatters for a room - empty on Glacial.
#[derive(Clone, Debug, Default)]
pub struct GroundCoverScatters {
    pub scatters: Vec<GroundCoverScatter>,
}

impl GroundCoverScatters {
    pub fn from_scene(scene: &SceneCharacter, room_seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(room_seed ^ GROUNDCOVER_STREAM_SALT);
        derive(scene, &mut rng, room_seed)
    }
}

fn derive(scene: &SceneCharacter, rng: &mut ChaCha8Rng, room_seed: u64) -> GroundCoverScatters {
    let (lo, hi) = count_range(scene.biome);
    let n = sample_inclusive(rng, lo, hi);

    let pool = species_pool(scene.biome);
    let (dlo, dhi) = density_range(scene.biome);

    let mut scatters = Vec::with_capacity(n as usize);
    for i in 0..n {
        let species = pool[((unit_f32(rng) * pool.len() as f32) as usize).min(pool.len() - 1)];
        // Same 200 m centre box as the tree scatters, so a wide patch still
        // fits inside the playable terrain plane.
        let cx = range_f32(rng, -200.0, 200.0);
        let cz = range_f32(rng, -200.0, 200.0);
        // Wider than a tree stand: ground cover is meant to read as continuous
        // rather than as discrete clumps.
        let radius = range_f32(rng, 260.0, 460.0);
        let count = sample_inclusive(rng, dlo, dhi);
        // Salted as a whole: the first of the ground cover grew where the first
        // of the trees stood.
        let local_seed = (room_seed ^ GROUNDCOVER_STREAM_SALT)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((i as u64).wrapping_mul(GROUNDCOVER_LOCAL_SEED_SALT));
        scatters.push(GroundCoverScatter {
            species,
            count,
            center: [cx, cz],
            radius,
            local_seed,
        });
    }

    GroundCoverScatters { scatters }
}

/// `[lo, hi]` inclusive uniform sample, matching the sibling derivers'
/// inclusive-end convention.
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
        let a = GroundCoverScatters::from_scene(&scene, 42);
        let b = GroundCoverScatters::from_scene(&scene, 42);
        assert_eq!(a.scatters.len(), b.scatters.len());
        for (lhs, rhs) in a.scatters.iter().zip(b.scatters.iter()) {
            assert_eq!(lhs.species, rhs.species);
            assert_eq!(lhs.count, rhs.count);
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
                let gc = GroundCoverScatters::from_scene(&scene, s);
                let (lo, hi) = count_range(biome);
                assert!(
                    gc.scatters.len() as u32 >= lo && gc.scatters.len() as u32 <= hi,
                    "{biome:?} seed {s}: scatter count {} not in [{lo}, {hi}]",
                    gc.scatters.len()
                );
                let (dlo, dhi) = density_range(biome);
                for sc in &gc.scatters {
                    assert!(
                        species_pool(biome).contains(&sc.species),
                        "{biome:?} rolled out-of-pool species {:?}",
                        sc.species
                    );
                    assert!(
                        sc.count >= dlo && sc.count <= dhi,
                        "{biome:?} count {} outside density band [{dlo}, {dhi}]",
                        sc.count
                    );
                    assert!(sc.radius >= 260.0 && sc.radius <= 460.0);
                    assert!(sc.center[0].abs() <= 200.0 && sc.center[1].abs() <= 200.0);
                }
            }
        }
    }

    /// The epic's binding decision: Glacial stays lifeless.
    #[test]
    fn glacial_grows_nothing() {
        for s in 0u64..64 {
            let mut scene = SceneCharacter::for_seed(s);
            scene.biome = BiomeArchetype::Glacial;
            assert!(
                GroundCoverScatters::from_scene(&scene, s)
                    .scatters
                    .is_empty(),
                "Glacial seed {s} grew ground cover"
            );
        }
    }

    /// Tundra's cover is the lichen / dwarf-shrub mat the epic specifies, not
    /// grass.
    #[test]
    fn tundra_cover_is_lichen_and_dwarf_shrub() {
        for sp in POOL_TUNDRA {
            assert!(
                matches!(sp, S::LichenPatch | S::DwarfShrub | S::MossPatch),
                "tundra pool should not contain {sp:?}"
            );
        }
    }

    /// The #335 lesson, as a test: water placement is species-opt-in, so
    /// every species except the two aquatic ones must keep the Above
    /// relation and stay terrain-snapped.
    #[test]
    fn water_placement_is_species_opt_in() {
        use GroundCoverSpecies as S;
        let all = [
            S::GrassTuft,
            S::DryGrassTuft,
            S::Wildflower,
            S::FernClump,
            S::ReedClump,
            S::ShoreGrass,
            S::LilyPad,
            S::DwarfShrub,
            S::MossPatch,
            S::LichenPatch,
        ];
        for sp in all {
            match sp {
                S::LilyPad => {
                    assert_eq!(sp.water_relation(), WaterRelation::Below);
                    assert!(sp.floats_on_water());
                }
                S::ReedClump => {
                    assert_eq!(sp.water_relation(), WaterRelation::Both);
                    assert!(!sp.floats_on_water(), "reeds stand on the bed");
                }
                _ => {
                    assert_eq!(
                        sp.water_relation(),
                        WaterRelation::Above,
                        "{sp:?} must not inherit water placement"
                    );
                    assert!(!sp.floats_on_water());
                }
            }
        }
    }

    /// The WS5 contradictory-filter guard: a band that reaches below the
    /// waterline must never be paired with a splat allow-list, because
    /// submerged ground does not reliably splat as any walkable layer and
    /// the two filters together silently empty the scatter.
    #[test]
    fn below_water_bands_never_carry_a_splat_allow_list() {
        use GroundCoverSpecies as S;
        for sp in [
            S::GrassTuft,
            S::DryGrassTuft,
            S::Wildflower,
            S::FernClump,
            S::ReedClump,
            S::ShoreGrass,
            S::LilyPad,
            S::DwarfShrub,
            S::MossPatch,
            S::LichenPatch,
        ] {
            let n = sp.naturalness(40.0, 12.0);
            if let Some(Fp2([lo, _])) = n.above_water_band
                && lo < 0.0
            {
                assert!(
                    sp.biome_layers().is_empty(),
                    "{sp:?} pairs a below-water band with a splat allow-list \
                     - the contradiction that empties a scatter"
                );
            }
        }
    }

    /// Every pooled species must resolve in the catalogue, or the wiring layer
    /// would build nothing for it.
    #[test]
    fn every_pool_species_resolves_in_the_catalogue() {
        for biome in BiomeArchetype::ALL {
            for sp in species_pool(biome) {
                assert!(
                    crate::catalogue::by_slug(sp.slug()).is_some(),
                    "{biome:?} pools {:?} but slug `{}` is not registered",
                    sp,
                    sp.slug()
                );
            }
        }
    }

    /// A ground-cover scatter must not correlate with the tree scatter that
    /// shares the room seed - distinct stream salts are what keep the two
    /// layouts independent.
    #[test]
    fn layout_is_independent_of_the_tree_scatter() {
        let scene = SceneCharacter::for_seed(9);
        let gc = GroundCoverScatters::from_scene(&scene, 9);
        let trees = super::super::scatters::TreeScatters::from_scene(&scene, 9);
        for g in &gc.scatters {
            for t in &trees.scatters {
                assert_ne!(
                    g.local_seed, t.local_seed,
                    "ground cover shares a placement stream with a tree stand"
                );
            }
        }
    }
}
