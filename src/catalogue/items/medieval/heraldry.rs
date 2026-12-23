//! What the town bears on its walls and its cloth (#972): four clear
//! charges - lily, star, lion's head, chevron - on shields, gonfalons and
//! pennons, all in vermilion, lapis blue, gold and white.
//!
//! A charge is drawn round the origin, a metre high, facing the front, and
//! thick enough to be seen from both sides of the cloth it lies on.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use crate::catalogue::items::util::{
    blob_ellipsoid, blob_group, boss, carried, cushion, drum, id_quat, limb, plus, prim, quat_x,
    quat_z, slab, spine, tipped, turning, turns, vane, windblown,
};
use crate::pds::generator::PrimCommon;
use crate::pds::{Fp2, Fp3, Generator, GeneratorKind, SovereignMaterialSettings};

use super::carpentry::drape;
use super::coats::Coat;

/// What a shield or a banner shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::catalogue::items) enum Charge {
    Lily,
    Star,
    Lion,
    Chevron,
}

/// A flat leaf in the plane of the front, through `stations` of X, Y and
/// half its width there; its middle is as thick as `flat` times its width.
pub(in crate::catalogue::items) fn leaf(
    stations: &[[f32; 3]],
    flat: f32,
    mesh: [u32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    const LARGER: f32 = 6.0;
    let points: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&[x, y, half]| ([x * LARGER, y * LARGER, 0.0], (half * LARGER).max(0.01)))
        .collect();
    let mut part = prim(
        spine(&points, mesh[0], mesh[1], coat.into()),
        [0.0; 3],
        id_quat(),
    );
    part.transform.scale = Fp3([1.0 / LARGER, 1.0 / LARGER, flat / LARGER]);
    part
}

impl Charge {
    /// The charge in one metal.
    pub fn of(self, metal: Coat) -> Vec<Generator> {
        match self {
            Charge::Lily => lily(metal),
            Charge::Star => star(metal),
            Charge::Lion => lion(metal),
            Charge::Chevron => chevron(metal),
        }
    }
}

/// The lily: a spear between two curled petals, bound at its waist.
fn lily(metal: Coat) -> Vec<Generator> {
    let mut parts = vec![
        leaf(
            &[
                [0.0, -0.16, 0.030],
                [0.0, 0.06, 0.105],
                [0.0, 0.24, 0.140],
                [0.0, 0.40, 0.080],
                [0.0, 0.54, 0.004],
            ],
            0.30,
            [8, 4],
            metal,
        ),
        slab([0.44, 0.085, 0.10], [0.0, -0.15, 0.0], metal),
        leaf(
            &[
                [0.0, -0.12, 0.035],
                [0.0, -0.32, 0.070],
                [0.0, -0.50, 0.004],
            ],
            0.35,
            [8, 4],
            metal,
        ),
    ];
    for e in [-1.0, 1.0] {
        parts.push(leaf(
            &[
                [e * 0.075, -0.16, 0.030],
                [e * 0.180, 0.06, 0.056],
                [e * 0.340, 0.215, 0.092],
                [e * 0.475, 0.09, 0.066],
                [e * 0.420, -0.03, 0.006],
            ],
            0.40,
            [8, 4],
            metal,
        ));
        parts.push(leaf(
            &[
                [e * 0.060, -0.14, 0.025],
                [e * 0.185, -0.33, 0.046],
                [e * 0.310, -0.28, 0.005],
            ],
            0.45,
            [6, 3],
            metal,
        ));
    }
    parts
}

/// A star of eight points, four long and four short.
pub(in crate::catalogue::items) fn star(
    metal: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let metal = metal.into();
    (0..4)
        .map(|i| {
            let (reach, half) = if i % 2 == 0 {
                (0.52, 0.125)
            } else {
                (0.36, 0.095)
            };
            let ray = leaf(
                &[
                    [0.0, -reach, 0.003],
                    [0.0, -reach * 0.42, half * 0.52],
                    [0.0, 0.0, half],
                    [0.0, reach * 0.42, half * 0.52],
                    [0.0, reach, 0.003],
                ],
                0.55,
                [6, 3],
                metal.clone(),
            );
            tipped(ray, quat_z(i as f32 * FRAC_PI_4))
        })
        .collect()
}

/// A lion's head from the front, its mane in locks.
fn lion(metal: Coat) -> Vec<Generator> {
    let face = blob_group(
        vec![
            blob_ellipsoid([0.0, 0.06, -0.02], [0.24, 0.25, 0.13], 0.04),
            blob_ellipsoid([0.0, -0.10, -0.12], [0.145, 0.11, 0.10], 0.05),
            blob_ellipsoid([0.0, 0.02, -0.15], [0.055, 0.15, 0.06], 0.04),
            blob_ellipsoid([-0.12, 0.13, -0.13], [0.095, 0.035, 0.04], 0.03),
            blob_ellipsoid([0.12, 0.13, -0.13], [0.095, 0.035, 0.04], 0.03),
            blob_ellipsoid([-0.24, 0.27, -0.03], [0.075, 0.075, 0.05], 0.03),
            blob_ellipsoid([0.24, 0.27, -0.03], [0.075, 0.075, 0.05], 0.03),
            blob_ellipsoid([0.0, -0.25, -0.07], [0.075, 0.10, 0.06], 0.05),
        ],
        26,
        metal.into(),
    );
    let mut parts = vec![prim(face, [0.0; 3], id_quat())];
    for (i, turn) in turns(10) {
        let long = if i % 2 == 0 { 0.47 } else { 0.40 };
        let bent = turn + 0.22;
        let on = |t: f32, out: f32| [out * t.cos(), out * t.sin()];
        let [a, b, c] = [on(turn, 0.18), on(turn, 0.32), on(bent, long)];
        let mut lock = leaf(
            &[
                [a[0], a[1], 0.058],
                [b[0], b[1], 0.084],
                [c[0], c[1], 0.006],
            ],
            0.7,
            [6, 4],
            metal,
        );
        lock.transform.translation = Fp3([0.0, 0.0, 0.010 * (i % 2) as f32]);
        parts.push(lock);
    }
    for e in [-1.0, 1.0] {
        parts.push(boss(
            [0.036, 0.028, 0.03],
            [6, 8],
            [e * 0.105, 0.075, -0.142],
            Coat::Dark,
        ));
    }
    parts.push(boss(
        [0.055, 0.030, 0.03],
        [6, 8],
        [0.0, -0.055, -0.205],
        Coat::Dark,
    ));
    parts
}

fn chevron(metal: Coat) -> Vec<Generator> {
    [-1.0_f32, 1.0]
        .into_iter()
        .map(|e| {
            let part = slab([0.62, 0.20, 0.09 + 0.004 * e], [e * 0.20, 0.0, 0.0], metal);
            tipped(part, quat_z(-e * 0.72))
        })
        .collect()
}

/// A shield `size` high, flat at the top and pointed at the foot, with a
/// gilded rim, its back at `at` on a wall's face.
pub(in crate::catalogue::items) fn shield(
    at: [f32; 3],
    size: f32,
    field: Coat,
    (charge, metal): (Charge, Coat),
) -> Vec<Generator> {
    let plate = |[wide, tall, thick]: [f32; 3], z: f32, coat: Coat| {
        let mut common = PrimCommon::with_material(coat.into());
        common.torture.taper_bottom = Fp2([0.96, 0.0]);
        common.torture.bulge = Fp2([0.42, 0.0]);
        prim(
            GeneratorKind::Cuboid {
                size: Fp3([wide, tall, thick]),
                common,
            },
            [0.0, 0.0, z],
            id_quat(),
        )
    };
    let mut parts = vec![
        plate([0.66, 1.0, 0.07], -0.02, Coat::Gold),
        plate([0.58, 0.90, 0.09], -0.035, field),
    ];
    parts.extend(carried(
        charge.of(metal),
        [0.0, 0.08, -0.075],
        id_quat(),
        0.50,
    ));
    carried(parts, at, id_quat(), size)
}

/// A gonfalon hanging from its bar: a cloth with a border and three dagged
/// tails, `wide` and `tall` over all, its bar's middle at the origin.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Gonfalon {
    pub wide: f32,
    pub tall: f32,
    pub field: Coat,
    pub border: Coat,
    pub charge: Charge,
    pub metal: Coat,
}

impl Gonfalon {
    /// The cloth, without its bar.
    pub fn cloth(&self) -> Vec<Generator> {
        let (wide, tall) = (self.wide, self.tall);
        let body = tall * 0.76;
        let ripple = wide * 0.035;
        let mut parts = vec![
            drape(
                [wide, body, 0.026],
                [0.0, -body / 2.0, 0.0],
                ripple,
                self.field,
            ),
            slab(
                [wide * 1.011 + 0.04, tall * 0.035, 0.066],
                [0.0, -0.03, 0.0],
                self.border,
            ),
        ];
        for e in [-1.0, 1.0] {
            parts.push(drape(
                [wide * 0.075, body + 0.01, 0.040],
                [e * wide * 0.468, -body / 2.0, 0.0],
                ripple,
                self.border,
            ));
        }
        parts.push(slab(
            [wide * 1.011 + 0.025, tall * 0.03, 0.058],
            [0.0, -body, 0.0],
            self.border,
        ));
        for i in 0..3 {
            let x = (i as f32 - 1.0) * wide / 3.0;
            let coat = if i == 1 { self.border } else { self.field };
            let mut common = PrimCommon::with_material(coat.into());
            common.torture.taper_bottom = Fp2([0.94, 0.0]);
            let size = [wide / 3.0 - 0.012, tall - body, 0.026];
            parts.push(prim(
                GeneratorKind::Cuboid {
                    size: Fp3(size),
                    common,
                },
                [x, -(body + tall) / 2.0, 0.0],
                id_quat(),
            ));
            parts.push(boss(
                [wide * 0.035; 3],
                [6, 8],
                [x, -tall - wide * 0.02, 0.0],
                Coat::Gold,
            ));
        }
        parts.extend(carried(
            self.charge.of(self.metal),
            [0.0, -body * 0.52, 0.0],
            id_quat(),
            wide * 0.70,
        ));
        parts
    }

    /// The cloth on its gilded bar, hung at `at` from an iron peg in the
    /// wall up to 0.22 behind it.
    pub fn hung(&self, at: [f32; 3]) -> Vec<Generator> {
        let peg = slab([0.045, 0.05, 0.25], [0.0, 0.015, 0.115], Coat::Iron);
        let mut parts = vec![self.bar(), peg];
        parts.extend(self.knobs());
        parts.extend(self.cloth());
        carried(parts, at, id_quat(), 1.0)
    }

    /// The cloth on its bar at `at`, swinging in the wind.
    pub fn swinging(&self, at: [f32; 3], swing: f32) -> Generator {
        // A hub stands axis-aligned: a small knob the bar runs through.
        let hub = cushion([0.05; 3], [0.4; 2], [6, 8], at, Coat::Gold);
        let mut parts = vec![self.bar()];
        parts.extend(self.knobs());
        parts.extend(self.cloth());
        turning(
            hub,
            [1.0, 0.0, 0.0],
            windblown(swing),
            carried(parts, at, id_quat(), 1.0),
        )
    }

    fn bar(&self) -> Generator {
        let half = self.wide / 2.0 + 0.10;
        limb(
            &[[-half, 0.0, 0.0, 0.028], [half, 0.0, 0.0, 0.028]],
            [8, 2],
            Coat::Oak,
        )
    }

    fn knobs(&self) -> Vec<Generator> {
        let half = self.wide / 2.0 + 0.12;
        [-half, half]
            .map(|x| boss([0.055; 3], [8, 10], [x, 0.0, 0.0], Coat::Gold))
            .to_vec()
    }
}

/// A gilded vane that turns in the wind on a spindle at `foot`: a swallow-
/// tailed flag of metal, `size` long, with an arrow's head before it.
pub(in crate::catalogue::items) fn weathervane(foot: [f32; 3], size: f32) -> Generator {
    let up = |y: f32, z: f32| plus(foot, [0.0, y * size, z * size]);
    let hub = drum(0.045 * size, 0.62 * size, 6, up(0.31, 0.0), Coat::Gold);
    let mut parts = vec![
        slab(
            [0.035 * size, 0.34 * size, 0.42 * size],
            up(0.40, 0.23),
            Coat::Gold,
        ),
        boss([0.075 * size; 3], [6, 10], up(0.66, 0.0), Coat::Gold),
    ];
    for (y, z) in [(0.505, 0.60), (0.295, 0.60)] {
        let mut tail = PrimCommon::with_material(Coat::Gold.into());
        tail.torture.taper = Fp2([0.0, 0.92]);
        parts.push(tipped(
            prim(
                GeneratorKind::Cuboid {
                    size: Fp3([0.024 * size, 0.34 * size, 0.13 * size]),
                    common: tail,
                },
                up(y, z),
                id_quat(),
            ),
            quat_x(PI / 2.0),
        ));
    }
    parts.push(tipped(
        cushion(
            [0.03 * size, 0.13 * size, 0.09 * size],
            [1.6, 1.0],
            [6, 8],
            up(0.40, -0.165),
            Coat::Gold,
        ),
        quat_x(PI / 2.0),
    ));
    turning(hub, [0.0, 1.0, 0.0], vane([0.0, 0.0, 1.0]), parts)
}

/// A long pennon that streams downwind from a gilded spear at `foot`, in two
/// colours.
pub(in crate::catalogue::items) fn pennon(
    foot: [f32; 3],
    [tall, long]: [f32; 2],
    colors: [Coat; 2],
) -> Generator {
    let hub = drum(
        0.030,
        tall + 0.24,
        8,
        plus(foot, [0.0, tall / 2.0, 0.0]),
        Coat::Gold,
    );
    let mut parts = Vec::new();
    for (i, coat) in colors.into_iter().enumerate() {
        let e = if i == 0 { 1.0 } else { -1.0 };
        // Two long tails, each waving its own way.
        let at = |t: f32, y: f32, x: f32| plus(foot, [x, tall * (0.5 + e * y), long * t]);
        let stations = [
            (0.0, 0.25, 0.0, 0.25),
            (0.16, 0.25, 0.05, 0.25),
            (0.36, 0.24, -0.04, 0.215),
            (0.58, 0.27, 0.06, 0.165),
            (0.80, 0.33, -0.05, 0.095),
            (1.0, 0.40, 0.03, 0.004),
        ];
        parts.push(ribbon(
            &stations.map(|(t, y, x, half)| (at(t, y, x * long * 0.5), half * tall)),
            coat,
        ));
    }
    let tip = plus(foot, [0.0, tall + 0.10, 0.0]);
    parts.push(boss([0.055; 3], [8, 10], tip, Coat::Gold));
    parts.push(cushion(
        [0.075, 0.20, 0.022],
        [1.5, 1.0],
        [8, 10],
        plus(tip, [0.0, 0.20, 0.0]),
        Coat::Gold,
    ));
    turning(hub, [0.0, 1.0, 0.0], vane([0.0, 0.0, 1.0]), parts)
}

/// A strip of cloth on edge through points in the plane of X and Z, each
/// with half its height there: a spine squashed to a cloth's thickness.
fn ribbon(stations: &[([f32; 3], f32)], coat: Coat) -> Generator {
    // Squashed on X, so its waves are drawn as much larger.
    const FLAT: f32 = 0.09;
    let points: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&([x, y, z], half)| ([x / FLAT, y, z], half.max(0.01)))
        .collect();
    let mut part = prim(spine(&points, 8, 4, coat.into()), [0.0; 3], id_quat());
    part.transform.scale = Fp3([FLAT, 1.0, 1.0]);
    part
}

/// A sun with a gilded face and straight and waved rays by turns, a metre
/// across, facing the front.
pub(in crate::catalogue::items) fn sun(gold: Coat, rays: usize) -> Vec<Generator> {
    let mut parts = vec![boss([0.27, 0.27, 0.07], [10, 24], [0.0; 3], gold)];
    for (i, turn) in turns(rays) {
        let waved = i % 2 == 1;
        let on = |t: f32, out: f32| [out * (turn + t).cos(), out * (turn + t).sin()];
        let wave = if waved { 0.09 } else { 0.0 };
        let [a, b, c, d] = [
            on(0.0, 0.25),
            on(wave, 0.33),
            on(-wave, 0.41),
            on(0.0, 0.50),
        ];
        let half = 0.75 * TAU * 0.25 / rays as f32 / 2.0;
        parts.push(leaf(
            &[
                [a[0], a[1], half],
                [b[0], b[1], half * 0.9],
                [c[0], c[1], half * 0.6],
                [d[0], d[1], 0.002],
            ],
            0.7,
            [6, 4],
            gold,
        ));
    }
    parts
}
