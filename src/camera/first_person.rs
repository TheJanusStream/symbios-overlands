//! First person (#1745): zoom in past the orbit's closest distance and the
//! camera moves into the body's own eyes; zoom out and it comes back.
//!
//! **One camera, still the orbit's.** A second world camera silently breaks
//! every query that means "the camera" (#1300), so first person is not a
//! camera of its own: it is where [`place_first_person_camera`] puts the one
//! world camera after `bevy_panorbit_camera` has run. The crate keeps reading
//! right-drag and one-finger touch into its yaw and pitch exactly as it does
//! to orbit, so turning the head is the gesture that orbits, with the same
//! smoothing; only its zoom is held while the eyes look (its zoom sensitivity
//! goes to 0, [`switch_view`]). On foot the eyes look level with the world
//! along the orbit's yaw and pitch, from the rig's eye line where its pose
//! carries it - a swim's crawl or a sit followed whole, the walk's bob eased
//! to a share of itself ([`ease_drift`], #1749) - a four-legged beast's eye
//! line being its seated eyes, not the landmark (`EyeLine::of_body`, #1804),
//! and a winged body's too (#1880).
//! In a vehicle they ride its nose, where its box ends straight ahead (#1751),
//! turning,
//! pitching and banking with it, and the orbit stops following the vehicle's
//! turns (`follow_local_player`): its yaw since the eyes were entered is how
//! far the head is turned from straight ahead. A body in flight (#1880) is
//! ridden the same way from its own eyes: the flight turns, pitches and banks
//! its chassis, so the eyes ride it. A take-off is a hop the player makes over
//! and over, not a boarding: the head keeps its turn and its pitch on the
//! body through it and through the landing, the chassis' attitude eased into
//! the eyes and out of them over [`ATTITUDE_EASE_S`], and a body is ridden
//! only once it has been off its feet longer than [`RIDES_AFTER_S`] - a tap
//! of Space in the water lifts it for one step - and no longer from the frame
//! it is on them.
//!
//! **Into the eyes and out again.** The move takes
//! [`cfg::FIRST_PERSON_BLEND_S`] each way, eased: the camera is placed between
//! the orbit's own pose and the eyes' by how far the move has come, so the
//! zoom seems to carry on through the floor and back. Leaving puts the orbit
//! behind the body looking the way the eyes were turned, at the pitch it had
//! before them.
//!
//! **What switches.** A zoom-in that carries on at the orbit's floor
//! ([`cfg::ZOOM_LOWER_LIMIT`]) once it has rested there, and a zoom-out from
//! the eyes ([`ZoomPush`]); V from the keyboard (`ui::shortcuts`); opening the
//! Avatar editor, or the body going away, back to the orbit. The zoom half is
//! the player's to switch off (`LocalSettings::zoom_into_first_person`); V
//! works either way. The game reads the wheel, the pinch and the two-finger
//! spread itself, beside the crate: the crate clamps a zoom at its floor and
//! says nothing, so a zoom past it is invisible in its state.
//!
//! **The body leaves the view, its shadow stays.** Past
//! [`cfg::FIRST_PERSON_HIDE_AT`] of the move the chassis carries
//! `Propagate<RenderLayers>` onto [`cfg::FIRST_PERSON_BODY_LAYER`], which the
//! world camera does not draw and the sun shadows, so a body (and all it
//! wears, and its stand-in) is gone from its own view and still throws its
//! shadow on the ground. Peers are drawn as ever. `RenderLayers` does not
//! propagate down a hierarchy by itself in Bevy 0.19, and propagated, it is
//! taken off every descendant again when the source goes
//! ([`register_render_layer_propagation`]).
//!
//! **The eyes see through a perspective lens** whatever the projection
//! setting, as the agent's eye view does: an orthographic camera at eye
//! height is a wall of ground under a band of sky (`follow_projection_setting`).
//!
//! **Mouse look** (#1754), a Settings choice: in the eyes the pointer is held
//! and hidden and the mouse turns the head with no button down
//! ([`follow_mouse_look`]); a crosshair marks the screen's centre
//! (`ui::crosshair`), picks are aimed there (`editor_gizmo::ScenePick`), no
//! press grabs a gizmo, which aims by the hidden pointer, and egui hears no
//! pointer (`gate_camera_on_gui`). Esc frees the pointer
//! (`ui::shortcuts`), and so does a dialog wanting an answer; a click on the
//! world takes it back, and is nothing else. On the web the browser's letting
//! go of the lock frees it too.
//!
//! **A landing turns the eyes** (#1750): a gateway's landing or a return to
//! the spawn says which way it set the body down (`player::FacingSet`), and
//! the eyes of a body on foot turn to it - the walk turns the body to the
//! eyes, so the landing's facing would otherwise be lost.
//!
//! **The body faces where the eyes look** (#1746). On foot the walk turns
//! the chassis to the eyes' way rather than to its travel
//! (`player::humanoid`), so A, D and S step it sideways and back, and its
//! rig reads the stride off the travel against the facing
//! (`player::rigged::motion::fill_rigged_drive`). Peers learn the view from
//! [`crate::protocol::OverlandsMessage::FirstPerson`], since a body turning
//! toward its travel must keep the straight stride and nothing in a pose
//! sample tells the two apart.

use bevy::app::{HierarchyPropagatePlugin, Propagate, PropagateSet};
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy_panorbit_camera::PanOrbitCamera;
use bevy_symbios_avatar::{AvatarBody, AvatarPose};
use symbios_avatar::rig::Landmark;

use super::under_a_roof::UnderARoof;
use super::{BeastFraming, IsWorldCamera, WorldCamera, clear_of_terrain};
use crate::config::camera as cfg;
use crate::interaction::locomotion::{locomotion_reach, locomotion_total_height};
use crate::pds::LocomotionConfig;
use crate::pds::avatar::RiggedKind;
use crate::player::{Flight, RiggedRoot, VehicleChassis};
use crate::state::{LiveAvatarRecord, LocalPlayer, LocalSettings};
use crate::terrain::FinishedHeightMap;

/// Which view the world camera gives (#1745).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CameraView {
    /// The third-person orbit round the body.
    #[default]
    Orbit,
    /// Through the body's own eyes.
    Eyes,
}

/// The world camera's first-person state (#1745): the view asked for, how far
/// the camera has come toward it, and what the eyes changed in the orbit, to
/// give back when they leave.
#[derive(Resource, Debug, Default)]
pub struct FirstPerson {
    /// The view the player asked for.
    view: CameraView,
    /// How far the camera has come from the orbit toward the eyes, 0 to 1, in
    /// time; the pose eases it.
    blend: f32,
    /// Zoom gathered toward the next switch.
    push: ZoomPush,
    /// A switch asked for since the last frame: V.
    toggle: bool,
    /// The orbit yaw that meant "straight ahead" when the eyes rode a
    /// vehicle: the orbit's yaw since then is the head's turn.
    ahead_yaw: Option<f32>,
    /// On the way out of a vehicle's eyes, the head's turn on the vehicle as
    /// they left: the eyes' half of the move holds it while the orbit,
    /// counted from the world again, takes over.
    leaving_turn: Option<f32>,
    /// The orbit's pitch before the eyes, to give back when they leave.
    orbit_pitch: Option<f32>,
    /// The orbit's zoom sensitivity, held at 0 while the eyes look.
    zoom_sensitivity: Option<f32>,
    /// The chassis whose body is out of the camera's view.
    hidden: Option<Entity>,
    /// Mouse look holds the pointer (#1754).
    captured: bool,
    /// Mouse look is wanted - in the eyes with the setting on - held or not.
    look_wanted: bool,
    /// When mouse look last took the pointer, for the browser's grace in
    /// granting the lock.
    captured_at: f64,
    /// How long (s) the body has been off its feet, to this frame (#1880):
    /// its eyes ride its flight once that is past [`RIDES_AFTER_S`].
    airborne_s: f32,
}

impl FirstPerson {
    /// The view the player asked for.
    pub fn view(&self) -> CameraView {
        self.view
    }

    /// Whether the camera is at the eyes or on its way to or from them: the
    /// orthographic lens waits for the orbit to be whole again.
    pub(crate) fn engaged(&self) -> bool {
        self.view == CameraView::Eyes || self.blend > 0.0
    }

    /// Whether the body is out of its own camera's view, which is then its
    /// eyes, or in its head (#2109): such an eye goes where the body goes.
    pub(crate) fn is_out_of_view(&self) -> bool {
        self.hidden.is_some()
    }

    /// Ask for the other view (V): applied on the next frame's switch.
    pub fn request_toggle(&mut self) {
        self.toggle = true;
    }

    /// Whether the orbit is to stop following a vehicle's turns: the eyes
    /// ride it, and the orbit's yaw is the head's turn.
    pub(crate) fn rides_vehicle(&self) -> bool {
        self.ahead_yaw.is_some()
    }

    /// Whether the body has flown long enough for its eyes to ride the
    /// flight ([`rides`]).
    fn aloft(&self) -> bool {
        rides(false, self.airborne_s)
    }

    /// Whether the eyes look out of a body on foot (#1746) - in the eyes, and
    /// not riding a vehicle, whose nose they ride instead. Such a body faces
    /// where the eyes look, so its stride is read off its travel against its
    /// facing, on this screen and, by `OverlandsMessage::FirstPerson`, on
    /// every peer's.
    pub fn looks_out_on_foot(&self) -> bool {
        self.view == CameraView::Eyes && !self.rides_vehicle()
    }

    /// Whether mouse look holds the pointer (#1754) - in the eyes with the
    /// setting on, until Esc frees it: the head turns with the mouse, a
    /// crosshair marks the screen's centre, and picking reads it there.
    pub fn mouse_look_captured(&self) -> bool {
        self.captured
    }

    /// Free the pointer (Esc, #1754): mouse look waits for a click on the
    /// world to take it back.
    pub fn release_mouse_look(&mut self) {
        self.captured = false;
    }

    /// Whether mouse look is wanted but the pointer is free (#1754): Esc freed
    /// it, a dialog opened, or the window lost its focus. A click on the world
    /// then takes the pointer back and is nothing else - not a pick, not a
    /// gizmo's grab.
    pub fn mouse_look_waiting(&self) -> bool {
        self.look_wanted && !self.captured
    }

    /// All the way into the eyes, for a test elsewhere that needs a body
    /// looking out of them.
    #[cfg(test)]
    pub(crate) fn looking() -> Self {
        Self {
            view: CameraView::Eyes,
            blend: 1.0,
            ..Self::default()
        }
    }

    /// The same, with the body `chassis` out of their view.
    #[cfg(test)]
    pub(crate) fn looking_out_of(chassis: Entity) -> Self {
        Self {
            hidden: Some(chassis),
            ..Self::looking()
        }
    }

    /// All the way into the eyes, mouse look holding the pointer.
    #[cfg(test)]
    pub(crate) fn mouse_looking() -> Self {
        Self {
            captured: true,
            look_wanted: true,
            ..Self::looking()
        }
    }

    /// All the way into the eyes, mouse look waiting for a click on the world
    /// to take the pointer back.
    #[cfg(test)]
    pub(crate) fn mouse_look_freed() -> Self {
        Self {
            look_wanted: true,
            ..Self::looking()
        }
    }

    /// On the way back out of the eyes: the orbit asked for, the camera still
    /// blending from the eyes to it.
    #[cfg(test)]
    pub(crate) fn leaving() -> Self {
        Self {
            view: CameraView::Orbit,
            blend: 0.5,
            ..Self::default()
        }
    }

    /// All the way into the eyes of a vehicle, straight ahead along it.
    #[cfg(test)]
    pub(crate) fn riding() -> Self {
        Self {
            ahead_yaw: Some(0.0),
            ..Self::looking()
        }
    }
}

/// Whether the ui layer holds the world camera at the orbit (#1745): while
/// the Avatar editor is open, since looking out of a body while editing it
/// makes no sense. Written once a frame in `PreUpdate` by
/// `ui::toolbar::mirror_orbit_hold`, so the camera reads a fact it owns
/// instead of importing the egui layer (#1158, #1297).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrbitHold(pub bool);

/// Zoom gathered toward a switch of view (#1745), in the orbit crate's own
/// units (one wheel notch is 1.0). Pure, so the rules test without an app.
///
/// Toward the eyes a zoom-in counts only once the orbit has rested at its
/// floor, with no zoom-in arriving, for [`cfg::ZOOM_PUSH_SETTLE_S`]: a
/// trackpad swipe that brings it down there goes on sending input for as
/// long as its momentum lasts, and each of those starts the wait again, so
/// the swipe does not fall through. [`cfg::ZOOM_PUSH_NOTCH`] of it takes the
/// camera in;
/// [`cfg::ZOOM_PULL_NOTCH`] of zoom-out brings it back. A zoom the other way
/// starts the count again, and so does [`cfg::ZOOM_PUSH_IDLE_S`] without one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ZoomPush {
    /// When the orbit came to rest at its floor, while it is there.
    floor_since: Option<f64>,
    /// Zoom gathered toward the next switch.
    gathered: f32,
    /// When the last zoom that counted came.
    last: f64,
}

impl ZoomPush {
    /// One frame's zoom - positive in, negative out - at `now`, in `view`,
    /// with the orbit at its floor or not; the view to switch to, if this
    /// frame's zoom completes a push.
    pub(crate) fn feed(
        &mut self,
        now: f64,
        view: CameraView,
        at_floor: bool,
        zoom: f32,
    ) -> Option<CameraView> {
        if self.gathered != 0.0 && now - self.last > cfg::ZOOM_PUSH_IDLE_S {
            self.gathered = 0.0;
        }
        match view {
            CameraView::Orbit => {
                if !at_floor {
                    *self = Self::default();
                    return None;
                }
                let since = *self.floor_since.get_or_insert(now);
                if zoom > 0.0 && now - since < cfg::ZOOM_PUSH_SETTLE_S {
                    // Still arriving: the rest starts from this input.
                    self.floor_since = Some(now);
                } else if zoom > 0.0 {
                    self.gathered += zoom;
                    self.last = now;
                    if self.gathered >= cfg::ZOOM_PUSH_NOTCH {
                        *self = Self::default();
                        return Some(CameraView::Eyes);
                    }
                } else if zoom < 0.0 {
                    self.gathered = 0.0;
                }
                None
            }
            CameraView::Eyes => {
                self.floor_since = None;
                if zoom < 0.0 {
                    self.gathered -= zoom;
                    self.last = now;
                    if self.gathered >= cfg::ZOOM_PULL_NOTCH {
                        *self = Self::default();
                        return Some(CameraView::Orbit);
                    }
                } else if zoom > 0.0 {
                    self.gathered = 0.0;
                }
                None
            }
        }
    }
}

/// Where a body's eyes are (#1745).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyeMount {
    /// On foot: here in the chassis' own frame - the rig's eye line where its
    /// pose carries it, or on the axis at the body's eye height. The look is
    /// the orbit's, level with the world.
    OnFoot { eye: Vec3 },
    /// In a vehicle: here in the chassis' own frame - its nose, near its top;
    /// or a body's eyes in flight (#1880). The look turns, pitches and banks
    /// with the chassis.
    Vehicle { at: Vec3 },
}

/// Whether a body's eyes ride its chassis' turning (#1745, #1880): a
/// vehicle's, and a body off its feet ([`Flight::mode`]) for `airborne_s`
/// past [`RIDES_AFTER_S`], whose chassis the flight turns, pitches and banks
/// (`player::flight`) - the walk does not turn it to the eyes there, so its
/// eyes ride it as a vehicle's ride its nose. A body only settling onto its
/// feet is still flying.
fn rides(vehicle: bool, airborne_s: f32) -> bool {
    vehicle || airborne_s > RIDES_AFTER_S
}

/// How long (s) a body is off its feet before its eyes ride its flight
/// (#1880). A flier tapping Space while it swims is lifted for one physics
/// step and put back by the water on the next (#1861): ridden at once, each
/// tap switched the eyes onto the chassis and off again, and the view the
/// peers are told with them. A take-off's leap is longer than this by far.
const RIDES_AFTER_S: f32 = 0.1;

/// How long (s) a flight's attitude takes to come into the eyes, and to go out
/// of them once the body is on its feet (#1880): taken whole on the frame,
/// a take-off's nose-up turned the view a third of a radian at once.
const ATTITUDE_EASE_S: f32 = 0.25;

/// The heading of a body turned `rotation`, as the orbit's yaw counts it, the
/// rest being its attitude ([`off_level`]): the first of its turns taken
/// heading, pitch and bank in turn, as a flight builds its chassis' rotation
/// (`Flight::rotation`) and sets it down upright at that heading, so the
/// heading runs on unbroken through a landing. It is [`heading`]'s own,
/// with an answer, if not a steady one, for a nose straight up or down.
fn level_yaw(rotation: Quat) -> f32 {
    rotation.to_euler(EulerRot::YXZ).0
}

/// The attitude of a body turned `rotation`, off its level heading
/// ([`level_yaw`]): its nose up or down and its bank, in its own heading's
/// frame.
fn off_level(rotation: Quat) -> Quat {
    Quat::from_rotation_y(-level_yaw(rotation)) * rotation
}

/// A flight's attitude in the eyes (#1880), eased in as the eyes start to
/// ride it and out once the body is on its feet ([`ATTITUDE_EASE_S`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EyeAttitude {
    /// The attitude the eyes ride ([`off_level`]): the chassis' while it
    /// flies, and its last in flight after.
    held: Quat,
    /// How much of it the eyes take, 0 to 1, in time; eased.
    weight: f32,
}

impl EyeAttitude {
    /// This frame's, `dt` seconds on from `was`: toward `flying`'s attitude,
    /// where the eyes ride a flight, and toward none where they do not. None
    /// once none is left.
    fn step(was: Option<Self>, flying: Option<Quat>, dt: f32) -> Option<Self> {
        let step = dt / ATTITUDE_EASE_S;
        match (was, flying) {
            (was, Some(held)) => Some(Self {
                held,
                weight: (was.map_or(0.0, |was| was.weight) + step).min(1.0),
            }),
            (Some(was), None) => (was.weight > step).then_some(Self {
                weight: was.weight - step,
                ..was
            }),
            (None, None) => None,
        }
    }

    /// The frame the eyes ride on a chassis turned `rotation`: its level
    /// heading, and the share of the attitude they take.
    fn frame(self, rotation: Quat) -> Quat {
        let eased = self.weight * self.weight * (3.0 - 2.0 * self.weight);
        Quat::from_rotation_y(level_yaw(rotation)) * Quat::IDENTITY.slerp(self.held, eased)
    }
}

impl EyeMount {
    /// The eyes of a body moving by `locomotion`: a vehicle's at its nose,
    /// where its box ends straight ahead (#1751), [`cfg::EYE_HEIGHT_FRACTION`]
    /// of the way up (the agent's eye view, #1420); a person's at `rig_eye`,
    /// their rig's eye line in the
    /// chassis' frame (#1749), when they have one, and otherwise on the axis
    /// at that fraction of the collider's height; a body lying along its
    /// capsule - a beast's, a bat's or a glider's - at `rig_eye` too, and
    /// otherwise at the capsule's nose (#1804).
    pub fn of(locomotion: &LocomotionConfig, vehicle: bool, rig_eye: Option<Vec3>) -> Self {
        let height = locomotion_total_height(locomotion);
        let fraction_above_centre = (cfg::EYE_HEIGHT_FRACTION - 0.5) * height;
        if vehicle {
            return Self::Vehicle {
                at: Vec3::new(
                    0.0,
                    fraction_above_centre,
                    -locomotion_reach(locomotion, Vec2::Y),
                ),
            };
        }
        Self::OnFoot {
            eye: rig_eye.unwrap_or_else(|| match locomotion {
                // A body lying along its capsule (#1804) - a beast, or a
                // winged body a bat or a glider leads (#1875), by the shape
                // its fit gave it - which is drawn so until its rig lands: at
                // the capsule's nose, and that fraction of how tall it stands
                // rather than of the capsule, only its trunk's depth. A bird
                // stands up in a capsule as tall as it is, as a person does.
                LocomotionConfig::Humanoid(p) if p.is_lying() => Vec3::new(
                    0.0,
                    cfg::EYE_HEIGHT_FRACTION * p.stand_height() - height / 2.0,
                    -locomotion_reach(locomotion, Vec2::Y),
                ),
                _ => Vec3::Y * fraction_above_centre,
            }),
        }
    }

    /// The eyes of a body in flight (#1880): where they are on foot
    /// ([`Self::of`]), ridden as a vehicle's nose is - turning, pitching and
    /// banking with the chassis the flight turns.
    pub(crate) fn in_flight(locomotion: &LocomotionConfig, rig_eye: Option<Vec3>) -> Self {
        match Self::of(locomotion, false, rig_eye) {
            Self::OnFoot { eye } => Self::Vehicle { at: eye },
            mount => mount,
        }
    }

    /// How far over the chassis' origin these eyes stand, for the agent's eye
    /// view, which is native only.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn over_centre(self) -> f32 {
        match self {
            Self::OnFoot { eye } => eye.y,
            Self::Vehicle { at } => at.y,
        }
    }

    /// The eyes' pose on `chassis`, the head turned `yaw` and pitched `pitch`
    /// by the orbit's own convention (`pitch` down, as the orbit's camera
    /// looks down at its focus): on foot `yaw` is a heading, in a vehicle the
    /// turn from straight ahead.
    pub fn pose(self, chassis: &Transform, yaw: f32, pitch: f32) -> Transform {
        let head = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
        match self {
            Self::OnFoot { eye } => Transform {
                translation: chassis.translation + chassis.rotation * eye,
                rotation: head,
                ..default()
            },
            Self::Vehicle { at } => Transform {
                translation: chassis.translation + chassis.rotation * at,
                rotation: chassis.rotation * head,
                ..default()
            },
        }
    }
}

/// A rig's eye line, read once a body (#1749): the head joint the engine puts
/// [`Landmark::EyeLine`] on, the line's offset from it, and where it stands
/// at rest - all in body space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct EyeLine {
    /// The rigged root it was read from.
    root: Entity,
    /// The head joint that carries it.
    head: usize,
    /// The eye line off that joint, at rest.
    offset: Vec3,
    /// The eye line at rest.
    rest: Vec3,
}

impl EyeLine {
    /// Read off a built body (#1804): a person's [`Landmark::EyeLine`]
    /// ([`Self::of`]), and the seated eyes of every other body - a four-legged
    /// beast's, a winged body's (#1880) - the midpoint of its two globes'
    /// pivots, carried by the joint the pair hangs from. Told by the body's
    /// kind as its rig draws it ([`RiggedKind::of_rig`]), not by its head's:
    /// a winged body's head is a beast's kind too, and so is its trunk.
    ///
    /// **Not the landmark on a beast.** The engine places the eye line by the
    /// person rule, a quarter of the head joint's radius along the head's own
    /// bone from the joint (symbios-avatar `rig/landmark.rs`). A beast's head
    /// joint is its occiput and that bone runs back from it, so the landmark
    /// falls at the back of the skull: 8, 11 and 23 cm behind the eyes of the
    /// default cat, dog and horse, and behind an owl's, a bat's and a
    /// glider's too. The eyes are where the engine draws them, so they are
    /// where such a body looks from. One built without eyes keeps the
    /// landmark. The eyes cross the web's worker as everything drawn does.
    fn of_body(root: Entity, avatar: &symbios_avatar::Avatar) -> Option<Self> {
        let rig = &avatar.rig;
        match &avatar.parts.eyes {
            Some(eyes)
                if RiggedKind::of_rig(rig) != RiggedKind::Person
                    && eyes.head < rig.joints.len() =>
            {
                let offset = (eyes.left.pivot + eyes.right.pivot) / 2.0;
                Some(Self {
                    root,
                    head: eyes.head,
                    offset,
                    rest: rig.joints[eyes.head].position + offset,
                })
            }
            _ => Self::of(root, rig),
        }
    }

    /// Read off `rig`, as the engine places the landmark: on the first head
    /// joint. None for a body with no head.
    fn of(root: Entity, rig: &symbios_avatar::Rig) -> Option<Self> {
        let rest = rig.landmarks().get(Landmark::EyeLine)?.position;
        let head = *rig.in_zone(symbios_avatar::Zone::Head).first()?;
        Some(Self {
            root,
            head,
            offset: rest - rig.joints[head].position,
            rest,
        })
    }

    /// Where `pose` carries the eye line, in body space.
    fn posed(&self, rig: &symbios_avatar::Rig, pose: &symbios_avatar::Pose) -> Vec3 {
        let posed = pose.forward(rig);
        match (
            posed.positions.get(self.head),
            posed.rotations.get(self.head),
        ) {
            (Some(&at), Some(&turned)) => at + turned * self.offset,
            _ => self.rest,
        }
    }
}

/// Where a built body's eyes stand at rest, in body space (#1804): a
/// person's eye line, a four-legged beast's or a winged body's seated eyes
/// (`EyeLine::of_body`). What the orbit lifts the focus of a body framed by
/// its size to, and what the render tool's `--first-person` looks out of.
/// None for a body with no head.
pub fn rest_eye_line(avatar: &symbios_avatar::Avatar) -> Option<Vec3> {
    EyeLine::of_body(Entity::PLACEHOLDER, avatar).map(|line| line.rest)
}

/// Whether mouse look holds the pointer this frame (#1754), pure: taken the
/// frame it is `wanted` - in the eyes with the setting on - and again on a
/// click on the world while wanted and free; let go when no longer wanted, or
/// when the pointer was `lost` - the window's focus gone, a dialog wanting an
/// answer, or the browser's lock let go.
fn hold_pointer(
    wanted: bool,
    was_wanted: bool,
    held: bool,
    clicked_world: bool,
    lost: bool,
) -> bool {
    if !wanted || lost {
        return false;
    }
    held || !was_wanted || clicked_world
}

/// The head's turn for a mouse move under mouse look (#1754), as yaw and pitch
/// in the orbit's terms: the orbit crate's own scale for a drag - a window's
/// width a whole turn, its height half a turn - times its sensitivity, so a
/// look feels the same with the button held or not. Right lowers the yaw, as
/// a drag to the right does, and down raises the pitch, which looks down.
fn look_turn(moved: Vec2, window: Vec2, sensitivity: f32) -> (f32, f32) {
    let window = window.max(Vec2::ONE);
    (
        moved.x / window.x * std::f32::consts::TAU * sensitivity,
        moved.y / window.y * std::f32::consts::PI * sensitivity,
    )
}

/// Whether the browser still holds the pointer for the page (#1754): Esc lets
/// it go, and the page does not always see the key that did.
#[cfg(target_arch = "wasm32")]
fn pointer_locked() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .is_some_and(|document| document.pointer_lock_element().is_some())
}

/// Mouse look in first person (#1754). In the eyes with
/// `LocalSettings::first_person_mouse_look` on, the pointer is held from the
/// moment they are entered, or from a click on the world once it was freed
/// ([`hold_pointer`]), until Esc, the way out, a dialog wanting an answer, the
/// window's focus going, or on the web the browser letting the lock go. While
/// it is held the mouse turns the head ([`look_turn`]); a held right or middle
/// button still turns it through the crate, and is not counted twice.
/// `gate_camera_on_gui` holds and hides the pointer, turns egui's pointer
/// input off for it and hands egui's pointer over. Runs after the view is
/// decided and before the crate.
#[allow(clippy::too_many_arguments)]
pub(super) fn follow_mouse_look(
    time: Res<Time>,
    settings: Res<LocalSettings>,
    mouse: Res<ButtonInput<MouseButton>>,
    attention: Option<Res<crate::player::AttentionHeld>>,
    mut motion: MessageReader<MouseMotion>,
    mut contexts: Query<&mut bevy_egui::EguiContext>,
    mut first_person: ResMut<FirstPerson>,
    mut cameras: Query<&mut PanOrbitCamera, IsWorldCamera>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut was_wanted: Local<bool>,
) {
    let moved: Vec2 = motion.read().map(|event| event.delta).sum();
    let now = time.elapsed_secs_f64();
    let window = windows.single().ok();
    let fp = first_person.bypass_change_detection();
    let wanted = settings.first_person_mouse_look && fp.view == CameraView::Eyes;
    fp.look_wanted = wanted;
    let clicked_world = mouse.just_pressed(MouseButton::Left)
        && !contexts
            .iter_mut()
            .any(|mut context| context.get_mut().is_pointer_over_egui());
    #[cfg(target_arch = "wasm32")]
    let lock_lost =
        fp.captured && now - fp.captured_at > cfg::MOUSE_LOOK_LOCK_GRACE_S && !pointer_locked();
    #[cfg(not(target_arch = "wasm32"))]
    let lock_lost = false;
    // A dialog that wants an answer wants the pointer to give it with: a
    // gift's Accept, the unsaved-edits Save - and Esc, under a dialog, is the
    // dialog's own Cancel.
    let lost = lock_lost
        || window.is_some_and(|window| !window.focused)
        || attention.is_some_and(|attention| attention.0);
    let held = hold_pointer(wanted, *was_wanted, fp.captured, clicked_world, lost);
    *was_wanted = wanted;
    if held != fp.captured {
        fp.captured = held;
        if held {
            fp.captured_at = now;
        }
        first_person.set_changed();
    }
    if !held || moved == Vec2::ZERO || mouse.any_pressed([MouseButton::Right, MouseButton::Middle])
    {
        return;
    }
    let (Ok(mut orbit), Some(window)) = (cameras.single_mut(), window) else {
        return;
    };
    let (yaw, pitch) = look_turn(
        moved,
        Vec2::new(window.width(), window.height()),
        orbit.orbit_sensitivity,
    );
    orbit.target_yaw -= yaw;
    let lowest = orbit.pitch_lower_limit.unwrap_or(f32::NEG_INFINITY);
    let highest = orbit.pitch_upper_limit.unwrap_or(f32::INFINITY);
    orbit.target_pitch = (orbit.target_pitch + pitch).clamp(lowest, highest);
}

/// One frame of the eyes' lag behind the head (#1749): `eased`, last frame's
/// departure of the eye line from its rest, moved toward `drift`, this
/// frame's, over `dt` seconds by [`cfg::FIRST_PERSON_EYE_RESPONSE_S`]. The
/// first frame takes `drift` whole, so the eyes do not slide in from the rest
/// line on the way in.
fn ease_drift(eased: Option<Vec3>, drift: Vec3, dt: f32) -> Vec3 {
    match eased {
        Some(eased) => {
            let follow = 1.0 - (-dt / cfg::FIRST_PERSON_EYE_RESPONSE_S).exp();
            eased + (drift - eased) * follow
        }
        None => drift,
    }
}

/// The orbit camera's own pose at `yaw`, `pitch` and `radius` round `focus`:
/// `bevy_panorbit_camera`'s `update_orbit_transform`, perspective.
pub(super) fn orbit_pose(yaw: f32, pitch: f32, radius: f32, focus: Vec3) -> Transform {
    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
    Transform {
        translation: focus + rotation * Vec3::new(0.0, 0.0, radius),
        rotation,
        ..default()
    }
}

/// A vehicle's heading as the orbit's yaw counts it - the yaw at which the
/// orbit looks along it - or none near the vertical, where it has none
/// (`follow_local_player` freezes there too, #853).
pub(super) fn heading(chassis: &Transform) -> Option<f32> {
    let forward = chassis.rotation * Vec3::NEG_Z;
    (forward.y.abs() <= cfg::YAW_FREEZE_FORWARD_Y).then(|| (-forward.x).atan2(-forward.z))
}

/// `angle` moved by whole turns to within half a turn of `near`: the orbit's
/// yaw is unbounded, and a target a turn away from it spins the camera round.
pub(super) fn near_turn(angle: f32, near: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    near + (angle - near + PI).rem_euclid(TAU) - PI
}

/// This frame's zoom from the wheel, the trackpad and two fingers, in the
/// orbit crate's units - positive in - as its default trackpad behaviour
/// reads them: a wheel line is 1, a pixel 0.005, a pinch ten times its
/// scale (only when `pinch_counts`: the crate drops it under its orbit or
/// pan modifier), a change in two fingers' spread 0.015 a pixel.
///
/// The spread is measured against `last_spread`, last frame's, as the
/// crate's own touch tracker keeps it: a touch's `previous_position` moves
/// only on a frame that brings touch input, so on a quiet one - two fingers
/// held still - it still holds the last change, which would count again.
fn zoom_this_frame(
    wheel: &mut MessageReader<MouseWheel>,
    pinch: &mut MessageReader<PinchGesture>,
    touches: Option<&Touches>,
    pinch_counts: bool,
    last_spread: &mut Option<f32>,
) -> f32 {
    let scroll: f32 = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y * 0.005,
        })
        .sum();
    let pinched: f32 = pinch.read().map(|event| event.0 * 10.0).sum();
    let spread_now = touches.and_then(|touches| {
        let mut fingers = touches.iter();
        match (fingers.next(), fingers.next(), fingers.next()) {
            (Some(a), Some(b), None) => Some(a.position().distance(b.position())),
            _ => None,
        }
    });
    let spread = match (spread_now, std::mem::replace(last_spread, spread_now)) {
        (Some(now), Some(before)) => (now - before) * 0.015,
        _ => 0.0,
    };
    scroll + if pinch_counts { pinched } else { 0.0 } + spread
}

/// Decide the view (#1745): the zoom past the floor and back, V, and what
/// sends the camera back to the orbit - no body, or the Avatar editor open.
/// Runs before the orbit crate, after `gate_camera_on_gui`, so the wheel
/// over a window (which egui scrolls) counts for neither.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn switch_view(
    time: Res<Time>,
    settings: Res<LocalSettings>,
    hold: Res<OrbitHold>,
    keyboard: Res<ButtonInput<KeyCode>>,
    touches: Option<Res<Touches>>,
    mut wheel: MessageReader<MouseWheel>,
    mut pinch: MessageReader<PinchGesture>,
    mut first_person: ResMut<FirstPerson>,
    players: Query<
        (&Transform, Has<VehicleChassis>, Option<&Flight>),
        (With<LocalPlayer>, Without<WorldCamera>),
    >,
    mut cameras: Query<&mut PanOrbitCamera, IsWorldCamera>,
    mut facings: MessageReader<crate::player::FacingSet>,
    mut last_spread: Local<Option<f32>>,
) {
    let orbit = cameras.single_mut().ok();
    // The crate's own modifiers this frame (the pan's is Alt while no button
    // is held, `gate_camera_on_gui`): under either it takes no pinch.
    let pinch_counts = orbit.as_deref().is_some_and(|orbit| {
        [orbit.modifier_orbit, orbit.modifier_pan]
            .into_iter()
            .flatten()
            .all(|key| !keyboard.pressed(key))
    });
    // Read whether or not there is a camera, so no input waits a frame.
    let zoom = zoom_this_frame(
        &mut wheel,
        &mut pinch,
        touches.as_deref(),
        pinch_counts,
        &mut last_spread,
    );
    let Some(mut orbit) = orbit else {
        return;
    };
    // The push gathers every frame the wheel turns; the resource is stamped
    // changed only when the view does.
    let fp = first_person.bypass_change_detection();
    let before = fp.view;
    // A body in flight is ridden as a vehicle is, once it has been off its
    // feet long enough (#1880): `riding` below means either.
    let player = players.single().ok();
    let airborne = player
        .and_then(|(_, _, flight)| flight)
        .is_some_and(|flight| flight.mode().airborne());
    fp.airborne_s = if airborne {
        fp.airborne_s + time.delta_secs()
    } else {
        0.0
    };
    let player =
        player.map(|(chassis, vehicle, _)| (chassis, vehicle, rides(vehicle, fp.airborne_s)));
    let held_off = player.is_none() || hold.0;

    let mut want = fp.view;
    if std::mem::take(&mut fp.toggle) {
        want = match fp.view {
            CameraView::Orbit => CameraView::Eyes,
            CameraView::Eyes => CameraView::Orbit,
        };
    }
    // The wheel over a window is egui's, and the gate says so.
    let zoom = if orbit.enabled { zoom } else { 0.0 };
    let at_floor = orbit.target_radius <= cfg::ZOOM_LOWER_LIMIT + 1e-3
        && orbit
            .radius
            .is_some_and(|radius| radius <= cfg::ZOOM_LOWER_LIMIT + 0.05);
    if fp.view == CameraView::Orbit && !settings.zoom_into_first_person {
        fp.push = ZoomPush::default();
    } else if let Some(view) = fp
        .push
        .feed(time.elapsed_secs_f64(), fp.view, at_floor, zoom)
    {
        want = view;
    }
    if held_off {
        want = CameraView::Orbit;
    }

    match (fp.view, want, player) {
        (CameraView::Orbit, CameraView::Eyes, Some((chassis, _, riding))) => {
            enter_eyes(fp, &mut orbit, chassis, riding);
        }
        (CameraView::Eyes, CameraView::Orbit, player) => leave_eyes(
            fp,
            &mut orbit,
            player.map(|(chassis, _, riding)| (chassis, riding)),
        ),
        // A body that changes kind while the eyes look - a vehicle worn in
        // place of feet, or the other way about, or a take-off and a landing
        // (#1880) - takes the eyes with it: on board they look along its
        // nose; aloft the head keeps its turn and its pitch on the body; and
        // off it, or down, they go on looking the way they looked.
        (CameraView::Eyes, CameraView::Eyes, Some((chassis, vehicle, riding)))
            if riding != fp.rides_vehicle() =>
        {
            if vehicle {
                fp.ahead_yaw = Some(look_ahead(&mut orbit, chassis));
            } else if riding {
                fp.ahead_yaw = Some(take_off(&orbit, chassis));
            } else {
                ride_off(fp, &mut orbit, Some(chassis));
            }
        }
        _ => {}
    }
    // A gateway's landing or a return to the spawn set the body down facing a
    // new way (#1750). Looking out of a body on foot, the eyes turn with it,
    // at once - an arrival is a cut - since the walk turns the body to the
    // eyes; a vehicle's eyes ride its nose, which turned with it already.
    for set in facings.read() {
        if fp.looks_out_on_foot()
            && let Some(yaw) = heading(&Transform::from_rotation(set.0))
        {
            let yaw = near_turn(yaw, orbit.target_yaw);
            orbit.target_yaw = yaw;
            orbit.yaw = Some(yaw);
            orbit.force_update = true;
        }
    }
    if fp.view != before {
        first_person.set_changed();
    }
}

/// Point the orbit straight ahead along a vehicle, and say which of its yaws
/// that is - the one nearest where it was.
fn look_ahead(orbit: &mut PanOrbitCamera, chassis: &Transform) -> f32 {
    let ahead = heading(chassis).map_or(orbit.target_yaw, |yaw| near_turn(yaw, orbit.target_yaw));
    orbit.target_yaw = ahead;
    orbit.target_pitch = 0.0;
    orbit.force_update = true;
    ahead
}

/// Onto a flight's frame (#1880), and which of the body's yaws is straight
/// ahead on it: its level heading ([`level_yaw`]), the one nearest where the
/// head looks. Nothing of the orbit moves - a take-off is a hop the player
/// makes over and over, not a boarding - so the head keeps its turn on the
/// body, which the walk had turned to face it, and its pitch.
fn take_off(orbit: &PanOrbitCamera, chassis: &Transform) -> f32 {
    near_turn(
        level_yaw(chassis.rotation),
        orbit.yaw.unwrap_or(orbit.target_yaw),
    )
}

/// Into the eyes: hold the orbit's zoom at its floor, keep its pitch to give
/// back, and look level - along a vehicle's nose, or the way the orbit
/// looked.
fn enter_eyes(
    fp: &mut FirstPerson,
    orbit: &mut PanOrbitCamera,
    chassis: &Transform,
    vehicle: bool,
) {
    fp.view = CameraView::Eyes;
    fp.push = ZoomPush::default();
    fp.leaving_turn = None;
    fp.zoom_sensitivity = Some(orbit.zoom_sensitivity);
    orbit.zoom_sensitivity = 0.0;
    fp.orbit_pitch = Some(orbit.target_pitch);
    fp.ahead_yaw = vehicle.then(|| look_ahead(orbit, chassis));
    orbit.target_pitch = 0.0;
    orbit.force_update = true;
}

/// Out to the orbit: its zoom back, its old pitch, and behind the body the
/// way the eyes were turned - for a vehicle, its heading now and the head's
/// turn on it.
fn leave_eyes(
    fp: &mut FirstPerson,
    orbit: &mut PanOrbitCamera,
    player: Option<(&Transform, bool)>,
) {
    fp.view = CameraView::Orbit;
    fp.push = ZoomPush::default();
    if let Some(sensitivity) = fp.zoom_sensitivity.take() {
        orbit.zoom_sensitivity = sensitivity;
    }
    fp.leaving_turn = ride_off(fp, orbit, player.map(|(chassis, _)| chassis));
    if let Some(pitch) = fp.orbit_pitch.take() {
        orbit.target_pitch = pitch;
    }
    orbit.force_update = true;
}

/// Off a vehicle's frame (#1745). While the eyes rode it, the orbit's yaw
/// counted the head's turn from the heading they boarded at; from here it
/// counts from the world again - the vehicle's heading now, taken the near
/// way round from that one, plus the head's turn on it - the current yaw
/// and the target alike, so the orbit does not swing round to it. The
/// head's turn, if the eyes rode a vehicle.
fn ride_off(
    fp: &mut FirstPerson,
    orbit: &mut PanOrbitCamera,
    chassis: Option<&Transform>,
) -> Option<f32> {
    let ahead = fp.ahead_yaw.take()?;
    let turn = orbit.yaw.unwrap_or(orbit.target_yaw) - ahead;
    if let Some(now) = chassis.and_then(heading) {
        let shift = near_turn(now, ahead) - ahead;
        orbit.target_yaw += shift;
        if let Some(yaw) = orbit.yaw.as_mut() {
            *yaw += shift;
        }
    }
    orbit.force_update = true;
    Some(turn)
}

/// Put the world camera where the view says (#1745): at the eyes, at the
/// orbit, or between them while it moves; and keep the body out of its own
/// view past [`cfg::FIRST_PERSON_HIDE_AT`] of the way in. Runs after the
/// orbit crate and the orbit's own corrections (the terrain clamp, the
/// orthographic stand-off), whose pose it replaces while it is engaged, and
/// before transforms propagate. Writes nothing while the orbit is whole.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn place_first_person_camera(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<LocalSettings>,
    heightmap: Option<Res<FinishedHeightMap>>,
    record: Option<Res<LiveAvatarRecord>>,
    beast: Option<Res<BeastFraming>>,
    roof: Option<Res<UnderARoof>>,
    mut first_person: ResMut<FirstPerson>,
    players: Query<
        (Entity, &Transform, Has<VehicleChassis>),
        (With<LocalPlayer>, Without<WorldCamera>),
    >,
    rigs: Query<
        (
            Entity,
            &ChildOf,
            &Transform,
            Ref<AvatarBody>,
            Option<&AvatarPose>,
        ),
        (With<RiggedRoot>, Without<WorldCamera>),
    >,
    mut cameras: Query<(&mut PanOrbitCamera, &mut Transform), IsWorldCamera>,
    mut eye_line: Local<Option<EyeLine>>,
    mut eye_drift: Local<Option<Vec3>>,
    mut attitude: Local<Option<EyeAttitude>>,
) {
    let was = first_person.blend;
    let target = match first_person.view {
        CameraView::Orbit => 0.0,
        CameraView::Eyes => 1.0,
    };
    let step = time.delta_secs() / cfg::FIRST_PERSON_BLEND_S;
    let blend = if target > first_person.blend {
        (first_person.blend + step).min(target)
    } else {
        (first_person.blend - step).max(target)
    };
    if blend != first_person.blend {
        first_person.blend = blend;
    }
    let player = players.single().ok();
    let eased = blend * blend * (3.0 - 2.0 * blend);
    let hide_on = player
        .filter(|_| {
            // Or a room so narrow that the orbit's camera is in the head
            // (#2109).
            eased >= cfg::FIRST_PERSON_HIDE_AT
                || roof.as_deref().is_some_and(UnderARoof::hides_body)
        })
        .map(|(chassis, ..)| chassis);
    if first_person.hidden != hide_on {
        if let Some(shown) = first_person.hidden {
            commands
                .entity(shown)
                .try_remove::<Propagate<RenderLayers>>();
        }
        if let Some(hidden) = hide_on {
            commands
                .entity(hidden)
                .try_insert(Propagate(RenderLayers::layer(cfg::FIRST_PERSON_BODY_LAYER)));
        }
        first_person.hidden = hide_on;
    }
    // Nothing to place while the orbit is whole. On the frame it becomes
    // whole its own pose is written: the crate may write nothing that frame,
    // which would leave the last step of the way out standing.
    if blend <= 0.0 && was <= 0.0 {
        *eye_drift = None;
        *attitude = None;
        return;
    }
    if blend <= 0.0 && first_person.leaving_turn.is_some() {
        first_person.leaving_turn = None;
    }
    let (Some((chassis_entity, chassis, vehicle)), Some(record)) = (player, record) else {
        return;
    };
    // A body in flight rides its own attitude as a vehicle's eyes ride its
    // nose (#1880), eased in, and out again once it is down.
    let flying = !vehicle && first_person.aloft();
    *attitude = EyeAttitude::step(
        *attitude,
        flying.then(|| off_level(chassis.rotation)),
        time.delta_secs(),
    )
    .filter(|_| !vehicle);
    let Ok((mut orbit, mut transform)) = cameras.single_mut() else {
        return;
    };
    // The crate turns a drag's yaw the other way when the camera is upside
    // down as the drag starts. In the eyes the camera is the vehicle's, on
    // its back with it, and a drag turns the head about the vehicle's own
    // up: a look to the right is to the right whichever way up it is.
    if orbit.is_upside_down {
        orbit.is_upside_down = false;
    }
    let (Some(yaw), Some(pitch), Some(radius)) = (orbit.yaw, orbit.pitch, orbit.radius) else {
        return;
    };

    // The rig's eye line where its pose carries it (#1749), into the
    // chassis' frame through the root - its half turn and its swim lift with
    // it: a slow change of posture, a swim's crawl or a sit, followed whole,
    // and the walk's bob eased to a share of itself ([`ease_drift`]).
    let rig = rigs
        .iter()
        .find(|(_, parent, ..)| parent.parent() == chassis_entity);
    let rig_eye = rig.and_then(|(root, _, root_tf, body, pose)| {
        let line = match *eye_line {
            Some(line) if line.root == root && !body.is_changed() => line,
            _ => {
                let line = EyeLine::of_body(root, &body.avatar)?;
                *eye_line = Some(line);
                line
            }
        };
        let drift = pose.map_or(Vec3::ZERO, |pose| {
            line.posed(&body.avatar.rig, &pose.0) - line.rest
        });
        let eased = ease_drift(*eye_drift, drift, time.delta_secs());
        *eye_drift = Some(eased);
        Some(root_tf.transform_point(line.rest + eased))
    });
    // A flight's eyes ride the chassis' level heading and as much of its
    // attitude as is eased in: the whole of it, a moment into the flight, and
    // none, a moment after it, when they look out of a body on foot again.
    let (mount, frame) = match *attitude {
        Some(eased) => (
            EyeMount::in_flight(&record.0.locomotion, rig_eye),
            Transform {
                rotation: eased.frame(chassis.rotation),
                ..*chassis
            },
        ),
        None => (
            EyeMount::of(&record.0.locomotion, vehicle, rig_eye),
            *chassis,
        ),
    };
    let riding = vehicle || flying;
    let look_yaw = match (first_person.ahead_yaw, first_person.leaving_turn) {
        (Some(ahead), _) if riding => yaw - ahead,
        // On the way out of a vehicle's eyes the orbit counts from the world
        // again; the eyes' half holds the head's turn as they left.
        (None, Some(turn)) if riding => turn,
        // A flight's frame with nothing else to count from - its attitude
        // easing out of the eyes of a body on its feet: the orbit's yaw from
        // the body's level heading.
        _ if attitude.is_some() => yaw - level_yaw(chassis.rotation),
        _ => yaw,
    };
    let eyes = mount.pose(&frame, look_yaw, pitch);
    let pose = if eased >= 1.0 {
        eyes
    } else {
        let mut around = orbit_pose(yaw, pitch, radius, orbit.focus);
        if let Some(hm) = heightmap.as_deref() {
            around.translation = clear_of_terrain(
                orbit.focus,
                around.translation,
                &settings,
                hm,
                BeastFraming::eyes_of(beast.as_deref()),
            );
        }
        if let Some(at) = roof.as_deref().and_then(UnderARoof::stands) {
            around.translation = at;
        }
        if eased <= 0.0 {
            around
        } else {
            Transform {
                translation: around.translation.lerp(eyes.translation, eased),
                rotation: around.rotation.slerp(eyes.rotation, eased),
                ..default()
            }
        }
    };
    if *transform != pose {
        *transform = pose;
    }
}

/// Back to the orbit when the world is left (#1745): the attract scene and
/// the next sign-in start from it, with the body shown and the zoom whole.
pub(super) fn leave_first_person(
    mut commands: Commands,
    mut first_person: ResMut<FirstPerson>,
    mut cameras: Query<&mut PanOrbitCamera, IsWorldCamera>,
) {
    if let Some(hidden) = first_person.hidden.take() {
        commands
            .entity(hidden)
            .try_remove::<Propagate<RenderLayers>>();
    }
    if let Ok(mut orbit) = cameras.single_mut()
        && first_person.view == CameraView::Eyes
    {
        leave_eyes(first_person.as_mut(), &mut orbit, None);
    }
    if first_person.engaged() {
        *first_person = FirstPerson::default();
    }
}

/// `RenderLayers` carried down a hierarchy from a `Propagate` on its root,
/// in `PostUpdate` before visibility is checked, so a layer set this frame -
/// on a body hidden from its own eyes (#1745), on the item preview's stage
/// (#1288) - reaches its descendants, the ones spawned this frame among them,
/// before the world camera decides what it sees. Registered once, by
/// whichever plugin asks first.
pub fn register_render_layer_propagation(app: &mut App) {
    if app.is_plugin_added::<HierarchyPropagatePlugin<RenderLayers>>() {
        return;
    }
    app.add_plugins(HierarchyPropagatePlugin::<RenderLayers>::new(PostUpdate))
        .configure_sets(
            PostUpdate,
            PropagateSet::<RenderLayers>::default().before(VisibilitySystems::CheckVisibility),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::avatar::locomotion::Beast;
    use bevy_panorbit_camera::PanOrbitCameraSystemSet;

    const AT_REST: f64 = cfg::ZOOM_PUSH_SETTLE_S + 0.01;

    /// **A wheel notch at the floor takes the camera in** (#1745), once the
    /// orbit has come to rest there; before it has, nothing does.
    #[test]
    fn a_notch_at_the_floor_takes_the_camera_into_the_eyes() {
        let mut push = ZoomPush::default();
        assert_eq!(push.feed(10.0, CameraView::Orbit, true, 0.0), None);
        assert_eq!(
            push.feed(10.0 + AT_REST, CameraView::Orbit, true, 1.0),
            Some(CameraView::Eyes)
        );
        let mut early = ZoomPush::default();
        assert_eq!(early.feed(10.0, CameraView::Orbit, true, 1.0), None);
        assert_eq!(early.feed(10.05, CameraView::Orbit, true, 1.0), None);
    }

    /// **A trackpad swipe that brings the orbit down to its floor does not
    /// fall through** (#1745): the input it sends as it arrives, and for as
    /// long as its momentum glides on after, counts for nothing; once it has
    /// stopped and the orbit has rested, it takes a notch's worth of pixels,
    /// not a few, to go in.
    #[test]
    fn a_swipe_down_to_the_floor_does_not_fall_through() {
        let mut push = ZoomPush::default();
        let mut t = 0.0;
        // Arriving and gliding on: sixty frames a second of 20-pixel steps
        // (0.1 each) for a whole second, three notches' worth.
        while t < 1.0 {
            assert_eq!(push.feed(t, CameraView::Orbit, true, 0.1), None, "at {t}");
            t += 1.0 / 60.0;
        }
        // Rested, the next few steps are a fraction of a notch.
        t += cfg::ZOOM_PUSH_SETTLE_S;
        for _ in 0..5 {
            t += 1.0 / 60.0;
            assert_eq!(push.feed(t, CameraView::Orbit, true, 0.1), None, "at {t}");
        }
        // A whole notch of them goes in.
        let mut went = None;
        for _ in 0..10 {
            t += 1.0 / 60.0;
            went = went.or(push.feed(t, CameraView::Orbit, true, 0.1));
        }
        assert_eq!(went, Some(CameraView::Eyes));
    }

    /// **Away from the floor, a zoom-in is only a zoom** (#1745); and a
    /// half-push left for a while starts again.
    #[test]
    fn only_a_zoom_at_the_floor_counts_and_a_stale_one_lapses() {
        let mut push = ZoomPush::default();
        assert_eq!(push.feed(0.0, CameraView::Orbit, false, 5.0), None);
        let mut push = ZoomPush::default();
        push.feed(0.0, CameraView::Orbit, true, 0.0);
        assert_eq!(push.feed(AT_REST, CameraView::Orbit, true, 0.6), None);
        let later = AT_REST + cfg::ZOOM_PUSH_IDLE_S + 0.1;
        assert_eq!(push.feed(later, CameraView::Orbit, true, 0.6), None);
    }

    /// **From the eyes, a zoom-out brings the camera back and a zoom-in is
    /// nothing** (#1745).
    #[test]
    fn a_zoom_out_from_the_eyes_comes_back_and_a_zoom_in_stays() {
        let mut push = ZoomPush::default();
        assert_eq!(push.feed(0.0, CameraView::Eyes, true, 3.0), None);
        assert_eq!(
            push.feed(0.1, CameraView::Eyes, true, -1.0),
            Some(CameraView::Orbit)
        );
        let mut trackpad = ZoomPush::default();
        assert_eq!(trackpad.feed(0.0, CameraView::Eyes, true, -0.3), None);
        assert_eq!(
            trackpad.feed(0.02, CameraView::Eyes, true, -0.3),
            Some(CameraView::Orbit)
        );
    }

    /// The default person: a capsule 1.8 m tall.
    fn walker() -> LocomotionConfig {
        LocomotionConfig::Humanoid(Box::default())
    }

    /// **A person's eyes are their rig's eye line, turned with their body, and
    /// look the orbit's way level with the world** (#1745, #1749). Without a
    /// rig to read, they are the agent's eye height, on the axis.
    #[test]
    fn a_persons_eyes_are_at_their_eye_line() {
        // A tenth of a metre ahead of the axis, 0.76 over the centre.
        let line = Vec3::new(0.0, 0.76, -0.1);
        let mount = EyeMount::of(&walker(), false, Some(line));
        assert_eq!(mount, EyeMount::OnFoot { eye: line });
        // Facing world -X, a quarter turn left: ahead of the axis is -X.
        let chassis = Transform::from_xyz(3.0, 10.0, -2.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let pose = mount.pose(&chassis, 0.0, 0.0);
        assert!((pose.translation - Vec3::new(2.9, 10.76, -2.0)).length() < 1e-5);
        assert!(
            (pose.forward().as_vec3() - Vec3::NEG_Z).length() < 1e-5,
            "level, the orbit's yaw"
        );
        let pitched = mount.pose(&chassis, 0.0, 0.5);
        assert!(
            pitched.forward().y < -0.4,
            "a pitch looks down, as the orbit's does"
        );
        let expected = (cfg::EYE_HEIGHT_FRACTION - 0.5) * locomotion_total_height(&walker());
        assert_eq!(
            EyeMount::of(&walker(), false, None),
            EyeMount::OnFoot {
                eye: Vec3::Y * expected
            }
        );
    }

    /// **The eyes ride the posed head** (#1749): the eye line read off a
    /// rig's head joint is where the engine's landmark puts it at rest, a pose
    /// that carries the body carries it as far, and a head turned on its joint
    /// turns it with the head.
    #[test]
    fn the_eye_line_rides_the_posed_head() {
        use symbios_avatar::Pose;

        let avatar = symbios_avatar::Avatar::build_with(
            &crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:eyes"),
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("the default body builds");
        let rig = &avatar.rig;
        let line = EyeLine::of(Entity::PLACEHOLDER, rig).expect("a head");
        let landmark = rig
            .landmarks()
            .get(Landmark::EyeLine)
            .expect("an eye line")
            .position;
        assert_eq!(line.rest, landmark);
        assert!(
            (line.posed(rig, &Pose::rest(rig)) - line.rest).length() < 1e-5,
            "at rest, the landmark"
        );
        let mut lowered = Pose::rest(rig);
        lowered.translation = Vec3::new(0.0, -0.4, 0.3);
        assert!(
            (line.posed(rig, &lowered) - (line.rest + lowered.translation)).length() < 1e-5,
            "carried with the body"
        );
        let mut bowed = Pose::rest(rig);
        bowed.rotations[line.head] = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        assert!(
            (line.posed(rig, &bowed) - line.rest).length() > 0.01,
            "turned with the head"
        );
    }

    /// A `beast` rolled from `seed`, every lock lifted, as the editor's kind
    /// switch rolls one; `None` keeps its default.
    fn beast_body(
        beast: impl Into<Beast>,
        seed: Option<i64>,
    ) -> crate::pds::avatar::EngineAvatarRecord {
        let mut body = crate::pds::avatar::locomotion::default_beast(beast);
        if let Some(seed) = seed {
            body.locks = symbios_avatar::LockSet::NONE;
            body.reroll(seed);
        }
        body
    }

    /// `beast`'s default grown or shrunk to the end of every size axis.
    fn extreme_beast(beast: Beast, largest: bool) -> crate::pds::avatar::EngineAvatarRecord {
        let mut body = beast_body(beast, None);
        let params = match &mut body.archetype {
            symbios_avatar::Archetype::Quadruped(params) => params,
            symbios_avatar::Archetype::Animal(params) => {
                let way = if largest { 1.0 } else { -1.0 };
                params.traits.size = way;
                params.traits.long = way;
                params.traits.legs = -way;
                params.traits.heft = way;
                body.sanitize();
                return body;
            }
            _ => unreachable!("a beast"),
        };
        // A cat with the deepest chest on the shortest legs does not build
        // (the engine's build answers None), so its largest stops short of
        // both ends.
        let axis = if largest && beast == Beast::Cat {
            2.0
        } else {
            3.0
        };
        let way = if largest { axis } else { -axis };
        params.height = if largest { 4.24 } else { 0.05 };
        params.body_length = way;
        params.leg_length = -way;
        params.chest_depth = way;
        body.sanitize();
        body
    }

    fn built(body: &crate::pds::avatar::EngineAvatarRecord) -> symbios_avatar::Avatar {
        symbios_avatar::Avatar::build_with(
            body,
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("the body builds")
    }

    /// **A beast looks out of its seated eyes** (#1804, owner decision D5),
    /// which the engine's landmark is not: on the default dog, cat and horse,
    /// the largest and smallest of each and a few rolls, the eye line stands
    /// on the body's midline, ahead of the occiput it hangs from and of the
    /// landmark, inside the box of the head's own skin - the midpoint of the
    /// two globes, carried by their joint as the pose turns the head.
    #[test]
    fn a_beasts_eye_line_is_its_seated_eyes() {
        use symbios_avatar::{Family, Pose, Zone};

        let mut bodies = Vec::new();
        for family in Beast::ALL {
            bodies.push((format!("{family:?}"), beast_body(family, None)));
            bodies.push((format!("big {family:?}"), extreme_beast(family, true)));
            bodies.push((format!("small {family:?}"), extreme_beast(family, false)));
        }
        for seed in [3, 41, 977] {
            bodies.push((format!("roll {seed}"), beast_body(Family::Dog, Some(seed))));
        }
        for (name, body) in &bodies {
            let avatar = built(body);
            let rig = &avatar.rig;
            assert_eq!(
                rig.anatomy.head,
                symbios_avatar::HeadKind::Beast,
                "{name}: a beast"
            );
            let eyes = avatar.parts.eyes.as_ref().expect("a beast has eyes");
            let line = EyeLine::of_body(Entity::PLACEHOLDER, &avatar).expect("a head");
            let occiput = rig.joints[eyes.head].position;
            let middle = (eyes.left.pivot + eyes.right.pivot) / 2.0;
            assert_eq!(line.head, eyes.head, "{name}");
            assert_eq!(line.rest, occiput + middle, "{name}");
            assert_eq!(rest_eye_line(&avatar), Some(line.rest), "{name}");
            assert!(line.rest.x.abs() < 1e-3, "{name}: {}", line.rest);

            let landmark = rig
                .landmarks()
                .get(Landmark::EyeLine)
                .expect("an eye line")
                .position;
            assert!(
                line.rest.z > occiput.z && line.rest.z > landmark.z,
                "{name}: {} is not ahead of the occiput {occiput} and the landmark {landmark}",
                line.rest
            );

            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for (i, position) in avatar.parts.body.positions.iter().enumerate() {
                if avatar.parts.zones[i] == Zone::Head {
                    low = low.min(*position);
                    high = high.max(*position);
                }
            }
            assert!(
                line.rest.cmpge(low).all() && line.rest.cmple(high).all(),
                "{name}: {} is outside the head {low}..{high}",
                line.rest
            );

            assert!(
                (line.posed(rig, &Pose::rest(rig)) - line.rest).length() < 1e-5,
                "{name}: at rest, the eyes"
            );
            let mut lowered = Pose::rest(rig);
            lowered.translation = Vec3::new(0.0, -0.2, 0.1);
            assert!(
                (line.posed(rig, &lowered) - (line.rest + lowered.translation)).length() < 1e-5,
                "{name}: carried with the body"
            );
            let mut bowed = Pose::rest(rig);
            bowed.rotations[line.head] = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            assert!(
                (line.posed(rig, &bowed) - line.rest).length() > line.offset.length() / 2.0,
                "{name}: turned with the head"
            );
        }
    }

    /// **A person keeps the landmark, to the bit** (#1804): the body-aware
    /// reading of their rig is the rig's own, for the default person and a
    /// seeded one.
    #[test]
    fn a_persons_eye_line_is_the_landmark_through_the_body() {
        for body in [
            crate::pds::avatar::wardrobe::engine_default_for_did("did:plc:eyes"),
            crate::pds::avatar::wardrobe::engine_default_for_seed(42),
        ] {
            let avatar = built(&body);
            let root = Entity::PLACEHOLDER;
            let line = EyeLine::of_body(root, &avatar).expect("a head");
            assert_eq!(Some(line), EyeLine::of(root, &avatar.rig));
            let landmark = avatar
                .rig
                .landmarks()
                .get(Landmark::EyeLine)
                .expect("an eye line")
                .position;
            assert_eq!(
                line.rest.to_array().map(f32::to_bits),
                landmark.to_array().map(f32::to_bits)
            );
            assert_eq!(rest_eye_line(&avatar), Some(landmark));
        }
    }

    /// **The system looks from a beast's eyes** (#1804): in the eyes, with a
    /// horse's rig hung under its chassis as the game hangs one, the camera
    /// stands at the seated eyes through the root and the chassis, not at the
    /// landmark - well ahead of the axis, since the chassis turned a quarter
    /// carries them round with it.
    #[test]
    fn a_beast_in_its_eyes_sees_from_them() {
        let record = crate::vehicles::beast_record(symbios_avatar::Family::Horse);
        let (mut app, camera, chassis, _) = eyes_app(false);
        app.insert_resource(FirstPerson::looking());
        app.insert_resource(LiveAvatarRecord(record.clone()));
        let turned = Transform::from_xyz(3.0, 10.0, -2.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        app.world_mut().entity_mut(chassis).insert(turned);
        let avatar = built(&beast_body(symbios_avatar::Family::Horse, None));
        let rest = rest_eye_line(&avatar).expect("a head");
        let landmark = avatar
            .rig
            .landmarks()
            .get(Landmark::EyeLine)
            .expect("an eye line")
            .position;
        let root = crate::player::visuals::rigged_root_transform(
            crate::player::visuals::rigged_root_offset(&record),
        );
        app.world_mut().spawn((
            root,
            RiggedRoot,
            bevy_symbios_avatar::AvatarBody { avatar },
            ChildOf(chassis),
        ));
        frames(&mut app, 3);
        let at = app.world().get::<Transform>(camera).unwrap().translation;
        let expected = turned.translation + turned.rotation * root.transform_point(rest);
        assert!((at - expected).length() < 1e-4, "{at} against {expected}");
        let behind = turned.translation + turned.rotation * root.transform_point(landmark);
        assert!(
            (at - behind).length() > 0.1,
            "the landmark stands apart from the eyes: {at} {behind}"
        );
        // Ahead: the quarter turn takes the chassis' -Z to world -X.
        assert!(at.x < turned.translation.x - 0.5, "{at}");
    }

    /// **The move out of the eyes starts from where the orbit's clamp stands a
    /// beast's camera** (#1804): halfway out, over flat ground at a low pitch,
    /// a low cat's orbit half is at its rest, not pulled in to the clamp's
    /// floor as it is with no framing.
    #[test]
    fn the_way_out_of_a_beasts_eyes_reads_its_framing() {
        let place = |framed: bool| {
            let (mut app, camera, _, _) = eyes_app(false);
            app.insert_resource(FirstPerson::leaving());
            app.insert_resource(FinishedHeightMap(
                bevy_symbios_ground::HeightMap::new(128, 128, 1.0),
                None,
            ));
            if framed {
                app.insert_resource(super::super::beast_framing_for_tests(0.6));
            }
            {
                let mut orbit = app.world_mut().get_mut::<PanOrbitCamera>(camera).unwrap();
                orbit.focus = Vec3::new(40.0, 0.6, 40.0);
                orbit.radius = Some(5.0);
                orbit.pitch = Some(0.05);
            }
            app.update();
            app.world().get::<Transform>(camera).unwrap().translation
        };
        let (framed, unframed) = (place(true), place(false));
        assert!(
            framed.distance(unframed) > 0.5,
            "{framed} against {unframed}"
        );
    }

    /// **A lying body with no rig yet looks from its capsule's nose** (#1804):
    /// the outline `locomotion_reach` reads, ahead of its capsule's middle,
    /// nearly as high as it stands rather than up its trunk's depth. A person
    /// has `a_persons_eyes_are_at_their_eye_line`.
    #[test]
    fn a_lying_body_with_no_rig_looks_from_its_nose() {
        use crate::vehicles::beast_record;

        for family in Beast::ALL {
            let locomotion = beast_record(family).locomotion;
            let LocomotionConfig::Humanoid(p) = &locomotion else {
                unreachable!("a beast on foot");
            };
            let EyeMount::OnFoot { eye } = EyeMount::of(&locomotion, false, None) else {
                panic!("a beast's eyes are on foot");
            };
            let feet = -p.total_height() / 2.0;
            assert_eq!(eye.x, 0.0);
            assert!(
                (eye.y - (feet + cfg::EYE_HEIGHT_FRACTION * p.stand_height())).abs() < 1e-5,
                "{family:?}: {eye}"
            );
            // The capsule's end, ahead of the origin: its middle's offset, half
            // its length and its radius.
            let nose = p.capsule_ahead() + p.capsule_length.0 / 2.0 + p.capsule_radius.0;
            assert!((eye.z + nose).abs() < 1e-5, "{family:?}: {eye} {nose}");
            // A rig's own eye still wins.
            let line = Vec3::new(0.0, 0.3, -0.5);
            assert_eq!(
                EyeMount::of(&locomotion, false, Some(line)),
                EyeMount::OnFoot { eye: line }
            );
        }
    }

    /// **The eyes follow a change of posture whole and a walk's bob in part**
    /// (#1749): half a metre down - a swim's crawl, a sit - is followed to
    /// within a twentieth of itself in a second, and a bob of four centimetres
    /// twice a second reaches the eyes at well under half of itself, at sixty
    /// frames a second.
    #[test]
    fn the_eyes_follow_posture_whole_and_the_bob_in_part() {
        let dt = 1.0 / 60.0;
        let mut eased = ease_drift(None, Vec3::ZERO, dt);
        for _ in 0..60 {
            eased = ease_drift(Some(eased), Vec3::Y * -0.5, dt);
        }
        assert!((eased.y + 0.5).abs() < 0.025, "after a second: {eased}");

        let mut eased = Some(Vec3::ZERO);
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for frame in 0..600 {
            let t = frame as f32 * dt;
            let bob = Vec3::Y * 0.04 * (std::f32::consts::TAU * 2.0 * t).sin();
            let now = ease_drift(eased, bob, dt);
            eased = Some(now);
            if frame >= 300 {
                low = low.min(now.y);
                high = high.max(now.y);
            }
        }
        let swing = (high - low) / 2.0;
        assert!(swing < 0.4 * 0.04, "the bob reaches the eyes at {swing}");
        assert!(swing > 0.1 * 0.04, "but some of it does: {swing}");
    }

    /// **A vehicle's eyes ride its nose and turn, pitch and bank with it**
    /// (#1745): straight ahead they look along it, and a nose pitched up 30
    /// degrees carries the eyes and their look up with it.
    #[test]
    fn a_vehicles_eyes_ride_its_nose() {
        let car = LocomotionConfig::Car(Box::default());
        let mount = EyeMount::of(&car, true, None);
        let EyeMount::Vehicle { at } = mount else {
            panic!("a vehicle's eyes are on the vehicle: {mount:?}");
        };
        assert!(at.z < -1.0 && at.y > 0.0, "the nose, near the top: {at:?}");
        let up = Transform::from_xyz(0.0, 5.0, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_6));
        let pose = mount.pose(&up, 0.0, 0.0);
        let forward = pose.forward().as_vec3();
        assert!(
            (forward - up.forward().as_vec3()).length() < 1e-5,
            "along the nose"
        );
        assert!(
            pose.translation.y > 5.0 + at.y,
            "the raised nose lifts the eyes"
        );
        let banked = Transform::from_rotation(Quat::from_rotation_z(0.4));
        let rolled = mount.pose(&banked, 0.0, 0.0);
        assert!(
            (rolled.up().as_vec3() - banked.up().as_vec3()).length() < 1e-5,
            "the bank too"
        );
        let turned = mount.pose(&Transform::IDENTITY, 0.5, 0.0);
        assert!(turned.forward().x < -0.4, "the head's turn is off the nose");
        // A car wider than long has its nose at its half-length (#1751).
        let wide = LocomotionConfig::Car(Box::new(crate::pds::CarParams {
            chassis_half_extents: crate::pds::types::Fp3([2.0, 0.5, 1.0]),
            ..Default::default()
        }));
        let EyeMount::Vehicle { at } = EyeMount::of(&wide, true, None) else {
            panic!("a vehicle's eyes");
        };
        assert!(
            (at.z + 1.0).abs() < 1e-5,
            "at the nose, not out in front: {at}"
        );
    }

    /// **The orbit's pose stands its radius from its focus, looking at it, and
    /// pitch puts it above** (#1745): what the move into the eyes starts from
    /// is where the orbit camera stands.
    #[test]
    fn the_orbit_pose_looks_at_its_focus_from_its_radius() {
        let focus = Vec3::new(1.0, 2.0, 3.0);
        let pose = orbit_pose(0.3, 0.4, 2.0, focus);
        assert!(((pose.translation - focus).length() - 2.0).abs() < 1e-5);
        let to_focus = (focus - pose.translation).normalize();
        assert!((pose.forward().as_vec3() - to_focus).length() < 1e-5);
        assert!(
            pose.translation.y > focus.y,
            "a positive pitch looks down from above"
        );
    }

    /// **A heading a turn away is taken the short way** (#1745): the orbit's
    /// yaw is unbounded, and a target a whole turn off spun the camera round.
    #[test]
    fn a_heading_is_taken_the_short_way_round() {
        use std::f32::consts::TAU;
        assert!((near_turn(0.1, 3.0 * TAU) - (3.0 * TAU + 0.1)).abs() < 1e-4);
        assert!((near_turn(-3.0, 3.0) - (TAU - 3.0)).abs() < 1e-4);
    }

    /// A world camera with its orbit resting at its floor round a person's
    /// chassis, which has one part hung under it; the view systems on a
    /// clock of 50 ms frames, either side of the orbit crate's set as the
    /// game orders them. The camera, the chassis and the part.
    fn eyes_app(orthographic: bool) -> (App, Entity, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(50),
        ));
        register_render_layer_propagation(&mut app);
        app.add_message::<MouseWheel>()
            .add_message::<PinchGesture>()
            .add_message::<MouseMotion>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<crate::player::FacingSet>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<FirstPerson>()
            .init_resource::<OrbitHold>()
            .insert_resource(LocalSettings {
                orthographic_camera: orthographic,
                ..default()
            })
            .insert_resource(LiveAvatarRecord(crate::pds::AvatarRecord {
                lex_type: String::new(),
                body: Default::default(),
                locomotion: walker(),
                gait: None,
                saved: Default::default(),
            }))
            .add_systems(
                PostUpdate,
                (
                    (
                        switch_view,
                        follow_mouse_look,
                        super::super::follow_projection_setting,
                    )
                        .chain()
                        .before(PanOrbitCameraSystemSet),
                    place_first_person_camera.after(PanOrbitCameraSystemSet),
                )
                    .chain(),
            );
        let floor = cfg::ZOOM_LOWER_LIMIT;
        let camera = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                WorldCamera,
                // The game's bindings and envelope (`spawn_orbit_camera`).
                PanOrbitCamera {
                    yaw: Some(0.0),
                    pitch: Some(0.4),
                    radius: Some(floor),
                    target_yaw: 0.0,
                    target_pitch: 0.4,
                    target_radius: floor,
                    focus: Vec3::Y,
                    target_focus: Vec3::Y,
                    button_orbit: MouseButton::Right,
                    button_pan: MouseButton::Middle,
                    zoom_lower_limit: floor,
                    zoom_upper_limit: Some(cfg::ZOOM_UPPER_LIMIT),
                    pitch_lower_limit: Some(crate::basis::view::PITCH_LOWER_LIMIT),
                    pitch_upper_limit: Some(crate::basis::view::PITCH_UPPER_LIMIT),
                    ..default()
                },
                Transform::default(),
                Projection::Perspective(PerspectiveProjection::default()),
            ))
            .id();
        let chassis = app
            .world_mut()
            .spawn((Transform::from_translation(Vec3::Y), LocalPlayer))
            .id();
        let part = app
            .world_mut()
            .spawn((Transform::default(), ChildOf(chassis)))
            .id();
        (app, camera, chassis, part)
    }

    fn frames(app: &mut App, n: usize) {
        for _ in 0..n {
            app.update();
        }
    }

    fn hidden_layer() -> RenderLayers {
        RenderLayers::layer(cfg::FIRST_PERSON_BODY_LAYER)
    }

    /// **V takes the camera into the eyes and out again, and leaves nothing
    /// behind** (#1745): through the perspective lens though the orthographic
    /// one is set, with the orbit's zoom held and its floor lowered, the body
    /// and what hangs under it on the layer the camera does not draw; and back
    /// out, every layer gone, the zoom and the floor given back, the
    /// orthographic lens again.
    #[test]
    fn v_goes_into_the_eyes_and_back_leaving_nothing_behind() {
        let (mut app, camera, chassis, part) = eyes_app(true);
        frames(&mut app, 2);
        assert!(matches!(
            app.world().get::<Projection>(camera),
            Some(Projection::Orthographic(_))
        ));

        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut app, 10);
        let fp = app.world().resource::<FirstPerson>();
        assert_eq!(fp.view(), CameraView::Eyes);
        let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
        assert_eq!(orbit.zoom_sensitivity, 0.0, "the zoom is held");
        assert_eq!(
            orbit.pitch_lower_limit,
            Some(cfg::FIRST_PERSON_PITCH_LOWER_LIMIT)
        );
        assert!(matches!(
            app.world().get::<Projection>(camera),
            Some(Projection::Perspective(_))
        ));
        let eye = app.world().get::<Transform>(camera).unwrap().translation;
        let above = (cfg::EYE_HEIGHT_FRACTION - 0.5) * locomotion_total_height(&walker());
        assert!(
            (eye - (Vec3::Y + Vec3::Y * above)).length() < 1e-4,
            "the camera is at the eyes: {eye}"
        );
        for entity in [chassis, part] {
            assert_eq!(
                app.world().get::<RenderLayers>(entity),
                Some(&hidden_layer())
            );
        }

        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut app, 10);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
        assert!(!app.world().resource::<FirstPerson>().engaged());
        for entity in [chassis, part] {
            assert_eq!(
                app.world().get::<RenderLayers>(entity),
                None,
                "{entity} left layered"
            );
        }
        let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
        assert_eq!(orbit.zoom_sensitivity, 1.0, "the zoom is given back");
        assert_eq!(orbit.pitch_lower_limit, Some(cfg::ORTHO_PITCH_LOWER_LIMIT));
        assert_eq!(
            orbit.target_pitch, 0.4,
            "the orbit's own pitch is given back"
        );
        assert!(matches!(
            app.world().get::<Projection>(camera),
            Some(Projection::Orthographic(_))
        ));
    }

    /// **A wheel notch at the orbit's floor goes in, and one out comes back**
    /// (#1745), read from the wheel itself beside the orbit crate - and not
    /// while a window has the pointer, or with the zoom switched off.
    #[test]
    fn the_wheel_goes_in_past_the_floor_and_out_again() {
        let notch = |y: f32| MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y,
            window: Entity::PLACEHOLDER,
            phase: bevy::input::touch::TouchPhase::Moved,
        };
        let (mut app, camera, _, _) = eyes_app(false);
        frames(&mut app, 5);
        app.world_mut().write_message(notch(1.0));
        frames(&mut app, 1);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Eyes
        );
        frames(&mut app, 3);
        app.world_mut().write_message(notch(-1.0));
        frames(&mut app, 1);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );

        // Over a window the wheel is egui's: the gate disables the orbit.
        frames(&mut app, 10);
        app.world_mut()
            .get_mut::<PanOrbitCamera>(camera)
            .unwrap()
            .enabled = false;
        app.world_mut().write_message(notch(1.0));
        frames(&mut app, 1);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );

        let (mut off, _, _, _) = eyes_app(false);
        off.world_mut()
            .resource_mut::<LocalSettings>()
            .zoom_into_first_person = false;
        frames(&mut off, 5);
        off.world_mut().write_message(notch(1.0));
        frames(&mut off, 1);
        assert_eq!(
            off.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
        off.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut off, 1);
        assert_eq!(
            off.world().resource::<FirstPerson>().view(),
            CameraView::Eyes,
            "V works with the zoom switched off"
        );
    }

    /// **Right-drag looks round from the eyes, and the wheel moves nothing
    /// there** (#1745), with the orbit crate itself in the loop: in the eyes
    /// it still turns its yaw and pitch under a drag, and so the eyes - to
    /// the right for a drag to the right, and up for a drag up, past the
    /// orbit's own floor - while a trackpad's nudge out, short of what
    /// leaves the eyes, which it would take for a zoom, leaves its radius
    /// at the floor. A notch out then comes back.
    #[test]
    fn a_right_drag_looks_round_from_the_eyes_and_the_wheel_holds() {
        let notch = |y: f32| MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y,
            window: Entity::PLACEHOLDER,
            phase: bevy::input::touch::TouchPhase::Moved,
        };
        let (mut app, camera, _) = crate_app();
        frames(&mut app, 5);
        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut app, 10);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Eyes
        );
        let eyes = *app.world().get::<Transform>(camera).unwrap();
        assert!(
            (eyes.forward().as_vec3() - Vec3::NEG_Z).length() < 1e-3,
            "level, the orbit's way: {:?}",
            eyes.forward()
        );

        // The crate turns a window's width into a whole turn of yaw and its
        // height into half a turn of pitch: this drag is an eighth of a turn
        // right and an eighth up.
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.press(MouseButton::Right);
        for _ in 0..4 {
            app.world_mut().write_message(MouseMotion {
                delta: Vec2::new(40.0, -45.0),
            });
            app.update();
        }
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.release(MouseButton::Right);
        frames(&mut app, 40);
        let looked = *app.world().get::<Transform>(camera).unwrap();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let expected = Vec3::new(0.5, half, -0.5);
        assert!(
            (looked.forward().as_vec3() - expected).length() < 1e-2,
            "right and up: {:?}",
            looked.forward()
        );
        assert!(
            (looked.translation - eyes.translation).length() < 1e-4,
            "the head turns where it stands"
        );

        app.world_mut().write_message(MouseWheel {
            unit: MouseScrollUnit::Pixel,
            y: -40.0,
            ..notch(0.0)
        });
        frames(&mut app, 10);
        let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
        assert_eq!(
            (orbit.radius, orbit.target_radius),
            (Some(cfg::ZOOM_LOWER_LIMIT), cfg::ZOOM_LOWER_LIMIT),
            "the zoom held"
        );
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Eyes
        );
        app.world_mut().write_message(notch(-1.0));
        frames(&mut app, 1);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
    }

    /// [`eyes_app`] with the orbit crate itself in the loop, taking its input
    /// from a 1280 x 720 window it is told is its own. The camera and the
    /// chassis.
    fn crate_app() -> (App, Entity, Entity) {
        use bevy_panorbit_camera::{ActiveCameraData, PanOrbitCameraPlugin};

        let (mut app, camera, chassis, _) = eyes_app(false);
        let screen = Vec2::new(1280.0, 720.0);
        app.add_plugins(PanOrbitCameraPlugin)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Touches>()
            .add_message::<MouseMotion>()
            .insert_resource(ActiveCameraData {
                entity: Some(camera),
                viewport_size: Some(screen),
                window_size: Some(screen),
                manual: true,
            });
        (app, camera, chassis)
    }

    /// V.
    fn toggle(app: &mut App) {
        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
    }

    /// The player's body becomes a car, its chassis turned to `heading`.
    fn board(app: &mut App, chassis: Entity, heading: f32) {
        app.world_mut()
            .resource_mut::<LiveAvatarRecord>()
            .0
            .locomotion = LocomotionConfig::Car(Box::default());
        app.world_mut().entity_mut(chassis).insert((
            VehicleChassis,
            Transform::from_translation(Vec3::Y).with_rotation(Quat::from_rotation_y(heading)),
        ));
    }

    /// The way the camera looks over the ground, as the orbit's yaw counts it.
    fn looking(app: &App, camera: Entity) -> f32 {
        heading(app.world().get::<Transform>(camera).unwrap()).expect("not looking straight down")
    }

    /// Whether two yaws are the same way round, whole turns apart or not.
    fn same_way(a: f32, b: f32) -> bool {
        (near_turn(a, b) - b).abs() < 0.02
    }

    /// **Out of a vehicle's eyes the view leaves the way it looked** (#1745).
    /// The eyes board a car facing one way, the car turns, and the head looks
    /// nearly behind it. On every frame of the way out the camera looks the
    /// way the eyes did - the eyes' half once read the orbit's yaw as the
    /// head's turn on the car, turning it by the car's first heading - and
    /// the orbit, counted from the world again, has nothing to swing round
    /// to: taking the car's heading the near way from the head's turn spun
    /// it most of a turn.
    #[test]
    fn out_of_a_vehicles_eyes_the_view_leaves_the_way_it_looked() {
        let (mut app, camera, chassis) = crate_app();
        board(&mut app, chassis, 1.2);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 30);
        let turn = 3.0;
        app.world_mut()
            .get_mut::<PanOrbitCamera>(camera)
            .unwrap()
            .target_yaw += turn;
        frames(&mut app, 30);
        app.world_mut()
            .get_mut::<Transform>(chassis)
            .unwrap()
            .rotation = Quat::from_rotation_y(-0.5);
        frames(&mut app, 2);
        let eyes = looking(&app, camera);
        assert!(same_way(eyes, -0.5 + turn), "the eyes look {eyes}");

        toggle(&mut app);
        for frame in 0..8 {
            frames(&mut app, 1);
            let now = looking(&app, camera);
            assert!(
                same_way(now, eyes),
                "{frame} frames out the camera looks {now}, the eyes looked {eyes}"
            );
            let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
            assert!(
                (orbit.yaw.unwrap() - orbit.target_yaw).abs() < 1e-3,
                "{frame} frames out the orbit swings from {:?} to {}",
                orbit.yaw,
                orbit.target_yaw
            );
        }
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
    }

    /// **Only the eyes of a body on foot look out of it** (#1746): a walker's
    /// eyes do, and its body then faces where they look and strafes; a
    /// vehicle's eyes ride its nose, so a body worn on a vehicle - a rigged
    /// person on a car's chassis, say - keeps the stride its travel gives
    /// it, here and on every peer's screen; and the orbit looks out of
    /// nothing.
    #[test]
    fn only_a_body_on_foot_looks_out() {
        let (mut app, _, chassis) = crate_app();
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 10);
        assert!(
            app.world().resource::<FirstPerson>().looks_out_on_foot(),
            "a walker's eyes"
        );
        board(&mut app, chassis, 0.0);
        frames(&mut app, 2);
        let fp = app.world().resource::<FirstPerson>();
        assert_eq!(fp.view(), CameraView::Eyes);
        assert!(!fp.looks_out_on_foot(), "a car's nose");
        assert!(!FirstPerson::default().looks_out_on_foot(), "the orbit");
    }

    /// **Off a vehicle inside the eyes, the view stays** (#1745): the car
    /// turns after the eyes board it, then the body becomes a person's. The
    /// eyes, on foot now and reading the orbit's yaw as the world's, went on
    /// looking the way the car had faced as they boarded it.
    #[test]
    fn off_a_vehicle_inside_the_eyes_the_view_stays() {
        let (mut app, camera, chassis) = crate_app();
        board(&mut app, chassis, 0.0);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 30);
        app.world_mut()
            .get_mut::<Transform>(chassis)
            .unwrap()
            .rotation = Quat::from_rotation_y(1.0);
        frames(&mut app, 2);
        let along = looking(&app, camera);
        assert!(same_way(along, 1.0), "along the nose: {along}");

        app.world_mut()
            .entity_mut(chassis)
            .remove::<VehicleChassis>();
        app.world_mut()
            .resource_mut::<LiveAvatarRecord>()
            .0
            .locomotion = walker();
        for frame in 0..8 {
            frames(&mut app, 1);
            let now = looking(&app, camera);
            assert!(same_way(now, along), "{frame} frames on foot: {now}");
        }
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Eyes
        );
    }

    /// **On its back, a vehicle's eyes still look right for a drag right**
    /// (#1745): the crate turns a drag's yaw the other way when the camera
    /// is upside down as the drag starts, and in the eyes the camera is the
    /// vehicle's, on its back with it - where the head turns about the
    /// vehicle's own up, so the drag looked left.
    #[test]
    fn on_its_back_a_vehicles_eyes_still_look_right_for_a_drag_right() {
        let (mut app, camera, chassis) = crate_app();
        board(&mut app, chassis, 0.0);
        app.world_mut()
            .get_mut::<Transform>(chassis)
            .unwrap()
            .rotation = Quat::from_rotation_z(std::f32::consts::PI);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 30);
        let before = app
            .world()
            .get::<PanOrbitCamera>(camera)
            .unwrap()
            .target_yaw;
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.press(MouseButton::Right);
        app.update();
        // A press is new for one frame, as the input plugin keeps it: the
        // crate reads which way up the camera is on that frame only.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        for _ in 0..4 {
            app.world_mut().write_message(MouseMotion {
                delta: Vec2::new(40.0, 0.0),
            });
            app.update();
        }
        let after = app
            .world()
            .get::<PanOrbitCamera>(camera)
            .unwrap()
            .target_yaw;
        // Forty pixels a frame for four frames is an eighth of a turn to the
        // right, and a turn to the right lowers the head's yaw.
        assert!(
            after < before - 0.5,
            "a drag right turns the head right: {before} to {after}"
        );
    }

    /// The test app stepping 60 frames a second, as a flight is drawn.
    fn at_60_hz(app: &mut App) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1.0 / 60.0),
        ));
    }

    /// One frame with the body at `at` turned `rotation`, its flight in
    /// `mode`: how far the camera turned in it (radians).
    fn fly_frame(
        app: &mut App,
        (camera, chassis): (Entity, Entity),
        mode: crate::player::FlightMode,
        at: Vec3,
        rotation: Quat,
    ) -> f32 {
        let before = app.world().get::<Transform>(camera).unwrap().rotation;
        let mut flight = Flight::default();
        flight.set_mode_for_tests(mode);
        app.world_mut().entity_mut(chassis).insert((
            flight,
            Transform::from_translation(at).with_rotation(rotation),
        ));
        app.update();
        before.angle_between(app.world().get::<Transform>(camera).unwrap().rotation)
    }

    /// **In flight the eyes ride the body's attitude, and down again they
    /// look out level** (#1880). Looking level out of a walker's eyes, the
    /// body takes off the way they look into a glide, its nose down: the
    /// eyes come round to look along its nose, the attitude eased in over a
    /// quarter second, no frame turning them more than 0.04 rad. Banked, they
    /// are rolled with its bank as a vehicle's are, and a turn of the chassis
    /// carries them round, each on the same frame; nor do they look out of a
    /// body on foot, which the walk would turn to them. Set straight down on
    /// its feet from the banked glide, they look out level again the way the
    /// body faced, the attitude eased out as it was eased in, no frame
    /// turning them more than 0.07 rad (0.6 rad of it). The eyes once saw
    /// nothing of the flight, and then took its attitude in one frame.
    #[test]
    fn in_flight_the_eyes_ride_the_attitude_and_look_out_level_once_down() {
        use crate::player::FlightMode;
        let (mut app, camera, chassis) = crate_app();
        at_60_hz(&mut app);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 60);
        assert!(app.world().resource::<FirstPerson>().looks_out_on_foot());

        let along = |app: &App, attitude: Quat| {
            let pose = app.world().get::<Transform>(camera).unwrap();
            (
                (pose.forward().as_vec3() - attitude * Vec3::NEG_Z).length(),
                (pose.up().as_vec3() - attitude * Vec3::Y).length(),
            )
        };
        let attitude = |heading: f32| {
            Quat::from_rotation_y(heading)
                * Quat::from_rotation_x(-0.35)
                * Quat::from_rotation_z(0.5)
        };
        let aloft = Vec3::new(0.0, 20.0, 0.0);
        let nose_down = Quat::from_rotation_x(-0.35);
        let mut worst = 0.0f32;
        for _ in 0..30 {
            let turned = fly_frame(
                &mut app,
                (camera, chassis),
                FlightMode::Glide,
                aloft,
                nose_down,
            );
            worst = worst.max(turned);
        }
        assert!(
            worst <= 0.04,
            "taking off the eyes turned {worst} rad in a frame"
        );
        let (nose, roll) = along(&app, nose_down);
        assert!(
            nose < 0.02 && roll < 0.02,
            "the eyes are off the glide by {nose} along the nose and {roll} in the bank"
        );
        fly_frame(
            &mut app,
            (camera, chassis),
            FlightMode::Glide,
            aloft,
            attitude(0.0),
        );
        let (nose, roll) = along(&app, attitude(0.0));
        assert!(
            nose < 0.02 && roll < 0.02,
            "the eyes are off the attitude by {nose} along the nose and {roll} in the bank"
        );
        let fp = app.world().resource::<FirstPerson>();
        assert_eq!(fp.view(), CameraView::Eyes);
        assert!(
            !fp.looks_out_on_foot(),
            "a flying body is ridden, not looked out of"
        );

        fly_frame(
            &mut app,
            (camera, chassis),
            FlightMode::Glide,
            aloft,
            attitude(0.5),
        );
        let (nose, roll) = along(&app, attitude(0.5));
        assert!(
            nose < 0.02 && roll < 0.02,
            "a turn left the eyes behind: {nose} {roll}"
        );

        let mut worst = 0.0f32;
        for _ in 0..30 {
            let turned = fly_frame(
                &mut app,
                (camera, chassis),
                FlightMode::Ground,
                Vec3::Y,
                Quat::from_rotation_y(0.5),
            );
            worst = worst.max(turned);
        }
        assert!(
            worst <= 0.07,
            "set down the eyes turned {worst} rad in a frame"
        );
        assert!(app.world().resource::<FirstPerson>().looks_out_on_foot());
        let pose = *app.world().get::<Transform>(camera).unwrap();
        assert!(
            pose.forward().y.abs() < 0.02 && pose.up().y > 0.99,
            "down again the eyes look out level: {:?}",
            pose.rotation
        );
        let way = looking(&app, camera);
        assert!(same_way(way, 0.5), "the way the body landed facing: {way}");
    }

    /// **A take-off keeps the player's look, and eases the attitude in**
    /// (#1880). Looking 0.4 rad down along the way the body faces, it takes
    /// off nose up (`flight`'s 0.35 rad), beats on and climbs, settles onto
    /// a top levelling its attitude, and stands: on no frame do the eyes turn
    /// more than 0.04 rad (a take-off is a hop the player makes over and
    /// over), aloft they look 0.4 rad under its nose, and on its feet 0.4 rad
    /// down again. Taking off once looked straight along the nose: 0.571 rad
    /// on the first frame, and a landing never gave the look back.
    #[test]
    fn a_take_off_keeps_the_look_and_eases_the_attitude_in() {
        use crate::player::FlightMode;
        let (mut app, camera, chassis) = crate_app();
        at_60_hz(&mut app);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 60);
        app.world_mut()
            .get_mut::<PanOrbitCamera>(camera)
            .unwrap()
            .target_pitch = 0.4;
        frames(&mut app, 60);
        let down = Quat::from_rotation_x(-0.4) * Vec3::NEG_Z;
        let forward = |app: &App| {
            app.world()
                .get::<Transform>(camera)
                .unwrap()
                .forward()
                .as_vec3()
        };
        assert!(
            (forward(&app) - down).length() < 0.01,
            "the premise: the eyes look {} down",
            forward(&app)
        );

        let takeoff_pitch = 0.35;
        let mut worst = 0.0f32;
        let mut first = None;
        for frame in 0..60 {
            let mode = if frame < 15 {
                FlightMode::Takeoff
            } else {
                FlightMode::Flap
            };
            let at = Vec3::Y * (1.0 + 0.05 * frame as f32);
            let turned = fly_frame(
                &mut app,
                (camera, chassis),
                mode,
                at,
                Quat::from_rotation_x(takeoff_pitch),
            );
            first.get_or_insert(turned);
            worst = worst.max(turned);
        }
        println!(
            "taking off: {:?} rad on the first frame, {worst} at most",
            first
        );
        assert!(
            worst <= 0.04,
            "taking off the eyes turned {worst} rad in a frame"
        );
        let under_the_nose = Quat::from_rotation_x(takeoff_pitch) * down;
        assert!(
            (forward(&app) - under_the_nose).length() < 0.02,
            "aloft the eyes look {} and not {under_the_nose}",
            forward(&app)
        );
        assert!(!app.world().resource::<FirstPerson>().looks_out_on_foot());

        let top = Vec3::Y * 4.0;
        let mut worst = 0.0f32;
        for frame in 0..15 {
            let level = takeoff_pitch * (1.0 - (frame + 1) as f32 / 15.0);
            let turned = fly_frame(
                &mut app,
                (camera, chassis),
                FlightMode::Land,
                top,
                Quat::from_rotation_x(level),
            );
            worst = worst.max(turned);
        }
        for _ in 0..60 {
            let turned = fly_frame(
                &mut app,
                (camera, chassis),
                FlightMode::Ground,
                top,
                Quat::IDENTITY,
            );
            worst = worst.max(turned);
        }
        assert!(
            worst <= 0.04,
            "landing the eyes turned {worst} rad in a frame"
        );
        assert!(app.world().resource::<FirstPerson>().looks_out_on_foot());
        assert!(
            (forward(&app) - down).length() < 0.02,
            "on its feet the eyes look {} and not {down}",
            forward(&app)
        );
    }

    /// **A flier tapping Space in the water does not flap the eyes** (#1880).
    /// Swimming, a tap takes the flight off its feet for one step and the
    /// water puts it straight back (#1861): the eyes go on looking out of the
    /// body on foot, not turned the least by the step's attitude, frame after
    /// frame. A real take-off is ridden once the body has been off its feet
    /// longer than a tenth of a second, and its landing at once. Each tap
    /// once switched the eyes onto the chassis and off again within two
    /// steps, and the view the peers are told with them.
    #[test]
    fn a_flier_tapping_space_in_the_water_does_not_flap_the_eyes() {
        use crate::player::FlightMode;
        let (mut app, camera, chassis) = crate_app();
        at_60_hz(&mut app);
        frames(&mut app, 5);
        toggle(&mut app);
        frames(&mut app, 60);
        let level = app.world().get::<Transform>(camera).unwrap().rotation;
        let nose_up = Quat::from_rotation_x(0.35);
        for tap in 0..5 {
            for mode in [
                FlightMode::Flap,
                FlightMode::Ground,
                FlightMode::Ground,
                FlightMode::Ground,
            ] {
                let rotation = if mode == FlightMode::Flap {
                    nose_up
                } else {
                    Quat::IDENTITY
                };
                fly_frame(&mut app, (camera, chassis), mode, Vec3::Y, rotation);
                assert!(
                    app.world().resource::<FirstPerson>().looks_out_on_foot(),
                    "tap {tap}: the eyes ride the body at {mode:?}"
                );
                let now = app.world().get::<Transform>(camera).unwrap().rotation;
                assert!(
                    now.angle_between(level) < 1e-5,
                    "tap {tap}: the eyes turned {} rad at {mode:?}",
                    now.angle_between(level)
                );
            }
        }

        let mut ridden = None;
        for frame in 0..40 {
            fly_frame(
                &mut app,
                (camera, chassis),
                FlightMode::Flap,
                Vec3::Y * 2.0,
                nose_up,
            );
            if ridden.is_none() && !app.world().resource::<FirstPerson>().looks_out_on_foot() {
                ridden = Some(frame);
            }
        }
        assert!(
            ridden.is_some_and(|frame| (5..=7).contains(&frame)),
            "a take-off is ridden from frame {ridden:?}"
        );
        fly_frame(
            &mut app,
            (camera, chassis),
            FlightMode::Ground,
            Vec3::Y,
            Quat::IDENTITY,
        );
        assert!(
            app.world().resource::<FirstPerson>().looks_out_on_foot(),
            "down again the eyes look out of the body on the same frame"
        );
    }

    /// **Two fingers held still count once** (#1745). A pinch's spread is
    /// measured against last frame's, as the crate's own tracker measures
    /// it: a touch keeps its last change in `previous_position` through a
    /// frame with no touch input, so the change counted again on every frame
    /// the fingers rested, and a small pinch at the floor went into the eyes
    /// by itself.
    #[test]
    fn two_fingers_held_still_count_once() {
        use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};

        let (mut app, _, _, _) = eyes_app(false);
        app.init_resource::<Touches>()
            .add_message::<TouchInput>()
            .add_systems(PreUpdate, touch_screen_input_system);
        let finger = |id: u64, x: f32, phase: TouchPhase| TouchInput {
            phase,
            position: Vec2::new(x, 300.0),
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        };
        frames(&mut app, 5);
        app.world_mut()
            .write_message(finger(0, 500.0, TouchPhase::Started));
        app.world_mut()
            .write_message(finger(1, 600.0, TouchPhase::Started));
        frames(&mut app, 1);
        // Thirty pixels apart: under half a notch.
        app.world_mut()
            .write_message(finger(1, 630.0, TouchPhase::Moved));
        frames(&mut app, 1);
        frames(&mut app, 10);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit,
            "two fingers at rest are not a push"
        );
    }

    /// **A pinch counts as the crate counts it** (#1745): the crate drops a
    /// pinch only while its own orbit or pan modifier is held - the pan's is
    /// the left Alt, `gate_camera_on_gui` - and the push took either Alt for
    /// one, so with the right Alt held a pinch zoomed the orbit and never
    /// reached the eyes.
    #[test]
    fn a_pinch_counts_as_the_crate_counts_it() {
        let pinch = |app: &mut App, held: KeyCode| {
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keyboard.release_all();
            keyboard.press(held);
            app.world_mut().write_message(PinchGesture(0.2));
            frames(app, 1);
            app.world().resource::<FirstPerson>().view()
        };
        let (mut app, camera, _, _) = eyes_app(false);
        app.world_mut()
            .get_mut::<PanOrbitCamera>(camera)
            .unwrap()
            .modifier_pan = Some(KeyCode::AltLeft);
        frames(&mut app, 5);
        assert_eq!(
            pinch(&mut app, KeyCode::AltLeft),
            CameraView::Orbit,
            "under the pan's modifier"
        );
        assert_eq!(pinch(&mut app, KeyCode::AltRight), CameraView::Eyes);
    }

    /// **The way out ends on the orbit's own pose** (#1745): on the frame
    /// the move comes home the orbit's pose is written. The crate, with
    /// nothing left to ease, may write nothing that frame, and the last step
    /// of the way out stood there - here 7% of the way to the eyes, at frames
    /// of 70 ms, which do not divide the move into even steps as 50 ms do.
    #[test]
    fn the_way_out_ends_on_the_orbits_own_pose() {
        let (mut app, camera, _, _) = eyes_app(false);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(70),
        ));
        toggle(&mut app);
        frames(&mut app, 10);
        toggle(&mut app);
        frames(&mut app, 10);
        let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
        let home = orbit_pose(
            orbit.yaw.unwrap(),
            orbit.pitch.unwrap(),
            orbit.radius.unwrap(),
            orbit.focus,
        );
        let pose = app.world().get::<Transform>(camera).unwrap();
        assert!(
            (pose.translation - home.translation).length() < 1e-4,
            "the camera stands at {}, the orbit at {}",
            pose.translation,
            home.translation
        );
        assert!(pose.rotation.angle_between(home.rotation) < 1e-4);
    }

    /// **Mouse look holds the pointer from the eyes until it is let go**
    /// (#1754), pure: taken the frame it is wanted, kept, given up when no
    /// longer wanted or when lost, and taken back by a click on the world.
    #[test]
    fn mouse_look_holds_the_pointer_until_it_is_let_go() {
        // (wanted, was wanted, held, clicked the world, lost)
        assert!(
            hold_pointer(true, false, false, false, false),
            "taken on the way in"
        );
        assert!(hold_pointer(true, true, true, false, false), "kept");
        assert!(
            !hold_pointer(true, true, true, false, true),
            "lost: the window's focus, the browser's lock"
        );
        assert!(
            !hold_pointer(false, true, true, true, false),
            "not wanted: out of the eyes, or the setting off"
        );
        assert!(
            !hold_pointer(true, true, false, false, false),
            "freed, it waits"
        );
        assert!(
            hold_pointer(true, true, false, true, false),
            "a click on the world takes it back"
        );
        assert!(
            !hold_pointer(true, true, false, true, true),
            "but not while lost"
        );
    }

    /// **A mouse move turns the head at the crate's own scale** (#1754): a
    /// quarter of the window's width a quarter turn, a quarter of its height an
    /// eighth of one, times the orbit's sensitivity.
    #[test]
    fn a_mouse_move_turns_the_head_at_the_crates_scale() {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

        let window = Vec2::new(1280.0, 720.0);
        let (yaw, pitch) = look_turn(Vec2::new(320.0, 180.0), window, 1.0);
        assert!((yaw - FRAC_PI_2).abs() < 1e-5, "{yaw}");
        assert!((pitch - FRAC_PI_4).abs() < 1e-5, "{pitch}");
        let (slow, _) = look_turn(Vec2::new(320.0, 0.0), window, 0.5);
        assert!((slow - FRAC_PI_4).abs() < 1e-5, "{slow}");
    }

    /// **Mouse look in the eyes, end to end** (#1754): with the setting on,
    /// the pointer is held on the way into the eyes; a move to the right turns
    /// the head to the right; a held right button leaves the turning to the
    /// crate, not counted twice; Esc frees the pointer and the mouse then
    /// turns nothing; a click on the world takes it back; a dialog wanting an
    /// answer frees it, and once answered it waits for that click again; and
    /// the way out lets it go.
    #[test]
    fn mouse_look_in_the_eyes_end_to_end() {
        let (mut app, camera, _, _) = eyes_app(false);
        app.world_mut()
            .resource_mut::<LocalSettings>()
            .first_person_mouse_look = true;
        app.world_mut()
            .spawn((Window::default(), bevy::window::PrimaryWindow));
        let captured = |app: &App| app.world().resource::<FirstPerson>().mouse_look_captured();
        let target = |app: &App| {
            app.world()
                .get::<PanOrbitCamera>(camera)
                .unwrap()
                .target_yaw
        };
        let nudge = |app: &mut App| {
            app.world_mut().write_message(MouseMotion {
                delta: Vec2::new(128.0, 0.0),
            });
            frames(app, 1);
        };
        let button = |app: &mut App, button: MouseButton, down: bool| {
            let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            if down {
                buttons.press(button);
            } else {
                buttons.release(button);
            }
        };

        frames(&mut app, 2);
        assert!(!captured(&app), "in the orbit the pointer is free");
        toggle(&mut app);
        frames(&mut app, 2);
        assert!(captured(&app), "held on the way in");
        let before = target(&app);
        nudge(&mut app);
        assert!(
            target(&app) < before - 0.5,
            "a move right turns the head right"
        );

        button(&mut app, MouseButton::Right, true);
        let before = target(&app);
        nudge(&mut app);
        assert_eq!(target(&app), before, "a drag's turn is the crate's");
        button(&mut app, MouseButton::Right, false);

        app.world_mut()
            .resource_mut::<FirstPerson>()
            .release_mouse_look();
        frames(&mut app, 1);
        assert!(!captured(&app), "Esc frees it");
        let before = target(&app);
        nudge(&mut app);
        assert_eq!(target(&app), before, "free, the mouse turns nothing");

        let click = |app: &mut App| {
            button(app, MouseButton::Left, true);
            frames(app, 1);
            button(app, MouseButton::Left, false);
            // No input plugin here to end the press's frame.
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .clear();
        };
        let waiting = |app: &App| app.world().resource::<FirstPerson>().mouse_look_waiting();
        assert!(waiting(&app), "free, it waits for a click on the world");
        click(&mut app);
        assert!(captured(&app), "a click on the world takes it back");
        assert!(!waiting(&app));

        app.world_mut()
            .insert_resource(crate::player::AttentionHeld(true));
        frames(&mut app, 1);
        assert!(!captured(&app), "a dialog wanting an answer frees it");
        app.world_mut()
            .insert_resource(crate::player::AttentionHeld(false));
        frames(&mut app, 1);
        assert!(
            !captured(&app) && waiting(&app),
            "answered, it waits for a click on the world"
        );
        click(&mut app);
        assert!(captured(&app), "which takes it back");

        toggle(&mut app);
        frames(&mut app, 2);
        assert!(!captured(&app), "the way out lets it go");
        assert!(!waiting(&app), "and waits for nothing");
    }

    /// **A landing turns the eyes to its facing** (#1750): a gateway's landing
    /// or a return to the spawn sets the body down facing a new way, and
    /// looking out of a body on foot the eyes turn with it - the walk turns
    /// the body to the eyes, so without this the landing's facing was lost to
    /// the way the player looked before. In the orbit the camera keeps its
    /// own way, as ever.
    #[test]
    fn a_landing_turns_the_eyes_to_its_facing() {
        let (mut app, camera, _, _) = eyes_app(false);
        let landing = crate::player::FacingSet(Quat::from_rotation_y(2.0), None);
        frames(&mut app, 2);
        app.world_mut().write_message(landing);
        frames(&mut app, 1);
        assert_eq!(
            app.world()
                .get::<PanOrbitCamera>(camera)
                .unwrap()
                .target_yaw,
            0.0,
            "in the orbit nothing turns"
        );

        toggle(&mut app);
        frames(&mut app, 10);
        app.world_mut().write_message(landing);
        frames(&mut app, 1);
        let orbit = app.world().get::<PanOrbitCamera>(camera).unwrap();
        assert!(same_way(orbit.target_yaw, 2.0), "{}", orbit.target_yaw);
        assert_eq!(
            orbit.yaw,
            Some(orbit.target_yaw),
            "at once: an arrival is a cut"
        );
        frames(&mut app, 1);
        let now = looking(&app, camera);
        assert!(
            same_way(now, 2.0),
            "the eyes look the landing's way, not {now}"
        );
    }

    /// **The Avatar editor keeps the camera at the orbit** (#1745): looking
    /// out of a body while editing it makes no sense, so opening the editor
    /// leaves the eyes, and V does nothing while it is open.
    #[test]
    fn the_avatar_editor_keeps_the_orbit() {
        let (mut app, _, chassis, _) = eyes_app(false);
        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut app, 10);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Eyes
        );
        app.insert_resource(OrbitHold(true));
        frames(&mut app, 10);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
        assert_eq!(app.world().get::<RenderLayers>(chassis), None);
        app.world_mut()
            .resource_mut::<FirstPerson>()
            .request_toggle();
        frames(&mut app, 2);
        assert_eq!(
            app.world().resource::<FirstPerson>().view(),
            CameraView::Orbit
        );
    }
}
