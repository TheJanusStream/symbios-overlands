//! The square a visitor arrives on in Berlin (#2162): a paved terrace with
//! trees in it, found where the city has room for one, and the landing, the
//! gate and what else the roll set down to receive a visitor moved onto it.
//!
//! The roll stands an arrival about the middle of a square kilometre it does
//! not know: that was a lawn, a yard or the bare rock between two streets.
//! Here the ground is known. [`find`] looks for the best place within
//! [`REACH_M`] of the middle: open, dry and level, by a street rather than in
//! a closed yard, a real square or a park before a lawn between flats, and
//! with houses across the view at the distance they look best from. The
//! visitor looks about the way the roll chose ([`MOST_TURN`]), which its hour
//! was lit for.
//!
//! [`receive`] moves the arrival there, whole: each thing keeps its place
//! about the landing. It moves only what still stands as the roll left it: an
//! owner's own landing, or a gate the owner has set elsewhere, stays. Where
//! the roll had it all is kept in the record, and [`send_home`] puts it back:
//! before every new seeding, so that the same square of Berlin always gives
//! the same world, and when a world leaves Berlin.
//!
//! Nothing here goes through platform maths (#1132): every visitor of an
//! unsaved world finds the same square.

use geodata::berlin::{Development, LandUse};

use super::super::fit::RoomScene;
use crate::foundation::MEMBER_SINK;
use crate::pds::{
    DefaultLanding, Fp, Fp2, Fp3, Fp4, Generator, MovedArrival, MovedThing, Placement, RoomRecord,
    SovereignTrack, TransformData,
};
use crate::seeded::names::{BANNER, GATEWAY, LIFE, MONUMENT, PLATZ};
use crate::terrain::geo::city::{CityGround, FAR_M};

/// The catalogue's paving.
const PAVING: &str = "square_paving";

/// Half its width (m).
pub(crate) const HALF_M: f32 = 11.0;

/// How high over its own origin the paving's top lies (m).
pub(crate) const TOP_M: f32 = 0.10;

/// How far the paving's top lies over the highest ground under it (m).
const OVER_M: f32 = 0.06;

/// How far from the middle of the land a square is looked for (m).
const REACH_M: f32 = 230.0;

/// The steps it is looked for in (m).
const STEP_M: f32 = 4.0;

/// The most the ground under a square may fall (m): its steps and its skirt
/// reach down as far.
const MOST_FALL_M: f32 = 0.9;

/// The most a view counts for ([`view`]).
const MOST_VIEW: f32 = 1.6;

/// How far before the square's middle the visitor stands (m).
const BEFORE_M: f32 = 5.0;

/// How much room a square leaves before a house wall and a kerb (m).
const TO_WALL_M: f32 = 1.4;
const TO_KERB_M: f32 = 0.8;

/// How far to either side of the way the roll looked a visitor may look, in
/// steps of [`TURN`] (rad).
const MOST_TURN: i32 = 3;
const TURN: f32 = std::f32::consts::TAU / 16.0;

/// A square, found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Platz {
    /// Its middle, in the world.
    pub at: (f32, f32),
    /// The way a visitor looks across it, a unit long.
    pub way: (f32, f32),
    /// How high its paving's top lies.
    pub top: f32,
    /// What receives a visitor on it, `(x, z, radius)`, nothing wide where a
    /// thing of it is missing ([`receive`]).
    pub receiving: [(f32, f32, f32); 3],
    /// The side of the way its gate stands on: 1 on the visitor's right.
    pub gate_side: f32,
}

/// What [`find`] asks of the ground.
pub(crate) struct Lie<'a> {
    pub city: &'a CityGround,
    pub cover: &'a dyn Fn(f32, f32) -> Option<LandUse>,
    pub height: &'a dyn Fn(f32, f32) -> f32,
    /// Whether water is drawn over a place.
    pub wet: &'a dyn Fn(f32, f32) -> bool,
    /// The places the record keeps for its own, `(x, z, radius)`.
    pub kept: &'a [(f32, f32, f32)],
    /// Half the land's width (m).
    pub half: f32,
}

impl Platz {
    /// The world place `right` metres to the right of its middle and `ahead`
    /// metres on, as its visitor looks.
    pub(crate) fn out(&self, right: f32, ahead: f32) -> (f32, f32) {
        let (wx, wz) = self.way;
        (
            self.at.0 - wz * right + wx * ahead,
            self.at.1 + wx * right + wz * ahead,
        )
    }

    /// The way `(right, ahead)` runs in the world.
    pub(crate) fn along(&self, (right, ahead): (f32, f32)) -> (f32, f32) {
        let (wx, wz) = self.way;
        (-wz * right + wx * ahead, wx * right + wz * ahead)
    }

    /// Whether a disc of `reach` about `(x, z)` overlaps its paving.
    pub(crate) fn overlaps(&self, x: f32, z: f32, reach: f32) -> bool {
        let (dx, dz) = (x - self.at.0, z - self.at.1);
        let (wx, wz) = self.way;
        let past = |d: f32| (d.abs() - HALF_M).max(0.0);
        let (right, ahead) = (past(-wz * dx + wx * dz), past(wx * dx + wz * dz));
        right * right + ahead * ahead < reach * reach || (right == 0.0 && ahead == 0.0)
    }
}

impl Platz {
    /// The ground painted round it and to the nearest streets, in the layer
    /// the city's walks are painted in: each from its middle, by which a
    /// later seeding knows them again ([`send_home`]).
    pub(crate) fn ways(&self, city: &CityGround) -> Vec<SovereignTrack> {
        let (x, z) = self.at;
        let track = |to: (f32, f32), width: f32| SovereignTrack {
            line: [self.at, to].map(|(x, z)| Fp2([x, z]).on_wire()).to_vec(),
            width: Fp(width),
            layer: Some(WALKS),
        };
        let mut ways = vec![track((x + self.way.0, z + self.way.1), ROUND_M)];
        // The feet of the ways to each stretch of street in reach, nearest
        // first, that no house stands in.
        let mut feet: Vec<(f32, (f32, f32))> = city
            .streets()
            .iter()
            .map(|&(a, b, _)| {
                let (dx, dz) = (b.0 - a.0, b.1 - a.1);
                let long2 = (dx * dx + dz * dz).max(1e-6);
                let on = (((x - a.0) * dx + (z - a.1) * dz) / long2).clamp(0.0, 1.0);
                let foot = (a.0 + dx * on, a.1 + dz * on);
                (libm::hypotf(foot.0 - x, foot.1 - z), foot)
            })
            .filter(|&(far, _)| far < FARTHEST_STREET_M)
            .collect();
        feet.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut led: Vec<(f32, f32)> = Vec::new();
        for (far, foot) in feet {
            let way = ((foot.0 - x) / far, (foot.1 - z) / far);
            let apart = led
                .iter()
                .all(|other| other.0 * way.0 + other.1 * way.1 < 0.2);
            let open = (1..=(far / 2.0) as usize).all(|k| {
                let out = k as f32 * 2.0;
                city.wall_at(x + way.0 * out, z + way.1 * out) > 1.5
            });
            if apart && open && led.len() < 2 {
                led.push(way);
                ways.push(track(foot, WALK_M));
            }
        }
        ways
    }

    /// Its paving, in `room`'s finish, and where that lies: none in a build
    /// whose catalogue has none.
    pub(crate) fn paving(&self, room: &RoomScene) -> Option<(Generator, Placement)> {
        let entry = crate::catalogue::by_slug(PAVING)?;
        let (_, (prosperity, escalation)) = room.theme();
        let mut paving = entry.build(&room.did);
        crate::pds::material_finish::apply_socio_finish(&mut paving, prosperity, escalation);
        // Its front looks the visitor's way.
        let half = libm::atan2f(-self.way.0, -self.way.1) * 0.5;
        let transform = TransformData {
            translation: Fp3([self.at.0, self.top - TOP_M, self.at.1]).on_wire(),
            rotation: Fp4([0.0, libm::sinf(half), 0.0, libm::cosf(half)].map(|v| Fp(v).on_wire().0)),
            ..TransformData::default()
        };
        Some((
            paving,
            Placement::Absolute {
                generator_ref: PLATZ.to_owned(),
                transform,
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: Fp(HALF_M * std::f32::consts::SQRT_2).on_wire(),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            },
        ))
    }
}

/// The ground layer a core's walks are painted in
/// ([`crate::terrain::geo`]'s street space).
const WALKS: u8 = 2;

/// How wide round its middle the ground about a square is paved, and how
/// wide a walk leads from it to the nearest street (m).
const ROUND_M: f32 = 30.0;
const WALK_M: f32 = 4.5;

/// How far the farthest street lies that a square has a walk to (m).
const FARTHEST_STREET_M: f32 = 90.0;

/// Take `record`'s arrival off the square a seeding moved it to: the ways
/// painted from there, and everything that went there back to where the roll
/// has it. What its owner has set elsewhere since stays where they set it,
/// on the ground again where the paving held it up.
pub(crate) fn send_home(record: &mut RoomRecord) {
    let Some(mut grown) = record.grown.take() else {
        return;
    };
    let moved = grown.arrival.take();
    if let Some(moved) = moved {
        let [x, z] = moved.square.0;
        if let Some(terrain) = crate::pds::find_terrain_config_mut(record) {
            terrain.paths.tracks.retain(|track| {
                let from = track.line.first().map_or([f32::MAX; 2], |p| p.0);
                track.layer != Some(WALKS) || (from[0] - x).abs() + (from[1] - z).abs() > 0.01
            });
        }
        if let Some(landing) = &mut record.default_landing {
            if *landing == moved.to {
                *landing = moved.landing;
            } else if landing.y == moved.to.y {
                landing.y = None;
            }
        }
        // How high the square held its gate, its monument and its banner.
        let held = moved.to.y.map(|y| y.0 - BODY_M - MEMBER_SINK);
        for placement in &mut record.placements {
            let name = placement.generator_ref();
            let Some(home) = moved.things.iter().find(|home| name == Some(&home.of)) else {
                continue;
            };
            let was = placement.clone();
            let stands = grown.stands(&was);
            if let Placement::Absolute {
                transform,
                snap_to_terrain,
                avoid_water,
                ..
            } = placement
            {
                let y = transform.translation.0[1];
                if stands {
                    transform.translation = home.at.translation;
                    transform.rotation = home.at.rotation;
                }
                let on_paving = held.is_some_and(|held| (y - held).abs() < 0.001);
                if receives(&home.of) && (stands || (!*snap_to_terrain && on_paving)) {
                    (*snap_to_terrain, *avoid_water) = (true, true);
                    transform.translation.0[1] = home.at.translation.0[1];
                }
            }
            if stands {
                grown.remark(&was, placement);
            }
        }
    }
    record.grown = Some(grown);
}

/// The landing of `record`, which was `was`, has been set elsewhere by its
/// owner: off the paving it stands on the ground, unless they say how high
/// (`own_height`).
pub(crate) fn step_off(record: &mut RoomRecord, was: Option<DefaultLanding>, own_height: bool) {
    let to = record
        .grown
        .as_ref()
        .and_then(|grown| grown.arrival.as_ref());
    let Some(to) = to.map(|moved| moved.to).filter(|to| was == Some(*to)) else {
        return;
    };
    if let Some(landing) = record.default_landing.as_mut()
        && landing.pos != to.pos
        && !(own_height && landing.y != to.y)
    {
        landing.y = None;
    }
}

/// The best place for a square on `lie`, its visitor looking about `way`;
/// none where there is no room for one.
pub(crate) fn find(lie: &Lie, way: (f32, f32)) -> Option<Platz> {
    if lie.city.is_empty() {
        return None;
    }
    let ways: Vec<(f32, f32)> = (-MOST_TURN..=MOST_TURN)
        .map(|k| turned(way, k as f32 * TURN))
        .collect();
    let steps = (REACH_M / STEP_M) as i32;
    let mut best: Option<(f32, Platz)> = None;
    for row in -steps..=steps {
        for col in -steps..=steps {
            let at = (col as f32 * STEP_M, row as f32 * STEP_M);
            let far = libm::hypotf(at.0, at.1);
            if far > REACH_M
                || at.0.abs().max(at.1.abs()) > lie.half - 2.0 * HALF_M
                || lie.city.wall_at(at.0, at.1) < HALF_M + TO_WALL_M
                || lie.city.kerb_at(at.0, at.1) < HALF_M + TO_KERB_M
            {
                continue;
            }
            // What cannot win, whatever its view, is not looked at.
            let loses = |liked: f32| best.is_some_and(|(most, _)| liked + MOST_VIEW <= most);
            let Some(liked) = place(lie, at).map(|liked| liked - far / 160.0) else {
                continue;
            };
            if loses(liked) || !open(lie, at) {
                continue;
            }
            let (low, high) = fall(lie, at);
            let liked = liked - 1.2 * (high - low);
            if high - low > MOST_FALL_M || loses(liked) {
                continue;
            }
            for (k, &way) in ways.iter().enumerate() {
                let platz = Platz {
                    at,
                    way,
                    top: 0.0,
                    receiving: [(0.0, 0.0, 0.0); 3],
                    gate_side: 1.0,
                };
                let Some(seen) = stands(lie, &platz).then(|| view(lie, &platz)) else {
                    continue;
                };
                let turned = (k as i32 - MOST_TURN).unsigned_abs() as f32;
                let liked = liked + seen - 0.08 * turned;
                if best.is_none_or(|(most, _)| liked > most) {
                    best = Some((liked, platz));
                }
            }
        }
    }
    let (_, mut platz) = best?;
    platz.top = fall(lie, platz.at).1 + OVER_M;
    Some(platz)
}

/// `way` turned by `by` (rad), clockwise from above.
fn turned((x, z): (f32, f32), by: f32) -> (f32, f32) {
    let (sin, cos) = (libm::sinf(by), libm::cosf(by));
    (x * cos - z * sin, x * sin + z * cos)
}

/// The lowest and the highest ground under a square about `at`.
fn fall(lie: &Lie, at: (f32, f32)) -> (f32, f32) {
    let mut span = (f32::MAX, f32::MIN);
    for row in -3..=3 {
        for col in -3..=3 {
            let to = |k: i32| k as f32 * (HALF_M + 1.0) / 3.0;
            let y = (lie.height)(at.0 + to(col), at.1 + to(row));
            span = (span.0.min(y), span.1.max(y));
        }
    }
    span
}

/// How good a place `at` is for a square, level as it may be, whichever way
/// it faces; none in water.
fn place(lie: &Lie, at: (f32, f32)) -> Option<f32> {
    let (x, z) = at;
    let kind = match (lie.cover)(x, z) {
        Some(LandUse::Square) => 1.2,
        Some(LandUse::Park) => 0.6,
        Some(LandUse::Core | LandUse::Mixed) => 0.4,
        Some(LandUse::Meadow | LandUse::PublicSpecial) => 0.1,
        Some(LandUse::Housing) => match lie.city.development_at(x, z) {
            Some(Development::Estate) => 0.2,
            _ => 0.0,
        },
        // Street space: a wide one between the kerbs and the houses.
        None => 0.5,
        Some(LandUse::Farmland | LandUse::Forest | LandUse::Construction) => -0.4,
        Some(LandUse::Commercial | LandUse::FallowMeadow | LandUse::FallowMixed) => -0.3,
        Some(LandUse::Sport | LandUse::FallowBare | LandUse::Utility) => -0.8,
        Some(
            LandUse::Cemetery
            | LandUse::Allotment
            | LandUse::Cottage
            | LandUse::Nursery
            | LandUse::Traffic,
        ) => -1.6,
        Some(LandUse::Water) => return None,
    };
    // By a street rather than in a closed yard: a kerb in reach of the map.
    let street = if lie.city.kerb_at(x, z) < FAR_M - 0.5 {
        0.5
    } else {
        0.0
    };
    Some(kind + street)
}

/// Whether a square about `at` lies on dry ground that the record keeps for
/// nothing of its own.
fn open(lie: &Lie, (x, z): (f32, f32)) -> bool {
    let round = [
        (1.0, 0.0),
        (0.7, 0.7),
        (0.0, 1.0),
        (-0.7, 0.7),
        (-1.0, 0.0),
        (-0.7, -0.7),
        (0.0, -1.0),
        (0.7, -0.7),
    ];
    let dry = std::iter::once((0.0, 0.0)).chain(round).all(|(dx, dz)| {
        let (x, z) = (x + dx * (HALF_M + 3.0), z + dz * (HALF_M + 3.0));
        (lie.cover)(x, z) != Some(LandUse::Water) && !(lie.wet)(x, z)
    });
    let reach = HALF_M * std::f32::consts::SQRT_2;
    let free = lie.kept.iter().all(|&(kx, kz, kr)| {
        let (dx, dz) = (kx - x, kz - z);
        dx * dx + dz * dz > (kr + reach) * (kr + reach)
    });
    dry && free
}

/// Whether `platz` stands clear of walls and kerbs at its corners, a body at
/// its landing and the camera behind it.
fn stands(lie: &Lie, platz: &Platz) -> bool {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];
    let clear = corners.into_iter().all(|(right, ahead)| {
        // The paving's corners are cut off.
        let (x, z) = platz.out(right * HALF_M * 0.88, ahead * HALF_M * 0.88);
        lie.city.wall_at(x, z) >= TO_WALL_M && lie.city.kerb_at(x, z) >= TO_KERB_M
    });
    let camera = crate::basis::view::ORBIT_RADIUS + BEFORE_M;
    let behind = [0.5, 0.75, 1.0].into_iter().all(|share| {
        let (x, z) = platz.out(0.0, -camera * share);
        lie.city.wall_at(x, z) >= 2.5
    });
    // A landing is walked off street space and water, so it is on neither.
    let named = [
        (0.0, 0.0),
        (1.2, 0.0),
        (-1.2, 0.0),
        (0.0, 1.2),
        (0.0, -1.2),
        (0.9, 0.9),
        (-0.9, 0.9),
        (0.9, -0.9),
        (-0.9, -0.9),
    ]
    .into_iter()
    .all(|(right, ahead)| {
        let (x, z) = platz.out(right, ahead - BEFORE_M);
        (lie.cover)(x, z).is_some()
    });
    clear && behind && named
}

/// How good the view across `platz` is: houses on every side of it, near
/// enough to see their windows and far enough to see their roofs.
fn view(lie: &Lie, platz: &Platz) -> f32 {
    /// The sides of the view that are looked down, by how far they turn
    /// (rad), and how much each counts.
    const LOOKS: [(f32, f32); 5] = [
        (-0.5, 0.25),
        (-0.24, 0.35),
        (0.0, 0.4),
        (0.24, 0.35),
        (0.5, 0.25),
    ];
    let eye = platz.out(0.0, -BEFORE_M);
    LOOKS
        .iter()
        .map(|&(turn, counts)| {
            let way = turned(platz.way, turn);
            let mut out = HALF_M;
            while out < 150.0 {
                let wall = lie.city.wall_at(eye.0 + way.0 * out, eye.1 + way.1 * out);
                if wall < 0.5 {
                    break;
                }
                out += wall.max(1.0);
            }
            let liked = if out < 24.0 {
                ((out - 13.0) / 11.0).clamp(0.0, 1.0)
            } else if out <= 50.0 {
                1.0
            } else {
                (1.0 - (out - 50.0) / 70.0).clamp(0.05, 1.0)
            };
            counts * liked
        })
        .sum()
}

/// How far beside the landing what receives a visitor may look past it, and
/// be turned to it as the roll turned it (m): what the wire's grid rounds.
const ASIDE_M: f32 = 0.05;

/// The landing of `record`, where its arrival stands as the roll left it. The
/// roll has a gate there, and turns what receives a visitor to the landing:
/// where one of them looks past it, somebody moved the landing.
fn as_rolled(record: &RoomRecord) -> Option<DefaultLanding> {
    let landing = record
        .default_landing
        .filter(|landing| landing.avoid_water && landing.y.is_none())?;
    let grown = record.grown.as_ref()?;
    let [x, z] = landing.pos.0;
    let looks_at_it = |transform: &TransformData| {
        let [_, s, _, c] = transform.rotation.0;
        let front = (-2.0 * s * c, s * s - c * c);
        let (dx, dz) = (
            x - transform.translation.0[0],
            z - transform.translation.0[2],
        );
        let (ahead, aside) = (dx * front.0 + dz * front.1, dx * front.1 - dz * front.0);
        ahead > 0.0 && aside.abs() < ASIDE_M
    };
    let mut gate = false;
    for placement in &record.placements {
        if let Placement::Absolute {
            generator_ref,
            transform,
            ..
        } = placement
            && receives(generator_ref)
            && grown.stands(placement)
        {
            if !looks_at_it(transform) {
                return None;
            }
            gate |= generator_ref == GATEWAY;
        }
    }
    gate.then_some(landing)
}

/// Whether `placement` of `record` goes with its arrival: what receives a
/// visitor, and who lives about it, standing where the roll set it down.
pub(crate) fn moves(record: &RoomRecord, placement: &Placement) -> bool {
    let of = placement.generator_ref().unwrap_or_default();
    (receives(of) || of.starts_with(LIFE))
        && record
            .grown
            .as_ref()
            .is_some_and(|grown| grown.stands(placement))
}

/// Whether what is called `name` stands at a seeded arrival.
fn receives(name: &str) -> bool {
    [GATEWAY, MONUMENT, BANNER].contains(&name)
}

/// The way a body faces that is turned by `yaw_deg`.
fn facing(yaw_deg: f32) -> (f32, f32) {
    let yaw = yaw_deg.to_radians();
    (-libm::sinf(yaw), -libm::cosf(yaw))
}

/// Move `record`'s arrival - its landing, its gate, monument and banner, and
/// whoever lives about it - onto the square `find` finds for a visitor who
/// looks the way given. It stays where it is where none is found, and where
/// it is not as it was rolled. Where it all stood is kept
/// ([`MovedArrival`]), for [`send_home`].
pub(crate) fn receive(
    record: &mut RoomRecord,
    find: impl FnOnce(&RoomRecord, (f32, f32)) -> Option<Platz>,
) -> Option<Platz> {
    let was = as_rolled(record)?;
    let way = facing(was.yaw_deg.0);
    let mut platz = find(record, way)?;
    let from = was.pos.0;
    let (to, now) = (platz.out(0.0, -BEFORE_M), platz.way);
    // The turn from the old way to the new one, seen from above, and half of
    // it about +Y, which turns the other way round.
    let (cos, sin) = (way.0 * now.0 + way.1 * now.1, way.0 * now.1 - way.1 * now.0);
    let half = -libm::atan2f(sin, cos) * 0.5;
    let (half_sin, half_cos) = (libm::sinf(half), libm::cosf(half));
    let moving: Vec<usize> = (0..record.placements.len())
        .filter(|&i| moves(record, &record.placements[i]))
        .collect();
    let mut things = Vec::with_capacity(moving.len());
    let mut grown = record.grown.take()?;
    for i in moving {
        let placement = &mut record.placements[i];
        let stood = placement.clone();
        if let Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            ..
        } = placement
        {
            things.push(MovedThing {
                of: generator_ref.clone(),
                at: transform.clone(),
            });
            let [x, mut y, z] = transform.translation.0;
            let (dx, dz) = (x - from[0], z - from[1]);
            let (x, z) = (to.0 + dx * cos - dz * sin, to.1 + dx * sin + dz * cos);
            if receives(generator_ref) {
                let free = platz.receiving.iter().position(|(.., reach)| *reach == 0.0);
                if let Some(free) = free {
                    platz.receiving[free] = (x, z, avoid_water_clearance.0.max(0.5));
                }
                if generator_ref == GATEWAY {
                    let aside = (x - to.0) * -now.1 + (z - to.1) * now.0;
                    platz.gate_side = if aside < 0.0 { -1.0 } else { 1.0 };
                }
                // On the paving.
                (*snap_to_terrain, *avoid_water) = (false, false);
                y = platz.top - MEMBER_SINK;
            }
            transform.translation = Fp3([x, y, z]).on_wire();
            let [_, s, _, c] = transform.rotation.0;
            let turned = [s * half_cos + c * half_sin, c * half_cos - s * half_sin];
            let [s, c] = turned.map(|v| Fp(v).on_wire().0);
            transform.rotation = Fp4([0.0, s, 0.0, c]);
        }
        grown.remark(&stood, placement);
    }
    let landing = DefaultLanding {
        pos: Fp2([to.0, to.1]).on_wire(),
        y: Some(Fp(platz.top + BODY_M).on_wire()),
        // As the sanitiser writes a turn, or a peer would read another.
        yaw_deg: Fp(libm::atan2f(-now.0, -now.1).to_degrees().rem_euclid(360.0)).on_wire(),
        ..was
    };
    grown.arrival = Some(Box::new(MovedArrival {
        square: Fp2([platz.at.0, platz.at.1]).on_wire(),
        landing: was,
        to: landing,
        things,
    }));
    record.grown = Some(grown);
    record.default_landing = Some(landing);
    Some(platz)
}

/// How high over the paving a landing names a body's origin (m).
const BODY_M: f32 = crate::basis::bodies::SPAWN_HEIGHT_OFFSET;
