//! A small picture of a world that is laid out and not built (#2119): the land
//! as a model on a table, its water, its ways and its houses on it, seen from
//! behind the visitor's back the way they arrive.
//!
//! It is what a person picks a new world by, so it has to come at once: it
//! reads an [`Outline`], laid out in some forty milliseconds with nothing of it
//! built, and draws the heights column by column, the nearest first, each hiding what
//! lies behind it - no graphics card, no wait. What stands on it is a sign for
//! what will stand there: a house is a box with a roof as large as its lot,
//! the landmark a tower as high as it is, a wood some dots. The ground's
//! colours, its bands and its water are the world's own.

use super::build::Outline;
use super::terrain::SplatRule;
use super::town::{Lot, Stand};
use crate::catalogue::StreetKind;
use crate::pace::Pace;
use crate::seeded::{BiomeArchetype, ThemeArchetype};

/// What of a world is shown, and how large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The picture (pixels).
    pub width: usize,
    pub height: usize,
    /// Half the breadth of the ground shown (m).
    pub reach: f32,
    /// The point of the ground in the picture's middle, world XZ.
    pub middle: [f32; 2],
}

impl Look {
    /// The whole land in a picture of `width`.
    pub fn whole(width: usize) -> Self {
        Self {
            width,
            height: width * 2 / 3,
            reach: 440.0,
            middle: [0.0, 0.0],
        }
    }

    /// The place itself in a picture of `width`.
    pub fn place(outline: &Outline, width: usize) -> Self {
        let town = &outline.town;
        let middle = {
            let (at, to) = (town.arrival.at, town.landmark.frame.at);
            [(at[0] + to[0]) * 0.5, (at[1] + to[1]) * 0.5]
        };
        Self {
            width,
            height: width * 2 / 3,
            reach: 190.0,
            middle,
        }
    }
}

/// A picture: rows of `[r, g, b, a]` from the top, clear where nothing is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

type Rgb = [f32; 3];

/// How steep the table is looked down on: the sine and the cosine of 36
/// degrees.
const DOWN: [f32; 2] = [0.588, 0.809];
/// How much of the picture's height is left free over the far edge's ground,
/// for mountains.
const SKY: f32 = 0.24;
/// How much higher its heights are drawn than they are.
const RAISED: f32 = 1.15;
/// How thick the table is under its lowest ground (m).
const SLAB: f32 = 16.0;
/// Pixels drawn for each one shown, both ways: the mean of them is taken.
const FINE: usize = 2;
/// The light, to the right, up and ahead: from the left over the shoulder.
const LIGHT: [f32; 3] = [-0.56, 0.72, -0.41];
/// The edge of a cell of what stands on the ground (m).
const CELL: f32 = 2.0;
/// Where trees are strewn, one is looked for in every square of this edge (m).
const TREE_STEP: f32 = 13.0;

// Every colour in here is linear light, as a record holds them; the picture's
// own bytes are not ([`shown`]).
const EARTH: Rgb = [0.13, 0.085, 0.052];
const TRODDEN: Rgb = [0.36, 0.27, 0.17];
const PAVED: Rgb = [0.42, 0.39, 0.34];

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn times(a: Rgb, by: f32) -> Rgb {
    a.map(|c| c * by)
}

/// Linear light as a byte of a picture: near enough to sRGB's curve, by one
/// square root and a line.
fn shown(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    ((1.13 * c.sqrt() - 0.13 * c) * 255.0 + 0.5) as u8
}

/// The walls and the roofs of a theme's houses, as one sees them from afar.
fn built(theme: ThemeArchetype) -> [Rgb; 2] {
    use ThemeArchetype as T;
    let hex = |n: u32| {
        [16, 8, 0].map(|by| {
            let c = ((n >> by) & 255) as f32 / 255.0;
            c * c * (0.75 + 0.25 * c)
        })
    };
    let [walls, roofs] = match theme {
        T::AncientClassical => [0xE6DCC6, 0xC0714A],
        T::Medieval => [0xD9CBB0, 0x8E4A35],
        T::FeudalJapan => [0xE4DED0, 0x4A525C],
        T::Mesoamerican => [0xD8B98A, 0xB4763F],
        T::Nordic => [0x9C5F43, 0x6F8052],
        T::WildWest => [0xB98C5E, 0x8A6A4C],
        T::Pirate => [0xA98560, 0xC2A66B],
        T::GothicHorror => [0x8A8690, 0x43404E],
        T::Fantasy => [0xE2D6C2, 0x7B5AA6],
        T::Steampunk => [0xA0674A, 0x5C6E6A],
        T::Solarpunk => [0xEDE6D4, 0x5E9B6A],
        T::Cyberpunk => [0x4B5266, 0x37D0D8],
        T::ModernCity => [0xC9CCD0, 0x8D949C],
        T::Suburban => [0xEDE7DA, 0x8C6156],
        T::RuralFarmland => [0xC8503C, 0x8B8F94],
        T::CoastalResort => [0xF6F1E6, 0xE88F5A],
        T::IndustrialPark => [0xB6BBC0, 0x6E7F92],
        T::SpaceOutpost => [0xE8EBEE, 0xD98B3C],
        T::SportsRec => [0xE9ECEF, 0x3F78B8],
        T::CivicCampus => [0xDCD3C4, 0x5B7C8D],
        T::PostApoc => [0x8D7B66, 0xA4603C],
        T::Roadside => [0xE6D9B8, 0xC5473B],
        T::AlienOrganic => [0xB58FB0, 0x6FB39A],
        T::AlienMonolithic => [0x5A5F6C, 0x8FA3B8],
    };
    [hex(walls), hex(roofs)]
}

/// How thick a climate's trees stand, from none to closed, and whether they
/// are dark.
fn woods(biome: BiomeArchetype) -> (f32, f32) {
    use BiomeArchetype::*;
    match biome {
        Jungle => (0.62, 0.55),
        TemperateForest => (0.55, 0.62),
        Boreal => (0.55, 0.42),
        Lush => (0.34, 0.62),
        Wetland => (0.28, 0.60),
        Alpine => (0.26, 0.42),
        Meadow => (0.12, 0.66),
        Savanna => (0.08, 0.70),
        Coastal => (0.10, 0.62),
        Tundra => (0.05, 0.50),
        Volcanic => (0.05, 0.45),
        Arid | Badlands => (0.02, 0.60),
        Glacial => (0.0, 0.5),
    }
}

/// What stands on a cell of the ground.
#[derive(Clone, Copy, Default)]
struct Thing {
    /// The height it reaches (m, over the same nought as the ground); under
    /// the ground, nothing.
    top: f32,
    roof: Rgb,
    wall: Rgb,
}

/// A world's outline with what stands on it written into cells.
struct Table<'a> {
    outline: &'a Outline,
    across: usize,
    things: Vec<Option<Thing>>,
    ways: Vec<Option<Rgb>>,
}

impl<'a> Table<'a> {
    fn laid(outline: &'a Outline) -> Self {
        let across = (outline.probe.half_extent() * 2.0 / CELL).ceil() as usize;
        let mut table = Self {
            outline,
            across,
            things: vec![None; across * across],
            ways: vec![None; across * across],
        };
        table.lay_ways();
        table.build();
        table.plant();
        table
    }

    /// The cell `p` lies in.
    fn cell(&self, p: [f32; 2]) -> Option<usize> {
        let half = self.outline.probe.half_extent();
        let [x, z] = p.map(|c| (c + half) / CELL);
        let within = |c: f32| c >= 0.0 && c < self.across as f32;
        (within(x) && within(z)).then(|| z as usize * self.across + x as usize)
    }

    /// Every cell whose middle lies within `reach` of `at`, with that middle.
    fn cells_round(&self, at: [f32; 2], reach: f32) -> Vec<(usize, [f32; 2])> {
        let steps = (reach / CELL).ceil() as i32;
        let half = self.outline.probe.half_extent();
        let snap = |c: f32| (((c + half) / CELL) as i32 as f32 + 0.5) * CELL - half;
        let mut cells = Vec::new();
        for j in -steps..=steps {
            for i in -steps..=steps {
                let p = [snap(at[0]) + i as f32 * CELL, snap(at[1]) + j as f32 * CELL];
                if let Some(cell) = self.cell(p) {
                    cells.push((cell, p));
                }
            }
        }
        cells
    }

    fn lay_ways(&mut self) {
        let town = &self.outline.town;
        let mut lines: Vec<(&[[f32; 2]], f32, Rgb)> = self
            .outline
            .land
            .all_ways()
            .map(|way| (way.as_slice(), 3.0, TRODDEN))
            .collect();
        lines.extend(town.streets.iter().map(|street| {
            let ground = if street.paved { PAVED } else { TRODDEN };
            (street.line.as_slice(), street.width.max(3.0), ground)
        }));
        for (line, width, ground) in lines {
            for pair in line.windows(2) {
                let long = super::land::apart(pair[0], pair[1]);
                let steps = (long / CELL).ceil().max(1.0) as usize;
                for step in 0..=steps {
                    let t = step as f32 / steps as f32;
                    let at = [
                        pair[0][0] + (pair[1][0] - pair[0][0]) * t,
                        pair[0][1] + (pair[1][1] - pair[0][1]) * t,
                    ];
                    for (cell, p) in self.cells_round(at, width * 0.5) {
                        if super::land::apart(at, p) <= width * 0.5 {
                            self.ways[cell] = Some(ground);
                        }
                    }
                }
            }
        }
        for square in &town.squares {
            self.fill(square, |table, cell, _| table.ways[cell] = Some(PAVED));
        }
    }

    /// `put` for every cell of `lot`, with how far its middle lies from the
    /// lot's as shares of the lot's own half breadth and depth.
    fn fill(&mut self, lot: &Lot, mut put: impl FnMut(&mut Self, usize, [f32; 2])) {
        let reach = lot.half[0].max(lot.half[1]) * 1.5;
        for (cell, p) in self.cells_round(lot.frame.at, reach) {
            if lot.off(p) <= 0.0 {
                let own = lot.frame.own(p);
                put(self, cell, [own[0] / lot.half[0], own[1] / lot.half[1]]);
            }
        }
    }

    fn build(&mut self) {
        let outline = self.outline;
        let [wall, roof] = built(outline.scene.theme);
        for (i, plot) in outline.town.plots.iter().enumerate() {
            // Each a little lighter or darker than the next.
            let roof = times(roof, 0.86 + 0.07 * (i * 7 % 5) as f32);
            let floor = outline.probe.height_between(plot.lot.frame.at);
            let eaves = floor + 1.0 + 3.1 * f32::from(plot.fit.storeys.max(1));
            let flat = matches!(plot.kind, StreetKind::Block | StreetKind::Hall);
            let rise = if flat { 0.4 } else { plot.lot.half[1] * 0.75 };
            self.fill(&plot.lot, |table, cell, [_, z]| {
                table.things[cell] = Some(Thing {
                    top: eaves + rise * (1.0 - z.abs()).max(0.0),
                    roof,
                    wall,
                });
            });
        }
        for stand in &outline.town.stands {
            self.tower(stand, stand.room * 0.72, 11.0, [wall, roof]);
        }
        let landmark = &outline.style.landmark;
        let stand = outline.town.landmark;
        let bright = [mix(wall, [1.0; 3], 0.25), mix(roof, [1.0; 3], 0.12)];
        self.tower(&stand, landmark.radius * 0.72, landmark.top * 0.5, bright);
        self.tower(&stand, landmark.radius * 0.36, landmark.top, bright);
    }

    /// A round building on `stand`, `radius` wide and `high`.
    fn tower(&mut self, stand: &Stand, radius: f32, high: f32, [wall, roof]: [Rgb; 2]) {
        let at = stand.frame.at;
        let floor = self.outline.probe.height_between(at);
        for (cell, p) in self.cells_round(at, radius) {
            let off = super::land::apart(at, p) / radius.max(0.1);
            if off <= 1.0 {
                let top = floor + high * (1.0 - 0.18 * off * off);
                self.things[cell] = Some(Thing { top, roof, wall });
            }
        }
    }

    /// The place's own trees, and the climate's: thick and thin by a slow
    /// swell, on ground that carries them.
    fn plant(&mut self) {
        let outline = self.outline;
        let probe = &outline.probe;
        let (thick, dark) = woods(outline.scene.biome);
        let green = times(
            mix(outline.palette.grass_moist, outline.palette.grass_dry, 0.3),
            dark,
        );
        let own = outline.town.trees.iter().map(|&(at, size)| (at, size));
        let mut trees: Vec<([f32; 2], f32)> = own.collect();
        let half = probe.half_extent();
        let steps = (2.0 * half / TREE_STEP) as u64;
        let seed = outline.town.trees.len() as u64 ^ (probe.water_y().to_bits() as u64) << 8;
        for j in 0..steps {
            for i in 0..steps {
                let mut dice = super::land::Roll::new(seed ^ (j * steps + i) << 24);
                let at = [i, j].map(|n| (n as f32 + dice.unit()) * TREE_STEP - half);
                let swell = 0.5
                    + 0.5
                        * libm::sinf(at[0] * 0.021 + thick * 40.0)
                        * libm::cosf(at[1] * 0.017 + dark * 30.0);
                let share = (thick * (0.35 + 1.3 * swell)).min(0.9);
                let bands = self.bands(at);
                if dice.unit() < share
                    && bands[2] + bands[3] < 0.45
                    && probe.height_between(at) > probe.water_y() + 1.2
                {
                    trees.push((at, 0.8 + 0.5 * dice.unit()));
                }
            }
        }
        for (at, size) in trees {
            let radius = 3.4 * size;
            let free = |cell: usize| self.things[cell].is_none() && self.ways[cell].is_none();
            let cells = self.cells_round(at, radius);
            if !cells.iter().all(|&(cell, _)| free(cell)) {
                continue;
            }
            let floor = probe.height_between(at);
            for (cell, p) in cells {
                let off = super::land::apart(at, p) / radius;
                if off <= 1.0 {
                    self.things[cell] = Some(Thing {
                        top: floor + (3.0 + 6.0 * (1.0 - off * off)) * size,
                        roof: green,
                        wall: times(green, 0.7),
                    });
                }
            }
        }
    }

    /// How much of each of the four layers of ground lies at `at`.
    fn bands(&self, at: [f32; 2]) -> [f32; 4] {
        let probe = &self.outline.probe;
        let over = self.outline.shape.height_scale.max(1.0);
        let height = (probe.height_between(at) / over).clamp(0.0, 1.0);
        let rise = {
            let h = |dx: f32, dz: f32| probe.height_between([at[0] + dx, at[1] + dz]);
            let (gx, gz) = (h(3.0, 0.0) - h(-3.0, 0.0), h(0.0, 3.0) - h(0.0, -3.0));
            (gx * gx + gz * gz) / 36.0
        };
        let steep = 1.0 - 1.0 / (1.0 + rise).sqrt();
        let soft = |v: f32, lo: f32, hi: f32| {
            let up = ((v - lo) / 0.06 + 1.0).clamp(0.0, 1.0);
            let down = ((hi - v) / 0.06 + 1.0).clamp(0.0, 1.0);
            up * down
        };
        let weigh = |rule: &SplatRule| {
            soft(height, rule.height_min, rule.height_max)
                * soft(steep, rule.slope_min, rule.slope_max)
        };
        let all = [0, 1, 2, 3].map(|i| weigh(&self.outline.shape.splat_rules[i]) + 1e-4);
        let sum: f32 = all.iter().sum();
        all.map(|w| w / sum)
    }

    /// The colour of the bare ground at `at`.
    fn ground(&self, at: [f32; 2]) -> Rgb {
        let bands = self.bands(at);
        let layers = &self.outline.layers;
        std::array::from_fn(|c| (0..4).map(|i| layers[i][c] * bands[i]).sum())
    }

    /// The height of what one sees at `at`: a thing, the water or the ground.
    fn top(&self, at: [f32; 2]) -> f32 {
        let probe = &self.outline.probe;
        let ground = probe.height_between(at).max(probe.water_y());
        let thing = self.cell(at).and_then(|cell| self.things[cell]);
        thing.map_or(ground, |thing| thing.top.max(ground))
    }

    /// How much light falls on `at`, `up` high, its surface looking along
    /// `normal` (to the right, up, ahead).
    fn light(&self, at: [f32; 2], up: f32, normal: [f32; 3], axes: Axes) -> f32 {
        let falls: f32 = (0..3).map(|i| normal[i] * LIGHT[i]).sum::<f32>().max(0.0);
        let across = (LIGHT[0] * LIGHT[0] + LIGHT[2] * LIGHT[2]).sqrt();
        let climb = LIGHT[1] / across;
        let mut far = 3.0;
        let mut lit = 1.0;
        while far < 110.0 {
            let p = axes.at(at, LIGHT[0] / across * far, LIGHT[2] / across * far);
            if self.top(p) > up + climb * far + 0.6 {
                lit = 0.35;
                break;
            }
            far *= 1.7;
        }
        0.42 + 0.95 * falls * lit
    }
}

/// The two ways of the picture over the ground.
#[derive(Clone, Copy)]
struct Axes {
    right: [f32; 2],
    ahead: [f32; 2],
}

impl Axes {
    fn at(&self, from: [f32; 2], right: f32, ahead: f32) -> [f32; 2] {
        [0, 1].map(|i| from[i] + self.right[i] * right + self.ahead[i] * ahead)
    }
}

/// The picture of `outline` as `look` has it.
pub fn picture(outline: &Outline, look: Look) -> Picture {
    futures_lite::future::block_on(picture_in_steps(outline, look, &mut Pace::at_once()))
}

/// [`picture`] at a `pace`: in a browser it is drawn between the frames.
pub async fn picture_in_steps(outline: &Outline, look: Look, pace: &mut Pace) -> Picture {
    let table = Table::laid(outline);
    pace.rest().await;
    let arrival = &outline.town.arrival;
    let ahead = super::land::unit([
        arrival.toward[0] - arrival.at[0],
        arrival.toward[1] - arrival.at[1],
    ]);
    let axes = Axes {
        right: [-ahead[1], ahead[0]],
        ahead,
    };
    let (width, height) = (look.width * FINE, look.height * FINE);
    let scale = width as f32 / (2.0 * look.reach);
    // The breadth of the picture deep, but no deeper than its height shows.
    let deep = (look.reach * 2.0).min(height as f32 * (1.0 - SKY) / (scale * DOWN[0]));
    let step = (0.7 / (scale * DOWN[0])).clamp(0.4, CELL);
    let probe = &outline.probe;
    let water = probe.water_y();
    let low = {
        let front = |i: usize| {
            let x = (i as f32 / 40.0 - 0.5) * 2.0 * look.reach;
            probe.height_between(axes.at(look.middle, x, -deep * 0.5))
        };
        let lowest = (0..=40).map(front).fold(f32::INFINITY, f32::min);
        lowest.min(water) - SLAB
    };
    let haze = {
        let [r, g, b, _] = outline.palette.fog_color;
        [r, g, b]
    };
    let sun = mix([1.0; 3], outline.palette.sun_color, 0.35);
    let mut fine = vec![[0.0f32; 4]; width * height];
    for column in 0..width {
        if column % 8 == 0 {
            pace.rest().await;
        }
        let x = (column as f32 + 0.5) / scale - look.reach;
        // The first row not drawn yet, counted from the bottom.
        let mut drawn = 0usize;
        let mut before = low;
        let mut far = 0.0;
        while far < deep && drawn < height {
            let at = axes.at(look.middle, x, far - deep * 0.5);
            let bare = probe.height_between(at);
            let ground = bare.max(water);
            let cell = table.cell(at);
            let thing = cell
                .and_then(|cell| table.things[cell])
                .filter(|thing| thing.top > ground);
            let up = thing.map_or(ground, |thing| thing.top);
            let row = |up: f32| (far * DOWN[0] + (up - low) * DOWN[1] * RAISED) * scale;
            let upto = (row(up).max(0.0) as usize + 1).min(height);
            if upto > drawn {
                let slope = |right: f32, ahead: f32| {
                    let p = axes.at(at, right, ahead);
                    let q = axes.at(at, -right, -ahead);
                    (table.top(p) - table.top(q)) / 6.0
                };
                let shade = |colour: Rgb, normal: [f32; 3]| {
                    let light = table.light(at, up, normal, axes);
                    let lit: Rgb = std::array::from_fn(|i| colour[i] * light * sun[i]);
                    mix(lit, haze, 0.35 * far / deep)
                };
                let wet = bare < water;
                let top = if let Some(thing) = thing {
                    shade(thing.roof, [0.0, 0.92, -0.38])
                } else if wet {
                    let depth = ((water - bare) / 9.0).min(1.0);
                    let tint = |c: [f32; 4]| [c[0], c[1], c[2]];
                    let [near, deep] =
                        [outline.palette.water_shallow, outline.palette.water_deep].map(tint);
                    shade(mix(near, deep, depth), [0.0, 1.0, 0.0])
                } else {
                    let (gx, gz) = (slope(3.0, 0.0), slope(0.0, 3.0));
                    let long = (1.0 + gx * gx + gz * gz).sqrt();
                    let ground = cell
                        .and_then(|cell| table.ways[cell])
                        .unwrap_or_else(|| table.ground(at));
                    shade(ground, [-gx / long, 1.0 / long, -gz / long])
                };
                for r in drawn..upto {
                    let colour = if far == 0.0 {
                        // The table's front, cut straight down.
                        let here = low + r as f32 / (scale * DOWN[1] * RAISED);
                        if here > bare && wet {
                            let c = outline.palette.water_deep;
                            times([c[0], c[1], c[2]], 0.8)
                        } else if here > ground - 2.0 {
                            times(top, 0.8)
                        } else {
                            let band = ((here / 3.5).floor() as i32).rem_euclid(2);
                            times(EARTH, 0.74 + 0.12 * band as f32)
                        }
                    } else if let Some(thing) = thing
                        && up - before > 1.5
                        && r + 1 < upto
                    {
                        shade(thing.wall, [0.0, 0.25, -0.97])
                    } else {
                        top
                    };
                    let [r_, g, b] = colour;
                    fine[(height - 1 - r) * width + column] = [r_, g, b, 1.0];
                }
                drawn = upto;
            }
            before = up;
            far += step;
        }
    }
    let share = 1.0 / (FINE * FINE) as f32;
    let mut rgba = Vec::with_capacity(look.width * look.height * 4);
    for y in 0..look.height {
        for x in 0..look.width {
            let mut sum = [0.0f32; 4];
            for j in 0..FINE {
                for i in 0..FINE {
                    let from = fine[(y * FINE + j) * width + x * FINE + i];
                    for c in 0..4 {
                        sum[c] += from[c] * share;
                    }
                }
            }
            let over = if sum[3] > 0.0 { 1.0 / sum[3] } else { 0.0 };
            rgba.extend([0, 1, 2].map(|c| shown(sum[c] * over)));
            rgba.push((sum[3] * 255.0 + 0.5) as u8);
        }
    }
    Picture {
        width: look.width,
        height: look.height,
        rgba,
    }
}
