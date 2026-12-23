//! The steading's great roofs and what sits on them (#972): scale roofs
//! whose ridge rises to the middle like an upturned keel and whose eaves
//! bow out with the walls under them, bargeboards that cross over the gable
//! and end in beasts, gilt vanes, smoke louvres.
//!
//! A [`Gable`] runs along X. What stands the other way is drawn along X and
//! [`carried`](crate::catalogue::items::util::carried) round.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Mat3, Quat, Vec3};

use crate::catalogue::items::util::{
    aim_y, blade, boss, cuboid_tapered_xz, cut_round, cylinder_tapered, drum, firm, hoop, id_quat,
    limb, planted, prim, quat_x, slab, solid, tipped, turning, vane, with_cut,
};
use crate::pds::{
    Fp2, Fp3, Fp4, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings, TortureParams,
};

use super::beasts::{BACK, Hide, dragon};
use super::carving::Braid;
use super::coats::Coat;

/// A board along X that bows: `size` its thickness, its length and how broad
/// it is, `thin` the way its face looks. Between its ends it moves by `bow`
/// (up on Y, out on Z) and grows broader by the share `swell`.
pub(in crate::catalogue::items) fn bowed(
    [thick, long, broad]: [f32; 3],
    at: Vec3,
    thin: Vec3,
    [up, out]: [f32; 2],
    swell: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let (x, y) = (thin.normalize(), Vec3::X);
    let z = x.cross(y);
    let shift = Vec3::new(0.0, up, out);
    // A parabola through both ends: the bend's t squared less the shear's t.
    let [bx, bz] = [shift.dot(x), shift.dot(z)].map(|by| -4.0 * by);
    let kind = GeneratorKind::Cuboid {
        size: Fp3([thick, long, broad]),
        common: PrimCommon {
            torture: TortureParams {
                bend: Fp3([bx, 0.0, bz]),
                shear: Fp2([-bx, -bz]),
                bulge: Fp2([0.0, swell]),
                ..Default::default()
            },
            ..PrimCommon::with_material(coat.into())
        },
    };
    let turn = Fp4(Quat::from_mat3(&Mat3::from_cols(x, y, z)).to_array());
    prim(kind, at.to_array(), turn)
}

/// A roof of two slopes along X.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Gable {
    /// The middle of the ridge's line at the height it has over the gables.
    pub ridge: [f32; 3],
    /// How long it is, how far its eaves stand out from the ridge, level,
    /// and how far they lie below it, both at its gables.
    pub long: f32,
    pub run: f32,
    pub fall: f32,
    /// How much higher the ridge stands at its middle. The pitch stays, so
    /// the eaves bow out by as much as that takes.
    pub keel: f32,
    /// Its courses from the ridge down, how thick each is, and how much
    /// flatter the last lies, in radians.
    pub courses: usize,
    pub thick: f32,
    pub kick: f32,
    pub coat: Coat,
}

impl Gable {
    fn pitch(&self) -> f32 {
        self.fall.atan2(self.run)
    }

    /// How much higher the ridge is at `x` than at its ends.
    pub fn lift(&self, x: f32) -> f32 {
        let t = 2.0 * (x - self.ridge[0]) / self.long;
        self.keel * (1.0 - t * t).max(0.0)
    }

    /// The height of the roof's skin at `x`, `z` metres from the ridge.
    pub fn top(&self, x: f32, z: f32) -> f32 {
        let pitch = self.pitch();
        self.ridge[1] + self.lift(x) - z.abs() * pitch.tan() + self.thick * 1.5 / pitch.cos()
    }

    /// The down-slope and the outward normal of the slope on the side `e`.
    fn axes(&self, e: f32, less: f32) -> (Vec3, Vec3) {
        let (s, c) = (self.pitch() - less).sin_cos();
        (Vec3::new(0.0, -s, e * c), Vec3::new(0.0, c, e * s))
    }

    /// Both slopes, course over course, solid.
    pub fn slopes(&self) -> Vec<Generator> {
        const LAP: f32 = 0.10;
        let whole = self.run.hypot(self.fall);
        let step = whole / self.courses as f32;
        // Along the slope the middle is longer by this.
        let more = self.keel / self.pitch().sin();
        let mut parts = Vec::new();
        for e in [-1.0, 1.0] {
            // A course's board has its own frame, which looks up one slope
            // and down the other.
            let coat = match self.coat {
                Coat::Scales => Coat::ScalesTurned(e < 0.0),
                Coat::HoneyScales => Coat::HoneyScalesTurned(e < 0.0),
                other => other,
            };
            for k in 0..self.courses {
                let last = k + 1 == self.courses;
                let upper = (k as f32 * step - LAP).max(0.0);
                let broad = (k + 1) as f32 * step - upper;
                let tilt = (1.05 * self.thick / broad).asin();
                let less = tilt + if last { self.kick } else { 0.0 };
                let (down, _) = self.axes(e, 0.0);
                let (along, normal) = self.axes(e, less);
                let at = Vec3::from(self.ridge)
                    + down * upper
                    + along * (broad / 2.0)
                    + normal * (self.thick / 2.0);
                let slide = down * more * (upper + broad / 2.0) / whole;
                parts.push(firm(bowed(
                    // Each course a hair shorter than the one over it.
                    [self.thick, self.long - 0.012 * k as f32, broad],
                    at,
                    normal,
                    [self.keel + slide.y, slide.z],
                    more / whole,
                    coat,
                )));
            }
        }
        parts
    }

    /// The ridge's beam, `thick`, running on past both gables by `past` and
    /// turned up there by `rise`: where a finial's throat grows on.
    pub fn beam(&self, thick: f32, past: f32, rise: f32, coat: Coat) -> Generator {
        let [x, y, z] = self.ridge;
        let half = self.long / 2.0;
        let mut stations = vec![[x - half - past, y + rise, z, thick * 0.9]];
        for i in 0..9 {
            let along = x - half + self.long * i as f32 / 8.0;
            stations.push([along, y + self.lift(along) + thick * 0.35, z, thick]);
        }
        stations.push([x + half + past, y + rise, z, thick * 0.9]);
        limb(&stations, [8, 3], coat)
    }

    /// The boarded triangle under the gable at the end `e`, `inset` within
    /// the roof's end; its foot lies on the eaves' line.
    pub fn wall(&self, e: f32, inset: f32, thick: f32, coat: Coat) -> Generator {
        let [x, y, z] = self.ridge;
        let fall = self.fall - 0.02;
        let share = fall / self.fall;
        firm(prim(
            cuboid_tapered_xz(
                [thick, fall, 2.0 * self.run * share],
                [0.0, 0.985],
                coat.into(),
            ),
            [x + e * (self.long / 2.0 - inset), y - fall / 2.0 - 0.03, z],
            id_quat(),
        ))
    }

    /// The two bargeboards of the gable at the end `e`, `deep` and carved
    /// with a braid of `cords`, crossing `over` past the ridge and ending in beasts.
    pub fn barge(
        &self,
        e: f32,
        deep: f32,
        over: f32,
        coat: Coat,
        cords: &[Coat],
        beast: Option<(f32, Hide)>,
    ) -> Vec<Generator> {
        let mut parts = Vec::new();
        let ridge = Vec3::from(self.ridge);
        let long = self.run.hypot(self.fall);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let (down, normal) = self.axes(side, 0.0);
            // The two cross, so one lies behind the other.
            let x = e * (self.long / 2.0 + 0.055 + 0.07 * i as f32);
            let line = ridge + Vec3::X * x + normal * (0.08 + self.thick - deep / 2.0);
            let (top, foot) = (line - down * over, line + down * (long + 0.10));
            let turn = Fp4(Quat::from_mat3(&Mat3::from_cols(
                -down.cross(Vec3::X).normalize(),
                -down,
                Vec3::X,
            ))
            .to_array());
            let mut board = slab(
                [deep, (foot - top).length(), 0.09],
                ((top + foot) / 2.0).to_array(),
                coat,
            );
            board.transform.rotation = turn;
            parts.push(board);
            if let [inlay] = cords {
                // One coat is a carved strip let into the board.
                let mut strip = slab(
                    [deep * 0.52, (foot - top).length() - 0.20, 0.06],
                    ((top + foot) / 2.0 + Vec3::X * e * 0.035).to_array(),
                    *inlay,
                );
                strip.transform.rotation = turn;
                parts.push(strip);
            } else if !cords.is_empty() {
                let face = Vec3::X * e * 0.05;
                // Two or three braids end to end: one has sixteen stations.
                let from = line + face + down * 0.15;
                let to = line + face + down * (long - 0.10);
                let runs = ((to - from).length() / (deep * 8.0)).ceil().max(1.0);
                for r in 0..runs as usize {
                    let part = |t: f32| (from + (to - from) * (t / runs)).to_array();
                    parts.extend(
                        Braid {
                            from: part(r as f32),
                            to: part(r as f32 + 1.0),
                            face: [e, 0.0, 0.0],
                            swing: deep * 0.28,
                            cord: deep * 0.085,
                            waves: 2.5,
                        }
                        .of(cords),
                    );
                }
            }
            if let Some((size, hide)) = beast {
                // It looks on along its board, away from the ridge.
                let yaw = if side > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
                let foot = top + down * 0.12;
                parts.extend(dragon(foot.to_array(), yaw, size, hide, false));
            }
        }
        parts
    }

    /// Both ends' finials on the ridge beam's turned-up ends.
    pub fn finials(&self, past: f32, rise: f32, size: f32, hide: Hide) -> Vec<Generator> {
        let [x, y, z] = self.ridge;
        [(1.0, 0.0), (-1.0, BACK)]
            .into_iter()
            .flat_map(|(e, yaw)| {
                let foot = [
                    x + e * (self.long / 2.0 + past + 0.14 * size),
                    y + rise + 0.10 * size,
                    z,
                ];
                dragon(foot, yaw, size, hide, true)
            })
            .collect()
    }
}

/// A gilt vane on its rod at `foot`, `high`: a pierced quarter of a disc
/// with a small beast on its upper edge and streamers from its rim, that
/// points downwind.
pub(in crate::catalogue::items) fn gilt_vane(
    foot: [f32; 3],
    high: f32,
    size: f32,
) -> Vec<Generator> {
    let [x, y, z] = foot;
    let hub_at = [x, y + high - size * 0.62, z];
    let on = |a: f32, b: f32, c: f32| [hub_at[0] + a, hub_at[1] + b, hub_at[2] + c];
    let plate = |r: f32, thick: f32, coat: Coat| {
        prim(
            with_cut(
                cylinder_tapered(r, thick, 28, 0.0, coat.into()),
                [0.0, 0.25],
                [0.0, 1.0],
                0.0,
            ),
            // Each a hair inside the one under it: their cut edges.
            on(0.16 * thick, size * 0.40 - 0.16 * thick, 0.0),
            // The kept quarter hangs under the arm that runs out along +X.
            quat_x(FRAC_PI_2),
        )
    };
    let mut blades = vec![
        plate(size * 0.90, 0.020, Coat::Gilt),
        plate(size * 0.62, 0.034, Coat::Red),
        plate(size * 0.42, 0.048, Coat::Gilt),
        limb(
            &[
                [-size * 0.06, size * 0.42, 0.0, 0.022],
                [size * 0.5, size * 0.43, 0.0, 0.022],
                [size * 0.98, size * 0.45, 0.0, 0.022],
                [size * 1.10, size * 0.58, 0.0, 0.020],
                [size * 0.99, size * 0.66, 0.0, 0.016],
                [size * 0.92, size * 0.58, 0.0, 0.010],
            ]
            .map(|[a, b, c, t]| {
                let [p, q, r] = on(a, b, c);
                [p, q, r, t]
            }),
            [6, 3],
            Coat::Gilt,
        ),
    ];
    for i in 0..3 {
        let turn = 0.16 + 0.52 * i as f32;
        let at = on(
            size * 0.86 * turn.cos(),
            size * (0.40 - 0.86 * turn.sin()),
            0.0,
        );
        let coat = [Coat::Madder, Coat::Yellow][i % 2];
        blades.push(limb(
            &[
                [0.0, 0.0, 0.0, 0.018],
                [0.18, -0.03, 0.03, 0.026],
                [0.38, 0.00, -0.03, 0.026],
                [0.58, -0.06, 0.02, 0.012],
            ]
            .map(|[a, b, c, t]| {
                [
                    at[0] + a * size,
                    at[1] + b * size,
                    at[2] + c * size,
                    (t * size).max(0.01),
                ]
            }),
            [5, 3],
            coat,
        ));
    }
    vec![
        drum(0.024, high, 8, [x, y + high / 2.0, z], Coat::Iron),
        boss(
            [0.055, 0.075, 0.055],
            [6, 10],
            [x, y + high + 0.03, z],
            Coat::Gilt,
        ),
        turning(
            drum(0.036, size * 1.1, 8, hub_at, Coat::Gilt),
            [0.0, 1.0, 0.0],
            vane([1.0, 0.0, 0.0]),
            blades,
        ),
    ]
}

/// The smoke louvre astride a ridge along X at `at`: dark slits between
/// boards, and a small roof of its own.
pub(in crate::catalogue::items) fn louvre(
    at: [f32; 3],
    [long, high, deep]: [f32; 3],
    coat: Coat,
) -> Vec<Generator> {
    let [x, y, z] = at;
    let roof = Gable {
        ridge: [x, y + high + deep * 0.62, z],
        long: long + 0.40,
        run: deep / 2.0 + 0.30,
        fall: (deep / 2.0 + 0.30) * 1.15,
        keel: 0.0,
        courses: 2,
        thick: 0.05,
        kick: 0.12,
        coat,
    };
    let mut parts = vec![
        slab(
            [long - 0.14, high + 0.4, deep - 0.14],
            [x, y + high / 2.0 + 0.13, z],
            Coat::Dark,
        ),
        slab(
            [long + 0.05, 0.14, deep + 0.05],
            [x, y - 0.03, z],
            Coat::Tarred,
        ),
    ];
    for i in 0..3 {
        let up = y + high * (0.28 + 0.27 * i as f32);
        for e in [-1.0, 1.0] {
            parts.push(tipped(
                slab(
                    [long - 0.10, 0.035, 0.17],
                    [x, up, z + e * (deep / 2.0 - 0.05)],
                    Coat::Honey,
                ),
                quat_x(e * 0.65),
            ));
        }
    }
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            parts.push(slab(
                [0.12, high + 0.16, 0.12],
                [
                    x + e * (long / 2.0 - 0.05),
                    y + high / 2.0 + 0.04,
                    z + f * (deep / 2.0 - 0.05),
                ],
                Coat::Tarred,
            ));
        }
        parts.push(roof.wall(e, 0.16, 0.06, Coat::Tarred));
    }
    parts.extend(roof.slopes());
    parts.push(roof.beam(0.055, 0.22, 0.10, Coat::Red));
    parts
}

/// A round post on `foot`, `high`, that swells in its middle, with a carved
/// ring at its neck and its foot.
pub(in crate::catalogue::items) fn post(
    foot: [f32; 3],
    high: f32,
    radius: f32,
    coat: Coat,
) -> Vec<Generator> {
    let r = radius;
    let outline = [
        (0.0, 0.0),
        (r * 1.18, 0.0),
        (r * 1.18, r * 0.7),
        (r * 0.95, r * 1.0),
        (r * 1.05, high * 0.45),
        (r * 0.86, high - r * 1.6),
        (r * 1.22, high - r * 0.8),
        (r * 1.22, high),
        (0.0, high),
    ];
    let ring = |up: f32, coat: Coat| {
        hoop(
            [r * 0.93, r * 0.20],
            [6, 14],
            [foot[0], foot[1] + up, foot[2]],
            coat,
        )
    };
    vec![
        firm(cut_round(&outline, 14, foot, coat)),
        ring(high - r * 1.8, Coat::Yellow),
        ring(high - r * 2.3, Coat::Red),
        ring(r * 1.3, Coat::Yellow),
    ]
}

/// A pole from `a` to `b`, whose thinner end is `b`.
pub(in crate::catalogue::items) fn pole(
    a: [f32; 3],
    b: [f32; 3],
    thick: f32,
    coat: Coat,
) -> Generator {
    let run = Vec3::from(b) - Vec3::from(a);
    let middle = (Vec3::from(a) + Vec3::from(b)) / 2.0;
    prim(
        cylinder_tapered(thick, run.length(), 9, 0.22, coat.into()),
        middle.to_array(),
        aim_y(run.normalize().to_array()),
    )
}

/// A squared beam from `a` to `b`, `wide` across and `deep`, its broad side
/// looking along `face`.
pub(in crate::catalogue::items) fn beam(
    a: [f32; 3],
    b: [f32; 3],
    [wide, deep]: [f32; 2],
    face: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let run = Vec3::from(b) - Vec3::from(a);
    let middle = (Vec3::from(a) + Vec3::from(b)) / 2.0;
    prim(
        solid(crate::catalogue::items::util::cuboid_tapered(
            [wide, run.length(), deep],
            0.0,
            coat.into(),
        )),
        middle.to_array(),
        super::carving::facing(run, -Vec3::from(face)),
    )
}

/// A steep pitched gable roof in one block, its ridge along X: `size` is
/// `[length, rise, span]` measured at the eaves; place `center` at
/// `[0, wall_top + rise * 0.5, 0]`. Kept for the pieces of other themes that
/// roof with it.
pub(in crate::catalogue::items) fn gable_roof(
    size: [f32; 3],
    center: [f32; 3],
    mat: SovereignMaterialSettings,
) -> Generator {
    prim(
        solid(cuboid_tapered_xz(size, [0.0, 0.94], mat)),
        center,
        id_quat(),
    )
}

/// A long pennant from a pole's head: `blade` hung out along `turn`.
pub(in crate::catalogue::items) fn pennant(
    at: [f32; 3],
    turn: f32,
    long: f32,
    coat: Coat,
) -> Generator {
    let run = [
        [0.0, 0.0, 0.03],
        [long * 0.35, -0.10, 0.04],
        [long * 0.70, -0.06, 0.03],
        [long, -0.18, 0.01],
    ];
    planted(blade(turn, &run, 0.5, [6, 4], coat.into()), at, id_quat())
}
