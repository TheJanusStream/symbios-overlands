//! What writes into the travel journal (#2175): the worlds one comes to, the places one
//! finds there, whom one meets, and the games one brings to an end.
//!
//! **A place to find** is a board whose item's name holds [`PLACE`], and its first line
//! is what the place is called: so a seeded world has them, and so may any other.
//!
//! **A game is won** when a course is finished, a hunt is completed, or a rule shows a
//! piece whose name holds [`PRIZE`].

use bevy::prelude::*;

use super::book::{Journal, shortened};
use crate::life::meeting::{How, Known};
use crate::notify::Toasts;
use crate::pds::generator::{Generator, GeneratorKind, SignSource};
use crate::pds::rules::RuleAction;
use crate::pds::{Placement, RoomRecord};
use crate::play::PlayEvent;
use crate::play::rules::RuleEvent;
use crate::state::{CurrentRoomDid, LiveRoomRecord, LocalPlayer, TravelingTo};

use crate::world_builder::PlacementMarker;

/// What the name of an item holds that is the board of a place to find, and of one that
/// is a game's prize.
pub const PLACE: &str = "find_note";
pub const PRIZE: &str = "prize";

/// How long one is in a world before one has been there (s).
const STAY_S: f64 = 4.0;

/// How near its board a place is found, across the land and up or down (m).
const FOUND: f32 = 13.0;
const FOUND_UP: f32 = 6.0;

/// How often it is looked for places (s), and how long whoever is met waits for others,
/// so that they are told of together (s).
const EVERY_S: f64 = 0.25;
const TOGETHER_S: f64 = 2.5;

/// What the world one is in is called, and its owner's handle, as the interface shows
/// both: `ui::journal::mirror_called` writes it. Empty where neither is known.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Called {
    pub world: String,
    pub name: String,
    pub handle: String,
}

/// The day it is here, as `2027-01-02`.
pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// The first line of the first board in `thing`.
fn heading(thing: &Generator) -> Option<&str> {
    if let GeneratorKind::Sign {
        source: SignSource::Text(words),
        ..
    } = &thing.kind
    {
        let line = words.text.lines().next().unwrap_or_default().trim();
        return (!line.is_empty()).then_some(line);
    }
    thing.children.iter().find_map(heading)
}

/// The places there are to find in a world: which placement is the board of each, and
/// what it is called, as it is written down.
fn places(record: &RoomRecord) -> Vec<(usize, String)> {
    let board = |placement: &Placement| match placement {
        Placement::Absolute { generator_ref, .. } if generator_ref.contains(PLACE) => {
            heading(record.generators.get(generator_ref)?).map(shortened)
        }
        _ => None,
    };
    let all = record.placements.iter().enumerate();
    all.filter_map(|(k, placement)| Some((k, board(placement)?)))
        .collect()
}

/// Whether rule `rule` (counted from 1) of `game` shows a prize.
fn is_won(record: &RoomRecord, game: &str, rule: u32) -> bool {
    let Some(GeneratorKind::Rules(rules)) = record.generators.get(game).map(|game| &game.kind)
    else {
        return false;
    };
    let rule = (rule as usize)
        .checked_sub(1)
        .and_then(|k| rules.rules.get(k));
    rule.is_some_and(|rule| {
        rule.then
            .iter()
            .any(|action| matches!(action, RuleAction::Show(what) if what.piece.contains(PRIZE)))
    })
}

/// "a cow", "a cow and a goat", "a cow, a goat and 3 more".
fn listed(names: &[String]) -> String {
    const MOST: usize = 4;
    let named = |name: &String| {
        let an = name.starts_with(['a', 'e', 'i', 'o', 'u']);
        format!("{} {name}", if an { "an" } else { "a" })
    };
    let over = names.len().saturating_sub(MOST);
    // One more is said as quickly as its name.
    let shown = if over > 1 { MOST } else { names.len() };
    let mut all: Vec<String> = names[..shown].iter().map(named).collect();
    if over > 1 {
        all.push(format!("{over} more"));
    }
    match all.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, first)) => format!("{} and {last}", first.join(", ")),
    }
}

/// Where one is, for how long, and what there is to find. A stay ends with a journey to
/// another world, and when one leaves the game ([`leave`]).
#[derive(Resource, Default)]
pub(super) struct Stay {
    world: String,
    since: f64,
    has_arrived: bool,
    places: Vec<(usize, String)>,
    due: f64,
    /// Whom one has met for the first time and was not told yet, and since when.
    met: Vec<String>,
    met_at: f64,
}

/// Who comes back into the world they left the game in has come to it again, and may be
/// another.
pub(super) fn leave(mut stay: ResMut<Stay>) {
    *stay = Stay::default();
}

/// Writes down where one is and what one does there.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn write_down(
    time: Res<Time>,
    room: Option<Res<CurrentRoomDid>>,
    traveling: Option<Res<TravelingTo>>,
    record: Option<Res<LiveRoomRecord>>,
    called: Option<Res<Called>>,
    player: Query<&GlobalTransform, With<LocalPlayer>>,
    boards: Query<(&PlacementMarker, &GlobalTransform)>,
    mut known: MessageReader<Known>,
    mut play: MessageReader<PlayEvent>,
    mut rules: MessageReader<RuleEvent>,
    mut stay: ResMut<Stay>,
    mut journal: ResMut<Journal>,
    mut toasts: ResMut<Toasts>,
) {
    let now = time.elapsed_secs_f64();
    let (Some(room), None, Some(record), Ok(at)) = (&room, &traveling, &record, player.single())
    else {
        // On the way: what happens now is nowhere's. Who does not go after all is where
        // they were.
        known.clear();
        play.clear();
        rules.clear();
        return;
    };
    let world = room.0.as_str();
    let is_new = stay.world != world;
    if is_new {
        *stay = Stay {
            world: world.to_owned(),
            since: now,
            ..Stay::default()
        };
    }
    if is_new || record.is_changed() {
        stay.places = places(&record.0);
    }
    let stay = &mut *stay;
    // Borrowed bypassed, and marked where something was written: what is marked is saved.
    let book = journal.bypass_change_detection();
    let mut is_written = false;
    if !stay.has_arrived && now - stay.since >= STAY_S {
        stay.has_arrived = true;
        book.arrive(world, &today());
        is_written = true;
    }
    for event in play.read() {
        if let PlayEvent::RunFinished { course: game, .. }
        | PlayEvent::HuntCompleted { hunt: game, .. } = event
        {
            is_written |= book.win(world, game);
        }
    }
    for event in rules.read() {
        if let RuleEvent::RuleFired {
            game,
            rule,
            wrong: false,
        } = event
            && is_won(&record.0, game, *rule)
        {
            is_written |= book.win(world, game);
        }
    }
    for Known { who, how } in known.read() {
        match how {
            How::Met => {
                if book.meet(world, who, &today()) {
                    if stay.met.is_empty() {
                        stay.met_at = now;
                    }
                    stay.met.push(who.to_string());
                }
                // On this world's page, though one may have known them.
                is_written = true;
            }
            How::Stroked => is_written |= book.be_kind(who, false),
            How::Fed => is_written |= book.be_kind(who, true),
        }
    }
    if now >= stay.due {
        stay.due = now + EVERY_S;
        let here = at.translation();
        let has = |book: &Journal, place: &str| {
            let page = book.page(world);
            page.is_some_and(|page| page.places.iter().any(|found| found == place))
        };
        for (board, stands) in &boards {
            let Some((_, place)) = stay.places.iter().find(|(k, _)| *k == board.0) else {
                continue;
            };
            let off = stands.translation() - here;
            if off.xz().length() > FOUND || off.y.abs() > FOUND_UP || has(book, place) {
                continue;
            }
            if !book.find(world, place) {
                continue;
            }
            is_written = true;
            let all = stay.places.len();
            let found = stay.places.iter().filter(|(_, one)| has(book, one)).count();
            toasts.info(format!("Found: {place} ({found} of {all} here)"), now);
        }
        // What is still to be found, and what the world is called: both may change while
        // one is there.
        let left = stay.places.iter().filter(|(_, one)| !has(book, one));
        let left = left.count() as u32;
        is_written |= book.expect(world, left);
        if let Some(called) = called.filter(|called| called.world == world) {
            is_written |= book.call(world, &called.name, &called.handle);
        }
    }
    if !stay.met.is_empty() && now - stay.met_at >= TOGETHER_S {
        let met = std::mem::take(&mut stay.met);
        toasts.info(format!("Met for the first time: {}", listed(&met)), now);
    }
    if is_written {
        journal.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pds::sign_words::SignWords;
    use crate::state::EditableRecord;
    use bevy::ecs::system::RunSystemOnce;
    use overlands_worlds::room::build::build_room_with_source;
    use std::time::Duration;

    const HERE: &str = "did:plc:here";

    /// Every seeded world has places to find, each with a name of its own, and its game
    /// is won by one of its rules, which carries the name its course or its hunt has.
    #[test]
    fn a_seeded_world_has_places_and_a_game_to_win() {
        let mut games = 0;
        for seed in 0..6 {
            let record = build_room_with_source(seed, HERE, None);
            let mut names: Vec<String> = places(&record).into_iter().map(|one| one.1).collect();
            assert!((2..=5).contains(&names.len()), "{seed}: {names:?}");
            names.sort();
            names.dedup();
            assert_eq!(names.len(), places(&record).len(), "{seed}: {names:?}");
            assert!(names.iter().all(|name| name.len() > 3), "{names:?}");
            for (name, thing) in &record.generators {
                if let GeneratorKind::Rules(rules) = &thing.kind {
                    let count = rules.rules.len() as u32;
                    let won = (1..=count).filter(|&rule| is_won(&record, name, rule));
                    assert!(won.count() > 0, "{seed}: nobody wins {name}");
                    assert!(!is_won(&record, name, 0) && !is_won(&record, name, count + 1));
                    // The rules are counted from 1.
                    for (rule, k) in rules.rules.iter().zip(1..) {
                        let shows = rule.then.iter().any(|action| {
                            matches!(action, RuleAction::Show(what) if what.piece.contains(PRIZE))
                        });
                        assert_eq!(is_won(&record, name, k), shows, "{seed}: {name} {k}");
                    }
                    games += 1;
                }
            }
        }
        assert!(games > 0);
    }

    #[test]
    fn who_was_met_is_told_in_a_line() {
        let names = |count: usize| {
            let all = ["cow", "elk", "goat", "red fox", "owl", "hen", "pig"];
            all[..count]
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(listed(&names(0)), "");
        assert_eq!(listed(&names(1)), "a cow");
        assert_eq!(listed(&names(2)), "a cow and an elk");
        assert_eq!(
            listed(&names(5)),
            "a cow, an elk, a goat, a red fox and an owl"
        );
        assert_eq!(
            listed(&names(7)),
            "a cow, an elk, a goat, a red fox and 3 more"
        );
    }

    /// A world with a board at 30 m and one at 60 m, in it a player at the origin.
    fn app() -> (App, Entity) {
        let mut record = RoomRecord::default_for_did(HERE);
        record.placements.clear();
        let mut app = App::new();
        for (k, name) in ["The Three Piles", "The Long Table"]
            .into_iter()
            .enumerate()
        {
            let mut post = Generator::default_cuboid();
            let mut board = Generator::from_kind(GeneratorKind::default_sign());
            if let GeneratorKind::Sign { source, .. } = &mut board.kind {
                *source = SignSource::Text(SignWords::new(format!("{name}\n\nA line.")));
            }
            post.children.push(board);
            let item = format!("my_{PLACE}_{k}");
            record.placements.push(Placement::Absolute {
                generator_ref: item.clone(),
                transform: Default::default(),
                snap_to_terrain: true,
                avoid_water: false,
                avoid_water_clearance: Default::default(),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            });
            record.generators.insert(item, post);
            app.world_mut().spawn((
                PlacementMarker(k),
                GlobalTransform::from_xyz(30.0 * (k + 1) as f32, 1.0, 0.0),
            ));
        }
        app.init_resource::<Time>()
            .insert_resource(Called {
                world: HERE.into(),
                name: "Crow Harbour".into(),
                handle: "crow.example".into(),
            })
            .init_resource::<Journal>()
            .init_resource::<Toasts>()
            .init_resource::<Stay>()
            .insert_resource(CurrentRoomDid(HERE.into()))
            .insert_resource(LiveRoomRecord(record))
            .add_message::<Known>()
            .add_message::<PlayEvent>()
            .add_message::<RuleEvent>()
            .add_systems(Update, write_down);
        let player = (LocalPlayer, GlobalTransform::IDENTITY);
        let player = app.world_mut().spawn(player).id();
        (app, player)
    }

    fn pass(app: &mut App, seconds: f32) {
        for _ in 0..(seconds * 4.0).round() as usize {
            let mut time = app.world_mut().resource_mut::<Time>();
            time.advance_by(Duration::from_millis(250));
            app.update();
        }
    }

    fn page(app: &App) -> super::super::Page {
        let journal = app.world().resource::<Journal>();
        journal.page(HERE).cloned().unwrap_or_default()
    }

    fn told(app: &App) -> Vec<String> {
        let toasts = app.world().resource::<Toasts>();
        let shown = toasts.shown().into_iter();
        shown.map(|(_, text)| text.to_owned()).collect()
    }

    /// A journey that comes to nothing is no visit, and who leaves the game and comes back
    /// into the same world has come again: in another's journal, for the first time.
    #[test]
    fn who_comes_back_has_come_again() {
        let (mut app, _) = app();
        pass(&mut app, 5.0);
        app.insert_resource(TravelingTo {
            target_did: "did:plc:there".into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        pass(&mut app, 1.0);
        app.world_mut().remove_resource::<TravelingTo>();
        pass(&mut app, 6.0);
        assert_eq!(page(&app).visits, 1, "one never left");
        for visits in [2, 1] {
            app.world_mut().run_system_once(leave).expect("it runs");
            if visits == 1 {
                app.insert_resource(Journal::default());
            }
            pass(&mut app, 5.0);
            assert_eq!(page(&app).visits, visits);
            assert_eq!(page(&app).last, today());
        }
    }

    /// A place with a long name is found once, as it is written down.
    #[test]
    fn a_place_with_a_long_name_is_found_once() {
        let (mut app, player) = app();
        let mut record = app.world_mut().resource_mut::<LiveRoomRecord>();
        let post = record.0.generators.get_mut(&format!("my_{PLACE}_0"));
        let board = &mut post.expect("a board").children[0];
        let GeneratorKind::Sign { source, .. } = &mut board.kind else {
            panic!("no board");
        };
        *source = SignSource::Text(SignWords::new("The Long Table ".repeat(9)));
        pass(&mut app, 1.0);
        for x in [30.0, 60.0] {
            let at = GlobalTransform::from_xyz(x, 1.0, 0.0);
            app.world_mut().entity_mut(player).insert(at);
            pass(&mut app, 2.0);
        }
        assert_eq!(page(&app).places.len(), 2);
        assert_eq!(page(&app).left, 0);
        assert_eq!(told(&app).len(), 2, "{:?}", told(&app));
    }

    /// One has been in a world after a few seconds there, and a place is found by who
    /// comes to its board: once, and told.
    #[test]
    fn a_place_is_found_by_who_comes_to_it() {
        let (mut app, player) = app();
        pass(&mut app, 2.0);
        assert_eq!(page(&app).visits, 0, "only passing through");
        pass(&mut app, 3.0);
        assert_eq!((page(&app).visits, page(&app).left), (1, 2));
        assert_eq!(page(&app).first, today());
        assert_eq!(page(&app).name, "Crow Harbour");
        assert_eq!(page(&app).handle, "crow.example");
        assert!(page(&app).places.is_empty() && told(&app).is_empty());

        let stand = |app: &mut App, x: f32, y: f32| {
            app.world_mut()
                .entity_mut(player)
                .insert(GlobalTransform::from_xyz(x, y, 0.0));
            pass(app, 1.0);
        };
        stand(&mut app, 30.0, 20.0);
        assert!(page(&app).places.is_empty(), "high over it");
        stand(&mut app, 20.0, 0.0);
        assert_eq!(page(&app).places, ["The Three Piles"]);
        assert_eq!(page(&app).left, 1);
        pass(&mut app, 3.0);
        assert_eq!(told(&app), ["Found: The Three Piles (1 of 2 here)"]);
        stand(&mut app, 55.0, 0.0);
        assert_eq!((page(&app).places.len(), page(&app).left), (2, 0));

        // On the way to another world nothing is written, and coming back is a visit.
        app.insert_resource(TravelingTo {
            target_did: "did:plc:there".into(),
            target_pos: None,
            target_label: None,
            phase: crate::state::TravelPhase::Fetching,
        });
        pass(&mut app, 9.0);
        assert_eq!(page(&app).visits, 1);
        app.world_mut().remove_resource::<TravelingTo>();
        app.insert_resource(CurrentRoomDid("did:plc:there".into()));
        pass(&mut app, 1.0);
        app.insert_resource(CurrentRoomDid(HERE.into()));
        pass(&mut app, 5.0);
        assert_eq!(page(&app).visits, 2);
    }

    /// Who is met for the first time is told of, the lot of them together; a game won
    /// stands on the page; and a journal into which nothing is written is not saved.
    #[test]
    fn whom_one_meets_and_what_one_wins() {
        let (mut app, _) = app();
        pass(&mut app, 5.0);
        app.world_mut().clear_trackers();
        let ticks = |app: &App| {
            let journal = app.world().resource_ref::<Journal>();
            journal.last_changed()
        };
        let before = ticks(&app);
        pass(&mut app, 3.0);
        assert_eq!(ticks(&app), before, "nothing happened");
        for (who, how) in [
            ("cow", How::Met),
            ("elk", How::Met),
            ("cow", How::Fed),
            ("cow", How::Met),
        ] {
            let who = who.into();
            app.world_mut().write_message(Known { who, how });
            pass(&mut app, 0.25);
        }
        assert!(told(&app).is_empty(), "not one by one");
        app.world_mut().write_message(PlayEvent::HuntCompleted {
            hunt: "Lanterns".into(),
            seconds: 12.0,
            pieces: 3,
        });
        pass(&mut app, 3.0);
        assert_eq!(told(&app), ["Met for the first time: a cow and an elk"]);
        assert_eq!(page(&app).met, ["cow", "elk"]);
        assert_eq!(page(&app).won, ["Lanterns"]);
        let journal = app.world().resource::<Journal>();
        assert!(journal.knows("cow").unwrap().fed && !journal.knows("elk").unwrap().fed);
        assert_ne!(ticks(&app), before);
    }
}
