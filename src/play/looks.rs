//! The play pieces' default looks (#1988), drawn by the world builder's
//! dispatch for every piece that runs.
//!
//! **A zone's frame** is drawn round its whole volume, which stands on the
//! node's origin, and stands on posts: no part of it lies along the zone's
//! foot, where on sloping ground a bar or a hoop would cut into the slope
//! (the first renders showed the cut). For a box, every role is an arch at
//! local `z = 0` - two posts at the ±X edges and a beam across the top - an
//! amber one for a gate, a green beam for a start, a chequered black-and-
//! white beam for a finish. A cylinder is a hoop at its top on four thin
//! posts, in its role's colour. `look: none`, or a look this build does not
//! know, draws no frame; the node's own children draw either way. Bars
//! thicken gently with the zone, from [`MIN_BAR_M`] to [`MAX_BAR_M`].
//! Each part carries its built paint ([`FramePaint`]), so a run can dim a
//! passed gate and light the next for the visitor running it
//! ([`super::shade`], with [`Paint::shaded_material`]'s variants), and put
//! the built material back when the run ends.
//!
//! **A token**, about 0.7 m tall, floats with its centre [`TOKEN_HOVER_M`]
//! above the node's origin (a piece set on the ground floats at a walker's
//! chest, where a car's body reaches it too): a coin is
//! an upright gold metallic disc, a seed a glowing green-gold ellipsoid, a
//! gem a faceted cyan octahedron. The piece's `tint` multiplies its colours
//! (white leaves them as they are). It turns slowly about Y and bobs a
//! little ([`TokenMotion`]), its phase drawn from where it stands in the
//! record so a field of tokens does not move in lockstep; the motion is on
//! the token's mesh child alone, so the pickup sphere, centred where the
//! token floats ([`token_centre`]), stays put.
//!
//! Cheap and plain on purpose: no textures, no colliders (detection is
//! geometric, [`super::geometry`]), and meshes and materials shared through
//! [`LookAssets`] - a unit cube scaled per bar, one mesh per token, one
//! material per colour. Plain `StandardMaterial`s, which take no weather
//! (#1686), as a sign's panel and a portal's glow take none: their colours
//! are signals - a start's green, a gate's amber, a token's gold - that rain
//! or snow must not change. Like a primitive's render children, a look's
//! entities carry no `RoomEntity` of their own: the piece's node carries it,
//! and despawning the node takes them.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use crate::pds::{CollectibleParams, CollectibleToken, ZoneParams, ZoneRole, ZoneShape};
use crate::world_builder::compile::SpawnCtx;
use crate::world_builder::{PlacementUnit, RoomEntity};

use super::geometry::ZoneVolume;
use super::{PlayPiece, PlayZone};

/// The thinnest a frame's bar is drawn (m): a small doorway's frame.
pub const MIN_BAR_M: f32 = 0.15;
/// The thickest (m): a 50 m finish line's.
pub const MAX_BAR_M: f32 = 0.6;
/// A bar's thickness as a share of the zone's mean width and height.
const BAR_SHARE: f32 = 0.05;

/// A token's height (m).
pub const TOKEN_HEIGHT_M: f32 = 0.7;
/// How far above its node's origin a token's centre floats: a piece set on
/// the ground floats at a walker's chest, where a car's body reaches it too.
pub const TOKEN_HOVER_M: f32 = 1.0;
/// How fast a token turns (rad/s).
const TOKEN_SPIN_RAD_S: f32 = 1.2;
/// How far a token bobs above and below its centre (m), and how fast (rad/s).
const TOKEN_BOB_M: f32 = 0.08;
const TOKEN_BOB_RAD_S: f32 = 1.7;

/// The most token materials kept: one per token kind and tint, so a world
/// of differently tinted tokens edited for a long session cannot grow the
/// map without bound. Past it the map is cleared; the materials in use stay
/// alive in the entities that draw them.
const MAX_TOKEN_MATERIALS: usize = 256;

/// The colours a frame is painted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Paint {
    /// A start's beam, a start cylinder.
    Start,
    /// A gate.
    Gate,
    /// An arch's posts.
    Post,
    /// A finish cylinder's hoops.
    FinishLight,
    /// A finish cylinder's posts.
    FinishDark,
    /// A finish arch's beam: white under the chequered mesh's vertex
    /// colours.
    Chequer,
}

impl Paint {
    fn material(self) -> StandardMaterial {
        let (colour, emissive) = match self {
            Paint::Start => (Color::srgb(0.18, 0.72, 0.3), 0.0),
            Paint::Gate => (Color::srgb(1.0, 0.6, 0.08), 0.0),
            Paint::Post => (Color::srgb(0.86, 0.86, 0.83), 0.0),
            Paint::FinishLight => (Color::srgb(0.95, 0.95, 0.95), 0.0),
            Paint::FinishDark => (Color::srgb(0.06, 0.06, 0.06), 0.0),
            Paint::Chequer => (Color::WHITE, 0.0),
        };
        StandardMaterial {
            base_color: colour,
            emissive: LinearRgba::from(colour) * emissive,
            perceptual_roughness: 0.6,
            ..default()
        }
    }
}

impl Paint {
    /// The paint's material in `shade`: as built, dimmed (a gate already
    /// passed), or glowing (the gate or finish to make for). Plain like the
    /// built one and without weather (#1686): a passed gate's dimness and a
    /// next gate's glow are signals too.
    ///
    /// - **Dim**: the colour drained two thirds of the way to its own grey
    ///   and darkened to [`DIM_LEVEL`] of it, matte, with no glow; lit by
    ///   the scene like any other surface.
    /// - **Glow**: the colour as built, lit from within - a start's green
    ///   or a gate's amber in its own colour at [`GLOW_COLOURED`], the
    ///   neutral paints (posts, a finish's hoops, its chequered beam) in a
    ///   warm gold, [`GLOW_GOLD`], at [`GLOW_NEUTRAL`].
    pub fn shaded_material(self, shade: super::shade::Shade) -> StandardMaterial {
        use super::shade::Shade;
        let built = self.material();
        match shade {
            Shade::AsBuilt => built,
            Shade::Dim => {
                let c = built.base_color.to_srgba();
                let grey = (c.red + c.green + c.blue) / 3.0;
                let drain = |v: f32| (v + (grey - v) * DIM_DRAIN) * DIM_LEVEL;
                StandardMaterial {
                    base_color: Color::srgb(drain(c.red), drain(c.green), drain(c.blue)),
                    emissive: LinearRgba::BLACK,
                    perceptual_roughness: 0.9,
                    ..default()
                }
            }
            Shade::Glow => {
                let (glow, strength) = match self {
                    Paint::Start | Paint::Gate => (built.base_color, GLOW_COLOURED),
                    _ => (GLOW_GOLD, GLOW_NEUTRAL),
                };
                StandardMaterial {
                    emissive: LinearRgba::from(glow) * strength,
                    ..built
                }
            }
        }
    }
}

/// How far a dimmed paint is drained toward its own grey (0 to 1).
pub const DIM_DRAIN: f32 = 0.65;
/// How bright a dimmed paint is, as a share of the drained colour.
pub const DIM_LEVEL: f32 = 0.45;
/// How strongly a coloured paint (a start's green, a gate's amber) glows in
/// its own colour, as an emissive multiple of it.
pub const GLOW_COLOURED: f32 = 4.0;
/// The warm gold the neutral paints glow in.
pub const GLOW_GOLD: Color = Color::srgb(1.0, 0.82, 0.4);
/// How strongly the neutral paints glow in [`GLOW_GOLD`].
pub const GLOW_NEUTRAL: f32 = 2.0;

/// A frame part's paint as built, which the glow and dim
/// ([`super::shade`]) re-paint from. On every part entity of a zone's frame,
/// a direct child of the zone's node.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePaint(pub Paint);

/// Which shared mesh a frame part draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    /// The unit cube, scaled to the bar.
    Cube,
    /// A hoop of major radius 1 whose tube is this share of it, scaled to
    /// the cylinder's radius.
    Hoop(f32),
    /// A chequered beam of this many columns over two rows, in a unit box
    /// per cell, scaled to the beam.
    Chequer(u32),
}

/// One part of a zone's frame, in the node's own frame.
#[derive(Clone, Debug, PartialEq)]
pub struct FramePart {
    pub paint: Paint,
    pub piece: Piece,
    pub transform: Transform,
}

/// How thick a frame's bars are for a zone of `size`.
pub fn bar_thickness(size: Vec3) -> f32 {
    (BAR_SHARE * (size.x + size.y) * 0.5).clamp(MIN_BAR_M, MAX_BAR_M)
}

/// The parts of the default frame of a zone of `role`, `shape` and `size`,
/// round its whole volume. A pure function of the three, so what a frame is
/// made of is tested without a world.
pub fn frame_parts(role: ZoneRole, shape: ZoneShape, size: Vec3) -> Vec<FramePart> {
    let mut parts = frame_parts_centred(role, shape, size);
    // Laid out round the volume's centre, then stood on the origin as the
    // volume is (`ZoneVolume`): the foot bar or hoop on the ground.
    for part in &mut parts {
        part.transform.translation.y += size.y * 0.5;
    }
    parts
}

/// [`frame_parts`] round the volume's centre.
fn frame_parts_centred(role: ZoneRole, shape: ZoneShape, size: Vec3) -> Vec<FramePart> {
    let bar = bar_thickness(size);
    let (half_w, half_h) = (size.x * 0.5, size.y * 0.5);
    let cube = |paint, at: Vec3, scale: Vec3| FramePart {
        paint,
        piece: Piece::Cube,
        transform: Transform::from_translation(at).with_scale(scale),
    };
    match shape {
        ZoneShape::Cylinder => {
            let radius = half_w;
            let (hoop, post) = match role {
                ZoneRole::Start => (Paint::Start, Paint::Start),
                ZoneRole::Finish => (Paint::FinishLight, Paint::FinishDark),
                _ => (Paint::Gate, Paint::Gate),
            };
            // The tube's share of a unit hoop, on a 1/256 grid so a few
            // shared meshes serve every cylinder.
            let share = ((bar * 0.5 / radius.max(1e-3)).min(0.5) * 256.0)
                .round()
                .max(1.0)
                / 256.0;
            // The top hoop alone: one at the foot would lie along the
            // ground and cut into a slope.
            let mut parts = vec![FramePart {
                paint: hoop,
                piece: Piece::Hoop(share),
                transform: Transform::from_xyz(0.0, half_h, 0.0).with_scale(Vec3::splat(radius)),
            }];
            let post_bar = bar * 0.6;
            parts.extend((0..4).map(|i| {
                let angle = i as f32 * FRAC_PI_2;
                cube(
                    post,
                    Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin()),
                    Vec3::new(post_bar, size.y, post_bar),
                )
            }));
            parts
        }
        _ => {
            let posts = |paint| {
                [-half_w, half_w]
                    .map(|x| cube(paint, Vec3::new(x, 0.0, 0.0), Vec3::new(bar, size.y, bar)))
            };
            match role {
                ZoneRole::Start | ZoneRole::Finish => {
                    let beam_h = bar * 2.0;
                    let length = size.x + bar;
                    let mut parts = posts(Paint::Post).to_vec();
                    let at = Vec3::new(0.0, half_h, 0.0);
                    if role == ZoneRole::Start {
                        parts.push(cube(Paint::Start, at, Vec3::new(length, beam_h, bar)));
                    } else {
                        // Square checks, two rows over the beam's height.
                        let columns = ((length / (beam_h * 0.5)).round() as u32).clamp(2, 40);
                        parts.push(FramePart {
                            paint: Paint::Chequer,
                            piece: Piece::Chequer(columns),
                            transform: Transform::from_translation(at).with_scale(Vec3::new(
                                length / columns as f32,
                                beam_h * 0.5,
                                bar,
                            )),
                        });
                    }
                    parts
                }
                _ => {
                    // Posts and a top bar, no foot bar: one along the ground
                    // would cut into a slope.
                    let mut parts = posts(Paint::Gate).to_vec();
                    parts.push(cube(
                        Paint::Gate,
                        Vec3::new(0.0, half_h, 0.0),
                        Vec3::new(size.x + bar, bar, bar),
                    ));
                    parts
                }
            }
        }
    }
}

/// The shared meshes and materials the looks are drawn with, made on first
/// use. App-lifetime, like the particles' quad mesh: what it holds is fixed
/// content, the same for every world and every session, so a logout has
/// nothing of a session's to drop from it.
#[derive(Resource, Default)]
pub struct LookAssets {
    cube: Option<Handle<Mesh>>,
    coin: Option<Handle<Mesh>>,
    seed: Option<Handle<Mesh>>,
    gem: Option<Handle<Mesh>>,
    /// By the tube's share on its 1/256 grid.
    hoops: HashMap<u32, Handle<Mesh>>,
    /// By column count (2 to 40).
    chequers: HashMap<u32, Handle<Mesh>>,
    paints: HashMap<Paint, Handle<StandardMaterial>>,
    /// The dimmed and glowing variants of each paint, made on first use
    /// (at most two per paint).
    shaded: HashMap<(Paint, super::shade::Shade), Handle<StandardMaterial>>,
    /// By token and its tint on the wire's grid.
    tokens: HashMap<(CollectibleToken, [i32; 3]), Handle<StandardMaterial>>,
}

impl LookAssets {
    fn mesh(&mut self, piece: Piece, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        match piece {
            Piece::Cube => self
                .cube
                .get_or_insert_with(|| meshes.add(Cuboid::new(1.0, 1.0, 1.0)))
                .clone(),
            Piece::Hoop(share) => self
                .hoops
                .entry((share * 256.0).round() as u32)
                .or_insert_with(|| {
                    meshes.add(
                        Torus {
                            minor_radius: share,
                            major_radius: 1.0,
                        }
                        .mesh()
                        .minor_resolution(10)
                        .major_resolution(40),
                    )
                })
                .clone(),
            Piece::Chequer(columns) => self
                .chequers
                .entry(columns)
                .or_insert_with(|| meshes.add(chequer_mesh(columns)))
                .clone(),
        }
    }

    fn paint(
        &mut self,
        paint: Paint,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        self.paints
            .entry(paint)
            .or_insert_with(|| materials.add(paint.material()))
            .clone()
    }

    /// The material `paint` is drawn in under `shade`: the shared built
    /// one for [`Shade::AsBuilt`](super::shade::Shade::AsBuilt), else its
    /// shared variant.
    pub(crate) fn shaded(
        &mut self,
        paint: Paint,
        shade: super::shade::Shade,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        if shade == super::shade::Shade::AsBuilt {
            return self.paint(paint, materials);
        }
        self.shaded
            .entry((paint, shade))
            .or_insert_with(|| materials.add(paint.shaded_material(shade)))
            .clone()
    }

    fn token_mesh(&mut self, token: CollectibleToken, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        let half = TOKEN_HEIGHT_M * 0.5;
        let slot = match token {
            CollectibleToken::Seed => &mut self.seed,
            CollectibleToken::Gem => &mut self.gem,
            _ => &mut self.coin,
        };
        slot.get_or_insert_with(|| {
            meshes.add(match token {
                // A unit sphere, drawn as an ellipsoid by the child's scale.
                CollectibleToken::Seed => Sphere::new(1.0)
                    .mesh()
                    .ico(3)
                    .unwrap_or_else(|_| Sphere::new(1.0).into()),
                CollectibleToken::Gem => octahedron(half * 0.7, half),
                // A disc as tall as a token, its faces to ±Z: upright.
                _ => Mesh::from(Cylinder::new(half, 0.08))
                    .rotated_by(Quat::from_rotation_x(FRAC_PI_2)),
            })
        })
        .clone()
    }

    fn token_material(
        &mut self,
        params: &CollectibleParams,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let key = (params.token, params.tint.wire());
        if !self.tokens.contains_key(&key) && self.tokens.len() >= MAX_TOKEN_MATERIALS {
            self.tokens.clear();
        }
        self.tokens
            .entry(key)
            .or_insert_with(|| materials.add(token_material(params)))
            .clone()
    }
}

/// A token's material: its kind's colours times its tint.
fn token_material(params: &CollectibleParams) -> StandardMaterial {
    let [r, g, b] = params.tint.0.map(|c| c.clamp(0.0, 1.0));
    let tinted = |base: [f32; 3]| Color::srgb(base[0] * r, base[1] * g, base[2] * b);
    match params.token {
        CollectibleToken::Seed => {
            let colour = tinted([0.72, 0.9, 0.22]);
            StandardMaterial {
                base_color: colour,
                emissive: LinearRgba::from(colour) * 2.5,
                perceptual_roughness: 0.5,
                ..default()
            }
        }
        CollectibleToken::Gem => {
            let colour = tinted([0.22, 0.86, 1.0]);
            StandardMaterial {
                base_color: colour,
                emissive: LinearRgba::from(colour) * 0.3,
                metallic: 0.2,
                perceptual_roughness: 0.12,
                reflectance: 0.8,
                ..default()
            }
        }
        // Not wholly metallic, and lit a little from within: a fully
        // metallic disc shows only what it reflects, and with little sky to
        // reflect it reads olive, not gold (the render of 2026-12-03).
        _ => {
            let colour = tinted([1.0, 0.77, 0.28]);
            StandardMaterial {
                base_color: colour,
                emissive: LinearRgba::from(colour) * 0.25,
                metallic: 0.6,
                perceptual_roughness: 0.35,
                ..default()
            }
        }
    }
}

/// A beam of `columns` by two unit cells, centred on the origin, chequered
/// black and white in vertex colours.
fn chequer_mesh(columns: u32) -> Mesh {
    let mut beam: Option<Mesh> = None;
    for column in 0..columns {
        for row in 0..2u32 {
            let white = (column + row) % 2 == 0;
            let colour = if white {
                [0.95, 0.95, 0.95, 1.0]
            } else {
                [0.04, 0.04, 0.04, 1.0]
            };
            let mut cell = Mesh::from(Cuboid::new(1.0, 1.0, 1.0)).translated_by(Vec3::new(
                column as f32 + 0.5 - columns as f32 * 0.5,
                row as f32 + 0.5 - 1.0,
                0.0,
            ));
            let count = cell.count_vertices();
            cell.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![colour; count]);
            match beam.as_mut() {
                // Every cell is a cuboid with the same attributes.
                Some(beam) => beam.merge(&cell).expect("cells share their attributes"),
                None => beam = Some(cell),
            }
        }
    }
    beam.unwrap_or_else(|| Cuboid::new(1.0, 1.0, 1.0).into())
}

/// A faceted octahedron, `width` from its axis to each equatorial point and
/// `half_height` from its middle to each tip, with flat-shaded faces.
fn octahedron(width: f32, half_height: f32) -> Mesh {
    let top = Vec3::Y * half_height;
    let bottom = -top;
    let ring = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z].map(|v| v * width);
    let mut positions = Vec::with_capacity(24);
    for i in 0..4 {
        let (a, b) = (ring[i], ring[(i + 1) % 4]);
        // Counter-clockwise seen from outside.
        positions.extend([top, b, a]);
        positions.extend([bottom, a, b]);
    }
    let count = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        positions.iter().map(|p| p.to_array()).collect::<Vec<_>>(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; count])
    .with_computed_flat_normals()
}

/// Where a piece's token floats, in the world: [`TOKEN_HOVER_M`] above its
/// node's origin, along the node's own up (a piece placed on its side
/// floats sideways, as its token is drawn). The pickup sphere's centre.
pub fn token_centre(world_from_node: &GlobalTransform) -> Vec3 {
    world_from_node.transform_point(Vec3::Y * TOKEN_HOVER_M)
}

/// A token's visual motion: a turn about Y and a bob, on the token's mesh
/// child, from `phase`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TokenMotion {
    pub phase: f32,
}

/// The phase a token at `path` in placement `index` turns and bobs with: a
/// hash of where it stands in the record, so neighbours differ and every
/// client agrees.
fn token_phase(index: usize, path: &[usize]) -> f32 {
    let mut hash = (index as u32).wrapping_mul(0x9E37_79B1) ^ 0x85EB_CA6B;
    for &i in path {
        hash = (hash ^ i as u32).wrapping_mul(0x01000193).rotate_left(13);
    }
    (hash % 10_000) as f32 / 10_000.0 * TAU
}

/// Turn and bob every token (see [`TokenMotion`]).
pub(crate) fn move_tokens(time: Res<Time>, mut tokens: Query<(&TokenMotion, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (motion, mut transform) in &mut tokens {
        transform.rotation = Quat::from_rotation_y(now * TOKEN_SPIN_RAD_S + motion.phase);
        transform.translation.y =
            TOKEN_HOVER_M + TOKEN_BOB_M * (now * TOKEN_BOB_RAD_S + motion.phase).sin();
    }
}

/// Register the looks' shared assets and the tokens' motion: in the game's
/// world builder and in the render tool's, which draw them alike.
pub(crate) fn register(app: &mut App) {
    app.init_resource::<LookAssets>()
        .add_systems(Update, move_tokens);
}

/// The node entity every play piece spawns as: its pose, `Visibility` for
/// its children, and in a room the unit markers, as a primitive has them.
fn spawn_node(ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>, transform: Transform) -> Entity {
    let mut node = ctx.commands.spawn((transform, Visibility::default()));
    if !ctx.avatar_mode {
        node.insert((RoomEntity, PlacementUnit(ctx.placement_index)));
    }
    node.id()
}

/// Whether the piece at `path` of the placement being built runs: never in
/// an avatar's or an instance set's tree, and in a room as the compile's
/// roster says.
fn runs(ctx: &SpawnCtx<'_, '_, '_, '_, '_>, path: &[usize]) -> bool {
    !ctx.avatar_mode
        && ctx
            .play_roster
            .is_some_and(|roster| roster.is_active(ctx.placement_index, path))
}

/// Spawn a zone's node: a running zone carries its [`PlayZone`] marker and,
/// unless its look says otherwise, its frame; an inert one is the bare node
/// its children hang from. Every zone node of a room, running or not,
/// carries its [`ZoneOutline`](super::outline::ZoneOutline) for the World
/// Editor.
pub(crate) fn spawn_zone(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    params: &ZoneParams,
    path: &[usize],
    transform: Transform,
) -> Entity {
    let node = spawn_node(ctx, transform);
    let size = Vec3::from_array(params.size.0);
    let running = runs(ctx, path);
    // Every zone of a room, running or not, is drawn as a volume while the
    // World Editor is open (#1990): an inert zone draws no frame, and would
    // otherwise be nowhere to be seen.
    if !ctx.avatar_mode {
        ctx.commands
            .entity(node)
            .insert(super::outline::ZoneOutline {
                volume: ZoneVolume {
                    shape: params.shape,
                    size,
                },
                role: params.role,
                order: params.order,
                runs: running,
            });
    }
    if !running {
        return node;
    }
    ctx.commands.entity(node).insert(PlayZone {
        course: params.course.clone(),
        role: params.role,
        order: params.order,
        vehicles: params.vehicles,
        volume: ZoneVolume {
            shape: params.shape,
            size,
        },
    });
    let Some(looks) = ctx.play_looks.as_deref_mut() else {
        return node;
    };
    if !params.look.draws_frame() {
        return node;
    }
    let parts: Vec<Entity> = frame_parts(params.role, params.shape, size)
        .into_iter()
        .map(|part| {
            let mesh = looks.mesh(part.piece, ctx.meshes);
            let material = looks.paint(part.paint, ctx.std_materials);
            ctx.commands
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    part.transform,
                    FramePaint(part.paint),
                ))
                .id()
        })
        .collect();
    ctx.commands.entity(node).add_children(&parts);
    node
}

/// Spawn a collectible's node: a running piece carries its [`PlayPiece`]
/// marker and its token; an inert one is the bare node.
pub(crate) fn spawn_collectible(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    params: &CollectibleParams,
    path: &[usize],
    transform: Transform,
) -> Entity {
    let node = spawn_node(ctx, transform);
    if !runs(ctx, path) {
        return node;
    }
    ctx.commands.entity(node).insert(PlayPiece {
        hunt: params.hunt.clone(),
    });
    let Some(looks) = ctx.play_looks.as_deref_mut() else {
        return node;
    };
    let mesh = looks.token_mesh(params.token, ctx.meshes);
    let material = looks.token_material(params, ctx.std_materials);
    let scale = match params.token {
        CollectibleToken::Seed => Vec3::new(0.24, TOKEN_HEIGHT_M * 0.5, 0.24),
        _ => Vec3::ONE,
    };
    let token = ctx
        .commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(Vec3::Y * TOKEN_HOVER_M).with_scale(scale),
            TokenMotion {
                phase: token_phase(ctx.placement_index, path),
            },
        ))
        .id();
    ctx.commands.entity(node).add_child(token);
    node
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every frame is drawn round the zone's whole volume, which stands on
    /// its origin: its parts reach its ±X edges, its foot and its top, and
    /// nothing hangs below its foot but half a bar.
    #[test]
    fn a_frame_encloses_its_zone() {
        let size = Vec3::new(6.0, 4.0, 2.0);
        for role in [ZoneRole::Start, ZoneRole::Gate, ZoneRole::Finish] {
            for shape in [ZoneShape::Box, ZoneShape::Cylinder] {
                let parts = frame_parts(role, shape, size);
                let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
                for part in &parts {
                    let half = match part.piece {
                        Piece::Cube => part.transform.scale * 0.5,
                        Piece::Chequer(columns) => {
                            part.transform.scale * Vec3::new(columns as f32 * 0.5, 1.0, 0.5)
                        }
                        Piece::Hoop(_) => {
                            Vec3::new(part.transform.scale.x, 0.0, part.transform.scale.z)
                        }
                    };
                    lo = lo.min(part.transform.translation - half);
                    hi = hi.max(part.transform.translation + half);
                }
                let tolerance = 1e-4;
                assert!(
                    lo.x <= -size.x * 0.5 + tolerance && hi.x >= size.x * 0.5 - tolerance,
                    "{role:?} {shape:?}: {lo} {hi}"
                );
                assert!(
                    lo.y <= tolerance || role != ZoneRole::Gate,
                    "{role:?} {shape:?}: {lo}"
                );
                assert!(
                    lo.y >= -bar_thickness(size) * 0.5 - tolerance,
                    "{role:?} {shape:?}: nothing hangs below the foot: {lo}"
                );
                assert!(hi.y >= size.y - tolerance, "{role:?} {shape:?}: {hi}");
            }
        }
    }

    #[test]
    fn a_box_gate_is_an_amber_arch_and_a_start_has_a_beam() {
        let size = Vec3::new(6.0, 4.0, 2.0);
        let gate = frame_parts(ZoneRole::Gate, ZoneShape::Box, size);
        assert_eq!(gate.len(), 3, "two posts and a top bar");
        assert!(
            gate.iter()
                .all(|p| p.paint == Paint::Gate && p.transform.translation.z == 0.0)
        );
        let start = frame_parts(ZoneRole::Start, ZoneShape::Box, size);
        assert_eq!(
            start.iter().map(|p| p.paint).collect::<Vec<_>>(),
            vec![Paint::Post, Paint::Post, Paint::Start]
        );
        let finish = frame_parts(ZoneRole::Finish, ZoneShape::Box, size);
        assert!(matches!(finish[2].piece, Piece::Chequer(n) if n >= 2));
        let hoops = frame_parts(ZoneRole::Gate, ZoneShape::Cylinder, size);
        assert_eq!(
            hoops
                .iter()
                .filter(|p| matches!(p.piece, Piece::Hoop(_)))
                .count(),
            1,
            "the top hoop alone"
        );
    }

    /// No frame lays a bar or a hoop along its zone's foot, where sloping
    /// ground would cut it: every part that is not a post sits at the top.
    #[test]
    fn no_frame_lies_along_its_foot() {
        let size = Vec3::new(6.0, 4.0, 2.0);
        for role in [ZoneRole::Start, ZoneRole::Gate, ZoneRole::Finish] {
            for shape in [ZoneShape::Box, ZoneShape::Cylinder] {
                for part in frame_parts(role, shape, size) {
                    let upright = part.transform.scale.y >= size.y - 1e-4;
                    assert!(
                        upright || part.transform.translation.y >= size.y - 1e-4,
                        "{role:?} {shape:?}: a part at y {}",
                        part.transform.translation.y
                    );
                }
            }
        }
    }

    #[test]
    fn bars_thicken_gently_and_within_bounds() {
        assert_eq!(bar_thickness(Vec3::splat(0.25)), MIN_BAR_M);
        assert_eq!(bar_thickness(Vec3::splat(50.0)), MAX_BAR_M);
        let default = bar_thickness(Vec3::from_array(crate::pds::play::DEFAULT_ZONE_SIZE));
        assert!((MIN_BAR_M..MAX_BAR_M).contains(&default), "{default}");
    }

    #[test]
    fn neighbouring_tokens_turn_out_of_step() {
        let phases: Vec<f32> = (0..8).map(|i| token_phase(i, &[])).collect();
        for (i, a) in phases.iter().enumerate() {
            assert!((0.0..TAU).contains(a));
            for b in &phases[i + 1..] {
                assert!((a - b).abs() > 1e-3, "{phases:?}");
            }
        }
        assert_ne!(token_phase(3, &[0]), token_phase(3, &[1]));
    }

    #[test]
    fn the_shared_meshes_build() {
        let beam = chequer_mesh(6);
        assert_eq!(beam.count_vertices(), 6 * 2 * 24);
        assert!(beam.attribute(Mesh::ATTRIBUTE_COLOR).is_some());
        let gem = octahedron(0.25, 0.35);
        assert_eq!(gem.count_vertices(), 24);
        assert!(gem.attribute(Mesh::ATTRIBUTE_NORMAL).is_some());
    }
}
