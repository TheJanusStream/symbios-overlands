use std::time::Duration;

/// How long `agent login` waits for the browser consent before it gives
/// up and releases the loopback port the app's own login also uses.
pub const LOGIN_WAIT: Duration = Duration::from_secs(10 * 60);
/// The agent client's directory under the app's config directory
/// (`prefs::config_dir`): its saved sessions and its own settings, kept
/// apart from the ones a person signed in on this machine uses.
pub const HOME_DIR: &str = "agent";
/// Saved sessions, one file per account, under [`HOME_DIR`]. Private:
/// created 0700, and every file in it 0600.
pub const SESSIONS_DIR: &str = "sessions";
/// The daemon's own client settings (a `prefs::PrefsStore` directory),
/// under [`HOME_DIR`].
pub const PREFS_DIR: &str = "prefs";
/// One frame of the daemon's loop. Physics runs on its own fixed step
/// (64 Hz) either way, and so does the transform stream peers see; this
/// sets how often everything else - the network, the UI, the agent's
/// commands - gets a turn. Half a display's rate: nobody watches these
/// frames, and at 60 an idle daemon spent 81% of a core (#1426).
pub const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 30);
/// Threads in the daemon's compute pool, which runs the game's systems in
/// parallel. Bevy's default is one per core, and dispatching a frame
/// across sixteen of them cost more than the frame's work (#1426).
/// Measured idle, offline, 30 Hz: default 51-56% of a core, 4 threads
/// 32%, 2 threads 27%, with no change in the time to enter a world.
pub const COMPUTE_THREADS: usize = 2;
/// The size of the window the daemon pretends to have, in pixels at a
/// scale factor of one. The UI lays itself out for at least 1280x720.
pub const VIEWPORT: (u32, u32) = (1280, 720);

// --- The control socket (#1416) ---

/// The directory under `$XDG_RUNTIME_DIR` holding one control socket per
/// running agent.
pub const RUNTIME_DIR_NAME: &str = "symbios-overlands-agent";
/// Where the sockets go instead, under [`HOME_DIR`], on a system with no
/// runtime directory.
pub const RUN_DIR: &str = "run";
/// Each account's daemon log, written by `agent start`, under
/// [`HOME_DIR`]. Private, like the sessions beside it: it names the
/// accounts and worlds the agent met. (Chat text stays out of it, as it
/// stays out of the game's own session log, #1144.)
pub const LOG_DIR: &str = "logs";
/// The game's own session log (the diagnostics sink and its crash file),
/// under [`HOME_DIR`], one directory per account. The game's default is
/// `diagnostics/` under the working directory, so a daemon started from
/// anywhere but the repo root left megabytes an hour there, outside the
/// root's ignore rule (#1476). Private, like [`LOG_DIR`].
pub const DIAGNOSTICS_DIR: &str = "diagnostics";
/// How many events the daemon keeps for `agent events`. An agent that
/// falls further behind is told how many it missed.
pub const EVENT_CAPACITY: usize = 1000;
/// The longest request line the socket reads. Most commands are small,
/// but `room set` may carry a whole part of a world at once - every
/// generator, to drop the ones nothing places (there is no delete) - and
/// that is many records, each under
/// `pds::record_size::HARD_RECORD_CEILING_BYTES`, not one: Ashmere's
/// generators were 1.5 MB in session 885, past the 1 MiB this was. The
/// socket is the owner's alone, so this only bounds what a misbehaving
/// client can make the daemon buffer.
pub const MAX_REQUEST_BYTES: u64 = 16 * 1024 * 1024;
/// How long a connection may go quiet while it sends its request line.
/// It bounds each read, not the whole line: a client that stalls, or
/// sends nothing, is cut off once it has been quiet this long, and one
/// that keeps sending is bounded by [`MAX_REQUEST_BYTES`] alone (the
/// socket is the owner's, #1416).
pub const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a request for the world may wait for the daemon's frame to
/// answer it. A healthy daemon answers within a frame; this is for one
/// that has stopped running frames.
pub const WORLD_ANSWER_TIMEOUT: Duration = Duration::from_secs(10);
/// The longest `agent events --wait` the daemon honours in one call; an
/// agent that wants to wait longer asks again.
pub const MAX_EVENT_WAIT: Duration = Duration::from_secs(60);
/// How long `agent start` waits for the daemon it launched to open its
/// socket before calling the start failed.
pub const START_WAIT: Duration = Duration::from_secs(60);
/// How often `agent start` checks for that socket.
pub const START_POLL: Duration = Duration::from_millis(100);

// --- Seeing (#1416) ---

/// How far `agent status` looks for placed things (m).
pub const NEARBY_RADIUS_M: f32 = 80.0;
/// The most placed things `agent status` lists, nearest first.
pub const NEARBY_MAX: usize = 12;

// --- Walking (#1418) ---

/// How close a body on foot has to get for a walk to have arrived (m).
pub const ARRIVE_ON_FOOT_M: f32 = 1.0;
/// The same for a driven body, which cannot stop on a coin (m).
pub const ARRIVE_WHEELED_M: f32 = 3.0;
/// The most braking a driven body plans its approach on (m/s^2): it rolls
/// no faster than it could stop before a point half its arrival radius
/// short of where it is going, or its following distance from a player
/// it follows (#1536). A walk-to that held the throttle to its circle and
/// let go rolled a car 7-11 m past, and a follow drove through the
/// player. Under what most of the fleet's reverse does (8.9 m/s^2 on the
/// default car, 11.5 on Jink's Cyclecar); a body whose reverse (drive
/// force over mass) is weaker, as the wagon's 1.9 and the armoured car's
/// 3.8 are, is planned on its own, and every approach leaves room for the
/// coast once the brake lets go under [`WHEELED_BRAKE_FLOOR_MS`], its
/// speed over its linear damping (#1570). Planned on this alone with no
/// coast, the wagon came to rest 0.35 m from a player it followed at 3.
pub const WHEELED_BRAKE_MS2: f32 = 4.0;
/// Under this speed a driven body is at rest, and a walk that has
/// brought it into its arrival circle has arrived (m/s).
pub const WHEELED_STOPPED_MS: f32 = 0.3;
/// Under this speed a braking body lets go and its drag stops it (m/s).
/// Braked all the way down, the default hover-boat's reverse (36 m/s^2,
/// 1.2 m/s a 1/30 s frame) rocked it through the stopped band for ten
/// frames.
pub const WHEELED_BRAKE_FLOOR_MS: f32 = 1.0;
/// How much closer counts as progress (m). Less than this is jitter.
pub const PROGRESS_STEP_M: f32 = 0.5;
/// How long a walk may go without progress before it is `stuck` (s).
pub const STUCK_AFTER_SECS: f64 = 6.0;
/// How far off the nose a point may be before a driven body steers
/// toward it: the sine of the angle, about 5 degrees.
pub const STEER_DEAD_ZONE: f32 = 0.08;
/// How far off the nose a point may be before a driven body stops and
/// swings round to it on the spot, rather than steering on the move
/// (degrees). Throttle and full lock together sent a car 90 degrees off
/// its point 2.7 m straight on into the gateway in front of it (#1421).
pub const SWING_FIRST_DEG: f32 = 30.0;
/// The longest `agent walk-to --wait` waits for the walk to end before
/// it gives up waiting (the walk itself carries on).
pub const WALK_WAIT: Duration = Duration::from_secs(30 * 60);

// --- Following and facing (#1421) ---

/// How close `agent follow` keeps to the player it follows, unless told
/// otherwise (m): near enough to talk, far enough not to crowd.
pub const FOLLOW_DISTANCE_M: f32 = 3.0;
/// How much farther than that the player may get before the follower
/// sets off after them again (m). Without it a follower at the edge of
/// its distance stops and starts every step the player takes.
pub const FOLLOW_SLACK_M: f32 = 1.5;
/// Past the follow distance by this much, a follower on foot runs to
/// catch up (m): walking after someone who walks never closes the gap.
pub const FOLLOW_RUN_BEYOND_M: f32 = 6.0;
/// How far off the direction asked a `face` may leave the body (degrees).
/// A body on foot faces the way it moves, and on a slope the ground
/// pushes that sideways: one turn across a 10-degree rise ended 14
/// degrees short however long it walked.
pub const FACE_TOLERANCE_DEG: f32 = 10.0;
/// How long a body on foot may try to turn, its steps and its pauses
/// included, before the turn is called off (s). A turn is a few steps,
/// not a walk: an unbounded one, deflected by a wall, walked 7 m.
pub const FACE_STEP_SECS: f64 = 2.5;
/// One step of a turn on foot (s): long enough for the default walker
/// (turn rate 12/s) to turn nine-tenths of the way, about 0.2 m of
/// ground. A slope pushes a step sideways, so the next one aims past the
/// way asked by however far the last one came to rest from it.
pub const FACE_PULSE_SECS: f64 = 0.25;
/// How long a turn lets go and waits for the body to come to rest before
/// it judges where the body faces (s): a walker keeps turning toward the
/// way it still moves, and a swung car or boat carries its spin.
pub const FACE_SETTLE_SECS: f64 = 0.3;
/// How close the camera must look to where a walker was turned before
/// it steps (degrees). The walk reads the camera as the frame began, so
/// a step taken the frame the camera turns goes the old way.
pub const CAMERA_CAUGHT_UP_DEG: f32 = 5.0;

// --- Flying (#1430) ---

/// How high a flying body cruises: its underside this far above the
/// highest ground on the next stretch of its course, water counted as
/// ground (m). Over the seeded gateways, settlements and trees; a
/// landmark can stand taller, and a flight into one ends `stuck` as a
/// walk into a wall does.
pub const CRUISE_HEIGHT_M: f32 = 20.0;
/// How far along its course a flying body looks at the ground it has to
/// clear (m): six seconds at an airship's top speed, time to climb 30 m
/// before it gets there. At 30 m of look-ahead, an airship came over a
/// mesa's 30 m cliff 13.6 m clear of it rather than 20.
pub const CRUISE_LOOKAHEAD_M: f32 = 45.0;
/// How far apart it samples that ground (m).
pub const CRUISE_SAMPLE_M: f32 = 2.0;
/// The least a flying body keeps between its underside and whatever
/// stands under it - a roof, a tree - which the ground's height does not
/// know about (m).
pub const CRUISE_CLEARANCE_M: f32 = 5.0;
/// How near its cruising height a body taking off climbs before it sets
/// off (m).
pub const TAKE_OFF_WITHIN_M: f32 = 2.0;
/// How close over its point a flying body has to be to come down on it
/// (m).
pub const ARRIVE_FLYING_M: f32 = 2.0;
/// How slowly it has to be moving over its point to start down (m/s).
pub const LAND_OVER_SPEED: f32 = 1.0;
/// Within this of its point a flying body stops turning its nose (m): the
/// bearing to a point it passes over swings right round.
pub const NOSE_HOLD_WITHIN_M: f32 = 4.0;
/// Coming down onto the ground, a flying body comes down at full speed
/// and lets go once coasting would carry it this far under the surface
/// (m) - so it always gets there, and meets it at about a fifth of a
/// metre a second. Let down at full speed an airship meets the ground at
/// 5 m/s; met at half a metre a second, a hillside tipped it over.
pub const LAND_SINK_M: f32 = 0.2;
/// How near what is below it counts as on it (m).
pub const SURFACE_M: f32 = 0.05;
/// How near what is below it a body at rest counts as down on it (m).
pub const TOUCHDOWN_HEIGHT_M: f32 = 0.3;
/// Coming down onto water, how far from its surface the height a body
/// would coast to rest at, let go now, may be (m). Near its top speed
/// down a frame's key moves that height about 0.17 m; from rest, about
/// a metre.
pub const WATER_REST_M: f32 = 0.15;
/// How high over water a body has to be to get up to its top speed down
/// before it lets go to coast onto the surface (m); lower, it climbs
/// first. An airship coasts 6.25 m from 5 m/s, and takes about a second
/// and three metres to get up to that speed.
pub const WATER_COAST_FROM_M: f32 = 10.0;
/// How long a body coming down may be within [`TOUCHDOWN_HEIGHT_M`] of
/// what is under it, on and off, before the landing is given up as
/// `stuck` (s, #2026): it settles in a second or two, and whatever keeps
/// one from settling is no reason for a movement never to end.
pub const LAND_WITHIN_SECS: f64 = 20.0;
/// How far a coming-down body may move in [`TOUCHDOWN_SECS`] and still
/// be at rest (m): a tenth of a metre a second. A descent near the
/// ground is let alone down to about 0.3 m/s, and a body judged at rest
/// while that slow is let go still moving.
pub const TOUCHDOWN_STILL_M: f32 = 0.03;
/// How long it has to have been at rest to have landed (s).
pub const TOUCHDOWN_SECS: f64 = 0.3;
/// How fast a coming-down body may still be tipping - turning about a
/// level axis - and be at rest (rad/s): under a degree over
/// [`TOUCHDOWN_SECS`]. Set down on a
/// hillside, a rotorcraft meets it with one edge and tips onto it; it is
/// not down until the tipping has stopped. It used to be judged by its
/// lean, when a weightless body's stabiliser always stood it level again
/// on its uphill edge - since #1612 it rests on its weight and settles
/// flat on the slope instead, at whatever lean the slope has.
pub const TOUCHDOWN_SPIN_RAD_S: f32 = 0.05;
/// The vertical speed a flying body asks for per metre it is off the
/// height it wants (1/s).
pub const ALTITUDE_GAIN: f32 = 1.0;
/// How far its vertical speed may stray from the one it asks for before
/// it presses Space or Shift (m/s). Either key moves it about 0.7 m/s in
/// a daemon frame, so a narrower band would press one and then the other.
pub const CLIMB_BAND: f32 = 0.5;
/// The same for its speed over the ground, along its nose and beside it
/// (m/s).
pub const THRUST_BAND: f32 = 0.3;
/// How far off where it wants its nose a flying body may leave it
/// (degrees), once the spin it has left is counted in.
pub const YAW_DEAD_ZONE_DEG: f32 = 2.0;
/// How much of what W and S can do the approach to a point plans to
/// brake with, so it stops over the point rather than past it.
pub const APPROACH_BRAKE_SHARE: f32 = 0.5;
/// Where the approach plans to have stopped, short of the point (m).
pub const APPROACH_STOP_SHORT_M: f32 = 0.5;
/// Coming down, the speed over the ground a flying body asks for per
/// metre it is off its point (1/s), and the most it asks for (m/s).
pub const LAND_SLIDE_GAIN: f32 = 0.5;
pub const LAND_SLIDE_SPEED: f32 = 1.0;
/// Turning this far counts as getting somewhere, for `stuck` (degrees):
/// a long airship swings round more slowly than a walk is called stuck,
/// and so does a car swinging round on the spot to a point behind it -
/// the default car at about 25 degrees a second - which, counted by
/// distance alone, ended its walk-to stuck six seconds in, still some 24
/// degrees short of facing it (#1541).
pub const PROGRESS_TURN_DEG: f32 = 10.0;
/// How far along its course a flying body sweeps itself for something in
/// the way at its own height - a landmark, a tower, a cliff - which the
/// ground's height does not show (m).
pub const OBSTACLE_SWEEP_M: f32 = 20.0;
/// How much further than it can stop in a thing ahead has to be before
/// the body stops and climbs over it (m).
pub const OBSTACLE_MARGIN_M: f32 = 4.0;

// --- Flying low (#2113) ---
//
// `walk-to --low`: a rotorcraft goes over the floor as a walker does, under
// a lintel and in at a gate - see `agent::daemon::movement::low`.

/// How far over the floor it holds its underside (m): a hand. A frame's key
/// moves the height it comes to rest at by up to a metre, so it wavers a few
/// centimetres either side.
pub const LOW_HOVER_M: f32 = 0.3;
/// How fast it goes at most (m/s): twice a person's walk, and it stops
/// within some two metres.
pub const LOW_SPEED_M_S: f32 = 3.0;
/// What it rises over in one go (m): what a person walks up without
/// stopping. Anything higher is a wall to it.
pub const LOW_STEP_M: f32 = 0.45;
/// How far along its way it looks at the floor and for what stands on it
/// (m), and how far apart.
pub const LOW_LOOK_M: f32 = 5.0;
pub const LOW_SAMPLE_M: f32 = 0.5;
/// How many seconds of its way ahead it is up for already: what a rise of
/// [`LOW_STEP_M`] takes the slowest climber of the fleet, and a little.
pub const LOW_AHEAD_SECS: f32 = 0.5;
/// How near it comes to what it cannot pass (m): as good as touching.
pub const LOW_GAP_M: f32 = 0.1;
/// How much narrower than itself it is swept along its way (a share):
/// brushing a wall beside it is not running into one.
pub const LOW_SWEEP_SHARE: f32 = 0.96;
/// Arrived this near its point (m), and this slow (m/s).
pub const LOW_ARRIVE_M: f32 = 0.5;
pub const LOW_STOPPED_M_S: f32 = 0.5;
/// It goes nose first: further off its way than this it swings round on the
/// spot (degrees), or the corner of a wide body would catch in a gate it
/// fits. Within [`LOW_NOSE_HOLD_M`] of its point it stops turning.
pub const LOW_SWING_DEG: f32 = 8.0;
pub const LOW_NOSE_HOLD_M: f32 = 1.5;
/// Further under its height than the first of these it waits to be up, or it
/// would run into the step it rises for; further over it than the second it
/// waits to be down (m).
pub const LOW_UNDER_M: f32 = 0.25;
pub const LOW_OVER_M: f32 = 1.0;
/// The vertical speed it asks for per metre it is off its height, and the
/// speed back onto its line per metre it is beside it (1/s); the most of
/// the latter (m/s).
pub const LOW_HEIGHT_GAIN: f32 = 2.0;
pub const LOW_ASIDE_GAIN: f32 = 1.5;
pub const LOW_ASIDE_M_S: f32 = 1.0;
/// How far its speed may be off the one it asks for before it presses a
/// key, up and down and over the ground (m/s): half of what a frame's key
/// changes, tighter than up in the air, where nothing is near.
pub const LOW_CLIMB_BAND: f32 = 0.4;
pub const LOW_THRUST_BAND: f32 = 0.15;

// --- Going through an opening (#2113) ---

/// How far before an opening the agent first goes, from its body's front to
/// the opening (m): there it is square to it. A body on wheels, which stops
/// up to [`ARRIVE_WHEELED_M`] off its point, goes that much further off.
pub const OPENING_BEFORE_M: f32 = 3.0;
/// How far past the line of an opening it makes for, beside how short of a
/// point its body may stop (m).
pub const OPENING_BEYOND_M: f32 = 1.0;
/// How far out of the far one it goes on (m): nobody comes out into it.
pub const OPENING_OUT_M: f32 = 2.0;
/// How far ahead on the line through its middle a walker or a car aims (m).
pub const LINE_AHEAD_M: f32 = 4.0;
/// An opening whose floor is further than this over the agent's (m) is up in
/// the air or on another floor, not up a ramp.
pub const OPENING_LEVEL_M: f32 = 2.0;
/// How long the agent stands before one while the other side is asked (s).
pub const OPENING_ANSWERS_SECS: f64 = 20.0;
/// How long it stands in one for a ride to begin (s): the airlock's takes
/// three seconds and lets one out after nine, the crane's waits six at the
/// top.
pub const RIDE_BEGINS_SECS: f64 = 30.0;
/// How long the command asks for the other side's answer before it sends the
/// agent off without (s).
pub const OPENING_ASK_WAIT: Duration = Duration::from_secs(10);

// --- Following in a body that flies (#1430, owner 2026-09-24) ---

/// How high a flying body escorts a player it follows: its underside
/// this far above the highest ground on the way to them (m) - low enough
/// to be with them, high enough to clear what they walk past.
pub const ESCORT_HEIGHT_M: f32 = 8.0;
/// How long a player has to stand still before a flying follower lands
/// beside them (s).
pub const LAND_BESIDE_AFTER_SECS: f64 = 5.0;
/// Moving less than this a player stands still (m).
pub const PLAYER_STILL_M: f32 = 0.5;
/// The least room a flying follower leaves between its side and the
/// player, whatever distance it was asked to keep (m) - it lands beside
/// them, never on them.
pub const ESCORT_ROOM_M: f32 = 1.5;

// --- Flying an airplane (#1431, owner 2026-09-24; #1615) ---
//
// The game's airplane flies as a light airplane does (#1615): it turns
// by banking, holds its height with no key held, and keeps its throttle
// where it is left. So a flight sets its speed on the throttle, its
// climb on W and S, and its heading on A and D - see
// `agent::daemon::movement::wing`.

/// The speeds a flight flies it at, as multiples of its stall speed:
/// cruising, coming down a final, and lifting her nose on her take-off
/// run.
pub const WING_CRUISE_OVER_STALL: f32 = 1.5;
pub const WING_APPROACH_OVER_STALL: f32 = 1.3;
pub const WING_ROTATE_OVER_STALL: f32 = 1.15;
/// The vertical speed an airplane asks for per metre it is off its
/// height (1/s), and the most it asks for up and down (m/s). Its sink
/// has to be well over a final's own - [`GLIDE_SLOPE`] at its approach
/// speed, 2.1 m/s for the default airplane - or a final begun over the
/// glide never comes down onto it.
pub const WING_CLIMB_GAIN: f32 = 0.6;
pub const WING_MAX_CLIMB: f32 = 3.0;
pub const WING_MAX_SINK: f32 = 4.0;
/// How far its climb may be off the one it wants before it pitches
/// (m/s). Inside that no key is held, and its path holds.
pub const WING_CLIMB_BAND: f32 = 0.3;
/// How far its speed may be off the one it wants before it moves the
/// throttle (m/s). Inside that no key is held, and the throttle holds.
pub const WING_SPEED_BAND: f32 = 0.5;
/// How far off where it wants its path an airplane may leave it in the
/// air, past the turn its bank still has in it (degrees).
pub const WING_BANK_DEAD_ZONE_DEG: f32 = 1.5;
/// How far off where it wants its nose it may leave it on the ground
/// (degrees). A frame of steering turns it about 2.
pub const WING_YAW_DEAD_ZONE_DEG: f32 = 3.0;
/// Its box's underside this far over its wheels' reach, it is down: a
/// frame closes it (m).
pub const WING_WHEELS_DOWN_M: f32 = 0.1;
/// Coming in to land, it closes its throttle this far over the ground
/// (m): a second or so out, time for the throttle to shut.
pub const WING_POWER_OFF_M: f32 = 3.0;
/// Its path lines up on its point when it points within this of it
/// (degrees).
pub const LINED_UP_DEG: f32 = 10.0;
/// And when it passes within this of the point, to one side (m).
pub const LINED_UP_ASIDE_M: f32 = 4.0;
/// On a final, something standing under the glide that the ground's
/// height does not show - a roof, a tree - is in the way when it stands
/// this far over the ground (m), and the airplane is within this of it:
/// a boulder is not, nor a cliff's edge its footprint straddles.
pub const UNDER_THE_GLIDE_M: f32 = 3.0;
/// How far out an airplane's final approach starts (m): lined up by
/// then, it comes down on its point; not, it goes round.
pub const FINAL_M: f32 = 80.0;
/// How far out it flies to come round again (m): far enough that its
/// path - which swings round over tens of metres - has lined up again
/// by the time it is back at the final's start.
pub const GO_ROUND_TO_M: f32 = 170.0;
/// How many times it comes round before it lands where it can and says
/// it is stuck.
pub const MAX_GO_ROUNDS: u32 = 2;
/// The final's glide: metres down per metre on.
pub const GLIDE_SLOPE: f32 = 0.15;
/// Where its glide meets the ground, short of the point (m): about what
/// it rolls, braking, after it floats onto its wheels at a little over
/// its stall. With the default airplane, rounding out it touches down
/// about 20 m short and rolls 17 (#1615); ten approaches on the bench's
/// floor stop 0.7-5.8 m from their point.
pub const TOUCHDOWN_SHORT_M: f32 = 14.0;
/// Under this height over its wheels' reach it rounds out, coming down
/// more slowly the lower it is (m).
pub const FLARE_FROM_M: f32 = 2.0;
/// The sink it touches down at, rounded out (m/s).
pub const FLARE_SINK: f32 = 0.6;
/// Stopped this near its point, an airplane has arrived (m). Where it
/// touches down and how far it rolls vary with its approach, so its
/// stop cannot be promised much nearer: the bench's landings stop
/// 0.7-5.8 m off (#1615).
pub const ARRIVE_WINGED_M: f32 = 10.0;
/// The clear run an airplane needs on the ground to take off (m): the
/// default airplane is a metre up 35 m on (#1615).
pub const TAKE_OFF_RUN_M: f32 = 40.0;
/// How high over the ground it sweeps its run (m): clear of the ground
/// it rests on, not of a kerb.
pub const TAKE_OFF_SWEEP_LIFT_M: f32 = 0.3;
/// On the ground, a run this far off its nose is swung round to before
/// it rolls (degrees).
pub const WING_SWING_FIRST_DEG: f32 = 15.0;
/// Landing where it can - halted, or out of tries - an airplane comes
/// down at this (m/s), rounding out at the bottom. At 1 m/s a halt 12 m
/// up glided on 185 m before it was down.
pub const FORCED_SINK: f32 = 2.0;

// --- Looking (#1420) ---

/// A picture's size in pixels: about what a vision model takes in whole,
/// 16:9 like the game's own window, and a width that is a multiple of 64
/// so the GPU readback has no row padding to strip.
pub const LOOK_SIZE: (u32, u32) = (1024, 576);
/// Frames the snapshot camera renders before its picture is read back.
/// A camera spawned where it shoots draws everything on its first frame:
/// measured, frame 0 and frame 3 of the same pose differed only where
/// something moves - fronds in the wind, clouds, water, the body's idle
/// (0.05% and 0.72% of the pixels, two views, 2026-09-23). The one frame
/// is for a material still being prepared when the camera arrives, which
/// the renderer queues again on the next.
pub const LOOK_WARMUP_FRAMES: u32 = 1;
/// How long a `look` may take before it is given up and its camera
/// removed. The first one in a daemon's life compiles the render
/// pipelines it needs, on the render thread, before its first frame.
pub const LOOK_ANSWER_TIMEOUT: Duration = Duration::from_secs(120);
/// Where pictures go unless `--out` says otherwise, under [`HOME_DIR`]:
/// one private directory per account.
pub const LOOKS_DIR: &str = "looks";
/// How many pictures that directory keeps; the oldest go first.
pub const LOOKS_KEPT: usize = 32;

// --- The interface (#1424) ---

/// How long an interface command may take to answer. It gives itself up
/// after 90 frames - three seconds at the daemon's rate - so this is for
/// a daemon whose frames have slowed, as a world compiling slows them.
pub const UI_ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

// --- Editing (#1422) ---

/// How far past a catalogue entry's clearance radius `agent place` with
/// no point puts it ahead of the agent (m): clear of the body, near
/// enough to see it land.
pub const PLACE_AHEAD_M: f32 = 2.0;
/// How long `agent save --wait` waits for a save whose answer names no
/// deadline - a daemon from before the answer carried one. The game
/// gives a world or avatar save up after `PUBLISH_TASK_DEADLINE` (a
/// minute), and this is that and [`SAVE_WAIT_MARGIN`]. An inventory save
/// is given longer - a request's bound for every request it can make
/// (#1839, #1845, `SaveBound`) - so a save's answer names the game's own
/// deadline (`gives_up_after_secs`) and the wait is that and the margin.
pub const SAVE_WAIT: Duration = Duration::from_secs(90);
/// What `agent save --wait` waits beyond the deadline the game gives the
/// save up at (#1845): the event that says it ended comes a frame or so
/// after, and the CLI asks for events in long polls.
pub const SAVE_WAIT_MARGIN: Duration = Duration::from_secs(30);
/// The longest `agent load --wait` waits for an inventory world to land
/// (#1843). The game gives a load up after `PUBLISH_TASK_DEADLINE` and
/// a request's timeout per four parts fetched - 90 s for a world of up
/// to four parts, as most are; this is that and a margin. A larger
/// world can take longer, and its event still comes.
pub const LOAD_WAIT: Duration = Duration::from_secs(120);
/// The longest `agent gift give --wait` waits for an answer (#1423). An
/// offer nobody answers lapses after `PENDING_OFFER_TIMEOUT_SECS` (three
/// minutes), which answers the wait too; this is that and a margin. A
/// world given or accepted (#1847) is answered when it lands, which its
/// fetch gives up in time to do inside those three minutes, so
/// `gift accept --wait` waits as long.
pub const GIFT_WAIT: Duration = Duration::from_secs(200);

// --- Travel (#1419) ---

/// How long the unsaved-edits guard may stand asking before the daemon
/// withdraws the trip and says why: nobody is there to answer the
/// dialog it draws (s).
pub const GUARD_WAIT_SECS: f64 = 3.0;
/// The longest `agent travel --wait` waits for the trip to end.
pub const TRAVEL_WAIT: Duration = Duration::from_secs(5 * 60);

// --- Offline mode (#1415) ---

/// The identity an offline agent stands in as: a well-formed `did:plc`
/// no directory knows, so its world and its body are the ones seeded
/// from it (the loading gate reads an unknown identity as "nothing
/// published"). Its seeded body walks. `--stand-in` names another, and
/// with it another body: `did:plc:agentofflinecar22222222e` is a
/// roadster (a car), `did:plc:agentofflineboat2222222d` a steam tug (a
/// hover-boat) and `did:plc:agentofflineair222222222` an airship (a
/// helicopter: a twin envelope, the slowest of them to turn, until #1657,
/// and a Zeppelin since - her CivicCampus theme is one of the Zeppelin's
/// homes, so the fan-out's types left her one, #1658-#1663),
/// `did:plc:agentofflinebeast22222ia` a dog on four legs (#1808) and
/// `did:plc:agentofflinewinged2222cu` an owl (#1882) - found with the
/// render tool's `--outfit` (#1421, #1430).
pub const OFFLINE_DID: &str = "did:plc:agentofflinestandin22222";
/// The offline agent's handle, on a name that can never resolve.
pub const OFFLINE_HANDLE: &str = "agent.offline.invalid";
/// The relay an offline agent is pointed at: a name that can never
/// resolve (RFC 6761), so its socket never leaves the machine and it
/// meets nobody.
pub const OFFLINE_RELAY_HOST: &str = "relay.offline.invalid";
