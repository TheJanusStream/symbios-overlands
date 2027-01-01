//! The clouds (`crate::clouds`, #1673, #2164): the defaults of the cloud
//! fields on `pds::Environment`, and what is derived from them. Clouds stand
//! on one floor at altitude `HEIGHT`, as tall as `SCALE` says, and cover
//! `COVER` of the sky, frayed by `SOFTNESS`, drifting along `wind_dir` at
//! `SPEED` m/s, lit by the scene's sun and sky, hazed into the horizon as
//! the sky is, and casting their shade into the sun's shadow cascades.
//! Picked to look right in WebGL2, without compute shaders.

/// Share of the sky the clouds cover. `0` is empty blue, `1` is
/// totally overcast.
pub const COVER: f32 = 0.45;
/// How much light the clouds take. Lets the user dial down a fully overcast
/// sky into a thin haze.
pub const DENSITY: f32 = 0.85;
/// How softly the clouds end: larger values make wisps of them, smaller ones
/// crisp towers.
pub const SOFTNESS: f32 = 0.18;
/// Cloud drift speed (m/s) along `WIND_DIR`.
pub const SPEED: f32 = 4.0;
/// How wide the clouds are (m), and with that how tall ([`DEPTH_SHARE`]).
pub const SCALE: f32 = 320.0;
/// Altitude (m) of the clouds' floor.
pub const HEIGHT: f32 = 250.0;
/// The colour of cloud the sun lights through (sRGB), warm-white by
/// default.
pub const COLOR: [f32; 3] = [1.0, 0.98, 0.94];
/// The colour of a cloud's base in the shade of the cloud between it
/// and the sun (sRGB), cool-grey by default.
pub const SHADOW_COLOR: [f32; 3] = [0.55, 0.62, 0.72];
/// 2D drift direction in world XZ (will be normalised by the
/// shader). Need not be unit length here.
pub const WIND_DIR: [f32; 2] = [1.0, 0.3];
/// How tall a grown cloud is beside the room's `cloud_scale` (#2164), and
/// beside that under a whole overcast, which lies flatter.
pub const DEPTH_SHARE: f32 = 0.42;
pub const OVERCAST_DEPTH: f32 = 0.55;
/// The most of it beside how high they hang.
pub const LOW_DEPTH: f32 = 0.8;
/// The least and the most of it (m), whatever a record's scale.
pub const DEPTHS: (f32, f32) = (4.0, 420.0);
/// The most steps a look through the clouds takes, and in a browser.
pub const STEPS: f32 = 96.0;
pub const WEB_STEPS: f32 = 64.0;

/// The field value a cloud's edge sits on for each twentieth of
/// `cloud_cover` from 0.05 to 0.95: the field's `(1 - cover)`
/// quantile, so the clouds cover that share of the sky (#1673).
/// Measured on the noise that used to be the field, whose values the map of
/// today is spread as (`clouds::maps`);
/// `clouds::tests::a_cover_covers_its_share_of_the_sky` measures it on the
/// map. `clouds::threshold` adds the two ends, a softness clear of the
/// field's range (`FIELD_MAX`, `FIELD_MIN`), so no cover is a clear sky and a
/// full one a whole one.
///
/// Before #1673 the cut was `1 - cover`, and the field's values
/// bunch around one half (its standard deviation is 0.128), so a
/// cover of 0.3 drew clouds over 6% of the sky, 0.6 over 77% and
/// 0.75 over 98% - while the deck was a pale veil, nobody saw it.
pub const FIELD_THRESHOLDS: [f32; 19] = [
    0.7096, 0.6680, 0.6382, 0.6134, 0.5916, 0.5714, 0.5525, 0.5344, 0.5167, 0.4992, 0.4818, 0.4642,
    0.4461, 0.4272, 0.4072, 0.3854, 0.3607, 0.3311, 0.2897,
];
/// Bounds on the field: `clouds::maps` keeps inside of them.
/// A deck whose clouds begin above the one has none, and casts no
/// shadow; one whose clouds begin below the other is cloud whole.
pub const FIELD_MAX: f32 = 0.94;
pub const FIELD_MIN: f32 = 0.06;
/// How far the field's values lie from one half, as the spread of a bell
/// curve: what was measured of the field the table was made for, and what
/// `clouds::maps` gives the map that has taken its place (#2164).
pub const FIELD_SPREAD: f32 = 0.128;

/// The share of the direct sun a cloud of full density takes off
/// the ground below it (#1673): all of it, as a real cloud's
/// shadow does, so a cloud's shade is its density - what the eye
/// sees through it is what the sun gets through. Anything less
/// hardly reads once the sky's light and the tonemapper have had
/// it: taking half the sun off sunlit paving darkened it on screen
/// by 15% (measured on the #1673 sheets).
pub const SHADOW_STRENGTH: f32 = 1.0;
/// From this cover up the clouds' shade weakens, to none under a
/// whole overcast. An overcast lets no sun through anywhere, so its
/// shade has no edges to drift: it would only darken everything
/// near the camera, where the shadow cascades reach, against the
/// sunlit ground past them - and a seeded room's key light is
/// already dimmed for its cover (`sun_illuminance` falls 45% from
/// clear to overcast), so the overcast's dimness is in it already.
pub const OVERCAST_FROM: f32 = 0.6;
/// A shadow reach within this share of the one the deck was given
/// is not a change (`clouds::follow_shadow_reach`): the shade's
/// fade spans nearly half the reach, so a 5% lag never shows, and
/// a zoom does not rebuild the material every frame.
pub const REACH_RETUNE_SHARE: f32 = 0.05;
