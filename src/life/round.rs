//! What each of them does all day (#2160): a function of the piece, the ground and
//! the time, and of nothing else.
//!
//! A day is cut into **stretches**. At the start of one they go somewhere - a herd all
//! together, a cat by itself, two people to where they will stand and talk - and
//! spend the rest of it there, moving a few steps at a time. Which place it is and
//! what they do there is drawn from the piece's seed and the stretch's number, so any
//! moment can be asked for by itself: whoever comes into the world now sees what
//! everybody else in it sees, and nothing is sent.

use bevy::prelude::*;

use super::kinds::Habit;
use super::ways::{Ways, along, length};

/// What somebody does where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Act {
    /// Stands about.
    Stand,
    /// Its head down in the grass.
    Graze,
    /// Sits as its kind does.
    Sit,
    /// Lies down.
    Lie,
    /// Sees to its coat or its feathers.
    Groom,
    /// Talks with whoever stands before them.
    Talk,
    /// Sits on the seat of this number.
    Seat(usize),
    /// Asleep, in the dark.
    Sleep,
    /// Not there: people who are at home by night.
    Away,
}

impl Act {
    /// What it is called where somebody is told of it.
    pub(super) fn word(self) -> &'static str {
        match self {
            Act::Stand => "standing",
            Act::Graze => "feeding",
            Act::Sit => "sitting",
            Act::Lie => "lying",
            Act::Groom => "grooming",
            Act::Talk => "talking",
            Act::Seat(_) => "on_a_seat",
            Act::Sleep => "asleep",
            Act::Away => "at_home",
        }
    }
}

/// A place one can sit, as the round knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SeatAt {
    /// Where one stands before sitting down.
    pub(super) before: Vec2,
    /// Which way one looks, sitting.
    pub(super) looks: Vec2,
}

/// The day of one piece of inhabitants.
#[derive(Clone, Debug)]
pub(super) struct Round {
    habit: Habit,
    seed: u64,
    count: usize,
    spots: Vec<Vec2>,
    seats: Vec<SeatAt>,
    /// How long they may be on their way to a place, and how long a stretch is (s).
    travel: f64,
    stretch: f64,
}

/// One going somewhere and staying there: from one change of place to the next.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Turn {
    /// Which it is, to know it by.
    pub(super) key: (i64, u32, bool),
    /// The way there, from where they were.
    pub(super) way: Vec<Vec2>,
    /// When they set out (s).
    pub(super) starts: f64,
    pub(super) act: Act,
    /// Which way they look when they are there; the way they came if none.
    pub(super) looks: Option<Vec2>,
}

/// Where the round has somebody at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Goal {
    pub(super) at: Vec2,
    /// Which way they go or look.
    pub(super) looks: Option<Vec2>,
    /// What they do, once they are there.
    pub(super) act: Option<Act>,
}

/// Draws from a seed by what they are for: the same numbers, the same draw.
pub(super) fn draw(seed: u64, of: [u64; 3]) -> u64 {
    let mut h = seed ^ 0x9E37_79B9_7F4A_7C15;
    for own in of {
        h ^= own.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
    }
    h
}

/// A draw as a share, nought to one.
pub(super) fn share(seed: u64, of: [u64; 3]) -> f32 {
    (draw(seed, of) >> 40) as f32 / (1u64 << 24) as f32
}

/// What a draw is for, so that no two read the same number.
mod of {
    pub(super) const SPOT: u64 = 1;
    pub(super) const PLACE: u64 = 2;
    pub(super) const ACT: u64 = 3;
    pub(super) const WHEN: u64 = 4;
    pub(super) const LOOK: u64 = 5;
    pub(super) const PAIR: u64 = 6;
    pub(super) const SEAT: u64 = 7;
    pub(super) const NIGHT: u64 = 8;
}

/// How much longer a way is than the crow flies, allowed for.
const DETOUR: f32 = 1.35;

/// The turn from one place round a spot to the next, by which no two of any number
/// come to lie side by side.
const GOLDEN: f32 = 2.399_963;

/// How far before the place before a seat one comes to it from (m).
const STEP_OFF: f32 = 0.6;

/// How far from a spot its `member` stands who comes there alone: others may have
/// come there too (m).
fn apart(member: usize) -> f32 {
    0.9 + 0.35 * (member as f32).sqrt()
}

/// Where one comes to a seat from whose sitters stand at `place` and look to `looks`:
/// the nearest ground before it that somebody walks on; none where that is far off.
pub(super) fn before(ways: &Ways, place: Vec2, looks: Vec2) -> Option<Vec2> {
    let step = place + looks * STEP_OFF;
    ways.near(step).filter(|by| by.distance(step) < 1.5)
}

impl Round {
    /// The day of `count` who live as `habit` says on the ground of `ways`, within
    /// `roam` metres.
    pub(super) fn new(
        habit: Habit,
        seed: u64,
        count: usize,
        roam: f32,
        ways: &Ways,
        seats: Vec<SeatAt>,
    ) -> Self {
        let most = ((roam * 0.6) as usize).clamp(3, 12);
        // Any place as good as another, but the same to everybody.
        let spots = ways.spots(most, habit.paths, |at| {
            share(seed, [of::SPOT, at as u64, 1 << 32])
        });
        let far = spots
            .iter()
            .flat_map(|a| spots.iter().map(move |b| a.distance(*b)))
            .fold(0.0, f32::max)
            + 2.0 * habit.spread;
        let travel = f64::from((far * DETOUR / habit.pace).clamp(4.0, 180.0));
        Self {
            stretch: travel + f64::from(habit.stay * habit.stays as f32),
            habit,
            seed,
            count,
            spots,
            seats,
            travel,
        }
    }

    pub(super) fn habit(&self) -> &Habit {
        &self.habit
    }

    /// Which stretch it is for `member` at `time`, and which of its stays, with when
    /// that began.
    fn when(&self, member: usize, time: f64) -> (i64, u32, f64) {
        let m = member as u64;
        // A herd goes together, one a few steps after the other.
        let own = if self.habit.together {
            f64::from(share(self.seed, [of::WHEN, 0, 0])) * self.stretch
                - 5.0 * f64::from(share(self.seed, [of::WHEN, 1, m]))
        } else {
            // Two who talk keep the same time.
            f64::from(share(self.seed, [of::WHEN, 2, m / 2])) * self.stretch
        };
        let time = time + own;
        let k = (time / self.stretch).floor();
        let into = time - k * self.stretch;
        // The first stay begins with setting out, every other where the one before it
        // ends.
        let stay = f64::from(self.habit.stay);
        let last = f64::from(self.habit.stays.max(1) - 1);
        let sub = ((into - self.travel) / stay).floor().clamp(0.0, last);
        let began = if sub < 1.0 {
            0.0
        } else {
            self.travel + sub * stay
        };
        (k as i64, sub as u32, k * self.stretch + began - own)
    }

    /// Where `member` is and what they do in stay `sub` of stretch `k`.
    fn stands(&self, ways: &Ways, member: usize, k: i64, sub: u32) -> (Vec2, Act, Option<Vec2>) {
        let (m, k) = (member as u64, k as u64);
        let habit = &self.habit;
        let spot =
            |of: [u64; 3]| self.spots[(draw(self.seed, of) % self.spots.len() as u64) as usize];
        // Where the ground ends before their own place, they are nearer the middle, each
        // on their own side of it.
        let near = |middle: Vec2, place: Vec2| {
            (0..5)
                .map(|k| place.lerp(middle, k as f32 * 0.2))
                .find(|place| ways.holds(*place))
                .or_else(|| ways.near(place))
                .unwrap_or(place)
        };

        if habit.talks > 0.0 {
            // On a bench, if they sit this time.
            if member < self.seats.len() && share(self.seed, [of::SEAT, k, 1 + m]) < habit.sits {
                let seat = self.seat(member, k);
                let own = self.seats[seat];
                return (own.before, Act::Seat(seat), Some(own.looks));
            }
            // Two and two, unless one of them sits.
            let pair = m / 2;
            let other = member ^ 1;
            let sits = |m: usize| {
                m < self.seats.len() && share(self.seed, [of::SEAT, k, 1 + m as u64]) < habit.sits
            };
            if other < self.count
                && !sits(other)
                && share(self.seed, [of::PAIR, k, pair]) < habit.talks
            {
                // Beside whoever stands at the same spot by themselves.
                let round = pair as f32 * GOLDEN;
                let middle = spot([of::SPOT, k, 1000 + pair])
                    + Vec2::from_angle(round) * (1.4 + apart(member / 2));
                let turn = share(self.seed, [of::PAIR, k, 500 + pair]) * std::f32::consts::TAU;
                let side = if member.is_multiple_of(2) {
                    0.55
                } else {
                    -0.55
                };
                let off = Vec2::from_angle(turn) * side;
                if ways.holds(middle + off) && ways.holds(middle - off) {
                    return (middle + off, Act::Talk, Some(-off));
                }
            }
        }

        let middle = if habit.together {
            spot([of::SPOT, k, 0])
        } else {
            spot([of::SPOT, k, 1 + m])
        };
        // Each has a place of its own in the herd, so that no two want one.
        let own = if habit.together {
            self.in_herd(ways, middle, member, k)
        } else {
            middle + Vec2::from_angle(m as f32 * GOLDEN) * apart(member)
        };
        let step = share(self.seed, [of::PLACE, k ^ (u64::from(sub) << 40), 1 + m]);
        let turn = share(self.seed, [of::PLACE, k ^ (u64::from(sub) << 40), 1000 + m]);
        // No farther than half way to the next one's place.
        let most = if habit.together {
            (0.55 * habit.spread / (self.count.max(1) as f32).sqrt()).min(habit.step)
        } else {
            habit.step.min(0.4)
        };
        let step = Vec2::from_angle(turn * std::f32::consts::TAU) * step * most;

        // What takes long is done for the whole stretch, and what does not anew each
        // stay.
        let long = habit.act(share(self.seed, [of::ACT, k, 1 + m]));
        let (act, step) = if matches!(long, Act::Lie | Act::Sit) {
            (long, Vec2::ZERO)
        } else {
            let own = share(self.seed, [of::ACT, k ^ (u64::from(sub) << 40), 1000 + m]);
            match habit.act(own) {
                Act::Lie | Act::Sit => (habit.usual(), step),
                act => (act, step),
            }
        };
        let place = if habit.together && !ways.holds(own + step) {
            own
        } else {
            near(middle, own + step)
        };
        let looks = share(self.seed, [of::LOOK, k ^ (u64::from(sub) << 40), m]);
        let looks = (act != Act::Graze).then(|| Vec2::from_angle(looks * std::f32::consts::TAU));
        (place, act, looks)
    }

    /// Where `member` is in a herd that stands round `middle` in stretch `k`: they lie
    /// like the seeds of a sunflower, and where the ground ends, by a wall or a shore,
    /// the next ones go on where there is some.
    fn in_herd(&self, ways: &Ways, middle: Vec2, member: usize, k: u64) -> Vec2 {
        let turn = share(self.seed, [of::PLACE, k, 0]) * std::f32::consts::TAU;
        let count = self.count.max(1);
        let place = |of: usize| {
            let out = self.habit.spread * ((of as f32 + 0.5) / count as f32).sqrt();
            middle + Vec2::from_angle(turn + of as f32 * GOLDEN) * out
        };
        (0..20 * count)
            .map(place)
            .filter(|place| ways.holds(*place))
            .nth(member)
            .or_else(|| ways.near(place(member)))
            .unwrap_or(middle)
    }

    /// The seat `member` sits on in stretch `k`: one of a few that are theirs alone, or
    /// theirs and whose company they keep, who has the same stretches as they do. Others
    /// have theirs at other times, and may still sit there when these come.
    fn seat(&self, member: usize, k: u64) -> usize {
        let all = self.seats.len();
        let pairs = self.count.min(all).div_ceil(2).max(1);
        let (pair, each) = (member / 2, all / pairs);
        let own = if each < 2 {
            member
        } else {
            let first = draw(self.seed, [of::SEAT, k, 1000 + pair as u64]) as usize % each;
            pair * each + (first + member % 2) % each
        };
        let first = draw(self.seed, [of::SEAT, 0, 0]) as usize % all;
        (first + own) % all
    }

    /// Which turn `member` is at: what [`Turn::key`] is then.
    pub(super) fn key(&self, member: usize, time: f64, dark: bool) -> (i64, u32, bool) {
        if dark && !self.habit.nightly && !self.is_out(member) {
            return (0, 0, true);
        }
        let (k, sub, _) = self.when(member, time);
        (k, sub, false)
    }

    /// Whether `member`, who has a house to go to, is out by night all the same: they
    /// are so two by two.
    fn is_out(&self, member: usize) -> bool {
        self.habit.homely && share(self.seed, [of::NIGHT, 0, member as u64 / 2]) < 0.35
    }

    /// Where `member` is by night, and whether they are out at all.
    fn sleeps(&self, ways: &Ways, member: usize) -> (Vec2, Act, Option<Vec2>) {
        let m = member as u64;
        if self.habit.homely {
            return (self.spots[0], Act::Away, None);
        }
        let round = m as f32 * GOLDEN;
        let out = (self.habit.spread * 0.6).max(self.habit.step)
            * ((m as f32 + 0.5) / self.count.max(1) as f32).sqrt();
        let place = self.spots[0] + Vec2::from_angle(round) * out;
        let looks = share(self.seed, [of::NIGHT, 1, m]) * std::f32::consts::TAU;
        (
            ways.near(place).unwrap_or(place),
            Act::Sleep,
            Some(Vec2::from_angle(looks)),
        )
    }

    /// The way of somebody who goes nowhere in particular: `way`, or with a detour
    /// that has them walk for most of the time there is.
    fn stroll(&self, ways: &Ways, member: usize, k: i64, way: Vec<Vec2>) -> Vec<Vec2> {
        let (from, to) = (way[0], way[way.len() - 1]);
        let most = self.travel as f32 * self.habit.pace;
        let mut best = (length(&way), way);
        for of in 0..3 {
            let by = draw(
                self.seed,
                [of::SPOT, k as u64, 2000 + 3 * member as u64 + of],
            );
            let by = self.spots[(by % self.spots.len() as u64) as usize];
            // The way there and on is not shorter than the crow flies.
            let least = from.distance(by) + by.distance(to);
            if least > most || least < best.0 * 0.6 {
                continue;
            }
            let mut round = ways.way(from, by, true);
            round.extend(ways.way(by, to, true).into_iter().skip(1));
            let long = length(&round);
            if long > best.0 && long < 0.97 * most && round[round.len() - 1] == to {
                best = (long, round);
            }
        }
        best.1
    }

    /// What `member` is at now, or `last` where that is it still.
    pub(super) fn turn(
        &self,
        ways: &Ways,
        member: usize,
        time: f64,
        dark: bool,
        last: Option<Turn>,
    ) -> Turn {
        let key = self.key(member, time, dark);
        let asleep = key.2;
        let (k, sub, starts) = self.when(member, time);
        if let Some(last) = last
            && last.key == key
        {
            return last;
        }
        if asleep {
            let (place, act, looks) = self.sleeps(ways, member);
            return Turn {
                key,
                way: vec![place],
                starts: time,
                act,
                looks,
            };
        }
        let (to, act, looks) = self.stands(ways, member, k, sub);
        let (from, was, _) = if sub > 0 {
            self.stands(ways, member, k, sub - 1)
        } else {
            self.stands(ways, member, k - 1, self.habit.stays.max(1) - 1)
        };
        // To a seat and from it by the ground before it: right before a bench there is
        // no room for somebody to walk about in.
        let step = |act: Act, at: Vec2| match act {
            Act::Seat(seat) => self
                .seats
                .get(seat)
                .and_then(|own| before(ways, own.before, own.looks))
                .unwrap_or(at),
            _ => at,
        };
        let (off, on) = (step(was, from), step(act, to));
        let paths = self.habit.paths && sub == 0;
        let mut way = ways.way(off, on, paths);
        if paths && act == Act::Stand {
            way = self.stroll(ways, member, k, way);
        }
        if off != from {
            way.insert(0, from);
        }
        if on != to {
            way.push(to);
        }
        Turn {
            key,
            way,
            // One gets up first.
            starts: starts
                + if matches!(was, Act::Seat(_)) {
                    1.1
                } else {
                    0.0
                },
            act,
            looks,
        }
    }
}

impl Turn {
    /// Where this has them at `time`, going at `pace`.
    pub(super) fn goal(&self, time: f64, pace: f32) -> Goal {
        let gone = (time - self.starts).max(0.0) as f32 * pace;
        let (at, going) = along(&self.way, gone);
        match going {
            Some(way) => Goal {
                at,
                looks: Some(way),
                act: None,
            },
            None => Goal {
                at,
                looks: self.looks,
                act: Some(self.act),
            },
        }
    }

    /// Where it takes them, for one who is there before a walker would be.
    pub(super) fn end(&self) -> Option<Goal> {
        Some(Goal {
            at: *self.way.last()?,
            looks: self.looks,
            act: Some(self.act),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::ways::{On, Survey};
    use super::*;
    use crate::life::kinds;

    fn meadow(roam: f32) -> Ways {
        let mut survey = Survey::begin(Vec2::ZERO, roam);
        // A pond in the middle of the south side.
        while !survey.go_on(5000, |at| {
            (at.distance(Vec2::new(0.0, roam * 0.6)) > 3.0)
                .then_some((0.0, if at.x.abs() < 1.0 { On::Path } else { On::Land }))
        }) {}
        survey.done().expect("open")
    }

    fn round(who: &str, count: usize, roam: f32) -> (Round, Ways) {
        let ways = meadow(roam);
        let habit = kinds::habit_of(who).expect("known");
        let bench = |z: f32| SeatAt {
            before: Vec2::new(4.0, z),
            looks: Vec2::X,
        };
        let seats = vec![bench(-3.0), bench(-3.6), bench(5.0)];
        (Round::new(habit, 77, count, roam, &ways, seats), ways)
    }

    /// Everybody is always somewhere they can be, never two at one place, and nobody
    /// moves faster than they go: asked in order or out of it, by one visitor or
    /// another.
    #[test]
    fn a_day_has_no_jumps_and_no_two_in_one_place() {
        for (who, count) in [
            ("sheep", 6),
            ("cow", 12),
            ("house cat", 2),
            ("hen", 7),
            ("people", 7),
        ] {
            let (round, ways) = round(who, count, 18.0);
            let pace = round.habit().pace;
            const T0: f64 = 1.8e9;
            let at = |member: usize, time: f64| {
                round
                    .turn(&ways, member, time, false, None)
                    .goal(time, pace)
            };
            let mut last: Vec<Option<Goal>> = vec![None; count];
            let mut acts = std::collections::BTreeMap::<String, usize>::new();
            for tick in 0..2400 {
                let time = T0 + f64::from(tick) * 0.5;
                let now: Vec<Goal> = (0..count).map(|member| at(member, time)).collect();
                for (member, goal) in now.iter().enumerate() {
                    assert!(ways.near(goal.at).unwrap().distance(goal.at) < 0.9, "{who}");
                    if let Some(last) = last[member] {
                        let gone = last.at.distance(goal.at);
                        assert!(
                            gone <= pace * 0.5 + 0.02,
                            "{who} {member} at {tick}: {gone} m in half a second"
                        );
                    }
                    if let Some(act) = goal.act {
                        *acts.entry(format!("{act:?}")).or_default() += 1;
                    }
                    last[member] = Some(*goal);
                }
                for a in 0..count {
                    for b in 0..a {
                        if now[a].act.is_some() && now[b].act.is_some() {
                            let apart = now[a].at.distance(now[b].at);
                            assert!(
                                apart > 0.25,
                                "{who}: {a} and {b} are {apart} m apart at {tick}: {:?} {:?}",
                                now[a],
                                now[b]
                            );
                        }
                    }
                }
            }
            assert!(acts.len() >= 3, "{who} do too little: {acts:?}");
            if who == "people" {
                assert!(acts.keys().any(|act| act.starts_with("Seat")), "{acts:?}");
                assert!(acts.contains_key("Talk"), "{acts:?}");
            }
        }
    }

    /// Nobody sits down on somebody's lap, though they do not all come and go at one
    /// time.
    #[test]
    fn everybody_has_a_seat_to_themselves() {
        for (count, seats) in [(7, 3), (6, 8), (12, 40), (2, 1), (5, 5)] {
            let ways = meadow(18.0);
            let seats: Vec<SeatAt> = (0..seats)
                .map(|k| SeatAt {
                    before: Vec2::new(-15.0 + 0.7 * k as f32, -4.0),
                    looks: Vec2::NEG_Y,
                })
                .collect();
            let mut sat = 0;
            for seed in 0..40 {
                let habit = kinds::habit_of("people").unwrap();
                let round = Round::new(habit, seed, count, 18.0, &ways, seats.clone());
                for tick in 0..120 {
                    let time = 1.8e9 + f64::from(tick) * 13.0;
                    let mut taken: Vec<usize> = (0..count)
                        .filter_map(|member| {
                            match round.turn(&ways, member, time, false, None).act {
                                Act::Seat(seat) => Some(seat),
                                _ => None,
                            }
                        })
                        .collect();
                    sat += taken.len();
                    taken.sort_unstable();
                    assert!(
                        taken.windows(2).all(|two| two[0] != two[1]),
                        "{count} on {} seats, seed {seed}: {taken:?}",
                        seats.len()
                    );
                }
            }
            assert!(sat > 100, "{sat}");
        }
    }

    /// Two who talk look at each other.
    #[test]
    fn two_who_talk_look_at_each_other() {
        let (round, ways) = round("people", 6, 18.0);
        let mut talks = 0;
        for k in 0..400 {
            let time = 1.8e9 + f64::from(k) * 11.0;
            let goal = |member| round.turn(&ways, member, time, false, None).goal(time, 1.3);
            for pair in 0..3 {
                let (one, other) = (goal(2 * pair), goal(2 * pair + 1));
                if one.act == Some(Act::Talk) && other.act == Some(Act::Talk) {
                    talks += 1;
                    let (a, b) = (one.looks.unwrap(), other.looks.unwrap());
                    assert!((other.at - one.at).normalize().dot(a.normalize()) > 0.99);
                    assert!((one.at - other.at).normalize().dot(b.normalize()) > 0.99);
                }
            }
        }
        assert!(talks > 20, "{talks}");
    }

    /// By night they sleep where they sleep, each at a place of its own; most people
    /// are at home.
    #[test]
    fn by_night_a_herd_sleeps() {
        let (round, ways) = round("sheep", 6, 18.0);
        let night = |member| round.turn(&ways, member, 1.8e9, true, None);
        assert!((0..6).all(|member| night(member).act == Act::Sleep));
        assert!(night(0).way[0].distance(night(1).way[0]) > 0.5);
        let (round, ways) = self::round("people", 12, 18.0);
        let away = (0..12)
            .filter(|&m| round.turn(&ways, m, 1.8e9, true, None).act == Act::Away)
            .count();
        assert!((5..12).contains(&away), "{away}");
        // Whoever is out is so with another one, and does not lie down in the street.
        for member in 0..12 {
            let own = round.turn(&ways, member, 1.8e9, true, None).act;
            let other = round.turn(&ways, member ^ 1, 1.8e9, true, None).act;
            assert_eq!(own == Act::Away, other == Act::Away);
            assert_ne!(own, Act::Sleep);
        }
    }
}
