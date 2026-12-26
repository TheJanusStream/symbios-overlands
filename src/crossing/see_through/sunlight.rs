//! How much of the far sun gets to where one looks in ([`Sunlight`]).
//!
//! In a browser the sun over there casts no shadows (`mirror::OWN_SHADOWS`),
//! and shone on the floor of a burrow as on a meadow, till one went through and
//! it was dark. So it is asked how much of it comes to the place behind the far
//! opening: from some points there, one ray each towards the sun. The share that
//! gets through is how bright that sun is in the view. The light of the sky and
//! the lamps stay.
//!
//! A ray is cast against what is drawn there and is no card (glass and leaves,
//! whose picture has holes, let all of it through), and against the ground and
//! the shells of the instance sets, whose meshes the graphics card alone has. Not
//! against all one bumps into: a hall is one solid with its panes, and a burrow
//! has unseen ones that guide the camera.
//!
//! It is one number for all that is seen. Behind an opening on the grass it
//! is 1; in a tunnel next to nothing, and the daylight at its far end is dim
//! with it.

use avian3d::parry::math::{Pose, Vector};
use avian3d::parry::query::Ray;
use avian3d::parry::shape::TypedShape;
use avian3d::prelude::Collider;
use bevy::camera::primitives::Aabb;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::picking::mesh_picking::ray_cast::{
    Backfaces, ray_aabb_intersection_3d, ray_mesh_intersection,
};
use bevy::prelude::*;
use bevy::shape::Aabb3d;

use super::Elsewhere;
use super::far_world::FarWorld;
use crate::crossing::frame::Frame;
use crate::weathered::WeatheredMaterial;
use crate::world_builder::instances::VoxelShell;

/// The places asked, one a frame: how far (m) out of the opening, and how far
/// aside, in shares of its width.
const PLACES: [(f32, f32); 4] = [(0.6, 0.0), (1.8, -0.25), (3.2, 0.25), (4.6, 0.0)];
/// How high over the floor (m) each is asked, the highest first.
const HEIGHTS: [f32; 3] = [1.6, 0.5, 0.1];
/// How far (m) a floor is looked for under the highest.
const DOWN_M: f32 = 4.0;
/// How far (m) towards the sun something may stand in its way.
const FAR_M: f32 = 300.0;
/// What is left of it where none comes: walls give back some.
const LEAST: f32 = 0.03;
/// How far the sun goes (radians) before it is asked again: some eight minutes
/// of a day.
const TURNED: f32 = 0.035;
/// How fast the light follows (per second).
const FOLLOWS: f32 = 1.5;

/// The far sun's light, as it is to be drawn.
#[derive(Default)]
pub(super) struct Sunlight {
    asked: Option<Asked>,
    /// The answer, and the share drawn with on the way to it.
    share: Option<f32>,
    now: Option<f32>,
}

/// One question, and how far it has got.
struct Asked {
    /// Where the sun stands.
    sun: Vec3,
    /// What may stand in its way.
    solids: Solids,
    places: usize,
    points: u32,
    lit: u32,
}

impl Sunlight {
    /// The share of the sun to draw with.
    pub(super) fn share(&self) -> f32 {
        self.now.unwrap_or(1.0)
    }

    /// Ask on, or anew if the sun has moved on since, and go a step towards the
    /// answer. The far region is all taken over into `game` by now.
    pub(super) fn follow(
        &mut self,
        far: &mut FarWorld,
        game: &mut World,
        opening: &Frame,
        passed: f32,
    ) {
        let Some(sun) = far.sun() else {
            return;
        };
        let asked = match &mut self.asked {
            Some(asked) if asked.sun.angle_between(sun) < TURNED => asked,
            other => other.insert(Asked {
                sun,
                solids: Solids::about(&mut far.world, game, opening, sun),
                places: 0,
                points: 0,
                lit: 0,
            }),
        };
        if let Some(&place) = PLACES.get(asked.places) {
            let meshes = game.resource::<Assets<Mesh>>();
            let (lit, points) = asked.solids.lit(meshes, opening, place, asked.sun);
            asked.lit += lit;
            asked.points += points;
            asked.places += 1;
            if asked.places == PLACES.len() {
                self.share = Some(softened(asked.lit, asked.points));
                asked.solids = Solids::default();
            }
        }
        let Some(share) = self.share else {
            return;
        };
        let step = FOLLOWS * passed;
        self.now = Some(
            self.now
                .map_or(share, |now| now + (share - now).clamp(-step, step)),
        );
    }
}

/// The share drawn with: soft at both ends, never nothing, and all of it where
/// there was no place to ask.
fn softened(lit: u32, points: u32) -> f32 {
    if points == 0 {
        return 1.0;
    }
    LEAST + (1.0 - LEAST) * super::ease(lit as f32 / points as f32)
}

/// A place one looks into out of `opening`, at the height of a head.
fn place_at(opening: &Frame, (ahead, aside): (f32, f32)) -> Vec3 {
    opening.floor
        + opening.out() * ahead
        + opening.turn * Vec3::X * aside * opening.size.x
        + Vec3::Y * head(opening)
}

fn head(opening: &Frame) -> f32 {
    HEIGHTS[0].min(opening.size.y * 0.6)
}

/// What stands about the places, and between them and the sun.
#[derive(Default)]
struct Solids {
    drawn: Vec<(Handle<Mesh>, Affine3A, Aabb3d)>,
    /// What is no mesh that can be read here.
    felt: Vec<(Collider, Affine3A)>,
}

impl Solids {
    fn about(far: &mut World, game: &mut World, opening: &Frame, sun: Vec3) -> Self {
        let (first, last) = (PLACES[0].0, PLACES[PLACES.len() - 1].0);
        let middle = place_at(opening, ((first + last) * 0.5, 0.0));
        let wide = (last - first) * 0.5 + opening.size.x * 0.25 + DOWN_M;
        // Whether a ball about `center` reaches the way from there to the sun.
        let is_near = |at: &Affine3A, center: Vec3, ball: f32| {
            let columns = [at.matrix3.x_axis, at.matrix3.y_axis, at.matrix3.z_axis];
            let scale = columns.map(|axis| axis.length()).iter().sum::<f32>();
            let center = at.transform_point3(center);
            let along = (center - middle).dot(sun).clamp(0.0, FAR_M);
            center.distance(middle + sun * along) < wide + ball * scale
        };
        let mut drawn = Vec::new();
        let mut all = game.query_filtered::<(
            &Mesh3d,
            &GlobalTransform,
            &Aabb,
            &Visibility,
            AnyOf<(
                &MeshMaterial3d<WeatheredMaterial>,
                &MeshMaterial3d<StandardMaterial>,
            )>,
        ), With<Elsewhere>>();
        let weathered = game.get_resource::<Assets<WeatheredMaterial>>();
        let plain = game.get_resource::<Assets<StandardMaterial>>();
        for (mesh, at, bounds, seen, worn) in all.iter(game) {
            let at = at.affine();
            let ball = Vec3::from(bounds.half_extents).length();
            if *seen == Visibility::Hidden || !is_near(&at, bounds.center.into(), ball) {
                continue;
            }
            let worn = match worn {
                (Some(worn), _) => weathered.and_then(|all| Some(&all.get(worn.id())?.base)),
                (_, Some(worn)) => plain.and_then(|all| all.get(worn.id())),
                _ => None,
            };
            if worn.is_some_and(|worn| worn.alpha_mode == AlphaMode::Opaque) {
                let bounds = Aabb3d::new(bounds.center, bounds.half_extents);
                drawn.push((mesh.0.clone(), at, bounds));
            }
        }
        let mut all = far.query::<(&Collider, &GlobalTransform, Has<VoxelShell>)>();
        let felt = all.iter(far).filter_map(|(solid, at, is_shell)| {
            let at = at.affine();
            let shape = solid.shape();
            let ball = shape.compute_bounding_sphere(&Pose::IDENTITY);
            let is_ground = matches!(shape.as_typed_shape(), TypedShape::HeightField(_));
            ((is_shell || is_ground) && is_near(&at, ball.center, ball.radius))
                .then(|| (solid.clone(), at))
        });
        Self {
            drawn,
            felt: felt.collect(),
        }
    }

    /// How many points of the `place` one looks into out of `opening` lie in
    /// the light from `sun`, the way to it, and how many were asked.
    fn lit(
        &self,
        meshes: &Assets<Mesh>,
        opening: &Frame,
        place: (f32, f32),
        sun: Vec3,
    ) -> (u32, u32) {
        let (from, at) = (place_at(opening, (0.1, 0.0)), place_at(opening, place));
        // Behind a wall or in it nobody sees it.
        if self.meets(meshes, from, at - from, 1.0).is_some() {
            return (0, 0);
        }
        let head = head(opening);
        let down = self.meets(meshes, at, Vec3::NEG_Y, DOWN_M);
        let floor = at.y - down.unwrap_or(head);
        let lit = HEIGHTS
            .into_iter()
            .map(|height| at.with_y(floor + height.min(head)))
            .filter(|&point| self.meets(meshes, point, sun, FAR_M).is_none())
            .count();
        (lit as u32, HEIGHTS.len() as u32)
    }

    /// How many times `way` it is from `from` to the first of them, up to
    /// `most` times.
    fn meets(&self, meshes: &Assets<Mesh>, from: Vec3, way: Vec3, most: f32) -> Option<f32> {
        let ray = Ray3d::new(from, Dir3::new(way).ok()?);
        let length = way.length();
        let drawn = self.drawn.iter().filter_map(|(mesh, at, bounds)| {
            ray_aabb_intersection_3d(ray, bounds, at)?;
            let met = met(meshes.get(mesh)?, at, ray)?;
            Some(met.distance(from) / length)
        });
        let felt = self.felt.iter().filter_map(|(solid, at)| {
            let within = at.inverse();
            let ray = Ray::new(
                Vector::from(within.transform_point3(from)),
                Vector::from(within.transform_vector3(way)),
            );
            solid.shape().cast_local_ray(&ray, most, true)
        });
        drawn
            .chain(felt)
            .filter(|far| *far <= most)
            .min_by(f32::total_cmp)
    }
}

/// Where `ray` first meets `mesh`, if its points can be read.
fn met(mesh: &Mesh, at: &Affine3A, ray: Ray3d) -> Option<Vec3> {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return None;
    }
    let points = mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).ok()?;
    let points = points.as_float3()?;
    let both = Backfaces::Include;
    let met = match mesh.try_indices().ok() {
        Some(Indices::U16(of)) => {
            ray_mesh_intersection(ray, at, points, None, Some(of), None, both)
        }
        Some(Indices::U32(of)) => {
            ray_mesh_intersection(ray, at, points, None, Some(of), None, both)
        }
        None => ray_mesh_intersection::<u32>(ray, at, points, None, None, None, both),
    };
    met.map(|met| met.point)
}

#[cfg(test)]
mod tests {
    use super::super::far_world::tests::{built, game};
    use super::*;
    use crate::pds::RoomRecord;
    use std::time::Duration;

    const ROOF: Vec3 = Vec3::new(9.0, 0.3, 14.0);
    const HIGH: Vec3 = Vec3::new(0.2, 1.0, 0.1);

    fn opening() -> Frame {
        let at = Transform::from_xyz(20.0, 3.0, -7.0).with_rotation(Quat::from_rotation_y(0.8));
        Frame::of(&GlobalTransform::from(at), Vec3::new(3.0, 3.0, 0.0)).expect("it stands")
    }

    /// What is drawn of a region: a floor out of the opening, and a box of
    /// `size` with its middle at `at`, both as one sees them from it.
    fn place(size: Vec3, at: Vec3) -> (World, Entity) {
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        let mut worn = Assets::<StandardMaterial>::default();
        let wood = MeshMaterial3d(worn.add(StandardMaterial::default()));
        world.insert_resource(worn);
        let opening = opening();
        let mut put = |size: Vec3, at: Vec3| {
            let at = Transform::from_translation(opening.to_world(at)).with_rotation(opening.turn);
            let mesh = Mesh::from(Cuboid::from_size(size));
            let mesh = Mesh3d(world.resource_mut::<Assets<Mesh>>().add(mesh));
            let bounds = Aabb::from_min_max(size * -0.5, size * 0.5);
            let at = GlobalTransform::from(at);
            let thing = (mesh, wood.clone(), at, bounds, Visibility::Visible);
            world.spawn((thing, Elsewhere)).id()
        };
        put(Vec3::new(30.0, 1.0, 30.0), Vec3::new(0.0, -0.5, 0.0));
        let roof = put(size, at);
        (world, roof)
    }

    /// The share of all places.
    fn share(far: &mut World, game: &mut World, sun: Vec3) -> f32 {
        let sun = sun.normalize();
        let solids = Solids::about(far, game, &opening(), sun);
        let meshes = game.resource::<Assets<Mesh>>();
        let all = PLACES.map(|place| solids.lit(meshes, &opening(), place, sun));
        let (lit, points) = all.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        assert!(points > 0, "nobody was asked");
        lit as f32 / points as f32
    }

    #[test]
    fn a_roof_keeps_the_sun_out_and_a_meadow_has_all_of_it() {
        let mut far = World::new();
        let over = Vec3::new(0.0, 4.0, -4.0);
        let (mut game, roof) = place(ROOF, over);
        assert_eq!(share(&mut far, &mut game, HIGH), 0.0);
        // From low down before one it shines in under it.
        let low = opening().turn * Vec3::new(0.0, 0.05, -1.0);
        assert_eq!(share(&mut far, &mut game, low), 1.0);
        game.despawn(roof);
        assert_eq!(share(&mut far, &mut game, HIGH), 1.0);
        // Under a roof of a third of that depth the rest lies in the sun.
        let (mut game, _) = place(Vec3::new(9.0, 0.3, 5.0), Vec3::new(0.0, 4.0, 0.0));
        let some = share(&mut far, &mut game, HIGH);
        assert!((0.3..0.8).contains(&some), "{some}");
    }

    /// Panes are cards, and what guides the camera is one that is not seen at
    /// all.
    #[test]
    fn the_sun_comes_in_through_glass() {
        let mut far = World::new();
        let (mut game, roof) = place(ROOF, Vec3::new(0.0, 4.0, -4.0));
        let mut worn = game.resource_mut::<Assets<StandardMaterial>>();
        let glass = worn.add(StandardMaterial {
            alpha_mode: AlphaMode::Mask(0.5),
            ..default()
        });
        game.entity_mut(roof).insert(MeshMaterial3d(glass));
        assert_eq!(share(&mut far, &mut game, HIGH), 1.0);
    }

    /// Only the shells of the instance sets are asked by what one bumps into.
    #[test]
    fn an_unseen_solid_throws_no_shade_and_an_instance_set_does() {
        let mut far = World::new();
        let (mut game, roof) = place(ROOF, Vec3::new(0.0, 4.0, -4.0));
        let at = *game.get::<GlobalTransform>(roof).unwrap();
        game.despawn(roof);
        let solid = Collider::cuboid(ROOF.x, ROOF.y, ROOF.z);
        let solid = far.spawn((solid, at)).id();
        assert_eq!(share(&mut far, &mut game, HIGH), 1.0);
        far.entity_mut(solid).insert(VoxelShell);
        assert_eq!(share(&mut far, &mut game, HIGH), 0.0);
    }

    /// What nobody sees from the opening is not asked: a wall close before it
    /// leaves the places this side of it.
    #[test]
    fn the_far_side_of_a_wall_does_not_count() {
        let wall = Vec3::new(9.0, 6.0, 0.4);
        let (mut game, _) = place(wall, Vec3::new(0.0, 3.0, -2.6));
        let behind_one = opening().turn * Vec3::new(0.0, 0.3, 1.0);
        assert_eq!(share(&mut World::new(), &mut game, behind_one), 1.0);
    }

    #[test]
    fn the_least_of_it_stays() {
        assert_eq!(softened(12, 12), 1.0);
        assert_eq!(softened(0, 0), 1.0, "nobody knows");
        assert!(softened(0, 12) > 0.0 && softened(0, 12) < 0.05);
    }

    /// The sun of the view is that share of the one over there, once it is
    /// known.
    #[test]
    fn the_sun_of_the_view_is_dimmed() {
        let mut game = game();
        let record = RoomRecord::default_for_did("did:plc:seenthroughaaaaaaaaaaaaa");
        let (mut far, mut mirror) = built(&mut game, record);
        let lux = |world: &mut World| {
            let mut suns = world.query_filtered::<&DirectionalLight, With<Elsewhere>>();
            suns.single(world).expect("one sun").illuminance
        };
        let mut there = far.world.query::<&DirectionalLight>();
        let whole = there.iter(&far.world).next().expect("a sun").illuminance;
        assert_eq!(lux(game.world_mut()), whole);
        // It opens far over the ground, and under a roof there.
        let mut attic = opening();
        attic.floor.y = 900.0;
        let roof = Transform::from_translation(attic.floor + Vec3::Y * 5.0);
        let solid = Collider::cuboid(90.0, 0.5, 90.0);
        far.world
            .spawn((solid, VoxelShell, GlobalTransform::from(roof)));
        for _ in PLACES {
            assert_eq!(mirror.sunlight.share(), 1.0, "it is not known yet");
            mirror
                .sunlight
                .follow(&mut far, game.world_mut(), &attic, 0.1);
        }
        mirror.follow(&mut far, game.world_mut(), Duration::ZERO);
        assert!((lux(game.world_mut()) / whole - LEAST).abs() < 1e-3);
    }
}
