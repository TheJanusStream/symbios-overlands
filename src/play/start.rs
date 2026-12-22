//! Where a body stands to run a course from its start (#2013): the spot
//! just before the course's start volume, on the side away from the way the
//! course goes, facing through it - so moving straight ahead enters the
//! start and begins a run. The toolbar's "Go to the start of ..." and the
//! agent's `play start` both set the body down here, through
//! [`crate::player::PlayerMove::GoToFacing`], which bumps the relocation
//! count as every move of the body does: a run under way ends, and every
//! volume is seeded where the body lands, so the start it stands before is
//! entered only when the body goes through it.
//!
//! A game's moves (#2020) set the body down by the same measure, without
//! a relocation: back before the last gate passed of a run under way
//! ([`gate_spot`]), and onto an area's floor ([`area_spot`]).
//!
//! Pure: the zones come in as the runtime reads them, a [`PlayZone`] and
//! its node's world affine each.

use bevy::math::Affine3A;
use bevy::prelude::*;

use crate::pds::ZoneRole;

use super::PlayZone;
use super::geometry::ZoneVolume;

/// How far before a start's volume the body is set down (m), past the face
/// it goes in by: clear of the start's posts and of the volume itself for a
/// car's length, near enough to enter it at once.
pub const START_LEAD_M: f32 = 3.0;

/// The nearest its start's volume a body is set down (m), where the world's
/// edge leaves it less room than [`START_LEAD_M`] (#2018): its centre, which
/// is what enters a volume, clear of the volume.
pub const EDGE_LEAD_M: f32 = 0.5;

/// A target nearer the start's centre than this, across the ground (m),
/// names no way through it: the finish of a lap arch is the start's own
/// volume.
const SAME_SPOT_M: f32 = 0.5;

/// Where a body stands to run a course.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartSpot {
    /// Where to stand: its x and z, and as its y the floor the start
    /// stands on - its node's origin. The body is set down on what a ray
    /// down from just over this height meets
    /// ([`crate::player::deck_under`]): a deck or platform the course starts
    /// on, or else the ground - so a ring start hanging in the air, or a
    /// spot past a deck's edge, puts the body on the ground below, never in
    /// the air to fall.
    pub at: Vec3,
    /// The way through the start, level and of unit length.
    pub facing: Vec3,
}

/// The spot before the start that `world_from_node` places with `volume`,
/// on its side away from `toward` (the course's first gate, or its finish
/// for a course with no gates), facing through it toward `toward`. With no
/// target, or one standing on the start's own spot, the way through is the
/// start's own forward (its node's -Z). `None` for a node scaled to
/// nothing, which has no volume to enter.
pub fn spot_before(
    world_from_node: &Affine3A,
    volume: &ZoneVolume,
    toward: Option<Vec3>,
) -> Option<StartSpot> {
    let node_from_world = world_from_node.inverse();
    if !node_from_world.is_finite() {
        return None;
    }
    let centre = world_from_node.transform_point3(volume.centre_local());
    let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
    let facing = toward
        .map(|target| level(target - centre))
        .filter(|across| across.length() > SAME_SPOT_M)
        .unwrap_or_else(|| level(world_from_node.transform_vector3(Vec3::NEG_Z)))
        .normalize_or(Vec3::NEG_Z);
    // How far from the centre the volume ends, going back along the way
    // through: in the node's frame the volume is symmetric about its
    // centre, so the nearest face along the direction is where it ends.
    let back = node_from_world.transform_vector3(-facing);
    let half = volume.size * 0.5;
    let reach = |half: f32, along: f32| (along.abs() > 1e-6).then(|| half / along.abs());
    let out = match volume.shape {
        crate::pds::ZoneShape::Cylinder => [
            reach(half.x, Vec2::new(back.x, back.z).length()),
            reach(half.y, back.y),
        ]
        .into_iter()
        .flatten()
        .fold(f32::INFINITY, f32::min),
        _ => [
            reach(half.x, back.x),
            reach(half.y, back.y),
            reach(half.z, back.z),
        ]
        .into_iter()
        .flatten()
        .fold(f32::INFINITY, f32::min),
    };
    let out = if out.is_finite() { out } else { 0.0 };
    let spot = centre - facing * (out + START_LEAD_M);
    Some(StartSpot {
        at: Vec3::new(spot.x, world_from_node.translation.y, spot.z),
        facing,
    })
}

/// `spot`, which [`spot_before`] found before the start that
/// `world_from_node` places with `volume`, held inside a world whose ground
/// runs `half` metres out from the origin along either axis (#2018). A body
/// set down is held inside it anyway, x and z each on its own
/// ([`crate::player::deck_under`]): a spot past the edge was moved into the
/// start it was to stand before, or aside of the way through it, and going
/// ahead began no run.
///
/// Where the edge comes nearer than [`START_LEAD_M`], the spot is moved up to
/// it along the way through; nearer than [`EDGE_LEAD_M`], or with the volume
/// leaning over the spot, no body fits behind the start, and the spot is
/// taken on its other side, facing back through it: going ahead begins the
/// run there too, and the runner turns round for the first gate. A start
/// with no room on either side keeps `spot`.
fn kept_inside(
    world_from_node: &Affine3A,
    volume: &ZoneVolume,
    spot: StartSpot,
    half: f32,
) -> StartSpot {
    let centre = world_from_node.transform_point3(volume.centre_local());
    let full = centre.xz().distance(spot.at.xz());
    let least = full - START_LEAD_M + EDGE_LEAD_M;
    // How far from the centre along `way` the spot goes: as near `full` as
    // the world holds it, if that is no nearer than `least`.
    let spot_along = |way: Vec2| {
        let (enters, leaves) = inside_along(centre.xz(), way, half)?;
        let far = full.min(leaves);
        if far < least.max(enters) {
            return None;
        }
        let xz = centre.xz() + way * far;
        let at = Vec3::new(xz.x, spot.at.y, xz.y);
        // `least` is measured at the volume's centre; a tall one that leans
        // reaches further out at the height of a body's middle.
        let leans_over = |up: f32| volume.contains(world_from_node, at + Vec3::Y * up);
        (![0.0, 1.0, 2.0].into_iter().any(leans_over)).then_some(at)
    };
    let ahead = spot.facing.xz();
    if let Some(at) = spot_along(-ahead) {
        StartSpot { at, ..spot }
    } else if let Some(at) = spot_along(ahead) {
        StartSpot {
            at,
            facing: -spot.facing,
        }
    } else {
        spot
    }
}

/// From how far to how far along `way` (unit) from `from` a point is inside
/// the square that runs `half` out from the origin along either axis, or
/// `None` where it never is.
fn inside_along(from: Vec2, way: Vec2, half: f32) -> Option<(f32, f32)> {
    let mut span = (0.0_f32, f32::INFINITY);
    for axis in 0..2 {
        let (at, step) = (from[axis], way[axis]);
        if step.abs() < 1e-6 {
            if at.abs() > half {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half - at) / step, (half - at) / step);
        span = (span.0.max(a.min(b)), span.1.min(a.max(b)));
    }
    (span.0 <= span.1).then_some(span)
}

/// Whether a finish of `course` stands among `zones`: with its start, what
/// the run machine needs to run it at all
/// ([`CourseShape::runnable`](super::run::CourseShape::runnable)). A course
/// with no finish is never offered as a place to start from: entering its
/// start begins nothing.
pub fn has_finish<'a>(
    course: &str,
    zones: impl IntoIterator<Item = (&'a PlayZone, Affine3A)>,
) -> bool {
    zones
        .into_iter()
        .any(|(zone, _)| zone.course == course && zone.role == ZoneRole::Finish)
}

/// The game hiding every start of `course` (#2021), among `zones` (each
/// with the item that places it, where an item does): `Some` when the
/// course has a start and a game's rules hide each one - the first start's
/// game - so neither the toolbar's "Go to the start of" nor the agent's
/// `play start` offers it. Every other start is run from among the zones
/// no game hides, as a rule's move back to a gate is
/// (`rules::Ground::gate_spot`).
pub fn starts_hidden_by<'a>(
    course: &str,
    zones: impl IntoIterator<Item = (&'a PlayZone, Option<&'a str>)>,
    hidden: &'a super::rules::HiddenPieces,
) -> Option<&'a str> {
    let mut by = None;
    for (zone, item) in zones {
        if zone.course != course || zone.role != ZoneRole::Start {
            continue;
        }
        // A start standing ends it: the course is gone to from there.
        let game = item.and_then(|item| hidden.hidden_by(item))?;
        by.get_or_insert(game);
    }
    by
}

/// The spot to run `course` from, among `zones` (each with its node's
/// world affine): before its start - the one nearest `near` (the body)
/// where it has several - facing its first gate, the lowest order, nearest
/// that start where several share it, or its finish nearest that start for
/// a course with no gates. `None` when no start of the course stands.
///
/// `edge` is how far out the world's ground runs
/// ([`walkable_half_extent`](crate::terrain::FinishedHeightMap::walkable_half_extent)),
/// where the body is to begin a run from the spot: the spot is held inside it
/// on whichever side of the start has room (`kept_inside`, #2018). `None`
/// for a rule's move back with the run going on, which is to face the first
/// gate, whether it lands in the start or not, and before there is a ground.
pub fn course_start<'a>(
    course: &str,
    zones: impl IntoIterator<Item = (&'a PlayZone, Affine3A)>,
    near: Option<Vec3>,
    edge: Option<f32>,
) -> Option<StartSpot> {
    let ours: Vec<(&PlayZone, Affine3A)> = zones
        .into_iter()
        .filter(|(zone, _)| zone.course == course)
        .collect();
    let of_role = |role: ZoneRole| ours.iter().filter(move |(zone, _)| zone.role == role);
    let start = match near {
        Some(near) => nearest(of_role(ZoneRole::Start), near),
        None => of_role(ZoneRole::Start).next(),
    }?;
    let from = centre_of(start);
    let first_gate = of_role(ZoneRole::Gate).map(|(zone, _)| zone.order).min();
    let toward = match first_gate {
        Some(order) => nearest(
            of_role(ZoneRole::Gate).filter(|(zone, _)| zone.order == order),
            from,
        ),
        None => nearest(of_role(ZoneRole::Finish), from),
    };
    let (zone, world) = start;
    let spot = spot_before(world, &zone.volume, toward.map(centre_of))?;
    Some(match edge {
        Some(half) => kept_inside(world, &zone.volume, spot, half),
        None => spot,
    })
}

/// The spot to go back to the gate of `course` of order `order` from
/// (#2020): just before it - the one nearest `near` (the body) where
/// several share the order - on its side away from the next gate (the
/// smallest order past it, nearest this gate) or, past the last gate, the
/// course's finish nearest it, facing through it, as [`course_start`]
/// faces through a start. `None` when no gate of that order stands.
pub fn gate_spot<'a>(
    course: &str,
    order: u32,
    zones: impl IntoIterator<Item = (&'a PlayZone, Affine3A)>,
    near: Option<Vec3>,
) -> Option<StartSpot> {
    let ours: Vec<(&PlayZone, Affine3A)> = zones
        .into_iter()
        .filter(|(zone, _)| zone.course == course)
        .collect();
    let gates_of = |order: u32| {
        ours.iter()
            .filter(move |(zone, _)| zone.role == ZoneRole::Gate && zone.order == order)
    };
    let gate = match near {
        Some(near) => nearest(gates_of(order), near),
        None => gates_of(order).next(),
    }?;
    let from = centre_of(gate);
    let next = ours
        .iter()
        .filter(|(zone, _)| zone.role == ZoneRole::Gate && zone.order > order)
        .map(|(zone, _)| zone.order)
        .min();
    let toward = match next {
        Some(next) => nearest(gates_of(next), from),
        None => nearest(
            ours.iter()
                .filter(|(zone, _)| zone.role == ZoneRole::Finish),
            from,
        ),
    };
    spot_before(&gate.1, &gate.0.volume, toward.map(centre_of))
}

/// Where a game's move sets a body down in an area (#2020): on its floor -
/// its node's origin, which the volume stands on - under the volume's
/// centre, facing the area's own forward (its node's -Z), level, as a start
/// with nothing beyond it is faced. `None` for a node scaled to nothing.
pub fn area_spot(world_from_node: &Affine3A, volume: &ZoneVolume) -> Option<StartSpot> {
    if !world_from_node.inverse().is_finite() {
        return None;
    }
    let centre = world_from_node.transform_point3(volume.centre_local());
    let forward = world_from_node.transform_vector3(Vec3::NEG_Z);
    Some(StartSpot {
        at: Vec3::new(centre.x, world_from_node.translation.y, centre.z),
        facing: Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::NEG_Z),
    })
}

/// The centre of a zone's volume in the world.
fn centre_of((zone, world): &(&PlayZone, Affine3A)) -> Vec3 {
    world.transform_point3(zone.volume.centre_local())
}

/// The zone among `zones` whose centre is nearest `to`.
fn nearest<'z, 'a>(
    zones: impl Iterator<Item = &'z (&'a PlayZone, Affine3A)>,
    to: Vec3,
) -> Option<&'z (&'a PlayZone, Affine3A)> {
    zones.min_by(|a, b| {
        centre_of(a)
            .distance_squared(to)
            .total_cmp(&centre_of(b).distance_squared(to))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::{ZoneShape, ZoneVehicles};

    fn zone(role: ZoneRole, order: u32, size: Vec3) -> PlayZone {
        PlayZone {
            course: "loop".into(),
            role,
            order,
            vehicles: ZoneVehicles::Any,
            volume: ZoneVolume {
                shape: ZoneShape::Box,
                size,
            },
        }
    }

    const ARCH: Vec3 = Vec3::new(6.0, 4.0, 2.0);

    fn at(x: f32, y: f32, z: f32) -> Affine3A {
        Affine3A::from_translation(Vec3::new(x, y, z))
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        a.abs_diff_eq(b, 1e-4)
    }

    /// The spot is on the far side of the start from the first gate, its
    /// face plus the lead away, on the start's floor, facing the gate.
    #[test]
    fn the_spot_is_before_the_start_facing_the_first_gate() {
        let start = zone(ZoneRole::Start, 0, ARCH);
        let gate = zone(ZoneRole::Gate, 1, ARCH);
        let finish = zone(ZoneRole::Finish, 0, ARCH);
        let zones = [
            (&finish, at(0.0, 0.0, 40.0)),
            (&gate, at(0.0, 2.0, 20.0)),
            (&start, at(0.0, 5.0, 0.0)),
        ];
        let spot = course_start("loop", zones, None, None).expect("a start stands");
        assert!(close(spot.facing, Vec3::Z), "{spot:?}");
        // The box is 2 m deep: its near face 1 m back, then the lead.
        assert!(
            close(spot.at, Vec3::new(0.0, 5.0, -(1.0 + START_LEAD_M))),
            "{spot:?}"
        );
        assert_eq!(course_start("elsewhere", zones, None, None), None);
    }

    /// A course runs only with a finish standing (critic, #2013): one with
    /// none is never offered as a place to start from.
    #[test]
    fn only_a_course_with_a_finish_is_one_to_start() {
        let start = zone(ZoneRole::Start, 0, ARCH);
        let gate = zone(ZoneRole::Gate, 1, ARCH);
        let finish = zone(ZoneRole::Finish, 0, ARCH);
        let open = [(&start, at(0.0, 0.0, 0.0)), (&gate, at(0.0, 0.0, 20.0))];
        assert!(!has_finish("loop", open));
        let closed = [
            (&start, at(0.0, 0.0, 0.0)),
            (&gate, at(0.0, 0.0, 20.0)),
            (&finish, at(0.0, 0.0, 40.0)),
        ];
        assert!(has_finish("loop", closed));
        assert!(!has_finish("elsewhere", closed));
    }

    /// A start turned to the course: the way out of its volume is measured
    /// on its own axes, so a 6 m wide arch passed along its width is left by
    /// its 3 m half width; a cylinder by its radius.
    #[test]
    fn the_volume_is_left_along_its_own_axes() {
        let turned = Affine3A::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let volume = ZoneVolume {
            shape: ZoneShape::Box,
            size: ARCH,
        };
        // Turned a quarter, the arch's width runs along world Z.
        let spot =
            spot_before(&turned, &volume, Some(Vec3::new(0.0, 0.0, 30.0))).expect("a volume");
        assert!(
            close(spot.at, Vec3::new(0.0, 0.0, -(3.0 + START_LEAD_M))),
            "{spot:?}"
        );
        let hoop = ZoneVolume {
            shape: ZoneShape::Cylinder,
            size: Vec3::new(8.0, 3.0, 8.0),
        };
        let spot = spot_before(&Affine3A::IDENTITY, &hoop, Some(Vec3::new(30.0, 0.0, 0.0)))
            .expect("a volume");
        assert!(close(spot.facing, Vec3::X), "{spot:?}");
        assert!(
            close(spot.at, Vec3::new(-(4.0 + START_LEAD_M), 0.0, 0.0)),
            "{spot:?}"
        );
    }

    /// A course with no gates faces its finish; a lap arch, whose finish is
    /// the start's own volume, faces the start's own forward; several starts
    /// give the one nearest the body.
    #[test]
    fn no_gates_faces_the_finish_and_a_lap_arch_its_own_forward() {
        let start = zone(ZoneRole::Start, 0, ARCH);
        let finish = zone(ZoneRole::Finish, 0, ARCH);
        let spot = course_start(
            "loop",
            [(&start, at(0.0, 0.0, 0.0)), (&finish, at(-30.0, 0.0, 0.0))],
            None,
            None,
        )
        .expect("a start");
        assert!(close(spot.facing, Vec3::NEG_X), "{spot:?}");

        let spot = course_start(
            "loop",
            [(&finish, at(5.0, 0.0, 5.0)), (&start, at(5.0, 0.0, 5.0))],
            None,
            None,
        )
        .expect("a start");
        assert!(close(spot.facing, Vec3::NEG_Z), "its own forward: {spot:?}");
        assert!(
            close(spot.at, Vec3::new(5.0, 0.0, 5.0 + 1.0 + START_LEAD_M)),
            "{spot:?}"
        );

        let gate = zone(ZoneRole::Gate, 3, ARCH);
        let spot = course_start(
            "loop",
            [
                (&start, at(0.0, 0.0, 0.0)),
                (&start, at(100.0, 0.0, 0.0)),
                (&gate, at(100.0, 0.0, 30.0)),
            ],
            Some(Vec3::new(90.0, 0.0, 0.0)),
            None,
        )
        .expect("a start");
        assert!(close(spot.facing, Vec3::Z), "{spot:?}");
        assert!(
            (spot.at.x - 100.0).abs() < 1e-4,
            "the nearer start: {spot:?}"
        );
    }

    /// #2018: near the world's edge the spot is moved up to the edge along
    /// the way through the start, and with no room behind the start it is
    /// taken on its other side - outside the volume and inside the world each
    /// time, and with the start straight ahead.
    #[test]
    fn near_the_worlds_edge_the_spot_keeps_the_start_ahead() {
        const HALF: f32 = 100.0;
        let start = zone(ZoneRole::Start, 0, ARCH);
        let gate = zone(ZoneRole::Gate, 1, ARCH);
        let from = |start_at: Affine3A, gate_at: Vec3| {
            let gate_at = Affine3A::from_translation(gate_at);
            let zones = [(&start, start_at), (&gate, gate_at)];
            let spot = course_start("loop", zones, None, Some(HALF)).expect("a start stands");
            assert!(
                spot.at.x.abs() <= HALF + 1e-3 && spot.at.z.abs() <= HALF + 1e-3,
                "in the world: {spot:?}"
            );
            // Asked at the volume's own height, as a body on its floor is.
            let feet = spot.at + Vec3::Y;
            assert!(!start.volume.contains(&start_at, feet), "outside: {spot:?}");
            let (entry, _) = start
                .volume
                .test(&start_at, feet, feet + spot.facing * 10.0)
                .expect("a volume");
            assert!(entry.is_some(), "going ahead enters it: {spot:?}");
            spot
        };

        // Room for the whole lead: as with no edge at all.
        let spot = from(at(0.0, 0.0, -90.0), Vec3::ZERO);
        assert!(close(spot.at, Vec3::new(0.0, 0.0, -94.0)), "{spot:?}");
        // Two metres to the edge: at the edge, a metre off the volume.
        let spot = from(at(0.0, 0.0, -98.0), Vec3::ZERO);
        assert!(close(spot.at, Vec3::new(0.0, 0.0, -100.0)), "{spot:?}");
        assert!(close(spot.facing, Vec3::Z), "{spot:?}");
        // The volume's face on the edge: from the other side.
        let spot = from(at(0.0, 0.0, -99.0), Vec3::ZERO);
        assert!(close(spot.at, Vec3::new(0.0, 0.0, -95.0)), "{spot:?}");
        assert!(close(spot.facing, Vec3::NEG_Z), "{spot:?}");
        // Tall, and leaning in from the edge: there is room behind it at its
        // centre's height, but not at its foot, where the body stands.
        let leaning = Affine3A::from_rotation_translation(
            Quat::from_rotation_x(15f32.to_radians()),
            Vec3::new(0.0, 0.0, -99.4),
        );
        let tall = zone(ZoneRole::Start, 0, Vec3::new(6.0, 8.0, 2.0));
        let zones = [(&tall, leaning), (&gate, at(0.0, 0.0, 0.0))];
        let spot = course_start("loop", zones, None, Some(HALF)).expect("a start stands");
        let body = spot.at + Vec3::Y;
        assert!(!tall.volume.contains(&leaning, body), "{spot:?}");
        assert!(close(spot.facing, Vec3::NEG_Z), "{spot:?}");
        // Askew at the edge, the spot stays on the way through: x held to
        // the edge alone would leave it beside the start.
        let turned = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(-std::f32::consts::FRAC_PI_4),
            Vec3::new(98.0, 0.0, 0.0),
        );
        let spot = from(turned, Vec3::new(48.0, 0.0, 50.0));
        assert!(close(spot.at, Vec3::new(100.0, 0.0, -2.0)), "{spot:?}");
    }

    /// Out along a line from a point in the world, and where it never is.
    #[test]
    fn a_line_is_inside_the_world_from_edge_to_edge() {
        assert_eq!(inside_along(Vec2::ZERO, Vec2::X, 10.0), Some((0.0, 10.0)));
        assert_eq!(
            inside_along(Vec2::new(-12.0, 0.0), Vec2::X, 10.0),
            Some((2.0, 22.0))
        );
        assert_eq!(inside_along(Vec2::new(0.0, 12.0), Vec2::X, 10.0), None);
        assert_eq!(inside_along(Vec2::new(12.0, 0.0), Vec2::X, 10.0), None);
    }

    /// #2020: back to a gate is before it, away from the next gate (the
    /// gap skipped), facing through it; past the last gate, toward the
    /// finish. An area is stood in on its floor, facing its forward.
    #[test]
    fn a_gate_is_stood_before_facing_the_next_and_an_area_on_its_floor() {
        let start = zone(ZoneRole::Start, 0, ARCH);
        let first = zone(ZoneRole::Gate, 1, ARCH);
        let third = zone(ZoneRole::Gate, 5, ARCH);
        let finish = zone(ZoneRole::Finish, 0, ARCH);
        let zones = [
            (&start, at(0.0, 0.0, 0.0)),
            (&first, at(0.0, 2.0, 20.0)),
            (&third, at(20.0, 0.0, 20.0)),
            (&finish, at(20.0, 0.0, 0.0)),
        ];
        let spot = gate_spot("loop", 1, zones, None).expect("gate 1 stands");
        assert!(close(spot.facing, Vec3::X), "toward gate 5: {spot:?}");
        // The box's 6 m width runs along x: its near side 3 m back.
        assert!(
            close(spot.at, Vec3::new(-(3.0 + START_LEAD_M), 2.0, 20.0)),
            "{spot:?}"
        );
        let spot = gate_spot("loop", 5, zones, None).expect("gate 5 stands");
        assert!(
            close(spot.facing, Vec3::NEG_Z),
            "toward the finish: {spot:?}"
        );
        assert_eq!(
            gate_spot("loop", 2, zones, None),
            None,
            "no gate of order 2"
        );

        let turned = Affine3A::from_rotation_translation(
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            Vec3::new(4.0, 1.5, -2.0),
        );
        let plate = ZoneVolume {
            shape: crate::pds::ZoneShape::Box,
            size: Vec3::new(2.0, 1.0, 2.0),
        };
        let spot = area_spot(&turned, &plate).expect("a volume");
        assert!(close(spot.at, Vec3::new(4.0, 1.5, -2.0)), "{spot:?}");
        assert!(close(spot.facing, Vec3::NEG_X), "its forward: {spot:?}");
        assert_eq!(area_spot(&Affine3A::from_scale(Vec3::ZERO), &plate), None);
    }

    /// A node scaled to nothing has no volume to stand before.
    #[test]
    fn a_node_scaled_to_nothing_has_no_spot() {
        let flat = Affine3A::from_scale(Vec3::ZERO);
        let volume = ZoneVolume {
            shape: ZoneShape::Box,
            size: ARCH,
        };
        assert_eq!(spot_before(&flat, &volume, None), None);
    }

    /// #2021: a course is offered from its starts no game hides; with every
    /// start hidden, the game hiding the first is named.
    #[test]
    fn a_course_whose_every_start_is_hidden_names_the_game() {
        use crate::play::rules::HiddenPieces;
        let start = zone(ZoneRole::Start, 0, ARCH);
        let gate = zone(ZoneRole::Gate, 1, ARCH);
        let zones = [
            (&start, Some("start_a")),
            (&start, Some("start_b")),
            (&gate, Some("gate")),
        ];
        let none = HiddenPieces::default();
        assert_eq!(starts_hidden_by("loop", zones, &none), None);
        let one = HiddenPieces::of(&[("start_a", "Tower")]);
        assert_eq!(
            starts_hidden_by("loop", zones, &one),
            None,
            "b still stands"
        );
        let both = HiddenPieces::of(&[("start_a", "Tower"), ("start_b", "Garden")]);
        assert_eq!(starts_hidden_by("loop", zones, &both), Some("Tower"));
        assert_eq!(
            starts_hidden_by("other", zones, &both),
            None,
            "a course with no start is no hidden one"
        );
        // A start no item places (a copy) is never hidden.
        let copies = [(&start, None)];
        assert_eq!(starts_hidden_by("loop", copies, &both), None);
    }
}
