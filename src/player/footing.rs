//! The ground under a body on foot (#2036): slopes it walks up, steps it
//! walks up and down.
//!
//! The walk ([`super::humanoid`]) sets a level velocity and leaves the rest to
//! the physics. That is the tuned feel of flat ground, and nothing here touches
//! it: on level ground with nothing in the way every step comes out to the last
//! bit as it did (`footing_tests::the_flat_is_as_it_was`). On anything else a
//! level velocity runs into the hill: the weight's share along a slope and the
//! friction under the body together ate the walk's 9 m/s² from about 15 degrees
//! on, and the round end of a person's capsule mounts a few centimetres of a
//! step and no more. So, once the walk has said where it wants to go:
//!
//! * **On a slope** up to 42 degrees ([`WALKABLE_Y`]) the velocity is laid along the
//!   ground and the weight's share along it is carried, which leaves the walk
//!   the friction it has on the flat and nothing else. The steeper, the slower
//!   ([`Under::pace`]). Steeper ground is a wall, as before.
//! * **At a step** no higher than [`STEP_UP_M`] the body is lifted over the edge
//!   at [`RISE_M_S`], begun early enough that a walk is not held up by it. A
//!   velocity and not a new position, so whatever follows the body - the
//!   camera, the peers, a course's clock - sees it move and not jump.
//! * **Off a step** as low as that, and over the brow of a hill, the body is let
//!   down at no more than [`SINK_M_S`], which the drawn body walks through; a
//!   drop deeper than a step is a fall, as before.
//! * **Beside a wall** the part of the velocity that points into it is left out
//!   ([`beside_the_walls`], #2098), so a body that walks into one at a slant
//!   goes along it.
//! * **On steeper ground** it has no hold ([`FootHooks`], #2167): it slides
//!   down. Where such ground rises on both sides of it, in a cleft of a cliff or
//!   behind a tree that stands on one, it stands on the line in which the two
//!   meet ([`between`]), and walks and jumps there as anywhere.
//!
//! What the body stands on is read off the physics' own contacts. Only a body
//! whose contacts say nothing, one with something close ahead, and one that
//! runs, cast anything.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::sitting::{SitDown, Slips};
use crate::config::rover as cfg;
use crate::pds::{HumanoidParams, LocomotionConfig};
use crate::state::{LiveAvatarRecord, LocalPlayer};
use crate::world_builder::gateway::HeldAtGateway;

/// The steepest ground a body on foot walks up, and stands on without sliding,
/// is 42 degrees; steeper is a wall to it. This is its cosine: the least a
/// walkable ground's normal points up.
const WALKABLE_Y: f32 = 0.743_144_8;

/// The tangent of the same 42 degrees.
const STEEPEST: f32 = 0.900_404;

/// The normal of ground that counts as level (about 1 degree): on it the walk
/// is left exactly as it is.
const LEVEL_Y: f32 = 0.999_85;

/// The ground friction alone holds a standing body on (15 degrees; at avian's
/// default 0.5 it gives way at 26): up to it a body standing still is left to
/// the physics, as it always was.
const HELD_Y: f32 = 0.965_9;

/// The highest step a body on foot walks up, and the deepest it walks down
/// without falling (m).
pub(crate) const STEP_UP_M: f32 = 0.4;

/// The share of its own height a small body steps up (a cat 0.31 m, where a
/// person has the whole of [`STEP_UP_M`]).
const STEP_OF_HEIGHT: f32 = 0.6;

/// How fast a body rises over a step (m/s). Under the 2 m/s at which the
/// avatar engine takes a rise for a leap and draws one, with room for the
/// noise in a peer's played-out positions.
const RISE_M_S: f32 = 1.6;

/// How fast a body comes down off a step, or down the far side of a brow (m/s),
/// at most: under the 2 m/s the avatar engine takes for a fall.
const SINK_M_S: f32 = 1.7;

/// How fast a body may gain or lose height by walking (m/s): what slows a run
/// on a slope, so a runner on a hill is not drawn leaping up it, and stays on
/// the ground going down.
const HEIGHT_M_S: f32 = 1.5;

/// The same down a flight of steps (m/s): off each tread a body is let down at
/// [`SINK_M_S`], and has to be on the next before that one ends.
const STAIRS_M_S: f32 = 1.2;

/// How far apart the ground ahead is felt for a flight going down (m).
const STRIDE_M: f32 = 0.6;

/// The most of them that are felt: enough for the fastest runner on foot.
const MOST_STRIDES: usize = 6;

/// How hard a run slows for a flight going down ahead of it (m/s²): well under
/// what the walk can do, so that it is there in time.
const SLOWS_M_S2: f32 = 5.0;

/// The steepest a flight of steps may be to be walked in one go, each step
/// begun while the body is still on its way over the one before: rise over
/// run (50 degrees). On a steeper one, and on ledges in a wall, the body has to
/// get its middle over a tread before it can take the next.
const STEEPEST_FLIGHT: f32 = 1.2;

/// How many ledges one behind the other are looked over for the step they make
/// together.
const LEDGES: usize = 4;

/// How far off the ground a body is cast ahead from, looking for a step (m),
/// at most; a small one by its own size.
const CLEAR_M: f32 = 0.03;

/// How much slimmer than the body that cast is (m), so that what the body
/// already leans on is in front of it and not in it.
const SLIMMER_M: f32 = 0.01;

/// What a jump or a launch leaves the ground faster than (m/s). A body rising
/// so fast is not on its feet, whatever the last step's contacts say.
const LEAVES_M_S: f32 = 2.2;

/// A step a body is on its way over.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StepUp {
    /// The tread's height in the world (m).
    top: f32,
    /// Where on its edge or its face the body meets it.
    edge: Vec3,
    /// Level, a unit: from the edge in over the tread.
    inward: Vec3,
    /// How high the feet were when the body last stood, before this step and
    /// those it took in one go with it (m).
    from: f32,
    /// How long the body has been at it (s).
    age: f32,
}

/// What a body on foot remembers of the ground from one fixed step to the
/// next (#2036). Required by [`super::HumanoidPreset`]; a harness that takes it
/// away walks its body as it was walked before there were steps.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    /// It stood on something, or was being let down onto it.
    on: bool,
    /// The step it is on its way over.
    step: Option<StepUp>,
    /// The last step it took, until its middle stands over a tread.
    last: Option<StepUp>,
    /// It jumped, and is not on its feet until it comes down.
    jumped: bool,
    /// Where it came to stand on a slope.
    stands: Option<Vec3>,
    /// The fastest it may go down the flight of steps it is on (level, m/s),
    /// until it stands on the ground below the last of them.
    flight: Option<f32>,
    /// The walk ran this step. What it did not run for, [`stand_on_slopes`]
    /// sees to.
    walked: bool,
    /// The way the keys ask for (level, a unit) while it does not get on that
    /// way, and for how long that has been so (s).
    pushes: Option<(Vec3, f32)>,
    /// A wall it walked into turned it aside this step.
    aside: bool,
    /// The wall that last turned its way (its normal: level, a unit), and how
    /// long ago (s).
    beside: Option<(Vec3, f32)>,
    /// It touches what is too steep to stand on and no ground besides (#2167).
    hangs: bool,
    /// The cleft it stood in, and for how many more steps it counts as standing
    /// there.
    cleft: Option<(Cleft, u8)>,
}

/// For how many fixed steps a body stays in a cleft that touches one side of it
/// only, or neither (a tenth of a second): it rocks between the two by a hair's
/// breadth, and a jump asked for in just that step was lost.
const IN_A_CLEFT: u8 = 6;

/// Slower than this along the way it is asked to go, a body does not get on
/// (m/s).
const GETS_ON_M_S: f32 = 0.3;

/// How squarely a body has to walk into a wall it goes along to count as
/// pushing at it all the same: the cosine of 60 degrees.
const PUSHES_AT: f32 = 0.5;

/// For how long it has to push before that counts (s): longer than a body takes
/// to set off from standing.
const PUSHES_S: f32 = 0.3;

/// For how long a lying body keeps its nose along a wall it no longer touches
/// (s): several times as long as it takes to come back to it.
const BESIDE_S: f32 = 0.25;

impl Footing {
    /// What the keys ask for this step, and how fast the body really went
    /// after the last one.
    pub(super) fn asked(&mut self, desired: Vec3, went: Vec3, dt: f32) {
        let aside = std::mem::take(&mut self.aside);
        self.pushes = desired
            .try_normalize()
            .filter(|way| aside || went.dot(*way) < GETS_ON_M_S)
            .map(|way| (way, self.pushes.map_or(0.0, |(_, long)| long) + dt));
        self.beside = self
            .beside
            .map(|(wall, ago)| (wall, ago + dt))
            .filter(|(_, ago)| *ago <= BESIDE_S);
    }

    /// Where a lying body that is asked to go `desired` keeps its nose while it
    /// goes along a wall (level, a unit), and for a moment after it came off it
    /// (#2098). `None` with no wall in that way, or one it meets squarely.
    ///
    /// Turned by every step's own velocity, a dog bounced along: its nose
    /// touched, the wall turned it off, the next steps turned it back in, and
    /// nine times a second the wall took the half of its pace. A person's round
    /// body leans on the wall and stays there.
    pub(super) fn nose_along(&self, desired: Vec3) -> Option<Vec3> {
        let (wall, _) = self.beside?;
        let into = desired.dot(wall);
        let along = desired - wall * into;
        (into < 0.0 && along.length() > 0.1 * desired.length()).then(|| along.normalize())
    }

    /// The way a body pushes that has something in front of it (level, a
    /// unit), once it has done so for a moment: a gateway whose base is too
    /// high to step on opens to that as well (#2074).
    pub(crate) fn pushes(&self) -> Option<Vec3> {
        self.pushes
            .filter(|(_, long)| *long >= PUSHES_S)
            .map(|(way, _)| way)
    }

    /// The walk has this step.
    pub(super) fn walked(&mut self) {
        self.walked = true;
    }

    /// Whether the body is on its feet, on a slope or on its way over a step
    /// included: it can jump from there. A probe straight down from its middle
    /// does not reach the ground of a hill.
    pub(super) fn on_its_feet(&self) -> bool {
        self.on || self.step.is_some()
    }

    /// The body went through an opening (#2101): it is as much on its feet as
    /// it was, and every step, slope and wall it knew of lies behind it.
    pub(crate) fn carried_over(&mut self) {
        *self = Self {
            on: self.on,
            jumped: self.jumped,
            walked: self.walked,
            flight: self.flight,
            ..Self::default()
        };
    }

    /// The body leaves the ground by its own jump.
    pub(super) fn jump(&mut self) {
        *self = Self {
            jumped: true,
            walked: self.walked,
            ..Self::default()
        };
    }
}

/// The world a body on foot stands in.
#[derive(SystemParam)]
pub(super) struct Ground<'w, 's> {
    pub(super) spatial: SpatialQuery<'w, 's>,
    pub(super) sensors: Query<'w, 's, Entity, With<Sensor>>,
    contacts: Option<Res<'w, ContactGraph>>,
    gravity: Option<Res<'w, Gravity>>,
    bodies: Query<'w, 's, &'static RigidBody>,
    owners: Query<'w, 's, &'static ColliderOf>,
    /// The gateway whose window is open (#2074).
    pub(super) gateway: Option<Res<'w, HeldAtGateway>>,
}

impl Ground<'_, '_> {
    /// Gravity's pull (m/s²).
    pub(super) fn pull(&self) -> Vec3 {
        self.gravity
            .as_deref()
            .map_or(Gravity::default().0, |gravity| gravity.0)
    }

    /// Whether the thing `collider` belongs to stays where it is. A body is
    /// not let down gently onto a lift that drops away under it, and does not
    /// step up onto something it could knock over.
    fn is_fixed(&self, collider: Entity) -> bool {
        self.owners
            .get(collider)
            .ok()
            .and_then(|of| self.bodies.get(of.body).ok())
            .is_none_or(|body| body.is_static())
    }

    /// The normals, pointing up out of it, of all the walkable ground `body`
    /// rests on by the last step's contacts.
    fn walkable_contacts(&self, body: Entity) -> Vec<Vec3> {
        self.touched(body, |normal, _| normal.y >= WALKABLE_Y)
    }

    /// The normals, pointing out of it, of every wall `body` leans on: level,
    /// units.
    fn walls(&self, body: Entity) -> Vec<Vec3> {
        let walls = self.touched(body, |normal, _| is_wall(normal));
        walls.into_iter().map(level_unit).collect()
    }

    /// Those of them that stay where they are: what a body can push aside is
    /// pushed, and what moves by itself pushes it. To one that `hangs` on steep
    /// ground that is a wall as well.
    fn fixed_walls(&self, body: Entity, hangs: bool) -> Vec<Vec3> {
        let is_in_the_way =
            |normal: Vec3| is_wall(normal) || (hangs && (0.0..WALKABLE_Y).contains(&normal.y));
        let walls = self.touched(body, |normal, other| {
            is_in_the_way(normal) && self.is_fixed(other)
        });
        walls.into_iter().map(level_unit).collect()
    }

    /// The normals, pointing out of what is touched, of `body`'s contacts of
    /// the last step that are `wanted`, by the normal and what is touched.
    fn touched(&self, body: Entity, wanted: impl Fn(Vec3, Entity) -> bool) -> Vec<Vec3> {
        let mut found = Vec::new();
        let Some(contacts) = self.contacts.as_deref() else {
            return found;
        };
        for pair in contacts.contact_pairs_with(body) {
            if !pair.is_touching() {
                continue;
            }
            // A manifold's normal points from the first collider to the
            // second: turned to point out of the other thing.
            let (other, out) = if pair.collider1 == body {
                (pair.collider2, -1.0)
            } else {
                (pair.collider1, 1.0)
            };
            if self.sensors.contains(other) {
                continue;
            }
            for manifold in &pair.manifolds {
                let normal = manifold.normal * out;
                if wanted(normal, other)
                    && manifold
                        .points
                        .iter()
                        .any(|point| point.penetration > -cfg::BODY_TOUCH_M)
                {
                    found.push(normal);
                }
            }
        }
        found
    }
}

/// What the physics is told of the things a body on foot touches.
///
/// **Steep ground** is nothing for its feet to hold on by (#2167).
///
/// Where it rises on both sides of a body, the body hangs between the two, and
/// each carries the more of its weight the steeper they are: at avian's default
/// friction the two held it harder than the walk can push from about 57 degrees
/// on, whichever way it was to go. To a body that touches nothing else such
/// ground therefore has no friction. It slides it down instead, as it is meant
/// to, and along. One that has ground under it as well keeps what it has.
///
/// **What stands round a seat** lets in who sits down on it, and out again (#2170,
/// [`Slips`]).
///
/// The physics' one set of hooks ([`super::GamePhysics`]), asked about a body on
/// foot alone ([`super::HumanoidPreset`]).
#[derive(SystemParam)]
pub(super) struct FootHooks<'w, 's> {
    on_foot: Query<'w, 's, &'static Footing, With<super::HumanoidPreset>>,
    sits: Option<Res<'w, SitDown>>,
    local: Query<'w, 's, (), With<LocalPlayer>>,
}

/// A floor one stands on is never in them by more than this (m).
const IN_THE_FLOOR: f32 = 0.06;

/// Has `pair` let who touches it, its `out` the sign of its normals out of the other
/// thing, `slip` past a seat's furniture; its floor stays a floor.
fn slip(pair: &mut ContactPair, out: f32, slips: Slips) {
    for manifold in &mut pair.manifolds {
        let floor = manifold.normal.y * out > WALKABLE_Y;
        for point in &mut manifold.points {
            if floor && point.penetration < IN_THE_FLOOR {
                continue;
            }
            let depth = match slips {
                Slips::No => point.penetration,
                // Well off it.
                Slips::In => point.penetration.min(-1.0),
                // Right at it: no deeper in, and nothing pushes them out.
                Slips::Out => point.penetration.min(0.0),
            };
            // The physics goes on from the base one while little moves.
            (point.penetration, point.base_penetration) = (depth, depth);
        }
    }
}

impl CollisionHooks for FootHooks<'_, '_> {
    fn modify_contacts(&self, pair: &mut ContactPair, _commands: &mut Commands) -> bool {
        let slips = self.sits.as_deref().map_or(Slips::No, SitDown::slips);
        if slips != Slips::No {
            let sits = |body: Entity| self.local.contains(body) && self.on_foot.contains(body);
            if sits(pair.collider1) {
                slip(pair, -1.0, slips);
            } else if sits(pair.collider2) {
                slip(pair, 1.0, slips);
            }
        }
        let hangs = |body: Entity| self.on_foot.get(body).is_ok_and(|footing| footing.hangs);
        let out = if hangs(pair.collider1) {
            -1.0
        } else if hangs(pair.collider2) {
            1.0
        } else {
            return true;
        };
        for manifold in &mut pair.manifolds {
            if manifold.normal.y * out < WALKABLE_Y {
                manifold.friction = 0.0;
            }
        }
        true
    }
}

/// The bottom of a cleft, were it filled up to the body that hangs in it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cleft {
    /// Its normal, which points up.
    ground: Vec3,
    /// The way along it (level, a unit); nothing where it is shut in all round.
    along: Option<Vec3>,
}

/// The cleft a body stands in that touches nothing but `faces` too steep for it
/// (by their normals, #2167). `None` where they let it slide on down, as one
/// alone does, and two that meet in a line steeper than a slope one walks.
///
/// The body hangs over the bottom of such a cleft - a person by 12 cm between two
/// slopes of 45 degrees, by 30 between two of 60 - so that no probe under its feet
/// finds any ground there.
fn between(faces: &[Vec3]) -> Option<Cleft> {
    // Two contacts with one flat face differ in their last digits.
    let is_free = |way: &Vec3| faces.iter().all(|face| face.dot(*way) >= -0.02);
    if is_free(&Vec3::NEG_Y) {
        return None;
    }
    // The steepest way down they leave is straight down one of them, or along the
    // line in which two of them meet.
    let down = faces.iter().map(|face| *face * face.y - Vec3::Y);
    let along = faces.iter().enumerate().flat_map(|(at, one)| {
        faces[at + 1..].iter().map(|other| {
            let line = one.cross(*other);
            if line.y > 0.0 { -line } else { line }
        })
    });
    let steepest = down
        .chain(along)
        .filter(|way| way.length_squared() > 1e-3)
        .map(Vec3::normalize)
        .filter(is_free)
        .min_by(|a, b| a.y.total_cmp(&b.y));
    let Some(way) = steepest else {
        return Some(Cleft {
            ground: Vec3::Y,
            along: None,
        });
    };
    let ground = (Vec3::Y - way * way.y).normalize_or_zero();
    (ground.y >= WALKABLE_Y).then(|| Cleft {
        ground,
        along: way.with_y(0.0).try_normalize(),
    })
}

/// Whether what has this `normal` is a wall to lean on.
fn is_wall(normal: Vec3) -> bool {
    normal.y.abs() < 0.3
}

/// A wall's normal, level and a unit.
fn level_unit(normal: Vec3) -> Vec3 {
    normal.with_y(0.0).normalize()
}

/// The level velocity nearest to `level` that runs into none of `walls` (level
/// units, pointing out of them): itself with none in the way, along the one
/// that leaves it the most, and nothing at all in a corner.
fn along_the_walls(level: Vec3, walls: &[Vec3]) -> Vec3 {
    // Two contacts with one flat wall differ in their last digits.
    let least = -0.01 * level.length();
    let is_free = |v: Vec3| walls.iter().all(|wall| wall.dot(v) >= least);
    if walls.iter().all(|wall| wall.dot(level) >= 0.0) {
        return level;
    }
    walls
        .iter()
        .filter(|wall| wall.dot(level) < 0.0)
        .map(|wall| level - *wall * wall.dot(level))
        .filter(|along| is_free(*along))
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or(Vec3::ZERO)
}

/// One body on foot, as the physics has it at the start of a fixed step.
pub(super) struct Walker<'a> {
    pub(super) entity: Entity,
    pub(super) params: &'a HumanoidParams,
    pub(super) at: Vec3,
    pub(super) rotation: Quat,
}

impl Walker<'_> {
    /// The height of its feet in the world: its collider's bottom.
    fn feet(&self) -> f32 {
        self.at.y - self.params.total_height() * 0.5
    }

    fn radius(&self) -> f32 {
        self.params.capsule_radius.0.max(0.05)
    }

    /// The highest step it walks up (m).
    fn step_up(&self) -> f32 {
        step_up(self.params)
    }

    /// How far a lying body's ends are from its middle (m); 0 for one that
    /// stands on it.
    fn reach(&self) -> f32 {
        if self.params.is_lying() {
            self.params.capsule_length.0 * 0.5 + self.params.capsule_ahead().abs()
        } else {
            0.0
        }
    }

    /// The radius of the ball the ground is felt with (m).
    fn ball(&self) -> f32 {
        (self.radius() * 0.06).clamp(0.01, 0.02)
    }

    /// What is straight under or over `at`: a small ball dropped from `above`
    /// over the feet to `below` under them. Its height in the world, its normal
    /// and what it belongs to.
    ///
    /// A ball and not a ray, as the jump's own probe (#1544).
    fn drop(
        &self,
        ground: &Ground,
        filter: &SpatialQueryFilter,
        at: Vec3,
        above: f32,
        below: f32,
    ) -> Option<Surface> {
        let ball = self.ball();
        let origin = Vec3::new(at.x, self.feet() + above + ball, at.z);
        let config = ShapeCastConfig {
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(above + below)
        };
        ground
            .spatial
            .cast_shape(
                &Collider::sphere(ball),
                origin,
                Quat::IDENTITY,
                Dir3::NEG_Y,
                &config,
                filter,
            )
            .map(|hit| Surface {
                height: hit.point1.y,
                normal: hit.normal1,
                collider: hit.entity,
            })
    }
}

/// The highest step a body wearing `params` walks up (m).
pub(crate) fn step_up(params: &HumanoidParams) -> f32 {
    STEP_UP_M.min(params.stand_height() * STEP_OF_HEIGHT)
}

/// What a [`Walker::drop`] came down on.
#[derive(Clone, Copy, Debug)]
struct Surface {
    height: f32,
    normal: Vec3,
    collider: Entity,
}

/// What is under a body this step.
#[derive(Debug, Default)]
pub(super) struct Under {
    /// It is on its feet.
    on: bool,
    /// The walkable ground it touches, by its normals.
    contacts: Vec<Vec3>,
    /// The cleft it stands in, whose bottom is the ground under `contacts`
    /// then: nothing there holds it by friction.
    cleft: Option<Cleft>,
    /// For a body on its feet that touches nothing: how far under them the
    /// ground is (m), and its normal.
    below: Option<(f32, Vec3)>,
}

/// How steeply a level way `along` rises over ground with this `normal`: its
/// tangent, positive uphill.
fn grade(normal: Vec3, along: Vec3) -> f32 {
    -(along.x * normal.x + along.z * normal.z) / normal.y
}

/// The part of the weight `pull` that runs down ground with this `normal`,
/// turned round: what a body has to be given each second to stay where it is.
fn carried(pull: Vec3, normal: Vec3) -> Vec3 {
    normal * pull.dot(normal) - pull
}

impl Under {
    /// Read the ground under `walker`, moving at `velocity`.
    pub(super) fn read(
        ground: &Ground,
        walker: &Walker,
        filter: &SpatialQueryFilter,
        footing: &mut Footing,
        velocity: Vec3,
    ) -> Self {
        let contacts = ground.walkable_contacts(walker.entity);
        let steep = if contacts.is_empty() {
            ground.touched(walker.entity, |_, _| true)
        } else {
            Vec::new()
        };
        // Over a step it leans on the edge alone for a while, and is lifted there.
        footing.hangs = !steep.is_empty() && footing.step.is_none();
        if velocity.y > LEAVES_M_S || (footing.jumped && velocity.y > 0.5) {
            footing.on = false;
            footing.step = None;
            footing.cleft = None;
            return Self::default();
        }
        if !contacts.is_empty() {
            footing.jumped = false;
            footing.on = true;
            footing.cleft = None;
            return Self {
                on: true,
                contacts,
                ..Self::default()
            };
        }
        let stood = footing.cleft.take();
        footing.cleft = between(&steep)
            .map(|cleft| (cleft, IN_A_CLEFT))
            .or_else(|| stood.and_then(|(cleft, left)| Some((cleft, left.checked_sub(1)?))));
        if let Some((cleft, _)) = footing.cleft {
            footing.jumped = false;
            footing.on = true;
            return Self {
                on: true,
                contacts: vec![cleft.ground],
                cleft: Some(cleft),
                below: None,
            };
        }
        // Off its contacts for a step or two, or on its way down off a step:
        // still on its feet while the ground is no further down than a step.
        if !footing.on {
            return Self::default();
        }
        let step = walker.step_up() + 0.02;
        let way = velocity.with_y(0.0).try_normalize();
        // A probe that comes down on the very edge of a tread reads a slope no
        // one walks: the tread is a hand's breadth on, or back.
        let find = |at: Vec3, deep: f32| {
            [0.0, 0.05, -0.05].into_iter().find_map(|aside| {
                walker
                    .drop(
                        ground,
                        filter,
                        at + way.unwrap_or(Vec3::X) * aside,
                        0.05,
                        deep,
                    )
                    .filter(|under| under.normal.y >= WALKABLE_Y && ground.is_fixed(under.collider))
                    .map(|under| (walker.feet() - under.height, under.normal))
            })
        };
        // A lying body turning round on a slope comes off the end it lay on:
        // its middle is over the ground by as much as the slope falls to there.
        let reach = walker.reach();
        let below = find(walker.at, step + reach * STEEPEST)
            .filter(|(gap, normal)| {
                let falls = (1.0 - normal.y * normal.y).max(0.0).sqrt() / normal.y;
                *gap <= step + reach * falls
            })
            // Going down a flight of steps a body's middle is over the next
            // tread but one when its heel leaves the first.
            .or_else(|| find(walker.at - way? * (reach + walker.radius() * 0.6), step))
            // And a long body's is over one several further down.
            .or_else(|| {
                footing.flight?;
                find(walker.at, step + reach * STEEPEST_FLIGHT)
            });
        footing.on = below.is_some() || footing.step.is_some();
        Self {
            on: footing.on,
            contacts,
            cleft: None,
            below,
        }
    }

    /// The ground a level way `along` has to go by: of all it touches, what
    /// rises the most that way, so that the body presses into none of it.
    fn governing(&self, along: Vec3) -> Option<Vec3> {
        self.contacts
            .iter()
            .copied()
            // Of two that rise alike, the leveller.
            .max_by(|a, b| {
                grade(*a, along)
                    .total_cmp(&grade(*b, along))
                    .then(a.y.total_cmp(&b.y))
            })
            .or(self.below.map(|(_, normal)| normal))
    }

    /// The share of its speed on the flat a body walks at, wanting to go
    /// `desired` (level, m/s) on this ground. Exactly 1 on level ground.
    ///
    /// Along the slope it goes at its flat speed times the slope's cosine, so
    /// 40 degrees are climbed at three quarters of the pace, and never faster
    /// than [`HEIGHT_M_S`] up or down, which only a run comes to.
    pub(super) fn pace(
        &self,
        ground: &Ground,
        walker: &Walker,
        filter: &SpatialQueryFilter,
        footing: &mut Footing,
        desired: Vec3,
    ) -> f32 {
        let flight = footing.flight.take();
        let speed = desired.length();
        if !self.on || speed <= 0.0 {
            return 1.0;
        }
        let way = desired / speed;
        let mut share = 1.0;
        if let Some(normal) = self.governing(way)
            && normal.y < LEVEL_Y
        {
            let rise = grade(normal, way);
            let flat = 1.0 / (1.0 + rise * rise);
            share = if rise > 0.0 { flat } else { flat.sqrt() };
            if speed * share * rise.abs() > HEIGHT_M_S {
                share = HEIGHT_M_S / (speed * rise.abs());
            }
        }
        // Going down a flight of steps, whose treads are level: by how far the
        // ground falls away stride after stride, looking as far ahead as this
        // speed needs to have slowed in time. As far at the second of two
        // strides as at the first is a single step down, or a ledge, and slows
        // nobody.
        let falls = |strides: usize| {
            let ahead = STRIDE_M * strides as f32;
            walker
                .drop(
                    ground,
                    filter,
                    walker.at + way * ahead,
                    0.05,
                    (ahead + walker.reach()) * STEEPEST_FLIGHT + STEP_UP_M,
                )
                .map_or(0.0, |s| walker.feet() - s.height)
        };
        // The fastest one may still go with the flight `off` metres away, to be
        // at `then` on it.
        let still = |then: f32, off: f32| (then * then + 2.0 * SLOWS_M_S2 * off).sqrt();
        if speed <= STAIRS_M_S / STEEPEST_FLIGHT {
            return share;
        }
        let mut here = falls(1);
        // Over the last steps the ground ahead is level again, and the body
        // still has to come down to it.
        let mut most = flight.filter(|_| here > 0.06);
        footing.flight = most;
        for strides in 1..=MOST_STRIDES {
            let off = STRIDE_M * (strides - 1) as f32;
            if speed <= still(STAIRS_M_S / STEEPEST_FLIGHT, off) {
                break;
            }
            let next = falls(strides + 1);
            if here > 0.06 && next > here + 0.06 {
                // With no more than its first edge in the first stride, that
                // stride says little of how steep it is. A lying body's middle
                // is over the steps its hind end still has to come down.
                let over = STRIDE_M * (strides + 1) as f32 + walker.reach();
                let fall = ((next - here) / STRIDE_M).max(next / over);
                let down = still(STAIRS_M_S / fall, off);
                most = Some(down);
                if strides == 1 {
                    footing.flight = most;
                }
                break;
            }
            here = next;
        }
        if let Some(most) = most {
            share = share.min(most / speed);
        }
        share
    }
}

/// What the walk asks of one fixed step.
#[derive(Clone, Copy)]
pub(super) struct Asked {
    /// The velocity as the walk left it: its level part the walk's own, its
    /// height the physics'.
    pub(super) velocity: Vec3,
    /// Where the keys point (level, m/s), or nothing with no key held.
    pub(super) desired: Vec3,
    /// How fast the body went (level, m/s) before the walk had this step, and
    /// the record's rates it was changed at.
    pub(super) current: Vec3,
    pub(super) rates: (f32, f32),
    pub(super) dt: f32,
}

/// The velocity that takes a body over the ground under it, for what the walk
/// asked - and `None` to leave the walk's own exactly as it is, which on level
/// ground with nothing in the way is always.
pub(super) fn over_the_ground(
    ground: &Ground,
    walker: &Walker,
    filter: &SpatialQueryFilter,
    footing: &mut Footing,
    under: &Under,
    asked: Asked,
) -> Option<Vec3> {
    if let Some(over) = over_a_step(ground, walker, filter, footing, under, asked) {
        return Some(over);
    }
    let beside = beside_the_walls(ground, walker, footing, asked);
    // In a cleft the one way is along it. Its sides may be walls, which both lean
    // in over a way up it: turned along each, none would be left.
    let velocity = match under.cleft {
        Some(Cleft {
            along: Some(way), ..
        }) => (way * way.dot(asked.velocity)).with_y(asked.velocity.y),
        Some(_) => asked.velocity,
        None => beside,
    };
    on_the_ground(ground, walker, footing, under, Asked { velocity, ..asked })
        .or_else(|| (velocity != asked.velocity).then_some(velocity))
}

/// What the walk asked, turned along the wall the body walks into (#2098).
/// Asked for anew each step, the part of it that points into the wall was
/// stopped by the wall each step, and the friction of so hard a push held the
/// body to it: at 45 degrees a person went along a wall at 0.02 m/s, and one
/// who jumped against it hung there half their weight.
///
/// The way is turned and the walk's step taken again, in place of cutting the
/// part out of what the step left: from standing, that is too little to
/// overcome the ground's own friction where the way meets the wall squarely.
fn beside_the_walls(ground: &Ground, walker: &Walker, footing: &mut Footing, asked: Asked) -> Vec3 {
    let Some(way) = asked.desired.try_normalize() else {
        return asked.velocity;
    };
    let walls = ground.fixed_walls(walker.entity, footing.hangs);
    let along = along_the_walls(asked.desired, &walls);
    if along == asked.desired {
        return asked.velocity;
    }
    footing.aside = walls.iter().any(|wall| wall.dot(way) < -PUSHES_AT);
    footing.beside = walls
        .iter()
        .min_by(|a, b| a.dot(way).total_cmp(&b.dot(way)))
        .map(|wall| (*wall, 0.0));
    let level =
        super::humanoid::land_velocity_step(asked.current, along, true, asked.rates, asked.dt);
    along_the_walls(level, &walls).with_y(asked.velocity.y)
}

/// The velocity of a body at a step, or on its way over one.
fn over_a_step(
    ground: &Ground,
    walker: &Walker,
    filter: &SpatialQueryFilter,
    footing: &mut Footing,
    under: &Under,
    asked: Asked,
) -> Option<Vec3> {
    if !under.on || asked.desired.length_squared() == 0.0 {
        footing.step = None;
        return None;
    }
    let level = asked.velocity.with_y(0.0);
    let speed = level.length();
    let step = Stepping {
        ground,
        walker,
        filter,
        way: asked.desired.normalize(),
        speed,
    };
    let over = step.over(footing, asked.dt)?;
    footing.stands = None;
    let slower = over
        .level_most
        .filter(|most| speed > *most)
        .map_or(1.0, |most| most / speed);
    // The step's own gravity comes on top: given back, so the rise is the one
    // asked for.
    Some((level * slower).with_y(over.rise - ground.pull().y * asked.dt))
}

/// The velocity that keeps a body on the slope it is on, or lets it down onto
/// the ground a little way under it.
fn on_the_ground(
    ground: &Ground,
    walker: &Walker,
    footing: &mut Footing,
    under: &Under,
    asked: Asked,
) -> Option<Vec3> {
    if !under.on {
        return None;
    }
    let Asked {
        velocity,
        desired,
        dt,
        ..
    } = asked;
    let stood = footing.stands.take();
    let pull = ground.pull();
    let level = velocity.with_y(0.0);
    let speed = level.length();

    if under.contacts.is_empty() {
        let (gap, normal) = under.below?;
        // How far down it has to go to touch it: a round foot rests on a slope
        // a little uphill of its middle.
        let gap = (gap - walker.radius() * (1.0 / normal.y - 1.0)).max(0.0);
        // On level ground the physics settles the millimetres itself. What is so
        // near may also be the tread the heel is just leaving, with the next
        // one further down: no fall comes of that either.
        if gap <= 0.02 && normal.y >= LEVEL_Y {
            let falls = velocity.y + pull.y * dt < -SINK_M_S;
            return falls.then(|| level.with_y(-SINK_M_S - pull.y * dt));
        }
        // Down at once and evenly, as it goes up a step.
        let follows = grade(normal, level).min(0.0);
        let sinks = follows.min(-gap * 20.0).max(-SINK_M_S);
        return Some(level.with_y(sinks - pull.y * dt));
    }

    let mut level = level;
    let normal = if desired.length_squared() > 0.0 {
        under.governing(level)?
    } else {
        // Standing, or stopping: on the levellest thing it touches.
        let levellest = under
            .contacts
            .iter()
            .copied()
            .max_by(|a, b| a.y.total_cmp(&b.y))?;
        if levellest.y >= HELD_Y && under.cleft.is_none() {
            return None;
        }
        // The weight is given back once a step and pulls all through it, so a
        // standing body would creep by a centimetre or two a second: it is
        // held to where it came to stand.
        if speed < 0.05 {
            let stands = stood
                .filter(|stands| stands.distance(walker.at) < 0.1)
                .unwrap_or(walker.at);
            footing.stands = Some(stands);
            level = ((stands - walker.at).with_y(0.0) * 8.0).clamp_length_max(0.04);
        }
        levellest
    };
    if normal.y >= LEVEL_Y {
        return None;
    }
    Some(level.with_y(grade(normal, level)) + carried(pull, normal) * dt)
}

/// A body looking for, or on its way over, a step.
struct Stepping<'a, 'w, 's> {
    ground: &'a Ground<'w, 's>,
    walker: &'a Walker<'a>,
    filter: &'a SpatialQueryFilter,
    /// Where the keys point: level, a unit.
    way: Vec3,
    /// How fast the body goes (level, m/s).
    speed: f32,
}

/// What a body finds ahead of it.
enum Ahead {
    Nothing,
    /// Something that is no step it can take.
    Shut,
    /// A step, and how far off it is (m).
    Step(StepUp, f32),
}

/// What a body came against, looked at more closely.
enum Met {
    /// No step it can take.
    Wall,
    /// A step, and how far off it is (m).
    Step(StepUp, f32),
    /// A ledge whose top is at `top` and `off` away (m), with no room on it
    /// before the next riser.
    Ledge { top: f32, off: f32 },
}

/// How a body goes over a step.
struct Over {
    /// Its rise (m/s).
    rise: f32,
    /// The fastest it may go meanwhile, so that it does not press into the
    /// step's face: friction there would hold it down.
    level_most: Option<f32>,
}

impl Stepping<'_, '_, '_> {
    /// The rise over the step the body is at, if it is at one.
    fn over(&self, footing: &mut Footing, dt: f32) -> Option<Over> {
        let feet = self.walker.feet();
        let radius = self.walker.radius();
        if let Some(step) = footing.step.as_mut() {
            step.age += dt;
            let past = (self.walker.at - step.edge).dot(step.inward);
            // A lying body's front end is what comes over the edge.
            let reach = self.walker.reach() + radius;
            // The rest it rolls over on its round end, which a small one does
            // over little: a corgi stood before a kerb of 3 cm (#2128).
            let rest = (radius * 0.2).min(0.03);
            let there = past + reach > radius * 1.1 && feet > step.top - rest;
            if there || step.age > 1.0 || step.inward.dot(self.way) < 0.2 {
                footing.last = Some(*step);
                footing.step = None;
            }
        }
        let found = self.find();
        let mut gap = None;
        if let Some((mut step, off)) = found
            && let Some(from) = self.may_take(footing, &step)
        {
            step.from = from;
            match footing.step.as_mut() {
                Some(current) => {
                    if step.top > current.top + 0.01 {
                        footing.last = Some(*current);
                        footing.step = Some(step);
                    }
                    gap = Some(off);
                }
                // Begun when it takes as long to reach it as to rise over it.
                None if off <= self.speed * (step.top - feet) / RISE_M_S + 0.03 => {
                    footing.step = Some(step);
                    gap = Some(off);
                }
                None => {}
            }
        }
        let step = footing.step?;
        let left = step.top + 0.005 - feet;
        Some(Over {
            rise: (left * 20.0).clamp(-SINK_M_S, RISE_M_S),
            level_most: gap
                .filter(|_| left > 0.02)
                .map(|gap| gap * RISE_M_S / left + 0.1),
        })
    }

    /// Whether a step may be taken from where the body is, and from what
    /// height it then began ([`StepUp::from`]): from the ground, from a tread
    /// its middle stands over, or as the next of a flight that is not too
    /// steep or no higher in all than one step. Otherwise a body would run up
    /// any wall with ledges in it.
    fn may_take(&self, footing: &mut Footing, step: &StepUp) -> Option<f32> {
        let feet = self.walker.feet();
        let Some(last) = footing.step.or(footing.last) else {
            return Some(feet);
        };
        if (step.top - last.top).abs() < 0.01 {
            return Some(last.from);
        }
        if self
            .walker
            .drop(self.ground, self.filter, self.walker.at, 0.03, 0.05)
            .is_some()
        {
            footing.last = None;
            return Some(feet);
        }
        let run = (step.edge - last.edge).dot(step.inward);
        (step.top < last.top
            || step.top - last.top <= STEEPEST_FLIGHT * run
            || step.top - last.from <= self.walker.step_up() + 0.02)
            .then_some(last.from)
    }

    /// What the head of a standing body at `at` meets within `reach` (m).
    fn head_meets(&self, at: Vec3, ahead: Dir3, reach: f32) -> Option<ShapeHitData> {
        let radius = self.walker.radius();
        let head = self.walker.params.total_height() * 0.5 - radius;
        let config = ShapeCastConfig {
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(reach)
        };
        self.ground.spatial.cast_shape(
            &Collider::sphere(radius - SLIMMER_M),
            at + Vec3::Y * head,
            Quat::IDENTITY,
            ahead,
            &config,
            self.filter,
        )
    }

    /// The step in the body's way, if there is one it can take, and how far
    /// off it is (m).
    ///
    /// A body that walks slantwise into a wall goes along it, so with the way
    /// shut the steps along the walls it leans on are looked for as well: up a
    /// stair beside its cheek, up a passage at a slant.
    fn find(&self) -> Option<(StepUp, f32)> {
        let at = self.walker.at;
        match self.look(self.way, at) {
            Ahead::Nothing => None,
            Ahead::Step(step, off) => Some((step, off)),
            Ahead::Shut => {
                let mut ways: Vec<(Vec3, Vec3)> = self
                    .ground
                    .walls(self.walker.entity)
                    .into_iter()
                    .filter(|wall| wall.dot(self.way) < -0.02)
                    .map(|wall| (self.way - wall * wall.dot(self.way), wall))
                    .filter(|(along, _)| along.length() > 0.2)
                    .collect();
                // Along the one that turns the body aside the least: a riser
                // it leans on is a wall as well.
                ways.sort_by(|a, b| b.0.length().total_cmp(&a.0.length()));
                ways.into_iter().find_map(|(along, wall)| {
                    match self.look(along.normalize(), at + wall * SLIMMER_M) {
                        Ahead::Step(step, off) => Some((step, off)),
                        Ahead::Nothing | Ahead::Shut => None,
                    }
                })
            }
        }
    }

    /// The body, a little slimmer, cast from `from`.
    fn cast(&self, from: Vec3, toward: Dir3, reach: f32) -> Option<ShapeHitData> {
        let config = ShapeCastConfig {
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(reach)
        };
        self.ground.spatial.cast_shape(
            &super::preset::on_foot_collider(self.walker.params, SLIMMER_M),
            from,
            self.walker.rotation,
            toward,
            &config,
            self.filter,
        )
    }

    /// What is ahead of a body at `at` that goes `way` (level, a unit).
    fn look(&self, way: Vec3, at: Vec3) -> Ahead {
        let Ok(ahead) = Dir3::new(way) else {
            return Ahead::Nothing;
        };
        let radius = self.walker.radius();
        let clear = CLEAR_M.min(radius * 0.15);
        let reach = self.speed * self.walker.step_up() / RISE_M_S + 0.05 + radius * 0.6;
        match self.cast(at + Vec3::Y * clear, ahead, reach) {
            None => Ahead::Nothing,
            Some(hit) => self
                .step_at(ahead, at, clear, &hit)
                .map_or(Ahead::Shut, |(step, off)| Ahead::Step(step, off)),
        }
    }

    /// The step at `hit`, which a body at `at` that goes `ahead` came against
    /// `clear` over its feet, and how far off it is (m).
    ///
    /// A ledge too narrow to stand on, with a riser behind it, is no step of
    /// its own: the two are one, as high as the riser is - a kerb before a
    /// boardwalk, a plinth under a sill.
    fn step_at(
        &self,
        ahead: Dir3,
        at: Vec3,
        clear: f32,
        hit: &ShapeHitData,
    ) -> Option<(StepUp, f32)> {
        let (mut hit, mut over, mut first) = (*hit, f32::NEG_INFINITY, None);
        for _ in 0..LEDGES {
            match self.meets(ahead, at, clear, &hit, over) {
                Met::Wall => break,
                Met::Step(step, off) => return Some((step, first.unwrap_or(off))),
                Met::Ledge { top, off } => {
                    first = first.or(Some(off));
                    over = top;
                    let up = Vec3::Y * (top - self.walker.feet() + 0.02);
                    let reach = hit.distance + self.walker.radius();
                    hit = self.cast(at + up, ahead, reach)?;
                }
            }
        }
        None
    }

    /// What the body came against at `hit`, if it is higher than `over`: see
    /// [`Self::step_at`].
    fn meets(&self, ahead: Dir3, at: Vec3, clear: f32, hit: &ShapeHitData, over: f32) -> Met {
        let Self {
            ground,
            walker,
            filter,
            ..
        } = *self;
        let way = *ahead;
        let radius = walker.radius();
        let feet = walker.feet();
        let most = walker.step_up();
        let into = Vec3::new(-hit.normal1.x, 0.0, -hit.normal1.z);
        let inward = if into.length_squared() > 0.01 {
            into.normalize()
        } else {
            way
        };
        if inward.dot(way) < 0.2 {
            return Met::Wall;
        }
        // The tread, a little way in from the edge.
        let edge = hit.point1;
        let beside = walker.ball() + 0.005;
        let drop = |at: Vec3| walker.drop(ground, filter, at, most + 0.05, 0.1);
        // The smaller the body, the lower the step that is a wall to its round
        // end, and the less way there is to see that it rises at once.
        let near = ((radius - 0.04) * 0.1).clamp(0.005, 0.02);
        // A round edge is met below its top: there the tread begins further in.
        let Some((onto, tread)) = [near, radius * 0.3].into_iter().find_map(|onto| {
            drop(edge + inward * onto)
                .filter(|tread| tread.normal.y >= WALKABLE_Y)
                .map(|tread| (onto, tread))
        }) else {
            return Met::Wall;
        };
        let high = tread.height - feet;
        if high <= 0.01
            || high > most + 0.02
            || tread.height <= over + 0.01
            || !ground.is_fixed(tread.collider)
        {
            return Met::Wall;
        }
        // A slope rises too: a step does it at once, a rounded one within a
        // hand's breadth.
        let at_once = |beside: f32| {
            let foot = drop(edge - inward * beside).map_or(feet, |s| s.height);
            tread.height - foot >= STEEPEST_FLIGHT * (onto + beside)
        };
        if !at_once(beside) && !at_once(radius * 0.3) {
            return Met::Wall;
        }
        // The body is round underneath and meets a low edge under itself,
        // which the lifted cast is not as near to.
        let reaches = |radius: f32, high: f32| {
            let high = high.clamp(0.0, radius);
            (high * (2.0 * radius - high)).sqrt()
        };
        let nearer = reaches(radius, high) - reaches(radius - SLIMMER_M, high - clear - SLIMMER_M);
        let off = (hit.distance - nearer).max(0.0);
        let top = tread.height;
        // Ground on the far side, and not the top edge of a board.
        let deeper = (radius * 0.4).max(0.08);
        let Some(far) = drop(edge + inward * deeper) else {
            return Met::Wall;
        };
        let rises = far.height - top;
        if rises.abs() > deeper * STEEPEST + 0.02 {
            return if rises > 0.0 {
                Met::Ledge { top, off }
            } else {
                Met::Wall
            };
        }
        // Room for the body over it: straight up, a little way in - a flight's
        // next riser is no further - and for its head all the way.
        let up = Vec3::Y * (high + 0.02);
        if self.cast(at, Dir3::Y, up.y).is_some() {
            return Met::Wall;
        }
        let shut = |ahead: Dir3| {
            self.cast(at + up, ahead, hit.distance + radius * 0.5)
                .or_else(|| {
                    (!walker.params.is_lying())
                        .then(|| self.head_meets(at + up, ahead, hit.distance + radius * 1.5))
                        .flatten()
                })
        };
        if let Some(wall) = shut(ahead) {
            let Some(wall) = wall.normal1.with_y(0.0).try_normalize() else {
                return Met::Wall;
            };
            if wall.dot(inward) < -0.5 {
                return Met::Ledge { top, off };
            }
            // A wall beside the step, and not one that stands on it: over the
            // step the body goes on along it.
            let along = way - wall * wall.dot(way);
            let on = Dir3::new(along).ok().filter(|_| along.length() >= 0.2);
            if on.is_none_or(|on| shut(on).is_some()) {
                return Met::Wall;
            }
        }
        let step = StepUp {
            top,
            edge,
            inward,
            from: feet,
            age: 0.0,
        };
        Met::Step(step, off)
    }
}

/// Keep a body that stands on a slope standing while the walk is stood down
/// for it - a text field focused, a dialog open: from about 26 degrees on the
/// friction under it does not. Straight after the walk, and only for a step the
/// walk did not run.
#[allow(clippy::type_complexity)]
pub(super) fn stand_on_slopes(
    live: Res<LiveAvatarRecord>,
    time: Res<Time<Fixed>>,
    ground: Ground,
    mut bodies: Query<
        (
            Entity,
            &mut LinearVelocity,
            &Position,
            &Rotation,
            &mut Footing,
            Option<&super::flight::Flight>,
        ),
        (With<LocalPlayer>, With<super::HumanoidPreset>),
    >,
) {
    let LocomotionConfig::Humanoid(p) = &live.0.locomotion else {
        return;
    };
    let Ok((entity, mut velocity, at, rotation, mut footing, flight)) = bodies.single_mut() else {
        return;
    };
    if std::mem::take(&mut footing.walked) {
        return;
    }
    footing.pushes = None;
    if flight.is_some_and(|f| f.mode().airborne()) {
        return;
    }
    let walker = Walker {
        entity,
        params: p,
        at: at.0,
        rotation: rotation.0,
    };
    let filter = super::ground_ray_filter(entity, ground.sensors.iter());
    let under = Under::read(&ground, &walker, &filter, &mut footing, velocity.0);
    let steep = under
        .contacts
        .iter()
        .copied()
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .is_some_and(|normal| normal.y < HELD_Y || under.cleft.is_some());
    if !steep {
        footing.step = None;
        return;
    }
    let dt = time.delta_secs().max(1e-4);
    let current = Vec3::new(velocity.x, 0.0, velocity.z);
    let rates = (p.acceleration.0, p.stop_damping.0);
    let stopping = super::humanoid::land_velocity_step(current, Vec3::ZERO, false, rates, dt);
    let asked = Asked {
        velocity: stopping.with_y(velocity.y),
        desired: Vec3::ZERO,
        current,
        rates,
        dt,
    };
    if let Some(stands) = over_the_ground(&ground, &walker, &filter, &mut footing, &under, asked) {
        velocity.0 = stands;
    }
}
