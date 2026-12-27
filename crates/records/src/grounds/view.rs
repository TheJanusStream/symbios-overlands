//! How an arrival looks over the ground it stands on: the seeder chooses the spot on its probe
//! (`overlands_worlds::room::viewpoint`), the compile lifts the look over the world's own ground.

/// The steps the arrival pitch is lowered in from the orbit's rest (rad).
pub const PITCH_STEP: f32 = 0.01;

/// How high over the ground behind the landing the arrival camera's eye must
/// stand (m): the clearance the orbit camera keeps in play. A lower eye was
/// let through once (#2075), and the camera then slid in along its line to
/// find its metre and ended inside the visitor's own back.
pub const EYE_CLEARANCE: f32 = crate::basis::view::TERRAIN_CLEARANCE;

/// How much more than [`EYE_CLEARANCE`] the arrival camera is given over the
/// world's own ground ([`pitch_over_ground`], m): a body standing after its
/// fall stands a little lower than it was set down, and its camera with it.
pub const EYE_SLACK: f32 = 0.3;

/// The steepest an arrival camera is lifted to over rising ground
/// ([`pitch_over_ground`], rad): about 50 degrees, over any slope a landing
/// is left on, and still a look ahead rather than one from straight above.
pub const MAX_LIFTED_PITCH: f32 = 0.9;

/// How far up from the ground the body the camera looks at stands (m) -
/// the spawn's own set-down ([`crate::basis::bodies::SPAWN_HEIGHT_OFFSET`]).
pub const FOCUS_UP: f32 = crate::basis::bodies::SPAWN_HEIGHT_OFFSET;

/// The pitch an arrival at `landing` facing `yaw_deg` takes over `ground` -
/// the world's own, height by centred world XZ - when it was given `pitch`
/// (#2075): the same where the camera stands clear at its rest distance, else
/// steeper by [`PITCH_STEP`]s until it does.
///
/// The probe that chose the landing reads the ground every ten metres or so,
/// and a bank between two of its samples can stand where the camera wants to.
/// The orbit camera then slid in along its line until the visitor's own back
/// filled the screen, and stayed there until they walked. Looking down over
/// the bank keeps the whole distance and the same way ahead.
pub fn pitch_over_ground(
    ground: impl Fn(f32, f32) -> f32,
    landing: [f32; 2],
    yaw_deg: f32,
    pitch: f32,
) -> f32 {
    let radius = crate::basis::view::ORBIT_RADIUS;
    // The way the body faces is -Z turned by its yaw; the camera is behind.
    let yaw = yaw_deg.to_radians();
    let behind = [libm::sinf(yaw), libm::cosf(yaw)];
    let focus = ground(landing[0], landing[1]) + FOCUS_UP;
    let clear = |pitch: f32| {
        let back = radius * libm::cosf(pitch);
        let under = ground(landing[0] + behind[0] * back, landing[1] + behind[1] * back);
        focus + radius * libm::sinf(pitch) >= under + EYE_CLEARANCE + EYE_SLACK
    };
    let mut lifted = pitch;
    while lifted < MAX_LIFTED_PITCH && !clear(lifted) {
        lifted += PITCH_STEP;
    }
    lifted
}
