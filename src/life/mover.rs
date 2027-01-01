//! How one gets from where they are to where the day has them (#2160).
//!
//! The day says where somebody should be; this has them walk there as a body does,
//! with a pace, a turn and a start. So whoever comes late to a world, or was chased
//! off, falls in with the day by walking, and two visitors see the same sheep within a
//! step of each other. What happens because of a visitor - a deer that runs, a dog
//! that comes - each visitor's machine works out for itself, and since all of them see
//! the same visitors they come to much the same.

use bevy::prelude::*;

use super::kinds::Habit;
use super::round::{Act, Goal};
use super::ways::Ways;

/// Farther than this from where they should be, somebody is set there at once: nobody
/// watched them that long (m).
const LOST: f32 = 45.0;

/// Farther than this from it they find their own way there (m).
const ASTRAY: f32 = 5.0;

/// Farther than this from it, they look whether anything stands between: nearer, they
/// go straight there (m).
const BLIND: f32 = 1.6;

/// Nearer than this to where somebody belongs who minds nobody, a visitor has their
/// place, and they stay beside it (m).
const TAKEN: f32 = 1.0;

/// How near one has to stay whom somebody came to meet (m).
const NEAR_ENOUGH: f32 = 14.0;

/// Whoever is near: where, how far, and how fast they go.
#[derive(Clone, Copy, Debug)]
pub(super) struct Visitor {
    pub(super) at: Vec2,
    pub(super) far: f32,
    pub(super) speed: f32,
}

impl Visitor {
    /// How much nearer somebody who creeps comes than one who walks, and one who runs
    /// not even that.
    pub(super) fn haste(&self) -> f32 {
        (0.55 + 0.15 * self.speed).clamp(0.55, 1.15)
    }
}

/// What has taken somebody out of their day.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mood {
    Day,
    /// Runs, and is calm again so many seconds after there is nobody to run from.
    Flees {
        calm: f32,
    },
    /// Is with a visitor, for as many seconds more, if they stay so near.
    Meets {
        left: f32,
        within: f32,
        /// How near they come, where they do: to a hand that strokes them (m).
        by: Option<f32>,
    },
}

/// Somebody on their feet.
#[derive(Clone, Debug)]
pub(super) struct Mover {
    pub(super) at: Vec2,
    /// The yaw that carries +Z onto the way they face.
    pub(super) facing: f32,
    /// How they moved in the last step (m/s, rad/s).
    pub(super) velocity: Vec2,
    pub(super) turn: f32,
    mood: Mood,
    /// A way of their own, and the point of it they are going to.
    way: Vec<Vec2>,
    next: usize,
    /// How long until they look for another, or meet somebody again (s).
    patience: f32,
    shy_of: f32,
}

/// The yaw that faces along `way`.
pub(super) fn yaw_of(way: Vec2) -> f32 {
    way.x.atan2(way.y)
}

/// How far it is from facing `from` to facing `to`, the short way round.
pub(super) fn turned(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Mover {
    /// Somebody who has been where the day has them all along.
    pub(super) fn at(goal: &Goal, facing: f32) -> Self {
        Self {
            at: goal.at,
            facing: goal.looks.map_or(facing, yaw_of),
            velocity: Vec2::ZERO,
            turn: 0.0,
            mood: Mood::Day,
            way: Vec::new(),
            next: 0,
            patience: 0.0,
            shy_of: 0.0,
        }
    }

    /// Sets them down where something else than their feet has brought them (see
    /// [`super::wings`]).
    pub(super) fn set(&mut self, at: Vec2, facing: f32, velocity: Vec2, turn: f32) {
        (self.at, self.facing) = (at, facing);
        (self.velocity, self.turn) = (velocity, turn);
        self.way.clear();
        self.mood = Mood::Day;
    }

    /// Stays where they are for `dt` seconds.
    pub(super) fn rests(&mut self, dt: f32) {
        self.halt(dt);
    }

    /// One step of `dt` seconds towards `goal`, minding `visitor`; what they do now,
    /// if they stand.
    pub(super) fn step(
        &mut self,
        dt: f32,
        goal: &Goal,
        (habit, tall): (&Habit, f32),
        ways: &Ways,
        visitor: Option<Visitor>,
    ) -> Option<Act> {
        self.patience -= dt;
        self.shy_of -= dt;
        self.mood_of(dt, goal, habit, visitor);
        match (self.mood, visitor) {
            (Mood::Flees { .. }, visitor) => {
                self.flee(ways, visitor, habit);
                let speed = if habit.wary > 0.0 {
                    habit.run
                } else {
                    habit.pace
                };
                let there = self.follow(dt, speed, tall);
                if there && let Some(visitor) = visitor {
                    self.face(dt, visitor.at - self.at, tall);
                }
                there.then_some(Act::Stand)
            }
            (Mood::Meets { by, .. }, Some(visitor)) => {
                let off = self.at - visitor.at;
                let (near, slack) = by.map_or((1.3 + 0.4 * tall, 0.5), |by| (by, 0.12));
                if (habit.greets || by.is_some()) && off.length() > near + slack {
                    let place = visitor.at + off.normalize_or(Vec2::X) * near;
                    self.go(ways, place, 0.6);
                    // From far off they run.
                    let haste = (0.55 * off.length()).min(habit.run);
                    self.follow(dt, haste.max(habit.pace * 2.2), tall);
                    return None;
                }
                self.halt(dt);
                self.face(dt, -off, tall);
                Some(Act::Talk)
            }
            _ => self.keep_to(dt, goal, habit, tall, ways, visitor),
        }
    }

    fn mood_of(&mut self, dt: f32, goal: &Goal, habit: &Habit, visitor: Option<Visitor>) {
        let sits = matches!(goal.act, Some(Act::Seat(_) | Act::Away | Act::Sleep));
        // Whoever minds nobody steps aside for somebody who walks into them.
        let near = if habit.wary > 0.0 { habit.wary } else { 0.7 };
        let far = visitor.map_or(f32::MAX, |visitor| visitor.far);
        let near = near * visitor.map_or(1.0, |visitor| visitor.haste());
        self.mood = match self.mood {
            Mood::Flees { calm } => {
                let calm = if far > near * 1.9 { calm - dt } else { 4.0 };
                if calm > 0.0 {
                    Mood::Flees { calm }
                } else {
                    self.way.clear();
                    Mood::Day
                }
            }
            Mood::Meets { left, within, by } => {
                if left - dt > 0.0 && far < within && visitor.is_some_and(|who| who.speed < 4.0) {
                    Mood::Meets {
                        left: left - dt,
                        within,
                        by,
                    }
                } else {
                    self.shy_of = 45.0;
                    self.way.clear();
                    Mood::Day
                }
            }
            Mood::Day if far < near && !sits => {
                self.way.clear();
                self.patience = 0.0;
                Mood::Flees {
                    calm: if habit.wary > 0.0 { 5.0 } else { 0.6 },
                }
            }
            Mood::Day if self.shy_of <= 0.0 && !sits => {
                let meets = if habit.greets {
                    far < 11.0
                } else {
                    // People turn to somebody who has stopped before them.
                    habit.talks > 0.0
                        && far < 2.8
                        && visitor.is_some_and(|visitor| visitor.speed < 0.4)
                };
                if meets {
                    self.way.clear();
                    Mood::Meets {
                        left: 16.0,
                        within: NEAR_ENOUGH,
                        by: None,
                    }
                } else {
                    Mood::Day
                }
            }
            Mood::Day => Mood::Day,
        };
    }

    /// Goes where the day has them.
    fn keep_to(
        &mut self,
        dt: f32,
        goal: &Goal,
        habit: &Habit,
        tall: f32,
        ways: &Ways,
        visitor: Option<Visitor>,
    ) -> Option<Act> {
        let off = goal.at - self.at;
        let far = off.length();
        if far > LOST {
            let shy_of = self.shy_of;
            *self = Self::at(goal, self.facing);
            self.shy_of = shy_of;
            return goal.act;
        }
        // Not back to where somebody they ran from still stands.
        let kept_off = habit.wary > 0.0
            && far > ASTRAY
            && visitor.is_some_and(|who| who.at.distance(goal.at) < habit.wary * 1.8);
        // Nor into whoever stands where they belong.
        let taken = habit.wary <= 0.0
            && far > 0.3
            && visitor.is_some_and(|who| who.speed < 0.4 && who.at.distance(goal.at) < TAKEN);
        if kept_off || taken {
            self.halt(dt);
            return Some(habit.usual());
        }
        // A wall may have come between while they were out of their day.
        let astray = far > ASTRAY || (far > BLIND && !ways.is_clear(self.at, goal.at));
        if astray || !self.way.is_empty() {
            if self
                .way
                .last()
                .is_none_or(|end| end.distance(goal.at) > 3.0)
            {
                self.go(ways, goal.at, 1.0);
            }
            if !self.follow(dt, habit.pace * 1.7, tall) {
                return None;
            }
            self.way.clear();
            return None;
        }
        if far > 0.06 {
            // As fast as they are behind: about their own pace while they walk with
            // the day.
            let speed = (far * 1.7).min(habit.pace * 1.7);
            self.walk(dt, off, speed, tall);
            // Already there, for all but the last step.
            return goal.act.filter(|_| far < 0.12);
        }
        self.halt(dt);
        if let Some(looks) = goal.looks {
            self.face(dt, looks, tall);
        }
        goal.act
    }

    /// Takes the way to `place`, unless one was looked for a moment ago.
    fn go(&mut self, ways: &Ways, place: Vec2, patience: f32) {
        if self.patience > 0.0 {
            return;
        }
        self.patience = patience;
        self.way = ways.way(self.at, place, false);
        self.next = 1;
    }

    /// Finds somewhere to run from `visitor` to.
    fn flee(&mut self, ways: &Ways, visitor: Option<Visitor>, habit: &Habit) {
        let Some(visitor) = visitor else { return };
        let arrived = self.next >= self.way.len();
        if self.patience > 0.0 || (!arrived && visitor.far > habit.wary) {
            return;
        }
        let far = if habit.wary > 0.0 {
            habit.wary * 1.6 + 3.0
        } else {
            1.6
        };
        let away = yaw_of(self.at - visitor.at);
        let best = (-4..=4)
            .map(|k| {
                let turn = away + k as f32 * 0.45;
                let way = Vec2::new(turn.sin(), turn.cos());
                (0.12 * (k as f32).abs(), self.at + way * far)
            })
            .flat_map(|(cost, place)| [(cost, place), (cost + 0.5, self.at.lerp(place, 0.5))])
            .filter(|(_, place)| ways.holds(*place))
            .map(|(cost, place)| {
                let blocked = if ways.is_clear(self.at, place) {
                    0.0
                } else {
                    0.8
                };
                (cost + blocked - place.distance(visitor.at) / far, place)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        self.patience = 0.0;
        if let Some((_, place)) = best {
            self.go(ways, place, 0.7);
        }
        self.patience = 0.7;
    }

    /// Goes on along their own way; whether they are at the end of it.
    fn follow(&mut self, dt: f32, speed: f32, tall: f32) -> bool {
        while let Some(&point) = self.way.get(self.next) {
            let last = self.next + 1 == self.way.len();
            let off = point - self.at;
            if off.length() > if last { 0.15 } else { 0.5 } {
                let speed = if last {
                    speed.min(0.3 + 2.0 * off.length())
                } else {
                    speed
                };
                self.walk(dt, off, speed, tall);
                return false;
            }
            self.next += 1;
        }
        self.halt(dt);
        true
    }

    /// One step along `off`, turning towards it: who faces another way turns first.
    fn walk(&mut self, dt: f32, off: Vec2, speed: f32, tall: f32) {
        let left = turned(self.facing, yaw_of(off)).abs();
        self.face(dt, off, tall);
        let ahead = left.cos().max(0.0);
        let wanted = off.normalize_or_zero() * speed * ahead * ahead;
        // They gather speed, and stop sooner.
        let most = (2.0 + 2.5 * speed) * dt;
        let change = wanted - self.velocity;
        self.velocity += change.clamp_length_max(most);
        let step = self.velocity * dt;
        self.at += step.clamp_length_max(off.length());
    }

    fn halt(&mut self, dt: f32) {
        self.velocity = self
            .velocity
            .clamp_length_max((self.velocity.length() - 7.0 * dt).max(0.0));
        self.at += self.velocity * dt;
        self.turn = 0.0;
    }

    fn face(&mut self, dt: f32, way: Vec2, tall: f32) {
        if way.length_squared() < 1e-6 {
            return;
        }
        let left = turned(self.facing, yaw_of(way));
        // A mouse is round in a blink, an elephant is not.
        let most =
            (2.6 / tall.max(0.1).sqrt()).clamp(1.1, 6.0) * (1.0 + 0.25 * self.velocity.length());
        let step = (left * (1.0 - (-6.0 * dt).exp())).clamp(-most * dt, most * dt);
        self.facing += step;
        self.turn = if dt > 0.0 { step / dt } else { 0.0 };
    }

    /// Has them turn to whoever is near for `left` seconds, if those stay `within` so
    /// many metres; those who come to meet one, come, and to `by` so many metres
    /// whoever is given them.
    pub(super) fn turns_to(&mut self, left: f32, within: f32, by: Option<f32>) {
        let more = match self.mood {
            Mood::Meets { left, .. } => left,
            _ => {
                self.way.clear();
                self.patience = 0.0;
                0.0
            }
        };
        self.mood = Mood::Meets {
            left: left.max(more),
            within,
            by,
        };
    }

    /// Whether they are with a visitor.
    pub(super) fn meets(&self) -> bool {
        matches!(self.mood, Mood::Meets { .. })
    }

    /// Whether they run from one.
    pub(super) fn flees(&self) -> bool {
        matches!(self.mood, Mood::Flees { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::super::kinds;
    use super::super::ways::{On, Survey};
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn field() -> Ways {
        let mut survey = Survey::begin(Vec2::ZERO, 30.0);
        while !survey.go_on(5000, |at| (at.x < 25.0).then_some((0.0, On::Land))) {}
        survey.done().unwrap()
    }

    fn goal(at: Vec2) -> Goal {
        Goal {
            at,
            looks: Some(Vec2::X),
            act: Some(Act::Graze),
        }
    }

    /// Somebody who comes near sends a deer off, and it is back at its day when they
    /// have gone; a tortoise does not mind them.
    #[test]
    fn a_deer_runs_and_comes_back() {
        let ways = field();
        let deer = kinds::habit_of("red deer").unwrap();
        let goal = goal(Vec2::ZERO);
        let mut mover = Mover::at(&goal, 0.0);
        let stands = Vec2::new(6.0, 0.0);
        let near = |mover: &Mover| {
            Some(Visitor {
                at: stands,
                far: mover.at.distance(stands),
                speed: 1.4,
            })
        };
        for _ in 0..(6.0 / DT) as usize {
            let visitor = near(&mover);
            mover.step(DT, &goal, (&deer, 1.2), &ways, visitor);
            assert!(ways.near(mover.at).unwrap().distance(mover.at) < 1.0);
        }
        assert!(
            mover.flees() && mover.at.distance(stands) > 14.0,
            "{mover:?}"
        );
        for _ in 0..(60.0 / DT) as usize {
            mover.step(DT, &goal, (&deer, 1.2), &ways, None);
        }
        assert!(!mover.flees() && mover.at.distance(Vec2::ZERO) < 0.1);
        let tortoise = kinds::habit_of("tortoise").unwrap();
        let mut mover = Mover::at(&goal, 0.0);
        let visitor = Some(Visitor {
            at: Vec2::new(1.0, 0.0),
            far: 1.0,
            speed: 0.0,
        });
        assert_eq!(
            mover.step(DT, &goal, (&tortoise, 0.4), &ways, visitor),
            Some(Act::Graze)
        );
    }

    /// Nobody goes home through a wall, however near it is.
    #[test]
    fn nobody_goes_home_through_a_wall() {
        let mut survey = Survey::begin(Vec2::ZERO, 12.0);
        while !survey.go_on(5000, |at| {
            let wall = (at.x - 2.0).abs() < 0.8 && at.y < 5.0;
            (!wall).then_some((0.0, On::Land))
        }) {}
        let ways = survey.done().unwrap();
        let cow = kinds::habit_of("cow").unwrap();
        let mut mover = Mover::at(&goal(Vec2::new(4.0, 0.0)), 0.0);
        let goal = goal(Vec2::ZERO);
        for _ in 0..(40.0 / DT) as usize {
            mover.step(DT, &goal, (&cow, 1.4), &ways, None);
            let nearest = ways.near(mover.at).unwrap();
            assert!(nearest.distance(mover.at) < 0.8, "in the wall: {mover:?}");
        }
        assert!(mover.at.distance(goal.at) < 0.1, "{mover:?}");
    }

    /// Whoever minds nobody steps aside once for a visitor who stands where they
    /// belong, and does not tread to and fro before them.
    #[test]
    fn one_gives_up_a_place_that_is_taken() {
        let ways = field();
        let goal = goal(Vec2::ZERO);
        for who in ["elephant", "tortoise"] {
            let habit = kinds::habit_of(who).unwrap();
            let mut mover = Mover::at(&goal, 0.0);
            let stands = Vec2::new(0.2, 0.1);
            let mut aside = 0;
            for _ in 0..(40.0 / DT) as usize {
                let was = mover.flees();
                let visitor = Some(Visitor {
                    at: stands,
                    far: mover.at.distance(stands),
                    speed: 0.0,
                });
                mover.step(DT, &goal, (&habit, 1.0), &ways, visitor);
                aside += usize::from(mover.flees() && !was);
            }
            assert_eq!(aside, 1, "{who}");
        }
    }

    /// A dog comes up to a visitor and looks at them; nobody is moved faster than they
    /// run, nor turned like a top.
    #[test]
    fn a_dog_comes_to_a_visitor() {
        let ways = field();
        let dog = kinds::habit_of("retriever").unwrap();
        let goal = goal(Vec2::ZERO);
        let mut mover = Mover::at(&goal, 0.0);
        let stands = Vec2::new(-8.0, 5.0);
        let mut met = false;
        for _ in 0..(9.0 / DT) as usize {
            let before = mover.clone();
            let visitor = Some(Visitor {
                at: stands,
                far: mover.at.distance(stands),
                speed: 0.0,
            });
            met |= mover.step(DT, &goal, (&dog, 0.6), &ways, visitor) == Some(Act::Talk);
            assert!(mover.at.distance(before.at) <= dog.run * DT + 1e-3);
            assert!(turned(before.facing, mover.facing).abs() < 9.0 * DT);
        }
        assert!(met && mover.meets());
        let far = mover.at.distance(stands);
        assert!((1.0..2.6).contains(&far), "{far}");
        assert!(turned(mover.facing, yaw_of(stands - mover.at)).abs() < 0.2);
    }
}
