//! The ground of the region behind a door, built while the person still
//! walks up to it (#2100).
//!
//! The same job, the same mesh and the same collider as the ground of the
//! region one is in ([`super::heightmap`], [`super::geo`]), begun for a
//! record that is not standing yet and held outside the world: nothing of
//! it is drawn, solid or read by anybody until
//! [`super::heightmap::start_terrain_generation`] takes it for that very
//! terrain. [`crate::next_region`] owns the one there may be.

use bevy::prelude::*;
use bevy::tasks::Task;

use crate::geodata::GeoFetcher;
use crate::offload::{GenJob, GenResult};
use crate::pace::{Hurry, Pace};
use crate::pds::{RoomRecord, SovereignTextureConfig};

use super::TerrainTask;
use super::geo::{self, GeoLanding, GeoTerrainFallback, GeoTerrainJob};
use super::reshape::Shaping;

/// The ground's four layers, baked one after the other once the ground
/// itself is there. The same bakes [`super::splat::start_texture_tasks`]
/// asks for, which takes them where they are the region's own. A layer that
/// shows a picture from the web is baked as what stands in for it, as there;
/// the picture is not asked for.
#[derive(Resource)]
pub(crate) struct LayersAhead {
    size: u32,
    layers: Vec<(SovereignTextureConfig, Option<Task<GenResult>>)>,
}

impl LayersAhead {
    pub(crate) fn of(record: &RoomRecord) -> Self {
        let material = crate::pds::find_terrain_config(record)
            .map(|c| c.material.clone())
            .unwrap_or_default();
        Self {
            size: super::splat::layer_size(&material),
            layers: material.layers.iter().cloned().map(|l| (l, None)).collect(),
        }
    }

    /// Begin the next one where none is being baked. `true` once all are done.
    pub(crate) fn go_on(&mut self, busy: bool) -> bool {
        let baking = self.layers.iter().filter_map(|(_, bake)| bake.as_ref());
        if baking.clone().any(|bake| !bake.is_finished()) {
            return false;
        }
        let Some((layer, bake)) = self.layers.iter_mut().find(|(_, bake)| bake.is_none()) else {
            return true;
        };
        if !busy {
            *bake = Some(super::splat::offload_layer(layer, self.size));
        }
        false
    }

    /// The bake of the layer `at`, if it is the one asked for.
    pub(crate) fn take(
        &mut self,
        at: usize,
        layer: &SovereignTextureConfig,
        size: u32,
    ) -> Option<Task<GenResult>> {
        let (own, bake) = self.layers.get_mut(at)?;
        if size != self.size || own != layer {
            return None;
        }
        bake.take()
    }
}

/// A ground on its way, for the terrain `source` names.
pub(crate) struct GroundAhead {
    source: Option<String>,
    shaping: Option<Shaping>,
    stage: Stage,
    /// Said when somebody begins to wait for it.
    hurry: Hurry,
}

enum Stage {
    /// Real Berlin, still being fetched or read.
    Geo(GeoTerrainJob),
    /// The heights are being made, or the mesh and the collider from them,
    /// or all of it is done.
    Building(TerrainTask, Option<GeoTerrainFallback>),
    /// Done and looked at (#2102): the region is seen through its opening, and
    /// this is still the ground the journey takes.
    Built(Box<super::heightmap::BuiltGround>),
}

/// A finished ground for a world that only shows it (#2102).
pub(crate) struct GroundToShow {
    ground: super::heightmap::BuiltGround,
    source: Option<String>,
}

impl GroundToShow {
    pub(crate) fn lay(self, world: &mut World) {
        self.ground.lay(self.source, world);
    }
}

impl GroundAhead {
    /// Begin the ground `record` builds. `None` where a Berlin square cannot
    /// be fetched by this app: the journey then says so as it always did.
    pub(crate) fn begin(
        record: &RoomRecord,
        fetcher: Option<&mut GeoFetcher>,
        now: f64,
    ) -> Option<Self> {
        let cfg = crate::pds::find_terrain_config(record)
            .cloned()
            .unwrap_or_default();
        let source = super::terrain_source_key(record);
        let shaping = Shaping::of(record);
        let square = record
            .geo_source
            .as_ref()
            .and_then(crate::pds::GeoSource::berlin_square);
        let hurry = Hurry::default();
        let stage = match square {
            Some(square) => Stage::Geo(geo::start(fetcher?, square, &cfg, now, source.clone())),
            None => {
                let job = crate::offload::offload(GenJob::Heightmap(
                    crate::pds::terrain::heightmap_params(&cfg),
                ));
                let task =
                    TerrainTask::ahead(job, now, source.clone(), None, shaping.clone(), &hurry);
                Stage::Building(task, None)
            }
        };
        Some(Self {
            source,
            shaping,
            stage,
            hurry,
        })
    }

    /// Whether this is the ground of the terrain `source` names.
    pub(crate) fn is_for(&self, source: Option<&String>) -> bool {
        self.source.as_ref() == source
    }

    /// Whether nothing is left to build.
    pub(crate) fn is_ready(&self) -> bool {
        match &self.stage {
            Stage::Geo(_) => false,
            Stage::Building(task, _) => task.is_finished(),
            Stage::Built(_) => true,
        }
    }

    /// The same ground once more, for the region to be seen by through its
    /// opening (#2102); `None` till it is finished. What the journey takes is
    /// still here, and is no longer to be sent to the graphics card.
    pub(crate) fn show(&mut self, meshes: &mut Assets<Mesh>) -> Option<GroundToShow> {
        if let Stage::Building(task, None) = &mut self.stage
            && task.is_finished()
        {
            let built = bevy::tasks::futures_lite::future::block_on(
                bevy::tasks::futures_lite::future::poll_once(&mut task.0),
            )?;
            self.stage = match built {
                Some(built) => Stage::Built(Box::new(built)),
                // Nothing came of it: the journey hears so from its task.
                None => Stage::Building(TerrainTask::built(None, self.source.clone()), None),
            };
        }
        let Stage::Built(ground) = &mut self.stage else {
            return None;
        };
        Some(GroundToShow {
            ground: ground.shared(meshes),
            source: self.source.clone(),
        })
    }

    /// Go on with it: a Berlin square's answers to their decode, and its
    /// heights to their mesh. `false` where Berlin could not be had - what is
    /// held is then worth nothing and is let go, and the journey asks again
    /// and falls back as it always did.
    pub(crate) fn advance(&mut self, fetcher: Option<&mut GeoFetcher>) -> bool {
        let Stage::Geo(job) = &mut self.stage else {
            return true;
        };
        if job.waits(fetcher.as_deref()) {
            return true;
        }
        match job.step(fetcher, Pace::gently(&self.hurry)) {
            None => true,
            Some(Err(_)) => false,
            Some(Ok(GeoLanding {
                heights,
                ground,
                said,
            })) => {
                let landed = bevy::tasks::AsyncComputeTaskPool::get()
                    .spawn(async move { GenResult::Heightmap(heights) });
                self.stage = Stage::Building(
                    TerrainTask::ahead(
                        landed,
                        0.0,
                        self.source.clone(),
                        ground,
                        self.shaping.clone(),
                        &self.hurry,
                    ),
                    said,
                );
                true
            }
        }
    }

    /// Hand it to the world at whatever point it has reached: from here on it
    /// is the region's own ground on its way, and lands as any other does.
    ///
    /// Its clock starts now. What the log and the loading figures measure is
    /// how long somebody waited for it, not how long it lay ready.
    pub(super) fn hand_over(
        self,
        commands: &mut Commands,
        session_log: &mut crate::diagnostics::SessionLog,
        now: f64,
    ) {
        self.hurry.now();
        match self.stage {
            Stage::Geo(job) => commands.insert_resource(job.clocked_from(now)),
            Stage::Building(mut task, said) => {
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobStarted {
                        job: "heightmap".into(),
                    },
                );
                if let Some(said) = said {
                    commands.insert_resource(said);
                }
                task.1 = now;
                commands.insert_resource(task);
            }
            Stage::Built(ground) => {
                session_log.info(
                    now,
                    crate::diagnostics::event::EventPayload::OffloadJobStarted {
                        job: "heightmap".into(),
                    },
                );
                let mut task = TerrainTask::built(Some(*ground), self.source);
                task.1 = now;
                commands.insert_resource(task);
            }
        }
    }

    /// Give up on it: what it still fetches is forgotten, what it builds is
    /// dropped with it.
    pub(crate) fn abandon(self, fetcher: Option<&mut GeoFetcher>) {
        if let Stage::Geo(job) = self.stage {
            job.abandon(fetcher);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::next_region::NextRegion;
    use crate::pds::GeneratorKind;
    use crate::state::LiveRoomRecord;
    use crate::terrain::{FinishedHeightMap, HeightMapSource, heightmap};

    /// The ground's layers are baked one at a time, wait for busy workers,
    /// and are given out once each, for the very layer and size asked for.
    #[test]
    fn the_grounds_layers_wait_for_the_ground_that_wears_them() {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let mut record = crate::seeded_defaults::build_room(3, "did:plc:layers");
        for generator in record.generators.values_mut() {
            if let crate::pds::GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain.material.texture_size = 32;
            }
        }
        let mut ahead = LayersAhead::of(&record);
        assert_eq!(ahead.size, 32);
        assert!(!ahead.go_on(true));
        assert!(ahead.layers.iter().all(|(_, bake)| bake.is_none()), "busy");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !ahead.go_on(false) {
            assert!(std::time::Instant::now() < deadline, "never baked");
            let baking = ahead
                .layers
                .iter()
                .filter(|(_, bake)| bake.as_ref().is_some_and(|bake| !bake.is_finished()));
            assert!(baking.count() <= 1, "one at a time");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let first = ahead.layers[0].0.clone();
        assert!(ahead.take(0, &first, 64).is_none(), "another size");
        let other = SovereignTextureConfig::None;
        assert!(ahead.take(0, &other, 32).is_none(), "another layer");
        assert!(ahead.take(0, &first, 32).is_some());
        assert!(ahead.take(0, &first, 32).is_none(), "given out twice");
    }

    const BOB: &str = "did:plc:bob";

    /// Bob's generated world on a small grid.
    fn small_world() -> RoomRecord {
        // Every test of a ground starts here, and each may run by itself.
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let mut record = crate::seeded_defaults::build_room_for_did(BOB);
        record.geo_source = None;
        for generator in record.generators.values_mut() {
            if let GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain.grid_size = 65;
            }
        }
        record
    }

    /// The ground `next` leads to, landed by the terrain's own systems.
    fn landed(record: &RoomRecord, next: Option<NextRegion>) -> App {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::diagnostics::SessionLog>()
            .init_resource::<crate::diagnostics::MetricsRegistry>()
            .insert_resource(LiveRoomRecord(record.clone()))
            .add_systems(
                Update,
                (
                    heightmap::start_terrain_generation.run_if(
                        not(resource_exists::<TerrainTask>)
                            .and_then(not(resource_exists::<FinishedHeightMap>)),
                    ),
                    heightmap::poll_terrain_task.run_if(resource_exists::<TerrainTask>),
                )
                    .chain(),
            );
        if let Some(next) = next {
            app.insert_resource(next);
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while !app.world().contains_resource::<FinishedHeightMap>() {
            assert!(std::time::Instant::now() < deadline, "no ground landed");
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        app
    }

    /// A ground begun ahead is the ground the journey would have built: the
    /// same heights, landed under the same terrain's name - and it is that
    /// one that lands, not a second one beside it.
    #[test]
    fn a_ground_built_ahead_is_the_regions_own() {
        let record = small_world();
        let ahead = NextRegion::holding(BOB, record.clone(), 0.0).with_ground();
        let ready = landed(&record, Some(ahead));
        let asked = landed(&record, None);
        assert_eq!(
            ready.world().resource::<FinishedHeightMap>().0.data(),
            asked.world().resource::<FinishedHeightMap>().0.data()
        );
        assert_eq!(
            ready.world().resource::<HeightMapSource>().0,
            crate::terrain::terrain_source_key(&record)
        );
        assert!(
            ready.world().resource::<NextRegion>().is_without_ground(),
            "it was built a second time"
        );
    }

    /// A ground of another terrain is not taken for this one.
    #[test]
    fn another_terrains_ground_stays_where_it_is() {
        let record = small_world();
        let mut other = record.clone();
        for generator in other.generators.values_mut() {
            if let GeneratorKind::Terrain(terrain) = &mut generator.kind {
                terrain.seed = terrain.seed.wrapping_add(1);
            }
        }
        let app = landed(
            &record,
            Some(NextRegion::holding(BOB, other, 0.0).with_ground()),
        );
        assert!(!app.world().resource::<NextRegion>().is_without_ground());
        assert_eq!(
            app.world().resource::<HeightMapSource>().0,
            crate::terrain::terrain_source_key(&record)
        );
    }
}
