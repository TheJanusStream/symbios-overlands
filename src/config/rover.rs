//! Rover (player/ + network/).

// --- Drive ---------------------------------------------------------------

/// Longitudinal speed (m/s) past which - while reversing - the steer
/// response inverts. A real car's heading turns the opposite way for a
/// fixed wheel angle in reverse vs. forward; this deadband keeps
/// turn-in-place and the forward sign around a standstill so the sign
/// doesn't flip on the sub-metre-per-second creep of a car nominally at
/// rest (e.g. rolling back a touch on a slope).
pub const REVERSE_STEER_SPEED: f32 = 0.5;

// --- Car rollover stability + recovery (#804) ----------------------------
// The CoM fraction, engage tilt, righting acceleration, and righting
// damping moved onto `CarParams` as record tuning (#876) - their defaults
// there are the values that used to live here.
/// Below this squared magnitude the `up × world-up` righting axis has
/// degenerated (the chassis is dead-inverted - a saddle it could perch on),
/// so the assist falls back to the roll axis to tip it off its roof.
pub const CAR_UPRIGHT_DEGENERATE_SQ: f32 = 1.0e-4;

// --- Car suspension bump stop (#1524, #1535) -----------------------------
// The linear spring cannot hold a car's box off the ground through a
// landing: it sits 22% into its travel at rest, and a car dropped flat
// from 3 m hits the floor with its box. Past a start compression the stop
// adds a force rising with the square of how far past it the corner is,
// and damps the corner both ways, harder as it opens. Per kilogram of the
// corner's share of the mass, so it holds any car the same way. The
// shape, and why each part is there, is on `player::car::CarBumpStop`.
//
// MEASURED on the drive bench, the default car and the seeded Cyclecar
// alike - tuned at #1535 on #1534's suspension damping, and measured
// again at #1548, once the car systems read the physics' own pose rather
// than a step-late one: dropped flat from 2 / 3 / 4 m the box keeps 169 /
// 134 / 98 mm off the floor and comes back up at 1.4 m/s, where without
// the stop it comes to 141 / 57 / 0 mm and back up at 1.8 / 2.3 / 2.6.
// Off the jump table's 1.5 m ramps the box clears the landing by 152-169
// mm at 10 m/s over 12 degrees and 129-137 mm at 14 over 18, and comes
// back up at 1.4 m/s against 1.7-2.4; at 18 m/s over 25 degrees it keeps
// 89-106 mm where the bare box reaches the ground. Read a step late (#1535
// measured 109 / 61 / 4 mm for the drops) the stop let the box reach the
// ground from 18 m/s over 25 degrees and from 4 m; now every landing
// `probe_the_landing_sweep` in `player::car` runs - drops, pitched and
// rolled landings, the jump table's, landing ramps - keeps the box at
// least 89 mm up, and none comes back up harder with the stop than
// without it.
/// Compression, as a fraction of `suspension_rest_length`, where the stop
/// begins. MEASURED on the drive bench at #1524, on the suspension's old
/// damping: ordinary driving (flat, a hard turn, the handbrake, braking)
/// never passes 26%. Ground rolling +-0.1 m met at top speed reaches
/// 60-65%, the stop's edge, and drives there at the same speed with the
/// same bounce as without it; ground rolling +-0.2 m, or a 20-30 degree
/// slope met at speed, went to 80-100%.
pub const CAR_BUMP_STOP_START: f32 = 0.6;
/// The stop's rate (1/s^2): at full travel it pushes with the corner's
/// mass times this times the stop's travel - 72 m/s^2 over the fleet's
/// 0.24 m. Its stiffness there, a natural frequency of 24 rad/s, sits
/// well inside the 64 Hz step's stable limit (`2 / dt` = 128 rad/s).
/// #1524's 1,000 held the box higher but handed a hard landing's energy
/// back: off the jump table's ramps at 15-20 m/s the Cyclecar came back
/// up at up to 4.5 m/s and the default car at 3.9, against 2.7 with no
/// stop at all (#1535, on #1534's damping).
pub const CAR_BUMP_STOP_RATE: f32 = 300.0;
/// The stop's damping at full travel (1/s) while the corner closes. With
/// the suspension's own damping - since #1534 0.35 of critical, 6 per
/// second per kilogram of a corner across the seeded fleet - it takes
/// out at most 56/64 of the corner's speed in a step, and a landing on
/// one axle - whose effective mass, for ANY box, is at least half a
/// corner's, since a cuboid's pitch lever `hz^2 / inertia` is under 3 -
/// at most 1.75 of it: under the step's limit of 2.
pub const CAR_BUMP_STOP_DAMPING: f32 = 50.0;
/// The stop's damping at full travel (1/s) while the corner opens again
/// (#1535): harder than while it closes, so the energy a landing put into
/// the stop does not come back out. A corner opening is pushed less by
/// it and never pulled - the suspension clamps a corner's whole force at
/// none - so it cannot overshoot in a step the way the closing damping
/// can, and needs no such limit. MEASURED, the default car dropped flat
/// from 2-4 m comes back up at 1.44 m/s; damped opening as closing, at
/// 1.6; with the opening not damped at all, at 2.4-4.2 - harder than
/// with no stop.
pub const CAR_BUMP_STOP_REBOUND: f32 = 120.0;
/// How many times the torque gravity needs to tip a lying car back over
/// the edge it pivots on - a roof edge on its back, an edge of its
/// underside on a side or its nose - the uprighting assist applies at
/// least (#1524). Below 1 a flat roof, or a tall box's side, holds the car
/// for ever. For the default car it only acts on its back: on a side it
/// comes to 2.35 x mass, under the record's 2.5.
pub const CAR_UPRIGHT_TIP_MARGIN: f32 = 1.5;
/// How far past `suspension_rest_length` (m) a car's corner ray may hit
/// and still count that wheel as on the ground (#1524). The spring
/// tops out AT the rest length, so without slack a wheel at full droop
/// over every crest flickers out of contact, taking a quarter of the
/// traction with it for a step or two. MEASURED at #1524, on the
/// suspension's old damping, on ground rolling +-0.1 m over 8 m: the
/// default car at its 11 m/s top speed read a wheel off on 37% of steps
/// with no slack, 8% at 0.1 m and none at 0.15 m; a real takeoff, rising
/// at the jump table's 4-5 m/s, clears it in two steps.
pub const CAR_CONTACT_SLACK_M: f32 = 0.15;
/// Tilt off world-up (degrees) past which no corner of a car counts as a
/// wheel on the ground, whatever its ray finds, and no corner spring
/// pushes (#1524). A corner ray is cast down from the chassis' underside;
/// tipped this far it is cast from the side or the roof and through the
/// chassis itself. Five of the six seeded skiff types are thin enough
/// (half-height 0.35 m or less) that a car lying on its roof would read
/// four wheels down, and a spring pushing up the lower side of a car
/// lying on its side rolled it onto its roof. Well past any slope a car
/// drives (the fleet climbs 30 degrees at full speed) and well short of
/// lying on a side.
pub const CAR_WHEEL_TILT_LIMIT_DEGREES: f32 = 70.0;
/// How close (m) a point of a body's collider must come to something for
/// the body to count as touching it: a car's box lying on the ground
/// (#1524), and the agent's body resting on what is under it, which its
/// `status.height_m` reads as nought (#1528). Avian keeps a contact point
/// from as far off as a body could close in one step - 23 cm at 15 m/s -
/// and counts the pair as touching. A car counted as lying on everything
/// it flew past paused its air levelling at every lip and every landing
/// (measured on the drive bench), and the agent read nought skimming a
/// floor 3 to 9 cm under it at 15 m/s. A box resting on the ground sits
/// within millimetres of it.
pub const BODY_TOUCH_M: f32 = 0.01;

// --- Airplane uprighting (#1240 f162) ------------------------------------
// The airplane was the only preset of four with no righting assist, so a
// plane that flipped onto its back on flat ground sat there with cruise
// thrust grinding it into the terrain and the fall respawn unable to fire.
// Constants rather than record fields (unlike the car's, which #876
// promoted): these are recovery behaviour, not feel to author.
/// Tilt past which the airplane's righting assist engages, in degrees
/// off world-up. Generous compared with the car's default, because a
/// plane legitimately banks: below this a roll is flying, not a crash.
pub const AIRPLANE_UPRIGHT_ENGAGE_TILT_DEGREES: f32 = 120.0;

/// Spin damping, so the assist settles level instead of oscillating.
pub const AIRPLANE_UPRIGHT_ASSIST_DAMPING: f32 = 3.0;
/// Tilt past which an airplane's thrust is cut, in degrees off
/// world-up - under her stall speed only (#1615): over the top of a
/// loop she is flying, and needs it. Tighter than the engage tilt: an
/// inverted plane under thrust is driving itself INTO the ground, and
/// the assist should not have to fight the engine to lift it off.
pub const AIRPLANE_THRUST_CUT_TILT_DEGREES: f32 = 100.0;
/// Metres *below local ground* at which the rover is considered fallen
/// through the terrain and respawned. Using a ground-relative delta
/// rather than an absolute world-Y threshold keeps the respawn system
/// from soft-locking on rooms whose `height_scale` sinks the entire
/// heightmap far below the origin.
pub const FALL_BELOW_GROUND: f32 = 20.0;
/// Metres beyond the heightmap's half-extent at which the player is
/// considered to have LEFT the world and is returned to spawn (#1240
/// f169), and the width of the band over which the hover-boat's
/// buoyancy fades out.
///
/// The fall test cannot cover this: `respawn_if_fallen` samples the
/// heightmap with the coordinates clamped INTO the extent, so past the
/// edge the ground reference is the boundary height and an aircraft
/// cruising above it never falls 20 m below anything. One margin for
/// both because the boat must be recovered before its lift is gone,
/// not after.
pub const WORLD_EDGE_MARGIN: f32 = 100.0;

// --- Spawn ---------------------------------------------------------------

/// Side length (m) of the square spawn-scatter region centred on the map.
pub const SPAWN_SCATTER_SIZE: f32 = 10.0;
