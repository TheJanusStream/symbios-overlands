//! The hole a tunnel makes in the land, and the walls it has there.

use std::collections::{BTreeMap, HashMap};

use bevy::math::{DVec2, DVec3};
use bevy_symbios_ground::HeightMap;

use super::cut::{Corner, Half, Poly, Slope, facing, less, within};
use super::way::{self, Land, Ring, Way, Why};
use crate::pds::{LandShapeKind, ShapedPiece, TunnelMade, limits};

/// The most rings of all tunnels together: past it a hostile record's next
/// one is not dug.
const MOST_RINGS: usize = 6_000;
/// The most work of all tunnels together: over each square of the land, its
/// cells times its cells, for each face is cut to all that lie where it does.
/// Rings alone do not say it: a pile of the widest in one place took ten
/// seconds, and in a browser nobody could have moved for as long. Whole
/// numbers, so that every client leaves out the same tunnel.
const MOST_WORK: u64 = 2_500_000;
/// The most cutting of all tunnels' faces to the land over them together,
/// each face by the squares it lies under and the root of their number: what
/// is left of a face falls into ever more pieces. Land of ordinary squares
/// never comes near it; a record may ask for squares of a centimetre, and one
/// short tunnel there took nine seconds.
const MOST_CUTTING: u64 = 3_000_000;
/// How far two tunnels that meet leave each other's floor and vault alone
/// (m): their surfaces lie in one plane there, and one of them must stay.
const MEET: f64 = 0.002;
/// How rough rock is hewn at the roughest (m), always out of the way.
const ROUGH: f64 = 0.45;

/// The land as it is drawn: two triangles to a square, their corners the
/// heightmap's samples, the world's middle at nought.
pub(super) struct Grid<'a> {
    hm: &'a HeightMap,
    pub cell: f64,
    pub half: f64,
}

/// One triangle of the land: its square, and which of the square's two.
pub(super) type LandTriangle = (u32, u32, bool);

impl<'a> Grid<'a> {
    pub fn new(hm: &'a HeightMap) -> Self {
        let cell = f64::from(hm.scale());
        Self {
            hm,
            cell,
            half: hm.width().saturating_sub(1) as f64 * cell / 2.0,
        }
    }

    /// The last square from side to side.
    fn last(&self) -> i32 {
        self.hm.width().min(self.hm.height()) as i32 - 2
    }

    fn corner(&self, x: u32, z: u32) -> DVec3 {
        let at = DVec2::new(f64::from(x), f64::from(z)) * self.cell - self.half;
        DVec3::new(at.x, f64::from(self.hm.get(x as usize, z as usize)), at.y)
    }

    /// Its corners as the ground's mesh winds them, facing up.
    pub fn triangle(&self, (x, z, second): LandTriangle) -> [DVec3; 3] {
        let [tl, tr, bl, br] =
            [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dz)| self.corner(x + dx, z + dz));
        if second { [tr, bl, br] } else { [tl, bl, tr] }
    }

    /// The square `at` lies in, held inside the land.
    fn square(&self, at: DVec2) -> (i32, i32) {
        let n = ((at + self.half) / self.cell).floor();
        let last = self.last();
        ((n.x as i32).clamp(0, last), (n.y as i32).clamp(0, last))
    }

    /// Every square between two places, both held inside the land.
    fn squares(&self, lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (a, b) = (self.square(lo - 1e-6), self.square(hi + 1e-6));
        (a.1..=b.1).flat_map(move |z| (a.0..=b.0).map(move |x| (x, z)))
    }

    /// How many squares lie between two places.
    fn count(&self, lo: DVec2, hi: DVec2) -> u64 {
        let (a, b) = (self.square(lo - 1e-6), self.square(hi + 1e-6));
        u64::from(a.0.abs_diff(b.0) + 1) * u64::from(a.1.abs_diff(b.1) + 1)
    }

    /// The land's height at `at`, as drawn.
    pub fn height(&self, at: DVec2) -> f64 {
        let (x, z) = self.square(at);
        let on = ((at + self.half) / self.cell - DVec2::new(f64::from(x), f64::from(z)))
            .clamp(DVec2::ZERO, DVec2::ONE);
        let second = on.x + on.y > 1.0;
        let [a, b, c] = self.triangle((x as u32, z as u32, second));
        let plan = [a, b, c].map(plan_of);
        Slope::through(plan, [a.y, b.y, c.y]).at(at)
    }
}

pub(super) fn plan_of(p: DVec3) -> DVec2 {
    DVec2::new(p.x, p.z)
}

fn over(at: DVec2, y: f64) -> DVec3 {
    DVec3::new(at.x, y, at.y)
}

/// A piece of the inside of a tunnel: a triangle of its plan, upright from
/// its floor to its vault.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cell {
    pub plan: [DVec2; 3],
    pub floor: Slope,
    pub vault: Slope,
    pub light: Slope,
    /// Between which heights it lies.
    pub low: f64,
    pub top: f64,
    pub tunnel: usize,
    /// Whether the land is whole over all of it: said once all is dug.
    pub roofed: bool,
    along: f64,
    /// Half its tunnel's width there (m).
    half: f64,
}

impl Cell {
    /// Its sides, turned out.
    fn sides(&self) -> [Half; 3] {
        let [a, b, c] = self.plan;
        [Half::beside(a, b), Half::beside(b, c), Half::beside(c, a)]
    }

    /// All of it, its floor and its vault drawn in by `spare`.
    fn halves(&self, spare: f64) -> [Half; 5] {
        let [a, b, c] = self.sides();
        [
            a,
            b,
            c,
            self.floor.raised(spare).over(),
            self.vault.raised(-spare).under(),
        ]
    }

    /// Whether the plan's `at` is in it.
    pub fn holds(&self, at: DVec2) -> bool {
        let [a, b, c] = self.plan;
        [(a, b), (b, c), (c, a)]
            .into_iter()
            .all(|(from, to)| (to - from).perp_dot(at - from) >= -1e-6)
    }

    fn bounds(&self) -> (DVec2, DVec2) {
        let [a, b, c] = self.plan;
        (a.min(b).min(c), a.max(b).max(c))
    }
}

/// What a face of a tunnel is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Skin {
    Floor,
    /// Its walls and its vault.
    Wall,
}

/// A face of a tunnel before it is cut.
struct Face {
    poly: Poly,
    skin: Skin,
    along: f64,
    half: f64,
}

/// One tunnel, laid out.
pub(super) struct Tube {
    pub way: Way,
    pub made: TunnelMade,
    pub seed: u32,
    /// Its faces under the land, in no other tunnel.
    pub faces: Vec<(Skin, Poly)>,
    /// What is left of the land it cut into.
    pub left: Vec<(LandTriangle, Poly)>,
}

/// All tunnels of a world, dug.
pub(super) struct Dig {
    /// What became of each piece, in the record's order: its tube, or why
    /// there is none.
    pub tubes: Vec<Result<Tube, Why>>,
    pub cells: Vec<Cell>,
    /// Which cells lie over each square of the land.
    pub over: HashMap<(i32, i32), Vec<u32>>,
    /// The land's triangles that are taken out.
    pub gone: Vec<LandTriangle>,
}

/// Dig `pieces` into the land.
pub(super) fn dig(grid: &Grid, pieces: &[ShapedPiece], sea: Option<f32>) -> Dig {
    let height = |at: DVec2| grid.height(at);
    let land = Land {
        height: &height,
        half: grid.half,
        sea: sea.map(f64::from),
    };
    let mut cells: Vec<Cell> = Vec::new();
    let mut tubes: Vec<Result<Tube, Why>> = Vec::new();
    let mut faces: Vec<Vec<Face>> = Vec::new();
    let mut under: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    let mut budget = MOST_RINGS;
    let (mut work, mut cutting) = (0, 0);
    for piece in pieces {
        debug_assert_eq!(piece.kind, LandShapeKind::Tunnel);
        let laid = way::of(piece, &land).and_then(|way| {
            if tubes.len() >= limits::MAX_TUNNELS || way.rings.len() > budget {
                return Err(Why::TooMany);
            }
            let walls = Walls::of(&way, piece);
            let (own, drawn) = walls.lay(&way, tubes.len()).ok_or(Why::TooSharp)?;
            let mut here: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
            for (n, cell) in (cells.len()..).zip(&own) {
                let (lo, hi) = cell.bounds();
                for square in grid.squares(lo, hi) {
                    here.entry(square).or_default().push(n as u32);
                }
            }
            let more: u64 = here
                .iter()
                .map(|(square, own)| {
                    let (own, there) = (own.len(), under.get(square).map_or(0, Vec::len));
                    (own * (own + 2 * there)) as u64
                })
                .sum();
            let cuts: u64 = drawn
                .iter()
                .map(|face| {
                    let (lo, hi) = bounds(&face.poly);
                    let under = grid.count(plan_of(lo), plan_of(hi));
                    under * under.isqrt()
                })
                .sum();
            if work + more > MOST_WORK || cutting + cuts > MOST_CUTTING {
                return Err(Why::TooMany);
            }
            work += more;
            cutting += cuts;
            budget -= way.rings.len();
            cells.extend(own);
            for (square, own) in here {
                under.entry(square).or_default().extend(own);
            }
            Ok((
                Tube {
                    way,
                    made: piece.made,
                    seed: piece.seed,
                    faces: Vec::new(),
                    left: Vec::new(),
                },
                drawn,
            ))
        });
        let (tube, drawn) = match laid {
            Ok((tube, drawn)) => (Ok(tube), drawn),
            Err(why) => (Err(why), Vec::new()),
        };
        tubes.push(tube);
        faces.push(drawn);
    }
    let mut dug = Dig {
        tubes,
        cells,
        over: HashMap::new(),
        gone: Vec::new(),
    };
    dug.open_the_land(grid, &under);
    dug.over = under.into_iter().collect();
    for (tunnel, faces) in faces.into_iter().enumerate() {
        for face in faces {
            dug.wall(grid, tunnel, face);
        }
    }
    dug
}

impl Dig {
    /// Take the inside of every tunnel out of the land's own triangles.
    fn open_the_land(&mut self, grid: &Grid, under: &BTreeMap<(i32, i32), Vec<u32>>) {
        for (&(x, z), here) in under {
            for second in [false, true] {
                let which = (x as u32, z as u32, second);
                let corners = grid.triangle(which);
                let low = corners.iter().map(|c| c.y).fold(f64::MAX, f64::min);
                let top = corners.iter().map(|c| c.y).fold(f64::MIN, f64::max);
                let mut left = vec![corners.map(Corner::bare).to_vec()];
                let mut by = None;
                for &n in here {
                    let cell = &self.cells[n as usize];
                    if cell.low >= top || cell.top <= low {
                        continue;
                    }
                    let halves = cell.halves(0.0);
                    let mut next = Vec::with_capacity(left.len());
                    for poly in left {
                        if less(poly, &halves, &mut next).is_some() {
                            by.get_or_insert(cell.tunnel);
                        }
                    }
                    left = next;
                }
                if let Some(tunnel) = by {
                    self.gone.push(which);
                    if let Ok(tube) = &mut self.tubes[tunnel] {
                        tube.left.extend(left.into_iter().map(|poly| (which, poly)));
                    }
                }
            }
        }
    }

    /// Keep of a face of `tunnel` what lies under the land and in no other
    /// tunnel, nor in the same one where it comes round again.
    fn wall(&mut self, grid: &Grid, tunnel: usize, face: Face) {
        let (lo, hi) = bounds(&face.poly);
        let squares: Vec<(i32, i32)> = grid.squares(plan_of(lo), plan_of(hi)).collect();
        // Two parts of one tunnel are one stretch as long as it cannot have
        // turned round between them: by the narrower of the two, or a cave's
        // wide chamber would count the way that leads past it as itself, and
        // stand a wall across it.
        let stretch = |cell: &Cell| cell.half.min(face.half) * 6.0 + 6.0;
        let mut met: Vec<u32> = squares
            .iter()
            .filter_map(|square| self.over.get(square))
            .flatten()
            .copied()
            .filter(|&n| {
                let cell = &self.cells[n as usize];
                (cell.tunnel != tunnel || (cell.along - face.along).abs() > stretch(cell))
                    && cell.low < hi.y
                    && cell.top > lo.y
            })
            .collect();
        met.sort_unstable();
        met.dedup();
        let mut left = vec![face.poly];
        for n in met {
            let halves = self.cells[n as usize].halves(MEET);
            let mut next = Vec::with_capacity(left.len());
            for poly in left {
                less(poly, &halves, &mut next);
            }
            left = next;
        }

        let lands: Vec<[DVec3; 3]> = squares
            .iter()
            .flat_map(|&(x, z)| {
                [false, true].map(|second| grid.triangle((x as u32, z as u32, second)))
            })
            .collect();
        let lowest = lands.iter().flatten().map(|c| c.y).fold(f64::MAX, f64::min);
        let mut kept: Vec<Poly> = Vec::new();
        if hi.y < lowest {
            kept = left;
        } else {
            for corners in lands {
                let [a, b, c] = corners.map(plan_of);
                // The land winds its triangles the other way round the plan.
                let sides = [Half::beside(a, c), Half::beside(c, b), Half::beside(b, a)];
                let ground = Slope::through([a, b, c], corners.map(|c| c.y)).under();
                let mut next = Vec::with_capacity(left.len());
                for poly in left {
                    // Each part of it is under one triangle, and only one:
                    // a wall along their common edge is not there twice.
                    if let Some(part) = less(poly, &sides, &mut next) {
                        kept.extend(within(&part, &[ground]));
                    }
                }
                left = next;
            }
        }
        if let Ok(tube) = &mut self.tubes[tunnel] {
            tube.faces
                .extend(kept.into_iter().map(|poly| (face.skin, poly)));
        }
    }
}

pub(super) fn bounds(poly: &[Corner]) -> (DVec3, DVec3) {
    poly.iter()
        .fold((DVec3::MAX, DVec3::MIN), |(lo, hi), corner| {
            (lo.min(corner.at), hi.max(corner.at))
        })
}

/// The places a tunnel's faces have in common: a row of them across every
/// ring, on its floor and on its vault.
struct Walls {
    across: usize,
    floor: Vec<DVec3>,
    vault: Vec<DVec3>,
}

impl Walls {
    fn of(way: &Way, piece: &ShapedPiece) -> Self {
        let widest = way.rings.iter().map(|ring| ring.half).fold(0.0, f64::max);
        let across = ((widest * 1.3).ceil() as usize * 2).clamp(6, 16);
        let spring = way::spring(piece.made);
        let hewn = matches!(piece.made, TunnelMade::Rock | TunnelMade::Timber);
        let rough = if hewn {
            ROUGH * f64::from(piece.weathered.on_wire().0)
        } else {
            0.0
        };
        let (mut floor, mut vault) = (Vec::new(), Vec::new());
        for (n, ring) in way.rings.iter().enumerate() {
            let rough = rough * (ring.high / 4.0).min(1.3);
            for k in 0..=across {
                let u = -libm::cos(std::f64::consts::PI * k as f64 / across as f64);
                let hew = |salt| hash([piece.seed, n as u32, k as u32, salt]);
                let mut at = ring.across(u);
                if k == 0 || k == across {
                    at += ring.on.perp() * (u.signum() * rough * hew(1));
                }
                floor.push(over(at, ring.floor));
                vault.push(over(
                    at,
                    ring.floor + ring.vault(u, spring) + rough * hew(2),
                ));
            }
        }
        Self {
            across,
            floor,
            vault,
        }
    }

    /// Its cells and its faces; `None` where it folds over itself.
    fn lay(&self, way: &Way, tunnel: usize) -> Option<(Vec<Cell>, Vec<Face>)> {
        let row = self.across + 1;
        let id = |n: usize, k: usize| n * row + k;
        let rings = way.rings.len();
        let mut cells = Vec::new();
        let mut faces = Vec::new();
        let light = |n: usize| way.rings[n].light;
        let floor =
            |n: usize, k: usize| Corner::new(self.floor[id(n, k)], DVec3::Y, [light(n), 0.0, 0.0]);
        let vault = |n: usize, k: usize| {
            Corner::new(
                self.vault[id(n, k)],
                self.normal(n, k, rings, &way.rings[n]),
                [light(n), 1.0, 0.0],
            )
        };
        let foot = |n: usize, k: usize, normal: DVec3| {
            Corner::new(self.floor[id(n, k)], normal, [light(n), 1.0, 0.0])
        };
        let mut face = |poly: Poly, skin, ring: &Ring| {
            if facing(&poly).length_squared() > 1e-10 {
                faces.push(Face {
                    poly,
                    skin,
                    along: ring.along,
                    half: ring.half,
                });
            }
        };
        for n in 1..rings {
            let (before, here) = (n - 1, n);
            let ring = &way.rings[n];
            for k in 0..self.across {
                let square = [(before, k), (here, k), (here, k + 1), (before, k + 1)];
                for [a, b, c] in [[0, 1, 2], [0, 2, 3]].map(|t| t.map(|i: usize| square[i])) {
                    let ids = [a, b, c].map(|(n, k)| id(n, k));
                    let plan = ids.map(|i| plan_of(self.floor[i]));
                    let turn = (plan[1] - plan[0]).perp_dot(plan[2] - plan[0]);
                    if turn < -1e-3 {
                        return None;
                    }
                    if turn < 1e-7 {
                        continue;
                    }
                    let (low, high) = (ids.map(|i| self.floor[i].y), ids.map(|i| self.vault[i].y));
                    cells.push(Cell {
                        plan,
                        floor: Slope::through(plan, low),
                        vault: Slope::through(plan, high),
                        light: Slope::through(plan, [a, b, c].map(|(n, _)| light(n))),
                        low: low.into_iter().fold(f64::MAX, f64::min),
                        top: high.into_iter().fold(f64::MIN, f64::max),
                        tunnel,
                        roofed: false,
                        along: ring.along,
                        half: ring.half,
                    });
                    face(
                        [a, c, b].map(|(n, k)| floor(n, k)).to_vec(),
                        Skin::Floor,
                        ring,
                    );
                    face(
                        [a, b, c].map(|(n, k)| vault(n, k)).to_vec(),
                        Skin::Wall,
                        ring,
                    );
                }
            }
            for (k, right) in [(0, false), (self.across, true)] {
                let side = ring.on.perp() * if right { -1.0 } else { 1.0 };
                let normal = over(side, 0.0);
                let mut wall = vec![
                    foot(before, k, normal),
                    foot(here, k, normal),
                    vault(here, k),
                    vault(before, k),
                ];
                if right {
                    wall.reverse();
                }
                face(wall, Skin::Wall, ring);
            }
        }
        // Its two ends: under the land only where it stops there.
        for (n, back) in [(0, false), (rings - 1, true)] {
            let ring = &way.rings[n];
            let normal = over(ring.on, 0.0) * if back { -1.0 } else { 1.0 };
            let top = |k: usize| Corner {
                normal,
                ..vault(n, k)
            };
            for k in 0..self.across {
                let mut end = vec![
                    foot(n, k, normal),
                    top(k),
                    top(k + 1),
                    foot(n, k + 1, normal),
                ];
                if back {
                    end.reverse();
                }
                face(end, Skin::Wall, ring);
            }
        }
        Some((cells, faces))
    }

    /// Which way the vault faces at one of its places: smooth from ring to
    /// ring and over the crown, and sideways where it meets the wall.
    fn normal(&self, n: usize, k: usize, rings: usize, ring: &Ring) -> DVec3 {
        let row = self.across + 1;
        let at = |n: usize, k: usize| self.vault[n * row + k];
        let on = at((n + 1).min(rings - 1), k) - at(n.saturating_sub(1), k);
        let side = at(n, (k + 1).min(self.across)) - at(n, k.saturating_sub(1));
        let down = on.cross(side).normalize_or(DVec3::NEG_Y);
        let down = if down.y > 0.0 { -down } else { down };
        let inward = if k == 0 {
            1.0
        } else if k == self.across {
            -1.0
        } else {
            return down;
        };
        (over(ring.on.perp() * inward, 0.0) + down * 0.4).normalize_or(DVec3::NEG_Y)
    }
}

/// A number from 0 to 1 that hangs on `of` alone.
pub(super) fn hash(of: [u32; 4]) -> f64 {
    let mut h = 0x9E37_79B9_u32;
    for v in of {
        h = (h ^ v).wrapping_mul(0x85EB_CA6B);
        h = (h ^ (h >> 13)).wrapping_mul(0xC2B2_AE35);
        h ^= h >> 16;
    }
    f64::from(h) / f64::from(u32::MAX)
}
