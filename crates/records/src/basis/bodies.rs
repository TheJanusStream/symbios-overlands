//! What a body moves with until its record says otherwise.

pub const SUSPENSION_REST_LENGTH: f32 = 0.8;

pub const SUSPENSION_STIFFNESS: f32 = 4_200.0;

pub const SUSPENSION_DAMPING: f32 = 175.0;

/// The default car's suspension damping (N per m/s, at each corner):
/// 0.35 of critical for its quarter of 900 kg on 16,800 N/m, where
/// critical is `2 sqrt(k m)` = 3,888 (#1534). The seeder scales a
/// skiff's stiffness and damping alike by its mass, so every seeded
/// skiff carries the same 0.35. It was the hover-boat's damping times
/// 2.5, 437.5 - 0.11 of critical - and a car porpoised on it: MEASURED
/// on the drive bench, the default car and every seeded skiff type,
/// dropped flat from 2 m or landed at 14 m/s off an 18 degree, 1.5 m lip,
/// was still moving 4 s later (on #1524's stiffer bump stop each first
/// bounced its wheels clear of the ground again; on #1535's none does),
/// and even a 0.5 m drop took 2.8 s to settle. At 0.35 none of them
/// bounces and each settles in about 1.7 s (1.67-1.72), 0.6 s from 0.5 m.
pub const CAR_SUSPENSION_DAMPING: f32 = 1_360.0;

pub const DRIVE_FORCE: f32 = 1_800.0;

pub const TURN_TORQUE: f32 = 400.0;

pub const LATERAL_GRIP: f32 = 6_000.0;

pub const JUMP_FORCE: f32 = 2_500.0;

/// Torque strength nudging the chassis back to upright.
pub const UPRIGHTING_TORQUE: f32 = 800.0;

/// The least a car record's `upright_engage_tilt_degrees` may be: the
/// sanitiser's floor and the editor slider's start. An assist that
/// engages inside ordinary cornering lean would fight normal driving
/// every turn.
pub const CAR_UPRIGHT_ENGAGE_TILT_MIN_DEGREES: f32 = 15.0;

/// The most a car record's `upright_engage_tilt_degrees` may be: the
/// sanitiser's cap and the editor slider's end (#1532). The assist acts
/// only past the engage tilt, and a car lying on its side sits at 90 - at
/// 90, the old cap, it never engaged, and a car on its side stayed there.
/// MEASURED on the drive bench, a car laid on either side at rest: the
/// default car rights itself in 6 s up to an engage tilt of 85 and the
/// seeded Cyclecar up to 84, the fleet's other five types up to 85 at
/// least. On a side slope a car on its side with its roof uphill rests
/// at 90 less the slope: on 10 degrees an assist silent below 80 left
/// both cars down, one engaging past 75 rights them, and from about 15
/// degrees gravity rolls them back unaided. Roof downhill it rests at 90
/// plus the slope, where the assist engages at any cap but cannot roll
/// most of the fleet uphill (#1539). Past
/// `config::rover::CAR_WHEEL_TILT_LIMIT_DEGREES` no wheel counts, so an assist kept
/// silent beyond this would spare no driving.
pub const CAR_UPRIGHT_ENGAGE_TILT_MAX_DEGREES: f32 = 75.0;

/// Restoring angular acceleration of the assist (rad/s², times mass).
pub const AIRPLANE_UPRIGHT_ASSIST_ACCEL: f32 = 6.0;

pub const LINEAR_DAMPING: f32 = 1.5;

pub const ANGULAR_DAMPING: f32 = 6.0;

pub const MASS: f32 = 50.0;

/// Chassis half-extents (local space).
pub const CHASSIS_X: f32 = 0.8;

pub const CHASSIS_Y: f32 = 0.2;

pub const CHASSIS_Z: f32 = 1.2;

/// How many metres above the terrain surface the rover is placed at spawn.
pub const SPAWN_HEIGHT_OFFSET: f32 = 1.0;

/// Target hover height (m) above the visual water plane.  Analogous to
/// `SUSPENSION_REST_LENGTH` for land: the buoyancy system treats
/// `water_level + WATER_REST_LENGTH` as the equilibrium altitude.
pub const WATER_REST_LENGTH: f32 = 0.5;

/// Upward force per metre of submersion (N/m).  Acts only when the chassis
/// origin sits below the visual water plane.
pub const BUOYANCY_STRENGTH: f32 = 2_500.0;

/// Vertical drag coefficient applied while submerged (N·s/m).
pub const BUOYANCY_DAMPING: f32 = 400.0;

/// Maximum submersion depth (m) considered by the buoyancy force.  Prevents
/// runaway forces if the rover clips far below the surface.
pub const BUOYANCY_MAX_DEPTH: f32 = 1.2;
