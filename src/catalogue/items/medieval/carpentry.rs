//! How the town is framed and roofed (#972): oak members and the curved
//! knees that brace them, daub walls between them, roofs of small red tiles
//! that have sagged with age, leaded casements, plank doors, joists that end
//! in painted noses, and the horn lantern every street hangs out.
//!
//! Every part faces the front (-Z) and is drawn but not solid until
//! [`firm`] makes it so. A wall is drawn standing on the origin with its face
//! at Z = 0 and is carried to its place.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::catalogue::items::fx::light::{Lamp, lit};
use crate::catalogue::items::util::{
    carried, cuboid_tapered, cuboid_tapered_xz, cut_round, drum, firm, glow, hoop, id_quat, limb,
    plane, plus, prim, quarter_turn, quat_mul, quat_x, quat_y, quat_z, slab, tipped, tooth, tube,
    turned, up_along, with_cut, worn,
};
use crate::pds::generator::PrimCommon;
use crate::pds::{Fp, Fp2, Fp3, Generator, GeneratorKind, SovereignMaterialSettings};

use super::coats::{Coat, FLAME};

/// A square member from `a` to `b`, its grain along it: `wide` across the
/// wall it lies in, `deep` through it.
pub(in crate::catalogue::items) fn beam(
    a: [f32; 3],
    b: [f32; 3],
    [wide, deep]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let along = [0, 1, 2].map(|i| b[i] - a[i]);
    let long = along.iter().map(|d| d * d).sum::<f32>().sqrt();
    let middle = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
    let grain = quarter_turn(coat.into());
    prim(
        cuboid_tapered([wide, long, deep], 0.0, grain),
        middle,
        up_along(along),
    )
}

/// An oak knee grown in a curve, a quarter round of `radius` in the corner at
/// `corner`: it opens toward `open`, signs on X and Y, and lies in the plane
/// of the front.
pub(in crate::catalogue::items) fn knee(
    corner: [f32; 3],
    open: [f32; 2],
    radius: f32,
    [wide, deep]: [f32; 2],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let begin = match (open[0] > 0.0, open[1] > 0.0) {
        (false, false) => 0.0,
        (true, false) => 0.25,
        (true, true) => 0.5,
        (false, true) => 0.75,
    };
    let kind = with_cut(
        tube(
            radius + wide / 2.0,
            radius - wide / 2.0,
            deep,
            28,
            coat.into(),
        ),
        [begin, begin + 0.25],
        [0.0, 1.0],
        0.0,
    );
    let middle = plus(corner, [open[0] * radius, open[1] * radius, 0.0]);
    prim(kind, middle, quat_x(-FRAC_PI_2))
}

// ---------------------------------------------------------------------------
// Walls
// ---------------------------------------------------------------------------

/// How far a wall's posts, rails, plates and knees stand out from its daub:
/// each by its own, so that no two share a face.
const POST: f32 = 0.060;
const RAIL: f32 = 0.048;
const PLATE: f32 = 0.075;
const KNEE: f32 = 0.036;

/// An oak frame before a wall that stands on the origin with its face at
/// Z = 0.
pub(super) struct Framing<'a> {
    pub wide: f32,
    pub tall: f32,
    /// How thick its members are.
    pub member: f32,
    /// Where its posts stand on X, and its rails lie on Y.
    pub posts: &'a [f32],
    pub rails: &'a [f32],
    /// Its knees: the corner on X and Y, which way it opens, and its radius.
    pub knees: &'a [([f32; 2], [f32; 2], f32)],
}

impl Framing<'_> {
    /// Sill and plate, posts, rails and knees.
    pub fn of(&self, oak: Coat) -> Vec<Generator> {
        let m = self.member;
        // A member from Z = `out` before the wall to some 4 cm inside it, the
        // deeper the prouder, so that no two backs lie in one plane either.
        let flat =
            |x: f32, y: f32, w: f32, out: f32| slab([w, m, out * 1.5], [x, y, -out * 0.25], oak);
        let mut parts = vec![
            flat(0.0, m / 2.0, self.wide + 0.04, PLATE),
            flat(0.0, self.tall - m / 2.0, self.wide + 0.04, PLATE),
        ];
        for &x in self.posts {
            let z = -POST * 0.25;
            parts.push(beam(
                [x, 0.02, z],
                [x, self.tall - 0.045, z],
                [m, POST * 1.5],
                oak,
            ));
        }
        for &y in self.rails {
            parts.push(flat(0.0, y, self.wide - 0.02, RAIL));
        }
        for &([x, y], open, radius) in self.knees {
            let at = [x, y, -KNEE * 0.25];
            parts.push(knee(at, open, radius, [m * 0.9, KNEE * 1.5], oak));
        }
        parts
    }
}

/// A daub wall behind its [`Framing`], solid, 0.2 thick, a little smaller
/// than its frame, and each length of wall by its own measure: two that
/// meet at a corner end at unequal heights.
pub(super) fn framed(framing: &Framing, daub: Coat, oak: Coat) -> Vec<Generator> {
    let [wide, tall] = [framing.wide, framing.tall];
    let short = 0.004 + 0.005 * wide;
    let mut parts = vec![firm(slab(
        [wide - 0.05, tall - 2.0 * short, 0.20],
        [0.0, tall / 2.0, 0.10],
        daub,
    ))];
    parts.extend(framing.of(oak));
    parts
}

/// The four corner posts of a room `half` its size on X and Z round `at`.
pub(in crate::catalogue::items) fn corners(
    at: [f32; 3],
    half: [f32; 2],
    tall: f32,
    size: f32,
    coat: Coat,
) -> Vec<Generator> {
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        for f in [-1.0, 1.0] {
            let foot = plus(at, [e * half[0], 0.0, f * half[1]]);
            parts.push(firm(beam(
                foot,
                plus(foot, [0.0, tall - 0.015, 0.0]),
                [size, size],
                coat,
            )));
        }
    }
    parts
}

/// The triangle of wall under a roof's end, `wide` at its foot, standing on
/// `foot`; it faces the front.
pub(in crate::catalogue::items) fn gable(
    [wide, tall, thick]: [f32; 3],
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    firm(prim(
        cuboid_tapered_xz([wide, tall, thick], [0.99, 0.0], coat.into()),
        plus(foot, [0.0, tall / 2.0, 0.0]),
        id_quat(),
    ))
}

/// A square ring that faces the front: a frame `bar` wide round an opening
/// of `size`, `deep` through.
pub(in crate::catalogue::items) fn ring(
    [wide, tall]: [f32; 2],
    bar: f32,
    deep: f32,
    at: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let outer = [wide + 2.0 * bar, tall + 2.0 * bar];
    let bore = (wide / outer[0] + tall / outer[1]) / 2.0;
    let kind = with_cut(
        cuboid_tapered([outer[0], deep, outer[1]], 0.0, coat.into()),
        [0.0, 1.0],
        [0.0, 1.0],
        bore,
    );
    prim(kind, at, quat_x(FRAC_PI_2))
}

/// A casement of small leaded panes, its middle at `at` on a wall's face: an
/// oak frame that stands out, the panes set back in it, candlelight behind
/// them from dusk, and a sill.
pub(in crate::catalogue::items) fn casement(
    at: [f32; 3],
    [wide, tall]: [f32; 2],
    [across, up]: [u32; 2],
) -> Vec<Generator> {
    vec![
        ring(
            [wide, tall],
            0.07,
            0.17,
            plus(at, [0.0, 0.0, -0.045]),
            Coat::Oak,
        ),
        slab(
            [wide + 0.02, tall + 0.02, 0.05],
            plus(at, [0.0, 0.0, -0.005]),
            Coat::Candlelit,
        ),
        prim(
            plane([wide + 0.02, tall + 0.02], Coat::Leaded(across, up).into()),
            plus(at, [0.0, 0.0, -0.080]),
            quat_x(-FRAC_PI_2),
        ),
        slab(
            [wide + 0.26, 0.075, 0.24],
            plus(at, [0.0, -tall / 2.0 - 0.085, -0.08]),
            Coat::Oak,
        ),
    ]
}

/// A pair of shutters laid back beside a [`casement`] of the same size.
pub(in crate::catalogue::items) fn shutters(
    at: [f32; 3],
    [wide, tall]: [f32; 2],
    paint: Coat,
) -> Vec<Generator> {
    let leaf = wide / 2.0;
    let mut parts = Vec::new();
    for e in [-1.0, 1.0] {
        let x = e * (wide / 2.0 + 0.10 + leaf / 2.0);
        parts.push(slab(
            [leaf, tall + 0.06, 0.05],
            plus(at, [x, 0.0, -0.085]),
            paint,
        ));
        for up in [-0.3, 0.3] {
            parts.push(slab(
                [leaf * 0.86, 0.05, 0.04],
                plus(at, [x - e * 0.02, tall * up, -0.118]),
                Coat::Iron,
            ));
        }
    }
    parts
}

/// A shut door of upright planks, its foot at `foot` on a wall's face: two
/// iron straps, a ring to pull, and an oak frame.
pub(in crate::catalogue::items) fn door(
    foot: [f32; 3],
    [wide, tall]: [f32; 2],
    paint: Coat,
) -> Vec<Generator> {
    let up = |x: f32, y: f32, z: f32| plus(foot, [x, y, z]);
    let mut parts = vec![firm(slab(
        [wide, tall, 0.08],
        up(0.0, tall / 2.0, -0.01),
        paint,
    ))];
    for e in [-1.0, 1.0] {
        let x = e * (wide / 2.0 + 0.07);
        parts.push(beam(
            up(x, 0.0, -0.04),
            up(x, tall + 0.04, -0.04),
            [0.17, 0.18],
            Coat::Oak,
        ));
    }
    parts.push(slab(
        [wide + 0.46, 0.19, 0.22],
        up(0.0, tall + 0.10, -0.045),
        Coat::Oak,
    ));
    for y in [0.22, 0.78] {
        parts.push(slab(
            [wide * 0.86, 0.06, 0.03],
            up(-wide * 0.05, tall * y, -0.055),
            Coat::Iron,
        ));
    }
    parts.push(tipped(
        hoop(
            [0.065, 0.013],
            [6, 14],
            up(wide * 0.34, tall * 0.48, -0.07),
            Coat::Iron,
        ),
        quat_x(FRAC_PI_2 - 0.15),
    ));
    parts
}

/// The joists of a floor that juts out, seen end on along the front: a
/// painted nose to each, by turns red, gold and blue.
pub(in crate::catalogue::items) fn noses(xs: &[f32], y: f32, z: f32, size: f32) -> Vec<Generator> {
    const PAINT: [Coat; 3] = [Coat::Vermilion, Coat::Gold, Coat::Lapis];
    xs.iter()
        .enumerate()
        .map(|(i, &x)| {
            worn(
                [size * 0.78, size, size * 1.5],
                size * 0.12,
                [x, y, z],
                PAINT[i % PAINT.len()],
            )
        })
        .collect()
}

/// `n` places along X, `span` from the first to the last.
pub(in crate::catalogue::items) fn along(n: usize, span: f32) -> Vec<f32> {
    (0..n)
        .map(|i| span * (i as f32 / (n - 1) as f32 - 0.5))
        .collect()
}

// ---------------------------------------------------------------------------
// Roofs
// ---------------------------------------------------------------------------

/// A steep gabled roof with its ridge along X, sagging toward its middle.
#[derive(Clone, Copy)]
pub(super) struct Roof {
    /// Under the middle of its ridge, at the height of its eaves.
    pub at: [f32; 3],
    /// How long its ridge is, how far an eave stands out from under it, and
    /// how high it stands over its eaves.
    pub long: f32,
    pub run: f32,
    pub rise: f32,
    /// How far its middle has sunk, and how thick it lies.
    pub sag: f32,
    pub thick: f32,
}

impl Roof {
    /// Raised so that it lies on walls `half` a room's depth from under its
    /// ridge that end at `top`, wherever it sags.
    pub fn on_walls(mut self, half: f32, top: f32) -> Self {
        self.at[1] = top - self.rise * (1.0 - half / self.run) + self.sag;
        self
    }

    /// The wall under its end toward `end` (a sign on X), `inset` from the
    /// roof's own end: a gable from `top` over a room `half` as deep, its
    /// collar and its king post.
    pub fn gable_end(
        &self,
        end: f32,
        inset: f32,
        [half, top]: [f32; 2],
        daub: Coat,
        oak: Coat,
    ) -> Vec<Generator> {
        let tall = self.at[1] + self.rise - top;
        let mut parts = vec![gable([2.0 * half, tall, 0.20], [0.0, 0.0, 0.10], daub)];
        let z = -0.025;
        parts.push(slab(
            [2.0 * half * 0.52, 0.13, 0.11],
            [0.0, tall * 0.45, z],
            oak,
        ));
        parts.push(beam(
            [0.0, 0.02, z - 0.012],
            [0.0, tall * 0.93, z - 0.012],
            [0.13, 0.11],
            oak,
        ));
        for e in [-1.0, 1.0] {
            parts.push(knee(
                [e * 0.05, 0.02, z + 0.014],
                [e, 1.0],
                half * 0.40,
                [0.12, 0.11],
                oak,
            ));
        }
        let x = self.at[0] + end * (self.long / 2.0 - inset);
        carried(parts, [x, top, self.at[2]], quat_y(-end * FRAC_PI_2), 1.0)
    }

    /// How long a slope is, ridge to eave.
    fn slope(&self) -> f32 {
        self.run.hypot(self.rise)
    }

    /// Its two slopes, each in two halves that rise from the sunk middle.
    /// `soft` rounds their edges, as straw's are.
    pub fn slopes(&self, coat: impl Into<SovereignMaterialSettings>, soft: bool) -> Vec<Generator> {
        let mut coat: SovereignMaterialSettings = coat.into();
        let (long, slope) = (self.long / 2.0, self.slope());
        // Whole tiles of the texture from ridge to eave, so that the courses
        // of the two halves, whose sides are turned about, meet.
        coat.uv_scale = Fp((coat.uv_scale.0 * slope).round().max(1.0) / slope);
        let mut parts = Vec::new();
        if self.sag == 0.0 {
            for face in [-1.0_f32, 1.0] {
                let turn = quat_x(face * self.rise.atan2(self.run));
                let lift = turned(turn, [0.0, self.thick / 2.0, 0.0]);
                let at = [0.0, self.rise / 2.0, face * self.run / 2.0];
                let size = [self.long, self.thick, slope];
                let slab = cuboid_tapered(size, 0.0, coat.clone());
                parts.push(firm(prim(slab, plus(self.at, plus(at, lift)), turn)));
            }
            return parts;
        }
        for face in [-1.0_f32, 1.0] {
            // Out of the slope, and down it.
            let out = [0.0, self.run / slope, face * self.rise / slope];
            let lift = self.thick / 2.0;
            for half in [-1.0_f32, 1.0] {
                // Local Y runs out along the ridge, local Z out of the slope,
                // local X down the slope or up it.
                let hand = half * face;
                let turn = quat_mul(
                    quat_x(face * self.rise.atan2(self.run) - FRAC_PI_2),
                    quat_z(-half * FRAC_PI_2),
                );
                let turn = if turned(turn, [0.0, 0.0, 1.0])[1] < 0.0 {
                    quat_mul(turn, quat_y(PI))
                } else {
                    turn
                };
                let rise = |axis: [f32; 3]| turned(turn, axis)[1] * self.sag;
                let mut tiles = coat.clone();
                tiles.uv_rotation = Fp(90.0 * hand);
                let mut common = PrimCommon::with_material(tiles);
                common.torture.bend = Fp3([rise([1.0, 0.0, 0.0]), 0.0, rise([0.0, 0.0, 1.0])]);
                let size = Fp3([slope, long, self.thick]);
                let kind = if soft {
                    GeneratorKind::Bevel {
                        size,
                        bevel: Fp(self.thick * 0.42),
                        bevel_segments: 3,
                        common,
                    }
                } else {
                    GeneratorKind::Cuboid { size, common }
                };
                let at = [
                    half * long / 2.0,
                    self.rise / 2.0 - self.sag + lift * out[1],
                    face * self.run / 2.0 + lift * out[2],
                ];
                parts.push(firm(prim(kind, plus(self.at, at), turn)));
            }
        }
        parts
    }

    /// The height of its ridge at `x` from its middle.
    pub fn ridge_at(&self, x: f32) -> f32 {
        let t = (2.0 * x / self.long).abs();
        self.at[1] + self.rise - self.sag * (1.0 - t * t)
    }

    /// What lies along its ridge, `thick` round: tiles, or a roll of straw.
    pub fn ridge(&self, thick: f32, coat: Coat) -> Generator {
        let half = self.long / 2.0 + 0.03;
        let stations = [-1.0, -0.6, -0.2, 0.2, 0.6, 1.0].map(|u: f32| {
            let y = self.ridge_at(u * self.long / 2.0) + self.thick * 0.75;
            [self.at[0] + u * half, y, self.at[2], thick]
        });
        limb(&stations, [8, 2], coat)
    }

    /// The boards along its two ends' slopes, crossed at the top.
    pub fn barges(&self, coat: impl Into<SovereignMaterialSettings>) -> Vec<Generator> {
        let coat: SovereignMaterialSettings = coat.into();
        let mut parts = Vec::new();
        for (i, end) in [-1.0_f32, 1.0].into_iter().enumerate() {
            for (k, face) in [-1.0_f32, 1.0].into_iter().enumerate() {
                let x = end * (self.long / 2.0 + 0.035 + 0.012 * ((i + k) % 2) as f32);
                let t = 1.05;
                let low = [x, self.rise * (1.0 - t), face * self.run * t];
                let high = [x, self.rise + 0.10, -face * 0.10 * self.run / self.rise];
                parts.push(beam(
                    plus(self.at, low),
                    plus(self.at, high),
                    [0.075, 0.24],
                    coat.clone(),
                ));
            }
        }
        parts
    }
}

/// A turned finial for a roof's end: a knob under a point, `tall` high.
pub(in crate::catalogue::items) fn finial(foot: [f32; 3], tall: f32, coat: Coat) -> Generator {
    let outline = [
        (0.10, 0.0),
        (0.10, 0.10),
        (0.045, 0.16),
        (0.13, 0.32),
        (0.13, 0.42),
        (0.045, 0.56),
        (0.06, 0.62),
        (0.008, 1.0),
    ]
    .map(|(r, y)| (r * tall, y * tall));
    cut_round(&outline, 10, foot, coat)
}

/// A window under a little gable of its own, standing out of a roof's front
/// slope: `at` is the middle of its foot, `wide` its cheeks' width, and it
/// runs back `deep`.
pub(in crate::catalogue::items) fn dormer(
    at: [f32; 3],
    [wide, tall, deep]: [f32; 3],
    daub: Coat,
    tiles: Coat,
) -> Vec<Generator> {
    let mut parts = vec![firm(slab(
        [wide, tall, deep],
        plus(at, [0.0, tall / 2.0, deep / 2.0]),
        daub,
    ))];
    let rise = wide * 0.85;
    parts.push(gable(
        [wide, rise, 0.10],
        plus(at, [0.0, tall - 0.01, 0.055]),
        daub,
    ));
    let slope = (wide / 2.0 + 0.16).hypot(rise + 0.27);
    let lean = (wide / 2.0 + 0.16).atan2(rise + 0.27);
    for e in [-1.0, 1.0] {
        let turn = quat_z(e * lean);
        let middle = [
            e * (wide / 4.0 + 0.08 + 0.03),
            tall + (rise - 0.27) / 2.0 + 0.04,
            deep / 2.0 - 0.12,
        ];
        parts.push(prim(
            cuboid_tapered([0.07, slope, deep + 0.24], 0.0, tiles.into()),
            plus(at, middle),
            turn,
        ));
        parts.push(beam(
            plus(at, [e * wide / 2.0, 0.012, -0.02]),
            plus(at, [e * wide / 2.0, tall - 0.012, -0.02]),
            [0.11, 0.12],
            Coat::Oak,
        ));
    }
    parts.push(slab(
        [wide + 0.14, 0.11, 0.13],
        plus(at, [0.0, tall, -0.03]),
        Coat::Oak,
    ));
    parts.extend(casement(
        plus(at, [0.0, tall * 0.5, 0.0]),
        [wide - 0.36, tall * 0.62],
        [3, 4],
    ));
    parts.push(finial(
        plus(at, [0.0, tall + rise + 0.05, -0.08]),
        0.42,
        Coat::Gold,
    ));
    parts
}

// ---------------------------------------------------------------------------
// Light, and small fittings
// ---------------------------------------------------------------------------

/// A horn lantern hanging `drop` under `hook` on an iron rod, its flame
/// `over` metres above what it lights.
pub(in crate::catalogue::items) fn lantern(hook: [f32; 3], drop: f32, over: f32) -> Vec<Generator> {
    let down = |y: f32| plus(hook, [0.0, -drop - y, 0.0]);
    let horn = drum(0.085, 0.24, 8, down(0.24), glow(FLAME, 2.2));
    let cap = cut_round(
        &[
            (0.0, -0.005),
            (0.135, 0.0),
            (0.135, 0.02),
            (0.06, 0.09),
            (0.03, 0.14),
            (0.0, 0.14),
        ],
        8,
        down(0.12),
        Coat::Iron,
    );
    let mut parts = vec![
        drum(
            0.014,
            drop + 0.03,
            5,
            plus(hook, [0.0, -drop / 2.0 + 0.015, 0.0]),
            Coat::Iron,
        ),
        cap,
        lit(horn, Lamp::Flame { over }),
        drum(0.115, 0.04, 8, down(0.375), Coat::Iron),
        tooth(0.05, 0.07, 6, down(0.42), Coat::Iron),
    ];
    for i in 0..4 {
        let turn = PI / 4.0 + i as f32 * FRAC_PI_2;
        let [x, z] = [0.092 * turn.cos(), 0.092 * turn.sin()];
        parts.push(slab(
            [0.016, 0.25, 0.016],
            plus(down(0.24), [x, 0.0, z]),
            Coat::Iron,
        ));
    }
    parts
}

/// An iron bracket for a lantern or a sign: an arm out from `root` to `tip`
/// and a scroll under it.
pub(in crate::catalogue::items) fn bracket(root: [f32; 3], tip: [f32; 3]) -> Vec<Generator> {
    let along = [tip[0] - root[0], tip[2] - root[2]];
    let on = |t: f32, down: f32| {
        [
            root[0] + along[0] * t,
            root[1] - down,
            root[2] + along[1] * t,
        ]
    };
    let station = |t: f32, down: f32, thick: f32| {
        let [x, y, z] = on(t, down);
        [x, y, z, thick]
    };
    let long = along[0].hypot(along[1]);
    vec![
        beam(root, tip, [0.035, 0.035], Coat::Iron),
        limb(
            &[
                station(0.02, long * 0.62, 0.016),
                station(0.22, long * 0.46, 0.017),
                station(0.52, long * 0.22, 0.017),
                station(0.78, long * 0.04, 0.015),
            ],
            [6, 3],
            Coat::Iron,
        ),
    ]
}

/// A cloth or a board that hangs a little rippled: `size` wide, high and
/// thick, its middle at `at`, waving `ripple` out of its plane.
pub(in crate::catalogue::items) fn drape(
    size: [f32; 3],
    at: [f32; 3],
    ripple: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Generator {
    let mut common = PrimCommon::with_material(coat.into());
    common.torture.s_bend = Fp2([0.0, ripple]);
    prim(
        GeneratorKind::Cuboid {
            size: Fp3(size),
            common,
        },
        at,
        id_quat(),
    )
}
