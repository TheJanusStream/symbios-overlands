//! Faces drawn twice in one place (#1436): z-fighting in what `room set`
//! writes.
//!
//! Two faces that lie in one plane and face one way are drawn at one depth,
//! and the renderer settles which of them is in front pixel by pixel and
//! frame by frame - a flicker a person sees at once as they move, and a
//! still picture barely shows. The agent builds from pictures, so it is told
//! instead: the owner found the first one live, on the front of a garage the
//! agent had written as JSON, where a header overlapped the panels beside a
//! door in one plane.
//!
//! Every primitive of a generator is meshed through the real mesher and
//! placed by its tree's composed transforms - the geometry the world draws,
//! taper, cut and hollow included. So is every terminal a shape grammar in
//! the tree derives (#1503): each Shape node's grammar is derived, and each
//! of its terminals meshed and placed, by the spawner's own code
//! (`crate::deriving`), every terminal a piece of its own, placed by
//! its node's transform times its own as the spawner parents it. A Shape
//! node whose grammar does not parse or derive is spawned with nothing
//! below it, its children included, and so it is read: nothing of it or
//! under it is a piece. Every pair of pieces whose triangles share a plane
//! and a facing direction, with area in common, is named. Four kinds of
//! shared plane are left out, because nobody can see them: faces that face
//! each other, which are pressed between their two solids; a shared patch
//! buried inside a third piece, as where a lattice's braces cross inside
//! its leg; faces meeting wholly below the generator's anchor, which stands
//! on the ground; and, where a terminal is one of the pair, a strip of
//! shared face narrower than [`MIN_WIDTH_M`]. The shape mesher draws each
//! face a grammar splits off flat - a wall of `Comp(Faces)`, a roof's
//! slope - as a slab 1 mm thick, so where two meet at a corner, one's end
//! lies half a millimetre from the other's face along a strip that thin,
//! far too thin to see flicker; named, every corner of every such building
//! was. How wide a strip is, is judged over the whole stretch of face the
//! pair shares where it lies, not one triangle's worth at a time: a round
//! cap is drawn as a fan of slivers each narrower than that, and a cap
//! flush with a terminal's face is a disc that flickers - as is each of
//! two caps in one face, however far apart. What is left is what flickers.

use std::collections::HashMap;
use std::ops::Range;
use std::time::Instant;

use bevy::math::Affine3A;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy_symbios_shape::cache::MeshCacheKey;
use serde_json::{Value, json};

use crate::measure::{is_primitive, transform_of};
use crate::mesher::build_primitive_mesh;
use crate::pds::{Generator, GeneratorKind};

/// Faces this close to one plane are drawn at one depth (m).
pub(crate) const PLANE_TOLERANCE_M: f32 = 1.0e-3;

/// Normals closer than this, as a cosine, face one way.
pub(crate) const SAME_WAY_COS: f32 = 0.9999;

/// A shared patch smaller than this is not named (m²): 10 cm², about a
/// 3 cm square.
pub(crate) const MIN_AREA_M2: f32 = 1.0e-3;

/// Where a terminal is one of a pair, a strip of shared face narrower than
/// this is not counted (m): twice the millimetre the shape mesher gives a
/// flat face (`scope_to_transform` draws a scope of no depth 1 mm deep),
/// whose end is the widest strip such a slab can share with its
/// neighbour's face. A patch is left out only where the stretch of face it
/// lies in is that narrow ([`Region::narrow`]): a patch is one triangle
/// clipped to another, and a round cap's fan cuts even a wide disc into
/// slivers narrower than this.
pub(crate) const MIN_WIDTH_M: f32 = 2.0e-3;

/// How far in front of a shared patch its visibility is probed (m).
pub(crate) const PROBE_M: f32 = 2.0e-3;

/// The direction a point-in-solid ray is cast: along no axis and in no
/// plane an authored face is likely to lie in, so it rarely grazes an edge.
pub(crate) const RAY: Vec3 = Vec3::new(0.296_8, 0.881_3, 0.367_7);

/// Two pieces of one generator drawing faces in one place.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Overlap {
    /// Each piece's path of child indices from the generator's root: a
    /// primitive's own node, or the Shape node a terminal was derived from.
    pub(crate) a: Vec<usize>,
    pub(crate) b: Vec<usize>,
    /// Which of its node's terminals each piece is, when it is a shape
    /// grammar's rather than a primitive (#1503).
    pub(crate) a_terminal: Option<TerminalName>,
    pub(crate) b_terminal: Option<TerminalName>,
    /// The area they draw in one place where it can be seen (m²).
    pub(crate) area_m2: f32,
}

/// A terminal of a shape grammar, named so that its rule can be found.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TerminalName {
    /// Its place in the derivation, from 0: the order the spawner meshes
    /// the node's terminals in.
    pub(crate) index: usize,
    /// The mesh id its rule emitted, the string of `I("...")`.
    pub(crate) mesh: String,
    /// The material slot stamped on it, the string of `Mat("...")`.
    pub(crate) material: Option<String>,
}

impl TerminalName {
    pub(crate) fn json(&self) -> Value {
        json!({
            "index": self.index,
            "mesh": self.mesh,
            "material": self.material,
        })
    }
}

/// One triangle as the world draws it, facing out of its solid.
pub(crate) struct Tri {
    pub(crate) v: [Vec3; 3],
    pub(crate) normal: Vec3,
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
}

/// One primitive, or one terminal of a shape grammar, as the world draws
/// it.
pub(crate) struct Piece {
    pub(crate) path: Vec<usize>,
    /// Which terminal of the Shape node at `path` this is; `None` for a
    /// primitive.
    pub(crate) terminal: Option<TerminalName>,
    pub(crate) tris: Vec<Tri>,
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
    /// Whether it has an inside a point can be in. A terminal meshed as a
    /// flat panel - a hip roof's slope, a gable end - is two faces back to
    /// back with nothing between them, and has none.
    pub(crate) solid: bool,
}

impl Piece {
    /// Whether `point` is inside this piece's solid: a ray from it crosses
    /// the surface an odd number of times.
    pub(crate) fn contains(&self, point: Vec3) -> bool {
        self.solid
            && boxes_meet(point, point, self.min, self.max)
            && self
                .tris
                .iter()
                .filter(|tri| ray_crosses(point, RAY, tri))
                .count()
                % 2
                == 1
    }
}

/// A mesh as the check reads it, in its own space before it is placed.
pub(crate) struct Unit {
    pub(crate) corners: Vec<Vec3>,
    /// The corners each triangle takes, three by three.
    pub(crate) order: Vec<usize>,
    /// Whether it encloses a volume a point can be in.
    pub(crate) solid: bool,
}

impl Unit {
    /// `mesh`'s corners and triangles, `None` when it has no positions;
    /// taken for a solid when it is `closed`, or else when it encloses a
    /// volume.
    pub(crate) fn of(mesh: &Mesh, closed: bool) -> Option<Self> {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return None;
        };
        let corners: Vec<Vec3> = positions.iter().map(|p| Vec3::from_array(*p)).collect();
        let order: Vec<usize> = match mesh.indices() {
            Some(indices) => indices.iter().collect(),
            None => (0..corners.len()).collect(),
        };
        let solid = closed || encloses_volume(&corners, &order);
        Some(Self {
            corners,
            order,
            solid,
        })
    }

    /// This mesh placed by `world`: the primitive at `path`, or `terminal`
    /// of the Shape node there.
    pub(crate) fn place(
        &self,
        world: Affine3A,
        path: &[usize],
        terminal: Option<TerminalName>,
    ) -> Option<Piece> {
        let at: Vec<Vec3> = self
            .corners
            .iter()
            .map(|p| world.transform_point3(*p))
            .collect();
        // A mirroring transform turns every triangle's winding: turn it
        // back, so each winds counter-clockwise round the normal pointing
        // out of its solid - the normal and the clipping in `shared_patch`
        // both rest on it.
        let mirrored = world.matrix3.determinant() < 0.0;
        let tris: Vec<Tri> = self
            .order
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|corners| {
                let mut v = [
                    at.get(corners[0])?,
                    at.get(corners[1])?,
                    at.get(corners[2])?,
                ]
                .map(|p| *p);
                if mirrored {
                    v.swap(1, 2);
                }
                let cross = (v[1] - v[0]).cross(v[2] - v[0]);
                let twice_area = cross.length();
                (twice_area > f32::EPSILON).then(|| Tri {
                    v,
                    normal: cross / twice_area,
                    min: v[0].min(v[1]).min(v[2]),
                    max: v[0].max(v[1]).max(v[2]),
                })
            })
            .collect();
        let min = tris.iter().fold(Vec3::INFINITY, |m, tri| m.min(tri.min));
        let max = tris
            .iter()
            .fold(Vec3::NEG_INFINITY, |m, tri| m.max(tri.max));
        (!tris.is_empty()).then(|| Piece {
            path: path.to_vec(),
            terminal,
            tris,
            min,
            max,
            solid: self.solid,
        })
    }
}

/// Whether `a` and `b` are one piece drawn in one place: the same node's,
/// both primitives or both terminals, with the same triangles.
pub(crate) fn same_piece(a: &Piece, b: &Piece) -> bool {
    a.path == b.path
        && a.terminal.is_some() == b.terminal.is_some()
        && a.tris.len() == b.tris.len()
        && a.tris.iter().zip(&b.tris).all(|(x, y)| x.v == y.v)
}

/// The time the check may yet take: a clock it asks between one step and
/// the next, and once that says the time is spent, the check stops where
/// it is.
pub(crate) struct Budget {
    pub(crate) clock: Box<dyn FnMut() -> bool>,
    pub(crate) spent: bool,
}

impl Budget {
    /// A budget spent at `deadline`.
    pub(crate) fn until(deadline: Instant) -> Self {
        Self::new(move || Instant::now() >= deadline)
    }

    /// A budget spent when `clock` first says it is.
    pub(crate) fn new(clock: impl FnMut() -> bool + 'static) -> Self {
        Self {
            clock: Box::new(clock),
            spent: false,
        }
    }

    /// Whether the time is spent; once it is, it stays spent.
    pub(crate) fn spent(&mut self) -> bool {
        if !self.spent {
            self.spent = (self.clock)();
        }
        self.spent
    }
}

/// One generator, checked.
pub(crate) struct Checked {
    pub(crate) pieces: Vec<Piece>,
    /// Each pair of `pieces` that draws faces in one place where they can
    /// be seen, by index, with the area they draw there: the most area
    /// first.
    pub(crate) pairs: Vec<(usize, usize, f32)>,
    /// What each Shape node the check derived drew, in the order it was
    /// derived (#1507).
    pub(crate) grammars: Vec<Grammar>,
    /// Whether every pair was compared before the budget was spent.
    pub(crate) finished: bool,
}

/// What a Shape node's grammar drew when the check derived it (#1507).
pub(crate) struct Grammar {
    /// The node's path of child indices from the generator's root.
    pub(crate) path: Vec<usize>,
    /// How many terminals it derived, or why it drew nothing: the message
    /// the World Editor's grammar forge shows.
    pub(crate) drawn: Result<usize, String>,
}

impl Checked {
    /// The `k`th of `pairs`, named.
    pub(crate) fn overlap(&self, k: usize) -> Overlap {
        let (i, j, area_m2) = self.pairs[k];
        let (a, b) = (&self.pieces[i], &self.pieces[j]);
        Overlap {
            a: a.path.clone(),
            b: b.path.clone(),
            a_terminal: a.terminal.clone(),
            b_terminal: b.terminal.clone(),
            area_m2,
        }
    }
}

/// The pieces of `root`'s tree - primitives and the terminals of its shape
/// grammars - and the pairs of them that draw faces in one place where
/// they can be seen, compared for as long as `budget` lasts.
pub(crate) fn check(root: &Generator, budget: &mut Budget) -> Checked {
    let mut pieces = Vec::new();
    let mut grammars = Vec::new();
    collect(
        root,
        transform_of(&root.transform).compute_affine(),
        &mut Vec::new(),
        &mut pieces,
        &mut grammars,
        budget,
    );
    let tree = BoxTree::new(pieces.iter().map(|piece| (piece.min, piece.max)).collect());
    let mut pairs = Vec::new();
    let mut meeting = Vec::new();
    // Each pair once, in the order of the pieces, as every pair used to be
    // compared: of equal areas, the first found is named first.
    let finished = 'pairs: {
        // Spent while the pieces were being collected, some are missing.
        if budget.spent {
            break 'pairs false;
        }
        for i in 0..pieces.len() {
            meeting.clear();
            tree.any_meeting(pieces[i].min, pieces[i].max, |j| {
                if j > i {
                    meeting.push(j);
                }
                false
            });
            meeting.sort_unstable();
            for &j in &meeting {
                if budget.spent() {
                    break 'pairs false;
                }
                let Some(area) =
                    visible_shared_area(&pieces[i], &pieces[j], &pieces, [i, j], &tree, budget)
                else {
                    break 'pairs false;
                };
                if area >= MIN_AREA_M2 {
                    pairs.push((i, j, area));
                }
            }
        }
        true
    };
    pairs.sort_by(|x, y| y.2.total_cmp(&x.2));
    Checked {
        pieces,
        pairs,
        grammars,
        finished,
    }
}

/// Every primitive and every shape-grammar terminal under `node`, placed as
/// the world places it: each child by its parent's transform times its own,
/// as the spawner parents them, and each terminal by its node's, with what
/// each Shape node's grammar drew onto `grammars`. Nothing below a Shape
/// node whose grammar does not derive, which the world draws nothing of.
/// Stops where it is once `budget` is spent.
pub(crate) fn collect(
    node: &Generator,
    world: Affine3A,
    path: &mut Vec<usize>,
    out: &mut Vec<Piece>,
    grammars: &mut Vec<Grammar>,
    budget: &mut Budget,
) {
    if budget.spent() {
        return;
    }
    // A primitive is taken for the closed solid it is meshed as, as it
    // always was; a terminal is asked, since a flat panel encloses nothing.
    if is_primitive(&node.kind)
        && let Some(unit) = Unit::of(&build_primitive_mesh(&node.kind).mesh, true)
        && let Some(piece) = unit.place(world, path, None)
    {
        out.push(piece);
    }
    if !terminals(&node.kind, world, path, out, grammars, budget) {
        // The spawner hangs a node's children under the entity it spawns
        // for the node, and spawns none for a grammar that does not derive
        // (`spawn_node`): nothing below it is drawn.
        return;
    }
    for (i, child) in node.children.iter().enumerate() {
        path.push(i);
        let child_world = world * transform_of(&child.transform).compute_affine();
        collect(child, child_world, path, out, grammars, budget);
        path.pop();
    }
}

/// The terminals of `kind`, when it is a Shape node placed by `world`:
/// derived, meshed and placed by the spawner's own code
/// (`crate::deriving`), each by its own transform under its node's, as
/// the spawner hangs each terminal under the node's entity, with what its
/// grammar drew pushed onto `grammars` (#1507). Whether the world spawns
/// the node, as far as its grammar decides: a grammar that does not parse
/// or derive draws nothing in the world, adds nothing here, and is false;
/// every other node is true.
pub(crate) fn terminals(
    kind: &GeneratorKind,
    world: Affine3A,
    path: &[usize],
    out: &mut Vec<Piece>,
    grammars: &mut Vec<Grammar>,
    budget: &mut Budget,
) -> bool {
    let Some(def) = kind.shape_def() else {
        return true;
    };
    let model = match def.derive() {
        Ok(model) => model,
        Err(underived) => {
            grammars.push(Grammar {
                path: path.to_vec(),
                drawn: Err(underived.message().to_owned()),
            });
            return false;
        }
    };
    grammars.push(Grammar {
        path: path.to_vec(),
        drawn: Ok(model.terminals.len()),
    });
    // Terminals of one key draw one mesh, which the spawner builds once
    // and shares among them; so is it read here.
    let mut units: HashMap<MeshCacheKey, Option<Unit>> = HashMap::new();
    for (index, terminal) in model.terminals.iter().enumerate() {
        if budget.spent() {
            return true;
        }
        let bake = def.bake(terminal);
        let Some(unit) = units
            .entry(bake.cache_key())
            .or_insert_with(|| Unit::of(&bake.mesh(), false))
        else {
            continue;
        };
        let name = TerminalName {
            index,
            mesh: terminal.mesh_id.clone(),
            material: terminal.material.as_ref().map(|m| m.id.clone()),
        };
        let placed = world * bake.transform.compute_affine();
        if let Some(piece) = unit.place(placed, path, Some(name)) {
            out.push(piece);
        }
    }
    true
}

/// Whether the mesh of `corners`, wound by `order`, encloses a volume,
/// read in the mesh's own space before it is placed. Six times the volume
/// a closed mesh encloses is the sum over its triangles of `a . (b x c)`; a
/// flat panel, drawn as two faces back to back in the plane z = 0 as the
/// shape mesher draws a hip roof's slope or a gable end, sums to exactly
/// nothing, while a unit box sums to six.
pub(crate) fn encloses_volume(corners: &[Vec3], order: &[usize]) -> bool {
    let six_volume: f32 = order
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|at| {
            let [a, b, c] = [
                corners.get(at[0])?,
                corners.get(at[1])?,
                corners.get(at[2])?,
            ];
            Some(a.dot(b.cross(*c)))
        })
        .sum();
    six_volume.abs() > 1.0e-6
}

/// The area `a` and `b` draw in one plane facing one way, less what lies
/// buried inside any other of `pieces` (`skip` names `a` and `b`, and
/// `tree` holds all their boxes) and, where either is a terminal, less
/// every strip of it narrower than [`MIN_WIDTH_M`]; `None` when `budget`
/// was spent before it was measured.
pub(crate) fn visible_shared_area(
    a: &Piece,
    b: &Piece,
    pieces: &[Piece],
    skip: [usize; 2],
    tree: &BoxTree,
    budget: &mut Budget,
) -> Option<f32> {
    let slack = Vec3::splat(PLANE_TOLERANCE_M);
    let (lo, hi) = (a.min.max(b.min) - slack, a.max.min(b.max) + slack);
    let near = |tri: &&Tri| boxes_meet(tri.min, tri.max, lo, hi);
    let b_near: Vec<&Tri> = b.tris.iter().filter(near).collect();
    // Every patch the two share above the ground, with the triangle of `a`
    // it lies on.
    let mut patches: Vec<(&Tri, Patch)> = Vec::new();
    for ta in a.tris.iter().filter(near) {
        // Two fine meshes whose boxes meet may share no plane at all, and
        // then nothing further on asks the clock: a pipe in its sleeve is a
        // hundred thousand triangles against as many (#1503).
        if budget.spent() {
            return None;
        }
        for tb in &b_near {
            if ta.normal.dot(tb.normal) < SAME_WAY_COS
                || !boxes_meet(ta.min - slack, ta.max + slack, tb.min, tb.max)
                || tb
                    .v
                    .iter()
                    .any(|p| ta.normal.dot(*p - ta.v[0]).abs() > PLANE_TOLERANCE_M)
            {
                continue;
            }
            let Some(patch) = shared_patch(ta, tb) else {
                continue;
            };
            // A generator stands on the ground at its anchor, its y = 0, so
            // two faces meeting wholly below that - a buried footing's
            // underside - are in the ground where nobody sees them.
            if ta.v.iter().chain(&tb.v).all(|p| p.y < 0.0) {
                continue;
            }
            patches.push((ta, patch));
        }
    }
    // A pair of primitives keeps the rules it had before terminals were
    // checked; a terminal's flat faces are slabs 1 mm thick.
    let terminal = a.terminal.is_some() || b.terminal.is_some();
    let thin = |patch: &Patch| terminal && patch.width < MIN_WIDTH_M;
    let (regions, region_of) = if patches.iter().any(|(_, patch)| thin(patch)) {
        Region::of(&patches, budget)?
    } else {
        (Vec::new(), Vec::new())
    };
    let mut area = 0.0;
    for (at, (ta, patch)) in patches.iter().enumerate() {
        // Where two of the slabs the shape mesher draws a grammar's flat
        // faces as meet at a corner, one's end lies within a millimetre of
        // the other's face, along a strip too thin to see. A thin patch is
        // left out only where the stretch of face it lies in is as thin: a
        // round cap's fan cuts a disc into slivers as thin as that.
        if thin(patch) && regions[region_of[at]].narrow() {
            continue;
        }
        if budget.spent() {
            return None;
        }
        let probe = patch.centre + ta.normal * PROBE_M;
        let buried = tree.any_meeting(probe, probe, |k| {
            !skip.contains(&k) && pieces[k].contains(probe)
        });
        if !buried {
            area += patch.area;
        }
    }
    Some(area)
}

/// A stretch of face a pair of pieces shares in one plane, facing one way
/// (#1503): patches that meet one another, the area of them in all, and the
/// box round them.
pub(crate) struct Region {
    pub(crate) area: f32,
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
}

impl Region {
    /// The regions `patches` lie in, and which region each patch lies in,
    /// by index; `None` where `budget` was spent before they were found.
    /// A patch lies in the plane of the first patch whose plane holds it,
    /// as [`visible_shared_area`] holds two triangles to one, and a region
    /// is the patches of one plane joined by meeting, box to box, within
    /// [`PLANE_TOLERANCE_M`]: a strip is one region however long it runs,
    /// and two round caps of one piece in one face are two however far
    /// apart they stand - judged as one, their box made them a strip.
    pub(crate) fn of(
        patches: &[(&Tri, Patch)],
        budget: &mut Budget,
    ) -> Option<(Vec<Region>, Vec<usize>)> {
        let mut planes: Vec<(Vec3, f32)> = Vec::new();
        let mut in_plane: Vec<Vec<usize>> = Vec::new();
        for (at, (ta, _)) in patches.iter().enumerate() {
            let offset = ta.normal.dot(ta.v[0]);
            let plane = match planes.iter().position(|(normal, from_origin)| {
                ta.normal.dot(*normal) >= SAME_WAY_COS
                    && (offset - from_origin).abs() <= PLANE_TOLERANCE_M
            }) {
                Some(plane) => plane,
                None => {
                    planes.push((ta.normal, offset));
                    in_plane.push(Vec::new());
                    planes.len() - 1
                }
            };
            in_plane[plane].push(at);
        }
        // The patches of each plane that meet are joined: swept along the
        // axis they spread furthest along, each against the ones before it
        // whose box still reaches it.
        let slack = Vec3::splat(PLANE_TOLERANCE_M);
        let mut joined: Vec<usize> = (0..patches.len()).collect();
        for members in &mut in_plane {
            let (lo, hi) = members
                .iter()
                .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), &at| {
                    (lo.min(patches[at].1.min), hi.max(patches[at].1.max))
                });
            let axis = (hi - lo).max_position();
            members.sort_by(|&i, &j| patches[i].1.min[axis].total_cmp(&patches[j].1.min[axis]));
            let mut reaching: Vec<usize> = Vec::new();
            for &at in members.iter() {
                if budget.spent() {
                    return None;
                }
                let patch = &patches[at].1;
                reaching.retain(|&before| {
                    patches[before].1.max[axis] + PLANE_TOLERANCE_M >= patch.min[axis]
                });
                for &before in &reaching {
                    let other = &patches[before].1;
                    if boxes_meet(other.min - slack, other.max + slack, patch.min, patch.max) {
                        let (i, j) = (
                            first_joined(&mut joined, before),
                            first_joined(&mut joined, at),
                        );
                        joined[i.max(j)] = i.min(j);
                    }
                }
                reaching.push(at);
            }
        }
        let mut regions: Vec<Region> = Vec::new();
        let mut region_at: Vec<Option<usize>> = vec![None; patches.len()];
        let mut region_of = Vec::with_capacity(patches.len());
        for (at, (_, patch)) in patches.iter().enumerate() {
            let first = first_joined(&mut joined, at);
            let region = *region_at[first].get_or_insert_with(|| {
                regions.push(Region {
                    area: 0.0,
                    min: Vec3::INFINITY,
                    max: Vec3::NEG_INFINITY,
                });
                regions.len() - 1
            });
            let into = &mut regions[region];
            into.area += patch.area;
            into.min = into.min.min(patch.min);
            into.max = into.max.max(patch.max);
            region_of.push(region);
        }
        Some((regions, region_of))
    }

    /// Whether it is a strip narrower than [`MIN_WIDTH_M`]: its area over
    /// the diagonal of its box, which is a strip's width - the box of a
    /// strip is as long as the strip - and a little more than a disc's
    /// radius.
    pub(crate) fn narrow(&self) -> bool {
        self.area < MIN_WIDTH_M * (self.max - self.min).length()
    }
}

/// The first patch of those `at` is joined to, by `joined`, which holds for
/// each patch one it is joined to that comes before it, or itself.
pub(crate) fn first_joined(joined: &mut [usize], mut at: usize) -> usize {
    while joined[at] != at {
        joined[at] = joined[joined[at]];
        at = joined[at];
    }
    at
}

/// What two coplanar triangles facing one way have in common.
pub(crate) struct Patch {
    pub(crate) area: f32,
    pub(crate) centre: Vec3,
    /// How wide it is at its narrowest (m).
    pub(crate) width: f32,
    /// The least and greatest corners of the box round it.
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
}

/// The patch two coplanar triangles facing one way have in common: `ta`
/// clipped to `tb` in `ta`'s plane. Both wind the same way round their
/// shared normal, so each is counter-clockwise in a frame whose second
/// axis is the normal crossed with the first.
pub(crate) fn shared_patch(ta: &Tri, tb: &Tri) -> Option<Patch> {
    let u = (ta.v[1] - ta.v[0]).normalize();
    let w = ta.normal.cross(u);
    let flat = |p: Vec3| {
        let d = p - ta.v[0];
        Vec2::new(d.dot(u), d.dot(w))
    };
    let mut patch: Vec<Vec2> = ta.v.iter().map(|p| flat(*p)).collect();
    let edge = [flat(tb.v[0]), flat(tb.v[1]), flat(tb.v[2])];
    for k in 0..3 {
        patch = keep_left_of(&patch, edge[k], edge[(k + 1) % 3]);
        if patch.len() < 3 {
            return None;
        }
    }
    let (area, centre) = area_and_centre(&patch);
    let lift = |q: Vec2| ta.v[0] + u * q.x + w * q.y;
    let (min, max) = patch
        .iter()
        .map(|q| lift(*q))
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p), hi.max(p))
        });
    (area > 0.0).then(|| Patch {
        area,
        centre: lift(centre),
        width: narrowest(&patch),
        min,
        max,
    })
}

/// The part of the convex polygon `poly` on the left of the line from `a`
/// to `b` (Sutherland-Hodgman, one edge).
pub(crate) fn keep_left_of(poly: &[Vec2], a: Vec2, b: Vec2) -> Vec<Vec2> {
    let side = |p: Vec2| (b - a).perp_dot(p - a);
    let mut kept = Vec::with_capacity(poly.len() + 1);
    for (i, &p) in poly.iter().enumerate() {
        let q = poly[(i + 1) % poly.len()];
        let (sp, sq) = (side(p), side(q));
        if sp >= 0.0 {
            kept.push(p);
        }
        if (sp >= 0.0) != (sq >= 0.0) {
            kept.push(p + (q - p) * (sp / (sp - sq)));
        }
    }
    kept
}

/// A polygon's area and centroid (the shoelace formula).
pub(crate) fn area_and_centre(poly: &[Vec2]) -> (f32, Vec2) {
    let mut twice = 0.0;
    let mut weighted = Vec2::ZERO;
    for (i, &p) in poly.iter().enumerate() {
        let q = poly[(i + 1) % poly.len()];
        let cross = p.perp_dot(q);
        twice += cross;
        weighted += (p + q) * cross;
    }
    if twice.abs() <= f32::EPSILON {
        return (0.0, Vec2::ZERO);
    }
    (twice.abs() / 2.0, weighted / (3.0 * twice))
}

/// How wide the convex polygon `poly` is at its narrowest: the least
/// distance between two parallel lines that hold it between them, one of
/// which runs along one of its sides.
pub(crate) fn narrowest(poly: &[Vec2]) -> f32 {
    let mut least = f32::INFINITY;
    for (i, &p) in poly.iter().enumerate() {
        let side = poly[(i + 1) % poly.len()] - p;
        let length = side.length();
        if length <= f32::EPSILON {
            continue;
        }
        let across = poly
            .iter()
            .map(|q| side.perp_dot(*q - p).abs() / length)
            .fold(0.0, f32::max);
        least = least.min(across);
    }
    least
}

/// Whether the ray from `origin` along `dir` crosses `tri` (Moller-Trumbore).
pub(crate) fn ray_crosses(origin: Vec3, dir: Vec3, tri: &Tri) -> bool {
    let e1 = tri.v[1] - tri.v[0];
    let e2 = tri.v[2] - tri.v[0];
    let h = dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1.0e-12 {
        return false;
    }
    let s = origin - tri.v[0];
    let u = s.dot(h) / det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = s.cross(e1);
    let v = dir.dot(q) / det;
    v >= 0.0 && u + v <= 1.0 && e2.dot(q) / det > 0.0
}

pub(crate) fn boxes_meet(a_min: Vec3, a_max: Vec3, b_min: Vec3, b_max: Vec3) -> bool {
    a_min.cmple(b_max).all() && b_min.cmple(a_max).all()
}

/// A node of the tree holding at most this many boxes is a leaf.
pub(crate) const LEAF_BOXES: usize = 8;

/// Boxes halved and halved again, so that the few meeting one box are
/// found without comparing it with every other (#1503). Each node holds
/// the box around all of its own: a node whose box misses the one asked
/// about holds none that meets it, and is passed over whole.
pub(crate) struct BoxTree {
    /// Each box's least and greatest corner.
    pub(crate) boxes: Vec<(Vec3, Vec3)>,
    /// The root first; each node holds two halves or, as a leaf, a run of
    /// `items`.
    pub(crate) nodes: Vec<BoxNode>,
    /// Box indices, ordered so that each leaf's lie in one run.
    pub(crate) items: Vec<usize>,
    /// How many boxes the tree has compared with one asked about: for a
    /// test to see how many it passed over.
    #[cfg(test)]
    pub(crate) compared: std::cell::Cell<usize>,
}

pub(crate) struct BoxNode {
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
    pub(crate) holds: Holds,
}

pub(crate) enum Holds {
    /// Two nodes, by index.
    Halves(usize, usize),
    /// A leaf's run of `items`.
    Run(Range<usize>),
}

impl BoxTree {
    pub(crate) fn new(boxes: Vec<(Vec3, Vec3)>) -> Self {
        let mut tree = Self {
            items: (0..boxes.len()).collect(),
            boxes,
            nodes: Vec::new(),
            #[cfg(test)]
            compared: std::cell::Cell::new(0),
        };
        if !tree.items.is_empty() {
            tree.halve(0..tree.items.len());
        }
        tree
    }

    /// Adds the node holding the boxes of `items[run]` and returns its
    /// index: while it holds more than [`LEAF_BOXES`], halved about the
    /// middle one of their centres along the axis they spread widest on.
    pub(crate) fn halve(&mut self, run: Range<usize>) -> usize {
        let (mut min, mut max) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for &i in &self.items[run.clone()] {
            let (lo, hi) = self.boxes[i];
            min = min.min(lo);
            max = max.max(hi);
            // Twice each centre, which orders them as the centres do.
            low = low.min(lo + hi);
            high = high.max(lo + hi);
        }
        let at = self.nodes.len();
        self.nodes.push(BoxNode {
            min,
            max,
            holds: Holds::Run(run.clone()),
        });
        if run.len() > LEAF_BOXES {
            let axis = (high - low).max_position();
            let half = run.len() / 2;
            let boxes = &self.boxes;
            self.items[run.clone()].select_nth_unstable_by(half, |&x, &y| {
                let centre = |i: usize| boxes[i].0[axis] + boxes[i].1[axis];
                centre(x).total_cmp(&centre(y))
            });
            let lower = self.halve(run.start..run.start + half);
            let upper = self.halve(run.start + half..run.end);
            self.nodes[at].holds = Holds::Halves(lower, upper);
        }
        at
    }

    /// Calls `each` with the index of every box that meets `min..max`, as
    /// [`boxes_meet`] decides, until it returns true; whether one did.
    pub(crate) fn any_meeting(
        &self,
        min: Vec3,
        max: Vec3,
        mut each: impl FnMut(usize) -> bool,
    ) -> bool {
        let mut todo = Vec::new();
        if !self.nodes.is_empty() {
            todo.push(0);
        }
        while let Some(at) = todo.pop() {
            let node = &self.nodes[at];
            if !boxes_meet(node.min, node.max, min, max) {
                continue;
            }
            match &node.holds {
                Holds::Halves(lower, upper) => todo.extend([*lower, *upper]),
                Holds::Run(run) => {
                    for &i in &self.items[run.clone()] {
                        #[cfg(test)]
                        self.compared.set(self.compared.get() + 1);
                        let (lo, hi) = self.boxes[i];
                        if boxes_meet(lo, hi, min, max) && each(i) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

/// Every pair of pieces of `root` that draws faces in one place where they
/// can be seen, the most area first, each as one line naming both pieces
/// and the area they share - the check `room set` runs, with no clock. For
/// the catalogue's overhaul guard and census (#1575,
/// `catalogue::items::overhaul`), where nobody waits on an answer and a
/// grammar building may take longer than the agent's `CHECK_TIME` to compare whole -
/// and for a street building's check (#1598), which the render tool runs.
pub(crate) fn coplanar_overlap_lines(root: &Generator) -> Vec<String> {
    let mut budget = Budget::new(|| false);
    let checked = check(root, &mut budget);
    (0..checked.pairs.len())
        .map(|k| {
            let pair = checked.overlap(k);
            format!(
                "{:.2} m2: {} and {}",
                pair.area_m2,
                piece_line(root, &pair.a, pair.a_terminal.as_ref()),
                piece_line(root, &pair.b, pair.b_terminal.as_ref())
            )
        })
        .collect()
}

/// A piece named for a person reading a test failure: its node's path of
/// child indices and kind, and which terminal of it, if a grammar's.
pub(crate) fn piece_line(
    root: &Generator,
    path: &[usize],
    terminal: Option<&TerminalName>,
) -> String {
    let node = path
        .iter()
        .try_fold(root, |node, &i| node.children.get(i))
        .map_or("?", |node| node.kind_tag());
    let mut line = format!("{node} at children{path:?}");
    if let Some(terminal) = terminal {
        line.push_str(&format!(
            " terminal {} (I(\"{}\"){})",
            terminal.index,
            terminal.mesh,
            terminal
                .material
                .as_deref()
                .map(|m| format!(", Mat(\"{m}\")"))
                .unwrap_or_default()
        ));
    }
    line
}
