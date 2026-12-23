//! Houses with a bowed plan (#972): the long walls swing out, the ridge
//! rises with them, raking posts prop the eaves from outside. The mead hall
//! and the ring fort's longhouse are this at two sizes, and the doors that
//! open into every house of the kit are cut here.
//!
//! A hall runs along X on y = 0; its long sides look to the front and back.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Vec3;

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{
    firm, glow, hoop, id_quat, quat_x, quat_y, slab, tipped, worn,
};
use crate::pds::Generator;

use super::carving::{Carving, curl};
use super::coats::Coat;
use super::roofs::{Gable, beam, bowed};

/// The lines of a hall.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Hall {
    /// How long its walls are, half how wide it is at its gables, and how
    /// much farther out each long wall stands in the middle.
    pub long: f32,
    pub end: f32,
    pub bow: f32,
    /// Where its walls stand, and how high they are.
    pub foot: f32,
    pub wall: f32,
    /// How much the roof rises to a metre, and how far it stands out over
    /// the walls at their sides and at the gables.
    pub steep: f32,
    pub eave: f32,
    pub past: f32,
}

impl Hall {
    /// How far out the long wall stands at `x`.
    pub fn out(&self, x: f32) -> f32 {
        let t = 2.0 * x / self.long;
        self.end + self.bow * (1.0 - t * t).max(0.0)
    }

    /// The roof over it.
    pub fn roof(&self, courses: usize, thick: f32, coat: Coat) -> Gable {
        let long = self.long + 2.0 * self.past;
        // The bow is the walls'; past them the roof goes on narrowing.
        let more = 1.0 - (long / self.long).powi(2);
        let end = self.end + self.bow * more;
        let run = end + self.eave;
        Gable {
            ridge: [0.0, self.foot + self.wall + end * self.steep, 0.0],
            long,
            run,
            fall: run * self.steep,
            keel: self.bow * (1.0 - more) * self.steep,
            courses,
            thick,
            kick: 0.10,
            coat,
        }
    }

    /// The four walls, solid: the long ones bowed, a sill under them and a
    /// carved plate along their heads.
    pub fn walls(&self, coat: Coat, plate: Coat) -> Vec<Generator> {
        const THICK: f32 = 0.22;
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            let board = |thick: f32, high: f32, up: f32, out: f32, long: f32, coat: Coat| {
                bowed(
                    [thick, long, high],
                    Vec3::new(0.0, self.foot + up, e * (self.end + out)),
                    Vec3::Z * e,
                    [0.0, e * self.bow],
                    0.0,
                    coat,
                )
            };
            parts.push(firm(board(
                THICK,
                self.wall + 0.10,
                self.wall / 2.0,
                -THICK / 2.0,
                self.long,
                coat,
            )));
            parts.push(board(
                0.16,
                0.26,
                0.10,
                0.02,
                self.long + 0.10,
                Coat::Tarred,
            ));
            parts.push(board(
                0.12,
                0.36,
                self.wall - 0.36,
                0.03,
                self.long + 0.14,
                plate,
            ));
            parts.push(firm(slab(
                [THICK, self.wall + 0.16, 2.0 * self.end - 0.06],
                [
                    e * (self.long / 2.0 - THICK / 2.0 + 0.02),
                    self.foot + self.wall / 2.0,
                    0.0,
                ],
                coat,
            )));
        }
        parts
    }

    /// A round post at each of `xs` on both long sides, and with `rake` a
    /// prop from the ground that far out to its head.
    pub fn posts(&self, xs: &[f32], thick: f32, rake: Option<f32>, coat: Coat) -> Vec<Generator> {
        let mut parts = Vec::new();
        let mut body = Carving::solid();
        let mut c = Carving::new();
        for &x in xs {
            for e in [-1.0, 1.0] {
                let z = e * (self.out(x) + thick * 0.7);
                // Under the roof, which falls away outside the wall.
                let head = self.foot + self.wall - 0.36;
                body.post(
                    coat,
                    [x, self.foot - 0.35, z],
                    [x, head, z],
                    thick * 1.10,
                    0.08,
                );
                for (up, ring) in [(0.40, Coat::Yellow), (0.52, Coat::Red)] {
                    c.rod(
                        ring,
                        [x, head - up, z],
                        [x, head - up + 0.08, z],
                        thick * 1.16,
                    );
                }
                if let Some(out) = rake {
                    let top = self.foot + self.wall * 0.79;
                    parts.push(firm(beam(
                        [x, -0.25, z + e * out],
                        [x, top, z + e * thick * 0.6],
                        [thick * 1.25, thick * 1.15],
                        [0.0, 0.0, e],
                        coat,
                    )));
                }
            }
        }
        parts.push(body.at([0.0; 3], id_quat()));
        parts.push(c.at([0.0; 3], id_quat()));
        parts
    }
}

/// How a door is dressed.
#[derive(Clone, Copy, PartialEq)]
pub(in crate::catalogue::items) enum Dress {
    /// Two posts and a lintel.
    Plain,
    /// Broad jambs with braids up them, a carved arch, iron scrolls.
    Carved,
}

/// A door in a wall whose face is z = 0, its threshold at the origin,
/// `wide` and `high`, facing the front.
pub(in crate::catalogue::items) fn door(
    [wide, high]: [f32; 2],
    leaf: Coat,
    dress: Dress,
) -> Vec<Generator> {
    let half = wide / 2.0;
    let carved = dress == Dress::Carved;
    let jamb = if carved { wide * 0.24 } else { 0.15 };
    let mut parts = vec![
        firm(slab(
            [wide + 0.02, high, 0.12],
            [0.0, high / 2.0, 0.0],
            leaf,
        )),
        firm(worn(
            [wide + 2.0 * jamb + 0.24, 0.20, 0.50],
            0.04,
            [0.0, 0.0, -0.14],
            Coat::Granite,
        )),
    ];
    for e in [-1.0, 1.0] {
        let x = e * (half + jamb / 2.0);
        parts.push(firm(slab(
            [jamb, high + 0.12, 0.26],
            [x, high / 2.0, -0.04],
            if carved { Coat::Red } else { Coat::Tarred },
        )));
        if carved {
            parts.push(slab(
                [jamb * 0.62, high - 0.16, 0.05],
                [x, high / 2.0, -0.165],
                Coat::Knots,
            ));
        }
    }
    if carved {
        // The arch: a board whose crown is cut round, two beasts' coils on it.
        parts.push(firm(slab(
            [wide + 2.0 * jamb + 0.16, 0.34, 0.30],
            [0.0, high + 0.20, -0.05],
            Coat::DarkKnots,
        )));
        for e in [-1.0, 1.0] {
            parts.push(curl(
                [e * (half + jamb * 0.45), high + 0.60, -0.06],
                [0.25, 0.075],
                if e > 0.0 { -FRAC_PI_2 } else { -FRAC_PI_2 + PI },
                1.15,
                Coat::Yellow,
            ));
        }
    } else {
        parts.push(firm(slab(
            [wide + 2.0 * jamb + 0.22, 0.20, 0.30],
            [0.0, high + 0.10, -0.05],
            Coat::Tarred,
        )));
    }
    // Two iron straps that end in scrolls, nails along them, and the ring.
    let mut iron = Carving::new();
    let z = -0.075;
    for up in [0.24, 0.76] {
        let y = high * up;
        iron.bar(
            Coat::Iron,
            [half - 0.03, y, z],
            [-half * 0.55, y, z],
            [0.055, 0.03],
        );
        for e in [-1.0, 1.0] {
            iron.bar(
                Coat::Iron,
                [-half * 0.45, y, z],
                [-half * 0.72, y + e * 0.13, z - 0.002],
                [0.04, 0.026],
            );
            iron.bar(
                Coat::Iron,
                [half * 0.45, y, z],
                [half * 0.18, y + e * 0.16, z - 0.004],
                [0.04, 0.026],
            );
        }
    }
    parts.push(iron.at([0.0; 3], id_quat()));
    parts.push(tipped(
        hoop(
            [0.085, 0.017],
            [6, 14],
            [-half * 0.62, high * 0.48, -0.085],
            Coat::Iron,
        ),
        quat_x(FRAC_PI_2 - 0.12),
    ));
    parts
}

/// A small window in a wall whose face is z = 0: the hearth's light through
/// a scraped hide from dusk on, a cross of bars, a frame, and by `shutters`
/// painted boards folded back beside it.
pub(in crate::catalogue::items) fn window(
    at: [f32; 3],
    yaw: f32,
    size: [f32; 2],
    frame: Coat,
    shutters: Option<Coat>,
) -> Vec<Generator> {
    vec![windows(&[(at, yaw)], size, frame, shutters)]
}

/// The same [`window`] at every one of `spots`, each looking its own way,
/// all of them one node.
pub(in crate::catalogue::items) fn windows(
    spots: &[([f32; 3], f32)],
    [wide, high]: [f32; 2],
    frame: Coat,
    shutters: Option<Coat>,
) -> Generator {
    let [hw, hh] = [wide / 2.0, high / 2.0];
    let mut c = Carving::new();
    c.bar(
        hide_light(),
        [0.0, -hh, -0.007],
        [0.0, hh, -0.007],
        [wide, 0.044],
    );
    for e in [-1.0, 1.0] {
        c.bar(
            frame,
            [e * hw, -hh - 0.09, -0.045],
            [e * hw, hh + 0.09, -0.045],
            [0.10, 0.13],
        );
        c.bar(
            frame,
            [-hw - 0.12, e * hh, -0.058],
            [hw + 0.12, e * hh, -0.058],
            [0.10, 0.15],
        );
        if let Some(coat) = shutters {
            c.bar(
                coat,
                [e * (hw * 2.0 + 0.10), -hh, -0.035],
                [e * (hw * 2.0 + 0.10), hh, -0.035],
                [wide - 0.06, 0.05],
            );
            for f in [-0.55, 0.55] {
                c.bar(
                    Coat::Chalk,
                    [e * (hw + 0.13), f * hh, -0.065],
                    [e * (hw * 3.0 + 0.07), f * hh, -0.065],
                    [0.05, 0.025],
                );
            }
        }
    }
    c.bar(frame, [0.0, -hh, -0.035], [0.0, hh, -0.035], [0.045, 0.05]);
    c.bar(frame, [-hw, 0.0, -0.030], [hw, 0.0, -0.030], [0.045, 0.05]);
    let spots: Vec<_> = spots.iter().map(|(at, yaw)| (*at, quat_y(*yaw))).collect();
    c.each(&spots)
}

/// Firelight behind a scraped hide, from dusk to dawn.
pub(in crate::catalogue::items) fn hide_light() -> crate::pds::SovereignMaterialSettings {
    lit_from_dusk(glow([1.0, 0.40, 0.09], 1.6))
}
