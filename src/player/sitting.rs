//! Going to a seat and sitting down on it (#2160): the player's own half of
//! [`crate::life::seats`], which has whoever stands before a seat sit on it.
//!
//! Asked to sit, the player's person walks the last steps to the place before the seat
//! and turns its back to it. Any key that moves it ends that, and gets it up again
//! once it sits: it walks off, and a body that walks off is on its feet.
//!
//! **A bench is solid, and a person is as wide as their collider** (#2170): most of
//! them touch it a hand before the place they are sent to, and between a stool and its
//! table there is no room for anybody. Pushed on from there, they were thrown back
//! twice a second for as long as it lasted, and every time got up again. So on the last
//! step nothing holds them ([`Slips::In`]), and once they are there nothing they stand
//! in throws them out of it: it only lets them no deeper in, and go out as they like
//! ([`Slips::Out`]). The contacts themselves are seen to in
//! [`super::footing::FootHooks`].

use avian3d::prelude::*;
use bevy::prelude::*;

use super::HumanoidPreset;
use crate::life::seats::Place;
use crate::state::LocalPlayer;

/// How fast one goes there, how soon at that pace (m/s, m/s²).
const PACE: f32 = 1.5;
const STARTS: f32 = 7.0;
/// How fast one turns there, and how soon as fast, and no more (rad/s, rad/s²).
const TURNS: f32 = 4.5;
const SWINGS: f32 = 16.0;

/// Given up after so long (s), and after so long with something in the way.
const PATIENCE: f32 = 6.0;
const BLOCKED: f32 = 0.8;

/// Held by what one stands before: less than this share of the way asked for was
/// come, for so long (s).
const HARDLY: f32 = 0.4;
const HELD: f32 = 0.06;

/// From how near a seat what stands there holds nobody who goes to it, and how far off
/// whoever leaves it is out of everything again (m).
const SLIPS: f32 = 0.7;
const OUT: f32 = 0.95;
/// And from how near for whoever is held on the way there: a table before its stool (m).
const HELD_BY: f32 = 1.1;

/// What the things round a seat are to the player who goes to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Slips {
    /// As solid as to anybody.
    #[default]
    No,
    /// Nothing at all: they are on the last step to it, or held by the table before it
    /// on their way off.
    In,
    /// Solid, but they may stand in them: they are at the seat, or leave it.
    Out,
}

/// The seat the player is on the way to.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct SitDown {
    to: Option<Place>,
    /// The one they were sent to last, until they are well away from it.
    at: Option<Place>,
    slips: Slips,
    since: f32,
    /// Where they were a step ago and what they went from there at (m, m/s).
    went: Option<(Vec2, Vec2)>,
    /// How long they have hardly come on (s).
    held: f32,
    /// They are there, or as near as they come to it, and have only to turn round.
    there: bool,
    /// Something stands in the way round, and they go straight.
    straight: bool,
    /// How fast they turn (rad/s).
    turns: f32,
}

impl SitDown {
    /// Sends the player to `place`.
    pub fn ask(&mut self, place: Place) {
        *self = Self {
            to: Some(place),
            at: self.at,
            slips: self.slips,
            ..Self::default()
        };
    }

    /// What the things round a seat are to them.
    pub(super) fn slips(&self) -> Slips {
        self.slips
    }

    /// Somebody who was sent to `left` is at `here`, in front of something if they
    /// push that way ([`super::footing::Footing::pushes`]); `touches` is whether
    /// anything but the ground touches them.
    fn leaves(&mut self, left: &Place, here: Vec2, pushes: Option<Vec3>, touches: bool) {
        if here.distance(left.before) < OUT {
            // On through the table before them, and not through the wall behind.
            if pushes.is_some_and(|way| way.xz().dot(left.looks) > 0.3) {
                self.slips = Slips::In;
            }
        } else if touches {
            self.slips = Slips::Out;
        } else {
            *self = Self::default();
        }
    }

    /// They go there no more, and may stand in what is there.
    fn ends(&mut self) {
        (self.to, self.went, self.held) = (None, None, 0.0);
        if self.slips == Slips::In {
            self.slips = Slips::Out;
        }
    }

    /// Whether they are on their way.
    pub fn is_going(&self) -> bool {
        self.to.is_some()
    }

    /// Whether `here`, after `dt` more seconds, is as near to `place` as they come:
    /// `None` if they come no nearer and are not near it.
    fn is_there(&mut self, place: &Place, here: Vec2, dt: f32) -> Option<bool> {
        if let Some((was, at)) = self.went {
            let (asked, way) = (at.length() * dt, at.normalize_or_zero());
            if asked > 1e-4 && (here - was).dot(way) < HARDLY * asked {
                self.held += dt;
            } else {
                self.held = 0.0;
            }
        }
        let near = place.before.distance(here) < THERE
            || (self.held > HELD && place.reached(here).is_some());
        self.there |= near;
        if !self.there && !self.straight && self.held > 3.0 * HELD {
            (self.straight, self.held) = (true, 0.0);
        }
        (self.there || self.held < BLOCKED).then_some(self.there)
    }

    /// Which way they go from `here`: from the side of a bench ahead first and round
    /// its end, and not through it.
    fn way(&self, place: &Place, here: Vec2) -> Vec2 {
        let off = place.before - here;
        let along = place.looks.perp();
        let beside = off.dot(along);
        let clear = off.dot(place.looks) + CLEAR;
        if self.straight || beside.abs() < ASIDE || clear < -0.08 {
            return off;
        }
        along * beside.clamp(-0.2, 0.2) + place.looks * clear
    }
}

/// How near is there (m).
const THERE: f32 = 0.015;

/// Whoever is farther aside of a seat than this comes along so far ahead of it (m).
const ASIDE: f32 = 0.45;
const CLEAR: f32 = 0.35;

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

/// Whether anything but the ground touches `player`.
fn touches(contacts: &ContactGraph, player: Entity) -> bool {
    contacts
        .contact_pairs_with(player)
        .filter(|pair| pair.is_touching())
        .flat_map(|pair| &pair.manifolds)
        .any(|manifold| {
            manifold.normal.y.abs() < 0.7
                && manifold
                    .points
                    .iter()
                    .any(|point| point.penetration > -1e-3)
        })
}

/// Walks the player to the seat they asked for. After the walk, whose standing still it
/// overrules.
#[allow(clippy::type_complexity)]
pub(super) fn go_to_seat(
    time: Res<Time<Fixed>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut sit: ResMut<SitDown>,
    mut players: Query<
        (
            Entity,
            &mut LinearVelocity,
            &mut Transform,
            &mut Position,
            Option<&super::footing::Footing>,
        ),
        (With<LocalPlayer>, With<HumanoidPreset>),
    >,
    contacts: Option<Res<ContactGraph>>,
    first_person: Option<Res<crate::camera::FirstPerson>>,
    facings: Option<MessageWriter<super::FacingSet>>,
) {
    let Some(place) = sit.to else {
        let Some(left) = sit.at else { return };
        let Ok((player, _, _, position, footing)) = players.single() else {
            *sit = SitDown::default();
            return;
        };
        let touches = contacts.is_some_and(|contacts| touches(&contacts, player));
        let pushes = footing.and_then(super::footing::Footing::pushes);
        sit.leaves(&left, position.0.xz(), pushes, touches);
        return;
    };
    let dt = time.delta_secs().max(1e-4);
    sit.since += dt;
    let moved = keyboard.any_pressed(MOVES);
    let (Ok((_, mut velocity, mut transform, mut position, _)), false) =
        (players.single_mut(), moved || sit.since > PATIENCE)
    else {
        sit.ends();
        return;
    };
    let here = position.0.xz();
    let far = place.before.distance(here);
    if far < SLIPS || (sit.straight && sit.held > HELD && far < HELD_BY) {
        (sit.at, sit.slips) = (Some(place), Slips::In);
    }
    let Some(there) = sit.is_there(&place, here, dt) else {
        sit.ends();
        return;
    };
    let way = sit.way(&place, here);
    // Round on the spot once they are nearly there, and facing the way they go before.
    let faces = if there || far < 0.25 {
        place.looks
    } else {
        way
    };
    let target = Transform::IDENTITY
        .looking_to(Vec3::new(faces.x, 0.0, faces.y), Vec3::Y)
        .rotation;
    let left = transform.rotation.angle_between(target);
    // As fast as still stops in time.
    sit.turns = (sit.turns + SWINGS * dt)
        .min(TURNS)
        .min((2.0 * SWINGS * left).sqrt().max(0.3));
    transform.rotation = transform
        .rotation
        .slerp(target, (sit.turns * dt / left.max(1e-3)).min(1.0));
    // Who looks out of its eyes turns round with it.
    if first_person.is_some_and(|eyes| eyes.looks_out_on_foot())
        && let Some(mut facings) = facings
    {
        facings.write(super::FacingSet(transform.rotation, None));
    }
    if !there {
        let was = sit.went.map_or(velocity.0.xz(), |(_, at)| at);
        let speed = (far / dt).min(PACE).min(0.15 + 3.0 * far);
        let go = was + (way.normalize_or_zero() * speed - was).clamp_length_max(STARTS * dt);
        velocity.0.x = go.x;
        velocity.0.z = go.y;
        sit.went = Some((here, go));
        return;
    }
    sit.went = None;
    velocity.0.x = 0.0;
    velocity.0.z = 0.0;
    // Exactly there, for everybody else to see it as well.
    if far < THERE {
        position.0.x = place.before.x;
        position.0.z = place.before.y;
    }
    if left < 0.02 {
        transform.rotation = target;
        sit.ends();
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
            in_a_row: false,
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

    /// What stands round a seat lets them in on the last step, lets them stand in it
    /// while they are there, and is solid again once they are away.
    #[test]
    fn what_is_round_a_seat_lets_them_in_and_out() {
        let (mut app, player, place) = asked(Vec3::new(6.0, 0.9, 1.0));
        let slips = |app: &App| app.world().resource::<SitDown>().slips();
        step(&mut app, player);
        assert_eq!(slips(&app), Slips::No, "1.5 m off");
        let mut was = Slips::No;
        for _ in 0..(3.0 / STEP.as_secs_f32()) as usize {
            step(&mut app, player);
            let at = app.world().get::<Position>(player).unwrap().0;
            if slips(&app) != was {
                match slips(&app) {
                    Slips::In => assert!(at.xz().distance(place.before) < SLIPS),
                    Slips::Out => assert!(at.xz().distance(place.before) < 0.02),
                    Slips::No => unreachable!("they are there"),
                }
                was = slips(&app);
            }
        }
        assert_eq!(was, Slips::Out);
        app.world_mut().get_mut::<Position>(player).unwrap().0.x += OUT + 0.05;
        step(&mut app, player);
        assert_eq!(slips(&app), Slips::No);
    }
}
