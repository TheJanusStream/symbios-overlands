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

/// Where over the ground the camera of an arrival at `landing` rests, facing
/// `yaw_deg` and looking down by `pitch` (rad): behind the body.
pub fn camera_rest(landing: [f32; 2], yaw_deg: f32, pitch: f32) -> [f32; 2] {
    let yaw = yaw_deg.to_radians();
    let back = crate::basis::view::ORBIT_RADIUS * libm::cosf(pitch);
    [
        landing[0] + libm::sinf(yaw) * back,
        landing[1] + libm::cosf(yaw) * back,
    ]
}

/// How far ahead an arrival on a square of Berlin is to see the ground, or
/// what stands on it there ([`step_to_see`], m).
const SIGHT: f32 = 60.0;

/// How high over the ground there it is to see (m): a door.
const DOOR: f32 = 2.5;

/// How far under the camera the ground close by is to lie (m), and how far
/// before the visitor that is asked: a bank there fills the picture.
const UNDER: f32 = 1.5;
const CLOSE: f32 = 12.0;

/// The most an arrival steps forward to see ([`step_to_see`], m), and the
/// steps it is tried in.
const STEP_MOST: f32 = 16.0;
const STEP: f32 = 2.0;

/// Where an arrival at `landing`, facing `yaw_deg` with its camera at
/// `pitch` (rad), sees over `ground` - the world's own, height by centred
/// world XZ: there, or the first spot straight ahead that `stands` lets a
/// body stand on, from where no ground hides what is [`SIGHT`] metres before
/// it. Where none is near, `landing`.
///
/// A square of Berlin is landed on without its ground being known: one
/// visitor stood in a ditch before an embankment, and saw its slope and the
/// tops of the chimneys behind it (#2148).
pub fn step_to_see(
    ground: impl Fn(f32, f32) -> f32,
    stands: impl Fn([f32; 2]) -> bool,
    landing: [f32; 2],
    yaw_deg: f32,
    pitch: f32,
) -> [f32; 2] {
    let radius = crate::basis::view::ORBIT_RADIUS;
    let yaw = yaw_deg.to_radians();
    let ahead = [-libm::sinf(yaw), -libm::cosf(yaw)];
    let on = |along: f32| [landing[0] + ahead[0] * along, landing[1] + ahead[1] * along];
    let height = |along: f32| {
        let [x, z] = on(along);
        ground(x, z)
    };
    let back = radius * libm::cosf(pitch);
    let sees = |from: f32| {
        let eye = height(from) + FOCUS_UP + radius * libm::sinf(pitch);
        let rise = (height(from + SIGHT) + DOOR - eye) / (SIGHT + back);
        (1..(SIGHT / STEP) as u32).all(|k| {
            let out = k as f32 * STEP;
            let low = if out <= CLOSE { UNDER } else { 0.0 };
            let ground = height(from + out);
            eye - low >= ground && eye + rise * (out + back) >= ground
        })
    };
    if sees(0.0) {
        return landing;
    }
    (1..=(STEP_MOST / STEP) as u32)
        .map(|k| k as f32 * STEP)
        .find(|&along| stands(on(along)) && sees(along))
        .map_or(landing, on)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #2148: before an embankment an arrival steps up onto it, straight
    /// ahead; on level ground, on a slope one sees up and before a hill too
    /// far to step over it stays where it is, and it steps nowhere it could
    /// not stand.
    #[test]
    fn an_arrival_steps_out_of_a_ditch() {
        let bank =
            |at: f32, high: f32| move |_: f32, z: f32| ((-z - at) / 4.0).clamp(0.0, 1.0) * high;
        let see = |ground: &dyn Fn(f32, f32) -> f32, stands: bool| {
            step_to_see(ground, |_| stands, [3.0, 9.0], 0.0, 0.13)
        };
        // Facing 0 is -z: the bank begins 5 m ahead and rises 5 m in 4.
        let [x, z] = see(&bank(-4.0, 5.0), true);
        assert!(x == 3.0 && (-2.0..=2.0).contains(&z), "({x}, {z})");
        assert_eq!(see(&bank(-4.0, 5.0), false), [3.0, 9.0]);
        assert_eq!(see(&|_, _| 34.0, true), [3.0, 9.0]);
        assert_eq!(see(&|_, z| -z * 0.08, true), [3.0, 9.0]);
        assert_eq!(see(&bank(25.0, 12.0), true), [3.0, 9.0]);
    }
}
