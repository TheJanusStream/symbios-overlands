//! What the colony is grown from (#972): one set of surfaces and one set of
//! grown shapes for every piece of the kit, so that a hive world reads as
//! one animal.
//!
//! **Surfaces.** Blue-violet and teal beetle shell, wine-red flesh in
//! fibres, plum-dark creep, warm ivory. Only two things glow: living light
//! is teal, the brood is rose. The poor kit is the same life dried out: grey
//! gristle, bone, paper husk, and nothing lit. A surface with a texture
//! leaves its base colour white and lets the texture carry the colour, for a
//! base colour multiplies its texture.
//!
//! **Shapes.** Nearly all of it is a spine. A [`vine`] is a round one; a
//! [`blade`] - a petal, a plate, a leaf - is one pressed flat, so its
//! outline is smooth and it ends in a point; a [`Coil`] is a vine rolled in.
//! An [`egg`] and a [`bell`] are turned. A sweep keeps 16 stations at most
//! (`MAX_SWEEP_POINTS`): one more and the sanitiser drops it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::math::{Quat, Vec3};

use crate::catalogue::items::fx::light::{Lamp, lit_at};
use crate::catalogue::items::util::{
    aim_y, blob_ellipsoid, blob_group, id_quat, lathe, nest, prim, prim_scaled, quat_mul, quat_y,
    sphere, spine, superellipsoid, tile, tiles_per_metre,
};
use crate::pds::generator::UvMapping;
use crate::pds::{
    Fp, Fp3, Fp4, Fp64, Generator, GeneratorKind, SovereignBarkConfig, SovereignCactusSkinConfig,
    SovereignChitinConfig, SovereignLavaConfig, SovereignMaterialSettings, SovereignTextureConfig,
    Spin, SpinTerm, Swell, SwellTerm,
};

// ---------------------------------------------------------------------------
// Surfaces
// ---------------------------------------------------------------------------

/// Living light.
const TEAL: [f32; 3] = [0.06, 0.85, 0.78];
/// The brood's own glow.
const ROSE: [f32; 3] = [1.0, 0.10, 0.36];

/// A plain finish.
pub(super) fn finish(color: [f32; 3], roughness: f32, metallic: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(roughness),
        metallic: Fp(metallic),
        ..Default::default()
    }
}

/// A surface whose texture carries its colour, `scale` tiles to a metre.
pub(super) fn textured(
    roughness: f32,
    metallic: f32,
    scale: f32,
    texture: SovereignTextureConfig,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        uv_scale: Fp(scale),
        texture,
        ..finish([1.0; 3], roughness, metallic)
    }
}

fn plated(
    color: [f32; 3],
    deep: [f32; 3],
    plates: f64,
    [roughness, metallic]: [f32; 2],
    seed: u32,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        metallic,
        tiles_per_metre(tile::CHITIN).0,
        SovereignTextureConfig::Chitin(SovereignChitinConfig {
            seed,
            color: Fp3(color),
            color_deep: Fp3(deep),
            gloss_roughness: Fp(roughness),
            metallic: Fp(metallic),
            scale: Fp64(plates),
            iridescence: Fp(0.6),
            ..Default::default()
        }),
    )
}

/// Beetle shell, violet with teal in its seams.
pub(super) fn shell() -> SovereignMaterialSettings {
    plated(
        [0.050, 0.030, 0.13],
        [0.02, 0.12, 0.13],
        4.0,
        [0.2, 0.75],
        SovereignChitinConfig::default().seed,
    )
}

/// Beetle shell the other way round: teal with violet in its seams.
pub(super) fn teal_shell() -> SovereignMaterialSettings {
    plated([0.02, 0.10, 0.12], [0.05, 0.02, 0.12], 5.0, [0.22, 0.7], 5)
}

/// One of the two shells, by turns.
pub(super) fn either_shell(i: usize) -> SovereignMaterialSettings {
    if i % 2 == 1 { shell() } else { teal_shell() }
}

/// The wing cases of beetles, no two alike: plain enamel, where a textured
/// plate would cost its settings over again on every one of a hive's fifty.
pub(super) fn wing_case(i: usize) -> SovereignMaterialSettings {
    const HUES: [[f32; 3]; 5] = [
        [0.125, 0.095, 0.30],
        [0.060, 0.135, 0.29],
        [0.035, 0.215, 0.26],
        [0.175, 0.075, 0.26],
        [0.045, 0.170, 0.22],
    ];
    finish(HUES[i % HUES.len()], 0.36, 0.45)
}

/// Flesh in long fibres that run up the part.
fn fibres(
    ridge: [f32; 3],
    furrow: [f32; 3],
    ribs: u32,
    roughness: f32,
    depth: f64,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        0.0,
        0.8,
        SovereignTextureConfig::CactusSkin(SovereignCactusSkinConfig {
            rib_count: ribs,
            areole_rows: 2,
            spine_count: 0,
            color_skin: Fp3(ridge),
            color_valley: Fp3(furrow),
            color_areole: Fp3(ridge),
            color_spine: Fp3(ridge),
            rib_depth: Fp64(depth),
            rib_sharpness: Fp64(1.0),
            waxiness: Fp64(0.6),
            ..Default::default()
        }),
    )
}

/// The hive's own flesh: stems, necks, limbs.
pub(super) fn flesh() -> SovereignMaterialSettings {
    fibres([0.200, 0.040, 0.070], [0.060, 0.006, 0.024], 8, 0.45, 0.7)
}

/// The dark flesh it stands in: mounds, roots.
pub(super) fn creep() -> SovereignMaterialSettings {
    fibres([0.062, 0.018, 0.040], [0.024, 0.007, 0.020], 9, 0.5, 0.5)
}

/// The brightest flesh: lips, petals, feathers.
pub(super) fn petal() -> SovereignMaterialSettings {
    fibres([0.36, 0.085, 0.120], [0.140, 0.014, 0.045], 10, 0.45, 0.7)
}

/// Gristle: the same flesh long dry.
pub(super) fn gristle() -> SovereignMaterialSettings {
    fibres([0.125, 0.105, 0.078], [0.040, 0.030, 0.020], 7, 0.8, 0.7)
}

fn grained(
    light: [f32; 3],
    dark: [f32; 3],
    roughness: f32,
    scale: f32,
    bark: SovereignBarkConfig,
) -> SovereignMaterialSettings {
    textured(
        roughness,
        0.0,
        scale,
        SovereignTextureConfig::Bark(SovereignBarkConfig {
            color_light: Fp3(light),
            color_dark: Fp3(dark),
            ..bark
        }),
    )
}

fn horn() -> SovereignBarkConfig {
    SovereignBarkConfig {
        furrow_multiplier: Fp64(0.15),
        normal_strength: Fp(1.2),
        ..Default::default()
    }
}

/// Warm ivory: horns, tusks, teeth.
pub(super) fn ivory() -> SovereignMaterialSettings {
    grained([0.72, 0.60, 0.42], [0.30, 0.16, 0.10], 0.38, 0.8, horn())
}

/// Ivory left out in the weather.
pub(super) fn bone() -> SovereignMaterialSettings {
    grained([0.46, 0.41, 0.32], [0.19, 0.14, 0.09], 0.7, 0.8, horn())
}

/// What is left of a sac's skin: brown paper.
pub(super) fn husk() -> SovereignMaterialSettings {
    let paper = SovereignBarkConfig {
        furrow_multiplier: Fp64(0.5),
        ..Default::default()
    };
    grained([0.36, 0.27, 0.16], [0.11, 0.07, 0.04], 0.8, 0.9, paper)
}

/// A skin lit from inside, by `strength` of `glow`.
fn sac(color: [f32; 3], glow: [f32; 3], strength: f32) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        emission_color: Fp3(glow),
        emission_strength: Fp(strength),
        ..finish(color, 0.25, 0.0)
    }
}

/// Living light: a lamp, a bead, a throat.
pub(super) fn lamp() -> SovereignMaterialSettings {
    sac([0.10, 0.62, 0.58], TEAL, 1.5)
}

/// The same light held low, where there is much of it.
pub(super) fn faint_lamp() -> SovereignMaterialSettings {
    sac([0.06, 0.5, 0.5], TEAL, 0.8)
}

/// A wing's thin skin with the light behind it.
pub(super) fn sail() -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        roughness: Fp(0.45),
        ..sac([0.03, 0.20, 0.20], TEAL, 0.13)
    }
}

/// The smallest of the brood, all rose.
pub(super) fn brood() -> SovereignMaterialSettings {
    sac([0.62, 0.10, 0.22], ROSE, 0.42)
}

/// A dark skin with light running in its veins: molten rock's texture, its
/// cracks drawn thin.
pub(super) struct Veins {
    /// The light, and the skin between.
    pub glow: [f32; 3],
    pub skin: [f32; 3],
    /// Tiles to a metre, and cells across a tile.
    pub scale: f32,
    pub cells: f64,
    /// How wide a vein is and how fast its glow falls away.
    pub width: f64,
    pub falloff: f64,
    pub power: f32,
    pub roughness: f32,
}

impl Veins {
    /// A brood sac's skin: rose veins over dark rose.
    pub const BROOD: Veins = Veins {
        glow: [1.0, 0.18, 0.42],
        skin: [0.20, 0.02, 0.07],
        scale: 0.9,
        cells: 5.0,
        width: 0.10,
        falloff: 1.0,
        power: 1.1,
        roughness: 0.28,
    };
    /// Dark flesh with living light in its seams.
    pub const SEAMS: Veins = Veins {
        glow: TEAL,
        skin: [0.05, 0.012, 0.04],
        scale: 0.9,
        cells: 5.0,
        width: 0.10,
        falloff: 1.2,
        power: 1.4,
        roughness: 0.35,
    };
    /// A star the colony grows: teal through and through.
    pub const STAR: Veins = Veins {
        glow: TEAL,
        skin: [0.02, 0.30, 0.30],
        scale: 0.9,
        cells: 5.0,
        width: 0.16,
        falloff: 1.0,
        power: 1.8,
        roughness: 0.2,
    };

    pub fn material(self) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            // The texture's own glow map carries the colour.
            emission_color: Fp3([1.0; 3]),
            emission_strength: Fp(1.0),
            ..textured(
                self.roughness,
                0.0,
                self.scale,
                SovereignTextureConfig::Lava(SovereignLavaConfig {
                    plate_scale: Fp64(self.cells),
                    crack_width: Fp64(self.width),
                    glow_falloff: Fp64(self.falloff),
                    color_crust: Fp3(self.skin),
                    color_glow: Fp3(self.glow),
                    emissive_intensity: Fp(self.power),
                    ..Default::default()
                }),
            )
        }
    }
}

/// A brood sac's veined skin.
pub(super) fn veined() -> SovereignMaterialSettings {
    Veins::BROOD.material()
}

/// Dark flesh with light in its seams.
pub(super) fn seams() -> SovereignMaterialSettings {
    Veins::SEAMS.material()
}

// ---------------------------------------------------------------------------
// Placing and moving
// ---------------------------------------------------------------------------

/// `n` even turns round the Y axis, numbered.
pub(super) fn turns(n: usize) -> impl Iterator<Item = (usize, f32)> {
    (0..n).map(move |i| (i, TAU * i as f32 / n as f32))
}

/// A fixed scatter in `[-1, 1]`: no two roots of a mound run alike, and the
/// same root runs the same way on every machine.
pub(super) fn jitter(i: usize, salt: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B1) ^ (salt as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h >> 16) as f32 / 32767.5 - 1.0
}

/// The point `out` from the Y axis along `turn`, at height `y`.
pub(super) fn round(turn: f32, out: f32, y: f32) -> [f32; 3] {
    [out * turn.cos(), y, out * turn.sin()]
}

/// `point` moved by `by`.
pub(super) fn plus(point: [f32; 3], by: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| point[i] + by[i])
}

/// `v` turned by `turn`.
pub(super) fn turned(turn: Fp4, v: [f32; 3]) -> [f32; 3] {
    (Quat::from_array(turn.0) * Vec3::from(v)).to_array()
}

/// The turn that stands a part up along `toward`, of any length.
pub(super) fn up_along(toward: [f32; 3]) -> Fp4 {
    aim_y(Vec3::from(toward).normalize().to_array())
}

/// `part`, grown round the origin, set down at `foot` and leaned by `lean`.
pub(super) fn planted(mut part: Generator, foot: [f32; 3], lean: Fp4) -> Generator {
    let t = &mut part.transform;
    t.translation = Fp3(foot);
    t.rotation = quat_mul(lean, t.rotation);
    part
}

/// `part` made solid, whatever its shape: what a visitor walks into. Its
/// collider is the hull of the whole part, so one that bends round an
/// opening closes it and stays open instead. (The shared `solid` leaves a
/// spine and a blob group as they are.)
pub(super) fn firm(mut part: Generator) -> Generator {
    if let Some(common) = part.kind.common_mut() {
        common.solid = true;
    }
    part
}

/// `part` breathing by `amount` of its size, once every `period` seconds,
/// `phase` degrees into it. A part that breathes has no collider.
pub(super) fn breathing(mut part: Generator, amount: f32, period: f32, phase: f32) -> Generator {
    part.swell = Some(Swell {
        terms: vec![SwellTerm::Swing {
            amount: Fp(amount),
            period: Fp(period),
            phase: Fp(phase),
        }],
        ..Default::default()
    });
    part
}

/// `part` hanging from its own origin and swinging across the X axis.
pub(super) fn swaying(mut part: Generator, period: f32, phase: f32) -> Generator {
    part.spin = Some(Spin::about(
        [0.0, 0.0, 1.0],
        SpinTerm::Swing {
            amplitude: Fp(5.0),
            period: Fp(period),
            phase: Fp(phase),
        },
    ));
    part
}

/// `part` as a source of light in its own glow: `lamp` is its mount, and
/// the light stands `up` over the part's own origin.
pub(super) fn shining(part: Generator, lamp: Lamp, up: f32) -> Generator {
    let at = plus(part.transform.translation.0, [0.0, up, 0.0]);
    lit_at(part, lamp, at)
}

// ---------------------------------------------------------------------------
// Shapes
// ---------------------------------------------------------------------------

/// The thinnest a spine's station may be; the sanitiser raises a thinner.
const THINNEST: f32 = 0.01;

/// A round limb through `stations` - x, y, z and thickness - authored where
/// it grows. `mesh` is its sides and its rings from station to station.
pub(super) fn vine(
    stations: &[[f32; 4]],
    [sides, rings]: [u32; 2],
    material: SovereignMaterialSettings,
) -> Generator {
    let points: Vec<([f32; 3], f32)> = stations
        .iter()
        .map(|&[x, y, z, thick]| ([x, y, z], thick.max(THINNEST)))
        .collect();
    prim(spine(&points, sides, rings, material), [0.0; 3], id_quat())
}

/// A petal, a plate, a leaf: a flat spine that runs out along `turn` from
/// the origin through `run` - how far out, how high, half how thick - and
/// is `wide` times as wide as it is thick.
///
/// It is authored four times too large and scaled back, so that its tip can
/// be thinner than a spine's thinnest and end in a point. Its texture is
/// laid flat over its broad side, for a spine's own mapping runs round a
/// limb. Give it its widest station well before its tip, or it looks cut
/// off.
pub(super) fn blade(
    turn: f32,
    run: &[[f32; 3]],
    wide: f32,
    [sides, rings]: [u32; 2],
    mut material: SovereignMaterialSettings,
) -> Generator {
    const LARGER: f32 = 4.0;
    const TIP: f32 = 0.003;
    let last = run.len() - 1;
    let points: Vec<([f32; 3], f32)> = run
        .iter()
        .enumerate()
        .map(|(i, &[out, up, thick])| {
            let thick = if i == last && thick < 0.011 {
                TIP
            } else {
                thick
            };
            (
                [0.0, up * LARGER, out * LARGER],
                (thick * LARGER).max(THINNEST),
            )
        })
        .collect();
    let span = |axis: usize| {
        let of = run.iter().map(|station| station[axis]);
        of.clone().fold(f32::MIN, f32::max) - of.fold(f32::MAX, f32::min)
    };
    material.uv_scale = Fp(material.uv_scale.0 / LARGER);
    let mut kind = spine(&points, sides, rings, material);
    if let Some(common) = kind.common_mut() {
        common.uv_mapping = Some(if span(1) >= span(0) {
            UvMapping::PlanarZ
        } else {
            UvMapping::PlanarY
        });
    }
    prim_scaled(
        kind,
        [0.0; 3],
        quat_y(FRAC_PI_2 - turn),
        [wide / LARGER, 1.0 / LARGER, 1.0 / LARGER],
    )
}

/// A fiddlehead: a stem up from `foot`, rolled in at its top.
pub(super) struct Coil {
    pub foot: [f32; 3],
    /// How high its roll stands, and the roll's radius.
    pub height: f32,
    pub radius: f32,
    /// How many times it rolls, and how far in by its end (1 is to a point).
    pub rolls: f32,
    pub tight: f32,
    /// How thick it is at the foot and at the end.
    pub thick: [f32; 2],
    /// Which way it rolls, and how far it leans that way.
    pub turn: f32,
    pub lean: f32,
}

impl Coil {
    /// Its stations, foot to end.
    pub fn path(&self) -> Vec<[f32; 4]> {
        const STEPS: usize = 13;
        let mut flat = vec![(0.0, 0.0), (self.lean * 0.4, self.height * 0.45)];
        for i in 0..=STEPS {
            let t = i as f32 / STEPS as f32;
            let a = PI - t * self.rolls * TAU;
            let r = self.radius * (1.0 - self.tight * t.powf(0.85));
            flat.push((
                self.lean + self.radius + r * a.cos(),
                self.height + r * a.sin(),
            ));
        }
        let last = (flat.len() - 1) as f32;
        let [foot, end] = self.thick;
        flat.iter()
            .enumerate()
            .map(|(i, &(out, up))| {
                let [x, y, z] = plus(self.foot, round(self.turn, out, up));
                [x, y, z, foot + (end - foot) * (i as f32 / last).powf(0.9)]
            })
            .collect()
    }
}

/// A root that crawls out over the ground along `turn`, `from` one distance
/// `to` another: `thick` at its foot, starting at height `y` and humped by
/// `hump` on its way.
pub(super) fn root(
    turn: f32,
    [from, to]: [f32; 2],
    [thick, y, hump]: [f32; 3],
    salt: usize,
    sides: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let stations: Vec<[f32; 4]> = (0..6)
        .map(|i| {
            let t = i as f32 / 5.0;
            let wander = if i > 0 { 0.16 * jitter(i, salt) } else { 0.0 };
            let up = y + hump * (1.0 - t) * (i as f32 * 1.9 + salt as f32).sin().abs() - 0.03 * t;
            let [x, y, z] = round(turn + wander, from + (to - from) * t, up);
            [x, y, z, thick * (1.0 - 0.82 * t)]
        })
        .collect();
    vine(&stations, [sides, 4], material)
}

/// The mound a piece stands on: `lobes` swellings round a middle one, run
/// together. `spread` is how far out they lie, as a share of its radius.
pub(super) fn mound(
    [radius, height]: [f32; 2],
    spread: f32,
    lobes: usize,
    salt: usize,
    cells: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let mut elements = vec![blob_ellipsoid(
        [0.0, height * 0.10, 0.0],
        [radius * 0.62, height * 0.85, radius * 0.62],
        radius * 0.22,
    )];
    for (i, turn) in turns(lobes) {
        let j = |k: usize| jitter(i * 5 + k, salt);
        let size = radius * (0.33 + 0.07 * j(2));
        elements.push(blob_ellipsoid(
            round(
                turn + 0.2 * j(0),
                radius * spread * (1.0 + 0.15 * j(1)),
                height * (0.055 + 0.105 * j(3)),
            ),
            [size, height * (0.60 + 0.15 * j(4)), size],
            radius * 0.16,
        ));
    }
    firm(prim(
        blob_group(elements, cells, material),
        [0.0; 3],
        id_quat(),
    ))
}

/// The roots round a mound of `radius` and `height`, running out to `reach`
/// times its radius, `thick` at their feet.
pub(super) fn skirt(
    [radius, height]: [f32; 2],
    n: usize,
    reach: f32,
    thick: f32,
    salt: usize,
) -> Vec<Generator> {
    turns(n)
        .map(|(i, turn)| {
            let far = radius * reach * (1.0 + 0.14 * step(i, 5, 3, 1.0));
            root(
                turn + 0.2,
                [radius * 0.62, far],
                [thick, height * 0.25, height * 0.45],
                salt + i,
                7,
                if i % 3 == 0 { flesh() } else { creep() },
            )
        })
        .collect()
}

/// A repeating unevenness for the `i`th of a ring: `i * stride` counted in
/// `of` steps, less `middle`.
pub(super) fn step(i: usize, stride: usize, of: usize, middle: f32) -> f32 {
    ((i * stride) % of) as f32 - middle
}

/// An ellipsoid in `mesh` rings by segments.
pub(super) fn lump(
    at: [f32; 3],
    half: [f32; 3],
    mesh: [u32; 2],
    material: SovereignMaterialSettings,
) -> Generator {
    prim(pad(half, [1.0, 1.0], mesh, material), at, id_quat())
}

/// A superellipsoid in `mesh` rings by segments, `square` its two exponents:
/// 1 is round, toward 0 a box.
pub(super) fn pad(
    half: [f32; 3],
    [rise, plan]: [f32; 2],
    [rings, segments]: [u32; 2],
    material: SovereignMaterialSettings,
) -> GeneratorKind {
    let mut kind = superellipsoid(half, rise, plan, material);
    if let GeneratorKind::Superellipsoid {
        latitudes,
        longitudes,
        ..
    } = &mut kind
    {
        (*latitudes, *longitudes) = (rings, segments);
    }
    kind
}

/// A round bead of light or brood.
pub(super) fn bead(at: [f32; 3], radius: f32, material: SovereignMaterialSettings) -> Generator {
    prim(sphere(radius, 3, material), at, id_quat())
}

/// An egg standing on its blunt end at the origin.
pub(super) fn egg(
    radius: f32,
    height: f32,
    sides: u32,
    material: SovereignMaterialSettings,
) -> Generator {
    let outline = [
        (0.0, 0.0),
        (0.55, 0.03),
        (0.90, 0.18),
        (1.0, 0.40),
        (0.88, 0.66),
        (0.56, 0.88),
        (0.18, 0.985),
        (0.0, 1.0),
    ]
    .map(|(r, h)| (radius * r, height * h));
    prim(lathe(&outline, sides, true, material), [0.0; 3], id_quat())
}

/// The cup of petals an [`egg`] of `radius` and `height` sits in: `n` of
/// them from `turn` on, each `wide` (at six of them; fewer are wider).
pub(super) fn sepals(
    foot: [f32; 3],
    lean: Fp4,
    [radius, height]: [f32; 2],
    n: usize,
    wide: f32,
    turn: f32,
    material: SovereignMaterialSettings,
) -> Vec<Generator> {
    turns(n)
        .map(|(i, a)| {
            // No two neighbours of one size, or their edges meet in one
            // plane: with an odd number the last stands beside the first.
            let g = match i {
                _ if i % 2 == 1 => 1.0,
                _ if i > 0 && i + 1 == n => 0.92,
                _ => 0.84,
            };
            let (r, h) = (radius, height * g);
            let run = [
                [r * 0.25, -0.02 * height, r * 0.07],
                [r * 0.92, h * 0.10, r * 0.115],
                [r * 1.13, h * 0.36, r * 0.105],
                [r * 1.10, h * 0.60, r * 0.07],
                [r * 1.34, h * 0.80, 0.003],
            ];
            let petal = blade(
                a + turn,
                &run,
                wide * 6.0 / n as f32,
                [12, 6],
                material.clone(),
            );
            planted(petal, foot, lean)
        })
        .collect()
}

/// A hanging cup, open below, with a lamp inside it, which lights the ground
/// if it is given a `light`. It hangs from `at`, its own origin, so it can
/// sway there.
pub(super) fn bell(
    at: [f32; 3],
    [radius, height]: [f32; 2],
    flare: f32,
    material: SovereignMaterialSettings,
    light: Option<Lamp>,
) -> Generator {
    // A profile runs from the bottom up on its outside and down on its
    // inside, or the cup is inside out.
    let mut outline = [
        (0.0, 0.0),
        (0.45, -0.05),
        (0.80, -0.28),
        (0.92, -0.62),
        (flare, -1.0),
        (flare * 0.93, -0.985),
        (0.80, -0.62),
        (0.66, -0.30),
        (0.0, -0.16),
    ]
    .map(|(r, h)| (radius * r, height * h));
    outline.reverse();
    // It hangs by a stem that reaches the cup's own roof.
    let mut clapper = [
        (0.0, 0.34),
        (0.07, 0.30),
        (0.09, 0.02),
        (0.30, -0.10),
        (0.62, -0.52),
        (0.60, -0.72),
        (0.30, -0.90),
        (0.0, -0.96),
    ]
    .map(|(r, h)| (radius * r, height * h));
    clapper.reverse();
    let clapper = prim(
        lathe(&clapper, 12, true, lamp()),
        [at[0], at[1] - height * 0.46, at[2]],
        id_quat(),
    );
    let clapper = match light {
        Some(light) => shining(clapper, light, -height),
        None => clapper,
    };
    let cup = prim(lathe(&outline, 16, true, material), at, id_quat());
    nest(cup, vec![clapper])
}
