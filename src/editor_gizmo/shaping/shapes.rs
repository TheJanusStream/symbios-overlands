//! Shaping the ground, written into a world's record: the half of the tool
//! that knows no pointer and no window, so a person's hands ([`super`]) and
//! an agent's `shape` go through the same functions.

use bevy::prelude::*;

use crate::editor_gizmo::lay::rows::terrain_mut;
use crate::pds::{
    LandShape, LandShapeKind, RoomRecord, ShapedPiece, TunnelEnd, find_terrain_config, limits,
};

const GONE: &str = "That shape is no longer there.";
pub(super) const NO_WATER: &str = "A bay fills with water, and this world has none yet.";
const NO_GROUND: &str = "This world has no ground to shape.";

/// The world's shapes, those of a newer build among them.
pub fn shapes(record: &RoomRecord) -> &[LandShape] {
    find_terrain_config(record).map_or(&[], |terrain| &terrain.shapes)
}

/// The shape `index`, where this build can draw it.
pub fn piece(record: &RoomRecord, index: usize) -> Option<&ShapedPiece> {
    shapes(record).get(index)?.piece()
}

/// The shapes a hand laid or changed: not the seeded land's own.
pub fn by_hand(record: &RoomRecord) -> impl Iterator<Item = &LandShape> {
    shapes(record)
        .iter()
        .filter(|shape| shape.piece().is_none_or(|piece| !piece.seeded))
}

/// Its name on the screen.
pub fn name(piece: &ShapedPiece) -> &'static str {
    match piece.kind {
        LandShapeKind::Hill if piece.height.0 < 0.0 => "Hollow",
        LandShapeKind::Hill if piece.points.len() > 1 => "Ridge",
        LandShapeKind::Hill => "Hill",
        LandShapeKind::Level => "Level place",
        LandShapeKind::River => "River",
        LandShapeKind::Ramp => "Ramp",
        LandShapeKind::Bay => "Bay",
        LandShapeKind::Crater => "Crater",
        LandShapeKind::Tunnel if piece.end == TunnelEnd::Cave => "Cave",
        LandShapeKind::Tunnel => "Tunnel",
    }
}

/// How high or how deep it is, in words; nothing for a ramp, which has no
/// height of its own.
pub(crate) fn how_high(piece: &ShapedPiece) -> String {
    let height = piece.height.0;
    let metres = format!("{:.0} m", height.abs());
    match piece.kind {
        LandShapeKind::Ramp => String::new(),
        LandShapeKind::Level if height.abs() < 0.5 => "at the land's own height".into(),
        LandShapeKind::Level if height > 0.0 => format!("{metres} higher"),
        LandShapeKind::Level => format!("{metres} lower"),
        LandShapeKind::Hill if height >= 0.0 => format!("{metres} high"),
        LandShapeKind::Tunnel => format!("{metres} high"),
        _ => format!("{metres} deep"),
    }
}

/// Why `piece` is no shape anybody could see.
fn refusal(record: &RoomRecord, piece: &ShapedPiece) -> Option<String> {
    let points = piece.points.len();
    if !piece
        .points
        .iter()
        .all(|p| p.0.iter().all(|v| v.is_finite()))
    {
        return Some("A point is not a number.".into());
    }
    if points > limits::MAX_LAND_SHAPE_POINTS {
        return Some(format!(
            "A shape follows {} points at most.",
            limits::MAX_LAND_SHAPE_POINTS
        ));
    }
    let apart = piece
        .points
        .windows(2)
        .any(|run| Vec2::from(run[0].0).distance(Vec2::from(run[1].0)) > 0.05);
    if points < piece.kind.least_points() || (piece.kind.least_points() > 1 && !apart) {
        return Some(match piece.kind {
            LandShapeKind::River => "A river needs two different points: where it comes from and \
                 where it goes."
                .into(),
            LandShapeKind::Tunnel => "A tunnel needs two different points: where it goes into the \
                 hill, and where it comes out or ends."
                .into(),
            _ => "A ramp needs two different points: its bottom and its top.".into(),
        });
    }
    if piece.kind == LandShapeKind::Bay && crate::terrain::sea(record).is_none() {
        return Some(NO_WATER.into());
    }
    None
}

/// Lay `piece` on the ground, after every shape already there. Its number in
/// the list, or why it cannot be; a refused one leaves the record as it was.
pub fn add(record: &mut RoomRecord, mut piece: ShapedPiece) -> Result<usize, String> {
    if let Some(why) = refusal(record, &piece) {
        return Err(why);
    }
    let terrain = terrain_mut(record).ok_or(NO_GROUND)?;
    if terrain.shapes.len() >= limits::MAX_LAND_SHAPES {
        return Err(format!(
            "This world's ground holds {} shapes, and that is all it can.",
            limits::MAX_LAND_SHAPES
        ));
    }
    let tunnels = || terrain.shapes.iter().filter_map(LandShape::piece);
    if piece.kind == LandShapeKind::Tunnel
        && tunnels()
            .filter(|other| other.kind == LandShapeKind::Tunnel)
            .count()
            >= limits::MAX_TUNNELS
    {
        return Err(crate::terrain::tunnels::Why::TooMany.words().into());
    }
    piece.seeded = false;
    if piece.seed == 0 {
        piece.seed = seed_of(&piece, terrain.shapes.len());
    }
    terrain.shapes.push(piece.into());
    Ok(terrain.shapes.len() - 1)
}

/// Which crags a new shape gets: another's for every place and every turn, so
/// two hills side by side are not the same hill twice.
fn seed_of(piece: &ShapedPiece, before: usize) -> u32 {
    piece
        .points
        .iter()
        .flat_map(|p| p.0)
        .fold(0x811C_9DC5 ^ before as u32, |seed, v| {
            (seed ^ v.to_bits())
                .wrapping_mul(0x0100_0193)
                .rotate_left(5)
        })
        .max(1)
}

/// Change the shape `index` as `change` says, which makes one of the seeded
/// land's own the owner's. Refused, it stays as it was.
pub fn change(
    record: &mut RoomRecord,
    index: usize,
    change: impl FnOnce(&mut ShapedPiece),
) -> Result<(), String> {
    let mut next = piece(record, index).ok_or(GONE)?.clone();
    change(&mut next);
    next.seeded = false;
    if let Some(why) = refusal(record, &next) {
        return Err(why);
    }
    let terrain = terrain_mut(record).ok_or(GONE)?;
    *terrain.shapes.get_mut(index).ok_or(GONE)? = next.into();
    Ok(())
}

/// Take the shape `index` off the ground, a newer build's too.
pub fn remove(record: &mut RoomRecord, index: usize) -> Result<(), String> {
    let terrain = terrain_mut(record).ok_or(GONE)?;
    if index >= terrain.shapes.len() {
        return Err(GONE.into());
    }
    terrain.shapes.remove(index);
    Ok(())
}

/// How far `at` is from the line `points`, or from its one point (m).
pub(super) fn off_line(points: &[[f32; 2]], at: Vec2) -> f32 {
    match points {
        [] => f32::INFINITY,
        [only] => Vec2::from(*only).distance(at),
        _ => points
            .windows(2)
            .map(|run| crate::pds::line::off_the_way(at.to_array(), run[0], run[1]))
            .fold(f32::INFINITY, f32::min),
    }
}

/// The shape somebody means who points at `at`: of those whose middle or
/// upper slope is there, the last laid, which is the one they see.
pub(crate) fn at(record: &RoomRecord, at: Vec2) -> Option<usize> {
    shapes(record).iter().rposition(|shape| {
        shape.piece().is_some_and(|piece| {
            let points: Vec<[f32; 2]> = piece.points.iter().map(|p| p.0).collect();
            // On the hill over a tunnel one means the hill, but for right
            // above it.
            let slope = if piece.kind == LandShapeKind::Tunnel {
                1.0
            } else {
                piece.sides.0 * 0.5
            };
            off_line(&points, at) <= piece.width.0 * 0.5 + slope
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::Fp;

    /// A world whose land has no shapes of its own.
    fn world() -> RoomRecord {
        let mut record = crate::worlds::build_room_for_did("did:plc:shaper");
        terrain_mut(&mut record).expect("a terrain").shapes.clear();
        record
    }

    fn written(record: &RoomRecord) -> serde_json::Value {
        serde_json::to_value(record).expect("a record is written")
    }

    fn hill(at: [f32; 2]) -> ShapedPiece {
        ShapedPiece::new(LandShapeKind::Hill, [at])
    }

    #[test]
    fn a_shape_is_added_changed_found_and_taken_off() {
        let mut record = world();
        let before = written(&record);
        let index = add(&mut record, hill([100.0, 50.0])).expect("a hill");
        assert_eq!(index, 0);
        let other = add(&mut record, hill([-200.0, 50.0])).expect("another");
        let seed = |n| piece(&record, n).unwrap().seed;
        assert_ne!(seed(0), seed(1), "not the same hill twice");
        assert_eq!(at(&record, Vec2::new(110.0, 55.0)), Some(0));
        assert_eq!(at(&record, Vec2::new(0.0, 0.0)), None);
        change(&mut record, index, |piece| piece.height = Fp(-5.0)).expect("lower");
        assert_eq!(name(piece(&record, index).unwrap()), "Hollow");
        remove(&mut record, other).expect("off");
        remove(&mut record, 0).expect("off");
        assert!(remove(&mut record, 0).is_err());
        assert_eq!(written(&record), before, "nothing of it is left");
    }

    /// A seeded land's shape becomes its owner's with the first change, and
    /// not by a look at it.
    #[test]
    fn a_changed_shape_is_its_owners() {
        let mut record = world();
        let mut own = hill([0.0, 0.0]);
        own.seeded = true;
        let terrain = terrain_mut(&mut record).expect("a terrain");
        terrain.shapes = vec![own.clone().into(), own.into()];
        assert_eq!(by_hand(&record).count(), 0);
        change(&mut record, 1, |piece| piece.height = Fp(9.0)).expect("higher");
        assert_eq!(by_hand(&record).next(), shapes(&record).last());
        add(&mut record, hill([50.0, 0.0])).expect("a hill");
        assert_eq!(by_hand(&record).count(), 2);
    }

    #[test]
    fn what_nobody_could_see_is_refused_and_changes_nothing() {
        let mut record = world();
        let before = written(&record);
        let line = |kind, points: &[[f32; 2]]| ShapedPiece::new(kind, points.iter().copied());
        for piece in [
            line(LandShapeKind::River, &[[0.0, 0.0]]),
            line(LandShapeKind::Ramp, &[[3.0, 3.0], [3.0, 3.0]]),
            line(LandShapeKind::Hill, &[[f32::NAN, 0.0]]),
            line(LandShapeKind::Hill, &[[0.0, 0.0]; 65]),
            line(LandShapeKind::Hill, &[]),
        ] {
            assert!(add(&mut record, piece.clone()).is_err(), "{piece:?}");
        }
        assert_eq!(written(&record), before);
        let hill = add(&mut record, hill([0.0, 0.0])).unwrap();
        for _ in 1..limits::MAX_LAND_SHAPES {
            add(&mut record, self::hill([0.0, 0.0])).unwrap();
        }
        assert!(add(&mut record, self::hill([0.0, 0.0])).is_err(), "full");
        assert!(change(&mut record, hill, |piece| piece.points.clear()).is_err());
        assert_eq!(piece(&record, hill).unwrap().points.len(), 1);
    }
}
