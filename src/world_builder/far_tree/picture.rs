//! Drawing a grown thing's picture (#2090), on the processor: its triangles
//! seen square on from three sides and from above, each texel the colour
//! and the facing of the leaf that shows there, and the smaller sizes of
//! each picture made so that they keep the crown as full as the first.
//!
//! Not drawn by the graphics card, for three reasons. The smaller sizes are
//! the whole point - a leaf card's own lose their cover, which is what turns
//! a far wood into crumbs - and a browser without compute has no way to make
//! them there. A picture drawn there comes back frames later, and only once
//! every texture and pipeline it needs is ready. And here it can be tested.
//! A tree is some thousand triangles over some sixty thousand texels: a few
//! milliseconds, once a species.

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

/// A picture's side (texels): a thing changes to its picture where it is
/// some 170 pixels tall on a full HD screen, and twice that on a sharp one.
pub(super) const TILE: usize = 256;
/// The sheet the four pictures lie on, two by two.
pub(super) const SHEET: usize = TILE * 2;
/// Kept free round each picture (texels), so that a neighbour does not
/// bleed in.
const MARGIN: usize = 4;

/// What a texel is given that shall not pass the cut at a half: well under
/// it, for a texture read between two texels carries it up again.
const UNDER_THE_CUT: f32 = 0.35;

/// The least of a texel a row's cover may be and still be drawn as one.
const LEAST_COVER: f32 = 0.06;

/// What a triangle costs before its first texel, in texels walked.
const TRIANGLE: u64 = 8;

/// How much of a side one step draws (texels walked): a few milliseconds of
/// a browser's one thread at the worst.
const STEP: u64 = 60_000;

/// The most one picture may cost (texels walked, all sides together): four
/// times the heaviest that is there, a plant of 3,062 broad triangles in one
/// of the agents' worlds at 14.1 million. The catalogue's heaviest,
/// `lsys_branching` with its 65,520, takes 11.5 million, an oak 8.5.
const MOST: u64 = 60_000_000;

/// How many rows of the sheet one step writes.
const STEP_ROWS: usize = 32;

/// How many sizes the sheet holds: down to pictures of 8 texels, below
/// which two of them would run into each other.
pub(super) const LEVELS: usize = 6;
/// How much of a thing's height, from the ground up, is its foot.
const FOOT: f32 = 0.06;
/// How many sides are drawn; the picture from above comes after them.
const SIDES: usize = 3;

/// What a part is painted with, small.
pub(super) struct Paint {
    pub width: usize,
    pub height: usize,
    /// sRGB, with alpha.
    pub albedo: Vec<u8>,
    /// Roughness in green, metal in blue.
    pub rough: Vec<u8>,
    /// sRGB.
    pub glow: Option<Vec<u8>>,
    /// Whether it repeats past its edge, or stops there as a leaf does.
    pub repeats: bool,
}

/// A part's material, as far as a picture needs it.
#[derive(Clone)]
pub(super) struct Skin {
    /// Linear.
    pub colour: Vec3,
    pub glow: Vec3,
    pub roughness: f32,
    pub metallic: f32,
    pub reflectance: f32,
    /// Cut out where its paint is less than half there.
    pub cut_out: bool,
    pub two_sided: bool,
    pub uv: Affine2,
    pub paint: Option<Arc<Paint>>,
}

/// A part's triangles, in the frame of the thing.
pub(super) struct Shape {
    pub positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colours: Option<Vec<Vec3>>,
    pub indices: Vec<u32>,
}

impl Shape {
    /// What `mesh` draws; `None` where it is no list of triangles, or has
    /// left for the graphics card.
    pub(super) fn of(mesh: &Mesh) -> Option<Self> {
        let floats3 = |attribute| match mesh.try_attribute_option(attribute).ok()? {
            Some(VertexAttributeValues::Float32x3(v)) => {
                Some(v.iter().copied().map(Vec3::from_array).collect::<Vec<_>>())
            }
            _ => None,
        };
        if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
            return None;
        }
        let positions = floats3(Mesh::ATTRIBUTE_POSITION)?;
        let normals = floats3(Mesh::ATTRIBUTE_NORMAL)?;
        let uvs = match mesh.try_attribute_option(Mesh::ATTRIBUTE_UV_0).ok()? {
            Some(VertexAttributeValues::Float32x2(v)) => {
                v.iter().copied().map(Vec2::from_array).collect()
            }
            _ => vec![Vec2::ZERO; positions.len()],
        };
        let colours = match mesh.try_attribute_option(Mesh::ATTRIBUTE_COLOR).ok()? {
            Some(VertexAttributeValues::Float32x4(v)) => {
                Some(v.iter().map(|c| Vec3::new(c[0], c[1], c[2])).collect())
            }
            _ => None,
        };
        if normals.len() != positions.len() || uvs.len() != positions.len() {
            return None;
        }
        let indices = match mesh.try_indices_option().ok()? {
            Some(indices) => indices.iter().map(|i| i as u32).collect(),
            None => (0..positions.len() as u32).collect(),
        };
        Some(Shape {
            positions,
            normals,
            uvs,
            colours,
            indices,
        })
    }

    /// The box its corners fill.
    pub(super) fn bounds(&self) -> Option<(Vec3, Vec3)> {
        let first = *self.positions.first()?;
        Some(
            self.positions
                .iter()
                .fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p))),
        )
    }
}

/// One texel of a picture.
#[derive(Clone, Copy)]
struct Texel {
    /// Linear.
    colour: Vec3,
    glow: Vec3,
    /// In the card's frame: along it, up it, off it.
    facing: Vec3,
    /// How far off the card (m).
    depth: f32,
    rough: f32,
    metal: f32,
    sheen: f32,
    /// How much of it is there, 0 to 1.
    cover: f32,
}

const NOTHING: Texel = Texel {
    colour: Vec3::ZERO,
    glow: Vec3::ZERO,
    facing: Vec3::Z,
    depth: f32::NEG_INFINITY,
    rough: 1.0,
    metal: 0.0,
    sheen: 0.0,
    cover: 0.0,
};

/// A side a thing is seen from.
struct Side {
    right: Vec3,
    up: Vec3,
    toward: Vec3,
    /// The rectangle the thing fills, along `right` and `up`.
    lo: Vec2,
    hi: Vec2,
    /// Where the card stands, along `toward`.
    card: f32,
}

impl Side {
    fn new(right: Vec3, up: Vec3, centre: Vec3, shapes: &[(Shape, Skin)]) -> Self {
        let toward = right.cross(up);
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for p in shapes.iter().flat_map(|(shape, _)| &shape.positions) {
            let at = Vec2::new(p.dot(right), p.dot(up));
            lo = lo.min(at);
            hi = hi.max(at);
        }
        Side {
            right,
            up,
            toward,
            lo,
            hi: hi.max(lo + Vec2::splat(0.01)),
            card: centre.dot(toward),
        }
    }

    /// Draw the triangles of `shapes` from `next` on - which shape, and which
    /// of its own - into `texels`, nearest wins, until `walked` has grown to
    /// `enough`. Whether any are left.
    fn draw(
        &self,
        shapes: &[(Shape, Skin)],
        texels: &mut [Texel],
        next: &mut (usize, usize),
        walked: &mut u64,
        enough: u64,
    ) -> bool {
        let room = (TILE - 2 * MARGIN) as f32;
        let scale = Vec2::splat(room) / (self.hi - self.lo);
        // Where a point falls: x right, y down, z toward the viewer.
        let place = |p: Vec3| {
            Vec3::new(
                (p.dot(self.right) - self.lo.x) * scale.x + MARGIN as f32,
                (self.hi.y - p.dot(self.up)) * scale.y + MARGIN as f32,
                p.dot(self.toward) - self.card,
            )
        };
        while let Some((shape, skin)) = shapes.get(next.0) {
            for corner in shape.indices.as_chunks::<3>().0.iter().skip(next.1) {
                if *walked >= enough {
                    return true;
                }
                next.1 += 1;
                *walked += TRIANGLE;
                let i = corner.map(|i| i as usize);
                if i.iter().any(|i| *i >= shape.positions.len()) {
                    continue;
                }
                let [a, b, c] = i.map(|i| place(shape.positions[i]));
                let area = (b - a).truncate().perp_dot((c - a).truncate());
                if area.abs() < 1.0e-6 {
                    continue;
                }
                let lo = a.min(b).min(c).truncate();
                let hi = a.max(b).max(c).truncate();
                let from = (lo - 0.5).ceil().max(Vec2::ZERO).as_uvec2();
                let to = (hi - 0.5)
                    .floor()
                    .min(Vec2::splat((TILE - 1) as f32))
                    .max(Vec2::splat(-1.0))
                    .as_ivec2();
                let (wide, high) = (to - from.as_ivec2() + 1).max(IVec2::ZERO).into();
                *walked += wide as u64 * high as u64;
                for y in from.y as i32..=to.y {
                    for x in from.x as i32..=to.x {
                        let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                        let wa = (b.truncate() - p).perp_dot(c.truncate() - p) / area;
                        let wb = (c.truncate() - p).perp_dot(a.truncate() - p) / area;
                        let wc = 1.0 - wa - wb;
                        if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                            continue;
                        }
                        let depth = a.z * wa + b.z * wb + c.z * wc;
                        let texel = &mut texels[y as usize * TILE + x as usize];
                        if depth <= texel.depth {
                            continue;
                        }
                        let mix = |v: &[Vec3]| v[i[0]] * wa + v[i[1]] * wb + v[i[2]] * wc;
                        let uv = skin.uv.transform_point2(
                            shape.uvs[i[0]] * wa + shape.uvs[i[1]] * wb + shape.uvs[i[2]] * wc,
                        );
                        let mut drawn = Texel {
                            colour: skin.colour,
                            glow: skin.glow,
                            facing: Vec3::Z,
                            depth,
                            rough: skin.roughness,
                            metal: skin.metallic,
                            sheen: skin.reflectance,
                            cover: 1.0,
                        };
                        if let Some(paint) = &skin.paint {
                            let at = paint.at(uv);
                            if skin.cut_out && paint.albedo[at + 3] < 128 {
                                continue;
                            }
                            drawn.colour *= linear(&paint.albedo[at..at + 3]);
                            drawn.rough *= f32::from(paint.rough[at + 1]) / 255.0;
                            drawn.metal *= f32::from(paint.rough[at + 2]) / 255.0;
                            if let Some(glow) = &paint.glow {
                                drawn.glow *= linear(&glow[at..at + 3]);
                            }
                        }
                        if let Some(colours) = &shape.colours {
                            drawn.colour *= mix(colours);
                        }
                        let facing = mix(&shape.normals).normalize_or(self.toward);
                        let facing = Vec3::new(
                            facing.dot(self.right),
                            facing.dot(self.up),
                            facing.dot(self.toward),
                        );
                        // Both sides of a leaf face whoever looks at it.
                        drawn.facing = if skin.two_sided && facing.z < 0.0 {
                            -facing
                        } else {
                            facing
                        };
                        *texel = drawn;
                    }
                }
            }
            *next = (next.0 + 1, 0);
        }
        false
    }
}

impl Paint {
    /// Where the texel at `uv` begins in its bytes.
    fn at(&self, uv: Vec2) -> usize {
        let uv = if self.repeats {
            uv - uv.floor()
        } else {
            uv.clamp(Vec2::ZERO, Vec2::ONE)
        };
        let x = ((uv.x * self.width as f32) as usize).min(self.width - 1);
        let y = ((uv.y * self.height as f32) as usize).min(self.height - 1);
        (y * self.width + x) * 4
    }
}

/// An sRGB colour as light.
fn linear(srgb: &[u8]) -> Vec3 {
    let of = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(of(srgb[0]), of(srgb[1]), of(srgb[2]))
}

/// Light as an sRGB colour.
fn srgb(light: Vec3) -> [u8; 3] {
    light.to_array().map(|c| {
        let c = c.clamp(0.0, 1.0);
        let v = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    })
}

/// The picture at half its size: each texel the four it covers, weighed by
/// how much of each is there.
fn halved(texels: &[Texel], side: usize) -> Vec<Texel> {
    let half = side / 2;
    let mut out = Vec::with_capacity(half * half);
    for y in 0..half {
        for x in 0..half {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(i, j)| texels[(y * 2 + j) * side + x * 2 + i]);
            let there: f32 = four.iter().map(|t| t.cover).sum();
            if there <= 0.0 {
                out.push(NOTHING);
                continue;
            }
            let mut sum = Texel {
                facing: Vec3::ZERO,
                depth: 0.0,
                rough: 0.0,
                ..NOTHING
            };
            for t in four.iter().filter(|t| t.cover > 0.0) {
                let k = t.cover / there;
                sum.colour += t.colour * k;
                sum.glow += t.glow * k;
                sum.facing += t.facing * k;
                sum.depth += t.depth * k;
                sum.rough += t.rough * k;
                sum.metal += t.metal * k;
            }
            sum.facing = sum.facing.normalize_or(Vec3::Z);
            sum.cover = there / 4.0;
            out.push(sum);
        }
    }
    out
}

/// Give `texels`, one size of a picture, as much that passes the cut at a
/// half as the first size has, `cover` texels a row of it: averaged, a
/// crown's leaves and its gaps blur into halves that are all just under it,
/// and the crown falls apart.
///
/// Row by row: a trunk under a wide crown is a hundredth of the picture, and
/// weighed with the whole of it, it would be the first to go.
fn keep_cover(texels: &mut [Texel], side: usize, cover: &[f32]) {
    let rows = TILE / side;
    // What rounding left out of the rows so far.
    let mut owed = 0.0f32;
    for (row, from) in texels.chunks_exact_mut(side).zip(cover.chunks_exact(rows)) {
        let wanted = from.iter().sum::<f32>() / (rows * rows) as f32;
        let mut covers: Vec<f32> = row.iter().map(|t| t.cover).collect();
        covers.sort_by(|a, b| b.total_cmp(a));
        // A trunk is seen as a line, however little of a texel it fills.
        let least = usize::from(wanted >= LEAST_COVER);
        let kept = ((wanted + owed).round().max(0.0) as usize).clamp(least, side);
        owed = (owed + wanted - kept as f32).clamp(-0.5, 0.5);
        if kept == 0 {
            continue;
        }
        let last = covers[kept - 1].max(1.0 / 64.0);
        let gain = (0.5 / last).max(1.0);
        // Half a size down, covers come in quarters: many texels of a row
        // stand exactly at the last one kept, and all of them passing would
        // make the crown a fifth fuller. As many of them pass as are owed,
        // spread along the row.
        let tied = covers.iter().filter(|c| **c == last).count();
        let owing = kept - covers.iter().filter(|c| **c > last).count().min(kept);
        let mut met = 0;
        for texel in row {
            let passes = texel.cover > last
                || (texel.cover == last && {
                    met += 1;
                    met * owing / tied > (met - 1) * owing / tied
                });
            // One or two alone are read between nothing and nothing: whole,
            // or they only show where a texel's very middle is.
            texel.cover = if kept <= 2 && texel.cover >= last {
                1.0
            } else if texel.cover == last && !passes {
                UNDER_THE_CUT
            } else {
                (texel.cover * gain).min(1.0)
            };
        }
    }
}

/// Every size of one side's picture, the empty texels given the colour of
/// what stands near them, so that no dark rim shows where a texture is read
/// between a leaf and nothing.
fn sizes(first: Vec<Texel>) -> Vec<Vec<Texel>> {
    let mut levels = vec![first];
    let mut side = TILE;
    while side > 1 {
        let next = halved(levels.last().expect("one at least"), side);
        levels.push(next);
        side /= 2;
    }
    for level in (0..levels.len() - 1).rev() {
        let side = TILE >> level;
        let (finer, coarser) = levels.split_at_mut(level + 1);
        let (finer, coarser) = (&mut finer[level], &coarser[0]);
        for y in 0..side {
            for x in 0..side {
                let texel = &mut finer[y * side + x];
                if texel.cover <= 0.0 {
                    *texel = Texel {
                        cover: 0.0,
                        ..coarser[(y / 2) * (side / 2) + x / 2]
                    };
                    texel.depth = if texel.depth.is_finite() {
                        texel.depth
                    } else {
                        0.0
                    };
                }
            }
        }
    }
    levels.truncate(LEVELS);
    let cover: Vec<f32> = levels[0]
        .as_chunks::<TILE>()
        .0
        .iter()
        .map(|row| match row.iter().filter(|t| t.cover >= 0.5).count() {
            0 => row.iter().map(|t| t.cover).sum(),
            passed => passed as f32,
        })
        .collect();
    for (level, texels) in levels.iter_mut().enumerate() {
        keep_cover(texels, TILE >> level, &cover);
    }
    levels
}

/// A grown thing's picture, and the cards it goes on.
pub(super) struct Picture {
    pub cards: Mesh,
    /// The sheet's bytes, every size one after the other.
    pub albedo: Vec<u8>,
    /// The facing, and in alpha how far off the card.
    pub facing: Vec<u8>,
    /// What glows, and how much light its brightest is.
    pub glow: Option<(Vec<u8>, f32)>,
    pub roughness: f32,
    pub metallic: f32,
    pub reflectance: f32,
    /// How far off its card the farthest leaf stands (m).
    pub reach: f32,
}

/// A picture being drawn, a side at a time.
pub(super) struct Drawing {
    shapes: Vec<(Shape, Skin)>,
    sides: Vec<Side>,
    reach: f32,
    /// The side in hand, the triangle it goes on with, and what all of it
    /// has cost so far.
    texels: Vec<Texel>,
    next: (usize, usize),
    walked: u64,
    /// Every side done, at every size.
    drawn: Vec<Vec<Vec<Texel>>>,
    sheets: Option<Sheets>,
}

/// The sheet's bytes as far as they are written.
struct Sheets {
    albedo: Vec<u8>,
    facing: Vec<u8>,
    glow: Vec<u8>,
    /// The most light a texel glows with.
    brightest: f32,
    /// The size and its row that come next.
    level: usize,
    row: usize,
}

impl Sheets {
    /// Write the next rows of the pictures `drawn`.
    fn write(&mut self, drawn: &[Vec<Vec<Texel>>], reach: f32) {
        let side = TILE >> self.level;
        let end = (self.row + STEP_ROWS).min(side * 2);
        for y in self.row..end {
            for x in 0..side * 2 {
                let tile = (y / side) * 2 + x / side;
                let t = &drawn[tile][self.level][(y % side) * side + x % side];
                let [r, g, b] = srgb(t.colour);
                self.albedo
                    .extend([r, g, b, (t.cover * 255.0).round() as u8]);
                let n = (t.facing * 0.5 + 0.5) * 255.0;
                let off = (t.depth / reach).clamp(-1.0, 1.0) * 0.5 + 0.5;
                self.facing
                    .extend([n.x, n.y, n.z, off * 255.0].map(|v| v.round() as u8));
                if self.brightest > 0.0 {
                    let [r, g, b] = srgb(t.glow / self.brightest);
                    self.glow.extend([r, g, b, 255]);
                }
            }
        }
        self.row = end;
        if end == side * 2 {
            (self.level, self.row) = (self.level + 1, 0);
        }
    }
}

/// How a picture stands after a step.
pub(super) enum Step {
    More,
    Done(Box<Picture>),
    /// It would cost more than any plant is worth: there is none.
    TooMuch,
}

impl Drawing {
    pub(super) fn new(shapes: Vec<(Shape, Skin)>) -> Option<Self> {
        let count: usize = shapes.iter().map(|(shape, _)| shape.positions.len()).sum();
        if count == 0 {
            return None;
        }
        let all = || shapes.iter().flat_map(|(shape, _)| &shape.positions);
        if all().any(|p| !p.is_finite()) {
            return None;
        }
        // The planes cross on the trunk, where it leaves the ground: off it,
        // two of them would show it twice as one hands over to the next. The
        // picture from above lies as high as most of it does.
        let (low, high) = all().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.y), hi.max(p.y))
        });
        let foot = || all().filter(|p| p.y <= low + (high - low) * FOOT);
        let trunk = foot().sum::<Vec3>() / foot().count().max(1) as f32;
        let centre = Vec3::new(
            trunk.x,
            all().map(|p| p.y).sum::<f32>() / count as f32,
            trunk.z,
        );
        let mut sides: Vec<Side> = (0..SIDES)
            .map(|k| {
                let turn = k as f32 * std::f32::consts::PI / SIDES as f32;
                let right = Vec3::new(turn.cos(), 0.0, turn.sin());
                Side::new(right, Vec3::Y, centre, &shapes)
            })
            .collect();
        sides.push(Side::new(Vec3::X, Vec3::NEG_Z, centre, &shapes));
        let reach = all()
            .flat_map(|p| {
                sides
                    .iter()
                    .map(move |side| (p.dot(side.toward) - side.card).abs())
            })
            .fold(0.01, f32::max);
        Some(Drawing {
            shapes,
            sides,
            reach,
            texels: vec![NOTHING; TILE * TILE],
            next: (0, 0),
            walked: 0,
            drawn: Vec::new(),
            sheets: None,
        })
    }

    /// Go one step on: some triangles of a side, a side's sizes, or some rows
    /// of the sheet. Small steps, for a browser takes them between frames,
    /// and a cost that is counted as it runs up, for a world's record may
    /// hold a plant made to hold its visitors up (#2090).
    pub(super) fn step(&mut self) -> Step {
        if let Some(side) = self.sides.get(self.drawn.len()) {
            let enough = self.walked + STEP;
            if side.draw(
                &self.shapes,
                &mut self.texels,
                &mut self.next,
                &mut self.walked,
                enough,
            ) {
                return if self.walked > MOST {
                    Step::TooMuch
                } else {
                    Step::More
                };
            }
            let side = std::mem::replace(&mut self.texels, vec![NOTHING; TILE * TILE]);
            self.drawn.push(sizes(side));
            self.next = (0, 0);
            return Step::More;
        }
        let sheets = match &mut self.sheets {
            Some(sheets) => sheets,
            None => {
                let glows = self.drawn.iter().flat_map(|sizes| &sizes[0]);
                let brightest = glows.map(|t| t.glow.max_element()).fold(0.0, f32::max);
                let bytes: usize = (0..LEVELS).map(|l| (SHEET >> l).pow(2) * 4).sum();
                self.sheets.insert(Sheets {
                    albedo: Vec::with_capacity(bytes),
                    facing: Vec::with_capacity(bytes),
                    glow: Vec::with_capacity(if brightest > 0.0 { bytes } else { 0 }),
                    brightest,
                    level: 0,
                    row: 0,
                })
            }
        };
        if sheets.level < LEVELS {
            sheets.write(&self.drawn, self.reach);
            return Step::More;
        }
        match self.sheets.take() {
            Some(sheets) => Step::Done(Box::new(self.finish(sheets))),
            None => Step::TooMuch,
        }
    }

    /// All of it at once.
    #[cfg(test)]
    fn whole(mut self) -> Option<Picture> {
        loop {
            match self.step() {
                Step::More => {}
                Step::Done(picture) => return Some(*picture),
                Step::TooMuch => return None,
            }
        }
    }

    fn finish(&self, sheets: Sheets) -> Picture {
        let firsts = || self.drawn.iter().flat_map(|sizes| &sizes[0]);
        let there = || firsts().filter(|t| t.cover > 0.0);
        let texels = there().count().max(1) as f32;
        Picture {
            cards: self.cards(),
            albedo: sheets.albedo,
            facing: sheets.facing,
            glow: (sheets.brightest > 0.0).then_some((sheets.glow, sheets.brightest)),
            roughness: there().map(|t| t.rough).sum::<f32>() / texels,
            metallic: there().map(|t| t.metal).sum::<f32>() / texels,
            reflectance: there().map(|t| t.sheen).sum::<f32>() / texels,
            reach: self.reach,
        }
    }

    /// The cards: each upright one twice, a front and a back that mirror
    /// each other, and the lying one with its face up.
    fn cards(&self) -> Mesh {
        let (mut positions, mut normals, mut uvs, mut tangents, mut indices) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (tile, side) in self.sides.iter().enumerate() {
            let lying = tile == SIDES;
            let corner = Vec2::new((tile % 2) as f32, (tile / 2) as f32) * 0.5;
            let inset = MARGIN as f32 / SHEET as f32;
            let (near, far) = (corner + inset, corner + 0.5 - inset);
            for front in [true, false] {
                if lying && !front {
                    continue;
                }
                let base = positions.len() as u16;
                for (along, up) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                    let at = side.lo + (side.hi - side.lo) * Vec2::new(along, up);
                    let p = side.right * at.x + side.up * at.y + side.toward * side.card;
                    positions.push(p.to_array());
                    let toward = if front { side.toward } else { -side.toward };
                    normals.push(toward.to_array());
                    uvs.push([
                        near.x + (far.x - near.x) * along,
                        far.y + (near.y - far.y) * up,
                    ]);
                    let hand = if front { 1.0 } else { -1.0 };
                    tangents.push(side.right.extend(hand).to_array());
                }
                let quad = if front {
                    [0, 1, 2, 0, 2, 3]
                } else {
                    [0, 2, 1, 0, 3, 2]
                };
                indices.extend(quad.map(|i: u16| base + i));
            }
        }
        // Kept on this side too: a click on a far tree finds it by these.
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
        mesh.insert_indices(Indices::U16(indices));
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(colour: Vec3) -> Skin {
        Skin {
            colour,
            glow: Vec3::ZERO,
            roughness: 0.8,
            metallic: 0.0,
            reflectance: 0.5,
            cut_out: false,
            two_sided: true,
            uv: Affine2::IDENTITY,
            paint: None,
        }
    }

    /// Small upright leaves strewn through a ball 8 m across, 6 m up.
    fn crown(leaves: usize) -> Shape {
        let mut state = 7u32;
        let mut next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1 << 24) as f32 * 2.0 - 1.0
        };
        let (mut positions, mut indices) = (Vec::new(), Vec::new());
        while positions.len() < leaves * 3 {
            let at = Vec3::new(next(), next(), next());
            if at.length() > 1.0 {
                continue;
            }
            let at = at * 4.0 + Vec3::Y * 6.0;
            let along = Vec3::new(next(), 0.0, next()).normalize_or(Vec3::X) * 0.12;
            let base = positions.len() as u32;
            positions.extend([at - along, at + along, at + Vec3::Y * 0.25]);
            indices.extend([base, base + 1, base + 2]);
        }
        Shape {
            normals: vec![Vec3::Y; positions.len()],
            uvs: vec![Vec2::ZERO; positions.len()],
            colours: None,
            positions,
            indices,
        }
    }

    /// All that `side` shows of `shapes`.
    fn drawn(side: &Side, shapes: &[(Shape, Skin)]) -> Vec<Texel> {
        let mut texels = vec![NOTHING; TILE * TILE];
        assert!(!side.draw(shapes, &mut texels, &mut (0, 0), &mut 0, u64::MAX));
        texels
    }

    /// Triangles that each fill the picture are few to send and much to
    /// draw: past the cap there is no picture, and no step on the way there
    /// takes in more than its share and one triangle.
    #[test]
    fn a_plant_made_to_be_slow_is_not_pictured() {
        let walls = |count: u32| Shape {
            positions: (0..count)
                .flat_map(|i| {
                    let z = i as f32 * 0.001;
                    [[-4.0, 0.0, z], [4.0, 0.0, z], [0.0, 8.0, z]].map(Vec3::from_array)
                })
                .collect(),
            normals: vec![Vec3::Z; count as usize * 3],
            uvs: vec![Vec2::ZERO; count as usize * 3],
            colours: None,
            indices: (0..count * 3).collect(),
        };
        let picture = |count| Drawing::new(vec![(walls(count), plain(Vec3::ONE))]).unwrap();
        assert!(picture(40).whole().is_some());
        let mut slow = picture(20_000);
        let one = (TILE * TILE) as u64 + TRIANGLE;
        loop {
            let before = slow.walked;
            let step = slow.step();
            assert!(slow.walked - before <= STEP + one);
            match step {
                Step::More => assert!(slow.walked <= MOST),
                Step::TooMuch => break,
                Step::Done(_) => panic!("a picture of {} texels walked", slow.walked),
            }
        }
        assert!(slow.walked <= MOST + STEP + one);
    }

    /// The whole point (#2090): however small a picture is drawn, as much of
    /// it passes the cut as of the first - a crown stays full where a leaf
    /// card's own smaller sizes thin it to crumbs.
    #[test]
    fn every_size_of_a_picture_keeps_the_crown_as_full() {
        let shapes = vec![(crown(1_500), plain(Vec3::ONE))];
        let side = Side::new(Vec3::X, Vec3::Y, Vec3::Y * 6.0, &shapes);
        let first = drawn(&side, &shapes);
        // As a box filter alone leaves it, size by size: the control.
        let mut plain_sizes = vec![first.clone()];
        for level in 1..LEVELS {
            let next = halved(&plain_sizes[level - 1], TILE >> (level - 1));
            plain_sizes.push(next);
        }
        let there = |texels: &[Texel]| {
            texels.iter().filter(|t| t.cover >= 0.499).count() as f32 / texels.len() as f32
        };
        let full = there(&first);
        assert!((0.1..0.45).contains(&full), "a crown with gaps: {full}");
        let levels = sizes(first);
        assert_eq!(levels.len(), LEVELS);
        for (level, texels) in levels.iter().enumerate() {
            let kept = there(texels);
            // One texel of the smallest is a sixty-fourth.
            assert!((kept - full).abs() < 0.04, "size {level}: {kept} of {full}");
        }
        let unkept: Vec<f32> = plain_sizes.iter().map(|texels| there(texels)).collect();
        assert!(
            unkept.iter().any(|kept| (kept - full).abs() > 0.04),
            "a crown the box filter thins at some size: {unkept:?} of {full}"
        );
    }

    /// A trunk is a hundredth of a picture's width: it stands under its crown
    /// at every size, or the crown floats.
    #[test]
    fn a_thin_trunk_is_there_at_every_size() {
        let pole = Shape {
            positions: vec![
                Vec3::new(-0.04, 0.0, 0.0),
                Vec3::new(0.04, 0.0, 0.0),
                Vec3::new(0.04, 6.0, 0.0),
                Vec3::new(-0.04, 6.0, 0.0),
            ],
            normals: vec![Vec3::Z; 4],
            uvs: vec![Vec2::ZERO; 4],
            colours: None,
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        let shapes = vec![(crown(1_500), plain(Vec3::ONE)), (pole, plain(Vec3::ONE))];
        let side = Side::new(Vec3::X, Vec3::Y, Vec3::ZERO, &shapes);
        for (level, texels) in sizes(drawn(&side, &shapes)).iter().enumerate() {
            let side = TILE >> level;
            // The rows under the crown, which ends 2 m over the foot of 10,
            // clear of the margin.
            let under = |y: &usize| {
                let (top, foot) = (*y as f32 / side as f32, (*y + 1) as f32 / side as f32);
                top > 0.83 && foot < 0.98
            };
            for y in (0..side).filter(under) {
                let row = &texels[y * side..(y + 1) * side];
                assert!(row.iter().any(|t| t.cover >= 0.5), "size {level}, row {y}");
            }
        }
    }

    #[test]
    fn what_is_nearer_the_viewer_hides_what_is_behind_it() {
        let wall = |z: f32| Shape {
            positions: vec![
                Vec3::new(-1.0, 0.0, z),
                Vec3::new(1.0, 0.0, z),
                Vec3::new(1.0, 2.0, z),
                Vec3::new(-1.0, 2.0, z),
            ],
            normals: vec![Vec3::Z; 4],
            uvs: vec![Vec2::ZERO; 4],
            colours: None,
            indices: vec![0, 1, 2, 0, 2, 3],
        };
        let shapes = vec![(wall(1.0), plain(Vec3::X)), (wall(-1.0), plain(Vec3::Y))];
        let side = Side::new(Vec3::X, Vec3::Y, Vec3::ZERO, &shapes);
        assert_eq!(side.toward, Vec3::Z);
        let middle = drawn(&side, &shapes)[TILE / 2 * TILE + TILE / 2];
        assert_eq!(middle.colour, Vec3::X);
        assert_eq!(middle.facing, Vec3::Z);
        assert!((middle.depth - 1.0).abs() < 1.0e-5);
    }

    /// The cards stand where the thing does, face both ways, and are wound
    /// as they face.
    #[test]
    fn the_cards_fill_the_thing_s_box_and_face_out() {
        let shapes = vec![(crown(400), plain(Vec3::ONE))];
        let (lo, hi) = shapes[0].0.bounds().unwrap();
        let picture = Drawing::new(shapes).unwrap().whole().unwrap();
        let cards = Shape::of(&picture.cards).unwrap();
        assert_eq!(cards.positions.len(), (SIDES * 2 + 1) * 4);
        let (clo, chi) = cards.bounds().unwrap();
        assert!((clo.y - lo.y).abs() < 1.0e-3 && (chi.y - hi.y).abs() < 1.0e-3);
        assert!(clo.cmpge(lo - 0.3).all() && chi.cmple(hi + 0.3).all());
        for corner in cards.indices.as_chunks::<3>().0 {
            let [a, b, c] = corner.map(|i| cards.positions[i as usize]);
            let way = (b - a).cross(c - a).normalize();
            assert!(way.dot(cards.normals[corner[0] as usize]) > 0.99);
        }
        let bytes: usize = (0..LEVELS).map(|l| (SHEET >> l).pow(2) * 4).sum();
        assert_eq!(picture.albedo.len(), bytes);
        assert_eq!(picture.facing.len(), bytes);
        assert!(picture.glow.is_none());
    }
}
