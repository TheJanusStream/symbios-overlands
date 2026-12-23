//! The bodies the camp is built of (#972): one round-shouldered saloon of the
//! old city, whole or stripped, for a wreck, a gate and wherever else a car
//! stands.
//!
//! As the Modern City's parked car it is one rolled surface and the skins
//! cut from it: the body and the glasshouse are each a superellipsoid
//! ([`Shell`]), and the roof, the pillars, a door in another paint and the
//! chrome are the same surface a few millimetres larger, cut to a band of
//! height or a slice of its plan. Its nose points to +X and its tyres stand
//! on y = 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::util::{
    boss, cushion, cut_round, drum, firm, hoop, limb, plus, prim, quat_x, quat_z, slab, tipped,
    with_cut,
};
use crate::catalogue::items::util::{id_quat, pad};
use crate::pds::{Fp3, Generator, SovereignMaterialSettings};

use super::coats::{BONE, Coat, Hue};
use super::salvage::{hub_cap, rim, tyre};

/// A rolled body: a superellipsoid and where its surface is.
pub(super) struct Shell {
    pub half: [f32; 3],
    pub at: [f32; 3],
    /// Its roundness from sill to crown, and round its plan: 1 is an
    /// ellipse, toward 0 a box.
    pub rise: f32,
    pub plan: f32,
}

/// Every height of a [`Shell::skin`], or its whole plan.
pub(super) const ALL: [f32; 2] = [0.0, 1.0];

impl Shell {
    /// The whole body, solid.
    pub fn body(&self, mesh: [u32; 2], coat: impl Into<SovereignMaterialSettings>) -> Generator {
        firm(cushion(
            self.half,
            [self.rise, self.plan],
            mesh,
            self.at,
            coat,
        ))
    }

    /// The shell `grow` larger all round, kept between two heights (shares
    /// from [`Shell::share_at`]) and two turns of its plan, as a thin sheet.
    pub fn skin(
        &self,
        grow: f32,
        heights: [f32; 2],
        turns: [f32; 2],
        mesh: [u32; 2],
        coat: impl Into<SovereignMaterialSettings>,
    ) -> Generator {
        let kind = pad(
            self.half.map(|h| h + grow),
            [self.rise, self.plan],
            mesh,
            coat.into(),
        );
        prim(with_cut(kind, turns, heights, 0.94), self.at, id_quat())
    }

    /// The share of the shell's profile that lies below height `y`: a
    /// skin's cuts are turns of its latitude, not metres.
    pub fn share_at(&self, y: f32) -> f32 {
        let k = ((y - self.at[1]) / self.half[1]).clamp(-1.0, 1.0);
        0.5 + k.signum() * k.abs().powf(1.0 / self.rise).asin() / PI
    }

    /// The turn of the plan, from the nose toward +Z, at which the shell is
    /// at `x`.
    pub fn turn_at(&self, x: f32) -> f32 {
        let k = ((x - self.at[0]) / self.half[0]).clamp(-1.0, 1.0);
        (k.signum() * k.abs().powf(1.0 / self.plan)).acos() / TAU
    }

    /// How much the plan has drawn in at height `y`, 1 at the waist.
    fn draw_in(&self, y: f32) -> f32 {
        let k = ((y - self.at[1]) / self.half[1]).abs().min(1.0);
        (1.0 - k.powf(2.0 / self.rise)).powf(self.rise * 0.5)
    }

    /// From the centre plane out to the flank, at `x` along the body and
    /// height `y`.
    pub fn half_width(&self, x: f32, y: f32) -> f32 {
        let s = self.draw_in(y);
        let k = ((x - self.at[0]) / (self.half[0] * s)).abs().min(1.0);
        self.half[2] * s * (1.0 - k.powf(2.0 / self.plan)).powf(self.plan * 0.5)
    }

    /// From the shell's middle out to its nose or tail, at `z` across the
    /// body and height `y`.
    pub fn half_length(&self, z: f32, y: f32) -> f32 {
        let s = self.draw_in(y);
        let k = (z / (self.half[2] * s)).abs().min(1.0);
        self.half[0] * s * (1.0 - k.powf(2.0 / self.plan)).powf(self.plan * 0.5)
    }
}

pub(super) const BODY: Shell = Shell {
    half: [1.80, 0.31, 0.72],
    at: [0.0, 0.59, 0.0],
    rise: 0.60,
    plan: 0.42,
};
pub(super) const CABIN: Shell = Shell {
    half: [0.98, 0.52, 0.62],
    at: [-0.20, 0.92, 0.0],
    rise: 0.70,
    plan: 0.50,
};
pub(super) const BONNET: Shell = Shell {
    half: [0.80, 0.20, 0.58],
    at: [0.95, 0.80, 0.0],
    rise: 0.80,
    plan: 0.70,
};
const BOOT: Shell = Shell {
    half: [0.66, 0.19, 0.58],
    at: [-1.10, 0.80, 0.0],
    rise: 0.80,
    plan: 0.70,
};

/// The glass's foot and head: the waist's chrome and the roof's edge.
const GLASS_FOOT: f32 = 0.934;
const GLASS_HEAD: f32 = 1.27;
/// Wheels: along the car and out from its middle, and their tyre.
pub(super) const WHEEL: [f32; 2] = [1.13, 0.67];
pub(super) const TYRE: [f32; 2] = [0.30, 0.18];

/// A saloon of the old city as it is found.
#[derive(Clone, Copy)]
pub(super) struct Saloon {
    pub paint: Hue,
    pub roof: Hue,
    /// The bonnet stands open, or is gone, or lies shut.
    pub bonnet: Bonnet,
    /// Panes in the windows, or none.
    pub glass: bool,
    /// Which wheels it still has, front then back: on -Z, then on +Z.
    pub wheels: [bool; 4],
    /// The two front doors' paint, -Z then +Z, if it is not the car's own.
    pub doors: [Option<Hue>; 2],
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bonnet {
    Shut,
    Up,
}

const SIDES: [f32; 2] = [-1.0, 1.0];

impl Saloon {
    /// The car, its solid body first.
    pub fn parts(&self) -> Vec<Generator> {
        let paint = Coat::Paint(self.paint);
        let old = Coat::Worn(self.paint);
        let mut parts = vec![
            BODY.body([22, 44], old),
            cushion(BOOT.half, [BOOT.rise, BOOT.plan], [12, 28], BOOT.at, old),
            // The floor between the wheels, a dark sill.
            slab([3.10, 0.14, 1.34], [0.0, 0.30, 0.0], Coat::Dark),
        ];
        match self.bonnet {
            Bonnet::Shut => {
                parts.push(cushion(
                    BONNET.half,
                    [BONNET.rise, BONNET.plan],
                    [12, 28],
                    BONNET.at,
                    old,
                ));
            }
            Bonnet::Up => {
                // The lid, swung up about its hinge under the windscreen.
                let lid = Shell {
                    at: [0.0; 3],
                    ..BONNET
                };
                let mut lid = lid.skin(0.0, [0.5, 1.0], ALL, [8, 28], old);
                let swing = quat_z(1.02);
                let hinge = [0.42, 0.88, 0.0];
                let arm = crate::catalogue::items::util::turned(swing, [0.62, 0.0, 0.0]);
                lid.transform.translation = Fp3(plus(hinge, arm));
                lid.transform.rotation = swing;
                parts.push(lid);
                for z in [-0.40, 0.40] {
                    parts.push(super::salvage::rod(
                        [1.18, 0.84, z],
                        [0.76, 1.36, z],
                        0.012,
                        Coat::Steel,
                    ));
                }
            }
        }
        parts.extend(self.cabin(old));
        for (k, side) in SIDES.into_iter().enumerate() {
            for (e, end) in [1.0, -1.0].into_iter().enumerate() {
                let x = end * WHEEL[0];
                parts.extend(arch(x, side, paint));
                if self.wheels[2 * k + e] {
                    parts.extend(wheel([x, TYRE[0], side * WHEEL[1]], side));
                }
            }
            if let Some(door) = self.doors[k] {
                parts.push(self.door(side, door));
            }
            parts.push(cushion(
                [0.065, 0.014, 0.018],
                [0.8, 0.8],
                [4, 10],
                [-0.36, 0.77, side * (BODY.half_width(-0.36, 0.77) + 0.014)],
                Coat::Chrome,
            ));
        }
        parts.extend(self.face(paint));
        parts
    }

    /// The front door on `side`, cut from the body in another paint.
    fn door(&self, side: f32, hue: Hue) -> Generator {
        let [from, to] = [0.54, -0.56].map(|x| BODY.turn_at(x));
        let turns = if side > 0.0 {
            [from, to]
        } else {
            [1.0 - to, 1.0 - from]
        };
        let heights = [0.40, 0.86].map(|y| BODY.share_at(y));
        BODY.skin(0.012, heights, turns, [10, 12], Coat::Worn(hue))
    }

    /// The glasshouse: the roof on its pillars, and the glass if it is
    /// there still.
    fn cabin(&self, old: Coat) -> Vec<Generator> {
        let [foot, head] = [GLASS_FOOT, GLASS_HEAD].map(|y| CABIN.share_at(y));
        let roof = Coat::Paint(self.roof);
        let mut parts = vec![
            CABIN.skin(0.014, [head, 1.0], ALL, [10, 40], Coat::Worn(self.roof)),
            CABIN.skin(0.008, [0.44, CABIN.share_at(0.93)], ALL, [4, 40], old),
            CABIN.skin(
                0.011,
                [CABIN.share_at(0.922), CABIN.share_at(0.947)],
                ALL,
                [4, 40],
                Coat::Chrome,
            ),
        ];
        for [from, to] in [[0.092, 0.122], [0.260, 0.278], [0.376, 0.414]] {
            for turns in [[from, to], [1.0 - to, 1.0 - from]] {
                parts.push(CABIN.skin(0.012, [foot, head + 0.01], turns, [8, 4], roof));
            }
        }
        if self.glass {
            parts.push(cushion(
                CABIN.half,
                [CABIN.rise, CABIN.plan],
                [18, 36],
                CABIN.at,
                Coat::Glass,
            ));
        }
        parts
    }

    /// Lamps, grille and bumpers: the face by which a car is known.
    fn face(&self, paint: Coat) -> Vec<Generator> {
        let mut parts = Vec::new();
        for side in SIDES {
            let z = side * 0.50;
            parts.push(cushion(
                [0.42, 0.135, 0.135],
                [0.9, 1.0],
                [10, 18],
                [1.335, 0.70, z],
                paint,
            ));
            parts.push(tipped(
                drum(0.122, 0.05, 20, [1.745, 0.70, z], Coat::Chrome),
                quat_z(FRAC_PI_2),
            ));
            parts.push(boss(
                [0.050, 0.104, 0.104],
                [8, 16],
                [1.765, 0.70, z],
                Coat::Clear,
            ));
            parts.push(tipped(
                drum(
                    0.075,
                    0.04,
                    16,
                    [-BODY.half_length(0.50, 0.70) - 0.004, 0.70, z],
                    Coat::Tomato,
                ),
                quat_z(FRAC_PI_2),
            ));
        }
        let x = BODY.half_length(0.0, 0.60);
        let oval = |half: [f32; 3], out: f32, coat: Coat| {
            cushion(half, [0.6, 0.6], [6, 20], [x + out, 0.61, 0.0], coat)
        };
        parts.push(oval([0.03, 0.090, 0.28], -0.004, Coat::Chrome));
        parts.push(oval([0.03, 0.068, 0.25], 0.006, Coat::Dark));
        for y in [0.580, 0.612, 0.644] {
            parts.push(slab(
                [0.016, 0.012, 0.46],
                [x + 0.032, y, 0.0],
                Coat::Chrome,
            ));
        }
        for end in [1.0, -1.0] {
            let bar: Vec<[f32; 4]> = [
                (1.53, -0.62, 0.034),
                (1.76, -0.63, 0.040),
                (1.88, -0.30, 0.046),
                (1.895, 0.0, 0.046),
                (1.88, 0.30, 0.046),
                (1.76, 0.63, 0.040),
                (1.53, 0.62, 0.034),
            ]
            .map(|(x, z, r)| [end * x, 0.40, z, r])
            .to_vec();
            parts.push(limb(&bar, [8, 3], Coat::Chrome));
            // A number plate nobody reads any more.
            parts.push(slab([0.014, 0.10, 0.36], [end * 1.945, 0.40, 0.0], BONE));
        }
        parts
    }
}

/// The dark of a wheel's well and the wing over it.
fn arch(x: f32, side: f32, paint: Coat) -> Vec<Generator> {
    let r = TYRE[0];
    let mut wing = hoop([0.385, 0.075], [10, 24], [x, r, side * 0.66], paint);
    wing.kind = with_cut(wing.kind, [0.5, 1.0], [0.0, 1.0], 0.0);
    wing.transform.rotation = quat_x(FRAC_PI_2);
    wing.transform.scale = Fp3([1.0, 1.7, 1.0]);
    vec![
        wing,
        tipped(
            drum(0.32, 0.10, 24, [x, r + 0.05, side * 0.665], Coat::Dark),
            quat_x(FRAC_PI_2),
        ),
    ]
}

/// A wheel whose hub cap looks to `side` along Z.
pub(super) fn wheel(at: [f32; 3], side: f32) -> Vec<Generator> {
    let out = quat_x(side * FRAC_PI_2);
    let [r, w] = TYRE;
    let face = plus(at, [0.0, 0.0, side * (0.40 * w)]);
    let mut parts = vec![
        firm(tyre(r, w, at, out, Coat::Rubber)),
        tipped(
            cut_round(
                &[(0.0, 0.0), (0.61 * r, 0.0), (0.61 * r, 0.02), (0.0, 0.02)],
                16,
                at,
                Coat::Dark,
            ),
            out,
        ),
    ];
    let mut steel = rim(r, plus(face, [0.0, 0.0, -side * 0.018]), out, BONE);
    steel.truncate(1);
    parts.extend(steel);
    parts.push(hub_cap(0.115, plus(face, [0.0, 0.0, -side * 0.006]), out));
    parts
}
