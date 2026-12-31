//! Placements tab - persistent master-detail (#825 / W4): a left list
//! panel with the Add actions ABOVE it, and a right detail panel for the
//! selected `Absolute`, `Scatter`, or `Grid` placement, plus the
//! `ScatterBounds` and `BiomeFilter` sub-widgets. Same split-panel
//! layout as the Region Assets tab, so the window's tabs share one
//! navigation model.
//!
//! New placements spawn AT THE PLAYER'S POSITION (snap-to-terrain on, so
//! they land on the ground where the owner is standing) instead of at
//! the world origin - an origin add 500 m away read as "the button is
//! broken".

use bevy_egui::egui;

use crate::pds::{
    BiomeFilter, Fp, Fp2, Fp3, GeneratorKind, Placement, RoomRecord, ScatterBounds,
    ScatterNaturalness, TransformData, WaterRelation,
};

use super::environment::PlayerPose;
use super::widgets::{
    drag_u32, draw_place_and_turn, draw_transform_no_scale, fp_slider, generator_combo, u64_row,
};

/// One-line list/heading label for a placement row.
fn placement_label(index: usize, placement: &Placement) -> String {
    match placement {
        Placement::Absolute { generator_ref, .. } => {
            format!("#{index} Absolute › {generator_ref}")
        }
        Placement::Scatter {
            generator_ref,
            count,
            ..
        } => {
            format!("#{index} Scatter × {count} › {generator_ref}")
        }
        Placement::Grid {
            generator_ref,
            counts,
            ..
        } => {
            format!(
                "#{index} Grid {}x{}x{} › {generator_ref}",
                counts[0], counts[1], counts[2]
            )
        }
        Placement::Instances {
            generator_ref,
            copies,
            ..
        } => {
            format!("#{index} Instances × {} › {generator_ref}", copies.len())
        }
        Placement::Unknown => format!("#{index} (unknown)"),
    }
}

/// The Placements list's own state, bundled (#1244 f414 / f415).
///
/// A seeded settlement hands the owner several hundred machine-authored
/// rows on arrival, interleaved with their own, in raw record order with
/// no filter, no sort and no grouping - and the single control that looked
/// like a filter (`draw_biome_filter`) edits a RECORD field on the
/// selected scatter, filtering terrain layers at compile time rather than
/// the list.
pub(super) struct PlacementList<'a> {
    pub filter: &'a mut String,
    pub sort: &'a mut crate::ui::room::PlacementSort,
    /// Rows selected BESIDE the anchor. The anchor stays the gizmo target.
    pub extra: &'a mut Vec<usize>,
    /// The shared confirm the bulk delete parks behind, carrying the rows
    /// it will remove.
    pub bulk_delete: &'a mut crate::ui::confirm::ConfirmState<Vec<usize>>,
    /// The copy of an instance set the gizmo moves (#1644), as
    /// `(placement, copy)`.
    pub picked_copy: &'a mut Option<(usize, usize)>,
    /// What the grammars said, for why a set's variant draws nothing.
    pub grammar_diag: Option<&'a crate::world_builder::grammar_diag::GrammarDiagnostics>,
}

/// The rows to draw, in display order (#1244 f414).
///
/// Returns record INDICES, never a reordered record: the index is the
/// placement's identity to the gizmo, the visualiser, the detail panel and
/// the delete path, so display order and storage order have to stay
/// separate things. Pure, which is the only way this is testable.
pub(super) fn visible_rows(
    placements: &[Placement],
    filter: &str,
    sort: crate::ui::room::PlacementSort,
) -> Vec<usize> {
    use crate::ui::room::PlacementSort;
    let needle = filter.trim().to_lowercase();
    let mut rows: Vec<usize> = placements
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            // Filter on the row's OWN text - which already embeds the
            // generator name - so "where are this asset's placements" is
            // answered for free.
            needle.is_empty() || placement_label(*i, p).to_lowercase().contains(&needle)
        })
        .map(|(i, _)| i)
        .collect();
    match sort {
        PlacementSort::Order => {}
        PlacementSort::Generator => {
            rows.sort_by_key(|&i| (placement_target(&placements[i]).to_lowercase(), i))
        }
        PlacementSort::Kind => rows.sort_by_key(|&i| (placement_kind_rank(&placements[i]), i)),
    }
    rows
}

/// The anchor plus its sidecar rows, in ascending order (#1244 f415).
fn selected_rows(anchor: Option<usize>, extra: &[usize]) -> Vec<usize> {
    let mut all: Vec<usize> = anchor.into_iter().chain(extra.iter().copied()).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Point a placement at a different generator (#1244 f415). `Unknown` is
/// left alone: the editor refuses to write into a schema it cannot read.
fn retarget_placement(placement: &mut Placement, target: &str) {
    match placement {
        Placement::Absolute { generator_ref, .. }
        | Placement::Scatter { generator_ref, .. }
        | Placement::Grid { generator_ref, .. }
        | Placement::Instances { generator_ref, .. } => *generator_ref = target.to_string(),
        Placement::Unknown => {}
    }
}

/// The generator a placement points at, or `""` for an unknown variant.
fn placement_target(placement: &Placement) -> &str {
    placement.generator_ref().unwrap_or("")
}

/// Stable rank for the Kind sort: Absolute, Scatter, Grid, Instances,
/// Unknown.
fn placement_kind_rank(placement: &Placement) -> u8 {
    match placement {
        Placement::Absolute { .. } => 0,
        Placement::Scatter { .. } => 1,
        Placement::Grid { .. } => 2,
        Placement::Instances { .. } => 3,
        Placement::Unknown => 4,
    }
}

/// What a click on a placement row does, given the modifiers (#1244 f415).
///
/// Pure so the range arithmetic is testable: the shift-range is taken over
/// the DISPLAY order, not the record order, or a filtered or re-sorted
/// list would select rows the user cannot see.
pub(super) fn click_selection(
    rows: &[usize],
    clicked: usize,
    anchor: Option<usize>,
    shift: bool,
    ctrl: bool,
    extra: &[usize],
) -> (Option<usize>, Vec<usize>) {
    if shift
        && let Some(anchor) = anchor
        && let (Some(from), Some(to)) = (
            rows.iter().position(|&i| i == anchor),
            rows.iter().position(|&i| i == clicked),
        )
    {
        let (lo, hi) = if from <= to { (from, to) } else { (to, from) };
        // The anchor stays the anchor: extending a range must not move the
        // gizmo, or a 40-row shift-click would re-target it 40 times.
        let extra = rows[lo..=hi]
            .iter()
            .copied()
            .filter(|&i| i != anchor)
            .collect();
        return (Some(anchor), extra);
    }
    if ctrl {
        let mut extra = extra.to_vec();
        match anchor {
            Some(a) if a == clicked => {
                // Ctrl-clicking the anchor promotes the next selected row.
                let next = extra.first().copied();
                extra.retain(|&i| Some(i) != next);
                return (next, extra);
            }
            _ => {
                if let Some(pos) = extra.iter().position(|&i| i == clicked) {
                    extra.remove(pos);
                    return (anchor, extra);
                }
                if let Some(a) = anchor {
                    extra.push(a);
                }
                return (Some(clicked), extra);
            }
        }
    }
    (Some(clicked), Vec::new())
}

/// Remove several placements at once, highest index first so the earlier
/// removals cannot shift the later ones (#1244 f415).
pub(super) fn remove_placements(placements: &mut Vec<Placement>, mut rows: Vec<usize>) {
    rows.sort_unstable();
    rows.dedup();
    for index in rows.into_iter().rev() {
        if index < placements.len() {
            placements.remove(index);
        }
    }
}

/// The player's ground position as an anchor for a fresh placement -
/// `[x, z]` when the pose is known, world origin otherwise.
pub(super) fn anchor_xz(player_pose: Option<PlayerPose>) -> [f32; 2] {
    player_pose.map(|p| [p.x, p.z]).unwrap_or([0.0, 0.0])
}

/// Fresh `Absolute` at the player's feet: snapped, so Y is a surface
/// offset and 0 lands it exactly on the ground at the anchor. The agent's
/// `place` (#1422) puts a catalogue item down with this too.
pub fn new_absolute_placement(target: String, anchor: [f32; 2]) -> Placement {
    Placement::Absolute {
        generator_ref: target,
        transform: TransformData {
            translation: Fp3([anchor[0], 0.0, anchor[1]]),
            ..TransformData::default()
        },
        snap_to_terrain: true,
        avoid_water: false,
        avoid_water_clearance: Fp(0.0),
        seed: None,
        params: Default::default(),
        size: Default::default(),
    }
}

/// Fresh `Scatter` whose bounds circle is centred on the anchor.
pub(super) fn new_scatter_placement(target: String, anchor: [f32; 2]) -> Placement {
    let mut bounds = ScatterBounds::default();
    match &mut bounds {
        ScatterBounds::Circle { center, .. } | ScatterBounds::Rect { center, .. } => {
            *center = Fp2(anchor);
        }
    }
    Placement::Scatter {
        generator_ref: target,
        bounds,
        count: 16,
        local_seed: 1,
        biome_filter: BiomeFilter::default(),
        snap_to_terrain: true,
        random_yaw: true,
        avoid_urban: false,
        float_on_water: false,
        // No clumping or jitter by default: a fresh scatter should do the
        // plainly predictable thing, and the Naturalness section is right
        // there. But its instances sit on the ground they stand on (#1765,
        // on for a new scatter by the owner's choice): a scatter of trees
        // wants the tilt at 0.
        naturalness: ScatterNaturalness {
            ground_tilt: Fp(1.0),
            ..ScatterNaturalness::default()
        },
    }
}

/// Fresh `Grid` anchored at the player's feet (snapped: the compile
/// replaces Y with the terrain height).
fn new_grid_placement(target: String, anchor: [f32; 2]) -> Placement {
    Placement::Grid {
        generator_ref: target,
        transform: TransformData {
            translation: Fp3([anchor[0], 0.0, anchor[1]]),
            ..TransformData::default()
        },
        counts: [2, 1, 2],
        gaps: Fp3([2.0, 2.0, 2.0]),
        snap_to_terrain: true,
        random_yaw: false,
    }
}

/// Fresh instance set (#1643) anchored at the player's feet, snapped, with
/// one copy at its anchor: more are added in its Copies section.
pub(super) fn new_instances_placement(target: String, anchor: [f32; 2]) -> Placement {
    Placement::Instances {
        generator_ref: target,
        transform: TransformData {
            translation: Fp3([anchor[0], 0.0, anchor[1]]),
            ..TransformData::default()
        },
        snap_to_terrain: true,
        solid: crate::pds::InstanceSolid::default(),
        variants: Vec::new(),
        copies: vec![crate::pds::InstanceCopy::at(0.0, 0.0, 0.0)],
        line: None,
    }
}

// Rows the placement list was asked to DRAW on this thread - the
// instrument for #1270 f420. The fix is about a count, not a duration,
// and this repo has no way to assert on a frame time.
//
// Thread-local and not a global: `cargo test --lib` runs the suite in one
// process on many threads (#1147, #1189).
#[cfg(test)]
thread_local! {
    static ROWS_DRAWN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_placements_tab(
    ui: &mut egui::Ui,
    record: &mut RoomRecord,
    selected: &mut Option<usize>,
    heightmap: Option<&crate::terrain::FinishedHeightMap>,
    player_pose: Option<PlayerPose>,
    dirty: &mut bool,
    // Undo-entry label channel (#865): add/remove name themselves;
    // detail-panel widget edits fall back to the tab-level label.
    label: &mut crate::ui::undo::LabelSlot,
    // Finding a row, and operating on more than one of them (#1244 f414 /
    // f415): the substring filter, the display order, the extra selected
    // rows, and the confirm the bulk delete parks behind.
    list: PlacementList<'_>,
) {
    // Sorted: `record.generators` is a HashMap, so unsorted keys would put
    // the combos in nondeterministic hash order (varying between sessions).
    let mut all_names: Vec<String> = record.generators.keys().cloned().collect();
    all_names.sort();
    // Targets valid for Scatter/Grid: any root generator that is neither
    // a Terrain (unique by design - duplicating it would spawn
    // conflicting heightfield colliders) nor a Water (water is
    // child-only, so it can never legally be a root). Absolute is
    // unrestricted.
    let mut eligible_names: Vec<String> = record
        .generators
        .iter()
        .filter(|(_, g)| {
            !matches!(
                g.kind,
                GeneratorKind::Terrain(_) | GeneratorKind::Water { .. }
            )
        })
        .map(|(name, _)| name.clone())
        .collect();
    eligible_names.sort();

    // Drop a selection whose row vanished (delete, Load-from-PDS shrink).
    if selected.is_some_and(|i| i >= record.placements.len()) {
        *selected = None;
    }

    crate::ui::layout::list_panel(ui, "placements_list_panel")
        .resizable(true)
        .show(ui, |ui| {
            // Add actions ABOVE the list (#825). Every add stands down at
            // the placement cap with the reason (#1210) - the 1025th used
            // to be pushed, selected, and truncated by the next flush.
            let anchor = anchor_xz(player_pose);
            let cap = crate::ui::room::caps::Cap::Placements;
            let full = cap.is_full(record.placements.len());
            let full_reason = cap.full_reason();
            let (count_text, tone) = cap.readout(record.placements.len());
            ui.label(
                egui::RichText::new(count_text)
                    .small()
                    .color(crate::ui::room::caps::tone_color(ui, tone)),
            );
            ui.horizontal(|ui| {
                // Refused with no region asset to point at (#1239 f71).
                // The cap gate was already here; what was missing is the
                // one its two SIBLINGS have always had - `+ Scatter` and
                // `+ Grid` refuse an ineligible target for exactly this
                // reason. Unconditionally enabled, `+ Absolute` took
                // `all_names.first().unwrap_or_default()` - the EMPTY
                // string - and minted a row reading "#0 Absolute › " that
                // spawns nothing, survives `sanitize` (only Scatter/Grid
                // with ineligible targets are dropped), and is published;
                // its Generator dropdown is empty, so it cannot be
                // repaired either.
                let absolute_refusal = if full {
                    full_reason.as_str()
                } else {
                    "Add an item first - a placement has to point at one"
                };
                if ui
                    .add_enabled(
                        !full && !all_names.is_empty(),
                        egui::Button::new("+ Absolute").small(),
                    )
                    .on_hover_text("Add a single placement at your position")
                    .on_disabled_hover_text(absolute_refusal)
                    .clicked()
                {
                    label.set("add of absolute placement");
                    record.placements.push(new_absolute_placement(
                        all_names.first().cloned().unwrap_or_default(),
                        anchor,
                    ));
                    *selected = Some(record.placements.len() - 1);
                    *dirty = true;
                }
                // Scatter and Grid require an eligible target - disable the
                // buttons when every generator in the record is a Terrain or
                // Water root, so the user can't seed an immediately-invalid
                // placement that the sanitiser would just drop on next save.
                let has_eligible = !eligible_names.is_empty();
                let scatter_refusal = if full {
                    full_reason.as_str()
                } else {
                    "No scatterable item in this world yet"
                };
                if ui
                    .add_enabled(
                        has_eligible && !full,
                        egui::Button::new("+ Scatter").small(),
                    )
                    .on_hover_text("Scatter instances in a region centred on you")
                    .on_disabled_hover_text(scatter_refusal)
                    .clicked()
                {
                    label.set("add of scatter placement");
                    record.placements.push(new_scatter_placement(
                        eligible_names.first().cloned().unwrap_or_default(),
                        anchor,
                    ));
                    *selected = Some(record.placements.len() - 1);
                    *dirty = true;
                }
                if ui
                    .add_enabled(has_eligible && !full, egui::Button::new("+ Grid").small())
                    .on_hover_text("Add a grid of instances anchored at your position")
                    .on_disabled_hover_text(scatter_refusal)
                    .clicked()
                {
                    label.set("add of grid placement");
                    record.placements.push(new_grid_placement(
                        eligible_names.first().cloned().unwrap_or_default(),
                        anchor,
                    ));
                    *selected = Some(record.placements.len() - 1);
                    *dirty = true;
                }
                if ui
                    .add_enabled(
                        has_eligible && !full,
                        egui::Button::new("+ Instances").small(),
                    )
                    .on_hover_text(
                        "Add a set of copies of one item, drawn merged: each copy \
                         placed by hand in its Copies section",
                    )
                    .on_disabled_hover_text(scatter_refusal)
                    .clicked()
                {
                    label.set("add of instance set");
                    record.placements.push(new_instances_placement(
                        eligible_names.first().cloned().unwrap_or_default(),
                        anchor,
                    ));
                    *selected = Some(record.placements.len() - 1);
                    *dirty = true;
                }
            });
            ui.separator();

            // Find a row (#1244 f414). The filter runs over the row's own
            // label, which already embeds the generator name.
            ui.horizontal(|ui| {
                crate::ui::affordances::text_edit(
                    ui,
                    egui::TextEdit::singleline(list.filter)
                        .desired_width(120.0)
                        .hint_text("Filter…"),
                )
                .on_hover_text("Show only rows whose label contains this text");
                egui::ComboBox::from_id_salt("placement_sort")
                    .selected_text(list.sort.label())
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        for option in crate::ui::room::PlacementSort::ALL {
                            ui.selectable_value(list.sort, option, option.label());
                        }
                    });
            });

            let rows = visible_rows(&record.placements, list.filter, *list.sort);
            if !list.filter.trim().is_empty() {
                ui.label(
                    egui::RichText::new(format!(
                        "{} of {} rows",
                        rows.len(),
                        record.placements.len()
                    ))
                    .small()
                    .color(crate::ui::theme::current(ui.ctx()).text_weak),
                );
            }

            // Bulk actions (#1244 f415). Rendered only with more than one
            // row selected - a single selection has its own per-row
            // controls and the detail panel beside it.
            let mut selection = selected_rows(*selected, list.extra);
            let mut retarget: Option<String> = None;
            if selection.len() > 1 {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Selected ({})", selection.len())).strong(),
                    );
                    if ui
                        .add(crate::ui::confirm::danger_button(
                            "Delete",
                            &crate::ui::theme::current(ui.ctx()),
                        ))
                        .clicked()
                    {
                        list.bulk_delete.request(
                            "Delete these placements?",
                            format!(
                                "{} placements will be removed from this world. \
                                 The items they point at are kept.",
                                selection.len()
                            ),
                            "Delete",
                            selection.clone(),
                        );
                    }
                    ui.label("Retarget to:");
                    egui::ComboBox::from_id_salt("placement_retarget")
                        .selected_text("Pick an asset…")
                        .width(140.0)
                        .show_ui(ui, |ui| {
                            for name in &all_names {
                                if ui.button(name).clicked() {
                                    retarget = Some(name.clone());
                                }
                            }
                        });
                });
                ui.separator();
            }

            let mut to_remove: Option<usize> = None;
            let (shift, ctrl) = ui.input(|i| (i.modifiers.shift, i.modifiers.command));
            let scroll = egui::ScrollArea::vertical()
                .id_salt("placements_list")
                .auto_shrink([false, false]);
            if rows.is_empty() {
                scroll.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(if record.placements.is_empty() {
                            "(no placements - click + Absolute above)"
                        } else {
                            "(no rows match the filter)"
                        })
                        .small()
                        .color(crate::ui::theme::current(ui.ctx()).text_weak),
                    );
                });
            } else {
                // Virtualised (#1270 f420). The body used to iterate the
                // WHOLE list: at `MAX_PLACEMENTS` = 1024 that is 1024
                // `format!`s, ~2048 widget layouts and 2048 text galleys
                // per frame to show the twenty rows that fit. #1244 gave
                // this list a filter and a sort, which is how to find a
                // row - not a reason to lay out the ones nobody can see.
                //
                // Every row is one `ui.horizontal` of a `selectable_label`
                // and a `remove_button`, so the height is uniform and
                // `show_rows` applies exactly. It reports the visible
                // range and reserves the rest as blank space, so the
                // scrollbar still measures the full list.
                let row_height = ui.spacing().interact_size.y + ui.spacing().item_spacing.y;
                scroll.show_rows(ui, row_height, rows.len(), |ui, range| {
                    #[cfg(test)]
                    ROWS_DRAWN.with(|n| n.set(n.get() + range.len()));
                    for i in &rows[range] {
                        let i = *i;
                        let p = &record.placements[i];
                        ui.horizontal(|ui| {
                            let picked = *selected == Some(i) || list.extra.contains(&i);
                            if ui
                                .selectable_label(picked, {
                                    let label = placement_label(i, p);
                                    // Carries an authored generator name
                                    // (#1262 f359); the room record is not
                                    // one of the detector's ECS arms.
                                    crate::ui::fonts::note_drawn_text(ui.ctx(), &label);
                                    label
                                })
                                .on_hover_text(
                                    "Shift-click to extend the selection · Ctrl-click to \
                                     add or remove one row",
                                )
                                .clicked()
                            {
                                let (anchor, extra) =
                                    click_selection(&rows, i, *selected, shift, ctrl, list.extra);
                                *selected = anchor;
                                *list.extra = extra;
                            }
                            if crate::ui::affordances::remove_button(ui, "Delete this placement")
                                .clicked()
                            {
                                to_remove = Some(i);
                            }
                        });
                    }
                });
            }

            if let Some(target) = retarget {
                selection = selected_rows(*selected, list.extra);
                for &index in &selection {
                    if let Some(p) = record.placements.get_mut(index) {
                        retarget_placement(p, &target);
                    }
                }
                label.set(format!(
                    "retarget of {} placements to {target}",
                    selection.len()
                ));
                *dirty = true;
            }
            if let Some(rows) = list.bulk_delete.show(ui.ctx(), "placements-bulk") {
                label.set(format!("remove of {} placements", rows.len()));
                remove_placements(&mut record.placements, rows);
                // Every remaining index above a removal shifted; nothing
                // survives the renumbering meaningfully, so the selection
                // goes rather than pointing somewhere arbitrary.
                *selected = None;
                list.extra.clear();
                *dirty = true;
            }
            if let Some(idx) = to_remove {
                label.set(format!(
                    "remove of {}",
                    placement_label(idx, &record.placements[idx])
                ));
                record.placements.remove(idx);
                // Indices above the removal shifted down - keep the same
                // ROW selected where possible, clear if it was the one
                // removed.
                *selected = match *selected {
                    Some(s) if s == idx => None,
                    Some(s) if s > idx => Some(s - 1),
                    other => other,
                };
                // The sidecar selection is renumbered by the same rule.
                list.extra.retain(|&s| s != idx);
                for s in list.extra.iter_mut() {
                    if *s > idx {
                        *s -= 1;
                    }
                }
                *dirty = true;
            }
        });

    egui::CentralPanel::default().show(ui, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("placement_detail")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let Some(idx) = *selected else {
                    ui.label(
                        egui::RichText::new(
                            "Select a placement on the left - or click an object in \
                             the world.",
                        )
                        .small()
                        .color(crate::ui::theme::current(ui.ctx()).text_weak),
                    );
                    return;
                };
                // Read before the placement is borrowed out of the record:
                // un-snapping walks a seeded anchor against it (#1399), and
                // the Grammar seed control shows the item's own (#1505).
                let water_layers = crate::pds::room::water::terrain_layers(record);
                let own_seeds = record
                    .placements
                    .get(idx)
                    .map(|p| own_grammar_seeds(record, placement_target(p)))
                    .unwrap_or_default();
                let picked = list
                    .picked_copy
                    .filter(|(placement, _)| *placement == idx)
                    .map(|(_, copy)| copy);
                let copies = super::instances::CopyContext {
                    picked,
                    detach_refusal: picked
                        .and_then(|copy| crate::pds::instances::detach_refusal(record, idx, copy)),
                    copy_refusal: crate::pds::instances::copy_refusal(record, idx),
                    diagnostics: list.grammar_diag,
                };
                let Some(p) = record.placements.get_mut(idx) else {
                    return;
                };
                ui.heading(placement_label(idx, p));
                ui.add_space(4.0);
                *dirty |= super::this_thing::draw_this_thing(ui, record, idx, label);
                let Some(p) = record.placements.get_mut(idx) else {
                    return;
                };
                let asked = draw_placement_detail(
                    ui,
                    idx,
                    p,
                    &all_names,
                    &eligible_names,
                    heightmap,
                    &water_layers,
                    &own_seeds,
                    copies,
                    dirty,
                );
                if let Some(asked) = asked {
                    apply_copy_action(record, idx, asked, selected, list.picked_copy, label, dirty);
                }
            });
    });
}

/// Do what a set's section asked of its copies (#1644): it holds neither
/// the record nor the selection.
fn apply_copy_action(
    record: &mut RoomRecord,
    item: usize,
    asked: super::instances::CopyAction,
    selected: &mut Option<usize>,
    picked: &mut Option<(usize, usize)>,
    label: &mut crate::ui::undo::LabelSlot,
    dirty: &mut bool,
) {
    use super::instances::CopyAction;
    match asked {
        CopyAction::Pick(copy) => *picked = copy.map(|copy| (item, copy)),
        CopyAction::Delete(copy) => {
            if let Some(Placement::Instances { copies, .. }) = record.placements.get_mut(item)
                && copy < copies.len()
            {
                copies.remove(copy);
                // The picked copy keeps its own numbers: one after the
                // deleted moves up a place, the deleted one is unpicked.
                *picked = match *picked {
                    Some((p, c)) if p == item && c == copy => None,
                    Some((p, c)) if p == item && c > copy => Some((p, c - 1)),
                    other => other,
                };
                label.set(format!("delete of copy {copy} of placement {item}"));
                *dirty = true;
            }
        }
        CopyAction::Detach(copy) => {
            if let Ok(detached) = crate::pds::instances::detach_copy(
                record,
                item,
                copy,
                crate::world_builder::detached_reach,
            ) {
                *selected = Some(detached);
                *picked = None;
                label.set(format!("detach of copy {copy} of placement {item}"));
                *dirty = true;
            }
        }
    }
}

/// The seed each shape grammar of the item named `target` derives with on
/// its own (#1505), one per grammar, in the order the tree lists them: what
/// an absolute placement with no Grammar seed draws them with. Empty when
/// the item has no shape grammar, or no longer exists.
fn own_grammar_seeds(record: &RoomRecord, target: &str) -> Vec<u64> {
    fn walk(node: &crate::pds::Generator, out: &mut Vec<u64>) {
        if let GeneratorKind::Shape { seed, .. } = &node.kind {
            out.push(*seed);
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    if let Some(root) = record.generators.get(target) {
        walk(root, &mut out);
    }
    out
}

/// Why the Grammar seed control has nothing to vary - painted beside it and
/// given as the disabled checkbox's reason, one string so the two cannot
/// drift.
const NO_GRAMMAR: &str = "this item has no shape grammar, so a seed changes nothing";

/// The Grammar seed control of an absolute placement (#1505): off, every
/// shape grammar in the placed item derives with its own seed; on, all of
/// them derive with the number beside it instead, so one item placed down a
/// street draws each copy differently. Switched on, it starts from the own
/// seed of the item's first grammar (`own` holds one per grammar). Where
/// the item's grammars share one seed of their own - one grammar, as most
/// items have - that draws exactly what off draws, so the switch itself
/// moves nothing and the number is then the one to change. Where their own
/// seeds differ, no one seed draws what off draws, and the label beside the
/// switch says so while it is off: how many of the grammars switching it on
/// redraws. It writes the record through the panel's `dirty` flag, the path
/// every other control here takes, so the undo history captures it.
///
/// The number is a text field read as a whole `u64`, as the road network's
/// layout seed is, not a drag number: egui drags and shows a number as an
/// `f64`, which holds a whole number exactly only up to 2^53, so a seed
/// past that was shown as another and rewritten by a click in and out -
/// with no change reported, so nothing recompiled or took an undo step.
fn draw_grammar_seed(
    ui: &mut egui::Ui,
    item: usize,
    seed: &mut Option<u64>,
    own: &[u64],
    dirty: &mut bool,
) {
    let weak = crate::ui::theme::current(ui.ctx()).text_weak;
    ui.horizontal(|ui| {
        let mut on = seed.is_some();
        // A seed an item with no grammar carries can still be switched off.
        let usable = !own.is_empty() || on;
        let toggle = ui
            .add_enabled(usable, egui::Checkbox::new(&mut on, "Grammar seed"))
            .on_hover_text(
                "Draw every shape grammar in this item with this seed instead \
                 of its own, so the same item placed many times gives each \
                 copy its own variety. Off, each grammar draws with its own \
                 seed. Only single placements have one.",
            )
            .on_disabled_hover_text(NO_GRAMMAR);
        if toggle.changed() {
            *seed = on.then(|| own.first().copied().unwrap_or_default());
            *dirty = true;
        }
        match seed {
            Some(value) => {
                if grammar_seed_number(ui, item, value) {
                    *dirty = true;
                }
            }
            None => {
                ui.label(
                    egui::RichText::new(grammar_seed_off(own))
                        .small()
                        .color(weak),
                );
            }
        }
    });
    if seed.is_some() && own.is_empty() {
        ui.label(egui::RichText::new(NO_GRAMMAR).small().color(weak));
    }
}

/// The Grammar seed's number (#1505): a whole `u64` typed into a text
/// field, written when the field lets go of the keyboard - the field of the
/// placement numbered `item`. Whether it wrote `value`.
fn grammar_seed_number(ui: &mut egui::Ui, item: usize, value: &mut u64) -> bool {
    super::widgets::u64_text_field(
        ui,
        ("grammar_seed", item),
        value,
        "The seed every shape grammar in this item derives with. Type a whole \
         number and press Enter to apply it.",
    )
}

/// What the Grammar seed control says while it is off, for an item whose
/// grammars' own seeds are `own` (#1505): the seed they draw with, or, where
/// they differ, how many of them switching it on - which starts from the
/// first one's - redraws.
fn grammar_seed_off(own: &[u64]) -> String {
    let [first, rest @ ..] = own else {
        return NO_GRAMMAR.to_string();
    };
    match rest.iter().filter(|seed| *seed != first).count() {
        0 => format!("off: the item's own, {first}"),
        redrawn => format!(
            "off: each of its {} grammars its own; on redraws {redrawn} of them",
            own.len()
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_placement_detail(
    ui: &mut egui::Ui,
    // The placement's index, which names its seed fields (#1513).
    item: usize,
    placement: &mut Placement,
    all_names: &[String],
    eligible_names: &[String],
    heightmap: Option<&crate::terrain::FinishedHeightMap>,
    // The room's terrain water layers (`pds::room::water::terrain_layers`),
    // whose water the compile walks a seeded anchor against: its sea and its
    // lakes, or in a geodata region Berlin's own bodies, found from them only
    // when a toggle needs them (#1727), a lake being a flood of the ground.
    water_layers: &[bevy::prelude::Transform],
    // The seeds the placed item's shape grammars derive with on their own
    // (`own_grammar_seeds`), for the Grammar seed control (#1505).
    own_seeds: &[u64],
    // An instance set's picked copy and the room a detached one has (#1644).
    copies: super::instances::CopyContext<'_>,
    dirty: &mut bool,
) -> Option<super::instances::CopyAction> {
    match placement {
        Placement::Absolute {
            generator_ref,
            transform,
            snap_to_terrain,
            avoid_water,
            avoid_water_clearance,
            seed,
            params,
            size,
        } => {
            generator_combo(ui, "Item", generator_ref, all_names, dirty);
            draw_grammar_seed(ui, item, seed, own_seeds, dirty);
            // An item's grammar values (#1643): shown where it has a shape
            // grammar to read them, or holds some already.
            if !own_seeds.is_empty() || !params.is_empty() {
                egui::CollapsingHeader::new(format!("Grammar values ({})", params.0.len()))
                    .id_salt(("placement_params", item))
                    .default_open(false)
                    .show(ui, |ui| {
                        if super::instances::draw_grammar_params(ui, params) {
                            *dirty = true;
                        }
                    });
            }
            if snap_toggle(
                ui,
                snap_to_terrain,
                heightmap,
                "Snapped: the anchor sits ON the terrain, and Y is an \
                 offset from that surface (drag the gizmo vertically or \
                 edit Y to float/sink it). Turning snap ON drops the \
                 object onto the surface; turning it OFF keeps it where \
                 it is (Y becomes absolute).",
            ) {
                // Compile semantics for Absolute: snapped world Y =
                // terrain(x, z) + authored Y; unsnapped world Y =
                // authored Y.
                if *snap_to_terrain {
                    // ON: drop onto the surface - zero the offset (#701).
                    transform.translation.0[1] = 0.0;
                } else if let Some(hm) = heightmap {
                    // OFF: stay in place (#700). Unsnapped, the compile
                    // draws the record verbatim, so write back the anchor
                    // it drew while snapped - read through the shared
                    // resolver, so the object does not move when the flag
                    // flips. That bakes the ground under it into the now-
                    // absolute Y (a seeded structure's is its footprint's
                    // high point, #1008/#1011), and it keeps the x/z too:
                    // a seeded placement is walked off water and steep
                    // ground only while snapped, so leaving the record's
                    // spot jumped it back there - 6 m on seed 253's kiosk
                    // (#1399). `avoid_water` is untouched by this toggle,
                    // so the walk reads exactly as it did while snapped.
                    let water =
                        crate::water::bodies::RoomWater::from_layers(water_layers, heightmap);
                    transform.translation = Fp3(crate::world_builder::snapped_absolute_anchor(
                        &crate::world_builder::AnchorGround::new(hm, &water),
                        generator_ref,
                        transform,
                        *avoid_water,
                        avoid_water_clearance.0 * size.0,
                    )
                    .to_array());
                }
                *dirty = true;
            }
            if ui
                .checkbox(avoid_water, "Avoid Water")
                .on_hover_text(
                    "When snapped, slide the anchor along its bearing to the \
                     nearest ground above the world's water line.",
                )
                .changed()
            {
                *dirty = true;
            }
            if *avoid_water {
                ui.horizontal(|ui| {
                    ui.label("Clearance (m)");
                    if ui
                        .add(crate::ui::num::drag(&mut avoid_water_clearance.0).range(0.0..=100.0))
                        .on_hover_text(
                            "Dry-land radius the walk must clear - roughly the \
                             structure's footprint radius. 0 checks the centre only.",
                        )
                        .changed()
                    {
                        *dirty = true;
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.label("Size");
                if ui
                    .add(
                        crate::ui::num::drag(&mut size.0)
                            .speed(0.01)
                            .range(crate::pds::PlacementSize::RANGE),
                    )
                    .on_hover_text(
                        "How big this one is drawn: 1 is the item's own size, 2 twice as big. \
                         The item's other placements keep theirs.",
                    )
                    .changed()
                {
                    *dirty = true;
                }
            });
            draw_place_and_turn(ui, transform, dirty);
        }
        Placement::Scatter {
            generator_ref,
            bounds,
            count,
            local_seed,
            biome_filter,
            snap_to_terrain,
            random_yaw,
            avoid_urban,
            float_on_water,
            naturalness,
        } => {
            generator_combo(ui, "Item", generator_ref, eligible_names, dirty);
            if ui.checkbox(snap_to_terrain, "Snap to Terrain").changed() {
                *dirty = true;
            }
            if ui.checkbox(random_yaw, "Random Yaw").changed() {
                *dirty = true;
            }
            if ui
                .checkbox(avoid_urban, "Avoid urban district")
                .on_hover_text(
                    "Skip scatter points inside the road network's district \
                     (keeps wild scatter out of the built-up area).",
                )
                .changed()
            {
                *dirty = true;
            }
            if ui
                .checkbox(float_on_water, "Float on water")
                .on_hover_text(
                    "Spawn instances at the water surface instead of on the \
                     terrain under it - floating cover like lily pads. \
                     Instances on dry ground keep their terrain height.",
                )
                .changed()
            {
                *dirty = true;
            }
            drag_u32(ui, "Count", count, 0, 100_000, dirty);
            u64_row(ui, "Seed", item, local_seed, dirty);
            draw_scatter_bounds(ui, bounds, dirty);
            draw_biome_filter(ui, biome_filter, dirty);
            draw_naturalness(ui, naturalness, dirty);
        }
        Placement::Grid {
            generator_ref,
            transform,
            counts,
            gaps,
            snap_to_terrain,
            random_yaw,
        } => {
            generator_combo(ui, "Item", generator_ref, eligible_names, dirty);
            if snap_toggle(
                ui,
                snap_to_terrain,
                heightmap,
                "Snapped: the grid anchor sits at the terrain height under \
                 it (its Y is ignored). Toggling writes that height into Y \
                 so the grid stays where it is.",
            ) {
                // Compile semantics for Grid REPLACE the anchor Y with the
                // terrain height while snapped, so the stay-in-place rebase
                // is the same in both directions: store the ground height
                // (#700). Turning snap OFF then keeps the grid exactly
                // where it rendered; turning it ON makes the record agree
                // with what the compiler will do anyway.
                if let Some(hm) = heightmap {
                    transform.translation.0[1] =
                        hm.world_height_at(transform.translation.0[0], transform.translation.0[2]);
                }
                *dirty = true;
            }
            if ui.checkbox(random_yaw, "Random Yaw").changed() {
                *dirty = true;
            }

            ui.label("Grid Counts (X, Y, Z)");
            ui.horizontal(|ui| {
                if ui
                    .add(crate::ui::num::drag(&mut counts[0]).speed(1).range(1..=100))
                    .changed()
                {
                    *dirty = true;
                }
                if ui
                    .add(crate::ui::num::drag(&mut counts[1]).speed(1).range(1..=100))
                    .changed()
                {
                    *dirty = true;
                }
                if ui
                    .add(crate::ui::num::drag(&mut counts[2]).speed(1).range(1..=100))
                    .changed()
                {
                    *dirty = true;
                }
            });

            ui.label("Grid Gaps (X, Y, Z)");
            ui.horizontal(|ui| {
                if ui
                    .add(
                        crate::ui::num::drag(&mut gaps.0[0])
                            .speed(0.1)
                            .range(0.01..=100.0),
                    )
                    .changed()
                {
                    *dirty = true;
                }
                if ui
                    .add(
                        crate::ui::num::drag(&mut gaps.0[1])
                            .speed(0.1)
                            .range(0.01..=100.0),
                    )
                    .changed()
                {
                    *dirty = true;
                }
                if ui
                    .add(
                        crate::ui::num::drag(&mut gaps.0[2])
                            .speed(0.1)
                            .range(0.01..=100.0),
                    )
                    .changed()
                {
                    *dirty = true;
                }
            });

            draw_transform_no_scale(ui, transform, dirty);
        }
        Placement::Instances {
            generator_ref,
            transform,
            snap_to_terrain,
            solid,
            variants,
            copies: set_copies,
            line: _,
        } => {
            generator_combo(ui, "Item", generator_ref, eligible_names, dirty);
            if snap_toggle(
                ui,
                snap_to_terrain,
                heightmap,
                "Snapped: each copy stands on the ground under it, raised by its \
                 own Y, and the anchor on the ground under it. Off, each copy \
                 stands at its Y above the anchor. Toggling keeps every copy \
                 where it is.",
            ) {
                // #700's rule, as a grid keeps it: nothing moves when the
                // flag flips.
                if let Some(hm) = heightmap {
                    super::instances::keep_copies_standing(
                        transform,
                        set_copies,
                        *snap_to_terrain,
                        &|x, z| hm.world_height_at(x, z),
                    );
                }
                *dirty = true;
            }
            draw_transform_no_scale(ui, transform, dirty);
            return super::instances::draw_instance_set(
                ui,
                item,
                super::instances::SetFields {
                    solid,
                    variants,
                    copies: set_copies,
                },
                own_seeds,
                copies,
                dirty,
            );
        }
        Placement::Unknown => {
            ui.colored_label(
                crate::ui::theme::current(ui.ctx()).status.warn,
                "Unknown placement type - editable only via Raw JSON.",
            );
        }
    }
    None
}

/// The "Snap to Terrain" checkbox, refused with a reason while there is no
/// heightmap to snap against (#1238 f60).
///
/// Both snap rebases depend on `FinishedHeightMap`, and the resource is
/// REMOVED for the whole duration of a terrain regeneration - i.e. exactly
/// after any terrain edit, which is the most likely moment to be
/// re-seating placements. Without it, un-snapping an `Absolute` left the
/// authored offset (usually 0) as an absolute world Y and the object
/// dropped to sea level, while `Grid` left its anchor Y stale in the other
/// direction; `*dirty` fired either way, so the wrong pose was committed
/// and broadcast. The checkbox's own hover text promised the opposite -
/// "turning it OFF keeps it where it is".
///
/// Returns true on the frame the value changed, so the callers keep their
/// existing `if … { rebase }` shape.
fn snap_toggle(
    ui: &mut egui::Ui,
    snap_to_terrain: &mut bool,
    heightmap: Option<&crate::terrain::FinishedHeightMap>,
    hover: &str,
) -> bool {
    let mut value = *snap_to_terrain;
    let response = ui
        .add_enabled(
            heightmap.is_some(),
            egui::Checkbox::new(&mut value, "Snap to Terrain"),
        )
        .on_hover_text(hover)
        .on_disabled_hover_text(
            "Waiting for the terrain rebuild - snapping needs a heightmap, and \
             toggling without one would move this object.",
        );
    if response.changed() {
        *snap_to_terrain = value;
        return true;
    }
    false
}

fn draw_scatter_bounds(ui: &mut egui::Ui, bounds: &mut ScatterBounds, dirty: &mut bool) {
    ui.label("Bounds");
    let is_circle = matches!(bounds, ScatterBounds::Circle { .. });
    let mut circle = is_circle;
    // A shape change is not a move (#1238 f64). Both arms used to build
    // the new bounds with a hard-coded `center: [0, 0]`, so squaring off a
    // scatter placed 400 m from spawn teleported the whole stand to the
    // world origin - and the coordinates it had were gone from the UI, so
    // recovery meant noticing and undoing. Radius↔extents carries too: a
    // circle's radius becomes the rect's half-extents and back, so the
    // patch keeps roughly the ground it covered.
    let (center, span) = match bounds {
        ScatterBounds::Circle { center, radius } => (*center, Fp2([radius.0, radius.0])),
        ScatterBounds::Rect {
            center, extents, ..
        } => (*center, *extents),
    };
    if ui.radio_value(&mut circle, true, "Circle").clicked() && !is_circle {
        *bounds = ScatterBounds::Circle {
            center,
            radius: Fp(((span.0[0] + span.0[1]) * 0.5).clamp(1.0, 1024.0)),
        };
        *dirty = true;
    }
    if ui.radio_value(&mut circle, false, "Rect").clicked() && is_circle {
        *bounds = ScatterBounds::Rect {
            center,
            extents: span,
            rotation: Fp(0.0),
        };
        *dirty = true;
    }
    match bounds {
        ScatterBounds::Circle { center, radius } => {
            scatter_center_row(ui, center, dirty);
            fp_slider(ui, "Radius", radius, 1.0, 1024.0, dirty);
        }
        ScatterBounds::Rect {
            center,
            extents,
            rotation,
        } => {
            scatter_center_row(ui, center, dirty);
            let mut e = extents.0;
            ui.horizontal(|ui| {
                ui.label("Extents");
                for v in e.iter_mut() {
                    if ui
                        .add(crate::ui::num::drag(v).speed(1.0).range(0.0..=4096.0))
                        .changed()
                    {
                        *dirty = true;
                    }
                }
            });
            *extents = Fp2(e);

            let mut deg = rotation.0.to_degrees();
            if ui
                .add(crate::ui::num::slider(&mut deg, -180.0..=180.0).text("Rotation (deg)"))
                .changed()
            {
                rotation.0 = deg.to_radians();
                *dirty = true;
            }
        }
    }
}

/// Numeric X/Z entry for a scatter bounds centre (#825) - precise
/// placement no longer needs the gizmo, which stays available as the
/// coarse channel.
fn scatter_center_row(ui: &mut egui::Ui, center: &mut Fp2, dirty: &mut bool) {
    ui.horizontal(|ui| {
        ui.label("Centre X / Z");
        for v in center.0.iter_mut() {
            if ui
                .add(crate::ui::num::drag(v).speed(1.0))
                .on_hover_text("Type exact coordinates - or drag the gizmo in the scene")
                .changed()
            {
                *dirty = true;
            }
        }
    });
}

fn draw_biome_filter(ui: &mut egui::Ui, filter: &mut BiomeFilter, dirty: &mut bool) {
    ui.label("Biome filter (allowed layers - none checked = any)");
    let labels = ["Grass", "Dirt", "Rock", "Snow"];
    ui.horizontal(|ui| {
        for (i, label) in labels.iter().enumerate() {
            let id = i as u8;
            let mut on = filter.biomes.contains(&id);
            if ui.checkbox(&mut on, *label).changed() {
                if on {
                    if !filter.biomes.contains(&id) {
                        filter.biomes.push(id);
                        filter.biomes.sort();
                    }
                } else {
                    filter.biomes.retain(|b| *b != id);
                }
                *dirty = true;
            }
        }
    });

    ui.horizontal(|ui| {
        ui.label("Water:");
        let options = [
            (WaterRelation::Both, "Both"),
            (WaterRelation::Above, "Above"),
            (WaterRelation::Below, "Below"),
        ];
        for (value, label) in options {
            if ui.radio_value(&mut filter.water, value, label).changed() {
                *dirty = true;
            }
        }
    });
}

/// Placement-naturalness section (#912) - the dials that turn a uniform
/// sprinkle into something that reads as grown.
///
/// Every one of these is safe to drag mid-session: none of them consumes a
/// draw from the placement RNG, so moving a slider re-poses the instances
/// without relocating them, and the slope cutoff only ever removes
/// instances rather than reshuffling the stand. That is the reason the
/// hover texts can promise what they promise.
fn draw_naturalness(ui: &mut egui::Ui, n: &mut ScatterNaturalness, dirty: &mut bool) {
    ui.separator();
    ui.label("Naturalness");

    // `fp_slider` hands back no response, so these spell the slider out to
    // hang a hover text off it - the knobs are not self-explanatory from
    // their labels alone.
    let mut slider = |label: &str, value: &mut Fp, hi: f32, hint: &str| {
        let mut v = value.0;
        if ui
            .add(crate::ui::num::slider(&mut v, 0.0..=hi).text(label))
            .on_hover_text(hint)
            .changed()
        {
            *value = Fp(v);
            *dirty = true;
        }
    };
    slider(
        "Clumping",
        &mut n.clumping,
        0.95,
        "Pulls instances toward seeded cluster centres, so the stand grows \
         in patches with clearings between them. 0 is a flat sprinkle.",
    );
    slider(
        "Edge falloff",
        &mut n.edge_falloff,
        4.0,
        "Thins the stand toward its boundary instead of ending in a mown \
         circular edge. Higher values concentrate on the middle.",
    );
    slider(
        "Scale jitter",
        &mut n.scale_jitter,
        0.6,
        "Per-instance uniform scale spread, as a half-width in log space: \
         0.18 gives roughly 0.84×–1.20×. The mesh stays shared.",
    );
    slider(
        "Tilt jitter (rad)",
        &mut n.tilt_jitter,
        0.6,
        "Per-instance lean off vertical, in a random direction. 0.12 ≈ 7°, \
         about right for ground cover; trees want far less.",
    );
    slider(
        "Tilt with the ground",
        &mut n.ground_tilt,
        1.0,
        "How far each instance leans with the slope under it: 0 stands it \
         upright, as trees and reeds grow; 1 lays it on the ground, as moss \
         and rocks lie; between leans part way, as grass does. An instance \
         floating on water stays level.",
    );

    // A count, not a share: 1 and the record's 0 are one plant.
    let mut individuals = n.individuals.max(1);
    if ui
        .add(
            crate::ui::num::slider(&mut individuals, 1..=crate::pds::MAX_SCATTER_INDIVIDUALS)
                .text("Individuals"),
        )
        .on_hover_text(
            "How many individuals of its plant the stand mixes, so that a \
             wood is not one tree over and over. Each is the plant grown from \
             the next seed. Something that is not an L-system stays as it is.",
        )
        .changed()
    {
        n.individuals = if individuals > 1 { individuals } else { 0 };
        *dirty = true;
    }

    // Microbiome bands (#913). Each is a two-ended range, so they get a
    // checkbox plus a pair of drags rather than a slider.
    let mut band = |label: &str,
                    hint: &str,
                    value: &mut Option<Fp2>,
                    default: [f32; 2],
                    range: std::ops::RangeInclusive<f32>| {
        let mut on = value.is_some();
        if ui.checkbox(&mut on, label).on_hover_text(hint).changed() {
            *value = on.then_some(Fp2(default));
            *dirty = true;
        }
        if let Some(Fp2([lo, hi])) = value {
            ui.horizontal(|ui| {
                ui.label("    min / max");
                for v in [lo, hi] {
                    if ui
                        .add(crate::ui::num::drag(v).speed(0.5).range(range.clone()))
                        .changed()
                    {
                        *dirty = true;
                    }
                }
            });
        }
    };
    band(
        "Limit by height above water",
        "Reject samples outside this band above the world's water line - the \
         moisture proxy. [0, 4] is a riparian shoreline band. Needs a Water \
         item; without one the scatter places nothing.",
        &mut n.above_water_band,
        [0.0, 6.0],
        -100.0..=1000.0,
    );
    band(
        "Limit by altitude",
        "Reject samples outside this world-Y band - a treeline, or an alpine \
         floor. Absolute metres, so it depends on the terrain's height scale.",
        &mut n.altitude_band,
        [0.0, 100.0],
        -1000.0..=1000.0,
    );

    let mut limited = n.max_slope_deg.is_some();
    if ui
        .checkbox(&mut limited, "Limit by slope")
        .on_hover_text(
            "Reject samples on ground steeper than the limit. Needs a \
             heightmap - a scatter with this on places nothing without one.",
        )
        .changed()
    {
        // 30° is where a canopy tree stops being plausible, which is the
        // most common reason to reach for this.
        n.max_slope_deg = limited.then_some(Fp(30.0));
        *dirty = true;
    }
    if let Some(deg) = &mut n.max_slope_deg {
        fp_slider(ui, "Max slope (°)", deg, 0.0, 90.0, dirty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;

    const POSE: PlayerPose = PlayerPose {
        x: 120.5,
        y: 8.0,
        z: -44.25,
        yaw_deg: 90.0,
        inside: false,
    };

    #[test]
    fn anchor_is_the_player_position_or_origin() {
        assert_eq!(anchor_xz(Some(POSE)), [120.5, -44.25]);
        assert_eq!(anchor_xz(None), [0.0, 0.0]);
    }

    #[test]
    fn new_absolute_lands_snapped_at_the_players_feet() {
        let p = new_absolute_placement("tree".into(), anchor_xz(Some(POSE)));
        match p {
            Placement::Absolute {
                generator_ref,
                transform,
                snap_to_terrain,
                ..
            } => {
                assert_eq!(generator_ref, "tree");
                // Snapped semantics: Y is a surface offset, so 0 puts the
                // anchor exactly ON the ground at the player's X/Z.
                assert_eq!(transform.translation.0, [120.5, 0.0, -44.25]);
                assert!(snap_to_terrain);
            }
            other => panic!("expected Absolute, got {other:?}"),
        }
    }

    #[test]
    fn new_scatter_centres_its_bounds_on_the_player() {
        let p = new_scatter_placement("tree".into(), anchor_xz(Some(POSE)));
        match p {
            Placement::Scatter { bounds, .. } => match bounds {
                ScatterBounds::Circle { center, .. } | ScatterBounds::Rect { center, .. } => {
                    assert_eq!(center.0, [120.5, -44.25]);
                }
            },
            other => panic!("expected Scatter, got {other:?}"),
        }
    }

    /// #1765, the owner's choice: a scatter made in the editor starts with
    /// its instances tilted all the way with the ground, and every other
    /// naturalness knob off - a fresh scatter's sprinkle stays flat.
    #[test]
    fn new_scatter_lies_on_the_ground_and_jitters_nothing() {
        let p = new_scatter_placement("tree".into(), anchor_xz(Some(POSE)));
        let Placement::Scatter { naturalness, .. } = p else {
            panic!("expected Scatter, got {p:?}");
        };
        assert_eq!(
            naturalness,
            ScatterNaturalness {
                ground_tilt: Fp(1.0),
                ..ScatterNaturalness::default()
            }
        );
    }

    /// #1643, #1390's rule: drawing a set's editor and an absolute
    /// placement's grammar values, every section open, with no input at
    /// all, changes nothing - a copy's whole centimetres and tenths shown
    /// as metres and degrees are not rounded back on sight.
    #[test]
    fn drawing_a_sets_editor_changes_nothing() {
        use crate::pds::{GrammarParams, InstanceCopy, InstanceSolid, InstanceVariant};
        let values = GrammarParams(std::collections::BTreeMap::from([
            ("Storeys".to_string(), Fp(5.0)),
            ("Lean".to_string(), Fp(0.123_4)),
        ]));
        let mut placements = vec![
            Placement::Instances {
                generator_ref: "tree".into(),
                transform: TransformData {
                    translation: Fp3([3.25, 1.0, -7.5]),
                    ..TransformData::default()
                },
                snap_to_terrain: true,
                solid: InstanceSolid::Other("hull".into()),
                variants: vec![
                    InstanceVariant::default(),
                    InstanceVariant {
                        seed: Some(u64::MAX),
                        params: values.clone(),
                    },
                ],
                copies: vec![
                    InstanceCopy {
                        x_cm: -123_457,
                        z_cm: 99_999,
                        yaw_ddeg: 3_599,
                        variant: 1,
                        scale_pm: 1_234,
                        y_cm: -35,
                    },
                    InstanceCopy::at(0.01, -0.01, 0.1),
                ],
                line: None,
            },
            Placement::Absolute {
                generator_ref: "tree".into(),
                transform: TransformData::default(),
                snap_to_terrain: true,
                avoid_water: false,
                avoid_water_clearance: Fp(0.0),
                seed: Some(3),
                params: values,
                size: Default::default(),
            },
        ];
        let before = serde_json::to_string(&placements).expect("serialises");
        let names = vec!["tree".to_string()];
        let ctx = egui::Context::default();
        ctx.memory_mut(|m| m.set_everything_is_visible(true));
        let mut dirty = false;
        for _ in 0..3 {
            let _ = ctx.run_headless(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(900.0, 900.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    for (item, placement) in placements.iter_mut().enumerate() {
                        ui.push_id(item, |ui| {
                            // The set with a copy picked (#1644), so its
                            // picked copy's section is drawn too.
                            let copies = super::super::instances::CopyContext {
                                picked: Some(0),
                                ..Default::default()
                            };
                            let asked = draw_placement_detail(
                                ui,
                                item,
                                placement,
                                &names,
                                &names,
                                None,
                                &[],
                                &[5],
                                copies,
                                &mut dirty,
                            );
                            assert_eq!(asked, None, "nothing was asked");
                        });
                    }
                },
            );
        }
        assert!(!dirty, "nothing was edited");
        assert_eq!(
            serde_json::to_string(&placements).expect("serialises"),
            before
        );
    }

    /// #1644: deleting a copy keeps the pick on the copy it named - one
    /// after the deleted moves up a place - and deleting the picked one
    /// unpicks it.
    #[test]
    fn deleting_a_copy_keeps_the_pick_on_its_copy() {
        use crate::pds::{InstanceCopy, InstanceSolid};
        let mut record = RoomRecord {
            placements: vec![Placement::Instances {
                generator_ref: "tree".into(),
                transform: TransformData::default(),
                snap_to_terrain: true,
                solid: InstanceSolid::Shell,
                variants: Vec::new(),
                copies: (0..4)
                    .map(|i| InstanceCopy::at(i as f32, 0.0, 0.0))
                    .collect(),
                line: None,
            }],
            ..crate::worlds::build_room_for_did("")
        };
        let mut selected = Some(0);
        let mut picked = Some((0, 2));
        let mut labels = crate::ui::undo::PendingUndoLabels::default();
        let mut dirty = false;
        let mut delete = |record: &mut RoomRecord, picked: &mut Option<(usize, usize)>, copy| {
            apply_copy_action(
                record,
                0,
                super::super::instances::CopyAction::Delete(copy),
                &mut selected,
                picked,
                &mut labels.slot(crate::ui::shortcuts::EditorKind::World),
                &mut dirty,
            );
        };
        delete(&mut record, &mut picked, 0);
        assert_eq!(picked, Some((0, 1)), "the same copy, a place up");
        delete(&mut record, &mut picked, 1);
        assert_eq!(picked, None, "the picked copy deleted");
        assert!(dirty);
        let Placement::Instances { copies, .. } = &record.placements[0] else {
            panic!("a set");
        };
        assert_eq!(copies.len(), 2);
    }

    #[test]
    fn new_grid_anchors_at_the_player() {
        let p = new_grid_placement("tree".into(), anchor_xz(Some(POSE)));
        match p {
            Placement::Grid {
                transform,
                snap_to_terrain,
                ..
            } => {
                assert_eq!(transform.translation.0, [120.5, 0.0, -44.25]);
                assert!(snap_to_terrain);
            }
            other => panic!("expected Grid, got {other:?}"),
        }
    }

    /// #1238 f64. Sequence: place a scatter around a clearing 400 m from
    /// spawn, then switch its bounds from Circle to Rect to square it off -
    /// the whole stand teleports to the world origin, and the
    /// coordinates it had are gone from the UI. Both arms built the new
    /// bounds with a hard-coded `center: [0, 0]`, three lines from
    /// `new_scatter_placement`, which uses the very same centre-binding
    /// pattern to preserve one.
    ///
    /// Exercises the pure half of the swap - the same expression the radio
    /// arms read - rather than driving egui radio buttons.
    #[test]
    fn a_bounds_shape_change_keeps_the_patch_where_it_is() {
        fn carry(bounds: &ScatterBounds) -> (Fp2, Fp2) {
            match bounds {
                ScatterBounds::Circle { center, radius } => (*center, Fp2([radius.0, radius.0])),
                ScatterBounds::Rect {
                    center, extents, ..
                } => (*center, *extents),
            }
        }
        let circle = ScatterBounds::Circle {
            center: Fp2([-400.0, 120.0]),
            radius: Fp(30.0),
        };
        let (center, span) = carry(&circle);
        assert_eq!(center.0, [-400.0, 120.0], "a shape change is not a move");
        assert_eq!(span.0, [30.0, 30.0], "and the patch keeps its ground");

        let rect = ScatterBounds::Rect {
            center: Fp2([12.0, -8.0]),
            extents: Fp2([50.0, 10.0]),
            rotation: Fp(30.0),
        };
        let (center, span) = carry(&rect);
        assert_eq!(center.0, [12.0, -8.0]);
        let radius = ((span.0[0] + span.0[1]) * 0.5).clamp(1.0, 1024.0);
        assert!((radius - 30.0).abs() < 1e-6, "{radius}");
    }

    fn abs(target: &str) -> Placement {
        new_absolute_placement(target.to_string(), [0.0, 0.0])
    }

    /// #1244 f414. Sequence: a seeded settlement hands the owner several
    /// hundred machine-authored placements on arrival, interleaved with
    /// their own, in raw record order with no filter, no sort and no
    /// grouping - and the only control that looked like a filter
    /// (`draw_biome_filter`) edits a RECORD field on the selected scatter.
    /// The filter runs over the row's own label, which already embeds the
    /// generator name, so "where are this asset's placements" is answered
    /// for free.
    #[test]
    fn the_list_can_be_filtered_and_reordered_without_touching_the_record() {
        use crate::ui::room::PlacementSort;
        let placements = vec![
            abs("oak_17"),
            new_scatter_placement("birch".into(), [0.0, 0.0]),
            abs("oak_2"),
            new_grid_placement("aspen".into(), [0.0, 0.0]),
        ];
        // Unfiltered, unsorted: every row, in record order.
        assert_eq!(
            visible_rows(&placements, "", PlacementSort::Order),
            vec![0, 1, 2, 3]
        );
        // Substring, case-insensitively, over the row label.
        assert_eq!(
            visible_rows(&placements, "OAK", PlacementSort::Order),
            vec![0, 2]
        );
        assert!(visible_rows(&placements, "nothing", PlacementSort::Order).is_empty());
        // Grouped by target - the question the finding leads with.
        assert_eq!(
            visible_rows(&placements, "", PlacementSort::Generator),
            vec![3, 1, 0, 2]
        );
        // …and by kind: Absolute, Scatter, Grid.
        assert_eq!(
            visible_rows(&placements, "", PlacementSort::Kind),
            vec![0, 2, 1, 3]
        );
        // The rows are INDICES into the untouched record: the index is the
        // placement's identity to the gizmo, the visualiser and the
        // delete path, so display order and storage order stay separate.
        assert_eq!(placements.len(), 4);
    }

    /// A long list costs what it SHOWS, not what it holds (#1270 f420).
    ///
    /// The body was a plain `ScrollArea::vertical().show(..)` whose closure
    /// walked the entire `rows` vector. Each iteration built a fresh
    /// `String` through `placement_label`, then laid out a `ui.horizontal`
    /// holding a `selectable_label` and a `remove_button` - two widgets,
    /// each allocating an egui id and a text galley. At `MAX_PLACEMENTS` =
    /// 1024 that is 1024 string formats and ~2048 galleys per frame to
    /// display roughly twenty rows.
    ///
    /// The pairing is the count against the list length. `show_rows` asks
    /// for a bounded window; the shape being replaced asked for all 1024
    /// on the same viewport, so this assertion separates them by two
    /// orders of magnitude. The lower bound matters as much as the upper:
    /// a virtualisation bug that draws NOTHING would satisfy "fewer than
    /// 1024" forever.
    #[test]
    fn a_long_placement_list_draws_only_what_fits() {
        let mut record = crate::worlds::build_room_for_did("did:plc:rows");
        record.generators.clear();
        record
            .generators
            .insert(String::from("oak"), crate::pds::Generator::default_cuboid());
        record.placements = (0..crate::pds::sanitize::limits::MAX_PLACEMENTS)
            .map(|i| Placement::Absolute {
                generator_ref: String::from("oak"),
                transform: crate::pds::TransformData {
                    translation: [i as f32, 0.0, 0.0].into(),
                    ..Default::default()
                },
                snap_to_terrain: false,
                avoid_water: false,
                avoid_water_clearance: 0.0.into(),
                seed: None,
                params: Default::default(),
                size: Default::default(),
            })
            .collect();
        let total = record.placements.len();
        assert_eq!(total, 1024, "the fixture is the record's own cap");

        // A viewport the height of a tall editor window, which is the
        // most rows anybody can be looking at.
        const VIEWPORT_HEIGHT: f32 = 600.0;
        let ctx = egui::Context::default();
        ROWS_DRAWN.with(|n| n.set(0));
        let mut selected: Option<usize> = None;
        let mut dirty = false;
        let mut labels = crate::ui::undo::PendingUndoLabels::default();
        let mut filter = String::new();
        let mut sort = crate::ui::room::PlacementSort::Order;
        let mut extra: Vec<usize> = Vec::new();
        let mut bulk = crate::ui::confirm::ConfirmState::default();
        let _ = ctx.run_headless(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, VIEWPORT_HEIGHT),
                )),
                ..Default::default()
            },
            |ui| {
                draw_placements_tab(
                    ui,
                    &mut record,
                    &mut selected,
                    None,
                    None,
                    &mut dirty,
                    &mut labels.slot(crate::ui::shortcuts::EditorKind::World),
                    PlacementList {
                        filter: &mut filter,
                        sort: &mut sort,
                        extra: &mut extra,
                        bulk_delete: &mut bulk,
                        picked_copy: &mut None,
                        grammar_diag: None,
                    },
                );
            },
        );

        let drawn = ROWS_DRAWN.with(|n| n.get());
        // A row is at least `interact_size.y` tall (egui's default is 18
        // pt), so a 600 pt viewport cannot honestly need more than this
        // many even before the header and the filter row take their cut.
        let ceiling = (VIEWPORT_HEIGHT / 18.0).ceil() as usize + 4;
        assert!(
            drawn > 0,
            "nothing was drawn at all - a list that shows no rows passes every \
             'fewer than 1024' assertion and is a worse bug than the one being fixed"
        );
        assert!(
            drawn <= ceiling,
            "the list drew {drawn} of {total} rows into a {VIEWPORT_HEIGHT} pt \
             viewport; at most {ceiling} can be visible. The shape this replaced \
             drew all {total}."
        );
    }

    /// #1244 f415. Sequence: select forty placements and delete them. The
    /// selection was a single `Option<usize>` and every removal was one
    /// red "−" per row, so a 200-row cleanup was 200 clicks. The ANCHOR
    /// never moves while a range is extended - otherwise a 40-row
    /// shift-click would re-target the gizmo forty times.
    #[test]
    fn shift_and_ctrl_click_build_a_selection_without_moving_the_anchor() {
        let rows = vec![0, 1, 2, 3, 4];
        // A plain click replaces everything.
        let (anchor, extra) = click_selection(&rows, 2, Some(0), false, false, &[1]);
        assert_eq!(anchor, Some(2));
        assert!(extra.is_empty());

        // Shift extends from the anchor, in DISPLAY order, and the anchor
        // stays where it was.
        let (anchor, mut extra) = click_selection(&rows, 4, Some(1), true, false, &[]);
        assert_eq!(anchor, Some(1));
        extra.sort_unstable();
        assert_eq!(extra, vec![2, 3, 4]);

        // …including backwards.
        let (anchor, mut extra) = click_selection(&rows, 0, Some(3), true, false, &[]);
        assert_eq!(anchor, Some(3));
        extra.sort_unstable();
        assert_eq!(extra, vec![0, 1, 2]);

        // Ctrl adds one row, and Ctrl again on the same row removes it.
        let (anchor, extra) = click_selection(&rows, 4, Some(1), false, true, &[]);
        assert_eq!(anchor, Some(4));
        assert_eq!(extra, vec![1]);
        let (anchor, extra) = click_selection(&rows, 1, Some(4), false, true, &[1]);
        assert_eq!(anchor, Some(4));
        assert!(
            extra.is_empty(),
            "ctrl-clicking a selected row deselects it"
        );
    }

    /// The shift-range follows the DISPLAY order, not the record order -
    /// or a filtered or re-sorted list would select rows the user cannot
    /// see (#1244 f414 + f415 meeting).
    #[test]
    fn a_range_over_a_reordered_list_selects_only_visible_rows() {
        let rows = vec![7, 2, 9];
        let (anchor, mut extra) = click_selection(&rows, 9, Some(7), true, false, &[]);
        assert_eq!(anchor, Some(7));
        extra.sort_unstable();
        assert_eq!(extra, vec![2, 9], "the hidden rows between them stay out");
    }

    /// #1244 f415. Removing several rows at once must not let an earlier
    /// removal shift a later index - the classic way a bulk delete takes
    /// the wrong things with it.
    #[test]
    fn a_bulk_delete_removes_exactly_the_chosen_rows() {
        let mut placements = vec![abs("a"), abs("b"), abs("c"), abs("d"), abs("e")];
        remove_placements(&mut placements, vec![1, 3, 3]);
        let names: Vec<&str> = placements.iter().map(placement_target).collect();
        assert_eq!(names, vec!["a", "c", "e"]);
        // An out-of-range index is ignored rather than panicking.
        remove_placements(&mut placements, vec![99]);
        assert_eq!(placements.len(), 3);
    }

    /// #1244 f415. Retargeting after an asset revision is the commonest
    /// large-world edit and had no supported route at all short of the
    /// Raw JSON tab. `Unknown` is left alone - the editor refuses to write
    /// into a schema it cannot read.
    #[test]
    fn retarget_rewrites_every_known_variant_and_skips_the_unknown() {
        let mut rows = [
            abs("shed"),
            new_scatter_placement("shed".into(), [0.0, 0.0]),
            new_grid_placement("shed".into(), [0.0, 0.0]),
            Placement::Unknown,
        ];
        for p in rows.iter_mut() {
            retarget_placement(p, "shed_v2");
        }
        assert_eq!(placement_target(&rows[0]), "shed_v2");
        assert_eq!(placement_target(&rows[1]), "shed_v2");
        assert_eq!(placement_target(&rows[2]), "shed_v2");
        assert!(matches!(rows[3], Placement::Unknown));
    }

    /// Click "Snap to Terrain" on `placement`'s detail panel the way a
    /// person does - lay the panel out, press on the checkbox, release -
    /// and say whether the panel marked the record dirty.
    fn click_snap_to_terrain(
        placement: &mut Placement,
        hm: &crate::terrain::FinishedHeightMap,
        water_layers: &[bevy::prelude::Transform],
    ) -> bool {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let names = vec!["landmark".to_string()];
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut dirty = false;
        let mut checkbox = None;
        for frame in 0..3 {
            let events = match (frame, checkbox) {
                (1, Some(at)) => vec![egui::Event::PointerMoved(at), button(at, true)],
                (2, Some(at)) => vec![button(at, false)],
                _ => Vec::new(),
            };
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let output = ctx.run_headless(input, |ui| {
                draw_placement_detail(
                    ui,
                    0,
                    placement,
                    &names,
                    &names,
                    Some(hm),
                    water_layers,
                    &[],
                    Default::default(),
                    &mut dirty,
                );
            });
            if frame == 0 {
                checkbox = output
                    .platform_output
                    .accesskit_update
                    .iter()
                    .flat_map(|update| &update.nodes)
                    .find(|(_, node)| {
                        node.role() == egui::accesskit::Role::CheckBox
                            && node.label() == Some("Snap to Terrain")
                    })
                    .and_then(|(_, node)| node.bounds())
                    .map(|b| {
                        egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
                    });
            }
        }
        assert!(
            checkbox.is_some(),
            "the panel drew no Snap to Terrain checkbox"
        );
        dirty
    }

    /// #1399: "Snap to Terrain" clicked off keeps a seeded placement where
    /// the world drew it, x/z and all. The compile walks a seeded anchor off
    /// water and steep ground only while it is snapped, and the toggle kept
    /// the record's x/z - baking only the ground under it into Y - so the
    /// placement jumped back to the spot it had been walked off: 6 m, into
    /// a palm and a gateway, on seed 253's kiosk. The control is one the
    /// walk left alone, which un-snaps exactly as before. The reading is
    /// tied to what the compile draws by the executor's
    /// `the_editor_reads_a_snapped_anchor_where_the_compile_draws_it`.
    #[test]
    fn snapping_off_keeps_a_walked_placement_where_it_was_drawn() {
        use crate::world_builder::compile::pad::Footing;
        use crate::world_builder::{snapped_absolute_anchor, snapped_ground_y};

        let hm = crate::world_builder::compile::pad::wet_ramp();
        // The room's water: its sea at 0, the line `wet_ramp` is drawn against.
        let water_layers = [bevy::prelude::Transform::IDENTITY];
        let room_water = crate::water::bodies::RoomWater::sea_alone(Some(0.0));
        let landmark = |x: f32| Placement::Absolute {
            generator_ref: "landmark".into(),
            transform: TransformData {
                translation: Fp3([x, -0.35, 0.0]),
                ..Default::default()
            },
            snap_to_terrain: true,
            avoid_water: true,
            avoid_water_clearance: Fp(3.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        };
        let snapped_off = |mut placement: Placement| {
            assert!(
                click_snap_to_terrain(&mut placement, &hm, &water_layers),
                "a toggle is an edit"
            );
            let Placement::Absolute {
                transform,
                snap_to_terrain,
                ..
            } = placement
            else {
                panic!("landmark() is Absolute");
            };
            assert!(!snap_to_terrain, "the click turned snap off");
            transform.translation.0
        };
        let bits = |v: [f32; 3]| v.map(f32::to_bits);

        // Control: recorded on dry ground, so never walked - the ground
        // under it baked into Y, to the bit what it always was.
        let ground = snapped_ground_y(&hm.0, 44.0, 0.0, Some(Footing::building(3.0)));
        let before = [44.0, -0.35 + ground, 0.0];
        let after = snapped_off(landmark(44.0));
        assert_eq!(
            bits(after),
            bits(before),
            "control: an unwalked placement un-snaps as it always did, at {before:?}, not {after:?}"
        );

        // Recorded in the water at 25 m, drawn 12 m further out: it stays
        // out there.
        let Placement::Absolute { transform, .. } = landmark(25.0) else {
            panic!("landmark() is Absolute");
        };
        let drawn = snapped_absolute_anchor(
            &crate::world_builder::AnchorGround::new(&hm, &room_water),
            "landmark",
            &transform,
            true,
            3.0,
        );
        assert_eq!(
            [drawn.x, drawn.z],
            [37.0, 0.0],
            "fixture: the walk moves it"
        );
        let after = snapped_off(landmark(25.0));
        assert_eq!(
            bits(after),
            bits(drawn.to_array()),
            "a walked placement un-snaps where it was drawn, {drawn}, not at {after:?}"
        );
    }

    /// Draw `placement`'s detail panel three frames for an item whose shape
    /// grammars' own seeds are `own`, pressing and releasing on "Grammar
    /// seed" when `click` - the way a person does - and say whether the
    /// panel marked the record dirty.
    fn grammar_seed_panel(placement: &mut Placement, own: &[u64], click: bool) -> bool {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let names = vec!["house".to_string()];
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut dirty = false;
        let mut checkbox = None;
        for frame in 0..3 {
            let events = match (frame, checkbox, click) {
                (1, Some(at), true) => vec![egui::Event::PointerMoved(at), button(at, true)],
                (2, Some(at), true) => vec![button(at, false)],
                _ => Vec::new(),
            };
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let output = ctx.run_headless(input, |ui| {
                draw_placement_detail(
                    ui,
                    0,
                    placement,
                    &names,
                    &names,
                    None,
                    &[],
                    own,
                    Default::default(),
                    &mut dirty,
                );
            });
            if frame == 0 {
                checkbox = output
                    .platform_output
                    .accesskit_update
                    .iter()
                    .flat_map(|update| &update.nodes)
                    .find(|(_, node)| {
                        node.role() == egui::accesskit::Role::CheckBox
                            && node.label() == Some("Grammar seed")
                    })
                    .and_then(|(_, node)| node.bounds())
                    .map(|b| {
                        egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
                    });
            }
        }
        assert!(
            checkbox.is_some(),
            "the panel drew no Grammar seed checkbox"
        );
        dirty
    }

    /// #1505: an absolute placement's Grammar seed. Drawn and left alone it
    /// writes nothing, off or on; switched on, it starts from the own seed
    /// of the item's first grammar - for an item whose grammars' own seeds
    /// differ, as here, that redraws the others, which the label says while
    /// it is off (`the_grammar_seed_says_what_switching_it_on_redraws`) - and
    /// writes the record through the panel's dirty flag, the path the undo
    /// history captures; switched off, the seed goes. For an item with no
    /// shape grammar the switch is greyed out and a click writes nothing,
    /// though one already on can still be switched off.
    #[test]
    fn the_grammar_seed_switch_starts_from_the_item_s_own_seed() {
        let mut placement = new_absolute_placement("house".into(), [0.0, 0.0]);
        let own = [42, 7];
        assert!(
            !grammar_seed_panel(&mut placement, &own, false),
            "left alone"
        );
        assert_eq!(placement.shape_seed(), None);

        assert!(
            grammar_seed_panel(&mut placement, &own, true),
            "a switch is an edit"
        );
        assert_eq!(placement.shape_seed(), Some(42), "the first grammar's own");
        assert!(
            !grammar_seed_panel(&mut placement, &own, false),
            "left alone, on"
        );
        assert_eq!(placement.shape_seed(), Some(42));

        assert!(grammar_seed_panel(&mut placement, &own, true));
        assert_eq!(placement.shape_seed(), None, "switched off");

        assert!(!grammar_seed_panel(&mut placement, &[], true), "greyed out");
        assert_eq!(placement.shape_seed(), None);
        let Placement::Absolute { seed, .. } = &mut placement else {
            panic!("new_absolute_placement is absolute");
        };
        *seed = Some(5);
        assert!(
            grammar_seed_panel(&mut placement, &[], true),
            "on can go off"
        );
        assert_eq!(placement.shape_seed(), None);
    }

    use super::super::widgets::text_probe::{button, key};

    /// What the Grammar seed control's number did, drawn alone.
    struct SeedNumber {
        /// The text the field shows after the last frame.
        shown: Option<String>,
        /// Whether the field held the keyboard at any frame.
        focused: bool,
        /// Whether the control marked the record dirty.
        dirty: bool,
    }

    /// Draw the Grammar seed control alone for `frames` frames, for an
    /// item whose grammars' own seeds are `own`, giving each frame the
    /// input `input` makes of the frame's number and the centre of the
    /// number's field.
    fn seed_number(
        seed: &mut Option<u64>,
        own: &[u64],
        frames: usize,
        input: impl Fn(usize, egui::Pos2) -> Vec<egui::Event>,
    ) -> SeedNumber {
        let mut dirty = false;
        let typed = super::super::widgets::text_probe::typed(
            frames,
            |ui| draw_grammar_seed(ui, 0, seed, own, &mut dirty),
            input,
        );
        SeedNumber {
            shown: typed.shown,
            focused: typed.focused,
            dirty,
        }
    }

    /// #1505: the Grammar seed's number is an edit like any other - typed
    /// over and applied with Enter, it writes the placement's seed and
    /// marks the record dirty, the path the recompile, the broadcast and
    /// the undo history all ride.
    #[test]
    fn a_grammar_seed_number_edit_marks_the_record_dirty() {
        let mut seed = Some(42_u64);
        let typed = seed_number(&mut seed, &[42], 6, |frame, field| match frame {
            1 => vec![egui::Event::PointerMoved(field), button(field, true)],
            2 => vec![button(field, false)],
            3 => vec![
                key(egui::Key::A, true, egui::Modifiers::COMMAND),
                key(egui::Key::A, false, egui::Modifiers::COMMAND),
                egui::Event::Text("7".to_owned()),
                key(egui::Key::Enter, true, egui::Modifiers::NONE),
                key(egui::Key::Enter, false, egui::Modifiers::NONE),
            ],
            _ => Vec::new(),
        });
        assert!(
            typed.focused,
            "fixture: the click gave the field the keyboard"
        );
        assert_eq!(seed, Some(7));
        assert!(typed.dirty, "a number edit is an edit");
        assert_eq!(typed.shown.as_deref(), Some("7"));
    }

    /// #1505: a seed is shown and kept as the whole 64-bit number it is.
    /// 2^53 + 1 is the first a drag number, which carries its value as an
    /// `f64`, cannot hold: it showed 2^53, and a click in and out wrote
    /// that into the record while saying nothing had changed. Clicked into
    /// and away from, the number is shown and kept to the last digit, and
    /// nothing is marked dirty.
    #[test]
    fn a_64_bit_grammar_seed_survives_a_click_in_and_out() {
        let exact = (1_u64 << 53) + 1;
        let mut seed = Some(exact);
        let empty = egui::pos2(700.0, 500.0);
        let clicked = seed_number(&mut seed, &[exact], 7, |frame, field| match frame {
            1 => vec![egui::Event::PointerMoved(field), button(field, true)],
            2 => vec![button(field, false)],
            4 => vec![egui::Event::PointerMoved(empty), button(empty, true)],
            5 => vec![button(empty, false)],
            _ => Vec::new(),
        });
        assert!(
            clicked.focused,
            "fixture: the click gave the field the keyboard"
        );
        assert_eq!(seed, Some(exact));
        assert!(!clicked.dirty, "a click in and out is no edit");
        assert_eq!(clicked.shown, Some(exact.to_string()));
    }

    /// #1505: a grammar seed is shown to its last digit, however many it
    /// has: the field is as wide as the twenty digits of the largest `u64`
    /// in the font it is drawn in. At 150 points it cut the last digit off
    /// every seed from 10^19 up, nearly half of all seeds, so the field
    /// showed another number than the one it held, which could be neither
    /// read nor copied off it.
    #[test]
    fn a_twenty_digit_grammar_seed_is_shown_whole() {
        use super::super::widgets::text_probe::{drawn, shown_whole};
        let widest = u64::MAX;
        let (field, text) = drawn(&widest.to_string(), |ui| {
            draw_grammar_seed(ui, 0, &mut Some(widest), &[widest], &mut false);
        });
        assert!(
            shown_whole(field, text),
            "the text {text:?} runs past its field {field:?}"
        );
    }

    /// The seed each of the item's grammars draws with on its own, one per
    /// grammar, in tree order however deep it hangs - the root too; none
    /// for an item with no grammar or no item at all.
    #[test]
    fn an_item_s_own_grammar_seeds_are_read_from_its_tree() {
        let shape = |seed: u64| -> crate::pds::Generator {
            serde_json::from_value(serde_json::json!({
                "$type": "network.symbios.gen.shape",
                "grammar_source": "Lot --> I(\"Box\")",
                "root_rule": "Lot",
                "footprint": [10_000, 0, 10_000],
                "seed": seed.to_string(),
            }))
            .expect("a Shape node")
        };
        let mut wing = crate::pds::Generator::default_cuboid();
        wing.children = vec![shape(3)];
        let mut house = crate::pds::Generator::default_cuboid();
        house.children = vec![shape(9), wing, shape(9)];
        let mut tower = shape(5);
        tower.children = vec![shape(6)];
        let mut record = crate::worlds::build_room_for_did("did:plc:seeds");
        record.generators.insert("house".into(), house);
        record.generators.insert("tower".into(), tower);
        record
            .generators
            .insert("box".into(), crate::pds::Generator::default_cuboid());
        assert_eq!(own_grammar_seeds(&record, "house"), [9, 3, 9]);
        assert_eq!(own_grammar_seeds(&record, "tower"), [5, 6]);
        assert!(own_grammar_seeds(&record, "box").is_empty());
        assert!(own_grammar_seeds(&record, "missing").is_empty());
    }

    /// The text of every label the detail panel paints for `placement`,
    /// drawn once, for an item whose grammars' own seeds are `own`.
    fn grammar_seed_labels(mut placement: Placement, own: &[u64]) -> Vec<String> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let names = vec!["house".to_string()];
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 600.0),
            )),
            ..Default::default()
        };
        let mut dirty = false;
        let output = ctx.run_headless(input, |ui| {
            let placement = &mut placement;
            draw_placement_detail(
                ui,
                0,
                placement,
                &names,
                &names,
                None,
                &[],
                own,
                Default::default(),
                &mut dirty,
            );
        });
        assert!(!dirty, "drawn, the panel writes nothing");
        output
            .platform_output
            .accesskit_update
            .iter()
            .flat_map(|update| &update.nodes)
            .filter(|(_, node)| node.role() == egui::accesskit::Role::Label)
            .filter_map(|(_, node)| node.value().map(str::to_owned))
            .collect()
    }

    /// #1505: what the Grammar seed control says while it is off. Where the
    /// item's grammars share one seed of their own it names that seed, and
    /// switching on - which starts from it - moves nothing; where their own
    /// seeds differ no one seed draws what off draws, and it says how many
    /// of them switching on redraws: each whose own seed is not the first
    /// grammar's.
    #[test]
    fn the_grammar_seed_says_what_switching_it_on_redraws() {
        let placement = new_absolute_placement("house".into(), [0.0, 0.0]);
        let says = |own: &[u64], text: &str| {
            let labels = grammar_seed_labels(placement.clone(), own);
            assert!(
                labels.iter().any(|label| label == text),
                "{own:?}: {text:?} not among {labels:?}"
            );
        };
        says(&[42], "off: the item's own, 42");
        says(&[42, 42], "off: the item's own, 42");
        says(
            &[42, 7],
            "off: each of its 2 grammars its own; on redraws 1 of them",
        );
        says(
            &[42, 7, 42],
            "off: each of its 3 grammars its own; on redraws 1 of them",
        );
        says(
            &[42, 7, 9],
            "off: each of its 3 grammars its own; on redraws 2 of them",
        );
        says(&[], NO_GRAMMAR);
    }
}
