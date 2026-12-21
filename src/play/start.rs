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
pub fn course_start<'a>(
    course: &str,
    zones: impl IntoIterator<Item = (&'a PlayZone, Affine3A)>,
    near: Option<Vec3>,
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
    spot_before(&start.1, &start.0.volume, toward.map(centre_of))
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
        let spot = course_start("loop", zones, None).expect("a start stands");
        assert!(close(spot.facing, Vec3::Z), "{spot:?}");
        // The box is 2 m deep: its near face 1 m back, then the lead.
        assert!(
            close(spot.at, Vec3::new(0.0, 5.0, -(1.0 + START_LEAD_M))),
            "{spot:?}"
        );
        assert_eq!(course_start("elsewhere", zones, None), None);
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
        )
        .expect("a start");
        assert!(close(spot.facing, Vec3::NEG_X), "{spot:?}");

        let spot = course_start(
            "loop",
            [(&finish, at(5.0, 0.0, 5.0)), (&start, at(5.0, 0.0, 5.0))],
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
        )
        .expect("a start");
        assert!(close(spot.facing, Vec3::Z), "{spot:?}");
        assert!(
            (spot.at.x - 100.0).abs() < 1e-4,
            "the nearer start: {spot:?}"
        );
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
