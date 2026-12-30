//! Where an insect, a spider or a scorpion wears a prop: a collar round its neck,
//! a pad on its back, a bow or a circlet on its head, as a beast does
//! ([`crate::pds::avatar::BEAST_SOCKETS`]).
//!
//! **Read off the engine's own measure and not off the skin.** A beast's seats are
//! cut out of its hide ([`super::beast_seat`]); here a plane through the neck cuts
//! the legs, the feelers and the wing cases with it, and the joints say little of
//! the shell round them. The engine drew the shell and knows it: every seat holds
//! the middle of the body there, how wide and how high that is, and which way is
//! out ([`symbios_avatar::anim::crawl::Seat`]). It is part of the rig, so it crosses
//! the web's worker with it.
//!
//! What counts as the back of a spider is its hind part, and as its neck the stalk
//! before that; a scorpion's neck is the first joint of its tail.

use bevy::prelude::*;
use symbios_avatar::anim::crawl::Seat;
use symbios_avatar::{Avatar, MeshKind, Rig, Socket};

use super::beast_seat::{BAND_EASE, PRESSED, PRESSED_BY_A_COLLAR, SKIN_AIR};

/// How much of its head's width an ornament cut for an animal spans: a little more
/// than on a bird ([`super::winged_seat`]), whose head is round where this one is
/// flat.
const CROWN_SPAN: f32 = 0.7;

/// The engine's place for a `socket` on what crawls, if it is one of its trunk's.
fn place(rig: &Rig, socket: Socket) -> Option<&Seat> {
    let at = Socket::ALL.iter().position(|own| *own == socket)?;
    rig.crawl.as_ref()?.seats.get(at)
}

/// The joint it wears `socket` at, or `None` for one it is not dressed at.
pub(super) fn carrier(avatar: &Avatar, socket: Socket) -> Option<usize> {
    let joint = place(&avatar.rig, socket)?.joint;
    (joint < avatar.rig.joints.len()).then_some(joint)
}

/// The seat of a prop with an identity offset, in the rest frame of `joint`, the
/// socket's [`carrier`]. `None` for a socket it is not dressed at.
pub(super) fn seat(
    avatar: &Avatar,
    socket: Socket,
    joint: usize,
    fit_beast_mm: u32,
) -> Option<Transform> {
    let rig = &avatar.rig;
    let own = place(rig, socket)?;
    let hangs_from = rig.joints.get(joint)?.position;
    let cut = (fit_beast_mm != 0).then_some(fit_beast_mm as f32 / 1000.0);
    let [side, high] = own.across;
    // A bumblebee is in fur, and most others in none.
    let fur = fur_at(avatar, own.skin);
    let upright = |out: Vec3| Quat::from_rotation_arc(Vec3::Y, out.normalize_or(Vec3::Y));
    let on_the_skin = own.skin + own.out * (SKIN_AIR + fur * PRESSED) - hangs_from;
    Some(match socket {
        Socket::Crown => Transform {
            translation: on_the_skin,
            rotation: upright(own.out),
            // Anything that is not cut for an animal, the circlet, stays the size it
            // was authored, as on every other animal.
            scale: Vec3::splat(cut.map_or(1.0, |cut| CROWN_SPAN * 2.0 * side / cut)),
        },
        Socket::Neck => {
            let ease = fur * PRESSED_BY_A_COLLAR;
            let bore = cut? * 0.5;
            let [side, deep] = [side, high].map(|half| (half + ease) * BAND_EASE / bore);
            // Its tag, on the band's `+Z`, hangs down where the band looks ahead; a
            // scorpion's looks back, along its tail.
            let ahead = own.along * if own.along.z < 0.0 { -1.0 } else { 1.0 };
            Transform {
                translation: own.at - hangs_from,
                rotation: upright(ahead),
                scale: Vec3::new(side, (side * deep).sqrt(), deep),
            }
        }
        Socket::Back => {
            let radius = cut? * 0.5;
            let [side, up] = [side, high].map(|half| half * BAND_EASE / radius);
            Transform {
                translation: on_the_skin,
                rotation: upright(own.out),
                scale: Vec3::new(side, up, (side * up).sqrt()),
            }
        }
        _ => return None,
    })
}

/// How long the fur stands on the skin nearest to a place, in metres.
fn fur_at(avatar: &Avatar, place: Vec3) -> f32 {
    let Some(pelt) = &avatar.pelt else {
        return 0.0;
    };
    avatar
        .meshes
        .iter()
        // One mesh has the fur, a length to each of its vertices.
        .filter(|drawn| {
            drawn.kind == MeshKind::Skin && drawn.mesh.positions.len() == pelt.long.len()
        })
        .flat_map(|drawn| drawn.mesh.positions.iter().zip(&pelt.long))
        .min_by(|(a, _), (b, _)| {
            let far = |at: &Vec3| at.distance_squared(place);
            far(a).total_cmp(&far(b))
        })
        .map_or(0.0, |(_, &long)| long)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::avatar::BEAST_SOCKETS;
    use crate::pds::avatar::locomotion::default_animal;
    use symbios_avatar::AvatarConfig;
    use symbios_avatar::animal::species;

    /// **All of them wear a collar, a pad and a bow**, each on its own shell: it
    /// touches the skin that is drawn there, is about as large as the body is, and
    /// the tag of a collar hangs down.
    #[test]
    fn every_insect_and_spider_wears_the_three_things() {
        for species in species::bugs() {
            let name = species.name;
            let config = AvatarConfig {
                atlas: 16,
                ..Default::default()
            };
            let avatar = Avatar::build_with(&default_animal(name), &config).expect("it builds");
            let near = |place: Vec3| {
                avatar
                    .meshes
                    .iter()
                    .flat_map(|drawn| &drawn.mesh.positions)
                    .map(|at| at.distance(place))
                    .fold(f32::MAX, f32::min)
            };
            for (socket, cut) in BEAST_SOCKETS.into_iter().zip([200, 600, 140]) {
                let joint = carrier(&avatar, socket).expect("a joint");
                let seat = seat(&avatar, socket, joint, cut).expect("a seat");
                assert!(seat.is_finite(), "{name} {socket:?}: {seat:?}");
                let across = seat.scale.x * cut as f32 / 1000.0;
                assert!(
                    (0.02..1.2).contains(&across),
                    "{name} {socket:?}: {across} m"
                );
                let at = avatar.rig.joints[joint].position + seat.translation;
                // The band of a collar and not its middle is what touches.
                let touches = if socket == Socket::Neck {
                    assert!((seat.rotation * Vec3::Z).y < -0.5, "{name}: {seat:?}");
                    at + seat.rotation * Vec3::Z * seat.scale.z * 0.1
                } else {
                    assert!(
                        (seat.rotation * Vec3::Y).y > 0.3,
                        "{name} {socket:?}: {seat:?}"
                    );
                    at
                };
                let off = near(touches);
                assert!(off < 0.12, "{name} {socket:?} is {off} m off the skin");
            }
            assert!(seat(&avatar, Socket::LeftHand, 0, 200).is_none(), "{name}");
        }
    }
}
