//! Benches for the presets that leave the ground, for tests anywhere in the
//! crate: one body wearing a record, over a flat floor whose top is at
//! y = 0, with the game's own systems in `FixedUpdate` as
//! [`super::PlayerPlugin`] schedules them and avian's step after them -
//! stepped by hand, one fixed step at a time, with whatever keys the test
//! holds down.
//!
//! * [`FlightBench`] (#1430) runs the flight systems.
//! * [`DriveBench`] (#1524) runs the car's: suspension, drive, uprighting.
//! * [`run_at_frame_rate`] (#1548) runs every vehicle's systems the way the
//!   game's frames do, at a display's frame rate, rather than step by step.
//!
//! Both keep gravity, unlike the planar drive probe in `spawn`'s tests,
//! which turns it off because a car's feel on the flat does not need it. A
//! flight is nothing but gravity and the thrust that cancels it, and a jump
//! is nothing but gravity.
//!
//! The floor is physics; the ground's height a flight looks ahead at is the
//! game's [`FinishedHeightMap`], flat at 0 until a test lays another
//! ([`FlightBench::ground`]) - as it lays the blocks that stand on it. The
//! car reads only the physics, through its suspension rays.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::pds::avatar::AvatarRecord;
use crate::state::LiveAvatarRecord;
use crate::terrain::FinishedHeightMap;

/// The heightmap a bench lays: this many samples a side, a metre apart, so
/// it covers the world from -256 to 256 m.
const GROUND_SAMPLES: usize = 513;

/// The physics floor, as wide as the heightmap, in cells 8 m a side.
const FLOOR_M: f32 = 512.0;
const FLOOR_CELLS: usize = 64;

/// The game's fixed step: Bevy's default, which the game keeps.
pub const BENCH_HZ: f64 = 64.0;

/// Every key a flight can hold.
const FLIGHT_KEYS: [KeyCode; 8] = [
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyA,
    KeyCode::KeyD,
    KeyCode::KeyQ,
    KeyCode::KeyE,
    KeyCode::Space,
    KeyCode::ShiftLeft,
];

/// The car's key table (#1533): every key the car reads, and what it does
/// on the ground and in the air. A drive holds these; and the controls
/// sheet's guard, in `ui::toolbar`, checks the sheet's skiff rows against
/// them.
pub use super::car::{CAR_KEYS, InTheAir, OnTheGround};

/// The app both benches stand on: the floor, and one body wearing `record`
/// posed at `at`, built through the game's own spawn path, with `systems`
/// in `FixedUpdate` - the real ones, in the order `PlayerPlugin` chains
/// them.
fn bench_app<M>(
    record: &AvatarRecord,
    at: Transform,
    systems: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>,
) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(crate::player::GamePhysics)
        .insert_resource(Time::<Fixed>::from_hz(BENCH_HZ))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(LiveAvatarRecord(record.clone()))
        // What an on-foot body's walk and flight read (#1861).
        .init_resource::<crate::water::WaterSurfaces>()
        .init_resource::<super::humanoid::JumpQueued>()
        .init_resource::<super::RigHold>()
        .add_systems(FixedUpdate, systems);
    let body = furnish(&mut app, record, at);
    // `App::update` would do these on its first run; the bench drives
    // the schedules by hand, and some of avian's resources land in them.
    app.finish();
    app.cleanup();
    on_one_thread(&mut app);
    (app, body)
}

/// Has every schedule `app` holds by now run its systems on the thread that
/// steps it, one after another. For a test's app of one body: its systems
/// take microseconds each, and Bevy's own way, each handed to whichever
/// thread is free, spent seven tenths of a bench's time waiting for one. Both
/// keep the order the schedule asks for; where it asks for none, this one
/// always takes the same.
pub fn on_one_thread(app: &mut App) {
    use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
    for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}

/// The floor, and one body wearing `record` posed at `at`, built through
/// the game's own spawn path.
fn furnish(app: &mut App, record: &AvatarRecord, at: Transform) -> Entity {
    // The floor is a heightfield, built by the builder the game's terrain
    // uses (with parry's internal-edge fix, #1538), and of the heightmap's
    // size: against one box thousands of metres across a shape cast stops
    // centimetres short of it. The builder spans what the mesh does, a
    // map's samples less one times its scale, so FLOOR_CELLS + 1 samples
    // FLOOR_M / FLOOR_CELLS apart span FLOOR_M.
    let floor =
        bevy_symbios_ground::build_heightfield_collider(&bevy_symbios_ground::HeightMap::new(
            FLOOR_CELLS + 1,
            FLOOR_CELLS + 1,
            FLOOR_M / FLOOR_CELLS as f32,
        ));
    // The flight benches fly out past the floor's edge, so its size steers
    // them: 8 m wider, one came round again and did not land in time.
    let spans = floor.shape().as_heightfield().map(|field| field.scale());
    assert_eq!(
        spans,
        Some(Vec3::new(FLOOR_M, 1.0, FLOOR_M)),
        "the bench floor is not {FLOOR_M} m across: has the builder's extent changed?"
    );
    app.world_mut()
        .spawn((RigidBody::Static, floor, Transform::IDENTITY));
    let body = app
        .world_mut()
        .spawn(super::spawn::chassis_root_bundle(at))
        .id();
    let mut commands = app.world_mut().commands();
    super::preset::build_preset_components(&mut commands, body, &record.locomotion);
    app.world_mut().flush();
    body
}

/// The game's heightmap with the ground at `height` at each point (x, z).
fn heightmap(height: impl Fn(Vec2) -> f32) -> FinishedHeightMap {
    let half = (GROUND_SAMPLES - 1) as f32 * 0.5;
    let mut heightmap = bevy_symbios_ground::HeightMap::new(GROUND_SAMPLES, GROUND_SAMPLES, 1.0);
    for z in 0..GROUND_SAMPLES {
        for x in 0..GROUND_SAMPLES {
            heightmap.set(x, z, height(Vec2::new(x as f32 - half, z as f32 - half)));
        }
    }
    FinishedHeightMap(heightmap, None)
}

/// Cut the benches' floor to the heights of `land`, by the builder the game's
/// terrain uses.
fn cut_the_floor(app: &mut App, land: &bevy_symbios_ground::HeightMap) {
    let cut = bevy_symbios_ground::build_heightfield_collider(land);
    let world = app.world_mut();
    for mut collider in world.query::<&mut Collider>().iter_mut(world) {
        if collider.shape().as_heightfield().is_some() {
            *collider = cut.clone();
        }
    }
}

/// A fixed block, `half` its half-extents, placed by `at`.
fn spawn_block(app: &mut App, at: Transform, half: Vec3) {
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(half.x * 2.0, half.y * 2.0, half.z * 2.0),
        at,
    ));
    // The spawn lands in avian's collider trees on its next step.
}

/// Hold `keys` down, and let go of every other key in `every`.
fn hold_keys(app: &mut App, keys: &[KeyCode], every: &[KeyCode]) {
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    for key in every {
        if keys.contains(key) {
            input.press(*key);
        } else {
            input.release(*key);
        }
    }
}

/// One fixed step of the game's loop: the systems, then avian's step,
/// with the generic `Time` set to the fixed clock as Bevy's `FixedMain`
/// sets it - which is where avian reads its timestep from.
fn fixed_step(app: &mut App) {
    fixed_step_reading(app, |_| {});
}

/// [`fixed_step`], with `between` run on the world after the systems and
/// before avian's step: what the systems leave avian to read.
fn fixed_step_reading(app: &mut App, between: impl FnOnce(&mut World)) {
    let dt = std::time::Duration::from_secs_f64(1.0 / BENCH_HZ);
    let world = app.world_mut();
    world.resource_mut::<Time<Fixed>>().advance_by(dt);
    let fixed = *world.resource::<Time<Fixed>>();
    *world.resource_mut::<Time>() = fixed.as_generic();
    world.run_schedule(FixedUpdate);
    between(world);
    world.run_schedule(FixedPostUpdate);
}

pub struct FlightBench {
    app: App,
    body: Entity,
    steps: u64,
}

impl FlightBench {
    /// A body wearing `record`, its origin at `at`, facing -Z.
    pub fn new(record: &AvatarRecord, at: Vec3) -> Self {
        // THE REAL SYSTEMS, in the order `PlayerPlugin` chains them. Each
        // stands down for a body that is not its preset.
        let (app, body) = bench_app(
            record,
            Transform::from_translation(at),
            (
                super::preset::sync_chassis,
                super::helicopter::apply_helicopter_stabilization,
                super::airplane::apply_airplane_uprighting,
                super::airplane::read_airplane_keys,
                super::airplane::fly_airplane,
                super::helicopter::apply_helicopter_forces,
                // A winged body on foot (#1861): its flight, then the walk
                // that moves it on its feet, then the jump latch's wipe.
                super::flight::read_flight_keys,
                super::flight::fly_on_foot,
                super::humanoid::end_lying_turns,
                super::humanoid::apply_humanoid_walk,
                super::footing::stand_on_slopes,
                super::humanoid::clear_jump_queue,
            )
                .chain(),
        );
        let mut bench = Self {
            app,
            body,
            steps: 0,
        };
        bench.ground(|_| 0.0);
        bench
    }

    /// Lay the ground's height, as the game's heightmap has it, from
    /// `height` at each point (x, z). The physics floor stays where it is:
    /// blocks are what a body can touch.
    pub fn ground(&mut self, height: impl Fn(Vec2) -> f32) {
        self.app.world_mut().insert_resource(heightmap(height));
    }

    /// Lay the ground at `height`, as the game's terrain lies: its heightmap,
    /// as [`Self::ground`] has it, and the physics floor cut to the same
    /// heights by the builder the game's terrain uses. A body can stand on it,
    /// run into it - and, as in the game, get under it.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn terrain(&mut self, height: impl Fn(Vec2) -> f32) {
        let heights = heightmap(height);
        cut_the_floor(&mut self.app, &heights.0);
        self.app.world_mut().insert_resource(heights);
    }

    /// A fixed block, `half` its half-extents, placed by `at`: a wall, a
    /// roof over the body, or - turned - a slope.
    pub fn block(&mut self, at: Transform, half: Vec3) {
        spawn_block(&mut self.app, at, half);
    }

    /// A body wearing `record` set down on the floor at `(x, z)`, facing -Z:
    /// what it stands on two centimetres over it - a rotorcraft's box, an
    /// airplane's wheels (#1615) - the start a take-off is measured from,
    /// read off the record's own box rather than written down for one
    /// craft.
    pub fn set_down(record: &AvatarRecord, x: f32, z: f32) -> Self {
        let stands = match &record.locomotion {
            crate::pds::LocomotionConfig::Helicopter(p) => p.chassis_half_extents.0[1],
            crate::pds::LocomotionConfig::Airplane(p) => {
                p.chassis_half_extents.0[1] + p.gear_height.0
            }
            // A winged body on foot (#1861) stands on its capsule's bottom.
            crate::pds::LocomotionConfig::Humanoid(p) => p.total_height() * 0.5,
            _ => panic!("the flight bench sets down a flying preset"),
        };
        Self::new(record, Vec3::new(x, stands + 0.02, z))
    }

    /// An airplane's throttle (#1615), from 0 (closed) to 1 (full).
    pub fn throttle(&self) -> f32 {
        self.component::<super::airplane::Throttle>().0
    }

    /// Set an airplane's throttle, as if the keys had left it there.
    pub fn set_throttle(&mut self, setting: f32) {
        let body = self.body;
        if let Some(mut throttle) = self
            .app
            .world_mut()
            .get_mut::<super::airplane::Throttle>(body)
        {
            throttle.0 = setting;
        }
    }

    /// Its velocity (m/s).
    pub fn velocity(&self) -> Vec3 {
        self.component::<LinearVelocity>().0
    }

    /// Its angular velocity (rad/s).
    pub fn angular_velocity(&self) -> Vec3 {
        self.component::<AngularVelocity>().0
    }

    /// Put a rotorcraft that is where it was placed in the air aloft,
    /// holding itself up (#1612). A fresh chassis starts LANDED and comes
    /// down onto what is under it, as the game's set-down wants; a bench
    /// that places a craft high to study its flight says so with this. A
    /// body of any other preset is left as it is.
    pub fn aloft(mut self) -> Self {
        let body = self.body;
        if let Some(mut lift) = self
            .app
            .world_mut()
            .get_mut::<super::helicopter::RotorLift>(body)
        {
            *lift = super::helicopter::RotorLift::aloft();
        }
        self
    }

    /// Set the body moving at `velocity`, as if it had been flying.
    pub fn set_velocity(&mut self, velocity: Vec3) {
        let body = self.body;
        if let Some(mut moving) = self.app.world_mut().get_mut::<LinearVelocity>(body) {
            moving.0 = velocity;
        }
    }

    /// Set the body turning at `spin` (rad/s, world axes), as a gust or a
    /// bump would.
    pub fn set_angular_velocity(&mut self, spin: Vec3) {
        let body = self.body;
        if let Some(mut turning) = self.app.world_mut().get_mut::<AngularVelocity>(body) {
            turning.0 = spin;
        }
    }

    /// Turn the body to `rotation` where it stands, as a crash would leave
    /// it.
    pub fn set_rotation(&mut self, rotation: Quat) {
        let body = self.body;
        let world = self.app.world_mut();
        if let Some(mut turned) = world.get_mut::<Rotation>(body) {
            turned.0 = rotation;
        }
        if let Some(mut transform) = world.get_mut::<Transform>(body) {
            transform.rotation = rotation;
        }
    }

    /// Hold `keys` down, and let go of every other flight key.
    pub fn hold(&mut self, keys: &[KeyCode]) {
        hold_keys(&mut self.app, keys, &FLIGHT_KEYS);
    }

    /// Press Space for the next step, as the game's jump latch hands a tap
    /// to the first fixed step after it (#852): a winged body's take-off or
    /// beat (#1861). Held or not is [`Self::hold`]'s.
    pub fn tap(&mut self) {
        self.app
            .world_mut()
            .resource_mut::<super::humanoid::JumpQueued>()
            .0 = true;
    }

    /// A winged body's flight (#1861).
    pub fn flight(&self) -> super::flight::Flight {
        *self.component::<super::flight::Flight>()
    }

    /// Set a winged body's flight, as if it had been flying so (#1861).
    pub fn set_flight(&mut self, flight: super::flight::Flight) {
        let body = self.body;
        if let Some(mut flying) = self.app.world_mut().get_mut::<super::flight::Flight>(body) {
            *flying = flight;
        }
    }

    /// Wear `record` in place, as the game's locomotion hot-swap does a
    /// worn avatar of another kind (#1851): the record live, the old
    /// preset's physics stripped and the new one's built, the body raised by
    /// what the new collider reaches below the old one. No visuals: the
    /// bench draws nothing.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn wear(&mut self, record: &AvatarRecord) {
        let body = self.body;
        let world = self.app.world_mut();
        let old = world.get::<Collider>(body).cloned();
        let pose = world
            .get::<Position>(body)
            .zip(world.get::<Rotation>(body))
            .map(|(position, rotation)| (position.0, rotation.0));
        if let (Some(old), Some((at, rotation))) = (old, pose)
            && let Some(y) = super::preset::re_seat(
                at,
                rotation,
                &old,
                &super::preset::chassis_collider(&record.locomotion),
                None,
            )
            && let Some(mut position) = world.get_mut::<Position>(body)
        {
            position.y = y;
        }
        world.insert_resource(LiveAvatarRecord(record.clone()));
        let mut commands = world.commands();
        super::preset::strip_preset_components(&mut commands, body);
        super::preset::build_preset_components(&mut commands, body, &record.locomotion);
        world.flush();
    }

    /// One fixed step of the game's loop: the flight systems, then avian's
    /// step.
    pub fn step(&mut self) {
        fixed_step(&mut self.app);
        self.steps += 1;
    }

    /// [`Self::step`], with `between` run on the world after the flight
    /// systems and before avian's step.
    pub fn step_reading(&mut self, between: impl FnOnce(&mut World)) {
        fixed_step_reading(&mut self.app, between);
        self.steps += 1;
    }

    /// The bench's world, for what a test reads of it the way the game
    /// does - a system param over it, say - or runs in it.
    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }

    /// Seconds of physics stepped so far.
    pub fn elapsed(&self) -> f64 {
        self.steps as f64 / BENCH_HZ
    }

    pub fn position(&self) -> Vec3 {
        self.component::<Position>().0
    }

    pub fn rotation(&self) -> Quat {
        self.component::<Rotation>().0
    }

    /// The lowest point of the body's collider, as it stands.
    pub fn underside(&self) -> f32 {
        self.component::<Collider>()
            .aabb(self.position(), self.rotation(), 0.0)
            .min
            .y
    }

    fn component<C: Component>(&self) -> &C {
        self.app
            .world()
            .get::<C>(self.body)
            .expect("the bench body has every physics component")
    }
}

/// The car's bench (#1524): the flight bench's floor and body, driven by the
/// car's own three systems - suspension, drive, uprighting - in the order
/// `PlayerPlugin` chains them, with gravity on.
///
/// Unlike [`FlightBench`] it lays no heightmap: the car reads the ground
/// only through its suspension rays, so the physics floor and the blocks a
/// test places on it are all the ground it has - a ramp is a tilted
/// [`DriveBench::block`].
pub struct DriveBench {
    app: App,
    body: Entity,
    steps: u64,
}

/// Whether the bench's player is typing into a text field, which is what
/// stands the drive down in the game: `PlayerPlugin` gates
/// `apply_car_drive` on egui keyboard focus (and on two modal holds that
/// work the same way), and leaves the suspension and the uprighting to run.
#[derive(Resource, Default)]
struct Typing(bool);

fn not_typing(typing: Res<Typing>) -> bool {
    !typing.0
}

impl DriveBench {
    /// A body wearing `record`, posed by `at`.
    pub fn new(record: &AvatarRecord, at: Transform) -> Self {
        let (mut app, body) = bench_app(
            record,
            at,
            (
                super::preset::sync_chassis,
                super::car::apply_car_suspension,
                super::car::apply_car_drive.run_if(not_typing),
                super::car::apply_car_uprighting,
            )
                .chain(),
        );
        app.init_resource::<Typing>();
        Self {
            app,
            body,
            steps: 0,
        }
    }

    /// Run the car's suspension with `stop` for its bump stop - see
    /// `CarBumpStop::OFF` - in place of the game's.
    pub fn bump_stop(&mut self, stop: super::car::CarBumpStop) {
        self.app.world_mut().insert_resource(stop);
    }

    /// Put the player's focus in a text field, or take it out: the drive
    /// stands down as it does in the game, and nothing else does.
    pub fn typing(&mut self, typing: bool) {
        self.app.world_mut().resource_mut::<Typing>().0 = typing;
    }

    /// A car wearing `record` standing still on the floor at `(x, z)`,
    /// facing -Z: dropped from where its springs will hold it and given
    /// half a second to settle.
    pub fn parked(record: &AvatarRecord, x: f32, z: f32) -> Self {
        let crate::pds::LocomotionConfig::Car(p) = &record.locomotion else {
            panic!("the drive bench is for the car preset");
        };
        // The spring carries a quarter of the weight at each corner.
        let sag = p.mass.0 * 9.81 / (4.0 * p.suspension_stiffness.0.max(1.0));
        let ride = p.chassis_half_extents.0[1] + p.suspension_rest_length.0 - sag;
        let mut bench = Self::new(record, Transform::from_xyz(x, ride, z));
        bench.run(0.5);
        bench
    }

    /// A fixed block, `half` its half-extents, placed by `at`: a wall, or -
    /// turned - a ramp.
    pub fn block(&mut self, at: Transform, half: Vec3) {
        spawn_block(&mut self.app, at, half);
    }

    /// Set the body moving at `velocity`.
    pub fn set_velocity(&mut self, velocity: Vec3) {
        let body = self.body;
        if let Some(mut moving) = self.app.world_mut().get_mut::<LinearVelocity>(body) {
            moving.0 = velocity;
        }
    }

    /// Set the body turning at `spin` (rad/s, world axes).
    pub fn set_angular_velocity(&mut self, spin: Vec3) {
        let body = self.body;
        if let Some(mut turning) = self.app.world_mut().get_mut::<AngularVelocity>(body) {
            turning.0 = spin;
        }
    }

    /// Hold `keys` down, and let go of every other key the car reads.
    pub fn hold(&mut self, keys: &[KeyCode]) {
        hold_keys(&mut self.app, keys, &CAR_KEYS.map(|car_key| car_key.key));
    }

    /// One fixed step of the game's loop: the car's systems, then avian's
    /// step.
    pub fn step(&mut self) {
        fixed_step(&mut self.app);
        self.steps += 1;
    }

    /// Step for `secs` seconds with the keys as they are held.
    pub fn run(&mut self, secs: f64) {
        for _ in 0..(secs * BENCH_HZ).round() as usize {
            self.step();
        }
    }

    /// The bench's world, as [`FlightBench::world_mut`] gives its own: for
    /// what a test reads of it the way the game does, or runs in it - the
    /// agent's steering, say (#1531).
    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }

    /// Seconds of physics stepped so far.
    pub fn elapsed(&self) -> f64 {
        self.steps as f64 / BENCH_HZ
    }

    pub fn position(&self) -> Vec3 {
        self.component::<Position>().0
    }

    pub fn rotation(&self) -> Quat {
        self.component::<Rotation>().0
    }

    pub fn velocity(&self) -> Vec3 {
        self.component::<LinearVelocity>().0
    }

    pub fn angular_velocity(&self) -> Vec3 {
        self.component::<AngularVelocity>().0
    }

    /// The lowest point of the chassis box, as it stands.
    pub fn underside(&self) -> f32 {
        self.component::<Collider>()
            .aabb(self.position(), self.rotation(), 0.0)
            .min
            .y
    }

    /// What the suspension rays found on the last step.
    pub fn contact(&self) -> super::car::CarContact {
        *self.component::<super::car::CarContact>()
    }

    /// The chassis' linear and angular damping as avian will apply them.
    pub fn damping(&self) -> (f32, f32) {
        (
            self.component::<LinearDamping>().0,
            self.component::<AngularDamping>().0,
        )
    }

    fn component<C: Component>(&self) -> &C {
        self.app
            .world()
            .get::<C>(self.body)
            .expect("the bench car has every physics component")
    }
}

/// The walker's bench (#1802): the floor and one on-foot body, walked by the
/// controller's own systems in the order `PlayerPlugin` chains them - the
/// chassis sync, the end of a lying body's turn, the walk, the jump queue -
/// with gravity on and no water unless a test lays some. No camera, so the
/// walk's forward is -Z and D walks toward +X; no rigged body, so it walks
/// at its run's share ([`super::humanoid`]'s fallback).
#[cfg(any(test, feature = "test-kit"))]
pub struct WalkBench {
    app: App,
    body: Entity,
    steps: u64,
}

#[cfg(any(test, feature = "test-kit"))]
impl WalkBench {
    /// Every key a walk reads.
    const KEYS: [KeyCode; 6] = [
        KeyCode::KeyW,
        KeyCode::KeyS,
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::ShiftLeft,
        KeyCode::Space,
    ];

    /// A body wearing `record`, its origin at `at`, facing -Z.
    pub fn new(record: &AvatarRecord, at: Vec3) -> Self {
        let (mut app, body) = bench_app(
            record,
            Transform::from_translation(at),
            (
                super::preset::sync_chassis,
                super::humanoid::end_lying_turns,
                super::humanoid::apply_humanoid_walk,
                super::footing::stand_on_slopes,
                super::humanoid::clear_jump_queue,
            )
                .chain(),
        );
        app.insert_resource(crate::water::WaterSurfaces {
            planes: Vec::new(),
            ..Default::default()
        })
        .init_resource::<super::humanoid::JumpQueued>()
        .init_resource::<super::RigHold>();
        Self {
            app,
            body,
            steps: 0,
        }
    }

    /// A body wearing `record` set down on the floor at `(x, z)` facing -Z,
    /// given a second to settle.
    pub fn standing(record: &AvatarRecord, x: f32, z: f32) -> Self {
        let at = super::preset::set_down_height(&record.locomotion);
        let mut bench = Self::new(record, Vec3::new(x, at, z));
        bench.run(1.0);
        bench
    }

    /// A fixed block, `half` its half-extents, placed by `at`: a wall, or a
    /// step.
    pub fn block(&mut self, at: Transform, half: Vec3) {
        spawn_block(&mut self.app, at, half);
    }

    /// Cut the floor to the heights of `land`, its middle the bench's.
    pub fn land(&mut self, land: &bevy_symbios_ground::HeightMap) {
        cut_the_floor(&mut self.app, land);
    }

    /// Put the body at `at`, moving at `velocity`.
    pub fn put(&mut self, at: Vec3, velocity: Vec3) {
        let body = self.body;
        let rotation = self.rotation();
        self.world_mut().entity_mut(body).insert((
            Position(at),
            Transform::from_translation(at).with_rotation(rotation),
            LinearVelocity(velocity),
        ));
    }

    /// Hold `keys` down, and let go of every other key a walk reads.
    pub fn hold(&mut self, keys: &[KeyCode]) {
        hold_keys(&mut self.app, keys, &Self::KEYS);
    }

    /// Jump on the next step, as a tap of Space the game latched.
    pub fn jump(&mut self) {
        self.world_mut()
            .resource_mut::<super::humanoid::JumpQueued>()
            .0 = true;
    }

    /// One fixed step: the walk's systems, then avian's step.
    pub fn step(&mut self) {
        fixed_step(&mut self.app);
        self.steps += 1;
    }

    /// Seconds of physics stepped so far.
    pub fn elapsed(&self) -> f64 {
        self.steps as f64 / BENCH_HZ
    }

    /// Step for `secs` seconds with the keys as they are held.
    pub fn run(&mut self, secs: f64) {
        for _ in 0..(secs * BENCH_HZ).round() as usize {
            self.step();
        }
    }

    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }

    /// The walker's chassis.
    pub fn body(&self) -> Entity {
        self.body
    }

    pub fn position(&self) -> Vec3 {
        self.component::<Position>().0
    }

    pub fn rotation(&self) -> Quat {
        self.component::<Rotation>().0
    }

    pub fn velocity(&self) -> Vec3 {
        self.component::<LinearVelocity>().0
    }

    pub fn angular_velocity(&self) -> Vec3 {
        self.component::<AngularVelocity>().0
    }

    /// The body's collider, as avian holds it.
    pub fn collider(&self) -> &Collider {
        self.component::<Collider>()
    }

    fn component<C: Component>(&self) -> &C {
        self.app
            .world()
            .get::<C>(self.body)
            .expect("the bench walker has every physics component")
    }
}

/// The poses [`run_at_frame_rate`] records, one after each fixed step.
#[derive(Resource, Default)]
struct StepPoses(Vec<(Vec3, Quat)>);

fn record_step_pose(
    bodies: Query<(&Position, &Rotation), With<crate::state::LocalPlayer>>,
    mut poses: ResMut<StepPoses>,
) {
    if let Ok((position, rotation)) = bodies.single() {
        poses.0.push((position.0, rotation.0));
    }
}

/// One body wearing `record`, posed by `at` over the benches' floor - under
/// water up to `water` when given - with `keys` held, run as the game runs
/// it (#1548): in frames of `1 / fps`
/// seconds, each taking as many fixed steps as the frame's time holds - none
/// at all, or several - with the chassis eased between steps and the
/// scene's transforms propagated after them, as `PostUpdate` does. Every
/// preset's fixed-step systems run, in the order `PlayerPlugin` chains them
/// (each stands down for a body that is not its preset). The pose after
/// each of the first `steps` fixed steps.
///
/// The benches above step the physics by hand and propagate nothing, so a
/// system that read the pose a frame leaves - `GlobalTransform` - instead of
/// the physics' own read it one step late, always, as at a frame rate of 64
/// or a whole fraction of it; only frames of another length show the rest.
pub fn run_at_frame_rate(
    record: &AvatarRecord,
    at: Transform,
    water: Option<f32>,
    keys: &[KeyCode],
    fps: f64,
    steps: usize,
) -> Vec<(Vec3, Quat)> {
    let (mut app, _) = frame_rate_app(record, at, water, keys, fps);
    while app.world().resource::<StepPoses>().0.len() < steps {
        app.update();
    }
    let mut poses = std::mem::take(&mut app.world_mut().resource_mut::<StepPoses>().0);
    poses.truncate(steps);
    poses
}

/// The app [`run_at_frame_rate`] runs, and its body: whole frames, the body
/// drawn between its steps.
pub fn frame_rate_app(
    record: &AvatarRecord,
    at: Transform,
    water: Option<f32>,
    keys: &[KeyCode],
    fps: f64,
) -> (App, Entity) {
    frame_rate_app_with(record, at, water, keys, fps, |_| {})
}

/// [`frame_rate_app`] with whatever `more` puts into it.
pub fn frame_rate_app_with(
    record: &AvatarRecord,
    at: Transform,
    water: Option<f32>,
    keys: &[KeyCode],
    fps: f64,
    more: impl FnOnce(&mut App),
) -> (App, Entity) {
    let mut app = App::new();
    // Whole frames run avian's housekeeping too, which reads mesh events.
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
    ))
    .init_asset::<Mesh>()
    .add_plugins(crate::player::GamePhysics)
    .insert_resource(Time::<Fixed>::from_hz(BENCH_HZ))
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_secs_f64(1.0 / fps),
    ))
    .init_resource::<ButtonInput<KeyCode>>()
    .insert_resource(crate::water::WaterSurfaces {
        planes: water
            .map(|y| crate::water::WaterPlane {
                world_from_local: Transform::from_xyz(0.0, y, 0.0),
                local_half_extents: Vec2::splat(FLOOR_M * 0.5),
                flow_strength: 0.0,
                owner: crate::water::WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            })
            .into_iter()
            .collect(),
        ..Default::default()
    })
    .init_resource::<super::humanoid::JumpQueued>()
    .init_resource::<super::RigHold>()
    .init_resource::<StepPoses>()
    .insert_resource(LiveAvatarRecord(record.clone()))
    .insert_resource(heightmap(|_| 0.0))
    .add_systems(
        FixedUpdate,
        (
            super::preset::sync_chassis,
            super::hover_boat::apply_hover_boat_suspension,
            super::hover_boat::apply_hover_boat_buoyancy,
            super::helicopter::apply_helicopter_stabilization,
            super::airplane::apply_airplane_uprighting,
            super::hover_boat::apply_hover_boat_drive,
            super::hover_boat::apply_hover_boat_uprighting,
            super::humanoid::end_lying_turns,
            super::humanoid::apply_humanoid_walk,
            super::footing::stand_on_slopes,
            super::humanoid::clear_jump_queue,
            super::airplane::read_airplane_keys,
            super::airplane::fly_airplane,
            super::helicopter::apply_helicopter_forces,
            super::car::apply_car_suspension,
            super::car::apply_car_drive,
            super::car::apply_car_uprighting,
        )
            .chain(),
    )
    .add_systems(FixedLast, record_step_pose);
    more(&mut app);
    let body = furnish(&mut app, record, at);
    app.finish();
    app.cleanup();
    on_one_thread(&mut app);
    {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for key in keys {
            input.press(*key);
        }
    }
    (app, body)
}

#[cfg(test)]
mod frame_rate_tests {
    use super::*;
    use crate::pds::LocomotionConfig;

    /// Three seconds of the game's fixed steps.
    const STEPS: usize = 192;

    /// A record wearing `locomotion`'s preset at its defaults.
    fn wearing(locomotion: LocomotionConfig) -> AvatarRecord {
        let mut record = crate::vehicles::avatar_for_did("did:plc:frame-rate-bench");
        record.locomotion = locomotion;
        record
    }

    /// #1548: a body does the same at any frame rate. Its fixed-step
    /// systems read the pose the last frame left - `GlobalTransform`, set by
    /// avian only before its solve and eased by `PostUpdate` - instead of
    /// the physics' own, so a step saw the body a whole step late or part
    /// of one, depending on how many steps the frame held and where it fell
    /// on the step grid: two players on different displays flew the same
    /// jump differently. Each body, with its keys held, must go through the
    /// same poses step for step and to the bit at 12.5, 30, 50 and 144
    /// frames a second as at 64 - each vehicle driven, and the systems no
    /// drive reaches: a car on its side righting itself, a hover-boat
    /// floating, a tilted helicopter levelling, a swimmer at the surface.
    #[test]
    fn a_body_does_the_same_at_any_frame_rate() {
        use std::f32::consts::FRAC_PI_2;
        let car = wearing(LocomotionConfig::Car(Box::default()));
        let car_half = match &car.locomotion {
            LocomotionConfig::Car(p) => p.chassis_half_extents.0,
            _ => unreachable!("a car"),
        };
        let beast = crate::vehicles::beast_record(crate::pds::avatar::locomotion::Beast::Dog);
        let (beast_r, beast_stands) = match &beast.locomotion {
            LocomotionConfig::Humanoid(p) => (p.capsule_radius.0, p.stand_height()),
            _ => unreachable!("a beast on foot"),
        };
        let bodies = [
            (
                "car",
                car.clone(),
                Transform::from_xyz(0.0, 1.2, 0.0),
                None,
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "car on its side",
                car,
                Transform::from_xyz(0.0, car_half[0] + 0.01, 0.0)
                    .with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                None,
                vec![],
            ),
            (
                "hover-boat",
                wearing(LocomotionConfig::HoverBoat(Box::default())),
                Transform::from_xyz(0.0, 1.5, 0.0),
                None,
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "hover-boat afloat",
                wearing(LocomotionConfig::HoverBoat(Box::default())),
                Transform::from_xyz(0.0, 2.6, 0.0),
                Some(2.0),
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "helicopter",
                wearing(LocomotionConfig::Helicopter(Box::default())),
                Transform::from_xyz(0.0, 12.0, 0.0),
                None,
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "tilted helicopter",
                wearing(LocomotionConfig::Helicopter(Box::default())),
                Transform::from_xyz(0.0, 12.0, 0.0)
                    .with_rotation(Quat::from_rotation_x(0.35) * Quat::from_rotation_z(0.25)),
                None,
                vec![],
            ),
            (
                // Parked, her throttle closed (#1615): Space opens it and
                // she rolls off, D steering her.
                "airplane",
                wearing(LocomotionConfig::Airplane(Box::default())),
                Transform::from_xyz(0.0, 0.6, 0.0),
                None,
                vec![KeyCode::Space, KeyCode::KeyD],
            ),
            (
                "swimmer",
                wearing(LocomotionConfig::Humanoid(Box::default())),
                Transform::from_xyz(0.0, 1.6, 0.0),
                Some(2.0),
                vec![KeyCode::KeyW],
            ),
            // A beast lying along its capsule (#1802), walked off on a
            // diagonal so its turn - by its angular velocity, not a written
            // facing - is in the run, and one swimming, its water read off
            // its back.
            (
                "dog",
                beast.clone(),
                Transform::from_xyz(0.0, beast_r + 0.02, 0.0),
                None,
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "swimming dog",
                beast,
                Transform::from_xyz(0.0, 2.0 - 0.9 * beast_stands + beast_r, 0.0),
                Some(2.0),
                vec![KeyCode::KeyW, KeyCode::KeyD],
            ),
            (
                "horse",
                crate::vehicles::beast_record(crate::pds::avatar::locomotion::Beast::Horse),
                Transform::from_xyz(0.0, 0.5, 0.0),
                None,
                vec![KeyCode::KeyS, KeyCode::KeyA],
            ),
        ];
        for (name, record, at, water, keys) in &bodies {
            let locked = run_at_frame_rate(record, *at, *water, keys, 64.0, STEPS);
            let (first, last) = (locked[0], locked[STEPS - 1]);
            let (moved, turned) = (
                first.0.distance(last.0),
                first.1.angle_between(last.1).to_degrees(),
            );
            assert!(
                moved > 0.5 || turned > 20.0,
                "fixture: the {name} went {moved:.2} m and turned {turned:.1} deg - a body that \
                 does nothing shows nothing"
            );
            for fps in [12.5, 30.0, 50.0, 144.0] {
                let other = run_at_frame_rate(record, *at, *water, keys, fps, STEPS);
                if let Some(step) = (0..STEPS).find(|&i| other[i] != locked[i]) {
                    panic!(
                        "the {name} at {fps} frames a second leaves the run at 64 at step {step}: \
                         {:?} against {:?}, and after {STEPS} steps is {:.4} m and {:.3} deg away",
                        other[step],
                        locked[step],
                        other[STEPS - 1].0.distance(locked[STEPS - 1].0),
                        other[STEPS - 1]
                            .1
                            .angle_between(locked[STEPS - 1].1)
                            .to_degrees(),
                    );
                }
            }
        }
    }
}
