//! What grows on a seeded world, and the stones that lie about it: its stands
//! of trees, its ground cover, its boulders, all under one budget.

use super::World;
use crate::grown::TREE_ENTITY_BUDGET;
use crate::pace::Pace;
use crate::pds::generator::{Generator, GeneratorKind, Placement};
use crate::pds::room::generator_entity_count;
use crate::pds::texture::{SovereignMaterialSettings, SovereignRockConfig, SovereignTextureConfig};
use crate::pds::types::{BiomeFilter, Fp, Fp2, Fp3, ScatterBounds, WaterRelation};
use crate::pds::{PrimCommon, TortureParams};
use crate::room::SeededGrass;
use crate::room::scatters::TreeSpecies;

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
            match crate::growing::lsystem_entity_estimate(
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

/// What a world leaves room for among its plants.
#[derive(Clone, Copy, Default)]
pub(super) struct Planted {
    /// Its farm's fruit tree, a catalogue slug (#1791).
    pub orchard: Option<&'static str>,
    /// Whether woods are sited on it later (#2090), of the same trees.
    pub woods: bool,
}

/// What a world's plants left for what is sited after them.
pub(super) struct Growth {
    /// The first stand whose tree stands as a giant, for the signature
    /// feature (#1781): its generator.
    pub giant: Option<String>,
    /// Each stand's species, and what one of its trees costs in entities.
    pub stands: Vec<(TreeSpecies, u64)>,
    /// The orchard's tree, fitted to the budget.
    pub orchard: Option<Generator>,
    /// Each stand's count with nothing taken from it for the woods.
    whole: std::collections::BTreeMap<String, u32>,
}

/// The generator the stand of number `i` is strewn from.
pub(super) fn stand_name(i: usize) -> String {
    format!("tree_scatter_{i}")
}

impl World<'_> {
    /// Strews the world with its plants and its stones.
    pub(super) async fn grow(
        &mut self,
        planted: Planted,
        grass: &SeededGrass,
        pace: &mut Pace,
    ) -> Growth {
        let tree_scatters = crate::TreeScatters::from_scene(&self.scene, self.seeds.climate);
        let ground_cover =
            crate::room::GroundCoverScatters::from_scene(&self.scene, self.seeds.climate);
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
            let mut tree_gen = species_entry.build(self.did);
            // Apply this stand's material re-skin (#910). Purely a material
            // edit - geometry is untouched, so the L-system mesh cache
            // (keyed on the geometry fingerprint) still shares one derivation
            // across every variant of a species, while the separate material
            // cache keeps the variants' textures apart.
            if let GeneratorKind::LSystem { materials, .. } = &mut tree_gen.kind {
                crate::catalogue::apply_named(species_entry.variants(), scatter.variant, materials);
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
            self.colour_leaves(&mut tree_gen);
            pending_tree_scatters.push((scatter, tree_gen, per_tree_entities));
            pace.rest().await;
        }

        // A farm's orchard (#1791): its theme's fruit tree, measured as a
        // stand's, its every tree reserved from the budget below whether or not
        // its ground is found - the world's other draws come before it is sited.
        let orchard_tree = planted.orchard.and_then(|slug| {
            let mut tree = crate::catalogue::by_slug(slug)?.build(self.did);
            let per_tree = fit_tree_budget(&mut tree, slug);
            self.colour_leaves(&mut tree);
            Some((tree, per_tree))
        });
        let orchard_reserve = orchard_tree.as_ref().map_or(0, |(_, per_tree)| {
            u64::from(crate::room::fields::ORCHARD_TREES * crate::room::fields::ORCHARD_ROWS)
                * per_tree
        });

        // Ground-cover tier (#911): the cheap card props below the trees.
        // These are primitive trees, not grammars, so their per-instance cost
        // is just the node count - exact, and no iteration stepping needed.
        let mut pending_ground_cover = Vec::with_capacity(ground_cover.scatters.len());
        let mut tint = grass.tint();
        for scatter in ground_cover.scatters.iter() {
            let Some(entry) = crate::catalogue::by_slug(scatter.species.slug()) else {
                // Pool slugs are compile-time constants guarded by the
                // deriver's catalogue-resolution test.
                continue;
            };
            let mut built = entry.build(self.did);
            if !tint.apply(scatter.species, &mut built) {
                self.colour_leaves(&mut built);
            }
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
        // The woods (#2090) are planted from the same trees: their part is
        // kept back as the orchard's is.
        let woods_reserve = if planted.woods {
            crate::room::woods::MOST_ENTITIES
        } else {
            0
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
        let giant = pending_tree_scatters
            .iter()
            .position(|(scatter, _, _)| {
                crate::room::feature::stands_as_giant(scatter.species.slug())
            })
            .map(stand_name);
        // What the woods are planted with (#2090), once their ground is chosen.
        let stands: Vec<(TreeSpecies, u64)> = pending_tree_scatters
            .iter()
            .map(|(scatter, _, per_tree)| (scatter.species, *per_tree))
            .collect();
        let strewn = if planted.woods {
            crate::room::woods::strewn(self.scene.biome)
        } else {
            1.0
        };
        // Each stand's count with nothing taken from it for the woods.
        let mut whole_counts = std::collections::BTreeMap::new();
        for (idx, (scatter, tree_gen, _)) in pending_tree_scatters.into_iter().enumerate() {
            let whole = ((f64::from(scatter.count) * scale) as u32).max(1);
            let count = ((f64::from(scatter.count) * scale * strewn) as u32).max(1);
            let scatter_gen_name = stand_name(idx);
            whole_counts.insert(scatter_gen_name.clone(), whole);
            self.generators.insert(scatter_gen_name.clone(), tree_gen);
            self.placements.push(Placement::Scatter {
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
                    let mut n = crate::room::scatters::stand_naturalness(
                        scatter.species,
                        self.shape.height_scale,
                        self.water_y,
                    );
                    self.probe
                        .relax_unsatisfiable_bands(&mut n, scatter.center, scatter.radius);
                    n
                },
            });
        }

        let bare = self.bare_layers();
        for (idx, (scatter, cover_gen, _)) in pending_ground_cover.into_iter().enumerate() {
            let count = ((f64::from(scatter.count) * scale) as u32).max(1);
            let cover_gen_name = format!("ground_cover_{idx}");
            self.generators.insert(cover_gen_name.clone(), cover_gen);
            self.placements.push(Placement::Scatter {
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
                    // Where snow lies the bare earth is the ground's own
                    // first layer, the second its paving.
                    biomes: {
                        let mut layers = scatter.species.biome_layers();
                        if layers.contains(&1) {
                            let more = bare.iter().filter(|layer| !layers.contains(layer));
                            let more: Vec<u8> = more.copied().collect();
                            layers.extend(more);
                        }
                        layers
                    },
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
                        .naturalness(self.shape.height_scale, self.water_y);
                    // Habitat bands (#914) are exempt from relaxation: a
                    // shoreline or shallows band covering a sliver of the
                    // disc is the band working, not the band unsatisfiable
                    // - see `water_band_is_habitat`.
                    if !scatter.species.water_band_is_habitat() {
                        self.probe.relax_unsatisfiable_bands(
                            &mut n,
                            scatter.center,
                            scatter.radius,
                        );
                    }
                    n
                },
            });
        }
        self.strew_boulders();
        Growth {
            giant,
            stands,
            orchard: orchard_tree.map(|(tree, _)| tree),
            whole: whole_counts,
        }
    }

    fn strew_boulders(&mut self) {
        let rock_scatters = crate::RockScatters::from_scene(&self.scene, self.seeds.climate);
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
                    base_color: Fp3(self.palette.rock_stone),
                    roughness: Fp(0.95),
                    uv_scale: Fp(1.5),
                    texture: SovereignTextureConfig::Rock(SovereignRockConfig {
                        color_light: Fp3(self.palette.rock_stone),
                        color_dark: Fp3(self.palette.rock_gap),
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
        self.generators.insert("boulder".to_string(), boulder);
        // Boulders avoid manicured grass: they lie on rock and on bare earth.
        let mut on = self.bare_layers().to_vec();
        on.push(2);
        on.sort_unstable();
        for rock in rock_scatters.scatters.iter() {
            self.placements.push(Placement::Scatter {
                generator_ref: "boulder".to_string(),
                bounds: ScatterBounds::Circle {
                    center: Fp2(rock.center),
                    radius: Fp(rock.radius),
                },
                count: rock.count,
                local_seed: rock.local_seed,
                biome_filter: BiomeFilter {
                    biomes: on.clone(),
                    water: WaterRelation::Above,
                },
                snap_to_terrain: true,
                random_yaw: true,
                // Keep boulders out of the built-up urban district.
                avoid_urban: true,
                float_on_water: false,
                naturalness: crate::room::rocks::field_naturalness(),
            });
        }
    }

    /// Turns the leaves of `plant` as those of a strange world are
    /// ([`crate::room::strange::Strangeness::leaf`]).
    fn colour_leaves(&self, plant: &mut Generator) {
        if let Some(strange) = &self.strange {
            strange.colour_leaves(plant);
        }
    }

    /// The layers of its ground that are bare earth: a square of Berlin has
    /// no paving among them.
    fn bare_layers(&self) -> &'static [u8] {
        if self.strange.is_some() {
            crate::room::town::paving::bare_layers(self.scene.biome)
        } else {
            &[1]
        }
    }

    /// Where no grove was sited - on land that has no room for one - the trees
    /// meant for it stay strewn: nothing took them.
    pub(super) fn strew_whole_stands(&mut self, growth: &Growth) {
        for placement in &mut self.placements {
            if let Placement::Scatter {
                generator_ref,
                count,
                ..
            } = placement
                && let Some(whole) = growth.whole.get(generator_ref.as_str())
            {
                *count = *whole;
            }
        }
    }
}
