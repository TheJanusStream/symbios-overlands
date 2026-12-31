//! Symbios Overlands - library crate for a peer-to-peer virtual world whose
//! contents live on each player's own ATProto PDS.
//!
//! This is the home for every gameplay module. The companion binary in
//! `crates/programs/src/main.rs` is a thin shim that just calls [`run`]; having a library
//! target lets integration tests in `tests/` import the public API directly.
//!
//! [`run`] wires every gameplay plugin, initialises the shared ECS resources,
//! and coordinates the three-stage state machine (`Login` → `Loading` →
//! `InGame`). The loading gate explicitly waits on **all six** loading
//! tasks - heightmap generation, the ATProto PDS room-record fetch, the
//! avatar-record fetch, the inventory-record fetch, the seeded
//! ambient-audio bake, *and* the room compile itself - before entering
//! `InGame`, so slower PDS round-trips cannot be silently dropped, gameplay
//! never runs with half-loaded recipes or a silent world, and the wasm
//! build's long synchronous compile stall stays behind the loading screen.
//!
//! # Where to start reading
//!
//! * [`pds`] - the sovereign record lexicons (room / avatar / inventory), the
//!   fixed-point wire types the DAG-CBOR float ban forces, and the sanitiser
//!   every inbound record passes through. A world *is* these records;
//!   everything below derives from them.
//! * [`seeded`] - the words a seed speaks: themes, bands, craft types, palettes.
//! * [`worlds`] and [`vehicles`] - the DID-seeded worlds and avatars, so
//!   a player who has published nothing still lands in a complete, deterministic
//!   overland, in something of their own.
//! * [`terrain`] and [`world_builder`] - heightmap + splat generation, and the
//!   incremental, time-sliced compiler that turns a `RoomRecord` recipe into
//!   ECS entities.
//! * [`player`] and [`network`] - the local avatar's locomotion presets, and
//!   the peer-to-peer transform / chat / gift plumbing over WebRTC.
//! * [`catalogue`] - the client-shipped blueprint library that the settlement
//!   deriver and the drag-to-place UI both draw from; [`listing`] is what the
//!   Catalogue window shows of it, the ready-made avatars and worlds among it.
//! * [`ui`] - every egui surface, including the owner-only room and avatar
//!   editors that mutate the live records in place.
//! * [`offload`] - the platform-routed CPU-generation backend (native task
//!   pool / wasm Web Worker pool) shared by terrain, textures and audio.
//! * [`diagnostics`] - the session event stream, metrics registry and
//!   invariant engine. The native `render` bin (`crates/render`) reads back
//!   what it writes, and renders headless contact sheets besides.

// This crate is an application, not a published library - the lib target
// exists so integration tests can import the module tree. Module docstrings
// freely reference sibling sub-modules (e.g. a "Sub-module map" listing
// internal helpers) for contributor navigation under
// `cargo doc --document-private-items`. Bumping those sub-modules to `pub`
// just to satisfy the lint would widen the real API surface, so we opt
// out of the warning at the crate root instead.
#![allow(rustdoc::private_intra_doc_links)]
// This crate parses records, images and audio from strangers' PDSes and
// speaks WebRTC to untrusted peers; none of that needs raw pointers, and
// symbios-avatar is `forbid(unsafe_code)` for the same reason (#1152). The
// single exception is the diagnostic allocator below, which cannot be
// written safely - `GlobalAlloc` is an unsafe trait. `deny` rather than
// `forbid` precisely so that one module can opt back in and be seen doing
// it; a new `unsafe` anywhere else is a compile error.
#![deny(unsafe_code)]

use bevy::light::{GlobalAmbientLight, NotShadowCaster};
use bevy::log::LogPlugin;
#[cfg(not(target_arch = "wasm32"))]
use bevy::pbr::wireframe::WireframePlugin;
use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

// The crate's only `unsafe`: two `GlobalAlloc` implementations, which the
// trait's own contract makes unsafe. Diagnostic-only and off by default
// (the `alloc-trace` feature).
#[allow(unsafe_code)]
pub mod alloc_track;
pub mod attract;
pub mod audio_materials;
pub mod audio_mute;
pub mod avatar;
pub mod banner;
pub mod boot_params;
pub mod build_info;
pub mod camera;
pub mod clouds;
pub mod config;
pub mod crossing;
pub mod detail;
pub mod diagnostics;
pub mod drawn_environment;
pub mod editor_gizmo;
// What is built is checked at a desk: by tests and by the drawing tool.
#[cfg(test)]
mod craft_tests;
pub mod figure_studio;
/// What tests in more than one place share.
#[cfg(any(test, feature = "test-kit"))]
pub mod for_tests;
#[cfg_attr(not(all(target_arch = "wasm32", webgl2)), allow(dead_code))]
mod frames_waiting;
pub mod geodata;
pub mod grass;
pub mod ground_cover;
pub mod guest;
#[cfg(test)]
mod hours_drawn_tests;
pub mod indoors;
pub mod interaction;
pub mod item_preview;
pub mod life;
pub mod listing;
pub mod loading;
pub mod network;
pub mod next_region;
pub mod notify;
pub mod oauth;
pub mod offload;
#[cfg(not(target_arch = "wasm32"))]
pub mod offscreen;
pub mod photo;
pub mod play;
pub mod player;
pub mod prefs;
pub mod protocol;
pub(crate) mod record_cut;
#[cfg_attr(not(all(target_arch = "wasm32", webgl2)), allow(dead_code))]
mod resting_meshes;
/// A whole save, from the read to the last batch, against a data server on
/// a local port (#2068). Native only: it needs a socket to listen on.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod saving_tests;
pub mod shadow_reach;
#[cfg(test)]
mod shipped_records_tests;
pub mod sky;
pub mod sky_light;
pub mod social;
pub mod sound_clock;
pub mod splat;
pub mod state;
pub mod terrain;
pub mod ui;
pub mod urban;
pub mod vehicles;
pub mod visit_light;
pub mod water;
pub mod weather;
pub mod weathered;
mod web_assets;
// The browser plays the sounds in the web build (#2033); its systems are
// tested natively against a stand-in for the browser.
#[cfg(any(target_arch = "wasm32", test))]
pub mod web_audio;
pub mod wind;
pub mod world_builder;
pub mod world_digest;

pub use clouds::CloudLayer;
#[cfg(not(target_arch = "wasm32"))]
pub use overlands_records::faults;
pub use overlands_records::{
    basis, bodies, catalogue, deriving, foundation, grounds, growing, grown, making, measure,
    mesher, pace, pds, seeded, sound_bake, text, time_of_day, worlds,
};
pub use sky::SkyBox;

#[cfg(test)]
inventory::submit! { catalogue::ForTests(&overlands_catalogue::CATALOGUE) }
#[cfg(test)]
inventory::submit! { worlds::ForTests(&overlands_worlds::WORLDS) }

/// Format session-elapsed seconds as `+MM:SS` (or `+H:MM:SS`).
///
/// **The leading `+` is what stops it being read as a clock (#1264
/// f231).** This stamp is minutes-into-the-session and
/// [`state::clock_hhmm`] is a local wall-clock time, and the two used to
/// be formatted identically: "14:32" meant fourteen minutes thirty-two
/// in the Diagnostics event log and twenty past two in the chat window,
/// with nothing on either to say which. The surfaces this appears on -
/// the event log and the anomaly hovers - are the ones a user is pointed
/// at when something has gone wrong, and a timestamp read as the wrong
/// kind of quantity sends them looking at the wrong part of the session.
/// One column buys the distinction.
pub fn format_elapsed_ts(elapsed_secs: f64) -> String {
    let total = elapsed_secs as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("+{h}:{m:02}:{s:02}")
    } else {
        format!("+{m:02}:{s:02}")
    }
}
use pds::{AvatarRecord, InventoryRecord, RoomRecord};
use state::{AppState, ChatHistory, LocalSettings, PublishFeedback};

/// Build the Bevy `App`, register every plugin, and block on
/// `App::run()`. Pulled out of `main.rs` so integration tests in `tests/`
/// can import the library's module tree without pulling in the binary's
/// execution entry point.
pub fn run() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    // Pulled before `App::new()` so the native `clap::Parser::parse()` can
    // emit `--help` / `--version` and exit cleanly without bringing up a
    // Bevy window first. WASM reads from the URL bar - no I/O risk.
    let boot = boot_params::detect();

    let mut app = App::new();
    build_client_app(&mut app, boot, ClientShell::Window);
    app.run();
}

/// Where the client app runs.
pub enum ClientShell {
    /// A window on the desktop, or the page's canvas: the game as a person
    /// plays it.
    Window,
    /// No window, no winit and no sound: the agent daemon (#1415). A
    /// `ScheduleRunnerPlugin` drives the loop at one frame per `frame`, the
    /// compute pool that runs the systems in parallel is held to
    /// `compute_threads` (#1426), and the caller spawns the primary window
    /// the UI and the gizmo read, which nothing renders to.
    #[cfg(unix)]
    Headless {
        frame: std::time::Duration,
        compute_threads: usize,
    },
}

/// Bevy's default plugins as the client configures them for `shell`.
fn client_default_plugins(shell: &ClientShell) -> bevy::app::PluginGroupBuilder {
    // `webrtc_ice::agent::agent_internal` emits a `WARN` every
    // ~200ms during ICE bring-up whenever the agent has zero
    // candidate pairs ("pingAllCandidates called with no
    // candidate pairs"). This is expected behaviour - candidate
    // gathering + signalling of the remote side takes several
    // seconds, and the agent keeps retrying the pairing loop in
    // the meantime. Demote the whole agent_internal module to
    // `error` so the handshake log stays readable; genuine ICE
    // failures still surface via the `webrtc_ice` module's other
    // error-level events.
    let log = LogPlugin {
        filter: format!(
            "{},webrtc_ice::agent::agent_internal=error",
            bevy::log::DEFAULT_FILTER
        ),
        ..default()
    };
    match shell {
        ClientShell::Window => DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Symbios Overlands".into(),
                    prevent_default_event_handling: false,
                    ..default()
                }),
                // The [x] must not kill the process with unsaved edits
                // aboard (#839): `intercept_window_close` routes it
                // through the unsaved guard and exits via `AppExit`.
                close_when_requested: false,
                ..default()
            })
            .set(log),
        #[cfg(unix)]
        ClientShell::Headless {
            compute_threads, ..
        } => DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                // With no window the default condition would end the app
                // on its first frame; the daemon ends on `AppExit` alone.
                exit_condition: bevy::window::ExitCondition::DontExit,
                close_when_requested: false,
                ..default()
            })
            .set(log)
            // A daemon on somebody's desktop never makes a sound, so every
            // sink is born silent. The master mute is the wrong lever here:
            // it is an account preference the daemon would have to keep
            // winning against.
            .set(bevy::audio::AudioPlugin {
                global_volume: bevy::audio::GlobalVolume::new(bevy::audio::Volume::SILENT),
                ..default()
            })
            // Pipelines compile on the render thread rather than on the
            // async compute pool. A daemon can exit a few frames after it
            // starts - a refused session does exactly that - and tearing the
            // device down under an in-flight compile aborted the process in
            // the NVIDIA shader compiler ("double free or corruption"). It
            // draws nothing until something asks to see, so nobody watches
            // the hitch this costs.
            .set(bevy::render::RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            // Dispatching the game's system graph across a thread per core
            // was two thirds of an idle daemon's CPU (#1426): measured at
            // 66% of a core in the compute pool alone, with the world
            // standing still.
            .set(TaskPoolPlugin {
                task_pool_options: TaskPoolOptions {
                    compute: bevy::app::TaskPoolThreadAssignmentPolicy {
                        max_threads: *compute_threads,
                        ..TaskPoolOptions::default().compute
                    },
                    ..default()
                },
            })
            .disable::<bevy::winit::WinitPlugin>(),
    }
}

/// Register every plugin, resource and system the client runs, hosted in
/// `shell`.
///
/// [`run`] and the agent daemon (#1415) share this, so an agent is the game's
/// own client rather than a copy of it: nothing here has a headless twin to
/// keep in step, the way the render tool's `register_headless_*` registrars
/// must be kept in step with the plugins they mirror.
pub fn build_client_app(app: &mut App, boot: boot_params::BootParams, shell: ClientShell) {
    let fc = basis::fog::COLOR;
    // A command error must not end somebody's session (#1412).
    //
    // Bevy 0.19 routes an error nothing else handled - a command whose
    // target was despawned before the queue applied, a system whose
    // required parameter is missing - to `FallbackErrorHandler`, which
    // defaults to `match_severity` and so PANICS for the severities those
    // carry. #1410 was exactly that: a player arrived in a region, the
    // owner's record broadcast recompiled the world under an in-flight
    // material swap, and the client aborted. #1411 swept the 33 sites that
    // could reach it; this is the backstop for the 34th, which nothing
    // stops a future system from adding.
    //
    // `error` rather than `warn`: after the sweep, anything still arriving
    // here is a bug in this crate, and it should read like one in the
    // console rather than hiding among the ICE handshake's warnings.
    //
    // ONLY where `debug_assertions` is off, which is the deployed wasm
    // bundle and a `--release` native build. The dev loop
    // (`--profile test-release`, which turns debug assertions back on) and
    // the whole test suite keep the panicking default, because that is
    // where a failure should be impossible to walk past - it is how #1410
    // was reported in the first place. The two regression tests for that
    // class assert "this frame does not panic", so they would also be
    // hollowed out by a handler installed process-wide.
    #[cfg(not(debug_assertions))]
    app.set_error_handler(bevy::ecs::error::error);
    // The web build reads its assets through `web_assets` (#1958): only what
    // the deploy ships, and again when the server failed rather than
    // answered. Before `DefaultPlugins`, because `AssetPlugin` builds the
    // asset sources registered by then and keeps a default one it finds.
    #[cfg(target_arch = "wasm32")]
    app.register_asset_source(
        bevy::asset::io::AssetSourceId::Default,
        web_assets::default_source(),
    );
    app.insert_resource(ClearColor(Color::srgba(fc[0], fc[1], fc[2], fc[3])))
        .add_plugins(client_default_plugins(&shell))
        // The plugin's automatic primary-context pick is turned off by
        // `camera::CameraPlugin`, which names the world camera instead
        // (#1317); plugin order does not matter for that.
        .add_plugins(EguiPlugin::default());
    #[cfg(unix)]
    if let ClientShell::Headless { frame, .. } = shell {
        app.add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(frame));
    }
    // Native-only: the wireframe plugin depends on wgpu's
    // POLYGON_MODE_LINE, a native-only feature - a browser has no line
    // polygon mode under WebGL2 or WebGPU - so both web builds (#1670)
    // omit the plugin entirely. The Settings window's wireframe checkbox
    // (#1956) is gated under the same cfg.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(WireframePlugin::default());
    // wasm-only: preventDefault the browser's Ctrl+S/Cmd+S save dialog so
    // the in-app publish shortcut (#836) can own the chord. Installed as
    // a JS capture-phase listener because `prevent_default_event_handling`
    // stays false (F5 / Ctrl+R must keep working).
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Startup, ui::shortcuts::install_ctrl_s_blocker);
    // wasm-only: IME input cannot work in the browser at all (#1263 f357)
    // - winit's web backend emits no Ime events and documents
    // `set_ime_allowed` as unimplemented. The probe watches for a
    // keystroke going to an IME instead of to the page, and the reporter
    // says so once, with paste as the workaround. An honest dead end; a
    // field that silently swallows keystrokes reads as a broken app.
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Startup, ui::shortcuts::install_ime_probe)
        .add_systems(Update, ui::shortcuts::report_ime_dead_end);
    // The persisted-session resume's one-shot (#1228 f6) - a Resource
    // rather than the `Local<bool>` it was, so the Retry button on a
    // recoverable resume failure can re-arm it without throwing the saved
    // session away. Page-load scoped on purpose: nothing resets it on
    // `OnEnter(Login)`, because re-running the resume every time somebody
    // returns to the form is what the escape hatches exist to avoid.
    #[cfg(target_arch = "wasm32")]
    app.init_resource::<ui::login::ResumeLatch>();
    // Exit guards (#839): closing the tab / native window used to bypass
    // the unsaved-edits guard entirely. Both run in every AppState -
    // without record resources the dirty set is empty and closing is
    // unprompted.
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Startup, ui::unsaved_guard::install_beforeunload_guard)
        .add_systems(Update, ui::unsaved_guard::sync_beforeunload_dirty);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, ui::unsaved_guard::intercept_window_close);
    // WASM (#978): settle *before the first frame* whether this page load
    // is an auth handoff - an OAuth callback bouncing back from the
    // authorization server, or a persisted session about to resume. Both
    // are resolved by frame-1 one-shots whose `Commands` are invisible to
    // the rest of that frame, so the login screen's attract backdrop
    // (`attract::start_attract_scene`, same unordered Update tuple) used
    // to read the screen as idle and seed a full demo world that the
    // imminent `Login → Loading` handover discarded a moment later. Read
    // straight from the browser here, where no schedule can race it.
    // `boot_params::detect()` above deliberately leaves `code=` / `state=`
    // in the URL bar for exactly this reason.
    #[cfg(target_arch = "wasm32")]
    {
        let callback = oauth::wasm::read_callback_params();
        // A session this tab will restore by itself, not one it will merely
        // be OFFERED (#1408): an offer leaves the login screen idle, and an
        // idle login screen is exactly what the backdrop is for.
        if callback.code.is_some()
            || callback.error.is_some()
            || oauth::wasm::will_resume_without_asking()
        {
            app.insert_resource(oauth::AuthHandoffPending);
        }
        // A guest who pressed the chip's sign-in and then cancelled on the
        // consent page, or reloaded (#1979): the card comes back on the
        // world and spot the tab kept, within its expiry. Read after
        // `boot_params::detect()`, which forgets it when a new link was
        // opened in the tab.
        if let Some(sign_in) = guest::sign_in_spot_on_boot() {
            app.insert_resource::<guest::GuestSignIn>(sign_in);
        }
    }
    // WASM (#2033): the browser's Web Audio graph plays every sound, on its
    // own real-time thread. bevy_audio mixes on the frame thread there, with
    // about 46 ms queued, so every long frame chopped the sound. The plugin
    // gives each new player a sink before bevy_audio can build one, so the
    // code that fades, mutes and moves voices through their sinks is the
    // same in both builds.
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(web_audio::WebAudioPlugin);
    // WebGL2 (#2111): frames the graphics card has not got to stay in the
    // page's memory, so they may not get far ahead of it.
    #[cfg(all(target_arch = "wasm32", webgl2))]
    app.add_plugins(frames_waiting::FramesWaitingPlugin);
    // And told which buffers are meshes, the browser keeps those on the card
    // (#2129).
    #[cfg(all(target_arch = "wasm32", webgl2))]
    app.add_plugins(resting_meshes::RestingMeshesPlugin);
    // The desktop's counterpart: a loop bevy_audio plays can only begin where
    // it repeats from, so a sound with a place on the wall clock is given a
    // source of its own first.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(sound_clock::SoundClockPlugin);
    app.add_plugins(player::GamePhysics)
        // BootParams must be resident before DiagnosticsPlugin::build reads it
        // for the boot StartupSnapshot, so insert it here and add the plugin
        // right after. The plugin opens the native session-log sink, records
        // the boot snapshot as seq 0, installs the crash-dump panic hook, and
        // registers the flush + legacy-forward systems.
        .insert_resource(boot)
        .add_plugins(diagnostics::DiagnosticsPlugin)
        // Metrics spine: registers Bevy's FrameTime/EntityCount/SystemInfo
        // diagnostics (previously unused) + scrapes them, asset/collider counts
        // and the ShapeMeshCache length into the shared MetricsRegistry at 1 Hz.
        .add_plugins(diagnostics::MetricsPlugin)
        .add_plugins(transform_gizmo_bevy::TransformGizmoPlugin)
        .add_plugins(MaterialPlugin::<clouds::CloudMaterial>::default())
        .add_plugins(MaterialPlugin::<sky::SkyMaterial>::default())
        .add_plugins(wind::VegetationWindPlugin)
        .add_plugins(weathered::WeatheredMaterialPlugin)
        .add_plugins(terrain::TerrainPlugin)
        .add_plugins(ground_cover::GroundCoverPlugin)
        .add_plugins(grass::GrassPlugin)
        .add_plugins(detail::DetailPlugin)
        .add_plugins(world_builder::WorldBuilderPlugin)
        // Fetches and keeps GDI Berlin's geodata for geodata regions (#1582).
        .add_plugins(geodata::GeodataPlugin)
        .add_plugins(player::PlayerPlugin)
        // What is behind the door one walks up to, made ready (#2100).
        .add_plugins(next_region::NextRegionPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_plugins(attract::AttractPlugin)
        .add_plugins(network::NetworkPlugin)
        .add_plugins(avatar::AvatarPlugin)
        .add_plugins(item_preview::ItemPreviewPlugin)
        .add_plugins(figure_studio::FigureStudioPlugin)
        .add_plugins(ui::shelf_pictures::ShelfPicturesPlugin)
        .add_plugins(social::SocialPlugin)
        .add_plugins(ui::logout::LogoutPlugin)
        .add_plugins(editor_gizmo::EditorGizmoPlugin)
        .add_plugins(interaction::InteractionPlugin)
        .add_plugins(audio_mute::AudioMutePlugin)
        .init_state::<AppState>()
        // Live anomaly engine - added after init_state so its OnEnter/OnExit
        // (Loading) systems bind to the now-registered state schedules. Reads
        // the metrics registry + ECS state each second and routes rule fires
        // into the session log + GUI badges.
        .add_plugins(diagnostics::anomaly::AnomalyPlugin)
        // Courses and hunts for the local visitor (#1988): here, where the
        // local player runs - the game and the agent daemon alike.
        .add_plugins(play::PlayPlugin)
        // Openings one walks through (#2101).
        .add_plugins(crossing::CrossingPlugin)
        .init_resource::<ChatHistory>()
        .init_resource::<LocalSettings>()
        // One publish-status resource per editable record - never
        // shared, so publishing one no longer stamps another editor's
        // status line.
        .init_resource::<PublishFeedback<RoomRecord>>()
        .init_resource::<PublishFeedback<AvatarRecord>>()
        .init_resource::<PublishFeedback<InventoryRecord>>()
        .init_resource::<ui::toolbar::UiPanels>()
        .init_resource::<ui::layout::WindowLayout>()
        .init_resource::<ui::layout::LiveWindowRects>()
        .init_resource::<ui::layout::PanelFreeRect>()
        .init_resource::<loading::fetch::RecordFetchOutcomes>()
        .init_resource::<ui::diagnostics::DiagTab>()
        .init_resource::<ui::shortcuts::PublishShortcut>()
        .init_resource::<ui::chat::ChatFocusRequest>()
        .init_resource::<notify::Toasts>()
        // In-world identity (#1226): this frame's overhead nametags, and
        // the hover link between a People row and the body it names.
        .init_resource::<ui::nametag::PeerNametags>()
        .init_resource::<ui::nametag::PeerFocus>()
        .init_resource::<ui::gateway_word::GatewayWords>()
        .init_resource::<boot_params::ClipboardQueue>()
        .init_resource::<world_builder::grammar_diag::GrammarDiagnostics>()
        .init_resource::<ui::catalogue::CatalogueBrowser>()
        .init_resource::<ui::new_world::NewWorld>()
        .init_resource::<ui::new_avatar::NewAvatar>()
        .init_resource::<ui::inventory::InventoryBrowser>()
        .init_resource::<ui::inventory::PendingGeneratorDrop>()
        .init_resource::<state::PendingOutgoingOffers>()
        .init_resource::<state::BusyAutoDeclines>()
        .init_resource::<state::MutedDids>()
        .init_resource::<ui::login::LoginError>()
        .init_resource::<ui::login::LoginUiLatch>()
        .init_resource::<ui::login::LoginPostFeed>()
        // Semantic theme (#855): applied on startup (self-retrying until
        // the egui context exists, so the Login screen is themed from
        // its first frame) and re-applied whenever the #857 picker swaps
        // the resource. Runs in Update - the egui pass renders after it,
        // so a change lands the same frame it's made.
        .init_resource::<ui::theme::CurrentTheme>()
        .init_resource::<ui::fonts::CjkFonts>()
        .init_resource::<ui::fonts::ScriptGaps>()
        .add_systems(
            Update,
            (
                ui::theme::sync_theme_from_settings,
                ui::theme::apply_theme_on_change,
                // Interface scale (#1259 f239) rides the same slot: it
                // reads the context's zoom back out as well as writing
                // it, so the Ctrl+plus shortcut and the Settings slider
                // are one persisted setting.
                ui::theme::sync_ui_scale,
                // Fonts ride the same Update slot (#858): base install is
                // a self-retrying one-shot; detect/poll are change-gated
                // and drive the at-most-once lazy CJK swap.
                ui::fonts::install_base_fonts,
                ui::fonts::detect_script_needs,
                ui::fonts::poll_cjk_fetch,
                // The lifecycle the user can see (#1262 f361): after the
                // poll, so a transition made this frame is announced this
                // frame rather than a frame late.
                ui::fonts::surface_font_status,
            )
                .chain(),
        )
        .add_systems(
            OnEnter(AppState::Login),
            (
                ui::login::reset_login_ui_latch,
                ui::login::start_login_feed_fetch,
                loading::clear_abort_flag,
                // A guest's world that could not be opened says why (#1967).
                ui::login::show_loading_refusal,
            ),
        )
        .init_resource::<ui::room::RoomEditorState>()
        .init_resource::<ui::avatar::AvatarEditorState>()
        .init_resource::<loading::LiveAmbientConfig>()
        .init_resource::<loading::PlayingAmbient>()
        .init_resource::<loading::AmbientSettle>()
        .init_resource::<loading::AmbientRebakePending>()
        .init_resource::<editor_gizmo::GizmoFramePref>()
        .init_resource::<oauth::OauthClientRes>()
        // Undo/redo history (#862): capture runs in PostUpdate so it
        // observes every writer's change tick from this frame together
        // with the write signal that classifies it (edit / foreign /
        // derived). Ordered after the egui pass (which bevy_egui runs
        // inside PostUpdate) - the editors' debounce flush ticks in that
        // pass, and observing it a frame late could merge an edit with
        // its lot-population fallout and misclassify both as derived.
        // History does not survive logout.
        .init_resource::<ui::undo::RoomUndoHistory>()
        .init_resource::<ui::undo::AvatarUndoHistory>()
        .init_resource::<state::RoomWriteSignals>()
        .init_resource::<ui::undo::PendingUndoLabels>()
        .init_resource::<ui::undo::UndoShortcut>()
        .add_systems(
            PostUpdate,
            (
                ui::undo::capture_room_history,
                ui::undo::capture_avatar_history,
            )
                .after(bevy_egui::EguiPostUpdateSet::EndPass)
                .run_if(in_state(AppState::InGame)),
        )
        // In-world identity (#1226). Two systems, and the split is the
        // point: `EguiPrimaryContextPass` runs inside PostUpdate at
        // `EguiPostUpdateSet::EndPass` with NO declared order against
        // `TransformSystems::Propagate`, so projecting a peer's head to
        // screen space from inside the egui pass reads a `GlobalTransform`
        // that may be a frame stale - and a name that trails the body it
        // names is visibly wrong on anybody who is walking. Measuring here,
        // after propagation and before the pass, pins both to this frame.
        // The wire box around a hovered peer runs beside it, on the same
        // retained-free `Gizmos` path the editor's selection highlight uses.
        .add_systems(
            PostUpdate,
            (
                ui::nametag::measure_peer_nametags,
                ui::gateway_word::measure_gateway_words,
                // Not over a photo (#1972): the box names nobody, but it is
                // the interface's, and a stale hover would frame a body.
                ui::nametag::draw_focused_peer_highlight.run_if(not(ui::photo::photo_hides_ui)),
            )
                .after(bevy::transform::TransformSystems::Propagate)
                .before(bevy_egui::EguiPostUpdateSet::EndPass)
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(OnExit(AppState::InGame), ui::undo::clear_history_on_logout)
        // The landmark-link entry surface (#1227): one verified DID → handle
        // lookup so the confirmation card can name the destination.
        .init_resource::<ui::login::DestinationLabel>()
        .add_systems(
            Update,
            ui::login::resolve_boot_destination.run_if(in_state(AppState::Login)),
        )
        // The door's preflight (#1969): a visit without signing in, admitted
        // into `Loading` or refused onto the card. Only on the sign-in
        // screen, and a preflight still running when it goes is dropped.
        .add_systems(
            Update,
            ui::login::poll_guest_begin_task.run_if(in_state(AppState::Login)),
        )
        .add_systems(OnExit(AppState::Login), ui::login::cancel_guest_begin_tasks)
        // The door's worlds to visit (#1984): the owner's labels read once
        // the card wants the list, once per showing, and forgotten when the
        // sign-in screen goes.
        .init_resource::<ui::login::DoorWorlds>()
        .add_systems(
            Update,
            (
                ui::login::start_door_worlds_read,
                ui::login::poll_door_worlds_read,
            )
                .run_if(ui::places::list_is_shown),
        )
        .add_systems(OnExit(AppState::Login), ui::login::forget_door_worlds)
        // The same list under a guest's Places (#2078), read afresh there.
        .add_systems(OnExit(AppState::InGame), ui::login::forget_door_worlds)
        .add_systems(
            EguiPrimaryContextPass,
            (
                ui::login::login_ui,
                // The login screen gets the toast surface too (#1234 f8).
                // "Copy login URL" is the documented fallback when the
                // browser will not open, and it reported neither success nor
                // failure because these two systems ran only in the InGame
                // chain - so routing the copy through `ClipboardQueue` alone
                // would still have shown nothing here.
                boot_params::drain_clipboard_outcomes,
                ui::toast::toast_ui,
            )
                .chain()
                .run_if(in_state(AppState::Login)),
        )
        // Before anything reads them: the avatar editor's hold (#1158),
        // the World Editor's placement focus, the login flow's activity
        // and whether a modal owns attention (#1297), mirrored out of the
        // egui layer so the player's physics and animation drivers, the
        // world pipeline's overlay and the attract backdrop do not import
        // it. `PreUpdate` matters for the attention hold in particular:
        // the FixedUpdate drive systems later in the same frame must read
        // this frame's answer, not last frame's. Registration is pinned by
        // `ui::tests::the_mirrored_consumers_do_not_import_the_ui_layer`.
        .add_systems(
            PreUpdate,
            (
                ui::avatar::mirror_rig_hold,
                ui::room::mirror_placement_focus,
                // Whether the World Editor shows the owner what a game hides
                // (#2021), read by the play kit's reconcile in PostUpdate.
                ui::room::mirror_editor_open,
                ui::room::mirror_spin_hold,
                ui::login::mirror_login_activity,
                ui::login::mirror_backdrop_wish,
                ui::confirm::mirror_attention_held,
                ui::catalogue::mirror_preview_request,
                // The camera's hold at the orbit while the Avatar editor is
                // open (#1745), read by its first-person switch in PostUpdate.
                ui::toolbar::mirror_orbit_hold,
                // Whether a photo is being framed (#1972), for the scene
                // pickers in `editor_gizmo`.
                ui::photo::mirror_photo_mode,
            ),
        )
        // The web load's sign-in callback runs before its saved-session
        // resume, so the resume sees a code exchange started that frame
        // (#1960).
        .add_plugins(ui::login::BootDecisionOrder)
        .add_systems(
            Update,
            (
                ui::login::poll_begin_auth_task,
                ui::login::poll_complete_auth_task,
                ui::login::poll_login_feed_fetch,
                #[cfg(target_arch = "wasm32")]
                ui::login::check_wasm_callback.in_set(ui::login::BootDecision::Callback),
                #[cfg(target_arch = "wasm32")]
                ui::login::check_wasm_resume.in_set(ui::login::BootDecision::Resume),
                #[cfg(target_arch = "wasm32")]
                ui::login::poll_resume_task,
                #[cfg(not(target_arch = "wasm32"))]
                ui::login::poll_native_callback,
            )
                // Not `in_state(Login)` alone (#1214): an expired session
                // re-runs this same pipeline from IN GAME, and gating it on
                // the login screen is why there was no in-place recovery at
                // all. The condition closes again the moment the swap
                // lands.
                .run_if(ui::reauth::login_flow_is_running),
        )
        // The expired-session door (#1214). Detection is derived from the
        // three publish statuses so the fact is about the session, not
        // about whichever editor happened to try the save.
        .add_systems(
            Update,
            ui::reauth::detect_expired_session.run_if(in_state(AppState::InGame)),
        )
        // Keep the relay service-auth token fresh for the whole logged-in
        // session so every WebRTC (re)connect - portal hop, dead-socket
        // respawn, network flap - presents a valid, unexpired token to the
        // relay instead of a stale one it rejects HTTP 401 (#714). Runs across
        // all post-login states (a portal hop passes through `Loading`), gated
        // on the session resource so it is inert before login / after logout.
        .add_systems(
            Update,
            (
                oauth::schedule_service_token_refresh,
                oauth::poll_service_token_refresh,
            )
                .run_if(resource_exists::<bevy_symbios_multiuser::auth::AtprotoSession>),
        )
        .add_systems(
            OnEnter(AppState::Loading),
            (
                diagnostics::plugin::record_session_snapshot,
                // A world built ahead of its visit has its bed under way.
                loading::reset_ambient_bake_state
                    .run_if(not(resource_exists::<attract::ahead::BuiltAhead>)),
                loading::start_room_record_fetch,
                // The outcome reset, then the local player's avatar and
                // stash: fetched for an account, installed for a guest.
                loading::local_record_starts(),
            ),
        )
        .add_systems(
            OnEnter(AppState::InGame),
            (
                loading::arm_ambient_settle,
                loading::toast_fetch_fallbacks,
                loading::toast_ambient_failure,
            ),
        )
        .add_systems(
            Update,
            (
                loading::abort_loading_to_login,
                loading::poll_record_task::<RoomRecord>,
                loading::poll_record_task::<AvatarRecord>,
                loading::poll_record_task::<InventoryRecord>,
                loading::fire_pending_record_retries::<RoomRecord>,
                loading::fire_pending_record_retries::<AvatarRecord>,
                // Inventory grew a real (2-attempt) retry budget in #840,
                // so its markers need a firing instance too - without
                // this one, a single transient inventory blip parked a
                // `PendingRecordRetry<InventoryRecord>` forever and the
                // gate hung on `LiveInventoryRecord` (#849).
                loading::fire_pending_record_retries::<InventoryRecord>,
                // Ambient bake is chained AFTER the room-record poll so
                // the dispatch sees `LiveRoomRecord` in the same frame
                // it arrives - without `.chain()` the starter would
                // miss the rising edge and stall the gate.
                loading::start_ambient_bake,
                loading::poll_ambient_task::<loading::AmbientBakeTask>,
                loading::check_loading_complete,
            )
                .chain()
                .run_if(in_state(AppState::Loading)),
        )
        // The world behind the sign-in card (#2076): its sounds are made
        // ready once it stands, so that a visit finds nothing left to do.
        .add_systems(
            Update,
            (
                loading::start_ambient_bake,
                loading::poll_ambient_task::<loading::AmbientBakeTask>,
            )
                .chain()
                .run_if(
                    in_state(AppState::Login)
                        .and_then(resource_exists::<attract::ahead::BuiltAhead>)
                        .and_then(resource_exists::<world_builder::WorldCompiled>),
                ),
        )
        // A guest's world that could not be opened turns the load back
        // (#1967): the refusal the poll above raises becomes the abort flag
        // here, where the loading screen's own button raises it.
        .add_systems(
            PostUpdate,
            loading::raise_abort_on_refusal.run_if(in_state(AppState::Loading)),
        )
        // The in-place record re-read (#1230 f33). An exhausted fetch used to
        // leave the owner with only the destructive direction - publish the
        // default over the stored copy, or log out and back in - because
        // these polls ran in `Loading` alone, so a task spawned from a
        // recovery banner would never have been drained. Room is deliberately
        // absent: installing a room record in place regenerates terrain and
        // recompiles the world with no arrival gate, which is #1231 f20's
        // defect, and the refuter established the room case already recovers
        // through travel.
        .add_systems(
            Update,
            (
                loading::poll_record_task::<AvatarRecord>,
                loading::poll_record_task::<InventoryRecord>,
                loading::fire_pending_record_retries::<AvatarRecord>,
                loading::fire_pending_record_retries::<InventoryRecord>,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        // In-game ambient re-bake: editor edits (manual re-roll, Reset to
        // default, a direct audio edit) mutate `LiveRoomRecord`'s
        // `ambient_audio`, and this trio re-bakes + hot-swaps the looping
        // bed the same way the loading gate does on entry. Chained so a
        // finished bake's handle is swapped in the same frame it lands.
        .add_systems(
            Update,
            (
                loading::tick_ambient_settle,
                loading::rebake_ambient_on_record_change,
                // The gate's own bake, where the world opened without it (#2069).
                loading::poll_ambient_task::<loading::AmbientBakeTask>,
                loading::poll_ambient_task::<loading::AmbientRebakeTask>,
                loading::swap_ambient_player_to_handle,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            EguiPrimaryContextPass,
            ui::loading::loading_ui.run_if(in_state(AppState::Loading)),
        )
        .add_systems(
            EguiPrimaryContextPass,
            (
                // The toolbar is chained first so its TopBottomPanel
                // claims screen space before any window lays out - egui
                // wants panels added before floating windows within a
                // frame. (The egui systems already serialise on the
                // shared context, so the chain costs no parallelism.)
                ui::toolbar::toolbar_ui,
                // Overhead peer names (#1226). After the toolbar, whose
                // TopBottomPanel is what `ctx.available_rect()` clips the
                // tags to; before `people_ui`, so a tag hovered this frame
                // highlights its roster row in the same frame.
                (
                    ui::nametag::peer_nametags_ui,
                    ui::gateway_word::gateway_words_ui,
                ),
                ui::diagnostics::diagnostics_ui,
                // A window `panel_refusal` refuses does not run (#1968): a
                // guest's Chat, People, Avatar and Inventory stay off screen
                // whatever sets their flags, and the Avatar editor's
                // live-body edits are closed with it.
                ui::chat::chat_ui.run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::Chat)),
                ui::people::people_ui
                    .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::People)),
                // Not where offers are answered by something no person
                // sees drawn - the agent client (#1423). Nor for a guest
                // (#1968): a gift lands in, or is held for, the Inventory.
                ui::people::incoming_offer_ui
                    .run_if(not(resource_exists::<ui::people::OffersAnsweredElsewhere>))
                    .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::Inventory)),
                ui::avatar::avatar_ui
                    .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::Avatar)),
                ui::room::room_admin_ui,
                ui::inventory::inventory_ui
                    .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::Inventory)),
                ui::catalogue::catalogue_ui,
                // Two in one: a tuple of systems holds twenty.
                (
                    ui::new_world::new_world_ui
                        .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::NewWorld)),
                    ui::new_avatar::new_avatar_ui
                        .run_if(ui::toolbar::panel_allowed(ui::layout::UiWindow::NewAvatar)),
                )
                    .chain(),
                ui::settings::settings_ui,
                ui::toolbar::controls_hint_ui,
                // Travel visibility (#842): the in-flight overlay and the
                // portal approach prompt. Anchored HUD surfaces, so their
                // position in the window chain doesn't matter beyond
                // running after the toolbar carves the top strip.
                ui::travel::travel_overlay_ui,
                (
                    ui::travel::portal_prompt_ui,
                    ui::openings::opening_sign_ui,
                    // By a bench (#2160).
                    ui::seat_prompt::seat_prompt_ui,
                ),
                (
                    // The world's name and banner as a visitor arrives
                    // (#1783).
                    ui::world_title::world_title_ui,
                    // The first minute's small lines, at the bottom (#2075).
                    ui::arrival::arrival_line_ui,
                    // The card in somebody's first own land (#2079), at the
                    // side.
                    ui::own_land::own_land_ui,
                )
                    .chain(),
                // The photo in hand (#1973), in its window, while previewing.
                ui::photo::photo_preview_ui.run_if(ui::photo::photo_previewing),
                // Mouse look's crosshair (#1754), on the Foreground order.
                ui::crosshair::crosshair_ui,
                // The play kit's run panel (#1989), top-left under the
                // toolbar, on the Background order beneath every window.
                ui::play_panel::play_panel_ui,
                // Last in the chain AND on the egui Foreground order, so
                // toasts paint above every floating window (#819).
                ui::toast::toast_ui,
            )
                .chain()
                // The in-game interface (#1972): `InGame`, and not while a
                // photo is being framed. Every in-game egui system joins
                // this set (`ui::photo` tests hold it so).
                .in_set(ui::photo::InGameUi),
        )
        // Clipboard writes report their outcome asynchronously on wasm
        // (#1141): the toast for a copy is raised here, outside the in-game
        // set, so a copy's outcome is not held back while photo mode hides
        // the interface (#1973). `Update`: the toast surface draws later in
        // the frame.
        .add_systems(
            Update,
            boot_params::drain_clipboard_outcomes.run_if(in_state(AppState::InGame)),
        )
        // Photo mode (#1972, #1973, #1974): the viewfinder, drawn instead of
        // the set above; the frame-after-entry tidy, the end when something
        // calls the person away, the owner's labels, the toasts' hold, the
        // darkroom and the photo's tidy.
        .init_resource::<guest::OwnerLabels>()
        .init_resource::<state::PhotoModeOn>()
        .add_systems(
            EguiPrimaryContextPass,
            ui::photo::viewfinder_ui
                .run_if(in_state(AppState::InGame))
                .run_if(ui::photo::photo_hides_ui),
        )
        .add_systems(
            Update,
            (
                ui::photo::begin_framing
                    .run_if(resource_exists_and_changed::<ui::photo::PhotoMode>),
                ui::photo::end_photo_mode_when_called_away,
                ui::photo::read_owner_labels,
                ui::photo::hold_toasts_while_hidden,
                (
                    ui::photo::start_developing,
                    ui::photo::poll_developing,
                    ui::photo::tidy_photo_shot,
                )
                    .chain(),
            )
                .run_if(in_state(AppState::InGame)),
        )
        // The approach prompt's name lookup (#1231 f27), out of the render
        // path: a UI system that spawns network tasks is how a render path
        // acquires a fetch storm. One verified lookup per portal DID per
        // session, started only once the player is inside the prompt
        // radius.
        .init_resource::<ui::travel::WorldNames>()
        // The gateway's free-text destination lookup (#1232 f24). Not
        // gated on `GatewayPicker` existing: the task has to be drained
        // (and despawned) even when the player walked out of the zone
        // under it, and the poll declines to act on a picker that is gone.
        .add_systems(
            Update,
            ui::gateway::poll_gateway_destination.run_if(in_state(AppState::InGame)),
        )
        // Who among the people a gateway lists has a world of their own
        // (#2074): asked for the rows on screen, a few at a time.
        .init_resource::<ui::gateway_worlds::KnownWorlds>()
        .add_systems(
            Update,
            (
                ui::gateway_worlds::hear_who_has_a_world,
                ui::gateway_worlds::ask_who_has_a_world,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        // The editors' Referenced-clip auditions (#1330 A8): started,
        // replaced and stopped from the marks the last egui pass left. Not
        // state-gated, so a voice never outlives the editor that started it.
        .add_systems(Update, ui::room::audio::sync_referenced_auditions)
        .add_systems(
            Update,
            ui::travel::resolve_world_names.run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            EguiPrimaryContextPass,
            ui::unsaved_guard::unsaved_guard_ui
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<ui::unsaved_guard::UnsavedGuard>),
        )
        // The third door out of an expired session (#1214): the other two
        // were a Save that can never succeed and a logout that discards an
        // hour of work.
        .add_systems(
            EguiPrimaryContextPass,
            ui::reauth::reauth_modal
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<ui::reauth::SessionExpired>),
        )
        // The owner's other session changed the world under unpublished
        // edits (#1203): ask which copy to keep instead of clobbering.
        .add_systems(
            EguiPrimaryContextPass,
            ui::other_session::other_session_room_ui
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<state::OtherSessionRoom>),
        )
        // A save found a copy another session saved, or a newer build's
        // (#2068): nothing was written, and this asks. The agent's daemon is
        // asked in its `save_failed` event instead.
        .add_systems(
            EguiPrimaryContextPass,
            ui::save_question::save_question_ui
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<state::SaveQuestions>)
                .run_if(not(resource_exists::<ui::people::OffersAnsweredElsewhere>)),
        )
        // Unsaved work kept on this machine, and the question about it on
        // coming back (#2082).
        .add_plugins(ui::drafts::DraftsPlugin::default())
        // Global keyboard shortcuts (#836): Esc back-out ladder,
        // Enter-to-chat, Ctrl+S publish, Ctrl+Z/Ctrl+Shift+Z undo (#864).
        // Update (not the egui pass) so the ladder's state checks land
        // before the PostUpdate gizmo/blob Esc handlers consume theirs.
        // The undo apply is chained after the chord detection so a
        // keypress restores in the same frame; header-button requests
        // (stamped during the egui pass) apply on the next frame's run.
        .add_systems(
            Update,
            (
                ui::shortcuts::global_shortcuts,
                ui::undo::apply_undo_shortcut,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        // The first minute (#2075): what the visitor has done, for the
        // arrival's lines, and `?` for the Controls sheet; and what has been
        // ticked off on the first own land's card (#2079).
        .init_resource::<ui::arrival::ArrivalLines>()
        .add_systems(
            Update,
            (
                ui::arrival::notice_what_is_done,
                ui::arrival::help_key,
                ui::arrival::mirror_visit_light,
                ui::own_land::follow_own_land,
            )
                .run_if(in_state(AppState::InGame)),
        )
        // A compile that hit the entity budget says so once (#1211).
        .add_systems(
            Update,
            ui::room::announce_compile_truncation.run_if(in_state(AppState::InGame)),
        )
        // #1297 group 3, the two halves the portal handler used to do by
        // reaching into `ui` itself: walking into a portal now publishes a
        // contact and THIS raises the unsaved-edits dialog from it, beside
        // the four other surfaces that raise the same dialog; and the
        // room-scoped editor selection is dropped by watching
        // `CurrentRoomDid` rather than by the arrival system holding a
        // `ResMut<RoomEditorState>`. Both `Update`, `InGame`: the contact
        // is raised in `Update` and must be answered in the same frame, or
        // the re-entry check sees it standing with no guard behind it.
        .add_systems(
            Update,
            (
                ui::travel::raise_guard_for_portal_contact,
                // Unsaved work in front of an opening, and the step through
                // it (#2101).
                (ui::openings::mind_unsaved_work, ui::openings::set_out).chain(),
                ui::room::clear_selection_on_room_change,
            )
                .run_if(in_state(AppState::InGame)),
        )
        // The invisible-mode banner (#1240 f170, #1241 f160/f161): held
        // still under a gizmo, an unrecognised locomotion preset, and the
        // swim/wade key remap all had NO surface anywhere.
        .add_systems(
            EguiPrimaryContextPass,
            ui::modes::movement_mode_ui.in_set(ui::photo::InGameUi),
        )
        // Gateway destination picker (#748): the zone watcher opens/closes
        // the picker from where the player is and where they are going, and
        // holds their walk at the pane meanwhile (#2074); the window renders
        // only while the picker resource is present.
        .init_resource::<world_builder::gateway::HeldAtGateway>()
        .add_systems(
            Update,
            ui::gateway::watch_gateway_zone.run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            EguiPrimaryContextPass,
            ui::gateway::gateway_picker_ui
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<ui::gateway::GatewayPicker>),
        )
        // Re-open chip near a gateway whose picker was closed (#842):
        // `GatewayDismissed` exists exactly between "picker closed" and
        // "walked several metres off".
        .add_systems(
            EguiPrimaryContextPass,
            ui::gateway::gateway_reopen_chip_ui
                .in_set(ui::photo::InGameUi)
                .run_if(resource_exists::<ui::gateway::GatewayDismissed>),
        )
        .add_systems(
            Update,
            (
                ui::room::poll_publish_tasks,
                ui::avatar::poll_publish_avatar_tasks,
                ui::avatar::poll_wardrobe_list_tasks,
                ui::inventory::poll_publish_inventory_tasks,
                ui::inventory::poll_world_load_tasks,
                (
                    ui::new_world::follow_new_world,
                    ui::new_world::land_new_world,
                )
                    .chain(),
                (
                    ui::new_avatar::follow_new_avatar,
                    ui::new_avatar::wear_new_avatar,
                )
                    .chain(),
                ui::inventory::poll_gift_world_tasks,
                ui::inventory::handle_generator_drop,
                ui::inventory::preview_generator_drop,
                ui::inventory::open_people_for_gift_drag,
            )
                .run_if(in_state(AppState::InGame)),
        )
        // Local UI prefs (#820), one set per account and the login screen's
        // for the machine (#1407): the login screen's at startup, then the
        // signed-in account's, persisted (debounced) whenever they change.
        .add_plugins(prefs::PrefsPlugin)
        // egui remembers every window's position and size for the life of
        // the process, so an account swap has to make it forget them - after
        // the swap, and before the theme sync that re-applies the new
        // account's palette.
        .add_systems(
            Update,
            ui::layout::forget_window_state_on_account_change
                .after(prefs::PrefsSystems)
                .before(ui::theme::sync_theme_from_settings),
        )
        .add_systems(Startup, (setup_lighting, sky_light::setup_sky_light))
        .add_systems(
            Update,
            (
                clouds::track_cloud_layer_to_camera,
                clouds::hide_cloud_deck,
                clouds::follow_shadow_reach,
                clouds::cast_cloud_shadows,
                sky::track_skybox_to_camera,
                sky_light::update_sky_light.after(drawn_environment::DrawEnvironmentSet),
            ),
        );
    // The in-game interface's set (#1972), configured once: `InGame`, and not
    // while a photo is being framed.
    ui::photo::configure_in_game_ui(app);
    // A photo written to disk says so when it lands (#1974), even after the
    // photo was discarded; the web's download starts inside the Save click.
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(
        Update,
        ui::photo::poll_photo_saves.run_if(in_state(AppState::InGame)),
    );
    register_drawn_world(app);
    // A visit that meets nobody starts in good light (#2075).
    visit_light::register(app);
    // The small pictures on the sign-in screen (#2077).
    ui::login::register_door_pictures(app);
    // The weather's own sound, and the ambient bed under it (#1771).
    weather::sound::register(app);
    // The sun's shadow cascades follow the orbit zoom (#1475).
    shadow_reach::register(app, shadow_reach::follow_orbit_zoom);
}

/// Register the game's atmosphere - sun + cascaded shadows, global ambient,
/// the [`SkyBox`] cuboid and the [`CloudLayer`] deck, the systems that keep
/// sky and deck on the world camera, the deck's shade in step with the
/// sun's cascades (#1673) and the sky light - outside the full app.
///
/// The headless render tool's `--world` mode calls this so a world sheet
/// shows the room's sky the way the game does; `apply_environment_state`
/// then re-tints all of it from the record exactly as it does in-game.
/// **Keep this in step with the plugin list in [`build_client_app`]** - the same
/// keep-in-sync contract `world_builder::register_headless_spawn` and
/// `terrain::register_headless_terrain` carry. The region seen through an
/// opening is drawn by it as well (#2102).
///
/// The one piece it leaves to its caller is the game's zoom-following shadow
/// reach (#1475): [`shadow_reach::follow_orbit_zoom`] measures an orbit
/// camera, and the render tool's rig camera has none, so `--world` registers
/// its own feeder of the same rule.
pub fn register_headless_atmosphere(app: &mut App) {
    app.add_plugins(MaterialPlugin::<clouds::CloudMaterial>::default())
        .add_plugins(MaterialPlugin::<sky::SkyMaterial>::default())
        .add_systems(Startup, (setup_lighting, sky_light::setup_sky_light))
        .add_systems(
            Update,
            (
                clouds::track_cloud_layer_to_camera,
                clouds::hide_cloud_deck,
                clouds::follow_shadow_reach,
                clouds::cast_cloud_shadows,
                sky::track_skybox_to_camera,
                sky_light::update_sky_light.after(drawn_environment::DrawEnvironmentSet),
            ),
        );
    register_drawn_world(app);
}

/// What the game and the render tool's world draw alike: the room at its hour
/// (#1677) and under its weather (#1678), which the sky, the sun, the sky
/// light and what falls all read; what a region that is indoors leaves out of
/// the picture (#2103); what falls, the fires and the lightning; the openings
/// that are shut (#2101), and the region behind one that is not (#2102).
///
/// One list for both. As two, a system the tool alone had showed right in
/// every picture and was missing in the game (#2103).
fn register_drawn_world(app: &mut App) {
    drawn_environment::register(app);
    indoors::register(app);
    weather::precipitation::register(app);
    world_builder::particles::fire::register(app);
    weather::lightning::register(app);
    crossing::door::register(app);
    crossing::see_through::register(app);
    terrain::tunnels::inside::register(app);
}

fn setup_lighting(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sky_materials: ResMut<Assets<sky::SkyMaterial>>,
    mut cloud_materials: ResMut<Assets<clouds::CloudMaterial>>,
    #[cfg(webgl2)] render_device: Option<Res<bevy::render::renderer::RenderDevice>>,
) {
    let lp = basis::light::LIGHT_POS;
    // Start with the config default; `world_builder::compile_room_record`
    // patches the light with the `environment.sun_color` from the active
    // `RoomRecord` as soon as the recipe is compiled on InGame entry.
    let sc = basis::light::SUN_COLOR;

    // The chase camera's rest zoom; `shadow_reach::follow_orbit_zoom`
    // re-cuts the cascades as the camera zooms (#1475).
    let cascade_shadow_config = shadow_reach::cascades(shadow_reach::REST);

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(sc[0], sc[1], sc[2]),
            shadow_maps_enabled: true,
            illuminance: basis::light::ILLUMINANCE,
            ..default()
        },
        Transform::from_xyz(lp[0], lp[1], lp[2]).looking_at(Vec3::ZERO, Vec3::Y),
        cascade_shadow_config,
        // The world's layer, and the one a body hidden from its own eyes
        // moves to (#1745): the camera no longer draws it, the sun still
        // shadows it.
        bevy::camera::visibility::RenderLayers::from_layers(&[
            0,
            config::camera::FIRST_PERSON_BODY_LAYER,
        ]),
    ));

    // The WebGL2 build has one shadow map for the whole reach (200 m) where
    // the others have four, so at Bevy's 2048 a texel is 16 cm on the ground:
    // thin things cast nothing, and a shadow stands 30 cm off its object.
    // Twice the size halves both, for 48 MB more (#2070). Held to what the
    // card can do here: Bevy cuts the map to that and not the view drawn
    // into it.
    #[cfg(webgl2)]
    if let Some(device) = render_device {
        let largest = device.limits().max_texture_dimension_2d as usize;
        commands.insert_resource(bevy::light::DirectionalLightShadowMap {
            size: largest.min(4096),
        });
    }

    commands.insert_resource(GlobalAmbientLight {
        color: Color::WHITE,
        brightness: basis::light::AMBIENT_BRIGHTNESS,
        ..default()
    });

    // Sky (#1671) - a cuboid around the camera whose shader draws the sky
    // from the view direction; `apply_environment_state` gives it the
    // room's colours as soon as a record is compiled.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.0, 1.0, 2.0))),
        MeshMaterial3d(sky_materials.add(sky::SkyMaterial {
            uniforms: sky::sky_uniforms(&pds::Environment::default()),
        })),
        Transform::from_scale(Vec3::splat(config::lighting::SKY_SCALE)),
        NotShadowCaster,
        SkyBox,
    ));

    // The cloud deck (#1673) - one horizontal plane drawn through
    // `clouds::CloudMaterial`, which `clouds::track_cloud_layer_to_camera`
    // keeps centred on the camera and wide enough that its edge stays down
    // at the horizon. Its uniforms start from `Environment::default()` and
    // are re-patched by `world_builder::compile::apply_environment_state`
    // whenever the active `RoomRecord` changes - the retint the `SkyBox`
    // gets. It casts its shade into the sun's cascades, and
    // `clouds::cast_cloud_shadows` takes it out of that pass whenever it has
    // no shade to cast.
    let env = pds::Environment::default();
    let [r, g, b] = env.cloud_color.0;
    let cloud_mat = cloud_materials.add(clouds::CloudMaterial {
        base: StandardMaterial {
            // The fragment shaders replace all colour math, so the base
            // colour only shows to tools that read the material.
            base_color: Color::srgb(r, g, b),
            unlit: true,
            // Cull neither side - the underside is what the player sees
            // from below the deck, the topside is what they'd see if they
            // climbed above it on a tall airship.
            cull_mode: None,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: clouds::CloudExtension {
            uniforms: clouds::cloud_uniforms(&env, &sky::sky_uniforms(&env)),
        },
    });
    let half = basis::clouds::PLANE_HALF_EXTENT;
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(half * 2.0, half * 2.0))),
        MeshMaterial3d(cloud_mat),
        Transform::from_xyz(0.0, env.cloud_height.0, 0.0),
        // The ground's height under the camera, for the shadow pass.
        bevy::mesh::MeshTag::new(0),
        CloudLayer,
    ));
}

#[cfg(test)]
mod gate_contract {
    //! What the test profile itself must guarantee (#1147).
    //!
    //! These assert on the *build*, not on any behaviour of the crate, which
    //! is unusual enough to be worth saying why. `[profile.test-release]`
    //! inherits `release`, and inheriting it silently turned off the two
    //! things a test build most needs: the crate's `debug_assert!`s and
    //! integer overflow checks. Nothing failed as a result - the gate simply
    //! stopped looking, and went on reporting green for two years of
    //! commits. A configuration that can be weakened without anything going
    //! red is exactly the kind that needs a test pointing at it.

    /// The non-panicking command error handler (#1412) belongs to the
    /// SHIPPED build, and to nothing else.
    ///
    /// Two halves, both of which have already gone wrong somewhere in this
    /// class. The handler must be installed exactly once, from
    /// `build_client_app` (which `run` and the agent daemon share, #1415), so
    /// that the dev loop and CI keep the panicking default - a command error
    /// is how #1410 was reported at all, and the regression tests for it
    /// (`vegetation_wind::foliage_despawned_before_the_swap_lands…`,
    /// `avatar::presence_tests::a_peer_who_leaves…`) assert that a frame
    /// does NOT panic, so a handler installed from anywhere a test can reach
    /// would leave them passing over the very bug they pin.
    ///
    /// And it must stay behind `cfg(not(debug_assertions))`: `test-release`,
    /// the profile the build docs prescribe for running the app, turns
    /// assertions back on precisely so the dev loop stays loud.
    #[test]
    fn only_the_shipped_build_stops_panicking_on_a_command_error() {
        let lib = include_str!("lib.rs");
        let (shipped, _tests) = lib
            .split_once("#[cfg(test)]\nmod gate_contract")
            .expect("this module is the end of the file");
        let calls: Vec<&str> = shipped
            .lines()
            .filter(|line| line.contains("set_error_handler("))
            .collect();
        assert_eq!(
            calls.len(),
            1,
            "the fallback handler is installed from exactly one place: {calls:?}"
        );
        let gated = shipped
            .split_once("#[cfg(not(debug_assertions))]")
            .is_some_and(|(_, after)| {
                after
                    .lines()
                    .find(|line| !line.trim().is_empty())
                    .is_some_and(|line| line.contains("set_error_handler("))
            });
        assert!(
            gated,
            "the handler must sit directly under `#[cfg(not(debug_assertions))]`, \
             or the dev loop and the suite stop panicking too"
        );

        // Nowhere else - including the tests, which is the half that would
        // be invisible: they would still pass, just without asserting
        // anything.
        let mut offenders = Vec::new();
        let mut stack = vec![
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests")),
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/crates")),
        ];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("a readable source tree") {
                let path = entry.expect("a readable entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|ext| ext != "rs")
                    || path.ends_with(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
                {
                    continue;
                }
                let source = std::fs::read_to_string(&path).expect("a readable source");
                if source.contains("set_error_handler(") || source.contains("FallbackErrorHandler")
                {
                    offenders.push(path.display().to_string());
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "only `build_client_app` may install a fallback error handler: {offenders:?}"
        );
    }

    /// The 16 `debug_assert!` sites in this crate are load-bearing -
    /// geometry invariants that hold or the mesh is wrong - and they cost
    /// nothing to leave on at this opt-level. This fails if
    /// `debug-assertions` is dropped from `[profile.test-release]`, and it
    /// fails if the suite is run under plain `--release`, which the build
    /// docs forbid for unrelated reasons (#1064) but which would also
    /// silently disarm every assertion here.
    #[test]
    fn the_test_profile_runs_this_crates_assertions() {
        // A `const` block, so this fails at COMPILE time rather than at run
        // time: a test binary built without assertions should not get as far
        // as reporting a green suite with a red line in it.
        const {
            assert!(
                cfg!(debug_assertions),
                "tests are building with debug assertions OFF, so every \
                 debug_assert! in the crate is inert - check \
                 [profile.test-release] in Cargo.toml, and do not run the \
                 suite under plain --release"
            );
        }
    }

    /// Overflow has no `cfg!`, so it is checked by causing one. A wrapping
    /// subtraction in a mesh index or a vertex count produces a plausible
    /// number and a wrong shape; panicking is how it gets found.
    #[test]
    #[should_panic(expected = "overflow")]
    fn the_test_profile_traps_integer_overflow() {
        // `black_box` so this is not const-folded into a compile error.
        let zero: u32 = std::hint::black_box(0);
        let _ = std::hint::black_box(zero - 1);
    }
}
