//! A world's games at run time (#2020): the rules of its Rules pieces, run
//! for the local visitor on what each fixed step of the play kit did.
//!
//! The games are the root items of the world's record whose kind is Rules
//! and that this build does not ignore (`RulesParams::is_inert`); a Rules
//! piece nested in another item's tree does nothing. Everything here is the
//! visitor's own: nothing goes over the relay, and a piece one visitor's
//! game hides stands for everyone else.
//!
//! **Where they run.** [`step_rules`] runs in `FixedPostUpdate`, chained
//! right after [`super::runtime::step_play`], and takes the step's outcome
//! from [`PlayState`] (see the runtime's module docs): every game starts
//! over first when the step started everything over - arrival, a rebuild,
//! an edit, a change of a game - then the games the visitor asked to start
//! over (or that listen to a hunt they asked to start over, or to a course
//! they went to the start of), then the step's events in order, its area
//! crossings, and the timers that ran out. Games run in name order, rules
//! in list order, actions in list order; an action may set further rules
//! off in the same step, each game's answer to each happening a chain of
//! its own of up to [`book::MAX_FIRINGS_PER_CHAIN`] firings, and the step
//! up to [`book::MAX_FIRINGS_PER_STEP`]. The pure logic is
//! [`book::RuleBook`]'s; this module answers what it asks of the world.
//!
//! **The triggers.** `visit_began` when the game starts over; `entered`
//! when the body comes into an area - `any` of the listed, `all` of them
//! since the progress last cleared (firing on the last), or in `order`,
//! where entering another listed area out of turn is a wrong step that
//! clears the progress and runs `wrong`, the list's first area then
//! counting as its first step, and the area just passed entered again is
//! no wrong step; `left` when it leaves one; `piece_found`,
//! `hunt_completed`, `run_started`, `run_finished` and `gate_passed` (any
//! gate, or the one of an order) on the play kit's events of the step; and
//! `timer_ran_out`. A rule of `once` fires once until its game starts over;
//! one of `every` fires each time, and an `all` or an `order` that fires
//! starts afresh.
//!
//! **The actions.** `show` and `hide` act on every absolute placement of
//! the item named - the whole placed tree, never a scattered, gridded or
//! instanced copy - by name, so a piece rebuilt by an edit or built late
//! takes its state at once: each piece's state is the latest effect on it,
//! or as built with none, and a game starting over takes its own effects
//! away. A hidden piece is not drawn (its anchor `Visibility::Hidden`, which
//! puts its node lights out and its node sounds to silence), does not
//! collide (avian's `ColliderDisabled` on every collider of its tree), lets
//! no particles go (its emitters held, `EmitterHeld`), holds no water
//! ([`hidden_water_follows`], #2023), and none of its zones, areas or
//! tokens is entered, left or found; it still counts in
//! its hunt's size and its course's shape, so a hidden token is still to
//! be found and a hidden finish still to be reached. The reconcile,
//! [`show_and_hide`], runs in `PostUpdate` before visibility propagates, so
//! a piece hidden when the visit begins is never drawn, not even in the
//! frame its entities appear; the colliders and emitters of a piece shown
//! or hidden by a step follow in that step ([`hidden_colliders_follow`]),
//! before the next one and before a rule's move looks for the deck under
//! its spot. `sound` and `message` are queued here and played and toasted
//! from `Update`. `move_to` sets the body down in the first standing volume
//! of an area, `back_to_gate` before the last gate passed of the course's
//! run under way (or its start): not as a relocation, so the run goes on
//! with its clock, and nothing is entered or left where it lands or where
//! it was. A move is made only when a game starts over on its own or
//! answers what the visitor did - never as everything starts over
//! (arrival, a rebuild, an edit), when the world's landing has set the
//! body down or the visitor is editing where it stands - and never during
//! a journey. `start_timer` and `stop_timer` run the world's timers for
//! this visitor, which count counted steps only; `stop_run` ends the run
//! under way; `start_over` starts a game over.
//!
//! **In the World Editor** (#2021): while the editor is open on the
//! owner's own world ([`EditorOpen`], mirrored by the ui layer), a piece a
//! game hides is shown to the owner as [`EDITOR_SIGHT`] says - drawn (its
//! lights and looping sounds follow, as they follow its node's
//! visibility), still walk-through with its emitters held, and still not
//! entered or found - so it can be seen, picked and moved; closing the
//! editor hides it again on the next frame. The editor overlay boxes each
//! hidden piece and names the game hiding it ([`HiddenPieces::hidden_by`]).
//!
//! **Starting a game over** (the owner's answer of 2026-12-21): its rules'
//! fired marks and progress clear, the timers its rules start stop, its
//! effects are taken away, the hunts its triggers name start over and a
//! run of a course they name ends, and its `visit_began` rules run again.
//! Every other game that names one of those hunts or courses starts over
//! with it, in turn, so every game keeping count of a hunt starts afresh
//! when the hunt does.

pub(crate) mod book;

#[cfg(test)]
mod app_tests;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use avian3d::prelude::{Collider, ColliderDisabled, Position};
use bevy::ecs::system::SystemParam;
use bevy::math::Affine3A;
use bevy::prelude::*;

use crate::pds::{RoomRecord, RuleSound, RulesParams};
use crate::player::{RuleMove, RuleMoveRequest};
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer};
use crate::world_builder::particles::{EmitterHeld, ParticleEmitter};
use crate::world_builder::{PlacementUnit, PrimMarker, WorldRebuilds};

use super::runtime::{PlayState, Tokens, games_of};
use super::start::{StartSpot, area_spot, course_start, gate_spot};
use super::{AbandonReason, PlacedPiece, PlayArea, PlayEvent, PlayPiece, PlayProgress, PlayZone};
use book::{RuleBook, RuleHost, StepInput};

/// What the world's games did, for round 3 to hand the agent (#2021).
/// Written in the fixed step by [`step_rules`].
#[derive(Message, Clone, Debug, PartialEq)]
pub enum RuleEvent {
    /// The game `game`'s rule `rule` (counted from 1) fired: its `then`, or
    /// its `wrong` on a wrong step of an order.
    RuleFired {
        game: String,
        rule: u32,
        wrong: bool,
    },
    /// A timer started, or started again, to run `seconds`.
    TimerStarted { timer: String, seconds: u32 },
    /// A timer ran out.
    TimerRanOut { timer: String },
    /// A timer was stopped before it ran out: by a rule, or by its game
    /// starting over.
    TimerStopped { timer: String },
}

/// The names of the pieces the world's games hide from the local visitor,
/// as the last fixed step left them, each with the game whose latest effect
/// hid it (#2021): what the reconcile hides, what the play kit's detection
/// skips, what the World Editor marks and the agent's status lists. Written
/// only when it changes. Session-scoped
/// (`ui::logout::session_scoped_resources!`).
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct HiddenPieces(BTreeMap<String, String>);

impl HiddenPieces {
    /// Whether the piece named `name` is hidden.
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// The game hiding the piece named `name`, if one does.
    pub fn hidden_by(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// Every name hidden, in name order.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    /// Every piece hidden and the game hiding it, in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(piece, game)| (piece.as_str(), game.as_str()))
    }

    /// Whether nothing is hidden.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The pieces in `hidden`, each hidden by the game named, for a test.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn of(hidden: &[(&str, &str)]) -> Self {
        Self(
            hidden
                .iter()
                .map(|(piece, game)| ((*piece).to_owned(), (*game).to_owned()))
                .collect(),
        )
    }
}

/// How the World Editor shows the owner a piece a game hides (#2021, round
/// 2's critic L9; the owner's question on the board). The decision is kept
/// here, in [`EDITOR_SIGHT`], and read through [`EditorSight::draws`] and
/// [`EditorSight::withholds`] alone, so another answer is a change of one
/// line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorSight {
    /// Drawn while the editor is open - so the owner sees it, clicks it (the
    /// editor picks by a ray on visible meshes) and moves it, and its lights
    /// and looping sounds follow its node's visibility - but still
    /// walk-through, its emitters held, and never entered or found. The
    /// answer built.
    Ghost,
    /// Drawn and solid while the editor is open, its emitters running.
    Solid,
    /// Not drawn: the editor overlay's box and label alone show it.
    Outline,
}

/// The answer in force: see [`EditorSight`].
pub const EDITOR_SIGHT: EditorSight = EditorSight::Ghost;

impl EditorSight {
    /// Whether a hidden piece is drawn while the editor is open.
    pub const fn draws(self) -> bool {
        matches!(self, Self::Ghost | Self::Solid)
    }

    /// Whether a hidden piece keeps its colliders disabled and its emitters
    /// held while the editor is open.
    pub const fn withholds(self) -> bool {
        !matches!(self, Self::Solid)
    }
}

/// Whether the World Editor is open on the owner's own world (#2021): the
/// ui layer's gate (`RoomEditAccess::can_edit_room`), which only the
/// editor's own surfaces may read in code, mirrored here by
/// `ui::room::mirror_editor_open` (`set_if_neq`) for the reconcile to read.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorOpen(pub bool);

/// What the reconcile does with a hidden piece: whether it is drawn, and
/// whether its colliders and emitters are withheld - by [`EDITOR_SIGHT`]
/// while the editor is open, and neither drawn nor used otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sight {
    drawn: bool,
    used: bool,
}

impl Sight {
    fn now(editing: bool) -> Self {
        Self {
            drawn: editing && EDITOR_SIGHT.draws(),
            used: editing && !EDITOR_SIGHT.withholds(),
        }
    }
}

/// The world's games and what they have done this visit. Session-scoped.
#[derive(Resource, Debug, Default)]
pub struct RulesState {
    book: RuleBook,
}

impl RulesState {
    /// The names of the world's games, in the order they run.
    pub fn games(&self) -> impl Iterator<Item = &str> {
        self.book.game_names()
    }

    /// A state holding `games`, for a test.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn of(games: &BTreeMap<String, RulesParams>) -> Self {
        let mut book = RuleBook::default();
        book.load(games);
        Self { book }
    }
}

/// The sounds and lines the games queued in the fixed step, for `Update` to
/// play and toast ([`super::sound::play_rule_cues`]). Session-scoped.
#[derive(Resource, Debug, Default)]
pub struct RuleCues {
    pub(crate) sounds: Vec<RuleSound>,
    pub(crate) messages: Vec<String>,
}

impl RuleCues {
    /// Whether nothing waits.
    pub(crate) fn is_empty(&self) -> bool {
        self.sounds.is_empty() && self.messages.is_empty()
    }
}

/// Insert the games' resources if they are missing: on entering a world,
/// with the runtime's own.
pub(crate) fn install(commands: &mut Commands) {
    commands.init_resource::<RulesState>();
    commands.init_resource::<HiddenPieces>();
    commands.init_resource::<RuleCues>();
    commands.init_resource::<RuleMoveRequest>();
}

/// Forget what the games hid on leaving the world for the loading screen
/// (#2021 critic D1). Nothing steps while it loads, so without this the
/// last world's hidden names would mark their namesakes in the next one -
/// in the toolbar's starts, `play start`, the editor - until its first
/// step. The reconcile has its own preview meanwhile ([`HiddenNow`]).
/// Written only when there is something to forget (#1338).
pub(crate) fn forget_hidden(hidden: Option<ResMut<HiddenPieces>>) {
    if let Some(mut hidden) = hidden
        && !hidden.0.is_empty()
    {
        hidden.0.clear();
    }
}

/// What [`step_rules`] writes, bundled for the parameter count. Each is
/// written only when something changes (#1338).
#[derive(SystemParam)]
pub(crate) struct Outputs<'w> {
    hidden: ResMut<'w, HiddenPieces>,
    progress: ResMut<'w, PlayProgress>,
    cues: ResMut<'w, RuleCues>,
    moves: ResMut<'w, RuleMoveRequest>,
    play_events: MessageWriter<'w, PlayEvent>,
    rule_events: MessageWriter<'w, RuleEvent>,
    toasts: Option<ResMut<'w, crate::notify::Toasts>>,
    time: Res<'w, Time>,
}

/// What a rule's move reads of the world: the areas and course zones that
/// stand, and the body. The deck under the spot is found after the step's
/// colliders have followed it ([`crate::player::aim_rule_move`]), and the
/// body's pose written last ([`crate::player::apply_rule_move`]): the
/// spatial query and the body's `&mut Position` cannot share a system (the
/// B0001 trap).
#[derive(SystemParam)]
pub(crate) struct Ground<'w, 's> {
    areas: Query<'w, 's, (&'static PlayArea, &'static GlobalTransform)>,
    zones: Query<
        'w,
        's,
        (
            &'static PlayZone,
            &'static GlobalTransform,
            Option<&'static PrimMarker>,
        ),
    >,
    bodies: Query<'w, 's, &'static Position, With<LocalPlayer>>,
    terrain: Option<Res<'w, crate::terrain::FinishedHeightMap>>,
}

impl Ground<'_, '_> {
    /// Where the body stands now.
    fn body(&self) -> Option<Vec3> {
        self.bodies.single().ok().map(|position| position.0)
    }

    /// The spot in the first standing volume of the area `area`, in record
    /// order.
    fn area_spot(&self, area: &str) -> Option<StartSpot> {
        let (area, world) = self
            .areas
            .iter()
            .filter(|(standing, _)| standing.name == area)
            .min_by(|(a, _), (b, _)| (a.placement, &a.path).cmp(&(b.placement, &b.path)))?;
        area_spot(&world.affine(), &area.volume)
    }

    /// The spot before the gate of `course` of order `gate`, or its start
    /// with none passed (or that gate hidden), among the zones not hidden.
    /// With a run of it going on (`running`) the start is only a place on the
    /// way to the first gate; with none, the body is to begin one there, so
    /// its spot is held inside the world's edge (#2018).
    fn gate_spot(
        &self,
        course: &str,
        gate: Option<u32>,
        running: bool,
        hidden: &dyn Fn(&str) -> bool,
    ) -> Option<StartSpot> {
        let zones: Vec<(&PlayZone, Affine3A)> = self
            .zones
            .iter()
            .filter(|(_, _, marker)| {
                !marker.is_some_and(|marker| hidden(marker.generator_ref.as_str()))
            })
            .map(|(zone, world, _)| (zone, world.affine()))
            .collect();
        let near = self.body();
        let edge = self
            .terrain
            .as_deref()
            .filter(|_| !running)
            .map(crate::terrain::FinishedHeightMap::walkable_half_extent);
        gate.and_then(|order| gate_spot(course, order, zones.iter().copied(), near))
            .or_else(|| course_start(course, zones.iter().copied(), near, edge))
    }
}

/// The book's host in the fixed step: what an action asks of the world,
/// answered against the ECS or queued to be written when the step is done.
struct Host<'a, 'w, 's, 'cw, 'cs> {
    state: &'a mut PlayState,
    commands: &'a mut Commands<'cw, 'cs>,
    tokens: &'a Tokens<'w, 's>,
    pieces: &'a Query<'w, 's, (Entity, &'static PlayPiece)>,
    ground: &'a Ground<'w, 's>,
    sounds: Vec<RuleSound>,
    messages: Vec<String>,
    moved: Option<RuleMove>,
    events: Vec<PlayEvent>,
    notes: Vec<RuleEvent>,
    toasts: Vec<String>,
}

impl Host<'_, '_, '_, '_, '_> {
    /// Whether a piece of the hunt `hunt` stands in the world.
    fn hunt_stands(&self, hunt: &str) -> bool {
        self.pieces.iter().any(|(_, piece)| piece.hunt == hunt)
    }

    /// Set the body down at `spot`, and seed every volume afresh where it
    /// lands: not a relocation, the run goes on. The deck under the spot
    /// is found later in the step ([`crate::player::aim_rule_move`]).
    fn set_down(&mut self, spot: StartSpot) {
        self.moved = Some(RuleMove {
            at: spot.at,
            facing: spot.facing,
            deck: None,
        });
        self.state.reseed();
    }
}

impl RuleHost for Host<'_, '_, '_, '_, '_> {
    fn sound(&mut self, sound: RuleSound) {
        self.sounds.push(sound);
    }

    fn message(&mut self, text: &str) {
        self.messages.push(text.to_owned());
    }

    fn move_to(&mut self, area: &str, hidden: &dyn Fn(&str) -> bool) {
        // A hidden area is not there for the visitor; one that stands
        // nowhere moves nobody.
        if hidden(area) {
            return;
        }
        if let Some(spot) = self.ground.area_spot(area) {
            self.set_down(spot);
        }
    }

    fn back_to_gate(&mut self, course: &str, hidden: &dyn Fn(&str) -> bool) {
        let gate = self.state.passed_gate(course);
        let running = self.state.runs(course);
        if let Some(spot) = self.ground.gate_spot(course, gate, running, hidden) {
            self.set_down(spot);
        }
    }

    fn stop_run(&mut self) {
        self.state
            .abandon_run(AbandonReason::StoppedByWorld, &mut self.events);
    }

    fn start_hunt_over(&mut self, hunt: &str) {
        let ours = self
            .pieces
            .iter()
            .filter(|(_, piece)| piece.hunt == hunt)
            .map(|(entity, _)| entity);
        self.state
            .start_hunt_over(hunt, self.commands, self.tokens, ours);
    }

    fn end_course_run(&mut self, course: &str) {
        self.state
            .abandon_course(course, AbandonReason::GameStartedOver, &mut self.events);
    }

    fn started_over(&mut self, game: &str) {
        info!("Play: the game {game} started over");
        // A hunt of the same name was toasted as it started over already.
        if !self.hunt_stands(game) {
            self.toasts.push(format!("{game}: started over"));
        }
    }

    fn note(&mut self, event: RuleEvent) {
        debug!("Play: {event:?}");
        self.notes.push(event);
    }
}

/// One fixed step of the world's games: see the module docs.
pub(crate) fn step_rules(
    mut commands: Commands,
    mut state: ResMut<PlayState>,
    mut rules: ResMut<RulesState>,
    mut out: Outputs,
    ground: Ground,
    pieces: Query<(Entity, &'static PlayPiece)>,
    tokens: Tokens,
) {
    let outcome = state.take_outcome();
    // A step with nothing in it but a count, and no timer to count it on,
    // leaves the games as they were: nothing is stamped (#1338).
    if outcome.is_quiet() && (!outcome.counted || rules.book.is_idle()) {
        return;
    }
    let state = &mut *state;
    let book = &mut rules.book;
    if outcome.ended {
        book.load(state.games());
    }
    let mut host = Host {
        state,
        commands: &mut commands,
        tokens: &tokens,
        pieces: &pieces,
        ground: &ground,
        sounds: Vec::new(),
        messages: Vec::new(),
        moved: None,
        events: Vec::new(),
        notes: Vec::new(),
        toasts: Vec::new(),
    };
    book.step(
        &StepInput {
            restart: outcome.ended,
            asked: &outcome.asked,
            course_starts: &outcome.course_starts,
            counted: outcome.counted,
            dt: outcome.dt,
            events: &outcome.events,
            crossings: &outcome.crossings,
        },
        &mut host,
    );
    let Host {
        sounds,
        messages,
        moved,
        events,
        notes,
        toasts,
        ..
    } = host;

    for event in events {
        info!("Play: {event:?}");
        out.play_events.write(event);
    }
    if !notes.is_empty() {
        out.rule_events.write_batch(notes);
    }
    if let Some(to) = moved {
        out.moves.request(to);
    }
    if !sounds.is_empty() || !messages.is_empty() {
        let cues = &mut *out.cues;
        cues.sounds.extend(sounds);
        cues.messages.extend(messages);
    }
    // Read first: a `&mut` taken with no line to show still stamps (#1338).
    if !toasts.is_empty()
        && let Some(toasts_out) = out.toasts.as_deref_mut()
    {
        let now = out.time.elapsed_secs_f64();
        for line in toasts {
            toasts_out.info(line, now);
        }
    }
    // Compared first (#1338).
    let hidden = book.hiders();
    if out.hidden.0 != hidden {
        out.hidden.0 = hidden;
    }
    let timers = book.timers(outcome.dt);
    if out.progress.timers != timers {
        out.progress.timers = timers;
    }
}

/// What a game hides as `record`'s visit begins, each piece with the game
/// hiding it: every game started over, with a host that keeps nothing but
/// what is hidden - the preview needs no sound, line or move. What
/// [`show_and_hide`] applies before the fixed step has seen a world, a
/// rebuild or an edit, so a piece hidden from the start never shows for a
/// frame.
pub(crate) fn hidden_when_the_visit_begins(record: &RoomRecord) -> BTreeMap<String, String> {
    /// The preview's host: every call is answered by doing nothing, as
    /// nothing but the pieces hidden is wanted of it.
    struct Quiet;
    impl RuleHost for Quiet {
        fn sound(&mut self, _: RuleSound) {}
        fn message(&mut self, _: &str) {}
        fn move_to(&mut self, _: &str, _: &dyn Fn(&str) -> bool) {}
        fn back_to_gate(&mut self, _: &str, _: &dyn Fn(&str) -> bool) {}
        fn stop_run(&mut self) {}
        fn start_hunt_over(&mut self, _: &str) {}
        fn end_course_run(&mut self, _: &str) {}
        fn started_over(&mut self, _: &str) {}
        fn note(&mut self, _: RuleEvent) {}
    }
    let games: BTreeMap<String, RulesParams> = games_of(record)
        .map(|(name, game)| (name.clone(), game.clone()))
        .collect();
    if games.is_empty() {
        return BTreeMap::new();
    }
    // Quiet: the fixed step's book reports a loop when it runs the same.
    let mut book = RuleBook::quiet();
    book.load(&games);
    book.step(
        &StepInput {
            restart: true,
            ..Default::default()
        },
        &mut Quiet,
    );
    book.hiders()
}

/// What the reconcile reads to know what is hidden: the games' state as
/// the fixed step left it, or, before that step has seen this world, this
/// rebuild and these games, what the games hide as the visit begins -
/// worked out once for each record (critic L7), not in every frame of a
/// loading screen.
#[derive(SystemParam)]
pub(crate) struct HiddenNow<'w, 's> {
    state: Option<Res<'w, PlayState>>,
    hidden: Option<Res<'w, HiddenPieces>>,
    room: Option<Res<'w, CurrentRoomDid>>,
    rebuilds: Option<Res<'w, WorldRebuilds>>,
    record: Option<Res<'w, LiveRoomRecord>>,
    /// The record's preview: `None` when the record changed since.
    preview: Local<'s, Option<BTreeMap<String, String>>>,
}

impl HiddenNow<'_, '_> {
    fn names(&mut self) -> std::borrow::Cow<'_, BTreeMap<String, String>> {
        use std::borrow::Cow;
        if self
            .record
            .as_ref()
            .is_none_or(|record| record.is_changed())
        {
            *self.preview = None;
        }
        let record = self.record.as_deref().map(|record| &record.0);
        let current = self.state.as_deref().is_some_and(|state| {
            state.is_current(
                self.room.as_deref().map(|room| room.0.as_str()),
                self.rebuilds.as_deref().map(WorldRebuilds::count),
                record,
            )
        });
        match (current, self.hidden.as_deref()) {
            (true, Some(hidden)) => Cow::Borrowed(&hidden.0),
            (true, None) => Cow::Owned(BTreeMap::new()),
            (false, _) => Cow::Borrowed(self.preview.get_or_insert_with(|| {
                record.map(hidden_when_the_visit_begins).unwrap_or_default()
            })),
        }
    }
}

/// What [`Withheld`] reads of a node: whether it has a collider, that
/// collider disabled, an emitter, that emitter held.
type NodeState = (
    Has<Collider>,
    Has<ColliderDisabled>,
    Has<ParticleEmitter>,
    Has<EmitterHeld>,
);

/// The nodes [`Withheld`] writes: those with a collider or an emitter, or
/// with a mark left from one.
type WithheldNode = Or<(
    With<Collider>,
    With<ColliderDisabled>,
    With<ParticleEmitter>,
    With<EmitterHeld>,
)>;

/// What a hidden piece's tree must not use: its colliders (avian's
/// `ColliderDisabled`) and its particle emitters ([`EmitterHeld`]). Each is
/// written only where it differs, so a tree already right is left
/// unstamped.
#[derive(SystemParam)]
pub(crate) struct Withheld<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    nodes: Query<'w, 's, NodeState, WithheldNode>,
}

impl Withheld<'_, '_> {
    /// Make `entity` follow `hides`: once a pass (`done`).
    fn set(
        &self,
        commands: &mut Commands,
        done: &mut HashSet<Entity>,
        entity: Entity,
        hides: bool,
    ) {
        if !done.insert(entity) {
            return;
        }
        let Ok((collider, disabled, emitter, held)) = self.nodes.get(entity) else {
            return;
        };
        if hides && collider && !disabled {
            commands.entity(entity).try_insert(ColliderDisabled);
        } else if !(hides && collider) && disabled {
            commands.entity(entity).try_remove::<ColliderDisabled>();
        }
        if hides && emitter && !held {
            commands.entity(entity).try_insert(EmitterHeld);
        } else if !(hides && emitter) && held {
            commands.entity(entity).try_remove::<EmitterHeld>();
        }
    }

    /// Make `anchor` and its whole tree follow `hides`.
    fn set_tree(
        &self,
        commands: &mut Commands,
        done: &mut HashSet<Entity>,
        anchor: Entity,
        hides: bool,
    ) {
        self.set(commands, done, anchor, hides);
        for entity in self.children.iter_descendants(anchor) {
            self.set(commands, done, entity, hides);
        }
    }
}

/// The names whose state differs between `applied` and `want`: hidden in
/// one and not in the other.
fn flipped(want: &BTreeMap<String, String>, applied: &BTreeSet<String>) -> BTreeSet<String> {
    want.keys()
        .filter(|name| !applied.contains(*name))
        .chain(applied.iter().filter(|name| !want.contains_key(*name)))
        .cloned()
        .collect()
}

/// Make the placed pieces match what the games hide (see the module docs):
/// the anchors whose name was hidden or shown since the last run, the trees
/// of those only (critic L4), each anchor that appeared since and is
/// hidden, and each collider or emitter that appeared since under a hidden
/// anchor. Only what differs is touched: an anchor's `Visibility` is
/// written when it is not what it should be (a shown piece's back to
/// `Inherited`, as built), and the tree's colliders and emitters as
/// [`Withheld`] writes them.
///
/// While the World Editor is open on the owner's own world ([`EditorOpen`])
/// a hidden piece is shown to the owner as [`EDITOR_SIGHT`] says: drawn, and
/// still withheld, as built (#2021). The editor opening or closing
/// reconciles every hidden anchor once; nothing is touched while it stays
/// as it was.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn show_and_hide(
    mut commands: Commands,
    mut now: HiddenNow,
    editor: Option<Res<EditorOpen>>,
    mut anchors: Query<(Entity, &PlacedPiece, &mut Visibility)>,
    added: Query<Entity, Added<PlacedPiece>>,
    new_nodes: Query<Entity, Or<(Added<Collider>, Added<ParticleEmitter>)>>,
    parents: Query<&ChildOf>,
    withheld: Withheld,
    mut applied: Local<BTreeSet<String>>,
    mut applied_sight: Local<Sight>,
) {
    let want = now.names();
    let flipped = flipped(&want, &applied);
    if !flipped.is_empty() {
        *applied = want.keys().cloned().collect();
    }
    let sight = Sight::now(editor.is_some_and(|open| open.0));
    let was = std::mem::replace(&mut *applied_sight, sight);
    let mut done: HashSet<Entity> = HashSet::new();
    // Whether the piece named is hidden from sight, and withheld.
    let hides = |name: &str| want.contains_key(name) && !sight.drawn;
    let withholds = |name: &str| want.contains_key(name) && !sight.used;
    let reconcile = |commands: &mut Commands,
                     done: &mut HashSet<Entity>,
                     anchor: Entity,
                     name: &str,
                     visibility: &mut Mut<Visibility>,
                     tree: bool| {
        if hides(name) && **visibility != Visibility::Hidden {
            **visibility = Visibility::Hidden;
        } else if !hides(name) && **visibility == Visibility::Hidden {
            **visibility = Visibility::Inherited;
        }
        if tree {
            withheld.set_tree(commands, done, anchor, withholds(name));
        }
    };
    // The editor opened or closed: every hidden anchor once - its tree too
    // where the answer withholds in one and not the other.
    let sight_flipped = was != sight;
    if !flipped.is_empty() || sight_flipped {
        for (anchor, name, mut visibility) in &mut anchors {
            let by_name = flipped.contains(&name.0);
            if by_name || (sight_flipped && want.contains_key(&name.0)) {
                let tree = by_name || was.used != sight.used;
                reconcile(
                    &mut commands,
                    &mut done,
                    anchor,
                    &name.0,
                    &mut visibility,
                    tree,
                );
            }
        }
    }
    // A piece built since: hidden at once if it hides; one that shows is
    // as built, its tree new.
    for anchor in &added {
        if let Ok((anchor, name, mut visibility)) = anchors.get_mut(anchor)
            && (want.contains_key(&name.0) || *visibility == Visibility::Hidden)
        {
            reconcile(
                &mut commands,
                &mut done,
                anchor,
                &name.0,
                &mut visibility,
                true,
            );
        }
    }
    // A collider or an emitter built under a standing anchor - a shape
    // finished frames after its piece - takes its piece's state too.
    for entity in &new_nodes {
        let held = !want.is_empty()
            && std::iter::once(entity)
                .chain(parents.iter_ancestors(entity))
                .find_map(|ancestor| anchors.get(ancestor).ok())
                .is_some_and(|(_, name, _)| withholds(&name.0));
        withheld.set(&mut commands, &mut done, entity, held);
    }
}

/// The colliders and emitters of the pieces a step showed or hid follow in
/// that step (critic L1), chained right after [`step_rules`]: hidden, a
/// piece stops colliding before the next physics step - in a frame that
/// runs several steps too - and before a rule's move looks for the deck
/// under its spot ([`crate::player::aim_rule_move`]). What is drawn, and
/// what is built since, stay with [`show_and_hide`], as does the World
/// Editor's sight of a hidden piece ([`EDITOR_SIGHT`]).
pub(crate) fn hidden_colliders_follow(
    mut commands: Commands,
    hidden: Res<HiddenPieces>,
    editor: Option<Res<EditorOpen>>,
    anchors: Query<(Entity, &PlacedPiece)>,
    withheld: Withheld,
    mut applied: Local<BTreeSet<String>>,
) {
    if !hidden.is_changed() {
        return;
    }
    let flipped = flipped(&hidden.0, &applied);
    if flipped.is_empty() {
        return;
    }
    *applied = hidden.0.keys().cloned().collect();
    let used = Sight::now(editor.is_some_and(|open| open.0)).used;
    let mut done: HashSet<Entity> = HashSet::new();
    for (anchor, name) in &anchors {
        if flipped.contains(&name.0) {
            let withholds = hidden.contains(&name.0) && !used;
            withheld.set_tree(&mut commands, &mut done, anchor, withholds);
        }
    }
}

/// The water of the hidden pieces goes with them, and comes back with them
/// (#2023): the planes their placements spawned are withheld from every
/// body that would swim or float in them
/// ([`WaterSurfaces::withhold`](crate::water::WaterSurfaces::withhold)).
/// Run in the step that shows or hides a piece, as its colliders follow, and
/// in `PostUpdate`, for water built since and for the World Editor opening
/// or closing: withheld as the colliders are ([`Sight`]). It reads the
/// whole of what is hidden each time - a plane says which placement it is
/// of, not when it came - and an anchor names its placement, so nothing is
/// kept between runs.
pub(crate) fn hidden_water_follows(
    mut now: HiddenNow,
    editor: Option<Res<EditorOpen>>,
    anchors: Query<(&PlacedPiece, &PlacementUnit)>,
    water: Option<ResMut<crate::water::WaterSurfaces>>,
) {
    let Some(mut water) = water else {
        return;
    };
    let want = now.names();
    let used = Sight::now(editor.is_some_and(|open| open.0)).used;
    let owners: HashSet<usize> = if want.is_empty() || used {
        HashSet::new()
    } else {
        anchors
            .iter()
            .filter(|(piece, _)| want.contains_key(&piece.0))
            .map(|(_, unit)| unit.0)
            .collect()
    };
    crate::water::WaterSurfaces::withhold(&mut water, &owners);
}

/// Register [`show_and_hide`] in `PostUpdate`, before visibility
/// propagates: in every state a world is built in, so a piece the games
/// hide as the visit begins is hidden in the frame its entities appear -
/// and its water with it ([`hidden_water_follows`]).
pub(crate) fn register_show_and_hide(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (
            show_and_hide.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
            hidden_water_follows,
        ),
    );
}
