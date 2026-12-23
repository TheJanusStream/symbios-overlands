//! What the site's large pieces are cut from (#972). The six props set the
//! glass, the sign and the claws ([`relic`](super::relic)); here they are
//! grown to the size of a building.
//!
//! One idea runs through every large piece: each is a perfect solid cut
//! clean, and what was cut out of it hangs beside the hole it left, in exact
//! register, with light in the gap. The [`black_monolith`](super::black_monolith)
//! holds the ball its head was hollowed for, the
//! [`glyph_arch`](super::glyph_arch) is the door lifted out of its own wall,
//! the [`levitating_platform`](super::levitating_platform) hangs over the
//! bowl it came from. The poor pieces are the same things after the fall.
//!
//! - **Glass**: [`mirror`], [`satin`] and [`dull`] are the props' three, their
//!   flow drawn out over metres: a large face wears one slow sheen instead of
//!   a pattern.
//! - **Cuts**: [`shaft`], a piece between two level rectangles; [`leaves`], a
//!   slab in two halves with light along its edges; [`hollow`], a round cut
//!   through a slab.
//! - **Writing**: [`Ink`], the props' writing at any size, in one part.

use bevy::math::{Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

use crate::catalogue::items::util::{
    cylinder_tapered, face_uv_offset, glow, id_quat, jitter, lathe, number, prim, quat_x, solid,
    sphere, torus, tube, with_cut,
};
use crate::pds::generator::{FaceKey, UvMapping};
use crate::pds::{
    Fp, Fp2, Fp3, Fp4, Fp64, Generator, GeneratorKind, PrimCommon, Slide, SlideTerm,
    SovereignMaterialSettings, SovereignObsidianConfig, SovereignTextureConfig, TortureParams,
};

use super::relic::{STAR, WHOLE, plain, polished, pool, sign, turned};
use super::{ENERGY_BLUE, GLYPH_CYAN, GLYPH_VIOLET};

/// One tile of a large face's flow (m).
const FLOW: f32 = 7.0;

/// The glass of a large face.
pub(super) fn broad(
    color: [f32; 3],
    sheen: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3([0.92, 0.94, 1.0]),
        roughness: Fp(roughness),
        metallic: Fp(metallic),
        uv_scale: Fp(1.0 / FLOW),
        texture: SovereignTextureConfig::Obsidian(SovereignObsidianConfig {
            color: Fp3(color),
            color_sheen: Fp3(sheen),
            band_cycles_u: Fp64(2.0),
            band_cycles_v: Fp64(1.0),
            band_warp: Fp64(0.34),
            band_sharpness: Fp64(0.25),
            gloss_roughness: Fp(roughness),
            metallic: Fp(metallic),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The polished glass of a cut face.
pub(super) fn mirror() -> SovereignMaterialSettings {
    broad([0.028, 0.033, 0.068], [0.098, 0.121, 0.225], 0.13, 0.25)
}

/// The same glass honed: stands, steps, the ground of a thing.
pub(super) fn satin() -> SovereignMaterialSettings {
    broad([0.052, 0.058, 0.100], [0.112, 0.133, 0.220], 0.34, 0.15)
}

/// The glass with its light long gone.
pub(super) fn dull() -> SovereignMaterialSettings {
    broad([0.080, 0.083, 0.108], [0.145, 0.150, 0.182], 0.58, 0.05)
}

/// The light in a joint.
pub(super) fn seam() -> SovereignMaterialSettings {
    glow(ENERGY_BLUE, 2.2)
}

/// The line of a sign, and its heart.
pub(super) fn inks() -> [SovereignMaterialSettings; 2] {
    [glow(GLYPH_CYAN, 2.2), glow(GLYPH_VIOLET, 2.5)]
}

/// A sign's line and heart once its light has gone.
pub(super) fn faded() -> [SovereignMaterialSettings; 2] {
    [
        plain([0.30, 0.36, 0.41], 0.75),
        plain([0.31, 0.27, 0.40], 0.75),
    ]
}

/// A cut piece standing between two level rectangles, `foot` and `head`: the
/// middle of each, its width and its depth. Its upright edges are cut by
/// `edge`. Pieces that share a wall share one flow of the glass.
pub(super) fn shaft(
    foot: [f32; 5],
    head: [f32; 5],
    edge: f32,
    mut coat: SovereignMaterialSettings,
) -> Generator {
    let [x, y, z, ..] = foot;
    let wide = [3, 4].map(|k| foot[k].max(head[k]));
    let tall = head[1] - y;
    let at = [x, y + tall * 0.5, z];
    coat.uv_offset = face_uv_offset(FaceKey::SideNz, at);
    let short = |of: [f32; 5]| Fp2([1.0 - of[3] / wide[0], 1.0 - of[4] / wide[1]]);
    let common = PrimCommon {
        solid: true,
        torture: TortureParams {
            taper: short(head),
            taper_bottom: short(foot),
            shear: Fp2([head[0] - x, head[2] - z]),
            ..Default::default()
        },
        ..PrimCommon::with_material(coat)
    };
    let kind = GeneratorKind::Bevel {
        size: Fp3([wide[0], tall, wide[1]]),
        bevel: Fp(edge),
        bevel_segments: 1,
        common,
    };
    prim(kind, at, id_quat())
}

/// An upright block between two corners.
pub(super) fn cut_block(
    low: [f32; 3],
    high: [f32; 3],
    edge: f32,
    coat: SovereignMaterialSettings,
) -> Generator {
    let [x, z] = [0, 2].map(|k| (low[k] + high[k]) * 0.5);
    let [wide, deep] = [0, 2].map(|k| high[k] - low[k]);
    shaft(
        [x, low[1], z, wide, deep],
        [x, high[1], z, wide, deep],
        edge,
        coat,
    )
}

/// Two half slabs back to back between two corners, `joint` metres apart.
/// The light in the joint between them is [`Ink::joint`]'s.
pub(super) fn leaves(
    low: [f32; 3],
    high: [f32; 3],
    joint: f32,
    edge: f32,
    coat: &SovereignMaterialSettings,
) -> Vec<Generator> {
    let z = (low[2] + high[2]) * 0.5;
    let half = joint * 0.5;
    vec![
        cut_block(low, [high[0], high[1], z - half], edge, coat.clone()),
        cut_block([low[0], low[1], z + half], high, edge, coat.clone()),
    ]
}

/// How much wider than its hole a round cut's collar is.
const COLLAR: f32 = 1.3;

/// A round cut through a slab `wide` metres to either side of `at`: the half
/// of it that opens toward `side` (1 up, a cradle; -1 down, an arch). The
/// slab's own block ends [`hollow_ends`] short of the cut's middle; from
/// there these walls carry it on. The collar round the hole is cut from the
/// piece's own glass and stands a hair proud on both faces.
pub(super) fn hollow(
    at: [f32; 3],
    radius: f32,
    wide: f32,
    deep: f32,
    side: f32,
    coat: &SovereignMaterialSettings,
) -> Vec<Generator> {
    debug_assert!(wide >= radius * COLLAR, "the collar leaves the slab");
    let turns = if side > 0.0 { [0.5, 1.0] } else { [0.0, 0.5] };
    let mut kind = with_cut(
        tube(
            radius * COLLAR,
            radius,
            deep + 0.03,
            40,
            SovereignMaterialSettings {
                uv_scale: Fp(1.0 / FLOW),
                ..coat.clone()
            },
        ),
        turns,
        WHOLE,
        0.0,
    );
    kind.set_uv_mapping(UvMapping::Box);
    let mut parts = vec![prim(kind, at, quat_x(-FRAC_PI_2))];
    // Between the hole and the collar's rim there is room for two steps. The
    // walls end a hair short of the collar's own ends.
    for x in [-1.0, 1.0] {
        for (inner, from, to) in [(1.03, 0.012, 0.78), (0.70, 0.78, 1.04)] {
            let ends = [inner * radius, wide].map(|out| at[0] + x * out);
            let ups = [from, to].map(|up| at[1] - side * up * radius);
            let half = deep * 0.5;
            parts.push(cut_block(
                [ends[0].min(ends[1]), ups[0].min(ups[1]), at[2] - half],
                [ends[0].max(ends[1]), ups[0].max(ups[1]), at[2] + half],
                0.004,
                coat.clone(),
            ));
        }
    }
    parts
}

/// How far from a round cut's middle the slab's own block ends.
pub(super) fn hollow_ends(radius: f32) -> f32 {
    1.04 * radius
}

/// A ball in two halves, a seam of light round its waist, round `at`.
pub(super) fn ball(radius: f32, at: [f32; 3], turn: Fp4) -> Vec<Generator> {
    let gap = radius * 0.012;
    let mut parts = vec![prim(
        cylinder_tapered(
            radius * 0.975,
            gap * 2.0 + 0.01,
            48,
            0.0,
            glow(GLYPH_CYAN, 2.4),
        ),
        [0.0; 3],
        id_quat(),
    )];
    for up in [gap, -gap] {
        parts.push(half_ball(radius, up, up.signum(), polished()));
    }
    turned(parts, turn, at)
}

/// Half a ball lying on its cut face at height `y`, its dome toward `side`.
pub(super) fn half_ball(
    radius: f32,
    y: f32,
    side: f32,
    coat: SovereignMaterialSettings,
) -> Generator {
    const RINGS: usize = 12;
    let mut outline = vec![(0.0, 0.0), (radius * 0.985, 0.0)];
    outline.extend((0..=RINGS).map(|k| {
        let (up, out) = (FRAC_PI_2 * (k as f32 / RINGS as f32).max(0.012)).sin_cos();
        (radius * out.max(0.0), radius * up)
    }));
    if let Some(top) = outline.last_mut() {
        top.0 = 0.0;
    }
    let turn = if side > 0.0 {
        id_quat()
    } else {
        quat_x(std::f32::consts::PI)
    };
    prim(lathe(&outline, 40, true, coat), [0.0, y, 0.0], turn)
}

/// A small star, `radius` metres round.
pub(super) fn star(radius: f32, at: [f32; 3]) -> Generator {
    prim(sphere(radius, 4, glow(STAR, 3.0)), at, id_quat())
}

/// `part` and all it carries, no longer in a visitor's way: what moves has no
/// collider.
pub(super) fn airy(mut part: Generator) -> Generator {
    if let Some(common) = part.kind.common_mut() {
        common.solid = false;
    }
    part.children = part.children.into_iter().map(airy).collect();
    part
}

/// `part` rising and sinking by `far` metres, once in `period` seconds. A
/// slide runs along the part's own axes, so a part laid on its side needs its
/// own name for up.
pub(super) fn breathing(mut part: Generator, far: f32, period: f32, phase: f32) -> Generator {
    let own = Quat::from_array(part.transform.rotation.0).inverse() * Vec3::Y;
    part.slide = Some(Slide::along(
        own.to_array().map(|v| (v * 1e4).round() / 1e4),
        SlideTerm::Swing {
            amplitude: Fp(far),
            period: Fp(period),
            phase: Fp(phase),
        },
    ));
    part
}

/// A round stand of two steps: its outline from the ground up, `radius` at
/// its foot and `high` over the ground.
pub(super) fn stand(radius: f32, high: f32, coat: SovereignMaterialSettings) -> Generator {
    let step = high * 0.48;
    let inner = radius * 0.90;
    let outline = [
        (0.0, 0.0),
        (radius, 0.0),
        (radius, step - 0.05),
        (radius - 0.05, step),
        (inner, step),
        (inner, high - 0.05),
        (inner - 0.05, high),
        (0.0, high),
    ];
    prim(solid(lathe(&outline, 48, false, coat)), [0.0; 3], id_quat())
}

/// A dark pool with the sign written across it, facing up from `at`.
/// `fine` is the breadth of its lines for every metre of its radius.
pub(super) fn written_pool(radius: f32, fine: f32, at: [f32; 3]) -> Vec<Generator> {
    let [line, heart] = inks();
    let [x, y, z] = at;
    let mut parts = vec![prim(
        cylinder_tapered(radius * 1.16, 0.05, 48, 0.0, pool()),
        [x, y - 0.02, z],
        id_quat(),
    )];
    parts.extend(turned(
        sign(radius, radius * fine, line, heart),
        id_quat(),
        [x, y + 0.006, z],
    ));
    parts
}

/// The sign on its dark plate, on a wall at `at`: `front` faces -Z, else +Z.
pub(super) fn plate(
    radius: f32,
    at: [f32; 3],
    front: bool,
    [line, heart]: [SovereignMaterialSettings; 2],
    ground: SovereignMaterialSettings,
) -> Vec<Generator> {
    let mut parts = vec![prim(
        cylinder_tapered(radius * 1.15, 0.03, 48, 0.0, ground),
        [0.0, -0.002, 0.0],
        id_quat(),
    )];
    let raised = turned(
        sign(radius, radius * 0.030, line, heart),
        id_quat(),
        [0.0, 0.014, 0.0],
    );
    parts.extend(raised);
    let turn = if front { -FRAC_PI_2 } else { FRAC_PI_2 };
    turned(parts, quat_x(turn), at)
}

/// A thin ring standing upright round `at`, kept from turn `from` to turn
/// `to`: 0 is toward +X, a quarter is up.
pub(super) fn upright_ring(
    radius: f32,
    stroke: f32,
    span: [f32; 2],
    at: [f32; 3],
    coat: SovereignMaterialSettings,
) -> Generator {
    let ring = super::relic::ring(radius, stroke, span, [0.0; 3], coat);
    turned(vec![ring], quat_x(-FRAC_PI_2), at).remove(0)
}

/// A thread of light with `sides` corners lying round `at`.
pub(super) fn thread(radius: f32, stroke: f32, sides: u32, at: [f32; 3]) -> Generator {
    let mut kind = torus(stroke, radius, seam());
    if let GeneratorKind::Torus {
        minor_resolution,
        major_resolution,
        ..
    } = &mut kind
    {
        (*minor_resolution, *major_resolution) = (6, sides);
    }
    prim(kind, at, id_quat())
}

/// Straight strokes of light, written into one part. A stroke is a box: its
/// middle, its size, and whether it is one of the second hue.
#[derive(Default)]
pub(super) struct Ink {
    strokes: Vec<([f32; 3], [f32; 3], bool)>,
}

impl Ink {
    /// The most strokes in one list of the grammar, under the parser's limit.
    const LISTED: usize = 200;

    pub(super) fn stroke(&mut self, at: [f32; 3], size: [f32; 3]) {
        self.strokes.push((at, size, false));
    }

    pub(super) fn mark(&mut self, at: [f32; 3], size: [f32; 3]) {
        self.strokes.push((at, size, true));
    }

    /// The light in the joint of [`leaves`] of the same corners: a line up
    /// either side and one along the head and the foot.
    pub(super) fn joint(&mut self, low: [f32; 3], high: [f32; 3], joint: f32) {
        let [x, y, z] = [0, 1, 2].map(|k| (low[k] + high[k]) * 0.5);
        let [wide, tall] = [0, 1].map(|k| high[k] - low[k]);
        let deep = joint + 0.004;
        for side in [-1.0, 1.0] {
            let out = wide * 0.5 - 0.05;
            self.stroke([x + side * out, y, z], [0.06, tall - 0.04, deep]);
            let up = tall * 0.5 - 0.05;
            self.stroke([x, y + side * up, z], [wide - 0.16, 0.06, deep]);
        }
    }

    /// Writing read outward from a stem that hangs from `top` on a wall whose
    /// outside lies toward `out` (-1 the front, 1 the back): `rows` lines of
    /// marks, `size` times as large as the glyph stone's. `lean` is how far
    /// the wall runs toward `out` for every metre down; no mark ends more
    /// than `reach` from the stem, asked for each row's height.
    pub(super) fn lines(
        &mut self,
        top: [f32; 3],
        [out, lean]: [f32; 2],
        rows: usize,
        size: f32,
        reach: impl Fn(f32) -> f32,
    ) {
        const MARKS: [f32; 4] = [0.035, 0.06, 0.10, 0.10];
        let [x, y, z] = top;
        let deep = 0.012 * size.min(3.0);
        let wall = |down: f32| z + out * (deep * 0.25 + lean * down);
        let pitch = 0.083 * size;
        let long = pitch * (rows as f32 - 0.4);
        self.stroke(
            [x, y - long * 0.5, wall(long * 0.5)],
            [0.012 * size, long, deep],
        );
        for row in 0..rows {
            let down = pitch * (row as f32 + 0.5);
            let room = reach(y - down);
            for (turn, side) in [-1.0, 1.0].into_iter().enumerate() {
                let salt = turn * 31 + 7;
                let count = 1 + ((jitter(row, salt) + 1.0) * 1.49) as usize;
                let mut from = 0.045 * size;
                for k in 0..count {
                    let pick = (jitter(row * 5 + k, salt + 1) + 1.0) * 1.99;
                    let wide = MARKS[pick as usize] * size;
                    if from + wide > room {
                        break;
                    }
                    let middle = [x + side * (from + wide * 0.5), y - down, wall(down)];
                    let bar = [wide, 0.016 * size, deep];
                    if (row * 3 + k + turn) % 7 == 3 {
                        self.mark(middle, bar);
                    } else {
                        self.stroke(middle, bar);
                    }
                    from += wide + 0.028 * size;
                }
            }
        }
    }

    /// Only the strokes on the `side` of X: the writing on one half of a stone
    /// that has split along its stem.
    pub(super) fn half(mut self, side: f32) -> Self {
        self.strokes.retain(|stroke| stroke.0[0] * side > 0.01);
        self
    }

    /// Every stroke in one part: plain ones in `line`, marks in `mark`.
    pub(super) fn dry(self, [line, mark]: [SovereignMaterialSettings; 2]) -> Generator {
        let ends = |axis: usize| {
            let all = self.strokes.iter().map(|stroke| stroke.0[axis]);
            all.fold([f32::MAX, f32::MIN], |[lo, hi], v| [lo.min(v), hi.max(v)])
        };
        let short = |v: f32| (v * 100.0).round() / 100.0;
        let [x, y, z] = [ends(0), ends(1), ends(2)];
        let home = [(x[0] + x[1]) / 2.0, y[0], (z[0] + z[1]) / 2.0].map(short);
        let room = [x, y, z].map(|[lo, hi]| short(hi - lo).max(0.2));
        let mut rules = String::from(
            "\nA(x,y,z,w,h,d)-->Mat(\"A\") C(x,y,z,w,h,d)\
             \nB(x,y,z,w,h,d)-->Mat(\"B\") C(x,y,z,w,h,d)\
             \nC(x,y,z,w,h,d)-->Translate(x-split.i-w/2,y-h/2,z-d/2) Size(w,h,d) I(\"Bar\")",
        );
        let mut pages = Vec::new();
        for (i, page) in self.strokes.chunks(Self::LISTED).enumerate() {
            let calls: Vec<String> = page
                .iter()
                .map(|(at, size, second)| {
                    let hue = if *second { 'B' } else { 'A' };
                    let at = [0, 1, 2].map(|k| number(at[k] - home[k]));
                    let size = size.map(number);
                    format!("1:{hue}({},{})", at.join(","), size.join(","))
                })
                .collect();
            rules.push_str(&format!(
                "\nP{i}-->Translate(-split.i,0,0) Size({},1,1) Split(X) {{{}}}",
                calls.len(),
                calls.join("|")
            ));
            pages.push(format!("1:P{i}"));
        }
        let lot = format!(
            "Lot-->Size({},1,1) Split(X) {{{}}}",
            pages.len(),
            pages.join("|")
        );
        let kind = GeneratorKind::Shape {
            grammar_source: lot + &rules,
            root_rule: "Lot".to_string(),
            footprint: Fp3(room),
            seed: 1,
            materials: [("A".to_string(), line), ("B".to_string(), mark)].into(),
            round_meshes: Vec::new(),
            solid_meshes: vec!["None".to_string()],
        };
        prim(kind, home, id_quat())
    }
}
