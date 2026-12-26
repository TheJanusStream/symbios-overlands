//! The surfaces of the region behind a door, baked while nobody else needs
//! the workers (#2100).
//!
//! They go into the same [`TextureCache`] every surface goes into, under the
//! same key, so a part built after the arrival finds its texture there and is
//! drawn with it from its first frame. Nothing is drawn with them before: a
//! bake begun here waits for no material.
//!
//! One region's worth is a queue of what its parts wear, in the order they
//! are placed. A bake is begun only while the workers have nothing of the
//! region one is in - the ground's layers, a part's surface, a sound - and at
//! most [`AT_ONCE`] at a time, so what that region needs next finds a worker
//! free. A picture from the web is never asked for here: loading it is asking
//! somebody else's server, which waits until one is in the region.

use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;
use bevy_symbios_texture::{TextureCache, TextureCacheKey};

use crate::pds::RoomRecord;

use super::material::{SurfaceBake, surface_bake_of};
use super::surface_bake::PendingSurfaceBakes;

/// How many bakes run at once. The web has four workers, and a bake that has
/// begun is not interrupted.
const AT_ONCE: usize = 2;
/// How many surfaces at most: half of what the cache keeps, so that the
/// region one is in keeps its own half.
const AT_MOST: usize = super::TEXTURE_CACHE_CAPACITY / 2;

/// The surfaces still to bake for one region.
pub(crate) struct TexturesAhead {
    /// The generators whose parts are still to be looked through, in the
    /// order they are placed.
    unread: VecDeque<String>,
    seen: HashSet<TextureCacheKey>,
    queue: VecDeque<SurfaceBake>,
    begun: usize,
}

impl TexturesAhead {
    pub(crate) fn of(record: &RoomRecord) -> Self {
        let mut named = HashSet::new();
        Self {
            unread: record
                .placements
                .iter()
                .filter_map(crate::pds::Placement::generator_ref)
                .filter(|name| named.insert((*name).to_owned()))
                .map(str::to_owned)
                .collect(),
            seen: HashSet::new(),
            queue: VecDeque::new(),
            begun: 0,
        }
    }

    /// One frame's worth: read one more generator, and begin what there is
    /// room for of those read so far - a village has hundreds, and reading
    /// them all first would take as long as the walk to the door. `busy` is
    /// whether the workers have something else to do.
    pub(crate) fn go_on(
        &mut self,
        record: &RoomRecord,
        pending: &mut PendingSurfaceBakes,
        cache: &TextureCache,
        busy: bool,
        now: f64,
        mut log: Option<&mut crate::diagnostics::SessionLog>,
    ) {
        if let Some(name) = self.unread.pop_front()
            && let Some(generator) = record.generators.get(&name)
        {
            self.read(generator);
        }
        if busy {
            return;
        }
        while self.begun < AT_MOST && pending.unasked() < AT_ONCE {
            let Some(bake) = self.queue.pop_front() else {
                return;
            };
            if cache.get_handles(&bake.key).is_none()
                && pending.begin_unasked(bake, now, log.as_deref_mut())
            {
                self.begun += 1;
            }
        }
    }

    /// Queue what `node` and everything below it wears.
    fn read(&mut self, node: &crate::pds::Generator) {
        for settings in crate::pds::material_finish::node_materials(&node.kind) {
            if let Some(bake) = surface_bake_of(settings)
                && self.seen.insert(bake.key.clone())
            {
                self.queue.push_back(bake);
            }
        }
        for child in &node.children {
            self.read(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::super::material::build_procedural_material;
    use super::super::surface_bake::poll_surface_bakes;
    use super::*;
    use crate::pds::{Generator, GeneratorKind, SovereignMaterialSettings, SovereignTextureConfig};
    use crate::weathered::WeatheredMaterial;

    fn wearing(texture: SovereignTextureConfig) -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            texture,
            ..Default::default()
        }
    }

    /// A region with one block for each of `textures`, each placed twice.
    fn region(textures: &[SovereignTextureConfig]) -> RoomRecord {
        let mut record = crate::seeded_defaults::build_room(3, "did:plc:dressed");
        record.generators.clear();
        record.placements.clear();
        for (n, texture) in textures.iter().enumerate() {
            let mut kind = GeneratorKind::default_cuboid();
            let common = kind.common_mut().expect("a block is a primitive");
            common.material = wearing(texture.clone());
            let name = format!("block{n}");
            record
                .generators
                .insert(name.clone(), Generator::from_kind(kind));
            for _ in 0..2 {
                record.placements.push(
                    serde_json::from_value(serde_json::json!({
                        "$type": "network.symbios.place.absolute",
                        "generator_ref": name,
                        "avoid_water_clearance": 0,
                    }))
                    .expect("a placement reads"),
                );
            }
        }
        record
    }

    /// What a region wears is baked with nobody asking for it, two at a time
    /// and never while the workers are busy; what it wears twice once, and a
    /// picture from the web not at all. A part built afterwards has its
    /// texture from its first frame.
    #[test]
    fn a_region_is_dressed_before_anybody_is_in_it() {
        bevy::tasks::AsyncComputeTaskPool::get_or_init(Default::default);
        let brick = SovereignTextureConfig::Brick(Default::default());
        let record = region(&[
            brick.clone(),
            brick.clone(),
            SovereignTextureConfig::None,
            SovereignTextureConfig::Referenced {
                source: crate::pds::SovereignAssetReference::Url {
                    url: "https://example.com/wall.png".into(),
                },
            },
            SovereignTextureConfig::Plank(Default::default()),
            SovereignTextureConfig::Shingle(Default::default()),
        ]);
        let mut world = World::new();
        world.init_resource::<Assets<WeatheredMaterial>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<PendingSurfaceBakes>();
        world.insert_resource(TextureCache::memory(8));
        let mut ahead = TexturesAhead::of(&record);
        let go_on = |world: &mut World, ahead: &mut TexturesAhead, busy: bool| {
            world.resource_scope(|world, mut pending: Mut<PendingSurfaceBakes>| {
                let cache = world.resource::<TextureCache>();
                ahead.go_on(&record, &mut pending, cache, busy, 0.0, None);
                pending.unasked()
            })
        };
        for _ in 0..10 {
            assert_eq!(
                go_on(&mut world, &mut ahead, true),
                0,
                "the workers are busy"
            );
        }
        assert_eq!(ahead.queue.len(), 3, "brick once, plank, shingle");
        assert_eq!(go_on(&mut world, &mut ahead, false), AT_ONCE);
        assert_eq!(
            go_on(&mut world, &mut ahead, false),
            AT_ONCE,
            "two at a time"
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while go_on(&mut world, &mut ahead, false) > 0 {
            assert!(std::time::Instant::now() < deadline, "never dressed");
            std::thread::sleep(std::time::Duration::from_millis(5));
            world.run_system_once(poll_surface_bakes).expect("it runs");
        }
        assert_eq!(ahead.begun, 3);

        let dressed = world
            .run_system_once(
                move |mut commands: Commands,
                      mut materials: ResMut<Assets<WeatheredMaterial>>,
                      mut images: ResMut<Assets<Image>>,
                      mut cache: ResMut<TextureCache>| {
                    let handle = build_procedural_material(
                        &mut commands,
                        &mut materials,
                        &mut images,
                        &mut cache,
                        &wearing(brick.clone()),
                        true,
                    );
                    let material = materials.get(&handle).expect("the material was added");
                    material.base.base_color_texture.is_some()
                },
            )
            .expect("the builder runs");
        assert!(dressed, "the wall was built bare");

        // The first bake waits for one part to be read, not for all of them.
        world.insert_resource(PendingSurfaceBakes::default());
        world.insert_resource(TextureCache::memory(8));
        let mut ahead = TexturesAhead::of(&record);
        assert_eq!(go_on(&mut world, &mut ahead, false), 1);
        assert!(!ahead.unread.is_empty(), "read in one frame");
    }
}
