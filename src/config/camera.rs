//! Camera (camera.rs).

/// The height of the body [`crate::basis::view::ORBIT_RADIUS`] frames (m): the default
/// person's 1.80 m capsule, as tall as they stand
/// (`HumanoidParams::default().stand_height()`, pinned by a test). A
/// four-legged beast's rest radius is [`crate::basis::view::ORBIT_RADIUS`] in its proportion
/// to it (#1804, owner decision D5).
pub const ORBIT_RADIUS_STATURE: f32 = 1.8;
/// The nearest a four-legged beast's rest radius comes (m) - a cat's and a
/// dog's (#1804, D5), who in proportion to their height would rest at 3.4
/// and 4.7 m. Below it the view holds little beyond the body and the wheel
/// is a few notches from the orbit's floor ([`ZOOM_LOWER_LIMIT`]) and the
/// eyes. The farthest is a person's [`crate::basis::view::ORBIT_RADIUS`], as a default horse's
/// is: no beast rests farther out than a person does.
pub const BEAST_ORBIT_RADIUS_MIN: f32 = 5.0;

/// Initial camera world-space position [x, y, z].
pub const INITIAL_POS: [f32; 3] = [0.0, 8.0, 12.0];
/// Closest zoom (m) - keeps the camera from tunnelling inside the
/// avatar's own visuals (#853).
pub const ZOOM_LOWER_LIMIT: f32 = 2.0;
/// Farthest zoom (m) - frames a whole settlement while staying well
/// inside the fog-visibility envelope ([`crate::basis::fog::VISIBILITY`]), past
/// which everything is haze anyway.
pub const ZOOM_UPPER_LIMIT: f32 = 200.0;

/// Lowest orbit pitch (rad) under the orthographic camera (#1603): 20
/// degrees down. An orthographic view has no horizon - nothing shrinks
/// with distance - so looking level shows a wall of terrain under a flat
/// band of sky; looking down at least this far keeps the ground in view.
pub const ORTHO_PITCH_LOWER_LIMIT: f32 = 0.35;
/// How far behind an orthographic camera its view reaches, per metre of
/// its lens's scale (#1603). An orthographic view is a box as wide at
/// the camera as at its focus; one cut off at the camera would slice the
/// ground at the frame's foot near the pitch floor, and a building or a
/// hill beside the camera at any pitch. Twice the scale clears the
/// ground at the floor (`(1 + 2) sin 0.35 > tan 22.5 cos 0.35`) and,
/// at the farthest zoom, still stays inside the sky cuboid round the
/// camera.
pub const ORTHO_BACK_SHARE: f32 = 2.0;

/// Sample count along the focus→camera ray for the terrain clamp -
/// at the 200 m zoom ceiling this probes every ~12.5 m, finer than
/// any terrain feature the 2 m-cell heightmap can express.
pub const TERRAIN_CLAMP_SAMPLES: u32 = 16;
/// Shortest focus→camera distance the terrain clamp may shrink to (m).
pub const TERRAIN_CLAMP_MIN_DIST: f32 = 1.0;

/// How far over a body something solid is a roof (#2109, m). In a hall
/// higher than this the camera has room as under the open sky.
pub const ROOF_OVER_M: f32 = 30.0;
/// How steeply up the ways round a body are felt from its middle (rad, 25
/// degrees): about as steeply as the orbit looks down on it at rest
/// ([`crate::basis::view::ORBIT_PITCH`]), so a way that is shut is one no camera sees it from.
/// From its middle and not its head: under a canopy on posts, a bus stop or
/// a market hall, a camera outside loses the head and still sees the rest.
pub const ROOF_LOOK_UP: f32 = 0.436;
/// How far along them (m): twice the orbit's rest. In Kairos's hall of
/// 180 m a wall shuts a way for whoever stands beside it, and not from the
/// other side of the hall.
pub const ROOF_LOOK_M: f32 = 25.0;
/// Of the eight ways, how many are shut for a body to be inside ...
pub const ROOF_WAYS_IN: usize = 7;
/// ... and how few, with the roof still over it, before it is out again.
/// Between the two it stays what it was: the way out through the panes of a
/// church or the mouth of a barn is open from the middle of the room.
pub const ROOF_WAYS_OUT: usize = 2;
/// How long (s) it must have been inside for the camera to come in: at a
/// walk about a step under the roof.
pub const ROOF_IN_AFTER_S: f32 = 0.25;
/// How long (s) it must have been out for the camera to follow ...
pub const ROOF_OUT_AFTER_S: f32 = 0.25;
/// ... and how long where only the roof is missing and at least so many
/// ways are still shut: a skylight, or the gap between two halves of a
/// roof, is walked past in less, and a walled yard is not.
pub const ROOF_HOLE_AFTER_S: f32 = 1.0;
pub const ROOF_HOLE_WAYS: usize = 5;
/// How many of the nine rays are cast in a second: one a frame at 60.
pub const ROOF_FEELS_HZ: f32 = 60.0;
/// The ball swept from the body toward the camera (m). The near plane's
/// corners lie 0.13 m from the lens, and 0.17 on a very wide screen; and
/// a person is 0.3 m from their middle to the wall they lean on.
pub const ROOF_LENS_BALL_M: f32 = 0.25;
/// Of what room there is behind it past this (m) ...
pub const ROOF_SPARES_FROM_M: f32 = 1.0;
/// ... the camera leaves this share free: what is drawn on a wall, the
/// round lining of a burrow or the beams of a house, often stands further
/// into the room than what is solid of it.
pub const ROOF_SPARES: f32 = 0.25;
/// From how far behind a body (m, to the ball) a doorway with a door in it
/// holds the camera on the body's side of it while it is open (#2174). Nearer,
/// it is still in the doorway. A shut one does so from any distance.
pub const ROOF_DOOR_M: f32 = 1.2;
/// How fast the camera comes in past a limit that leaps (1/s): nine
/// tenths of the way in about 0.2 s.
pub const ROOF_IN_RATE: f32 = 18.0;
/// How fast it goes out again (1/s): nine tenths of the way in about
/// 1.5 s.
pub const ROOF_OUT_RATE: f32 = 2.5;
/// How long (s) nothing must have held the camera before it goes out
/// while still inside: a window or the gap between two posts is past by
/// then.
pub const ROOF_HOLD_S: f32 = 0.6;
/// A limit nearing no faster than this (m/s) slides, and the camera goes
/// with it; a faster one has leapt, and is eased toward.
pub const ROOF_SLIDES_M_S: f32 = 15.0;
/// The nearest the camera comes to the eyes (m).
pub const ROOF_NEAREST_M: f32 = 0.05;
/// Two distances this near are one (m).
pub const ROOF_THERE_M: f32 = 0.02;
/// From this near (m) the view begins to rise from a person's middle to
/// their eyes ...
pub const ROOF_RISES_FROM_M: f32 = 4.0;
/// ... and is there at this.
pub const ROOF_RISEN_AT_M: f32 = 1.6;
/// How far off a person's outline the camera still sees nothing but the
/// back of their head (m), and leaves them out of the picture.
pub const ROOF_HEAD_M: f32 = 0.4;
/// How much further out it has to be before it shows them again (m).
pub const ROOF_SHOWS_M: f32 = 0.25;
/// How far from the door a body that came out has left the house behind
/// (m): the orbit's rest.
pub const ROOF_LEFT_BEHIND_M: f32 = crate::basis::view::ORBIT_RADIUS;
/// A focus that moves further than this in one frame (m), and faster than
/// anything flies (m/s), was set down somewhere else.
pub const ROOF_JUMP_M: f32 = 3.0;
pub const ROOF_JUMP_M_S: f32 = 100.0;
/// How long (s) after that the camera is simply where it belongs, with
/// nothing to ease from.
pub const ROOF_ARRIVES_S: f32 = 0.5;
/// Freeze vehicle-yaw inheritance while `|forward.y|` exceeds this
/// (#853): heading is undefined near-vertical, and Euler extraction
/// there whipped the camera π mid-loop.
pub const YAW_FREEZE_FORWARD_Y: f32 = 0.95;

/// Where the eyes are in a body, as a fraction of its height from its
/// feet: an adult's eye line is 93-94% of their stature, and a vehicle
/// sees from near its top. The fallback for a body with no rig to read
/// an eye line from, in first person (#1745) and in the agent's `look
/// --view eyes` (#1420).
pub const EYE_HEIGHT_FRACTION: f32 = 0.93;

/// Seconds the camera takes to move between the orbit and the eyes, each
/// way (#1745): long enough to read as the zoom carrying on, short
/// enough not to stand between a player and the view they asked for.
pub const FIRST_PERSON_BLEND_S: f32 = 0.25;
/// How far into that move (eased, 0 at the orbit, 1 at the eyes) the
/// player's own body leaves their view, and comes back on the way out:
/// past a third of the way the camera is inside the head's reach.
pub const FIRST_PERSON_HIDE_AT: f32 = 0.35;
/// How long, seconds, the browser has to grant the pointer lock mouse look
/// asks for before its absence counts as the pointer let go (#1754): the
/// request is answered asynchronously, and refused outright without a
/// click or a key to back it - a zoom into the eyes is neither. The
/// browser's alone: a native window holds its pointer without asking.
#[cfg(target_arch = "wasm32")]
pub const MOUSE_LOOK_LOCK_GRACE_S: f64 = 0.5;
/// How quickly the eyes follow the head as the pose carries it, seconds
/// (#1749): the time constant of a first-order lag on the eye line's
/// departure from where it stands at rest. A walk bobs the head about
/// twice a second, and this passes about a quarter of that bob; a slow
/// change of posture - a swim's crawl, a sit - it follows whole within a
/// second.
pub const FIRST_PERSON_EYE_RESPONSE_S: f32 = 0.3;
/// The orbit's lowest pitch while looking through the eyes (#1745): 83
/// degrees up. The orbit's own floor ([`crate::basis::view::PITCH_LOWER_LIMIT`]) keeps a
/// chase camera off the ground; an eye has no ground behind it to hit.
pub const FIRST_PERSON_PITCH_LOWER_LIMIT: f32 = -1.45;
/// The render layer a body hidden from its own first-person camera is
/// moved to (#1745): the world camera draws only layer 0, the sun casts
/// shadows from this one too, so the body keeps its shadow. Layer 1 is
/// the item preview's stage, 31 the agent's interface pictures.
pub const FIRST_PERSON_BODY_LAYER: usize = 2;

/// The zoom-in that takes the camera past its closest orbit into first
/// person (#1745), in the orbit crate's own units: one wheel notch is
/// 1.0, a trackpad's 200 pixels are 1.0 (it scales pixels by 0.005), a
/// trackpad pinch counts ten times its scale, a touch pinch 0.015 a
/// pixel of the fingers' spread.
pub const ZOOM_PUSH_NOTCH: f32 = 1.0;
/// How long the orbit must have rested at its closest, with no zoom-in
/// arriving, before a zoom-in counts toward first person (#1745). A
/// trackpad swipe that carries the camera down to [`ZOOM_LOWER_LIMIT`]
/// goes on sending input while its momentum lasts, and each of those
/// starts the wait again: without it the swipe fell straight through
/// into the eyes.
pub const ZOOM_PUSH_SETTLE_S: f64 = 0.15;
/// A push gathered at the floor and then left this long is dropped: a
/// half-push long ago and a half-push now are not a push.
pub const ZOOM_PUSH_IDLE_S: f64 = 0.4;
/// The zoom-out that brings first person back to the orbit (#1745): half
/// a notch, so one wheel notch or a short trackpad pull does it.
pub const ZOOM_PULL_NOTCH: f32 = 0.5;

/// Camera distance (m, from a body's ROOT) at which a rigged body's hair
/// swaps to the engine's far tier - `bevy_symbios_avatar::HairLod::switch`
/// for this lens (#1358).
///
/// **Not the adapter's 12 m default, and the difference is this lens.**
/// The engine judged its far tier (symbios-avatar #350) at about 78 pixels
/// a metre, which is what a 1080-line camera at 60° vertical shows at 12 m.
/// Overlands' camera is Bevy's default 45° ([`super::camera`] leaves `fov`
/// alone), so the same window resolves 1080 / (2·tan 22.5°·d) = 1304/d
/// pixels a metre and does not fall to 78 until **16.7 m**. Measured on
/// seed 42's head through the render tool's copy of this lens at 1920×1080:
/// 24 px crown-to-collar at 12 m, 18 px at 16 m, 15 px at 20 m, against the
/// 17 px the engine was judging.
///
/// **The other half is where the chase camera rests.** [`crate::basis::view::ORBIT_RADIUS`] is
/// 12 m from the chassis CENTRE and the body root hangs half a capsule
/// (0.90 m) below it, so at rest the camera is 12.38 m from the root - past
/// a 12 m switch. The adapter's default would put the owner's own body in
/// its far tier at the zoom the game opens on, and flip it on any nudge.
///
/// **A four-legged beast rests inside it** (#1804). Its head grows no hair,
/// but since symbios-avatar #407 a maned beast's fur has a far tier, its
/// mane drawn as a coarser solid and the rest of its fur as it was, so the
/// switch turns a mane as it turns a person's hair (owner decision D12 had
/// all fur draw at every distance until then). The orbit rests round a
/// beast at most [`crate::basis::view::ORBIT_RADIUS`] from its eyes, nearer than this, so the
/// owner's own beast draws its near tier at the zoom the game opens on
/// (pinned by `a_beast_rests_inside_the_hair_switch`).
/// The switch is judged in pixels a metre through this lens, whichever body
/// the camera happens to follow, so a person standing by a beast crosses
/// it at the distance they always did.
pub const HAIR_SWITCH: f32 = 16.7;

/// Width of the band the hair tiers crossfade over (m). **Zero, and not a
/// matter of taste** (#1358).
///
/// The hair's material is the avatar adapter's, which has nothing of our own
/// fade ([`crate::fade`]), so any non-zero margin switches on Bevy's dither
/// shader, which in 0.19.1, and still in 0.20.1, reads the visibility-range
/// table as a 64-entry uniform on WebGL2 while
/// the bind-group layout declares room for one entry:
/// `pbr_opaque_mesh_pipeline` fails validation and the app quits on the
/// first frame a band is drawn. Measured in Chromium against the published
/// adapter with 40 bodies (bevy_symbios_avatar #48); margin 0 never
/// compiles that shader. `a_hair_crossfade_would_quit_every_webgl2_client`
/// in [`crate::player`] is the guard. Nothing is lost by it: drawn a step
/// before and a step past [`HAIR_SWITCH`], the two look the same (#2168).
pub const HAIR_MARGIN: f32 = 0.0;

/// The world camera's far plane (m). Bevy draws with an infinite
/// reverse-Z projection, so this bounds frustum culling only, never depth
/// precision. The sky cuboid holds the camera and is never culled; the
/// plane stands well past anything else a world draws, the orthographic
/// camera's stand-off included.
pub const FAR_PLANE_M: f32 = 25_000.0;

pub mod fog {

    /// The fog the sun's shadow reach and the ground cover's cut are
    /// set for is the drawn one - a weather's fog in it - held on the
    /// cover's grid of this many metres, rounded up
    /// (`drawn_environment::HeldFog`, #1688).
    pub const HOLD_STEP_M: f32 = crate::config::draw_distance::STEP_M;
    /// A held fog that closes in is taken only once it is this share
    /// nearer than the one held (#1688): a weather that comes and goes
    /// retunes the reach and the cut a few times a transition, not at
    /// every step.
    pub const HOLD_SHARE: f32 = 0.2;
}
