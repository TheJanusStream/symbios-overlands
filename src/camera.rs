//! Third-person orbit camera driven by `bevy_panorbit_camera`.
//!
//! Configures distance fog (the sky draws its own haze to match it,
//! `crate::sky`) and a follow system that tracks the local player's chassis:
//! the camera's `target_focus` is kept on the chassis each frame, and
//! its `target_yaw` is rotated by the delta of the chassis yaw so
//! steering rotates the world around the player instead of whipping
//! the view around.
//!
//! Zoomed in past its closest, or at V, the same camera looks out of the
//! player's own eyes instead ([`FirstPerson`], #1745): placed there after the
//! crate has placed it round the orbit, with the crate still turning its yaw
//! and pitch under a right-drag. A vehicle's eyes ride its nose, and while
//! they do the follow system stops turning the orbit with it.
//!
//! A four-legged beast is framed by its own size (#1804, owner decision D5,
//! [`BeastOrbit`]): the focus at its eye height rather than the chassis', whose
//! origin lies in the capsule on the ground under its trunk, and a rest radius
//! in proportion to how tall it stands, from 5 m to a person's 12 m. It looks
//! out of its seated eyes in first person. So is a winged body of every family
//! (#1880) - a bird standing upright as a person does, at 0.67 m an owl, as
//! much as a bat or a glider lying as a beast does. A person's orbit is the
//! chassis origin at the rest radius, as it always was.
//!
//! Under a roof the camera comes inside with the body (`under_a_roof`, #2109):
//! near enough that nothing solid stands between them, and back to the
//! player's own distance outside. Under the open sky only the ground moves it.
//!
//! A body in flight (#1861) is followed as a vehicle is - the orbit turns with
//! its heading, a chase framing - and its focus height is damped, so a
//! wingbeat's bob is not the camera's; down again from a landing, the focus
//! eases the rest of the way to the body rather than cutting to it, and a body
//! moved and set down - a respawn, a gateway - is framed where it arrives
//! (#1880). Its eyes ride its attitude as a vehicle's ride its nose
//! (`first_person`).
//!
//! The player may choose an orthographic camera (#1603,
//! [`crate::state::LocalSettings::orthographic_camera`]): nothing shrinks
//! with distance. The orbit is the same free orbit - the crate turns its
//! zoom into the projection's scale - with three adjustments:
//!
//! - **The lens is calibrated to the orbit's radius** ([`orthographic_lens`]):
//!   at its focus it frames what the perspective lens frames from that far
//!   away, so the radius keeps its meaning - the zoom limits, the shadow
//!   reach, the AI agent's camera commands - and a switch keeps the view.
//! - **The camera stands where a perspective one would**
//!   ([`stand_orthographic_camera`]): the crate parks an orthographic camera
//!   halfway to its far plane, kilometres off, and every distance taken from
//!   the camera - draw distances, the hair's far tier, the fog, the shadow
//!   cascades, the listening ear, the cloud deck overhead - would follow it
//!   there.
//! - **It looks down at least 20 degrees** ([`cfg::ORTHO_PITCH_LOWER_LIMIT`]):
//!   an orthographic view has no horizon, so a level look shows a wall of
//!   terrain under a flat band of sky.
//!
//! The orthographic view is a box as wide at the camera as at its focus, so
//! it reaches back behind the camera ([`cfg::ORTHO_BACK_SHARE`]) - cut off
//! at the camera, it would slice the ground and the buildings beside it -
//! and the cloud deck is hidden under it (`clouds::hide_cloud_deck`):
//! looking down, an orthographic view never shows the sky the deck hangs
//! in, and a box that tall would hold the deck between the camera and the
//! ground. What falls is folded away under it too
//! (`weather::precipitation`). Distances are still taken from where the camera stands, so a
//! detail tier judged for the perspective lens - the hair's far tier - turns
//! with distance as before, though nothing on screen shrinks.

use bevy::anti_alias::fxaa::Fxaa;
use bevy::audio::SpatialListener;
use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
#[cfg(not(webgl2))]
use bevy::core_pipeline::prepass::DepthPrepass;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::render::view::Tonemapping;
use bevy::{post_process::bloom::Bloom, prelude::*};
use bevy_egui::{EguiGlobalSettings, PrimaryEguiContext};
use bevy_panorbit_camera::{PanOrbitCamera, PanOrbitCameraPlugin, PanOrbitCameraSystemSet};
use transform_gizmo_bevy::GizmoCamera;

use crate::config::camera as cfg;
use crate::config::interaction::audio as audio_cfg;
use crate::pds::avatar::RiggedKind;
use crate::player::VehicleChassis;
use crate::state::{AppState, LocalPlayer};
use crate::terrain::FinishedHeightMap;

mod first_person;
mod under_a_roof;

pub(crate) use first_person::register_render_layer_propagation;
pub use first_person::{CameraView, FirstPerson, OrbitHold};
// The render tool's `--first-person` (#1745), which is native only.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use first_person::{EyeMount, rest_eye_line};
// What a roof does with the camera (#2109), for the agent's picture and the
// render tool, both native only.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use under_a_roof::{Sight, Solids, UnderARoof, head_and_rise};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        // A body hidden from its own first-person camera (#1745) is hidden
        // by a layer carried down its hierarchy.
        register_render_layer_propagation(app);
        app.add_plugins(PanOrbitCameraPlugin)
            // #1317: this plugin, not bevy_egui, decides which camera egui
            // draws through. `insert_resource` is order-independent against
            // `EguiPlugin`, whose `init_resource` never overwrites a value.
            .insert_resource(egui_global_settings())
            .init_resource::<FirstPerson>()
            .init_resource::<OrbitHold>()
            .init_resource::<BeastFraming>()
            .init_resource::<under_a_roof::UnderARoof>()
            // What turns a first-person view to a landing (#1750); the player
            // plugin writes it, and registers it too.
            .add_message::<crate::player::FacingSet>()
            .add_systems(Startup, spawn_orbit_camera)
            .add_systems(Update, rest_behind_loading_page)
            .add_systems(
                Update,
                follow_local_player.run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), first_person::leave_first_person)
            .add_systems(
                PostUpdate,
                (
                    gate_camera_on_gui.before(PanOrbitCameraSystemSet),
                    // After the gate, which says whether the wheel is the
                    // world's or a window's, and before the lens and the
                    // crate, which the view changes (#1745).
                    first_person::switch_view
                        .after(gate_camera_on_gui)
                        .before(follow_projection_setting)
                        .before(PanOrbitCameraSystemSet)
                        .run_if(in_state(AppState::InGame)),
                    // Once the view is decided, and before the crate eases
                    // toward what it writes (#1754).
                    first_person::follow_mouse_look
                        .after(first_person::switch_view)
                        .before(PanOrbitCameraSystemSet)
                        .run_if(in_state(AppState::InGame)),
                    // Before the crate, so it lays a new lens out on the
                    // frame it is chosen (#1603).
                    follow_projection_setting.before(PanOrbitCameraSystemSet),
                    // After the crate has written the camera Transform and
                    // before the terrain clamp reads it (#1603).
                    stand_orthographic_camera
                        .after(PanOrbitCameraSystemSet)
                        .before(clamp_camera_to_terrain)
                        .before(bevy::transform::TransformSystems::Propagate)
                        .before(bevy::camera::CameraUpdateSystems),
                    // After the crate has written the camera Transform,
                    // before propagation snapshots it for rendering.
                    clamp_camera_to_terrain
                        .after(PanOrbitCameraSystemSet)
                        .before(bevy::transform::TransformSystems::Propagate)
                        // And over the arrival's view behind the sign-in
                        // card, which is the same view.
                        .run_if(
                            in_state(AppState::InGame)
                                .or_else(resource_exists::<crate::attract::ahead::BuiltAhead>),
                        ),
                    // Under a roof the camera stands inside (#2109): instead
                    // of where the orbit and the ground have it, and before
                    // the eyes, whose way in and out starts from there.
                    under_a_roof::come_in_under_a_roof
                        .after(clamp_camera_to_terrain)
                        .after(stand_orthographic_camera)
                        .before(first_person::place_first_person_camera)
                        .before(bevy::transform::TransformSystems::Propagate)
                        .before(bevy::camera::CameraUpdateSystems)
                        .run_if(in_state(AppState::InGame)),
                    // Last on the camera: the eyes replace the orbit's pose,
                    // its terrain clamp and its orthographic stand-off with
                    // it, before propagation and the frustum read it (#1745).
                    first_person::place_first_person_camera
                        .after(clamp_camera_to_terrain)
                        .after(stand_orthographic_camera)
                        .before(bevy::transform::TransformSystems::Propagate)
                        .before(bevy::camera::CameraUpdateSystems)
                        .run_if(in_state(AppState::InGame)),
                ),
            );
    }
}

/// Which button pans, and under which modifier key (#1242 f166).
///
/// Pan was bound to the middle button and nothing else, so a laptop or
/// trackpad user - explicitly in scope, and the audience the 1280x720
/// layout work is for - could not perform one of the three camera
/// controls the Controls sheet advertises.
///
/// The obvious fix does not work, and the shape of the crate is why.
/// `pan_pressed` is `modifier_pan.pressed() && mouse.pressed(button_pan)`,
/// so setting `modifier_pan: Some(AltLeft)` on its own does NOT add
/// Alt+right-drag - it makes plain middle-drag stop panning and asks for
/// Alt+MIDDLE instead. `orbit_pressed` additionally requires
/// `!modifier_pan.pressed()`, which is the piece that makes this work:
/// with Alt held, moving `button_pan` onto the right button suppresses
/// orbit and enables pan on the SAME button, and with Alt released the
/// binding goes back to plain middle-drag with no modifier.
///
/// Read at drag START only (see [`gate_camera_on_gui`]): swapping the
/// binding under a held button would flip an orbit into a pan mid-gesture.
fn pan_binding(alt_held: bool) -> (MouseButton, Option<KeyCode>) {
    if alt_held {
        (MouseButton::Right, Some(KeyCode::AltLeft))
    } else {
        (MouseButton::Middle, None)
    }
}

/// How the cursor behaves during a camera drag (#1242 f171).
///
/// The pointer is never confined anywhere in the app, and in the BROWSER
/// build that rations the only look-around gesture by screen width: winit
/// derives its web delta from `movementX/Y`, which goes to zero once the
/// OS cursor pins at the screen edge. (On native the deltas are raw
/// `DeviceEvent::MouseMotion` and are not clamped at all - which is the
/// correction the review's own refuter made, and why this is a browser
/// fix wearing native clothes.)
///
/// `Locked` on wasm because `Confined` is not a thing the web backend
/// implements - pointer lock is - and on macOS, whose winit backend has no
/// confinement either (#1754: a hidden pointer mouse look left free walked
/// out of the window, and its next click landed on whatever lay behind);
/// `Confined` on the other natives, which is the gentler of the two and
/// enough, since native motion is already unbounded, and the one X11 has.
/// The cursor is hidden either way: a pointer visibly stuck against the
/// screen edge while the view keeps turning is its own small lie.
fn drag_cursor_grab(dragging: bool) -> (bevy::window::CursorGrabMode, bool) {
    if !dragging {
        return (bevy::window::CursorGrabMode::None, true);
    }
    #[cfg(any(target_arch = "wasm32", target_os = "macos"))]
    let held = bevy::window::CursorGrabMode::Locked;
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    let held = bevy::window::CursorGrabMode::Confined;
    (held, false)
}

/// Our replacement for `bevy_panorbit_camera`'s `bevy_egui` feature (which
/// is deliberately disabled - see Cargo.toml): block camera input while the
/// GUI wants the pointer, EXCEPT that a held right or middle button always
/// controls the camera - an orbit (#702) or pan (#853) must never die
/// because the drag started over (or crossed) an editor window.
/// Scroll-zoom stays blocked while hovering a window on purpose: the wheel
/// is how egui scrolls its own panels.
///
/// KEYBOARD focus is deliberately NOT part of the gate (#1242 f165). It
/// used to be, and it protected nothing: `PanOrbitCamera` is configured
/// with no keyboard bindings at all, while `egui_wants_keyboard_input()`
/// is true for as long as any text field holds focus - anywhere on screen,
/// including with the cursor far out over the 3D world. Chat focuses its
/// input when it opens and re-focuses after every send, so in the app's
/// most common overlay state the wheel simply stopped zooming, with
/// right-drag still working: the failure read as "the wheel is broken".
/// The Alt modifier below is the one keyboard input the camera has, and it
/// is gated by the crate, not by this.
///
/// Mirrors the crate's own two-frame trick: `wants_pointer_input()` flips
/// true one frame late on a click into a window, so both the previous and
/// current frame must be GUI-free before camera input is allowed.
#[allow(clippy::too_many_arguments)]
fn gate_camera_on_gui(
    mut contexts: Query<&mut bevy_egui::EguiContext>,
    mut egui_settings: Query<(Entity, &mut bevy_egui::EguiContextSettings)>,
    mut egui_input: MessageWriter<bevy_egui::input::EguiInputEvent>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut cameras: Query<&mut PanOrbitCamera>,
    mut cursors: Query<&mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    first_person: Option<Res<FirstPerson>>,
    mut prev_gui_wants: Local<bool>,
) {
    // Mouse look holds the pointer for the world (#1754): egui hears none of
    // it, so the hidden pointer cannot hover or click a window, and the
    // camera does not stand down for a window egui still thinks it is over.
    let captured = first_person
        .as_deref()
        .is_some_and(FirstPerson::mouse_look_captured);
    for (entity, mut settings) in egui_settings.iter_mut() {
        if pointer_input_off(&settings) != captured {
            let input = &mut settings.input_system_settings;
            input.run_write_window_pointer_moved_messages = !captured;
            input.run_write_pointer_button_messages = !captured;
            input.run_write_mouse_wheel_messages_system = !captured;
            if captured && let Ok(mut context) = contexts.get_mut(entity) {
                for event in pointer_hand_over(context.get_mut()) {
                    egui_input.write(bevy_egui::input::EguiInputEvent {
                        context: entity,
                        event,
                    });
                }
            }
        }
    }
    let mut gui_wants = false;
    for mut ctx in contexts.iter_mut() {
        let ctx = ctx.get_mut();
        gui_wants |= ctx.egui_wants_pointer_input();
    }
    let gui_wants = gui_wants && !captured;
    let dragging = mouse.any_pressed([MouseButton::Right, MouseButton::Middle]);
    let enable = dragging || (!gui_wants && !*prev_gui_wants);
    *prev_gui_wants = gui_wants;
    // Only while no camera button is down, so a held drag keeps the
    // meaning it started with (#1242 f166).
    let rebind = (!dragging).then(|| {
        pan_binding(keyboard.pressed(KeyCode::AltLeft) || keyboard.pressed(KeyCode::AltRight))
    });
    for mut cam in cameras.iter_mut() {
        // Manual change-detect: writing every frame would dirty the
        // component and defeat the crate's own change tracking.
        if cam.enabled != enable {
            cam.enabled = enable;
        }
        if let Some((button_pan, modifier_pan)) = rebind
            && (cam.button_pan != button_pan || cam.modifier_pan != modifier_pan)
        {
            cam.button_pan = button_pan;
            cam.modifier_pan = modifier_pan;
        }
    }
    // The cursor treatment follows an ENABLED drag: a right-drag that egui
    // owns (resizing a window) must not confine the pointer. Mouse look holds
    // it the same way, for as long as it looks (#1754).
    let (grab, visible) = drag_cursor_grab((dragging && enable) || captured);
    for mut cursor in cursors.iter_mut() {
        if cursor.grab_mode != grab {
            cursor.grab_mode = grab;
        }
        if cursor.visible != visible {
            cursor.visible = visible;
        }
    }
}

/// What egui is told as mouse look turns its pointer input off (#1754), on
/// the frame the switches go: from the next, it hears nothing more of the
/// pointer, so what it last heard would stand for as long as the look lasts.
/// Each button it holds down is let go where the pointer is, so the click
/// that took the pointer back is not a press held for ever; the pointer is
/// gone, so no window shows it hovering, and a click on the world does not
/// read as one on the window egui last saw it over; and a text field gives
/// up the keyboard, which chat would otherwise keep, out of reach of the
/// click that would take it away.
fn pointer_hand_over(egui: &mut bevy_egui::egui::Context) -> Vec<bevy_egui::egui::Event> {
    use bevy_egui::egui::{Event, PointerButton};
    let mut events: Vec<Event> = egui.input(|input| {
        // A button down has a press origin, so this is only none with none.
        let Some(pos) = input.pointer.latest_pos().or(input.pointer.press_origin()) else {
            return Vec::new();
        };
        [
            PointerButton::Primary,
            PointerButton::Secondary,
            PointerButton::Middle,
        ]
        .into_iter()
        .filter(|&button| input.pointer.button_down(button))
        .map(|button| Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: input.modifiers,
        })
        .collect()
    });
    events.push(Event::PointerGone);
    egui.memory_mut(|memory| memory.stop_text_input());
    events
}

/// Whether egui's pointer input is off for a context (#1754): the three
/// switches mouse look turns together, read as one.
fn pointer_input_off(settings: &bevy_egui::EguiContextSettings) -> bool {
    let input = &settings.input_system_settings;
    !input.run_write_window_pointer_moved_messages
        && !input.run_write_pointer_button_messages
        && !input.run_write_mouse_wheel_messages_system
}

/// How (whether) the orbit camera avoids the terrain (#872). Referenced
/// from [`crate::state::LocalSettings`], persisted machine-locally.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum CameraGroundAvoidance {
    /// No clamping - the camera may dip under terrain when orbiting low.
    Off,
    /// Keep the CAMERA's own position above ground + clearance; terrain
    /// between the avatar and the camera may occlude the view but never
    /// pulls the camera in. The default since #872: the original
    /// whole-ray check zoomed in aggressively at near-horizontal pitch
    /// (the focus sits ~1 m over ground, so early ray samples hug the
    /// clearance line) and across intermediate ridges, both with the
    /// camera itself nowhere near the ground.
    #[default]
    CameraOnly,
    /// The pre-#872 behavior: additionally pull in whenever any point of
    /// the focus→camera ray dips under the clearance line, so terrain
    /// never occludes the avatar.
    FullRay,
}

impl CameraGroundAvoidance {
    /// Settings-picker label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::CameraOnly => "Camera",
            Self::FullRay => "Camera + view",
        }
    }
}

/// Distance along a focus→camera ray at which the ray first dips below
/// the ground line, sampled at [`cfg::TERRAIN_CLAMP_SAMPLES`] points and
/// backed off one step; `dist` when the whole ray is clear. Pure over a
/// ground-height closure so it unit-tests without a real heightmap.
fn clamp_distance_along_ray(
    focus: Vec3,
    dir: Vec3,
    dist: f32,
    clearance: f32,
    mut ground_y: impl FnMut(f32, f32) -> f32,
) -> f32 {
    let steps = cfg::TERRAIN_CLAMP_SAMPLES;
    let step = dist / steps as f32;
    for i in 1..=steps {
        let t = step * i as f32;
        let p = focus + dir * t;
        if p.y < ground_y(p.x, p.z) + clearance {
            return (t - step).max(cfg::TERRAIN_CLAMP_MIN_DIST);
        }
    }
    dist
}

/// Largest distance ≤ `dist` at which the CAMERA position itself clears
/// ground + `clearance` (#872, [`CameraGroundAvoidance::CameraOnly`]):
/// walk inward from the desired distance and stop at the first clear
/// sample. A desired position already in the clear returns `dist`
/// untouched - the camera is never pulled in while it has headroom,
/// which is exactly the false positive the whole-ray check suffered.
fn clamp_distance_camera_only(
    focus: Vec3,
    dir: Vec3,
    dist: f32,
    clearance: f32,
    mut ground_y: impl FnMut(f32, f32) -> f32,
) -> f32 {
    let steps = cfg::TERRAIN_CLAMP_SAMPLES;
    let step = dist / steps as f32;
    let mut t = dist;
    while t > cfg::TERRAIN_CLAMP_MIN_DIST {
        let p = focus + dir * t;
        if p.y >= ground_y(p.x, p.z) + clearance {
            return t;
        }
        t -= step;
    }
    cfg::TERRAIN_CLAMP_MIN_DIST
}

/// Pull the camera in along its focus→camera ray when it would dip under
/// the terrain (#853) - orbiting low or zooming out over a slope used to
/// show the world's underside. Runs after `PanOrbitCameraSystemSet` has
/// written the camera `Transform` and only rewrites `translation`:
/// sliding along the ray toward the focus preserves the exact look
/// direction, and the crate recomputes the transform from its own
/// yaw/pitch/radius state next frame, so no feedback loop forms.
fn clamp_camera_to_terrain(
    heightmap: Option<Res<FinishedHeightMap>>,
    settings: Res<crate::state::LocalSettings>,
    beast: Option<Res<BeastFraming>>,
    mut cameras: Query<(&PanOrbitCamera, &mut Transform), IsWorldCamera>,
) {
    let Some(hm) = heightmap else {
        return;
    };
    let mode = settings.camera_ground_avoidance;
    if mode == CameraGroundAvoidance::Off {
        return;
    }
    for (cam, mut tf) in cameras.iter_mut() {
        let clear = clear_of_terrain(
            cam.focus,
            tf.translation,
            &settings,
            &hm,
            BeastFraming::eyes_of(beast.as_deref()),
        );
        // Written only when it moves, as before: a write stamps the change
        // tick whether or not the value changed.
        if clear != tf.translation {
            tf.translation = clear;
        }
    }
}

/// Where an orbit camera at `translation` around `focus` may stand, under
/// the ground-avoidance the player chose: slid in along its focus ray until
/// it clears the terrain, or left where it is. The one rule for the player's
/// camera and for any view that has to stand where the player's would - the
/// agent's third-person snapshot (#1420). Under the open sky, that is: indoors
/// a roof decides instead (`under_a_roof`, #2109), and the snapshot asks it too.
///
/// `beast_eyes` is how high over its feet a four-legged beast's or a winged
/// body's eyes stand, and None for every other body ([`BeastFraming::eyes_of`]).
pub(crate) fn clear_of_terrain(
    focus: Vec3,
    translation: Vec3,
    settings: &crate::state::LocalSettings,
    hm: &FinishedHeightMap,
    beast_eyes: Option<f32>,
) -> Vec3 {
    // Sanitized here rather than trusting the prefs file: a hand-edited
    // clearance of NaN/negative would otherwise poison every clamp.
    let clearance = ground_clearance(settings.camera_ground_clearance_m, beast_eyes);
    let offset = translation - focus;
    let dist = offset.length();
    if dist <= cfg::TERRAIN_CLAMP_MIN_DIST {
        return translation;
    }
    let dir = offset / dist;
    let ground = |x: f32, z: f32| hm.world_height_at(x, z);
    let clamped = match settings.camera_ground_avoidance {
        CameraGroundAvoidance::Off => dist,
        CameraGroundAvoidance::CameraOnly => {
            clamp_distance_camera_only(focus, dir, dist, clearance, ground)
        }
        CameraGroundAvoidance::FullRay => {
            clamp_distance_along_ray(focus, dir, dist, clearance, ground)
        }
    };
    if clamped < dist {
        focus + dir * clamped
    } else {
        translation
    }
}

/// How far over the ground the orbit keeps its camera (#1804): the player's
/// setting, and for a four-legged beast or a winged body (#1880) no more than
/// its own eyes' height.
///
/// A focus under the clearance line is one the rule cannot serve. Every ray
/// from it starts under the line: the whole-ray check stops at its first
/// sample, and the camera-only one finds no clear point near the level. A
/// default cat's eyes are 0.6 m up, under the default metre, and its camera
/// jumped from its 5 m rest to the clamp's 1 m on any pitch under about 5
/// degrees, and sat at 1 m at every pitch under the whole-ray setting.
fn ground_clearance(setting: f32, beast_eyes: Option<f32>) -> f32 {
    let clearance = setting.clamp(0.0, 50.0);
    beast_eyes.map_or(clearance, |eyes| clearance.min(eyes.max(0.0)))
}

/// The camera the player looks through - the one that means "the camera"
/// everywhere else in the crate (#1300).
///
/// Every system that asks where the view is - movement's forward vector,
/// the gizmo's pick ray, a nametag's projection, the drop raycast, the
/// skybox and cloud deck that follow the eye - used to identify it as
/// `With<Camera3d>`, which was correct only for as long as the app had
/// exactly ONE `Camera3d`. #1288's item preview added a second, and
/// **every one of those queries broke at once and silently**: eleven of
/// them resolve with `single()`, which then returns `Err(MultipleEntities)`
/// and falls through to a default - so avatar movement quietly switched
/// from camera-relative to absolute world axes, and the scene context menu
/// stopped opening at all.
///
/// So the identification is positive now: a query names this marker, and a
/// camera that is not the player's view cannot answer by accident. The
/// rule is enforced by the `every_camera_query_says_which_camera` scan -
/// which exists because the failure mode here is a silent fallback, not a
/// panic, and a third camera would have cost another sitting to find.
///
/// The same accident has a second face (#1317). bevy_egui, left to its
/// default, hangs its primary context on the FIRST camera it meets, and
/// with two cameras spawning in `Startup` that is a coin toss the wasm
/// build lost: egui drew through the inactive preview camera, and every
/// login surface vanished without an error. So the egui context is named
/// on this camera's spawn as well, and [`egui_global_settings`] turns the
/// automatic pick off.
#[derive(Component)]
pub struct WorldCamera;

/// Query filter for "the player's view": [`WorldCamera`] and nothing else.
///
/// An alias rather than the pair spelled out at each of the twelve call
/// sites, because clippy's `type_complexity` is right about what those
/// signatures had become - and because one name is one place to change if
/// the app ever grows a second legitimate world view (a portal, a
/// mirror). Compose it where a site needs more:
/// `(IsWorldCamera, Without<SkyBox>)`.
pub type IsWorldCamera = (With<Camera3d>, With<WorldCamera>);

/// bevy_egui's global settings, with its automatic primary-context pick
/// turned OFF (#1317).
///
/// The default hands `PrimaryEguiContext` to the first entity an
/// `Added<Camera>` query yields on the first frame. This crate spawns two
/// cameras in `Startup` with no ordering between them - the world camera
/// below and #1288's item-preview camera - so which one egui draws through
/// was decided by archetype order. Native usually got the world camera; the
/// wasm build got the preview camera, which starts inactive, so bevy_egui
/// dropped the view before its pass ever ran. Nothing panicked and nothing
/// logged: the UI systems kept running, laid out for a 256 px screen, and
/// drew into nowhere. Two sessions went into finding that.
///
/// The remedy bevy_egui documents is the one applied: no automatic pick,
/// and [`PrimaryEguiContext`] spelled out on the camera that means it. The
/// other half - a camera spawn is explicit about egui or gets none - is
/// held by `the_world_camera_owns_the_egui_context_whichever_camera_spawns_first`.
pub fn egui_global_settings() -> EguiGlobalSettings {
    EguiGlobalSettings {
        auto_create_primary_context: false,
        ..default()
    }
}

/// The world camera's perspective lens: Bevy's default 45 degrees, its far
/// plane past anything a world draws ([`cfg::FAR_PLANE_M`]).
pub(crate) fn perspective_lens() -> PerspectiveProjection {
    PerspectiveProjection {
        fov: crate::basis::view::LENS_FOV,
        far: cfg::FAR_PLANE_M,
        ..default()
    }
}

/// How tall a slice of the world [`perspective_lens`] shows a metre in
/// front of it (#1603): `2 tan(fov / 2)`, 0.83 for Bevy's 45 degrees.
fn height_per_metre() -> f32 {
    2.0 * (PerspectiveProjection::default().fov / 2.0).tan()
}

/// The world camera's orthographic lens (#1603), framing at its focus what
/// [`perspective_lens`] frames from `distance` away: its `scale` IS that
/// distance. `bevy_panorbit_camera` writes an orthographic camera's orbit
/// radius into its scale, so the radius keeps its meaning under either
/// lens - the zoom limits, the shadow reach and the AI agent's camera
/// commands with it - and a switch between the lenses keeps the view.
pub(crate) fn orthographic_lens(distance: f32) -> OrthographicProjection {
    OrthographicProjection {
        near: -cfg::ORTHO_BACK_SHARE * distance,
        far: cfg::FAR_PLANE_M,
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: height_per_metre(),
        },
        scale: distance,
        ..OrthographicProjection::default_3d()
    }
}

/// Give the world camera the lens the player chose (#1603): perspective, or
/// [`orthographic_lens`] at the orbit's radius, under which the orbit may
/// look no less than [`cfg::ORTHO_PITCH_LOWER_LIMIT`] down - the crate eases
/// a lower pitch up to it. Runs before the orbit crate, which lays the new
/// lens out on the same frame (`force_update`). Writes nothing while the
/// lens already matches.
///
/// The eyes see through the perspective lens whatever the setting, from the
/// moment they are asked for until the camera is whole round the orbit again
/// (#1745), and may look up to [`cfg::FIRST_PERSON_PITCH_LOWER_LIMIT`]; the
/// orbit's own floor comes back as they leave, so the orbit eases out of a
/// look up on the way.
fn follow_projection_setting(
    settings: Res<crate::state::LocalSettings>,
    first_person: Option<Res<FirstPerson>>,
    mut cameras: Query<(&mut Projection, &mut PanOrbitCamera), IsWorldCamera>,
) {
    let eyes = first_person.as_deref().is_some_and(FirstPerson::engaged);
    let looking = first_person
        .as_deref()
        .is_some_and(|fp| fp.view() == CameraView::Eyes);
    let orthographic = settings.orthographic_camera && !eyes;
    let pitch_floor = if looking {
        cfg::FIRST_PERSON_PITCH_LOWER_LIMIT
    } else if orthographic {
        cfg::ORTHO_PITCH_LOWER_LIMIT
    } else {
        crate::basis::view::PITCH_LOWER_LIMIT
    };
    for (mut projection, mut orbit) in cameras.iter_mut() {
        if orbit.pitch_lower_limit != Some(pitch_floor) {
            orbit.pitch_lower_limit = Some(pitch_floor);
            orbit.force_update = true;
        }
        if matches!(*projection, Projection::Orthographic(_)) == orthographic {
            continue;
        }
        let radius = orbit.radius.unwrap_or(crate::basis::view::ORBIT_RADIUS);
        *projection = if orthographic {
            Projection::Orthographic(orthographic_lens(radius))
        } else {
            Projection::Perspective(perspective_lens())
        };
        orbit.force_update = true;
    }
}

/// Stand an orthographic world camera where a perspective one framing the
/// same view would stand (#1603): its lens's scale - the orbit's radius -
/// from its focus, back along its view. The orbit crate parks an
/// orthographic camera halfway to its far plane, kilometres off, and every
/// distance taken from the camera would follow it there: draw distances,
/// the hair's far tier, the fog, the shadow cascades, the listening ear.
///
/// Only a camera FARTHER than that from its focus is moved: the crate has
/// just parked it, having moved. One nearer is where the terrain clamp
/// pulled it in, as a perspective camera stays pulled in until the orbit
/// next moves. The lens's near plane follows its scale, which the crate
/// writes and leaves the near plane behind ([`cfg::ORTHO_BACK_SHARE`]).
/// Writes only what moved.
fn stand_orthographic_camera(
    mut cameras: Query<(&PanOrbitCamera, &mut Projection, &mut Transform), IsWorldCamera>,
) {
    for (orbit, mut projection, mut transform) in cameras.iter_mut() {
        let Projection::Orthographic(lens) = &*projection else {
            continue;
        };
        let scale = lens.scale;
        let near = -cfg::ORTHO_BACK_SHARE * scale;
        let stale_near = lens.near != near;
        if stale_near && let Projection::Orthographic(lens) = &mut *projection {
            lens.near = near;
        }
        if transform.translation.distance(orbit.focus) > scale + 1e-3 {
            transform.translation = orbit.focus + transform.rotation * Vec3::Z * scale;
        }
    }
}

/// The world camera's atmospheric haze at the config defaults - what the
/// camera spawns with before the first room's `Environment` re-tints it
/// (`world_builder::compile::apply_environment_state` patches every
/// `DistanceFog` it finds). Shared with the headless render tool's `--world`
/// camera, so a world sheet starts from the same air the game does.
pub(crate) fn default_distance_fog() -> DistanceFog {
    let fc = crate::basis::fog::COLOR;
    DistanceFog {
        color: Color::srgba(fc[0], fc[1], fc[2], fc[3]),
        directional_light_color: Color::srgba(
            crate::basis::fog::DIRECTIONAL_LIGHT_COLOR[0],
            crate::basis::fog::DIRECTIONAL_LIGHT_COLOR[1],
            crate::basis::fog::DIRECTIONAL_LIGHT_COLOR[2],
            crate::basis::fog::DIRECTIONAL_LIGHT_COLOR[3],
        ),
        directional_light_exponent: crate::basis::fog::DIRECTIONAL_LIGHT_EXPONENT,
        falloff: FogFalloff::from_visibility_colors(
            crate::basis::fog::VISIBILITY,
            Color::srgb(
                crate::basis::fog::EXTINCTION_COLOR[0],
                crate::basis::fog::EXTINCTION_COLOR[1],
                crate::basis::fog::EXTINCTION_COLOR[2],
            ),
            Color::srgb(
                crate::basis::fog::INSCATTERING_COLOR[0],
                crate::basis::fog::INSCATTERING_COLOR[1],
                crate::basis::fog::INSCATTERING_COLOR[2],
            ),
        ),
    }
}

/// The tone curve every camera Overlands draws through takes (#1576).
///
/// Bevy's default, `TonyMcMapface`, samples a lookup table that ships only
/// with Bevy's `tonemapping_luts` feature; without the feature a camera left
/// on the default draws Bevy's placeholder instead of the world. The tables
/// cost the web bundle 918 KB raw and 627 KB gzipped, so they went (owner's
/// decision of 2026-11-08, judged on four worlds rendered under each
/// operator), and every camera names this operator instead:
/// `SomewhatBoringDisplayTransform`, Tony's LUT-free sibling by the same
/// author, which sat within a few levels of Tony's mean brightness in every
/// world and kept its highlights as crisp.
///
/// Spawn a camera with it in the same bundle as its `Camera3d`:
/// `every_spawned_camera_names_the_tone_curve` reads the crate for one that
/// does not.
pub(crate) const TONEMAPPING: Tonemapping = Tonemapping::SomewhatBoringDisplayTransform;

/// How the desktop's cameras hand their draws to the graphics card (#2065):
/// one by one, not through Bevy's indirect mode.
///
/// On a card that can, Bevy moves the sorting and culling of draws onto the
/// GPU. That pays where many meshes share few materials. A world here is the
/// opposite - thousands of parts, nearly each with a material of its own - so
/// nearly every bin holds one mesh, and the mode's bookkeeping per bin costs
/// several times the drawing itself. Measured on 2026-12-24 in the render
/// tool at 1080p (RTX 5080, runs taken in turns): reeve's street 28 to 32 ms
/// a frame with it and 6 to 7 without, jink's 52 to 55 and 14, with the same
/// picture. Bevy's own note on the component says it "generally reduces
/// rendering performance"; measure again before believing either on a new
/// Bevy.
///
/// Spawn a camera with it in the same bundle as its `Camera3d`: Bevy leaves
/// adding it later undefined. The browser builds never run the indirect mode,
/// so there it is nothing.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn direct_draws() -> bevy::render::view::NoIndirectDrawing {
    bevy::render::view::NoIndirectDrawing
}

/// Nothing: no browser build draws indirectly. See the desktop's.
#[cfg(target_arch = "wasm32")]
pub(crate) fn direct_draws() {}

/// How a world camera smooths its edges (#1669).
///
/// Native and the WebGPU build (#1670) draw Bevy's 4x MSAA. The WebGL2
/// build cannot: WebGL2's `glow` backend has no `tex_storage_2d_multisample`
/// entrypoint, so `Msaa::Sample4` panics during render-target allocation on
/// the first frame (glow-0.16.0/.../web_sys.rs: "Tex storage 2D multisample
/// is not supported"). Until #1669 it drew with no smoothing at all, every
/// edge stair-stepped; it runs FXAA now, one post-process pass after
/// tonemapping that WebGL2 can run. bevy_egui draws after the 3D
/// post-process set, so FXAA never softens the interface. [`Self::Off`] is
/// the old web look, kept so the render tool can show what changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EdgeSmoothing {
    /// 4x multisampling.
    Msaa,
    /// Fast approximate anti-aliasing, a post-process pass.
    Fxaa,
    /// None: the render tool's picture of the web build before #1669, so
    /// it exists only where the render tool does.
    #[cfg(not(target_arch = "wasm32"))]
    Off,
}

impl EdgeSmoothing {
    /// What this build's world camera uses: FXAA on the WebGL2 build, MSAA
    /// everywhere else.
    pub(crate) const BUILD: Self = if cfg!(webgl2) { Self::Fxaa } else { Self::Msaa };

    /// The camera components that select it.
    pub(crate) fn components(self) -> (Msaa, Fxaa) {
        let fxaa = |enabled| Fxaa {
            enabled,
            ..default()
        };
        match self {
            Self::Msaa => (Msaa::Sample4, fxaa(false)),
            Self::Fxaa => (Msaa::Off, fxaa(true)),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Off => (Msaa::Off, fxaa(false)),
        }
    }
}

fn spawn_orbit_camera(mut commands: Commands) {
    let pos = cfg::INITIAL_POS;
    commands.spawn((
        Camera3d::default(),
        TONEMAPPING,
        direct_draws(),
        WorldCamera,
        // #1317: the primary egui context lives HERE, by name. See
        // `egui_global_settings` for why it must not be left to bevy_egui.
        PrimaryEguiContext,
        // MSAA, or FXAA on the WebGL2 build - see [`EdgeSmoothing`].
        EdgeSmoothing::BUILD.components(),
        // Bevy's default perspective far plane is 1000 m, which clips the
        // cloud-deck plane (at altitude ~250 m, half-extent 4 km and more,
        // #1673) before the shader's horizon-fade has a chance to dissolve
        // it. The
        // projection is infinite reverse-Z, so the far plane bounds
        // frustum culling only and costs no depth precision; see
        // `FAR_PLANE_M`.
        Projection::from(perspective_lens()),
        // Opaque depth prepass. The transparent water material is
        // `AlphaMode::Blend` and keeps `enable_prepass() -> false`, so
        // it never *writes* prepass depth (writing it would occlude
        // every fragment the main pass blends underneath). It only
        // *reads* this opaque-geometry depth texture, to resolve the
        // water-to-bottom distance for the shoreline-foam band (#257).
        // Cost: opaque scene geometry now runs a depth-only pre-pass;
        // non-water materials are otherwise visually unchanged.
        //
        // WebGL2 caveat: enabling the prepass also defines `DEPTH_PREPASS`
        // for the main-pass PBR shaders, and Bevy's prepass-depth read
        // path uses `textureLoad` on a depth texture - which naga's GLSL
        // backend rejects with "WGSL `textureLoad` from depth textures is
        // not supported in GLSL", panicking pipeline creation for every
        // alpha-blend PBR material (cloud, water). The shoreline-foam
        // block in water.wesl is the only consumer in this codebase and
        // is already `@if(DEPTH_PREPASS)`-guarded, so omitting the
        // component on the WebGL2 build cleanly disables the feature -
        // shore foam is the only visual loss there, and only on water
        // bodies whose room record sets `shore_foam_width > 0`. The WebGPU
        // build compiles WGSL as WGSL and keeps it (#1670).
        #[cfg(not(webgl2))]
        DepthPrepass,
        GizmoCamera,
        PanOrbitCamera {
            radius: Some(crate::basis::view::ORBIT_RADIUS),
            pitch: Some(crate::basis::view::ORBIT_PITCH),
            button_orbit: MouseButton::Right,
            // Re-bound per frame by `gate_camera_on_gui` so Alt+right-drag
            // pans too (#1242 f166) - this is the no-modifier resting
            // state it returns to.
            button_pan: MouseButton::Middle,
            // Two fingers on a trackpad are the other half of the same
            // gap: without this a laptop had middle-drag pan it could not
            // perform AND no pinch zoom.
            trackpad_pinch_to_zoom_enabled: true,
            // Zoom + pitch envelope (#853): without limits the wheel
            // could zoom through the avatar or out past the fog, and a
            // low orbit dived straight under the ground plane (the
            // terrain clamp handles the slope-dependent remainder).
            zoom_lower_limit: cfg::ZOOM_LOWER_LIMIT,
            zoom_upper_limit: Some(cfg::ZOOM_UPPER_LIMIT),
            pitch_lower_limit: Some(crate::basis::view::PITCH_LOWER_LIMIT),
            pitch_upper_limit: Some(crate::basis::view::PITCH_UPPER_LIMIT),
            ..default()
        },
        Transform::from_xyz(pos[0], pos[1], pos[2]).looking_at(Vec3::ZERO, Vec3::Y),
        default_distance_fog(),
        // The room's sky lights the world through this camera (#1680).
        crate::sky_light::SkyLit,
        Bloom::NATURAL, // Enable Bloom
        // Spatial-audio listener for every positional voice (#262); inert
        // for non-spatial audio, so this is purely additive.
        camera_listener(),
    ));
}

/// The world camera draws nothing: the loading page covers its view.
#[derive(Component)]
struct Resting;

/// Draw nothing behind the loading page while the world is being built
/// (#2066).
///
/// The page is opaque, and the camera has to stay active because the page is
/// drawn through it. So the half-built world was drawn in full under it, about
/// 1,100 draws a frame in hypha's, and every one of them was time the
/// building did not get. An empty set of layers keeps the camera and leaves
/// it nothing to draw - no light meets it either, so no shadows.
///
/// Until the world is built, and no longer: once
/// [`WorldCompiled`](crate::world_builder::WorldCompiled) stands the world is
/// drawn behind the page again, at least for the frame in which the gate sees
/// it, and that frame is where the browser compiles most of the graphics
/// programs - behind the page, not in front of the visitor.
///
/// A world built ahead of its visit is on show already, with no page over it.
fn rest_behind_loading_page(
    mut commands: Commands,
    state: Res<State<AppState>>,
    compiled: Option<Res<crate::world_builder::WorldCompiled>>,
    ahead: Option<Res<crate::attract::ahead::BuiltAhead>>,
    cameras: Query<(Entity, Has<Resting>), With<WorldCamera>>,
) {
    let on_show = ahead.is_some_and(|ahead| ahead.is_in_view());
    let covered = *state.get() == AppState::Loading && compiled.is_none() && !on_show;
    for (camera, resting) in &cameras {
        // The world camera carries no layers of its own to give back.
        match (covered, resting) {
            (true, false) => {
                commands
                    .entity(camera)
                    .insert((Resting, RenderLayers::none()));
            }
            (false, true) => {
                commands.entity(camera).remove::<(Resting, RenderLayers)>();
            }
            _ => {}
        }
    }
}

/// The camera's spatial listener: ears a head-width apart (Bevy's 4 m default
/// over-pans), handed to rodio the other way round (#1561).
///
/// rodio 0.22's `Spatial`, the source bevy_audio plays every positional voice
/// through, gives the larger gain to the ear FARTHER from the sound (its
/// `source/spatial.rs`, the two `*_diff_modifier`s). Given the ears the right
/// way round, every construct hum, engine and contact cue on the listener's
/// right played up to 6 dB louder on its left. Given them swapped, each sound
/// is back on its own side by the same margin. 0.22.2 is rodio's latest
/// release; were it to fix the sign, the swap would mirror every sound again,
/// and `a_sound_on_the_right_is_louder_in_the_right_ear`, which plays a tone
/// through rodio's own `Spatial`, fails then.
pub(crate) fn camera_listener() -> SpatialListener {
    let mut listener = SpatialListener::new(audio_cfg::LISTENER_EAR_GAP);
    std::mem::swap(
        &mut listener.left_ear_offset,
        &mut listener.right_ear_offset,
    );
    listener
}

/// Keep the orbit camera glued to the local chassis.
///
/// Reads the chassis `Transform`, not `GlobalTransform` (#670): the root
/// is parentless, and the avatar's interpolation easing writes the
/// smoothed pose to `Transform` in `RunFixedMainLoop`, before `Update`,
/// so this system sees the *same-frame eased* pose. `GlobalTransform` is
/// only refreshed by `PostUpdate` propagation (and by Avian just before
/// each fixed step), so it lags a frame and its staleness oscillates at
/// the fixed-vs-refresh beat - feeding it into the focus lerp was the
/// rubber-band half of the own-avatar stutter.
///
/// While the eyes ride a vehicle (#1745) the orbit stops following its turns:
/// the camera turns with the vehicle itself, and the orbit's yaw is how far
/// the head is turned on it.
///
/// **A landing stands the camera behind the body** (#1785). When the world
/// sets the body down facing a way it chose ([`crate::player::FacingSet`]) -
/// entering a world, after the login or through a gateway, or back at its
/// landing - the orbit cuts to the rest radius and pitch behind it, its
/// focus on the body, so the first frame looks the way the landing looks
/// rather than wherever the last world, or the login backdrop's slow orbit,
/// left the camera - at the landing's own pitch where it sets one (#1777), so
/// a seeded world's landmark stands whole in the frame. Looking out of the
/// eyes, the eyes turn instead
/// (`first_person`). A vehicle's turn to the new heading is not inherited
/// as a turn of the vehicle's own: the follow waits for the body to reach
/// it ([`crate::player::LandingWait`]).
///
/// The heading is the body's as it was set down, and a body set down on a
/// slope is tilted onto it: on steep ground its heading - and so the
/// camera - is a few degrees off the landing's own yaw (6 at a 36 degree
/// slope).
///
/// **A four-legged beast and a winged body are framed by their own size**
/// (#1804, #1880): the focus at its eye height and a landing's radius its own
/// ([`BeastOrbit`], [`framed_by_size`]). Everyone else's focus is the chassis
/// origin itself and their radius [`crate::basis::view::ORBIT_RADIUS`], through no arithmetic
/// at all.
///
/// **A body in flight** (#1861) is followed as a vehicle is, its focus height
/// damped, and eased back down to the body after a landing rather than cut to
/// it ([`AirFocus::focus_y`], #1880); a body moved and set down is framed
/// where it arrives.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn follow_local_player(
    player_query: Query<
        (
            Entity,
            &Transform,
            Option<&VehicleChassis>,
            Option<&crate::player::Flight>,
        ),
        With<LocalPlayer>,
    >,
    mut camera_query: Query<&mut PanOrbitCamera>,
    first_person: Option<Res<FirstPerson>>,
    record: Option<Res<crate::state::LiveAvatarRecord>>,
    rigs: Query<(&ChildOf, &bevy_symbios_avatar::AvatarBody), With<crate::player::RiggedRoot>>,
    framing: Option<ResMut<BeastFraming>>,
    mut facings: MessageReader<crate::player::FacingSet>,
    crossed: Option<MessageReader<crate::crossing::CrossedOver>>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut followed: Local<Followed>,
) {
    let Ok((player, player_tf, vehicle, flight)) = player_query.single() else {
        return;
    };
    // A winged body off its feet (#1861) is framed as a vehicle is: the orbit
    // follows its heading, a chase framing, and its focus rides out the bob
    // of its beats.
    let flying = flight.is_some_and(|flight| flight.mode().airborne());
    let Ok(mut cam) = camera_query.single_mut() else {
        return;
    };
    let riding = first_person
        .as_deref()
        .is_some_and(FirstPerson::rides_vehicle);
    // Through an opening (#2101) the camera goes with the body: as far off, on
    // the same side, with whatever it still had to ease. Eyes that ride a
    // vehicle have turned with it already.
    // Out of a journey the body was parked meanwhile, and the focus on its way
    // there: it stands on the body at once.
    let mut landed = false;
    if let Some(mut crossed) = crossed {
        for over in crossed.read() {
            landed |= over.landed;
            if !riding {
                cam.target_yaw += over.yaw;
                cam.yaw = cam.yaw.map(|yaw| yaw + over.yaw);
            }
            cam.focus = over.carry(cam.focus);
            cam.force_update = true;
            followed.prev_yaw = followed.prev_yaw.map(|yaw| yaw + over.yaw);
            followed.air.raised(over.to.y - over.from.y);
        }
    }
    let beast = record
        .as_deref()
        .and_then(|record| framed_by_size(&record.0))
        .map(|(p, kind)| {
            // The built body's eyes, once it is the body the record wears -
            // read off the rig, as the player reads what is drawn: until then
            // the person it was in the editor, or the stand-in, says nothing,
            // and nor does a winged body an older cached worker drew as the
            // stand-in person.
            let eyes = rigs
                .iter()
                .find(|(parent, body)| {
                    parent.parent() == player
                        && RiggedKind::of_rig(&body.avatar.rig).same_body(kind)
                })
                .and_then(|(_, body)| first_person::rest_eye_line(&body.avatar));
            BeastOrbit::of(p, eyes.map(|eyes| eyes.y))
        });
    if let Some(mut framing) = framing
        && framing.0 != beast
    {
        framing.0 = beast;
    }
    let mut focus = match beast {
        Some(beast) => player_tf.translation + Vec3::Y * beast.lift,
        None => player_tf.translation,
    };
    // A body set down somewhere new is framed where it arrives, whatever
    // height its flight's focus stood at (#1880).
    let set_down = facings.read().last().copied();
    if set_down.is_some() || landed {
        followed.air.arrived();
    }
    let mode = flight.map_or(crate::player::FlightMode::Ground, |flight| flight.mode());
    focus.y = followed.air.focus_y(mode, focus.y, time.delta_secs());
    cam.target_focus = focus;
    if landed {
        cam.focus = focus;
    }

    if let Some((yaw, pitch)) = set_down.and_then(|set| yaw_behind(set.0).map(|yaw| (yaw, set.1))) {
        // The eyes turn themselves (#1750) - while they look; on the way
        // back out of them the orbit is the camera's again.
        let eyes = first_person
            .as_deref()
            .is_some_and(|fp| fp.view() == CameraView::Eyes);
        if !eyes {
            let yaw = first_person::near_turn(yaw, cam.target_yaw);
            // At the landing's own pitch where it sets one (#1777).
            let pitch = pitch.unwrap_or(crate::basis::view::ORBIT_PITCH);
            cam.yaw = Some(yaw);
            cam.target_yaw = yaw;
            cam.pitch = Some(pitch);
            cam.target_pitch = pitch;
            let radius = beast.map_or(crate::basis::view::ORBIT_RADIUS, |beast| beast.radius);
            cam.radius = Some(radius);
            cam.target_radius = radius;
            cam.focus = focus;
            cam.force_update = true;
        }
        followed.landing = Some(crate::player::LandingWait::new(yaw));
    }

    // Only inherit yaw when driving a vehicle preset (hover-boat, airplane,
    // helicopter, car). On the humanoid preset the physics body never
    // rotates, and we want the mouse to orbit freely without snapping when
    // the visual rig turns to face movement.
    //
    // Heading comes from the projected forward vector, not
    // `to_euler(YXZ)` (#853): the Euler yaw term degenerates at pitch
    // ±90°, so an airplane loop used to whip the camera π at the
    // vertical. Near the pole the projection has no magnitude and the
    // heading is genuinely undefined - freeze yaw inheritance there
    // (keep `prev_yaw`) and resume accumulating once the nose comes back
    // down; a full loop then contributes its true net yaw instead of a
    // flip.
    if (vehicle.is_some() || flying) && !riding {
        let fwd = player_tf.rotation * Vec3::NEG_Z;
        if fwd.y.abs() <= cfg::YAW_FREEZE_FORWARD_Y {
            let vehicle_yaw = (-fwd.x).atan2(-fwd.z);
            match followed.landing.as_mut() {
                // Set down facing a new way: the chassis reaches its set
                // rotation at its next physics step, and nothing it turns
                // through on the way is the vehicle's own turning.
                Some(set) => {
                    let there = (first_person::near_turn(vehicle_yaw, set.yaw) - set.yaw).abs()
                        <= LANDED_WITHIN;
                    let over = set.tick(time.delta_secs(), fixed.timestep().as_secs_f32());
                    if there || over {
                        followed.landing = None;
                    }
                }
                None => {
                    if let Some(prev) = followed.prev_yaw {
                        let delta = {
                            use std::f32::consts::{PI, TAU};
                            let d = (vehicle_yaw - prev).rem_euclid(TAU);
                            if d > PI { d - TAU } else { d }
                        };
                        cam.target_yaw += delta;
                    }
                }
            }
            followed.prev_yaw = Some(vehicle_yaw);
        }
    } else {
        *followed = Followed {
            air: followed.air,
            ..Followed::default()
        };
    }
}

/// How long (s) a flying body's focus takes to follow its height (#1861): a
/// beat lifts the body a few centimetres and lets it sink back three times a
/// second, and a camera that followed each would bob with it, where a climb
/// or a dive - seconds long - it follows within a few frames.
const FLAP_FOCUS_LAG_S: f32 = 0.2;

/// The focus height a flying body's camera moves to over `dt` seconds, from
/// `was` toward the body's `now` ([`FLAP_FOCUS_LAG_S`]).
fn flap_damped(was: f32, now: f32, dt: f32) -> f32 {
    was + (now - was) * flap_follow(dt)
}

/// The share of the way to the body's height a flying body's focus closes in
/// `dt` seconds ([`FLAP_FOCUS_LAG_S`]).
fn flap_follow(dt: f32) -> f32 {
    1.0 - (-dt / FLAP_FOCUS_LAG_S).exp()
}

/// How near the body's own height (m) a landed focus counts as there, and
/// stops easing (#1880).
const LANDED_FOCUS_WITHIN: f32 = 1e-3;

/// The most a landing's lag (m) is eased rather than cut (#1880). The damping
/// lags a fifth of a second of a descent, and a landing's quarter second
/// settling (`flight::LAND_S`), the body still, takes all but 29% of that off
/// before it stands: 2.5 m left is a descent of over 40 m/s, far faster than
/// a flight comes down onto a top. A focus farther off is a body moved, not
/// landed.
const LANDED_LAG_MAX_M: f32 = 2.5;

/// The local body's framing by its own size (#1804, #1880): the on-foot
/// preset of a four-legged beast or a winged body, of any family, and the
/// kind its built body has to be for its eyes to be read - `None` for a
/// person, a vehicle and a body the record does not resolve yet. A bird-led
/// body stands upright as a person does, but at 0.67 m an owl framed as one
/// was a speck at the focus of a person's 12 m orbit, centred on its chassis
/// and not its eyes.
fn framed_by_size(
    record: &crate::pds::AvatarRecord,
) -> Option<(&crate::pds::HumanoidParams, RiggedKind)> {
    use crate::pds::avatar::locomotion::{beast_on_foot, winged_on_foot};
    beast_on_foot(record)
        .map(|p| (p, RiggedKind::Beast))
        .or_else(|| {
            winged_on_foot(record)
                .map(|p| (p, RiggedKind::Winged(symbios_avatar::WingedFamily::Bird)))
        })
}

/// How the orbit frames a four-legged beast (#1804, owner decision D5), and a
/// winged body of any family (#1880).
///
/// A person is framed by the chassis, whose origin is their middle. A beast's
/// lies in the capsule on the ground under its trunk (#1802), under 20 cm up
/// on a dog, so the focus is lifted to where the body looks from. A winged
/// body's is in a capsule a bat or a glider lies in as a beast does, or a
/// bird stands up in as tall as it is, its eyes near the top: either way
/// the focus is lifted to its eyes, and its radius is its own height's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BeastOrbit {
    /// How far the focus stands over the chassis' origin (m): its eyes, level
    /// with them over the chassis rather than out at the head, so a turn on
    /// the spot does not swing the view round the nose. At rest: the pose's
    /// bob and a sit's drop are not the camera's.
    lift: f32,
    /// Where a landing rests the camera (m), [`beast_rest_radius`].
    radius: f32,
    /// How high its eyes stand over its feet (m), [`ground_clearance`]'s
    /// ceiling.
    eyes: f32,
}

impl BeastOrbit {
    /// The framing of the beast or winged body `p` carries, whose eyes stand
    /// `eyes` over its feet - None until its body is built, when they are
    /// taken at its back's height, or a standing bird's crown
    /// ([`crate::pds::HumanoidParams::stand_height`]), the nearest thing the
    /// record knows. The chassis' origin is the capsule's middle, half its
    /// height over the feet, lying or standing.
    fn of(p: &crate::pds::HumanoidParams, eyes: Option<f32>) -> Self {
        let eyes = eyes.unwrap_or_else(|| p.stand_height());
        Self {
            lift: eyes - p.total_height() / 2.0,
            radius: beast_rest_radius(p.stand_height()),
            eyes,
        }
    }
}

/// Where the orbit rests round a beast standing `height` tall (m): the 12 m a
/// person of [`cfg::ORBIT_RADIUS_STATURE`] rests at, in proportion, from
/// [`cfg::BEAST_ORBIT_RADIUS_MIN`] to [`crate::basis::view::ORBIT_RADIUS`]. The height is the
/// body's own ([`crate::pds::HumanoidParams::stand_height`]), never its lying
/// capsule's, which is only its trunk's depth.
fn beast_rest_radius(height: f32) -> f32 {
    (crate::basis::view::ORBIT_RADIUS * height / cfg::ORBIT_RADIUS_STATURE).clamp(
        cfg::BEAST_ORBIT_RADIUS_MIN,
        crate::basis::view::ORBIT_RADIUS,
    )
}

/// The local body's framing while it is a four-legged beast or a winged body,
/// and None for everyone else (#1804, #1880): written by
/// [`follow_local_player`], and read where the orbit's camera is kept off the
/// ground, which is told nothing else about the body.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct BeastFraming(pub(crate) Option<BeastOrbit>);

impl BeastFraming {
    /// How high the local beast's or winged body's eyes stand over its feet,
    /// for [`clear_of_terrain`]: None for any other body, and where no framing
    /// is kept.
    pub(crate) fn eyes_of(framing: Option<&Self>) -> Option<f32> {
        framing
            .and_then(|framing| framing.0)
            .map(|beast| beast.eyes)
    }
}

/// A framing whose eyes stand `eyes` over the feet, for a test.
#[cfg(test)]
pub(crate) fn beast_framing_for_tests(eyes: f32) -> BeastFraming {
    BeastFraming(Some(BeastOrbit {
        lift: eyes,
        radius: 5.0,
        eyes,
    }))
}

/// What the follow carries from one frame to the next: the vehicle's
/// heading last frame, whose turn since it inherits, a landing it waits to
/// see the body reach (#1785), and the eased focus height of a body flying
/// or just down from a flight.
#[derive(Default)]
struct Followed {
    prev_yaw: Option<f32>,
    landing: Option<crate::player::LandingWait>,
    /// The focus height of a body flying or just down ([`AirFocus`]).
    air: AirFocus,
}

/// The focus height of a body flying, or just down from a flight (#1861,
/// #1880), carried from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
struct AirFocus {
    /// A flying body's focus height, damped ([`flap_damped`], #1861).
    damped: Option<f32>,
    /// How far over the body's own height (m) a landed body's focus still
    /// stands, easing out.
    landed_offset: Option<f32>,
    /// The flight's mode last frame.
    was: crate::player::FlightMode,
}

impl AirFocus {
    /// The focus height for a body whose framing puts it at `now` (m), this
    /// frame of `dt` seconds, its flight in `mode`.
    ///
    /// In flight the focus follows the body's height damped
    /// ([`flap_damped`]): a beat's bob is not the camera's, a climb or a dive
    /// is. **Down again, it eases the rest of the way** (#1880): what the
    /// damping still lagged as the body stood - on a descent of 3 m/s about
    /// 0.6 m as it touches down, and about 0.17 m after the quarter second a
    /// landing settles in, the body still and the damping closing on it -
    /// closes at the same rate, carried on the body's own height, so the
    /// landing is no cut and the walk off it no lag; once within
    /// [`LANDED_FOCUS_WITHIN`] the focus is the body's height again. A
    /// take-off before then damps on from the eased height, no cut either.
    ///
    /// **Only a landing is eased**: a flight that went from its landing to
    /// its feet ([`crate::player::FlightMode::Land`] to `Ground`), lagging no
    /// more than [`LANDED_LAG_MAX_M`]. A body set on its feet anywhere else -
    /// Return to Spawn, Go to selection, a gateway, the fall rescue, each of
    /// which moves it and sets it down in one step - is framed where it is,
    /// as is a focus that is not a number (#867): neither is carried, in
    /// flight or out of it. A body that never flew is framed at `now`
    /// itself, to the bit.
    fn focus_y(&mut self, mode: crate::player::FlightMode, now: f32, dt: f32) -> f32 {
        let was = std::mem::replace(&mut self.was, mode);
        if mode.airborne() {
            let from = self
                .damped
                .or_else(|| self.landed_offset.map(|offset| now + offset))
                .filter(|from| from.is_finite());
            self.landed_offset = None;
            let y = from.map_or(now, |from| flap_damped(from, now, dt));
            self.damped = Some(y);
            return y;
        }
        if let Some(damped) = self.damped.take() {
            let lag = damped - now;
            self.landed_offset = (was == crate::player::FlightMode::Land
                && lag.abs() <= LANDED_LAG_MAX_M)
                .then_some(lag);
        }
        let Some(offset) = self.landed_offset else {
            return now;
        };
        let offset = offset * (1.0 - flap_follow(dt));
        if offset.abs() < LANDED_FOCUS_WITHIN {
            self.landed_offset = None;
            now
        } else {
            self.landed_offset = Some(offset);
            now + offset
        }
    }

    /// The body goes on `by` metres higher than it was, through an opening
    /// (#2101): what its focus lags, it goes on lagging.
    fn raised(&mut self, by: f32) {
        self.damped = self.damped.map(|height| height + by);
    }

    /// The body was set down somewhere new (`player::FacingSet`): nothing of
    /// its flight's focus is carried there.
    fn arrived(&mut self) {
        self.damped = None;
        self.landed_offset = None;
    }
}

/// How near a landing's heading the body counts as there, radians.
const LANDED_WITHIN: f32 = 1e-3;

/// The orbit yaw that stands the camera behind a body turned `facing`, so it
/// looks the way the body does (#1785): the body's heading as the orbit
/// counts it - the orbit puts its camera at +Z turned by its yaw and looks
/// back along -Z turned by it, and a body faces its own -Z. `None` for a
/// body pointing nearly straight up or down, which has no heading.
pub(crate) fn yaw_behind(facing: Quat) -> Option<f32> {
    first_person::heading(&Transform::from_rotation(facing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;
    use bevy::MinimalPlugins;

    /// Native and the WebGPU build draw 4x MSAA and the WebGL2 build FXAA
    /// (#1669, #1670): every build smooths its edges one way or the other,
    /// and `Off` is only the render tool's picture of the web build before
    /// it did.
    #[test]
    fn every_build_smooths_its_edges() {
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(EdgeSmoothing::BUILD, EdgeSmoothing::Msaa);
        let (msaa, fxaa) = EdgeSmoothing::Msaa.components();
        assert!(msaa == Msaa::Sample4 && !fxaa.enabled);
        let (msaa, fxaa) = EdgeSmoothing::Fxaa.components();
        assert!(msaa == Msaa::Off && fxaa.enabled);
        let (msaa, fxaa) = EdgeSmoothing::Off.components();
        assert!(msaa == Msaa::Off && !fxaa.enabled);
    }

    /// The orthographic lens frames, at its focus, what the perspective
    /// lens frames from its scale away (#1603): a point half the framed
    /// height above the focus lands on the top edge of the view under both,
    /// at the closest zoom, at rest and at the farthest.
    #[test]
    fn the_orthographic_lens_frames_what_the_perspective_lens_does() {
        use bevy::camera::CameraProjection;
        for distance in [
            cfg::ZOOM_LOWER_LIMIT,
            crate::basis::view::ORBIT_RADIUS,
            cfg::ZOOM_UPPER_LIMIT,
        ] {
            let mut orthographic = orthographic_lens(distance);
            orthographic.update(1920.0, 1080.0);
            let mut perspective = perspective_lens();
            perspective.update(1920.0, 1080.0);
            let top = Vec4::new(0.0, distance * height_per_metre() / 2.0, -distance, 1.0);
            for (lens, clip) in [
                ("orthographic", orthographic.get_clip_from_view()),
                ("perspective", perspective.get_clip_from_view()),
            ] {
                let ndc = clip * top;
                let y = ndc.y / ndc.w;
                assert!((y - 1.0).abs() < 1e-4, "{lens} at {distance} m: {y}");
            }
        }
    }

    /// An orthographic camera's view reaches back far enough behind it that,
    /// looking down at the pitch floor on flat ground, the foot of the frame
    /// starts above the focus - not under the ground, where the frame showed
    /// a band of sky (#1603, the critic's finding) - at the closest zoom, at
    /// rest and at the farthest.
    #[test]
    fn an_orthographic_view_clears_the_ground_at_the_pitch_floor() {
        use bevy::camera::CameraProjection;
        let pitch = cfg::ORTHO_PITCH_LOWER_LIMIT;
        for distance in [
            cfg::ZOOM_LOWER_LIMIT,
            crate::basis::view::ORBIT_RADIUS,
            cfg::ZOOM_UPPER_LIMIT,
        ] {
            let mut lens = orthographic_lens(distance);
            lens.update(1920.0, 1080.0);
            let focus = Vec3::new(0.0, 1.0, 0.0);
            let eye = focus + Vec3::new(0.0, pitch.sin(), pitch.cos()) * distance;
            let camera = Transform::from_translation(eye).looking_at(focus, Vec3::Y);
            // The near face's bottom edge, at view depth `-near`.
            let foot = camera.transform_point(Vec3::new(0.0, lens.area.min.y, -lens.near));
            assert!(
                foot.y > focus.y,
                "at {distance} m the view starts {} m under the focus",
                focus.y - foot.y
            );
        }
    }

    /// Choosing the orthographic camera swaps in its lens at the orbit's
    /// radius, raises the pitch floor and has the orbit lay it out at once;
    /// choosing perspective again puts both back (#1603). Nothing is written
    /// while the lens already matches.
    #[test]
    fn the_lens_follows_the_setting() {
        let mut app = App::new();
        app.insert_resource(crate::state::LocalSettings::default());
        app.add_systems(Update, follow_projection_setting);
        let camera = app
            .world_mut()
            .spawn((
                WorldCamera,
                Projection::Perspective(perspective_lens()),
                PanOrbitCamera {
                    radius: Some(30.0),
                    pitch_lower_limit: Some(crate::basis::view::PITCH_LOWER_LIMIT),
                    ..default()
                },
            ))
            .id();
        app.update();
        let changed = |app: &App| {
            app.world()
                .entity(camera)
                .get_ref::<Projection>()
                .expect("a lens")
                .last_changed()
        };
        let before = changed(&app);
        app.update();
        assert_eq!(changed(&app), before, "a matching lens is not written");

        app.world_mut()
            .resource_mut::<crate::state::LocalSettings>()
            .orthographic_camera = true;
        app.update();
        let Some(Projection::Orthographic(lens)) = app.world().get::<Projection>(camera) else {
            panic!("an orthographic lens");
        };
        assert_eq!(lens.scale, 30.0, "at the orbit's radius");
        let orbit = app.world().get::<PanOrbitCamera>(camera).expect("an orbit");
        assert_eq!(orbit.pitch_lower_limit, Some(cfg::ORTHO_PITCH_LOWER_LIMIT));
        assert!(orbit.force_update, "laid out on the frame it is chosen");

        app.world_mut()
            .get_mut::<PanOrbitCamera>(camera)
            .expect("an orbit")
            .force_update = false;
        app.world_mut()
            .resource_mut::<crate::state::LocalSettings>()
            .orthographic_camera = false;
        app.update();
        assert!(matches!(
            app.world().get::<Projection>(camera),
            Some(Projection::Perspective(_))
        ));
        let orbit = app.world().get::<PanOrbitCamera>(camera).expect("an orbit");
        assert_eq!(
            orbit.pitch_lower_limit,
            Some(crate::basis::view::PITCH_LOWER_LIMIT)
        );
        assert!(orbit.force_update);
    }

    /// An orthographic world camera the orbit crate has parked halfway to
    /// its far plane stands its lens's scale from its focus, back along its
    /// view, as a perspective one would (#1603); one the terrain clamp has
    /// pulled in is left there; a perspective camera is the crate's alone.
    #[test]
    fn an_orthographic_camera_stands_where_a_perspective_one_would() {
        let mut app = App::new();
        app.add_systems(Update, stand_orthographic_camera);
        let focus = Vec3::new(5.0, 2.0, -3.0);
        let rotation = Quat::from_euler(EulerRot::YXZ, 0.7, -0.5, 0.0);
        let parked = focus + rotation * Vec3::Z * (cfg::FAR_PLANE_M / 2.0);
        let camera = app
            .world_mut()
            .spawn((
                WorldCamera,
                Projection::Orthographic(orthographic_lens(40.0)),
                PanOrbitCamera { focus, ..default() },
                Transform {
                    translation: parked,
                    rotation,
                    ..default()
                },
            ))
            .id();
        app.update();
        let at = |app: &App| *app.world().get::<Transform>(camera).expect("placed");
        let stand = focus + rotation * Vec3::Z * 40.0;
        assert!(
            at(&app).translation.distance(stand) < 1e-2,
            "{}",
            at(&app).translation
        );
        assert_eq!(at(&app).rotation, rotation, "its view is the crate's");

        let pulled = focus + rotation * Vec3::Z * 15.0;
        app.world_mut()
            .get_mut::<Transform>(camera)
            .expect("placed")
            .translation = pulled;
        app.update();
        assert_eq!(at(&app).translation, pulled, "the clamp's pull is kept");

        // The crate zooms out by writing the scale alone: the near plane
        // follows it.
        if let Some(Projection::Orthographic(lens)) =
            app.world_mut().get_mut::<Projection>(camera).as_deref_mut()
        {
            lens.scale = 60.0;
        }
        app.update();
        let Some(Projection::Orthographic(lens)) = app.world().get::<Projection>(camera) else {
            panic!("an orthographic lens");
        };
        assert_eq!(lens.near, -cfg::ORTHO_BACK_SHARE * 60.0);

        *app.world_mut()
            .get_mut::<Projection>(camera)
            .expect("a lens") = Projection::Perspective(perspective_lens());
        app.world_mut()
            .get_mut::<Transform>(camera)
            .expect("placed")
            .translation = parked;
        app.update();
        assert_eq!(at(&app).translation, parked, "perspective is the crate's");
    }

    /// #1561: a sound to the listener's right is louder in its right ear, one
    /// to its left in its left, and one straight ahead in neither.
    ///
    /// Played through rodio's own `Spatial` - what bevy_audio wraps every
    /// positional voice in - with the ears where bevy_audio puts them: the
    /// camera listener's offsets through the camera's transform, handed over
    /// left then right (bevy_audio's `audio_output.rs`). The camera stands
    /// turned and off the origin so the transform is part of what is checked.
    /// rodio 0.22 gives the larger gain to the farther ear, which is why the
    /// listener's ears are swapped; a rodio that fixed its sign fails this.
    /// bevy_audio's placement is written out here rather than run - it needs
    /// an audio device - so a bevy that changed the order it hands the ears
    /// over in would not fail it: re-read `audio_output.rs` at a Bevy bump.
    #[test]
    fn a_sound_on_the_right_is_louder_in_the_right_ear() {
        use rodio::Source as _;
        use std::num::NonZero;

        let listener = camera_listener();
        let camera = GlobalTransform::from(
            Transform::from_xyz(3.0, 2.0, -4.0).looking_to(Vec3::new(1.0, 0.0, 1.0), Vec3::Y),
        );
        let left_ear = camera.transform_point(listener.left_ear_offset);
        let right_ear = camera.transform_point(listener.right_ear_offset);
        // (left, right) as rodio plays a steady tone from `emitter`.
        let heard = |emitter: Vec3| -> (f32, f32) {
            let tone = rodio::buffer::SamplesBuffer::new(
                NonZero::new(1).expect("one channel"),
                NonZero::new(22_050).expect("a rate"),
                vec![1.0; 8],
            );
            let mut spatial = rodio::source::Spatial::new(
                tone,
                emitter.to_array(),
                left_ear.to_array(),
                right_ear.to_array(),
            );
            assert_eq!(spatial.channels().get(), 2);
            let left = spatial.next().expect("a left sample");
            let right = spatial.next().expect("a right sample");
            (left, right)
        };

        let centre = camera.translation();
        for metres in [1.0, 5.0, 20.0] {
            let (left, right) = heard(centre + camera.right() * metres);
            assert!(
                right > left,
                "{metres} m to the right: left {left}, right {right}"
            );
            let (left, right) = heard(centre + camera.left() * metres);
            assert!(
                left > right,
                "{metres} m to the left: left {left}, right {right}"
            );
        }
        let (left, right) = heard(centre + camera.forward() * 5.0);
        assert!(
            (left - right).abs() <= 1e-6 * left.abs().max(right.abs()),
            "straight ahead is centred: left {left}, right {right}"
        );
    }

    /// Strip `//` line comments, so the scan below does not read its own
    /// prose - this module explains the rule using the very needle it
    /// bans, and every marker doc in the crate names it too.
    ///
    /// A `//` inside a string literal would over-strip. That costs
    /// coverage, never a false pass, which is the trade every lexer-lite
    /// scan in this crate makes.
    fn without_comments(source: &str) -> String {
        source
            .lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Every `Query<...>` type in `source`, as balanced angle-bracket
    /// text.
    ///
    /// Whole types, not lines: half these queries are multi-line now, and
    /// a line-window scan would read `With<Camera3d>,` on its own and see
    /// none of the filter it belongs to. That is the shape of scan that
    /// has lied here before.
    fn query_types(source: &str) -> Vec<String> {
        let code = without_comments(source);
        let chars: Vec<char> = code.chars().collect();
        let mut out = Vec::new();
        let mut from = 0usize;
        while let Some(rel) = code[from..].find("Query<") {
            // Byte offset -> char index: the sources are ASCII in type
            // position, but the prose around them is not.
            let start = code[..from + rel].chars().count() + "Query".len();
            let mut depth = 0i32;
            let mut end = start;
            for (i, c) in chars.iter().enumerate().skip(start) {
                match c {
                    '<' => depth += 1,
                    '>' => {
                        depth -= 1;
                        if depth == 0 {
                            end = i;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if end > start {
                out.push(chars[start..=end].iter().collect());
            }
            from += rel + "Query<".len();
        }
        out
    }

    /// #1300. Every query that identifies a camera by `Camera3d` must also
    /// say WHICH camera it means.
    ///
    /// The bug this exists to stop is not a crash. #1288 added a second
    /// `Camera3d` for the item preview, and eleven queries that meant "the
    /// player's view" resolved with `single()` - which quietly began
    /// returning `Err(MultipleEntities)` and falling through to a default.
    /// Avatar movement switched from camera-relative to absolute world
    /// axes; the scene context menu stopped opening; nametags, the drop
    /// raycast, the skybox and the cloud deck all went with them. Nothing
    /// panicked and nothing logged.
    ///
    /// A query that genuinely wants every camera in the world has to say
    /// so by naming a marker anyway - there is no silent third option, and
    /// that is the whole point.
    #[test]
    fn every_camera_query_says_which_camera() {
        // `IsWorldCamera` contains `WorldCamera`, so the alias satisfies
        // this by name as well as by meaning. `LookCamera` is the agent's
        // snapshot camera (#1420), a third `Camera3d` for a few frames.
        let markers = ["WorldCamera", "PreviewCamera", "LookCamera"];
        let mut unmarked: Vec<String> = Vec::new();
        let mut seen = 0usize;
        for path in crate::ui::fonts::glyph_coverage_tests::rust_sources_under("src") {
            let source = std::fs::read_to_string(&path).expect("source readable");
            let code = crate::ui::fonts::glyph_coverage_tests::non_test_source(&source);
            for query in query_types(&code) {
                // RE-POINTED, not lowered (#1300). The sites used to
                // spell `With<Camera3d>` out; clippy's `type_complexity`
                // pushed them behind `IsWorldCamera`, so keying only on
                // `Camera3d` would have found one query - the alias - and
                // called the crate clean. A query is "about a camera" if
                // it names the component OR any of the answers, and it
                // passes only by naming an answer.
                let about_a_camera =
                    query.contains("Camera3d") || markers.iter().any(|m| query.contains(m));
                if !about_a_camera {
                    continue;
                }
                seen += 1;
                if markers.iter().any(|m| query.contains(m)) {
                    continue;
                }
                let rel = path.display().to_string();
                let rel = rel.rsplit_once("src/").map(|(_, r)| r).unwrap_or(&rel);
                unmarked.push(format!("src/{rel}: {}", query.replace('\n', " ")));
            }
        }
        assert!(
            unmarked.is_empty(),
            "these queries pick a camera by Camera3d alone, so a second \
             camera answers them too. Name the one you mean ({}):\n  {}",
            markers.join(" or "),
            unmarked.join("\n  ")
        );
        // A FLOOR, not a count. The scan's failure mode is reading
        // nothing - a change to the lexer, or a query wrapped in a shape
        // it does not recognise, and every site passes because none was
        // found. There were twelve when this was written; if the number
        // drops, re-point the scan rather than lowering the floor.
        assert!(
            seen >= 12,
            "the scan found only {seen} camera queries and has gone blind"
        );
    }

    /// #1300, the other half: the scan above is only worth its run if it
    /// can actually see a violation. A marker-less query is exactly what
    /// shipped, so this proves the lexer finds one across the line breaks
    /// the real sites are wrapped over.
    #[test]
    fn the_camera_scan_sees_a_query_that_names_no_camera() {
        let offender = "fn s(cameras: Query<\n    (&Camera, &GlobalTransform),\n    \
                        With<Camera3d>,\n>) {}";
        let found = query_types(offender);
        assert_eq!(found.len(), 1, "one query, read whole: {found:?}");
        assert!(found[0].contains("Camera3d"), "the filter came with it");
        assert!(
            !found[0].contains("WorldCamera"),
            "and it names no camera, which is the failure"
        );

        let fixed = "fn s(cameras: Query<\n    (&Camera, &GlobalTransform),\n    \
                     (With<Camera3d>, With<WorldCamera>),\n>) {}";
        assert!(query_types(fixed)[0].contains("WorldCamera"));

        // And the shape the crate actually ships: the component name is
        // gone, absorbed into the alias, and the scan must still count it.
        let aliased = "fn s(cameras: Query<&GlobalTransform, IsWorldCamera>) {}";
        assert!(
            query_types(aliased)[0].contains("WorldCamera"),
            "IsWorldCamera must satisfy the rule by name, or every real \
             call site goes uncounted"
        );
    }

    /// The spawn bundle around each camera in `code`: the balanced `( .. )`
    /// group that directly holds a `Camera3d::default()` or a
    /// `Camera3d { .. }` literal - the tuple handed to `spawn`. A camera no
    /// group holds is returned as its own text, which names no tone curve.
    fn camera_bundles(code: &str) -> Vec<String> {
        let chars: Vec<char> = code.chars().collect();
        let mut out = Vec::new();
        for needle in ["Camera3d::default()", "Camera3d {"] {
            let pat: Vec<char> = needle.chars().collect();
            for at in 0..=chars.len().saturating_sub(pat.len()) {
                if chars[at..at + pat.len()] != pat[..] {
                    continue;
                }
                // The tail of a longer name is some other type.
                if at > 0 && (chars[at - 1].is_alphanumeric() || chars[at - 1] == '_') {
                    continue;
                }
                let mut depth = 0i32;
                let mut open = None;
                for i in (0..at).rev() {
                    match chars[i] {
                        ')' => depth += 1,
                        '(' if depth == 0 => {
                            open = Some(i);
                            break;
                        }
                        '(' => depth -= 1,
                        _ => {}
                    }
                }
                let Some(open) = open else {
                    out.push(needle.to_string());
                    continue;
                };
                let mut depth = 0i32;
                let mut close = chars.len() - 1;
                for (i, c) in chars.iter().enumerate().skip(open) {
                    match c {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                close = i;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                out.push(chars[open..=close].iter().collect());
            }
        }
        out
    }

    /// #1576: every camera the crate spawns outside its tests names
    /// [`TONEMAPPING`] in the bundle it is spawned with.
    ///
    /// Bevy's default operator needs the `tonemapping_luts` feature the
    /// crate no longer builds, and a camera left on it draws Bevy's
    /// placeholder rather than the world. Nothing fails to compile and
    /// nothing logs; the picture is simply wrong, on that one camera. A
    /// test-only file (`tests.rs`, `*_tests.rs`) and a file's test module
    /// are not read: no test camera reaches a screen.
    #[test]
    fn every_spawned_camera_names_the_tone_curve() {
        use crate::ui::fonts::glyph_coverage_tests::{
            code_only, non_test_source, rust_sources_under,
        };
        assert!(
            !matches!(
                TONEMAPPING,
                Tonemapping::TonyMcMapface | Tonemapping::AgX | Tonemapping::BlenderFilmic
            ),
            "{TONEMAPPING:?} samples a lookup table, and the crate builds Bevy \
             without `tonemapping_luts`"
        );
        let mut bare: Vec<String> = Vec::new();
        let mut seen = 0usize;
        for path in rust_sources_under("src") {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "tests.rs" || name.ends_with("_tests.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("source readable");
            let code = code_only(&non_test_source(&source));
            for bundle in camera_bundles(&code) {
                seen += 1;
                if !bundle.contains("TONEMAPPING") {
                    let rel = path.display().to_string();
                    let rel = rel.rsplit_once("src/").map(|(_, r)| r).unwrap_or(&rel);
                    let head: String = bundle.split_whitespace().collect::<Vec<_>>().join(" ");
                    let head: String = head.chars().take(120).collect();
                    bare.push(format!("src/{rel}: {head}"));
                }
            }
        }
        assert!(
            bare.is_empty(),
            "these cameras are spawned on Bevy's default tone curve, which needs \
             the lookup tables the crate does not build - add \
             `crate::camera::TONEMAPPING` to the bundle:\n  {}",
            bare.join("\n  ")
        );
        // A FLOOR, not a count: the game camera, the item preview, the
        // agent's look camera and the render tool's two. If it drops, the
        // scan has gone blind - re-point it rather than lowering this.
        assert!(
            seen >= 5,
            "the scan found only {seen} camera spawns and has gone blind"
        );
    }

    /// The scan above is only worth its run if it can see a camera without
    /// the operator, across the line breaks and nested calls real spawns
    /// are written with.
    #[test]
    fn the_tone_curve_scan_sees_a_camera_without_it() {
        let offender = "commands.spawn((\n    Camera3d::default(),\n    \
                        Camera { order: f(-1), ..default() },\n    \
                        Transform::from_xyz(0.0, 1.0, 3.0),\n));";
        let found = camera_bundles(offender);
        assert_eq!(found.len(), 1, "one camera, read whole: {found:?}");
        assert!(
            found[0].contains("Transform"),
            "the whole bundle came with it"
        );
        assert!(!found[0].contains("TONEMAPPING"), "and it names no curve");

        let fixed = "world.spawn((Camera3d::default(), crate::camera::TONEMAPPING));";
        assert!(camera_bundles(fixed)[0].contains("TONEMAPPING"));

        let literal = "commands.spawn((Camera3d { ..default() }, Msaa::Off));";
        assert_eq!(
            camera_bundles(literal).len(),
            1,
            "a struct literal counts too"
        );

        let bare = "commands.spawn(Camera3d::default());";
        assert!(
            !camera_bundles(bare)[0].contains("TONEMAPPING"),
            "a camera spawned on its own names no curve either"
        );
    }

    /// The follow alone, with the landing message it reads.
    fn follow_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<crate::player::FacingSet>()
            .add_systems(Update, follow_local_player);
        app
    }

    /// The world camera's orbit in `app`.
    fn orbit(app: &mut App) -> PanOrbitCamera {
        let mut cams = app.world_mut().query::<&PanOrbitCamera>();
        *cams.single(app.world()).unwrap()
    }

    /// A camera somewhere a landing has to fetch it from: turned, pitched
    /// and zoomed off the rest pose, as a login backdrop's orbit or the last
    /// world leaves it.
    fn astray() -> PanOrbitCamera {
        PanOrbitCamera {
            yaw: Some(2.5),
            target_yaw: 2.5,
            pitch: Some(1.1),
            target_pitch: 1.1,
            radius: Some(40.0),
            target_radius: 40.0,
            ..default()
        }
    }

    /// #2101: through an opening the camera goes with the body, turned as it
    /// is, and with all of what it still had to ease - for a car as for a
    /// person, whose turn it does not follow.
    #[test]
    fn through_an_opening_the_camera_goes_with_the_body() {
        for car in [false, true] {
            let mut app = follow_app();
            app.add_message::<crate::crossing::CrossedOver>();
            let from =
                Transform::from_xyz(3.0, 1.0, -4.0).with_rotation(Quat::from_rotation_y(0.4));
            let player = app.world_mut().spawn((from, LocalPlayer)).id();
            if car {
                app.world_mut().entity_mut(player).insert(VehicleChassis);
            }
            app.world_mut().spawn(astray());
            app.update();
            app.update();
            let was = orbit(&mut app);
            let over = crate::crossing::CrossedOver {
                from: from.translation,
                to: Vec3::new(200.0, 30.0, 8.0),
                yaw: 1.3,
                landed: false,
            };
            *app.world_mut().get_mut::<Transform>(player).unwrap() =
                Transform::from_translation(over.to)
                    .with_rotation(Quat::from_rotation_y(0.4 + 1.3));
            app.world_mut().write_message(over);
            app.update();
            let is = orbit(&mut app);
            assert!(
                (is.target_yaw - was.target_yaw - 1.3).abs() < 1e-4,
                "car {car}"
            );
            assert!((is.yaw.unwrap() - was.yaw.unwrap() - 1.3).abs() < 1e-4);
            assert!(is.focus.distance(over.carry(was.focus)) < 1e-3);
            assert_eq!(is.target_focus, over.to);
            // Out of a journey it stands on the body at once.
            app.world_mut().write_message(crate::crossing::CrossedOver {
                yaw: 0.0,
                landed: true,
                ..over
            });
            app.update();
            assert_eq!(orbit(&mut app).focus, over.to);
            // And that was all of it.
            app.update();
            assert!((orbit(&mut app).target_yaw - is.target_yaw).abs() < 1e-5);
        }
    }

    /// #1785: a landing stands the camera behind the body at the rest
    /// radius and pitch, at once - the yaw the orbit looks along the body's
    /// facing at, written as well as targeted, so it cuts rather than
    /// swings round.
    #[test]
    fn a_landing_stands_the_camera_behind_the_body_at_rest() {
        let mut app = follow_app();
        let at = Vec3::new(140.0, 12.0, -60.0);
        app.world_mut()
            .spawn((Transform::from_translation(at), LocalPlayer));
        app.world_mut().spawn(astray());
        let facing = Quat::from_rotation_y(0.9);
        app.world_mut()
            .write_message(crate::player::FacingSet(facing, None));
        app.update();

        let cam = orbit(&mut app);
        // On the body at once, not easing toward it across the world.
        assert_eq!((cam.focus, cam.target_focus), (at, at));
        assert!((cam.target_yaw - 0.9).abs() < 1e-5, "{}", cam.target_yaw);
        assert_eq!(cam.yaw, Some(cam.target_yaw));
        assert_eq!(
            (cam.pitch, cam.target_pitch),
            (
                Some(crate::basis::view::ORBIT_PITCH),
                crate::basis::view::ORBIT_PITCH
            )
        );
        assert_eq!(
            (cam.radius, cam.target_radius),
            (
                Some(crate::basis::view::ORBIT_RADIUS),
                crate::basis::view::ORBIT_RADIUS
            )
        );
        // The orbit looks along the facing: its camera stands at +Z turned
        // by its yaw, looking back down -Z turned by it.
        let looks = Quat::from_rotation_y(cam.target_yaw) * Vec3::NEG_Z;
        assert!(looks.distance(facing * Vec3::NEG_Z) < 1e-5);
    }

    /// #1777: a landing that sets its own pitch stands the camera at it - a
    /// seeded viewpoint's, low enough that its landmark stands whole in the
    /// first frame - and the next landing without one at the rest pitch.
    #[test]
    fn a_landings_own_pitch_is_the_cameras() {
        let mut app = follow_app();
        app.world_mut()
            .spawn((Transform::from_xyz(0.0, 5.0, 0.0), LocalPlayer));
        app.world_mut().spawn(astray());
        let facing = Quat::from_rotation_y(0.4);
        app.world_mut()
            .write_message(crate::player::FacingSet(facing, Some(0.12)));
        app.update();
        let cam = orbit(&mut app);
        assert_eq!((cam.pitch, cam.target_pitch), (Some(0.12), 0.12));
        assert_eq!(
            (cam.radius, cam.target_radius),
            (
                Some(crate::basis::view::ORBIT_RADIUS),
                crate::basis::view::ORBIT_RADIUS
            )
        );
        app.world_mut()
            .write_message(crate::player::FacingSet(facing, None));
        app.update();
        let cam = orbit(&mut app);
        assert_eq!(
            (cam.pitch, cam.target_pitch),
            (
                Some(crate::basis::view::ORBIT_PITCH),
                crate::basis::view::ORBIT_PITCH
            )
        );
    }

    /// #1785: a vehicle set down facing a new way is not also turned by
    /// it - the follow would read the jump of its heading as the vehicle's
    /// own turn and add it to the landing's yaw - whether its transform
    /// reaches the set rotation that frame or a frame later; a real turn
    /// after it is inherited as ever.
    #[test]
    fn a_vehicle_set_down_facing_a_new_way_is_not_turned_twice() {
        for late in [false, true] {
            let mut app = follow_app();
            let player = app
                .world_mut()
                .spawn((
                    Transform::from_rotation(Quat::from_rotation_y(0.3)),
                    LocalPlayer,
                    VehicleChassis,
                ))
                .id();
            app.world_mut().spawn(astray());
            app.update();

            let set = Quat::from_rotation_y(1.5);
            app.world_mut()
                .write_message(crate::player::FacingSet(set, None));
            let turn_to = |app: &mut App, rotation: Quat| {
                app.world_mut()
                    .entity_mut(player)
                    .get_mut::<Transform>()
                    .unwrap()
                    .rotation = rotation;
            };
            if !late {
                turn_to(&mut app, set);
            }
            app.update();
            turn_to(&mut app, set);
            app.update();
            let cam = orbit(&mut app);
            assert!(
                (cam.target_yaw - 1.5).abs() < 1e-5,
                "late {late}: the landing's turn was inherited too: {}",
                cam.target_yaw
            );

            turn_to(&mut app, Quat::from_rotation_y(1.7));
            app.update();
            let cam = orbit(&mut app);
            assert!(
                (cam.target_yaw - 1.7).abs() < 1e-5,
                "late {late}: a turn after the landing is the vehicle's: {}",
                cam.target_yaw
            );
        }
    }

    /// #1785: at a high refresh rate a vehicle eases to its landing's
    /// heading over a dozen frames - the chassis takes the set rotation at
    /// its next physics step and its transform eases there over the step
    /// after - and none of the ease is the vehicle's own turn; nor is it at
    /// a low one, where the body is there the next frame - at 15 Hz a frame
    /// longer than the whole wait, which must not give up on the frame the
    /// landing is read.
    #[test]
    fn a_vehicle_eased_to_its_landing_over_many_frames_is_not_turned() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        for hz in [15.0f64, 30.0, 360.0] {
            let mut app = follow_app();
            app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / hz,
            )));
            let player = app
                .world_mut()
                .spawn((
                    Transform::from_rotation(Quat::from_rotation_y(0.3)),
                    LocalPlayer,
                    VehicleChassis,
                ))
                .id();
            app.world_mut().spawn(astray());
            app.update();
            app.update();
            let turn_to = |app: &mut App, yaw: f32| {
                app.world_mut()
                    .entity_mut(player)
                    .get_mut::<Transform>()
                    .unwrap()
                    .rotation = Quat::from_rotation_y(yaw);
            };

            app.world_mut()
                .write_message(crate::player::FacingSet(Quat::from_rotation_y(1.5), None));
            // 360 Hz: two steps of 1/64 s are eleven frames, the last on it.
            let frames = if hz > 60.0 { 11 } else { 1 };
            for k in 0..=frames {
                turn_to(&mut app, 0.3 + 1.2 * k as f32 / frames as f32);
                app.update();
            }
            let cam = orbit(&mut app);
            assert!(
                (cam.target_yaw - 1.5).abs() < 1e-4,
                "{hz} Hz: part of the ease was read as a turn: {}",
                cam.target_yaw
            );
            turn_to(&mut app, 1.7);
            app.update();
            let cam = orbit(&mut app);
            assert!(
                (cam.target_yaw - 1.7).abs() < 1e-4,
                "{hz} Hz: a turn after the landing is the vehicle's: {}",
                cam.target_yaw
            );
        }
    }

    /// #1785: looking out of the eyes, a landing leaves the orbit's zoom and
    /// pitch to the eyes, which turn to the landing themselves (#1750); on
    /// the way back out of them the orbit is the camera's again, and the
    /// landing stands it behind the body.
    #[test]
    fn a_landing_leaves_the_eyes_their_own_view() {
        let mut app = follow_app();
        app.insert_resource(FirstPerson::looking());
        app.world_mut().spawn((Transform::default(), LocalPlayer));
        app.world_mut().spawn(astray());
        app.world_mut()
            .write_message(crate::player::FacingSet(Quat::from_rotation_y(0.9), None));
        app.update();

        let cam = orbit(&mut app);
        assert_eq!((cam.target_radius, cam.target_pitch), (40.0, 1.1));
        assert_eq!(cam.target_yaw, 2.5);

        let mut app = follow_app();
        app.insert_resource(FirstPerson::leaving());
        app.world_mut().spawn((Transform::default(), LocalPlayer));
        app.world_mut().spawn(astray());
        app.world_mut()
            .write_message(crate::player::FacingSet(Quat::from_rotation_y(0.9), None));
        app.update();
        let cam = orbit(&mut app);
        assert!((cam.target_yaw - 0.9).abs() < 1e-5, "{}", cam.target_yaw);
        assert_eq!(cam.target_radius, crate::basis::view::ORBIT_RADIUS);
    }

    /// A record wearing `family`'s default body, resolved, on the preset the
    /// editor fits to it.
    fn beast_wearing(family: symbios_avatar::Family) -> crate::pds::AvatarRecord {
        let mut record = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = record.body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body: crate::pds::avatar::locomotion::default_beast(family),
                attachments: Vec::new(),
            });
        }
        record.locomotion = crate::pds::avatar::locomotion::beast_record(family).locomotion;
        record
    }

    /// The on-foot preset of `record`.
    fn on_foot(record: &crate::pds::AvatarRecord) -> &crate::pds::HumanoidParams {
        let crate::pds::LocomotionConfig::Humanoid(p) = &record.locomotion else {
            unreachable!("on foot");
        };
        p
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

    /// `avatar`, hung under `chassis` as the game hangs a body from `record`.
    fn hang(
        app: &mut App,
        record: &crate::pds::AvatarRecord,
        avatar: symbios_avatar::Avatar,
        chassis: Entity,
    ) {
        app.world_mut().spawn((
            crate::player::visuals::rigged_root_transform(
                crate::player::visuals::rigged_root_offset(record),
            ),
            crate::player::RiggedRoot,
            bevy_symbios_avatar::AvatarBody { avatar },
            ChildOf(chassis),
        ));
    }

    /// **A beast's orbit stands at its eyes, its radius following its height**
    /// (#1804, owner decision D5): on the default dog, cat and horse a landing
    /// cuts the focus to the eyes' height over the chassis and the radius to
    /// the 12 m in proportion to how tall it stands, from 5 m to 12 m; the
    /// follow keeps the focus there as the chassis moves.
    #[test]
    fn a_beasts_orbit_stands_at_its_eyes_and_follows_its_height() {
        use symbios_avatar::Family;
        let mut radii = Vec::new();
        for family in [Family::Dog, Family::Cat, Family::Horse] {
            let record = beast_wearing(family);
            let p = on_foot(&record).clone();
            let avatar = built(&crate::pds::avatar::locomotion::default_beast(family));
            let eyes = first_person::rest_eye_line(&avatar).expect("a head");
            let mut app = follow_app();
            app.init_resource::<BeastFraming>();
            app.insert_resource(crate::state::LiveAvatarRecord(record.clone()));
            let at = Vec3::new(140.0, 12.0, -60.0);
            let chassis = app
                .world_mut()
                .spawn((Transform::from_translation(at), LocalPlayer))
                .id();
            hang(&mut app, &record, avatar, chassis);
            app.world_mut().spawn(astray());
            app.world_mut()
                .write_message(crate::player::FacingSet(Quat::IDENTITY, None));
            app.update();

            let cam = orbit(&mut app);
            let root_y = -p.total_height() / 2.0;
            let focus = at + Vec3::Y * (root_y + eyes.y);
            assert!(cam.target_focus.distance(focus) < 1e-5, "{family:?}");
            assert_eq!(cam.focus, cam.target_focus, "{family:?}: cut, not eased");
            let radius = (12.0 * p.stand_height() / 1.8).clamp(5.0, 12.0);
            assert!((cam.target_radius - radius).abs() < 1e-5, "{family:?}");
            assert_eq!(cam.radius, Some(cam.target_radius), "{family:?}");
            assert!((5.0..=12.0).contains(&cam.target_radius), "{family:?}");
            println!(
                "{family:?}: stand {:.3} m, eyes {:.3} m over the feet at z {:.3}, \
                 lift {:.3} m over the chassis, radius {:.2} m, trunk depth {:.3} m",
                p.stand_height(),
                eyes.y,
                eyes.z,
                root_y + eyes.y,
                cam.target_radius,
                p.total_height(),
            );
            radii.push(cam.target_radius);

            // The follow keeps it there, and a framing for the ground clamp.
            let moved = at + Vec3::new(1.0, 0.5, -2.0);
            app.world_mut()
                .entity_mut(chassis)
                .insert(Transform::from_translation(moved));
            app.update();
            let cam = orbit(&mut app);
            assert!(
                cam.target_focus
                    .distance(moved + Vec3::Y * (root_y + eyes.y))
                    < 1e-5,
                "{family:?}"
            );
            let framing = app.world().resource::<BeastFraming>();
            assert_eq!(
                BeastFraming::eyes_of(Some(framing)),
                Some(eyes.y),
                "{family:?}"
            );
        }
        assert!(
            radii[2] > radii[0],
            "a horse stands the camera farther off: {radii:?}"
        );
    }

    /// **The rest radius is a person's 12 m in proportion, from 5 m to 12 m**
    /// (#1804, D5): the height it is in proportion to is the default person's,
    /// who rests at the 12 m it was chosen for; a height off either end stops
    /// there; and between them it follows.
    #[test]
    fn a_beasts_rest_radius_is_in_proportion_within_its_limits() {
        assert!(
            (crate::pds::HumanoidParams::default().stand_height() - cfg::ORBIT_RADIUS_STATURE)
                .abs()
                < 1e-5
        );
        assert!(
            (beast_rest_radius(cfg::ORBIT_RADIUS_STATURE) - crate::basis::view::ORBIT_RADIUS).abs()
                < 1e-5
        );
        assert_eq!(beast_rest_radius(0.1), cfg::BEAST_ORBIT_RADIUS_MIN);
        assert_eq!(beast_rest_radius(5.0), crate::basis::view::ORBIT_RADIUS);
        assert!((beast_rest_radius(0.9) - 6.0).abs() < 1e-5);
        assert!((beast_rest_radius(1.2) - 8.0).abs() < 1e-5);
    }

    /// **Until the beast's own body is built its focus is at its back** (#1804):
    /// with no rig, and with the person a body switched from still hung there,
    /// whose eyes are nothing to do with it.
    #[test]
    fn a_beast_with_no_body_yet_is_framed_at_its_back() {
        let record = beast_wearing(symbios_avatar::Family::Dog);
        let p = on_foot(&record).clone();
        let back = p.stand_height() - p.total_height() / 2.0;
        let person = built(&symbios_avatar::AvatarRecord::default());
        let mut person = Some(person);
        for hung in [false, true] {
            let mut app = follow_app();
            app.insert_resource(crate::state::LiveAvatarRecord(record.clone()));
            let at = Vec3::new(1.0, 2.0, 3.0);
            let chassis = app
                .world_mut()
                .spawn((Transform::from_translation(at), LocalPlayer))
                .id();
            if hung {
                hang(&mut app, &record, person.take().unwrap(), chassis);
            }
            app.world_mut().spawn(astray());
            app.update();
            assert!(
                orbit(&mut app).target_focus.distance(at + Vec3::Y * back) < 1e-5,
                "hung {hung}"
            );
        }
    }

    /// **A person's orbit is the chassis at 12 m, to the bit, by the body's
    /// kind** (#1804): with a person's rig hung, under an upright preset and
    /// under a beast's lying one someone else saved, the focus is the chassis'
    /// own translation - a negative zero stays one, which any lift, even of
    /// nothing, would turn positive - and a landing's radius is the constant.
    #[test]
    fn a_persons_orbit_is_the_chassis_to_the_bit() {
        let mut upright = crate::pds::AvatarRecord::wearing("3jzfcijpj2z2a");
        if let Some(rig) = upright.body.rigged_mut() {
            rig.resolved = Some(crate::pds::avatar::ResolvedRig {
                body: symbios_avatar::AvatarRecord::default(),
                attachments: Vec::new(),
            });
        }
        upright.locomotion = crate::pds::LocomotionConfig::Humanoid(Box::default());
        let mut lying = upright.clone();
        lying.locomotion =
            crate::pds::avatar::locomotion::beast_record(symbios_avatar::Family::Horse).locomotion;
        for record in [upright, lying] {
            let mut app = follow_app();
            app.init_resource::<BeastFraming>();
            app.insert_resource(crate::state::LiveAvatarRecord(record.clone()));
            let at = Vec3::new(-0.0, 1.7, 0.1);
            let chassis = app
                .world_mut()
                .spawn((Transform::from_translation(at), LocalPlayer))
                .id();
            hang(
                &mut app,
                &record,
                built(&symbios_avatar::AvatarRecord::default()),
                chassis,
            );
            app.world_mut().spawn(astray());
            app.world_mut()
                .write_message(crate::player::FacingSet(Quat::from_rotation_y(0.9), None));
            app.update();
            let cam = orbit(&mut app);
            for got in [cam.focus, cam.target_focus] {
                assert_eq!(
                    got.to_array().map(f32::to_bits),
                    at.to_array().map(f32::to_bits)
                );
            }
            assert_eq!(
                cam.radius.map(f32::to_bits),
                Some(crate::basis::view::ORBIT_RADIUS.to_bits())
            );
            assert_eq!(
                cam.target_radius.to_bits(),
                crate::basis::view::ORBIT_RADIUS.to_bits()
            );
            assert_eq!(*app.world().resource::<BeastFraming>(), BeastFraming(None));
        }
    }

    /// **A focus under the clearance line keeps its camera** (#1804): a cat's
    /// eyes, 0.6 m up, are lower than the metre the clamp keeps, so every ray from them
    /// starts under it. Without its ceiling, the rest camera dropped to the
    /// clamp's floor at any low pitch, and at every pitch under the whole-ray
    /// setting. The ceiling never raises the setting, and no other body has
    /// one.
    #[test]
    fn a_low_beasts_camera_stays_at_its_rest_over_flat_ground() {
        use crate::state::LocalSettings;
        let hm = FinishedHeightMap(bevy_symbios_ground::HeightMap::new(128, 128, 1.0), None);
        let eyes = 0.6;
        let focus = Vec3::new(40.0, eyes, 40.0);
        let camera_at = |pitch: f32| focus + Vec3::new(0.0, pitch.sin(), pitch.cos()) * 5.0;
        for mode in [
            CameraGroundAvoidance::CameraOnly,
            CameraGroundAvoidance::FullRay,
        ] {
            let settings = LocalSettings {
                camera_ground_avoidance: mode,
                ..default()
            };
            for pitch in [0.02, 0.05, crate::basis::view::ORBIT_PITCH] {
                let at = camera_at(pitch);
                assert_eq!(
                    clear_of_terrain(focus, at, &settings, &hm, Some(eyes)),
                    at,
                    "{mode:?} at {pitch}"
                );
            }
            // The fault it is here for.
            let pitch = if mode == CameraGroundAvoidance::FullRay {
                crate::basis::view::ORBIT_PITCH
            } else {
                0.05
            };
            let pulled = clear_of_terrain(focus, camera_at(pitch), &settings, &hm, None);
            assert!(pulled.distance(focus) < 1.5, "{mode:?}: {pulled}");
        }
        assert_eq!(ground_clearance(1.0, None), 1.0);
        assert_eq!(ground_clearance(1.0, Some(0.3)), 0.3);
        assert_eq!(ground_clearance(1.0, Some(2.0)), 1.0);
        assert_eq!(ground_clearance(f32::MAX, None), 50.0);
        assert_eq!(ground_clearance(1.0, Some(-1.0)), 0.0);
    }

    /// **The clamp is told the beast's eyes** (#1804): the system itself, as
    /// `a_low_beasts_camera_stays_at_its_rest_over_flat_ground` proves the rule.
    /// A low cat's camera stays put, and with no framing it is pulled in.
    #[test]
    fn the_ground_clamp_reads_the_beasts_framing() {
        for beast in [true, false] {
            let eyes = 0.6;
            let focus = Vec3::new(40.0, eyes, 40.0);
            let at = focus + Vec3::new(0.0, 0.05f32.sin(), 0.05f32.cos()) * 5.0;
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<crate::state::LocalSettings>()
                .insert_resource(FinishedHeightMap(
                    bevy_symbios_ground::HeightMap::new(128, 128, 1.0),
                    None,
                ))
                .insert_resource(if beast {
                    beast_framing_for_tests(eyes)
                } else {
                    BeastFraming(None)
                })
                .add_systems(Update, clamp_camera_to_terrain);
            let camera = app
                .world_mut()
                .spawn((
                    Camera3d::default(),
                    WorldCamera,
                    PanOrbitCamera { focus, ..default() },
                    Transform::from_translation(at),
                ))
                .id();
            app.update();
            let got = app.world().get::<Transform>(camera).unwrap().translation;
            if beast {
                assert_eq!(got, at);
            } else {
                assert!(got.distance(focus) < 1.5, "{got}");
            }
        }
    }

    /// **A beast rests inside the hair's switch** (#1804, #1832): since a maned
    /// beast's fur has a far tier (symbios-avatar #407, its mane drawn as a
    /// coarser solid), `cfg::HAIR_SWITCH` turns a mane as it turns a person's
    /// hair, so the owner's own beast has to rest nearer than the switch. The
    /// switch measures from the body's root, under its feet; the orbit rests
    /// at most `crate::basis::view::ORBIT_RADIUS` from its focus at the eyes, straight above
    /// the root, pitched `crate::basis::view::ORBIT_PITCH` up. The tallest beast a record may
    /// ask for, a maned horse at the top of its height, is the farthest of them
    /// (a default beast grows no fur, so the test gives it its mane).
    #[test]
    fn a_beast_rests_inside_the_hair_switch() {
        use symbios_avatar::{Archetype, Family};
        let mut record = crate::pds::avatar::locomotion::default_beast(Family::Horse);
        if let Archetype::Quadruped(params) = &mut record.archetype {
            params.height = 100.0;
            params.fur.mane = 1.0;
        }
        record.sanitize();
        let horse = symbios_avatar::Avatar::build_with(
            &record,
            &symbios_avatar::AvatarConfig {
                atlas: 64,
                far_hair: true,
                ..Default::default()
            },
        )
        .expect("the tallest horse builds");
        assert!(
            horse.far_hair.is_some(),
            "a maned beast has a far tier to switch"
        );
        let eyes = rest_eye_line(&horse).expect("a beast's eyes").y;
        let (radius, pitch) = (
            crate::basis::view::ORBIT_RADIUS,
            crate::basis::view::ORBIT_PITCH,
        );
        let rest = (radius * radius + eyes * eyes + 2.0 * radius * eyes * pitch.sin()).sqrt();
        assert!(
            rest < cfg::HAIR_SWITCH,
            "the tallest horse, eyes {eyes} m up, rests {rest} m from its root"
        );
    }

    /// #670 guard: the follow target must come from `Transform` - the
    /// same-frame eased pose - not `GlobalTransform`. `MinimalPlugins`
    /// registers no transform propagation, so a regression back to
    /// `GlobalTransform` would read the never-propagated identity here
    /// and miss the spawned position.
    #[test]
    fn follow_reads_the_same_frame_transform() {
        let mut app = follow_app();
        let pos = Vec3::new(5.0, 2.0, 7.0);
        app.world_mut()
            .spawn((Transform::from_translation(pos), LocalPlayer));
        app.world_mut().spawn(PanOrbitCamera::default());

        app.update();

        let mut cams = app.world_mut().query::<&PanOrbitCamera>();
        let cam = cams.single(app.world()).unwrap();
        assert_eq!(
            cam.target_focus, pos,
            "focus must track the player's same-frame Transform"
        );
    }

    /// Vehicle yaw rides the same `Transform` read: the first frame only
    /// records the reference yaw, later frames accumulate the wrapped
    /// delta into `target_yaw`.
    #[test]
    fn vehicle_yaw_delta_accumulates_from_transform() {
        let mut app = follow_app();
        let player = app
            .world_mut()
            .spawn((
                Transform::from_rotation(Quat::from_rotation_y(0.3)),
                LocalPlayer,
                VehicleChassis,
            ))
            .id();
        app.world_mut().spawn(PanOrbitCamera::default());

        app.update();
        app.world_mut()
            .entity_mut(player)
            .get_mut::<Transform>()
            .unwrap()
            .rotation = Quat::from_rotation_y(0.8);
        app.update();

        let mut cams = app.world_mut().query::<&PanOrbitCamera>();
        let cam = cams.single(app.world()).unwrap();
        assert!(
            (cam.target_yaw - 0.5).abs() < 1e-5,
            "target_yaw must accumulate the wrapped yaw delta, got {}",
            cam.target_yaw
        );
    }

    /// #853: mid-loop (forward near-vertical) the heading is undefined -
    /// yaw inheritance must freeze instead of whipping the camera, and
    /// resume accumulating from the pre-loop reference when the nose
    /// comes back down.
    #[test]
    fn vertical_forward_freezes_yaw_inheritance() {
        use std::f32::consts::FRAC_PI_2;

        let mut app = follow_app();
        let player = app
            .world_mut()
            .spawn((
                Transform::from_rotation(Quat::from_rotation_y(0.3)),
                LocalPlayer,
                VehicleChassis,
            ))
            .id();
        app.world_mut().spawn(PanOrbitCamera::default());
        app.update();

        // Nose straight up (forward = +Y): the degenerate stretch. The
        // old to_euler extraction produced an arbitrary yaw here.
        app.world_mut()
            .entity_mut(player)
            .get_mut::<Transform>()
            .unwrap()
            .rotation = Quat::from_rotation_x(FRAC_PI_2);
        app.update();
        {
            let mut cams = app.world_mut().query::<&PanOrbitCamera>();
            let cam = cams.single(app.world()).unwrap();
            assert_eq!(
                cam.target_yaw, 0.0,
                "yaw must not move while forward is vertical"
            );
        }

        // Nose back down at a new heading: the delta from the PRE-loop
        // reference (0.3 → 0.8) accumulates, nothing from the vertical.
        app.world_mut()
            .entity_mut(player)
            .get_mut::<Transform>()
            .unwrap()
            .rotation = Quat::from_rotation_y(0.8);
        app.update();
        let mut cams = app.world_mut().query::<&PanOrbitCamera>();
        let cam = cams.single(app.world()).unwrap();
        assert!(
            (cam.target_yaw - 0.5).abs() < 1e-5,
            "yaw must resume from the pre-loop reference, got {}",
            cam.target_yaw
        );
    }

    /// #853: the terrain clamp pulls the camera in along the ray, one
    /// sample short of the first below-ground point, and leaves clear
    /// rays untouched.
    #[test]
    fn terrain_clamp_stops_short_of_the_ground() {
        let focus = Vec3::new(0.0, 10.0, 0.0);
        // Descending ray at 45°: hits y = ground(5.0) + clearance
        // somewhere past the midpoint of a 16 m ray.
        let dir = Vec3::new(
            std::f32::consts::FRAC_1_SQRT_2,
            -std::f32::consts::FRAC_1_SQRT_2,
            0.0,
        );
        let dist = 16.0;
        let flat_ground = |_x: f32, _z: f32| 5.0;

        let clamped = clamp_distance_along_ray(
            focus,
            dir,
            dist,
            crate::basis::view::TERRAIN_CLEARANCE,
            flat_ground,
        );
        assert!(
            clamped < dist,
            "a ray dipping under ground must be shortened"
        );
        // Every sample up to the clamped distance stays above ground +
        // clearance (the guarantee the renderer relies on).
        let p = focus + dir * clamped;
        assert!(
            p.y >= 5.0 + crate::basis::view::TERRAIN_CLEARANCE - 1e-4,
            "clamped point {p:?} is below the clearance line"
        );

        // A ray that never dips below ground is untouched.
        let up_dir = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(
            clamp_distance_along_ray(
                focus,
                up_dir,
                dist,
                crate::basis::view::TERRAIN_CLEARANCE,
                flat_ground
            ),
            dist
        );
    }

    /// The #872 camera-only mode: a camera with headroom is NEVER pulled
    /// in, regardless of what the ray between it and the focus crosses -
    /// the two false-positive modes of the whole-ray check.
    #[test]
    fn camera_only_clamp_ignores_terrain_under_the_ray() {
        // Focus just over flat ground (an avatar), camera high up: a
        // ridge under the middle of the ray dips the whole-ray check but
        // must not move the camera-only one.
        let focus = Vec3::new(0.0, 6.0, 0.0);
        let dir = Vec3::new(0.6, 0.8, 0.0).normalize();
        let dist = 20.0;
        // Ridge at x ∈ [4, 8] towering to y = 14; flat y = 5 elsewhere.
        let ridged = |x: f32, _z: f32| if (4.0..=8.0).contains(&x) { 14.0 } else { 5.0 };
        let camera = focus + dir * dist;
        assert!(
            camera.y > 14.0 + crate::basis::view::TERRAIN_CLEARANCE,
            "camera is clear"
        );
        assert_eq!(
            clamp_distance_camera_only(
                focus,
                dir,
                dist,
                crate::basis::view::TERRAIN_CLEARANCE,
                ridged
            ),
            dist,
            "a clear camera must not be pulled in by ray-intermediate terrain"
        );
        assert!(
            clamp_distance_along_ray(
                focus,
                dir,
                dist,
                crate::basis::view::TERRAIN_CLEARANCE,
                ridged
            ) < dist,
            "sanity: the whole-ray check DOES clamp on the same scene"
        );
    }

    #[test]
    fn camera_only_clamp_pulls_in_a_buried_camera_minimally() {
        // Descending ray: the desired camera position is under ground;
        // the clamp walks inward only as far as the first clear sample.
        let focus = Vec3::new(0.0, 20.0, 0.0);
        let dir = Vec3::new(
            std::f32::consts::FRAC_1_SQRT_2,
            -std::f32::consts::FRAC_1_SQRT_2,
            0.0,
        );
        let dist = 24.0;
        let flat_ground = |_x: f32, _z: f32| 5.0;
        let clamped = clamp_distance_camera_only(
            focus,
            dir,
            dist,
            crate::basis::view::TERRAIN_CLEARANCE,
            flat_ground,
        );
        assert!(clamped < dist, "a buried camera must be pulled in");
        let p = focus + dir * clamped;
        assert!(
            p.y >= 5.0 + crate::basis::view::TERRAIN_CLEARANCE - 1e-4,
            "clamped camera {p:?} is below the clearance line"
        );

        // Fully buried ray (focus below clearance, pointing down): the
        // clamp bottoms out at the minimum distance rather than looping.
        let sunk = clamp_distance_camera_only(
            Vec3::new(0.0, 4.0, 0.0),
            Vec3::NEG_Y,
            dist,
            crate::basis::view::TERRAIN_CLEARANCE,
            flat_ground,
        );
        assert_eq!(sunk, cfg::TERRAIN_CLAMP_MIN_DIST);
    }

    /// #1242 f166. Sequence: a laptop trackpad user reads
    /// "Middle-drag - pan camera" and has no middle button. The obvious
    /// fix - `modifier_pan: Some(AltLeft)` - makes it WORSE: the crate's
    /// `pan_pressed` is `modifier && pressed(button_pan)`, so plain
    /// middle-drag would stop panning and Alt+MIDDLE would be asked for
    /// instead. Moving the button under the modifier is what actually
    /// adds Alt+right-drag, and `orbit_pressed`'s `!modifier_pan.pressed()`
    /// is what keeps the two off each other.
    #[test]
    fn alt_moves_pan_onto_the_right_button_and_releases_it_again() {
        assert_eq!(pan_binding(false), (MouseButton::Middle, None));
        assert_eq!(
            pan_binding(true),
            (MouseButton::Right, Some(KeyCode::AltLeft))
        );
        // The resting state must carry NO modifier, or middle-drag - the
        // binding the sheet has always advertised - stops working.
        assert_eq!(pan_binding(false).1, None);
    }

    /// #1242 f171, as its refuter corrected it: the grab is a BROWSER fix
    /// (winit derives the web delta from `movementX/Y`, which goes to zero
    /// once the OS cursor pins at the screen edge; native motion is raw
    /// device motion and already unbounded). It must be off whenever no
    /// camera drag is live, or the pointer stays captured.
    #[test]
    fn the_cursor_is_only_captured_while_a_drag_is_live() {
        let (grab, visible) = drag_cursor_grab(false);
        assert_eq!(grab, bevy::window::CursorGrabMode::None);
        assert!(visible, "a released drag must give the pointer back");

        let (grab, visible) = drag_cursor_grab(true);
        assert_ne!(grab, bevy::window::CursorGrabMode::None);
        assert!(
            !visible,
            "a pointer visibly stuck at the screen edge while the view turns is its own lie"
        );
    }

    /// **Mouse look holds the pointer for the world** (#1754): while it looks
    /// the gate holds and hides the pointer as a drag does and turns egui's
    /// pointer input off - so the hidden pointer cannot hover or click a
    /// window - telling egui the pointer is gone as it does, once; and once
    /// Esc frees it, all three come back.
    #[test]
    fn mouse_look_holds_the_pointer_for_the_world() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy_egui::input::EguiInputEvent;

        let handed = |world: &World| -> Vec<(Entity, bevy_egui::egui::Event)> {
            world
                .resource::<Messages<EguiInputEvent>>()
                .iter_current_update_messages()
                .map(|message| (message.context, message.event.clone()))
                .collect()
        };
        let mut world = World::new();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<Messages<EguiInputEvent>>();
        world.insert_resource(FirstPerson::mouse_looking());
        let context = world.spawn(bevy_egui::EguiContext::default()).id();
        let window = world
            .spawn((
                bevy::window::CursorOptions::default(),
                bevy::window::PrimaryWindow,
            ))
            .id();
        world
            .run_system_once(gate_camera_on_gui)
            .expect("the gate runs");
        let cursor = world
            .get::<bevy::window::CursorOptions>(window)
            .expect("a cursor");
        assert_ne!(cursor.grab_mode, bevy::window::CursorGrabMode::None);
        assert!(!cursor.visible, "hidden, as under a drag");
        let settings = world
            .get::<bevy_egui::EguiContextSettings>(context)
            .expect("settings");
        assert!(pointer_input_off(settings), "egui hears no pointer");
        // A context that holds no button is let go of none.
        let gone = vec![(context, bevy_egui::egui::Event::PointerGone)];
        assert_eq!(handed(&world), gone, "egui told the pointer is gone");
        world
            .run_system_once(gate_camera_on_gui)
            .expect("the gate runs");
        assert_eq!(handed(&world), gone, "and told once");

        world.insert_resource(FirstPerson::default());
        world
            .run_system_once(gate_camera_on_gui)
            .expect("the gate runs");
        let cursor = world
            .get::<bevy::window::CursorOptions>(window)
            .expect("a cursor");
        assert_eq!(cursor.grab_mode, bevy::window::CursorGrabMode::None);
        assert!(cursor.visible);
        let input = &world
            .get::<bevy_egui::EguiContextSettings>(context)
            .expect("settings")
            .input_system_settings;
        assert!(
            input.run_write_window_pointer_moved_messages
                && input.run_write_pointer_button_messages
                && input.run_write_mouse_wheel_messages_system,
            "egui's pointer back"
        );
    }

    /// **Mouse look hands egui its pointer over** (#1754): from the frame its
    /// pointer input goes off egui hears nothing more of the pointer, so what
    /// it last heard would stand. The press that took the pointer back is let
    /// go where the pointer is - and a button egui does not hold is not, as a
    /// release can be a click - the pointer is gone, and a text field gives
    /// the keyboard up.
    #[test]
    fn mouse_look_hands_egui_its_pointer_over() {
        use bevy_egui::egui::{self, Event, PointerButton, pos2};

        let mut ctx = egui::Context::default();
        let at = pos2(100.0, 80.0);
        let input = egui::RawInput {
            events: vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            ..Default::default()
        };
        let _ = ctx.run_headless(input, |_| {});
        let chat = egui::Id::new("chat");
        ctx.memory_mut(|memory| memory.request_focus(chat));
        assert_eq!(
            pointer_hand_over(&mut ctx),
            vec![
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
                Event::PointerGone,
            ]
        );
        assert!(
            !ctx.memory(|memory| memory.has_focus(chat)),
            "the text field gave the keyboard up"
        );
    }

    /// #2066. The world camera draws nothing while the loading page covers a
    /// world still being built, draws it again as soon as it is built - so
    /// that a frame of it is drawn before the page goes - and is left as it
    /// was spawned everywhere else.
    #[test]
    fn the_camera_rests_behind_the_loading_page_until_the_world_is_built() {
        use bevy::state::app::StatesPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<AppState>()
            .add_systems(Update, rest_behind_loading_page);
        let camera = app.world_mut().spawn(WorldCamera).id();
        let layers = |app: &mut App| {
            app.update();
            app.update();
            app.world().get::<RenderLayers>(camera).cloned()
        };
        let enter = |app: &mut App, state: AppState| {
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(state);
        };
        assert_eq!(layers(&mut app), None, "the login page's backdrop is drawn");
        enter(&mut app, AppState::Loading);
        assert_eq!(layers(&mut app), Some(RenderLayers::none()), "resting");
        app.insert_resource(crate::world_builder::WorldCompiled);
        assert_eq!(layers(&mut app), None, "built, and drawn behind the page");
        enter(&mut app, AppState::InGame);
        assert_eq!(layers(&mut app), None, "and drawn in play");
        // An in-place rebuild takes the marker down in play: a veil, not a
        // page, and the world shows through it.
        app.world_mut()
            .remove_resource::<crate::world_builder::WorldCompiled>();
        assert_eq!(layers(&mut app), None, "a journey's veil hides nothing");
    }

    /// Which of the two `Startup` camera spawns applies first (#1317).
    #[derive(Clone, Copy, Debug)]
    enum SpawnOrder {
        WorldFirst,
        PreviewFirst,
    }

    /// The app's two cameras and bevy_egui's context picker, and nothing
    /// else - the shape `run()` ships, minus everything that needs a
    /// window. `MinimalPlugins` carries no render world, and no component
    /// either spawn puts on its camera needs one to exist.
    fn boot_with_two_cameras(order: SpawnOrder, settings: EguiGlobalSettings) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(settings)
            .init_resource::<Assets<Image>>()
            .init_resource::<bevy_egui::EguiUserTextures>();
        match order {
            SpawnOrder::WorldFirst => {
                app.add_systems(
                    Startup,
                    (spawn_orbit_camera, crate::item_preview::setup_preview).chain(),
                );
            }
            SpawnOrder::PreviewFirst => {
                app.add_systems(
                    Startup,
                    (crate::item_preview::setup_preview, spawn_orbit_camera).chain(),
                );
            }
        }
        // Registered exactly as `EguiPlugin` registers it, gate included.
        app.add_systems(
            PreUpdate,
            bevy_egui::setup_primary_egui_context_system
                .run_if(|s: Res<EguiGlobalSettings>| s.auto_create_primary_context),
        );
        app.update();
        app
    }

    /// `(is the world camera, is the preview camera)` for every entity
    /// that carries `PrimaryEguiContext` after the first frame.
    fn primary_context_holders(app: &mut App) -> Vec<(bool, bool)> {
        let mut holders = app.world_mut().query_filtered::<(
            Has<WorldCamera>,
            Has<crate::item_preview::PreviewCamera>,
        ), With<PrimaryEguiContext>>();
        holders.iter(app.world()).collect()
    }

    /// #1317. Exactly one primary egui context, on the world camera, no
    /// matter whose spawn lands first.
    #[test]
    fn the_world_camera_owns_the_egui_context_whichever_camera_spawns_first() {
        for order in [SpawnOrder::WorldFirst, SpawnOrder::PreviewFirst] {
            let mut app = boot_with_two_cameras(order, egui_global_settings());
            assert_eq!(
                primary_context_holders(&mut app),
                vec![(true, false)],
                "{order:?}: the primary egui context must sit on the world \
                 camera and nowhere else"
            );
        }
    }

    /// #1317, the control: with bevy_egui's default left on, the preview
    /// camera spawning first is enough to hand it a primary context. That
    /// is the shipped wasm failure - egui drawing through an inactive
    /// off-screen camera - so this is the proof that the test above can
    /// see the thing it guards against.
    #[test]
    fn auto_create_primary_context_is_a_spawn_order_race() {
        let mut app =
            boot_with_two_cameras(SpawnOrder::PreviewFirst, EguiGlobalSettings::default());
        let holders = primary_context_holders(&mut app);
        assert!(
            holders.iter().any(|&(_, preview)| preview),
            "with the automatic pick on, the preview camera should have won \
             a context of its own; holders: {holders:?}"
        );
    }

    /// A record wearing `body`, resolved, on the preset the editor fits to it.
    fn winged_wearing(body: crate::pds::avatar::EngineAvatarRecord) -> crate::pds::AvatarRecord {
        crate::pds::avatar::locomotion::fitted_record(body)
    }

    /// `family`'s default winged body, its size set that share of the way
    /// along the envelope when `size` gives one.
    fn winged_body(
        family: symbios_avatar::WingedFamily,
        size: Option<f32>,
    ) -> crate::pds::avatar::EngineAvatarRecord {
        let mut body = crate::pds::avatar::locomotion::default_winged(family);
        if let (Some(share), symbios_avatar::Archetype::Winged(params)) =
            (size, &mut body.archetype)
        {
            let (low, high) = symbios_avatar::WingedParams::size_envelope();
            params.size = low + (high - low) * share;
        }
        body.sanitize();
        body
    }

    /// **A winged body's orbit stands at its eyes, its radius following its
    /// height** (#1880, as #1804 framed a beast): on the owl, the bat and the
    /// glider, and the smallest, a middling and the largest owl, a landing cuts the focus to
    /// the eyes' height over the chassis - its seated eyes, ahead of the
    /// engine's landmark - and the radius to the person's 12 m in proportion
    /// to how tall it stands, from 5 m to 12 m; the follow keeps the
    /// focus there as the chassis moves, and the ground clamp is told its
    /// eyes. A bird-led body - upright, as a person is - was framed as a
    /// person: the focus at the chassis' origin and the radius 12 m, about an
    /// owl of 0.67 m.
    #[test]
    fn a_winged_bodys_orbit_stands_at_its_eyes_and_follows_its_height() {
        use symbios_avatar::WingedFamily;
        let mut bodies = Vec::new();
        for family in [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider] {
            bodies.push((format!("{family:?}"), winged_body(family, None)));
        }
        for (name, share) in [
            ("small owl", 0.0),
            ("middling owl", 0.5),
            ("large owl", 1.0),
        ] {
            bodies.push((
                String::from(name),
                winged_body(WingedFamily::Bird, Some(share)),
            ));
        }
        let mut radii = Vec::new();
        for (name, body) in bodies {
            let record = winged_wearing(body.clone());
            let p = on_foot(&record).clone();
            let avatar = built(&body);
            let eyes = first_person::rest_eye_line(&avatar).expect("a head");
            // Its seated eyes, ahead of the landmark the engine puts by the
            // person rule at the back of the skull.
            let landmark = avatar
                .rig
                .landmarks()
                .get(symbios_avatar::rig::Landmark::EyeLine)
                .expect("an eye line")
                .position;
            assert!(
                avatar.parts.eyes.is_some() && eyes.z > landmark.z,
                "{name}: the eyes {eyes} against the landmark {landmark}"
            );
            let mut app = follow_app();
            app.init_resource::<BeastFraming>();
            app.insert_resource(crate::state::LiveAvatarRecord(record.clone()));
            let at = Vec3::new(140.0, 12.0, -60.0);
            let chassis = app
                .world_mut()
                .spawn((Transform::from_translation(at), LocalPlayer))
                .id();
            hang(&mut app, &record, avatar, chassis);
            app.world_mut().spawn(astray());
            app.world_mut()
                .write_message(crate::player::FacingSet(Quat::IDENTITY, None));
            app.update();

            let cam = orbit(&mut app);
            let root_y = -p.total_height() / 2.0;
            let focus = at + Vec3::Y * (root_y + eyes.y);
            println!("{name}: eyes {eyes}, landmark {landmark}");
            assert!(
                cam.target_focus.distance(focus) < 1e-5,
                "{name}: focus {} against the eyes' {focus}",
                cam.target_focus
            );
            let radius = beast_rest_radius(p.stand_height());
            assert!(
                (cam.target_radius - radius).abs() < 1e-5,
                "{name}: radius {} against {radius}",
                cam.target_radius
            );
            assert_eq!(cam.radius, Some(cam.target_radius), "{name}");
            println!(
                "{name}: stand {:.3} m, eyes {:.3} m over the feet at z {:.3}, lift {:.3} m, \
                 radius {:.2} m",
                p.stand_height(),
                eyes.y,
                eyes.z,
                root_y + eyes.y,
                cam.target_radius,
            );
            radii.push((name.clone(), cam.target_radius));

            let moved = at + Vec3::new(1.0, 0.5, -2.0);
            app.world_mut()
                .entity_mut(chassis)
                .insert(Transform::from_translation(moved));
            app.update();
            let cam = orbit(&mut app);
            assert!(
                cam.target_focus
                    .distance(moved + Vec3::Y * (root_y + eyes.y))
                    < 1e-5,
                "{name}"
            );
            let framing = app.world().resource::<BeastFraming>();
            assert_eq!(BeastFraming::eyes_of(Some(framing)), Some(eyes.y), "{name}");
        }
        let radius = |name: &str| radii.iter().find(|(n, _)| n == name).expect("framed").1;
        assert!(
            radius("large owl") > radius("middling owl")
                && radius("middling owl") > radius("Bird")
                && radius("Bird") >= radius("small owl"),
            "a larger bird stands the camera farther off: {radii:?}"
        );
        // The largest owl the record allows stands 2.7 m, and is framed at the
        // 12 m ceiling; the three defaults, cat to dog sized, at the 5 m floor.
        for name in ["Bird", "Bat", "Glider"] {
            assert_eq!(
                radius(name),
                cfg::BEAST_ORBIT_RADIUS_MIN,
                "{name} is framed at {} m: {radii:?}",
                radius(name)
            );
        }
    }

    /// **A winged body drawn as the stand-in person is framed at its back**
    /// (#1880): an older cached worker builds a winged record as the person
    /// it knew, whose eyes are nothing to do with it, so the focus stands at
    /// the height the record knows, as a beast's does before its body lands.
    #[test]
    fn a_winged_body_drawn_as_a_person_is_framed_at_its_back() {
        let record = winged_wearing(winged_body(symbios_avatar::WingedFamily::Bat, None));
        let p = on_foot(&record).clone();
        let back = p.stand_height() - p.total_height() / 2.0;
        let mut app = follow_app();
        app.insert_resource(crate::state::LiveAvatarRecord(record.clone()));
        let at = Vec3::new(1.0, 2.0, 3.0);
        let chassis = app
            .world_mut()
            .spawn((Transform::from_translation(at), LocalPlayer))
            .id();
        hang(
            &mut app,
            &record,
            built(&symbios_avatar::AvatarRecord::default()),
            chassis,
        );
        app.world_mut().spawn(astray());
        app.update();
        assert!(orbit(&mut app).target_focus.distance(at + Vec3::Y * back) < 1e-5);
    }

    /// A follow app stepping `hz` frames a second, its chassis at `y` in the
    /// flight `mode`, the clock started.
    fn flying_app(hz: f32, y: f32, mode: crate::player::FlightMode) -> (App, Entity) {
        use bevy::time::TimeUpdateStrategy;
        let mut app = follow_app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(1.0 / hz),
        ));
        let chassis = app
            .world_mut()
            .spawn((Transform::from_xyz(5.0, y, 5.0), LocalPlayer, in_mode(mode)))
            .id();
        app.world_mut().spawn(astray());
        // Two frames to start the clock.
        app.update();
        app.update();
        (app, chassis)
    }

    /// A body's flight in `mode`.
    fn in_mode(mode: crate::player::FlightMode) -> crate::player::Flight {
        let mut flight = crate::player::Flight::default();
        flight.set_mode_for_tests(mode);
        flight
    }

    /// One frame with the chassis at `y` in `mode`: the focus height after it.
    fn fly_frame(app: &mut App, chassis: Entity, y: f32, mode: crate::player::FlightMode) -> f32 {
        app.world_mut()
            .entity_mut(chassis)
            .insert((Transform::from_xyz(5.0, y, 5.0), in_mode(mode)));
        app.update();
        orbit(app).target_focus.y
    }

    /// A glide down at 3 m/s from 40 m for two seconds, then the quarter
    /// second a landing settles in, the body still (`flight::LAND_S`), as the
    /// game lands it: the body's height, the focus' at the end of the glide,
    /// and the largest step the focus took in a frame from the touch-down on.
    fn glide_down_and_land(app: &mut App, chassis: Entity, hz: f32) -> (f32, f32, f32) {
        use crate::player::FlightMode;
        let fall = 3.0 / hz;
        let mut y = 40.0f32;
        let mut focus = y;
        for _ in 0..(2.0 * hz) as usize {
            y -= fall;
            focus = fly_frame(app, chassis, y, FlightMode::Glide);
        }
        let glided = focus;
        let mut worst = 0.0f32;
        for _ in 0..(0.25 * hz).round() as usize {
            let now = fly_frame(app, chassis, y, FlightMode::Land);
            worst = worst.max((now - focus).abs());
            focus = now;
        }
        (y, glided, worst)
    }

    /// **The focus eases down after a landing** (#1880): a body gliding down at
    /// 3 m/s, its focus damped a fifth of a second behind its height
    /// (#1861), touches down, settles the quarter second a landing takes and
    /// is on its feet, as the game lands it (Glide, Land, Ground); on every
    /// frame from the touch-down on, at 60 and at 144 frames a second, the
    /// focus moves no farther than the body fell in one frame of the flight,
    /// and within two seconds it stands on the body. The lag is about 0.6 m as
    /// it touches down and about 0.17 m as it stands: cleared there, that came
    /// back in the one frame. A body that never flew is framed at its own
    /// height, to the bit.
    #[test]
    fn the_focus_eases_down_after_a_landing() {
        use crate::player::FlightMode;
        for hz in [60.0f32, 144.0] {
            let (mut app, chassis) = flying_app(hz, 40.0, FlightMode::Glide);
            let fall = 3.0 / hz;
            let (y, glided, mut worst) = glide_down_and_land(&mut app, chassis, hz);
            let lag = glided - y;
            assert!(
                lag > 0.4,
                "{hz} Hz: the premise, the focus lags {lag} m behind"
            );
            let mut was = orbit(&mut app).target_focus.y;
            let standing = was - y;
            assert!(
                (0.1..0.25).contains(&standing),
                "{hz} Hz: the lag as it stands is {standing} m"
            );
            for _ in 0..(2.0 * hz) as usize {
                let now = fly_frame(&mut app, chassis, y, FlightMode::Ground);
                worst = worst.max((now - was).abs());
                was = now;
            }
            println!(
                "{hz} Hz: lag at touch-down {lag:.3} m, on its feet {standing:.3} m, largest \
                 step after {worst:.4} m"
            );
            assert!(
                worst <= fall + 1e-4,
                "{hz} Hz: the focus stepped {worst} m in a frame (a frame's fall is {fall})"
            );
            assert_eq!(
                was, y,
                "{hz} Hz: after two seconds the focus is not on the body"
            );
        }

        // Never flown: the chassis' height itself, a negative zero kept.
        let mut air = AirFocus::default();
        assert_eq!(
            air.focus_y(FlightMode::Ground, -0.0, 1.0 / 60.0).to_bits(),
            (-0.0f32).to_bits()
        );
    }

    /// **A body moved in flight is framed where it arrives** (#1880). Return
    /// to Spawn, Go to selection, a gateway and the fall rescue move a body
    /// and set it on its feet in one step (`flight::set_down`): from a glide,
    /// from the middle of a landing, and with the landing's facing said
    /// (`FacingSet`) though it moved only a metre, the focus is on the body
    /// on the first frame. Eased as a landing's lag, the old height fell
    /// 95 m over a second (92.4 m on the first frame of 60).
    #[test]
    fn a_body_moved_in_flight_is_framed_where_it_arrives() {
        use crate::player::FlightMode;
        let hz = 60.0;
        for case in ["from a glide", "from a landing", "facing set"] {
            let (mut app, chassis) = flying_app(hz, 100.0, FlightMode::Glide);
            let to = if case == "facing set" {
                let (y, ..) = glide_down_and_land(&mut app, chassis, hz);
                for _ in 0..3 {
                    fly_frame(&mut app, chassis, y, FlightMode::Land);
                }
                app.world_mut()
                    .write_message(crate::player::FacingSet(Quat::IDENTITY, None));
                y - 1.0
            } else {
                for _ in 0..(2.0 * hz) as usize {
                    fly_frame(&mut app, chassis, 100.0, FlightMode::Glide);
                }
                if case == "from a landing" {
                    for _ in 0..6 {
                        fly_frame(&mut app, chassis, 100.0, FlightMode::Land);
                    }
                }
                5.0
            };
            let focus = fly_frame(&mut app, chassis, to, FlightMode::Ground);
            assert_eq!(focus, to, "{case}: the focus stands at {focus} over {to}");
            let later = fly_frame(&mut app, chassis, to, FlightMode::Ground);
            assert_eq!(later, to, "{case}");
        }
    }

    /// **A NaN in flight does not stay in the focus** (#1880, as #867 kept
    /// one out of the chassis). One frame of a height that is not a number in
    /// a glide, then a second's more glide: the focus is a number again, on
    /// the body. One on the last frame of a landing: on its feet the focus is
    /// on the body. Carried, the NaN stood in the focus for good.
    #[test]
    fn a_nan_in_flight_does_not_stay_in_the_focus() {
        use crate::player::FlightMode;
        let hz = 60.0;
        let (mut app, chassis) = flying_app(hz, 20.0, FlightMode::Glide);
        for _ in 0..30 {
            fly_frame(&mut app, chassis, 20.0, FlightMode::Glide);
        }
        fly_frame(&mut app, chassis, f32::NAN, FlightMode::Glide);
        let mut focus = f32::NAN;
        for _ in 0..60 {
            focus = fly_frame(&mut app, chassis, 20.0, FlightMode::Glide);
        }
        assert!(
            (focus - 20.0).abs() < 1e-3,
            "a second after a NaN the focus is {focus}"
        );

        for _ in 0..14 {
            fly_frame(&mut app, chassis, 20.0, FlightMode::Land);
        }
        fly_frame(&mut app, chassis, f32::NAN, FlightMode::Land);
        for _ in 0..600 {
            focus = fly_frame(&mut app, chassis, 20.0, FlightMode::Ground);
        }
        assert_eq!(focus, 20.0, "ten seconds on its feet the focus is {focus}");
    }

    /// **A take-off while the focus still eases down is no cut** (#1880).
    /// Landed from a glide at 3 m/s, the focus a little over the body still,
    /// the body leaps off again a tenth of a second later and climbs at
    /// 1 m/s: the focus moves on from where it stood, no farther in a frame
    /// than the body climbs in one. Cut to the body, it dropped the ~0.1 m it
    /// still stood over it in the one frame.
    #[test]
    fn a_take_off_while_the_focus_eases_down_is_no_cut() {
        use crate::player::FlightMode;
        let hz = 60.0;
        let (mut app, chassis) = flying_app(hz, 40.0, FlightMode::Glide);
        let (mut y, ..) = glide_down_and_land(&mut app, chassis, hz);
        let mut was = orbit(&mut app).target_focus.y;
        for _ in 0..6 {
            was = fly_frame(&mut app, chassis, y, FlightMode::Ground);
        }
        assert!(
            was - y > 0.05,
            "the premise: the focus stands {} m over",
            was - y
        );
        let climb = 1.0 / hz;
        let mut worst = 0.0f32;
        for frame in 0..30 {
            y += climb;
            let mode = if frame < 10 {
                FlightMode::Takeoff
            } else {
                FlightMode::Flap
            };
            let now = fly_frame(&mut app, chassis, y, mode);
            worst = worst.max((now - was).abs());
            was = now;
        }
        println!("largest step over the take-off {worst:.4} m");
        assert!(
            worst <= climb + 1e-4,
            "the focus stepped {worst} m in a frame (a frame's climb is {climb})"
        );
    }
}
