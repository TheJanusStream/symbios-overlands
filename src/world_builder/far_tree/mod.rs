//! A cheap far tree (#2090): past some distance a grown thing is drawn as a
//! picture of itself on a few cards, one picture for every copy of it.
//!
//! # Why
//!
//! A tree is some thousand triangles in three or four parts, all of them
//! drawn out to the fog, and far off it does not even look like a tree: a
//! leaf's texture loses its cover in its smaller sizes, so the crown thins
//! to crumbs and then to a bare trunk. A picture drawn once, whose own
//! smaller sizes keep the crown as full as the first ([`picture`]), is both
//! the cheaper and the better far tree, and lets a world hold woods.
//!
//! # How
//!
//! * The spawners mark a grown thing with [`Grown`] and each of its parts
//!   with what it is painted with ([`Painted`]); an instance set's merged
//!   copies carry the [`Look`] their template was baked with.
//! * [`raise_far_trees`] finds the marked ones, has each look drawn once -
//!   off the main thread, or in the browser a few milliseconds a frame -
//!   and hangs the far form under each copy when it is. Until then, and
//!   where a thing cannot be pictured, it is drawn as it always was.
//! * Over a stretch of distance that goes by the thing's size ([`Change`])
//!   the near parts go and the far one comes, sharing the pixels
//!   ([`crate::fade`], #2168). How far off and how softly is the player's to
//!   set.
//!
//! It is drawn only: no record field, no collider, and what is clicked,
//! moved and measured is the thing itself. The wind leaves it alone, whose
//! sway is under a pixel out there.
//!
//! # What keeps a picture alive
//!
//! Whoever draws it: [`FarTrees`] holds looks weakly, every copy strongly.
//! So an edited plant is a new look drawn afresh, and the old one's sheets
//! go with its last copy.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, Weak};

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use bevy_symbios_texture::TextureConfig;

use super::draw_distance::SizeClass;
use crate::fade::{self, Fade};
use crate::weathered::WeatheredMaterial;

mod material;
mod picture;

pub(crate) use material::FarTreeMaterial;
use material::{FarTreeExtension, FarTreeUniforms};
use picture::{Drawing, LEVELS, Paint, Picture, SHEET, Shape, Skin, Step};

/// The side a leaf's or a bark's texture is made at for the picture
/// (texels): a leaf is some twenty texels of it.
const PAINT_SIDE: u32 = 64;

/// The fewest triangles worth a picture: a thing of less is cheaper drawn.
const MIN_TRIANGLES: usize = 120;

/// The smallest thing worth one (m): less is ground cover, which is cut
/// ([`super::draw_distance`]).
const MIN_SIZE_M: f32 = 2.0;

/// The least height over width of what stands up: a mat of creepers has no
/// side to picture.
const MIN_UPRIGHT: f32 = 0.4;

/// The biggest thing that gets one (m): one still bigger is a landmark, drawn
/// whole as far as it is seen.
const MAX_SIZE_M: f32 = 85.0;

/// How many times its own size away a thing has changed to its picture, and
/// the least distance for the smallest (m).
const SIZES_AWAY: f32 = 6.0;
const NEAREST_M: f32 = 50.0;

/// How long the browser's one thread draws pictures in a frame (ms).
#[cfg(target_arch = "wasm32")]
const FRAME_MS: f64 = 3.0;

/// Where things change to their pictures, as the player's settings have it.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Change {
    /// How far off things are drawn in full, as a multiple of the usual.
    full_detail: f32,
    /// How softly they change ([`Fade::goes`]).
    softness: f32,
}

impl Default for Change {
    fn default() -> Self {
        Self {
            full_detail: 1.0,
            softness: crate::config::draw_distance::SOFTNESS,
        }
    }
}

impl Change {
    /// How the near parts of a thing of `size` metres go; the far form comes
    /// as they do. Over at a whole metre: Bevy keeps every range there ever was
    /// in a table of 65,536, and a wood whose every tree has its own, drawn
    /// anew at each step of a slider, would come to the end of it.
    fn of(self, size: f32) -> Fade {
        let over = (size * SIZES_AWAY).max(NEAREST_M) * self.full_detail;
        Fade::goes(over.min(fade::FARTHEST_M).floor(), self.softness)
    }
}

/// A near part or a far form that has its [`Change`]: what it takes to give it
/// another when the settings move.
#[derive(Component, Clone, Copy)]
pub(crate) struct Changes {
    /// The size of the thing, as it stands in the world (m).
    size: f32,
    /// Whether this is the far form.
    far: bool,
}

impl Changes {
    fn fade(self, change: Change) -> Fade {
        let goes = change.of(self.size);
        if self.far { goes.comes() } else { goes }
    }
}

/// What a grown thing's part is painted with, kept where the part's own
/// material may be swapped (the wind's) and its texture has no pixels left
/// on this side.
#[derive(Component, Clone)]
pub(crate) struct Painted {
    pub material: Handle<WeatheredMaterial>,
    /// Its texture's recipe; `None` where it has none to draw from.
    pub texture: Option<Arc<TextureConfig>>,
}

/// A grown thing not yet given its far form: on the entity it hangs under,
/// with the parts that draw it near.
#[derive(Component)]
pub(crate) struct Grown {
    /// Its look, where whoever spawned it knows it.
    pub look: Option<Arc<Look>>,
    pub parts: Vec<Entity>,
}

/// What a far form is drawn by: it keeps the look alive.
#[derive(Component)]
pub(crate) struct FarForm(#[allow(dead_code)] Arc<Look>);

/// One part to be pictured.
struct Piece {
    shape: Shape,
    skin: Skin,
    texture: Arc<TextureConfig>,
}

/// One look of a grown thing - the same meshes in the same materials - and
/// how far its picture has got.
pub(crate) struct Look {
    /// Its largest side (m).
    size: f32,
    state: Mutex<State>,
}

enum State {
    Due(Box<Work>),
    Drawing,
    Drawn(Box<Picture>),
    Ready(Box<Form>),
    /// Nothing to picture: it is drawn near however far off.
    Plain,
}

/// A picture as the graphics card has it.
struct Form {
    mesh: Handle<Mesh>,
    material: Handle<FarTreeMaterial>,
}

impl Look {
    fn plain() -> Self {
        Look {
            size: 0.0,
            state: Mutex::new(State::Plain),
        }
    }

    /// The look of `parts`, each a mesh with what it is painted with. Plain
    /// where one of them cannot be pictured, or the whole is too small, too
    /// flat or too simple to be worth it.
    pub(crate) fn of<'a>(
        parts: impl Iterator<Item = (Option<&'a Mesh>, &'a Painted)>,
        materials: &Assets<WeatheredMaterial>,
    ) -> Self {
        let pieces: Option<Vec<Piece>> = parts
            .map(|(mesh, painted)| {
                let texture = painted.texture.clone()?;
                let material = materials.get(&painted.material)?;
                // A glow that waits for the dark has no picture for both.
                if material.extension.dusk_to_dawn && material.base.emissive.to_vec3() != Vec3::ZERO
                {
                    return None;
                }
                let card = texture.render_properties();
                Some(Piece {
                    shape: Shape::of(mesh?)?,
                    skin: skin(&material.base, card.is_card),
                    texture,
                })
            })
            .collect();
        let Some(pieces) = pieces else {
            return Self::plain();
        };
        let Some((lo, hi)) = pieces
            .iter()
            .filter_map(|piece| piece.shape.bounds())
            .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
        else {
            return Self::plain();
        };
        let extent = hi - lo;
        let triangles: usize = pieces.iter().map(|p| p.shape.indices.len() / 3).sum();
        let worth = triangles >= MIN_TRIANGLES
            && extent.max_element() > MIN_SIZE_M
            && extent.y >= MIN_UPRIGHT * extent.x.max(extent.z);
        if !worth {
            return Self::plain();
        }
        Look {
            size: extent.max_element(),
            state: Mutex::new(State::Due(Box::new(Work::new(pieces)))),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// `material` as a picture needs it, its paint still to be made.
fn skin(material: &StandardMaterial, card: bool) -> Skin {
    let colour = material.base_color.to_linear().to_vec3();
    Skin {
        colour,
        glow: material.emissive.to_vec3(),
        roughness: material.perceptual_roughness,
        metallic: material.metallic,
        reflectance: material.reflectance,
        cut_out: card,
        two_sided: material.double_sided,
        uv: material.uv_transform,
        paint: None,
    }
}

/// The small texture `config` makes, or `None` for no texture at all.
fn paint(config: &TextureConfig) -> Option<Paint> {
    let map = config.generate_sync(PAINT_SIDE, PAINT_SIDE)?.ok()?;
    Some(Paint {
        width: map.width as usize,
        height: map.height as usize,
        albedo: map.albedo,
        rough: map.roughness,
        glow: map.emissive,
        repeats: !config.render_properties().is_card,
    })
}

/// A look's picture being made, a texture or a part of the drawing a step.
struct Work {
    pieces: Vec<Piece>,
    done: Vec<(Shape, Skin)>,
    drawing: Option<Drawing>,
}

impl Work {
    fn new(pieces: Vec<Piece>) -> Self {
        Work {
            pieces,
            done: Vec::new(),
            drawing: None,
        }
    }

    /// Go one step on; the outcome once there is one.
    fn step(&mut self) -> Option<Option<Picture>> {
        if let Some(Piece {
            shape,
            mut skin,
            texture,
        }) = self.pieces.pop()
        {
            skin.paint = paint(&texture).map(Arc::new);
            // An unset glow under a glowing texture is white, as the
            // texture crate sets it on the real thing.
            if skin.paint.as_ref().is_some_and(|p| p.glow.is_some()) && skin.glow == Vec3::ZERO {
                skin.glow = Vec3::ONE;
            }
            self.done.push((shape, skin));
            return None;
        }
        if self.drawing.is_none() {
            match Drawing::new(std::mem::take(&mut self.done)) {
                Some(drawing) => self.drawing = Some(drawing),
                None => return Some(None),
            }
        }
        match self.drawing.as_mut()?.step() {
            Step::More => None,
            Step::Done(picture) => Some(Some(*picture)),
            Step::TooMuch => Some(None),
        }
    }
}

/// Every look drawn or being drawn, by what it is made of.
#[derive(Resource, Default)]
pub struct FarTrees {
    looks: HashMap<u64, Weak<Look>>,
    /// What the browser's one thread still has to draw.
    #[cfg(target_arch = "wasm32")]
    queue: std::collections::VecDeque<(Weak<Look>, Work)>,
    /// How many grown things still wait for their far form.
    waiting: usize,
}

impl FarTrees {
    /// Whether every grown thing has what far form it will get: what the
    /// render tool, which has no web build, waits for.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn is_idle(&self) -> bool {
        self.waiting == 0
    }
}

/// Give every grown thing in the world its far form (see the module docs).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn raise_far_trees(
    mut commands: Commands,
    mut trees: ResMut<FarTrees>,
    change: Res<Change>,
    mut grown: Query<
        (Entity, &mut Grown, &GlobalTransform),
        Or<(
            With<super::RoomEntity>,
            With<super::instances::InstanceCopyOf>,
        )>,
    >,
    parts: Query<(&Mesh3d, Option<&Painted>, Has<SizeClass>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    materials: Res<Assets<WeatheredMaterial>>,
    mut far_materials: ResMut<Assets<FarTreeMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if grown.is_empty() {
        if trees.waiting != 0 {
            trees.waiting = 0;
        }
        return;
    }
    let trees = &mut *trees;
    trees.looks.retain(|_, look| look.strong_count() > 0);
    #[cfg(target_arch = "wasm32")]
    draw_queued(&mut trees.queue);
    let mut waiting = 0;
    // Held for this pass, so that copies met one after another share a look
    // before any of them carries it.
    let mut met: HashMap<u64, Arc<Look>> = HashMap::new();
    for (host, mut thing, at) in &mut grown {
        // Its place in the world is worked out at the end of its first
        // frame.
        if thing.is_added() {
            waiting += 1;
            continue;
        }
        // A copy small enough to be cut is not drawn far at all.
        let cut = thing
            .parts
            .iter()
            .any(|part| parts.get(*part).is_ok_and(|(_, _, cut)| cut));
        if cut {
            commands.entity(host).try_remove::<Grown>();
            continue;
        }
        let look = match &thing.look {
            Some(look) => look.clone(),
            None => {
                let drawn: Vec<_> = thing
                    .parts
                    .iter()
                    .filter_map(|part| parts.get(*part).ok())
                    .collect();
                let mut key = DefaultHasher::new();
                for (mesh, painted, _) in &drawn {
                    mesh.id().hash(&mut key);
                    painted.map(|p| p.material.id()).hash(&mut key);
                }
                let key = key.finish();
                let look = trees
                    .looks
                    .get(&key)
                    .and_then(Weak::upgrade)
                    .unwrap_or_else(|| {
                        let look = Arc::new(
                            if drawn.is_empty() || drawn.iter().any(|(_, p, _)| p.is_none()) {
                                Look::plain()
                            } else {
                                Look::of(
                                    drawn.iter().filter_map(|(mesh, p, _)| {
                                        Some((meshes.get(&mesh.0), (*p)?))
                                    }),
                                    &materials,
                                )
                            },
                        );
                        trees.looks.insert(key, Arc::downgrade(&look));
                        look
                    });
                met.entry(key).or_insert_with(|| look.clone());
                thing.look = Some(look.clone());
                look
            }
        };
        let mut state = look.state();
        if matches!(*state, State::Due(_))
            && let State::Due(work) = std::mem::replace(&mut *state, State::Drawing)
        {
            #[cfg(target_arch = "wasm32")]
            trees.queue.push_back((Arc::downgrade(&look), *work));
            #[cfg(not(target_arch = "wasm32"))]
            draw_aside(Arc::downgrade(&look), *work);
        }
        if matches!(*state, State::Drawn(_))
            && let State::Drawn(picture) = std::mem::replace(&mut *state, State::Plain)
        {
            *state = State::Ready(Box::new(developed(
                *picture,
                &mut meshes,
                &mut images,
                &mut far_materials,
            )));
        }
        let form = match &*state {
            State::Ready(form) => form,
            State::Plain => {
                commands.entity(host).try_remove::<Grown>();
                continue;
            }
            State::Due(_) | State::Drawing | State::Drawn(_) => {
                waiting += 1;
                continue;
            }
        };
        let scale = at.compute_transform().scale.abs().max_element();
        let size = look.size * scale;
        if size <= MAX_SIZE_M {
            let near = Changes { size, far: false };
            for part in &thing.parts {
                take_up(&mut commands.entity(*part), near, *change);
            }
            commands.entity(host).queue_silenced({
                let far = Changes { size, far: true };
                let change = *change;
                let form = (
                    Mesh3d(form.mesh.clone()),
                    MeshMaterial3d(form.material.clone()),
                    Transform::IDENTITY,
                    FarForm(look.clone()),
                    far,
                );
                move |mut host: EntityWorldMut| {
                    host.remove::<Grown>();
                    host.with_children(|children| {
                        fade::wear(&mut children.spawn(form), Some(far.fade(change)));
                    });
                }
            });
        } else {
            commands.entity(host).try_remove::<Grown>();
        }
    }
    trees.waiting = waiting;
}

/// Have `part` change as `change` has it for what it is. Silenced: it may be
/// gone by the time this lands.
fn take_up(part: &mut EntityCommands, what: Changes, change: Change) {
    part.queue_silenced(move |mut part: EntityWorldMut| {
        part.insert(what);
        fade::wear(&mut part, Some(what.fade(change)));
    });
}

/// Keep every tree changing where the settings say: a frame in which they
/// have not moved reads two numbers.
pub(crate) fn follow_change(
    detail: crate::detail::Drawn,
    mut in_force: ResMut<Change>,
    parts: Query<(Entity, &Changes)>,
    mut commands: Commands,
) {
    let wanted = Change {
        full_detail: detail.full_detail(),
        softness: detail.softness(),
    };
    if *in_force == wanted {
        return;
    }
    *in_force = wanted;
    for (part, what) in &parts {
        take_up(&mut commands.entity(part), *what, wanted);
    }
}

/// Draw `work` off the main thread, for whoever still wants it.
#[cfg(not(target_arch = "wasm32"))]
fn draw_aside(look: Weak<Look>, mut work: Work) {
    bevy::tasks::AsyncComputeTaskPool::get()
        .spawn(async move {
            loop {
                let Some(look) = look.upgrade() else {
                    return;
                };
                if let Some(outcome) = work.step() {
                    *look.state() = finished(outcome);
                    return;
                }
            }
        })
        .detach();
}

/// Draw what waits for as long as a frame allows, one step at least.
#[cfg(target_arch = "wasm32")]
fn draw_queued(queue: &mut std::collections::VecDeque<(Weak<Look>, Work)>) {
    let started = bevy::platform::time::Instant::now();
    while let Some((look, work)) = queue.front_mut() {
        let outcome = match look.upgrade() {
            Some(look) => work.step().map(|outcome| *look.state() = finished(outcome)),
            None => Some(()),
        };
        if outcome.is_some() {
            queue.pop_front();
        }
        if started.elapsed().as_secs_f64() * 1_000.0 >= FRAME_MS {
            return;
        }
    }
}

fn finished(outcome: Option<Picture>) -> State {
    outcome.map_or(State::Plain, |picture| State::Drawn(Box::new(picture)))
}

/// The picture on the graphics card, and what it is drawn with.
fn developed(
    picture: Picture,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<FarTreeMaterial>,
) -> Form {
    let glow = picture.glow.map(|(bytes, light)| {
        (
            images.add(sheet(bytes, TextureFormat::Rgba8UnormSrgb)),
            light,
        )
    });
    let material = StandardMaterial {
        base_color_texture: Some(images.add(sheet(picture.albedo, TextureFormat::Rgba8UnormSrgb))),
        normal_map_texture: Some(images.add(sheet(picture.facing, TextureFormat::Rgba8Unorm))),
        perceptual_roughness: picture.roughness,
        metallic: picture.metallic,
        reflectance: picture.reflectance,
        emissive: glow.as_ref().map_or(LinearRgba::BLACK, |(_, light)| {
            LinearRgba::rgb(*light, *light, *light)
        }),
        emissive_texture: glow.map(|(image, _)| image),
        alpha_mode: AlphaMode::Mask(0.5),
        cull_mode: Some(Face::Back),
        ..default()
    };
    Form {
        mesh: meshes.add(picture.cards),
        material: materials.add(FarTreeMaterial {
            base: material,
            extension: FarTreeExtension {
                uniforms: FarTreeUniforms {
                    reach: picture.reach,
                    ..default()
                },
            },
        }),
    }
}

/// A sheet of pictures as a texture, `bytes` every size of it.
fn sheet(bytes: Vec<u8>, format: TextureFormat) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: SHEET as u32,
            height: SHEET as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = LEVELS as u32;
    image.data = Some(bytes);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Register the far trees' material and [`raise_far_trees`]: for the game
/// and for the render tool, so that a picture shows what a visitor sees.
pub(crate) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<FarTreeMaterial>::default())
        .init_resource::<FarTrees>()
        .init_resource::<Change>()
        .add_systems(Update, (follow_change, raise_far_trees).chain());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::draw_distance as cfg;
    use crate::weathered::weathered;
    use crate::world_builder::RoomEntity;
    use bevy::asset::AssetPlugin;
    use bevy::camera::visibility::VisibilityRange;
    use std::ops::Range;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<WeatheredMaterial>()
            .init_asset::<FarTreeMaterial>()
            .init_resource::<FarTrees>()
            .init_resource::<Change>()
            .add_systems(Update, (follow_change, raise_far_trees).chain());
        app
    }

    /// A tree of one part, `size` m, at `scale` under a parent: the parent
    /// and the part.
    fn tree(
        app: &mut App,
        mesh: &Handle<Mesh>,
        material: &Handle<WeatheredMaterial>,
        scale: f32,
    ) -> (Entity, Entity) {
        let part = app
            .world_mut()
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
                Painted {
                    material: material.clone(),
                    texture: Some(Arc::new(TextureConfig::None)),
                },
            ))
            .id();
        let host = app
            .world_mut()
            .spawn((
                Transform::from_scale(Vec3::splat(scale)),
                Grown {
                    look: None,
                    parts: vec![part],
                },
            ))
            .add_child(part)
            .id();
        (host, part)
    }

    fn assets(app: &mut App, size: f32) -> (Handle<Mesh>, Handle<WeatheredMaterial>) {
        let mesh = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Sphere::new(size * 0.5).mesh().ico(3).unwrap());
        let material = app
            .world_mut()
            .resource_mut::<Assets<WeatheredMaterial>>()
            .add(weathered(StandardMaterial::default(), true));
        (mesh, material)
    }

    fn settle(app: &mut App) {
        for _ in 0..2_000 {
            app.update();
            let waits = app.world_mut().query::<&Grown>().iter(app.world()).count();
            if waits == 0 {
                app.update();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("the pictures are never done");
    }

    /// The far form under `host`, and where it comes.
    fn far(app: &mut App, host: Entity) -> Option<(Handle<Mesh>, Range<f32>)> {
        let world = app.world();
        world.get::<Children>(host)?.iter().find_map(|child| {
            world.get::<FarForm>(child)?;
            let range = world.get::<VisibilityRange>(child)?;
            assert!(range.end_margin.end > 1.0e5, "it never goes again");
            Some((
                world.get::<Mesh3d>(child)?.0.clone(),
                range.start_margin.clone(),
            ))
        })
    }

    /// Where the near `part` goes.
    fn near(app: &App, part: Entity) -> Range<f32> {
        let range = app.world().get::<VisibilityRange>(part).expect("it goes");
        assert_eq!(range.start_margin, 0.0..0.0);
        range.end_margin.clone()
    }

    #[test]
    fn every_copy_of_a_tree_shares_one_picture_and_the_last_takes_it_along() {
        let mut app = app();
        let (mesh, material) = assets(&mut app, 8.0);
        let hosts: Vec<_> = [1.0, 1.0, 2.0]
            .map(|scale| {
                let (host, part) = tree(&mut app, &mesh, &material, scale);
                app.world_mut().entity_mut(host).insert(RoomEntity);
                (host, part)
            })
            .into();
        settle(&mut app);
        let forms: Vec<_> = hosts
            .iter()
            .map(|(host, _)| far(&mut app, *host).expect("a far form"))
            .collect();
        assert_eq!(forms[0], forms[1]);
        assert_eq!(forms[0].0, forms[2].0, "one picture at every scale");
        assert!(
            forms[2].1.end > forms[0].1.end,
            "the bigger one changes further out"
        );
        assert_eq!(app.world().resource::<Assets<FarTreeMaterial>>().len(), 1);
        for ((_, part), (_, comes)) in hosts.iter().zip(&forms) {
            assert_eq!(near(&app, *part), *comes, "the one goes as the other comes");
            assert!(comes.end - comes.start > 15.0, "over a stretch: {comes:?}");
        }
        assert!(app.world().resource::<FarTrees>().is_idle());
        assert!(app.world().resource::<Assets<Image>>().len() >= 2);

        drop(forms);
        for (host, _) in hosts {
            app.world_mut().entity_mut(host).despawn();
        }
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Assets<Image>>().len(), 0);
        assert_eq!(app.world().resource::<Assets<FarTreeMaterial>>().len(), 0);
    }

    /// Ground cover is cut, an avatar's plant is near its wearer, and a
    /// part with no recipe has nothing to be pictured from: each is drawn
    /// as it always was.
    #[test]
    fn what_has_no_far_form_is_left_alone() {
        let mut app = app();
        let (mesh, material) = assets(&mut app, 8.0);
        let (small, part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(small).insert(RoomEntity);
        app.world_mut().entity_mut(part).insert(SizeClass::Small);
        let (from_web, web_part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(from_web).insert(RoomEntity);
        app.world_mut()
            .get_mut::<Painted>(web_part)
            .expect("painted")
            .texture = None;
        let (worn, worn_part) = tree(&mut app, &mesh, &material, 1.0);
        for _ in 0..200 {
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for (host, part) in [(small, part), (from_web, web_part), (worn, worn_part)] {
            assert!(far(&mut app, host).is_none());
            assert!(app.world().get::<VisibilityRange>(part).is_none());
        }
    }

    /// The settings move both halves of a tree's change, those of the trees
    /// that stand already and of the ones still to come, and they stay one
    /// another's.
    #[test]
    fn a_tree_changes_where_the_settings_say() {
        let mut app = app();
        app.insert_resource(crate::state::LocalSettings::default());
        let (mesh, material) = assets(&mut app, 20.0);
        let (host, part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(host).insert(RoomEntity);
        settle(&mut app);
        let usual = near(&app, part);
        {
            let mut settings = app
                .world_mut()
                .resource_mut::<crate::state::LocalSettings>();
            settings.full_detail = 2.0;
            settings.detail_softness = 0.0;
        }
        app.update();
        let (_, comes) = far(&mut app, host).expect("a far form");
        assert_eq!(near(&app, part), comes);
        assert_eq!(comes.start, comes.end, "all at once");
        assert!((comes.end - 2.0 * usual.end).abs() < 0.5);
        let (host, part) = tree(&mut app, &mesh, &material, 1.0);
        app.world_mut().entity_mut(host).insert(RoomEntity);
        settle(&mut app);
        assert_eq!(near(&app, part), comes, "a tree that comes later");
    }

    /// A bigger thing never changes nearer, a prefs file's nonsense is no
    /// distance, and none is past what a part's tag can say.
    #[test]
    fn a_bigger_tree_changes_further_out() {
        for full_detail in [cfg::FULL_DETAIL_MIN, 1.0, cfg::FULL_DETAIL_MAX] {
            let change = Change {
                full_detail,
                ..default()
            };
            let mut last = 0.0;
            for size in 1..=MAX_SIZE_M as u32 {
                let fade = change.of(size as f32);
                assert!(fade.over_m() >= last && fade.over_m() <= fade::FARTHEST_M);
                assert!(fade.start_m() < fade.over_m());
                last = fade.over_m();
            }
        }
    }
}
