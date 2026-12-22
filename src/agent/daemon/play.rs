//! The play kit for the agent (#2012, #2013): what happens in its courses
//! and hunts reaches its event log, `play check` answers the World
//! Editor's course and hunt checks for the whole world with where each
//! piece stands - and the check of each game's rules, with where each area
//! stands (#2019) - `play start` sets the body down before a course's
//! start, and `play reset` starts a hunt over.
//!
//! The agent plays as a person does, through the game's own play runtime
//! ([`crate::play`]): a course run and a hunt are the visitor's own, local,
//! and nothing here goes over the relay.

use std::collections::BTreeSet;

use bevy::math::Affine3A;
use bevy::prelude::*;
use serde_json::{Value, json};

use crate::pds::ZoneVehicles;
use crate::play::best::{BestOutcome, millis};
use crate::play::check::{self, PlayReport, Severity};
use crate::play::hud::{Held, PanelHold};
use crate::play::runtime::{PlayResets, PlayState};
use crate::play::{AbandonReason, PlayEvent, PlayPiece, PlayProgress, PlayZone};

use super::super::control::events::EventKind;
use super::super::control::protocol::PlayRequest;
use super::observe::EventSink;
use super::{hundredths, hundredths3};

/// Answer a play command.
pub(super) fn answer(world: &mut World, request: PlayRequest) -> Result<Value, String> {
    match request {
        PlayRequest::Check => check(world),
        PlayRequest::Start { course } => start(world, &course),
        PlayRequest::Reset { name } => reset(world, &name),
    }
}

/// Every play message becomes an event (#2012), in the order the runtime
/// wrote them. Run after `play::hud::record_results`, which weighs a finish
/// against the bests and holds it, so a finish's `new_best` is the one
/// `status.play` reports.
pub(super) fn record_play(
    mut messages: MessageReader<PlayEvent>,
    hold: Option<Res<PanelHold>>,
    sink: Res<EventSink>,
) {
    for event in messages.read() {
        sink.0.push(event_kind(event, hold.as_deref()));
    }
}

/// Every game's message becomes an event (#2021), in the order the fixed
/// step wrote them: a rule fired, a timer started, ran out or stopped.
pub(super) fn record_rules(
    mut messages: MessageReader<crate::play::rules::RuleEvent>,
    sink: Res<EventSink>,
) {
    for event in messages.read() {
        sink.0.push(rule_event_kind(event));
    }
}

/// The event an agent reads for a game's `event`.
fn rule_event_kind(event: &crate::play::rules::RuleEvent) -> EventKind {
    use crate::play::rules::RuleEvent;
    match event {
        RuleEvent::RuleFired { game, rule, wrong } => EventKind::RuleFired {
            game: game.clone(),
            rule: *rule,
            wrong: *wrong,
        },
        RuleEvent::TimerStarted { timer, seconds } => EventKind::TimerStarted {
            timer: timer.clone(),
            seconds: *seconds,
        },
        RuleEvent::TimerRanOut { timer } => EventKind::TimerRanOut {
            timer: timer.clone(),
        },
        RuleEvent::TimerStopped { timer } => EventKind::TimerStopped {
            timer: timer.clone(),
        },
    }
}

/// The event an agent reads for `event`; `hold` is what the run panel holds
/// once the frame's results are weighed.
fn event_kind(event: &PlayEvent, hold: Option<&PanelHold>) -> EventKind {
    match event {
        PlayEvent::RunStarted { course, gates } => EventKind::RunStarted {
            course: course.clone(),
            gates: *gates,
        },
        PlayEvent::GatePassed {
            course,
            passed,
            gates,
        } => EventKind::GatePassed {
            course: course.clone(),
            passed: *passed,
            gates: *gates,
        },
        PlayEvent::RunFinished { course, seconds } => EventKind::RunFinished {
            course: course.clone(),
            seconds: to_the_ms(*seconds),
            new_best: weighed(hold.and_then(|hold| hold.finish.as_ref()), course, *seconds),
        },
        PlayEvent::RunAbandoned { course, reason } => EventKind::RunAbandoned {
            course: course.clone(),
            reason: reason_word(*reason).to_owned(),
        },
        PlayEvent::RunRefused {
            course,
            allowed,
            winged,
        } => EventKind::RunRefused {
            course: course.clone(),
            allowed: vehicles_word(*allowed).to_owned(),
            winged: *winged,
        },
        PlayEvent::FinishTooEarly { course, gates_left } => EventKind::FinishTooEarly {
            course: course.clone(),
            gates_left: *gates_left,
        },
        PlayEvent::PieceFound {
            hunt,
            found,
            pieces,
        } => EventKind::PieceFound {
            hunt: hunt.clone(),
            found: *found,
            pieces: *pieces,
        },
        PlayEvent::HuntCompleted {
            hunt,
            seconds,
            pieces,
        } => EventKind::HuntCompleted {
            hunt: hunt.clone(),
            seconds: to_the_ms(*seconds),
            pieces: *pieces,
            new_best: weighed(
                hold.and_then(|hold| hold.hunts.iter().find(|held| held.name == *hunt)),
                hunt,
                *seconds,
            ),
        },
    }
}

/// A time as the bests keep it, in seconds: whole milliseconds, as
/// `status.play` gives a finish.
fn to_the_ms(seconds: f64) -> f64 {
    f64::from(millis(seconds)) / 1000.0
}

/// Whether the time `seconds` of `name` was a new best, as the panel
/// weighed it: `None` where it holds no such result - no best kept outside
/// a known world, or a hunt of one piece, which is not weighed.
fn weighed(held: Option<&Held>, name: &str, seconds: f64) -> Option<bool> {
    held.filter(|held| held.name == name && held.ms == millis(seconds))
        .and_then(|held| held.outcome)
        .map(BestOutcome::is_new_best)
}

fn reason_word(reason: AbandonReason) -> &'static str {
    match reason {
        AbandonReason::Travel => "travel",
        AbandonReason::BodySwap => "body_swap",
        AbandonReason::Relocated => "relocated",
        AbandonReason::WorldRebuilt => "world_rebuilt",
        AbandonReason::LeftWorld => "left_world",
        AbandonReason::StoppedByWorld => "stopped_by_world",
        AbandonReason::GameStartedOver => "game_started_over",
    }
}

/// The bodies a start admits, as the record writes them.
fn vehicles_word(vehicles: ZoneVehicles) -> &'static str {
    match vehicles {
        ZoneVehicles::Any => "any",
        ZoneVehicles::Foot => "foot",
        ZoneVehicles::Car => "car",
        ZoneVehicles::Boat => "boat",
        ZoneVehicles::Air => "air",
        ZoneVehicles::Unknown => "unknown",
    }
}

/// Every running zone, with its node's world affine.
/// [`running_zones`], each with the item placing it, where one does: what a
/// game's rules hide it by (#2021).
fn standing_zones(world: &mut World) -> Vec<(PlayZone, Affine3A, Option<String>)> {
    world
        .query::<(
            &PlayZone,
            &GlobalTransform,
            Option<&crate::world_builder::PrimMarker>,
        )>()
        .iter(world)
        .map(|(zone, at, marker)| {
            (
                zone.clone(),
                at.affine(),
                marker.map(|marker| marker.generator_ref.clone()),
            )
        })
        .collect()
}

fn running_zones(world: &mut World) -> Vec<(PlayZone, Affine3A)> {
    world
        .query::<(&PlayZone, &GlobalTransform)>()
        .iter(world)
        .map(|(zone, at)| (zone.clone(), at.affine()))
        .collect()
}

/// `play check` (#2012): every course and hunt the world's record names,
/// or that runs, each with the World Editor's check of it as a whole
/// (`ready` when nothing stops it, its `problems` and `warnings`, the
/// `summary` count) and where its running pieces stand in the world: a
/// course's `starts`, its `gates` in order with their `order`, its
/// `finishes` (each a volume's centre); a hunt's `tokens`, each where its
/// token floats and whether this visitor has `found` it.
/// `games` (#2019): every game the record holds, each with its check
/// (`ready`, `problems`, `warnings`, `summary`) and its count of `rules`;
/// `areas`: every item holding an area, by the name rules use, with `at`,
/// where each of its areas placed one by one stands (a volume's centre, as
/// the record places it, running or not), and `inside`, whether the body is
/// in one of them now (#2027): its middle in the volume of an area that
/// runs, as the games read it, but whether or not a game hides the area.
/// `world_building` while the world is still being built, when what
/// stands may not be all of it.
fn check(world: &mut World) -> Result<Value, String> {
    let zones = running_zones(world);
    let mut tokens: Vec<(Entity, String, Vec3)> = world
        .query::<(Entity, &PlayPiece, &GlobalTransform)>()
        .iter(world)
        .map(|(entity, piece, at)| {
            (
                entity,
                piece.hunt.clone(),
                crate::play::looks::token_centre(at),
            )
        })
        .collect();
    tokens.sort_by(|a, b| a.2.x.total_cmp(&b.2.x).then(a.2.z.total_cmp(&b.2.z)));
    let inside = areas_around_the_body(world);
    let record = world
        .get_resource::<crate::state::LiveRoomRecord>()
        .ok_or("the agent is not in a world yet")?;
    let ground = world
        .get_resource::<crate::terrain::FinishedHeightMap>()
        .map(|ground| &ground.0);
    let state = world.get_resource::<PlayState>();
    let building = world
        .get_resource::<crate::world_builder::compile::CompileJob>()
        .is_some_and(crate::world_builder::compile::CompileJob::is_running);

    let courses: BTreeSet<String> = check::course_names(&record.0)
        .into_iter()
        .chain(zones.iter().map(|(zone, _)| zone.course.clone()))
        .collect();
    let hunts: BTreeSet<String> = check::hunt_names(&record.0)
        .into_iter()
        .chain(tokens.iter().map(|(_, hunt, _)| hunt.clone()))
        .collect();

    let courses: Vec<Value> = courses
        .iter()
        .map(|course| {
            let report = check::check_course(&record.0, course, ground);
            let mut answer = report_json("course", &report);
            let ours: Vec<&(PlayZone, Affine3A)> = zones
                .iter()
                .filter(|(zone, _)| zone.course == *course)
                .collect();
            let centre = |(zone, at): &&(PlayZone, Affine3A)| {
                hundredths3(at.transform_point3(zone.volume.centre_local()))
            };
            let of_role =
                |role: crate::pds::ZoneRole| ours.iter().filter(move |(zone, _)| zone.role == role);
            let mut gates: Vec<(u32, [f64; 3])> = of_role(crate::pds::ZoneRole::Gate)
                .map(|zone| (zone.0.order, centre(zone)))
                .collect();
            gates.sort_by(|a, b| a.0.cmp(&b.0).then(a.1[0].total_cmp(&b.1[0])));
            answer["starts"] = json!(
                of_role(crate::pds::ZoneRole::Start)
                    .map(centre)
                    .collect::<Vec<_>>()
            );
            answer["gates"] = json!(
                gates
                    .iter()
                    .map(|(order, at)| json!({ "order": order, "at": at }))
                    .collect::<Vec<_>>()
            );
            answer["finishes"] = json!(
                of_role(crate::pds::ZoneRole::Finish)
                    .map(centre)
                    .collect::<Vec<_>>()
            );
            answer
        })
        .collect();
    let hunts: Vec<Value> = hunts
        .iter()
        .map(|hunt| {
            let mut answer = report_json("hunt", &check::check_hunt(&record.0, hunt));
            answer["tokens"] = json!(
                tokens
                    .iter()
                    .filter(|(_, of, _)| of == hunt)
                    .map(|(entity, _, at)| json!({
                        "at": hundredths3(*at),
                        "found": state.is_some_and(|state| state.is_found(*entity)),
                    }))
                    .collect::<Vec<_>>()
            );
            answer
        })
        .collect();
    let games: Vec<Value> = check::game_names(&record.0)
        .iter()
        .map(|game| {
            let mut answer = report_json("game", &check::check_game(&record.0, game));
            answer["rules"] = json!(match record.0.generators.get(game).map(|item| &item.kind) {
                Some(crate::pds::GeneratorKind::Rules(params)) => params.rules.len(),
                _ => 0,
            });
            answer
        })
        .collect();
    let areas: Vec<Value> = check::area_spots(&record.0, ground)
        .into_iter()
        .map(|area| {
            json!({
                "area": area.name,
                "at": area.at.into_iter().map(hundredths3).collect::<Vec<_>>(),
                "inside": inside.contains(&area.name),
            })
        })
        .collect();
    Ok(json!({
        "courses": courses,
        "hunts": hunts,
        "games": games,
        "areas": areas,
        "world_building": building,
    }))
}

/// The names of the areas the body is in now (#2027): those that run, and
/// whose volume holds the body's middle. A hidden one counts: a rule that
/// hides an area as it is entered leaves the body where it is.
fn areas_around_the_body(world: &mut World) -> BTreeSet<String> {
    let Some(body) = super::status::local_pose(world) else {
        return BTreeSet::new();
    };
    world
        .query::<(&crate::play::PlayArea, &GlobalTransform)>()
        .iter(world)
        .filter(|(area, at)| area.volume.contains(&at.affine(), body.position))
        .map(|(area, _)| area.name.clone())
        .collect()
}

/// A check's report as JSON, named under `key` (`course`, `hunt` or
/// `game`).
fn report_json(key: &str, report: &PlayReport) -> Value {
    let of = |severity: Severity| {
        report
            .findings
            .iter()
            .filter(|finding| finding.severity == severity)
            .map(|finding| finding.text.clone())
            .collect::<Vec<_>>()
    };
    json!({
        key: report.name,
        "ready": report.is_ready(),
        "summary": report.summary,
        "problems": of(Severity::Problem),
        "warnings": of(Severity::Warning),
    })
}

/// `a`, `b` and `c` for a refusal: the names there are, or that there are
/// none.
fn names_there(names: &BTreeSet<String>, what: &str) -> String {
    if names.is_empty() {
        return format!("this world runs no {what}");
    }
    let quoted: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
    format!("its {what}: {}", quoted.join(", "))
}

/// `play start` (#2013): set the body down just before `course`'s start,
/// facing through it, on what stands under that spot - a deck the course
/// starts on, or the ground - the move a person's "Go to the start of"
/// makes, and a relocation as every move of the body is, so a run under
/// way ends; the world's games listening to the course start over with it
/// (#2020). Refused for a course that does not run (no start of it
/// stands, or no finish), naming those that do;
/// while the agent travels, the ground is still being built, or a movement
/// is under way (it would carry the body off the spot).
fn start(world: &mut World, course: &str) -> Result<Value, String> {
    super::refuse_while_held(world)?;
    if let Some(reason) = crate::player::return_to_spawn_blocked(
        world.contains_resource::<crate::terrain::FinishedHeightMap>(),
        world
            .get_resource::<crate::state::TravelingTo>()
            .map(|t| t.phase),
    ) {
        return Err(reason.to_owned());
    }
    if !super::movement::describe(world)["goal_id"].is_null() {
        return Err("a movement is under way: `halt` it first".to_owned());
    }
    let near = super::status::local_pose(world).ok_or("the agent has no body yet")?;
    // Only the zones no game hides are gone to (#2021); a course whose every
    // start a game hides is refused, naming the game.
    let standing = standing_zones(world);
    let no_hidden = crate::play::rules::HiddenPieces::default();
    let hidden = world
        .get_resource::<crate::play::rules::HiddenPieces>()
        .unwrap_or(&no_hidden);
    if let Some(game) = crate::play::start::starts_hidden_by(
        course,
        standing
            .iter()
            .map(|(zone, _, item)| (zone, item.as_deref())),
        hidden,
    ) {
        return Err(format!(
            "the game {game:?} hides every start of {course:?}, so there is nowhere to start it \
             from: start that game over, or play it until it shows one"
        ));
    }
    let zones: Vec<(PlayZone, Affine3A)> = standing
        .iter()
        .filter(|(_, _, item)| !item.as_deref().is_some_and(|item| hidden.contains(item)))
        .map(|(zone, at, _)| (zone.clone(), *at))
        .collect();
    let Some(spot) = crate::play::start::course_start(
        course,
        zones.iter().map(|(zone, at)| (zone, *at)),
        Some(near.position),
        world
            .get_resource::<crate::terrain::FinishedHeightMap>()
            .map(crate::terrain::FinishedHeightMap::walkable_half_extent),
    ) else {
        let courses: BTreeSet<String> = zones.iter().map(|(zone, _)| zone.course.clone()).collect();
        return Err(if courses.contains(course) {
            format!("no start of {course:?} runs, so there is nowhere to start it from")
        } else {
            format!(
                "no course {course:?} runs in this world; {}",
                names_there(&courses, "courses")
            )
        });
    };
    if !crate::play::start::has_finish(course, zones.iter().map(|(zone, at)| (zone, *at))) {
        return Err(format!(
            "no finish of {course:?} runs, so no run of it can begin: entering its start \
             starts nothing until a finish stands"
        ));
    }
    let clearance = world
        .get_resource::<crate::state::LiveAvatarRecord>()
        .map_or(crate::config::rover::SPAWN_HEIGHT_OFFSET, |live| {
            crate::player::set_down_height(&live.0.locomotion)
        });
    let deck = deck_at(world, spot.at);
    let pose = crate::player::go_to_facing_pose(
        world.resource::<crate::terrain::FinishedHeightMap>(),
        spot.at,
        spot.facing,
        clearance,
        deck,
    );
    let ended = world
        .get_resource::<PlayProgress>()
        .and_then(|progress| progress.run.as_ref().map(|run| run.course.clone()));
    world
        .resource_mut::<crate::player::PlayerMoveRequest>()
        .request(crate::player::PlayerMove::GoToFacing {
            at: spot.at,
            facing: spot.facing,
            deck,
        });
    // The world's games listening to the course start over with it (#2020).
    world
        .get_resource_or_init::<PlayResets>()
        .request_course_start(course);
    Ok(json!({
        "course": course,
        "position": hundredths3(pose.pos),
        "facing": [hundredths(spot.facing.x), hundredths(spot.facing.z)],
        "heading_deg": super::status::heading_deg(spot.facing),
        "run_ended": ended,
        "events_seq": world.resource::<EventSink>().0.last_seq(),
    }))
}

/// What a start's spot `at` stands on above the ground, found as the move
/// itself finds it ([`crate::player::deck_under`]), so `play start` answers
/// with the floor the body is set down on: a deck under the spot, or the
/// ground. `None` in a world without physics, or with no body.
fn deck_at(world: &mut World, at: Vec3) -> Option<f32> {
    use avian3d::prelude::{Sensor, SpatialQuery};
    use bevy::ecs::system::SystemState;
    let mut state = SystemState::<(
        Option<SpatialQuery>,
        Query<Entity, With<Sensor>>,
        Query<Entity, With<crate::state::LocalPlayer>>,
        Option<Res<crate::terrain::FinishedHeightMap>>,
    )>::new(world);
    let (spatial, sensors, body, heightmap) = state.get(world).ok()?;
    let filter = crate::player::ground_ray_filter(body.single().ok()?, sensors.iter());
    crate::player::deck_under(spatial.as_ref()?, &filter, heightmap.as_deref()?, at)
}

/// `play reset` (#2013, #2021): `name` starts over - the hunt of that name,
/// the game of that name, or both when both use it - by the request a
/// person's "Start ... over" makes, which the play runtime takes up at its
/// next step. A hunt: this visitor's finds in it are forgotten - its found
/// tokens show again, its count and clock restart, it is complete no more.
/// A game: its rules start over as the visit begins, with every hunt and
/// course they listen to. Best times stay; so does everything else.
/// Refused for a name no hunt standing and no game uses, naming those there
/// are. The answer says what started over (`started_over`: `hunt`,
/// `game`), and how many finds were `forgotten` in the hunt.
fn reset(world: &mut World, name: &str) -> Result<Value, String> {
    let hunts: BTreeSet<String> = world
        .query::<&PlayPiece>()
        .iter(world)
        .map(|piece| piece.hunt.clone())
        .collect();
    let games: BTreeSet<String> = world
        .get_resource::<crate::play::rules::RulesState>()
        .map(|state| state.games().map(str::to_owned).collect())
        .unwrap_or_default();
    let (hunt, game) = (hunts.contains(name), games.contains(name));
    if !hunt && !game {
        return Err(format!(
            "no hunt and no game {name:?} runs in this world; {}; {}",
            names_there(&hunts, "hunts"),
            names_there(&games, "games")
        ));
    }
    let forgotten = if hunt {
        world
            .get_resource::<PlayState>()
            .map_or(0, |state| state.found_in(name))
    } else {
        0
    };
    world.get_resource_or_init::<PlayResets>().request(name);
    let started_over: Vec<&str> = [(hunt, "hunt"), (game, "game")]
        .into_iter()
        .filter_map(|(is, what)| is.then_some(what))
        .collect();
    Ok(json!({
        "name": name,
        "started_over": started_over,
        "forgotten": forgotten,
        "events_seq": world.resource::<EventSink>().0.last_seq(),
    }))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::agent::control::events::EventLog;

    fn held(name: &str, seconds: f64, outcome: Option<BestOutcome>) -> Held {
        Held {
            name: name.into(),
            ms: millis(seconds),
            outcome,
            until: 1.0e9,
        }
    }

    /// #2012: each play message is an event of its own kind, its course or
    /// hunt named; a finish's time is to the millisecond and its
    /// `new_best` is what the panel weighed - as `status.play` says it -
    /// and nothing where the panel holds no such result.
    #[test]
    fn every_play_message_is_an_event_with_its_name() {
        let hold = PanelHold {
            finish: Some(held(
                "Ridge run",
                31.25,
                Some(BestOutcome::Better { previous: 33_000 }),
            )),
            hunts: vec![held(
                "Seeds",
                80.0,
                Some(BestOutcome::NotBetter { best: 70_000 }),
            )],
        };
        let kind =
            |event: PlayEvent| serde_json::to_value(event_kind(&event, Some(&hold))).unwrap();
        assert_eq!(
            kind(PlayEvent::RunStarted {
                course: "Ridge run".into(),
                gates: 3
            }),
            json!({"kind": "run_started", "course": "Ridge run", "gates": 3})
        );
        assert_eq!(
            kind(PlayEvent::GatePassed {
                course: "Ridge run".into(),
                passed: 1,
                gates: 3
            }),
            json!({"kind": "gate_passed", "course": "Ridge run", "passed": 1, "gates": 3})
        );
        assert_eq!(
            kind(PlayEvent::RunFinished {
                course: "Ridge run".into(),
                seconds: 31.250_4
            }),
            json!({"kind": "run_finished", "course": "Ridge run", "seconds": 31.25,
                   "new_best": true})
        );
        assert_eq!(
            kind(PlayEvent::RunFinished {
                course: "Ridge run".into(),
                seconds: 40.0
            })["new_best"],
            Value::Null,
            "not the finish the panel holds"
        );
        assert_eq!(
            kind(PlayEvent::RunAbandoned {
                course: "Ridge run".into(),
                reason: AbandonReason::Relocated
            }),
            json!({"kind": "run_abandoned", "course": "Ridge run", "reason": "relocated"})
        );
        assert_eq!(
            kind(PlayEvent::RunRefused {
                course: "Ridge run".into(),
                allowed: ZoneVehicles::Foot,
                winged: true
            }),
            json!({"kind": "run_refused", "course": "Ridge run", "allowed": "foot",
                   "winged": true})
        );
        assert_eq!(
            kind(PlayEvent::FinishTooEarly {
                course: "Ridge run".into(),
                gates_left: 2
            }),
            json!({"kind": "finish_too_early", "course": "Ridge run", "gates_left": 2})
        );
        assert_eq!(
            kind(PlayEvent::PieceFound {
                hunt: "Seeds".into(),
                found: 4,
                pieces: 10
            }),
            json!({"kind": "piece_found", "hunt": "Seeds", "found": 4, "pieces": 10})
        );
        assert_eq!(
            kind(PlayEvent::HuntCompleted {
                hunt: "Seeds".into(),
                seconds: 80.0,
                pieces: 10
            }),
            json!({"kind": "hunt_completed", "hunt": "Seeds", "seconds": 80.0, "pieces": 10,
                   "new_best": false})
        );
        assert_eq!(
            kind(PlayEvent::HuntCompleted {
                hunt: "Coin".into(),
                seconds: 0.0,
                pieces: 1
            })["new_best"],
            Value::Null,
            "a hunt of one piece is not weighed"
        );
        for reason in [
            AbandonReason::Travel,
            AbandonReason::BodySwap,
            AbandonReason::WorldRebuilt,
            AbandonReason::LeftWorld,
            AbandonReason::StoppedByWorld,
            AbandonReason::GameStartedOver,
        ] {
            assert!(!reason_word(reason).contains(' '));
        }
    }

    fn zone(course: &str, role: crate::pds::ZoneRole, order: u32) -> PlayZone {
        PlayZone {
            course: course.into(),
            role,
            order,
            vehicles: ZoneVehicles::Any,
            volume: crate::play::geometry::ZoneVolume {
                shape: crate::pds::ZoneShape::Box,
                size: Vec3::new(6.0, 4.0, 2.0),
            },
        }
    }

    /// A world in which the course `loop` (a start at z 0, gates 2 and 1 at
    /// z 40 and 20, a finish at z 60) and the hunt `gold` (two coins) run,
    /// as the record says and as their entities stand; the agent's body at
    /// z -30.
    fn playing() -> World {
        use crate::pds::{Generator, GeneratorKind, ZoneParams, ZoneRole};
        use crate::play::roster::tests::{absolute, record, token};
        let piece = |role, order| {
            Generator::from_kind(GeneratorKind::Zone(ZoneParams {
                course: "loop".into(),
                role,
                order,
                ..Default::default()
            }))
        };
        let mut world = World::new();
        world.insert_resource(crate::state::LiveRoomRecord(record(
            vec![
                ("start", piece(ZoneRole::Start, 1)),
                ("g1", piece(ZoneRole::Gate, 1)),
                ("g2", piece(ZoneRole::Gate, 2)),
                ("finish", piece(ZoneRole::Finish, 1)),
                ("coin", token("gold")),
            ],
            ["start", "g1", "g2", "finish", "coin", "coin"]
                .into_iter()
                .map(absolute)
                .collect(),
        )));
        for (role, order, z) in [
            (ZoneRole::Start, 1, 0.0),
            (ZoneRole::Gate, 2, 40.0),
            (ZoneRole::Gate, 1, 20.0),
            (ZoneRole::Finish, 1, 60.0),
        ] {
            world.spawn((
                zone("loop", role, order),
                GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            ));
        }
        for x in [5.0, -5.0] {
            world.spawn((
                PlayPiece {
                    hunt: "gold".into(),
                },
                GlobalTransform::from_translation(Vec3::new(x, 0.0, 10.0)),
            ));
        }
        world.spawn((
            crate::state::LocalPlayer,
            GlobalTransform::from_translation(Vec3::new(0.0, 1.0, -30.0)),
        ));
        world.init_resource::<PlayState>();
        world.init_resource::<crate::player::PlayerMoveRequest>();
        world.insert_resource(crate::terrain::FinishedHeightMap(
            bevy_symbios_ground::HeightMap::new(33, 33, 2.0),
            None,
        ));
        world.insert_resource(EventSink(Arc::new(EventLog::new(16, "test".into()))));
        world
    }

    /// #2012: `play check` answers each course and hunt with the World
    /// Editor's check of it and where its pieces stand: the gates in order
    /// with their order numbers, each token where it floats.
    #[test]
    fn the_check_names_each_course_and_hunt_and_where_they_stand() {
        let mut world = playing();
        let answer = check(&mut world).expect("in a world");
        let course = &answer["courses"][0];
        assert_eq!(course["course"], "loop");
        assert_eq!(course["ready"], true, "{course}");
        assert_eq!(course["summary"], "1 start, 2 gates, 1 finish");
        assert_eq!(course["starts"], json!([[0.0, 2.0, 0.0]]));
        assert_eq!(
            course["gates"],
            json!([
                {"order": 1, "at": [0.0, 2.0, 20.0]},
                {"order": 2, "at": [0.0, 2.0, 40.0]},
            ])
        );
        assert_eq!(course["finishes"], json!([[0.0, 2.0, 60.0]]));
        let hunt = &answer["hunts"][0];
        assert_eq!(hunt["hunt"], "gold");
        assert_eq!(hunt["ready"], true, "{hunt}");
        assert_eq!(hunt["summary"], "2 pieces in the world");
        assert_eq!(
            hunt["tokens"],
            json!([
                {"at": [-5.0, 1.0, 10.0], "found": false},
                {"at": [5.0, 1.0, 10.0], "found": false},
            ])
        );
        assert_eq!(answer["world_building"], false);

        world.remove_resource::<crate::state::LiveRoomRecord>();
        assert!(check(&mut world).is_err(), "no world, nothing to check");
    }

    /// #2019: `play check` answers each game beside the courses and hunts -
    /// ready or not, its problems and warnings, its count of rules - and
    /// lists each area by name with where it stands; what it says of the
    /// courses and the hunts is unchanged.
    #[test]
    fn the_check_names_each_game_and_where_each_area_stands() {
        use crate::pds::{
            Generator, GeneratorKind, NoParts, PieceParts, Rule, RuleAction, RuleTrigger,
            RulesParams, ZoneParams, ZoneRole,
        };
        use crate::play::roster::tests::absolute;
        let mut world = playing();
        let before = check(&mut world).expect("in a world");
        {
            let record = &mut world.resource_mut::<crate::state::LiveRoomRecord>().0;
            record.generators.insert(
                "plate".into(),
                Generator::from_kind(GeneratorKind::Zone(ZoneParams {
                    role: ZoneRole::Area,
                    ..Default::default()
                })),
            );
            record.placements.push(absolute("plate"));
            let hide = |piece: &str| {
                RuleAction::Hide(PieceParts {
                    piece: piece.into(),
                    ..Default::default()
                })
            };
            record.generators.insert(
                "Tower".into(),
                Generator::from_kind(GeneratorKind::Rules(RulesParams {
                    rules: vec![Rule::new(
                        RuleTrigger::VisitBegan(NoParts::default()),
                        vec![hide("g1"), hide("bars")],
                    )],
                    ..Default::default()
                })),
            );
        }
        let answer = check(&mut world).expect("in a world");
        assert_eq!(answer["courses"], before["courses"]);
        assert_eq!(answer["hunts"], before["hunts"]);
        let game = &answer["games"][0];
        assert_eq!(game["game"], "Tower");
        assert_eq!(game["ready"], false, "{game}");
        assert_eq!(game["rules"], 1);
        assert_eq!(game["summary"], "1 rule");
        assert_eq!(
            game["problems"],
            json!(["No piece `bars` is in this world, but it is named to show or hide in rule 1."])
        );
        assert_eq!(game["warnings"], json!([]));
        assert_eq!(
            answer["areas"],
            json!([{ "area": "plate", "at": [[0.0, 2.0, 0.0]], "inside": false }])
        );

        // #2027: in it once the running area's volume holds the body, and
        // still once the game hides it for having been entered.
        let mut stand = |x: f32| {
            let at = GlobalTransform::from_translation(Vec3::new(x, 0.0, -30.0));
            world.spawn((
                crate::play::PlayArea {
                    name: "plate".into(),
                    placement: 0,
                    path: vec![],
                    volume: zone("loop", ZoneRole::Area, 0).volume,
                },
                at,
            ));
            check(&mut world).expect("in a world")["areas"][0]["inside"].clone()
        };
        assert_eq!(stand(20.0), json!(false), "beside it");
        assert_eq!(stand(0.0), json!(true));
        world.insert_resource(crate::play::rules::HiddenPieces::of(&[("plate", "Tower")]));
        let answer = check(&mut world).expect("in a world");
        assert_eq!(answer["areas"][0]["inside"], json!(true), "hidden");
    }

    /// #2018: `play start` holds the spot inside the world's edge itself, so
    /// the body is never moved into the start it is to go through.
    #[test]
    fn a_start_at_the_worlds_edge_is_gone_to_from_the_side_with_room() {
        let mut world = playing();
        // The ground runs 32 m out: the start's back face on its edge.
        let moved = world
            .query::<(&PlayZone, &mut GlobalTransform)>()
            .iter_mut(&mut world)
            .filter(|(zone, _)| zone.role == crate::pds::ZoneRole::Start)
            .map(|(_, mut at)| *at = GlobalTransform::from_translation(Vec3::NEG_Z * 31.0))
            .count();
        assert_eq!(moved, 1);
        let answer = start(&mut world, "loop").expect("the course runs");
        assert_eq!(answer["facing"], json!([0.0, -1.0]), "{answer}");
        assert_eq!(answer["position"][2].as_f64(), Some(-27.0), "{answer}");
    }

    /// #2013: `play start` asks the body down before the start, facing the
    /// first gate, and says where; an unknown course is refused with the
    /// names there are.
    #[test]
    fn a_start_goes_before_the_start_and_an_unknown_course_is_named() {
        let mut world = playing();
        let answer = start(&mut world, "loop").expect("the course runs");
        assert_eq!(answer["course"], "loop");
        assert_eq!(answer["facing"], json!([0.0, 1.0]));
        assert_eq!(answer["heading_deg"], 180.0);
        let at = &answer["position"];
        assert_eq!(
            (at[0].as_f64(), at[2].as_f64()),
            (Some(0.0), Some(-4.0)),
            "{answer}"
        );
        assert!(answer["events_seq"].is_u64());
        let Some(crate::player::PlayerMove::GoToFacing { facing, .. }) = world
            .resource::<crate::player::PlayerMoveRequest>()
            .pending()
        else {
            panic!("no move asked");
        };
        assert!(facing.abs_diff_eq(Vec3::Z, 1e-5));
        assert_eq!(
            world.resource::<PlayResets>().pending_courses(),
            ["loop".to_owned()],
            "its games start over with it (#2020)"
        );

        let refused = start(&mut world, "Ridge").unwrap_err();
        assert!(refused.contains("\"loop\""), "{refused}");
        world.insert_resource(crate::state::TravelingTo {
            target_did: "did:plc:elsewhere".into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        assert!(start(&mut world, "loop").is_err(), "not while travelling");
    }

    /// #2013, #2021: `play reset` asks the runtime to start a hunt, a game,
    /// or both of one name over and says which, with how many finds it
    /// forgets; a name neither uses is refused, naming the hunts and games.
    #[test]
    fn a_reset_starts_a_hunt_a_game_or_both_over_and_names_what() {
        let games = |names: &[&str]| {
            crate::play::rules::RulesState::of(
                &names
                    .iter()
                    .map(|name| ((*name).to_owned(), crate::pds::RulesParams::default()))
                    .collect(),
            )
        };
        let mut world = playing();
        world.insert_resource(games(&["Tower"]));
        let answer = reset(&mut world, "gold").expect("the hunt runs");
        assert_eq!(answer["name"], "gold");
        assert_eq!(answer["started_over"], json!(["hunt"]));
        assert_eq!(answer["forgotten"], 0);
        let answer = reset(&mut world, "Tower").expect("the game runs");
        assert_eq!(answer["started_over"], json!(["game"]));
        assert_eq!(
            world.resource::<PlayResets>().pending(),
            ["gold".to_owned(), "Tower".to_owned()]
        );
        world.insert_resource(games(&["Tower", "gold"]));
        let answer = reset(&mut world, "gold").expect("both run");
        assert_eq!(answer["started_over"], json!(["hunt", "game"]));
        let refused = reset(&mut world, "silver").unwrap_err();
        assert!(refused.contains("\"gold\""), "{refused}");
        assert!(refused.contains("its games: \"Tower\""), "{refused}");
    }

    /// #2021: `play start` goes to a start no game hides, and refuses a
    /// course whose every start a game hides, naming the game.
    #[test]
    fn a_start_a_game_hides_is_refused_naming_the_game() {
        use crate::pds::ZoneRole;
        let mut world = playing();
        // A second start, placed by an item of its own; the first by "start".
        let mut starts = world.query::<(Entity, &PlayZone)>();
        let first = starts
            .iter(&world)
            .find(|(_, zone)| zone.role == ZoneRole::Start)
            .map(|(entity, _)| entity)
            .expect("a start");
        world
            .entity_mut(first)
            .insert(crate::world_builder::PrimMarker {
                generator_ref: "start".into(),
                path: Vec::new(),
            });
        world.spawn((
            zone("loop", ZoneRole::Start, 1),
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, 10.0)),
            crate::world_builder::PrimMarker {
                generator_ref: "start_2".into(),
                path: Vec::new(),
            },
        ));
        world.insert_resource(crate::play::rules::HiddenPieces::of(&[("start", "Tower")]));
        let answer = start(&mut world, "loop").expect("the second start stands");
        // Before the second start, 10 m along, not the nearer first one.
        assert_eq!(answer["position"][2].as_f64(), Some(6.0), "{answer}");

        world.insert_resource(crate::play::rules::HiddenPieces::of(&[
            ("start", "Tower"),
            ("start_2", "Garden"),
        ]));
        let refused = start(&mut world, "loop").unwrap_err();
        assert!(
            refused.contains("the game \"Tower\" hides every start"),
            "{refused}"
        );
    }

    /// #2021: each game's message is an event of its own kind, in the order
    /// the fixed step wrote them.
    #[test]
    fn the_rule_messages_reach_the_log_in_order() {
        use crate::play::rules::RuleEvent;
        let log = Arc::new(EventLog::new(16, "test".into()));
        let mut app = App::new();
        app.add_message::<RuleEvent>()
            .insert_resource(EventSink(Arc::clone(&log)))
            .add_systems(Update, record_rules);
        for event in [
            RuleEvent::RuleFired {
                game: "Tower".into(),
                rule: 2,
                wrong: true,
            },
            RuleEvent::TimerStarted {
                timer: "escape".into(),
                seconds: 90,
            },
            RuleEvent::TimerStopped {
                timer: "escape".into(),
            },
            RuleEvent::TimerRanOut {
                timer: "fuse".into(),
            },
        ] {
            app.world_mut().write_message(event);
        }
        app.update();
        app.update();
        let kinds: Vec<Value> = log
            .after(0, Duration::ZERO)
            .events
            .into_iter()
            .map(|event| serde_json::to_value(event.what).unwrap())
            .collect();
        assert_eq!(
            kinds,
            [
                json!({"kind": "rule_fired", "game": "Tower", "rule": 2, "wrong": true}),
                json!({"kind": "timer_started", "timer": "escape", "seconds": 90}),
                json!({"kind": "timer_stopped", "timer": "escape"}),
                json!({"kind": "timer_ran_out", "timer": "fuse"}),
            ]
        );
    }

    /// The system reads every message in order, after the panel has
    /// weighed them, and pushes one event each.
    #[test]
    fn the_play_messages_reach_the_log_in_order() {
        let log = Arc::new(EventLog::new(16, "test".into()));
        let mut app = App::new();
        app.add_message::<PlayEvent>()
            .insert_resource(EventSink(Arc::clone(&log)))
            .add_systems(Update, record_play);
        app.world_mut().write_message(PlayEvent::RunStarted {
            course: "loop".into(),
            gates: 0,
        });
        app.world_mut().write_message(PlayEvent::RunFinished {
            course: "loop".into(),
            seconds: 1.5,
        });
        app.update();
        app.update();
        let kinds: Vec<Value> = log
            .after(0, Duration::ZERO)
            .events
            .into_iter()
            .map(|event| serde_json::to_value(event.what).unwrap())
            .collect();
        assert_eq!(
            kinds,
            vec![
                json!({"kind": "run_started", "course": "loop", "gates": 0}),
                json!({"kind": "run_finished", "course": "loop", "seconds": 1.5,
                       "new_best": null}),
            ]
        );
    }
}
