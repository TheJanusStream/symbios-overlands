//! [`SoundCarry`] sanitiser: both numbers held to what the player can do,
//! and rounded onto the wire's grid as a peer reads them back.

use super::Sanitize;
use super::common::clamp_finite;
use super::limits;
use crate::pds::sound::{DEFAULT_REACH_M, SoundCarry, SoundRest};
use crate::pds::types::Fp;

fn bounded(v: Fp, lo: f32, hi: f32, default: f32) -> Fp {
    Fp(clamp_finite(v.0, lo, hi, default)).on_wire()
}

impl Sanitize for SoundCarry {
    fn sanitize(&mut self) {
        self.reach = bounded(
            self.reach,
            limits::MIN_SOUND_REACH_M,
            limits::MAX_SOUND_REACH_M,
            DEFAULT_REACH_M,
        );
        if let Some(rest) = self.rest.as_mut() {
            rest.sanitize();
            // No silence at all is a sound that plays over and over.
            if rest.most.0 <= 0.0 {
                self.rest = None;
            }
        }
    }
}

impl Sanitize for SoundRest {
    fn sanitize(&mut self) {
        self.least = bounded(self.least, 0.0, limits::MAX_SOUND_REST_SECS, 0.0);
        // Never under the least: the draw is between the two.
        self.most = bounded(
            self.most,
            self.least.0,
            limits::MAX_SOUND_REST_SECS,
            self.least.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_carry_is_held_to_its_bounds_and_settles_at_once() {
        for (reach, least, most, want) in [
            (30.0, 120.0, 240.0, (30.0, Some((120.0, 240.0)))),
            (0.0, 9.0, 3.0, (limits::MIN_SOUND_REACH_M, Some((9.0, 9.0)))),
            (
                1e9,
                -4.0,
                1e9,
                (
                    limits::MAX_SOUND_REACH_M,
                    Some((0.0, limits::MAX_SOUND_REST_SECS)),
                ),
            ),
            (f32::NAN, f32::NAN, f32::NAN, (DEFAULT_REACH_M, None)),
            (11.0, 0.0, 0.0, (11.0, None)),
        ] {
            let mut carry = SoundCarry::reaching(reach).resting(least, most);
            carry.sanitize();
            let rest = carry.rest.map(|rest| (rest.least.0, rest.most.0));
            assert_eq!((carry.reach.0, rest), want);
            let once = carry.clone();
            carry.sanitize();
            assert_eq!(carry, once, "a second pass moves nothing");
        }
    }
}
