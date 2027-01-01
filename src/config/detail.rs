//! Drawing less by itself (detail.rs, #2073).

use std::time::Duration;

/// A frame longer than this is a slow one: under 25 a second. A screen or
/// a battery saver that holds the game to 30 is not slow.
pub const SLOW: Duration = Duration::from_millis(40);
/// Longer than this is no frame but a pause.
pub const PAUSE: Duration = Duration::from_secs(1);
/// How long the frames are watched before they are judged.
pub const WINDOW: Duration = Duration::from_secs(5);
/// How long nothing is judged after an arrival, and after a step down:
/// textures still arrive, the grass is still laid, shaders are built.
pub const SETTLE: Duration = Duration::from_secs(6);
/// This many frames waiting for the graphics card (#2111) are one more
/// than it is let get behind: the next frame is put off.
pub const FRAMES_BEHIND: f64 = 5.0;
/// For so many seconds on end, and the region seen through an opening
/// becomes a still picture (#2102).
pub const BEHIND_SECS: usize = 3;
/// Ground cover (m) at the first step down, and at the second.
pub const LIGHT_COVER_M: f32 = 75.0;
pub const LEAN_COVER_M: f32 = 50.0;
/// The share of their steps the clouds are walked through in, likewise.
pub const LIGHT_CLOUDS: f32 = 0.7;
pub const LEAN_CLOUDS: f32 = 0.5;

/// The fur animals wear near the camera, as `(until, layers)`, the nearest
/// first, and how many layers all of them share. Three layers to 16 m are the
/// step the game's camera rests in ([`super::camera`]): it is what one sees of
/// one's own animal, and the last a slow machine gives up.
///
/// A layer costs its vertices and hardly its pixels, so the share is what
/// counts. Measured in a browser on a large card: 20 wolves in this fur took
/// half a millisecond more than bare, and bare ones two.
pub type Fur = (&'static [(f32, usize)], usize);
pub const FUR: Fur = (&[(4.0, 12), (8.0, 6), (16.0, 3)], 48);
/// The same at the first step down, and at the second.
pub const LIGHT_FUR: Fur = (&[(4.0, 6), (16.0, 3)], 18);
pub const LEAN_FUR: Fur = (&[(6.0, 3)], 6);

const _: () = assert!(LEAN_COVER_M >= super::draw_distance::MIN_M);
const _: () = assert!(LIGHT_COVER_M % super::draw_distance::STEP_M == 0.0);
