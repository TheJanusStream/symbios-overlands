//! The region behind an opening as a world of its own, inside the game.
//!
//! Everything that builds and draws a region knows one world: one record, one
//! ground, one sky, one wind. Teaching all of it to know two would touch every
//! part of the game. So the region one looks into gets a world of its own: a
//! small app assembled from the very lists the drawing tool draws a region
//! with (`register_headless_*`), without a window, a renderer, a body, a sound
//! or a rule. Whatever a region looks like in the game it looks like here, and
//! what is added to the lists tomorrow is here tomorrow.
//!
//! **It has no clock of its own.** [`FarWorld::tick`] runs it once, when the
//! game says so, for as long as the game grants its building
//! ([`BuildSlice`]). Not ticked, it costs its memory and nothing else.
//!
//! **What is heavy is shared.** Meshes, pictures and the store of baked
//! textures are the game's own, lent for the length of a tick: what is made
//! here goes to the graphics card once, and is there when somebody goes
//! through. Materials are its own, since the game lays its weather and its
//! wind on every one it holds; [`super::mirror`] takes them over.
//!
//! **It asks nobody for anything.** Pictures and sounds from other places are
//! the visit's to load, when the line is crossed: here every such wish is
//! turned away at the store ([`ask_nobody`]), and the constructs' own voices
//! are taken out of the record ([`silence`]).

use std::time::Duration;

use bevy::app::Main;
use bevy::camera::visibility::{VisibilityPlugin, VisibilitySystems};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use bevy::transform::TransformPlugin;
use bevy_symbios_texture::TextureCache;

use crate::crossing::Opening;
use crate::crossing::frame::Frame;
use crate::next_region::ToShow;
use crate::pds::{Generator, RoomRecord};
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalSettings};
use crate::terrain::{SplatApplied, WornLayers};
use crate::world_builder::compile::{BuildSlice, CompileJob};
use crate::world_builder::particles::fire::FireBooks;
use crate::world_builder::{PendingSurfaceBakes, WorldCompiled};

/// A step that takes this much longer than it was granted is one to know of.
const LONG: Duration = Duration::from_millis(12);

pub struct FarWorld {
    pub(super) world: World,
    eye: Entity,
    /// How much work its building has been, and how many ticks.
    work: Duration,
    ticks: u32,
    /// The longest of them.
    longest: Duration,
}

impl FarWorld {
    /// The world of the region `did`, nothing in it built yet.
    pub(crate) fn new(
        game: &mut World,
        did: &str,
        mut show: ToShow,
        settings: LocalSettings,
    ) -> Self {
        let began = Instant::now();
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>();
        // From the first mesh and picture on: one made in a store of its own
        // would have a number that is another's in the game's.
        lend::<Assets<Mesh>>(game, app.world_mut());
        lend::<Assets<Image>>(game, app.world_mut());
        if let Some(maps) = game.get_resource::<crate::clouds::maps::CloudMaps>() {
            app.insert_resource(maps.lent());
        }
        assemble(&mut app);
        // Nothing is seen through its own openings.
        app.world_mut().remove_resource::<super::SeeThrough>();
        silence(&mut show.record);
        // In the light one would arrive in.
        let guest = game.contains_resource::<crate::guest::GuestVisit>();
        app.insert_resource(crate::visit_light::VisitLight::on_arrival(
            &show.record.environment,
            guest,
        ));
        app.init_resource::<crate::diagnostics::MetricsRegistry>()
            .insert_resource(crate::diagnostics::SessionLog::apart())
            .insert_resource(settings)
            .insert_resource(BuildSlice(Duration::ZERO))
            .insert_resource(LiveRoomRecord(show.record))
            .insert_resource(CurrentRoomDid(did.to_owned()));
        ask_nobody(app.world_mut());
        if let Some(ground) = show.ground {
            ground.lay(app.world_mut());
        }
        if let Some(layers) = show.layers {
            app.insert_resource(layers);
        }
        // Who the sky, the grass, the lamps and the clouds are drawn for. It
        // makes no picture: what they lay on it is copied to the camera that
        // does.
        let eye = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                crate::camera::TONEMAPPING,
                Camera {
                    is_active: false,
                    ..default()
                },
                crate::camera::WorldCamera,
                Projection::from(crate::camera::perspective_lens()),
                crate::camera::default_distance_fog(),
                ColorGrading::default(),
                crate::sky_light::SkyLit,
                Transform::default(),
            ))
            .id();
        app.finish();
        app.cleanup();
        lend::<Assets<Mesh>>(game, app.world_mut());
        lend::<Assets<Image>>(game, app.world_mut());
        let took = began.elapsed();
        Self {
            world: std::mem::take(app.world_mut()),
            eye,
            work: took,
            ticks: 1,
            longest: took,
        }
    }

    /// Run it once, its building for no longer than `slice`, seen from `eye`.
    /// How long that took.
    pub(crate) fn tick(&mut self, game: &mut World, eye: Transform, slice: Duration) -> Duration {
        let began = Instant::now();
        let far = &mut self.world;
        far.insert_resource(BuildSlice(slice));
        copy::<Time>(game, far);
        copy::<Time<Real>>(game, far);
        copy::<Time<Virtual>>(game, far);
        copy::<crate::detail::Eased>(game, far);
        if game.contains_resource::<LocalSettings>() {
            copy::<LocalSettings>(game, far);
        }
        if let Some(mut at) = far.get_mut::<Transform>(self.eye) {
            at.set_if_neq(eye);
        }
        let lent = |game: &mut World, far: &mut World| {
            lend::<Assets<Mesh>>(game, far);
            lend::<Assets<Image>>(game, far);
            lend::<TextureCache>(game, far);
            lend::<FireBooks>(game, far);
        };
        lent(game, far);
        far.run_schedule(Main);
        lent(game, far);
        let took = began.elapsed();
        self.work += took;
        self.longest = self.longest.max(took);
        if took > slice + LONG {
            debug!(
                "A long step of what is seen through an opening: the {}th, {:.1} ms",
                self.ticks,
                took.as_secs_f64() * 1000.0,
            );
        }
        self.ticks += 1;
        took
    }

    /// What it was drawn for is read: the next tick's changes are new ones.
    pub(super) fn turn_the_page(&mut self) {
        self.world.clear_trackers();
    }

    /// Whether everything that is going to stand stands, in its own colours.
    pub(crate) fn is_built(&self) -> bool {
        let far = &self.world;
        far.contains_resource::<WorldCompiled>()
            && far.contains_resource::<SplatApplied>()
            && !far
                .get_resource::<CompileJob>()
                .is_some_and(CompileJob::is_running)
    }

    /// Whether nothing it wears is still being baked, and the rock is on its
    /// cliffs.
    pub(crate) fn is_dressed(&mut self) -> bool {
        let mut baking = self
            .world
            .query_filtered::<(), With<bevy_symbios_texture::async_gen::PendingTexture>>();
        baking.iter(&self.world).next().is_none()
            && self
                .world
                .get_resource::<PendingSurfaceBakes>()
                .is_none_or(PendingSurfaceBakes::is_idle)
            && self
                .world
                .get_resource::<crate::terrain::crags::Crags>()
                .is_none_or(crate::terrain::crags::Crags::stand)
    }

    /// How much work it has been so far, over how many ticks, and the longest.
    pub(crate) fn work(&self) -> (Duration, u32, Duration) {
        (self.work, self.ticks, self.longest)
    }

    /// What its ground wears, for the way in.
    pub(crate) fn worn(&self) -> Option<WornLayers> {
        WornLayers::of(&self.world)
    }

    /// The opening `name` where it stands there, once it does.
    pub(crate) fn opening(&mut self, name: &str) -> Option<Frame> {
        let mut openings = self.world.query::<(&Opening, &GlobalTransform)>();
        openings
            .iter(&self.world)
            .filter(|(opening, _)| opening.arrives && opening.half.name == name)
            .min_by(|(a, _), (b, _)| a.key.cmp(&b.key))
            .and_then(|(opening, at)| Frame::of(at, opening.size))
    }

    /// The way to its sun, or to its moon by night.
    pub(super) fn sun(&mut self) -> Option<Vec3> {
        let mut suns = self
            .world
            .query_filtered::<&GlobalTransform, With<DirectionalLight>>();
        suns.iter(&self.world).next().map(|sun| *sun.back())
    }

    /// Whether `point` is in the air there, and not in the ground: a tunnel's
    /// inside is air too.
    pub(super) fn is_over_ground(&self, point: Vec3) -> bool {
        self.world
            .get_resource::<crate::terrain::FinishedHeightMap>()
            .is_none_or(|ground| ground.floor_at(point) < point.y)
    }

    /// What of the air lies on the eye there.
    pub(super) fn eye(&self) -> Entity {
        self.eye
    }
}

/// Everything that builds a region and gives it its looks, as the drawing tool
/// has it, and nothing that shows it.
fn assemble(app: &mut App) {
    app.add_plugins((AssetPlugin::default(), TransformPlugin, VisibilityPlugin))
        // It draws nothing, so nobody asks what of it is seen: the game does,
        // of what is taken over.
        .configure_sets(
            PostUpdate,
            (
                VisibilitySystems::CalculateBounds,
                VisibilitySystems::CheckVisibility,
                VisibilitySystems::MarkNewlyHiddenEntitiesInvisible,
            )
                .run_if(|| false),
        )
        .init_asset::<Shader>()
        .init_asset::<StandardMaterial>()
        .init_asset::<bevy::audio::AudioSource>()
        .init_resource::<ClearColor>()
        .init_resource::<GlobalAmbientLight>()
        .init_resource::<Time>()
        .init_resource::<Time<Real>>()
        .init_resource::<Time<Virtual>>()
        // Stand-ins, for the length of a tick changed for the game's own
        // ([`lend`]). No plugin keeps them: the game's keeps its own.
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .add_message::<AssetEvent<Mesh>>()
        .add_message::<AssetEvent<Image>>();
    crate::world_builder::register_headless_spawn(app);
    // The hour the game's spinners go by, so that nothing jumps on the
    // way in.
    app.insert_resource(crate::world_builder::spin::SpinClock::utc());
    crate::terrain::register_headless_terrain(app);
    crate::terrain::register_headless_roads(app);
    crate::world_builder::register_headless_compile(app);
    crate::register_headless_atmosphere(app);
    app.add_plugins((
        crate::ground_cover::GroundCoverPlugin,
        crate::grass::GrassPlugin,
    ));
}

/// Take `T` over from the game, if it has changed there.
fn copy<T: Resource<Mutability = bevy::ecs::component::Mutable> + Clone>(
    game: &World,
    far: &mut World,
) {
    let Some(theirs) = game.get_resource_ref::<T>() else {
        far.remove_resource::<T>();
        return;
    };
    if !far.contains_resource::<T>()
        || theirs
            .last_changed()
            .is_newer_than(game.last_change_tick(), game.read_change_tick())
    {
        far.insert_resource(T::clone(&theirs));
    }
}

/// Change the game's `T` for this world's. Nobody is told that it changed: what
/// is done to it here it says itself, when it is back.
fn lend<T: Resource<Mutability = bevy::ecs::component::Mutable>>(
    game: &mut World,
    far: &mut World,
) {
    if let (Some(mut theirs), Some(mut ours)) =
        (game.get_resource_mut::<T>(), far.get_resource_mut::<T>())
    {
        std::mem::swap(
            theirs.bypass_change_detection(),
            ours.bypass_change_detection(),
        );
    }
}

/// Turn away every wish for a picture or a sound from somewhere else.
fn ask_nobody(far: &mut World) {
    if let Some(mut pictures) =
        far.get_resource_mut::<crate::world_builder::image_cache::BlobImageCache>()
    {
        pictures.ask_nobody();
    }
    if let Some(mut sounds) =
        far.get_resource_mut::<crate::world_builder::audio_resolver::BlobAudioCache>()
    {
        sounds.ask_nobody();
    }
}

/// `record` without its sounds: a region heard before it is entered is no view
/// of it, and a voice nobody hears is not baked.
fn silence(record: &mut RoomRecord) {
    fn hush(node: &mut Generator) {
        node.audio = Default::default();
        node.sound = None;
        node.children.iter_mut().for_each(hush);
    }
    record.generators.values_mut().for_each(hush);
    // A layer of the ground that shows a picture from elsewhere is baked as
    // what stands in for it till that is there, and here it never is.
    for generator in record.generators.values_mut() {
        if let crate::pds::GeneratorKind::Terrain(terrain) = &mut generator.kind {
            for layer in &mut terrain.material.layers {
                if layer.is_fetched() {
                    *layer = crate::pds::SovereignTextureConfig::None;
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::mirror::{LAYER, Mirror};
    use super::super::{BUILD_SLICE, Elsewhere, TAKE_OVER_SLICE};
    use super::*;
    use bevy::camera::visibility::RenderLayers;

    /// A region of nobody in particular, generated from its owner's name.
    const DID: &str = "did:plc:seenthroughaaaaaaaaaaaaa";

    /// The game, as far as a far world leans on it.
    pub(in super::super) fn game() -> App {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        bevy::tasks::IoTaskPool::get_or_init(Default::default);
        bevy::tasks::ComputeTaskPool::get_or_init(Default::default);
        let mut app = App::new();
        assemble(&mut app);
        app.init_resource::<crate::diagnostics::MetricsRegistry>()
            .init_resource::<LocalSettings>();
        app.finish();
        app.cleanup();
        app.update();
        app
    }

    pub(in super::super) fn built(game: &mut App, record: RoomRecord) -> (FarWorld, Mirror) {
        let show = ToShow {
            record,
            ground: None,
            layers: None,
        };
        let mut far = FarWorld::new(game.world_mut(), DID, show, LocalSettings::default());
        let mut mirror = Mirror::new(&mut far, "", true);
        for _ in 0..20_000 {
            far.tick(game.world_mut(), Transform::default(), BUILD_SLICE);
            mirror.follow(&mut far, game.world_mut(), TAKE_OVER_SLICE);
            far.turn_the_page();
            if far.is_built() && mirror.is_level() {
                return (far, mirror);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("it never stood");
    }

    /// Everything that is drawn over there stands here once, on the layer only
    /// the camera at the opening sees, and all of it goes again.
    #[test]
    fn a_region_is_built_beside_the_game_and_taken_over_whole() {
        let mut game = game();
        let marked: Vec<Handle<Image>> = (0..64)
            .map(|_| {
                let mut pictures = game.world_mut().resource_mut::<Assets<Image>>();
                pictures.add(Image::new_target_texture(
                    3,
                    5,
                    bevy::render::render_resource::TextureFormat::Rgba8Unorm,
                    None,
                ))
            })
            .collect();
        let record = crate::worlds::build_room_for_did(DID);
        let (mut far, mut mirror) = built(&mut game, record);
        let theirs = far.world.query::<&Mesh3d>().iter(&far.world).count();
        assert!(theirs > 20, "{theirs} thing(s) is no region");
        assert_eq!(mirror.count(), theirs);
        let world = game.world_mut();
        let mut here = world.query_filtered::<(&Mesh3d, &RenderLayers), With<Elsewhere>>();
        let meshes = world.resource::<Assets<Mesh>>();
        let mut seen = 0;
        for (mesh, layers) in here.iter(world) {
            assert_eq!(*layers, RenderLayers::layer(LAYER));
            assert!(meshes.contains(&mesh.0), "a mesh the game does not have");
            seen += 1;
        }
        let pictures = world.resource::<Assets<Image>>();
        for marked in &marked {
            let size = pictures.get(marked).map(Image::size);
            assert_eq!(size, Some(UVec2::new(3, 5)), "one was written over");
        }
        assert_eq!(seen, theirs);
        // The weather its walls and roofs are drawn in: without it they are not.
        let weather = world.get_resource::<crate::weathered::ElsewhereWeather>();
        assert!(weather.is_some_and(|there| there.0.is_some()));
        while !mirror.clear(world, Duration::from_millis(2)) {}
        let left = world.query::<&Elsewhere>().iter(world).count();
        assert_eq!(left, 0, "something was left behind");
    }

    /// It asks nobody for anything and makes no sound.
    #[test]
    fn a_region_that_is_only_seen_is_silent() {
        let mut record = crate::worlds::build_room_for_did(DID);
        silence(&mut record);
        let said = serde_json::to_string(&record.generators).expect("it is a record");
        let as_sent = serde_json::to_string(&crate::worlds::build_room_for_did(DID).generators)
            .expect("it is a record");
        assert!(said.len() <= as_sent.len());
        fn hushed(node: &Generator) -> bool {
            node.sound.is_none()
                && node.audio == Default::default()
                && node.children.iter().all(hushed)
        }
        assert!(record.generators.values().all(hushed));
    }
}
