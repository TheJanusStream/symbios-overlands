//! Ground-cover draw distance (world_builder/draw_distance.rs, #1480).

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
/// The slider's step and the grid every cut lands on (m). The grid is
/// what bounds how many distinct ranges the feature can ever make - see
/// [`WEBGL2_RANGE_SLOTS`].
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
/// Bevy 0.19.1's visibility-range table on WebGL2 (#1358): a uniform
/// buffer of exactly this many entries (`bevy_render`'s
/// `VISIBILITY_RANGE_UNIFORM_BUFFER_SIZE`, private), filled with every
/// distinct `VisibilityRange` the app has EVER used - slots are never
/// reused. On WebGL2, which has no GPU preprocessing, only the crossfade
/// (dither) shader reads it, and a zero-margin range never compiles that
/// shader, so overflowing it is not known to break anything; native GPU
/// culling reads the table too (`mesh_preprocess.wesl`), but as an
/// unsized storage buffer. The feature still stays well inside the
/// WebGL2 size by construction.
pub const WEBGL2_RANGE_SLOTS: usize = 64;

// The slider's stops are the grid: its ends and its default sit on it,
// the default between the ends, and no cut can land at zero.
const _: () = assert!(STEP_M > 0.0 && MIN_M >= STEP_M);
const _: () = assert!(MIN_M < DEFAULT_M && DEFAULT_M < MAX_M);
const _: () = assert!(MIN_M % STEP_M == 0.0 && MAX_M % STEP_M == 0.0);
const _: () = assert!(DEFAULT_M % STEP_M == 0.0);
const _: () = assert!(SMALL_MAX_M > 0.0 && SMALL_MAX_M < MEDIUM_MAX_M);
// Every cut lands on the grid between one step and the medium class's
// cut at the last distance, so that is how many distinct ranges there
// can ever be: half the WebGL2 table at most
// (`draw_distance::tests::ranges_stay_webgl2_safe`).
const _: () =
    assert!((MAX_M * (MEDIUM_MAX_M / SMALL_MAX_M) / STEP_M) as usize <= WEBGL2_RANGE_SLOTS / 2);
