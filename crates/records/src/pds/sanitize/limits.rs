//! Maximum values allowed in a `RoomRecord` / `AvatarRecord` /
//! `InventoryRecord`. Record fields outside these bounds are clamped
//! rather than rejected so slightly exotic records from forward-
//! compatible clients still round-trip, but a weaponised payload cannot
//! force a runaway allocation.

/// Heightmap edge length (cells per side). 2048² ≈ 4M f32 cells ≈ 16 MiB.
pub const MAX_GRID_SIZE: u32 = 2048;
/// FBM / noise octaves.
pub const MAX_OCTAVES: u32 = 32;
/// Voronoi seed-point count.
pub const MAX_VORONOI_SEEDS: u32 = 10_000;
/// Voronoi terrace-level count.
pub const MAX_VORONOI_TERRACES: u32 = 64;
/// Hydraulic erosion drop count.
pub const MAX_EROSION_DROPS: u32 = 500_000;
/// Thermal erosion iteration count.
pub const MAX_THERMAL_ITERATIONS: u32 = 500;
/// Splat texture resolution per side (pixels).
pub const MAX_TEXTURE_SIZE: u32 = 4096;
/// The terrain's texture tiling across its width (#1669), the Tile scale
/// slider's range: one tile across the whole terrain to five hundred.
pub const MIN_TILE_SCALE: f32 = 1.0;
pub const MAX_TILE_SCALE: f32 = 500.0;
/// How many times as often as the ground's tile one layer of it repeats, at
/// the least and at the most.
pub const MIN_LAYER_REPEATS: f32 = 0.1;
pub const MAX_LAYER_REPEATS: f32 = 10.0;
/// A world's paths (#1779): how many lines, how many points in all, how
/// far from the middle a point may stand (m, the landing's own bound), and
/// how narrow and how wide a path may be (m).
pub const MAX_PATH_LINES: usize = 64;
pub const MAX_PATH_POINTS: usize = 2048;
/// How long a world's paths may run in all (m, #1779): what the painting
/// and the scatters' keep-outs cost grows with it. A seeded world's run to
/// about 1.5 km at the most.
pub const MAX_PATH_LENGTH: f32 = 4_000.0;
pub const MAX_PATH_REACH: f32 = 10_000.0;
pub const MIN_PATH_WIDTH: f32 = 0.5;
pub const MAX_PATH_WIDTH: f32 = 8.0;

/// The most shapes laid on one terrain by hand, and the most points one of
/// them follows. The engine takes a few more of both, so its bound is never
/// met before this one is.
pub const MAX_LAND_SHAPES: usize = 200;
pub const MAX_LAND_SHAPE_POINTS: usize = 64;
/// How wide a shape's middle may be, how far its sides may run out and how
/// far it may lift or sink the ground (m): the engine's own bounds.
pub const MAX_LAND_SHAPE_WIDTH: f32 = 1_000.0;
pub const MAX_LAND_SHAPE_SIDES: f32 = 500.0;
pub const MAX_LAND_SHAPE_HEIGHT: f32 = 500.0;
/// The tunnels among them (#2122): how many, how wide and how high one is
/// (m, least and most), how much further to each side a cave's chamber opens,
/// and how long one runs, past which nothing of it is dug.
pub const MAX_TUNNELS: usize = 32;
pub const TUNNEL_WIDTH: (f32, f32) = (1.5, 30.0);
pub const TUNNEL_HEADROOM: (f32, f32) = (2.0, 20.0);
pub const MAX_TUNNEL_CHAMBER: f32 = 30.0;
pub const MAX_TUNNEL_LENGTH: f32 = 1_000.0;
/// A world's tracks (#1782): how many, how many points and metres in all,
/// and how wide each - an airstrip's 12 m, a car's track's 6 m, a town's
/// streets and the strips its squares are paved in (#2117).
pub const MAX_TRACKS: usize = 40;
pub const MAX_TRACK_POINTS: usize = 512;
pub const MAX_TRACK_LENGTH: f32 = 4_000.0;
pub const MIN_TRACK_WIDTH: f32 = 2.0;
pub const MAX_TRACK_WIDTH: f32 = 30.0;
/// A world's fields (#1791): at most four - the ground shader's uniform
/// block holds four - each side between the least and the most (m), its
/// strips between the narrowest and the widest, and one to four crop
/// colours.
pub const MAX_FIELDS: usize = 4;
pub const MIN_FIELD_SIDE: f32 = 4.0;
pub const MAX_FIELD_SIDE: f32 = 250.0;
pub const MIN_FIELD_STRIP: f32 = 1.0;
pub const MAX_FIELD_STRIP: f32 = 30.0;
pub const MAX_FIELD_CROPS: usize = 4;
/// The most a world's grass may sway (#1700), as a share of how far the
/// wind leans it unset: twice as far.
pub const MAX_GRASS_SWAY: f32 = 2.0;
/// The most flower colours a world's grass may set (#1700): the grass
/// shader holds four.
pub const MAX_GRASS_FLOWER_COLORS: usize = 4;
/// The shortest and the tallest a world's grass may grow (#1702): a blade's
/// height (m) before its own variation. And the narrowest and the widest
/// its blades may be at the root (m). Measured on a weak device's stand-in
/// (SwiftShader, the WebGL2 bundle at Low, its default): a blade's cost
/// grows with the log of its area, about a sixth more of the frame for
/// every doubling, so the tallest and the widest together - three times
/// the unset blade's area - cost Low no more than High's grass cost there
/// unset (+30% of the frame over no grass).
pub const MIN_GRASS_HEIGHT: f32 = 0.1;
pub const MAX_GRASS_HEIGHT: f32 = 1.0;
pub const MIN_GRASS_WIDTH: f32 = 0.02;
pub const MAX_GRASS_WIDTH: f32 = 0.08;
/// The most a world's grass may clump (#1702): twice its unset tussocks.
pub const MAX_GRASS_CLUMPINESS: f32 = 2.0;

/// The shortest and the longest day a room's time of day may turn through
/// (#1677), in real minutes: a minute and a week. A shorter day would flash
/// the room between day and night faster than is safe to watch - one a few
/// frames long changes its light every frame - so a shorter one is raised to
/// a minute; at a minute night falls once in half a minute.
pub const MIN_DAY_MINUTES: f32 = 1.0;
pub const MAX_DAY_MINUTES: f32 = 10_080.0;

/// The shortest and the longest spell a room's weather may come and go in
/// (#1678), in real minutes: two minutes - long enough for the clouds to
/// gather before the rain - and a week.
pub const MIN_SPELL_MINUTES: f32 = 2.0;
pub const MAX_SPELL_MINUTES: f32 = 10_080.0;

/// Scatter placement count.
pub const MAX_SCATTER_COUNT: u32 = 100_000;
/// Generator-name length (chars) shared by the room recipe and the
/// inventory stash - one number because an item dropped from the stash
/// into the room carries its name across (#1205). Over-long keys are
/// cut on load ([`super::names::sanitize_keys`]), never dropped, and the
/// rename dialog refuses them at the point of typing. Aliases
/// [`crate::basis::bounds::MAX_INVENTORY_NAME_CHARS`] so the two cannot
/// drift.
pub const MAX_GENERATOR_NAME_CHARS: usize = crate::basis::bounds::MAX_INVENTORY_NAME_CHARS;
/// A world's name, in characters (#1783): a place name, which a banner or
/// the account chip shows beside its owner's handle.
pub const MAX_WORLD_NAME_CHARS: usize = 32;
/// Road lot theme label length in bytes (#892); cut on a char boundary.
pub const MAX_LOT_THEME_OVERRIDE_BYTES: usize = 64;
/// L-system derivation iterations. 12 is already enough to blow out most
/// lexical grammars - anything beyond this is almost certainly an attack.
pub const MAX_LSYSTEM_ITERATIONS: u32 = 12;
/// L-system source / finalization code length in bytes.
pub const MAX_LSYSTEM_CODE_BYTES: usize = 16_384;
/// L-system mesh resolution (stroke segments per twig).
pub const MAX_LSYSTEM_MESH_RESOLUTION: u32 = 32;
/// CGA shape grammar source length in bytes. The upstream parser caps a
/// single rule body at 1024 ops + 64 variants; the same DoS pressure
/// applies at the source level - a megabyte of `Name --> Name | Name |
/// …` lines would still spend its budget inside `parse_rule` before any
/// derivation-time guard fires. 16 KiB matches the L-system code cap.
pub const MAX_SHAPE_SOURCE_BYTES: usize = 16_384;
/// CGA shape grammar root-rule identifier length. The upstream parser
/// rejects identifiers above 64 bytes; we clamp earlier so a hostile
/// record cannot smuggle a megabyte of Unicode through `kind_tag` /
/// editor labels before the parser ever sees it.
pub const MAX_SHAPE_ROOT_RULE_BYTES: usize = 64;
/// Maximum number of named material slots on a `Shape` generator. Each
/// slot may pin a baked foliage texture in `Assets<Image>`, so a record
/// with thousands of unused slots inflates GPU memory even before any
/// terminal references them.
pub const MAX_SHAPE_MATERIAL_SLOTS: usize = 64;
/// Per-axis footprint clamp (metres). 1 km is well past any plausible
/// authored building / district footprint and keeps the initial scope
/// finite so `Interpreter::derive` cannot be smuggled an `f64` infinity.
pub const MAX_SHAPE_FOOTPRINT: f32 = 1_000.0;
/// Maximum number of `Placement` entries per `RoomRecord`. Clamping
/// `Scatter.count` alone is not enough - a record with ten-thousand
/// single-count scatter entries still weaponises `compile_room_record`.
pub const MAX_PLACEMENTS: usize = 1_024;
/// Copies one instance set may hold (#1643): a Kiez's commonest kind of
/// building or tree is a few hundred to a few thousand - a 2 km square's
/// commonest tree about 4,500. A long set's copies are saved in parts of
/// their own beside the manifest (#1645, [`crate::pds::room::parts`]).
pub const MAX_INSTANCE_COPIES: usize = 8_192;
/// Copies all of a room's instance sets may hold together (#1643), raised
/// for 2 km squares seeded whole (owner decision 7 on #1636): Hermannplatz
/// at 2 km seeds 17,386 copies (#1647), and a square with more trees holds
/// more.
pub const MAX_ROOM_INSTANCE_COPIES: usize = 32_768;
/// Variants one instance set may hold (#1643): one street building kind
/// stands at a few dozen fits, each in a few seeds.
pub const MAX_INSTANCE_VARIANTS: usize = 512;
/// How far a copy may stand from its set's anchor, each way (cm): a
/// transform's 10 km.
pub const MAX_INSTANCE_OFFSET_CM: i32 = 1_000_000;
/// The largest a copy may be drawn (thousandths of its generator's size):
/// a transform's 1000 times, and the smallest is a thousandth.
pub const MAX_INSTANCE_SCALE_PM: u32 = 1_000_000;
/// The longest word a set's `solid` may hold that this build does not
/// know: a newer build's word, kept to be written back.
pub const MAX_INSTANCE_SOLID_CHARS: usize = 32;
/// Named grammar values one placement or variant may give (#1643).
pub const MAX_GRAMMAR_PARAMS: usize = 16;
/// The longest a grammar value's name may be (chars).
pub const MAX_GRAMMAR_PARAM_NAME_CHARS: usize = 32;
/// The largest a grammar value may be, either way.
pub const MAX_GRAMMAR_PARAM_VALUE: f32 = 100_000.0;
/// Maximum number of named generators per `RoomRecord`. Every generator
/// also materialises per-peer state (L-system material cache, lookup
/// work in hot loops) so a record with a million generator entries
/// would still inflate memory and slow every `compile_room_record` pass
/// even if no placement referenced them.
pub const MAX_GENERATORS: usize = 256;
/// Horizontal cell spacing for the heightmap mesh. The lower bound keeps
/// the mesh finite (cell_scale feeds straight into the collider builder
/// and a NaN/zero would panic `avian3d`), and the upper bound caps the
/// total world extent at a sane radius even with MAX_GRID_SIZE.
pub const MIN_CELL_SCALE: f32 = 0.01;
pub const MAX_CELL_SCALE: f32 = 64.0;
/// Vertical scale applied to normalised heightmap samples. Same rationale:
/// clamp to a finite positive range so a corrupted record can't smuggle
/// NaN/infinity into `HeightMapMeshBuilder`.
pub const MIN_HEIGHT_SCALE: f32 = 0.01;
pub const MAX_HEIGHT_SCALE: f32 = 10_000.0;
/// FBM lacunarity - the per-octave frequency multiplier. Floored at `1.0`
/// (frequency never decreases across octaves) and capped at the terrain
/// editor's authoring ceiling. No headroom above the editor here on purpose:
/// the value-noise lattice wraps mod 256, so `base_frequency · lacunarity^k`
/// past a few hundred is pure aliasing with no visual payoff - and pushes the
/// `coord as i32` lattice index toward overflow. The float output stays finite
/// regardless (the noise table is bounded), so this bound is about sanity, not
/// the finiteness that keeps the terrain collider's builder from panicking.
pub const MAX_LACUNARITY: f32 = 4.0;
/// FBM base (octave-0) frequency. Capped at the editor's slider ceiling for the
/// same reason as [`MAX_LACUNARITY`] - beyond it the noise only aliases.
pub const MAX_BASE_FREQUENCY: f32 = 32.0;
/// Hydraulic-erosion sediment-capacity multiplier. A finite cap keeps the
/// `slope · vel · water · capacity_factor` product finite; the value is only
/// ever a multiplier (never a divisor - see `HydraulicErosion::erode`), so the
/// lower bound can safely be `0`. Carries the usual forward-compat headroom
/// past the editor's 64.0 slider (unlike the frequency bounds above, a larger
/// multiplier only scales erosion, it can't overflow a coordinate).
pub const MAX_CAPACITY_FACTOR: f32 = 256.0;
/// Maximum recursion depth for any generator's child tree. Deep
/// hierarchies cost an entity + Transform chain per node; 16 is well
/// past any plausible hand-authored assembly.
pub const MAX_GENERATOR_DEPTH: u32 = 16;

/// Largest metre value any single primitive dimension may take in ROOM
/// content. The number the primitive sanitiser has always used, named so
/// the avatar's tighter one below reads as a deliberate contrast rather
/// than a second magic constant.
pub const MAX_PRIM_DIM_M: f32 = 100.0;

/// The same bound for a body (#1221 f327).
///
/// A room is something you choose to enter; an avatar is worn into other
/// people's rooms, so its size is a thing it can do TO them. At the room's
/// 100 m, one node of one record filled every guest's view with flat
/// colour, and the only remedy - Mute - could not be aimed, because no body
/// carried a name.
///
/// Chosen from measurement, not taste. `shipped_avatars_are_unchanged_by_
/// the_avatar_caps` sanitises all 617 trees this build can produce - 400
/// seeded bodies and every shipped part across five seeds - under both this
/// cap and the room's, and requires them byte-identical. The largest
/// dimension any of them actually uses is between 2 m and 4 m (at 2 m, 28
/// trees change; at 4 m, none do), so this is roughly 4x headroom over the
/// biggest thing the app ships, and the guard fails loudly if content ever
/// grows past it rather than deforming somebody's body in silence.
pub const MAX_AVATAR_PRIM_DIM_M: f32 = 16.0;

/// Largest product of scales along any root-to-leaf path of an avatar's
/// visual tree (#1221 f327).
///
/// Scales compose multiplicatively and nothing bounded the product, so a
/// body's world size was `per-node scale ^ depth` - `1000 ^ 16` at this
/// module's own depth limit. Measured: the worst accumulated scale across
/// 400 seeded bodies is 1.2, so this is ~3.3x headroom over anything the
/// app ships while turning an unbounded exponent into a bounded one.
///
/// Together with [`MAX_AVATAR_PRIM_DIM_M`] this puts a hard ceiling on how
/// much of a guest's view one stranger's record can occupy: 16 m x 4 = 64 m
/// on any axis, from a previous worst case of 100 m x 1000 = 100 km.
pub const MAX_AVATAR_SCALE_PRODUCT: f32 = 4.0;
/// Maximum total node count (root + descendants) for a single named
/// generator's tree. A malicious record with a million children would
/// otherwise spawn a million Bevy entities + colliders on every compile.
pub const MAX_GENERATOR_NODES: u32 = 1024;
/// Maximum absolute `twist` angle (radians) applied across a primitive's
/// Y extent. Two full turns in either direction is well past any
/// sculpting need - anything beyond that is just geometry noise.
pub const MAX_TORTURE_TWIST: f32 = 4.0 * std::f32::consts::PI;
/// Maximum magnitude of the per-axis `taper` factor. Clamped below 1.0
/// so a tapered primitive never collapses its top (or bottom) to a
/// single point - we'd lose vertices and the collider builder would
/// start returning zero-volume hulls.
pub const MAX_TORTURE_TAPER: f32 = 0.99;
/// Maximum control-point / profile-station count on a Spine or Lathe
/// primitive. 16 points is generous for any hand-authored silhouette while
/// bounding the spline resample (a hostile record with a million points
/// would otherwise dominate the mesh build).
pub const MAX_SWEEP_POINTS: usize = 16;
/// Maximum element count in a BlobGroup. SDF evaluation is
/// elements x grid-samples, so this and the resolution clamp jointly bound
/// the mesh-bake cost of one hostile record.
pub const MAX_BLOB_ELEMENTS: usize = 16;
/// Maximum per-face override count on one primitive (#955). The richest
/// face vocabulary any mesher emits is under twenty keys (a cut hollow
/// cuboid: six sides + bore + two cut faces), so 24 leaves forward-compat
/// headroom while bounding the per-prim material fan-out - every override
/// can carry its own procedural texture, and each distinct one costs a
/// `StandardMaterial` + texture-cache entry at spawn.
pub const MAX_FACE_OVERRIDES: usize = 24;
/// BlobGroup sample-grid resolution bounds (cells along the longest axis).
/// Grid cost is cubic: 48 is ~110k samples after padding - a few
/// milliseconds native, still fine on wasm as a bake-on-spawn cost.
pub const MAX_BLOB_RESOLUTION: u32 = 48;
/// Maximum per-element smooth-blend distance (metres). Blend only needs to
/// be on the order of the elements it merges; 10 m of blend around a 100 m
/// element is already glue-everything territory.
pub const MAX_BLOB_BLEND: f32 = 10.0;
/// Maximum magnitude of the per-axis `bulge` factor (additive mid-height
/// scale, `sin(π t)` profile). `+2.0` triples the mid-profile - already a
/// cartoonish swell; the negative bound is the same magnitude because the
/// deform pass floors the combined scale just above zero, so a hard pinch
/// collapses cleanly to the axis rather than inverting the surface.
pub const MAX_TORTURE_BULGE: f32 = 2.0;
/// Maximum magnitude of any component of the `bend` vector (world-units
/// of vertex displacement at the shape's top). 10 m is already a
/// dramatic curl on a 1 m primitive; beyond that the vertex torture pass
/// produces visually degenerate meshes the collider can't hug.
pub const MAX_TORTURE_BEND: f32 = 10.0;
/// Maximum magnitude of any `shear` component (world-units of linear top
/// displacement). Shares the bend bound - both are top-displacement offsets,
/// and 10 m is already a dramatic lean on a 1 m primitive.
pub const MAX_TORTURE_SHEAR: f32 = 10.0;
/// Maximum `hollow` bore fraction. Floored below 1.0 so a hollowed primitive
/// always keeps a wall of finite thickness (a 1.0 bore would erase the solid
/// and leave the collider builder a zero-volume shell).
pub const MAX_HOLLOW: f32 = 0.95;
/// Maximum Gerstner amplitude / time multiplier on a Water surface.
/// Both feed shader uniforms and a runaway value produces NaN normals.
pub const MAX_WAVE_SCALE: f32 = 100.0;
pub const MAX_WAVE_SPEED: f32 = 100.0;
/// Maximum `flow_strength` (force-per-metre-submerged) on a Water
/// surface. Bounded so a hostile record can't apply a near-infinite
/// tangent force to every floating object - earth gravity is ~9.81, so
/// 10× free-fall is the upper bound for any reasonable river / waterfall
/// effect.
pub const MAX_WATER_FLOW_STRENGTH: f32 = 100.0;
/// Highest `wake_strength`: how high the waves behind a swimmer or a boat
/// stand, 1 being what its size and speed call for. Above some five times
/// that a swimmer trails a tidal wave. Bounded so a hostile record can't
/// push a vertical spike.
pub const MAX_WATER_WAKE_STRENGTH: f32 = 5.0;
/// Longest wave of a wake, in metres from crest to crest. Above some ten
/// metres it is as long as the sea's own and no longer reads as a wake.
pub const MAX_WATER_WAKE_RIPPLE_WAVELENGTH: f32 = 10.0;
/// Maximum 1/e decay radius for one wake-sample's contribution. A
/// 50-metre wake from a single avatar covers most of a typical pond
/// and is the practical upper bound before the effect loses spatial
/// locality.
pub const MAX_WATER_WAKE_DECAY_RADIUS: f32 = 50.0;
/// The range a Water surface's `depth` is held to (m, #1949). The floor
/// keeps a bottom from sitting on its own level, where no body could be in
/// the water at all; the ceiling is far past any pool or tank a world
/// builds - the bottom only has to stop the water reaching floors below.
pub const MIN_WATER_DEPTH: f32 = 0.1;
pub const MAX_WATER_DEPTH: f32 = 1000.0;
/// Maximum URL length (bytes) for a [`crate::pds::SignSource::Url`]
/// payload. 2048 matches the de-facto browser cap and keeps a hostile
/// record from smuggling megabytes of inert string through the room
/// recipe.
pub const MAX_SIGN_URL_BYTES: usize = 2048;
/// Maximum DID / CID length (bytes) for a Sign source. ATProto DIDs are
/// well under 256 bytes and CIDs (base32 v1) are ~60 bytes; 256 matches
/// the existing Portal DID cap and gives forward-compat headroom.
pub const MAX_SIGN_DID_BYTES: usize = 256;
pub const MAX_SIGN_CID_BYTES: usize = 256;
/// Per-axis panel size (metres) for a Sign generator. Mirrors the
/// primitive `c_dim` envelope so a megastructure billboard stays within
/// the 100 m world-cell budget.
pub const MAX_SIGN_SIZE: f32 = 100.0;
/// Per-axis UV repeat factor for a Sign generator. Bounded to keep the
/// fragment shader from sampling at sub-pixel rates that pin the GPU
/// on a hostile record. The lower bound is non-zero so the fragment's
/// `uv * repeat` term doesn't collapse the texture to a single texel.
pub const MIN_SIGN_UV_REPEAT: f32 = 0.001;
pub const MAX_SIGN_UV_REPEAT: f32 = 1_000.0;
/// Per-axis UV offset for a Sign generator. Wraps in the sampler
/// regardless, so any reasonable bound is fine; 1_000 matches the
/// repeat envelope so the editor's drag widgets feel symmetric.
pub const MAX_SIGN_UV_OFFSET: f32 = 1_000.0;
/// Hard cap on simultaneously-alive particles per emitter. Each
/// particle is a Bevy entity in v1; 512 keeps a handful of emitters
/// per room well within the engine's per-frame entity-iteration
/// budget without precluding "fire" / "dust storm" densities.
pub const MAX_PARTICLES: u32 = 512;
/// Continuous emit rate in particles per second. With
/// `MAX_PARTICLES` already capping the steady-state population,
/// 256 / s lets a short-lived burst (~0.5 s) replenish the cap
/// without overshooting it dramatically.
pub const MAX_PARTICLE_RATE: f32 = 256.0;
/// Per-cycle burst-count cap. Mirrors the per-emitter cap so a
/// burst can fill the steady-state population in one shot but not
/// queue up an arbitrary one-frame spike.
pub const MAX_PARTICLE_BURST: u32 = 512;
/// Per-particle lifetime envelope (seconds). 30 s keeps a slow
/// trailing trail visible across a placement traversal without
/// allowing a permanent fog effect that would never decay.
pub const MIN_PARTICLE_LIFETIME: f32 = 0.01;
pub const MAX_PARTICLE_LIFETIME: f32 = 30.0;
/// Per-particle initial-speed envelope (metres per second).
pub const MAX_PARTICLE_SPEED: f32 = 1_000.0;
/// Magnitude cap on per-axis constant acceleration (m/s²). 100 is
/// already 10× free-fall so any reasonable wind / float effect fits
/// comfortably inside.
pub const MAX_PARTICLE_ACCEL: f32 = 100.0;
/// Cap on the gravity multiplier. Allowed to be negative so a
/// "smoke rises" effect doesn't need a custom force vector.
pub const MAX_PARTICLE_GRAVITY_MULT: f32 = 10.0;
/// Linear drag coefficient cap (per-second exponential damping).
pub const MAX_PARTICLE_DRAG: f32 = 100.0;
/// Per-particle quad-size envelope (metres). Lower bound is `0.0`
/// so a particle can fade out completely by end-of-life - a zero-
/// area quad simply draws nothing, matching the natural
/// "shrink to vanish" effect.
pub const MIN_PARTICLE_SIZE: f32 = 0.0;
pub const MAX_PARTICLE_SIZE: f32 = 100.0;
/// Inherit-velocity factor cap. `1` matches the emitter, `2` lets
/// exhaust-style effects jet ahead. Above 2 the trail decouples
/// visually and looks bug-y rather than stylish.
pub const MAX_PARTICLE_INHERIT_VELOCITY: f32 = 2.0;
/// Active-emit duration cap (seconds). Looping emitters use this as
/// the burst-cadence period.
pub const MIN_PARTICLE_DURATION: f32 = 0.01;
pub const MAX_PARTICLE_DURATION: f32 = 600.0;
/// Emitter-shape geometry caps (metres / radians).
pub const MAX_PARTICLE_SHAPE_RADIUS: f32 = 100.0;
pub const MAX_PARTICLE_SHAPE_HALF_EXTENT: f32 = 100.0;
pub const MAX_PARTICLE_SHAPE_HEIGHT: f32 = 100.0;
pub const MAX_PARTICLE_CONE_HALF_ANGLE: f32 = std::f32::consts::PI;
/// Per-axis sprite-sheet atlas dimension cap. 16 × 16 = 256 frames
/// is well past any plausible animated particle effect and keeps
/// the per-frame mesh cache bounded.
pub const MAX_PARTICLE_ATLAS_DIM: u32 = 16;
/// Frame-cycle FPS cap for `AnimationFrameMode::OverLifetime`. 60
/// matches the typical render cadence; values above that just
/// stutter visually since the tick system samples at frame rate.
pub const MAX_PARTICLE_FRAME_FPS: f32 = 60.0;
/// Flames one fire may stand together. Each is one quad; eight round a bed
/// already hide each other.
pub const MAX_FIRE_FLAMES: u32 = 8;
/// A flame picture's side (m). A burning ship is about 20 m high; past 40
/// one flame would be a wall of drawn-over picture for whoever stands near.
pub const MIN_FIRE_SIZE: f32 = 0.01;
pub const MAX_FIRE_SIZE: f32 = 40.0;
/// How far from the middle a fire's flames may stand (m).
pub const MAX_FIRE_SPREAD: f32 = 20.0;
/// How fast a fire may burn, as a share of its natural speed.
pub const MAX_FIRE_PACE: f32 = 4.0;
/// How bright a flame may be, as a multiple of plain white. The bloom is fed
/// by what is over white, so this is also what keeps one fire from washing
/// out a view.
pub const MAX_FIRE_STRENGTH: f32 = 8.0;
/// The longest book name kept from a record (characters).
pub const MAX_FIRE_BOOK_WORD: usize = 32;

/// Max authored contact-effect recipes per room (#246). Excess
/// recipes are dropped (keeping the lexicographically-first by name so
/// the survivor set is deterministic across peers). Generous - a busy
/// room rarely needs more than a handful of distinct effects.
pub const MAX_CONTACT_RECIPES: usize = 64;
/// Cap on a recipe's `name` length (chars) - bounds a pathological
/// authored string without truncating any sane identifier.
pub const MAX_CONTACT_RECIPE_NAME: usize = 64;
/// Multiplier a recipe applies to the sample footprint when sizing its
/// emitter shape. Bounds a hostile value from producing a kilometre-
/// wide spawn volume.
pub const MAX_CONTACT_RADIUS_SCALE: f32 = 16.0;
/// Per-avatar emission cooldown cap (s) for a continuous recipe.
pub const MAX_CONTACT_COOLDOWN: f32 = 60.0;
/// Cap on a recipe's `min_speed` trigger gate (m/s) - finite, sane.
pub const MAX_CONTACT_MIN_SPEED: f32 = 1_000.0;
/// Cap on the per-frame particle ceiling a room may request.
pub const MAX_CONTACT_PARTICLES_PER_FRAME: u32 = 4_096;

// --- Contact decal effect (#261) ----------------------------------------
/// Lower bound (s) on an authored decal's time-to-live - a decal must
/// live at least long enough to be seen (and to never divide-by-zero in
/// the runtime `age / ttl` interpolant).
pub const MIN_CONTACT_DECAL_TTL: f32 = 0.05;
/// Upper bound (s) on a decal's time-to-live. Generous (a long-lived
/// scorch mark) but finite so a hostile value can't pin quads forever;
/// the global live cap still bounds the population regardless.
pub const MAX_CONTACT_DECAL_TTL: f32 = 600.0;
/// Cap (m) on a decal quad's start/end side length - bounds a hostile
/// value from carpeting the world with one quad.
pub const MAX_CONTACT_DECAL_SIZE: f32 = 64.0;
/// Cap (m) on the surface-normal lift used to avoid z-fighting. Small -
/// a large value would float the decal visibly off the ground.
pub const MAX_CONTACT_DECAL_NORMAL_OFFSET: f32 = 1.0;

// --- Contact audio cue (#262) -------------------------------------------
/// Cap on an authored cue's linear volume floor / per-speed gain - a
/// hostile value can't blow out a listener's ears or clip the mixer.
pub const MAX_CONTACT_AUDIO_VOLUME: f32 = 4.0;
/// Min/max playback-speed (pitch) multiplier. Bounded so a cue can't
/// be slowed to a multi-hour drone or sped into an inaudible chirp.
pub const MIN_CONTACT_AUDIO_PITCH: f32 = 0.1;
pub const MAX_CONTACT_AUDIO_PITCH: f32 = 4.0;
/// Cap on the random ± pitch jitter (multiplier units).
pub const MAX_CONTACT_AUDIO_PITCH_JITTER: f32 = 1.0;
/// Cap (chars) on an authored audio URL / DID / CID - bounds a
/// pathological string the same way the Sign sanitiser does.
pub const MAX_CONTACT_AUDIO_URL: usize = 2_048;
pub const MAX_CONTACT_AUDIO_ID: usize = 256;

// --- Node spin (#1604) -----------------------------------------------------
/// Most terms one node's spin sums. Four is a steady turn, a swing and a
/// steer with one to spare; a hostile list cannot make the per-frame sum
/// walk a long tail.
pub const MAX_SPIN_TERMS: usize = 4;
/// Fastest a part may turn (degrees per second): a steady rate's bound and
/// the cap the runtime puts on a rolling wheel. Four turns a second already
/// strobes at 60 frames a second - a two-bladed rotor moves 24 degrees a
/// frame - and faster only flickers; the room's guests did not choose it.
pub const MAX_SPIN_RATE_DEG: f32 = 1440.0;
/// Widest a swing reaches either side of the authored pose (degrees): a
/// half turn each way is a full circle of travel.
pub const MAX_SWING_AMPLITUDE_DEG: f32 = 180.0;
/// Quickest a swing may be (seconds per full swing): twice a second is a
/// pendulum six centimetres long. Faster reads as a flicker, which is the
/// motion `EffectsIntensity` exists to protect guests from.
pub const MIN_SWING_PERIOD_S: f32 = 0.5;
/// Slowest a swing may be (seconds per full swing): ten minutes, past any
/// tide a part would be drawn following.
pub const MAX_SWING_PERIOD_S: f32 = 600.0;
/// Bound on a swing's starting phase (degrees): one turn either way.
pub const MAX_SWING_PHASE_DEG: f32 = 360.0;
/// Smallest radius a rolling term may name (m). Smaller only spins the
/// part faster, which [`MAX_SPIN_RATE_DEG`] caps anyway.
pub const MIN_ROLL_RADIUS_M: f32 = 0.01;
/// Largest radius a rolling term may name (m): a fairground wheel.
pub const MAX_ROLL_RADIUS_M: f32 = 50.0;
/// Bound on a steer term's gain (degrees of turn per degree per second of
/// the parent's turning) either way.
pub const MAX_STEER_GAIN: f32 = 10.0;
/// Widest a steer term may turn its part either side (degrees).
pub const MAX_STEER_LIMIT_DEG: f32 = 90.0;
/// Bound on a speed term's gain either way (degrees per metre travelled):
/// two turns a metre. The runtime caps the summed rate at
/// [`MAX_SPIN_RATE_DEG`] whatever the gain.
pub const MAX_SPEED_GAIN_DEG_PER_M: f32 = 720.0;
/// Bound on a lean term's gain either way (degrees per m/s^2): five times a
/// real pendulum's.
pub const MAX_LEAN_GAIN: f32 = 30.0;
/// Slowest a lean term's spring may swing (seconds per swing). Its quickest
/// is a swing's, [`MIN_SWING_PERIOD_S`].
pub const MAX_LEAN_PERIOD_S: f32 = 10.0;
/// Widest a wind term may sway a part either way (degrees).
pub const MAX_WIND_AMPLITUDE_DEG: f32 = 90.0;
/// Furthest a part turns that opens for who comes near (degrees), either way.
pub const MAX_OPENS_TURN_DEG: f32 = 180.0;
/// From how far off somebody opens a part that does (m), turning or sliding.
pub const MAX_OPENS_NEAR_M: f32 = 12.0;

// --- Node slide and swell (#1935) -----------------------------------------
// A slide's distances - a swing's or wobble's amplitude, a wind term's, a
// bounce's height, a belt's length - are bounded by the tree's own ceiling
// on a part's size, `MAX_PRIM_DIM_M` in a room and `MAX_AVATAR_PRIM_DIM_M`
// on an avatar: a part never travels further than a part may be long. Its
// periods and phases are a spin swing's, `MIN_SWING_PERIOD_S` to
// `MAX_SWING_PERIOD_S` and `MAX_SWING_PHASE_DEG`, for the same reasons.
/// Most terms one node's slide sums, as [`MAX_SPIN_TERMS`] bounds a spin's.
pub const MAX_SLIDE_TERMS: usize = 4;
/// Fastest a belt may carry a part (m/s), either way: a fast road's
/// traffic. A belt jumps its part back every length, so the cap is on how
/// fast the stream reads, not on how far anything goes.
pub const MAX_BELT_SPEED_M_S: f32 = 50.0;
/// Most terms one node's swell sums, as [`MAX_SPIN_TERMS`] bounds a spin's.
pub const MAX_SWELL_TERMS: usize = 4;
/// Most one swell term's amount may be either way (a share of the authored
/// size): a clock term alone never shrinks a fully weighted axis past a
/// tenth of its size. A wind term's amount is scaled by the wind, up to
/// [`MAX_WIND_SCALE`] times, so one alone can ask for more - and a sum of
/// terms can too - but the runtime holds the summed amount to
/// [`MIN_SWELL_FACTOR`] whatever it asks.
pub const MAX_SWELL_AMOUNT: f32 = 0.9;
/// The smallest share of its authored size a swell leaves any weighted axis
/// of a part: the runtime holds the summed amount so none shrinks past it.
/// Here rather than in the runtime because the avatar scale cap reads it
/// too, to bound what a swell can do to a body ([`MAX_AVATAR_SCALE_PRODUCT`]).
pub const MIN_SWELL_FACTOR: f32 = 0.1;
/// The most a stronger wind scales a wind term by - a spin's sway, a
/// slide's travel, a swell's amount - against the wind it is authored in.
/// Here rather than in the runtime because the avatar scale cap reads it
/// too: a swell's wind term can grow a body this many times its amount.
pub const MAX_WIND_SCALE: f32 = 2.0;

// --- Node light (#1921) ----------------------------------------------------
/// Shortest reach a light may have (m): a pilot lamp's glow on what it is
/// set into.
pub const MIN_LIGHT_RANGE_M: f32 = 0.5;
/// Longest reach a light may have (m). WebGL2 holds every light's place in
/// each screen cluster it touches in one list of 16,384, and a light
/// touches more clusters the further it reaches; the drawing counts them
/// as Bevy does (`world_builder::light::clusters`), so lights that overlap
/// round the camera are drawn fewer at a time. Lights spaced about their
/// own reach apart keep all 64 places at every reach to this, and at this
/// reach even lights packed 2 m apart round the eye keep
/// [`MIN_LIGHTS_AT_MAX_RANGE`] - one alone takes under a quarter of the list
/// wherever it stands (#1921).
pub const MAX_LIGHT_RANGE_M: f32 = 20.0;
/// How many lights of [`MAX_LIGHT_RANGE_M`] packed round the camera the
/// drawing still keeps, counted as Bevy counts them and with the room the
/// budget leaves for the camera's move (#1921).
pub const MIN_LIGHTS_AT_MAX_RANGE: usize = 3;
/// Brightest a light may be, as a share of the reference lamp's (see
/// `LightSource::brightness`), at a reach of half [`MAX_LIGHT_RANGE_M`] or
/// less: 1,280 lx at four fifths of its reach. A light's brightness costs
/// WebGL2 nothing (its range alone sets its clusters), so the bound only
/// keeps one owner's lamp from glaring in a visitor's view - and that is
/// its POWER, which grows with the brightness and the square of the reach:
/// a light is held to the power of [`MAX_LIGHT_BRIGHTNESS_AT_MAX_RANGE`] at
/// [`MAX_LIGHT_RANGE_M`] too (`sanitize::light::max_light_brightness`), so
/// no light is stronger than the strongest at the longest reach. A tall
/// lamp needs the headroom at a modest reach: a spot 8 m up at a 12 m reach
/// lit a clear pool under the world's moon at 23:00 only from about 22, a
/// 5 m one at 10 m from about 16, where 8 was faint (#1922).
pub const MAX_LIGHT_BRIGHTNESS: f32 = 32.0;
/// Brightest a light of [`MAX_LIGHT_RANGE_M`] may be: 320 lx at four fifths
/// of its reach, a lamp's pool read plainly under the world's moon (#1921).
/// Its power bounds every light's (see [`MAX_LIGHT_BRIGHTNESS`]).
pub const MAX_LIGHT_BRIGHTNESS_AT_MAX_RANGE: f32 = 8.0;
/// Largest radius a light's source may have (m): a big lantern's globe.
pub const MAX_LIGHT_SIZE_M: f32 = 1.0;
/// Furthest a light may sit from its node's origin, each axis (m).
pub const MAX_LIGHT_OFFSET_M: f32 = 50.0;
/// Widest a spot's outer cone may open (degrees from its aim): a degree
/// short of a hemisphere, the widest cone Bevy draws.
pub const MAX_SPOT_ANGLE_DEG: f32 = 89.0;
/// Narrowest a spot's outer cone may close (degrees from its aim).
pub const MIN_SPOT_ANGLE_DEG: f32 = 1.0;
/// Slowest a flicker or pulse may move (times a second): once in twenty
/// seconds.
pub const MIN_LIGHT_FLICKER_RATE_HZ: f32 = 0.05;
/// Fastest a flicker or pulse may move (times a second): a shallow one,
/// one that never dips past [`LIGHT_FLASH_DEPTH`] - and a flicker's fine
/// shimmer on its own rate, which only a shimmer that shallow may have,
/// beside a broad waver held to [`MAX_LIGHT_FLASHES_HZ`] (#1950). A deeper
/// one is held to [`MAX_LIGHT_FLASHES_HZ`].
pub const MAX_LIGHT_FLICKER_RATE_HZ: f32 = 8.0;
/// A light's dip deeper than this share of its power counts as a flash:
/// WCAG's general flash threshold, a change of a tenth of the light. Judged
/// with a stated epsilon (`sanitize::light`), so a part dipping by exactly
/// a tenth on the wire's grid does not flash for a float's last bit.
pub const LIGHT_FLASH_DEPTH: f32 = 0.1;
/// The most flashes a light may make in a second, at every Effects setting
/// and so at the Full every visitor starts at: three, WCAG 2.3.1's limit -
/// nothing that "flashes more than three times in any one second period" -
/// by the owner's decision of #1950 (two until then, as lightning holds
/// itself to, which it still does: `weather::lightning` does not read
/// this). A pulse flashes once a period; a flicker's broad waver once a
/// period of its rate and its fine shimmer once of its own (coupled,
/// `pds::light::FLICKER_FINE_RATE` times quicker, or on a rate of its own),
/// each counted only where its share of the dip passes
/// [`LIGHT_FLASH_DEPTH`]. A shimmer that flashes moves coupled, so the two
/// parts are never both at three a second.
pub const MAX_LIGHT_FLASHES_HZ: f32 = 3.0;

// --- How a node's sound carries ---------------------------------------------
/// Shortest way a sound may be heard at full strength (m): a watch's tick.
pub const MIN_SOUND_REACH_M: f32 = 0.5;
/// Longest way a sound may be heard at full strength (m). It is gone at ten
/// times that, a kilometre: a howl across a valley, a foghorn. The voice
/// budget still plays only the loudest few where the listener stands.
pub const MAX_SOUND_REACH_M: f32 = 100.0;
/// The same for a sound on a body or a worn part (m), held where it is
/// spawned rather than in the record: an engine or a hum is for the people
/// round its wearer, and nobody may fill a whole world with one.
pub const MAX_WORN_SOUND_REACH_M: f32 = 10.0;
/// Longest silence between two passes of a sound, in seconds: an hour.
pub const MAX_SOUND_REST_SECS: f32 = 3_600.0;

/// The play kit (#1987). A course or a hunt name, in characters: the same
/// short place-name cap a world's name has ([`MAX_WORLD_NAME_CHARS`]), as a
/// HUD shows it beside the clock. Trimmed and cleaned of invisible
/// characters as every name is ([`super::names::clean_name`]); an empty one
/// is kept and means the piece belongs to no course or hunt.
pub const MAX_PLAY_NAME_CHARS: usize = 32;
/// How many live in one piece of inhabitants (#2160): a herd, or a table's worth of
/// people. More are more pieces, each with a home of its own.
pub const MAX_INHABITANTS: u32 = 12;
/// How many live in a world at the most (#2160), the pieces in record order. **Not
/// enforced by the sanitiser**, as with [`MAX_COURSES_PER_WORLD`]: it depends on
/// placements, and the game honours it.
pub const MAX_INHABITANTS_PER_WORLD: usize = 64;
/// How little and how far inhabitants roam from home (m).
pub const MIN_ROAM_M: f32 = 1.0;
/// See [`MIN_ROAM_M`].
pub const MAX_ROAM_M: f32 = 80.0;
/// How many sit side by side on one seat (#2160).
pub const MAX_SEAT_PLACES: u32 = 8;
/// The last place a course's gate may take: gates run from 1 to this. A
/// longer course is several courses.
pub const MAX_GATE_ORDER: u32 = 32;
/// The smallest and the largest a zone may be along each axis (m): a
/// gateway's interaction-zone bounds, the closest kind (a portal's own
/// volume is fixed). 50 m spans a wide road's finish line or an air
/// course's ring; 0.25 m is a doorway's depth. A node's own scale can
/// still grow or shrink it, as it can a gateway's.
pub const MIN_ZONE_SIDE_M: f32 = 0.25;
pub const MAX_ZONE_SIDE_M: f32 = 50.0;
/// The deepest an opening may be (m, #2101): a cabin, a ring or a cloud one is
/// in, as large as a zone. Nought is a line to cross.
pub const MAX_SEAM_DEPTH_M: f32 = MAX_ZONE_SIDE_M;
/// The most courses a world runs. **Not enforced by the sanitiser**, which
/// keeps every zone: a zone's weight depends on how it is placed, and the
/// sanitiser does not count placements. Slice B (#1988) enforces it at
/// runtime: a client honours only zones placed once, by an absolute
/// placement (a scatter, a grid or an instance set would multiply a gate),
/// and of those only the first this many distinct course names in record
/// order; the rest are inert.
pub const MAX_COURSES_PER_WORLD: usize = 8;
/// The most collectibles a world runs, all hunts together. **Not enforced
/// by the sanitiser**, as with [`MAX_COURSES_PER_WORLD`]: slice B (#1988)
/// honours only collectibles placed once, by an absolute placement (a
/// scatter, a grid or an instance set would multiply a token), and of those
/// only the first this many in record order; the rest are inert. A
/// placement weighs about 214 B in the room's manifest, so 120 of them are
/// about 25 KiB of the record's budget.
pub const MAX_COLLECTIBLES_PER_WORLD: usize = 120;
/// The most area zones (#2020, a zone of the role `area`) a world runs.
/// **Not enforced by the sanitiser**, as with [`MAX_COURSES_PER_WORLD`]:
/// the runtime honours only areas placed once, by an absolute placement,
/// and of those only the first this many in record order; the rest are
/// inert. Games 2 to 6 of #2011 use at most six.
pub const MAX_AREAS_PER_WORLD: usize = 64;

/// A game's rules (#2019, Play Kit 2 phase A). The most rules one game
/// (one [`RulesParams`](crate::pds::RulesParams) piece) holds; the first
/// ones are kept. Games 2 to 6 of #2011 need at most six.
pub const MAX_RULES_PER_GAME: usize = 16;
/// The most actions a rule runs in its `then`, and again in its `wrong`;
/// the first ones are kept.
pub const MAX_RULE_ACTIONS: usize = 8;
/// The most areas one trigger names; the first ones are kept.
pub const MAX_RULE_AREAS: usize = 8;
/// A rule's message, in characters, after it is cleaned as a name is
/// ([`super::names::clean_name`]): a line on the screen, well inside a
/// toast's 240.
pub const MAX_RULE_TEXT_CHARS: usize = 140;
/// The shortest and the longest a rule's timer runs (s): a second to an
/// hour.
pub const MIN_RULE_TIMER_S: u32 = 1;
pub const MAX_RULE_TIMER_S: u32 = 3600;
