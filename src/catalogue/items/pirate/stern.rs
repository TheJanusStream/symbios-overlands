//! The stern of a galleon (#972), the house front of the free port: rows of
//! leaded windows between gilt pilasters, each row leaning out over the one
//! below, a round quarter gallery with a cupola at either corner, scrolls
//! cut on every band, and over it all a crown with the sun in it and three
//! great lanterns.
//!
//! The tavern, the battery's cabin, the hulk and the town's monument each
//! wear one, and the street buildings a plainer one of their own.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::catalogue::items::street::lit_from_dusk;
use crate::catalogue::items::util::{
    cushion, cut_round, cylinder_tapered, drum, firm, glow, id_quat, limb, prim_scaled, quat_x,
    slab, tipped, with_cut,
};
use crate::pds::{Generator, SovereignMaterialSettings};

use super::coats::{CREAM, Coat, Hue, OAK, RED};
use super::figures::{scroll, sun};
use super::rig::{knob, plate, ring, rod, ship_lantern, stamped};

/// The light of a great cabin behind its panes, from dusk on; by day its
/// panelled wall.
pub(in crate::catalogue::items) fn cabin_light() -> SovereignMaterialSettings {
    lit_from_dusk(glow([1.0, 0.46, 0.12], 1.5))
}

/// What a stern is painted: proud, or years on a beach.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Dress {
    pub wall: Coat,
    pub friezes: [Coat; 2],
    pub gilt: Coat,
    pub frame: Coat,
    pub dome: Coat,
    pub crown: Coat,
    pub belly: Coat,
}

pub(in crate::catalogue::items) const PROUD: Dress = Dress {
    wall: Coat::Lying(Hue::Blue, 0.16),
    friezes: [Coat::RedScrolls, Coat::BlueScrolls],
    gilt: Coat::Gold,
    frame: CREAM,
    dome: Coat::Copper,
    crown: RED,
    belly: Coat::Lying(Hue::Oak, 0.18),
};

/// One stern, its face to the front.
#[derive(Clone, Copy)]
pub(in crate::catalogue::items) struct Stern {
    /// The middle of its lowest gallery's foot, on that gallery's face.
    pub at: [f32; 3],
    /// Half its width there, without the quarter galleries.
    pub half: f32,
    /// How high one gallery is, how many there are, and the windows in the
    /// lowest.
    pub storey: f32,
    pub rows: usize,
    pub lights: usize,
    /// How far back its walls reach.
    pub deep: f32,
    /// How high the crown stands, and the radius of a quarter gallery; none
    /// has neither.
    pub crown: f32,
    pub quarter: f32,
    pub dress: Dress,
}

impl Stern {
    /// How far a row leans out over the one below.
    const LEAN: f32 = 0.26;
    /// How far back the panes stand from a row's face.
    const REVEAL: f32 = 0.13;

    fn half_of(&self, row: usize) -> f32 {
        self.half * (1.0 - 0.055 * row as f32)
    }

    fn foot(&self, row: usize) -> f32 {
        self.at[1] + self.storey * row as f32
    }

    fn face(&self, row: usize) -> f32 {
        self.at[2] - Self::LEAN * row as f32
    }

    pub fn top(&self) -> f32 {
        self.foot(self.rows)
    }

    /// The face of the uppermost row, over which the crown stands.
    pub fn brow(&self) -> f32 {
        self.face(self.rows - 1)
    }

    pub fn build(&self) -> Vec<Generator> {
        let mut parts = self.belly();
        for row in 0..self.rows {
            parts.extend(self.row(row));
        }
        if self.quarter > 0.0 {
            for e in [-1.0, 1.0] {
                parts.extend(self.quarter_gallery(e));
            }
        }
        if self.crown > 0.0 {
            parts.extend(self.taffrail());
        }
        parts
    }

    /// The counter: her planks curving in under the lowest gallery, between
    /// two wales.
    fn belly(&self) -> Vec<Generator> {
        let [x, y, z] = self.at;
        let h = self.half;
        let deep = self.deep.min(1.8) / 2.0;
        let mut parts = vec![cushion(
            [h - 0.03, 0.62, deep],
            [0.9, 0.22],
            [10, 20],
            [x, y - 0.02, z + deep + 0.03],
            self.dress.belly,
        )];
        for (down, back, thick) in [(0.10, 0.045, 0.085), (0.34, 0.16, 0.070)] {
            parts.push(slab(
                [2.0 * h + 0.02, thick * 1.5, 0.16],
                [x, y - down, z + back + 0.03],
                self.dress.gilt,
            ));
        }
        parts
    }

    /// One gallery: a carved breastwork, a row of windows set back between
    /// pilasters, and the cornice that carries the next.
    fn row(&self, row: usize) -> Vec<Generator> {
        let (h, y, z) = (self.half_of(row), self.foot(row), self.face(row));
        let x = self.at[0];
        let s = self.storey;
        let gilt = self.dress.gilt;
        let back = self.at[2] + self.deep + 0.013 * row as f32;
        let inner = z + Self::REVEAL;
        let [sill, head] = [y + 0.36 * s, y + 0.86 * s];
        let mut parts = vec![
            firm(slab(
                [2.0 * h, s + 0.02, back - inner],
                [x, y + s / 2.0, (back + inner) / 2.0],
                self.dress.wall,
            )),
            slab(
                [2.0 * h - 0.10, head - sill + 0.04, 0.05],
                [x, (sill + head) / 2.0, inner - 0.005],
                cabin_light(),
            ),
            // The breastwork and its band of scrolls.
            firm(slab(
                [2.0 * h + 0.03, 0.36 * s, 0.24],
                [x, y + 0.18 * s, z + 0.12],
                self.dress.wall,
            )),
            slab(
                [2.0 * h - 0.10, 0.22 * s, 0.06],
                [x, y + 0.185 * s, z - 0.012],
                self.dress.friezes[row % 2],
            ),
            slab(
                [2.0 * h + 0.02, 0.15 * s, 0.22],
                [x, y + 0.935 * s, z + 0.11],
                self.dress.wall,
            ),
        ];
        for (up, over, out, high) in [
            (0.040, 0.10, 0.060, 0.055),
            (0.355, 0.16, 0.090, 0.060),
            (0.865, 0.10, 0.050, 0.050),
            (0.995, 0.22, 0.130, 0.085),
        ] {
            parts.push(slab(
                [2.0 * h + over, high, 0.24 + out],
                [x, y + up * s, z + 0.12 - out / 2.0],
                gilt,
            ));
        }
        let lights = self.lights - (row % 2) * self.lights.is_multiple_of(2) as usize;
        let wide = 2.0 * h / lights as f32;
        let (mid, high) = ((sill + head) / 2.0, head - sill);
        // One pilaster and one window's bars, set down along the row.
        let mut pilaster = vec![slab([0.13, high, 0.17], [0.0; 3], self.dress.frame)];
        // A gilt baluster down its face, thick in its middle.
        for (foot, r) in [(0.03 - high / 2.0, 0.028), (high / 2.0 - 0.02, 0.022)] {
            pilaster.push(limb(
                &[[0.0, -0.02, -0.084, 0.050], [0.0, foot, -0.084, r]],
                [8, 2],
                gilt,
            ));
        }
        let mut bars = vec![slab(
            [0.036, high, 0.05],
            [0.0, 0.0, -0.005],
            self.dress.frame,
        )];
        for q in [-0.25, 0.25] {
            bars.push(slab(
                [0.018, high, 0.035],
                [q * (wide - 0.13), 0.0, 0.0],
                self.dress.frame,
            ));
        }
        for i in 0..=lights {
            let at = x - h + wide * i as f32;
            let at = at.clamp(x - h + 0.07, x + h - 0.07);
            parts.extend(stamped(pilaster.clone(), [at, mid, z + 0.080], id_quat()));
            if i < lights {
                let at = x - h + wide * (i as f32 + 0.5);
                parts.extend(stamped(bars.clone(), [at, mid, inner - 0.040], id_quat()));
            }
        }
        for t in [0.25, 0.5, 0.75] {
            parts.push(slab(
                [2.0 * h - 0.10, 0.022, 0.040],
                [x, sill + high * t, inner - 0.0425],
                self.dress.frame,
            ));
        }
        parts
    }

    /// The round gallery at the corner `e`: a carved drop, a lit storey to
    /// each row, a cupola with a ball.
    fn quarter_gallery(&self, e: f32) -> Vec<Generator> {
        let r = self.quarter;
        let s = self.storey;
        let x = self.at[0] + e * (self.half - 0.10 * r);
        let z = self.at[2] + 0.62 * r;
        let y = self.at[1];
        let top = self.top();
        let gilt = self.dress.gilt;
        let shaft = [
            (0.0, -1.35 * r),
            (0.16 * r, -1.25 * r),
            (0.30 * r, -0.95 * r),
            (0.62 * r, -0.45 * r),
            (0.93 * r, -0.05),
            (0.96 * r, top - y),
            (0.0, top - y),
        ];
        let dome = [
            (0.0, -0.02),
            (1.16 * r, 0.0),
            (1.18 * r, 0.07),
            (0.98 * r, 0.12),
            (0.95 * r, 0.42 * r),
            (0.66 * r, 0.86 * r),
            (0.24 * r, 1.12 * r),
            (0.12 * r, 1.42 * r),
            (0.0, 1.46 * r),
        ];
        let mut parts = vec![
            firm(cut_round(&shaft, 14, [x, y, z], self.dress.wall)),
            cut_round(&dome, 14, [x, top, z], self.dress.dome),
            limb(
                &[
                    [x, top + 1.62 * r, z, 0.05 * r],
                    [x, top + 2.05 * r, z, 0.012],
                ],
                [6, 2],
                gilt,
            ),
            ring([x, y - 0.02, z], 0.93 * r + 0.05, 0.10, gilt),
        ];
        parts.extend(knob([x, top + 1.56 * r, z], 0.16 * r, gilt));
        parts.extend(knob([x, y - 1.36 * r, z], 0.16 * r, gilt));
        // A storey's cage, all the way round: what is inside the house is
        // hidden there.
        let mut cage: Vec<Generator> = [0.367, 0.86]
            .map(|up| ring([0.0, up * s, 0.0], r + 0.042, 0.080, gilt))
            .to_vec();
        for i in 0..12 {
            let (sn, c) = (TAU * (i as f32 + 0.5) / 12.0).sin_cos();
            let at = |up: f32| [r * c, up * s, r * sn];
            cage.push(rod(at(0.36), at(0.86), 0.030, self.dress.frame));
        }
        for row in 0..self.rows {
            let foot = self.foot(row);
            parts.push(drum(
                0.985 * r,
                0.46 * s,
                14,
                [x, foot + 0.61 * s, z],
                cabin_light(),
            ));
            parts.extend(stamped(cage.clone(), [x, foot, z], id_quat()));
        }
        parts
    }

    /// The crown over the uppermost gallery.
    fn taffrail(&self) -> Vec<Generator> {
        let at = [self.at[0], self.top(), self.brow()];
        crown(at, [self.half_of(self.rows - 1), self.crown], &self.dress)
    }

    /// Its great lanterns, `high` metres each, the middle one highest: the
    /// lamps of what has `ground` under it, else they only glow.
    pub fn lanterns(&self, high: f32, ground: Option<f32>) -> Vec<Generator> {
        let h = self.half_of(self.rows - 1);
        let z = self.brow() + 0.34;
        let mut parts = Vec::new();
        for e in [-1.0_f32, 0.0, 1.0] {
            let lift = if e == 0.0 { 0.42 } else { 0.0 };
            let up = self.crown * (1.0 - 0.45 * e.abs()) + 0.30 + lift;
            let at = [self.at[0] + e * 0.72 * h, self.top() + up, z];
            parts.push(rod(
                [at[0], self.top() - 0.2, z + 0.10],
                [at[0], at[1] + 0.02, z],
                0.050,
                Coat::Iron,
            ));
            let size = high * if e == 0.0 { 1.18 } else { 1.0 };
            parts.extend(ship_lantern(at, size, ground.map(|ground| at[1] - ground)));
        }
        parts
    }
}

/// The crown of a stern, half as wide as `h` and `c` high over the middle of
/// its foot: a painted half round in a gilt rope, the sun in its middle, a
/// scroll and a rose to either side.
pub(in crate::catalogue::items) fn crown(
    [x, y, z]: [f32; 3],
    [h, c]: [f32; 2],
    dress: &Dress,
) -> Vec<Generator> {
    let gilt = dress.gilt;
    let half = cylinder_tapered(1.0, 0.20, 32, 0.0, dress.crown.into());
    let board = firm(prim_scaled(
        with_cut(half, [0.5, 1.0], [0.0, 1.0], 0.0),
        [x, y - 0.02, z + 0.17],
        quat_x(FRAC_PI_2),
        [h, 1.0, c],
    ));
    let rim: Vec<[f32; 4]> = (0..=10)
        .map(|i| {
            let (s, co) = (PI * i as f32 / 10.0).sin_cos();
            [x + (h + 0.01) * co, y + (c + 0.01) * s, z + 0.12, 0.085]
        })
        .collect();
    let mut parts = vec![board, limb(&rim, [8, 2], gilt)];
    parts.extend(sun([x, y + 0.47 * c, z + 0.05], 0.42 * c, 12));
    for e in [-1.0, 1.0] {
        let start = if e > 0.0 { PI } else { 0.0 };
        parts.push(scroll(
            [x + e * 0.52 * h, y + 0.36 * c, z + 0.03],
            [0.30 * c, 0.085 * c],
            start - e * 0.4,
            e * 1.35,
            gilt,
        ));
        // A gilt rose with a pearl in it, out where the board is low.
        let rose = vec![
            plate([0.0; 3], 0.115 * c, 0.05, gilt),
            plate([0.0, 0.0, -0.022], 0.055 * c, 0.05, CREAM),
        ];
        let at = [x + e * 0.80 * h, y + 0.21 * c, z + 0.055];
        parts.extend(stamped(rose, at, id_quat()));
    }
    parts
}

/// A gunport in a side whose face is z = 0 of the place `at`, turned by
/// nothing: a dark square, its frame, and the lid triced up over it.
pub(in crate::catalogue::items) fn gunport(at: [f32; 3], size: f32, lid: Coat) -> Vec<Generator> {
    let parts = vec![
        slab([size, size * 0.9, 0.05], [0.0, 0.0, -0.004], Coat::Dark),
        slab(
            [size * 1.2, size * 0.10, 0.10],
            [0.0, -size * 0.49, -0.01],
            OAK,
        ),
        tipped(
            slab(
                [size * 1.08, 0.05, size * 0.92],
                [0.0, size * 0.66, -size * 0.40],
                lid,
            ),
            quat_x(-0.45),
        ),
    ];
    stamped(parts, at, id_quat())
}

/// A round stern window in a gilt ring, lit from dusk, its face to the
/// front.
pub(in crate::catalogue::items) fn bullseye(at: [f32; 3], r: f32, gilt: Coat) -> Vec<Generator> {
    let bars = vec![
        plate([0.0, 0.0, 0.010], 1.17 * r, 0.07, gilt),
        slab([0.10 * r, 1.9 * r, 0.05], [0.0, 0.0, -0.035], CREAM),
        slab([1.9 * r, 0.10 * r, 0.054], [0.0, 0.0, -0.035], CREAM),
    ];
    let mut parts = stamped(bars, at, id_quat());
    parts.push(plate(at, r, 0.08, cabin_light()));
    parts
}
