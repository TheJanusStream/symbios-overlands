//! Offload-routed surface-texture bakes (#807).
//!
//! On **native**, [`super::material::build_procedural_material`] dispatches
//! texture generation through the upstream `TextureConfig::spawn` path - a
//! private rayon pool plus the upstream `patch_material_textures` system,
//! registered for the [`WeatheredMaterial`] every part is (#1686). On
//! **wasm** that "pool" degrades to Bevy's single-threaded task executor:
//! every avatar / construct / primitive texture bakes **on the main
//! thread**, which is the dominant half of the avatar re-roll freeze (#807 -
//! a reseed rebuilds ~130 image handles synchronously).
//!
//! This module is the wasm replacement: the bake runs as a
//! [`GenJob::TextureBake`] on the pooled gen-worker (see [`crate::offload`]),
//! and [`poll_surface_bakes`] drives the upstream patch system's own core
//! ([`store_generated_texture_map`] + [`apply_generated_handles`], both public
//! since 0.10.3 for exactly this - #1170 finding 39) rather than re-deriving
//! it: the worker's finished pixels go in, handles come out, and every waiting
//! material takes them in its `StandardMaterial` base. In-flight bakes are **coalesced** by
//! [`TextureCacheKey`]: mirrored parts (wheels, lamps) that request the same
//! fingerprint while a bake is airborne just join its target list instead of
//! dispatching a duplicate job.
//!
//! The resource and poll system are registered on every target (they are
//! empty no-ops on native, where dispatch is cfg'd to the upstream path), so
//! only the dispatch fork itself is target-gated.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::tasks::Task;
use bevy_symbios_texture::{
    TextureCache, TextureCacheKey, TextureConfig, TextureMap, apply_generated_handles,
    store_generated_texture_map,
};

use crate::offload::{GenJob, GenResult};
use crate::weathered::WeatheredMaterial;

/// In-flight offloaded surface bakes, keyed by the same content fingerprint
/// the [`TextureCache`] uses - the coalescing map described in the module doc.
#[derive(Resource, Default)]
pub struct PendingSurfaceBakes {
    jobs: HashMap<TextureCacheKey, PendingBake>,
}

impl PendingSurfaceBakes {
    /// Whether nothing is being baked.
    pub(crate) fn is_idle(&self) -> bool {
        self.jobs.is_empty()
    }

    /// Whether `material` still waits for its bake.
    pub(crate) fn is_awaited_by(&self, material: AssetId<WeatheredMaterial>) -> bool {
        self.jobs
            .values()
            .any(|bake| bake.targets.iter().any(|target| target.id() == material))
    }

    /// How many bakes nobody waits for are under way (#2100).
    pub(crate) fn unasked(&self) -> usize {
        self.jobs.values().filter(|b| b.targets.is_empty()).count()
    }

    /// Begin `bake` for a region nobody is in yet: it goes into the
    /// [`TextureCache`] like any other, and a material that asks for it while
    /// it runs joins it like any other. `false` where it runs already.
    pub(super) fn begin_unasked(
        &mut self,
        bake: super::material::SurfaceBake,
        now: f64,
        log: Option<&mut crate::diagnostics::SessionLog>,
    ) -> bool {
        if self.jobs.contains_key(&bake.key) {
            return false;
        }
        let size = bake.key.width;
        self.begin(bake.key, bake.job, size, Vec::new(), bake.is_card, now, log);
        true
    }

    #[allow(clippy::too_many_arguments)] // Each is a part of the job or its log line.
    fn begin(
        &mut self,
        key: TextureCacheKey,
        job: gen_jobs::TextureBakeJob,
        size: u32,
        targets: Vec<Handle<WeatheredMaterial>>,
        is_card: bool,
        now: f64,
        log: Option<&mut crate::diagnostics::SessionLog>,
    ) {
        // Low fingerprint bits are plenty to pair Started/Completed in the log.
        let job_name = format!("surface_tex_{}_{:08x}", key.kind, key.fingerprint as u32);
        let task = crate::offload::offload(GenJob::TextureBake {
            job: Box::new(job),
            width: size,
            height: size,
        });
        if let Some(log) = log {
            log.info(
                now,
                crate::diagnostics::event::EventPayload::OffloadJobStarted {
                    job: job_name.clone(),
                },
            );
        }
        self.jobs.insert(
            key,
            PendingBake {
                task,
                is_card,
                targets,
                spawned_at: now,
                job_name,
            },
        );
    }
}

/// One airborne bake and every material waiting on it.
struct PendingBake {
    task: Task<GenResult>,
    /// Selects the sampler [`store_generated_texture_map`] uploads with:
    /// `true` → clamp-to-edge, alpha-masked card; `false` → repeat-tiling
    /// surface.
    is_card: bool,
    /// Materials whose texture slots receive the generated images. Grows when
    /// an identical config is requested while this bake is in flight.
    targets: Vec<Handle<WeatheredMaterial>>,
    /// Session-relative dispatch time for the completion-latency metric.
    spawned_at: f64,
    /// Stable job name pairing the `OffloadJobStarted`/`Completed` log events.
    job_name: String,
}

/// `symbios_texture::for_each_generator!` callback: the
/// [`TextureConfig`] → [`gen_jobs::TextureBakeJob`] mapper. Both enums are
/// generated from the same registry rows (and the wrapper re-exports the core
/// config types), so this match is in lock-step with the full generator
/// catalogue automatically - a new upstream generator flows through with no
/// app edit.
macro_rules! define_surface_bake_job {
    ($(($variant:ident, $module:ident, $config_ty:ty, $generator_ty:ty, $kind:ident)),* $(,)?) => {
        /// Map a material's texture config to its offloadable bake job.
        /// `None` for [`TextureConfig::None`] - nothing to bake.
        pub(super) fn surface_bake_job(cfg: &TextureConfig) -> Option<gen_jobs::TextureBakeJob> {
            match cfg {
                TextureConfig::None => None,
                $(TextureConfig::$variant(c) => {
                    Some(gen_jobs::TextureBakeJob::$variant(c.clone()))
                })*
            }
        }
    };
}
gen_jobs::for_each_generator!(define_surface_bake_job);

/// Dispatch (or coalesce) one offloaded surface bake. Runs inside a
/// [`Commands::queue`] closure from
/// [`super::material::build_procedural_material`], so it has `&mut World` and
/// no caller signature had to grow a resource.
// Only the wasm dispatch fork queues this; native builds carry it solely so
// the wasm path stays compile-checked from native development.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn dispatch_surface_bake(
    world: &mut World,
    key: TextureCacheKey,
    job: gen_jobs::TextureBakeJob,
    size: u32,
    target: Handle<WeatheredMaterial>,
    is_card: bool,
) {
    let mut pending = world.resource_mut::<PendingSurfaceBakes>();

    // Coalesce: an identical config is already baking - join its target list.
    if let Some(bake) = pending.jobs.get_mut(&key) {
        bake.targets.push(target);
        return;
    }

    let now = world
        .get_resource::<Time>()
        .map_or(0.0, |t| t.elapsed_secs_f64());
    world.resource_scope(|world, mut pending: Mut<PendingSurfaceBakes>| {
        let mut log = world.get_resource_mut::<crate::diagnostics::SessionLog>();
        pending.begin(
            key,
            job,
            size,
            vec![target],
            is_card,
            now,
            log.as_deref_mut(),
        );
    });
}

/// Drain finished offloaded surface bakes: hand the worker's pixels to
/// [`store_generated_texture_map`] (persist for a disk store, upload - a pure
/// buffer move, since the worker mip-chained them - then cache), and give the
/// resulting handles to every waiting material via
/// [`apply_generated_handles`] on its base. Same two calls the upstream
/// `patch_material_textures` system makes; a no-op wherever nothing
/// dispatches (native, headless).
#[allow(clippy::too_many_arguments)]
pub(super) fn poll_surface_bakes(
    mut pending: ResMut<PendingSurfaceBakes>,
    mut materials: ResMut<Assets<WeatheredMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Option<ResMut<TextureCache>>,
    time: Option<Res<Time>>,
    mut metrics: Option<ResMut<crate::diagnostics::MetricsRegistry>>,
    mut session_log: Option<ResMut<crate::diagnostics::SessionLog>>,
) {
    if pending.jobs.is_empty() {
        return;
    }

    let mut done: Vec<(TextureCacheKey, GenResult)> = Vec::new();
    for (key, bake) in pending.jobs.iter_mut() {
        if let Some(result) =
            futures_lite::future::block_on(futures_lite::future::poll_once(&mut bake.task))
        {
            done.push((key.clone(), result));
        }
    }

    let now = time.map_or(0.0, |t| t.elapsed_secs_f64());
    for (key, result) in done {
        let bake = pending
            .jobs
            .remove(&key)
            .expect("a just-polled bake is still in the map");

        // A texture-bake job only ever yields a texture; count an unexpected
        // variant as an offload error (E-4) and leave the targets on their
        // flat fallback colour rather than panic (upstream's error arm ditto).
        let GenResult::Texture(data) = result else {
            if let Some(m) = metrics.as_deref_mut() {
                crate::diagnostics::samplers::offload_job_error(m);
            }
            if let Some(log) = session_log.as_deref_mut() {
                log.error(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobFailed {
                        job: bake.job_name.clone(),
                        reason: "offload job yielded a non-texture result".into(),
                    },
                );
            }
            warn!(
                "surface-texture offload job yielded an unexpected result - {} materials keep \
                 their flat colour",
                bake.targets.len()
            );
            continue;
        };

        let map = TextureMap {
            albedo: data.albedo,
            normal: data.normal,
            roughness: data.roughness,
            emissive: data.emissive,
            // Mip chains are computed inside the job; older workers that sent
            // base-only data deserialise the count to 1 and the upload
            // mip-chains here instead.
            mip_level_count: data.mip_level_count,
            width: data.width,
            height: data.height,
        };

        // Persist / upload / cache, in the one order that works (the upload
        // consumes the map, so a disk store has to see the pixels first).
        let handles = store_generated_texture_map(
            map,
            bake.is_card,
            Some(&key),
            cache.as_deref_mut(),
            &mut images,
        );

        for target in &bake.targets {
            if let Some(mut mat) = materials.get_mut(target) {
                apply_generated_handles(&mut mat.base, &handles);
            }
            // A despawned target (rapid re-roll / editor drag) has simply
            // dropped its material; skipping it here lets the handle die.
        }

        let latency = now - bake.spawned_at;
        if let Some(m) = metrics.as_deref_mut() {
            crate::diagnostics::samplers::texture_bake_latency_secs(m, latency);
        }
        if let Some(log) = session_log.as_deref_mut() {
            log.info(
                now,
                crate::diagnostics::event::EventPayload::OffloadJobCompleted {
                    job: bake.job_name.clone(),
                    duration_secs: latency,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gen_jobs::TextureBakeJob;

    #[test]
    fn none_config_maps_to_no_job() {
        assert!(surface_bake_job(&TextureConfig::None).is_none());
    }

    #[test]
    fn every_bakeable_config_maps_to_its_matching_job_variant() {
        // Spot-check across the registry: a tiling surface, a card, and the
        // emissive generator. The macro generates the full table from the same
        // registry rows as `TextureBakeJob` itself, so variant-name drift is a
        // compile error rather than a runtime mismatch - these assertions
        // guard the *payload* wiring (config cloned into the job).
        let bark = TextureConfig::Bark(bevy_symbios_texture::bark::BarkConfig::default());
        assert!(matches!(
            surface_bake_job(&bark),
            Some(TextureBakeJob::Bark(_))
        ));

        let leaf = TextureConfig::Leaf(bevy_symbios_texture::leaf::LeafConfig::default());
        assert!(matches!(
            surface_bake_job(&leaf),
            Some(TextureBakeJob::Leaf(_))
        ));

        let lava = TextureConfig::Lava(bevy_symbios_texture::lava::LavaConfig::default());
        assert!(matches!(
            surface_bake_job(&lava),
            Some(TextureBakeJob::Lava(_))
        ));
    }

    // The emissive-sentinel test that used to live here went with the mirror
    // it guarded (#1133). It was a copy of an upstream test asserting the
    // behaviour of a copy of an upstream function, so it could only ever
    // confirm that the two copies had not drifted YET - and it passed for as
    // long as a maintainer remembered to sync both. The function is now
    // `bevy_symbios_texture::apply_emissive_map`, called directly, and its
    // behaviour is that crate's to test.

    /// **The two bake paths must produce the same pixels, for every generator**
    /// (#1133).
    ///
    /// `build_procedural_material` forks completely by target: native spawns
    /// the upstream `PendingTexture` onto that crate's rayon pool, wasm maps
    /// the same config into a `gen_jobs::TextureBakeJob` and runs it in the
    /// worker. Nothing checked they agreed. The parity test that existed
    /// compared the two `StandardMaterial`s - base colour, roughness, alpha
    /// mode, the cache-hit slot writes - and never a single texel, so an
    /// upstream change to generator post-processing or to the mip chain would
    /// have applied to native peers only, and the two targets would render the
    /// same record differently with no compile error and no failing test.
    ///
    /// Cheap and native-only because both paths are callable here: the
    /// upstream side is `generate_sync().with_mips()`, which is verbatim what
    /// its rayon closure computes (`async_gen.rs`: `f().map(TextureMap::with_mips)`),
    /// and the worker side is the job's own `run()`.
    ///
    /// Driven off `TextureConfig::all_defaults()` rather than a hand-listed
    /// set, so a generator added upstream is covered the day it appears
    /// instead of the day somebody remembers this file.
    #[test]
    fn both_bake_paths_produce_identical_pixels_for_every_generator() {
        // 32² is four mip levels - enough that a chain difference shows,
        // small enough that the whole registry bakes in well under a second.
        const SIZE: u32 = 32;

        let configs = TextureConfig::all_defaults();
        assert!(
            configs.len() > 5,
            "the generator registry returned only {} entries - this test has \
             stopped covering what it claims to",
            configs.len()
        );

        for cfg in configs {
            let label = cfg.label();
            let upstream = cfg
                .generate_sync(SIZE, SIZE)
                .expect("every default config has a generator")
                .expect("a default config bakes at 32²")
                .with_mips();

            let job = surface_bake_job(&cfg).expect("every default config maps to a bake job");
            let GenResult::Texture(worker) = GenJob::TextureBake {
                job: Box::new(job),
                width: SIZE,
                height: SIZE,
            }
            .run() else {
                panic!("{label}: a texture bake yielded a non-texture result");
            };

            assert_eq!(
                (worker.width, worker.height),
                (upstream.width, upstream.height),
                "{label}: dimensions differ between the two bake paths"
            );
            assert_eq!(
                worker.mip_level_count, upstream.mip_level_count,
                "{label}: mip chain length differs - one target would sample a \
                 different level of detail than the other"
            );
            // Byte-equal, not approximately: the two paths run the same
            // generator on the same config, so anything but equality is a
            // divergence, however small.
            assert_eq!(
                worker.albedo, upstream.albedo,
                "{label}: albedo pixels differ between the two bake paths"
            );
            assert_eq!(
                worker.normal, upstream.normal,
                "{label}: normal pixels differ between the two bake paths"
            );
            assert_eq!(
                worker.roughness, upstream.roughness,
                "{label}: ORM pixels differ between the two bake paths"
            );
            assert_eq!(
                worker.emissive, upstream.emissive,
                "{label}: emissive differs - including whether there IS one, \
                 which decides the auto-white factor"
            );
        }
    }
}
