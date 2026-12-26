//! The play kit at run time (#1988, Group 30 slice B): courses and hunts
//! for the local visitor.
//!
//! A world's [`Zone`](crate::pds::GeneratorKind::Zone) and
//! [`Collectible`](crate::pds::GeneratorKind::Collectible) pieces
//! ([`crate::pds::play`]) become, here, a course to run against the clock
//! and a hunt to find the pieces of. Everything is evaluated on the
//! visitor's own computer: nothing goes over the relay, a peer sees none
//! of it, and a token one visitor picks up is still there for everyone
//! else.
//!
//! | Concern | Where |
//! | --- | --- |
//! | Which pieces run (a pure function of the record) | [`roster`] |
//! | Their default looks, drawn by the world builder | [`looks`] |
//! | Where a step's path enters a volume | [`geometry`] |
//! | The course run and its clock | [`run`] |
//! | The hunts and theirs | [`hunt`] |
//! | The per-step system that drives both | [`runtime`] |
//! | One-shot sounds | [`sound`] |
//! | Toasts, held results and the run panel's lines (slice C) | [`hud`] |
//! | Best times per course and hunt, kept in the account's prefs | [`best`] |
//! | The next gate's glow and the passed gates' dim | [`shade`] |
//! | The World Editor's course and hunt checks, and the gate renumber (slice D) | [`check`] |
//! | What the World Editor's overlay draws of each zone (slice D) | [`outline`] |
//! | Where a body stands to run a course from its start (#2013) | [`start`] |
//! | A world's games: their rules run, pieces shown and hidden (#2020) | [`rules`] |
//!
//! **The world builder's half.** The compile builds a [`PlayRoster`] once
//! a plan and the dispatch asks it, by the placement index and node path it
//! already holds, whether a piece runs. A running piece's node entity gets a
//! [`PlayZone`] or [`PlayPiece`] marker and its default look as child
//! entities; an inert one (a scattered, gridded or instanced copy, a piece
//! past the per-world limits, one a newer client wrote, any piece of an
//! avatar's or an instance set's template) stays the bare anchor slice A
//! spawned. Neither has a collider: detection is geometric. Every zone node
//! of a room, running or not, also carries its [`outline::ZoneOutline`],
//! which the World Editor draws (slice D).
//!
//! **The runtime's half.** Each fixed physics step, after avian's own
//! ([`runtime::step_play`]), the body's centre path over the step is tested
//! against each running zone's volume, each running area's and each running
//! token's pickup sphere; the entries feed the run and the hunts, which emit
//! [`PlayEvent`]s and keep [`PlayProgress`] for the HUD to read. Right
//! after it, in the same step, a world's games run their rules on what the
//! step did ([`rules::step_rules`]).
//!
//! **The visitor's half** (slice C). Each frame [`hud::record_results`]
//! weighs a finished run or a completed hunt against the visitor's
//! [`best::BestTimes`], holds it on the run panel and toasts it;
//! [`shade::shade_zones`] re-paints the running course's frames when the
//! run moves on; the run panel itself (`ui::play_panel`) draws
//! [`hud::panel_lines`].
//!
//! The runtime runs where the local player does: the game, and the agent
//! daemon, which shares the game's app (`build_client_app`). The render tool
//! draws the looks through the same dispatch and runs nothing.

pub mod best;
pub mod check;
pub mod geometry;
pub mod hud;
pub mod hunt;
pub mod looks;
pub mod outline;
pub mod roster;
pub mod rules;
pub mod run;
pub mod runtime;
pub mod shade;
mod sound;
pub mod start;

#[cfg(test)]
mod app_tests;
#[cfg(test)]
mod ready_pieces_tests;
#[cfg(test)]
mod relocation_tests;

use bevy::prelude::*;

use crate::pds::{ZoneRole, ZoneVehicles};

pub use roster::PlayRoster;
pub use run::Chassis;

/// Marks the node entity of a zone that runs, and carries what the runtime
/// reads of it: its course, role and order, the bodies it admits, and its
/// volume in the node's own frame. The node's `GlobalTransform` places the
/// volume in the world. It brings the shade its frame was last painted in
/// ([`shade::ZoneShaded`]).
#[derive(Component, Clone, Debug, PartialEq)]
#[require(shade::ZoneShaded)]
pub struct PlayZone {
    /// The course it belongs to.
    pub course: String,
    /// Start, gate or finish.
    pub role: ZoneRole,
    /// A gate's place in its course.
    pub order: u32,
    /// Which bodies may run the course, as a start reads it.
    pub vehicles: ZoneVehicles,
    /// The volume, standing on the node's origin.
    pub volume: geometry::ZoneVolume,
}

/// Marks the node entity of a collectible that runs, with its hunt. The
/// node's `GlobalTransform` is the pickup sphere's centre.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct PlayPiece {
    /// The hunt it belongs to.
    pub hunt: String,
}

/// Marks the node entity of an area that runs (#2020): a zone of the role
/// `area`, which belongs to no course and only sets a game's rules off. It
/// carries the area's name - the name of the item its placement places, in
/// the World Editor's list, whether the zone is that item's root or nested
/// in its tree - and its volume in the node's own frame, as a
/// [`PlayZone`] does.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct PlayArea {
    /// The name a rule calls it by.
    pub name: String,
    /// Where it is met in the record: its placement's index and its node's
    /// path, so the first of an area's volumes is the first met.
    pub placement: usize,
    pub path: Vec<usize>,
    /// The volume, standing on the node's origin.
    pub volume: geometry::ZoneVolume,
}

/// On the anchor of an absolute placement (#2020): the name of the item it
/// places, by which a game's rules show and hide it. A scattered, gridded
/// or instanced copy carries none, so a rule leaves such copies as they are.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct PlacedPiece(pub String);

/// Why a run ended without a time (the owner's answers of 2026-12-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbandonReason {
    /// The visitor set out for another world.
    Travel,
    /// The body changed to another locomotion.
    BodySwap,
    /// The body was moved other than by its own motion: a respawn, a
    /// return to spawn, a go-to, a portal within the world, a gizmo.
    Relocated,
    /// The world was built again: an edit, a media rebuild.
    WorldRebuilt,
    /// The visitor is in another world now.
    LeftWorld,
    /// A game's rule stopped it (#2020, `stop_run`).
    StoppedByWorld,
    /// A game listening to the course started over (#2020).
    GameStartedOver,
}

/// What happened in a course or a hunt, for the HUD's toasts and the
/// sounds. Written by [`runtime::step_play`] in the fixed step.
#[derive(Message, Clone, Debug, PartialEq)]
pub enum PlayEvent {
    /// A run of `course` began; it has `gates` gates.
    RunStarted { course: String, gates: u32 },
    /// The `passed`th of `gates` gates was passed.
    GatePassed {
        course: String,
        passed: u32,
        gates: u32,
    },
    /// The run reached the finish after its last gate, in `seconds`.
    RunFinished { course: String, seconds: f64 },
    /// The run ended without a time.
    RunAbandoned {
        course: String,
        reason: AbandonReason,
    },
    /// The start admits only `allowed` bodies, and this is not one;
    /// `winged` when it is a winged body on its feet, which counts as air
    /// (#1993).
    RunRefused {
        course: String,
        allowed: ZoneVehicles,
        winged: bool,
    },
    /// The finish was entered with `gates_left` gates still to pass.
    FinishTooEarly { course: String, gates_left: u32 },
    /// A piece of `hunt` was found: `found` of its `pieces`.
    PieceFound {
        hunt: String,
        found: u32,
        pieces: u32,
    },
    /// The last of the `pieces` of `hunt` was found, `seconds` after the
    /// first. A one-piece hunt is complete at its only find, in no time.
    HuntCompleted {
        hunt: String,
        seconds: f64,
        pieces: u32,
    },
}

/// The run going, as the HUD shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct RunProgress {
    /// The course.
    pub course: String,
    /// Gates passed so far.
    pub passed: u32,
    /// Gates in the course.
    pub gates: u32,
    /// The order of the gate to pass next (any zone of that order passes
    /// it), or `None` once every gate is passed and the finish is next.
    /// What the glow reads ([`shade`]).
    pub next_gate: Option<u32>,
    /// Seconds on the clock.
    pub seconds: f64,
}

/// One hunt, as the HUD shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct HuntProgress {
    /// The hunt.
    pub hunt: String,
    /// Pieces found.
    pub found: u32,
    /// Pieces standing in the world.
    pub pieces: u32,
    /// Seconds since the first find (stopped at the last).
    pub seconds: f64,
    /// Whether every piece is found.
    pub complete: bool,
}

/// One timer of a world's games running (#2020), as the HUD shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct TimerProgress {
    /// Its name.
    pub timer: String,
    /// Seconds left before it runs out.
    pub seconds_left: f64,
}

/// The local visitor's courses and hunts as they stand, read-only for the
/// HUD: the run going, if any, every hunt of the world, and the timers of
/// its games running. The run and the hunts are written by
/// [`runtime::step_play`], the timers by [`rules::step_rules`], each only
/// when it changes.
///
/// Session-scoped (`ui::logout::session_scoped_resources!`): inserted when
/// the visitor enters a world, removed at logout.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PlayProgress {
    /// The run going.
    pub run: Option<RunProgress>,
    /// Each hunt standing in the world, by name.
    pub hunts: Vec<HuntProgress>,
    /// Each timer running, by name (#2020).
    pub timers: Vec<TimerProgress>,
}

/// The play kit's runtime, for the app the local player runs in.
pub struct PlayPlugin;

impl Plugin for PlayPlugin {
    fn build(&self, app: &mut App) {
        use crate::state::AppState;
        app.add_message::<PlayEvent>()
            .add_message::<rules::RuleEvent>()
            // The player's plugin registers it too; a rule's move writes it.
            .add_message::<crate::player::FacingSet>()
            // The prefs layer registers it too, and installs the account's.
            .init_resource::<best::BestTimes>()
            .init_resource::<runtime::PlayResets>()
            // Whether the World Editor is open on the owner's own world
            // (#2021), mirrored by the ui layer every frame.
            .init_resource::<rules::EditorOpen>()
            .add_systems(OnEnter(AppState::InGame), runtime::install)
            .add_systems(
                OnExit(AppState::InGame),
                (runtime::drop_resets, rules::forget_hidden),
            )
            .add_systems(
                FixedPostUpdate,
                (
                    runtime::apply_resets,
                    runtime::step_play,
                    rules::step_rules,
                    rules::hidden_colliders_follow,
                    rules::hidden_water_follows,
                    crate::player::aim_rule_move,
                    crate::player::apply_rule_move,
                )
                    .chain()
                    // After avian's step, so the body's `Position` is this
                    // step's: see `runtime::step_play`.
                    .after(avian3d::prelude::PhysicsSystems::Last)
                    .run_if(in_state(AppState::InGame))
                    .run_if(resource_exists::<runtime::PlayState>),
            )
            .add_systems(
                Update,
                (
                    sound::play_cues,
                    sound::play_rule_cues,
                    hud::record_results,
                    shade::shade_zones,
                )
                    .run_if(in_state(AppState::InGame)),
            );
        // A piece a game hides takes its state before it is drawn, in every
        // state a world is built in (the loading screen's too).
        rules::register_show_and_hide(app);
    }
}
