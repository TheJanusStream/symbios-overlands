//! Carrying a thing to where it goes (#2083): the thing itself, see-through,
//! under the pointer, on whatever would hold it there, facing the person,
//! until it is let go of.
//!
//! One armed [`PendingGeneratorDrop`] is carried in one of three ways: a
//! drag out of the Inventory or the Catalogue, let go of by the button; a
//! thing picked by the Catalogue's Place button
//! ([`PendingGeneratorDrop::begin_placing`]), set down by the next click in
//! the world; or a thing that stands there already, lifted by its bar's
//! Move ([`PendingGeneratorDrop::lift`]) and set down the same way. What
//! follows the pointer is what will stand: [`carry_thing`] finds the spot
//! and [`super::handle_generator_drop`] uses the spot it found.
//!
//! The mouse wheel turns the carried thing, and the camera does not hear it
//! meanwhile.

use avian3d::prelude::{Sensor, SpatialQuery, SpatialQueryFilter};
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::message::Messages;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::EguiContexts;

use crate::pds::{Fp3, Fp4, Generator, Placement, RoomRecord, TransformData};
use crate::state::{LiveInventoryRecord, LiveRoomRecord};
use crate::weathered::WeatheredMaterial;
use crate::world_builder::PlacementMarker;
use crate::world_builder::instances::InstanceCopyOf;

use super::{DropSource, PendingGeneratorDrop};

/// How far one notch of the wheel turns a carried thing (degrees).
const TURN_PER_NOTCH_DEG: f32 = 15.0;

/// Pixels a trackpad scrolls for one notch.
const PIXELS_PER_NOTCH: f32 = 100.0;

/// How much of a carried thing is seen.
const GHOST_ALPHA: f32 = 0.75;

/// How far a spot may be from the eye (m).
const REACH_M: f32 = 4096.0;

/// The least upward lean of a surface something can stand on: past 60
/// degrees it is a wall, and the thing goes to the foot of it.
const STANDS_ON: f32 = 0.5;

/// Half a thing's width while it is not drawn yet (m).
const UNKNOWN_HALF_M: f32 = crate::config::ui::drop_preview::DEFAULT_RADIUS_M;

/// Where a carried thing would stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Landing {
    pub(crate) at: Vec3,
    /// On the ground, which it then follows when the ground is reshaped; or
    /// on something standing there, whose height it keeps.
    pub(crate) on_ground: bool,
    pub(crate) rotation: Quat,
}

/// What is being carried, frame by frame.
#[derive(Resource, Default)]
pub struct Carried {
    /// What is drawn, and the armed name and source it is drawn for.
    ghost: Option<(Entity, String, DropSource, Option<usize>)>,
    /// How far the wheel has turned it (radians).
    turn: f32,
    pub(crate) landing: Option<Landing>,
    /// Half the ghost's width, once it is drawn (m).
    pub(crate) half: Option<f32>,
}

/// A mesh of the carried thing drawn see-through, and the material it is a
/// see-through copy of: its textures arrive on that one when they are baked.
#[derive(Component)]
pub(crate) struct SeeThrough<M: Material>(Handle<M>);

/// What a carried thing may stand on, and where it would.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Surfaces<'w, 's> {
    spatial: SpatialQuery<'w, 's>,
    terrain: Query<'w, 's, (), With<crate::terrain::TerrainMesh>>,
    /// The inside of a tunnel (#2122) holds things up as the ground does;
    /// but what is put there keeps its height, for the ground's is the hill's.
    tunnels: Query<'w, 's, (), With<crate::terrain::TunnelPart>>,
    placed: Query<'w, 's, &'static PlacementMarker>,
    copies: Query<'w, 's, (), With<InstanceCopyOf>>,
    sensors: Query<'w, 's, (), With<Sensor>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Surfaces<'_, '_> {
    /// Whether the collider `entity` holds something up: the ground, or
    /// solid part of a placed thing - not somebody's body, a doorway's
    /// trigger, or the thing being moved itself.
    fn holds(&self, entity: Entity, but: Option<usize>) -> bool {
        if self.terrain.contains(entity) || self.tunnels.contains(entity) {
            return true;
        }
        if self.sensors.contains(entity) {
            return false;
        }
        if self.copies.contains(entity) {
            return true;
        }
        std::iter::successors(Some(entity), |at| {
            self.parents.get(*at).ok().map(ChildOf::parent)
        })
        .find_map(|at| self.placed.get(at).ok())
        .is_some_and(|marker| Some(marker.0) != but)
    }

    /// Where a ray meets the ground, whatever stands before it.
    pub(crate) fn ground(&self, ray: Ray3d) -> Option<Vec3> {
        let hit = self.spatial.cast_ray_predicate(
            ray.origin,
            ray.direction,
            REACH_M,
            true,
            &SpatialQueryFilter::default(),
            &|entity| self.terrain.contains(entity) || self.tunnels.contains(entity),
        )?;
        Some(ray.origin + *ray.direction * hit.distance)
    }

    /// The nearest surface along a ray: where, which way it faces, and
    /// whether it is the ground.
    fn first(&self, from: Vec3, toward: Dir3, but: Option<usize>) -> Option<(Vec3, Vec3, bool)> {
        let hit = self.spatial.cast_ray_predicate(
            from,
            toward,
            REACH_M,
            true,
            &SpatialQueryFilter::default(),
            &|entity| self.holds(entity, but),
        )?;
        Some((
            from + *toward * hit.distance,
            hit.normal,
            self.terrain.contains(hit.entity),
        ))
    }

    /// Where a thing `half` as wide stands under a pointer whose ray is
    /// `ray`, the placement `but` not being there: where the ray meets the
    /// ground or the top of something, or at the foot of the wall it meets.
    fn under(&self, ray: Ray3d, half: f32, but: Option<usize>) -> Option<(Vec3, bool)> {
        let (at, normal, ground) = self.first(ray.origin, ray.direction, but)?;
        if ground || normal.y >= STANDS_ON {
            return Some((at, ground));
        }
        let out = Vec3::new(normal.x, 0.0, normal.z).normalize_or_zero();
        let (at, _, ground) = self.first(at + out * half, Dir3::NEG_Y, but)?;
        Some((at, ground))
    }
}

/// The turn that shows the front of a thing at `at` to somebody at `eye`:
/// a thing's front is its -Z, as the agent's `--yaw 0` has it.
fn facing(at: Vec3, eye: Vec3) -> Quat {
    let to = eye - at;
    if to.x.hypot(to.z) < 1e-3 {
        return Quat::IDENTITY;
    }
    Quat::from_rotation_y((-to.x).atan2(-to.z))
}

/// Find the spot under the pointer and keep the thing drawn there. Runs
/// before [`super::handle_generator_drop`], which sets it down on the spot
/// found here.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn carry_thing(
    mut commands: Commands,
    mut contexts: EguiContexts,
    mut pending: ResMut<PendingGeneratorDrop>,
    mut carried: ResMut<Carried>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), crate::camera::IsWorldCamera>,
    surfaces: Surfaces,
    mut wheel: ResMut<Messages<MouseWheel>>,
    session: Option<Res<bevy_symbios_multiuser::auth::AtprotoSession>>,
    (inventory, room): (
        Option<Res<LiveInventoryRecord>>,
        Option<Res<LiveRoomRecord>>,
    ),
    mut anchors: Query<(&PlacementMarker, &mut Visibility)>,
    mut ghosts: Query<&mut Transform, With<Ghost>>,
    (children, bounds): (
        Query<&Children>,
        Query<(&bevy::camera::primitives::Aabb, &GlobalTransform)>,
    ),
    (mut meshes, mut materials, mut images): (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<Image>>,
    ),
    mut deps: crate::player::visuals::AvatarSpawnDeps,
) {
    let armed = pending
        .generator_name
        .clone()
        .filter(|_| !pending.kind.is_whole())
        .map(|name| (name, pending.source, pending.lifted));
    // Put away what is no longer carried, and give a lifted thing back to
    // its place: set down, it is built anew where it went.
    let stale = carried
        .ghost
        .as_ref()
        .is_some_and(|(_, name, source, lifted)| {
            armed
                .as_ref()
                .is_none_or(|armed| (name, source, lifted) != (&armed.0, &armed.1, &armed.2))
        });
    if stale && let Some((ghost, _, _, lifted)) = carried.ghost.take() {
        commands.entity(ghost).try_despawn();
        if let Some(lifted) = lifted {
            show(&mut anchors, lifted, Visibility::Inherited);
        }
    }
    let Some((name, source, lifted)) = armed else {
        if carried.landing.is_some() || carried.turn != 0.0 || carried.half.is_some() {
            *carried = Carried::default();
        }
        if pending.generator_name.is_none() && (pending.by_click || pending.lifted.is_some()) {
            pending.by_click = false;
            pending.lifted = None;
        }
        return;
    };
    if stale {
        carried.turn = 0.0;
        carried.half = None;
    }

    let over_window = contexts
        .ctx_mut()
        .is_ok_and(|ctx| crate::editor_gizmo::hold::pointer_on_interface(ctx));
    let eye = cameras.single().ok();
    let ray = (!over_window)
        .then(|| {
            let cursor = windows.single().ok()?.cursor_position()?;
            let (camera, at) = eye?;
            camera.viewport_to_world(at, cursor).ok()
        })
        .flatten();
    // The wheel is the thing's while it is over the world, and the window's
    // while it is over one: egui has heard it already.
    if ray.is_some() {
        for turn in wheel.drain() {
            let notches = match turn.unit {
                MouseScrollUnit::Line => turn.y,
                MouseScrollUnit::Pixel => turn.y / PIXELS_PER_NOTCH,
            };
            carried.turn += (notches * TURN_PER_NOTCH_DEG).to_radians();
        }
    }
    let half = carried.half.unwrap_or(UNKNOWN_HALF_M);
    let record = room.as_deref().map(|room| &room.0);
    let kept = lifted.and_then(|index| record?.placements.get(index));
    let landing = ray
        .and_then(|ray| surfaces.under(ray, half, lifted))
        .zip(eye)
        .map(|((at, on_ground), (_, eye))| {
            // Something set out anew looks at the person; something moved
            // keeps the way it was turned.
            let as_is = match kept {
                Some(Placement::Absolute { transform, .. }) => Transform::from(transform).rotation,
                _ => facing(at, eye.translation()),
            };
            Landing {
                at,
                on_ground,
                rotation: Quat::from_rotation_y(carried.turn) * as_is,
            }
        });
    if carried.landing != landing {
        carried.landing = landing;
    }

    // Built the first time it is over the world, so that a gift dragged
    // from one window to another builds nothing.
    if carried.ghost.is_none() && landing.is_some() {
        let item = match (lifted, source) {
            (Some(_), _) => record
                .and_then(|record| record.generators.get(&name))
                .map(|item| match kept.and_then(Placement::shape_seed) {
                    Some(seed) => item.with_shape_seed(seed),
                    None => item.clone(),
                }),
            (None, DropSource::Inventory) => inventory
                .as_deref()
                .and_then(|inventory| inventory.0.generators.get(&name).cloned()),
            (None, DropSource::Catalogue) => crate::catalogue::by_slug(&name)
                .zip(session.as_deref())
                .map(|(entry, session)| entry.build(&session.did)),
        };
        if let Some(item) = item.filter(crate::pds::inventory::is_drop_placeable) {
            let size = kept.map_or(1.0, Placement::size);
            let ghost = commands
                .spawn((
                    Ghost,
                    Transform::from_scale(Vec3::splat(size)),
                    Visibility::Hidden,
                ))
                .id();
            draw_ghost(
                &mut commands,
                ghost,
                &item,
                &mut meshes,
                &mut materials,
                &mut images,
                &mut deps,
            );
            carried.ghost = Some((ghost, name, source, lifted));
        }
    }
    let Some(ghost) = carried.ghost.as_ref().map(|(ghost, ..)| *ghost) else {
        return;
    };
    if let Some(landing) = landing
        && let Ok(mut stands) = ghosts.get_mut(ghost)
    {
        stands.translation = landing.at + lift_of(kept, landing.on_ground);
        stands.rotation = landing.rotation;
        commands.entity(ghost).try_insert(Visibility::Inherited);
        if let Some(lifted) = lifted {
            show(&mut anchors, lifted, Visibility::Hidden);
        }
    } else {
        commands.entity(ghost).try_insert(Visibility::Hidden);
        if let Some(lifted) = lifted {
            show(&mut anchors, lifted, Visibility::Inherited);
        }
    }
    if carried.half.is_none()
        && let Some((min, max)) =
            crate::editor_gizmo::subtree_world_bounds(ghost, None, &children, &bounds)
    {
        carried.half = Some(((max.x - min.x).max(max.z - min.z) * 0.5).clamp(0.05, 50.0));
    }
}

/// What to do with a thing that follows the pointer with no button held,
/// said beside it: a drag says its own ([`super::drag_tooltip`]).
pub(crate) fn hint(ctx: &bevy_egui::egui::Context, lifted: bool) {
    use bevy_egui::egui;
    egui::Tooltip::always_open(
        ctx.clone(),
        egui::LayerId::background(),
        egui::Id::new("carried_thing_hint"),
        egui::PopupAnchor::Pointer,
    )
    // Clear of the pointer, which would lie on the first letter.
    .gap(26.0)
    .show(|ui| {
        ui.label("Click where it should stand");
        ui.weak(if lifted {
            "The mouse wheel turns it. Esc puts it back."
        } else {
            "The mouse wheel turns it. Esc puts it away."
        });
    });
}

/// Take away the row the Catalogue's tree draws under the pointer while it is
/// dragged, once the pointer is over the world: the thing itself is there,
/// and the row would lie across it. `ui` is the one the tree is shown in;
/// the layer's name, its spelling too, is `egui_ltreeview`'s.
pub(crate) fn hide_dragged_row(ui: &bevy_egui::egui::Ui) {
    use bevy_egui::egui::{LayerId, Order};
    if crate::editor_gizmo::hold::pointer_on_interface(ui.ctx()) {
        return;
    }
    let row = LayerId::new(Order::Tooltip, ui.make_persistent_id("ltreeviw drag layer"));
    ui.ctx()
        .graphics_mut(|drawn| *drawn.entry(row) = Default::default());
}

/// The carried thing's root.
#[derive(Component)]
pub(crate) struct Ghost;

fn show(
    anchors: &mut Query<(&PlacementMarker, &mut Visibility)>,
    index: usize,
    visibility: Visibility,
) {
    for (marker, mut held) in anchors {
        if marker.0 == index && *held != visibility {
            *held = visibility;
        }
    }
}

/// How far over its spot a moved thing stands: a snapped one keeps the lift
/// its record gives it - a house sunk by its plinth stays sunk - on ground.
fn lift_of(kept: Option<&Placement>, on_ground: bool) -> Vec3 {
    match kept {
        Some(Placement::Absolute {
            transform,
            snap_to_terrain: true,
            ..
        }) if on_ground => Vec3::Y * transform.translation.0[1],
        _ => Vec3::ZERO,
    }
}

/// Spawn `item` as a picture of itself: no colliders, no marker an editor
/// picks by, no light.
pub(crate) fn draw_ghost(
    commands: &mut Commands,
    ghost: Entity,
    item: &Generator,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    deps: &mut crate::player::visuals::AvatarSpawnDeps,
) {
    crate::player::visuals::spawn_visual_tree(
        commands, ghost, item, meshes, materials, images, deps, false, None,
    );
    if let Some(looks) = deps.caches.play_looks.as_deref_mut() {
        crate::play::looks::picture_looks(commands, ghost, item, looks, meshes, materials);
    }
}

/// Draw every mesh of the carried thing see-through, as it appears and as
/// its textures arrive.
#[allow(clippy::type_complexity)]
pub(crate) fn see_through<M>(
    mut commands: Commands,
    ghosts: Query<Entity, With<Ghost>>,
    children: Query<&Children>,
    drawn: Query<(&MeshMaterial3d<M>, Option<&SeeThrough<M>>)>,
    mut materials: ResMut<Assets<M>>,
) where
    M: Material + Clone + HasBase,
{
    for ghost in &ghosts {
        for entity in children.iter_descendants(ghost) {
            let Ok((shown, copy)) = drawn.get(entity) else {
                continue;
            };
            let source = copy.map_or(&shown.0, |copy| &copy.0);
            let Some(real) = materials.get(source) else {
                continue;
            };
            let up_to_date = copy.is_some()
                && materials.get(&shown.0).is_some_and(|shown| {
                    shown.base().base_color_texture == real.base().base_color_texture
                        && shown.base().normal_map_texture == real.base().normal_map_texture
                });
            if up_to_date {
                continue;
            }
            let source = source.clone();
            let mut clear = real.clone();
            let base = clear.base_mut();
            base.base_color = base
                .base_color
                .with_alpha(base.base_color.alpha() * GHOST_ALPHA);
            base.alpha_mode = AlphaMode::Blend;
            let clear = materials.add(clear);
            commands
                .entity(entity)
                .try_insert((MeshMaterial3d(clear), SeeThrough(source)));
        }
    }
}

/// A material built on the standard one.
pub(crate) trait HasBase {
    fn base(&self) -> &StandardMaterial;
    fn base_mut(&mut self) -> &mut StandardMaterial;
}

impl HasBase for StandardMaterial {
    fn base(&self) -> &StandardMaterial {
        self
    }
    fn base_mut(&mut self) -> &mut StandardMaterial {
        self
    }
}

impl HasBase for WeatheredMaterial {
    fn base(&self) -> &StandardMaterial {
        &self.base
    }
    fn base_mut(&mut self) -> &mut StandardMaterial {
        &mut self.base
    }
}

/// Stand the item `name` at `landing` as a placement of its own. Its index.
pub(crate) fn set_down(record: &mut RoomRecord, name: &str, landing: &Landing) -> usize {
    let mut placement =
        crate::ui::room::new_absolute_placement(name.to_string(), [landing.at.x, landing.at.z]);
    write_landing(&mut placement, landing);
    record.placements.push(placement);
    record.placements.len() - 1
}

/// Write `landing` into an absolute placement: on the ground it follows the
/// ground, on anything else it keeps the height it was put at. Whether it
/// was one.
pub(crate) fn write_landing(placement: &mut Placement, landing: &Landing) -> bool {
    let lift = lift_of(Some(placement), landing.on_ground).y;
    let Placement::Absolute {
        transform,
        snap_to_terrain,
        ..
    } = placement
    else {
        return false;
    };
    let y = if landing.on_ground {
        lift
    } else {
        landing.at.y
    };
    *transform = TransformData {
        translation: Fp3([landing.at.x, y, landing.at.z]),
        rotation: Fp4(landing.rotation.to_array()),
        scale: transform.scale,
    };
    *snap_to_terrain = landing.on_ground;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn landing(on_ground: bool) -> Landing {
        Landing {
            at: Vec3::new(3.0, 7.5, -2.0),
            on_ground,
            rotation: Quat::from_rotation_y(0.5),
        }
    }

    fn stands(placement: &Placement) -> ([f32; 3], bool) {
        let Placement::Absolute {
            transform,
            snap_to_terrain,
            ..
        } = placement
        else {
            panic!("an absolute placement");
        };
        (transform.translation.0, *snap_to_terrain)
    }

    /// Its front is towards whoever sets it down, from every side.
    #[test]
    fn a_thing_faces_the_person() {
        let at = Vec3::new(10.0, 0.0, 5.0);
        for (x, z) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.3), (0.2, -1.0)] {
            let eye = at + Vec3::new(x, 1.7, z) * 4.0;
            let front = facing(at, eye) * Vec3::NEG_Z;
            let to = Vec3::new(x, 0.0, z).normalize();
            assert!(front.dot(to) > 0.999, "{front} for {to}");
        }
        assert_eq!(facing(at, at + Vec3::Y * 9.0), Quat::IDENTITY);
    }

    /// On the ground it follows the ground, on a table it keeps the table's
    /// height.
    #[test]
    fn it_follows_the_ground_and_keeps_a_tables_height() {
        let mut record = crate::worlds::build_room_for_did("did:plc:carry");
        let on_ground = set_down(&mut record, "cup", &landing(true));
        let on_table = set_down(&mut record, "cup", &landing(false));
        assert_eq!(
            stands(&record.placements[on_ground]),
            ([3.0, 0.0, -2.0], true)
        );
        assert_eq!(
            stands(&record.placements[on_table]),
            ([3.0, 7.5, -2.0], false)
        );
    }

    /// Moved along the ground a sunk house stays sunk; onto a deck and back
    /// it stands on each.
    #[test]
    fn a_moved_thing_keeps_its_lift_on_the_ground() {
        let mut record = crate::worlds::build_room_for_did("did:plc:carry");
        let index = set_down(&mut record, "house", &landing(true));
        let house = &mut record.placements[index];
        if let Placement::Absolute { transform, .. } = house {
            transform.translation.0[1] = -0.35;
        }
        assert!(write_landing(house, &landing(true)));
        assert_eq!(stands(house), ([3.0, -0.35, -2.0], true));
        assert!(write_landing(house, &landing(false)));
        assert_eq!(stands(house), ([3.0, 7.5, -2.0], false));
        assert!(write_landing(house, &landing(true)));
        assert_eq!(stands(house), ([3.0, 0.0, -2.0], true));
    }
}
