//! The flowers in the grass (#2163): near the camera the blades that flower
//! are plants - a stalk, leaves and a head one can name - and further out they
//! are blades with a coloured tip, as all of them once were.
//!
//! * **What grows** ([`Flora`]) is what the world's grass already says
//!   (`super::profile`): up to four flower colours and the share of its blades
//!   that flower. Each colour has a kind of its own ([`shapes::Kind`]), picked
//!   among those that wear it by the world's terrain seed and the colour
//!   alone, so worlds differ and everybody in one sees the same - and a world
//!   saved before there were plants has them, its owner's settings meaning
//!   what they meant.
//! * **Where**: in drifts ([`drift`]). Each colour has a field of its own, and
//!   where one stands over the others its kind grows, thickly where it stands
//!   high, with strays of the others between. The blades' tips further out
//!   take their colours from the same fields.
//! * **How many**: as many on average as the share says, until they are as
//!   many as a meadow holds ([`mean_plants`]). They are fewer than the blades
//!   that would flower: a plant is larger than a blade. Of a field set to
//!   flower more than that the rest stays coloured blades, near by too.
//! * **How it is drawn**: 3 m tiles, each a prefix of the same plants as the
//!   blades' tiles are of the same blades ([`super::tiles`]) - the fewest that
//!   hold what its drifts and its ground can grow - at a detail by its
//!   distance. `assets/shaders/flower.wesl` stands each plant on the ground by
//!   the blades' own rules (`grass_common.wesl`), and reads what its kind
//!   looks like from the material's uniform block, so a mesh serves every
//!   kind.
//! * **No popping**: each plant shrinks away at a distance of its own while a
//!   blade's tip takes its colour (`grass_common.wesl`'s `handed_over`), and
//!   takes the shape of fewer corners before it is drawn with them.
//! * **And** now and then a ladybird sits on one.

pub mod shapes;

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoAutoAabb;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::material::{GrassMaterial, GrassUniforms};
use super::profile::GrassProfile;
use super::{GrassField, GrassViewer, tiles};
use crate::camera::WorldCamera;
use crate::config::grass as cfg;
use crate::ground_cover::GroundCover;
use crate::terrain::FinishedHeightMap;
use shapes::{CORNERS, Detail, GUEST_CORNERS, Kind};

const FLOWER_SHADER_PATH: &str = "shaders/flower.wesl";

/// How much larger than modelled a plant's leaves and head are drawn: the
/// blades it stands among are wide ones. And how much larger again at the end
/// of its reach, where the blades' tips, which are broad, take over.
const LARGER: f32 = 1.3;
const FAR_LARGER: f32 = 0.7;

/// Where the first plants hand over to the blades' tips, as a share of their
/// reach (`grass_common.wesl`'s `HAND_FROM`; the last do at all of it), and how
/// much of that goes by a plant's rank (`flower.wesl`'s `STAYS_BY_RANK`).
const HAND_FROM: f32 = 0.66;
const STAYS_BY_RANK: f32 = 0.75;

/// The most flower colours a world has.
const COLOURS: usize = crate::pds::sanitize::limits::MAX_GRASS_FLOWER_COLORS;
/// Every corner the block holds: a kind's for each colour, then the guest's.
const ALL_CORNERS: usize = COLOURS * CORNERS + GUEST_CORNERS;

/// The flowers' material: the blades', with what the plants look like.
pub type FlowerMaterial = ExtendedMaterial<StandardMaterial, FlowerExtension>;

/// The uniform block `flower.wesl` reads, mirrored there as `FloraUniforms`:
/// every member 16 bytes wide, and the whole under the 16 KiB a WebGL2 block
/// may have.
#[derive(Clone, Debug, PartialEq, ShaderType)]
pub struct FloraUniforms {
    /// How far the plants reach, where the middle and the far detail begin
    /// (m), and how many flower colours the world has.
    pub reach: Vec4,
    /// In `x` the share of a tile's plants that stand where the drifts are
    /// thickest.
    pub field: Vec4,
    /// For each colour: the petals', linear RGB, and the plant's height (m).
    pub petal: [Vec4; COLOURS],
    /// The petals' at their foot, and how far the head shuts.
    pub throat: [Vec4; COLOURS],
    /// The eye's, and how far the head is tipped (radians).
    pub eye: [Vec4; COLOURS],
    /// The stalk's arch, how far what it carries follows it, and where a guest
    /// may sit ([`shapes::Stature`]).
    pub make: [Vec4; COLOURS],
    /// The corners of each colour's kind, and the guest's.
    pub corners: [UVec4; ALL_CORNERS],
}

/// [`MaterialExtension`] that drives `flower.wesl`: the blades' bindings
/// ([`super::material::GrassExtension`], 100 to 106), and at 107 the
/// [`FloraUniforms`]. No texture of its own, so it keeps within the WebGL2
/// build's slots as the blades do.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct FlowerExtension {
    #[uniform(100)]
    pub uniforms: GrassUniforms,
    #[texture(101, visibility(vertex), sample_type = "u_int")]
    pub height: Handle<Image>,
    #[texture(102, visibility(vertex), dimension = "2d_array")]
    #[sampler(103, visibility(vertex))]
    pub weights: Handle<Image>,
    #[texture(104, visibility(vertex))]
    #[sampler(105, visibility(vertex))]
    pub cover: Handle<Image>,
    #[texture(106, visibility(vertex), sample_type = "float", filterable = false)]
    pub benders: Handle<Image>,
    #[uniform(107)]
    pub flora: FloraUniforms,
}

impl MaterialExtension for FlowerExtension {
    fn vertex_shader() -> ShaderRef {
        FLOWER_SHADER_PATH.into()
    }

    /// A flower comes and goes at its full height (#2169), which takes the
    /// fragment that leaves pixels out.
    fn fragment_shader() -> ShaderRef {
        crate::fade::SHADER_PATH.into()
    }

    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::fade::specialize_blades(descriptor);
        Ok(())
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// What flowers in a world, at one quality: a kind for each of its flower
/// colours, and how many plants.
#[derive(Clone, Debug, PartialEq)]
pub struct Flora {
    /// Each colour with its kind, in the world's order.
    pub kinds: Vec<(Kind, [f32; 3])>,
    /// How tall each kind stands here (m), before its own variation.
    pub heights: Vec<f32>,
    /// The farthest a corner of any of them lies off its stalk (m), as
    /// modelled.
    pub widest: f32,
    /// How far the plants reach and where their details turn.
    pub field: cfg::FlowerField,
    /// The share of a tile's plants that stand where the drifts are thickest.
    pub thickest: f32,
    /// Where in the drifts' noise the world lies ([`world_place`]).
    pub place: f32,
}

impl Flora {
    /// What flowers in grass `grass` drawn as field `field`; `None` where the
    /// world has no flower colour, or none of its blades flowers.
    pub fn of(grass: &GrassProfile, field: &cfg::Field) -> Option<Self> {
        let colours: Vec<[f32; 3]> = grass.flowers.iter().take(COLOURS).copied().collect();
        if colours.is_empty() || grass.flower_share <= 0.0 {
            return None;
        }
        let kinds: Vec<(Kind, [f32; 3])> = kinds_for(grass.seed, &colours)
            .into_iter()
            .zip(colours)
            .collect();
        let place = world_place(grass.seed);
        let plants = mean_plants(grass.flower_share) * field.flowers.density;
        Some(Self {
            heights: kinds
                .iter()
                .map(|(kind, _)| {
                    let stature = kind.stature();
                    (grass.height * stature.over).max(stature.least)
                })
                .collect(),
            widest: kinds
                .iter()
                .map(|(kind, _)| kind.widest())
                .fold(0.0, f32::max),
            field: field.flowers,
            thickest: (plants / (cfg::FLOWERS_PER_M2 * mean_drift(kinds.len(), place))).min(1.0),
            place,
            kinds,
        })
    }

    /// The block the shader reads.
    fn uniforms(&self) -> FloraUniforms {
        let mut block = FloraUniforms {
            reach: Vec4::new(
                self.field.reach,
                self.field.middle,
                self.field.far,
                self.kinds.len() as f32,
            ),
            field: Vec4::new(self.thickest, 0.0, 0.0, 0.0),
            petal: [Vec4::ZERO; COLOURS],
            throat: [Vec4::ZERO; COLOURS],
            eye: [Vec4::ZERO; COLOURS],
            make: [Vec4::ZERO; COLOURS],
            corners: [UVec4::ZERO; ALL_CORNERS],
        };
        for (i, ((kind, petal), height)) in self.kinds.iter().zip(&self.heights).enumerate() {
            let stature = kind.stature();
            let (throat, eye) = kind.colours(*petal);
            // A red beetle on a red flower is not seen.
            let [r, g, b] = *petal;
            let red = g < 0.35 * r && b < 0.3 * r;
            let (out, over) = stature.perch.filter(|_| !red).unwrap_or((-1.0, 0.0));
            block.petal[i] = Vec3::from_array(*petal).extend(*height);
            block.throat[i] = Vec3::from_array(throat).extend(stature.shuts);
            block.eye[i] = Vec3::from_array(eye).extend(stature.tilt);
            block.make[i] = Vec4::new(stature.arch, stature.follow, out, over);
            block.corners[i * CORNERS..(i + 1) * CORNERS].copy_from_slice(&kind.corners());
        }
        block.corners[COLOURS * CORNERS..].copy_from_slice(&shapes::guest_corners());
        block
    }

    /// How far a plant's corners can lie from where its mesh stands it, up and
    /// to the side (m): its stalk at its tallest (`flower.wesl`'s 0.8 + 0.42,
    /// a tall patch's 1.14) leaning all the way, and its head at its largest
    /// (0.82 + 0.4, [`LARGER`], [`FAR_LARGER`]) beside it, whose petals rise by
    /// under a third of what they spread when they shut.
    fn bounds(&self) -> (f32, f32) {
        let tallest = self.heights.iter().copied().fold(0.0, f32::max) * 1.22 * 1.14;
        let head = self.widest * 1.3 * 1.22 * LARGER * (1.0 + FAR_LARGER);
        (tallest + head, 0.85 * tallest + head)
    }
}

/// How many plants stand on a square metre of a world `share` of whose blades
/// flower, on average over its drifts: nearly as many as its flowering blades
/// while those are few, and never more than [`cfg::MOST_FLOWERS_PER_M2`].
pub fn mean_plants(share: f32) -> f32 {
    let blades = share.clamp(0.0, 1.0) * cfg::BLADES_PER_M2;
    let most = cfg::MOST_FLOWERS_PER_M2;
    most * (1.0 - (-blades * cfg::PLANTS_PER_BLADE / most).exp())
}

/// How far the real flowers reach (m) in grass `grass` drawn as `field`, which
/// the blades read (`grass.shape.z`): 0 where there are none.
pub fn reach(grass: &GrassProfile, field: &cfg::Field) -> f32 {
    if grass.flowers.is_empty() || grass.flower_share <= 0.0 {
        0.0
    } else {
        field.flowers.reach
    }
}

// --- Which kind wears which colour -------------------------------------------

/// The kinds that wear a colour, as one would name it: the first fitting one
/// from a place the world's hash picks. A kind named twice is twice as likely.
fn wearers(colour: [f32; 3]) -> &'static [Kind] {
    use Kind::*;
    let [r, g, b] = colour;
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    if most <= 0.0 || (most - least) < 0.35 * most {
        // White, cream and grey.
        return &[Daisy, Umbel, Daisy, Tulip, Umbel, Ball];
    }
    if b >= r && b >= g {
        // Blue and violet.
        return &[Cornflower, Bellflower, Spire, Bellflower, Ball, Tulip];
    }
    if g > r {
        // Nothing much flowers green.
        return &[Umbel, Ball, Bellflower];
    }
    if b > 0.3 * r {
        // Pink and magenta.
        return &[Ball, Spire, Cornflower, Poppy, Spire, Tulip, Daisy];
    }
    if g > 0.5 * r {
        // Yellow.
        return &[Buttercup, Daisy, Buttercup, Tulip, Spire];
    }
    if g > 0.15 * r {
        // Orange.
        return &[Poppy, Daisy, Tulip, Poppy, Ball];
    }
    // Red.
    &[Poppy, Poppy, Tulip, Poppy, Daisy]
}

/// A kind for each of a world's flower `colours`, by its terrain seed `seed`:
/// no two alike while there are others that wear the colour.
pub fn kinds_for(seed: u64, colours: &[[f32; 3]]) -> Vec<Kind> {
    let mut taken: Vec<Kind> = Vec::new();
    for colour in colours {
        let wearers = wearers(*colour);
        let from = (mixed(seed, *colour) % wearers.len() as u64) as usize;
        let mut round = (0..wearers.len()).map(|k| wearers[(from + k) % wearers.len()]);
        let kind = round
            .find(|kind| !taken.contains(kind))
            .unwrap_or(wearers[from]);
        taken.push(kind);
    }
    taken
}

/// A number for world `seed` and `colour`, the colour as the record holds it
/// on the wire (ten-thousandths), so it is the same before a save and after.
fn mixed(seed: u64, colour: [f32; 3]) -> u64 {
    colour.iter().fold(scramble(seed), |hash, part| {
        scramble(hash ^ (part * 10_000.0).round() as i64 as u64)
    })
}

/// SplitMix64's output function.
fn scramble(x: u64) -> u64 {
    let x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Where in the drifts' noise world `seed` lies: so many of its cells along, a
/// few hundred, which the noise's hash still tells apart.
pub fn world_place(seed: u64) -> f32 {
    (scramble(seed ^ 0xF10E) % 4_096) as f32 * 0.25
}

// --- The drifts ---------------------------------------------------------------

/// `ground_common.wesl`'s `hash21`.
fn hash21(p: Vec2) -> f32 {
    let fract = |v: f32| v - v.floor();
    let q = Vec3::new(p.x, p.y, p.x).map(|v| fract(v * 0.1031));
    let q = q + q.dot(Vec3::new(q.y, q.z, q.x) + 33.33);
    fract((q.x + q.y) * q.z)
}

/// `ground_common.wesl`'s `value_noise`.
fn value_noise(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + Vec2::X);
    let c = hash21(i + Vec2::Y);
    let d = hash21(i + Vec2::ONE);
    let (low, high) = (a + (b - a) * u.x, c + (d - c) * u.x);
    low + (high - low) * u.y
}

/// How high the highest of a world's `count` drifts stands at world `xz`:
/// `grass_common.wesl`'s `flower_drift` before its plants take sides.
fn drift_height(xz: Vec2, count: usize, place: f32) -> f32 {
    let turned = Vec2::new(0.8 * xz.x - 0.6 * xz.y, 0.6 * xz.x + 0.8 * xz.y);
    (0..count)
        .map(|k| {
            let k = k as f32;
            let at = turned + Vec2::new(37.7 * k + place, 91.3 * k - 0.7 * place);
            value_noise(at / cfg::DRIFT_M) * 0.68 + value_noise(at / cfg::DRIFT_FINE_M) * 0.32
        })
        .fold(0.0, f32::max)
}

/// How thickly flowers grow where the highest drift stands `height` high, as a
/// share of the thickest.
fn drift_thickness(height: f32) -> f32 {
    let t = ((height - cfg::DRIFT_FROM) / (cfg::DRIFT_FULL - cfg::DRIFT_FROM)).clamp(0.0, 1.0);
    cfg::DRIFT_THIN + (1.0 - cfg::DRIFT_THIN) * t * t * (3.0 - 2.0 * t)
}

/// How thickly flowers grow at world `xz`, as a share of the thickest, in a
/// world of `count` flower colours lying at `place`.
pub fn drift(xz: Vec2, count: usize, place: f32) -> f32 {
    drift_thickness(drift_height(xz, count, place))
}

/// The mean of [`drift`] over a world: by it a world has as many plants as it
/// asks for however many drifts share its ground.
fn mean_drift(count: usize, place: f32) -> f32 {
    const ACROSS: i32 = 48;
    let sum: f32 = (0..ACROSS * ACROSS)
        .map(|i| {
            let at = IVec2::new(i % ACROSS, i / ACROSS) - ACROSS / 2;
            drift(at.as_vec2() * 4.3, count, place)
        })
        .sum();
    sum / (ACROSS * ACROSS) as f32
}

/// The most [`drift`] reaches in the square `side` metres across from `lo`:
/// looked for every half metre, with what it can rise between two looks.
fn most_drift(lo: Vec2, side: f32, count: usize, place: f32) -> f32 {
    const STEP: f32 = 0.5;
    const BETWEEN: f32 = 0.05;
    let steps = (side / STEP).ceil() as i32;
    let mut most = 0.0f32;
    for j in 0..=steps {
        for i in 0..=steps {
            let at = lo + Vec2::new(i as f32, j as f32) * STEP;
            most = most.max(drift_height(at, count, place));
        }
    }
    drift_thickness(most + BETWEEN)
}

// --- The tiles ----------------------------------------------------------------

/// Plants a tile has a place for.
fn places() -> usize {
    (cfg::FLOWER_TILE_M * cfg::FLOWER_TILE_M * cfg::FLOWERS_PER_M2).round() as usize
}

/// The steps of [`cfg::FLOWER_SHARES`] that hold every plant a tile needs of
/// its own, a share `need` of them; `None` where it needs none.
fn steps_for(need: f32) -> Option<usize> {
    let steps = (need.min(1.0) * cfg::FLOWER_SHARES as f32).ceil() as usize;
    (steps > 0).then_some(steps)
}

/// How much of what its drifts can grow a tile still has to hold where its
/// nearest point is `nearest` metres off, of plants that reach `reach`: all of
/// it until the first of them hand over, then as many as have not, the
/// highest ranks going first (`flower.wesl`'s `stays`).
fn staying(nearest: f32, reach: f32) -> f32 {
    let gone = (nearest / reach - HAND_FROM) / (1.0 - HAND_FROM);
    (1.0 - (gone - (1.0 - STAYS_BY_RANK)) / STAYS_BY_RANK).clamp(0.0, 1.0)
}

/// The mesh of a tile at `detail` holding its plants ranked below `share`,
/// which stand at `roots`. Every plant is its kind's first
/// [`Detail::pieces`] pieces, four corners each, and near by the first has the
/// guest's besides. Each vertex carries where its plant stands in the tile (m)
/// on X and Z of `POSITION`, and in `COLOR` which corner it is, its plant's
/// rank and seed, and the detail.
fn tile_mesh(roots: &[Vec2], detail: Detail, share: f32) -> Mesh {
    let plants = tiles::blades_below(roots.len(), share);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut data: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut piece = |at: Vec2, corner: usize, rank: f32, seed: f32| {
        let first = positions.len() as u32;
        for k in 0..4 {
            positions.push([at.x, 0.0, at.y]);
            data.push([(corner + k) as f32, rank, seed, detail as u32 as f32]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
    };
    for (i, root) in roots.iter().take(plants).enumerate() {
        let at = *root * cfg::FLOWER_TILE_M;
        let rank = (i as f32 + 0.5) / roots.len() as f32;
        let seed = tiles::seed(i);
        for p in 0..detail.pieces() {
            piece(at, 4 * p, rank, seed);
        }
        if i == 0 && detail == Detail::Near {
            for p in 0..GUEST_CORNERS / 4 {
                piece(at, CORNERS + 4 * p, rank, seed);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, data)
    .with_inserted_indices(Indices::U32(indices))
}

/// The detail of a tile whose nearest point lies `nearest` metres off.
fn detail_at(nearest: f32, field: &cfg::FlowerField) -> Detail {
    if nearest < field.middle {
        Detail::Near
    } else if nearest < field.far {
        Detail::Middle
    } else {
        Detail::Far
    }
}

/// A tile of flowers, at `coord` on the grid of [`cfg::FLOWER_TILE_M`], drawing
/// its plants ranked below `share` of [`cfg::FLOWER_SHARES`] at `detail`.
#[derive(Component, Debug)]
pub struct FlowerTile {
    pub coord: IVec2,
    pub detail: Detail,
    pub share: usize,
}

/// The flowers: what grows, the material it is drawn with, the meshes and the
/// tiles standing.
#[derive(Resource, Default)]
pub struct FlowerField {
    material: Option<Handle<FlowerMaterial>>,
    /// What flowers, and the grass and the quality it was read from.
    flora: Option<Flora>,
    read_from: Option<(GrassProfile, cfg::Field)>,
    /// Where a tile's plants stand, in rank order.
    roots: Vec<Vec2>,
    meshes: HashMap<(Detail, usize), (Handle<Mesh>, usize)>,
    tiles: HashMap<IVec2, Entity>,
    /// Each tile's lowest and highest ground, and the most of its plants that
    /// can stand in it ([`GrassField`]'s densities and the drifts).
    heights: HashMap<IVec2, (f32, f32)>,
    needs: HashMap<IVec2, f32>,
    needs_of: Option<super::DensitiesOf>,
}

impl FlowerField {
    /// The vertices a tile at `detail` holding `share` submits.
    pub(super) fn vertices(&self, tile: &FlowerTile) -> usize {
        self.meshes
            .get(&(tile.detail, tile.share))
            .map_or(0, |&(_, vertices)| vertices)
    }
}

/// Keep the flowers' material in step with the blades' ([`GrassField`]): the
/// same ground, wind, weather and bodies, and what the world's grass flowers
/// in. None while there is no grass or nothing of it flowers. Written only when
/// something in it changed, as the blades' is.
pub(super) fn sync_flower_material(
    mut field: ResMut<FlowerField>,
    grass: Res<GrassField>,
    grasses: Res<Assets<GrassMaterial>>,
    mut materials: ResMut<Assets<FlowerMaterial>>,
    detail: crate::detail::Drawn,
) {
    let field = &mut *field;
    let (Some(blades), Some(profile), Some(grown)) = (
        grass
            .material
            .as_ref()
            .and_then(|handle| grasses.get(handle)),
        grass.profile.as_ref(),
        detail.grass().field(),
    ) else {
        field.material = None;
        return;
    };
    let mut anew = false;
    if field
        .read_from
        .as_ref()
        .is_none_or(|(of, at)| of != profile || *at != grown)
    {
        field.read_from = Some((profile.clone(), grown));
        let flora = Flora::of(profile, &grown);
        if flora != field.flora {
            field.flora = flora;
            field.needs.clear();
            anew = true;
        }
    }
    let Some(flora) = field.flora.as_ref() else {
        field.material = None;
        return;
    };
    let from = &blades.extension;
    if let Some(handle) = field.material.as_ref()
        && let Some(current) = materials.get(handle)
    {
        let extension = &current.extension;
        if !anew
            && extension.uniforms == from.uniforms
            && extension.height == from.height
            && extension.weights == from.weights
            && extension.cover == from.cover
            && extension.benders == from.benders
            && current.base.perceptual_roughness == blades.base.perceptual_roughness
        {
            return;
        }
        if let Some(mut material) = materials.get_mut(handle) {
            material.base.perceptual_roughness = blades.base.perceptual_roughness;
            let extension = &mut material.extension;
            extension.uniforms = from.uniforms.clone();
            extension.height = from.height.clone();
            extension.weights = from.weights.clone();
            extension.cover = from.cover.clone();
            extension.benders = from.benders.clone();
            if anew {
                extension.flora = flora.uniforms();
            }
        }
        return;
    }
    field.material = Some(materials.add(FlowerMaterial {
        base: blades.base.clone(),
        extension: FlowerExtension {
            uniforms: from.uniforms.clone(),
            height: from.height.clone(),
            weights: from.weights.clone(),
            cover: from.cover.clone(),
            benders: from.benders.clone(),
            flora: flora.uniforms(),
        },
    }));
}

/// The cameras besides the world camera the flowers are laid for.
type Viewers<'w, 's> =
    Query<'w, 's, &'static GlobalTransform, (With<GrassViewer>, Without<WorldCamera>)>;

/// Lay the flowers' tiles: every stretch of ground within their reach of a
/// camera that can grow one, at the detail its distance needs, holding the
/// fewest plants that hold what the shader can grow in it. Each has its bounds
/// anew when what flowers changes, as an edit of the world's grass may make it
/// taller.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay_flower_tiles(
    mut commands: Commands,
    mut field: ResMut<FlowerField>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut tiles_laid: Query<(&mut FlowerTile, &mut Mesh3d, &mut Aabb)>,
    heightmap: Option<Res<FinishedHeightMap>>,
    ground: Option<Res<GroundCover>>,
    grass: Res<GrassField>,
    camera: Query<&GlobalTransform, With<WorldCamera>>,
    viewers: Viewers,
) {
    let field = &mut *field;
    let (Some(material), Some(flora), Some(heightmap), Some(ground), Ok(camera)) = (
        field.material.clone(),
        field.flora.as_ref(),
        heightmap,
        ground,
        camera.single(),
    ) else {
        clear(&mut commands, field);
        return;
    };
    if heightmap.is_changed() {
        for (_, entity) in field.tiles.drain() {
            commands.entity(entity).try_despawn();
        }
        field.heights.clear();
        field.needs.clear();
    }
    if field.roots.is_empty() {
        field.roots = tiles::roots(places());
    }
    let needs_of = super::DensitiesOf::of(&ground, grass.profile.as_ref());
    if !field.needs_of.as_ref().is_some_and(|of| of.same(&needs_of)) {
        field.needs.clear();
        field.needs_of = Some(needs_of);
    }

    let side = cfg::FLOWER_TILE_M;
    let edge = ground.frame.half;
    let (tallest, lean) = flora.bounds();
    let mut wanted: HashMap<IVec2, (Detail, usize)> = HashMap::new();
    let eyes: Vec<Vec3> = std::iter::once(camera)
        .chain(&viewers)
        .map(GlobalTransform::translation)
        .collect();
    let span = (flora.field.reach / side).ceil() as i32 + 1;
    for eye in &eyes {
        let centre = (Vec2::new(eye.x, eye.z) / side).floor().as_ivec2();
        for dz in -span..=span {
            for dx in -span..=span {
                let coord = centre + IVec2::new(dx, dz);
                if wanted.contains_key(&coord) {
                    continue;
                }
                let lo = coord.as_vec2() * side;
                if lo.max_element() >= edge || lo.min_element() + side <= -edge {
                    continue;
                }
                let heights = *field
                    .heights
                    .entry(coord)
                    .or_insert_with(|| tiles::heights_in(&heightmap.0, lo, side));
                let nearest = eyes
                    .iter()
                    .map(|&eye| tiles::nearest_in(eye, lo, side, heights.1))
                    .fold(f32::INFINITY, f32::min);
                if nearest >= flora.field.reach {
                    continue;
                }
                let need = *field.needs.entry(coord).or_insert_with(|| {
                    super::density_in(&ground, grass.profile.as_ref(), lo, side)
                        * flora.thickest
                        * most_drift(lo, side, flora.kinds.len(), flora.place)
                });
                // The thickest a drift can be in all, less what has handed over
                // there.
                let left = need.min(flora.thickest * staying(nearest, flora.field.reach));
                if let Some(share) = steps_for(left) {
                    wanted.insert(coord, (detail_at(nearest, &flora.field), share));
                }
            }
        }
    }

    field.tiles.retain(|coord, entity| {
        let keep = wanted.contains_key(coord);
        if !keep {
            commands.entity(*entity).try_despawn();
        }
        keep
    });
    for (coord, (detail, share)) in wanted {
        let mesh = field
            .meshes
            .entry((detail, share))
            .or_insert_with(|| {
                let mesh = tile_mesh(
                    &field.roots,
                    detail,
                    share as f32 / cfg::FLOWER_SHARES as f32,
                );
                let vertices = mesh.count_vertices();
                (meshes.add(mesh), vertices)
            })
            .0
            .clone();
        let heights = field.heights[&coord];
        let bounds = Aabb::from_min_max(
            Vec3::new(-lean, heights.0 - 0.1, -lean),
            Vec3::new(side + lean, heights.1 + tallest, side + lean),
        );
        if let Some(&entity) = field.tiles.get(&coord) {
            if let Ok((mut tile, mut drawn, mut laid)) = tiles_laid.get_mut(entity) {
                if (tile.detail, tile.share) != (detail, share) {
                    tile.detail = detail;
                    tile.share = share;
                    drawn.0 = mesh;
                }
                laid.set_if_neq(bounds);
            }
            continue;
        }
        let corner = Transform::from_xyz(coord.x as f32 * side, 0.0, coord.y as f32 * side);
        // Its `GlobalTransform` and no shadow, as a blades' tile.
        let entity = commands
            .spawn((
                Name::new("Flower tile"),
                FlowerTile {
                    coord,
                    detail,
                    share,
                },
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                corner,
                GlobalTransform::from(corner),
                Visibility::Inherited,
                bounds,
                NoAutoAabb,
                NotShadowCaster,
            ))
            .id();
        field.tiles.insert(coord, entity);
    }
}

/// Take every tile down, and forget the ground under them.
fn clear(commands: &mut Commands, field: &mut FlowerField) {
    for (_, entity) in field.tiles.drain() {
        commands.entity(entity).try_despawn();
    }
    field.heights.clear();
    field.needs.clear();
    field.needs_of = None;
}

#[cfg(test)]
mod tests;
