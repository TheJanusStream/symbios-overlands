//! Humanoid preset - the "On foot" body: a capsule rigid body with
//! `LockedAxes` keeping it upright, walk/wading/swim controller, jump
//! impulse. A person stands up in the capsule and is turned by its facing
//! written; a four-legged beast lies along it and is turned by its angular
//! velocity, its water read off its back ([`WaterColumn`], `lying_turn`,
//! #1802). A rigged body is drawn by `super::rigged`; a generator body's
//! cosmetic root-level gait animation (bounce / sway / head-turn) lives in
//! [`super::gait`].

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::pds::LocomotionConfig;
use crate::state::{LiveAvatarRecord, LocalPlayer, TravelingTo};
use crate::water::WaterSurfaces;

use super::HumanoidPreset;
use super::footing::{Asked, Footing, Ground, Under, Walker, over_the_ground};

/// The Froude number unshifted travel walks at (#1193, #1323).
///
/// The record's `walk_speed` was named before the engine grew a speed axis,
/// and its default sits far past the engine's Froude-0.5 walk-run transition -
/// a RUN, which milestone #11's diagnosis (symbios-avatar #325) measured
/// every player holding constantly. So the record's field is the **travel**
/// speed the run key asks for, and the walk is derived from the body instead,
/// read back through `Speed::from_froude(..).metres_per_second(rig)` so a
/// child walks slower and a giant faster on the same dimensionless number.
/// Derived, not a record field, on purpose: the lexicon does not move, and
/// every remote peer derives the identical speed from the record and rig it
/// already has.
///
/// **0.49 is the owner's walk (#1323): 1.85 m/s on the default body**, up
/// from the engine's natural-pace calibration point 0.43 (1.73 m/s), which
/// read a little slow in the app. It sits about 1% in speed under the
/// transition (1.87 m/s on that body), and the transition has no hysteresis
/// (`Speed::is_running` is `froude > 0.5`), so anything that jitters a
/// walker's pace upward by 1% draws a run. A local body's pace is avian's
/// own velocity and reads the constant exactly. A remote peer's is
/// differenced from its played-out transform, and that difference was the
/// risk: measured by `turning::probe_a_walking_peer_against_the_walk_run_
/// transition`, the playout itself is exact (Froude 0.4900 at 60 and 144 Hz,
/// jitter up to its whole render delay), and one long receiver frame of
/// 50–99 ms drew a run only because the fill divided by the wrong frame's
/// delta - fixed in `rigged::RiggedTrail`, after which no arm crosses 0.4932.
/// A body on a slope is the owner's eye to judge: the pace is planar, so a
/// slope moves it only through what the solver does to the planar velocity.
const WALK_FROUDE: f32 = 0.49;

/// Unshifted walk as a share of the record's travel speed, while this body
/// is still a naked capsule (#1193).
///
/// The derivation above needs the built rig, and a freshly spawned chassis
/// walks before its body lands. The share is the default body's own
/// derivation over the default record's run, measured by `the_derived_walk_
/// is_a_walk_on_the_engines_own_axis` - 1.848 m/s of 5.0 since #1323 (it was
/// 1.73 of 4.0) - which is that guard's job: the first value written here
/// was estimated off the viewer's pace scale instead (0.64) and the control
/// refuted it. It only steers the capsule for the build's second or two,
/// after which the rig answers.
const WALK_OF_TRAVEL_FALLBACK: f32 = 0.37;

/// The most the planar velocity may speed up, in m/s² (#1323).
///
/// The record's controller lerps the velocity toward the keys at
/// `acceleration` (12/s by default), which from standing is a step of
/// 39 m/s² - a player crossed the whole walking band in two fixed steps, and
/// a planted foot was held against a chassis that had left it behind. This
/// caps what the lerp may add along the velocity, so a start is a short ramp
/// the owner can see. A code constant, on top of the record, so it reaches
/// every avatar; the record's `acceleration` still shapes the approach under
/// it.
///
/// **9 m/s² is the owner's, by eye (#1323).** The sweep began from the
/// playbook's human load response (about 0.3 s from standing to a walk, §4,
/// about 6 m/s²), and 6 read too slow in the app. Measured through the real
/// controller (`speed_change::probe_how_fast_a_player_can_change_speed`):
/// 0.281 s from standing to 95% of the 1.85 m/s walk and 0.562 s to the
/// 5.0 m/s run, against 0.234 s for both unramped. The sweep (4 / 6 / 9
/// m/s², the slow-down 1.5x each) found no value better on every figure:
/// every ramp slides the planted soles less on a change of pace and on most
/// turns, and more on a start at the run, because the driver's 0.3 s eased
/// pace trails a ramp by a constant `rate × 0.3 s` for as long as the ramp
/// lasts; 4 m/s² brought the run start's dip back (pelvis −200 mm against
/// −120).
const SPEED_UP_LIMIT: f32 = 9.0;

/// The most the planar velocity may slow down, in m/s² (#1323). Half as
/// steep again as [`SPEED_UP_LIMIT`], so a stop still reads as a stop rather
/// than a coast - 0.188 s from a walk to 5% of it, 0.375 s from a run; the
/// record's `stop_damping` still shapes the tail under it.
const SLOW_DOWN_LIMIT: f32 = 13.5;

/// One fixed step of the planar velocity held to the ramp (#1323): the step
/// the controller proposed, `current → proposed`, with its part ALONG the
/// current velocity capped at [`SPEED_UP_LIMIT`] and [`SLOW_DOWN_LIMIT`], and
/// its part across it - the turn - left as the controller asked.
///
/// **Along the velocity, not on the speed.** A cap on the speed's magnitude
/// alone flips a reversal: the lerp's direction swings through the zero
/// crossing in one step while the capped magnitude is still large, so the
/// body would leap from walking forward to walking backward. Capping the
/// along component instead slows the body to rest down its own line and
/// starts it back up the other way, continuously.
///
/// Under 0.1 m/s - the speed under which the facing calls travel
/// directionless - the along axis is the keys' own direction instead: from
/// standing there is no velocity to measure along, and an exponential stop
/// leaves a crumb pointing wherever it pointed, which would otherwise let a
/// start at right angles to it through uncapped.
fn ramped(current: Vec3, proposed: Vec3, toward: Vec3, dt: f32) -> Vec3 {
    let axis = if current.length_squared() > 0.01 {
        current.normalize()
    } else {
        toward.normalize_or_zero()
    };
    if axis == Vec3::ZERO {
        return proposed;
    }
    let change = proposed - current;
    let along = change.dot(axis);
    let across = change - axis * along;
    current + axis * along.clamp(-SLOW_DOWN_LIMIT * dt, SPEED_UP_LIMIT * dt) + across
}

/// One fixed step of a walker's planar velocity on land: the record's own
/// approach toward `desired` - a lerp at `acceleration` while a key is held,
/// a decay at `stop_damping` when none is - then the ramp ([`ramped`],
/// #1323), after that approach so the record's two rates still shape the
/// curve under the cap. Planar only: the jump's vertical is not its business.
///
/// [`apply_humanoid_walk`]'s step on land and in the wading shallows, and the
/// render tool's for a walker that sets off as a player does (#1759).
///
/// **A body settles under its target, by design** (#1810, measured
/// 2026-11-10). The chassis meets the ground at avian's default friction
/// (0.5; nothing here sets `Friction`), which this lerp works against, and
/// the record's `linear_damping` drags on top: a 1.79 m person walked 1.35 m/s
/// in the game against its 1.76 target (friction 0.37 m/s of the gap, damping
/// 0.04) and ran 4.2 against 4.66 (damping 0.10 there). The walk was tuned by
/// eye at that delivered speed (#1323), and the owner kept the feel over
/// walking at the target; giving the chassis zero friction, or adding the
/// loss back here, would speed every on-foot body up by about 0.4 m/s.
pub fn land_velocity_step(
    current: Vec3,
    desired: Vec3,
    keyed: bool,
    (acceleration, stop_damping): (f32, f32),
    dt: f32,
) -> Vec3 {
    let proposed = if keyed {
        current.lerp(desired, (acceleration * dt).clamp(0.0, 1.0))
    } else {
        // Snappy friction: collapse horizontal velocity to zero fast (stops
        // on a dime at the default `stop_damping`) instead of coasting.
        current * (-stop_damping * dt).exp()
    };
    ramped(current, proposed, desired, dt)
}

/// Update-side jump edge latch (#852). The drive systems run in
/// `FixedUpdate` (64 Hz) but a key's `just_pressed` edge lives for one
/// *render* frame: at 120/144 Hz many render frames execute zero fixed
/// steps, so a Space tap frequently evaporated before any fixed step
/// sampled it - and a hitchy frame running 2+ steps saw the same edge
/// in each, double-firing the impulse. [`latch_jump_input`] converts
/// the render-frame edge into this queued flag; the first fixed step
/// reads it and [`clear_jump_queue`] (chained right after the walk
/// system) wipes it, so exactly one step ever sees a given tap.
#[derive(Resource, Default)]
pub(super) struct JumpQueued(pub(super) bool);

/// Latch Space's render-frame press edge for the fixed step. Registered
/// under the same input gates as [`apply_humanoid_walk`] (egui keyboard
/// focus, visuals-row selection, guard modal), so typing a space in chat
/// never queues a jump for the moment focus returns.
pub(super) fn latch_jump_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut queued: ResMut<JumpQueued>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        queued.0 = true;
    }
}

/// Wipe the jump queue at the end of every fixed step - chained after
/// [`apply_humanoid_walk`] and deliberately NOT input-gated: whether the
/// walk system consumed the edge, ignored it (mid-air, swimming), or was
/// gated off entirely, a queued tap must never outlive the first fixed
/// step that had the chance to act on it.
pub(super) fn clear_jump_queue(mut queued: ResMut<JumpQueued>) {
    if queued.0 {
        queued.0 = false;
    }
}

/// Classification of the humanoid's relationship to the water surface
/// directly beneath them. Drives the three locomotion modes - walking on
/// land, slowed wading with feet under water, and free 3D swimming once the
/// water is deep enough to swim in (see [`SWIM_FROM`]).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum WaterState {
    #[default]
    Dry,
    /// Feet are below the water surface and the body is standing in it.
    /// `depth` is how much of the avatar's height (m) is submerged.
    Wading { depth: f32 },
    /// Deep enough to swim. `depth` is how far below the surface the
    /// avatar's centre is (m) - negative once a floating swimmer's centre
    /// rides above the waterline.
    Swimming { depth: f32 },
}

/// The share of its height a humanoid must have under water to start
/// swimming (#1324): the water at its chin, on the capsule the controller
/// classifies with.
///
/// **A beast's height is the top of its back** (#1802, [`WaterColumn::of`]):
/// its lying capsule is only its trunk's depth tall, and on that a dog would
/// swim in water short of its belly. Over its back the share puts the water
/// above the trunk's middle - where a body as buoyant as a trunk floats - with
/// the head still well out of it: on the default dog, whose back stands
/// 0.70 m, swimming starts at 0.60 m of water, 0.18 m under the lowest point
/// of its head; on the cat at 0.43 m, 0.06 m under; on the horse at 1.54 m,
/// 0.40 m under (`a_beast_swims_from_its_back_with_its_head_out`). A share
/// of the head's height instead would wade a beast with its back under
/// water, which no animal does.
///
/// It used to be the whole height - the head had to go under - and that line
/// was also the only one: a swimmer rising to the surface crossed it the
/// moment its head came out, dropped into the land controller, fell back
/// under and swam again, 21 times a second (measured by
/// `surface::probe_swimming_at_the_surface`), drawn a swim on 109 frames of
/// 256. So swimming now starts here and stops at [`SWIM_UNTIL`], and a
/// swimmer at the surface floats at [`SWIM_FLOAT`], between the two.
const SWIM_FROM: f32 = 0.85;

/// The share of its height under which a swimmer stands up again (#1324):
/// the water below its chest, where it could wade. Well under
/// [`SWIM_FLOAT`], so nothing a floating swimmer does at the surface can
/// reach it; the ground rising under a swimmer coming ashore does.
const SWIM_UNTIL: f32 = 0.6;

/// Where a swimmer at the surface floats (#1324): the share of its height
/// under water when its capsule is as high as swimming lets it rise. The
/// swim controller never carries the body above this line, so surfacing
/// holds here instead of breaking out of the water and falling back.
const SWIM_FLOAT: f32 = 0.8;

// The float line must sit inside the swim on both sides, or a swimmer riding
// it would be classified out of the water it is floating in (#1324).
const _: () = assert!(SWIM_UNTIL < SWIM_FLOAT && SWIM_FLOAT < SWIM_FROM);

/// How fast a swimmer above its float line settles back onto it, in metres
/// a second per metre above (#1324). A quarter of a second's time constant:
/// quick enough that a swimmer surfacing at full vertical speed stops at the
/// line rather than bobbing past it, slow enough to read as water.
const FLOAT_SETTLE: f32 = 4.0;

/// How far below the horizon the camera must look before W dives a swimmer
/// who is afloat at the surface, in radians (#1324): 35°, a deliberate look
/// down, comfortably past the orbit camera's resting 23° (0.4 rad). Under
/// water W follows the camera wherever it looks.
const DIVE_PITCH: f32 = 0.61;

/// Where a bird starts to float and where it stands again, as shares of how deep
/// its feet hang as it floats (engine #587, [`WaterColumn::floats`]). **It sits on
/// the water, so it leaves its feet as soon as the water would carry it**, at its
/// belly and not at its chin, and stands when the ground comes up under it. It
/// starts a little short of that depth, so that who arrives and finds it afloat
/// sees it float; and the two are as far apart as a long leg allows: a flamingo's
/// 0.75 m shows every step of it.
const FLOATS_FROM: f32 = 0.97;
const FLOATS_UNTIL: f32 = 0.90;

/// How far under its line a bird is wholly a diver, as a share of its height, and
/// how much of that passes for floating still: a body that comes down on the water
/// goes a little under before it rises.
const DIVES_AT: f32 = 0.4;
const DIPS: f32 = 0.1;

/// The controller's last water classification for this chassis (#1324).
///
/// Swimming has two thresholds ([`SWIM_FROM`], [`SWIM_UNTIL`]), so which mode
/// a depth between them means depends on the mode the body was already in:
/// this is that memory. Required by [`super::HumanoidPreset`], so every
/// humanoid chassis carries one. The two other classifiers - the UI's mode
/// badge and the rigged body's animation fill - keep memories of their own,
/// because each runs when the controller does not (a focused text field
/// stands the controller down; a remote peer has no controller here).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct HumanoidWater(pub WaterState);

/// The vertical line an on-foot body's water is read along (#1802): from its
/// feet, `drop` under its chassis' origin, up `height`.
///
/// A person's is their capsule, centred on the origin. A beast lying along
/// its capsule has its feet at the capsule's bottom too, but stands as tall
/// as its back, which the capsule - only its trunk's depth - does not reach:
/// its water depths are shares of that (`SWIM_FROM`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterColumn {
    /// How far the feet are under the chassis' origin (m).
    pub drop: f32,
    /// How tall the body stands over them (m).
    pub height: f32,
    /// How deep the feet hang once it floats (m), for a body that sits on the water
    /// rather than swimming in it: a bird's, the engine's `Rig::waterline`.
    pub floats: Option<f32>,
}

impl WaterColumn {
    /// A body `height` tall centred on its origin: a person's capsule.
    pub fn upright(height: f32) -> Self {
        Self {
            drop: height * 0.5,
            height,
            floats: None,
        }
    }

    /// The column an on-foot record stands in: its feet at its collider's
    /// bottom, its height its own ([`crate::pds::HumanoidParams::stand_height`]).
    pub fn of(p: &crate::pds::HumanoidParams) -> Self {
        Self {
            drop: p.total_height() * 0.5,
            height: p.stand_height(),
            floats: None,
        }
    }

    /// The same column, floating as `rig` does. The rig is the record's, so its
    /// owner's controller and everyone who sees it read one line. A body still
    /// building has none yet and swims by its height.
    pub fn floating(self, rig: Option<&symbios_avatar::Rig>) -> Self {
        Self {
            floats: rig
                .and_then(symbios_avatar::Rig::waterline)
                .filter(|line| line.is_finite() && *line > 0.0),
            ..self
        }
    }

    /// How deep its feet are where it starts to swim (m).
    fn swims_from(&self) -> f32 {
        self.floats
            .map_or(SWIM_FROM * self.height, |line| FLOATS_FROM * line)
    }

    /// How deep its feet are where it stands up again (m).
    fn swims_until(&self) -> f32 {
        self.floats
            .map_or(SWIM_UNTIL * self.height, |line| FLOATS_UNTIL * line)
    }

    /// How deep its feet are where it floats (m).
    fn rides(&self) -> f32 {
        self.floats.unwrap_or(SWIM_FLOAT * self.height)
    }

    /// How far a bird whose feet are `submerged` under the surface has dived, `0`
    /// at its line to `1` well below it; `0` for every other body.
    pub fn dived(&self, submerged: f32) -> f32 {
        self.floats.map_or(0.0, |line| {
            let deep = (submerged - line) / (DIVES_AT * self.height).max(1e-3);
            ((deep - DIPS) / (1.0 - DIPS)).clamp(0.0, 1.0)
        })
    }
}

/// Classify the avatar's relationship to the water column at its XZ
/// position, given whether it was swimming a moment ago. The avatar is
/// treated as a vertical line segment of length `height` centred on
/// `chassis_y` - its feet at `chassis_y - height/2` - which is
/// [`water_state`] along [`WaterColumn::upright`].
///
/// Returns [`WaterState::Dry`] when no water surface contains the
/// avatar's column - the same fall-through used when the player walks
/// outside every pond's footprint.
pub fn humanoid_water_state(
    was_swimming: bool,
    chassis_y: f32,
    chassis_xz: Vec2,
    height: f32,
    water_surfaces: &WaterSurfaces,
) -> WaterState {
    water_state(
        was_swimming,
        chassis_y,
        chassis_xz,
        WaterColumn::upright(height),
        water_surfaces,
    )
}

/// Classify the avatar's relationship to the water column at its XZ
/// position, given whether it was swimming a moment ago, along `column`: its
/// feet `column.drop` under `chassis_y`. The classifier samples
/// [`WaterSurfaces::surface_at`] at the avatar's feet to locate the
/// containing surface - a pool whose bottom is over the feet is no water to
/// them (#1949) - then compares the submerged share of the column's height
/// against `SWIM_FROM` (to start swimming) or `SWIM_UNTIL` (to stop) - for a bird,
/// how deep its feet are against how deep they hang as it floats
/// ([`WaterColumn::floating`]).
pub fn water_state(
    was_swimming: bool,
    chassis_y: f32,
    chassis_xz: Vec2,
    column: WaterColumn,
    water_surfaces: &WaterSurfaces,
) -> WaterState {
    let feet_y = chassis_y - column.drop;
    let feet = Vec3::new(chassis_xz.x, feet_y, chassis_xz.y);
    let Some((_, surface_y)) = water_surfaces.surface_at(feet) else {
        return WaterState::Dry;
    };
    // Whoever swims goes up and down with the waves. Whoever stands is wet by
    // the still water: a wave under the floor of a boat, or over the edge of a
    // jetty, would have them wade and not wade by turns (#2161).
    let still_y = water_surfaces
        .still_at(feet)
        .map_or(surface_y, |(_, level)| level);
    if feet_y >= if was_swimming { surface_y } else { still_y } {
        return WaterState::Dry;
    }
    let submerged = surface_y - feet_y;
    let swims =
        submerged >= column.swims_from() || (was_swimming && submerged > column.swims_until());
    if swims {
        WaterState::Swimming {
            depth: surface_y - chassis_y,
        }
    } else {
        WaterState::Wading {
            depth: submerged.max(still_y - feet_y),
        }
    }
}

/// The radius of the sphere [`feet_on_the_ground`] casts (m): about a ray's
/// reach, without a ray's blind spot.
const FEET_PROBE_RADIUS: f32 = 0.05;

/// Whether a body `total_height` tall, centred at `chassis_pos`, has ground
/// under its feet to jump off: something within 5 cm below them, straight
/// down from its middle.
///
/// A short sphere cast, not a ray (#1544). parry tests a ray that runs
/// straight down against the one heightfield cell its point falls in, with a
/// strict triangle test, so a ray exactly on a cell's edge can miss the
/// ground - and the terrain's grid lines fall on odd whole metres: on the
/// shipped map, a player standing still exactly on one could not jump. A
/// cast tests every cell it touches.
pub(super) fn feet_on_the_ground(
    spatial_query: &SpatialQuery,
    chassis_pos: Vec3,
    total_height: f32,
    filter: &SpatialQueryFilter,
) -> bool {
    let origin = chassis_pos + Vec3::Y * 0.05;
    let reach = total_height * 0.5 + 0.1;
    // Swept from its middle, the sphere starts clear of the ground; what it
    // starts inside - a wall the body leans on - is not what is under it.
    let config = ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(reach - FEET_PROBE_RADIUS)
    };
    spatial_query
        .cast_shape(
            &Collider::sphere(FEET_PROBE_RADIUS),
            origin,
            Quat::IDENTITY,
            Dir3::NEG_Y,
            &config,
            filter,
        )
        .is_some()
}

/// Publish the local humanoid's water classification for the UI (#1241
/// f160).
///
/// Deliberately its own ungated `Update` system rather than a write inside
/// [`apply_humanoid_walk`]: the drive systems stand down whenever an egui
/// text field has focus (#821), so a banner fed from there would blink out
/// the moment the swimmer clicked into chat - and "the mode indicator
/// disappears while you type" is a worse lie than no indicator.
///
/// Guarded (#879): the resource is written only when the classification
/// actually changes, so an every-frame system does not mark it changed
/// forever.
/// The local humanoid chassis, as one param so the publisher stays under
/// clippy's argument budget.
pub(super) type LocalHumanoid<'w, 's> =
    Query<'w, 's, (Entity, &'static GlobalTransform), (With<LocalPlayer>, With<HumanoidPreset>)>;

/// What lies straight over the camera, as the physics has it (#1949): read
/// by [`publish_movement_facts`] for [`camera_submerged`].
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct SolidOverhead<'w, 's> {
    /// `None` in an app with no physics, where nothing is solid.
    spatial: Option<SpatialQuery<'w, 's>>,
    /// The gateway veils and portal volumes a body walks through: no roof.
    sensors: Query<'w, 's, Entity, With<Sensor>>,
    /// The local player's chassis, whatever preset it runs.
    local: Query<'w, 's, Entity, With<LocalPlayer>>,
    /// Whose body each collider is part of: the local player's own are no
    /// roof either.
    colliders: Query<'w, 's, &'static ColliderOf>,
}

impl SolidOverhead<'_, '_> {
    /// Whether something solid lies straight over `eye` below height
    /// `level`: one ray up through the physics, past the local player's own
    /// colliders and the sensors - the filter the game's ground rays use
    /// ([`super::ground_ray_filter`]).
    fn between(&self, eye: Vec3, level: f32) -> bool {
        let Some(spatial) = self.spatial.as_ref() else {
            return false;
        };
        let reach = level - eye.y;
        if reach.is_nan() || reach <= 0.0 {
            return false;
        }
        let filter = SpatialQueryFilter::default()
            .with_excluded_entities(self.local.iter().chain(self.sensors.iter()));
        spatial
            .cast_ray_predicate(eye, Dir3::Y, reach, true, &filter, &|entity| {
                self.colliders
                    .get(entity)
                    .map_or(true, |of| !self.local.contains(of.body))
            })
            .is_some()
    }
}

/// Whether a camera with its eye at `eye` is under water (#1241 f160): in
/// the plane [`WaterSurfaces::surface_at`] finds there, under its surface.
/// For a plane with a depth - water inside a built piece - only where
/// nothing solid lies between the eye and the surface straight over it
/// (`solid_between(eye, level)`, #1949): an eye in the storey under a
/// raised pool, within the pool's depth, has the slab and the pool's floor
/// over it, and sees a dry room. The sea and the lakes, with no depth, ask
/// nothing more.
fn camera_submerged(
    eye: Vec3,
    water: &WaterSurfaces,
    solid_between: impl Fn(Vec3, f32) -> bool,
) -> bool {
    water.surface_at(eye).is_some_and(|(plane, level)| {
        eye.y < level && (water.planes[plane].depth.is_none() || !solid_between(eye, level))
    })
}

pub(super) fn publish_movement_facts(
    live: Option<Res<LiveAvatarRecord>>,
    water_surfaces: Res<WaterSurfaces>,
    query: LocalHumanoid,
    bodies: Query<(&ChildOf, &bevy_symbios_avatar::AvatarBody), With<super::rigged::RiggedRoot>>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    overhead: SolidOverhead,
    mut published: ResMut<crate::player::LocalMovement>,
) {
    let mut facts = crate::player::LocalMovement::default();
    // The camera's own submersion, not the avatar's (#1241 f160): a
    // third-person orbit camera dips under the surface by itself, and the
    // water plane is back-face culled, so from below there is nothing at
    // all to see.
    if let Ok(cam) = camera.single() {
        facts.camera_submerged =
            camera_submerged(cam.translation(), &water_surfaces, |eye, level| {
                overhead.between(eye, level)
            });
    }
    if let (Some(live), Ok((entity, global_tf))) = (live.as_deref(), query.single())
        && let LocomotionConfig::Humanoid(p) = &live.0.locomotion
    {
        let pos = global_tf.translation();
        let body = bodies
            .iter()
            .find(|(child_of, _)| child_of.parent() == entity)
            .map(|(_, body)| &body.avatar.rig);
        // Its own memory, the state it published last (#1324): swimming has
        // two thresholds, and this system runs while the controller stands
        // down for a focused text field, so it cannot borrow the
        // controller's. Same inputs, same rule, so the two agree.
        let column = WaterColumn::of(p).floating(body);
        facts.water = water_state(
            matches!(published.water, WaterState::Swimming { .. }),
            pos.y,
            Vec2::new(pos.x, pos.z),
            column,
            &water_surfaces,
        );
        // Where the flight lets it off the water as off the ground.
        facts.takes_off = column.floats.is_some()
            && body.is_some_and(|rig| rig.flier().is_some())
            && matches!(facts.water, WaterState::Swimming { depth }
                if column.dived(depth + column.drop) == 0.0);
        // The same derivation `apply_humanoid_walk` uses for the unshifted
        // walk, off the same rig - read here so the locomotion editor and
        // the walk cannot disagree about what "walk" means (#1241 f168).
        facts.derived_walk = body.map(derived_walk_speed);
    }
    // A non-humanoid body is not in the water and has no derived walk: a
    // vehicle preset has its own buoyancy and its own keys.
    if *published != facts {
        *published = facts;
    }
}

/// How fast the ends of a long body may sweep round while it turns (m/s,
/// #1802): a beast lying along its capsule turns no faster than this at its
/// nose and its tail. About a dog's own spin on the spot - half a turn in a
/// third of a second - and a horse's in a little under a second, where the
/// person's turn rate unbounded would swing a horse's 2.3 m capsule round at
/// 40 m/s at its ends.
pub const LONG_BODY_END_SPEED: f32 = 4.0;

/// How fast those ends may speed up (m/s², #1802): from standing to
/// [`LONG_BODY_END_SPEED`] in an eighth of a second. The reason it is not
/// instant is a wall: the solver stops a turn against one by taking the
/// body's angular velocity away, and a turn asked at full speed again each
/// step drove the end back into it, 23 to 31 mm deep on the default dog,
/// cat and horse. Asked to speed up from what the solver left it, the turn
/// presses an end into a wall at half a metre a second at most.
pub const LONG_BODY_END_ACCEL: f32 = 32.0;

/// What the physics last turned a lying body by (#1802), rad/s about Y: its
/// angular velocity as avian's step left it - stopped against a wall, or
/// carried on by a contact - before `end_lying_turns` took it away. What
/// its next turn speeds up from (`lying_turn`). Required by
/// [`super::HumanoidPreset`], as the water memory is.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct LyingTurn(pub f32);

/// The angular velocity that turns a lying body toward `facing` this step
/// (#1802): the person's own turn - `turn_rate` of the way there a second,
/// the share [`apply_humanoid_walk`]'s slerp turns a person by - held to
/// [`LONG_BODY_END_SPEED`] at ends `reach` metres from its middle, and
/// speeding up from `spun`, what the physics last turned it by, no faster
/// than [`LONG_BODY_END_ACCEL`]; slowing down at once. Nothing at all with no
/// facing to turn to, so a beast standing still is not spun by what it
/// touches.
///
/// **By the physics, not by a written facing.** A person's capsule is round
/// about Y, so a facing written to its transform turns nothing the solver
/// can see; a beast's lies along it, and written round its ends would be
/// put into whatever stands beside it, to be shoved out again. Turned by
/// its angular velocity, a wall stops the turn.
pub(crate) fn lying_turn(
    rotation: Quat,
    facing: Option<Vec3>,
    turn_rate: f32,
    (reach, spun): (f32, f32),
    dt: f32,
) -> Vec3 {
    let Some(facing) = facing else {
        return Vec3::ZERO;
    };
    let yaw = |forward: Vec3| (-forward.x).atan2(-forward.z);
    let off = yaw(facing) - yaw(rotation * Vec3::NEG_Z);
    let off = (off + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    let share = (turn_rate * dt).clamp(0.0, 1.0);
    let reach = reach.max(0.05);
    let wanted =
        (off * share / dt).clamp(-LONG_BODY_END_SPEED / reach, LONG_BODY_END_SPEED / reach);
    // As fast as it already turned that way, and a step's speeding up more.
    let already = (spun * wanted.signum()).max(0.0);
    let most = already + LONG_BODY_END_ACCEL / reach * dt;
    Vec3::Y * wanted.signum() * wanted.abs().min(most)
}

/// The local chassis' turn, what the physics left of the last one, its
/// rotation, and whether it is on foot yet - [`end_lying_turns`]' one
/// query. Every body that has ever been on foot carries a [`LyingTurn`]: a
/// swap to another preset leaves it on the chassis.
pub(super) type LyingTurns<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut AngularVelocity,
        &'static mut LyingTurn,
        &'static mut Rotation,
        Has<HumanoidPreset>,
    ),
    With<LocalPlayer>,
>;

/// End a lying body's turn with every fixed step (#1802): the walk sets the
/// angular velocity that turns it again each step it runs, and a step it is
/// stood down for - a text field focused, an editor holding the body - must
/// not carry the last one on and spin the beast round. What the physics left
/// it turning at is kept in its [`LyingTurn`], which the next turn speeds up
/// from. Ungated, and chained before the walk, as [`clear_jump_queue`] is
/// after it.
///
/// **And keeps it level.** The physics holds a lying body's pitch and roll
/// and turns it about Y alone, so a tilt it was given - set down on a slope,
/// or swapped in from a car leaning on one - is a tilt nothing would ever
/// take away: it is taken away here, the way it faces kept
/// ([`super::preset::level`]); the spawn and the recoveries set a beast
/// down level besides.
///
/// **And stops it the step it stops lying.** A beast become a person in
/// place, or swapped to a vehicle, keeps the angular velocity the solver
/// left it - and avian turns a body by its angular velocity whatever its
/// locks, which only take the solver's say in it away: a person swapped in
/// from a dog turning at full speed turned 93 degrees standing still. The
/// first step that is not lying takes it away once, `was_lying` remembering
/// the step before; a body that never lay is never touched.
pub(super) fn end_lying_turns(
    live: Option<Res<LiveAvatarRecord>>,
    mut bodies: LyingTurns,
    mut was_lying: Local<bool>,
) {
    let lying = live.is_some_and(|live| super::preset::lies_level(&live.0.locomotion));
    let ended = std::mem::replace(&mut *was_lying, lying) && !lying;
    for (mut spin, mut spun, mut rotation, on_foot) in &mut bodies {
        if ended {
            if spin.0 != Vec3::ZERO {
                spin.0 = Vec3::ZERO;
            }
            if spun.0 != 0.0 {
                spun.0 = 0.0;
            }
            continue;
        }
        if !lying || !on_foot {
            continue;
        }
        if spun.0 != spin.0.y {
            spun.0 = spin.0.y;
        }
        if spin.0 != Vec3::ZERO {
            spin.0 = Vec3::ZERO;
        }
        let level = super::preset::level(rotation.0);
        if level != rotation.0 {
            rotation.0 = level;
        }
    }
}

/// The unshifted walk this rig walks at (m/s) - the engine's own
/// calibration point, [`WALK_FROUDE`], read back through the speed axis so
/// a child walks slower and a giant faster on the same dimensionless
/// number.
pub fn derived_walk_speed(rig: &symbios_avatar::Rig) -> f32 {
    symbios_avatar::Speed::from_froude(WALK_FROUDE).metres_per_second(rig)
}

/// True when the record's `walk_speed` - which IS the run since #1193 -
/// has been tuned at or below the body's derived walk, so Shift does
/// nothing at all (#1241 f168).
///
/// `apply_humanoid_walk` takes `walking.min(travel)`, so below the derived
/// walk both branches collapse to the same number rather than inverting
/// the key. The code comment there acknowledged it; nothing surfaced it,
/// and the slider's range starts at 1.0 m/s against a default body that
/// walks at ~1.85, so the bottom of its travel silently disables a key.
pub fn run_key_is_dead(record_walk_speed: f32, derived_walk: f32) -> bool {
    record_walk_speed <= derived_walk
}

/// Locomotion controller. Three modes selected by [`humanoid_water_state`]:
///
/// * **Dry** - original land-walking behavior: WASD on the camera-flat
///   horizontal plane, snappy friction on release, Space jumps when a
///   downward raycast hits ground. **Shift runs** (#1193): unshifted
///   movement is a true walk derived from the body itself, and holding
///   either Shift travels at the record's `walk_speed` - see
///   [`WALK_FROUDE`] for why the record's field is the run.
/// * **Wading** - same as Dry but the chosen speed is multiplied by
///   `wading_speed_factor`. Jump still works while grounded so the avatar
///   can clamber out of the shallows.
/// * **Swimming** - gravity is overridden by lerping the full 3D linear
///   velocity toward `cam_forward * swim_speed`. Forward direction uses
///   the camera's full 3D look vector so swimming forward while pitched
///   downward dives. Right strafe is projected onto the horizontal plane
///   so strafing while looking up doesn't hop you up-and-sideways.
///   Space ascends, Shift / Ctrl descend, both add `swim_vertical_speed`
///   to the desired Y. The terrain-raycast jump is bypassed - Space is
///   already swim-ascend.
///
/// The chassis turns toward its travel - except on land and wading in first
/// person (#1746), where it faces where the eyes look, moving or not, and A,
/// D and S step it sideways and back instead of turning it round. A person
/// is turned by its facing written; a beast lying along its capsule by its
/// angular velocity ([`lying_turn`], #1802).
///
/// On land and wading, a slope up to about 40 degrees is walked and a step up
/// to 0.4 m is stepped over (#2036, [`super::footing`]). Level ground with
/// nothing in the way is walked exactly as it was before that.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn apply_humanoid_walk(
    live: Res<LiveAvatarRecord>,
    water_surfaces: Res<WaterSurfaces>,
    time: Res<Time<Fixed>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    camera: Query<&GlobalTransform, crate::camera::IsWorldCamera>,
    mut query: Query<
        (
            Entity,
            &mut LinearVelocity,
            &mut Transform,
            &Position,
            &mut HumanoidWater,
            // A lying body's turn (#1802): what the physics turns it by, and
            // the rotation it has. Optional, so a harness that builds a
            // person without them still walks it.
            Option<(&Rotation, &mut AngularVelocity, &LyingTurn)>,
            // A winged body's flight (#1861): off its feet, the flight moves
            // it, and on them Space is its take-off rather than a jump.
            Option<&super::flight::Flight>,
            // What it remembers of the ground (#2036). Without it a body is
            // walked level into whatever stands there.
            Option<&mut Footing>,
        ),
        (With<LocalPlayer>, With<HumanoidPreset>),
    >,
    ground: Ground,
    traveling: Option<Res<TravelingTo>>,
    jump_queued: Res<JumpQueued>,
    hold: Res<super::RigHold>,
    bodies: Query<
        (
            &ChildOf,
            &bevy_symbios_avatar::AvatarBody,
            Has<crate::life::seats::Seated>,
        ),
        With<super::rigged::RiggedRoot>,
    >,
    first_person: Option<Res<crate::camera::FirstPerson>>,
    toward: Option<Res<super::WalksToward>>,
    to_seat: Option<Res<super::sitting::SitDown>>,
) {
    if traveling.is_some() {
        return;
    }
    let LocomotionConfig::Humanoid(p) = &live.0.locomotion else {
        return;
    };
    let Ok((entity, mut lin_vel, mut chassis_tf, position, mut water, spin, flight, mut footing)) =
        query.single_mut()
    else {
        return;
    };
    if let Some(footing) = footing.as_deref_mut() {
        footing.walked();
    }
    if flight.is_some_and(|flight| flight.mode().airborne()) {
        return;
    }

    // The physics' own position, not the pose the last frame left (#1548,
    // see `super::physics_pose`).
    let chassis_pos = position.0;
    let total_height = p.total_height();
    // A person's capsule, or a beast's back over its lying one (#1802).
    // A bird floats at its own line (engine #587).
    let own = bodies
        .iter()
        .find(|(child_of, ..)| child_of.parent() == entity);
    let rig = own.map(|(_, body, _)| &body.avatar.rig);
    // On a seat or on the way to one (#2160) it keeps its back to it, and the eyes look
    // round by themselves.
    let sits = own.is_some_and(|(.., seated)| seated) || to_seat.is_some_and(|to| to.is_going());
    let column = WaterColumn::of(p).floating(rig);
    let state = water_state(
        matches!(water.0, WaterState::Swimming { .. }),
        chassis_pos.y,
        Vec2::new(chassis_pos.x, chassis_pos.z),
        column,
        &water_surfaces,
    );
    if water.0 != state {
        water.0 = state;
    }

    let cam_tf = toward
        .map(|toward| GlobalTransform::from_rotation(toward.0))
        .or_else(|| camera.single().ok().copied());
    let cam_forward = cam_tf.map(|t| t.forward().as_vec3()).unwrap_or(Vec3::NEG_Z);
    let cam_right_world = cam_tf.map(|t| t.right().as_vec3()).unwrap_or(Vec3::X);
    // Horizontal-plane derivatives for land/wade mode.
    let h_forward = Vec3::new(cam_forward.x, 0.0, cam_forward.z).normalize_or_zero();
    let h_right = Vec3::new(-h_forward.z, 0.0, h_forward.x);
    // Looking out of the body's own eyes (#1746).
    let looking = first_person
        .as_deref()
        .is_some_and(|fp| fp.looks_out_on_foot());

    let dt = time.delta_secs().max(1e-4);
    let pressed_w = keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp);
    let pressed_s = keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown);
    let pressed_d = keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight);
    let pressed_a = keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft);

    // Visuals-root facing target: tracked across modes so the avatar
    // turns toward its movement direction (or for swimming, toward the
    // horizontal projection of its swim direction so the model still
    // faces forward even during a vertical-only ascent) - on land in
    // first person, toward where the eyes look (#1746).
    let mut facing_target: Option<Vec3> = None;

    match state {
        WaterState::Dry | WaterState::Wading { .. } => {
            let speed_scale = if matches!(state, WaterState::Wading { .. }) {
                p.wading_speed_factor.0
            } else {
                1.0
            };
            // **Shift runs** (#1193). The record's `walk_speed` is the travel
            // speed - a run on the speed axis - and unshifted movement walks
            // at the body's own natural pace, never faster than the travel
            // (`min`, so a record tuned slower than its body's walk collapses
            // to one speed instead of inverting the key). Land only: while
            // swimming, Shift keeps meaning descend. The visible gait follows
            // for free - the rigged driver reads the chassis' actual speed
            // through the speed axis, and the walk↔run posture change rides
            // the eased pace (#1192) rather than the key edge.
            let running =
                keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
            let travel = p.walk_speed.0;
            let walking = rig
                .map_or(travel * WALK_OF_TRAVEL_FALLBACK, derived_walk_speed)
                .min(travel);
            let walk_speed = if running { travel } else { walking } * speed_scale;

            let mut desired = Vec3::ZERO;
            let mut any_input = false;
            if pressed_w {
                desired += h_forward;
                any_input = true;
            }
            if pressed_s {
                desired -= h_forward;
                any_input = true;
            }
            if pressed_d {
                desired += h_right;
                any_input = true;
            }
            if pressed_a {
                desired -= h_right;
                any_input = true;
            }
            let mut desired = desired.normalize_or_zero() * walk_speed;
            if let Some(footing) = footing.as_deref_mut() {
                footing.asked(desired, lin_vel.0, dt);
            }

            // Exclude self + every sensor so a gateway veil / portal never
            // counts as ground, for the walk or for the jump check (#813) -
            // see [`super::ground_ray_filter`].
            let filter = super::ground_ray_filter(entity, ground.sensors.iter());
            // What it stands on (#2036), and its pace there: exactly the
            // flat's on level ground.
            let walker = Walker {
                entity,
                params: p,
                at: chassis_pos,
                rotation: spin
                    .as_ref()
                    .map_or(chassis_tf.rotation, |(rotation, ..)| rotation.0),
            };
            let under = footing.as_deref_mut().map(|footing| {
                let under = Under::read(&ground, &walker, &filter, footing, lin_vel.0);
                let share = under.pace(&ground, &walker, &filter, footing, desired);
                if share != 1.0 {
                    desired *= share;
                }
                under
            });

            // A gateway's window is open (#2074): up to its pane and no
            // further, and any other way as ever.
            if let Some(held) = ground.gateway.as_deref().and_then(|held| held.0) {
                desired = held.hold(chassis_pos, p.capsule_radius.0, desired);
            }

            let current_h = Vec3::new(lin_vel.0.x, 0.0, lin_vel.0.z);
            // The record's approach held to the ramp (#1323). Land and
            // wading only - swimming keeps its unramped lerp.
            let new_h = land_velocity_step(
                current_h,
                desired,
                any_input,
                (p.acceleration.0, p.stop_damping.0),
                dt,
            );
            lin_vel.0.x = new_h.x;
            lin_vel.0.z = new_h.z;

            // Up the slope or over the step it is at (#2036); on level ground
            // the velocity stays the walk's own to the bit.
            let mut graded = false;
            if let (Some(footing), Some(under)) = (footing.as_deref_mut(), under.as_ref()) {
                let asked = Asked {
                    velocity: lin_vel.0,
                    desired,
                    current: current_h,
                    rates: (p.acceleration.0, p.stop_damping.0),
                    dt,
                };
                if let Some(over) =
                    over_the_ground(&ground, &walker, &filter, footing, under, asked)
                {
                    lin_vel.0 = over;
                    graded = true;
                }
            }

            // In first person the body faces where the eyes look, moving or
            // not (#1746): A, D and S step it sideways and back - the rig
            // reads its travel against its facing
            // (`rigged::motion::heading_of`) - instead of turning it round.
            //
            // A beast lying along its capsule turns toward its travel only
            // while it is walked (#1820). Spun on the ground, a lying
            // capsule creeps from its own spin, 50-70 degrees ahead of its
            // nose; turned toward that creep after its keys were let go, a
            // beast spun on by itself at its full rate until the creep fell
            // under 0.1 m/s - the dog round by 128 degrees past where it was
            // walked. Let go, it stops turning where it faces, as it stops
            // walking. A person's turn is a facing written to its transform,
            // which moves nothing the physics sees, so it turns on toward its
            // travel as it slows, as it always has.
            if sits && !any_input {
                facing_target = None;
            } else if looking && h_forward != Vec3::ZERO {
                facing_target = Some(h_forward);
            } else {
                // The way it goes, which beside a wall is along it (#2098). A
                // beast that lies along its way holds its nose there.
                let goes = lin_vel.0.with_y(0.0);
                let along = footing
                    .as_deref()
                    .filter(|_| p.is_lying())
                    .and_then(|footing| footing.nose_along(desired));
                if along.is_some() {
                    facing_target = along;
                } else if goes.length_squared() > 0.01 && (any_input || !p.is_lying()) {
                    facing_target = Some(goes.normalize());
                }
            }

            // The Update-side latch, not `just_pressed` (#852): the edge
            // only lives one render frame, which frequently contains zero
            // fixed steps on >64 Hz displays. `clear_jump_queue` (chained
            // after this system) wipes the flag each step, so a tap fires
            // at most once and a mid-air tap can't fire on a later landing.
            // A body that flies takes off on Space instead (#1861):
            // `flight::fly_on_foot`, earlier in the step.
            if jump_queued.0 && !p.flies() {
                let on_its_feet = footing.as_deref().is_some_and(Footing::on_its_feet);
                if on_its_feet
                    || feet_on_the_ground(&ground.spatial, chassis_pos, total_height, &filter)
                {
                    let delta_v = p.jump_impulse.0 / p.mass.0.max(1.0);
                    // As high from a slope or a step as from the flat: the
                    // rise of the walk is not added to the jump's.
                    if graded {
                        lin_vel.0.y = delta_v;
                    } else {
                        lin_vel.0.y += delta_v;
                    }
                    if let Some(footing) = footing.as_deref_mut() {
                        footing.jump();
                    }
                }
            }
        }
        WaterState::Swimming { depth } => {
            // Afloat: the capsule's top is out of the water (#1324) - a
            // beast's back (#1802).
            let submerged = depth + column.drop;
            let afloat = submerged <= column.height;
            // 3D forward = full camera direction, so swimming forward while
            // pitched down dives. Right is the camera's right vector with
            // its Y component flattened so strafing stays in a horizontal
            // band relative to the body, not the head's tilt.
            //
            // **Except afloat** (#1324): at the surface W swims level unless
            // the camera looks down past [`DIVE_PITCH`]. The orbit camera
            // rests 23° below the horizon, so camera-forward dived every
            // swimmer who pressed W at the surface - swimming along it took
            // looking up. Shift/C still dive from anywhere.
            let mut forward = cam_forward.normalize_or_zero();
            if afloat && forward.y > -DIVE_PITCH.sin() {
                forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
            }
            let right = Vec3::new(cam_right_world.x, 0.0, cam_right_world.z).normalize_or_zero();
            let mut desired = Vec3::ZERO;
            if pressed_w {
                desired += forward;
            }
            if pressed_s {
                desired -= forward;
            }
            if pressed_d {
                desired += right;
            }
            if pressed_a {
                desired -= right;
            }
            let mut desired = desired.normalize_or_zero() * p.swim_speed.0;
            // Vertical control on top of the planar swim direction so a
            // diagonal "WSpace" surfaces while still moving forward.
            if keyboard.pressed(KeyCode::Space) {
                desired.y += p.swim_vertical_speed.0;
            }
            // Ctrl is deliberately NOT a swim-down key on wasm (#839):
            // W+Ctrl while swimming is the browser's close-tab chord,
            // preventDefault cannot intercept it, and the session (plus
            // any unsaved edits) died with the tab. Shift and C cover
            // swim-down everywhere; native keeps Ctrl for muscle memory.
            // The Controls sheet rows in `ui::toolbar` mirror this -
            // change both together (#803).
            #[allow(unused_mut)]
            let mut swim_down = keyboard.pressed(KeyCode::ShiftLeft)
                || keyboard.pressed(KeyCode::ShiftRight)
                || keyboard.pressed(KeyCode::KeyC);
            #[cfg(not(target_arch = "wasm32"))]
            {
                swim_down = swim_down
                    || keyboard.pressed(KeyCode::ControlLeft)
                    || keyboard.pressed(KeyCode::ControlRight);
            }
            if swim_down {
                desired.y -= p.swim_vertical_speed.0;
            }

            // **Afloat at the surface (#1324)**: while the capsule's top is
            // out of the water, the body never rises past its float line
            // ([`SWIM_FLOAT`]) and is drawn back onto it from above, and the
            // water holds it up - the step's gravity is cancelled - so a
            // swimmer who surfaces stays there, idle or swimming, until it
            // swims down. Fully under water nothing changes: the swim keeps
            // its own feel, including a slow sink with no keys held.
            let to_the_line = (submerged - column.rides()) * FLOAT_SETTLE;
            if afloat {
                desired.y = desired.y.min(to_the_line);
            }
            // **A bird is a cork** (engine #587): whatever does not hold it down
            // lets it up again, from however deep, as fast as it swims up. Shift
            // and C hold it down, and under water so does the way it swims.
            let buoyant = column.floats.is_some() && !swim_down;
            if buoyant && (desired == Vec3::ZERO || (afloat && desired.y >= 0.0)) {
                desired.y = to_the_line.min(p.swim_vertical_speed.0);
            }

            let alpha = (p.acceleration.0 * dt).clamp(0.0, 1.0);
            if column.floats.is_some() && (afloat || buoyant) {
                // **Held up half before the step's gravity and half after it**:
                // all of it before, the body rises on it through the step's
                // substeps and rides 24 mm over its line, which is a seventh of
                // how deep a duck lies and had it standing and floating by turns.
                let half = ground.pull() * (dt * 0.5);
                lin_vel.0 = (lin_vel.0 - half).lerp(desired, alpha) - half;
            } else {
                lin_vel.0 = lin_vel.0.lerp(desired, alpha);
                if afloat {
                    lin_vel.0 -= ground.pull() * dt;
                }
            }

            // Face the horizontal projection of swim direction so the
            // avatar's mesh keeps a sensible orientation even on vertical
            // input. Skip when swim direction is purely vertical (looking
            // straight up / down with no WASD).
            let h = Vec3::new(desired.x, 0.0, desired.z);
            if h.length_squared() > 0.01 {
                facing_target = Some(h.normalize());
            }
        }
    }

    // Tangent flow current. While wading or swimming, a non-zero
    // `flow_strength` on the surface pushes the avatar along its
    // steepest-descent direction, scaled by submerged depth so a
    // shin-deep wader feels less push than a fully-immersed swimmer.
    // Query at feet position so wading avatars (chassis above the
    // waterline) still see the surface they're standing in.
    if matches!(
        state,
        WaterState::Wading { .. } | WaterState::Swimming { .. }
    ) {
        let feet_pos = Vec3::new(chassis_pos.x, chassis_pos.y - column.drop, chassis_pos.z);
        if let Some(q) = water_surfaces.query(feet_pos)
            && q.flow_strength > 0.0
            && q.flow_dir != Vec3::ZERO
        {
            // Cap the contributing depth at the avatar's height so an
            // arbitrarily deep pond doesn't accelerate the swimmer past
            // any sane velocity.
            let depth = q.depth.min(column.height);
            lin_vel.0 += q.flow_dir * q.flow_strength * depth * dt;
        }
    }

    // Rotate the chassis transform to face the movement direction. The
    // physics body has all three rotation axes locked, so writing the
    // rotation here only steers the visual; Avian's solver keeps the
    // capsule axis-aligned regardless. Apply the slerp to the chassis
    // transform itself so the entire avatar visuals tree (a child of
    // chassis) follows.
    //
    // Skipped while the avatar-edit freeze holds the chassis (#852):
    // this is a raw `Transform` write, which a frozen (disabled) body
    // still takes - with the Avatar window open and no row
    // selected the drive gates (deliberately selection-scoped, see
    // `super::avatar_visuals_row_selected`) let this system run, and
    // WASD slewed the "frozen" avatar's facing mid-edit.
    let frozen = hold.still;
    if p.is_lying() {
        if let Some((rotation, mut spin, spun)) = spin {
            let turn = lying_turn(
                rotation.0,
                facing_target.filter(|_| !frozen),
                p.turn_rate.0,
                (p.capsule_length.0 * 0.5 + p.capsule_radius.0, spun.0),
                dt,
            );
            if spin.0 != turn {
                spin.0 = turn;
            }
        }
    } else if let Some(facing) = facing_target
        && !frozen
    {
        let target = Transform::IDENTITY.looking_to(facing, Vec3::Y).rotation;
        let turn_alpha = (p.turn_rate.0 * dt).clamp(0.0, 1.0);
        let turned = chassis_tf.rotation.slerp(target, turn_alpha);
        // Written only when it turns the body: in first person the target is
        // set every step, standing or not (#1746), and a write marks the whole
        // body changed whether it moved it or not.
        if !turned.abs_diff_eq(chassis_tf.rotation, 1e-6) {
            chassis_tf.rotation = turned;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water::{WaterPlane, WaterSurfaces};

    fn pond(y: f32, half: f32) -> WaterSurfaces {
        WaterSurfaces {
            planes: vec![WaterPlane {
                world_from_local: Transform::from_xyz(0.0, y, 0.0),
                local_half_extents: Vec2::splat(half),
                flow_strength: 0.0,
                owner: WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn dry_when_outside_every_pond() {
        let surfaces = pond(0.0, 5.0);
        // Avatar at (100, 0) is outside the pond's XZ rectangle.
        let s = humanoid_water_state(false, 0.0, Vec2::new(100.0, 0.0), 1.8, &surfaces);
        assert_eq!(s, WaterState::Dry);
    }

    #[test]
    fn dry_when_feet_above_surface() {
        let surfaces = pond(0.0, 50.0);
        // Chassis at y = 5, height 1.8 → feet at 4.1, head at 5.9 → both above.
        let s = humanoid_water_state(false, 5.0, Vec2::ZERO, 1.8, &surfaces);
        assert_eq!(s, WaterState::Dry);
    }

    #[test]
    fn wading_when_feet_submerged_head_above() {
        let surfaces = pond(0.0, 50.0);
        // Chassis at y = 0.5, height 1.8 → feet at -0.4 (under), head at 1.4 (above).
        let s = humanoid_water_state(false, 0.5, Vec2::ZERO, 1.8, &surfaces);
        assert!(matches!(s, WaterState::Wading { depth } if (depth - 0.4).abs() < 1e-5));
    }

    #[test]
    fn swimming_when_head_submerged() {
        let surfaces = pond(0.0, 50.0);
        // Chassis at y = -2, height 1.8 → feet at -2.9, head at -1.1 → both below.
        let s = humanoid_water_state(false, -2.0, Vec2::ZERO, 1.8, &surfaces);
        assert!(matches!(s, WaterState::Swimming { depth } if (depth - 2.0).abs() < 1e-5));
    }

    /// Where the chassis of a 1.8 m body stands with `share` of its height
    /// under a surface at `y = 0`.
    fn submerged(share: f32) -> f32 {
        0.9 - share * 1.8
    }

    /// A body not yet swimming starts to at [`SWIM_FROM`] of its height under
    /// water (#1324) - the chin, where it used to wait for the whole head.
    #[test]
    fn swimming_starts_with_the_water_at_the_chin() {
        let surfaces = pond(0.0, 50.0);
        let state =
            |share| humanoid_water_state(false, submerged(share), Vec2::ZERO, 1.8, &surfaces);
        assert!(matches!(state(SWIM_FROM - 0.01), WaterState::Wading { .. }));
        assert!(matches!(
            state(SWIM_FROM + 0.01),
            WaterState::Swimming { .. }
        ));
        // Above the float line and even with the head fully out, a wader
        // is still a wader: it has not reached swimming depth.
        assert!(matches!(state(SWIM_FLOAT), WaterState::Wading { .. }));
    }

    /// A body already swimming goes on swimming until less than
    /// [`SWIM_UNTIL`] of it is under water (#1324) - so the float line, where
    /// a swimmer at the surface rides, sits inside the swim on both sides.
    /// Without this second threshold a swimmer rising to the surface crossed
    /// the only line there was every time its head came out.
    #[test]
    fn a_swimmer_keeps_swimming_until_it_could_stand() {
        let surfaces = pond(0.0, 50.0);
        let state =
            |was, share| humanoid_water_state(was, submerged(share), Vec2::ZERO, 1.8, &surfaces);
        assert!(matches!(
            state(true, SWIM_FLOAT),
            WaterState::Swimming { .. }
        ));
        assert!(matches!(
            state(true, SWIM_UNTIL + 0.01),
            WaterState::Swimming { .. }
        ));
        assert!(matches!(
            state(true, SWIM_UNTIL - 0.01),
            WaterState::Wading { .. }
        ));
        // The same depth reads by what the body was doing: the band between
        // the two thresholds is the hysteresis.
        assert!(matches!(
            state(false, SWIM_UNTIL + 0.1),
            WaterState::Wading { .. }
        ));
        assert!(matches!(
            state(true, SWIM_UNTIL + 0.1),
            WaterState::Swimming { .. }
        ));
    }

    /// #1949: a raised pool whose depth is left unset and whose holder gives
    /// no floor - the fallback - over a sea far below. A 1.8 m body standing
    /// on the floor of the storey under it, its feet 2.9 m under the pool's
    /// level (a 2.2 m room, its slab and a pool's own depth), is dry; one
    /// wading in the pool wades, and one floating at the surface swims.
    #[test]
    fn under_a_raised_pool_the_storey_is_dry() {
        let mut surfaces = pond(10.0, 50.0);
        surfaces.planes[0].depth = Some(crate::world_builder::compile::water::water_depth(
            10.0, None, None,
        ));
        let at = |feet: f32| 10.0 - feet + 0.9;
        let state = |was, feet| humanoid_water_state(was, at(feet), Vec2::ZERO, 1.8, &surfaces);
        assert_eq!(state(false, 2.9), WaterState::Dry, "the storey's floor");
        assert_eq!(
            state(true, 2.9),
            WaterState::Dry,
            "even swimming a moment ago"
        );
        assert!(matches!(state(false, 1.0), WaterState::Wading { .. }));
        assert!(matches!(
            state(true, SWIM_FLOAT * 1.8),
            WaterState::Swimming { .. }
        ));
    }

    /// #1949: the camera under a pool's surface within its depth is under
    /// water only where nothing solid lies between it and the surface; the
    /// sea's, with no depth, asks nothing of the physics.
    #[test]
    fn a_camera_under_a_raised_pool_sees_a_dry_room() {
        let mut pool = pond(10.0, 50.0);
        pool.planes[0].depth = Some(2.5);
        let eye = Vec3::new(0.0, 8.0, 0.0);
        assert!(!camera_submerged(eye, &pool, |_, _| true), "a slab over it");
        assert!(camera_submerged(eye, &pool, |_, _| false), "in the pool");
        assert!(
            !camera_submerged(Vec3::new(0.0, 7.0, 0.0), &pool, |_, _| false),
            "under its bottom"
        );
        let sea = pond(10.0, 50.0);
        let asked = std::cell::Cell::new(false);
        assert!(camera_submerged(eye, &sea, |_, _| {
            asked.set(true);
            true
        }));
        assert!(!asked.get(), "the sea casts no ray");
    }

    #[test]
    fn picks_highest_stacked_surface() {
        let surfaces = WaterSurfaces {
            planes: vec![
                WaterPlane {
                    world_from_local: Transform::from_xyz(0.0, 0.0, 0.0),
                    local_half_extents: Vec2::splat(100.0),
                    flow_strength: 0.0,
                    owner: WaterPlane::NO_OWNER,
                    cells: None,
                    depth: None,
                    withheld: false,
                },
                WaterPlane {
                    world_from_local: Transform::from_xyz(0.0, 5.0, 0.0),
                    local_half_extents: Vec2::splat(2.0),
                    flow_strength: 0.0,
                    owner: WaterPlane::NO_OWNER,
                    cells: None,
                    depth: None,
                    withheld: false,
                },
            ],
            ..Default::default()
        };
        // Inside both - the elevated pond at y=5 wins. With chassis at y=4.5,
        // height 1.8 → feet 3.6 (below 5), head 5.4 (above 5) → wading the
        // upper pond. If the lower sea were chosen instead, head 5.4 above
        // the sea at y=0 would yield Dry.
        let s = humanoid_water_state(false, 4.5, Vec2::new(1.0, 0.0), 1.8, &surfaces);
        assert!(matches!(s, WaterState::Wading { .. }));
        // Same chassis Y but outside the elevated pond's footprint - the
        // sea (y=0) is the only candidate, and the avatar's feet at 3.6 are
        // far above it, so the result is Dry.
        let s = humanoid_water_state(false, 4.5, Vec2::new(50.0, 0.0), 1.8, &surfaces);
        assert_eq!(s, WaterState::Dry);
    }
}

// ---------------------------------------------------------------------------
// How fast the chassis can actually change speed (engine #277)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod speed_change {
    use super::*;
    use crate::pds::AvatarRecord;
    use crate::water::WaterSurfaces;
    use bevy::ecs::system::RunSystemOnce;
    use symbios_avatar::BodyPlan;

    /// The fixed step the drive systems run at.
    const HZ: f64 = 64.0;

    /// The speed the chassis reaches at each fixed step, in m/s, with `W`
    /// held or released as `held` says and the run key held or not for the
    /// whole trajectory (#1193). No rigged body is spawned here, so the
    /// controller walks on [`WALK_OF_TRAVEL_FALLBACK`] - which is what makes
    /// the two converged speeds exactly predictable.
    fn chassis_speeds_shifted(held: &[bool], shift: bool) -> Vec<f32> {
        let keys: Vec<&[KeyCode]> = held
            .iter()
            .map(|&down| -> &[KeyCode] {
                if down { &[KeyCode::KeyW] } else { &[] }
            })
            .collect();
        chassis_velocities(&keys, shift)
            .into_iter()
            .map(|velocity| Vec3::new(velocity.x, 0.0, velocity.z).length())
            .collect()
    }

    /// The chassis' velocity at each fixed step, with exactly the keys each
    /// step names held, and the run key held throughout or not. The one
    /// harness under every probe and test in this module.
    ///
    /// **Driven by [`apply_humanoid_walk`] itself**, not by a re-derivation
    /// of its arithmetic, which is the whole point of it (engine #277). The
    /// question that issue has to answer is how fast a *player* can change
    /// speed, and a probe that reimplements the controller's exponential in
    /// order to measure the controller's exponential answers nothing - this
    /// crate has caught three such probes measuring their own arithmetic in
    /// a month.
    ///
    /// Nothing here is stubbed but the world: no camera, so the controller
    /// falls back to its own `Vec3::NEG_Z` forward; no water planes, so the
    /// state is `Dry`; no queued jump, so the ground raycast never runs and
    /// `ColliderTrees::default` is enough to satisfy `SpatialQuery`.
    fn chassis_velocities(steps: &[&[KeyCode]], shift: bool) -> Vec<Vec3> {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<avian3d::collider_tree::ColliderTrees>();
        app.init_resource::<JumpQueued>();
        // Nothing held: this harness walks a body, it does not edit one.
        app.init_resource::<crate::player::RigHold>();
        app.insert_resource(WaterSurfaces {
            planes: Vec::new(),
            ..Default::default()
        });
        app.insert_resource(LiveAvatarRecord(AvatarRecord::wearing("3jzfcijpj2z2a")));
        app.insert_resource(Time::<Fixed>::from_hz(HZ));
        let chassis = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::default(),
                // The pose the walk reads (#1548), as avian keeps it.
                Position::default(),
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();

        if shift {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::ShiftLeft);
        }
        let mut velocities = Vec::with_capacity(steps.len());
        for &held in steps {
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                for key in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD] {
                    if held.contains(&key) {
                        keys.press(key);
                    } else {
                        keys.release(key);
                    }
                }
            }
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .advance_by(std::time::Duration::from_secs_f64(1.0 / HZ));
            app.world_mut()
                .run_system_once(apply_humanoid_walk)
                .expect("the walk controller runs");
            velocities.push(
                app.world()
                    .get::<LinearVelocity>(chassis)
                    .expect("the chassis has a velocity")
                    .0,
            );
        }
        velocities
    }

    /// The steepest speed change in a trajectory, in m/s², and the speed it
    /// happened at.
    fn steepest(speeds: &[f32]) -> (f32, f32) {
        speeds
            .windows(2)
            .map(|pair| ((pair[1] - pair[0]).abs() * HZ as f32, pair[0]))
            .fold(
                (0.0, 0.0),
                |worst, now| if now.0 > worst.0 { now } else { worst },
            )
    }

    /// How fast a player can change speed, which is the question engine #277
    /// had to answer before it could be worked or dropped.
    ///
    /// That issue guessed the chassis was physics-driven with damping and so
    /// might never change speed abruptly enough to matter. It is not: the
    /// controller assigns the horizontal velocity itself every fixed step, an
    /// exponential lerp toward `walk_speed` while a key is held and an
    /// exponential decay on release, at `acceleration` and `stop_damping`.
    ///
    /// Measured 2026-08-19 on the default record (walk_speed 4.0,
    /// acceleration 12/s, stop_damping 20/s):
    ///
    /// ```text
    ///   accelerating from rest, m/s   0.750 1.359 1.854 2.257 2.584 2.849 ...
    ///   decelerating on release, m/s  2.926 2.141 1.566 1.146 0.838 0.613 ...
    ///
    ///   accelerate  steepest 39.0 m/s^2 - a 0.7 m/s change takes 0.018 s
    ///   decelerate  steepest 50.3 m/s^2 - a 0.7 m/s change takes 0.014 s
    /// ```
    ///
    /// Against the ramps #277's columns were taken on - 0.25 s over 0.7 m/s is
    /// 2.8 m/s², 0.05 s is 14.0 - the real chassis produces 2.8x to 3.6x the
    /// column filed as ABRUPT. A player crosses the whole walking band in two
    /// frames. So the wontfix that issue offered itself is not available.
    ///
    /// **Under the ramp (#1323)**, walk 1.85 / run 5.0, time to 95% of pace
    /// from rest and to 5% on release, and the steepest rate (m/s²):
    ///
    /// ```text
    ///                     walk start      walk stop       run start       run stop
    ///   no ramp           0.234 s  22.2   0.156 s  31.8   0.234 s  60.0   0.156 s  85.9
    ///   ramp 4 / 6        0.484 s   4.0   0.328 s   6.0   1.203 s   4.0   0.797 s   6.0
    ///   ramp 6 / 9        0.359 s   6.0   0.250 s   9.0   0.812 s   6.0   0.547 s   9.0  (too slow, by eye)
    ///   ramp 9 / 13.5     0.281 s   9.0   0.188 s  13.5   0.562 s   9.0   0.375 s  13.5  (shipped)
    /// ```
    #[test]
    #[ignore = "probe for engine #277 and #1323: how fast can a player change speed"]
    fn probe_how_fast_a_player_can_change_speed() {
        // Held from rest, then released - the two extremes the controller
        // offers, since every other input (strafe, turn, wading) changes the
        // desired velocity by less than the whole of `walk_speed`. At the
        // walk and at the run: two seconds each way, parts-per-million
        // converged before either end.
        let held: Vec<bool> = std::iter::repeat_n(true, 128)
            .chain(std::iter::repeat_n(false, 128))
            .collect();
        let list = |speeds: &[f32]| {
            speeds
                .iter()
                .take(12)
                .map(|speed| format!("{speed:.3}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        for (pace, shift) in [("walk", false), ("run", true)] {
            let speeds = chassis_speeds_shifted(&held, shift);
            let (starting, stopping) = speeds.split_at(128);
            let top = starting[127];
            // The first step from rest counts as a change from zero.
            let from_rest: Vec<f32> = std::iter::once(0.0)
                .chain(starting.iter().copied())
                .collect();
            let after = |speeds: &[f32], done: &dyn Fn(f32) -> bool| {
                speeds
                    .iter()
                    .position(|&speed| done(speed))
                    .map_or(f32::NAN, |step| (step + 1) as f32 / HZ as f32)
            };
            let to_pace = after(starting, &|speed| speed >= 0.95 * top);
            let to_rest = after(stopping, &|speed| speed <= 0.05 * top);
            let (up, up_at) = steepest(&from_rest);
            let (down, down_at) = steepest(&speeds[127..]);
            println!(
                "{pace} {top:.2} m/s: from rest {to_pace:.3} s to 95%, steepest {up:.1} m/s^2 \
                 at {up_at:.2} m/s; stopping {to_rest:.3} s to 5%, steepest {down:.1} m/s^2 at \
                 {down_at:.2} m/s"
            );
            println!("  from rest, m/s: {}", list(starting));
            println!("  on release, m/s: {}", list(stopping));
        }
    }

    /// The ramp, end to end through the controller (#1323): from standing to
    /// the walk and to the run, then released to rest, no step changes speed
    /// faster than its cap - and the cap still lets the body reach its pace,
    /// and stop, inside two seconds.
    ///
    /// Without the ramp the controller's steepest step was 22.2 m/s² from
    /// standing to the walk and 60.0 to the run, 31.8 and 85.9 on release.
    /// Under the owner's 9 / 13.5 m/s² (agreed by eye; 6 / 9 read too slow)
    /// the walk is 95% there in 0.281 s and the run in 0.562 s, and each
    /// stops to 5% in 0.188 s and 0.375 s.
    #[test]
    fn the_ramp_caps_every_change_and_still_reaches_pace_within_two_seconds() {
        let LocomotionConfig::Humanoid(p) =
            AvatarRecord::wearing("3jzfcijpj2z2a").locomotion.clone()
        else {
            panic!("the harness record is a humanoid");
        };
        let held: Vec<bool> = std::iter::repeat_n(true, 128)
            .chain(std::iter::repeat_n(false, 128))
            .collect();
        for (pace, shift, target) in [
            ("walk", false, p.walk_speed.0 * WALK_OF_TRAVEL_FALLBACK),
            ("run", true, p.walk_speed.0),
        ] {
            let speeds = chassis_speeds_shifted(&held, shift);
            let from_rest: Vec<f32> = std::iter::once(0.0)
                .chain(speeds[..128].iter().copied())
                .collect();
            let (up, up_at) = steepest(&from_rest);
            let (down, down_at) = steepest(&speeds[127..]);
            println!(
                "{pace}: steepest {up:.2} m/s^2 speeding up (at {up_at:.2} m/s), {down:.2} \
                 slowing (at {down_at:.2}); {:.3} m/s after 2 s, {:.4} after release",
                speeds[127], speeds[255]
            );
            assert!(
                up <= SPEED_UP_LIMIT * 1.001,
                "{pace}: sped up at {up:.2} m/s^2, over the {SPEED_UP_LIMIT} cap"
            );
            assert!(
                down <= SLOW_DOWN_LIMIT * 1.001,
                "{pace}: slowed at {down:.2} m/s^2, over the {SLOW_DOWN_LIMIT} cap"
            );
            assert!(
                (speeds[127] - target).abs() < 0.01 * target,
                "{pace}: {:.3} m/s after 2 s, short of {target:.3}",
                speeds[127]
            );
            assert!(
                speeds[255] < 0.01 * target,
                "{pace}: still moving at {:.3} m/s 2 s after release",
                speeds[255]
            );
        }
    }

    /// A reversal slows the body to rest down its own line and starts it back
    /// up the other way (#1323) - never a leap from forward to backward.
    ///
    /// The trap the ramp was written around: a cap on the speed's MAGNITUDE
    /// alone lets the lerp's direction swing through the zero crossing in one
    /// step while the capped speed is still large, which is a jump of twice
    /// that speed in a single step. So W for two seconds and then S, through
    /// the real controller at a walk and a run, and every step's change of
    /// velocity - as a vector, so a flip cannot hide inside an unchanged
    /// speed - must stay within one step of the steeper cap, and the
    /// velocity must pass through rest on the way. Without the ramp the
    /// controller's lerp steps 0.69 m/s at a walk and 1.88 at a run on the
    /// first step of the reversal.
    #[test]
    fn a_reversal_passes_through_rest_within_the_ramp() {
        let steps: Vec<&[KeyCode]> = std::iter::repeat_n(&[KeyCode::KeyW][..], 128)
            .chain(std::iter::repeat_n(&[KeyCode::KeyS][..], 128))
            .collect();
        let cap = SPEED_UP_LIMIT.max(SLOW_DOWN_LIMIT) / HZ as f32;
        for shift in [false, true] {
            let velocities = chassis_velocities(&steps, shift);
            let (step, worst) = velocities
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).length())
                .enumerate()
                .fold((0, 0.0f32), |worst, (at, jump)| {
                    if jump > worst.1 {
                        (at + 1, jump)
                    } else {
                        worst
                    }
                });
            assert!(
                worst <= cap * 1.001,
                "shift {shift}: step {step} changed the velocity by {worst:.3} m/s, \
                 over the ramp's {cap:.3} a step"
            );
            let slowest = velocities[128..]
                .iter()
                .map(|velocity| velocity.length())
                .fold(f32::MAX, f32::min);
            assert!(
                slowest <= cap,
                "shift {shift}: the reversal never came to rest - slowest {slowest:.3} m/s"
            );
            let (before, after) = (velocities[127], velocities[255]);
            assert!(
                before.dot(after) < 0.0,
                "shift {shift}: the reversal did not end travelling back: {before} then {after}"
            );
        }
    }

    /// The run key, end to end through the controller (#1193): W alone
    /// converges on the walk, W with Shift held converges on the record's
    /// travel speed. Driven by [`apply_humanoid_walk`] itself, like
    /// everything in this module - a probe re-deriving the arithmetic would
    /// measure its own arithmetic. The harness spawns no rigged body, so the
    /// walk is the fallback share of the record's own (seeded, per-DID)
    /// travel speed - read off the record rather than assumed 4.0.
    #[test]
    fn shift_is_the_run_key_and_unshifted_is_a_walk() {
        let LocomotionConfig::Humanoid(p) =
            AvatarRecord::wearing("3jzfcijpj2z2a").locomotion.clone()
        else {
            panic!("the harness record is a humanoid");
        };
        let travel = p.walk_speed.0;
        // Two seconds at 64 Hz: the controller's 12/s exponential is
        // parts-per-million converged long before the end.
        let walked = chassis_speeds_shifted(&[true; 128], false);
        let ran = chassis_speeds_shifted(&[true; 128], true);
        let (walk, run) = (*walked.last().unwrap(), *ran.last().unwrap());
        assert!(
            (run - travel).abs() < 0.02,
            "shift must travel at the record's speed: {run} against {travel}"
        );
        assert!(
            (walk - travel * WALK_OF_TRAVEL_FALLBACK).abs() < 0.02,
            "unshifted must walk the fallback share: {walk} of {travel}"
        );
        assert!(walk < run, "the walk outran the run: {walk} vs {run}");
    }

    /// #1241 f168. Sequence: drag "Run speed" to 1.5 m/s to make the
    /// avatar amble; afterwards Shift does nothing at all - no message, no
    /// disabled control, just a key that stopped working.
    /// `apply_humanoid_walk` takes `walking.min(travel)`, so below the
    /// body's derived walk both branches collapse to one number rather
    /// than inverting the key. The slider starts at 1.0 m/s against a
    /// default body that walks at ~1.85, so the bottom of its travel is a
    /// dead band - measured here off the real rig rather than asserted.
    #[test]
    fn the_run_key_dies_below_the_derived_walk_and_the_slider_can_reach_it() {
        let rig = symbios_avatar::Rig::from_skeleton(
            &symbios_avatar::HumanoidParams::default()
                .skeleton(&symbios_avatar::Composites::default()),
        )
        .expect("the default body rigs");
        let walk = derived_walk_speed(&rig);
        assert!(!run_key_is_dead(walk + 0.01, walk));
        assert!(run_key_is_dead(walk, walk), "equal collapses the min too");
        assert!(run_key_is_dead(walk - 0.01, walk));
        // The trap is reachable: the Run slider's lower bound is 1.0 m/s
        // (src/ui/avatar/locomotion/humanoid.rs), well under the walk.
        assert!(
            run_key_is_dead(1.0, walk),
            "the dead band must exist, or the warning has nothing to warn about"
        );
        assert!(!run_key_is_dead(
            crate::pds::HumanoidParams::default().walk_speed.0,
            walk
        ));
    }

    /// The derivation the fallback stands in for (#1193): on a built default
    /// body, the walk the run key releases to is a WALK on the engine's own
    /// axis - below the walk-run transition - while the default record's
    /// travel speed is a run above it. Relations against the engine's own
    /// classifier, not millimetre thresholds.
    ///
    /// The travel speed is read off the default record, not written here:
    /// this guard used to carry 4.0 twice, and its share tolerance was 0.1 -
    /// wide enough that #1323's move to walk 1.85 of run 5.0 (a share of
    /// 0.37) still passed against the old 0.43. The share is written to two
    /// places, so the tolerance is the rounding: 0.43 against 1.848 / 5.0
    /// reads 0.0604 off and fails; 0.37 reads 0.0004.
    #[test]
    fn the_derived_walk_is_a_walk_on_the_engines_own_axis() {
        let rig = symbios_avatar::Rig::from_skeleton(
            &symbios_avatar::HumanoidParams::default()
                .skeleton(&symbios_avatar::Composites::default()),
        )
        .expect("the default body rigs");
        let travel = crate::pds::HumanoidParams::default().walk_speed.0;
        let walking = symbios_avatar::Speed::from_froude(WALK_FROUDE).metres_per_second(&rig);
        assert!(
            !symbios_avatar::Speed::new(&rig, walking).is_running(),
            "the derived walk reads as a run at {walking} m/s"
        );
        assert!(
            symbios_avatar::Speed::new(&rig, travel).is_running(),
            "the default travel speed stopped being a run at {travel} m/s"
        );
        // The fallback share tracks the real derivation on the default body,
        // so the capsule's second of walking is in family with the body that
        // lands on it.
        let off = (walking / travel - WALK_OF_TRAVEL_FALLBACK).abs();
        assert!(
            off < 0.005,
            "the fallback share drifted from the default body's derivation: \
             {walking:.3} m/s of {travel} is {:.4}, {off:.4} off {WALK_OF_TRAVEL_FALLBACK}",
            walking / travel
        );
    }
}

// ---------------------------------------------------------------------------
// What a turn does to a rigged body (#1323)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod turning {
    use std::time::Duration;

    use super::*;
    use crate::pds::AvatarRecord;
    use crate::pds::avatar::EngineAvatarRecord;
    use crate::pds::avatar::wardrobe::stop_test_body;
    use crate::player::rigged::{INSTRUMENT_SEED, RiggedRoot, drive_frame, install_built_body};
    use bevy::ecs::system::RunSystemOnce;
    use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
    use bevy_symbios_avatar::{AvatarBody as BuiltBody, AvatarDriver, AvatarPose, Drive, Drove};
    use bevy_symbios_multiuser::prelude::TransformBuffer;
    use symbios_avatar::anim::driver::{Carriage, Driver, DriverConfig, Source};
    use symbios_avatar::{Limb, Zone};

    /// The fixed step the controller runs at - and, in this harness, the
    /// driver too.
    pub(super) const HZ: f64 = 64.0;
    /// How long a body stands before its script's first key, so every script
    /// starts from a settled idle rather than from a body built mid-breath.
    const STAND_SECS: f32 = 1.0;
    /// How long every script's keys last after the stand. One length for all
    /// of them, so every comparison is the same frame count.
    const SCRIPT_SECS: f32 = 4.0;

    /// Keys held over consecutive spans, after [`STAND_SECS`] of none.
    struct Script {
        name: &'static str,
        spans: &'static [(f32, &'static [KeyCode])],
    }

    impl Script {
        /// The keys held at `t` seconds into the run.
        fn keys_at(&self, t: f32) -> &'static [KeyCode] {
            let mut from = STAND_SECS;
            if t < from {
                return &[];
            }
            for &(secs, keys) in self.spans {
                if t < from + secs {
                    return keys;
                }
                from += secs;
            }
            &[]
        }
    }

    const W: KeyCode = KeyCode::KeyW;
    const S: KeyCode = KeyCode::KeyS;
    const D: KeyCode = KeyCode::KeyD;
    const SHIFT: KeyCode = KeyCode::ShiftLeft;

    /// The scripts, control first.
    ///
    /// **W then W+D is 45°, not 90°.** A humanoid's camera orbits freely -
    /// only a vehicle inherits the chassis' yaw (`camera::follow_local_player`) -
    /// so the keys are camera-fixed and W+D asks for the diagonal. The
    /// quarter turn is W then D, carried alongside.
    ///
    /// The last two change pace rather than direction, with Shift held inside
    /// one span: the engine's replica chassis (symbios-avatar `tests/driver.rs`)
    /// carries the same two under the same names, so its figures and these can
    /// be read line against line. Under the run-throughout pass (`shift`) both
    /// are simply a straight run.
    const SCRIPTS: [Script; 7] = [
        Script {
            name: "straight W (control)",
            spans: &[(SCRIPT_SECS, &[W])],
        },
        Script {
            name: "W 2 s then W+D (45 deg)",
            spans: &[(2.0, &[W]), (2.0, &[W, D])],
        },
        Script {
            name: "W 2 s then D (90 deg)",
            spans: &[(2.0, &[W]), (2.0, &[D])],
        },
        Script {
            name: "W 2 s then S (reversal)",
            spans: &[(2.0, &[W]), (2.0, &[S])],
        },
        Script {
            name: "D from standing",
            spans: &[(SCRIPT_SECS, &[D])],
        },
        Script {
            name: "W 2 s then Shift (walk to run)",
            spans: &[(2.0, &[W]), (2.0, &[W, SHIFT])],
        },
        Script {
            name: "Shift+W 2 s then W (run to walk)",
            spans: &[(2.0, &[W, SHIFT]), (2.0, &[W])],
        },
    ];

    /// One arm of the bisection: what differs from the app as shipped.
    #[derive(Clone, Copy)]
    struct Treatment {
        name: &'static str,
        /// The record's `turn_rate` where this arm overrides it - the owner's
        /// in-app Locomotion knob, replicated through the record the
        /// controller actually reads.
        turn_rate: Option<f32>,
        /// What carries the body's root. `Own` is the ledger-off control: on
        /// flat ground with no jump, the foothold ledger is the ONLY thing
        /// the engine's `Carriage` decides (its other consumer gives a leap's
        /// flight height back, and nothing here leaves the ground).
        carriage: Carriage,
        /// The driver's pace lag, where this arm overrides it. A diagnostic,
        /// not a lever: zero hands the gait the chassis' raw speed, which is
        /// how to ask whether a reading is the lag's.
        pace_response: Option<f32>,
        /// Until when, seconds into the run, the eyes look out of the body
        /// (#1753): in first person it faces where they look - here straight
        /// down `-Z`, the controller's own forward with no camera - and A, D
        /// and S step it sideways and back. `None` is the orbit, as shipped.
        eyes_until: Option<f32>,
        /// How fast the eyes turn while they look out, radians a second
        /// positive toward the body's left, from the end of the standing
        /// second (#1752): a world camera turned at this rate, whose flat
        /// forward the body faces in first person. Zero is no camera at all.
        look_rate: f32,
    }

    const SHIPPED: Treatment = Treatment {
        name: "as shipped",
        turn_rate: None,
        carriage: Carriage::Chassis,
        pace_response: None,
        eyes_until: None,
        look_rate: 0.0,
    };

    /// What one frame of a run left behind, read off the chassis and off the
    /// pose the body is actually drawn in.
    struct Frame {
        t: f32,
        keys: &'static [KeyCode],
        source: Source,
        /// Planar speed of the chassis, m/s.
        speed: f32,
        /// The eased pace the gait was built from this frame, m/s - the
        /// driver's own `speed()`, `None` whenever the gait is not carrying
        /// the body.
        paced: Option<f32>,
        /// Signed angle from where the body faces to where it travels,
        /// degrees, positive toward the body's own left; `None` below
        /// 0.05 m/s, where travel has no direction.
        angle: Option<f32>,
        /// The chassis' yaw, degrees - the fill's `facing`, in degrees.
        facing: f32,
        /// The left foot's lateral position less the right's, in the body
        /// frame (the pose's own), metres.
        separation: f32,
        /// Each foot's lateral displacement from its rest position, body
        /// frame, metres, left then right - positive toward the body's left.
        drift: [f32; 2],
        /// The left foot's fore-aft position less the right's, body frame,
        /// metres: the legs apart along the walk rather than across it.
        split: f32,
        /// The pelvis' height less its standing height, metres.
        root: f32,
        /// `Drove::strained`, as the fill + driver pair wrote it this frame.
        strained: bool,
        /// Every sole point of each foot in the WORLD, left foot first, through
        /// the transforms the body is rendered under: the joint's rest position
        /// dropped to the ground plane and carried by the ankle, which is how
        /// the engine's roll models a sole and the only point of a planted foot
        /// that is pinned (#1082).
        soles: [Vec<Vec3>; 2],
        /// Whether the gait the driver ran this frame has each foot in stance.
        down: [bool; 2],
    }

    /// One run, with the rest-pose figures its frames are read against.
    struct Run {
        frames: Vec<Frame>,
        /// Lateral separation of the two feet at rest, metres.
        rest_separation: f32,
        /// The pelvis' standing height and the leg's whole reach, metres -
        /// printed so a depth can be read against the body it happened to.
        standing: f32,
        reach: f32,
    }

    /// A test app with everything [`apply_humanoid_walk`] reads, the record's
    /// locomotion as given, and no chassis yet.
    pub(super) fn walk_app(record: AvatarRecord) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<crate::weathered::WeatheredMaterial>();
        app.init_asset::<Image>();
        app.init_asset::<SkinnedMeshInverseBindposes>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<avian3d::collider_tree::ColliderTrees>();
        app.init_resource::<JumpQueued>();
        app.init_resource::<crate::player::RigHold>();
        app.insert_resource(WaterSurfaces {
            planes: Vec::new(),
            ..Default::default()
        });
        app.insert_resource(LiveAvatarRecord(record));
        app.insert_resource(Time::<Fixed>::from_hz(HZ));
        app
    }

    /// Installs `body` at atlas 64 under `chassis`, with its driver built from
    /// `config` on [`INSTRUMENT_SEED`]. Returns the rigged root.
    ///
    /// The turning and swimming harnesses pass the stop instrument's body
    /// (did:plc:stop-test, pinned to its generation-11 roll by
    /// [`stop_test_body`], #1953), so every instrument reads one skeleton. Seed
    /// pinned by hand: `install_built_body` seeds off a process-wide counter,
    /// and `Driver::new` with the default config is `Driver::seeded` to the
    /// field.
    pub(super) fn install_instrument_body(
        app: &mut App,
        chassis: Entity,
        offset: f32,
        body: &EngineAvatarRecord,
        config: DriverConfig,
    ) -> Entity {
        let avatar = symbios_avatar::Avatar::build_with(
            body,
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("the seeded default engine body builds");
        let mut built = Some(avatar);
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>| {
                    let Some(avatar) = built.take() else {
                        return;
                    };
                    install_built_body(
                        &mut commands,
                        chassis,
                        offset,
                        avatar,
                        &[],
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                },
            )
            .expect("runs");
        let mut roots = app
            .world_mut()
            .query_filtered::<(Entity, &ChildOf), With<RiggedRoot>>();
        let root = roots
            .iter(app.world())
            .find(|(_, child_of)| child_of.parent() == chassis)
            .map(|(root, _)| root)
            .expect("a rigged root under the chassis");
        app.world_mut()
            .entity_mut(root)
            .insert(AvatarDriver(Driver::new(config, INSTRUMENT_SEED)));
        root
    }

    /// Drives `script` through the real controller and the real rigged body.
    ///
    /// **Keys against [`apply_humanoid_walk`] itself**, the shape of the
    /// `speed_change` probes: the controller's velocity lerp and facing slerp
    /// are what a turn IS here, and a harness re-deriving them would measure
    /// its own arithmetic. Then the real body under the chassis, driven by the
    /// app's own fill and the upstream driver through
    /// [`crate::player::rigged::drive_frame`], on [`INSTRUMENT_SEED`] - an
    /// unpinned seed is a moving number (#1194).
    ///
    /// **The one re-derived line is the integration**, `at += velocity · dt`:
    /// avian is not in this app, so nothing else moves the chassis. The
    /// controller assigns the planar velocity every step and the jump never
    /// fires, so the solver would integrate exactly this on flat open ground.
    ///
    /// Two differences from the app, both deliberate: the driver runs once per
    /// fixed step rather than once per render frame, and the chassis carries
    /// no `TransformInterpolation`, so the facing the fill reads steps at
    /// 64 Hz instead of being eased between steps. Neither changes what a turn
    /// asks of a planted foot, which is a matter of degrees over tenths of a
    /// second.
    fn turned(script: &Script, shift: bool, treatment: Treatment) -> Run {
        let mut record = AvatarRecord::wearing("3jzfcijpj2z2a");
        let LocomotionConfig::Humanoid(params) = &mut record.locomotion else {
            panic!("the harness record is a humanoid");
        };
        if let Some(rate) = treatment.turn_rate {
            params.turn_rate.0 = rate;
        }
        let offset = params.total_height() * 0.5;

        let mut app = walk_app(record);
        let chassis = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::default(),
                // The pose the walk reads (#1548), as avian keeps it.
                Position::default(),
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();

        let shipped = DriverConfig::default();
        let root = install_instrument_body(
            &mut app,
            chassis,
            offset,
            &stop_test_body(),
            DriverConfig {
                carriage: treatment.carriage,
                pace_response: treatment.pace_response.unwrap_or(shipped.pace_response),
                ..shipped
            },
        );
        let rig = app
            .world()
            .get::<BuiltBody>(root)
            .expect("the body landed")
            .avatar
            .rig
            .clone();
        let pelvis = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root joint");
        let standing = rig.joints[pelvis].position.y;
        let limbs = [Limb::HindLeft, Limb::HindRight];
        let feet = limbs.map(|limb| rig.in_zone(Zone::Extremity(limb))[0]);
        let rest = feet.map(|foot| rig.joints[foot].position.x);
        let soles = limbs.map(|limb| {
            let joints = rig.extremity_joints(limb);
            (joints[0], joints[1..].to_vec())
        });
        let hung = *app
            .world()
            .get::<Transform>(root)
            .expect("the rigged root has its offset");

        // The eyes, where they turn: the world camera the controller reads
        // the eyes' way off, at the yaw `look_rate` has carried it to.
        let eyes = (treatment.look_rate != 0.0).then(|| {
            app.world_mut()
                .spawn((
                    Camera3d::default(),
                    crate::camera::WorldCamera,
                    GlobalTransform::default(),
                ))
                .id()
        });
        let dt = Duration::from_secs_f64(1.0 / HZ);
        let frames = ((STAND_SECS + SCRIPT_SECS) * HZ as f32).round() as usize;
        let mut run = Run {
            frames: Vec::with_capacity(frames),
            rest_separation: rest[0] - rest[1],
            standing,
            reach: rig.limb_reach(Limb::HindLeft).unwrap_or(0.0),
        };
        for frame in 0..frames {
            let t = frame as f32 / HZ as f32;
            let keys = script.keys_at(t);
            {
                let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                for key in [W, S, D, KeyCode::KeyA, SHIFT] {
                    input.release(key);
                }
                for &key in keys {
                    input.press(key);
                }
                if shift {
                    input.press(SHIFT);
                }
            }
            if let Some(until) = treatment.eyes_until {
                app.insert_resource(if t < until {
                    crate::camera::FirstPerson::looking()
                } else {
                    crate::camera::FirstPerson::default()
                });
            }
            if let Some(eyes) = eyes {
                let yaw = treatment.look_rate * (t - STAND_SECS).max(0.0);
                *app.world_mut()
                    .get_mut::<GlobalTransform>(eyes)
                    .expect("the eyes have a transform") =
                    GlobalTransform::from(Transform::from_rotation(Quat::from_rotation_y(yaw)));
            }
            app.world_mut().resource_mut::<Time<Fixed>>().advance_by(dt);
            app.world_mut()
                .run_system_once(apply_humanoid_walk)
                .expect("the walk controller runs");
            // The one re-derived line: see the doc.
            let velocity = app
                .world()
                .get::<LinearVelocity>(chassis)
                .expect("the chassis has a velocity")
                .0;
            let placed = {
                let mut transform = app
                    .world_mut()
                    .get_mut::<Transform>(chassis)
                    .expect("the chassis has a transform");
                transform.translation += velocity * dt.as_secs_f32();
                *transform
            };
            *app.world_mut()
                .get_mut::<GlobalTransform>(chassis)
                .expect("the chassis has a global transform") = GlobalTransform::from(placed);
            app.world_mut()
                .get_mut::<Position>(chassis)
                .expect("the chassis has a position")
                .0 = placed.translation;
            app.world_mut().resource_mut::<Time>().advance_by(dt);
            drive_frame(&mut app);

            let planar = Vec3::new(velocity.x, 0.0, velocity.z);
            let forward = placed.rotation * Vec3::NEG_Z;
            let forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
            let left = Vec3::new(forward.z, 0.0, -forward.x);
            let posed = app
                .world()
                .get::<AvatarPose>(root)
                .expect("a pose")
                .0
                .forward(&rig);
            let lateral = feet.map(|foot| posed.positions[foot].x);
            let driver = app.world().get::<AvatarDriver>(root).expect("a driver");
            let rendered = GlobalTransform::from(placed) * GlobalTransform::from(hung);
            let gait = driver.speed().map(|speed| speed.gait(&rig));
            run.frames.push(Frame {
                t,
                keys,
                source: driver.source(),
                speed: planar.length(),
                paced: driver.speed().map(|speed| speed.metres_per_second(&rig)),
                angle: (planar.length() > 0.05)
                    .then(|| planar.dot(left).atan2(planar.dot(forward)).to_degrees()),
                facing: forward.x.atan2(forward.z).to_degrees(),
                separation: lateral[0] - lateral[1],
                drift: [lateral[0] - rest[0], lateral[1] - rest[1]],
                split: posed.positions[feet[0]].z - posed.positions[feet[1]].z,
                root: posed.positions[pelvis].y - standing,
                strained: app
                    .world()
                    .get::<Drove>(root)
                    .is_some_and(|drove| drove.strained),
                soles: soles.clone().map(|(ankle, sole)| {
                    sole.iter()
                        .map(|&joint| {
                            // A person's toes bend at the ball, so each
                            // point of the sole rides its own joint; a foot of
                            // one rigid piece rides the ankle.
                            let by = if rig.build.is_some() { joint } else { ankle };
                            let at_rest = rig.joints[joint].position;
                            rendered.transform_point(
                                posed.positions[by]
                                    + posed.rotations[by]
                                        * (Vec3::new(at_rest.x, 0.0, at_rest.z)
                                            - rig.joints[by].position),
                            )
                        })
                        .collect()
                }),
                down: limbs.map(|limb| {
                    gait.as_ref().is_some_and(|gait| {
                        gait.limbs
                            .iter()
                            .position(|&of| of == limb)
                            .is_some_and(|index| gait.phase(index, driver.cycle()).is_stance())
                    })
                }),
            });
        }
        run
    }

    /// **Leaving the eyes mid-strafe keeps the feet planted** (#1753): a body
    /// strafing left in first person whose eyes leave while A is still held
    /// takes the straight stride on that frame - the strafe's heading gives
    /// way to none - and turns toward its travel over the quarter second
    /// after. Held to the turn's own rulers (#1323) over the second after the
    /// switch: no strained frame, and the planted soles sliding no further
    /// than the 420 mm ceiling the agreed turn is held to.
    #[test]
    fn leaving_the_eyes_mid_strafe_keeps_the_feet_planted() {
        const A: KeyCode = KeyCode::KeyA;
        const STRAFE: Script = Script {
            name: "A in the eyes 2 s, then A out of them",
            spans: &[(2.0, &[A]), (2.0, &[A])],
        };
        let switch = STAND_SECS + 2.0;
        let run = turned(
            &STRAFE,
            false,
            Treatment {
                name: "eyes until the switch",
                eyes_until: Some(switch),
                ..SHIPPED
            },
        );
        let window = |from: f32, to: f32| -> Vec<&Frame> {
            run.frames
                .iter()
                .filter(|frame| frame.t >= from && frame.t < to)
                .collect()
        };
        let strafing = window(switch - 1.0, switch);
        let after = window(switch, switch + 1.0);
        for frame in after.iter().step_by(4).take(10) {
            println!(
                "t {:.3} facing {:+.1} travel {:?} source {:?} strained {}",
                frame.t, frame.facing, frame.angle, frame.source, frame.strained
            );
        }
        let strained = after.iter().filter(|frame| frame.strained).count();
        let slid = slide(&after);
        println!(
            "strafing: slide {:.1} mm; after the switch: slide {:.1} mm, strained {strained}",
            slide(&strafing) * 1000.0,
            slid * 1000.0
        );
        assert_eq!(strained, 0, "{strained} strained frames after the switch");
        assert!(
            slid <= 0.420,
            "the planted soles slid {:.1} mm after the switch, over the 420 mm ceiling",
            slid * 1000.0
        );
    }

    /// **In the eyes, every key keeps its planted soles** (#1755): two seconds
    /// of each key held with the body facing where the eyes look, the planted
    /// soles' slide and the strained frames over the second second. Through
    /// symbios-avatar 0.11 a strafe's stride was the reach's share of the
    /// travel at the speed's own step rate, and a shuffle bound held it to
    /// 88 mm on the default body; the table read A 533.1 mm walking and 331.2
    /// running, D 532.9 and 331.6, S 90.9 and 44.7, W+D 106.4 and 54.8. The
    /// engine now crosses a strafe over in a split stance and steps a
    /// heading's shorter stride at the cadence that covers the travel
    /// (symbios-avatar #362), so every way holds as ahead does.
    #[test]
    fn in_the_eyes_every_key_keeps_its_planted_soles() {
        const A: KeyCode = KeyCode::KeyA;
        let ways: [(&'static str, &'static [KeyCode]); 6] = [
            ("W, ahead", &[W]),
            ("A, a strafe left", &[A]),
            ("D, a strafe right", &[D]),
            ("S, backing up", &[S]),
            ("W+D, a diagonal", &[W, D]),
            ("S+A, back and left", &[S, A]),
        ];
        for (name, keys) in ways {
            let script = Script {
                name,
                spans: Box::leak(vec![(SCRIPT_SECS, keys)].into_boxed_slice()),
            };
            for shift in [false, true] {
                let run = turned(
                    &script,
                    shift,
                    Treatment {
                        name: "in the eyes",
                        eyes_until: Some(f32::MAX),
                        ..SHIPPED
                    },
                );
                let settled: Vec<&Frame> = run
                    .frames
                    .iter()
                    .filter(|frame| frame.t >= STAND_SECS + 1.0 && frame.t < STAND_SECS + 2.0)
                    .collect();
                let strained = settled.iter().filter(|frame| frame.strained).count();
                let speed = settled.last().map_or(0.0, |frame| frame.speed);
                let slid = slide(&settled);
                let pace = if shift { "run " } else { "walk" };
                println!(
                    "{name:<20} {pace}: {speed:.2} m/s, slide {:.1} mm, strained {strained}",
                    slid * 1000.0
                );
                assert_eq!(
                    strained, 0,
                    "{name} at a {pace}: {strained} strained frames"
                );
                assert!(
                    slid < 0.010,
                    "{name} at a {pace}: the planted soles slid {:.1} mm",
                    slid * 1000.0
                );
            }
        }
    }

    /// **In the eyes, a body turning where it stands steps round** (#1752).
    /// Looking out of its eyes a body faces where they look, so a player
    /// looking round on the spot turns it; told the turn now, the engine
    /// walks it a pivot - a stride of no length whose stances turn - and its
    /// planted feet stay where they are (symbios-avatar #361). Through 0.11 it
    /// idled under the turn, and the idle posed its feet in the body, so they
    /// went round on the floor with it.
    #[test]
    fn in_the_eyes_a_body_turning_where_it_stands_steps_round() {
        const STILL: Script = Script {
            name: "standing, the eyes turning",
            spans: &[(SCRIPT_SECS, &[])],
        };
        let run = turned(
            &STILL,
            false,
            Treatment {
                name: "looking round, 90 deg/s",
                eyes_until: Some(f32::MAX),
                look_rate: std::f32::consts::FRAC_PI_2,
                ..SHIPPED
            },
        );
        let turning: Vec<&Frame> = run
            .frames
            .iter()
            .filter(|frame| frame.t >= STAND_SECS + 1.0 && frame.t < STAND_SECS + 2.0)
            .collect();
        assert!(
            turning.iter().all(|frame| frame.source == Source::Gait),
            "a body turning where it stands did not step round"
        );
        for foot in 0..2 {
            assert!(
                turning.iter().any(|frame| frame.down[foot])
                    && turning.iter().any(|frame| !frame.down[foot]),
                "foot {foot} never stepped"
            );
        }
        let slid = slide(&turning);
        let strained = turning.iter().filter(|frame| frame.strained).count();
        println!(
            "looking round: slide {:.1} mm, strained {strained}",
            slid * 1000.0
        );
        assert_eq!(strained, 0, "{strained} strained frames");
        assert!(
            slid < 0.010,
            "the planted feet slid {:.1} mm under a turn",
            slid * 1000.0
        );
    }

    fn key_label(keys: &[KeyCode]) -> String {
        if keys.is_empty() {
            return "-".into();
        }
        keys.iter()
            .map(|key| match key {
                KeyCode::KeyW => "W",
                KeyCode::KeyS => "S",
                KeyCode::KeyD => "D",
                KeyCode::KeyA => "A",
                KeyCode::ShiftLeft => "Sh",
                _ => "?",
            })
            .collect::<Vec<_>>()
            .join("+")
    }

    /// The furthest any sole point slid through the world while it was down,
    /// in metres, over a window of frames.
    ///
    /// **Each point against itself, inside its own stance episode** - the
    /// ruler `rigged::tests::skate_through` uses (#277, #1082): a point counts
    /// as down while the gait has its foot in stance AND its own height is
    /// within 5 mm of the lowest it gets in the window, and each episode is
    /// anchored where the point first came down. Horizontal only.
    fn slide(frames: &[&Frame]) -> f32 {
        const CLEARANCE: f32 = 0.005;
        let mut worst = 0.0f32;
        for foot in 0..2 {
            let points = frames.first().map_or(0, |frame| frame.soles[foot].len());
            for point in 0..points {
                let floor = frames
                    .iter()
                    .map(|frame| frame.soles[foot][point].y)
                    .fold(f32::MAX, f32::min);
                let mut anchor: Option<Vec3> = None;
                for frame in frames {
                    let world = frame.soles[foot][point];
                    if frame.down[foot] && world.y - floor <= CLEARANCE {
                        let from = *anchor.get_or_insert(world);
                        worst =
                            worst.max(Vec3::new(world.x - from.x, 0.0, world.z - from.z).length());
                    } else {
                        anchor = None;
                    }
                }
            }
        }
        worst
    }

    /// The per-frame table, then one summary line per window.
    ///
    /// **Windowed, because a run-wide extreme is the start's.** Every script
    /// begins with a start from standing, and a turn later in the run is only
    /// readable against what the same run did before it - so the start
    /// (the first two seconds of keys) and the change (the last two) are
    /// summarised apart. For "D from standing" the start IS the turn.
    fn print_run(treatment: Treatment, script: &Script, shift: bool, run: &Run) {
        let pace = if shift { "run" } else { "walk" };
        println!("=== {} | {} | {pace} ===", treatment.name, script.name);
        println!(
            "      t keys src    speed paced  angle  facing  sep mm  splay L drift R drift split mm  root mm str"
        );
        for frame in &run.frames {
            println!(
                "  {:5.3} {:4} {:5} {:5.2} {:>5} {:>6} {:7.1} {:7.1} {:+6.1} {:+7.1} {:+7.1} {:+8.1} {:+8.1} {}",
                frame.t,
                key_label(frame.keys),
                format!("{:?}", frame.source),
                frame.speed,
                frame
                    .paced
                    .map_or_else(|| "-".to_string(), |paced| format!("{paced:.2}")),
                frame
                    .angle
                    .map_or_else(|| "-".to_string(), |angle| format!("{angle:+.1}")),
                frame.facing,
                frame.separation * 1000.0,
                (frame.separation - run.rest_separation) * 1000.0,
                frame.drift[0] * 1000.0,
                frame.drift[1] * 1000.0,
                frame.split * 1000.0,
                frame.root * 1000.0,
                u8::from(frame.strained),
            );
        }
        let change = STAND_SECS + 2.0;
        for (window, from, to) in [
            ("start", STAND_SECS, change),
            ("change", change, STAND_SECS + SCRIPT_SECS),
        ] {
            let frames: Vec<&Frame> = run
                .frames
                .iter()
                .filter(|frame| frame.t >= from && frame.t < to)
                .collect();
            let range = |value: &dyn Fn(&Frame) -> f32| {
                frames
                    .iter()
                    .map(|frame| value(frame))
                    .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let max_angle = frames
                .iter()
                .filter_map(|frame| frame.angle)
                .fold(0.0f32, |worst, angle| worst.max(angle.abs()));
            let splay = range(&|frame| (frame.separation - run.rest_separation) * 1000.0);
            let split = range(&|frame| frame.split.abs() * 1000.0);
            let root = range(&|frame| frame.root * 1000.0);
            let strained = frames.iter().filter(|frame| frame.strained).count();
            let idled = frames
                .iter()
                .filter(|frame| frame.source != Source::Gait)
                .count();
            println!(
                "SUMMARY {} | {} | {pace} | {window}: |angle| max {max_angle:.1} deg; splay \
                 {:+.1}..{:+.1} mm; |split| max {:.1} mm; root {:+.1}..{:+.1} mm; slide {:.1} mm; \
                 strained {strained}/{}; not-gait frames {idled}",
                treatment.name,
                script.name,
                splay.0,
                splay.1,
                split.1,
                root.0,
                root.1,
                slide(&frames) * 1000.0,
                frames.len(),
            );
        }
    }

    /// What a turn does to a rigged body's legs and height (#1323), for
    /// every script at a walk and a run, under each bisection arm that needs
    /// no production edit.
    ///
    /// The owner's report: turning - before forward movement or during it -
    /// forces the legs apart and dips the body. The columns are the ones the
    /// question needs: the angle between where the body faces and where it
    /// travels (the controller's lag), the lateral separation of the feet in
    /// the body frame (the splay) and their fore-aft split, the pelvis against
    /// its standing height (the dip), `Drove::strained` - and the sole slide,
    /// which is what any fix for the other two trades them for. Without it an
    /// arm that removes both by skating reads as a cure: the ledger-off arm
    /// did exactly that on #1323, at 470.9 mm of slide on a straight start.
    ///
    /// Asserts nothing: it is an instrument, and the owner's eye in the app is
    /// the verdict (geometry before instruments). The arms that DO need a
    /// production edit - the fill feeding `Drive.turn` - are run by editing
    /// the fill and re-running this, one change at a time.
    #[test]
    #[ignore = "probe for #1323: prints the turning tables, asserts nothing"]
    fn probe_what_a_turn_does_to_the_legs() {
        let treatments = [
            SHIPPED,
            Treatment {
                name: "turn_rate 30",
                turn_rate: Some(30.0),
                ..SHIPPED
            },
            Treatment {
                name: "Carriage::Own (ledger off)",
                carriage: Carriage::Own,
                ..SHIPPED
            },
            Treatment {
                name: "pace_response 0 (diagnostic)",
                pace_response: Some(0.0),
                ..SHIPPED
            },
        ];
        let mut first = true;
        for treatment in treatments {
            for script in &SCRIPTS {
                for shift in [false, true] {
                    let run = turned(script, shift, treatment);
                    if first {
                        println!(
                            "BODY did:plc:stop-test, seed {INSTRUMENT_SEED}: pelvis stands {:.1} mm, \
                             leg reach {:.1} mm, feet {:.1} mm apart at rest",
                            run.standing * 1000.0,
                            run.reach * 1000.0,
                            run.rest_separation * 1000.0
                        );
                        first = false;
                    }
                    print_run(treatment, script, shift, &run);
                }
            }
        }
    }

    /// The turn the owner agreed by eye (#1323), held: a straight start from
    /// standing and a quarter turn at a walk keep the stance the app shipped
    /// on - the pelvis within 100 mm of the gait's own steady bob, the feet
    /// splayed by no more than the engine's across bound plus a margin, no
    /// strained frame, and the planted soles sliding under a ceiling.
    ///
    /// **The slide ceiling is the half that stops a skate passing for a
    /// cure.** Every lever that removes the dip and the splay trades them for
    /// sole slide; the ledger-off arm of #1323's bisection removed both and
    /// slid 470.9 mm on a straight start. So the traded quantity is guarded
    /// beside the ones the owner saw.
    ///
    /// The splay bound is the engine's: a hold yields past half of its limb's
    /// lateral offset (`HOLD_ACROSS`, symbios-avatar #337), and half of each
    /// foot's offset is a quarter of the rest stance; the margin takes it to
    /// 0.35 of the rest separation. That is for feet going **apart**. A person
    /// walks with the feet nearly under the body (the engine's #569), at 0.54 to
    /// 0.60 of the distance they stand at, and turns by a step across, so what
    /// bounds them coming together is how near they come over the ground: a
    /// quarter of that distance, with one of them in the air. The engine sends a
    /// swinging foot round the standing one (its
    /// `a_foot_goes_round_the_other_in_a_sharp_turn`), where the turn read
    /// 30.9 mm before and 55.6 since.
    ///
    /// Figures, walk, on this harness (did:plc:stop-test, seed 7, 64 Hz):
    ///
    /// ```text
    ///                        start pelvis  start slide  90° splay       90° pelvis  90° slide  strained
    ///   symbios-avatar 0.7.0   -741.6 mm     138.0 mm   -297.9..+7.1    -352.3 mm   147.6 mm   up to 7
    ///   agreed (0.8.0, walk    -182.9 mm     364.9 mm   -25.8..+25.1    -116.8 mm   339.3 mm   0
    ///     1.85, run 5.0,
    ///     ramp 9 / 13.5)
    ///   symbios-avatar 0.12.1  -112.2 mm     163.3 mm   -25.6..+27.3    -112.7 mm   196.8 mm   0
    ///   symbios-avatar 0.14.0  -112.4 mm     163.4 mm   |..| 27.3       -113.0 mm   196.9 mm   0
    ///   steady bob             -115.3 mm (0.12.1: -116.2, 0.14.0: -116.3)
    /// ```
    ///
    /// The 0.14.0 row is the body's move (#1801): engine generation 8 draws
    /// Age before Build (#178), and this DID is 38, so its body fat
    /// re-rolled from 0.059 to 0.060. The splay there is the test's printed
    /// magnitude, not the range.
    ///
    /// **symbios-avatar 0.12.1 steps an orbit body at the ground it covers**
    /// (#1759, engine #363), as first person has been since #1755: the start
    /// slides 163.3 mm where it slid 364.9 and dips no deeper than the walk's
    /// own bob. The quarter turn's figure here is one moment of the stride,
    /// and a moment is a sample: swept over every moment, the turn slides 313
    /// mm on average and 455 at worst on the pace's cadence, 317 and 466 on
    /// the ground's - the engine's
    /// `a_body_with_no_heading_steps_the_ground_it_covers_too` holds that
    /// sweep, and this test the moment the owner agreed by eye.
    #[test]
    fn a_start_and_a_quarter_turn_keep_the_agreed_stance() {
        let control = turned(&SCRIPTS[0], false, SHIPPED);
        let quarter = turned(&SCRIPTS[2], false, SHIPPED);
        let change = STAND_SECS + 2.0;
        let within = |run: &Run, from: f32, to: f32| -> Vec<f32> {
            run.frames
                .iter()
                .filter(|frame| frame.t >= from && frame.t < to)
                .map(|frame| frame.root)
                .collect()
        };
        let steady = within(&control, change, STAND_SECS + SCRIPT_SECS)
            .into_iter()
            .fold(f32::MAX, f32::min);
        for (name, run, from, to) in [
            ("straight start", &control, STAND_SECS, change),
            ("quarter turn", &quarter, change, STAND_SECS + SCRIPT_SECS),
        ] {
            let frames: Vec<&Frame> = run
                .frames
                .iter()
                .filter(|frame| frame.t >= from && frame.t < to)
                .collect();
            let pelvis = frames
                .iter()
                .map(|frame| frame.root)
                .fold(f32::MAX, f32::min);
            let beyond = |side: f32| {
                frames
                    .iter()
                    .map(|frame| (frame.separation - run.rest_separation) * side)
                    .fold(0.0f32, f32::max)
            };
            let splay = beyond(1.0);
            let apart = frames
                .iter()
                .map(|frame| frame.separation.hypot(frame.split))
                .fold(f32::MAX, f32::min);
            let strained = frames.iter().filter(|frame| frame.strained).count();
            let slid = slide(&frames);
            let splay_bound = 0.35 * run.rest_separation;
            let apart_bound = 0.25 * run.rest_separation;
            println!(
                "{name}: pelvis {:+.1} mm (steady bob {:+.1}); splay {:.1} mm (bound {:.1}); \
                 at least {:.1} mm apart (bound {:.1}); slide {:.1} mm; strained {strained}",
                pelvis * 1000.0,
                steady * 1000.0,
                splay * 1000.0,
                splay_bound * 1000.0,
                apart * 1000.0,
                apart_bound * 1000.0,
                slid * 1000.0,
            );
            assert!(
                pelvis >= steady - 0.100,
                "{name}: the pelvis dipped to {:+.1} mm, over 100 mm under the steady bob {:+.1}",
                pelvis * 1000.0,
                steady * 1000.0
            );
            assert!(
                splay <= splay_bound,
                "{name}: the feet splayed {:.1} mm, over {:.1}",
                splay * 1000.0,
                splay_bound * 1000.0
            );
            assert!(
                apart >= apart_bound,
                "{name}: the feet came within {:.1} mm of each other, under {:.1}",
                apart * 1000.0,
                apart_bound * 1000.0
            );
            assert_eq!(strained, 0, "{name}: {strained} strained frames");
            assert!(
                slid <= 0.420,
                "{name}: the planted soles slid {:.1} mm, over the 420 mm ceiling",
                slid * 1000.0
            );
        }
    }

    /// How long the peer probe runs, seconds, and where its steady window
    /// begins: three seconds after the key, when the sender's lerp, the
    /// playout's 0.1 s delay and the driver's 0.3 s pace lag have all long
    /// converged.
    const PEER_SECS: f64 = 12.0;
    const STEADY_FROM: f64 = 4.0;
    /// When a receiver's one long frame falls, seconds.
    const HITCH_AT: f64 = 7.0;
    /// The sender's render rate, Hz: its fixed-step broadcasts leave in bursts
    /// at its own frames, which is arrival jitter the app always has.
    const SENDER_HZ: f64 = 60.0;
    /// One-way latency, seconds. A constant shifts the whole stream and changes
    /// nothing a difference can see; it is here so jitter has room to sit.
    const LATENCY: f64 = 0.05;

    /// The receiving client, for the peer probe.
    #[derive(Clone, Copy)]
    struct Receiver {
        name: &'static str,
        /// Its render rate, Hz.
        render_hz: f64,
        /// Every packet's extra delay, drawn uniformly from `0..jitter`
        /// seconds on a fixed seed, delivered in order - a packet never
        /// overtakes the one sent before it, so jitter arrives as the bursts
        /// and gaps the playout was built to absorb.
        jitter: f64,
        /// One render frame at [`HITCH_AT`] that lasts this long, seconds.
        hitch: Option<f64>,
    }

    const CLEAN_60: Receiver = Receiver {
        name: "60 Hz, clean network",
        render_hz: 60.0,
        jitter: 0.0,
        hitch: None,
    };

    /// What a peer probe run read in its steady window.
    struct PeerRun {
        /// The walk the sender's controller asked for, m/s.
        walk: f32,
        /// The peer body's eased pace, as a Froude number, lowest and highest.
        froude: (f32, f32),
        /// Frames the peer's driver called a run, and how many times it went
        /// from walking to running.
        running: usize,
        flips: usize,
        frames: usize,
        /// The highest planar speed the fill handed the peer's driver, m/s.
        handed: f32,
        /// The same two figures for the sender's own body, the control: its
        /// velocity is avian's, not a difference.
        local_froude: f32,
        local_running: usize,
    }

    /// Walks the sender (the real controller, `W` held after the stand) and
    /// plays its broadcasts out on a remote peer's body the way the app does:
    /// one transform per fixed step, pushed into the app's own
    /// [`TransformBuffer`] under the app's own smoother config
    /// ([`crate::network::SmootherConfigRes::from_fixed_timestep`]) as they
    /// arrive at the receiver's frames, evaluated at the frame's time, written
    /// to a bare chassis with no `LinearVelocity`, and handed to the real fill
    /// and driver through [`drive_frame`].
    ///
    /// **The fill sees LAST frame's playout, as in the app**: the smoother
    /// writes a peer's `Transform` in `Update`, a bare transform reaches
    /// `GlobalTransform` only at `PostUpdate`'s propagation, and the fill
    /// reads `GlobalTransform`. So this writes the peer's `GlobalTransform`
    /// one frame behind its `Transform` -
    /// `rigged::tests::a_peers_speed_is_its_travel_over_the_frame_the_travel_took`
    /// pins that premise through Bevy's real schedule.
    fn walked_as_a_peer(body: &EngineAvatarRecord, receiver: Receiver) -> PeerRun {
        let record = AvatarRecord::wearing("3jzfcijpj2z2a");
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("the harness record is a humanoid");
        };
        let offset = params.total_height() * 0.5;
        let mut app = walk_app(record);
        let local = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::default(),
                // The pose the walk reads (#1548), as avian keeps it.
                Position::default(),
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();
        // A remote peer's chassis is a bare transform, so the fill differences
        // its position rather than reading a velocity.
        let peer = app
            .world_mut()
            .spawn((Transform::default(), GlobalTransform::default()))
            .id();
        let local_root =
            install_instrument_body(&mut app, local, offset, body, DriverConfig::default());
        let peer_root =
            install_instrument_body(&mut app, peer, offset, body, DriverConfig::default());
        let rig = app
            .world()
            .get::<BuiltBody>(peer_root)
            .expect("the body landed")
            .avatar
            .rig
            .clone();

        let smoothing = crate::network::SmootherConfigRes::from_fixed_timestep(1.0 / HZ).0;
        let mut buffer = TransformBuffer::default();
        let mut in_flight = std::collections::VecDeque::new();
        let mut arrived = 0.0f64;
        let mut noise = 0x9E37_79B9_7F4A_7C15u64;
        let mut shown = Transform::default();
        let (mut now, mut ticks, mut hitched) = (0.0f64, 0u64, false);
        let mut run = PeerRun {
            walk: derived_walk_speed(&rig),
            froude: (f32::MAX, f32::MIN),
            running: 0,
            flips: 0,
            frames: 0,
            handed: 0.0,
            local_froude: f32::MIN,
            local_running: 0,
        };
        let mut was_running = false;
        while now < PEER_SECS {
            let delta = match receiver.hitch {
                Some(long) if !hitched && now >= HITCH_AT => {
                    hitched = true;
                    long
                }
                _ => 1.0 / receiver.render_hz,
            };
            now += delta;
            // The sender's fixed steps due by this frame, each broadcasting
            // its chassis transform (`broadcast_local_state`).
            while (ticks + 1) as f64 / HZ <= now {
                ticks += 1;
                let stepped = ticks as f64 / HZ;
                {
                    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                    if stepped >= f64::from(STAND_SECS) {
                        input.press(W);
                    } else {
                        input.release(W);
                    }
                }
                app.world_mut()
                    .resource_mut::<Time<Fixed>>()
                    .advance_by(Duration::from_secs_f64(1.0 / HZ));
                app.world_mut()
                    .run_system_once(apply_humanoid_walk)
                    .expect("the walk controller runs");
                let velocity = app
                    .world()
                    .get::<LinearVelocity>(local)
                    .expect("the chassis has a velocity")
                    .0;
                let placed = {
                    let mut transform = app
                        .world_mut()
                        .get_mut::<Transform>(local)
                        .expect("the chassis has a transform");
                    transform.translation += velocity / HZ as f32;
                    *transform
                };
                *app.world_mut()
                    .get_mut::<GlobalTransform>(local)
                    .expect("the chassis has a global transform") = GlobalTransform::from(placed);
                app.world_mut()
                    .get_mut::<Position>(local)
                    .expect("the chassis has a position")
                    .0 = placed.translation;
                // It leaves with the sender's frame, arrives after the
                // latency and its jitter, and never overtakes its predecessor.
                noise ^= noise << 13;
                noise ^= noise >> 7;
                noise ^= noise << 17;
                let extra = receiver.jitter * (noise >> 11) as f64 / (1u64 << 53) as f64;
                let departs = (stepped * SENDER_HZ).ceil() / SENDER_HZ;
                arrived = arrived.max(departs + LATENCY + extra);
                in_flight.push_back((arrived, placed.translation, placed.rotation));
            }
            // `handle_incoming_messages`, then `smooth_remote_transforms`.
            while in_flight.front().is_some_and(|&(at, ..)| at <= now) {
                let (_, position, rotation) = in_flight.pop_front().expect("checked");
                buffer.push_sample(position, rotation, now, &smoothing);
            }
            let before = shown;
            if let Some((position, rotation)) = buffer.smoothed_at(now, &smoothing) {
                shown = Transform::from_translation(position).with_rotation(rotation);
            }
            *app.world_mut()
                .get_mut::<Transform>(peer)
                .expect("the peer has a transform") = shown;
            *app.world_mut()
                .get_mut::<GlobalTransform>(peer)
                .expect("the peer has a global transform") = GlobalTransform::from(before);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f64(delta));
            drive_frame(&mut app);

            if now < STEADY_FROM {
                continue;
            }
            let speed_of = |root: Entity| {
                app.world()
                    .get::<AvatarDriver>(root)
                    .expect("a driver")
                    .speed()
            };
            let paced = speed_of(peer_root);
            let froude = paced.map_or(0.0, |speed| speed.froude());
            let running = paced.is_some_and(|speed| speed.is_running());
            run.froude = (run.froude.0.min(froude), run.froude.1.max(froude));
            run.running += usize::from(running);
            run.flips += usize::from(running && !was_running);
            was_running = running;
            run.frames += 1;
            let handed = app
                .world()
                .get::<Drive>(peer_root)
                .expect("the peer carries a drive")
                .velocity;
            run.handed = run.handed.max(Vec2::new(handed.x, handed.z).length());
            let local = speed_of(local_root);
            run.local_froude = run
                .local_froude
                .max(local.map_or(0.0, |speed| speed.froude()));
            run.local_running += usize::from(local.is_some_and(|speed| speed.is_running()));
        }
        run
    }

    /// Whether a remote peer walking at the derived walk can read as a run
    /// (#1323, the owner's condition on WALK_FROUDE 0.49).
    ///
    /// The walk sits about 1% in speed under the engine's walk-run transition
    /// (Froude 0.5), which has no hysteresis. A local body's velocity is
    /// avian's; a PEER's is differenced from its played-out transform, and the
    /// driver's 0.3 s eased pace is the only filter between that difference
    /// and `Speed::is_running`. This walks a sender through the real
    /// controller on the default body and plays it out on a peer body the way
    /// the app does (see [`walked_as_a_peer`]), under the receiving
    /// conditions the playout itself defines: its render rates, the bursts and
    /// gaps it was built to absorb (in-order jitter up to its whole 0.1 s
    /// render delay), the sender's frame-grouped departures, and the frame
    /// times a client actually has - one dropped vsync frame, and the two
    /// main-thread stalls this app documents for a wasm avatar build
    /// (`rigged` module: 68 ms draft, 277 ms full atlas). Then a sweep of one
    /// long frame, to find where the flip begins.
    ///
    /// Measured 2026-09-10 (eased pace, Froude; the playout is exact: 0.4900
    /// at 60 and 144 Hz with jitter up to the whole render delay). While the
    /// fill divided a peer's displacement by THIS frame's delta, one long
    /// frame at 60 Hz read, at WALK_FROUDE 0.43 | 0.49:
    ///
    /// ```text
    ///   33.3 ms (a dropped vsync frame)  0.4347 | 0.4954
    ///   50 ms                            0.4410 | 0.5026  (a run, 3 frames)
    ///   68 ms (a wasm draft build)       0.4492 | 0.5119  (a run, 3 frames)
    ///   100 ms and longer                idle one frame, then Froude 16-22, at both
    /// ```
    ///
    /// The carrier was that lag, not the playout: a diagnostic handing the
    /// fill this frame's playout never crossed 0.4940. Divided by the delta
    /// the displacement was travelled over (`rigged::RiggedTrail`, #1323),
    /// at 0.49 every arm reads 0 flips - 33.3 ms 0.4920, 50 ms 0.4932, 68 ms
    /// 0.4927, 100 ms 0.4908, 277 ms 0.4900.
    ///
    /// Asserts nothing: `rigged::tests::a_peers_speed_is_its_travel_over_the_
    /// frame_the_travel_took` is the guard; this is the measurement the owner
    /// shipped the walk on.
    #[test]
    #[ignore = "probe for #1323: can a walking peer read as a run"]
    fn probe_a_walking_peer_against_the_walk_run_transition() {
        let body = EngineAvatarRecord::default();
        let mut receivers = vec![
            CLEAN_60,
            Receiver {
                name: "144 Hz, clean network",
                render_hz: 144.0,
                ..CLEAN_60
            },
            Receiver {
                name: "60 Hz, in-order jitter 0..25 ms",
                jitter: 0.025,
                ..CLEAN_60
            },
            Receiver {
                name: "60 Hz, in-order jitter 0..100 ms (the whole render delay)",
                jitter: 0.1,
                ..CLEAN_60
            },
            Receiver {
                name: "144 Hz, in-order jitter 0..100 ms",
                render_hz: 144.0,
                jitter: 0.1,
                ..CLEAN_60
            },
            Receiver {
                name: "60 Hz, one dropped frame (33.3 ms)",
                hitch: Some(2.0 / 60.0),
                ..CLEAN_60
            },
            Receiver {
                name: "60 Hz, a 68 ms stall (wasm draft build)",
                hitch: Some(0.068),
                ..CLEAN_60
            },
            Receiver {
                name: "60 Hz, a 277 ms stall (wasm full build)",
                hitch: Some(0.277),
                ..CLEAN_60
            },
        ];
        for millis in [
            20.0, 25.0, 33.3, 40.0, 50.0, 68.0, 100.0, 150.0, 200.0, 277.0,
        ] {
            receivers.push(Receiver {
                name: "sweep: one long frame at 60 Hz",
                hitch: Some(millis / 1000.0),
                ..CLEAN_60
            });
        }
        println!("WALK_FROUDE {WALK_FROUDE}; the walk-run transition is Froude 0.5");
        for receiver in receivers {
            let run = walked_as_a_peer(&body, receiver);
            println!(
                "PEER {}{}: walk {:.3} m/s; peer eased Froude {:.4}..{:.4}; running {}/{} frames, \
                 {} flips; fill handed up to {:.2} m/s | local control: Froude max {:.4}, running {}",
                receiver.name,
                receiver
                    .hitch
                    .map_or_else(String::new, |long| format!(" [{:.1} ms]", long * 1000.0)),
                run.walk,
                run.froude.0,
                run.froude.1,
                run.running,
                run.frames,
                run.flips,
                run.handed,
                run.local_froude,
                run.local_running,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Swimming at the surface (#1324)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod surface {
    use std::time::Duration;

    use super::turning::{HZ, install_instrument_body, walk_app};
    use super::*;
    use crate::pds::AvatarRecord;
    use crate::pds::avatar::wardrobe::stop_test_body;
    use crate::player::rigged::drive_frame;
    use crate::water::{WaterPlane, WaterSurfaces};
    use bevy::ecs::system::RunSystemOnce;
    use bevy_symbios_avatar::{AvatarBody as BuiltBody, AvatarDriver, AvatarPose, Drive};
    use symbios_avatar::Zone;
    use symbios_avatar::anim::driver::{DriverConfig, Source};

    /// Where the water's surface is, and how long every script runs.
    const SURFACE: f32 = 0.0;
    const SCRIPT_SECS: f32 = 6.0;
    /// Avian's default gravity, which the app keeps.
    const GRAVITY: f32 = 9.81;

    /// One swimming script: the keys held throughout, the camera's pitch
    /// below the horizon (the app's orbit camera defaults to 0.4 rad), and
    /// how far under the surface the top of the capsule starts.
    struct Script {
        name: &'static str,
        keys: &'static [KeyCode],
        pitch: f32,
        under: f32,
    }

    const W: KeyCode = KeyCode::KeyW;
    const SPACE: KeyCode = KeyCode::Space;

    const SCRIPTS: [Script; 7] = [
        Script {
            name: "W, default camera (dives: the control)",
            keys: &[W],
            pitch: 0.4,
            under: 0.5,
        },
        Script {
            name: "W+Space, default camera (along the surface)",
            keys: &[W, SPACE],
            pitch: 0.4,
            under: 0.5,
        },
        Script {
            name: "W+Space, level camera",
            keys: &[W, SPACE],
            pitch: 0.0,
            under: 0.5,
        },
        Script {
            name: "Space alone (treading up)",
            keys: &[SPACE],
            pitch: 0.4,
            under: 0.5,
        },
        // From the float line: a capsule top 0.36 m out of the water is where
        // a swimmer who surfaced rides (`SWIM_FLOAT` on this 1.8 m capsule).
        Script {
            name: "W from the surface, default camera",
            keys: &[W],
            pitch: 0.4,
            under: -0.36,
        },
        Script {
            name: "no keys, from the surface",
            keys: &[],
            pitch: 0.4,
            under: -0.36,
        },
        Script {
            name: "W from the surface, camera 0.8 rad down (a dive)",
            keys: &[W],
            pitch: 0.8,
            under: -0.36,
        },
    ];

    /// What one fixed step left behind.
    struct Step {
        t: f32,
        /// The controller's own classification this step
        /// ([`HumanoidWater`]).
        state: WaterState,
        /// What the fill told the driver.
        swimming: bool,
        source: Source,
        /// The capsule's top - the classifier's "head" - against the surface.
        top: f32,
        /// The drawn crown and pelvis against the surface.
        crown: f32,
        pelvis: f32,
    }

    /// Swims `script` through the real controller and the real rigged body.
    ///
    /// Keys against [`apply_humanoid_walk`], a camera the controller reads its
    /// swim direction off, one flat pond with no floor, and then the fill and
    /// the upstream driver through [`drive_frame`]. **The re-derived lines are
    /// avian's integration** - gravity, the record's linear damping, then the
    /// position - because avian is not in this app: the controller assigns the
    /// velocity and physics only integrates it, in that order, on open water.
    fn swum(script: &Script) -> Vec<Step> {
        let record = AvatarRecord::wearing("3jzfcijpj2z2a");
        let LocomotionConfig::Humanoid(params) = &record.locomotion else {
            panic!("the harness record is a humanoid");
        };
        let (height, damping) = (params.total_height(), params.linear_damping.0);
        let mut app = walk_app(record);
        app.insert_resource(WaterSurfaces {
            planes: vec![WaterPlane {
                world_from_local: Transform::from_xyz(0.0, SURFACE, 0.0),
                local_half_extents: Vec2::splat(1_000.0),
                flow_strength: 0.0,
                owner: WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            }],
            ..Default::default()
        });
        let camera = Transform::from_rotation(Quat::from_rotation_x(-script.pitch));
        app.world_mut().spawn((
            Camera3d::default(),
            crate::camera::WorldCamera,
            GlobalTransform::from(camera),
        ));
        let start = Transform::from_xyz(0.0, SURFACE - script.under - height * 0.5, 0.0);
        let chassis = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::default(),
                // The pose the walk reads (#1548), as avian keeps it.
                Position(start.translation),
                start,
                GlobalTransform::from(start),
            ))
            .id();
        let root = install_instrument_body(
            &mut app,
            chassis,
            height * 0.5,
            &stop_test_body(),
            DriverConfig::default(),
        );
        let rig = app
            .world()
            .get::<BuiltBody>(root)
            .expect("the body landed")
            .avatar
            .rig
            .clone();
        let pelvis = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root joint");
        let crown = *rig
            .in_zone(Zone::Head)
            .iter()
            .max_by(|a, b| {
                rig.joints[**a]
                    .position
                    .y
                    .total_cmp(&rig.joints[**b].position.y)
            })
            .expect("a head");
        let dt = Duration::from_secs_f64(1.0 / HZ);
        let frames = (SCRIPT_SECS * HZ as f32).round() as usize;
        {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for &key in script.keys {
                input.press(key);
            }
        }
        (0..frames)
            .map(|frame| {
                app.world_mut().resource_mut::<Time<Fixed>>().advance_by(dt);
                app.world_mut()
                    .run_system_once(apply_humanoid_walk)
                    .expect("the walk controller runs");
                // Avian's step, the re-derived lines: gravity into the
                // velocity, the body's linear damping, then the position.
                let secs = dt.as_secs_f32();
                let velocity = {
                    let mut velocity = app
                        .world_mut()
                        .get_mut::<LinearVelocity>(chassis)
                        .expect("the chassis has a velocity");
                    velocity.0.y -= GRAVITY * secs;
                    velocity.0 *= 1.0 / (1.0 + damping * secs);
                    velocity.0
                };
                let placed = {
                    let mut transform = app
                        .world_mut()
                        .get_mut::<Transform>(chassis)
                        .expect("the chassis has a transform");
                    transform.translation += velocity * secs;
                    *transform
                };
                *app.world_mut()
                    .get_mut::<GlobalTransform>(chassis)
                    .expect("the chassis has a global transform") = GlobalTransform::from(placed);
                app.world_mut()
                    .get_mut::<Position>(chassis)
                    .expect("the chassis has a position")
                    .0 = placed.translation;
                app.world_mut().resource_mut::<Time>().advance_by(dt);
                drive_frame(&mut app);

                let posed = app
                    .world()
                    .get::<AvatarPose>(root)
                    .expect("a pose")
                    .0
                    .forward(&rig);
                // The root as it hangs NOW: the fill raises it for a swimmer
                // afloat at the surface.
                let hung = *app.world().get::<Transform>(root).expect("the root hangs");
                let rendered = GlobalTransform::from(placed) * GlobalTransform::from(hung);
                let y = placed.translation.y;
                Step {
                    t: (frame + 1) as f32 / HZ as f32,
                    state: app
                        .world()
                        .get::<HumanoidWater>(chassis)
                        .expect("a humanoid chassis carries its water memory")
                        .0,
                    swimming: app.world().get::<Drive>(root).expect("a drive").swimming,
                    source: app
                        .world()
                        .get::<AvatarDriver>(root)
                        .expect("a driver")
                        .source(),
                    top: y + height * 0.5 - SURFACE,
                    crown: rendered.transform_point(posed.positions[crown]).y - SURFACE,
                    pelvis: rendered.transform_point(posed.positions[pelvis]).y - SURFACE,
                }
            })
            .collect()
    }

    fn label(state: WaterState) -> &'static str {
        match state {
            WaterState::Dry => "dry",
            WaterState::Wading { .. } => "wade",
            WaterState::Swimming { .. } => "swim",
        }
    }

    /// Swimming at the surface holds, as the owner agreed it by eye (#1324):
    /// treading up from under water and crawling along the surface both stay
    /// a swim on every frame with the capsule riding steady at its float line
    /// and the drawn crown at the waterline (the fill's `SURFACE_CROWN`, the
    /// crawl lifted to it with its hips at the surface), and a steep look down
    /// still dives.
    ///
    /// Before the fix, over the same window: 84 state flips and 84 drawn flips
    /// treading up (21 a second), the swim drawn on 109 frames of 256, the
    /// capsule top jittering about the waterline and the crown 0.3 m under it;
    /// plain W from the surface under the default camera dived. Agreed: 0
    /// flips, 256 of 256, top +0.360 m, crown +0.100 treading and +0.08..+0.12
    /// crawling, the crawl's hips −0.09..−0.12.
    #[test]
    fn a_swimmer_rides_the_surface_without_flickering() {
        let crown = crate::player::rigged::SURFACE_CROWN;
        for (index, crawls) in [(3, false), (4, true)] {
            let script = &SCRIPTS[index];
            let steps = swum(script);
            let window: Vec<&Step> = steps.iter().filter(|step| step.t > 2.0).collect();
            let flips = window
                .windows(2)
                .filter(|pair| {
                    matches!(pair[0].state, WaterState::Swimming { .. })
                        != matches!(pair[1].state, WaterState::Swimming { .. })
                        || pair[0].source != pair[1].source
                })
                .count();
            let drawn_swimming = window
                .iter()
                .filter(|step| step.source == Source::Swim)
                .count();
            let (low, high) = window.iter().fold((f32::MAX, f32::MIN), |(lo, hi), step| {
                (lo.min(step.top), hi.max(step.top))
            });
            let worst_crown = window
                .iter()
                .map(|step| (step.crown - crown).abs())
                .fold(0.0f32, f32::max);
            let hips = window
                .iter()
                .map(|step| step.pelvis)
                .fold(f32::MAX, f32::min);
            println!(
                "{}: {flips} flips, swim drawn {drawn_swimming}/{}, top {low:+.3}..{high:+.3} m, \
                 crown off the waterline mark by up to {worst_crown:.3} m, hips down to {hips:+.3} m",
                script.name,
                window.len()
            );
            assert_eq!(flips, 0, "{}: the swim flickered", script.name);
            assert_eq!(
                drawn_swimming,
                window.len(),
                "{}: drawn out of the swim",
                script.name
            );
            assert!(
                low > 0.0 && high - low < 0.01,
                "{}: not riding the surface",
                script.name
            );
            assert!(
                worst_crown < 0.05,
                "{}: the crown left the waterline",
                script.name
            );
            if crawls {
                assert!(
                    hips > -0.3,
                    "{}: the crawl is drawn under the water",
                    script.name
                );
            }
        }
        let dive = swum(&SCRIPTS[6]);
        let last = dive.last().expect("a dive").top;
        assert!(
            last < -2.0,
            "a steep look down did not dive: capsule top at {last:+.2} m"
        );
    }

    /// What swimming at the surface does (#1324): the owner's report is that
    /// swimming forward near the surface, with the head above water, toggles
    /// rapidly between the swim and an upright motion, so the swim only reads
    /// under water. Prints, per script, every change of the controller's
    /// water state and of the motion the driver drew, then a summary over the
    /// last four seconds: how many times each flipped, the share of frames
    /// drawn swimming, and where the capsule top, the drawn crown and the
    /// drawn pelvis sat against the surface.
    ///
    /// Asserts nothing: an instrument, and the owner's eye is the verdict.
    #[test]
    #[ignore = "probe for #1324: prints what swimming at the surface does"]
    fn probe_swimming_at_the_surface() {
        for script in &SCRIPTS {
            let steps = swum(script);
            println!("=== {} ===", script.name);
            let mut last: Option<(&str, bool, Source)> = None;
            for step in &steps {
                let now = (label(step.state), step.swimming, step.source);
                if last != Some(now) {
                    println!(
                        "  {:5.3} s  state {:4}  fill swimming {:5}  drawn {:?}  top {:+.3} crown \
                         {:+.3} pelvis {:+.3} m",
                        step.t, now.0, now.1, now.2, step.top, step.crown, step.pelvis
                    );
                    last = Some(now);
                }
            }
            let window: Vec<&Step> = steps.iter().filter(|step| step.t > 2.0).collect();
            let flips = |key: &dyn Fn(&Step) -> bool| {
                window
                    .windows(2)
                    .filter(|pair| key(pair[0]) != key(pair[1]))
                    .count()
            };
            let range = |value: &dyn Fn(&Step) -> f32| {
                window
                    .iter()
                    .map(|step| value(step))
                    .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let (top, crown, pelvis) = (
                range(&|step| step.top),
                range(&|step| step.crown),
                range(&|step| step.pelvis),
            );
            println!(
                "SUMMARY {} (t 2..6 s): state flips {}, drawn flips {}, drawn Swim {}/{} frames; \
                 top {:+.3}..{:+.3}, crown {:+.3}..{:+.3}, pelvis {:+.3}..{:+.3} m",
                script.name,
                flips(&|step| matches!(step.state, WaterState::Swimming { .. })),
                flips(&|step| step.source == Source::Swim),
                window
                    .iter()
                    .filter(|step| step.source == Source::Swim)
                    .count(),
                window.len(),
                top.0,
                top.1,
                crown.0,
                crown.1,
                pelvis.0,
                pelvis.1,
            );
        }
    }
}

#[cfg(test)]
mod feet_on_the_ground_tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    /// #1544: a body standing exactly on one of the terrain's grid lines, or
    /// on one of its samples, has ground under its feet. The terrain is the
    /// shipped map's - 512 samples 2 m apart, a 1022 m span, its lines on odd
    /// whole metres - and on it a ray dropped straight down from a point
    /// exactly on a line missed the ground: so must some of the old ray's
    /// here, or the test would not show it.
    #[test]
    fn a_body_on_a_grid_line_has_ground_under_its_feet() {
        use crate::config::terrain::{CELL_SCALE, GRID_SIZE};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(crate::player::GamePhysics);
        let mut heightmap = bevy_symbios_ground::HeightMap::new(GRID_SIZE, GRID_SIZE, CELL_SCALE);
        for z in 0..GRID_SIZE {
            for x in 0..GRID_SIZE {
                // A gentle roll, as the land has: no cell is flat.
                heightmap.set(x, z, ((x as f32) * 0.37).sin() + ((z as f32) * 0.23).cos());
            }
        }
        app.world_mut().spawn((
            RigidBody::Static,
            bevy_symbios_ground::build_heightfield_collider(&heightmap),
            Transform::IDENTITY,
        ));
        app.finish();
        app.cleanup();
        // One physics step puts the terrain in the collider trees.
        let world = app.world_mut();
        world
            .resource_mut::<Time<Fixed>>()
            .advance_by(std::time::Duration::from_secs_f64(1.0 / 64.0));
        let fixed = *world.resource::<Time<Fixed>>();
        *world.resource_mut::<Time>() = fixed.as_generic();
        world.run_schedule(FixedPostUpdate);

        let half = (GRID_SIZE - 1) as f32 * CELL_SCALE * 0.5;
        // The ground at a point on a line of samples running along Z, x on a
        // sample: along a cell's edge it runs straight from sample to sample.
        let ground_at = |x: f32, z: f32| {
            let ix = ((x + half) / CELL_SCALE).round() as usize;
            let gz = (z + half) / CELL_SCALE;
            let iz = (gz.floor() as usize).min(GRID_SIZE - 2);
            let along = gz - iz as f32;
            heightmap.get(ix, iz) * (1.0 - along) + heightmap.get(ix, iz + 1) * along
        };
        let total_height = 1.8;
        let (mut points, mut missed_by_a_ray) = (0, 0);
        for i in -60..60 {
            for (x, z) in [
                // On a grid line along Z, between samples.
                (
                    -511.0 + CELL_SCALE * (200 + i) as f32,
                    0.5 + i as f32 * 0.37,
                ),
                // On a sample.
                (
                    -511.0 + CELL_SCALE * (260 + i) as f32,
                    -511.0 + CELL_SCALE * (240 - i) as f32,
                ),
            ] {
                let feet = ground_at(x, z);
                let chassis = Vec3::new(x, feet + total_height * 0.5 + 0.02, z);
                let (grounded, ray) = app
                    .world_mut()
                    .run_system_once(move |spatial: SpatialQuery| {
                        let filter = SpatialQueryFilter::default();
                        (
                            feet_on_the_ground(&spatial, chassis, total_height, &filter),
                            spatial
                                .cast_ray(
                                    chassis + Vec3::Y * 0.05,
                                    Dir3::NEG_Y,
                                    total_height * 0.5 + 0.1,
                                    true,
                                    &filter,
                                )
                                .is_some(),
                        )
                    })
                    .expect("the query runs");
                points += 1;
                assert!(grounded, "no ground under feet at ({x}, {z})");
                if !ray {
                    missed_by_a_ray += 1;
                }
            }
        }
        assert!(
            missed_by_a_ray > 0,
            "the premise: a straight-down ray missed none of the {points} points"
        );
    }
}

// ---------------------------------------------------------------------------
// In first person the body faces where the eyes look (#1746)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod first_person_facing {
    use super::*;
    use crate::pds::AvatarRecord;
    use crate::water::WaterSurfaces;
    use bevy::ecs::system::RunSystemOnce;

    /// The fixed step the drive systems run at.
    const HZ: f64 = 64.0;

    /// The walk controller's app with a standing chassis, the camera looking a
    /// quarter turn left of where the chassis starts facing - along world
    /// `-X` - and the eyes `looking` or not. The app and the chassis.
    fn standing(looking: bool) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<avian3d::collider_tree::ColliderTrees>();
        app.init_resource::<JumpQueued>();
        app.init_resource::<crate::player::RigHold>();
        app.insert_resource(WaterSurfaces {
            planes: Vec::new(),
            ..Default::default()
        });
        app.insert_resource(LiveAvatarRecord(AvatarRecord::wearing("3jzfcijpj2z2a")));
        app.insert_resource(Time::<Fixed>::from_hz(HZ));
        if looking {
            app.insert_resource(crate::camera::FirstPerson::looking());
        }
        let camera = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        app.world_mut().spawn((
            Camera3d::default(),
            crate::camera::WorldCamera,
            GlobalTransform::from(camera),
        ));
        let chassis = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::default(),
                // The pose the walk reads (#1548), as avian keeps it.
                Position::default(),
                Transform::default(),
                GlobalTransform::default(),
            ))
            .id();
        (app, chassis)
    }

    /// `steps` fixed steps of the walk controller.
    fn step(app: &mut App, steps: usize) {
        for _ in 0..steps {
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .advance_by(std::time::Duration::from_secs_f64(1.0 / HZ));
            app.world_mut()
                .run_system_once(apply_humanoid_walk)
                .expect("the walk controller runs");
        }
    }

    /// The chassis' forward and velocity after two seconds with `keys` held,
    /// from [`standing`].
    fn walked(looking: bool, keys: &[KeyCode]) -> (Vec3, Vec3) {
        let (mut app, chassis) = standing(looking);
        {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for &key in keys {
                input.press(key);
            }
        }
        step(&mut app, (2.0 * HZ) as usize);
        let forward = app
            .world()
            .get::<Transform>(chassis)
            .expect("a chassis")
            .forward()
            .as_vec3();
        let velocity = app
            .world()
            .get::<LinearVelocity>(chassis)
            .expect("a velocity")
            .0;
        (forward, velocity)
    }

    /// **A body facing where the eyes look is left alone once it does**
    /// (#1746): in first person the walk aims the body every step, standing
    /// or not, and writing a rotation it already has marked the whole body
    /// changed every step for as long as the player stood looking.
    #[test]
    fn a_settled_facing_is_not_written_again() {
        let (mut app, chassis) = standing(true);
        step(&mut app, (2.0 * HZ) as usize);
        let settled = app
            .world()
            .entity(chassis)
            .get_ref::<Transform>()
            .expect("a chassis")
            .last_changed();
        step(&mut app, 8);
        assert_eq!(
            app.world()
                .entity(chassis)
                .get_ref::<Transform>()
                .expect("a chassis")
                .last_changed(),
            settled,
            "a body already facing the eyes' way was written again"
        );
    }

    /// **In the eyes a walker faces where it looks** (#1746): standing, it
    /// turns to the eyes' way; S backs it away, and A and D step it to its
    /// left and to its right - each the other's mirror - without turning it
    /// round. Out of the eyes S turns it round to walk the other way, as it
    /// always has.
    #[test]
    fn in_the_eyes_a_walker_faces_where_it_looks() {
        let look = Vec3::NEG_X;
        let (facing, _) = walked(true, &[]);
        assert!(
            (facing - look).length() < 0.02,
            "standing, it faces {facing}"
        );
        for (key, way) in [
            (KeyCode::KeyS, Vec3::X),
            (KeyCode::KeyA, Vec3::Z),
            (KeyCode::KeyD, Vec3::NEG_Z),
        ] {
            let (facing, velocity) = walked(true, &[key]);
            assert!(
                (facing - look).length() < 0.02,
                "{key:?} turned it to {facing}"
            );
            assert!(
                velocity.normalize_or_zero().dot(way) > 0.99,
                "{key:?} moved it along {velocity}"
            );
        }
        let (facing, velocity) = walked(false, &[KeyCode::KeyS]);
        assert!(
            facing.dot(velocity.normalize_or_zero()) > 0.99,
            "out of the eyes it faces its travel: {facing} against {velocity}"
        );
    }

    /// On its way to a seat it is not turned to where the eyes look (#2160): it could
    /// not turn its back to a bench it looks at. A key that moves it has it turn again.
    #[test]
    fn on_the_way_to_a_seat_the_eyes_do_not_turn_it() {
        let (mut app, chassis) = standing(true);
        let mut to_seat = crate::player::sitting::SitDown::default();
        to_seat.ask(crate::life::seats::Place {
            at: Vec3::ZERO,
            looks: Vec2::NEG_Y,
            before: Vec2::ZERO,
            lies: None,
            in_a_row: false,
        });
        app.insert_resource(to_seat);
        let facing = |app: &App| {
            let at = app.world().get::<Transform>(chassis).unwrap();
            at.forward().as_vec3()
        };
        step(&mut app, HZ as usize);
        assert_eq!(facing(&app), Vec3::NEG_Z, "turned to where the eyes look");
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        step(&mut app, (2.0 * HZ) as usize);
        assert!((facing(&app) - Vec3::NEG_X).length() < 0.02);
    }
}

// ---------------------------------------------------------------------------
// A beast on foot, lying along its capsule (#1802)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod beast_on_foot {
    use super::*;
    use crate::pds::avatar::locomotion::Beast;
    use crate::pds::avatar::locomotion::default_beast;
    use crate::pds::{AvatarRecord, HumanoidParams};
    use crate::player::sim::WalkBench;
    use crate::vehicles::beast_record;
    use crate::water::WaterPlane;
    use symbios_avatar::plan::Zone;

    const FAMILIES: [Beast; 9] = Beast::ALL;

    fn params(record: &AvatarRecord) -> &HumanoidParams {
        match &record.locomotion {
            LocomotionConfig::Humanoid(p) => p,
            other => panic!("not on foot: {other:?}"),
        }
    }

    /// The two ends of a lying capsule's segment, in the world.
    fn ends(bench: &WalkBench, p: &HumanoidParams) -> [Vec3; 2] {
        let half = Vec3::Z * (p.capsule_length.0 * 0.5);
        let (at, turned) = (bench.position(), bench.rotation());
        let middle = at + turned * (Vec3::NEG_Z * p.capsule_ahead());
        [middle + turned * half, middle - turned * half]
    }

    /// The yaw a body faces, as the walk counts it.
    fn yaw(rotation: Quat) -> f32 {
        let forward = rotation * Vec3::NEG_Z;
        (-forward.x).atan2(-forward.z)
    }

    /// **A beast stands on its feet** (#1802): set down and settled, its
    /// collider - lying, so longer than it is tall or wide - rests on the
    /// floor, and the rig hung under it, at rest, has every foot on the
    /// floor: the lowest point of each, its joint's reach under it, within
    /// 15 mm under the floor and 5 mm over it (the engine's own rest pose
    /// presses a paw 5 to 13 mm into its ground). A lying capsule is hung its
    /// radius under its middle; hung by a person's rule, half its length and
    /// both ends, the dog's feet stood 0.26 m in the floor and the horse's
    /// 0.70 m. And the collider is under the body: its ends at the girdles,
    /// over the feet, which the capsule spans from the hind pair to the fore.
    #[test]
    fn a_beast_stands_on_its_feet() {
        for family in FAMILIES {
            let record = beast_record(family);
            let p = params(&record).clone();
            let bench = WalkBench::standing(&record, 0.0, 0.0);
            let bounds = bench
                .collider()
                .aabb(bench.position(), bench.rotation(), 0.0);
            let size = bounds.max - bounds.min;
            assert!(
                size.z > size.y * 1.5 && size.z > size.x * 1.5,
                "a {family:?}'s collider is {size:.3?}: not lying along it"
            );
            assert!(
                bounds.min.y.abs() < 0.005,
                "a {family:?}'s collider rests {:+.1} mm off the floor",
                bounds.min.y * 1000.0
            );
            // The rig as the game hangs it: the root under the chassis, by
            // the record's offset, turned to face the chassis' -Z.
            let rig = symbios_avatar::Rig::from_skeleton(&default_beast(family).skeleton())
                .expect("a beast rigs");
            let hang = Transform::from_translation(bench.position())
                .with_rotation(bench.rotation())
                * crate::player::visuals::rigged_root_transform(
                    crate::player::visuals::rigged_root_offset(&record),
                );
            let feet: Vec<_> = rig
                .joints
                .iter()
                .filter(|joint| matches!(joint.zone, Zone::Extremity(_)) && !joint.marker)
                .collect();
            assert!(feet.len() >= 4, "a {family:?} has {} feet", feet.len());
            let mut lowest = std::collections::BTreeMap::new();
            for foot in &feet {
                let Zone::Extremity(limb) = foot.zone else {
                    unreachable!()
                };
                let at = hang.transform_point(foot.position);
                // At rest a body's skin stands on its rig's own ground: a
                // hoof reaches far lower than its joint is thick.
                let low = at.y - foot.position.y;
                let entry = lowest.entry(format!("{limb:?}")).or_insert((f32::MAX, at));
                if low < entry.0 {
                    *entry = (low, at);
                }
            }
            assert_eq!(lowest.len(), 4, "a {family:?}'s legs: {lowest:?}");
            // The capsule's segment, in the world: the girdles' span.
            let along = bench.rotation() * Vec3::NEG_Z;
            let middle = bench.position() + along * p.capsule_ahead();
            let half = p.capsule_length.0 * 0.5;
            for (limb, (low, at)) in &lowest {
                assert!(
                    (-0.015..=0.005).contains(low),
                    "a {family:?}'s {limb} foot stands {:+.1} mm off the floor",
                    low * 1000.0
                );
                // Each foot under the capsule's span, within a radius of its
                // nearer end.
                let t = (*at - middle).dot(along);
                assert!(
                    t.abs() < half + p.capsule_radius.0,
                    "a {family:?}'s {limb} foot is {t:+.3} m along from its capsule's middle, \
                     past its end {half:.3} m away"
                );
            }
        }
    }

    /// **A beast swims once the water closes over most of its back**
    /// (#1802, [`SWIM_FROM`]): its water depths are shares of its back's
    /// height over its feet, not of its lying capsule, which is only the
    /// trunk's depth tall. It starts swimming above the trunk's middle and
    /// stands again below it as a person does about their chest; its head is
    /// out of the water where it starts, and by the capsule's height it would
    /// have swum with the water under the trunk's middle.
    /// #1949: unset water's fallback depth keeps the feet of every default
    /// body floating at its surface in, with 0.3 m to spare - the person,
    /// each beast, each winged family - and the feet of a body standing in
    /// the storey under a raised pool (a 2.2 m room, a 0.1 m slab and a
    /// 0.25 m pool: 2.55 m) out.
    #[test]
    fn the_fallback_depth_holds_every_default_body_afloat() {
        use crate::pds::WaterSurface;
        use crate::pds::avatar::locomotion::{default_winged, fitted_record};
        use symbios_avatar::WingedFamily;
        let mut bodies = vec![("person".to_string(), HumanoidParams::default())];
        for family in FAMILIES {
            bodies.push((format!("{family:?}"), params(&beast_record(family)).clone()));
        }
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            let record = fitted_record(default_winged(family));
            bodies.push((format!("{family:?}"), params(&record).clone()));
        }
        for (name, p) in bodies {
            let afloat = SWIM_FLOAT * WaterColumn::of(&p).height;
            assert!(
                afloat + 0.3 <= WaterSurface::FALLBACK_DEPTH,
                "a {name} floats {afloat} m deep"
            );
        }
        const _: () = assert!(WaterSurface::FALLBACK_DEPTH < 2.2 + 0.1 + 0.25);
    }

    #[test]
    fn a_beast_swims_from_its_back_with_its_head_out() {
        let surfaces = WaterSurfaces {
            planes: vec![WaterPlane {
                world_from_local: Transform::IDENTITY,
                local_half_extents: Vec2::splat(50.0),
                flow_strength: 0.0,
                owner: WaterPlane::NO_OWNER,
                cells: None,
                depth: None,
                withheld: false,
            }],
            ..Default::default()
        };
        for family in FAMILIES {
            let record = beast_record(family);
            let p = params(&record);
            let column = WaterColumn::of(p);
            let r = p.capsule_radius.0;
            assert_eq!(
                column.drop, r,
                "a {family:?}'s feet are its collider's bottom"
            );
            assert_eq!(column.height, p.stand_height());
            // The chassis' height with `share` of the beast's height under a
            // surface at y = 0.
            let at = |share: f32| column.drop - share * column.height;
            let state =
                |share: f32, was| water_state(was, at(share), Vec2::ZERO, column, &surfaces);
            let wading = |share| matches!(state(share, false), WaterState::Wading { .. });
            assert!(wading(SWIM_FROM - 0.01), "a {family:?} swims too soon");
            assert!(!wading(SWIM_FROM + 0.01), "a {family:?} does not swim");
            assert!(matches!(
                state(SWIM_UNTIL + 0.01, true),
                WaterState::Swimming { .. }
            ));
            assert!(matches!(
                state(SWIM_UNTIL - 0.01, true),
                WaterState::Wading { .. }
            ));
            let line = SWIM_FROM * column.height;
            let middle = column.height - r;
            assert!(
                line > middle,
                "a {family:?} swims with the water at {line:.3} m, under its trunk's middle \
                 {middle:.3} m up"
            );
            let rig = symbios_avatar::Rig::from_skeleton(&default_beast(family).skeleton())
                .expect("a beast rigs");
            let chin = rig
                .joints
                .iter()
                .filter(|joint| joint.zone == Zone::Head)
                .map(|joint| joint.position.y - joint.radius)
                .fold(f32::MAX, f32::min);
            // A bear carries its head no higher than its back, and wades on
            // until its lips are wet.
            assert!(
                chin > line - 0.06,
                "a {family:?} starts swimming with the water at {line:.3} m and its head's \
                 lowest point {chin:.3} m up"
            );
            assert!(
                SWIM_FROM * p.total_height() < middle,
                "the premise: by its capsule's height a {family:?} swims under its trunk's middle"
            );
        }
    }

    /// **A beast walks, stops, turns and steps up a kerb, and never sinks**
    /// (#1802): W walks it ahead, letting go stops it, D turns it to face
    /// +X - its ends never sweeping faster than [`LONG_BODY_END_SPEED`] - and
    /// walks it up a 3 cm step; its collider's bottom stays on what it stands
    /// on within 5 mm throughout. A step this low is mounted by the capsule's
    /// round end alone; the higher ones are [`super::super::footing`]'s
    /// (#2036).
    #[test]
    fn a_beast_walks_stops_turns_and_steps_up_a_kerb() {
        const STEP: f32 = 0.03;
        for family in FAMILIES {
            let record = beast_record(family);
            let p = params(&record).clone();
            let r = p.capsule_radius.0;
            let reach = p.capsule_length.0 * 0.5 + r;
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            let mut sunk = 0.0f32;
            let mut sinks = |bench: &WalkBench, floor: f32| {
                sunk = sunk.max(floor - (bench.position().y - r));
            };

            bench.hold(&[KeyCode::KeyW]);
            for _ in 0..128 {
                bench.step();
                sinks(&bench, 0.0);
            }
            let walking = bench.velocity();
            assert!(
                walking.z < -0.5 && walking.x.abs() < 1e-3,
                "a {family:?} walks at {walking:.3?}"
            );

            bench.hold(&[]);
            bench.run(0.5);
            sinks(&bench, 0.0);
            assert!(
                bench.velocity().length() < 0.01,
                "a {family:?} has not stopped: {:.3?}",
                bench.velocity()
            );

            // The step ahead of where D walks it, 3 cm high.
            let from = bench.position();
            let kerb = from.x + reach + 1.0;
            // Long enough for a horse's three seconds at its 2.5 m/s walk.
            bench.block(
                Transform::from_xyz(kerb + 6.0, STEP * 0.5, from.z),
                Vec3::new(6.0, STEP * 0.5, 3.0),
            );
            bench.hold(&[KeyCode::KeyD]);
            let mut fastest = 0.0f32;
            for _ in 0..96 {
                bench.step();
                fastest = fastest.max(bench.angular_velocity().y.abs() * reach);
                sinks(&bench, 0.0);
            }
            let facing = yaw(bench.rotation()).to_degrees();
            assert!(
                (facing + 90.0).abs() < 1.0,
                "a {family:?} turned to {facing:.2} deg, not to face +X"
            );
            assert!(
                fastest <= LONG_BODY_END_SPEED + 1e-3,
                "a {family:?}'s ends swept round at {fastest:.2} m/s"
            );
            bench.run(3.0);
            let on = bench.position();
            assert!(
                on.x > kerb + reach && (on.y - r - STEP).abs() < 0.005,
                "a {family:?} did not step up onto the kerb at x {kerb:.2}: it is at {on:.3?}"
            );
            assert!(
                sunk < 0.005,
                "a {family:?} sank {:.1} mm into the floor",
                sunk * 1000.0
            );
        }
    }

    /// **A beast let go mid-turn does not spin on past the way it was walked**
    /// (#1820). From facing -Z, D walks it toward +X (A toward -X) for a
    /// sixteenth to a quarter of a second and is let go: it comes to rest
    /// facing somewhere between where it stood and the way it was walked,
    /// and stays there. A lying capsule spun on the ground gathers a creep
    /// from its own spin, and the walk turned it toward its velocity until
    /// that fell under 0.1 m/s: the creep kept 50-70 degrees ahead of its
    /// nose, so the turn ran on at its full rate by itself - what made the
    /// agent's `face`, which turns a body on foot in short steps, end `stuck`
    /// 60 degrees off on Catoid's tabby in live 17.
    #[test]
    fn a_beast_let_go_mid_turn_does_not_spin_on() {
        let mut failures = Vec::new();
        for family in FAMILIES {
            let record = beast_record(family);
            for (key, way) in [(KeyCode::KeyD, -90.0_f32), (KeyCode::KeyA, 90.0)] {
                for steps in [4, 8, 12, 16] {
                    let mut bench = WalkBench::standing(&record, 0.0, 0.0);
                    bench.hold(&[key]);
                    for _ in 0..steps {
                        bench.step();
                    }
                    let let_go = yaw(bench.rotation()).to_degrees();
                    bench.hold(&[]);
                    // The yaw carried on through whole turns, and how far
                    // past the way it was walked it has swung, at most.
                    let (mut turned, mut last, mut past) = (let_go, let_go, f32::MIN);
                    for _ in 0..64 {
                        bench.step();
                        let now = yaw(bench.rotation()).to_degrees();
                        turned += (now - last + 540.0).rem_euclid(360.0) - 180.0;
                        last = now;
                        past = past.max((way - turned) * -way.signum());
                    }
                    let rest = turned;
                    let spin = bench.angular_velocity().y;
                    if past > 2.0 || rest * way < 0.0 || spin.abs() > 5e-3 {
                        failures.push(format!(
                            "a {family:?} walked {key:?} {steps} steps, let go at {let_go:.1} \
                             deg, swung {past:.1} past {way} and rests at {rest:.1}, turning at \
                             {spin:.2} rad/s"
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    /// **A beast turning beside a wall stays out of it** (#1802): standing
    /// along a wall 2 cm off its flank, D turns it toward the wall and walks
    /// it into it. The physics turns a lying capsule, so the wall stops the
    /// turn; written round by its facing as a person is, its end was put
    /// into the wall and shoved back out (the dog's 119 mm into it).
    #[test]
    fn a_beast_turning_beside_a_wall_stays_out_of_it() {
        for family in FAMILIES {
            let record = beast_record(family);
            let p = params(&record).clone();
            let r = p.capsule_radius.0;
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            let face = bench.position().x + r + 0.02;
            bench.block(
                Transform::from_xyz(face + 0.1, 1.5, 0.0),
                Vec3::new(0.1, 1.5, 6.0),
            );
            bench.step();
            bench.hold(&[KeyCode::KeyD]);
            let mut deepest = f32::MIN;
            for _ in 0..192 {
                bench.step();
                let reaches = ends(&bench, &p)
                    .into_iter()
                    .map(|end| end.x + r)
                    .fold(f32::MIN, f32::max);
                deepest = deepest.max(reaches - face);
            }
            // Half a millimetre: the turn stops at the wall, which the real
            // code meets at under a tenth of one. With the yaw locked too,
            // written round instead, the dog pushed 4.6 mm in, the cat 5.9
            // and the horse 1.0.
            assert!(
                deepest < 0.0005,
                "a {family:?} turning beside a wall pushed {:.2} mm into it",
                deepest * 1000.0
            );
            assert!(
                bench.position().x < face,
                "a {family:?} went through the wall"
            );
        }
    }

    /// A beast's turn ends with the step it was set for (#1802): a step the
    /// walk is stood down for - a text field focused - leaves it still, not
    /// spinning on at the last turn's speed.
    #[test]
    fn a_beast_stood_down_mid_turn_stops_turning() {
        use bevy::ecs::system::RunSystemOnce;
        let record = beast_record(Beast::Dog);
        let mut bench = WalkBench::standing(&record, 0.0, 0.0);
        bench.hold(&[KeyCode::KeyD]);
        for _ in 0..4 {
            bench.step();
        }
        assert!(
            bench.angular_velocity().y.abs() > 1.0,
            "the fixture: it is turning"
        );
        bench
            .world_mut()
            .run_system_once(end_lying_turns)
            .expect("the end of a turn runs");
        assert_eq!(bench.angular_velocity(), Vec3::ZERO);
    }

    /// How far a rotation leans off the vertical (degrees).
    fn lean(rotation: Quat) -> f32 {
        (rotation * Vec3::Y).angle_between(Vec3::Y).to_degrees()
    }

    /// The tilt a 10.2 degree slope gives what is set down flush on it.
    fn slope_tilt() -> Quat {
        Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.0, 1.0, 0.18).normalize())
    }

    /// **A beast swapped in leaning stands level, and stays level** (#1802):
    /// a body handed over tilted - a car leaning on a slope swapped for a
    /// beast keeps its chassis' rotation - is level by the next step, facing
    /// the way it faced, and stays level standing, walking and turning. A
    /// person standing flush on a slope become a beast in place is levelled
    /// the same way. Nothing else would level it: the physics holds a lying
    /// body's pitch and roll and turns it about Y alone, and the 10.2 degree
    /// tilt stood at 10.20 degrees at rest, 10.20 after a second's walk and
    /// 9.62 after three seconds of turning.
    #[test]
    fn a_beast_swapped_in_leaning_stands_level() {
        for family in FAMILIES {
            let record = beast_record(family);
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            let body = bench.body();
            let faced = Quat::from_rotation_y(0.4);
            bench
                .world_mut()
                .get_mut::<Rotation>(body)
                .expect("a body")
                .0 = slope_tilt() * faced;
            bench.step();
            assert!(
                bench.rotation().abs_diff_eq(faced, 1e-5),
                "a {family:?} swapped in leaning stands at {:?}, {:.2} deg off level",
                bench.rotation(),
                lean(bench.rotation())
            );
            let mut most = 0.0f32;
            for keys in [&[][..], &[KeyCode::KeyW], &[KeyCode::KeyD]] {
                bench.hold(keys);
                for _ in 0..128 {
                    bench.step();
                    most = most.max(lean(bench.rotation()));
                }
            }
            assert!(most < 1e-3, "a {family:?} leaned {most:.4} deg");
        }
        // A person set down flush on the slope, become a beast where it
        // stands.
        let mut person = crate::vehicles::avatar_for_did("did:plc:beast-bench");
        person.locomotion = LocomotionConfig::Humanoid(Box::default());
        let mut bench = WalkBench::standing(&person, 0.0, 0.0);
        let body = bench.body();
        bench
            .world_mut()
            .get_mut::<Rotation>(body)
            .expect("a body")
            .0 = slope_tilt();
        bench
            .world_mut()
            .insert_resource(LiveAvatarRecord(beast_record(Beast::Dog)));
        bench.step();
        assert!(
            lean(bench.rotation()) < 1e-3,
            "a person become a beast in place leans {:.2} deg",
            lean(bench.rotation())
        );
    }

    /// **A beast that stops lying mid-turn stops turning** (#1802): a dog
    /// and a horse turning at full speed become a person in place, or are
    /// swapped for a car, and the turn the solver left them is gone by the
    /// next step's own systems - a person standing still does not turn at
    /// all. Avian turns
    /// a body by its angular velocity whatever its locks, and before this
    /// the person swapped in from the dog turned 92.8 degrees in two seconds
    /// standing still, from the horse 78.1.
    #[test]
    fn a_beast_that_stops_lying_mid_turn_stops_turning() {
        let turning = |family| {
            let record = beast_record(family);
            let mut bench = WalkBench::standing(&record, 0.0, 0.0);
            bench.hold(&[KeyCode::KeyD]);
            for _ in 0..6 {
                bench.step();
            }
            assert!(
                bench.angular_velocity().y.abs() > 1.0,
                "the fixture: a {family:?} is turning"
            );
            bench.hold(&[]);
            // Stopped where it stands, so the person the swap stands there
            // has no travel of its own to turn toward.
            let body = bench.body();
            bench
                .world_mut()
                .get_mut::<LinearVelocity>(body)
                .expect("a body")
                .0 = Vec3::ZERO;
            (record, bench)
        };
        for family in Beast::BUILDS {
            let (record, mut bench) = turning(family);
            let mut person = record.clone();
            person.locomotion = LocomotionConfig::Humanoid(Box::default());
            bench.world_mut().insert_resource(LiveAvatarRecord(person));
            // The step's own systems, before avian's step can say anything
            // of the body's contacts.
            bench.world_mut().run_schedule(FixedUpdate);
            assert_eq!(
                bench.angular_velocity(),
                Vec3::ZERO,
                "a {family:?} become a person"
            );
            let before = yaw(bench.rotation());
            bench.run(2.0);
            let turned = (yaw(bench.rotation()) - before).to_degrees();
            assert!(
                turned.abs() < 1e-3,
                "a person swapped in from a turning {family:?} turned {turned:.2} deg standing still"
            );

            let (record, mut bench) = turning(family);
            let mut car = record.clone();
            car.locomotion = LocomotionConfig::Car(Box::default());
            bench.world_mut().insert_resource(LiveAvatarRecord(car));
            bench.world_mut().run_schedule(FixedUpdate);
            assert_eq!(
                bench.angular_velocity(),
                Vec3::ZERO,
                "a {family:?} swapped for a car"
            );
        }
    }

    /// A person's turn is the one it always was (#1802): no angular velocity
    /// - its capsule's axes are all locked - and its facing written.
    #[test]
    fn a_person_turns_as_before() {
        let mut record = crate::vehicles::avatar_for_did("did:plc:beast-bench");
        record.locomotion = LocomotionConfig::Humanoid(Box::default());
        let mut bench = WalkBench::standing(&record, 0.0, 0.0);
        bench.hold(&[KeyCode::KeyD]);
        bench.run(1.5);
        assert_eq!(bench.angular_velocity(), Vec3::ZERO);
        assert!((yaw(bench.rotation()).to_degrees() + 90.0).abs() < 1.0);
    }

    /// What a body on foot walks and runs up, and how far a wall beside it
    /// lets it turn (#1802): the person and the three default beasts, steps
    /// from 3 to 15 cm, 1 m ahead of their capsules' ends, four seconds each.
    #[test]
    #[ignore = "a probe: prints the steps each body walks up"]
    fn probe_steps_and_walls() {
        let mut person = crate::vehicles::avatar_for_did("did:plc:beast-bench");
        person.locomotion = LocomotionConfig::Humanoid(Box::default());
        let mut bodies = vec![("person".to_owned(), person)];
        bodies.extend(FAMILIES.map(|family| (format!("{family:?}"), beast_record(family))));
        for (name, record) in &bodies {
            let p = params(record).clone();
            let r = p.capsule_radius.0;
            let reach = if p.is_lying() {
                p.capsule_length.0 * 0.5 + r
            } else {
                r
            };
            for step in [0.03f32, 0.05, 0.08, 0.1, 0.15] {
                let mut ups = [false; 2];
                for (run, went_up) in ups.iter_mut().enumerate() {
                    let mut bench = WalkBench::standing(record, 0.0, 0.0);
                    let edge = bench.position().x + reach + 1.0;
                    bench.block(
                        Transform::from_xyz(edge + 3.0, step * 0.5, 0.0),
                        Vec3::new(3.0, step * 0.5, 3.0),
                    );
                    let keys: &[KeyCode] = if run == 1 {
                        &[KeyCode::KeyD, KeyCode::ShiftLeft]
                    } else {
                        &[KeyCode::KeyD]
                    };
                    bench.hold(keys);
                    let mut up = false;
                    for _ in 0..256 {
                        bench.step();
                        up |= bench.position().x > edge + reach
                            && bench.position().y - p.total_height() * 0.5 > step * 0.5;
                    }
                    *went_up = up;
                }
                println!(
                    "{name}: a {step} m step walked up {}, run up {}",
                    ups[0], ups[1]
                );
            }
            let mut bench = WalkBench::standing(record, 0.0, 0.0);
            let face = bench.position().x + r + 0.02;
            bench.block(
                Transform::from_xyz(face + 0.1, 1.5, 0.0),
                Vec3::new(0.1, 1.5, 6.0),
            );
            bench.step();
            bench.hold(&[KeyCode::KeyD]);
            let mut deepest = f32::MIN;
            for _ in 0..192 {
                bench.step();
                let reaches = if p.is_lying() {
                    ends(&bench, &p)
                        .into_iter()
                        .map(|end| end.x + r)
                        .fold(f32::MIN, f32::max)
                } else {
                    bench.position().x + r
                };
                deepest = deepest.max(reaches - face);
            }
            println!(
                "{name}: beside a wall, turned to {:.1} deg, {:.1} mm into it at the deepest",
                yaw(bench.rotation()).to_degrees(),
                deepest * 1000.0
            );
        }
    }

    /// Who stands on the floor of a moored boat, a hand over the still water,
    /// stands dry while the waves go by under it; who swims goes on swimming
    /// over every crest and through every trough.
    #[test]
    fn a_wave_under_a_floor_wets_nobody() {
        let (height, mut crests) = (1.8, 0);
        for k in 0..120 {
            let water = crate::water::sea::tests::open(k as f32 * 0.25);
            let feet = Vec3::new(6.0, 3.12, -9.0);
            let (_, surface) = water.surface_at(feet).expect("there is water");
            crests += usize::from(surface > feet.y);
            let state = |was, feet_y: f32| {
                humanoid_water_state(was, feet_y + 0.9, feet.xz(), height, &water)
            };
            assert_eq!(state(false, feet.y), WaterState::Dry);
            let afloat = state(true, surface - 0.8 * height);
            assert!(matches!(afloat, WaterState::Swimming { .. }), "{afloat:?}");
        }
        assert!(crests > 20, "{crests}");
    }
}
