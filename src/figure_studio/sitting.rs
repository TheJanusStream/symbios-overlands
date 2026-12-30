//! One figure in the studio: stood up a piece at a time, dressed, measured, lit and looked at.

use bevy::app::Propagate;
use bevy::camera::RenderTarget;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy_symbios_avatar::{AvatarBody as BuiltBody, AvatarJoints, AvatarPose, spawn_avatar};
use symbios_avatar::{Avatar, Socket};

use super::framing::{self, Aim, View};
use super::{FIGURE_LAYER, Look};
use crate::pds::avatar::{ResolvedAttachment, RiggedKind};
use crate::pds::{AvatarRecord, Generator};
use crate::player::attachments::{HatLine, dressed_by, ensure_joint_visibility, placements};
use crate::player::visuals::{
    AvatarSpawnDeps, rigged_root_offset, rigged_root_transform, spawn_visual_tree, standing_box,
    standing_pose,
};
use crate::weathered::WeatheredMaterial;
use crate::world_builder::instances::{forget_template, strip_for_distance};

/// Behind every figure: the drawing tool's own sheet colour, calm under light and dark clothes alike, and the same under
/// both of the interface's themes, which a picture knows nothing of.
const BACKDROP: Color = Color::srgb(0.525, 0.553, 0.698);

/// How long one frame goes on standing a craft up, in milliseconds: what is spawned is then put in its place, which takes
/// about as long again.
const A_FRAME_MS: f32 = 4.0;
/// The most nodes of a craft spawned as one piece.
const A_PIECE: usize = 24;

/// The light of the studio, in lux where the figure stands: from over the camera's left shoulder, from the right to soften
/// it, and from behind to draw the edge of dark hair.
const LAMPS: [(Vec3, f32); 3] = [
    (Vec3::new(-0.62, 0.72, 0.85), 5_200.0),
    (Vec3::new(0.95, 0.15, 0.75), 1_400.0),
    (Vec3::new(0.55, 0.9, -1.0), 3_000.0),
];
const AMBIENT: f32 = 480.0;

/// What it takes to put anything on the stage.
#[derive(SystemParam)]
pub(super) struct Kit<'w, 's> {
    pub commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    bindposes: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    deps: AvatarSpawnDeps<'w, 's>,
    /// The soft shade under a figure, made with the first.
    shade: Local<'s, Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
}

impl Kit<'_, '_> {
    fn tree(&mut self, under: Entity, tree: &Generator) {
        spawn_visual_tree(
            &mut self.commands,
            under,
            tree,
            &mut self.meshes,
            &mut self.materials,
            &mut self.images,
            &mut self.deps,
            false,
            // A lamp of the figure's would light the world as well.
            None,
        );
    }

    /// A texture a camera draws into and the interface shows. The card keeps the only copy.
    fn target(&mut self, (width, height): (u32, u32)) -> Handle<Image> {
        let mut image = Image::new_fill(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &BACKDROP.to_srgba().to_u8_array(),
            TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.usage = TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::COPY_SRC
            | TextureUsages::TEXTURE_BINDING;
        self.images.add(image)
    }

    fn shade(&mut self) -> (Handle<Mesh>, Handle<StandardMaterial>) {
        const EDGE: u32 = 64;
        let (meshes, materials, images) = (&mut self.meshes, &mut self.materials, &mut self.images);
        self.shade
            .get_or_insert_with(|| {
                let mut soft = Vec::with_capacity((EDGE * EDGE * 4) as usize);
                for i in 0..EDGE * EDGE {
                    let off = |n: u32| (n as f32 + 0.5) / EDGE as f32 * 2.0 - 1.0;
                    let out = Vec2::new(off(i % EDGE), off(i / EDGE)).length().min(1.0);
                    let dark = (1.0 - out) * (1.0 - out) * 0.55;
                    soft.extend([0, 0, 0, (dark * 255.0) as u8]);
                }
                let image = Image::new(
                    Extent3d {
                        width: EDGE,
                        height: EDGE,
                        depth_or_array_layers: 1,
                    },
                    TextureDimension::D2,
                    soft,
                    TextureFormat::Rgba8UnormSrgb,
                    bevy::asset::RenderAssetUsages::RENDER_WORLD,
                );
                let material = StandardMaterial {
                    base_color_texture: Some(images.add(image)),
                    alpha_mode: AlphaMode::Blend,
                    unlit: true,
                    ..default()
                };
                let square = Plane3d::new(Vec3::Y, Vec2::ONE);
                (meshes.add(square), materials.add(material))
            })
            .clone()
    }
}

/// A craft cut into pieces small enough for a frame.
#[derive(Default)]
struct Pieces {
    /// The places the pieces stand in, each in another or on the stage.
    frames: Vec<(Option<usize>, Transform)>,
    /// What to spawn, and in which of them.
    trees: Vec<(Option<usize>, Generator)>,
}

impl Pieces {
    fn of(mut craft: Generator) -> Self {
        // A still picture has no sound, no smoke and nothing that turns.
        strip_for_distance(&mut craft);
        let mut pieces = Self::default();
        pieces.cut(craft, None);
        pieces
    }

    /// `tree` whole if it is small, or else its root alone and each of its children in the root's place.
    fn cut(&mut self, mut tree: Generator, frame: Option<usize>) {
        if tree.children.is_empty() || !larger_than(&tree, &mut { A_PIECE }) {
            self.trees.push((frame, tree));
            return;
        }
        let children = std::mem::take(&mut tree.children);
        let inside = self.frames.len();
        self.frames.push((frame, Transform::from(&tree.transform)));
        self.trees.push((frame, tree));
        for child in children {
            self.cut(child, Some(inside));
        }
    }
}

/// Whether `tree` has more nodes than are `left`, counting no further than that.
fn larger_than(tree: &Generator, left: &mut usize) -> bool {
    if *left == 0 {
        return true;
    }
    *left -= 1;
    tree.children.iter().any(|child| larger_than(child, left))
}

/// A person, a beast or a winged body, standing.
struct Standing {
    root: Entity,
    hat_line: Option<HatLine>,
    worn: Vec<ResolvedAttachment>,
    dressed: bool,
    /// The box it fills, in its root's space.
    fills: (Vec3, Vec3),
}

/// A craft going up.
struct Rising {
    pieces: std::vec::IntoIter<(Option<usize>, Generator)>,
    frames: Vec<Entity>,
    /// What each piece hangs from, which is what the caches file its grammars under.
    carriers: Vec<Entity>,
}

enum Figure {
    Body(Standing),
    Craft(Rising),
}

/// What is ready to be stood up.
pub(super) enum Ready {
    Body(Box<Avatar>, Option<HatLine>),
    Craft,
}

/// How far a figure has come.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Pieces are still to come, or its clothes.
    Rising,
    /// It stands, since so many frames: a mesh has its box a frame after it is spawned.
    Measuring(u32),
    /// It is being looked at.
    Drawing {
        since: Instant,
        /// Frames drawn, and how many of the last had everything they needed.
        frames: u32,
        whole: u32,
    },
    Drawn,
}

/// A figure on the stage, with its own camera and lamps: when it goes, they go.
pub(super) struct Sitting {
    pub picture: Handle<Image>,
    size: (u32, u32),
    /// Where the ground under it is.
    site: Vec3,
    stage: Entity,
    camera: Entity,
    lamps: [Entity; LAMPS.len()],
    figure: Figure,
    view: View,
    /// Its head, where it stands, unturned.
    head: Option<(Vec3, f32)>,
    /// What it fills, its middle over the origin and unturned, and that middle in the stage's space.
    points: Vec<Vec3>,
    middle: Vec3,
    /// What its parts are painted with.
    surfaces: Vec<AssetId<WeatheredMaterial>>,
    /// Whether it will be turned, and has to keep still in the frame while it is.
    turns: bool,
    step: Step,
}

/// A part that hangs on a figure, to take its measure by.
pub(super) type Part = (
    &'static GlobalTransform,
    &'static Aabb,
    &'static RenderLayers,
    Option<&'static MeshMaterial3d<WeatheredMaterial>>,
);

impl Sitting {
    /// Begin to stand `record` up on `site`, for a picture of `size`.
    pub fn begin(
        kit: &mut Kit,
        record: &AvatarRecord,
        ready: Ready,
        site: Vec3,
        size: (u32, u32),
        turns: bool,
    ) -> Self {
        let layers = RenderLayers::layer(FIGURE_LAYER);
        let stage = kit
            .commands
            .spawn((
                Transform::from_translation(site),
                Visibility::default(),
                // What hangs under it is spawned by others, who know no layer.
                Propagate(layers.clone()),
            ))
            .id();
        let (figure, view, head) = match ready {
            Ready::Body(avatar, hat_line) => {
                let kind = record
                    .body
                    .rigged_ref()
                    .and_then(|rig| rig.resolved.as_ref())
                    .map(|rig| RiggedKind::of_record(&rig.body));
                let offset = rigged_root_offset(record);
                let hung = Transform::from_xyz(0.0, offset, 0.0) * rigged_root_transform(offset);
                let head =
                    head_of(&avatar.rig).map(|(at, radius)| (hung.transform_point(at), radius));
                let fills = standing_box(&avatar);
                let root = kit
                    .commands
                    .spawn((
                        hung,
                        Visibility::default(),
                        AvatarPose(standing_pose(&avatar.rig)),
                        ChildOf(stage),
                    ))
                    .id();
                spawn_avatar(
                    &mut kit.commands,
                    root,
                    *avatar,
                    0.0,
                    &mut kit.meshes,
                    &mut kit.materials,
                    &mut kit.images,
                    &mut kit.bindposes,
                );
                let body = Standing {
                    root,
                    hat_line,
                    worn: dressed_by(record).unwrap_or_default().to_vec(),
                    dressed: false,
                    fills,
                };
                let view = match kind {
                    Some(kind) if kind.lies_level() => View::ON_FOUR,
                    Some(kind) if kind.is_winged() => View::BIRD,
                    _ => View::UPRIGHT,
                };
                (Figure::Body(body), view, head)
            }
            Ready::Craft => {
                let Pieces { frames, trees } = record
                    .body
                    .visuals()
                    .map(|craft| Pieces::of(craft.clone()))
                    .unwrap_or_default();
                let rising = Rising::new(kit, frames, trees, stage);
                (Figure::Craft(rising), View::CRAFT, None)
            }
        };
        let picture = kit.target(size);
        // Aimed at all it could be from the first frame: a mesh is made ready for the views it is in when it comes, not
        // for one that turns to it later.
        let wide = Transform::from_translation(site + Vec3::new(0.0, 4.0, 60.0))
            .looking_at(site + Vec3::Y * 2.0, Vec3::Y);
        let camera = kit
            .commands
            .spawn((
                Camera3d::default(),
                crate::camera::TONEMAPPING,
                crate::camera::direct_draws(),
                Camera {
                    // Before the interface that shows the picture.
                    order: -2,
                    clear_color: ClearColorConfig::Custom(BACKDROP),
                    ..default()
                },
                RenderTarget::Image(picture.clone().into()),
                crate::camera::EdgeSmoothing::BUILD.components(),
                Projection::from(PerspectiveProjection {
                    fov: framing::FOV,
                    near: 0.05,
                    far: 200.0,
                    ..default()
                }),
                // Of its own, or the hour of the world would be in the picture.
                AmbientLight {
                    color: Color::WHITE,
                    brightness: AMBIENT,
                    ..default()
                },
                layers.clone(),
                wide,
            ))
            .id();
        // Lamps and no sun: a browser without WebGPU has room for one sun, and that is the world's.
        let lamps = LAMPS.map(|_| {
            kit.commands
                .spawn((
                    PointLight {
                        intensity: 0.0,
                        shadow_maps_enabled: false,
                        ..default()
                    },
                    layers.clone(),
                    Transform::from_translation(site),
                ))
                .id()
        });
        Self {
            picture,
            size,
            site,
            stage,
            camera,
            lamps,
            figure,
            view,
            head,
            points: Vec::new(),
            middle: Vec3::ZERO,
            surfaces: Vec::new(),
            turns,
            step: Step::Rising,
        }
    }

    /// A frame's work before anything is drawn: the next pieces of a craft, the clothes of a body, or one more look.
    /// `lacking` says whether a part of the last picture was still on its way.
    pub fn go_on(
        &mut self,
        kit: &mut Kit,
        bodies: &Query<(&BuiltBody, &AvatarJoints)>,
        lacking: bool,
    ) {
        match self.step {
            Step::Rising => {
                let stands = match &mut self.figure {
                    Figure::Craft(rising) => rising.go_on(kit, self.stage),
                    Figure::Body(body) => body.dress(kit, bodies),
                };
                if stands {
                    self.step = Step::Measuring(0);
                }
            }
            Step::Measuring(frames) => self.step = Step::Measuring(frames + 1),
            Step::Drawing {
                since,
                frames,
                whole,
            } => {
                /// Frames until what was spawned has reached the card and been seen.
                const AT_LEAST: u32 = 4;
                /// Frames in a row that lacked nothing.
                const IN_A_ROW: u32 = 2;
                /// A picture is taken as it is after this long: a surface that never comes leaves its plain colour.
                const PATIENCE: f32 = 4.0;
                let whole = if lacking { 0 } else { whole + 1 };
                self.step = if (frames >= AT_LEAST && whole >= IN_A_ROW)
                    || since.elapsed().as_secs_f32() > PATIENCE
                {
                    Step::Drawn
                } else {
                    Step::Drawing {
                        since,
                        frames: frames + 1,
                        whole,
                    }
                };
            }
            Step::Drawn => {}
        }
    }

    /// What its parts are painted with, known once it is measured.
    pub fn surfaces(&self) -> &[AssetId<WeatheredMaterial>] {
        &self.surfaces
    }

    pub fn is_drawn(&self) -> bool {
        self.step == Step::Drawn
    }

    /// Whether it stands and its size is not known yet: [`Self::measure`]'s turn.
    pub fn is_unmeasured(&self) -> bool {
        // The box of a mesh spawned in this frame is worked out in the next.
        matches!(self.step, Step::Measuring(frames) if frames >= 1)
    }

    /// Take its measure once its parts have theirs, set the middle of it over the site, and light it.
    pub fn measure(
        &mut self,
        kit: &mut Kit,
        parts: &Query<Part, Without<SkinnedMesh>>,
        look: Look,
    ) {
        /// Farther than any figure reaches, nearer than the next one stands.
        const REACH: f32 = 90.0;
        let layers = RenderLayers::layer(FIGURE_LAYER);
        let mut points: Vec<Vec3> = Vec::new();
        for (placed, bounds, on, surface) in parts {
            if !on.intersects(&layers) || placed.translation().distance(self.site) > REACH {
                continue;
            }
            self.surfaces.extend(surface.map(|surface| surface.id()));
            let (middle, half) = (Vec3::from(bounds.center), Vec3::from(bounds.half_extents));
            points.extend(
                corners(middle - half, middle + half)
                    .map(|p| placed.transform_point(p) - self.site),
            );
        }
        if let Figure::Body(body) = &self.figure {
            // Its skin's own boxes are those of the pose it was modelled in, arms held out.
            let offset = Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
            let (low, high) = body.fills;
            points.extend(corners(low, high).map(|p| offset.transform_point(p)));
        }
        if points.is_empty() {
            // A craft of nothing, or boxes still to come.
            if matches!(self.step, Step::Measuring(frames) if frames > 30) {
                self.step = Step::Drawn;
            }
            return;
        }
        // The many parts of one thing share a few.
        self.surfaces.sort_unstable();
        self.surfaces.dedup();
        let (low, high) = points
            .iter()
            .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
                (low.min(p), high.max(p))
            });
        // A body turns about its spine, a craft about her middle.
        self.middle = match self.figure {
            Figure::Body(_) => Vec3::Y * low.y,
            Figure::Craft(_) => ((low + high) * 0.5).with_y(low.y),
        };
        for point in &mut points {
            *point -= self.middle;
        }
        self.head = self.head.map(|(at, radius)| (at - self.middle, radius));
        self.shade(kit, &points, high.y - low.y);
        let radius = ((high - low) * 0.5).length().max(0.1);
        for (lamp, (from, lux)) in self.lamps.into_iter().zip(LAMPS) {
            let away = radius * 3.2;
            kit.commands.entity(lamp).try_insert((
                PointLight {
                    // A lamp of this many lumens gives that much light so far off.
                    intensity: lux * 4.0 * std::f32::consts::PI * away * away,
                    range: away * 4.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(
                    self.site + Vec3::Y * (high.y - low.y) * 0.5 + from.normalize() * away,
                ),
            ));
        }
        self.points = points;
        self.look(&mut kit.commands, look);
        self.step = Step::Drawing {
            since: Instant::now(),
            frames: 0,
            whole: 0,
        };
    }

    /// The soft shade on the ground under what stands on it.
    fn shade(&mut self, kit: &mut Kit, points: &[Vec3], height: f32) {
        let (low, high) = points
            .iter()
            .filter(|p| p.y < height * 0.12)
            .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
                (low.min(p), high.max(p))
            });
        if low.x > high.x {
            return;
        }
        let (mesh, material) = kit.shade();
        let (half, middle) = ((high - low) * 0.5, (high + low) * 0.5);
        let wide = |half: f32| half * 1.35 + 0.05;
        kit.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            NotShadowCaster,
            Transform::from_translation(self.middle + Vec3::new(middle.x, -0.004, middle.z))
                .with_scale(Vec3::new(wide(half.x), 1.0, wide(half.z))),
            ChildOf(self.stage),
        ));
    }

    /// Turn it and come closer as `look` says. Costs nothing but the next picture.
    pub fn look(&self, commands: &mut Commands, look: Look) {
        if self.points.is_empty() {
            return;
        }
        let turn = framing::facing(self.view, look.turned);
        let aspect = self.size.0 as f32 / self.size.1 as f32;
        let aim: Aim = if self.turns {
            let all_round = framing::swept(&self.points);
            framing::fit(
                framing::framed(self.view, &all_round),
                self.view.above,
                aspect,
            )
        } else {
            let turned = self.points.iter().map(|&p| turn * p).collect::<Vec<_>>();
            framing::fit(framing::framed(self.view, &turned), self.view.above, aspect)
        };
        let head = self.head.map(|(at, radius)| (turn * at, radius));
        let aim = framing::closer(aim, head, look.near);
        commands.entity(self.stage).try_insert(
            Transform::from_translation(self.site - turn * self.middle).with_rotation(turn),
        );
        commands
            .entity(self.camera)
            .try_insert(aim.placed(self.site));
    }

    /// Whether the camera draws. A large figure that nobody turns is a still picture and costs none.
    pub fn draw(&self, cameras: &mut Query<&mut Camera>, on: bool) {
        if let Ok(mut camera) = cameras.get_mut(self.camera)
            && camera.is_active != on
        {
            camera.is_active = on;
        }
    }

    /// Take everything down but the picture.
    pub fn clear(&self, kit: &mut Kit) {
        if let Figure::Craft(rising) = &self.figure {
            for carrier in &rising.carriers {
                forget_template(&mut kit.deps.caches, &format!("avatar/{}", carrier.index()));
            }
        }
        for thing in [self.stage, self.camera].into_iter().chain(self.lamps) {
            kit.commands.entity(thing).try_despawn();
        }
    }
}

impl Rising {
    /// Her frames, standing; the pieces come later.
    fn new(
        kit: &mut Kit,
        frames: Vec<(Option<usize>, Transform)>,
        trees: Vec<(Option<usize>, Generator)>,
        stage: Entity,
    ) -> Self {
        let mut placed: Vec<Entity> = Vec::with_capacity(frames.len());
        for (within, transform) in frames {
            let parent = within.map_or(stage, |i| placed[i]);
            let frame = (transform, Visibility::default(), ChildOf(parent));
            placed.push(kit.commands.spawn(frame).id());
        }
        Self {
            pieces: trees.into_iter(),
            frames: placed,
            carriers: Vec::new(),
        }
    }

    /// Spawn pieces for as long as a frame has; whether that was the last.
    fn go_on(&mut self, kit: &mut Kit, stage: Entity) -> bool {
        let began = Instant::now();
        while began.elapsed().as_secs_f32() * 1000.0 < A_FRAME_MS {
            let Some((frame, tree)) = self.pieces.next() else {
                return true;
            };
            let parent = frame.map_or(stage, |i| self.frames[i]);
            // A carrier each: the caches file a tree's grammars by what it hangs from, and two pieces of one craft are
            // two trees.
            let carrier = kit
                .commands
                .spawn((Transform::default(), Visibility::default(), ChildOf(parent)))
                .id();
            kit.tree(carrier, &tree);
            self.carriers.push(carrier);
        }
        false
    }
}

impl Standing {
    /// Hang what it wears on its joints once they are there; whether that is done.
    fn dress(&mut self, kit: &mut Kit, bodies: &Query<(&BuiltBody, &AvatarJoints)>) -> bool {
        if self.dressed {
            return true;
        }
        let Ok((built, joints)) = bodies.get(self.root) else {
            return false;
        };
        ensure_joint_visibility(&mut kit.commands, joints);
        for (joint, transform, worn) in placements(&built.avatar, self.hat_line, &self.worn) {
            let Some(&carrier) = joints.0.get(joint) else {
                continue;
            };
            let prop = kit
                .commands
                .spawn((transform, Visibility::default(), ChildOf(carrier)))
                .id();
            kit.tree(prop, &worn.record.item);
        }
        self.dressed = true;
        true
    }
}

/// The head of a body in its own space, and how much of the picture round it to show.
fn head_of(rig: &symbios_avatar::Rig) -> Option<(Vec3, f32)> {
    let skull = Socket::Crown.anchor(rig)?;
    let neck = Socket::Neck.anchor(rig)?.position;
    // Room for hair and ears above, and for the collar below.
    let top = skull.position + Vec3::Y * skull.radius * 1.8;
    Some(((top + neck) * 0.5, top.distance(neck) * 0.62))
}

fn corners(low: Vec3, high: Vec3) -> impl Iterator<Item = Vec3> {
    (0..8).map(move |i| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    })
}

/// A craft stood up in one go, for a test that looks at her pieces.
#[cfg(test)]
pub(super) fn all_at_once(kit: &mut Kit, craft: &Generator, stage: Entity) {
    let Pieces { frames, trees } = Pieces::of(craft.clone());
    let mut rising = Rising::new(kit, frames, trees, stage);
    while !rising.go_on(kit, stage) {}
}
