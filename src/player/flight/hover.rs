//! An insect in the air (#2151). It does not ride the air as a bird does: its wings
//! bear it wherever it is, so with no key it hangs where it is, and it never stalls.
//!
//! * **W / S** fly it forward, at its trim speed, and slowly backward.
//! * **A / D** turn it, on the spot as well as on its way.
//! * **Space** climbs, beat by beat out of its stamina, which comes back while it
//!   only hangs or flies level.
//! * **Shift** lets it sink, and a top under it is where it lands.
//!
//! Its body stays level: the engine tips it to its way by itself.

use bevy::prelude::*;

use super::{
    FLARE_TAU_S, Flight, FlightKeys, FlightMode, LEAP_UP, Reading, TAKEOFF_S, Wings, toward,
};

/// How fast it climbs, sinks and backs away, as shares of its trim speed.
const CLIMBS: f32 = 0.55;
const SINKS: f32 = 0.70;
const BACKS: f32 = 0.40;
/// How fast it still sinks just over what it lands on, as such a share.
const SETTLES: f32 = 0.35;
/// How soon it is back at the height it was left at (1/s), and how slow it has to be
/// up and down to be left there (m/s).
const RETURNS: f32 = 2.0;
const CALM: f32 = 0.25;
/// How soon it goes as it is asked to (1/s).
const HEEDS: f32 = 3.5;
/// How fast it turns (radians a second).
const TURNS: f32 = 2.4;
/// How far it leans into a turn at its trim speed (radians).
const LEANS: f32 = 0.35;

impl Flight {
    /// The leap of one that hovers: straight up, its wings do the rest.
    pub(super) fn hops(wings: &Wings) -> Vec3 {
        Vec3::Y * wings.takeoff * LEAP_UP
    }

    /// One fixed step in the air of a body that hovers ([`Wings::hovers`]), not
    /// landing.
    pub(super) fn hovering(
        mut self,
        wings: &Wings,
        keys: FlightKeys,
        now: Reading,
        dt: f32,
    ) -> (Self, Option<Vec3>) {
        let leaving = self.mode == FlightMode::Takeoff && self.in_mode < TAKEOFF_S;
        let climbs = leaving || keys.held && !self.exhausted;
        let sinks = keys.fold && !climbs;
        let lands = !climbs && now.approach.is_some_and(|own| own.tau <= FLARE_TAU_S);
        self.enter(match () {
            () if leaving => FlightMode::Takeoff,
            () if lands => FlightMode::Flare,
            // One that can sail does, and any other goes on beating.
            () if sinks => FlightMode::Glide,
            () => FlightMode::Flap,
        });
        self.stalled = false;

        // Its wings beat as long as it is up: only a climb tires them.
        self.wingbeat(wings, dt, climbs);
        if !climbs {
            self.recover(wings.recovery, dt);
        }

        let ahead = match keys.pitch.signum() {
            -1 => wings.trim,
            1 => -BACKS * wings.trim,
            _ => 0.0,
        };
        let rises = match () {
            () if climbs => CLIMBS * wings.trim,
            () if lands && sinks => -SETTLES * wings.trim,
            () if sinks => -SINKS * wings.trim,
            () => self.back_up(now),
        };
        if climbs || sinks {
            self.hangs_at = None;
        }
        let turns = f32::from(keys.bank);
        self.heading = (self.heading - turns * TURNS * dt).rem_euclid(std::f32::consts::TAU);
        let goes = now.velocity.dot(self.level_nose()) / wings.trim;
        let leans = turns * LEANS * goes.clamp(0.0, 1.0);
        self.bank = toward(self.bank, leans, wings.roll_rate * dt);
        self.pitch = toward(self.pitch, 0.0, wings.pitch_rate * dt);

        let to = self.level_nose() * ahead + Vec3::Y * rises;
        let velocity = to + (now.velocity - to) * (-HEEDS * dt).exp();
        // What the physics takes off it again in this step.
        (self, Some(velocity + Vec3::Y * now.gravity * dt))
    }

    /// How fast it rises (m/s) to hang where it was left, or where it has come to a
    /// stop.
    fn back_up(&mut self, now: Reading) -> f32 {
        let high = now.position.y;
        if self.hangs_at.is_none() && now.velocity.y.abs() < CALM {
            self.hangs_at = Some(high);
        }
        self.hangs_at.map_or(0.0, |left| (left - high) * RETURNS)
    }

    /// The beat's clock of one that hovers: every beat counts, for the pose, and one
    /// that carries it up costs.
    fn wingbeat(&mut self, wings: &Wings, dt: f32, climbs: bool) {
        if self.since_beat < wings.beat_period {
            return;
        }
        let over = self.since_beat - wings.beat_period;
        self.since_beat = if over < dt { over } else { 0.0 };
        self.beats = self.beats.wrapping_add(1);
        self.mode_beats += 1;
        if climbs {
            self.stamina = (self.stamina - wings.beat_cost).max(0.0);
            self.exhausted |= self.stamina < wings.beat_cost;
        }
    }
}
