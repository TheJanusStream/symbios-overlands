//! What the movement reads of the agent's body (#1430): where it is, how it
//! moves, and how high it is above what is below it - for a flight, which
//! holds its own height, and for `status`.
//!
//! The height is how far the body could come straight down before it
//! touched something solid - the ground, or whatever stands on it, a roof or
//! a tree - or how far its lowest point is above water, where water lies
//! higher. A body resting on something - the physics has it touching a
//! thing under it, within a centimetre of it, which leaves out the contacts
//! avian opens ahead of a fast body (#1528) - is at nought. Otherwise its
//! own collider is swept down: a ray from its middle is not enough, since an
//! airship held level on a hillside rests on its uphill edge, and a ray from
//! its middle read half a metre under it (#1430). A body standing, parked or
//! landed reads about nothing.

use avian3d::prelude::*;
use bevy::ecs::system::{SystemParam, SystemState};
use bevy::prelude::*;

use crate::config::LOW_SWEEP_SHARE;
use crate::state::LocalPlayer;
use crate::terrain::FinishedHeightMap;
use crate::water::WaterSurfaces;

use super::flight::{Craft, Terrain};
use super::low::Rooms;

/// How far down the body looks for what is below it (m): further than any
/// world's ground falls.
const LOOK_DOWN_M: f32 = 4000.0;

/// How much of its width and length the body's footprint keeps when it is
/// swept down (0-1): a wall it leans on touches its side, and a footprint
/// that still touched the wall would find it "under" the body at once.
pub(super) const FOOTPRINT_SHARE: f32 = 0.9;

/// `collider`, its width and length cut to `share`.
fn narrowed(collider: &Collider, share: f32) -> Collider {
    let mut narrow = collider.clone();
    narrow.set_scale(collider.scale() * Vec3::new(share, 1.0, share), 8);
    narrow
}

/// A sweep down: a roof the body is pressed up against is left behind by it,
/// and is not what is under it.
fn leaving_what_it_touches() -> ShapeCastConfig {
    ShapeCastConfig {
        ignore_origin_penetration: true,
        ..ShapeCastConfig::from_max_distance(LOOK_DOWN_M)
    }
}

/// The agent's body, and the world around it, as the movement reads them.
/// Its `below` is where the body's underside would be once it came down
/// onto what it would touch, so a craft's height is how far it can come
/// down.
#[derive(SystemParam)]
pub(in super::super) struct Sensing<'w, 's> {
    #[allow(clippy::type_complexity)]
    body: Query<
        'w,
        's,
        (
            Entity,
            &'static Position,
            &'static Rotation,
            &'static LinearVelocity,
            &'static AngularVelocity,
            &'static Collider,
        ),
        With<LocalPlayer>,
    >,
    sensors: Query<'w, 's, Entity, With<Sensor>>,
    spatial: SpatialQuery<'w, 's>,
    contacts: Option<Res<'w, ContactGraph>>,
    heightmap: Option<Res<'w, FinishedHeightMap>>,
    water: Option<Res<'w, WaterSurfaces>>,
}

impl Sensing<'_, '_> {
    /// The body as a flight reads it - or `None` before it has one, or
    /// before there is anything under it to measure from.
    pub(super) fn craft(&self) -> Option<Craft> {
        let (entity, position, rotation, velocity, spin, collider) = self.body.single().ok()?;
        let underside = collider.aabb(position.0, *rotation, 0.0).min.y;
        // Resting on something, it is down. The sweep alone cannot say so:
        // a body pressed into a slope by its edge can have its shallowest
        // way out sideways, and a sweep straight down then passes through
        // what it stands on (#1430).
        let ground = if self.resting_on_something(entity) {
            underside
        } else {
            let footprint = narrowed(collider, FOOTPRINT_SHARE);
            match self.spatial.cast_shape(
                &footprint,
                position.0,
                rotation.0,
                Dir3::NEG_Y,
                &leaving_what_it_touches(),
                &self.filter(entity),
            ) {
                Some(hit) => underside - hit.distance,
                None => self.ground_at(position.xz())?,
            }
        };
        // Asked at the body's underside, the analogue of a person's feet
        // (#1949): a pool whose bottom is over it - a raised pool, with the
        // body on the floor of the storey under it - is not what is under
        // it, though its centre may be over that bottom.
        let water = self
            .water_at(position.0.with_y(underside))
            .filter(|water| *water > ground);
        Some(Craft {
            position: position.0,
            forward: rotation.0 * Vec3::NEG_Z,
            up: rotation.0 * Vec3::Y,
            velocity: velocity.0,
            yaw_rate: spin.0.y,
            spin: spin.0,
            underside,
            below: water.unwrap_or(ground),
            on_water: water.is_some(),
            solid: ground,
        })
    }

    /// Whether the physics has `body` touching something under it - the
    /// game's own reading ([`crate::player::resting_on_something`]), which a
    /// landed rotorcraft rests its weight on (#1612).
    fn resting_on_something(&self, body: Entity) -> bool {
        self.contacts.as_ref().is_some_and(|contacts| {
            crate::player::resting_on_something(contacts, &self.sensors, body)
        })
    }

    /// The body itself, and the gateway veils and portal volumes a body
    /// passes through, are not what it stands on or runs into - the filter
    /// the game's own ground rays use (#813).
    fn filter(&self, body: Entity) -> SpatialQueryFilter {
        SpatialQueryFilter::default()
            .with_excluded_entities(std::iter::once(body).chain(self.sensors.iter()))
    }

    /// The ground under a place as the body meets it: in a tunnel (#2122) its
    /// floor, for a body that is in one, and the land for every other - a
    /// flight at a tunnel's height has the hill before it.
    fn ground_at(&self, xz: Vec2) -> Option<f32> {
        let heightmap = self.heightmap.as_ref()?;
        let body = self.body.single().ok().map(|(_, position, ..)| position.0);
        Some(match body.filter(|&at| heightmap.in_tunnel(at).is_some()) {
            Some(at) => heightmap.floor_for(at, xz.x, xz.y),
            None => heightmap.world_height_at(xz.x, xz.y),
        })
    }

    /// The level of the water at `at`, where it is in some: the sea's and a
    /// lake's at any height, a built piece's pool's only from its bottom up
    /// (#1949).
    fn water_at(&self, at: Vec3) -> Option<f32> {
        self.water.as_ref()?.surface_at(at).map(|(_, y)| y)
    }

    /// The same without the waves on it (#2161): for what is planned now and
    /// flown to later, when another wave is there.
    fn still_water_at(&self, at: Vec3) -> Option<f32> {
        self.water.as_ref()?.still_at(at).map(|(_, y)| y)
    }
}

impl Terrain for Sensing<'_, '_> {
    /// The water is asked at the ground (#1949): a pool whose bottom is over
    /// the ground - a raised pool on a building, which the ground under it
    /// does not reach - is not on it, as the building it stands on is not.
    /// Where there is no ground to read, at the bottom of everything: the
    /// sea and the lakes, as before, and no pool.
    fn surface_at(&self, xz: Vec2) -> f32 {
        let ground = self.ground_at(xz).unwrap_or(f32::NEG_INFINITY);
        self.still_water_at(Vec3::new(xz.x, ground, xz.y))
            .map_or(ground, |water| water.max(ground))
    }

    /// Sweeps the body's own collider along `toward`, as it stands.
    fn clear_along(&self, toward: Vec2, reach: f32, lift: f32) -> f32 {
        let Ok((entity, position, rotation, .., collider)) = self.body.single() else {
            return reach;
        };
        let Ok(direction) = Dir3::new(Vec3::new(toward.x, 0.0, toward.y)) else {
            return reach;
        };
        self.spatial
            .cast_shape(
                collider,
                position.0 + Vec3::Y * lift,
                rotation.0,
                direction,
                &ShapeCastConfig::from_max_distance(reach),
                &self.filter(entity),
            )
            .map_or(reach, |hit| hit.distance)
    }
}

impl Rooms for Sensing<'_, '_> {
    fn floor_at(&self, off: Vec2, from: f32) -> f32 {
        let Ok((entity, position, rotation, .., collider)) = self.body.single() else {
            return f32::NEG_INFINITY;
        };
        let underside = collider.aabb(position.0, *rotation, 0.0).min.y;
        let at = position.0 + Vec3::new(off.x, from - underside, off.y);
        let solid = self
            .spatial
            .cast_shape(
                &narrowed(collider, FOOTPRINT_SHARE),
                at,
                rotation.0,
                Dir3::NEG_Y,
                &leaving_what_it_touches(),
                &self.filter(entity),
            )
            .map(|hit| from - hit.distance)
            .or_else(|| self.ground_at(at.xz()))
            .unwrap_or(f32::NEG_INFINITY);
        self.still_water_at(at.with_y(from))
            .map_or(solid, |water| water.max(solid))
    }

    fn clear_from(&self, off: Vec2, underside: f32, toward: Vec2, reach: f32) -> f32 {
        let Ok((entity, position, rotation, .., collider)) = self.body.single() else {
            return reach;
        };
        let Ok(direction) = Dir3::new(Vec3::new(toward.x, 0.0, toward.y)) else {
            return reach;
        };
        let lift = underside - collider.aabb(position.0, *rotation, 0.0).min.y;
        self.spatial
            .cast_shape(
                &narrowed(collider, LOW_SWEEP_SHARE),
                position.0 + Vec3::new(off.x, lift, off.y),
                rotation.0,
                direction,
                &ShapeCastConfig::from_max_distance(reach),
                &self.filter(entity),
            )
            .map_or(reach, |hit| hit.distance)
    }
}

/// How high the agent's body is above what is below it (m): its underside
/// over the ground, anything standing on it, or water - negative in water.
/// `None` before it has a body.
pub(in super::super) fn height(world: &mut World) -> Option<f32> {
    craft(world).map(|craft| craft.height())
}

/// The agent's body as a flight reads it, read from `world` - for a command,
/// which is answered outside the systems that steer.
pub(super) fn craft(world: &mut World) -> Option<Craft> {
    let mut state = SystemState::<Sensing>::new(world);
    state.get(world).ok()?.craft()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::sim::FlightBench;

    /// The airship stand-in in the air at `at`, holding itself up there.
    fn airship_at(at: Vec3) -> FlightBench {
        FlightBench::new(
            &crate::vehicles::avatar_for_did("did:plc:agentofflineair222222222"),
            at,
        )
        .aloft()
    }

    /// Hold `keys` for `secs` of physics.
    fn hold(bench: &mut FlightBench, keys: &[KeyCode], secs: f64) {
        bench.hold(keys);
        for _ in 0..(secs * crate::player::sim::BENCH_HZ) as usize {
            bench.step();
        }
    }

    fn height_over(bench: &mut FlightBench) -> f32 {
        height(bench.world_mut()).expect("a body over the floor")
    }

    /// Pressed up against a roof, a body is as high over the ground as it
    /// is: a contact over it is not what it stands on. (It read nought,
    /// and a flight stuck under a roof 10 m up said it had landed.)
    #[test]
    fn a_roof_pressed_against_from_below_is_not_the_ground() {
        let mut bench = airship_at(Vec3::new(0.0, 10.0, 0.0));
        bench.block(
            Transform::from_xyz(0.0, 12.0, 0.0),
            Vec3::new(10.0, 0.5, 10.0),
        );
        hold(&mut bench, &[KeyCode::Space], 2.0);

        let height = height_over(&mut bench);

        assert!(
            (height - bench.underside()).abs() < 0.05 && height > 9.0,
            "{height:.2} m up under a roof, its underside at {:.2}",
            bench.underside()
        );
    }

    /// Pressed against a wall, a body is as high over the ground as it is.
    #[test]
    fn a_wall_leant_on_is_not_the_ground() {
        let mut bench = airship_at(Vec3::new(0.0, 5.0, 0.0));
        // Its right, as it faces -Z, is +X.
        bench.block(
            Transform::from_xyz(3.0, 10.0, 0.0),
            Vec3::new(2.0, 10.0, 10.0),
        );
        hold(&mut bench, &[KeyCode::KeyE], 2.0);

        let height = height_over(&mut bench);

        assert!(
            (height - bench.underside()).abs() < 0.05 && height > 4.0,
            "{height:.2} m up against a wall, its underside at {:.2}",
            bench.underside()
        );
    }

    /// Flying fast and low over the ground, a body is as high as it is.
    /// Avian keeps a contact from as far out as a body could close in one
    /// step - 23 cm at 15 m/s - once it has paired the two, which it does
    /// with a floor within about 10 cm of a body flying level over it.
    /// Counted as touching, the contact read nought skimming the floor 3, 6
    /// and 9 cm up at 15 m/s (#1528).
    #[test]
    fn a_fast_body_low_over_the_ground_is_as_high_as_it_is() {
        // Where the body's origin sits over its underside.
        let lift = {
            let bench = airship_at(Vec3::new(0.0, 10.0, 0.0));
            bench.position().y - bench.underside()
        };
        for gap in [0.03, 0.06, 0.09] {
            let mut bench = airship_at(Vec3::new(0.0, gap + lift, 0.0));
            bench.set_velocity(Vec3::new(0.0, 0.0, -15.0));
            bench.step();
            let world = bench.world_mut();
            let body = world
                .query_filtered::<Entity, With<LocalPlayer>>()
                .single(world)
                .expect("the bench body");
            assert!(
                world
                    .resource::<ContactGraph>()
                    .contact_pairs_with(body)
                    .any(|pair| pair.is_touching()),
                "the premise: avian has a contact open with the floor {gap} m under it"
            );

            let height = height_over(&mut bench);

            assert!(
                (height - bench.underside()).abs() < 0.01 && height > gap * 0.5,
                "{height:.3} m read at 15 m/s over a floor {:.3} m under it",
                bench.underside()
            );
        }
    }

    /// Down on a hillside - level, resting on its uphill edge - a body is
    /// down: nought, where a ray from its middle read half a metre.
    #[test]
    fn a_body_resting_on_a_slope_reads_nought() {
        let mut bench = airship_at(Vec3::new(0.0, 8.0, 0.0));
        let tilt = Quat::from_rotation_x(-15f32.to_radians());
        bench.block(
            Transform::from_translation(Vec3::new(0.0, 5.0, 0.0) - tilt * Vec3::Y * 2.0)
                .with_rotation(tilt),
            Vec3::new(40.0, 2.0, 40.0),
        );
        // Held down onto it: let go after pressing, the ground springs a
        // body back up.
        hold(&mut bench, &[KeyCode::ShiftLeft], 3.0);

        let height = height_over(&mut bench);

        assert!(
            height.abs() < 0.05,
            "{height:.2} m over the slope it rests on"
        );
    }
}
