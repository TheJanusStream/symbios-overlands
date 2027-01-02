//! Where in the world one can stand (#2160): what the survey of a home asks.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::ways::{On, Stand};
use crate::terrain::{FinishedHeightMap, OutgoingTerrain, TerrainMesh};
use crate::water::WaterSurfaces;

/// How high a step anybody takes (m): kerbs and door sills are ground.
const STEP: f32 = 0.35;

/// How far over the land a floor may lie and still be looked for from the land: a
/// square, a quay, a low deck (m).
const FLOOR: f32 = 1.2;

/// How far round somebody a floor over the land goes on (m), and how far it may fall
/// or rise there: the top of a table and of a wall is no floor, a stair is.
const WIDE: f32 = 0.45;
const STAIR: f32 = 0.5;

/// The world's painted streets and lanes, each its line and its width.
#[derive(Default)]
pub(super) struct Streets(Vec<(Vec<Vec2>, f32)>);

impl Streets {
    /// Those `record` paints on `land`.
    pub(super) fn of(record: &crate::pds::RoomRecord, land: &FinishedHeightMap) -> Self {
        let water = crate::world_builder::compile::drawn_water(record, Some(land));
        Self(
            crate::pds::find_terrain_config(record)
                .map(|cfg| crate::terrain::path_ways(&cfg.paths, Some((&land.0, &water))))
                .unwrap_or_default(),
        )
    }

    /// Whether `at` is on one of them.
    fn holds(&self, at: Vec2) -> bool {
        self.0.iter().any(|(line, width)| {
            line.windows(2).any(|two| {
                let run = two[1] - two[0];
                let share = (at - two[0]).dot(run) / run.length_squared().max(1e-6);
                at.distance(two[0] + run * share.clamp(0.0, 1.0)) <= width * 0.5
            })
        })
    }
}

/// How large somebody is, to where they fit.
#[derive(Clone, Copy, Debug)]
pub(super) struct Girth {
    pub(super) radius: f32,
    pub(super) height: f32,
    /// They are at home on the water too.
    pub(super) swims: bool,
}

type IsLand = Or<(With<TerrainMesh>, With<OutgoingTerrain>)>;

/// What stands in the world, to those who go about in it.
#[derive(SystemParam)]
pub(super) struct Footing<'w, 's> {
    pub(super) land: Option<Res<'w, FinishedHeightMap>>,
    water: Option<Res<'w, WaterSurfaces>>,
    /// None in an app without physics, where nothing but the land is in the way.
    spatial: Option<SpatialQuery<'w, 's>>,
    sensors: Query<'w, 's, (), With<Sensor>>,
    terrain: Query<'w, 's, (), IsLand>,
    parts: Query<'w, 's, &'static ColliderOf>,
    bodies: Query<'w, 's, &'static RigidBody>,
}

impl Footing<'_, '_> {
    /// Whether the physics knows of the ground yet, asked at `at`: what stands on it
    /// it then knows of as well.
    pub(super) fn is_ready(&self, at: Vec3) -> bool {
        let (Some(spatial), Some(land)) = (&self.spatial, &self.land) else {
            return self.land.is_some();
        };
        let ground = land.world_height_at(at.x, at.z);
        let over = Vec3::new(at.x, ground + 3.0, at.z);
        spatial
            .cast_ray(over, Dir3::NEG_Y, 6.0, true, &SpatialQueryFilter::default())
            .is_some()
    }

    /// Whether what `collider` is part of stands where it is for good.
    fn is_built(&self, collider: Entity) -> bool {
        !self.sensors.contains(collider)
            && !self.terrain.contains(collider)
            && self
                .parts
                .get(collider)
                .and_then(|part| self.bodies.get(part.body))
                .is_ok_and(RigidBody::is_static)
    }

    /// The top of what is built under `from`, at most `deep` metres down.
    fn floor_under(&self, from: Vec3, deep: f32) -> Option<f32> {
        let hit = self.spatial.as_ref()?.cast_ray_predicate(
            from,
            Dir3::NEG_Y,
            deep,
            // From inside something is no floor.
            false,
            &SpatialQueryFilter::default(),
            &|collider| self.is_built(collider),
        )?;
        (hit.normal.y > 0.6).then_some(from.y - hit.distance)
    }

    /// The top of the highest thing under a circle `wide` round `middle`, for those who
    /// fly over it; of a tower no more than its foot, which one flies round.
    pub(super) fn top_about(&self, middle: Vec3, wide: f32) -> f32 {
        const TOWER: f32 = 32.0;
        (0..24)
            .filter_map(|k| {
                let turn = std::f32::consts::TAU * k as f32 / 12.0;
                let far = wide * if k < 12 { 1.0 } else { 0.7 };
                let at = middle.xz() + Vec2::new(turn.sin(), turn.cos()) * far;
                let ground = self.land.as_ref()?.world_height_at(at.x, at.y);
                let over = Vec3::new(at.x, middle.y.max(ground) + TOWER, at.y);
                let built = self.floor_under(over, TOWER);
                Some(built.map_or(ground, |top| top.max(ground)))
            })
            .fold(middle.y, f32::max)
            .min(middle.y + TOWER)
    }

    /// How high somebody of `girth` whose home is at the height `home` stands at
    /// `at`; nothing where they cannot.
    pub(super) fn stand(&self, streets: &Streets, at: Vec2, home: f32, girth: Girth) -> Stand {
        let land = self.land.as_ref()?;
        let edge = land.walkable_half_extent() - 1.5;
        if at.x.abs() > edge || at.y.abs() > edge || land.opens_at(at) {
            return None;
        }
        let ground = land.world_height_at(at.x, at.y);
        let over = |y: f32| Vec3::new(at.x, y, at.y);
        // At home up on something built, one is up there, or down on the land.
        let up = (home > ground + FLOOR)
            .then(|| self.floor_under(over(home + FLOOR), 2.0 * FLOOR))
            .flatten();
        let mut floor = up
            .or_else(|| self.floor_under(over(ground + FLOOR), FLOOR + 0.05))
            .map_or(ground, |floor| floor.max(ground));
        let built = floor > ground + super::ways::BUILT;
        if !built && land.normal_at(at.x, at.y).y < 0.72 {
            return None;
        }
        if floor > ground + STEP {
            let goes_on = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .iter()
                .all(|way| {
                    let by = over(floor) + Vec3::new(way.x, 0.0, way.y) * WIDE;
                    let land = land.world_height_at(by.x, by.z);
                    (land - floor).abs() <= STAIR
                        || self
                            .floor_under(by + Vec3::Y * STAIR, 2.0 * STAIR)
                            .is_some()
                });
            if !goes_on {
                return None;
            }
        }
        let level = self
            .water
            .as_ref()
            .and_then(|water| water.still_at(over(floor)))
            .map(|(_, level)| level)
            .filter(|level| *level > floor);
        let mut afloat = false;
        if let Some(level) = level {
            let deep = level - floor;
            if girth.swims && deep > 0.25 * girth.height {
                floor = level;
                afloat = true;
            } else if deep > (0.25 * girth.height).min(0.25) {
                return None;
            }
        }
        let tall = (girth.height - STEP).max(0.2);
        let mut free = true;
        if let Some(spatial) = &self.spatial {
            spatial.shape_intersections_callback(
                &Collider::cylinder(girth.radius, tall),
                over(floor + STEP.min(girth.height * 0.5) + tall * 0.5),
                Quat::IDENTITY,
                &SpatialQueryFilter::default(),
                |collider| {
                    free = !self.is_built(collider);
                    free
                },
            );
        }
        // A square and a quay are for walking on as a street is.
        free.then(|| {
            let on = if afloat {
                On::Water
            } else if built || streets.holds(at) {
                On::Path
            } else {
                On::Land
            };
            (floor, on)
        })
    }
}
