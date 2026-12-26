//! `agent through NAME` (#2113): the agent goes through an opening of the
//! world it is in, whatever body it has, and stands in the other place.
//!
//! It is an ordinary movement to one point after another ([`Leg`]): to a place
//! some metres before the opening's front, square to it; in, along the line
//! through its middle; and out of the far one, clear of it. A body that flies
//! goes low ([`super::low`]), or level at the height of an opening up in the
//! air. There is no way round furniture: what stands in between ends it
//! `stuck`.
//!
//! A line is crossed on the way. A space with a game's rule over it - an
//! airlock, a crane - opens only once its ride has begun, so the agent goes to
//! the middle of its floor and waits there. A ride may take it through other
//! openings of the same world first, as the crane lifts it into the container
//! that travels: it waits on where it is set down ([`Through::carried`]).
//!
//! It ends `went_through` in the other place, `stuck` with where, or
//! `turned_away` with the reason in `why`.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use serde_json::{Value, json};

use avian3d::prelude::{Collider, ColliderDisabled};

use crate::config::agent::{
    LINE_AHEAD_M, LOW_ARRIVE_M, OPENING_ANSWERS_SECS, OPENING_BEFORE_M, OPENING_BEYOND_M,
    OPENING_LEVEL_M, OPENING_OUT_M, RIDE_BEGINS_SECS,
};
use crate::crossing::door::{Gate, Verdict, reach};
use crate::crossing::frame::{Frame, Reach};
use crate::crossing::journey::Passage;
use crate::crossing::{CameOut, CrossedOver, Key, Opening};
use crate::state::{CurrentRoomDid, LiveAvatarRecord, LocalPlayer, TravelPhase, TravelingTo};

use super::super::super::control::events::MoveOutcome;
use super::super::{hundredths, openings};
use super::ground::Ground;
use super::low::Low;
use super::{Aim, Drive, Goal, Movement, Step, begin, refuse_low_wings};

/// Where the agent is on its way through.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leg {
    /// To the place before it.
    Before,
    /// Into it.
    In,
    /// In the middle of a space since a time, for its ride to begin.
    Waiting { since: f64 },
    /// In the other place since a time, on its way clear of the opening there.
    Out { since: f64 },
}

/// A way through an opening, under way.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Through {
    name: String,
    key: Key,
    /// The other world, where it leads to one.
    away: Option<String>,
    /// The middle of its floor, and the way one goes in (unit): both as the
    /// ride has carried the agent since.
    middle: Vec3,
    into: Vec2,
    height: f32,
    /// 0 for a line.
    depth: f32,
    body: Reach,
    leg: Leg,
    /// Since when the other side has been asked.
    asked: Option<f64>,
    /// On its way into the other world.
    journey: bool,
}

/// What the steering reads of openings and of what became of who went in.
#[derive(SystemParam)]
pub(in super::super) struct Crossings<'w, 's> {
    crossed: Option<MessageReader<'w, 's, CrossedOver>>,
    #[allow(clippy::type_complexity)]
    openings: Query<
        'w,
        's,
        (
            &'static Opening,
            &'static Gate,
            &'static GlobalTransform,
            Has<ColliderDisabled>,
        ),
    >,
    came_out: Option<Res<'w, CameOut>>,
    passage: Option<Res<'w, Passage>>,
    room: Option<Res<'w, CurrentRoomDid>>,
}

impl Crossings<'_, '_> {
    /// Each time the body came out of an opening since the last look.
    pub(super) fn crossed(&mut self) -> Vec<CrossedOver> {
        self.crossed
            .as_mut()
            .map_or_else(Vec::new, |crossed| crossed.read().copied().collect())
    }

    /// The opening the body came out of last.
    fn came_out_of(&self) -> Option<Frame> {
        let key = self.came_out.as_ref()?.0.as_ref()?;
        let (opening, _, at, _) = self
            .openings
            .iter()
            .find(|(opening, ..)| opening.key == *key)?;
        Frame::of(at, opening.size)
    }
}

/// Start going through the opening called `name`, replacing any movement
/// under way.
pub(in super::super) fn through(world: &mut World, name: &str, run: bool) -> Result<Value, String> {
    refuse_low_wings(world)?;
    let body = world
        .query_filtered::<&Collider, With<LocalPlayer>>()
        .single(world)
        .map(reach)
        .map_err(|_| "the agent has no body yet")?;
    let found = openings::to_go_through(world, name, body)?;
    let (opening, frame) = (found.opening, found.frame);
    let out = frame.out().xz().normalize_or(Vec2::NEG_Y);
    let here = world
        .get_resource::<CurrentRoomDid>()
        .is_some_and(|room| room.0 == opening.target_did);
    let mut way = Through {
        name: name.to_owned(),
        key: opening.key,
        away: (!here).then_some(opening.target_did),
        middle: frame.floor,
        into: -out,
        height: frame.size.y,
        depth: if frame.is_space() { frame.size.z } else { 0.0 },
        body,
        leg: Leg::Before,
        asked: None,
        journey: false,
    };
    let locomotion = &world
        .get_resource::<LiveAvatarRecord>()
        .ok_or("the agent has no body yet")?
        .0
        .locomotion;
    let drive = Drive::of(locomotion)?;
    let (started, position) = begin(world, Aim::Point(frame.floor.xz()), run)?;
    // Before it on its line already: straight in.
    let offset = position.xz() - frame.floor.xz();
    let (along, aside) = (offset.dot(out), offset.perp_dot(out).abs());
    if aside <= LOW_ARRIVE_M && along >= way.depth * 0.5 + body.ahead {
        way.leg = Leg::In;
    }
    // One up in the air, or on a gallery, is flown to level. A ride begins on
    // the ground, wherever its opening is.
    let raised = !found.hidden && frame.floor.y - (position.y - body.feet) > OPENING_LEVEL_M;
    let hold = raised.then(|| frame.floor.y + (way.height - body.feet - body.top).max(0.0) * 0.5);
    let before = way.target(drive);
    if let Some(goal) = world.resource_mut::<Movement>().goal.as_mut() {
        goal.low = Some(Low {
            line: None,
            hold,
            land: false,
        });
        let now = goal.best_at;
        way.aim(goal, position, now);
        goal.through = Some(Box::new(way));
    }
    Ok(json!({
        "goal_id": started.id,
        "through": name,
        "leads_to": found.leads_to,
        "to": [hundredths(before.x), hundredths(before.y)],
        "distance_m": hundredths(position.xz().distance(frame.floor.xz())),
        "events_seq": started.events_seq,
    }))
}

/// What a movement through an opening does before it is steered: note where a
/// crossing has set the body down, stand while the other world is made ready,
/// and give up on an opening that takes nobody in. `None`: steer on.
pub(super) fn watch(
    goal: &mut Goal,
    overs: &[CrossedOver],
    crossings: &Crossings,
    traveling: Option<&TravelingTo>,
    position: Vec3,
    now: f64,
) -> Option<Step> {
    let mut way = goal.through.take()?;
    let step = way.watch(goal, overs, crossings, traveling, position, now);
    goal.through = Some(way);
    step
}

/// What becomes of a movement through an opening whose steering came to an end
/// of a leg: the next leg, or its own ending. Any other step, and any other
/// movement's, stays as it is.
pub(super) fn next(goal: &mut Goal, step: Step, position: Vec3, now: f64) -> Step {
    let (Step::End(outcome) | Step::EndOnceDown(outcome)) = step else {
        return step;
    };
    let Some(mut way) = goal.through.take() else {
        return step;
    };
    let step = way.next(goal, outcome, position, now).unwrap_or(step);
    goal.through = Some(way);
    step
}

/// End `goal` where the agent is, saying why it did not go through.
fn turned_away(goal: &mut Goal, why: impl Into<String>) -> Step {
    goal.why = Some(why.into());
    Step::EndOnceDown(MoveOutcome::TurnedAway)
}

impl Through {
    /// It, for `status`.
    pub(super) fn describe(&self) -> Value {
        json!({
            "opening": self.name,
            "leg": match self.leg {
                Leg::Before => "before_it",
                Leg::In => "going_in",
                Leg::Waiting { .. } => "waiting_for_the_ride",
                Leg::Out { .. } => "coming_out",
            },
        })
    }

    /// The point a walker on its line makes for: a little way on, or it would
    /// come back to the middle only at the end.
    pub(super) fn carrot(&self, position: Vec3, target: Vec2) -> Vec2 {
        if self.leg == Leg::Before {
            return target;
        }
        let left = (target - position.xz()).dot(self.into);
        target - self.into * (left - LINE_AHEAD_M).max(0.0)
    }

    /// How far from its point a body that arrives as `drive` does may stop.
    fn within(drive: Drive) -> f32 {
        match drive {
            Drive::Ground(ground) => ground.arrive_within(f32::INFINITY),
            Drive::Rotor(_) | Drive::Wing(_) => LOW_ARRIVE_M,
        }
    }

    /// How far before its middle the place before it is: as far off as it may
    /// stop short or over, for a driven body.
    fn off(&self, drive: Drive) -> f32 {
        let room = OPENING_BEFORE_M
            + if drive == Drive::Ground(Ground::Wheeled) {
                Self::within(drive)
            } else {
                0.0
            };
        self.depth * 0.5 + self.body.ahead + room
    }

    /// Whether the agent, on its line, has come as far as the place before it,
    /// and up to the height of one in the air.
    fn is_before_it(&self, goal: &Goal, position: Vec3) -> bool {
        let feet = position.y - self.body.feet;
        let level = goal
            .low
            .and_then(|low| low.hold)
            .is_none_or(|hold| feet >= hold - OPENING_LEVEL_M);
        level && (self.middle.xz() - position.xz()).dot(self.into) <= self.off(goal.drive)
    }

    /// Whether the agent, on its way out, still has some of its body in it.
    fn is_in_its_space(&self, position: Vec3) -> bool {
        let gone = (position.xz() - self.middle.xz()).dot(self.into);
        self.depth > 0.0 && gone < self.depth * 0.5 + self.body.ahead
    }

    /// Where the leg ends, for a body that arrives as `drive` does.
    fn target(&self, drive: Drive) -> Vec2 {
        let middle = self.middle.xz();
        let within = Self::within(drive);
        match self.leg {
            Leg::Before => middle - self.into * self.off(drive),
            Leg::In | Leg::Waiting { .. } if self.depth > 0.0 => middle,
            // Past the line by more than it may stop short: it is crossed on
            // the way there.
            Leg::In | Leg::Waiting { .. } => middle + self.into * (within + OPENING_BEYOND_M),
            Leg::Out { .. } => {
                middle + self.into * (self.depth * 0.5 + self.body.ahead + OPENING_OUT_M)
            }
        }
    }

    /// Set `goal` on its way to the end of this leg, from `position`.
    fn aim(&self, goal: &mut Goal, position: Vec3, now: f64) {
        let target = self.target(goal.drive);
        goal.aim = Aim::Point(target);
        goal.best_distance = position.xz().distance(target);
        goal.set_out = goal.best_distance;
        goal.best_off = f32::INFINITY;
        goal.best_at = now;
        goal.flight = None;
        if let Some(low) = goal.low.as_mut() {
            low.line = (self.leg != Leg::Before).then_some(self.into);
            low.land = self.leg != Leg::Before;
        }
    }

    /// The body came out of an opening - in another world, of the one that
    /// stands as `far` there. Within one world what it was making for lies as
    /// far from it and on the same side as before.
    fn carried(&mut self, goal: &mut Goal, over: &CrossedOver, far: Option<Frame>, now: f64) {
        let into = Quat::from_rotation_y(over.yaw) * Vec3::new(self.into.x, 0.0, self.into.y);
        self.into = into.xz();
        self.middle = over.carry(self.middle);
        if let Some(hold) = goal.low.as_mut().and_then(|low| low.hold.as_mut()) {
            *hold += over.to.y - over.from.y;
        }
        // Into another world only the journey leads. A crossing before it is
        // the ride's own.
        if self.away.is_none() || over.landed {
            self.journey = false;
            self.leg = Leg::Out { since: now };
            // Where a journey set out from is no place in this world
            // (`CrossedOver::landed`), so nothing is carried from there: the
            // agent took a point 49 m off for the middle of the crane's
            // container, and flew into its side (2026-12-26).
            if let Some(far) = far.filter(|_| over.landed) {
                self.middle = far.floor;
                self.depth = if far.is_space() { far.size.z } else { 0.0 };
            } else if over.landed || self.depth == 0.0 {
                // Out of a line it is in it.
                self.middle = over.to;
                self.depth = 0.0;
            }
        }
        if let Leg::Waiting { since } = &mut self.leg {
            *since = now;
        }
        self.aim(goal, over.to, now);
    }

    fn watch(
        &mut self,
        goal: &mut Goal,
        overs: &[CrossedOver],
        crossings: &Crossings,
        traveling: Option<&TravelingTo>,
        position: Vec3,
        now: f64,
    ) -> Option<Step> {
        for over in overs {
            self.carried(goal, over, crossings.came_out_of(), now);
        }
        let is_out = matches!(self.leg, Leg::Out { .. });
        if let Some(did) = self.away.as_deref().filter(|_| !is_out) {
            if crossings.passage.is_some()
                || traveling.is_some_and(|trip| {
                    trip.target_did == did && trip.phase != TravelPhase::Rebuilding
                })
            {
                self.journey = true;
                return Some(Step::Stand);
            }
            if self.journey {
                // Its opening was gone from the world it came to: it stands
                // there all the same.
                return Some(
                    if crossings.room.as_ref().is_some_and(|room| room.0 == did) {
                        Step::EndOnceDown(MoveOutcome::WentThrough)
                    } else {
                        turned_away(
                            goal,
                            "the journey came to nothing: the other world was out of reach, or let \
                         nobody in",
                        )
                    },
                );
            }
        }
        if !matches!(self.leg, Leg::In | Leg::Waiting { .. }) {
            return None;
        }
        let gate = crossings
            .openings
            .iter()
            .find(|(opening, ..)| opening.key == self.key);
        let verdict = match gate {
            None => return Some(turned_away(goal, "the opening is gone")),
            Some((.., true)) => Verdict::Hidden,
            Some((_, gate, ..)) => gate.verdict,
        };
        match verdict {
            Verdict::Hidden if self.depth == 0.0 => {
                return Some(turned_away(goal, "a rule of this world hides it now"));
            }
            Verdict::Shut(why) => {
                return Some(turned_away(goal, why.words()));
            }
            // The game asks the other side only for who is a few steps from the
            // door (`next_region`): from further off, or below, the agent goes on.
            Verdict::Asking if !self.is_before_it(goal, position) => {
                self.asked = None;
                return None;
            }
            // Held shut by a pane till the other side has answered: the agent
            // stands before it as long, and is not stuck at it.
            Verdict::Asking => {
                if now - *self.asked.get_or_insert(now) > OPENING_ANSWERS_SECS {
                    return Some(turned_away(goal, "the other side does not answer"));
                }
                goal.best_at = now;
                if let Some(flight) = goal.flight.as_mut() {
                    flight.still.wait(now);
                }
                return Some(Step::Stand);
            }
            Verdict::Hidden | Verdict::Open | Verdict::ArriveOnly => self.asked = None,
        }
        let Leg::Waiting { since } = self.leg else {
            return None;
        };
        if now - since > RIDE_BEGINS_SECS {
            return Some(turned_away(
                goal,
                format!(
                    "the agent stood in it for {RIDE_BEGINS_SECS:.0} s and nothing took it along"
                ),
            ));
        }
        Some(Step::Stand)
    }

    fn next(
        &mut self,
        goal: &mut Goal,
        outcome: MoveOutcome,
        position: Vec3,
        now: f64,
    ) -> Option<Step> {
        match (self.leg, outcome) {
            (Leg::Before, MoveOutcome::Arrived) => {
                let up = self.middle.y - (position.y - self.body.feet);
                let flown = goal.low.is_some_and(|low| low.hold.is_some());
                if self.depth == 0.0 && !flown && up.abs() > OPENING_LEVEL_M {
                    return Some(on_another_floor(
                        goal,
                        "the agent stands before it, but",
                        up,
                    ));
                }
                self.leg = Leg::In;
                self.aim(goal, position, now);
                Some(Step::Stand)
            }
            (Leg::In, MoveOutcome::Arrived) if self.depth > 0.0 => {
                self.leg = Leg::Waiting { since: now };
                Some(Step::Stand)
            }
            (Leg::In, MoveOutcome::Arrived) => {
                let up = self.middle.y - (position.y - self.body.feet);
                Some(on_another_floor(
                    goal,
                    "the agent went past it and not in:",
                    up,
                ))
            }
            // The doors of a cabin open once its ride is over: it goes on till
            // they have.
            (Leg::Out { since }, MoveOutcome::Stuck) if self.is_in_its_space(position) => {
                if now - since > RIDE_BEGINS_SECS {
                    goal.why =
                        Some("it came out, and something keeps it in the opening there".into());
                    return Some(Step::EndOnceDown(MoveOutcome::WentThrough));
                }
                self.aim(goal, position, now);
                Some(Step::Stand)
            }
            // Clear of it, or as clear as what stands there lets it be.
            (Leg::Out { .. }, MoveOutcome::Arrived | MoveOutcome::Stuck) => {
                Some(Step::EndOnceDown(MoveOutcome::WentThrough))
            }
            (Leg::Before, MoveOutcome::Stuck) => {
                goal.why = Some("something stands between here and the place before it".into());
                None
            }
            // From far along its line the agent goes straight in, and this may
            // be well before it.
            (Leg::In, MoveOutcome::Stuck) => {
                let left = (self.middle.xz() - position.xz()).dot(self.into);
                let near = left <= self.depth * 0.5 + self.body.ahead + OPENING_BEFORE_M;
                goal.why = Some(if near {
                    "something stands in the way into it".into()
                } else {
                    format!("something stands on the way to it, {left:.1} m before it")
                });
                None
            }
            _ => None,
        }
    }
}

/// The opening's floor is `up` metres over the one the agent is on.
fn on_another_floor(goal: &mut Goal, what: &str, up: f32) -> Step {
    let side = if up < 0.0 { "under" } else { "over" };
    turned_away(
        goal,
        format!("{what} its floor is {:.1} m {side} the agent's", up.abs()),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::system::SystemId;

    use super::super::low::tests::{gate, workshop};
    use super::super::tests::{Bench, Daemon, person, stand_in};
    use super::*;
    use crate::agent::control::events::EventKind;
    use crate::crossing::over_there::OverThere;
    use crate::crossing::{CameOut, door, pass};
    use crate::pds::avatar::AvatarRecord;
    use crate::pds::{Half, LocomotionConfig, PlacedHalf};
    use crate::player::sim::{DriveBench, FlightBench};
    use crate::state::LiveRoomRecord;

    const HERE: &str = "did:plc:here";
    const BOB: &str = "did:plc:bob";

    /// The daemon over a world with openings in it, crossed by the game's own
    /// two systems.
    struct Hall<B: Bench> {
        daemon: Daemon<B>,
        look: SystemId,
        cross: SystemId,
    }

    /// An opening called `name` that leads to `to` of the world `did`, on the
    /// floor at (x, z), its front `yaw` degrees round from -Z.
    fn opening(name: &str, did: &str, to: &str, at: [f32; 2], yaw: f32, size: Vec3) -> impl Bundle {
        let stands = Transform::from_xyz(at[0], 0.0, at[1])
            .with_rotation(Quat::from_rotation_y(yaw.to_radians()));
        (
            Opening {
                half: Half {
                    name: name.into(),
                    to: to.into(),
                    ..default()
                },
                target_did: did.into(),
                target_pos: Vec3::new(40.0, 0.0, 10.0),
                size,
                key: (at[0] as usize, Vec::new()),
                arrives: true,
            },
            Gate {
                verdict: Verdict::Open,
                far: None,
            },
            GlobalTransform::from(stands),
        )
    }

    /// The barn's, 14 m before who stands at the origin, facing them.
    const LINE: Vec3 = Vec3::new(4.8, 6.3, 0.0);
    const CABIN: Vec3 = Vec3::new(5.6, 5.0, 10.4);

    /// Bob's world, which has said that its `back` is of `size` and leads to
    /// `barn` here.
    fn bob_has(size: Vec3) -> OverThere {
        let back = PlacedHalf {
            half: Half {
                name: "back".into(),
                to: "barn".into(),
                ..default()
            },
            target_did: HERE.into(),
            placement: 0,
            path: Vec::new(),
            at: [0.0; 3],
            size: size.to_array(),
        };
        OverThere::told(BOB, Ok(vec![back]))
    }

    impl<B: Bench> Hall<B> {
        fn new(bench: B) -> Self {
            let mut daemon = Daemon::over(bench);
            let world = daemon.world();
            world.insert_resource(CurrentRoomDid(HERE.into()));
            let mut room = crate::seeded_defaults::build_room_for_did(HERE);
            room.placements.clear();
            world.insert_resource(LiveRoomRecord(room));
            world.insert_resource(bob_has(Vec3::new(3.0, 3.0, 0.0)));
            world.init_resource::<CameOut>();
            world.init_resource::<pass::Passing>();
            world.init_resource::<Messages<CrossedOver>>();
            let look = world.register_system(pass::look_for_crossing);
            let cross = world.register_system(pass::cross);
            let mut hall = Self {
                daemon,
                look,
                cross,
            };
            for _ in 0..30 {
                hall.frame();
            }
            hall
        }

        /// A pair of openings in this world: in at (0, -14), out at (40, 10).
        fn paired(mut self, size: Vec3) -> (Self, Entity) {
            let world = self.daemon.world();
            let far = world
                .spawn(opening("cellar", HERE, "barn", [40.0, 10.0], 0.0, size))
                .id();
            // One way as the record has it, so that no record need hold both.
            let near = world
                .spawn(opening("barn", HERE, "", [0.0, -14.0], 180.0, size))
                .id();
            world.get_mut::<Gate>(near).expect("a gate").far = Some(far);
            (self, near)
        }

        fn frame(&mut self) {
            self.daemon.frame();
            let (look, cross) = (self.look, self.cross);
            let world = self.daemon.world();
            world.run_system(look).expect("it looks");
            world.run_system(cross).expect("it crosses");
        }

        fn go(&mut self, name: &str) -> Result<Value, String> {
            through(self.daemon.world(), name, false)
        }

        /// Frames until it ends: how, why, and where.
        fn ends(&mut self, limit: f64) -> (MoveOutcome, Option<String>, Vec3) {
            let until = self.daemon.now + limit;
            loop {
                let ended = self.daemon.log.after(0, Duration::ZERO).events.into_iter();
                let ended = ended.rev().find_map(|event| match event.what {
                    EventKind::MovementEnded {
                        outcome,
                        why,
                        position,
                        ..
                    } => Some((outcome, why, Vec3::from(position.map(|at| at as f32)))),
                    _ => None,
                });
                if let Some(ended) = ended {
                    return ended;
                }
                assert!(self.daemon.now < until, "no end after {limit} s");
                self.frame();
            }
        }
    }

    fn flying(record: &AvatarRecord, build: impl FnOnce(&mut FlightBench)) -> Hall<FlightBench> {
        let mut bench = FlightBench::set_down(record, 0.0, 0.0);
        build(&mut bench);
        Hall::new(bench)
    }

    fn stands_out_there(
        (outcome, why, at): (MoveOutcome, Option<String>, Vec3),
        who: &str,
        clear: std::ops::RangeInclusive<f32>,
    ) {
        println!("{who}: {outcome:?} {why:?} at {at}");
        assert_eq!(outcome, MoveOutcome::WentThrough, "{who}: {why:?} at {at}");
        assert!(why.is_none());
        // Out of its front, toward -Z.
        assert!((at.x - 40.0).abs() < 1.5, "{who} at {at}");
        assert!(clear.contains(&(10.0 - at.z)), "{who} at {at}");
    }

    /// Whatever moves: a workshop that flies, in through a gate with 0.7 m on
    /// each side, a person and a car; each stands clear of the far one.
    #[test]
    fn any_body_goes_in_and_stands_clear_in_the_other_place() {
        let (mut hall, _) =
            flying(&workshop(), |bench| gate(bench, -14.2, 4.76, 4.58)).paired(LINE);
        hall.go("barn").expect("it goes");
        stands_out_there(hall.ends(40.0), "the workshop", 2.5..=5.0);
        assert!(hall.daemon.height().abs() < 0.05, "down");

        let (mut hall, _) = Hall::new(Daemon::on_foot(&person()).bench).paired(LINE);
        hall.go("barn").expect("it goes");
        stands_out_there(hall.ends(40.0), "a person", 0.9..=3.0);

        let mut car = stand_in(false);
        car.locomotion = LocomotionConfig::Car(Box::default());
        let (mut hall, _) = Hall::new(DriveBench::parked(&car, 6.0, 0.0)).paired(LINE);
        hall.go("barn").expect("it goes");
        stands_out_there(hall.ends(60.0), "a car", 0.5..=9.0);
    }

    /// A cabin that opens only once its ride has begun: it stands in the
    /// middle till then; and where nothing comes it says so.
    #[test]
    fn a_ride_is_waited_for_in_the_middle() {
        for comes in [true, false] {
            let (mut hall, near) = flying(&workshop(), |_| {}).paired(CABIN);
            hall.daemon
                .world()
                .entity_mut(near)
                .insert(ColliderDisabled);
            hall.go("barn").expect("a cabin may be hidden");
            let mut waited = 0.0;
            while waited < 3.0 {
                assert!(
                    hall.daemon.now < 40.0,
                    "at {}",
                    hall.daemon.bench.position()
                );
                hall.frame();
                let told = super::super::describe(hall.daemon.world());
                if told["through"]["leg"] == "waiting_for_the_ride" {
                    waited += 1.0 / 30.0;
                }
            }
            let at = hall.daemon.bench.position();
            assert!(at.xz().distance(Vec2::new(0.0, -14.0)) < 1.0, "{at}");
            if comes {
                hall.daemon
                    .world()
                    .entity_mut(near)
                    .remove::<ColliderDisabled>();
                stands_out_there(hall.ends(20.0), "after a ride", 7.5..=10.5);
            } else {
                let (outcome, why, _) = hall.ends(40.0);
                assert_eq!(outcome, MoveOutcome::TurnedAway);
                assert!(why.is_some_and(|why| why.contains("took it along")));
            }
        }
    }

    /// Into another world: it stands while the journey is under way, and goes
    /// on out of the opening there; a journey that comes to nothing is said.
    #[test]
    fn into_another_world_it_ends_there_or_says_why_not() {
        for arrives in [true, false] {
            let mut hall = Hall::new(Daemon::on_foot(&person()).bench);
            hall.daemon
                .world()
                .spawn(opening("barn", BOB, "back", [0.0, -14.0], 180.0, LINE));
            hall.go("barn").expect("it goes");
            while !hall.daemon.world().contains_resource::<Passage>() {
                assert!(
                    hall.daemon.now < 40.0,
                    "at {}",
                    hall.daemon.bench.position()
                );
                hall.frame();
            }
            hall.daemon.world().insert_resource(TravelingTo {
                target_did: BOB.into(),
                target_pos: None,
                target_label: None,
                phase: TravelPhase::Fetching,
            });
            for _ in 0..60 {
                hall.frame();
            }
            assert!(hall.daemon.endings().is_empty(), "still on its way");
            let at = hall.daemon.bench.position();
            let world = hall.daemon.world();
            world.remove_resource::<TravelingTo>();
            world.remove_resource::<Passage>();
            if arrives {
                world.insert_resource(CurrentRoomDid(BOB.into()));
                world.write_message(CrossedOver {
                    from: at,
                    to: at,
                    yaw: 0.0,
                    landed: true,
                });
            }
            let (outcome, why, stands) = hall.ends(20.0);
            if arrives {
                assert_eq!(outcome, MoveOutcome::WentThrough, "{why:?}");
                assert!(at.z - stands.z > 0.8, "on, clear of it: {at} to {stands}");
            } else {
                assert_eq!(outcome, MoveOutcome::TurnedAway);
                assert!(why.is_some_and(|why| why.contains("came to nothing")));
            }
        }
    }

    /// Out of a cabin in another world, whose doors open some seconds later: it
    /// goes out along the middle of that one, and waits for them. The journey's
    /// own `from` is no place in either world, and it took the middle from
    /// there: live, it hung on the side of the crane's container (2026-12-26).
    #[test]
    fn out_of_a_ride_into_another_world_it_goes_by_the_opening_there() {
        let mut hall = flying(&workshop(), |_| {});
        let world = hall.daemon.world();
        world.insert_resource(bob_has(CABIN));
        let near = world
            .spawn(opening("barn", BOB, "back", [0.0, -14.0], 180.0, CABIN))
            .id();
        hall.go("barn").expect("it goes");
        while !hall.daemon.world().contains_resource::<Passage>() {
            assert!(
                hall.daemon.now < 40.0,
                "at {}",
                hall.daemon.bench.position()
            );
            hall.frame();
        }
        for _ in 0..30 {
            hall.frame();
        }
        let at = hall.daemon.bench.position();
        // It stands 0.4 m beside the middle of the one there.
        let middle = Vec2::new(at.x + 0.4, at.z - 0.5);
        let door = Vec3::new(middle.x, 2.0, middle.y - CABIN.z * 0.5 - 0.2);
        hall.daemon
            .bench
            .block(Transform::from_translation(door), Vec3::new(3.0, 2.0, 0.1));
        let world = hall.daemon.world();
        let door = world
            .query::<(Entity, &Transform)>()
            .iter(world)
            .find(|(_, at)| at.translation == door)
            .expect("a door")
            .0;
        world.despawn(near);
        let mut there = world.spawn(opening("back", BOB, "", middle.to_array(), 0.0, CABIN));
        let key = (7, Vec::new());
        there.get_mut::<Opening>().expect("an opening").key = key.clone();
        world.insert_resource(CameOut(Some(key)));
        world.remove_resource::<Passage>();
        world.insert_resource(CurrentRoomDid(BOB.into()));
        world.write_message(CrossedOver {
            from: at + Vec3::new(30.0, 0.0, 40.0),
            to: at,
            yaw: 0.0,
            landed: true,
        });
        for _ in 0..300 {
            hall.frame();
        }
        assert!(hall.daemon.endings().is_empty(), "it waits for the door");
        hall.daemon.world().despawn(door);
        let (outcome, why, stands) = hall.ends(30.0);
        assert_eq!(outcome, MoveOutcome::WentThrough, "{why:?}");
        assert!(why.is_none());
        let (aside, gone) = ((stands.x - middle.x).abs(), middle.y - stands.z);
        assert!(aside < 0.3, "{aside} m beside its middle");
        assert!((8.0..=10.0).contains(&gone), "clear of it: {gone} m");
    }

    /// From far along its line, or from under it, it goes on up to an opening
    /// nobody has asked about yet, as the game asks only for who is near: live,
    /// 45 m before the barn and 26 m under the sky lane, it stood where it was
    /// and waited for an answer that nobody had asked for (2026-12-26).
    #[test]
    fn it_comes_near_before_it_waits_for_an_answer() {
        const ASKED_FROM_M: f32 = 12.0;
        for stands in [Vec3::new(0.0, 0.0, -40.0), Vec3::new(0.0, 26.0, -5.0)] {
            let (mut hall, near) = flying(&workshop(), |_| {}).paired(LINE);
            let world = hall.daemon.world();
            world.entity_mut(near).insert(GlobalTransform::from(
                Transform::from_translation(stands)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            ));
            world.get_mut::<Gate>(near).expect("a gate").verdict = Verdict::Asking;
            hall.go("barn").expect("it goes");
            let mut near_for = 0.0;
            while near_for < 3.0 {
                let at = hall.daemon.bench.position();
                assert!(hall.daemon.now < 40.0, "at {at}");
                hall.frame();
                if at.distance(stands) <= ASKED_FROM_M {
                    near_for += 1.0 / 30.0;
                }
            }
            let left = hall.daemon.bench.position().z - stands.z;
            assert!(left > 2.0, "it stands before it, {left} m off");
            let world = hall.daemon.world();
            world.get_mut::<Gate>(near).expect("a gate").verdict = Verdict::Open;
            stands_out_there(hall.ends(30.0), "asked when near", 2.5..=5.0);
        }
    }

    /// The other side does not answer, somebody shuts it, a crate stands
    /// before it, or it is up on a gallery: each ends with its reason.
    #[test]
    fn what_keeps_it_out_on_the_way_is_said() {
        for (verdict, says) in [
            (Verdict::Asking, "does not answer"),
            (
                Verdict::Shut(door::Why::FarLatch),
                "Shut from the other side",
            ),
            (Verdict::Hidden, "hides it"),
        ] {
            let (mut hall, near) = flying(&workshop(), |_| {}).paired(LINE);
            hall.go("barn").expect("it goes");
            hall.daemon
                .world()
                .get_mut::<Gate>(near)
                .expect("a gate")
                .verdict = verdict;
            let (outcome, why, at) = hall.ends(60.0);
            assert_eq!(outcome, MoveOutcome::TurnedAway, "{verdict:?} at {at}");
            assert!(
                why.as_ref().is_some_and(|why| why.contains(says)),
                "{why:?}"
            );
        }
        let (mut hall, _) = flying(&workshop(), |bench| {
            bench.block(
                Transform::from_xyz(0.0, 1.0, -5.0),
                Vec3::new(2.0, 1.0, 0.5),
            );
        })
        .paired(LINE);
        hall.go("barn").expect("it goes");
        let (outcome, why, _) = hall.ends(40.0);
        assert_eq!(outcome, MoveOutcome::Stuck);
        assert!(why.is_some_and(|why| why.contains("before it")));
    }

    /// An opening up in the air: who flies rises to it first and goes level,
    /// and comes down where it comes out; who walks is told.
    #[test]
    fn an_opening_in_the_air_is_for_who_flies() {
        let raise = |world: &mut World, near: Entity| {
            let mut at = world.get_mut::<GlobalTransform>(near).expect("it stands");
            let moved = at
                .compute_transform()
                .with_translation(Vec3::new(0.0, 12.0, -14.0));
            *at = GlobalTransform::from(moved);
        };
        let (mut hall, near) = flying(&workshop(), |_| {}).paired(LINE);
        raise(hall.daemon.world(), near);
        hall.go("barn").expect("it goes");
        stands_out_there(hall.ends(60.0), "from the air", 2.5..=5.0);
        assert!(hall.daemon.height().abs() < 0.05, "down");

        let (mut hall, near) = Hall::new(Daemon::on_foot(&person()).bench).paired(LINE);
        raise(hall.daemon.world(), near);
        hall.go("barn").expect("it goes");
        let (outcome, why, _) = hall.ends(40.0);
        assert_eq!(outcome, MoveOutcome::TurnedAway);
        assert!(why.is_some_and(|why| why.contains("12.0 m over")));
    }

    /// What is known before the first step is said at once, and nothing moves.
    #[test]
    fn what_cannot_come_to_anything_is_refused_at_once() {
        let mut hall = flying(&workshop(), |_| {});
        assert_eq!(
            hall.go("barn"),
            Err("this world has no openings".to_owned())
        );
        let (mut hall, near) = hall.paired(LINE);
        let narrow = Vec3::new(3.0, 3.0, 0.0);
        let world = hall.daemon.world();
        world.spawn(opening("burrow", BOB, "back", [60.0, 0.0], 0.0, narrow));
        world.spawn(opening("landing", "", "", [70.0, 0.0], 0.0, LINE));
        world.entity_mut(near).insert(ColliderDisabled);
        for (name, says) in [
            ("attic", "there are barn, cellar, burrow, landing"),
            ("landing", "leads nowhere"),
            ("barn", "hides it"),
            // The half there leads to `barn`, and not back here.
            ("burrow", "does not lead back here"),
        ] {
            let why = hall.go(name).expect_err(name);
            assert!(why.contains(says), "{name}: {why}");
        }
        // A way in as wide as the barn's, and out by one of 3 m.
        let world = hall.daemon.world();
        world.entity_mut(near).despawn();
        world.spawn(opening("barn", BOB, "back", [0.0, -14.0], 180.0, LINE));
        let why = hall.go("barn").expect_err("too wide");
        assert!(why.contains("0.39 m too wide"), "{why}");
        assert!(super::super::describe(hall.daemon.world()).is_null());
    }
}
