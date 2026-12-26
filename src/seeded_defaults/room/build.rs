//! The DID-seeded room assembler: how a blank record becomes an inhabited
//! world.
//!
//! `RoomRecord::default_for_seed` used to live in `pds/room.rs` beside the
//! wire lexicon and the publish planner, which put a third of the terrain,
//! palette, scatter and settlement rules inside the file that defines the
//! record's serialised shape. They are different jobs with different
//! review needs: the record's shape is a compatibility contract with the
//! PDS, while this is the **determinism contract between peers** - every
//! client re-derives the same seeded room from the same DID, so a change
//! here changes what other people see standing in the same world (#1159).
//!
//! `RoomRecord::default_for_seed` and `default_for_did` remain, as one-line
//! forwarders into [`build_room`] and [`build_room_for_did`], so the sixty
//! or so call sites and every test keep the name they already use.
//!
//! Nothing here decides its own values: each rule is derived by a sibling
//! module of [`crate::seeded_defaults`] (palette, terrain, atmosphere,
//! scatters, siting, settlement, gateway, monument, audio) and this file
//! is where those derived shapes are *wired into a record* - the `apply_*`
//! helpers below are that wiring and nothing more.

use std::collections::HashMap;

use geodata::GeoSquare;

use crate::pace::Pace;
use crate::pds::COLLECTION;
use crate::pds::PrimCommon;
use crate::pds::contact_effects::ContactEffects;
use crate::pds::generator::{Generator, GeneratorKind, ParticleParams, Placement, WaterSurface};
use crate::pds::room::{DefaultLanding, Environment, RoomRecord, generator_entity_count};
use crate::pds::terrain::SovereignTerrainConfig;
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, Fp64, TransformData};
use crate::seeded_defaults::room::settlement::MEMBER_SINK;
use crate::world_builder::compile::scatter::SETTLEMENT_PROP;

/// Zero-configuration homeworld. When a client visits a DID whose owner
/// has never saved a custom record, this builds the canonical default
/// recipe on the fly - a base terrain plus a base water plane - so the
/// world builder always has something valid to compile.
///
/// Every seedable parameter (terrain seed, biome palette, water tint,
/// fog, clouds) is derived from the DID via `crate::seeded_defaults`,
/// so freshly-visited overlands are visibly distinct per owner without
/// requiring anyone to touch the editor. Authored records that have
/// been published to a PDS keep their stored values verbatim - the
/// seed pipeline only fills in the blank-record case here.
pub fn build_room_for_did(did: &str) -> RoomRecord {
    build_room(crate::seeded_defaults::fnv1a_64(did), did)
}

/// Per-instance entity ceiling for one seeded tree (#810). L-system
/// expansion is exponential in `iterations`, and the field census measured
/// 111 → 10,242 entities per tree across seeds - the deriver steps a
/// tree's iterations down until its measured expansion fits under this.
/// 1,600 keeps the lushest healthy species observed (~1,557/tree) intact
/// while amputating the order-of-magnitude outliers.
pub(crate) const TREE_ENTITY_BUDGET: u64 = 1_600;

/// Room-wide ceiling for **all** seeded vegetation entities - trees plus
/// ground cover - as Σ(scatter count × per-instance) (#810, #911).
///
/// ~8–10 % of seeds previously projected 300 k–978 k (the
/// `MAX_ROOM_ENTITIES` fail-stop is 500 k), which is a 1.4 fps slideshow
/// on wasm and the feed for the WebGL2 staging-pileup OOM (#811). 120 k
/// preserves the typical seeded region verbatim and scales down only the
/// outliers.
///
/// The two tiers share one ceiling rather than holding independent ones:
/// exceeding `MAX_ROOM_ENTITIES` makes the executor silently truncate and
/// abandon the rest of the placement queue - a hard visual cliff - so the
/// total is what has to be bounded. Sharing also lets the tiers trade
/// against each other: since #812 baked props into mesh buckets a tree
/// costs only a handful of entities, leaving most of this headroom for the
/// ground-cover tier that actually needs the instance count.
pub(crate) const ROOM_VEGETATION_ENTITY_BUDGET: u64 = 120_000;

/// How wide a seeded settlement's paths are (m, #1779): a footway.
const PATH_WIDTH: f32 = 2.5;

/// The cells of a seeded world's broken ground, as many to a repeat of the
/// ground's texture as keep one no larger than a step (#2091). The
/// generators' own defaults are about half that and read as paving for giants.
/// Baked mud's plates.
const CRACKED_PLATES: f64 = 14.0;
/// A scree's stones.
const SCREE_STONES: f64 = 34.0;
/// Cooled basalt's plates: the most the generator takes.
const BASALT_PLATES: f64 = 12.0;
/// Glacier ice's slabs, and how closely it is cracked.
const ICE_SCALE: f64 = 6.0;
const ICE_CRACKS: f64 = 8.0;

/// The generator a seeded world's gulls are placed by (#1782), and their
/// stream's salt.
pub(super) const GULLS: &str = "life_gulls";
const GULL_STREAM_SALT: u64 = 0x1782_6011_1782_6011;

/// How much of its dirt a seeded path shows at its middle (#1779), by the
/// biome the world grows: trampled snow shows its earth less than a meadow
/// path, which a dirt layer at full share would paint as a dark smear.
fn path_share(biome: crate::seeded_defaults::scene::BiomeArchetype) -> f32 {
    use crate::seeded_defaults::scene::BiomeArchetype::*;
    match biome {
        Glacial | Tundra | Alpine => 0.45,
        Arid | Badlands | Volcanic => 0.7,
        _ => 0.85,
    }
}

/// What one copy of the tree `tree` - catalogue species `slug` - costs in
/// entities, its L-system's iterations first stepped down until its
/// measured expansion fits under [`TREE_ENTITY_BUDGET`] (#810): its
/// expansion, or its node count for a species that is no L-system (the
/// fern, one turned card since #1711), as a ground-cover prop's. A grammar
/// error is left untouched and costs its node count - the spawn path skips
/// those generators.
fn fit_tree_budget(tree: &mut Generator, slug: &str) -> u64 {
    let mut per_tree = generator_entity_count(tree);
    if let GeneratorKind::LSystem {
        source_code,
        finalization_code,
        iterations,
        seed,
        angle,
        step,
        width,
        elasticity,
        tropism,
        ..
    } = &mut tree.kind
    {
        loop {
            match crate::world_builder::lsystem::lsystem_entity_estimate(
                source_code,
                finalization_code,
                *iterations,
                *seed,
                *angle,
                *step,
                *width,
                *elasticity,
                *tropism,
                slug,
            ) {
                Some(e) if e > TREE_ENTITY_BUDGET && *iterations > 2 => {
                    *iterations -= 1;
                }
                Some(e) => {
                    per_tree = e;
                    break;
                }
                None => break,
            }
        }
    }
    per_tree
}

/// Grid size of the derive-time proxy heightmap used for settlement
/// siting (#905). At the default 512-cell / ~2 m terrain this is a
/// ~10 m proxy cell - building-footprint scale, coarse enough that
/// the synchronous generation stays a low-single-digit-millisecond
/// cost inside `default_for_seed`.
const SETTLEMENT_PROXY_GRID: u32 = 96;

/// The terrain probe a seeded world's settlement is sited on (#905): the
/// proxy of the ground `terrain_cfg` generates, read as derived (#1704),
/// segmented against the water at `water_y`.
pub(super) fn settlement_probe(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
) -> crate::seeded_defaults::TerrainProbe {
    crate::seeded_defaults::TerrainProbe::new(
        &gen_jobs::run_heightmap_proxy(
            &crate::terrain::heightmap_params_as_derived(terrain_cfg),
            SETTLEMENT_PROXY_GRID,
        ),
        water_y,
        crate::seeded_defaults::BUILD_SLOPE_LIMIT,
    )
}

/// Build the seeded default room from a pre-computed seed - the
/// manual re-roll path. `seed` drives every derived value (terrain
/// shape, palette, atmosphere, scatters, landmark, audio, …), its source
/// among them (#1589): a quarter of seeds draw a square of real Berlin
/// ([`crate::seeded_defaults::RegionSource`]). `did` is kept only for the
/// per-species generator builders that take the local DID.
/// `default_for_did` is exactly `default_for_seed(fnv1a_64(did), did)`.
pub fn build_room(seed: u64, did: &str) -> RoomRecord {
    let berlin = crate::seeded_defaults::RegionSource::for_seed(seed).berlin_square();
    build_room_with_source(seed, did, berlin)
}

/// [`build_room`] on the ground `berlin` names, whatever `seed` draws: a
/// square of real Berlin, or the seed's own terrain for `None` - a re-roll
/// that keeps the room's square, or the login backdrop, which keeps to
/// the procedural.
///
/// On a Berlin square the city is the settlement (owner, 2026-10-09):
/// Berlin's buildings, seeded in the room's theme (#1647), stand where the
/// seeded settlement would have, its churches and museums
/// the landmarks. The gateway and the owner's monument stand near the
/// square's middle ([`crate::seeded_defaults::GatewaySpot::at_centre`]),
/// the landing in front of them; the seeded stands of trees and rocks and
/// the ground cover keep to Berlin's parks and woods.
pub fn build_room_with_source(seed: u64, did: &str, berlin: Option<GeoSquare>) -> RoomRecord {
    build_room_planned(seed, did, berlin).0
}

/// [`build_room_with_source`] with the settlement the world was planned as,
/// as its buildings were wired from it: which catalogue entry each
/// `landmark...` and `settlement_...` generator of the record was built
/// from, which the record does not say (#1910). The plan cannot be derived
/// again from the record - it was sited on the terrain's values before the
/// wire's grid (#1704). A Berlin square's plan is read for its landmark's
/// bearing alone, and none of it is wired.
pub(crate) fn build_room_planned(
    seed: u64,
    did: &str,
    berlin: Option<GeoSquare>,
) -> (RoomRecord, crate::seeded_defaults::SettlementPlan) {
    // Nothing to wait for, so it is done at the first asking.
    futures_lite::future::block_on(build_room_in_steps(seed, did, berlin, &mut Pace::at_once()))
}

/// [`build_room_for_did`] at a `pace` ([`build_room_in_steps`]).
pub(crate) async fn build_room_for_did_in_steps(did: &str, pace: &mut Pace) -> RoomRecord {
    let seed = crate::seeded_defaults::fnv1a_64(did);
    let berlin = crate::seeded_defaults::RegionSource::for_seed(seed).berlin_square();
    build_room_in_steps(seed, did, berlin, pace).await.0
}

/// [`build_room_planned`] at a `pace`: a world made ahead of a journey is
/// made beside somebody walking, and on the web the whole of it at once was a
/// fifth of a second standing still (#2100).
async fn build_room_in_steps(
    seed: u64,
    did: &str,
    berlin: Option<GeoSquare>,
    pace: &mut Pace,
) -> (RoomRecord, crate::seeded_defaults::SettlementPlan) {
    use crate::pds::generator::{
        AnimationFrameMode, EmitterShape, ParticleBlendMode, SimulationSpace, TextureFilter,
    };
    use crate::pds::texture::{
        SovereignMaterialSettings, SovereignRockConfig, SovereignTextureConfig,
    };
    use crate::pds::types::{BiomeFilter, ScatterBounds, WaterRelation};
    use crate::pds::{Fp2, TortureParams};
    use crate::seeded_defaults::{
        AmbientParticles, Atmosphere, BiomeTextures, RockScatters, RoomPalette, SceneCharacter,
        SettlementPlan, TerrainShape, TreeScatters, WaterDynamics,
    };

    let did_seed = seed;
    // A square of Berlin's land is the city whatever the seed would draw on
    // its own ground: its scene is the even draw (#1772), as the derived
    // layer's (`terrain::derived::fit::RoomScene`) - a square locked over a
    // re-rolled seed included.
    let scene = match berlin {
        Some(_) => SceneCharacter::even(did_seed),
        None => SceneCharacter::for_seed(did_seed),
    };
    // A procedural world stands at its signature hour (#1769), which takes
    // its light fields as its noon and lowers and reddens the sun itself:
    // its palette and atmosphere are derived for noon, the daylight bias's
    // own low sun left out. A Berlin square keeps the bias's light.
    let lit = match berlin {
        None => SceneCharacter {
            time_of_day_bias: 0.0,
            ..scene
        },
        Some(_) => scene,
    };
    let palette = RoomPalette::from_scene(&lit, did_seed);
    let shape = TerrainShape::from_scene(&scene, did_seed);
    let textures = BiomeTextures::from_scene(&scene, did_seed);
    let atmosphere = Atmosphere::from_scene(&lit, did_seed);
    let water_dynamics = WaterDynamics::from_scene(&scene, did_seed);
    let tree_scatters = TreeScatters::from_scene(&scene, did_seed);
    let rock_scatters = RockScatters::from_scene(&scene, did_seed);
    let ground_cover =
        crate::seeded_defaults::room::GroundCoverScatters::from_scene(&scene, did_seed);
    // A procedural world's signature hour (#1769) and climate (#1770): its
    // mood's hour, turned to its arrival once the landing stands, and its
    // biome's weather in spells on its own timeline - no storm under a dark
    // hour. A Berlin square has neither.
    let hour = berlin
        .is_none()
        .then(|| crate::seeded_defaults::SignatureHour::from_scene(&scene, did_seed));
    let climate = hour.map(|hour| {
        crate::seeded_defaults::room::climate::Climate::from_scene(
            &scene,
            did_seed,
            hour.mood.is_dark(),
        )
    });
    let ambient_particles =
        AmbientParticles::under(&scene, did_seed, climate.map(|climate| climate.kind));

    let mut terrain_cfg = SovereignTerrainConfig {
        seed: did_seed,
        ..SovereignTerrainConfig::default()
    };
    apply_shape_to_terrain_config(&shape, &mut terrain_cfg);
    apply_palette_to_material(&palette, &mut terrain_cfg.material);
    apply_shape_to_material(&shape, berlin.is_some(), &mut terrain_cfg.material);
    apply_textures_to_material(&textures, &mut terrain_cfg.material);
    apply_biome_signature_surface(scene.biome, did_seed, &palette, &mut terrain_cfg.material);
    // The world's grass (#1703): its colours its own grass layer's, how it
    // grows - dryness, height, width, clumps, flowers - its biome's, all
    // varied per seed; and its ground cover's grass and wildflower cards
    // tinted to it below.
    let seeded_grass =
        crate::seeded_defaults::room::SeededGrass::from_scene(&scene, &palette, did_seed);
    terrain_cfg.grass = seeded_grass.config.clone();

    // Terrain-aware settlement siting (#905): a low-resolution proxy
    // of the heightmap this config generates, segmented into buildable
    // flat regions - and the ground the scatters' bands are relaxed
    // against below. Deterministic from the config, so peers derive
    // identical rooms. Read as derived, before the wire's grid (#1704):
    // every seeded layout was cut against this ground, and what the probe
    // decides is kept in the record. The water level uses the same
    // fraction × height-scale product the Water child below places its
    // surface at.
    let seeded_water_y = shape.water_level_fraction * shape.height_scale;
    pace.rest().await;
    let terrain_probe = settlement_probe(&terrain_cfg, seeded_water_y);
    pace.rest().await;

    let mut water_surface = WaterSurface {
        shallow_color: Fp4(palette.water_shallow),
        deep_color: Fp4(palette.water_deep),
        ..WaterSurface::default()
    };
    apply_water_dynamics(&water_dynamics, &mut water_surface);
    // A signature lake's water (#1793) is the sea's, calmer and deep.
    let lake_surface = {
        use crate::seeded_defaults::room::lake::{CALM, DEEP};
        let mut surface = water_surface.clone();
        surface.wave_scale = Fp(surface.wave_scale.0 * CALM);
        surface.foam_amount = Fp(surface.foam_amount.0 * CALM);
        surface.shallow_color.0[3] = surface.shallow_color.0[3].max(DEEP);
        surface
    };

    // Strict scheme: a single named generator describes the whole
    // region. Terrain sits at the root (only valid position for
    // Terrain) and the room's water is a child of it (only valid
    // position for Water). Saving `base_terrain` to inventory now
    // captures the entire homeworld - heightmap + water - as one
    // portable blueprint.
    let mut base_region = Generator::from_kind(GeneratorKind::Terrain(terrain_cfg));
    // Water altitude is the seeded `water_level_fraction` of the
    // seeded `height_scale` (`seeded_water_y`, computed above for
    // the terrain probe). Expressed as a fraction so a tall craggy
    // room and a short rolling room can both read as "30 %
    // submerged" - the absolute Y differs but the proportion of
    // land vs water stays meaningful. Archetype + biome biases
    // happen inside `TerrainShape::from_scene`.
    base_region.children.push(Generator {
        kind: GeneratorKind::Water {
            surface: water_surface,
        },
        transform: TransformData {
            translation: Fp3([0.0, seeded_water_y, 0.0]),
            ..TransformData::default()
        },
        children: Vec::new(),
        audio: crate::pds::SovereignAudioConfig::None,
        spin: None,
        slide: None,
        swell: None,
        light: None,
        sound: None,
    });

    // Seeded rooms grow no road network: the RoadNetwork generator (and
    // its lot-building layer) is editor-opt-in only - the road graph +
    // up-to-hundreds of lot buildings are too heavy for a good default
    // room on wasm. Rooms that already carry a RoadNetwork child (saved
    // or authored) still mesh and populate as before.

    let mut generators = HashMap::new();
    generators.insert("base_terrain".to_string(), base_region);

    let mut placements = vec![Placement::Absolute {
        generator_ref: "base_terrain".to_string(),
        transform: TransformData::default(),
        snap_to_terrain: false,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    }];

    // Seeded tree scatters: one named generator per scatter (so
    // each scatter's species + `iterations_delta` actually affect
    // what gets compiled) plus a matching `Placement::Scatter`
    // referencing it with a grass-and-dirt-above-water biome
    // filter so trees land on walkable land, not rock faces or
    // the seabed.
    //
    // Two passes (#810): first build every scatter's tree and measure its
    // per-instance spawn cost (stepping iterations down under the
    // per-tree budget), then scale the scatter counts against the room
    // budget before any placement is pushed. The measurement is
    // deterministic from the seed, so peers derive identical rooms.
    let mut pending_tree_scatters = Vec::with_capacity(tree_scatters.scatters.len());
    for scatter in tree_scatters.scatters.iter() {
        let Some(species_entry) = crate::catalogue::by_slug(scatter.species.slug()) else {
            // Pool slugs are compile-time constants verified by the
            // landmark/scatter tests; an unresolved slug means a
            // catalogue rename and is safest skipped.
            continue;
        };
        let mut tree_gen = species_entry.build(did);
        // Apply this stand's material re-skin (#910). Purely a material
        // edit - geometry is untouched, so the L-system mesh cache
        // (keyed on the geometry fingerprint) still shares one derivation
        // across every variant of a species, while the separate material
        // cache keeps the variants' textures apart.
        if let GeneratorKind::LSystem { materials, .. } = &mut tree_gen.kind {
            crate::catalogue::items::plants::variant::apply_named(
                species_entry.variants(),
                scatter.variant,
                materials,
            );
        }
        // A species that is not an L-system - the fern, one turned card
        // since #1711 - has no iterations to step or expansion to measure:
        // the stand's `iterations_delta` and re-skin pass it by (no pool
        // names a variant for one; `scatters` guards that).
        if let GeneratorKind::LSystem { iterations, .. } = &mut tree_gen.kind {
            // The deriver only ever emits delta ∈ {-1, 0, +1}, but a
            // single step is enough to blow the exponential expansion up
            // an order of magnitude on lush species (#810 census:
            // 111 → 10,242 entities/tree across seeds), so the budget is
            // enforced by *measuring* the expansion below, not assumed
            // from the band. Clamp to ≥ 2 as belt-and-braces against
            // future catalogue tweaks, and to the record sanitiser's cap
            // (#1497): a species that ships at the cap (`lsys_birch`, 12)
            // would otherwise derive a year past it here, while every
            // fetched copy of the room is clamped back to it.
            *iterations = (*iterations as i32 + scatter.iterations_delta).clamp(
                2,
                crate::pds::sanitize::limits::MAX_LSYSTEM_ITERATIONS as i32,
            ) as u32;
        }
        let per_tree_entities = fit_tree_budget(&mut tree_gen, scatter.species.slug());
        pending_tree_scatters.push((scatter, tree_gen, per_tree_entities));
        pace.rest().await;
    }

    // A farm's orchard (#1791): its theme's fruit tree, measured as a
    // stand's, its every tree reserved from the budget below whether or not
    // its ground is found - the world's other draws come before it is sited.
    let farm = crate::seeded_defaults::room::fields::farm(scene.theme, scene.biome, scene.landform)
        .filter(|_| berlin.is_none());
    let orchard_tree = farm.and_then(|farm| farm.orchard).and_then(|slug| {
        let mut tree = crate::catalogue::by_slug(slug)?.build(did);
        let per_tree = fit_tree_budget(&mut tree, slug);
        Some((tree, per_tree))
    });
    let orchard_reserve = orchard_tree.as_ref().map_or(0, |(_, per_tree)| {
        u64::from(
            crate::seeded_defaults::room::fields::ORCHARD_TREES
                * crate::seeded_defaults::room::fields::ORCHARD_ROWS,
        ) * per_tree
    });

    // Ground-cover tier (#911): the cheap card props below the trees.
    // These are primitive trees, not grammars, so their per-instance cost
    // is just the node count - exact, and no iteration stepping needed.
    let mut pending_ground_cover = Vec::with_capacity(ground_cover.scatters.len());
    let mut tint = seeded_grass.tint();
    for scatter in ground_cover.scatters.iter() {
        let Some(entry) = crate::catalogue::by_slug(scatter.species.slug()) else {
            // Pool slugs are compile-time constants guarded by the
            // deriver's catalogue-resolution test.
            continue;
        };
        let mut built = entry.build(did);
        tint.apply(scatter.species, &mut built);
        let per_instance = generator_entity_count(&built);
        pending_ground_cover.push((scatter, built, per_instance));
    }

    // #810/#911 room budget: if the measured projection exceeds the shared
    // vegetation ceiling (dense biome × several lush scatters), scale every
    // scatter's count proportionally - both tiers thin uniformly instead of
    // one scatter vanishing or one tier starving the other. `max(1)` keeps
    // each stand and patch present so the biome still reads.
    let tree_projected: u64 = pending_tree_scatters
        .iter()
        .map(|(s, _, per_tree)| u64::from(s.count) * per_tree)
        .sum();
    let cover_projected: u64 = pending_ground_cover
        .iter()
        .map(|(s, _, per_instance)| u64::from(s.count) * per_instance)
        .sum();
    let projected = tree_projected.saturating_add(cover_projected);
    // The woods (#2090) are planted from the same trees: their part is kept
    // back as the orchard's is. A Berlin square has none.
    let woods_reserve = match berlin {
        Some(_) => 0,
        None => crate::seeded_defaults::room::woods::MOST_ENTITIES,
    };
    let budget = ROOM_VEGETATION_ENTITY_BUDGET
        .saturating_sub(orchard_reserve)
        .saturating_sub(woods_reserve);
    let scale = if projected > budget {
        budget as f64 / projected as f64
    } else {
        1.0
    };
    // The first stand whose tree stands as a giant, for the signature
    // feature (#1781).
    let giant_tree = pending_tree_scatters
        .iter()
        .position(|(scatter, _, _)| {
            crate::seeded_defaults::room::feature::stands_as_giant(scatter.species.slug())
        })
        .map(|idx| format!("tree_scatter_{idx}"));
    // What the woods are planted with (#2090), once their ground is chosen.
    let stands: Vec<(crate::seeded_defaults::TreeSpecies, u64)> = pending_tree_scatters
        .iter()
        .map(|(scatter, _, per_tree)| (scatter.species, *per_tree))
        .collect();
    let strewn = crate::seeded_defaults::room::woods::strewn(scene.biome);
    // Each stand's count with nothing taken from it for the woods.
    let mut whole_stands = std::collections::BTreeMap::new();
    for (idx, (scatter, tree_gen, _)) in pending_tree_scatters.into_iter().enumerate() {
        let whole = ((f64::from(scatter.count) * scale) as u32).max(1);
        let count = ((f64::from(scatter.count) * scale * strewn) as u32).max(1);
        let scatter_gen_name = format!("tree_scatter_{idx}");
        whole_stands.insert(scatter_gen_name.clone(), whole);
        generators.insert(scatter_gen_name.clone(), tree_gen);
        placements.push(Placement::Scatter {
            generator_ref: scatter_gen_name,
            bounds: ScatterBounds::Circle {
                center: Fp2(scatter.center),
                radius: Fp(scatter.radius),
            },
            count,
            local_seed: scatter.local_seed,
            biome_filter: BiomeFilter {
                // 0=Grass, 1=Dirt (walkable land layers).
                biomes: vec![0, 1],
                water: WaterRelation::Above,
            },
            snap_to_terrain: true,
            random_yaw: true,
            // Keep wild trees out of the built-up urban district.
            avoid_urban: true,
            float_on_water: false,
            naturalness: {
                let mut n = crate::seeded_defaults::room::scatters::stand_naturalness(
                    scatter.species,
                    shape.height_scale,
                    seeded_water_y,
                );
                terrain_probe.relax_unsatisfiable_bands(&mut n, scatter.center, scatter.radius);
                n
            },
        });
    }

    for (idx, (scatter, cover_gen, _)) in pending_ground_cover.into_iter().enumerate() {
        let count = ((f64::from(scatter.count) * scale) as u32).max(1);
        let cover_gen_name = format!("ground_cover_{idx}");
        generators.insert(cover_gen_name.clone(), cover_gen);
        placements.push(Placement::Scatter {
            generator_ref: cover_gen_name,
            bounds: ScatterBounds::Circle {
                center: Fp2(scatter.center),
                radius: Fp(scatter.radius),
            },
            count,
            local_seed: scatter.local_seed,
            biome_filter: BiomeFilter {
                // Per-species (#913): the rock-colonising cushions are
                // allowed onto Rock, everything else keeps the walkable
                // land pair. A uniform Grass+Dirt list contradicted the
                // altitude bands, since high ground splats as Rock.
                biomes: scatter.species.biome_layers(),
                // Per-species too (#914): Above stays the default, and
                // only the aquatic cover (lilies, wading reeds) opts
                // into the water - the #335 lesson.
                water: scatter.species.water_relation(),
            },
            snap_to_terrain: true,
            random_yaw: true,
            // Unlike trees, ground cover is *welcome* in the settlement:
            // grass between the buildings is what makes a town look
            // planted rather than dropped onto bare ground.
            avoid_urban: false,
            // Species-opt-in water placement (#914/#335): only the
            // floating cover (lily pads) rides the water surface.
            float_on_water: scatter.species.floats_on_water(),
            naturalness: {
                let mut n = scatter
                    .species
                    .naturalness(shape.height_scale, seeded_water_y);
                // Habitat bands (#914) are exempt from relaxation: a
                // shoreline or shallows band covering a sliver of the
                // disc is the band working, not the band unsatisfiable
                // - see `water_band_is_habitat`.
                if !scatter.species.water_band_is_habitat() {
                    terrain_probe.relax_unsatisfiable_bands(&mut n, scatter.center, scatter.radius);
                }
                n
            },
        });
    }

    // Seeded boulder scatters: one per-room boulder design (a
    // low-res icosphere sheared by taper/twist so it reads hewn,
    // coloured from the palette's rock channels) scattered across
    // dirt-and-rock ground. The trees' biome filter excludes rock
    // faces; boulders invert that and *prefer* them.
    let boulder = Generator::from_kind(GeneratorKind::Sphere {
        radius: Fp(rock_scatters.boulder_radius),
        resolution: 1,
        common: PrimCommon {
            // Solid: a walk-through boulder breaks the fiction the
            // moment someone drives into one.
            solid: true,
            material: SovereignMaterialSettings {
                base_color: Fp3(palette.rock_stone),
                roughness: Fp(0.95),
                uv_scale: Fp(1.5),
                texture: SovereignTextureConfig::Rock(SovereignRockConfig {
                    color_light: Fp3(palette.rock_stone),
                    color_dark: Fp3(palette.rock_gap),
                    ..Default::default()
                }),
                ..Default::default()
            },
            torture: TortureParams {
                twist: Fp(rock_scatters.boulder_twist),
                taper: Fp2([rock_scatters.boulder_taper, rock_scatters.boulder_taper]),
                ..Default::default()
            },
            ..Default::default()
        },
    });
    generators.insert("boulder".to_string(), boulder);
    for rock in rock_scatters.scatters.iter() {
        placements.push(Placement::Scatter {
            generator_ref: "boulder".to_string(),
            bounds: ScatterBounds::Circle {
                center: Fp2(rock.center),
                radius: Fp(rock.radius),
            },
            count: rock.count,
            local_seed: rock.local_seed,
            biome_filter: BiomeFilter {
                // 1=Dirt, 2=Rock - boulders avoid manicured grass.
                biomes: vec![1, 2],
                water: WaterRelation::Above,
            },
            snap_to_terrain: true,
            random_yaw: true,
            // Keep boulders out of the built-up urban district.
            avoid_urban: true,
            float_on_water: false,
            naturalness: crate::seeded_defaults::room::rocks::field_naturalness(),
        });
    }

    // Seeded ambient particles: one biome-mood emitter (fireflies /
    // snow / embers / dust / mist) centred on spawn. Spec numbers
    // are pre-clamped to the particle sanitiser budget.
    let p = &ambient_particles;
    let particle_gen =
        Generator::from_kind(GeneratorKind::ParticleSystem(Box::new(ParticleParams {
            emitter_shape: EmitterShape::Box {
                half_extents: Fp3(p.emitter_half_extents),
            },
            rate_per_second: Fp(p.rate_per_second),
            burst_count: 0,
            max_particles: p.max_particles,
            looping: true,
            duration: Fp(10.0),
            lifetime_min: Fp(p.lifetime.0),
            lifetime_max: Fp(p.lifetime.1),
            speed_min: Fp(p.speed.0),
            speed_max: Fp(p.speed.1),
            gravity_multiplier: Fp(p.gravity_multiplier),
            acceleration: Fp3(p.acceleration),
            linear_drag: Fp(p.linear_drag),
            start_size: Fp(p.start_size),
            end_size: Fp(p.end_size),
            start_color: Fp4(p.start_color),
            end_color: Fp4(p.end_color),
            blend_mode: if p.additive {
                ParticleBlendMode::Additive
            } else {
                ParticleBlendMode::Alpha
            },
            billboard: true,
            simulation_space: SimulationSpace::World,
            inherit_velocity: Fp(0.0),
            collide_terrain: false,
            collide_water: false,
            collide_colliders: false,
            bounce: Fp(0.0),
            friction: Fp(0.0),
            seed: p.seed,
            texture: None,
            // Atlas dims are derived at compile time from the sprite's
            // variant grid, so the record leaves this `None`.
            texture_atlas: None,
            // Every mood sprite bakes a variant atlas; draw one per particle.
            frame_mode: AnimationFrameMode::RandomFrame,
            texture_filter: TextureFilter::default(),
            procedural_texture: p.sprite_texture(),
            fire: None,
        })));
    generators.insert("ambient_particles".to_string(), particle_gen);
    placements.push(Placement::Absolute {
        generator_ref: "ambient_particles".to_string(),
        transform: TransformData {
            translation: Fp3([0.0, p.emitter_y, 0.0]),
            ..TransformData::default()
        },
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    });

    // Seeded settlement, sited on the terrain (#905): the plan places
    // its clusters inside the probe's buildable flat regions - one
    // primary landmark cluster (kept under the historical "landmark"
    // generator name the gateway and compile layers key on), an
    // optional second landmark cluster on naturally-partitioned
    // landforms, and small clusters in leftover regions. A Shape-grammar
    // building draws with its member's own seed, carried on its placement
    // (#1514), so two users - and two buildings of one entry - see
    // different derivations; every member snaps to terrain with its own
    // water clearance.
    //
    // Built once here and reused by the gateway wiring below, which
    // anchors the gate to the primary landmark.
    // A world on its own ground keeps the best of a few plans (#1778); a
    // Berlin square reads only its first plan's landmark bearing.
    pace.rest().await;
    let mut settlement_plan = match berlin {
        None => SettlementPlan::best_sited_in_steps(&scene, did_seed, &terrain_probe, pace).await,
        Some(_) => SettlementPlan::from_scene_sited(&scene, did_seed, &terrain_probe),
    };
    pace.rest().await;

    // Where the social gateway and the owner monument stand (both wired
    // below), worked out before the settlement is: its paths keep off both.
    let viewpoint = settlement_plan.viewpoint.filter(|_| berlin.is_none());
    // Drawn from the world's seed among its theme's own and its kindred
    // themes' (#1783); a Berlin square's its own, as its fixture pins it.
    let pool_seed = berlin.is_none().then_some(did_seed);
    let gateway =
        crate::seeded_defaults::room::gateway::gateway_entry(scene.theme, pool_seed).map(|entry| {
            let gate_clearance = entry.footprint().clearance;
            let primary_landmark = settlement_plan.primary_landmark();
            let spot = match berlin {
                None => match &viewpoint {
                    Some(viewpoint) => crate::seeded_defaults::GatewaySpot::at_viewpoint(viewpoint),
                    None => crate::seeded_defaults::GatewaySpot::for_landmark(
                        primary_landmark.offset,
                        primary_landmark.clearance,
                        gate_clearance,
                    ),
                },
                // On the bearing the landmark would have stood on, as it stood
                // before its ground was read (#1773), north where it stands on
                // the origin.
                Some(_) => {
                    let [x, z] = settlement_plan.unfitted_landmark;
                    let length = x.hypot(z);
                    let bearing = if length > 1e-3 {
                        [x / length, z / length]
                    } else {
                        [0.0, -1.0]
                    };
                    crate::seeded_defaults::GatewaySpot::at_centre(bearing, gate_clearance)
                }
            };
            (entry, spot)
        });
    // The monument stands beside the gate, so a world without one goes
    // without (see the wiring below).
    let monument = gateway.as_ref().and_then(|(gate_entry, spot)| {
        let entry = crate::seeded_defaults::room::monument::monument_entry(scene.theme, pool_seed)?;
        let clearance = entry.footprint().clearance;
        let mspot = match &viewpoint {
            Some(viewpoint) => crate::seeded_defaults::MonumentSpot::at_viewpoint(viewpoint),
            None => crate::seeded_defaults::MonumentSpot::beside_gate(
                spot,
                gate_entry.footprint().clearance,
                clearance,
                did,
            ),
        };
        Some((entry, mspot))
    });

    // The world's banner on its standard (#1783), at a viewpoint only. A Berlin square has none -
    // its placements are pinned - though it has a banner to fly.
    let banner = match (&viewpoint, &gateway) {
        (Some(viewpoint), Some(_)) => crate::catalogue::by_slug("world_banner").map(|entry| {
            let spot = crate::seeded_defaults::MonumentSpot::banner_at_viewpoint(viewpoint);
            (entry, spot)
        }),
        _ => None,
    };

    // The settlement's paths (#1779): routed on the probe from a
    // viewpoint's landing down the view to the landmark, across to the
    // gate and on to every building, which turns each to front onto its
    // own, and lined with props (#1780) - both before the settlement is
    // wired - and painted on the terrain the record carries, below. A
    // Berlin square keeps its streets.
    let paths =
        match (&viewpoint, &gateway) {
            (Some(viewpoint), Some((entry, spot))) => {
                let mut forecourt: Vec<([f32; 2], f32)> = monument
                    .iter()
                    .chain(&banner)
                    .map(|(entry, mspot)| (mspot.offset, entry.footprint().clearance))
                    .collect();
                let gate = (spot.offset, entry.footprint().clearance);
                let mut lines = crate::seeded_defaults::room::paths::route_plan(
                    &terrain_probe,
                    &mut settlement_plan,
                    viewpoint.landing,
                    gate,
                    &forecourt,
                );
                pace.rest().await;
                forecourt.push(gate);
                // And off the visitor (#2092): the way to a gate a few steps off
                // had its first bench at their elbow.
                forecourt.push((
                    viewpoint.landing,
                    crate::seeded_defaults::room::viewpoint::LANDING_SPOT,
                ));
                crate::seeded_defaults::room::lining::line_paths(
                    &terrain_probe,
                    &mut settlement_plan,
                    &scene,
                    did_seed,
                    &lines,
                    PATH_WIDTH,
                    &forecourt,
                );
                pace.rest().await;
                // The world's signature feature (#1781), clear of all that now
                // stands and of the view down to the landmark: placed after the
                // gate and the monument, below.
                let mut keep_off = forecourt;
                let landmark = settlement_plan.primary_landmark();
                keep_off.extend(viewpoint.keep_outs(landmark.offset, landmark.ground_radius()));
                for cluster in &settlement_plan.clusters {
                    let members = cluster.landmark.iter().chain(&cluster.secondaries);
                    keep_off.extend(
                        members
                            .chain(&cluster.props)
                            .map(|member| (member.offset, member.ground_radius())),
                    );
                }
                let feature = crate::seeded_defaults::room::feature::choose(
                    &terrain_probe,
                    &scene,
                    did_seed,
                    giant_tree.is_some(),
                    viewpoint,
                    &crate::seeded_defaults::room::feature::KeepClear {
                        stands: &keep_off,
                        paths: &lines,
                        width: PATH_WIDTH,
                    },
                );
                pace.rest().await;
                // A place for every craft (#1782), near the arrival and clear of
                // all of that and of the feature, a farm's fields and its
                // orchard (#1791), and a hamlet along a path or a lane of its
                // own (#1797), each clear of those before it: wired below.
                let (crafts, farm, hamlet, woods) =
                    {
                        use crate::seeded_defaults::room::crafts::{Ground, Kept, Siting, site};
                        let mut kept: Vec<Ground> = keep_off
                            .iter()
                            .map(|&(at, r)| Ground::disc(at, r))
                            .collect();
                        kept.extend(lines.iter().flat_map(|line| line.windows(2)).map(|pair| {
                            Ground {
                                a: pair[0],
                                b: pair[1],
                                r: PATH_WIDTH * 0.5,
                            }
                        }));
                        kept.extend(
                            feature
                                .as_ref()
                                .map(|feature| Ground::disc(feature.at, feature.radius)),
                        );
                        let served: Vec<crate::catalogue::Craft> = settlement_plan
                            .clusters
                            .iter()
                            .flat_map(|cluster| {
                                cluster
                                    .landmark
                                    .iter()
                                    .chain(&cluster.secondaries)
                                    .chain(&cluster.props)
                            })
                            .filter_map(|member| crate::catalogue::by_slug(member.slug)?.serves())
                            .collect();
                        let mut siting = Siting {
                            probe: &terrain_probe,
                            view: viewpoint,
                            kept: Kept(kept),
                            wind: atmosphere.cloud_wind_dir,
                            theme: scene.theme,
                        };
                        let crafts = site(&mut siting, &served);
                        pace.rest().await;
                        // Under the snow line the ground's bands draw.
                        let snow_y = shape.splat_rules[3].height_min * shape.height_scale;
                        let farm = farm
                            .map(|farm| {
                                crate::seeded_defaults::room::fields::site(
                                    &mut siting,
                                    &farm,
                                    did_seed,
                                    snow_y,
                                )
                            })
                            .unwrap_or_default();
                        pace.rest().await;
                        let landmark = settlement_plan.primary_landmark();
                        let hamlet = crate::seeded_defaults::room::hamlet::site(
                            &terrain_probe,
                            viewpoint.landing,
                            (landmark.offset, landmark.ground_radius()),
                            &lines,
                            PATH_WIDTH,
                            &siting.kept,
                            &scene,
                            did_seed,
                        );
                        pace.rest().await;
                        // The woods last (#2090), on what ground is left.
                        let mut kept = siting.kept;
                        kept.0
                            .extend(hamlet.as_ref().and_then(|hamlet| hamlet.lane).map(
                                |[a, b]| Ground {
                                    a,
                                    b,
                                    r: PATH_WIDTH * 0.5,
                                },
                            ));
                        let species: Vec<_> = stands.iter().map(|(species, _)| *species).collect();
                        let woods = crate::seeded_defaults::room::woods::choose(
                            &crate::seeded_defaults::room::woods::Land {
                                probe: &terrain_probe,
                                view: viewpoint,
                                landmark: (landmark.offset, landmark.ground_radius()),
                                kept: &kept,
                                treeline: crate::seeded_defaults::room::woods::treeline(
                                    shape.height_scale,
                                    seeded_water_y,
                                ),
                            },
                            scene.biome,
                            &species,
                            did_seed,
                        );
                        (crafts, farm, hamlet, woods)
                    };
                // Its lane is one more path.
                lines.extend(
                    hamlet
                        .as_ref()
                        .and_then(|hamlet| hamlet.lane)
                        .map(Vec::from),
                );
                Some((lines, feature, crafts, farm, hamlet, woods))
            }
            _ => None,
        };
    let (paths, feature, crafts, farm, hamlet, woods) = match paths {
        Some((lines, feature, crafts, farm, hamlet, woods)) => {
            (Some(lines), feature, crafts, farm, hamlet, woods)
        }
        None => (
            None,
            None,
            Default::default(),
            Default::default(),
            None,
            Vec::new(),
        ),
    };
    pace.rest().await;

    // A Berlin square is its own settlement (see the docs above): only its
    // landmark's bearing is kept, for the gate's.
    if berlin.is_none() {
        let (prosperity, escalation) = (scene.prosperity, scene.escalation);
        for (ci, cluster) in settlement_plan.clusters.iter().enumerate() {
            if let Some(landmark) = &cluster.landmark {
                let name = if ci == 0 {
                    "landmark".to_string()
                } else {
                    format!("landmark_{ci}")
                };
                wire_settlement_member(
                    landmark,
                    &name,
                    did,
                    prosperity,
                    escalation,
                    &mut generators,
                    &mut placements,
                );
            }
            for (i, member) in cluster.secondaries.iter().enumerate() {
                pace.rest().await;
                let name = if ci == 0 {
                    format!("settlement_secondary_{i}")
                } else {
                    format!("settlement_c{ci}_secondary_{i}")
                };
                wire_settlement_member(
                    member,
                    &name,
                    did,
                    prosperity,
                    escalation,
                    &mut generators,
                    &mut placements,
                );
            }
            // Props are sampled with replacement, so the same prop can
            // recur (within and across clusters). Share one generator per
            // distinct prop slug (named by slug) and reference it from
            // each copy's placement - the compiler bakes that mesh once
            // and instances it, instead of carrying a near-duplicate
            // Region Asset per copy (mirrors the lot-building layer).
            for member in &cluster.props {
                pace.rest().await;
                let name = format!("{SETTLEMENT_PROP}{}", member.slug);
                if !generators.contains_key(&name) {
                    let Some(prop_gen) =
                        build_member_generator(member, did, prosperity, escalation)
                    else {
                        continue;
                    };
                    generators.insert(name.clone(), prop_gen);
                }
                let grammar = generators[&name].draws_a_grammar();
                placements.push(member_placement(name, member, grammar));
            }
        }
        // The hamlet's houses (#1797): one set of its theme's detached house.
        if let Some(hamlet) = &hamlet {
            generators.insert(
                crate::seeded_defaults::room::hamlet::HAMLET.to_string(),
                hamlet.generator(prosperity, escalation),
            );
            placements.push(hamlet.placement());
        }
    }

    // Social gateway (#747, relocated #774, per-theme #749-772): every
    // seeded room gets one gate. The theme's bespoke gateway wins via
    // `entries_for(theme, Gateway)`; every `ThemeArchetype` has one, so
    // the `civic_gateway` cross-theme fallback below is only reached if
    // a future theme ships without a gate. A world on its own ground
    // arrives at its viewpoint (#1777): out at the settlement's edge,
    // looking at the landmark, the gate and the monument where the world's
    // layout of the arrival stands them (#2092).
    // Where the plan found none, the gate is a gatehouse on the
    // origin->landmark approach and the landing sits just in front of it
    // facing the settlement, as it always was. (Caveat: the gate is
    // water-avoiding, so on a soaked bearing the compile can walk it off the
    // recorded landing; a viewpoint's landing walks too, and turns to its
    // landmark where either was walked - `compile::landing_on`.) Where both
    // stand was worked out above, for the paths.
    let mut default_landing = None;
    pace.rest().await;
    if let Some((entry, spot)) = gateway {
        let gate_clearance = entry.footprint().clearance;
        let mut gate = entry.build(did);
        // Socio finish for material coherence - but no ruin pass: a
        // collapsed gate that still teleports reads as a bug, not
        // flavour.
        crate::pds::material_finish::apply_socio_finish(
            &mut gate,
            scene.prosperity,
            scene.escalation,
        );
        generators.insert("social_gateway".to_string(), gate);
        let half_yaw = spot.yaw_rad * 0.5;
        placements.push(Placement::Absolute {
            generator_ref: "social_gateway".to_string(),
            transform: TransformData {
                translation: Fp3([spot.offset[0], -0.35, spot.offset[1]]),
                rotation: Fp4([0.0, half_yaw.sin(), 0.0, half_yaw.cos()]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: true,
            avoid_water: true,
            avoid_water_clearance: Fp(gate_clearance),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
        // A viewpoint's landing carries the pitch its landmark fits the
        // first frame at, and walks off water and steep ground the probe
        // missed, as its gate and monument do (#1777).
        default_landing = Some(DefaultLanding {
            pos: Fp2(spot.landing),
            y: None,
            yaw_deg: Fp(spot.landing_yaw_deg),
            pitch_deg: viewpoint.map(|viewpoint| Fp(viewpoint.pitch.to_degrees())),
            avoid_water: viewpoint.is_some(),
        });

        // Owner monument (#975): the themed monument carrying the room
        // owner's profile picture, standing beside the gate and turned
        // toward the landing, so the first thing an arrival sees is whose
        // room they are in. Selected exactly like the gate - the theme's
        // bespoke entry wins via `entries_for(theme, Monument)`, with the
        // cross-theme `civic_monument` as the fallback.
        //
        // Nested inside the gateway block on purpose: the monument is
        // placed *relative to the gate*, so a room that somehow has no
        // gate has nothing to stand beside and simply goes without.
        //
        // Socio finish but no ruin pass, for the gate's reason turned
        // around: a collapsed gate that still teleports reads as a bug,
        // and a room owner's face on a smashed plinth reads as an insult.
        // The finish still carries the room's prosperity into its
        // materials, so a poor room's monument is a humbler one.
        if let Some((entry, mspot)) = monument {
            let clearance = entry.footprint().clearance;
            let mut monument = entry.build(did);
            crate::pds::material_finish::apply_socio_finish(
                &mut monument,
                scene.prosperity,
                scene.escalation,
            );
            generators.insert("owner_monument".to_string(), monument);
            let half_yaw = mspot.yaw_rad * 0.5;
            placements.push(Placement::Absolute {
                generator_ref: "owner_monument".to_string(),
                transform: TransformData {
                    translation: Fp3([mspot.offset[0], -0.35, mspot.offset[1]]),
                    rotation: Fp4([0.0, half_yaw.sin(), 0.0, half_yaw.cos()]),
                    scale: Fp3([1.0, 1.0, 1.0]),
                },
                snap_to_terrain: true,
                avoid_water: true,
                avoid_water_clearance: Fp(clearance),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            });
        }
        // The world's banner (#1783), flown from its standard: socio finish
        // for its frame, which leaves the cloth's colours alone (a sign's
        // tint is not weathered, #977).
        if let Some((entry, spot)) = banner {
            let clearance = entry.footprint().clearance;
            let mut standard = entry.build(did);
            crate::pds::material_finish::apply_socio_finish(
                &mut standard,
                scene.prosperity,
                scene.escalation,
            );
            generators.insert("world_banner".to_string(), standard);
            let half_yaw = spot.yaw_rad * 0.5;
            placements.push(Placement::Absolute {
                generator_ref: "world_banner".to_string(),
                transform: TransformData {
                    translation: Fp3([spot.offset[0], -0.35, spot.offset[1]]),
                    rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
                    scale: Fp3([1.0, 1.0, 1.0]),
                },
                snap_to_terrain: true,
                avoid_water: true,
                avoid_water_clearance: Fp(clearance),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            });
        }
    }

    // The world's signature feature (#1781), chosen with the paths above: a
    // snapped placement whose ground the scatters keep off, a built one
    // keeping its ground from the water as a building does; a giant tree and
    // a sea stack avoid none, so stand where they were sited.
    if let Some(feature) = feature
        && let Some(generator) = crate::seeded_defaults::room::feature::generator(
            &feature,
            did,
            giant_tree.as_ref().and_then(|name| generators.get(name)),
            palette.rock_stone,
            palette.rock_gap,
        )
    {
        let in_the_sea =
            feature.kind == crate::seeded_defaults::room::feature::FeatureKind::SeaStack;
        let grammar = generator.draws_a_grammar();
        generators.insert("signature_feature".to_string(), generator);
        // libm's (#1132), as a member's.
        let half_yaw = feature.yaw * 0.5;
        placements.push(Placement::Absolute {
            generator_ref: "signature_feature".to_string(),
            transform: TransformData {
                translation: Fp3([
                    feature.at[0],
                    if in_the_sea { 0.0 } else { -0.35 },
                    feature.at[1],
                ]),
                rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: true,
            avoid_water: feature.kind.is_built(),
            avoid_water_clearance: Fp(feature.radius),
            seed: grammar.then_some(feature.seed),
            params: Default::default(),
            size: Default::default(),
        });
    }

    // The world's signature lake (#1793), chosen with the paths above: a
    // second water layer of its terrain, which the compile fills round the
    // floor of its basin to its level, within its rectangle.
    if let Some(feature) = feature
        && let Some(lake) = feature.lake
        && let Some(base) = generators.get_mut("base_terrain")
        && let GeneratorKind::Terrain(terrain) = &base.kind
    {
        let reach = terrain.reach();
        base.children.push(Generator {
            kind: GeneratorKind::Water {
                surface: lake_surface,
            },
            transform: TransformData {
                translation: Fp3([feature.at[0], lake.level, feature.at[1]]),
                scale: Fp3([lake.half[0] / reach, 1.0, lake.half[1] / reach]),
                ..TransformData::default()
            },
            children: Vec::new(),
            audio: crate::pds::SovereignAudioConfig::None,
            spin: None,
            slide: None,
            swell: None,
            light: None,
            sound: None,
        });
    }

    // The places for every craft (#1782), sited with the paths above: their
    // generators and placements here, their tracks painted with the paths.
    pace.rest().await;
    let craft_wiring = crafts.wire(did, terrain_probe.water_y(), did_seed);
    for (name, generator) in craft_wiring.generators {
        generators.insert(name, generator);
    }
    placements.extend(craft_wiring.placements);

    // A farm's orchard (#1791), sited with the paths above: its tree, fitted
    // to the budget with the stands, and its grid.
    if let (Some(orchard), Some((tree, _))) = (&farm.orchard, orchard_tree) {
        generators.insert(
            crate::seeded_defaults::room::fields::ORCHARD.to_string(),
            tree,
        );
        placements.push(orchard.placement());
    }

    // Where no grove was sited - on a Berlin square, or on land that has no
    // room for one - the trees meant for it stay strewn: nothing took them.
    if woods.is_empty() {
        for placement in &mut placements {
            if let Placement::Scatter {
                generator_ref,
                count,
                ..
            } = placement
                && let Some(whole) = whole_stands.get(generator_ref.as_str())
            {
                *count = *whole;
            }
        }
    }

    // The woods (#2090), sited after all of that: more of the stands' trees
    // in groves, and drifts of rock and ice where nothing grows.
    crate::seeded_defaults::room::woods::wire(
        &woods,
        &stands,
        (shape.height_scale, seeded_water_y),
        &mut generators,
        &mut placements,
    );

    // Gulls wheeling over the water nearest the arrival (#1782).
    if let Some(viewpoint) = &viewpoint
        && let Some(at) = crate::seeded_defaults::room::life::gulls(&terrain_probe, viewpoint)
    {
        generators.insert(
            GULLS.to_string(),
            crate::catalogue::items::life::gull_flock(did_seed ^ GULL_STREAM_SALT),
        );
        placements.push(Placement::Absolute {
            generator_ref: GULLS.to_string(),
            transform: TransformData {
                translation: Fp3([
                    at[0],
                    terrain_probe.water_y() + crate::seeded_defaults::room::life::GULL_HEIGHT,
                    at[1],
                ]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }

    // The settlement's paths (#1779), painted on the terrain the record
    // carries, the crafts' tracks (#1782) beside them, and a farm's fields
    // (#1791).
    if let Some(lines) = paths
        && let Some(GeneratorKind::Terrain(terrain)) = generators
            .get_mut("base_terrain")
            .map(|generator| &mut generator.kind)
    {
        terrain.paths = crate::pds::SovereignPathsConfig {
            lines: lines
                .into_iter()
                .map(|line| line.into_iter().map(Fp2).collect())
                .collect(),
            layer: 1,
            share: Fp(path_share(scene.biome)),
            width: Fp(PATH_WIDTH),
            tracks: craft_wiring.tracks,
            fields: farm.fields,
        };
        // As a peer reads them back (#1789): the probe's edge can round a
        // hair past the terrain's.
        let reach = terrain.reach();
        terrain.paths.sanitize_within(reach);
    }

    pace.rest().await;
    let mut traits = HashMap::new();
    traits.insert(
        "base_terrain".to_string(),
        vec!["collider_heightfield".to_string(), "ground".to_string()],
    );

    let mut environment = environment_from_palette(&palette);
    apply_atmosphere_to_environment(&atmosphere, &mut environment);

    // Scene accent: a light, additive nudge so the room's surroundings
    // echo its artificial theme (e.g. cyberpunk magenta haze) and its
    // socio-political axes (escalation smokes the air red + hazy;
    // prosperity brightens / dims). The biome palette stays the primary
    // driver; a neutral, calm, mid-prosperity room is a no-op.
    // Particle-mood accents are applied inside the particles deriver;
    // this handles fog / sky / cloud tint, brightness and cloud haze.
    let accent = crate::seeded_defaults::ThemeAccent::for_scene(&scene);
    if !accent.is_noop() {
        let fog = environment.fog_color.0;
        let fog_adj = accent.adjust_rgb([fog[0], fog[1], fog[2]]);
        environment.fog_color = Fp4([fog_adj[0], fog_adj[1], fog_adj[2], fog[3]]);
        environment.sky_color = Fp3(accent.adjust_rgb(environment.sky_color.0));
        environment.cloud_color = Fp3(accent.adjust_rgb(environment.cloud_color.0));
        environment.cloud_cover = Fp((environment.cloud_cover.0 + accent.haze).clamp(0.0, 1.0));
    }

    match (hour, default_landing) {
        // The signature hour (#1769): the world stands at its mood's hour,
        // the key light falling across the way its landing looks. A night
        // theme's dark is its hour's - the moon, a night sky - rather than
        // a dimmed noon the hour would dim again.
        (Some(hour), Some(landing)) => {
            let facing = crate::player::spawn_facing(landing.yaw_deg.0) * bevy::math::Vec3::NEG_Z;
            hour.compose(bevy::math::Vec2::new(facing.x, facing.z), &mut environment);
        }
        // Theme nightfall: a nocturnal theme (cyberpunk neon) drops the sun
        // to a dim moonlight key and darkens the sky / fog / cloud so its
        // self-lit kit dominates. Runs *after* the accent so the result is
        // a dark magenta-blue night rather than dark-neutral. A daylight
        // theme has luminosity 1.0 and this is a no-op.
        _ => apply_nightfall(
            crate::seeded_defaults::theme_luminosity(scene.theme),
            &mut environment,
        ),
    }
    if let Some(climate) = climate {
        climate.apply(&mut environment);
    }

    // Colour grading (#1669): the theme's camera look, seeded into the
    // record like its light, so an owner who restyles the room restyles
    // this too.
    let grade = crate::seeded_defaults::theme_grading(scene.theme);
    environment.grade_temperature = Fp(grade.temperature);
    environment.grade_tint = Fp(grade.tint);
    environment.grade_saturation = Fp(grade.saturation);

    // Seed the room's ambient track from the same scene anchor that
    // drives palette / terrain / atmosphere. The deriver returns a
    // native `bevy_symbios_audio::SequenceRecipe`; we mirror it
    // into the DAG-CBOR-safe SovereignSequenceRecipe (structured
    // Fp-wrapped form, per #311). Conversion is infallible - the
    // structural walk just wraps each float in `Fp`. It is only the air;
    // what one could name sounds from where it is (`heard`, below).
    let ambient = crate::seeded_defaults::AmbientRecipe::from_scene_in(
        &scene,
        did_seed,
        hour.map(|hour| hour.mood),
    );
    environment.ambient_audio =
        crate::pds::audio::SovereignAudioConfig::from_sequence(&ambient.recipe);

    // The landing faces as a saved world holds it - the sanitiser wraps its
    // yaw into [0, 360) - so a world whose gate's bearing turns its landing
    // past due south writes back unchanged (#1789, a Berlin square's too).
    // Wrapped after the hour read it, which keeps the light it composed.
    if let Some(landing) = &mut default_landing {
        landing.yaw_deg.0 = landing.yaw_deg.0.rem_euclid(360.0);
    }

    let mut record = RoomRecord {
        lex_type: COLLECTION.into(),
        environment,
        generators,
        placements,
        traits,
        contact_effects: ContactEffects::default(),
        default_landing,
        geo_source: berlin.map(crate::pds::GeoSource::berlin),
        // Its name and banner (#1783): a Berlin square named for its borough.
        identity: Some(crate::seeded_defaults::room::identity::derive(
            &scene,
            did_seed,
            berlin.and_then(|square| {
                let (e, n) = square.centre();
                geodata::berlin::Coverage::berlin().borough_at(e, n)
            }),
        )),
        opaque_refs: std::collections::BTreeMap::new(),
        saved: Default::default(),
    };
    // What sounds round the landing, each where it belongs, now that all
    // that stands is placed. A Berlin square's placements are its own.
    if let Some(hour) = hour {
        crate::seeded_defaults::room::heard::all_sounds(
            &mut record,
            &terrain_probe,
            &settlement_plan,
            None,
            &scene,
            did_seed,
            hour.mood,
        );
    }
    pace.rest().await;
    // The world as every peer reads it back once it is saved (#1704):
    // every float on the wire's 1/10 000 grid. Built off it, the seed's
    // last places were a different shoreline once erosion had run, and
    // other trees, flowers and tufts standing on it - so a world changed
    // the moment its owner saved it.
    let record = crate::pds::read_back(&record).unwrap_or_else(|| {
        bevy::log::warn!("seed {seed}: the seeded world would not write; kept as derived");
        record
    });
    (record, settlement_plan)
}

/// Wire one seeded [`crate::seeded_defaults::SettlementMember`] into the
/// room record: resolve its catalogue entry, register the generator under
/// `name`, and emit a terrain-snapped, water-avoiding `Placement::Absolute`
/// carrying the member's grammar seed. A slug that no longer resolves is
/// silently skipped - a removed catalogue entry must not strand the whole
/// room on the recovery banner.
fn wire_settlement_member(
    member: &crate::seeded_defaults::SettlementMember,
    name: &str,
    did: &str,
    prosperity: f32,
    escalation: f32,
    generators: &mut HashMap<String, Generator>,
    placements: &mut Vec<Placement>,
) {
    let Some(member_gen) = build_member_generator(member, did, prosperity, escalation) else {
        return;
    };
    let grammar = member_gen.draws_a_grammar();
    generators.insert(name.to_string(), member_gen);
    placements.push(member_placement(name.to_string(), member, grammar));
}

/// Build a settlement member's generator tree: the catalogue entry, with the
/// socio-political finish + escalation damage applied. Its grammars draw
/// with the member's seed through its placement ([`member_placement`]).
/// `None` if the slug no longer resolves (a catalogue rename); the caller
/// then skips both the generator and its placement. Shared by the unique
/// members (landmark / secondaries) and the slug-deduped props, so they
/// build identically.
pub(crate) fn build_member_generator(
    member: &crate::seeded_defaults::SettlementMember,
    did: &str,
    prosperity: f32,
    escalation: f32,
) -> Option<Generator> {
    let entry = crate::catalogue::by_slug(member.slug)?;
    let mut member_gen = entry.build(did);
    // Socio-political material finish: nudge every material in the built
    // tree toward the room's prosperity (grime ↔ polish) and escalation
    // (peace ↔ scorch). Deterministic; a neutral room is left untouched.
    crate::pds::material_finish::apply_socio_finish(&mut member_gen, prosperity, escalation);
    // Escalation-driven geometric damage: lean / settle / collapse the
    // structure by the room's conflict tier (the Ruins modifier).
    // Deterministic in the member's grammar seed; calm rooms are untouched.
    // A tall entry bounds the lean (#1559); every other entry's is the
    // tier's own, as it always was. Its plinth stays level and it never
    // leans whole: the parts above lean no further than hides at the seam,
    // and at conflict they are still knocked askew one by one (#1776).
    crate::pds::ruin::apply_ruin_level(
        &mut member_gen,
        escalation,
        member.grammar_seed,
        entry.ruin_max_lean(),
    );
    // A calm world's grammar houses smoke from their chimneys (#1782): its
    // buildings stand whole, a ruin's hearth is cold.
    if crate::seeded_defaults::EscalationTier::from_unit(escalation)
        == crate::seeded_defaults::EscalationTier::Calm
    {
        crate::seeded_defaults::room::life::light_the_hearths(&mut member_gen, member.grammar_seed);
    }
    scale_about_ground(&mut member_gen, member.scale);
    Some(member_gen)
}

/// Draw a member at `scale` (#1454): an item is scaled by its root prim, not
/// by its placement - the world compile leaves an absolute placement's scale
/// unapplied. The root's translation scales with it, so the tree grows about
/// the ground point the placement stands it on: a root that sits above its
/// own foot keeps that foot on the ground.
///
/// Shared with the road layer's lot buildings (#1553), which bake their
/// lot fit into the generator the same way.
pub(crate) fn scale_about_ground(generator: &mut Generator, scale: f32) {
    if scale == 1.0 {
        return;
    }
    let t = &mut generator.transform;
    t.scale = Fp3(t.scale.0.map(|c| c * scale));
    t.translation = Fp3(t.translation.0.map(|c| c * scale));
}

/// A terrain-snapped, water-avoiding [`Placement::Absolute`] for a settlement
/// member at its derived offset and yaw, referencing `generator_ref`. Its
/// scale is the generator's own ([`scale_about_ground`]); the placement keeps
/// a unit scale and carries the ground it stands on at the size the member
/// is drawn ([`SettlementMember::ground_radius`](crate::seeded_defaults::SettlementMember::ground_radius)).
/// Sunk [`MEMBER_SINK`] below the snap so
/// foundations bite into slopes instead of leaving daylight gaps under the
/// downhill edge.
///
/// Where the member's tree `draws_a_grammar`, the placement carries the
/// member's grammar seed (#1505), which every Shape node in the tree draws
/// with - so the members of one entry, and the copies of one shared prop,
/// each draw their own variety. The seed used to be stamped on the tree's
/// root only, and every grammar entry of the catalogue roots on a footing
/// box: no settlement building ever varied (#1514).
fn member_placement(
    generator_ref: String,
    member: &crate::seeded_defaults::SettlementMember,
    grammar: bool,
) -> Placement {
    // libm's (#1132): a member's yaw is derived, and every peer writes it.
    let half_yaw = member.yaw_rad * 0.5;
    Placement::Absolute {
        generator_ref,
        transform: TransformData {
            translation: Fp3([member.offset[0], -MEMBER_SINK, member.offset[1]]),
            rotation: Fp4([0.0, libm::sinf(half_yaw), 0.0, libm::cosf(half_yaw)]),
            scale: Fp3([1.0, 1.0, 1.0]),
        },
        snap_to_terrain: true,
        avoid_water: true,
        avoid_water_clearance: Fp(member.ground_radius()),
        seed: grammar.then_some(member.grammar_seed),
        params: Default::default(),
        size: Default::default(),
    }
}

/// Build an [`Environment`] whose colour fields are taken from a
/// DID-seeded [`crate::seeded_defaults::RoomPalette`]; every non-colour
/// field (cloud density, fog visibility, water normal scales, ...) is
/// preserved at its constant default. Later phases (atmosphere
/// derivers) will overwrite those non-colour fields too.
fn environment_from_palette(palette: &crate::seeded_defaults::RoomPalette) -> Environment {
    Environment {
        sun_color: Fp3(palette.sun_color),
        sky_color: Fp3(palette.sky_color),
        fog_color: Fp4(palette.fog_color),
        fog_extinction: Fp3(palette.fog_extinction),
        fog_inscattering: Fp3(palette.fog_inscattering),
        fog_sun_color: Fp4(palette.fog_sun_color),
        water_scatter_color: Fp3(palette.water_scatter),
        cloud_color: Fp3(palette.cloud_sunlit),
        cloud_shadow_color: Fp3(palette.cloud_shadow),
        ..Environment::default()
    }
}

/// Overwrite the per-layer colour fields on the four splat layers with
/// the seeded palette. Layer roles are positional (R=Grass, G=Dirt,
/// B=Rock, A=Snow) and the `Ground` / `Rock` variants are matched out
/// to assign each layer's idiomatic dry/moist or light/dark channel
/// pair. Layers that have been swapped out for a non-Ground / non-Rock
/// texture variant (e.g. a custom `Brick` snow layer) are left
/// unchanged so author intent is not silently overwritten.
fn apply_palette_to_material(
    palette: &crate::seeded_defaults::RoomPalette,
    material: &mut crate::pds::terrain::SovereignMaterialConfig,
) {
    use crate::pds::texture::SovereignTextureConfig;

    // R - Grass
    if let SovereignTextureConfig::Ground(g) = &mut material.layers[0] {
        g.color_dry = Fp3(palette.grass_dry);
        g.color_moist = Fp3(palette.grass_moist);
    }
    // G - Dirt
    if let SovereignTextureConfig::Ground(g) = &mut material.layers[1] {
        g.color_dry = Fp3(palette.dirt_dry);
        g.color_moist = Fp3(palette.dirt_moist);
    }
    // B - Rock
    //
    // The texture crate's field names are misleading: `color_light` is
    // the GAP between stones (UI label "Color Gaps") and `color_dark`
    // is the STONE face (UI label "Color Stone"). The ridged-multi-
    // fractal noise peaks become the visible gap pattern, hence the
    // counter-intuitive mapping. We name our palette fields after
    // intent (rock_stone, rock_gap) and swap them here so the result
    // reads correctly in-engine.
    if let SovereignTextureConfig::Rock(r) = &mut material.layers[2] {
        r.color_light = Fp3(palette.rock_gap);
        r.color_dark = Fp3(palette.rock_stone);
    }
    // A - Snow
    if let SovereignTextureConfig::Ground(g) = &mut material.layers[3] {
        g.color_dry = Fp3(palette.snow_dry);
        g.color_moist = Fp3(palette.snow_moist);
    }
}

/// Write a [`crate::seeded_defaults::TerrainShape`] onto every
/// heightmap-shape field of a `SovereignTerrainConfig` - generator
/// algorithm, FBM / Voronoi knobs, height/cell scale, erosion. The
/// `seed`, `grid_size`, and `material` fields are intentionally left
/// alone: `seed` is set separately from the room DID, `grid_size` is
/// a fixed resolution choice, and `material` (splat layers + rules)
/// is updated by [`apply_shape_to_material`] / `apply_palette_to_material`.
fn apply_shape_to_terrain_config(
    shape: &crate::seeded_defaults::TerrainShape,
    cfg: &mut SovereignTerrainConfig,
) {
    cfg.generator_kind = shape.generator_kind;
    cfg.octaves = shape.octaves;
    cfg.persistence = Fp(shape.persistence);
    cfg.lacunarity = Fp(shape.lacunarity);
    cfg.base_frequency = Fp(shape.base_frequency);
    cfg.ds_roughness = Fp(shape.ds_roughness);
    cfg.voronoi_num_seeds = shape.voronoi_num_seeds;
    cfg.voronoi_num_terraces = shape.voronoi_num_terraces;
    cfg.height_scale = Fp(shape.height_scale);
    cfg.cell_scale = Fp(shape.cell_scale);
    cfg.erosion_enabled = shape.erosion_enabled;
    cfg.erosion_drops = shape.erosion_drops;
    cfg.erosion_rate = Fp(shape.erosion_rate);
    cfg.deposition_rate = Fp(shape.deposition_rate);
    cfg.capacity_factor = Fp(shape.capacity_factor);
    cfg.thermal_enabled = shape.thermal_enabled;
    cfg.thermal_iterations = shape.thermal_iterations;
    cfg.thermal_talus_angle = Fp(shape.thermal_talus_angle);
}

/// Write seeded splat rules onto the four-layer material. Biome
/// distribution (where grass/dirt/rock/snow each read as dominant on
/// the slope/height surface) is the visible payoff here - an alpine
/// room has a dramatically lower snow line than an arid one even
/// before the textures themselves differ. A square of Berlin keeps the
/// bands as they were written before #1784
/// ([`TerrainShape::square_splat_rules`](crate::seeded_defaults::TerrainShape::square_splat_rules)).
fn apply_shape_to_material(
    shape: &crate::seeded_defaults::TerrainShape,
    square: bool,
    material: &mut crate::pds::terrain::SovereignMaterialConfig,
) {
    let rules = if square {
        &shape.square_splat_rules
    } else {
        &shape.splat_rules
    };
    for (i, rule) in rules.iter().enumerate() {
        material.rules[i] = crate::pds::terrain::SovereignSplatRule {
            height_min: Fp(rule.height_min),
            height_max: Fp(rule.height_max),
            slope_min: Fp(rule.slope_min),
            slope_max: Fp(rule.slope_max),
            sharpness: Fp(rule.sharpness),
        };
    }
}

/// Overwrite the per-layer procedural-texture knobs (seed, macro/micro
/// scales, octaves, micro weight, normal strength) with the
/// DID-seeded values. Each Ground / Rock layer keeps its existing
/// colour (which was just set by `apply_palette_to_material`). As
/// with the palette helper, layers that were swapped to a non-Ground
/// / non-Rock variant are left alone.
fn apply_textures_to_material(
    textures: &crate::seeded_defaults::BiomeTextures,
    material: &mut crate::pds::terrain::SovereignMaterialConfig,
) {
    use crate::pds::texture::SovereignTextureConfig;

    if let SovereignTextureConfig::Ground(g) = &mut material.layers[0] {
        apply_ground(&textures.grass, g);
    }
    if let SovereignTextureConfig::Ground(g) = &mut material.layers[1] {
        apply_ground(&textures.dirt, g);
    }
    if let SovereignTextureConfig::Rock(r) = &mut material.layers[2] {
        r.seed = textures.rock.seed;
        r.scale = Fp64(textures.rock.scale);
        r.octaves = textures.rock.octaves;
        r.attenuation = Fp64(textures.rock.attenuation);
        r.normal_strength = Fp(textures.rock.normal_strength);
    }
    if let SovereignTextureConfig::Ground(g) = &mut material.layers[3] {
        apply_ground(&textures.snow, g);
    }
}

/// Swap one terrain splat layer for a biome-signature surface generator,
/// using the tileable surfaces added in `bevy_symbios_texture` 0.6:
///
/// * **Arid / Coastal / Savanna / Badlands** - sand on the low/flat Grass
///   layer (desert floor, beach, dry golden grassland, eroded terraces).
/// * **Volcanic** - molten lava crust on the low/flat layer; its emissive
///   glow map is auto-wired by the upstream patch system.
/// * **Tundra / Alpine / Boreal** - real crystalline snow on the
///   high-altitude Snow layer (layer 3), replacing the plain white Ground.
/// * **Glacial** - blue cracked ice on the low/flat layer (the crevassed
///   valley floor) *and* crystalline snow on the high layer.
/// * **Lush / Jungle / Temperate Forest / Wetland / Meadow** - unchanged;
///   they keep the grassy Ground stack.
///
/// Runs after [`apply_textures_to_material`] so the swapped layer carries
/// the new generator's own shape rather than a seeded Ground config.
/// The splat *rules* (height/slope → layer) are untouched, so layer 0 still
/// paints low/flat ground and layer 3 the high peaks.
///
/// The `palette` argument is what keeps the swap from going colour-blind.
/// Replacing a layer wholesale discards the palette
/// [`apply_palette_to_material`] just wrote, and the Ground/Rock-shaped
/// guards there cannot reach a Sand or Ice layer afterwards - so without
/// this every arid room shared one sand, and every glacier one ice. Each
/// signature surface is therefore built *with* the room's own colours,
/// mapped onto whichever of its fields carries the same meaning.
fn apply_biome_signature_surface(
    biome: crate::seeded_defaults::BiomeArchetype,
    seed: u64,
    palette: &crate::seeded_defaults::RoomPalette,
    material: &mut crate::pds::terrain::SovereignMaterialConfig,
) {
    use crate::pds::texture::{
        SovereignCrackedEarthConfig, SovereignForestFloorConfig, SovereignGravelConfig,
        SovereignIceConfig, SovereignLavaConfig, SovereignLichenConfig, SovereignMossConfig,
        SovereignSandConfig, SovereignSnowConfig, SovereignTextureConfig as T,
    };
    use crate::seeded_defaults::BiomeArchetype;

    let sig = (seed ^ 0x5163_0001) as u32;

    // Sand is dry earth, so it takes the room's dirt pair: the dry tone
    // catches the ripple crests, the moist tone sits in the troughs.
    let sand = |seed| {
        T::Sand(SovereignSandConfig {
            seed,
            color_crest: Fp3(palette.dirt_dry),
            color_trough: Fp3(palette.dirt_moist),
            ..Default::default()
        })
    };
    let snow = |seed| {
        T::Snow(SovereignSnowConfig {
            seed,
            color_snow: Fp3(palette.snow_dry),
            color_shadow: Fp3(palette.snow_moist),
            ..Default::default()
        })
    };
    // Dried lakebed: the plate is the room's dry earth, and the crack holds
    // the damper silt that has not baked out yet.
    let cracked_earth = |seed| {
        T::CrackedEarth(SovereignCrackedEarthConfig {
            scale: Fp64(CRACKED_PLATES),
            seed,
            color_plate: Fp3(palette.dirt_dry),
            color_crack: Fp3(palette.dirt_moist),
            ..Default::default()
        })
    };
    // Scree is the room's own rock broken up, with its dust between.
    let gravel = |seed| {
        T::Gravel(SovereignGravelConfig {
            scale: Fp64(SCREE_STONES),
            seed,
            color_stone: Fp3(palette.rock_stone),
            color_dark: Fp3(palette.rock_gap),
            color_fines: Fp3(palette.dirt_dry),
            ..Default::default()
        })
    };
    // Litter over humus: fallen leaves keep the room's dry-vegetation tone,
    // ageing down toward its earth colours.
    let forest_floor = |seed| {
        T::ForestFloor(SovereignForestFloorConfig {
            seed,
            color_humus: Fp3(palette.dirt_moist),
            color_leaf: Fp3(palette.grass_dry),
            color_leaf_old: Fp3(palette.dirt_dry),
            ..Default::default()
        })
    };

    match biome {
        BiomeArchetype::Arid | BiomeArchetype::Coastal | BiomeArchetype::Savanna => {
            material.layers[0] = sand(sig);
        }
        // Badlands are eroded, not drifted: a dry cracked pan rather than
        // dunes, with the broken rock of the scarps banding above it.
        BiomeArchetype::Badlands => {
            material.layers[0] = cracked_earth(sig);
            material.layers[1] = gravel(sig ^ 0x00A1);
        }
        BiomeArchetype::Volcanic => {
            material.layers[0] = T::Lava(SovereignLavaConfig {
                plate_scale: Fp64(BASALT_PLATES),
                seed: sig,
                // Cooled basalt is the room's own rock, seen in its darkest
                // tone. The glow is deliberately left at the generator
                // default: it is fire, not terrain, and tinting it with a
                // room palette would drain the heat out of it.
                color_crust: Fp3(palette.rock_gap),
                ..Default::default()
            });
        }
        BiomeArchetype::Tundra => {
            material.layers[3] = snow(sig);
            // Frost-shattered stone works its way up through the thin soil.
            material.layers[1] = gravel(sig ^ 0x00A1);
        }
        // Above the treeline the flat ground is loose scree, not turf.
        BiomeArchetype::Alpine => {
            material.layers[0] = gravel(sig);
            material.layers[3] = snow(sig);
        }
        // Conifer needle litter under the snowline.
        BiomeArchetype::Boreal => {
            material.layers[0] = forest_floor(sig);
            material.layers[3] = snow(sig);
        }
        BiomeArchetype::Glacial => {
            // Crevassed blue ice on the valley floor, snowfields on top.
            // Glacier ice reads as frozen water, so it takes the room's own
            // water colours rather than a fixed blue.
            material.layers[0] = T::Ice(SovereignIceConfig {
                scale: Fp64(ICE_SCALE),
                crack_density: Fp64(ICE_CRACKS),
                seed: sig,
                color_ice: Fp3([
                    palette.water_shallow[0],
                    palette.water_shallow[1],
                    palette.water_shallow[2],
                ]),
                color_crack: Fp3([
                    palette.water_deep[0],
                    palette.water_deep[1],
                    palette.water_deep[2],
                ]),
                ..Default::default()
            });
            material.layers[3] = snow(sig);
        }
        // Standing water keeps the ground permanently sodden, so the flat
        // layer is moss rather than grass.
        BiomeArchetype::Wetland => {
            material.layers[0] = T::Moss(SovereignMossConfig {
                seed: sig,
                color_tip: Fp3(palette.grass_moist),
                color_deep: Fp3(palette.grass_dry),
                ..Default::default()
            });
        }
        // Broadleaf litter carpets the floor under a closed canopy.
        BiomeArchetype::TemperateForest | BiomeArchetype::Jungle => {
            material.layers[0] = forest_floor(sig);
        }
        // Lush and Meadow are grassland: the grassy Ground stack is the
        // right answer for them, not a gap waiting to be filled.
        BiomeArchetype::Lush | BiomeArchetype::Meadow => {}
    }

    // Above the treeline bare stone crusts over with lichen, so the rock
    // layer itself changes rather than the ground beneath it.
    if matches!(biome, BiomeArchetype::Alpine | BiomeArchetype::Tundra) {
        material.layers[2] = T::Lichen(SovereignLichenConfig {
            seed: sig,
            color_rock: Fp3(palette.rock_stone),
            ..Default::default()
        });
    }
}

fn apply_ground(
    src: &crate::seeded_defaults::GroundTextureParams,
    dst: &mut crate::pds::texture::SovereignGroundConfig,
) {
    dst.seed = src.seed;
    dst.macro_scale = Fp64(src.macro_scale);
    dst.macro_octaves = src.macro_octaves;
    dst.micro_scale = Fp64(src.micro_scale);
    dst.micro_octaves = src.micro_octaves;
    dst.micro_weight = Fp64(src.micro_weight);
    dst.normal_strength = Fp(src.normal_strength);
}

/// Project per-volume water dynamics onto a [`WaterSurface`]. Leaves
/// flow / wake / colour fields alone - colours were already set from
/// the palette, and flow / wake are opt-in features the seeded
/// defaults shouldn't enable wholesale.
fn apply_water_dynamics(src: &crate::seeded_defaults::WaterDynamics, dst: &mut WaterSurface) {
    dst.wave_direction = Fp2(src.wave_direction);
    dst.wave_scale = Fp(src.wave_scale);
    dst.wave_speed = Fp(src.wave_speed);
    dst.wave_choppiness = Fp(src.wave_choppiness);
    dst.foam_amount = Fp(src.foam_amount);
    dst.roughness = Fp(src.roughness);
    dst.wake_strength = Fp(src.wake_strength);
    dst.wake_ripple_wavelength = Fp(src.wake_ripple_wavelength);
    dst.wake_decay_radius = Fp(src.wake_decay_radius);
}

/// Project the room-global [`crate::seeded_defaults::Atmosphere`]
/// onto an [`Environment`]. Colours are already set from the palette
/// (sun_color, sky_color, fog_color, cloud_color, etc.); this pass
/// fills in everything else - sun position, illuminance, ambient,
/// fog visibility, cloud cover / softness / motion, and the global
/// water normal-map / glitter knobs.
fn apply_atmosphere_to_environment(
    src: &crate::seeded_defaults::Atmosphere,
    env: &mut Environment,
) {
    env.sun_position = Fp3(src.sun_position);
    env.sun_illuminance = Fp(src.sun_illuminance);
    env.ambient_brightness = Fp(src.ambient_brightness);
    env.fog_visibility = Fp(src.fog_visibility);
    env.fog_sun_exponent = Fp(src.fog_sun_exponent);
    env.water_normal_scale_near = Fp(src.water_normal_scale_near);
    env.water_normal_scale_far = Fp(src.water_normal_scale_far);
    env.water_sun_glitter = Fp(src.water_sun_glitter);
    env.water_shore_foam_width = Fp(src.shore_foam_width);
    env.cloud_cover = Fp(src.cloud_cover);
    env.cloud_density = Fp(src.cloud_density);
    env.cloud_softness = Fp(src.cloud_softness);
    env.cloud_speed = Fp(src.cloud_speed);
    env.cloud_scale = Fp(src.cloud_scale);
    env.cloud_height = Fp(src.cloud_height);
    env.cloud_wind_dir = Fp2(src.cloud_wind_dir);
}

/// Darken an [`Environment`] toward night by a theme's `luminosity`
/// (see [`crate::seeded_defaults::theme_luminosity`]). `1.0` is a perfect
/// no-op - full daylight, every non-nocturnal theme; below `1.0` it scales
/// the directional sun down hard and the ambient + sky / fog / cloud colour
/// down more gently so a self-lit theme (neon) reads as the dominant light
/// after dusk.
///
/// The directional key takes the raw multiply (a dim moonlight sun), while
/// ambient and the colour channels keep a generous floor - the look we
/// want is a deep magenta-blue night the player can still navigate, not a
/// power cut that collapses distant terrain into a black void.
fn apply_nightfall(luminosity: f32, env: &mut Environment) {
    let l = luminosity.clamp(0.0, 1.0);
    if (l - 1.0).abs() < f32::EPSILON {
        return; // full daylight - identity for every daylight theme
    }
    // Directional sun: scaled straight down to a moonlight key.
    env.sun_illuminance = Fp(env.sun_illuminance.0 * l);
    // Ambient + colour: floored well above the raw multiply so shape and
    // distance stay readable under the dim sun (l=0.12 → ~0.38 here).
    let floor = 0.3 + 0.7 * l;
    let darken3 = |c: Fp3| Fp3([c.0[0] * floor, c.0[1] * floor, c.0[2] * floor]);
    env.ambient_brightness = Fp(env.ambient_brightness.0 * floor);
    env.sky_color = darken3(env.sky_color);
    env.cloud_color = darken3(env.cloud_color);
    env.cloud_shadow_color = darken3(env.cloud_shadow_color);
    let fog = env.fog_color.0;
    env.fog_color = Fp4([fog[0] * floor, fog[1] * floor, fog[2] * floor, fog[3]]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1923: a seeded world lights its own lamps with the lights their
    /// catalogue items carry - its helipad's ring of eight, each lamp post
    /// lining its paths, and the lamps of its gate, its monument and its
    /// settlement - so a seeded world at night is lit by what stands in it.
    #[test]
    fn a_seeded_world_lights_its_lamps() {
        fn lights(node: &Generator) -> usize {
            usize::from(node.light.is_some()) + node.children.iter().map(lights).sum::<usize>()
        }
        const POSTS: [&str; 6] = [
            "lantern",
            "street_lamp",
            "stone_lantern",
            "solar_lamp",
            "campus_lamp",
            "gas_lamp",
        ];
        let (mut lit, mut pads, mut posts, mut dark, mut total) = (0, 0, 0, 0, 0);
        let worlds = 40;
        for n in 0..worlds {
            let record = RoomRecord::default_for_did(&format!("did:plc:lamps{n}"));
            let mut in_world = 0;
            for (name, generator) in &record.generators {
                let count = lights(generator);
                in_world += count;
                if name == "craft_pad" {
                    pads += 1;
                    assert_eq!(count, 8, "world {n}: the helipad's ring");
                }
                if let Some(slug) = name.strip_prefix("settlement_prop_")
                    && POSTS.contains(&slug)
                {
                    // One light, unless a fought-over world's ruin snuffed
                    // its glass (`pds::ruin`), which takes its light too.
                    posts += 1;
                    dark += usize::from(count == 0);
                    assert!(count <= 1, "world {n}: {count} lights on a {slug}");
                }
            }
            total += in_world;
            lit += usize::from(in_world > 0);
        }
        assert!(pads > 0 && posts > 0, "{pads} pads, {posts} lamp posts");
        assert!(dark * 4 <= posts, "{dark} of {posts} lamp posts dark");
        // A world whose gate, monument and settlement are all of a kit that
        // glows without a lamp (an alien one, say) stands unlit.
        assert!(
            lit * 4 >= worlds * 3 && total > lit,
            "only {lit} of {worlds} worlds lit, by {total} lights"
        );
    }

    /// #1779: a world seeded on its own ground carries its settlement's
    /// paths - the first from its landing to its landmark's door, the
    /// second to its gate, every point on dry ground - and a square of
    /// Berlin, which has its streets, none.
    #[test]
    fn a_seeded_world_carries_its_paths_and_berlin_none() {
        let (mut own, mut berlin) = (0, 0);
        for n in 0..40 {
            let record = RoomRecord::default_for_did(&format!("did:plc:paths{n}"));
            let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
            if record.geo_source.is_some() {
                assert!(terrain.paths.is_empty(), "a Berlin square carries paths");
                berlin += 1;
                continue;
            }
            // On the wire's grid, as the paths are.
            let landing = record.default_landing.expect("a landing").pos.on_wire().0;
            let lines = &terrain.paths.lines;
            assert!(lines.len() >= 2, "{n}: {} paths", lines.len());
            assert_eq!(
                lines[0][0].0, landing,
                "{n}: the first path leaves the landing"
            );
            assert_eq!(lines[1][0].0, landing, "{n}: and so does the gate's");
            let landmark = record
                .placements
                .iter()
                .find_map(|p| match p {
                    Placement::Absolute {
                        generator_ref,
                        transform,
                        ..
                    } if generator_ref == "landmark" => {
                        Some([transform.translation.0[0], transform.translation.0[2]])
                    }
                    _ => None,
                })
                .expect("a landmark");
            let end = lines[0][lines[0].len() - 1].0;
            let (near, far) = (
                (end[0] - landmark[0]).hypot(end[1] - landmark[1]),
                (landing[0] - landmark[0]).hypot(landing[1] - landmark[1]),
            );
            // At the landmark's foot (#2092) the way is a few steps in all.
            assert!(
                near < (far * 0.5).max(far - 6.0),
                "{n}: the first path ends {near} m from the landmark"
            );
            own += 1;
        }
        assert!(own > 20 && berlin > 0, "{own} own, {berlin} Berlin");
    }

    /// #1779: no path runs over a seeded structure's ground - a building's,
    /// a prop's, the gate's or the monument's - in 200 worlds.
    #[test]
    fn no_path_runs_over_a_seeded_structure() {
        let off_segment = |p: [f32; 2], a: [f32; 2], b: [f32; 2]| {
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let length2 = dx * dx + dz * dz;
            let t = if length2 > 0.0 {
                (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / length2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dz * t)
        };
        let mut checked = 0;
        for n in 0..200 {
            let record = RoomRecord::default_for_did(&format!("did:plc:pathfleet{n}"));
            let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
            for placement in &record.placements {
                let Placement::Absolute {
                    generator_ref,
                    transform,
                    snap_to_terrain: true,
                    avoid_water: true,
                    avoid_water_clearance,
                    ..
                } = placement
                else {
                    continue;
                };
                let at = [transform.translation.0[0], transform.translation.0[2]];
                let radius = avoid_water_clearance.0 * transform.scale.0[0];
                for pair in terrain.paths.lines.iter().flat_map(|line| line.windows(2)) {
                    let off = off_segment(at, pair[0].0, pair[1].0);
                    assert!(
                        off >= radius - 1e-3,
                        "{n}: a path runs {off} m from {generator_ref}, {radius} m round"
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 1000, "only {checked} structures");
    }

    /// #1780: every building a path leaves from - all but the primary
    /// landmark, whose path arrives at the front it turns to the landing -
    /// fronts onto it, its catalogue front (-Z) turned to its door, in 100
    /// worlds: all but one that belongs on the shore, which looks out over
    /// the nearest water (`settlement::seaward`) as its jitter turns it, read
    /// on the probe its derive read. A building's door is the first point of
    /// its path, and no building's middle stands nearer it.
    #[test]
    fn a_building_fronts_onto_its_path() {
        let (mut fronted, mut to_the_water) = (0, 0);
        for seed in 0u64..100 {
            let record = build_room_with_source(seed, "did:plc:front", None);
            let terrain = crate::pds::find_terrain_config(&record).expect("a terrain");
            let Some(landing) = record.default_landing.as_ref().map(|l| l.pos.on_wire().0) else {
                continue;
            };
            let scene = crate::seeded_defaults::SceneCharacter::for_seed(seed);
            let shape = crate::seeded_defaults::TerrainShape::from_scene(&scene, seed);
            let probe = settlement_probe(terrain, shape.water_level_fraction * shape.height_scale);
            // Where each building stands, the way its front faces and the
            // ground it stands on.
            let buildings: Vec<([f32; 2], [f32; 2], f32)> = record
                .placements
                .iter()
                .filter_map(|placement| match placement {
                    Placement::Absolute {
                        generator_ref,
                        transform,
                        avoid_water_clearance,
                        ..
                    } if generator_ref.starts_with("landmark_")
                        || generator_ref.contains("secondary_") =>
                    {
                        let [_, y, _, w] = transform.rotation.0;
                        let yaw = 2.0 * y.atan2(w);
                        Some((
                            [transform.translation.0[0], transform.translation.0[2]],
                            [-yaw.sin(), -yaw.cos()],
                            avoid_water_clearance.0,
                        ))
                    }
                    _ => None,
                })
                .collect();
            // The landmark's and the gate's paths leave the landing, and a
            // hamlet's lane (#1797), the last of the paths where its world
            // has one, another path; a building's door stands a metre past
            // its ground.
            let lines = &terrain.paths.lines;
            let hamlet = record
                .placements
                .iter()
                .any(|p| p.generator_ref() == Some(super::super::hamlet::HAMLET));
            let leaves_a_path = |line: &Vec<Fp2>| {
                lines[..lines.len() - 1].iter().any(|other| {
                    other.windows(2).any(|pair| {
                        let [a, b] = [pair[0].0, pair[1].0];
                        super::super::paths::off_segment(line[0].0, a, b) < 0.01
                    })
                })
            };
            let lane = lines.last().filter(|last| hamlet && leaves_a_path(last));
            for line in lines
                .iter()
                .filter(|line| line[0].0 != landing && Some(*line) != lane)
            {
                let door = line[0].0;
                let off = |at: [f32; 2]| (door[0] - at[0]).hypot(door[1] - at[1]);
                let &(at, front, _) = buildings
                    .iter()
                    .find(|&&(at, _, ground)| (off(at) - ground - 1.0).abs() < 0.01)
                    .unwrap_or_else(|| panic!("{seed}: no building's door at {door:?}"));
                let cos = (front[0] * (door[0] - at[0]) + front[1] * (door[1] - at[1])) / off(at);
                if cos > 0.9999 {
                    fronted += 1;
                    continue;
                }
                // Else it looks out over the water: a way within 10 degrees
                // of its front reaches it within twice `SEAWARD` - the probe
                // rebuilt from the wire's grid can take a neighbouring cell
                // for the nearest (#1704), and its jitter turns it off that.
                let reach = 2.0 * super::super::settlement::SEAWARD;
                let looks_out = [-0.17_f32, 0.0, 0.17].iter().any(|&turn| {
                    let (s, c) = turn.sin_cos();
                    let way = [front[0] * c - front[1] * s, front[0] * s + front[1] * c];
                    (1..=(reach / 2.0) as usize).any(|k| {
                        let d = k as f32 * 2.0;
                        probe.height_between([at[0] + way[0] * d, at[1] + way[1] * d])
                            <= probe.water_y()
                    })
                });
                assert!(
                    looks_out,
                    "{seed}: the building at {at:?} turns {} deg from its door, and not to the water",
                    cos.clamp(-1.0, 1.0).acos().to_degrees()
                );
                to_the_water += 1;
            }
        }
        assert!(
            fronted > 100 && to_the_water * 10 < fronted,
            "{fronted} buildings fronted, {to_the_water} looking out over the water"
        );
    }

    /// #1782: a world seeded on its own ground has a place for each craft
    /// its land takes near its arrival - a jetty where water lies near, a
    /// pad, a mast, an airstrip, a track - the pad and the mast built as
    /// buildings are and clear of every other, the jetty at the water, the
    /// airstrip and the track painted at their own widths;
    /// a Berlin square has none.
    #[test]
    fn a_seeded_world_has_a_place_for_its_crafts() {
        let mut kinds = std::collections::BTreeMap::<String, usize>::new();
        let (mut own, mut berlin) = (0, 0);
        for n in 0..60 {
            let record = RoomRecord::default_for_did(&format!("did:plc:craftfleet{n}"));
            let mut built = Vec::new();
            let mut crafts = Vec::new();
            for placement in &record.placements {
                let Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water,
                    avoid_water_clearance,
                    snap_to_terrain,
                    ..
                } = placement
                else {
                    continue;
                };
                let at = [transform.translation.0[0], transform.translation.0[2]];
                if generator_ref.starts_with("craft_") {
                    crafts.push((
                        generator_ref.as_str(),
                        at,
                        *snap_to_terrain,
                        *avoid_water,
                        avoid_water_clearance.0,
                    ));
                } else if *avoid_water {
                    built.push((at, avoid_water_clearance.0));
                }
            }
            let tracks = match record.generators.get("base_terrain").map(|g| &g.kind) {
                Some(GeneratorKind::Terrain(terrain)) => terrain.paths.tracks.clone(),
                _ => Vec::new(),
            };
            if record.geo_source.is_some() {
                assert!(
                    crafts.is_empty() && tracks.is_empty(),
                    "{n}: Berlin has no crafts' places"
                );
                berlin += 1;
                continue;
            }
            own += 1;
            for &(name, at, snapped, avoids, reach) in &crafts {
                *kinds.entry(name.to_string()).or_default() += 1;
                match name {
                    "craft_pad" | "craft_mast" => {
                        assert!(snapped && avoids, "{n}: the {name} is built");
                        for &(spot, other) in &built {
                            let apart = (at[0] - spot[0]).hypot(at[1] - spot[1]);
                            assert!(
                                apart >= reach + other - 1e-3,
                                "{n}: the {name} at {at:?} stands {apart} m from {spot:?}"
                            );
                        }
                    }
                    "craft_jetty" => assert!(!snapped && !avoids, "{n}: {name}"),
                    _ => assert!(snapped && !avoids, "{n}: {name}"),
                }
            }
            let has = |name: &str| crafts.iter().any(|craft| craft.0 == name);
            let widths: Vec<f32> = tracks.iter().map(|track| track.width.0).collect();
            let wanted: Vec<f32> = [
                (
                    has("craft_windsock"),
                    crate::seeded_defaults::room::crafts::strip_width(),
                ),
                (
                    has("craft_tyres"),
                    crate::seeded_defaults::room::crafts::track_width(),
                ),
            ]
            .into_iter()
            .filter_map(|(stands, width)| stands.then_some(width))
            .collect();
            assert_eq!(
                widths, wanted,
                "{n}: the tracks painted are the places sited"
            );
        }
        assert!(berlin > 0 && own > 30, "{own} own, {berlin} Berlin");
        for name in [
            "craft_jetty",
            "craft_pad",
            "craft_mast",
            "craft_windsock",
            "craft_tyres",
        ] {
            assert!(
                kinds.get(name).copied().unwrap_or(0) > 0,
                "no {name} in {own} worlds: {kinds:?}"
            );
        }
        assert!(
            kinds["craft_pad"] * 2 > own && kinds["craft_mast"] * 2 > own,
            "{kinds:?}"
        );
    }

    /// #1781: a world on its own ground has its signature feature - a giant
    /// tree, a sea stack, a ruin or a stone ring, trees, stacks and built
    /// ones across a fleet - standing clear of its settlement: the ground of
    /// no building, prop, gate or monument within its reach, which its
    /// placement carries; or a lake (#1793), the terrain's second water
    /// layer, whose whole rectangle stands clear of them. A Berlin square
    /// has none.
    #[test]
    fn a_seeded_world_has_a_signature_feature_clear_of_its_settlement() {
        use super::super::feature::{CLEARING, STACK_RADIUS};
        let (mut own, mut featured, mut berlin) = (0, 0, 0);
        let mut kinds = std::collections::BTreeSet::new();
        for n in 0..60 {
            let record = RoomRecord::default_for_did(&format!("did:plc:featurefleet{n}"));
            // Every seeded structure, `(spot, radius)`, the feature apart.
            let mut feature = None;
            let mut structures = Vec::new();
            for placement in &record.placements {
                let Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water_clearance,
                    avoid_water,
                    ..
                } = placement
                else {
                    continue;
                };
                let at = [transform.translation.0[0], transform.translation.0[2]];
                if generator_ref == "signature_feature" {
                    let (kind, reach) = match &record.generators[generator_ref].kind {
                        GeneratorKind::LSystem { .. } => ("tree", CLEARING),
                        GeneratorKind::Sphere { .. } => ("stack", STACK_RADIUS),
                        _ => ("built", avoid_water_clearance.0),
                    };
                    // A built one stands as a building does; a tree and a
                    // stack avoid no water, and keep their reach all the same.
                    assert_eq!(*avoid_water, kind == "built", "{n}: the {kind}'s water");
                    assert_eq!(avoid_water_clearance.0, reach, "{n}: the {kind}'s ground");
                    kinds.insert(kind);
                    feature = Some((at, reach, kind));
                } else if *avoid_water {
                    structures.push((at, avoid_water_clearance.0));
                }
            }
            // A lake: the terrain's second water layer, its rectangle the
            // terrain's reach scaled round its point.
            let lake = record.generators.get("base_terrain").and_then(|base| {
                let GeneratorKind::Terrain(terrain) = &base.kind else {
                    return None;
                };
                let layer = base
                    .children
                    .iter()
                    .filter(|child| matches!(child.kind, GeneratorKind::Water { .. }))
                    .nth(1)?;
                let [x, _, z] = layer.transform.translation.0;
                let [sx, _, sz] = layer.transform.scale.0;
                Some(([x, z], [sx * terrain.reach(), sz * terrain.reach()]))
            });
            if record.geo_source.is_some() {
                assert_eq!(feature, None, "{n}: a Berlin square has no feature");
                assert_eq!(lake, None, "{n}: nor a lake");
                berlin += 1;
                continue;
            }
            own += 1;
            if let Some((at, half)) = lake {
                assert_eq!(feature, None, "{n}: a lake is its feature");
                featured += 1;
                kinds.insert("lake");
                for (spot, other) in structures {
                    let (dx, dz) = (
                        ((spot[0] - at[0]).abs() - half[0]).max(0.0),
                        ((spot[1] - at[1]).abs() - half[1]).max(0.0),
                    );
                    let apart = dx.hypot(dz);
                    assert!(
                        apart >= other - 1e-3,
                        "{n}: the lake round {at:?} stands {apart} m from a structure at {spot:?}"
                    );
                }
                continue;
            }
            let Some((at, reach, kind)) = feature else {
                continue;
            };
            featured += 1;
            for (spot, other) in structures {
                let apart = (at[0] - spot[0]).hypot(at[1] - spot[1]);
                assert!(
                    apart >= reach + other - 1e-3,
                    "{n}: the {kind} at {at:?} stands {apart} m from a structure at {spot:?}"
                );
            }
        }
        assert!(
            berlin > 0 && featured * 10 >= own * 9,
            "{featured} of {own} worlds have a feature, {berlin} Berlin"
        );
        for kind in ["tree", "stack", "built"] {
            assert!(kinds.contains(kind), "no {kind} in {kinds:?}");
        }
    }

    /// #1793: a mesa world whose land holds a dip has a lake - its terrain's
    /// second water layer, calmer than its sea - and the full map draws it,
    /// at its level or at its brim, its water and its bank reaching no
    /// seeded building, gate, monument, path or the landing.
    #[test]
    fn a_mesa_world_holds_its_lake_clear_of_its_settlement() {
        // A savanna mesa's, from the census of seeds 0..300.
        let record = build_room_with_source(85, "did:plc:lake", None);
        let layers = crate::water::bodies::terrain_layers(&record);
        assert_eq!(layers.len(), 2, "a sea and a lake");
        let base = &record.generators["base_terrain"];
        let surfaces: Vec<&WaterSurface> = base
            .children
            .iter()
            .filter_map(|child| match &child.kind {
                GeneratorKind::Water { surface } => Some(surface),
                _ => None,
            })
            .collect();
        assert!(
            surfaces[1].wave_scale.0 < surfaces[0].wave_scale.0,
            "calmer"
        );
        assert!(
            !record.generators.contains_key("signature_feature"),
            "the lake is its feature"
        );
        let hm = crate::terrain::rebuild_terrain_for_record(&record);
        let lake = crate::water::bodies::lake(&hm.0, &layers[1]).expect("the full map holds it");
        assert!(lake.level <= layers[1].translation.y);
        for placement in &record.placements {
            if let Placement::Absolute {
                generator_ref,
                transform,
                avoid_water: true,
                ..
            } = placement
            {
                let [x, _, z] = transform.translation.0;
                assert!(!lake.cells.reaches(x, z), "{generator_ref} at ({x}, {z})");
            }
        }
        let landing = record.default_landing.as_ref().expect("a landing").pos.0;
        assert!(!lake.cells.reaches(landing[0], landing[1]), "the landing");
        let paths = &crate::pds::find_terrain_config(&record)
            .expect("a terrain")
            .paths;
        for point in paths.lines.iter().flatten() {
            assert!(
                !lake.cells.reaches(point.0[0], point.0[1]),
                "a path at {point:?}"
            );
        }
    }

    /// #1797: a world on its own ground whose theme stands a hamlet, on
    /// land not craggy, has one in most worlds - one set of its theme's
    /// detached house - and on the full map every house of the first ten
    /// such worlds stands as a member does: over the sea and out of a lake,
    /// buried no deeper than a member's sink, and clear of every building
    /// where the compile walks it; its footing reaches the ground under its
    /// lot at all but one in fifty. Seeds 0..300 stood 36 hamlets of 57
    /// worlds, 182 houses, none over daylight.
    #[test]
    fn a_seeded_hamlet_stands_dry_and_whole_on_the_full_map() {
        use crate::seeded_defaults::room::hamlet::{HAMLET, most_houses};
        let (mut worlds, mut hamlets, mut houses, mut daylight) = (0, 0, 0, 0);
        for seed in 0u64..120 {
            let scene = crate::seeded_defaults::SceneCharacter::for_seed(seed);
            if most_houses(scene.theme).is_none()
                || scene.landform == crate::seeded_defaults::LandformArchetype::Craggy
            {
                continue;
            }
            worlds += 1;
            let record = build_room_with_source(seed, "did:plc:hamlet", None);
            let Some((variants, copies)) = record.placements.iter().find_map(|p| match p {
                Placement::Instances {
                    generator_ref,
                    variants,
                    copies,
                    ..
                } if generator_ref == HAMLET => Some((variants, copies)),
                _ => None,
            }) else {
                continue;
            };
            hamlets += 1;
            if hamlets > 10 {
                continue;
            }
            let hm = crate::terrain::rebuild_terrain_for_record(&record);
            let layers = crate::water::bodies::terrain_layers(&record);
            let sea = layers[0].translation.y;
            let lake = layers
                .get(1)
                .and_then(|layer| crate::water::bodies::lake(&hm.0, layer));
            let water = crate::world_builder::compile::water::drawn_water(&record, Some(&hm));
            let ground = crate::world_builder::compile::pad::AnchorGround::new(&hm, &water);
            let walked: Vec<([f32; 2], f32)> = record
                .placements
                .iter()
                .filter_map(|p| match p {
                    Placement::Absolute {
                        generator_ref,
                        transform,
                        snap_to_terrain: true,
                        avoid_water: true,
                        avoid_water_clearance,
                        ..
                    } => {
                        let at = crate::world_builder::compile::pad::snapped_absolute_anchor(
                            &ground,
                            generator_ref,
                            transform,
                            true,
                            avoid_water_clearance.0,
                        );
                        Some(([at.x, at.z], avoid_water_clearance.0))
                    }
                    _ => None,
                })
                .collect();
            for copy in copies {
                houses += 1;
                let variant = &variants[copy.variant as usize];
                let (frontage, depth) =
                    (variant.params.0["Frontage"].0, variant.params.0["Depth"].0);
                let [x, y, z] = copy.position();
                let footing =
                    crate::world_builder::compile::pad::copy_footing(HAMLET, Some(variant), copy);
                let floor = crate::world_builder::snapped_ground_y(&hm.0, x, z, footing) + y;
                // The lot under it, turned as it is.
                let turn = -(copy.yaw_ddeg as f32 / 10.0).to_radians();
                let (sin, cos) = (turn.sin(), turn.cos());
                let (mut low, mut high) = (f32::MAX, f32::MIN);
                for i in 0..=8 {
                    for j in 0..=8 {
                        let (lx, lz) = (
                            (i as f32 / 8.0 - 0.5) * frontage,
                            (j as f32 / 8.0 - 0.5) * depth,
                        );
                        let (wx, wz) = (x + lx * cos + lz * sin, z - lx * sin + lz * cos);
                        let h = crate::world_builder::snapped_ground_y(&hm.0, wx, wz, None);
                        low = low.min(h);
                        high = high.max(h);
                    }
                }
                assert!(low > sea, "{seed}: a house at ({x}, {z}) in the sea");
                assert!(
                    !lake.as_ref().is_some_and(|lake| lake.cells.reaches(x, z)),
                    "{seed}: a house at ({x}, {z}) in its lake"
                );
                assert!(high - floor <= 0.4, "{seed}: a house at ({x}, {z}) buried");
                let reach = crate::world_builder::compile::scatter::house_reach(frontage, depth);
                let covers = crate::catalogue::items::foundation::required_depth(reach);
                daylight += usize::from(floor - covers > low);
                for &(at, r) in &walked {
                    let apart = (at[0] - x).hypot(at[1] - z) - r - reach;
                    assert!(
                        apart >= 0.0,
                        "{seed}: a building walked onto a house at ({x}, {z})"
                    );
                }
            }
        }
        assert!(hamlets * 2 > worlds, "{hamlets} hamlets in {worlds} worlds");
        assert!(
            daylight * 50 <= houses,
            "{daylight} of {houses} over daylight"
        );
    }

    /// #1789: a seeded world - on its own ground or on a square of Berlin -
    /// is derived in the sanitiser's canonical form: saved and read back, as
    /// every peer and the agent's `write_room` hold it, it is the same world
    /// on the wire, so writing it back unchanged reports no change.
    #[test]
    fn every_seeded_world_is_its_own_saved_self() {
        let (mut berlin, mut own) = (0, 0);
        for n in 0..200 {
            let did = format!("did:plc:settlefleet{n}");
            let record = RoomRecord::default_for_did(&did);
            let wire = serde_json::to_value(&record).expect("serialises");
            let mut settled: RoomRecord = serde_json::from_value(wire.clone()).expect("reads back");
            settled.sanitize();
            assert_eq!(
                serde_json::to_value(&settled).expect("serialises"),
                wire,
                "{did} is not its saved self"
            );
            if record.geo_source.is_some() {
                berlin += 1;
            } else {
                own += 1;
            }
        }
        assert!(berlin > 20 && own > 100, "{berlin} Berlin, {own} own");
    }

    /// #1454: an item is scaled by its root prim, about the ground point the
    /// placement stands it on - the root's own lift scales with it, so a root
    /// above its foot keeps the foot on the ground. At 1.0 nothing moves, and
    /// an identity transform stays elided on the wire.
    #[test]
    fn a_member_is_scaled_by_its_root_about_the_ground() {
        let root = || -> Generator {
            serde_json::from_value(serde_json::json!({
                "$type": "network.symbios.gen.cuboid", "size": [20000, 20000, 20000], "solid": true,
                "transform": {"translation": [5000, 10000, -2000], "scale": [10000, 20000, 10000]}
            }))
            .expect("a cuboid")
        };
        let mut g = root();
        scale_about_ground(&mut g, 1.3);
        assert_eq!(g.transform.scale.0, [1.3, 2.6, 1.3]);
        let t = g.transform.translation.0;
        for (got, want) in t.iter().zip([0.65, 1.3, -0.26]) {
            assert!(
                (got - want).abs() < 1e-5,
                "the lift scales with the root: {t:?}"
            );
        }
        let mut plain: Generator = serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.gen.cuboid", "size": [20000, 20000, 20000], "solid": true
        }))
        .expect("a cuboid");
        scale_about_ground(&mut plain, 1.0);
        assert!(
            plain.transform.is_identity(),
            "1.0 leaves the tree as it was"
        );
    }

    /// #1454: a settlement member is drawn at its scale by its generator and
    /// placed at unit scale (the world compile leaves a placement's scale
    /// unapplied, so the seeder's scale used to be dead data), its footprint
    /// the one it is drawn at.
    #[test]
    fn a_scaled_member_is_drawn_by_its_generator_and_placed_at_unit_scale() {
        use crate::catalogue::StructureRole;
        use crate::seeded_defaults::{SettlementMember, ThemeArchetype};
        let entry = crate::catalogue::entries_for(
            ThemeArchetype::AncientClassical,
            StructureRole::Landmark,
        )
        .next()
        .expect("a landmark entry");
        let clearance = entry.footprint().clearance;
        let member = |scale: f32| SettlementMember {
            slug: entry.slug(),
            offset: [40.0, -25.0],
            yaw_rad: 0.4,
            scale,
            grammar_seed: 7,
            clearance: clearance * scale,
        };
        let wire = |m: &SettlementMember| {
            let (mut generators, mut placements) = (HashMap::new(), Vec::new());
            wire_settlement_member(
                m,
                "landmark",
                "did:test:1454",
                0.5,
                0.0,
                &mut generators,
                &mut placements,
            );
            (
                generators.remove("landmark").expect("its generator"),
                placements.remove(0),
            )
        };
        let (plain, _) = wire(&member(1.0));
        let (drawn, placement) = wire(&member(1.3));
        for i in 0..3 {
            assert!((drawn.transform.scale.0[i] - plain.transform.scale.0[i] * 1.3).abs() < 1e-5);
            assert!(
                (drawn.transform.translation.0[i] - plain.transform.translation.0[i] * 1.3).abs()
                    < 1e-5
            );
        }
        assert_eq!(
            drawn.children, plain.children,
            "only the root carries the scale"
        );
        let Placement::Absolute {
            transform,
            avoid_water_clearance,
            ..
        } = placement
        else {
            panic!("a member is placed absolutely");
        };
        assert_eq!(
            transform.scale.0, [1.0; 3],
            "the placement is not what scales it"
        );
        assert!(
            (avoid_water_clearance.0 - clearance * 1.3).abs() < 1e-4,
            "the footprint it is drawn at"
        );
    }

    /// #1784: a square of Berlin keeps the splat bands it was seeded with
    /// before the plateau retune - its ground is painted from its land use,
    /// and its record's bytes are pinned - while a world on its own ground
    /// takes the retuned ones.
    #[test]
    fn a_berlin_square_keeps_its_bands() {
        use crate::seeded_defaults::{RegionSource, SceneCharacter, SourceKind, TerrainShape};
        let rules_of = |record: &RoomRecord| {
            crate::pds::find_terrain_config(record)
                .expect("a seeded terrain")
                .material
                .rules
        };
        let on_wire = |rules: &[crate::seeded_defaults::room::terrain::SplatRule; 4]| {
            rules.map(|r| {
                [
                    r.height_min,
                    r.height_max,
                    r.slope_min,
                    r.slope_max,
                    r.sharpness,
                ]
                .map(|v| Fp(v).on_wire().0)
            })
        };
        let read = |rules: [crate::pds::terrain::SovereignSplatRule; 4]| {
            rules.map(|r| {
                [
                    r.height_min,
                    r.height_max,
                    r.slope_min,
                    r.slope_max,
                    r.sharpness,
                ]
                .map(|v| v.0)
            })
        };
        let berlin = (1u64..40)
            .find(|&seed| RegionSource::for_seed(seed).kind == SourceKind::Berlin)
            .expect("a Berlin seed");
        let square = build_room(berlin, "did:plc:bands");
        let shape = TerrainShape::from_scene(&SceneCharacter::even(berlin), berlin);
        assert_eq!(read(rules_of(&square)), on_wire(&shape.square_splat_rules));
        let own = (1u64..40)
            .find(|&seed| RegionSource::for_seed(seed).kind == SourceKind::Procedural)
            .expect("a procedural seed");
        let world = build_room(own, "did:plc:bands");
        let shape = TerrainShape::from_scene(&SceneCharacter::for_seed(own), own);
        assert_eq!(read(rules_of(&world)), on_wire(&shape.splat_rules));
    }

    /// #1463 across seeded worlds: every settlement member, the gate, the
    /// monument and the banner are placed at unit scale, and no two of their
    /// footprints - each at the size it is drawn - overlap. Drawing members
    /// at their scale with the old, unscaled spacing overlapped 161 pairs in 300
    /// worlds, a landmark up to 17 m over its own gate.
    #[test]
    fn seeded_settlements_stand_clear_at_the_size_they_are_drawn() {
        let mut pairs = 0;
        for seed in 0..60u64 {
            let record = build_room(seed, &format!("did:seed:{seed}"));
            let members: Vec<(&str, f32, f32, f32)> = record
                .placements
                .iter()
                .filter_map(|p| match p {
                    Placement::Absolute {
                        generator_ref,
                        transform,
                        avoid_water_clearance,
                        ..
                    } if generator_ref.starts_with("landmark")
                        || generator_ref.starts_with("settlement_")
                        || generator_ref == "social_gateway"
                        || generator_ref == "owner_monument"
                        || generator_ref == "world_banner" =>
                    {
                        assert_eq!(transform.scale.0, [1.0; 3], "seed {seed}: {generator_ref}");
                        let prop = generator_ref.starts_with("settlement_prop_");
                        (!prop).then_some((
                            generator_ref.as_str(),
                            transform.translation.0[0],
                            transform.translation.0[2],
                            avoid_water_clearance.0,
                        ))
                    }
                    _ => None,
                })
                .collect();
            for (i, a) in members.iter().enumerate() {
                for b in &members[i + 1..] {
                    pairs += 1;
                    let d = (a.1 - b.1).hypot(a.2 - b.2);
                    assert!(
                        d >= a.3 + b.3 - 1e-3,
                        "seed {seed}: {} and {} stand {d} m apart, inside {} + {}",
                        a.0,
                        b.0,
                        a.3,
                        b.3
                    );
                }
            }
        }
        assert!(pairs > 100, "too few pairs to say anything: {pairs}");
    }

    /// A swapped signature layer must carry the room's own colours.
    ///
    /// Replacing a layer discards whatever `apply_palette_to_material` wrote,
    /// and its Ground/Rock-shaped guards cannot reach a Sand or Ice layer
    /// afterwards - so before this was wired through, every arid room shared
    /// one sand and every glacier one ice, however different their palettes.
    #[test]
    fn signature_surfaces_take_the_room_palette() {
        use crate::pds::texture::SovereignTextureConfig as T;
        use crate::seeded_defaults::{BiomeArchetype, RoomPalette, SceneCharacter};

        let fresh = crate::pds::terrain::SovereignMaterialConfig::default;
        let palette_for =
            |seed: u64| RoomPalette::from_scene(&SceneCharacter::for_seed(seed), seed);

        // Sand takes the room's dirt pair.
        let palette = palette_for(9);
        let mut m = fresh();
        apply_biome_signature_surface(BiomeArchetype::Arid, 9, &palette, &mut m);
        match &m.layers[0] {
            T::Sand(sand) => {
                assert_eq!(sand.color_crest.0, palette.dirt_dry, "sand crest");
                assert_eq!(sand.color_trough.0, palette.dirt_moist, "sand trough");
            }
            other => panic!("arid → sand, got {other:?}"),
        }

        // Glacier ice takes the room's water colours.
        let mut m = fresh();
        apply_biome_signature_surface(BiomeArchetype::Glacial, 9, &palette, &mut m);
        match &m.layers[0] {
            T::Ice(ice) => {
                assert_eq!(ice.color_ice.0[0], palette.water_shallow[0], "ice tint");
                assert_eq!(ice.color_crack.0[0], palette.water_deep[0], "crack tint");
            }
            other => panic!("glacial → ice, got {other:?}"),
        }

        // Two rooms with genuinely different palettes must not bake the same
        // sand - the whole point of routing the palette through.
        let (a, b) = (palette_for(9), palette_for(4242));
        if a.dirt_dry != b.dirt_dry {
            let mut ma = fresh();
            let mut mb = fresh();
            apply_biome_signature_surface(BiomeArchetype::Arid, 9, &a, &mut ma);
            apply_biome_signature_surface(BiomeArchetype::Arid, 9, &b, &mut mb);
            assert_ne!(
                ma.layers[0], mb.layers[0],
                "different palettes produced identical sand"
            );
        }

        // Lava keeps its glow: fire is not terrain, and tinting it with a
        // room palette would drain the heat out of it.
        let mut m = fresh();
        apply_biome_signature_surface(BiomeArchetype::Volcanic, 9, &palette, &mut m);
        match &m.layers[0] {
            T::Lava(lava) => {
                assert_eq!(lava.color_crust.0, palette.rock_gap, "crust from rock");
                let default_glow = crate::pds::texture::SovereignLavaConfig::default().color_glow;
                assert_eq!(lava.color_glow.0, default_glow.0, "glow must stay molten");
            }
            other => panic!("volcanic → lava, got {other:?}"),
        }
    }

    /// The full splat stack every biome ends up with, layer by layer.
    ///
    /// Stated as a table rather than a handful of spot checks: the biome map
    /// is the one place where a change silently repaints entire regions, so
    /// every future edit should have to say out loud which layer it moved.
    /// Layers are R=low/flat, G=dirt band, B=rock, A=high.
    #[test]
    fn biome_signature_surface_swaps_expected_layer() {
        use crate::seeded_defaults::{BiomeArchetype as B, RoomPalette, SceneCharacter};

        let palette = RoomPalette::from_scene(&SceneCharacter::for_seed(9), 9);

        // (biome, [layer0, layer1, layer2, layer3])
        let expected: [(B, [&str; 4]); 14] = [
            // Drylands: drifted sand, except the eroded badlands.
            (B::Arid, ["Sand", "Ground", "Rock", "Ground"]),
            (B::Coastal, ["Sand", "Ground", "Rock", "Ground"]),
            (B::Savanna, ["Sand", "Ground", "Rock", "Ground"]),
            (B::Badlands, ["Cracked Earth", "Gravel", "Rock", "Ground"]),
            (B::Volcanic, ["Lava", "Ground", "Rock", "Ground"]),
            // Cold: lichen-crusted rock above the treeline, scree on the
            // alpine flats, needle litter in the boreal forest.
            (B::Tundra, ["Ground", "Gravel", "Lichen", "Snow"]),
            (B::Alpine, ["Gravel", "Ground", "Lichen", "Snow"]),
            (B::Boreal, ["Forest Floor", "Ground", "Rock", "Snow"]),
            (B::Glacial, ["Ice", "Ground", "Rock", "Snow"]),
            // Verdant: litter under a canopy, moss on sodden ground, and
            // plain grass where grass is the right answer.
            (
                B::TemperateForest,
                ["Forest Floor", "Ground", "Rock", "Ground"],
            ),
            (B::Jungle, ["Forest Floor", "Ground", "Rock", "Ground"]),
            (B::Wetland, ["Moss", "Ground", "Rock", "Ground"]),
            (B::Lush, ["Ground", "Ground", "Rock", "Ground"]),
            (B::Meadow, ["Ground", "Ground", "Rock", "Ground"]),
        ];

        for (biome, layers) in expected {
            let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
            apply_biome_signature_surface(biome, 9, &palette, &mut m);
            for (i, want) in layers.iter().enumerate() {
                assert_eq!(
                    &m.layers[i].label(),
                    want,
                    "{biome:?} layer{i}: expected {want}, got {}",
                    m.layers[i].label()
                );
            }
        }
    }

    /// Every biome that is not grassland should have *something* of its own
    /// on the splat stack - the gap this map exists to close.
    #[test]
    fn only_grassland_biomes_keep_the_plain_ground_stack() {
        use crate::seeded_defaults::{BiomeArchetype as B, RoomPalette, SceneCharacter};

        let palette = RoomPalette::from_scene(&SceneCharacter::for_seed(9), 9);
        let plain = crate::pds::terrain::SovereignMaterialConfig::default();

        for biome in [
            B::Arid,
            B::Coastal,
            B::Savanna,
            B::Badlands,
            B::Volcanic,
            B::Tundra,
            B::Alpine,
            B::Boreal,
            B::Glacial,
            B::TemperateForest,
            B::Jungle,
            B::Wetland,
        ] {
            let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
            apply_biome_signature_surface(biome, 9, &palette, &mut m);
            assert_ne!(
                m.layers, plain.layers,
                "{biome:?} still renders as the untouched ground stack"
            );
        }

        // Grassland keeps grass on purpose.
        for biome in [B::Lush, B::Meadow] {
            let mut m = crate::pds::terrain::SovereignMaterialConfig::default();
            apply_biome_signature_surface(biome, 9, &palette, &mut m);
            assert_eq!(
                m.layers, plain.layers,
                "{biome:?} should keep the grassy stack"
            );
        }
    }

    #[test]
    fn default_room_carries_a_themed_settlement() {
        use crate::seeded_defaults::room::settlement::MAX_SECONDARIES;
        let mut procedural = 0;
        for s in 0u64..16 {
            let did = format!("did:test:{s}");
            let record = RoomRecord::default_for_did(&did);
            // A Berlin square is its own settlement (#1589): see
            // `a_berlin_room_is_its_own_settlement`.
            if record.geo_source.is_some() {
                continue;
            }
            procedural += 1;

            // Every room carries exactly one landmark, and it's a
            // building - never Terrain/Water (those are positionally
            // invalid outside the base_terrain tree).
            let landmark = record
                .generators
                .get("landmark")
                .expect("every seeded room must carry a landmark generator");
            assert!(!matches!(
                landmark.kind,
                GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
            ));

            // Each settlement member (landmark + bounded secondaries +
            // props) is a building with a terrain-snapped Absolute
            // placement that clears the spawn square.
            let mut secondaries = 0usize;
            let mut props = 0usize;
            for (name, generator) in &record.generators {
                let is_member = name == "landmark"
                    || name.starts_with("settlement_secondary_")
                    || name.starts_with("settlement_prop_");
                if !is_member {
                    continue;
                }
                secondaries += name.starts_with("settlement_secondary_") as usize;
                props += name.starts_with("settlement_prop_") as usize;

                assert!(
                    !matches!(
                        generator.kind,
                        GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
                    ),
                    "settlement member {name} must be a building"
                );

                let (transform, snap) = record
                    .placements
                    .iter()
                    .find_map(|p| match p {
                        Placement::Absolute {
                            generator_ref,
                            transform,
                            snap_to_terrain,
                            ..
                        } if generator_ref == name => Some((transform, snap_to_terrain)),
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("{name} must have an Absolute placement"));
                assert!(*snap, "{name} must snap to terrain");
                let [x, _, z] = transform.translation.0;
                let dist = (x * x + z * z).sqrt();
                // Sited members clear the ±5 m spawn-scatter square (#905);
                // non-primary clusters may legitimately sit nearer than the
                // old 30–60 m spawn ring did.
                assert!(
                    dist >= 9.5,
                    "settlement member {name} too close to spawn: {dist} m"
                );
            }

            // `settlement_secondary_*` names are primary-cluster only
            // (other clusters use `settlement_c<N>_secondary_*`), so the
            // per-cluster band cap applies directly. Prop generators are
            // deduped by slug across every cluster; bound them by the
            // room-wide member ceiling instead of the per-cluster band.
            assert!(
                secondaries <= MAX_SECONDARIES,
                "too many secondaries: {secondaries}"
            );
            assert!(props <= 20, "too many distinct props: {props}");
        }
        assert!(procedural >= 8, "{procedural} procedural rooms of 16");
    }

    /// #1589: a seed drawing Berlin builds a room on its square with no
    /// seeded settlement - Berlin's buildings are its settlement - but its
    /// gateway and its owner's monument near the square's middle, the
    /// landing in front of the gate facing it, and its stands of trees,
    /// rocks and ground cover to keep to Berlin's parks and woods.
    #[test]
    fn a_berlin_room_is_its_own_settlement() {
        use crate::seeded_defaults::RegionSource;
        let did = (0u64..64)
            .map(|s| format!("did:test:{s}"))
            .find(|did| {
                RegionSource::for_seed(crate::seeded_defaults::fnv1a_64(did)).kind
                    == crate::seeded_defaults::SourceKind::Berlin
            })
            .expect("a quarter of DIDs draw Berlin");
        let seed = crate::seeded_defaults::fnv1a_64(&did);
        let record = RoomRecord::default_for_did(&did);
        let square = RegionSource::for_seed(seed).square();
        assert_eq!(
            record.geo_source,
            Some(crate::pds::GeoSource::berlin(square))
        );
        assert!(
            record
                .generators
                .keys()
                .all(|name| !name.starts_with("landmark") && !name.starts_with("settlement_")),
            "{:?}",
            record.generators.keys().collect::<Vec<_>>()
        );
        let absolute = |name: &str| {
            record.placements.iter().find_map(|p| match p {
                Placement::Absolute {
                    generator_ref,
                    transform,
                    avoid_water,
                    ..
                } if generator_ref == name => Some((transform.translation.0, *avoid_water)),
                _ => None,
            })
        };
        let (gate, gate_dry) = absolute("social_gateway").expect("a gateway");
        let (monument, monument_dry) = absolute("owner_monument").expect("a monument");
        assert!(gate_dry && monument_dry, "both walk off Berlin's water");
        let landing = record.default_landing.expect("a landing");
        let [lx, lz] = landing.pos.0;
        let (gate_d, landing_d) = (gate[0].hypot(gate[2]), lx.hypot(lz));
        assert!((10.0..30.0).contains(&gate_d), "the gate {gate_d} m out");
        assert!(landing_d < gate_d, "the landing in front of the gate");
        assert!(
            monument[0].hypot(monument[2]) < 40.0,
            "the monument beside it"
        );
        // Facing the gate: along the bearing out from the origin.
        let facing = bevy::math::Quat::from_rotation_y(landing.yaw_deg.0.to_radians())
            * bevy::math::Vec3::NEG_Z;
        let out = bevy::math::Vec3::new(gate[0], 0.0, gate[2]).normalize();
        assert!(facing.dot(out) > 0.99, "{facing} vs {out}");
        // The natural dressing stays, to keep to Berlin's natural ground.
        assert!(
            record
                .generators
                .keys()
                .any(|name| name.starts_with("tree_scatter_"))
        );
        assert!(record.generators.contains_key("base_terrain"));

        // The same seed on its own terrain, or on another square.
        let procedural = build_room_with_source(seed, &did, None);
        assert_eq!(procedural.geo_source, None);
        assert!(procedural.generators.contains_key("landmark"));
        let elsewhere = geodata::GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        let moved = build_room_with_source(seed, &did, Some(elsewhere));
        assert_eq!(
            moved.geo_source,
            Some(crate::pds::GeoSource::berlin(elsewhere))
        );
        assert_eq!(moved.default_landing, record.default_landing);
    }

    /// #1514: a seeded settlement's grammar buildings draw with their own
    /// members' seeds. Every grammar entry of the catalogue roots on a
    /// footing box with its Shape node beneath it, and the member's seed was
    /// stamped on the root, where no grammar read it: every building of an
    /// entry drew the same derivation. Now a member whose tree draws a
    /// grammar carries its seed on its placement, a member that draws none
    /// carries no seed (its placement keeps the bytes it had), and the
    /// buildings of one grammar derive differently.
    #[test]
    fn seeded_settlement_grammar_buildings_vary() {
        use std::collections::{BTreeMap, BTreeSet};
        fn shape_nodes<'g>(node: &'g Generator, out: &mut Vec<&'g Generator>) {
            if node.kind.shape_def().is_some() {
                out.push(node);
            }
            for child in &node.children {
                shape_nodes(child, out);
            }
        }
        // Per grammar (its text, root rule and footprint), the distinct
        // derivations the corpus's buildings draw of it.
        let mut drawn: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let (mut seeded, mut unseeded) = (0, 0);
        // Since #1772 a world's theme suits its land, and since #1773 a
        // building stands only where its ground fits it, so the big
        // secondaries most grammars build are rarer than 64 rooms hold.
        for s in 0u64..192 {
            let record = RoomRecord::default_for_did(&format!("did:test:{s}"));
            for placement in &record.placements {
                let Placement::Absolute { generator_ref, .. } = placement else {
                    continue;
                };
                if !(generator_ref.starts_with("landmark")
                    || generator_ref.starts_with("settlement_"))
                {
                    continue;
                }
                let tree = &record.generators[generator_ref];
                let Some(seed) = placement.shape_seed() else {
                    assert!(
                        !tree.draws_a_grammar(),
                        "did:test:{s}: {generator_ref} draws a grammar with no seed of its own"
                    );
                    unseeded += 1;
                    continue;
                };
                assert!(
                    tree.draws_a_grammar(),
                    "did:test:{s}: {generator_ref} carries a seed it draws nothing with"
                );
                seeded += 1;
                let as_placed = tree.with_shape_seed(seed);
                let mut nodes = Vec::new();
                shape_nodes(&as_placed, &mut nodes);
                for node in nodes {
                    let def = node.kind.shape_def().expect("a Shape node");
                    let GeneratorKind::Shape {
                        grammar_source,
                        root_rule,
                        footprint,
                        ..
                    } = &node.kind
                    else {
                        unreachable!("shape_def answers only for a Shape node");
                    };
                    let model = def
                        .derive()
                        .unwrap_or_else(|_| panic!("{generator_ref}'s grammar derives"));
                    let layout: Vec<_> = model
                        .terminals
                        .iter()
                        .map(|t| (&t.mesh_id, t.scope.position, t.scope.size))
                        .collect();
                    drawn
                        .entry(format!("{root_rule} {:?}\n{grammar_source}", footprint.0))
                        .or_default()
                        .insert(format!("{layout:?}"));
                }
            }
        }
        assert!(
            seeded >= 12 && unseeded >= 100,
            "the corpus holds grammar buildings and others: {seeded} seeded, {unseeded} not"
        );
        let varied = drawn.values().filter(|layouts| layouts.len() > 1).count();
        // 192 rooms hold 21 grammar buildings of 7 grammars, 4 of which
        // draw more than one derivation; each drew one before.
        assert!(
            varied >= 3,
            "the buildings of one grammar derive differently: {varied} of {} grammars vary",
            drawn.len()
        );
    }

    #[test]
    fn settlement_props_dedupe_to_one_generator_per_slug() {
        // Props are sampled with replacement (within and across clusters,
        // #905), so some room's record must carry more prop placements
        // than prop generators - the dedup actually collapsing copies.
        // Structural invariants are asserted for every room checked along
        // the way; the search stops at the first room that repeats.
        let mut collapsed = None;
        for s in 0u64..64 {
            let did = format!("did:test:{s}");
            let record = RoomRecord::default_for_did(&did);
            let prop_placements = record
                .placements
                .iter()
                .filter(|p| {
                    matches!(p, Placement::Absolute { generator_ref, .. }
                        if generator_ref.starts_with("settlement_prop_"))
                })
                .count();
            let prop_gens = record
                .generators
                .keys()
                .filter(|k| k.starts_with("settlement_prop_"))
                .count();
            assert!(
                prop_gens <= prop_placements,
                "{did}: more prop generators than placements"
            );
            // Every prop placement resolves to its shared generator.
            for p in &record.placements {
                if let Placement::Absolute { generator_ref, .. } = p
                    && generator_ref.starts_with("settlement_prop_")
                {
                    assert!(
                        record.generators.contains_key(generator_ref),
                        "prop placement references missing generator {generator_ref}"
                    );
                }
            }
            if prop_gens < prop_placements {
                collapsed = Some((did, prop_gens, prop_placements));
                break;
            }
        }
        let (did, gens, placements) =
            collapsed.expect("no seed in 0..64 repeated a settlement prop");
        assert!(
            gens < placements,
            "{did}: dedup must collapse repeated props ({gens} gens for {placements} placements)"
        );
    }

    #[test]
    fn seeded_natural_scatters_opt_into_urban_avoidance() {
        // Pick a seed that actually grows tree/boulder scatters, then assert
        // every natural scatter opts into avoid_urban so wild scatter stays out
        // of the built-up road district (a no-op in rooms without roads).
        let record = (0u64..64)
            .map(|s| RoomRecord::default_for_did(&format!("did:test:{s}")))
            .find(|r| {
                r.placements.iter().any(|p| {
                    matches!(p, Placement::Scatter { generator_ref, .. }
                        if generator_ref.starts_with("tree_scatter_") || generator_ref == "boulder")
                })
            })
            .expect("a seed with natural scatters");

        let mut natural = 0;
        for p in &record.placements {
            if let Placement::Scatter {
                generator_ref,
                avoid_urban,
                ..
            } = p
                && (generator_ref.starts_with("tree_scatter_") || generator_ref == "boulder")
            {
                natural += 1;
                assert!(
                    *avoid_urban,
                    "natural scatter {generator_ref} must avoid_urban"
                );
            }
        }
        assert!(natural > 0);

        // The new field survives a serde round-trip (serde default keeps older
        // records valid; a true value must persist).
        let json = serde_json::to_string(&record).expect("serialize");
        let back: RoomRecord = serde_json::from_str(&json).expect("deserialize");
        assert!(
            !crate::state::records_differ(&record, &back),
            "avoid_urban must round-trip"
        );
    }

    /// The DID path must equal the seed path fed the hashed DID - the
    /// contract that keeps `default_for_did` untouched while the manual
    /// re-roll uses `default_for_seed`. Compared through the same serde
    /// equality the editor's dirty check uses.
    #[test]
    fn default_for_did_equals_default_for_seed_of_hashed_did() {
        for s in 0u64..16 {
            let did = format!("did:test:{s}");
            let from_did = RoomRecord::default_for_did(&did);
            let from_seed =
                RoomRecord::default_for_seed(crate::seeded_defaults::fnv1a_64(&did), &did);
            assert!(
                !crate::state::records_differ(&from_did, &from_seed),
                "default_for_did diverged from default_for_seed(fnv1a_64(did)) for {did}"
            );
        }
    }

    #[test]
    fn default_for_seed_is_deterministic() {
        let a = RoomRecord::default_for_seed(0xABCD_1234, "did:test:reroll");
        let b = RoomRecord::default_for_seed(0xABCD_1234, "did:test:reroll");
        assert!(!crate::state::records_differ(&a, &b));
    }

    /// #1704: a seeded world is the record every peer reads back once it is
    /// saved - every float on the wire's 1/10 000 grid - so saving it moves
    /// nothing anyone draws. Its ground had moved: world 34's terrain read
    /// back differed by up to 9 cm in height, and its shoreline and the
    /// trees, flowers and tufts standing on it moved with that. Compared to
    /// the last bit, over procedural worlds and Berlin squares alike, since
    /// `records_differ` compares the written form, which cannot see a value
    /// between two steps of the grid.
    #[test]
    fn a_seeded_world_is_the_record_its_peers_read_back() {
        let number = |line: &str| line.trim().trim_end_matches(',').parse::<f32>().ok();
        // Two Debug forms of one part of a world, which holds no map, so
        // each is in order and prints every float to its last bit: equal,
        // but for a value of 512 or more, which may still move one step of
        // the grid on a second write (#1705) - a tenth of a millimetre of a
        // far position, a ten-thousandth of a hertz of the ambient track.
        let alike = |seed: u64, part: &str, ours: String, theirs: String| {
            assert_eq!(
                ours.lines().count(),
                theirs.lines().count(),
                "seed {seed}: {part}"
            );
            for (a, b) in ours.lines().zip(theirs.lines()).filter(|(a, b)| a != b) {
                let one_step_out = number(a)
                    .zip(number(b))
                    .is_some_and(|(x, y)| x.abs() >= 512.0 && (x - y).abs() < 1.5e-4);
                assert!(
                    one_step_out,
                    "seed {seed}: its {part} moved on the wire: {a} / {b}"
                );
            }
        };
        let mut berlin = 0;
        for seed in 1..=40u64 {
            let record = RoomRecord::default_for_seed(seed, "did:test:wire");
            berlin += usize::from(record.geo_source.is_some());
            let saved: RoomRecord = serde_json::from_str(
                &serde_json::to_string(&record).expect("a seeded world writes"),
            )
            .expect("and reads back");
            assert_eq!(record.generators, saved.generators, "seed {seed}");
            assert_eq!(record.traits, saved.traits, "seed {seed}");
            assert_eq!(record.default_landing, saved.default_landing, "seed {seed}");
            assert_eq!(record.geo_source, saved.geo_source, "seed {seed}");
            alike(
                seed,
                "placements",
                format!("{:#?}", record.placements),
                format!("{:#?}", saved.placements),
            );
            alike(
                seed,
                "environment",
                format!("{:#?}", record.environment),
                format!("{:#?}", saved.environment),
            );
        }
        assert!(berlin > 0, "the seeds cover a Berlin square");
    }

    /// #810 acceptance: the seeded tree scatters respect both entity
    /// budgets. Seeds 4 / 11 / 46 are the field-census worst offenders -
    /// pre-clamp they projected ~607k / ~978k / ~346k tree entities (the
    /// 500k `MAX_ROOM_ENTITIES` fail-stop territory, a 1.4 fps slideshow on
    /// wasm and the feeder for the #811 staging-pileup OOM). The estimate
    /// here re-derives each placed tree exactly as the compile will, so this
    /// guards the whole clamp chain, not just the arithmetic.
    #[test]
    fn seeded_vegetation_scatters_respect_entity_budgets() {
        use crate::pds::generator::Placement;
        // Seed 34 a farm's, with an orchard (#1791).
        for room_seed in [4u64, 11, 46, 34] {
            let record = RoomRecord::default_for_seed(room_seed, "did:test:budget");
            let mut projected = 0u64;
            for placement in &record.placements {
                // A seeded orchard's trees are charged as a stand's (#1791):
                // one copy a cell.
                let (generator_ref, count) = match placement {
                    Placement::Scatter {
                        generator_ref,
                        count,
                        ..
                    } => (generator_ref, *count),
                    Placement::Grid {
                        generator_ref,
                        counts,
                        ..
                    } if generator_ref == crate::seeded_defaults::room::fields::ORCHARD => {
                        (generator_ref, counts.iter().product())
                    }
                    _ => continue,
                };
                // Ground cover shares the ceiling with the trees (#911), so it
                // has to be counted here or the guard measures half the load.
                // Its props are primitive trees, so the node count is exact.
                if generator_ref.starts_with("ground_cover_") {
                    let generator = record
                        .generators
                        .get(generator_ref)
                        .expect("scatter references a derived generator");
                    projected += generator_entity_count(generator) * u64::from(count);
                    continue;
                }
                if !generator_ref.starts_with("tree_scatter_")
                    && generator_ref != crate::seeded_defaults::room::fields::ORCHARD
                {
                    continue;
                }
                let generator = record
                    .generators
                    .get(generator_ref)
                    .expect("scatter references a derived generator");
                let GeneratorKind::LSystem {
                    source_code,
                    finalization_code,
                    iterations,
                    seed,
                    angle,
                    step,
                    width,
                    elasticity,
                    tropism,
                    ..
                } = &generator.kind
                else {
                    // A stand of a species that is not a grammar (the
                    // fern, #1711) costs its node count, as the build
                    // charges it.
                    projected += generator_entity_count(generator) * u64::from(count);
                    continue;
                };
                let per_tree = crate::world_builder::lsystem::lsystem_entity_estimate(
                    source_code,
                    finalization_code,
                    *iterations,
                    *seed,
                    *angle,
                    *step,
                    *width,
                    *elasticity,
                    *tropism,
                    generator_ref,
                )
                .expect("seeded species grammars are valid");
                assert!(
                    per_tree <= TREE_ENTITY_BUDGET,
                    "seed {room_seed}: {generator_ref} expands to {per_tree} entities/tree"
                );
                projected += per_tree * u64::from(count);
            }
            assert!(
                projected <= ROOM_VEGETATION_ENTITY_BUDGET,
                "seed {room_seed}: {projected} projected vegetation entities"
            );
        }
    }

    /// #1792: every catalogue entry a world can place, built as the build
    /// draws a settlement member - its socio finish at either end of
    /// prosperity, its ruin at every escalation tier, a calm world's hearths
    /// lit - publishes as a record inside the soft budget, with room for the
    /// name and the type it is published under. Seven worlds in 443 published
    /// a vertical farm's at 107 to 112 KB, which a test of one world a theme
    /// could not see.
    #[test]
    fn every_entry_a_world_places_publishes_within_the_budget() {
        use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
        use crate::seeded_defaults::EscalationTier;
        // The generator record's `$type`, its `name` - a settlement member's
        // longest is `settlement_c3_secondary_0` - and their punctuation.
        const WRAPPER: usize = 160;
        let mut worst = (0, "");
        for entry in crate::catalogue::items::ENTRIES {
            let new = entry.build("did:plc:budget");
            for prosperity in [0.0, 1.0] {
                for escalation in [0.0, 0.4, 0.7, 1.0] {
                    for seed in [7u64, 4242] {
                        let mut built = new.clone();
                        crate::pds::material_finish::apply_socio_finish(
                            &mut built, prosperity, escalation,
                        );
                        crate::pds::ruin::apply_ruin_level(
                            &mut built,
                            escalation,
                            seed,
                            entry.ruin_max_lean(),
                        );
                        if EscalationTier::from_unit(escalation) == EscalationTier::Calm {
                            crate::seeded_defaults::room::life::light_the_hearths(&mut built, seed);
                        }
                        let bytes =
                            serialized_record_bytes(&built).expect("an entry serialises") + WRAPPER;
                        if bytes > worst.0 {
                            worst = (bytes, entry.slug());
                        }
                        assert!(
                            bytes <= SOFT_RECORD_BUDGET_BYTES,
                            "{} at prosperity {prosperity}, escalation {escalation}, seed {seed}: \
                             {bytes} B over the {SOFT_RECORD_BUDGET_BYTES} B budget",
                            entry.slug()
                        );
                    }
                }
            }
        }
        eprintln!("heaviest entry: {} at {} B", worst.1, worst.0);
    }

    /// The ground-cover tier must actually reach the record, and - unlike the
    /// trees and boulders - must deliberately *not* avoid the urban district:
    /// grass between the buildings is what makes a settlement look planted
    /// rather than dropped onto bare ground. Asserted so the opt-out reads as
    /// intentional rather than as a missed flag.
    #[test]
    fn seeded_ground_cover_is_emitted_and_grows_inside_settlements() {
        use crate::pds::generator::Placement;
        let record = (0u64..64)
            .map(|s| RoomRecord::default_for_did(&format!("did:test:gc{s}")))
            .find(|r| {
                r.placements.iter().any(|p| {
                    matches!(p, Placement::Scatter { generator_ref, .. }
                        if generator_ref.starts_with("ground_cover_"))
                })
            })
            .expect("a seed with ground cover");

        let mut covered = 0;
        for p in &record.placements {
            if let Placement::Scatter {
                generator_ref,
                avoid_urban,
                count,
                ..
            } = p
                && generator_ref.starts_with("ground_cover_")
            {
                covered += 1;
                assert!(
                    !*avoid_urban,
                    "{generator_ref} should grow inside the settlement"
                );
                assert!(*count > 0, "{generator_ref} placed zero instances");
                assert!(
                    record.generators.contains_key(generator_ref),
                    "{generator_ref} placement has no matching generator"
                );
            }
        }
        assert!(covered > 0);
    }

    /// Glacial rooms stay lifeless - the epic's binding decision.
    #[test]
    fn glacial_rooms_grow_no_ground_cover() {
        use crate::pds::generator::Placement;
        use crate::seeded_defaults::scene::{BiomeArchetype, SceneCharacter};
        let Some(seed) =
            (0u64..4096).find(|s| SceneCharacter::for_seed(*s).biome == BiomeArchetype::Glacial)
        else {
            panic!("no glacial seed found in the search range");
        };
        let record = RoomRecord::default_for_seed(seed, "did:test:glacial");
        assert!(
            !record.placements.iter().any(|p| matches!(
                p,
                Placement::Scatter { generator_ref, .. }
                    if generator_ref.starts_with("ground_cover_")
            )),
            "glacial seed {seed} grew ground cover"
        );
    }

    #[test]
    fn distinct_seeds_yield_distinct_rooms() {
        // A re-roll must actually change the room (same DID, new seed).
        let a = RoomRecord::default_for_seed(1, "did:test:reroll");
        let b = RoomRecord::default_for_seed(2, "did:test:reroll");
        assert!(
            crate::state::records_differ(&a, &b),
            "re-roll produced an identical room for two seeds"
        );
    }

    #[test]
    fn default_room_carries_micro_detail_layers() {
        for s in 0u64..4 {
            let record = RoomRecord::default_for_did(&format!("did:test:{s}"));
            assert!(
                record.generators.contains_key("boulder"),
                "seeded room lost its boulder generator"
            );
            assert!(
                record.generators.contains_key("ambient_particles"),
                "seeded room lost its ambient particle emitter"
            );
            let rock_scatters = record
                .placements
                .iter()
                .filter(|p| {
                    matches!(p, Placement::Scatter { generator_ref, .. } if generator_ref == "boulder")
                })
                .count();
            assert!(
                (1..=2).contains(&rock_scatters),
                "expected 1–2 boulder scatters, got {rock_scatters}"
            );
        }
    }

    #[test]
    fn seeded_rooms_grow_no_road_network() {
        // Roads (and the lot buildings they spawn) are too heavy for a good
        // default-room experience on wasm, so the RoadNetwork generator is
        // editor-opt-in only - no seeded room may carry one.
        for s in 0u64..64 {
            let record = RoomRecord::default_for_did(&format!("did:test:{s}"));
            assert!(
                crate::pds::room::find_road_config(&record).is_none(),
                "seeded room did:test:{s} must not carry a road network"
            );
        }
    }

    #[test]
    fn nightfall_dims_nocturnal_themes_and_is_identity_at_full_day() {
        let day = Environment::default();

        // A nocturnal luminosity dims the sun + ambient and darkens the sky.
        let mut night = Environment::default();
        apply_nightfall(0.12, &mut night);
        assert!(
            night.sun_illuminance.0 < day.sun_illuminance.0,
            "nightfall must dim the sun"
        );
        assert!(
            night.ambient_brightness.0 < day.ambient_brightness.0,
            "nightfall must dim ambient"
        );
        assert!(
            night.sky_color.0.iter().sum::<f32>() < day.sky_color.0.iter().sum::<f32>(),
            "nightfall must darken the sky"
        );
        // Survives the record sanitiser (no NaN / out-of-range fields).
        night.sanitize();
        assert!(night.sun_illuminance.0 > 0.0 && night.sun_illuminance.0.is_finite());

        // Full daylight is a perfect no-op - daylight themes are untouched.
        let mut unchanged = Environment::default();
        apply_nightfall(1.0, &mut unchanged);
        assert_eq!(unchanged.sun_illuminance.0, day.sun_illuminance.0);
        assert_eq!(unchanged.ambient_brightness.0, day.ambient_brightness.0);
        assert_eq!(unchanged.sky_color.0, day.sky_color.0);
    }

    #[test]
    fn default_room_survives_sanitize() {
        for s in 0u64..4 {
            let mut record = RoomRecord::default_for_did(&format!("did:test:{s}"));
            let generators_before = record.generators.len();
            let placements_before = record.placements.len();
            record.sanitize();
            assert_eq!(record.generators.len(), generators_before);
            assert_eq!(record.placements.len(), placements_before);
        }
    }

    /// No seeded tree stand derives past the record sanitiser's iteration
    /// cap (#1497). A loaded or fetched copy of a room is clamped to the cap
    /// on install, so a stand past it draws one tree on the login backdrop
    /// (`attract`, which installs the build unsanitised) and another in
    /// every loaded copy of the same seed: the build has to be a fixpoint of
    /// the sanitiser. `lsys_birch` ships at the cap, so every stand of it
    /// that rolls a year older is the case; seed 12 is the first to roll one.
    #[test]
    fn seeded_stands_stay_within_the_iteration_cap() {
        fn walk(seed: u64, name: &str, generator: &Generator) {
            if let GeneratorKind::LSystem { iterations, .. } = &generator.kind {
                assert!(
                    *iterations <= crate::pds::sanitize::limits::MAX_LSYSTEM_ITERATIONS,
                    "seed {seed}: {name} derives at {iterations} iterations, past the cap"
                );
            }
            for child in &generator.children {
                walk(seed, name, child);
            }
        }
        for seed in 1..=64u64 {
            let room = RoomRecord::default_for_seed(seed, "did:plc:corpus");
            for (name, generator) in &room.generators {
                walk(seed, name, generator);
            }
        }
    }
}
