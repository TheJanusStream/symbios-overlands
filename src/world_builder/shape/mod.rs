//! CGA Shape Grammar generator pipeline: geometry + material caches, stable
//! content hashes that invalidate them, the `build_shape_geometry` worker,
//! and the `spawn_shape_entity` dispatcher used by the room compiler.
//!
//! Shape grammars are the architecture-shaped sibling of the L-system
//! generator: instead of a stack-based turtle, the upstream
//! [`symbios_shape::Interpreter`] expands a queue of named rules into a flat
//! list of [`Terminal`] panels carrying a face-profiled cuboid scope. We bake
//! one unit-sized procedural mesh per `(profile, size)` pair and cache the
//! resulting per-terminal spawn list, so a `Placement::Scatter` with
//! `count = 100_000` re-uses the same baked terminals across every cell
//! instead of re-deriving the grammar 100 000 times on the main thread.
//!
//! How a grammar is derived ([`ShapeDef::derive`]) and how each terminal is
//! meshed and placed ([`ShapeDef::bake`]) is written once, here, and read
//! by two callers: the spawner, and the agent's z-fighting check, which
//! reaches it through [`GeneratorKind::shape_def`] so that what it checks is
//! what the world draws (#1503).
//!
//! An absolute placement may carry a seed of its own (#1505), and then every
//! Shape node of the tree it plants derives with that seed instead of its
//! own ([`ShapeDef::variant`]), so one generator stands in a street many
//! times with each copy drawing its own variety. The geometry cache keeps
//! one entry per node AND seed, so two copies drawn with different seeds
//! do not evict each other on every compile, and forgets a node's seeds no
//! placement draws any more when it next derives the node. It remembers a
//! seed with which the grammar draws nothing - up to
//! [`MAX_REMEMBERED_FAILURES`] of them in all - so that the node's grammar
//! status shows that error while the world draws the node with it,
//! whichever copy compiled last.
//!
//! A placement may also give named values every Shape node's grammar reads
//! (#1643): an absolute placement's `params`, or the variant an instance
//! set's copy draws. They are set on the interpreter as host attributes,
//! over the grammar's own `attr` or `const` of each name, and join the seed
//! in the cache's key ([`shape_variant_key`]): a seed with no values keys
//! as itself, so nothing that sets none moves.
//!
//! A node may list mesh ids as solid (#1506): each terminal with one of
//! them collides as the box of its scope, all of a node's in one compound
//! collider on the node's own entity ([`solid_collider`]).
//!
//! A node's terminals that tile their material are drawn merged, one mesh
//! per material in the node's frame with their UVs anchored to the node, so
//! neighbouring pieces continue one pattern and a building draws as many
//! meshes as it has materials (#1578, [`merge`]) - as far as the room's
//! bound on its merged meshes lets them ([`ShapeMeshCache::merge_room`]).
//! Colliders and the z-fighting check still read each terminal.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use avian3d::prelude::Collider;
use bevy::prelude::*;
use bevy_symbios_shape::cache::{
    MeshCacheKey, ProfileKey, ShapeMeshCache as UpstreamShapeMeshCache,
};
use bevy_symbios_shape::{mesh::build_profiled_mesh_with, transform::scope_to_transform};
use symbios_shape::grammar::{Statement, parse_statement};
use symbios_shape::{
    FaceProfile, Interpreter, Quat as SQuat, Scope, ShapeModel, Terminal, Vec3 as SVec3,
};

use crate::pds::instances::shape_variant_key;
use crate::pds::{
    Fp3, Generator, GeneratorKind, GrammarParams, Placement, RoomRecord, SovereignMaterialSettings,
};
use crate::weathered::{WeatheredMaterial, weathered};

use super::RoomEntity;
use super::compile::{SpawnCtx, budget_exceeded};
use super::generator_cache::{
    CachedBuild, GeneratorCache, GeometryHasher, part_material_fingerprint,
};
use super::grammar_budget::{
    Account, Cost, GrammarLedger, Paid, Reduced, STAND_IN_UNITS, TERMINAL_UNITS,
};
use super::material::spawn_procedural_material;

mod merge;
#[cfg(test)]
pub(crate) use merge::MERGE_ROOM_MAX_TERMINALS;
use merge::MergedPart;

/// Persistent cross-compile cache for shape generator material handles.
///
/// Mirrors [`super::lsystem::LSystemMaterialCache`] - a `Placement::Scatter`
/// with `count=100` over a Shape generator would otherwise allocate 100 fresh
/// materials and enqueue 100 identical foliage texture tasks for
/// each `Mat("...")` slot. The cache keys on `(generator_ref, slot_name)` and
/// reuses the handle whenever the fingerprint of the
/// `SovereignMaterialSettings` - and whether it weathers (#1686,
/// [`part_material_fingerprint`]) - is identical. GC + logout semantics come with
/// [`GeneratorCache`].
pub type ShapeMaterialCache = GeneratorCache<(String, String), Handle<WeatheredMaterial>>;

/// One pre-baked terminal: the world-relative transform produced by
/// `scope_to_transform`, the unit-sized procedural mesh handle (shared across
/// all terminals with the same `(profile, size)` triple), the optional
/// material name emitted by `Mat("...")` in the grammar, whether its
/// mesh id is listed solid (#1506), and whether it is drawn as part of one
/// of its node's merged meshes (#1578) rather than as its own.
#[derive(Clone, Debug)]
pub struct ShapeInstance {
    pub transform: Transform,
    pub mesh: Handle<Mesh>,
    pub material_id: Option<String>,
    pub solid: bool,
    pub merged: bool,
}

/// What a grammar draws, as the spawner caches it per node and seed: its
/// terminals in derivation order, the collider of those listed solid
/// (#1506, [`solid_collider`]), and the meshes its merged terminals are
/// drawn as, one per material (#1578, [`merge`]). Built once per variant:
/// every copy of it draws its meshes, and every copy that draws all of its
/// terminals collides as its collider.
#[derive(Debug, Default)]
pub struct ShapeBuild {
    pub instances: Vec<ShapeInstance>,
    pub solid: Option<Collider>,
    pub merged: Vec<MergedPart>,
    /// How many of its terminals would merge had the room's bound left room
    /// for them, where it did not (#1578): none merged then. Zero where
    /// they merged, or where none would.
    pub starved: usize,
    /// What it cost and how it was made to fit its budget (#2069).
    pub(crate) paid: Paid,
}

impl ShapeBuild {
    /// How many terminals its merged meshes draw.
    pub fn merged_terminals(&self) -> usize {
        self.merged.iter().map(|part| part.terminals).sum()
    }

    /// Whether it is what building it with `room` would make (#1578): merged
    /// where that room holds what it merges, unmerged where it is short.
    fn merges_with(&self, room: usize) -> bool {
        if self.starved > 0 {
            self.starved > room
        } else {
            self.merged_terminals() <= room
        }
    }
}

/// Persistent cross-compile cache for shape grammar geometry - what each
/// variant draws ([`ShapeBuild`]). Materials are orthogonal: the
/// per-instance `material_id` is resolved against [`ShapeMaterialCache`] at
/// spawn time.
///
/// Without this, a scatter placement with `count = 1000` referencing a
/// shape generator would re-parse every grammar line, re-seed the
/// interpreter, re-walk the derivation queue, and re-upload one fresh
/// `Handle<Mesh>` per terminal per scatter point on the main thread.
/// Because every scattered instance of the same generator shares an
/// identical model (only the parent transform varies), we derive,
/// interpret, and bake meshes **once** per `(generator_ref, geometry_hash)`
/// pair and reuse the resulting per-terminal handles across every spawn.
/// The list is an `Arc` so a cache HIT hands out an O(1) refcount bump
/// instead of deep-cloning the `Vec` (+ its per-instance `material_id`
/// Strings) on every scatter sample / grid cell (#636).
///
/// Keyed by the node's synthetic cache key AND the seed it derives with
/// (#1505): the node's own, or the seed of the absolute placement that
/// plants it. Keyed by the node alone, two placements of one generator with
/// seeds of their own would each find the other's derivation under the key,
/// miss on the hash and replace it, re-deriving both on every compile. The
/// end-of-job GC of a full compile retains the `(node, seed)` pairs the job
/// touched, so a variant no placement draws any more is dropped with it;
/// between full compiles, a miss forgets the node's variants no placement
/// of its root draws any more ([`Self::forget_undrawn`]), so a seed changed
/// through many values leaves no trail of them behind.
///
/// A variant whose grammar draws nothing is remembered too, by the same key
/// and hash, with its error: a node drawn with several seeds shows the
/// error of any of them the world still draws, whichever copy compiled
/// last ([`Self::failing_variant`]), so the other seeds' copies must know
/// of it. Held by node, so that a node that never failed is answered
/// without a look at any other's, and at most [`MAX_REMEMBERED_FAILURES`]
/// of them in all: a copy that draws nothing spawns nothing, so the room's
/// entity budget does not bound them. What a node that did fail answers is
/// kept until its failures or the placements change, so that a scatter of
/// it reads the placements once, not once for each copy.
#[derive(Resource, Default)]
pub struct ShapeMeshCache {
    /// Each variant's terminals, as it drew them: by node, then seed, with
    /// the geometry hash it drew them from.
    pub(super) builds: HashMap<String, HashMap<u64, Built>>,
    /// Each variant that drew nothing: by node, then seed, the geometry
    /// hash it failed at and its error as the editor's grammar forge shows
    /// it.
    pub(super) failures: HashMap<String, HashMap<u64, (u64, String)>>,
    /// How many variants `failures` holds, all nodes together.
    remembered_failures: usize,
    /// The seeds the room draws each generator's Shape nodes with, by the
    /// generator's name: read from the placements the first time after a
    /// plan that a node of it is derived while the cache holds it with
    /// another seed, and dropped by the next plan
    /// ([`Self::placements_changed`]), which every edit of the placements
    /// runs first. Read once, not once for each such node and copy: a
    /// world of a thousand seeded copies derives each node a thousand times.
    root_seeds: HashMap<String, Arc<RootSeeds>>,
    /// What [`Self::failing_variant`] answered for each node since its
    /// failures or the placements last changed: dropped for the node by
    /// every change of its failures, and for all of them by the next plan
    /// ([`Self::placements_changed`]).
    failing: HashMap<String, Failing>,
    /// The variants the room's own compile has drawn since its last full
    /// plan, each with the terminals its merged meshes draw, and those
    /// counts summed (#1578): what the room's bound on merged meshes reads
    /// ([`Self::merge_room`]). No avatar, preview or instance set's template
    /// is among them.
    room_drawn: HashMap<(String, u64), usize>,
    room_merged: usize,
    /// What the grammars being drawn cost (#2069), L-systems too: here
    /// because this cache is told when a world's compile starts over.
    pub(crate) grammars: GrammarLedger,
    /// How many remembered failures the copies that draw have had in view
    /// as they wrote their nodes' statuses ([`Self::failing_variant`]): for
    /// a test to see that a node looks at its own and no other's.
    #[cfg(test)]
    pub(super) failures_in_view: usize,
    /// How many placements [`Self::failing_variant`] has read to answer:
    /// for a test to see that a node's copies read them once between one
    /// change and the next.
    #[cfg(test)]
    pub(super) placements_in_view: usize,
}

/// What [`ShapeMeshCache::failing_variant`] answered for one node: the
/// generator it was asked under, the geometry hash of the node's own
/// settings it was asked with, and the answer.
struct Failing {
    root: String,
    own_hash: u64,
    error: Option<String>,
}

/// One variant's terminals, and the geometry hash it drew them from.
pub(super) type Built = CachedBuild<Arc<ShapeBuild>>;

/// At most this many variants that draw nothing are remembered (#1505):
/// one for every placement a room can hold. Past it a failure is kept
/// nowhere and derived again each time it is drawn, as every failure was
/// before seeds, and its node's status shows it only while it is the copy
/// compiled last.
pub(crate) const MAX_REMEMBERED_FAILURES: usize = crate::pds::sanitize::limits::MAX_PLACEMENTS;

/// The seeds a room draws one generator's Shape nodes with (#1505), and
/// the values it draws them with (#1643).
#[derive(Default)]
struct RootSeeds {
    /// Every key an absolute placement of the generator gives it a seed and
    /// no values for.
    given: HashSet<u64>,
    /// Whether a placement of it gives neither - a scatter, a grid, or an
    /// absolute placement with no seed - and so draws each node with its
    /// own.
    unseeded: bool,
    /// Each absolute placement's seed, if any, with the values it gives.
    valued: Vec<(Option<u64>, GrammarParams)>,
}

impl RootSeeds {
    /// The seeds `record`'s placements of the generator `root` draw it with.
    fn of(record: &RoomRecord, root: &str) -> Self {
        let mut seeds = Self::default();
        for placement in &record.placements {
            if placed_generator(placement) != Some(root) {
                continue;
            }
            match (placement.shape_seed(), placement.shape_params()) {
                (seed, Some(params)) => seeds.valued.push((seed, params.clone())),
                (Some(seed), None) => {
                    seeds.given.insert(seed);
                }
                (None, None) => seeds.unseeded = true,
            }
        }
        seeds
    }

    /// Whether a node of the generator whose own seed is `own` is drawn
    /// with the variant keyed `key` ([`shape_variant_key`]).
    fn draws(&self, own: u64, key: u64) -> bool {
        self.given.contains(&key)
            || (self.unseeded && key == own)
            || self
                .valued
                .iter()
                .any(|(seed, params)| shape_variant_key(seed.unwrap_or(own), params) == key)
    }
}

impl ShapeMeshCache {
    /// Drop every cached build and remembered failure, and the handles the
    /// builds pin. Called on logout so one session's builds don't outlive
    /// it (#625).
    pub fn clear(&mut self) {
        self.builds.clear();
        self.failures.clear();
        self.remembered_failures = 0;
        self.root_seeds.clear();
        self.failing.clear();
        self.room_replanned();
        self.grammars.clear();
    }

    /// Keep only the variants in `touched`: the end-of-job GC of a full
    /// compile, whose touch-set holds every variant the world draws.
    pub(crate) fn retain(&mut self, touched: &HashSet<(String, u64)>) {
        self.unnote_room_drawn(|key| !touched.contains(key));
        self.builds.retain(|node, seeds| {
            seeds.retain(|seed, _| touched.contains(&(node.clone(), *seed)));
            !seeds.is_empty()
        });
        self.failures.retain(|node, seeds| {
            seeds.retain(|seed, _| touched.contains(&(node.clone(), *seed)));
            !seeds.is_empty()
        });
        self.remembered_failures = self.failures.values().map(HashMap::len).sum();
        self.failing.clear();
    }

    /// Drop every variant of every node under `root` - the node itself and
    /// those keyed below it - and what is remembered of their failures: an
    /// instance set's template once its forms are baked (#1643).
    pub(crate) fn forget_under(&mut self, root: &str) {
        let under = |node: &str| {
            node.strip_prefix(root)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        };
        self.builds.retain(|node, _| !under(node));
        let mut forgotten = 0;
        self.failures.retain(|node, seeds| {
            let kept = !under(node);
            if !kept {
                forgotten += seeds.len();
            }
            kept
        });
        self.remembered_failures -= forgotten;
        self.failing.retain(|node, _| !under(node));
    }

    /// The room's placements are planned anew: the seeds each generator is
    /// drawn with, and what a node's failing seeds are, are read from them
    /// again when next asked for.
    pub(crate) fn placements_changed(&mut self) {
        self.root_seeds.clear();
        self.failing.clear();
    }

    /// `node`'s remembered failures changed: what it answered before is
    /// read again when next asked for.
    fn failures_changed(&mut self, node: &str) {
        self.failing.remove(node);
    }

    /// The seeds `record` draws the Shape nodes of the generator `root`
    /// with, as read since the last plan.
    fn seeds_of(&mut self, record: &RoomRecord, root: &str) -> Arc<RootSeeds> {
        if let Some(seeds) = self.root_seeds.get(root) {
            return Arc::clone(seeds);
        }
        let seeds = Arc::new(RootSeeds::of(record, root));
        self.root_seeds.insert(root.to_owned(), Arc::clone(&seeds));
        seeds
    }

    /// How many terminals the variant keyed `key` may merge where the room's
    /// own compile draws it (#1578): what the variants it has drawn since
    /// its last full plan, besides `key`'s own, leave of
    /// [`merge::MERGE_ROOM_MAX_TERMINALS`]. Counted from what the room
    /// draws, not from what the cache holds, so that neither what a world
    /// left before a travel, nor a preview or an avatar, takes any of it.
    pub(super) fn merge_room(&self, key: &(String, u64)) -> usize {
        let own = self.room_drawn.get(key).copied().unwrap_or(0);
        merge::MERGE_ROOM_MAX_TERMINALS.saturating_sub(self.room_merged - own)
    }

    /// The room's compile plans every placement anew (#1578): each variant
    /// it draws is judged again, against the room that the variants drawn
    /// before it leave, so that how a variant merges is the record's to say
    /// and not what was drawn before.
    pub(crate) fn room_replanned(&mut self) {
        self.room_drawn.clear();
        self.room_merged = 0;
        self.grammars.restart_room();
    }

    /// Whether the room's compile has drawn the variant `key` since its
    /// last full plan (#1578): judged then, it is drawn as it was.
    fn room_drew(&self, key: &(String, u64)) -> bool {
        self.room_drawn.contains_key(key)
    }

    /// The room's compile draws the variant `key`, whose merged meshes draw
    /// `terminals` (#1578).
    fn note_room_drawn(&mut self, key: &(String, u64), terminals: usize) {
        if let Some(noted) = self.room_drawn.get_mut(key) {
            self.room_merged = self.room_merged - *noted + terminals;
            *noted = terminals;
        } else {
            self.room_drawn.insert(key.clone(), terminals);
            self.room_merged += terminals;
        }
    }

    /// Forget that the room drew each variant `gone` names (#1578).
    fn unnote_room_drawn(&mut self, gone: impl Fn(&(String, u64)) -> bool) {
        let merged = &mut self.room_merged;
        self.room_drawn.retain(|key, terminals| {
            let kept = !gone(key);
            if !kept {
                *merged -= *terminals;
            }
            kept
        });
    }

    /// Note the room's compile drawing a variant keyed `key` whose merged
    /// meshes draw `terminals`: the room's other buildings, for a test.
    #[cfg(test)]
    pub(crate) fn hold_merged(&mut self, key: (String, u64), terminals: usize) {
        self.note_room_drawn(&key, terminals);
    }

    /// Whether a variant of `node` is held with a seed other than `seed`.
    fn holds_another(&self, node: &str, seed: u64) -> bool {
        fn another<V>(seeds: &HashMap<u64, V>, seed: u64) -> bool {
            seeds.len() > usize::from(seeds.contains_key(&seed))
        }
        self.builds
            .get(node)
            .is_some_and(|seeds| another(seeds, seed))
            || self
                .failures
                .get(node)
                .is_some_and(|seeds| another(seeds, seed))
    }

    /// Drop the variants of `node` whose seed `drawn` says the world no
    /// longer draws it with (#1505). The cache only holds a second copy of
    /// each build's handles - every spawned copy holds its own - so a
    /// variant forgotten while drawn would cost a derivation, never a hole
    /// in the world.
    fn forget_undrawn(&mut self, node: &str, drawn: impl Fn(u64) -> bool) {
        self.unnote_room_drawn(|(n, seed)| n == node && !drawn(*seed));
        if let Some(seeds) = self.builds.get_mut(node) {
            seeds.retain(|seed, _| drawn(*seed));
            if seeds.is_empty() {
                self.builds.remove(node);
            }
        }
        if let Some(seeds) = self.failures.get_mut(node) {
            let held = seeds.len();
            seeds.retain(|seed, _| drawn(*seed));
            let forgotten = held - seeds.len();
            if seeds.is_empty() {
                self.failures.remove(node);
            }
            if forgotten > 0 {
                self.remembered_failures -= forgotten;
                self.failures_changed(node);
            }
        }
    }

    /// The error of a seed `record` draws the Shape node `node` of the
    /// generator `root` with, when one of them draws nothing (#1505): what a
    /// copy of the node that draws writes as its grammar status in place of
    /// Ok. The seeds are, for each placement of `root`, the placement's own
    /// grammar seed or, under a scatter, a grid or an absolute placement
    /// with none, the node's own (`own`); each is read as it drew from the
    /// node's settings as they are now, so that a seed no placement draws
    /// any more, or a failure an edit has fixed since, is none. The first
    /// in the order of the placements. `drawn` is the seed and geometry hash
    /// of the copy that asks, whose settings are the node's own unless its
    /// placement's seed replaced the node's.
    ///
    /// A node that never failed is answered at once, without a look at any
    /// other node's failures. One that did reads the placements, and gives
    /// the answer it read again until its failures or the placements
    /// change: a scatter of it would read them once for every copy.
    fn failing_variant(
        &mut self,
        record: &RoomRecord,
        root: &str,
        node: &str,
        own: ShapeDef<'_>,
        drawn: (u64, u64),
    ) -> Option<String> {
        let failing = self.failures.get(node)?;
        #[cfg(test)]
        {
            self.failures_in_view += failing.len();
        }
        let own_hash = match drawn {
            (key, hash) if key == own.seed => hash,
            _ => shape_geometry_fingerprint(&own),
        };
        if let Some(known) = self.failing.get(node)
            && known.root == root
            && known.own_hash == own_hash
        {
            return known.error.clone();
        }
        #[cfg(test)]
        let mut read = 0;
        let error = record
            .placements
            .iter()
            .enumerate()
            .find_map(|(index, placement)| {
                #[cfg(test)]
                {
                    read += 1;
                }
                if placed_generator(placement) != Some(root) {
                    return None;
                }
                let seed = placement.shape_seed();
                let params = placement.shape_params();
                let def = own.variant(seed, params);
                let (hash, message) = failing.get(&def.key())?;
                let drew_from = if def.key() == own.seed {
                    own_hash
                } else {
                    shape_geometry_fingerprint(&def)
                };
                if *hash != drew_from {
                    return None;
                }
                Some(match (seed, params) {
                    (None, None) => message.clone(),
                    _ => format!("{}: {message}", drawn_by(index, seed, params)),
                })
            });
        #[cfg(test)]
        {
            self.placements_in_view += read;
        }
        self.failing.insert(
            node.to_owned(),
            Failing {
                root: root.to_owned(),
                own_hash,
                error: error.clone(),
            },
        );
        error
    }

    /// The grammar status of each Shape node of the generator `root` that
    /// is remembered to draw nothing with some seed, by the node's key: what
    /// a copy of it that draws writes with `record`'s placements
    /// ([`Self::failing_variant`]) (#1505). For a plan that finds a
    /// placement pointed away from `root`, which a status may name, to write
    /// them anew without building a copy of `root` - whose first copy left
    /// may be a scatter of thousands. A node with no failure remembered has
    /// no seed of a placement to name, and is left out.
    pub(crate) fn statuses_under(
        &mut self,
        record: &RoomRecord,
        root: &str,
    ) -> Vec<(String, Option<String>)> {
        let mut statuses = Vec::new();
        let Some(generator) = record.generators.get(root) else {
            return statuses;
        };
        let mut nodes: Vec<(&Generator, Vec<usize>)> = vec![(generator, Vec::new())];
        while let Some((node, path)) = nodes.pop() {
            nodes.extend(node.children.iter().enumerate().map(|(i, child)| {
                let mut below = path.clone();
                below.push(i);
                (child, below)
            }));
            let Some(own) = node.kind.shape_def() else {
                continue;
            };
            let key = super::compile::synthetic_cache_key(root, &path);
            if !self.failures.contains_key(&key) {
                continue;
            }
            let own_hash = shape_geometry_fingerprint(&own);
            let error = self.failing_variant(record, root, &key, own, (own.seed, own_hash));
            statuses.push((key, error));
        }
        statuses
    }

    /// What the variant `key` drew from the settings hashed `geometry_hash`,
    /// when it was drawn from them before: its terminals, or its error.
    fn drawn(&self, key: &(String, u64), geometry_hash: u64) -> Option<Drawn> {
        let (node, seed) = key;
        if let Some(built) = self.builds.get(node).and_then(|seeds| seeds.get(seed))
            && built.fingerprint == geometry_hash
        {
            return Some(Ok(built.value.clone()));
        }
        match self.failures.get(node).and_then(|seeds| seeds.get(seed)) {
            Some((hash, message)) if *hash == geometry_hash => Some(Err(message.clone())),
            _ => None,
        }
    }

    /// Remember what the variant `key` drew from the settings hashed
    /// `geometry_hash`, in place of anything it drew before; whether it is
    /// held now. A variant that drew nothing is not, once
    /// [`MAX_REMEMBERED_FAILURES`] others are.
    pub(super) fn remember(
        &mut self,
        key: (String, u64),
        geometry_hash: u64,
        drawn: &Drawn,
    ) -> bool {
        let (node, seed) = key;
        match drawn {
            Ok(built) => {
                if let Some(seeds) = self.failures.get_mut(&node)
                    && seeds.remove(&seed).is_some()
                {
                    self.remembered_failures -= 1;
                    if seeds.is_empty() {
                        self.failures.remove(&node);
                    }
                    self.failures_changed(&node);
                }
                self.builds.entry(node).or_default().insert(
                    seed,
                    CachedBuild {
                        fingerprint: geometry_hash,
                        value: built.clone(),
                    },
                );
                true
            }
            Err(message) => {
                if let Some(seeds) = self.builds.get_mut(&node) {
                    seeds.remove(&seed);
                    if seeds.is_empty() {
                        self.builds.remove(&node);
                    }
                }
                let held = self
                    .failures
                    .get(&node)
                    .is_some_and(|seeds| seeds.contains_key(&seed));
                if !held {
                    if self.remembered_failures >= MAX_REMEMBERED_FAILURES {
                        return false;
                    }
                    self.remembered_failures += 1;
                }
                self.failures_changed(&node);
                self.failures
                    .entry(node)
                    .or_default()
                    .insert(seed, (geometry_hash, message.clone()));
                true
            }
        }
    }
}

/// What one variant of a Shape node draws: its terminals, or the grammar's
/// error.
pub(super) type Drawn = Result<Arc<ShapeBuild>, String>;

/// The `GeneratorKind::Shape` payload, borrowed for the duration of one
/// build. Grouping it keeps the derivation entry points to a handful of
/// arguments now that the material map is a geometry input too (#939) -
/// these always travel together and always come from the same node.
#[derive(Clone, Copy)]
pub(crate) struct ShapeDef<'a> {
    grammar_source: &'a str,
    root_rule: &'a str,
    footprint: Fp3,
    seed: u64,
    /// The values a placement gives the grammar (#1643); `None` for none.
    params: Option<&'a GrammarParams>,
    materials: &'a HashMap<String, SovereignMaterialSettings>,
    round_meshes: &'a [String],
    solid_meshes: &'a [String],
}

impl GeneratorKind {
    /// This node's grammar, borrowed, when it is a [`GeneratorKind::Shape`].
    ///
    /// Written here rather than beside the enum because this module is
    /// private to the world builder: this is the one door into it, the one
    /// the spawner uses too, so a reader outside - the agent's z-fighting
    /// check (#1503) - derives and meshes a node's terminals exactly as the
    /// world does rather than through a copy that could drift.
    pub(crate) fn shape_def(&self) -> Option<ShapeDef<'_>> {
        let GeneratorKind::Shape {
            grammar_source,
            root_rule,
            footprint,
            seed,
            materials,
            round_meshes,
            solid_meshes,
        } = self
        else {
            return None;
        };
        Some(ShapeDef {
            grammar_source,
            root_rule,
            footprint: *footprint,
            seed: *seed,
            params: None,
            materials,
            round_meshes,
            solid_meshes,
        })
    }
}

/// A grammar that gave the world nothing to draw (#829).
pub(crate) struct Underived {
    /// What the editor's grammar forge shows, line-numbered where the
    /// parser knows the line.
    message: String,
    /// Whether the spawner logs it. A fault in the grammar's text or in its
    /// derivation is logged; a grammar with no rules, or with rules that
    /// emit no terminal, is not, as it never was.
    logged: bool,
    /// Whether it drew nothing because it was stopped: more pieces than a
    /// derivation may hold, or than were asked for.
    too_many: bool,
}

impl Underived {
    fn fault(message: String) -> Self {
        Self {
            message,
            logged: true,
            too_many: false,
        }
    }

    fn quiet(message: &str) -> Self {
        Self {
            message: message.to_string(),
            logged: false,
            too_many: false,
        }
    }

    /// Why the grammar drew nothing, as the editor's grammar forge shows
    /// it, as the agent's `room set` answers it (#1507), as a street
    /// building's check reports it (#1598), and as an instance set's
    /// section says of a variant that draws nothing (#1644).
    pub(crate) fn message(&self) -> &str {
        &self.message
    }
}

impl<'a> ShapeDef<'a> {
    /// This grammar as a placement with `seed` of its own draws it (#1505):
    /// `seed` in place of the node's own when there is one - REPLACED, not
    /// mixed in, so a placement whose seed is the node's own draws exactly
    /// what an unseeded placement draws - and the node's own when there is
    /// none. `params`, when there are any, are the values the grammar reads
    /// over its own (#1643).
    pub(crate) fn variant(self, seed: Option<u64>, params: Option<&'a GrammarParams>) -> Self {
        Self {
            seed: seed.unwrap_or(self.seed),
            params: params.filter(|params| !params.is_empty()),
            ..self
        }
    }

    /// The key this variant's derivation is cached under: its seed, or its
    /// seed and values hashed together where it has values (#1643).
    fn key(&self) -> u64 {
        self.params
            .map_or(self.seed, |params| shape_variant_key(self.seed, params))
    }

    /// Parse the multi-line grammar source line by line, populate the
    /// interpreter and derive the model from the node's footprint with the
    /// node's seed. `Err` on a parse or derive failure or an empty model.
    ///
    /// Mirrors the line-based authoring convention used by sibling editors
    /// (`symbios-ground-lab`): one *statement* per line, blank lines and
    /// `// …` lines ignored. A line that does not parse aborts the whole
    /// derivation - partial rule tables produce confusing terminal layouts
    /// that look like silent bugs in the grammar.
    ///
    /// Since symbios-shape 0.3 a line may also be an `attr` / `const` /
    /// `style` declaration, so a room's grammar can expose its own knobs and
    /// prosperity registers rather than hard-coding every dimension.
    pub(crate) fn derive(&self) -> Result<ShapeModel, Underived> {
        self.derive_within(usize::MAX)
    }

    /// [`Self::derive`], stopped at more than `pieces` terminals, or at the
    /// interpreter's own cap where that is lower.
    fn derive_within(&self, pieces: usize) -> Result<ShapeModel, Underived> {
        let mut interpreter = Interpreter::new();
        interpreter.max_terminals = interpreter.max_terminals.min(pieces);
        interpreter.seed = self.seed;

        let mut rule_count: u32 = 0;
        for (i, raw) in self.grammar_source.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }
            match parse_statement(line) {
                Ok(statement) => {
                    // Only productions count toward "has rules" - a grammar of
                    // pure declarations derives nothing.
                    let is_rule = matches!(statement, Statement::Rule(_));
                    if let Err(e) = interpreter.add_statement(statement) {
                        return Err(Underived::fault(format!("line {}: {}", i + 1, e)));
                    }
                    if is_rule {
                        rule_count += 1;
                    }
                }
                Err(e) => return Err(Underived::fault(format!("line {}: {}", i + 1, e))),
            }
        }

        if rule_count == 0 {
            return Err(Underived::quiet("grammar has no rules"));
        }
        // A placement's values, over the grammar's own (#1643).
        for (name, value) in self.params.into_iter().flat_map(GrammarParams::attrs) {
            interpreter.set_attr(name, value);
        }
        if !interpreter.has_rule(self.root_rule) {
            return Err(Underived::fault(format!(
                "root rule `{}` not defined in grammar",
                self.root_rule
            )));
        }

        let root_scope = Scope::new(
            SVec3::ZERO,
            SQuat::IDENTITY,
            SVec3::new(
                self.footprint.0[0] as f64,
                self.footprint.0[1] as f64,
                self.footprint.0[2] as f64,
            ),
        );

        let model = interpreter
            .derive(root_scope, self.root_rule)
            .map_err(|e| Underived {
                too_many: matches!(e, symbios_shape::ShapeError::CapacityOverflow),
                ..Underived::fault(format!("derivation error: {}", e))
            })?;

        if model.terminals.is_empty() {
            return Err(Underived::quiet(
                "grammar produced no geometry (no terminal shapes)",
            ));
        }
        Ok(model)
    }

    /// How the world draws `terminal`, one of this grammar's derived
    /// terminals: its profile, extents and UV and roundness choices, which
    /// make its unit mesh, and the transform that places that mesh in the
    /// node's frame.
    pub(crate) fn bake<'t>(&self, terminal: &'t Terminal) -> TerminalBake<'t> {
        let size = Vec3::new(
            terminal.scope.size.x as f32,
            terminal.scope.size.y as f32,
            terminal.scope.size.z as f32,
        );
        // Alpha cards must span their face exactly once; every other surface
        // tiles in world space (#939). The shape mesher's `stretch_uvs` is
        // the grammar-side equivalent of `UvMapping::Fit` on a prim `Plane`,
        // and without it a `Window` card on a 4 m wall repeats four times
        // instead of glazing it. Derived from the material rather than
        // registered by name so it cannot drift from the texture's own
        // clamp-vs-repeat sampling.
        let stretch_uvs = terminal
            .material
            .as_ref()
            .and_then(|m| self.materials.get(&m.id))
            .is_some_and(|s| s.texture.is_card());
        // Turned terminals (columns, silos, spires) bake as elliptical
        // prisms; the grammar still derived them as boxes, so splits and
        // occlusion are unaffected. Keyed on the mesh id emitted by
        // `I("...")` - a colonnade's shafts and its flat entablature
        // usually share one stone material.
        let round_segments = if self.round_meshes.contains(&terminal.mesh_id) {
            round_segments(size)
        } else {
            0
        };
        TerminalBake {
            profile: &terminal.face_profile,
            transform: scope_to_transform(&terminal.scope),
            size,
            stretch_uvs,
            round_segments,
        }
    }
}

/// One derived terminal as the world draws it: a unit mesh, and the
/// transform that stretches and places it.
pub(crate) struct TerminalBake<'t> {
    profile: &'t FaceProfile,
    /// Where the terminal's unit mesh sits in its node's frame: the scope's
    /// centre, turn and extents. A negative extent keeps its sign and
    /// mirrors the mesh.
    pub(crate) transform: Transform,
    size: Vec3,
    stretch_uvs: bool,
    round_segments: u32,
}

impl<'t> TerminalBake<'t> {
    /// This terminal with no more than `sides` sides where it is turned.
    fn with_sides(&self, sides: u32) -> TerminalBake<'t> {
        TerminalBake {
            round_segments: self.round_segments.min(sides),
            ..*self
        }
    }

    /// The key the spawner shares this terminal's mesh under: two terminals
    /// with the same key draw one mesh.
    pub(crate) fn cache_key(&self) -> MeshCacheKey {
        MeshCacheKey {
            profile: ProfileKey::from_profile(self.profile),
            size_x_bits: self.size.x.to_bits(),
            size_y_bits: self.size.y.to_bits(),
            size_z_bits: self.size.z.to_bits(),
            stretch_uvs: self.stretch_uvs,
            round_segments: self.round_segments,
        }
    }

    /// What drawing it is counted as (#2069): the triangles of its mesh, or
    /// a box's where that is more.
    fn units(&self) -> Cost {
        let turned = match self.profile {
            // A side is two triangles, and one in each cap.
            FaceProfile::Rectangle | FaceProfile::Taper(_) => 4 * u64::from(self.round_segments),
            // Both faces of a fan.
            FaceProfile::Polygon(corners) => 2 * corners.len() as u64,
            FaceProfile::Triangle { .. } | FaceProfile::Trapezoid { .. } => 0,
        };
        turned.max(TERMINAL_UNITS)
    }

    /// The terminal's unit mesh, as the spawner uploads it.
    pub(crate) fn mesh(&self) -> Mesh {
        build_profiled_mesh_with(
            self.profile,
            self.size,
            self.stretch_uvs,
            self.round_segments,
        )
    }
}

/// What solid a terminal's unit mesh draws, for a reader that asks where a
/// craft is rather than how she looks (the vehicle guards' touch helper).
#[cfg(test)]
pub(crate) enum TerminalSolid {
    /// A box whose upper end is narrower by this share.
    Block(f32),
    /// A prism of so many sides, its first corner toward +X, whose upper end
    /// is narrower by this share.
    Turned(f32, u32),
    /// A sheet cut to these corners across and up its scope, `0..1`, in the
    /// plane at half its depth.
    Sheet(Vec<Vec2>),
}

#[cfg(test)]
impl TerminalBake<'_> {
    /// The solid [`Self::mesh`] draws, in the same unit frame.
    pub(crate) fn solid(&self) -> TerminalSolid {
        let taper = match self.profile {
            FaceProfile::Rectangle => 0.0,
            FaceProfile::Taper(t) => (*t as f32).clamp(0.0, 1.0),
            FaceProfile::Triangle { peak_offset } => {
                let peak = Vec2::new((*peak_offset as f32).clamp(0.0, 1.0), 1.0);
                return TerminalSolid::Sheet(vec![Vec2::ZERO, Vec2::X, peak]);
            }
            FaceProfile::Trapezoid {
                top_width,
                offset_x,
            } => {
                let wide = (*top_width as f32).clamp(0.0, 1.0);
                let from = (*offset_x as f32).clamp(0.0, 1.0 - wide);
                let top = [Vec2::new(from + wide, 1.0), Vec2::new(from, 1.0)];
                return TerminalSolid::Sheet(vec![Vec2::ZERO, Vec2::X, top[0], top[1]]);
            }
            FaceProfile::Polygon(points) => {
                let points = points.iter().map(|p| Vec2::new(p.x as f32, p.y as f32));
                return TerminalSolid::Sheet(points.collect());
            }
        };
        if self.round_segments >= 3 {
            TerminalSolid::Turned(taper, self.round_segments)
        } else {
            TerminalSolid::Block(taper)
        }
    }
}

#[cfg(test)]
impl ShapeDef<'_> {
    /// Every triangle this grammar draws, in its node's frame.
    pub(crate) fn triangles(&self) -> Vec<[Vec3; 3]> {
        let model = self
            .derive()
            .unwrap_or_else(|e| panic!("a grammar that draws nothing: {}", e.message()));
        let mut out = Vec::new();
        for terminal in &model.terminals {
            let bake = self.bake(terminal);
            let mesh = bake.mesh();
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(at)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("a terminal's mesh has positions");
            };
            let at: Vec<Vec3> = at
                .iter()
                .map(|p| bake.transform.transform_point(Vec3::from_array(*p)))
                .collect();
            let corners: Vec<usize> = mesh.indices().expect("indexed").iter().collect();
            out.extend(corners.chunks(3).map(|c| [at[c[0]], at[c[1]], at[c[2]]]));
        }
        out
    }
}

#[cfg(all(test, unix))]
impl ShapeDef<'_> {
    /// Each terminal as the spawner builds it, in its order, through
    /// [`build_shape_geometry`] with a fresh mesh cache and asset store: the
    /// transform it is spawned with under its node, and its mesh's vertex
    /// positions. For tests that hold another reader of a grammar - the
    /// agent's z-fighting check - to what the world draws.
    pub(crate) fn spawned(&self) -> Result<Vec<(Transform, Vec<Vec3>)>, String> {
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();
        // Each terminal is read, so none is merged.
        let built =
            build_shape_geometry(self, "spawned", Some(0), Cost::MAX, &mut meshes, &mut cache)?;
        Ok(built
            .instances
            .iter()
            .map(|instance| {
                let mesh = meshes
                    .get(&instance.mesh)
                    .expect("the spawner's mesh handle resolves");
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("a terminal's mesh has positions");
                };
                let positions = positions.iter().map(|p| Vec3::from_array(*p)).collect();
                (instance.transform, positions)
            })
            .collect())
    }
}

/// The most sides a round terminal is drawn with, matching the upstream
/// plugin's default: fine enough that a silo reads as turned at walking
/// distance without multiplying the vertex count of a dense colonnade.
const ROUND_SEGMENTS: u32 = 24;

/// The fewest: under this a tube reads as a bar.
const ROUND_SEGMENTS_MIN: u32 = 8;

/// How far a round terminal's flat sides may lie inside the ellipse they
/// stand for (m), before it is given more of them.
const ROUND_SLACK_M: f64 = 0.015;

/// How many sides a round terminal of `size` is drawn with (#972): the
/// fewest that keep every side within [`ROUND_SLACK_M`] of its ellipse, so
/// that a tooth does not cost what a silo does. Always a multiple of four,
/// so the prism still reaches all four sides of its scope, which is what a
/// grammar seats its neighbours on.
fn round_segments(size: Vec3) -> u32 {
    let (a, b) = (f64::from(size.x.abs()) / 2.0, f64::from(size.z.abs()) / 2.0);
    // The side whose middle is seen at `mid` from the centre, of `n` alike:
    // its distance from the ellipse. The furthest is one at an end of the
    // longer axis.
    let slack = |n: u32| {
        let half = std::f64::consts::PI / f64::from(n);
        let (long, short) = (a.max(b), a.min(b));
        let run = (long * half.sin()).hypot(short * half.cos());
        if run > 0.0 {
            (1.0 - half.cos()) * long * short / run
        } else {
            0.0
        }
    };
    (ROUND_SEGMENTS_MIN..ROUND_SEGMENTS)
        .step_by(4)
        .find(|&n| slack(n) <= ROUND_SLACK_M)
        .unwrap_or(ROUND_SEGMENTS)
}

/// Stable content hash of the geometry-affecting fields of a
/// `GeneratorKind::Shape`. Material *settings* are deliberately excluded
/// because those are applied per-spawn on top of a shared mesh list (see
/// [`ShapeMaterialCache`]) - but which slots are alpha cards is not a
/// setting, it is a geometry input, so that much is folded in (#939). Each
/// `Fp3` axis is hashed via its fixed-point wire form so NaN/denormal
/// floats can't destabilise the key across compile passes.
fn shape_geometry_fingerprint(def: &ShapeDef<'_>) -> u64 {
    let mut h = GeometryHasher::new();
    h.field(def.grammar_source);
    h.field(def.root_rule);
    h.field(def.seed);
    h.fp(def.footprint.0[0]);
    h.fp(def.footprint.0[1]);
    h.fp(def.footprint.0[2]);
    // Which slots are alpha cards *is* a geometry input (#939): a card's
    // face meshes with UVs stretched into 0..1 instead of tiled in world
    // space. Only the card-ness enters the hash, not the settings - colour
    // and roughness edits must still reuse the baked mesh list. Sorted so
    // `HashMap` iteration order can't destabilise the key across compiles.
    let mut cards: Vec<&str> = def
        .materials
        .iter()
        .filter(|(_, s)| s.texture.is_card())
        .map(|(name, _)| name.as_str())
        .collect();
    cards.sort_unstable();
    for name in cards {
        h.field(name);
    }
    // Which terminals are turned is a geometry input too - a round shaft
    // and a square pier of identical size are different meshes. Sorted so
    // a re-ordered list reuses the same bake.
    let mut round: Vec<&str> = def.round_meshes.iter().map(String::as_str).collect();
    round.sort_unstable();
    for name in round {
        h.field(name);
    }
    // Which terminals are solid is held in the cached spawn list (#1506),
    // so it keys the list as the geometry does. Tagged and counted, so no
    // id can be read as a round one; left out when empty, so a node with
    // none keeps the key it had.
    if !def.solid_meshes.is_empty() {
        let mut solid: Vec<&str> = def.solid_meshes.iter().map(String::as_str).collect();
        solid.sort_unstable();
        h.field("solid_meshes");
        h.field(solid.len() as u64);
        for name in solid {
            h.field(name);
        }
    }
    // A placement's values draw other geometry (#1643): tagged and counted
    // as the solid ids are, and left out when there are none, so every node
    // drawn without them keeps the key it had.
    if let Some(params) = def.params {
        h.field("params");
        h.field(params.0.len() as u64);
        for (name, value) in params.wire() {
            h.field(name);
            h.field(value);
        }
    }
    h.finish()
}

// Mesh dedup keys (`MeshCacheKey`, `ProfileKey`) and the cross-spawn
// [`UpstreamShapeMeshCache`] resource live in `bevy_symbios_shape::cache` -
// importing them at the top of this module keeps mesh handle reuse
// consistent across every consumer of the shape grammar.

/// Derive the grammar ([`ShapeDef::derive`]) and return a flat list of
/// [`ShapeInstance`]s ready to spawn, each terminal meshed and placed by
/// [`ShapeDef::bake`], with the collider of those listed solid and the
/// meshes the terminals that tile their material are merged into, if no
/// more than `room` of them would merge ([`merge`], #1578): `None` for a
/// build that is not the room's own, which no such bound holds and whose
/// turned terminals merge as well ([`merge::merging`]). `Err` (the
/// grammar error, line-numbered where the parser knows one) on parse /
/// derive failure or empty output so the caller can skip the spawn and
/// surface the message in the editor (#829); a fault in the grammar's text
/// or its derivation is also `warn!`-logged, naming the node as `label`
/// does. A grammar that would cost more than `allowed` is drawn with fewer
/// sides to its turned terminals, and one that still would as a plain box
/// ([`super::grammar_budget`], #2069).
fn build_shape_geometry(
    def: &ShapeDef<'_>,
    label: &str,
    room: Option<usize>,
    allowed: Cost,
    meshes: &mut Assets<Mesh>,
    upstream_cache: &mut UpstreamShapeMeshCache,
) -> Result<ShapeBuild, String> {
    let most_pieces = usize::try_from(allowed / TERMINAL_UNITS).unwrap_or(usize::MAX);
    let model = match def.derive_within(most_pieces) {
        Ok(model) => model,
        // Deriving as far as it got was paid for with all there was.
        Err(underived) if underived.too_many => {
            return Ok(stand_in(def, allowed, allowed, meshes, upstream_cache));
        }
        Err(underived) => {
            if underived.logged {
                warn!("Shape `{}` {}", label, underived.message);
            }
            return Err(underived.message);
        }
    };
    let bakes: Vec<TerminalBake<'_>> = model.terminals.iter().map(|t| def.bake(t)).collect();
    let cost = |sides: u32| -> Cost {
        bakes
            .iter()
            .map(|bake| bake.with_sides(sides).units())
            .sum()
    };
    let of = bakes
        .iter()
        .map(|bake| bake.round_segments)
        .max()
        .unwrap_or(0);
    // Halved until it fits, and never past the roundest that is a box.
    let mut sides = of;
    while sides > 4 && cost(sides) > allowed {
        sides = (sides / 2).max(4);
    }
    let paid = Paid {
        cost: cost(sides),
        given: allowed,
        reduced: (sides < of).then_some(Reduced::Sides { sides, of }),
    };
    if paid.cost > allowed {
        return Ok(stand_in(
            def,
            paid.cost.min(allowed),
            allowed,
            meshes,
            upstream_cache,
        ));
    }

    // Dedupe meshes through the upstream `ShapeMeshCache` resource so two
    // different generators that produce terminals with the same
    // `(profile, size)` triple share the same `Handle<Mesh>` - a 1000-window
    // facade allocates one window mesh, not 1000, AND a second building
    // generator with the same window pattern reuses the existing handle
    // instead of uploading a duplicate.
    let mut instances = Vec::with_capacity(model.terminals.len());
    let mut merging = Vec::with_capacity(model.terminals.len());
    for (terminal, bake) in model.terminals.iter().zip(&bakes) {
        let bake = bake.with_sides(sides);
        let mesh = upstream_cache.get_or_insert_with(bake.cache_key(), || meshes.add(bake.mesh()));
        merging.push(merge::merging(
            bake.stretch_uvs,
            bake.round_segments,
            room.is_some(),
        ));
        instances.push(ShapeInstance {
            transform: bake.transform,
            mesh,
            material_id: terminal.material.as_ref().map(|m| m.id.clone()),
            solid: def.solid_meshes.contains(&terminal.mesh_id),
            merged: false,
        });
    }
    let (merged, starved) =
        merge::merge(&mut instances, &merging, room.unwrap_or(usize::MAX), meshes);
    let solid = solid_collider(&instances);

    Ok(ShapeBuild {
        instances,
        solid,
        merged,
        starved,
        paid,
    })
}

/// What a Shape grammar costs drawn as it is written; `None` where it draws
/// nothing.
#[cfg(test)]
pub(super) fn whole_cost(
    kind: &GeneratorKind,
    seed: Option<u64>,
    params: Option<&crate::pds::GrammarParams>,
) -> Option<Cost> {
    let def = kind.shape_def()?.variant(seed, params);
    let model = def.derive().ok()?;
    Some(
        model
            .terminals
            .iter()
            .map(|terminal| def.bake(terminal).units())
            .sum(),
    )
}

/// The plain box a grammar is drawn as when nothing of it fits: its
/// footprint, up to its shorter side where it is a flat plot. It is no wall,
/// as nobody can tell what of it would have been.
fn stand_in(
    def: &ShapeDef<'_>,
    cost: Cost,
    given: Cost,
    meshes: &mut Assets<Mesh>,
    upstream_cache: &mut UpstreamShapeMeshCache,
) -> ShapeBuild {
    let [across, high, deep] = def.footprint.0;
    let high = if high > 0.0 {
        high
    } else {
        across.min(deep).min(MAX_SOLID_M)
    };
    let bake = TerminalBake {
        profile: &FaceProfile::Rectangle,
        transform: Transform {
            translation: Vec3::new(across, high, deep) / 2.0,
            rotation: Quat::IDENTITY,
            scale: Vec3::new(across, high, deep),
        },
        size: Vec3::new(across, high, deep),
        stretch_uvs: false,
        round_segments: 0,
    };
    ShapeBuild {
        instances: vec![ShapeInstance {
            transform: bake.transform,
            mesh: upstream_cache.get_or_insert_with(bake.cache_key(), || meshes.add(bake.mesh())),
            material_id: None,
            solid: false,
            merged: false,
        }],
        paid: Paid {
            cost: cost.max(STAND_IN_UNITS).min(given),
            given,
            reduced: Some(Reduced::StandIn),
        },
        ..ShapeBuild::default()
    }
}

/// Resolve (and cache) a part's material handle for a given material
/// slot name. A `None` slot or a slot that has no entry in the generator's
/// `materials` map both fall through to a shared default handle keyed by
/// the sentinel `""` slot name, so 1000 unmapped terminals share one
/// fallback material instead of allocating 1000.
fn resolve_material_handle(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    generator_ref: &str,
    materials: &HashMap<String, SovereignMaterialSettings>,
    slot_name: Option<&str>,
) -> Handle<WeatheredMaterial> {
    const FALLBACK_SENTINEL_HASH: u64 = u64::MAX;
    let lookup = slot_name.and_then(|n| materials.get(n).map(|s| (n.to_string(), s)));
    match lookup {
        Some((name, settings)) => {
            let key = (generator_ref.to_string(), name);
            let hash = part_material_fingerprint(settings, ctx.weathers);
            ctx.shape_material_touched.insert(key.clone());
            match ctx.shape_material_cache.get_if(&key, hash) {
                Some(handle) => handle,
                None => {
                    let handle = spawn_procedural_material(ctx, settings);
                    ctx.shape_material_cache.insert(key, hash, handle.clone());
                    handle
                }
            }
        }
        None => {
            // Use the empty slot name as a stable cache key for the shared
            // fallback. Without this, every unmapped terminal in a 100k
            // scatter allocates its own default material.
            let key = (generator_ref.to_string(), String::new());
            ctx.shape_material_touched.insert(key.clone());
            match ctx
                .shape_material_cache
                .get_if(&key, FALLBACK_SENTINEL_HASH)
            {
                Some(handle) => handle,
                None => {
                    let h = ctx
                        .materials
                        .add(weathered(StandardMaterial::default(), ctx.weathers));
                    ctx.shape_material_cache
                        .insert(key, FALLBACK_SENTINEL_HASH, h.clone());
                    h
                }
            }
        }
    }
}

pub(super) fn spawn_shape_entity(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    kind: &GeneratorKind,
    generator_ref: &str,
    // This node's path under its root, so its grammar status files under
    // the node rather than the tree (#1250 f84).
    path: &[usize],
    transform: Transform,
) -> Option<Entity> {
    let own = kind.shape_def()?;
    // The seed of the absolute placement being compiled, when it names one,
    // replaces the node's own (#1505); its values, or those of the instance
    // set's variant being grown, are read over the grammar's own (#1643).
    let placement_seed = ctx.placement_shape_seed();
    let def = own.variant(placement_seed, ctx.placement_shape_params());

    // Reuse cached geometry when the geometry-affecting settings are
    // unchanged. A scatter placement with count=1000 would otherwise
    // re-derive the grammar and re-bake every terminal mesh on every spawn.
    // One entry per node and variant, so each placement's variant keeps its
    // own (#1505).
    let key = (generator_ref.to_string(), def.key());
    let geometry_hash = shape_geometry_fingerprint(&def);
    // What it may merge (#1578). The room's own compile merges no more than
    // its bound leaves room for, and judges a variant the first time it
    // draws it after a full plan: a build cached with more room or less than
    // it has now is built again, so that a variant once refused merges when
    // there is room again and one that no longer fits is drawn unmerged. An
    // avatar, a preview and an instance set's template merge as far as
    // their nodes' own cap lets them, their turned terminals too.
    let room_compile = !ctx.avatar_mode;
    let room = room_compile.then(|| ctx.shape_mesh_cache.merge_room(&key));
    let judged = !room_compile || ctx.shape_mesh_cache.room_drew(&key);
    // And what it may cost (#2069), which a build is held to whoever draws it.
    let account = Account::of(ctx, generator_ref, path.len(), key.1);
    let allowed = account.allowance(ctx);
    let cached = ctx
        .shape_mesh_cache
        .drawn(&key, geometry_hash)
        .filter(|drawn| match drawn {
            Ok(build) => {
                build.paid.still_holds(allowed)
                    && (judged || room.is_none_or(|room| build.merges_with(room)))
            }
            // A grammar that draws nothing draws nothing with any room.
            Err(_) => true,
        });
    let (drawn, held) = match cached {
        // Drawn from these very settings before: derived cleanly then, or
        // drew nothing, as it would again.
        Some(drawn) => (drawn, true),
        None => {
            // The node's variants the world no longer draws go first, so a
            // seed changed through many values leaves none of them behind
            // until a full compile (#1505).
            if ctx.shape_mesh_cache.holds_another(&key.0, key.1) {
                forget_undrawn(ctx, &key.0, own.seed, key.1);
            }
            // A variant's failure names the placement and the seed it was
            // drawn with, or a grammar that derives with its own seed would
            // show an error nothing in it explains.
            let label = match (placement_seed, def.params) {
                (None, None) => generator_ref.to_string(),
                (seed, params) => format!(
                    "{generator_ref} ({})",
                    drawn_by(ctx.placement_index, seed, params)
                ),
            };
            let drawn: Drawn = build_shape_geometry(
                &def,
                &label,
                room,
                allowed,
                ctx.meshes,
                ctx.upstream_shape_mesh_cache,
            )
            .map(Arc::new);
            // A grammar rejected, a root rule missing or an empty model is
            // remembered as well, under the hash it failed at: an edit that
            // fixes it changes the hash, so it is derived afresh rather
            // than a stale result reused (#829), and until then every copy
            // of the node knows this seed fails (`failing_variant`) - up to
            // `MAX_REMEMBERED_FAILURES` of them.
            let held = ctx
                .shape_mesh_cache
                .remember(key.clone(), geometry_hash, &drawn);
            (drawn, held)
        }
    };
    let paid = drawn.as_ref().ok().map(|build| build.paid.clone());
    ctx.shape_mesh_cache
        .grammars
        .charge(&account, paid.as_ref().map_or(0, |paid| paid.cost));
    if room_compile {
        let terminals = drawn.as_ref().map_or(0, |build| build.merged_terminals());
        ctx.shape_mesh_cache.note_room_drawn(&key, terminals);
    }
    // What the end-of-job GC keeps: every variant the cache holds that this
    // job drew, and no other, so the set is bounded as the cache is.
    if held && !ctx.shape_mesh_touched.contains(&key) {
        ctx.shape_mesh_touched.insert(key);
    }

    // The node's grammar status, which the editor's grammar forge shows
    // (#829), covers every seed the world draws the node with (#1505). A
    // copy that draws records Ok - so a fixed-then-unchanged grammar leaves
    // no stale error behind - unless another seed the world draws it with
    // fails, whose error it records instead: whichever copy compiled last,
    // the status shows a failure as long as the world draws it.
    let error = match &drawn {
        Err(message) => Some(match (placement_seed, def.params) {
            (None, None) => message.clone(),
            (seed, params) => format!("{}: {message}", drawn_by(ctx.placement_index, seed, params)),
        }),
        Ok(_) => failing_variant(ctx, generator_ref, own, (def.key(), geometry_hash)),
    };
    match error {
        Some(error) => ctx.record_grammar_status(generator_ref, path, Some(error)),
        None => {
            let reduced = paid.as_ref().and_then(|paid| paid.reduced.as_ref());
            ctx.record_grammar_drawn(&account, generator_ref, path, reduced);
        }
    }
    let build = drawn.ok()?;

    // Parent every terminal under a single transform so the placement's
    // rotation/position anchors the whole building as a unit. Avatar
    // mode skips the `RoomEntity` tag for the same reason as the
    // lsystem spawner - see `world_builder::lsystem::spawn_lsystem_entity`.
    let parent = if ctx.avatar_mode {
        ctx.commands.spawn((transform, Visibility::default())).id()
    } else {
        ctx.commands
            .spawn((
                transform,
                Visibility::default(),
                RoomEntity,
                super::PlacementUnit(ctx.placement_index),
            ))
            .id()
    };

    // Each mesh drawn is a real ECS entity, so it contributes to the
    // room-wide spawn budget. Without this, a record can put a high-count
    // `Scatter` over a Shape grammar that derives thousands of terminals -
    // the per-generator-node accounting in `spawn_generator` would only
    // charge one per scatter point regardless of terminal count, blowing
    // past `MAX_ROOM_ENTITIES` and OOMing the ECS. The merged meshes first,
    // one entity each for all their terminals (#1578), then each terminal
    // drawn as its own.
    let parts = build
        .merged
        .iter()
        .map(|part| (&part.mesh, part.material_id.as_deref(), Transform::IDENTITY))
        .chain(
            build
                .instances
                .iter()
                .filter(|instance| !instance.merged)
                .map(|instance| {
                    (
                        &instance.mesh,
                        instance.material_id.as_deref(),
                        instance.transform,
                    )
                }),
        );
    let (mut drawn, mut whole) = (0, true);
    for (mesh, material_id, local) in parts {
        if budget_exceeded(*ctx.entities_spawned, ctx.budget_warned) {
            whole = false;
            break;
        }
        drawn += 1;
        let material = resolve_material_handle(ctx, generator_ref, def.materials, material_id);
        // NB: no `RoomEntity` marker on child meshes - see the lsystem
        // spawner for the rationale (recursive despawn from the parent
        // covers them; double-marking cascades into "entity despawned"
        // warnings during room rebuilds).
        let child = ctx
            .commands
            .spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material), local))
            .id();
        ctx.commands.entity(parent).add_child(child);
        // A scattered copy's part takes its draw distance (#1480).
        ctx.note_part(child, mesh, &local);
        *ctx.entities_spawned = ctx.entities_spawned.saturating_add(1);
    }
    // The solid terminals' collider (#1506), of the terminals drawn: past
    // the budget, a terminal that is not drawn is no wall either. Not on
    // an avatar, whose locomotion preset's chassis is its only body - as a
    // solid primitive's collider is not - nor on a building that turns, or
    // hangs below a part that does (#1604).
    let collider = if whole {
        build.solid.clone()
    } else {
        solid_collider(&drawn_terminals(&build, drawn))
    };
    if !ctx.avatar_mode
        && !ctx.spinning
        && let Some(collider) = collider
    {
        ctx.commands.entity(parent).insert(collider);
    }

    Some(parent)
}

/// A solid terminal whose box reaches past this, in extent or in distance
/// from its node, is left without a collider (m): symbios-shape bounds a
/// scope's size only by its being finite, and an extent that overflows
/// `f32` must not reach the physics.
const MAX_SOLID_M: f32 = 4096.0;

/// The 12 triangles of a box whose corner `i` lies on the `+x` side where
/// bit 0 of `i` is set, `+y` for bit 1 and `+z` for bit 2, each wound
/// counter-clockwise seen from outside.
const BOX_TRIANGLES: [[u32; 3]; 12] = [
    [0, 4, 6],
    [0, 6, 2],
    [1, 3, 7],
    [1, 7, 5],
    [0, 1, 5],
    [0, 5, 4],
    [2, 6, 7],
    [2, 7, 3],
    [0, 2, 3],
    [0, 3, 1],
    [4, 5, 7],
    [4, 7, 6],
];

/// The collider of the solid terminals among `instances` (#1506), in their
/// node's frame: each the box of its scope - the transform its unit mesh is
/// drawn with, whose scale is the scope's extents (a mirrored one's taken
/// unsigned, a flat one's the millimetre `scope_to_transform` gives it) -
/// all in one compound. `None` when none is solid. A terminal whose box is
/// not finite, or reaches past [`MAX_SOLID_M`], is left out.
///
/// One compound on the node's own entity, not one collider on each
/// terminal's: avian finds the body a collider belongs to - the
/// placement's static anchor - by walking up from the collider when the
/// collider gains its parent (#1453), and the node is hung under its own
/// parent only after its terminals are spawned under it, so a terminal's
/// walk would stop at the node. The node's own collider walks the whole
/// chain when the node is hung, as a solid primitive's does.
///
/// avian scales a compound by its entity's scale - the node's, under all
/// its parents' - one piece at a time along each piece's own axes. That is
/// exact for a box the scope leaves unturned, which is kept a box; a turned
/// one (a wall `Comp(Faces)` hands out, a roof's slope) is given as the
/// convex solid of its eight corners in the node's frame, which a scale
/// along the node's axes moves exactly as it moves the mesh. Given as a box
/// turned in the compound, a node scaled 2 x 1 x 1 stretched its side
/// walls' colliders along their own length: invisible walls past the
/// building's ends.
pub(crate) fn solid_collider(instances: &[ShapeInstance]) -> Option<Collider> {
    let pieces: Vec<(Vec3, Quat, Collider)> = instances
        .iter()
        .filter(|instance| instance.solid)
        .filter_map(|instance| {
            let Transform {
                translation,
                rotation,
                scale,
            } = instance.transform;
            let extents = scale.abs();
            let sound = translation.is_finite()
                && rotation.is_finite()
                && extents.is_finite()
                && translation.abs().max_element() <= MAX_SOLID_M
                && extents.max_element() <= MAX_SOLID_M;
            if !sound {
                return None;
            }
            let as_box = || {
                (
                    translation,
                    rotation,
                    Collider::cuboid(extents.x, extents.y, extents.z),
                )
            };
            if rotation.abs_diff_eq(Quat::IDENTITY, 1.0e-6) {
                return Some(as_box());
            }
            let half = extents * 0.5;
            let corners: Vec<Vec3> = (0..8)
                .map(|i| {
                    let side = |bit: u32| if i & bit == 0 { -1.0 } else { 1.0 };
                    translation + rotation * (half * Vec3::new(side(1), side(2), side(4)))
                })
                .collect();
            // A box's own faces, so no hull is searched for: a search
            // merges a slab's two faces when they lie a millimetre apart.
            Some(
                avian3d::parry::shape::SharedShape::convex_mesh(corners, &BOX_TRIANGLES)
                    .map(|solid| (Vec3::ZERO, Quat::IDENTITY, Collider::from(solid)))
                    .unwrap_or_else(as_box),
            )
        })
        .collect();
    (!pieces.is_empty()).then(|| Collider::compound(pieces))
}

/// The terminals of `build` drawn when the room's budget let only its first
/// `drawn` meshes spawn: its merged meshes first, each drawing all of its
/// material's merged terminals, then its own terminals in order.
fn drawn_terminals(build: &ShapeBuild, drawn: usize) -> Vec<ShapeInstance> {
    let merged = &build.merged[..drawn.min(build.merged.len())];
    let own = drawn.saturating_sub(build.merged.len());
    build
        .instances
        .iter()
        .filter(|instance| {
            instance.merged
                && merged
                    .iter()
                    .any(|part| part.material_id == instance.material_id)
        })
        .chain(
            build
                .instances
                .iter()
                .filter(|instance| !instance.merged)
                .take(own),
        )
        .cloned()
        .collect()
}

/// How a grammar error names the copy that drew it (#1505): by its
/// placement's index and the seed that placement gave it, or the values
/// (#1643).
fn drawn_by(placement: usize, seed: Option<u64>, params: Option<&GrammarParams>) -> String {
    match (seed, params.is_some()) {
        (Some(seed), false) => format!("with placement #{placement}'s seed {seed}"),
        (Some(seed), true) => format!("with placement #{placement}'s seed {seed} and values"),
        (None, _) => format!("with placement #{placement}'s values"),
    }
}

/// Forget the variants of the Shape node `node`, whose own seed is `own`,
/// that the world no longer draws (#1505): an avatar draws the node with
/// its own seed alone, a template of an instance set with its variant's
/// alone (#1643) - `drawing`, the key of the variant being drawn - and a
/// room with the seed each placement of the node's root gives it, or its
/// own where a placement gives none.
fn forget_undrawn(ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>, node: &str, own: u64, drawing: u64) {
    if ctx.avatar_mode {
        let kept = if ctx.shape_variant.is_some() {
            drawing
        } else {
            own
        };
        ctx.shape_mesh_cache.forget_undrawn(node, |key| key == kept);
        return;
    }
    let Some(root) = ctx
        .record
        .placements
        .get(ctx.placement_index)
        .and_then(placed_generator)
    else {
        return;
    };
    let seeds = ctx.shape_mesh_cache.seeds_of(ctx.record, root);
    ctx.shape_mesh_cache
        .forget_undrawn(node, |key| seeds.draws(own, key));
}

/// The generator `placement` places.
fn placed_generator(placement: &Placement) -> Option<&str> {
    placement.generator_ref()
}

/// [`ShapeMeshCache::failing_variant`] for a copy of the Shape node `node`
/// that draws, spawned with the seed and geometry hash `drawn`; `own` is the
/// node as its own settings draw it. Its root is the generator the unit
/// being compiled places. None for an avatar, which draws the node's own
/// seed alone.
fn failing_variant(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    node: &str,
    own: ShapeDef<'_>,
    drawn: (u64, u64),
) -> Option<String> {
    if ctx.avatar_mode {
        return None;
    }
    let record = ctx.record;
    let root = record
        .placements
        .get(ctx.placement_index)
        .and_then(placed_generator)?;
    ctx.shape_mesh_cache
        .failing_variant(record, root, node, own, drawn)
}

#[cfg(test)]
mod grammar_error_tests {
    use super::*;

    /// #829: shape-grammar failures surface as `Err` with the message the
    /// editor forge renders - line-numbered parse errors, a named missing
    /// root rule, and the no-rules case.
    #[test]
    fn shape_grammar_errors_surface_as_results() {
        // A bare asset store suffices - the error paths never reach the
        // mesh-baking stage that would populate it.
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();

        let err = build_shape_geometry(
            &ShapeDef {
                grammar_source: "",
                root_rule: "Root",
                footprint: Fp3([8.0, 8.0, 8.0]),
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: &[],
                solid_meshes: &[],
            },
            "test_gen",
            Some(0),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .expect_err("empty grammar must be rejected");
        assert!(err.contains("no rules"), "{err}");

        let err = build_shape_geometry(
            &ShapeDef {
                grammar_source: "House --> Extrude(10) Body",
                root_rule: "Root",
                footprint: Fp3([8.0, 8.0, 8.0]),
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: &[],
                solid_meshes: &[],
            },
            "test_gen",
            Some(0),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .expect_err("missing root rule must be rejected");
        assert!(err.contains("root rule `Root`"), "{err}");

        let err = build_shape_geometry(
            &ShapeDef {
                grammar_source: "%%% not a rule at all",
                root_rule: "Root",
                footprint: Fp3([8.0, 8.0, 8.0]),
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: &[],
                solid_meshes: &[],
            },
            "test_gen",
            Some(0),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .expect_err("parse failure must be rejected");
        assert!(err.contains("line 1"), "{err}");
    }
}

#[cfg(test)]
mod failure_memo_tests {
    use super::*;

    /// #1505: at most [`MAX_REMEMBERED_FAILURES`] variants that draw
    /// nothing are remembered, whichever nodes they are of - one past it is
    /// refused - while one already remembered is still written afresh, and
    /// a failure forgotten, because its variant drew, makes room again.
    #[test]
    fn at_most_so_many_failures_are_remembered() {
        let mut cache = ShapeMeshCache::default();
        let failed: Drawn = Err("grammar produced no geometry (no terminal shapes)".to_owned());
        let cap = MAX_REMEMBERED_FAILURES as u64;
        for seed in 0..=cap {
            let node = format!("g/{}", seed % 3);
            assert_eq!(
                cache.remember((node, seed), 1, &failed),
                seed < cap,
                "seed {seed}"
            );
        }
        let held =
            |cache: &ShapeMeshCache| -> usize { cache.failures.values().map(HashMap::len).sum() };
        assert_eq!(held(&cache), MAX_REMEMBERED_FAILURES);
        assert!(
            cache.remember(("g/0".to_owned(), 0), 2, &failed),
            "one already remembered, written afresh"
        );
        assert!(
            !cache.remember(("g/9".to_owned(), 0), 1, &failed),
            "still full"
        );
        let drew: Drawn = Ok(Arc::new(ShapeBuild::default()));
        assert!(cache.remember(("g/0".to_owned(), 0), 3, &drew));
        assert_eq!(held(&cache), MAX_REMEMBERED_FAILURES - 1);
        assert!(
            cache.remember(("g/9".to_owned(), 0), 1, &failed),
            "room again"
        );
        assert_eq!(held(&cache), MAX_REMEMBERED_FAILURES);
    }

    /// #1505: what a node answered is its answer for the settings and the
    /// generator it was asked with, and no other. The node `n` is
    /// remembered to draw nothing with the seed 5 that two placements give
    /// it, one of the generator `a` and one of `b`. Asked under `a` with the
    /// settings that failed, it names `a`'s placement; asked with a grammar
    /// edited since, no seed of it is known to fail; asked under `b`, it
    /// names `b`'s.
    #[test]
    fn a_node_s_answer_holds_for_its_settings_and_generator_alone() {
        let shape = |grammar: &str| -> Generator {
            serde_json::from_value(serde_json::json!({
                "$type": "network.symbios.gen.shape",
                "grammar_source": grammar,
                "root_rule": "Lot",
                "footprint": [20_000, 0, 20_000],
                "seed": "1",
            }))
            .expect("a Shape node")
        };
        let placed = |generator: &str| Placement::Absolute {
            generator_ref: generator.to_owned(),
            transform: crate::pds::TransformData::default(),
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: crate::pds::Fp(0.0),
            seed: Some(5),
            params: Default::default(),
            size: Default::default(),
        };
        let record = RoomRecord {
            lex_type: "network.symbios.room".to_owned(),
            environment: Default::default(),
            generators: HashMap::new(),
            placements: vec![placed("a"), placed("b")],
            traits: HashMap::new(),
            contact_effects: Default::default(),
            default_landing: None,
            geo_source: None,
            identity: None,
            opaque_refs: Default::default(),
            saved: Default::default(),
        };
        let failing = shape("Lot --> NIL");
        let edited = shape("Lot --> NIL\n// edited");
        let mut cache = ShapeMeshCache::default();
        let failed: Drawn = Err("grammar produced no geometry (no terminal shapes)".to_owned());
        let def = failing.kind.shape_def().expect("a Shape node");
        let hash = shape_geometry_fingerprint(&def.variant(Some(5), None));
        assert!(cache.remember(("n".to_owned(), 5), hash, &failed));
        let mut ask = |root: &str, node: &Generator| {
            let own = node.kind.shape_def().expect("a Shape node");
            let own_hash = shape_geometry_fingerprint(&own);
            cache.failing_variant(&record, root, "n", own, (own.seed, own_hash))
        };
        let named = |at: usize| {
            Some(format!(
                "with placement #{at}'s seed 5: grammar produced no geometry (no terminal shapes)"
            ))
        };
        assert_eq!(ask("a", &failing), named(0));
        assert_eq!(ask("a", &edited), None, "edited since");
        assert_eq!(ask("a", &failing), named(0));
        assert_eq!(ask("b", &failing), named(1), "another generator");
    }
}

#[cfg(test)]
mod round_mesh_tests {
    use super::*;

    /// #972: a round terminal's sides are as many as its size asks for. A
    /// tooth is drawn with the fewest and a silo with the most, a flat plate
    /// by its broad side, and each prism - whichever way its scope is turned
    /// or mirrored - reaches all four sides of its scope and lies no deeper
    /// inside its ellipse than the slack, but where even the most sides do.
    #[test]
    fn a_round_terminal_has_the_sides_its_size_asks_for() {
        let sides = |x: f32, z: f32| round_segments(Vec3::new(x, 3.0, z));
        assert_eq!(sides(0.1, 0.1), ROUND_SEGMENTS_MIN, "a tooth");
        assert_eq!(sides(0.5, 0.5), 12, "a column");
        assert_eq!(sides(1.5, 0.26), 12, "a wing case");
        assert_eq!(sides(6.0, 6.0), ROUND_SEGMENTS, "a silo");
        assert_eq!(sides(0.0, 0.0), ROUND_SEGMENTS_MIN, "no size at all");
        for i in 1..60 {
            for k in 1..60 {
                let (a, b) = (0.03 * i as f32, 0.03 * k as f32);
                let n = sides(2.0 * a, 2.0 * b);
                assert_eq!(n % 4, 0, "{a} x {b}: {n} sides reach the scope");
                assert_eq!(n, sides(-2.0 * b, 2.0 * a), "{a} x {b} turned");
                let at = |turn: f32| Vec2::new(a * turn.cos(), b * turn.sin());
                let step = std::f32::consts::TAU / n as f32;
                let deepest = (0..n)
                    .map(|side| {
                        let (from, to) = (at(side as f32 * step), at((side + 1) as f32 * step));
                        let middle = at((side as f32 + 0.5) * step);
                        ((to - from).perp_dot(middle - from) / (to - from).length()).abs()
                    })
                    .fold(0.0, f32::max);
                assert!(
                    n == ROUND_SEGMENTS || deepest <= ROUND_SLACK_M as f32 + 1.0e-4,
                    "{a} x {b}: {n} sides lie {deepest} m inside"
                );
            }
        }
    }

    /// #1036: a mesh id listed in `round_meshes` must bake as a
    /// tessellated elliptical prism, while every other terminal in the
    /// same grammar keeps the 24-vertex cuboid. Guards the whole wire:
    /// record field → `ShapeDef` → cache key → `build_profiled_mesh_with`.
    #[test]
    fn listed_terminals_bake_round_and_others_stay_square() {
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();
        let grammar = [
            "Lot --> Split(X) { ~1: Shaft | ~1: Pier }",
            "Shaft --> Extrude(3) Taper(0.1) I(\"Column\")",
            "Pier --> Extrude(3) I(\"Wall\")",
        ]
        .join("\n");
        let round: Vec<String> = vec!["Column".to_string()];

        let built = build_shape_geometry(
            &ShapeDef {
                grammar_source: &grammar,
                root_rule: "Lot",
                footprint: Fp3([4.0, 0.0, 2.0]),
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: &round,
                solid_meshes: &[],
            },
            "test_gen",
            Some(0),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .expect("grammar must derive")
        .instances;
        assert_eq!(built.len(), 2);

        let vert_count = |i: usize| -> usize {
            meshes
                .get(&built[i].mesh)
                .expect("mesh handle must resolve")
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("positions")
                .len()
        };
        // Terminals come out in split order: Shaft, then Pier.
        assert!(
            vert_count(0) > 24,
            "the listed Column should be a tessellated prism, got {} verts",
            vert_count(0)
        );
        assert_eq!(
            vert_count(1),
            24,
            "an unlisted terminal must keep the cuboid"
        );
    }

    /// A grammar too heavy for what is left of its budget keeps its pieces
    /// and loses sides, and is one plain box when even square ones are too
    /// many (#2069). What it is counted as is no less than what it draws.
    #[test]
    fn a_grammar_too_heavy_loses_sides_and_is_a_box_at_last() {
        let round = vec!["Column".to_string()];
        let grammar = "Lot --> Repeat(X, 1) { Shaft }\nShaft --> Extrude(3) I(\"Column\")";
        let def = ShapeDef {
            grammar_source: grammar,
            root_rule: "Lot",
            footprint: Fp3([10.0, 0.0, 1.0]),
            seed: 1,
            params: None,
            materials: &HashMap::new(),
            round_meshes: &round,
            solid_meshes: &[],
        };
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();
        let mut built = |allowed: Cost| {
            let build =
                build_shape_geometry(&def, "heavy", Some(0), allowed, &mut meshes, &mut cache)
                    .expect("derives");
            let triangles: usize = build
                .instances
                .iter()
                .filter_map(|instance| meshes.get(&instance.mesh)?.indices())
                .map(|indices| indices.len() / 3)
                .sum();
            assert!(build.paid.cost >= triangles as Cost, "{:?}", build.paid);
            assert!(build.paid.cost <= allowed, "{:?}", build.paid);
            (build.instances.len(), build.paid)
        };
        let (pieces, whole) = built(Cost::MAX);
        assert_eq!((pieces, &whole.reduced), (10, &None));
        let (pieces, half) = built(whole.cost / 2);
        assert_eq!(pieces, 10);
        assert!(
            matches!(half.reduced, Some(Reduced::Sides { sides, of }) if sides * 2 <= of),
            "{half:?}"
        );
        for allowed in [9 * TERMINAL_UNITS, STAND_IN_UNITS] {
            let (pieces, box_) = built(allowed);
            assert_eq!((pieces, box_.reduced), (1, Some(Reduced::StandIn)));
        }
    }

    /// Roundness is a geometry input: flipping the list must re-bake, or
    /// the editor would keep serving square columns after the edit.
    #[test]
    fn round_list_invalidates_the_geometry_hash() {
        let fp = Fp3([4.0, 0.0, 2.0]);
        let empty: Vec<String> = Vec::new();
        let listed: Vec<String> = vec!["Column".to_string()];
        let reordered: Vec<String> = vec!["Column".to_string(), "Silo".to_string()];
        let same_set: Vec<String> = vec!["Silo".to_string(), "Column".to_string()];

        let h = |round: &[String]| {
            shape_geometry_fingerprint(&ShapeDef {
                grammar_source: "Lot --> I(\"Column\")",
                root_rule: "Lot",
                footprint: fp,
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: round,
                solid_meshes: &[],
            })
        };

        assert_ne!(h(&empty), h(&listed), "adding a turned id must re-bake");
        assert_eq!(
            h(&reordered),
            h(&same_set),
            "the same set in a different order should reuse the bake"
        );
    }

    /// #1643: a placement's grammar values are read over the grammar's own
    /// `attr` and `const` of those names, and key the cache apart, while a
    /// node drawn with none keeps the key and hash it had.
    #[test]
    fn grammar_values_are_read_over_the_grammars_own() {
        let no_materials = HashMap::new();
        let width = |declaration: &str, params: Option<&GrammarParams>| {
            let source = format!("{declaration}\nLot --> Size(W, 1, 1) I(\"Box\")");
            let def = ShapeDef {
                grammar_source: &source,
                root_rule: "Lot",
                footprint: Fp3([1.0, 1.0, 1.0]),
                seed: 5,
                params: None,
                materials: &no_materials,
                round_meshes: &[],
                solid_meshes: &[],
            }
            .variant(None, params);
            let model = def.derive().ok().expect("derives");
            model.terminals[0].scope.size.x
        };
        let three = GrammarParams(std::collections::BTreeMap::from([(
            "W".to_string(),
            crate::pds::Fp(3.0),
        )]));
        assert_eq!(width("attr W = 1", None), 1.0);
        assert_eq!(width("attr W = 1", Some(&three)), 3.0);
        assert_eq!(width("const W = 1", Some(&three)), 3.0, "over a const too");
        // An empty map is no values at all.
        assert_eq!(width("attr W = 1", Some(&GrammarParams::default())), 1.0);

        let own = ShapeDef {
            grammar_source: "Lot --> I(\"Box\")",
            root_rule: "Lot",
            footprint: Fp3([1.0, 1.0, 1.0]),
            seed: 5,
            params: None,
            materials: &no_materials,
            round_meshes: &[],
            solid_meshes: &[],
        };
        let seeded = own.variant(Some(9), None);
        let valued = own.variant(Some(9), Some(&three));
        assert_eq!(own.key(), 5);
        assert_eq!(seeded.key(), 9, "a seed alone keys as itself");
        assert_ne!(valued.key(), 9);
        assert_eq!(
            shape_geometry_fingerprint(&own.variant(None, Some(&GrammarParams::default()))),
            shape_geometry_fingerprint(&own),
            "no values keep the hash a node had"
        );
        assert_ne!(
            shape_geometry_fingerprint(&valued),
            shape_geometry_fingerprint(&seeded)
        );
    }
}

#[cfg(test)]
mod card_uv_tests {
    use super::*;
    use crate::pds::{Fp, SovereignAshlarConfig, SovereignTextureConfig, SovereignWindowConfig};

    fn card_mat() -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            texture: SovereignTextureConfig::Window(SovereignWindowConfig::default()),
            ..Default::default()
        }
    }

    fn surface_mat() -> SovereignMaterialSettings {
        SovereignMaterialSettings {
            texture: SovereignTextureConfig::Ashlar(SovereignAshlarConfig::default()),
            ..Default::default()
        }
    }

    /// #939: the card predicate the shape mesher keys on must agree with the
    /// upstream render properties that drive clamp-vs-repeat sampling. If
    /// these ever disagree, a card's UVs and its sampler disagree too.
    #[test]
    fn card_predicate_matches_upstream_render_properties() {
        for cfg in [
            SovereignTextureConfig::Window(SovereignWindowConfig::default()),
            SovereignTextureConfig::Ashlar(SovereignAshlarConfig::default()),
            SovereignTextureConfig::None,
        ] {
            assert_eq!(
                cfg.is_card(),
                cfg.to_texture_config().render_properties().is_card,
                "{} diverged from upstream render properties",
                cfg.label()
            );
        }
    }

    /// A `Window` slot is an alpha card and must mesh with stretched UVs; an
    /// `Ashlar` slot must keep world-space tiling. Asserted on the mesh
    /// itself rather than on the flag, so a regression in how the flag is
    /// threaded to `build_profiled_mesh` is caught too: a 4 m stretched face
    /// spans `0..1`, a tiled one spans `0..4`.
    #[test]
    fn card_slots_stretch_their_uvs_and_surfaces_tile() {
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();
        let mut materials = HashMap::new();
        materials.insert("Glass".to_string(), card_mat());
        materials.insert("Stone".to_string(), surface_mat());

        let grammar = [
            "Lot --> Split(X) { ~1: GlassPart | ~1: StonePart }",
            "GlassPart --> Extrude(4) Mat(\"Glass\") I(\"Pane\")",
            "StonePart --> Extrude(4) Mat(\"Stone\") I(\"Wall\")",
        ]
        .join("\n");

        let built = build_shape_geometry(
            &ShapeDef {
                grammar_source: &grammar,
                root_rule: "Lot",
                footprint: Fp3([8.0, 0.0, 4.0]),
                seed: 1,
                params: None,
                materials: &materials,
                round_meshes: &[],
                solid_meshes: &[],
            },
            "test_gen",
            Some(0),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .expect("grammar must derive")
        .instances;

        let max_u = |slot: &str| {
            let inst = built
                .iter()
                .find(|i| i.material_id.as_deref() == Some(slot))
                .unwrap_or_else(|| panic!("no terminal carried the `{slot}` slot"));
            let mesh = meshes.get(&inst.mesh).expect("mesh handle must resolve");
            let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
                mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("`{slot}` mesh has no UV_0 attribute");
            };
            uvs.iter().map(|uv| uv[0]).fold(0.0_f32, f32::max)
        };

        let glass_u = max_u("Glass");
        assert!(
            (glass_u - 1.0).abs() < 1e-4,
            "card slot must span 0..1, got 0..{glass_u}"
        );

        let stone_u = max_u("Stone");
        assert!(
            stone_u > 1.5,
            "surface slot must tile in world space (metres), got 0..{stone_u}"
        );
    }

    /// The geometry cache is keyed on which slots are cards, so flipping a
    /// slot from surface to card must invalidate it - otherwise the editor
    /// would keep handing out the tiled mesh after the swap. Colour-only
    /// edits must NOT invalidate it (that is what `ShapeMaterialCache` is
    /// for), or every roughness tweak would re-derive the whole grammar.
    #[test]
    fn card_ness_invalidates_the_geometry_hash_but_colour_does_not() {
        let fp = Fp3([8.0, 0.0, 4.0]);
        let mut surface = HashMap::new();
        surface.insert("Slot".to_string(), surface_mat());

        let mut card = HashMap::new();
        card.insert("Slot".to_string(), card_mat());

        let mut recoloured = HashMap::new();
        recoloured.insert(
            "Slot".to_string(),
            SovereignMaterialSettings {
                roughness: Fp(0.123),
                ..surface_mat()
            },
        );

        let h = |m: &HashMap<String, SovereignMaterialSettings>| {
            shape_geometry_fingerprint(&ShapeDef {
                grammar_source: "Lot --> I(\"x\")",
                root_rule: "Lot",
                footprint: fp,
                seed: 1,
                params: None,
                materials: m,
                round_meshes: &[],
                solid_meshes: &[],
            })
        };

        assert_ne!(
            h(&surface),
            h(&card),
            "flipping a slot to an alpha card must rebuild the geometry"
        );
        assert_eq!(
            h(&surface),
            h(&recoloured),
            "a colour/roughness edit must reuse the baked mesh list"
        );
    }
}

#[cfg(test)]
mod solid_collider_tests {
    use super::*;

    fn instance(transform: Transform, solid: bool) -> ShapeInstance {
        ShapeInstance {
            transform,
            mesh: Handle::default(),
            material_id: None,
            solid,
            merged: false,
        }
    }

    /// #1506: the collider holds a piece for each solid terminal, in the
    /// node's frame, and nothing of one not listed; with none solid there
    /// is none. An unturned scope is a box at its middle with its extents
    /// unsigned (a mirrored one's) and a flat one's millimetre; a turned
    /// one is the convex solid of its eight corners where they stand in the
    /// node, so that the node's own scale moves it as it moves the mesh; a
    /// scope that is not finite or reaches past [`MAX_SOLID_M`] is left
    /// out.
    #[test]
    fn each_solid_terminal_is_its_scope_in_the_node() {
        let flat_mirrored =
            Transform::from_xyz(1.0, 2.0, 3.0).with_scale(Vec3::new(-2.0, 4.0, 0.001));
        let turn = Quat::from_rotation_y(0.5);
        let turned = Transform::from_xyz(-4.0, 1.0, 0.0)
            .with_rotation(turn)
            .with_scale(Vec3::new(3.0, 2.0, 0.001));
        let instances = [
            instance(flat_mirrored, true),
            instance(Transform::from_xyz(9.0, 9.0, 9.0), false),
            instance(turned, true),
            instance(Transform::from_xyz(f32::NAN, 0.0, 0.0), true),
            instance(
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(
                    1.0e39_f64 as f32,
                    1.0,
                    1.0,
                )),
                true,
            ),
            instance(Transform::from_xyz(5_000.0, 0.0, 0.0), true),
        ];
        let collider = solid_collider(&instances).expect("solid terminals");
        let compound = collider.shape().as_compound().expect("a compound");
        let [(box_pose, unturned), (hull_pose, turned_piece)] = compound.shapes() else {
            panic!("two pieces: {} shapes", compound.shapes().len());
        };

        let half = unturned.as_cuboid().expect("a box").half_extents;
        assert!(
            (half - Vec3::new(1.0, 2.0, 0.0005)).length() < 1e-6,
            "{half:?}"
        );
        assert!(
            (box_pose.translation - Vec3::new(1.0, 2.0, 3.0)).length() < 1e-6,
            "{box_pose:?}"
        );

        assert!(hull_pose.translation.length() < 1e-6, "{hull_pose:?}");
        assert!(
            hull_pose.rotation.angle_between(Quat::IDENTITY) < 1e-6,
            "{hull_pose:?}"
        );
        let solid = turned_piece
            .as_convex_polyhedron()
            .expect("the convex solid of a turned box");
        let mut held: Vec<Vec3> = solid.points().to_vec();
        let mut want: Vec<Vec3> = (0..8)
            .map(|i| {
                let side = |bit: u32| if i & bit == 0 { -0.5 } else { 0.5 };
                turned.translation
                    + turn * (Vec3::new(3.0, 2.0, 0.001) * Vec3::new(side(1), side(2), side(4)))
            })
            .collect();
        let order = |a: &Vec3, b: &Vec3| a.to_array().partial_cmp(&b.to_array()).expect("finite");
        held.sort_by(order);
        want.sort_by(order);
        assert_eq!(held.len(), 8, "{held:?}");
        for (h, w) in held.iter().zip(&want) {
            assert!((*h - *w).length() < 1e-5, "{h} against {w}");
        }

        assert!(solid_collider(&instances[1..2]).is_none());
        assert!(
            solid_collider(&instances[3..]).is_none(),
            "nothing sound to collide"
        );
    }

    /// The solid list keys the cached spawn list (#1506): listing a mesh
    /// solid, or another one, derives afresh, while an empty list keeps the
    /// key a node had before the field existed.
    #[test]
    fn the_solid_list_keys_the_spawn_list() {
        let key = |round: &[String], solid: &[String]| {
            shape_geometry_fingerprint(&ShapeDef {
                grammar_source: "Lot --> I(\"x\")",
                root_rule: "Lot",
                footprint: Fp3([1.0, 0.0, 1.0]),
                seed: 1,
                params: None,
                materials: &HashMap::new(),
                round_meshes: round,
                solid_meshes: solid,
            })
        };
        let x = ["x".to_string()];
        let y = ["y".to_string()];
        assert_ne!(key(&[], &[]), key(&[], &x));
        assert_ne!(key(&[], &x), key(&[], &y));
        assert_ne!(key(&x, &[]), key(&[], &x), "a solid id is not a round one");
        let mut h = GeometryHasher::new();
        h.field("Lot --> I(\"x\")");
        h.field("Lot");
        h.field(1_u64);
        for axis in [1.0, 0.0, 1.0] {
            h.fp(axis);
        }
        assert_eq!(key(&[], &[]), h.finish(), "an empty list adds nothing");
    }
}

#[cfg(test)]
mod merge_probe {
    use super::*;

    /// The bytes a mesh takes on the GPU, and again on the CPU while its
    /// main-world copy is kept: its vertices at their own size and its
    /// indices.
    fn bytes(mesh: &Mesh) -> usize {
        let indices = mesh.indices().map_or(0, |i| match i {
            bevy::mesh::Indices::U16(v) => v.len() * 2,
            bevy::mesh::Indices::U32(v) => v.len() * 4,
        });
        mesh.get_vertex_size() as usize * mesh.count_vertices() + indices
    }

    /// Every Shape node under `g`.
    fn shape_nodes<'g>(g: &'g Generator, out: &mut Vec<&'g Generator>) {
        if matches!(g.kind, GeneratorKind::Shape { .. }) {
            out.push(g);
        }
        for child in &g.children {
            shape_nodes(child, out);
        }
    }

    /// What `node` draws as the spawner builds it: its meshes, merged and
    /// not, and the terminals it merges.
    fn drawn(node: &Generator) -> Option<(usize, usize, usize, usize, usize)> {
        let def = node.kind.shape_def()?;
        let mut meshes = Assets::<Mesh>::default();
        let mut cache = UpstreamShapeMeshCache::default();
        let ShapeBuild {
            instances, merged, ..
        } = build_shape_geometry(
            &def,
            "probe",
            Some(MERGE_ROOM_MAX_TERMINALS),
            Cost::MAX,
            &mut meshes,
            &mut cache,
        )
        .ok()?;
        let own: Vec<&ShapeInstance> = instances.iter().filter(|i| !i.merged).collect();
        let mut unique: HashSet<AssetId<Mesh>> = HashSet::new();
        let shared: usize = instances
            .iter()
            .filter(|i| unique.insert(i.mesh.id()))
            .map(|i| bytes(meshes.get(&i.mesh).expect("a terminal's mesh")))
            .sum();
        let merged_bytes: usize = merged
            .iter()
            .map(|part| bytes(meshes.get(&part.mesh).expect("a merged mesh")))
            .sum();
        Some((
            instances.len(),
            instances.len() - own.len(),
            merged.len() + own.len(),
            shared,
            merged_bytes,
        ))
    }

    /// **The castle draws a mesh a material, not a terminal** (#1578): of its
    /// some 2,000 terminals, the most of any single building, those
    /// that tile a material another of them wears too draw as one mesh for
    /// each of its materials, beside the round parts of its eighteen towers,
    /// each turned and so a mesh of its own.
    #[test]
    fn the_castle_draws_a_mesh_a_material_not_a_terminal() {
        let castle = crate::catalogue::items::ENTRIES
            .iter()
            .find(|e| e.slug() == "medieval_castle")
            .expect("the catalogue has its castle")
            .build("");
        let mut nodes = Vec::new();
        shape_nodes(&castle, &mut nodes);
        let (terminals, merged, meshes, ..) = nodes
            .iter()
            .filter_map(|node| drawn(node))
            .max_by_key(|row| row.0)
            .expect("the castle is a grammar");
        assert!(
            terminals > 1800,
            "the castle's grammar drew {terminals} terminals"
        );
        assert!(
            merged > 1500,
            "only {merged} of {terminals} terminals merged"
        );
        assert!(meshes <= 260, "the castle draws {meshes} meshes");
    }

    /// **A variant's room is what the others drawn leave** (#1578): the
    /// room's bound counts every variant its compile has drawn but the one
    /// asking, whose build replaces its own, so a variant derived again is
    /// counted once; a full plan starts the count again.
    #[test]
    fn a_variant_s_room_is_what_the_others_drawn_leave() {
        let mut cache = ShapeMeshCache::default();
        let asking = ("n".to_string(), 1);
        cache.hold_merged(asking.clone(), 100);
        cache.hold_merged(("n".to_string(), 2), 30);
        cache.hold_merged(("m".to_string(), 1), 7);
        assert_eq!(cache.merge_room(&asking), MERGE_ROOM_MAX_TERMINALS - 37);
        assert_eq!(
            cache.merge_room(&("o".to_string(), 1)),
            MERGE_ROOM_MAX_TERMINALS - 137,
            "a variant not held"
        );
        cache.hold_merged(("m".to_string(), 2), MERGE_ROOM_MAX_TERMINALS);
        assert_eq!(cache.merge_room(&asking), 0, "none past the bound");
        cache.hold_merged(("m".to_string(), 2), 0);
        assert_eq!(
            cache.merge_room(&asking),
            MERGE_ROOM_MAX_TERMINALS - 37,
            "drawn again unmerged"
        );
        cache.room_replanned();
        assert_eq!(cache.merge_room(&asking), MERGE_ROOM_MAX_TERMINALS);
    }

    /// **A build is judged by the room it has now** (#1578): one merged is
    /// kept while the room holds what it merges, one refused room is kept
    /// while it is still short, and one with nothing to merge always is.
    #[test]
    fn a_build_is_judged_by_the_room_it_has_now() {
        let merged = ShapeBuild {
            merged: vec![MergedPart {
                mesh: Handle::default(),
                material_id: None,
                terminals: 5,
            }],
            ..ShapeBuild::default()
        };
        assert!(merged.merges_with(5));
        assert!(!merged.merges_with(4), "no longer fits: built again");
        let starved = ShapeBuild {
            starved: 5,
            ..ShapeBuild::default()
        };
        assert!(starved.merges_with(4));
        assert!(!starved.merges_with(5), "room again: built again");
        assert!(ShapeBuild::default().merges_with(0));
    }

    /// #1578 measurement: how long the spawner takes to build the castle -
    /// derive, bake, collide and merge, as a cache miss does on the main
    /// thread - and, of that, its solid collider and its merge alone.
    #[test]
    #[ignore = "probe for #1578: times building the castle, merged and not"]
    fn probe_how_long_merging_the_castle_takes() {
        let castle = crate::catalogue::items::ENTRIES
            .iter()
            .find(|e| e.slug() == "medieval_castle")
            .expect("the catalogue has its castle")
            .build("");
        let mut nodes = Vec::new();
        shape_nodes(&castle, &mut nodes);
        let def = nodes
            .iter()
            .filter_map(|node| node.kind.shape_def())
            .max_by_key(|def| def.derive().map_or(0, |m| m.terminals.len()))
            .expect("the castle is a grammar");
        for round in 0..3 {
            let mut meshes = Assets::<Mesh>::default();
            let mut cache = UpstreamShapeMeshCache::default();
            let start = std::time::Instant::now();
            let mut instances = build_shape_geometry(
                &def,
                "probe",
                Some(MERGE_ROOM_MAX_TERMINALS),
                Cost::MAX,
                &mut meshes,
                &mut cache,
            )
            .expect("derives")
            .instances;
            let built = start.elapsed();
            let start = std::time::Instant::now();
            let _ = solid_collider(&instances);
            let collided = start.elapsed();
            let merging: Vec<merge::Merging> = instances
                .iter()
                .map(|i| match i.merged {
                    true => merge::Merging::Anchored,
                    false => merge::Merging::Apart,
                })
                .collect();
            for instance in &mut instances {
                instance.merged = false;
            }
            let start = std::time::Instant::now();
            let (parts, _) = merge::merge(
                &mut instances,
                &merging,
                MERGE_ROOM_MAX_TERMINALS,
                &mut meshes,
            );
            println!(
                "CASTLE round {round}: build {:.1} ms, of which its collider {:.1} ms and its merge {:.1} ms (into {} meshes)",
                built.as_secs_f64() * 1e3,
                collided.as_secs_f64() * 1e3,
                start.elapsed().as_secs_f64() * 1e3,
                parts.len()
            );
        }
    }

    /// #1578 measurement over a whole world: the room record at the path in
    /// `MERGE_PROBE_RECORD` (its wire JSON), every Shape node of every
    /// generator its placements draw, once for each seed and values a
    /// placement draws it with - the variants the spawner caches, whose
    /// merged meshes every copy shares - and the meshes its copies draw
    /// before and after (an instance set's are merged by its own bake, and
    /// left out). Prints nothing without the variable.
    #[test]
    #[ignore = "probe for #1578: prints a world's merge cost; MERGE_PROBE_RECORD=<room.json>"]
    fn probe_what_merging_costs_a_world() {
        let Some(path) = std::env::var_os("MERGE_PROBE_RECORD") else {
            return;
        };
        let text = std::fs::read_to_string(&path).expect("the record reads");
        let record: RoomRecord = serde_json::from_str(&text).expect("a room record");
        let mut seen: HashSet<(String, u64, String)> = HashSet::new();
        let (mut shared, mut merged, mut before, mut after, mut variants) = (0, 0, 0, 0, 0);
        for placement in &record.placements {
            let (name, seed, params, copies) = match placement {
                Placement::Absolute {
                    generator_ref,
                    seed,
                    params,
                    ..
                } => (generator_ref, *seed, Some(params), 1),
                Placement::Scatter {
                    generator_ref,
                    count,
                    ..
                } => (generator_ref, None, None, *count as usize),
                Placement::Grid {
                    generator_ref,
                    counts,
                    ..
                } => (
                    generator_ref,
                    None,
                    None,
                    counts.iter().map(|&c| c.max(1) as usize).product(),
                ),
                _ => continue,
            };
            let Some(tree) = record.generators.get(name) else {
                continue;
            };
            let mut nodes = Vec::new();
            shape_nodes(tree, &mut nodes);
            for (k, node) in nodes.into_iter().enumerate() {
                let Some(def) = node.kind.shape_def() else {
                    continue;
                };
                let def = def.variant(seed, params);
                let mut meshes = Assets::<Mesh>::default();
                let mut cache = UpstreamShapeMeshCache::default();
                let Ok(ShapeBuild {
                    instances,
                    merged: parts,
                    ..
                }) = build_shape_geometry(
                    &def,
                    "probe",
                    Some(MERGE_ROOM_MAX_TERMINALS),
                    Cost::MAX,
                    &mut meshes,
                    &mut cache,
                )
                else {
                    continue;
                };
                let own = instances.iter().filter(|i| !i.merged).count();
                before += instances.len() * copies;
                after += (own + parts.len()) * copies;
                if seen.insert((name.clone(), def.key(), k.to_string())) {
                    variants += 1;
                    let mut unique: HashSet<AssetId<Mesh>> = HashSet::new();
                    shared += instances
                        .iter()
                        .filter(|i| unique.insert(i.mesh.id()))
                        .map(|i| bytes(meshes.get(&i.mesh).expect("a terminal's mesh")))
                        .sum::<usize>();
                    merged += parts
                        .iter()
                        .map(|part| bytes(meshes.get(&part.mesh).expect("a merged mesh")))
                        .sum::<usize>();
                }
            }
        }
        println!(
            "WORLD {}: {variants} grammar variants; meshes drawn {before} -> {after}; \
             shared {:.1} MiB (an upper bound: deduped per variant, not across them), \
             merged {:.1} MiB",
            std::path::Path::new(&path).display(),
            shared as f64 / 1048576.0,
            merged as f64 / 1048576.0
        );
    }

    /// #1578 measurement: what merging each grammar building's terminals
    /// into one mesh per material costs and saves, entry by entry, as the
    /// spawner builds them.
    #[test]
    #[ignore = "probe for #1578: prints the merge's cost per grammar building"]
    fn probe_what_merging_grammar_buildings_costs() {
        let mut rows = Vec::new();
        for entry in crate::catalogue::items::ENTRIES {
            let built = entry.build("");
            let mut nodes = Vec::new();
            shape_nodes(&built, &mut nodes);
            for node in nodes {
                if let Some(row) = drawn(node) {
                    rows.push((entry.slug(), row));
                }
            }
        }
        rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.4));
        let (mut shared, mut merged, mut before, mut after) = (0, 0, 0, 0);
        for (slug, (terminals, merging, meshes, own, mine)) in &rows {
            shared += own;
            merged += mine;
            before += terminals;
            after += meshes;
            println!(
                "MERGE {slug:<34} terminals {terminals:>5} merged {merging:>5} | meshes {terminals:>5} -> {meshes:>4} | \
                 shared {:>7.1} KiB, merged {:>7.1} KiB",
                *own as f64 / 1024.0,
                *mine as f64 / 1024.0
            );
        }
        println!(
            "MERGE TOTAL {} grammar nodes: meshes {before} -> {after}; shared {:.1} MiB, merged {:.1} MiB",
            rows.len(),
            shared as f64 / 1048576.0,
            merged as f64 / 1048576.0
        );
    }
}
