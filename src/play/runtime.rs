//! The play kit's per-step system (#1988): detection, the endings, the
//! clock, and what the HUD reads.
//!
//! [`step_play`] runs once per fixed physics step in `FixedPostUpdate`,
//! **after avian's whole step** (`PhysicsSystems::Last`), so the body's
//! `Position` it reads is the one this step's solve left (memory #1548: a
//! fixed step reads `Position`, never the body's `GlobalTransform`). It is
//! ordered against avian's set, never against a single system. Zones and
//! tokens are world pieces, read through their `GlobalTransform`: the pose
//! the last frame's propagation gave them, which also carries a zone moved
//! by a per-node spin, slide or swell, a frame late.
//!
//! **Detection** is a segment test ([`super::geometry`]): the body's centre
//! path from where it stood after the previous detected step to where it
//! stands now, against each running zone's volume and each running token's
//! pickup sphere - centred where the token floats, a sphere of
//! [`TOKEN_PICKUP_RADIUS_M`] plus the body's
//! smallest horizontal half extent, read each step from the chassis
//! collider's own box, on the body's own axes, so the reach does not grow
//! as the body turns or banks (the root carries the body's one collider,
//! and a locomotion swap replaces it). Entries are edge-triggered: a zone or a
//! token is entered when the step's path touches it and the body was not
//! inside it at the end of the previous step, so a path that passes wholly
//! through within one step is an entry. A volume seen for the first time
//! (a world just built, a zone just rebuilt, every volume after a
//! relocation) is **seeded** from where the body stands, without an entry:
//! arriving inside a start starts nothing until the body leaves it and
//! comes back.
//!
//! **What is counted and detected.** Nothing while the body is frozen
//! (`RigidBodyDisabled`: photo mode, a dialog, an avatar gizmo, a
//! rebuild's hold), while a journey runs (`TravelingTo`) or while the world
//! is still being built (a compile in flight, [`CompileJob::is_running`]:
//! a hunt could complete short of pieces still to come, a course be run
//! past gates not yet there): such a step is neither detected nor counted,
//! by the run's clock or by a hunt's, and the first step after a journey
//! or a build seeds every volume where the body then stands.
//!
//! **Areas** (#2020) are detected as course zones are, by their volumes,
//! and reported by the area's name: an entry when the body comes into any
//! volume of the name from outside all of them, an exit when it was inside
//! one at the end of the last step and is inside none now - or passed
//! wholly through within the step, which is an entry and then an exit.
//! What a game hides ([`super::rules::HiddenPieces`]) is not there for the
//! visitor: none of its zones, areas or tokens is entered, left or found,
//! and a volume shown again is seeded as one first seen.
//!
//! **What the rules read.** Each step leaves its outcome for the world's
//! games ([`super::rules::step_rules`], chained right after): its events,
//! its area crossings, whether it was counted and its `dt`, whether
//! everything was started over, and the starts-over the visitor asked for.
//! The rules take it straight from [`PlayState`], never through a message
//! reader, which in a schedule run several times a frame could read one
//! message twice or miss it. A change of a game alone counts as an edit
//! here: a game builds nothing, so editing one moves no [`WorldRebuilds`],
//! and the games are compared with those last seen instead.
//!
//! **A found token** hides its token for that visitor until its hunt
//! resets: only the token, so the piece's node and all else it carries -
//! a pedestal, a sound, a piece nested under it - stand as built, never
//! invisible but solid, or invisible but still running.
//!
//! **What ends a run without a time**, checked in this order each step:
//!
//! 1. leaving the world (the [`CurrentRoomDid`] changed), which also resets
//!    the hunts;
//! 2. a world rebuild or edit ([`WorldRebuilds`], the compile's own count of
//!    the plans that rebuilt something, or a change of a game's rules,
//!    #2020), which also resets the hunts;
//! 3. a journey (`TravelingTo`; its `Rebuilding` phase, a world built again
//!    where it stands, counts as a rebuild);
//! 4. a relocation: the explicit count every site that moves the local
//!    body discontinuously bumps ([`BodyRelocations`]), a new body entity, a
//!    frozen body that was moved more than [`FROZEN_SLIDE_M`], and the
//!    backstop - a step whose displacement its velocity does not explain by
//!    more than [`RELOCATION_RESIDUAL_M`]. A relocation re-seeds every
//!    volume and detects nothing that step; it leaves the hunts be;
//! 5. a body swap, which [`super::run::RunMachine::step`] sees itself.

use std::collections::{BTreeMap, HashMap, HashSet};

use avian3d::prelude::{Collider, LinearVelocity, Position, RigidBodyDisabled, SimpleCollider};
use bevy::math::Affine3A;
use bevy::prelude::*;

use crate::pds::{GeneratorKind, LocomotionConfig, RoomRecord, RulesParams};
use crate::player::{
    AirplanePreset, BodyRelocations, CarPreset, HelicopterPreset, HoverBoatPreset, HumanoidPreset,
};
use crate::state::{
    CurrentRoomDid, LiveAvatarRecord, LiveRoomRecord, LocalPlayer, TravelPhase, TravelingTo,
};
use crate::world_builder::compile::CompileJob;
use crate::world_builder::{PrimMarker, WorldRebuilds};

use super::hunt::HuntBook;
use super::rules::HiddenPieces;
use super::run::{Chassis, CourseTable, RunMachine, ZoneEntry};
use super::{AbandonReason, PlayArea, PlayEvent, PlayPiece, PlayProgress, PlayZone};

/// A token's own pickup reach (m), to which the body's smallest horizontal
/// half extent is added: a 0.7 m token is touched by a body's side, not
/// only by its centre, and a car (about 1 m to its side) reaches 1.7 m from
/// its middle where a person (0.3 m) reaches 1 m.
pub const TOKEN_PICKUP_RADIUS_M: f32 = 0.7;

/// The backstop's threshold (m): a step whose displacement differs from
/// what the body's velocity moves it by more than this was a relocation.
/// Avian moves a body by its velocity each substep, so the difference is
/// only what the velocity changed over the step; `relocation_tests`
/// measured the game's own bodies on the player benches (2026-12-03): a car
/// at full throttle into a wall 0.08 m, a walker running and jumping into
/// one 0.03 m, an airplane at full throttle (37.8 m/s) 0.003 m, a
/// helicopter 0.002 m. The worst conceivable real case, a body stopped dead
/// within one step, differs by that step's travel, so 3 m holds to about
/// 190 m/s, past every body's top speed.
pub const RELOCATION_RESIDUAL_M: f32 = 3.0;

/// How far a frozen body may be found from where it froze before it counts
/// as moved by hand (m). A disabled body integrates nothing, so it moves
/// only when something writes its pose: an avatar gizmo, a re-seat on a
/// reshaped collider.
pub const FROZEN_SLIDE_M: f32 = 0.5;

/// The runtime's state, for the local visitor. Session-scoped
/// (`ui::logout::session_scoped_resources!`): [`install`]ed when the
/// visitor enters a world, removed at logout.
#[derive(Resource, Debug, Default)]
pub struct PlayState {
    /// The world last seen, by its owner's DID.
    world: Option<String>,
    /// [`WorldRebuilds`] as last seen.
    rebuilds: Option<u64>,
    /// [`BodyRelocations`] as last seen.
    relocations: Option<u64>,
    /// The local body's entity as last seen.
    body: Option<Entity>,
    /// Where the body's centre stood at the end of the last counted step,
    /// or where it froze; `None` after a journey.
    last: Option<Vec3>,
    /// Detection's edge state: whether the body ended the last detected
    /// step inside each zone and each token's sphere.
    detector: Detector,
    /// The pieces found, whose tokens are hidden until their hunt resets.
    found: HashSet<Entity>,
    run: RunMachine,
    hunts: HuntBook,
    /// The world's games as last seen (#2020): a change of any of them
    /// starts everything over, as an edit that rebuilds does.
    games: BTreeMap<String, RulesParams>,
    /// What the steps since the rules last ran did, for them to take.
    outcome: StepOutcome,
}

/// An area's name crossed in a step (#2020), in the order the rules take
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Crossing {
    Entered(String),
    Left(String),
}

/// What a step did, for the world's games (#2020): filled by
/// [`apply_resets`] and [`step_play`], taken by
/// [`super::rules::step_rules`] in the same step.
#[derive(Debug, Default)]
pub(crate) struct StepOutcome {
    /// The step's events, in order, each gate passed with its order.
    pub(crate) events: Vec<(PlayEvent, Option<u32>)>,
    /// The areas entered and left.
    pub(crate) crossings: Vec<Crossing>,
    /// Whether the step was counted (detected, and on the clocks).
    pub(crate) counted: bool,
    /// The fixed timestep (s).
    pub(crate) dt: f64,
    /// Whether everything was started over: a new world, a rebuild, an
    /// edit, a game changed.
    pub(crate) ended: bool,
    /// The names the visitor asked to start over: a hunt's, a game's, or
    /// both.
    pub(crate) asked: Vec<String>,
    /// The courses the visitor went to the start of.
    pub(crate) course_starts: Vec<String>,
}

impl StepOutcome {
    /// Whether the step left nothing for the rules to do but count.
    pub(crate) fn is_quiet(&self) -> bool {
        self.events.is_empty()
            && self.crossings.is_empty()
            && !self.ended
            && self.asked.is_empty()
            && self.course_starts.is_empty()
    }
}

impl PlayState {
    /// How many pieces of `hunt` the visitor has found (#2013): what a
    /// start-over forgets.
    pub fn found_in(&self, hunt: &str) -> u32 {
        self.hunts.found(hunt)
    }

    /// Whether the piece `entity` is found, its token hidden (#2012).
    pub fn is_found(&self, entity: Entity) -> bool {
        self.found.contains(&entity)
    }

    /// Take what the steps since the rules last ran did (#2020).
    pub(crate) fn take_outcome(&mut self) -> StepOutcome {
        std::mem::take(&mut self.outcome)
    }

    /// The world's games as last seen (#2020), by name.
    pub(crate) fn games(&self) -> &BTreeMap<String, RulesParams> {
        &self.games
    }

    /// Whether the steps have seen this world, this many rebuilds and these
    /// games already (#2020): when not, everything is about to start over,
    /// and what a game hides when the visit begins is hidden already.
    pub(crate) fn is_current(
        &self,
        world: Option<&str>,
        rebuilds: Option<u64>,
        record: Option<&RoomRecord>,
    ) -> bool {
        self.world.as_deref() == world
            && self.rebuilds == rebuilds
            && same_games(&self.games, record)
    }

    /// Seed every volume afresh where the body next stands (#2020): a
    /// rule's move set the body down, and neither the backstop nor a volume
    /// it lands in may count it as a move or an entry.
    pub(crate) fn reseed(&mut self) {
        self.detector.clear();
        self.last = None;
    }

    /// End the run under way, if any, for `reason` (#2020).
    pub(crate) fn abandon_run(&mut self, reason: AbandonReason, events: &mut Vec<PlayEvent>) {
        self.run.abandon(reason, events);
    }

    /// End the run under way if it is one of `course` (#2020).
    pub(crate) fn abandon_course(
        &mut self,
        course: &str,
        reason: AbandonReason,
        events: &mut Vec<PlayEvent>,
    ) {
        if self.run.course() == Some(course) {
            self.run.abandon(reason, events);
        }
    }

    /// The order of the last gate passed in the run of `course` under way
    /// (#2020); `None` before its first gate, or with no run of it.
    pub(crate) fn passed_gate(&self, course: &str) -> Option<u32> {
        self.run.passed_order(course)
    }

    /// Whether a run of `course` is under way.
    pub(crate) fn runs(&self, course: &str) -> bool {
        self.run.course() == Some(course)
    }

    /// Start `hunt` over (#2013): forget its finds and show its found
    /// tokens again, of `pieces`, the entities of its pieces. How many
    /// finds were forgotten.
    pub(crate) fn start_hunt_over(
        &mut self,
        hunt: &str,
        commands: &mut Commands,
        tokens: &Tokens,
        pieces: impl IntoIterator<Item = Entity>,
    ) -> u32 {
        let forgotten = self.hunts.forget(hunt);
        for piece in pieces {
            if self.found.remove(&piece) {
                tokens.show(commands, piece, Visibility::Inherited);
            }
        }
        forgotten
    }
}

/// The games of `record` (#2020): its root items of the kind Rules that
/// this build does not ignore. A game nested in another item's tree does
/// nothing.
pub(crate) fn games_of(record: &RoomRecord) -> impl Iterator<Item = (&String, &RulesParams)> {
    record
        .generators
        .iter()
        .filter_map(|(name, generator)| match &generator.kind {
            GeneratorKind::Rules(game) if !game.is_inert() => Some((name, game)),
            _ => None,
        })
}

/// Whether `held` are `record`'s games, compared in place.
fn same_games(held: &BTreeMap<String, RulesParams>, record: Option<&RoomRecord>) -> bool {
    let Some(record) = record else {
        return held.is_empty();
    };
    let mut count = 0;
    for (name, game) in games_of(record) {
        count += 1;
        if held.get(name) != Some(game) {
            return false;
        }
    }
    count == held.len()
}

/// The starts-over the visitor asked for (#2013), waiting for
/// [`apply_resets`]: the toolbar's "Start ... over" and the agent's `play
/// reset` write a name here - a hunt's, a game's (#2020), or both - and the
/// toolbar's "Go to the start of" and the agent's `play start` a course,
/// whose games start over with it. Written only on the request, so nothing
/// is stamped while a menu is merely open.
#[derive(Resource, Debug, Default)]
pub struct PlayResets {
    names: Vec<String>,
    courses: Vec<String>,
}

impl PlayResets {
    /// Start `name` over at the next fixed step: the hunt, the game, or
    /// both, of that name.
    pub fn request(&mut self, name: impl Into<String>) {
        self.names.push(name.into());
    }

    /// The visitor went to the start of `course` (#2020): every game
    /// listening to it starts over at the next fixed step.
    pub fn request_course_start(&mut self, course: impl Into<String>) {
        self.courses.push(course.into());
    }

    /// The names waiting, for a test to read.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn pending(&self) -> &[String] {
        &self.names
    }

    /// The courses waiting, for a test to read.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn pending_courses(&self) -> &[String] {
        &self.courses
    }
}

/// Start each hunt asked for over (#2013), before the step detects anything:
/// the visitor's finds in it are forgotten, its found tokens shown again (as
/// [`end_everything`] shows them, for that hunt's pieces only), its count
/// and clock restart and it is complete no more. Best times are not
/// touched, nor any other hunt, nor a run under way. Each token shown again
/// is seeded where the body stands when next seen, so a body standing at
/// one finds it only after it leaves and comes back. A hunt is toasted as
/// started over where a piece of it stands; a name that is a game's alone
/// is the rules' to toast. Every name, and each course gone to the start
/// of, is left for the world's games (#2020), which start over those that
/// are or listen to them.
pub(crate) fn apply_resets(
    mut commands: Commands,
    mut resets: ResMut<PlayResets>,
    mut state: ResMut<PlayState>,
    pieces: Query<(Entity, &PlayPiece)>,
    tokens: Tokens,
    mut toasts: Option<ResMut<crate::notify::Toasts>>,
    time: Res<Time>,
) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if resets.names.is_empty() && resets.courses.is_empty() {
        return;
    }
    let resets = &mut *resets;
    let asked = std::mem::take(&mut resets.names);
    let courses = std::mem::take(&mut resets.courses);
    let state = &mut *state;
    for hunt in &asked {
        let ours = pieces
            .iter()
            .filter(|(_, piece)| piece.hunt == *hunt)
            .map(|(entity, _)| entity);
        let stands = ours.clone().next().is_some();
        let forgotten = state.start_hunt_over(hunt, &mut commands, &tokens, ours);
        if stands {
            info!("Play: {hunt} started over, {forgotten} finds forgotten");
            if let Some(toasts) = toasts.as_deref_mut() {
                toasts.info(format!("{hunt}: started over"), time.elapsed_secs_f64());
            }
        }
    }
    state.outcome.asked.extend(asked);
    state.outcome.course_starts.extend(courses);
}

/// Leaving the world drops the starts-over still waiting (#2013, critic): one
/// asked for in the last frame before leaving, with no fixed step left to
/// take it up, would otherwise fire at the next world's first step - a stray
/// "started over" there.
pub(crate) fn drop_resets(mut resets: ResMut<PlayResets>) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if !resets.names.is_empty() || !resets.courses.is_empty() {
        let resets = &mut *resets;
        resets.names.clear();
        resets.courses.clear();
    }
}

/// Insert the runtime's resources if they are missing, and the run panel's
/// held results: on entering a world.
/// `init_resource` keeps a state that is already there, so a second
/// `InGame` entry without a logout between keeps the runs going.
pub(super) fn install(mut commands: Commands) {
    commands.init_resource::<PlayState>();
    commands.init_resource::<PlayProgress>();
    commands.init_resource::<super::hud::PanelHold>();
    commands.init_resource::<BodyRelocations>();
    super::rules::install(&mut commands);
}

/// Detection's edge state: inside or not, per volume entity, at the end of
/// the last detected step. A volume absent from the map has not been seen.
#[derive(Debug, Default)]
pub(crate) struct Detector {
    zones: HashMap<Entity, bool>,
    areas: HashMap<Entity, bool>,
    pieces: HashMap<Entity, bool>,
}

/// One step's detections.
#[derive(Debug, Default)]
pub(crate) struct Detected {
    /// The zones entered, unsorted.
    pub(crate) entries: Vec<ZoneEntry>,
    /// The areas entered and left, by name: those left first, in name
    /// order, then those entered in the order the body crossed into them,
    /// each one passed wholly through followed by its leaving.
    pub(crate) crossings: Vec<Crossing>,
    /// The tokens touched: how far through the step, which, and its hunt.
    pub(crate) finds: Vec<(f32, Entity, String)>,
}

/// One area name's state over a step, across its volumes.
#[derive(Default)]
struct AreaStep {
    /// Inside one of its volumes at the end of the last step.
    was: bool,
    /// Inside one of them now.
    now: bool,
    /// The earliest entry into one this step.
    entry: Option<f32>,
}

impl Detector {
    /// Forget every inside-state: each volume is seeded again when next
    /// seen.
    pub(crate) fn clear(&mut self) {
        self.zones.clear();
        self.areas.clear();
        self.pieces.clear();
    }

    /// Test the step's path `a`-`b` against every running zone, every
    /// running area and every token not yet `found` (each sphere `reach` m
    /// round its piece). With `a` `None` nothing is entered or left: every
    /// volume is seeded at `b`. What is not handed in (a hidden piece's) is
    /// forgotten, and seeded again when it is.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn detect<'a>(
        &mut self,
        a: Option<Vec3>,
        b: Vec3,
        zones: impl Iterator<Item = (Entity, &'a PlayZone, Affine3A)>,
        areas: impl Iterator<Item = (Entity, &'a PlayArea, Affine3A)>,
        pieces: impl Iterator<Item = (Entity, &'a PlayPiece, Vec3)>,
        found: &HashSet<Entity>,
        reach: f32,
    ) -> Detected {
        let mut detected = Detected::default();
        let mut zones_now = HashMap::with_capacity(self.zones.len());
        for (entity, zone, world_from_node) in zones {
            let seen = a.and_then(|a| Some((a, *self.zones.get(&entity)?)));
            let inside = match seen {
                Some((a, was_inside)) => {
                    let Some((entry, inside)) = zone.volume.test(&world_from_node, a, b) else {
                        continue;
                    };
                    if let Some(t) = entry.filter(|_| !was_inside) {
                        detected.entries.push(ZoneEntry {
                            course: zone.course.clone(),
                            role: zone.role,
                            order: zone.order,
                            vehicles: zone.vehicles,
                            t,
                        });
                    }
                    inside
                }
                None => zone.volume.contains(&world_from_node, b),
            };
            zones_now.insert(entity, inside);
        }
        self.zones = zones_now;
        detected.crossings = self.cross_areas(a, b, areas);
        let mut pieces_now = HashMap::with_capacity(self.pieces.len());
        for (entity, piece, centre) in pieces {
            if found.contains(&entity) {
                continue;
            }
            let inside = b.distance_squared(centre) <= reach * reach;
            if let Some(a) = a
                && let Some(&was_inside) = self.pieces.get(&entity)
                && !was_inside
                && let Some(t) = super::geometry::segment_sphere_entry(a, b, centre, reach)
            {
                detected.finds.push((t, entity, piece.hunt.clone()));
            }
            pieces_now.insert(entity, inside);
        }
        self.pieces = pieces_now;
        detected
            .finds
            .sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        detected
    }

    /// The areas' half of [`Self::detect`]: each volume tested as a zone's
    /// is, then the crossings by name.
    fn cross_areas<'a>(
        &mut self,
        a: Option<Vec3>,
        b: Vec3,
        areas: impl Iterator<Item = (Entity, &'a PlayArea, Affine3A)>,
    ) -> Vec<Crossing> {
        let mut names: BTreeMap<&'a str, AreaStep> = BTreeMap::new();
        let mut areas_now = HashMap::with_capacity(self.areas.len());
        for (entity, area, world_from_node) in areas {
            let seen = a.and_then(|a| Some((a, *self.areas.get(&entity)?)));
            let inside = match seen {
                Some((a, was_inside)) => {
                    let Some((entry, inside)) = area.volume.test(&world_from_node, a, b) else {
                        continue;
                    };
                    let name = names.entry(&area.name).or_default();
                    name.was |= was_inside;
                    if let Some(t) = entry.filter(|_| !was_inside) {
                        name.entry = Some(name.entry.map_or(t, |first| first.min(t)));
                    }
                    inside
                }
                None => {
                    // Seeded: inside before as now, so neither entered nor
                    // left.
                    let inside = area.volume.contains(&world_from_node, b);
                    names.entry(&area.name).or_default().was |= inside;
                    inside
                }
            };
            names.entry(&area.name).or_default().now |= inside;
            areas_now.insert(entity, inside);
        }
        self.areas = areas_now;
        let mut crossings = Vec::new();
        let mut entries: Vec<(f32, &str, bool)> = Vec::new();
        for (name, step) in names {
            if step.was {
                if !step.now {
                    crossings.push(Crossing::Left(name.to_owned()));
                }
            } else if let Some(t) = step.entry {
                entries.push((t, name, !step.now));
            }
        }
        entries.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(y.1)));
        for (_, name, through) in entries {
            crossings.push(Crossing::Entered(name.to_owned()));
            if through {
                crossings.push(Crossing::Left(name.to_owned()));
            }
        }
        crossings
    }
}

/// The local body's chassis, from its preset marker; an on-foot body whose
/// record flies (`winged`) is [`Chassis::Winged`] (#1993).
type PresetFlags = (
    Has<HumanoidPreset>,
    Has<CarPreset>,
    Has<HoverBoatPreset>,
    Has<HelicopterPreset>,
    Has<AirplanePreset>,
);

fn chassis_of(
    (humanoid, car, boat, helicopter, airplane): (bool, bool, bool, bool, bool),
    winged: bool,
) -> Option<Chassis> {
    if humanoid {
        Some(if winged {
            Chassis::Winged
        } else {
            Chassis::Humanoid
        })
    } else if car {
        Some(Chassis::Car)
    } else if boat {
        Some(Chassis::HoverBoat)
    } else if helicopter {
        Some(Chassis::Helicopter)
    } else if airplane {
        Some(Chassis::Airplane)
    } else {
        None
    }
}

/// The body's smallest horizontal half extent (m), from its collider's own
/// box, on the body's axes: a 2 by 4.5 m car reaches its 1 m half width
/// whichever way it faces, where the world box avian keeps
/// (`ColliderAabb`) widens to about 2.3 m at 45 degrees. 0 for a body
/// without a collider.
fn body_reach(collider: Option<&Collider>) -> f32 {
    collider.map_or(0.0, |collider| {
        let aabb = collider.aabb(Vec3::ZERO, Quat::IDENTITY, 0.0);
        let size = aabb.max - aabb.min;
        (size.x.min(size.z) * 0.5).max(0.0)
    })
}

/// The token meshes under play pieces ([`super::looks::TokenMotion`]),
/// which a find hides and a reset shows again.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Tokens<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    tokens: Query<'w, 's, (), With<super::looks::TokenMotion>>,
}

impl Tokens<'_, '_> {
    /// Give the token drawn under `piece` this `visibility`; the piece's
    /// node and its other children are left as they are. A piece despawned
    /// already (#1410), or drawn with no look, has none.
    fn show(&self, commands: &mut Commands, piece: Entity, visibility: Visibility) {
        let Ok(children) = self.children.get(piece) else {
            return;
        };
        for child in children.iter() {
            if self.tokens.contains(child) {
                commands.entity(child).try_insert(visibility);
            }
        }
    }
}

/// The local body as the step reads it.
type BodyQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static LinearVelocity,
        Option<&'static Collider>,
        Has<RigidBodyDisabled>,
        PresetFlags,
    ),
    With<LocalPlayer>,
>;

/// The world's state the step checks before it detects anything, bundled
/// for the parameter count.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Surroundings<'w> {
    time: Res<'w, Time<Fixed>>,
    traveling: Option<Res<'w, TravelingTo>>,
    room: Option<Res<'w, CurrentRoomDid>>,
    rebuilds: Option<Res<'w, WorldRebuilds>>,
    relocations: Option<Res<'w, BodyRelocations>>,
    compile: Option<Res<'w, CompileJob>>,
    /// The record, for its games (#2020).
    record: Option<Res<'w, LiveRoomRecord>>,
    /// What the world's games hide (#2020): not entered, left or found.
    hidden: Option<Res<'w, HiddenPieces>>,
}

impl Surroundings<'_> {
    /// Whether the piece named `name` is hidden by a game.
    fn hides(&self, name: Option<&str>) -> bool {
        name.zip(self.hidden.as_deref())
            .is_some_and(|(name, hidden)| hidden.contains(name))
    }
}

/// The world's running play pieces as the step reads them: each zone, area
/// and token with its node's pose, and the item it belongs to (its
/// `PrimMarker`), which a game may hide.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Volumes<'w, 's> {
    zones: Query<
        'w,
        's,
        (
            Entity,
            &'static PlayZone,
            &'static GlobalTransform,
            Option<&'static PrimMarker>,
        ),
    >,
    areas: Query<'w, 's, (Entity, &'static PlayArea, &'static GlobalTransform)>,
    pieces: Query<
        'w,
        's,
        (
            Entity,
            &'static PlayPiece,
            &'static GlobalTransform,
            Option<&'static PrimMarker>,
        ),
    >,
}

/// One fixed step of the play kit: see the module docs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn step_play(
    mut commands: Commands,
    mut state: ResMut<PlayState>,
    mut progress: ResMut<PlayProgress>,
    mut messages: MessageWriter<PlayEvent>,
    around: Surroundings,
    bodies: BodyQuery,
    volumes: Volumes,
    tokens: Tokens,
    live: Option<Res<LiveAvatarRecord>>,
) {
    let (zones, areas, pieces) = (&volumes.zones, &volumes.areas, &volumes.pieces);
    let state = &mut *state;
    let winged = live.as_deref().is_some_and(
        |live| matches!(&live.0.locomotion, LocomotionConfig::Humanoid(on_foot) if on_foot.flies()),
    );
    let dt = around.time.timestep().as_secs_f64();
    let mut events = Vec::new();
    state.outcome.dt = dt;

    // 1. Another world: everything of the last one goes.
    let world = around.room.as_deref().map(|room| room.0.clone());
    if state.world != world {
        state.world = world;
        end_everything(
            state,
            &mut commands,
            &tokens,
            AbandonReason::LeftWorld,
            &mut events,
        );
    }
    // 2. The world built again, an edit or a rebuild.
    let rebuilds = around.rebuilds.as_deref().map(WorldRebuilds::count);
    if state.rebuilds != rebuilds {
        state.rebuilds = rebuilds;
        end_everything(
            state,
            &mut commands,
            &tokens,
            AbandonReason::WorldRebuilt,
            &mut events,
        );
    }
    // 2b. A game changed (#2020): an edit, though it rebuilds nothing.
    let record = around.record.as_deref().map(|record| &record.0);
    if !same_games(&state.games, record) {
        state.games = record.map_or_else(BTreeMap::new, |record| {
            games_of(record)
                .map(|(name, game)| (name.clone(), game.clone()))
                .collect()
        });
        if !state.outcome.ended {
            end_everything(
                state,
                &mut commands,
                &tokens,
                AbandonReason::WorldRebuilt,
                &mut events,
            );
        }
    }
    let building = around
        .compile
        .as_deref()
        .is_some_and(CompileJob::is_running);

    // A course's and a hunt's shape counts its hidden pieces too: hidden,
    // a gate or a token is not passed or found, but the course and the
    // hunt stay what they are.
    let mut courses = CourseTable::default();
    for (_, zone, _, _) in zones {
        courses.add(&zone.course, zone.role, zone.order);
    }
    let mut pieces_per_hunt: BTreeMap<String, u32> = BTreeMap::new();
    for (_, piece, _, _) in pieces {
        *pieces_per_hunt.entry(piece.hunt.clone()).or_default() += 1;
    }
    fn item(marker: Option<&PrimMarker>) -> Option<&str> {
        marker.map(|marker| marker.generator_ref.as_str())
    }

    if let Ok((body, position, velocity, collider, frozen, presets)) = bodies.single() {
        let at = position.0;
        let mut relocated = false;
        if state.body != Some(body) {
            state.body = Some(body);
            relocated = true;
        }
        let relocations = around.relocations.as_deref().map(BodyRelocations::count);
        if state.relocations != relocations {
            state.relocations = relocations;
            relocated = true;
        }
        if let Some(traveling) = around.traveling.as_deref() {
            // 3. A journey: nothing is detected or counted until it ends,
            // and the first step after it seeds from where it landed.
            let reason = if traveling.phase == TravelPhase::Rebuilding {
                AbandonReason::WorldRebuilt
            } else {
                AbandonReason::Travel
            };
            state.run.abandon(reason, &mut events);
            state.detector.clear();
            state.last = None;
        } else if building {
            // The world still building (the plan that started it counted a
            // rebuild, so no run is going): nothing is detected or counted
            // until it stands whole, and the first step after seeds.
            if relocated {
                relocate(state, &mut events);
            }
            state.detector.clear();
            state.last = None;
        } else if frozen {
            // A frozen body counts nothing; moved by hand, it was relocated.
            let slid = state
                .last
                .is_some_and(|froze_at| froze_at.distance(at) > FROZEN_SLIDE_M);
            if relocated || slid {
                relocate(state, &mut events);
            }
            if state.last.is_none() {
                state.last = Some(at);
            }
        } else {
            // 4. The backstop: what its velocity does not explain.
            let unexplained = state.last.is_some_and(|last| {
                (at - last - velocity.0 * dt as f32).length() > RELOCATION_RESIDUAL_M
            });
            if relocated || unexplained {
                relocate(state, &mut events);
            }
            let reach = TOKEN_PICKUP_RADIUS_M + body_reach(collider);
            let mut detected = state.detector.detect(
                state.last,
                at,
                zones
                    .iter()
                    .filter(|(_, _, _, marker)| !around.hides(item(*marker)))
                    .map(|(entity, zone, tf, _)| (entity, zone, tf.affine())),
                areas
                    .iter()
                    .filter(|(_, area, _)| !around.hides(Some(&area.name)))
                    .map(|(entity, area, tf)| (entity, area, tf.affine())),
                pieces
                    .iter()
                    .filter(|(_, _, _, marker)| !around.hides(item(*marker)))
                    .map(|(entity, piece, tf, _)| (entity, piece, super::looks::token_centre(tf))),
                &state.found,
                reach,
            );
            state.run.step(
                &courses,
                &mut detected.entries,
                chassis_of(presets, winged),
                dt,
                &mut events,
            );
            for (t, piece, hunt) in detected.finds {
                state.found.insert(piece);
                tokens.show(&mut commands, piece, Visibility::Hidden);
                let standing = pieces_per_hunt.get(&hunt).copied().unwrap_or(1);
                state.hunts.find(&hunt, t, standing, dt, &mut events);
            }
            state.hunts.end_step();
            state.last = Some(at);
            state.outcome.crossings.extend(detected.crossings);
            state.outcome.counted = true;
        }
    } else {
        state.last = None;
    }

    for event in events {
        info!("Play: {event:?}");
        // The rules (#2020) read a gate passed by its order.
        let order = match &event {
            PlayEvent::GatePassed { course, passed, .. } => courses
                .get(course)
                .and_then(|shape| shape.order_of(*passed)),
            _ => None,
        };
        state.outcome.events.push((event.clone(), order));
        messages.write(event);
    }
    // Compared first (#1338); the timers are the rules' to write.
    let run = state.run.progress(&courses, dt);
    let hunts = state.hunts.progress(&pieces_per_hunt, dt);
    if progress.run != run || progress.hunts != hunts {
        let progress = &mut *progress;
        progress.run = run;
        progress.hunts = hunts;
    }
}

/// A relocation: the run ends, every volume is seeded again where the body
/// stands now, and nothing is entered this step. The hunts go on.
///
/// The next step's path starts from nowhere, so it seeds every volume where
/// the body then stands; a frozen body takes that spot as where it froze.
fn relocate(state: &mut PlayState, events: &mut Vec<PlayEvent>) {
    state.run.abandon(AbandonReason::Relocated, events);
    state.detector.clear();
    state.last = None;
}

/// The world left or built again, or a game changed: the run ends, the
/// hunts reset and their found pieces' tokens come back, every volume is
/// seeded again, and the world's games start over (#2020, in the rules'
/// step that follows).
fn end_everything(
    state: &mut PlayState,
    commands: &mut Commands,
    tokens: &Tokens,
    reason: AbandonReason,
    events: &mut Vec<PlayEvent>,
) {
    state.run.abandon(reason, events);
    state.hunts.reset();
    for piece in state.found.drain() {
        tokens.show(commands, piece, Visibility::Inherited);
    }
    state.detector.clear();
    state.last = None;
    state.outcome.ended = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{ZoneRole, ZoneShape, ZoneVehicles};
    use crate::play::geometry::ZoneVolume;

    /// Leaving the world drops a start-over still waiting (critic, #2013):
    /// it would otherwise fire in the next world entered.
    #[test]
    fn leaving_the_world_drops_a_waiting_start_over() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<PlayResets>();
        world.resource_mut::<PlayResets>().request("gold");
        world.run_system_once(drop_resets).expect("the drop runs");
        assert!(world.resource::<PlayResets>().pending().is_empty());
    }

    fn zone(role: ZoneRole) -> PlayZone {
        PlayZone {
            course: "loop".into(),
            role,
            order: 1,
            vehicles: ZoneVehicles::Any,
            volume: ZoneVolume {
                shape: ZoneShape::Box,
                size: Vec3::new(6.0, 4.0, 2.0),
            },
        }
    }

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).expect("a valid index")
    }

    /// Spawned (or arriving) inside a start, nothing starts until the body
    /// leaves it and comes back.
    #[test]
    fn a_body_that_appears_inside_a_zone_enters_it_only_after_leaving() {
        let start = zone(ZoneRole::Start);
        let at_origin = Affine3A::IDENTITY;
        let mut detector = Detector::default();
        let found = HashSet::new();
        let none = std::iter::empty();
        let step = |detector: &mut Detector, a: Option<Vec3>, b: Vec3| {
            detector
                .detect(
                    a,
                    b,
                    [(entity(1), &start, at_origin)].into_iter(),
                    std::iter::empty(),
                    none.clone(),
                    &found,
                    1.0,
                )
                .entries
        };
        // Seeded inside: no entry.
        assert!(step(&mut detector, None, Vec3::Y).is_empty());
        // Moving about inside: still none.
        assert!(step(&mut detector, Some(Vec3::Y), Vec3::new(0.0, 1.0, 0.5)).is_empty());
        // Out, then back in: one entry.
        assert!(
            step(
                &mut detector,
                Some(Vec3::new(0.0, 1.0, 0.5)),
                Vec3::new(0.0, 1.0, 3.0)
            )
            .is_empty()
        );
        let entries = step(
            &mut detector,
            Some(Vec3::new(0.0, 1.0, 3.0)),
            Vec3::new(0.0, 1.0, 0.0),
        );
        assert_eq!(entries.len(), 1);
        assert!((entries[0].t - 2.0 / 3.0).abs() < 1e-5, "{entries:?}");
    }

    /// A zone first seen mid-path (a world still building) is seeded, not
    /// entered; and a token already found is not found again.
    #[test]
    fn first_sight_seeds_and_found_tokens_are_skipped() {
        let gate = zone(ZoneRole::Gate);
        let coin = PlayPiece {
            hunt: "gold".into(),
        };
        let mut detector = Detector::default();
        let mut found = HashSet::new();
        let (a, b) = (Vec3::new(0.0, 1.0, -5.0), Vec3::new(0.0, 1.0, 5.0));
        let detected = detector.detect(
            Some(a),
            b,
            [(entity(1), &gate, Affine3A::IDENTITY)].into_iter(),
            std::iter::empty(),
            [(entity(2), &coin, Vec3::Y)].into_iter(),
            &found,
            1.0,
        );
        assert!(detected.entries.is_empty() && detected.finds.is_empty());
        // Now seen: crossing back enters both.
        let detected = detector.detect(
            Some(b),
            a,
            [(entity(1), &gate, Affine3A::IDENTITY)].into_iter(),
            std::iter::empty(),
            [(entity(2), &coin, Vec3::Y)].into_iter(),
            &found,
            1.0,
        );
        assert_eq!(detected.entries.len(), 1);
        assert_eq!(detected.finds.len(), 1);
        found.insert(entity(2));
        let detected = detector.detect(
            Some(a),
            b,
            [(entity(1), &gate, Affine3A::IDENTITY)].into_iter(),
            std::iter::empty(),
            [(entity(2), &coin, Vec3::Y)].into_iter(),
            &found,
            1.0,
        );
        assert_eq!(detected.entries.len(), 1);
        assert!(
            detected.finds.is_empty(),
            "a found token is not found twice"
        );
    }

    /// Critic L2: the reach is the collider's own half width, on the body's
    /// own axes, never the world box that widens as the body turns.
    #[test]
    fn a_body_reaches_its_own_half_width() {
        let car = Collider::cuboid(2.0, 1.5, 4.5);
        assert!((body_reach(Some(&car)) - 1.0).abs() < 1e-5);
        let walker = Collider::capsule(0.3, 1.2);
        assert!((body_reach(Some(&walker)) - 0.3).abs() < 1e-5);
        assert_eq!(body_reach(None), 0.0);
    }

    #[test]
    fn the_chassis_is_read_off_the_preset() {
        assert_eq!(
            chassis_of((true, false, false, false, false), false),
            Some(Chassis::Humanoid)
        );
        assert_eq!(
            chassis_of((true, false, false, false, false), true),
            Some(Chassis::Winged),
            "an on-foot body that flies counts as air (#1993)"
        );
        assert_eq!(
            chassis_of((false, false, false, false, true), false),
            Some(Chassis::Airplane)
        );
        assert_eq!(chassis_of((false, false, false, false, false), true), None);
    }
}
