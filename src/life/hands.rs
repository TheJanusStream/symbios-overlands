//! What a visitor's arms do in a deed (#2173): a hand that strokes an animal's head, and
//! one that throws grain. Laid over the pose the body is driven to, as somebody's
//! sitting is ([`super::seats`]), on every machine for every visitor who does something.

use bevy::prelude::*;
use bevy_symbios_avatar::{AvatarBody, AvatarPose, Drive};
use symbios_avatar::Rig;
use symbios_avatar::anim::{Clip, Key, Pose, Target, Track, two_bone};
use symbios_avatar::plan::{Limb, Zone};

use super::Dweller;
use super::deeds::{Deed, Deeds, REACHES_OUT, STROKES, has_hands};
use super::seats::Seated;
use crate::player::rigged::RiggedRoot;

/// How long a throw takes, its hand back at the side (s).
const THROWS: f32 = 1.25;

/// How far up and down an animal's neck the hand goes, and how often (m).
const ALONG: f32 = 0.11;
const TIMES: usize = 3;

/// Lays the arms of everybody who is at a deed.
#[allow(clippy::type_complexity)]
pub(super) fn lay_hands(
    deeds: Res<Deeds>,
    chassis: Query<&GlobalTransform, Without<RiggedRoot>>,
    dwellers: Query<&Dweller>,
    mut bodies: Query<
        (
            &ChildOf,
            &Transform,
            &AvatarBody,
            &Drive,
            Option<&Seated>,
            &mut AvatarPose,
        ),
        With<RiggedRoot>,
    >,
) {
    if deeds.is_quiet() {
        return;
    }
    for (child_of, hung, body, drive, seated, mut pose) in &mut bodies {
        let rig = &body.avatar.rig;
        let Some(made) = deeds.of_hands(child_of.parent()) else {
            continue;
        };
        // An editor's hold writes no pose: laid on it, a stroke would add up.
        if !has_hands(body, drive, seated) {
            continue;
        }
        let Ok(at) = chassis.get(child_of.parent()) else {
            continue;
        };
        let scale = hung.scale.y.max(0.05);
        let feet = at.transform_point(hung.translation);
        // From the world into the space the body is posed in, its front along +Z.
        let round = Quat::from_rotation_y(-drive.facing);
        let own = |point: Vec3| round * (point - feet) / scale;
        match made.deed {
            Deed::Stroke if made.age < STROKES => {
                let to = made.to.and_then(|to| dwellers.get(to).ok());
                let neck = to.map_or(made.at + Vec3::Y * 0.6, neck_of);
                stroke(rig, &mut pose.0, own(neck), made.age / STROKES);
            }
            Deed::Feed if made.age < THROWS => {
                throw(rig, &mut pose.0, own(made.at), made.age / THROWS);
            }
            _ => {}
        }
    }
}

/// About where the top of an animal's neck is, which is where it is stroked; a horse's
/// cheek, for its neck is out of reach behind its head.
fn neck_of(dweller: &Dweller) -> Vec3 {
    let facing = dweller.mover.as_ref().map_or(0.0, |mover| mover.facing);
    let ahead = Vec3::new(facing.sin(), 0.0, facing.cos());
    let tall = dweller.tall;
    let large = ((tall - 0.8) / 0.6).clamp(0.0, 1.0);
    let (far, high) = (0.5 + 0.17 * large, 1.12 - 0.12 * large);
    dweller.stands() + ahead * far * tall + Vec3::Y * (high * tall).min(1.75)
}

/// The hand on the side of `to`, and where it hangs on the rig as built.
fn hand_for(rig: &Rig, to: Vec3) -> Option<(Limb, Vec3, f32)> {
    let limb = if to.x > 0.12 {
        Limb::ForeLeft
    } else {
        Limb::ForeRight
    };
    let joint = *rig.in_zone(Zone::Extremity(limb)).first()?;
    Some((limb, rig.joints[joint].position, rig.limb_reach(limb)?))
}

/// Strokes what is at `neck`, `along` of the way through it.
fn stroke(rig: &Rig, pose: &mut Pose, neck: Vec3, along: f32) {
    let Some((limb, home, reach)) = hand_for(rig, neck) else {
        return;
    };
    let tall = rig.extent();
    // A dog's head is at the hip: one bends down to it, and to a cat's the knees too.
    let low = ((0.62 * tall - neck.y) / (0.5 * tall)).clamp(0.0, 1.0);
    let much = rises(along, REACHES_OUT);
    // More with the knees than with the back: a jacket rides up off the belt.
    crouch(rig, pose, 0.31 * tall * (1.25 * low - 0.25).max(0.0) * much);
    let lean = 0.10 + 0.34 * low;
    let bends = [(0.0, 0.0), (0.2, lean), (0.8, lean), (1.0, 0.0)];
    let bends = bends.map(|(at, much)| Key::new(at, Vec3::Z * much));
    let way = Vec3::new(neck.x, 0.0, neck.z).normalize_or(Vec3::Z);
    let mut keys = vec![Key::new(0.0, Vec3::ZERO)];
    for k in 0..=2 * TIMES {
        let at = 0.2 + 0.6 * k as f32 / (2 * TIMES) as f32;
        let side = if k.is_multiple_of(2) { -0.5 } else { 0.5 };
        // Down along the neck, and a little lifted on the way back.
        let lift = 0.05 + 0.015 * side;
        let place = neck + way * side * ALONG + Vec3::Y * lift;
        keys.push(Key::new(at, (place - home) / reach));
    }
    keys.push(Key::new(1.0, Vec3::ZERO));
    let gaze = Vec3::new(0.0, -0.35 - 0.5 * low, 0.0);
    let looks = [(0.0, 0.0), (0.15, 1.0), (0.85, 1.0), (1.0, 0.0)];
    let looks = looks.map(|(at, much)| Key::new(at, gaze * much));
    Clip::new([
        Track::new(Target::Trunk, bends),
        Track::new(Target::Grasper(limb), keys)
            .in_world()
            .bending_toward(Vec3::new(
                if limb.is_left() { 0.5 } else { -0.5 },
                -0.6,
                -0.5,
            ))
            .facing(Vec3::NEG_Y),
        Track::new(Target::Gaze, looks).in_world(),
    ])
    .apply(rig, pose, along);
}

/// Throws to `to`: the hand back, and forward and open, `along` of the way through it.
fn throw(rig: &Rig, pose: &mut Pose, to: Vec3, along: f32) {
    let Some((limb, home, reach)) = hand_for(rig, Vec3::NEG_X) else {
        return;
    };
    let tall = rig.extent();
    let way = Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z);
    let side = Vec3::new(home.x.signum() * 0.16, 0.0, 0.0);
    let at = |ahead: f32, high: f32| side * tall + way * ahead * tall + Vec3::Y * high * tall;
    let keys = [
        Key::new(0.0, Vec3::ZERO),
        Key::new(0.20, (at(-0.16, 0.50) - home) / reach),
        Key::new(0.38, (at(0.27, 0.62) - home) / reach),
        Key::new(0.62, (at(0.33, 0.68) - home) / reach),
        Key::new(1.0, Vec3::ZERO),
    ];
    let bends = [(0.0, 0.0), (0.35, 0.09), (0.7, 0.05), (1.0, 0.0)];
    let bends = bends.map(|(at, much)| Key::new(at, way * much));
    Clip::new([
        Track::new(Target::Trunk, bends),
        Track::new(Target::Grasper(limb), keys)
            .in_world()
            .facing(Vec3::Y),
    ])
    .apply(rig, pose, along);
}

/// Up to one in the first `edge` of the way, and down again in the last.
fn rises(along: f32, edge: f32) -> f32 {
    let much = (along.min(1.0 - along) / edge).clamp(0.0, 1.0);
    much * much * (3.0 - 2.0 * much)
}

/// Lowers a standing body by `deep` over feet that stay where they are.
fn crouch(rig: &Rig, pose: &mut Pose, deep: f32) {
    if deep < 1e-3 {
        return;
    }
    let stood = pose.forward(rig);
    pose.translation.y -= deep;
    for limb in [Limb::HindLeft, Limb::HindRight] {
        let (Some(chain), Some(pole)) = (rig.limb_chain(limb), rig.bend_pole(limb)) else {
            continue;
        };
        let [_, knee, ankle] = chain;
        two_bone(rig, pose, chain, stood.positions[ankle], pole);
        // The sole stays as flat as it was.
        let now = pose.forward(rig);
        pose.rotations[ankle] = now.rotations[knee].inverse() * stood.rotations[ankle];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person() -> Rig {
        let record = symbios_avatar::AvatarRecord::new("One", symbios_avatar::Archetype::default());
        symbios_avatar::Avatar::build(&record)
            .expect("a person")
            .rig
    }

    /// The hand comes to a dog's neck and to a horse's, and the feet stay on the ground.
    #[test]
    fn a_hand_comes_to_what_it_strokes() {
        let rig = person();
        let rest = Pose::rest(&rig);
        let stood = rest.forward(&rig);
        for (high, near) in [(0.33, 0.62), (0.7, 0.5), (1.5, 0.45)] {
            let neck = Vec3::new(0.0, high, near);
            let mut pose = rest.clone();
            stroke(&rig, &mut pose, neck, 0.5);
            let posed = pose.forward(&rig);
            // Some part of the hand: its wrist is an open hand's length off.
            let off = rig
                .in_zone(Zone::Extremity(Limb::ForeRight))
                .iter()
                .map(|&joint| posed.positions[joint].distance(neck))
                .fold(f32::MAX, f32::min);
            assert!(off < 0.16, "{off} m from what is {high} m up");
            for limb in [Limb::HindLeft, Limb::HindRight] {
                let [_, _, ankle] = rig.limb_chain(limb).unwrap();
                let moved = posed.positions[ankle].distance(stood.positions[ankle]);
                assert!(moved < 0.02, "{moved}");
            }
        }
    }
}
