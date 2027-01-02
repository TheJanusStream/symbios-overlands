//! #2170: whoever sits down on a bench goes there, down on it and stays, and no part
//! of them twitches on the way - the body drawn as the game draws it, over avian, in
//! whole frames.

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody, AvatarPose, AvatarSystems, Drive, drive_avatar_bodies};

use super::rigged::for_tests::stood_by_the_game;
use super::rigged::{RiggedRoot, fill_rigged_drive, install_built_body};
use super::sim::frame_rate_app_with;
use super::sitting::{SitDown, go_to_seat};
use crate::life::seats::{Place, Seated, Seats, sit_them_down};
use crate::pds::avatar::AvatarRecord;

/// What one sits down on here: the catalogue's piece, and its solid parts as far as
/// they stand in the way.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// A bench nobody touches.
    Air,
    Bench,
    /// A stool at a table, with no room between the two for anybody.
    Stool,
    /// A long table with a bench for three on either side (#2174), whose middle is
    /// so far along from the place one sits down on.
    Long(f32),
    /// A cushion on the edge of a pit with a hearth in it (#2174).
    Pit,
}

impl Piece {
    fn slug(self) -> &'static str {
        match self {
            Self::Air | Self::Bench | Self::Long(_) | Self::Pit => "bench",
            Self::Stool => "square_chess_table",
        }
    }

    fn solid(self) -> Vec<(Vec3, Collider)> {
        match self {
            Self::Air => Vec::new(),
            Self::Bench => vec![
                (
                    Vec3::new(0.0, 0.225, -0.04),
                    Collider::cuboid(1.42, 0.45, 0.5),
                ),
                (Vec3::new(0.0, 0.7, 0.32), Collider::cuboid(1.42, 0.5, 0.1)),
            ],
            Self::Stool => vec![
                (Vec3::new(0.0, 0.36, 0.0), Collider::cuboid(0.8, 0.72, 0.8)),
                (Vec3::new(-0.64, 0.225, 0.0), Collider::cylinder(0.18, 0.45)),
                (Vec3::new(0.64, 0.225, 0.0), Collider::cylinder(0.18, 0.45)),
            ],
            Self::Long(along) => {
                let x = AT.x + along;
                let bench = |z: f32| (Vec3::new(x, 0.43, z), Collider::cuboid(2.3, 0.055, 0.34));
                let table = Collider::cuboid(2.6, 0.05, 0.8);
                vec![
                    bench(AT.y),
                    (Vec3::new(x, 0.745, AT.y - 0.68), table),
                    bench(AT.y - 1.36),
                ]
            }
            Self::Pit => {
                let [half_x, half_z] = [0.98, 0.86];
                let (x, z) = (AT.x + 0.46, AT.y - 0.14 - half_z);
                let mat = |x: f32, z: f32, wide: f32, deep: f32| {
                    let shape = Collider::cuboid(wide, MATS, deep);
                    (Vec3::new(x, MATS / 2.0, z), shape)
                };
                let hearth = Collider::cuboid(1.02, 0.60, 0.78);
                vec![
                    (Vec3::new(x, 0.30, z), hearth),
                    mat(x, z + half_z + 1.5, 8.0, 3.0),
                    mat(x, z - half_z - 1.5, 8.0, 3.0),
                    mat(x - half_x - 1.5, z, 3.0, 2.0 * half_z),
                    mat(x + half_x + 1.5, z, 3.0, 2.0 * half_z),
                ]
            }
        }
    }

    /// How high the floor is round it.
    fn floor(self) -> f32 {
        if matches!(self, Self::Pit) { MATS } else { 0.0 }
    }
}

/// Where the bench's first place is, and mats as high as its board but for a cushion.
const AT: Vec2 = Vec2::new(-0.3, -0.04);
const MATS: f32 = 0.38;

/// Somebody before a seat, in the game's own frames.
struct Sitter {
    app: App,
    chassis: Entity,
    root: Entity,
    place: Place,
    last: Option<Vec<Vec3>>,
    went: Option<Vec<Vec3>>,
}

/// What one frame showed of them.
struct Frame {
    going: bool,
    through: f32,
    speed: f32,
    at: Vec3,
    /// The most any joint's speed changed by since the last frame (m/s), and which.
    jolt: (f32, usize),
    hips: f32,
    /// Which joint that is.
    joint: String,
}

impl Sitter {
    /// Somebody wearing `record` who stands at `from`, `fps` frames a second.
    fn new(record: &AvatarRecord, from: Vec2, fps: f64, piece: Piece) -> Self {
        let bench = crate::catalogue::by_slug(piece.slug())
            .expect("a seat")
            .build("did:plc:sitter");
        let place = Seats::of_piece(&bench, Transform::IDENTITY)[0];
        let (hung, body) = stood_by_the_game(record.clone());
        let at = Transform::from_xyz(from.x, piece.floor() - hung.translation.y, from.y)
            .looking_to(Vec3::new(-from.x, 0.0, -from.y), Vec3::Y);
        let (mut app, chassis) = frame_rate_app_with(record, at, None, &[], fps, |app| {
            app.add_plugins(bevy_symbios_avatar::AvatarPlugin)
                .init_asset::<StandardMaterial>()
                .init_asset::<Image>()
                .init_asset::<SkinnedMeshInverseBindposes>()
                .init_resource::<SitDown>()
                .add_message::<super::FacingSet>()
                .insert_resource(Seats::with(vec![place]))
                .add_systems(
                    FixedUpdate,
                    go_to_seat.after(super::footing::stand_on_slopes),
                )
                .add_systems(
                    Update,
                    fill_rigged_drive
                        .before(drive_avatar_bodies)
                        .in_set(AvatarSystems::Animate),
                );
            sit_them_down(app);
            for (at, shape) in piece.solid() {
                app.world_mut()
                    .spawn((RigidBody::Static, shape, Transform::from_translation(at)));
            }
        });
        let mut body = Some(body);
        app.world_mut()
            .run_system_once(
                move |mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut poses: ResMut<Assets<SkinnedMeshInverseBindposes>>| {
                    if let Some(body) = body.take() {
                        install_built_body(
                            &mut commands,
                            chassis,
                            -hung.translation.y,
                            body,
                            &[],
                            &mut meshes,
                            &mut materials,
                            &mut images,
                            &mut poses,
                        );
                    }
                },
            )
            .expect("it runs");
        let mut roots = app.world_mut().query_filtered::<Entity, With<RiggedRoot>>();
        let root = roots.single(app.world()).expect("one body");
        Self {
            app,
            chassis,
            root,
            place,
            last: None,
            went: None,
        }
    }

    /// The next frame.
    fn frame(&mut self) -> Frame {
        self.app.update();
        let world = self.app.world();
        let it = world.entity(self.root);
        let at = it.get::<GlobalTransform>().expect("placed");
        let rig = &it.get::<AvatarBody>().expect("a body").avatar.rig;
        // None on the frame it lands.
        let posed = it.get::<AvatarPose>().map_or_else(
            || symbios_avatar::anim::Pose::rest(rig).forward(rig),
            |pose| pose.0.forward(rig),
        );
        let now: Vec<Vec3> = posed
            .positions
            .iter()
            .map(|joint| at.transform_point(*joint))
            .collect();
        let dt = world.resource::<Time>().delta_secs().max(1e-6);
        let goes: Option<Vec<Vec3>> = self
            .last
            .as_ref()
            .map(|last| now.iter().zip(last).map(|(a, b)| (*a - *b) / dt).collect());
        let jolt = goes
            .as_ref()
            .zip(self.went.as_ref())
            .map_or((0.0, 0), |(goes, went)| {
                goes.iter()
                    .zip(went)
                    .map(|(a, b)| a.distance(*b))
                    .enumerate()
                    .map(|(joint, jolt)| (jolt, joint))
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .expect("joints")
            });
        let frame = Frame {
            going: world.resource::<SitDown>().is_going(),
            through: it.get::<Seated>().map_or(0.0, Seated::through),
            speed: it.get::<Drive>().expect("driven").velocity.length(),
            at: world.get::<Position>(self.chassis).expect("a body").0,
            jolt,
            hips: now[0].y,
            joint: format!("{:?}", rig.joints[jolt.1].role),
        };
        (self.last, self.went) = (Some(now), goes);
        frame
    }
}

/// A person as stout as they come.
fn stout() -> AvatarRecord {
    let mut record = super::footing_tests::person();
    let crate::pds::LocomotionConfig::Humanoid(params) = &mut record.locomotion else {
        unreachable!("a person walks");
    };
    params.capsule_radius = crate::pds::Fp(0.34);
    record
}

/// Whoever sits down goes there and down in one go (#2170): the bench, which holds
/// them off the place they were sent to, neither throws them back nor gets them up
/// again, and once they sit they sit still.
#[test]
fn one_sits_down_on_a_solid_bench_in_one_go() {
    for (who, record) in [
        ("anybody", super::footing_tests::person()),
        ("stout", stout()),
    ] {
        for from in [
            Vec2::new(0.5, -1.9),
            Vec2::new(-0.3, -1.2),
            // From beside it, round its end.
            Vec2::new(1.25, -0.2),
        ] {
            let mut it = Sitter::new(&record, from, 60.0, Piece::Bench);
            for _ in 0..90 {
                it.frame();
            }
            let place = it.place;
            it.app.world_mut().resource_mut::<SitDown>().ask(place);
            let (mut through, mut there) = (0.0, None);
            for k in 0..60 * 6 {
                let f = it.frame();
                let at = format!("{who} from {from}, {:.2} s on", k as f32 / 60.0);
                assert!(f.through >= through, "{at}: up again from {through}");
                through = f.through;
                if !f.going && there.is_none() {
                    there = Some(k);
                }
                if through > 0.1 {
                    assert!(f.jolt.0 < 1.0, "{at}: {} by {} m/s", f.joint, f.jolt.0);
                }
            }
            let there = there.expect("arrives");
            assert!(
                there < 60 * 3,
                "{who} from {from}: there after {there} frames"
            );
            assert!(through >= 1.0, "{who} from {from}: down {through}");
        }
    }
}

/// Between a stool and its table there is no room for anybody (#2170): they sit down
/// there all the same, and get up and away again without being thrown about.
#[test]
fn one_sits_down_at_a_table_and_gets_up_again() {
    for (who, record) in [
        ("anybody", super::footing_tests::person()),
        ("stout", stout()),
    ] {
        for (from, leaves) in [
            (Vec2::new(-0.9, -1.2), KeyCode::KeyD),
            (Vec2::new(-0.4, 1.1), KeyCode::KeyA),
            (Vec2::new(-1.5, 0.5), KeyCode::KeyS),
            (Vec2::new(-0.9, -1.2), KeyCode::KeyW),
        ] {
            let mut it = Sitter::new(&record, from, 60.0, Piece::Stool);
            let mut stood = 0.0;
            for _ in 0..90 {
                stood = it.frame().at.y;
            }
            let place = it.place;
            it.app.world_mut().resource_mut::<SitDown>().ask(place);
            let mut through = 0.0;
            for k in 0..60 * 6 {
                let f = it.frame();
                let at = format!(
                    "{who} from {from}, {:.2} s on, at {}",
                    k as f32 / 60.0,
                    f.at
                );
                assert!(f.through >= through, "{at}: up again from {through}");
                assert!(f.speed < 2.0, "{at}: thrown at {} m/s", f.speed);
                assert!((f.at.y - stood).abs() < 0.06, "{at}: not on the floor");
                through = f.through;
            }
            assert!(through >= 1.0, "{who} from {from}: down {through}");
            it.app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(leaves);
            let mut last = Vec3::ZERO;
            for k in 0..60 * 3 {
                let f = it.frame();
                let at = format!(
                    "{who}, {leaves:?} for {:.2} s, at {}",
                    k as f32 / 60.0,
                    f.at
                );
                assert!(f.speed < 7.0, "{at}: thrown at {} m/s", f.speed);
                assert!((f.at.y - stood).abs() < 0.25, "{at}: not on the floor");
                last = f.at;
            }
            let gone = last.xz().distance(place.before);
            // Backwards is their own stool, which stays where it is.
            let least = if leaves == KeyCode::KeyA { 0.0 } else { 1.0 };
            assert!(gone >= least, "{who} {leaves:?}: {gone:.2} m away");
            println!("{who} {leaves:?}: {gone:.2} m away");
        }
    }
}

/// At a long table one gets to a place on its bench over the bench and along it, to
/// the middle one as to the one at its end (#2174), and away from it again.
#[test]
fn one_sits_down_at_a_long_table() {
    for (along, from, leaves) in [
        (0.0, Vec2::new(0.2, 1.0), KeyCode::KeyA),
        (0.0, Vec2::new(-0.5, 0.7), KeyCode::KeyD),
        (-0.6, Vec2::new(1.1, 0.1), KeyCode::KeyD),
        (-0.6, Vec2::new(0.9, -0.6), KeyCode::KeyA),
        (0.6, Vec2::new(-1.2, 0.5), KeyCode::KeyW),
    ] {
        let record = super::footing_tests::person();
        let mut it = Sitter::new(&record, from, 60.0, Piece::Long(along));
        let mut stood = 0.0;
        for _ in 0..90 {
            stood = it.frame().at.y;
        }
        let place = it.place;
        it.app.world_mut().resource_mut::<SitDown>().ask(place);
        let mut through = 0.0;
        for k in 0..60 * 6 {
            let f = it.frame();
            let at = format!("{along} from {from}, {k} frames on, at {}", f.at);
            assert!(f.through >= through, "{at}: up again from {through}");
            assert!(f.speed < 2.0, "{at}: thrown at {} m/s", f.speed);
            assert!((f.at.y - stood).abs() < 0.06, "{at}: not on the floor");

            through = f.through;
        }

        assert!(through >= 1.0, "{along} from {from}: down {through}");
        it.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(leaves);
        let mut last = Vec3::ZERO;
        for k in 0..60 * 4 {
            let f = it.frame();
            let at = format!("{along}, {leaves:?}, {k} frames on, at {}", f.at);
            assert!(f.speed < 7.0, "{at}: thrown at {} m/s", f.speed);
            assert!((f.at.y - stood).abs() < 0.25, "{at}: not on the floor");
            last = f.at;
        }
        let gone = last.xz().distance(place.before);
        assert!(gone > 1.0, "{along}, {leaves:?}: {gone:.2} m away");
    }
}

/// Onto a cushion on the edge of a pit one sits down from the mats, with one's feet in
/// the pit (#2174), and walks out of it again.
#[test]
fn one_sits_down_on_the_edge_of_a_pit() {
    for (from, leaves) in [
        (Vec2::new(-0.3, 0.7), KeyCode::KeyA),
        (Vec2::new(0.4, 0.3), KeyCode::KeyD),
    ] {
        let record = super::footing_tests::person();
        let mut it = Sitter::new(&record, from, 60.0, Piece::Pit);
        assert!(it.place.at.xz().distance(AT) < 0.01, "{}", it.place.at);
        let mut stood = 0.0;
        for _ in 0..90 {
            stood = it.frame().at.y;
        }
        let place = it.place;
        it.app.world_mut().resource_mut::<SitDown>().ask(place);
        let (mut through, mut last) = (0.0, Vec3::ZERO);
        for k in 0..60 * 6 {
            let f = it.frame();
            let at = format!("from {from}, {k} frames on, at {}", f.at);
            assert!(f.through >= through, "{at}: up again from {through}");
            assert!(f.speed < 3.0, "{at}: thrown at {} m/s", f.speed);
            (through, last) = (f.through, f.at);
        }

        assert!(through >= 1.0, "from {from}: down {through} at {last}");
        assert!((stood - last.y - MATS).abs() < 0.04, "{last}: in the pit");
        it.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(leaves);
        for k in 0..60 * 4 {
            let f = it.frame();
            let at = format!("{leaves:?}, {k} frames on, at {}", f.at);
            assert!(f.speed < 7.0, "{at}: thrown at {} m/s", f.speed);
            last = f.at;
        }
        let gone = last.xz().distance(place.before);
        assert!(gone > 1.0, "{leaves:?}: {gone:.2} m away at {last}");
    }
}

#[test]
#[ignore = "a look at the numbers"]
fn look_at_somebody_sitting_down() {
    let fps = std::env::var("FPS").map_or(60.0, |fps| fps.parse().expect("a number"));
    for (piece, from, record) in [
        (
            Piece::Air,
            Vec2::new(0.5, -1.9),
            super::footing_tests::person(),
        ),
        (
            Piece::Bench,
            Vec2::new(0.5, -1.9),
            super::footing_tests::person(),
        ),
        (
            Piece::Bench,
            Vec2::new(1.25, -0.2),
            super::footing_tests::person(),
        ),
        (Piece::Bench, Vec2::new(0.5, -1.9), stout()),
        (
            Piece::Stool,
            Vec2::new(-0.9, -1.2),
            super::footing_tests::person(),
        ),
    ] {
        let mut it = Sitter::new(&record, from, fps, piece);
        for _ in 0..(1.5 * fps) as usize {
            it.frame();
        }
        let place = it.place;
        it.app.world_mut().resource_mut::<SitDown>().ask(place);
        println!("solid {piece:?}, from {from}, place {place:?}");
        let mut was = (true, 0.0f32);
        for k in 0..(9.0 * fps) as usize {
            let f = it.frame();
            let turns = f.through < was.1 || f.going != was.0;
            if f.jolt.0 > 0.35 || turns || k % (fps as usize / 4) == 0 {
                println!(
                    "{:6.3} going {:5} speed {:.3} through {:.3} at {:+.3} {:+.3} hips {:.3} jolt {:.2} of {}{}",
                    k as f64 / fps,
                    f.going,
                    f.speed,
                    f.through,
                    f.at.x - place.before.x,
                    f.at.z - place.before.y,
                    f.hips,
                    f.jolt.0,
                    f.joint,
                    if turns { " <--" } else { "" }
                );
            }
            was = (f.going, f.through);
        }
    }
}
