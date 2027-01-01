//! Deterministic procedural terrain plugin.
//!
//! A room's seed is the FNV-1a 64-bit hash of its owner's DID, so every
//! client visiting the same overland derives the identical landscape locally -
//! there is no authoritative server to replicate from.  Heightmap
//! generation (a landform-chosen base pass - FBM, diamond-square or Voronoi
//! terracing - followed by hydraulic and thermal erosion) and
//! the four splat layer textures (e.g. grass / dirt / rock / snow - the
//! actual material per layer is biome-derived) are dispatched through
//! [`crate::offload`] (native: `AsyncComputeTaskPool`; wasm: a Web Worker)
//! and baked by the Bevy-free `gen_jobs` crate; `bevy_symbios_texture` then
//! assembles the returned pixels into CPU `Image`s.  Once every task has
//! finished, the layers are
//! concatenated into a 2D texture array and the `SplatExtension` material is
//! flipped from placeholder flat-colour mode to triplanar PBR splat blending.
//!
//! Water is spawned by the [`crate::world_builder`] module from the `Water`
//! generator in the active `RoomRecord` - this plugin produces the terrain
//! mesh and heightfield collider, plus the road layer draped over them.
//!
//! ## Sub-module map
//!
//! * [`heightmap`] - distils the terrain config into the offload job's
//!   params, dispatches / polls that job, builds the mesh +
//!   heightfield-collider behind it on the compute pool (#1904) and spawns
//!   them; the generator itself (FBM / DiamondSquare / Voronoi + erosion
//!   passes) lives in the Bevy-free `gen_jobs` crate.
//! * [`splat`] - the four-layer procedural texture tasks, the
//!   texture-array atlas build, the splat weight map, and the material
//!   flip from placeholder to triplanar splat blending (also publishes
//!   the CPU [`TerrainSurfaceQuery`](crate::interaction::TerrainSurfaceQuery)
//!   mirror for the contact classifier).
//! * [`referenced`] - the `SovereignTextureConfig::Referenced` splat-layer
//!   path: URL / ATProto-blob fetch, decode + resize, and the per-layer
//!   override of the procedural placeholder.
//! * [`roads`] - reactive road-network rebuild: re-meshes the
//!   [`crate::urban`] ribbon from the existing heightmap whenever the
//!   record's `RoadNetwork` config changes, as a terrain child.
//! * [`lots`] - populates themed catalogue buildings onto the road
//!   network's enclosed lots at load time.
//! * [`far`] - the land and the sea behind the world's edge, drawn only
//!   (#2091).
//! * [`crags`] - the rock on steep ground: ledges, blocks and the rubble at
//!   their feet, drawn only (#2163).
//! * [`lifecycle`] - logout cleanup and the in-place regenerate trigger
//!   that watches the live record's terrain config fingerprint.
//! * [`ahead`] - the ground of the region behind a door, built before one
//!   goes through it (#2100).
//! * [`tunnels`] - the ways through the inside of the land, and the one
//!   question of whoever reads the ground's height: is this place inside one,
//!   and where is its floor? (#2122)
//! * [`tangents`] - the ground mesh's tangents, mikktspace's bit for bit,
//!   read off the grid (#1904).
//!
//! The shared task / state resources live here in `mod.rs` (private to
//! the terrain tree; child modules reach them via `super::`) because
//! every sub-module touches some subset of them.

mod ahead;
pub mod crags;
pub(crate) use ahead::{GroundAhead, GroundToShow, LayersAhead};
pub(crate) use splat::WornLayers;
pub mod derived;
pub(crate) mod far;
pub mod geo;
mod heightmap;
pub(crate) use heightmap::TunnelPart;
mod lifecycle;
pub(crate) use lifecycle::RepaintGround;
mod lots;
mod paths;
pub(crate) use paths::drawn as track_drawn;
pub(crate) use paths::fields as path_fields;
pub(crate) use paths::ways as path_ways;
pub mod referenced;
mod reshape;
mod take_along;
pub use reshape::sea;
pub(crate) use reshape::{
    GeneratedLand, GroundArea, GroundMoved, LastReshaped, Sketch, generated_land,
};
pub use take_along::TakeAlong;
mod roads;
mod splat;
pub(crate) mod tangents;
pub mod tunnels;
pub use splat::{GroundGrass, GroundGrassSet, GroundWeather, GroundWeatherNow};
// The render tool's terrain report reads the ground's weights with it (#1461);
// the web build has no render tool.
#[cfg(not(target_arch = "wasm32"))]
pub use splat::record_splat_mapper;

use bevy::prelude::*;
use bevy_symbios_ground::HeightMap;
use bevy_symbios_texture::SymbiosTexturePlugin;

use crate::pace::Pace;
use crate::splat::SplatTerrainMaterial;
use crate::state::{AppState, LiveRoomRecord};

/// Marker inserted once the texture-layer spawn step has run, so the
/// Loading-phase scheduler doesn't kick the same four tasks twice while
/// waiting for the texture polls to drain.
///
/// `pub(crate)` since #1247: the asset "Retry now" click removes it, which
/// is the only way to re-dispatch a `Referenced` layer fetch that has
/// settled.
#[derive(Resource)]
pub(crate) struct TextureTasksStarted;

/// Marker on the root terrain entity - the static rigid body carrying the
/// heightfield collider, with the textured terrain mesh as its child.
#[derive(Component)]
pub struct TerrainMesh;

/// Marker inserted on the previous terrain entity during an in-place
/// regenerate. Kept alive (with its collider + textured mesh) until the new
/// terrain task completes - the heightmap and the mesh and collider built
/// from it (#1904) - and `spawn_terrain_mesh` swaps in the fresh one -
/// otherwise the player would fall through the world for the ~frame(s) the
/// generator takes, and every peer would see a jarring flash to empty sky.
#[derive(Component)]
pub struct OutgoingTerrain;

/// Marker component for the water-level volume entity (translucent cuboid).
#[derive(Component)]
pub struct WaterVolume;

/// The completed heightmap of the active room. Its insertion (and any later
/// change) is the readiness signal `world_builder` keys off - room
/// compilation and avatar spawning both gate on this resource. The terrain
/// task lands it in the frame its ground is spawned (#1904), so the heights
/// it holds are always the ground that stands.
///
/// For a region built from real Berlin it also carries what covers the
/// ground and where its water lies ([`geo::GeoGround`], #1586), decoded
/// beside the heights: the two land together and go together, so nothing
/// can read one terrain's water against another's ground.
#[derive(Resource)]
pub struct FinishedHeightMap(
    pub HeightMap,
    /// What the heights alone do not say; `None` for procedural ground with
    /// no tunnel in it.
    pub Option<Beside>,
);

/// What lands beside the heights of a ground, and goes with them.
#[derive(Clone, Default)]
pub struct Beside {
    /// Berlin's ground under these heights.
    pub geo: Option<geo::GeoGround>,
    /// The tunnels dug through them (#2122).
    pub tunnels: Option<std::sync::Arc<tunnels::Tunnels>>,
}

impl Beside {
    /// The two, or `None` where there is neither.
    fn of(
        geo: Option<geo::GeoGround>,
        tunnels: Option<std::sync::Arc<tunnels::Tunnels>>,
    ) -> Option<Self> {
        (geo.is_some() || tunnels.is_some()).then_some(Self { geo, tunnels })
    }
}

impl From<geo::GeoGround> for Beside {
    fn from(geo: geo::GeoGround) -> Self {
        Self {
            geo: Some(geo),
            tunnels: None,
        }
    }
}

/// Which terrain the [`FinishedHeightMap`] was generated from: the
/// [`terrain_source_key`] of the record the task started on, written with
/// the heightmap when the task lands. Between a record swap (a portal) or a
/// terrain edit and the new heightmap's arrival, the old heightmap is still
/// there - for one frame or for a whole regeneration - and the lot layer
/// reads this to decide nothing on ground that belongs to another terrain
/// (#1553, the critic's first finding). Absent where a heightmap is
/// inserted directly (the render tool, tests): the heightmap is then taken
/// as the record's own.
#[derive(Resource, Clone, Debug)]
pub struct HeightMapSource(pub(crate) Option<String>);

/// Whether the heightmap present is the one `record`'s terrain builds: its
/// [`HeightMapSource`] names the same terrain, or there is none to read (a
/// heightmap inserted directly, by the render tool or a test).
pub fn heightmap_is_current(
    record: &crate::pds::RoomRecord,
    source: Option<&HeightMapSource>,
) -> bool {
    source.is_none_or(|s| s.0 == terrain_source_key(record))
}

/// The key a record's heightmap is generated from, as JSON: its ground
/// ([`SovereignTerrainConfig::ground`](crate::pds::SovereignTerrainConfig::ground)),
/// which is its terrain config - the default one where it has none, as the
/// terrain task falls back to - without the splat material and the paths
/// painted on it, which shape none of it, and its geodata source's square.
/// Equal keys build the same heightmap: a recolour keeps the key, so neither
/// the heightmap (#1743) nor what was cut from it, a district's lots
/// (#1741), is taken for another ground's.
pub(crate) fn terrain_source_key(record: &crate::pds::RoomRecord) -> Option<String> {
    terrain_fingerprint(
        &crate::pds::find_terrain_config(record)
            .cloned()
            .unwrap_or_default()
            .ground(),
        record,
    )
}

/// What a terrain built from `cfg` for `record` draws, as one string: the
/// land of the terrain config - its ground with the splat material and the
/// paths painted on it, not its grass (#1700) - and the square of the
/// record's geodata source (#1584), so switching a region to real Berlin,
/// or moving its square, builds a new heightmap exactly as a terrain edit
/// does. The rest of the source is the mark of what was seeded into the
/// record (#1647), which moves no ground: a seeding must not rebuild the
/// city under it. Read of the ground alone ([`terrain_source_key`]) it is
/// the heightmap's key.
///
/// A terrain that holds something of a newer version cannot be written as
/// JSON; it is told apart by its `Debug` form (#2100), as the compile tells
/// such a unit. Without a key it stood on whatever ground was there.
pub(crate) fn terrain_fingerprint(
    cfg: &crate::pds::SovereignTerrainConfig,
    record: &crate::pds::RoomRecord,
) -> Option<String> {
    let square = record
        .geo_source
        .as_ref()
        .map(|source| (source.dataset.as_str(), source.square()));
    let land = (cfg.land(), square);
    let mut key = serde_json::to_string(&land).unwrap_or_else(|_| format!("{land:?}"));
    key.extend(reshape::key_of_sea(cfg, record));
    Some(key)
}

/// The key of the land `record`'s terrain generates, whatever was shaped
/// into it: what the streets and lots are cut from, so shaping regrows no
/// district.
pub(crate) fn generated_land_key(record: &crate::pds::RoomRecord) -> Option<String> {
    let cfg = crate::pds::find_terrain_config(record)
        .cloned()
        .unwrap_or_default();
    terrain_fingerprint(&cfg.unshaped().ground(), record)
}

/// What the live regenerate tells a terrain edit by (#1743): the key of the
/// ground its heightmap is built from ([`terrain_source_key`]), and the key
/// of the terrain as drawn ([`terrain_fingerprint`]) - that ground with the
/// splat material and the paths painted on it. An edit that changes the
/// first builds the heightmap again; one that changes the second alone - a
/// splat layer's texture or colours, a rule, the tile scale, a path - paints
/// the standing ground again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TerrainKeys {
    ground: String,
    drawn: String,
    /// The two of the land without its shapes: where the first is the same
    /// and the ground is not, the shapes alone are laid anew.
    generated: String,
    painted: String,
}

impl TerrainKeys {
    /// The keys of `record`'s terrain: its own config, or the default one
    /// where it has none, as the terrain task falls back to. `None` where
    /// either does not serialise.
    pub(crate) fn of(record: &crate::pds::RoomRecord) -> Option<Self> {
        let cfg = crate::pds::find_terrain_config(record)
            .cloned()
            .unwrap_or_default();
        let unshaped = cfg.unshaped();
        Some(Self {
            ground: terrain_fingerprint(&cfg.ground(), record)?,
            drawn: terrain_fingerprint(&cfg, record)?,
            generated: terrain_fingerprint(&unshaped.ground(), record)?,
            painted: terrain_fingerprint(&unshaped, record)?,
        })
    }
}

/// The terrain generation gave an answer that is not a heightmap (#1230
/// f21), and this is what it said.
///
/// The finding described the row as spinning forever. What it actually
/// does at HEAD is worse and quieter: `poll_terrain_task` removes
/// [`TerrainTask`] before it matches on the result, and
/// `start_terrain_generation` re-fires whenever there is no task and no
/// [`FinishedHeightMap`] - so the failing job restarted every frame, for
/// the whole session, behind a spinner labelled "working", logging one
/// `OffloadJobFailed` per pass. This marker turns that into a stated
/// failure with an explicit retry: the start condition now also requires
/// its absence, and the loading screen's Retry removes it.
#[derive(Resource)]
pub struct TerrainGenFailed {
    pub reason: String,
}

/// Live road-network stats for the editor's readout (#888): written by the
/// road re-mesh on every swap and by the lot layer on inject/strip, zeroed
/// on sweep / world teardown. `built` distinguishes "no network meshed"
/// from a genuinely empty one, so the panel can say "building…" vs "0".
#[derive(Resource, Default, Clone, Copy)]
pub struct RoadPanelStats {
    pub built: bool,
    pub streets: usize,
    pub junctions: usize,
    pub vertices: usize,
    pub buildings: usize,
    /// Street-furniture props planted by the #893 layer.
    pub props: usize,
    /// What the lot layer's clamps dropped on the last inject (#1211).
    pub clamps: LotClamps,
    /// A re-mesh or a re-derive is armed or running, so the counts above
    /// describe the PREVIOUS layout (#1245 f385). The readout used to
    /// report them as settled fact for the whole debounce-plus-build
    /// window, which is long enough for an owner to read the old number,
    /// believe it and tune against it.
    pub pending: bool,
    /// A Berlin region's ground stands in for Berlin's, and an edit since
    /// the district was decided waits for Berlin's own ground to regrow it
    /// (#1593): the counts above are the district as it was carried.
    pub waiting: bool,
    /// How many grown objects the last strip removed (#1245 f378) - what
    /// "re-growing the district" actually costs, in the panel and in the
    /// toast that says it happened.
    pub last_replaced: usize,
    /// The room's own seeded `(prosperity, escalation)`, written by the lot
    /// layer, so the editor arms a lot override at the world's own value
    /// (#1555) rather than at a neutral one that regrows the district in
    /// another character the moment the box is ticked. `None` until the lot
    /// layer has run in this room.
    pub scene: Option<(f32, f32)>,
}

/// The four silent drops in the lot injector, counted (#1211): density
/// thinning, the per-district building cap or the room's free placement
/// budget, the furniture cap or that same budget, and the generator
/// ceiling. Rendered beside the Lots controls so tuning density, extent
/// and spacing has a feedback loop instead of a number that moves for
/// reasons the owner cannot attribute. Zero everywhere for adopted (saved)
/// content, which was not injected this session.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LotClamps {
    /// Lots the street graph enclosed.
    pub lots_found: usize,
    /// Lots kept after density thinning.
    pub lots_kept: usize,
    /// Kept lots left empty by the building cap.
    pub buildings_dropped: usize,
    /// The building cap that bit was the room's placement budget, not
    /// the per-district constant.
    pub buildings_capped_by_budget: bool,
    /// Furniture spots left empty by the furniture cap.
    pub props_dropped: usize,
    pub props_capped_by_budget: bool,
    /// Lots and spots skipped because the world is at the generator cap.
    pub generator_cap_skips: usize,
    /// Lots too small for any building of their pools (#1558: a network at
    /// layout revision 1 grows none larger than its lot).
    pub lots_too_small: usize,
}

/// Whether `placement` was planted by the road layer (#1211): a lot
/// building or a street-furniture prop, by its generator-name prefix.
pub fn is_road_grown(placement: &crate::pds::Placement) -> bool {
    lots::is_road_grown(placement)
}

/// A street building's check holds every door and window above it (#1598).
#[cfg(not(target_arch = "wasm32"))]
/// A seeded hamlet's houses grow as Berlin's street buildings do (#1797).
#[cfg(not(target_arch = "wasm32"))]
pub use lots::grow_missing_districts;
pub(crate) use lots::{
    MAX_FURNITURE_PROPS, MAX_LOT_BUILDINGS, is_derived_generator_key, resolve_lot_theme,
};

impl FinishedHeightMap {
    /// What real Berlin says covers this ground (#1586): a geodata region's
    /// land use and water level. `None` for procedural ground, and for a
    /// Berlin region whose land use could not be had.
    pub fn ground(&self) -> Option<&geo::GeoGround> {
        self.1.as_ref()?.geo.as_ref()
    }

    /// The tunnels dug through it; `None` in a world without one.
    pub fn tunnels(&self) -> Option<&tunnels::Tunnels> {
        self.1.as_ref()?.tunnels.as_deref()
    }

    /// The same to keep, for whoever stands apart from the ground.
    pub(crate) fn tunnels_to_keep(&self) -> Option<std::sync::Arc<tunnels::Tunnels>> {
        self.1.as_ref()?.tunnels.clone()
    }

    /// The one question to ask before calling a place under the ground
    /// "fallen through" (#2122): the inside of the tunnel at `p`, where there
    /// is one.
    pub fn in_tunnel(&self, p: Vec3) -> Option<tunnels::Within> {
        self.tunnels()?.at(p, || self.world_height_at(p.x, p.z))
    }

    /// The ground under somebody at `p`: a tunnel's floor in a tunnel, and
    /// the land everywhere else.
    pub fn floor_at(&self, p: Vec3) -> f32 {
        self.in_tunnel(p)
            .map_or_else(|| self.world_height_at(p.x, p.z), |inside| inside.floor)
    }

    /// The ground somebody set down at `(x, z)` stands on, and its normal:
    /// a tunnel's level floor where `y`, the height they were given, is in
    /// one (#2122), and the land everywhere else.
    pub fn stands_at(&self, x: f32, y: Option<f32>, z: f32) -> (f32, Vec3) {
        y.and_then(|y| self.in_tunnel(Vec3::new(x, y, z)))
            .map_or_else(
                || (self.world_height_at(x, z), self.normal_at(x, z)),
                |inside| (inside.floor, Vec3::Y),
            )
    }

    /// The ground at `(x, z)` for a body at `body`, a step or an arm's length
    /// from there: in a tunnel that is its floor, and where the place asked
    /// for lies in the rock beside it, the floor the body itself is on. The
    /// land over a tunnel is no ground of anybody inside.
    pub fn floor_for(&self, body: Vec3, x: f32, z: f32) -> f32 {
        let Some(inside) = self.in_tunnel(body) else {
            return self.floor_at(Vec3::new(x, body.y, z));
        };
        if let Some(there) = self.in_tunnel(Vec3::new(x, body.y, z)) {
            return there.floor;
        }
        let land = self.world_height_at(x, z);
        if land > inside.ceiling.min(body.y + 1.0) {
            inside.floor
        } else {
            land
        }
    }

    /// Whether the land is open over a tunnel at `at`: nothing grows there
    /// and nothing is set down.
    pub fn opens_at(&self, at: Vec2) -> bool {
        self.tunnels().is_some_and(|tunnels| tunnels.opens_at(at))
    }

    /// The ground's height at **world** coordinates ([`ground_height`]):
    /// the heightmap's own frame starts at `(0, 0)` in its corner, while the
    /// world centres the terrain on the origin - this does the half-extent
    /// shift every sampler needs - and past the edge the edge's height holds
    /// out to infinity. Single-sourced so the placement executor, the
    /// placement gizmo, the editor's snap-toggle compensation, the camera
    /// and the recovery checks all agree on the sample (#700) - a
    /// disagreement shows up as objects jumping between preview and compile.
    pub fn world_height_at(&self, x: f32, z: f32) -> f32 {
        ground_height(&self.0, x, z)
    }

    /// The ground's upward normal at world `(x, z)`, held at the edge past
    /// it.
    pub fn normal_at(&self, x: f32, z: f32) -> Vec3 {
        let hm = &self.0;
        let half = (hm.width() - 1) as f32 * hm.scale() * 0.5;
        Vec3::from_array(hm.get_normal_at(
            (x + half).clamp(0.0, 2.0 * half),
            (z + half).clamp(0.0, 2.0 * half),
        ))
    }

    /// How far from the origin the world's ground runs, along either axis
    /// (m). Past it the world has ended: the recovery and the water's lift
    /// read it, and a body is set down within it.
    pub fn walkable_half_extent(&self) -> f32 {
        (self.0.width() - 1) as f32 * self.0.scale() * 0.5
    }
}

/// The ground's height at world `(x, z)`, `hm` centred on the origin: its
/// own height on it, and past its edge the edge's height, held out to
/// infinity.
pub(crate) fn ground_height(hm: &HeightMap, x: f32, z: f32) -> f32 {
    let extent = (hm.width() - 1) as f32 * hm.scale();
    let half = extent * 0.5;
    hm.get_height_at((x + half).clamp(0.0, extent), (z + half).clamp(0.0, extent))
}

/// The in-flight terrain generation: the heightmap job, dispatched through
/// [`crate::offload`] (native: `AsyncComputeTaskPool`; wasm: a Web Worker),
/// and behind it, on the compute pool, the mesh and the heightfield
/// collider built from its heights (#1904). `poll_terrain_task` lands the
/// whole ground at once - the [`FinishedHeightMap`] in the frame its terrain
/// is spawned - so for as long as this stands the old ground stands, drawn
/// and solid, and every guard that waits on a terrain in flight (a second
/// edit, the start system, the editor's "Rebuilding" line) waits on the
/// build too.
#[derive(Resource)]
pub struct TerrainTask(
    bevy::tasks::Task<Option<heightmap::BuiltGround>>,
    /// Session-relative seconds at dispatch, for the E-4 completion latency.
    pub f64,
    /// The [`terrain_source_key`] of the record the task started on: the
    /// [`HeightMapSource`] its heightmap is written with.
    pub Option<String>,
);

/// How a ground of `samples` a side is built while another stands in its
/// place: somebody shapes it and looks on (#1911). In one go up to the
/// default grid, which is a few frames of work on the web's one thread; a
/// larger one, up to a second there, with frames in between.
fn pace_of_an_edit(samples: usize) -> Pace {
    /// The default grid.
    const IN_ONE_GO: usize = 512;
    if samples <= IN_ONE_GO {
        Pace::at_once()
    } else {
        Pace::gently(&crate::pace::Hurry::default())
    }
}

impl TerrainTask {
    /// The terrain task for the heightmap `job` will answer with, and the
    /// `ground` a geodata region's heightmap lands beside (#1586): the job,
    /// then its ground built on the compute pool. On the web that pool is
    /// the main thread, so the build is the same work there, done between
    /// two frames rather than inside one system. With another ground still
    /// `standing` it is an edit, and built as [`pace_of_an_edit`] says; with
    /// none, somebody waits for it.
    pub(crate) fn new(
        job: bevy::tasks::Task<crate::offload::GenResult>,
        started: f64,
        source: Option<String>,
        ground: Option<geo::GeoGround>,
        shaping: Option<reshape::Shaping>,
        standing: bool,
    ) -> Self {
        let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
            let land = job.await;
            let pace = match &land {
                crate::offload::GenResult::Heightmap(land) if standing => {
                    pace_of_an_edit(land.width as usize)
                }
                _ => Pace::at_once(),
            };
            heightmap::build_ground(land, ground, shaping, pace).await
        });
        Self(task, started, source)
    }

    /// The same for a ground nobody waits for yet ([`ahead`]): on the web,
    /// where the build shares the thread the frames are drawn on, it rests
    /// between its steps so a frame goes by.
    fn ahead(
        job: bevy::tasks::Task<crate::offload::GenResult>,
        started: f64,
        source: Option<String>,
        ground: Option<geo::GeoGround>,
        shaping: Option<reshape::Shaping>,
        hurry: &crate::pace::Hurry,
    ) -> Self {
        let pace = Pace::gently(hurry);
        let task = bevy::tasks::AsyncComputeTaskPool::get()
            .spawn(async move { heightmap::build_ground(job.await, ground, shaping, pace).await });
        Self(task, started, source)
    }

    /// The task of a ground that is built already.
    fn built(ground: Option<heightmap::BuiltGround>, source: Option<String>) -> Self {
        let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { ground });
        Self(task, 0.0, source)
    }

    /// Whether its ground is built and only waits to be landed.
    fn is_finished(&self) -> bool {
        self.0.is_finished()
    }

    /// The task for the standing ground with other shapes on `land`, the
    /// generated one: no noise and no rain of the whole land again. It lands
    /// in the standing ground's place.
    pub(crate) fn reshape(
        land: HeightMap,
        shaping: Option<reshape::Shaping>,
        started: f64,
        source: Option<String>,
    ) -> Self {
        let task = bevy::tasks::AsyncComputeTaskPool::get().spawn(async move {
            let pace = pace_of_an_edit(land.width());
            heightmap::build_reshaped(land, shaping, pace).await
        });
        Self(task, started, source)
    }
}

/// Shared marker on an in-flight splat-texture-bake entity. The bake task and
/// its layer index live on the splat module's `SplatTexTask`; this lightweight
/// marker is the stable handle the terrain lifecycle systems use to sweep
/// pending bakes on logout / regen.
#[derive(Component)]
struct TextureLayerIndex;

/// Accumulated handles from completed splat-texture bake tasks.
#[derive(Resource, Default)]
struct TerrainSplatState {
    layer_albedo: [Option<Handle<Image>>; 4],
    layer_normal: [Option<Handle<Image>>; 4],
    applied: bool,
    /// The slots a `Referenced` layer's own image fills (#1976): reused at
    /// dispatch, or landed by its fetch. A `Referenced` layer is baked as a
    /// procedural placeholder too, and the bake lands when it lands - after
    /// a reused image always, after a fast fetch sometimes - so without this
    /// the placeholder overwrote the image it stands in for, and the ground
    /// was laid with the placeholder. `collect_texture_results` leaves a
    /// marked slot alone.
    referenced: [bool; 4],
    /// The heights moved under layers already laid: only the weights are
    /// owed, and the arrays the ground wears stay as they are.
    weights_owed: bool,
    /// The two arrays another world of this app laid already (#2102).
    given: Option<(Handle<Image>, Handle<Image>)>,
}

impl TerrainSplatState {
    fn all_ready(&self) -> bool {
        self.layer_albedo.iter().all(|h| h.is_some())
            && self.layer_normal.iter().all(|h| h.is_some())
    }

    /// Ask for the weights again, for heights that changed in place. Layers
    /// still baking read the new heights when they land.
    fn owe_weights(&mut self) {
        self.weights_owed = self.applied;
    }
}

/// Handle to the terrain's `SplatTerrainMaterial`; stored so `apply_splat_textures`
/// can update it once all texture tasks finish.
#[derive(Resource)]
struct SplatMaterialHandle(Handle<SplatTerrainMaterial>);

/// The keys of the terrain the live ground was built and painted from
/// ([`TerrainKeys`]). `maybe_regenerate_terrain` compares the active
/// `RoomRecord`'s terrain against these and, on a mismatch of the ground,
/// triggers a full heightmap/texture/mesh rebuild in place - or, where only
/// what is painted on the ground changed, bakes and lays the splat again
/// over the standing heightmap (#1743). Without this, a room owner
/// editing noise parameters would desync every guest: the live terrain would
/// stay frozen for everyone already in the room, while a new guest joining
/// afterwards would enter `Loading` and generate the *new* terrain - so
/// older peers and newcomers end up driving on fundamentally different
/// ground.
#[derive(Resource, Default)]
struct LastTerrainConfigJson(Option<TerrainKeys>);

/// Latest observed terrain target that has not yet been acted on.
///
/// `Res::is_changed()` ticks are per-system and consumed the moment this
/// system runs - so a change observed while a previous terrain task was
/// still in flight used to vanish: we'd return early, the tick would
/// clear, and subsequent frames would never re-fire because the record
/// didn't mutate again. Stashing the target here lets us survive any
/// number of in-flight frames and apply the edit as soon as the async
/// generator finishes.
///
/// The nesting is load-bearing: the outer `Option` is "is there a pending
/// change to apply", while the inner `Option<TerrainKeys>` is the *target* -
/// `Some(keys)` for a terrain config, or `None` when the owner has
/// deleted the terrain generator and the live heightfield must be torn
/// down. Collapsing these would lose the deletion signal and leave the
/// old mesh as orphaned geometry.
#[derive(Resource, Default)]
struct PendingTerrainConfigJson(Option<Option<TerrainKeys>>);

/// Synchronously reproduce a record's heightmap off the schedule - the same
/// params and deterministic [`crate::offload`] core the async terrain task runs,
/// just inline. For native tooling (the render harness's `--road-dump`) that
/// needs the *real* surface a room would render on without standing up the Bevy
/// terrain pipeline. Matches [`heightmap::start_terrain_generation`]'s config
/// resolution exactly so the heightmap is identical to the live one - for a
/// region built from real Berlin too, whose core is fetched and decoded as
/// the game does it (#1584), blocking.
/// (Native-only, like the render tool that calls it.)
///
/// # Panics
///
/// When a Berlin region's terrain cannot be fetched or read: a tool would
/// otherwise report on ground the game never draws.
#[cfg(not(target_arch = "wasm32"))]
pub fn rebuild_heightmap_for_record(record: &crate::pds::RoomRecord) -> HeightMap {
    rebuild_terrain_for_record(record).0
}

/// [`rebuild_heightmap_for_record`] with what a Berlin region's ground
/// carries beside its heights (#1586) - its land use and water level - as
/// the [`FinishedHeightMap`] the game lands. For tools that read the water
/// line or the ground's layers as well as its heights.
///
/// # Panics
///
/// When any part of a Berlin region's ground cannot be fetched or read.
#[cfg(not(target_arch = "wasm32"))]
pub fn rebuild_terrain_for_record(record: &crate::pds::RoomRecord) -> FinishedHeightMap {
    let land = rebuild_generated_land_for_record(record);
    let Some(shaping) = reshape::Shaping::of(record) else {
        return land;
    };
    let shaped = shaping.lay(&land.0);
    let dug = shaping.dig(&shaped).map(|dug| dug.plan);
    FinishedHeightMap(
        shaped,
        Beside::of(land.1.and_then(|beside| beside.geo), dug),
    )
}

/// [`rebuild_terrain_for_record`] before anybody shaped it: the land the
/// streets and the lots are read off.
#[cfg(not(target_arch = "wasm32"))]
pub fn rebuild_generated_land_for_record(record: &crate::pds::RoomRecord) -> FinishedHeightMap {
    let cfg = crate::pds::find_terrain_config(record)
        .cloned()
        .unwrap_or_default();
    if let Some(square) = record
        .geo_source
        .as_ref()
        .and_then(crate::pds::GeoSource::berlin_square)
    {
        let (heights, ground) =
            geo::fetch_core_blocking(square, &cfg).unwrap_or_else(|reason| panic!("{reason}"));
        return FinishedHeightMap(heights, Some(ground.into()));
    }
    let params = crate::pds::terrain::heightmap_params(&cfg);
    match crate::offload::GenJob::Heightmap(params).run() {
        crate::offload::GenResult::Heightmap(data) => {
            FinishedHeightMap(heightmap::heightmap_from_data(data), None)
        }
        _ => unreachable!("a heightmap offload job yields a heightmap result"),
    }
}

pub struct TerrainPlugin;

/// The `Update` instances of the terrain teardown (the loading screen's
/// abort, the backdrop's re-roll). A system that must run after a terrain
/// is retired orders after this set, not after the system: bevy refuses to
/// build a schedule that orders against a system it holds more than one
/// instance of.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TerrainTeardown;

/// Register the terrain pipeline for a headless embedder - the render tool's
/// `--terrain` mode (#994).
///
/// [`TerrainPlugin`]'s systems are gated on *resources*, not on `AppState`,
/// which is what makes this possible at all: insert a [`LiveRoomRecord`] and
/// the same six systems that build a room's ground in game build it here. The
/// omissions are deliberate and each is a thing a still frame cannot show -
/// roads, lot population, terrain regeneration, water-level moisture sync,
/// referenced-layer network fetches and the cleanup schedules.
///
/// **Keep this in step with [`TerrainPlugin`].** It is the same failure mode
/// `register_headless_spawn` carries: a system added there and not here makes
/// the render tool quietly disagree with the game, and the tool is the
/// instrument every terrain judgement is made with.
///
/// In the browser too since #2102: the region seen through an opening is
/// built by the same list.
pub fn register_headless_terrain(app: &mut App) {
    // A geodata region's terrain is fetched (#1584): the tool sees real
    // Berlin through the game's own fetcher and cache.
    if !app
        .world()
        .contains_resource::<crate::geodata::GeoFetcher>()
    {
        app.add_plugins(crate::geodata::GeodataPlugin);
    }
    far::register(app);
    crags::register(app);
    app.add_plugins(MaterialPlugin::<SplatTerrainMaterial>::default())
        .init_resource::<TerrainSplatState>()
        .init_resource::<referenced::ReferencedLayerStatus>()
        .add_systems(
            Update,
            (
                heightmap::start_terrain_generation.run_if(
                    resource_exists::<LiveRoomRecord>
                        .and_then(not(resource_exists::<TerrainTask>))
                        .and_then(not(resource_exists::<geo::GeoTerrainJob>))
                        .and_then(not(resource_exists::<FinishedHeightMap>))
                        .and_then(not(resource_exists::<TerrainGenFailed>)),
                ),
                geo::poll_geo_terrain.run_if(resource_exists::<geo::GeoTerrainJob>),
                splat::start_texture_tasks.run_if(
                    resource_exists::<LiveRoomRecord>
                        .and_then(not(resource_exists::<TextureTasksStarted>)),
                ),
                heightmap::poll_terrain_task.run_if(resource_exists::<TerrainTask>),
                reshape::swap_reshaped_ground.run_if(resource_exists::<reshape::ReshapedGround>),
                heightmap::spawn_terrain_mesh.run_if(
                    resource_exists::<FinishedHeightMap>
                        .and_then(not(resource_exists::<SplatMaterialHandle>)),
                ),
                splat::collect_texture_results,
                splat::apply_splat_textures,
                splat::sync_fields,
                mark_splat_applied,
            )
                .chain(),
        )
        .add_systems(
            Update,
            crate::water::bodies::keep_tunnels_dry.run_if(
                resource_exists::<FinishedHeightMap>
                    .and_then(resource_exists::<crate::water::WaterSurfaces>),
            ),
        )
        .init_resource::<splat::GroundWeatherNow>()
        .add_systems(
            Update,
            splat::weather_the_ground
                .after(crate::drawn_environment::DrawEnvironmentSet)
                .after(splat::apply_splat_textures),
        )
        // The grass on the ground (#1695).
        .init_resource::<splat::GroundGrass>()
        .add_systems(
            PostUpdate,
            splat::show_the_grass
                .in_set(splat::GroundGrassSet)
                .before(bevy::asset::AssetEventSystems),
        );
}

/// Register what follows an edit of the ground in the game and has nothing
/// to do in a picture of a world that stands still: the land made anew, its
/// shapes laid anew, and what stands there taken along. The drawing tool's
/// `--editor` adds it to [`register_headless_terrain`].
///
/// **Keep in step with [`TerrainPlugin`]**, as above. Native-only (#1321).
#[cfg(not(target_arch = "wasm32"))]
pub fn register_headless_edits(app: &mut App) {
    app.init_resource::<LastTerrainConfigJson>()
        .init_resource::<PendingTerrainConfigJson>()
        .init_resource::<TakeAlong>()
        .init_resource::<crate::state::RoomWriteSignals>()
        .add_systems(
            Update,
            (
                lifecycle::maybe_regenerate_terrain
                    .run_if(resource_exists::<LiveRoomRecord>)
                    .before(geo::poll_geo_terrain)
                    .before(heightmap::poll_terrain_task),
                take_along::carry_what_stands
                    .run_if(resource_exists::<LiveRoomRecord>)
                    .after(heightmap::poll_terrain_task),
            ),
        );
}

/// Register the street half of [`TerrainPlugin`] that
/// [`register_headless_terrain`] leaves out: the road re-mesh, its appearance
/// re-tint, the lot layer that grows buildings along the streets by
/// writing them into the live record, and the Berlin seeder that writes a
/// square's buildings, trees and furniture into it (#1647). The headless
/// render tool's `--world` mode adds this on top of the terrain chain so a
/// seeded settlement is sheeted with its streets and its grown district,
/// and a Berlin square with its buildings, as the game shows them.
///
/// The systems are ordered after the heightmap steps exactly as the
/// plugin orders them, and gated on the record alone - no `AppState` in a
/// headless app. What they write into the record is drawn by the world
/// builder, which the `--world` mode registers. Their resources
/// are plain defaults: the road pipeline state, the editor's road readout,
/// the undo signal the lot layer raises and the toast queue it reports
/// clamps to; nothing reads the last two here, they exist so the systems
/// can be scheduled at all.
///
/// **Keep in step with [`TerrainPlugin`]** - the same contract as
/// [`register_headless_terrain`].
pub fn register_headless_roads(app: &mut App) {
    app.init_resource::<roads::RoadRebuild>()
        .init_resource::<RoadPanelStats>()
        .init_resource::<crate::state::RoomWriteSignals>()
        .init_resource::<crate::notify::Toasts>()
        .add_systems(
            Update,
            (
                roads::maybe_rebuild_roads
                    .run_if(resource_exists::<LiveRoomRecord>)
                    .after(heightmap::poll_terrain_task)
                    .after(heightmap::spawn_terrain_mesh),
                roads::sync_road_appearance
                    .run_if(resource_exists::<LiveRoomRecord>)
                    .after(roads::maybe_rebuild_roads),
                lots::maybe_populate_lots
                    .run_if(resource_exists::<LiveRoomRecord>)
                    .after(heightmap::poll_terrain_task)
                    .after(heightmap::spawn_terrain_mesh),
                derived::seed_berlin
                    .run_if(derived::seeding_due)
                    .after(heightmap::poll_terrain_task)
                    .after(heightmap::spawn_terrain_mesh)
                    .after(lots::maybe_populate_lots),
            ),
        );
}

/// Present once the splat pass has resolved: the ground is showing its four
/// baked layers rather than the flat placeholder colour, so a frame is worth
/// capturing.
///
/// A marker rather than a public accessor on [`TerrainSplatState`], which
/// stays private - an embedder needs the *fact*, not the four handles behind
/// it. Inserted only by [`register_headless_terrain`]; the game has no use
/// for it, because in game the ground appearing is the signal.
#[derive(Resource)]
pub struct SplatApplied;

/// Publish [`SplatApplied`] on the first frame the splat pass reports done.
fn mark_splat_applied(mut commands: Commands, state: Res<TerrainSplatState>) {
    if state.applied {
        commands.insert_resource(SplatApplied);
    }
}

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        far::register(app);
        crags::register(app);
        app.add_plugins(SymbiosTexturePlugin::default())
            .add_plugins(MaterialPlugin::<SplatTerrainMaterial>::default())
            .init_resource::<TerrainSplatState>()
            .init_resource::<referenced::ReferencedLayerStatus>()
            .init_resource::<LastTerrainConfigJson>()
            .init_resource::<PendingTerrainConfigJson>()
            .init_resource::<TakeAlong>()
            .init_resource::<roads::RoadRebuild>()
            .init_resource::<RoadPanelStats>()
            // Terrain + texture + mesh spawning runs as conditional Update
            // systems in both Loading and InGame so the same plumbing handles
            // the initial world build *and* in-place regeneration when the
            // room owner edits terrain parameters mid-session. Each step
            // guards itself against double-kicking with a resource/marker
            // check.
            .add_systems(
                Update,
                (
                    heightmap::start_terrain_generation.run_if(
                        resource_exists::<LiveRoomRecord>
                            .and_then(not(resource_exists::<TerrainTask>))
                            .and_then(not(resource_exists::<geo::GeoTerrainJob>))
                            .and_then(not(resource_exists::<FinishedHeightMap>))
                            // #1230 f21: without this, a job that answers
                            // with the wrong variant re-dispatches on the
                            // very next frame, forever and in silence.
                            .and_then(not(resource_exists::<TerrainGenFailed>)),
                    ),
                    // A geodata region's terrain (#1584): fetched and
                    // decoded, then landed as the task below.
                    geo::poll_geo_terrain.run_if(resource_exists::<geo::GeoTerrainJob>),
                    // The outside-media rebuild's repaint (#1976), before
                    // the dispatch with the sync point the ordering inserts,
                    // so the layers go out again the frame it is asked for -
                    // and a dispatch this frame is never left standing
                    // beside the repaint's own.
                    lifecycle::repaint_ground_on_request
                        .run_if(resource_exists::<lifecycle::RepaintGround>)
                        .before(splat::start_texture_tasks),
                    splat::start_texture_tasks.run_if(
                        resource_exists::<LiveRoomRecord>
                            .and_then(not(resource_exists::<TextureTasksStarted>)),
                    ),
                    heightmap::poll_terrain_task.run_if(resource_exists::<TerrainTask>),
                    // Only its shapes changed: the standing ground is given
                    // its new heights in the frame they land.
                    reshape::swap_reshaped_ground
                        .run_if(resource_exists::<reshape::ReshapedGround>)
                        .after(heightmap::poll_terrain_task)
                        .before(splat::apply_splat_textures),
                    heightmap::spawn_terrain_mesh.run_if(
                        resource_exists::<FinishedHeightMap>
                            .and_then(not(resource_exists::<SplatMaterialHandle>)),
                    ),
                    // Re-mesh roads from the existing heightmap whenever the
                    // road config or the heightmap changes - no terrain regen.
                    // Runs after the terrain task so a fresh heightmap is
                    // visible the same frame it lands.
                    roads::maybe_rebuild_roads
                        .run_if(resource_exists::<LiveRoomRecord>)
                        .after(heightmap::poll_terrain_task)
                        .after(heightmap::spawn_terrain_mesh),
                    // Appearance overrides re-tint the live materials in
                    // place (#891) - after the rebuild so a fresh spawn's
                    // materials are what get re-tinted, never stale ones.
                    roads::sync_road_appearance
                        .run_if(resource_exists::<LiveRoomRecord>)
                        .after(roads::maybe_rebuild_roads),
                    // Once the heightmap exists, fill a road-growing room's
                    // lots with buildings (injected into the live record). Runs
                    // after the terrain task so it sees the finished surface.
                    lots::maybe_populate_lots
                        .run_if(resource_exists::<LiveRoomRecord>)
                        .after(heightmap::poll_terrain_task)
                        .after(heightmap::spawn_terrain_mesh),
                    // A Berlin square seeded into the record (#1647) once
                    // its street level lands with its heightmap, and again
                    // when a record changes. After the systems that retire
                    // a terrain, with the sync points the ordering inserts,
                    // so a heightmap on its way out seeds nothing; and after
                    // the lot layer, so lot buildings it grows the same frame
                    // are kept clear on every client alike.
                    derived::seed_berlin
                        .run_if(derived::seeding_due)
                        .after(heightmap::poll_terrain_task)
                        .after(heightmap::spawn_terrain_mesh)
                        .after(lots::maybe_populate_lots)
                        .after(lifecycle::maybe_regenerate_terrain)
                        .after(TerrainTeardown),
                )
                    // Historically `not(Login)`; the attract backdrop
                    // (#897) widens the gate so the login screen's demo
                    // world builds through this same pipeline.
                    .run_if(crate::attract::world_pipeline_active),
            )
            // What stood on a piece of ground somebody shaped, taken along as
            // the new one lands.
            .add_systems(
                Update,
                take_along::carry_what_stands
                    .run_if(
                        resource_exists::<LiveRoomRecord>
                            .and_then(resource_exists::<crate::state::RoomWriteSignals>),
                    )
                    .after(heightmap::poll_terrain_task),
            )
            // `not(Login)` rather than `in_state(InGame)`: the splat
            // array assembly (~4 × full-mipchain layers concatenated
            // into one texture array) is a noticeable main-thread cost
            // on wasm, so it runs during `Loading` - behind the loading
            // screen - as soon as the four texture bakes land, instead
            // of in the first visible `InGame` frames.
            // `maybe_regenerate_terrain`'s first observation merely
            // records the config fingerprint, so running it earlier
            // does not change the regen semantics.
            .add_systems(
                Update,
                (
                    // Before the geodata poll, with the sync point the
                    // ordering inserts: a job it abandons is gone before the
                    // poll could land the old square's heightmap (#1584).
                    lifecycle::maybe_regenerate_terrain
                        .run_if(resource_exists::<LiveRoomRecord>)
                        .before(geo::poll_geo_terrain),
                    splat::collect_texture_results,
                    referenced::poll_splat_layer_fetches,
                    splat::apply_splat_textures,
                    // Release a Referenced room's source images once its fetches
                    // drain - apply_splat_textures keeps them for the late-fetch
                    // rebuild, this frees them when no fetch remains (#642).
                    splat::free_referenced_splat_sources,
                    // Cheap scalar re-sync so an edited water level moves
                    // the damp-ground margin with it (#913).
                    splat::sync_moisture_water_level,
                    // The fields' strips, as the record has them (#1791).
                    splat::sync_fields,
                )
                    .chain()
                    // Widened for the attract backdrop, like the group
                    // above (#897).
                    .run_if(crate::attract::world_pipeline_active),
            )
            // No lake over a tunnel is water to who walks in it (#2122).
            .add_systems(
                Update,
                crate::water::bodies::keep_tunnels_dry.run_if(
                    resource_exists::<FinishedHeightMap>
                        .and_then(resource_exists::<crate::water::WaterSurfaces>),
                ),
            )
            // The drawn weather on the ground (#1683).
            .init_resource::<splat::GroundWeatherNow>()
            .add_systems(
                Update,
                splat::weather_the_ground
                    .after(crate::drawn_environment::DrawEnvironmentSet)
                    .after(splat::apply_splat_textures),
            )
            // The grass on the ground (#1695).
            .init_resource::<splat::GroundGrass>()
            .add_systems(
                PostUpdate,
                splat::show_the_grass
                    .in_set(splat::GroundGrassSet)
                    .before(bevy::asset::AssetEventSystems),
            )
            .add_systems(OnExit(AppState::InGame), lifecycle::cleanup_terrain)
            // The attract demo world (#897) never passes through `InGame`
            // either - reset terrain state on the way out of `Login`, so
            // the real `Loading` build starts from scratch exactly like
            // the #849 abort path.
            .add_systems(
                OnExit(AppState::Login),
                lifecycle::cleanup_terrain.run_if(
                    resource_exists::<crate::attract::AttractScene>
                        // The land of a visit that was built ahead stays.
                        .and_then(not(crate::attract::ahead::keeps_the_world)),
                ),
            )
            // The loading screen's "Back to login" abort (#849) never
            // passes through `InGame`, so the OnExit teardown above
            // wouldn't fire - react to the abort flag directly. The flag
            // is removed by deferred command, so it is still visible to
            // this frame's whole Update schedule; the run never repeats.
            .add_systems(
                Update,
                lifecycle::cleanup_terrain
                    .in_set(TerrainTeardown)
                    .before(geo::poll_geo_terrain)
                    .run_if(
                        in_state(AppState::Loading)
                            .and_then(resource_exists::<crate::loading::AbortLoading>),
                    ),
            )
            // Say in game why a Berlin region shows its procedural ground
            // (#1584); the loading screen's terrain row says it during
            // loading.
            .add_systems(
                Update,
                geo::announce_geo_terrain_fallback.run_if(
                    in_state(AppState::InGame).and_then(resource_added::<geo::GeoTerrainFallback>),
                ),
            )
            // Re-rolling the login backdrop (#978) discards one demo world
            // for another without leaving `Login`, so neither `OnExit` hook
            // fires - react to the request flag, exactly as the abort path
            // above does. Ordered `.before` the attract-side sweep that
            // clears the flag, which also puts an `ApplyDeferred` between
            // the two halves of the teardown.
            .add_systems(
                Update,
                lifecycle::cleanup_terrain
                    .in_set(TerrainTeardown)
                    .before(crate::attract::reroll_attract_scene)
                    .before(geo::poll_geo_terrain)
                    .run_if(
                        in_state(AppState::Login)
                            .and_then(resource_exists::<crate::attract::AttractReroll>),
                    ),
            );
    }
}

/// The critic's finding (#1587): ordering a system after
/// `cleanup_terrain` itself - which `Update` holds twice - made bevy refuse
/// the whole schedule, so the game could not start; no test app registers
/// the plugin whole. This builds every schedule the plugin adds to, as the
/// app's first frame does, without running a system.
#[cfg(test)]
mod schedule_tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleLabel;

    #[test]
    fn the_terrain_plugins_schedules_build() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ));
        app.init_state::<AppState>();
        app.add_plugins(TerrainPlugin);
        let labels: Vec<_> = app
            .world()
            .resource::<Schedules>()
            .iter()
            .map(|(_, schedule)| schedule.label())
            .collect();
        assert!(labels.contains(&Update.intern()));
        for label in labels {
            let world = app.world_mut();
            let mut schedule = world
                .resource_mut::<Schedules>()
                .remove(label)
                .expect("a schedule just listed");
            let built = schedule.initialize(world);
            world.resource_mut::<Schedules>().insert(schedule);
            if let Err(error) = built {
                panic!("{label:?} does not build: {error:?}");
            }
        }
    }
}

#[cfg(test)]
mod terrain_failure_tests {
    use super::*;

    /// #1230 f21. The finding said a failed heightmap "spins working
    /// forever". What HEAD actually did is quieter and worse:
    /// `poll_terrain_task` removes [`TerrainTask`] before it matches on the
    /// result, and `start_terrain_generation` re-fires whenever there is no
    /// task and no [`FinishedHeightMap`] - so a job answering with the wrong
    /// variant restarted on the very next frame, every frame, for the whole
    /// session, behind a spinner labelled "working" and logging one
    /// `OffloadJobFailed` per pass.
    ///
    /// The marker is what breaks that loop, so the condition it guards is
    /// the thing worth pinning: with the marker present, and with a live
    /// record and neither a task nor a heightmap in the world, the start
    /// system must not run.
    #[test]
    fn a_failed_terrain_job_does_not_restart_itself_every_frame() {
        fn should_start(world: &mut World) -> bool {
            let mut condition = IntoSystem::into_system(
                resource_exists::<LiveRoomRecord>
                    .and_then(not(resource_exists::<TerrainTask>))
                    .and_then(not(resource_exists::<geo::GeoTerrainJob>))
                    .and_then(not(resource_exists::<FinishedHeightMap>))
                    .and_then(not(resource_exists::<TerrainGenFailed>)),
            );
            condition.initialize(world);
            condition
                .run((), world)
                .expect("the run condition evaluates")
        }

        let mut world = World::new();
        world.insert_resource(LiveRoomRecord(crate::worlds::build_room_for_did(
            "did:plc:test",
        )));
        assert!(
            should_start(&mut world),
            "a record with no terrain yet dispatches a job"
        );

        world.insert_resource(TerrainGenFailed {
            reason: "the terrain job returned something that isn't terrain".into(),
        });
        assert!(
            !should_start(&mut world),
            "a stated failure must not re-dispatch itself"
        );

        // The loading screen's "Try again" is exactly this removal.
        world.remove_resource::<TerrainGenFailed>();
        assert!(should_start(&mut world), "and the retry starts it again");

        // A geodata terrain on its way (#1584) is a job in flight too.
        let mut fetcher = crate::geodata::GeoFetcher::new(
            crate::geodata::GeoStore::Off,
            std::sync::Arc::new(crate::geodata::HttpTransport),
        );
        let square = geodata::GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        world.insert_resource(geo::start(
            &mut fetcher,
            square,
            &Default::default(),
            0.0,
            None,
        ));
        assert!(
            !should_start(&mut world),
            "a fetching geodata terrain must not start a second one"
        );
    }
}

#[cfg(test)]
mod fingerprint_tests {
    use crate::pds::{GeoSource, RoomRecord};

    /// A seeding's mark (#1647) leaves the ground standing; a moved square,
    /// or another dataset, rebuilds it.
    #[test]
    fn a_seeding_keeps_the_terrain_and_a_moved_square_rebuilds_it() {
        let square = geodata::GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        let mut record = crate::worlds::build_room_for_did("did:plc:print");
        record.geo_source = Some(GeoSource::berlin(square));
        let key = super::terrain_source_key(&record);
        record.geo_source.as_mut().unwrap().seeded = Some(42);
        assert_eq!(super::terrain_source_key(&record), key);
        let moved = record
            .geo_source
            .as_ref()
            .unwrap()
            .moved_to(geodata::GeoSquare {
                min_e: 391_010,
                ..square
            });
        record.geo_source = Some(moved);
        assert_ne!(super::terrain_source_key(&record), key);
        record.geo_source = Some(GeoSource {
            dataset: "hamburg".into(),
            ..GeoSource::berlin(square)
        });
        assert_ne!(super::terrain_source_key(&record), key);
        record.geo_source = None;
        assert_ne!(super::terrain_source_key(&record), key);
    }

    /// A grass edit (#1700) leaves the ground standing - the heightmap is
    /// its land's alone - and a land edit still rebuilds it.
    #[test]
    fn a_grass_edit_keeps_the_terrain() {
        use crate::pds::{Fp, Fp3, GeneratorKind};
        let mut record = crate::worlds::build_room_for_did("did:plc:print");
        let key = super::terrain_source_key(&record);
        let terrain = record
            .generators
            .values_mut()
            .find_map(|generator| match &mut generator.kind {
                GeneratorKind::Terrain(terrain) => Some(terrain),
                _ => None,
            })
            .expect("the seeded world has a terrain");
        terrain.grass.color_tip = Some(Fp3([0.6, 0.4, 0.1]));
        terrain.grass.sway = Some(Fp(2.0));
        assert_eq!(super::terrain_source_key(&record), key);
        let terrain = record
            .generators
            .values_mut()
            .find_map(|generator| match &mut generator.kind {
                GeneratorKind::Terrain(terrain) => Some(terrain),
                _ => None,
            })
            .expect("the seeded world has a terrain");
        terrain.height_scale = Fp(terrain.height_scale.0 + 1.0);
        assert_ne!(super::terrain_source_key(&record), key);
    }

    /// #1743: a recolour or a path edit builds no heightmap, so the one
    /// standing stays the record's own - the lot layer and the Berlin
    /// seeder go on deciding on it - while an edit of the ground's shape
    /// leaves it another terrain's until the new one lands.
    #[test]
    fn a_recolour_keeps_the_heightmap_current() {
        use crate::pds::{Fp, GeneratorKind, SovereignTerrainConfig};
        fn terrain(record: &mut RoomRecord) -> &mut SovereignTerrainConfig {
            record
                .generators
                .values_mut()
                .find_map(|generator| match &mut generator.kind {
                    GeneratorKind::Terrain(terrain) => Some(terrain),
                    _ => None,
                })
                .expect("the seeded world has a terrain")
        }
        let mut record = crate::worlds::build_room_for_did("did:plc:print");
        let source = super::HeightMapSource(super::terrain_source_key(&record));
        let drawn = super::TerrainKeys::of(&record).expect("keys");
        terrain(&mut record).material.layers.swap(0, 2);
        terrain(&mut record).material.rules[1].sharpness = Fp(3.0);
        terrain(&mut record).paths.width = Fp(terrain(&mut record).paths.width.0 + 1.0);
        assert!(super::heightmap_is_current(&record, Some(&source)));
        let painted = super::TerrainKeys::of(&record).expect("keys");
        assert_eq!(painted.ground, drawn.ground, "the same ground");
        assert_ne!(painted.drawn, drawn.drawn, "painted otherwise");
        terrain(&mut record).seed ^= 1;
        assert!(!super::heightmap_is_current(&record, Some(&source)));
    }
}

#[cfg(test)]
mod world_height_tests {
    use super::*;

    /// The world's ground ends at the heightmap's edge (#1637): a Berlin
    /// region is its square, with nothing drawn or walked past it, as a
    /// procedural world is.
    #[test]
    fn the_world_ends_at_the_heightmaps_edge() {
        let mut core = HeightMap::new(21, 21, 2.0);
        for z in 0..21 {
            for x in 0..21 {
                core.set(x, z, 30.0);
            }
        }
        let ground = geo::GeoGround::from_cover(21, 2.0, vec![None; 21 * 21], Vec::new());
        let berlin = FinishedHeightMap(core, Some(ground.into()));
        assert_eq!(berlin.walkable_half_extent(), 20.0);
        // Past the edge, the edge's height and slope hold.
        assert_eq!(berlin.world_height_at(60.0, 0.0), 30.0);
        assert!((berlin.normal_at(-60.0, 60.0) - Vec3::Y).length() < 1e-6);
    }

    /// The world→heightmap frame shift (#700): world coordinates centre the
    /// terrain on the origin, so `world_height_at(-half, -half)` must read
    /// the map's `(0, 0)` corner, `(+half, +half)` the far corner, and
    /// out-of-range coordinates clamp instead of wrapping or panicking.
    #[test]
    fn world_height_at_shifts_and_clamps() {
        // 3×3 grid, 2 m cells → extent 4 m, world spans -2..+2 on each axis.
        let mut hm = HeightMap::new(3, 3, 2.0);
        // Height = x-index, constant along z: corners read 0.0 / 2.0.
        for z in 0..3 {
            for x in 0..3 {
                hm.data_mut()[z * 3 + x] = x as f32;
            }
        }
        let finished = FinishedHeightMap(hm, None);
        assert_eq!(finished.world_height_at(-2.0, -2.0), 0.0);
        assert_eq!(finished.world_height_at(2.0, -2.0), 2.0);
        assert_eq!(finished.world_height_at(0.0, 0.0), 1.0);
        // Clamped, not wrapped: far outside reads the nearest edge.
        assert_eq!(finished.world_height_at(-1000.0, 0.0), 0.0);
        assert_eq!(finished.world_height_at(1000.0, 0.0), 2.0);
    }
}
