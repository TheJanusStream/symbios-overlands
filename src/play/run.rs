//! A course run (#1988): the state machine that turns one physics step's
//! zone entries into a run started, gates passed and a time at the finish.
//!
//! Pure logic, with no Bevy queries inside: the runtime
//! ([`super::runtime`]) hands it each counted step's entries, already
//! detected and in the order the body crossed them, the courses as the
//! world's active zones make them up, and the body's chassis; it hands back
//! the [`PlayEvent`]s the step produced. The tests drive it with synthetic
//! entries.
//!
//! **A course** is its world plus its course name - never an entity, as
//! every edit rebuilds the entities. Its gates are the distinct `order`
//! values among its active gate zones, taken in ascending order: several
//! zones of one order are alternatives (any one of them passes it) and a
//! gap is skipped (orders 1, 2 and 5 run as three gates). A course runs
//! only if it has at least one active start and one active finish.
//!
//! **The rules**, entry by entry:
//!
//! - entering a start of course C restarts C's run if one is going,
//!   is ignored while another course's run is going, and otherwise starts
//!   C - if THAT start zone's `vehicles` admits the body, or else refuses,
//!   naming the bodies it admits (a restart is checked the same way, and a
//!   refused restart leaves the run going);
//! - entering the gate whose order is the next one expected passes it; any
//!   other gate is ignored;
//! - entering a finish of the running course after its last gate ends the
//!   run with its time; before that it is ignored, with an event saying how
//!   many gates are left.
//!
//! The progress is held as the order of the last gate passed rather than an
//! index into a list, so the next gate is always the smallest order past it
//! among the zones standing now: a world whose zones are still arriving
//! from a sliced build cannot shift a run's place.
//!
//! **The clock** counts fixed physics steps, never frame time (the owner's
//! answer: a frame hitch neither costs nor gains), with sub-step precision
//! from the entry parameters: the start step counts `1 - t_start`, every
//! later counted step 1, and the finish step `t_finish`. Steps the runtime
//! does not count (a frozen body) are never handed in.
//!
//! What ends a run without a time - travel, a body swap, a relocation, a
//! rebuild, leaving the world - is the runtime's to notice; it calls
//! [`RunMachine::abandon`]. A swap the step sees itself: a run is bound to
//! the chassis it started with.

use std::collections::{BTreeMap, BTreeSet};

use crate::pds::{ZoneRole, ZoneVehicles};

use super::{AbandonReason, PlayEvent, RunProgress};

/// The body the local player has, as the five locomotions are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chassis {
    /// On foot, without wings: people and beasts.
    Humanoid,
    /// On foot with wings: a body whose record carries a flight section
    /// (#1861) walks, and takes to the air whenever it likes, so a course
    /// counts it as air whatever it is doing at the start (#1993, the
    /// owner's decision of 2026-12-03): a foot course could otherwise be
    /// flown over.
    Winged,
    /// Wheels: the car and the skiff.
    Car,
    /// The hover boat.
    HoverBoat,
    /// The helicopter and the airship.
    Helicopter,
    /// The aeroplane.
    Airplane,
}

impl Chassis {
    /// Whether a course whose start says `vehicles` admits this body.
    /// `Unknown` admits nothing (a zone holding it is inert in any case).
    pub fn allowed_by(self, vehicles: ZoneVehicles) -> bool {
        match vehicles {
            ZoneVehicles::Any => true,
            ZoneVehicles::Foot => self == Chassis::Humanoid,
            ZoneVehicles::Car => self == Chassis::Car,
            ZoneVehicles::Boat => self == Chassis::HoverBoat,
            ZoneVehicles::Air => matches!(
                self,
                Chassis::Helicopter | Chassis::Airplane | Chassis::Winged
            ),
            ZoneVehicles::Unknown => false,
        }
    }
}

/// One course as its active zones make it up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CourseShape {
    starts: usize,
    finishes: usize,
    /// The distinct gate orders, ascending.
    gates: BTreeSet<u32>,
}

impl CourseShape {
    /// Whether the course can be run: a start and a finish stand.
    pub fn runnable(&self) -> bool {
        self.starts > 0 && self.finishes > 0
    }

    /// How many gates it has.
    pub fn gate_count(&self) -> u32 {
        self.gates.len() as u32
    }

    /// The gate after the one of order `passed` (0: none passed yet).
    fn next_gate(&self, passed: u32) -> Option<u32> {
        self.gates.range(passed + 1..).next().copied()
    }

    /// How many gates lie at or before order `passed`.
    fn passed_count(&self, passed: u32) -> u32 {
        self.gates.range(..=passed).count() as u32
    }

    /// The order of the `count`th gate (#2020): what a gate passed, told as
    /// a count ([`PlayEvent::GatePassed`]'s `passed`), was by its order.
    pub fn order_of(&self, count: u32) -> Option<u32> {
        let index = usize::try_from(count.checked_sub(1)?).ok()?;
        self.gates.iter().nth(index).copied()
    }
}

/// Every course of the world as its active zones stand this step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CourseTable {
    courses: BTreeMap<String, CourseShape>,
}

impl CourseTable {
    /// Count one active zone into its course.
    pub fn add(&mut self, course: &str, role: ZoneRole, order: u32) {
        let shape = match self.courses.get_mut(course) {
            Some(shape) => shape,
            None => self.courses.entry(course.to_owned()).or_default(),
        };
        match role {
            ZoneRole::Start => shape.starts += 1,
            ZoneRole::Finish => shape.finishes += 1,
            ZoneRole::Gate => {
                shape.gates.insert(order);
            }
            // An area (#2019) is no part of a course.
            ZoneRole::Area | ZoneRole::Unknown => {}
        }
    }

    /// The course of that name, if any zone of it stands.
    pub fn get(&self, course: &str) -> Option<&CourseShape> {
        self.courses.get(course)
    }
}

/// One zone the body entered during a step, as the run reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneEntry {
    /// The zone's course.
    pub course: String,
    /// Start, gate or finish.
    pub role: ZoneRole,
    /// A gate's order (ignored for a start or a finish).
    pub order: u32,
    /// Which bodies the zone admits (read off a start).
    pub vehicles: ZoneVehicles,
    /// How far through the step the body crossed in, `0..=1`.
    pub t: f32,
}

/// Sort a step's entries into the order they are taken: by entry
/// parameter, and on a tie a finish before a gate before a start - so a
/// circuit whose start and finish overlap records the lap, then starts the
/// next one.
pub fn sort_entries(entries: &mut [ZoneEntry]) {
    fn rank(role: ZoneRole) -> u8 {
        match role {
            ZoneRole::Finish => 0,
            ZoneRole::Gate => 1,
            ZoneRole::Start => 2,
            ZoneRole::Area | ZoneRole::Unknown => 3,
        }
    }
    entries.sort_by(|a, b| a.t.total_cmp(&b.t).then(rank(a.role).cmp(&rank(b.role))));
}

/// The run going, if any.
#[derive(Clone, Debug, PartialEq)]
struct Run {
    course: String,
    /// The body it started with: another body ends it.
    chassis: Chassis,
    /// The order of the last gate passed, 0 before the first.
    passed: u32,
    /// Fixed steps counted so far, sub-step fractions included.
    steps: f64,
}

/// At most one course run at a time, for the local body.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunMachine {
    run: Option<Run>,
}

impl RunMachine {
    /// The course being run, if any.
    pub fn course(&self) -> Option<&str> {
        self.run.as_ref().map(|run| run.course.as_str())
    }

    /// The order of the last gate passed in the run of `course` going
    /// (#2020); `None` before its first gate, or with no run of it.
    pub fn passed_order(&self, course: &str) -> Option<u32> {
        self.run
            .as_ref()
            .filter(|run| run.course == course && run.passed > 0)
            .map(|run| run.passed)
    }

    /// One counted step. `entries` are the zones the body entered this
    /// step (in any order: they are sorted here), `courses` the world's
    /// courses, `chassis` the body, `dt` the fixed timestep (s). Events go
    /// to `events`.
    pub fn step(
        &mut self,
        courses: &CourseTable,
        entries: &mut [ZoneEntry],
        chassis: Option<Chassis>,
        dt: f64,
        events: &mut Vec<PlayEvent>,
    ) {
        if self
            .run
            .as_ref()
            .is_some_and(|run| Some(run.chassis) != chassis)
        {
            self.abandon(AbandonReason::BodySwap, events);
        }
        sort_entries(entries);
        for entry in entries.iter() {
            let Some(shape) = courses.get(&entry.course) else {
                continue;
            };
            match entry.role {
                ZoneRole::Start => self.enter_start(entry, shape, chassis, events),
                ZoneRole::Gate => {
                    let Some(run) = self.run.as_mut() else {
                        continue;
                    };
                    if run.course == entry.course
                        && shape.next_gate(run.passed) == Some(entry.order)
                    {
                        run.passed = entry.order;
                        events.push(PlayEvent::GatePassed {
                            course: run.course.clone(),
                            passed: shape.passed_count(run.passed),
                            gates: shape.gate_count(),
                        });
                    }
                }
                ZoneRole::Finish => {
                    let Some(run) = self.run.as_mut() else {
                        continue;
                    };
                    if run.course != entry.course {
                        continue;
                    }
                    if shape.next_gate(run.passed).is_none() {
                        let steps = run.steps + f64::from(entry.t);
                        events.push(PlayEvent::RunFinished {
                            course: run.course.clone(),
                            seconds: steps * dt,
                        });
                        self.run = None;
                    } else {
                        events.push(PlayEvent::FinishTooEarly {
                            course: run.course.clone(),
                            gates_left: shape.gate_count() - shape.passed_count(run.passed),
                        });
                    }
                }
                ZoneRole::Area | ZoneRole::Unknown => {}
            }
        }
        if let Some(run) = self.run.as_mut() {
            run.steps += 1.0;
        }
    }

    fn enter_start(
        &mut self,
        entry: &ZoneEntry,
        shape: &CourseShape,
        chassis: Option<Chassis>,
        events: &mut Vec<PlayEvent>,
    ) {
        if !shape.runnable() {
            return;
        }
        if self
            .run
            .as_ref()
            .is_some_and(|run| run.course != entry.course)
        {
            return;
        }
        let Some(chassis) = chassis.filter(|body| body.allowed_by(entry.vehicles)) else {
            events.push(PlayEvent::RunRefused {
                course: entry.course.clone(),
                allowed: entry.vehicles,
                winged: chassis == Some(Chassis::Winged),
            });
            return;
        };
        // The step's own end adds 1, so the start step counts 1 - t.
        self.run = Some(Run {
            course: entry.course.clone(),
            chassis,
            passed: 0,
            steps: -f64::from(entry.t),
        });
        events.push(PlayEvent::RunStarted {
            course: entry.course.clone(),
            gates: shape.gate_count(),
        });
    }

    /// End the run going, if any, without a time.
    pub fn abandon(&mut self, reason: AbandonReason, events: &mut Vec<PlayEvent>) {
        if let Some(run) = self.run.take() {
            events.push(PlayEvent::RunAbandoned {
                course: run.course,
                reason,
            });
        }
    }

    /// Where the run going stands, for the HUD: its gates as `courses`
    /// has them now and its time at `dt` a step.
    pub fn progress(&self, courses: &CourseTable, dt: f64) -> Option<RunProgress> {
        let run = self.run.as_ref()?;
        let shape = courses.get(&run.course);
        Some(RunProgress {
            course: run.course.clone(),
            passed: shape.map_or(0, |shape| shape.passed_count(run.passed)),
            gates: shape.map_or(0, CourseShape::gate_count),
            next_gate: shape.and_then(|shape| shape.next_gate(run.passed)),
            seconds: run.steps.max(0.0) * dt,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 64.0;

    fn entry(course: &str, role: ZoneRole, order: u32, t: f32) -> ZoneEntry {
        ZoneEntry {
            course: course.to_string(),
            role,
            order,
            vehicles: ZoneVehicles::Any,
            t,
        }
    }

    fn start(t: f32) -> ZoneEntry {
        entry("loop", ZoneRole::Start, 1, t)
    }

    fn gate(order: u32, t: f32) -> ZoneEntry {
        entry("loop", ZoneRole::Gate, order, t)
    }

    fn finish(t: f32) -> ZoneEntry {
        entry("loop", ZoneRole::Finish, 1, t)
    }

    /// "loop": a start, gates 1, 2 and 5 (two zones of order 2), a finish.
    fn courses() -> CourseTable {
        let mut table = CourseTable::default();
        table.add("loop", ZoneRole::Start, 1);
        for order in [1, 2, 2, 5] {
            table.add("loop", ZoneRole::Gate, order);
        }
        table.add("loop", ZoneRole::Finish, 1);
        table.add("dash", ZoneRole::Start, 1);
        table.add("dash", ZoneRole::Finish, 1);
        table
    }

    struct Bench {
        machine: RunMachine,
        courses: CourseTable,
        chassis: Option<Chassis>,
        events: Vec<PlayEvent>,
    }

    impl Bench {
        fn new() -> Self {
            Self {
                machine: RunMachine::default(),
                courses: courses(),
                chassis: Some(Chassis::Car),
                events: Vec::new(),
            }
        }

        /// One counted step with these entries; the events it produced.
        fn step(&mut self, mut entries: Vec<ZoneEntry>) -> Vec<PlayEvent> {
            self.events.clear();
            self.machine.step(
                &self.courses,
                &mut entries,
                self.chassis,
                DT,
                &mut self.events,
            );
            std::mem::take(&mut self.events)
        }

        fn idle(&mut self, steps: usize) {
            for _ in 0..steps {
                assert!(self.step(vec![]).is_empty());
            }
        }
    }

    fn finished_seconds(events: &[PlayEvent]) -> f64 {
        events
            .iter()
            .find_map(|event| match event {
                PlayEvent::RunFinished { seconds, .. } => Some(*seconds),
                _ => None,
            })
            .expect("the run finished")
    }

    #[test]
    fn a_run_starts_passes_its_gates_in_order_and_finishes_with_the_sub_step_time() {
        let mut bench = Bench::new();
        assert_eq!(
            bench.step(vec![start(0.25)]),
            vec![PlayEvent::RunStarted {
                course: "loop".into(),
                gates: 3
            }],
            "three gates: orders 1, 2 and 5"
        );
        bench.idle(10);
        assert_eq!(
            bench.step(vec![gate(1, 0.5)]),
            vec![PlayEvent::GatePassed {
                course: "loop".into(),
                passed: 1,
                gates: 3
            }]
        );
        assert_eq!(bench.step(vec![gate(2, 0.5)]).len(), 1);
        assert_eq!(
            bench.step(vec![gate(5, 0.5)]),
            vec![PlayEvent::GatePassed {
                course: "loop".into(),
                passed: 3,
                gates: 3
            }],
            "order 5 is the third gate: the gap is skipped"
        );
        bench.idle(5);
        let events = bench.step(vec![finish(0.6)]);
        // 0.75 of the start step, 10 + 3 + 5 whole steps, then 0.6.
        let want = (0.75 + 18.0 + 0.6) * DT;
        assert!(
            (finished_seconds(&events) - want).abs() < 1e-9,
            "{events:?}"
        );
        assert_eq!(bench.machine.course(), None);
    }

    /// The progress names the gate to pass next by its order, so the glow
    /// lights every zone of that order; once the last gate is passed the
    /// finish is next.
    #[test]
    fn the_progress_names_the_next_gate_then_the_finish() {
        let mut bench = Bench::new();
        let next = |bench: &Bench| {
            bench
                .machine
                .progress(&bench.courses, DT)
                .expect("a run")
                .next_gate
        };
        bench.step(vec![start(0.0)]);
        assert_eq!(next(&bench), Some(1));
        bench.step(vec![gate(1, 0.0)]);
        assert_eq!(next(&bench), Some(2));
        bench.step(vec![gate(2, 0.0)]);
        assert_eq!(next(&bench), Some(5), "the gap is skipped");
        bench.step(vec![gate(5, 0.0)]);
        assert_eq!(next(&bench), None, "the finish is next");
        // A course without gates heads for its finish from the start.
        bench.step(vec![finish(0.0)]);
        bench.step(vec![entry("dash", ZoneRole::Start, 1, 0.0)]);
        assert_eq!(next(&bench), None);
    }

    /// #2020: a gate passed is told by its count, and read back by its
    /// order; the run knows the order of its last gate passed.
    #[test]
    fn a_gate_passed_is_read_back_by_its_order() {
        let courses = courses();
        let shape = courses.get("loop").expect("the loop");
        assert_eq!(
            [0, 1, 2, 3, 4].map(|count| shape.order_of(count)),
            [None, Some(1), Some(2), Some(5), None]
        );
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        assert_eq!(bench.machine.passed_order("loop"), None, "no gate yet");
        bench.step(vec![gate(1, 0.0)]);
        bench.step(vec![gate(2, 0.0)]);
        assert_eq!(bench.machine.passed_order("loop"), Some(2));
        assert_eq!(bench.machine.passed_order("dash"), None, "not its run");
    }

    #[test]
    fn a_gate_out_of_order_is_ignored() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        assert!(bench.step(vec![gate(2, 0.5)]).is_empty(), "gate 2 before 1");
        assert!(bench.step(vec![gate(5, 0.5)]).is_empty());
        assert_eq!(bench.step(vec![gate(1, 0.5)]).len(), 1);
        assert!(bench.step(vec![gate(1, 0.5)]).is_empty(), "passed already");
    }

    #[test]
    fn a_finish_before_the_last_gate_is_ignored_and_says_how_many_are_left() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        bench.step(vec![gate(1, 0.0)]);
        assert_eq!(
            bench.step(vec![finish(0.5)]),
            vec![PlayEvent::FinishTooEarly {
                course: "loop".into(),
                gates_left: 2
            }]
        );
        assert_eq!(bench.machine.course(), Some("loop"), "the run goes on");
    }

    #[test]
    fn entering_the_start_again_restarts_the_run() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        bench.step(vec![gate(1, 0.0)]);
        bench.idle(20);
        assert_eq!(
            bench.step(vec![start(0.5)]),
            vec![PlayEvent::RunStarted {
                course: "loop".into(),
                gates: 3
            }]
        );
        assert!(
            bench.step(vec![gate(2, 0.0)]).is_empty(),
            "the restart forgot gate 1"
        );
        let progress = bench.machine.progress(&bench.courses, DT).expect("a run");
        assert_eq!(progress.passed, 0);
        assert_eq!(progress.next_gate, Some(1), "gate 1 is next again");
        assert!((progress.seconds - 1.5 * DT).abs() < 1e-9, "{progress:?}");
    }

    #[test]
    fn another_courses_start_is_ignored_during_a_run() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        assert!(
            bench
                .step(vec![entry("dash", ZoneRole::Start, 1, 0.3)])
                .is_empty()
        );
        assert_eq!(bench.machine.course(), Some("loop"));
        // Nor does its finish end this run.
        assert!(
            bench
                .step(vec![entry("dash", ZoneRole::Finish, 1, 0.3)])
                .is_empty()
        );
        assert_eq!(bench.machine.course(), Some("loop"));
    }

    #[test]
    fn a_start_refuses_a_body_its_vehicles_leave_out() {
        let mut bench = Bench::new();
        bench.chassis = Some(Chassis::Humanoid);
        let mut cars_only = start(0.0);
        cars_only.vehicles = ZoneVehicles::Car;
        assert_eq!(
            bench.step(vec![cars_only.clone()]),
            vec![PlayEvent::RunRefused {
                course: "loop".into(),
                allowed: ZoneVehicles::Car,
                winged: false,
            }]
        );
        assert_eq!(bench.machine.course(), None);
        bench.chassis = Some(Chassis::Car);
        assert_eq!(bench.step(vec![cars_only]).len(), 1, "a car may run it");
        // Air admits every flying body, a winged one on its feet too
        // (#1993), and foot admits no winged body.
        assert!(Chassis::Helicopter.allowed_by(ZoneVehicles::Air));
        assert!(Chassis::Airplane.allowed_by(ZoneVehicles::Air));
        assert!(Chassis::Winged.allowed_by(ZoneVehicles::Air));
        assert!(Chassis::Winged.allowed_by(ZoneVehicles::Any));
        assert!(!Chassis::Winged.allowed_by(ZoneVehicles::Foot));
        assert!(!Chassis::Humanoid.allowed_by(ZoneVehicles::Air));
        assert!(!Chassis::HoverBoat.allowed_by(ZoneVehicles::Air));
        assert!(Chassis::HoverBoat.allowed_by(ZoneVehicles::Boat));
        assert!(Chassis::Humanoid.allowed_by(ZoneVehicles::Foot));
        assert!(!Chassis::Car.allowed_by(ZoneVehicles::Unknown));
    }

    /// Steps the runtime does not hand in (a frozen body) add nothing; the
    /// machine never sees them, so the clock is the counted steps alone.
    #[test]
    fn steps_not_handed_in_are_not_counted() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        bench.idle(4);
        // ...a freeze of any length here hands in nothing...
        bench.step(vec![gate(1, 0.0)]);
        bench.step(vec![gate(2, 0.0)]);
        bench.step(vec![gate(5, 0.0)]);
        let seconds = finished_seconds(&bench.step(vec![finish(0.0)]));
        assert!((seconds - 8.0 * DT).abs() < 1e-9, "{seconds}");
    }

    #[test]
    fn a_run_is_abandoned_without_a_time() {
        for reason in [
            AbandonReason::Relocated,
            AbandonReason::Travel,
            AbandonReason::WorldRebuilt,
            AbandonReason::LeftWorld,
        ] {
            let mut bench = Bench::new();
            bench.step(vec![start(0.0)]);
            let mut events = Vec::new();
            bench.machine.abandon(reason, &mut events);
            assert_eq!(
                events,
                vec![PlayEvent::RunAbandoned {
                    course: "loop".into(),
                    reason
                }]
            );
            assert_eq!(bench.machine.course(), None);
            bench.machine.abandon(reason, &mut events);
            assert_eq!(events.len(), 1, "abandoning no run says nothing");
        }
    }

    #[test]
    fn a_body_swap_abandons_the_run() {
        let mut bench = Bench::new();
        bench.step(vec![start(0.0)]);
        bench.chassis = Some(Chassis::Airplane);
        assert_eq!(
            bench.step(vec![]),
            vec![PlayEvent::RunAbandoned {
                course: "loop".into(),
                reason: AbandonReason::BodySwap
            }]
        );
    }

    /// A circuit: the start and the finish overlap, and one step crosses
    /// both at once. The lap is recorded first, then the next one starts.
    #[test]
    fn a_circuit_records_the_lap_then_starts_the_next() {
        let mut bench = Bench::new();
        bench.courses = CourseTable::default();
        bench.courses.add("ring", ZoneRole::Start, 1);
        bench.courses.add("ring", ZoneRole::Finish, 1);
        bench.courses.add("ring", ZoneRole::Gate, 1);
        let ring = |role, t| entry("ring", role, 1, t);
        bench.step(vec![ring(ZoneRole::Start, 0.5)]);
        bench.step(vec![ring(ZoneRole::Gate, 0.5)]);
        // Start listed first: the sort puts the finish before it.
        let events = bench.step(vec![
            ring(ZoneRole::Start, 0.25),
            ring(ZoneRole::Finish, 0.25),
        ]);
        assert!(
            matches!(
                &events[..],
                [PlayEvent::RunFinished { .. }, PlayEvent::RunStarted { .. }]
            ),
            "{events:?}"
        );
        assert!((finished_seconds(&events) - 1.75 * DT).abs() < 1e-9);
        let lap = bench
            .machine
            .progress(&bench.courses, DT)
            .expect("the next lap");
        assert_eq!(lap.passed, 0);
        assert!((lap.seconds - 0.75 * DT).abs() < 1e-9);
    }

    #[test]
    fn a_course_without_a_finish_cannot_be_started() {
        let mut bench = Bench::new();
        bench.courses = CourseTable::default();
        bench.courses.add("half", ZoneRole::Start, 1);
        assert!(
            bench
                .step(vec![entry("half", ZoneRole::Start, 1, 0.0)])
                .is_empty()
        );
        assert_eq!(bench.machine.course(), None);
    }

    /// Entries are taken in the order the body crossed them, whatever the
    /// order they were detected in.
    #[test]
    fn a_steps_entries_are_taken_in_crossing_order() {
        let mut bench = Bench::new();
        // Gate 1 crossed after the start within the same step.
        let events = bench.step(vec![gate(1, 0.8), start(0.1)]);
        assert!(
            matches!(
                &events[..],
                [PlayEvent::RunStarted { .. }, PlayEvent::GatePassed { .. }]
            ),
            "{events:?}"
        );
    }
}
