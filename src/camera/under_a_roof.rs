//! Under a roof the camera stands inside with the person (#2109).
//!
//! The orbit rests 12 m behind a body and 5 m up, and until now only the
//! ground kept it out. Whoever walked into a house, a burrow or a cave saw its
//! roof from outside and never the room they stood in. Now the camera comes in
//! while they are under a roof, near enough that nothing solid stands between
//! it and them, and goes back to the distance they had chosen when they are
//! out again.
//!
//! **Under the open sky nothing pulls the camera in.** That is the owner's
//! word of #872: a camera drawn in by whatever stands in its way zooms at
//! every ridge. So the question is not whether something is in the way but
//! whether there is any place outside to see the body from. There is none
//! where a roof is over it and, from its middle up along the angle a camera
//! looks down from ([`cfg::ROOF_LOOK_UP`]), nearly every way round it is shut
//! ([`Around`]). A tree, a lantern, a market stall, a bus stop, an arch, a
//! bridge and the eaves of a house leave most ways open, and a hall as high as
//! a hill leaves nearly all of them: there the camera stays out as it always
//! did.
//!
//! **What it costs** is one ray a frame - the roof and the ways round are felt
//! in turn - and, only while indoors or on the way out, one ball from the
//! body toward the camera. A slow frame feels more of them at once, so how
//! soon a roof is noticed does not hang on the frame rate; and a body set down
//! somewhere new has all of them felt on its first frame, so an arrival in a
//! cave begins in the cave.
//!
//! **How it moves** ([`UnderARoof::follow`]). In, quickly: a wall before the
//! lens is worse than a brisk move. A limit that slides, as when one walks
//! along a slanting wall, is followed at once, and only one that leaps is
//! eased. Out, slowly, and only after nothing has held it for a moment
//! ([`cfg::ROOF_HOLD_S`]), so a wall with openings does not pump it. Every
//! move is a critically damped one worked out exactly for the length of the
//! frame.
//!
//! **Out of the door** ([`Phase::Leaving`]) the camera follows the body
//! through it: it goes back as far as the line to the body is free, never
//! nearer than it was, until the whole line is, or the body is well away from
//! the house, or the player zooms out. Let go at the sill it would stand
//! behind the house, looking at the back of it.
//!
//! **Close up** the view rises from the body's middle to its eyes
//! ([`UnderARoof::lift`]), so it looks past the head and not at the back. In
//! a place too narrow even for that the camera slides on along the same line
//! into the head, and the body leaves its own view as it does in first person
//! (it keeps its shadow). It is one line and one distance all the way: there is
//! no other view to switch to, so nothing can switch to and fro. The keys and
//! the walk stay the orbit's.
//!
//! **The player's zoom** ([`UnderARoof::heed_zoom`]). Where the walls hold the
//! camera nearer than the wheel asks, a zoom in begins from where the camera
//! is, not from a distance nobody sees, and one out does nothing. The distance
//! they had is given back at the door.
//!
//! Only what is solid and stays where it is counts: the ground, and the solid
//! parts of what is built. A body, a vehicle, a sensor and what a world's game
//! has hidden do not; a door does until it is open. A roof that was drawn but
//! never made solid cannot be felt, and the camera stays out.

use avian3d::prelude::{
    Collider, ColliderOf, RigidBody, Sensor, ShapeCastConfig, SpatialQuery, SpatialQueryFilter,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy_panorbit_camera::PanOrbitCamera;

use super::{BeastFraming, IsWorldCamera, WorldCamera, clear_of_terrain, first_person::orbit_pose};
use crate::config::camera as cfg;
use crate::interaction::locomotion::{locomotion_reach, locomotion_total_height};
use crate::pds::LocomotionConfig;
use crate::state::{LiveAvatarRecord, LocalPlayer, LocalSettings};
use crate::terrain::FinishedHeightMap;

/// What stands fast in the world, as the camera meets it.
#[derive(SystemParam)]
pub struct Solids<'w, 's> {
    spatial: SpatialQuery<'w, 's>,
    sensors: Query<'w, 's, (), With<Sensor>>,
    owners: Query<'w, 's, &'static ColliderOf>,
    bodies: Query<'w, 's, &'static RigidBody>,
}

impl Solids<'_, '_> {
    /// Whether `collider` is solid and stays where it is: not a gateway's
    /// veil, nor anybody's body or vehicle, the player's own among them.
    fn stands_fast(&self, collider: Entity) -> bool {
        !self.sensors.contains(collider)
            && self
                .owners
                .get(collider)
                .ok()
                .and_then(|of| self.bodies.get(of.body).ok())
                .is_none_or(RigidBody::is_static)
    }

    /// Whether something stands within `far` of `from`, that way.
    fn shut(&self, from: Vec3, way: Dir3, far: f32) -> bool {
        self.off(from, way, far).is_some()
    }

    /// How far off something stands within `far` of `from`, that way: nought
    /// where `from` is inside of it.
    pub(crate) fn off(&self, from: Vec3, way: Dir3, far: f32) -> Option<f32> {
        self.spatial
            .cast_ray_predicate(
                from,
                way,
                far,
                true,
                &SpatialQueryFilter::default(),
                &|collider| self.stands_fast(collider),
            )
            .map(|hit| hit.distance)
    }

    /// Where a body dropped from `from` comes to stand, `far` under it at the
    /// most: for the drawing tool's walker, which has no physics of its own.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn floor_under(&self, from: Vec3, far: f32) -> Option<f32> {
        let clear = self.clear(from, Dir3::NEG_Y, far);
        (clear < far).then_some(from.y - clear - cfg::ROOF_LENS_BALL_M)
    }

    /// How far from `from` a ball as wide as the lens needs can go that way,
    /// `far` at the most. A ball and not a ray, or the near plane would cut
    /// into a wall the camera stands beside.
    pub fn clear(&self, from: Vec3, way: Dir3, far: f32) -> f32 {
        let config = ShapeCastConfig {
            // Beside a wall the ball may touch it where it starts, and is on
            // its way out of it.
            ignore_origin_penetration: true,
            ..ShapeCastConfig::from_max_distance(far)
        };
        self.spatial
            .cast_shape_predicate(
                &Collider::sphere(cfg::ROOF_LENS_BALL_M),
                from,
                Quat::IDENTITY,
                way,
                &config,
                &SpatialQueryFilter::default(),
                &|collider| self.stands_fast(collider),
            )
            .map_or(far, |hit| hit.distance)
    }
}

/// How far off the camera may stand looking down `back` at `from`, `chosen` at
/// the most: as far as a ball can go, less a little, so that it does not stand
/// with its back to the wall and its head in what hangs from the ceiling -
/// beams, lamps and roots are seldom solid.
fn room_behind(solids: &Solids, from: Vec3, back: Dir3, chosen: f32) -> f32 {
    let (share, over) = (cfg::ROOF_SPARES, cfg::ROOF_SPARES_FROM_M);
    let far = chosen.max((chosen - share * over) / (1.0 - share));
    let clear = solids.clear(from, back, far);
    (clear - share * (clear - over).max(0.0)).min(chosen)
}

/// How many ways round a body are felt.
const WAYS: usize = 8;

/// The order they are felt in, each far from the one before it, so that a few
/// frames see all sides.
const TURNS: [usize; WAYS] = [0, 3, 6, 1, 4, 7, 2, 5];

/// What is over a body and round it, felt in turn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Around {
    /// Whether a roof is over the head.
    roof: bool,
    /// Which of the ways round are shut.
    shut: [bool; WAYS],
    /// The next to feel: the roof, then the ways.
    next: usize,
    /// How many have been felt, up to all of them.
    felt: usize,
}

impl Around {
    const ALL: usize = WAYS + 1;

    fn feel(&mut self, count: usize, from: Vec3, solids: &Solids) {
        for _ in 0..count.min(Self::ALL) {
            if self.next == 0 {
                self.roof = solids.shut(from, Dir3::Y, cfg::ROOF_OVER_M);
            } else {
                let way = TURNS[self.next - 1];
                let turn = way as f32 / WAYS as f32 * std::f32::consts::TAU;
                let (up, level) = cfg::ROOF_LOOK_UP.sin_cos();
                let toward = Vec3::new(turn.sin() * level, up, turn.cos() * level);
                self.shut[way] = Dir3::new(toward)
                    .is_ok_and(|toward| solids.shut(from, toward, cfg::ROOF_LOOK_M));
            }
            self.next = (self.next + 1) % Self::ALL;
            self.felt = (self.felt + 1).min(Self::ALL);
        }
    }

    fn ways_shut(&self) -> usize {
        self.shut.iter().filter(|&&shut| shut).count()
    }

    /// No place outside to see the body from.
    fn inside(&self) -> bool {
        self.felt == Self::ALL && self.roof && self.ways_shut() >= cfg::ROOF_WAYS_IN
    }

    /// How long (s) it takes to be out again, from here; `None` for not at
    /// all. Between in and out it is as it was.
    fn out_after(&self) -> Option<f32> {
        let shut = self.ways_shut();
        if self.roof {
            (shut <= cfg::ROOF_WAYS_OUT).then_some(cfg::ROOF_OUT_AFTER_S)
        } else if shut >= cfg::ROOF_HOLE_WAYS {
            Some(cfg::ROOF_HOLE_AFTER_S)
        } else {
            Some(cfg::ROOF_OUT_AFTER_S)
        }
    }
}

/// Where the body is, as far as its camera goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Phase {
    /// Under the open sky, or under something that is no roof.
    #[default]
    Open,
    Inside,
    /// Out of it, the camera on its way out after the body.
    Leaving {
        /// Where the body came out.
        from: Vec3,
    },
}

/// One frame's view, before a roof has its say.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    /// What the orbit turns round.
    pub focus: Vec3,
    /// From there to the camera, a unit.
    pub back: Dir3,
    /// The distance the player chose.
    pub chosen: f32,
    /// How far off the camera stands under the open sky, the ground having had
    /// its say.
    pub open_air: f32,
    /// How high over the focus the body's head is.
    pub head: f32,
    /// How far the view may rise close up: to the eyes of a body framed by its
    /// middle, and nothing for one framed by its eyes, or a vehicle.
    pub rise: f32,
}

/// What a roof does with the world camera (#2109).
#[derive(Resource, Clone, Debug, Default)]
pub struct UnderARoof {
    around: Around,
    phase: Phase,
    /// How long (s) `around` has said something else than `phase`.
    otherwise: f32,
    /// How far from the focus the camera stands, while that is not simply the
    /// orbit's own business.
    distance: Option<f32>,
    /// How fast that is changing, against its goal (m/s).
    speed: f32,
    /// The goal last frame.
    goal: f32,
    /// How long (s) nothing has held the camera where it is.
    unheld: f32,
    /// The focus last frame, and how long (s) the body has gone without being
    /// set down somewhere else.
    focus: Option<Vec3>,
    here_for: f32,
    /// Where the camera stands this frame, if not where the orbit has it.
    stands: Option<Vec3>,
    /// The body is out of the view: the camera is in its head.
    hides_body: bool,
    /// The orbit's distance as this left it, now and where it is going.
    left: Option<(f32, f32)>,
    /// The player's distance outside, while they have another one in here.
    outside: Option<f32>,
    /// The body is on its way through an opening into another region, and how
    /// far off a roof had the camera as it set out.
    away: bool,
    set_out: Option<f32>,
    /// The body has just come out of an opening: how far off the camera was
    /// before the one it went into.
    comes_with: Option<f32>,
}

impl UnderARoof {
    /// Where the camera stands this frame, while a roof decides it.
    pub fn stands(&self) -> Option<Vec3> {
        self.stands
    }

    /// Through an opening (#2101) the camera goes with the body, as far off as
    /// it was: what was held before the eye on the way (#2102) was seen from
    /// there. All that was felt belongs to the other side, however near that
    /// is - to where a body waited while the next region was built, above all.
    /// So from a room into the open it goes back out as from a door, and into a
    /// room it stands inside at once.
    fn go_through(&mut self, crossed: bool, away: bool) {
        if crossed {
            self.comes_with = if self.away {
                self.set_out
            } else {
                self.distance
            };
            self.focus = None;
        }
        if away && !self.away {
            self.set_out = self.distance;
        }
        self.away = away;
    }

    /// Whether the camera has come so near that the body is out of its view.
    pub fn hides_body(&self) -> bool {
        self.hides_body
    }

    /// Whether the body is in a room, for the agent's picture and the drawing
    /// tool.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn inside(&self) -> bool {
        self.phase == Phase::Inside
    }

    /// How far off the camera stands, for the drawing tool's log.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn distance(&self) -> Option<f32> {
        self.distance
    }

    /// How many of the ways round the body are shut, 0 with no roof over it,
    /// for the drawing tool's log.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn felt(&self) -> usize {
        if self.around.roof {
            self.around.ways_shut()
        } else {
            0
        }
    }

    /// How far the view has risen with the camera `distance` off, where the
    /// orbit would have it `whole`: nothing until the walls hold it in, and
    /// all of `rise` once it is as near as an arm's length or two.
    fn lift(rise: f32, distance: f32, whole: f32) -> f32 {
        let near =
            (cfg::ROOF_RISES_FROM_M - distance) / (cfg::ROOF_RISES_FROM_M - cfg::ROOF_RISEN_AT_M);
        let held_in = (whole - distance).clamp(0.0, 1.0);
        let near = near.clamp(0.0, 1.0);
        rise * near * near * (3.0 - 2.0 * near) * held_in
    }

    /// One frame: feel what is around, and say where the camera stands.
    /// `wanted` is the player's setting; without it the camera only finds its
    /// way back out.
    pub fn step(&mut self, sight: &Sight, wanted: bool, solids: &Solids, dt: f32) {
        // Set down somewhere else - a gateway, a landing, a new world: all
        // that was felt and eased belongs to the place it left.
        if self.focus.is_none_or(|was| {
            was.distance(sight.focus) > cfg::ROOF_JUMP_M + cfg::ROOF_JUMP_M_S * dt
        }) {
            *self = Self {
                left: self.left,
                outside: self.outside,
                away: self.away,
                set_out: self.set_out,
                distance: self.comes_with,
                goal: self.comes_with.unwrap_or_default(),
                ..Self::default()
            };
        }
        self.focus = Some(sight.focus);
        self.here_for += dt;
        let arriving = self.here_for <= cfg::ROOF_ARRIVES_S;

        if wanted {
            let count = if arriving {
                Around::ALL
            } else {
                (dt * cfg::ROOF_FEELS_HZ).ceil() as usize
            };
            self.around.feel(count.max(1), sight.focus, solids);
        } else {
            self.around = Around::default();
        }
        self.change_phase(sight, wanted, arriving, dt);

        let whole = if self.phase == Phase::Open {
            sight.open_air
        } else {
            sight.chosen
        };
        // Whole and in the open: the orbit's own business.
        let was = match (self.distance, self.phase) {
            (None, Phase::Open) => {
                self.stands = None;
                return;
            }
            (Some(was), _) => was,
            // From where the orbit has it.
            (None, _) => {
                self.goal = sight.open_air;
                sight.open_air
            }
        };
        let origin = sight.focus + Vec3::Y * Self::lift(sight.rise, was, whole);
        let distance = match self.phase {
            Phase::Open => self.follow(was, sight.open_air, 0.0, dt),
            Phase::Inside | Phase::Leaving { .. } => {
                let clear = room_behind(solids, origin, sight.back, sight.chosen);
                if self.phase == Phase::Inside {
                    if arriving {
                        self.speed = 0.0;
                        self.goal = clear;
                        clear
                    } else {
                        self.follow(was, clear, cfg::ROOF_HOLD_S, dt)
                    }
                } else {
                    // Against the distance outside, once it is given back.
                    if clear >= sight.chosen - 1e-3 && self.outside.is_none() {
                        self.phase = Phase::Open;
                    }
                    // Never nearer: in the open nothing pulls it in.
                    self.follow(was, clear.max(was), 0.0, dt)
                }
            }
        };
        if self.phase == Phase::Open && (distance - sight.open_air).abs() < cfg::ROOF_THERE_M {
            self.distance = None;
            self.speed = 0.0;
            self.stands = None;
            return;
        }
        self.distance = Some(distance);
        let origin = sight.focus + Vec3::Y * Self::lift(sight.rise, distance, whole);
        self.stands = Some(origin + *sight.back * distance);
    }

    /// In, once what is around has said so for a moment, and out likewise: a
    /// roof one is only passing under is none.
    fn change_phase(&mut self, sight: &Sight, wanted: bool, arriving: bool, dt: f32) {
        if !wanted {
            self.phase = Phase::Open;
            self.otherwise = 0.0;
            return;
        }
        if let Phase::Leaving { from } = self.phase
            && from.distance(sight.focus) > cfg::ROOF_LEFT_BEHIND_M
        {
            self.phase = Phase::Open;
        }
        let after = match self.phase {
            Phase::Inside => self.around.out_after(),
            Phase::Open | Phase::Leaving { .. } => {
                self.around.inside().then_some(cfg::ROOF_IN_AFTER_S)
            }
        };
        self.otherwise = if after.is_some() {
            self.otherwise + dt
        } else {
            0.0
        };
        if after.is_some_and(|after| arriving || self.otherwise >= after) {
            self.otherwise = 0.0;
            self.phase = match self.phase {
                Phase::Inside => Phase::Leaving { from: sight.focus },
                Phase::Open | Phase::Leaving { .. } => Phase::Inside,
            };
        }
    }

    /// The camera's distance `dt` later, from `was` toward `goal`: in at once
    /// or quickly, out slowly and only after `hold` seconds unheld.
    fn follow(&mut self, was: f32, goal: f32, hold: f32, dt: f32) -> f32 {
        let goal = goal.max(cfg::ROOF_NEAREST_M);
        let slid = self.goal - goal <= cfg::ROOF_SLIDES_M_S * dt;
        let last = std::mem::replace(&mut self.goal, goal);
        if goal < was {
            self.unheld = 0.0;
            // A limit that slides carries the camera along; only what it was
            // still short of is eased.
            let over = if slid {
                (was - last).max(0.0)
            } else {
                was - goal
            };
            let (over, speed) = settle(over, self.speed.min(0.0), cfg::ROOF_IN_RATE, dt);
            self.speed = speed;
            return goal + over.max(0.0);
        }
        self.unheld = if goal - was <= cfg::ROOF_THERE_M {
            0.0
        } else {
            self.unheld + dt
        };
        if self.unheld < hold {
            self.speed = 0.0;
            return was;
        }
        let (short, speed) = settle(was - goal, self.speed.max(0.0), cfg::ROOF_OUT_RATE, dt);
        self.speed = speed;
        goal + short.min(0.0)
    }

    /// The wheel, while walls hold the camera nearer than the orbit has it.
    /// Runs after the crate has read it into its distance, and puts right what
    /// it could not know: that nobody sees that distance.
    fn heed_zoom(&mut self, orbit: &mut PanOrbitCamera) {
        let Some(radius) = orbit.radius else {
            return;
        };
        let target = orbit.target_radius;
        if let (Some((was, was_target)), Some(distance)) = (self.left, self.distance)
            && self.phase != Phase::Open
            && target != was_target
            && distance < was - cfg::ROOF_THERE_M
        {
            let floor = orbit.zoom_lower_limit;
            if target < was_target {
                let from = distance.max(floor);
                if self.phase == Phase::Inside {
                    self.outside.get_or_insert(was_target);
                }
                orbit.target_radius = (from * target / was_target).max(floor);
                orbit.radius = Some(from);
            } else if self.phase == Phase::Inside {
                // No room to go back into.
                orbit.target_radius = was_target;
                orbit.radius = Some(was);
            } else {
                // Out of doors, and asked for: the camera goes.
                self.phase = Phase::Open;
            }
        } else if self.outside.is_some_and(|outside| radius >= outside) {
            self.outside = None;
        }
    }

    /// Whether the camera, where it stands now, is in the body or so near that
    /// it would see little but the back of a head. Once it is, a hand's breadth
    /// further out before the body is seen again.
    pub fn hide_the_body(
        &mut self,
        sight: &Sight,
        locomotion: &LocomotionConfig,
        chassis: &Transform,
    ) {
        let margin = if self.hides_body {
            cfg::ROOF_SHOWS_M
        } else {
            0.0
        };
        let eyes = sight.focus.y + sight.head - chassis.translation.y;
        self.hides_body = self
            .stands
            .is_some_and(|at| stands_in(locomotion, chassis, eyes, at, margin));
    }

    /// Give the player their distance back once they are out.
    fn give_back(&mut self, orbit: &mut PanOrbitCamera) {
        if self.phase != Phase::Inside
            && let Some(outside) = self.outside.take()
        {
            orbit.target_radius = outside;
            orbit.radius = Some(outside);
        }
        self.left = orbit.radius.map(|radius| (radius, orbit.target_radius));
    }

    /// Where a camera looking another way would stand, for a picture taken
    /// from there now: the player's own rule, without its easing. `None` where
    /// no roof decides it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn for_a_picture(&self, sight: &Sight, solids: &Solids) -> Option<Vec3> {
        if !self.inside() {
            return None;
        }
        // Twice: how far the view rises hangs on how near the camera is.
        let mut origin = sight.focus;
        for _ in 0..2 {
            let clear = room_behind(solids, origin, sight.back, sight.chosen);
            origin = sight.focus + Vec3::Y * Self::lift(sight.rise, clear, sight.chosen);
        }
        let clear = room_behind(solids, origin, sight.back, sight.chosen);
        Some(origin + *sight.back * clear.max(cfg::ROOF_NEAREST_M))
    }
}

/// `off` from its goal, moving at `speed`, `dt` later: a critically damped
/// spring of `rate`, worked out exactly, so it is the same move at any frame
/// rate.
fn settle(off: f32, speed: f32, rate: f32, dt: f32) -> (f32, f32) {
    let pull = (speed + rate * off) * dt;
    let left = (-rate * dt).exp();
    ((off + pull) * left, (speed - rate * pull) * left)
}

/// How high over its orbit's focus a body's head is, and how far the view may
/// rise toward its eyes ([`Sight::head`], [`Sight::rise`]).
pub fn head_and_rise(
    locomotion: Option<&LocomotionConfig>,
    framed_by_its_eyes: bool,
) -> (f32, f32) {
    match locomotion {
        _ if framed_by_its_eyes => (0.0, 0.0),
        Some(on_foot @ LocomotionConfig::Humanoid(_)) => {
            let eyes = locomotion_total_height(on_foot) * (cfg::EYE_HEIGHT_FRACTION - 0.5);
            (eyes, eyes)
        }
        Some(vehicle) => (locomotion_total_height(vehicle) / 2.0, 0.0),
        None => (0.0, 0.0),
    }
}

/// Whether a camera at `at` stands in the body on `chassis`, whose eyes are
/// `eyes_over_centre`, or within [`cfg::ROOF_HEAD_M`] of a head; `margin`
/// round both.
fn stands_in(
    locomotion: &LocomotionConfig,
    chassis: &Transform,
    eyes_over_centre: f32,
    at: Vec3,
    margin: f32,
) -> bool {
    let from = chassis.rotation.inverse() * (at - chassis.translation);
    if matches!(locomotion, LocomotionConfig::Humanoid(_)) {
        let reach = locomotion_reach(locomotion, Vec2::Y);
        return (from - Vec3::Y * eyes_over_centre).length() < reach + cfg::ROOF_HEAD_M + margin;
    }
    let level = Vec2::new(-from.x, -from.z);
    let reach = locomotion_reach(locomotion, level.normalize_or(Vec2::Y));
    level.length() < reach + margin
        && from.y.abs() < locomotion_total_height(locomotion) / 2.0 + margin
}

/// Keep the world camera inside with the body while it is under a roof
/// (#2109). Runs after the orbit crate and the orbit's own corrections, whose
/// pose it replaces while a roof decides, and before first person, which
/// starts from it. It moves the camera and never turns it: the crate goes on
/// working out the look from its own yaw and pitch. Writes nothing under the
/// open sky.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn come_in_under_a_roof(
    time: Res<Time>,
    settings: Res<LocalSettings>,
    heightmap: Option<Res<FinishedHeightMap>>,
    beast: Option<Res<BeastFraming>>,
    record: Option<Res<LiveAvatarRecord>>,
    solids: Option<Solids>,
    through: (
        Option<MessageReader<crate::crossing::CrossedOver>>,
        Option<Res<crate::crossing::journey::Passage>>,
    ),
    mut roof: ResMut<UnderARoof>,
    players: Query<&Transform, (With<LocalPlayer>, Without<WorldCamera>)>,
    mut cameras: Query<(&mut PanOrbitCamera, &mut Transform, &mut Projection), IsWorldCamera>,
) {
    let (Some(solids), Ok(chassis), Ok((mut orbit, mut transform, mut projection))) =
        (solids, players.single(), cameras.single_mut())
    else {
        return;
    };
    let roof = roof.bypass_change_detection();
    let (crossed, passage) = through;
    let crossed = crossed.is_some_and(|mut crossed| crossed.read().count() > 0);
    roof.go_through(crossed, passage.is_some());
    let placed = roof.stands.is_some();
    // Looked at without marking the orbit changed: it is read every frame and
    // written on few.
    let before = orbit.bypass_change_detection();
    let was = (before.radius, before.target_radius);
    roof.heed_zoom(before);
    let (Some(yaw), Some(pitch), Some(radius)) = (before.yaw, before.pitch, before.radius) else {
        return;
    };
    let whole = orbit_pose(yaw, pitch, radius, before.focus);
    let eyes = BeastFraming::eyes_of(beast.as_deref());
    let open = heightmap.as_deref().map_or(whole.translation, |hm| {
        clear_of_terrain(before.focus, whole.translation, &settings, hm, eyes)
    });
    let locomotion = record.as_deref().map(|record| &record.0.locomotion);
    let (head, rise) = head_and_rise(locomotion, eyes.is_some());
    let sight = Sight {
        focus: before.focus,
        back: whole.back(),
        chosen: radius,
        open_air: open.distance(before.focus),
        head,
        rise,
    };
    roof.step(
        &sight,
        settings.camera_comes_inside,
        &solids,
        time.delta_secs(),
    );
    roof.give_back(before);
    if was != (before.radius, before.target_radius) {
        orbit.force_update = true;
    }

    if let Some(locomotion) = locomotion {
        roof.hide_the_body(&sight, locomotion, chassis);
    }

    let stands = match (roof.stands, placed) {
        (Some(at), _) => at,
        // The last step of the way out: the orbit's own pose, which the crate
        // writes only on frames that move it.
        (None, true) => open,
        (None, false) => return,
    };
    if transform.translation != stands {
        transform.translation = stands;
    }
    // An orthographic lens frames by its scale and not from where it stands,
    // and reaches back behind it: in a room it would show the roof.
    if let Projection::Orthographic(lens) = &mut *projection {
        let distance = roof.distance.unwrap_or(radius);
        lens.scale = distance;
        lens.near = if roof.phase == Phase::Open {
            -cfg::ORTHO_BACK_SHARE * distance
        } else {
            0.0
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonInput;
    use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
    use bevy::input::touch::Touches;
    use bevy_panorbit_camera::{ActiveCameraData, PanOrbitCameraPlugin, PanOrbitCameraSystemSet};

    /// One frame of a walk, as it was drawn.
    #[derive(Clone, Copy, Debug)]
    struct Frame {
        feet: Vec3,
        camera: Vec3,
        /// From the orbit's focus to the camera.
        distance: f32,
        inside: bool,
        hides: bool,
    }

    /// The game's camera - the orbit crate, and this after it - behind a
    /// person who is led about among solid blocks.
    struct Walk {
        app: App,
        camera: Entity,
        body: Entity,
        dt: f32,
        seen: Vec<Frame>,
    }

    /// Half the default person's height.
    const MIDDLE: f32 = 0.9;

    impl Walk {
        /// A person standing at `at`, their camera looking to -Z, at `hz`
        /// frames a second. A block is its middle and its size.
        fn among(blocks: &[(Vec3, Vec3)], at: Vec3, hz: f32) -> Self {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                AssetPlugin::default(),
                TransformPlugin,
                crate::player::GamePhysics,
                PanOrbitCameraPlugin,
            ))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f32(1.0 / hz),
            ))
            .init_asset::<Mesh>()
            .add_message::<MouseWheel>()
            .add_message::<MouseMotion>()
            .add_message::<crate::crossing::CrossedOver>()
            .add_message::<bevy::input::gestures::PinchGesture>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Touches>()
            .init_resource::<LocalSettings>()
            .init_resource::<UnderARoof>()
            .insert_resource(LiveAvatarRecord(crate::pds::AvatarRecord {
                lex_type: String::new(),
                body: Default::default(),
                locomotion: LocomotionConfig::Humanoid(Box::default()),
                gait: None,
                saved: Default::default(),
            }))
            .add_systems(
                PostUpdate,
                come_in_under_a_roof
                    .after(PanOrbitCameraSystemSet)
                    .before(bevy::transform::TransformSystems::Propagate),
            );
            for &(middle, size) in blocks {
                app.world_mut().spawn((
                    RigidBody::Static,
                    Collider::cuboid(size.x, size.y, size.z),
                    Transform::from_translation(middle),
                ));
            }
            let focus = at + Vec3::Y * MIDDLE;
            let camera = app
                .world_mut()
                .spawn((
                    Camera3d::default(),
                    WorldCamera,
                    PanOrbitCamera {
                        yaw: Some(0.0),
                        pitch: Some(crate::basis::view::ORBIT_PITCH),
                        radius: Some(crate::basis::view::ORBIT_RADIUS),
                        focus,
                        target_focus: focus,
                        zoom_lower_limit: cfg::ZOOM_LOWER_LIMIT,
                        zoom_upper_limit: Some(cfg::ZOOM_UPPER_LIMIT),
                        pitch_lower_limit: Some(crate::basis::view::PITCH_LOWER_LIMIT),
                        pitch_upper_limit: Some(crate::basis::view::PITCH_UPPER_LIMIT),
                        ..default()
                    },
                    Transform::default(),
                    Projection::Perspective(PerspectiveProjection::default()),
                ))
                .id();
            let screen = Some(Vec2::new(1280.0, 720.0));
            app.insert_resource(ActiveCameraData {
                entity: Some(camera),
                viewport_size: screen,
                window_size: screen,
                manual: true,
            });
            // Theirs is a body like any other: solid, and never in the way.
            let body = app
                .world_mut()
                .spawn((
                    LocalPlayer,
                    RigidBody::Kinematic,
                    Collider::capsule(0.3, 1.2),
                    Transform::from_translation(focus),
                ))
                .id();
            app.finish();
            app.cleanup();
            // The blocks land in avian's trees on its first steps, before
            // anybody looks.
            for _ in 0..3 {
                app.world_mut().run_schedule(FixedPostUpdate);
            }
            Self {
                app,
                camera,
                body,
                dt: 1.0 / hz,
                seen: Vec::new(),
            }
        }

        fn at(&self) -> Vec3 {
            let body = self.app.world().get::<Transform>(self.body).unwrap();
            body.translation - Vec3::Y * MIDDLE
        }

        /// One frame with the feet at `feet`.
        fn frame(&mut self, feet: Vec3) {
            let focus = feet + Vec3::Y * MIDDLE;
            let world = self.app.world_mut();
            world.get_mut::<Transform>(self.body).unwrap().translation = focus;
            world
                .get_mut::<PanOrbitCamera>(self.camera)
                .unwrap()
                .target_focus = focus;
            self.app.update();
            let world = self.app.world();
            let camera = world.get::<Transform>(self.camera).unwrap().translation;
            let roof = world.resource::<UnderARoof>();
            self.seen.push(Frame {
                feet,
                camera,
                distance: camera.distance(self.orbit().focus),
                inside: roof.inside(),
                hides: roof.hides_body(),
            });
        }

        fn stand(&mut self, secs: f32) -> &mut Self {
            let at = self.at();
            for _ in 0..(secs / self.dt).round() as usize {
                self.frame(at);
            }
            self
        }

        /// Walk to `to` at `pace` m/s.
        fn to(&mut self, to: Vec3, pace: f32) -> &mut Self {
            let from = self.at();
            let steps = (from.distance(to) / pace / self.dt).ceil().max(1.0) as usize;
            for step in 1..=steps {
                self.frame(from.lerp(to, step as f32 / steps as f32));
            }
            self
        }

        fn orbit(&self) -> &PanOrbitCamera {
            self.app.world().get::<PanOrbitCamera>(self.camera).unwrap()
        }

        /// One notch of the wheel, in for 1 and out for -1, and a second for
        /// it to settle.
        fn scroll(&mut self, notch: f32) -> &mut Self {
            self.app.world_mut().write_message(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y: notch,
                window: Entity::PLACEHOLDER,
                phase: bevy::input::touch::TouchPhase::Moved,
            });
            self.stand(1.0)
        }

        fn last(&self) -> Frame {
            *self.seen.last().expect("a frame")
        }

        /// How often the camera came in on the way.
        fn times_in(&self) -> usize {
            let mut before = false;
            self.seen
                .iter()
                .filter(|frame| {
                    let came = frame.inside && !before;
                    before = frame.inside;
                    came
                })
                .count()
        }

        /// Whether something solid stands between the body and the camera.
        fn view_is_barred(&mut self, frame: Frame) -> bool {
            use bevy::ecs::system::RunSystemOnce;
            let from = frame.feet + Vec3::Y * MIDDLE;
            let way = frame.camera - from;
            self.app
                .world_mut()
                .run_system_once(move |solids: Solids| {
                    solids.shut(from, Dir3::new(way).unwrap(), way.length())
                })
                .unwrap()
        }

        /// How often the camera turned round, coming and going, by more than
        /// `by` metres each time.
        fn turns(&self, by: f32) -> usize {
            let mut turns = 0;
            let mut going = 0.0f32;
            let mut extreme = self.seen[0].distance;
            for frame in &self.seen {
                let moved = frame.distance - extreme;
                if moved * going >= 0.0 && (going != 0.0 || moved.abs() < by) {
                    if moved.abs() > 0.0 && going != 0.0 {
                        extreme = frame.distance;
                    }
                } else if moved.abs() >= by {
                    turns += usize::from(going != 0.0);
                    going = moved.signum();
                    extreme = frame.distance;
                }
            }
            turns
        }
    }

    const FAR: Vec3 = Vec3::new(0.0, 0.0, 20.0);
    const WALK: f32 = 2.0;

    /// A house 6 m a side and 2.8 m high inside, its door a metre and a half
    /// wide in the wall toward +Z, its middle at the origin.
    fn house() -> Vec<(Vec3, Vec3)> {
        vec![
            (Vec3::new(0.0, 2.95, 0.0), Vec3::new(6.6, 0.3, 6.6)),
            (Vec3::new(-3.15, 1.4, 0.0), Vec3::new(0.3, 2.8, 6.6)),
            (Vec3::new(3.15, 1.4, 0.0), Vec3::new(0.3, 2.8, 6.6)),
            (Vec3::new(0.0, 1.4, -3.15), Vec3::new(6.0, 2.8, 0.3)),
            (Vec3::new(-1.875, 1.4, 3.15), Vec3::new(2.25, 2.8, 0.3)),
            (Vec3::new(1.875, 1.4, 3.15), Vec3::new(2.25, 2.8, 0.3)),
            (Vec3::new(0.0, 2.5, 3.15), Vec3::new(1.5, 0.6, 0.3)),
        ]
    }

    /// **Into a house, and out again** (#2109): inside, nothing solid stands
    /// between the camera and the person once it has come in; outside it goes
    /// back to where it was, and nowhere does it jump.
    #[test]
    fn the_camera_comes_into_a_house_and_goes_out_again() {
        let mut walk = Walk::among(&house(), FAR, 60.0);
        walk.stand(1.0);
        assert!((walk.last().distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-3);
        walk.to(Vec3::ZERO, WALK).stand(2.0);
        let within = walk.last();
        assert!(within.inside && within.distance < 5.0, "{within:?}");
        assert!(within.camera.z < 3.0 && within.camera.y < 2.8, "{within:?}");
        // Only while it comes in past the lintel does anything stand between
        // them: a third of a second.
        let indoors: Vec<Frame> = walk
            .seen
            .iter()
            .filter(|frame| frame.feet.z < 3.0)
            .copied()
            .collect();
        let barred = indoors
            .into_iter()
            .filter(|&frame| walk.view_is_barred(frame))
            .count();
        assert!(barred <= 20, "barred for {barred} frames");
        walk.to(FAR, WALK).stand(3.0);
        let out = walk.last();
        assert!(!out.inside, "{out:?}");
        assert!(
            (out.distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-3,
            "{out:?}"
        );
        assert_eq!(walk.times_in(), 1);
        assert_eq!(walk.turns(0.3), 1, "in once and out once");
        for pair in walk.seen.windows(2) {
            let moved = pair[0].camera.distance(pair[1].camera);
            assert!(moved < 1.3, "jumped {moved} m at {:?}", pair[1]);
        }
    }

    /// **Out of an opening into a room** (#2101, #2102): the camera stands in
    /// it on the first frame; out of one into the open it is as far off as it
    /// was and goes back out from there. Also where the body waited, while the
    /// region was built, no farther off than it could have walked.
    #[test]
    fn a_landing_begins_where_it_is_however_near_one_waited() {
        let door = Vec3::new(0.0, 0.0, 4.2);
        let room = Vec3::new(0.0, 0.0, 1.5);
        assert!(door.distance(room) < cfg::ROOF_JUMP_M);
        // Where it sets out, where it waits, and where it comes out.
        for (from, waits, to) in [
            (door, door, room),
            (room, door, door),
            (room, room, door),
            (FAR, room, door),
            (room, FAR, room),
        ] {
            let mut walk = Walk::among(&house(), from, 60.0);
            walk.stand(3.0);
            let set_out = walk.last();
            let passage = crate::crossing::journey::Passage::under_way("a", "b", "c", "d");
            walk.app.insert_resource(passage);
            walk.frame(from);
            for _ in 0..90 {
                walk.frame(waits);
            }
            let over = crate::crossing::CrossedOver {
                from: waits + Vec3::Y * MIDDLE,
                to: to + Vec3::Y * MIDDLE,
                yaw: 0.0,
                landed: true,
            };
            let world = walk.app.world_mut();
            world.remove_resource::<crate::crossing::journey::Passage>();
            world.write_message(over);
            // As the orbit follows a landing (`follow_local_player`).
            let mut orbit = world.get_mut::<PanOrbitCamera>(walk.camera).unwrap();
            orbit.focus = over.to;
            orbit.target_focus = over.to;
            walk.frame(to);
            let first = walk.last();
            assert_eq!(first.inside, to == room, "{from} {waits} {first:?}");
            let last = walk.seen.len() - 1;
            walk.stand(5.0);
            let settled = walk.last();
            let begins = if to == room { settled } else { set_out };
            assert!(
                (first.distance - begins.distance).abs() < 0.1,
                "{from} {waits}: {first:?} {begins:?}"
            );
            for pair in walk.seen[last..].windows(2) {
                let moved = pair[0].camera.distance(pair[1].camera);
                assert!(moved < 0.5, "jumped {moved} m at {:?}", pair[1]);
            }
            if to == door {
                assert!((settled.distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-2);
            }
        }
    }

    /// **The frame rate does not show** (#2109): the camera stands as far off
    /// at every moment of the same walk, at 25 frames a second and at 144.
    #[test]
    fn the_walk_is_the_same_at_any_frame_rate() {
        let walked = |hz: f32| {
            let mut walk = Walk::among(&house(), FAR, hz);
            walk.stand(1.0)
                .to(Vec3::ZERO, WALK)
                .stand(2.0)
                .to(FAR, WALK)
                .stand(3.0);
            (0..100)
                .map(|tenth| walk.seen[(tenth as f32 * 0.25 * hz) as usize].distance)
                .collect::<Vec<_>>()
        };
        let (slow, fast) = (walked(25.0), walked(144.0));
        let apart: Vec<f32> = slow
            .iter()
            .zip(&fast)
            .map(|(slow, fast)| (slow - fast).abs())
            .collect();
        // The ways round are felt in turn, so one may notice a door a tenth of
        // a second before the other; and a frame at the leap itself.
        let far_apart = apart.iter().filter(|&&apart| apart > 0.7).count();
        assert!(far_apart <= 1, "{apart:?}");
    }

    /// **What is no room leaves the camera alone** (#2109, and the owner's
    /// #872): walked past, through and stood under, none of these moves it by
    /// a hair.
    #[test]
    fn nothing_but_a_room_moves_the_camera() {
        let post =
            |x: f32, z: f32, tall: f32| (Vec3::new(x, tall / 2.0, z), Vec3::new(0.15, tall, 0.15));
        let slab = |y: f32, x: f32, z: f32| (Vec3::new(0.0, y, 0.0), Vec3::new(x, 0.2, z));
        let stall = vec![
            slab(2.4, 3.0, 2.2),
            post(-1.4, -1.0, 2.4),
            post(1.4, -1.0, 2.4),
            post(-1.4, 1.0, 2.4),
            post(1.4, 1.0, 2.4),
            (Vec3::new(0.9, 0.5, -0.8), Vec3::new(1.0, 1.0, 0.6)),
        ];
        let arch = vec![
            (Vec3::new(-2.0, 1.5, 0.0), Vec3::new(1.0, 3.0, 1.2)),
            (Vec3::new(2.0, 1.5, 0.0), Vec3::new(1.0, 3.0, 1.2)),
            (Vec3::new(0.0, 3.5, 0.0), Vec3::new(5.0, 1.0, 1.2)),
        ];
        let tree = vec![
            (Vec3::new(0.7, 1.5, 0.0), Vec3::new(0.5, 3.0, 0.5)),
            (Vec3::new(0.7, 5.0, 0.0), Vec3::new(5.0, 4.0, 5.0)),
        ];
        let bridge = vec![slab(4.0, 60.0, 4.0)];
        let eaves = vec![
            (Vec3::new(-5.0, 3.0, 0.0), Vec3::new(9.0, 6.0, 12.0)),
            (Vec3::new(0.0, 3.0, 0.0), Vec3::new(1.6, 0.2, 12.0)),
        ];
        let balloon = vec![(Vec3::new(0.0, 14.0, 0.0), Vec3::splat(8.0))];
        // A market hall of 7 m by 6: more roof than a stall, and no walls.
        let mut canopy = vec![slab(3.0, 7.0, 6.0)];
        canopy.extend([-3.3, 0.0, 3.3].map(|x| post(x, -2.8, 3.0)));
        canopy.extend([-3.3, 0.9, 3.3].map(|x| post(x, 2.8, 3.0)));
        // A shelter with a car in it, stood beside.
        let carport = vec![
            slab(2.4, 5.0, 5.0),
            (Vec3::new(1.4, 0.7, 0.0), Vec3::new(1.8, 1.4, 4.2)),
        ];
        // Walls on all sides and no roof.
        let mut yard = house();
        yard.remove(0);
        for (name, blocks) in [
            ("a stall", stall),
            ("an arch", arch),
            ("a tree", tree),
            ("a bridge", bridge),
            ("a market hall", canopy),
            ("a carport", carport),
            ("the eaves of a house", eaves),
            ("a balloon", balloon),
            ("a yard", yard),
        ] {
            let mut walk = Walk::among(&blocks, FAR, 60.0);
            walk.to(Vec3::new(0.0, 0.0, 0.3), WALK)
                .stand(3.0)
                .to(Vec3::new(0.0, 0.0, -2.0), WALK)
                .to(FAR, 4.0);
            for frame in &walk.seen {
                assert!(
                    !frame.inside
                        && (frame.distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-3,
                    "{name}: {frame:?}"
                );
            }
        }
    }

    /// **A hall as high as a hill is the open sky** (#2109): 110 m high and
    /// 160 wide, with a pillar in the way.
    #[test]
    fn a_hall_as_high_as_a_hill_is_the_open_sky() {
        let hall = [
            (Vec3::new(0.0, 110.0, 0.0), Vec3::new(160.0, 1.0, 160.0)),
            (Vec3::new(-80.0, 55.0, 0.0), Vec3::new(1.0, 110.0, 160.0)),
            (Vec3::new(80.0, 55.0, 0.0), Vec3::new(1.0, 110.0, 160.0)),
            (Vec3::new(0.0, 55.0, -80.0), Vec3::new(160.0, 110.0, 1.0)),
            (Vec3::new(0.0, 55.0, 80.0), Vec3::new(160.0, 110.0, 1.0)),
            (Vec3::new(3.0, 55.0, 0.0), Vec3::new(4.0, 110.0, 4.0)),
        ];
        let mut walk = Walk::among(&hall, FAR, 60.0);
        walk.to(Vec3::new(0.0, 0.0, -20.0), 6.0).stand(1.0);
        assert_eq!(walk.times_in(), 0);
        assert!((walk.last().distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-3);
    }

    /// **Along a wall with openings the camera keeps still** (#2109): a
    /// corridor 2.4 m wide, its near wall open for a metre in every two and a
    /// half, walked with the camera looking across it.
    #[test]
    fn a_wall_with_openings_does_not_pump_the_camera() {
        let mut blocks = vec![
            (Vec3::new(0.0, 2.95, 4.0), Vec3::new(44.0, 0.3, 14.0)),
            (Vec3::new(0.0, 1.4, -1.35), Vec3::new(44.0, 2.8, 0.3)),
            (Vec3::new(0.0, 1.4, 11.0), Vec3::new(44.0, 2.8, 0.3)),
            (Vec3::new(-22.0, 1.4, 4.0), Vec3::new(0.3, 2.8, 14.0)),
            (Vec3::new(22.0, 1.4, 4.0), Vec3::new(0.3, 2.8, 14.0)),
        ];
        for i in -8..=8 {
            blocks.push((
                Vec3::new(i as f32 * 2.5, 1.4, 1.35),
                Vec3::new(1.5, 2.8, 0.3),
            ));
        }
        let mut walk = Walk::among(&blocks, Vec3::new(-18.0, 0.0, 0.0), 60.0);
        walk.stand(1.0);
        walk.seen.clear();
        walk.to(Vec3::new(18.0, 0.0, 0.0), WALK);
        let far = walk.seen.iter().map(|f| f.distance).fold(0.0, f32::max);
        let near = walk.seen.iter().map(|f| f.distance).fold(99.0, f32::min);
        assert!(walk.last().inside && near > 0.8, "{near}..{far}");
        assert!(far - near < 0.5, "pumped between {near} and {far} m");
    }

    /// **A church with tall windows is one room** (#2109): from the middle of
    /// it the ways to either side go out through a window, and the camera
    /// stays in.
    #[test]
    fn a_room_with_tall_windows_is_one_room() {
        let mut church = vec![
            (Vec3::new(0.0, 6.0, 0.0), Vec3::new(9.0, 0.3, 14.0)),
            (Vec3::new(0.0, 3.0, -7.0), Vec3::new(9.0, 6.0, 0.3)),
            (Vec3::new(-2.6, 3.0, 7.0), Vec3::new(3.8, 6.0, 0.3)),
            (Vec3::new(2.6, 3.0, 7.0), Vec3::new(3.8, 6.0, 0.3)),
            (Vec3::new(0.0, 4.2, 7.0), Vec3::new(1.6, 3.6, 0.3)),
            // The porch one comes in by.
            (Vec3::new(0.0, 3.0, 8.4), Vec3::new(2.4, 0.3, 2.8)),
            (Vec3::new(-1.1, 1.5, 8.4), Vec3::new(0.2, 3.0, 2.8)),
            (Vec3::new(1.1, 1.5, 8.4), Vec3::new(0.2, 3.0, 2.8)),
        ];
        for x in [-4.5, 4.5] {
            church.push((Vec3::new(x, 0.5, 0.0), Vec3::new(0.3, 1.0, 14.0)));
            church.push((Vec3::new(x, 4.8, 0.0), Vec3::new(0.3, 2.4, 14.0)));
            for z in [-6.5, 6.5] {
                church.push((Vec3::new(x, 3.0, z), Vec3::new(0.3, 6.0, 1.0)));
            }
        }
        let mut walk = Walk::among(&church, FAR, 60.0);
        walk.to(Vec3::ZERO, WALK).stand(2.0);
        assert!(walk.last().inside);
        walk.to(FAR, WALK).stand(2.0);
        assert_eq!(walk.times_in(), 1);
        assert!(!walk.last().inside);
    }

    /// **A gap in a roof is no way out** (#2109): under a long shed with a
    /// metre and a half missing from the middle of its roof, the camera stays
    /// inside; in a yard behind a house it goes out.
    #[test]
    fn a_gap_in_a_roof_is_walked_past_inside() {
        let shed = |gap: f32| {
            let half = (24.0 - gap) / 2.0;
            let off = (24.0 - half) / 2.0;
            vec![
                (Vec3::new(0.0, 2.95, -off), Vec3::new(6.6, 0.3, half)),
                (Vec3::new(0.0, 2.95, off), Vec3::new(6.6, 0.3, half)),
                (Vec3::new(-3.15, 1.4, 0.0), Vec3::new(0.3, 2.8, 24.0)),
                (Vec3::new(3.15, 1.4, 0.0), Vec3::new(0.3, 2.8, 24.0)),
                (Vec3::new(0.0, 1.4, -11.85), Vec3::new(6.6, 2.8, 0.3)),
                (Vec3::new(0.0, 1.4, 11.85), Vec3::new(6.6, 2.8, 0.3)),
            ]
        };
        for (gap, times) in [(1.5, 1), (8.0, 2)] {
            let mut walk = Walk::among(&shed(gap), Vec3::new(0.0, 0.0, 9.0), 60.0);
            walk.stand(1.0).to(Vec3::new(0.0, 0.0, -9.0), WALK);
            assert_eq!(walk.times_in(), times, "a gap of {gap} m");
        }
    }

    /// **A car in its garage** (#2109): the camera comes in behind it, and
    /// does not end up in it.
    #[test]
    fn a_car_in_its_garage_is_seen_there() {
        let garage = [
            (Vec3::new(0.0, 3.15, 0.0), Vec3::new(5.6, 0.3, 9.6)),
            (Vec3::new(-2.65, 1.5, 0.0), Vec3::new(0.3, 3.0, 9.6)),
            (Vec3::new(2.65, 1.5, 0.0), Vec3::new(0.3, 3.0, 9.6)),
            (Vec3::new(0.0, 1.5, -4.65), Vec3::new(5.0, 3.0, 0.3)),
        ];
        let mut drive = Walk::among(&garage, FAR, 60.0);
        drive
            .app
            .world_mut()
            .resource_mut::<LiveAvatarRecord>()
            .0
            .locomotion = LocomotionConfig::Car(Box::default());
        drive.to(Vec3::new(0.0, 0.0, -1.0), 4.0).stand(2.0);
        let within = drive.last();
        assert!(within.inside && !within.hides, "{within:?}");
        assert!((2.5..7.0).contains(&within.distance), "{within:?}");
        assert!(!drive.view_is_barred(within));
        drive.to(FAR, 4.0).stand(3.0);
        assert_eq!(drive.times_in(), 1);
        assert!((drive.last().distance - crate::basis::view::ORBIT_RADIUS).abs() < 0.01);
    }

    /// **The player's zoom is theirs** (#2109): in a room a notch in begins
    /// from where the camera is, one out against the wall does nothing, and at
    /// the door they have the distance they came with.
    #[test]
    fn the_wheel_works_inside_and_the_old_distance_comes_back() {
        let mut walk = Walk::among(&house(), FAR, 60.0);
        walk.stand(1.0).to(Vec3::ZERO, WALK).stand(1.5);
        let held = walk.last().distance;
        walk.scroll(-1.0);
        assert!((walk.last().distance - held).abs() < 0.05, "no room behind");
        assert_eq!(walk.orbit().target_radius, crate::basis::view::ORBIT_RADIUS);
        walk.scroll(1.0);
        let nearer = walk.last().distance;
        assert!(
            (nearer - held * 0.8).abs() < 0.3,
            "one notch in from {held} is {nearer}"
        );
        walk.to(FAR, WALK).stand(4.0);
        assert!((walk.last().distance - crate::basis::view::ORBIT_RADIUS).abs() < 0.01);
        assert_eq!(walk.orbit().target_radius, crate::basis::view::ORBIT_RADIUS);
    }

    /// **At the door a notch out lets go** (#2109): who has come out and wants
    /// to see the house does not have to walk away from it first.
    #[test]
    fn a_notch_out_at_the_door_lets_go() {
        let mut walk = Walk::among(&house(), Vec3::ZERO, 60.0);
        walk.stand(1.0)
            .to(Vec3::new(0.0, 0.0, 5.0), WALK)
            .stand(2.0);
        // Turned round: the house is behind the camera's line now.
        walk.to(Vec3::new(0.0, 0.0, -6.0), 12.0).stand(2.0);
        let held = walk.last();
        assert!(!held.inside && held.distance < 6.0, "{held:?}");
        walk.scroll(-1.0).stand(3.0);
        assert!(walk.last().distance > 11.0, "{:?}", walk.last());
    }

    /// **In a cupboard the camera is in the head** (#2109), and the body out
    /// of its own view, without coming and going as one shifts about.
    #[test]
    fn in_a_cupboard_the_body_leaves_its_view_and_stays_out() {
        let cupboard = [
            (Vec3::new(0.0, 2.15, 0.0), Vec3::new(1.4, 0.2, 1.4)),
            (Vec3::new(-0.65, 1.0, 0.0), Vec3::new(0.2, 2.1, 1.4)),
            (Vec3::new(0.65, 1.0, 0.0), Vec3::new(0.2, 2.1, 1.4)),
            (Vec3::new(0.0, 1.0, -0.65), Vec3::new(1.4, 2.1, 0.2)),
            (Vec3::new(0.0, 1.0, 0.65), Vec3::new(1.4, 2.1, 0.2)),
        ];
        let mut walk = Walk::among(&cupboard, Vec3::ZERO, 60.0);
        walk.stand(1.0);
        assert!(walk.last().hides, "{:?}", walk.last());
        for i in 0..6 {
            let z = if i % 2 == 0 { -0.15 } else { 0.15 };
            walk.to(Vec3::new(0.0, 0.0, z), 0.5);
        }
        let shown = walk.seen[30..].iter().filter(|f| !f.hides).count();
        assert_eq!(shown, 0);
        assert!(walk.last().camera.y > 1.5, "at the eyes: {:?}", walk.last());
    }

    /// **Set down in a room, the first picture is of the room** (#2109): a
    /// gateway into a cave does not open on its roof.
    #[test]
    fn a_body_set_down_in_a_room_is_seen_there_at_once() {
        let mut walk = Walk::among(&house(), Vec3::new(0.0, 0.0, 60.0), 60.0);
        walk.stand(1.0);
        walk.app
            .world_mut()
            .get_mut::<PanOrbitCamera>(walk.camera)
            .unwrap()
            .focus = Vec3::Y * MIDDLE;
        walk.frame(Vec3::ZERO);
        let first = walk.last();
        assert!(first.inside && first.distance < 5.0, "{first:?}");
        assert!(!walk.view_is_barred(first));
    }

    /// **Switched off, it is the camera there was** (#2109).
    #[test]
    fn switched_off_the_camera_stays_outside() {
        let mut walk = Walk::among(&house(), FAR, 60.0);
        walk.app
            .world_mut()
            .resource_mut::<LocalSettings>()
            .camera_comes_inside = false;
        walk.to(Vec3::ZERO, WALK).stand(1.0);
        assert_eq!(walk.times_in(), 0);
        assert!((walk.last().distance - crate::basis::view::ORBIT_RADIUS).abs() < 1e-3);
    }

    /// **Only what stands fast is in the way** (#2109): somebody else's body
    /// and a gateway's veil between the camera and the person do not draw it
    /// in further than the room does.
    #[test]
    fn bodies_and_veils_are_not_in_the_way() {
        let distance = |with: bool| {
            let mut walk = Walk::among(&house(), Vec3::ZERO, 60.0);
            if with {
                let at = Transform::from_xyz(0.0, 1.4, 1.2);
                let world = walk.app.world_mut();
                world.spawn((RigidBody::Kinematic, Collider::sphere(0.4), at));
                world.spawn((RigidBody::Static, Sensor, Collider::sphere(0.4), at));
            }
            walk.stand(2.0).last().distance
        };
        assert!((distance(true) - distance(false)).abs() < 1e-3);
    }

    /// Settings saved before there was this one open with it on.
    #[test]
    fn older_settings_come_inside() {
        let older = r#"{"smooth_kinematics":false,"camera_ground_clearance_m":2.0}"#;
        let read: LocalSettings = serde_json::from_str(older).expect("older settings open");
        assert!(read.camera_comes_inside && !read.smooth_kinematics);
    }

    /// The spring is the same move however the time is cut.
    #[test]
    fn the_spring_is_exact() {
        let whole = settle(9.0, 0.0, 4.0, 0.5);
        let mut cut = (9.0, 0.0);
        for _ in 0..50 {
            cut = settle(cut.0, cut.1, 4.0, 0.01);
        }
        assert!((whole.0 - cut.0).abs() < 1e-3 && (whole.1 - cut.1).abs() < 1e-2);
    }
}
