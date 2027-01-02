//! The bodies of a herd (#2160): a few built, off the frame's thread, and many drawn.

use std::sync::Arc;

use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use bevy::tasks::{Task, block_on, futures_lite::future};
use bevy_symbios_avatar::{AvatarDriver, AvatarPose, BodyReach, copy_avatar, spawn_avatar};
use symbios_avatar::anim::Pose;

use super::round::draw;
use super::{Doing, Dweller, Dwelling, Home, Living};
use crate::offload::{GenJob, GenResult, offload};
use crate::pds::avatar::{EngineAvatarRecord, RiggedKind, dwellers};
use crate::pds::life::InhabitantsParams;
use crate::world_builder::doors::Comes;

/// The most different bodies a herd of animals is made of; people are each their own.
const LOOKS: usize = 3;

/// Of that many or more, one is young.
const WITH_YOUNG: usize = 4;

/// How large a young one is against the grown.
const YOUNG: f32 = 0.62;

/// How near a home is before anybody there is given a body (m).
const NEAR: f32 = 170.0;

/// How tall a body is that changes to its light mesh where the switch is set for (m).
const OF_ONE: f32 = 1.6;

/// How wide the skin's picture of an animal is, and of a person, who has a face.
const ATLAS: [u32; 2] = [256, 256];

/// How far those of one dwelling are with their bodies.
#[derive(Default)]
pub(super) struct Bodies {
    /// The look that is being built.
    job: Option<(usize, Task<GenResult>)>,
    /// Those nobody could be made of, a bit for each.
    failed: u32,
}

/// Whether somebody is there already who is member `member` of those of `home`, whose
/// piece draws `seed`.
fn is_there(dwellers: &Query<&Dweller>, home: Entity, (member, seed): (usize, u64)) -> bool {
    dwellers
        .iter()
        .any(|other| other.of == home && other.member == member && other.seed == seed)
}

/// How many looks there are to `count` of them.
fn looks_of(people: bool, count: usize) -> usize {
    if people { count } else { count.min(LOOKS) }
}

/// Whether look `look` of `looks` is a young one.
fn is_young(people: bool, look: usize, count: usize) -> bool {
    !people && count >= WITH_YOUNG && look == LOOKS - 1
}

/// How many times as far as other bodies one `tall` metres high keeps its whole mesh
/// before the light one takes its place: a brachiosaur is still large from where a hen
/// is a dot. A `furred` one keeps it as far as its fur, which would stand on the light
/// mesh.
pub(super) fn reach_of(tall: f32, furred: bool) -> f32 {
    (tall / OF_ONE).clamp(if furred { 1.0 } else { 0.5 }, 6.0)
}

/// The body of look `look`.
fn record_of(dwelling: &Dwelling, look: usize) -> Option<EngineAvatarRecord> {
    let enrolled = dwelling.enrolled?;
    look_of(&dwelling.params, enrolled.seed, enrolled.count, look)
}

/// The body of look `look` of `count` of them whose piece draws `seed`.
fn look_of(
    params: &InhabitantsParams,
    seed: u64,
    count: usize,
    look: usize,
) -> Option<EngineAvatarRecord> {
    let seed = if look == 0 {
        seed
    } else {
        draw(seed, [10, look as u64, 0])
    };
    if params.is_people() {
        return dwellers::person(seed, dwellers::style_named(&params.dress));
    }
    let young = is_young(false, look, count);
    dwellers::animal(&params.who, seed, if young { 0.9 } else { 0.0 })
}

/// The bodies of up to `most` of them as they first come into a world, one of each
/// look: what a picture of them shows.
pub fn looks(params: &InhabitantsParams, most: usize) -> Vec<EngineAvatarRecord> {
    let count = params.count as usize;
    (0..looks_of(params.is_people(), count).min(most))
        .filter_map(|look| look_of(params, params.seed, count, look))
        .collect()
}

/// Has the next body built, one at a time over the whole world: nearest first.
pub(super) fn ask(
    mut living: ResMut<Living>,
    cameras: Query<(&Camera, &GlobalTransform), super::Onlookers>,
    mut dwellings: Query<(Entity, &mut Dwelling)>,
    dwellers: Query<&Dweller>,
) {
    if dwellings
        .iter()
        .any(|(_, dwelling)| dwelling.bodies.job.is_some())
    {
        return;
    }
    let far = |home: &Home| {
        cameras
            .iter()
            .filter(|(camera, _)| camera.is_active)
            .map(|(_, at)| at.translation().distance(home.at))
            .fold(f32::MAX, f32::min)
    };
    let mut nearest: Option<(f32, usize, Mut<Dwelling>)> = None;
    for (entity, dwelling) in &mut dwellings {
        let (Some(home), Some(enrolled)) = (&dwelling.home, dwelling.enrolled) else {
            continue;
        };
        let far = far(home);
        if (far > NEAR && !living.everybody)
            || nearest.as_ref().is_some_and(|(best, ..)| far >= *best)
        {
            continue;
        }
        // The first look that somebody has to have who is not there yet.
        let looks = looks_of(dwelling.params.is_people(), enrolled.count);
        let look = (0..looks).find(|look| {
            dwelling.bodies.failed & (1 << look) == 0
                && (*look..enrolled.count)
                    .step_by(looks)
                    .any(|member| !is_there(&dwellers, entity, (member, enrolled.seed)))
        });
        if let Some(look) = look {
            nearest = Some((far, look, dwelling));
        }
    }
    let Some((_, look, mut dwelling)) = nearest else {
        // Everybody has one, or is too far away to need one.
        if living.surveyed && !living.settled {
            living.settled = true;
        }
        return;
    };
    let Some(record) = record_of(&dwelling, look) else {
        dwelling.bodies.failed |= 1 << look;
        return;
    };
    let job = offload(GenJob::AvatarBuild {
        record: Box::new(record),
        atlas: ATLAS[usize::from(dwelling.params.is_people())],
        far_hair: false,
        far_body: Some(symbios_avatar::far::TRIANGLES),
        measure_head: false,
        hat: None,
    });
    dwelling.bodies.job = Some((look, job));
}

/// Puts everybody of a finished look into the world.
pub(super) fn land(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<SkinnedMeshInverseBindposes>>,
    mut dwellings: Query<(Entity, &mut Dwelling)>,
    dwellers: Query<&Dweller>,
) {
    for (entity, mut dwelling) in &mut dwellings {
        let Some((look, task)) = &mut dwelling.bypass_change_detection().bodies.job else {
            continue;
        };
        let look = *look;
        let Some(result) = block_on(future::poll_once(task)) else {
            continue;
        };
        dwelling.bodies.job = None;
        let avatar = match result {
            GenResult::Avatar(avatar) | GenResult::MeasuredAvatar { body: avatar, .. } => avatar,
            _ => None,
        };
        let (Some(avatar), Some(home), Some(enrolled)) =
            (avatar, dwelling.home.clone(), dwelling.enrolled)
        else {
            warn!("nobody was made of {:?}", dwelling.params.who);
            dwelling.bodies.failed |= 1 << look;
            continue;
        };
        let people = dwelling.params.is_people();
        let who: Arc<str> = dwelling.params.who.as_str().into();
        let dress: Arc<str> = dwelling.params.dress.as_str().into();
        let looks = looks_of(people, enrolled.count);
        let size = if is_young(people, look, enrolled.count) {
            YOUNG
        } else {
            1.0
        };
        let scale = home.scale * size;
        let rest = AvatarPose(Pose::rest(&avatar.rig));
        let kind = RiggedKind::of_rig(&avatar.rig);
        let tall = super::kinds::height_of(&who) * scale;
        let graze = symbios_avatar::anim::Graze::of(&avatar.rig).map(Arc::new);
        let furred = avatar.pelt.is_some();
        let is_person = avatar.rig.build.is_some();
        let build = avatar.rig.build.map_or(0.0, |build| build.femininity);
        let reach = reach_of(tall, furred);
        let mut avatar = Some(*avatar);
        let mut first = None;
        for member in (look..enrolled.count).step_by(looks) {
            // One who was here before the owner changed something stays.
            if is_there(&dwellers, entity, (member, enrolled.seed)) {
                continue;
            }
            let own = draw(enrolled.seed, [11, member as u64, 0]);
            let root = commands
                .spawn((
                    Transform::from_translation(home.at).with_scale(Vec3::splat(scale)),
                    Visibility::Hidden,
                    AvatarDriver::seeded(own),
                    rest.clone(),
                    BodyReach(reach),
                    Dweller {
                        of: entity,
                        home: home.clone(),
                        who: who.clone(),
                        dress: dress.clone(),
                        piece: dwelling.params.seed,

                        seed: enrolled.seed,
                        member,
                        kind,
                        tall,
                        scale,
                        furred,
                        turn: None,
                        mover: None,
                        doing: Doing::new(own, graze.clone()),
                        seated: super::seats::Seated::default(),
                        wings: super::Wings::default(),
                        owed: 1e-3,
                        asked: None,
                        height: f32::NAN,
                        orphaned: 0.0,
                        speaker: super::voices::speaker_of(
                            build,
                            super::round::share(own, [13, 0, 0]),
                        ),
                        news: None,
                        says: None,
                        talks: false,
                        heeds: 0,
                        trusts: 0.0,
                        called: None,
                        tastes: 0.0,
                    },
                ))
                .id();
            if is_person {
                commands.entity(root).insert(Comes);
            }
            match (first, avatar.take()) {
                (None, Some(avatar)) => {
                    spawn_avatar(
                        &mut commands,
                        root,
                        avatar,
                        0.0,
                        &mut meshes,
                        &mut materials,
                        &mut images,
                        &mut bindposes,
                    );
                    first = Some(root);
                }
                (Some(first), _) => copy_avatar(&mut commands, first, root),
                (None, None) => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The large keep their whole body farther than the small, and none loses it under
    /// its own fur.
    #[test]
    fn the_large_keep_their_body_farther() {
        assert_eq!(reach_of(OF_ONE, false), 1.0);
        assert!(reach_of(9.0, false) > 4.0);
        assert!(reach_of(0.3, false) < 1.0);
        assert_eq!(reach_of(0.3, true), 1.0);
    }
}
