//! Taking hold of a whole placed thing (#2080): which of a click's two
//! answers - the thing, or the part of it under the pointer - a click takes,
//! and when a thing may be held at all.
//!
//! #822-#824 made every click a deep pick: the exact node under the
//! pointer, whose edit changes every copy of its item. That is what
//! somebody sculpting wants, and never what somebody arranging does: a
//! person who clicks a bench means the bench. So the first click takes the
//! whole placement, a second click on the same spot goes to the part, and
//! from then on every click is a deep pick as before, until the parts are
//! left ([`RoomEditorState::among_parts`]).

use bevy::prelude::*;
use bevy_egui::egui;

use crate::pds::{GeneratorKind, Placement, RoomRecord};
use crate::ui::room::RoomEditorState;

/// How soon a second click is the second half of a double click (s).
const DOUBLE_CLICK_S: f64 = 0.4;

/// How far the pointer may stray (logical px) and still be on the same
/// spot: within a double click, or between the press and the release of one.
const CLICK_SLOP_PX: f32 = 6.0;

/// The handles shown on a whole thing: all of them, or one kind alone,
/// chosen on the bar beside it ([`super::bar`]).
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Handles {
    #[default]
    All,
    Move,
    Turn,
}

/// A click that took a whole thing: the first half of a double click, if
/// another follows.
#[derive(Clone, Copy, Debug)]
struct Click {
    at: f64,
    pos: Vec2,
    placement: usize,
}

/// What the pointer and the bar remember between frames.
#[derive(Resource, Default)]
pub(crate) struct Hold {
    pub(crate) handles: Handles,
    last: Option<Click>,
    /// Where the button went down in a world whose editor window is
    /// closed. Nothing is taken until it comes up on the same spot: with
    /// the window closed the person is walking about, and a press that
    /// turns into something else must leave no handles behind.
    pressed: Option<Vec2>,
    /// The press of this frame was the second half of a double click, and
    /// may not grab a handle of the thing the first half took.
    withheld: bool,
    /// The pointer has something else in hand ([`note_hands`]), and what is
    /// selected shows neither handles nor its box.
    pub(super) busy: bool,
}

impl Hold {
    /// Whether a press at `pos` is the second half of a double click.
    pub(super) fn is_second(&self, pos: Option<Vec2>, now: f64) -> bool {
        self.last.is_some_and(|last| {
            now - last.at <= DOUBLE_CLICK_S
                && pos.is_some_and(|pos| pos.distance(last.pos) <= CLICK_SLOP_PX)
        })
    }

    /// Whether a click took a thing so lately that the second half of a
    /// double click may still come: the bar keeps out from under the
    /// pointer until then ([`super::bar`]).
    pub(super) fn is_fresh(&self, now: f64) -> bool {
        self.last
            .is_some_and(|last| now - last.at <= DOUBLE_CLICK_S)
    }

    /// The placement the first half of a double click took, forgotten.
    pub(super) fn take_first(&mut self) -> Option<usize> {
        self.last.take().map(|last| last.placement)
    }

    /// Remember a click that took `placement` whole.
    pub(super) fn took(&mut self, placement: usize, pos: Option<Vec2>, now: f64) {
        self.last = pos.map(|pos| Click {
            at: now,
            pos,
            placement,
        });
    }

    /// The button went down at `pos`; `None` where that press can take
    /// nothing.
    pub(super) fn press(&mut self, pos: Option<Vec2>) {
        self.pressed = pos;
    }

    /// Whether a press waits for its release.
    pub(super) fn waits(&self) -> bool {
        self.pressed.is_some()
    }

    /// Whether the button coming up at `pos` ends a click begun there.
    pub(super) fn release(&mut self, pos: Option<Vec2>) -> bool {
        self.pressed
            .take()
            .zip(pos)
            .is_some_and(|(from, to)| from.distance(to) <= CLICK_SLOP_PX)
    }

    /// Keep this frame's press from grabbing a handle.
    pub(super) fn withhold(&mut self) {
        self.withheld = true;
    }

    /// Whether this frame's press is withheld, asked once.
    pub(super) fn take_withheld(&mut self) -> bool {
        self.withheld && std::mem::take(&mut self.withheld)
    }
}

/// A click with a thing in hand sets it down (#2083), and one while a line
/// is drawn makes a point (#2084). Neither may also be a pull at a handle of
/// what is selected: that would put a moved thing back where it was as the
/// button comes up.
pub(super) fn note_hands(
    carrying: Res<crate::ui::inventory::PendingGeneratorDrop>,
    laying: Res<super::lay::Laying>,
    mut hold: ResMut<Hold>,
) {
    let busy = carrying.generator_name.is_some() || laying.is_drawing();
    if hold.busy != busy {
        hold.busy = busy;
    }
}

/// The toolbar's panel, by the id it is shown under.
const TOOLBAR: &str = "overlands-toolbar";

/// Whether the pointer is on the program's own windows and bars rather than
/// on the world. egui alone does not say so of the toolbar: a panel lies in
/// its background layer, which it counts as the world behind, and a click on
/// a toolbar button would also let go of what is held (#2080).
pub(crate) fn pointer_on_interface(ctx: &egui::Context) -> bool {
    ctx.is_pointer_over_egui()
        || ctx
            .pointer_latest_pos()
            .is_some_and(|at| on_toolbar(ctx, at))
}

/// The same of a place on the screen: a finger's, which egui hears of only
/// after the frame it came down in.
pub(super) fn interface_at(ctx: &egui::Context, at: egui::Pos2) -> bool {
    ctx.layer_id_at(at)
        .is_some_and(|layer| layer.order != egui::Order::Background)
        || on_toolbar(ctx, at)
}

fn on_toolbar(ctx: &egui::Context, at: egui::Pos2) -> bool {
    egui::containers::panel::PanelState::load(ctx, egui::Id::new(TOOLBAR))
        .is_some_and(|bar| bar.outer_rect.contains(at))
}

/// Whether what is selected in the room may be held and changed: anything
/// while the World Editor is open on the owner's own world
/// ([`crate::ui::toolbar::RoomEditAccess::can_edit_room`], #1237 f142), and
/// a whole thing there with the window closed too (#2080). A part needs the
/// window: its tree and its numbers are there.
pub(crate) fn may_hold(window_open: bool, owns_room: bool, room: &RoomEditorState) -> bool {
    owns_room && (window_open || room.holds_whole())
}

/// Whether something is held with the World Editor closed. Its spinners
/// keep turning and no gizmo waits for them (#1604): only a part's pose is
/// baked into the record against its parents, never a placement's anchor.
pub(crate) fn held_lightly(window_open: bool, room: &RoomEditorState) -> bool {
    !window_open && room.holds_whole()
}

/// Whether the placement `index` is a thing to take hold of. The ground's
/// is not: what is built into the terrain item - a lake, a road network -
/// has no whole but the world, so a click there goes to the part.
pub(super) fn has_whole(record: &RoomRecord, index: usize) -> bool {
    record
        .placements
        .get(index)
        .and_then(Placement::generator_ref)
        .is_some_and(|name| {
            !record
                .generators
                .get(name)
                .is_some_and(|item| matches!(item.kind, GeneratorKind::Terrain(_)))
        })
}

/// What a person calls the placement `index`: the Catalogue's name for its
/// item where it came from there, or the item's own name with its
/// underscores as spaces.
pub(crate) fn name_of(record: &RoomRecord, index: usize) -> String {
    record
        .placements
        .get(index)
        .and_then(Placement::generator_ref)
        .map_or_else(|| String::from("thing"), item_name)
}

/// [`name_of`] an item. A copy's number (`park_bench_2`) is left out of the
/// Catalogue's name: it is the record's, not the thing's.
pub(crate) fn item_name(key: &str) -> String {
    let base = key
        .rsplit_once('_')
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map_or(key, |(base, _)| base);
    [key, base]
        .into_iter()
        .find_map(crate::catalogue::by_slug)
        .map_or_else(|| plain_name(base), |entry| entry.name().to_string())
}

/// An item's own name as a person would write it. What a seeding made is
/// named for the seeding's own bookkeeping (`settlement_prop_shanty`,
/// `settlement_c1_secondary_0`): only what it is, is kept.
fn plain_name(key: &str) -> String {
    let rest = ["settlement_prop_", crate::pds::geo_source::SEEDED_PREFIX]
        .into_iter()
        .find_map(|made| key.strip_prefix(made))
        .unwrap_or(key);
    let words = if rest.starts_with("settlement_") {
        String::from("building")
    } else {
        rest.replace('_', " ").trim().to_string()
    };
    let mut letters = words.chars();
    letters.next().map_or_else(
        || String::from("Thing"),
        |first| first.to_uppercase().chain(letters).collect(),
    )
}

/// How many copies of the item `name` the world's placements ask for: what
/// an edit of one of its parts changes.
pub(super) fn copies_of(record: &RoomRecord, name: &str) -> usize {
    record
        .placements
        .iter()
        .filter(|placement| placement.generator_ref() == Some(name))
        .map(|placement| match placement {
            Placement::Scatter { count, .. } => *count as usize,
            Placement::Grid { counts, .. } => counts
                .iter()
                .fold(1usize, |all, n| all.saturating_mul(*n as usize)),
            Placement::Instances { copies, .. } => copies.len(),
            Placement::Absolute { .. } | Placement::Unknown => 1,
        })
        .sum()
}

/// Give the placement `index` an item of its own: a copy of the one it
/// shares, under a name of its own, traits and all, so an edit of its parts
/// changes nothing else. The new item's name, or why there is none.
pub(super) fn make_its_own(record: &mut RoomRecord, index: usize) -> Result<String, String> {
    use crate::ui::room::caps::Cap;
    use crate::ui::room::generators::{GeneratorTreeSource, RoomTreeSource};
    const GONE: &str = "That thing is no longer there.";
    let old = record
        .placements
        .get(index)
        .and_then(Placement::generator_ref)
        .ok_or(GONE)?
        .to_string();
    let item = record.generators.get(&old).ok_or(GONE)?.clone();
    // A seeding takes back every item under its own names (#1647, #1005):
    // the owner's own is named past them.
    let ours = own_name(&old);
    let new = if ours == old {
        RoomTreeSource::new(record).add_root_copy(&old, item)
    } else {
        let mut item = item;
        crate::pds::rules::retarget_rule_refs(std::iter::once(&mut item), &old, &ours);
        RoomTreeSource::new(record).add_root(&ours, item)
    }
    .ok_or_else(|| Cap::Generators.full_reason())?;
    if let Some(traits) = record.traits.get(&old).cloned() {
        record.traits.insert(new.clone(), traits);
    }
    if let Some(
        Placement::Absolute { generator_ref, .. }
        | Placement::Scatter { generator_ref, .. }
        | Placement::Grid { generator_ref, .. }
        | Placement::Instances { generator_ref, .. },
    ) = record.placements.get_mut(index)
    {
        *generator_ref = new.clone();
    }
    Ok(new)
}

/// `name` without the prefix a seeding knows its own items by.
fn own_name(name: &str) -> String {
    let seeded = name
        .strip_prefix(crate::pds::geo_source::SEEDED_PREFIX)
        .map(str::to_string);
    match seeded {
        Some(rest) if !rest.is_empty() => rest,
        _ if crate::terrain::is_derived_generator_key(name) => String::from("my_building"),
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With a thing in hand nothing else has handles to pull at.
    #[test]
    fn a_thing_in_hand_leaves_no_handles_out() {
        let mut app = App::new();
        app.init_resource::<Hold>()
            .init_resource::<crate::ui::inventory::PendingGeneratorDrop>()
            .init_resource::<crate::editor_gizmo::lay::Laying>()
            .add_systems(Update, note_hands);
        app.world_mut()
            .resource_mut::<crate::ui::inventory::PendingGeneratorDrop>()
            .begin_placing("bench");
        app.update();
        assert!(app.world().resource::<Hold>().busy);
        app.world_mut()
            .resource_mut::<crate::ui::inventory::PendingGeneratorDrop>()
            .generator_name = None;
        app.update();
        assert!(!app.world().resource::<Hold>().busy);
    }

    /// The toolbar is no part of the world, whatever egui makes of it.
    #[test]
    fn the_toolbar_is_not_the_world() {
        let ctx = egui::Context::default();
        let on = |at: egui::Pos2| {
            let mut found = false;
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    events: vec![egui::Event::PointerMoved(at)],
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::Panel::top(TOOLBAR).show(ui, |ui| ui.label("People"));
                    found = pointer_on_interface(ui.ctx());
                });
                out.textures_delta.clear();
            }
            found
        };
        assert!(on(egui::pos2(400.0, 5.0)));
        assert!(!on(egui::pos2(400.0, 300.0)));
    }
    use crate::pds::{Fp, Generator, TransformData};

    fn absolute(name: &str) -> Placement {
        Placement::Absolute {
            generator_ref: name.into(),
            transform: TransformData::default(),
            snap_to_terrain: true,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    fn room(items: &[&str], placed: &[&str]) -> RoomRecord {
        let mut record = crate::seeded_defaults::build_room_for_did("did:plc:hold");
        record.generators.clear();
        record.traits.clear();
        record.placements = placed.iter().map(|name| absolute(name)).collect();
        for item in items {
            record
                .generators
                .insert((*item).into(), Generator::default_cuboid());
        }
        record
    }

    /// The second click counts within its time and on its spot, once.
    #[test]
    fn a_double_click_is_soon_and_on_the_spot() {
        let mut hold = Hold::default();
        let spot = Some(Vec2::new(100.0, 100.0));
        assert!(!hold.is_second(spot, 1.0), "nothing was clicked before");
        hold.took(3, spot, 1.0);
        assert!(hold.is_second(Some(Vec2::new(103.0, 98.0)), 1.3));
        assert!(!hold.is_second(spot, 1.5), "too late");
        assert!(
            !hold.is_second(Some(Vec2::new(120.0, 100.0)), 1.1),
            "elsewhere"
        );
        assert_eq!(hold.take_first(), Some(3));
        assert!(!hold.is_second(spot, 1.1), "a third click starts over");
    }

    /// With the window closed, a press that wanders off is no click.
    #[test]
    fn a_click_comes_up_where_it_went_down() {
        let mut hold = Hold::default();
        let spot = Some(Vec2::new(10.0, 10.0));
        hold.press(spot);
        assert!(hold.waits());
        assert!(hold.release(Some(Vec2::new(12.0, 11.0))));
        assert!(!hold.release(spot), "it is spent");
        hold.press(spot);
        assert!(!hold.release(Some(Vec2::new(60.0, 10.0))));
        hold.press(None);
        assert!(!hold.release(spot));
    }

    /// A visitor holds nothing, the owner a whole thing with the window
    /// closed and anything with it open.
    #[test]
    fn with_the_window_closed_only_a_whole_thing_is_held() {
        let mut state = RoomEditorState::default();
        assert!(!may_hold(false, true, &state));
        state.take_whole(2);
        assert!(may_hold(false, true, &state) && held_lightly(false, &state));
        assert!(!may_hold(false, false, &state), "a visitor");
        assert!(!held_lightly(true, &state));
        state.enter_parts("bench", Vec3::ZERO);
        assert!(!may_hold(false, true, &state), "a part needs the window");
        assert!(may_hold(true, true, &state));
        assert!(state.among_parts());
    }

    /// The ground has no whole to take hold of.
    #[test]
    fn the_ground_is_no_thing() {
        let mut record = room(&["bench", "ground"], &["ground", "bench", "gone"]);
        record.generators.insert(
            "ground".into(),
            Generator::from_kind(GeneratorKind::Terrain(Default::default())),
        );
        assert!(!has_whole(&record, 0));
        assert!(has_whole(&record, 1));
        assert!(!has_whole(&record, 9));
    }

    /// One of two benches made its own: the other keeps the item, the
    /// traits go with the copy, and the count under a part's edit drops.
    #[test]
    fn one_of_two_copies_gets_an_item_of_its_own() {
        let mut record = room(&["bench"], &["bench", "bench"]);
        record
            .traits
            .insert("bench".into(), vec!["sensor".to_string()]);
        assert_eq!(copies_of(&record, "bench"), 2);
        let own = make_its_own(&mut record, 1).expect("room for one more");
        assert_ne!(own, "bench");
        assert_eq!(record.placements[0].generator_ref(), Some("bench"));
        assert_eq!(record.placements[1].generator_ref(), Some(own.as_str()));
        assert_eq!(record.generators[&own], record.generators["bench"]);
        assert_eq!(record.traits[&own], ["sensor"]);
        assert_eq!(copies_of(&record, "bench"), 1);
        assert!(make_its_own(&mut record, 7).is_err());
    }

    /// An item the seeding owns is copied to a name the seeding leaves
    /// alone, or the next one would take the person's own away.
    #[test]
    fn a_seeded_items_copy_is_the_owners() {
        for seeded in ["kiez_tree", "lot_building_7_3"] {
            let mut record = room(&[seeded], &[seeded, seeded]);
            let own = make_its_own(&mut record, 0).expect("made");
            assert!(
                !crate::pds::geo_source::is_seeded_generator(&own)
                    && !crate::terrain::is_derived_generator_key(&own),
                "{own}"
            );
        }
    }

    /// A thing is called what a person would call it: by the Catalogue's
    /// name, a copy's number left out, or by its own without what a seeding
    /// writes before it.
    #[test]
    fn a_thing_has_a_name_a_person_can_read() {
        let entry = crate::catalogue::by_slug("street_lamp").expect("a lamp");
        assert_eq!(item_name("street_lamp"), entry.name());
        assert_eq!(item_name("street_lamp_2"), entry.name());
        assert_eq!(item_name("my_old_boat"), "My old boat");
        assert_eq!(item_name("settlement_prop_shanty"), "Shanty");
        assert_eq!(item_name("settlement_c1_secondary_0"), "Building");
        assert_eq!(item_name("kiez_street_house"), "Street house");
        assert_eq!(item_name("_"), "Thing");
    }
}
