//! The window as a person uses it, without a screen: the systems the game
//! runs, over an avatar of their own.

use bevy::tasks::AsyncComputeTaskPool;
use symbios_avatar::animal::species::Family;

use super::picks::Pick;
use super::wear::{Ask, Mine};
use super::*;
use crate::pds::Generator;
use crate::pds::avatar::looks;
use crate::seeded::avatar::breed::capital;
use crate::seeded::{AvatarKind, AvatarLine, ChassisFamily, FinishRegister, Hold, ThemeArchetype};
use crate::state::LiveAvatarRecord;
use crate::ui::rolling::lines::Lock;
use crate::ui::toolbar::UiPanels;

const DID: &str = "did:plc:newavatars";

fn recipe(seed: u64, kind: &str) -> AvatarRecipe {
    AvatarRecipe::for_seed(seed).with(&format!("kind={kind}"))
}

fn avatar(recipe: &AvatarRecipe) -> AvatarRecord {
    crate::vehicles::avatar_for_recipe(recipe)
}

fn app(record: AvatarRecord) -> App {
    AsyncComputeTaskPool::get_or_init(Default::default);
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<NewAvatar>()
        .init_resource::<UiPanels>()
        .init_resource::<crate::ui::undo::PendingUndoLabels>()
        .init_resource::<crate::notify::Toasts>()
        .init_resource::<crate::ui::avatar::AvatarEditorState>()
        .insert_resource(
            crate::oauth::stand_in::stand_in_session(DID, "me.test").expect("a session"),
        )
        .insert_resource(LiveAvatarRecord(record))
        .add_systems(Update, (follow_new_avatar, wear_new_avatar).chain());
    app
}

fn worn(app: &App) -> &AvatarRecord {
    &app.world().resource::<LiveAvatarRecord>().0
}

fn state(app: &mut App) -> Mut<'_, NewAvatar> {
    app.world_mut().resource_mut::<NewAvatar>()
}

/// Put `recipe` on and wait until it is.
fn put_on(app: &mut App, recipe: AvatarRecipe, for_good: bool) {
    state(app).asked = Some(Ask::Wear {
        candidate: Candidate::Rolled(recipe),
        name: "Somebody".into(),
        for_good,
    });
    for _ in 0..5_000 {
        app.update();
        let state = app.world().resource::<NewAvatar>();
        if state.asked.is_none() && state.wear.making().is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("it was never put on");
}

fn undo(app: &mut App) {
    state(app).asked = Some(Ask::Undo);
    app.update();
}

/// Opening rolls round what is worn and touches nothing of it; opened again,
/// the window has what it had.
#[test]
fn opening_changes_nothing() {
    let me = recipe(3, "person");
    let mut app = app(avatar(&me));
    let before = worn(&app).clone();
    let salt = crate::seeded::fnv1a_64(DID);
    app.world_mut()
        .resource_scope(|world, mut state: Mut<NewAvatar>| {
            let mut panels = world.resource_mut::<UiPanels>();
            panels.avatar = true;
            state.open(&mut panels);
            assert!(
                panels.new_avatar && !panels.avatar,
                "the editor steps aside"
            );
            // Nobody has said what it was rolled from but the person's number.
            state.worn.read(&before, salt);
            state.explore(DID, 1.0);
            let page = state.exploring.as_ref().expect("a first roll").rolls.open();
            assert_eq!(page.tiles.len(), FIGURES);
            let own = Candidate::Rolled(AvatarRecipe::for_seed(3));
            let is_named = AvatarRecipe::for_seed(3).kind == AvatarKind::Person;
            if is_named {
                assert!(*page.made() == own, "they are the first and picked");
            }
            let first = page.made().clone();
            state.explore(DID, 2.0);
            let again = state.exploring.as_ref().expect("the same").rolls.open();
            assert!(*again.made() == first);
            state.explore("did:plc:somebodyelse", 3.0);
            let other = &state.exploring.as_ref().expect("another's").rolls;
            assert!(!other.has_forward() && !other.has_back());
        });
    app.update();
    assert_eq!(*worn(&app), before);
}

/// Whoever wears what the window cannot name is the first tile all the same,
/// and what their account draws stands picked beside them.
#[test]
fn somebody_without_a_recipe_is_the_first_figure() {
    let salt = crate::seeded::fnv1a_64(DID);
    let mut state = NewAvatar::default();
    let of_a_few = AvatarRecipe::for_seed(3)
        .with("kind=person")
        .with("hair=9,clothes=11");
    state.worn.read(&avatar(&of_a_few), salt);
    state.explore(DID, 1.0);
    let page = state.exploring.as_ref().expect("a roll").rolls.open();
    assert!(page.tiles[0].recipe().is_none() && page.tiles[0].has_a_face());
    assert_eq!(page.picked, 1);
    assert_eq!(page.made().recipe(), Some(&AvatarRecipe::for_seed(salt)));
    assert_eq!(page.tiles.len(), FIGURES);
}

/// What was put on yesterday and saved is known by its recipe today, though a
/// record says none: its lines are there to go on from.
#[test]
fn yesterdays_avatar_is_known_again() {
    let salt = crate::seeded::fnv1a_64(DID);
    let settings = crate::state::LocalSettings::default();
    for kind in ["person", "boat/galleon"] {
        let made = recipe(3, kind).with("hair=9,clothes=11,paint=5,face=8");
        let mut app = app(avatar(&recipe(3, "person")));
        app.insert_resource(settings.clone());
        put_on(&mut app, made, true);
        let settings = app.world().resource::<crate::state::LocalSettings>();
        assert_eq!(settings.avatar_recipes, [made.line()]);
        let mut worn = super::wear::Worn::default();
        worn.remember(settings);
        worn.read(&avatar(&made), salt);
        assert!(worn.candidate == Some(Candidate::Rolled(made)), "{kind}");
    }
}

/// Two tried on one after the other, a craft between them, and Undo has the
/// first avatar back as it was.
#[test]
fn trying_on_comes_back_whole() {
    let me = recipe(3, "person");
    let mut app = app(avatar(&me));
    let before = worn(&app).clone();
    app.update();
    for next in [recipe(5, "beast/dog"), recipe(9, "boat/galleon")] {
        put_on(&mut app, next, false);
        assert_eq!(worn(&app).body, avatar(&next).body, "{}", next.line());
        let state = app.world().resource::<NewAvatar>();
        assert_eq!(state.wear.trying(), Some("Somebody"));
        assert!(state.worn.candidate == Some(Candidate::Rolled(next)));
        // Read again by the system that follows: nothing changed meanwhile.
        app.update();
        let state = app.world().resource::<NewAvatar>();
        assert!(state.wear.trying().is_some(), "taken for another's change");
    }
    undo(&mut app);
    assert_eq!(*worn(&app), before);
    assert_eq!(app.world().resource::<NewAvatar>().wear.trying(), None);
    // For good: there is no bar and no way back but the editor's undo.
    put_on(&mut app, recipe(5, "beast/dog"), true);
    assert_eq!(app.world().resource::<NewAvatar>().wear.trying(), None);
}

/// Something else put on meanwhile, from the inventory or by an undo in the
/// editor, ends the trying: Undo would take that away.
#[test]
fn another_avatar_ends_the_trying() {
    let mut app = app(avatar(&recipe(3, "person")));
    app.update();
    put_on(&mut app, recipe(5, "person"), false);
    app.world_mut().resource_mut::<LiveAvatarRecord>().0 = avatar(&recipe(8, "beast/cat"));
    app.update();
    app.update();
    assert_eq!(app.world().resource::<NewAvatar>().wear.trying(), None);
}

/// What was put on a craft goes along to the next one, through two of them, and
/// stays behind where that is asked for.
#[test]
fn parts_added_to_a_craft_come_along() {
    let mine = recipe(4, "boat/galleon");
    let mut record = avatar(&mine);
    let mut lamp = Generator::default_cuboid();
    lamp.transform.translation.0[1] = 3.25;
    record
        .body
        .visuals_mut()
        .expect("a craft")
        .children
        .push(lamp);
    let mut app = app(record);
    // As if she had been rolled here.
    let bare = Arc::new(avatar(&mine));
    state(&mut app).worn.know(mine, bare);
    let is_there = |app: &App| {
        let craft = worn(app).body.visuals().expect("a craft");
        let mut parts = craft.children.iter();
        parts.any(|part| part.transform.translation.0[1] == 3.25)
    };
    let salt = crate::seeded::fnv1a_64(DID);
    let record = worn(&app).clone();
    let mut now = state(&mut app);
    now.worn.read(&record, salt);
    let one = Mine::Parts {
        added: 1,
        changed: false,
    };
    assert_eq!(now.worn.mine, one);
    assert!(now.worn.candidate == Some(Candidate::Rolled(mine)));
    for next in [recipe(6, "airplane/biplane"), recipe(7, "boat/galleon")] {
        put_on(&mut app, next, false);
        assert!(is_there(&app), "{}", next.line());
        assert_eq!(app.world().resource::<NewAvatar>().worn.mine, one);
    }
    // Past somebody on foot as well.
    put_on(&mut app, recipe(5, "person"), false);
    put_on(&mut app, recipe(6, "airplane/biplane"), false);
    assert!(is_there(&app));
    state(&mut app).keeps_own = false;
    put_on(&mut app, recipe(8, "boat/galleon"), false);
    assert!(!is_there(&app));
    undo(&mut app);
    assert_eq!(*worn(&app), record);
}

/// What a person holds goes along to the next one and to an animal, with the
/// records it is kept in, and with the lock off it stays behind.
#[test]
fn held_things_come_along() {
    use crate::pds::avatar::AttachmentRecord;
    use crate::pds::avatar::body::ResolvedAttachment;
    let mut record = avatar(&recipe(3, "person"));
    let rigged = record.body.rigged_mut().expect("a body");
    rigged.attachments.push("3jzfcijpj2z2b".into());
    let resolved = rigged.resolved.as_mut().expect("a body");
    let lamp = Generator::default_cuboid();
    resolved.attachments.push(ResolvedAttachment {
        rkey: "3jzfcijpj2z2b".into(),
        record: AttachmentRecord::new(lamp, symbios_avatar::Socket::Crown),
    });
    let mut app = app(record.clone());
    let held = |app: &App| {
        let rigged = worn(app).body.rigged_ref().expect("a body");
        let resolved = rigged.resolved.as_ref().expect("a body");
        (rigged.attachments.len(), resolved.attachments.len())
    };
    for next in [recipe(5, "person"), recipe(6, "beast/dog")] {
        put_on(&mut app, next, false);
        assert_eq!(held(&app), (1, 1), "{}", next.line());
        assert_eq!(app.world().resource::<NewAvatar>().worn.mine, Mine::Held(1));
    }
    // A boat has no head for it: the next person has it again.
    put_on(&mut app, recipe(9, "boat/galleon"), false);
    let now = app.world().resource::<NewAvatar>();
    let next = Candidate::Rolled(recipe(5, "person"));
    assert_eq!(now.mine_for(&next), &Mine::Held(1));
    put_on(&mut app, recipe(5, "person"), false);
    assert_eq!(held(&app), (1, 1));
    state(&mut app).keeps_own = false;
    put_on(&mut app, recipe(7, "person"), false);
    assert_eq!(held(&app), (0, 0));
    // Asked for again, it comes from the avatar that had it.
    state(&mut app).keeps_own = true;
    put_on(&mut app, recipe(8, "person"), false);
    assert_eq!(held(&app), (1, 1));
    undo(&mut app);
    assert_eq!(*worn(&app), record);
}

fn seen(recipe: &AvatarRecipe, part: AvatarPart) -> Vec<looks::Look> {
    let body = crate::pds::avatar::rolled::body(recipe);
    looks::of(recipe, body.as_ref(), part, crate::vehicles::asks())
}

/// Every line has something to choose on every kind of body, but a craft's
/// shape, which has no names; and what is chosen is there and locked.
#[test]
fn every_line_can_be_chosen() {
    for kind in [
        "person",
        "beast/horse",
        "winged/raven",
        "winged/fruit-bat",
        "boat/galleon",
        "skiff",
    ] {
        let made = recipe(11, kind);
        let mut offers = Offers::new(&made, crate::vehicles::asks());
        while offers.go_on() {}
        for line in picks::lines(made.kind) {
            let mut picks = Picks::default();
            let mut dice = Dice::shaken(5.0, 7);
            let options = picks.options(line, &made, &[], Some(&offers));
            let has_no_names = match line {
                AvatarLine::Part(AvatarPart::Build) => matches!(made.kind, AvatarKind::Craft(_)),
                _ => false,
            };
            // A hearse comes in one paint.
            assert_eq!(options.is_empty(), has_no_names, "{kind} {line:?}");
            for (pick, choice) in options {
                assert!(!choice.blocked, "{kind} {line:?} {}", choice.label);
                match pick {
                    Pick::Kind(kind) => {
                        assert_eq!(picks.choose(pick, &made, &mut dice).kind, kind);
                    }
                    Pick::AnyOf(family) => {
                        let next = picks.choose(pick, &made, &mut dice);
                        assert_eq!(next.kind.chassis(), family);
                    }
                    Pick::Style(Some(style)) => {
                        assert_eq!(picks.choose(pick, &made, &mut dice).style, style);
                        assert_eq!(picks.lock(line), Lock::Exact);
                    }
                    Pick::Style(None) => {}
                    Pick::Finish(finish) => {
                        assert_eq!(picks.choose(pick, &made, &mut dice).finish, finish);
                    }
                    // Living bodies are seen to in the list's own tests.
                    Pick::Look(part, look) if matches!(made.kind, AvatarKind::Craft(_)) => {
                        let next = Search::new(&made, part, look, &offers, 3).found();
                        assert!(seen(&next, part).contains(&look), "{look:?}");
                    }
                    Pick::Look(..) => {}
                }
            }
        }
    }
}

/// A roll keeps what is locked, on all nine, and a locked part keeps the kind
/// it belongs to; without a lock the nine are of many kinds.
#[test]
fn a_roll_keeps_what_is_locked() {
    let made = recipe(3, "person");
    let mut dice = Dice::shaken(1.0, 7);
    let mut picks = Picks::default();
    let hair = AvatarLine::Part(AvatarPart::Hair);
    picks.set_lock(hair, Lock::Exact);
    assert_eq!(picks.keeps_kind(&made), Some(hair));
    let rolled = picks.roll(&made, false, FIGURES, &mut dice);
    assert_eq!(rolled.len(), FIGURES);
    for one in &rolled {
        assert_eq!(one.kind, AvatarKind::Person);
        assert_eq!(one.root(AvatarPart::Hair), made.root(AvatarPart::Hair));
    }
    // On a boat nobody sees the lock on hair, and it holds nothing.
    let boat = recipe(4, "boat/galleon");
    assert_eq!(picks.keeps_kind(&boat), None);
    // A style that is locked is on all; kinds go on being drawn.
    let mut picks = Picks::default();
    let boat = picks.choose(Pick::Style(Some(ThemeArchetype::ALL[2])), &boat, &mut dice);
    let rolled = picks.roll(&boat, false, FIGURES, &mut dice);
    assert!(rolled.iter().all(|one| one.style == ThemeArchetype::ALL[2]));
    let open = Picks::default().roll(&made, false, FIGURES, &mut dice);
    let mut kinds: Vec<String> = open.iter().map(|one| one.kind.label()).collect();
    kinds.sort();
    kinds.dedup();
    assert!(kinds.len() >= 6, "{kinds:?}");
    let has = |family| open.iter().any(|one| one.kind.chassis() == family);
    assert!(has(ChassisFamily::Humanoid) && has(ChassisFamily::Beast));
    // More like this: the same kind, each its own.
    let alike = Picks::default().roll(&made, true, FIGURES, &mut dice);
    assert!(
        alike
            .iter()
            .all(|one| one.kind == made.kind && *one != made)
    );
    // With hair and clothes locked the bodies in them differ, or one could not
    // tell the nine apart.
    let mut picks = Picks::default();
    picks.set_lock(hair, Lock::Exact);
    picks.set_lock(AvatarLine::Part(AvatarPart::Clothes), Lock::Exact);
    for one in picks.roll(&made, true, FIGURES, &mut dice) {
        assert_eq!(one.root(AvatarPart::Hair), made.root(AvatarPart::Hair));
        assert_ne!(one.root(AvatarPart::Frame), made.root(AvatarPart::Frame));
    }
}

/// The die of a line changes that line alone, whichever it is.
#[test]
fn a_die_rolls_its_own_line() {
    let made = recipe(3, "person");
    let mut dice = Dice::shaken(9.0, 7);
    let picks = Picks::default();
    for part in AvatarPart::ALL {
        let next = picks.reroll(AvatarLine::Part(part), &made, seen, &mut dice);
        for other in AvatarPart::ALL {
            let stays = next.root(other) == made.root(other);
            assert_eq!(stays, other != part, "{other:?} by the die of {part:?}");
        }
        assert_eq!((next.kind, next.style), (made.kind, made.style));
    }
    let extras = AvatarLine::Part(AvatarPart::Extras);
    let next = picks.reroll(extras, &made, seen, &mut dice);
    assert!(
        !seen(&next, AvatarPart::Extras)
            .iter()
            .any(|look| look.is_no_extras())
    );
    let mut only_boats = Picks::default();
    only_boats.holds.kind = Hold::Kind;
    let boat = recipe(4, "boat/galleon");
    let other = only_boats.reroll(AvatarLine::Kind, &boat, seen, &mut dice);
    assert!(other.kind != boat.kind && other.kind.chassis() == ChassisFamily::Boat);
    let finish = picks
        .reroll(AvatarLine::Finish, &boat, seen, &mut dice)
        .finish;
    assert_ne!(
        finish == FinishRegister::Bold,
        boat.finish == FinishRegister::Bold
    );
}

/// A slider of the living goes its whole length through what changes them.
#[test]
fn a_slider_is_all_of_what_it_does() {
    let made = recipe(3, "person");
    for line in [AvatarLine::Strange, AvatarLine::Cartoon] {
        for to in [0.0, 0.5, 1.0] {
            let next = picks::set(line, &made, to);
            assert!(
                (picks::shown(line, &next) - to).abs() < 0.011,
                "{line:?} {to}"
            );
        }
        let whole = picks::set(line, &made, 1.0);
        assert_eq!(whole.strange.max(whole.cartoon), 1.0);
    }
    let boat = recipe(4, "boat/galleon");
    assert_eq!(picks::set(AvatarLine::Wear, &boat, 0.25).wear, 0.25);
}

/// The animals are folded away by their families, and with them the crosses of
/// the one there is; everything else stands open.
#[test]
fn the_animals_are_folded_by_family() {
    let made = recipe(3, "beast/wolf");
    let kinds = Picks::default().options(AvatarLine::Kind, &made, &[], None);
    let fold = |name: &str| {
        let found = kinds.iter().find(|(_, choice)| choice.label == name);
        let (_, choice) = found.unwrap_or_else(|| panic!("no {name}"));
        choice.fold.as_deref()
    };
    assert_eq!(fold("Person"), None);
    assert_eq!(fold("Any animal"), None);
    assert_eq!(fold("Any boat"), None);
    for family in Family::all() {
        for species in family.species() {
            let name = capital(species.name);
            assert_eq!(
                fold(&name).map(str::to_lowercase).as_deref(),
                Some(family.name())
            );
        }
    }
    assert_eq!(fold("Wolf and fox"), Some("Wolf crossed with another"));
}

/// A kind that has not what is locked says so and is not to be had.
#[test]
fn a_list_says_what_goes() {
    let made = recipe(3, "person");
    let mut picks = Picks::default();
    picks.keep(AvatarLine::Part(AvatarPart::Hair));
    let kinds = picks.options(AvatarLine::Kind, &made, &[], None);
    let find = |name: &str| {
        let mut kinds = kinds.iter();
        let found = kinds.find(|(_, choice)| choice.label == name);
        &found.unwrap_or_else(|| panic!("no {name}")).1
    };
    assert!(!find("Person").blocked);
    let boat = find("Any boat");
    assert!(boat.blocked && boat.note.as_deref() == Some("Has no Hair, which is locked"));
    let heading = boat.heading.as_deref().expect("a heading");
    assert!(heading.starts_with("Boats - with "), "{heading}");
}
