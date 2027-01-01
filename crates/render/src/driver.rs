//! `--driver FILE` (#1546): a car driven through a `--world` on the game's
//! own physics, and filmed as it goes.
//!
//! The ground is the world `--world` compiles - its terrain on the
//! heightfield collider and every solid placement on its static collider -
//! and the car is the one the game puts under a player wearing the file's
//! avatar: the local player's chassis with its preset's physics
//! ([`crate::player::spawn_headless_chassis`]) and the body's visuals,
//! pushed by the game's own fixed-step car systems
//! ([`crate::player::register_headless_car`]) on avian, at the game's 64
//! steps a second. The tool only does the driver's part: it holds the keys
//! `--drive-keys` names, segment by segment, in the `agent drive` form
//! (`W@4 W+D@0.6 none@2`).
//!
//! The keys change on the physics' own steps, counted in whole steps of the
//! fixed clock from the clip's first frame less `--drive-lead`, and the
//! chassis is eased between steps as the game eases a player's
//! (`TransformInterpolation`), which is what keeps a slowed shot smooth.
//! What the car does with them is the game's, and it does not depend on the
//! frame rate: the car systems read the physics' own pose, not the one the
//! last frame left (#1548). Only the step the car is set down on falls on a
//! frame, so a run at another `--fps` or `--time-scale` can start a step or
//! two apart: Jink's Jump Line flies its three jumps to the same millisecond
//! and centimetre at 24, 30 and 60 frames a second, where the car of the
//! build before flew the first 0.67 to 0.72 s with the frame rate.
//! `--drive-log` writes the run, step by step.
//!
//! The game's layers over a moving car come too: the body's lean and idle
//! shiver (the car's gait, seeded by the world's DID as the game seeds its
//! owner's own car) and the contact effects the game raises for its local
//! player ([`crate::interaction::plugin::register_headless_contacts`]) - the
//! dust its wheels throw on dry ground, a splash in water.
//!
//! **A boat is driven as a car is** (#2161), on its own systems: set down where
//! there is water it comes up to the surface and rides the waves there.
//!
//! **A body on foot is driven the same way** (#2059): a person, an animal, a
//! bird or an insect, out of a file or rolled from a recipe, on the game's own
//! walk and flight ([`crate::player::register_headless_walker`]). It is sent
//! where the drive has it look and not where the camera does: its bearing, turned
//! by a segment's own (`W>120@3`), and in the air the way it flies.

use std::io::Write;

use bevy::prelude::*;
use serde_json::Value;

use crate::pds::avatar::AvatarBody;
use crate::pds::{AvatarRecord, LocomotionConfig, RoomRecord};
use crate::player::visuals::{AvatarSpawnDeps, spawn_avatar_visuals};
use crate::player::{CarContact, FlightMode};
use crate::state::{CurrentRoomDid, LiveRoomRecord};
use crate::terrain::FinishedHeightMap;

use super::headless::{ClipTiming, Clock, PendingWear};
use super::rigged::{
    FileBody, RiggedAvatar, RiggedBuilt, kind_of, parse_rigged, place, read_part, unwrap_answer,
};

/// Seconds the car stands on its springs after it is set down, before the
/// drive's lead-in may start: dropped from a metre up, it has settled by
/// then.
pub(super) const SETTLE_S: f32 = 2.5;

/// How fast a body on foot is turned to a segment's bearing (degrees a second).
const TURNS: f32 = 90.0;

/// The keys a drive may name, by the names `agent drive` gives them: a car reads
/// all but SHIFT, a body on foot all but Q and E.
const KEY_NAMES: [(&str, KeyCode); 8] = [
    ("W", KeyCode::KeyW),
    ("A", KeyCode::KeyA),
    ("S", KeyCode::KeyS),
    ("D", KeyCode::KeyD),
    ("Q", KeyCode::KeyQ),
    ("E", KeyCode::KeyE),
    ("SPACE", KeyCode::Space),
    ("SHIFT", KeyCode::ShiftLeft),
];

/// One stretch of a drive: these keys, held for `secs` seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct KeySegment {
    pub(super) keys: Vec<KeyCode>,
    pub(super) secs: f32,
    /// The compass bearing a body on foot turns to look along.
    pub(super) bearing: Option<f32>,
    /// What it plays as the stretch begins, by the engine's name.
    pub(super) gesture: Option<String>,
}

/// Parse `--drive-keys`: `KEYS@SECONDS` segments, separated by spaces or
/// given one per flag - the keys joined by `+`, `none` for none, as
/// `agent drive` takes them (`W@4 W+D@0.6 none@2`). For a body on foot the keys
/// may be followed by the bearing it turns to and by a gesture, its spaces as
/// underscores: `W>120@3`, `none!Open_Wings@2`.
pub(super) fn parse_drive_keys(raw: &[String]) -> Result<Vec<KeySegment>, String> {
    let mut segments = Vec::new();
    for word in raw.iter().flat_map(|r| r.split_whitespace()) {
        let (keys, secs) = word
            .rsplit_once('@')
            .ok_or_else(|| format!("{word:?} is not KEYS@SECONDS (W@2, W+D@0.5, none@1)"))?;
        let secs = secs
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|s| s.is_finite() && *s > 0.0)
            .ok_or_else(|| format!("{word:?}: {secs:?} is not a positive number of seconds"))?;
        let (keys, gesture) = match keys.split_once('!') {
            Some((keys, name)) if !name.is_empty() => (keys, Some(name.replace('_', " "))),
            Some(_) => return Err(format!("{word:?}: no gesture after the !")),
            None => (keys, None),
        };
        let (keys, bearing) = match keys.split_once('>') {
            Some((keys, bearing)) => {
                let bearing = bearing.trim().parse::<f32>().ok().filter(|b| b.is_finite());
                let bearing = bearing.ok_or_else(|| {
                    format!("{word:?}: no bearing after the >, in degrees (W>120@3)")
                })?;
                (keys, Some(bearing))
            }
            None => (keys, None),
        };
        let keys = keys.trim();
        let keys = if keys.is_empty() || keys.eq_ignore_ascii_case("none") {
            Vec::new()
        } else {
            let mut named = Vec::new();
            for name in keys.split('+') {
                let upper = name.trim().to_ascii_uppercase();
                let key = KEY_NAMES
                    .iter()
                    .find(|(n, _)| *n == upper)
                    .map(|(_, key)| *key)
                    .ok_or_else(|| {
                        format!(
                            "{word:?}: {name:?} is not a key of a drive: W, A, S, D, Q, E, SPACE, SHIFT"
                        )
                    })?;
                if !named.contains(&key) {
                    named.push(key);
                }
            }
            named
        };
        segments.push(KeySegment {
            keys,
            secs,
            bearing,
            gesture,
        });
    }
    if segments.is_empty() {
        return Err(
            "--drive-keys names no segment: a drive is KEYS@SECONDS, W@4 none@2".to_owned(),
        );
    }
    Ok(segments)
}

/// Whether the body `locomotion` moves can do what `segments` ask of it: a car has
/// no gestures and turns with its wheels, and nothing on foot reads Q or E.
pub(super) fn can_be_driven(
    locomotion: &LocomotionConfig,
    segments: &[KeySegment],
) -> Result<(), String> {
    let on_foot = matches!(locomotion, LocomotionConfig::Humanoid(_));
    let idle: &[(&str, KeyCode)] = if on_foot {
        &[("Q", KeyCode::KeyQ), ("E", KeyCode::KeyE)]
    } else {
        &[("SHIFT", KeyCode::ShiftLeft)]
    };
    for segment in segments {
        if let Some((name, _)) = idle.iter().find(|(_, key)| segment.keys.contains(key)) {
            return Err(format!("{name} does nothing on this body"));
        }
        if !on_foot && (segment.bearing.is_some() || segment.gesture.is_some()) {
            return Err(
                "a car or a boat has no bearing to turn to (>) and no gesture (!)".to_owned(),
            );
        }
    }
    Ok(())
}

/// `--driver`: the car or the body on foot, where it starts and what its driver
/// presses.
#[derive(Resource, Clone, Debug)]
pub(super) struct DriverSpec {
    /// The avatar driven - a generator body on car locomotion, or a rigged one on
    /// foot - sanitised as the game sanitises an avatar it fetches.
    pub(super) record: AvatarRecord,
    /// Where the car is set down, `x,z`; the record's landing when absent.
    pub(super) from: Option<[f32; 2]>,
    /// The compass bearing it faces there (north, `-Z`, is 0; east 90); the
    /// landing's own facing when absent.
    pub(super) bearing: Option<f32>,
    /// What the driver presses, in order.
    pub(super) keys: Vec<KeySegment>,
    /// Seconds of driving before the first captured frame.
    pub(super) lead: f32,
    /// Where `--drive-log` writes the run, one JSON line a physics step.
    pub(super) log: Option<String>,
    /// `--first-person` (#1745): the camera rides the car's nose, and the
    /// car is out of its own picture.
    pub(super) first_person: bool,
}

impl DriverSpec {
    /// Whether it walks, and is not a car.
    fn on_foot(&self) -> bool {
        matches!(self.record.locomotion, LocomotionConfig::Humanoid(_))
    }

    /// The segment of physics step `step` of the drive, steps of `hz` a second
    /// counted from its first: each for its seconds rounded to whole steps, end to
    /// end, and none before the first or after the last.
    fn segment_at_step(&self, step: i64, hz: f64) -> Option<usize> {
        if step < 0 {
            return None;
        }
        let mut end = 0.0;
        self.keys.iter().position(|segment| {
            end += f64::from(segment.secs);
            step < (end * hz).round() as i64
        })
    }

    /// The keys held on physics step `step` ([`Self::segment_at_step`]).
    #[cfg(test)]
    fn keys_at_step(&self, step: i64, hz: f64) -> &[KeyCode] {
        self.segment_at_step(step, hz)
            .map_or(&[], |nth| &self.keys[nth].keys)
    }

    /// Seconds of warm-up the car needs before the first captured frame:
    /// it settles, then drives its lead-in.
    pub(super) fn warmup_secs(&self) -> f32 {
        SETTLE_S + self.lead.max(0.0)
    }
}

/// The avatar `said` names, which must be a car, a boat or go on foot: a file,
/// `{record, ...}` as `rec.py pull avatar` writes it or an `agent avatar get ""`
/// answer, or a recipe (`7:kind=bug/dragonfly`).
pub(super) fn read_driver(said: &str) -> Result<RiggedAvatar, String> {
    let text = match std::fs::read_to_string(said) {
        Ok(text) => text,
        Err(e) => {
            let recipe = crate::seeded::AvatarRecipe::read(said)
                .map_err(|recipe| format!("neither a file ({e}) nor a recipe ({recipe})"))?;
            return drivable(crate::vehicles::avatar_for_recipe(&recipe));
        }
    };
    parse_driver(&text)
}

/// `record` to be driven, if it is a car or a boat or goes on foot - on the collider and
/// with the flight its body takes, as the game reads every record: a person
/// saved in wings by a client that knew no flight flies here too.
fn drivable(mut record: AvatarRecord) -> Result<RiggedAvatar, String> {
    crate::pds::avatar::locomotion::restore_body_shape(&mut record);
    match (&record.body, &record.locomotion) {
        (AvatarBody::Generator(_), LocomotionConfig::Car(_) | LocomotionConfig::HoverBoat(_))
        | (AvatarBody::Rigged(_), LocomotionConfig::Humanoid(_)) => Ok(RiggedAvatar {
            record,
            unworn: Vec::new(),
            unread: Vec::new(),
        }),
        _ => Err(
            "/record/locomotion: neither a car nor a boat nor a body on foot - `--driver` drives \
             those on the game's own systems"
                .to_owned(),
        ),
    }
}

/// The avatar in `text` (see [`read_driver`]), sanitised as the game
/// sanitises a fetched one. A refusal names the JSON pointer that is wrong.
pub(super) fn parse_driver(text: &str) -> Result<RiggedAvatar, String> {
    let document: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    let (avatar, at) = unwrap_answer(document)?;
    let Value::Object(mut parts) = avatar else {
        return Err(format!(
            "{}: {}, not an object - an avatar is {{record, body, worn}}",
            place(at),
            kind_of(&avatar)
        ));
    };
    let record_json = parts
        .remove("record")
        .ok_or_else(|| format!("{at}/record: missing - the avatar record"))?;
    let mut record: AvatarRecord =
        read_part(&record_json, &format!("{at}/record"), "an avatar record")?;
    if matches!(record.body, AvatarBody::Rigged(_)) {
        let avatar = parse_rigged(text)?;
        let read = drivable(avatar.record).map_err(|e| format!("{at}{e}"))?;
        return Ok(RiggedAvatar {
            unworn: avatar.unworn,
            unread: avatar.unread,
            ..read
        });
    }
    record.sanitize();
    drivable(record).map_err(|e| format!("{at}{e}"))
}

/// The body of a driver on foot, built before the world compiles.
#[derive(Resource)]
pub(super) struct DriverBody(FileBody);

/// Register the driven body on a `--world` app: avian's physics over the
/// compiled world's colliders, the game's car systems - or its walk and its
/// flight, for the `body` of one on foot - with the avatar as the local player's
/// record they read, the keys pressed before them on every physics step, the log
/// after it, and the body set down once the world has settled.
pub(super) fn register(app: &mut App, spec: DriverSpec, body: Option<RiggedBuilt>) {
    let on_foot = spec.on_foot();
    app.add_plugins(crate::player::GamePhysics)
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(crate::state::LiveAvatarRecord(spec.record.clone()))
        .insert_resource(spec);
    if let Some(body) = body {
        app.insert_resource(DriverBody(FileBody::new(body)));
    }
    if on_foot {
        crate::player::register_headless_walker(app);
    } else {
        crate::player::register_headless_car(app);
    }
    crate::interaction::plugin::register_headless_contacts(app);
    app.add_systems(
        FixedUpdate,
        press_driver_keys.before(crate::player::HeadlessCarSystems),
    )
    .add_systems(FixedLast, log_driver)
    .add_systems(Update, spawn_driver.run_if(resource_exists::<ClipTiming>));
}

/// The driven body's chassis.
#[derive(Component)]
pub(super) struct Driver {
    /// The fixed clock's step the drive's first segment starts on.
    start_step: i64,
    /// The keys pressed now.
    held: Vec<KeyCode>,
    /// The segment it is in.
    segment: Option<usize>,
    /// The way W sends a body on foot, as a turn about Y (radians).
    looks: f32,
}

/// The fixed clock's step `time` is on, and its rate: whole steps of its
/// timestep since it started, counted exactly rather than by dividing floats.
fn fixed_step(time: &Time) -> (i64, f64) {
    let step = time.delta().as_nanos().max(1);
    ((time.elapsed().as_nanos() / step) as i64, 1e9 / step as f64)
}

/// Where the car is set down: on the ground at `from` (or the landing),
/// tilted to the slope there and turned to its bearing, a metre up - the
/// local player's spawn (`player::spawn::spawn_local_player`).
fn start_pose(spec: &DriverSpec, room: &RoomRecord, heightmap: &FinishedHeightMap) -> Transform {
    // Where a body sets down: walked to open dry ground on Berlin's (#1589).
    let walked = crate::world_builder::compile::landing_on(room, heightmap);
    let landing = walked.as_ref();
    // Where a body may be set down: the world's ground.
    let half = heightmap.walkable_half_extent();
    let [x, z] = spec
        .from
        .or_else(|| landing.map(|l| l.pos.0))
        .unwrap_or([0.0, 0.0])
        .map(|v| v.clamp(-half, half));
    // The landing's own height, a deck or a roof, when it is the landing the
    // car is set down on - the game's drop-pin form (`pos=x,y,z`).
    let pinned = landing
        .filter(|_| spec.from.is_none())
        .and_then(|l| l.y.map(|y| y.0));
    // A bearing turns the chassis the other way round from a yaw: the game
    // faces a landing of `yaw_deg` along `rotation_y(yaw_deg)`, and north
    // (-Z) is bearing 0 with east (+X) at 90.
    let yaw_deg = spec
        .bearing
        .map(|b| -b)
        .or_else(|| landing.map(|l| l.yaw_deg.0))
        .unwrap_or(0.0);
    // On foot it stands up straight, as high as its body needs.
    let (tilt, up) = if spec.on_foot() {
        let up = crate::player::set_down_height(&spec.record.locomotion);
        (Quat::IDENTITY, up)
    } else {
        let tilt = Quat::from_rotation_arc(Vec3::Y, heightmap.normal_at(x, z));
        (tilt, crate::basis::bodies::SPAWN_HEIGHT_OFFSET)
    };
    let y = pinned.unwrap_or_else(|| heightmap.world_height_at(x, z) + up);
    Transform::from_xyz(x, y, z).with_rotation(tilt * crate::pds::room::spawn_facing(yaw_deg))
}

/// Set the car down once the world has settled (the clip timing is the
/// signal - the drive loop inserts it on the way into warm-up), so it lands
/// on finished ground and its lead-in ends exactly at the first frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_driver(
    mut commands: Commands,
    spec: Res<DriverSpec>,
    timing: Res<ClipTiming>,
    clocks: (Res<Clock>, Res<Time<Virtual>>, Res<Time<Fixed>>),
    room: (Res<LiveRoomRecord>, Res<CurrentRoomDid>),
    heightmap: Res<FinishedHeightMap>,
    existing: Query<(), With<Driver>>,
    body: Option<Res<DriverBody>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
    mut deps: AvatarSpawnDeps,
) {
    if !existing.is_empty() {
        return;
    }
    let (room, did) = room;
    let at = start_pose(&spec, &room.0, &heightmap);
    let chassis =
        crate::player::spawn_headless_chassis(&mut commands, at, &spec.record.locomotion, &did.0);
    let mut eyes = crate::camera::EyeMount::of(&spec.record.locomotion, true, None);
    if let Some(built) = body.and_then(|body| body.0.take()) {
        let hangs = crate::player::visuals::rigged_root_transform(built.offset);
        if let Some(eye) = crate::camera::rest_eye_line(&built.avatar) {
            eyes = crate::camera::EyeMount::OnFoot {
                eye: hangs.transform_point(eye),
            };
        }
        let root = crate::player::hang_headless_body(
            &mut commands,
            chassis,
            &spec.record,
            built.avatar,
            &mut meshes,
            &mut materials,
            &mut images,
            &mut bindposes,
        );
        if !built.worn.is_empty() {
            commands.entity(root).insert(PendingWear(built.worn));
        }
        commands.entity(chassis).insert(crate::grass::PartsGrass);
    }
    // A car's body, a tree of parts; nothing for a rigged one.
    spawn_avatar_visuals(
        &mut commands,
        chassis,
        &spec.record.body,
        None,
        &mut meshes,
        &mut materials,
        &mut images,
        &mut deps,
        false,
        // The chassis's DID, which seeds the body's lights (#1924).
        Some(&did.0),
    );
    // The first segment's step, on the exact virtual clock rather than the
    // tool's own float one (which drifts from it by milliseconds over a long
    // build): the seconds from now to the clip's first frame, less the lead,
    // added to where the virtual clock stands, rounded to a fixed step.
    let (clock, virt, fixed) = clocks;
    let hz = 1.0 / fixed.timestep().as_secs_f64();
    let start = virt.elapsed_secs_f64() + f64::from(timing.capture_start - clock.elapsed)
        - f64::from(spec.lead);
    let start_step = (start * hz).round() as i64;
    commands.entity(chassis).insert(Driver {
        start_step,
        held: Vec::new(),
        segment: None,
        looks: at.rotation.to_euler(EulerRot::YXZ).0,
    });
    if spec.first_person {
        commands.entity(chassis).insert((
            super::rig::FirstPersonEyes(eyes),
            bevy::app::Propagate(bevy::camera::visibility::RenderLayers::layer(
                crate::config::camera::FIRST_PERSON_BODY_LAYER,
            )),
        ));
    }
    if let Some(path) = &spec.log {
        // A fresh log a run: every line after this one is this drive's.
        if let Err(e) = std::fs::write(path, "") {
            error!("--drive-log {path:?}: {e}");
        }
    }
    info!(
        "driver: set down at ({:.1}, {:.1}, {:.1}), its keys from step {start_step} \
         (t={start:.3}s), the first frame at t={:.2}s",
        at.translation.x, at.translation.y, at.translation.z, timing.capture_start
    );
}

/// Hold the keys the drive holds now - on the physics' own step, before the
/// car's systems read them, so a key goes down on the step its segment
/// starts whatever the frame rate. A body on foot starts the segment's gesture on
/// that step too, and is turned to its bearing.
pub(super) fn press_driver_keys(
    spec: Res<DriverSpec>,
    time: Res<Time>,
    mut drivers: Query<(Entity, &mut Driver, Option<&crate::player::Flight>)>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    toward: Option<ResMut<crate::player::WalksToward>>,
    mut drawn: Query<(&ChildOf, &mut bevy_symbios_avatar::Drive)>,
) {
    let Ok((chassis, mut driver, flight)) = drivers.single_mut() else {
        return;
    };
    // A key is just pressed for the one step it went down on.
    keyboard.clear();
    let (step, hz) = fixed_step(&time);
    let nth = spec.segment_at_step(step - driver.start_step, hz);
    let segment = nth.map(|nth| &spec.keys[nth]);
    if let Some(mut toward) = toward {
        driver.looks = match flight.filter(|flight| flight.mode() != FlightMode::Ground) {
            Some(flight) => flight.attitude().0,
            None => turned(
                driver.looks,
                segment.and_then(|segment| segment.bearing),
                TURNS.to_radians() / hz as f32,
            ),
        };
        toward.0 = Quat::from_rotation_y(driver.looks);
    }
    if nth != driver.segment {
        driver.segment = nth;
        if let Some(gesture) = segment.and_then(|segment| segment.gesture.as_deref()) {
            for (_, mut drive) in drawn.iter_mut().filter(|(on, _)| on.parent() == chassis) {
                drive.gesture(gesture);
            }
        }
    }
    let want = segment.map_or(&[][..], |segment| &segment.keys);
    if want == driver.held.as_slice() {
        return;
    }
    for key in &driver.held {
        if !want.contains(key) {
            keyboard.release(*key);
        }
    }
    for key in want {
        keyboard.press(*key);
    }
    driver.held = want.to_vec();
}

/// `looks` turned by at most `step` radians toward the compass `bearing`, the
/// short way round; a compass counts the other way from a turn about Y.
fn turned(looks: f32, bearing: Option<f32>, step: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    bearing.map_or(looks, |bearing| {
        let short = (-bearing.to_radians() - looks + PI).rem_euclid(TAU) - PI;
        looks + short.clamp(-step, step)
    })
}

/// One line of `--drive-log` a physics step, after the step (`FixedLast`,
/// once avian has moved the body): when it is
/// (seconds into the drive), the keys, where the body is and how it moves,
/// its compass bearing, pitch and roll, and how a car stands on the ground or
/// what a body on foot does in the air.
#[allow(clippy::type_complexity)]
pub(super) fn log_driver(
    spec: Res<DriverSpec>,
    time: Res<Time>,
    drivers: Query<(
        &Driver,
        &avian3d::prelude::Position,
        &avian3d::prelude::Rotation,
        &avian3d::prelude::LinearVelocity,
        Option<&CarContact>,
        Option<&crate::player::Flight>,
    )>,
) {
    let Some(path) = &spec.log else {
        return;
    };
    let Ok((driver, position, rotation, velocity, contact, flight)) = drivers.single() else {
        return;
    };
    let (step, hz) = fixed_step(&time);
    let line = log_line(
        (step - driver.start_step) as f64 / hz,
        &driver.held,
        position.0,
        rotation.0,
        velocity.0,
        contact,
        flight.map(crate::player::Flight::mode),
    );
    let written = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{line}"));
    if let Err(e) = written {
        error!("--drive-log {path:?}: {e}");
    }
}

/// A `--drive-log` line (see [`log_driver`]).
fn log_line(
    t: f64,
    keys: &[KeyCode],
    at: Vec3,
    rotation: Quat,
    velocity: Vec3,
    contact: Option<&CarContact>,
    flight: Option<FlightMode>,
) -> Value {
    let forward = rotation * Vec3::NEG_Z;
    let up = rotation * Vec3::Y;
    let right = rotation * Vec3::X;
    let round = |v: f32, places: i32| {
        let k = 10f32.powi(places);
        (v * k).round() / k
    };
    let names: Vec<&str> = keys
        .iter()
        .filter_map(|key| KEY_NAMES.iter().find(|(_, k)| k == key).map(|(n, _)| *n))
        .collect();
    let mut line = serde_json::json!({
        "t": (t * 1000.0).round() / 1000.0,
        "keys": if names.is_empty() { "none".to_owned() } else { names.join("+") },
        "pos": [round(at.x, 3), round(at.y, 3), round(at.z, 3)],
        "vel": [round(velocity.x, 3), round(velocity.y, 3), round(velocity.z, 3)],
        "speed": round(velocity.length(), 3),
        "bearing": round(forward.x.atan2(-forward.z).to_degrees().rem_euclid(360.0), 2),
        "pitch": round(forward.y.clamp(-1.0, 1.0).asin().to_degrees(), 2),
        "roll": round((-right.y).atan2(up.y).to_degrees(), 2),
    });
    if let Some(contact) = contact {
        line["wheels"] = contact.wheels.into();
        line["near_ground"] = contact.near_ground.into();
        line["lying"] = contact.lying.into();
    }
    if let Some(mode) = flight {
        line["flight"] = format!("{mode:?}").into();
    }
    line
}

/// The car the rig follows: where its chassis is, and its heading on the
/// ground (its forward, flattened).
pub(super) fn driver_pose(transform: &Transform) -> (Vec3, Vec3) {
    let forward = transform.rotation * Vec3::NEG_Z;
    let flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::NEG_Z);
    (transform.translation, flat)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first seeded avatar that is a car.
    fn a_car() -> AvatarRecord {
        (0..512)
            .map(crate::vehicles::avatar_for_seed)
            .find(|r| matches!(r.locomotion, LocomotionConfig::Car(_)))
            .expect("the seeded fleet has a car in its first 512 seeds")
    }

    fn spec(keys: &str) -> DriverSpec {
        DriverSpec {
            record: a_car(),
            from: None,
            bearing: None,
            keys: parse_drive_keys(&[keys.to_owned()]).expect("the keys parse"),
            lead: 1.0,
            log: None,
            first_person: false,
        }
    }

    /// The `agent drive` form: segments by spaces or by flag, keys by `+`,
    /// any case, `none` for none; a key the car does not read, a segment
    /// with no `@`, and a time that is not a positive number are refused by
    /// name.
    #[test]
    fn drive_keys_read_as_agent_drive_writes_them() {
        let segments =
            parse_drive_keys(&["W@4 w+d@0.6".to_owned(), "none@2".to_owned()]).expect("they parse");
        assert_eq!(
            segments,
            [
                KeySegment {
                    keys: vec![KeyCode::KeyW],
                    secs: 4.0,
                    ..Default::default()
                },
                KeySegment {
                    keys: vec![KeyCode::KeyW, KeyCode::KeyD],
                    secs: 0.6,
                    ..Default::default()
                },
                KeySegment {
                    secs: 2.0,
                    ..Default::default()
                },
            ]
        );
        for bad in [
            "W@0", "W@-1", "W", "CTRL@1", "W@x", "W>@1", "W>x@1", "W!@1", "",
        ] {
            assert!(
                parse_drive_keys(&[bad.to_owned()]).is_err(),
                "{bad:?} should be refused"
            );
        }
    }

    /// Every name a drive may use is a key the car reads: the two tables
    /// cannot drift apart without this failing.
    #[test]
    fn every_drive_key_is_one_the_car_reads() {
        for (name, key) in KEY_NAMES.into_iter().filter(|(name, _)| *name != "SHIFT") {
            assert!(
                crate::player::sim::CAR_KEYS.iter().any(|k| k.key == key),
                "{name} ({key:?}) is not in the car's key table"
            );
        }
    }

    /// The keys held on a step are the segment's whose whole steps hold it:
    /// none before the drive starts or after it ends, a boundary belonging
    /// to the segment that starts there, and a segment's seconds rounded to
    /// whole steps of the clock (0.5 s at 64 a second is 32 steps).
    #[test]
    fn the_keys_held_follow_the_segments_end_to_end() {
        let s = spec("W@2 W+A@0.5 none@1");
        let hz = 64.0;
        assert_eq!(s.keys_at_step(-1, hz), &[] as &[KeyCode]);
        assert_eq!(s.keys_at_step(0, hz), &[KeyCode::KeyW]);
        assert_eq!(s.keys_at_step(127, hz), &[KeyCode::KeyW]);
        assert_eq!(s.keys_at_step(128, hz), &[KeyCode::KeyW, KeyCode::KeyA]);
        assert_eq!(s.keys_at_step(159, hz), &[KeyCode::KeyW, KeyCode::KeyA]);
        assert_eq!(s.keys_at_step(160, hz), &[] as &[KeyCode]);
        assert_eq!(s.keys_at_step(1000, hz), &[] as &[KeyCode]);
        assert_eq!(s.warmup_secs(), SETTLE_S + 1.0);
    }

    /// The step a fixed clock is on is counted in whole timesteps, exactly:
    /// 640 steps of 1/64 s is step 640 at 64 a second, not 639.999.
    #[test]
    fn the_fixed_step_is_counted_exactly() {
        let mut fixed = Time::<Fixed>::from_hz(64.0);
        let dt = fixed.timestep();
        for _ in 0..640 {
            fixed.advance_by(dt);
        }
        let (step, hz) = fixed_step(&fixed.as_generic());
        assert_eq!(step, 640);
        assert!((hz - 64.0).abs() < 1e-9, "{hz}");
    }

    /// A body on foot is told more than its keys: where to look and what to play,
    /// which a car is refused, as it is the key it does not read.
    #[test]
    fn a_body_on_foot_is_told_where_to_look_and_what_to_play() {
        let segments =
            parse_drive_keys(&["W+SHIFT>120@3 none!Open_Wings@2 >-30!Roar@1".to_owned()])
                .expect("they parse");
        assert_eq!(
            segments[0],
            KeySegment {
                keys: vec![KeyCode::KeyW, KeyCode::ShiftLeft],
                secs: 3.0,
                bearing: Some(120.0),
                gesture: None,
            }
        );
        assert_eq!(segments[1].gesture.as_deref(), Some("Open Wings"));
        assert_eq!(segments[2].bearing, Some(-30.0));
        let car = a_car().locomotion;
        let foot = LocomotionConfig::Humanoid(Box::default());
        for (asked, car_takes, foot_takes) in [
            ("W@1", true, true),
            ("SHIFT@1", false, true),
            ("W>10@1", false, true),
            ("!Roar@1", false, true),
            ("Q@1", true, false),
        ] {
            let segments = parse_drive_keys(&[asked.to_owned()]).expect("they parse");
            assert_eq!(can_be_driven(&car, &segments).is_ok(), car_takes, "{asked}");
            assert_eq!(
                can_be_driven(&foot, &segments).is_ok(),
                foot_takes,
                "{asked}"
            );
        }
    }

    /// It turns to a bearing the short way and no faster than it may, and a
    /// bearing of 90 is east.
    #[test]
    fn a_body_on_foot_turns_the_short_way_to_a_bearing() {
        let mut looks = 170f32.to_radians();
        for _ in 0..200 {
            let next = turned(looks, Some(170.0), 1f32.to_radians());
            assert!((next - looks).abs() < 1.001f32.to_radians());
            looks = next;
        }
        let ahead = Quat::from_rotation_y(looks) * Vec3::NEG_Z;
        assert!((ahead.x.atan2(-ahead.z).to_degrees() - 170.0).abs() < 0.01);
        assert!((looks.to_degrees() - 190.0).abs() < 0.01, "the short way");
        let east = Quat::from_rotation_y(turned(0.0, Some(90.0), 9.0)) * Vec3::NEG_Z;
        assert!((east - Vec3::X).length() < 1e-5);
        assert_eq!(turned(1.0, None, 9.0), 1.0);
    }

    /// A recipe is driven as a file is: an animal on foot, a boat on the water,
    /// and no airship.
    #[test]
    fn a_recipe_is_driven_on_foot_or_on_wheels() {
        let wolf = read_driver("7:kind=beast/wolf")
            .expect("a wolf walks")
            .record;
        assert!(matches!(wolf.locomotion, LocomotionConfig::Humanoid(_)));
        assert!(
            wolf.body
                .rigged_ref()
                .is_some_and(|rig| rig.resolved.is_some())
        );
        let fly = read_driver("7:kind=bug/dragonfly").expect("a dragonfly flies");
        assert!(matches!(&fly.record.locomotion,
            LocomotionConfig::Humanoid(p) if p.flight.is_some()));
        // Saved by a client that knew no flight, it flies all the same.
        let mut grounded = fly.record;
        if let LocomotionConfig::Humanoid(p) = &mut grounded.locomotion {
            p.flight = None;
        }
        let again = drivable(grounded).expect("it still goes on foot");
        assert!(matches!(&again.record.locomotion,
            LocomotionConfig::Humanoid(p) if p.flight.is_some()));
        assert!(matches!(
            read_driver("7:kind=boat")
                .expect("a boat floats")
                .record
                .locomotion,
            LocomotionConfig::HoverBoat(_)
        ));
        assert!(read_driver("7:kind=airship").is_err());
        assert!(read_driver("no such file").is_err());
    }

    /// A rigged person nobody resolved cannot be built, and a car body on an
    /// aircraft's locomotion is no car; a car avatar in the
    /// `agent avatar get ""` form reads, and is sanitised on the way in.
    #[test]
    fn only_a_car_or_a_boat_avatar_drives() {
        let car = a_car();
        let file = serde_json::json!({ "record": car, "body": null, "worn": [] });
        let read = parse_driver(&file.to_string()).expect("a car reads");
        assert!(matches!(read.record.locomotion, LocomotionConfig::Car(_)));
        let answer = serde_json::json!({
            "ok": true,
            "result": { "pointer": "", "value": file },
        });
        assert!(
            parse_driver(&answer.to_string()).is_ok(),
            "the answer form reads"
        );

        let mut boat = car.clone();
        boat.locomotion = LocomotionConfig::HoverBoat(Box::default());
        let file = serde_json::json!({ "record": boat, "body": null, "worn": [] });
        assert!(parse_driver(&file.to_string()).is_ok(), "a boat reads");

        let mut plane = car.clone();
        plane.locomotion = LocomotionConfig::Airplane(Box::default());
        let file = serde_json::json!({ "record": plane, "body": null, "worn": [] });
        let refused = parse_driver(&file.to_string()).expect_err("an aircraft is refused");
        assert!(refused.contains("/record/locomotion"), "{refused}");

        let person = AvatarRecord::wearing("self");
        let file = serde_json::json!({ "record": person, "body": null, "worn": [] });
        let refused = parse_driver(&file.to_string()).expect_err("a person is refused");
        assert!(refused.contains("/body"), "{refused}");
    }

    /// The log's angles: a car facing east and nose up 10 degrees reads
    /// bearing 90 and pitch 10, rolled right 5 degrees reads roll 5.
    #[test]
    fn the_log_reads_bearing_pitch_and_roll() {
        let facing_east = Quat::from_rotation_y(-90f32.to_radians());
        let nose_up = facing_east * Quat::from_rotation_x(10f32.to_radians());
        let line = log_line(
            1.0,
            &[KeyCode::KeyW],
            Vec3::ZERO,
            nose_up,
            Vec3::X,
            Some(&CarContact::default()),
            None,
        );
        assert_eq!(line["bearing"], 90.0);
        assert_eq!(line["pitch"], 10.0);
        assert_eq!(line["keys"], "W");
        let rolled = facing_east * Quat::from_rotation_z(-5f32.to_radians());
        let line = log_line(
            0.0,
            &[],
            Vec3::ZERO,
            rolled,
            Vec3::ZERO,
            None,
            Some(FlightMode::Glide),
        );
        assert_eq!(line["flight"], "Glide");
        assert_eq!(line["roll"], 5.0);
        assert_eq!(line["keys"], "none");
    }
}
