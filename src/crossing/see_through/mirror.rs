//! What of the far region is drawn: every mesh and every light of its world
//! ([`super::far_world`]), taken over into the game on a layer of its own
//! ([`LAYER`]) that only the camera at the opening sees.
//!
//! A thing is taken over with what is drawn of it and nothing else - where it
//! stands, its mesh, its material, whether it is seen. It has no name, no
//! collider, no rule and no parent, and it carries [`Elsewhere`], by which
//! what lays the weather, the wind and the sun of this region on things
//! leaves it alone.
//!
//! Meshes and pictures are the game's own already. A material is copied, once
//! for all the things that wear it, and again when it changes over there.
//!
//! What is new is worked off for a millisecond or two at a time ([`Mirror::
//! follow`]); what only moved is followed at once, so that a wheel over there
//! turns as evenly as one here.

use std::collections::VecDeque;
use std::hash::Hash;
use std::marker::PhantomData;
use std::time::Duration;

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers, VisibilityRange};
use bevy::ecs::entity::{EntityHashMap, EntityHashSet};
use bevy::ecs::message::MessageCursor;
use bevy::ecs::query::QueryState;
use bevy::ecs::world::EntityRef;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::MeshTag;
use bevy::pbr::Material;
use bevy::platform::collections::HashMap;
use bevy::platform::time::Instant;
use bevy::prelude::*;

use super::Elsewhere;
use super::far_world::FarWorld;
use super::sunlight::Sunlight;
use crate::crossing::Opening;
use crate::crossing::door::Pane;
use crate::weathered::{ElsewhereWeather, WeatheredMaterial, WorldWeather};

/// The layer the far region is drawn on. Nothing else is: the item preview and
/// a body hidden from its own eyes have others.
pub(super) const LAYER: usize = 23;

/// Whether the sun over there casts shadows. In a browser they would cost
/// more than all the rest of the view, so there it is dimmed by as much as is
/// kept from the place one looks into ([`super::sunlight`]).
pub(super) const OWN_SHADOWS: bool = !cfg!(target_arch = "wasm32");

/// How many things are taken over between two looks at the clock.
const BATCH: usize = 32;

type Moved = Or<(
    Changed<GlobalTransform>,
    Changed<InheritedVisibility>,
    Changed<MeshTag>,
)>;

type Renewed = Or<(
    Changed<Mesh3d>,
    Changed<VisibilityRange>,
    Added<NoFrustumCulling>,
    Added<NotShadowCaster>,
    Added<NotShadowReceiver>,
)>;

type Placed = (
    Entity,
    &'static GlobalTransform,
    &'static InheritedVisibility,
    Option<&'static MeshTag>,
);

type Lamp = (
    Entity,
    AnyOf<(&'static PointLight, &'static SpotLight)>,
    &'static GlobalTransform,
    &'static InheritedVisibility,
);

/// The far world's things in the game.
pub(super) struct Mirror {
    /// Each thing over there and what stands for it here.
    here: EntityHashMap<Entity>,
    /// What is new or changed over there and has not been taken over yet.
    due: VecDeque<Entity>,
    listed: EntityHashSet,
    kinds: Vec<Box<dyn Kind>>,
    moved: QueryState<Placed, (With<Mesh3d>, Moved)>,
    renewed: QueryState<Entity, Renewed>,
    suns: QueryState<(Entity, &'static DirectionalLight, &'static GlobalTransform)>,
    lamps: QueryState<Lamp>,
    lights: EntityHashMap<Entity>,
    /// How much of the sun is to be drawn.
    pub(super) sunlight: Sunlight,
    /// Whether a lamp can be kept to a layer: where the lamps of a view are
    /// sorted on the graphics card, every camera sees all of them.
    lamps_keep_to_layers: bool,
    /// The opening looked out of, whose own pane would stand before the eye.
    through: String,
}

impl Mirror {
    pub(super) fn new(far: &mut FarWorld, through: &str, lamps_keep_to_layers: bool) -> Self {
        let world = &mut far.world;
        Self {
            here: EntityHashMap::default(),
            due: VecDeque::new(),
            listed: EntityHashSet::default(),
            kinds: vec![
                Worn::<WeatheredMaterial>::new(world),
                Worn::<StandardMaterial>::new(world),
                Worn::<crate::wind::VegetationWindMaterial>::new(world),
                Worn::<crate::world_builder::far_tree::FarTreeMaterial>::new(world),
                Worn::<crate::grass::GrassMaterial>::new(world),
                Worn::<crate::grass::flowers::FlowerMaterial>::new(world),
                Worn::<crate::water::WaterMaterial>::new(world),
                Worn::<crate::splat::SplatTerrainMaterial>::new(world),
                Worn::<crate::clouds::CloudMaterial>::new(world),
                Worn::<crate::sky::SkyMaterial>::new(world),
                Worn::<crate::world_builder::particles::fire::FireMaterial>::new(world),
                Worn::<crate::weather::precipitation::PrecipitationMaterial>::new(world),
            ],
            moved: world.query_filtered(),
            renewed: world.query_filtered(),
            suns: world.query(),
            lamps: world.query(),
            lights: EntityHashMap::default(),
            sunlight: Sunlight::default(),
            lamps_keep_to_layers,
            through: through.to_owned(),
        }
    }

    /// Take over what the last tick of `far` changed; what is new, for no
    /// longer than `slice`.
    pub(super) fn follow(&mut self, far: &mut FarWorld, game: &mut World, slice: Duration) {
        let world = &mut far.world;
        for kind in &mut self.kinds {
            kind.hear(world, game);
        }
        self.list_changes(world);
        for (thing, at, seen, tag) in self.moved.iter(world) {
            if let Some(&stands) = self.here.get(&thing)
                && let Ok(mut stands) = game.get_entity_mut(stands)
            {
                place(&mut stands, at, seen, tag);
            }
        }
        let until = Instant::now() + slice;
        while !self.due.is_empty() {
            for _ in 0..BATCH {
                let Some(thing) = self.due.pop_front() else {
                    break;
                };
                self.listed.remove(&thing);
                self.take_over(thing, world, game);
            }
            if Instant::now() >= until {
                break;
            }
        }
        self.follow_the_lights(world, game);
        let weather = world.get_resource::<WorldWeather>().cloned();
        if let Some(mut elsewhere) = game.get_resource_mut::<ElsewhereWeather>()
            && elsewhere.0 != weather
        {
            elsewhere.0 = weather;
        }
    }

    /// Whether everything there is stands here too.
    pub(super) fn is_level(&self) -> bool {
        self.due.is_empty()
    }

    /// How many things stand for the far region here.
    pub(super) fn count(&self) -> usize {
        self.here.len()
    }

    /// Give back what stands here, for no longer than `slice`: whether that
    /// was all of it.
    pub(super) fn clear(&mut self, game: &mut World, slice: Duration) -> bool {
        let until = Instant::now() + slice;
        for (_, light) in self.lights.drain() {
            game.despawn(light);
        }
        let some: Vec<(Entity, Entity)> = self.here.iter().map(|(a, b)| (*a, *b)).collect();
        for (nth, (thing, stands)) in some.into_iter().enumerate() {
            game.despawn(stands);
            self.here.remove(&thing);
            if nth % BATCH == BATCH - 1 && Instant::now() >= until {
                return false;
            }
        }
        true
    }

    fn list_changes(&mut self, world: &mut World) {
        let mut changed: Vec<Entity> = self.renewed.iter(world).collect();
        for kind in &mut self.kinds {
            kind.changed(world, &mut changed);
        }
        changed.extend(world.removed::<Mesh3d>());
        for thing in changed {
            if self.listed.insert(thing) {
                self.due.push_back(thing);
            }
        }
    }

    fn take_over(&mut self, thing: Entity, world: &World, game: &mut World) {
        let there = world.get_entity(thing).ok();
        let drawn = there.and_then(|there| {
            let kind = self.kinds.iter().position(|kind| kind.is_worn_by(&there))?;
            let mesh = there.get::<Mesh3d>()?;
            (!self.is_own_pane(&there, world)).then_some((there, kind, mesh))
        });
        let Some((there, kind, mesh)) = drawn else {
            if let Some(stands) = self.here.remove(&thing) {
                game.despawn(stands);
            }
            return;
        };
        let known = self
            .here
            .get(&thing)
            .copied()
            .filter(|stands| game.entities().contains(*stands));
        let new = known.is_none();
        let mut stands = match known {
            Some(stands) => {
                let mut stands = game.entity_mut(stands);
                stands.insert(mesh.clone());
                stands
            }
            None => game.spawn((mesh.clone(), Elsewhere, RenderLayers::layer(LAYER))),
        };
        self.here.insert(thing, stands.id());
        if let (Some(at), Some(seen)) = (
            there.get::<GlobalTransform>(),
            there.get::<InheritedVisibility>(),
        ) {
            place(&mut stands, at, seen, there.get::<MeshTag>());
        }
        if let Some(range) = there.get::<VisibilityRange>() {
            stands.insert(range.clone());
        }
        if there.contains::<NoFrustumCulling>() {
            stands.insert(NoFrustumCulling);
        }
        if there.contains::<NotShadowReceiver>() {
            stands.insert(NotShadowReceiver);
        }
        if there.contains::<NotShadowCaster>() || (new && !OWN_SHADOWS) {
            stands.insert(NotShadowCaster);
        }
        let stands = stands.id();
        for (other, worn) in self.kinds.iter().enumerate() {
            if other != kind && !new {
                worn.take_off(game, stands);
            }
        }
        self.kinds[kind].put_on(&there, world, game, stands);
    }

    /// Whether `there` is the pane of the opening one looks out of.
    fn is_own_pane(&self, there: &EntityRef, world: &World) -> bool {
        there.contains::<Pane>()
            && there
                .get::<ChildOf>()
                .and_then(|child| world.get::<Opening>(child.parent()))
                .is_some_and(|opening| opening.half.name == self.through)
    }

    /// The sun, with its shadows where they are to be had ([`OWN_SHADOWS`]), and
    /// the lamps without.
    fn follow_the_lights(&mut self, world: &World, game: &mut World) {
        self.suns.update_archetypes(world);
        self.lamps.update_archetypes(world);
        let mut burning = EntityHashSet::default();
        for (thing, sun, at) in self.suns.iter_manual(world) {
            burning.insert(thing);
            let sun = DirectionalLight {
                shadow_maps_enabled: OWN_SHADOWS && sun.shadow_maps_enabled,
                illuminance: sun.illuminance * self.sunlight.share(),
                ..*sun
            };
            shine(&mut self.lights, game, thing, sun, at, true);
        }
        if self.lamps_keep_to_layers {
            for (thing, (point, spot), at, seen) in self.lamps.iter_manual(world) {
                burning.insert(thing);
                let seen = seen.get();
                if let Some(lamp) = point {
                    let lamp = PointLight {
                        shadow_maps_enabled: false,
                        ..*lamp
                    };
                    shine(&mut self.lights, game, thing, lamp, at, seen);
                } else if let Some(lamp) = spot {
                    let lamp = SpotLight {
                        shadow_maps_enabled: false,
                        ..*lamp
                    };
                    shine(&mut self.lights, game, thing, lamp, at, seen);
                }
            }
        }
        self.lights.retain(|thing, light| {
            let burns = burning.contains(thing);
            if !burns {
                game.despawn(*light);
            }
            burns
        });
    }
}

/// Where a thing stands over there it stands here, on its own layer.
fn place(
    stands: &mut EntityWorldMut,
    at: &GlobalTransform,
    seen: &InheritedVisibility,
    tag: Option<&MeshTag>,
) {
    let local = at.compute_transform();
    // Turned and stretched by parents that are stretched too, it is no
    // transform any more. Without one of its own it stays as it is put.
    let skewed = !at.affine().abs_diff_eq(local.compute_affine(), 1.0e-3);
    if skewed {
        stands.remove::<Transform>();
    } else if stands.get::<Transform>() != Some(&local) {
        stands.insert(local);
    }
    // Said here as well: the game has carried this frame's places down its
    // trees already.
    if stands.get::<GlobalTransform>() != Some(at) {
        stands.insert(*at);
    }
    let seen = if seen.get() {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if stands.get::<Visibility>() != Some(&seen) {
        stands.insert(seen);
    }
    if let Some(tag) = tag
        && stands.get::<MeshTag>().map(|tag| tag.value) != Some(tag.value)
    {
        stands.insert(tag.clone());
    }
}

/// A light over there, here.
fn shine<L: Component + Clone>(
    lights: &mut EntityHashMap<Entity>,
    game: &mut World,
    thing: Entity,
    light: L,
    at: &GlobalTransform,
    seen: bool,
) {
    let stands = lights
        .get(&thing)
        .copied()
        .filter(|stands| game.entities().contains(*stands))
        .unwrap_or_else(|| {
            game.spawn((Elsewhere, RenderLayers::layer(LAYER), light.clone()))
                .id()
        });
    lights.insert(thing, stands);
    let mut stands = game.entity_mut(stands);
    stands.insert(light);
    let seen = if seen {
        InheritedVisibility::VISIBLE
    } else {
        InheritedVisibility::HIDDEN
    };
    place(&mut stands, at, &seen, None);
}

/// A kind of material: what of it is worn over there, and its copies here.
trait Kind: Send + Sync {
    /// Copy again what was changed, and let go of what is no more.
    fn hear(&mut self, world: &World, game: &mut World);
    fn changed(&mut self, world: &World, into: &mut Vec<Entity>);
    fn is_worn_by(&self, there: &EntityRef) -> bool;
    fn put_on(&mut self, there: &EntityRef, world: &World, game: &mut World, stands: Entity);
    fn take_off(&self, game: &mut World, stands: Entity);
}

struct Worn<M: Material + Abroad> {
    said: MessageCursor<AssetEvent<M>>,
    copies: HashMap<AssetId<M>, Handle<M>>,
    renewed: QueryState<Entity, Changed<MeshMaterial3d<M>>>,
    of: PhantomData<M>,
}

impl<M: Material + Abroad> Worn<M>
where
    M::Data: PartialEq + Eq + Hash + Clone,
{
    #[allow(clippy::new_ret_no_self)] // It is only ever one of several kinds.
    fn new(world: &mut World) -> Box<dyn Kind> {
        Box::new(Self {
            said: MessageCursor::default(),
            copies: HashMap::default(),
            renewed: world.query_filtered(),
            of: PhantomData,
        })
    }
}

impl<M: Material + Abroad> Kind for Worn<M>
where
    M::Data: PartialEq + Eq + Hash + Clone,
{
    fn hear(&mut self, world: &World, game: &mut World) {
        let (Some(said), Some(theirs), Some(mut ours)) = (
            world.get_resource::<Messages<AssetEvent<M>>>(),
            world.get_resource::<Assets<M>>(),
            game.get_resource_mut::<Assets<M>>(),
        ) else {
            return;
        };
        for event in self.said.read(said) {
            match event {
                AssetEvent::Modified { id } => {
                    if let (Some(copy), Some(material)) = (self.copies.get(id), theirs.get(*id)) {
                        // It is ours for as long as we hold it.
                        let _ = ours.insert(copy.id(), material.clone().abroad());
                    }
                }
                AssetEvent::Removed { id } | AssetEvent::Unused { id } => {
                    self.copies.remove(id);
                }
                AssetEvent::Added { .. } | AssetEvent::LoadedWithDependencies { .. } => {}
            }
        }
    }

    fn changed(&mut self, world: &World, into: &mut Vec<Entity>) {
        into.extend(self.renewed.iter(world));
        into.extend(world.removed::<MeshMaterial3d<M>>());
    }

    fn is_worn_by(&self, there: &EntityRef) -> bool {
        there.contains::<MeshMaterial3d<M>>()
    }

    fn put_on(&mut self, there: &EntityRef, world: &World, game: &mut World, stands: Entity) {
        let Some(worn) = there.get::<MeshMaterial3d<M>>() else {
            return;
        };
        let copy = match self.copies.get(&worn.id()) {
            Some(copy) => copy.clone(),
            None => {
                let (Some(material), Some(mut ours)) = (
                    world
                        .get_resource::<Assets<M>>()
                        .and_then(|theirs| theirs.get(worn.id())),
                    game.get_resource_mut::<Assets<M>>(),
                ) else {
                    return;
                };
                let copy = ours.add(material.clone().abroad());
                self.copies.insert(worn.id(), copy.clone());
                copy
            }
        };
        let mut stands = game.entity_mut(stands);
        if stands.get::<MeshMaterial3d<M>>().map(|worn| worn.id()) != Some(copy.id()) {
            stands.insert(MeshMaterial3d(copy));
        }
    }

    fn take_off(&self, game: &mut World, stands: Entity) {
        game.entity_mut(stands).remove::<MeshMaterial3d<M>>();
    }
}

/// A material as it is worn on the other side of an opening: under the
/// weather and in the wind of its own region.
trait Abroad: Sized {
    fn abroad(self) -> Self {
        self
    }
}

impl Abroad for WeatheredMaterial {
    fn abroad(mut self) -> Self {
        self.extension.elsewhere = true;
        self
    }
}

impl Abroad for crate::wind::VegetationWindMaterial {
    fn abroad(mut self) -> Self {
        self.extension.elsewhere = true;
        // Whose colours it wears is followed over there.
        self.extension.source = Handle::default();
        self
    }
}

impl Abroad for crate::water::WaterMaterial {
    fn abroad(mut self) -> Self {
        self.extension.elsewhere = true;
        self
    }
}

impl Abroad for StandardMaterial {}
impl Abroad for crate::world_builder::far_tree::FarTreeMaterial {}
impl Abroad for crate::grass::GrassMaterial {}
impl Abroad for crate::grass::flowers::FlowerMaterial {}
impl Abroad for crate::splat::SplatTerrainMaterial {}
impl Abroad for crate::clouds::CloudMaterial {}
impl Abroad for crate::sky::SkyMaterial {}
impl Abroad for crate::world_builder::particles::fire::FireMaterial {}
impl Abroad for crate::weather::precipitation::PrecipitationMaterial {}
