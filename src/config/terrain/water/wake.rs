/// Lifetime of a `SplashRing` spawned on water Enter/Exit. Short:
/// an entry splash is a brief event, not a lingering swell.
pub const SPLASH_LIFETIME: f32 = 0.9;
/// Lifetime of a `RadialRipple` shed during slow Dwell.
///
/// NOTE: with `DWELL_MIN_SPEED` (2.0) ≥
/// `DIRECTIONAL_SPEED_THRESHOLD` (1.2), every Dwell stamp is
/// now a `DirectionalWake` - the `RadialRipple` Dwell path
/// (and therefore this constant) is currently unreachable.
/// Kept because slow-wade ripples were a deliberate design
/// casualty of the #254 raw-speed gate, not a removed
/// feature; restoring them would re-enable this path.
pub const RIPPLE_LIFETIME: f32 = 2.2;
/// Lifetime of a `DirectionalWake` shed during Dwell. Long
/// enough that the trail persists clearly behind a moving
/// boat then fades. Bounded deliberately: at the widened
/// `DWELL_SPACING` this keeps the live-stamp count well
/// under the 32-slot per-plane uniform cap even at high
/// speed (e.g. 20 m/s ÷ 2.5 m × 2.0 s ≈ 16), so the shader
/// sums a sparse readable wake instead of a saturated pile.
pub const WAKE_LIFETIME: f32 = 2.0;
/// Distance (m) of avatar travel per shed Dwell
/// perturbation. Distance-gated (not time-gated), so the
/// spatial wake density is a fixed one-per-`DWELL_SPACING`
/// regardless of speed or framerate.
///
/// Tuned as a *vehicle-wake* knob: since Dwell only fires
/// at raw speed ≥ `DWELL_MIN_SPEED` (2.0 m/s), this is no
/// longer a footfall cadence. A single shader teardrop is
/// `wake_decay_radius·(0.8 + 0.3·speed)` long - ≥ 5.6 m
/// even at the 2 m/s gate with the default decay radius of
/// 4.0 - so consecutive stamps at 2.5 m still overlap into
/// a continuous wake with no dotting, while emitting ~4×
/// fewer overlapping stamps than the old 0.6 m (which
/// saturated the uniform cap into an unrealistic
/// accumulation ridge, chainlink #254).
pub const DWELL_SPACING: f32 = 2.5;
/// Minimum speed (m/s) for Dwell to shed anything. Gated on
/// the **raw** contact-sample velocity
/// (avian `LinearVelocity` for the local player) - *not* a
/// smoothed position signal. The earlier dual-EMA gate
/// (fast vs slow position low-pass) was abandoned: a
/// position EMA has a relaxation tail proportional to the
/// prior speed, so after a fast straight run the smoothed
/// position keeps drifting forward for seconds *after the
/// boat has physically stopped*, holding the gate open and
/// stamping a dense stack of concentric ripples right where
/// it halts (chainlink #254, confirmed by in-engine
/// instrumentation). Raw physics velocity has no tail and no
/// seed-decay - it reads ~0 the instant the body stops - so
/// `speed < DWELL_MIN_SPEED` cleanly suppresses the
/// decelerate-to-halt burst (a settling/rocking hull also
/// has near-zero net velocity, so it is covered too). Raise
/// to require brisker motion before the water wakes; lower
/// to wake on gentler movement.
pub const DWELL_MIN_SPEED: f32 = 2.0;
/// Max Dwell perturbations one avatar may shed in a single
/// frame. Bounds a large-`dt` hitch; a genuine teleport is
/// caught earlier by `DWELL_TELEPORT_DIST`.
pub const DWELL_MAX_BURST: u32 = 4;
/// Single-frame travel (m) above which the move is treated
/// as a teleport (portal warp): the track resets with no
/// emission instead of stamping a line of ripples between
/// the old and new position.
///
/// Must sit comfortably ABOVE `DWELL_MAX_BURST ·
/// DWELL_SPACING` (4 · 2.5 = 10 m) so that a legitimate
/// frame hitch - e.g. a 30 m/s boat through a ~0.4 s stall
/// ≈ 12 m - produces a *capped* burst rather than being
/// misread as a warp and silently dropping the wake. Only a
/// genuine portal jump (well beyond a hitch) should reset.
pub const DWELL_TELEPORT_DIST: f32 = 16.0;
/// Speed (m/s) at or above which Dwell sheds `DirectionalWake`
/// instead of `RadialRipple`. Below this the avatar is moving
/// too slowly for a directional trail to read.
pub const DIRECTIONAL_SPEED_THRESHOLD: f32 = 1.2;
/// Global cap on live perturbations across every water plane.
/// When exceeded the oldest are culled first. 512 covers a
/// busy multiplayer lake; the per-plane uniform cap
/// (`WAKE_SAMPLES_MAX`) bounds what actually reaches the GPU.
pub const POOL_MAX: usize = 512;
/// Waterline tolerance (m) for a person *entering* water
/// contact. The classifier probes the avatar's *body bottom*
/// (`origin.y − total_height/2`); contact begins when that
/// point is within its tolerance above the surface or
/// anywhere below it. A person's is this tight one: their
/// feet must touch the water, so walking a low jetty over a
/// lake leaves it still.
pub const CONTACT_SLACK: f32 = 0.15;
/// Waterline tolerance (m) for a vehicle or an aircraft
/// *entering* water contact (#1654): close enough over the
/// water to disturb it. A hover-boat floats on its buoyancy
/// with its box clear of the surface - `water_rest_length`
/// (0.5) less its half-height, 0.23-0.38 m on the seeded
/// fleet - so the tight [`CONTACT_SLACK`] never saw a boat
/// and no boat left a wake; and an aircraft skimming the
/// water should score it as well.
pub const SKIM_SLACK: f32 = 0.6;
/// How much further than its entering tolerance a body must
/// rise to *leave* water contact - the wide arm of a Schmitt
/// trigger. Must exceed the settling-bob amplitude of a
/// decelerating hull: without it, a boat coming to rest bobs
/// across the enter threshold every frame, flipping
/// Exit→Enter→Exit and spawning a burst of splash rings. A
/// person leaves at 0.6 m, as before #1654; a vehicle at
/// 1.05 m.
pub const EXIT_HYSTERESIS: f32 = 0.45;
