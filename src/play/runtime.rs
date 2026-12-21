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
//!    the plans that rebuilt something), which also resets the hunts;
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

use crate::pds::LocomotionConfig;
use crate::player::{
    AirplanePreset, BodyRelocations, CarPreset, HelicopterPreset, HoverBoatPreset, HumanoidPreset,
};
use crate::state::{CurrentRoomDid, LiveAvatarRecord, LocalPlayer, TravelPhase, TravelingTo};
use crate::world_builder::WorldRebuilds;
use crate::world_builder::compile::CompileJob;

use super::hunt::HuntBook;
use super::run::{Chassis, CourseTable, RunMachine, ZoneEntry};
use super::{AbandonReason, PlayEvent, PlayPiece, PlayProgress, PlayZone};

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
}

/// The hunts the visitor asked to start over (#2013), by name, waiting for
/// [`apply_resets`]: the toolbar's "Start ... over" and the agent's `play
/// reset` write here, and only on the request, so nothing is stamped while
/// a menu is merely open.
#[derive(Resource, Debug, Default)]
pub struct PlayResets(Vec<String>);

impl PlayResets {
    /// Start `hunt` over at the next fixed step.
    pub fn request(&mut self, hunt: impl Into<String>) {
        self.0.push(hunt.into());
    }

    /// The hunts waiting, for a test to read.
    #[cfg(test)]
    pub(crate) fn pending(&self) -> &[String] {
        &self.0
    }
}

/// Start each hunt asked for over (#2013), before the step detects anything:
/// the visitor's finds in it are forgotten, its found tokens shown again (as
/// [`end_everything`] shows them, for that hunt's pieces only), its count
/// and clock restart and it is complete no more. Best times are not
/// touched, nor any other hunt, nor a run under way. Each token shown again
/// is seeded where the body stands when next seen, so a body standing at
/// one finds it only after it leaves and comes back.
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
    if resets.0.is_empty() {
        return;
    }
    let asked = std::mem::take(&mut resets.0);
    let state = &mut *state;
    for hunt in asked {
        let forgotten = state.hunts.forget(&hunt);
        for (piece, _) in pieces.iter().filter(|(_, piece)| piece.hunt == hunt) {
            if state.found.remove(&piece) {
                tokens.show(&mut commands, piece, Visibility::Inherited);
            }
        }
        info!("Play: {hunt} started over, {forgotten} finds forgotten");
        if let Some(toasts) = toasts.as_deref_mut() {
            toasts.info(format!("{hunt}: started over"), time.elapsed_secs_f64());
        }
    }
}

/// Leaving the world drops the starts-over still waiting (#2013, critic): one
/// asked for in the last frame before leaving, with no fixed step left to
/// take it up, would otherwise fire at the next world's first step - a stray
/// "started over" there.
pub(crate) fn drop_resets(mut resets: ResMut<PlayResets>) {
    // Read first: a `&mut` taken with nothing to do still stamps (#1338).
    if !resets.0.is_empty() {
        resets.0.clear();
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
}

/// Detection's edge state: inside or not, per volume entity, at the end of
/// the last detected step. A volume absent from the map has not been seen.
#[derive(Debug, Default)]
pub(crate) struct Detector {
    zones: HashMap<Entity, bool>,
    pieces: HashMap<Entity, bool>,
}

/// One step's detections.
#[derive(Debug, Default)]
pub(crate) struct Detected {
    /// The zones entered, unsorted.
    pub(crate) entries: Vec<ZoneEntry>,
    /// The tokens touched: how far through the step, which, and its hunt.
    pub(crate) finds: Vec<(f32, Entity, String)>,
}

impl Detector {
    /// Forget every inside-state: each volume is seeded again when next
    /// seen.
    pub(crate) fn clear(&mut self) {
        self.zones.clear();
        self.pieces.clear();
    }

    /// Test the step's path `a`-`b` against every running zone and every
    /// token not yet `found` (each sphere `reach` m round its piece). With
    /// `a` `None` nothing is entered: every volume is seeded at `b`.
    pub(crate) fn detect<'a>(
        &mut self,
        a: Option<Vec3>,
        b: Vec3,
        zones: impl Iterator<Item = (Entity, &'a PlayZone, Affine3A)>,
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
    zones: Query<(Entity, &PlayZone, &GlobalTransform)>,
    pieces: Query<(Entity, &PlayPiece, &GlobalTransform)>,
    tokens: Tokens,
    live: Option<Res<LiveAvatarRecord>>,
) {
    let state = &mut *state;
    let winged = live.as_deref().is_some_and(
        |live| matches!(&live.0.locomotion, LocomotionConfig::Humanoid(on_foot) if on_foot.flies()),
    );
    let dt = around.time.timestep().as_secs_f64();
    let mut events = Vec::new();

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
    let building = around
        .compile
        .as_deref()
        .is_some_and(CompileJob::is_running);

    let mut courses = CourseTable::default();
    for (_, zone, _) in &zones {
        courses.add(&zone.course, zone.role, zone.order);
    }
    let mut pieces_per_hunt: BTreeMap<String, u32> = BTreeMap::new();
    for (_, piece, _) in &pieces {
        *pieces_per_hunt.entry(piece.hunt.clone()).or_default() += 1;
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
                    .map(|(entity, zone, tf)| (entity, zone, tf.affine())),
                pieces
                    .iter()
                    .map(|(entity, piece, tf)| (entity, piece, super::looks::token_centre(tf))),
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
        }
    } else {
        state.last = None;
    }

    for event in events {
        info!("Play: {event:?}");
        messages.write(event);
    }
    let now = PlayProgress {
        run: state.run.progress(&courses, dt),
        hunts: state.hunts.progress(&pieces_per_hunt, dt),
    };
    if *progress != now {
        *progress = now;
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

/// The world left or built again: the run ends, the hunts reset and their
/// found pieces' tokens come back, and every volume is seeded again.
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
