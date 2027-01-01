//! A world's games in a Bevy app (#2020): a synthetic local body's
//! `Position` moved through areas, zones and tokens over fixed steps, as
//! `super::super::app_tests` moves it, with the rules chained after the
//! play kit's step as the play plugin chains them; and the reconcile that
//! shows and hides the pieces, run by hand in `PostUpdate`. Beside avian's
//! physics too: a hidden floor is fallen through, and a rule's move holds
//! under the body's interpolation.

use std::collections::BTreeSet;
use std::time::Duration;

use avian3d::prelude::{
    AngularVelocity, Collider, ColliderDisabled, LinearVelocity, Position, RigidBody,
    RigidBodyDisabled, Rotation,
};
use bevy::ecs::message::Messages;
use bevy::prelude::*;

use super::super::geometry::ZoneVolume;
use super::super::runtime::{PlayResets, PlayState, apply_resets, step_play};
use super::super::*;
use super::*;
use crate::pds::{
    AreaParts, CourseParts, EnterMode, EnteredParts, GameParts, GateParts, Generator,
    GeneratorKind, HuntParts, LeftParts, MessageParts, NoParts, PieceParts, Rule, RuleAction,
    RuleRepeat, RuleTrigger, RulesParams, SoundParts, StartTimerParts, TimerParts, ZoneRole,
    ZoneShape, ZoneVehicles,
};
use crate::player::{BodyRelocations, HumanoidPreset, RuleMoveRequest};
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer};
use crate::world_builder::{PrimMarker, WorldRebuilds};

const HZ: f64 = 64.0;
const DT: f64 = 1.0 / HZ;

/// Where a walker's centre goes: a metre over the ground the volumes stand
/// on, as a rule's move sets it down (`SPAWN_HEIGHT_OFFSET`).
const BODY_Y: f32 = 1.0;

/// A record whose games are `games`, and nothing else.
fn record(games: &[(&str, Vec<Rule>)]) -> LiveRoomRecord {
    LiveRoomRecord(crate::for_tests::record(
        games
            .iter()
            .map(|(name, rules)| {
                (
                    *name,
                    Generator::from_kind(GeneratorKind::Rules(RulesParams {
                        rules: rules.clone(),
                        ..Default::default()
                    })),
                )
            })
            .collect(),
        Vec::new(),
    ))
}

/// The play kit and the rules in `FixedPostUpdate`, the reconcile in
/// `PostUpdate`, in a world entered whose games are `games`, on flat
/// ground.
fn app(games: &[(&str, Vec<Rule>)]) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Time::<Fixed>::from_hz(HZ));
    install_play(&mut app, games);
    app
}

/// The play kit's and the games' messages and resources, the chain the
/// play plugin runs in `FixedPostUpdate` - after avian's step, as it orders
/// it - and the reconcile in `PostUpdate`.
fn install_play(app: &mut App, games: &[(&str, Vec<Rule>)]) {
    app.add_message::<PlayEvent>()
        .add_message::<RuleEvent>()
        .add_message::<crate::player::FacingSet>()
        .insert_resource(CurrentRoomDid("did:plc:world".into()))
        .insert_resource(record(games))
        .insert_resource(crate::terrain::FinishedHeightMap(
            bevy_symbios_ground::HeightMap::new(65, 65, 2.0),
            None,
        ))
        .init_resource::<PlayState>()
        .init_resource::<PlayProgress>()
        .init_resource::<BodyRelocations>()
        .init_resource::<WorldRebuilds>()
        .init_resource::<PlayResets>()
        .init_resource::<RulesState>()
        .init_resource::<HiddenPieces>()
        .init_resource::<RuleCues>()
        .init_resource::<RuleMoveRequest>()
        .add_systems(
            FixedPostUpdate,
            (
                apply_resets,
                step_play,
                step_rules,
                hidden_colliders_follow,
                hidden_water_follows,
                crate::player::aim_rule_move,
                crate::player::apply_rule_move,
            )
                .chain()
                .after(avian3d::prelude::PhysicsSystems::Last),
        );
    register_show_and_hide(app);
}

fn rule(when: RuleTrigger, then: Vec<RuleAction>) -> Rule {
    Rule::new(when, then)
}

fn every(mut rule: Rule) -> Rule {
    rule.repeat = RuleRepeat::Every;
    rule
}

fn begins() -> RuleTrigger {
    RuleTrigger::VisitBegan(NoParts::default())
}

fn entered(areas: &[&str], mode: EnterMode) -> RuleTrigger {
    RuleTrigger::Entered(EnteredParts {
        areas: areas.iter().map(|area| (*area).to_owned()).collect(),
        mode,
        ..Default::default()
    })
}

fn show(piece: &str) -> RuleAction {
    RuleAction::Show(PieceParts {
        piece: piece.into(),
        ..Default::default()
    })
}

fn hide(piece: &str) -> RuleAction {
    RuleAction::Hide(PieceParts {
        piece: piece.into(),
        ..Default::default()
    })
}

fn say(text: &str) -> RuleAction {
    RuleAction::Message(MessageParts {
        text: text.into(),
        ..Default::default()
    })
}

fn sound(sound: crate::pds::RuleSound) -> RuleAction {
    RuleAction::Sound(SoundParts {
        sound,
        ..Default::default()
    })
}

fn course(course: &str) -> CourseParts {
    CourseParts {
        course: course.into(),
        ..Default::default()
    }
}

fn hunt(hunt: &str) -> HuntParts {
    HuntParts {
        hunt: hunt.into(),
        ..Default::default()
    }
}

fn volume() -> ZoneVolume {
    ZoneVolume {
        shape: ZoneShape::Box,
        size: Vec3::new(6.0, 4.0, 2.0),
    }
}

/// An area of the item `name`, a box 6 m wide and 2 m deep across the +z
/// path, centred at `z`.
fn area(app: &mut App, name: &str, placement: usize, z: f32) -> Entity {
    app.world_mut()
        .spawn((
            PlayArea {
                name: name.into(),
                placement,
                path: Vec::new(),
                volume: volume(),
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
        ))
        .id()
}

/// A zone of the course `loop`, of the item `item`, centred at `z`.
fn zone(app: &mut App, item: &str, role: ZoneRole, order: u32, z: f32) -> Entity {
    app.world_mut()
        .spawn((
            PlayZone {
                course: "loop".into(),
                role,
                order,
                vehicles: ZoneVehicles::Any,
                volume: volume(),
            },
            PrimMarker {
                generator_ref: item.into(),
                path: Vec::new(),
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .id()
}

/// A collectible of `hunt`, of the item `item`, at `z`, with its token
/// drawn under it; returns the piece and its token.
fn token(app: &mut App, item: &str, hunt: &str, z: f32) -> (Entity, Entity) {
    let world = app.world_mut();
    let mesh = world
        .spawn((
            super::super::looks::TokenMotion { phase: 0.0 },
            Visibility::Inherited,
        ))
        .id();
    let piece = world
        .spawn((
            PlayPiece { hunt: hunt.into() },
            PrimMarker {
                generator_ref: item.into(),
                path: Vec::new(),
            },
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, z)),
            Visibility::Inherited,
        ))
        .add_child(mesh)
        .id();
    (piece, mesh)
}

/// A placed piece's anchor, as the executor spawns it for an absolute
/// placement of `name`, with one part under it.
fn placed(app: &mut App, name: &str) -> (Entity, Entity) {
    let world = app.world_mut();
    let part = world.spawn(Visibility::Inherited).id();
    let anchor = world
        .spawn((PlacedPiece(name.into()), Visibility::Inherited))
        .add_child(part)
        .id();
    (anchor, part)
}

fn body(app: &mut App, z: f32) -> Entity {
    app.world_mut()
        .spawn((
            LocalPlayer,
            HumanoidPreset,
            Position(Vec3::new(0.0, BODY_Y, z)),
            Rotation::default(),
            LinearVelocity::ZERO,
            AngularVelocity::ZERO,
        ))
        .id()
}

fn at(app: &App, body: Entity) -> Vec3 {
    app.world().get::<Position>(body).expect("a body").0
}

/// One fixed step with the body moved to `z` (at its own x and height) by
/// its own motion, then the reconcile, as a frame runs them.
fn walk_to(app: &mut App, body: Entity, z: f32) {
    let from = at(app, body);
    let to = Vec3::new(from.x, from.y, z);
    app.world_mut()
        .entity_mut(body)
        .insert((Position(to), LinearVelocity((to - from) / DT as f32)));
    frame(app);
}

/// A fixed step and the reconcile.
fn frame(app: &mut App) {
    app.world_mut().run_schedule(FixedPostUpdate);
    app.world_mut().run_schedule(PostUpdate);
}

/// Walk from where the body stands to `to` in half-metre steps; a step
/// that ends somewhere else - a game's rule moved the body - ends the walk
/// there.
fn walk(app: &mut App, body: Entity, to: f32) {
    let from = at(app, body).z;
    let stride = 0.5_f32.copysign(to - from);
    let steps = ((to - from) / stride).round() as i32;
    for k in 1..=steps {
        let z = from + stride * k as f32;
        walk_to(app, body, z);
        if at(app, body).z != z {
            return;
        }
    }
}

fn hidden(app: &App) -> BTreeSet<String> {
    app.world()
        .resource::<HiddenPieces>()
        .names()
        .cloned()
        .collect()
}

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

/// The lines the games queued since last asked.
fn lines(app: &mut App) -> Vec<String> {
    std::mem::take(&mut app.world_mut().resource_mut::<RuleCues>().messages)
}

fn play_events(app: &mut App) -> Vec<PlayEvent> {
    app.world_mut()
        .resource_mut::<Messages<PlayEvent>>()
        .drain()
        .collect()
}

fn rule_events(app: &mut App) -> Vec<RuleEvent> {
    app.world_mut()
        .resource_mut::<Messages<RuleEvent>>()
        .drain()
        .collect()
}

fn visibility(app: &App, entity: Entity) -> Visibility {
    *app.world().get::<Visibility>(entity).expect("a visibility")
}

fn visibility_changed(app: &App, entity: Entity) -> bevy::ecs::change_detection::Tick {
    app.world()
        .entity(entity)
        .get_change_ticks::<Visibility>()
        .expect("a visibility")
        .changed
}

fn resource_changed<T: Resource>(app: &App) -> bevy::ecs::change_detection::Tick {
    app.world()
        .get_resource_change_ticks::<T>()
        .expect("the resource")
        .changed
}

/// "The visit begins" hides a piece before the fixed step has ever run:
/// the reconcile reads what the games hide as the visit begins, so the
/// anchor is hidden in the first frame its entities exist. The step then
/// agrees, and from there nothing is stamped changed while nothing
/// changes: not the anchor's `Visibility`, not what the games hide, not
/// their state, not the panel's progress.
#[test]
fn the_visit_begins_hides_a_piece_before_it_is_drawn_and_nothing_is_stamped_after() {
    let mut app = app(&[("Garden", vec![rule(begins(), vec![hide("gold")])])]);
    let (gold, _) = placed(&mut app, "gold");
    let (rock, _) = placed(&mut app, "rock");
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(
        visibility(&app, gold),
        Visibility::Hidden,
        "the first frame"
    );
    assert_eq!(visibility(&app, rock), Visibility::Inherited);
    let stamped = visibility_changed(&app, gold);
    let rock_stamped = visibility_changed(&app, rock);

    let body = body(&mut app, -5.0);
    frame(&mut app);
    assert_eq!(hidden(&app), names(&["gold"]));
    assert_eq!(
        rule_events(&mut app),
        [RuleEvent::RuleFired {
            game: "Garden".into(),
            rule: 1,
            wrong: false
        }]
    );
    let before = (
        resource_changed::<HiddenPieces>(&app),
        resource_changed::<RulesState>(&app),
        resource_changed::<PlayProgress>(&app),
        resource_changed::<RuleCues>(&app),
        resource_changed::<RuleMoveRequest>(&app),
    );
    for _ in 0..8 {
        frame(&mut app);
    }
    walk(&mut app, body, -1.0);
    let after = (
        resource_changed::<HiddenPieces>(&app),
        resource_changed::<RulesState>(&app),
        resource_changed::<PlayProgress>(&app),
        resource_changed::<RuleCues>(&app),
        resource_changed::<RuleMoveRequest>(&app),
    );
    assert_eq!(after, before, "a quiet step stamped a resource");
    assert_eq!(visibility_changed(&app, gold), stamped, "the hidden anchor");
    assert_eq!(
        visibility_changed(&app, rock),
        rock_stamped,
        "the shown one"
    );
    assert_eq!(visibility(&app, gold), Visibility::Hidden);
}

/// An order of areas fires in order: a step back into the first area out
/// of turn is a wrong step that runs `wrong` and counts as the first step,
/// the area just passed entered again is none, and the last area fires;
/// `left` fires on leaving.
#[test]
fn an_order_of_areas_fires_in_order_and_a_wrong_step_runs_wrong() {
    let mut plates = rule(
        entered(&["p1", "p2", "p3"], EnterMode::Order),
        vec![hide("bars")],
    );
    plates.wrong = vec![say("Wrong")];
    let left = every(rule(
        RuleTrigger::Left(LeftParts {
            areas: vec!["p3".into()],
            ..Default::default()
        }),
        vec![sound(crate::pds::RuleSound::Bell)],
    ));
    let mut app = app(&[("Tower", vec![plates, left])]);
    area(&mut app, "p1", 0, 10.0);
    area(&mut app, "p2", 1, 20.0);
    area(&mut app, "p3", 2, 30.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    walk(&mut app, body, 22.0);
    assert!(lines(&mut app).is_empty());
    // Back out of p2 and through p1: out of turn, and the list's first.
    walk(&mut app, body, 5.0);
    assert_eq!(lines(&mut app), ["Wrong"]);
    assert!(hidden(&app).is_empty());
    // p1 again is the area just passed; then p2 and p3 in turn.
    walk(&mut app, body, 30.0);
    assert!(lines(&mut app).is_empty());
    assert_eq!(hidden(&app), names(&["bars"]));
    walk(&mut app, body, 35.0);
    assert_eq!(
        app.world().resource::<RuleCues>().sounds,
        [crate::pds::RuleSound::Bell],
        "left p3"
    );
}

/// The kit's events set rules off: a gate of an order passed, the run
/// finished, a hunt's piece found and the hunt completed, which shows the
/// piece it hid.
#[test]
fn the_kits_events_set_rules_off() {
    let gate = |gate| {
        RuleTrigger::GatePassed(GateParts {
            course: "loop".into(),
            gate,
            ..Default::default()
        })
    };
    let mut app = app(&[(
        "Garden",
        vec![
            rule(begins(), vec![hide("gold")]),
            rule(
                RuleTrigger::HuntCompleted(hunt("Seeds")),
                vec![show("gold")],
            ),
            rule(RuleTrigger::PieceFound(hunt("Seeds")), vec![say("found")]),
            rule(gate(Some(2)), vec![say("gate two")]),
            rule(gate(Some(1)), vec![say("gate one")]),
            every(rule(gate(None), vec![say("a gate")])),
            rule(
                RuleTrigger::RunFinished(course("loop")),
                vec![say("finished")],
            ),
        ],
    )]);
    zone(&mut app, "track", ZoneRole::Start, 0, 0.0);
    zone(&mut app, "track", ZoneRole::Gate, 1, 10.0);
    zone(&mut app, "track", ZoneRole::Finish, 0, 30.0);
    token(&mut app, "seed", "Seeds", 20.0);
    let body = body(&mut app, -5.0);
    frame(&mut app);
    assert_eq!(hidden(&app), names(&["gold"]));
    walk(&mut app, body, 35.0);
    assert_eq!(lines(&mut app), ["gate one", "a gate", "found", "finished"]);
    assert!(hidden(&app).is_empty(), "the hunt completed shows the gold");
}

/// A timer counts counted steps only: it pauses while the body is frozen,
/// shows in the panel with the time it has left, and runs out once after
/// its seconds; a stopped timer never runs out.
#[test]
fn a_timer_runs_out_after_its_counted_steps_and_pauses_while_frozen() {
    let ran_out = |timer: &str, text: &str| {
        every(rule(
            RuleTrigger::TimerRanOut(TimerParts {
                timer: timer.into(),
                ..Default::default()
            }),
            vec![say(text)],
        ))
    };
    let start = |timer: &str| {
        RuleAction::StartTimer(StartTimerParts {
            timer: timer.into(),
            seconds: 1,
            ..Default::default()
        })
    };
    let mut app = app(&[(
        "Tower",
        vec![
            rule(begins(), vec![start("Escape"), start("Fuse")]),
            ran_out("Escape", "Time is up"),
            ran_out("Fuse", "Boom"),
            rule(
                entered(&["door"], EnterMode::Any),
                vec![RuleAction::StopTimer(TimerParts {
                    timer: "Fuse".into(),
                    ..Default::default()
                })],
            ),
        ],
    )]);
    area(&mut app, "door", 0, 3.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    // Into the door, five steps on: the fuse stops.
    walk(&mut app, body, 2.5);
    for _ in 0..27 {
        frame(&mut app);
    }
    app.world_mut().entity_mut(body).insert(RigidBodyDisabled);
    for _ in 0..200 {
        frame(&mut app);
    }
    let timers = app.world().resource::<PlayProgress>().timers.clone();
    assert_eq!(timers.len(), 1, "{timers:?}");
    assert_eq!(timers[0].timer, "Escape");
    assert!(
        (timers[0].seconds_left - 0.5).abs() < 1e-9,
        "frozen at half its second: {timers:?}"
    );
    app.world_mut()
        .entity_mut(body)
        .remove::<RigidBodyDisabled>();
    for _ in 0..31 {
        frame(&mut app);
    }
    assert!(lines(&mut app).is_empty());
    frame(&mut app);
    assert_eq!(lines(&mut app), ["Time is up"]);
    assert!(app.world().resource::<PlayProgress>().timers.is_empty());
    for _ in 0..200 {
        frame(&mut app);
    }
    assert!(lines(&mut app).is_empty(), "once, and the fuse never");
    let events = rule_events(&mut app);
    assert!(events.contains(&RuleEvent::TimerStopped {
        timer: "Fuse".into()
    }));
    assert!(events.contains(&RuleEvent::TimerRanOut {
        timer: "Escape".into()
    }));
}

/// A rule's moves keep the run: back to the gate passed last, and into an
/// area, the run goes on with its clock - no run ended, no relocation
/// counted, no area the body lands in entered - and it finishes.
#[test]
fn a_rules_moves_keep_the_run_going() {
    let mut app = app(&[(
        "Lava",
        vec![
            rule(
                entered(&["pit"], EnterMode::Any),
                vec![RuleAction::BackToGate(course("loop"))],
            ),
            rule(
                entered(&["chute"], EnterMode::Any),
                vec![RuleAction::MoveTo(AreaParts {
                    area: "ledge".into(),
                    ..Default::default()
                })],
            ),
            rule(entered(&["ledge"], EnterMode::Any), vec![say("ledge")]),
        ],
    )]);
    zone(&mut app, "track", ZoneRole::Start, 0, 0.0);
    zone(&mut app, "track", ZoneRole::Gate, 1, 10.0);
    zone(&mut app, "track", ZoneRole::Finish, 0, 40.0);
    area(&mut app, "pit", 0, 20.0);
    area(&mut app, "chute", 1, 30.0);
    area(&mut app, "ledge", 2, 50.0);
    let body = body(&mut app, -5.0);
    frame(&mut app);
    let relocations = app.world().resource::<BodyRelocations>().count();
    // Into the pit, which sends the body back.
    walk(&mut app, body, 25.0);
    // Set down before the gate, facing on toward the finish.
    let landed = at(&app, body);
    assert!(
        (landed.z - (10.0 - 1.0 - crate::play::start::START_LEAD_M)).abs() < 1e-4,
        "{landed}"
    );
    assert!(
        app.world()
            .resource::<RuleMoveRequest>()
            .pending()
            .is_none()
    );
    let seconds = |app: &App| {
        let run = app.world().resource::<PlayProgress>().run.clone();
        run.expect("the run goes on").seconds
    };
    let clock = seconds(&app);
    frame(&mut app);
    assert!(seconds(&app) > clock, "its clock goes on");
    walk(&mut app, body, 35.0);
    let landed = at(&app, body);
    assert!(
        landed.abs_diff_eq(Vec3::new(0.0, BODY_Y, 50.0), 1e-4),
        "in the ledge: {landed}"
    );
    frame(&mut app);
    walk(&mut app, body, 39.0);
    let events = play_events(&mut app);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, PlayEvent::RunAbandoned { .. })),
        "{events:?}"
    );
    assert!(
        matches!(events.last(), Some(PlayEvent::RunFinished { .. })),
        "{events:?}"
    );
    assert!(
        lines(&mut app).is_empty(),
        "landing in the ledge entered it"
    );
    assert_eq!(
        app.world().resource::<BodyRelocations>().count(),
        relocations,
        "a rule's move is no relocation"
    );
}

/// A game started over takes its effects away, starts the hunts it listens
/// to over and runs "the visit begins" again; a hunt started over, and a
/// course gone to the start of, start over the games listening to them.
#[test]
fn games_start_over_with_the_hunts_and_courses_they_listen_to() {
    let mut app = app(&[
        (
            "Garden",
            vec![
                rule(begins(), vec![hide("gold")]),
                rule(
                    RuleTrigger::HuntCompleted(hunt("Seeds")),
                    vec![show("gold")],
                ),
            ],
        ),
        (
            "Lava",
            vec![rule(
                RuleTrigger::RunStarted(course("loop")),
                vec![hide("lid")],
            )],
        ),
    ]);
    zone(&mut app, "track", ZoneRole::Start, 0, 30.0);
    zone(&mut app, "track", ZoneRole::Finish, 0, 60.0);
    let (seed, mesh) = token(&mut app, "seed", "Seeds", 10.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    walk(&mut app, body, 12.0);
    assert!(hidden(&app).is_empty(), "the hunt completed");
    assert_eq!(visibility(&app, mesh), Visibility::Hidden, "found");

    let ask = |app: &mut App, name: &str| {
        app.world_mut().resource_mut::<PlayResets>().request(name);
        frame(app);
    };
    ask(&mut app, "Garden");
    assert_eq!(hidden(&app), names(&["gold"]));
    assert_eq!(visibility(&app, mesh), Visibility::Inherited, "Seeds over");
    let state = app.world().resource::<PlayState>();
    assert_eq!(state.found_in("Seeds"), 0);
    assert!(!state.is_found(seed));

    walk(&mut app, body, 0.0);
    walk(&mut app, body, 12.0);
    assert!(hidden(&app).is_empty());
    ask(&mut app, "Seeds");
    assert_eq!(hidden(&app), names(&["gold"]), "Garden listens to Seeds");

    walk(&mut app, body, 31.0);
    assert_eq!(hidden(&app), names(&["gold", "lid"]), "the run started");
    app.world_mut()
        .resource_mut::<PlayResets>()
        .request_course_start("loop");
    frame(&mut app);
    assert_eq!(hidden(&app), names(&["gold"]), "Lava listens to loop");
    let events = play_events(&mut app);
    assert!(
        events.iter().any(|event| matches!(
            event,
            PlayEvent::RunAbandoned {
                reason: AbandonReason::GameStartedOver,
                ..
            }
        )),
        "{events:?}"
    );
}

/// An edit starts everything over, and so does a change to a Rules piece
/// alone, which rebuilds nothing.
#[test]
fn an_edit_and_a_change_of_a_game_start_everything_over() {
    let door = rule(entered(&["door"], EnterMode::Any), vec![hide("wall")]);
    let mut app = app(&[("Keep", vec![door.clone()])]);
    area(&mut app, "door", 0, 10.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    walk(&mut app, body, 12.0);
    assert_eq!(hidden(&app), names(&["wall"]));

    app.world_mut().resource_mut::<WorldRebuilds>().bump();
    frame(&mut app);
    assert!(hidden(&app).is_empty(), "the rebuild started it over");
    walk(&mut app, body, 0.0);
    walk(&mut app, body, 12.0);
    assert_eq!(hidden(&app), names(&["wall"]), "and it fires again");

    let edited = vec![door, rule(begins(), vec![say("Welcome")])];
    app.insert_resource(record(&[("Keep", edited)]));
    frame(&mut app);
    assert!(hidden(&app).is_empty(), "the game's change started it over");
    assert_eq!(lines(&mut app), ["Welcome"]);
}

/// What a game hides is not there for the visitor: its token is not found,
/// its finish ends no run, its area is not entered.
#[test]
fn a_hidden_token_finish_and_area_are_not_there() {
    let mut app = app(&[(
        "Dark",
        vec![
            rule(begins(), vec![hide("seed"), hide("goal"), hide("door")]),
            rule(entered(&["door"], EnterMode::Any), vec![say("door")]),
        ],
    )]);
    zone(&mut app, "track", ZoneRole::Start, 0, 0.0);
    zone(&mut app, "goal", ZoneRole::Finish, 0, 30.0);
    token(&mut app, "seed", "Seeds", 10.0);
    area(&mut app, "door", 0, 20.0);
    let body = body(&mut app, -5.0);
    frame(&mut app);
    walk(&mut app, body, 35.0);
    let progress = app.world().resource::<PlayProgress>().clone();
    assert!(progress.run.is_some(), "the hidden finish ended no run");
    assert_eq!(progress.hunts[0].found, 0, "the hidden token was not found");
    assert!(
        lines(&mut app).is_empty(),
        "the hidden area was not entered"
    );
}

/// The reconcile beside avian's physics, one fixed step per update, as
/// `tests/freeze_rigid_body.rs` stands it up, in a world whose record is
/// `record` and whose play kit has not run: what is hidden is what the
/// games hide as the visit begins.
fn physics_app(record: LiveRoomRecord) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
    ));
    app.init_asset::<Mesh>();
    app.add_plugins(crate::player::GamePhysics);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f64(DT),
    ));
    app.insert_resource(Time::<Fixed>::from_hz(HZ));
    app.insert_resource(record);
    register_show_and_hide(&mut app);
    app.finish();
    app.cleanup();
    app
}

/// With avian's physics: a floor a game hides is not drawn and does not
/// collide - a body falls through it - and shown again it holds a body.
/// The reconcile disables every collider of the floor's tree, the one
/// nested under its part too.
#[test]
fn a_hidden_floor_is_fallen_through_and_shown_it_holds() {
    let hides_floor = |hides: bool| {
        record(&[(
            "Trap",
            vec![rule(
                begins(),
                vec![if hides { hide("floor") } else { show("floor") }],
            )],
        )])
    };
    let mut app = physics_app(hides_floor(true));
    let world = app.world_mut();
    let slab = world
        .spawn((
            Collider::cuboid(20.0, 0.5, 20.0),
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    let nested = world
        .spawn((
            Collider::cuboid(1.0, 1.0, 1.0),
            Transform::from_xyz(15.0, 5.0, 0.0),
            Visibility::Inherited,
        ))
        .id();
    let part = world
        .spawn((Transform::default(), Visibility::Inherited))
        .add_child(nested)
        .id();
    let floor = world
        .spawn((
            PlacedPiece("floor".into()),
            RigidBody::Static,
            Transform::default(),
            Visibility::Inherited,
        ))
        .add_children(&[slab, part])
        .id();
    let drop_ball = |app: &mut App| {
        let ball = app
            .world_mut()
            .spawn((
                RigidBody::Dynamic,
                Collider::sphere(0.5),
                Transform::from_xyz(0.0, 3.0, 0.0),
            ))
            .id();
        for _ in 0..64 {
            app.update();
        }
        let y = app.world().get::<Position>(ball).expect("a dropped ball").y;
        app.world_mut().despawn(ball);
        y
    };
    let y = drop_ball(&mut app);
    assert_eq!(visibility(&app, floor), Visibility::Hidden);
    for collider in [slab, nested] {
        assert!(app.world().get::<ColliderDisabled>(collider).is_some());
    }
    assert!(y < -1.0, "fell through the hidden floor: {y}");

    app.insert_resource(hides_floor(false));
    let y = drop_ball(&mut app);
    assert_eq!(visibility(&app, floor), Visibility::Inherited);
    for collider in [slab, nested] {
        assert!(app.world().get::<ColliderDisabled>(collider).is_none());
    }
    // On the slab's top (its half height 0.25) by the ball's radius.
    assert!((0.7..0.85).contains(&y), "held by the floor shown: {y}");
}

/// A collider built late under a hidden anchor - a shape finished frames
/// after its piece - takes the hidden state too.
#[test]
fn a_collider_built_late_under_a_hidden_piece_is_disabled() {
    let mut app = physics_app(record(&[(
        "Garden",
        vec![rule(begins(), vec![hide("gold")])],
    )]));
    let world = app.world_mut();
    let part = world
        .spawn((Transform::default(), Visibility::Inherited))
        .id();
    world
        .spawn((
            PlacedPiece("gold".into()),
            RigidBody::Static,
            Transform::default(),
            Visibility::Inherited,
        ))
        .add_child(part);
    app.update();
    let late = app
        .world_mut()
        .spawn((Collider::sphere(1.0), Transform::default()))
        .id();
    app.world_mut().entity_mut(part).add_child(late);
    app.update();
    assert!(app.world().get::<ColliderDisabled>(late).is_some());
}

/// The game a rule starts over may be the one the rule is in: a chain that
/// starts itself over is cut at the cap, and the world goes on.
#[test]
fn a_game_that_starts_itself_over_is_cut_and_the_world_goes_on() {
    let mut app = app(&[(
        "Loop",
        vec![rule(
            begins(),
            vec![RuleAction::StartOver(GameParts {
                game: "Loop".into(),
                ..Default::default()
            })],
        )],
    )]);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    let fired = rule_events(&mut app)
        .iter()
        .filter(|event| matches!(event, RuleEvent::RuleFired { .. }))
        .count();
    assert_eq!(fired, book::MAX_FIRINGS_PER_CHAIN as usize);
    walk(&mut app, body, 3.0);
    assert!(rule_events(&mut app).is_empty());
}

/// A piece a game hides lets no particles go (critic M1): its emitters are
/// held from the first frame it is hidden - one built late under it too -
/// and let go in the step it shows; a piece the game leaves be keeps its
/// own going.
#[test]
fn a_hidden_piece_holds_its_emitters() {
    use crate::world_builder::particles::{EmitterHeld, emitter_for_tests};
    let mut app = app(&[(
        "Lamps",
        vec![
            rule(begins(), vec![hide("flame")]),
            rule(entered(&["door"], EnterMode::Any), vec![show("flame")]),
        ],
    )]);
    let (_, flame) = placed(&mut app, "flame");
    let (_, torch) = placed(&mut app, "torch");
    let sparks = app.world_mut().spawn(emitter_for_tests()).id();
    app.world_mut().entity_mut(flame).add_child(sparks);
    let glow = app.world_mut().spawn(emitter_for_tests()).id();
    app.world_mut().entity_mut(torch).add_child(glow);
    app.world_mut().run_schedule(PostUpdate);
    let held = |app: &App, entity: Entity| app.world().get::<EmitterHeld>(entity).is_some();
    assert!(held(&app, sparks), "held from the first frame");
    assert!(!held(&app, glow), "the torch's own goes on");

    let late = app.world_mut().spawn(emitter_for_tests()).id();
    app.world_mut().entity_mut(flame).add_child(late);
    app.world_mut().run_schedule(PostUpdate);
    assert!(held(&app, late), "built late under the hidden piece");

    area(&mut app, "door", 0, 10.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    walk(&mut app, body, 12.0);
    assert!(hidden(&app).is_empty());
    assert!(
        !held(&app, sparks) && !held(&app, late),
        "let go as it shows"
    );
}

/// The reconcile touches only the pieces whose state changed (critic L4):
/// a piece rebuilt while hidden is hidden again at once, and a piece a
/// step hides leaves the trees of the others alone - a collider under the
/// rock, set wrong by hand, stays as it is, while the wall's follow.
#[test]
fn only_the_pieces_shown_or_hidden_are_touched() {
    let mut app = app(&[(
        "Keep",
        vec![
            rule(begins(), vec![hide("gold")]),
            rule(entered(&["door"], EnterMode::Any), vec![hide("wall")]),
        ],
    )]);
    let (gold, _) = placed(&mut app, "gold");
    let (_, rock) = placed(&mut app, "rock");
    let (wall, wall_part) = placed(&mut app, "wall");
    let stray = app.world_mut().spawn(Collider::sphere(1.0)).id();
    app.world_mut().entity_mut(rock).add_child(stray);
    let brick = app.world_mut().spawn(Collider::sphere(1.0)).id();
    app.world_mut().entity_mut(wall_part).add_child(brick);
    area(&mut app, "door", 0, 10.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    assert_eq!(visibility(&app, gold), Visibility::Hidden);

    app.world_mut().entity_mut(gold).despawn();
    let (gold, _) = placed(&mut app, "gold");
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, gold), Visibility::Hidden, "rebuilt hidden");

    app.world_mut().entity_mut(stray).insert(ColliderDisabled);
    walk(&mut app, body, 12.0);
    assert_eq!(hidden(&app), names(&["gold", "wall"]));
    assert_eq!(visibility(&app, wall), Visibility::Hidden);
    assert!(
        app.world().get::<ColliderDisabled>(brick).is_some(),
        "the wall's tree followed"
    );
    assert!(
        app.world().get::<ColliderDisabled>(stray).is_some(),
        "the rock's tree was not walked"
    );
}

/// Before the step has seen a world, the reconcile hides what the games
/// hide as its visit begins, worked out once for each record (critic L7):
/// a record changed before the step catches up is worked out again.
#[test]
fn the_preview_follows_the_record_until_the_step_catches_up() {
    let mut app = app(&[("Garden", vec![rule(begins(), vec![hide("gold")])])]);
    let (gold, _) = placed(&mut app, "gold");
    let (rock, _) = placed(&mut app, "rock");
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, gold), Visibility::Hidden);
    let stamped = visibility_changed(&app, gold);
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(
        visibility_changed(&app, gold),
        stamped,
        "nothing to do again"
    );

    app.insert_resource(record(&[(
        "Garden",
        vec![rule(begins(), vec![hide("rock")])],
    )]));
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, gold), Visibility::Inherited);
    assert_eq!(visibility(&app, rock), Visibility::Hidden);
}

/// The colliders of a piece a step hides follow in that step (critic L1):
/// before the next physics step, in a frame that runs several, and before
/// the deck ray of a move in that step. What is drawn waits for
/// `PostUpdate`.
#[test]
fn a_piece_hidden_by_a_step_stops_colliding_in_that_step() {
    let mut app = app(&[(
        "Keep",
        vec![rule(entered(&["door"], EnterMode::Any), vec![hide("wall")])],
    )]);
    let (wall, part) = placed(&mut app, "wall");
    let brick = app.world_mut().spawn(Collider::sphere(1.0)).id();
    app.world_mut().entity_mut(part).add_child(brick);
    area(&mut app, "door", 0, 10.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    // Into the door by fixed steps alone, as a frame that runs several.
    for k in 1..=24 {
        let from = at(&app, body);
        let to = Vec3::new(from.x, from.y, 0.5 * k as f32);
        app.world_mut()
            .entity_mut(body)
            .insert((Position(to), LinearVelocity((to - from) / DT as f32)));
        app.world_mut().run_schedule(FixedPostUpdate);
    }
    assert_eq!(hidden(&app), names(&["wall"]));
    assert!(
        app.world().get::<ColliderDisabled>(brick).is_some(),
        "in the step"
    );
    assert_eq!(
        visibility(&app, wall),
        Visibility::Inherited,
        "not yet drawn"
    );
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, wall), Visibility::Hidden);
}

/// #2018: a rule's move back to a course with no run of it going sets the
/// body down where a run can begin: at the world's edge, on the side of the
/// start with room, so going ahead begins one.
#[test]
fn a_move_back_with_no_run_stands_where_one_can_begin() {
    let mut app = app(&[(
        "Lava",
        vec![rule(
            entered(&["pit"], EnterMode::Any),
            vec![RuleAction::BackToGate(course("loop"))],
        )],
    )]);
    // The ground runs 64 m out: the start's back face on its edge.
    zone(&mut app, "track", ZoneRole::Start, 0, -63.0);
    zone(&mut app, "track", ZoneRole::Gate, 1, -30.0);
    zone(&mut app, "track", ZoneRole::Finish, 0, 0.0);
    area(&mut app, "pit", 0, -40.0);
    let body = body(&mut app, -45.0);
    frame(&mut app);
    walk(&mut app, body, -36.0);
    let landed = at(&app, body).z;
    assert!(
        landed > -62.0 + 0.4 && landed < -50.0,
        "beside the start, on the side with room: {landed}"
    );
    assert!(play_events(&mut app).is_empty(), "no run yet");
    walk(&mut app, body, landed.round() - 4.0);
    assert!(
        play_events(&mut app)
            .iter()
            .any(|event| matches!(event, PlayEvent::RunStarted { .. })),
        "going ahead begins the run"
    );
}

/// #2023: the water of a piece goes with it, in the step that hides it -
/// before the next physics step floats a body in it - and comes back with
/// it. A pool built while its piece is hidden holds nothing either; another
/// piece's pool, the sea, and a lake that stands apart from its anchor stay
/// as they are; and what a scatter reads of the pools is the record's,
/// hidden or not. Nothing is stamped while nothing changes.
#[test]
fn a_hidden_pieces_water_goes_and_comes_back_with_it() {
    use crate::water::{WaterPlane, WaterSurfaces, bodies, bodies::WaterAt as _};
    use crate::world_builder::PlacementUnit;
    let mut app = app(&[(
        "Baths",
        vec![
            rule(entered(&["drain"], EnterMode::Any), vec![hide("pool")]),
            rule(entered(&["fill"], EnterMode::Any), vec![show("pool")]),
        ],
    )]);
    app.init_resource::<EditorOpen>();
    let plane = |owner: usize, x: f32, y: f32, depth: Option<f32>| WaterPlane {
        world_from_local: Transform::from_xyz(x, y, 0.0),
        local_half_extents: Vec2::splat(3.0),
        flow_strength: 0.0,
        owner,
        cells: None,
        depth,
        withheld: false,
    };
    // A dip in ground at 10 m holds the lake, placed by the pool's own unit.
    let mut ground = bevy_symbios_ground::HeightMap::new(61, 61, 1.0);
    for z in 0..61 {
        for x in 0..61 {
            let dip = Vec2::new(x as f32 - 50.0, z as f32 - 30.0).length();
            ground.set(x, z, if dip < 6.0 { 4.0 } else { 10.0 });
        }
    }
    let lake = bodies::lake(&ground, &Transform::from_xyz(20.0, 6.0, 0.0)).expect("a lake");
    app.insert_resource(WaterSurfaces {
        planes: vec![
            plane(3, 0.0, 1.0, Some(1.0)),
            plane(4, -10.0, 1.0, Some(1.0)),
            WaterPlane {
                local_half_extents: Vec2::splat(30.5),
                cells: Some(lake.cells.clone()),
                ..plane(3, 0.0, 6.0, None)
            },
        ],
        ..Default::default()
    });
    for (name, unit) in [("pool", 3), ("other", 4)] {
        let (anchor, _) = placed(&mut app, name);
        app.world_mut()
            .entity_mut(anchor)
            .insert(PlacementUnit(unit));
    }
    area(&mut app, "drain", 0, 10.0);
    area(&mut app, "fill", 1, 30.0);
    let body = body(&mut app, 0.0);
    let water = |app: &App| app.world().resource::<WaterSurfaces>().clone();
    let holds = |app: &App, x: f32| {
        let at = Vec3::new(x, 0.5, 0.0);
        let water = water(app);
        let (surface, query, signed) = (
            water.surface_at(at).is_some(),
            water.query(at).is_some(),
            water.query_signed(at).is_some(),
        );
        assert!(surface == query && query == signed, "one answer at {x}");
        surface
    };
    let step_to = |app: &mut App, z: f32| {
        let from = at(app, body);
        let to = Vec3::new(from.x, from.y, z);
        app.world_mut()
            .entity_mut(body)
            .insert((Position(to), LinearVelocity((to - from) / DT as f32)));
        app.world_mut().run_schedule(FixedPostUpdate);
    };
    frame(&mut app);
    assert!(holds(&app, 0.0) && holds(&app, -10.0) && holds(&app, 20.0));

    for k in 1..=24 {
        step_to(&mut app, 0.5 * k as f32);
    }
    assert_eq!(hidden(&app), names(&["pool"]));
    assert!(!holds(&app, 0.0), "gone in the step");
    assert!(holds(&app, -10.0), "another piece's pool");
    assert!(holds(&app, 20.0), "the lake, still drawn");
    assert!(
        water(&app)
            .for_scatter(Vec2::ZERO, Some(0.5))
            .water_at(0.0, 0.0)
            .is_some(),
        "what grows round the pool is the record's"
    );

    // Built again while hidden, its plane arrives holding water.
    app.world_mut().resource_mut::<WaterSurfaces>().planes[0].withheld = false;
    app.world_mut().run_schedule(PostUpdate);
    assert!(!holds(&app, 0.0), "a pool built since");
    let stamped = |app: &App| {
        app.world()
            .get_resource_change_ticks::<WaterSurfaces>()
            .expect("the registry")
            .changed
    };
    let before = stamped(&app);
    frame(&mut app);
    assert_eq!(stamped(&app), before, "nothing changed");

    // The editor draws it, and it is walked through as its walls are.
    app.world_mut().resource_mut::<EditorOpen>().0 = true;
    frame(&mut app);
    assert!(!holds(&app, 0.0), "a ghost holds nobody up");
    app.world_mut().resource_mut::<EditorOpen>().0 = false;

    walk(&mut app, body, 32.0);
    assert_eq!(hidden(&app), names(&[]));
    assert!(holds(&app, 0.0), "back with its piece");
}

/// During a journey a game's move is dropped, as the visitor's own moves
/// are refused: the journey sets the body down where it lands (critic D4).
/// Arrival moves nobody either; a start-over after the journey does.
#[test]
fn a_rules_move_is_dropped_during_a_journey() {
    let mut app = app(&[(
        "Tower",
        vec![rule(
            begins(),
            vec![RuleAction::MoveTo(AreaParts {
                area: "hall".into(),
                ..Default::default()
            })],
        )],
    )]);
    area(&mut app, "hall", 0, 30.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    assert_eq!(at(&app, body).z, 0.0, "arrival moves nobody");

    app.insert_resource(crate::state::TravelingTo {
        target_did: "did:plc:elsewhere".into(),
        target_pos: None,
        target_label: None,
        phase: crate::state::TravelPhase::Fetching,
    });
    app.world_mut()
        .resource_mut::<PlayResets>()
        .request("Tower");
    frame(&mut app);
    assert_eq!(at(&app, body).z, 0.0, "dropped during the journey");
    assert!(
        app.world()
            .resource::<RuleMoveRequest>()
            .pending()
            .is_none()
    );

    app.world_mut()
        .remove_resource::<crate::state::TravelingTo>();
    app.world_mut()
        .resource_mut::<PlayResets>()
        .request("Tower");
    frame(&mut app);
    assert!(
        (at(&app, body).z - 30.0).abs() < 1e-4,
        "made once the journey is over: {}",
        at(&app, body)
    );
}

/// The play kit and the rules beside avian's physics, chained after its
/// step as the play plugin chains them, one fixed step per update.
fn physics_play_app(games: &[(&str, Vec<Rule>)]) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
    ));
    app.init_asset::<Mesh>();
    app.add_plugins(crate::player::GamePhysics);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        Duration::from_secs_f64(DT),
    ));
    app.insert_resource(Time::<Fixed>::from_hz(HZ));
    install_play(&mut app, games);
    app.finish();
    app.cleanup();
    app
}

/// With avian's physics, the body's interpolation and the chain after
/// avian's step (critic D1): a rule's move sets the body down where it
/// lands and it stays there - neither avian's sync nor the easing puts it
/// back - and it is drawn where it stands.
#[test]
fn a_rules_move_holds_under_physics() {
    let mut app = physics_play_app(&[(
        "Lava",
        vec![rule(
            entered(&["chute"], EnterMode::Any),
            vec![RuleAction::MoveTo(AreaParts {
                area: "ledge".into(),
                ..Default::default()
            })],
        )],
    )]);
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(200.0, 1.0, 200.0),
        Transform::from_xyz(0.0, -0.5, 0.0),
    ));
    area(&mut app, "chute", 0, 10.0);
    area(&mut app, "ledge", 1, 40.0);
    let body = app
        .world_mut()
        .spawn((
            LocalPlayer,
            HumanoidPreset,
            RigidBody::Dynamic,
            Collider::capsule(0.4, 1.0),
            avian3d::prelude::LockedAxes::ROTATION_LOCKED,
            avian3d::prelude::TransformInterpolation,
            Transform::from_xyz(0.0, 1.0, 0.0),
        ))
        .id();
    // Pushed on along +z until a rule moves it: four seconds at most.
    for _ in 0..256 {
        if at(&app, body).z > 30.0 {
            break;
        }
        app.world_mut()
            .entity_mut(body)
            .insert(LinearVelocity(Vec3::new(0.0, 0.0, 6.0)));
        app.update();
    }
    let landed = at(&app, body);
    assert!(
        (landed.z - 40.0).abs() < 0.5,
        "moved to the ledge: {landed}"
    );
    for _ in 0..30 {
        app.update();
    }
    let stands = at(&app, body);
    assert!(
        (stands.z - 40.0).abs() < 0.5 && stands.x.abs() < 0.5,
        "it stays: {stands}"
    );
    let drawn = app
        .world()
        .get::<Transform>(body)
        .expect("a transform")
        .translation;
    assert!(
        drawn.distance(stands) < 0.1,
        "drawn where it stands: {drawn} and {stands}"
    );
}

/// The World Editor's sight of a hidden piece (#2021, the "ghost" answer,
/// [`EDITOR_SIGHT`]): while the editor is open on the owner's world a piece
/// a game hides is drawn - so it can be seen, clicked and moved - yet its
/// colliders stay disabled, its emitters held, and the play step still
/// does not find it. Closing the editor hides it again at once. The
/// editor's resource flipping reconciles each hidden anchor once; while it
/// stays as it was, nothing is stamped changed. A piece rebuilt, or hidden
/// or shown by a step, while the editor is open is drawn and withheld as
/// the game has it (#2021 critic L10).
#[test]
fn the_editor_draws_a_hidden_piece_and_keeps_it_withheld() {
    use crate::world_builder::particles::{EmitterHeld, emitter_for_tests};
    assert_eq!(EDITOR_SIGHT, EditorSight::Ghost, "the answer built");
    let mut app = app(&[(
        "Garden",
        vec![
            rule(begins(), vec![hide("gold"), hide("coin")]),
            rule(
                entered(&["plate"], EnterMode::Any),
                vec![hide("rock"), show("gold")],
            ),
        ],
    )]);
    app.init_resource::<EditorOpen>();
    let (gold, part) = placed(&mut app, "gold");
    let (rock, rock_part) = placed(&mut app, "rock");
    let rock_collider = app.world_mut().spawn(Collider::sphere(1.0)).id();
    app.world_mut()
        .entity_mut(rock_part)
        .add_child(rock_collider);
    area(&mut app, "plate", 0, 10.0);
    let collider = app.world_mut().spawn(Collider::sphere(1.0)).id();
    let sparks = app.world_mut().spawn(emitter_for_tests()).id();
    app.world_mut()
        .entity_mut(part)
        .add_children(&[collider, sparks]);
    token(&mut app, "coin", "gold", 4.0);
    let body = body(&mut app, 0.0);
    frame(&mut app);
    assert_eq!(visibility(&app, gold), Visibility::Hidden);
    let withheld = |app: &App| {
        app.world().get::<ColliderDisabled>(collider).is_some()
            && app.world().get::<EmitterHeld>(sparks).is_some()
    };
    assert!(withheld(&app));

    // The owner opens the editor: drawn, still withheld.
    app.world_mut().resource_mut::<EditorOpen>().0 = true;
    frame(&mut app);
    assert_eq!(visibility(&app, gold), Visibility::Inherited, "drawn");
    assert!(withheld(&app), "walk-through, its emitters held");
    assert_eq!(
        app.world().resource::<HiddenPieces>().hidden_by("gold"),
        Some("Garden"),
        "hidden still, by its game"
    );
    let stamped = (
        visibility_changed(&app, gold),
        visibility_changed(&app, rock),
    );
    for _ in 0..4 {
        frame(&mut app);
    }
    // Walked through the hidden token's spot: not found.
    walk(&mut app, body, 6.0);
    assert!(
        !play_events(&mut app)
            .iter()
            .any(|event| matches!(event, PlayEvent::PieceFound { .. })),
        "the play step does not find a hidden token"
    );
    assert_eq!(
        (
            visibility_changed(&app, gold),
            visibility_changed(&app, rock)
        ),
        stamped,
        "nothing stamped while the editor stays open"
    );

    // Closed: hidden again at once.
    app.world_mut().resource_mut::<EditorOpen>().0 = false;
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, gold), Visibility::Hidden, "hidden again");
    assert!(withheld(&app));
    assert_eq!(visibility(&app, rock), Visibility::Inherited);
    let stamped = visibility_changed(&app, gold);
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility_changed(&app, gold), stamped);

    // A piece built while the editor is open is drawn from its first
    // frame, and its colliders are withheld from the first, too.
    app.world_mut().resource_mut::<EditorOpen>().0 = true;
    app.world_mut().entity_mut(gold).despawn();
    let (gold, part) = placed(&mut app, "gold");
    let collider = app.world_mut().spawn(Collider::sphere(1.0)).id();
    app.world_mut().entity_mut(part).add_child(collider);
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(visibility(&app, gold), Visibility::Inherited);
    assert!(
        app.world().get::<ColliderDisabled>(collider).is_some(),
        "rebuilt, and still walk-through"
    );

    // A step while the editor is open: the plate hides the rock and shows
    // the gold. The rock stays drawn, as a ghost, and turns walk-through;
    // the gold turns solid. Closing the editor hides the rock alone.
    assert!(app.world().get::<ColliderDisabled>(rock_collider).is_none());
    walk(&mut app, body, 12.0);
    assert_eq!(
        app.world().resource::<HiddenPieces>().hidden_by("rock"),
        Some("Garden")
    );
    assert_eq!(visibility(&app, rock), Visibility::Inherited, "a ghost");
    assert!(
        app.world().get::<ColliderDisabled>(rock_collider).is_some(),
        "the rock walk-through"
    );
    assert_eq!(visibility(&app, gold), Visibility::Inherited);
    assert!(
        app.world().get::<ColliderDisabled>(collider).is_none(),
        "the gold solid"
    );
    app.world_mut().resource_mut::<EditorOpen>().0 = false;
    app.world_mut().run_schedule(PostUpdate);
    assert_eq!(
        visibility(&app, rock),
        Visibility::Hidden,
        "hidden for play"
    );
    assert_eq!(
        visibility(&app, gold),
        Visibility::Inherited,
        "shown by its game"
    );
}

/// Leaving the world for the loading screen forgets what its games hid
/// (#2021 critic D1): nothing steps while the next world loads, and a name
/// the last world hid must not mark its namesake there. With nothing to
/// forget, nothing is stamped (#1338).
#[test]
fn leaving_the_world_forgets_what_its_games_hid() {
    use bevy::ecs::system::RunSystemOnce as _;
    let mut world = World::new();
    world.insert_resource(HiddenPieces::of(&[("door", "Tower")]));
    world.run_system_once(forget_hidden).expect("it runs");
    assert!(world.resource::<HiddenPieces>().is_empty());
    world.clear_trackers();
    world.run_system_once(forget_hidden).expect("it runs");
    assert!(!world.resource_ref::<HiddenPieces>().is_changed());
}
