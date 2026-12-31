//! The play kit's panels (#1990, Group 30 slice D): a course zone's and a
//! collectible's settings, and under each the check of its course or hunt
//! ([`crate::play::check`]).
//!
//! The panels edit only their own node, as every kind's editor does, and
//! write back only on a real change (#879): a click on the value already
//! set, a drag that does not move, a colour picker's round trip that lands
//! on the same wire integers - none marks the record edited. What reaches
//! beyond the node - the world's course and hunt names, the check, the gate
//! renumber across the course - goes through the tree's source
//! ([`GeneratorTreeSource::play_facts`], [`GeneratorTreeSource::renumber_gates`]):
//! read before the node is borrowed, applied after.
//!
//! [`GeneratorTreeSource::play_facts`]: super::GeneratorTreeSource::play_facts
//! [`GeneratorTreeSource::renumber_gates`]: super::GeneratorTreeSource::renumber_gates

use bevy_egui::egui;

use crate::pds::limits::{MAX_GATE_ORDER, MAX_PLAY_NAME_CHARS, MAX_ZONE_SIDE_M, MIN_ZONE_SIDE_M};
use crate::pds::{
    CollectibleParams, CollectibleToken, Fp3, RulesParams, ZoneLook, ZoneParams, ZoneRole,
    ZoneShape, ZoneVehicles,
};
use crate::play::check::{PlayReport, Severity};

use super::super::widgets::{drag_u32, edit_srgb_rgb, text_draft_row, unrecognised_value_line};

/// What the tree's source knows of a play piece's world, read before the
/// panel borrows the node: the names the world's pieces of its kind carry
/// (courses for a zone, hunts for a collectible), and the check.
///
/// For a game's rules (#2021) the names are the world's games, and `game`
/// holds every list its panel picks from.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlayFacts {
    pub(crate) names: Vec<String>,
    pub(crate) report: PlayReport,
    pub(crate) game: Option<crate::play::check::GameChoices>,
}

/// What a play panel asks of the tree once the node is let go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PlayRequest {
    /// Renumber the gates of this course ([`crate::play::check::renumber_gates`]).
    RenumberGates(String),
}

/// The heading over a zone's check, and what it says of a course with
/// nothing to report.
pub(super) const COURSE_CHECK: &str = "Course check";
pub(super) const COURSE_READY: &str = "Ready to run.";
/// The same for a collectible's hunt.
pub(super) const HUNT_CHECK: &str = "Hunt check";
pub(super) const HUNT_READY: &str = "Ready to hunt.";
/// The same for an area (#2019), which belongs to no course.
pub(super) const AREA_CHECK: &str = "Area check";
pub(super) const AREA_READY: &str = "Ready for a game's rules to name.";
/// The same for a game's rules (#2019).
pub(super) const GAME_CHECK: &str = "Game check";
pub(super) const GAME_READY: &str = "Ready to play.";

/// The roles, as the panel offers them.
const ROLES: [(ZoneRole, &str, &str); 4] = [
    (
        ZoneRole::Start,
        "Start",
        "Entering it starts a run of the course, or starts it again.",
    ),
    (
        ZoneRole::Gate,
        "Gate",
        "Passed in order: a run counts it when its order is the next one.",
    ),
    (
        ZoneRole::Finish,
        "Finish",
        "Entering it after the last gate ends the run with a time.",
    ),
    (
        ZoneRole::Area,
        "Area",
        "Entered or left, it sets off a game's rules; it belongs to no course.",
    ),
];

/// The shapes, as the panel offers them.
const SHAPES: [(ZoneShape, &str, &str); 2] = [
    (ZoneShape::Box, "Box", "A box: its width, height and depth."),
    (
        ZoneShape::Cylinder,
        "Cylinder",
        "An upright cylinder: its diameter and height.",
    ),
];

/// The bodies a course may admit, as the panel offers them.
const VEHICLES: [(ZoneVehicles, &str, &str); 5] = [
    (
        ZoneVehicles::Any,
        "Any body",
        "Every body may run the course.",
    ),
    (
        ZoneVehicles::Foot,
        "On foot",
        "People and four-legged bodies, without wings.",
    ),
    (ZoneVehicles::Car, "Car", "Wheels: the car and the skiff."),
    (ZoneVehicles::Boat, "Boat", "The hover boat."),
    (
        ZoneVehicles::Air,
        "Air",
        "The helicopter, the airship, the aeroplane, and a winged body even on its feet.",
    ),
];

/// The looks, as the panel offers them.
const LOOKS: [(ZoneLook, &str, &str); 3] = [
    (
        ZoneLook::Frame,
        "Frame",
        "A frame drawn to the zone's size: an arch with a green beam for a start, an amber \
         arch for a gate, an arch with a chequered beam for a finish; a hoop on posts for a \
         cylinder.",
    ),
    (
        ZoneLook::Ring,
        "Ring",
        "A ring inside the zone, to fly or drive through: upright across a box, level round a \
         cylinder's rim. Green for a start, amber for a gate, light and dark for a finish.",
    ),
    (
        ZoneLook::None,
        "None",
        "Nothing but this part's own children: the zone is invisible without them.",
    ),
];

/// The tokens, as the panel offers them.
const TOKENS: [(CollectibleToken, &str, &str); 3] = [
    (CollectibleToken::Coin, "Coin", "A spinning coin."),
    (CollectibleToken::Seed, "Seed", "A glowing seed."),
    (CollectibleToken::Gem, "Gem", "A gem."),
];

/// One row of choices drawn as selectable labels, as the road panel's
/// Style row is: a click on another value sets it, names the edit and
/// marks the record edited; a click on the value already set does nothing.
/// Whether it set one.
#[allow(clippy::too_many_arguments)]
pub(super) fn choice_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    choices: &[(T, &str, &str)],
    undo_noun: &str,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) -> bool {
    let mut set = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        for (choice, name, tip) in choices {
            if ui
                .selectable_label(*value == *choice, *name)
                .on_hover_text(*tip)
                .clicked()
                && *value != *choice
            {
                *value = *choice;
                undo_label.set(format!("{undo_noun} {name}"));
                *dirty = true;
                set = true;
            }
        }
    });
    set
}

/// Why a typed course or hunt name cannot be applied, if it cannot.
pub(super) fn name_refusal(draft: &str) -> Option<String> {
    (draft.trim().chars().count() > MAX_PLAY_NAME_CHARS)
        .then(|| format!("At most {MAX_PLAY_NAME_CHARS} characters."))
}

/// A course or hunt name: typed (applied on Enter or a click away, as every
/// text field of the editor is), or picked from the names the world's
/// pieces already carry. Written only when it changes.
#[allow(clippy::too_many_arguments)]
pub(super) fn name_row(
    ui: &mut egui::Ui,
    salt: &str,
    label: &str,
    current: &mut String,
    names: &[String],
    hover: &str,
    picker_hover: &str,
    undo_noun: &str,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(label);
        let out = text_draft_row(ui, (salt, undo_noun), current, 180.0, hover, name_refusal);
        if let Some(committed) = out.committed {
            let name = committed.trim().to_owned();
            if name != *current {
                *current = name;
                undo_label.set(undo_noun.to_owned());
                *dirty = true;
            }
        }
        let others: Vec<&String> = names.iter().filter(|name| *name != current).collect();
        if !others.is_empty() {
            egui::ComboBox::from_id_salt((salt, undo_noun, "pick"))
                .selected_text("Pick one")
                .show_ui(ui, |ui| {
                    for name in others {
                        if ui.selectable_label(false, name.as_str()).clicked() {
                            *current = name.clone();
                            undo_label.set(undo_noun.to_owned());
                            *dirty = true;
                        }
                    }
                })
                .response
                .on_hover_text(picker_hover);
        }
    });
}

/// A small weak line under a row.
pub(super) fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).text_weak),
    );
}

/// A game's rules (#2019), to read: how many, and each rule's trigger in a
/// word with the count of its actions. What the panel shows of a game this
/// build cannot read whole (`RulesParams::is_inert`, #2021): every other
/// game is edited in [`super::game::draw_game_editor`].
pub(super) fn draw_rules_summary(ui: &mut egui::Ui, game: &RulesParams) {
    let count =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    ui.label(count(game.rules.len(), "rule", "rules"));
    for (i, rule) in game.rules.iter().enumerate() {
        let mut line = format!(
            "{}. When {}: {}",
            i + 1,
            rule.when.word().replace('_', " "),
            count(rule.then.len(), "action", "actions")
        );
        if !rule.wrong.is_empty() {
            line.push_str(&format!(", {} on a wrong step", rule.wrong.len()));
        }
        ui.label(line);
    }
    if game.is_inert() {
        ui.label(
            egui::RichText::new(
                "This game holds what this build does not know, so it does nothing here: \
                 see the check below.",
            )
            .small()
            .color(crate::ui::theme::current(ui.ctx()).status.warn),
        );
    }
    hint(
        ui,
        "Read only: a build that knows all of this game edits it. It works without being \
         placed.",
    );
}

/// The line over the list for a world that was made with a game (#2120): what
/// it is called, and a button that takes all of it away. Whether it did.
pub(in crate::ui::room) fn seeded_game_row(
    ui: &mut egui::Ui,
    record: &mut crate::pds::RoomRecord,
) -> bool {
    let Some(title) = record.seeded_game() else {
        return false;
    };
    let line = format!("This world has a game: {title}");
    let gone = ui.horizontal_wrapped(|ui| {
        ui.label(line);
        ui.button("Remove this world's game")
            .on_hover_text(
                "Takes its board, its gates and lights and its rules away. Everything else \
                 stays. Undo brings it back.",
            )
            .clicked()
    });
    gone.inner && record.take_away_game()
}

/// One metre measure of a zone's size, held to the sanitiser's bounds.
/// Whether it changed.
fn side_drag(ui: &mut egui::Ui, label: &str, value: &mut f32) -> bool {
    ui.label(label);
    ui.add(
        crate::ui::num::drag(value)
            .speed(0.1)
            .range(MIN_ZONE_SIDE_M..=MAX_ZONE_SIDE_M),
    )
    .changed()
}

/// What an area ignores, taken off (#2021): its course, its gate order and
/// its choice of bodies.
fn clear_what_an_area_ignores(params: &mut ZoneParams) {
    params.course.clear();
    params.order = 1;
    params.vehicles = ZoneVehicles::Any;
}

/// A zone's shape and size.
fn draw_zone_volume(
    ui: &mut egui::Ui,
    params: &mut ZoneParams,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    ui.add_space(4.0);
    let was = params.shape;
    if choice_row(
        ui,
        "Shape:",
        &mut params.shape,
        &SHAPES,
        "zone shape",
        dirty,
        undo_label,
    ) && was != ZoneShape::Cylinder
        && params.shape == ZoneShape::Cylinder
    {
        // A cylinder's depth is its diameter, as the sanitiser holds it.
        params.size.0[2] = params.size.0[0];
    }
    if params.shape == ZoneShape::Unknown {
        unrecognised_value_line(ui, "shape", Some("the zone does nothing"));
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Size (m):");
        let size = &mut params.size.0;
        if params.shape == ZoneShape::Cylinder {
            let mut diameter = size[0];
            if side_drag(ui, "Diameter", &mut diameter) {
                size[0] = diameter;
                size[2] = diameter;
                *dirty = true;
            }
            if side_drag(ui, "Height", &mut size[1]) {
                *dirty = true;
            }
        } else {
            for (label, axis) in ["Width", "Height", "Depth"].iter().zip(size.iter_mut()) {
                if side_drag(ui, label, axis) {
                    *dirty = true;
                }
            }
        }
    });
    hint(
        ui,
        "The volume stands on the zone's origin, from it up to its height. A body enters it \
         with its centre - about 1 m up for a walker - so a zone on the ground wants 1.2 m or \
         more.",
    );
}

/// The course zone's settings: role, course, gate order (with the
/// renumber), shape and size, the bodies it admits, its look.
pub(super) fn draw_zone_editor(
    ui: &mut egui::Ui,
    salt: &str,
    params: &mut ZoneParams,
    facts: Option<&PlayFacts>,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
    request: &mut Option<PlayRequest>,
) {
    if choice_row(
        ui,
        "Role:",
        &mut params.role,
        &ROLES,
        "zone role",
        dirty,
        undo_label,
    ) && params.is_area()
    {
        // In the same edit (#2021): what an area ignores goes, as the check
        // would otherwise warn of it.
        clear_what_an_area_ignores(params);
    }
    if params.role == ZoneRole::Unknown {
        unrecognised_value_line(ui, "role", Some("the zone does nothing"));
    }
    if params.is_area() {
        hint(
            ui,
            "An area: it belongs to no course and sets off a game's rules, which name it by \
             this item's name.",
        );
        // One written so by an agent or in the Raw JSON tab.
        if !params.course.is_empty() || params.order != 1 || params.vehicles != ZoneVehicles::Any {
            ui.horizontal_wrapped(|ui| {
                hint(ui, "It has a course, a gate order or a choice of bodies set, which an area ignores.");
                if ui
                    .button("Clear them")
                    .on_hover_text("Take the course, the gate order and the choice of bodies off.")
                    .clicked()
                {
                    clear_what_an_area_ignores(params);
                    undo_label.set("area clear".to_owned());
                    *dirty = true;
                }
            });
        }
        draw_zone_volume(ui, params, dirty, undo_label);
        hint(
            ui,
            "An area draws nothing for visitors: the World Editor outlines it while it is \
             open.",
        );
        return;
    }

    let names = facts.map_or(&[][..], |facts| facts.names.as_slice());
    name_row(
        ui,
        salt,
        "Course:",
        &mut params.course,
        names,
        &format!(
            "The course this zone belongs to: its start, gates and finish share one name, at \
             most {MAX_PLAY_NAME_CHARS} characters. Press Enter, or click away, to apply it."
        ),
        "The courses this world's zones already name.",
        "zone course",
        dirty,
        undo_label,
    );

    if params.role == ZoneRole::Gate {
        ui.horizontal(|ui| {
            drag_u32(
                ui,
                "Gate order:",
                &mut params.order,
                1,
                MAX_GATE_ORDER,
                dirty,
            )
            .on_hover_text(format!(
                "This gate's place in the course, 1 to {MAX_GATE_ORDER}: a run passes the \
                 gates in this order."
            ));
            if ui
                .add_enabled(
                    !params.course.is_empty(),
                    egui::Button::new("Renumber gates"),
                )
                .on_hover_text(
                    "Number this course's gates 1, 2, 3 and on in their current order, closing \
                     gaps and giving repeated numbers a place each.",
                )
                .on_disabled_hover_text(
                    "Name a course above first: the renumber numbers one course's gates.",
                )
                .clicked()
            {
                *request = Some(PlayRequest::RenumberGates(params.course.clone()));
            }
        });
    } else if matches!(params.role, ZoneRole::Start | ZoneRole::Finish) {
        hint(ui, "A start or a finish has no place in the gate order.");
    }

    draw_zone_volume(ui, params, dirty, undo_label);

    ui.add_space(4.0);
    choice_row(
        ui,
        "Who may run it:",
        &mut params.vehicles,
        &VEHICLES,
        "zone bodies",
        dirty,
        undo_label,
    );
    if params.vehicles == ZoneVehicles::Unknown {
        unrecognised_value_line(ui, "choice of bodies", Some("the zone does nothing"));
    }
    hint(
        ui,
        "Read from the start a run begins at. A winged body counts as air, even on foot.",
    );

    ui.add_space(4.0);
    choice_row(
        ui,
        "Look:",
        &mut params.look,
        &LOOKS,
        "zone look",
        dirty,
        undo_label,
    );
    if params.look == ZoneLook::Unknown {
        unrecognised_value_line(ui, "look", Some("it draws no frame or ring"));
    }
}

/// The collectible's settings: its hunt, its token and the token's tint.
pub(super) fn draw_collectible_editor(
    ui: &mut egui::Ui,
    salt: &str,
    params: &mut CollectibleParams,
    facts: Option<&PlayFacts>,
    dirty: &mut bool,
    undo_label: &mut crate::ui::undo::LabelSlot,
) {
    let names = facts.map_or(&[][..], |facts| facts.names.as_slice());
    name_row(
        ui,
        salt,
        "Hunt:",
        &mut params.hunt,
        names,
        &format!(
            "The hunt this piece belongs to: its pieces share one name, at most \
             {MAX_PLAY_NAME_CHARS} characters. Press Enter, or click away, to apply it."
        ),
        "The hunts this world's pieces already name.",
        "collectible hunt",
        dirty,
        undo_label,
    );
    hint(
        ui,
        "A visitor finds a hunt's pieces by touching them: the count shows how many are \
         found, and the clock runs from the first find to the last.",
    );

    ui.add_space(4.0);
    choice_row(
        ui,
        "Token:",
        &mut params.token,
        &TOKENS,
        "collectible token",
        dirty,
        undo_label,
    );
    if params.token == CollectibleToken::Unknown {
        unrecognised_value_line(ui, "token", Some("the piece does nothing"));
    }
    ui.horizontal(|ui| {
        ui.label("Tint")
            .on_hover_text("Multiplies the token's own colours: white leaves them as they are.");
        // On a copy, written back only where it lands on other wire
        // integers: egui's picker reports its own round trip as a change
        // (#1907), which is no edit (#879).
        let mut tint = params.tint.0;
        if edit_srgb_rgb(ui, &mut tint).changed() && Fp3(tint).wire() != params.tint.wire() {
            params.tint = Fp3(tint);
            *dirty = true;
        }
    });
    hint(
        ui,
        "The token floats 1 m above the piece's origin, turning and bobbing.",
    );
}

/// The check under a play piece's panel: its heading, the course's or
/// hunt's one-line count, and every finding, each marked "Problem" or
/// "Warning" in words as well as colour; `ready` when there is nothing to
/// report.
pub(super) fn draw_play_report(ui: &mut egui::Ui, heading: &str, ready: &str, report: &PlayReport) {
    let theme = crate::ui::theme::current(ui.ctx());
    ui.add_space(6.0);
    ui.separator();
    ui.label(
        egui::RichText::new(heading)
            .strong()
            .color(theme.text_strong),
    );
    if let Some(summary) = &report.summary {
        ui.label(
            egui::RichText::new(format!("\"{}\": {summary}", report.name))
                .small()
                .color(theme.text_weak),
        );
    }
    // Ready whenever nothing stops it running as written: warnings follow.
    if report.is_ready() {
        ui.label(egui::RichText::new(ready).small().color(theme.status.ok));
    }
    for finding in &report.findings {
        let (mark, colour) = match finding.severity {
            Severity::Problem => ("Problem", theme.status.error),
            Severity::Warning => ("Warning", theme.status.warn),
        };
        ui.label(
            egui::RichText::new(format!("{mark}: {}", finding.text))
                .small()
                .color(colour),
        );
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::detail::draw_detail_panel;
    use super::super::{GenNodeId, GeneratorTreeSource, RoomTreeSource, TreeSelection};
    use super::*;
    use crate::for_tests::{absolute, record};
    use crate::pds::{Generator, GeneratorKind, Placement, RoomRecord};
    use crate::ui::headless::Headless as _;
    use egui::accesskit::{Action, ActionData, ActionRequest, NodeId, Role, TreeId};

    /// What one pass of the node panel drew and did.
    pub(in crate::ui::room::generators) struct Pass {
        /// Every control and text, `(id, role, label or value)`.
        pub(in crate::ui::room::generators) nodes: Vec<(NodeId, Role, String)>,
        pub(in crate::ui::room::generators) dirty: bool,
        pub(in crate::ui::room::generators) label: Option<String>,
    }

    impl Pass {
        pub(in crate::ui::room::generators) fn find(&self, role: Role, label: &str) -> NodeId {
            self.nodes
                .iter()
                .find(|(_, r, l)| *r == role && l == label)
                .map(|(id, _, _)| *id)
                .unwrap_or_else(|| panic!("no {role:?} {label:?} in {:#?}", self.nodes))
        }

        pub(in crate::ui::room::generators) fn has_text(&self, text: &str) -> bool {
            self.nodes.iter().any(|(_, _, l)| l.contains(text))
        }

        /// The spin buttons drawn after the text `label`, in document
        /// order, up to the next text.
        fn spins_after(&self, label: &str) -> Vec<NodeId> {
            let at = self
                .nodes
                .iter()
                .position(|(_, r, l)| *r == Role::Label && l == label)
                .unwrap_or_else(|| panic!("no {label:?} in {:#?}", self.nodes));
            self.nodes[at + 1..]
                .iter()
                .filter(|(_, r, _)| matches!(r, Role::SpinButton | Role::Label))
                .filter(|(_, r, l)| *r == Role::SpinButton || !l.is_empty())
                .take_while(|(_, r, l)| {
                    *r == Role::SpinButton
                        || ["Diameter", "Width", "Height", "Depth"].contains(&l.as_str())
                })
                .filter(|(_, r, _)| *r == Role::SpinButton)
                .map(|(id, _, _)| *id)
                .collect()
        }
    }

    pub(in crate::ui::room::generators) fn context() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ctx
    }

    /// Two passes, the second opening the section `title` (collapsed until
    /// opened, #1632), and a third drawing it open.
    pub(in crate::ui::room::generators) fn opened(
        ctx: &egui::Context,
        source: &mut dyn GeneratorTreeSource,
        selection: &mut TreeSelection,
        title: &str,
    ) -> Pass {
        let first = pass(ctx, source, selection, Vec::new());
        let header = first.find(Role::Button, title);
        let opening = pass(ctx, source, selection, click(header));
        assert!(!opening.dirty, "opening a section edits nothing");
        pass(ctx, source, selection, Vec::new())
    }

    pub(in crate::ui::room::generators) fn pass(
        ctx: &egui::Context,
        source: &mut dyn GeneratorTreeSource,
        selection: &mut TreeSelection,
        events: Vec<egui::Event>,
    ) -> Pass {
        use crate::ui::room::assets::AssetPanel;
        let mut audio = crate::ui::room::audio::AudioEditorState::default();
        let grammar = crate::world_builder::grammar_diag::GrammarDiagnostics::default();
        let mut confirm = crate::ui::confirm::ConfirmState::<(GenNodeId, &'static str)>::default();
        let mut labels = crate::ui::undo::PendingUndoLabels::default();
        let mut face_pick = crate::editor_gizmo::FacePick::default();
        let images = crate::world_builder::image_cache::BlobImageCache::default();
        let blobs = crate::world_builder::audio_resolver::BlobAudioCache::default();
        let clips = crate::interaction::audio::AudioClipCache::default();
        let layers = crate::terrain::referenced::ReferencedLayerStatus::default();
        let mut retries = crate::world_builder::asset_failure::AssetRetryRequests::default();
        let mut dirty = false;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 8000.0),
            )),
            events,
            ..Default::default()
        };
        let output = ctx.run_headless(input, |ui| {
            draw_detail_panel(
                ui,
                source,
                selection,
                &mut audio,
                &grammar,
                &mut dirty,
                &mut None,
                &mut confirm,
                &mut labels.slot(crate::ui::shortcuts::EditorKind::World),
                None,
                None,
                &mut face_pick,
                &mut AssetPanel {
                    images: &images,
                    audio: &blobs,
                    clips: &clips,
                    layers: &layers,
                    retries: &mut retries,
                    now: 0.0,
                    allow_external: true,
                    world_parts: true,
                },
            );
        });
        let update = output
            .platform_output
            .accesskit_update
            .expect("AccessKit is on");
        let by_id: std::collections::HashMap<NodeId, &egui::accesskit::Node> =
            update.nodes.iter().map(|(id, n)| (*id, n)).collect();
        let mut nodes = Vec::new();
        let mut stack = vec![update.tree.as_ref().expect("a tree").root];
        while let Some(id) = stack.pop() {
            let Some(node) = by_id.get(&id) else { continue };
            let text = node.label().or(node.value()).unwrap_or_default().to_owned();
            nodes.push((id, node.role(), text));
            stack.extend(node.children().iter().rev().copied());
        }
        Pass {
            nodes,
            dirty,
            label: labels.peek_room().map(str::to_string),
        }
    }

    pub(in crate::ui::room::generators) fn click(id: NodeId) -> Vec<egui::Event> {
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: id,
            data: None,
        })]
    }

    fn set_value(id: NodeId, value: f64) -> Vec<egui::Event> {
        vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: id,
            data: Some(ActionData::NumericValue(value)),
        })]
    }

    /// The zone's section, as the kind picker names the kind (#1267).
    const ZONE_SETTINGS: &str = "Course zone settings";

    pub(in crate::ui::room::generators) fn select(root: &str) -> TreeSelection {
        TreeSelection {
            root: Some(root.to_owned()),
            path: Some(Vec::new()),
        }
    }

    fn zone(course: &str, role: ZoneRole, order: u32) -> Generator {
        Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            course: course.to_owned(),
            role,
            order,
            ..Default::default()
        }))
    }

    fn zone_params<'r>(record: &'r RoomRecord, item: &str) -> &'r ZoneParams {
        match &record.generators[item].kind {
            GeneratorKind::Zone(params) => params,
            other => panic!("{item} is {other:?}"),
        }
    }

    /// A course of a start, gates 1 and 3 and a finish, 20 m apart.
    fn course_with_a_gap() -> RoomRecord {
        let mut placements: Vec<Placement> = Vec::new();
        for (i, item) in ["start", "g1", "g3", "finish"].iter().enumerate() {
            let mut placement = absolute(item);
            if let Placement::Absolute { transform, .. } = &mut placement {
                transform.translation = Fp3([i as f32 * 20.0, 0.0, 0.0]);
            }
            placements.push(placement);
        }
        record(
            vec![
                ("start", zone("loop", ZoneRole::Start, 1)),
                ("g1", zone("loop", ZoneRole::Gate, 1)),
                ("g3", zone("loop", ZoneRole::Gate, 3)),
                ("finish", zone("loop", ZoneRole::Finish, 1)),
            ],
            placements,
        )
    }

    /// Drawing the zone panel edits nothing, and it shows its controls and
    /// the course check's findings.
    #[test]
    fn the_zone_panel_draws_without_editing_and_shows_the_check() {
        let mut record = course_with_a_gap();
        let before = serde_json::to_value(&record).expect("the record serialises");
        let ctx = context();
        let mut selection = select("g3");
        let mut source = RoomTreeSource::new(&mut record);
        let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
        assert!(!drawn.dirty, "drawing marks nothing edited");
        for label in [
            "Start",
            "Gate",
            "Finish",
            "Box",
            "Cylinder",
            "Any body",
            "On foot",
            "Car",
            "Boat",
            "Air",
            "Frame",
            "Ring",
            "None",
            "Renumber gates",
        ] {
            drawn.find(Role::Button, label);
        }
        assert!(drawn.has_text(COURSE_CHECK));
        assert!(drawn.has_text("\"loop\": 1 start, 2 gates, 1 finish"));
        // A gap only warns: the course runs as written, so it is ready.
        assert!(drawn.has_text(COURSE_READY));
        assert!(drawn.has_text(
            "Warning: No gate 2: the gate order skips it, and a run goes on to the next gate. If \
             a gate is missing, add it; if not, Renumber the gates to close the gap."
        ));
        assert!(!drawn.has_text("Problem:"), "and nothing stops it");
        assert_eq!(
            serde_json::to_value(&record).expect("the record serialises"),
            before,
            "and the record is as it was"
        );
    }

    /// A click on another role sets it, names the edit and marks the
    /// record edited; a click on the role already set does nothing (#879).
    #[test]
    fn a_role_click_writes_only_a_change() {
        let mut record = course_with_a_gap();
        let ctx = context();
        let mut selection = select("g3");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
            let gate = drawn.find(Role::Button, "Gate");
            let same = pass(&ctx, &mut source, &mut selection, click(gate));
            assert!(!same.dirty, "the role already set is no edit");
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            let finish = drawn.find(Role::Button, "Finish");
            let set = pass(&ctx, &mut source, &mut selection, click(finish));
            assert!(set.dirty);
            assert_eq!(set.label.as_deref(), Some("zone role Finish"));
        }
        assert_eq!(zone_params(&record, "g3").role, ZoneRole::Finish);
        // A finish has no gate order, so no renumber is offered.
        let mut source = RoomTreeSource::new(&mut record);
        let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
        assert!(drawn.has_text("A start or a finish has no place in the gate order."));
        assert!(!drawn.nodes.iter().any(|(_, _, l)| l == "Renumber gates"));
    }

    /// The Look row's Ring (#1991): a click sets it, names the edit and
    /// marks the record edited; a second click on it does nothing (#879).
    #[test]
    fn a_ring_click_writes_only_a_change() {
        let mut record = course_with_a_gap();
        let ctx = context();
        let mut selection = select("g3");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
            let ring = drawn.find(Role::Button, "Ring");
            let set = pass(&ctx, &mut source, &mut selection, click(ring));
            assert!(set.dirty);
            assert_eq!(set.label.as_deref(), Some("zone look Ring"));
        }
        assert_eq!(zone_params(&record, "g3").look, ZoneLook::Ring);
        let before = serde_json::to_value(&record).expect("the record serialises");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(!drawn.dirty);
            let ring = drawn.find(Role::Button, "Ring");
            let same = pass(&ctx, &mut source, &mut selection, click(ring));
            assert!(!same.dirty, "the look already set is no edit");
        }
        assert_eq!(
            serde_json::to_value(&record).expect("the record serialises"),
            before
        );
    }

    /// The renumber closes the course's gap across the world's items, as
    /// one named edit.
    #[test]
    fn the_renumber_button_closes_the_gap() {
        let mut record = course_with_a_gap();
        let ctx = context();
        let mut selection = select("g3");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
            let renumber = drawn.find(Role::Button, "Renumber gates");
            let done = pass(&ctx, &mut source, &mut selection, click(renumber));
            assert!(done.dirty);
            assert_eq!(done.label.as_deref(), Some("renumber the gates of loop"));
            let after = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(after.has_text(COURSE_READY), "{:#?}", after.nodes);
            assert!(!after.has_text("No gate 2"), "{:#?}", after.nodes);
        }
        assert_eq!(zone_params(&record, "g1").order, 1);
        assert_eq!(zone_params(&record, "g3").order, 2);
        // With nothing to close, it changes nothing and marks nothing.
        let mut source = RoomTreeSource::new(&mut record);
        let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
        let renumber = drawn.find(Role::Button, "Renumber gates");
        assert!(!pass(&ctx, &mut source, &mut selection, click(renumber)).dirty);
    }

    /// A cylinder's diameter writes its depth too, as the sanitiser holds
    /// it; a box's three sides are each their own.
    #[test]
    fn a_cylinders_diameter_is_its_depth() {
        let mut record = course_with_a_gap();
        let ctx = context();
        let mut selection = select("g1");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
            let cylinder = drawn.find(Role::Button, "Cylinder");
            let set = pass(&ctx, &mut source, &mut selection, click(cylinder));
            assert!(set.dirty);
        }
        assert_eq!(zone_params(&record, "g1").shape, ZoneShape::Cylinder);
        assert_eq!(zone_params(&record, "g1").size, Fp3([6.0, 4.0, 6.0]));
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            // The cylinder's diameter and height.
            let spins = drawn.spins_after("Size (m):");
            assert_eq!(spins.len(), 2, "{:#?}", drawn.nodes);
            let set = pass(&ctx, &mut source, &mut selection, set_value(spins[0], 9.0));
            assert!(set.dirty);
        }
        assert_eq!(zone_params(&record, "g1").size, Fp3([9.0, 4.0, 9.0]));
    }

    #[test]
    fn a_long_name_is_refused_where_it_is_typed() {
        assert_eq!(name_refusal(&"x".repeat(MAX_PLAY_NAME_CHARS)), None);
        assert_eq!(
            name_refusal(&"x".repeat(MAX_PLAY_NAME_CHARS + 1)).as_deref(),
            Some("At most 32 characters.")
        );
        assert_eq!(
            name_refusal("  short  "),
            None,
            "spaces round it are trimmed"
        );
    }

    /// The collectible panel draws its controls and its hunt's check, and a
    /// token click writes only a change.
    #[test]
    fn the_collectible_panel_shows_its_hunt_and_sets_its_token() {
        let mut record = record(
            vec![("coin", crate::for_tests::token("gold"))],
            vec![absolute("coin")],
        );
        let ctx = context();
        let mut selection = select("coin");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, "Collectible settings");
            assert!(!drawn.dirty);
            assert!(drawn.has_text(HUNT_CHECK));
            assert!(drawn.has_text("\"gold\": 1 piece in the world"));
            assert!(drawn.has_text("Warning: A hunt of one piece is found, not timed"));
            let coin = drawn.find(Role::Button, "Coin");
            assert!(!pass(&ctx, &mut source, &mut selection, click(coin)).dirty);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            let gem = drawn.find(Role::Button, "Gem");
            let set = pass(&ctx, &mut source, &mut selection, click(gem));
            assert!(set.dirty);
            assert_eq!(set.label.as_deref(), Some("collectible token Gem"));
        }
        match &record.generators["coin"].kind {
            GeneratorKind::Collectible(params) => assert_eq!(params.token, CollectibleToken::Gem),
            other => panic!("{other:?}"),
        }
    }

    /// An avatar's tree offers no play facts: the panel still draws, with
    /// no check under it.
    #[test]
    fn a_source_with_no_world_has_no_play_facts() {
        let mut visuals = zone("loop", ZoneRole::Start, 1);
        let source = super::super::AvatarVisualsTreeSource::new(&mut visuals);
        assert_eq!(source.play_facts(&GenNodeId::root("visuals")), None);
    }

    // -----------------------------------------------------------------
    // The game panel (#2021) and the role Area
    // -----------------------------------------------------------------

    use crate::pds::rules::{EnterMode, Rule, RuleAction, RuleTrigger};

    /// A game's section, as the kind picker names the kind.
    fn game_settings() -> String {
        format!("{} settings", GeneratorKind::display_name("Rules"))
    }

    fn rules_of<'r>(record: &'r RoomRecord, item: &str) -> &'r RulesParams {
        match &record.generators[item].kind {
            GeneratorKind::Rules(params) => params,
            other => panic!("{item} is {other:?}"),
        }
    }

    /// A world of a game `Tower` holding `rules`, two placed plates and a
    /// placed door.
    fn tower(rules: Vec<Rule>) -> RoomRecord {
        let area = || zone("", ZoneRole::Area, 1);
        record(
            vec![
                (
                    "Tower",
                    Generator::from_kind(GeneratorKind::Rules(RulesParams {
                        rules,
                        ..Default::default()
                    })),
                ),
                ("plate_1", area()),
                ("plate_2", area()),
                ("door", Generator::default_cuboid()),
            ],
            vec![absolute("plate_1"), absolute("plate_2"), absolute("door")],
        )
    }

    /// One pass after another: click `role` `label` in a fresh pass, and
    /// return what that click did.
    fn click_on(
        ctx: &egui::Context,
        source: &mut dyn GeneratorTreeSource,
        selection: &mut TreeSelection,
        role: Role,
        label: &str,
    ) -> Pass {
        let drawn = pass(ctx, source, selection, Vec::new());
        let id = drawn.find(role, label);
        pass(ctx, source, selection, click(id))
    }

    /// A rule added, its trigger and its areas, its mode and its action set,
    /// then moved and removed: each one named edit, each written once.
    #[test]
    fn a_rule_is_added_edited_moved_and_removed() {
        let mut record = tower(Vec::new());
        let ctx = context();
        let mut selection = select("Tower");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, &game_settings());
            assert!(!drawn.dirty, "drawing edits nothing");
            assert!(drawn.has_text("No rules yet."));
            assert!(
                drawn.has_text("works without being placed"),
                "{:#?}",
                drawn.nodes
            );
            assert!(!drawn.has_text("not placed in the world"));
            let added = click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            assert!(added.dirty);
            assert_eq!(added.label.as_deref(), Some("add game rule"));
        }
        assert_eq!(
            rules_of(&record, "Tower").rules,
            [Rule::new(
                RuleTrigger::VisitBegan(Default::default()),
                vec![]
            )]
        );
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(
                drawn.has_text("1. When the visit begins: nothing yet"),
                "{:#?}",
                drawn.nodes
            );
            assert!(!drawn.has_text("On a wrong step:"));
            // The trigger, from its picker.
            let opening = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::ComboBox,
                "the visit begins",
            );
            assert!(!opening.dirty, "opening a picker edits nothing");
            let set = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "an area is entered",
            );
            assert!(set.dirty);
            assert_eq!(
                set.label.as_deref(),
                Some("rule trigger an area is entered")
            );
            // An area, from the world's.
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Area");
            let area = click_on(&ctx, &mut source, &mut selection, Role::Button, "plate_2");
            assert!(area.dirty);
            assert_eq!(area.label.as_deref(), Some("add trigger area"));
            // In this order: the wrong step's list shows.
            let order = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "In this order",
            );
            assert!(order.dirty);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(drawn.has_text("On a wrong step:"), "{:#?}", drawn.nodes);
            // An action, then its piece.
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Action");
            let action = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "Hide a piece",
            );
            assert!(action.dirty);
            assert_eq!(action.label.as_deref(), Some("add action"));
            click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::ComboBox,
                "Pick one",
            );
            let piece = click_on(&ctx, &mut source, &mut selection, Role::Button, "door");
            assert!(piece.dirty);
            assert_eq!(piece.label.as_deref(), Some("action piece"));
        }
        let rule = &rules_of(&record, "Tower").rules[0];
        assert_eq!(rule.when.areas(), ["plate_2".to_owned()]);
        assert!(rule.when.is_order());
        assert_eq!(rule.then.len(), 1);
        assert_eq!(rule.then[0].piece(), Some("door"));
        assert!(matches!(&rule.when, RuleTrigger::Entered(p) if p.mode == EnterMode::Order));
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(
                drawn.has_text("1. When plate_2 is entered: hide door"),
                "{:#?}",
                drawn.nodes
            );
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            // The first rule's Down is the first drawn.
            let moved = click_on(&ctx, &mut source, &mut selection, Role::Button, "Down");
            assert!(moved.dirty);
            assert_eq!(moved.label.as_deref(), Some("move game rule down"));
        }
        let rules = &rules_of(&record, "Tower").rules;
        assert!(matches!(rules[0].when, RuleTrigger::VisitBegan(_)));
        assert!(rules[1].when.is_order());
        {
            let mut source = RoomTreeSource::new(&mut record);
            let removed = click_on(&ctx, &mut source, &mut selection, Role::Button, "Remove");
            assert!(removed.dirty);
            assert_eq!(removed.label.as_deref(), Some("remove game rule"));
        }
        let rules = &rules_of(&record, "Tower").rules;
        assert_eq!(rules.len(), 1);
        assert!(rules[0].when.is_order());
    }

    /// At 16 rules "+ Rule" adds nothing, and at 8 actions "+ Action" opens
    /// no menu: the caps the sanitiser holds. The 16th rule is added here,
    /// which opens its row, and filled to the cap through its own "+ Action"
    /// (#2021 critic L10: a row drawn shut shows no "+ Action" to refuse).
    #[test]
    fn the_caps_stop_the_add_buttons() {
        use crate::pds::limits::{MAX_RULE_ACTIONS, MAX_RULES_PER_GAME};
        let full = Rule::new(
            RuleTrigger::VisitBegan(Default::default()),
            vec![RuleAction::StopRun(Default::default()); MAX_RULE_ACTIONS],
        );
        let mut record = tower(vec![full; MAX_RULES_PER_GAME - 1]);
        let ctx = context();
        let mut selection = select("Tower");
        let menu_item = |pass: &Pass| {
            pass.nodes
                .iter()
                .any(|(_, r, l)| *r == Role::Button && l == "Stop the run")
        };
        {
            let mut source = RoomTreeSource::new(&mut record);
            opened(&ctx, &mut source, &mut selection, &game_settings());
            let added = click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            assert!(added.dirty, "the 16th rule");
            for n in 1..=MAX_RULE_ACTIONS {
                click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Action");
                let one = click_on(
                    &ctx,
                    &mut source,
                    &mut selection,
                    Role::Button,
                    "Stop the run",
                );
                assert!(one.dirty, "action {n}");
            }
            let refused = click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Action");
            assert!(!refused.dirty);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(!menu_item(&drawn), "no menu opens at the cap");
            let refused = click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            assert!(!refused.dirty, "no 17th rule");
        }
        let rules = &rules_of(&record, "Tower").rules;
        assert_eq!(rules.len(), MAX_RULES_PER_GAME);
        assert_eq!(rules[MAX_RULES_PER_GAME - 1].then.len(), MAX_RULE_ACTIONS);
        assert!(rules.iter().all(|rule| rule.wrong.is_empty()));
    }

    /// A rule's wrong-step actions stay listed when its trigger stops being
    /// an order of areas: said never to run, to be removed, with nothing to
    /// add to them - and kept in the record until they are (#2021 critic
    /// M1).
    #[test]
    fn wrong_steps_stay_listed_when_the_order_goes() {
        let mut record = tower(Vec::new());
        let ctx = context();
        let mut selection = select("Tower");
        let adds = |pass: &Pass| -> Vec<NodeId> {
            pass.nodes
                .iter()
                .filter(|(_, r, l)| *r == Role::Button && l == "+ Action")
                .map(|(id, _, _)| *id)
                .collect()
        };
        {
            let mut source = RoomTreeSource::new(&mut record);
            opened(&ctx, &mut source, &mut selection, &game_settings());
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::ComboBox,
                "the visit begins",
            );
            click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "an area is entered",
            );
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Area");
            click_on(&ctx, &mut source, &mut selection, Role::Button, "plate_1");
            click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "In this order",
            );
            // The wrong step's "+ Action" is the second drawn.
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            let both = adds(&drawn);
            assert_eq!(both.len(), 2, "{:#?}", drawn.nodes);
            pass(&ctx, &mut source, &mut selection, click(both[1]));
            let buzz = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "Play a sound",
            );
            assert_eq!(buzz.label.as_deref(), Some("add action on a wrong step"));
            let any = click_on(&ctx, &mut source, &mut selection, Role::Button, "Any one");
            assert!(any.dirty);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(drawn.has_text("On a wrong step:"), "{:#?}", drawn.nodes);
            assert!(drawn.has_text("These never run"));
            assert_eq!(
                adds(&drawn).len(),
                1,
                "nothing to add to a step never taken"
            );
        }
        assert_eq!(
            rules_of(&record, "Tower").rules[0].wrong.len(),
            1,
            "kept, not dropped unasked"
        );
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            let at = drawn
                .nodes
                .iter()
                .position(|(_, _, l)| l == "On a wrong step:")
                .expect("the wrong step's list");
            let remove = drawn.nodes[at..]
                .iter()
                .find(|(_, r, l)| *r == Role::Button && l == "Remove")
                .map(|(id, _, _)| *id)
                .expect("its action's Remove");
            let removed = pass(&ctx, &mut source, &mut selection, click(remove));
            assert_eq!(
                removed.label.as_deref(),
                Some("remove action on a wrong step")
            );
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(
                !drawn.has_text("On a wrong step:"),
                "gone with its last action"
            );
        }
        assert!(rules_of(&record, "Tower").rules[0].wrong.is_empty());
    }

    /// A message's text is written when the field lets go of the keyboard,
    /// not at each keystroke, and cleaned and cut as the sanitiser cleans
    /// it: an invisible character out, the ends trimmed, then cut at the
    /// record's bound (#2021 critic L5).
    #[test]
    fn a_message_is_written_on_enter_not_per_keystroke() {
        use crate::pds::limits::MAX_RULE_TEXT_CHARS;
        let mut record = tower(Vec::new());
        let ctx = context();
        let mut selection = select("Tower");
        {
            let mut source = RoomTreeSource::new(&mut record);
            opened(&ctx, &mut source, &mut selection, &game_settings());
            // A new rule opens, and a message is added to it.
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Rule");
            click_on(&ctx, &mut source, &mut selection, Role::Button, "+ Action");
            let added = click_on(
                &ctx,
                &mut source,
                &mut selection,
                Role::Button,
                "Show a message",
            );
            assert!(added.dirty);
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            let field = drawn
                .nodes
                .iter()
                .find(|(_, r, _)| *r == Role::TextInput)
                .map(|(id, _, _)| *id)
                .expect("the message's field");
            let focus = vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Focus,
                target_tree: TreeId::ROOT,
                target_node: field,
                data: None,
            })];
            assert!(!pass(&ctx, &mut source, &mut selection, focus).dirty);
            let long = format!("\u{200B} {}", "x".repeat(MAX_RULE_TEXT_CHARS + 10));
            let typed = pass(
                &ctx,
                &mut source,
                &mut selection,
                vec![egui::Event::Text(long)],
            );
            assert!(!typed.dirty, "a keystroke writes nothing");
            let enter = egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let committed = pass(&ctx, &mut source, &mut selection, vec![enter]);
            assert!(committed.dirty, "Enter writes it");
            assert_eq!(committed.label.as_deref(), Some("action message"));
        }
        let RuleAction::Message(message) = &rules_of(&record, "Tower").rules[0].then[0] else {
            panic!("still a message");
        };
        assert_eq!(
            message.text,
            "x".repeat(MAX_RULE_TEXT_CHARS),
            "cleaned, trimmed and cut at the bound"
        );
        use crate::pds::sanitize::Sanitize as _;
        let mut cleaned = rules_of(&record, "Tower").clone();
        cleaned.sanitize();
        assert_eq!(
            &cleaned,
            rules_of(&record, "Tower"),
            "what the sanitiser keeps"
        );
    }

    /// A game this build cannot read whole is shown read-only: its summary,
    /// no panel.
    #[test]
    fn an_inert_game_is_read_only() {
        let rule = Rule::new(RuleTrigger::Unknown, vec![]);
        let mut record = tower(vec![rule]);
        let ctx = context();
        let mut selection = select("Tower");
        let mut source = RoomTreeSource::new(&mut record);
        let drawn = opened(&ctx, &mut source, &mut selection, &game_settings());
        assert!(drawn.has_text("Read only"), "{:#?}", drawn.nodes);
        assert!(!drawn.nodes.iter().any(|(_, _, l)| l == "+ Rule"));
        assert!(drawn.has_text(GAME_CHECK));
    }

    /// The role Area is offered; picking it takes off the course, the gate
    /// order and the bodies in the same edit, and the rows an area ignores
    /// are not drawn.
    #[test]
    fn the_area_role_clears_what_an_area_ignores() {
        let mut record = course_with_a_gap();
        if let GeneratorKind::Zone(params) = &mut record.generators.get_mut("g3").unwrap().kind {
            params.vehicles = ZoneVehicles::Car;
        }
        let ctx = context();
        let mut selection = select("g3");
        {
            let mut source = RoomTreeSource::new(&mut record);
            let drawn = opened(&ctx, &mut source, &mut selection, ZONE_SETTINGS);
            let area = drawn.find(Role::Button, "Area");
            let set = pass(&ctx, &mut source, &mut selection, click(area));
            assert!(set.dirty);
            assert_eq!(set.label.as_deref(), Some("zone role Area"));
            let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
            assert!(drawn.has_text("An area draws nothing for visitors"));
            for gone in ["Renumber gates", "Any body", "Frame"] {
                assert!(!drawn.nodes.iter().any(|(_, _, l)| l == gone), "{gone}");
            }
            assert!(drawn.has_text(AREA_CHECK), "{:#?}", drawn.nodes);
        }
        let params = zone_params(&record, "g3");
        assert!(params.is_area());
        assert_eq!(
            (params.course.as_str(), params.order, params.vehicles),
            ("", 1, ZoneVehicles::Any)
        );
    }

    /// #2021: the item list marks a piece a game hides, by the game.
    #[test]
    fn the_tree_source_names_the_game_hiding_an_item() {
        let mut record = tower(Vec::new());
        let hidden = crate::play::rules::HiddenPieces::of(&[("door", "Tower")]);
        let source = RoomTreeSource::new(&mut record).with_hidden(Some(&hidden));
        assert_eq!(source.hidden_by("door"), Some("Tower"));
        assert_eq!(source.hidden_by("plate_1"), None);
    }

    /// A hidden item's own panel names the game hiding it (#2021 critic
    /// D2): its row in the list keeps its words, which are its name to an
    /// agent, and is only drawn italic and dimmed.
    #[test]
    fn a_hidden_items_panel_names_the_game_hiding_it() {
        let mut record = tower(Vec::new());
        let hidden = crate::play::rules::HiddenPieces::of(&[("door", "Tower")]);
        let ctx = context();
        let mut selection = select("door");
        let mut source = RoomTreeSource::new(&mut record).with_hidden(Some(&hidden));
        let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
        assert!(drawn.has_text("· hidden by Tower"), "{:#?}", drawn.nodes);
        let mut selection = select("plate_1");
        let drawn = pass(&ctx, &mut source, &mut selection, Vec::new());
        assert!(!drawn.has_text("hidden by"), "{:#?}", drawn.nodes);
    }

    /// #2021: an item copied under a new key - a Duplicate, an inventory
    /// item added again under a taken name - names itself by that key: a
    /// game that starts itself over starts the copy over.
    #[test]
    fn a_game_added_under_a_taken_name_starts_its_copy_over() {
        use crate::pds::rules::GameParts;
        let game = Generator::from_kind(GeneratorKind::Rules(RulesParams {
            rules: vec![Rule::new(
                RuleTrigger::VisitBegan(Default::default()),
                vec![RuleAction::StartOver(GameParts {
                    game: "Tower".into(),
                    ..Default::default()
                })],
            )],
            ..Default::default()
        }));
        let mut record = tower(Vec::new());
        let mut source = RoomTreeSource::new(&mut record);
        let start_over_of = |source: &RoomTreeSource, name: &str| -> String {
            let GeneratorKind::Rules(game) = &source.get_root(name).unwrap().kind else {
                panic!("{name} is a game");
            };
            game.rules[0].then[0].game().unwrap().to_owned()
        };
        let name = source
            .add_root_copy("Tower", game.clone())
            .expect("room for it");
        assert_ne!(name, "Tower");
        assert_eq!(
            start_over_of(&source, &name),
            name,
            "the copy starts itself over"
        );
        // Under its own name, nothing changes.
        let fresh = source
            .add_root_copy("Fresh", game.clone())
            .expect("room for it");
        assert_eq!(fresh, "Fresh");
        assert_eq!(start_over_of(&source, "Fresh"), "Tower");
        // No copy - a part moved to the top level under its kind's name, a
        // new or catalogue item - keeps every reference, even one that
        // happens to equal the name it was added under (#2021 critic L1).
        let moved = source.add_root("Tower", game.clone()).expect("room for it");
        assert_ne!(moved, "Tower");
        assert_eq!(
            start_over_of(&source, &moved),
            "Tower",
            "still the game it named"
        );
    }
}
