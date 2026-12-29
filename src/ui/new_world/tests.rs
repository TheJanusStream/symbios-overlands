//! The window as a person uses it, without a screen: the systems the game
//! runs, over a world of their own.

use bevy::tasks::AsyncComputeTaskPool;

use super::*;
use crate::pds::{Generator, Placement, RoomRecord, TransformData};
use crate::seeded::Recipe;
use crate::state::{CurrentRoomDid, LiveRoomRecord};
use crate::ui::toolbar::UiPanels;

const DID: &str = "did:plc:newworlds";

/// A world of `seed`'s with one thing its owner put there.
fn home(seed: u64) -> RoomRecord {
    let mut record = crate::worlds::build_room_of(Recipe::for_seed(seed), DID);
    record
        .generators
        .insert("bench".into(), Generator::default_cuboid());
    record.placements.push(Placement::Absolute {
        generator_ref: "bench".into(),
        transform: TransformData::default(),
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: Default::default(),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    });
    crate::ui::room::settle_edit(&mut record);
    record
}

fn app(record: RoomRecord) -> App {
    AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<NewWorld>()
        .init_resource::<UiPanels>()
        .init_resource::<crate::ui::undo::PendingUndoLabels>()
        .init_resource::<crate::notify::Toasts>()
        .init_resource::<crate::player::PlayerMoveRequest>()
        .init_resource::<crate::ui::room::RoomEditorState>()
        .insert_resource(
            crate::oauth::stand_in::stand_in_session(DID, "me.test").expect("a session"),
        )
        .insert_resource(CurrentRoomDid(DID.into()))
        .insert_resource(LiveRoomRecord(record))
        .add_systems(Update, (follow_new_world, land_new_world).chain());
    app
}

fn until(app: &mut App, what: &str, done: impl Fn(&World) -> bool) {
    for _ in 0..5_000 {
        app.update();
        if done(app.world()) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("{what} never came");
}

fn ask(app: &mut App, blueprint: Blueprint, for_good: bool) {
    let name = "Elsewhere".to_owned();
    app.world_mut().resource_mut::<NewWorld>().asked = Some(walk::Ask::Walk {
        blueprint,
        name,
        for_good,
    });
}

fn record(world: &World) -> &RoomRecord {
    &world.resource::<LiveRoomRecord>().0
}

fn stands_in(world: &World, blueprint: Blueprint) -> bool {
    record(world).grown.as_ref().and_then(|g| g.blueprint()) == Some(blueprint)
}

fn has_bench(world: &World) -> bool {
    let placements = record(world).placements.iter();
    placements
        .filter(|p| p.generator_ref() == Some("bench"))
        .count()
        == 1
}

/// Opening rolls round the world there is and touches nothing of it; opened
/// again, the window has what it had.
#[test]
fn opening_changes_nothing() {
    let mut app = app(home(151));
    let before = record(app.world()).clone();
    app.world_mut()
        .resource_scope(|world, mut state: Mut<NewWorld>| {
            let live = world.resource::<LiveRoomRecord>().0.clone();
            state.here = Here::of(&live, DID);
            let mut panels = world.resource_mut::<UiPanels>();
            state.open(&mut panels);
            state.explore(DID, 1.0, None);
            let exploring = state.exploring.as_mut().expect("a first roll");
            let first = exploring.rolls.open().clone();
            assert_eq!(first.tiles.len(), 6);
            assert_eq!(*first.made(), Blueprint::Own(Recipe::for_seed(151)));
            exploring.rolls.roll(vec![Blueprint::for_seed(3)], false);
            state.explore(DID, 2.0, None);
            let again = &state.exploring.as_ref().expect("the same").rolls;
            assert_eq!(*again.open(), first, "back on the world they are in");
            assert!(again.has_forward());
            state.explore("did:plc:somebodyelse", 3.0, None);
            let other = &state.exploring.as_ref().expect("another's").rolls;
            assert!(!other.has_forward() && !other.has_back());
        });
    app.update();
    assert!(!crate::pds::records_differ(record(app.world()), &before));
    assert!(app.world().resource::<UiPanels>().new_world);
}

/// Walking through two worlds, one after the other, takes what is the
/// owner's along each time, and Undo has the first world back as it was.
#[test]
fn a_walk_goes_on_and_comes_back_whole() {
    let mut app = app(home(151));
    let before = record(app.world()).clone();
    for seed in [5, 9] {
        let next = Blueprint::Own(Recipe::for_seed(seed));
        ask(&mut app, next, false);
        until(&mut app, "the world", |world| stands_in(world, next));
        assert!(has_bench(app.world()), "seed {seed}");
        let state = app.world().resource::<NewWorld>();
        assert_eq!(state.walk.trying(), Some("Elsewhere"));
    }
    app.world_mut().resource_mut::<NewWorld>().asked = Some(walk::Ask::Undo);
    app.update();
    assert!(!crate::pds::records_differ(record(app.world()), &before));
    assert_eq!(app.world().resource::<NewWorld>().walk.trying(), None);
}

/// With the lock off nothing comes along, and a world taken for good leaves
/// no bar behind.
#[test]
fn what_is_not_kept_stays_behind() {
    let mut app = app(home(151));
    app.world_mut().resource_mut::<NewWorld>().keeps_own = false;
    let next = Blueprint::Own(Recipe::for_seed(5));
    ask(&mut app, next, true);
    until(&mut app, "the world", |world| stands_in(world, next));
    assert!(!has_bench(app.world()));
    assert_eq!(app.world().resource::<NewWorld>().walk.trying(), None);
}

/// Another world in the live record - an undo in the editor, a load - ends
/// the walk: its bar is not over a world it does not speak of.
#[test]
fn a_walk_ends_with_its_world() {
    let mut app = app(home(151));
    let before = record(app.world()).clone();
    let next = Blueprint::Own(Recipe::for_seed(5));
    ask(&mut app, next, false);
    until(&mut app, "the world", |world| stands_in(world, next));
    app.update();
    assert!(app.world().resource::<NewWorld>().walk.trying().is_some());
    app.world_mut().resource_mut::<LiveRoomRecord>().0 = before;
    app.update();
    assert_eq!(app.world().resource::<NewWorld>().walk.trying(), None);
}
