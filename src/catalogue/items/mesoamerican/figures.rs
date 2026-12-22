//! What the painted city is adorned with (#972): feathers and crests,
//! skulls, feathered serpents, the sun, and the jars and maize of its
//! houses.
//!
//! Like all the kit's parts these face the front (-Z), and none is solid.

use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    blade, blob_box, blob_ellipsoid, blob_group, id_quat, lathe, planted, plus, prim, quat_mul,
    quat_y, quat_z, spine, turns,
};
use crate::pds::{Fp3, Fp4, Generator, SovereignMaterialSettings};

use super::coats::Coat;
use super::masonry::{
    boss, carried, cushion, cut_round, disc, drum, limb, slab, thrown, tipped, tooth, worn,
};

// ---------------------------------------------------------------------------
// Feathers
// ---------------------------------------------------------------------------

/// How wide a feather is along its length: shares of its length and of its
/// widest.
pub(super) type Outline = &'static [[f32; 2]];
/// A tail feather: widest near its tip.
const TAIL: Outline = &[
    [0.0, 0.30],
    [0.22, 0.52],
    [0.55, 0.92],
    [0.80, 1.0],
    [0.94, 0.70],
    [1.0, 0.12],
];
/// A sun's ray: widest at its foot.
pub(super) const RAY: Outline = &[[0.0, 1.0], [0.25, 0.95], [0.6, 0.55], [1.0, 0.05]];
/// A short breast feather, and one that lies against a body.
pub(super) const BREAST: Outline = &[
    [0.0, 0.5],
    [0.3, 0.8],
    [0.6, 1.0],
    [0.85, 0.75],
    [1.0, 0.12],
];

/// One feather, or a ray: a flat blade standing in the plane of X and Y.
#[derive(Clone, Copy)]
pub(super) struct Plume {
    pub foot: [f32; 3],
    /// How far it leans from upright, positive toward -X.
    pub lean: f32,
    /// How long it is, and half how wide.
    pub long: f32,
    pub half: f32,
    /// How thick it is, as a share of its width.
    pub thick: f32,
    /// How far its tip is bent, along Z.
    pub bend: f32,
    pub outline: Outline,
    /// Sides, and rings from station to station.
    pub mesh: [u32; 2],
}

/// A crest's feather; the smaller ones are drawn from it.
pub(super) const PLUME: Plume = Plume {
    foot: [0.0; 3],
    lean: 0.0,
    long: 1.0,
    half: 0.1,
    thick: 0.22,
    bend: 0.0,
    outline: TAIL,
    mesh: [8, 4],
};

impl Plume {
    /// It is authored four times too large and scaled back, so that its tip
    /// can be thinner than a spine's thinnest.
    pub fn of(self, coat: impl Into<SovereignMaterialSettings>) -> Generator {
        const LARGER: f32 = 4.0;
        let points: Vec<([f32; 3], f32)> = self
            .outline
            .iter()
            .map(|&[t, wide]| {
                let station = [0.0, self.long * t * LARGER, self.bend * t * t * LARGER];
                (station, (self.half * wide * self.thick * LARGER).max(0.01))
            })
            .collect();
        let [sides, rings] = self.mesh;
        let mut feather = prim(
            spine(&points, sides, rings, coat.into()),
            self.foot,
            quat_z(self.lean),
        );
        feather.transform.scale = Fp3([1.0 / (self.thick * LARGER), 1.0 / LARGER, 1.0 / LARGER]);
        feather
    }
}

/// A fan of feathers, the longest in the middle.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Crest {
    /// What it fans out from, and how far from there its feathers start.
    pub at: [f32; 3],
    pub hub: f32,
    /// How many there are, how long the middle one is and half how wide.
    pub feathers: usize,
    pub long: f32,
    pub half: f32,
    /// How far the outermost lean, and how far each tip is bent along Z.
    pub spread: f32,
    pub bend: f32,
}

impl Crest {
    /// The crest in `coats`, by turns.
    pub fn of(self, coats: &[Coat]) -> Vec<Generator> {
        (0..self.feathers)
            .map(|i| {
                let u = 2.0 * i as f32 / (self.feathers - 1) as f32 - 1.0;
                let lean = -u * self.spread;
                // No two neighbours in one plane.
                let foot = [
                    -self.hub * lean.sin(),
                    self.hub * lean.cos(),
                    0.004 * (i % 2) as f32,
                ];
                Plume {
                    foot: plus(self.at, foot),
                    lean,
                    long: self.long * (1.0 - 0.22 * u * u),
                    half: self.half,
                    bend: self.bend,
                    ..PLUME
                }
                .of(coats[i % coats.len()])
            })
            .collect()
    }
}

/// A pole `tall` with a feathered head, a gold knob and a painted disc.
pub(super) fn standard(foot: [f32; 3], tall: f32, badge: Coat) -> Vec<Generator> {
    let up = |y: f32, z: f32| plus(foot, [0.0, y, z]);
    let mut parts = vec![
        drum(0.055, tall, 8, up(tall / 2.0, 0.0), Coat::Timber(0.08)),
        boss([0.13; 3], [8, 12], up(tall + 0.05, 0.0), Coat::Gold),
        disc(0.24, 0.06, 18, up(tall - 0.42, -0.06), badge),
        disc(0.12, 0.05, 14, up(tall - 0.42, -0.10), Coat::OchrePaint),
    ];
    let crest = Crest {
        at: up(tall + 0.08, 0.0),
        hub: 0.05,
        feathers: 5,
        long: 0.62,
        half: 0.085,
        spread: 1.0,
        bend: 0.0,
    };
    parts.extend(crest.of(&[Coat::Scarlet, Coat::OchrePaint, Coat::Teal]));
    parts
}

// ---------------------------------------------------------------------------
// The dead, the serpent and the sun
// ---------------------------------------------------------------------------

/// A skull and the dark of its sockets, looking to the front.
pub(super) fn skull(at: [f32; 3], turn: Fp4, size: f32) -> Vec<Generator> {
    let bone = vec![
        blob_ellipsoid([0.0, 0.03, 0.02], [0.125, 0.120, 0.145], 0.03),
        blob_ellipsoid([0.0, -0.050, -0.075], [0.092, 0.055, 0.065], 0.04),
        blob_ellipsoid([0.0, -0.120, -0.082], [0.062, 0.045, 0.055], 0.03),
    ];
    let mut dark = Vec::new();
    for side in [1.0, -1.0] {
        let mut socket = blob_ellipsoid([side * 0.047, -0.006, -0.108], [0.034, 0.036, 0.024], 0.0);
        socket.rotation = quat_y(-side * 0.35);
        dark.push(socket);
    }
    dark.push(blob_ellipsoid(
        [0.0, -0.066, -0.128],
        [0.013, 0.022, 0.016],
        0.0,
    ));
    dark.push(blob_box([0.0, -0.118, -0.124], [0.036, 0.01, 0.016], 0.0));
    let parts = [(bone, 15, Coat::Bone), (dark, 12, Coat::Dark)]
        .map(|(elements, cells, coat)| {
            let kind = blob_group(elements, cells, coat.into());
            prim(kind, [0.0; 3], id_quat())
        })
        .to_vec();
    carried(parts, at, turn, size)
}

/// The head of a feathered serpent, looking to the front from a neck at the
/// origin.
#[derive(Clone, Copy)]
pub(super) struct SerpentHead {
    /// The feathers of its ruff.
    pub ruff: usize,
    /// The skin's sample cells along its longest side.
    pub cells: u32,
    /// Teeth on each side behind its fangs, and whether its tongue hangs out.
    pub teeth: usize,
    pub tongue: bool,
}

/// A large one; the smaller ones are drawn from it.
pub(super) const SERPENT: SerpentHead = SerpentHead {
    ruff: 9,
    cells: 26,
    teeth: 3,
    tongue: true,
};

impl SerpentHead {
    /// Its parts, `size` times a head 0.8 m long, turned by `turn` and set
    /// with its neck at `at`.
    pub fn at(self, at: [f32; 3], turn: Fp4, size: f32) -> Vec<Generator> {
        let skin = vec![
            blob_ellipsoid([0.0, 0.10, 0.02], [0.21, 0.20, 0.24], 0.06),
            blob_ellipsoid([0.0, 0.12, -0.30], [0.17, 0.105, 0.28], 0.07),
            blob_ellipsoid([0.0, 0.20, -0.53], [0.115, 0.10, 0.09], 0.05),
            blob_ellipsoid([0.125, 0.235, -0.10], [0.070, 0.055, 0.13], 0.03),
            blob_ellipsoid([-0.125, 0.235, -0.10], [0.070, 0.055, 0.13], 0.03),
            blob_ellipsoid([0.0, -0.13, -0.20], [0.15, 0.060, 0.30], 0.06),
        ];
        let mut parts = vec![
            prim(
                blob_group(skin, self.cells, Coat::Green.into()),
                [0.0; 3],
                id_quat(),
            ),
            // The red of its mouth.
            cushion(
                [0.150, 0.075, 0.30],
                [0.9; 2],
                [8, 14],
                [0.0, -0.015, -0.22],
                Coat::RedPaint,
            ),
        ];
        for x in [-1.0, 1.0] {
            parts.push(boss(
                [0.050; 3],
                [8, 12],
                [x * 0.165, 0.175, -0.155],
                Coat::OchrePaint,
            ));
            parts.push(boss(
                [0.024, 0.032, 0.024],
                [6, 10],
                [x * 0.200, 0.180, -0.175],
                Coat::Obsidian,
            ));
            let nostril = [
                [x * 0.05, 0.265, -0.52, 0.030],
                [x * 0.085, 0.32, -0.545, 0.030],
                [x * 0.125, 0.31, -0.52, 0.022],
                [x * 0.12, 0.27, -0.50, 0.012],
            ];
            parts.push(limb(&nostril, [7, 3], Coat::Green));
            let fang = [
                [x * 0.105, 0.055, -0.50, 0.028],
                [x * 0.110, -0.03, -0.535, 0.022],
                [x * 0.105, -0.10, -0.52, 0.01],
            ];
            parts.push(limb(&fang, [7, 3], Coat::Bone));
            for i in 0..self.teeth {
                let i = i as f32;
                parts.push(tooth(
                    0.022,
                    0.075,
                    6,
                    [x * (0.135 + 0.006 * i), 0.012, -0.38 + 0.12 * i],
                    Coat::Bone,
                ));
            }
        }
        if self.tongue {
            let tongue = [
                [0.0, -0.05, -0.40, 0.034],
                [0.0, -0.075, -0.60, 0.028],
                [0.0, -0.16, -0.72, 0.020],
                [0.0, -0.25, -0.74, 0.01],
            ];
            parts.push(limb(&tongue, [7, 3], Coat::Scarlet));
        }
        const RUFF: [Coat; 3] = [Coat::Teal, Coat::OchrePaint, Coat::Scarlet];
        for i in 0..self.ruff {
            let lean = (2.0 * i as f32 / (self.ruff - 1) as f32 - 1.0) * 2.15;
            parts.push(
                Plume {
                    foot: [-0.15 * lean.sin(), 0.07 + 0.15 * lean.cos(), 0.12],
                    lean,
                    long: if i % 2 == 1 { 0.36 } else { 0.42 },
                    half: 0.075,
                    thick: 0.3,
                    bend: 0.18,
                    mesh: [6, 3],
                    ..PLUME
                }
                .of(RUFF[i % RUFF.len()]),
            );
        }
        carried(parts, at, turn, size)
    }
}

/// A feathered serpent along `path`, from its tail to its neck, `thick` in
/// front of the tail and at the neck; its head, `size` times the usual,
/// looks to the front.
pub(super) fn serpent(
    path: &[[f32; 3]],
    [thin, thick]: [f32; 2],
    sides: u32,
    head: SerpentHead,
    size: f32,
) -> Vec<Generator> {
    let last = path.len() - 1;
    let stations: Vec<[f32; 4]> = path
        .iter()
        .enumerate()
        .map(|(i, &[x, y, z])| {
            let t = i as f32 / last as f32;
            let girth = if i > 0 {
                thin + (thick - thin) * t.powf(0.8)
            } else {
                0.03
            };
            [x, y, z, girth]
        })
        .collect();
    let mut parts = vec![limb(&stations, [sides, 3], Coat::Green)];
    let neck = plus(path[last], [0.0, -0.10 * size, -0.02]);
    parts.extend(head.at(neck, id_quat(), size));
    parts
}

/// The rain god's mask, `size` times 1.46 m wide, looking to the front from
/// `at`, its middle: scrolled brows over round eyes, a row of teeth, a flare
/// at either ear and the long nose that curls up before them.
pub(in crate::catalogue::items) fn rain_god(at: [f32; 3], size: f32) -> Vec<Generator> {
    let mut parts = vec![worn([1.46, 1.10, 0.34], 0.05, [0.0; 3], Coat::Blue)];
    for e in [-1.0, 1.0] {
        let mut stone = |half: [f32; 3], square: f32, mesh: [u32; 2], at: [f32; 3], coat: Coat| {
            parts.push(cushion(
                half,
                [square; 2],
                mesh,
                [e * at[0], at[1], at[2]],
                coat,
            ));
        };
        stone(
            [0.24, 0.21, 0.10],
            0.45,
            [8, 14],
            [0.36, 0.13, -0.18],
            Coat::LimePaint,
        );
        stone(
            [0.115, 0.125, 0.08],
            1.0,
            [8, 12],
            [0.34, 0.09, -0.26],
            Coat::Obsidian,
        );
        stone(
            [0.13, 0.24, 0.12],
            0.4,
            [8, 14],
            [0.70, -0.10, -0.10],
            Coat::OchrePaint,
        );
        stone(
            [0.07, 0.12, 0.08],
            0.6,
            [8, 12],
            [0.70, -0.10, -0.20],
            Coat::BluePaint,
        );
        let brow = [
            [e * 0.10, 0.30, -0.20, 0.055],
            [e * 0.34, 0.42, -0.22, 0.070],
            [e * 0.60, 0.34, -0.20, 0.060],
            [e * 0.66, 0.16, -0.18, 0.045],
            [e * 0.58, 0.08, -0.18, 0.03],
        ];
        parts.push(limb(&brow, [8, 3], Coat::RedPaint));
    }
    parts.push(cushion(
        [0.46, 0.17, 0.09],
        [0.35; 2],
        [8, 16],
        [0.0, -0.36, -0.16],
        Coat::RedPaint,
    ));
    for i in 0..6 {
        let long = if i % 5 == 0 { 0.17 } else { 0.13 };
        let along = -0.325 + 0.13 * i as f32;
        parts.push(slab([0.095, long, 0.09], [along, -0.30, -0.23], Coat::Bone));
    }
    let nose = [
        [0.0, 0.10, -0.14, 0.13],
        [0.0, 0.02, -0.34, 0.125],
        [0.0, -0.12, -0.55, 0.115],
        [0.0, -0.10, -0.78, 0.10],
        [0.0, 0.08, -0.88, 0.085],
        [0.0, 0.22, -0.80, 0.065],
        [0.0, 0.22, -0.68, 0.04],
    ];
    parts.push(limb(&nose, [10, 4], Coat::LimePaint));
    parts.push(boss(
        [0.10, 0.10, 0.05],
        [6, 12],
        [0.0, 0.36, -0.19],
        Coat::OchrePaint,
    ));
    carried(parts, at, id_quat(), size)
}

/// The sun, a face of beaten gold among its rays, its disc of `radius`.
pub(super) fn sun(at: [f32; 3], radius: f32) -> Vec<Generator> {
    let r = radius;
    let on = |x: f32, y: f32, z: f32| plus(at, [x, y, z]);
    let mut parts = Vec::new();
    for (i, turn) in turns(12) {
        let turn = turn + FRAC_PI_2;
        let (long, half, coat) = if i % 2 == 0 {
            (0.95, 0.20, Coat::Gold)
        } else {
            (0.62, 0.15, Coat::OchrePaint)
        };
        parts.push(
            Plume {
                foot: on(0.70 * r * turn.cos(), 0.70 * r * turn.sin(), 0.02),
                lean: turn - FRAC_PI_2,
                long: r * long,
                half: r * half,
                thick: 0.35,
                outline: RAY,
                mesh: [6, 3],
                ..PLUME
            }
            .of(coat),
        );
    }
    parts.push(disc(r, 0.14, 30, at, Coat::OchrePaint));
    parts.push(disc(
        r * 0.84,
        0.12,
        28,
        on(0.0, 0.0, -0.05),
        Coat::BluePaint,
    ));
    let face = [r * 0.62, r * 0.66, r * 0.24];
    parts.push(cushion(
        face,
        [0.8; 2],
        [14, 22],
        on(0.0, 0.0, -0.10),
        Coat::Gold,
    ));
    // What stands on the face, `deep` in radii before its middle.
    let front = |x: f32, y: f32, deep: f32| on(x * r, y * r, -0.10 - r * deep);
    let stroke = |points: &[[f32; 4]]| -> Vec<[f32; 4]> {
        points
            .iter()
            .map(|&[x, y, deep, thick]| {
                let [x, y, z] = front(x, y, deep);
                [x, y, z, thick * r]
            })
            .collect()
    };
    for e in [-1.0, 1.0] {
        let eye = [r * 0.13, r * 0.095, r * 0.08];
        parts.push(boss(
            eye,
            [8, 12],
            front(e * 0.24, 0.15, 0.215),
            Coat::Obsidian,
        ));
        let glint = [r * 0.05, r * 0.05, r * 0.04];
        parts.push(boss(
            glint,
            [6, 8],
            front(e * 0.24, 0.15, 0.285),
            Coat::LimePaint,
        ));
        let brow = stroke(&[
            [e * 0.07, 0.30, 0.225, 0.034],
            [e * 0.25, 0.345, 0.21, 0.046],
            [e * 0.43, 0.23, 0.16, 0.03],
        ]);
        parts.push(limb(&brow, [6, 3], Coat::RedPaint));
    }
    let nose = stroke(&[
        [0.0, 0.18, 0.22, 0.045],
        [0.0, 0.0, 0.30, 0.07],
        [0.0, -0.10, 0.29, 0.09],
    ]);
    parts.push(limb(&nose, [8, 3], Coat::Gold));
    let mouth = [r * 0.21, r * 0.085, r * 0.07];
    parts.push(boss(mouth, [8, 12], front(0.0, -0.27, 0.19), Coat::Dark));
    parts.push(tongue(
        front(0.0, -0.26, 0.19),
        &[
            [0.0, 0.0, 0.05],
            [0.12, -0.14, 0.055],
            [0.13, -0.39, 0.04],
            [0.09, -0.55, 0.014],
        ]
        .map(|station| station.map(|length| length * r)),
    ));
    parts
}

/// A tongue that hangs out of a mouth at `at`, through stations of how far
/// out, how high and half how thick.
pub(super) fn tongue(at: [f32; 3], run: &[[f32; 3]]) -> Generator {
    let tongue = blade(-FRAC_PI_2, run, 2.4, [8, 3], Coat::RedPaint.into());
    planted(tongue, at, id_quat())
}

/// An ear's flare: a round one of `radius` that stands `deep` out of its
/// back along `turn`'s up.
pub(super) fn flare(at: [f32; 3], turn: Fp4, [radius, deep]: [f32; 2], coat: Coat) -> Generator {
    let outline = [
        (0.0, 0.0),
        (radius, 0.0),
        (radius, deep * 0.65),
        (radius * 0.5, deep),
        (radius * 0.5, deep * 0.5),
        (0.0, deep * 0.5),
    ];
    tipped(cut_round(&outline, 18, at, coat), turn)
}

// ---------------------------------------------------------------------------
// Jars and maize
// ---------------------------------------------------------------------------

/// A round-bellied jar.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Jar {
    pub foot: [f32; 3],
    pub radius: f32,
    pub height: f32,
    /// How wide its neck and its lip are, as shares of its radius.
    pub neck: f32,
    pub lip: f32,
}

/// A plain one; the others are drawn from it.
pub(in crate::catalogue::items) const JAR: Jar = Jar {
    foot: [0.0; 3],
    radius: 0.3,
    height: 0.5,
    neck: 0.45,
    lip: 0.60,
};

impl Jar {
    fn outline(&self) -> [(f32, f32); 11] {
        [
            (0.30, 0.0),
            (0.62, 0.06),
            (0.93, 0.26),
            (1.0, 0.42),
            (0.88, 0.62),
            (0.58, 0.78),
            (self.neck, 0.86),
            (self.lip, 1.0),
            (self.lip * 0.86, 0.99),
            (self.neck * 0.82, 0.86),
            (0.0, 0.80),
        ]
        .map(|(r, h)| (r * self.radius, h * self.height))
    }

    /// How wide its outside is at the height `y` over its foot.
    fn girth(&self, y: f32) -> f32 {
        self.outline()
            .windows(2)
            .find(|pair| (pair[0].1..=pair[1].1).contains(&y))
            .map_or(self.radius, |pair| {
                let [(low, from), (high, to)] = [pair[0], pair[1]];
                low + (high - low) * (y - from) / (to - from)
            })
    }

    /// The jar in `clay`, belted with paint: from where to where up its
    /// height, and in what.
    pub fn of(
        self,
        clay: impl Into<SovereignMaterialSettings>,
        belts: &[(f32, f32, SovereignMaterialSettings)],
    ) -> Vec<Generator> {
        let mut parts = vec![thrown(&self.outline(), 20, self.foot, clay)];
        for (from, to, paint) in belts {
            let skin: Vec<(f32, f32)> = (0..=4)
                .map(|i| {
                    let y = self.height * (from + (to - from) * i as f32 / 4.0);
                    (self.girth(y) + 0.010, y)
                })
                .collect();
            let mut belt = vec![(skin[0].0 - 0.02, skin[0].1)];
            belt.extend(&skin);
            belt.push((skin[4].0 - 0.02, skin[4].1));
            parts.push(thrown(&belt, 20, self.foot, paint.clone()));
        }
        parts
    }
}

/// A cob of maize, lying along `turn` and tilted up by `tilt`.
pub(in crate::catalogue::items) fn cob(
    at: [f32; 3],
    turn: f32,
    tilt: f32,
    size: f32,
    grain: SovereignMaterialSettings,
) -> Generator {
    let outline = [
        (0.0, -0.13),
        (0.034, -0.11),
        (0.044, -0.04),
        (0.040, 0.06),
        (0.018, 0.13),
        (0.0, 0.14),
    ]
    .map(|(r, h)| (r * size, h * size));
    prim(
        lathe(&outline, 8, true, grain),
        at,
        quat_mul(quat_y(turn), quat_z(FRAC_PI_2 + tilt)),
    )
}

/// A cob of maize hung up to dry.
pub(super) fn hung_cob(at: [f32; 3], grain: SovereignMaterialSettings) -> Generator {
    let outline = [
        (0.0, -0.15),
        (0.036, -0.12),
        (0.046, -0.04),
        (0.040, 0.06),
        (0.016, 0.13),
        (0.0, 0.14),
    ];
    thrown(&outline, 7, at, grain)
}
