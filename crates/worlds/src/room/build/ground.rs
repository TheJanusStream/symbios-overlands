//! The ground of a seeded world, wired: its terrain, what paints it, and the
//! water on it.

use super::{Seeds, World};
use crate::pace::Pace;
use crate::pds::generator::{Generator, GeneratorKind, Placement, WaterSurface};
use crate::pds::terrain::SovereignTerrainConfig;
use crate::pds::types::{Fp, Fp2, Fp3, Fp4, Fp64, TransformData};
use crate::room::SeededGrass;
use crate::room::land::Land;
use crate::room::town::style::Style;
use crate::seeded::SceneCharacter;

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

/// Fallen leaves: as many as the generator takes, and how many times to the
/// ground's own tile they repeat, so that one is a hand long (#2143).
const LITTER_LEAVES: f64 = 24.0;
const LITTER_REPEATS: f32 = 3.0;

/// How long and how wide a leaf lies in its cell, and a conifer's needles.
const LEAF: (f64, f64) = (1.15, 0.5);
const NEEDLE: (f64, f64) = (1.7, 0.14);

/// Grid size of the derive-time proxy heightmap used for settlement
/// siting (#905). At the default 512-cell / ~2 m terrain this is a
/// ~10 m proxy cell - building-footprint scale, coarse enough that
/// the synchronous generation stays a low-single-digit-millisecond
/// cost inside [`super::build_room`].
const SETTLEMENT_PROXY_GRID: u32 = 96;

/// How many cells to a side a composed land is read at (#2116): some 6 m
/// each, a lot's width, so that a terrace's step and a river's bank are seen.
const LAND_GRID: u32 = 160;

/// How many cells to a side a land is walked at: some three metres each.
/// Reading it is most of what a world's places cost, by the square of this.
const WALKED_GRID: u32 = 320;

/// The ground a world's sites are read on (#905), against its water at
/// `water_y`: the proxy of the ground `terrain_cfg` generates with its shapes
/// on it - a composed land's, and what the owner of a saved world laid.
pub(crate) fn settlement_probe(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
) -> crate::TerrainProbe {
    match rough(terrain_cfg, water_y, LAND_GRID) {
        Rough::Bare(ground) => crate::TerrainProbe::new(&ground, water_y),
        Rough::ToShape(job) => shaped(job.run_land(), water_y),
    }
}

/// [`settlement_probe`] at a `pace`: laying the shapes is by far the longest
/// single step of a world's making.
pub(super) async fn settlement_probe_in_steps(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
    pace: &mut Pace,
) -> crate::TerrainProbe {
    probe_in_steps(terrain_cfg, water_y, LAND_GRID, pace).await
}

/// The ground as the feet of somebody who walks it have it, at a `pace`: near
/// enough as it is drawn that a bank of a few steps' width is one.
pub(super) async fn walking_probe_in_steps(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
    pace: &mut Pace,
) -> crate::TerrainProbe {
    probe_in_steps(terrain_cfg, water_y, WALKED_GRID, pace).await
}

/// [`walking_probe_in_steps`] in one go.
#[cfg(test)]
pub(crate) fn walking_probe(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
) -> crate::TerrainProbe {
    let mut pace = Pace::at_once();
    futures_lite::future::block_on(walking_probe_in_steps(terrain_cfg, water_y, &mut pace))
}

/// A composed land's ground at `grid` cells to a side.
async fn probe_in_steps(
    terrain_cfg: &SovereignTerrainConfig,
    water_y: f32,
    grid: u32,
    pace: &mut Pace,
) -> crate::TerrainProbe {
    match rough(terrain_cfg, water_y, grid) {
        Rough::Bare(ground) => crate::TerrainProbe::new(&ground, water_y),
        Rough::ToShape(job) => shaped(pace.run(*job).await, water_y),
    }
}

/// A coarse ground, and what is left to do to it.
enum Rough {
    Bare(gen_jobs::HeightmapData),
    ToShape(Box<gen_jobs::GenJob>),
}

fn shaped(done: gen_jobs::GenResult, water_y: f32) -> crate::TerrainProbe {
    let gen_jobs::GenResult::Heightmap(shaped) = done else {
        unreachable!("a shaping job yields a heightmap");
    };
    crate::TerrainProbe::new(&shaped, water_y)
}

/// The ground of `terrain_cfg`, a composed land's at `grid` cells to a side.
fn rough(terrain_cfg: &SovereignTerrainConfig, water_y: f32, grid: u32) -> Rough {
    let slope = terrain_cfg.shore_slope.on_wire().0;
    if terrain_cfg.shapes.is_empty() && slope <= 0.0 {
        let params = crate::pds::terrain::heightmap_params_as_derived(terrain_cfg);
        let ground = gen_jobs::run_heightmap_proxy(&params, SETTLEMENT_PROXY_GRID);
        return Rough::Bare(ground);
    }
    let params = crate::pds::terrain::heightmap_params(terrain_cfg);
    let ground = gen_jobs::run_heightmap_proxy(&params, grid);
    let half = (ground.width.saturating_sub(1)) as f32 * ground.scale * 0.5;
    let mut shapes = terrain_cfg.engine_shapes();
    for shape in &mut shapes {
        shape.move_by([half, half]);
    }
    Rough::ToShape(Box::new(gen_jobs::GenJob::ShapeCoast {
        land: ground,
        shapes,
        sea: water_y,
        slope,
    }))
}

/// The terrain of a world of `scene`, painted - a composed `land` written into
/// it, its place's streets paved, and without one Berlin's - with the grass
/// that grows on it and the ground layer that paves.
pub(super) fn terrain(
    seeds: Seeds,
    scene: &SceneCharacter,
    palette: &crate::RoomPalette,
    shape: &crate::TerrainShape,
    land: Option<(&Style, &Land)>,
) -> (SovereignTerrainConfig, SeededGrass, u8) {
    let textures = crate::BiomeTextures::from_scene(scene, seeds.climate);
    let mut terrain_cfg = SovereignTerrainConfig {
        seed: seeds.land,
        ..SovereignTerrainConfig::default()
    };
    apply_shape_to_terrain_config(shape, &mut terrain_cfg);
    apply_palette_to_material(palette, &mut terrain_cfg.material);
    apply_shape_to_material(shape, land.is_none(), &mut terrain_cfg.material);
    apply_textures_to_material(&textures, &mut terrain_cfg.material);
    apply_biome_signature_surface(
        scene.biome,
        seeds.climate,
        palette,
        &mut terrain_cfg.material,
    );
    // The world's grass (#1703): its colours its own grass layer's, how it
    // grows - dryness, height, width, clumps, flowers - its biome's, all
    // varied per seed; and its ground cover's grass and wildflower cards
    // tinted to it below.
    let seeded_grass = crate::room::SeededGrass::from_scene(scene, palette, seeds.climate);
    terrain_cfg.grass = seeded_grass.config.clone();
    let mut paving = 1;
    if let Some((style, land)) = land {
        land.write(&mut terrain_cfg);
        let shore =
            (land.quiet.sea + crate::room::town::paving::BARE_ICE) / terrain_cfg.bands_over().0;
        paving =
            crate::room::town::paving::lay(style, scene.biome, shore, &mut terrain_cfg.material);
    } else {
        crate::room::town::paving::lay_in_berlin(scene.theme, &mut terrain_cfg.material);
    }
    (terrain_cfg, seeded_grass, paving)
}

/// How hard the wind blows over the grass and the water of a world as lively
/// as `lively`, against its climate's own.
pub(crate) fn wind(lively: f32) -> f32 {
    0.6 + 0.8 * lively
}

impl World<'_> {
    /// The sea's surface: its palette's colours, its own dynamics.
    fn sea(&self) -> WaterSurface {
        let water_dynamics = crate::WaterDynamics::from_scene(&self.scene, self.seeds.sky);
        let mut water_surface = WaterSurface {
            shallow_color: Fp4(self.palette.water_shallow),
            deep_color: Fp4(self.palette.water_deep),
            ..WaterSurface::default()
        };
        apply_water_dynamics(&water_dynamics, &mut water_surface);
        water_surface.wave_scale = Fp(water_surface.wave_scale.0 * wind(self.lively));
        water_surface
    }

    /// A signature lake's water (#1793): the sea's, calmer and deep.
    pub(super) fn lake_water(&self) -> WaterSurface {
        use crate::room::lake::{CALM, DEEP};
        let mut surface = self.sea();
        surface.wave_scale = Fp(surface.wave_scale.0 * CALM);
        surface.foam_amount = Fp(surface.foam_amount.0 * CALM);
        surface.shallow_color.0[3] = surface.shallow_color.0[3].max(DEEP);
        surface
    }

    /// Lays `shapes` on the ground that is there already: the brow a visitor
    /// lands on, once the place is laid out, and a lake beside it.
    pub(super) fn shape(&mut self, shapes: &[crate::pds::ShapedPiece]) {
        self.probe = self.probe.shaped(shapes);
        if let Some(base) = self.generators.get_mut("base_terrain")
            && let GeneratorKind::Terrain(terrain) = &mut base.kind
        {
            terrain
                .shapes
                .extend(shapes.iter().cloned().map(Into::into));
        }
    }

    /// Puts the terrain into the world, its water with it.
    pub(super) fn lay_ground(&mut self, terrain_cfg: SovereignTerrainConfig) {
        let water_surface = self.sea();
        // Strict scheme: a single named generator describes the whole
        // region. Terrain sits at the root (only valid position for
        // Terrain) and the room's water is a child of it (only valid
        // position for Water). Saving `base_terrain` to inventory now
        // captures the entire homeworld - heightmap + water - as one
        // portable blueprint.
        let mut base_region = Generator::from_kind(GeneratorKind::Terrain(terrain_cfg));
        // Water altitude is the seeded `water_level_fraction` of the
        // seeded `height_scale` (`water_y`, which the probe is read
        // against as well). Expressed as a fraction so a tall craggy
        // room and a short rolling room can both read as "30 %
        // submerged" - the absolute Y differs but the proportion of
        // land vs water stays meaningful. Archetype + biome biases
        // happen inside `TerrainShape::from_scene`.
        base_region.children.push(Generator {
            kind: GeneratorKind::Water {
                surface: water_surface,
            },
            transform: TransformData {
                translation: Fp3([0.0, self.water_y, 0.0]),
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
        self.generators
            .insert("base_terrain".to_string(), base_region);
        self.placements.push(Placement::Absolute {
            generator_ref: "base_terrain".to_string(),
            transform: TransformData::default(),
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        });
    }

    /// The terrain's record, once it is laid.
    pub(super) fn terrain_mut(&mut self) -> Option<&mut SovereignTerrainConfig> {
        match self.generators.get_mut("base_terrain").map(|g| &mut g.kind) {
            Some(GeneratorKind::Terrain(terrain)) => Some(terrain),
            _ => None,
        }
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
    palette: &crate::RoomPalette,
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

/// Write a [`crate::TerrainShape`] onto every
/// heightmap-shape field of a `SovereignTerrainConfig` - generator
/// algorithm, FBM / Voronoi knobs, height/cell scale, erosion. The
/// `seed`, `grid_size`, and `material` fields are intentionally left
/// alone: `seed` is set separately from the room DID, `grid_size` is
/// a fixed resolution choice, and `material` (splat layers + rules)
/// is updated by [`apply_shape_to_material`] / `apply_palette_to_material`.
fn apply_shape_to_terrain_config(shape: &crate::TerrainShape, cfg: &mut SovereignTerrainConfig) {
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
/// ([`TerrainShape::square_splat_rules`](crate::TerrainShape::square_splat_rules)).
fn apply_shape_to_material(
    shape: &crate::TerrainShape,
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
    textures: &crate::BiomeTextures,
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
pub(super) fn apply_biome_signature_surface(
    biome: crate::seeded::BiomeArchetype,
    seed: u64,
    palette: &crate::RoomPalette,
    material: &mut crate::pds::terrain::SovereignMaterialConfig,
) {
    use crate::pds::texture::{
        SovereignCrackedEarthConfig, SovereignForestFloorConfig, SovereignGravelConfig,
        SovereignIceConfig, SovereignLavaConfig, SovereignLichenConfig, SovereignMossConfig,
        SovereignSandConfig, SovereignSnowConfig, SovereignTextureConfig as T,
    };
    use crate::seeded::BiomeArchetype;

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
    let forest_floor = |seed, (length, width): (f64, f64)| {
        T::ForestFloor(SovereignForestFloorConfig {
            seed,
            litter_scale: Fp64(LITTER_LEAVES),
            leaf_length: Fp64(length),
            leaf_width: Fp64(width),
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
            material.layers[0] = forest_floor(sig, NEEDLE);
            material.layer_repeats[0] = Fp(LITTER_REPEATS);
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
            material.layers[0] = forest_floor(sig, LEAF);
            material.layer_repeats[0] = Fp(LITTER_REPEATS);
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

/// The one colour a layer of a seeded world's ground has from far off.
pub(super) fn plain_colour(texture: &crate::pds::texture::SovereignTextureConfig) -> [f32; 3] {
    use crate::pds::texture::SovereignTextureConfig as T;
    let mean = |a: &Fp3, b: &Fp3, t: f32| [0, 1, 2].map(|i| a.0[i] + (b.0[i] - a.0[i]) * t);
    match texture {
        T::Ground(c) => mean(&c.color_dry, &c.color_moist, 0.5),
        // The names are the wrong way round: see `RoomPalette::rock_stone`.
        T::Rock(c) => mean(&c.color_dark, &c.color_light, 0.15),
        T::Sand(c) => mean(&c.color_crest, &c.color_trough, 0.35),
        T::Snow(c) => mean(&c.color_snow, &c.color_shadow, 0.2),
        T::CrackedEarth(c) => mean(&c.color_plate, &c.color_crack, 0.2),
        T::Gravel(c) => mean(&c.color_stone, &c.color_fines, 0.4),
        T::ForestFloor(c) => mean(&c.color_humus, &c.color_leaf, 0.45),
        T::Lava(c) => mean(&c.color_crust, &c.color_glow, 0.08),
        T::Ice(c) => mean(&c.color_ice, &c.color_crack, 0.15),
        T::Moss(c) => mean(&c.color_tip, &c.color_deep, 0.4),
        T::Lichen(c) => mean(&c.color_rock, &c.color_lichen_a, 0.3),
        _ => [0.5; 3],
    }
}

fn apply_ground(
    src: &crate::GroundTextureParams,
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
fn apply_water_dynamics(src: &crate::WaterDynamics, dst: &mut WaterSurface) {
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
