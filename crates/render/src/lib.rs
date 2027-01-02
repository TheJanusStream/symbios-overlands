//! Headless render tool - renders any subject (avatar / catalogue item /
//! worn attachment / primitive / whole seeded room / the compiled world)
//! through the **real** spawn path
//! ([`crate::player::visuals::spawn_avatar_visuals`], which routes every node
//! kind - primitives, Shape grammar, L-system - through the same machinery the
//! game uses) into a multi-angle **contact-sheet** PNG, or one camera along a
//! rig into an animated **clip** (GIF). Lets the agent self-validate
//! geometry/materials without manual in-game screenshots, and make the
//! pictures a README needs.
//!
//! A crate above the game and beside the agent: neither the web build nor a
//! change in the game's windows needs it. Its program is a shim in
//! `crates/programs`, which hands the game its vehicles first.
//!
//! ```text
//! cargo run --bin render -- --avatar 1          # seed or DID
//! cargo run --bin render -- --catalogue villa   # any catalogue slug
//! cargo run --bin render -- --prim tube         # a single primitive kind
//! cargo run --bin render -- --figures 0..8      # avatars as a window shows them
//! cargo run --bin render -- --room 3            # the seeded settlement, flat
//! cargo run --bin render -- --world 3           # the seeded WORLD, as the game
//! #                                             # compiles it (terrain, streets,
//! #                                             # district, water, sky)
//! cargo run --bin render -- --world 3 --frames 60 --sweep 30
//! #                                             # a 60-frame orbit clip → .gif
//! cargo run --bin render -- --world 3 --walker 7 --focus walker --frames 48
//! #                                             # a seeded body walking it
//! cargo run --bin render -- --world 3 --editor --width 1280 --height 720
//! #                                             # the game's World Editor
//! #                                             # over it (#1353)
//! cargo run --bin render -- --catalogue villa --frames 36 --sweep 360
//! #                                             # a turntable clip
//! cargo run --bin render -- --generator g.json  # a dumped/edited Generator
//! cargo run --bin render -- --play-view --lineup 12,40,7 --reference-figure
//! #                                             # subjects side by side at
//! #                                             # the chase camera's range
//! cargo run --bin render -- --catalogue lsys_palm --ages 2,3,4,5
//! #                                             # age-progression grid (#908)
//! cargo run --bin render -- --wear satchel      # a wearable, worn (#1088)
//! cargo run --bin render -- --rigged avatar.json # a rigged body from its
//! #                                             # record, dressed (#1482)
//! cargo run --bin render -- --world 3 --walker-avatar avatar.json --focus walker
//! #                                             # ...walking its world
//! cargo run --bin render -- --stitch a-frames,b-frames --out ab.gif
//! #                                             # PNG frame dirs → one GIF
//! # → /tmp/avatar-render/<label>.png  (front / ¾ / side / back tiles;
//! #   with --ages one such row per iteration count), or <label>.gif
//! ```
//!
//! `--rigged FILE` (see `rigged.rs`, #1482) draws a rigged body from its
//! record - what `agent avatar get ""` answers, or `rec.py pull avatar`'s
//! file - built, hung and dressed through the game's own path: four
//! full-body views over three head close-ups framed on the rig's own head.
//! `--walker-avatar FILE` makes the same body the lead `--walker` of a
//! `--world`.
//!
//! `--wear <slug>` is the attachments instrument (#1088): it dresses seeded
//! rigged bodies in a catalogue wearable and sheets one body per row, so a
//! garment is judged on the anatomy it has to fit rather than in isolation.
//! `--wear-bodies N` sets how many bodies (default 4) and `--wear-socket
//! <engine socket>` overrides where it is seated - the tool for "what would
//! this look like on the other hip". Output is labelled
//! `wear-<slug>-<socket>`.
//!
//! `--world` (see `world.rs`) is the only subject that is *compiled* rather
//! than spawned: it registers the game's own terrain, road, lot, placement
//! and atmosphere pipelines and waits for them to settle. It always shoots
//! one camera on the rig; `--frames N` turns any single-camera shot into a
//! clip, with the camera path set by `--focus` / `--dist` / `--elev` /
//! `--yaw` / `--sweep` (and their `-end` dollies) - see `rig.rs`.
//!
//! `--editor` (see `editor.rs`) draws the game's own editing surfaces over
//! a `--world` shot: the toolbar, the World Editor, the Catalogue and the
//! transform gizmo, under an offline stand-in session for the world's owner.
//! `--editor-script` plays gestures on the tool's clock (see
//! `editor/script.rs`), and `--downscale N` writes a single-camera shot N
//! times smaller than it renders, so an interface laid out at 1280x720 can be
//! written at 640x360.
//!
//! `--play-view` (#1360) is the play-distance instrument: one 1920x1080 frame
//! from [`crate::basis::view::ORBIT_RADIUS`] metres at that module's
//! `ORBIT_PITCH`, on the lens the game leaves at Bevy's default, over a lit
//! ground plane, with every subject stood where the game stands it. The frame
//! a vehicle design is accepted on - detail that reads on a zoomed sheet is
//! sub-pixel here. `--lineup a,b,c` puts several subjects in it side by side
//! (seeds, `--generator` files or DIDs) and `--reference-figure` adds a
//! 1.75 m mannequin as the ruler.
//!
//! `--figures` (see `figures.rs`, #2121) draws a sheet of the small pictures
//! the game makes of avatars nobody wears yet, by the game's own studio.
//!
//! Subject precedence, when more than one is given: `--lineup` >
//! `--generator` > `--rigged` > `--world` > `--terrain` > `--room` >
//! `--prim` > `--wear` > `--catalogue` > `--avatar`, with the no-render modes
//! ahead of all of them and `--figures` ahead of any subject.
//!
//! The same binary also hosts fourteen no-render modes that short-circuit
//! before any render app stands up: the avatar surveys (`--family-seeds`,
//! `--outfit`), the fit audits (`--settlement-drop`,
//! `--foundation-audit`, `--gateway-fit`), the census / plot tooling
//! (`--room-census`, `--scatter-census`, `--scatter-plot`), `--dump` (print a
//! subject's `Generator` JSON), `--road-dump` (road-graph topology stats),
//! `--describe` (a seeded room's roll and atmosphere, without a render),
//! `--stitch` (PNG frame directories → one GIF) and the offline session-log
//! analyzers `--analyze-session` / `--diff-sessions`. See the per-arg docs
//! on `Args`.
//!
//! `--catalogue-sizes [WORDS...]` (see `sizes.rs`, #1466) is between the
//! render modes and those: it stands up an app, with no renderer, to grow
//! every catalogue entry a search finds through the real spawn path, and
//! prints each one's box - the turntable's `subject size` - and its
//! triangles as one JSON object. `--world ... --triangle-report` (see
//! `triangles.rs`, #1471) grows a world's placed generators in the same
//! app and prints what each placement costs to draw. `--world ...
//! --floating-report` (see `floating/mod.rs`, #1477) needs no app: it meshes
//! each placed generator's primitives and shape-grammar terminals (#1508)
//! and names every part that floats.
//! `--world ... --ambient-wav PATH` (see `ambient_wav.rs`, #1519) needs none
//! either: it bakes the world's ambient bed into a WAV file as the game bakes
//! it, and says where the loop the game plays starts. `--world ...
//! --heard-wav PATH` (see `heard_wav.rs`) mixes that bed with every placed
//! thing that sounds, as a visitor hears them at the landing.

#![cfg(not(target_arch = "wasm32"))]
#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

use std::time::Duration;

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use bevy::time::TimeSystems;
use bevy::window::ExitCondition;
use bevy_symbios_avatar::AvatarSystems;
use clap::Parser;

use crate::pds::AvatarBody;
use crate::pds::types::{Fp, Fp2};
use crate::pds::{Generator, GeneratorKind, RoomRecord};
use crate::vehicles::{build_for_did_in_livery, build_in_livery};

// The game's modules under their own names, so that a path here reads as it does there.
use symbios_overlands::{
    audio_mute, avatar, basis, boot_params, camera, catalogue, clouds, config, crossing,
    diagnostics, drawn_environment, editor_gizmo, faults, figure_studio, grass, ground_cover,
    interaction, item_preview, journal, life, listing, loading, making, measure, mesher, network,
    next_region, notify, oauth, offload, offscreen, pds, play, player, prefs, protocol,
    register_headless_atmosphere, seeded, shadow_reach, sky_light, sound_bake, sound_clock, state,
    terrain, time_of_day, ui, urban, vehicles, water, weather, wind, world_builder, worlds,
};

#[cfg(test)]
use symbios_overlands::for_tests;

#[cfg(test)]
inventory::submit! { symbios_overlands::vehicles::ForTests(&overlands_vehicles::BODIES) }
#[cfg(test)]
inventory::submit! { symbios_overlands::catalogue::ForTests(&overlands_catalogue::CATALOGUE) }
#[cfg(test)]
inventory::submit! { symbios_overlands::worlds::ForTests(&overlands_worlds::WORLDS) }

mod ambient_wav;
mod cast;
mod cover;
mod driver;
mod editor;
mod figure;
mod figures;
mod first_view;
mod floating;
mod game_camera;
mod generator_file;
mod gif;
mod headless;
mod heard_wav;
mod pictures;
mod rig;
mod rigged;
mod shore;
mod sizes;
mod street;
mod terrain_report;
mod text_tools;
mod triangles;
mod world;

use headless::{Capture, Clock, PlayView, RenderJob, Ride, Subject, drive, setup};
use rig::{CameraRig, Focus};
use text_tools::{
    analyze_session, describe_rooms, diff_sessions, dump_road_graph, print_family_seeds,
    print_foundation_audit, print_gateway_fit, print_outfit, print_settlement_drop,
    print_theme_seeds, room_census, scatter_census, scatter_plot,
};
use world::{WalkerSpec, WorldSpec};

/// Camera yaw per tile (degrees), left→right: front, ¾, side, back. Avatars /
/// vehicles face local -Z, so the camera sits on the -Z side (`cos 180 = -1`)
/// to face the subject.
const ANGLES: [f32; 4] = [180.0, 135.0, 90.0, 0.0];
/// Default perspective FOV (matches Bevy's `PerspectiveProjection` default).
const FOV: f32 = std::f32::consts::FRAC_PI_4;
/// Frames to run (after framing) before capturing, so that, since the clock
/// advances by a fixed slice each frame, particle emitters reach their
/// steady-state plume before the shutter opens. It is NOT what waits for
/// procedural textures: a bake is seconds on a thread pool, not frames, and
/// on a fast GPU these 200 frames pass in under a second, so the shutter
/// holds on `world::BakesInFlight` after the count instead (#1351).
const WARMUP: u32 = 200;
const OUT_DIR: &str = "/tmp/avatar-render";
/// The default clip frame rate. GIF counts delays in centiseconds, so 12.5
/// (8 cs) is the nearest rate to "about a dozen a second" the format can
/// actually express; see `rig::delay_cs`.
const DEFAULT_FPS: f32 = 12.5;
/// The default single-camera frame, width × height. 16:9, and a width that
/// is a multiple of 64 so the GPU readback needs no row padding.
const DEFAULT_FRAME: (u32, u32) = (896, 504);
/// `--play-view`'s frame: the 1080 lines the pixels-per-metre arithmetic is
/// quoted at (#1360), and 1920 is a multiple of 64 so the readback still
/// needs no padding.
const PLAY_FRAME: (u32, u32) = (1920, 1080);
/// The DID a catalogue entry is built for here: the personalisable ones
/// stamp it where a player's own would go. `--catalogue` and
/// `--catalogue-sizes` build with it alike, so both measure one tree.
const TOOL_DID: &str = "did:render:tool";

#[derive(Parser)]
#[command(
    name = "render",
    about = "Headless contact-sheet / clip renderer for avatars, catalogue, primitives, rooms and worlds",
    // What draws a world: a world shot, or an album of them (#1768) - which
    // the world's own look flags (`--hour`, `--weather`, ...) go with.
    group = clap::ArgGroup::new("drawn_world").args(["world", "album"]).multiple(true)
)]
struct Args {
    /// Avatar subject: a u64 seed or a DID string.
    #[arg(long)]
    avatar: Option<String>,
    /// Judge a subject at the distance the game shows it (#1360): one
    /// 1920x1080 frame from [`crate::basis::view::ORBIT_RADIUS`] metres
    /// at [`ORBIT_PITCH`](crate::basis::view::ORBIT_PITCH), on the lens
    /// the game leaves at Bevy's default, over a ground plane.
    ///
    /// Every earlier pass at the vehicles was judged on zoomed contact
    /// sheets, where a 1.2 cm rail looks like a rail; at the chase camera's
    /// rest it is 1.3 px. This is the frame a design is accepted on, and the
    /// zoomed sheets are second.
    ///
    /// The ground plane is what makes hover and wheels legible, so the
    /// subject is stood where the game stands it: a craft that settles on a
    /// suspension goes at its derived ride height
    /// ([`ground_ride_height`](crate::vehicles::ground_ride_height)),
    /// and anything with no such record - an airship, a `--generator` file,
    /// the reference figure - rests on its own drawn bounds unless
    /// `--ride-height` says otherwise.
    ///
    /// Puts the tool on its single-camera path, so `--frames N` turns it
    /// into a clip and `--yaw` / `--sweep` / `--zoom` still apply.
    #[arg(long, default_value_t = false)]
    play_view: bool,
    /// Stand a 1.75 m mannequin, built from plain primitives, beside the
    /// subject as the last line-up slot - the scale rule a vehicle is read
    /// against. `--avatar` refuses a rigged humanoid seed, so without this
    /// there is no tool shot of a craft beside a body at all.
    #[arg(long, default_value_t = false)]
    reference_figure: bool,
    /// Draw every seeded vehicle subject in the heritage livery at this
    /// index instead of the one its seed picked - the way a curated scheme
    /// list is judged (#1365).
    ///
    /// The schemes cannot be compared by hunting for seeds that happen to
    /// have rolled each one: two seeds differ in proportion, stance, wear and
    /// craft type as well as in colour, so the comparison is never of the
    /// colour. This holds everything else still and changes only the scheme.
    /// The index is into the table the subject's craft type paints from: its
    /// family's heritage list
    /// (`livery::BOAT_LIVERIES`,
    /// `livery::SKIFF_LIVERIES`),
    /// or a type's own
    /// (`livery::WAGON_LIVERIES`,
    /// `livery::BUGGY_LIVERIES`
    /// and a raider's
    /// `livery::RAIDER_LIVERIES`,
    /// `livery::CYCLECAR_LIVERIES`,
    /// `livery::JUNK_LIVERIES`),
    /// or an aircraft or airship type's theme-weighted list
    /// (`livery::HELICOPTER_LIVERIES`,
    /// `livery::TRAINER_LIVERIES`,
    /// `livery::COAXIAL_LIVERIES`,
    /// `livery::TANDEM_LIVERIES`,
    /// `livery::AIRPLANE_LIVERIES`,
    /// `livery::BIPLANE_LIVERIES`,
    /// which the autogyro wears too,
    /// `livery::TWIN_LIVERIES`,
    /// `livery::RACER_LIVERIES`,
    /// `livery::ZEPPELIN_LIVERIES`
    /// and the airship fan-out's
    /// `livery::BLIMP_LIVERIES`,
    /// `livery::STEAM_LIVERIES`,
    /// `livery::GALLEON_LIVERIES`,
    /// `livery::BALLOON_LIVERIES`,
    /// `livery::HYBRID_LIVERIES` and
    /// `livery::FLOATER_LIVERIES`,
    /// whose index names a scheme outright, whatever the subject's theme).
    /// It WRAPS, so a survey loop that runs past the end draws each scheme
    /// once rather than the last one twice. `--outfit` prints the name a seed
    /// picked for itself.
    ///
    /// Applies to `--avatar` and to every seeded `--lineup` slot; a
    /// `--generator` file carries its own colours and is unaffected.
    #[arg(long)]
    livery: Option<usize>,
    /// Several subjects side by side in one shot, comma-separated. Each
    /// entry is a `u64` avatar seed, a path to a `--generator` JSON file, or
    /// a DID - so a hand-written prototype can stand next to the seeded
    /// fleet it is replacing, which is the whole point of having the view
    /// during a redesign. Outranks every other subject.
    ///
    /// With `--play-view` the slots stand on one arc at the chase camera's
    /// distance, each yawed to present the same aspect, so every one of them
    /// is at the game's range in the same frame. Without it they are
    /// sheeted the way `--ages` sheets its rows: four angles apiece, one row
    /// per slot, at a shared camera distance.
    #[arg(long)]
    lineup: Option<String>,
    /// With `--play-view`: where a slot's origin sits above the ground, in
    /// metres - one value for every slot, or a comma-separated list with
    /// `auto` for the slots that should keep their derived height. The
    /// answer for a subject the tool cannot derive one for: a `--generator`
    /// prototype has no locomotion record at all, so this is how a hovering
    /// hull is stood at its hover height rather than beached on its keel.
    #[arg(long)]
    ride_height: Option<String>,
    #[command(flatten)]
    seeds: SeedListArgs,
    /// Print what one avatar resolves to (chassis / style / socio tiers /
    /// craft type / livery / palette / voice) and exit - a `u64` seed or a
    /// DID. A no-render survey aid: the built geometry carries no names, so
    /// this is how to see what a seed picked.
    #[arg(long)]
    outfit: Option<String>,
    /// Measure the terrain drop real seeded settlements span (#1009) over
    /// this many seeds and exit - the empirical basis for the plinth rule.
    #[arg(long)]
    settlement_drop: Option<u64>,
    /// Print the foundation-depth audit (#1009) and exit: every
    /// settlement-placeable entry against the plinth depth its footprint
    /// demands. Pass `all` to include entries that already satisfy it.
    #[arg(long)]
    foundation_audit: Option<String>,
    /// Print the gateway veil-fit report (#1006) and exit: per gateway, the
    /// translucent zone's box against the frame around it, naming any face
    /// that floats in open air or juts past the mouth. Pass a slug to check
    /// one gateway, or `all` for every one.
    #[arg(long)]
    gateway_fit: Option<String>,
    /// Wear subject (#1088): a wearable catalogue slug (e.g. `satchel`),
    /// rendered WORN on rigged seeded bodies - one grid row per body seed ×
    /// pose (rest, walk at two opposite cycle extremes), four orbit angles
    /// per row. The item is engine-seated at the entry's `wear_socket` with
    /// the outward yaw, exactly as a fresh in-game Wear lands. Judging the
    /// item as world decor stays `--catalogue`'s job.
    #[arg(long)]
    wear: Option<String>,
    /// With `--wear`: how many seeded bodies to sheet (default 4).
    #[arg(long, default_value_t = 4)]
    wear_bodies: usize,
    /// With `--wear`: override the socket (an engine socket name like
    /// `left-hip`, `crown`, `back`) instead of the entry's own
    /// `wear_socket` - the tool for "what would this look like elsewhere".
    #[arg(long)]
    wear_socket: Option<String>,
    /// Rigged-body subject (#1482): a file holding an avatar whose body is a
    /// rigged person - what `agent avatar get ""` answers, or its `value`
    /// alone as `rec.py pull avatar` writes it, `{record, body, worn}`. The
    /// body is built as the game builds that record's body (its own job, the
    /// full atlas, the far hair tier), hung as the game hangs it, dressed in
    /// every worn item at its socket and offset, and stood as the game
    /// stands a player who is not moving (the rest pose, arms hung at its
    /// sides); the sheet is four full-body views at one fixed scale over
    /// three head close-ups framed on the rig's own head. A malformed file
    /// is refused with the key that is wrong; what reads but is not drawn as
    /// written (a misspelt key, an unknown style name, a value out of range)
    /// and a worn item that cannot be drawn are named. Not with `--frames`,
    /// `--play-view`, `--ages`, `--reference-figure` or the walker flags.
    #[arg(long, value_name = "FILE")]
    rigged: Option<String>,
    /// With `--rigged`: hold the body in this gesture's settled pose rather
    /// than standing (`Sit`, `Lie Down`), as the engine's driver leaves it
    /// (#1807), to see what it wears follow the pose.
    #[arg(long, value_name = "GESTURE")]
    rigged_gesture: Option<String>,
    /// The small pictures of avatars the game draws for somebody who looks for
    /// a new one (#2121), four to a row, by the game's own studio: seeds
    /// (`7`), all from one to another (`0..8`), or recipes as one line of text
    /// (`"151:kind=boat/longship,wear=0.8"`). Prints what each is called and
    /// said to be, its recipe, and how long the pictures took. See
    /// `figures.rs`.
    #[arg(long, num_args = 1.., value_name = "RECIPE")]
    figures: Option<Vec<String>>,
    /// With `--figures`: the first of them as the large figure, turned a step
    /// further from tile to tile, then brought closer.
    #[arg(long, requires = "figures")]
    figures_large: bool,
    /// Catalogue subject: an entry slug (e.g. `villa`, `bench`, `wizard_tower`).
    #[arg(long)]
    catalogue: Option<String>,
    /// Size many catalogue entries in one run and exit, rendering nothing
    /// (#1466): every entry a search for these words finds - what `agent
    /// catalogue` and the Catalogue's own search box list for them, best
    /// first (#2081) - or the whole catalogue with no words. Prints one JSON
    /// object, `{"entries": [{"slug", "name", "size", "from", "to",
    /// "triangles"}], "unsized": [{"slug", "why"}]}`: each box and count is
    /// the one a `--catalogue` turntable prints as its `subject size` line,
    /// the box in metres to the centimetre. See `sizes.rs`.
    #[arg(long, num_args = 0.., value_name = "WORDS")]
    catalogue_sizes: Option<Vec<String>>,
    /// With `--catalogue <plant-slug>`: apply that plant's named material
    /// re-skin (#910) before rendering - e.g.
    /// `--catalogue lsys_monopodial_tree --variant larch_gold`. Variants
    /// change bark/foliage materials only, never geometry, so this composes
    /// with `--ages`. An unknown name renders the entry's default materials
    /// (the same fallback the seeded pools get); pass `--variant list` to
    /// print the entry's available variants and exit.
    #[arg(long)]
    variant: Option<String>,
    #[command(flatten)]
    street: StreetArgs,
    /// Render a [`Generator`] deserialized from a JSON file. Lets the agent
    /// iterate on an L-system grammar (or any generator) without recompiling
    /// the crate: `--dump` a catalogue entry to seed the JSON, edit the
    /// grammar / scalars, re-render. Highest precedence among the render
    /// subjects but `--lineup` (`--generator` > `--rigged` > `--world` >
    /// `--terrain` > `--room` > `--prim` then `--wear` > `--catalogue` >
    /// `--avatar`); the no-render modes still run first.
    #[arg(long)]
    generator: Option<String>,
    /// With `--generator`: keep the file as an avatar body's visuals are
    /// kept - 16 m parts, a scale product of 4, no terrain, water or portal
    /// (`sanitize_avatar_visuals`) - rather than as a room piece. A
    /// `--lineup` file entry is always kept as a body.
    #[arg(long)]
    body: bool,
    /// With `--catalogue <slug>`, `--prim <tag>` (overrides applied), or
    /// `--avatar <seed|did>`: print that subject's built [`Generator`] as
    /// pretty JSON to stdout and exit (a valid seed file for `--generator`,
    /// enabling a no-recompile geometry-iteration loop). With `--world`:
    /// print the world's record instead (#1700) - seeded, or its
    /// `--world-record` sanitised - in its wire form, a valid
    /// `--world-record` to edit and render (its terrain's grass, say).
    #[arg(long, default_value_t = false)]
    dump: bool,
    /// Age-progression sweep for an L-system subject (#908): comma-separated
    /// iteration counts (e.g. `--ages 2,3,4,5`). Renders a grid sheet instead
    /// of the single row - one row per age (top→bottom in argument order),
    /// columns = the four angles - with every row framed at one shared camera
    /// distance so relative plant size across ages stays honest. Each count
    /// overrides `iterations` on every L-system node in the subject's
    /// generator tree; combines with any single-generator subject
    /// (`--generator` > `--prim` > `--catalogue` > `--avatar` - the four that
    /// resolve to a `Subject::Single`), panics on `--room` and `--wear`,
    /// which do not, or on a subject without an L-system node. Values above the
    /// record sanitiser cap (12) are accepted here but blow up derivation
    /// size fast - the `MAX_LSYSTEM_STATE_LEN` guard still applies.
    #[arg(long)]
    ages: Option<String>,
    /// Primitive subject: a kind tag (`cuboid`, `sphere`, `tube`, `bevel`, …).
    #[arg(long)]
    prim: Option<String>,
    #[command(flatten)]
    look: WorldLook,
    #[command(flatten)]
    edit: EditorArgs,
    /// Single-camera shots: write the frame this many times smaller than it
    /// renders, each output pixel the mean of a block (default 1, full
    /// size). How an interface is laid out at the size it was designed for
    /// and still written as a small picture: 1280x720 with `--downscale 2`
    /// writes 640x360.
    #[arg(long, default_value_t = 1)]
    downscale: u32,
    #[command(flatten)]
    walk: WalkerArgs,
    #[command(flatten)]
    drive: DriverArgs,
    /// Single subjects (a catalogue entry, a primitive, a generator, a
    /// wearable): the studio backdrop as a hex colour, `#rrggbb` or
    /// `rrggbb` (default the blue-grey `#8592b3`). A world and a room paint
    /// their own sky and ignore it.
    #[arg(long)]
    backdrop: Option<String>,
    /// Turntables: stand the subject on a floor in the backdrop's own colour,
    /// which hides what is below the ground - a building's footing, a lamp's
    /// root - as the ground does in a world (#2081).
    #[arg(long)]
    floor: bool,
    /// Terrain subject (#994): a u64 seed or DID - builds the room's real
    /// heightmap and its four-layer splat, then shoots four grazing landscape
    /// views across `--view` metres of it.
    ///
    /// The one render mode whose subject is the *ground*. `--room` spawns
    /// settlement structures on a flat plane and skips terrain entirely, so
    /// until this existed nothing could see a splat outside the running game -
    /// which is why the tile-repetition defect went four rounds unjudged.
    /// It runs the game's own terrain systems (see
    /// `terrain::register_headless_terrain`), waits for the splat pass to
    /// resolve rather than a frame count, and frames a fixed camera so two
    /// renders are comparable.
    #[arg(long)]
    terrain: Option<String>,
    /// How many metres of ground a `--terrain` view spans (default 300).
    /// The repetition this mode exists to judge is a function of distance:
    /// one tile covers `world_extent / tile_scale` metres, so a 300 m view
    /// shows about 26 repeats at the shipped defaults.
    #[arg(long, default_value_t = 300.0)]
    view: f32,
    /// Room subject: a u64 seed or DID - renders the seeded settlement cluster.
    #[arg(long)]
    room: Option<String>,
    #[command(flatten)]
    census: CensusArgs,
    /// Concatenate PNG frame directories (comma-separated, each as
    /// `--keep-frames` writes them, or any equal-sized PNGs) into one GIF at
    /// `--out`, at `--fps`, and exit. How several clips - a world, a walker,
    /// a turntable - become one picture. A no-render mode.
    #[arg(long)]
    stitch: Option<String>,
    /// With `--stitch`: dissolve each cut between directories, and the
    /// loop seam from the last back to the first, over this many blended
    /// frames (default 0, a hard cut). Each blended frame is a whole-frame
    /// change, so it costs what a moving-camera frame costs.
    #[arg(long, default_value_t = 0)]
    crossfade: u32,
    #[command(flatten)]
    session: SessionArgs,
    #[command(flatten)]
    torture: TortureArgs,
    #[command(flatten)]
    camera: CameraArgs,
    /// Clips: seconds of the world's time a second of the clip shows - 0.25
    /// is four times slower than life (#1546). The warm-up runs at full
    /// speed; wind, water, particles and a driven car all slow together.
    #[arg(long, default_value_t = 1.0)]
    time_scale: f32,
    /// Frames in the clip (default 1 - a still). Above 1 the single camera
    /// is moved along the rig one frame at a time and the result is a GIF;
    /// the clock advances exactly `1 / --fps` seconds a frame, so wind,
    /// clouds, water, particles and the walker's gait play at the rate the
    /// GIF does.
    #[arg(long, default_value_t = 1)]
    frames: u32,
    /// Clip frame rate (default 12.5). GIF holds delays in centiseconds, so
    /// 10, 12.5, 20 and 25 land exactly; others round.
    #[arg(long, default_value_t = DEFAULT_FPS)]
    fps: f32,
    /// Clip only: also write every frame as `<out>-frames/frame-NNN.png`.
    #[arg(long, default_value_t = false)]
    keep_frames: bool,
    /// GIF encoding (clips and `--stitch`): the ordered-dither amplitude in
    /// 8-bit steps (default 6). Higher smooths gradients and costs bytes -
    /// a dither pattern is what LZW cannot fold; 0 is a plain nearest-colour
    /// map and the smallest file.
    #[arg(long, default_value_t = gif::DEFAULT_DITHER)]
    dither: f32,
    /// Describe seeded rooms without rendering and exit: a u64 seed, a DID,
    /// or a range `a..b` - the scene roll (landform, biome, theme,
    /// prosperity, escalation), the atmosphere numbers that decide whether a
    /// shot can see anything (fog visibility, sun height, cloud cover), the
    /// water line, the landing, and the placement counts. The survey to run
    /// before `--world`, so a foggy seed is known to be foggy before a
    /// minute of compile says so with a green rectangle. A no-render mode.
    #[arg(long)]
    describe: Option<String>,
    #[command(flatten)]
    report: ReportArgs,
    /// Single-camera shots: frame width in pixels (default 896, or 1920 for
    /// `--play-view`; forced to a multiple of 64 so the GPU readback needs
    /// no row padding).
    #[arg(long)]
    width: Option<u32>,
    /// Single-camera shots: frame height in pixels (default 504, or 1080 for
    /// `--play-view`).
    #[arg(long)]
    height: Option<u32>,
    /// Sheets: per-tile pixel side. Forced to a multiple of 64 (no GPU row
    /// padding).
    #[arg(long, default_value_t = 512)]
    size: u32,
    /// Output path (defaults to `/tmp/avatar-render/<label>.png`, or
    /// `.gif` for a clip).
    #[arg(long)]
    out: Option<String>,
}

// Lists of seeds that draw a wanted vehicle or theme.
#[derive(clap::Args)]
struct SeedListArgs {
    /// List the first `--family-count` seeds whose
    /// [`ChassisFamily`](crate::seeded::ChassisFamily) matches
    /// (`humanoid` | `beast` | `winged` | `boat` | `airship` | `skiff` |
    /// `helicopter` | `airplane`) and exit - a survey aid for
    /// the avatar overhaul: pick seeds from the printed list, then render each
    /// with `--avatar <seed>`. Highest precedence (prints, never renders).
    #[arg(long)]
    family_seeds: Option<String>,
    /// How many seeds `--family-seeds` prints.
    #[arg(long, default_value_t = 8)]
    family_count: usize,
    /// Narrow `--family-seeds` to one seeded craft type (#1362) - `sloop`,
    /// `longship`, `steamtug`, `junk`, `runabout`, `scow` for boats;
    /// `roadster`, `dunebuggy`, `armouredcar`, `cyclecar`, `wagon`, `rover`
    /// for skiffs; `utility`, `trainer`, `autogyro`, `coaxial`, `tandem` for
    /// helicopters (#1614); `high_wing`, `biplane`, `twin`, `racer` for
    /// airplanes (#1617); `zeppelin`, `blimp`, `steam_dirigible`,
    /// `sky_galleon`, `balloon`, `hybrid`, `floater` for airships (#1657,
    /// #1658-#1663). The survey aid each craft-type slice opens with: find
    /// the seeds its type was picked for, then render them. Craft types are
    /// a property of the seed, so this answers for a type before anything
    /// builds it.
    #[arg(long)]
    craft: Option<String>,
    /// List the first `--theme-count` room seeds whose scene theme is this
    /// one and exit (#1669) - a theme's label, case, spaces and punctuation
    /// aside (`gothic_horror`, `GothicHorror` and `"Gothic Horror"` are the
    /// same theme), or `all` for every theme. The survey each look slice of
    /// the visual-fidelity epic (#1668) opens with: pick a world per theme,
    /// then render it with `--world <seed>`. Prints, never renders.
    #[arg(long)]
    theme_seeds: Option<String>,
    /// How many seeds `--theme-seeds` prints for each theme.
    #[arg(long, default_value_t = 4)]
    theme_count: usize,
}

// What a world's roads and scatters hold, counted over seeds.
#[derive(clap::Args)]
struct CensusArgs {
    /// Road-graph diagnostics: a u64 seed or DID - reproduces the room's
    /// heightmap, builds the *meshed* road graph, and prints topology +
    /// geometry-risk stats (degree histogram, dead-end spurs, spurious-junction
    /// and spike-risk counts, the hubs drawn and the junction clusters merged
    /// into them), then exits. A seeded room grows no roads: with
    /// `--world-record` (and its `--world`) it dumps every road network of
    /// that record instead. A no-render dump to size road-network data
    /// filtering. Runs before any render app stands up.
    #[arg(long)]
    road_dump: Option<String>,
    /// Analytic entity census over seeded rooms (#810): for seeds `0..N`, sum
    /// every placement's instance count × generator-tree node count (the
    /// record-level estimate of what the compile will spawn) and print each
    /// seed's total + top contributors, then the worst seeds. Finds the
    /// seeds/generators that drive a region toward the `MAX_ROOM_ENTITIES`
    /// cap without a browser in the loop. A no-render mode.
    #[arg(long)]
    room_census: Option<u64>,
    /// Placement census over seeded rooms (#912): for seeds `0..N`, replay the
    /// real scatter sampling loop against a heightmap rebuilt from each record
    /// and print what it actually places - yield vs. requested count, what the
    /// slope cutoff costs, the per-instance scale spread, and a Clark-Evans
    /// nearest-neighbour index measuring how clustered the survivors are
    /// against the same scatter with its naturalness zeroed. Where
    /// `--room-census` answers "how many entities", this answers "how are they
    /// arranged". A no-render mode; a few seconds per seed (it rebuilds the
    /// heightmap).
    #[arg(long)]
    scatter_census: Option<u64>,
    /// Plan-view plot of one seeded room's scatters (#912): a u64 seed or DID.
    /// Writes a PNG grid to `--out` - one row per scatter, tuned arrangement
    /// on the left, the same scatter with its naturalness zeroed on the right.
    /// The four-angle contact sheet cannot show this: a stand is hundreds of
    /// metres across, so framed to fit every instance is a speck and the
    /// clustering is invisible. A no-render mode.
    #[arg(long)]
    scatter_plot: Option<String>,
}

// A street building on a lot, and what checks it.
#[derive(clap::Args)]
struct StreetArgs {
    /// With `--catalogue <slug>` of a street building (#1598): build it at
    /// this fit rather than its kind's own - `FRONTAGE,DEPTH,STOREYS` in
    /// metres and storeys, then `,trade` for a ground floor that trades -
    /// snapped to its kind's steps as a Berlin footprint's copy is. Applies
    /// to `--dump` too.
    #[arg(long, value_name = "F,D,S[,trade]")]
    street_fit: Option<String>,
    /// With `--catalogue <slug>` of a street building (#1598): draw it with
    /// this rules file - a draft of its `.cga` - in place of the rules it
    /// was built with, read at run time, so a grammar is redrawn with no
    /// rebuild. Applies to `--dump` and `--street-check` too.
    #[arg(long, value_name = "FILE")]
    street_rules: Option<String>,
    /// With `--catalogue <slug>` of a street building (#1598): hold it -
    /// or `--street-rules`' draft of it - to the street conventions at its
    /// kind's sampled fits and at `--street-fit`'s, and check that nothing
    /// of it z-fights or floats; print each fault and exit, 1 if there is
    /// one. Renders nothing.
    #[arg(long, default_value_t = false)]
    street_check: bool,
    /// With `--catalogue <slug>` of a street building (#1598): draw it at
    /// this grammar seed in place of its own, as a Berlin footprint's copy
    /// draws with a seed of its own - its cladding, its `Pick`s, its lit
    /// windows rolled again.
    #[arg(long)]
    street_seed: Option<u64>,
}

// The world to draw, and the light, weather and detail it is drawn in.
#[derive(clap::Args)]
struct WorldLook {
    /// World subject: a u64 seed or DID - the seeded room compiled by the
    /// game's own pipeline, as the login backdrop and a fresh sign-in show
    /// it: real terrain under its splat, streets and the district grown
    /// along them, every placement snapped and filtered against the ground,
    /// water volumes, the room's sun, sky, fog and cloud deck. One camera on
    /// the rig (`--focus` / `--dist` / `--elev` / `--yaw` / `--sweep`), a
    /// still PNG or a `--frames N` clip. Outranks every subject but
    /// `--generator`.
    #[arg(long)]
    world: Option<String>,
    /// With `--world`: compile this room record instead of the seeded one -
    /// a JSON file in the record's wire form, as the World Editor's Raw
    /// JSON tab and `agent room get` show it - sanitised as a fetched record
    /// is. `--world` still names whose world it is. For trying an edit to a
    /// world - its terrain, water, sky - from any angle before anyone sees
    /// it.
    #[arg(long, requires = "world", value_name = "PATH")]
    world_record: Option<String>,
    /// With `--world`: the record of the world behind one of its openings
    /// (#2102), a JSON file as `--world-record` takes: it is seen in the
    /// opening as somebody sees it who stands where the camera does. The
    /// opening has to lead there and that world's back, as in the game.
    #[arg(long, requires = "world", value_name = "PATH")]
    beyond: Option<String>,
    /// With `--world`: also write the ground as whatever grows on it reads
    /// it (#1674) - a PNG from above, one pixel a cover texel, north up:
    /// the ground hill-shaded and tinted by its splat layers, blue where
    /// it lies under water, red under roads, buildings and anything else
    /// solid standing on it.
    #[arg(long, requires = "world", value_name = "PATH")]
    cover_map: Option<String>,
    /// With `--world`: draw the grass (#1675) at this setting - `off`,
    /// `low` (a WebGL2 browser's default), `medium` (a WebGPU browser's) or
    /// `high` (the desktop's, and the default here) - to see a world as a
    /// browser visitor does.
    #[arg(long, requires = "drawn_world", value_name = "QUALITY", value_parser = parse_grass)]
    grass: Option<crate::grass::GrassQuality>,
    /// With `--world`: draw under this Effects setting (#1687) - `full` (the
    /// default), `reduced` or `off` - to see a world as a visitor who picked
    /// it does: its contact effects, its turning parts, and how much of a
    /// held `--flash` the lightning draws.
    #[arg(long, requires = "drawn_world", value_name = "LEVEL", value_parser = parse_effects)]
    effects: Option<crate::state::EffectsIntensity>,
    /// With `--world`: whether the water mirrors the world (#2161), as the
    /// settings window's checkbox says it: `on`, which it is without this, or
    /// `off`, and it mirrors the sky alone.
    #[arg(long, requires = "drawn_world", value_name = "on|off",
          value_parser = clap::builder::PossibleValuesParser::new(["on", "off"]))]
    water_mirror: Option<String>,
    /// With `--world`: measure before the still (#1692) - draw this many
    /// frames once the world has warmed up, the scene held still and the
    /// frames as fast as the GPU draws them, timing on the GPU each pass
    /// Bevy's render diagnostics time (on Vulkan and DX12; the shadow maps
    /// are not timed in Bevy 0.19) and counting its vertex and fragment
    /// shader runs, then print the means a frame with the grass's tiles and
    /// vertices in view, and shoot the still as usual. A nested path is part
    /// of its parent's.
    #[arg(long, requires = "world", value_name = "FRAMES",
          value_parser = clap::value_parser!(u32).range(1..))]
    bench: Option<u32>,
    /// With `--world`: draw the room at this hour of its day, 0 to 24
    /// (#1677) - its fields as its noon, the sun along its arc, and night's
    /// moon and stars - whatever time of day its record holds. 12 is the
    /// room as its fields set it. Without it a room whose day turns is
    /// drawn at the hour it is now, by this machine's clock.
    #[arg(long, requires = "drawn_world", value_name = "HOUR", value_parser = parse_hour)]
    hour: Option<f32>,
    /// With `--world`: draw those who live there (#2160) this many seconds into the
    /// clock they live by. The log says who is where and what they do.
    #[arg(
        long,
        requires = "drawn_world",
        value_name = "SECONDS",
        default_value_t = 0.0
    )]
    moment: f64,
    /// With `--world`: draw the room under this weather (#1678), standing
    /// still - `overcast`, `rain`, `storm`, `snow`, `fog` or `dust` (#1735),
    /// with an intensity from 0 to 1 after a colon (`rain:0.4`; 1 without
    /// one) - whatever weather its record holds; or `own`, its record's own
    /// weather standing at the intensity it comes at its heaviest (#1770),
    /// none for a room with none.
    #[arg(long, requires = "drawn_world", value_name = "KIND[:INTENSITY]|own", value_parser = parse_weather)]
    weather: Option<WeatherAsked>,
    /// With `--world`: hold a lightning flash at this light, 0 to 1 (#1684).
    /// Without it a still holds none: the clock's strikes are left out, so a
    /// storm's sheet does not depend on when it was taken. 1 is a strike
    /// 300 m off at its brightest.
    #[arg(long, requires = "world", value_name = "LIGHT", value_parser = parse_flash)]
    flash: Option<f32>,
    /// With `--world`: build the region from this square of real Berlin
    /// (#1584) - `E,N,SIZE`, the south-west corner and the side in whole
    /// metres of EPSG:25833 (the World Editor's Region source shows them
    /// over its square's summary).
    /// Set on the record `--world` resolves to (the seeded one or
    /// `--world-record`'s), then sanitised as a fetched record is, so a
    /// square off the map is moved onto it and a side past 2 km shrinks to
    /// it round its middle (#1637). The ground is fetched from GDI Berlin
    /// through the game's own fetcher and cache.
    #[arg(long, requires = "world", value_name = "E,N,SIZE")]
    geo_square: Option<String>,
}

// The World Editor drawn over a world, and what is done in it.
#[derive(clap::Args)]
struct EditorArgs {
    /// With `--world`: open the game's own editing surfaces over it - the
    /// toolbar and the World Editor, drawn by the game's egui systems into
    /// the same frame (#1353). The editor is owner-only, so an offline
    /// stand-in session for the world's own DID is signed in; nothing talks
    /// to the network.
    #[arg(long, default_value_t = false)]
    editor: bool,
    /// With `--editor`: the World Editor tab the shot opens on -
    /// `environment` (the default), `items`, `placements`, `effects` or
    /// `raw`.
    #[arg(long)]
    editor_tab: Option<String>,
    /// With `--editor`: an item to open selected, by its name in the record
    /// (`--describe` lists them) - its tree row on `items`, its first
    /// placement on `placements` - which is where the in-world gizmo goes.
    #[arg(long)]
    editor_select: Option<String>,
    /// With `--editor`: the Settings window's Interface scale, 0.8 to 2.0
    /// (default 1.0) - how large the interface is drawn. The lever for a
    /// frame that is shrunk afterwards: 1280x720 at 1.5 lays the editor out
    /// on an 853x480 screen with every glyph half again as tall.
    #[arg(long)]
    editor_ui_scale: Option<f32>,
    /// With `--editor`: the colours of the interface, as the Settings window
    /// offers them - `dark` (the default), `light` or `high-contrast`.
    #[arg(long)]
    editor_theme: Option<String>,
    /// With `--editor`: keep unsaved changes in this folder as the game keeps
    /// them beside its preferences (#2082), and ask about what an earlier run
    /// left there. Without it none are kept.
    #[arg(long)]
    editor_drafts: Option<std::path::PathBuf>,
    /// With `--editor`: open the travel journal (#2175) instead of the World
    /// Editor, as a preferences folder holds it: `journals/<DID>.json` for
    /// the world's own account, its photos in the folder beside it.
    #[arg(long)]
    editor_journal: Option<std::path::PathBuf>,
    /// With `--editor`: seed a window's rect the way a prefs file restores
    /// one, `<window>=x,y,w,h` in frame pixels, the window by its layout key
    /// (`world_editor`, `catalogue`, `inventory`, ...). Repeat the flag per
    /// window.
    #[arg(long, action = clap::ArgAction::Append)]
    editor_window: Vec<String>,
    /// With `--editor`: a script of gestures to play frame by frame on the
    /// tool's clock (#1353) - glides onto widgets found by their label,
    /// clicks, typing, a drag along a gizmo axis. The steps are documented
    /// in `editor::script` and docs/building.md.
    #[arg(long)]
    editor_script: Option<String>,
}

// The people who walk through a shot.
#[derive(clap::Args)]
struct WalkerArgs {
    /// With `--world`: rigged bodies (seeds or recipes such as
    /// `7:kind=beast/wolf`, comma-separated or the flag repeated) walking
    /// across the world - from the gateway
    /// forecourt toward the spawn by default - on the engine's own gait.
    /// The first is the body `--focus walker` follows (unless
    /// `--walker-avatar` leads); the rest walk beside it, `--walker-spread`
    /// apart, so a clip can show a world with people in it (#1352). A seed
    /// that rolls a beast walks that beast (#1808): `--family-seeds beast`
    /// lists them, and one that rolls a winged body that body (#1882,
    /// `--family-seeds winged`). A beast is set down as its game chassis
    /// rests, its lying capsule on its uphill end, and one resting on the
    /// terrain alone stands on the terrain under it, one on a static
    /// structure on the structure, as in the game (#1833, #1834); see
    /// `--walker-level`. A person walks the terrain, and a road or a deck
    /// built over it (#2059).

    #[arg(long, value_name = "SEED|RECIPE", action = clap::ArgAction::Append)]
    walker: Vec<String>,
    /// With `--world`: the first walker - the one `--focus walker` follows -
    /// is the rigged body in this file (what `--rigged` reads), built and
    /// dressed as the game builds and dresses it, instead of a seeded one
    /// (#1482): an agent's own person walking its world at true scale
    /// beside its buildings. `--walker` seeds still walk beside it, and it
    /// walks alone without them. It wears what its file says; `--walker-wear`
    /// and `--walker-outfit` dress the seeded bodies only.
    #[arg(long, value_name = "FILE", requires = "world")]
    walker_avatar: Option<String>,
    /// With `--world`: one more body on foot by name (#2059), beside a
    /// `--walker`, a `--driver` or nobody; repeat it for more. It is
    /// `WHO x,z>BEARING`, who being a file or a recipe as for `--driver`, the
    /// place where it is on the first frame and the compass bearing it looks
    /// along. Then `walk=1.2` for a pace along that bearing (it stands
    /// without), `for=3` to stop after three seconds, and `do=Greeting@3.5`
    /// for a gesture at that second, as many as wanted; `deed=stroke@2`,
    /// `feed` or `wave`, does that to whoever lives there and is before them,
    /// as the game's key does. A place of three
    /// numbers, `x,y,z`, is about how high the floor is too: a bridge or a
    /// path over water, more than a step over the land. `--focus walker`
    /// follows the first of them where nobody walks.
    #[arg(long, value_name = "MEMBER", requires = "world", action = clap::ArgAction::Append)]
    cast: Vec<String>,
    /// With `--walker`: walking pace, metres per second (default 1.4).
    #[arg(long, default_value_t = 1.4)]
    walker_pace: f32,
    /// With `--walker`: where the walk starts, `x,z` (default: the record's
    /// landing).
    #[arg(long)]
    walk_from: Option<String>,
    /// With `--walker`: what the walk heads toward, `x,z` (default: the room
    /// origin). The body keeps walking along the line through both points.
    #[arg(long)]
    walk_to: Option<String>,
    /// With `--walker`: the lead walks this way instead of a line: points
    /// `x,z` one after the other, `@2` to stand for two seconds, `!x,z` to be
    /// set down somewhere else, separated by spaces. It stands on whatever is
    /// solid under it, floors and steps too.
    #[arg(long, value_name = "WAY", requires = "world")]
    walk_path: Option<String>,
    /// With `--walk-path`: film it through the game's own camera, behind the
    /// lead at the orbit's rest: `inside`, as the game has it, coming in under
    /// a roof (#2109), or `outside`, with that switched off.
    #[arg(long, value_name = "inside|outside", requires = "walk_path")]
    game_camera: Option<String>,
    /// With `--game-camera`: how long (s) the camera takes to turn after the
    /// walk, as a player turns it with the mouse; 0 never turns it, as a
    /// player who does not.
    #[arg(long, default_value_t = 0.6)]
    game_camera_turns: f32,
    /// With `--game-camera`: write every step to this file as CSV - where the
    /// body and the camera are, whether it is inside, how many of the eight
    /// ways round it are shut, and how far off the camera stands.
    #[arg(long, value_name = "FILE")]
    game_camera_log: Option<std::path::PathBuf>,
    /// With `--walker`: catalogue wearables to dress the seeded bodies in, a
    /// comma-separated list of slugs (each must have a `wear_socket`).
    #[arg(long)]
    walker_wear: Option<String>,
    /// With `--walker`: seconds of walking before the first captured frame
    /// (default 1.5), so a clip opens mid-stride.
    #[arg(long, default_value_t = 1.5)]
    walker_lead: f32,
    /// With `--walker`: the bodies set off from standing as the game's
    /// controller starts a player - the default humanoid record's
    /// acceleration held to the walk's ramp, about 0.3 s to a walk's pace and
    /// 0.6 s to a run's -
    /// rather than at the pace at once, which is what films a start's footing
    /// (#1759). A negative `--walker-lead` (`--walker-lead=-0.5`) films the
    /// stand before it.
    #[arg(long)]
    walker_ramp: bool,
    /// With `--walker`: every body walks on the level floor through its
    /// root, as every body did before the game handed a beast on the terrain
    /// the terrain under it (#1833) - the "before" of a before-and-after on
    /// a slope. A beast is still set down where its capsule rests, so the
    /// two differ only in the feet. A person walks on it either way.
    #[arg(long)]
    walker_level: bool,
    /// With `--editor`: open the AVATAR editor on its Body tab rather than
    /// the World Editor (#1358). That tab hosts its sculpting sections from
    /// `bevy_symbios_avatar::editor`, so it is the surface that changes when
    /// the adapter is bumped and nothing in this repo moves - which is what
    /// makes it worth a headless shot after a take.
    #[arg(long)]
    editor_avatar: bool,
    /// Camera distance (m, from a body's root) at which a walker's hair swaps
    /// to the engine's far tier, overriding
    /// [`crate::config::camera::HAIR_SWITCH`] - the game's own value, which is
    /// what a `--walker` still shows without this (#1358). The band around it
    /// is NOT settable: a non-zero one quits every WebGL2 client.
    #[arg(long)]
    hair_switch: Option<f32>,
    /// With `--walker`: a body's outfit as the top's and the trousers'
    /// sRGB colours in hex, then optionally the sleeve's and the trouser
    /// leg's lengths as shares of the limb (0.5 the elbow or knee) -
    /// `#c0392b,#1f2a44` or `#c0392b,#1f2a44,0.3,1` (#1351, #1404). A seeded
    /// body wears the outfit its seed rolls (engine 0.10, #358), so this is
    /// how to hold one fixed for a comparison. Repeat the flag once per body,
    /// in `--walker` order; bodies past the last one keep their rolled
    /// outfit.
    #[arg(long, action = clap::ArgAction::Append)]
    walker_outfit: Vec<String>,
    /// With `--walker`: metres between neighbouring bodies across the line
    /// of walk (default 1.6). Companions take alternate sides of the lead
    /// and each hangs half a metre further back.
    #[arg(long, default_value_t = 1.6)]
    walker_spread: f32,
    /// With `--walker`: every body faces this many degrees to the left of
    /// its line of walk, as a player in first person faces where they look
    /// while A, D or S carry them sideways or back (#1746): 90 steps to the
    /// body's right, `--walker-face=-90` to its left, 180 backs it up. The
    /// rig reads the travel against the facing as the game does.
    #[arg(long, default_value_t = 0.0)]
    walker_face: f32,
}

// The body driven through a shot.
#[derive(clap::Args)]
struct DriverArgs {
    /// With `--world`: a car or a boat driven, or a body on foot walked and flown,
    /// through the world on the game's own physics (#1546) - the avatar in this
    /// file (what `rec.py pull avatar` writes, or an `agent avatar get ""`
    /// answer) or a recipe's (`7:kind=bug/dragonfly`): its chassis, its
    /// locomotion's physics and its body as the game puts them under a player,
    /// pushed by the game's own systems at 64 steps a second. `--focus driver`
    /// follows it.
    #[arg(long, value_name = "FILE|RECIPE", requires = "world")]
    driver: Option<String>,
    /// With `--driver`: where the body is set down, `x,z` (default: the
    /// record's landing). It is dropped a metre onto the ground there,
    /// tilted to the slope, and settles before its lead-in starts.
    #[arg(long, requires = "driver")]
    drive_from: Option<String>,
    /// With `--driver`: the compass bearing the car faces when it is set
    /// down, degrees - north (-Z) is 0, east (+X) 90, as `agent status`
    /// reads a heading (default: the landing's facing).
    #[arg(long, requires = "driver")]
    drive_bearing: Option<f32>,
    /// With `--driver`: what the driver presses, `KEYS@SECONDS` segments in
    /// order, as `agent drive` takes them - `W@4 W+D@0.6 none@2`: keys joined
    /// by `+` (W, A, S, D, Q, E, SPACE, SHIFT), `none` for none. Space-separated in
    /// one value, or the flag repeated. On foot W goes along the bearing it
    /// looks along, which a segment can turn (`W>120@3`), and a segment can
    /// start with a gesture (`none!Open_Wings@2`); a body with wings takes off
    /// with SPACE and flies as a player's does. The keys change on the physics' own
    /// steps, and what the car does with them is the same at any `--fps` or
    /// `--time-scale` (#1548); only the step it is set down on falls on a
    /// frame, and can come a step or two apart.
    #[arg(long, requires = "driver", action = clap::ArgAction::Append)]
    drive_keys: Vec<String>,
    /// With `--driver`: seconds of the drive played before the first
    /// captured frame (default 0: it starts on the first frame), so a clip
    /// can open on the car already at speed.
    #[arg(long, default_value_t = 0.0, requires = "driver")]
    drive_lead: f32,
    /// With `--driver`: write the run to this file, one JSON line a physics
    /// step from the car being set down - `t` (seconds into the drive), the
    /// keys, position, velocity, speed, compass bearing, pitch and roll in
    /// degrees, and its wheels on the ground. How a stunt is measured and
    /// a camera placed before a shot is rendered.
    #[arg(long, requires = "driver")]
    drive_log: Option<String>,
}

// The session logs to read, and what to read of them.
#[derive(clap::Args)]
struct SessionArgs {
    /// Offline session-log post-mortem: read a captured session log
    /// (`diagnostics/session-latest.jsonl`, or the wasm "Download log" dump -
    /// same NDJSON format) and print an agent-facing report (header, `[Verdict]`,
    /// `[Event Tallies]`, `[Timeline]`, `[Loading Gate]`, `[Metric Trends]`,
    /// `[Invariant Violations]`), then exit. Narrow the analysis with the
    /// `--subsystem` / `--category` / `--severity` / `--since` / `--until`
    /// filters. A no-render analysis alongside `--road-dump`. Native-only.
    #[arg(long)]
    analyze_session: Option<String>,
    /// Offline before/after diff: read two captured session logs (A = baseline,
    /// B = candidate) and print a delta report (verdict / loading-gate timings /
    /// metric peaks / invariant fires) so an agent can confirm a fix in run B
    /// improved on the baseline A, then exit. `--diff-sessions <a> <b>`. A
    /// no-render analysis; runs after `--analyze-session`. Native-only.
    #[arg(long, num_args = 2, value_names = ["A", "B"])]
    diff_sessions: Option<Vec<String>>,
    /// `--analyze-session` filter: restrict the analysis sections to one
    /// subsystem (`loading`|`network`|`offload`|`runtime`|`session`). The header
    /// (session identity) is always shown in full.
    #[arg(long)]
    subsystem: Option<String>,
    /// `--analyze-session` filter: restrict to one event category
    /// (`lifecycle`|`fetch`|`generation`|`audio`|`peer`|… - see docs/diagnostics.md).
    #[arg(long)]
    category: Option<String>,
    /// `--analyze-session` filter: restrict to events at or above this severity
    /// (`trace`|`info`|`warn`|`error`|`critical`).
    #[arg(long)]
    severity: Option<String>,
    /// `--analyze-session` filter: restrict to events at or after this
    /// session-relative time (seconds).
    #[arg(long)]
    since: Option<f64>,
    /// `--analyze-session` filter: restrict to events at or before this
    /// session-relative time (seconds).
    #[arg(long)]
    until: Option<f64>,
}

// How a `--prim` is bent, cut and hollowed.
#[derive(clap::Args)]
struct TortureArgs {
    /// Torture/cut overrides for a `--prim` subject (for testing the prim
    /// system). `--shear x,z` · `--twist rad` · `--taper x,z` ·
    /// `--taperbottom x,z` · `--bulge x,z` · `--pathcut a,b` ·
    /// `--profilecut a,b` · `--hollow h`.
    #[arg(long)]
    shear: Option<String>,
    #[arg(long)]
    twist: Option<f32>,
    #[arg(long)]
    taper: Option<String>,
    #[arg(long)]
    taperbottom: Option<String>,
    #[arg(long)]
    bulge: Option<String>,
    #[arg(long)]
    pathcut: Option<String>,
    #[arg(long)]
    profilecut: Option<String>,
    #[arg(long)]
    hollow: Option<f32>,
}

// Where the camera stands, and through what lens it looks.
#[derive(clap::Args)]
struct CameraArgs {
    /// Camera elevation in degrees above the subject's centre. The sheet
    /// cameras' default orbit sits low (roughly 13°), which is the right
    /// eye-line for judging a facade or a silhouette but cannot see into
    /// anything open-topped - a brazier, a well, a crate, a bowl. Pass e.g.
    /// `--elev 45` to look down into it. For `--world` the default is 28°,
    /// the login backdrop's aerial angle.
    #[arg(long)]
    elev: Option<f32>,
    /// Clip only: the elevation the camera ends the clip at (a dolly; default
    /// `--elev`).
    #[arg(long)]
    elev_end: Option<f32>,
    /// Single-camera shots: what the rig orbits - `origin` (the spawn square;
    /// the `--world` default), `landing` (the gateway forecourt), `shore`
    /// (the nearest beach), `walker` (follow the `--walker` body), `subject`
    /// (the framed bounds; the turntable default), or a point `x,z` on the
    /// ground / `x,y,z`.
    #[arg(long)]
    focus: Option<String>,
    /// Single-camera shots: camera distance from the focus in metres
    /// (default: 150 for `--world`, the framed distance otherwise).
    #[arg(long)]
    dist: Option<f32>,
    /// Clip only: the distance the camera ends the clip at (a dolly; default
    /// `--dist`).
    #[arg(long)]
    dist_end: Option<f32>,
    /// Single-camera shots: metres above the focus point the camera looks at
    /// (default: 8 for a world point, 1 for the walker, 0 for a subject).
    #[arg(long)]
    lift: Option<f32>,
    /// Single-camera shots: camera yaw in degrees at the start (180 is the
    /// sheet cameras' "front"). For `--focus walker` it is measured from
    /// directly behind the body, so 0 follows it and 150 sees its face.
    #[arg(long)]
    yaw: Option<f32>,
    /// Clip only: degrees the yaw turns over the clip (default: 360 for a
    /// turntable, 30 for a world, 0 when following the walker).
    #[arg(long)]
    sweep: Option<f32>,
    /// Turntables: divide the auto-framed distance - 1.5 sits a third closer
    /// than the sheet cameras' fit, which is conservative (it fits the
    /// bounding sphere) and leaves a wide building small in a 16:9 frame.
    /// An explicit `--dist` is absolute and ignores this.
    #[arg(long, default_value_t = 1.0)]
    zoom: f32,
    /// Single-camera shots: stand the camera at `x,z` (a person's eye height,
    /// 1.6 m, over the ground there) or `x,y,z` and turn it to the focus,
    /// instead of orbiting the focus (#1546) - a spectator's shot of a car
    /// going by. `--dist`, `--elev`, `--yaw` and `--sweep` then mean nothing.
    #[arg(long)]
    eye: Option<String>,
    /// With `--eye`: where the camera has slid to by the clip's last frame,
    /// in a straight line - a dolly or a crane move.
    #[arg(long, requires = "eye")]
    eye_end: Option<String>,
    /// For a followed body (`--focus walker` or `--focus driver`): the yaw
    /// is the world's, not measured from behind the body, so the camera keeps
    /// its side as the body turns - a tracking shot rather than a chase
    /// (#1546).
    #[arg(long)]
    yaw_world: bool,
    /// For a followed body: seconds of a camera operator's lag - the camera
    /// eases toward the body's position and heading with this time
    /// constant, so a landing's bounce is not a shake (default 0, rigid).
    #[arg(long, default_value_t = 0.0)]
    follow_lag: f32,
    /// For a followed body (`--focus walker` or `--focus driver`): look out
    /// of its own eyes, as the game's first-person view does (#1745) - a
    /// person's at their rig's eye line, a car's at its nose, turning with
    /// it - with the body out of its own picture and its shadow still on the
    /// ground. `--yaw` then turns the head that many degrees to the left of
    /// straight ahead and `--elev` lowers it that many degrees (both default
    /// 0, within the game's own limits); distance, sweep and `--eye` mean
    /// nothing.
    #[arg(long)]
    first_person: bool,
    /// `--world`: the camera's vertical field of view in degrees, for a shot
    /// on another lens than the game's (Bevy's 45 degrees) - a long lens
    /// that flattens a jump's run-up, a wide one inside the action (#1546).
    #[arg(long)]
    fov: Option<f32>,
    /// `--world`: draw through the game's orthographic camera (#1603) - the
    /// lens a player who chose it sees, framing at the look-at point what
    /// the game's lens frames from where the camera stands.
    #[arg(long, requires = "world", conflicts_with = "fov")]
    ortho: bool,
    /// `--world`: how the world camera smooths its edges (#1669) - `msaa`,
    /// native's 4x, the WebGPU build's and the default; `fxaa`, the WebGL2
    /// build's since #1669; or `off`, the web build before it. Only the edges
    /// change: an `fxaa` shot keeps the depth prepass and the four shadow
    /// cascades the WebGL2 build goes without.
    #[arg(long, requires = "world", value_parser = parse_edge_smoothing)]
    edge_smoothing: Option<crate::camera::EdgeSmoothing>,
}

// What is measured or told of a world, and what is not a picture of it.
#[derive(clap::Args)]
struct ReportArgs {
    /// The arrival survey (#1768): for each procedural seed of `A..B` (or
    /// one seed), what a visitor sees on arriving through the game's own
    /// arrival camera - the hour and the key light against the view, the
    /// weather, the landing's slope, how far the landmark stands and how
    /// much of its height is in the frame and in sight, and the trees, rocks
    /// and buildings in the first 40 m of the view - then a summary. Berlin
    /// squares are skipped. The instrument the seeded-world overhaul (#1767)
    /// is judged on; see `first_view.rs`. A no-render mode.
    #[arg(long, value_name = "SEED|A..B")]
    first_view: Option<String>,
    /// Draw the arrival frame of each procedural seed of `A..B` (or one) -
    /// `--world N --focus arrival`, this binary run once a frame - and lay
    /// the frames out as one contact sheet at `--out` (default
    /// `/tmp/avatar-render/album.png`), each tile marked with its seed, the
    /// frames kept beside it (#1768). `--hour`, `--weather`, `--effects` and
    /// `--grass` pass through to every frame. At most 48 frames.
    #[arg(long, value_name = "SEED|A..B", conflicts_with = "world")]
    album: Option<String>,
    /// With `--album`: how many frames are drawn at once, 1 to 4.
    #[arg(long, default_value_t = 2, requires = "album")]
    album_jobs: usize,
    /// Draw the Catalogue's small pictures and pack them into this folder, a
    /// file a shelf (#2081): `--catalogue-pictures assets/catalogue`, the
    /// release's one command for them. Every thing, avatar and world is drawn
    /// by this binary in a process of its own; the drawings are kept at
    /// `--out` (default `/tmp/avatar-render/catalogue-pictures`). See
    /// `pictures.rs`.
    #[arg(long, value_name = "DIR", conflicts_with = "world")]
    catalogue_pictures: Option<String>,
    /// With `--catalogue-pictures`: how many are drawn at once, 1 to 6.
    #[arg(long, default_value_t = 3, requires = "catalogue_pictures")]
    picture_jobs: usize,
    /// With `--catalogue-pictures`: draw only what has no drawing kept from a
    /// run before, then pack everything.
    #[arg(long, requires = "catalogue_pictures")]
    picture_missing: bool,
    /// With `--catalogue-pictures`: draw the Berlin worlds too, whose ground
    /// is fetched over the network.
    #[arg(long, requires = "catalogue_pictures")]
    picture_berlin: bool,
    /// With `--catalogue-pictures`: a packed picture's side in pixels.
    #[arg(long, default_value_t = 160, requires = "catalogue_pictures")]
    picture_cell: u32,
    /// With `--catalogue-pictures`: how well the pictures are packed, 0 to
    /// 100. Whole worlds never get less than 85.
    #[arg(long, default_value_t = 70, requires = "catalogue_pictures")]
    picture_quality: u8,
    /// With `--world`: print the world's ground as numbers and exit, without
    /// rendering (#1449) - heights over the map, the water line and the share
    /// of the map it floods, the landing, where every placement stands, and
    /// at each `--at` point its height, slope, downhill way and the `place
    /// --yaw` that lays a long thing along the contour. Reads `--world-record`
    /// when given, as a render does. `--plan PATH` also draws the ground from
    /// above with all of it on.
    #[arg(long, requires = "world")]
    terrain_report: bool,
    /// With `--world`: print what the world costs to draw, in triangles,
    /// and exit without rendering (#1471). One JSON object: the totals
    /// (the placements, the terrain's ground mesh, and both), what is not
    /// counted, each placed generator's triangles for one copy times its
    /// copies, and each placement's cost - 1 copy for an absolute, a grid's
    /// cells, the instances a scatter's sampler actually places - both
    /// lists dearest first, a row a line. Reads `--world-record` when
    /// given, as a render does. See `triangles.rs`.
    #[arg(long, requires = "world", conflicts_with = "terrain_report")]
    triangle_report: bool,
    /// With `--world`: name every part of a placed generator that floats,
    /// and exit without rendering (#1477). One JSON object, a row a line:
    /// each floating part by its JSON pointer into the record, its class -
    /// `a`, free of its generator (it touches nothing the generator stands
    /// by), or `b`, over falling ground (it rests on the generator's ground
    /// plane, and where the game stands an absolute placement the real
    /// ground under it is lower) - the gap in metres and where it is. A
    /// shape grammar's terminals are parts (#1508), each also named by
    /// `terminal`, and a placement with a grammar seed of its own is checked
    /// as that seed draws them (`seed`). Reads `--world-record` when given,
    /// as a render does. See `floating/mod.rs`.
    #[arg(long, requires = "world", conflicts_with_all = ["terrain_report", "triangle_report"])]
    floating_report: bool,
    /// With `--world`: bake the world's ambient bed - the room's
    /// `ambient_audio` recipe - into this WAV file and exit without
    /// rendering (#1519). The bytes are the game's own bake (mono 16-bit
    /// PCM); one JSON line gives its rate, its length and `loop_start_s`,
    /// where the loop the game plays starts - a visitor hears the file from
    /// there on, repeated. Reads `--world-record` when given, as a render
    /// does. A bed that is silent, a referenced clip or unknown to this
    /// build writes nothing and exits 2. See `ambient_wav.rs`.
    #[arg(
        long,
        value_name = "PATH",
        requires = "world",
        conflicts_with_all = ["terrain_report", "triangle_report", "floating_report"]
    )]
    ambient_wav: Option<String>,
    /// With `--world`: write what a visitor hears where they land to this
    /// stereo WAV file and exit without rendering: the ambient bed and every
    /// placed thing that sounds, each at its place, its distance and its
    /// moment on the game's own clock. One JSON line lists the sounds: how
    /// far off each is, how much of it arrives, how loud and long it is and
    /// what its bake took. Reads `--world-record` when given, as a render
    /// does. See `heard_wav.rs`, which also says what it leaves out.
    #[arg(
        long,
        value_name = "PATH",
        requires = "world",
        conflicts_with_all = ["terrain_report", "triangle_report", "floating_report", "ambient_wav"]
    )]
    heard_wav: Option<String>,
    /// With `--heard-wav`: how long the file is, in seconds.
    #[arg(
        long,
        value_name = "SECS",
        requires = "heard_wav",
        default_value_t = 90.0
    )]
    heard_secs: f32,
    /// With `--heard-wav`: the moment it begins, in seconds since 1970 began.
    /// What is heard follows from it, so the same moment gives the same file.
    #[arg(
        long,
        value_name = "UNIX_SECS",
        requires = "heard_wav",
        default_value_t = 1.75e9
    )]
    heard_from: f64,
    /// With `--heard-wav`: stand this many metres on from the landing, the
    /// way it looks.
    #[arg(
        long,
        value_name = "METRES",
        requires = "heard_wav",
        default_value_t = 0.0
    )]
    heard_ahead: f32,
    /// With `--terrain-report`: a point to read, `X,Z` in world metres;
    /// repeat for more. A negative X needs the `=`: `--at=-18.6,22`.
    #[arg(long, value_name = "X,Z", requires = "terrain_report")]
    at: Vec<String>,
    /// With `--terrain-report`: a footprint radius in metres - each point
    /// also says what a thing that wide rests on there (the highest ground
    /// under it) and how far the ground falls away beneath it.
    #[arg(long, value_name = "METRES", requires = "terrain_report")]
    footprint: Option<f32>,
    /// With `--terrain-report`: draw the plan view to this PNG - the ground
    /// from above, +X right and +Z down, the water, a grid, the landing, the
    /// placements by index and the `--at` points. `--focus X,Z` centres it
    /// and `--span` sets how much it covers.
    #[arg(long, value_name = "PATH", requires = "terrain_report")]
    plan: Option<String>,
    /// With `--plan`: how many metres the plan spans (default the whole map).
    #[arg(long, value_name = "METRES", requires = "plan")]
    span: Option<f32>,
    /// With `--terrain-report`: scan the record's terrain recipe under other
    /// seeds instead - `N` for seeds 0..N or `A..B` - printing each seed's
    /// heights, flooded share and landing ground; `--plan PATH` draws a
    /// contact sheet of their plans, one tile a seed (#1449).
    #[arg(long, value_name = "N|A..B", requires = "terrain_report")]
    seed_scan: Option<String>,
}

/// `--edge-smoothing`'s three words.
fn parse_edge_smoothing(word: &str) -> Result<crate::camera::EdgeSmoothing, String> {
    use crate::camera::EdgeSmoothing;
    match word.to_lowercase().as_str() {
        "msaa" => Ok(EdgeSmoothing::Msaa),
        "fxaa" => Ok(EdgeSmoothing::Fxaa),
        "off" => Ok(EdgeSmoothing::Off),
        other => Err(format!("{other:?} is not msaa, fxaa or off")),
    }
}

/// `--hour`'s value: a number of hours (#1677).
fn parse_hour(word: &str) -> Result<f32, String> {
    word.parse::<f32>()
        .ok()
        .filter(|hour| hour.is_finite())
        .ok_or_else(|| format!("{word:?} is not an hour, a number from 0 to 24"))
}

/// `--weather`'s value: a kind, and an intensity after a colon (#1678).
/// `--weather`'s value: a kind at an intensity, standing (#1678) - or the
/// world's own weather, standing at its heaviest (#1770).
#[derive(Clone, Copy, Debug, PartialEq)]
enum WeatherAsked {
    Kind(crate::pds::Weather),
    Own,
}

impl WeatherAsked {
    /// The weather `own` - the world's own weather - is drawn under:
    /// standing, at the intensity it comes at its heaviest; none for a
    /// world with none.
    fn for_world(self, own: Option<crate::pds::Weather>) -> Option<crate::pds::Weather> {
        match self {
            WeatherAsked::Kind(weather) => Some(weather),
            WeatherAsked::Own => own.map(|weather| crate::pds::Weather {
                spell_minutes: crate::pds::Fp(0.0),
                ..weather
            }),
        }
    }
}

fn parse_weather(word: &str) -> Result<WeatherAsked, String> {
    if word.trim().eq_ignore_ascii_case("own") {
        return Ok(WeatherAsked::Own);
    }
    parse_weather_kind(word).map(WeatherAsked::Kind)
}

fn parse_weather_kind(word: &str) -> Result<crate::pds::Weather, String> {
    let (kind, intensity) = word.split_once(':').unwrap_or((word, "1"));
    let kind = crate::pds::WeatherKind::ALL
        .into_iter()
        .find(|k| k.label().eq_ignore_ascii_case(kind.trim()))
        .ok_or_else(|| format!("{kind:?} is not overcast, rain, storm, snow, fog or dust"))?;
    let intensity = intensity
        .trim()
        .parse::<f32>()
        .ok()
        .filter(|i| (0.0..=1.0).contains(i))
        .ok_or_else(|| format!("{intensity:?} is not an intensity from 0 to 1"))?;
    Ok(crate::pds::Weather {
        kind,
        intensity: crate::pds::Weather::intensity_of(crate::pds::Fp(intensity)),
        ..crate::pds::Weather::default()
    })
}

/// `--flash`'s value: a light from 0 to 1 (#1684).
fn parse_flash(word: &str) -> Result<f32, String> {
    word.parse::<f32>()
        .ok()
        .filter(|light| (0.0..=1.0).contains(light))
        .ok_or_else(|| format!("{word:?} is not a flash's light, a number from 0 to 1"))
}

/// `--effects`'s three words, the Settings window's own.
fn parse_effects(word: &str) -> Result<crate::state::EffectsIntensity, String> {
    use crate::state::EffectsIntensity;
    [
        EffectsIntensity::Full,
        EffectsIntensity::Reduced,
        EffectsIntensity::Off,
    ]
    .into_iter()
    .find(|level| level.label().eq_ignore_ascii_case(word))
    .ok_or_else(|| format!("{word:?} is not full, reduced or off"))
}

/// `--grass`'s four words.
fn parse_grass(word: &str) -> Result<crate::grass::GrassQuality, String> {
    crate::grass::GrassQuality::ALL
        .into_iter()
        .find(|quality| quality.label().eq_ignore_ascii_case(word))
        .ok_or_else(|| format!("{word:?} is not off, low, medium or high"))
}

/// CLI entry point (called by the `render` bin).
pub fn run() {
    let args = Args::parse();

    // `--family-seeds <fam>`: print the first N seeds mapping to a chassis
    // family and exit - a survey aid, never renders.
    if let Some(fam) = &args.seeds.family_seeds {
        print_family_seeds(fam, args.seeds.family_count, args.seeds.craft.as_deref());
        return;
    }

    // `--theme-seeds <theme|all>`: print room seeds by scene theme and exit.
    if let Some(theme) = &args.seeds.theme_seeds {
        print_theme_seeds(theme, args.seeds.theme_count);
        return;
    }

    // `--outfit <seed|did>`: print one avatar's resolved outfit and exit.
    if let Some(subject) = &args.outfit {
        print_outfit(subject);
        return;
    }

    // `--settlement-drop <seeds>`: measure real footprint drops and exit.
    if let Some(seeds) = args.settlement_drop {
        print_settlement_drop(seeds);
        return;
    }

    // `--foundation-audit [all]`: print the plinth-depth audit and exit.
    if let Some(mode) = &args.foundation_audit {
        print_foundation_audit(mode);
        return;
    }

    // `--gateway-fit <slug|all>`: print the veil-fit report and exit.
    if let Some(slug) = &args.gateway_fit {
        print_gateway_fit(slug);
        return;
    }

    // `--road-dump <seed|did>`: print the room's road-graph diagnostics and
    // exit - a no-render topology/geometry-risk dump for the road-filtering work.
    // With `--world-record` it reads that record (#1558): a seeded room grows
    // no roads, so a real city is only in a saved record.
    if let Some(room) = &args.census.road_dump {
        dump_road_graph(
            room,
            args.look.world_record.as_deref().map(read_room_record),
        );
        return;
    }

    // `--room-census <n>`: print seeded rooms' analytic entity estimates and
    // exit - the #810 density survey, never renders.
    if let Some(n) = args.census.room_census {
        room_census(n);
        return;
    }

    // `--scatter-census <n>`: replay the real sampling loop over seeded rooms
    // and print placement yield + arrangement - the #912 naturalness survey.
    if let Some(n) = args.census.scatter_census {
        scatter_census(n);
        return;
    }

    // `--scatter-plot <seed>`: write the plan-view PNG that shows what the
    // census's clustering number means.
    if let Some(room) = &args.census.scatter_plot {
        scatter_plot(
            room,
            std::path::Path::new(args.out.as_deref().unwrap_or("scatter-plot.png")),
        );
        return;
    }

    // `--triangle-report`: print what a world's placements cost to draw
    // and exit - never renders (#1471).
    if args.report.triangle_report {
        let world = args.look.world.as_deref().expect("clap requires --world");
        triangles::print_triangle_report(&world_did(world), &report_record(&args));
        return;
    }

    // `--floating-report`: name every part of a world that floats and exit
    // - never renders (#1477).
    if args.report.floating_report {
        let world = args.look.world.as_deref().expect("clap requires --world");
        floating::print_floating_report(world, &report_record(&args));
        return;
    }

    // `--ambient-wav`: bake a world's ambient bed to a WAV file and exit -
    // never renders (#1519).
    if let Some(path) = &args.report.ambient_wav {
        ambient_wav::print_ambient_wav(&report_record(&args), path);
        return;
    }

    // `--heard-wav`: mix what a visitor hears at the landing and exit.
    if let Some(path) = &args.report.heard_wav {
        let report = &args.report;
        heard_wav::print_heard_wav(
            &report_record(&args),
            path,
            report.heard_secs,
            report.heard_from,
            report.heard_ahead,
        );
        return;
    }

    // `--terrain-report`: print a world's ground as numbers (and draw its
    // plan view) and exit - the region-design tool, never renders (#1449).
    if args.report.terrain_report {
        print_terrain_report(&args);
        return;
    }

    // `--describe <seed|did|a..b>`: print what a seeded room is before any
    // render app stands up.
    if let Some(what) = &args.describe {
        describe_rooms(what);
        return;
    }

    // `--first-view <seed|a..b>`: the arrival survey - never renders (#1768).
    if let Some(what) = &args.report.first_view {
        first_view::print_first_view(what);
        return;
    }

    // `--album <seed|a..b>`: the arrival frames as one contact sheet, each
    // drawn by this binary in a process of its own (#1768).
    if let Some(seeds) = &args.report.album {
        first_view::album(&first_view::AlbumRequest {
            seeds,
            out: std::path::PathBuf::from(
                args.out
                    .clone()
                    .unwrap_or_else(|| format!("{OUT_DIR}/album.png")),
            ),
            jobs: args.report.album_jobs,
            pass: first_view::passthrough(std::env::args().skip(1)),
        });
        return;
    }

    // `--catalogue-pictures <dir>`: the Catalogue's pictures, a file a shelf,
    // each drawn by this binary in a process of its own (#2081).
    if let Some(dir) = &args.report.catalogue_pictures {
        pictures::draw_and_pack(&pictures::PicturesRequest {
            dir: dir.into(),
            drawings: std::path::PathBuf::from(
                args.out
                    .clone()
                    .unwrap_or_else(|| format!("{OUT_DIR}/catalogue-pictures")),
            ),
            jobs: args.report.picture_jobs,
            cell: args.report.picture_cell.clamp(16, 256),
            quality: args.report.picture_quality.min(100),
            missing_only: args.report.picture_missing,
            berlin: args.report.picture_berlin,
        });
        return;
    }

    // `--stitch <dir,dir,...>`: PNG frame directories → one GIF and exit.
    if let Some(dirs) = &args.stitch {
        let dirs: Vec<String> = dirs.split(',').map(|d| d.trim().to_string()).collect();
        let out = args
            .out
            .clone()
            .unwrap_or_else(|| format!("{OUT_DIR}/stitch.gif"));
        if let Err(e) = gif::stitch(
            &dirs,
            &out,
            rig::delay_cs(args.fps),
            args.dither,
            args.crossfade,
        ) {
            eprintln!("--stitch failed: {e}");
            std::process::exit(1);
        }
        return;
    }

    // `--analyze-session <path>`: read a captured NDJSON session log, replay the
    // anomaly rules over it, and print an agent-facing post-mortem - a no-render
    // analysis, the offline counterpart to the live diagnostic engine.
    if let Some(path) = &args.session.analyze_session {
        analyze_session(&args, path);
        return;
    }

    // `--diff-sessions <a> <b>`: read two captured logs and print a before/after
    // delta report - the fix-validation counterpart to `--analyze-session`.
    if let Some(pair) = &args.session.diff_sessions {
        diff_sessions(&pair[0], &pair[1]);
        return;
    }

    // `--street-check`: hold a street building, or a draft of its rules, to
    // the street conventions and exit (#1598).
    if args.street.street_check {
        let slug = args
            .catalogue
            .as_deref()
            .unwrap_or_else(|| panic!("--street-check needs --catalogue <street slug>"));
        let clean = street::street_check(
            slug,
            args.street.street_fit.as_deref(),
            args.street.street_rules.as_deref(),
        );
        std::process::exit(if clean { 0 } else { 1 });
    }

    // `--figures`: the avatar window's own pictures, by its own studio (#2121).
    if let Some(said) = &args.figures {
        let recipes = figures::read(said).unwrap_or_else(|e| panic!("--figures {e}"));
        if args.dump {
            figures::dump(&recipes);
            return;
        }
        let out = args
            .out
            .clone()
            .unwrap_or_else(|| format!("{OUT_DIR}/figures.png"));
        figures::draw(recipes, args.figures_large, out);
        return;
    }

    // `--catalogue-sizes [words]`: grow every entry a catalogue search finds
    // in one app with no renderer, print their boxes as JSON and exit (#1466).
    if let Some(words) = &args.catalogue_sizes {
        sizes::print_catalogue_sizes(words);
        return;
    }

    // `--dump`: serialize the subject's generator to stdout (a valid
    // `--generator` seed) and exit before standing up the render app. Supports
    // a catalogue slug, a primitive tag (with the `--cut`/`--hollow`/…
    // overrides applied, #663), or an avatar seed/DID so any of them can
    // drive the fast no-recompile geometry loop.
    if args.dump {
        let g = if let Some(slug) = args.catalogue.as_deref() {
            street::catalogue_generator(
                slug,
                args.street.street_fit.as_deref(),
                args.street.street_rules.as_deref(),
                args.street.street_seed,
            )
        } else if let Some(tag) = args.prim.as_deref() {
            // Same construction as resolve_subject's --prim arm, so the
            // dumped JSON is exactly what a render of the same flags spawns.
            let mut kind =
                primitive_for_tag(tag).unwrap_or_else(|| panic!("unknown primitive tag {tag:?}"));
            apply_prim_overrides(&mut kind, &args);
            Generator::from_kind(kind)
        } else if let Some(avatar) = args.avatar.as_deref() {
            let body = match avatar.parse::<u64>() {
                Ok(seed) => build_in_livery(seed, args.livery).0,
                Err(_) => build_for_did_in_livery(avatar, args.livery).0,
            };
            generator_body(body, avatar)
        } else if args.look.world.is_some() {
            println!(
                "{}",
                serde_json::to_string_pretty(&report_record(&args)).expect("a record serialises")
            );
            return;
        } else {
            panic!(
                "--dump requires --catalogue <slug>, --prim <tag>, --avatar <seed|did> or \
                 --world (--room/--generator subjects are file records - dump not supported)"
            );
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&g).expect("generator serialize")
        );
        return;
    }

    let Resolved {
        mut subject,
        label,
        ride,
    } = resolve_subject(&args);
    // `--rigged` / `--walker-avatar` (#1482): the file's body is built now,
    // before any app stands up, so a body the engine cannot build is said in
    // a second rather than after a minute of world compile.
    let file_body = build_file_body(&args, &mut subject);
    let (subject, label) = match &args.ages {
        Some(ages) => age_sweep(subject, &label, ages),
        None => (subject, label),
    };
    let frames = args.frames.max(1);
    let is_world = matches!(subject, Subject::World(_));
    let is_lineup = matches!(subject, Subject::Lineup(_));
    // Which subjects there is one camera to move along a rig: everything a
    // clip can be made of.
    let one_camera_subject = is_world
        || matches!(subject, Subject::Single(_) | Subject::Room(_))
        || (is_lineup && args.play_view);
    assert!(
        frames == 1 || one_camera_subject,
        "--frames needs a single-camera subject (--world, a --play-view line-up, or a \
         --generator/--prim/--catalogue/--avatar/--room turntable); --terrain, --wear, \
         --rigged and --ages sheets have no one camera to move"
    );
    assert!(
        !args.play_view || matches!(subject, Subject::Single(_) | Subject::Lineup(_)),
        "--play-view frames a subject at the chase camera's range; --world, --terrain, \
         --room, --wear and --rigged are not subjects it can stand on a ground plane"
    );
    assert!(
        args.ride_height.is_none() || args.play_view,
        "--ride-height only means anything under --play-view, which is the mode that \
         stands a subject on the ground"
    );
    let rig = build_rig(&args, is_world);
    assert!(
        !args.camera.first_person || matches!(rig.focus, Focus::Walker | Focus::Driver),
        "--first-person looks out of a followed body's eyes: give --focus walker or \
         --focus driver"
    );
    let walker =
        (!args.walk.walker.is_empty() || args.walk.walker_avatar.is_some()).then(|| WalkerSpec {
            recipes: world::read_walkers(&args.walk.walker)
                .unwrap_or_else(|e| panic!("--walker: {e}")),
            avatar: args.walk.walker_avatar.clone(),
            pace: args.walk.walker_pace,
            from: args.walk.walk_from.as_deref().map(parse_xz),
            to: args.walk.walk_to.as_deref().map(parse_xz),
            wear: args
                .walk
                .walker_wear
                .as_deref()
                .map(|w| w.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_default(),
            lead: args.walk.walker_lead,
            outfits: args
                .walk
                .walker_outfit
                .iter()
                .map(|o| parse_outfit(o).unwrap_or_else(|e| panic!("{e}")))
                .collect(),
            spread: args.walk.walker_spread,
            face: args.walk.walker_face.to_radians(),
            first_person: rig.eyes_on(Focus::Walker),
            ramp: args.walk.walker_ramp,
            level: args.walk.walker_level,
        });
    assert!(
        walker.is_none() || is_world,
        "--walker and --walker-avatar need --world: the body walks the compiled terrain"
    );
    // `--driver` (#1546): the car, read and checked before anything is built.
    let driven =
        args.drive.driver.as_deref().map(|said| {
            driver::read_driver(said).unwrap_or_else(|e| panic!("--driver {said:?}: {e}"))
        });
    let driver = driven.as_ref().map(|driven| driver::DriverSpec {
        record: driven.record.clone(),
        from: args.drive.drive_from.as_deref().map(parse_xz),
        bearing: args.drive.drive_bearing,
        keys: if args.drive.drive_keys.is_empty() {
            // No keys: the car is set down and stands - a portrait.
            Vec::new()
        } else {
            driver::parse_drive_keys(&args.drive.drive_keys).unwrap_or_else(|e| panic!("{e}"))
        },
        lead: args.drive.drive_lead,
        log: args.drive.drive_log.clone(),
        first_person: rig.eyes_on(Focus::Driver),
    });
    if let Some(driver) = &driver {
        driver::can_be_driven(&driver.record.locomotion, &driver.keys)
            .unwrap_or_else(|e| panic!("--drive-keys: {e}"));
    }
    let driver_body = driven
        .filter(|driven| driven.record.body.rigged_ref().is_some())
        .map(|driven| {
            let said = args.drive.driver.as_deref().unwrap_or("?");
            rigged::build_or_exit("--driver", said, &driven)
        });
    assert!(
        driver.is_none() || !args.edit.editor,
        "--driver and --editor: the editor's host brings physics of its own; film the car \
         without the editor"
    );
    assert!(
        args.time_scale.is_finite() && args.time_scale > 0.0,
        "--time-scale {} is not a positive number",
        args.time_scale
    );
    assert!(
        args.drive.drive_lead >= 0.0,
        "--drive-lead {} is not a number of seconds",
        args.drive.drive_lead
    );
    let single_camera = is_world || frames > 1 || args.play_view;
    let frame = if args.play_view {
        PLAY_FRAME
    } else {
        DEFAULT_FRAME
    };
    let tile = if single_camera {
        (
            (args.width.unwrap_or(frame.0) / 64).max(1) * 64,
            args.height.unwrap_or(frame.1).max(1),
        )
    } else {
        let side = (args.size / 64).max(1) * 64;
        (side, side)
    };
    // `--play-view`: one ride height per line-up slot - the derived one where
    // the subject had a locomotion record to read, and `--ride-height` where
    // it did not (or where it is being overridden). The frame is the one
    // actually rendered, rounding included, because the pixels-per-metre the
    // log reports is read off it.
    let play = args.play_view.then(|| {
        let slots = match &subject {
            Subject::Lineup(v) => v.len(),
            _ => 1,
        };
        let mut derived = ride;
        derived.resize(slots, None);
        PlayView {
            ride: resolve_rides(&derived, args.ride_height.as_deref()),
            frame: tile,
        }
    });
    let ext = if frames > 1 { "gif" } else { "png" };
    let out = args
        .out
        .clone()
        .unwrap_or_else(|| format!("{OUT_DIR}/{label}.{ext}"));
    assert!(args.fps > 0.0, "--fps must be positive");

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            // Pipelines compile on the render thread, as the daemon's do
            // (`lib.rs`), rather than on the async compute pool (#1999).
            // No capture waits for a pipeline: a scene that settles at once
            // - a bare room with a walker in it - was shot 0.35 s after the
            // body spawned, its skin not drawn and its hair and shirt flat
            // fog-coloured silhouettes, and the tool then tore the device
            // down under the compiles still in flight and died in the
            // NVIDIA shader compiler at exit. Compiled where it is queued,
            // a pipeline whose shader has loaded is there before the frame
            // that first asks for it is drawn, so a warm-up frame shows
            // what the capture will. (One whose shader file is still
            // loading is queued again the next frame, as it always was;
            // the warm-up frames outlast that.)
            .set(bevy::render::RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            // Nothing drawn here is heard, so no sound device is opened: one
            // that went away mid-drawing wrote the same stream error until
            // the log was half a gigabyte (#2072).
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
    // The clips' store without the plugin that plays them: the compile bakes
    // a construct's voice into it, as in the game.
    .init_asset::<bevy::audio::AudioSource>();
    // Resources + texture/material plugins the real spawn path reads.
    crate::world_builder::register_headless_spawn(&mut app);
    // A sheet stands in no world, so in no world's wind: in a calm, every
    // part that turns to face the wind or sways in it (#1604) shows as
    // authored - the windmill's wheel to the hero camera, a flag where its
    // maker hung it - and foliage holds still. A `--world` takes its room's
    // own wind from the record, as the game does.
    if !is_world {
        app.insert_resource(crate::wind::VegetationWind {
            dir: Vec2::ZERO,
            speed: 0.0,
            storm: 0.0,
        });
    }
    // `--terrain` (#994) drives the game's own terrain pipeline; everything it
    // needs beyond the spawn path lives here so the other modes pay nothing.
    if let Subject::Terrain { record, .. } = &subject {
        crate::terrain::register_headless_terrain(&mut app);
        app.init_resource::<crate::state::LocalSettings>()
            .init_resource::<crate::diagnostics::MetricsRegistry>()
            .insert_resource(crate::state::LiveRoomRecord((**record).clone()));
        // The capture signal is `terrain::SplatApplied`. Waiting a fixed
        // number of frames instead would race an async heightmap and four
        // texture bakes, and the frame it would catch is the flat placeholder
        // colour the material wears until the splat pass resolves - a render
        // that looks like a finished one and shows no ground texture at all.
    }
    // `--world`: the whole game pipeline, and the walker's spec.
    assert!(
        !args.edit.editor || is_world,
        "--editor needs --world: the editor edits a compiled world"
    );
    assert!(
        args.edit.editor
            || (args.edit.editor_tab.is_none()
                && args.edit.editor_select.is_none()
                && args.edit.editor_ui_scale.is_none()
                && args.edit.editor_theme.is_none()
                && args.edit.editor_drafts.is_none()
                && args.edit.editor_journal.is_none()
                && args.edit.editor_window.is_empty()
                && args.edit.editor_script.is_none()
                && !args.walk.editor_avatar),
        "--editor-tab, --editor-select, --editor-ui-scale, --editor-theme, --editor-drafts, \
         --editor-journal, --editor-window, --editor-script and --editor-avatar need --editor"
    );
    assert!(
        !args.walk.editor_avatar || args.edit.editor_tab.is_none(),
        "--editor-avatar opens the AVATAR editor; --editor-tab names a World Editor tab"
    );
    assert!(
        args.downscale == 1
            || (single_camera
                && args.downscale > 1
                && tile.0.is_multiple_of(args.downscale)
                && tile.1.is_multiple_of(args.downscale)),
        "--downscale {} needs a single-camera shot whose --width and --height divide by it \
         (got {}×{})",
        args.downscale,
        tile.0,
        tile.1
    );
    assert!(
        args.look.bench.is_none() || frames == 1,
        "--bench measures before a still: leave --frames at 1"
    );
    if args.look.bench.is_some() {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    if let Subject::World(spec) = &subject {
        world::register(&mut app, spec, walker);
        if let Some(quality) = args.look.grass {
            app.world_mut()
                .resource_mut::<crate::state::LocalSettings>()
                .grass_quality = Some(quality);
        }
        if let Some(mirrors) = &args.look.water_mirror {
            app.world_mut()
                .resource_mut::<crate::state::LocalSettings>()
                .water_mirror = Some(mirrors == "on");
        }
        if let Some(level) = args.look.effects {
            app.world_mut()
                .resource_mut::<crate::state::LocalSettings>()
                .effects_intensity = level;
        }
        if let Some(hour) = args.look.hour {
            app.world_mut()
                .resource_mut::<crate::state::LiveRoomRecord>()
                .0
                .environment
                .time_of_day = Some(held_at(hour));
        }
        if let Some(asked) = args.look.weather {
            let mut live = app
                .world_mut()
                .resource_mut::<crate::state::LiveRoomRecord>();
            let env = &mut live.0.environment;
            env.weather = asked.for_world(env.weather);
        }
        // A still's flash is held, 0 unless asked: the clock's strikes
        // would make a storm's sheet a matter of when it was taken.
        app.insert_resource(crate::weather::lightning::FlashOverride(
            args.look.flash.unwrap_or(0.0),
        ));
        if let Some(path) = &args.look.cover_map {
            app.insert_resource(cover::CoverMapOut(path.into()))
                .add_systems(
                    Update,
                    cover::write_cover_map.run_if(
                        resource_exists::<cover::CoverMapOut>
                            .and_then(resource_exists::<crate::ground_cover::GroundCover>),
                    ),
                );
        }
        if let Some(driver) = &driver {
            driver::register(&mut app, driver.clone(), driver_body);
        }
        // `--editor` (#1353): the game's own editing surfaces over it.
        if args.edit.editor {
            let opening = editor::EditorOpening {
                tab: args
                    .edit
                    .editor_tab
                    .as_deref()
                    .map(editor::parse_tab)
                    .transpose()
                    .unwrap_or_else(|e| panic!("{e}"))
                    .unwrap_or_default(),
                select: args.edit.editor_select.clone(),
                ui_scale: args.edit.editor_ui_scale,
                theme: args
                    .edit
                    .editor_theme
                    .as_deref()
                    .map(editor::parse_theme)
                    .transpose()
                    .unwrap_or_else(|e| panic!("{e}"))
                    .unwrap_or_default(),
                drafts: args.edit.editor_drafts.clone(),
                journal: args.edit.editor_journal.clone(),
                windows: args
                    .edit
                    .editor_window
                    .iter()
                    .map(|w| editor::parse_window(w).unwrap_or_else(|e| panic!("{e}")))
                    .collect(),
                avatar: args.walk.editor_avatar,
            };
            let script = args.edit.editor_script.as_deref().map(|path| {
                let source = std::fs::read_to_string(path)
                    .unwrap_or_else(|e| panic!("--editor-script {path:?}: {e}"));
                let script = editor::script::EditorScript::parse(&source)
                    .unwrap_or_else(|e| panic!("--editor-script {path:?}: {e}"));
                assert!(
                    frames > 1 || script.start == script.steps.len(),
                    "--editor-script {path:?}: a still captures one frame, so every step \
                     belongs before `start`"
                );
                script
            });
            editor::register(&mut app, &spec.record, &spec.did, opening, script);
        }
        // **A walker rests on the world's colliders as the game's chassis
        // does** (#1833): its body's lying capsule cast down onto them sets it
        // down and says whether it rests on the terrain alone or on a
        // structure (#1834), and rays read what stands within its reach -
        // the game's own
        // `Underfoot`, over avian's collider trees. So walking runs avian as a
        // drive or the editor already does, unless one of them brought it.
        // Those who live in a world go about on what is built there (#2160): the same
        // colliders. And the daylight under its roofs is felt by rays among them
        // (#2174), so every world has them.
        if !app.is_plugin_added::<avian3d::prelude::PhysicsSchedulePlugin>() {
            app.add_plugins(crate::player::GamePhysics);
        }
        if let Some(way) = args.walk.walk_path.as_deref() {
            app.insert_resource(
                game_camera::GameCamera::new(
                    way,
                    args.walk.game_camera.as_deref(),
                    args.walk.game_camera_turns,
                    args.walk.game_camera_log.as_deref(),
                )
                .unwrap_or_else(|e| panic!("{e}")),
            );
        }
    }
    // Rigged bodies for `--wear` (#1088), `--walker` and `--rigged` (#1482): the engine's
    // spawn/pose/drive plugin (stateless, no game dependencies) and the
    // one-shot dressing system that parents worn props once the joints exist.
    app.add_plugins(bevy_symbios_avatar::AvatarPlugin);
    if matches!(subject, Subject::World(_)) {
        crate::life::register(&mut app);
        let mut living = app.world_mut().resource_mut::<crate::life::Living>();
        living.everybody = true;
        living.moment = args.look.moment;
        app.add_systems(Last, say_who_lives_here);
    }
    // The game's hair switch, so a `--walker` still is what the player sees at
    // that distance rather than what the adapter's default would show (#1358).
    // After the plugin, which `init_resource`s its own; `--hair-switch`
    // overrides it, which is how the two candidate switches were compared.
    app.insert_resource(bevy_symbios_avatar::HairLod {
        switch: args
            .walk
            .hair_switch
            .unwrap_or(crate::config::camera::HAIR_SWITCH),
        margin: crate::config::camera::HAIR_MARGIN,
    });
    app.add_systems(Update, headless::dress_wear_bodies);
    if let Some(body) = file_body {
        app.insert_resource(rigged::FileBody::new(body));
    }
    if let Some(cast) = cast::build_or_exit(&args.walk.cast) {
        app.add_message::<crate::player::emote::EmoteRequest>();
        app.insert_resource(cast).add_systems(
            Update,
            (
                cast::spawn.run_if(resource_exists::<headless::ClipTiming>),
                cast::act
                    .after(world::step_walkers)
                    .before(AvatarSystems::Animate),
            ),
        );
    }
    let [br, bg, bb] = args
        .backdrop
        .as_deref()
        .map(|b| parse_hex_colour(b).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or(DEFAULT_BACKDROP);
    // As the game does: a world-space particle draws on its emitter's layers
    // (#1748), so a `--first-person` body's trail is out of its picture.
    crate::world_builder::particles::register_layer_follow(&mut app);
    // A fire burns in every picture (#2096). The atmosphere above brings its
    // flames to a world alone; without this a brazier by itself stands cold,
    // and so did its picture in the Catalogue.
    if !app
        .world()
        .contains_resource::<crate::world_builder::particles::fire::FireBooks>()
    {
        crate::world_builder::particles::fire::register(&mut app);
    }
    app.insert_resource(ClearColor(Color::srgb_u8(br, bg, bb)))
        .insert_resource(RenderJob {
            subject,
            play,
            out,
            tile,
            elev: args.camera.elev,
            floor: args.floor,
            rig,
            frames,
            bench: args.look.bench.unwrap_or(0),
            fps: args.fps,
            keep_frames: args.keep_frames,
            dither: args.dither,
            downscale: args.downscale,
            // Long enough for a driven car to settle and drive its lead-in
            // at full speed before the first frame.
            warmup: driver.as_ref().map_or(WARMUP, |d| {
                WARMUP.max((d.warmup_secs() * args.fps).ceil() as u32)
            }),
            clip_step: args.time_scale / args.fps,
            fov: args.camera.fov,
            ortho: args.camera.ortho,
            edge_smoothing: args
                .camera
                .edge_smoothing
                .unwrap_or(crate::camera::EdgeSmoothing::Msaa),
        })
        .insert_resource(Clock {
            step: 1.0 / args.fps,
            run: true,
            once: false,
            stepped: false,
            elapsed: 0.0,
        })
        .init_resource::<Capture>()
        // The hand-driven clock (see `headless`): `Time<Virtual>` is
        // paused, and `tick_clock` advances it right after Bevy's own time
        // system has published the paused (zero-delta) frame.
        .add_systems(Startup, (setup, headless::pause_virtual_time))
        .add_systems(First, headless::tick_clock.after(TimeSystems))
        // The walker moves, then the camera follows it, and both land before
        // the avatar plugin poses the body for this frame.
        .add_systems(
            Update,
            (
                world::step_walkers,
                game_camera::walk.run_if(resource_exists::<game_camera::GameCamera>),
                drive,
                game_camera::look.run_if(resource_exists::<game_camera::GameCamera>),
            )
                .chain()
                .before(AvatarSystems::Animate),
        )
        .add_systems(
            Update,
            world::spawn_walker.run_if(
                resource_exists::<WalkerSpec>.and_then(resource_exists::<headless::ClipTiming>),
            ),
        )
        // Particle emitters spawn through the shared dispatch arm, but the
        // systems that make them *emit* are registered by `WorldBuilderPlugin`
        // behind `in_state(AppState::InGame)` - a state the render app never
        // enters. Without these an FX-bearing prop renders as its bare
        // geometry, which is exactly the detail an FX review needs to see.
        // The particle integrator reads avian's gravity vector and takes a
        // `SpatialQuery`, and the render app runs no physics plugin to
        // supply either. An empty collider tree is the honest state here -
        // catalogue FX all run with `collide_colliders: false`, so nothing
        // queries it.
        .insert_resource(avian3d::prelude::Gravity::default())
        .init_resource::<avian3d::collider_tree::ColliderTrees>()
        .add_systems(
            Update,
            (
                crate::world_builder::particles::update_emitter_motion,
                crate::world_builder::particles::tick_emitter_spawn,
                crate::world_builder::particles::tick_particles,
            )
                .chain(),
        )
        .add_systems(Update, headless::bench_sample.after(drive))
        .add_observer(headless::on_capture)
        .run();
}

/// The body `--rigged` or `--walker-avatar` names, built as the game builds
/// it, with what it wears said aloud - or, for a body the engine cannot
/// build, why, and exit. `--rigged`'s head close-ups learn where the head is
/// here, and its full-body views the box it stands in. `--walker-avatar` is
/// read only for a world, the one subject it walks in.
fn build_file_body(args: &Args, subject: &mut Subject) -> Option<rigged::RiggedBuilt> {
    if let Subject::Rigged { avatar, framing } = subject {
        let path = args.rigged.as_deref().unwrap_or("?");
        let mut built = rigged::build_or_exit("--rigged", path, avatar);
        *framing = Some(built.studio_framing());
        built.held = args
            .rigged_gesture
            .as_deref()
            .and_then(|gesture| rigged::held_pose(&built.avatar.rig, gesture));
        return Some(built);
    }
    let path = args.walk.walker_avatar.as_deref()?;
    if !matches!(subject, Subject::World(_)) {
        return None;
    }
    let avatar = rigged::read_or_exit("--walker-avatar", path);
    Some(rigged::build_or_exit("--walker-avatar", path, &avatar))
}

/// The camera rig from the `--focus` / `--dist` / `--elev` / `--yaw` /
/// `--sweep` / `--lift` flags, with the mode's defaults filled in: a world
/// orbits its spawn from 150 m at 28° and drifts 30° over a clip; a
/// turntable orbits its subject at the framed distance and turns once;
/// following the walker holds the angle.
fn build_rig(args: &Args, is_world: bool) -> CameraRig {
    let focus = match &args.camera.focus {
        Some(f) => Focus::parse(f).unwrap_or_else(|e| panic!("{e}")),
        None if is_world => Focus::Origin,
        None => Focus::Subject,
    };
    // In the eyes the game's head starts level and straight ahead, and a
    // right-drag pitches it between the first-person limits.
    let first_person = args.camera.first_person.then(|| rig::HeadTurn {
        yaw: args.camera.yaw.unwrap_or(0.0).to_radians(),
        pitch: args.camera.elev.unwrap_or(0.0).to_radians().clamp(
            crate::config::camera::FIRST_PERSON_PITCH_LOWER_LIMIT,
            crate::basis::view::PITCH_UPPER_LIMIT,
        ),
    });
    // `--play-view` leaves distance and elevation unset so the framing can
    // hand the rig the game's own pair (`rig::PLAY_DIST` / `play_elev_deg`),
    // and holds the angle: it is a shot of a craft standing still at the
    // range the player sees it, not a turntable.
    if args.play_view {
        return CameraRig {
            focus,
            lift: args.camera.lift.unwrap_or(0.0),
            dist: args
                .camera
                .dist
                .map(|d| (d, args.camera.dist_end.unwrap_or(d))),
            elev: args
                .camera
                .elev
                .map(|e| (e, args.camera.elev_end.unwrap_or(e))),
            // The sheet's own three-quarter angle, not its head-on "front":
            // a craft seen straight on shows neither its sheer nor its
            // length, which between them are most of what is being judged,
            // and the studio sun is on this side.
            yaw: args.camera.yaw.unwrap_or(ANGLES[1]),
            sweep: args.camera.sweep.unwrap_or(0.0),
            zoom: args.camera.zoom.max(0.01),
            eye: eye_pair(args),
            yaw_world: args.camera.yaw_world,
            follow_lag: args.camera.follow_lag.max(0.0),
            first_person,
        };
    }
    // A vista focus (the spawn, the landing, the settlement) looks at the
    // built-up band, 8 m up; a point on the ground and the walker are
    // deliberate ground-level shots, and a subject is framed on its centre.
    let lift = args.camera.lift.unwrap_or(match focus {
        Focus::Walker | Focus::Driver | Focus::Point { .. } => 1.0,
        Focus::Subject => 0.0,
        _ if is_world => 8.0,
        _ => 0.0,
    });
    let dist = args
        .camera
        .dist
        .map(|d| (d, args.camera.dist_end.unwrap_or(d)))
        .or(is_world.then_some((150.0, 150.0)));
    let elev = args
        .camera
        .elev
        .map(|e| (e, args.camera.elev_end.unwrap_or(e)))
        .or(is_world.then_some((28.0, 28.0)));
    let yaw = args.camera.yaw.unwrap_or(match focus {
        Focus::Walker | Focus::Driver => 30.0,
        _ if is_world => 0.0,
        _ => 180.0,
    });
    // A vista drifts; a deliberate shot (the walker, a named point) holds.
    let sweep = args.camera.sweep.unwrap_or(match focus {
        Focus::Walker | Focus::Driver | Focus::Point { .. } => 0.0,
        _ if is_world => 30.0,
        _ => 360.0,
    });
    CameraRig {
        focus,
        lift,
        dist,
        elev,
        yaw,
        sweep,
        zoom: args.camera.zoom.max(0.01),
        eye: eye_pair(args),
        yaw_world: args.camera.yaw_world,
        follow_lag: args.camera.follow_lag.max(0.0),
        first_person,
    }
}

/// `--eye` and `--eye-end` as the rig takes them: the camera's start and
/// end, the start held when there is no end.
fn eye_pair(args: &Args) -> Option<(rig::Eye, rig::Eye)> {
    let from = rig::Eye::parse(args.camera.eye.as_deref()?).unwrap_or_else(|e| panic!("{e}"));
    let to = args
        .camera
        .eye_end
        .as_deref()
        .map(|end| rig::Eye::parse(end).unwrap_or_else(|e| panic!("{e}")))
        .unwrap_or(from);
    Some((from, to))
}

/// The studio clear colour behind a single subject: the blue-grey the tool
/// has always used, as `--backdrop` would spell it (`#8592b3`).
const DEFAULT_BACKDROP: [u8; 3] = [0x85, 0x92, 0xb3];

/// Parse `--backdrop`: `#rrggbb` or `rrggbb`.
fn parse_hex_colour(s: &str) -> Result<[u8; 3], String> {
    let hex = s.trim().trim_start_matches('#');
    let bad = || format!("--backdrop {s:?}: expected a hex colour, #rrggbb or rrggbb");
    if hex.len() != 6 {
        return Err(bad());
    }
    let channel = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad());
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

/// Parse `--walker-outfit`: the top's and the trousers' colours as hex
/// sRGB, then optionally the sleeve's and the leg's lengths in `0..=1`.
fn parse_outfit(s: &str) -> Result<world::WalkerOutfit, String> {
    let bad = || {
        format!(
            "--walker-outfit {s:?}: expected #top,#trousers[,sleeve,leg] - two hex \
             colours, then optionally two lengths in 0..1"
        )
    };
    let parts: Vec<&str> = s.split(',').map(str::trim).collect();
    let colour = |part: &str| -> Result<[f32; 3], String> {
        let bytes = parse_hex_colour(part).map_err(|_| bad())?;
        Ok(bytes.map(|byte| f32::from(byte) / 255.0))
    };
    let length = |part: &str| -> Result<f32, String> {
        part.parse::<f32>()
            .ok()
            .filter(|length| (0.0..=1.0).contains(length))
            .ok_or_else(bad)
    };
    match parts.as_slice() {
        [top, trousers] => Ok(world::WalkerOutfit {
            top: colour(top)?,
            trousers: colour(trousers)?,
            lengths: None,
        }),
        [top, trousers, sleeve, leg] => Ok(world::WalkerOutfit {
            top: colour(top)?,
            trousers: colour(trousers)?,
            lengths: Some((length(sleeve)?, length(leg)?)),
        }),
        _ => Err(bad()),
    }
}

/// Where each play-view slot's origin goes: the height derived from the
/// subject's own locomotion record, overridden by `--ride-height`.
///
/// One bare value in the spec sets every slot (and a bare `auto` derives
/// every slot, which is what passing nothing already does); a comma list
/// sets them one for one, with `auto` (or an empty entry) leaving a slot's
/// derived height alone. The list has to match the line-up exactly - a short list would
/// silently leave the last subject standing somewhere nobody asked for, and
/// the whole point of the view is that nothing in it is accidental.
fn resolve_rides(derived: &[Option<f32>], spec: Option<&str>) -> Vec<Ride> {
    let told = |entry: &str| {
        entry
            .parse::<f32>()
            .unwrap_or_else(|e| panic!("--ride-height {entry:?}: {e}"))
    };
    let auto = |h: Option<f32>| h.map_or(Ride::Bounds, Ride::Derived);
    let Some(spec) = spec else {
        return derived.iter().copied().map(auto).collect();
    };
    let entries: Vec<&str> = spec.split(',').map(str::trim).collect();
    if let [only] = entries.as_slice() {
        // A single `auto` is "derive every slot", which is what passing no
        // flag at all already means; a single number sets them all.
        return match *only {
            "auto" | "" => derived.iter().copied().map(auto).collect(),
            v => {
                let h = told(v);
                derived.iter().map(|_| Ride::Told(h)).collect()
            }
        };
    }
    assert_eq!(
        entries.len(),
        derived.len(),
        "--ride-height {spec:?}: {} values for {} line-up slot(s) - pass one value for \
         every slot, `auto` for the ones that keep their derived height, or a single \
         value for all of them",
        entries.len(),
        derived.len()
    );
    derived
        .iter()
        .zip(entries)
        .map(|(&h, entry)| match entry {
            "auto" | "" => auto(h),
            v => Ride::Told(told(v)),
        })
        .collect()
}

/// `--geo-square`: put a Berlin source on `record`, then sanitise it.
fn with_geo_square(mut record: RoomRecord, square: Option<&str>) -> RoomRecord {
    if let Some(square) = square {
        record.geo_source = Some(crate::pds::GeoSource::berlin(parse_geo_square(square)));
        record.sanitize();
        let source = record
            .geo_source
            .as_ref()
            .expect("a Berlin source survives sanitising");
        eprintln!(
            "geodata: region built from Berlin E {} N {} side {} m",
            source.min_e, source.min_n, source.size_m
        );
    }
    record
}

/// Parse an `E,N,SIZE` square: whole metres.
fn parse_geo_square(s: &str) -> geodata::GeoSquare {
    let v: Vec<i64> = s
        .split(',')
        .map(|p| {
            p.trim()
                .parse::<i64>()
                .unwrap_or_else(|e| panic!("bad E,N,SIZE component {p:?}: {e}"))
        })
        .collect();
    match v.as_slice() {
        [e, n, size] => geodata::GeoSquare {
            min_e: i32::try_from(*e).unwrap_or_else(|_| panic!("easting {e} is out of range")),
            min_n: i32::try_from(*n).unwrap_or_else(|_| panic!("northing {n} is out of range")),
            size_m: u32::try_from(*size).unwrap_or_else(|_| panic!("side {size} is out of range")),
        },
        _ => panic!("expected E,N,SIZE - got {s:?}"),
    }
}

/// Parse an `x,z` ground point.
fn parse_xz(s: &str) -> [f32; 2] {
    let v: Vec<f32> = s
        .split(',')
        .map(|p| {
            p.trim()
                .parse::<f32>()
                .unwrap_or_else(|e| panic!("bad x,z component {p:?}: {e}"))
        })
        .collect();
    match v.as_slice() {
        [x, z] => [*x, *z],
        _ => panic!("expected x,z - got {s:?}"),
    }
}

/// What a subject resolved to: the thing to draw, the filename label, and -
/// for `--play-view` - where the game rests each line-up slot's origin above
/// flat ground.
struct Resolved {
    subject: Subject,
    label: String,
    /// One entry per line-up slot (one for a single subject). `None` means
    /// there is no locomotion record to read a ride height off, so the play
    /// view stands that slot on its own drawn bounds.
    ride: Vec<Option<f32>>,
}

impl Resolved {
    /// A subject with no ride height to derive - everything but an avatar.
    fn plain(subject: Subject, label: String) -> Self {
        Self {
            subject,
            label,
            ride: vec![None],
        }
    }
}

/// One line-up slot's tree, its derived ride height and its label.
struct Slot {
    generator: Generator,
    ride: Option<f32>,
    label: String,
}

/// A `--generator` file (or a `--lineup` entry that is one) as its record
/// keeps it (#1486), naming each place it is not drawn as written: the world
/// sanitises a record's generators and says nothing, so the sheet says it.
fn read_generator_saying(path: &str, kept_as: generator_file::KeptAs) -> Generator {
    let kept = generator_file::read_generator(path, kept_as);
    if !kept.notes.is_empty() {
        println!(
            "generator {path}: {} place(s) are not drawn as written - {} keeps it this way \
             (`{}` answers a key it does not read as ignored_at, the rest as adjusted_at):",
            kept.places,
            kept_as.record(),
            kept_as.set_command()
        );
        for line in &kept.notes {
            println!("    {line}");
        }
    }
    kept.generator
}

/// Resolve a `--lineup` entry: a `u64` seed or a DID resolves to that seeded
/// avatar through [`seeded_slot`], and a path to a readable file is a
/// `--generator` JSON, which carries no locomotion record at all and so has
/// no ride height to derive (`--ride-height` is how a prototype is told).
///
/// A seed is tried first, then a file, then a DID. Something that *looks*
/// like a path - it has a separator or a `.json` tail - but is not readable
/// is an error rather than a DID, because the alternative is a confusing
/// "no such DID" for a mistyped filename.
fn lineup_slot(spec: &str, livery: Option<usize>) -> Slot {
    if spec.parse::<u64>().is_err() {
        let path = std::path::Path::new(spec);
        if path.is_file() {
            // a lineup stands prototypes beside the seeded fleet: bodies
            let generator = read_generator_saying(spec, generator_file::KeptAs::Body);
            let label = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("generator")
                .to_string();
            return Slot {
                generator,
                ride: None,
                label: format!("gen-{label}"),
            };
        }
        assert!(
            !(spec.contains(['/', '\\']) || spec.ends_with(".json")),
            "--lineup {spec:?}: looks like a file path, but nothing readable is there"
        );
    }
    seeded_slot(spec, livery)
}

/// A seeded avatar - `u64` seed or DID - as a line-up slot, with the ride
/// height read off the locomotion the same build produced. Vehicle seeds
/// only: a rigged humanoid is refused by [`generator_body`], which is why
/// `--reference-figure` exists.
fn seeded_slot(spec: &str, livery: Option<usize>) -> Slot {
    let (body, loco, label) = match spec.parse::<u64>() {
        Ok(seed) => {
            let (body, loco) = build_in_livery(seed, livery);
            (body, loco, format!("seed-{seed}"))
        }
        Err(_) => {
            let (body, loco) = build_for_did_in_livery(spec, livery);
            (body, loco, spec.replace([':', '/'], "_"))
        }
    };
    Slot {
        generator: generator_body(body, spec),
        ride: crate::vehicles::ground_ride_height(&loco),
        label,
    }
}

/// Build the subject + a filename label from the CLI args.
///
/// Precedence: `--lineup` → `--generator` → `--rigged` → `--world` →
/// `--terrain` → `--room` → `--prim` → `--wear` → `--catalogue` → `--avatar`
/// → seed 7.
/// Pinned by `tests::the_subject_precedence_is_the_one_the_docs_claim`,
/// because this order is stated in four places and three of them had drifted
/// (#1162).
/// `--terrain-report`: the world `--world` names (or the record in
/// `--world-record`), read as numbers - and drawn from above with `--plan`.
fn print_terrain_report(args: &Args) {
    let record = report_record(args);
    let points = args
        .report
        .at
        .iter()
        .map(|raw| terrain_report::parse_xz(raw));
    let at = match points.collect::<Result<Vec<_>, _>>() {
        Ok(at) => at,
        Err(e) => {
            eprintln!("--at: {e}");
            std::process::exit(2);
        }
    };
    let focus = match args.camera.focus.as_deref().map(terrain_report::parse_xz) {
        Some(Err(e)) => {
            eprintln!("--focus: {e} (a plan is centred on a point)");
            std::process::exit(2);
        }
        focus => focus.and_then(Result::ok),
    };
    let seed_scan = match args
        .report
        .seed_scan
        .as_deref()
        .map(terrain_report::parse_seed_range)
    {
        Some(Err(e)) => {
            eprintln!("--seed-scan: {e}");
            std::process::exit(2);
        }
        scan => scan.and_then(Result::ok),
    };
    let report = terrain_report::terrain_report(&terrain_report::Request {
        record,
        at,
        footprint: args.report.footprint,
        plan: args.report.plan.as_deref().map(std::path::Path::new),
        focus,
        span: args.report.span,
        seed_scan,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("a report serialises")
    );
}

/// The record a no-render world report reads: the one in `--world-record`,
/// or else the world `--world` names, seeded.
fn report_record(args: &Args) -> RoomRecord {
    let world = args.look.world.as_deref().expect("clap requires --world");
    let record = match &args.look.world_record {
        Some(path) => read_room_record(path),
        None => seeded_world(world),
    };
    with_geo_square(record, args.look.geo_square.as_deref())
}

/// The DID a `--world` names: a seed `N` is the room the world mode renders
/// for it, `did:render:N`; anything else is a DID already. The report grows
/// a road network's lots under it (the room's scene picks the buildings), so
/// it must be the one the world mode grows them under (#1554).
fn world_did(world: &str) -> String {
    match seed_and_recipe(world) {
        Some((seed, _)) => format!("did:render:{seed}"),
        None => world.to_string(),
    }
}

/// The seed a world is named by, and the lines of its recipe that are said
/// with it: `151`, `151:land=tables,place=camp`.
fn seed_and_recipe(world: &str) -> Option<(u64, Option<&str>)> {
    let (seed, lines) = match world.split_once(':') {
        Some((seed, lines)) => (seed, Some(lines)),
        None => (world, None),
    };
    Some((seed.parse().ok()?, lines))
}

/// The unsaved world `--world`, `--room` or `--terrain` names: a seed's, a
/// recipe's ([`seed_and_recipe`]), or an account's.
fn seeded_world(world: &str) -> RoomRecord {
    let did = world_did(world);
    match seed_and_recipe(world) {
        Some((seed, None)) => crate::worlds::build_room(seed, &did),
        Some((seed, Some(lines))) => {
            let recipe = crate::seeded::Recipe::for_seed(seed)
                .with(lines)
                .unwrap_or_else(|error| panic!("--world {world}: {error}"));
            overlands_worlds::room::build::build_room_of(recipe, &did).0
        }
        None => crate::worlds::build_room_for_did(world),
    }
}

/// `--hour`: a day that stands still at `hour`.
fn held_at(hour: f32) -> crate::pds::TimeOfDay {
    crate::pds::TimeOfDay {
        hour: crate::pds::TimeOfDay::clock_hour(hour),
        day_minutes: crate::pds::Fp(0.0),
    }
}

/// `--world-record`: a room record read from its wire-form JSON, sanitised
/// as the game sanitises a record it fetches.
fn read_room_record(path: &str) -> RoomRecord {
    let json =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read room record {path:?}: {e}"));
    let mut record: RoomRecord =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("parse room record {path:?}: {e}"));
    record.sanitize();
    record
}

fn resolve_subject(args: &Args) -> Resolved {
    if let Some(entries) = &args.lineup {
        let slots: Vec<Slot> = entries
            .split(',')
            .map(|e| lineup_slot(e.trim(), args.livery))
            .chain(args.reference_figure.then(|| Slot {
                generator: figure::reference_figure(),
                ride: None,
                label: format!("figure-{:.2}m", figure::HEIGHT),
            }))
            .collect();
        assert!(!slots.is_empty(), "--lineup needs at least one subject");
        println!(
            "line-up, left→right: {}",
            slots
                .iter()
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>()
                .join(" | ")
        );
        let label = format!("lineup-{}", slots.len());
        let ride = slots.iter().map(|s| s.ride).collect();
        return Resolved {
            subject: Subject::Lineup(slots.into_iter().map(|s| s.generator).collect()),
            label,
            ride,
        };
    }
    if let Some(path) = &args.generator {
        let kept_as = if args.body {
            generator_file::KeptAs::Body
        } else {
            generator_file::KeptAs::Room
        };
        let generator = read_generator_saying(path, kept_as);
        let label = std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("generator")
            .to_string();
        return Resolved::plain(Subject::Single(Box::new(generator)), format!("gen-{label}"));
    }
    if let Some(path) = &args.rigged {
        if let Some(why) = rigged_refusal(args) {
            eprintln!("--rigged {path}: {why}");
            std::process::exit(2);
        }
        let avatar = rigged::read_or_exit("--rigged", path);
        let label = std::path::Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("avatar")
            .to_string();
        return Resolved::plain(
            Subject::Rigged {
                avatar: Box::new(avatar),
                framing: None,
            },
            format!("rigged-{label}"),
        );
    }
    if let Some(world) = &args.look.world {
        let did = world_did(world);
        let record = match &args.look.world_record {
            Some(path) => read_room_record(path),
            None => seeded_world(world),
        };
        let record = with_geo_square(record, args.look.geo_square.as_deref());
        let label = format!("world-{}", world.replace([':', '/'], "_"));
        return Resolved::plain(
            Subject::World(Box::new(WorldSpec {
                record,
                did,
                beyond: args.look.beyond.as_deref().map(|path| {
                    let mut beyond = read_room_record(path);
                    let env = &mut beyond.environment;
                    if let Some(hour) = args.look.hour {
                        env.time_of_day = Some(held_at(hour));
                    }
                    if let Some(asked) = args.look.weather {
                        env.weather = asked.for_world(env.weather);
                    }
                    beyond
                }),
            })),
            label,
        );
    }
    if let Some(terrain) = &args.terrain {
        let record = seeded_world(terrain);
        let label = format!(
            "terrain-{}-{:.0}m",
            terrain.replace([':', '/'], "_"),
            args.view
        );
        return Resolved::plain(
            Subject::Terrain {
                record: Box::new(record),
                view_m: args.view.max(10.0),
            },
            label,
        );
    }
    if let Some(room) = &args.room {
        let record = seeded_world(room);
        let label = format!("room-{}", room.replace([':', '/'], "_"));
        return Resolved::plain(Subject::Room(Box::new(record)), label);
    }
    if let Some(tag) = &args.prim {
        let mut kind =
            primitive_for_tag(tag).unwrap_or_else(|| panic!("unknown primitive tag {tag:?}"));
        apply_prim_overrides(&mut kind, args);
        return Resolved::plain(
            Subject::Single(Box::new(Generator::from_kind(kind))),
            format!("prim-{}", tag.to_lowercase()),
        );
    }
    if let Some(slug) = &args.wear {
        let entry = crate::catalogue::by_slug(slug)
            .unwrap_or_else(|| panic!("--wear {slug:?}: no catalogue entry with that slug"));
        let socket = match &args.wear_socket {
            Some(name) => symbios_avatar::Socket::from_name(name)
                .unwrap_or_else(|| panic!("--wear-socket {name:?}: not an engine socket name")),
            None => entry.wear_socket().unwrap_or_else(|| {
                panic!(
                    "--wear {slug:?}: entry is not wearable (no wear_socket()) - \
                     pass --wear-socket to force one"
                )
            }),
        };
        assert!(args.wear_bodies > 0, "--wear-bodies must be at least 1");
        let seeds = (0..args.wear_bodies as u64).collect();
        return Resolved::plain(
            Subject::Wear {
                seeds,
                item: Box::new(entry.build("did:render:wear")),
                socket,
                fit: entry.wear_fit(),
            },
            format!("wear-{slug}-{}", socket.name()),
        );
    }
    if let Some(slug) = &args.catalogue {
        let entry = crate::catalogue::by_slug(slug)
            .unwrap_or_else(|| panic!("unknown catalogue slug {slug:?}"));
        let mut generator = street::catalogue_generator(
            slug,
            args.street.street_fit.as_deref(),
            args.street.street_rules.as_deref(),
            args.street.street_seed,
        );
        let mut label = format!("cat-{slug}");
        if let Some(fit) = &args.street.street_fit {
            label.push_str(&format!("-fit-{}", fit.replace(',', "x")));
        }
        if args.street.street_rules.is_some() {
            label.push_str("-draft");
        }
        if let Some(seed) = args.street.street_seed {
            label.push_str(&format!("-seed-{seed}"));
        }
        if let Some(variant) = &args.variant {
            if variant == "list" {
                println!("{slug} variants:");
                for v in entry.variants() {
                    println!("  {:<16} {}", v.name, v.label);
                }
                if entry.variants().is_empty() {
                    println!("  (none - this entry has no material re-skins)");
                }
                std::process::exit(0);
            }
            if let GeneratorKind::LSystem { materials, .. } = &mut generator.kind {
                crate::catalogue::apply_named(entry.variants(), variant, materials);
            }
            label.push_str(&format!("-{variant}"));
        }
        return Resolved::plain(Subject::Single(Box::new(generator)), label);
    }
    let avatar = args.avatar.clone().unwrap_or_else(|| "7".to_string());
    let slot = seeded_slot(&avatar, args.livery);
    // `--reference-figure` without `--lineup`: the subject plus the ruler is
    // a two-slot line-up, which is the same picture with fewer flags.
    if args.reference_figure {
        println!(
            "line-up, left→right: {} | figure-{:.2}m",
            slot.label,
            figure::HEIGHT
        );
        let label = format!("{}-figure", slot.label);
        return Resolved {
            subject: Subject::Lineup(vec![slot.generator, figure::reference_figure()]),
            label,
            ride: vec![slot.ride, None],
        };
    }
    Resolved {
        subject: Subject::Single(Box::new(slot.generator)),
        label: slot.label,
        ride: vec![slot.ride],
    }
}

/// What `--rigged` cannot be given with, and why (#1482) - said before its
/// file is read or its body built, and by name: `--rigged` outranks
/// `--world`, so a walker flag beside both would otherwise be refused as if
/// no `--world` had been given.
fn rigged_refusal(args: &Args) -> Option<&'static str> {
    if args.frames > 1 {
        return Some(
            "--frames: a --rigged sheet is seven fixed tiles, with no one camera to move; \
             for a clip, walk the body in its world with --world N --walker-avatar FILE",
        );
    }
    if args.play_view {
        return Some(
            "--play-view stands a generator subject at the chase camera's range; a rigged \
             body is seen at play range walking its world, --world N --walker-avatar FILE",
        );
    }
    if args.ages.is_some() {
        return Some("--ages ages a generator's tree, and a rigged body has none");
    }
    if args.reference_figure {
        return Some(
            "--reference-figure: the full-body views already draw every body at one scale, \
             on a fixed stage 2.2 m tall whose size the sheet prints; to see the body beside \
             people and buildings, walk it in its world with --world N --walker-avatar FILE",
        );
    }
    if !args.walk.walker.is_empty() || args.walk.walker_avatar.is_some() {
        return Some(
            "--walker and --walker-avatar walk bodies in a --world, and --rigged draws a sheet \
             of its own, which outranks --world: drop --rigged to walk the file's body, \
             --world N --walker-avatar FILE",
        );
    }
    None
}

/// The generator tree behind a seeded avatar, or a clear refusal.
///
/// This tool draws `Generator` geometry through the real spawn path; a
/// rigged body (#1060 - every humanoid seed) is a skinned
/// `symbios-avatar` build with no tree to walk, so it is turned away by
/// name rather than rendered as an empty sheet. The sibling
/// `bevy_symbios_avatar` viewer is that body's instrument, and it has its
/// own `--shot` capture.
fn generator_body(body: AvatarBody, subject: &str) -> Generator {
    match body {
        AvatarBody::Generator(body) => body.visuals,
        _ => panic!(
            "avatar {subject:?} is a rigged body - this tool renders generator trees. \n\
             Vehicle seeds (boat / airship / skiff / helicopter) still render here; for a rigged \n\
             body use the bevy_symbios_avatar viewer's --shot capture."
        ),
    }
}

/// Expand a single-generator subject into the `--ages` lineup: one clone per
/// iteration count, ready for the grid contact sheet (rows top→bottom follow
/// the argument order). Panics on `--room` subjects and on generator trees
/// without an L-system node - an age sweep of those is meaningless.
fn age_sweep(subject: Subject, label: &str, ages: &str) -> (Subject, String) {
    let Subject::Single(base) = subject else {
        panic!(
            "--ages needs a single-generator subject \
             (--generator/--prim/--catalogue/--avatar); --room, --world, \
             --terrain, --wear and --rigged resolve to whole scenes or bodies \
             and have no single tree to age"
        );
    };
    let ages: Vec<u32> = ages
        .split(',')
        .map(|a| {
            a.trim()
                .parse::<u32>()
                .unwrap_or_else(|e| panic!("bad --ages entry {a:?}: {e}"))
        })
        .collect();
    assert!(
        !ages.is_empty(),
        "--ages needs at least one iteration count"
    );
    let variants: Vec<Generator> = ages
        .iter()
        .map(|&n| {
            let mut g = (*base).clone();
            assert!(
                override_lsystem_iterations(&mut g, n),
                "--ages: subject has no L-system node to sweep"
            );
            g
        })
        .collect();
    println!("age sweep rows, top→bottom: {ages:?} iterations");
    (Subject::Lineup(variants), format!("{label}-ages"))
}

/// Set `iterations` on every L-system node in the tree; returns whether any
/// node was hit.
fn override_lsystem_iterations(g: &mut Generator, iterations: u32) -> bool {
    let mut hit = false;
    if let GeneratorKind::LSystem { iterations: it, .. } = &mut g.kind {
        *it = iterations;
        hit = true;
    }
    for child in &mut g.children {
        hit |= override_lsystem_iterations(child, iterations);
    }
    hit
}

/// Parse a `"a,b"` pair into `[f32; 2]` (missing components default to 0).
fn parse2(s: &str) -> [f32; 2] {
    let mut it = s.split(',').map(|x| x.trim().parse::<f32>().unwrap_or(0.0));
    [it.next().unwrap_or(0.0), it.next().unwrap_or(0.0)]
}

/// Apply the CLI torture/cut overrides to a `--prim` subject for testing.
fn apply_prim_overrides(kind: &mut GeneratorKind, args: &Args) {
    let Some(t) = kind.torture_mut() else {
        return;
    };
    if let Some(s) = &args.torture.shear {
        t.shear = Fp2(parse2(s));
    }
    if let Some(v) = args.torture.twist {
        t.twist = Fp(v);
    }
    if let Some(s) = &args.torture.taper {
        t.taper = Fp2(parse2(s));
    }
    if let Some(s) = &args.torture.taperbottom {
        t.taper_bottom = Fp2(parse2(s));
    }
    if let Some(s) = &args.torture.bulge {
        t.bulge = Fp2(parse2(s));
    }
    if let Some(s) = &args.torture.pathcut {
        t.path_cut = Fp2(parse2(s));
    }
    if let Some(s) = &args.torture.profilecut {
        t.profile_cut = Fp2(parse2(s));
    }
    if let Some(h) = args.torture.hollow {
        t.hollow = Fp(h);
    }
}

/// Resolve a primitive tag (case-insensitive) to a default kind. Wraps
/// [`GeneratorKind::default_primitive_for_tag`], which is title-cased.
fn primitive_for_tag(tag: &str) -> Option<GeneratorKind> {
    let mut chars = tag.chars();
    let titled: String = {
        let first = chars.next()?;
        first.to_uppercase().collect::<String>() + chars.as_str()
    };
    GeneratorKind::default_primitive_for_tag(&titled)
}

/// Says once who lives in the world and where each of them is (#2160), a few frames
/// after they all came: where to point `--focus`.
fn say_who_lives_here(world: &mut World, mut frames: Local<u32>) {
    let settled = world
        .get_resource::<crate::life::Living>()
        .is_some_and(crate::life::Living::is_settled);
    *frames = if settled { frames.saturating_add(1) } else { 0 };

    if *frames != 5 {
        return;
    }
    let all: Vec<String> = crate::life::who_is_where(world)
        .into_iter()
        .map(|(who, at)| format!("{who} {:.1},{:.1}", at.x, at.z))
        .collect();
    if !all.is_empty() {
        println!("lives here: {}", all.join("; "));
        let seats: Vec<String> = world
            .resource::<crate::life::seats::Seats>()
            .all()
            .iter()
            .map(|seat| format!("{:.1},{:.1}", seat.at.x, seat.at.z))
            .collect();
        println!("seats: {}", seats.join("; "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--weather own` draws a world under its own weather, standing at its
    /// heaviest, and a world with none under none; a named kind overrides
    /// whatever the world holds (#1770).
    #[test]
    fn a_world_is_drawn_under_its_own_weather_standing() {
        use crate::pds::{Fp, Weather, WeatherKind};
        let own = Weather {
            kind: WeatherKind::Snow,
            intensity: Fp(0.6),
            spell_minutes: Fp(23.5),
            share: Fp(0.2),
        };
        let asked = parse_weather(" Own ").unwrap();
        assert_eq!(
            asked.for_world(Some(own)),
            Some(Weather {
                spell_minutes: Fp(0.0),
                ..own
            })
        );
        assert_eq!(asked.for_world(None), None);
        let rain = parse_weather("rain:0.4").unwrap();
        let Some(drawn) = rain.for_world(Some(own)) else {
            panic!("a named kind is drawn");
        };
        assert_eq!(
            (drawn.kind, drawn.spell_minutes),
            (WeatherKind::Rain, Fp(0.0))
        );
        assert!(parse_weather("hail").is_err());
    }

    #[test]
    fn a_backdrop_is_a_hex_colour_with_or_without_the_hash() {
        assert_eq!(parse_hex_colour("#8592b3").unwrap(), DEFAULT_BACKDROP);
        assert_eq!(parse_hex_colour(" DCD6C8 ").unwrap(), [0xdc, 0xd6, 0xc8]);
        for bad in ["#fff", "8592b3ff", "#85g2b3", "grey"] {
            let err = parse_hex_colour(bad).unwrap_err();
            assert!(err.contains("--backdrop"), "{bad}: {err}");
        }
    }

    #[test]
    fn a_walker_outfit_is_two_hex_colours_and_optionally_two_lengths() {
        let plain = parse_outfit("#ff0000, 000080").unwrap();
        assert_eq!(plain.top, [1.0, 0.0, 0.0]);
        assert_eq!(plain.trousers, [0.0, 0.0, 128.0 / 255.0]);
        assert_eq!(plain.lengths, None);
        let cut = parse_outfit("#ff0000,#000080,0.3,1").unwrap();
        assert_eq!(cut.lengths, Some((0.3, 1.0)));
        for bad in [
            "#ff0000",
            "#ff0000,#000080,0.3",
            "#ff0000,#000080,0.3,1.5",
            "red,#000080",
            "0.6,0.45,0.1,0.25",
            "",
        ] {
            let err = parse_outfit(bad).unwrap_err();
            assert!(err.contains("--walker-outfit"), "{bad:?}: {err}");
        }
    }

    /// #1162. The subject precedence is stated in four places - this module's
    /// header, [`resolve_subject`]'s own doc, the `generator` arg doc and
    /// docs/building.md - and three of them omitted `--wear` from the day it
    /// shipped (#1088), so `--wear satchel --catalogue villa` did the thing
    /// the documentation said could not happen.
    ///
    /// This does not fail against the old behaviour, because the old
    /// behaviour was right and the prose was wrong. What it does is make the
    /// order a fact rather than a claim: reorder the chain and this fails by
    /// name, pointing at the four sentences that then need re-reading. A
    /// 0-warning doc gate cannot do that - it checks that links resolve, not
    /// that sentences are true.
    #[test]
    fn the_subject_precedence_is_the_one_the_docs_claim() {
        fn label_for(argv: &[&str]) -> String {
            let args = Args::parse_from(std::iter::once("render").chain(argv.iter().copied()));
            resolve_subject(&args).label
        }

        // A wearable to argue over, taken from the catalogue rather than
        // hardcoded, so retiring one entry does not silently gut this test.
        let worn = crate::catalogue::entries()
            .iter()
            .find(|e| e.wear_socket().is_some())
            .expect("the catalogue ships at least one wearable");
        let wear = worn.slug();

        assert!(
            label_for(&["--wear", wear]).starts_with("wear-"),
            "--wear alone renders the wear sheet"
        );
        // The loser has to be a real, reachable arm, or "wear wins" would be
        // true of a slug that resolves to nothing.
        assert_eq!(
            label_for(&["--catalogue", "villa"]),
            "cat-villa",
            "the catalogue arm this test outranks must itself resolve"
        );
        assert!(
            label_for(&["--wear", wear, "--catalogue", "villa"]).starts_with("wear-"),
            "--wear outranks --catalogue"
        );
        assert!(
            label_for(&["--prim", "cuboid", "--wear", wear]).starts_with("prim-"),
            "--prim outranks --wear"
        );
        assert!(
            label_for(&["--room", "3", "--prim", "cuboid", "--wear", wear]).starts_with("room-"),
            "--room outranks both"
        );
        // `--terrain` above `--room` (#994): the two take the same argument
        // and build the same record, and the one that renders the ground has
        // to be reachable when both are given.
        assert!(
            label_for(&["--terrain", "3", "--room", "3", "--prim", "cuboid"])
                .starts_with("terrain-"),
            "--terrain outranks --room"
        );
        assert_eq!(
            label_for(&["--terrain", "3", "--view", "250"]),
            "terrain-3-250m",
            "a terrain label carries its view distance, so two views do not \
             overwrite one file"
        );
        // `--world` above `--terrain`: same argument, same record, and the
        // one that compiles the whole room has to win when both are given.
        assert!(
            label_for(&["--world", "3", "--terrain", "3", "--room", "3"]).starts_with("world-"),
            "--world outranks --terrain"
        );
        // `--lineup` above everything (#1360): it is the only flag that
        // names several subjects, so a subject flag beside it is what the
        // line-up is being compared *against*, not a competing request.
        assert_eq!(
            label_for(&[
                "--lineup",
                "12,40,7",
                "--world",
                "3",
                "--catalogue",
                "villa"
            ]),
            "lineup-3",
            "--lineup outranks --world"
        );
        assert_eq!(
            label_for(&["--lineup", "12", "--reference-figure"]),
            "lineup-2",
            "--reference-figure joins the line-up as its last slot"
        );
        assert_eq!(
            label_for(&["--avatar", "40", "--reference-figure"]),
            "seed-40-figure",
            "--reference-figure alone makes a two-slot line-up of the subject and the ruler"
        );
        // `--rigged` (#1482) sits with the other file a builder wrote,
        // under `--generator` and over `--world`.
        let person = rigged::tests::document(&rigged::tests::person(3, Vec::new()));
        let dir = std::env::temp_dir().join(format!("rigged-precedence-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        let file = dir.join("reeve.json");
        std::fs::write(&file, person.to_string()).expect("written");
        let generator = dir.join("g.json");
        std::fs::write(
            &generator,
            serde_json::to_string(&figure::reference_figure()).expect("serialises"),
        )
        .expect("written");
        let (file, generator) = (
            file.to_str().expect("UTF-8"),
            generator.to_str().expect("UTF-8"),
        );
        assert_eq!(label_for(&["--rigged", file]), "rigged-reeve");
        assert_eq!(
            label_for(&["--rigged", file, "--world", "3", "--catalogue", "villa"]),
            "rigged-reeve",
            "--rigged outranks --world"
        );
        assert_eq!(
            label_for(&["--generator", generator, "--rigged", file]),
            "gen-g",
            "--generator outranks --rigged"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// #1482 (critic minors 7 and 8): what `--rigged` cannot be given with
    /// is refused by name before its file is read - a walker flag beside
    /// `--rigged` and `--world` is not told `--world` is missing - and
    /// `--rigged` alone, or under a subject that outranks it, is not.
    #[test]
    fn what_rigged_cannot_be_given_with_is_refused_by_name() {
        let args = |argv: &[&str]| {
            Args::parse_from(
                ["render", "--rigged", "reeve.json"]
                    .into_iter()
                    .chain(argv.iter().copied()),
            )
        };
        for (argv, names) in [
            (&["--frames", "12"][..], "--frames"),
            (&["--play-view"][..], "--play-view"),
            (&["--ages", "2,3"][..], "--ages"),
            (&["--reference-figure"][..], "--reference-figure"),
            (&["--world", "3", "--walker", "7"][..], "--walker"),
            (
                &["--world", "3", "--walker-avatar", "reeve.json"][..],
                "--walker-avatar",
            ),
        ] {
            let why = rigged_refusal(&args(argv)).unwrap_or_else(|| panic!("{argv:?} refused"));
            assert!(why.contains(names), "{argv:?}: {why}");
            assert!(
                !why.contains("need --world"),
                "{argv:?} is not told --world is missing: {why}"
            );
        }
        assert_eq!(rigged_refusal(&args(&[])), None);
        assert_eq!(
            rigged_refusal(&args(&["--frames", "1", "--size", "256"])),
            None
        );
    }

    /// #1360. `--play-view` is a preset, so the only thing worth pinning
    /// here is that it *is* one: the distance and elevation stay unset so
    /// the framing can hand over the game's own pair, and the shot holds its
    /// angle instead of turning like a turntable. The numbers themselves are
    /// pinned against `config::camera` in `rig`.
    /// `--world-record` compiles the record in the file instead of the
    /// seeded one (session 873): a world's new terrain, water and sky are
    /// tried from any angle before anyone sees them live. The file is read
    /// as a fetched record is - sanitised: a fog of 1 m comes back as the
    /// floor - and `--world` still names whose world it is.
    #[test]
    fn a_world_record_file_is_compiled_in_place_of_the_seeded_one() {
        use crate::pds::types::Fp;
        let mut edited = crate::worlds::build_room(3, "did:render:3");
        edited
            .generators
            .retain(|name, _| name.as_str() == "base_terrain");
        edited.environment.fog_visibility = Fp(1.0);
        let path = std::env::temp_dir().join(format!("world-record-{}.json", std::process::id()));
        std::fs::write(&path, serde_json::to_string(&edited).expect("serialises"))
            .expect("written");

        let args = Args::parse_from([
            "render",
            "--world",
            "3",
            "--world-record",
            path.to_str().expect("a UTF-8 path"),
        ]);
        let resolved = resolve_subject(&args);
        std::fs::remove_file(&path).ok();

        let Subject::World(spec) = resolved.subject else {
            panic!("--world is a world subject");
        };
        assert_eq!(spec.did, "did:render:3");
        assert_eq!(
            spec.record.generators.keys().collect::<Vec<_>>(),
            ["base_terrain"],
            "the file's generators, not the seeded world's"
        );
        assert_eq!(spec.record.environment.fog_visibility, Fp(10.0));
    }

    #[test]
    fn the_play_view_preset_leaves_the_game_numbers_to_the_framing() {
        let parse =
            |argv: &[&str]| Args::parse_from(std::iter::once("render").chain(argv.iter().copied()));
        let play = build_rig(&parse(&["--avatar", "40", "--play-view"]), false);
        assert_eq!(play.focus, Focus::Subject);
        assert_eq!(play.dist, None, "the framing supplies the game's distance");
        assert_eq!(play.elev, None, "and the game's pitch");
        assert_eq!(play.sweep, 0.0, "a play view holds its angle");
        assert_eq!(play.lift, 0.0, "the framing looks at the line-up's middle");
        assert_eq!(play.yaw, ANGLES[1], "the sheet's three-quarter angle");
        // ... and every one of them is still overridable, because the view
        // is also the most convenient studio the tool has.
        let nudged = build_rig(
            &parse(&[
                "--avatar",
                "40",
                "--play-view",
                "--yaw",
                "200",
                "--dist",
                "6",
            ]),
            false,
        );
        assert_eq!(nudged.yaw, 200.0);
        assert_eq!(nudged.dist, Some((6.0, 6.0)));
    }

    /// #1360. `--ride-height` over the derived heights: one value for all,
    /// a list one for one, `auto` to keep what was derived - and a list that
    /// does not match the line-up is refused rather than padded, because a
    /// padded one would stand the last subject somewhere nobody asked for.
    #[test]
    fn a_told_ride_height_overrides_a_derived_one_slot_for_slot() {
        let derived = [Some(1.17), None, Some(0.83)];
        let heights = |spec: Option<&str>| -> Vec<Option<f32>> {
            resolve_rides(&derived, spec)
                .iter()
                .map(Ride::height)
                .collect()
        };
        assert_eq!(heights(None), vec![Some(1.17), None, Some(0.83)]);
        assert_eq!(heights(Some("0.4")), vec![Some(0.4); 3]);
        assert_eq!(
            heights(Some("auto, 0.35 ,auto")),
            vec![Some(1.17), Some(0.35), Some(0.83)]
        );
        // `auto` alone is not a single-value override; it is "derive them
        // all", which is what no flag already means.
        assert_eq!(heights(Some("auto")), heights(None));
        // Provenance survives the override, so the log can say whose answer
        // a subject is standing on.
        let rides = resolve_rides(&derived, Some("auto,0.35,auto"));
        assert!(matches!(rides[0], Ride::Derived(_)));
        assert!(matches!(rides[1], Ride::Told(_)));
    }

    #[test]
    #[should_panic(expected = "2 values for 3 line-up slot(s)")]
    fn a_short_ride_height_list_is_refused_rather_than_padded() {
        resolve_rides(&[Some(1.0), None, None], Some("0.4,0.5"));
    }

    /// #1360. A line-up entry is a seed, a readable file, or a DID - and a
    /// mistyped path is told it is a mistyped path rather than sent off to
    /// resolve as a DID.
    #[test]
    fn a_lineup_entry_is_a_seed_a_file_or_a_did() {
        assert_eq!(lineup_slot("40", None).label, "seed-40");
        assert!(
            lineup_slot("40", None).ride.is_some(),
            "a seeded boat knows its own ride height"
        );
        let did = "did:render:lineup-test";
        // Not every DID rolls a vehicle - walk until one does, since a
        // rigged humanoid is refused by name.
        let vehicle = (0..64)
            .map(|i| format!("{did}-{i}"))
            .find(|d| !crate::seeded::ChassisFamily::for_did(d).is_rigged())
            .expect("one of 64 DIDs rolls a vehicle");
        assert_eq!(
            lineup_slot(&vehicle, None).label,
            vehicle.replace([':', '/'], "_")
        );
    }

    /// #1486, where the bug lived (the session 879 review: no test read a
    /// file through a caller, so parsing it raw again passed them all): a
    /// line-up file entry is drawn as a body keeps it - 16 of 20 blob
    /// elements - and a scale a room would allow is bounded as a body's.
    #[test]
    fn a_lineup_file_entry_is_drawn_as_a_body_keeps_it() {
        let dir = std::env::temp_dir().join(format!("lineup-kept-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch dir");
        let path = dir.join("prototype.json");
        let element = serde_json::json!({
            "shape": { "$type": "network.symbios.blob.sphere" },
            "position": [0, 0, 0],
            "rotation": [0, 0, 0, 10000],
            "radii": [1000, 1000, 1000],
            "subtract": false,
            "blend": 500
        });
        let file = serde_json::json!({
            "$type": "network.symbios.gen.blob_group",
            "resolution": 16,
            "solid": false,
            "transform": { "scale": [50000, 50000, 50000] },
            "elements": vec![element; 20],
        });
        std::fs::write(&path, file.to_string()).expect("written");

        let slot = lineup_slot(path.to_str().expect("utf-8"), None);

        let GeneratorKind::BlobGroup { elements, .. } = &slot.generator.kind else {
            panic!("still a blob group");
        };
        assert_eq!(elements.len(), 16, "the record keeps 16");
        assert!(
            slot.generator.transform.scale.0[0] <= 4.0 + 1e-3,
            "a body's scale product"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    #[should_panic(expected = "looks like a file path")]
    fn a_mistyped_lineup_path_is_not_taken_for_a_did() {
        lineup_slot("target/dump/no-such-prototype.json", None);
    }

    /// The rig defaults per mode, so a bare `--world` and a bare turntable
    /// each land on a sensible orbit without flags.
    #[test]
    fn the_rig_defaults_follow_the_mode() {
        let parse =
            |argv: &[&str]| Args::parse_from(std::iter::once("render").chain(argv.iter().copied()));
        let world = build_rig(&parse(&["--world", "3"]), true);
        assert_eq!(world.focus, Focus::Origin);
        assert_eq!(world.dist, Some((150.0, 150.0)));
        assert_eq!(world.elev, Some((28.0, 28.0)));
        assert_eq!(world.sweep, 30.0);
        assert_eq!(world.lift, 8.0);

        let turntable = build_rig(&parse(&["--catalogue", "villa", "--frames", "12"]), false);
        assert_eq!(turntable.focus, Focus::Subject);
        assert_eq!(turntable.dist, None, "the framing supplies the distance");
        assert_eq!(turntable.elev, None);
        assert_eq!(turntable.yaw, 180.0, "starts on the front tile's angle");
        assert_eq!(turntable.sweep, 360.0);
        assert_eq!(turntable.zoom, 1.0);

        let follow = build_rig(
            &parse(&[
                "--world",
                "3",
                "--walker",
                "7",
                "--focus",
                "walker",
                "--elev",
                "12",
                "--elev-end",
                "20",
            ]),
            true,
        );
        assert_eq!(follow.focus, Focus::Walker);
        assert_eq!(follow.sweep, 0.0);
        assert_eq!(follow.lift, 1.0);
        assert_eq!(follow.elev, Some((12.0, 20.0)), "a dolly runs start→end");
        assert_eq!(parse_xz(" 3.5, -2 "), [3.5, -2.0]);

        // A ground point is a deliberate shot: eye height, no drift.
        let point = build_rig(&parse(&["--world", "3", "--focus", "9.7,13.6"]), true);
        assert_eq!(point.lift, 1.0);
        assert_eq!(point.sweep, 0.0);
    }
}
