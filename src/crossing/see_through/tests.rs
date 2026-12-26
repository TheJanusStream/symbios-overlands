//! What is seen in an opening, and on the way through it.

use super::*;

const HERE: &str = "did:plc:here";

fn at_step(step: Step, settings: LocalSettings) -> World {
    let mut world = World::new();
    world.insert_resource(Eased(step));
    world.insert_resource(settings);
    world.insert_resource(CurrentRoomDid(HERE.into()));
    world
}

/// Each level falls back to the one before as the machine keeps up less,
/// and the setting has the last word.
#[test]
fn what_is_shown_goes_down_with_the_machine() {
    let shown = |step, settings| level(&at_step(step, settings), None);
    let usual = LocalSettings::default;
    assert_eq!(shown(Step::Full, usual()), Level::Living);
    assert_eq!(shown(Step::Light, usual()), Level::Picture);
    assert_eq!(shown(Step::Lean, usual()), Level::Nothing);
    let held = LocalSettings {
        ease_off: false,
        ..usual()
    };
    assert_eq!(shown(Step::Lean, held), Level::Living, "held as it is");
    let off = LocalSettings {
        see_through: false,
        ..usual()
    };
    assert_eq!(shown(Step::Full, off), Level::Nothing);
    assert_eq!(level(&World::new(), None), Level::Living, "the tool");
}

/// Where the living place was too much there is a picture, and in the next
/// region it is tried again.
#[test]
fn what_was_too_much_is_a_picture_in_that_region() {
    let world = at_step(Step::Full, LocalSettings::default());
    assert_eq!(level(&world, Some(HERE)), Level::Picture);
    assert_eq!(level(&world, Some("did:plc:there")), Level::Living);
}

/// Slow frames while a view is built are no reason to draw less, unless that
/// never ends.
#[test]
fn a_view_that_is_built_is_no_slow_machine() {
    let mut seeing = SeeThrough::default();
    assert!(!seeing.is_building());
    let view = |ready, built_for| View {
        key: Key::default(),
        did: "did:plc:there".into(),
        to: "arch".into(),
        living: None,
        still: None,
        side: None,
        far: None,
        ready,
        rest: 0.0,
        built_for,
        waited: 0.0,
        shown: 0.0,
        stood: None,
        last: None,
    };
    for (ready, built_for, building) in
        [(false, 1.0, true), (false, 60.0, false), (true, 1.0, false)]
    {
        seeing.view = Some(view(ready, built_for));
        assert_eq!(seeing.is_building(), building, "{ready} {built_for}");
    }
}

/// A still picture shows more than the opening on every side, and fills
/// its texture one way.
#[test]
fn a_still_picture_has_some_to_spare() {
    let frame = |at: Vec3| {
        Frame::of(
            &GlobalTransform::from(Transform::from_translation(at)),
            Vec3::new(3.0, 2.5, 0.0),
        )
        .expect("it stands")
    };
    let window = Window::of(frame(Vec3::ZERO), frame(Vec3::X * 90.0), Vec3::NEG_Z * 4.0)
        .expect("one stands before it");
    let still = Still::of(&window, 1);
    assert!(still.piece.low.x < -1.5 && still.piece.high.x > 1.5);
    assert!(still.piece.low.y < 0.0 && still.piece.high.y > 2.5);
    let filled = still.filled();
    assert!(filled.x == PICTURE.x || filled.y == PICTURE.y, "{filled}");
    assert!(filled.x <= PICTURE.x && filled.y <= PICTURE.y);
}

const THERE: &str = "did:plc:there";
const PASSED: f32 = 1.0 / 60.0;

/// Somebody before an opening behind which the far region lives, and what they
/// see. Nothing is drawn: where the pane stands and what of the screen it fills
/// is worked out as its shader does.
struct Looking {
    app: App,
    seeing: SeeThrough,
    body: Entity,
    camera: Entity,
    opening: Entity,
}

impl Looking {
    /// Before an opening of `size` on the origin whose front is towards -Z.
    fn at(size: Vec3) -> Self {
        let mut app = far_world::tests::game();
        let world = app.world_mut();
        world.init_resource::<Assets<PaneMaterial>>();
        world.init_resource::<CameOut>();
        world.insert_resource(CurrentRoomDid(HERE.into()));
        world.insert_resource(NextRegion::told(THERE, Ok(Vec::new())));
        let key: Key = (0, Vec::new());
        let gate = Gate {
            verdict: Verdict::Open,
            ..default()
        };
        let half = crate::pds::Half {
            name: "near".into(),
            to: "far".into(),
            ..default()
        };
        let opening = Opening {
            half,
            target_did: THERE.into(),
            target_pos: Vec3::ZERO,
            size,
            key: key.clone(),
            arrives: true,
        };
        let opening = world.spawn((opening, gate, GlobalTransform::IDENTITY)).id();
        let body = world.spawn((LocalPlayer, GlobalTransform::IDENTITY)).id();
        let camera = world
            .spawn((
                Camera3d::default(),
                Camera {
                    viewport: Some(Viewport {
                        physical_size: UVec2::new(1280, 720),
                        ..default()
                    }),
                    ..default()
                },
                crate::camera::WorldCamera,
                Projection::Perspective(PerspectiveProjection {
                    aspect_ratio: 16.0 / 9.0,
                    ..default()
                }),
            ))
            .id();
        let show = crate::next_region::ToShow {
            record: crate::seeded_defaults::build_room_for_did(THERE),
            ground: None,
            layers: None,
        };
        let mut far = FarWorld::new(world, THERE, show, LocalSettings::default());
        let mirror = Mirror::new(&mut far, "far", true);
        let there = Transform::from_xyz(90.0, 0.0, 40.0).with_rotation(Quat::from_rotation_y(1.0));
        let seeing = SeeThrough {
            view: Some(View {
                key,
                did: THERE.into(),
                to: "far".into(),
                living: Some((far, mirror)),
                still: None,
                side: None,
                far: Frame::of(&GlobalTransform::from(there), size),
                ready: true,
                rest: 0.0,
                built_for: 0.0,
                waited: 0.0,
                shown: 1.0,
                stood: None,
                last: None,
            }),
            ..default()
        };
        Self {
            app,
            seeing,
            body,
            camera,
            opening,
        }
    }

    /// Look out of the body, or at it.
    fn in_first_person(mut self) -> Self {
        let out = FirstPerson::looking_out_of(self.body);
        self.app.insert_resource(out);
        self
    }

    /// One frame with the body's middle at `body` and the eye at `eye`, looking
    /// `yaw` to the left of straight in.
    fn frame(&mut self, body: Vec3, eye: Vec3, yaw: f32) -> &mut Self {
        let world = self.app.world_mut();
        world
            .resource_mut::<Time<Real>>()
            .advance_by(Duration::from_secs_f32(PASSED));
        *world.get_mut::<GlobalTransform>(self.body).unwrap() =
            GlobalTransform::from_translation(body);
        let turn = Quat::from_rotation_y(std::f32::consts::PI + yaw);
        *world.get_mut::<GlobalTransform>(self.camera).unwrap() =
            GlobalTransform::from(Transform::from_translation(eye).with_rotation(turn));
        self.seeing.go_on(world);
        self
    }

    fn go_through(&mut self) {
        let passage = Passage::under_way(HERE, "near", THERE, "far");
        self.app.insert_resource(passage);
    }

    /// How much of the screen the far region fills.
    fn share(&self) -> f32 {
        let world = self.app.world();
        let Some(rig) = &self.seeing.rig else {
            return 0.0;
        };
        if world.get::<Visibility>(rig.pane) != Some(&Visibility::Visible) {
            return 0.0;
        }
        let camera = world.get::<GlobalTransform>(self.camera).unwrap();
        let eye = camera.translation();
        let painted = *world.get::<Transform>(rig.pane).unwrap();
        let shows = &rig.material_shows;
        let up = (std::f32::consts::FRAC_PI_4 / 2.0).tan();
        let mut filled = 0;
        const SIDE: i32 = 20;
        for x in -SIDE..=SIDE {
            for y in -SIDE..=SIDE {
                let on_screen = Vec2::new(x as f32, y as f32) / SIDE as f32 * 0.999;
                let way = camera.rotation()
                    * Vec3::new(on_screen.x * up * 16.0 / 9.0, on_screen.y * up, -1.0);
                // What it is painted on,
                let ahead = painted.rotation * Vec3::Z;
                let along = (painted.translation - eye).dot(ahead) / way.dot(ahead);
                let met = eye + way * along;
                let on = painted.to_matrix().inverse().transform_point3(met);
                // and the opening's own edges (`see_through.wesl`).
                let from = shows.from_world.transform_point3(eye);
                let to = shows.from_world.transform_point3(met);
                let to_pane = -from.z / (to.z - from.z).max(1.0e-5);
                let at = from + (to - from) * to_pane;
                filled += i32::from(
                    along > 0.1
                        && on.truncate().abs().max_element() <= 0.5
                        && at.x.abs() <= shows.size.x * 0.5
                        && (0.0..=shows.size.y).contains(&at.y)
                        && shows.picture.z > 0.0,
                );
            }
        }
        filled as f32 / (2 * SIDE + 1).pow(2) as f32
    }

    /// The region one was in is taken down, and the other built.
    fn swap_regions(&mut self) {
        let world = self.app.world_mut();
        world.despawn(self.opening);
        world.insert_resource(CurrentRoomDid(THERE.into()));
        world.insert_resource(NextRegion::default());
    }
}

const LINE: Vec3 = Vec3::new(3.0, 3.0, 0.0);
const CABIN: Vec3 = Vec3::new(3.0, 3.0, 2.0);

/// The eyes of a person are ahead of their middle, which is what goes through:
/// from the last step before the pane until the other region stands, nothing of
/// this one shows between - whichever way they look, and for as long as they
/// stand there with their eyes through and their body not.
#[test]
fn nothing_shows_between_the_pane_and_the_way_through() {
    const EYES_AHEAD: Vec3 = Vec3::new(0.0, 0.7, 0.16);
    for (size, line) in [(LINE, 0.0), (CABIN, -1.0)] {
        for yaw in [0.0, 0.6] {
            let mut one = Looking::at(size).in_first_person();
            let mut z = line - 0.3;
            while z < line {
                let body = Vec3::new(0.0, 0.9, z);
                one.frame(body, body + EYES_AHEAD, yaw);
                // A line fills the screen from close by; a cabin keeps its
                // inside till one is in it.
                let past = z + EYES_AHEAD.z >= line;
                if past && size.z == 0.0 {
                    assert_eq!(one.share(), 1.0, "{size} {yaw} {z}");
                }
                assert!(one.share() > 0.1, "{size} {yaw} {z}");
                z += 0.011;
            }
            // Half a second with the middle just short of it.
            let body = Vec3::new(0.0, 0.9, line - 0.001);
            for _ in 0..30 {
                one.frame(body, body + EYES_AHEAD, yaw);
                assert!(one.share() > 0.1);
            }
            let body = Vec3::new(0.0, 0.9, line + 0.02);
            one.go_through();
            one.frame(body, body + EYES_AHEAD, yaw);
            assert_eq!(one.share(), 1.0, "over the line {size} {yaw}");
            assert!(one.seeing.covers());
            one.swap_regions();
            // Wherever the body waits, and whatever the camera does there.
            for i in 0..90 {
                let waits = Vec3::new(-40.0, 0.0, i as f32);
                one.frame(waits, waits + Vec3::Y, i as f32 * 0.1);
                assert_eq!(one.share(), 1.0, "while it is built");
            }
            one.app.world_mut().remove_resource::<Passage>();
            for _ in 0..40 {
                one.frame(body, body + EYES_AHEAD, 0.0);
            }
            assert_eq!(one.share(), 0.0, "it has given way");
            assert!(!one.seeing.covers());
        }
    }
}

/// However a frame happens to fall: millimetre by millimetre up to the pane and
/// through it, at every turn of the head, there is no place from which the
/// opening is empty.
#[test]
fn no_place_before_the_pane_leaves_it_empty() {
    for (size, line) in [(LINE, 0.0), (CABIN, -1.0)] {
        for yaw in [-0.6, 0.0, 0.6] {
            let mut one = Looking::at(size).in_first_person();
            for step in 0..=80 {
                let eye = Vec3::new(0.0, 1.6, line - 0.06 + step as f32 * 0.001);
                one.frame(eye - Vec3::new(0.0, 0.7, 0.16), eye, yaw);
                let least = if size.z == 0.0 { 1.0 } else { 0.1 };
                assert!(one.share() >= least, "{size} {yaw} {step} {}", one.share());
            }
        }
    }
    // Who stands with their back to it, or goes along it, sees this region.
    let mut one = Looking::at(LINE).in_first_person();
    for step in 0..=20 {
        let body = Vec3::new(0.0, 0.9, -0.001 * step as f32);
        one.frame(
            body,
            body + Vec3::new(0.0, 0.7, -0.01),
            std::f32::consts::PI,
        );
        assert_eq!(one.share(), 0.0, "{step}");
    }
}

/// The eyes of who drives are at the car's nose, two metres and a half ahead
/// of its middle: the pane goes along that far, at any turn of the head.
#[test]
fn a_car_is_through_with_its_nose_long_before_its_middle() {
    const NOSE: Vec3 = Vec3::new(0.0, 0.6, 2.5);
    let mut one = Looking::at(LINE).in_first_person();
    for step in 0..=26 {
        let body = Vec3::new(0.0, 0.8, -2.65 + step as f32 * 0.1);
        for yaw in [-1.2, 0.0, 1.2] {
            one.frame(body, body + NOSE, yaw);
            if body.z + NOSE.z >= 0.0 {
                assert_eq!(one.share(), 1.0, "{body} {yaw}");
            }
        }
    }
    let body = Vec3::new(0.0, 0.8, 0.1);
    one.go_through();
    one.frame(body, body + NOSE, 0.0);
    assert_eq!(one.share(), 1.0);
    assert!(one.seeing.covers());
}

/// Going through while the view is still coming up, there is the curtain, and
/// till that hangs what one saw stays.
#[test]
fn a_view_that_is_only_coming_up_stays_till_the_curtain_hangs() {
    let mut one = Looking::at(LINE).in_first_person();
    one.seeing.view.as_mut().unwrap().shown = 0.2;
    let body = Vec3::new(0.0, 0.9, 0.02);
    one.go_through();
    one.frame(body, body + Vec3::new(0.0, 0.7, 0.16), 0.0);
    assert!(!one.seeing.covers());
    assert_eq!(one.share(), 1.0);
}

/// The camera behind a body that walks towards it is through before the body:
/// it sees this region from the other side till the body goes, and then the
/// other region from where it stands - no curtain either.
#[test]
fn a_camera_ahead_of_its_body_sees_this_region_till_the_body_is_through() {
    for (size, line) in [(LINE, 0.0), (CABIN, -1.0)] {
        for away in [0.3, 1.2, 9.0] {
            let mut one = Looking::at(size);
            let back = std::f32::consts::PI;
            let body = Vec3::new(0.0, 0.9, line - 0.05);
            let eye = |body: Vec3| body + Vec3::new(0.0, 1.0, away);
            for _ in 0..3 {
                one.frame(body, eye(body), back);
                assert_eq!(one.share(), 0.0, "{size} {away}");
            }
            let body = Vec3::new(0.0, 0.9, line + 0.02);
            one.go_through();
            one.frame(body, eye(body), back);
            assert_eq!(one.share(), 1.0, "{size} {away}");
        }
    }
}

/// Out of an opening and not a step away from it, it does not take one in: it
/// shows no more of the other region than one could get to, on neither side.
/// A step away it does both again.
#[test]
fn an_opening_one_has_just_come_out_of_shows_where_one_is() {
    let mut one = Looking::at(LINE).in_first_person();
    let key = one.seeing.view.as_ref().unwrap().key.clone();
    one.app.insert_resource(CameOut(Some(key)));
    for z in [-0.2, -0.1, 0.1] {
        let body = Vec3::new(0.0, 0.9, z);
        one.frame(body, body + Vec3::new(0.0, 0.7, 0.16), 0.0);
        assert_eq!(one.share(), 0.0, "{z}");
    }
    one.app.insert_resource(CameOut(None));
    let body = Vec3::new(0.0, 0.9, -0.4);
    for _ in 0..60 {
        one.frame(body, body + Vec3::new(0.0, 0.7, 0.16), 0.0);
    }
    assert_eq!(one.share(), 1.0);
}

/// Where the machine keeps up only with a picture of the far region, that goes
/// along before the eye as well.
#[test]
fn a_still_picture_goes_along_before_the_eye() {
    let mut one = Looking::at(LINE).in_first_person();
    one.app.insert_resource(Eased(Step::Light));
    for step in 0..40 {
        let body = Vec3::new(0.0, 0.9, -0.3 + step as f32 * 0.007);
        one.frame(body, body + Vec3::new(0.0, 0.7, 0.16), 0.0);
        assert!(one.share() > 0.99, "{step} {}", one.share());
    }
    assert!(one.seeing.view.as_ref().unwrap().living.is_none());
}
