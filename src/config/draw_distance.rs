//! Ground-cover draw distance (world_builder/draw_distance.rs, #1480), and
//! how one level of detail changes into the next (fade.rs, #2168).

/// How softly a level of detail changes into the next, or ends, out of the
/// box: the last share of its distance that the change is spread over. At
/// this one a tree of ten metres changes between 39 m and 60 m, and ground
/// cover thins out from 98 m to 150 m.
pub const SOFTNESS: f32 = 0.35;
/// The softest the slider goes, and its step. At none a change is made at one
/// distance, in one frame.
pub const SOFTEST: f32 = 0.7;
pub const SOFTNESS_STEP: f32 = 0.05;
/// How far off a tree is drawn in full, as a multiple of the usual distance:
/// the slider's ends and its step.
pub const FULL_DETAIL_MIN: f32 = 0.5;
pub const FULL_DETAIL_MAX: f32 = 4.0;
pub const FULL_DETAIL_STEP: f32 = 0.25;

/// The player's ground-cover draw distance out of the box (m from the
/// camera): past it, scattered and gridded copies up to
/// [`SMALL_MAX_M`] are not drawn. A plant that size is a few pixels
/// there, and the Understory's fog (300 m) still hides the next half of
/// the way.
pub const DEFAULT_M: f32 = 150.0;
/// The Settings slider's near end (m). Below it the pop-in would be at
/// the player's feet at the widest zoom.
pub const MIN_M: f32 = 50.0;
/// The slider's last distance before Unlimited (m).
pub const MAX_M: f32 = 400.0;
/// The slider's step and the grid every cut lands on (m), so that the parts
/// are walked and written anew at few of a slider's or a fog's steps.
pub const STEP_M: f32 = 25.0;
/// The slider's far end, shown as "Unlimited": a setting at or past it
/// cuts nothing, and ground cover is drawn out to the fog as it always
/// was. A finite number rather than infinity because the prefs file is
/// JSON, which has no infinity.
pub const UNLIMITED_M: f32 = MAX_M + STEP_M;
/// A copy whose drawn box is at most this big (its largest side, m) is
/// ground cover: cut at the setting.
pub const SMALL_MAX_M: f32 = 2.0;
/// A copy up to this big (m) is cut at the setting times
/// `MEDIUM_MAX_M / SMALL_MAX_M`, where a copy of the class's largest size
/// is as big on screen as the largest ground cover at its cut. Anything
/// bigger - trees, rocks, buildings - is never cut.
pub const MEDIUM_MAX_M: f32 = 4.0;

// The slider's stops are the grid: its ends and its default sit on it,
// the default between the ends, and no cut can land at zero.
const _: () = assert!(STEP_M > 0.0 && MIN_M >= STEP_M);
const _: () = assert!(MIN_M < DEFAULT_M && DEFAULT_M < MAX_M);
const _: () = assert!(MIN_M % STEP_M == 0.0 && MAX_M % STEP_M == 0.0);
const _: () = assert!(DEFAULT_M % STEP_M == 0.0);
const _: () = assert!(SMALL_MAX_M > 0.0 && SMALL_MAX_M < MEDIUM_MAX_M);
