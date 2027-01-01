//! The walkable ground's content (#1588): Berlin's buildings, trees and
//! street furniture, planned from the street level the core fetched
//! ([`crate::terrain::geo::street_level`]) as the region's catalogue items,
//! in three plans, nearest the landing first, that the seeder writes into
//! the record (#1647, [`super::seed`]).
//!
//! - **Buildings** ([`buildings`]): each ALKIS building as the theme's
//!   catalogue buildings on its footprint, by its use and storeys.
//! - **Trees** ([`trees`]): each inventory tree as the catalogue species
//!   nearest its genus, as tall as the real one.
//! - **Street furniture** ([`furniture`]): each surveyed item of the common
//!   kinds as the theme's matching prop, where the theme has one.
//! - **The square** ([`platz`], #2162) a visitor arrives on, where the city
//!   has room for one, and what stands on it ([`platz_things`]).
//! - **The yards** between the houses ([`yards`], #2162), and **the walks**
//!   before them ([`kerb`]), and what is **parked** by the kerb ([`parked`]):
//!   what the city's people put there, which no survey has.
//!
//! Every copy stands on a collider - the walkable ground is walked - and
//! the record's own content comes first: nothing planned stands within
//! reach of an absolute placement (a seeded settlement, an owner's item) or
//! of the landing ([`Kept`]).

pub(crate) mod buildings;
#[cfg(test)]
pub(crate) mod city_tests;
mod footprints;
pub(crate) mod furniture;
pub(crate) mod kerb;
mod parked;
mod pieces;
pub(crate) mod platz;
mod platz_things;
pub(crate) mod trees;
pub(crate) mod yards;

use geodata::berlin::LandUse;

use crate::pds::{Generator, GeneratorKind, Placement, RoomRecord};
use crate::terrain::FinishedHeightMap;
use crate::terrain::geo::street_level::StreetLevel;

use super::fit::RoomScene;
use super::plan::Plan;
use platz::Platz;

/// How far round the landing nothing planned stands (m): an arrival is
/// never inside a building.
pub(crate) const LANDING_CLEAR_M: f32 = 12.0;

/// How far past an absolute placement's ground radius nothing planned
/// stands (m).
const PLACEMENT_MARGIN_M: f32 = 2.0;

/// The ground radius an absolute placement keeps when it declares none
/// (m).
const PLACEMENT_REACH_M: f32 = 4.0;

/// The places the record keeps for its own: discs `(x, z, radius)` no
/// planned copy reaches into, and the square a visitor arrives on.
pub(crate) struct Kept {
    landing: (f32, f32),
    discs: Vec<(f32, f32, f32)>,
    /// The square (#2162): what stands on it is its own, and nothing else
    /// reaches over its paving.
    platz: Option<Platz>,
    /// Where the arrival camera of a seeded landing rests (#2148): no crown
    /// hangs before it.
    camera: Option<[f32; 2]>,
}

/// Whether `generator` stands on the ground it is placed on: the land itself,
/// motes in the air, a game's rules and the range of those who live there do
/// not, and houses stand where they are.
fn takes_ground(generator: &Generator) -> bool {
    match generator.kind {
        // Whatever it carries: its waters and its roads.
        GeneratorKind::Terrain(_) => false,
        GeneratorKind::ParticleSystem(_)
        | GeneratorKind::Inhabitants(_)
        | GeneratorKind::Rules(_) => generator.children.iter().any(takes_ground),
        _ => true,
    }
}

/// The ground each of `record`'s absolute placements that is `asked` for
/// keeps, as `(x, z, radius)`, where it stands on `ground`: a snapped seeded
/// structure walked off water and streets as the compile walks it, so
/// Berlin's buildings keep clear of the gate, not of where its record put
/// it. A placement of a generator Berlin was seeded with is not the record's
/// own: a seeding replaces it (#1647); one that takes none keeps none
/// ([`takes_ground`]).
fn places(
    record: &RoomRecord,
    ground: Option<&crate::world_builder::AnchorGround<'_>>,
    asked: impl Fn(&Placement) -> bool,
) -> Vec<(f32, f32, f32)> {
    let mut discs = Vec::new();
    for placement in &record.placements {
        let seeded = placement
            .generator_ref()
            .is_some_and(super::seed::is_seeded_generator);
        let stands = placement
            .generator_ref()
            .and_then(|name| record.generators.get(name))
            .is_none_or(takes_ground);
        if seeded || !stands || !asked(placement) {
            continue;
        }
        if let Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            size,
            ..
        } = placement
        {
            let [x, _, z] = match ground.filter(|_| *snap_to_terrain) {
                Some(ground) => crate::world_builder::snapped_absolute_anchor(
                    ground,
                    generator_ref,
                    transform,
                    *avoid_water,
                    avoid_water_clearance.0 * size.0,
                )
                .to_array(),
                None => transform.translation.0,
            };
            let reach = if avoid_water_clearance.0 * size.0 > 0.0 {
                avoid_water_clearance.0 * size.0
            } else {
                PLACEMENT_REACH_M
            };
            discs.push((x, z, reach + PLACEMENT_MARGIN_M));
        }
    }
    discs
}

/// The ground each copy of `record`'s own sets keeps, as [`places`] does: a
/// square is not laid over a row of houses its owner built.
fn sets(record: &RoomRecord) -> impl Iterator<Item = (f32, f32, f32)> {
    record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            Placement::Instances {
                generator_ref,
                transform,
                copies,
                ..
            } if !super::seed::is_seeded_generator(generator_ref) => Some((transform, copies)),
            _ => None,
        })
        .flat_map(|(anchor, copies)| {
            let [ax, _, az] = anchor.translation.0;
            let turn = bevy::math::Quat::from_array(anchor.rotation.0);
            copies.iter().map(move |copy| {
                let [x, _, z] = copy.position();
                let at = turn * bevy::math::Vec3::new(x, 0.0, z);
                (ax + at.x, az + at.z, PLACEMENT_REACH_M + PLACEMENT_MARGIN_M)
            })
        })
}

impl Kept {
    /// The landing at `landing` - where a body sets down, walked ashore
    /// (#1589) - and every absolute placement of `record` ([`places`]).
    pub(crate) fn of(
        record: Option<&RoomRecord>,
        landing: (f32, f32),
        ground: Option<&crate::world_builder::AnchorGround<'_>>,
    ) -> Self {
        let mut discs = vec![(landing.0, landing.1, LANDING_CLEAR_M)];
        discs.extend(record.map_or_else(Vec::new, |record| places(record, ground, |_| true)));
        Kept {
            landing,
            discs,
            platz: None,
            camera: None,
        }
    }

    /// These places with `platz` among them: what the record stands on it
    /// keeps the square clear and no more, so the houses round it stay.
    fn on(mut self, platz: Option<Platz>) -> Self {
        if let Some(platz) = &platz {
            self.discs.retain(|&(x, z, _)| !platz.overlaps(x, z, 0.0));
        }
        self.platz = platz;
        self
    }

    /// The landing.
    pub(crate) fn landing(&self) -> (f32, f32) {
        self.landing
    }

    /// The square a visitor arrives on.
    pub(crate) fn platz(&self) -> Option<&Platz> {
        self.platz.as_ref()
    }

    /// How far `(x, z)` is from the landing, squared: the plans keep the
    /// nearest.
    pub(crate) fn landing_distance2(&self, x: f32, z: f32) -> f32 {
        let (lx, lz) = self.landing();
        (x - lx) * (x - lx) + (z - lz) * (z - lz)
    }

    /// Whether a disc of radius `reach` at `(x, z)` keeps clear of every
    /// kept place.
    pub(crate) fn clear(&self, x: f32, z: f32, reach: f32) -> bool {
        self.discs.iter().all(|&(kx, kz, kr)| {
            let (dx, dz) = (x - kx, z - kz);
            dx * dx + dz * dz >= (kr + reach) * (kr + reach)
        }) && self.platz.is_none_or(|platz| !platz.overlaps(x, z, reach))
    }

    /// Whether a lot about `at`, `half` of it either way across its front and
    /// down its depth, its front turned by `yaw`, keeps clear of every kept
    /// place. A house is as wide as its lot: by the disc round it, the
    /// houses beside an arrival's square were left out of their rows.
    pub(crate) fn clear_lot(&self, at: (f32, f32), yaw: f32, half: (f32, f32)) -> bool {
        let (sin, cos) = (libm::sinf(yaw), libm::cosf(yaw));
        let clear = |(x, z): (f32, f32), radius: f32| {
            let (dx, dz) = (x - at.0, z - at.1);
            let across = ((dx * cos - dz * sin).abs() - half.0).max(0.0);
            let down = ((dx * sin + dz * cos).abs() - half.1).max(0.0);
            across * across + down * down >= radius * radius
        };
        self.discs.iter().all(|&(x, z, r)| clear((x, z), r))
            && self
                .platz
                .is_none_or(|platz| clear(platz.at, platz::HALF_M))
    }

    /// Whether a tree at `(x, z)` hangs no branch before the arrival camera
    /// ([`TURNED_KEEP`](crate::grounds::keep_off::TURNED_KEEP)).
    pub(crate) fn clear_of_the_camera(&self, x: f32, z: f32) -> bool {
        const CROWN: f32 = crate::grounds::keep_off::TURNED_KEEP;
        self.camera.is_none_or(|[cx, cz]| {
            let (dx, dz) = (x - cx, z - cz);
            dx * dx + dz * dz >= CROWN * CROWN
        })
    }
}

/// What `record` keeps for its own on `heightmap` ([`Kept::of`]): its
/// landing as a body sets down there, walked ashore, its absolute
/// placements where they stand, and `platz`, the square it receives its
/// visitors on. The walkable ground's plans keep clear of it.
pub(crate) fn kept_for(
    record: Option<&RoomRecord>,
    heightmap: &FinishedHeightMap,
    platz: Option<Platz>,
) -> Kept {
    let landing =
        record.and_then(|record| crate::world_builder::compile::landing_on(record, heightmap));
    // One seeded since #2148 says so by avoiding water; the trees of a world
    // saved before stay as they stood.
    let camera = landing.filter(|l| l.avoid_water).map(|l| {
        let pitch = l
            .pitch_deg
            .map_or(crate::basis::view::ORBIT_PITCH, |p| p.0.to_radians());
        crate::grounds::view::camera_rest(l.pos.0, l.yaw_deg.0, pitch)
    });
    let landing = landing.map_or((0.0, 0.0), |landing| (landing.pos.0[0], landing.pos.0[1]));
    let water = record.map_or_else(Default::default, |record| {
        crate::world_builder::compile::drawn_water(record, Some(heightmap))
    });
    let anchors = crate::world_builder::AnchorGround::new(heightmap, &water);
    Kept {
        camera,
        ..Kept::of(record, landing, Some(&anchors)).on(platz)
    }
}

/// The square `record` receives its visitors on, its arrival moved there
/// ([`platz::receive`]): found on `heightmap`, whose street level is `level`,
/// clear of what its owner placed.
pub(crate) fn receive(
    record: &mut RoomRecord,
    level: &StreetLevel,
    heightmap: &FinishedHeightMap,
) -> Option<Platz> {
    let ground = heightmap.ground()?;
    platz::receive(record, |record, way| {
        let water = crate::world_builder::compile::drawn_water(record, Some(heightmap));
        let height = |x: f32, z: f32| heightmap.world_height_at(x, z);
        // The owner's own places: all but what moves with the arrival.
        let anchors = crate::world_builder::AnchorGround::new(heightmap, &water);
        let mut own = places(record, Some(&anchors), |placement| {
            !platz::moves(record, placement)
        });
        own.extend(sets(record));
        let side = heightmap.0.width().saturating_sub(1) as f32 * heightmap.0.scale();
        platz::find(
            &platz::Lie {
                city: level.city(),
                cover: &|x, z| ground.cover_at(x, z),
                height: &height,
                wet: &|x, z| water.level_at(x, z).is_some_and(|y| y > height(x, z)),
                kept: &own,
                half: side / 2.0,
            },
            way,
        )
    })
}

/// The walkable ground's plans for `level`, for `room`, keeping clear of
/// what the record keeps (`kept`), standing on `ground` - the height at
/// world `(x, z)`.
pub(crate) fn draw_core(
    level: &StreetLevel,
    room: &RoomScene,
    kept: &Kept,
    ground: &dyn Fn(f32, f32) -> f32,
    cover: &dyn Fn(f32, f32) -> Option<LandUse>,
) -> Vec<Plan> {
    let houses = buildings::plan(&level.buildings, room, kept, ground);
    let furniture = furniture::plan(&level.furniture, room, kept, ground);
    // What nobody surveyed (#2162) stands where these leave room, and plants
    // trees of its own.
    let mut free = pieces::Free::default();
    for copy in &houses.copies {
        let (yaw, half) = (copy.yaw, houses.buildings[copy.building].half());
        free.lot((copy.at.x, copy.at.z), yaw, half);
    }
    for copy in &furniture.copies {
        let reach = furniture.buildings[copy.building].reach();
        free.disc((copy.at.x, copy.at.z), reach);
    }
    for tree in &level.trees {
        free.disc((tree.x, tree.z), trees::TREE_REACH_M);
    }
    let mut planted = level.trees.clone();
    let mut on_square = Vec::new();
    let mut plans = Vec::new();
    if let Some(platz) = kept.platz() {
        let (things, trees) = platz_things::plan(platz, room, kept, &mut free, ground);
        plans.push(things);
        on_square = trees;
    }
    let site = yards::Site {
        city: level.city(),
        cover,
        ground,
    };
    if !site.city.is_empty() {
        let (yards, trees) = yards::plan(&site, room, kept, &mut free);
        planted.extend(trees);
        let walks = kerb::plan(&level.buildings, &site, room, kept, &mut free);
        let parked = parked::plan(&site, room, kept, &mut free);
        plans.extend([yards, walks, parked]);
    }
    // The square's own first and the survey's furniture last: a cap cuts from
    // the end.
    plans.insert(0, houses);
    plans.insert(1, trees::plan(&planted, &on_square, room, kept, ground));
    plans.push(furniture);
    plans
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{DefaultLanding, Fp, Fp2, Fp3, TransformData};

    #[test]
    fn what_takes_no_ground_keeps_none() {
        // A world as it is rolled: its land and its motes lie at the origin,
        // and its people and animals have their ranges about the arrival.
        let record = crate::worlds::build_room_for_did("did:plc:kept");
        let of = |name: &str| {
            places(&record, None, |placement| {
                placement.generator_ref() == Some(name)
            })
            .len()
        };
        let placed: Vec<&str> = record
            .placements
            .iter()
            .filter(|placement| matches!(placement, Placement::Absolute { .. }))
            .filter_map(Placement::generator_ref)
            .collect();
        let living: Vec<&str> = placed
            .iter()
            .copied()
            .filter(|name| name.starts_with("seeded_life_"))
            .collect();
        assert!(!living.is_empty(), "{placed:?}");
        for name in living.into_iter().chain(["base_terrain"]) {
            assert!(placed.contains(&name), "{placed:?}");
            assert_eq!(of(name), 0, "{name}");
        }
        assert_eq!(of("social_gateway"), 1);
    }

    #[test]
    fn the_record_keeps_its_landing_and_its_own_places() {
        let mut record = crate::worlds::build_room_for_did("did:plc:kept");
        record.default_landing = Some(DefaultLanding {
            pos: Fp2([50.0, 20.0]),
            ..Default::default()
        });
        record.placements = vec![
            Placement::Absolute {
                generator_ref: "house".to_owned(),
                transform: TransformData {
                    translation: Fp3([100.0, 3.0, 100.0]),
                    ..Default::default()
                },
                snap_to_terrain: true,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            },
            Placement::Absolute {
                generator_ref: "villa".to_owned(),
                transform: TransformData {
                    translation: Fp3([-100.0, 3.0, 0.0]),
                    ..Default::default()
                },
                snap_to_terrain: true,
                avoid_water: true,
                avoid_water_clearance: Fp(15.0),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            },
        ];
        let kept = Kept::of(Some(&record), (50.0, 20.0), None);
        // The landing, not the origin.
        assert!(!kept.clear(50.0, 20.0 + LANDING_CLEAR_M + 0.9, 1.0));
        assert!(kept.clear(50.0, 20.0 + LANDING_CLEAR_M + 1.1, 1.0));
        assert!(kept.clear(0.0, 0.0, 1.0));
        // A placement's declared reach, or the default, and the margin.
        let house = PLACEMENT_REACH_M + PLACEMENT_MARGIN_M;
        assert!(!kept.clear(100.0, 100.0 + house + 0.3, 0.4));
        assert!(kept.clear(100.0, 100.0 + house + 0.5, 0.4));
        let villa = 15.0 + PLACEMENT_MARGIN_M;
        assert!(!kept.clear(-100.0 + villa - 0.1, 0.0, 0.0));
        assert!(kept.clear(-100.0 + villa + 0.1, 0.0, 0.0));
        // No crown before a seeded landing's camera (#2148), whatever else
        // is planned there; without one a tree stands where Berlin has it.
        assert!(kept.clear_of_the_camera(50.0, 32.0));
        let kept = Kept {
            camera: Some([50.0, 32.0]),
            ..kept
        };
        assert!(!kept.clear_of_the_camera(50.0, 39.9) && kept.clear(50.0, 39.9, 1.0));
        assert!(kept.clear_of_the_camera(50.0, 40.1));
        // No record keeps the origin.
        assert!(!Kept::of(None, (0.0, 0.0), None).clear(LANDING_CLEAR_M - 1.0, 0.0, 0.5));
    }
}
