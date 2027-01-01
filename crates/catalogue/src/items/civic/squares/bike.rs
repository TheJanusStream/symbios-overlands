//! What the square's bicycles are drawn of ([`super::bicycle`],
//! [`super::bicycles`]): one machine in one drawing, forward along +X on
//! wheels that stand on y = 0, its chain on the +Z side. Only the tyres, which
//! are round all ways, and the saddle are parts of their own.

use std::f32::consts::PI;

use crate::items::util::{cushion, hoop, quat_z, upright};
use crate::making::wrought::{P, Wrought, arc};
use crate::pds::Generator;

use super::super::coats::Coat;

/// A tyre's radius to the middle of its rubber, and half its thickness.
const TYRE: [f32; 2] = [0.325, 0.020];
/// The front hub; the rear one is as far behind.
pub(super) const HUB: P = [0.530, TYRE[0] + TYRE[1]];
/// Where the frame's tubes meet.
const SEAT: P = [-0.235, 0.700];
const HEAD: P = [0.330, 0.810];
const CROWN: P = [0.372, 0.680];
const CRANK: P = [-0.060, 0.290];
/// Where the stem holds the bars.
pub(super) const STEM: P = [0.288, 0.965];

/// Leather, for saddles and grips.
pub(super) const LEATHER: Coat = Coat::Paint([0.230, 0.095, 0.040]);

/// One of the city's bicycles.
#[derive(Clone, Copy)]
pub(super) struct Bike {
    pub paint: Coat,
    /// A frame one steps through, or one with a bar to swing a leg over.
    pub step: bool,
    /// Whether it still has its front wheel.
    pub front: bool,
    /// Drawn for one that is looked at alone; in a row the thin tubes are
    /// square and the wheels have fewer spokes.
    pub fine: bool,
}

impl Bike {
    /// All of it but its tyres and its saddle.
    pub fn drawn(&self) -> Wrought<Coat> {
        let mut bike = Wrought::new();
        self.frame(&mut bike);
        self.fittings(&mut bike);
        let wheel = self.wheel();
        bike.set(&wheel, [-HUB[0], HUB[1], 0.0], quat_z(0.0));
        if self.front {
            bike.set(&wheel, [HUB[0], HUB[1], 0.0], quat_z(0.2));
        }
        bike
    }

    /// The tyres and the saddle.
    pub fn round(&self) -> Vec<Generator> {
        let pad = |half: [f32; 3], at: [f32; 3]| cushion(half, [0.8, 0.9], [6, 10], at, LEATHER);
        let mut parts = if self.fine {
            vec![
                pad([0.088, 0.038, 0.092], [-0.375, 0.905, 0.0]),
                pad([0.135, 0.030, 0.034], [-0.275, 0.908, 0.0]),
            ]
        } else {
            vec![pad([0.095, 0.038, 0.088], [-0.370, 0.905, 0.0])]
        };
        let ends: &[f32] = if self.front { &[-1.0, 1.0] } else { &[-1.0] };
        for end in ends {
            let mut tyre = hoop(
                TYRE,
                if self.fine { [5, 22] } else { [4, 18] },
                [end * HUB[0], HUB[1], 0.0],
                Coat::Dark,
            );
            tyre.transform.rotation = upright();
            parts.push(tyre);
        }
        parts
    }

    /// A tube too thin for its roundness to be missed in a row.
    fn thin(&self, bike: &mut Wrought<Coat>, coat: Coat, [a, b]: [[f32; 3]; 2], radius: f32) {
        if self.fine {
            bike.rod(coat, a, b, radius, 0.0);
        } else {
            bike.bar(coat, a, b, radius * 1.75);
        }
    }

    fn frame(&self, bike: &mut Wrought<Coat>) {
        let paint = self.paint;
        let mut tube = |a: P, b: P, radius: f32| {
            bike.rod(paint, [a[0], a[1], 0.0], [b[0], b[1], 0.0], radius, 0.0);
        };
        tube(CRANK, [SEAT[0] - 0.008, SEAT[1] + 0.022], 0.016);
        tube(
            [CROWN[0] + 0.004, CROWN[1] - 0.016],
            [STEM[0] + 0.020, STEM[1] - 0.060],
            0.019,
        );
        if self.step {
            // Two tubes side by side, low enough to step over.
            tube([-0.150, 0.500], [HEAD[0] + 0.012, HEAD[1] - 0.030], 0.014);
            tube(CRANK, [CROWN[0] - 0.004, CROWN[1] + 0.010], 0.016);
        } else {
            tube([SEAT[0] + 0.004, SEAT[1] - 0.010], HEAD, 0.015);
            tube(CRANK, [CROWN[0] - 0.004, CROWN[1] + 0.010], 0.017);
        }
        for side in [-1.0_f32, 1.0] {
            let rear = [-HUB[0], HUB[1], side * 0.050];
            self.thin(bike, paint, [[SEAT[0], SEAT[1], side * 0.014], rear], 0.009);
            self.thin(
                bike,
                paint,
                [[CRANK[0], CRANK[1], side * 0.020], rear],
                0.010,
            );
            bike.rod(
                paint,
                [CROWN[0], CROWN[1], side * 0.030],
                [HUB[0], HUB[1], side * 0.045],
                0.013,
                0.3,
            );
        }
        // The guards over the wheels, and the one over the chain.
        let rear = arc([-HUB[0], HUB[1]], 0.366, [0.45, PI + 0.15], 8);
        bike.strap(paint, &rear, [0.008; 2], 0.056, 0.0);
        if self.front {
            let front = arc(HUB, 0.366, [0.50, PI + 0.35], 8);
            bike.strap(paint, &front, [0.008; 2], 0.056, 0.0);
        }
        bike.strap(
            paint,
            &[[-HUB[0] - 0.050, HUB[1] + 0.004], [0.050, CRANK[1] - 0.004]],
            [0.085, 0.085],
            0.014,
            0.062,
        );
    }

    fn fittings(&self, bike: &mut Wrought<Coat>) {
        let tin = Coat::Tin;
        // The post of the saddle, and the stem.
        self.thin(
            bike,
            tin,
            [
                [SEAT[0] - 0.004, SEAT[1] + 0.010, 0.0],
                [SEAT[0] - 0.055, 0.890, 0.0],
            ],
            0.012,
        );
        self.thin(
            bike,
            tin,
            [
                [STEM[0] + 0.022, STEM[1] - 0.064, 0.0],
                [STEM[0], STEM[1] + 0.006, 0.0],
            ],
            0.013,
        );
        for side in [-1.0_f32, 1.0] {
            // Bars swept back to the rider, and their grips.
            let bend = [0.235, 1.005, side * 0.235];
            self.thin(bike, tin, [[STEM[0], STEM[1], -side * 0.004], bend], 0.011);
            bike.rod(
                tin,
                [0.243, 1.005, side * 0.229],
                [0.090, 0.985, side * 0.280],
                0.0108,
                0.0,
            );
            bike.rod(
                LEATHER,
                [0.165, 0.995, side * 0.2555],
                [0.060, 0.9815, side * 0.290],
                0.016,
                0.0,
            );
            // A crank and its pedal.
            let end = [CRANK[0] + side * 0.125, CRANK[1] - side * 0.110];
            bike.bar(
                tin,
                [CRANK[0], CRANK[1], side * 0.082],
                [end[0], end[1], side * 0.086],
                0.016,
            );
            bike.block(
                Coat::Dark,
                [0.085, 0.022, 0.085],
                [end[0], end[1], side * 0.132],
            );
        }
        self.thin(
            bike,
            tin,
            [[CRANK[0], CRANK[1], -0.090], [CRANK[0], CRANK[1], 0.090]],
            0.014,
        );
        if !self.fine {
            // The saddle's nose: of a fine one it is a cushion.
            bike.stump(
                LEATHER,
                [0.046, 0.190, 0.084],
                [-0.245, 0.908, 0.0],
                quat_z(-PI / 2.0),
                0.5,
            );
        }
        // The carrier over the rear wheel.
        for z in [-0.055_f32, 0.0, 0.055] {
            bike.block(tin, [0.360, 0.010, 0.012], [-0.560, 0.752, z]);
        }
        for x in [-0.420_f32, -0.710] {
            bike.block(tin, [0.014, 0.009, 0.124], [x, 0.752, 0.0]);
        }
        for side in [-1.0_f32, 1.0] {
            bike.bar(
                tin,
                [-0.640, 0.750, side * 0.058],
                [-HUB[0], HUB[1], side * 0.060],
                0.009,
            );
        }
    }

    /// A rim, its spokes and its hub round the origin.
    fn wheel(&self) -> Wrought<Coat> {
        let mut wheel = Wrought::new();
        let mut spoke = Wrought::new();
        spoke.block(Coat::Tin, [0.005, 0.290, 0.005], [0.0, 0.160, 0.0]);
        let [spokes, sides] = if self.fine { [14, 16] } else { [9, 12] };
        wheel.dialled(&spoke, spokes);
        wheel.annulus(Coat::Tin, [0.303, 0.016, 0.026], sides, 0.0);
        self.thin(
            &mut wheel,
            Coat::Tin,
            [[0.0, 0.0, -0.052], [0.0, 0.0, 0.052]],
            0.017,
        );
        wheel
    }
}
