//! Generators tab - unified tree-view sidebar on the left, per-node detail
//! editor on the right. The sidebar lists every named generator in
//! [`RoomRecord::generators`] as a tree root; each root recursively shows
//! its `children` so the entire generator hierarchy is browsable from one
//! place. Selecting a row in the tree drives both the on-screen editor and
//! the 3D gizmo target - [`TreePanelState::selection`] is derived from the
//! tree widget's selection each frame so `editor_gizmo` can attach the
//! gizmo to the matching live entity.
//!
//! Structural operations (`+ Add child`, `Rename`, `Save to Inventory`, `−
//! Delete`) live in the per-row right-click context menu. The context-menu
//! closures store a `reparent::PendingAction` into a shared [`std::cell::RefCell`];
//! once the tree-view widget finishes rendering, the action is drained and
//! applied with `&mut record` access.
//!
//! A room root is named from two side-tables - `RoomRecord::placements`
//! and `RoomRecord::traits` - so both structural operations on a root
//! carry those references with them, and both live behind
//! [`GeneratorTreeSource`] rather than in whichever panel offers the
//! affordance: a delete sweeps them ([`sweep_root_refs`]) and a rename
//! retargets them ([`retarget_root_refs`]). Neither ever leaves an orphan
//! reference that the world compiler would log as "unknown generator_ref" -
//! or, in the rename's case, a `traits` entry stranded under a key no
//! generator answers to any more.
//!
//! ## Sub-module map
//!
//! * [`tree`] - left-hand tree panel widget (rows, context menus, drag
//!   handling).
//! * [`reparent`] - pure-model engine: `reparent::PendingAction`
//!   application, the drag-and-drop reparent state machine, node-walk
//!   helpers, and their unit tests.
//! * [`detail`] - right-hand detail panel + per-kind dispatcher.
//! * [`primitive`] - detail editors covering all sixteen parametric
//!   primitives, Cuboid through Tube / Bevel / Helix / Superellipsoid /
//!   Spine / Lathe / BlobGroup (Wedge reuses the cuboid editor), + shared
//!   torture+material tail.
//! * [`sign`] - Sign-generator panel (source picker, UV, alpha mode).
//! * [`particles`] - ParticleSystem panel (emitter shape, dynamics, atlas).
//! * [`water`] - Water volume editor.
//! * [`spin`] - every node's Spin section: whether and how it turns.
//! * [`slide`] and [`swell`] - every node's Slide and Swell sections: how
//!   it moves along an axis and how its size breathes (#1936).
//! * [`light`] - every node's Light section: the light it gives off.
//! * [`play`] - the play kit's course zone and collectible panels, and the
//!   check of a zone's course or a collectible's hunt under them (#1990).

mod detail;
mod game;
mod light;
mod opening;
mod particles;
pub(crate) mod play;
mod primitive;
mod reparent;
mod sign;
mod slide;
mod sound;
mod spin;
mod swell;
mod tree;
pub(crate) use tree::node_salt;
mod water;

use bevy_egui::egui;

use crate::pds::{Generator, Placement, RoomRecord};
use crate::state::LiveInventoryRecord;

// `GenNodeId` is defined on `super` (the room editor's mod.rs) and
// re-exported here so external callers (e.g. `ui::avatar`) can address
// it as `ui::room::generators::GenNodeId` without reaching back into
// the room module's top-level surface.
pub use super::GenNodeId;
use super::construct::{AVATAR_KINDS, ROOM_CHILD_KINDS, ROOM_ROOT_KINDS};
use super::widgets::unique_key;

/// Convenience alias so the per-tab function signature stays readable.
type TreeViewState = egui_ltreeview::TreeViewState<GenNodeId>;
/// One generator tree's selection, in the `(root, path)` vocabulary the
/// tree widget and the detail panel speak (#1161).
///
/// The two are usually written together - `tree.rs`'s selection sync sets
/// both or clears both - but they are deliberately not one
/// `Option<GenNodeId>`: `(Some(root), None)` is a real state, the ROOT row
/// selected as a *generator* rather than as a node, and the room's undo
/// restore validates it as such.
#[derive(Default, Clone, PartialEq, Eq, Debug)]
pub(crate) struct TreeSelection {
    /// The named root the selection is under. `None` = nothing selected.
    pub(crate) root: Option<String>,
    /// Path through that root's tree to the selected node: an empty `Vec`
    /// is the root node itself, `Some([i0, i1, …])` the `i_n`-th child at
    /// each depth. `None` = no *node* is selected.
    pub(crate) path: Option<Vec<usize>>,
}

impl TreeSelection {
    /// The selected node's id, when a node (rather than a bare root row)
    /// is selected.
    pub(crate) fn node_id(&self) -> Option<GenNodeId> {
        match (self.root.as_ref(), self.path.as_ref()) {
            (Some(root), Some(path)) => Some(GenNodeId::child(root.clone(), path.clone())),
            _ => None,
        }
    }

    /// Forget the selection entirely.
    pub(crate) fn clear(&mut self) {
        self.root = None;
        self.path = None;
    }
}

/// Everything one generator-tree panel keeps across frames (#1161).
///
/// [`draw_generators_tab`] draws three different trees - the room's
/// generators, the avatar's visuals, and one worn item's parts - and each
/// of the three needs the same six pieces of state. They used to be six
/// loose fields per host, threaded as six parameters, which is how
/// `AvatarEditorState` came to carry a `renaming_unused` field whose only
/// job was to satisfy the signature: the avatar's single-root sources have
/// no rename, but the parameter still had to be given something.
#[derive(Default)]
pub(crate) struct TreePanelState {
    /// Which row is selected. For the room this is the state; the avatar
    /// editor's aim ([`crate::ui::avatar::GizmoTarget`]) is the truth
    /// there, and this is seeded from it before each draw and folded back
    /// after - see `avatar_ui`.
    pub(crate) selection: TreeSelection,
    /// The [`egui_ltreeview`] widget's own expansion + selection across
    /// frames, so resizing or scrolling does not reset what is open.
    pub(crate) view: TreeViewState,
    /// Set for one frame when an in-world pick selects a node (#719,
    /// #823, #1098): the next draw grabs keyboard focus so the picked row
    /// highlights like a direct click. Consumed by [`tree::draw_tree_panel`].
    pub(crate) pending_focus: bool,
    /// Active rename modal: `(original_key, draft_key)`. Only multi-root
    /// sources offer a rename, so it stays `None` for both avatar trees -
    /// which is the honest version of the `renaming_unused` field this
    /// replaced.
    pub(crate) renaming: Option<(String, String)>,
    /// Parked destructive-op confirmations (#838): root delete, kind
    /// change, and a drag that nests a placed root (#1209).
    pub(crate) confirms: TreeConfirms,
}

// ---------------------------------------------------------------------------
// Generator-tree abstraction
// ---------------------------------------------------------------------------

/// Tree-source abstraction for the unified generator editor. Implemented
/// by [`RoomTreeSource`] (multi-root [`RoomRecord::generators`] HashMap
/// plus dangling-reference sweeps for placements/traits) and
/// [`AvatarVisualsTreeSource`] (single-root `AvatarRecord::visuals` with a
/// stricter allowed-kinds set).
///
/// The trait deliberately exposes only the structural operations the
/// editor needs: root listing, root mutation (with implementation-specific
/// reference sweeps hidden behind [`Self::remove_root`] and
/// [`Self::rename_root`]), and the allowed-kinds vocabulary at root vs.
/// child positions. Inventory access
/// stays *outside* the trait because the borrow patterns it needs (an
/// independent `&mut LiveInventoryRecord` held alongside the source's own
/// `&mut`) don't fit cleanly under partial-borrow rules.
pub(crate) trait GeneratorTreeSource {
    /// Names of every top-level root, in display order. The room source
    /// returns its HashMap keys sorted; an avatar source returns a single
    /// fixed name.
    fn root_names(&self) -> Vec<&str>;
    fn get_root(&self, name: &str) -> Option<&Generator>;
    fn get_root_mut(&mut self, name: &str) -> Option<&mut Generator>;
    /// `true` when the source can hold more than one root. Drives the "+
    /// New" toolbar's behaviour and the inner→root drag-promotion path.
    fn allow_multiple_roots(&self) -> bool;
    /// Append a new top-level root. Implementations are free to pick a
    /// fresh unique name based on `prefix`. Returns the assigned name, or
    /// `None` when the source forbids multi-roots and one already exists.
    fn add_root(&mut self, prefix: &str, generator: Generator) -> Option<String>;
    /// [`Self::add_root`] for a copy of the item named `copied_from` (a
    /// Duplicate, an inventory item added again): the copy's references
    /// to that name name the copy instead, so a game in it that starts
    /// itself over starts the copy over, not the item it was copied from
    /// (#2021). Only a copy: a part moved to the top level, or a new or
    /// catalogue item, keeps every reference it holds (#2021 critic L1).
    /// The default adds it as it is.
    fn add_root_copy(&mut self, copied_from: &str, generator: Generator) -> Option<String> {
        self.add_root(copied_from, generator)
    }
    /// Remove a top-level root, sweeping any implementation-specific
    /// references (Placements, traits, ...). Returns the extracted
    /// generator if it existed.
    fn remove_root(&mut self, name: &str) -> Option<Generator>;
    /// Rename a top-level root from `from` to `to`, retargeting the same
    /// implementation-specific references [`Self::remove_root`] sweeps.
    /// Returns `false` - and changes nothing - when the source has no
    /// root called `from`, when `to` is already taken, or when the source
    /// has no rename at all.
    ///
    /// A rename and a delete are the two halves of one reference-integrity
    /// rule, so they live together in the implementation. Only multi-root
    /// sources offer the affordance (the tree's rename modal is gated on
    /// [`Self::allow_multiple_roots`]), which is why the default refuses.
    fn rename_root(&mut self, _from: &str, _to: &str) -> bool {
        false
    }
    /// Allowed kind tags at the root of the tree.
    fn allowed_kinds_for_root(&self) -> &'static [&'static str];
    /// Allowed kind tags at child positions inside the tree.
    fn allowed_kinds_for_child(&self) -> &'static [&'static str];
    /// How many implementation-side references (Placements) a root delete
    /// would cascade through - the number the delete confirm shows
    /// (#838). Sources without side-tables (avatar) report zero.
    fn placement_ref_count(&self, _root: &str) -> usize {
        0
    }
    /// How many more roots [`Self::add_root`] will accept (#1210). The
    /// room answers from [`Cap::Generators`]; a single-root source has no
    /// cap beyond its one root, which `add_root` already refuses.
    ///
    /// [`Cap::Generators`]: crate::ui::room::caps::Cap::Generators
    fn root_capacity_remaining(&self) -> usize {
        usize::MAX
    }
    /// Nodes in `root`'s tree, root included - what
    /// [`Cap::NodesPerGenerator`] bounds (#1210). Zero for an unknown root.
    ///
    /// [`Cap::NodesPerGenerator`]: crate::ui::room::caps::Cap::NodesPerGenerator
    fn node_count(&self, root: &str) -> usize {
        self.get_root(root)
            .map_or(0, crate::pds::generator::node_count)
    }
    /// Does this source's record instance its roots through PLACEMENTS
    /// (#1239 f81)?
    ///
    /// The world compiler builds exclusively from `record.placements`, so
    /// a room root with none spawns no entity, no gizmo and no highlight -
    /// "+ New" is the World Editor's primary create button and it appears
    /// to do nothing at all. An avatar's visuals tree has no placement
    /// layer; its roots ARE instanced.
    fn instances_through_placements(&self) -> bool {
        false
    }
    /// Can a viewport click resolve a face back onto THIS tree (#1237
    /// f140)?
    ///
    /// `pick_on_scene_click` records a face on the room-prim branches and
    /// the avatar-visuals branch only, and
    /// [`FacePick::take_for`](crate::editor_gizmo::FacePick::take_for)
    /// matches on the root those calls produce. A worn item's Parts editor
    /// renders the same shared detail panel, so it drew a "Pick from
    /// scene" toggle that could never resolve - and whose stuck arm
    /// suppressed click-to-deselect everywhere in the app. A source that
    /// no branch of the pick can address must say so here.
    fn resolves_face_picks(&self) -> bool {
        true
    }

    /// Why this tree's ROOT may not turn (#1604), slide or swell (#1935), or
    /// `None` when it may. The Spin, Slide and Swell sections paint the
    /// reason in place of their controls: a control hidden without a word
    /// reads as a feature that is missing.
    fn root_spin_refusal(&self) -> Option<&'static str> {
        None
    }
    /// The longest a part of this tree may be (m), which its sanitiser
    /// holds a slide's distances to (#1935): a room's ceiling unless the
    /// tree is worn or is a body, whose parts are held tighter. The Slide
    /// section offers no more.
    fn part_size_ceiling(&self) -> f32 {
        crate::pds::sanitize::limits::MAX_PRIM_DIM_M
    }
    /// Why a light on any node of `root`'s tree draws nowhere (#1922), or
    /// `None` where it may draw. The Light section paints the reason in
    /// place of its controls, as the Spin section does its refusal. Only
    /// the room's placements can draw a tree in a way that lights nothing:
    /// as an instance set's copies alone, which draw its shapes and no
    /// light (`world_builder::instances`).
    fn light_refusal(&self, _root: &str) -> Option<&'static str> {
        None
    }
    /// Why the Seed of a shape grammar in `root`'s tree draws nothing
    /// (#1573), or `None` when it draws: where every placement drawing the
    /// tree derives its grammars with a seed of its own - an absolute
    /// placement's Grammar seed (#1505), an instance set's variants' -
    /// editing the node's seed visibly does nothing. Painted under the row,
    /// a hover being no answer (#1289). Only the room's placements carry
    /// such seeds.
    fn grammar_seed_note(&self, _root: &str) -> Option<String> {
        None
    }
    /// Whether the ground this tree's terrain shapes is Berlin's own
    /// (#1642), which reads only some of the terrain's fields: the room's,
    /// when its record draws a square of Berlin; an avatar's, never.
    fn ground_is_berlin(&self) -> bool {
        false
    }
    /// What the Water node `id` draws as one of the world's terrain water
    /// layers (#1760), where it is one - a Terrain root's own child: the
    /// sea, a lake, or nothing, its position standing dry. Painted under its
    /// panel, a lake that is not there being no answer (#1289). `None` for
    /// any other node, and a higher layer's before the ground it fills is
    /// built.
    fn water_layer(&self, _id: &GenNodeId) -> Option<WaterLayer> {
        None
    }
    /// What the play kit knows of the world of the node `id` (#1990), for a
    /// course zone or a collectible: the course or hunt names the world's
    /// pieces carry, for the panel's picker, and the check of its course or
    /// hunt ([`crate::play::check`]). `None` for any other node, and for a
    /// source with no world - the avatar editors, which offer neither kind.
    fn play_facts(&self, _id: &GenNodeId) -> Option<play::PlayFacts> {
        None
    }
    /// What the world says about the opening `id` (#2101): its name among the
    /// others there, and the openings of other worlds. `None` for any other
    /// node, and for a source with no world.
    fn opening_facts(&self, _id: &GenNodeId) -> Option<opening::OpeningFacts> {
        None
    }
    /// Renumber the gates of `course` across the source's whole world
    /// ([`crate::play::check::renumber_gates`]), for the zone panel's
    /// helper. Whether anything changed; a source with no world has no
    /// course and changes nothing.
    fn renumber_gates(&mut self, _course: &str) -> bool {
        false
    }
    /// The game whose rules hide the item `root` now (#2021), for the item
    /// list's mark. `None` for an item shown, and for a source with no
    /// world.
    fn hidden_by(&self, _root: &str) -> Option<&str> {
        None
    }
}

/// What a terrain water layer draws (#1760,
/// [`GeneratorTreeSource::water_layer`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum WaterLayer {
    /// The lowest: the world's sea, all ground below its height.
    Sea,
    /// The lowest, in a square of Berlin whose core has water: Berlin's own
    /// bodies, each at its own level, in place of a sea (#1724).
    Berlin,
    /// Higher: a lake, filling the dip round its position.
    Lake,
    /// Higher, its water running past its rectangle at its height: a lake
    /// at its brim instead, the highest level its ground holds inside the
    /// rectangle (#1793), `level` metres.
    Brimmed { level: f32 },
    /// Higher, on ground at or above its height: nothing.
    Dry,
    /// Higher, its water standing at its position but held inside its
    /// rectangle at no level over its ground there (#1793): nothing.
    Spills,
}

/// The lakes a world's terrain water layers draw on its ground (#1793), for
/// the editor to tell each layer's state by: worked out again only when the
/// layers or the ground change - a lake's flood, and its brim's, is too
/// dear to run every frame its layer is selected.
#[derive(Default)]
pub(crate) struct DrawnLakes {
    /// What they were worked out from: the layers, and when the ground last
    /// changed - `None` before there is ground.
    key: Option<(
        Vec<bevy::prelude::Transform>,
        bevy::ecs::change_detection::Tick,
    )>,
    /// Each layer above the sea and the level its lake stands at - `None`
    /// where it holds none.
    levels: Vec<(bevy::prelude::Transform, Option<f32>)>,
}

impl DrawnLakes {
    /// Bring them up to `record`'s layers on `ground`, which last changed
    /// at `changed`, where either moved.
    pub(crate) fn refresh(
        &mut self,
        record: &RoomRecord,
        ground: Option<&crate::terrain::FinishedHeightMap>,
        changed: Option<bevy::ecs::change_detection::Tick>,
    ) {
        let layers = crate::pds::room::water::terrain_layers(record);
        let key = changed.map(|changed| (layers, changed));
        if key == self.key {
            return;
        }
        self.levels = match (&key, ground) {
            (Some((layers, _)), Some(ground)) => {
                let sea = crate::pds::room::water::sea_level(layers);
                layers
                    .iter()
                    .filter(|layer| sea.is_some_and(|sea| layer.translation.y > sea))
                    .map(|layer| {
                        let level = sea.and_then(|sea| {
                            crate::water::bodies::lake_over(&ground.0, layer, sea)
                                .map(|body| body.level)
                        });
                        (*layer, level)
                    })
                    .collect()
            }
            _ => Vec::new(),
        };
        self.key = key;
    }

    /// The level the lake of the layer drawn with `layer` stands at - its
    /// outer `None` where it is not known here.
    fn level(&self, layer: &bevy::prelude::Transform) -> Option<Option<f32>> {
        self.levels
            .iter()
            .find(|(drawn, _)| drawn == layer)
            .map(|&(_, level)| level)
    }
}

/// The note [`GeneratorTreeSource::grammar_seed_note`] paints for a tree
/// that `own` drawings derive with its grammars' own seeds and the
/// placements `seeded` with seeds of their own - each as its index, as the
/// Placements tab numbers it, and how many Grammar seeds it carries, an
/// instance set one per variant: none while any drawing reads the node's
/// seed, or nothing draws the tree.
fn grammar_seed_note_text(own: usize, seeded: &[(usize, usize)]) -> Option<String> {
    /// The most placements named before the rest are counted.
    const NAMED: usize = 4;
    if own > 0 || seeded.is_empty() {
        return None;
    }
    let names: Vec<String> = seeded
        .iter()
        .take(NAMED)
        .map(|(i, _)| format!("#{i}"))
        .collect();
    let rest = seeded.len().saturating_sub(NAMED);
    let (which, those, them) = match (names.as_slice(), rest, seeded) {
        ([one], _, [(_, 1)]) => (format!("placement {one}'s Grammar seed"), "that seed", "it"),
        ([one], _, _) => (
            format!("the Grammar seeds of placement {one}'s variants"),
            "those seeds",
            "them",
        ),
        (named, 0, _) => {
            let (last, first) = named.split_last().expect("two or more");
            (
                format!(
                    "the Grammar seeds of placements {} and {last}",
                    first.join(", ")
                ),
                "those seeds",
                "them",
            )
        }
        (named, rest, _) => (
            format!(
                "the Grammar seeds of placements {} and {rest} more",
                named.join(", ")
            ),
            "those seeds",
            "them",
        ),
    };
    Some(format!(
        "Drawn with {which}, so this seed changes nothing in the world. Change {those} in \
         Placements, or switch {them} off there to draw with this one."
    ))
}

/// Pending destructive tree operations awaiting confirmation (#838):
/// a root delete (cascades through referencing placements), a kind
/// change that discards tuned params or strands children, and a drag
/// that nests a placed root (#1209, the same cascade as the delete).
/// Embedded in each editor's state and threaded through
/// [`draw_generators_tab`].
#[derive(Default)]
pub(crate) struct TreeConfirms {
    pub(crate) delete: crate::ui::confirm::ConfirmState<GenNodeId>,
    pub(crate) kind: crate::ui::confirm::ConfirmState<(GenNodeId, &'static str)>,
    pub(crate) reparent: crate::ui::confirm::ConfirmState<reparent::PendingReparent>,
}

impl TreeConfirms {
    /// Drop every parked payload - an undo restore or a record swap makes
    /// the node ids they were resolved against stale.
    pub(crate) fn cancel_all(&mut self) {
        self.delete.cancel();
        self.kind.cancel();
        self.reparent.cancel();
    }
}

pub(crate) use reparent::request_root_delete;

/// `GeneratorTreeSource` adapter for the room editor: directly mutates
/// `RoomRecord::generators` and runs [`sweep_root_refs`] on root removal
/// so dangling Placement / traits entries don't survive a delete or
/// drag-out-to-promote, and [`retarget_root_refs`] on a rename so the same
/// references follow the key instead.
pub(crate) struct RoomTreeSource<'a> {
    pub(crate) record: &'a mut RoomRecord,
    /// The ground the world is drawn on, where it has been built: what a
    /// lake fills ([`GeneratorTreeSource::water_layer`]).
    ground: Option<&'a crate::terrain::FinishedHeightMap>,
    /// The lakes its layers draw there, kept by the editor (#1793): read
    /// where known, worked out where not.
    lakes: Option<&'a DrawnLakes>,
    /// The pieces the world's games hide now (#2021), which the item list
    /// marks.
    hidden: Option<&'a crate::play::rules::HiddenPieces>,
    /// Which world it is, and the openings of the others (#2101).
    openings: Option<(&'a str, &'a crate::crossing::over_there::OverThere)>,
}

impl<'a> RoomTreeSource<'a> {
    pub(crate) fn new(record: &'a mut RoomRecord) -> Self {
        Self {
            record,
            ground: None,
            lakes: None,
            hidden: None,
            openings: None,
        }
    }

    /// The source knowing which world it is and what openings others have.
    pub(crate) fn with_openings(
        mut self,
        here: &'a str,
        there: &'a crate::crossing::over_there::OverThere,
    ) -> Self {
        self.openings = Some((here, there));
        self
    }

    /// The source knowing which pieces the world's games hide now (#2021).
    pub(crate) fn with_hidden(
        mut self,
        hidden: Option<&'a crate::play::rules::HiddenPieces>,
    ) -> Self {
        self.hidden = hidden;
        self
    }

    /// The source over the ground the world is drawn on.
    pub(crate) fn with_ground(
        mut self,
        ground: Option<&'a crate::terrain::FinishedHeightMap>,
    ) -> Self {
        self.ground = ground;
        self
    }

    /// The source reading the lakes its layers draw from `lakes` (#1793).
    pub(crate) fn with_lakes(mut self, lakes: &'a DrawnLakes) -> Self {
        self.lakes = Some(lakes);
        self
    }

    /// Insert `generator` as a new root under a fresh unique name made from
    /// `prefix`. A `copy` of the item named `prefix` that lands under
    /// another name names itself by it (#2021): its references to
    /// `prefix`, such as a game in it starting itself over, now name the
    /// copy. The cap is enforced HERE, at the one insert every add path
    /// funnels through (#1210): "+ New", "+ From Inventory", "+ From
    /// Catalogue", the scene menu's Create, a drop, a drag-promotion, a
    /// Duplicate. Inserting a 257th used to let the next sanitize flush
    /// delete whichever generator sorted last alphabetically.
    fn insert_root(
        &mut self,
        prefix: &str,
        mut generator: Generator,
        copy: bool,
    ) -> Option<String> {
        if self.root_capacity_remaining() == 0 {
            return None;
        }
        let name = unique_key(&self.record.generators, prefix);
        if copy && name != prefix {
            crate::pds::rules::retarget_rule_refs(std::iter::once(&mut generator), prefix, &name);
        }
        self.record.generators.insert(name.clone(), generator);
        Some(name)
    }
}

impl GeneratorTreeSource for RoomTreeSource<'_> {
    fn instances_through_placements(&self) -> bool {
        true
    }
    fn root_names(&self) -> Vec<&str> {
        // Borrowed, not cloned (#1270 f419). The room's map holds up to
        // 256 keys and this runs twice a frame - once for the tree, once
        // for `detail`'s road scan - so cloning every key was ~512 heap
        // allocations per frame to produce a list that is only read.
        let mut names: Vec<&str> = self.record.generators.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }
    fn get_root(&self, name: &str) -> Option<&Generator> {
        self.record.generators.get(name)
    }
    fn get_root_mut(&mut self, name: &str) -> Option<&mut Generator> {
        self.record.generators.get_mut(name)
    }
    fn allow_multiple_roots(&self) -> bool {
        true
    }
    fn add_root(&mut self, prefix: &str, generator: Generator) -> Option<String> {
        self.insert_root(prefix, generator, false)
    }
    fn add_root_copy(&mut self, copied_from: &str, generator: Generator) -> Option<String> {
        self.insert_root(copied_from, generator, true)
    }
    fn root_capacity_remaining(&self) -> usize {
        crate::ui::room::caps::Cap::Generators
            .max()
            .saturating_sub(self.record.generators.len())
    }
    fn remove_root(&mut self, name: &str) -> Option<Generator> {
        let removed = self.record.generators.remove(name);
        if removed.is_some() {
            sweep_root_refs(self.record, name);
        }
        removed
    }
    fn rename_root(&mut self, from: &str, to: &str) -> bool {
        // The other half of [`sweep_root_refs`]'s rule, and it lives here
        // for the same reason: a room root is referenced by name from two
        // side-tables, so moving the key without moving the references
        // orphans them. A delete drops them; a rename carries them.
        if from == to || self.record.generators.contains_key(to) {
            return false;
        }
        let Some(generator) = self.record.generators.remove(from) else {
            return false;
        };
        self.record.generators.insert(to.to_string(), generator);
        retarget_root_refs(self.record, from, to);
        true
    }
    fn allowed_kinds_for_root(&self) -> &'static [&'static str] {
        ROOM_ROOT_KINDS
    }
    fn allowed_kinds_for_child(&self) -> &'static [&'static str] {
        ROOM_CHILD_KINDS
    }
    fn placement_ref_count(&self, root: &str) -> usize {
        // Reads the same [`placement_root`] as [`sweep_root_refs`], so it
        // cannot drift from it - this count is the "also removes N
        // placements" the delete confirm promises.
        self.record
            .placements
            .iter()
            .filter(|p| placement_root(p) == Some(root))
            .count()
    }
    fn light_refusal(&self, root: &str) -> Option<&'static str> {
        let mut placements = self
            .record
            .placements
            .iter()
            .filter(|placement| placement_root(placement) == Some(root))
            .peekable();
        let placed = placements.peek().is_some();
        (placed && placements.all(|p| matches!(p, Placement::Instances { .. }))).then_some(
            "Placed only as an instance set, whose copies draw the item's shapes \
             and nothing else: a light here shows nowhere. Place the lit part \
             as a placement of its own to light it.",
        )
    }
    fn grammar_seed_note(&self, root: &str) -> Option<String> {
        // How each placement of the tree derives its grammars, as the world
        // compiler does (`SpawnCtx::placement_shape_seed`): an absolute
        // placement with its Grammar seed or with the grammars' own; a
        // scatter or a grid with their own; an instance set with each
        // variant's seed - none set, a variantless set's one plain variant
        // included, being the grammars' own.
        let mut own = 0;
        let mut seeded = Vec::new();
        for (i, placement) in self.record.placements.iter().enumerate() {
            if placement_root(placement) != Some(root) {
                continue;
            }
            match placement {
                Placement::Absolute { seed: Some(_), .. } => seeded.push((i, 1)),
                Placement::Instances { variants, .. }
                    if !variants.is_empty() && variants.iter().all(|v| v.seed.is_some()) =>
                {
                    seeded.push((i, variants.len()))
                }
                _ => own += 1,
            }
        }
        grammar_seed_note_text(own, &seeded)
    }
    fn ground_is_berlin(&self) -> bool {
        self.record
            .geo_source
            .as_ref()
            .is_some_and(|source| source.berlin_square().is_some())
    }
    fn play_facts(&self, id: &GenNodeId) -> Option<play::PlayFacts> {
        use crate::pds::GeneratorKind;
        use crate::play::check;
        let mut node = self.record.generators.get(&id.root)?;
        for &i in &id.path {
            node = node.children.get(i)?;
        }
        let at = check::PieceAt::new(id.root.clone(), id.path.clone());
        match node.kind {
            GeneratorKind::Zone(_) => Some(play::PlayFacts {
                names: check::course_names(self.record),
                report: check::check_zone(self.record, &at, self.ground.map(|ground| &ground.0)),
                game: None,
            }),
            GeneratorKind::Collectible(_) => Some(play::PlayFacts {
                names: check::hunt_names(self.record),
                report: check::check_collectible(self.record, &at),
                game: None,
            }),
            // A game is checked as a whole, by its item's name (#2019): one
            // nested in another item is that item's to report.
            GeneratorKind::Rules(_) => Some(play::PlayFacts {
                names: check::game_names(self.record),
                report: check::check_game(self.record, &id.root),
                game: Some(check::GameChoices::of(self.record)),
            }),
            _ => None,
        }
    }
    fn opening_facts(&self, id: &GenNodeId) -> Option<opening::OpeningFacts> {
        let (here, there) = self.openings?;
        let mut node = self.record.generators.get(&id.root)?;
        for &i in &id.path {
            node = node.children.get(i)?;
        }
        if !matches!(node.kind, crate::pds::GeneratorKind::Portal { .. }) {
            return None;
        }
        let halves: Vec<(crate::pds::PlacedHalf, String)> = crate::pds::halves_of(self.record)
            .into_iter()
            .map(|placed| {
                let root = self.record.placements[placed.placement]
                    .generator_ref()
                    .unwrap_or_default()
                    .to_owned();
                (placed, root)
            })
            .collect();
        let mine = (0..halves.len())
            .filter(|&at| halves[at].1 == id.root && halves[at].0.path == id.path)
            .collect();
        Some(opening::OpeningFacts {
            here: here.to_owned(),
            halves,
            mine,
            there: there.clone(),
        })
    }
    fn renumber_gates(&mut self, course: &str) -> bool {
        crate::play::check::renumber_gates(self.record, course)
    }
    fn hidden_by(&self, root: &str) -> Option<&str> {
        self.hidden?.hidden_by(root)
    }
    fn water_layer(&self, id: &GenNodeId) -> Option<WaterLayer> {
        use crate::pds::GeneratorKind;
        let &[index] = id.path.as_slice() else {
            return None;
        };
        let root = self.record.generators.get(&id.root)?;
        let node = root.children.get(index)?;
        if !matches!(root.kind, GeneratorKind::Terrain(_))
            || !matches!(node.kind, GeneratorKind::Water { .. })
        {
            return None;
        }
        // As the world compiler tells them apart (`compile::dispatch`).
        let lowest = crate::pds::room::water::sea_level(&crate::pds::room::water::terrain_layers(
            self.record,
        ))?;
        let layer = bevy::prelude::Transform::from(&node.transform);
        if layer.translation.y <= lowest {
            let berlin = crate::world_builder::compile::water::geo_water(self.ground).is_some();
            return Some(if berlin {
                WaterLayer::Berlin
            } else {
                WaterLayer::Sea
            });
        }
        let ground = self.ground?;
        if !crate::water::bodies::holds_a_lake(&ground.0, &layer) {
            return Some(WaterLayer::Dry);
        }
        let level = self
            .lakes
            .and_then(|lakes| lakes.level(&layer))
            .unwrap_or_else(|| {
                crate::water::bodies::lake_over(&ground.0, &layer, lowest).map(|body| body.level)
            });
        Some(match level {
            Some(level) if level < layer.translation.y => WaterLayer::Brimmed { level },
            Some(_) => WaterLayer::Lake,
            None => WaterLayer::Spills,
        })
    }
}

/// `GeneratorTreeSource` adapter for the avatar visuals tree. Wraps the
/// single `Generator` root from `AvatarRecord::visuals` and exposes it
/// under a fixed display name (`"visuals"`). Refuses every multi-root
/// operation: the avatar always has exactly one visual root. Allowed
/// kinds are primitives only - see [`AVATAR_KINDS`] for the rationale.
pub(crate) struct AvatarVisualsTreeSource<'a> {
    pub(crate) visuals: &'a mut Generator,
}

impl<'a> AvatarVisualsTreeSource<'a> {
    pub(crate) fn new(visuals: &'a mut Generator) -> Self {
        Self { visuals }
    }

    /// Fixed root key the avatar tree exposes through the source. The
    /// underlying `AvatarRecord` doesn't actually carry per-root names -
    /// it has a single anonymous root - but the tree-view widget keys on
    /// `(root, path)` so we hand it a stable string here.
    ///
    /// The string itself lives with the record it addresses
    /// ([`crate::pds::avatar::VISUALS_ROOT_NAME`], #1297): the world
    /// compiler builds the same key and should not have to read a panel
    /// module to learn it.
    pub(crate) const ROOT_NAME: &'static str = crate::pds::avatar::VISUALS_ROOT_NAME;
}

impl GeneratorTreeSource for AvatarVisualsTreeSource<'_> {
    fn root_names(&self) -> Vec<&str> {
        vec![Self::ROOT_NAME]
    }
    fn get_root(&self, name: &str) -> Option<&Generator> {
        if name == Self::ROOT_NAME {
            Some(self.visuals)
        } else {
            None
        }
    }
    fn get_root_mut(&mut self, name: &str) -> Option<&mut Generator> {
        if name == Self::ROOT_NAME {
            Some(self.visuals)
        } else {
            None
        }
    }
    fn allow_multiple_roots(&self) -> bool {
        false
    }
    fn add_root(&mut self, _prefix: &str, _generator: Generator) -> Option<String> {
        // Single-root sources never accept new roots. Drag-promotion
        // (inner → root) is filtered out upstream by
        // `allow_multiple_roots == false`.
        None
    }
    fn remove_root(&mut self, _name: &str) -> Option<Generator> {
        // Removing the avatar's only root would leave the chassis with no
        // visuals - refuse and let the caller treat the operation as a
        // no-op. The root delete menu item still appears because hiding
        // it would require a separate trait method; clicking it just
        // does nothing.
        None
    }
    fn allowed_kinds_for_root(&self) -> &'static [&'static str] {
        AVATAR_KINDS
    }
    fn allowed_kinds_for_child(&self) -> &'static [&'static str] {
        AVATAR_KINDS
    }
    fn root_spin_refusal(&self) -> Option<&'static str> {
        Some(
            "The root of a body's visuals cannot turn, slide or swell: its gait \
             moves it every frame. Move a part below it - a wheel, a rotor - \
             instead.",
        )
    }
    fn part_size_ceiling(&self) -> f32 {
        crate::pds::sanitize::limits::MAX_AVATAR_PRIM_DIM_M
    }
}

/// `GeneratorTreeSource` adapter for one worn item's tree (#1098): the
/// attachment record's `item` generator under its record key as the root
/// name, so the tree-view keys `(rkey, path)` match the
/// [`AttachmentPrim`](crate::world_builder::AttachmentPrim) markers the
/// spawned prop carries. Single-root, primitives-only - the same
/// vocabulary as the avatar visuals tree, because a worn item is
/// sanitised with the same avatar rules.
pub(crate) struct AttachmentTreeSource<'a> {
    pub(crate) rkey: String,
    pub(crate) item: &'a mut Generator,
}

impl<'a> AttachmentTreeSource<'a> {
    pub(crate) fn new(rkey: &str, item: &'a mut Generator) -> Self {
        Self {
            rkey: rkey.to_string(),
            item,
        }
    }
}

impl GeneratorTreeSource for AttachmentTreeSource<'_> {
    /// No branch of `pick_on_scene_click` records a face for a worn part
    /// (#1237 f140), so the Faces panel's "Pick from scene" toggle is
    /// hidden here rather than offered and unable to work. The face
    /// dropdown next to it is unaffected - overrides on worn parts are
    /// fine, it is only the viewport route that has no return path.
    fn resolves_face_picks(&self) -> bool {
        false
    }
    fn root_names(&self) -> Vec<&str> {
        vec![&self.rkey]
    }
    fn get_root(&self, name: &str) -> Option<&Generator> {
        (name == self.rkey).then_some(&*self.item)
    }
    fn get_root_mut(&mut self, name: &str) -> Option<&mut Generator> {
        (name == self.rkey).then_some(&mut *self.item)
    }
    fn allow_multiple_roots(&self) -> bool {
        false
    }
    fn add_root(&mut self, _prefix: &str, _generator: Generator) -> Option<String> {
        None
    }
    fn remove_root(&mut self, _name: &str) -> Option<Generator> {
        // A worn item's root IS the item; taking it off is the Attachments
        // tab's job, not a tree delete.
        None
    }
    fn allowed_kinds_for_root(&self) -> &'static [&'static str] {
        AVATAR_KINDS
    }
    fn allowed_kinds_for_child(&self) -> &'static [&'static str] {
        AVATAR_KINDS
    }
    /// A worn prop is sanitised as a body's parts are.
    fn part_size_ceiling(&self) -> f32 {
        crate::pds::sanitize::limits::MAX_AVATAR_PRIM_DIM_M
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_generators_tab(
    ui: &mut egui::Ui,
    source: &mut dyn GeneratorTreeSource,
    // Everything this tree keeps across frames: the selected row, the
    // widget's expansion state, the one-shot focus request, the rename
    // modal and the parked confirms (#1161). Six loose parameters until
    // the three hosts - the room's generators, the avatar's visuals and
    // one worn item's parts - were given the same struct to own.
    panel: &mut TreePanelState,
    inventory: Option<bevy::prelude::Mut<'_, LiveInventoryRecord>>,
    audio_editor: &mut super::audio::AudioEditorState,
    // Grammar compile outcomes (#829), rendered by the L-system / Shape
    // forges in the detail panel.
    grammar_diag: &crate::world_builder::grammar_diag::GrammarDiagnostics,
    dirty: &mut bool,
    // In-scene blob element selection (#705), threaded to the BlobGroup
    // detail editor so its rows mirror the scene proxies' gizmo state.
    blob_selected_element: &mut Option<usize>,
    // Toast channel + session clock for structural-op feedback (#841's
    // Save-to-Inventory success/full toasts).
    toasts: &mut crate::notify::Toasts,
    now: f64,
    // Undo-entry label channel (#865), pre-bound to the hosting editor's
    // slot so this shared widget stays editor-agnostic.
    label: &mut crate::ui::undo::LabelSlot,
    // Live road-network stats for the RoadNetwork detail readout (#888).
    // `None` for tree sources that can't grow roads (the avatar editor).
    road_stats: Option<&crate::terrain::RoadPanelStats>,
    // What the terrain's Grass section shows of the world, and its Match
    // the tufts out-channel (#1700). `None` for sources with no world.
    grass: Option<&mut super::grass::GrassPanel<'_>>,
    // Click-to-pick face selection (#961), shared with the scene click
    // handler that arms it - the Faces panel's other way in.
    face_pick: &mut crate::editor_gizmo::FacePick,
    // The signed-in owner's DID (#1239 f78), for the tree's catalogue
    // menus. See `draw_tree_panel`.
    owner_did: &str,
    // Out-channel (#1239 f81): the root the user asked to be PLACED in the
    // world. Performed by the caller, which is the only level holding the
    // record's placements, the player's pose and the tab state. `None` at
    // sources with no placement layer.
    place_root: &mut Option<String>,
    // Substring filter over root names (#1244 f414).
    filter: &mut String,
    // The editor's one-node clipboard (#1244 f422).
    clipboard: &mut Option<Generator>,
    // The asset caches + retry channel (#1246): every field naming a
    // fetched image or sound says what happened to it.
    assets: &mut super::assets::AssetPanel<'_>,
) {
    // Inventory now flows only into the tree panel (for the root-level
    // "+ From Inventory" toolbar, the per-row "+ From Inventory" submenu,
    // and the apply step's "Save to Inventory" write). The detail panel
    // never touches inventory anymore - its inventory-child picker moved
    // into the row context menu in issue #159.
    egui::Panel::left("generators_tree_panel")
        .resizable(true)
        .default_size(260.0)
        .min_size(180.0)
        .show(ui, |ui| {
            tree::draw_tree_panel(
                ui, source, panel, inventory, dirty, toasts, now, label, owner_did, filter,
                clipboard,
            );
        });

    egui::CentralPanel::default().show(ui, |ui| {
        // "This exists but is not in the world" (#1239 f81). The concept
        // split - generator = blueprint, placement = instance - is real
        // and worth keeping, but it was taught only by failure: "+ New"
        // put a row in the tree, selected it, and changed nothing in the
        // 3D view, while "+ From Catalogue" and drag-to-place both DO
        // produce visible objects. That made the primary create button
        // look broken rather than different.
        if source.instances_through_placements()
            && let Some(root) = panel.selection.root.as_deref()
            && panel
                .selection
                .path
                .as_deref()
                .is_some_and(<[usize]>::is_empty)
            && source.placement_ref_count(root) == 0
            // A game's rules run unplaced (#2021): nothing to offer.
            && source
                .get_root(root)
                .is_none_or(|node| super::construct::wants_a_placement(node.kind_tag()))
        {
            let theme = crate::ui::theme::current(ui.ctx());
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(theme.status.warn, "Not in the world yet.");
                if ui
                    .button("Place it at my position")
                    .on_hover_text(
                        "Adds a placement pointing at this item. An item is \
                         the thing you build; a placement is where a copy of \
                         it stands.",
                    )
                    .clicked()
                {
                    *place_root = Some(root.to_string());
                }
            });
            ui.separator();
        }
        detail::draw_detail_panel(
            ui,
            source,
            &mut panel.selection,
            audio_editor,
            grammar_diag,
            dirty,
            blob_selected_element,
            &mut panel.confirms.kind,
            label,
            road_stats,
            grass,
            face_pick,
            assets,
        );
    });

    // Answer the confirms parked by the panels above. Rendering them
    // here - with the tree source still in scope - means the payloads
    // can re-resolve their nodes at apply time, so a confirm is safe
    // even if the selection moved while the dialog was up.
    if let Some(id) = panel.confirms.delete.show(ui.ctx(), "tree-delete") {
        // Blast radius measured BEFORE the sweep, so the undo toast can
        // say what the cascade actually took with it.
        let placements = source.placement_ref_count(&id.root);
        label.set(if placements > 0 {
            format!(
                "delete of {} + {placements} placement{}",
                id.root,
                if placements == 1 { "" } else { "s" }
            )
        } else {
            format!("delete of {}", id.root)
        });
        source.remove_root(&id.root);
        panel.selection.clear();
        panel.view.set_selected(Vec::new());
        *dirty = true;
    }
    if let Some((id, kind_tag)) = panel.confirms.kind.show(ui.ctx(), "tree-kind-change")
        && let Some(node) = reparent::find_node_mut(source, &id)
    {
        label.set(format!("kind change to {kind_tag}"));
        super::construct::apply_kind_change(node, kind_tag);
        *dirty = true;
    }
    if let Some(reparent::PendingReparent {
        source: drag_source,
        target,
        position,
    }) = panel.confirms.reparent.show(ui.ctx(), "tree-nest")
    {
        reparent::apply_reparent(source, panel, drag_source, target, position, dirty, label);
    }
}

/// The root key a `Placement` instances, or `None` for the forward-compat
/// `Unknown` catch-all whose `generator_ref` we cannot see. Every
/// reference-integrity walk over `RoomRecord::placements` goes through
/// this and [`placement_root_mut`] so that "which placements point at this
/// root" is answered in one place: [`sweep_root_refs`] drops them,
/// [`retarget_root_refs`] moves them, and
/// [`GeneratorTreeSource::placement_ref_count`] counts them.
fn placement_root(placement: &Placement) -> Option<&str> {
    placement.generator_ref()
}

/// [`placement_root`] for the walks that rewrite the key.
fn placement_root_mut(placement: &mut Placement) -> Option<&mut String> {
    match placement {
        Placement::Absolute { generator_ref, .. }
        | Placement::Scatter { generator_ref, .. }
        | Placement::Grid { generator_ref, .. }
        | Placement::Instances { generator_ref, .. } => Some(generator_ref),
        Placement::Unknown => None,
    }
}

/// Remove every `Placement` that instances the deleted root and drop the
/// matching `traits` entry. Forward-compat `Placement::Unknown` rows
/// survive - see [`placement_root`].
///
/// This is the DELETE half of the room's root reference-integrity rule;
/// [`retarget_root_refs`] is the rename half. Both are reached through
/// [`RoomTreeSource`]'s [`GeneratorTreeSource`] impl, never open-coded by
/// a caller.
fn sweep_root_refs(record: &mut RoomRecord, deleted_root: &str) {
    record
        .placements
        .retain(|p| placement_root(p) != Some(deleted_root));
    record.traits.remove(deleted_root);
}

/// Point every `Placement`, the `traits` entry and every game's rule
/// reference (#2019) that named `from` at `to`. The RENAME half of the rule
/// [`sweep_root_refs`] documents - which leaves rule references alone on a
/// delete: a rule naming a piece that is gone is the check's to report.
///
/// A placement whose `generator_ref` the world compiler cannot resolve
/// spawns nothing, and `RoomRecord::traits` is keyed on generator name, so
/// a rename that skips this step silently unbuilds the renamed generator
/// and strands its ECS trait bindings (`collider_heightfield` and
/// friends). Callers come through
/// [`GeneratorTreeSource::rename_root`], which has already moved the key.
fn retarget_root_refs(record: &mut RoomRecord, from: &str, to: &str) {
    for generator_ref in record.placements.iter_mut().filter_map(placement_root_mut) {
        if generator_ref == from {
            *generator_ref = to.to_string();
        }
    }
    if let Some(traits) = record.traits.remove(from) {
        record.traits.insert(to.to_string(), traits);
    }
    crate::pds::rules::retarget_rule_refs(record.generators.values_mut(), from, to);
}

#[cfg(test)]
mod source_facts_tests {
    use super::*;
    use crate::pds::{GeoSource, InstanceVariant};
    use crate::ui::room::placements::{
        new_absolute_placement, new_instances_placement, new_scatter_placement,
    };

    /// #1573: what the note says, for one placement with a seed of its
    /// own, a few, and more than it names; and that it says nothing while
    /// any drawing reads the node's seed, or nothing draws the tree.
    #[test]
    fn the_seed_note_names_the_placements_that_draw_the_tree() {
        assert_eq!(grammar_seed_note_text(0, &[]), None, "nothing draws it");
        assert_eq!(
            grammar_seed_note_text(1, &[(0, 1)]),
            None,
            "one draws with it"
        );
        let one = grammar_seed_note_text(0, &[(3, 1)]).expect("one placement");
        assert_eq!(
            one,
            "Drawn with placement #3's Grammar seed, so this seed changes nothing in the \
             world. Change that seed in Placements, or switch it off there to draw with \
             this one."
        );
        // An instance set of one variant has one Grammar seed; of several,
        // one per variant, each switched off on its own.
        assert_eq!(grammar_seed_note_text(0, &[(3, 1)]), Some(one));
        let set = grammar_seed_note_text(0, &[(3, 2)]).expect("a set of two variants");
        assert_eq!(
            set,
            "Drawn with the Grammar seeds of placement #3's variants, so this seed changes \
             nothing in the world. Change those seeds in Placements, or switch them off \
             there to draw with this one."
        );
        let few = grammar_seed_note_text(0, &[(0, 1), (2, 3), (5, 1)]).expect("three placements");
        assert!(
            few.starts_with("Drawn with the Grammar seeds of placements #0, #2 and #5, "),
            "{few}"
        );
        assert!(few.contains("Change those seeds in Placements, or switch them off"));
        let six: Vec<(usize, usize)> = (0..6).map(|i| (i, 1)).collect();
        let many = grammar_seed_note_text(0, &six).expect("six placements");
        assert!(
            many.starts_with(
                "Drawn with the Grammar seeds of placements #0, #1, #2, #3 and 2 more, "
            ),
            "{many}"
        );
    }

    /// THE SEQUENCE (#1573): an owner places a grammar building, gives the
    /// placement a Grammar seed of its own so it draws apart from its
    /// namesakes, and later opens the item to try another Seed - which
    /// moves nothing, because the placement's seed is the one drawn. The
    /// note is there exactly while no drawing of the tree reads the node's
    /// seed: an absolute placement with a seed, an instance set whose every
    /// variant carries one. A scatter, an unseeded placement, and a set
    /// with no variants, which draws one plain copy of the item, read it.
    #[test]
    fn the_seed_note_shows_only_where_no_drawing_reads_the_nodes_seed() {
        let absolute = |root: &str, seed: Option<u64>| {
            let mut placement = new_absolute_placement(root.into(), [0.0, 0.0]);
            if let Placement::Absolute { seed: slot, .. } = &mut placement {
                *slot = seed;
            }
            placement
        };
        let set = |seeds: &[Option<u64>]| {
            let mut placement = new_instances_placement("house".into(), [0.0, 0.0]);
            if let Placement::Instances { variants, .. } = &mut placement {
                *variants = seeds
                    .iter()
                    .map(|&seed| InstanceVariant {
                        seed,
                        ..Default::default()
                    })
                    .collect();
            }
            placement
        };
        let note = |placements: Vec<Placement>| {
            let mut record = RoomRecord {
                placements,
                ..crate::seeded_defaults::build_room_for_did("")
            };
            RoomTreeSource::new(&mut record).grammar_seed_note("house")
        };
        assert_eq!(note(Vec::new()), None, "an item placed nowhere");
        assert_eq!(note(vec![absolute("house", None)]), None);
        let seeded = note(vec![absolute("house", Some(7))]).expect("seeded");
        assert!(seeded.starts_with("Drawn with placement #0's Grammar seed"));
        assert_eq!(
            note(vec![absolute("house", Some(7)), absolute("house", None)]),
            None,
            "one placement draws with the node's seed"
        );
        assert_eq!(
            note(vec![
                absolute("house", Some(7)),
                new_scatter_placement("house".into(), [0.0, 0.0]),
            ]),
            None,
            "a scatter draws with the node's seed"
        );
        let beside = note(vec![
            new_scatter_placement("shed".into(), [0.0, 0.0]),
            absolute("house", Some(7)),
        ])
        .expect("another item's placements do not count");
        assert!(beside.starts_with("Drawn with placement #1's Grammar seed"));
        assert_eq!(note(vec![set(&[])]), None, "a variantless set");
        assert_eq!(note(vec![set(&[Some(1), None])]), None, "a plain variant");
        let variants = note(vec![set(&[Some(1), Some(2)])]).expect("every variant seeded");
        assert!(variants.starts_with("Drawn with the Grammar seeds of placement #0's variants, "));
        let both = note(vec![absolute("house", Some(7)), set(&[Some(1), Some(2)])])
            .expect("every drawing seeded");
        assert!(both.starts_with("Drawn with the Grammar seeds of placements #0 and #1, "));
    }

    /// #1642: the ground is Berlin's where the record draws a square of
    /// Berlin, not another dataset's square or none.
    #[test]
    fn the_ground_is_berlin_where_the_record_draws_a_berlin_square() {
        let square = geodata::GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        let berlin = |geo_source| {
            let mut record = RoomRecord {
                geo_source,
                ..crate::seeded_defaults::build_room_for_did("")
            };
            RoomTreeSource::new(&mut record).ground_is_berlin()
        };
        assert!(berlin(Some(GeoSource::berlin(square))));
        assert!(!berlin(None));
        assert!(!berlin(Some(GeoSource {
            dataset: "hamburg".into(),
            ..GeoSource::berlin(square)
        })));
        let mut visuals = Generator::default_cuboid();
        assert!(!AvatarVisualsTreeSource::new(&mut visuals).ground_is_berlin());
    }

    /// #2019: an editor rename carries every rule reference to the piece -
    /// a `piece`, an `areas` entry, an `area`, a `game` - in a game at the
    /// root and one nested in another item, the game's own name included
    /// when it is the game renamed; a delete leaves them, for the check to
    /// name the piece that is gone.
    #[test]
    fn a_rename_carries_rule_references_and_a_delete_leaves_them() {
        use crate::pds::{
            AreaParts, EnteredParts, GameParts, GeneratorKind, PieceParts, Rule, RuleAction,
            RuleTrigger, RulesParams,
        };
        let game = |lamp: &str, plate: &str, tower: &str| {
            GeneratorKind::Rules(RulesParams {
                rules: vec![Rule::new(
                    RuleTrigger::Entered(EnteredParts {
                        areas: vec![plate.into(), "other".into()],
                        ..Default::default()
                    }),
                    vec![
                        RuleAction::Hide(PieceParts {
                            piece: lamp.into(),
                            ..Default::default()
                        }),
                        RuleAction::MoveTo(AreaParts {
                            area: plate.into(),
                            ..Default::default()
                        }),
                        RuleAction::StartOver(GameParts {
                            game: tower.into(),
                            ..Default::default()
                        }),
                    ],
                )],
                ..Default::default()
            })
        };
        let mut record = crate::seeded_defaults::build_room_for_did("");
        for key in ["lamp", "plate", "other"] {
            record
                .generators
                .insert(key.into(), Generator::default_cuboid());
        }
        record.generators.insert(
            "Tower".into(),
            Generator::from_kind(game("lamp", "plate", "Tower")),
        );
        let mut holder = Generator::default_cuboid();
        holder
            .children
            .push(Generator::from_kind(game("lamp", "plate", "Tower")));
        record.generators.insert("holder".into(), holder);

        let mut source = RoomTreeSource::new(&mut record);
        assert!(source.rename_root("lamp", "lantern"));
        assert!(source.rename_root("plate", "plate 1"));
        assert!(source.rename_root("Tower", "Keep"));
        assert_eq!(
            record.generators["Keep"].kind,
            game("lantern", "plate 1", "Keep")
        );
        assert_eq!(
            record.generators["holder"].children[0].kind,
            game("lantern", "plate 1", "Keep")
        );

        let mut source = RoomTreeSource::new(&mut record);
        assert!(source.remove_root("lantern").is_some());
        assert_eq!(
            record.generators["Keep"].kind,
            game("lantern", "plate 1", "Keep"),
            "a delete leaves the references"
        );
    }
}

#[cfg(test)]
mod water_layer_tests {
    use super::*;
    use crate::pds::{Fp3, GeneratorKind, TransformData};

    /// #1760: a Terrain's lowest Water child is the sea, a higher one a
    /// lake where its position stands in a dip and nothing where it stands
    /// on ground at or above its height - and, where its water would run
    /// past its rectangle (#1793), a lake at its brim, or nothing where no
    /// level over its ground holds - which needs the ground, so it is told
    /// only once there is some - and no other node is a layer.
    #[test]
    fn a_terrain_water_child_is_told_as_sea_lake_brimmed_dry_or_spilling() {
        // Flat at 10 m, with a hollow at 4 m round (20, 0).
        let mut hm = bevy_symbios_ground::HeightMap::new(41, 41, 2.0);
        for z in 0..41 {
            for x in 0..41 {
                let (wx, wz) = (x as f32 * 2.0 - 40.0, z as f32 * 2.0 - 40.0);
                let hollow = ((wx - 20.0).powi(2) + wz.powi(2)).sqrt() < 8.0;
                hm.set(x, z, if hollow { 4.0 } else { 10.0 });
            }
        }
        let ground = crate::terrain::FinishedHeightMap(hm, None);
        let mut terrain = Generator::from_kind(GeneratorKind::Terrain(Default::default()));
        for (x, level) in [(0.0, 0.0), (20.0, 6.0), (-20.0, 6.0)] {
            let mut water = Generator::from_kind(GeneratorKind::Water {
                surface: Default::default(),
            });
            water.transform = TransformData {
                translation: Fp3([x, level, 0.0]),
                ..Default::default()
            };
            terrain.children.push(water);
        }
        terrain.children.push(Generator::default_cuboid());
        // The hollow's water in a rectangle 2 m round its middle: it would
        // run past it onto the hollow's floor (#1793).
        let mut spills = Generator::from_kind(GeneratorKind::Water {
            surface: Default::default(),
        });
        spills.transform = TransformData {
            translation: Fp3([20.0, 6.0, 0.0]),
            scale: Fp3([0.05, 1.0, 0.05]),
            ..Default::default()
        };
        terrain.children.push(spills);
        // Over the flat, its water would run past its rectangle's west edge
        // onto ground at 10 m: it stands at 10 m, filling the hollow.
        let mut brimmed = Generator::from_kind(GeneratorKind::Water {
            surface: Default::default(),
        });
        brimmed.transform = TransformData {
            translation: Fp3([20.0, 12.0, 0.0]),
            ..Default::default()
        };
        terrain.children.push(brimmed);
        let mut record = crate::seeded_defaults::build_room_for_did("");
        record.generators.clear();
        record.generators.insert("land".into(), terrain);
        let child = |i: usize| GenNodeId {
            root: "land".into(),
            path: vec![i],
        };

        let source = RoomTreeSource::new(&mut record).with_ground(Some(&ground));
        assert_eq!(source.water_layer(&child(0)), Some(WaterLayer::Sea));
        assert_eq!(source.water_layer(&child(1)), Some(WaterLayer::Lake));
        assert_eq!(source.water_layer(&child(2)), Some(WaterLayer::Dry));
        assert_eq!(source.water_layer(&child(3)), None, "a box is no layer");
        assert_eq!(source.water_layer(&child(4)), Some(WaterLayer::Spills));
        assert_eq!(
            source.water_layer(&child(5)),
            Some(WaterLayer::Brimmed { level: 10.0 })
        );
        // The editor's own reading, kept until the layers or the ground
        // change (#1793), answers the same.
        let told: Vec<_> = (0..6).map(|i| source.water_layer(&child(i))).collect();
        let mut lakes = DrawnLakes::default();
        lakes.refresh(
            &record,
            Some(&ground),
            Some(bevy::ecs::change_detection::Tick::new(1)),
        );
        assert_eq!(lakes.levels.len(), 4, "the four layers over the sea");
        let source = RoomTreeSource::new(&mut record)
            .with_ground(Some(&ground))
            .with_lakes(&lakes);
        let kept: Vec<_> = (0..6).map(|i| source.water_layer(&child(i))).collect();
        assert_eq!(kept, told);
        assert_eq!(source.water_layer(&GenNodeId::root("land")), None);

        let unbuilt = RoomTreeSource::new(&mut record);
        assert_eq!(unbuilt.water_layer(&child(0)), Some(WaterLayer::Sea));
        assert_eq!(unbuilt.water_layer(&child(1)), None, "no ground yet");

        // In a square of Berlin whose core has water, the lowest draws
        // Berlin's own bodies in place of a sea (#1724).
        let water = vec![Some(geodata::berlin::LandUse::Water); 41 * 41];
        let bodies = crate::terrain::geo::GeoGround::water_of_cover(&ground.0, &water, 5.0);
        let berlin = crate::terrain::FinishedHeightMap(
            ground.0.clone(),
            Some(crate::terrain::geo::GeoGround::from_cover(
                41, 2.0, water, bodies,
            )),
        );
        let source = RoomTreeSource::new(&mut record).with_ground(Some(&berlin));
        assert_eq!(source.water_layer(&child(0)), Some(WaterLayer::Berlin));
    }
}

#[cfg(test)]
mod attachment_source_tests {
    use super::*;

    /// The worn-item source is single-root under the record key (#1098):
    /// that key is what the spawned `AttachmentPrim` markers carry, so the
    /// tree's `(root, path)` ids and the scene's markers agree by name.
    #[test]
    fn the_attachment_source_is_single_root_under_its_record_key() {
        let mut item = Generator::default_cuboid();
        item.children.push(Generator::default_cuboid());
        let mut source = AttachmentTreeSource::new("3jzfcijpj2z2a", &mut item);
        assert_eq!(source.root_names(), vec!["3jzfcijpj2z2a".to_string()]);
        assert!(source.get_root("3jzfcijpj2z2a").is_some());
        assert!(source.get_root("other").is_none());
        assert!(!source.allow_multiple_roots());
        assert!(
            source.add_root("x", Generator::default_cuboid()).is_none(),
            "a worn item has exactly one root"
        );
        assert!(
            source.remove_root("3jzfcijpj2z2a").is_none(),
            "taking an item off is not a tree delete"
        );
        source
            .get_root_mut("3jzfcijpj2z2a")
            .expect("root")
            .children
            .push(Generator::default_cuboid());
        assert_eq!(item.children.len(), 2, "edits land on the worn copy");
    }

    /// #1237 f140. Sequence: open a worn hat's Parts editor, click "Pick
    /// from scene", click the brim - nothing happens, ever, and the button
    /// stays lit. `pick_on_scene_click` records a face on the room-prim
    /// and avatar-visuals branches only, and `take_for` matches on a root
    /// the worn-part branch never produces. The control was visible,
    /// enabled, unable to work, and its stuck arm suppressed
    /// click-to-deselect everywhere else in the app.
    #[test]
    fn only_trees_a_scene_click_can_address_offer_the_face_picker() {
        let mut record = crate::seeded_defaults::build_room_for_did("");
        assert!(RoomTreeSource::new(&mut record).resolves_face_picks());

        let mut visuals = Generator::default();
        assert!(
            AvatarVisualsTreeSource::new(&mut visuals).resolves_face_picks(),
            "the avatar visuals branch DOES record faces"
        );

        let mut item = Generator::default();
        assert!(
            !AttachmentTreeSource::new("3jzfcijpj2z2a", &mut item).resolves_face_picks(),
            "a worn part has no return path, so the toggle must not be drawn"
        );
    }

    /// #1239 f78. Sequence: add a theme Monument from the TREE's "+ From
    /// Catalogue" and its portrait panel is permanently blank; add the
    /// same item by dragging it out of the Catalogue window and your own
    /// profile picture appears. Both tree entry points passed the empty
    /// string as the local DID, which every monument threads into a
    /// `SignSource::DidPfp` at stamp time; the fetch for an empty DID
    /// fails silently, so the author saw an unexplained grey rectangle
    /// with no path to a fix short of the Raw JSON tab.
    #[test]
    fn a_catalogue_stamp_from_the_tree_carries_the_owner() {
        let owner = "did:plc:owner";
        let entry = crate::catalogue::ENTRIES
            .iter()
            .find(|e| e.slug() == "ancient_monument")
            .expect("the ancient monument is catalogued");
        let stamped = entry.build(owner);
        let mut dids = Vec::new();
        collect_pfp_dids(&stamped, &mut dids);
        assert!(
            !dids.is_empty(),
            "precondition: this entry personalises on the owner's DID"
        );
        for did in &dids {
            assert_eq!(did, owner, "the tree menu must stamp the real owner");
        }

        // …and the empty DID the tree used to pass is exactly what
        // produces the blank panel.
        let mut blank = Vec::new();
        collect_pfp_dids(&entry.build(""), &mut blank);
        assert!(blank.iter().all(String::is_empty));
    }

    /// Walk a stamped generator for every `SignSource::DidPfp` DID.
    #[cfg(test)]
    fn collect_pfp_dids(node: &Generator, out: &mut Vec<String>) {
        if let crate::pds::GeneratorKind::Sign { source, .. } = &node.kind
            && let crate::pds::generator::SignSource::DidPfp { did } = source
        {
            out.push(did.clone());
        }
        for child in &node.children {
            collect_pfp_dids(child, out);
        }
    }

    /// #1239 f81. Sequence: click "+ New → Cuboid" in the World Editor.
    /// The row appears and is selected, and absolutely nothing changes in
    /// the 3D view - the compiler builds exclusively from
    /// `record.placements`, so a generator with no placement spawns no
    /// entity, and the gizmo has nothing to attach to either. Nothing in
    /// the tree, the detail panel or the empty state mentioned it.
    #[test]
    fn a_room_root_with_no_placement_is_known_to_be_unplaced() {
        let mut record = crate::seeded_defaults::build_room_for_did("");
        record.placements.clear();
        record.generators.clear();
        {
            let mut source = RoomTreeSource::new(&mut record);
            assert!(source.instances_through_placements());
            let name = source
                .add_root("cuboid", Generator::default())
                .expect("a fresh room takes a root");
            assert_eq!(
                source.placement_ref_count(&name),
                0,
                "'+ New' adds a blueprint, not an instance - this is the banner's trigger"
            );
        }
        // An avatar's visuals tree has no placement layer at all, so the
        // banner must never appear there.
        let mut visuals = Generator::default();
        assert!(!AvatarVisualsTreeSource::new(&mut visuals).instances_through_placements());
        let mut item = Generator::default();
        assert!(
            !AttachmentTreeSource::new("3jzfcijpj2z2a", &mut item).instances_through_placements()
        );
    }
}
