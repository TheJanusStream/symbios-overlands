//! Getting to know those who live in a world (#2175): who was met, who let themselves be
//! stroked and who was fed. What a traveller's journal writes down.

use std::sync::Arc;

use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;

use super::deeds::{Deed, Deeds};
use super::{Dweller, Living};
use crate::pds::life::PEOPLE;
use crate::state::LocalPlayer;

/// How often it is looked (s), and how long somebody is in view before they are met.
const EVERY_S: f32 = 0.25;
const MET_S: f32 = 1.0;

/// From how near one meets somebody (m): a mouse, and for each metre they are tall.
const NEAR: f32 = 6.0;
const NEAR_EACH: f32 = 3.0;

/// How much of the picture's half they are in, across and up, to be looked at.
const IN_VIEW: f32 = 0.9;

/// How near the grain somebody stands who eats it (m), and how long after it was strewn or
/// a stroke began it counts (s).
const AT_IT: f32 = 6.0;
const AFTER_S: f32 = 1.5;

/// How one has come to know somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    Met,
    Stroked,
    Fed,
}

/// The player has come to know a kind of animal, by the engine's name, in the world they
/// are in: once for each world and way, as long as they stay in it. Who was stroked or fed
/// has been met.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub who: Arc<str>,
    pub how: How,
}

/// What the player has seen of whom so far.
#[derive(Default)]
pub(super) struct Seen {
    world: Option<String>,
    /// The player's body: another one after they left the game and came back.
    own: Option<Entity>,
    due: f32,
    looked: HashMap<Arc<str>, f32>,
    told: HashSet<(Arc<str>, How)>,
}

/// Looks whom the player is with. People are not written down: they are nobody's kind.
#[allow(clippy::too_many_arguments)]
pub(super) fn get_to_know(
    time: Res<Time>,
    living: Res<Living>,
    deeds: Res<Deeds>,
    player: Query<(Entity, &GlobalTransform), With<LocalPlayer>>,
    camera: Query<(&Camera, &GlobalTransform), crate::camera::IsWorldCamera>,
    dwellers: Query<&Dweller>,
    mut seen: Local<Seen>,
    mut known: MessageWriter<Known>,
) {
    let own = player.single().ok().map(|(own, _)| own);
    if seen.world != living.room || (own.is_some() && seen.own != own) {
        *seen = Seen {
            world: living.room.clone(),
            own,
            ..Seen::default()
        };
    }
    seen.due -= time.delta_secs();
    if seen.due > 0.0 || dwellers.is_empty() {
        return;
    }
    seen.due = EVERY_S;
    let (Ok((own, at)), Ok((camera, eye))) = (player.single(), camera.single()) else {
        return;
    };
    let here = at.translation();
    let in_view = |point: Vec3| {
        camera.world_to_ndc(eye, point).is_some_and(|ndc| {
            ndc.x.abs() < IN_VIEW && ndc.y.abs() < IN_VIEW && (0.0..=1.0).contains(&ndc.z)
        })
    };
    let mut in_sight = HashSet::<Arc<str>>::default();
    for dweller in &dwellers {
        let is_near = || dweller.stands().distance(here) < NEAR + NEAR_EACH * dweller.tall;
        if &*dweller.who != PEOPLE
            && !dweller.is_away()
            && is_near()
            && in_view(dweller.stands() + Vec3::Y * 0.5 * dweller.tall)
        {
            in_sight.insert(dweller.who.clone());
        }
    }
    let mut news: Vec<(Arc<str>, How)> = Vec::new();
    for who in in_sight {
        let looked = seen.looked.entry(who.clone()).or_default();
        *looked += EVERY_S;
        if *looked >= MET_S {
            news.push((who, How::Met));
        }
    }
    for made in deeds.by(own).filter(|made| made.age > AFTER_S) {
        let kind = |entity: Entity| dwellers.get(entity).ok();
        match made.deed {
            Deed::Stroke => {
                let to = made.to.and_then(kind);
                news.extend(
                    to.into_iter()
                        .flat_map(|one| [How::Met, How::Stroked].map(|how| (one.who.clone(), how))),
                );
            }
            Deed::Feed => {
                let fed = made.eaters().filter_map(kind);
                let fed = fed.filter(|one| one.stands().distance(made.at) < AT_IT);
                news.extend(
                    fed.flat_map(|one| [How::Met, How::Fed].map(|how| (one.who.clone(), how))),
                );
            }
            _ => {}
        }
    }
    for (who, how) in news {
        if &*who != PEOPLE && seen.told.insert((who.clone(), how)) {
            known.write(Known { who, how });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{cow, home, pass};
    use super::super::voices::Voices;
    use super::*;
    use crate::camera::WorldCamera;
    use bevy::camera::CameraProjection;

    #[derive(Resource, Default)]
    struct Told(Vec<Known>);

    /// A player with a cow before them, and the eye that looks away from her.
    fn app() -> (App, Entity, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Living>()
            .init_resource::<Deeds>()
            .init_resource::<Voices>()
            .init_resource::<Told>()
            .add_message::<Known>()
            .add_systems(
                Update,
                (
                    get_to_know,
                    |mut known: MessageReader<Known>, mut told: ResMut<Told>| {
                        told.0.extend(known.read().cloned());
                    },
                )
                    .chain(),
            );
        let world = app.world_mut();
        let own = world.spawn((LocalPlayer, GlobalTransform::from_xyz(0.0, 0.0, 6.0)));
        let own = own.id();
        let lens = PerspectiveProjection::default();
        let camera = Camera {
            computed: bevy::camera::ComputedCameraValues {
                clip_from_view: lens.get_clip_from_view(),
                ..default()
            },
            ..default()
        };
        let away = looks(Vec3::new(0.0, 2.0, 20.0));
        let eye = world.spawn((camera, Camera3d::default(), WorldCamera, away));
        let eye = eye.id();
        let cow = world.spawn(cow(Entity::PLACEHOLDER, home(7, 1, 1.0), 7, 0));
        let cow = cow.id();
        (app, own, eye, cow)
    }

    fn looks(at: Vec3) -> GlobalTransform {
        GlobalTransform::from(Transform::from_xyz(0.0, 2.0, 10.0).looking_at(at, Vec3::Y))
    }

    fn told(app: &App) -> Vec<(&str, How)> {
        let told = &app.world().resource::<Told>().0;
        told.iter().map(|one| (&*one.who, one.how)).collect()
    }

    /// Who is near and in the picture for a moment is met, once in a world; who stands
    /// behind one's back, or far off, is not. And once more by who comes back into it.
    #[test]
    fn one_meets_whom_one_looks_at() {
        let (mut app, own, eye, _) = app();
        pass(&mut app, 3.0);
        assert!(told(&app).is_empty(), "behind one's back");
        app.world_mut().entity_mut(eye).insert(looks(Vec3::Y));
        pass(&mut app, 0.6);
        assert!(told(&app).is_empty(), "only a glance");
        pass(&mut app, 3.0);
        assert_eq!(told(&app), [("cow", How::Met)]);

        let world = app.world_mut();
        world.despawn(own);
        world.spawn((LocalPlayer, GlobalTransform::from_xyz(0.0, 0.0, 6.0)));
        pass(&mut app, 3.0);
        assert_eq!(told(&app), [("cow", How::Met); 2]);
    }

    /// Whom one strokes one has met, also where the eye looks past them: what is told of
    /// somebody nobody has met is not written down.
    #[test]
    fn who_is_stroked_has_been_met() {
        let (mut app, own, _, cow) = app();
        app.insert_resource(Deeds::stroking(own, cow));
        pass(&mut app, 2.0);
        assert_eq!(told(&app), [("cow", How::Met), ("cow", How::Stroked)]);
    }
}
