//! Real tunnels and caves (#2122): the ways through the inside of the land.
//!
//! A tunnel is one of the terrain's shapes
//! ([`LandShapeKind::Tunnel`](crate::pds::LandShapeKind::Tunnel)), and the
//! only one that lifts nothing: it is dug through the ground once the others
//! lie on it. Two ends and a hill between them make a way through; an end in
//! the hill makes a cave with a chamber.
//!
//! * [`mod@way`] says where it runs: rings from mouth to mouth, the floor under
//!   each, how much of the day gets there - or, in words, why there is none.
//! * [`mod@dig`] cuts it: the inside is a few thousand upright cells, every
//!   triangle of the land gives up what lies in one, and the tunnel keeps of
//!   its own floor, walls and vault what lies under the land. Both are cut
//!   along the same planes ([`mod@cut`]), so the edge of the hole is the edge of
//!   the tunnel: there is no gap to hide and no step on the threshold,
//!   whatever the size of the land's squares.
//! * [`mod@mouth`] sets a frame into the opening, which is only dress.
//!
//! [`Tunnels`] is what is left of it for everybody who asks about the ground:
//! **is this place inside a tunnel, and where is its floor there?** It rides
//! in the [`FinishedHeightMap`](super::FinishedHeightMap) beside the heights,
//! so nobody ever has one without the other, and a world without a tunnel
//! has none of it.

mod cut;
mod dig;
pub(crate) mod inside;
mod mouth;
#[cfg(test)]
pub(crate) mod tests;
mod way;

use std::collections::HashMap;
use std::sync::Arc;

use avian3d::parry::shape::{HeightFieldCellStatus, SharedShape};
use avian3d::prelude::{Collider, TrimeshFlags};
use bevy::asset::RenderAssetUsages;
use bevy::math::{DVec2, DVec3};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy_symbios_ground::HeightMap;

use self::cut::{Corner, Poly};
use self::dig::{Dig, Grid, LandTriangle, Skin};
use super::reshape::GroundArea;
use crate::pds::{ShapedPiece, TunnelMade};

pub use way::Why;

/// How far over its vault somebody still counts as in a tunnel (m): a head
/// that touches the rock is not on the hill.
const HEAD: f32 = 0.6;
/// And how far under its floor (m): somebody whose place is asked for a step
/// further down a slope is in it still, whoever is deep in the rock is not.
const FEET: f32 = 1.5;
/// How far round an opening nothing grows (m).
const BARE: f32 = 0.5;

/// The inside of a tunnel at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Within {
    pub floor: f32,
    pub ceiling: f32,
    /// How much of the day gets there, 0 to 1.
    pub daylight: f32,
    /// Whether the land is over it: not in the open cut before a mouth.
    pub covered: bool,
}

/// What became of one tunnel of the record.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// How long it is, mouth to mouth or to the end of its cave (m).
    pub long: f32,
    pub cave: bool,
    /// How steep its floor is: a rise over a run.
    pub steep: f32,
    /// The floor in each of its mouths.
    pub mouths: Vec<Vec3>,
    /// The floor at its end: a cave's chamber.
    pub end: Vec3,
}

/// The tunnels of a world, for whoever asks about its ground: see the
/// [module docs](self).
#[derive(Debug, PartialEq)]
pub struct Tunnels {
    cells: Vec<dig::Cell>,
    over: HashMap<(i32, i32), Vec<u32>>,
    /// Where the land's squares lie: their side, and the land's half.
    cell: f64,
    half: f64,
    told: Vec<Result<Told, Why>>,
    openings: Vec<[Vec2; 4]>,
    /// What it was dug from.
    pieces: Vec<ShapedPiece>,
    sea: Option<f32>,
}

impl Tunnels {
    /// The same once more through the same land, for whoever holds the plan
    /// and not what was built by it.
    pub(super) fn dig_again(&self, hm: &HeightMap) -> Option<Dug> {
        dig(hm, &self.pieces, self.sea)
    }

    /// What became of each tunnel, in the record's order.
    pub fn told(&self) -> &[Result<Told, Why>] {
        &self.told
    }

    /// Why `piece` is not dug, where it lies here and is not. One the land
    /// could have may still be past what all of them together may cost.
    pub fn left_out(&self, piece: &ShapedPiece) -> Option<Why> {
        let n = self.pieces.iter().position(|one| one == piece)?;
        self.told.get(n)?.as_ref().err().copied()
    }

    /// The tunnel at `p`, `ground` being the land's height there: `None` on
    /// the land, over it, and in the rock beside a tunnel.
    pub fn at(&self, p: Vec3, ground: impl FnOnce() -> f32) -> Option<Within> {
        let at = DVec2::new(f64::from(p.x), f64::from(p.z));
        let square = ((at + self.half) / self.cell).floor();
        let here = self.over.get(&(square.x as i32, square.y as i32))?;
        // Every space there is over `at`; two that meet are one, down to the
        // lower floor: nothing is left of the other.
        let mut spaces: Vec<Within> = Vec::new();
        for &n in here {
            let cell = &self.cells[n as usize];
            if !cell.holds(at) {
                continue;
            }
            let mut space = Within {
                floor: cell.floor.at(at) as f32,
                ceiling: cell.vault.at(at) as f32,
                daylight: cell.light.at(at).clamp(0.0, 1.0) as f32,
                covered: true,
            };
            spaces.retain(|other| {
                let apart = other.floor >= space.ceiling || other.ceiling <= space.floor;
                if !apart {
                    space.floor = space.floor.min(other.floor);
                    space.ceiling = space.ceiling.max(other.ceiling);
                    space.daylight = space.daylight.max(other.daylight);
                }
                apart
            });
            spaces.push(space);
        }
        if spaces.is_empty() {
            return None;
        }
        let ground = ground();
        // Of two that lie over one another, the one whose floor is under
        // whoever asks, and nearest.
        let off = |space: &Within| {
            if space.floor <= p.y + HEAD {
                p.y - space.floor
            } else {
                1e6 + space.floor - p.y
            }
        };
        spaces
            .into_iter()
            .map(|space| Within {
                covered: ground > space.ceiling,
                ..space
            })
            .filter(|space| {
                // Whoever stands on the hill over a thin vault is on the hill.
                let over = p.y > space.ceiling + HEAD || p.y >= ground - 0.01;
                ground > space.floor && !(space.covered && over) && p.y >= space.floor - FEET
            })
            .min_by(|a, b| off(a).total_cmp(&off(b)))
    }

    /// Whether `p` is in a tunnel, whatever the land over it: what is under a
    /// lake and in a tunnel is in no water.
    pub(crate) fn holds(&self, p: Vec3) -> bool {
        self.at(p, || f32::MAX).is_some()
    }

    /// The lowest floor at `at` with the open sky over it.
    #[cfg(test)]
    fn floor_under(&self, at: Vec2, ground: f32) -> Option<f32> {
        let at = at.as_dvec2();
        self.cells
            .iter()
            .filter(|cell| cell.holds(at) && f64::from(ground) <= cell.vault.at(at) + 0.02)
            .map(|cell| cell.floor.at(at) as f32)
            .min_by(f32::total_cmp)
    }

    /// Whether `p` is in a tunnel, or `off` metres beside one.
    #[cfg(test)]
    fn near(&self, p: Vec3, off: f32) -> bool {
        [Vec2::ZERO, Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y]
            .map(|d| DVec2::new(f64::from(p.x + d.x * off), f64::from(p.z + d.y * off)))
            .into_iter()
            .any(|at| {
                let (y, off) = (f64::from(p.y), f64::from(off));
                self.cells.iter().any(|cell| {
                    cell.holds(at) && y > cell.floor.at(at) - off && y < cell.vault.at(at) + off
                })
            })
    }

    /// Where the land is open over a tunnel: the outlines of its mouths, a
    /// little wider than they are.
    pub fn openings(&self) -> &[[Vec2; 4]] {
        &self.openings
    }

    /// Whether `at` lies in or just beside an opening: no ground to stand a
    /// tree on.
    pub fn opens_at(&self, at: Vec2) -> bool {
        self.openings.iter().any(|quad| {
            let turns = [0, 1, 2, 3].map(|n| {
                let (a, b) = (quad[n], quad[(n + 1) % 4]);
                (b - a).perp_dot(at - a)
            });
            turns.iter().all(|&t| t >= 0.0) || turns.iter().all(|&t| t <= 0.0)
        })
    }

    /// The pieces of plan with the land whole over them, each three corners
    /// and the height of its vault: nothing falls in under it.
    pub(crate) fn roofed(&self) -> impl Iterator<Item = ([Vec2; 3], f32)> + '_ {
        self.cells
            .iter()
            .filter(|cell| cell.roofed)
            .map(|cell| (cell.plan.map(|p| p.as_vec2()), cell.top as f32))
    }

    /// The pieces of ground it opens.
    pub(super) fn areas(&self) -> impl Iterator<Item = GroundArea> + '_ {
        self.openings.iter().map(|quad| {
            let [a, b, c, d] = *quad;
            GroundArea {
                lo: a.min(b).min(c).min(d),
                hi: a.max(b).max(c).max(d),
            }
        })
    }
}

/// What a part of a tunnel is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// The land's own rock and earth.
    Land,
    /// Built, of this.
    Built(TunnelMade),
}

/// A piece of the tunnels as it is spawned.
#[derive(Clone)]
pub(super) struct Part {
    pub mesh: Mesh,
    pub look: Look,
}

/// The tunnels of a ground, dug: what the ground loses, what takes its
/// place, and what stays for its readers.
pub(super) struct Dug {
    pub plan: Arc<Tunnels>,
    pub parts: Vec<Part>,
    /// What bears: the ground's own - what is left of it and the insides -
    /// told from what stands on it, the frames.
    pub colliders: Vec<(Collider, bool)>,
    gone: Vec<LandTriangle>,
    left: Vec<(LandTriangle, Poly)>,
}

/// Dig the tunnels `pieces` through the finished land `hm`, in a world whose
/// sea stands at `sea`. `None` without a tunnel.
pub(super) fn dig(hm: &HeightMap, pieces: &[ShapedPiece], sea: Option<f32>) -> Option<Dug> {
    if pieces.is_empty() || hm.width() < 2 || hm.width() != hm.height() {
        return None;
    }
    let grid = Grid::new(hm);
    let Dig {
        tubes,
        mut cells,
        over,
        gone,
    } = dig::dig(&grid, pieces, sea);
    for cell in &mut cells {
        let [a, b, c] = cell.plan;
        cell.roofed = [a, b, c, (a + b + c) / 3.0]
            .into_iter()
            .all(|p| grid.height(p) > cell.vault.at(p));
    }

    let mut told = Vec::new();
    let mut openings = Vec::new();
    let mut parts = Vec::new();
    let mut colliders = Vec::new();
    let mut left = Vec::new();
    for tube in tubes {
        let tube = match tube {
            Ok(tube) => tube,
            Err(why) => {
                told.push(Err(why));
                continue;
            }
        };
        let way = &tube.way;
        let rings = &way.rings;
        for run in rings.windows(2) {
            if run[0].open + run[1].open <= 0.0 {
                continue;
            }
            let wide = |ring: &way::Ring, on: f64, side: f64| {
                let out = 1.0 + f64::from(BARE) / ring.half.max(0.1);
                (ring.across(side * out) + ring.on * on * f64::from(BARE)).as_vec2()
            };
            openings.push([
                wide(&run[0], -1.0, -1.0),
                wide(&run[1], 1.0, -1.0),
                wide(&run[1], 1.0, 1.0),
                wide(&run[0], -1.0, 1.0),
            ]);
        }
        told.push(Ok(tell(way, &grid)));

        let blocks = mouth::frames(way, &grid, tube.made, tube.seed);
        let lined = matches!(tube.made, TunnelMade::Concrete | TunnelMade::Metal);
        let mut land = Drawn::default();
        let mut built = Drawn::default();
        let mut solid = Drawn::default();
        let lining = match tube.made {
            TunnelMade::Metal => mouth::STEEL,
            _ => mouth::CONCRETE,
        };
        for (skin, poly) in &tube.faces {
            let to = if lined && *skin == Skin::Wall {
                &mut built
            } else {
                &mut land
            };
            to.push(poly, lining);
            solid.push(poly, lining);
        }
        let mut frame = Drawn::default();
        for block in &blocks {
            for (quad, out) in block.faces() {
                let poly = quad.map(|at| Corner::new(at, out, [block.light, 1.0, 0.0]));
                if tube.made == TunnelMade::Rock {
                    land.push(&poly, block.colour);
                } else {
                    built.push(&poly, block.colour);
                }
                if block.solid {
                    frame.push(&poly, block.colour);
                }
            }
        }
        for (_, poly) in &tube.left {
            solid.push(poly, lining);
        }
        parts.extend(land.mesh(Look::Land, grid.half));
        parts.extend(built.mesh(Look::Built(tube.made), grid.half));
        colliders.extend(solid.collider().map(|solid| (solid, true)));
        colliders.extend(frame.collider().map(|frame| (frame, false)));
        left.extend(tube.left);
    }
    Some(Dug {
        plan: Arc::new(Tunnels {
            cells,
            over,
            cell: grid.cell,
            half: grid.half,
            told,
            openings,
            pieces: pieces.to_vec(),
            sea,
        }),
        parts,
        colliders,
        gone,
        left,
    })
}

/// What there is to say of `way`.
fn tell(way: &way::Way, grid: &Grid) -> Told {
    let floor = |ring: &way::Ring| Vec3::new(ring.at.x as f32, ring.floor as f32, ring.at.y as f32);
    Told {
        long: way
            .rings
            .last()
            .zip(way.rings.first())
            .map_or(0.0, |(last, first)| (last.along - first.along) as f32),
        cave: way.cave,
        steep: way.steep as f32,
        mouths: mouth::mouths(way, grid)
            .iter()
            .map(|mouth| floor(&mouth.ring))
            .collect(),
        end: chamber(way).map_or(Vec3::ZERO, |ring| floor(&ring)),
    }
}

/// The ring in the middle of a cave's chamber, or a way's last.
fn chamber(way: &way::Way) -> Option<way::Ring> {
    if way.cave {
        way.rings
            .iter()
            .copied()
            .max_by(|a, b| a.half.total_cmp(&b.half))
    } else {
        way.rings.last().copied()
    }
}

/// A tunnel as it would be, for whoever still draws it.
#[derive(Clone, Debug)]
pub struct Sketched {
    /// Its rings from mouth to mouth: left foot, over the crown, right foot.
    pub rings: Vec<Vec<Vec3>>,
    pub told: Told,
}

/// `piece` as it would be dug through `hm`, or why it cannot be. `water` is
/// what stands in the world now: nobody is let begin a tunnel in a lake,
/// though one that a lake comes to later stays, and stays dry inside.
pub fn sketch(
    hm: &HeightMap,
    piece: &ShapedPiece,
    sea: Option<f32>,
    water: Option<&crate::water::WaterSurfaces>,
) -> Result<Sketched, Why> {
    let grid = Grid::new(hm);
    let height = |at: DVec2| grid.height(at);
    let way = way::of(
        piece,
        &way::Land {
            height: &height,
            half: grid.half,
            sea: sea.map(f64::from),
        },
    )?;
    let spring = way::spring(piece.made);
    let place = |at: DVec2, y: f64| Vec3::new(at.x as f32, y as f32, at.y as f32);
    let rings = way
        .rings
        .iter()
        .map(|ring| {
            let over = (0..=8).map(|n| {
                let u = -libm::cos(std::f64::consts::PI * f64::from(n) / 8.0);
                place(ring.across(u), ring.floor + ring.vault(u, spring))
            });
            std::iter::once(place(ring.across(-1.0), ring.floor))
                .chain(over)
                .chain([place(ring.across(1.0), ring.floor)])
                .collect()
        })
        .collect();
    let ends = [way.rings.first(), way.rings.last().filter(|_| !way.cave)];
    let wet = |ring: &way::Ring| {
        let at = place(ring.at, ring.floor);
        water
            .and_then(|water| water.surface_at(at))
            .is_some_and(|(_, level)| level > at.y)
    };
    if ends.into_iter().flatten().any(wet) {
        return Err(Why::Drowned);
    }
    Ok(Sketched {
        rings,
        told: tell(&way, &grid),
    })
}

impl Dug {
    /// Take the hole out of the ground's mesh, and put back what is left of
    /// the triangles it went through, looking as they did. Its corner lies at
    /// the mesh's origin.
    pub(super) fn open_mesh(&self, mesh: &mut Mesh, hm: &HeightMap) {
        let grid = Grid::new(hm);
        let squares = hm.width() - 1;
        let Some(Indices::U32(indices)) = mesh.indices_mut() else {
            return;
        };
        // From the last one down, so that the one put in its place is never
        // one still to go.
        let mut gone: Vec<usize> = self
            .gone
            .iter()
            .map(|&(x, z, second)| (z as usize * squares + x as usize) * 2 + usize::from(second))
            .collect();
        gone.sort_unstable();
        for n in gone.into_iter().rev() {
            let last = indices.len() - 3;
            indices.copy_within(last.., n * 3);
            indices.truncate(last);
        }

        let row = hm.width() as u32;
        let mut corners: Vec<([u32; 3], [f32; 3], [f32; 3])> = Vec::new();
        for (which, poly) in &self.left {
            let (x, z, second) = *which;
            let own = if second {
                [(x + 1, z), (x, z + 1), (x + 1, z + 1)]
            } else {
                [(x, z), (x, z + 1), (x + 1, z)]
            }
            .map(|(x, z)| z * row + x);
            let plan = grid.triangle(*which).map(dig::plan_of);
            let shares = |at: DVec3| {
                let at = dig::plan_of(at);
                let area = (plan[1] - plan[0]).perp_dot(plan[2] - plan[0]);
                let b = (at - plan[0]).perp_dot(plan[2] - plan[0]) / area;
                let c = (plan[1] - plan[0]).perp_dot(at - plan[0]) / area;
                [1.0 - b - c, b, c].map(|v| v as f32)
            };
            for t in 2..poly.len() {
                for corner in [poly[0], poly[t - 1], poly[t]] {
                    let at = corner.at + DVec3::new(grid.half, 0.0, grid.half);
                    corners.push((own, shares(corner.at), at.as_vec3().to_array()));
                }
            }
        }
        let first = mesh.count_vertices() as u32;
        if let Some(Indices::U32(indices)) = mesh.indices_mut() {
            indices.extend((0..corners.len() as u32).map(|n| first + n));
        }
        for (attribute, values) in mesh.attributes_mut() {
            let place = attribute.id == Mesh::ATTRIBUTE_POSITION.id;
            let unit = attribute.id != Mesh::ATTRIBUTE_UV_0.id;
            match values {
                VertexAttributeValues::Float32x3(of) if place => {
                    of.extend(corners.iter().map(|(_, _, at)| *at));
                }
                VertexAttributeValues::Float32x3(of) => put_between(of, &corners, unit),
                VertexAttributeValues::Float32x2(of) => put_between(of, &corners, false),
                VertexAttributeValues::Float32x4(of) => {
                    let from = of.len();
                    put_between(of, &corners, false);
                    // A tangent, and which way round it is.
                    for (n, (own, _, _)) in corners.iter().enumerate() {
                        let sign = of[own[0] as usize][3];
                        let [x, y, z, _] = of[from + n];
                        let way = Vec3::new(x, y, z).normalize_or(Vec3::X);
                        of[from + n] = way.extend(sign).to_array();
                    }
                }
                _ => {}
            }
        }
    }

    /// Take the hole out of the ground's heightfield.
    pub(super) fn open_collider(&self, ground: &Collider) -> Collider {
        let Some(field) = ground.shape().as_heightfield() else {
            return ground.clone();
        };
        let mut field = field.clone();
        for &(x, z, second) in &self.gone {
            let (row, column) = (z as usize, x as usize);
            let status = field.cell_status(row, column)
                | if second {
                    HeightFieldCellStatus::RIGHT_TRIANGLE_REMOVED
                } else {
                    HeightFieldCellStatus::LEFT_TRIANGLE_REMOVED
                };
            field.set_cell_status(row, column, status);
        }
        Collider::from(SharedShape::new(field))
    }
}

/// Add to `of` what each corner has of its triangle's three.
fn put_between<const N: usize>(
    of: &mut Vec<[f32; N]>,
    corners: &[([u32; 3], [f32; 3], [f32; 3])],
    unit: bool,
) {
    let more: Vec<[f32; N]> = corners
        .iter()
        .map(|(own, shares, _)| {
            let mut mixed = [0.0; N];
            for (&n, share) in own.iter().zip(shares) {
                for (to, from) in mixed.iter_mut().zip(of[n as usize]) {
                    *to += from * share;
                }
            }
            if unit {
                let long = mixed.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
                mixed = mixed.map(|v| v / long);
            }
            mixed
        })
        .collect();
    of.extend(more);
}

/// Triangles on their way into a mesh or a collider, in the world's frame.
#[derive(Default)]
struct Drawn {
    corners: Vec<(Vec3, Vec3, [f32; 2], [f32; 3])>,
}

impl Drawn {
    fn push(&mut self, poly: &[Corner], colour: [f32; 3]) {
        for t in 2..poly.len() {
            for corner in [&poly[0], &poly[t - 1], &poly[t]] {
                self.corners.push((
                    corner.at.as_vec3(),
                    corner.normal.as_vec3().normalize_or(Vec3::Y),
                    [corner.has[0] as f32, corner.has[1] as f32],
                    colour,
                ));
            }
        }
    }

    fn mesh(self, look: Look, half: f64) -> Option<Part> {
        if self.corners.is_empty() {
            return None;
        }
        let half = half as f32;
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        let places: Vec<[f32; 3]> = self.corners.iter().map(|c| c.0.to_array()).collect();
        let normals: Vec<[f32; 3]> = self.corners.iter().map(|c| c.1.to_array()).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, places);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        let plan: Vec<[f32; 2]> = self
            .corners
            .iter()
            .map(|(at, ..)| [(at.x + half) / (2.0 * half), (at.z + half) / (2.0 * half)])
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, plan);
        // How light it is there, and how much of it is rock.
        let inside: Vec<[f32; 2]> = self.corners.iter().map(|c| c.2).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, inside);
        match look {
            // Along the plan's x, as the ground's own tangents run.
            Look::Land => {
                let tangents: Vec<[f32; 4]> = self
                    .corners
                    .iter()
                    .map(|(_, normal, ..)| {
                        let along = Vec3::X - *normal * normal.x;
                        along
                            .try_normalize()
                            .unwrap_or(Vec3::Z)
                            .extend(GROUND_TANGENT)
                            .to_array()
                    })
                    .collect();
                mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
            }
            Look::Built(_) => {
                let colours: Vec<[f32; 4]> = self
                    .corners
                    .iter()
                    .map(|c| [c.3[0], c.3[1], c.3[2], 1.0])
                    .collect();
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
            }
        }
        Some(Part { mesh, look })
    }

    fn collider(self) -> Option<Collider> {
        if self.corners.is_empty() {
            return None;
        }
        let places: Vec<Vec3> = self.corners.iter().map(|c| c.0).collect();
        let faces: Vec<[u32; 3]> = (0..places.len() as u32 / 3)
            .map(|n| [n * 3, n * 3 + 1, n * 3 + 2])
            .collect();
        // As the ground's own heightfield is built: a wheel does not catch
        // on the seam between two triangles of one floor (#1538).
        let flags = TrimeshFlags::FIX_INTERNAL_EDGES
            | TrimeshFlags::DELETE_DEGENERATE_TRIANGLES
            | TrimeshFlags::DELETE_DUPLICATE_TRIANGLES;
        Collider::try_trimesh_with_config(places, faces, flags).ok()
    }
}

/// Which way round the ground's tangents are, as `super::tangents` writes
/// them.
const GROUND_TANGENT: f32 = 1.0;

/// How much of the open sky's light a built wall takes at each share of the
/// day, as the picture its ambient light is read from: a line from dark to
/// bright, looked up along the wall's second UV.
pub(super) fn daylight_image() -> Image {
    use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    const WIDE: u32 = 64;
    let line = (0..WIDE).flat_map(|n| {
        let day = n as f32 / (WIDE - 1) as f32;
        let bright = (INSIDE + (1.0 - INSIDE) * day) * 255.0;
        [bright.round() as u8, 255, 255, 255]
    });
    let mut image = Image::new(
        Extent3d {
            width: WIDE,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        line.collect(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// What of the sky's light is left deep inside, where none gets: enough to
/// see that there is a wall. As `splat.wesl` has it for the rock.
const INSIDE: f32 = 0.26;

/// The surface of what is built of `made`; its colours lie on its corners.
pub(super) fn surface(made: TunnelMade, daylight: Handle<Image>) -> StandardMaterial {
    let (rough, metal) = match made {
        TunnelMade::Rock | TunnelMade::Stone => (0.95, 0.0),
        TunnelMade::Timber => (0.85, 0.0),
        TunnelMade::Concrete => (0.8, 0.0),
        TunnelMade::Metal => (0.5, 0.6),
    };
    StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: rough,
        metallic: metal,
        occlusion_texture: Some(daylight),
        occlusion_channel: bevy::mesh::UvChannel::Uv1,
        ..default()
    }
}
