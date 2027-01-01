//! How a body stirs the water it is in (`crate::interaction::wake`), and from
//! when on it is in it.

/// Half as wide as a person in the water (m): what the size of a body's waves
/// is reckoned from.
pub const PERSON_HALF_WIDTH: f32 = 0.28;
/// How high a wave a person swimming well pushes before them (m).
pub const BOW_HEIGHT: f32 = 0.06;
/// From what speed on a body leaves a wake, and from what speed on all of it
/// (m/s).
pub const GOES_FROM: f32 = 0.4;
pub const GOES_WELL: f32 = 1.8;
/// How far under the surface a body's top is where its wake grows less, and
/// where it leaves none (m).
pub const UNDER_FROM: f32 = 0.1;
pub const UNDER_GONE: f32 = 1.2;
/// How long a swimmer's trail is to be seen, and a hull's (s).
pub const SWIM_LASTS: f32 = 6.0;
pub const HULL_LASTS: f32 = 10.0;
/// How long the jolts of a body's speed take to smooth out (s).
pub const DRIFT_EASES_S: f32 = 0.12;
/// A step this long in one frame (m) is no step: the body is somewhere else.
pub const TELEPORT: f32 = 16.0;

/// The points of a trail: never closer to one another than this (m) nor than
/// the way of so many seconds, never further apart than the way of so many,
/// and a new one wherever the way has turned by more than some seven degrees.
pub const POINT_APART: f32 = 0.35;
pub const POINT_LEAST_S: f32 = 0.12;
pub const POINT_MOST_S: f32 = 0.7;
pub const POINT_TURN_COS: f32 = 0.9925;

/// How fast a wake's arms go out to the sides: this share of the body's
/// speed, which puts them 19.5 degrees off its way as every wake's on deep
/// water are, and never faster than so much (m/s); how long they take to tire
/// (s), and how far past them their waves still reach (m). `water.wesl` holds
/// the same.
pub const ARMS_SPREAD: f32 = 0.35;
pub const ARMS_SPREAD_MOST: f32 = 2.0;
pub const ARMS_TIRE_S: f32 = 4.0;
pub const ARMS_BEYOND: f32 = 3.0;

/// How fast a ring runs (m/s). `water.wesl` holds the same.
pub const RING_RUNS: f32 = 0.8;
/// How far a wader goes from one step's ring to the next (m), and how long
/// one who treads water, and one who swims, takes from stroke to stroke (s).
pub const STRIDE: f32 = 0.7;
pub const TREADS_S: f32 = 1.1;
pub const STROKE_S: f32 = 0.6;
/// How long the ring of a step, of one who treads water and of a fall is to
/// be seen (s).
pub const STEP_LASTS: f32 = 1.6;
pub const TREAD_LASTS: f32 = 2.4;
pub const SPLASH_LASTS: f32 = 3.0;
/// How many rings are kept, and how many of them one water draws: the nearest.
pub const RINGS_KEPT: usize = 256;
pub const RINGS_MOST: usize = 20;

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
