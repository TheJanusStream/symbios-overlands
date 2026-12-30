//! Winged flight on the on-foot preset (#1861): one chassis with a runtime
//! mode, flown by an arcade model.
//!
//! A body whose record carries a flight section
//! ([`crate::pds::FlightParams`]) walks as any on-foot body does, and takes
//! to the air on Space. What it is doing is a [`FlightMode`] on the chassis
//! ([`Flight`]), never the record: a preset swap at every take-off would edit
//! the published record - an unsaved avatar, an undo step, an avatar update
//! to everyone and a chassis rebuilt.
//!
//! # Keys
//!
//! * **Space** on the ground takes off: a leap up and forward, and two beats
//!   for a body that can flap. In the air a press beats once and holding it
//!   keeps beating at the wingbeat rate, each beat costing stamina.
//! * **No key** in the air glides, at the polar's trim speed - the nose drops
//!   when the body is slow and rises when it is fast - recovering stamina.
//! * **W / S** pitch the nose down and up, trading height for speed.
//! * **A / D** bank left and right, which turns the body, to the record's
//!   steepest bank at its roll rate; let go, the wings level.
//! * **Shift** folds the wings and dives.
//!
//! A body walking off a ledge opens its wings once it has fallen a moment,
//! and Space in the air does at once.
//!
//! # The model
//!
//! Arcade, not aerodynamic (research-11, section 8.5). The air turns the
//! body's path toward its nose and holds it up against its weight, with no
//! more than `(speed / stall_speed)^2` of its weight: at its stall speed it
//! can just hold level. Drag is the glide polar's, its least at the trim
//! speed - half there from the speed, half from the lift - so a hands-off
//! glide at trim gives up a metre of height for every `glide_ratio` it
//! travels and sinks at `trim_speed / glide_ratio`. Under the stall speed
//! the nose drops whatever is held and the body dives until it is flying
//! again: it never just falls. A turn is a bank: the heading turns at the
//! coordinated rate `g tan(bank) / speed` and the path follows the nose.
//!
//! An insect rides none of it (#2151): it hangs in the air where it is left and goes
//! where its keys say, [`hover`].
//!
//! # Landing on tops
//!
//! A flight looks along its path for the TOP of something - ground, a roof,
//! a deck, a branch's top, anything whose surface leans less than 30 degrees
//! from level, as a rotorcraft's landing reads it - within a capture radius
//! of it. The flare begins by time to contact (the distance along the path
//! over the speed, as pigeons judge it), not by distance: the nose comes up,
//! the speed bleeds away, and the path is drawn onto the point. Resting on a
//! top, as `super::resting_on` reads one, or within a few centimetres over
//! one, the body lands, settles, and is on the ground.
//!
//! # The chassis turns kinematically
//!
//! In the air its rotation is WRITTEN, every step, from the flight's own
//! heading, pitch and bank, and the physics holds all three of its rotations
//! (`LockedAxes`), on a beast's lying capsule as on a person's. A physical
//! attitude - torques toward a target, as the airplane's - would let a bump
//! against a branch tumble the body and would make the attitude an answer of
//! the solver rather than of the keys; written, it is exactly what the model
//! says, readable by a later phase that poses a rigged body from it
//! ([`Flight::attitude`]), and sent to peers in the chassis' transform. On
//! the ground the walk turns it, as it always did.
//!
//! **The collider is the ground one through every mode** (#1877), turned
//! with the written attitude. Turned about its middle an upright capsule
//! never dips, but one lying along the body does: a rigged winged body
//! lying so - a bat or a glider - raises its take-off nose at its pitch
//! rate, from level, rather than setting it on the leap's step, which put
//! its tail into the ground it leapt from. So does a person with wings, who is
//! drawn crouching on the ground on that step. Every other body sets it at once.
//!
//! # A rigged winged body
//!
//! A rigged body is posed by the engine's airborne motion from this mode, its
//! beat and its time to contact (`rigged::aloft`): [`Flight::beat_phase`]
//! and [`Flight::contact`] are what it reads, and a peer's mode is kept with
//! when it was heard ([`PeerFlight`]) so it is drawn with the pose it
//! speaks of.
//!
//! # What is passive
//!
//! The keys are read by [`read_flight_keys`], which stands down while the
//! owner types (#821); the flight itself is [`fly_on_foot`]'s, which does
//! not - typing in the air glides.

use avian3d::prelude::*;
use bevy::prelude::*;
use symbios_avatar::anim::Flier;

use crate::pds::{FlightParams, HumanoidParams, LocomotionConfig};
use crate::state::{LiveAvatarRecord, LocalPlayer, TravelingTo};
use crate::water::WaterSurfaces;

use super::humanoid::{JumpQueued, WaterColumn, WaterState, water_state};
use super::{HumanoidPreset, VisualsEditFreeze};

mod hover;
#[cfg(test)]
mod tests;

/// What a flying body is doing (#1861). Runtime state on the chassis, never
/// on the record; sent to peers by its [`Self::wire`] code.
///
/// **Append only**: a peer reads the code by its position in [`Self::ALL`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlightMode {
    /// On its feet: the on-foot walk moves it.
    #[default]
    Ground,
    /// The leap off the ground, and its first beats.
    Takeoff,
    /// Beating its wings, the flap key held.
    Flap,
    /// Wings spread, no key: the glide polar.
    Glide,
    /// Wings folded, Shift held: falling nose-first.
    Dive,
    /// Nose up over a top it is about to land on.
    Flare,
    /// Down on a top, settling onto its feet.
    Land,
}

impl FlightMode {
    /// Every mode, in wire order.
    pub const ALL: [Self; 7] = [
        Self::Ground,
        Self::Takeoff,
        Self::Flap,
        Self::Glide,
        Self::Dive,
        Self::Flare,
        Self::Land,
    ];

    /// Its code on the wire: its place in [`Self::ALL`].
    pub fn wire(self) -> u8 {
        Self::ALL
            .iter()
            .position(|mode| *mode == self)
            .map_or(0, |at| at as u8)
    }

    /// The mode a wire code names - `None` for one this build does not know,
    /// from a newer peer.
    pub fn from_wire(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    /// Off its feet, or not yet settled on them: the physics holds every
    /// rotation and the flight writes it.
    pub fn airborne(self) -> bool {
        self != Self::Ground
    }

    /// Its name, as the agent's `status` says it.
    // Read by the agent's `status`, which is Unix-only, and the tests.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn word(self) -> &'static str {
        match self {
            Self::Ground => "ground",
            Self::Takeoff => "takeoff",
            Self::Flap => "flap",
            Self::Glide => "glide",
            Self::Dive => "dive",
            Self::Flare => "flare",
            Self::Land => "land",
        }
    }
}

/// How long (s) the take-off lasts before the body flies as its keys say: a
/// leap and two beats at the default wingbeat.
pub(crate) const TAKEOFF_S: f32 = 0.6;
/// How many beats the take-off gives a body that can flap.
const TAKEOFF_BEATS: u32 = 2;
/// The take-off's nose, up (radians, about 20 degrees).
const TAKEOFF_PITCH: f32 = 0.35;
/// How the leap splits between up and forward.
const LEAP_UP: f32 = 0.8;
const LEAP_FORWARD: f32 = 0.6;
/// How much stronger a body that cannot flap leaps (research-11, section
/// 3.3: a glider's leap is all it has).
const GLIDER_LEAP: f32 = 1.6;
/// How a beat's push splits between the body's up and its nose.
const BEAT_UP: f32 = 0.8;
const BEAT_FORWARD: f32 = 0.6;
/// A press beats at once when at least this share of a beat's period has
/// passed since the last; a held key beats once a period.
const PRESS_BEAT_SHARE: f32 = 0.5;
/// Stamina an exhausted body must get back (a share of full) before it can
/// flap again: without the margin a held key would beat each beat's worth
/// the moment it came back.
const EXHAUSTED_UNTIL: f32 = 0.25;
/// How much faster stamina comes back standing on something than gliding.
const GROUND_RECOVERY: f32 = 3.0;
/// How far under a beat's cost what is left of a stamina may fall and still
/// beat, as a share of the cost (#1888): a thousandth of a beat, the float a
/// stamina loses counting down its beats, so a full one holds every whole
/// beat its record gives it.
const STAMINA_SLACK: f32 = 1.0e-3;

/// How fast (1/s) the air turns the path toward the nose, at the speed's
/// own scale.
const PATH_GAIN: f32 = 3.0;
/// How far the hands-off nose rises (radians) for each trim speed it flies
/// over the trim - and drops for each under: a glider's speed stability.
const SPEED_TRIM_GAIN: f32 = 0.5;
/// The hands-off nose's range (radians): 30 degrees down to 15 up.
const TRIM_PITCH_DOWN: f32 = -0.52;
const TRIM_PITCH_UP: f32 = 0.26;
/// W's nose (radians below the hands-off one, at most 45 degrees down) and
/// S's (about 25 degrees up).
const PUSH_PITCH: f32 = 0.52;
const PUSH_PITCH_MOST: f32 = -0.79;
const PULL_PITCH: f32 = 0.44;
/// How far over the glide's nose a beating body holds its own (radians,
/// about 20 degrees): a climb at its trim.
const FLAP_CLIMB_PITCH: f32 = 0.35;
/// A stalled nose (about 40 degrees down), pitched there half again as fast.
const STALL_PITCH: f32 = -0.7;
/// A stalled body flies again over this share of its stall speed.
const STALL_RECOVER: f32 = 1.25;
/// The dive's nose (about 60 degrees down), its lift and its drag, as shares
/// of the spread wings'.
const DIVE_PITCH: f32 = -1.05;
const FOLDED_LIFT: f32 = 0.15;
const FOLDED_DRAG: f32 = 0.5;

/// The flare begins when contact is this near (s): research-11's 0.3-0.5,
/// a 2-3 beat flare.
pub(crate) const FLARE_TAU_S: f32 = 0.45;
/// And gives up when contact moves this far off (s), or the top is lost for
/// [`FLARE_LOST_S`].
const FLARE_ABORT_TAU_S: f32 = 1.2;
const FLARE_LOST_S: f32 = 0.3;
/// The flare's nose (about 55 degrees up), pitched there twice as fast; its
/// lift and its drag as shares of a glide's.
const FLARE_PITCH: f32 = 0.96;
const FLARE_LIFT: f32 = 1.3;
const FLARE_DRAG: f32 = 4.0;
/// How far ahead (s at its speed) a flight looks for a top to land on.
const LOOK_AHEAD_S: f32 = 1.5;
/// The capture radius, as a share of the body's height (at least its own
/// radius): a top this near the path is one it can land on.
const CAPTURE_OF_HEIGHT: f32 = 0.6;

/// The steepest surface a body lands on: a rotorcraft's (the cosine of 30
/// degrees), so a roof's or a deck's top counts and a wall never does.
pub(crate) const LAND_NORMAL_Y: f32 = super::helicopter::LAND_NORMAL_Y;
/// How far under its feet a top may be and the body still be down on it (m),
/// as a rotorcraft's `NEAR_GROUND_M`.
const NEAR_TOP_M: f32 = 0.1;
/// How long (s) the landing settles before the body is on its feet, and how
/// fast (1/s) it takes away its speed over the ground meanwhile.
pub(crate) const LAND_S: f32 = 0.25;
const LAND_BRAKE: f32 = 8.0;
/// A body on its feet falling faster than this (m/s) for [`OPEN_AFTER_S`]
/// opens its wings: it walked off a ledge.
const OPEN_FALLING_M_S: f32 = 2.5;
const OPEN_AFTER_S: f32 = 0.2;

/// What a flying body is doing, and its attitude and stamina (#1861): on
/// every on-foot chassis, at [`FlightMode::Ground`] for a body that does not
/// fly.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    mode: FlightMode,
    /// Heading (radians): 0 faces -Z, positive turns left, as a rotation
    /// about +Y does.
    heading: f32,
    /// Nose over level (radians).
    pitch: f32,
    /// Right wing down (radians).
    bank: f32,
    /// What is left of a full stamina, 0 to 1.
    stamina: f32,
    /// Out of stamina until it is back to [`EXHAUSTED_UNTIL`].
    exhausted: bool,
    /// Seconds since the last beat fell due ([`Self::beat`]).
    since_beat: f32,
    /// Seconds in this mode.
    in_mode: f32,
    /// The wings have stalled.
    stalled: bool,
    /// Seconds a body on its feet has been falling, or a flare without its
    /// top, or a landing body without one.
    lost: f32,
    /// Beats since the mode began: the take-off's count.
    mode_beats: u32,
    /// Every beat, counted: what a pose will phase its wings by.
    beats: u32,
    /// The time to contact of the top it closed on this step (s), if any:
    /// what a rigged winged body's flare is posed by (#1877).
    contact: Option<f32>,
    /// The height one that hovers was left at (m), while no key moves it up or down.
    hangs_at: Option<f32>,
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            mode: FlightMode::Ground,
            heading: 0.0,
            pitch: 0.0,
            bank: 0.0,
            stamina: 1.0,
            exhausted: false,
            since_beat: 1.0e3,
            in_mode: 0.0,
            stalled: false,
            lost: 0.0,
            mode_beats: 0,
            beats: 0,
            contact: None,
            hangs_at: None,
        }
    }
}

/// What a peer's winged body is doing (#1861): the modes its `Flight`
/// messages named (`network::inbound`), kept on the peer's body for what draws
/// it. Absent on a body that has never said, which is on its feet.
///
/// **A word is heard before the body it speaks of is drawn there** (#1877).
/// It comes on the reliable channel at once, while the peer's transform plays
/// out [`PEER_DELAY_S`] behind what it sent, so a landing's word arrived as
/// the body was still a tenth of a second over the top it lands on, and a
/// rigged body played its absorb in the air. So each word is kept with when
/// it was heard ([`Self::hear`]), and a rigged body takes the next only once
/// it is that old ([`Self::next_due`]), one a frame - a quick Land then
/// Ground, heard in one frame, still plays the Land. [`Self::heard`] is the
/// last word as soon as it is heard, which a generator body's gait reads as
/// it always has.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct PeerFlight {
    /// The mode the last word named, as soon as it was heard.
    pub(crate) heard: FlightMode,
    /// The last few words, oldest first.
    words: std::collections::VecDeque<PeerWord>,
}

/// One word of a peer's flight (#1877, [`PeerFlight`]): the mode it named,
/// when it was heard (the app's elapsed seconds), and its count among the
/// words its body has heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PeerWord {
    pub(crate) mode: FlightMode,
    at: f64,
    count: u32,
}

/// How long a peer's word waits before a rigged body takes it (s, #1877):
/// the transform playout's own delay, so the word and the pose it speaks of
/// are drawn together.
pub(crate) const PEER_DELAY_S: f64 = crate::config::network::KINEMATIC_RENDER_DELAY_SECS;

impl PeerFlight {
    /// How many words are kept: far more than a body plays out in a frame.
    const KEPT: usize = 8;

    /// A body whose first word, `mode`, was heard `at`.
    pub(crate) fn heard_at(mode: FlightMode, at: f64) -> Self {
        Self {
            heard: mode,
            words: std::iter::once(PeerWord { mode, at, count: 0 }).collect(),
        }
    }

    /// Hear `mode` `at`: kept, unless it is the mode the last word named - the
    /// once-a-second repeat while airborne, or a word said again on a `Hello`.
    pub(crate) fn hear(&mut self, mode: FlightMode, at: f64) {
        if mode == self.heard {
            return;
        }
        self.heard = mode;
        let count = self
            .words
            .back()
            .map_or(0, |word| word.count.wrapping_add(1));
        self.words.push_back(PeerWord { mode, at, count });
        while self.words.len() > Self::KEPT {
            self.words.pop_front();
        }
    }

    /// The word a body that last took `taken` takes `now`: the one after it,
    /// once [`PEER_DELAY_S`] old - or, for a body that has taken none of these
    /// words or fallen behind them, the newest that old. `None` while nothing
    /// new is due.
    pub(crate) fn next_due(&self, taken: Option<PeerWord>, now: f64) -> Option<PeerWord> {
        let due = |word: &&PeerWord| now - word.at >= PEER_DELAY_S;
        match taken.and_then(|taken| self.words.iter().position(|word| *word == taken)) {
            Some(at) => self.words.get(at + 1).filter(due).copied(),
            None => self.words.iter().rev().find(due).copied(),
        }
    }
}

/// The keys a flight reads on a step (#1861), written by the input-gated
/// [`read_flight_keys`] and spent by [`fly_on_foot`], so a step the keys
/// stood down on is a step with none.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FlightKeys {
    /// Space pressed since the last step: take off, or beat.
    pub(crate) press: bool,
    /// Space held: keep beating.
    pub(crate) held: bool,
    /// Nose up (+1, S) or down (-1, W).
    pub(crate) pitch: i8,
    /// Bank right (+1, D) or left (-1, A).
    pub(crate) bank: i8,
    /// Shift: fold the wings and dive.
    pub(crate) fold: bool,
}

/// A flight's numbers, as one step flies them: the record's, in radians and
/// per-second shares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wings {
    power: f32,
    can_flap: bool,
    glide_ratio: f32,
    trim: f32,
    stall: f32,
    beat_speed: f32,
    beat_period: f32,
    /// Stamina one beat costs: a weaker flyer's beats tire it sooner.
    beat_cost: f32,
    /// Stamina gliding gives back, a second.
    recovery: f32,
    takeoff: f32,
    max_bank: f32,
    roll_rate: f32,
    pitch_rate: f32,
    /// The capture radius (m).
    capture: f32,
    /// How far the feet are under the chassis' origin (m).
    feet: f32,
    /// The capsule's radius (m).
    radius: f32,
    /// A body whose take-off eases its nose up rather than setting it
    /// ([`Self::eases`]).
    eases: bool,
    /// A body that stands itself up to land ([`Self::rears`]).
    rears: bool,
    /// A body that hangs in the air by its wings alone ([`Self::hovers`]).
    hovers: bool,
}

impl Wings {
    pub(crate) fn of(flight: &FlightParams, body: &HumanoidParams) -> Self {
        let power = flight.flight_power.0.clamp(0.0, 1.0);
        let can_flap = flight.can_flap();
        let height = body.total_height();
        Self {
            power,
            can_flap,
            glide_ratio: flight.glide_ratio.0.max(1.0),
            trim: flight.trim_speed.0.max(1.0),
            stall: flight.stall_speed.0.max(0.5),
            beat_speed: flight.beat_speed.0.max(0.0),
            beat_period: 1.0 / flight.wingbeat_rate.0.max(0.5),
            beat_cost: if can_flap {
                1.0 / (flight.stamina_beats.0.max(1.0) * power)
            } else {
                f32::INFINITY
            },
            recovery: 1.0 / flight.stamina_recovery.0.max(0.5),
            takeoff: flight.takeoff_speed.0.max(0.0),
            max_bank: flight.max_bank.0.to_radians(),
            roll_rate: flight.roll_rate.0.to_radians(),
            pitch_rate: flight.pitch_rate.0.to_radians(),
            capture: (CAPTURE_OF_HEIGHT * height).max(body.capsule_radius.0),
            feet: height * 0.5,
            radius: body.capsule_radius.0,
            eases: false,
            rears: false,
            hovers: false,
        }
    }

    /// These wings on a body whose chassis turns no faster than its pitch rate as it
    /// leaves the ground and comes down, or not: a winged body lying along its capsule
    /// (#1877), whose tail would dip into the ground, and a person, who is drawn
    /// standing on the ground until the leap has carried them clear of it.
    pub(crate) fn eases(self, eases: bool) -> Self {
        Self { eases, ..self }
    }

    /// These wings as `flier`, the body the engine draws, wears them on the capsule of
    /// `body`. One that does not fly by itself, but by a section its owner gave it,
    /// flies as the prototype flew it.
    pub(crate) fn worn(self, flier: Option<Flier>, body: &HumanoidParams) -> Self {
        self.eases(flier.is_some_and(|by| body.is_lying() || by == Flier::Person))
            .rears(flier.is_some_and(Flier::rears))
            .hovers(flier == Some(Flier::Insect))
    }

    /// These wings on a body that hangs in the air by them, or not (#2151): an
    /// insect's, if they beat at all.
    pub(crate) fn hovers(self, hovers: bool) -> Self {
        Self {
            hovers: hovers && self.can_flap,
            ..self
        }
    }

    /// These wings on a body that stands itself up against the air to land, or not
    /// (#2132): a griffin, a dragon, a horse or a person with wings. **Its chassis
    /// stays level in a
    /// flare**, for the engine tips such a body up itself, and about its hips
    /// once they are down. Turned 55 degrees about the capsule's middle as
    /// well, a dragon's hips went 0.6 m into the ground it landed on.
    pub(crate) fn rears(self, rears: bool) -> Self {
        Self { rears, ..self }
    }

    /// The nose a hands-off glide holds at `speed` (radians): the polar's
    /// glide angle at the trim speed, lower when it is slower and higher
    /// when it is faster, so it settles at its trim.
    pub(crate) fn trim_pitch(&self, speed: f32) -> f32 {
        let glide = -(1.0 / self.glide_ratio).asin();
        (glide + SPEED_TRIM_GAIN * (speed - self.trim) / self.trim)
            .clamp(TRIM_PITCH_DOWN, TRIM_PITCH_UP)
    }
}

/// A top a flight is closing on (#1861): how soon it reaches it, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Approach {
    /// Time to contact (s): the distance along the path over the speed.
    pub(crate) tau: f32,
    /// Where it touches the top.
    pub(crate) point: Vec3,
}

/// What a flight reads of its body and the world on a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reading {
    pub(crate) position: Vec3,
    pub(crate) velocity: Vec3,
    /// The chassis' heading, as the walk left it (radians).
    pub(crate) facing: f32,
    /// Ground under its feet to leap off (`humanoid::feet_on_the_ground`).
    pub(crate) on_ground: bool,
    /// Resting on a top, or within [`NEAR_TOP_M`] over one.
    pub(crate) resting: bool,
    /// A top along its path.
    pub(crate) approach: Option<Approach>,
    /// In water deep enough to wade or swim, a bird in water that carries it: the
    /// walk's.
    pub(crate) in_water: bool,
    /// Gravity's pull (m/s^2).
    pub(crate) gravity: f32,
}

/// `value` moved toward `target` by at most `step`.
fn toward(value: f32, target: f32, step: f32) -> f32 {
    value + (target - value).clamp(-step, step)
}

/// The heading of a body turned `rotation` (radians, as [`Flight`] counts
/// it): the way its nose points over the ground.
pub fn heading_of(rotation: Quat) -> f32 {
    let forward = rotation * Vec3::NEG_Z;
    (-forward.x).atan2(-forward.z)
}

impl Flight {
    /// The body was turned by `yaw` without flying the turn (#2101): it goes on
    /// the way it now faces.
    pub(crate) fn turn_by(&mut self, yaw: f32) {
        self.heading += yaw;
    }

    /// What it is doing.
    pub fn mode(&self) -> FlightMode {
        self.mode
    }

    /// What is left of its stamina, 0 to 1.
    // Read by the agent's `status`, which is Unix-only, and the tests.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn stamina(&self) -> f32 {
        self.stamina
    }

    /// Every beat it has made.
    // Read by the agent's `status`, which is Unix-only, and the tests.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn beats(&self) -> u32 {
        self.beats
    }

    /// Where its wings are in their beat (#1877), in beats - a whole number
    /// at each beat, where it pushes (which a rigged body draws at the middle
    /// of its downstroke, `rigged::aloft`), and the share of a
    /// beat's period since the last between them, held at the next once a
    /// period has passed without one - at `wingbeat_rate` beats a second, the
    /// record's. Kept within the engine's 64 beats ([`symbios_avatar::Flown`]):
    /// the count wraps, and only the share is compared.
    pub fn beat_phase(&self, wingbeat_rate: f32) -> f32 {
        let period = 1.0 / wingbeat_rate.max(0.5);
        (self.beats % 64) as f32 + (self.since_beat / period).min(1.0)
    }

    /// The time to contact of the top it closed on this step (s, #1877), or
    /// `None` with none ahead - always on its feet and landing, where it
    /// looks for none.
    pub fn contact(&self) -> Option<f32> {
        self.contact
    }

    /// Whether its wings have stalled.
    // Read by the agent's `status`, which is Unix-only, and the tests.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn stalled(&self) -> bool {
        self.stalled
    }

    /// Its heading, nose and bank (radians): what a pose reads.
    // Read by the agent's `status`, which is Unix-only, and the tests.
    #[cfg_attr(not(unix), allow(dead_code))]
    pub fn attitude(&self) -> (f32, f32, f32) {
        (self.heading, self.pitch, self.bank)
    }

    /// The chassis rotation its attitude makes: turned to its heading, its
    /// nose up by its pitch, its right wing down by its bank.
    pub fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.heading, self.pitch, -self.bank)
    }

    fn nose(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }

    fn level_nose(&self) -> Vec3 {
        Quat::from_rotation_y(self.heading) * Vec3::NEG_Z
    }

    /// Put it in `mode`, as a flight there would be, for a test elsewhere in
    /// the crate.
    #[cfg(any(test, feature = "test-kit"))]
    pub fn set_mode_for_tests(&mut self, mode: FlightMode) {
        self.enter(mode);
    }

    fn enter(&mut self, mode: FlightMode) {
        if self.mode != mode {
            self.mode = mode;
            self.in_mode = 0.0;
            self.lost = 0.0;
            self.mode_beats = 0;
            if matches!(mode, FlightMode::Land | FlightMode::Ground) {
                self.hangs_at = None;
            }
        }
    }

    /// Set down on its feet (#1861): a spawn, a recovery, a requested move or
    /// an arrival puts a flying body on the ground, as it does a rotorcraft.
    fn set_down(&mut self) {
        self.enter(FlightMode::Ground);
        self.pitch = 0.0;
        self.bank = 0.0;
        self.stalled = false;
    }

    fn recover(&mut self, rate: f32, dt: f32) {
        self.stamina = (self.stamina + rate * dt).min(1.0);
        if self.exhausted && self.stamina >= EXHAUSTED_UNTIL {
            self.exhausted = false;
        }
    }

    /// One beat, in a step of `dt` seconds: the push along its wings, for its
    /// stamina - or nothing, and exhausted, when it has too little left.
    ///
    /// **A full stamina holds `stamina_beats x flight_power` beats, the whole
    /// ones** (#1888): a beat is taken while what is left holds one, to a
    /// thousandth of a beat ([`STAMINA_SLACK`]), and nothing comes back while
    /// the body beats - so a held key empties a full stamina in that many of
    /// its wingbeat's periods. Compared exactly, the float left over after 23
    /// of a 24-beat stamina's beats fell a hair under a beat's cost, and a
    /// full-power flapper beat 23.
    ///
    /// **A beat that fell due inside this step carries the rest of the step
    /// to the next** (#1888): the clock is set back by one period rather than
    /// to nothing, so a held key beats at the record's own rate. Started
    /// afresh at each step a beat came in, a period that is not a whole
    /// number of fixed steps was rounded up to one - 64 / ceil(64 x period)
    /// beats a second, every rate from about 21.4 to 32 beating 21.33 and the
    /// 5 cm owl's 24.2 getting 88 % of its push. A beat that fell due before
    /// this step began - the first after a glide, a press before its period,
    /// the take-off's leap - starts its period afresh, so a pause owes no
    /// beats. **At most one beat a step**: a step owes two only when the
    /// period is shorter than the step, and a record beats at most
    /// [`crate::pds::FlightParams::FASTEST_WINGBEAT`] (32) a second against
    /// the game's 64 Hz step; on any longer step the push would come at once
    /// as two, which is not a wingbeat.
    fn beat(&mut self, wings: &Wings, velocity: Vec3, dt: f32) -> Vec3 {
        if !wings.can_flap {
            return velocity;
        }
        if self.stamina < wings.beat_cost * (1.0 - STAMINA_SLACK) {
            self.exhausted = true;
            return velocity;
        }
        self.stamina = (self.stamina - wings.beat_cost).max(0.0);
        let over = self.since_beat - wings.beat_period;
        self.since_beat = if (0.0..dt).contains(&over) { over } else { 0.0 };
        self.mode_beats += 1;
        self.beats = self.beats.wrapping_add(1);
        let up = self.rotation() * Vec3::Y;
        let push = (up * BEAT_UP + self.nose() * BEAT_FORWARD).normalize_or(Vec3::Y);
        velocity + push * wings.beat_speed * wings.power
    }

    /// The mode the keys fly it in, off the ground and not landing.
    fn cruising(&self, wings: &Wings, keys: FlightKeys) -> FlightMode {
        if keys.fold {
            FlightMode::Dive
        } else if keys.held && wings.can_flap && !self.exhausted {
            FlightMode::Flap
        } else {
            FlightMode::Glide
        }
    }

    /// One fixed step of `dt` seconds: the state it moves to, and the
    /// velocity it gives the body - `None` on its feet, where the walk moves
    /// it. Pure, so the model is unit-testable without the physics.
    pub(crate) fn stepped(
        mut self,
        wings: &Wings,
        keys: FlightKeys,
        now: Reading,
        dt: f32,
    ) -> (Self, Option<Vec3>) {
        self.since_beat = (self.since_beat + dt).min(1.0e3);
        self.in_mode += dt;
        self.contact = now.approach.map(|approach| approach.tau);
        let mut velocity = now.velocity;
        if self.mode != FlightMode::Ground && now.in_water {
            // Into the water it swims, as the walk swims it.
            self.set_down();
            return (self, None);
        }
        match self.mode {
            FlightMode::Ground => return self.on_its_feet(wings, keys, now, dt),
            FlightMode::Land => return self.landing(wings, keys, now, dt),
            _ => {}
        }

        // Down on a top: it lands - unless it is climbing away from it, the
        // flap key held, as a rotorcraft does not land with its climb key
        // held (`helicopter::RotorLift`).
        let climbing = keys.held && wings.can_flap && !self.exhausted;
        let leaving = self.mode == FlightMode::Takeoff && self.in_mode < TAKEOFF_S;
        if now.resting && !leaving && !climbing {
            self.enter(FlightMode::Land);
            self.stalled = false;
            return self.landing(wings, keys, now, dt);
        }
        if wings.hovers {
            return self.hovering(wings, keys, now, dt);
        }

        let speed = velocity.length();
        // The mode the keys and the ground ask for.
        match self.mode {
            FlightMode::Takeoff if self.in_mode >= TAKEOFF_S => {
                let next = self.cruising(wings, keys);
                self.enter(next);
            }
            FlightMode::Flare => {
                if keys.press && wings.can_flap && !self.exhausted {
                    // Round again.
                    self.enter(FlightMode::Flap);
                } else {
                    let close = now.approach.is_some_and(|a| a.tau <= FLARE_ABORT_TAU_S);
                    self.lost = if close { 0.0 } else { self.lost + dt };
                    if self.lost >= FLARE_LOST_S {
                        let next = self.cruising(wings, keys);
                        self.enter(next);
                    }
                }
            }
            FlightMode::Flap | FlightMode::Glide | FlightMode::Dive => {
                let flare = !keys.held && now.approach.is_some_and(|a| a.tau <= FLARE_TAU_S);
                let next = if flare {
                    FlightMode::Flare
                } else {
                    self.cruising(wings, keys)
                };
                self.enter(next);
            }
            _ => {}
        }
        let mode = self.mode;

        // The stall: never on the leap, nor in the flare, which is one.
        self.stalled = match mode {
            FlightMode::Takeoff | FlightMode::Flare => false,
            _ if self.stalled => speed < wings.stall * STALL_RECOVER,
            _ => speed < wings.stall,
        };

        // The attitude.
        let bank_to = match mode {
            FlightMode::Takeoff | FlightMode::Flap | FlightMode::Glide if !self.stalled => {
                f32::from(keys.bank) * wings.max_bank
            }
            _ => 0.0,
        };
        self.bank = toward(self.bank, bank_to, wings.roll_rate * dt);
        let (pitch_to, pitch_rate) = match mode {
            FlightMode::Flare if wings.rears => (0.0, 2.0 * wings.pitch_rate),
            FlightMode::Flare => (FLARE_PITCH, 2.0 * wings.pitch_rate),
            FlightMode::Dive => (DIVE_PITCH, wings.pitch_rate),
            _ if self.stalled => (STALL_PITCH, 1.5 * wings.pitch_rate),
            _ => {
                let hands_off = match mode {
                    FlightMode::Takeoff => TAKEOFF_PITCH,
                    // Beating, the nose rides over the glide's: the beats
                    // carry it up its path rather than down.
                    FlightMode::Flap => wings.trim_pitch(speed) + FLAP_CLIMB_PITCH,
                    _ => wings.trim_pitch(speed),
                };
                let to = match keys.pitch.signum() {
                    1 => PULL_PITCH,
                    -1 => (hands_off - PUSH_PITCH).max(PUSH_PITCH_MOST),
                    _ => hands_off,
                };
                (to, wings.pitch_rate)
            }
        };
        self.pitch = toward(self.pitch, pitch_to, pitch_rate * dt);
        if !matches!(mode, FlightMode::Dive | FlightMode::Flare) {
            // A coordinated turn: the bank's own rate, right wing down
            // turning right.
            let rate = now.gravity * self.bank.tan() / speed.max(wings.stall);
            self.heading = (self.heading - rate * dt).rem_euclid(std::f32::consts::TAU);
        }

        // The beats, and the stamina.
        match mode {
            FlightMode::Takeoff => {
                if wings.can_flap
                    && self.mode_beats < TAKEOFF_BEATS
                    && self.since_beat >= wings.beat_period
                {
                    velocity = self.beat(wings, velocity, dt);
                }
            }
            FlightMode::Flap => {
                let pressed = keys.press && self.since_beat >= PRESS_BEAT_SHARE * wings.beat_period;
                if pressed || self.since_beat >= wings.beat_period {
                    velocity = self.beat(wings, velocity, dt);
                }
            }
            _ => self.recover(wings.recovery, dt),
        }

        velocity = self.air(wings, mode, velocity, now, dt);
        (self, Some(velocity))
    }

    /// On its feet: stamina comes back, Space takes off, and a fall opens
    /// the wings. The walk moves it.
    fn on_its_feet(
        mut self,
        wings: &Wings,
        keys: FlightKeys,
        now: Reading,
        dt: f32,
    ) -> (Self, Option<Vec3>) {
        self.recover(wings.recovery * GROUND_RECOVERY, dt);
        let mut velocity = now.velocity;
        if keys.press && now.on_ground {
            self.heading = now.facing;
            // **A lying body's nose eases up** (#1877): turned about its
            // middle, a capsule lying along the body dips its tail as its nose
            // rises, and set to the take-off's 20 degrees at once a bat's tail
            // went into the ground it leapt from, which pushed it out. Eased at
            // its pitch rate, the leap has carried it clear first. An upright
            // capsule turned about its middle never dips: set at once, but under a
            // person, whom a frame would turn by those 20 degrees as they crouch.
            self.pitch = if wings.eases { 0.0 } else { TAKEOFF_PITCH };
            self.bank = 0.0;
            self.enter(FlightMode::Takeoff);
            if wings.hovers {
                self.pitch = 0.0;
                return (self, Some(velocity + Self::hops(wings)));
            }
            let leap = wings.takeoff * if wings.can_flap { 1.0 } else { GLIDER_LEAP };
            velocity += (self.level_nose() * LEAP_FORWARD + Vec3::Y * LEAP_UP) * leap;
            velocity = self.beat(wings, velocity, dt);
            return (self, Some(velocity));
        }
        let footing = now.on_ground || now.resting;
        self.lost = if footing || velocity.y > -OPEN_FALLING_M_S {
            0.0
        } else {
            self.lost + dt
        };
        if !footing && (keys.press || self.lost >= OPEN_AFTER_S) {
            // Off a ledge, or Space in the air: the wings open.
            self.heading = now.facing;
            if wings.hovers {
                self.pitch = 0.0;
                self.bank = 0.0;
                self.enter(FlightMode::Flap);
                return (self, Some(velocity));
            }
            self.pitch = wings.trim_pitch(velocity.length());
            self.bank = 0.0;
            let next = if keys.press && wings.can_flap && !self.exhausted {
                FlightMode::Flap
            } else {
                FlightMode::Glide
            };
            self.enter(next);
            if next == FlightMode::Flap {
                velocity = self.beat(wings, velocity, dt);
            }
            return (self, Some(velocity));
        }
        (self, None)
    }

    /// Down on a top, settling: its speed over the ground and its attitude
    /// taken away, then on its feet. A body that drops off again flies.
    fn landing(
        mut self,
        wings: &Wings,
        keys: FlightKeys,
        now: Reading,
        dt: f32,
    ) -> (Self, Option<Vec3>) {
        self.recover(wings.recovery * GROUND_RECOVERY, dt);
        if wings.eases {
            // **A lying body is righted over the whole landing** (#1877, the
            // W6 end review): at three times its pitch rate a bat or a glider
            // turned about 8.5 degrees a frame at 60 Hz, which a body lying
            // along the chassis shows as about 100 mm a frame at its ends, and
            // at its pitch rate alone it would still hold most of its
            // touch-down tilt when `set_down` zeroes it. Shared evenly over
            // what is left of `LAND_S`, the tilt is gone as it is set down.
            let left = (LAND_S - self.in_mode).max(dt);
            self.pitch = toward(self.pitch, 0.0, self.pitch.abs() * dt / left);
            self.bank = toward(self.bank, 0.0, self.bank.abs() * dt / left);
        } else {
            let level = 3.0 * wings.pitch_rate.max(wings.roll_rate) * dt;
            self.pitch = toward(self.pitch, 0.0, level);
            self.bank = toward(self.bank, 0.0, level);
        }
        let mut velocity = now.velocity;
        let keep = (-LAND_BRAKE * dt).exp();
        velocity.x *= keep;
        velocity.z *= keep;
        let footing = now.on_ground || now.resting;
        self.lost = if footing { 0.0 } else { self.lost + dt };
        if self.lost >= OPEN_AFTER_S && velocity.y < -OPEN_FALLING_M_S {
            let next = self.cruising(wings, keys);
            self.enter(next);
        } else if self.in_mode >= LAND_S {
            self.set_down();
        }
        (self, Some(velocity))
    }

    /// The air's part of a step: lift that turns the path toward where the
    /// body is flying and holds it up, no more than its speed allows, and the
    /// polar's drag. Gravity is the physics'.
    fn air(&self, wings: &Wings, mode: FlightMode, velocity: Vec3, now: Reading, dt: f32) -> Vec3 {
        let g = now.gravity;
        let speed = velocity.length();
        let along = if speed > 0.1 {
            velocity / speed
        } else {
            self.nose()
        };
        // Where the path is drawn: the nose - or, in the flare, the point it
        // lands on, while the nose rises over it.
        let aim = match (mode, now.approach) {
            (FlightMode::Flare, Some(approach)) => {
                let feet = now.position - Vec3::Y * wings.feet;
                (approach.point - feet).normalize_or(along)
            }
            (FlightMode::Flare, None) => along.with_y(0.0).normalize_or(along),
            _ => self.nose(),
        };
        let share = match mode {
            FlightMode::Dive => FOLDED_LIFT,
            FlightMode::Flare => FLARE_LIFT,
            _ => 1.0,
        };
        let most = share * (speed / wings.stall).powi(2) * g;
        let weight = Vec3::NEG_Y * g;
        let held_up = -(weight - along * weight.dot(along));
        let turned = (aim - along * aim.dot(along)) * PATH_GAIN * speed;
        let lift = (held_up + turned).clamp_length_max(most);
        // The polar: least at the trim speed, half from the speed and half
        // from what the lift costs.
        let load = lift.length() / g.max(1e-3);
        let fast = (speed / wings.trim).powi(2);
        let slow = (wings.trim / speed.max(0.5 * wings.stall)).powi(2);
        let polar = g / (2.0 * wings.glide_ratio);
        let drag = match mode {
            FlightMode::Dive => polar * FOLDED_DRAG * fast,
            FlightMode::Flare => polar * FLARE_DRAG * (fast + load * load * slow),
            _ => polar * (fast + load * load * slow),
        };
        // Drag slows the body; it never turns it round.
        let drag = drag.min(speed / dt.max(1e-4));
        velocity + (lift - along * drag) * dt
    }
}

/// Set a flying body down (#1861): whatever it was doing, a body put on the
/// ground - by a spawn, a recovery, a requested move or an arrival - is on
/// its feet. A body of any other preset carries no [`Flight`] and is left as
/// it is.
pub(crate) fn set_down(flight: Option<Mut<Flight>>) {
    if let Some(mut flight) = flight
        && flight.mode != FlightMode::Ground
    {
        flight.set_down();
    }
}

/// Read the keys into the body's [`FlightKeys`] - the one flight system the
/// owner's typing stands down (#821). Space's press is the jump latch's
/// (`humanoid::JumpQueued`, #852), so a tap is seen by exactly one step.
pub(super) fn read_flight_keys(
    live: Res<LiveAvatarRecord>,
    keyboard: Res<ButtonInput<KeyCode>>,
    jump_queued: Res<JumpQueued>,
    mut query: Query<&mut FlightKeys, (With<LocalPlayer>, With<HumanoidPreset>)>,
) {
    let LocomotionConfig::Humanoid(p) = &live.0.locomotion else {
        return;
    };
    if !p.flies() {
        return;
    }
    let Ok(mut keys) = query.single_mut() else {
        return;
    };
    let held = |keys: &[KeyCode]| keys.iter().any(|key| keyboard.pressed(*key));
    let axis = |plus: bool, minus: bool| i8::from(plus) - i8::from(minus);
    let next = FlightKeys {
        press: jump_queued.0,
        held: keyboard.pressed(KeyCode::Space),
        pitch: axis(
            held(&[KeyCode::KeyS, KeyCode::ArrowDown]),
            held(&[KeyCode::KeyW, KeyCode::ArrowUp]),
        ),
        bank: axis(
            held(&[KeyCode::KeyD, KeyCode::ArrowRight]),
            held(&[KeyCode::KeyA, KeyCode::ArrowLeft]),
        ),
        fold: held(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
    };
    // Guarded: a `&mut` through a query stamps a change tick even when the
    // value is the same.
    if *keys != next {
        *keys = next;
    }
}

/// The local body's flight, every fixed step (#1861): its mode, its attitude
/// written onto the chassis, and the velocity the air gives it - see the
/// module docs. On its feet it only watches for a take-off or a fall; the
/// walk moves it.
///
/// Ungated on the owner's typing (#821), its keys spent all the same;
/// parked during the editor's freeze (#814). During travel no key counts.
/// The chassis a flight steps: what it reads and what it writes.
type FlyingBody<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Position,
        &'static mut Rotation,
        &'static mut LinearVelocity,
        &'static mut Flight,
        &'static mut FlightKeys,
    ),
    (
        With<LocalPlayer>,
        With<HumanoidPreset>,
        Without<VisualsEditFreeze>,
    ),
>;

#[allow(clippy::too_many_arguments)]
pub(super) fn fly_on_foot(
    live: Res<LiveAvatarRecord>,
    time: Res<Time>,
    water_surfaces: Res<WaterSurfaces>,
    contacts: Option<Res<ContactGraph>>,
    sensors: Query<Entity, With<Sensor>>,
    gravity: Option<Res<Gravity>>,
    traveling: Option<Res<TravelingTo>>,
    bodies: Query<(&ChildOf, &bevy_symbios_avatar::AvatarBody), With<super::rigged::RiggedRoot>>,
    // The world's colliders, then the body: the casts read every collider's
    // rotation, which the flight writes on its own.
    mut world: ParamSet<(SpatialQuery, FlyingBody)>,
) {
    let LocomotionConfig::Humanoid(p) = &live.0.locomotion else {
        return;
    };
    let (body, at, rotated, moving, flight, held) = {
        let mut bodies = world.p1();
        let Ok((body, position, rotation, velocity, flight, mut keys)) = bodies.single_mut() else {
            return;
        };
        // Spent: a step the reader stood down on is a step with none.
        let held = std::mem::take(&mut *keys.bypass_change_detection());
        (body, position.0, rotation.0, velocity.0, *flight, held)
    };
    let keys_now = if traveling.is_some() {
        FlightKeys::default()
    } else {
        held
    };
    let Some(params) = p.flight.as_ref() else {
        // The record stopped flying: on its feet, standing up.
        if flight.mode != FlightMode::Ground {
            let mut grounded = flight;
            grounded.set_down();
            let mut bodies = world.p1();
            if let Ok((_, _, mut rotation, _, mut flying, _)) = bodies.single_mut() {
                *flying = grounded;
                rotation.0 = Quat::from_rotation_y(grounded.heading);
            }
        }
        return;
    };
    let flier = crate::pds::avatar::locomotion::worn_flier(&live.0);
    let wings = Wings::of(params, p).worn(flier, p);
    let pull = gravity
        .as_deref()
        .map_or(Gravity::default().0, |gravity| gravity.0);
    let filter = super::ground_ray_filter(body, sensors.iter());
    let (on_ground, near_top, approach) = {
        let spatial = world.p0();
        let on_ground =
            super::humanoid::feet_on_the_ground(&spatial, at, p.total_height(), &filter);
        let near_top = top_under(&spatial, at, &wings, &filter);
        let approach = (flight.mode.airborne() && flight.mode != FlightMode::Land)
            .then(|| approach(&spatial, at, moving, &wings, &filter))
            .flatten();
        (on_ground, near_top, approach)
    };
    let touching = contacts
        .as_deref()
        .is_some_and(|contacts| super::resting_on(contacts, &sensors, body, LAND_NORMAL_Y));
    let rig = bodies
        .iter()
        .find(|(child_of, _)| child_of.parent() == body)
        .map(|(_, drawn)| &drawn.avatar.rig);
    let column = WaterColumn::of(p).floating(rig);
    let water = |was| {
        let over = Vec2::new(at.x, at.z);
        water_state(was, at.y, over, column, &water_surfaces)
    };
    // **A bird comes down on the water and not into it** (engine #587): it flies
    // until the water would carry it, flares for it as it does for a top, and
    // leaves it as it leaves the ground, from wherever it floats. In the water it
    // is not falling, however fast it came down: its wings stay shut.
    let grounded = flight.mode == FlightMode::Ground;
    let (in_water, afloat, carried) = if column.floats.is_some() {
        let swims = |state| matches!(state, WaterState::Swimming { .. });
        let afloat = matches!(water(true), WaterState::Swimming { depth }
            if column.dived(depth + column.drop) == 0.0);
        // Not as it leaves it, which starts from where it floats.
        let in_water = moving.y <= 0.0 && swims(water(false));
        (in_water, grounded && afloat, grounded && swims(water(true)))
    } else {
        (water(false) != WaterState::Dry, false, false)
    };
    let approach = approach
        .into_iter()
        .chain(
            (flight.mode.airborne() && flight.mode != FlightMode::Land)
                .then(|| approach_water(at, moving, column, &water_surfaces))
                .flatten(),
        )
        .min_by(|a, b| a.tau.total_cmp(&b.tau));
    let now = Reading {
        position: at,
        velocity: moving,
        facing: heading_of(rotated),
        // On a hill the ground is further under its middle than the probe
        // reaches (#2036).
        on_ground: on_ground || afloat || (grounded && touching),
        resting: touching || near_top || carried,
        approach,
        in_water,
        gravity: -pull.y,
    };
    let was = flight.mode;
    let (next, new_velocity) = flight.stepped(&wings, keys_now, now, time.delta_secs());
    // The attitude is the flight's while it is off its feet, and stood
    // upright the step it is back on them; the walk turns it from there.
    let turned = if next.mode.airborne() {
        Some(next.rotation())
    } else if was.airborne() {
        Some(Quat::from_rotation_y(next.heading))
    } else {
        None
    }
    // The physics' own rotation, which it writes back to the transform
    // after its step, as a respawn's set-down writes it.
    .filter(|turned| !turned.abs_diff_eq(rotated, 1e-6));
    let clear = turned
        .map(|turned| turned_clear(&world.p0(), at, turned, p, &filter))
        .filter(|clear| *clear != Vec3::ZERO);
    let mut bodies = world.p1();
    let Ok((_, mut position, mut rotation, mut velocity, mut flying, _)) = bodies.single_mut()
    else {
        return;
    };
    // Each written only when it changes: a `&mut` through a query stamps a
    // change tick even when the value is the same.
    if *flying != next {
        *flying = next;
    }
    if let Some(v) = new_velocity
        && v != velocity.0
        && v.is_finite()
    {
        velocity.0 = v;
    }
    if let Some(turned) = turned {
        rotation.0 = turned;
    }
    if let Some(clear) = clear {
        position.0 += clear;
    }
}

/// How much of its capsule's radius a body is turned with: with all of it, one
/// lying flat on a slope would meet the slope it lies on.
const TURNS_WITHIN: f32 = 0.9;

/// How far a body at `at` has to move for its capsule to turn to `turned` without
/// an end of it going into the ground.
///
/// The flight turns a body about its middle, whatever is beside it, and an end of
/// a long capsule can swing into a hill faster than the physics push it out: a
/// flamingo down along a slope of 35 degrees was stood up in seven steps, its feet
/// ahead into the hill, and a crane sliding down a cliff opened its wings with its
/// feet in it. An end whose core is under the terrain's surface meets it no more,
/// and that flamingo fell out of the world. So the body moves as far as the end is
/// short of room, away from what is in its way: it stands up on its feet instead of
/// about its middle.
fn turned_clear(
    spatial: &SpatialQuery,
    at: Vec3,
    turned: Quat,
    body: &HumanoidParams,
    filter: &SpatialQueryFilter,
) -> Vec3 {
    let along = turned * if body.is_lying() { Vec3::Z } else { Vec3::Y };
    let half = body.capsule_length.0 * 0.5;
    let core = Collider::sphere(body.capsule_radius.0 * TURNS_WITHIN);
    let config = ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(half)
    };
    let short = |way: Vec3| {
        Dir3::new(way)
            .ok()
            .and_then(|way| spatial.cast_shape(&core, at, Quat::IDENTITY, way, &config, filter))
            .map_or(0.0, |hit| half - hit.distance)
    };
    along * (short(-along) - short(along))
}

/// Whether a top stands within [`NEAR_TOP_M`] under the feet of a body at
/// `at`: a rotorcraft's near-ground reading, with the normal a landing takes.
fn top_under(spatial: &SpatialQuery, at: Vec3, wings: &Wings, filter: &SpatialQueryFilter) -> bool {
    let radius = 0.05;
    let origin = at - Vec3::Y * (wings.feet - radius - 0.02);
    let config = ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(NEAR_TOP_M + 0.02)
    };
    spatial
        .cast_shape(
            &Collider::sphere(radius),
            origin,
            Quat::IDENTITY,
            Dir3::NEG_Y,
            &config,
            filter,
        )
        .is_some_and(|hit| hit.normal1.y >= LAND_NORMAL_Y)
}

/// Where a bird at `at` moving at `velocity` comes down on the water, if it does
/// within [`LOOK_AHEAD_S`]: as it would float there, its feet under the surface.
fn approach_water(
    at: Vec3,
    velocity: Vec3,
    column: WaterColumn,
    water: &WaterSurfaces,
) -> Option<Approach> {
    let line = column.floats?;
    if velocity.y >= 0.0 || velocity.length() < 0.5 {
        return None;
    }
    let feet = at - Vec3::Y * column.drop;
    let (_, level) = water.surface_at(feet)?;
    let tau = (feet.y + line - level) / -velocity.y;
    let point = feet + velocity * tau;
    // Over water still where it comes down.
    ((0.0..=LOOK_AHEAD_S).contains(&tau) && water.surface_at(point).is_some())
        .then_some(Approach { tau, point })
}

/// The top a body at `at` moving at `velocity` closes on, within its capture
/// radius of its path and [`LOOK_AHEAD_S`] of flight: a sphere of the capture
/// radius cast from its feet along its path, which a top's surface stops.
fn approach(
    spatial: &SpatialQuery,
    at: Vec3,
    velocity: Vec3,
    wings: &Wings,
    filter: &SpatialQueryFilter,
) -> Option<Approach> {
    let speed = velocity.length();
    let along = Dir3::new(velocity).ok()?;
    if velocity.y >= 0.0 || speed < 0.5 {
        return None;
    }
    // The sphere's bottom at the feet.
    let origin = at - Vec3::Y * (wings.feet - wings.capture);
    let config = ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(speed * LOOK_AHEAD_S)
    };
    let hit = spatial.cast_shape(
        &Collider::sphere(wings.capture),
        origin,
        Quat::IDENTITY,
        along,
        &config,
        filter,
    )?;
    // Where it touches, moved in over the top by the body's own radius: a
    // sphere passing an edge touches the edge, and a body set down on the
    // edge would stand half off it. From the sphere's middle the touch lies
    // toward the top's inside; under it, it moves nothing.
    let middle = origin + along * hit.distance;
    let inward = (hit.point1 - middle).with_y(0.0).normalize_or_zero();
    (hit.normal1.y >= LAND_NORMAL_Y).then(|| Approach {
        tau: hit.distance / speed,
        point: hit.point1 + inward * wings.radius,
    })
}
