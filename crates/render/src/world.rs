//! `--world`: the whole seeded room, built by the game's own pipeline.
//!
//! Every other subject this tool draws is spawned by hand through the spawn
//! path; a world is *compiled*. The login backdrop (`crate::attract`) proved
//! the real terrain + world-builder pipeline runs without a player, a
//! session or a network - it needs a [`LiveRoomRecord`] and its gates
//! opened - so this mode registers exactly those pipelines outside the app:
//! the heightmap + splat chain, the road re-mesh and the lot layer, the
//! placement compile with its scatter sampler and water volumes, and the
//! sun / sky / cloud deck the room's `Environment` re-tints. What appears
//! is what the game builds for that seed, streets and grown district
//! included, under the game's own camera components (fog, bloom, prepass,
//! shadows).
//!
//! Readiness is a *settled* world, not a first compile: the lot layer
//! writes buildings into the record after the roads land, which triggers a
//! second compile pass, and the road extrusion runs on a background task.
//! [`WorldReadiness::settled`] asks all five questions at once (the fifth
//! being whether any procedural texture bake is still airborne), and the
//! drive loop additionally waits for the answer to hold for a run of
//! frames, so a debounce that has not fired yet cannot pass as done.
//!
//! `--walker <seed,...>` adds rigged seeded bodies walking across that
//! world - from the gateway forecourt toward the spawn by default - driven
//! by the same `Drive` / `AvatarDriver` pair the game hangs a local player
//! on, so what the clip shows is the engine's own gait on the real ground.
//! The first seed is the lead the rig follows; the rest walk beside it.
//! `--walker-avatar FILE` (#1482) puts a rigged body read from a file at the
//! head of the group instead - the agent's own person, built and dressed as
//! the game builds and dresses it (`rigged.rs`), walking its world at true
//! scale beside its buildings - and any seeds walk beside that.

use bevy::camera::RenderTarget;
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::ecs::system::SystemParam;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarDriver, Drive, spawn_avatar};

use crate::camera::WorldCamera;
use crate::pds::RoomRecord;
use crate::pds::avatar::wardrobe::engine_body_for_seed;
use crate::pds::avatar::{AttachmentRecord, ResolvedAttachment};
use crate::seeded::avatar::recipe::AvatarRecipe;
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalSettings};
use crate::terrain::{FinishedHeightMap, HeightMapSource, RoadPanelStats, SplatApplied};
use crate::world_builder::WorldCompiled;
use crate::world_builder::compile::CompileJob;

use super::headless::{ClipTiming, Clock, PendingWear, TileCam};
use super::rig::Focus;
use super::rigged::FileBody;
use crate::player::visuals::rigged_root_transform;

/// The world subject: the record the pipeline compiles, and the DID it is
/// filed under (what the room's own portal faces skip fetching).
pub(super) struct WorldSpec {
    pub(super) record: RoomRecord,
    pub(super) did: String,
    /// `--beyond` (#2102): the world behind one of its openings.
    pub(super) beyond: Option<RoomRecord>,
}

impl WorldSpec {
    /// Whose world `--beyond` is: the one an opening here leads to whose far
    /// half stands in it.
    fn next(&self) -> Option<crate::next_region::NextRegion> {
        let beyond = self.beyond.clone()?;
        let there = crate::pds::halves_of(&beyond);
        let way = crate::pds::halves_of(&self.record)
            .into_iter()
            .find(|placed| {
                !placed.target_did.is_empty()
                    && placed.target_did != self.did
                    && crate::pds::half::half_named(&there, &placed.half.to).is_some()
            })
            .expect("--beyond: no opening of this world leads to one of that");
        Some(crate::next_region::NextRegion::beyond(
            &way.target_did,
            beyond,
        ))
    }
}

/// `--walker`: rigged bodies crossing the world together.
#[derive(Resource, Clone, Debug)]
pub(super) struct WalkerSpec {
    /// The recipes the bodies are rolled from - a seed alone takes the same
    /// derivation as a fresh account's default look. The first is the lead
    /// the rig follows, unless a file body leads; the rest walk beside it
    /// (see [`companion_offset`]).
    pub(super) recipes: Vec<AvatarRecipe>,
    /// `--walker-avatar` (#1482): the file whose rigged body leads the group,
    /// built before the app stood up and waiting in a [`FileBody`].
    pub(super) avatar: Option<String>,
    /// Walking pace in metres per second.
    pub(super) pace: f32,
    /// Where the walk starts, `x,z`; the record's default landing when
    /// absent (or the origin's near side if the record has none).
    pub(super) from: Option<[f32; 2]>,
    /// What the walk heads toward, `x,z`; the room origin when absent. The
    /// body does not stop there - the line through both points is the path.
    pub(super) to: Option<[f32; 2]>,
    /// Catalogue wearables the body is dressed in, by slug.
    pub(super) wear: Vec<String>,
    /// Seconds of walking before the first captured frame, so a clip opens
    /// mid-stride rather than on the first step.
    pub(super) lead: f32,
    /// `--walker-outfit`, one per body in `recipes` order: the garments'
    /// colours and optionally their lengths, over the outfit the body's seed
    /// rolls. A body past the end of this list wears what it rolled.
    pub(super) outfits: Vec<WalkerOutfit>,
    /// `--walker-spread`: metres between neighbouring bodies across the
    /// line of walk.
    pub(super) spread: f32,
    /// `--walker-face` (#1746): how far every body faces to the left of its
    /// line of walk, radians - a strafe or a back-up, as in first person.
    pub(super) face: f32,
    /// `--first-person` (#1745): the lead looks out of its own eyes - its
    /// rig's eye line - and is out of its own picture.
    pub(super) first_person: bool,
    /// `--walker-ramp` (#1759): every body sets off from standing as the
    /// game's controller starts a player, rather than at the pace at once -
    /// see [`ramped_walk`].
    pub(super) ramp: bool,
    /// `--walker-level` (#1833): every body walks on the level floor through
    /// its root, as every body did before a beast was handed the terrain -
    /// the "before" of a before-and-after.
    pub(super) level: bool,
}

/// One body of a `--walker` group, in walking order - see
/// [`WalkerSpec::bodies`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WalkerBody {
    /// `--walker-avatar`'s rigged body, dressed as its file says.
    File,
    /// A `--walker` recipe, by its place among them - what `--walker-outfit`
    /// counts by.
    Rolled { nth: usize },
}

impl WalkerSpec {
    /// The bodies that walk, the lead first: `--walker-avatar`'s when there
    /// is one - the body `--focus walker` follows is the agent's own - then
    /// every recipe in the order given.
    pub(super) fn bodies(&self) -> Vec<WalkerBody> {
        self.avatar
            .iter()
            .map(|_| WalkerBody::File)
            .chain((0..self.recipes.len()).map(|nth| WalkerBody::Rolled { nth }))
            .collect()
    }
}

/// One `--walker-outfit`: the top's and the trousers' sRGB colours, and
/// optionally the sleeve's and the trouser leg's lengths as shares of the
/// limb (engine 0.10, #1404).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WalkerOutfit {
    pub(super) top: [f32; 3],
    pub(super) trousers: [f32; 3],
    pub(super) lengths: Option<(f32, f32)>,
}

/// What `--walker` was given: seeds and recipes, several to a word with commas
/// between them. A recipe has commas of its own (`7:kind=beast/wolf,ornate=0.8`),
/// so only what begins with a number begins another.
pub(super) fn read_walkers(said: &[String]) -> Result<Vec<AvatarRecipe>, String> {
    let mut lines: Vec<String> = Vec::new();
    for word in said {
        for (nth, piece) in word.split(',').enumerate() {
            let begins = piece.trim_start().starts_with(|c: char| c.is_ascii_digit());
            match lines.last_mut() {
                Some(line) if nth > 0 && !begins => {
                    line.push(',');
                    line.push_str(piece);
                }
                _ => lines.push(piece.to_owned()),
            }
        }
    }
    lines.iter().map(|line| AvatarRecipe::read(line)).collect()
}

/// The body one `--walker` recipe rolls: for a seed alone its default record -
/// the same derivation a fresh account takes, outfit included since engine
/// 0.10 rolls one (#358), and an animal on a seed that rolls one (#1808,
/// #1882) - in the colours and lengths asked for. A craft does not walk: its
/// seed's person does.
pub(super) fn walker_record(
    recipe: &AvatarRecipe,
    outfit: Option<WalkerOutfit>,
) -> crate::pds::avatar::EngineAvatarRecord {
    let mut record = crate::pds::avatar::rolled::body(recipe)
        .unwrap_or_else(|| engine_body_for_seed(recipe.seed));
    if let Some(outfit) = outfit {
        record.outfit.top.colour = outfit.top;
        record.outfit.trousers.colour = outfit.trousers;
        // Both have to be seen: nothing over the top, and no dress in the
        // trousers' place.
        record.outfit.over.style = symbios_avatar::dress::NONE.into();
        if record.outfit.top.style == "dress" {
            record.outfit.top.style = symbios_avatar::dress::TOPS[0].into();
        }
        if let Some((sleeve, leg)) = outfit.lengths {
            record.outfit.top.length = sleeve;
            record.outfit.trousers.length = leg;
        }
        // Onto the wire's grid, as the editor's own sliders land.
        record.sanitize();
    }
    record
}

/// The body's chassis: where the walk started, which way it goes, and
/// when it starts. The rigged root hangs under this entity exactly as the
/// game hangs one under a physics chassis.
#[derive(Component)]
pub(super) struct Walker {
    from: Vec3,
    dir: Vec3,
    /// The way the body faces, horizontal: its line of walk unless
    /// `--walker-face` turns it off it.
    face: Vec3,
    /// Whether `--walker-face` turned it off its line: a body walking as a
    /// player looks out of its own eyes, whose stride the game reads off its
    /// travel against its facing (#1746). On its line it keeps the straight
    /// stride, as a body in the orbit does.
    looks_out: bool,
    pace: f32,
    /// Whether it sets off as a player does ([`WalkerSpec::ramp`]).
    ramp: bool,
    /// Clock seconds at which the body starts moving.
    start: f32,
    /// Clock seconds at which it stops again, if it does (`--cast`).
    stops: Option<f32>,
    /// The rigged root carrying the [`Drive`].
    root: Entity,
    /// The first `--walker` seed: the body the rig follows.
    lead: bool,
    /// The height a beast's capsule came to rest at last frame (#1833), which
    /// the next frame's cast down starts over: a walker on a pad stays on it
    /// wherever the terrain under it falls away.
    rested: Option<f32>,
    /// About how high its floor is, where it was said ([`Way::over`]): what it
    /// is set down from as long as it rested on nothing the frame before.
    over: Option<f32>,
}

impl Walker {
    /// The body's horizontal heading, world space.
    pub(super) fn dir(&self) -> Vec3 {
        self.dir
    }

    /// The body's root with its [`Drive`], its pace, and the clock's second it
    /// sets off at, for `--walk-path` (`super::game_camera`).
    pub(super) fn errand(&self) -> (Entity, f32, f32) {
        (self.root, self.pace, self.start)
    }

    /// Whether this is the body `--focus walker` follows.
    pub(super) fn is_lead(&self) -> bool {
        self.lead
    }
}

/// Procedural texture bakes still airborne (#1351).
///
/// A material is spawned wearing a flat fallback colour and gets its maps
/// patched in whenever its bake lands: the upstream `PendingTexture` task
/// entity, consumed by the upstream `patch_material_textures`. That is not a
/// frame count - the bake runs on the texture crate's own rayon pool and
/// lands when it lands - so a shutter that waits a fixed number of frames
/// catches the fallback whenever the bake outlasts them, and the picture
/// looks finished. Only the native task is counted: this tool is compiled
/// for native targets alone, and the wasm offload path
/// (`world_builder::surface_bake`) dispatches nothing here.
#[derive(SystemParam)]
pub(super) struct BakesInFlight<'w, 's> {
    native: Query<'w, 's, (), With<bevy_symbios_texture::async_gen::PendingTexture>>,
    /// Flame books on their way: a fire is not drawn before its book is.
    books: Option<Res<'w, crate::world_builder::particles::fire::FireBooks>>,
}

impl BakesInFlight<'_, '_> {
    /// Bakes dispatched and not yet patched into their materials.
    pub(super) fn count(&self) -> usize {
        self.native.iter().count() + self.books.as_ref().map_or(0, |books| books.baking())
    }
}

/// Whether the shutter may open (#1353): the scene has caught up with the
/// last gesture, and a script's setup steps have all played.
///
/// A gesture's consequences land between captures. A gizmo release commits
/// the record, and the placement is torn down and rebuilt over the next few
/// frames; a Catalogue drop spawns a building whose textures bake for
/// seconds. A frame shot in the middle of either shows the building gone, or
/// wearing its flat fallback colour, and looks finished. So a clip holds its
/// clock and its shutter while a compile pass runs or a bake is airborne, the
/// warm-up rule applied between every pair of frames.
#[derive(SystemParam)]
pub(super) struct ShutterGate<'w, 's> {
    bakes: BakesInFlight<'w, 's>,
    job: Option<Res<'w, CompileJob>>,
    /// What is seen through an opening (#2102) comes up over some frames.
    seeing: Option<Res<'w, crate::crossing::see_through::SeeThrough>>,
    script: Option<Res<'w, super::editor::script::ScriptProgress>>,
}

impl ShutterGate<'_, '_> {
    /// Procedural texture bakes still airborne.
    pub(super) fn bakes(&self) -> usize {
        self.bakes.count()
    }

    /// Whether a compile pass is running.
    pub(super) fn compiling(&self) -> bool {
        self.job.as_ref().is_some_and(|j| j.progress().is_some())
    }

    /// Whether the scene is still catching up.
    pub(super) fn busy(&self) -> bool {
        self.compiling()
            || self.bakes() > 0
            || self.seeing.as_ref().is_some_and(|seen| !seen.is_settled())
    }

    /// Whether a script still has setup steps to play before the first
    /// captured frame.
    pub(super) fn setup_pending(&self) -> bool {
        self.script.as_ref().is_some_and(|s| !s.setup_done)
    }
}

/// The five facts a settled world is made of.
///
/// Every resource is optional because the drive loop takes this param in
/// every mode, and only `--world` registers the road pipeline; a missing
/// resource reads as "not settled", which is the truthful answer.
#[derive(SystemParam)]
pub(super) struct WorldReadiness<'w, 's> {
    compiled: Option<Res<'w, WorldCompiled>>,
    job: Option<Res<'w, CompileJob>>,
    splat: Option<Res<'w, SplatApplied>>,
    roads: Option<Res<'w, RoadPanelStats>>,
    /// What a Berlin square's seeding reads (#1647): the record is seeded
    /// in the frame its heightmap lands, and drawn by the compile after.
    record: Option<Res<'w, LiveRoomRecord>>,
    room: Option<Res<'w, CurrentRoomDid>>,
    heightmap: Option<Res<'w, FinishedHeightMap>>,
    source: Option<Res<'w, HeightMapSource>>,
    /// The record's instance sets (#1643), drawn over the frames after the
    /// compile until every copy is.
    instances: Option<Res<'w, crate::world_builder::instances::InstanceBuilds>>,
    /// The far trees (#2090), whose pictures are drawn after the compile.
    far_trees: Option<Res<'w, crate::world_builder::far_tree::FarTrees>>,
    /// The ground's cover (#1674), drawn once the rest has held still.
    ground: Option<Res<'w, crate::ground_cover::GroundCover>>,
    cover: Option<Res<'w, crate::ground_cover::CoverDirty>>,
    daylight: Option<Res<'w, crate::ground_cover::daylight::DaylightJob>>,
    /// What is seen through an opening (#2102).
    seeing: Option<Res<'w, crate::crossing::see_through::SeeThrough>>,
    /// Those who live there (#2160): their ground is read once the world stands, and
    /// their bodies built after.
    living: Option<Res<'w, crate::life::Living>>,
    /// The rock on its cliffs (#2163), laid round the eye.
    crags: Option<Res<'w, crate::terrain::crags::Crags>>,
    /// What its clouds are made of (#2164).
    clouds: Option<Res<'w, crate::clouds::maps::CloudMaps>>,
    bakes: BakesInFlight<'w, 's>,
}

impl WorldReadiness<'_, '_> {
    /// At least one compile pass has landed, no pass is running, the
    /// ground shows its splat, no road re-mesh or lot re-derive is armed
    /// or in flight, a Berlin square is seeded into the record, every
    /// instance set's copies are drawn, the ground's cover is drawn over
    /// them, and every procedural texture the compile dispatched has been
    /// baked and patched into its material.
    pub(super) fn settled(&self) -> bool {
        self.compiled.is_some()
            && self.job.as_ref().is_some_and(|j| j.progress().is_none())
            && self.splat.is_some()
            && self.roads.as_ref().is_some_and(|r| !r.pending)
            && !self.unseeded()
            && self
                .instances
                .as_ref()
                .is_none_or(|instances| instances.is_idle())
            && self.far_trees.as_ref().is_none_or(|trees| trees.is_idle())
            && self.cover_drawn()
            && self.seeing.as_ref().is_none_or(|seen| seen.is_settled())
            && self
                .living
                .as_ref()
                .is_none_or(|living| living.is_settled())
            && self.crags.as_ref().is_none_or(|crags| !crags.pending())
            && self.clouds.as_ref().is_none_or(|clouds| !clouds.pending())
            && self.bakes.count() == 0
    }

    /// The ground's cover has been drawn and nothing has moved since.
    fn cover_drawn(&self) -> bool {
        self.ground.as_ref().is_some_and(|g| g.revision > 0)
            && self.cover.as_ref().is_some_and(|c| !c.pending())
            && self.daylight.as_ref().is_none_or(|d| !d.pending())
    }

    /// Whether the record is a Berlin square still to be seeded (#1647):
    /// one not seeded for its square, its heightmap still to land or about
    /// to seed it. A heightmap whose street level left a layer out never
    /// seeds it, so that waits on nothing.
    fn unseeded(&self) -> bool {
        let (Some(record), Some(room)) = (&self.record, &self.room) else {
            return false;
        };
        if crate::terrain::derived::seed::wanted_mark(&record.0, &room.0).is_none() {
            return false;
        }
        self.heightmap.as_ref().is_none_or(|heightmap| {
            !crate::terrain::heightmap_is_current(&record.0, self.source.as_deref())
                || heightmap
                    .ground()
                    .and_then(|ground| ground.street_level())
                    .is_some_and(|level| level.is_complete())
        })
    }

    /// One line for the progress log and the timeout panic.
    pub(super) fn status(&self) -> String {
        format!(
            "compiled={} compile_progress={:?} splat={} roads_pending={:?} streets={:?} buildings={:?} unseeded={} instances_spawning={} cover_drawn={} bakes_in_flight={}",
            self.compiled.is_some(),
            self.job.as_ref().and_then(|j| j.progress()),
            self.splat.is_some(),
            self.roads.as_ref().map(|r| r.pending),
            self.roads.as_ref().map(|r| r.streets),
            self.roads.as_ref().map(|r| r.buildings),
            self.unseeded(),
            self.instances
                .as_ref()
                .is_some_and(|instances| !instances.is_idle()),
            self.cover_drawn(),
            self.bakes.count(),
        )
    }
}

/// Register the game pipelines the world compile needs, on top of the
/// spawn-path resources every mode registers.
pub(super) fn register(app: &mut App, spec: &WorldSpec, walker: Option<WalkerSpec>) {
    crate::terrain::register_headless_terrain(app);
    crate::terrain::register_headless_roads(app);
    crate::world_builder::register_headless_compile(app);
    crate::register_headless_atmosphere(app);
    // `--first-person` (#1745) keeps the followed body out of its own picture
    // with a layer carried down its hierarchy, as the game does.
    crate::camera::register_render_layer_propagation(app);
    // What the ground offers whatever grows on it (#1674): the game's own.
    app.add_plugins(crate::ground_cover::GroundCoverPlugin);
    // The grass that grows on it (#1675), at the desktop's setting.
    app.add_plugins(crate::grass::GrassPlugin);
    // The game's zoom-following shadow reach, fed from the rig (#1475).
    crate::shadow_reach::register(app, super::headless::follow_rig_zoom);
    // An orthographic rig's scale, before the camera's matrices (#1603).
    app.add_systems(
        PostUpdate,
        super::headless::follow_rig_lens.before(bevy::camera::CameraUpdateSystems),
    );
    app.init_resource::<LocalSettings>()
        .init_resource::<crate::diagnostics::MetricsRegistry>()
        .insert_resource(LiveRoomRecord(spec.record.clone()))
        .insert_resource(CurrentRoomDid(spec.did.clone()));
    if let Some(next) = spec.next() {
        app.insert_resource(next);
    }
    if let Some(walker) = walker {
        app.insert_resource(walker);
    }
}

/// The game camera, aimed at an off-screen target: the components
/// `camera::spawn_orbit_camera` gives the player's view, minus the orbit
/// controller and the audio listener, neither of which has a reader here.
/// The egui context and the transform gizmo's camera marker come along only
/// when `editor` is set (`--editor`), so the interface and the gizmo draw
/// into the same target the drive loop reads back. Tile 0, so the drive
/// loop steers it like any other.
///
/// `fov` is `--fov` (#1546): a vertical field of view in degrees for a shot
/// on another lens than the game's, which is Bevy's default. `ortho` is
/// `--ortho` (#1603): the game's orthographic lens instead, its scale
/// following the rig ([`super::headless::follow_rig_lens`]).
pub(super) fn spawn_world_camera(
    commands: &mut Commands,
    target: Handle<Image>,
    editor: bool,
    fov: Option<f32>,
    ortho: bool,
    edge_smoothing: crate::camera::EdgeSmoothing,
) {
    // The game's far plane: the cloud deck and the sky cuboid stay inside
    // the frustum.
    let projection = if ortho {
        Projection::Orthographic(crate::camera::orthographic_lens(
            crate::basis::view::ORBIT_RADIUS,
        ))
    } else {
        let lens = crate::camera::perspective_lens();
        Projection::from(PerspectiveProjection {
            fov: fov.map_or(lens.fov, f32::to_radians),
            ..lens
        })
    };
    let mut camera = commands.spawn((
        Camera3d::default(),
        crate::camera::TONEMAPPING,
        crate::camera::direct_draws(),
        WorldCamera,
        RenderTarget::Image(target.into()),
        edge_smoothing.components(),
        projection,
        // Shore foam reads the opaque prepass depth (see `camera.rs`).
        DepthPrepass,
        crate::camera::default_distance_fog(),
        // Lit by the room's sky, as the game's camera is (#1680).
        crate::sky_light::SkyLit,
        Bloom::NATURAL,
        TileCam(0),
        Transform::from_xyz(0.0, 100.0, 150.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    if editor {
        camera.insert((
            bevy_egui::PrimaryEguiContext,
            transform_gizmo_bevy::GizmoCamera,
        ));
    }
}

/// Resolve a [`Focus`] to the world point the rig orbits.
///
/// Everything that names a place on the ground samples the heightmap;
/// without one (not yet landed, or a subject that has no terrain) the
/// ground is `y = 0`. A focus that names something absent - the walker
/// before it spawns, a record with no landing - falls back to the origin.
pub(super) fn resolve_focus(
    focus: Focus,
    record: Option<&RoomRecord>,
    heightmap: Option<&FinishedHeightMap>,
    walker: Option<Vec3>,
    subject: Option<Vec3>,
) -> Vec3 {
    let ground = |x: f32, z: f32| heightmap.map_or(0.0, |h| h.world_height_at(x, z));
    match focus {
        Focus::Origin => Vec3::new(0.0, ground(0.0, 0.0), 0.0),
        // Where a body sets down: walked to open dry ground on Berlin's
        // (#1589). The arrival camera frames from there too.
        Focus::Landing | Focus::Arrival => match record.and_then(|r| {
            heightmap
                .and_then(|h| crate::world_builder::compile::landing_on(r, h))
                .or(r.default_landing)
        }) {
            Some(landing) => {
                let [x, z] = landing.pos.0;
                Vec3::new(x, landing.y.map_or(ground(x, z), |y| y.0), z)
            }
            None => Vec3::new(0.0, ground(0.0, 0.0), 0.0),
        },
        Focus::Shore => record
            .zip(heightmap)
            .and_then(|(r, h)| super::shore::nearest(r, h))
            .map_or_else(|| Vec3::new(0.0, ground(0.0, 0.0), 0.0), |shore| shore.at),
        Focus::Settlement => match record.and_then(settlement_centre) {
            Some(c) => Vec3::new(c.x, ground(c.x, c.y), c.y),
            None => Vec3::new(0.0, ground(0.0, 0.0), 0.0),
        },
        // `walker` is the followed body: the lead walker, or the driven car.
        Focus::Walker | Focus::Driver => {
            walker.unwrap_or_else(|| Vec3::new(0.0, ground(0.0, 0.0), 0.0))
        }
        Focus::Subject => subject.unwrap_or_else(|| Vec3::new(0.0, ground(0.0, 0.0), 0.0)),
        Focus::Point { x, y, z } => Vec3::new(x, y.unwrap_or_else(|| ground(x, z)), z),
    }
}

/// The ground-plane centroid of the record's `Absolute` placements - the
/// built-up band a world shot should centre on. `None` for a record that
/// places nothing absolutely.
///
/// A seeded world's far places and its game are not of its town, nor is what
/// stands at such a place.
fn settlement_centre(record: &RoomRecord) -> Option<Vec2> {
    use crate::seeded::names::{FIND, GAME};
    /// As far as a place reaches from its board (m).
    const PLACE: f32 = 20.0;
    let stands: Vec<(&str, Vec2)> = record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            crate::pds::Placement::Absolute {
                generator_ref,
                transform,
                ..
            } => {
                let [x, _, z] = transform.translation.0;
                Some((generator_ref.as_str(), Vec2::new(x, z)))
            }
            _ => None,
        })
        .collect();
    let boards: Vec<Vec2> = stands
        .iter()
        .filter(|(name, _)| {
            name.strip_prefix(FIND)
                .is_some_and(|word| word.starts_with("note_"))
        })
        .map(|&(_, at)| at)
        .collect();
    let in_town = |&&(name, at): &&(&str, Vec2)| {
        !name.starts_with(FIND)
            && !name.starts_with(GAME)
            && boards.iter().all(|board| board.distance(at) > PLACE)
    };
    let mut of_it: Vec<Vec2> = stands.iter().filter(in_town).map(|s| s.1).collect();
    if of_it.is_empty() {
        of_it = stands.iter().map(|s| s.1).collect();
    }
    (!of_it.is_empty()).then(|| of_it.iter().sum::<Vec2>() / of_it.len() as f32)
}

/// Where the walk starts and which way it goes, on the ground plane.
/// The landing is where a body sets down on `heightmap` (#1589), where
/// there is one.
fn walker_path(
    spec: &WalkerSpec,
    record: &RoomRecord,
    heightmap: Option<&FinishedHeightMap>,
) -> (Vec2, Vec2) {
    let from = spec
        .from
        .map(Vec2::from_array)
        .or_else(|| {
            heightmap
                .and_then(|h| crate::world_builder::compile::landing_on(record, h))
                .or(record.default_landing)
                .map(|l| Vec2::from_array(l.pos.0))
        })
        .unwrap_or(Vec2::new(0.0, 14.0));
    let to = spec.to.map(Vec2::from_array).unwrap_or(Vec2::ZERO);
    let dir = (to - from).normalize_or(Vec2::NEG_Y);
    (from, dir)
}

/// Where companion `index` stands relative to the lead, as (across, along)
/// the line of walk in metres: the lead itself at the origin, then
/// alternate sides `spread` apart - first right, then left, then a second
/// rank further out - each half a metre further back than the one before,
/// so a group reads as people walking together rather than a queue or a
/// rank.
pub(super) fn companion_offset(index: usize, spread: f32) -> (f32, f32) {
    if index == 0 {
        return (0.0, 0.0);
    }
    let rank = index.div_ceil(2) as f32;
    let side = if index % 2 == 1 { 1.0 } else { -1.0 };
    (side * rank * spread, -0.5 * index as f32)
}

/// Every body's start and heading: the lead on the line [`walker_path`]
/// gives, its companions placed by [`companion_offset`] beside and behind
/// it. All share the heading, so the group stays together as it walks.
fn walker_starts(
    spec: &WalkerSpec,
    record: &RoomRecord,
    heightmap: Option<&FinishedHeightMap>,
) -> Vec<(Vec2, Vec2)> {
    let (from, dir) = walker_path(spec, record, heightmap);
    let right = Vec2::new(-dir.y, dir.x);
    (0..spec.bodies().len())
        .map(|i| {
            let (across, along) = companion_offset(i, spec.spread);
            (from + right * across + dir * along, dir)
        })
        .collect()
}

/// Spawn the walkers once the world has settled (the clip timing is the
/// signal - the drive loop inserts it on the way into warm-up), so their
/// first steps are taken on finished ground and the lead-in ends exactly
/// at the first captured frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_walker(
    mut commands: Commands,
    spec: Res<WalkerSpec>,
    timing: Res<ClipTiming>,
    record: Res<LiveRoomRecord>,
    heightmap: Res<FinishedHeightMap>,
    existing: Query<(), With<Walker>>,
    file_body: Option<Res<FileBody>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
) {
    if !existing.is_empty() {
        return;
    }
    for (i, ((from2, dir2), body)) in walker_starts(&spec, &record.0, Some(&heightmap))
        .into_iter()
        .zip(spec.bodies())
        .enumerate()
    {
        let dressed = match body {
            WalkerBody::File => {
                let Some(built) = file_body.as_ref().and_then(|f| f.take()) else {
                    error!("--walker-avatar: the file's body was not built; it does not walk");
                    continue;
                };
                Dressed {
                    name: format!("--walker-avatar {}", spec.avatar.as_deref().unwrap_or("?")),
                    idle_seed: built.idle_seed,
                    avatar: built.avatar,
                    worn: built.worn,
                }
            }
            WalkerBody::Rolled { nth } => rolled_walker(&spec, i, nth),
        };
        spawn_one_walker(
            &mut commands,
            &heightmap,
            dressed,
            &Way {
                from: from2,
                over: None,
                dir: dir2,
                face: spec.face,
                pace: spec.pace,
                ramp: spec.ramp,
                start: timing.capture_start - spec.lead,
                stops: None,
                lead: i == 0,
                eyes: spec.first_person && i == 0,
            },
            &mut meshes,
            &mut materials,
            &mut images,
            &mut bindposes,
        );
    }
}

/// A walker's body, built, and what it wears.
pub(super) struct Dressed {
    /// How the log names it.
    pub(super) name: String,
    /// What its idle and blinks are seeded with.
    pub(super) idle_seed: u64,
    pub(super) avatar: symbios_avatar::Avatar,
    pub(super) worn: Vec<ResolvedAttachment>,
}

/// How one body goes: what a [`Walker`] is made of beside the body itself.
pub(super) struct Way {
    pub(super) from: Vec2,
    /// About how high what it stands on is, where that is more than a step
    /// over the land: a bridge, an upper floor, a path over water.
    pub(super) over: Option<f32>,
    pub(super) dir: Vec2,
    /// How far it faces to the left of its line, radians (`--walker-face`).
    pub(super) face: f32,
    pub(super) pace: f32,
    pub(super) ramp: bool,
    /// The clock's seconds it sets off at, and stops at if it does.
    pub(super) start: f32,
    pub(super) stops: Option<f32>,
    /// Whether it is the body `--focus walker` follows.
    pub(super) lead: bool,
    /// Whether the picture is out of its own eyes (`--first-person`).
    pub(super) eyes: bool,
}

/// The body the `nth` `--walker` recipe rolls, in its `--walker-outfit`, dressed in every `--walker-wear` item; `index`
/// is its place in the whole group, which names its worn items.
fn rolled_walker(spec: &WalkerSpec, index: usize, nth: usize) -> Dressed {
    let recipe = &spec.recipes[nth];
    let worn: Vec<ResolvedAttachment> = spec
        .wear
        .iter()
        .enumerate()
        .map(|(i, slug)| {
            let entry = crate::catalogue::by_slug(slug)
                .unwrap_or_else(|| panic!("--walker-wear {slug:?}: no catalogue entry"));
            let socket = entry.wear_socket().unwrap_or_else(|| {
                panic!("--walker-wear {slug:?}: entry is not wearable (no wear_socket())")
            });
            let mut record = AttachmentRecord::with_fit(
                entry.build("did:render:walker"),
                socket,
                entry.wear_fit(),
            );
            record.sanitize();
            ResolvedAttachment {
                rkey: format!("walker-{index}-{i}"),
                record,
            }
        })
        .collect();
    // With the far tier, because a walker is the one subject this tool draws
    // at a distance: `--dist` past `HairLod::switch` is exactly the shot the
    // switch exists for, and a body built without one draws its near hair at
    // every distance and shows nothing (#1358).
    let body = walker_record(recipe, spec.outfits.get(nth).copied());
    let avatar = symbios_avatar::Avatar::build_with(
        &body,
        &symbios_avatar::AvatarConfig {
            far_hair: true,
            hat: crate::player::headgear::hat_worn(&body, &worn),
            ..symbios_avatar::AvatarConfig::default()
        },
    )
    .unwrap_or_else(|| panic!("--walker {}: the body did not build", recipe.line()));
    Dressed {
        name: recipe.line(),
        idle_seed: recipe.seed,
        avatar,
        worn,
    }
}

/// Where a walker looks out of in its chassis' frame, for `--first-person`
/// (#1745): the body's eyes at rest - a beast's seated ones (#1804) - through
/// the root as the game takes them (#1749). The chassis stands on the feet
/// here, so the root hangs at no offset.
fn walker_eyes(avatar: &symbios_avatar::Avatar) -> Vec3 {
    crate::camera::rest_eye_line(avatar).map_or(Vec3::Y * 1.6, |eyes| {
        rigged_root_transform(0.0).transform_point(eyes)
    })
}

/// One body on its `way`: its chassis.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_one_walker(
    commands: &mut Commands,
    heightmap: &FinishedHeightMap,
    body: Dressed,
    way: &Way,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
) -> Entity {
    let Vec2 { x, y: z } = way.from;
    let from = Vec3::new(x, heightmap.world_height_at(x, z), z);
    let dir = Vec3::new(way.dir.x, 0.0, way.dir.y);
    // `--walker-face` (#1746): turned off the line to the left.
    let face = Quat::from_rotation_y(way.face) * dir;
    let chassis = commands
        .spawn((
            Transform::from_translation(from).looking_to(face, Vec3::Y),
            Visibility::default(),
        ))
        .id();
    // The game's facing bridge (`player::visuals::rigged_root_transform`):
    // engine bodies face `+Z`, the chassis is aimed with `looking_to`, whose
    // `-Z` faces the travel, so the root turns half round between them. No
    // drop: this chassis rides the ground itself rather than a capsule's
    // centre, so the root's offset is zero.
    let mut root = commands.spawn((
        rigged_root_transform(0.0),
        Visibility::default(),
        AvatarDriver::seeded(body.idle_seed),
        Drive::default(),
        ChildOf(chassis),
    ));
    if !body.worn.is_empty() {
        root.insert(PendingWear(body.worn));
    }
    let root = root.id();
    let eyes = way.eyes.then(|| walker_eyes(&body.avatar));
    spawn_avatar(
        commands,
        root,
        body.avatar,
        0.0,
        meshes,
        materials,
        images,
        bindposes,
    );
    // The grass parts around a walker as around a player (#1675).
    // Whoever lives there minds them as well.
    commands
        .entity(chassis)
        .insert((crate::grass::PartsGrass, crate::life::Visits));
    if let Some(eyes) = eyes {
        commands.entity(chassis).insert((
            super::rig::FirstPersonEyes(crate::camera::EyeMount::OnFoot { eye: eyes }),
            bevy::app::Propagate(bevy::camera::visibility::RenderLayers::layer(
                crate::config::camera::FIRST_PERSON_BODY_LAYER,
            )),
        ));
    }
    commands.entity(chassis).insert(Walker {
        from,
        dir,
        face,
        looks_out: way.face != 0.0,
        pace: way.pace,
        ramp: way.ramp,
        start: way.start,
        stops: way.stops,
        root,
        lead: way.lead,
        rested: None,
        over: way.over,
    });
    info!(
        "walker {}: from ({:.1}, {:.1}) heading ({:.2}, {:.2}) at {:.2} m/s, facing {:.0} deg \
         left of it, walking from t={:.2}s",
        body.name,
        from.x,
        from.z,
        dir.x,
        dir.z,
        way.pace,
        way.face.to_degrees(),
        way.start
    );
    chassis
}

/// Move the walker along its line at the clock's pace and hand the driver
/// what the game's `fill_rigged_drive` would: a place, a velocity, the
/// chassis yaw carried through the root's half turn, and the travel against
/// it (#1746).
///
/// Runs before the avatar plugin's `Animate` set so the pose the frame
/// renders is the pose for this position. Only the horizontal velocity is
/// handed over: the signed vertical is the engine's airborne state machine,
/// and a slope is not a jump.
///
/// **A person walks the raw ground** - the heightmap under its centre, where
/// an upright capsule's round end rests on a slope - **and what is built over
/// it** (#2059): on a road, a deck or a platform its soles are at the top, as
/// the game's own chassis stands there. **A beast rests as its
/// chassis does** (#1833): its body's lying capsule, held level, cast down
/// onto the world's colliders from a metre over the higher of the terrain
/// under it and where it rested last frame, comes to rest on its uphill end on
/// a slope, or on whatever stands higher under it -
/// the root at the capsule's underside there, which on a slope is above the
/// terrain under its centre. Put there, the walker drew a beast lower on
/// steep ground than the game does, and its before-and-after flattered the
/// slope. The cast that sets it down is the same one that tells a peer's
/// fill what it rests on.
///
/// **And the ground under the feet, as the game hands it over** (#1833): a
/// beast resting on the terrain alone is given the terrain under it, with
/// what stands on it within its reach, and one resting on a static structure
/// the structure's ground (#1834), through the game's own
/// [`crate::player::Underfoot`] and this frame's chassis pose through the
/// root's own transform; a person, and a beast resting on anything that
/// moves, keeps the level floor. `--walker-level` keeps it for every beast
/// too, the floor every body stood on before, for a before-and-after; the
/// beast is set down on its capsule either way.
pub(super) fn step_walkers(
    clock: Res<Clock>,
    heightmap: Option<Res<FinishedHeightMap>>,
    spec: Option<Res<WalkerSpec>>,
    underfoot: crate::player::Underfoot,
    mut walkers: Query<(&mut Walker, &mut Transform)>,
    mut drives: Query<
        (
            &mut Drive,
            &Transform,
            Option<&bevy_symbios_avatar::AvatarBody>,
        ),
        Without<Walker>,
    >,
) {
    let Some(heightmap) = heightmap else {
        return;
    };
    let level = spec.as_ref().is_some_and(|spec| spec.level);
    for (mut walker, mut transform) in &mut walkers {
        let stopped = walker.stops.is_some_and(|stops| clock.elapsed > stops);
        let until = walker.stops.map_or(clock.elapsed, |s| s.min(clock.elapsed));
        let walked = (until - walker.start).max(0.0);
        let (distance, speed) = if walker.ramp {
            ramped_walk(walked, walker.pace)
        } else {
            (walker.pace * walked, walker.pace)
        };
        let flat = walker.from + walker.dir * distance;
        let face = walker.face;
        let placed = |y: f32| {
            Transform::from_translation(Vec3::new(flat.x, y, flat.z)).looking_to(face, Vec3::Y)
        };
        // In a tunnel the floor it walks on, not the hill over it (#2122).
        let ground = heightmap.floor_for(transform.translation, flat.x, flat.z);
        let Ok((mut drive, hung, body)) = drives.get_mut(walker.root) else {
            *transform = placed(ground);
            continue;
        };
        // Set down from over the higher of the terrain under its centre and
        // where it rested last frame, or the height it was given: `fell` is how far under that the capsule
        // came to rest, negative uphill.
        let rig = body.map(|body| &body.avatar.rig);
        let high = walker.rested.or(walker.over);
        let over = high.map_or(ground, |high| high.max(ground));
        let set_down = rig.and_then(|rig| {
            underfoot.set_down(
                rig,
                &GlobalTransform::from(placed(over)).mul_transform(*hung),
            )
        });
        let (y, rests) = set_down.map_or(
            (ground, crate::player::RestsOn::Elsewhere),
            |(fell, rests)| (over - fell, rests),
        );
        walker.rested = set_down.map(|_| y);
        *transform = placed(y);
        let at = transform.translation;
        drive.velocity = if clock.elapsed > walker.start && !stopped {
            walker.dir * speed
        } else {
            Vec3::ZERO
        };
        drive.at = at;
        drive.facing = walker.face.x.atan2(walker.face.z);
        drive.heading = if walker.looks_out {
            crate::player::heading_of(drive.velocity, drive.facing)
        } else {
            None
        };
        match rig.filter(|_| !level) {
            Some(rig) => underfoot.fill_resting(
                &mut drive,
                rig,
                &GlobalTransform::from(*transform).mul_transform(*hung),
                Some(&heightmap),
                rests,
            ),
            None => drive.ground = None,
        }
    }
}

/// The game's fixed step, which its controller runs at: Bevy's default.
const CONTROLLER_HZ: f32 = 64.0;

/// How far a body set off from standing toward `pace` has gone after
/// `seconds`, and how fast it is going, as the game's controller starts a
/// player (#1759): fixed steps of
/// [`crate::player::humanoid::land_velocity_step`] at the default humanoid
/// record's rates, each step's velocity carried over the step as the physics
/// carries it. The speed is the last whole step's, the velocity the game's
/// fill reads; the distance is the chassis as it is drawn, eased from the
/// step before that one toward it, so the body moves at exactly the speed
/// the driver is handed.
///
/// The walker otherwise sets off at its pace at once, which the engine reads
/// as a body that was always walking: its eased pace starts at the speed it
/// first sees. A start the way a player makes one is the only way to film
/// what a start does to a planted foot.
fn ramped_walk(seconds: f32, pace: f32) -> (f32, f32) {
    let params = crate::pds::HumanoidParams::default();
    let rates = (params.acceleration.0, params.stop_damping.0);
    let dt = 1.0 / CONTROLLER_HZ;
    let desired = Vec3::Z * pace;
    let step =
        |velocity| crate::player::humanoid::land_velocity_step(velocity, desired, true, rates, dt);
    let whole = (seconds * CONTROLLER_HZ).floor() as usize;
    let (mut velocity, mut distance) = (Vec3::ZERO, 0.0f32);
    for _ in 0..whole {
        velocity = step(velocity);
        distance += velocity.z * dt;
    }
    let into = seconds - whole as f32 * dt;
    (distance - velocity.z * (dt - into), velocity.z)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A world with a game and far places is looked at where its town is.
    #[test]
    fn the_middle_of_a_town_does_not_move_with_its_far_places() {
        use crate::pds::{Fp3, Placement, TransformData};
        use symbios_overlands::state::EditableRecord;
        let placed = |name: &str, x: f32| Placement::Absolute {
            generator_ref: name.to_owned(),
            transform: TransformData {
                translation: Fp3([x, 0.0, 0.0]),
                ..Default::default()
            },
            snap_to_terrain: true,
            avoid_water: false,
            avoid_water_clearance: Default::default(),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        };
        let far = placed(&format!("{}note_0", crate::seeded::names::FIND), 400.0);
        let mut record = RoomRecord::default_for_did("did:plc:render");
        record.placements = vec![placed("landmark", 10.0), placed("house", 30.0)];
        record.placements.push(far.clone());
        record.placements.push(placed("bench", 405.0));
        assert_eq!(settlement_centre(&record), Some(Vec2::new(20.0, 0.0)));
        record.placements = vec![far];
        assert_eq!(settlement_centre(&record), Some(Vec2::new(400.0, 0.0)));
    }

    /// **`--first-person` looks out of a beast's seated eyes** (#1804), ahead
    /// of the axis through the root's half turn and at their own height over
    /// the feet the chassis stands on; a person still out of the engine's
    /// landmark.
    #[test]
    fn a_walkers_first_person_eyes_are_its_own() {
        let config = symbios_avatar::AvatarConfig {
            atlas: 64,
            ..symbios_avatar::AvatarConfig::default()
        };
        let beast = symbios_avatar::Avatar::build_with(
            &crate::pds::avatar::locomotion::default_beast(
                crate::pds::avatar::locomotion::Beast::Dog,
            ),
            &config,
        )
        .expect("the dog builds");
        let parts = beast.parts.eyes.as_ref().expect("a beast has eyes");
        let seated =
            beast.rig.joints[parts.head].position + (parts.left.pivot + parts.right.pivot) / 2.0;
        let eyes = walker_eyes(&beast);
        assert!((eyes - Vec3::new(-seated.x, seated.y, -seated.z)).length() < 1e-5);
        assert!(eyes.z < -0.3, "ahead of the chassis' origin: {eyes}");

        let person = symbios_avatar::Avatar::build_with(
            &walker_record(&AvatarRecipe::for_seed(3), None),
            &config,
        )
        .expect("the person builds");
        let landmark = person
            .rig
            .landmarks()
            .get(symbios_avatar::rig::Landmark::EyeLine)
            .expect("an eye line")
            .position;
        assert_eq!(
            walker_eyes(&person),
            rigged_root_transform(0.0).transform_point(landmark)
        );
    }

    /// **A ramped walker sets off as the controller starts a player**
    /// (#1759): standing at first, then the controller's own climb - 0.281 s
    /// to 95% of the default body's 1.85 m/s walk and 0.562 s to the 5.0 m/s
    /// run, as `player::humanoid`'s ramp measured them through the real
    /// controller - and then at its pace, its distance never ahead of a body
    /// that walked at the pace from the start, and always moving at the
    /// speed it hands the driver: a walker drawn a step ahead of that speed
    /// is told of less ground than it covers, and its planted feet slide the
    /// difference in the very clip it exists to film.
    #[test]
    fn a_ramped_walker_sets_off_as_the_controller_starts_a_player() {
        assert_eq!(ramped_walk(0.0, 1.85), (0.0, 0.0));
        for (pace, reached) in [(1.85f32, 0.281f32), (5.0, 0.562)] {
            let (_, before) = ramped_walk(reached - 0.03, pace);
            let (_, after) = ramped_walk(reached + 0.03, pace);
            assert!(
                before < 0.95 * pace && after >= 0.95 * pace,
                "{pace} m/s: {before:.3} m/s at {:.3} s and {after:.3} at {:.3} s, where the \
                 controller reaches 95% at {reached} s",
                reached - 0.03,
                reached + 0.03
            );
            let (mut last, mut seconds) = (0.0f32, 0.0f32);
            while seconds < 3.0 {
                seconds += 0.01;
                let (distance, _) = ramped_walk(seconds, pace);
                assert!(
                    distance >= last && distance <= pace * seconds,
                    "{pace} m/s at {seconds:.2} s: walked {distance:.4} m after {last:.4}"
                );
                last = distance;
            }
            let (_, speed) = ramped_walk(3.0, pace);
            assert!(
                (speed - pace).abs() < 1e-3,
                "{pace} m/s: still at {speed} m/s after 3 s"
            );
            // A quarter of a step on, inside the same step: the ground
            // covered over that time is the speed handed over.
            for step in 1..48 {
                let seconds = (step as f32 + 0.25) / CONTROLLER_HZ;
                let later = seconds + 0.25 / CONTROLLER_HZ;
                let ((from, speed), (to, _)) =
                    (ramped_walk(seconds, pace), ramped_walk(later, pace));
                let moving = (to - from) / (later - seconds);
                assert!(
                    (moving - speed).abs() < 1e-3,
                    "{pace} m/s at step {step}: the walker moves at {moving:.4} m/s and hands \
                     the driver {speed:.4}"
                );
            }
        }
    }

    fn seeds(those: &[u64]) -> Vec<AvatarRecipe> {
        those.iter().copied().map(AvatarRecipe::for_seed).collect()
    }

    /// Seeds and recipes stand side by side, and a recipe keeps its commas.
    #[test]
    fn walkers_are_said_as_seeds_and_as_recipes() {
        let read = |said: &[&str]| {
            let said: Vec<String> = said.iter().map(|&word| word.to_owned()).collect();
            read_walkers(&said)
        };
        assert_eq!(read(&["3,7", "12"]), Ok(seeds(&[3, 7, 12])));
        let wolf = "7:kind=beast/wolf,cartoon=0.9";
        let ant = "9:kind=bug/ant";
        let those = read(&[&format!("3,{wolf},{ant}"), wolf]).expect("four of them");
        let one = |line: &str| AvatarRecipe::read(line).expect("a recipe");
        assert_eq!(those, [one("3"), one(wolf), one(ant), one(wolf)]);
        let own = walker_record(&those[2], None);
        assert!(matches!(
            &own.archetype,
            symbios_avatar::Archetype::Animal(params) if params.kind().name == "ant"
        ));
        assert!(read(&["wolf"]).is_err());
    }

    fn spec() -> WalkerSpec {
        WalkerSpec {
            recipes: seeds(&[3]),
            avatar: None,
            pace: 1.4,
            from: None,
            to: None,
            wear: Vec::new(),
            lead: 1.5,
            outfits: Vec::new(),
            spread: 1.6,
            face: 0.0,
            first_person: false,
            ramp: false,
            level: false,
        }
    }

    /// Three seeds: the lead on the line, one companion to its right and a
    /// half metre back, one to its left and a metre back, all heading the
    /// same way (#1352). A fourth and fifth would take a second rank.
    #[test]
    fn companions_flank_the_lead_on_alternate_sides_and_hang_back() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let mut s = spec();
        s.recipes = seeds(&[3, 7, 12]);
        s.from = Some([0.0, 0.0]);
        s.to = Some([0.0, -10.0]);
        let starts = walker_starts(&s, &record, None);
        assert_eq!(starts.len(), 3);
        let dir = Vec2::new(0.0, -1.0);
        for (_, d) in &starts {
            assert!((*d - dir).length() < 1e-6, "{d}");
        }
        // Heading -Z: "right" is -X in this convention.
        let right = Vec2::new(-dir.y, dir.x);
        assert!((starts[0].0 - Vec2::ZERO).length() < 1e-6);
        let expect1 = right * 1.6 + dir * -0.5;
        let expect2 = right * -1.6 + dir * -1.0;
        assert!((starts[1].0 - expect1).length() < 1e-5, "{:?}", starts[1].0);
        assert!((starts[2].0 - expect2).length() < 1e-5, "{:?}", starts[2].0);
        assert_eq!(companion_offset(3, 1.6), (3.2, -1.5));
        assert_eq!(companion_offset(4, 1.6), (-3.2, -2.0));
    }

    /// #1482: `--walker-avatar`'s body leads - it is the one `--focus walker`
    /// follows - and the seeds walk beside it, each still counted among the
    /// seeds for its `--walker-outfit`; without seeds it walks alone.
    #[test]
    fn the_file_body_leads_the_walkers() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let mut s = spec();
        s.recipes = seeds(&[3, 7]);
        s.avatar = Some("avatar.json".to_owned());
        assert_eq!(
            s.bodies(),
            [
                WalkerBody::File,
                WalkerBody::Rolled { nth: 0 },
                WalkerBody::Rolled { nth: 1 },
            ]
        );
        s.from = Some([0.0, 0.0]);
        s.to = Some([0.0, -10.0]);
        let starts = walker_starts(&s, &record, None);
        assert_eq!(starts.len(), 3, "one start per body, the file's included");
        assert!(
            starts[0].0.length() < 1e-6,
            "the file's body is the lead, on the line"
        );
        s.recipes.clear();
        assert_eq!(s.bodies(), [WalkerBody::File]);
        s.avatar = None;
        s.recipes = seeds(&[5]);
        assert_eq!(s.bodies(), [WalkerBody::Rolled { nth: 0 }]);
    }

    /// Since engine 0.10 a seed rolls its own outfit (#358), so two seeds
    /// dress differently with no flag; `--walker-outfit` holds the colours
    /// and, when given, the lengths, and lands them on the wire's grid
    /// exactly as the editor's own controls would.
    #[test]
    fn the_walker_outfit_replaces_the_outfit_a_seed_rolls() {
        let plain = walker_record(&AvatarRecipe::for_seed(3), None);
        assert_eq!(
            plain.outfit,
            engine_body_for_seed(3).outfit,
            "no flag: the outfit the seed rolled"
        );
        assert_ne!(
            walker_record(&AvatarRecipe::for_seed(40), None).outfit,
            plain.outfit,
            "another seed: another outfit"
        );
        let coloured = walker_record(
            &AvatarRecipe::for_seed(3),
            Some(WalkerOutfit {
                top: [0.6, 0.45, 0.1],
                trousers: [0.1, 0.2, 0.25],
                lengths: None,
            }),
        );
        let o = &coloured.outfit;
        assert!((o.top.colour[0] - 0.6).abs() < 1e-3, "{:?}", o.top.colour);
        assert!(
            (o.trousers.colour[2] - 0.25).abs() < 1e-3,
            "{:?}",
            o.trousers.colour
        );
        assert_eq!(
            (o.over.style.as_str(), o.top.length),
            (symbios_avatar::dress::NONE, plain.outfit.top.length),
            "nothing hides the top, and lengths not asked for keep"
        );
        let cut = walker_record(
            &AvatarRecipe::for_seed(3),
            Some(WalkerOutfit {
                top: [0.6, 0.45, 0.1],
                trousers: [0.1, 0.2, 0.25],
                lengths: Some((0.3, 0.6)),
            }),
        );
        assert!((cut.outfit.top.length - 0.3).abs() < 1e-3);
        assert!((cut.outfit.trousers.length - 0.6).abs() < 1e-3);
        assert_eq!(
            cut.archetype, plain.archetype,
            "the outfit is all that changed"
        );
    }

    /// The shutter's bake gate (#1351) sees the task entity for as long as
    /// it exists - which is exactly as long as the upstream patch system
    /// has not consumed it.
    #[test]
    fn bakes_in_flight_counts_the_native_task_until_it_is_consumed() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let count = |world: &mut World| {
            world
                .run_system_once(|b: BakesInFlight| b.count())
                .expect("the param builds without the offload resource")
        };
        assert_eq!(count(&mut world), 0, "nothing spawned, nothing in flight");
        let pending = bevy_symbios_texture::TextureConfig::Bark(
            bevy_symbios_texture::bark::BarkConfig::default(),
        )
        .spawn(8, 8)
        .expect("a bark config bakes");
        let task = world.spawn(pending).id();
        assert_eq!(count(&mut world), 1, "an airborne bake holds the shutter");
        // What the upstream `patch_material_textures` does once the map lands.
        world.despawn(task);
        assert_eq!(count(&mut world), 0);
    }

    #[test]
    fn a_seeded_room_walk_runs_from_the_landing_toward_the_origin() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let landing = record
            .default_landing
            .as_ref()
            .expect("a seeded room has a landing");
        let (from, dir) = walker_path(&spec(), &record, None);
        assert_eq!(from, Vec2::from_array(landing.pos.0));
        // Heads at the origin: the direction is the landing's own bearing,
        // negated.
        let expect = (-from).normalize();
        assert!((dir - expect).length() < 1e-4, "{dir} vs {expect}");
    }

    #[test]
    fn explicit_endpoints_win_and_a_zero_length_path_still_has_a_heading() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let mut s = spec();
        s.from = Some([10.0, 10.0]);
        s.to = Some([10.0, 0.0]);
        let (from, dir) = walker_path(&s, &record, None);
        assert_eq!(from, Vec2::new(10.0, 10.0));
        assert!((dir - Vec2::new(0.0, -1.0)).length() < 1e-6);
        s.to = Some([10.0, 10.0]);
        let (_, dir) = walker_path(&s, &record, None);
        assert_eq!(dir, Vec2::NEG_Y);
    }

    #[test]
    fn the_settlement_focus_is_the_mean_of_the_absolute_placements() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let c = settlement_centre(&record).expect("a seeded room places structures");
        let at = resolve_focus(Focus::Settlement, Some(&record), None, None, None);
        assert_eq!((at.x, at.z), (c.x, c.y));
        // It is a mean of the structures, not the spawn: a seeded settlement
        // stands off the origin by construction.
        assert!(c.length() > 1.0, "{c}");
    }

    #[test]
    fn focus_keywords_resolve_against_the_record_and_fall_back_to_the_origin() {
        let record = crate::worlds::build_room(3, "did:render:3");
        let landing = record.default_landing.as_ref().unwrap();
        let at = resolve_focus(Focus::Landing, Some(&record), None, None, None);
        assert_eq!((at.x, at.z), (landing.pos.0[0], landing.pos.0[1]));
        assert_eq!(at.y, 0.0, "no heightmap: the ground is y = 0");
        assert_eq!(
            resolve_focus(Focus::Walker, Some(&record), None, None, None),
            Vec3::ZERO
        );
        assert_eq!(
            resolve_focus(
                Focus::Walker,
                None,
                None,
                Some(Vec3::new(1.0, 2.0, 3.0)),
                None
            ),
            Vec3::new(1.0, 2.0, 3.0)
        );
        assert_eq!(
            resolve_focus(
                Focus::Point {
                    x: 5.0,
                    y: Some(7.0),
                    z: -5.0
                },
                None,
                None,
                None,
                None
            ),
            Vec3::new(5.0, 7.0, -5.0)
        );
    }
}
