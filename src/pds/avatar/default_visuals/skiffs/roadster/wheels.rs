//! The roadster's wheels: pressed discs, spoked wheels on balloon tyres, or
//! wire wheels, picked by [`RoadsterWheels`].
//!
//! A tyre is a torus - a true ring, so one looks through a wire wheel at what
//! is behind it - squashed to the width its style has. What turns inside it
//! is one drawing ([`machine_loads::web`]). The two share one mesh each
//! between the four corners of the car.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};

use crate::pds::generator::Generator;
use crate::pds::types::Fp3;
use crate::seeded_defaults::{OrnatenessTier, RoadsterWheels};

use super::super::super::common::prim;
use super::super::super::craftwork::machine_loads::{self, Web};
use super::super::super::craftwork::{Work, fp4};
use super::Fit;

/// How large a wheel's parts are: a style, solved for an outer radius.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wheel {
    /// The outer radius.
    pub(super) r: f32,
    /// The tyre's inner radius, and half its width.
    pub(super) lip: f32,
    pub(super) half: f32,
    web: Web,
}

impl Wheel {
    /// The wheel of a style, `r` across half.
    pub(super) fn new(rolls: RoadsterWheels, r: f32) -> Self {
        let (lip, half, web) = match rolls {
            RoadsterWheels::Disc => (0.683, 0.193, Web::Disc),
            RoadsterWheels::Wire => (0.700, 0.180, Web::Wire),
            RoadsterWheels::Balloon => (0.600, 0.270, Web::Spoked),
        };
        Self {
            r,
            lip: lip * r,
            half: half * r,
            web,
        }
    }

    /// The outer radius over the blueprint's. The plan carries the result
    /// ([`super::plan_of`]), so the axle line follows it: a balloon tyre is a
    /// different outer radius, on every Heavy machine.
    pub(super) fn radius_factor(rolls: RoadsterWheels) -> f32 {
        match rolls {
            RoadsterWheels::Balloon => 1.06,
            _ => 1.0,
        }
    }

    /// The tube of its tyre and the ring that tube is bent round.
    pub(super) fn tube(&self) -> [f32; 2] {
        [(self.r - self.lip) / 2.0, (self.r + self.lip) / 2.0]
    }

    /// The tyre about the origin, its axis turned from Z by `turn`.
    pub(super) fn tyre(&self, f: &Fit, at: Vec3, turn: Quat) -> Generator {
        let [tube, ring] = self.tube();
        let mut tyre = prim(
            machine_loads::ring(tube, ring, f.c.rubber.clone()),
            at.to_array(),
            fp4(turn * Quat::from_rotation_x(FRAC_PI_2)),
        );
        tyre.transform.scale = Fp3([1.0, self.half / tube, 1.0]);
        tyre
    }

    /// What turns inside the tyre, its outer face to +Z - with a white band
    /// on the tyre of a car that is dressed for it.
    pub(super) fn inside(&self, f: &Fit) -> Work {
        let wires = if f.ornateness == OrnatenessTier::Plain {
            8
        } else {
            10
        };
        let mut w = machine_loads::web(
            self.web,
            // A lit theme's disc keeps its colour and a quarter of its light: four
            // whole wheels aglow are all one sees at dusk.
            [machine_loads::dimmed(f.p.disc, 0.25), f.p.bright],
            [self.lip, self.half],
            wires,
        );
        if f.ornateness >= OrnatenessTier::Adorned {
            let [tube, ring] = self.tube();
            let band = machine_loads::whitewall(ring - tube * 0.10, tube * 0.62, self.half);
            w.put(&band, Vec3::ZERO, Quat::IDENTITY);
        }
        w
    }
}

/// The turn that shows a wheel's outer face to `side`.
pub(super) fn outboard(side: f32) -> Quat {
    Quat::from_rotation_y(side * FRAC_PI_2)
}

/// Draw the road wheels on every anchor the plan publishes, each rolling and
/// the front pair steering (#1604).
pub(super) fn build(kids: &mut Vec<Generator>, f: &Fit) {
    let plan = f.plan;
    let wheel = Wheel::new(f.rolls, plan.wheel_r);
    let inside = [
        wheel.inside(f),
        machine_loads::brake([wheel.lip, wheel.half]),
    ];
    for anchor in plan.wheel_anchors() {
        let turn = outboard(anchor[0].signum());
        let mut parts = vec![wheel.tyre(f, Vec3::from(anchor), turn)];
        parts.extend(machine_loads::mounted(&inside, Vec3::from(anchor), turn));
        kids.push(super::super::road_wheel(
            anchor,
            plan.wheel_r,
            plan.steers(anchor),
            parts,
            &f.c.machinery,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every style's tyre reaches exactly the radius the plan carries and no
    /// further - so with the axle one plan radius over the ground, the drawn
    /// tyre stands ON the ground whatever the car rolls on (#1367).
    #[test]
    fn every_tyre_is_exactly_the_plans_radius() {
        for rolls in RoadsterWheels::ALL {
            for r in [0.2f32, 0.34, 0.45] {
                let wheel = Wheel::new(rolls, r);
                let [tube, ring] = wheel.tube();
                assert!(
                    (tube + ring - r).abs() < 1e-6 && (ring - tube - wheel.lip).abs() < 1e-6,
                    "{rolls:?}: a tyre of {tube} round {ring} on a {r} wheel"
                );
            }
        }
    }
}
