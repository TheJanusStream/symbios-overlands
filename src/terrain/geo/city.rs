//! The city's ground between its houses (#2162), cell by cell of a core: how
//! far each lies from the nearest house wall, how far from the nearest
//! carriageway's kerb, and how the block it lies in is built up.
//!
//! The land use says "housing" of a whole block, its houses, its walks and
//! its courtyards alike. This map tells them apart: [`CityGround::paint`]
//! paves a block along its walls and grows grass in the middle of its yards,
//! and the planner of the yards and the squares
//! ([`crate::terrain::derived::core`]) reads from it where there is room.
//!
//! Everything here is additions, products, quotients and square roots, which
//! round alike on every machine (#1132): each client plans the same yards.

use geodata::berlin::{Development, LandUse};

use super::ground::layer;

/// A point of the core, in its own corner frame (m).
type Point = (f32, f32);

/// A wall, or a carriageway's middle line with its half width.
pub(crate) type Edge = (Point, Point, f32);

/// The farthest the map tells a distance (m): what lies farther reads so.
pub(crate) const FAR_M: f32 = 25.5;

/// The steps a distance is kept in, to the metre.
const STEPS: f32 = 10.0;

/// The ground between a core's houses (see the module docs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CityGround {
    /// Cells to a side, and the metres between them.
    grid: usize,
    cell: f32,
    /// Decimetres to the nearest house wall, nothing inside one.
    wall: Vec<u8>,
    /// Decimetres to the nearest kerb, nothing on a carriageway.
    kerb: Vec<u8>,
    /// How the block over each cell is built up.
    development: Vec<Option<Development>>,
    /// Its carriageways, in the world.
    streets: Vec<Edge>,
}

impl CityGround {
    /// The map of a core of `grid` x `grid` cells `cell` metres apart, its
    /// houses' closed outlines `houses`, its carriageways `streets`, its
    /// blocks `blocks` - each block's rings with how it is built up, a later
    /// one over an earlier. All in the core's corner frame.
    pub(crate) fn of(
        (grid, cell): (usize, f32),
        houses: &[Vec<Point>],
        streets: &[Edge],
        blocks: &[(Development, Vec<Vec<Point>>)],
    ) -> Self {
        let walls: Vec<Edge> = houses
            .iter()
            .flat_map(|ring| ring.windows(2).map(|w| (w[0], w[1], 0.0)))
            .collect();
        let mut wall = distances(&walls, grid, cell);
        for house in houses {
            fill(std::slice::from_ref(house), grid, cell, |i| wall[i] = 0);
        }
        let mut development = vec![None; grid * grid];
        for (built, rings) in blocks {
            fill(rings, grid, cell, |i| development[i] = Some(*built));
        }
        CityGround {
            grid,
            cell,
            wall,
            kerb: distances(streets, grid, cell),
            development,
            streets: {
                let half = grid.saturating_sub(1) as f32 * cell * 0.5;
                let world = |(x, z): Point| (x - half, z - half);
                let mapped = streets.iter().map(|&(a, b, w)| (world(a), world(b), w));
                mapped.collect()
            },
        }
    }

    /// Its carriageways' segments, in the world, each with half its width.
    pub(crate) fn streets(&self) -> &[Edge] {
        &self.streets
    }

    /// Whether it holds no cell: a core whose houses were not read.
    pub(crate) fn is_empty(&self) -> bool {
        self.wall.is_empty()
    }

    /// Metres from world `(x, z)` to the nearest house wall, nothing inside
    /// one, at most [`FAR_M`].
    pub(crate) fn wall_at(&self, x: f32, z: f32) -> f32 {
        self.between(&self.wall, x, z)
    }

    /// Metres from world `(x, z)` to the nearest carriageway's kerb, nothing
    /// on one, at most [`FAR_M`].
    pub(crate) fn kerb_at(&self, x: f32, z: f32) -> f32 {
        self.between(&self.kerb, x, z)
    }

    /// How the block at world `(x, z)` is built up, where one lies there.
    pub(crate) fn development_at(&self, x: f32, z: f32) -> Option<Development> {
        let half = self.half();
        let last = self.grid.checked_sub(1)? as f32;
        let cell_of = |w: f32| ((w + half) / self.cell).round().clamp(0.0, last) as usize;
        self.development[cell_of(z) * self.grid + cell_of(x)]
    }

    /// Half the core's extent (m): the world centres it on the origin.
    pub(crate) fn half(&self) -> f32 {
        self.grid.saturating_sub(1) as f32 * self.cell * 0.5
    }

    /// `of`'s distance at world `(x, z)` (m), between the four cells round it.
    fn between(&self, of: &[u8], x: f32, z: f32) -> f32 {
        let Some(last) = self.grid.checked_sub(1).filter(|&last| last > 0) else {
            return FAR_M;
        };
        let half = self.half();
        let place = |w: f32| ((w + half) / self.cell).clamp(0.0, last as f32);
        let (gx, gz) = (place(x), place(z));
        let (x0, z0) = ((gx as usize).min(last - 1), (gz as usize).min(last - 1));
        let (fx, fz) = (gx - x0 as f32, gz - z0 as f32);
        let at = |x: usize, z: usize| f32::from(of[z * self.grid + x]);
        let north = at(x0, z0) * (1.0 - fx) + at(x0 + 1, z0) * fx;
        let south = at(x0, z0 + 1) * (1.0 - fx) + at(x0 + 1, z0 + 1) * fx;
        (north * (1.0 - fz) + south * fz) / STEPS
    }

    /// The splat layer of every cell, its land use `cover`: the class's own,
    /// but for a block that is built up, which is paved along its walls and
    /// green in the middle of its yards.
    pub(super) fn paint(&self, cover: &[Option<LandUse>]) -> Vec<u8> {
        cover
            .iter()
            .enumerate()
            .map(|(i, &cover)| {
                let wall = f32::from(self.wall[i]) / STEPS;
                painted(cover, self.development[i], wall) as u8
            })
            .collect()
    }
}

/// The layer `cover` is painted with `wall` metres from the nearest house, in
/// a block built up as `development`.
fn painted(cover: Option<LandUse>, development: Option<Development>, wall: f32) -> usize {
    use Development as D;
    const GREEN: usize = 0;
    const EARTH: usize = 1;
    const PAVED: usize = 2;
    /// How wide a path runs round a house that stands in green (m).
    const PATH: f32 = 1.8;
    /// How wide the trodden edge of a yard's lawn is (m).
    const TRODDEN: f32 = 1.6;
    let Some(cover) = cover else {
        return PAVED;
    };
    // How far from its walls a block is paved, and what its middle is.
    let (walk, middle) = match cover {
        LandUse::Water => return layer(Some(cover)),
        // The land of a railway: ballast and bare earth, no footway.
        LandUse::Traffic => (PATH, EARTH),
        LandUse::Housing | LandUse::Mixed | LandUse::Core | LandUse::PublicSpecial => {
            match development {
                // A courtyard: flagged round its walls, the more so where
                // shops and offices share it with the flats.
                Some(D::Perimeter) | None if cover == LandUse::Housing => (3.2, GREEN),
                Some(D::Perimeter) | None => (5.5, GREEN),
                Some(D::Civic) => (4.0, GREEN),
                Some(D::Works) => (7.0, EARTH),
                Some(D::Estate | D::Houses | D::RowHouses | D::Gardens) => (PATH, GREEN),
                Some(D::Open) => (PATH, EARTH),
            }
        }
        LandUse::Commercial | LandUse::Utility => (9.0, EARTH),
        // A house in a park, a church on its green.
        _ => (PATH, layer(Some(cover))),
    };
    if wall <= walk {
        PAVED
    } else if middle == GREEN && walk > PATH && wall <= walk + TRODDEN {
        EARTH
    } else {
        middle
    }
}

/// Every cell's distance to the nearest of `edges`, less that one's half
/// width, in decimetres.
///
/// Each edge marks the cells it runs over with the point of it nearest them;
/// then each cell asks its neighbours for theirs, once down the map and once
/// up it. So a cell's nearest edge is found without asking every one.
fn distances(edges: &[Edge], grid: usize, cell: f32) -> Vec<u8> {
    const NONE: f32 = f32::MAX;
    // Per cell: how far, and to which point of an edge how wide.
    let mut near: Vec<(f32, [f32; 3])> = vec![(NONE, [0.0; 3]); grid * grid];
    let place = |i: usize| ((i % grid) as f32 * cell, (i / grid) as f32 * cell);
    let gap = |(x, z): Point, [qx, qz, half]: [f32; 3]| {
        let (dx, dz) = (qx - x, qz - z);
        (dx * dx + dz * dz).sqrt() - half
    };
    for &(a, b, half) in edges {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let length2 = dx * dx + dz * dz;
        // The cells within one and a half of the edge, looked at a cell's
        // length along it at a time.
        let steps = (length2.sqrt() / cell).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let (cx, cz) = ((a.0 + dx * t) / cell, (a.1 + dz * t) / cell);
            let (cx, cz) = (cx.round() as i64, cz.round() as i64);
            for z in cz - 1..=cz + 1 {
                for x in cx - 1..=cx + 1 {
                    let on = 0..grid as i64;
                    if !on.contains(&x) || !on.contains(&z) {
                        continue;
                    }
                    let i = z as usize * grid + x as usize;
                    let p = place(i);
                    let along = if length2 > 1e-9 {
                        (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / length2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let foot = [a.0 + dx * along, a.1 + dz * along, half];
                    let d = gap(p, foot);
                    if d < near[i].0 {
                        near[i] = (d, foot);
                    }
                }
            }
        }
    }
    let take = |near: &mut Vec<(f32, [f32; 3])>, i: usize, x: i64, z: i64| {
        let on = 0..grid as i64;
        if !on.contains(&x) || !on.contains(&z) {
            return;
        }
        let (d, foot) = near[z as usize * grid + x as usize];
        if d < NONE {
            let d = gap(place(i), foot);
            if d < near[i].0 {
                near[i] = (d, foot);
            }
        }
    };
    for i in 0..grid * grid {
        let (x, z) = ((i % grid) as i64, (i / grid) as i64);
        for (dx, dz) in [(-1, 0), (-1, -1), (0, -1), (1, -1)] {
            take(&mut near, i, x + dx, z + dz);
        }
    }
    for i in (0..grid * grid).rev() {
        let (x, z) = ((i % grid) as i64, (i / grid) as i64);
        for (dx, dz) in [(1, 0), (1, 1), (0, 1), (-1, 1)] {
            take(&mut near, i, x + dx, z + dz);
        }
    }
    near.iter()
        .map(|&(d, _)| (d.clamp(0.0, FAR_M) * STEPS).round() as u8)
        .collect()
}

/// Every cell whose middle lies inside an odd number of `rings`, told to
/// `each`.
fn fill(rings: &[Vec<Point>], grid: usize, cell: f32, mut each: impl FnMut(usize)) {
    let (top, bottom) = rings
        .iter()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p.1), hi.max(p.1))
        });
    if top > bottom || grid == 0 {
        return;
    }
    let last = (grid - 1) as f32;
    let rows = (top / cell).ceil().clamp(0.0, last) as usize
        ..=(bottom / cell).floor().clamp(0.0, last) as usize;
    let mut crossings: Vec<f32> = Vec::new();
    for row in rows {
        let z = row as f32 * cell;
        crossings.clear();
        for w in rings.iter().flat_map(|ring| ring.windows(2)) {
            let (a, b) = (w[0], w[1]);
            if (a.1 > z) != (b.1 > z) {
                crossings.push(a.0 + (z - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        crossings.sort_by(f32::total_cmp);
        for pair in crossings.as_chunks::<2>().0 {
            let from = (pair[0] / cell).ceil().max(0.0);
            let to = (pair[1] / cell).floor().min(last);
            if from <= to {
                (from as usize..=to as usize).for_each(|x| each(row * grid + x));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<Point> {
        vec![(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)]
    }

    /// The distances are those to the walls and the kerbs themselves, to
    /// the decimetre and wherever the cells lie, as far as the map tells.
    #[test]
    fn the_map_tells_how_far_walls_and_kerbs_are() {
        let (grid, cell) = (101, 1.95);
        let houses = [ring(20.3, 30.7, 61.9, 43.1), ring(90.0, 90.0, 99.0, 131.0)];
        let street = ((0.0, 160.0), (195.0, 148.0), 3.5);
        let city = CityGround::of((grid, cell), &houses, &[street], &[]);
        let half = 100.0 * cell * 0.5;
        let to = |a: Point, b: Point, p: Point| {
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dz) / (dx * dx + dz * dz);
            let t = t.clamp(0.0, 1.0);
            (a.0 + dx * t - p.0).hypot(a.1 + dz * t - p.1)
        };
        for i in 0..grid * grid {
            let p = ((i % grid) as f32 * cell, (i / grid) as f32 * cell);
            let inside = houses
                .iter()
                .any(|h| super::super::street_level::contains(h, p));
            let wall = houses
                .iter()
                .flat_map(|h| h.windows(2))
                .map(|w| to(w[0], w[1], p))
                .fold(FAR_M, f32::min);
            let wall = if inside { 0.0 } else { wall };
            let kerb = (to(street.0, street.1, p) - street.2).clamp(0.0, FAR_M);
            let (x, z) = (p.0 - half, p.1 - half);
            assert!(
                (city.wall_at(x, z) - wall).abs() < 0.12,
                "{p:?}: {} from the wall, not {wall}",
                city.wall_at(x, z)
            );
            assert!(
                (city.kerb_at(x, z) - kerb).abs() < 0.12,
                "{p:?}: {} from the kerb, not {kerb}",
                city.kerb_at(x, z)
            );
        }
    }

    /// A courtyard is paved along its walls and green in its middle, its
    /// houses stand on paving, a hole in a block is not the block's, and a
    /// works yard is no lawn.
    #[test]
    fn a_block_is_paved_by_its_walls_and_green_in_its_yards() {
        let (grid, cell) = (61, 2.0);
        // One house round a yard of 60 x 60 m, drawn as its four wings.
        let houses = [
            ring(20.0, 20.0, 100.0, 30.0),
            ring(20.0, 90.0, 100.0, 100.0),
            ring(20.0, 30.0, 30.0, 90.0),
            ring(90.0, 30.0, 100.0, 90.0),
        ];
        let blocks = vec![(
            Development::Perimeter,
            vec![ring(18.0, 18.0, 102.0, 102.0), ring(56.0, 56.0, 64.0, 64.0)],
        )];
        let city = CityGround::of((grid, cell), &houses, &[], &blocks);
        let at = |x: usize, z: usize| z * grid + x;
        let mut cover = vec![Some(LandUse::Housing); grid * grid];
        cover[at(30, 2)] = None;
        cover[at(2, 30)] = Some(LandUse::Water);
        let paint = city.paint(&cover);
        assert_eq!(paint[at(12, 12)], 2, "under the house");
        assert_eq!(paint[at(16, 30)], 2, "two metres from its wall");
        assert_eq!(paint[at(17, 30)], 1, "the lawn's trodden edge");
        assert_eq!(paint[at(25, 30)], 0, "the lawn");
        assert_eq!(paint[at(30, 2)], 2, "the street");
        assert_eq!(paint[at(2, 30)], 1, "the river's bed");
        let world = |i: usize| i as f32 * cell - 60.0;
        assert_eq!(
            city.development_at(world(25), world(25)),
            Some(Development::Perimeter)
        );
        assert_eq!(city.development_at(world(30), world(30)), None, "the hole");
        assert_eq!(
            painted(Some(LandUse::Commercial), Some(Development::Works), 15.0),
            1
        );
        assert_eq!(painted(Some(LandUse::Park), None, 15.0), 0);
        assert_eq!(painted(Some(LandUse::Park), None, 1.0), 2);
    }
}
