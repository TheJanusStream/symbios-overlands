//! Going to a seat and sitting down on it (#2160): the player's own half of
//! [`crate::life::seats`], which has whoever stands before a seat sit on it.
//!
//! Asked to sit, the player's person walks the last steps to the place before the seat
//! and turns its back to it. Any key that moves it ends that, and gets it up again
//! once it sits: it walks off, and a body that walks off is on its feet.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::HumanoidPreset;
use crate::life::seats::Place;
use crate::state::LocalPlayer;

/// How fast one goes there, and how fast one turns (m/s, rad/s).
const PACE: f32 = 1.5;
const TURNS: f32 = 6.0;

/// Given up after so long (s): something is in the way.
const PATIENCE: f32 = 5.0;

/// The seat the player is on the way to.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct SitDown {
    to: Option<Place>,
    since: f32,
}

impl SitDown {
    /// Sends the player to `place`.
    pub fn ask(&mut self, place: Place) {
        *self = Self {
            to: Some(place),
            since: 0.0,
        };
    }

    /// Whether they are on their way.
    pub fn is_going(&self) -> bool {
        self.to.is_some()
    }
}

/// The keys that move somebody on foot.
const MOVES: [KeyCode; 9] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::ArrowUp,
    KeyCode::ArrowLeft,
    KeyCode::ArrowDown,
    KeyCode::ArrowRight,
    KeyCode::Space,
];

/// Walks the player to the seat they asked for. After the walk, whose standing still it
/// overrules.
#[allow(clippy::type_complexity)]
pub(super) fn go_to_seat(
    time: Res<Time<Fixed>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut sit: ResMut<SitDown>,
    mut players: Query<
        (&mut LinearVelocity, &mut Transform, &mut Position),
        (With<LocalPlayer>, With<HumanoidPreset>),
    >,
    first_person: Option<Res<crate::camera::FirstPerson>>,
    facings: Option<MessageWriter<super::FacingSet>>,
) {
    let Some(place) = sit.to else { return };
    let dt = time.delta_secs().max(1e-4);
    sit.since += dt;
    let moved = keyboard.any_pressed(MOVES);
    let (Ok((mut velocity, mut transform, mut position)), false) =
        (players.single_mut(), moved || sit.since > PATIENCE)
    else {
        sit.to = None;
        return;
    };
    let off = place.before - position.0.xz();
    let far = off.length();
    // Round on the spot once they are nearly there, and facing the way they go before.
    let faces = if far > 0.25 { off } else { place.looks };
    let target = Transform::IDENTITY
        .looking_to(Vec3::new(faces.x, 0.0, faces.y), Vec3::Y)
        .rotation;
    let left = transform.rotation.angle_between(target);
    transform.rotation = transform
        .rotation
        .slerp(target, (TURNS * dt / left.max(1e-3)).min(1.0));
    // Who looks out of its eyes turns round with it.
    if first_person.is_some_and(|eyes| eyes.looks_out_on_foot())
        && let Some(mut facings) = facings
    {
        facings.write(super::FacingSet(transform.rotation, None));
    }
    if far > 0.015 {
        let speed = (far / dt).min(PACE).min(0.25 + 3.0 * far);
        let go = off / far * speed;
        velocity.0.x = go.x;
        velocity.0.z = go.y;
        return;
    }
    // Exactly there, for everybody else to see it as well.
    velocity.0.x = 0.0;
    velocity.0.z = 0.0;
    position.0.x = place.before.x;
    position.0.z = place.before.y;
    if far < 0.015 && left < 0.02 {
        transform.rotation = target;
        sit.to = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    const STEP: Duration = Duration::from_micros(15_625);

    /// A player who has asked for a seat, and the world they are in.
    fn asked(from: Vec3) -> (App, Entity, Place) {
        let place = Place {
            at: Vec3::new(4.0, 0.45, 1.0),
            looks: Vec2::X,
            before: Vec2::new(4.46, 1.0),
            lies: None,
        };
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_duration(STEP))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<SitDown>()
            .add_systems(Update, go_to_seat);
        let player = app
            .world_mut()
            .spawn((
                LocalPlayer,
                HumanoidPreset,
                LinearVelocity::ZERO,
                Transform::from_translation(from),
                Position(from),
            ))
            .id();
        app.add_message::<crate::player::FacingSet>();
        app.world_mut().resource_mut::<SitDown>().ask(place);
        (app, player, place)
    }

    fn step(app: &mut App, player: Entity) {
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(STEP);
        app.update();
        let mut player = app.world_mut().entity_mut(player);
        let velocity = player.get::<LinearVelocity>().unwrap().0;
        assert!(velocity.length() < PACE + 0.01);
        player.get_mut::<Position>().unwrap().0 += velocity * STEP.as_secs_f32();
    }

    /// Whoever asks for a seat ends right before it with their back to it, from the
    /// side of it as from the front.
    #[test]
    fn one_walks_to_the_seat_and_turns_round() {
        for from in [Vec3::new(5.6, 0.9, 1.4), Vec3::new(4.5, 0.9, -0.2)] {
            let (mut app, player, place) = asked(from);
            for _ in 0..(3.0 / STEP.as_secs_f32()) as usize {
                step(&mut app, player);
            }
            assert!(!app.world().resource::<SitDown>().is_going());
            let player = app.world().entity(player);
            let at = player.get::<Position>().unwrap().0;
            assert!(at.xz().distance(place.before) < 0.02, "{at}");
            assert_eq!(player.get::<LinearVelocity>().unwrap().0, Vec3::ZERO);
            let looks = player.get::<Transform>().unwrap().forward();
            assert!(looks.dot(Vec3::X) > 0.999, "{looks:?}");
        }
    }

    /// Whoever looks out of its eyes ends with them the way it sits; the camera behind
    /// it is left where it is.
    #[test]
    fn the_eyes_turn_round_with_it() {
        for looks_out in [true, false] {
            let (mut app, player, _) = asked(Vec3::new(5.6, 0.9, 1.4));
            if looks_out {
                app.insert_resource(crate::camera::FirstPerson::looking());
            }
            let mut last = None;
            for _ in 0..(3.0 / STEP.as_secs_f32()) as usize {
                step(&mut app, player);
                let mut told = app
                    .world_mut()
                    .resource_mut::<Messages<crate::player::FacingSet>>();
                last = told.drain().last().or(last);
            }
            assert_eq!(last.is_some(), looks_out);
            if let Some(set) = last {
                assert!((set.0 * Vec3::NEG_Z).dot(Vec3::X) > 0.99, "{set:?}");
            }
        }
    }

    /// A key that moves them ends it, and so does something in the way.
    #[test]
    fn a_step_of_ones_own_ends_it() {
        let (mut app, player, _) = asked(Vec3::new(6.0, 0.9, 1.0));
        step(&mut app, player);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);
        step(&mut app, player);
        assert!(!app.world().resource::<SitDown>().is_going());
        let (mut app, player, _) = asked(Vec3::new(6.0, 0.9, 1.0));
        for _ in 0..((PATIENCE + 0.5) / STEP.as_secs_f32()) as usize {
            step(&mut app, player);
            // Held where they are.
            app.world_mut()
                .entity_mut(player)
                .get_mut::<Position>()
                .unwrap()
                .0 = Vec3::new(6.0, 0.9, 1.0);
        }
        assert!(!app.world().resource::<SitDown>().is_going());
    }
}
