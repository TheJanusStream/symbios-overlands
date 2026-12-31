//! Those who fly (#2160): up and away when somebody comes near, round over the place,
//! and down again; and by air, not on foot, to the next spot of their day.
//!
//! No physics: a wing beats or is held still, and the path is a body steered through
//! the air at its kind's own speed, no harder than a bird turns. It ends on ground
//! their home's survey found, so nobody comes down in a well.

use bevy::prelude::*;
use symbios_avatar::anim::{Flight, FlightMode};

use super::kinds::Habit;
use super::mover::{Mover, Visitor, turned, yaw_of};
use super::round::Goal;
use super::ways::Ways;

/// How a kind goes through the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Flies {
    /// How fast (m/s).
    pub(super) speed: f32,
    /// How high over their home they circle, and how wide (m).
    pub(super) high: f32,
    pub(super) wide: f32,
    /// How they do it.
    pub(super) style: Style,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// Beats all the way, and holds its wings still on the way down.
    Beats,
    /// Beats up, and circles on still wings.
    Soars,
    /// Hangs in the air and flutters about in it: what has six legs.
    Flutters,
}

impl Flies {
    /// The same for a body `scale` times as large as its kind.
    fn at(self, scale: f32) -> Self {
        let far = scale.max(0.1).sqrt();
        Self {
            speed: self.speed * far,
            high: self.high * far,
            wide: self.wide * far,
            ..self
        }
    }
}

/// The air over a home.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sky {
    /// The middle of it, on its ground.
    pub(super) middle: Vec3,
    /// The top of the highest thing about there: a circle goes over it.
    pub(super) top: f32,
    /// How many times as large as its kind a body is.
    pub(super) scale: f32,
}

/// How long a take-off lasts, and how much of that the feet are still down (s).
const TAKES_OFF: f32 = 0.6;
const CROUCHES: f32 = 0.16;
/// How long it stays put after it came down (s).
const SETTLES: f32 = 0.7;
/// From here to the ground the wings brake (s): the engine's own time to contact.
const FLARES: f32 = 0.45;
/// How far it clears the highest thing under its circle (m).
const CLEARS: f32 = 2.5;
/// How far the next spot of the day has to be to go there by air (m).
const WORTH_IT: f32 = 5.0;
/// How far off somebody has to be from where it comes down, of how near it lets them.
const SAFE: f32 = 1.7;

/// Somebody's wings.
#[derive(Clone, Debug, Default)]
pub(super) struct Wings {
    aloft: Option<Aloft>,
    /// How long it still stays down after a landing (s).
    settles: f32,
    /// How long until it goes up, once it was startled (s).
    startled: Option<f32>,
    /// How long one that flutters still sits (s).
    sits: f32,
    /// How often it flew: no two rounds are the same.
    flights: u64,
}

#[derive(Clone, Debug)]
struct Aloft {
    at: Vec3,
    going: Vec3,
    since: f32,
    /// How long it still only circles (s), and which way round: 1 left, -1 right.
    circles: f32,
    side: f32,
    /// Where it comes down, and how long until it looks for another place (s).
    lands: Option<Vec2>,
    looks: f32,
    bank: f32,
    nose: f32,
}

/// How a body is in the air in one frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Posed {
    /// Its height, where it is not on the ground.
    pub(super) height: Option<f32>,
    pub(super) flight: Flight,
    /// How fast it goes up (m/s).
    pub(super) climbs: f32,
    /// Its nose up, and its left wing down (radians).
    pub(super) nose: f32,
    pub(super) bank: f32,
}

/// What there is to somebody who may fly, in one frame.
pub(super) struct Now<'a> {
    pub(super) dt: f32,
    pub(super) goal: &'a Goal,
    pub(super) habit: &'a Habit,
    pub(super) ways: &'a Ways,
    pub(super) sky: Sky,
    /// Everybody who could frighten it.
    pub(super) visitors: &'a [Visitor],
    /// A draw of its own for each thing asked of it, nought to one.
    pub(super) share: &'a dyn Fn(u64) -> f32,
    /// The height of the ground at a place, or of the water it floats on.
    pub(super) floor: &'a dyn Fn(Vec2) -> f32,
}

impl Now<'_> {
    /// Whether nobody stands too near to `place`.
    fn is_safe(&self, place: Vec2, times: f32) -> bool {
        self.visitors
            .iter()
            .all(|who| who.at.distance(place) > self.habit.wary * times)
    }

    /// Where it comes down: where the day has it if it can, or as far from whoever is
    /// there as its ground goes. One that flutters is content with any place about
    /// there.
    fn landing(&self, flies: Flies, share: &dyn Fn(u64) -> f32) -> Option<Vec2> {
        if flies.style == Style::Flutters {
            let off = Vec2::from_angle(std::f32::consts::TAU * share(10));
            return self
                .ways
                .near(self.goal.at + off * (0.3 + 0.7 * share(11)) * flies.wide)
                .filter(|place| self.is_safe(*place, SAFE));
        }
        if self.is_safe(self.goal.at, SAFE) {
            return Some(self.goal.at);
        }
        let far = self.ways.home.distance(self.goal.at).max(6.0);
        (0..12)
            .filter_map(|k| {
                let turn = std::f32::consts::TAU * (k as f32 + (self.share)(3)) / 12.0;
                let way = Vec2::new(turn.sin(), turn.cos());
                self.ways.near(self.ways.home + way * far)
            })
            .filter(|place| self.is_safe(*place, SAFE))
            .min_by(|a, b| {
                a.distance(self.goal.at)
                    .total_cmp(&b.distance(self.goal.at))
            })
    }
}

impl Wings {
    /// Where it stays while it is on its feet: one that flutters where it came down.
    pub(super) fn stays(goal: Goal, habit: &Habit, mover: &Mover) -> Goal {
        let flutters = habit
            .flies
            .is_some_and(|flies| flies.style == Style::Flutters);
        if !flutters || mover.at.distance(goal.at) > 12.0 {
            return goal;
        }
        Goal {
            at: mover.at,
            looks: None,
            ..goal
        }
    }

    /// Whether it is off the ground.
    pub(super) fn is_up(&self) -> bool {
        self.aloft.is_some()
    }

    /// The next frame: how it is held if it flies, or still stands as it came down;
    /// nothing where it goes on its feet.
    pub(super) fn go_on(&mut self, now: &Now, mover: &mut Mover) -> Option<Posed> {
        let flies = now.habit.flies?.at(now.sky.scale);
        if self.aloft.is_none() {
            if self.settles > 0.0 {
                self.settles -= now.dt;
                mover.rests(now.dt);
                return Some(Posed {
                    height: None,
                    flight: Flight::new(FlightMode::Land),
                    climbs: 0.0,
                    nose: 0.0,
                    bank: 0.0,
                });
            }
            self.aloft = self.leaves(now, mover, flies);
        }
        let share = {
            let flights = self.flights;
            move |of: u64| (now.share)(of + 16 * flights)
        };
        let aloft = self.aloft.as_mut()?;
        let posed = aloft.go_on(now, mover, flies, &share);
        if posed.is_none() {
            self.aloft = None;
            self.settles = if flies.style == Style::Flutters {
                0.2
            } else {
                SETTLES
            };
            self.sits = 1.0 + 4.0 * share(12);
            mover.rests(now.dt);
        }
        posed
    }

    /// Takes off if it has a reason to.
    fn leaves(&mut self, now: &Now, mover: &Mover, flies: Flies) -> Option<Aloft> {
        let habit = now.habit;
        let rests = matches!(
            now.goal.act,
            Some(super::round::Act::Sleep | super::round::Act::Away)
        );
        // A flock goes up as one: who comes near to where it stands frightens all. Not
        // those who have come down somewhere else since.
        let at_home = habit.together && mover.at.distance(now.goal.at) < 1.5;
        let near = now
            .visitors
            .iter()
            .filter(|who| {
                let near = habit.wary * who.haste();
                who.at.distance(mover.at) < near || (at_home && who.at.distance(now.goal.at) < near)
            })
            .min_by(|a, b| a.at.distance(mover.at).total_cmp(&b.at.distance(mover.at)))
            .filter(|_| habit.wary > 0.0 && !rests);
        let from = match (near, self.startled) {
            (Some(_), None) => {
                self.startled = Some(0.45 * (now.share)(1));
                return None;
            }
            (Some(who), Some(left)) => {
                self.startled = Some(left - now.dt);
                if left > 0.0 {
                    return None;
                }
                Some(who.at)
            }
            (None, _) => {
                self.startled = None;
                self.sits -= now.dt;
                let far = now.goal.at.distance(mover.at);
                let flits = flies.style == Style::Flutters && self.sits <= 0.0 && !rests;
                if !flits && far < WORTH_IT.min(2.0 * flies.wide) || !now.is_safe(now.goal.at, SAFE)
                {
                    return None;
                }
                None
            }
        };
        self.startled = None;
        self.flights += 1;
        let own = |of: u64| (now.share)(of + 16 * self.flights);
        let away = match from {
            Some(from) => (mover.at - from).normalize_or(Vec2::X),
            None => (now.goal.at - mover.at).normalize_or(Vec2::X),
        };
        // Not all to the same side.
        let away = Vec2::from_angle(0.9 * (own(4) - 0.5)).rotate(away);
        let circles = match from {
            _ if flies.style == Style::Flutters => 2.0 + 7.0 * own(5),
            Some(_) => 6.0 + 7.0 * own(5),
            // Mostly right over; now and then once round first.
            None if own(5) < 0.3 => 5.0,
            None => 0.0,
        };
        // The way round that begins by going off.
        let out = mover.at - now.sky.middle.xz();
        let side = if Vec2::new(out.y, -out.x).dot(away) < 0.0 {
            -1.0
        } else {
            1.0
        };
        Some(Aloft {
            at: Vec3::new(mover.at.x, (now.floor)(mover.at), mover.at.y),
            going: Vec3::new(away.x, 0.0, away.y) * 0.3 * flies.speed,
            since: 0.0,
            circles,
            side,
            lands: None,
            looks: 0.0,
            bank: 0.0,
            nose: 0.0,
        })
    }
}

impl Aloft {
    /// One step through the air; nothing once it is down.
    fn go_on(
        &mut self,
        now: &Now,
        mover: &mut Mover,
        flies: Flies,
        share: &dyn Fn(u64) -> f32,
    ) -> Option<Posed> {
        let dt = now.dt;
        self.since += dt;
        self.circles -= dt;
        self.looks -= dt;
        let place = self.at.xz();
        let floor = (now.floor)(place);
        if self.since < CROUCHES {
            mover.rests(dt);
            return Some(self.posed(flies, None, floor));
        }
        if let Some(lands) = self.lands
            && now.habit.wary > 0.0
            && !now.is_safe(lands, 1.1)
        {
            // Somebody walked in under it.
            self.lands = None;
            self.circles = 3.0 + 3.0 * share(6);
        }
        if self.circles <= 0.0 && self.looks <= 0.0 {
            self.looks = 1.0;
            self.lands = now.landing(flies, share);
        }
        let flutter = if flies.style == Style::Flutters {
            let t = self.since * (5.0 + 2.0 * share(7));
            Vec3::new((t * 0.61).sin(), 0.8 * t.sin(), (t * 0.47).cos()) * 0.45 * flies.speed
        } else {
            Vec3::ZERO
        };
        let (wanted, down) = match self.lands {
            Some(lands) => {
                let off = lands - place;
                let far = off.length();
                let high = self.at.y - floor;
                // Down a slope that ends where it lands, and over what is between.
                let slope = (0.5 * (far - 0.3)).clamp(0.0, flies.high);
                let speed = flies.speed.min(0.5 + 0.9 * far);
                let climbs = (1.4 * (slope - high)).clamp(-0.55 * flies.speed, 0.5 * flies.speed);
                let climbs = if far < 0.5 { climbs.min(-0.45) } else { climbs };
                let level = off.normalize_or_zero() * speed;
                (
                    Vec3::new(level.x, climbs, level.y)
                        + flutter * (0.6 * far).clamp(0.0, 1.0) * high.clamp(0.0, 1.0),
                    (climbs < 0.0).then(|| high / (-climbs).max(0.2)),
                )
            }
            None => {
                let wide = flies.wide * (0.75 + 0.5 * share(8));
                let flutters = flies.style == Style::Flutters;
                // One that flutters is never far from the flowers of its day.
                let middle = if flutters {
                    now.goal.at
                } else {
                    now.sky.middle.xz()
                };
                let out = place - middle;
                let far = out.length();
                let out = out.normalize_or(Vec2::X);
                let round = Vec2::new(out.y, -out.x) * self.side;
                let level = (round + out * (2.0 * (wide - far) / wide).clamp(-1.6, 1.6))
                    .normalize_or_zero();
                let high = flies.high * (0.85 + 0.4 * share(9));
                let high = if flutters {
                    floor + high
                } else {
                    (now.sky.middle.y + high).max(now.sky.top + CLEARS)
                };
                let climbs =
                    (0.9 * (high - self.at.y)).clamp(-0.4 * flies.speed, 0.6 * flies.speed);
                let level = level * flies.speed;
                (Vec3::new(level.x, climbs, level.y) + flutter, None)
            }
        };
        // It leaps, and then turns no harder than wings do.
        let most = if self.since < TAKES_OFF { 3.2 } else { 1.7 } * flies.speed;
        self.going += (wanted - self.going).clamp_length_max(most * dt);
        self.at += self.going * dt;
        let place = self.at.xz();
        let floor = (now.floor)(place);
        let lands = self.lands.is_some_and(|lands| lands.distance(place) < 0.6);
        if self.at.y <= floor + 0.03 {
            self.at.y = floor;
            if lands {
                mover.set(place, mover.facing, Vec2::ZERO, 0.0);
                return None;
            }
            self.going.y = self.going.y.max(0.3);
        }
        let level = self.going.xz();
        let speed = level.length();
        let left = if speed > 0.12 * flies.speed {
            turned(mover.facing, yaw_of(level))
        } else {
            0.0
        };
        let step = (left * (1.0 - (-7.0 * dt).exp())).clamp(-5.0 * dt, 5.0 * dt);
        let turn = if dt > 0.0 { step / dt } else { 0.0 };
        mover.set(place, mover.facing + step, level, turn);
        let ease = 1.0 - (-5.0 * dt).exp();
        let (bank, nose) = if flies.style == Style::Flutters {
            (0.0, 0.0)
        } else {
            let braking = down.is_some_and(|contact| contact < FLARES);
            (
                (speed * turn / 9.81).atan().clamp(-0.9, 0.9),
                if braking {
                    0.3
                } else {
                    (0.7 * self.going.y.atan2(speed.max(0.4 * flies.speed))).clamp(-0.45, 0.6)
                },
            )
        };
        self.bank += (bank - self.bank) * ease;
        self.nose += (nose - self.nose) * ease;
        Some(self.posed(flies, down, floor))
    }

    fn posed(&self, flies: Flies, down: Option<f32>, floor: f32) -> Posed {
        let mode = if self.since < TAKES_OFF {
            FlightMode::Takeoff
        } else if down.is_some_and(|contact| contact < FLARES) {
            FlightMode::Flare
        } else if flies.style == Style::Flutters {
            FlightMode::Flap
        } else if self.going.y < -0.12 * flies.speed {
            FlightMode::Glide
        } else if flies.style == Style::Soars && self.going.y < 0.12 * flies.speed {
            FlightMode::Soar
        } else {
            FlightMode::Flap
        };
        let mut flight = Flight::new(mode);
        flight.contact = down;
        Posed {
            height: Some(self.at.y.max(floor)),
            flight,
            climbs: self.going.y,
            nose: self.nose,
            bank: self.bank,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::kinds;
    use super::super::round::Act;
    use super::super::ways::{On, Survey};
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn field() -> Ways {
        let mut survey = Survey::begin(Vec2::ZERO, 24.0);
        while !survey.go_on(5000, |at| {
            Some((0.0, if at.x < -8.0 { On::Water } else { On::Land }))
        }) {}
        survey.done().unwrap()
    }

    struct Seen {
        highest: f32,
        fastest: f32,
        /// How long it was off the ground (s).
        up: f32,
        landed: usize,
    }

    /// Lets one `who` go on for `seconds` with `visitors` about.
    fn watch(
        who: &str,
        (wings, mover): (&mut Wings, &mut Mover),
        goal: &Goal,
        visitors: &[Vec2],
        seconds: f32,
    ) -> Seen {
        let ways = field();
        let habit = kinds::habit_of(who).expect("known");
        let sky = Sky {
            middle: Vec3::ZERO,
            top: 0.0,
            scale: 1.0,
        };
        let mut seen = Seen {
            highest: 0.0,
            fastest: 0.0,
            up: 0.0,
            landed: 0,
        };
        let mut high = 0.0;
        for _ in 0..(seconds / DT) as usize {
            let was = Vec3::new(mover.at.x, high, mover.at.y);
            let up = wings.is_up();
            let visitors: Vec<Visitor> = visitors
                .iter()
                .map(|at| Visitor {
                    at: *at,
                    far: at.distance(mover.at),
                    speed: 1.4,
                })
                .collect();
            let now = Now {
                dt: DT,
                goal,
                habit: &habit,
                ways: &ways,
                sky,
                visitors: &visitors,
                share: &|of| super::super::round::share(5, [21, of, 0]),
                floor: &|_| 0.0,
            };
            let posed = wings.go_on(&now, mover);
            high = posed.and_then(|posed| posed.height).unwrap_or(0.0);
            assert!(high >= 0.0 && ways.near(mover.at).is_some());
            let is = Vec3::new(mover.at.x, high, mover.at.y);
            seen.highest = seen.highest.max(high);
            seen.fastest = seen.fastest.max(is.distance(was) / DT);
            seen.up += if wings.is_up() { DT } else { 0.0 };
            seen.landed += usize::from(up && !wings.is_up());
        }
        seen
    }

    fn day(at: Vec2) -> Goal {
        Goal {
            at,
            looks: None,
            act: Some(Act::Graze),
        }
    }

    /// Whoever walks in among birds sends them up over their heads, and they come down
    /// when it is safe: where they were once nobody is there any more.
    #[test]
    fn birds_fly_up_and_come_down_again() {
        for who in [
            "songbird",
            "raven",
            "duck",
            "flamingo",
            "golden eagle",
            "parrot",
        ] {
            let flies = kinds::habit_of(who).unwrap().flies.expect("flies");
            let goal = day(Vec2::new(2.0, 1.0));
            let (mut wings, mut mover) = (Wings::default(), Mover::at(&goal, 0.0));
            let calm = watch(who, (&mut wings, &mut mover), &goal, &[], 5.0);
            assert_eq!(calm.up, 0.0, "{who}: nobody is there");
            let there = [Vec2::new(3.5, 1.0)];
            let off = watch(who, (&mut wings, &mut mover), &goal, &there, 5.0);
            assert!(off.up > 3.5, "{who}: {} s", off.up);
            assert!(off.highest > 0.6 * flies.high, "{who}: {} m", off.highest);
            assert!(
                off.fastest < 1.5 * flies.speed,
                "{who}: {} m/s",
                off.fastest
            );
            let back = watch(who, (&mut wings, &mut mover), &goal, &[], 40.0);
            assert_eq!(back.landed, 1, "{who}: {} s up", back.up);
            assert!(mover.at.distance(goal.at) < 1.0, "{who}: {}", mover.at);
        }
    }

    /// While somebody stays, it comes down somewhere else, or not at all.
    #[test]
    fn nobody_lands_at_somebodys_feet() {
        let goal = day(Vec2::ZERO);
        for who in ["songbird", "raven", "swan"] {
            let (mut wings, mut mover) = (Wings::default(), Mover::at(&goal, 0.0));
            let there = [Vec2::new(1.0, 0.0)];
            watch(who, (&mut wings, &mut mover), &goal, &there, 60.0);
            let near = kinds::habit_of(who).unwrap().wary;
            let far = mover.at.distance(there[0]);
            assert!(wings.is_up() || far > near, "{who}: {far} m off");
        }
    }

    /// To the next spot of the day it goes by air, and what is near on foot; and what
    /// has no wings to speak of stays down.
    #[test]
    fn a_flock_flies_to_its_next_spot() {
        for who in ["songbird", "goose", "raven"] {
            assert!(kinds::habit_of(who).unwrap().flies.is_some(), "{who}");
            let mut mover = Mover::at(&day(Vec2::ZERO), 0.0);
            let (mut wings, goal) = (Wings::default(), day(Vec2::new(-6.0, 14.0)));
            let seen = watch(who, (&mut wings, &mut mover), &goal, &[], 40.0);
            assert_eq!(seen.landed, 1, "{who}: {} s up", seen.up);
            assert!(mover.at.distance(goal.at) < 0.8, "{who}: {}", mover.at);
            let near = day(goal.at + Vec2::X);
            let seen = watch(who, (&mut wings, &mut mover), &near, &[], 5.0);
            assert_eq!(seen.up, 0.0, "{who}");
        }
        for who in ["hen", "penguin", "cow"] {
            assert!(kinds::habit_of(who).unwrap().flies.is_none(), "{who}");
        }
    }

    /// A flock whose place somebody stands at comes down elsewhere and stays there: it
    /// is not frightened by them over and over.
    #[test]
    fn a_flock_settles_somewhere_else() {
        for who in ["songbird", "raven", "duck", "flamingo", "parrot"] {
            let goal = day(Vec2::new(2.0, 1.0));
            let (mut wings, mut mover) = (Wings::default(), Mover::at(&goal, 0.0));
            let seen = watch(
                who,
                (&mut wings, &mut mover),
                &goal,
                &[goal.at + Vec2::new(1.5, 0.0)],
                180.0,
            );
            assert!(seen.landed <= 2, "{who} came down {} times", seen.landed);
        }
    }

    /// A butterfly is in the air more than on the ground, low and never far off.
    #[test]
    fn a_butterfly_flits_about() {
        let goal = day(Vec2::new(3.0, -4.0));
        let (mut wings, mut mover) = (Wings::default(), Mover::at(&goal, 0.0));
        for _ in 0..6 {
            let seen = watch("butterfly", (&mut wings, &mut mover), &goal, &[], 20.0);
            assert!((9.0..19.0).contains(&seen.up), "{} s up", seen.up);
            assert!(seen.highest < 3.0 && mover.at.distance(goal.at) < 7.0);
        }
    }
}
