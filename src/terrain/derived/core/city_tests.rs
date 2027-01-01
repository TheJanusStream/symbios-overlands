//! The square, the yards and the walks (#2162) planned on a town made up for
//! it: five by five blocks of houses round a yard, a street on every side,
//! one block left open for a square.

use std::collections::HashSet;

use geodata::berlin::{BuildingUse, Development, LandUse};

use crate::pds::{DefaultLanding, Fp, Fp2, Placement, RoomRecord, SovereignTrack};
use crate::seeded::ThemeArchetype;
use crate::seeded::names::{BANNER, GATEWAY, LIFE, MONUMENT};
use crate::terrain::geo::city::CityGround;
use crate::terrain::geo::street_level::{CoreBuilding, StreetLevel};
use crate::terrain::{FinishedHeightMap, geo::GeoGround};

use super::super::fit::RoomScene;
use super::super::plan::{Plan, PlannedCopy};
use super::pieces::{Flat, Free, Piece};
use super::platz::{self, HALF_M, Lie, Platz};
use super::yards::{self, Site};
use super::{Kept, kerb, parked, platz_things};

/// The town's cells, and how wide a block is with its street (m).
const GRID: usize = 241;
const CELL: f32 = 2.0;
const PITCH: f32 = 96.0;
const HALF: f32 = (GRID - 1) as f32 * CELL / 2.0;

/// The block left open, by its column and row: no house, a square's paving.
const OPEN: (usize, usize) = (3, 2);

/// A town whose blocks are built up as `built`.
pub(crate) struct Town {
    city: CityGround,
    houses: Vec<CoreBuilding>,
}

fn ring(x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<Flat> {
    vec![(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0)]
}

impl Town {
    pub(crate) fn new(built: Development) -> Self {
        let (mut rings, mut blocks, mut houses) = (Vec::new(), Vec::new(), Vec::new());
        for row in 0..5 {
            for col in 0..5 {
                let (x, z) = (col as f32 * PITCH, row as f32 * PITCH);
                blocks.push((built, vec![ring(x + 9.0, z + 9.0, x + 87.0, z + 87.0)]));
                if (col, row) == OPEN {
                    continue;
                }
                // Its four wings, each with the turn of a front to its
                // street: local -Z turned by `yaw` looks (-sin, -cos).
                let quarter = std::f32::consts::FRAC_PI_2;
                for (wing, yaw) in [
                    (ring(x + 12.0, z + 12.0, x + 84.0, z + 24.0), 0.0),
                    (ring(x + 12.0, z + 72.0, x + 84.0, z + 84.0), 2.0 * quarter),
                    (ring(x + 12.0, z + 24.0, x + 24.0, z + 72.0), quarter),
                    (ring(x + 72.0, z + 24.0, x + 84.0, z + 72.0), -quarter),
                ] {
                    houses.push(CoreBuilding {
                        id: format!("house {row} {col} {yaw}").into(),
                        outline: wing.iter().map(|&(x, z)| (x - HALF, z - HALF)).collect(),
                        usage: BuildingUse::Residential,
                        storeys: Some(4),
                        peak_storeys: Some(4),
                        area: 800.0,
                        street_yaw: yaw,
                        development: Some(built),
                    });
                    rings.push(wing);
                }
            }
        }
        let side = 5.0 * PITCH;
        let streets: Vec<_> = (0..=5)
            .flat_map(|k| {
                let at = k as f32 * PITCH;
                [((at, 0.0), (at, side), 5.0), ((0.0, at), (side, at), 5.0)]
            })
            .collect();
        Town {
            city: CityGround::of((GRID, CELL), &rings, &streets, &blocks),
            houses,
        }
    }

    /// The heights and the street level it is seeded from.
    pub(crate) fn heightmap(self) -> FinishedHeightMap {
        let at = |i: usize| {
            let world = |k: usize| k as f32 * CELL - HALF;
            (world(i % GRID), world(i / GRID))
        };
        let mut heights = bevy_symbios_ground::HeightMap::new(GRID, GRID, CELL);
        for (i, h) in heights.data_mut().iter_mut().enumerate() {
            let (x, z) = at(i);
            *h = slope(x, z);
        }
        let cover = (0..GRID * GRID).map(|i| {
            let (x, z) = at(i);
            Self::cover(x, z)
        });
        let level = StreetLevel::new(self.houses, Vec::new(), Vec::new()).with_city(self.city);
        let ground = GeoGround::from_cover(GRID as u32, CELL, cover.collect(), Vec::new())
            .with_street_level(level);
        FinishedHeightMap(heights, Some(ground.into()))
    }

    /// The land use at `(x, z)`: none on a street and its walks, a square in
    /// the open block, flats in the others.
    fn cover(x: f32, z: f32) -> Option<LandUse> {
        let of = |w: f32| ((w + HALF) / PITCH, (w + HALF).rem_euclid(PITCH));
        let ((col, x), (row, z)) = (of(x), of(z));
        let block = (9.0..87.0).contains(&x) && (9.0..87.0).contains(&z);
        block.then_some(if (col as usize, row as usize) == OPEN {
            LandUse::Square
        } else {
            LandUse::Housing
        })
    }

    fn find(&self, kept: &[(f32, f32, f32)], way: Flat) -> Option<Platz> {
        platz::find(
            &Lie {
                city: &self.city,
                cover: &Self::cover,
                height: &slope,
                wet: &|_, _| false,
                kept,
                half: HALF,
            },
            way,
        )
    }

    fn site(&self) -> Site<'_> {
        Site {
            city: &self.city,
            cover: &Self::cover,
            ground: &slope,
        }
    }
}

/// Ground that falls 1 m in 100.
fn slope(x: f32, _: f32) -> f32 {
    30.0 + x * 0.01
}

/// The middle of the open block.
fn open() -> Flat {
    let middle = |k: usize| (k as f32 + 0.5) * PITCH - HALF;
    (middle(OPEN.0), middle(OPEN.1))
}

/// A record of Berlin as the roll leaves it, and its DID.
pub(crate) fn rolled() -> (String, RoomRecord) {
    (0..)
        .map(|i| format!("did:plc:platz{i}"))
        .map(|did| {
            let record = crate::worlds::build_room_for_did(&did);
            (did, record)
        })
        .find(|(_, record)| record.geo_source.is_some())
        .expect("a world of Berlin")
}

/// Every absolute placement of `record` whose name `of` takes: its name, its
/// place, and where its front looks.
fn placed(record: &RoomRecord, of: impl Fn(&str) -> bool) -> Vec<(String, [f32; 3], Flat)> {
    record
        .placements
        .iter()
        .filter_map(|placement| match placement {
            Placement::Absolute {
                generator_ref,
                transform,
                ..
            } if of(generator_ref) => {
                let front =
                    bevy::math::Quat::from_array(transform.rotation.0) * bevy::math::Vec3::NEG_Z;
                Some((
                    generator_ref.clone(),
                    transform.translation.0,
                    (front.x, front.z),
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_square_is_found_on_the_open_block_clear_of_walls_and_kerbs() {
    let town = Town::new(Development::Perimeter);
    let platz = town.find(&[], (0.0, -1.0)).expect("a square");
    let (x, z) = open();
    assert!(
        (platz.at.0 - x).hypot(platz.at.1 - z) < 40.0,
        "{platz:?}, not about {x} {z}"
    );
    for right in [-HALF_M, 0.0, HALF_M] {
        for ahead in [-HALF_M, 0.0, HALF_M] {
            let (x, z) = platz.out(right * 0.88, ahead * 0.88);
            assert!(town.city.wall_at(x, z) > 1.0, "a wall at {x} {z}");
            assert!(town.city.kerb_at(x, z) > 0.5, "a kerb at {x} {z}");
            // Its top lies over the ground everywhere under it.
            assert!(platz.top > slope(x, z), "{x} {z}");
        }
    }
    // The visitor stands on named ground, or the landing would be walked.
    let (x, z) = platz.out(0.0, -5.0);
    assert!(Town::cover(x, z).is_some());
    // The same again, and none where the record keeps all of it.
    assert_eq!(town.find(&[], (0.0, -1.0)), Some(platz));
    assert_eq!(town.find(&[(0.0, 0.0, 500.0)], (0.0, -1.0)), None);
    assert_eq!(
        platz::find(
            &Lie {
                city: &CityGround::default(),
                cover: &Town::cover,
                height: &slope,
                wet: &|_, _| false,
                kept: &[],
                half: HALF,
            },
            (0.0, -1.0)
        ),
        None
    );
}

/// The arrival goes to its square in one piece: everything as far from the
/// landing and as far round it as the roll stood it, on the paving.
#[test]
fn the_arrival_moves_to_its_square_whole() {
    let town = Town::new(Development::Perimeter);
    let (_, before) = rolled();
    let mut after = before.clone();
    let platz = platz::receive(&mut after, |_, way| town.find(&[], way)).expect("a square");
    let goes = |name: &str| [GATEWAY, MONUMENT, BANNER].contains(&name) || name.starts_with(LIFE);
    let (was, now) = (placed(&before, goes), placed(&after, goes));
    assert!(was.len() >= 3 && was.len() == now.len());
    let (from, to) = (
        before.default_landing.unwrap(),
        after.default_landing.unwrap(),
    );
    // How a place and a way lie before a landing: aside, ahead.
    let seen = |landing: &DefaultLanding, (x, z): Flat| {
        let yaw = landing.yaw_deg.0.to_radians();
        let (wx, wz) = (-yaw.sin(), -yaw.cos());
        (-wz * x + wx * z, wx * x + wz * z)
    };
    let off = |landing: &DefaultLanding, at: [f32; 3]| {
        seen(
            landing,
            (at[0] - landing.pos.0[0], at[2] - landing.pos.0[1]),
        )
    };
    for ((name, a, looked), (_, b, looks)) in was.iter().zip(&now) {
        let (p, q) = (off(&from, *a), off(&to, *b));
        assert!((p.0 - q.0).hypot(p.1 - q.1) < 0.02, "{name}: {p:?} {q:?}");
        let (p, q) = (seen(&from, *looked), seen(&to, *looks));
        assert!((p.0 - q.0).hypot(p.1 - q.1) < 0.01, "{name} looks {q:?}");
        if !name.starts_with(LIFE) {
            assert!(
                (b[1] + crate::foundation::MEMBER_SINK - platz.top).abs() < 0.001,
                "{name}: {b:?}"
            );
            assert!(platz.overlaps(b[0], b[2], 0.0), "{name} off the paving");
        }
    }
    assert!(to.y.unwrap().0 > platz.top, "a body over the paving");
    assert!(platz.overlaps(to.pos.0[0], to.pos.0[1], 0.0));
    assert!(platz.receiving.iter().all(|(.., reach)| *reach > 0.0));
    // And back: as it was rolled, to the letter, whoever kept it meanwhile.
    after.sanitize();
    let value = |record: &RoomRecord| serde_json::to_value(record).unwrap();
    let mut read: RoomRecord = serde_json::from_value(value(&after)).unwrap();
    for record in [&mut after, &mut read] {
        platz::send_home(record);
        assert_eq!(value(record), value(&before));
        platz::send_home(record);
        assert_eq!(value(record), value(&before), "home already");
    }
}

/// What an owner set stays: a gate they moved or turned keeps the whole
/// arrival where it is, and so does a landing of their own - the roll's,
/// moved in the World Editor, as well as a new one.
#[test]
fn an_owners_own_arrival_stays() {
    let town = Town::new(Development::Perimeter);
    let (_, record) = rolled();
    let gate = |by: fn(&mut crate::pds::TransformData)| {
        let mut record = record.clone();
        for placement in &mut record.placements {
            if let Placement::Absolute {
                generator_ref,
                transform,
                ..
            } = placement
                && generator_ref == GATEWAY
            {
                by(transform);
            }
        }
        record
    };
    let landing = |by: fn(&mut DefaultLanding)| {
        let mut record = record.clone();
        by(record.default_landing.as_mut().expect("a landing"));
        record
    };
    let mut set = record.clone();
    set.default_landing = Some(DefaultLanding {
        pos: Fp2([5.0, 9.0]),
        ..Default::default()
    });
    for (what, record) in [
        ("a gate moved", gate(|gate| gate.translation.0[0] += 3.0)),
        (
            "a gate turned",
            gate(|gate| gate.rotation.0 = [0.0, 0.6, 0.0, 0.8]),
        ),
        (
            "the landing moved",
            landing(|landing| landing.pos.0[0] += 1.0),
        ),
        (
            "the landing at a height",
            landing(|landing| landing.y = Some(Fp(40.0))),
        ),
        ("a landing of their own", set),
    ] {
        let mut after = record.clone();
        assert_eq!(
            platz::receive(&mut after, |_, way| town.find(&[], way)),
            None,
            "{what}"
        );
        let value = |record: &RoomRecord| serde_json::to_value(record).unwrap();
        assert_eq!(value(&after), value(&record), "{what}");
    }
}

/// What the roll turns to a visitor it turns to where they land, in a world
/// of Berlin and on a world's own ground: by that a landing is known for the
/// roll's.
#[test]
fn a_rolled_arrival_is_known_for_one() {
    let town = Town::new(Development::Perimeter);
    let mut berlins = 0;
    for i in 0..60 {
        let mut record = crate::worlds::build_room_for_did(&format!("did:plc:arrives{i}"));
        berlins += i32::from(record.geo_source.is_some());
        let found = platz::receive(&mut record, |_, way| town.find(&[], way));
        assert!(found.is_some(), "world {i}");
    }
    assert!((1..60).contains(&berlins), "{berlins} of Berlin");
}

/// An owner who sets part of an arrival elsewhere once it is on its square
/// keeps that when the square goes, and the rest goes home: nothing is left
/// at the height of a paving that is no longer there.
#[test]
fn what_an_owner_moved_on_the_square_stays_when_it_goes() {
    let town = Town::new(Development::Perimeter);
    let (_, before) = rolled();
    let mut record = before.clone();
    platz::receive(&mut record, |_, way| town.find(&[], way)).expect("a square");
    let on_square = record.default_landing;
    for placement in &mut record.placements {
        if let Placement::Absolute {
            generator_ref,
            transform,
            ..
        } = placement
            && generator_ref == GATEWAY
        {
            transform.translation.0[0] += 20.0;
        }
    }
    let gate = |record: &RoomRecord| placed(record, |name| name == GATEWAY).remove(0);
    let moved = gate(&record);
    // The landing moved by hand, in the World Editor: off the paving it is on
    // the ground, and one set where a body stands indoors at its height.
    let mut by_hand = record.clone();
    by_hand.default_landing.as_mut().unwrap().pos.0[1] += 40.0;
    let mut indoors = by_hand.clone();
    indoors.default_landing.as_mut().unwrap().y = Some(Fp(77.0));
    platz::step_off(&mut by_hand, on_square, false);
    platz::step_off(&mut indoors, on_square, true);
    assert_eq!(by_hand.default_landing.unwrap().y, None);
    assert_eq!(indoors.default_landing.unwrap().y, Some(Fp(77.0)));
    let set = by_hand.default_landing;

    for (mut record, landing) in [(record, before.default_landing), (by_hand, set)] {
        platz::send_home(&mut record);
        assert_eq!(record.default_landing, landing);
        let (_, at, _) = gate(&record);
        assert_eq!(
            (at[0], at[2]),
            (moved.1[0], moved.1[2]),
            "the gate is theirs"
        );
        for name in [MONUMENT, BANNER] {
            let of = |record: &RoomRecord| placed(record, |of| of == name);
            assert_eq!(of(&record), of(&before), "{name}");
        }
        for placement in &record.placements {
            if let Placement::Absolute {
                generator_ref,
                transform,
                snap_to_terrain,
                avoid_water,
                ..
            } = placement
                && [GATEWAY, MONUMENT, BANNER].contains(&generator_ref.as_str())
            {
                assert!(snap_to_terrain & avoid_water, "{generator_ref}");
                let sunk = transform.translation.0[1] + crate::foundation::MEMBER_SINK;
                assert!(sunk.abs() < 0.001, "{generator_ref} {sunk} m up");
            }
        }
    }
}

/// A square's ways are painted from its middle, to streets that are near,
/// and a later seeding takes them up again and nothing else.
#[test]
fn a_squares_ways_lead_to_its_streets_and_are_lifted_again() {
    let town = Town::new(Development::Perimeter);
    let (_, mut record) = rolled();
    let mine = SovereignTrack {
        line: vec![Fp2([1.0, 2.0]), Fp2([30.0, 2.0])],
        width: Fp(3.0),
        layer: Some(2),
    };
    let tracks = |record: &RoomRecord| {
        let terrain = crate::pds::find_terrain_config(record).expect("a terrain");
        terrain.paths.tracks.clone()
    };
    let rolled = tracks(&record);
    let platz = platz::receive(&mut record, |_, way| town.find(&[], way)).expect("a square");
    let ways = platz.ways(&town.city);
    assert!((2..=3).contains(&ways.len()), "{}", ways.len());
    for way in &ways[1..] {
        let [x, z] = way.line.last().unwrap().0;
        assert!(town.city.kerb_at(x, z) < 1.0, "ends at {x} {z}");
    }
    let terrain = crate::pds::find_terrain_config_mut(&mut record).unwrap();
    terrain.paths.tracks.push(mine.clone());
    terrain.paths.tracks.extend(ways);
    platz::send_home(&mut record);
    assert_eq!(tracks(&record), [rolled, vec![mine]].concat());
}

/// Every slug a planner names is in the catalogue: one misspelt would be a
/// thing that is never there.
#[test]
fn every_piece_the_planners_name_is_in_the_catalogue() {
    let named = yards::named()
        .into_iter()
        .chain(platz_things::named())
        .chain(kerb::NAMED.iter().copied())
        .chain(parked::named())
        .chain(super::pieces::with_a_solid())
        .chain(
            geodata::berlin::FurnitureKind::ALL
                .into_iter()
                .filter_map(super::furniture::berlins_own),
        );
    let missing: HashSet<&str> = named.filter(|slug| Piece::named(slug).is_none()).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// A room that grows `theme`.
fn room(theme: ThemeArchetype) -> RoomScene {
    RoomScene::for_did(&super::super::fit::did_of(theme))
}

/// Everything `plan` stands keeps clear of the walls and the carriageways.
fn stands_clear(town: &Town, plan: &Plan, wall: f32, kerb: f32) {
    for copy in &plan.copies {
        let PlannedCopy { at, .. } = copy;
        let slug = plan.buildings[copy.building].entry.slug();
        let (to_wall, to_kerb) = (town.city.wall_at(at.x, at.z), town.city.kerb_at(at.x, at.z));
        assert!(to_wall >= wall, "{slug} {to_wall} m from a wall at {at}");
        assert!(to_kerb >= kerb, "{slug} {to_kerb} m from a kerb at {at}");
    }
}

/// A yard is furnished and planted, whatever way its block is built up, and
/// what stands in it keeps off its walls and off each other.
#[test]
fn the_yards_hold_what_such_yards_do() {
    for (built, holds) in [
        (Development::Perimeter, "yard_sandpit"),
        (Development::Estate, "yard_climber"),
        (Development::Houses, "yard_vegetables"),
        (Development::Civic, "yard_table_tennis"),
        (Development::Works, "square_bicycles"),
    ] {
        let town = Town::new(built);
        let room = room(ThemeArchetype::ModernCity);
        let kept = Kept::of(None, open(), None);
        let (plan, trees) = yards::plan(&town.site(), &room, &kept, &mut Free::default());
        // Twenty-four yards of 48 x 48 m.
        assert!(
            plan.copies.len() >= 48 && plan.copies.len() <= yards::MOST_PIECES + 8,
            "{built:?}: {} pieces",
            plan.copies.len()
        );
        assert!(!trees.is_empty(), "{built:?}");
        stands_clear(&town, &plan, 0.4, 1.5);
        assert!(
            plan.buildings.iter().any(|b| b.entry.slug() == holds),
            "{built:?}: no {holds}"
        );
        // The nearest the landing stand each by itself, and not many.
        let alone = plan.copies.iter().filter(|copy| copy.alone).count();
        assert!((1..=32).contains(&alone), "{alone}");
        // None stands where another does, but a bench round a tree.
        for (i, a) in plan.copies.iter().enumerate() {
            for b in &plan.copies[..i] {
                assert!(a.at.distance(b.at) > 0.5, "{} {}", a.at, b.at);
            }
        }
        // The same yards on every visit.
        let (again, _) = yards::plan(&town.site(), &room, &kept, &mut Free::default());
        let at = |plan: &Plan| plan.copies.iter().map(|c| c.at).collect::<Vec<_>>();
        assert_eq!(at(&again), at(&plan));
    }
}

/// The walks before the houses have their bicycles and benches, and the
/// blocks of houses in gardens their hedges, all off the carriageway.
#[test]
fn the_walks_hold_bicycles_and_the_gardens_hedges() {
    let room = room(ThemeArchetype::ModernCity);
    let kept = Kept::of(None, open(), None);
    for (built, holds, not) in [
        (Development::Perimeter, "square_bicycle", "yard_hedge"),
        (Development::Houses, "yard_hedge", "square_cafe_table"),
    ] {
        let town = Town::new(built);
        let plan = kerb::plan(
            &town.houses,
            &town.site(),
            &room,
            &kept,
            &mut Free::default(),
        );
        let has = |slug: &str| plan.buildings.iter().any(|b| b.entry.slug() == slug);
        assert!(has(holds), "{built:?}: no {holds}");
        assert!(!has(not), "{built:?}: {not}");
        stands_clear(&town, &plan, 0.2, 0.3);
        assert!(plan.copies.len() <= kerb::MOST_PIECES + kerb::MOST_HEDGES);
    }
}

/// Cars stand by the kerbs, off the carriageway, each as its side drives and
/// not all of one colour; a world without them parks nothing.
#[test]
fn cars_are_parked_along_the_kerbs() {
    let town = Town::new(Development::Perimeter);
    let kept = Kept::of(None, open(), None);
    let plan_of = |theme| parked::plan(&town.site(), &room(theme), &kept, &mut Free::default());
    let plan = plan_of(ThemeArchetype::ModernCity);
    assert_eq!(plan.copies.len(), parked::MOST);
    assert!(plan.buildings.len() >= 5, "{} coats", plan.buildings.len());
    stands_clear(&town, &plan, 2.0, 0.7);
    for copy in &plan.copies {
        // Its nose, +X, along the street, the street to its left.
        let turn = bevy::math::Quat::from_rotation_y(copy.yaw);
        let (nose, left) = (turn * bevy::math::Vec3::X, turn * bevy::math::Vec3::NEG_Z);
        assert!(nose.x.abs().max(nose.z.abs()) > 0.999, "{nose}");
        let beside = copy.at + left * 0.9;
        assert!(
            town.city.kerb_at(beside.x, beside.z) < town.city.kerb_at(copy.at.x, copy.at.z),
            "the kerb is on its right at {}",
            copy.at
        );
    }
    assert!(plan_of(ThemeArchetype::AlienOrganic).copies.is_empty());
}

/// A coat of paint covers the car's own and leaves its chrome: should the
/// car's colour change, its paints must follow.
#[test]
fn a_car_is_painted_over_its_own_colour() {
    let car = crate::catalogue::by_slug("parked_car").expect("registered");
    let own = car.build("did:plc:car");
    for paint in parked::COATS.into_iter().flatten() {
        let painted = paint.on(own.clone());
        assert_ne!(
            serde_json::to_value(&painted).unwrap(),
            serde_json::to_value(&own).unwrap(),
            "{}",
            paint.name
        );
    }
}

/// What stands on a square leaves its gate, its monument and the way through
/// them free, and a tree stands in either opening ahead.
#[test]
fn a_squares_things_leave_its_gate_free() {
    let town = Town::new(Development::Perimeter);
    let (_, mut record) = rolled();
    let platz = platz::receive(&mut record, |_, way| town.find(&[], way)).expect("a square");
    for i in 0..40 {
        let room = RoomScene::for_did(&format!("did:plc:things{i}"));
        let kept = Kept::of(Some(&record), platz.out(0.0, -5.0), None).on(Some(platz));
        let mut free = Free::default();
        let (plan, trees) = platz_things::plan(&platz, &room, &kept, &mut free, &slope);
        assert_eq!(trees.len(), 2);
        assert!(plan.copies.len() >= 8, "{} things", plan.copies.len());
        for copy in &plan.copies {
            let slug = plan.buildings[copy.building].entry.slug();
            assert!(copy.alone, "{slug}");
            assert!(
                platz.overlaps(copy.at.x, copy.at.z, 0.0),
                "{slug} {}",
                copy.at
            );
            for (x, z, reach) in platz.receiving {
                let far = (copy.at.x - x).hypot(copy.at.z - z);
                assert!(far > reach, "{slug} {far} m from what receives");
            }
            // The way from the landing to the far side.
            let (dx, dz) = (copy.at.x - platz.at.0, copy.at.z - platz.at.1);
            let (right, ahead) = (
                -platz.way.1 * dx + platz.way.0 * dz,
                platz.way.0 * dx + platz.way.1 * dz,
            );
            assert!(
                right.abs() > 2.0 || ahead > 6.0,
                "{slug} in the way at {right} {ahead}"
            );
        }
        // Nothing else is planned on it.
        assert!(!kept.clear(platz.at.0, platz.at.1, 0.1));
        assert!(!free.is(platz.at, 0.1));
    }
}
