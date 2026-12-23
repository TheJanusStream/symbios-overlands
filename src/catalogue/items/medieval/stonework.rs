//! The limed walls of the great pieces (#972): slim round towers on battered
//! feet, rings of corbels, hoardings of oak, battlements, and the tall cones
//! of blue slate with their gilded points.
//!
//! A tower stands on the origin and is carried to its place.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{
    carried, cuboid_tapered_xz, cut_round, drum, firm, hoop, id_quat, limb, plus, prim, quat_mul,
    quat_x, quat_y, round, slab, thrown, tipped, tube, turns, with_cut, worn,
};
use crate::pds::generator::PrimCommon;
use crate::pds::{Fp2, Fp3, Fp4, Generator, GeneratorKind, SovereignMaterialSettings};

use super::carpentry::beam;
use super::coats::{Coat, slates};

/// A cone of slate `tall` over eaves of `radius`, bell-cast at its foot,
/// standing on `foot`; with a lead cap and a gilded ball and point.
pub(in crate::catalogue::items) fn spire(
    foot: [f32; 3],
    radius: f32,
    tall: f32,
    sides: u32,
) -> Vec<Generator> {
    let (r, h) = (radius, tall);
    let outline = [
        (r * 0.90, 0.0),
        (r, 0.012 * h),
        (r * 0.905, 0.050 * h),
        (r * 0.775, 0.145 * h),
        (r * 0.575, 0.340 * h),
        (r * 0.305, 0.630 * h),
        (r * 0.045, 0.925 * h),
        (0.0, 0.93 * h),
    ];
    let size = (radius * 0.55 + tall * 0.10).min(1.5);
    let up = |y: f32| plus(foot, [0.0, 0.915 * h + y * size, 0.0]);
    let mut parts = vec![firm(thrown(&outline, sides, foot, slates(r)))];
    // A small cone's cap is too small to see.
    if tall > 5.0 {
        parts.push(cut_round(
            &[
                (r * 0.105, -0.12 * size),
                (r * 0.115, -0.09 * size),
                (r * 0.052, 0.10 * size),
                (r * 0.052, 0.14 * size),
                (0.0, 0.14 * size),
            ],
            12,
            up(0.0),
            Coat::Lead,
        ));
    }
    let foot = if tall > 5.0 { 0.12 } else { -0.05 };
    parts.push(gilded_point(up(foot), size));
    parts
}

/// A ball, a collar and a long point, gilded: `size` high.
pub(in crate::catalogue::items) fn gilded_point(foot: [f32; 3], size: f32) -> Generator {
    let outline = [
        (0.044, 0.0),
        (0.040, 0.10),
        (0.135, 0.26),
        (0.105, 0.35),
        (0.030, 0.45),
        (0.004, 1.0),
    ]
    .map(|(r, y)| (r * size, y * size));
    thrown(&outline, 10, foot, Coat::Gold)
}

/// `n` corbels of carved stone round a tower of `radius`, their heads at
/// `top`, each `size` high and standing out by as much.
pub(in crate::catalogue::items) fn corbels(
    n: usize,
    radius: f32,
    top: f32,
    size: f32,
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat: SovereignMaterialSettings = coat.into();
    let wide = (TAU * radius / n as f32 * 0.46).min(size * 0.7);
    turns(n)
        .map(|(_, turn)| corbel([wide, size, size], turn, radius, top, coat.clone()))
        .collect()
}

/// One corbel: a bracket rounded underneath, on a round wall at `turn`.
fn corbel(
    [wide, tall, out]: [f32; 3],
    turn: f32,
    radius: f32,
    top: f32,
    coat: SovereignMaterialSettings,
) -> Generator {
    // A quarter of a round bar: its axis along the wall, its corner at the
    // wall's top.
    let kind = with_cut(
        tube(out.max(tall), 0.01, wide, 20, coat),
        [0.0, 0.25],
        [0.0, 1.0],
        0.0,
    );
    let turn_out = quat_mul(quat_y(-turn), quat_x(FRAC_PI_2));
    prim(kind, round(turn, radius - 0.02, top), turn_out)
}

/// A tower's own shaft and foot.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Tower {
    pub radius: f32,
    /// How high its limed shaft stands.
    pub tall: f32,
    /// How far its foot spreads, and how high the spread rises.
    pub batter: [f32; 2],
    pub sides: u32,
    pub coat: Coat,
}

impl Tower {
    /// The shaft with its battered foot and a string course above it.
    pub fn shaft(&self) -> Vec<Generator> {
        let (r, [out, up]) = (self.radius, self.batter);
        let foot = [
            (r + out + 0.10, 0.0),
            (r + out + 0.10, up * 0.09),
            (r + out, up * 0.13),
            (r + 0.02, up),
        ];
        let mut parts = vec![firm(drum(
            r,
            self.tall - 0.05,
            self.sides,
            [0.0, (self.tall + 0.05) / 2.0, 0.0],
            self.coat,
        ))];
        if up > 0.0 {
            parts.push(firm(cut_round(&foot, self.sides, [0.0; 3], Coat::Ashlar)));
            parts.push(string(r, up, self.sides));
        }
        parts
    }

    /// A gallery of oak on corbels round its top, with a slot to each bay and
    /// a cone over all; gives its parts and how high the cone's foot stands.
    pub fn hoarding(&self, bays: usize, out: f32, paint: Coat) -> (Vec<Generator>, f32) {
        let (r, top) = (self.radius, self.tall);
        let wide = r + out;
        let sides = bays as u32;
        let mut parts = corbels(bays, r, top - 0.55, out + 0.10, Coat::Dressing);
        // The gallery's floor, its boarded wall, and its sill and plate.
        let shell = drum(
            wide,
            1.55,
            sides,
            [0.0, top + 0.22, 0.0],
            Coat::Upright(0.22),
        );
        parts.push(firm(shell));
        for (y, by, thick) in [(top - 0.55, 0.08, 0.15), (top + 1.0, 0.08, 0.15)] {
            parts.push(drum(wide + by, thick, sides, [0.0, y, 0.0], Coat::Oak));
        }
        let step = TAU / bays as f32;
        for (i, turn) in turns(bays) {
            // A post to each corner, a painted board and a dark slot between.
            let corner = round(turn, wide + 0.01, 0.0);
            parts.push(tipped(
                slab(
                    [0.13, 1.5, 0.13],
                    plus(corner, [0.0, top + 0.22, 0.0]),
                    Coat::Oak,
                ),
                quat_y(-turn),
            ));
            let mid = turn + step / 2.0;
            let flat = wide * (step / 2.0).cos();
            if i % 2 == 0 {
                let at = round(mid, flat + 0.015, top + 0.42);
                parts.push(facing(slab([0.16, 0.62, 0.05], at, Coat::Dark), mid));
            } else {
                let at = round(mid, flat + 0.02, top + 0.30);
                parts.push(facing(
                    slab([flat * step * 0.42, 0.80, 0.06], at, paint),
                    mid,
                ));
            }
        }
        (parts, top + 1.0)
    }

    /// Slits of dark in its shaft at `(turn, height)`, each in a dressed
    /// frame.
    pub fn slits(&self, at: &[(f32, f32)], size: [f32; 2]) -> Vec<Generator> {
        let mut parts = Vec::new();
        for &(turn, y) in at {
            let [wide, tall] = size;
            let frame = worn(
                [wide + 0.20, tall + 0.24, 0.16],
                0.03,
                round(turn, self.radius - 0.03, y),
                Coat::Dressing,
            );
            let hole = slab(
                [wide, tall, 0.10],
                round(turn, self.radius + 0.015, y),
                Coat::Dark,
            );
            parts.push(facing(frame, turn));
            parts.push(facing(hole, turn));
        }
        parts
    }
}

/// A string course round a tower.
pub(in crate::catalogue::items) fn string(radius: f32, y: f32, sides: u32) -> Generator {
    hoop(
        [radius + 0.02, 0.085],
        [8, sides],
        [0.0, y, 0.0],
        Coat::Dressing,
    )
}

/// `part`, drawn facing the front, turned where it stands to face out along
/// `turn`.
pub(in crate::catalogue::items) fn facing(mut part: Generator, turn: f32) -> Generator {
    part.transform.rotation = quat_mul(outward(turn), part.transform.rotation);
    part
}

/// The turn that takes the front (-Z) to `turn` round the Y axis, as
/// [`round`] counts it.
pub(in crate::catalogue::items) fn outward(turn: f32) -> Fp4 {
    // -Z lies at -90 degrees.
    quat_y(-(turn + FRAC_PI_2))
}

/// A pointed window, `size` wide and high over all, its foot at `foot` on a
/// wall's face: a dressed frame, a mullion if it is wide, and `glass`.
pub(in crate::catalogue::items) fn lancet(
    foot: [f32; 3],
    [wide, tall]: [f32; 2],
    glass: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let spring = tall - wide * 0.866;
    let up = |x: f32, y: f32, z: f32| plus(foot, [x, y, z]);
    let mut parts = pointed([wide, tall], 0.05, up(0.0, 0.0, -0.02), glass);
    let bar = (wide * 0.13).clamp(0.05, 0.14);
    for e in [-1.0_f32, 1.0] {
        let x = e * (wide + bar) / 2.0;
        parts.push(slab(
            [bar, spring + 0.004, 0.18],
            up(x, spring / 2.0, -0.03),
            Coat::Dressing,
        ));
        // Each side of the point is struck from the other side's foot.
        let begin = if e > 0.0 { 0.0 } else { 1.0 / 3.0 };
        let kind = with_cut(
            tube(
                wide + bar,
                wide,
                0.21 + 0.012 * e,
                42,
                Coat::Dressing.into(),
            ),
            [begin, begin + 1.0 / 6.0],
            [0.0, 1.0],
            0.0,
        );
        parts.push(prim(
            kind,
            up(-e * wide / 2.0, spring, -0.03),
            quat_x(-FRAC_PI_2),
        ));
    }
    parts.push(slab(
        [wide + 0.34, 0.09, 0.26],
        up(0.0, -0.045, -0.05),
        Coat::Dressing,
    ));
    if wide > 0.6 {
        parts.push(slab(
            [0.07, tall * 0.90, 0.09],
            up(0.0, tall * 0.45, -0.045),
            Coat::Dressing,
        ));
    }
    parts
}

/// A flat plate with a pointed head, `size` wide and high over all, standing
/// on `foot` and facing the front.
pub(in crate::catalogue::items) fn pointed(
    [wide, tall]: [f32; 2],
    thick: f32,
    foot: [f32; 3],
    coat: impl Into<SovereignMaterialSettings>,
) -> Vec<Generator> {
    let coat: SovereignMaterialSettings = coat.into();
    let head = wide * 0.866;
    let spring = tall - head;
    let mut common = PrimCommon::with_material(coat.clone());
    // What two arcs struck from each other's feet leave of a box.
    common.torture.taper = Fp2([0.99, 0.0]);
    common.torture.bulge = Fp2([0.30, 0.0]);
    let point = GeneratorKind::Cuboid {
        size: Fp3([wide, head, thick]),
        common,
    };
    vec![
        slab(
            [wide, spring, thick],
            plus(foot, [0.0, spring / 2.0, 0.0]),
            coat,
        ),
        prim(
            point,
            plus(foot, [0.0, spring + head / 2.0, 0.0]),
            id_quat(),
        ),
    ]
}

/// A buttress in two stages against a wall, facing the front from its foot.
pub(in crate::catalogue::items) fn buttress(
    foot: [f32; 3],
    [wide, tall, out]: [f32; 3],
) -> Vec<Generator> {
    let up = |y: f32, z: f32| plus(foot, [0.0, y, z]);
    let low = tall * 0.58;
    let slope = |y: f32, from: f32, run: f32| {
        // A weathering of dressed stone, leaning back to the wall.
        beam(
            up(y - 0.06, -(from + run) - 0.05),
            up(y + run * 1.1, -from + 0.04),
            [wide + 0.10, 0.10],
            Coat::Dressing,
        )
    };
    vec![
        firm(slab(
            [wide, low, out],
            up(low / 2.0, -out / 2.0),
            Coat::Lime,
        )),
        firm(slab(
            [wide - 0.05, tall - low, out * 0.55],
            up((low + tall) / 2.0, -out * 0.275),
            Coat::Lime,
        )),
        slab(
            [wide + 0.12, 0.30, out + 0.08],
            up(0.15, -out / 2.0),
            Coat::Ashlar,
        ),
        slope(low, out * 0.55, out * 0.45),
        slope(tall, 0.0, out * 0.55),
    ]
}

/// `parts`, drawn on the front of a tower that stands on the origin, taken
/// round it to `turn`.
pub(in crate::catalogue::items) fn taken_round(parts: Vec<Generator>, turn: f32) -> Vec<Generator> {
    carried(parts, [0.0; 3], outward(turn), 1.0)
}

/// A flared ring of dressed stone that carries what stands wider than a
/// round wall of `radius`: from its foot at `y` out by `out`, as high.
pub(in crate::catalogue::items) fn flare(radius: f32, y: f32, out: f32, sides: u32) -> Generator {
    let r = radius;
    cut_round(
        &[
            (r - 0.05, 0.0),
            (r + out * 0.35, out * 0.45),
            (r + out, out * 1.10),
            (r + out, out * 1.45),
            (r - 0.05, out * 1.45),
        ],
        sides,
        [0.0, y, 0.0],
        Coat::Dressing,
    )
}

/// A hipped roof of slate over a room `size` wide and deep and `tall` high,
/// its ridge along X `ridge` long, its foot's middle at `foot`: a lead roll
/// on the ridge and a gilded point at each end.
pub(in crate::catalogue::items) fn hipped(
    foot: [f32; 3],
    [wide, deep]: [f32; 2],
    tall: f32,
    ridge: f32,
    coat: Coat,
) -> Vec<Generator> {
    let taper = [1.0 - ridge / wide, 0.98];
    let up = |x: f32, y: f32| plus(foot, [x, y, 0.0]);
    let mut parts = vec![
        firm(prim(
            cuboid_tapered_xz([wide, tall, deep], taper, coat.into()),
            up(0.0, tall / 2.0),
            id_quat(),
        )),
        slab([wide + 0.10, 0.14, deep + 0.10], up(0.0, 0.05), Coat::Oak),
        limb(
            &[
                [foot[0] - ridge / 2.0, foot[1] + tall, foot[2], 0.10],
                [foot[0] + ridge / 2.0, foot[1] + tall, foot[2], 0.10],
            ],
            [8, 2],
            Coat::Lead,
        ),
    ];
    let size = (tall * 0.22).clamp(0.5, 1.5);
    let ends: &[f32] = if ridge > 0.3 { &[-0.5, 0.5] } else { &[0.0] };
    for e in ends {
        parts.push(gilded_point(up(e * ridge, tall + 0.04), size));
    }
    parts
}

/// A tall window of stone that breaks through a roof's foot, under a steep
/// blue gable with a gilded point: `foot` on the wall's face, `size` wide
/// and high to its eaves, running back `deep`.
pub(in crate::catalogue::items) fn lucarne(
    foot: [f32; 3],
    [wide, tall]: [f32; 2],
    deep: f32,
) -> Vec<Generator> {
    let up = |x: f32, y: f32, z: f32| plus(foot, [x, y, z]);
    let rise = wide * 1.35;
    let mut parts = vec![
        firm(slab(
            [wide, tall, deep],
            up(0.0, tall / 2.0, deep / 2.0),
            Coat::Lime,
        )),
        prim(
            cuboid_tapered_xz([wide, rise, deep * 0.9], [0.98, 0.0], Coat::Dressing.into()),
            up(0.0, tall + rise / 2.0 - 0.01, deep * 0.45 - 0.02),
            id_quat(),
        ),
        prim(
            cuboid_tapered_xz(
                [wide + 0.34, rise + 0.24, deep * 0.9],
                [0.98, 0.0],
                Coat::Slate.into(),
            ),
            up(0.0, tall + rise / 2.0 + 0.10, deep * 0.45 + 0.10),
            id_quat(),
        ),
    ];
    // Its light in a dressed surround, one plate before the other.
    parts.extend(pointed(
        [wide * 0.68, tall * 0.96],
        0.12,
        up(0.0, tall * 0.10, -0.03),
        Coat::Dressing,
    ));
    parts.extend(pointed(
        [wide * 0.48, tall * 0.82],
        0.12,
        up(0.0, tall * 0.16, -0.06),
        Coat::Candlelit,
    ));
    parts.push(gilded_point(up(0.0, tall + rise + 0.10, 0.06), wide * 0.62));
    parts
}

/// Merlons in a straight row on a wall's top, `n` over `long`, facing the
/// front: `foot` is the middle of the row's foot.
pub(in crate::catalogue::items) fn merlons(
    n: usize,
    long: f32,
    foot: [f32; 3],
    thick: f32,
) -> Vec<Generator> {
    let step = long / n as f32;
    (0..n)
        .map(|i| {
            let x = (i as f32 + 0.5) * step - long / 2.0;
            let wide = step * 0.58;
            firm(prim(
                cuboid_tapered_xz([wide, 0.92, thick], [0.0, 0.55], Coat::Limed.into()),
                plus(foot, [x, 0.42, 0.0]),
                id_quat(),
            ))
        })
        .collect()
}
