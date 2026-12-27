//! The plain things of the places to find (#2120): what somebody without a
//! workshop sets up out of a world's own stone and wood, and a few things
//! nobody would expect to meet on a hill.
//!
//! Each is a handful of parts, a kilobyte or two: a world's own Catalogue
//! pieces are what stands out among them, and those weigh ten times as much.
//! All stand on nought, and what has a front has it at -Z.

use crate::making::light::{Lamp, lit};
use crate::making::{id_quat, plus, prim, quat_mul, turned};
use crate::pds::generator::{AlphaModeKind, GeneratorKind, SignSource};
use crate::pds::sign_words::SignWords;
use crate::pds::{
    Fp, Fp2, Fp3, Fp4, Generator, PrimCommon, SovereignMaterialSettings, SovereignPlankConfig,
    SovereignRockConfig, SovereignTextureConfig, TortureParams,
};
use crate::room::land::Roll;

/// The colours a world's plain things have.
#[derive(Clone, Copy, Debug)]
pub struct Coats {
    /// Its rock, light and dark.
    pub stone: [f32; 3],
    pub gap: [f32; 3],
    pub wood: [f32; 3],
    /// What is painted: a door, a cloth, a flag.
    pub paint: [f32; 3],
    /// What its lamps shine in, and their form.
    pub glow: [f32; 3],
    pub light: Light,
    /// What its words stand on.
    pub bearer: Bearer,
}

/// A turn about an axis, 0 to 2, by libm (#1132).
fn about(axis: usize, angle: f32) -> Fp4 {
    let half = angle * 0.5;
    let mut turn = [0.0, 0.0, 0.0, libm::cosf(half)];
    turn[axis] = libm::sinf(half);
    Fp4(turn)
}

pub fn yaw(angle: f32) -> Fp4 {
    about(1, angle)
}

impl Coats {
    fn rock(&self) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            base_color: Fp3(self.stone),
            roughness: Fp(0.95),
            uv_scale: Fp(1.5),
            texture: SovereignTextureConfig::Rock(SovereignRockConfig {
                color_light: Fp3(self.stone),
                color_dark: Fp3(self.gap),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    fn timber(&self) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            base_color: Fp3(self.wood),
            roughness: Fp(0.85),
            texture: SovereignTextureConfig::Plank(SovereignPlankConfig {
                color_wood_light: Fp3(self.wood),
                color_wood_dark: Fp3(self.wood.map(|c| c * 0.55)),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    fn gilt(&self) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            base_color: Fp3([0.86, 0.62, 0.24]),
            roughness: Fp(0.35),
            metallic: Fp(0.75),
            ..Default::default()
        }
    }

    fn painted(&self, color: [f32; 3]) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            base_color: Fp3(color),
            roughness: Fp(0.7),
            ..Default::default()
        }
    }
}

/// What shines, day and night.
fn shining(color: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        emission_color: Fp3(color),
        emission_strength: Fp(strength),
        roughness: Fp(0.4),
        ..Default::default()
    }
}

fn coat(material: SovereignMaterialSettings, solid: bool) -> PrimCommon {
    PrimCommon {
        solid,
        material,
        ..Default::default()
    }
}

fn block(size: [f32; 3], at: [f32; 3], material: SovereignMaterialSettings) -> Generator {
    let kind = GeneratorKind::Cuboid {
        size: Fp3(size),
        common: coat(material, true),
    };
    prim(kind, at, id_quat())
}

fn drum(radius: f32, high: f32, at: [f32; 3], material: SovereignMaterialSettings) -> Generator {
    let kind = GeneratorKind::Cylinder {
        radius: Fp(radius),
        height: Fp(high),
        resolution: 14,
        common: coat(material, true),
    };
    prim(kind, at, id_quat())
}

fn ball(radius: f32, at: [f32; 3], material: SovereignMaterialSettings) -> Generator {
    let kind = GeneratorKind::Sphere {
        radius: Fp(radius),
        resolution: 3,
        common: coat(material, false),
    };
    prim(kind, at, id_quat())
}

fn turn(mut part: Generator, by: Fp4) -> Generator {
    part.transform.rotation = quat_mul(by, part.transform.rotation);
    part
}

/// `part` lit as `lamp`, by day as by night.
fn burning(part: Generator, lamp: Lamp) -> Generator {
    let mut part = lit(part, lamp);
    if let Some(light) = &mut part.light {
        light.dusk_to_dawn = false;
    }
    part
}

/// `parts` as one thing about a part that lies in the ground: what its
/// placement stands on nought.
fn whole(parts: Vec<Generator>, coats: &Coats) -> Generator {
    let mut root = block([0.3, 0.1, 0.3], [0.0, -0.25, 0.0], coats.painted(coats.gap));
    let up = [0.0, 0.25, 0.0];
    root.children = parts
        .into_iter()
        .map(|mut part| {
            part.transform.translation = Fp3(plus(part.transform.translation.0, up));
            part
        })
        .collect();
    root
}

/// A stone as the sea stacks are hewn: faceted, twisted, narrower at its top.
fn hewn(
    radius: f32,
    stretch: [f32; 3],
    at: [f32; 3],
    by: Fp4,
    coats: &Coats,
    roll: &mut Roll,
) -> Generator {
    let kind = GeneratorKind::Sphere {
        radius: Fp(radius),
        resolution: 1,
        common: PrimCommon {
            solid: true,
            material: coats.rock(),
            torture: TortureParams {
                twist: Fp(roll.near(0.0, 0.4)),
                taper: Fp2([roll.between(0.1, 0.35), roll.between(0.1, 0.35)]),
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut stone = prim(kind, at, by);
    stone.transform.scale = Fp3(stretch);
    stone
}

/// A slab as it was split: straight sides, a little twisted and narrower
/// towards its top.
fn split(size: [f32; 3], at: [f32; 3], by: Fp4, coats: &Coats, roll: &mut Roll) -> Generator {
    let kind = GeneratorKind::Cuboid {
        size: Fp3(size),
        common: PrimCommon {
            solid: true,
            material: coats.rock(),
            torture: TortureParams {
                twist: Fp(roll.near(0.0, 0.3)),
                taper: Fp2([roll.between(0.2, 0.5), roll.between(0.1, 0.45)]),
                ..Default::default()
            },
            ..Default::default()
        },
    };
    prim(kind, at, by)
}

/// A standing stone, `high` metres of it over the ground.
pub fn menhir(high: f32, coats: &Coats, roll: &mut Roll) -> Generator {
    let lean = about(2, roll.near(0.0, 0.08));
    let wide = high * 0.42;
    let mut parts = vec![split(
        [wide, high + 0.6, wide * 0.55],
        [0.0, high / 2.0 - 0.3, 0.0],
        lean,
        coats,
        roll,
    )];
    for side in [-1.0, 1.0] {
        let at = [side * wide * 0.72, 0.06, roll.near(0.0, wide * 0.4)];
        let size = high * roll.between(0.07, 0.12);
        parts.push(hewn(size, [1.2, 0.8, 1.0], at, id_quat(), coats, roll));
    }
    whole(parts, coats)
}

/// Round steps of stone, `radius` metres at the lowest, for something to
/// stand on: how high its top is with them.
pub fn dais(radius: f32, coats: &Coats) -> Generator {
    whole(
        (0..DAIS_STEPS)
            .map(|k| {
                let mut step = drum(
                    radius - 0.55 * k as f32,
                    DAIS_STEP * 2.0,
                    [0.0, DAIS_STEP * k as f32, 0.0],
                    coats.rock(),
                );
                if let GeneratorKind::Cylinder { resolution, .. } = &mut step.kind {
                    *resolution = 24;
                }
                step
            })
            .collect(),
        coats,
    )
}

const DAIS_STEPS: usize = 3;
const DAIS_STEP: f32 = 0.24;

/// How high the top of a [`dais`] lies (m).
pub const DAIS: f32 = DAIS_STEP * DAIS_STEPS as f32;

/// Four posts and lights strung between them, `half` metres to each side.
pub fn arbour(half: f32, coats: &Coats) -> Generator {
    let high = 3.3;
    let mut parts = Vec::new();
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        parts.push(drum(
            0.08,
            high,
            [x * half, high / 2.0, z * half],
            coats.timber(),
        ));
        // From this post to the next, hanging a little.
        let (nx, nz) = (-z, x);
        for k in 0..4 {
            let t = (k as f32 + 0.5) / 4.0;
            let hangs = 0.55 * 4.0 * t * (1.0 - t);
            let at = [
                (x + (nx - x) * t) * half,
                high - 0.1 - hangs,
                (z + (nz - z) * t) * half,
            ];
            let color = if k % 2 == 0 {
                coats.glow
            } else {
                coats.paint.map(|c| (c * 1.4).min(1.0))
            };
            let bulb = ball(0.1, at, shining(color, 2.6));
            parts.push(if k == 1 && x > 0.0 {
                burning(bulb, Lamp::Bulb { over: 3.0 })
            } else {
                bulb
            });
        }
    }
    whole(parts, coats)
}

/// Flat stones one on the other, the way walkers leave them.
pub fn cairn(high: f32, coats: &Coats, roll: &mut Roll) -> Generator {
    let count = 6;
    let mut parts = Vec::new();
    let mut top = 0.0;
    for k in 0..count {
        let share = 1.0 - k as f32 / count as f32;
        let radius = high * (0.13 + 0.24 * share);
        let flat = 0.42;
        let at = [
            roll.near(0.0, high * 0.05),
            top + radius * flat * 0.8,
            roll.near(0.0, high * 0.05),
        ];
        let by = yaw(roll.between(0.0, 6.0));
        parts.push(hewn(radius, [1.0, flat, 0.9], at, by, coats, roll));
        top += radius * flat * 1.5;
    }
    whole(parts, coats)
}

/// Two stones and one across them, a way through that leads nowhere.
pub fn trilithon(coats: &Coats, roll: &mut Roll) -> Generator {
    let mut parts: Vec<Generator> = [-1.0, 1.0]
        .into_iter()
        .map(|side| {
            split(
                [1.35, 4.2, 0.95],
                [side * 1.75, 1.75, 0.0],
                yaw(roll.near(0.0, 0.2)),
                coats,
                roll,
            )
        })
        .collect();
    let mut across = split([5.2, 0.85, 1.15], [0.0, 4.1, 0.0], id_quat(), coats, roll);
    across.transform.rotation = about(2, roll.near(0.0, 0.05));
    if let GeneratorKind::Cuboid { common, .. } = &mut across.kind {
        common.torture = Default::default();
    }
    parts.push(across);
    whole(parts, coats)
}

/// Crystals that shine from the inside, the tallest `high` metres.
pub fn crystals(high: f32, coats: &Coats, roll: &mut Roll) -> Generator {
    let mut parts = Vec::new();
    for k in 0..5 {
        let share = if k == 0 { 1.0 } else { roll.between(0.35, 0.7) };
        let long = high * share;
        let kind = GeneratorKind::Cylinder {
            radius: Fp(long * 0.15),
            height: Fp(long),
            resolution: 6,
            common: PrimCommon {
                solid: k == 0,
                material: shining(coats.glow, if k % 2 == 0 { 1.3 } else { 0.7 }),
                torture: TortureParams {
                    taper: Fp2([0.8, 0.8]),
                    ..Default::default()
                },
                ..Default::default()
            },
        };
        let round = k as f32 * 1.4 + roll.unit();
        let lean = if k == 0 { 0.06 } else { roll.between(0.3, 0.7) };
        let by = quat_mul(yaw(round), about(2, lean));
        let at = turned(by, [0.0, long * 0.46, 0.0]);
        let part = prim(kind, at, by);
        parts.push(if k == 0 {
            burning(part, Lamp::Bulb { over: 3.0 })
        } else {
            part
        });
    }
    parts.push(hewn(
        high * 0.24,
        [1.4, 0.6, 1.3],
        [0.0, 0.0, 0.0],
        id_quat(),
        coats,
        roll,
    ));
    whole(parts, coats)
}

/// What form a world's plain lights have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// A flame in a bowl on a post.
    Torch,
    /// A paper lamp that hangs from a crook.
    Lantern,
    /// A globe on a slim pole.
    Globe,
    /// A shard that floats over a stone.
    Shard,
}

/// A light on a post, `high` metres to where it shines.
pub fn torch(high: f32, coats: &Coats) -> Generator {
    let lamp = Lamp::Flame { over: high };
    let cone = |radius: f32, tall: f32, at: [f32; 3], strength: f32| {
        let kind = GeneratorKind::Cone {
            radius: Fp(radius),
            height: Fp(tall),
            resolution: 7,
            common: coat(shining(coats.glow, strength), false),
        };
        prim(kind, at, id_quat())
    };
    let iron = coats.painted([0.13, 0.12, 0.13]);
    let parts = match coats.light {
        Light::Torch => vec![
            drum(
                0.07,
                high - 0.2,
                [0.0, (high - 0.2) / 2.0, 0.0],
                coats.timber(),
            ),
            drum(0.23, 0.18, [0.0, high - 0.2, 0.0], iron),
            burning(cone(0.17, 0.55, [0.0, high + 0.12, 0.0], 3.0), lamp),
        ],
        Light::Lantern => {
            let mut lit = ball(0.24, [0.34, high - 0.1, 0.0], shining(coats.glow, 2.0));
            lit.transform.scale = Fp3([1.0, 1.25, 1.0]);
            vec![
                block(
                    [0.09, high + 0.45, 0.09],
                    [0.0, (high + 0.45) / 2.0, 0.0],
                    coats.timber(),
                ),
                block([0.62, 0.07, 0.07], [0.26, high + 0.36, 0.0], coats.timber()),
                burning(lit, Lamp::Bulb { over: high }),
            ]
        }
        Light::Globe => vec![
            drum(
                0.045,
                high,
                [0.0, high / 2.0, 0.0],
                coats.painted([0.8, 0.82, 0.84]),
            ),
            drum(0.16, 0.08, [0.0, 0.04, 0.0], iron),
            burning(
                ball(0.21, [0.0, high + 0.12, 0.0], shining(coats.glow, 2.2)),
                Lamp::Bulb { over: high },
            ),
        ],
        Light::Shard => {
            let kind = GeneratorKind::Cylinder {
                radius: Fp(0.17),
                height: Fp(0.8),
                resolution: 5,
                common: PrimCommon {
                    material: shining(coats.glow, 2.2),
                    torture: TortureParams {
                        taper: Fp2([0.85, 0.85]),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            };
            let shard = prim(kind, [0.0, high, 0.0], id_quat());
            let foot = GeneratorKind::Cylinder {
                radius: Fp(0.3),
                height: Fp(0.9),
                resolution: 5,
                common: PrimCommon {
                    solid: true,
                    material: coats.rock(),
                    torture: TortureParams {
                        taper: Fp2([0.5, 0.5]),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            };
            vec![
                prim(foot, [0.0, 0.35, 0.0], id_quat()),
                burning(shard, Lamp::Bulb { over: high }),
            ]
        }
    };
    whole(parts, coats)
}

/// A fire between stones.
pub fn hearth(coats: &Coats, roll: &mut Roll) -> Generator {
    let mut parts = Vec::new();
    for k in 0..7 {
        let round = k as f32 / 7.0 * std::f32::consts::TAU;
        let at = turned(yaw(round), [0.62, 0.06, 0.0]);
        parts.push(hewn(
            roll.between(0.15, 0.2),
            [1.1, 0.8, 1.0],
            at,
            yaw(round),
            coats,
            roll,
        ));
    }
    for k in 0..3 {
        let log = drum(0.07, 0.85, [0.0, 0.16, 0.0], coats.timber());
        let by = quat_mul(yaw(k as f32 * 1.05), about(2, 1.4));
        parts.push(turn(log, by));
    }
    let flame = GeneratorKind::Cone {
        radius: Fp(0.26),
        height: Fp(0.75),
        resolution: 7,
        common: coat(shining([1.0, 0.45, 0.1], 3.0), false),
    };
    parts.push(burning(
        prim(flame, [0.0, 0.5, 0.0], id_quat()),
        Lamp::Fire { over: 1.4 },
    ));
    whole(parts, coats)
}

/// A plank on two stones, to sit on: one looks out over its -Z.
pub fn seat(coats: &Coats, roll: &mut Roll) -> Generator {
    let mut parts = vec![block([1.9, 0.09, 0.46], [0.0, 0.47, 0.0], coats.timber())];
    for side in [-0.68, 0.68] {
        parts.push(hewn(
            0.27,
            [1.0, 0.95, 0.9],
            [side, 0.18, 0.0],
            id_quat(),
            coats,
            roll,
        ));
    }
    whole(parts, coats)
}

/// A gilt frame as large as a barn door, with nothing in it but the view.
pub fn frame(coats: &Coats) -> Generator {
    let [wide, high, thick, low] = [4.4, 3.2, 0.32, 0.9];
    let middle = low + high / 2.0;
    let mut parts = Vec::new();
    for side in [-1.0, 1.0] {
        parts.push(block(
            [thick, high + thick, 0.26],
            [side * wide / 2.0, middle, 0.0],
            coats.gilt(),
        ));
        parts.push(block(
            [wide + thick, thick, 0.26],
            [0.0, middle + side * high / 2.0, 0.0],
            coats.gilt(),
        ));
        parts.push(block(
            [0.2, low + 0.2, 0.2],
            [side * wide * 0.36, low / 2.0 - 0.1, 0.0],
            coats.timber(),
        ));
        for up in [-1.0, 1.0] {
            let at = [side * wide / 2.0, middle + up * high / 2.0, 0.0];
            parts.push(ball(0.27, at, coats.gilt()));
        }
    }
    whole(parts, coats)
}

/// A ring of stone one walks through.
pub fn moon_gate(coats: &Coats) -> Generator {
    let kind = GeneratorKind::Torus {
        minor_radius: Fp(0.36),
        major_radius: Fp(1.95),
        minor_resolution: 10,
        major_resolution: 32,
        common: coat(coats.rock(), true),
    };
    let ring = prim(kind, [0.0, 1.7, 0.0], about(0, std::f32::consts::FRAC_PI_2));
    whole(
        vec![
            ring,
            block([2.6, 0.22, 1.5], [0.0, 0.02, 0.0], coats.rock()),
        ],
        coats,
    )
}

/// A door with its frame and its mat, ajar, and no house.
pub fn door(coats: &Coats) -> Generator {
    let mut parts = vec![
        block([1.5, 0.14, 0.3], [0.0, 2.33, 0.0], coats.timber()),
        block([1.7, 0.1, 0.8], [0.0, 0.03, -0.1], coats.rock()),
        block(
            [0.95, 0.03, 0.55],
            [0.0, 0.095, -0.95],
            coats.painted([0.36, 0.25, 0.14]),
        ),
    ];
    for side in [-0.66, 0.66] {
        parts.push(block([0.15, 2.3, 0.26], [side, 1.15, 0.0], coats.timber()));
    }
    // On its hinge at the left post.
    let by = yaw(0.6);
    let [hx, hz] = [-0.57, 0.0];
    let hung = |at: [f32; 3]| plus(turned(by, at), [hx, 0.0, hz]);
    let leaf = block(
        [1.12, 2.16, 0.07],
        hung([0.57, 1.17, 0.0]),
        coats.painted(coats.paint),
    );
    parts.push(turn(leaf, by));
    for z in [-0.07, 0.07] {
        parts.push(ball(0.055, hung([1.02, 1.1, z]), coats.gilt()));
    }
    let lamp = ball(0.13, [0.0, 2.62, -0.05], shining(coats.glow, 2.2));
    parts.push(burning(lamp, Lamp::Bulb { over: 2.6 }));
    whole(parts, coats)
}

/// Steps that go up, and end.
pub fn stairs(coats: &Coats) -> Generator {
    let count = 12;
    let mut parts = Vec::new();
    for k in 0..count {
        let up = 0.3 * (k + 1) as f32;
        parts.push(block(
            [1.9, 0.16, 0.62],
            [0.0, up - 0.08, 3.0 - 0.56 * k as f32],
            coats.rock(),
        ));
    }
    let top = 0.3 * count as f32;
    let end = 3.0 - 0.56 * (count - 1) as f32;
    let lamp = ball(0.2, [0.0, top + 2.4, end - 1.4], shining(coats.glow, 2.5));
    parts.push(burning(lamp, Lamp::Beacon { over: 3.0 }));
    whole(parts, coats)
}

/// A table laid for two, its candle lit.
pub fn table(coats: &Coats) -> Generator {
    let cloth = coats.painted([0.9, 0.88, 0.82]);
    let mut parts = vec![
        drum(0.07, 0.72, [0.0, 0.36, 0.0], coats.timber()),
        drum(0.62, 0.05, [0.0, 0.75, 0.0], cloth.clone()),
        drum(0.3, 0.06, [0.0, 0.03, 0.0], coats.timber()),
        drum(0.03, 0.2, [0.0, 0.87, 0.0], cloth),
    ];
    let flame = ball(0.045, [0.0, 1.01, 0.0], shining([1.0, 0.66, 0.28], 4.0));
    parts.push(burning(flame, Lamp::Flame { over: 1.2 }));
    for side in [-1.0, 1.0] {
        parts.push(drum(0.17, 0.02, [side * 0.38, 0.785, 0.0], coats.gilt()));
        parts.push(drum(
            0.04,
            0.13,
            [side * 0.3, 0.84, 0.22 * side],
            coats.painted(coats.paint),
        ));
        parts.push(block(
            [0.46, 0.06, 0.46],
            [side * 1.08, 0.47, 0.0],
            coats.timber(),
        ));
        parts.push(block(
            [0.06, 0.62, 0.46],
            [side * 1.31, 0.78, 0.0],
            coats.timber(),
        ));
        parts.push(block(
            [0.4, 0.46, 0.4],
            [side * 1.08, 0.22, 0.0],
            coats.painted(coats.wood),
        ));
    }
    whole(parts, coats)
}

/// A chair for somebody ten metres tall.
pub fn great_chair(coats: &Coats) -> Generator {
    let mut parts = vec![
        block([3.4, 0.4, 3.3], [0.0, 2.7, 0.0], coats.painted(coats.paint)),
        block([3.4, 0.55, 0.3], [0.0, 5.7, 1.45], coats.timber()),
        block([3.4, 0.4, 0.26], [0.0, 4.4, 1.45], coats.timber()),
        block([0.3, 0.26, 2.7], [1.45, 1.1, 0.0], coats.timber()),
        block([0.3, 0.26, 2.7], [-1.45, 1.1, 0.0], coats.timber()),
    ];
    for side in [-1.45, 1.45] {
        parts.push(block([0.36, 2.6, 0.36], [side, 1.3, -1.4], coats.timber()));
        parts.push(block([0.36, 6.2, 0.36], [side, 3.1, 1.45], coats.timber()));
    }
    whole(parts, coats)
}

/// A bed, made, and nothing over it.
pub fn bed(coats: &Coats) -> Generator {
    let linen = coats.painted([0.92, 0.9, 0.86]);
    let mut parts = vec![
        block([1.7, 0.3, 2.2], [0.0, 0.42, 0.0], coats.timber()),
        block([1.62, 0.22, 2.1], [0.0, 0.66, 0.0], linen.clone()),
        block(
            [1.72, 0.14, 1.45],
            [0.0, 0.73, -0.35],
            coats.painted(coats.paint),
        ),
        block([1.8, 1.25, 0.12], [0.0, 0.72, 1.12], coats.timber()),
        block([1.8, 0.75, 0.12], [0.0, 0.47, -1.12], coats.timber()),
        // The table beside it, and its lamp.
        block([0.5, 0.55, 0.5], [1.3, 0.27, 0.8], coats.timber()),
    ];
    for side in [-0.4, 0.4] {
        parts.push(block([0.66, 0.16, 0.42], [side, 0.84, 0.78], linen.clone()));
    }
    let lamp = ball(0.14, [1.3, 0.72, 0.8], shining(coats.glow, 2.2));
    parts.push(burning(lamp, Lamp::Bulb { over: 1.6 }));
    whole(parts, coats)
}

/// A few logs, a mast and a sail that has seen weather.
pub fn raft(coats: &Coats) -> Generator {
    let mut parts = Vec::new();
    for k in 0..5 {
        let long = 3.4 - 0.25 * (k % 2) as f32;
        let log = drum(
            0.2,
            long,
            [(k as f32 - 2.0) * 0.41, 0.18, 0.0],
            coats.timber(),
        );
        parts.push(turn(log, about(0, std::f32::consts::FRAC_PI_2)));
    }
    for z in [-1.1, 1.1] {
        parts.push(block([2.1, 0.08, 0.16], [0.0, 0.4, z], coats.timber()));
    }
    parts.push(drum(0.06, 3.1, [0.0, 1.9, -0.3], coats.timber()));
    parts.push(block(
        [1.7, 1.5, 0.03],
        [0.0, 2.45, -0.38],
        coats.painted(coats.paint),
    ));
    parts.push(block([1.9, 0.07, 0.07], [0.0, 3.22, -0.34], coats.timber()));
    whole(parts, coats)
}

/// A chest with its lid up, and light in it.
pub fn chest(coats: &Coats) -> Generator {
    let mut lid = block([1.24, 0.12, 0.74], [0.0, 1.0, 0.52], coats.timber());
    lid.transform.rotation = about(0, 1.15);
    let gold = block(
        [1.04, 0.1, 0.54],
        [0.0, 0.58, 0.0],
        shining([1.0, 0.72, 0.22], 1.8),
    );
    whole(
        vec![
            block([1.2, 0.56, 0.7], [0.0, 0.28, 0.0], coats.timber()),
            block([0.09, 0.6, 0.75], [-0.42, 0.29, 0.0], coats.gilt()),
            block([0.09, 0.6, 0.75], [0.42, 0.29, 0.0], coats.gilt()),
            lid,
            burning(gold, Lamp::Bulb { over: 1.8 }),
        ],
        coats,
    )
}

/// Water in a ring of stones that shines from below.
pub fn pool(coats: &Coats, roll: &mut Roll) -> Generator {
    let mut parts = Vec::new();
    for k in 0..9 {
        let round = k as f32 / 9.0 * std::f32::consts::TAU;
        let at = turned(yaw(round), [1.5, 0.05, 0.0]);
        parts.push(hewn(
            roll.between(0.34, 0.46),
            [1.15, 0.7, 1.0],
            at,
            yaw(round),
            coats,
            roll,
        ));
    }
    let water = drum(1.45, 0.1, [0.0, 0.1, 0.0], shining(coats.glow, 0.9));
    parts.push(burning(water, Lamp::Bulb { over: 2.4 }));
    whole(parts, coats)
}

/// A pole with a long flag.
pub fn flag(coats: &Coats) -> Generator {
    let mut parts = vec![
        drum(0.07, 7.0, [0.0, 3.5, 0.0], coats.timber()),
        ball(0.15, [0.0, 7.05, 0.0], coats.gilt()),
    ];
    // Its cloth in three lengths, each a little further round.
    let mut from = [0.06, 6.2, 0.0];
    for (k, by) in [0.18_f32, -0.22, 0.12].into_iter().enumerate() {
        let (long, high) = (0.95, 1.1 - 0.18 * k as f32);
        let by = yaw(by);
        let half = turned(by, [long / 2.0, 0.0, 0.0]);
        let cloth = block(
            [long, high, 0.03],
            plus(from, half),
            coats.painted(coats.paint),
        );
        parts.push(turn(cloth, by));
        from = plus(from, turned(by, [long - 0.02, 0.0, 0.0]));
    }
    whole(parts, coats)
}

/// `words` on a panel `size` metres wide and high about `at`, facing -Z.
fn panel(words: SignWords, size: [f32; 2], under: [f32; 3], at: [f32; 3], by: Fp4) -> Generator {
    let kind = GeneratorKind::Sign {
        source: SignSource::Text(words),
        size: Fp2(size),
        uv_repeat: Fp2([1.0, 1.0]),
        uv_offset: Fp2([0.0, 0.0]),
        material: SovereignMaterialSettings {
            base_color: Fp3(under),
            roughness: Fp(0.9),
            ..Default::default()
        },
        double_sided: false,
        alpha_mode: AlphaModeKind::Opaque,
        unlit: false,
        texture_filter: Default::default(),
    };
    prim(
        kind,
        at,
        quat_mul(by, about(0, std::f32::consts::FRAC_PI_2)),
    )
}

/// A post with one board that points along +X, its words on both sides.
pub fn finger_post(words: &str, coats: &Coats) -> Generator {
    const PAPER: [f32; 3] = [0.87, 0.82, 0.69];
    let (y, middle, long, wide) = (1.75, 0.85, 1.7, 0.42);
    let said = || SignWords::new(words);
    let tip = block(
        [wide * 0.71, wide * 0.71, 0.06],
        [middle + long / 2.0, y, 0.0],
        coats.painted(PAPER),
    );
    whole(
        vec![
            block([0.13, 2.2, 0.13], [0.0, 1.1, 0.0], coats.timber()),
            block([long, wide, 0.07], [middle, y, 0.0], coats.painted(PAPER)),
            turn(tip, about(2, std::f32::consts::FRAC_PI_4)),
            panel(
                said(),
                [long * 0.94, wide * 0.86],
                PAPER,
                [middle, y, -0.041],
                id_quat(),
            ),
            panel(
                said(),
                [long * 0.94, wide * 0.86],
                PAPER,
                [middle, y, 0.041],
                yaw(std::f32::consts::PI),
            ),
        ],
        coats,
    )
}

/// What a world writes its few words on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearer {
    /// A board somebody has nailed to a rough post, not quite straight.
    Post,
    /// A stone with the words cut into it.
    Stone,
    /// A tablet of wood that hangs from a crook.
    Tablet,
    /// A plate of brass on a reading rail.
    Plate,
    /// A dark pane in a tube of light.
    Neon,
    /// A pane of light over a foot of stone.
    Pane,
}

/// `words` cut, nailed or shining, to be read from -Z, about `size` metres
/// wide and high.
pub fn board(words: &str, size: [f32; 2], coats: &Coats) -> Generator {
    const PAPER: [f32; 3] = [0.87, 0.81, 0.67];
    let [wide, high] = size;
    let up = 0.72 + high / 2.0;
    let written = |ink: [u8; 3]| SignWords {
        ink,
        ..SignWords::new(words)
    };
    let dark = [0x2b, 0x21, 0x18];
    let bright = coats.glow.map(|c| ((0.45 + 0.55 * c) * 255.0) as u8);
    let parts = match coats.bearer {
        Bearer::Post => {
            let by = about(2, 0.045);
            vec![
                block(
                    [0.17, up + high * 0.62, 0.15],
                    [0.0, (up + high * 0.62) / 2.0, 0.1],
                    coats.timber(),
                ),
                turn(
                    block(
                        [wide + 0.1, high + 0.08, 0.06],
                        [0.0, up, 0.0],
                        coats.timber(),
                    ),
                    by,
                ),
                panel(written(dark), size, PAPER, [0.0, up, -0.036], by),
                ball(0.03, [0.0, up + high * 0.42, -0.04], coats.gilt()),
            ]
        }
        Bearer::Stone => {
            let kind = GeneratorKind::Cuboid {
                size: Fp3([wide + 0.34, high + 0.95, 0.3]),
                common: PrimCommon {
                    solid: true,
                    material: coats.rock(),
                    torture: TortureParams {
                        taper: Fp2([0.12, 0.0]),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            };
            let middle = (high + 0.95) / 2.0 - 0.3;
            // Dressed for the words: a land's rock may be as dark as their ink.
            let pale = coats.stone.map(|c| c * 0.35 + 0.5);
            vec![
                prim(kind, [0.0, middle, 0.0], id_quat()),
                panel(
                    written(dark),
                    size,
                    pale,
                    [0.0, 0.42 + high / 2.0, -0.158],
                    id_quat(),
                ),
            ]
        }
        Bearer::Tablet => {
            let top = up + high / 2.0 + 0.3;
            vec![
                block(
                    [0.1, top + 0.2, 0.1],
                    [-wide / 2.0 - 0.2, (top + 0.2) / 2.0, 0.0],
                    coats.timber(),
                ),
                block(
                    [wide + 0.6, 0.08, 0.09],
                    [-0.05, top, 0.0],
                    coats.painted(coats.paint),
                ),
                block(
                    [0.03, 0.3, 0.02],
                    [-wide * 0.36, top - 0.15, 0.0],
                    coats.painted(coats.gap),
                ),
                block(
                    [0.03, 0.3, 0.02],
                    [wide * 0.36, top - 0.15, 0.0],
                    coats.painted(coats.gap),
                ),
                block(
                    [wide + 0.08, high + 0.08, 0.05],
                    [0.0, up, 0.0],
                    coats.timber(),
                ),
                panel(written(dark), size, PAPER, [0.0, up, -0.031], id_quat()),
            ]
        }
        Bearer::Plate => {
            // It leans back, to be read from above.
            let by = about(0, 0.62);
            let at = [0.0, 0.98, 0.0];
            let brass = [0.8, 0.62, 0.32];
            let mut parts = vec![
                turn(
                    block([wide + 0.08, high + 0.08, 0.05], at, coats.gilt()),
                    by,
                ),
                panel(
                    written([0x24, 0x18, 0x0a]),
                    size,
                    brass,
                    plus(at, turned(by, [0.0, 0.0, -0.031])),
                    by,
                ),
            ];
            for side in [-1.0, 1.0] {
                parts.push(drum(
                    0.045,
                    0.95,
                    [side * wide * 0.4, 0.47, 0.04],
                    coats.painted([0.14, 0.14, 0.15]),
                ));
            }
            parts
        }
        Bearer::Neon => {
            let mut parts = vec![
                block(
                    [wide + 0.06, high + 0.06, 0.08],
                    [0.0, up, 0.03],
                    coats.painted([0.03, 0.03, 0.05]),
                ),
                panel(
                    written(bright),
                    size,
                    [0.02, 0.02, 0.05],
                    [0.0, up, -0.016],
                    id_quat(),
                ),
                drum(
                    0.05,
                    up,
                    [0.0, up / 2.0, 0.12],
                    coats.painted([0.12, 0.12, 0.14]),
                ),
            ];
            for side in [-1.0, 1.0] {
                let tube = || shining(coats.glow, 2.6);
                parts.push(block(
                    [0.045, high + 0.14, 0.045],
                    [side * (wide / 2.0 + 0.05), up, -0.02],
                    tube(),
                ));
                parts.push(block(
                    [wide + 0.14, 0.045, 0.045],
                    [0.0, up + side * (high / 2.0 + 0.05), -0.02],
                    tube(),
                ));
            }
            parts
        }
        Bearer::Pane => vec![
            block([wide * 0.5, 0.3, 0.4], [0.0, 0.1, 0.0], coats.rock()),
            block(
                [wide * 0.8, 0.03, 0.05],
                [0.0, up - high / 2.0 - 0.09, 0.0],
                shining(coats.glow, 2.6),
            ),
            block(
                [wide, high, 0.035],
                [0.0, up, 0.02],
                coats.painted([0.03, 0.05, 0.08]),
            ),
            panel(
                written(bright),
                size,
                [0.03, 0.05, 0.09],
                [0.0, up, -0.004],
                id_quat(),
            ),
        ],
    };
    whole(parts, coats)
}

/// A lamp `high` metres over a board that must not be missed: to be hung on
/// one.
pub fn reading_lamp(high: f32, coats: &Coats) -> Generator {
    // Behind the board, and behind the upper edge of one that leans back: a
    // pole through it takes a letter out of the title.
    let behind = match coats.bearer {
        Bearer::Plate => 0.62,
        _ => 0.22,
    };
    let mut pole = drum(
        0.03,
        high,
        [0.0, high / 2.0 + 0.25, behind],
        coats.painted([0.14, 0.14, 0.15]),
    );
    let warm = [1.0, 0.8, 0.52];
    pole.children.push(burning(
        ball(0.15, [0.0, high / 2.0, -0.5], shining(warm, 2.4)),
        Lamp::Bulb { over: 1.6 },
    ));
    pole.children.push(block(
        [0.04, 0.04, 0.5],
        [0.0, high / 2.0, -0.25],
        coats.painted([0.14, 0.14, 0.15]),
    ));
    pole
}

/// What a place is seen by from afar, by day against the sky and by night:
/// taller than anything a tree hides.
pub fn mast(coats: &Coats) -> Generator {
    let far = |part: Generator, over: f32| burning(part, Lamp::Beacon { over });
    let parts = match coats.light {
        Light::Torch => {
            let kind = GeneratorKind::Cylinder {
                radius: Fp(0.62),
                height: Fp(5.4),
                resolution: 6,
                common: PrimCommon {
                    solid: true,
                    material: coats.rock(),
                    torture: TortureParams {
                        taper: Fp2([0.42, 0.42]),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            };
            let flame = GeneratorKind::Cone {
                radius: Fp(0.42),
                height: Fp(1.5),
                resolution: 7,
                common: coat(shining(coats.glow, 3.2), false),
            };
            vec![
                drum(1.0, 0.4, [0.0, 0.1, 0.0], coats.rock()),
                prim(kind, [0.0, 2.8, 0.0], id_quat()),
                drum(
                    0.62,
                    0.34,
                    [0.0, 5.6, 0.0],
                    coats.painted([0.13, 0.12, 0.13]),
                ),
                far(prim(flame, [0.0, 6.45, 0.0], id_quat()), 6.4),
            ]
        }
        Light::Lantern => {
            let mut parts = vec![
                drum(0.1, 6.6, [0.0, 3.3, 0.0], coats.timber()),
                block([2.3, 0.12, 0.12], [0.85, 6.3, 0.0], coats.timber()),
                turn(
                    block([1.1, 0.09, 0.09], [0.42, 5.9, 0.0], coats.timber()),
                    about(2, 0.8),
                ),
            ];
            for k in 0..4 {
                let mut lamp = ball(
                    0.4 - 0.03 * k as f32,
                    [1.7, 5.7 - 0.88 * k as f32, 0.0],
                    shining(coats.glow, 2.0),
                );
                lamp.transform.scale = Fp3([1.0, 0.92, 1.0]);
                parts.push(if k == 1 { far(lamp, 4.8) } else { lamp });
            }
            parts
        }
        Light::Globe => {
            let ring = GeneratorKind::Torus {
                minor_radius: Fp(0.06),
                major_radius: Fp(1.05),
                minor_resolution: 6,
                major_resolution: 28,
                common: coat(coats.painted(coats.paint), false),
            };
            vec![
                drum(0.45, 0.2, [0.0, 0.05, 0.0], coats.rock()),
                drum(
                    0.08,
                    5.8,
                    [0.0, 2.9, 0.0],
                    coats.painted([0.82, 0.84, 0.86]),
                ),
                far(ball(0.62, [0.0, 6.2, 0.0], shining(coats.glow, 2.2)), 6.2),
                prim(ring, [0.0, 6.2, 0.0], about(2, 0.4)),
            ]
        }
        Light::Shard => {
            let long = |radius: f32, high: f32, at: [f32; 3], strength: f32, narrow: f32| {
                let kind = GeneratorKind::Cylinder {
                    radius: Fp(radius),
                    height: Fp(high),
                    resolution: 5,
                    common: PrimCommon {
                        material: shining(coats.glow, strength),
                        torture: TortureParams {
                            taper: Fp2([narrow, narrow]),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                };
                prim(kind, at, id_quat())
            };
            let mut below = long(0.5, 1.0, [0.0, 3.6, 0.0], 1.5, 0.95);
            below.transform.rotation = about(0, std::f32::consts::PI);
            let mut parts = vec![
                far(long(0.5, 2.6, [0.0, 5.4, 0.0], 1.8, 0.95), 5.0),
                below,
                drum(0.7, 0.3, [0.0, 0.05, 0.0], coats.rock()),
            ];
            for k in 0..3 {
                let turn_ = yaw(k as f32 * 2.1);
                parts.push(long(
                    0.13,
                    0.8,
                    turned(turn_, [1.2, 2.3 + 0.6 * k as f32, 0.0]),
                    2.2,
                    0.8,
                ));
            }
            parts
        }
    };
    whole(parts, coats)
}

/// A flat stone in the grass, one of those one walks on.
pub fn step(coats: &Coats, roll: &mut Roll) -> Generator {
    whole(
        [[-0.34, 0.1], [0.4, -0.3]]
            .into_iter()
            .map(|[x, z]| {
                hewn(
                    roll.between(0.42, 0.5),
                    [1.1, 0.16, 0.85],
                    [x, 0.03, z],
                    yaw(roll.between(0.0, 6.0)),
                    coats,
                    roll,
                )
            })
            .collect(),
        coats,
    )
}

/// Something small that only whoever looks about finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Small {
    House,
    Mushrooms,
    Bottle,
    Cat,
    Snail,
    Duck,
    Tea,
    Boots,
    Frog,
}

impl Small {
    pub const ALL: [Self; 9] = [
        Self::House,
        Self::Mushrooms,
        Self::Bottle,
        Self::Cat,
        Self::Snail,
        Self::Duck,
        Self::Tea,
        Self::Boots,
        Self::Frog,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::House => "small_house",
            Self::Mushrooms => "small_ring",
            Self::Bottle => "small_letter",
            Self::Cat => "small_cat",
            Self::Snail => "small_snail",
            Self::Duck => "small_duck",
            Self::Tea => "small_tea",
            Self::Boots => "small_boots",
            Self::Frog => "small_frog",
        }
    }

    pub fn build(self, coats: &Coats, roll: &mut Roll) -> Generator {
        let paint = |color: [f32; 3]| coats.painted(color);
        let black = [0.03, 0.03, 0.03];
        // A ball drawn out along its axes.
        let egg = |r: f32, by: [f32; 3], at: [f32; 3], color: [f32; 3]| {
            let mut egg = ball(r, at, paint(color));
            egg.transform.scale = Fp3(by);
            egg
        };
        let cone = |r: f32, high: f32, at: [f32; 3], material| {
            let kind = GeneratorKind::Cone {
                radius: Fp(r),
                height: Fp(high),
                resolution: 10,
                common: coat(material, false),
            };
            prim(kind, at, id_quat())
        };
        let parts = match self {
            Self::House => {
                let window = |x: f32| {
                    block(
                        [0.13, 0.13, 0.02],
                        [x, 0.33, -0.255],
                        shining([1.0, 0.72, 0.3], 2.4),
                    )
                };
                let mut parts = vec![
                    block(
                        [0.64, 0.5, 0.5],
                        [0.0, 0.25, 0.0],
                        paint([0.88, 0.84, 0.74]),
                    ),
                    block([0.14, 0.27, 0.03], [0.0, 0.135, -0.255], paint(coats.paint)),
                    block([0.09, 0.28, 0.09], [0.2, 0.86, 0.08], coats.rock()),
                    burning(window(-0.21), Lamp::Bulb { over: 0.4 }),
                    window(0.21),
                ];
                for side in [-1.0, 1.0] {
                    let roof = block(
                        [0.8, 0.05, 0.46],
                        [0.0, 0.62, side * 0.16],
                        paint([0.55, 0.2, 0.14]),
                    );
                    parts.push(turn(roof, about(0, side * 0.75)));
                }
                // A path of crumbs to its door.
                for k in 0..3 {
                    parts.push(egg(
                        0.07,
                        [1.2, 0.3, 1.0],
                        [0.02 * k as f32, 0.02, -0.42 - 0.17 * k as f32],
                        coats.stone,
                    ));
                }
                parts
            }
            Self::Mushrooms => {
                let mut parts = Vec::new();
                for k in 0..8 {
                    let [x, _, z] = turned(
                        yaw(k as f32 * std::f32::consts::TAU / 8.0),
                        [0.62, 0.0, 0.0],
                    );
                    let high = roll.between(0.14, 0.32);
                    parts.push(drum(
                        0.028,
                        high,
                        [x, high / 2.0, z],
                        paint([0.9, 0.86, 0.76]),
                    ));
                    let mut cap = ball(high * 0.48, [x, high, z], shining(coats.glow, 0.55));
                    cap.transform.scale = Fp3([1.0, 0.55, 1.0]);
                    parts.push(if k == 0 {
                        burning(cap, Lamp::Bulb { over: 0.6 })
                    } else {
                        cap
                    });
                }
                parts
            }
            Self::Bottle => {
                let glass = shining([0.16, 0.55, 0.42], 0.35);
                let mut leaning = drum(0.12, 0.42, [0.0, 0.2, 0.0], glass.clone());
                leaning.children = vec![
                    drum(0.045, 0.2, [0.0, 0.3, 0.0], glass),
                    drum(0.05, 0.08, [0.0, 0.42, 0.0], paint([0.6, 0.42, 0.25])),
                ];
                vec![
                    turn(leaning, about(2, 0.75)),
                    turn(
                        block(
                            [0.34, 0.02, 0.24],
                            [0.42, 0.03, -0.12],
                            paint([0.93, 0.88, 0.72]),
                        ),
                        yaw(0.4),
                    ),
                    egg(0.09, [1.3, 0.5, 1.0], [-0.3, 0.03, -0.14], coats.stone),
                ]
            }
            Self::Cat => {
                let fur = roll.pick(&[
                    [0.78, 0.42, 0.14],
                    [0.09, 0.09, 0.1],
                    [0.5, 0.5, 0.52],
                    [0.9, 0.86, 0.8],
                ]);
                let mut parts = vec![
                    egg(0.27, [1.35, 0.72, 0.95], [0.0, 0.17, 0.0], fur),
                    egg(0.15, [1.05, 0.9, 1.0], [-0.3, 0.17, -0.16], fur),
                    egg(
                        0.03,
                        [1.0, 0.8, 1.0],
                        [-0.33, 0.16, -0.31],
                        [0.85, 0.45, 0.45],
                    ),
                ];
                for x in [-0.38, -0.23] {
                    parts.push(cone(0.05, 0.11, [x, 0.33, -0.14], paint(fur)));
                }
                // Its tail round its paws.
                for k in 0..5 {
                    let [x, _, z] = turned(yaw(0.5 + 0.42 * k as f32), [0.36, 0.0, 0.0]);
                    parts.push(egg(0.062, [1.5, 0.9, 1.2], [x, 0.06, z], fur));
                }
                parts
            }
            Self::Snail => {
                let skin = [0.72, 0.6, 0.42];
                let mut lamp = ball(0.09, [0.05, 0.62, 0.0], shining(coats.glow, 2.6));
                lamp.transform.scale = Fp3([1.0, 1.25, 1.0]);
                let mut parts = vec![
                    egg(0.13, [2.8, 0.5, 0.9], [0.0, 0.06, 0.0], skin),
                    egg(0.21, [1.0, 1.0, 0.62], [0.05, 0.27, 0.0], coats.paint),
                    egg(0.11, [1.0, 1.0, 0.9], [0.05, 0.28, -0.09], coats.wood),
                    egg(0.1, [1.0, 1.1, 0.9], [-0.33, 0.17, 0.0], skin),
                    drum(0.014, 0.1, [0.05, 0.5, 0.0], paint(black)),
                    burning(lamp, Lamp::Bulb { over: 0.7 }),
                ];
                for z in [-0.05, 0.05] {
                    parts.push(drum(0.012, 0.15, [-0.37, 0.31, z], paint(skin)));
                    parts.push(ball(0.025, [-0.37, 0.39, z], paint(black)));
                }
                parts
            }
            Self::Duck => {
                let yellow = [1.0, 0.78, 0.08];
                let mut parts = vec![
                    drum(0.6, 0.03, [0.0, 0.015, 0.0], paint([0.12, 0.34, 0.46])),
                    egg(0.24, [1.25, 0.8, 1.0], [0.04, 0.18, 0.0], yellow),
                    egg(0.16, [1.0, 1.0, 1.0], [-0.14, 0.44, 0.0], yellow),
                    egg(
                        0.07,
                        [1.3, 0.45, 1.1],
                        [-0.32, 0.41, 0.0],
                        [0.95, 0.36, 0.08],
                    ),
                    egg(0.08, [1.2, 1.0, 0.8], [0.32, 0.27, 0.0], yellow),
                ];
                for z in [-0.09, 0.09] {
                    parts.push(ball(0.024, [-0.25, 0.49, z], paint(black)));
                }
                parts
            }
            Self::Tea => {
                let china = [0.9, 0.9, 0.88];
                let mut parts = vec![
                    drum(0.36, 0.42, [0.0, 0.21, 0.0], coats.timber()),
                    egg(0.13, [1.0, 0.85, 1.0], [0.06, 0.53, 0.05], coats.paint),
                    ball(0.025, [0.06, 0.66, 0.05], coats.gilt()),
                    turn(
                        drum(0.022, 0.16, [0.22, 0.57, 0.05], paint(coats.paint)),
                        about(2, -0.8),
                    ),
                ];
                for [x, z] in [[-0.17, -0.12], [0.12, -0.2]] {
                    parts.push(drum(0.075, 0.012, [x, 0.427, z], paint(china)));
                    parts.push(drum(0.042, 0.06, [x, 0.46, z], paint(china)));
                }
                // Two seats, for guests of that size.
                for x in [-0.62, 0.62] {
                    parts.push(drum(0.13, 0.2, [x, 0.1, -0.12], coats.timber()));
                }
                parts
            }
            Self::Boots => {
                let hide = [0.34, 0.2, 0.11];
                let mut parts = Vec::new();
                for (x, lean) in [(-0.16, 0.0_f32), (0.18, 0.12)] {
                    parts.push(turn(
                        drum(0.105, 0.4, [x, 0.25, 0.0], paint(hide)),
                        about(2, lean),
                    ));
                    parts.push(egg(0.12, [0.95, 0.65, 1.5], [x, 0.08, -0.11], hide));
                    // What grows in them.
                    for k in 0..3 {
                        let a = [
                            x + 0.09 * (k as f32 - 1.0),
                            0.6 + 0.07 * (k % 2) as f32,
                            0.02 * k as f32,
                        ];
                        parts.push(drum(
                            0.011,
                            0.3,
                            [a[0], a[1] - 0.14, a[2]],
                            paint([0.16, 0.4, 0.13]),
                        ));
                        let petal = [[0.95, 0.4, 0.5], [0.98, 0.85, 0.3], [0.6, 0.45, 0.95]][k];
                        parts.push(egg(0.055, [1.0, 0.6, 1.0], a, petal));
                    }
                }
                parts
            }
            Self::Frog => {
                let green = [0.22, 0.55, 0.16];
                let mut parts = vec![
                    egg(0.34, [1.25, 0.6, 1.0], [0.0, 0.08, 0.1], coats.stone),
                    egg(0.18, [1.1, 0.85, 1.0], [0.0, 0.38, 0.0], green),
                    egg(0.13, [1.25, 0.75, 1.0], [0.0, 0.53, -0.1], green),
                ];
                for x in [-1.0, 1.0] {
                    parts.push(egg(0.09, [0.8, 0.7, 1.6], [x * 0.19, 0.32, -0.04], green));
                    parts.push(egg(
                        0.05,
                        [1.0; 3],
                        [x * 0.08, 0.62, -0.13],
                        [0.95, 0.95, 0.8],
                    ));
                    parts.push(ball(0.026, [x * 0.085, 0.63, -0.17], paint(black)));
                }
                parts.push(drum(0.075, 0.05, [0.0, 0.665, -0.05], coats.gilt()));
                for k in 0..5 {
                    let [x, _, z] = turned(yaw(k as f32 * 1.2566), [0.062, 0.0, 0.0]);
                    parts.push(cone(0.022, 0.07, [x, 0.72, z - 0.05], coats.gilt()));
                }
                parts
            }
        };
        whole(parts, coats)
    }
}

/// Nothing to be seen: what hangs in the air hangs from it.
pub fn nothing(coats: &Coats) -> Generator {
    whole(Vec::new(), coats)
}

/// What hangs in a gate of a course.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cloth {
    /// Green: here it begins.
    Start,
    /// Black and white: here it ends.
    Finish,
}

/// A gate over a way, `wide` metres from post to post, of what the world's
/// other plain things are of, `cloth` across it.
pub fn arch(wide: f32, cloth: Cloth, coats: &Coats) -> Vec<Generator> {
    let half = wide / 2.0;
    let mut parts = Vec::new();
    for side in [-1.0, 1.0] {
        let x = side * half;
        match coats.light {
            Light::Torch => {
                let kind = GeneratorKind::Cuboid {
                    size: Fp3([0.62, 4.4, 0.62]),
                    common: PrimCommon {
                        solid: true,
                        material: coats.rock(),
                        torture: TortureParams {
                            taper: Fp2([0.28, 0.28]),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                };
                parts.push(prim(kind, [x, 2.0, 0.0], id_quat()));
            }
            Light::Lantern => {
                parts.push(drum(0.17, 4.3, [x, 2.15, 0.0], coats.timber()));
                parts.push(drum(0.27, 0.4, [x, 0.15, 0.0], coats.rock()));
            }
            Light::Globe => {
                parts.push(drum(
                    0.09,
                    4.2,
                    [x, 2.1, 0.0],
                    coats.painted([0.82, 0.84, 0.86]),
                ));
                parts.push(drum(
                    0.34,
                    0.16,
                    [x, 0.06, 0.0],
                    coats.painted([0.13, 0.12, 0.13]),
                ));
            }
            Light::Shard => {
                parts.push(block([0.4, 4.2, 0.4], [x, 2.1, 0.0], coats.rock()));
                parts.push(block(
                    [0.06, 3.4, 0.42],
                    [x, 2.0, 0.0],
                    shining(coats.glow, 1.8),
                ));
            }
        }
        let lamp = ball(0.24, [x, 4.45, 0.0], shining(coats.glow, 2.4));
        parts.push(burning(lamp, Lamp::Bulb { over: 4.0 }));
    }
    let beam = match coats.light {
        Light::Torch => block([wide + 1.0, 0.45, 0.6], [0.0, 4.05, 0.0], coats.rock()),
        Light::Lantern => block(
            [wide + 1.5, 0.26, 0.34],
            [0.0, 4.0, 0.0],
            coats.painted(coats.paint),
        ),
        Light::Globe => block(
            [wide, 0.12, 0.12],
            [0.0, 4.1, 0.0],
            coats.painted([0.82, 0.84, 0.86]),
        ),
        Light::Shard => block([wide + 0.4, 0.3, 0.4], [0.0, 4.1, 0.0], coats.rock()),
    };
    parts.push(beam);
    // The cloth hangs a little before the beam's middle, over every head.
    let hung = |size: [f32; 3], at: [f32; 3], color: [f32; 3]| {
        let mut cloth = block(size, at, shining(color, 0.35));
        if let GeneratorKind::Cuboid { common, .. } = &mut cloth.kind {
            common.solid = false;
        }
        cloth
    };
    let (long, high, y) = (wide - 0.9, 0.7, 3.42);
    match cloth {
        Cloth::Start => parts.push(hung([long, high, 0.05], [0.0, y, 0.0], [0.08, 0.62, 0.2])),
        Cloth::Finish => {
            parts.push(hung([long, high, 0.04], [0.0, y, 0.0], [0.92, 0.92, 0.9]));
            let across = 10;
            let step = long / across as f32;
            for k in 0..across {
                let x = (k as f32 + 0.5) * step - long / 2.0;
                let up = if k % 2 == 0 { 0.25 } else { -0.25 };
                parts.push(hung(
                    [step, high / 2.0, 0.07],
                    [x, y + up * high, 0.0],
                    [0.03, 0.03, 0.04],
                ));
            }
        }
    }
    parts
}

/// A low flag at the side of a way.
pub fn pennant(coats: &Coats) -> Generator {
    let mut cloth = block(
        [0.95, 0.42, 0.03],
        [0.5, 2.2, 0.0],
        coats.painted(coats.paint),
    );
    if let GeneratorKind::Cuboid { common, .. } = &mut cloth.kind {
        common.solid = false;
    }
    whole(
        vec![drum(0.04, 2.5, [0.0, 1.25, 0.0], coats.timber()), cloth],
        coats,
    )
}

/// A bowl of stone on a foot, waiting for a fire, `word` on its front.
pub fn bowl(word: &str, coats: &Coats) -> Generator {
    let foot = GeneratorKind::Cylinder {
        radius: Fp(0.55),
        height: Fp(1.1),
        resolution: 8,
        common: PrimCommon {
            solid: true,
            material: coats.rock(),
            torture: TortureParams {
                taper: Fp2([0.35, 0.35]),
                ..Default::default()
            },
            ..Default::default()
        },
    };
    let mut parts = vec![
        prim(foot, [0.0, 0.5, 0.0], id_quat()),
        drum(0.72, 0.3, [0.0, 1.15, 0.0], coats.rock()),
        drum(
            0.6,
            0.04,
            [0.0, 1.31, 0.0],
            coats.painted([0.08, 0.07, 0.07]),
        ),
    ];
    if !word.is_empty() {
        parts.push(block(
            [1.15, 0.42, 0.08],
            [0.0, 0.72, -0.62],
            coats.timber(),
        ));
        parts.push(panel(
            SignWords::new(word),
            [1.05, 0.34],
            [0.9, 0.86, 0.75],
            [0.0, 0.72, -0.67],
            id_quat(),
        ));
    }
    whole(parts, coats)
}

/// The fire in a [`bowl`], burning in `color`.
pub fn blaze(color: [f32; 3], coats: &Coats) -> Generator {
    let tongue = |radius: f32, high: f32, at: [f32; 3], strength: f32| {
        let kind = GeneratorKind::Cone {
            radius: Fp(radius),
            height: Fp(high),
            resolution: 7,
            common: coat(shining(color, strength), false),
        };
        prim(kind, at, id_quat())
    };
    whole(
        vec![
            burning(
                tongue(0.42, 1.5, [0.0, 2.05, 0.0], 3.2),
                Lamp::Fire { over: 2.0 },
            ),
            tongue(0.24, 0.9, [0.28, 1.72, 0.1], 2.4),
            tongue(0.2, 0.75, [-0.25, 1.66, -0.12], 2.4),
        ],
        coats,
    )
}

/// The small light that goes ahead.
pub fn wisp(coats: &Coats) -> Generator {
    let mut parts = vec![burning(
        ball(0.2, [0.0, 1.5, 0.0], shining(coats.glow, 4.0)),
        Lamp::Bulb { over: 1.6 },
    )];
    for (k, at) in [[0.4, 1.9, 0.1], [-0.35, 1.2, 0.25], [0.1, 1.05, -0.4]]
        .into_iter()
        .enumerate()
    {
        parts.push(ball(0.06 + 0.02 * k as f32, at, shining(coats.glow, 2.4)));
    }
    whole(parts, coats)
}
