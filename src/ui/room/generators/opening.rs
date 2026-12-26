//! The portal's panel (#2101): where it leads, and - for one that is an
//! opening, walked through rather than touched - its name, the opening on the
//! other side, how wide it is, and the latch.
//!
//! Which openings the other world has is asked for when its list is opened and
//! at no other time ([`crate::crossing::over_there`]).

use bevy_egui::egui;

use super::play::{hint, name_refusal};
use crate::crossing::door::{Why, why_not};
use crate::crossing::over_there::{OverThere, Said};
use crate::pds::half::DEFAULT_SEAM;
use crate::pds::limits::{MAX_SEAM_DEPTH_M, MAX_ZONE_SIDE_M, MIN_ZONE_SIDE_M};
use crate::pds::{Fp3, Half, PlacedHalf};
use crate::ui::room::widgets::{color_picker, text_draft_row};

/// What the world says about the opening whose panel is drawn, looked up
/// before the node is borrowed.
pub(crate) struct OpeningFacts {
    /// The world being edited.
    pub(super) here: String,
    /// Its halves, in the order that decides which of one name counts, each
    /// with the item it stands in.
    pub(super) halves: Vec<(PlacedHalf, String)>,
    /// Which of them are this node: one for each time it is placed.
    pub(super) mine: Vec<usize>,
    /// The openings of other worlds.
    pub(super) there: OverThere,
}

impl OpeningFacts {
    fn halves(&self) -> Vec<PlacedHalf> {
        self.halves
            .iter()
            .map(|(placed, _)| placed.clone())
            .collect()
    }
}

/// The portal's editor. An opening's own rows are drawn for a tree that stands
/// in a world; `facts` is `None` elsewhere.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_portal_editor(
    ui: &mut egui::Ui,
    salt: &str,
    target_did: &mut String,
    target_pos: &mut Fp3,
    half: &mut Half,
    facts: Option<&OpeningFacts>,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let was_opening = half.opening().is_some();
    ui.horizontal_wrapped(|ui| {
        for (opening, name, tip) in [
            (
                false,
                "Portal",
                "A glowing block. Whoever touches it is taken to the other side.",
            ),
            (
                true,
                "Opening",
                "One walks, drives or flies through it without stopping. It has no look of \
                 its own: build your door, gate or tunnel round it.",
            ),
        ] {
            if ui
                .selectable_label(was_opening == opening, name)
                .on_hover_text(tip)
                .clicked()
                && was_opening != opening
            {
                *half = if opening {
                    Half {
                        seam: Some(Fp3(DEFAULT_SEAM)),
                        ..Half::default()
                    }
                } else {
                    Half::default()
                };
                undo_label.set(format!("make it: {name}"));
                *dirty = true;
            }
        }
    });
    let Some(size) = half.opening() else {
        leads_to_row(ui, target_did, None, dirty, undo_label);
        hint(
            ui,
            "Leave it blank for a portal that goes nowhere yet - walking into \
             one always shows the destination's name first.",
        );
        ui.add_space(4.0);
        ui.label("Exit position (world space in the destination)");
        exit_row(ui, target_pos, dirty, undo_label);
        return;
    };

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Name");
        let out = text_draft_row(
            ui,
            (salt, "opening_name"),
            &half.name,
            180.0,
            "What the other side calls it by. If you change it, whoever leads here has to \
             choose it again. Press Enter, or click away, to apply it.",
            name_refusal,
        );
        if let Some(committed) = out.committed {
            let name = committed.trim();
            if name != half.name {
                half.name = name.to_owned();
                undo_label.set("opening name".to_string());
                *dirty = true;
            }
        }
    });
    hint(ui, "Everybody can read this name.");
    if let Some(facts) = facts {
        for warning in name_warnings(half, facts) {
            warn(ui, &warning);
        }
    }

    ui.add_space(4.0);
    leads_to_row(
        ui,
        target_did,
        facts.map(|facts| facts.here.as_str()),
        dirty,
        undo_label,
    );
    if target_did.is_empty() {
        hint(ui, "Leave it blank for a place where people only arrive.");
    } else {
        if let Some(facts) = facts {
            far_side(
                ui, salt, target_did, target_pos, half, facts, dirty, undo_label,
            );
        }
        if half.to.is_empty() {
            ui.label("Where one comes out over there");
            exit_row(ui, target_pos, dirty, undo_label);
        }
    }

    ui.add_space(4.0);
    size_row(ui, half, size, dirty, undo_label);
    hint(
        ui,
        "Without depth it is a line one crosses, from its front. With depth it is a space \
         one steps into, from any side.",
    );
    curtain_row(ui, half, dirty, undo_label);
    let mut shut = half.shut;
    if ui
        .checkbox(&mut shut, "Shut")
        .on_hover_text("While it is shut nobody goes in here and nobody comes out.")
        .changed()
    {
        half.shut = shut;
        undo_label.set(
            if shut {
                "shut the opening"
            } else {
                "open the opening"
            }
            .to_string(),
        );
        *dirty = true;
    }
}

fn warn(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).status.warn),
    );
}

/// What keeps people from arriving at this opening by its name.
fn name_warnings(half: &Half, facts: &OpeningFacts) -> Vec<String> {
    let mut out = Vec::new();
    if half.name.is_empty() {
        return out;
    }
    let first = facts
        .halves
        .iter()
        .position(|(placed, _)| placed.half.name == half.name);
    match (first, facts.mine.first()) {
        (_, None) => out.push(
            "Nobody can arrive at it yet: it has to be placed in your world, one by one and \
             not scattered."
                .to_owned(),
        ),
        (Some(first), Some(mine)) if first != *mine => out.push(format!(
            "Another opening has this name, in \"{}\". People arrive there, not here. Give \
             this one a name of its own.",
            facts.halves[first].1
        )),
        _ => {}
    }
    if facts.mine.len() > 1 {
        out.push(format!(
            "It stands in your world {} times. People arrive at the first one.",
            facts.mine.len()
        ));
    }
    out
}

/// The world it leads to. `here` offers the world one is in at a click.
fn leads_to_row(
    ui: &mut egui::Ui,
    target_did: &mut String,
    here: Option<&str>,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.label("Where it leads");
    let out = text_draft_row(
        ui,
        "portal_target_did",
        target_did,
        260.0,
        "The identifier of the person whose world this portal opens into. \
         Press Enter, or click away, to apply it.",
        |draft| match crate::ui::login::validation::validate_destination(draft) {
            // Home is what a blank field means on the login form; here it
            // would be a portal that leads nowhere.
            Ok(crate::ui::login::validation::Destination::Home) => None,
            Ok(crate::ui::login::validation::Destination::Did(_)) => None,
            // A handle is a reasonable thing to type and the field cannot
            // take one yet, so say which of the two this is rather than
            // calling it malformed.
            Ok(crate::ui::login::validation::Destination::Handle(_)) => Some(
                "This field needs the did:… identifier, not an @handle. You can \
                 find it on the person's profile."
                    .to_string(),
            ),
            Err(reason) => Some(reason),
        },
    );
    let mut chosen = out.committed;
    if let Some(here) = here.filter(|here| *here != target_did.as_str())
        && ui
            .button("This world")
            .on_hover_text("Lead to another opening in this same world")
            .clicked()
    {
        chosen = Some(here.to_owned());
    }
    if let Some(did) = chosen {
        *target_did = did;
        undo_label.set("portal destination".to_string());
        *dirty = true;
    }
}

/// Where a portal or a one-way entrance sets its people down. The ranges are
/// the ones the sanitiser enforces (`pds::sanitize`'s Portal arm): the drags
/// were unbounded once, and a number typed past them was silently rewritten on
/// the next flush.
fn exit_row(
    ui: &mut egui::Ui,
    target_pos: &mut Fp3,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal(|ui| {
        let ranges = [
            -10_000.0..=10_000.0,
            -1_000.0..=10_000.0,
            -10_000.0..=10_000.0,
        ];
        for ((label, axis), range) in ["X", "Y", "Z"]
            .iter()
            .zip(target_pos.0.iter_mut())
            .zip(ranges)
        {
            ui.label(*label);
            if ui
                .add(crate::ui::num::drag(axis).speed(0.1).range(range))
                .changed()
            {
                undo_label.set("portal exit position".to_string());
                *dirty = true;
            }
        }
    });
}

/// Width, height and depth: a drag each, as every size in the editor.
fn size_row(
    ui: &mut egui::Ui,
    half: &mut Half,
    size: [f32; 3],
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal(|ui| {
        let mut size = size;
        let least = [MIN_ZONE_SIDE_M, MIN_ZONE_SIDE_M, 0.0];
        let most = [MAX_ZONE_SIDE_M, MAX_ZONE_SIDE_M, MAX_SEAM_DEPTH_M];
        for (axis, label) in ["Width", "Height", "Depth"].into_iter().enumerate() {
            ui.label(label);
            if ui
                .add(
                    crate::ui::num::drag(&mut size[axis])
                        .speed(0.05)
                        .suffix(" m")
                        .range(least[axis]..=most[axis]),
                )
                .changed()
            {
                half.seam = Some(Fp3(size));
                undo_label.set("opening size".to_string());
                *dirty = true;
            }
        }
    });
}

/// The colour of what hangs before one's eyes while the world behind it is
/// built (#2102): the game's own, or one that goes with the door.
fn curtain_row(
    ui: &mut egui::Ui,
    half: &mut Half,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    /// Frost, until another is chosen.
    const FIRST: [f32; 3] = [0.92, 0.95, 1.0];
    ui.horizontal(|ui| {
        let mut own = half.curtain.is_some();
        if ui
            .checkbox(&mut own, "A colour for the way through")
            .on_hover_text(
                "The picture turns this colour while the other world is made ready: white like \
                 frost, dark like a tunnel, or like fire. Without it, it is the usual one.",
            )
            .changed()
        {
            half.curtain = own.then_some(Fp3(FIRST));
            undo_label.set("colour of the way through".to_string());
            *dirty = true;
        }
        if let Some(colour) = &mut half.curtain {
            let mut changed = false;
            color_picker(ui, "", colour, &mut changed);
            if changed {
                undo_label.set("colour of the way through".to_string());
                *dirty = true;
            }
        }
    });
}

/// The opening on the other side: chosen from the ones that world has, and
/// whether it answers.
#[allow(clippy::too_many_arguments)]
fn far_side(
    ui: &mut egui::Ui,
    salt: &str,
    target_did: &str,
    target_pos: &mut Fp3,
    half: &mut Half,
    facts: &OpeningFacts,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let within = target_did == facts.here;
    let shown = if half.to.is_empty() {
        "None - one way"
    } else {
        half.to.as_str()
    }
    .to_owned();
    let mut chosen: Option<(String, Option<[f32; 3]>)> = None;
    ui.horizontal_wrapped(|ui| {
        ui.label("Opening on the other side");
        egui::ComboBox::from_id_salt((salt, "far_opening"))
            .selected_text(shown)
            .width(180.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(half.to.is_empty(), "None - one way")
                    .on_hover_text(
                        "People go in here and come out at a spot you name. Nobody over there \
                         has to say yes, and nobody comes back this way.",
                    )
                    .clicked()
                {
                    chosen = Some((String::new(), None));
                }
                // This is the moment, and the only one, that world is asked.
                let said = if within {
                    Some(Ok(facts.halves()))
                } else {
                    facts.there.look(target_did)
                };
                match said {
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Asking the other side…");
                        });
                        ui.ctx().request_repaint();
                    }
                    Some(Err(why)) => {
                        ui.label(why.words());
                    }
                    Some(Ok(there)) => {
                        let named = choices(&there, within.then_some(half.name.as_str()));
                        if named.is_empty() {
                            ui.label("No opening there has a name yet.");
                        }
                        for placed in named {
                            let answers =
                                why_not(&there, &placed.half.name, &facts.here, &half.name);
                            let line =
                                format!("{} - {}", placed.half.name, in_the_list(placed, answers));
                            if ui
                                .selectable_label(half.to == placed.half.name, line)
                                .clicked()
                            {
                                chosen = Some((placed.half.name.clone(), Some(placed.at)));
                            }
                        }
                    }
                }
            });
    });
    if let Some((to, at)) = chosen
        && to != half.to
    {
        half.to = to;
        // Where an older program, which knows no openings, sets its people
        // down.
        if let Some(at) = at {
            *target_pos = Fp3(at);
        }
        undo_label.set("opening on the other side".to_string());
        *dirty = true;
    }
    if half.to.is_empty() {
        return;
    }
    // What this side says of itself comes before what the other one does.
    if half.shut || (within && half.to == half.name) {
        let why = if half.shut {
            Why::OwnLatch
        } else {
            Why::Itself
        };
        warn(ui, why.words());
        return;
    }
    let said = if within {
        Some(Ok(facts.halves()))
    } else {
        facts.there.known(target_did)
    };
    match answers(said.as_ref(), half, facts) {
        None => hint(ui, "Open the list to ask whether the other side answers."),
        Some(None) if arrive_only(said.as_ref(), &half.to) => hint(
            ui,
            "The way is open. People only arrive over there: nobody comes back this way.",
        ),
        Some(None) => hint(ui, "The other side leads back here. The way is open."),
        Some(Some(Why::LeadsElsewhere)) if half.name.is_empty() => warn(
            ui,
            "Give this opening a name first: the other side leads back to it by that name.",
        ),
        Some(Some(Why::LeadsElsewhere)) => warn(
            ui,
            &format!(
                "\"{}\" does not lead back here yet. The way opens once its owner chooses \
                 \"{}\" in this world on their side.",
                half.to, half.name
            ),
        ),
        Some(Some(why)) => warn(ui, why.words()),
    }
}

/// Whether the other side answers, as far as `said` knows: `None` while it has
/// not been asked, else why it does not, if it does not.
fn answers(said: Option<&Said>, half: &Half, facts: &OpeningFacts) -> Option<Option<Why>> {
    Some(match said? {
        Ok(there) => why_not(there, &half.to, &facts.here, &half.name),
        Err(why) => Some(*why),
    })
}

/// Whether the half called `to` over there leads nowhere itself.
fn arrive_only(said: Option<&Said>, to: &str) -> bool {
    said.and_then(|said| said.as_ref().ok())
        .and_then(|there| crate::pds::half_named(there, to))
        .is_some_and(PlacedHalf::receives_only)
}

/// The openings one can choose: the first of each name, and never oneself.
fn choices<'a>(there: &'a [PlacedHalf], own: Option<&str>) -> Vec<&'a PlacedHalf> {
    let mut out: Vec<&PlacedHalf> = Vec::new();
    for placed in there {
        let name = &placed.half.name;
        if name.is_empty()
            || own == Some(name.as_str())
            || out.iter().any(|known| known.half.name == *name)
        {
            continue;
        }
        out.push(placed);
    }
    out
}

fn in_the_list(placed: &PlacedHalf, answers: Option<Why>) -> &'static str {
    match answers {
        None if placed.receives_only() => "people only arrive there",
        None => "leads back here",
        Some(Why::FarLatch) => "shut",
        Some(_) => "does not lead back here yet",
    }
}

#[cfg(test)]
mod tests {
    use super::super::play::tests::{Pass, click, context, opened, pass, select};
    use super::super::{RoomTreeSource, TreeSelection};
    use super::*;
    use crate::pds::{Generator, GeneratorKind, RoomRecord};
    use crate::play::roster::tests::{absolute, record};
    use egui::accesskit::Role;

    const HERE: &str = "did:plc:here";
    const BOB: &str = "did:plc:bob";
    const SETTINGS: &str = "Portal settings";

    fn portal(did: &str, half: Half) -> Generator {
        Generator::from_kind(GeneratorKind::Portal {
            target_did: did.into(),
            target_pos: Fp3([0.0; 3]),
            half,
        })
    }

    fn half(name: &str, to: &str) -> Half {
        Half {
            name: name.into(),
            to: to.into(),
            ..Half::default()
        }
    }

    fn there(name: &str, to: &str) -> PlacedHalf {
        PlacedHalf {
            half: half(name, to),
            target_did: HERE.into(),
            placement: 0,
            path: Vec::new(),
            at: [7.0, 8.0, 9.0],
            size: DEFAULT_SEAM,
        }
    }

    fn kind(record: &RoomRecord) -> (&Half, [f32; 3]) {
        match &record.generators["door"].kind {
            GeneratorKind::Portal {
                half, target_pos, ..
            } => (half, target_pos.0),
            other => panic!("{other:?}"),
        }
    }

    /// Open the panel of "door" and click `clicks` one after the other;
    /// the last pass that did something, and what is drawn after it.
    fn work(
        record: &mut RoomRecord,
        board: &OverThere,
        clicks: &[(Role, &str)],
    ) -> (Option<Pass>, Pass) {
        let ctx = context();
        let mut selection: TreeSelection = select("door");
        let mut source = RoomTreeSource::new(record).with_openings(HERE, board);
        let mut drawn = opened(&ctx, &mut source, &mut selection, SETTINGS);
        let mut did = None;
        for (role, label) in clicks {
            let done = pass(
                &ctx,
                &mut source,
                &mut selection,
                click(drawn.find(*role, label)),
            );
            did = Some(done);
            // A popup takes a pass to lay itself out.
            pass(&ctx, &mut source, &mut selection, Vec::new());
            drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
        }
        (did, drawn)
    }

    /// A portal becomes an opening at a click and one again at another: one
    /// edit each, named.
    #[test]
    fn a_portal_is_made_an_opening_and_back() {
        let mut world = record(
            vec![("door", portal(BOB, Half::default()))],
            vec![absolute("door")],
        );
        let board = OverThere::default();
        let (did, drawn) = work(&mut world, &board, &[(Role::Button, "Opening")]);
        let did = did.expect("clicked");
        assert!(did.dirty);
        assert_eq!(did.label.as_deref(), Some("make it: Opening"));
        assert!(drawn.has_text("Everybody can read this name."));
        assert_eq!(kind(&world).0.opening(), Some(DEFAULT_SEAM));
        assert!(board.asked().is_empty(), "nobody opened the list");
        work(&mut world, &board, &[(Role::Button, "Portal")]);
        assert_eq!(*kind(&world).0, Half::default());
    }

    /// The other world is asked when its list is opened. Choosing one writes
    /// its name and where it stands, in one edit.
    #[test]
    fn the_far_opening_is_chosen_from_the_list() {
        let world = || {
            record(
                vec![("door", portal(BOB, half("front", "")))],
                vec![absolute("door")],
            )
        };
        let board = OverThere::default();
        let (did, drawn) = work(&mut world(), &board, &[(Role::ComboBox, "None - one way")]);
        assert!(!did.expect("clicked").dirty, "opening a list edits nothing");
        assert!(drawn.has_text("Asking the other side"));
        assert_eq!(board.asked(), [BOB]);

        let board = OverThere::told(BOB, Ok(vec![there("cellar", "front"), there("attic", "")]));
        let mut world = world();
        let (did, drawn) = work(
            &mut world,
            &board,
            &[
                (Role::ComboBox, "None - one way"),
                (Role::Button, "cellar - leads back here"),
            ],
        );
        let did = did.expect("clicked");
        assert!(did.dirty);
        assert_eq!(did.label.as_deref(), Some("opening on the other side"));
        assert_eq!(kind(&world).0.to, "cellar");
        assert_eq!(kind(&world).1, [7.0, 8.0, 9.0]);
        assert!(drawn.has_text("The way is open."));
    }

    /// What the panel says of the two sides: this one's own latch first, and
    /// of a place to arrive at that nobody comes back from it.
    #[test]
    fn the_panel_says_what_keeps_the_way_shut() {
        let arrive = PlacedHalf {
            target_did: String::new(),
            ..there("meadow", "")
        };
        let board = OverThere::told(BOB, Ok(vec![there("cellar", "front"), arrive]));
        let latched = Half {
            shut: true,
            ..half("front", "cellar")
        };
        for (did, half, says) in [
            (BOB, latched, "This opening is shut."),
            (
                BOB,
                half("front", "meadow"),
                "People only arrive over there",
            ),
            (BOB, half("", "meadow"), "People only arrive over there"),
            (BOB, half("", "cellar"), "Give this opening a name first"),
            (
                HERE,
                half("front", "front"),
                "This opening leads to itself.",
            ),
        ] {
            let mut world = record(vec![("door", portal(did, half))], vec![absolute("door")]);
            let (_, drawn) = work(&mut world, &board, &[]);
            assert!(drawn.has_text(says), "{says}");
        }
    }

    /// Two of one name: the panel says which one people arrive at.
    #[test]
    fn two_of_one_name_are_told_apart() {
        let mut world = record(
            vec![
                ("arch", portal(HERE, half("front", ""))),
                ("door", portal(HERE, half("front", "back"))),
            ],
            vec![absolute("arch"), absolute("door")],
        );
        let (_, drawn) = work(&mut world, &OverThere::default(), &[]);
        assert!(drawn.has_text("Another opening has this name, in \"arch\""));
        assert!(drawn.has_text("Nothing answers to that name there."));

        let mut world = record(vec![("door", portal(HERE, half("front", "")))], vec![]);
        let (_, drawn) = work(&mut world, &OverThere::default(), &[]);
        assert!(drawn.has_text("Nobody can arrive at it yet"));
    }
}
