//! The streamline of the strip (#972): walls that run round their corners in
//! bright bands, as if the building did sixty, and what stands inside them -
//! stools, lamps, portholes.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::catalogue::items::util::{aim_y, firm, id_quat, prim, quat_y, slab, tipped, with_cut};
use crate::pds::{Fp, Fp3, Generator, GeneratorKind, PrimCommon, SovereignMaterialSettings};

use super::coats::Coat;
use super::signs::Pen;

/// How many flats a round corner has.
const FLATS: u32 = 7;

/// A body with round corners seen from above: how wide and how deep it is,
/// the radius of its corners, where its middle stands, and how wide a gap for
/// a door there is in the middle of its front.
#[derive(Clone, Copy)]
pub(super) struct Body {
    pub size: [f32; 2],
    pub corner: f32,
    pub at: [f32; 2],
    pub gap: f32,
}

impl Body {
    /// The same body without its door.
    pub fn whole(self) -> Self {
        Self { gap: 0.0, ..self }
    }

    /// A floor, a deck, a roof: the body `more` larger all round between two
    /// heights.
    pub fn plate(
        &self,
        [low, high]: [f32; 2],
        more: f32,
        coat: impl Into<SovereignMaterialSettings>,
    ) -> Generator {
        let [x, z] = self.size.map(|side| side + 2.0 * more);
        let kind = bevel([x, high - low, z], self.corner + more, coat.into());
        prim(kind, self.middle([low, high]), id_quat())
    }

    /// A band right round it between two heights that stands `more` proud:
    /// thin, so that what is behind it shows through its gap.
    pub fn band(
        &self,
        heights: [f32; 2],
        more: f32,
        coat: impl Into<SovereignMaterialSettings>,
    ) -> Generator {
        let [x, z] = self.size.map(|side| side + 2.0 * more);
        // Drawn with its front along +X, where a cut begins and ends.
        let size = [z, heights[1] - heights[0], x];
        let kind = bevel(size, self.corner + more, coat.into());
        let half = (self.gap / 2.0 + more).atan2(z / 2.0) / TAU;
        let kept = if self.gap > 0.0 {
            [half, 1.0 - half]
        } else {
            [0.0, 1.0]
        };
        let hollow = (1.0 - 0.12 / z).min(0.95);
        let kind = with_cut(kind, kept, [0.0, 1.0], hollow);
        prim(kind, self.middle(heights), quat_y(FRAC_PI_2))
    }

    /// What stops a visitor: boxes behind the bands, `thick`, from corner to
    /// corner, with the door left open.
    pub fn core(
        &self,
        [low, high]: [f32; 2],
        thick: f32,
        coat: impl Into<SovereignMaterialSettings>,
    ) -> Vec<Generator> {
        let coat: SovereignMaterialSettings = coat.into();
        let [x, z] = self.size.map(|side| side / 2.0);
        let [cx, cz] = self.at;
        let (r, y, tall) = (self.corner, (low + high) / 2.0, high - low);
        let inset = 0.075 + thick / 2.0;
        let mut parts = Vec::new();
        let flat = 2.0 * (x - r);
        // A wall with no width is left out: one narrower than nothing takes
        // the whole drawing it is bound into with it.
        let mut wall = |long: f32, at: [f32; 3]| {
            if long > 0.05 {
                parts.push(firm(slab([long, tall, thick], at, coat.clone())));
            }
        };
        let front = cz - z + inset;
        if self.gap > 0.0 {
            let long = (flat - self.gap) / 2.0;
            for side in [1.0, -1.0] {
                wall(long, [cx + side * (self.gap + long) / 2.0, y, front]);
            }
        } else {
            wall(flat, [cx, y, front]);
        }
        wall(flat, [cx, y, cz + z - inset]);
        for side in [1.0, -1.0] {
            let at = [cx + side * (x - inset), y, cz];
            let deep = 2.0 * (z - r);
            if deep > 0.05 {
                parts.push(firm(slab([thick, tall, deep], at, coat.clone())));
            }
            for end in [1.0, -1.0] {
                // Two flats to a corner, the second a hair lower.
                for (k, turn) in [0.25_f32, 0.75].into_iter().enumerate() {
                    let turn = turn * FRAC_PI_2;
                    let far = r * (FRAC_PI_2 / 4.0).cos() - inset + 0.01;
                    let out = [turn.cos(), turn.sin()];
                    let at = [
                        cx + side * (x - r + far * out[0]),
                        y - 0.002 * (k + 1) as f32,
                        cz + end * (z - r + far * out[1]),
                    ];
                    let long = 2.0 * r * (FRAC_PI_2 / 4.0).sin();
                    let box_ = slab([thick, tall, long], at, coat.clone());
                    let yaw = -(end * out[1]).atan2(side * out[0]);
                    parts.push(firm(tipped(box_, quat_y(yaw))));
                }
            }
        }
        parts
    }

    /// `n` points of a round corner, `more` out from it, from the front (or
    /// the back) round to the side that `side` names.
    pub fn corner_points(&self, side: f32, end: f32, more: f32, n: usize) -> Vec<[f32; 2]> {
        let [x, z] = self.size.map(|s| s / 2.0 - self.corner);
        (0..n)
            .map(|i| {
                let turn = FRAC_PI_2 * i as f32 / (n - 1) as f32;
                let r = self.corner + more;
                [
                    self.at[0] + side * (x + r * turn.sin()),
                    self.at[1] + end * (z + r * turn.cos()),
                ]
            })
            .collect()
    }

    /// The plane of its front.
    pub fn front(&self) -> f32 {
        self.at[1] - self.size[1] / 2.0
    }

    fn middle(&self, [low, high]: [f32; 2]) -> [f32; 3] {
        [self.at[0], (low + high) / 2.0, self.at[1]]
    }
}

fn bevel(size: [f32; 3], corner: f32, coat: SovereignMaterialSettings) -> GeneratorKind {
    GeneratorKind::Bevel {
        size: Fp3(size),
        bevel: Fp(corner),
        bevel_segments: FLATS,
        common: PrimCommon::with_material(coat),
    }
}

/// A counter stool on its post, the seat `tall` over the floor.
pub(super) fn stool(seat: Coat, tall: f32) -> Pen {
    let mut pen = Pen::new();
    let up = |y: f32| [0.0, y, 0.0];
    pen.rod(Coat::Chrome, up(0.0), up(0.04), 0.17, 0.6);
    pen.rod(Coat::Chrome, up(0.03), up(tall - 0.10), 0.035, 0.0);
    pen.rod(Coat::Chrome, up(tall - 0.11), up(tall - 0.045), 0.185, 0.0);
    pen.rod(seat, up(tall - 0.05), up(tall), 0.178, 0.12);
    pen
}

/// A round window in the plane z = 0, seen from +Z: a bright ring, a room's
/// light behind it.
pub(super) fn porthole(r: f32) -> Pen {
    let mut pen = Pen::new();
    let ahead = aim_y([0.0, 0.0, 1.0]);
    pen.drum(Coat::Chrome, [r, 0.07], [0.0, 0.0, 0.0], ahead, 0.10);
    pen.drum(Coat::Pane, [r * 0.78, 0.08], [0.0, 0.0, 0.0], ahead, 0.0);
    pen.block(Coat::Chrome, [r * 1.6, 0.022, 0.088], [0.0; 3]);
    pen
}

/// Three stripes of a sunset along X, `long`, the lowest at the origin.
pub(super) fn stripes(pen: &mut Pen, long: f32, high: f32, at: [f32; 3]) {
    let [x, y, z] = at;
    for (i, coat) in [Coat::Cherry, Coat::Sunset, Coat::Amber]
        .into_iter()
        .enumerate()
    {
        let y = y + high * 1.6 * i as f32;
        pen.block(coat, [long, high, 0.014], [x, y, z]);
    }
}

/// A lamp on its cord: a brass shade over an opal bulb, the hook at `at`.
pub(super) fn pendant(pen: &mut Pen, shade: Coat, at: [f32; 3], cord: f32) {
    let [x, y, z] = at;
    let down = |d: f32| [x, y - d, z];
    pen.rod(Coat::Iron, down(0.0), down(cord), 0.010, 0.0);
    pen.rod(shade, down(cord + 0.14), down(cord), 0.17, 0.75);
    pen.rod(Coat::Opal, down(cord + 0.19), down(cord + 0.11), 0.085, 0.2);
}
