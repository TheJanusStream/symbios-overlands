use super::build::rigged_root_transform;
use super::*;
use crate::pds::AvatarRecord;
use crate::pds::avatar::ResolvedRig;
use crate::pds::avatar::wardrobe::{engine_default_for_did, stop_test_body};
use crate::player::emote::Emote;
use crate::state::{LiveAvatarRecord, LocalPlayer};
use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy_symbios_avatar::{
    AvatarBody as BuiltBody, AvatarClosure, AvatarDriver, AvatarPose, Drive,
};
use symbios_avatar::anim::driver::Source;
use symbios_avatar::anim::{gait, gesture};
use symbios_avatar::{Limb, Pose, Speed};

/// A minimal world carrying every store the spawn path touches - the
/// same skeleton `tests/freeze_rigid_body.rs` builds.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
    app.init_asset::<Mesh>();
    app.init_asset::<StandardMaterial>();
    app.init_asset::<crate::weathered::WeatheredMaterial>();
    app.init_asset::<Image>();
    app.init_asset::<SkinnedMeshInverseBindposes>();
    app.add_message::<crate::player::emote::EmoteRequest>();
    // The editor's hold, mirrored out of the UI layer (#1158). Default
    // is "nothing held", which is the state every test that does not
    // deliberately set one wants; the two that do overwrite it.
    app.init_resource::<crate::player::RigHold>();
    app
}

fn rigged_record(resolved: ResolvedRig) -> AvatarRecord {
    let mut record = AvatarRecord::wearing("3jzfcijpj2z2a");
    if let Some(rig) = record.body.rigged_mut() {
        rig.resolved = Some(resolved);
    }
    record
}

/// #1066: the body must face where the chassis is going.
///
/// The engine and Bevy disagree about forward - `landmark::FORWARD` is
/// `+Z` (the glTF/VRM convention), Bevy's is `-Z`, and the chassis is
/// aimed with `Transform::looking_to`, which points *its* `-Z` down the
/// direction of travel. Without the half turn on the rigged root the
/// avatar ran backwards.
///
/// Asserted against the engine's OWN forward landmark rather than
/// against a re-derivation of it: `Socket::Chest`'s anchor is defined to
/// face `+FORWARD`, so if upstream ever changes which way that points,
/// this fails instead of silently agreeing with a stale constant.
#[test]
fn a_rigged_body_faces_the_way_its_chassis_travels() {
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:facing-test"),
        &symbios_avatar::AvatarConfig {
            atlas: 64,
            ..Default::default()
        },
    )
    .expect("the seeded default engine body builds");

    let chest = symbios_avatar::Socket::Chest
        .anchor(&avatar.rig)
        .expect("a humanoid rig has a chest");
    // Sanity: the engine really does put the chest on +Z. If this trips,
    // the bug is upstream and the correction below is aimed wrong.
    assert!(
        chest.direction.dot(Vec3::Z) > 0.9,
        "engine chest anchor is no longer +Z forward: {}",
        chest.direction
    );

    // In chassis space, after the root's correction.
    let facing = rigged_root_transform(0.9).rotation * chest.direction;
    assert!(
        facing.dot(Vec3::NEG_Z) > 0.9,
        "the body's chest must point down Bevy's forward (-Z), the axis \
         `looking_to` aims at the direction of travel; got {facing}"
    );
    // And the turn must be a pure yaw - a body tipped or rolled here
    // would plant its feet through the floor.
    let up = rigged_root_transform(0.9).rotation * Vec3::Y;
    assert!(
        up.dot(Vec3::Y) > 0.999,
        "the correction tilted the body: {up}"
    );
}

/// A chassis with a rigged root under it, carrying a driver and a drive.
///
/// Seeded by hand rather than through [`super::next_room_seed`], because a
/// counter nothing here can see is exactly what made a rig measurement a
/// function of how many bodies the process had built first (#1194).
fn chassis_with_body(app: &mut App) -> (Entity, Entity) {
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            AvatarDriver::seeded(0),
            Drive::default(),
            RiggedTrail::default(),
            ChildOf(chassis),
        ))
        .id();
    (chassis, root)
}

/// A remote peer's speed is how far it travelled over the frame that travel
/// took, whatever the frame times do (#1323).
///
/// A peer's chassis is a bare transform the smoother writes in `Update`, so
/// the fill differences its position. It reads `GlobalTransform`, which a
/// bare transform only gets at `PostUpdate`'s propagation: in `Update` it
/// still holds LAST frame's playout, so each frame's displacement was
/// travelled over the frame BEFORE. Divided by this frame's delta instead, a
/// peer walking steadily read `v × previous / this` - twice its speed on the
/// frame after a dropped vsync frame, and on the frame after a 50–99 ms
/// hitch enough to push a walk at Froude 0.49 over the engine's 0.5 walk-run
/// transition, which has no hysteresis. `probe_a_walking_peer_against_the_
/// walk_run_transition` measured that; this pins the arithmetic under it.
///
/// **Driven through the app's real schedule shape** - `app.update()` with
/// Bevy's own transform propagation and a manually stepped clock - rather
/// than by writing `GlobalTransform` by hand, because the lag IS the
/// schedule: a harness that writes `GlobalTransform` in-frame measures a
/// fill the app does not have. If the premise ever changes (something
/// propagates a peer between the smoother and the fill), this fails instead
/// of the fix silently halving a peer's speed.
#[test]
fn a_peers_speed_is_its_travel_over_the_frame_the_travel_took() {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// The walk being played out, m/s.
    const SPEED: f32 = 1.85;

    #[derive(Component)]
    struct PlayedOut;

    /// The smoother's shape: the peer's `Transform` at this frame's time.
    fn play_out(time: Res<Time>, mut peers: Query<&mut Transform, With<PlayedOut>>) {
        for mut transform in &mut peers {
            transform.translation = Vec3::NEG_Z * SPEED * time.elapsed_secs();
        }
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.add_systems(Update, (play_out, motion::fill_rigged_drive).chain());
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), PlayedOut))
        .id();
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();

    // A 60 Hz client that drops one vsync frame, stalls 68 ms (the wasm draft
    // build this module documents), and then runs at 144 Hz for a while.
    let frames = std::iter::repeat_n(1.0 / 60.0, 12)
        .chain([2.0 / 60.0])
        .chain(std::iter::repeat_n(1.0 / 60.0, 6))
        .chain([0.068])
        .chain(std::iter::repeat_n(1.0 / 60.0, 6))
        .chain(std::iter::repeat_n(1.0 / 144.0, 12));
    let mut read = Vec::new();
    for (frame, secs) in frames.enumerate() {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            secs,
        )));
        app.update();
        let velocity = app.world().get::<Drive>(root).expect("a drive").velocity;
        // The first frames have nothing to difference against: the fill's
        // first sight of the chassis, and the one whose previous position is
        // still the spawn pose rather than a playout.
        if frame >= 3 {
            read.push((frame, secs, velocity.length()));
        }
    }
    println!(
        "peer speed per frame (frame, delta ms, m/s): {}",
        read.iter()
            .map(|(frame, secs, speed)| format!("{frame}:{:.1}:{speed:.3}", secs * 1000.0))
            .collect::<Vec<_>>()
            .join(" ")
    );
    for (frame, secs, speed) in read {
        assert!(
            (speed - SPEED).abs() < 1e-3,
            "frame {frame} ({:.1} ms) read the peer at {speed:.4} m/s, walking at {SPEED}",
            secs * 1000.0
        );
    }
}

/// **A peer set down somewhere else keeps the speed it had** (#1759). Its
/// speed is differenced from its positions, and a placement - a respawn, a
/// `go_to` - moves it ten metres in a frame: six hundred metres a second for
/// that frame, which the driver's eased pace then took a second to come back
/// down from. The fill keeps the walk's own speed across the jump.
#[test]
fn a_peer_set_down_elsewhere_keeps_its_speed() {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// The walk being played out, m/s.
    const SPEED: f32 = 1.85;
    /// How far the peer is set down from where it walked, metres, and on
    /// which frame.
    const JUMP: f32 = 10.0;
    const PLACED: usize = 20;

    #[derive(Component)]
    struct PlayedOut;

    #[derive(Resource)]
    struct Frame(usize);

    /// The smoother's shape: the peer's `Transform` at this frame's time,
    /// set down `JUMP` further on from `PLACED`.
    fn play_out(
        time: Res<Time>,
        frame: Res<Frame>,
        mut peers: Query<&mut Transform, With<PlayedOut>>,
    ) {
        let placed = if frame.0 >= PLACED { JUMP } else { 0.0 };
        for mut transform in &mut peers {
            transform.translation = Vec3::NEG_Z * (SPEED * time.elapsed_secs() + placed);
        }
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.add_systems(Update, (play_out, motion::fill_rigged_drive).chain());
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), PlayedOut))
        .id();
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();
    for frame in 0..PLACED + 20 {
        app.insert_resource(Frame(frame));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )));
        app.update();
        let speed = app
            .world()
            .get::<Drive>(root)
            .expect("a drive")
            .velocity
            .length();
        // Past the frames with nothing to difference against, as above.
        if frame >= 3 {
            assert!(
                (speed - SPEED).abs() < 1e-3,
                "frame {frame} read the peer at {speed:.3} m/s, walking at {SPEED} and set down \
                 {JUMP} m on at frame {PLACED}"
            );
        }
    }
}

/// The driver on a body, which is where the state these instruments read
/// after a frame - the source, the cycle, the speed, the leap - now lives.
fn driver_of(app: &App, root: Entity) -> &AvatarDriver {
    app.world().get::<AvatarDriver>(root).expect("a driver")
}

/// How far a foot's sole is pitched from its own rest attitude, in degrees,
/// positive toe-up.
///
/// Mirrors the engine's own `sole_pitch`: measured on the POSED body
/// between the rearmost and foremost joints past the ankle, and referenced
/// to the rest attitude rather than to level, because this body's foot
/// nodes run a few degrees uphill at rest and 0 has to mean "carried as it
/// stands".
fn sole_pitch(rig: &symbios_avatar::Rig, pose: &Pose, limb: Limb) -> f32 {
    let joints = rig.extremity_joints(limb);
    let sole = &joints[1..];
    let along = |&joint: &usize| rig.joints[joint].position.z;
    let rear = *sole
        .iter()
        .min_by(|a, b| along(a).total_cmp(&along(b)))
        .expect("a foot");
    let fore = *sole
        .iter()
        .max_by(|a, b| along(a).total_cmp(&along(b)))
        .expect("a foot");
    let angle = |run: Vec3| {
        run.y
            .atan2((run.x * run.x + run.z * run.z).sqrt())
            .to_degrees()
    };
    let posed = pose.forward(rig);
    angle(posed.positions[fore] - posed.positions[rear])
        - angle(rig.joints[fore].position - rig.joints[rear].position)
}

#[test]
fn the_procedural_walk_lands_toe_up_and_leaves_toe_down() {
    // **#1069.** This drove `gait::step` and `gait::swing_arms` and stopped,
    // never `gait::roll_feet` - so every procedurally-driven body walked
    // with its soles held at their rest attitude: no heel-strike, no
    // toe-off, the whole foot tilting with the shin at full stride. The
    // engine treats the three as one drive sequence and `examples/walkaudit`
    // has always called all three; this had two of them.
    //
    // **Driven through the real pair of systems and read off the `AvatarPose`
    // the body is actually drawn in.** Written first as a loop that called
    // step/swing_arms/plant/roll itself and asserted on that - which proves
    // nothing about this file, because deleting the roll from the system
    // under test leaves such a test passing on its own copy of the
    // sequence. A test that reimplements its subject measures its own
    // arithmetic.
    //
    // The defect was invisible in the app for a separate reason worth
    // recording: the gait only drives a body when the clip library is
    // empty, which on native never happens. It would have appeared the
    // moment #1067 removed the clips, looking like a regression the removal
    // caused. `test_app` ships an empty library, which is exactly the wasm
    // pre-fetch case and the post-#1067 case.
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:ankle-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();

    // Walk the chassis forward. No `LinearVelocity` and no transform
    // propagation here, so the speed the driver reads is the one this moves
    // the `GlobalTransform` by - which is the remote-peer path, and enough
    // to select the gait.
    const STEP_SECS: f32 = 1.0 / 60.0;
    const PACE: f32 = 1.3;
    let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
    for frame in 0..150 {
        let at = Vec3::Z * (PACE * STEP_SECS * frame as f32);
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(&mut app);

        // Only once the gait is actually the source: the first frame has no
        // previous position, so it reads as standing.
        if driver_of(&app, root).source() != Source::Gait {
            continue;
        }
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        for limb in [Limb::HindLeft, Limb::HindRight] {
            let pitch = sole_pitch(&rig, pose, limb);
            lowest = lowest.min(pitch);
            highest = highest.max(pitch);
        }
    }
    assert!(
        lowest < f32::MAX,
        "the gait never drove the body - the test never measured anything"
    );

    // The literature's bands, which the engine's constants are set against:
    // heel-strike ~15-25 degrees toe-up, push-off ~15-20 toe-down. Asserted
    // loosely, because what is guarded here is that the stage RUNS - a sole
    // held flat all cycle reads -0.0 to 0.0 and is a shuffle. What actually
    // arrives through this path is -17.2 to 20.1 degrees, which is
    // `examples/walkaudit`'s own reading upstream: the app is now driving
    // the gait the engine's instrument measures.
    assert!(
        highest > 10.0,
        "the foot never landed toe-up: peak pitch {highest:.1} deg - roll_feet is not running"
    );
    assert!(
        lowest < -10.0,
        "the foot never left toe-down: lowest pitch {lowest:.1} deg - roll_feet is not running"
    );
}

/// Drives one body along `+Z` at a fixed ground speed and reports what the
/// drawn pose did: the widest fore-and-aft split between the feet, and the
/// highest the pelvis rode above its standing height.
///
/// Both are read off the `AvatarPose` the body is actually drawn in rather
/// than recomputed here - a test that reimplements its subject measures its
/// own arithmetic, which is the lesson
/// `the_procedural_walk_lands_toe_up_and_leaves_toe_down` records above.
fn walked_at(metres_per_second: f32) -> (f32, f32) {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:speed-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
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
    let feet: Vec<usize> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .map(|limb| rig.in_zone(symbios_avatar::Zone::Extremity(limb))[0])
        .collect();

    const STEP_SECS: f32 = 1.0 / 60.0;
    let (mut split, mut crest) = (0.0f32, f32::MIN);
    for frame in 0..240 {
        let at = Vec3::Z * (metres_per_second * STEP_SECS * frame as f32);
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(&mut app);
        if driver_of(&app, root).source() != Source::Gait {
            continue;
        }
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        split = split.max((posed.positions[feet[0]].z - posed.positions[feet[1]].z).abs());
        crest = crest.max(posed.positions[pelvis].y - standing);
    }
    assert!(crest > f32::MIN, "the gait never drove the body");
    (split, crest)
}

/// Accelerates one body across the walk-run transition and reports the
/// largest single-frame step the leading contact took **through its own
/// step**, as a fraction of one.
///
/// **Not a distance, and that is the point** (#1071). A foot legitimately
/// travels every frame, and at a run it travels a long way; millimetres
/// cannot separate a body moving fast from a body whose clock was
/// relabelled under it. What a change of gait must not do is move the
/// contact to a different part of its STEP, so the reading is taken on an
/// axis that does not move when the duty does - half for the stance, half
/// for the swing - which is exactly the quantity `phase_matched` preserves
/// and the quantity that jumps when nothing preserves it.
///
/// Taken off the driver's own cycle as the drive actually left it, under
/// the gait the drive actually built, so it measures this file rather than
/// a re-derivation of it.
fn worst_phase_step(from: f32, to: f32, seconds: f32, fps: f32) -> f32 {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:transition-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();
    let feet: Vec<usize> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .map(|limb| rig.in_zone(symbios_avatar::Zone::Extremity(limb))[0])
        .collect();

    let step_secs = 1.0 / fps;
    let frames = (seconds / step_secs) as usize;
    let mut moves: Vec<f32> = Vec::new();
    let mut worst_detail = (0.0f32, 0.0f32, Vec3::ZERO, 0.0f32, false, 0.0f32);
    let mut last_phase: Option<f32> = None;
    let mut phase_jump = (0.0f32, 0.0f32, 0.0f32, false);
    let mut before: Option<Vec<Vec3>> = None;
    let mut at = Vec3::ZERO;
    let mut crossed = (false, false);
    for frame in 0..frames {
        // A ramp in speed, integrated into a position the driver reads its
        // own speed back off - the remote-peer path, and the one that
        // exercises the transition without a velocity component to fake.
        let pace = from + (to - from) * (frame as f32 / frames as f32);
        at += Vec3::Z * (pace * step_secs);
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(step_secs));
        drive_frame(&mut app);
        let driver = driver_of(&app, root);
        if driver.source() != Source::Gait {
            continue;
        }
        // **The speed the DRIVER fed the gait, not a re-derivation from
        // the raw ramp.** Since #1192 the pace the clock advances on is
        // eased, so a gait rebuilt here from the chassis' instantaneous
        // speed crosses the walk-run duty step on a different frame than
        // the driven one did - and a phase read against the wrong duty
        // reported a near-full-step relabel that never reached a body.
        // The module's own rule: measure the subject, not this file's
        // arithmetic.
        let Some(speed) = driver.speed() else {
            continue;
        };
        crossed = (
            crossed.0 || !speed.is_running(),
            crossed.1 || speed.is_running(),
        );
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        let now: Vec<Vec3> = feet.iter().map(|&joint| posed.positions[joint]).collect();
        // Where the leading contact is in its OWN step, on an axis that
        // does not move when the duty does: half for the stance, half for
        // the swing. This is what a change of gait must not relabel.
        let phase = match speed.gait(&rig).phase(0, driver.cycle()) {
            symbios_avatar::anim::gait::Phase::Stance(t) => t * 0.5,
            symbios_avatar::anim::gait::Phase::Swing(t) => 0.5 + t * 0.5,
        };
        if let Some(was) = last_phase {
            let ahead: f32 = (phase - was).rem_euclid(1.0);
            if ahead > phase_jump.0 {
                phase_jump = (ahead, pace, speed.duty(), speed.is_running());
            }
        }
        last_phase = Some(phase);
        if let Some(prev) = &before {
            let step = now
                .iter()
                .zip(prev)
                .map(|(now, before)| now.distance(*before))
                .fold(0.0f32, f32::max);
            if step > worst_detail.0 {
                let which = now
                    .iter()
                    .zip(prev)
                    .max_by(|a, b| a.0.distance(*a.1).total_cmp(&b.0.distance(*b.1)))
                    .expect("two feet");
                worst_detail = (
                    step,
                    pace,
                    (*which.0 - *which.1),
                    speed.duty(),
                    speed.is_running(),
                    driver.cycle(),
                );
            }
            moves.push(step);
        }
        before = Some(now);
    }
    assert!(
        crossed.0 && crossed.1,
        "the sweep never crossed the walk-run transition - it measured one gait"
    );
    assert!(moves.len() > 30, "too few samples to have a median");
    let worst = moves.iter().copied().fold(0.0f32, f32::max);
    let _ = (worst, worst_detail);
    moves.sort_by(f32::total_cmp);
    phase_jump.0
}

/// Walks a body up to speed, stops the chassis dead, and reports the
/// furthest a foot that was BEARING WEIGHT at that moment then slid
/// through the world, in metres.
///
/// A planted contact is pinned to the ground: everything it does out here
/// is a skate. The chassis holds still after the stop, so the world and
/// the body's own frame differ by a constant and a foot's motion in one is
/// its motion in the other.
fn skid_through_a_stop(walk_frames: usize) -> (f32, f32, usize) {
    skid_through_a_decelerating_stop(walk_frames, 0)
}

/// How far a foot standing on the ground slides while the body CHANGES
/// SPEED without ever stopping, in metres.
///
/// **The control is the whole instrument** (#277). A walking body slides
/// its feet a little at the best of times, so a figure from a decelerating
/// walk means nothing until the same body walking at a CONSTANT speed
/// through the same window has been read the same way. Pass `from == to`
/// for that control.
///
/// The body never drops below `IDLE_BELOW`, so the idle never engages and
/// none of #276 is in the path: whatever this measures belongs to the gait.
fn skate_through_a_speed_change(walk_frames: usize, from: f32, to: f32, ramp_frames: usize) -> f32 {
    skate_through(walk_frames, from, to, ramp_frames, None)
}

/// As [`skate_through_a_speed_change`], with an emote optionally laid
/// over the walk for the whole measured window - the system-level half of
/// the #329 adoption: the Bow's vocabulary is the body line, pelvis and
/// hips included, and the promise that the planted soles stay planted
/// through it belongs to the DRIVE (the settle tail plants stance
/// contacts after the overlay, #253's order), which only a full-drive
/// instrument can ask.
fn skate_through(
    walk_frames: usize,
    from: f32,
    to: f32,
    ramp_frames: usize,
    over: Option<Emote>,
) -> f32 {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &stop_test_body(),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();
    // **The SOLE joints, not the ankle** (#277). `extremity_joints` puts the
    // joint the foot hangs from first and the sole points after it, and the
    // ankle is the wrong point to ask: a planted foot rolls heel to toe
    // through its stance, which translates the ankle horizontally while the
    // sole under it has not moved at all. Asking the ankle read 53.5 mm on
    // a body walking at a DEAD CONSTANT speed, which is the roll and not a
    // skate - and it read the same 53.5 at every phase and under every
    // speed change, which is what a measurement of the wrong thing looks
    // like when the wrong thing is deterministic.
    // **And the SOLE POINTS under them, not the joints themselves**
    // (#1082). A sole joint sits above the sole it belongs to, so a foot
    // pitching about a sole point still translates every joint over it:
    // reading the joints billed that roll as a skate and left a flat 10 to
    // 13 mm on every speed, against 3 mm for the points beneath them. This
    // is the same trap the ankle correction above records, one level down.
    // The sole point is the joint's rest position dropped to the ground
    // plane the body was built standing on, carried into the pose by the
    // ankle it hangs from - which is how `roll_feet` itself models a sole.
    let feet: Vec<(usize, Vec<usize>)> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .filter_map(|limb| {
            let joints = rig.extremity_joints(limb);
            let (&ankle, sole) = (joints.first()?, joints.get(1..)?);
            Some((ankle, sole.to_vec()))
        })
        .collect();

    const STEP_SECS: f32 = 1.0 / 60.0;
    let mut at = Vec3::ZERO;
    let frame = |app: &mut App, at: Vec3| {
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(app);
    };
    for _ in 0..walk_frames {
        at += Vec3::Z * (from * STEP_SECS);
        frame(&mut app, at);
    }
    // The emote begins exactly where the measurement does, so the window
    // covers its whole play (1.5 s of the 2 s measured) plus its ending
    // blend.
    if let Some(emote) = over {
        // Through the same `Drive` field the chat path writes, so this asks
        // the driver for a gesture rather than reaching into its state.
        app.world_mut()
            .get_mut::<Drive>(root)
            .expect("a drive")
            .gesture(emote.gesture_name());
    }
    let mut track: Vec<Vec<Vec<Vec3>>> = Vec::with_capacity(120);
    let mut down: Vec<Vec<bool>> = Vec::with_capacity(120);
    for step in 0..120 {
        let speed = if step < ramp_frames {
            let done = (step as f32 + 0.5) / ramp_frames as f32;
            from + (to - from) * done
        } else {
            to
        };
        at += Vec3::Z * (speed * STEP_SECS);
        frame(&mut app, at);
        let driver = driver_of(&app, root);
        let stance: Vec<bool> = {
            let gait = driver.speed().map(|speed| speed.gait(&rig));
            let cycle = driver.cycle();
            [Limb::HindLeft, Limb::HindRight]
                .iter()
                .map(|limb| {
                    gait.as_ref().is_some_and(|gait| {
                        gait.limbs
                            .iter()
                            .position(|which| which == limb)
                            .is_some_and(|index| gait.phase(index, cycle).is_stance())
                    })
                })
                .collect()
        };
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        track.push(
            feet.iter()
                .map(|(ankle, sole)| {
                    sole.iter()
                        .map(|&joint| {
                            // The point of the sole under the joint, carried
                            // by the ankle on a foot of one rigid piece and
                            // by the joint itself on a person's, whose toes
                            // bend at the ball.
                            let by = if rig.build.is_some() { joint } else { *ankle };
                            let rest = rig.joints[joint].position;
                            at + posed.positions[by]
                                + posed.rotations[by]
                                    * (Vec3::new(rest.x, 0.0, rest.z) - rig.joints[by].position)
                        })
                        .collect()
                })
                .collect(),
        );
        down.push(stance);
    }
    assert_eq!(
        driver_of(&app, root).source(),
        Source::Gait,
        "the body must still be walking, or this is measuring a stop"
    );

    // **Each sole point judged while IT is on the ground, against itself.**
    // Two gates, because a stance foot is not one rigid thing: the gait
    // says the FOOT is bearing, and each sole point's own height says
    // whether that point is the one in contact right now. Contact transfers
    // heel to toe through a stance, and a heel that lifts has moved without
    // sliding - so a point is only asked to hold still while it is down.
    //
    // Per point against itself, never the lowest point of the moment: an
    // argmin whose identity moves compares a heel against a toe, which is
    // the reading `Walk::settle` records as a quarter of a metre of
    // correction on flat ground where there were four millimetres.
    const CLEARANCE: f32 = 0.005;
    let mut skate = 0.0f32;
    for which in 0..feet.len() {
        for point in 0..feet[which].1.len() {
            let floor = track
                .iter()
                .map(|frame| frame[which][point].y)
                .fold(f32::MAX, f32::min);
            let mut anchor = None;
            for (frame, stance) in track.iter().zip(&down) {
                let world = frame[which][point];
                if stance[which] && world.y - floor <= CLEARANCE {
                    let from = *anchor.get_or_insert(world);
                    skate = skate.max(Vec3::new(world.x - from.x, 0.0, world.z - from.z).length());
                } else {
                    anchor = None;
                }
            }
        }
    }
    skate
}

/// How far a planted sole may slide at a constant speed, in metres.
///
/// Eight millimetres. The swept figure is 1.4 to 4.1 and the defect this
/// guards against read 16.6 to 17.7 on the same instrument, so this sits
/// between the two rather than just above the passing number.
const STEADY_SKATE_CEILING: f32 = 0.008;

#[test]
fn a_walking_body_holds_its_planted_sole_at_every_pace() {
    // **#278, and the acceptance is the CURVE rather than a figure.** The
    // issue was filed on two speeds - 26.3 mm at 1.4 m/s against 0.8 at
    // 0.7, thirty-three times the skate for twice the pace - and a pair
    // cannot show a shape. Swept, the shape is a THRESHOLD between 1.0 and
    // 1.2 m/s, which is neither the square nor the crouch the issue offered
    // as candidates.
    //
    // Two things were wrong and they have to be told apart, because each
    // accounts for about half of the filed number:
    //
    // ```text
    //   m/s                       0.4   0.7   1.0   1.2   1.4   1.6   1.8
    //   sole JOINTS, unfixed      1.4   0.9  12.7  28.3  25.3  29.4  25.8
    //   sole POINTS, unfixed      1.5   0.9   2.0  16.6  17.5  17.1  17.7
    //   sole POINTS, fixed        3.0   2.8   4.1   3.9   3.6   3.4   1.4
    // ```
    //
    // The first row is what this file used to measure: a sole JOINT sits
    // above the sole it belongs to, so a foot pitching about a point still
    // translates every joint over it, and that added about ten millimetres
    // at every speed (#1082). The second row is the defect itself. The
    // third is with engine #278 landed - `Walk::settle` no longer rolls the
    // ankles when it has not planted, which is what this file was asking
    // for by driving the head with `footing: None` and settling separately.
    //
    // Swept rather than pinned at one pace, which is what the issue asked
    // for: a guard at 1.4 alone would have passed throughout the defect's
    // life at 0.7.
    for metres in [0.4f32, 0.7, 1.0, 1.2, 1.4, 1.6, 1.8] {
        let skate = skate_through_a_speed_change(120, metres, metres, 1);
        assert!(
            skate < STEADY_SKATE_CEILING,
            "at a constant {metres} m/s a planted sole slid {:.1} mm, against a ceiling \
             of {:.1}",
            skate * 1000.0,
            STEADY_SKATE_CEILING * 1000.0
        );
    }
}

#[test]
fn a_bow_over_a_walk_keeps_its_planted_soles() {
    // **The system-level half of the #329 adoption** (the clip-level
    // half, with the reasoning, is in
    // `a_gesture_leaves_the_legs_to_the_locomotion_layer`). The Bow
    // pitches the pelvis and swings the hip sockets, so at the clip
    // level the leg chain moves - and the drive's settle tail then
    // plants the stance contacts after the overlay, which is the
    // promise a walking body actually makes: bow mid-walk, and the
    // sole bearing your weight stays essentially put.
    //
    // The ceiling is NOT the steady-pace one, and the difference is the
    // gesture blend, priced deliberately: a gesture starts and ends
    // through a 0.15 s inertializer (#1068 - dropping it snaps 75-100 mm
    // of joint travel into one frame), and the blend is applied AFTER
    // the settle tail, so through those two windows the drawn foot is a
    // mix of the settled walk and the bowed walk. A wave moves no leg,
    // so its blend dragged nothing; the whole-body bow gives the blend
    // ~13 mm of hip line to mix across, measured 13.9 mm here against
    // 4.1 steady. The guard holds the whole action under 20 mm - a raw
    // uncompensated leg track reads an order of magnitude past that.
    let bowed = skate_through(120, 1.0, 1.0, 1, Some(Emote::Bow));
    assert!(
        bowed < 0.020,
        "bowing over a walk slid a planted sole {:.1} mm, against a ceiling of 20.0 \
         (13.9 measured: the gesture blend's own mixing, see the comment)",
        bowed * 1000.0,
    );
}

#[test]
#[ignore = "probe for #277: does changing speed slide a planted foot"]
fn probe_whether_changing_speed_slides_a_planted_foot() {
    // **Two controls, one per end speed** (#277). A ramp case ENDS at a
    // different speed than it started, and the first run read a
    // decelerating body as skating LESS than the steady one - which says
    // nothing about changing speed and everything about ending up at
    // 0.7 m/s. Without both controls the ramp columns are uninterpretable.
    for walk in [100usize, 110, 120] {
        let fast = skate_through_a_speed_change(walk, 1.4, 1.4, 1);
        let slow = skate_through_a_speed_change(walk, 0.7, 0.7, 1);
        let eased = skate_through_a_speed_change(walk, 1.4, 0.7, 15);
        let quick = skate_through_a_speed_change(walk, 1.4, 0.7, 3);
        let faster = skate_through_a_speed_change(walk, 0.7, 1.4, 3);
        println!(
            "walk {walk}: STEADY 1.4 {:.1} mm, 0.7 {:.1} | 1.4->0.7 slow {:.1} quick {:.1} \
             | 0.7->1.4 quick {:.1}",
            fast * 1000.0,
            slow * 1000.0,
            eased * 1000.0,
            quick * 1000.0,
            faster * 1000.0
        );
    }
}

/// The same, with the chassis brought to rest over `ramp_frames` instead of
/// stopped dead.
///
/// **Because a dead stop is a worst case no player produces.** The chassis
/// is physics-driven and decelerates, so `planar` falls through
/// `IDLE_BELOW` gradually and the gait's own stride shrinks with it on the
/// way down. Whether a hold is worth taking depends entirely on how fast
/// the body is still nominally travelling while it holds, so a governor
/// judged only against an instantaneous stop is judged against the one
/// profile that makes waiting maximally expensive.
fn skid_through_a_decelerating_stop(walk_frames: usize, ramp_frames: usize) -> (f32, f32, usize) {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &stop_test_body(),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    // **The body's seed is pinned, because the figure this reads is a
    // function of it** (#1194). `install_built_body` seeds each body's driver
    // off a process-wide counter, and the idle's seed decides when its
    // settling weight shift fires and which leg it moves first - the exact
    // mechanism (engine #276) that steps the stopped foot home and so the
    // whole of what this measures. Under `cargo test` the counter's value is
    // how many bodies the OTHER tests in the process had made first, which is
    // why the same stop read 58, 63 and 82 mm from one binary depending on
    // the filter (and 58.83 then 58.16 on two runs of the same filter). Seeded
    // here, every phase of the sweep stands on the same idle and every
    // context reads one figure.
    app.world_mut()
        .entity_mut(root)
        .insert(AvatarDriver::seeded(INSTRUMENT_SEED));
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();
    let feet: Vec<usize> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .map(|limb| rig.in_zone(symbios_avatar::Zone::Extremity(limb))[0])
        .collect();

    const STEP_SECS: f32 = 1.0 / 60.0;
    const PACE: f32 = 1.4;
    let mut at = Vec3::ZERO;
    let frame = |app: &mut App, at: Vec3| {
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(app);
    };
    for _ in 0..walk_frames {
        at += Vec3::Z * (PACE * STEP_SECS);
        frame(&mut app, at);
    }
    // Which feet are carrying the body at the instant it stops, and where
    // they are. Asked of the gait the drive is actually running.
    let driver = driver_of(&app, root);
    assert_eq!(driver.source(), Source::Gait, "the body must be walking");
    let gait = Speed::new(&rig, PACE).gait(&rig);
    let planted: Vec<usize> = gait
        .limbs
        .iter()
        .enumerate()
        .filter(|(index, _)| gait.phase(*index, driver.cycle()).is_stance())
        .filter_map(|(_, limb)| {
            [Limb::HindLeft, Limb::HindRight]
                .iter()
                .position(|which| which == limb)
        })
        .collect();
    assert!(!planted.is_empty(), "a walking body has a foot down");
    let ahead = gait.until_handoff(driver.cycle());
    let mut held = 0usize;
    // **World positions, not body-local ones** - `at` is added back in.
    // With a dead stop the two differ by a constant and the distinction
    // does not matter, which is why the original reading could omit it.
    // The moment the chassis is still MOVING during the measurement (the
    // deceleration ramp below), a foot correctly planted in the world
    // travels backward in the body's frame at walking pace, and a
    // body-local reading calls that a skate. It is not one.
    let start: Vec<Vec3> = {
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        planted
            .iter()
            .map(|&foot| at + posed.positions[feet[foot]])
            .collect()
    };

    // Now the chassis stops. The foot that was down must stay where the
    // ground is while the body works out that it has stopped.
    //
    // **Measured within a STANCE EPISODE, not from the stop instant**, and
    // the distinction is the difference between a skate and a step. A
    // planted foot is pinned, so everything it does is a skate - but a foot
    // is only planted while the gait says it is. Under the deceleration
    // ramp the body is still genuinely walking, so the foot this follows
    // completes its stance and then SWINGS, and a reading taken from the
    // stop instant counts that swing: the first version of the ramp read
    // 753.6 mm at a half-second ramp, which is one stride length (731 mm)
    // and not a defect at all.
    //
    // So displacement is reset every time the foot leaves the ground and
    // measured afresh from where it next lands. At a dead stop there is
    // exactly one episode and it begins at the stop, which is why the
    // ratcheted figure is unchanged by this: the harness got stricter
    // somewhere it was never exercised.
    // **Collected, then judged**, because whether a foot was DOWN on a
    // given frame is only knowable against the lowest that foot gets - and
    // that is not known until the window is over. See the verdict below.
    let mut track: Vec<Vec<Vec3>> = Vec::with_capacity(60);
    for held_frame in 0..60 {
        // The deceleration ramp, linear in speed down to rest. Zero
        // `ramp_frames` is the dead stop the ratchet is measured at.
        if held_frame < ramp_frames {
            let left = 1.0 - (held_frame as f32 + 0.5) / ramp_frames as f32;
            at += Vec3::Z * (PACE * STEP_SECS * left);
        }
        frame(&mut app, at);
        if driver_of(&app, root).source() == Source::Gait {
            held += 1;
        }
        // Whether each followed foot is bearing weight THIS frame, asked of
        // the gait the drive is actually running rather than inferred from
        // the foot's height. A body with no gait left is standing, and a
        // standing foot is as pinned as a stance one - that is the interval
        // the blend drags it through, and it is the whole reading.
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        track.push(
            planted
                .iter()
                .map(|&foot| at + posed.positions[feet[foot]])
                .collect(),
        );
    }

    // **A foot ON THE GROUND may not move; a foot in the air may.** That is
    // the whole definition of a skate, it is what a viewer actually sees,
    // and it needs no bookkeeping from the drive - which is the point,
    // because the drive's own answer changed underneath this harness. It
    // used to be enough to ask the gait, treating a body with no gait left
    // as standing on both feet. Since engine #276 an idle deliberately
    // LIFTS an unweighted foot to step it home, and the old rule counted
    // that step as a skate: it read 127 mm and rising across one recovery
    // on a body doing exactly the right thing.
    //
    // Grounded is judged per foot against the lowest that foot reaches in
    // the window, which is where it stands, rather than against a floor
    // height this harness would have to be told.
    const CLEARANCE: f32 = 0.005;
    let mut skid = 0.0f32;
    for which in 0..planted.len() {
        let floor = track
            .iter()
            .map(|frame| frame[which].y)
            .fold(f32::MAX, f32::min);
        let mut anchor = Some(start[which]);
        for frame in &track {
            let world = frame[which];
            if world.y - floor <= CLEARANCE {
                let from = *anchor.get_or_insert(world);
                skid = skid.max(world.distance(from));
            } else {
                anchor = None;
            }
        }
    }
    (skid, ahead, held)
}

#[test]
#[ignore = "probe for engine #266: prints the stop-cost matrix, asserts nothing"]
fn probe_the_stop_cost_against_how_fast_the_body_stopped() {
    for ramp in [0usize, 6, 15, 30] {
        let worst = (100..=130)
            .map(|frames| skid_through_a_decelerating_stop(frames, ramp).0)
            .fold(0.0f32, f32::max);
        let best = (100..=130)
            .map(|frames| skid_through_a_decelerating_stop(frames, ramp).0)
            .fold(f32::MAX, f32::min);
        println!(
            "ramp {:>2} frames ({:.2}s): worst {:.1} mm, best {:.1} mm",
            ramp,
            ramp as f32 / 60.0,
            worst * 1000.0,
            best * 1000.0
        );
    }
}

#[test]
fn a_stop_does_not_skate() {
    // **This was a ratchet on a known defect and is now a guard on a fixed
    // one** (#1071, engine #266 and #276). A body that stopped walking used
    // to blend from mid-stride into a stand, dragging the foot that was
    // bearing its weight - pinned to the ground, so every millimetre of it
    // a skate. It depended entirely on WHEN in the step the body stopped:
    // 15.4 mm near midstance and 297.9 mm at the worst phase.
    //
    // TWO FIXES WERE TRIED ON THE TRANSITION'S TIMING AND BOTH LOST. Hold
    // the change until the next handoff: 351.3 mm. Hold it until the next
    // midstance, which engine #266 proved is the moment the drag is
    // identically zero: 322.2 mm. Neither can win, because a body that
    // holds keeps striding while whatever stopped it has stopped - the WAIT
    // IS ITSELF A SKATE, at about 1.23 m per cycle held on this body, and
    // the best moment only saves 366 mm.
    //
    // What fixed it was not a moment but a mechanism (engine #276): the
    // idle is handed the stance the body arrived in, pins the contacts that
    // were bearing weight, and steps them home one at a time on its own
    // weight shifts - a foot only ever moving while it is unloaded and off
    // the ground.
    //
    // Swept over a whole cycle's worth of stopping phases, because a single
    // phase measures one point of a curve that varies by twenty to one -
    // and the first version of this test did exactly that and read the same
    // 203.2 mm with a wait in and with it out.
    //
    // Measured like for like under the current metric: 225.3 mm before the
    // fix, 35.2 after.
    //
    // **THE THRESHOLD WAS SET FOR CROSS-ENVIRONMENT SPREAD, NOT FOR THE
    // MEASUREMENT, FROM #1182 UNTIL THE 0.5.1 ADOPTION BELOW.** This
    // simulation is deterministic - a fixed seed, a fixed 1/60 s step, no
    // wall clock - and it still read differently depending on where it
    // was COMPILED:
    //
    //     25.4 mm   this repo's dev box (Gentoo-packaged rustc 1.96.1)
    //     35.2 mm   whatever box recorded the figure above
    //     50.1 mm   a GitHub ubuntu-latest runner (official rustup 1.96.1)
    //
    // Same source, same lockfile, same profile; a 2x spread. Rust
    // documents `f32` transcendentals as platform-dependent, and the gait
    // is built out of them, so the rig's arithmetic is only reproducible
    // against a fixed toolchain BUILD, not merely a fixed version. That is
    // #1132's finding - recorded there against terrain and scatter -
    // reaching locomotion.
    //
    // Ruled out while chasing it, so nobody re-runs these: it is not the
    // test profile (dev and test-release agree here), not the floating
    // lockfile (a fresh CI-style resolve reads the same 25.4 mm, and the
    // glam that moved is a different major from the 0.32.1 bevy_math and
    // symbios-avatar actually link), and not in-process interference (the
    // full threaded suite agrees with the test run alone).
    //
    // **TIGHTENED FROM 100 mm AT THE symbios-avatar 0.5.1 ADOPTION, AND
    // THEN TO ONE FIGURE UNDER #1194** (#1183, engine #323/#324). The
    // engine's whole anim path now computes its transcendentals through
    // the pure-Rust `libm`, the same bits on every toolchain build, and
    // the plan was to sit this guard just above the resulting single
    // figure. Tightening is what EXPOSED that the figure was not single
    // even on one box: from one binary it read 62.80 mm alone, 58.16 after
    // the player::rigged:: tests and 82.09 after all of player:: or the
    // full lib suite (CI's exact invocation).
    //
    // That was ONE global, not the two the spread suggested: the
    // process-wide counter `next_room_seed` seeds each body's idle
    // from. Traced per sim (#1194), the skid is a function of the stop
    // phase and the idle seed alone - the same (phase, seed) pair read the
    // same in every context - and the seed was simply how many bodies the
    // process had made before this one: 7..37 alone, and whatever the
    // other tests' interleaving left it at otherwise (the rigged:: filter
    // read 58.83 and then 58.16 on consecutive runs; player:: read 58.83
    // serialised against 82.09 threaded). Phase dominates - two of the 31
    // stopping phases read 55-82 mm and the rest 15-40 - and the seed moves
    // the bad phase by ±25 mm through when the idle's settling shift fires
    // and which leg it takes first. `skid_through_a_decelerating_stop` now
    // stands its body on `INSTRUMENT_SEED`, and every context reads the one
    // figure below.
    //
    // (57.85 rather than the old 25.41 alone is the routing itself: slerp
    // came off glam's per-backend SIMD polynomial and `to_axis_angle`'s
    // atan2 off the platform libm - the arithmetic changed, and
    // reproducible was never going to mean smaller.)
    //
    // So the guard is at 82 mm, 2 mm above the one figure of 0.12.1 and
    // nearly 3-fold below the 225.3 mm regression it exists to catch, and it
    // stays there while the figure sits inside the knife edge's band below -
    //
    //     57.85 mm   alone, after player::rigged::, after all of player::
    //                - one figure on INSTRUMENT_SEED (2026-09-02, this
    //                box, symbios-avatar 0.5.1)
    //     79.94 mm   the same, since symbios-avatar 0.12.1 (#1759)
    //     56.81 mm   since symbios-avatar 0.14.0 (#1801), median 19.24
    //
    // The 0.14 move is the BODY's, not the engine's motion (#1801): engine
    // generation 8 draws Age before Build (#178), and did:plc:stop-test is
    // 38, so its body fat re-rolled from 0.059 to 0.060. The same 0.14.0
    // build with that body fat set back to 0.059 reads 79.94 and 19.07
    // exactly; a thousandth of body fat moved the knife edge below by 23 mm.
    //
    // **The worst phase is a knife edge** (#1759, engine #363). It is the
    // stop after 127 frames, where the hand-over to the idle is chaotic in
    // the moment it lands: on 0.12.0 it read 55.69 mm, under the 57.85 of
    // the stop after 103 frames that was then the worst, and a walk up to six
    // parts in a million faster or slower read anything from 56 to 87 mm
    // there (the engine's own copy of this instrument). Since 0.12.1 the
    // walk's clock carries the velocity this harness differences from its
    // positions, a few millionths of a cycle away by the stop, and that phase
    // reads 79.94 where the other thirty move by about half a millimetre at
    // most. A change that moves the figure inside that band has moved the
    // sample, not the stop - so the median of the thirty-one stops is held as
    // well, which a regression lifting the ordinary phases moves and a knife
    // edge cannot: 19.07 mm, and 19.24 since 0.14.0's body fat (#1801).
    //
    // If CI reads past it, read the printed figure against that line: a
    // millimetre or two is an unroutable `bevy_math`/`avian` glam site
    // (#1183/#323's controlled experiments), anything from the high 50s to
    // the high 80s is the knife edge or a body standing on an unpinned seed,
    // and the pre-fix regime reads hundreds.
    let mut skids: Vec<f32> = (100..=130)
        .map(|frames| skid_through_a_stop(frames).0)
        .collect();
    let worst = skids.iter().copied().fold(0.0f32, f32::max);
    skids.sort_by(f32::total_cmp);
    let median = skids[skids.len() / 2];
    // The reading itself, so every run records its figure instead of only
    // its verdict - the silent environment margin was #1183's complaint,
    // and the figure-per-context table on #1194 only exists because a run
    // printed one.
    println!(
        "worst stop skid: {:.2} mm, median {:.2} mm",
        worst * 1000.0,
        median * 1000.0
    );
    assert!(
        worst < 0.082,
        "a foot standing on the ground slid {:.1} mm through a stop, against 56.81 mm \
         on INSTRUMENT_SEED in every process context (#1194, #1759, #1801) and 225.3 mm before \
         engine #276 - a millimetre or two is an unroutable glam site (#1183/#323), \
         the high 50s to the high 80s is the 127-frame knife edge or a body standing on \
         an unpinned seed, and the pre-fix regime reads hundreds.",
        worst * 1000.0
    );
    assert!(
        median < 0.03,
        "the median stop slid a standing foot {:.1} mm, against 19.24 mm on \
         INSTRUMENT_SEED (#1759, #1801): the ordinary stopping phases have regressed",
        median * 1000.0
    );
}

#[test]
fn crossing_the_walk_run_boundary_does_not_relabel_the_clock() {
    // **#1071's item 3, and the defect it removes is invisible in a
    // number and obvious in a body.** The duty falls all the way along
    // the speed axis and STEPS at the transition - about 0.55 to 0.35 -
    // so a cycle fraction handed across unchanged means a different part
    // of the step on the other side, and a foot in mid-swing arrives
    // planted. `transition::carry_cycle` maps it exactly.
    //
    // Asked the only way a discontinuity can be told from a fast motion:
    // sample twice as finely and see whether the largest step halves.
    // Measured on this body, accelerating 1.4 -> 3.2 m/s over three
    // seconds, as the largest step the leading contact takes through its
    // own step between two frames:
    //
    //   without the carry   0.121, 0.112, 0.108  at 60, 120, 240 fps
    //   with it             0.050, 0.025, 0.013
    //
    // The first converges on a tenth of a step that no amount of sampling
    // removes, at pace 1.72 m/s and duty 0.350 - the transition frame
    // itself. The second is exactly the cadence and halves with it.
    let steps: Vec<f32> = [60.0, 120.0, 240.0]
        .into_iter()
        .map(|fps| worst_phase_step(1.4, 3.2, 3.0, fps))
        .collect();
    // Six tenths rather than a half: halving is what a smooth motion does
    // exactly, and the slack is for where two samplings straddle the peak
    // differently.
    for pair in steps.windows(2) {
        assert!(
            pair[1] <= pair[0] * 0.6,
            "the leading contact's phase stepped {:.4} of a step and then {:.4} at twice \
             the frame rate - a step that does not halve when the sampling doubles is a \
             cliff, and the clock was relabelled under the body",
            pair[0],
            pair[1],
        );
    }
}

#[test]
fn a_faster_body_takes_a_longer_step_and_eventually_leaves_the_ground() {
    // **#1070, and the defect it removes is a one-liner with a long shadow.**
    // This file pinned the stride at `Stride::for_body(rig, 1.0)` and
    // expressed speed by bending the CADENCE alone, so a sprinting avatar
    // took a stroller's step very quickly. Everything scaled by the stride
    // inherited that: the trunk lean is scaled by the stride against the
    // legs taking it, and with the stride pinned that ratio never moved, so
    // #239's new lean was a constant in the app.
    //
    // Now the speed axis answers all of it (symbios-avatar #240): a faster
    // body takes a LONGER step, and past the Froude number where the
    // inverted pendulum stops working it runs rather than speed-walking.
    // Both are read off the drawn pose.
    let (slow_split, slow_crest) = walked_at(1.0);
    let (brisk_split, _) = walked_at(1.8);
    let (_, fast_crest) = walked_at(3.0);

    // **Both samples are walks, and that is deliberate.** A foot's split is
    // its EXCURSION - how far it slides back under the body across one
    // stance - and that legitimately FALLS when the body starts running,
    // because a running foot is down for a third of the cycle instead of
    // two thirds. Comparing a walk against a run here reads the gait change
    // as a shorter stride and asserts the opposite of the truth.
    assert!(
        brisk_split > slow_split * 1.15,
        "a body at 1.8 m/s split its feet {brisk_split:.3} m against {slow_split:.3} at \
         1.0 - the stride is still pinned"
    );
    // A walking body never rises above its standing height; a running one
    // is a projectile between steps and does. That is the cleanest sign in
    // the drawn pose that the gait changed on its own.
    assert!(
        slow_crest <= 1e-3,
        "a walking body rode {:.1} mm above standing height",
        slow_crest * 1000.0
    );
    assert!(
        fast_crest > 0.005,
        "a body at 3 m/s never left the ground: crest {:.1} mm - it is still walking",
        fast_crest * 1000.0
    );
}

#[test]
fn a_chat_keyword_gestures_the_sender_and_nobody_else() {
    // #1068. The request names a chassis; every OTHER body in the room has
    // to stay still, which is the property that makes this readable as
    // "that person waved" rather than as the room twitching.
    let mut app = test_app();
    let (sender, sender_body) = chassis_with_body(&mut app);
    let (_bystander, bystander_body) = chassis_with_body(&mut app);

    let request = crate::player::emote::request_for(sender, "hello everyone")
        .expect("\"hello\" asks for a greeting");
    app.world_mut().write_message(request);
    app.world_mut()
        .run_system_once(start_emotes)
        .expect("start_emotes runs");

    // Read off the `Drive` rather than off a driver: these two roots carry
    // no built body, so nothing drives them and the request is still sitting
    // where `start_emotes` put it - which is exactly the claim, that the
    // request reached one body and not the other.
    let gestured = |app: &App, body: Entity| {
        app.world()
            .entity(body)
            .get::<Drive>()
            .expect("the body keeps its drive")
            .gesture
            .is_some()
    };
    assert!(gestured(&app, sender_body), "the sender should gesture");
    assert!(
        !gestured(&app, bystander_body),
        "a body the request did not name must not gesture"
    );
}

#[test]
fn a_flood_of_keywords_gestures_once() {
    // The rate limit, and the reason it is measured from the START of a
    // gesture: a peer pasting "hi hi hi" must wave once and then stand
    // there. All three requests are delivered in one run, so this also
    // covers two keywords arriving in the same frame.
    //
    // **On a real body and through the real pair of systems since #1171**,
    // because the cooldown went upstream with the rest of the state machine
    // and a driver only exists where a body does. The claim is unchanged and
    // it is still this app's to make - the request path has to hand a flood
    // over in a way that spends the cooldown exactly once. Asserted on
    // PLAYBACK PROGRESS, which is the one thing a restart cannot fake: a
    // gesture that began again would read zero seconds in.
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:flood-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let body = roots.single(app.world()).expect("one rigged root");

    // One frame: say these words, then drive.
    let say = |app: &mut App, words: &[&str]| {
        for text in words {
            let request = crate::player::emote::request_for(chassis, text).expect("asks");
            app.world_mut().write_message(request);
        }
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.world_mut()
            .run_system_once(start_emotes)
            .expect("start_emotes runs");
        drive_frame(app);
    };

    say(&mut app, &["hi", "hello again", "hey"]);
    let (name, began) = driver_of(&app, body)
        .gesture()
        .expect("the first keyword should gesture");
    assert_eq!(name, "Greeting", "all three words ask for the same wave");

    // Let it play a little - a quarter of a second, well inside both the
    // gesture's second and a half and the cooldown's two seconds.
    for _ in 0..24 {
        say(&mut app, &[]);
    }
    let playing = driver_of(&app, body)
        .gesture()
        .expect("the gesture is still running")
        .1;
    assert!(
        playing > began,
        "the gesture never advanced, so a restart would be invisible"
    );

    say(&mut app, &["hi", "hey"]);
    let after = driver_of(&app, body)
        .gesture()
        .expect("the gesture is still running")
        .1;
    assert!(
        after > playing,
        "a keyword inside the cooldown restarted the gesture from the top: \
         {playing:.3} s in, then {after:.3} s"
    );
}

#[test]
fn a_gesture_leaves_the_legs_to_the_locomotion_layer() {
    // **The load-bearing claim of the emote layer** (#1068): a gesture
    // plays over a walk rather than replacing it, so the joints that
    // carry the body must come out of the application untouched while the
    // upper body takes it. Without this a wave while walking would stand
    // the body still and slide its feet along the ground.
    //
    // Under the clips this was `overlay_gesture`'s rule, enforced with a
    // joint mask; since #1067 it is a property of the goal-space format -
    // a clip writes only the parts its tracks address - and THIS is the
    // test that keeps it one: the engine is free to add tracks to a
    // gesture, and one that grows a leg or root track fails here before
    // a walking body ever slides a foot.
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:emote-test"),
        &symbios_avatar::AvatarConfig {
            atlas: 64,
            ..Default::default()
        },
    )
    .expect("the default body builds");
    let rig = &avatar.rig;

    // A walk pose, so the legs hold something a gesture could destroy.
    let mut walking = Pose::rest(rig);
    let speed = Speed::new(rig, 1.4);
    let gait = speed.gait(rig);
    let stride = speed.stride(rig);
    gait::step(rig, &mut walking, &gait, &stride, 0.25, |_| None);
    gait::swing_arms(rig, &mut walking, &gait, &stride, 0.25);

    // Compared by DOT rather than by `Quat::angle_between`, which is
    // `acos` of the dot and so loses all its precision exactly where this
    // test looks: acos(0.9999999) is already 3.4e-4, so two bit-identical
    // rotations read as a third of a milliradian apart and every carrying
    // joint failed.
    let apart = |a: Quat, b: Quat| 1.0 - a.dot(b).abs();
    // Judged against the rig's own zones - the same question
    // `gait::swing_arms` asks to decide which limbs are legs, so a body
    // plan nobody has written yet answers it correctly too.
    //
    // **The contract moved with engine 0.5 (#329), and this guard moved
    // with its meaning.** It used to demand the pelvis and every leg
    // joint's LOCAL rotation stay bit-identical, which was true of the
    // folded 0.4 bow and is exactly what #329 removed: a bow is one
    // ankle-to-crown line now, so the gesture pitches the pelvis - hip
    // extension - and counter-rotates the limbs so the legs keep the pose
    // the step authored. What the locomotion layer actually owns is WHERE
    // THE LEGS ARE: every joint a ground contact hangs its chain on must
    // stay put in space, which a leg track without compensation cannot
    // fake and the distributed bow preserves by construction.
    let carried: Vec<usize> = rig
        .ground_contacts()
        .into_iter()
        .flat_map(|limb| {
            [
                symbios_avatar::Zone::UpperLimb(limb),
                symbios_avatar::Zone::LowerLimb(limb),
                symbios_avatar::Zone::Extremity(limb),
            ]
        })
        .flat_map(|zone| rig.in_zone(zone))
        .collect();
    assert!(
        carried.len() > 3,
        "a biped should carry itself on more than {} joints",
        carried.len()
    );
    let planted = walking.forward(rig);

    // Every emote in the roster, over the same walk, at three points of
    // its play - the claim is about the set, not about the wave, and a
    // track added to any one of them is exactly what this exists to
    // catch. Mid-gesture alone would miss a key that returns to zero by
    // the middle.
    for emote in Emote::ALL {
        let clip = gesture::by_name(emote.gesture_name()).expect("the roster covers it");
        for through in [0.25, 0.5, 0.9] {
            let mut posed = walking.clone();
            clip.apply(rig, &mut posed, through);
            assert_eq!(
                posed.translation, walking.translation,
                "{emote:?} moved the root at {through} - a Root track has no \
                 business in an emote"
            );
            let gestured = posed.forward(rig);
            // The Bow is the one emote whose vocabulary is the whole body
            // line (engine #329): it pitches the pelvis - hip extension -
            // which swings the hip sockets on an arc, so its leg chain
            // legitimately translates ~13 mm at the clip level. The
            // planted feet are the SYSTEM's promise, not the clip's: the
            // settle tail plants stance contacts after the overlay (#253
            // order), guarded through the full drive by
            // `a_bow_over_a_walk_keeps_its_planted_soles`. What the clip
            // level still owes is a ceiling - a raw leg track without the
            // distribution's compensation swings a foot by hundreds of
            // millimetres, and that must never come back.
            let allowance = if emote == Emote::Bow { 5e-2 } else { 2e-3 };
            for &joint in &carried {
                let moved = gestured.positions[joint].distance(planted.positions[joint]);
                assert!(
                    moved < allowance,
                    "joint {joint} ({:?}) carries the body and {emote:?} moved it \
                     {:.1} mm at {through} - a leg belongs to the locomotion layer",
                    rig.joints[joint].zone,
                    moved * 1000.0
                );
            }
            let upper_moved = (0..posed.rotations.len())
                .filter(|&joint| !carried.contains(&joint))
                .filter(|&joint| apart(posed.rotations[joint], walking.rotations[joint]) > 1e-6)
                .count();
            if through == 0.5 {
                assert!(
                    upper_moved > 0,
                    "{emote:?} changed nothing at all mid-play - the gesture is not \
                     applying"
                );
            }
        }
    }
}

#[test]
fn kick_starts_one_build_and_tears_down_when_the_body_stops_being_rigged() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    let resolved = ResolvedRig {
        body: engine_default_for_did("did:plc:rigged-test"),
        attachments: Vec::new(),
    };
    app.insert_resource(LiveAvatarRecord(rigged_record(resolved)));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();

    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    let build = app.world().get::<RiggedBuild>(chassis);
    assert!(build.is_some(), "a resolved rigged body kicks a build");

    // A second pass must not stack a second task.
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(app.world().get::<RiggedBuild>(chassis).is_some());

    // Switching the record back to a generator body drops the build and
    // every rigged residue. (The dropped task cancels with it.)
    app.insert_resource(LiveAvatarRecord(AvatarRecord::default_for_seed(7)));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(app.world().get::<RiggedBuild>(chassis).is_none());
    assert!(app.world().get::<RiggedApplied>(chassis).is_none());
}

/// #1135: once a body is standing at the full atlas under the record it
/// was built from, the per-frame `AvatarRecord` deep compare stops.
///
/// Sequence: a chassis with a rigged record, its full-atlas body already
/// installed, and no editing going on - a peer standing in a room, which
/// is the state a session spends nearly all of its frames in.
#[test]
fn a_standing_full_atlas_body_latches_out_of_the_per_frame_compare() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    let body = engine_default_for_did("did:plc:rigged-test");
    let resolved = ResolvedRig {
        body: body.clone(),
        attachments: Vec::new(),
    };
    app.insert_resource(LiveAvatarRecord(rigged_record(resolved)));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            // What a landed full-atlas build leaves behind.
            RiggedApplied {
                record: body,
                atlas: symbios_avatar::AvatarConfig::default().atlas,
                hat: None,
            },
        ))
        .id();
    // …under a root, which is the other half of "already standing".
    app.world_mut()
        .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)));

    // First pass reconciles and latches; it must not kick a build.
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_none(),
        "a matching full-atlas body must not be rebuilt"
    );
    assert!(
        app.world().get::<RiggedSteady>(chassis).is_some(),
        "a reconciled chassis did not latch - the deep compare runs every frame"
    );

    // Standing still keeps the latch.
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(app.world().get::<RiggedSteady>(chassis).is_some());
    assert!(app.world().get::<RiggedBuild>(chassis).is_none());
}

/// And the latch releases on a record edit, which is the failure a
/// cheaper gate would ship: an avatar that stops following its own
/// editor.
#[test]
fn editing_the_record_releases_the_latch_and_kicks_a_rebuild() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    let body = engine_default_for_did("did:plc:rigged-test");
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: body.clone(),
        attachments: Vec::new(),
    })));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            RiggedApplied {
                record: body,
                atlas: symbios_avatar::AvatarConfig::default().atlas,
                hat: None,
            },
        ))
        .id();
    app.world_mut()
        .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("latching pass");
    assert!(app.world().get::<RiggedSteady>(chassis).is_some());

    // A different body under the same chassis - an editor slider, or a
    // peer's next broadcast.
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: engine_default_for_did("did:plc:someone-else"),
        attachments: Vec::new(),
    })));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_some(),
        "the record changed and no rebuild was kicked - the latch swallowed the edit"
    );
}

/// Putting a hat on is owed a build though the body's own record stays as it
/// is: the hair is grown to lie flat under it. Anything worn elsewhere is not.
#[test]
fn putting_on_a_hat_kicks_a_rebuild_and_a_satchel_does_not() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let body = engine_default_for_did("did:plc:rigged-test");
    for (slug, hat) in [
        ("satchel", None),
        ("headlamp_helmet", Some(symbios_avatar::Hat::Cap)),
    ] {
        let piece = crate::catalogue::by_slug(slug).expect("a catalogue piece");
        let mut app = test_app();
        app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
            body: body.clone(),
            attachments: vec![crate::pds::avatar::ResolvedAttachment {
                rkey: slug.into(),
                record: crate::pds::AttachmentRecord::with_fit(
                    piece.build("did:plc:rigged-test"),
                    piece.wear_socket().expect("a piece to wear"),
                    piece.wear_fit(),
                ),
            }],
        })));
        let chassis = app
            .world_mut()
            .spawn((
                LocalPlayer,
                Transform::default(),
                GlobalTransform::default(),
                RiggedApplied {
                    record: body.clone(),
                    atlas: symbios_avatar::AvatarConfig::default().atlas,
                    hat: None,
                },
            ))
            .id();
        app.world_mut()
            .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)));
        app.world_mut()
            .run_system_once(kick_rigged_builds)
            .expect("runs");
        assert_eq!(
            app.world()
                .get::<RiggedBuild>(chassis)
                .map(|build| build.hat),
            hat.map(Some),
            "{slug}"
        );
    }
}

/// The settle ladder (#1059) is time-driven with no record change behind
/// it, so a DRAFT-atlas body must keep being re-evaluated. This is the
/// case the issue warns a pure `Changed<>` gate would break, and the
/// reason the latch requires the full atlas rather than merely a match.
#[test]
fn a_draft_atlas_body_does_not_latch_so_the_settle_rung_still_arrives() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    let body = engine_default_for_did("did:plc:rigged-test");
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: body.clone(),
        attachments: Vec::new(),
    })));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            RiggedApplied {
                record: body,
                atlas: DRAFT_ATLAS,
                hat: None,
            },
        ))
        .id();
    app.world_mut()
        .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)));

    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedSteady>(chassis).is_none(),
        "a draft-atlas body latched - its full-atlas rung is owed on a TIMER, \
         and a latched chassis would never look at the clock again"
    );
    // With no `RiggedSettle` stamped, `settled` is true immediately, so
    // the full-atlas rung is owed right now and gets kicked.
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_some(),
        "the settle ladder's full-atlas rung was never claimed"
    );
}

#[test]
fn a_landed_body_hangs_off_an_offset_root_and_drives_to_a_pose() {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();

    // Built directly at a draft atlas: the test owns the build so it can
    // afford one, and `install_built_body` is exactly what landing runs.
    let engine_record = engine_default_for_did("did:plc:rigged-test");
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_record,
        &symbios_avatar::AvatarConfig {
            atlas: 128,
            ..Default::default()
        },
    )
    .expect("the seeded default engine body builds");
    let offset = 0.9;
    // `Avatar` withholds `Clone` on purpose (megabytes of texture), and a
    // closure system must be `FnMut` - so the one build is taken out of an
    // `Option` on the single run.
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
        .query_filtered::<(Entity, &Transform, &ChildOf), With<RiggedRoot>>();
    let (root, transform, child_of) = roots.single(app.world()).expect("one rigged root");
    assert_eq!(child_of.parent(), chassis);
    assert!(
        (transform.translation.y + offset).abs() < 1e-6,
        "the ground plane sits half the collider below the chassis centre"
    );
    assert!(
        !app.world()
            .get::<bevy_symbios_avatar::AvatarJoints>(root)
            .expect("joints spawned")
            .0
            .is_empty()
    );

    // Drive one frame: zero speed is the Idle source (#1067), which must
    // still write a pose - the body breathes and the blink is alive.
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(16));
    drive_frame(&mut app);
    assert!(app.world().get::<AvatarPose>(root).is_some());
    assert!(app.world().get::<AvatarClosure>(root).is_some());
}

/// What one driven jump did, read off the drawn body.
struct Jumped {
    /// Whether the walk cycle ever advanced while the body was in flight.
    marched: bool,
    /// Whether a foot was ever at the floor while the body was in flight.
    planted: bool,
    /// How high the lowest foot got at the apex, in metres.
    highest: f32,
    /// Whether the landing was ever reached.
    landed: bool,
    /// How far the root sank below its standing height during the landing.
    sank: f32,
    /// How far the lowest foot went under the floor during the landing.
    buried: f32,
}

/// Drives one body through a whole jump on a chassis that moves the way
/// avian moves one - an impulse, then gravity, caught by a floor `ledge`
/// metres below the one it left - and reports what the drawn body did: whether the walk cycle ever advanced in the air,
/// whether a foot was ever planted in the air, how far the lowest foot
/// rose at the apex, and whether the landing was ever reached.
fn jumped(launch: f32, ledge: f32) -> Jumped {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:leap-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();
    let feet: Vec<usize> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .map(|limb| rig.in_zone(symbios_avatar::Zone::Extremity(limb))[0])
        .collect();

    const STEP_SECS: f32 = 1.0 / 60.0;
    const GRAVITY: f32 = 9.81;
    // Walk in first, so the body is in a gait when it leaves the ground
    // and the walk cycle has something to advance.
    let mut at = Vec3::ZERO;
    let frame = |app: &mut App, at: Vec3| {
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(app);
    };
    for _ in 0..90 {
        at += Vec3::Z * (1.4 * STEP_SECS);
        frame(&mut app, at);
    }

    // The jump: the chassis rises and falls under gravity, travelling
    // forward all the while, and is caught at the height it left.
    // The floor the body arrives on, which for a step off a ledge is
    // below the one it left.
    let landing_y = at.y - ledge;
    let mut vertical = launch;
    let (mut marched, mut planted, mut highest, mut landed) = (false, false, f32::MIN, false);
    // How far the drawn ROOT sank below where it stands, and how far the
    // lowest foot went under the floor, once the body was back on it.
    let (mut sank, mut buried) = (0.0f32, 0.0f32);
    for _ in 0..600 {
        vertical -= GRAVITY * STEP_SECS;
        at += Vec3::new(0.0, vertical * STEP_SECS, 1.4 * STEP_SECS);
        let caught = at.y <= landing_y;
        if caught {
            at.y = landing_y;
            vertical = 0.0;
        }
        let before = driver_of(&app, root).cycle();
        frame(&mut app, at);
        let driver = driver_of(&app, root);
        let source = driver.source();
        let airborne = driver.airborne();
        let in_flight =
            airborne.is_some_and(|air| !air.leap.stage_at(&rig, air.elapsed).is_grounded());
        landed |= airborne.is_some_and(|air| air.landed);
        if in_flight {
            marched |= (driver.cycle() - before).abs() > 1e-6;
            let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
            let posed = pose.forward(&rig);
            let lowest = feet
                .iter()
                .map(|&joint| posed.positions[joint].y)
                .fold(f32::MAX, f32::min);
            highest = highest.max(lowest);
            // A foot at the floor while the body is in the air is a foot
            // the plant grabbed.
            planted |= lowest.abs() < 1e-4;
        }
        if airborne.is_some_and(|air| air.landed) {
            let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
            sank = sank.max(-pose.translation.y);
            let posed = pose.forward(&rig);
            let lowest = feet
                .iter()
                .map(|&joint| posed.positions[joint].y)
                .fold(f32::MAX, f32::min);
            buried = buried.max(-lowest);
        }
        // Once the body has landed and stood up, the jump is over.
        if caught && source != Source::Leap && landed {
            break;
        }
    }
    assert!(highest > f32::MIN, "the body never went airborne at all");
    Jumped {
        marched,
        planted,
        highest,
        landed,
        sank,
        buried,
    }
}

#[test]
fn a_body_in_the_air_does_not_march_or_plant_a_foot() {
    // **#1072, and the apex is the whole of it.** This file called a body
    // airborne when |v_y| exceeded 3.5 m/s, which is TRUE at launch, FALSE
    // through the middle of the jump - at the apex the vertical speed is
    // zero, which is the most airborne a body ever is - and true again on
    // the way down. So the walk cycle resumed and the feet were planted at
    // the top of every jump. Airborne had to become a state.
    //
    // Driven at the preset's own launch speed: 450 N·s of impulse on an
    // 80 kg humanoid is 5.6 m/s, which is a 1.6 m apex and 1.15 s of
    // flight - a long time to be marching.
    let jump = jumped(5.6, 0.0);
    let Jumped {
        marched,
        planted,
        highest,
        landed,
        ..
    } = jump;
    assert!(
        !marched,
        "the walk cycle advanced while the body was in the air"
    );
    assert!(
        !planted,
        "a foot was planted on the floor while the body was in the air"
    );
    // The tuck: the engine draws the feet up a fifth of the leg's reach at
    // mid-flight, so a foot at the apex sits well above where it stands.
    assert!(
        highest > 0.05,
        "the feet never drew up under the body: the highest the lowest \
         foot reached was {:.1} mm above the floor",
        highest * 1000.0
    );
    assert!(landed, "the leap never reached its landing");
}

#[test]
fn a_landing_bends_the_legs_and_does_not_bury_the_body() {
    // **#1073, reported as 'the landings end up underground' and it was.**
    // A landing was built as `Leap::falling(drop)`, whose height carries
    // `-drop` for the whole stage - because in the engine's model the body
    // really is that much lower, having landed on a floor below the one it
    // left. Here the chassis has already carried it down, so the two added
    // and the root went under by the entire fall height: 1.6 m on the
    // preset's own jump. The legs then could not reach up to the floor and
    // the body stayed buried through the landing.
    //
    // Two readings, both of the symptom rather than of the arithmetic
    // behind it: how far the ROOT sank, which must be a leg compressing
    // and no more, and how far the lowest FOOT went under the floor, which
    // must be nothing.
    let jump = jumped(5.6, 0.0);
    assert!(jump.landed, "the leap never reached its landing");
    // The engine clamps a leg to `MAX_SQUASH` = 0.45 of its own reach, and
    // this body's legs are about 0.9 m, so half a metre is past anything a
    // landing can legitimately ask for and nowhere near the 1.6 m the bug
    // produced.
    assert!(
        jump.sank < 0.5,
        "the root sank {:.0} mm into the floor on landing - a leg compressing \
         cannot account for that",
        jump.sank * 1000.0,
    );
    assert!(
        jump.buried < 0.01,
        "a foot ended {:.0} mm under the floor on landing",
        jump.buried * 1000.0,
    );
    // And the landing must actually be a landing: a body that absorbs
    // nothing has not bent its legs at all.
    assert!(
        jump.sank > 0.02,
        "the root sank {:.0} mm - the landing is not absorbing anything",
        jump.sank * 1000.0,
    );
}

#[test]
fn stepping_off_a_ledge_flies_before_it_lands() {
    // The second defect in the same line (#1073). A body that walks off an
    // edge never launches, and `Leap::new(0.0)` has a flight of
    // `(0 + sqrt(0)) / g` - zero - so `stage_at` divided by an epsilon and
    // reported a LANDING from the first airborne frame: feet planted in
    // mid-air, all the way down. Built from the speed instead, a fall gets
    // a real arc.
    //
    // Driven with no launch at all, which is the case the jump test cannot
    // see because its launch is 5.6 m/s.
    // Two metres down, and no push off the edge at all.
    let fall = jumped(0.0, 2.0);
    assert!(
        !fall.planted,
        "a foot was planted in mid-air while the body was falling"
    );
    assert!(
        !fall.marched,
        "the walk cycle advanced while the body was falling"
    );
    assert!(fall.landed, "the fall never reached its landing");
    assert!(
        fall.buried < 0.01,
        "a foot ended {:.0} mm under the floor after a fall",
        fall.buried * 1000.0,
    );
}

/// Drives one body through deep water at `pace` and reports what the drawn
/// body did: whether a foot was ever planted, and how far the trunk was
/// pitched onto its front at the end.
///
/// **No walk-cycle reading here, deliberately.** The driver's cycle is
/// the stroke's clock while a body is swimming, so it advancing proves
/// nothing either way; what says no gait ran is the source assertion
/// inside the loop and the planted foot below it.
///
/// The pitch is read as the angle between the body's own long axis - root
/// to head on the posed skeleton - and the world's vertical, so it is a
/// property of the drawn body rather than a number handed back by the
/// thing under test.
fn swam(pace: f32) -> (bool, f32) {
    let mut app = test_app();
    // A pond whose surface is well above the body: a chassis at y = 0 with
    // a 1.8 m capsule has its head at 0.9, so a surface at 5 m is
    // unambiguously deep water.
    app.insert_resource(crate::water::WaterSurfaces {
        planes: vec![crate::water::WaterPlane {
            world_from_local: Transform::from_xyz(0.0, 5.0, 0.0),
            local_half_extents: Vec2::splat(200.0),
            flow_strength: 0.0,
            owner: crate::water::WaterPlane::NO_OWNER,
            cells: None,
            depth: None,
            withheld: false,
        }],
    });
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:swim-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();
    let feet: Vec<usize> = [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .map(|limb| rig.in_zone(symbios_avatar::Zone::Extremity(limb))[0])
        .collect();
    let pelvis = rig
        .joints
        .iter()
        .position(|joint| joint.parent.is_none())
        .expect("a root joint");
    let head = *rig
        .in_zone(symbios_avatar::Zone::Head)
        .first()
        .expect("a head");

    const STEP_SECS: f32 = 1.0 / 60.0;
    let mut at = Vec3::ZERO;
    let mut planted = false;
    let mut pitch = 0.0f32;
    for _ in 0..180 {
        at += Vec3::Z * (pace * STEP_SECS);
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(&mut app);
        assert_eq!(
            driver_of(&app, root).source(),
            Source::Swim,
            "a body under the surface must be swimming"
        );
        let pose = &app.world().get::<AvatarPose>(root).expect("a pose").0;
        let posed = pose.forward(&rig);
        planted |= feet
            .iter()
            .any(|&joint| posed.positions[joint].y.abs() < 1e-4);
        let along = posed.positions[head] - posed.positions[pelvis];
        pitch = along
            .normalize_or(Vec3::Y)
            .dot(Vec3::Y)
            .clamp(-1.0, 1.0)
            .acos();
    }
    (planted, pitch.to_degrees())
}

#[test]
fn a_swimming_body_treads_at_rest_and_lies_down_to_travel() {
    // **#1074.** The controller has had three water modes since the
    // humanoid locomotion work and the animation layer knew about none of
    // them: a body crossing a pond walked through it, striding at whatever
    // its horizontal speed implied.
    //
    // The engine's swim is one axis from a tread to a crawl, so the claim
    // worth guarding is that BOTH ends arrive: a body holding station
    // hangs upright and sculls, and a travelling one lies along the water.
    // A caller that pinned the effort would get one of the two and pass any
    // test that only looked at the other.
    let (planted, upright) = swam(0.0);
    assert!(!planted, "a treading body planted a foot on the bottom");
    // Full effort on this body is 0.7 of its length a second - about 1.2
    // m/s - so 1.4 is comfortably prone.
    let (_, prone) = swam(1.4);
    assert!(
        upright < 25.0,
        "a body treading water hung {upright:.0} deg off vertical - a tread \
         is upright"
    );
    assert!(
        prone > 60.0,
        "a body swimming at 1.4 m/s lay {prone:.0} deg off vertical - a \
         crawl lies along the water"
    );
}

#[test]
fn a_standing_body_breathes_instead_of_freezing() {
    // **The statue regression, which is what #1067 risked.** Under the
    // clips a standing body played Idle_A; with them gone the replacement
    // is the engine's idle (#246), and the failure mode of forgetting to
    // wire it is silent: `Rest` writes a perfectly valid pose every frame
    // - the same one, forever. So the guard is change over time, read off
    // the drawn pose: a breathing body's joints move between frames a
    // second apart, a statue's do not. Blinking cannot satisfy it - the
    // eyes are geometry closure, not pose rotations.
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:idle-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");

    // The chassis never moves; the body is standing. Sampled once a
    // second for several seconds, because a breath is slow - adjacent
    // 16 ms frames of a breathing body are nearly identical too.
    let mut samples: Vec<Pose> = Vec::new();
    for frame in 0..240 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        drive_frame(&mut app);
        if frame % 60 == 0 {
            samples.push(
                app.world()
                    .get::<AvatarPose>(root)
                    .expect("a pose")
                    .0
                    .clone(),
            );
        }
    }
    assert_eq!(
        driver_of(&app, root).source(),
        Source::Idle,
        "a standing body's source must be the idle"
    );
    let apart = |a: Quat, b: Quat| 1.0 - a.dot(b).abs();
    let moved = samples
        .windows(2)
        .map(|pair| {
            (0..pair[0].rotations.len())
                .map(|joint| apart(pair[0].rotations[joint], pair[1].rotations[joint]))
                .fold(0.0f32, f32::max)
        })
        .fold(0.0f32, f32::max);
    assert!(
        moved > 1e-6,
        "four seconds of standing drew a bit-identical skeleton - the idle is not \
         running and every standing body in the room is a statue"
    );
}

#[test]
fn a_chat_keyword_changes_the_pose_the_body_is_actually_drawn_in() {
    // **End to end through the real systems** (#1068), because every other
    // test here proves a piece: the keyword scan, the targeting, the
    // cooldown and the overlay arithmetic each pass on their own while the
    // wiring between them could still be wrong. This is the one that fails
    // if the fill never hands the request over - the exact
    // defect that would otherwise only show up in the running app.
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), GlobalTransform::default()))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:emote-drive-test"),
        &symbios_avatar::AvatarConfig {
            atlas: 128,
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");

    // A frame with no keyword: the idle baseline this is measured against.
    let frame = |app: &mut App| {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(16));
        app.world_mut().run_system_once(start_emotes).expect("runs");
        drive_frame(app);
        app.world()
            .get::<AvatarPose>(root)
            .expect("a pose")
            .0
            .clone()
    };
    let idle = frame(&mut app);

    // Now say hello, through the same helper the chat and network layers
    // call - not by poking the `Drive` directly, which would skip the half
    // of the path most likely to be miswired.
    let request = crate::player::emote::request_for(chassis, "hello!")
        .expect("\"hello\" asks for a greeting");
    app.world_mut().write_message(request);
    let waving = frame(&mut app);

    assert!(
        driver_of(&app, root).gesture().is_some(),
        "the greeting never started"
    );
    let apart = |a: Quat, b: Quat| 1.0 - a.dot(b).abs();
    let moved = (0..idle.rotations.len())
        .filter(|joint| apart(idle.rotations[*joint], waving.rotations[*joint]) > 1e-6)
        .count();
    assert!(
        moved > 0,
        "the body was drawn in the same pose with and without the greeting"
    );
}

/// **#1106, reproduced.** Selecting a PART of a worn item snapped the
/// body to the bind pose: the part had just been detached to world
/// space at its animated pose, so its parent moved out from under it
/// and the selection itself visibly shifted the part. A part selection
/// must hold the body exactly where it stands - the pose the driver
/// wrote last frame is the pose it leaves on the root, bit for bit -
/// while a whole-prop selection still pins the bind pose (#1062).
#[test]
fn selecting_a_part_holds_the_pose_as_it_stands() {
    let mut app = test_app();
    let chassis = app
        .world_mut()
        .spawn((
            crate::state::LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();
    let avatar = symbios_avatar::Avatar::build_with(
        &engine_default_for_did("did:plc:part-hold-test"),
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
                    0.9,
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
    let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
    let root = roots.single(app.world()).expect("one rigged root");
    let rig = app
        .world()
        .get::<BuiltBody>(root)
        .expect("the body landed")
        .avatar
        .rig
        .clone();

    // Walk into a mid-stride pose, as the #1069 test does.
    const STEP_SECS: f32 = 1.0 / 60.0;
    const PACE: f32 = 1.3;
    for frame in 0..90 {
        let at = Vec3::Z * (PACE * STEP_SECS * frame as f32);
        let mut chassis_mut = app.world_mut().entity_mut(chassis);
        // Aimed into the travel the way the app's controller steers a
        // chassis (`looking_to`, whose −Z faces the movement), not a bare
        // translation - since the foothold ledger (engine #277) the drive
        // is handed the transform the pose renders under, and a chassis
        // marching +Z while facing world −Z is a permanent moonwalk no
        // app state produces: the ledger rightly holds its plants where
        // the RENDER puts them, and the old bare-translation harness read
        // that as half a metre of skate. Aimed, the chassis' π yaw and
        // the rigged root's own half turn (#1066) cancel, so the
        // instruments' plain `at + posed` world reads stay exact.
        let aimed = Transform::from_translation(at).looking_to(Vec3::Z, Vec3::Y);
        *chassis_mut.get_mut::<Transform>().unwrap() = aimed;
        *chassis_mut.get_mut::<GlobalTransform>().unwrap() = GlobalTransform::from(aimed);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(&mut app);
    }
    let stride = app
        .world()
        .get::<AvatarPose>(root)
        .expect("a pose")
        .0
        .clone();
    let rest = Pose::rest(&rig);
    let drift = |a: &Pose, b: &Pose| {
        let (a, b) = (a.forward(&rig), b.forward(&rig));
        a.positions
            .iter()
            .zip(&b.positions)
            .map(|(p, q)| p.distance(*q))
            .fold(0.0_f32, f32::max)
    };
    assert!(
        drift(&stride, &rest) > 0.02,
        "the walk must have taken the body away from rest for the hold to mean anything"
    );

    // Select a PART: the pose must not move by a single bit.
    app.insert_resource(crate::player::RigHold {
        pose: true,
        ..Default::default()
    });
    for _ in 0..30 {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
        drive_frame(&mut app);
    }
    let held = &app.world().get::<AvatarPose>(root).expect("a pose").0;
    assert_eq!(
        drift(held, &stride),
        0.0,
        "a part selection re-posed the body (max joint travel {} m) - the detached part \
         was left behind by its own parent",
        drift(held, &stride)
    );

    // A WHOLE-prop selection still pins the bind pose (#1062).
    app.insert_resource(crate::player::RigHold {
        at_rest: true,
        ..Default::default()
    });
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(STEP_SECS));
    drive_frame(&mut app);
    let pinned = &app.world().get::<AvatarPose>(root).expect("a pose").0;
    assert_eq!(
        drift(pinned, &rest),
        0.0,
        "the whole-prop hold is the bind pose"
    );
}

// --- #1255: a failed build, and a body that is not standing ---------------

/// How long the handover pool may take to *schedule* one of [`finished`]'s
/// futures. A budget in seconds, not passes (#1295): the old landing loop's
/// bound was 2,000 passes with a `yield_now` between them, which reads as
/// generous and was about ten milliseconds. An iteration count is a time
/// budget whose unit is "how fast this machine spins the loop", so it shrinks
/// on exactly the machine that needs it, and `yield_now` only lends the core
/// to the worker on a machine with no spare core to lend.
const HANDOVER_BUDGET: std::time::Duration = std::time::Duration::from_secs(30);

/// The pool [`finished`] hands its tasks over from: one thread, owned by this
/// module, running nothing but those futures - each of which only returns a
/// result its caller already has.
///
/// Deliberately NOT the global `AsyncComputeTaskPool` (#1295). Under one
/// `cargo test` process - CI's shape, and the second gate in CLAUDE.md - that
/// pool is shared with every real build the neighbouring tests kick, and
/// Bevy's default policy sizes it at a quarter of the cores clamped to
/// `1..=4`: **one worker** on a four-vCPU runner, four on this machine. A
/// trivial future queued behind two real builds on a runner that runs the
/// suite 28x slower waits tens of seconds. It passed on every machine that
/// had an idle worker and failed on the one that had none - which nextest can
/// never show, because it gives each test its own process and therefore its
/// own pool. Reproduced here in 0.01 s by parking one two-second job ahead of
/// a doomed future on a one-worker pool.
fn handover_pool() -> &'static bevy::tasks::TaskPool {
    static POOL: std::sync::OnceLock<bevy::tasks::TaskPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        bevy::tasks::TaskPoolBuilder::new()
            .num_threads(1)
            .thread_name("rigged-handover".into())
            .build()
    })
}

/// A build task that has already finished with `result`.
///
/// Handed over **finished**: the thing under test is what `land_rigged_builds`
/// does with a result, not whether an executor got round to producing one, so
/// the wait for the worker lives here, against its own idle pool, bounded by
/// the clock (the same shape as `ui::editable`'s `give_up_at` wait, and as
/// `network::peer_cache`'s tests' own `finished`). A real body is built by the
/// caller, on its own thread, before it gets here: the pool only ever hands a
/// result back, so no doomed future can queue behind a build on it.
pub(super) fn finished(
    result: crate::offload::GenResult,
) -> bevy::tasks::Task<crate::offload::GenResult> {
    let task = handover_pool().spawn(async move { result });
    let give_up_at = std::time::Instant::now() + HANDOVER_BUDGET;
    while !task.is_finished() {
        assert!(
            std::time::Instant::now() < give_up_at,
            "a finished build's future never ran on its own idle thread within {HANDOVER_BUDGET:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    task
}

/// A [`RiggedBuild`] whose task has already decided it will produce nothing.
///
/// The engine's one documented failure - limbs overlapping at a joint -
/// arrives as `GenResult::Avatar(None)`, so a resolved future carrying that
/// is the whole of the doomed case; nothing here needs a real mesher.
fn doomed_build(target: crate::pds::avatar::wardrobe::EngineAvatarRecord) -> RiggedBuild {
    RiggedBuild {
        target,
        atlas: symbios_avatar::AvatarConfig::default().atlas,
        hat: None,
        offset: 0.0,
        kicked_at: 0.0,
        announced: false,
        task: finished(crate::offload::GenResult::Avatar(None)),
    }
}

/// Land a build whose task has already finished: one `land_rigged_builds`
/// pass, which is all a finished task ever needs.
///
/// The finish is asserted rather than waited for (#1501). This helper used to
/// loop for up to 30 s "for any caller landing a task still in flight", and
/// the one caller that took up the offer - the render tool's parity test -
/// waited that long for a real full-atlas build on the shared
/// `AsyncComputeTaskPool`. Unoptimised, as CI's bare `cargo test` compiles
/// it, one such build is about 12 s here on an idle machine, and the runner
/// queues it on its one shared worker behind the neighbouring tests' builds:
/// green on every machine but that one. A task still in flight now fails
/// here on the first run anywhere; build the result on the test's thread and
/// hand it over through [`finished`].
fn land_finished_build(app: &mut App, chassis: Entity) {
    let build = app
        .world()
        .get::<RiggedBuild>(chassis)
        .expect("a build to land");
    assert!(
        build.task.is_finished(),
        "hand over a finished build (see `finished`), never one still queued on the shared pool"
    );
    app.world_mut()
        .run_system_once(land_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_none(),
        "a finished build was not taken off its chassis"
    );
}

fn toast_lines(app: &App) -> Vec<String> {
    app.world()
        .resource::<crate::notify::Toasts>()
        .shown()
        .iter()
        .map(|(_, text)| (*text).to_owned())
        .collect()
}

/// THE SEQUENCE (#1255 f96): the owner drags a shape slider past what the
/// mesher can build, and the build comes back empty.
///
/// Before this the failure was silent in every direction a user can look:
/// `land_rigged_builds` took the `None` arm with a `warn!` on a console they
/// cannot see, a Diagnostics counter and a session-log line. What they saw
/// was their own body missing from their own camera. The toast is the
/// moment; the marker is the standing state the Body tab's banner draws.
#[test]
fn a_failed_build_tells_the_owner_and_leaves_the_editor_something_to_say() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    app.init_resource::<crate::notify::Toasts>();
    let body = engine_default_for_did("did:plc:doomed");
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            doomed_build(body.clone()),
        ))
        .id();

    land_finished_build(&mut app, chassis);

    assert!(
        app.world().get::<RiggedBuildFailed>(chassis).is_some(),
        "the standing state the banner reads must exist"
    );
    assert!(
        app.world().get::<RiggedApplied>(chassis).is_some(),
        "the record that failed is still stamped - that is what scopes the claim"
    );
    assert_eq!(
        toast_lines(&app),
        vec![build::BUILD_FAILED_LINE.to_owned()],
        "the owner is told, once"
    );

    // A second doomed build for the same record - the shape of a re-kick, or
    // of an edit that lands on an equally impossible body - must not stack a
    // second copy of the same sentence on the toast rail.
    app.world_mut()
        .entity_mut(chassis)
        .insert(doomed_build(body));
    land_finished_build(&mut app, chassis);
    assert_eq!(
        toast_lines(&app).len(),
        1,
        "a run of failures says it once; the banner carries the rest"
    );
}

/// A PEER whose body cannot be built is not the owner's problem: the metrics
/// and the session log still record it, but nothing is toasted at somebody
/// who cannot edit that record. A busy room would otherwise toast per
/// arrival for bodies the viewer has no way to fix.
#[test]
fn a_peers_failed_build_is_recorded_but_not_toasted() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    app.init_resource::<crate::notify::Toasts>();
    let chassis = app
        .world_mut()
        .spawn((
            Transform::default(),
            GlobalTransform::default(),
            doomed_build(engine_default_for_did("did:plc:someone-else")),
        ))
        .id();

    land_finished_build(&mut app, chassis);

    assert!(
        app.world().get::<RiggedBuildFailed>(chassis).is_some(),
        "the fact is recorded for every chassis"
    );
    assert!(
        toast_lines(&app).is_empty(),
        "but only the owner's own body is worth interrupting them for"
    );
}

/// THE SEQUENCE (#1255 f96, the half the review's refuter found): a doomed
/// record with NOTHING standing used to re-dispatch its build every frame.
///
/// The stamp's own comment claimed otherwise - "re-kicking the same doomed
/// record every frame would burn a core" - but the latch it relied on also
/// required a root, and a failed build installs none. So the one case the
/// comment names was the one case it did not cover, and a body the mesher
/// cannot build burned a core proving it for the rest of the session.
#[test]
fn a_doomed_record_is_not_rebuilt_every_frame() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    let body = engine_default_for_did("did:plc:doomed");
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: body.clone(),
        attachments: Vec::new(),
    })));
    // What a failed build leaves behind: the record it was for, the marker,
    // and - the whole point - no root.
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            RiggedApplied {
                record: body,
                atlas: symbios_avatar::AvatarConfig::default().atlas,
                hat: None,
            },
            RiggedBuildFailed,
        ))
        .id();

    for pass in 0..3 {
        app.world_mut()
            .run_system_once(kick_rigged_builds)
            .expect("runs");
        assert!(
            app.world().get::<RiggedBuild>(chassis).is_none(),
            "pass {pass}: a record known to be unbuildable was dispatched again"
        );
    }
    assert!(
        app.world().get::<RiggedSteady>(chassis).is_some(),
        "and it latches, so the per-frame deep compare stops too"
    );

    // The escape route the toast and the banner both name: change the
    // record, and the chassis tries again immediately.
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: engine_default_for_did("did:plc:buildable"),
        attachments: Vec::new(),
    })));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_some(),
        "moving a slider back must re-kick - otherwise the failure is a dead end"
    );
}

/// THE SEQUENCE (#1255 f274): the loading screen finishes and the owner
/// walks into their world before their body exists.
///
/// The rigged build is not one of the loading gate's six tasks and cannot
/// easily become one - `spawn_local_player` is `OnEnter(InGame)`, so during
/// `Loading` there is no chassis and no `RiggedBuild` for a gate row to
/// watch. `spawn_avatar_visuals` returns early for a rigged body and nothing
/// drew a placeholder, so the answer to "where am I?" was nothing at all.
///
/// `run_system_cached` rather than `run_system_once`: the system caches its
/// mesh and material in a `Local`, and a fresh `Local` per call would leak
/// an asset pair per frame - which is the thing the cache exists to stop.
#[test]
fn a_body_that_is_not_standing_yet_wears_a_stand_in() {
    let mut app = test_app();
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: engine_default_for_did("did:plc:arriving"),
        attachments: Vec::new(),
    })));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();

    let sync = |app: &mut App| {
        app.world_mut()
            .run_system_cached(sync_local_placeholder)
            .expect("runs");
    };

    sync(&mut app);
    assert!(
        app.world().get::<Mesh3d>(chassis).is_some(),
        "a rigged body still building must not leave the owner invisible"
    );
    let first = app.world().get::<Mesh3d>(chassis).map(|m| m.0.clone());

    // The body lands. The stand-in comes straight off.
    let root = app
        .world_mut()
        .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)))
        .id();
    sync(&mut app);
    assert!(
        app.world().get::<Mesh3d>(chassis).is_none(),
        "a real body must not be worn under a placeholder"
    );

    // …and it comes back if the body goes away again - the failed-build
    // case, where `RiggedBuild` is removed with no root installed. A latched
    // "retired" state (which is what the peer stand-in uses, correctly, for
    // a peer that arrives once) would leave that case a void again.
    app.world_mut().entity_mut(root).despawn();
    sync(&mut app);
    assert!(app.world().get::<Mesh3d>(chassis).is_some());
    assert_eq!(
        app.world().get::<Mesh3d>(chassis).map(|m| m.0.clone()),
        first,
        "one mesh for the session - a body rebuilt per slider drag must not \
         leak an asset per attempt"
    );

    // A generator body dresses itself synchronously, and a record naming no
    // body at all is a bare chassis by contract (#1217). Neither is an
    // absence to paper over.
    app.insert_resource(LiveAvatarRecord(AvatarRecord::default_for_seed(7)));
    sync(&mut app);
    assert!(
        app.world().get::<Mesh3d>(chassis).is_none(),
        "only a rigged body's wait is a void worth filling"
    );
}

/// A beast waits under a stand-in lying along its own collider (#1802), not
/// a person's upright one standing through the ground: as long as its
/// capsule along the body's Z, its diameter tall, centred where the capsule
/// is - ahead of the body's origin, at the girdles' midpoint. A person keeps
/// the one stand-in for the session, and a beast's is cut again only when
/// its collider changes.
#[test]
fn a_beast_waits_under_a_stand_in_lying_along_its_collider() {
    use crate::pds::LocomotionConfig;
    use bevy::camera::primitives::MeshAabb;
    let mut app = test_app();
    let wearing = |locomotion: LocomotionConfig| {
        let mut record = rigged_record(ResolvedRig {
            body: crate::pds::avatar::locomotion::default_beast(symbios_avatar::plan::Family::Dog),
            attachments: Vec::new(),
        });
        record.locomotion = locomotion;
        LiveAvatarRecord(record)
    };
    let beast = crate::pds::avatar::locomotion::beast_record(symbios_avatar::plan::Family::Dog);
    let LocomotionConfig::Humanoid(p) = beast.locomotion.clone() else {
        panic!("a beast on foot");
    };
    app.insert_resource(wearing(beast.locomotion.clone()));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();
    let sync = |app: &mut App| {
        app.world_mut()
            .run_system_cached(sync_local_placeholder)
            .expect("runs");
    };
    let worn = |app: &App| {
        let mesh = app
            .world()
            .get::<Mesh3d>(chassis)
            .expect("a stand-in")
            .0
            .clone();
        let aabb = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&mesh)
            .and_then(|mesh| mesh.get_aabb())
            .expect("a stand-in with a shape");
        (
            mesh,
            Vec3::from(aabb.center),
            Vec3::from(aabb.half_extents) * 2.0,
        )
    };

    sync(&mut app);
    let (lying, center, size) = worn(&app);
    let (r, length) = (p.capsule_radius.0, p.capsule_length.0);
    // Where the collider's middle is: the girdles' midpoint, ahead of the
    // body's origin toward -Z.
    let middle = Vec3::NEG_Z * p.capsule_ahead();
    assert!(
        p.capsule_ahead() != 0.0 && center.distance(middle) < 1e-4,
        "the stand-in is centred at {center:?}, off its collider's middle {middle:?}"
    );
    assert!(
        (size.z - (length + 2.0 * r)).abs() < 1e-3
            && (size.y - 2.0 * r).abs() < 1e-3
            && (size.x - 2.0 * r).abs() < 1e-3,
        "a beast's stand-in is {size:?}, its collider {:.3} long and {:.3} round",
        length + 2.0 * r,
        2.0 * r
    );

    // A person's is the upright one, and comes back the same.
    app.insert_resource(wearing(LocomotionConfig::Humanoid(Box::default())));
    sync(&mut app);
    let (upright, _, size) = worn(&app);
    assert!(size.y > size.z * 2.0, "a person's stand-in is {size:?}");
    app.insert_resource(wearing(beast.locomotion.clone()));
    sync(&mut app);
    assert_eq!(
        worn(&app).0,
        lying,
        "the beast's stand-in was cut again for the same collider"
    );
    app.insert_resource(wearing(LocomotionConfig::Humanoid(Box::default())));
    sync(&mut app);
    assert_eq!(
        worn(&app).0,
        upright,
        "one person's stand-in for the session"
    );
}

/// A build that runs long enough to notice says so, once, and an ordinary
/// one stays silent (#1255 f274).
///
/// The threshold is what separates "the app is working" from "the worker is
/// never coming back": on wasm the first `AvatarBuild` pulls 839 KB of
/// engine through the gen-worker, and a `gen-worker.js` that 404s looked
/// exactly like a slow one until the offload watchdog noticed at 60 seconds
/// - in the diagnostics log, where nobody was looking.
#[test]
fn a_slow_build_announces_itself_once_and_a_fast_one_never_does() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = test_app();
    app.init_resource::<crate::notify::Toasts>();
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            doomed_build(engine_default_for_did("did:plc:slow")),
        ))
        .id();

    // `Time` in a `MinimalPlugins` app has not advanced, so this build is
    // zero seconds old: the ordinary case, and it must say nothing.
    app.world_mut()
        .run_system_once(announce_slow_builds)
        .expect("runs");
    assert!(
        toast_lines(&app).is_empty(),
        "a build that lands promptly must not narrate itself"
    );

    // Back-date the kick past the threshold - the wasm cold-start shape.
    app.world_mut()
        .get_mut::<RiggedBuild>(chassis)
        .expect("the build")
        .kicked_at = -(SLOW_BUILD_ANNOUNCE_SECS + 1.0);
    for _ in 0..3 {
        app.world_mut()
            .run_system_once(announce_slow_builds)
            .expect("runs");
    }
    assert_eq!(
        toast_lines(&app),
        vec![placeholder::SLOW_BUILD_LINE.to_owned()],
        "said once per build, not once per frame"
    );
}

/// THE SEQUENCE (#1257 f110): type a name for your body in the Body tab,
/// and the avatar visibly re-pops at low texture quality every few
/// characters.
///
/// The engine's `identity` section returns TWO flags - `(changed, noted)` -
/// where `noted` means "the record changed and the body did not", and its
/// doc warns that a host ignoring the distinction "would pay a draft build
/// per letter". The host ORed them together, and this comparison is where
/// that landed: a whole-record equality, so a name, a seed number or a lock
/// toggle re-armed `RiggedSettle` and dispatched a fresh draft-atlas build.
///
/// Fixed at the comparison rather than by routing the flags, because the
/// record still has to reach `live.set_changed()` - `capture_avatar_history`
/// takes the undo snapshot off that tick, and so does the peer preview
/// broadcast. Only the rebuild's question was wrong, so only it is narrowed.
#[test]
fn a_name_a_seed_or_a_lock_does_not_rebuild_the_body() {
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let body = engine_default_for_did("did:plc:inert-edits");

    let mut app = test_app();
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: body.clone(),
        attachments: Vec::new(),
    })));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
            RiggedApplied {
                record: body.clone(),
                atlas: symbios_avatar::AvatarConfig::default().atlas,
                hat: None,
            },
        ))
        .id();
    app.world_mut()
        .spawn((RiggedRoot, Transform::default(), ChildOf(chassis)));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("latching pass");
    assert!(app.world().get::<RiggedBuild>(chassis).is_none());

    // Every edit the engine reports as `noted` rather than `changed`.
    for (what, edit) in [
        (
            "a wardrobe name",
            Box::new(|r: &mut crate::pds::avatar::EngineAvatarRecord| {
                r.name = String::from("Wanderer");
            }) as Box<dyn Fn(&mut crate::pds::avatar::EngineAvatarRecord)>,
        ),
        (
            "a seed number",
            Box::new(|r: &mut crate::pds::avatar::EngineAvatarRecord| r.seed = 4471),
        ),
        (
            "a re-roll lock",
            Box::new(|r: &mut crate::pds::avatar::EngineAvatarRecord| r.locks.bits = 0b1010),
        ),
    ] {
        let mut edited = body.clone();
        edit(&mut edited);
        app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
            body: edited,
            attachments: Vec::new(),
        })));
        app.world_mut()
            .run_system_once(kick_rigged_builds)
            .expect("runs");
        assert!(
            app.world().get::<RiggedBuild>(chassis).is_none(),
            "{what} rebuilt the whole skinned body"
        );
    }

    // …and something that really does change the mesh still rebuilds, or
    // the narrowing would have broken the editor instead of the burn.
    app.insert_resource(LiveAvatarRecord(rigged_record(ResolvedRig {
        body: engine_default_for_did("did:plc:a-different-person"),
        attachments: Vec::new(),
    })));
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    assert!(
        app.world().get::<RiggedBuild>(chassis).is_some(),
        "a real shape change must still rebuild"
    );
}

/// The two hair tiers a peer (and the owner) is drawn with, at THIS lens's
/// switch - and a body built the way the studio sheets build one carrying
/// neither (#1358).
///
/// Three things have to line up for the far tier to reach the screen, and
/// none of them is loud when it does not: the job has to ask the engine to
/// grow one (`GenJob::AvatarBuild { far_hair }`), `spawn_avatar` has to draw
/// it as its own entity with a `VisibilityRange`, and the app's `HairLod` has
/// to be carried onto it by `AvatarPlugin` - which it does in `Apply`, one
/// frame after the spawn, because the spawn itself only knows the adapter's
/// 12 m default. A body that misses any of the three still renders, still
/// walks and still wears its hat; it just never changes tier, or changes it
/// four and a half metres early.
mod hair_tiers {
    use super::*;
    use bevy_symbios_avatar::{HairLod, HairTier};

    /// Everything the real path does, minus the worker: build at the config
    /// `crates/gen-jobs` uses, install through `install_built_body`, and let
    /// the plugin's retune run one frame.
    fn app_with_body(far_hair: bool) -> App {
        let mut app = test_app();
        app.add_plugins(bevy_symbios_avatar::AvatarPlugin)
            .insert_resource(HairLod {
                switch: crate::config::camera::HAIR_SWITCH,
                margin: crate::config::camera::HAIR_MARGIN,
            });
        let chassis = app
            .world_mut()
            .spawn((Transform::default(), GlobalTransform::default()))
            .id();
        let avatar = symbios_avatar::Avatar::build_with(
            &engine_default_for_did("did:plc:hair-tier-test"),
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                far_hair,
                ..Default::default()
            },
        )
        .expect("the seeded default engine body builds");
        assert_eq!(
            avatar.far_hair.is_some(),
            far_hair,
            "the engine did not grow the tier the config asked for, so \
             nothing below is measuring what it claims to"
        );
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
                        0.9,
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
        // One frame, so `retune_hair_tiers` (in `Apply`) runs over the tiers
        // the spawn just made.
        app.update();
        app
    }

    /// `VisibilityRange` is not `Debug` in Bevy 0.19, and a failure here is
    /// unreadable without the numbers, so the two margins are spelled out.
    fn show(range: &bevy::camera::visibility::VisibilityRange) -> String {
        format!("start {:?} end {:?}", range.start_margin, range.end_margin)
    }

    fn tiers(app: &mut App) -> Vec<(HairTier, bevy::camera::visibility::VisibilityRange)> {
        let mut query = app
            .world_mut()
            .query::<(&HairTier, &bevy::camera::visibility::VisibilityRange)>();
        let mut found: Vec<_> = query
            .iter(app.world())
            .map(|(tier, range)| (*tier, range.clone()))
            .collect();
        found.sort_by_key(|(tier, _)| matches!(tier, HairTier::Far));
        found
    }

    /// A body the game installs carries both tiers, and both are ranged at
    /// the distance THIS camera wants rather than the adapter's default.
    #[test]
    fn an_installed_body_carries_both_hair_tiers_at_this_lenss_switch() {
        let mut app = app_with_body(true);
        let found = tiers(&mut app);
        assert_eq!(
            found.len(),
            2,
            "a body built with a far tier must draw two ranged hair entities, \
             found {:?}",
            found
                .iter()
                .map(|(tier, range)| format!("{tier:?} {}", show(range)))
                .collect::<Vec<_>>()
        );
        let wanted = HairLod {
            switch: crate::config::camera::HAIR_SWITCH,
            margin: crate::config::camera::HAIR_MARGIN,
        };
        for (tier, range) in &found {
            assert!(
                *range == wanted.range(*tier),
                "{tier:?} is ranged at {}, not this lens's {} - the plugin's \
                 retune did not reach it, or the resource was inserted before \
                 the plugin that defaults it",
                show(range),
                show(&wanted.range(*tier))
            );
        }
        // The control: the ranges really did MOVE off the adapter's default,
        // so the assertion above is not agreeing with a value nobody set.
        let adapter = HairLod::default();
        assert!(
            found[0].1 != adapter.range(HairTier::Near),
            "the near tier is still on the adapter's 12 m default ({})",
            show(&adapter.range(HairTier::Near))
        );
    }

    /// Exactly one tier draws at every distance a body can be seen from -
    /// so a tiered body costs the same draws as an untiered one, either side
    /// of the switch and standing on it (#1358).
    ///
    /// This is the property the whole feature rests on, and the one that is
    /// invisible in a screenshot: two tiers drawn together is a body wearing
    /// both heads of hair (with a checker of scalp wherever the near one
    /// covers what the far one does not), and neither drawn is a bald head.
    /// Both failures need a particular camera distance to appear, which is
    /// exactly what a still does not sweep - so it is asserted over the
    /// distance line instead, including the two floats either side of the
    /// switch and the switch itself.
    #[test]
    fn exactly_one_hair_tier_draws_at_every_distance() {
        let lod = HairLod {
            switch: crate::config::camera::HAIR_SWITCH,
            margin: crate::config::camera::HAIR_MARGIN,
        };
        let (near, far) = (lod.range(HairTier::Near), lod.range(HairTier::Far));
        let switch = crate::config::camera::HAIR_SWITCH;
        let mut distances = vec![
            0.0,
            // The camera's own envelope, `cfg::camera::ZOOM_LOWER_LIMIT` to
            // `ZOOM_UPPER_LIMIT`, plus the rest pose and the fog wall.
            crate::config::camera::ZOOM_LOWER_LIMIT,
            crate::config::camera::ORBIT_RADIUS,
            crate::config::camera::ZOOM_UPPER_LIMIT,
            crate::config::camera::fog::VISIBILITY,
            switch,
            // Past anything this world holds - the sky cuboid is at 2 km and
            // the camera's far plane at 12 km - but NOT `f32::MAX` itself:
            // Bevy's test is `d < end_margin.end` and the far tier's end IS
            // `f32::MAX`, so a body exactly that far away draws no tier at
            // all. It is a half-open comparison against the largest float,
            // not a hole in the ranges, and nothing can be 3.4e38 m from a
            // camera in a world 12 km deep.
            100_000.0,
        ];
        // Either side of the switch by one representable float, which is
        // where an off-by-one in a comparison hides.
        distances.push(f32::from_bits(switch.to_bits() - 1));
        distances.push(f32::from_bits(switch.to_bits() + 1));
        for step in 0..=400 {
            distances.push(step as f32 * 0.5);
        }
        for d in distances {
            let drawn =
                usize::from(near.is_visible_at_all(d)) + usize::from(far.is_visible_at_all(d));
            assert_eq!(
                drawn,
                1,
                "at {d} m from the root, {drawn} hair tiers draw: near {} far {}",
                near.is_visible_at_all(d),
                far.is_visible_at_all(d)
            );
        }

        // The control: a band really would draw both, so the sweep above is
        // able to fail. (It is also why the margin is zero - see
        // `crate::player::hair_lod_tests`.)
        let band = HairLod {
            switch,
            margin: 2.0,
        };
        let (bn, bf) = (band.range(HairTier::Near), band.range(HairTier::Far));
        assert_eq!(
            usize::from(bn.is_visible_at_all(switch)) + usize::from(bf.is_visible_at_all(switch)),
            2,
            "a two-metre band must draw both tiers at its centre, or this \
             test's sweep is asserting nothing"
        );
    }

    /// The near-only path is untouched: a body built as the `--wear` studio
    /// sheets and the item preview build one draws its hair at every distance,
    /// with no tier marker and no range to be culled by.
    #[test]
    fn a_body_built_without_a_far_tier_carries_no_tier_and_no_range() {
        let mut app = app_with_body(false);
        assert!(
            tiers(&mut app).is_empty(),
            "a near-only body grew a tier; a studio sheet and the wardrobe \
             would start switching hair at a distance they never render at"
        );
        let mut ranges = app
            .world_mut()
            .query::<&bevy::camera::visibility::VisibilityRange>();
        assert_eq!(
            ranges.iter(app.world()).count(),
            0,
            "a near-only body carries a VisibilityRange, so something can cull \
             its hair by distance"
        );
    }
}

/// #1482: the render tool's `--rigged` body is the one the game stands under
/// a chassis for the same record - the game given the record itself, the tool
/// given it as the JSON `agent avatar get ""` writes, read and built its own
/// way.
///
/// The sculpt is one no seed rolls - taller and broader than seed 11's own -
/// so a tool that drew a seeded or a default body, or dropped a sculpt axis
/// on the way in, is caught by the rig and the meshes; one that built at
/// another atlas or without the far hair tier, by the budget and the far
/// tier; one that hung the body at another height under its chassis, by the
/// root.
///
/// The game's half is its own kick and its own landing, with the job the kick
/// dispatches - `rigged_build_job` for the record and atlas it chose - run on
/// this thread in between, not waited for on the shared pool (#1501, see
/// [`land_finished_build`]). What that leaves unwatched is the one line in
/// `kick_rigged_builds` that hands `offload` that job.
#[test]
fn the_render_tools_rigged_body_is_the_one_the_game_builds() {
    use crate::render_tool::rigged;
    bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
    let mut record = rigged::tests::person(11, Vec::new());
    let sculpt = record
        .body
        .rigged_mut()
        .and_then(|rig| rig.resolved.as_mut())
        .map(|resolved| &mut resolved.body.archetype);
    let Some(symbios_avatar::Archetype::Humanoid(body)) = sculpt else {
        panic!("seed 11 rolls a humanoid");
    };
    assert!(
        (body.height - 2.05).abs() > 0.05,
        "the sculpt must differ from the seed's"
    );
    body.height = 2.05;
    body.shoulder_width = 0.6;
    record.sanitize();
    let file = rigged::tests::document(&record).to_string();
    let avatar = rigged::parse_rigged(&file).expect("the file reads");
    let tool = rigged::build_rigged(&avatar).expect("the tool builds it");

    let mut app = test_app();
    app.insert_resource(LiveAvatarRecord(record));
    let chassis = app
        .world_mut()
        .spawn((
            LocalPlayer,
            Transform::default(),
            GlobalTransform::default(),
        ))
        .id();
    app.world_mut()
        .run_system_once(kick_rigged_builds)
        .expect("runs");
    let kicked = app
        .world_mut()
        .entity_mut(chassis)
        .take::<RiggedBuild>()
        .expect("the game kicked a build for the record");
    // Cancelled before the build it would duplicate, so a copy still queued on
    // the shared pool never takes its worker from a neighbouring test.
    drop(kicked.task);
    let built =
        crate::player::visuals::rigged_build_job(&kicked.target, kicked.atlas, kicked.hat).run();
    app.world_mut().entity_mut(chassis).insert(RiggedBuild {
        task: finished(built),
        ..kicked
    });
    land_finished_build(&mut app, chassis);
    app.update();
    let mut roots = app
        .world_mut()
        .query_filtered::<(&Transform, &ChildOf, &BuiltBody), With<RiggedRoot>>();
    let (root, game) = roots
        .iter(app.world())
        .find(|(_, child_of, _)| child_of.parent() == chassis)
        .map(|(root, _, body)| (*root, &body.avatar))
        .expect("the game stood a body under the chassis");

    assert_eq!(
        tool.avatar.budget, game.budget,
        "draws, triangles, joints and texture bytes: the same job at the same atlas"
    );
    assert_eq!(
        tool.avatar
            .far_hair
            .as_ref()
            .map(|m| m.mesh.positions.len()),
        game.far_hair.as_ref().map(|m| m.mesh.positions.len()),
        "the far hair tier, grown or not, as the game grows it"
    );
    let joints = |a: &symbios_avatar::Avatar| -> Vec<Vec3> {
        a.rig.joints.iter().map(|j| j.position).collect()
    };
    assert_eq!(joints(&tool.avatar), joints(game), "the same skeleton");
    let meshes = |a: &symbios_avatar::Avatar| -> Vec<(Vec<Vec3>, Vec<Vec3>)> {
        a.meshes
            .iter()
            .map(|m| (m.mesh.positions.clone(), m.mesh.colours.clone()))
            .collect()
    };
    assert!(
        meshes(&tool.avatar) == meshes(game),
        "the same meshes, vertex for vertex and colour for colour"
    );
    assert!(
        (root.translation.y + tool.offset).abs() < 1e-6,
        "the game hangs the body {} below its chassis; the tool stands it {} above the feet",
        -root.translation.y,
        tool.offset
    );
}

/// **A heading is a body's travel turned into its own frame** (#1746). A
/// chassis facing world `-Z` - a facing of a half turn, as the fill reads the
/// chassis' forward through the root's half turn - that travels along `-Z`
/// walks forward, along `+Z` backs up, and along `+X` and `-X` steps to its
/// right and to its left, each the other's mirror. Turned a quarter round to
/// face `-X`, its travel along `-X` is forward again. A body barely moving
/// has no heading, so its stride stays as the speed built it.
#[test]
fn a_heading_is_travel_against_facing() {
    use std::f32::consts::{FRAC_PI_2, PI};

    let angle = |velocity: Vec3, facing: f32| {
        motion::heading_of(velocity, facing).map(|heading| Vec2::from_angle(heading.angle()))
    };
    let near = |got: Option<Vec2>, want: f32| {
        got.is_some_and(|got| (got - Vec2::from_angle(want)).length() < 1e-4)
    };
    assert!(near(angle(Vec3::NEG_Z * 1.4, PI), 0.0), "forward");
    assert!(near(angle(Vec3::Z * 1.4, PI), PI), "backwards");
    assert!(near(angle(Vec3::X * 1.4, PI), -FRAC_PI_2), "to its right");
    assert!(near(angle(Vec3::NEG_X * 1.4, PI), FRAC_PI_2), "to its left");
    assert!(
        near(angle(Vec3::NEG_X * 1.4, -FRAC_PI_2), 0.0),
        "turned with it"
    );
    assert_eq!(motion::heading_of(Vec3::X * 0.05, PI), None, "standing");
    assert!(
        motion::heading_of(Vec3::new(0.0, -3.0, 0.0), PI).is_none(),
        "a fall is not a heading"
    );
}

/// One body stepping to its right through the real fill for ten frames,
/// facing world `-Z` and carried along `+X`: a peer, its velocity read off
/// its played-out positions, or the local body, carrying its own; looking out
/// of its eyes or not - a peer by [`InFirstPerson`], the local body by the
/// camera's view, whose eyes may be `riding` a vehicle's nose. The heading
/// the fill gave it.
fn sidestep_heading(local: bool, looking: bool, riding: bool) -> Option<symbios_avatar::Heading> {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    #[derive(Component)]
    struct PlayedOut;

    /// The smoother's shape: facing `-Z`, carried along `+X`.
    fn play_out(time: Res<Time>, mut peers: Query<&mut Transform, With<PlayedOut>>) {
        for mut transform in &mut peers {
            transform.translation = Vec3::X * 1.2 * time.elapsed_secs();
        }
    }

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )));
    app.add_systems(Update, (play_out, motion::fill_rigged_drive).chain());
    let chassis = app
        .world_mut()
        .spawn((Transform::default(), PlayedOut))
        .id();
    if local {
        app.world_mut()
            .entity_mut(chassis)
            .insert((LocalPlayer, avian3d::prelude::LinearVelocity(Vec3::X * 1.2)));
        if riding {
            app.insert_resource(crate::camera::FirstPerson::riding());
        } else if looking {
            app.insert_resource(crate::camera::FirstPerson::looking());
        }
    } else if looking {
        app.world_mut().entity_mut(chassis).insert(InFirstPerson);
    }
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();
    for _ in 0..10 {
        app.update();
    }
    app.world().get::<Drive>(root).expect("a drive").heading
}

/// One body turning toward its left at `rate` radians a second through the
/// real fill for ten frames, standing still: a peer, or the local body;
/// looking out of its eyes or not. On the tenth frame it is `placed` three
/// metres away facing a quarter turn round, as a gateway's landing does. The
/// turn the fill told the driver for that frame - read a frame later, since
/// the fill reads the chassis' `GlobalTransform` before this frame's
/// propagation, as it does every peer's.
fn turn_told(local: bool, looking: bool, rate: f32, placed: bool) -> f32 {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )));
    app.add_systems(Update, motion::fill_rigged_drive);
    let chassis = app.world_mut().spawn(Transform::default()).id();
    if local {
        app.world_mut()
            .entity_mut(chassis)
            .insert((LocalPlayer, avian3d::prelude::LinearVelocity(Vec3::ZERO)));
        if looking {
            app.insert_resource(crate::camera::FirstPerson::looking());
        }
    } else if looking {
        app.world_mut().entity_mut(chassis).insert(InFirstPerson);
    }
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();
    for frame in 1..=10 {
        let mut yaw = rate * frame as f32 / 60.0;
        let mut at = Vec3::ZERO;
        if placed && frame == 10 {
            yaw += std::f32::consts::FRAC_PI_2;
            at = Vec3::X * 3.0;
        }
        *app.world_mut()
            .get_mut::<Transform>(chassis)
            .expect("a chassis") =
            Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        app.update();
    }
    app.update();
    app.world().get::<Drive>(root).expect("a drive").turn
}

/// **A body looking out of its eyes is told how fast it turns, and only that
/// body** (#1752). Looking out, its facing follows the eyes, standing or
/// walking, and the engine steps it round on planted feet only when it is
/// told the turn - a peer looking out by its last `FirstPerson` word, the
/// local body while the camera does. Every other body is told nothing: the
/// orbit's agreed stance was measured with the turn untold (#1323). And a
/// body placed somewhere - a gateway's landing turns it as it moves it -
/// turned nothing that frame, where read as a turn the quarter turn in one
/// frame would be ninety radians a second.
#[test]
fn only_a_body_looking_out_of_its_eyes_is_told_its_turn() {
    for local in [false, true] {
        let who = if local { "the local body" } else { "a peer" };
        let told = turn_told(local, true, 1.5, false);
        assert!(
            (told - 1.5).abs() < 1e-3,
            "{who} looking out turned 1.5 rad/s and was told {told}"
        );
        let right = turn_told(local, true, -1.5, false);
        assert!(
            (right + 1.5).abs() < 1e-3,
            "{who}: a turn to the right reads {right}"
        );
        assert_eq!(
            turn_told(local, false, 1.5, false),
            0.0,
            "{who} in the orbit is told no turn"
        );
        assert_eq!(
            turn_told(local, true, 1.5, true),
            0.0,
            "{who} placed somewhere new turned nothing that frame"
        );
    }
}

/// The turns the fill tells the local body looking out of its eyes, turning
/// at 1.5 rad/s, on each of twenty frames - set down on the sixth half a
/// metre away and a quarter turn round, as the world sets it down: the word
/// (`FacingSet`) on that frame, the chassis there over the next two, eased,
/// as its `TransformInterpolation` carries it. `announce` sends the word;
/// `arrive` takes the chassis to the yaw it names rather than short of it.
fn turns_told_landing(announce: bool, arrive: bool) -> Vec<f32> {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    let rate = 1.5;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.add_message::<crate::player::FacingSet>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )));
    app.insert_resource(crate::camera::FirstPerson::looking());
    app.add_systems(Update, motion::fill_rigged_drive);
    let chassis = app
        .world_mut()
        .spawn((
            Transform::default(),
            LocalPlayer,
            avian3d::prelude::LinearVelocity(Vec3::ZERO),
        ))
        .id();
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();
    let landing = Quat::from_rotation_y(rate * 6.0 / 60.0 + std::f32::consts::FRAC_PI_2);
    let short = Quat::from_rotation_y(rate * 6.0 / 60.0 + 1.2);
    let mut told = Vec::new();
    for frame in 1..=20 {
        let turning = Quat::from_rotation_y(rate * frame as f32 / 60.0);
        let set = if arrive { landing } else { short };
        let (rotation, at) = match frame {
            ..6 => (turning, Vec3::ZERO),
            6 => (turning.slerp(set, 0.5), Vec3::X * 0.25),
            _ => (
                set * Quat::from_rotation_y(rate * (frame - 7) as f32 / 60.0),
                Vec3::X * 0.5,
            ),
        };
        if announce && frame == 6 {
            app.world_mut()
                .write_message(crate::player::FacingSet(landing, None));
        }
        *app.world_mut()
            .get_mut::<Transform>(chassis)
            .expect("a chassis") = Transform::from_translation(at).with_rotation(rotation);
        app.update();
        told.push(app.world().get::<Drive>(root).expect("a drive").turn);
    }
    told
}

/// **A body the world sets down facing a new way turned nothing** (#1752),
/// however near it was set down. A return to the spawn or a gateway's landing
/// sets the facing as it sets the place, and within `PLACED_PAST` of where the
/// body stood the fill read the quarter turn in a frame as one - 94 rad/s,
/// and the body stepped round on the spot for a second after it arrived. The
/// world says so (`FacingSet`) a frame or two before the chassis shows it, so
/// every frame from the word to the body arriving is told no turn - and once
/// there, the turn it makes is told again.
#[test]
fn a_body_set_down_facing_a_new_way_turned_nothing() {
    let told = turns_told_landing(true, true);
    // The fill sees the chassis a frame late: the word on the sixth frame,
    // the eased chassis on the seventh and eighth.
    for (frame, turn) in told.iter().enumerate().skip(5).take(3) {
        assert_eq!(*turn, 0.0, "frame {}: told {turn} rad/s", frame + 1);
    }
    for (frame, turn) in told.iter().enumerate().skip(8) {
        assert!(
            (turn - 1.5).abs() < 1e-3,
            "frame {}: arrived, the body turning 1.5 rad/s was told {turn}",
            frame + 1
        );
    }
    // The control: unannounced, the same landing reads as a turn.
    let unannounced = turns_told_landing(false, true);
    assert!(
        unannounced.iter().any(|turn| turn.abs() > 20.0),
        "an unannounced quarter turn in a frame was not read as a turn at all: {unannounced:?}"
    );
    // A body that never arrives at the yaw the word named - turned on at once
    // by the eyes - is told its turn again once the wait is over.
    let short = turns_told_landing(true, false);
    assert!(
        short.iter().skip(15).all(|turn| (turn - 1.5).abs() < 1e-3),
        "a landing never reached held the turn untold: {short:?}"
    );
}

/// The turns the fill tells the local body looking out of its eyes, turning
/// at 1.5 rad/s, at `hz` frames a second: set down a quarter turn round on
/// the sixth frame - the word (`FacingSet`) on it - and eased there over the
/// two fixed steps of 1/64 s the chassis takes at any frame rate, half a
/// metre on, then turning on from there. With the frame the word came on,
/// and the first frame the fill sees the body arrived (it sees the chassis a
/// frame late).
fn turns_told_easing(hz: f64) -> (Vec<f32>, usize, usize) {
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    let rate = 1.5;
    let dt = (1.0 / hz) as f32;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin));
    app.init_resource::<crate::player::RigHold>();
    app.add_message::<crate::player::FacingSet>();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / hz,
    )));
    app.insert_resource(crate::camera::FirstPerson::looking());
    app.add_systems(Update, motion::fill_rigged_drive);
    let chassis = app
        .world_mut()
        .spawn((
            Transform::default(),
            LocalPlayer,
            avian3d::prelude::LinearVelocity(Vec3::ZERO),
        ))
        .id();
    let root = app
        .world_mut()
        .spawn((
            RiggedRoot,
            Drive::default(),
            RiggedTrail::default(),
            Transform::default(),
            ChildOf(chassis),
        ))
        .id();
    let word = 6;
    let ease = (2.0 / 64.0 * hz).ceil().max(1.0) as usize;
    let turning = |frame: usize| Quat::from_rotation_y(rate * frame as f32 * dt);
    let from = turning(word);
    let landing = from * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let arrived = word + ease - 1;
    let mut told = Vec::new();
    for frame in 1..=arrived + 16 {
        let (rotation, at) = if frame < word {
            (turning(frame), Vec3::ZERO)
        } else if frame <= arrived {
            let t = (frame - word + 1) as f32 / ease as f32;
            (from.slerp(landing, t), Vec3::X * 0.5 * t)
        } else {
            (
                landing * Quat::from_rotation_y(rate * (frame - arrived) as f32 * dt),
                Vec3::X * 0.5,
            )
        };
        if frame == word {
            app.world_mut()
                .write_message(crate::player::FacingSet(landing, None));
        }
        *app.world_mut()
            .get_mut::<Transform>(chassis)
            .expect("a chassis") = Transform::from_translation(at).with_rotation(rotation);
        app.update();
        told.push(app.world().get::<Drive>(root).expect("a drive").turn);
    }
    (told, word, arrived + 1)
}

/// **A body eased to its landing over many frames turned nothing** (#1786),
/// at any frame rate. The chassis takes the facing the world set at its next
/// physics step and eases there over the step after: two steps of 1/64 s,
/// twelve frames at 360 Hz, where the fill's eight frames gave up before it
/// arrived and read the rest of the ease as a turn - a short turn in place
/// after every return to the spawn. Now it waits that time, at any rate,
/// and once the body is there its turn is told again.
#[test]
fn a_body_eased_to_its_landing_over_many_frames_turned_nothing() {
    for hz in [30.0f64, 60.0, 240.0, 360.0] {
        let (told, word, seen) = turns_told_easing(hz);
        for (frame, turn) in told.iter().enumerate().take(seen).skip(word - 1) {
            assert_eq!(
                *turn,
                0.0,
                "{hz} Hz, frame {}: told {turn} rad/s",
                frame + 1
            );
        }
        for (frame, turn) in told.iter().enumerate().skip(seen + 1) {
            assert!(
                (turn - 1.5).abs() < 1e-3,
                "{hz} Hz, frame {}: arrived, the body turning 1.5 rad/s was told {turn}",
                frame + 1
            );
        }
    }
}

/// **A body looking out of its eyes is seen stepping sideways, and only
/// that body** (#1746). A peer's facing and travel arrive as a rotation and
/// positions; the fill reads its heading off them while its last
/// `FirstPerson` word said it looks out, and the local body's while the
/// camera does - so a walker in first person, facing where it looks while D
/// carries it to its right, is drawn strafing, by everyone. Every other body
/// keeps the straight stride: a heading read off a turning body's lag behind
/// its travel splayed the agreed quarter turn's feet 252 mm (#1323).
#[test]
fn only_a_body_looking_out_of_its_eyes_strafes() {
    let right = Vec2::from_angle(-std::f32::consts::FRAC_PI_2);
    for local in [false, true] {
        let who = if local { "the local body" } else { "a peer" };
        let heading = sidestep_heading(local, true, false)
            .unwrap_or_else(|| panic!("{who} looking out, on the move, has no heading"));
        assert!(
            (Vec2::from_angle(heading.angle()) - right).length() < 1e-3,
            "{who}: a strafe to its right, not {heading:?}"
        );
        assert_eq!(
            sidestep_heading(local, false, false),
            None,
            "{who} in the orbit keeps the straight stride"
        );
    }
    assert_eq!(
        sidestep_heading(true, true, true),
        None,
        "a body worn on a vehicle, its eyes on the nose, keeps the straight stride"
    );
}
