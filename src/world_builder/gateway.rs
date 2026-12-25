//! Gateway entity spawning (#747). The gateway is the walk-in zone of a
//! themed gate structure: a sensor volume carrying [`GatewayMarker`],
//! rendered as a faint emissive veil so even an unthemed zone reads as
//! interactive. The surrounding structure comes from the catalogue
//! entry's sibling prims, not from this node - and the destination list
//! is resolved at interaction time (the room owner's mutual follows),
//! so the entity carries no target of its own.
//!
//! What counts as walking into one is told here too (#2074), apart from the
//! pane that is drawn: [`GatewayMarker::seen_from`] says where a body is from
//! the gateway, [`AtGateway`] whether it is on its way in, and [`HeldAt`]
//! stops a walk at the pane.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::pds::Fp3;

use super::compile::SpawnCtx;
use super::{GatewayMarker, RoomEntity};

pub(super) fn spawn_gateway_entity(
    ctx: &mut SpawnCtx<'_, '_, '_, '_, '_>,
    size: &Fp3,
    transform: Transform,
) -> Entity {
    let [sx, sy, sz] = size.0;

    // A quiet cousin of the portal cube: translucent enough to walk into
    // without obscuring the themed frame around it, emissive enough to
    // read as "active" under any sky.
    let veil_mat = ctx.std_materials.add(StandardMaterial {
        base_color: Color::srgba(0.75, 0.9, 1.0, 0.12),
        alpha_mode: AlphaMode::Blend,
        emissive: LinearRgba::rgb(0.35, 0.6, 0.9),
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    ctx.commands
        .spawn((
            Mesh3d(ctx.meshes.add(Cuboid::new(sx, sy, sz))),
            MeshMaterial3d(veil_mat),
            transform,
            Collider::cuboid(sx, sy, sz),
            Sensor,
            GatewayMarker {
                size: Vec3::new(sx, sy, sz),
            },
            RoomEntity,
            super::PlacementUnit(ctx.placement_index),
        ))
        .id()
}

/// How far out in front of a gateway's pane walking toward it opens the
/// window (m, #2074). Inside the 4.5 m at which a visitor lands facing their
/// destination's own gateway, so that arriving never opens it.
pub const GATEWAY_REACH_M: f32 = 2.5;

/// How far away a person has to go before a window they closed may open again,
/// and before one left open closes by itself (m).
pub const GATEWAY_LEAVE_M: f32 = 5.0;

/// How far above or below the pane a body still counts as standing at it (m):
/// a pane that starts on a threshold, or a floor a little under the gate.
const GATEWAY_LEVEL_M: f32 = 1.0;

/// Slower than this over the ground a body is not on its way anywhere (m/s).
const GOING_M_S: f32 = 0.3;

/// Where a body is, seen from a gateway: in metres along the gateway's own
/// axes, however it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtGateway {
    /// Out in front of the pane's middle; negative behind it.
    pub ahead: f32,
    /// To the side of the pane's middle, signed.
    pub aside: f32,
    /// Whether the body is at the pane's height.
    pub level: bool,
    /// Level, a unit: straight out of the front.
    pub front: Vec3,
    /// Level, a unit: along the pane, toward positive [`Self::aside`].
    along: Vec3,
    /// Half the pane's width and half its thickness.
    half: Vec2,
}

impl GatewayMarker {
    /// Where `at` is, seen from the gateway drawn at `gate`. A catalogue
    /// gateway's front, like every catalogue item's, is its -Z.
    pub fn seen_from(&self, gate: &GlobalTransform, at: Vec3) -> AtGateway {
        let (scale, rotation, middle) = gate.to_scale_rotation_translation();
        let half = self.size * scale.abs() * 0.5;
        let level = |v: Vec3, or: Vec3| v.with_y(0.0).try_normalize().unwrap_or(or);
        let front = level(rotation * Vec3::NEG_Z, Vec3::NEG_Z);
        let along = Vec3::Y.cross(front);
        let to = at - middle;
        AtGateway {
            ahead: to.dot(front),
            aside: to.dot(along),
            level: to.y.abs() <= half.y + GATEWAY_LEVEL_M,
            front,
            along,
            half: Vec2::new(half.x, half.z),
        }
    }
}

impl AtGateway {
    /// Whether the body stands in front of the pane, close enough that a step
    /// toward it opens the window.
    pub fn in_front(&self) -> bool {
        self.level
            && (0.0..=self.half.y + GATEWAY_REACH_M).contains(&self.ahead)
            && self.aside.abs() <= self.half.x + 0.3
    }

    /// Whether a body going at `velocity` is on its way through the pane from
    /// the front: near enough, and headed for the opening itself. Passing by,
    /// coming out from behind and standing about in front of it are not.
    pub fn walking_in(&self, velocity: Vec3) -> bool {
        let toward = -velocity.dot(self.front);
        if !self.level
            || toward < GOING_M_S
            || !(0.0..=self.half.y + GATEWAY_REACH_M).contains(&self.ahead)
        {
            return false;
        }
        let meets = self.aside + velocity.dot(self.along) * self.ahead / toward;
        meets.abs() <= self.half.x
    }

    /// Whether the body pushes `way` (level, a unit) at the gateway from the
    /// front and something of it is in between: where the ground falls away
    /// before a gate, its base stands higher than a step, and whoever comes at
    /// it at a slant is stopped there with no speed left to go by. Within 60
    /// degrees of straight on, so that pushing along it is not meant.
    pub fn pushed_at(&self, way: Vec3) -> bool {
        self.in_front() && -way.dot(self.front) >= 0.5
    }

    /// Whether the window opens to a body going at `velocity`, and pushing
    /// `pushes` where it does not get on (`player::footing`).
    pub fn opens_to(&self, velocity: Vec3, pushes: Option<Vec3>) -> bool {
        self.walking_in(velocity) || pushes.is_some_and(|way| self.pushed_at(way))
    }

    /// How far the body is from the pane, over the ground (m); infinite for
    /// one well above or below it.
    pub fn distance(&self) -> f32 {
        if !self.level {
            return f32::INFINITY;
        }
        Vec2::new(
            (self.aside.abs() - self.half.x).max(0.0),
            (self.ahead.abs() - self.half.y).max(0.0),
        )
        .length()
    }

    /// Whether the body has not yet gone far enough for a closed window to
    /// open again.
    pub fn still_near(&self) -> bool {
        self.distance() <= GATEWAY_LEAVE_M
    }
}

/// The pane a body is held at while the gateway's window is open (#2074), or
/// nothing. Written by the window's own watcher (`ui::gateway`), read by the
/// walk (`player::humanoid`): a held key takes a body up to the pane and not
/// through it, while every other way stays open.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldAtGateway(pub Option<HeldAt>);

/// One gateway, as the walk needs it: see [`HeldAtGateway`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldAt {
    pub gateway: GatewayMarker,
    pub at: GlobalTransform,
}

/// How far in front of the pane a held body comes to stand (m), measured from
/// its skin.
const STANDS_OFF_M: f32 = 0.1;

/// How hard a held body slows on its way to the pane (m/s²): half of what the
/// walk itself can, so that it follows.
const SLOWS_M_S2: f32 = 6.0;

impl HeldAt {
    /// `desired` (level, m/s) without what would take a body of `radius` at
    /// `at` through the pane: slowed in time to come to rest in front of it,
    /// on whichever side the body is.
    pub fn hold(&self, at: Vec3, radius: f32, desired: Vec3) -> Vec3 {
        let seen = self.gateway.seen_from(&self.at, at);
        if !seen.level || seen.aside.abs() > seen.half.x + radius {
            return desired;
        }
        let out = seen.front * if seen.ahead < 0.0 { -1.0 } else { 1.0 };
        let toward = -desired.dot(out);
        let room = (seen.ahead.abs() - seen.half.y - radius - STANDS_OFF_M).max(0.0);
        let most = (2.0 * SLOWS_M_S2 * room).sqrt();
        if toward <= most {
            return desired;
        }
        desired + out * (toward - most)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pane 2 m wide, 3 m high and 0.2 m thick, its foot on the ground,
    /// turned so that its front looks along +X.
    fn gate() -> (GatewayMarker, GlobalTransform) {
        (
            GatewayMarker {
                size: Vec3::new(2.0, 3.0, 0.2),
            },
            Transform::from_xyz(10.0, 1.5, 5.0)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                .into(),
        )
    }

    fn seen(ahead: f32, aside: f32, up: f32) -> AtGateway {
        let (gate, at) = gate();
        // The front looks along +X here, and the pane runs along Z.
        gate.seen_from(&at, Vec3::new(10.0 + ahead, 0.9 + up, 5.0 - aside))
    }

    const IN: Vec3 = Vec3::new(-1.4, 0.0, 0.0);

    /// #2074: a few metres out in front, on the way in, opens it; the landing
    /// a visitor arrives at does not.
    #[test]
    fn walking_at_the_front_of_a_gateway_counts_from_a_few_metres_out() {
        assert!((seen(2.0, 0.4, 0.0).ahead - 2.0).abs() < 1e-4);
        assert!((seen(2.0, 0.4, 0.0).aside - 0.4).abs() < 1e-4);
        assert!(seen(2.4, 0.0, 0.0).walking_in(IN));
        assert!(seen(1.0, 0.8, 0.0).walking_in(IN));
        assert!(!seen(4.5, 0.0, 0.0).walking_in(IN), "the landing");
        assert!(seen(1.0, 0.0, 0.9).walking_in(IN), "a threshold under it");
        assert!(!seen(1.0, 0.0, 6.0).walking_in(IN), "overhead");
    }

    /// And nothing else does: standing in front of it, walking away, across,
    /// past its side, or anywhere behind it.
    #[test]
    fn passing_a_gateway_does_not_count() {
        let front = seen(1.5, 0.0, 0.0);
        assert!(front.in_front());
        assert!(!front.walking_in(Vec3::ZERO), "standing");
        assert!(!front.walking_in(-IN), "walking away");
        assert!(!front.walking_in(Vec3::new(0.0, 0.0, 1.4)), "across");
        assert!(!seen(1.5, 1.6, 0.0).walking_in(IN), "past its side");
        for way in [IN, -IN] {
            assert!(!seen(-1.5, 0.0, 0.0).walking_in(way), "behind it");
        }
        // Slantwise it goes by where the way meets the pane.
        let slant = Vec3::new(-1.0, 0.0, 1.0);
        let met = seen(1.5, 1.5, 0.0).walking_in(slant);
        let missed = seen(1.5, -1.5, 0.0).walking_in(slant);
        assert!(met != missed, "one of the two is headed for the opening");
    }

    /// Stopped by the gateway's own base, somebody who keeps pushing at it from
    /// the front means it; along it, away from it, from its side and from
    /// behind they do not.
    #[test]
    fn pushing_at_the_front_of_a_gateway_counts() {
        let front = seen(1.5, 0.9, 0.0);
        let toward = IN.normalize();
        let slant = |side: f32| Vec3::new(-1.0, 0.0, side).normalize();
        assert!(!front.opens_to(Vec3::ZERO, None), "standing");
        for way in [toward, slant(1.0), slant(-1.0)] {
            assert!(front.opens_to(Vec3::ZERO, Some(way)), "{way}");
        }
        for way in [-toward, Vec3::Z, slant(4.0)] {
            assert!(!front.opens_to(Vec3::ZERO, Some(way)), "{way}");
        }
        assert!(!seen(1.5, 1.6, 0.0).pushed_at(toward), "past its side");
        assert!(!seen(-1.5, 0.0, 0.0).pushed_at(-toward), "behind it");
        assert!(!seen(4.5, 0.0, 0.0).pushed_at(toward), "the landing");
    }

    #[test]
    fn a_person_has_to_go_several_metres_before_it_opens_again() {
        assert!(seen(4.9, 0.0, 0.0).still_near());
        assert!(!seen(5.3, 0.0, 0.0).still_near());
        assert!(seen(-4.0, 0.0, 0.0).still_near());
        assert!(!seen(4.0, 5.5, 0.0).still_near());
    }

    /// The window open, a body comes to the pane and no further, from either
    /// side, and is free to turn round, step aside and pass beside it.
    #[test]
    fn an_open_window_holds_a_body_at_the_pane_and_nowhere_else() {
        let (gateway, at) = gate();
        let held = HeldAt { gateway, at };
        let hold = |ahead: f32, aside: f32, way: Vec3| {
            held.hold(Vec3::new(10.0 + ahead, 0.9, 5.0 - aside), 0.28, way)
        };
        assert_eq!(hold(2.0, 0.0, IN), IN, "still on its way");
        assert!(hold(0.48, 0.0, IN).length() < 1e-3, "at the pane");
        assert!(hold(-0.48, 0.0, -IN).length() < 1e-3, "at its back");
        assert_eq!(hold(0.48, 0.0, -IN), -IN, "back");
        let aside = Vec3::new(0.0, 0.0, 1.4);
        assert!((hold(0.48, 0.0, aside) - aside).length() < 1e-5);
        assert_eq!(hold(0.48, 1.6, IN), IN, "past its side");
        let slant = hold(0.48, 0.0, IN + aside);
        assert!((slant - aside).length() < 1e-3, "along it: {slant}");
    }
}
