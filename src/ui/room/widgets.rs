//! Shared egui widgets and helpers used across every editor tab: fixed-point
//! slider, u32/u64 drag, RGB/RGBA colour pickers, generator-kind combo, the
//! transform editor, unique-key helpers, and the ternary-tree L-system
//! preset factory.

use bevy_egui::egui;

use crate::pds::{
    Fp, Fp3, Fp4, GeneratorKind, SovereignAssetReference, SovereignGeneratorKind, TransformData,
};

/// "Sound is muted for the whole app" and an Unmute button, drawn while
/// `*muted`; a click sets it `false`.
///
/// `AudioMuted` defaults to true, so a brand-new owner's first correct
/// sound is silent and looks exactly like a broken one: an empty URL, a
/// dead host, a wrong container (#1252 f303), or an audition whose chip
/// says it plays (#1330 A3). The banner names the one cause the owner
/// cannot deduce from the surface in front of them, and offers the switch
/// the toolbar has rather than sending them to look for it. The Contact
/// effects tab and the audio pop-out show it. Hand it the flag through
/// [`crate::audio_mute::lend_mute`], never `&mut` through the `ResMut`.
pub(crate) fn mute_banner(ui: &mut egui::Ui, muted: &mut bool) {
    if !*muted {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(
            egui::RichText::new("Sound is muted for the whole app, so nothing here will be heard.")
                .small()
                .color(crate::ui::theme::current(ui.ctx()).status.warn),
        );
        if ui.small_button("Unmute").clicked() {
            *muted = false;
        }
    });
    ui.add_space(2.0);
}

/// Quaternion → yaw/pitch/roll in degrees (`EulerRot::YXZ`: yaw about Y,
/// then pitch about X, then roll about Z - the convention the BlobGroup
/// element editor established). Pure for round-trip tests.
pub(super) fn quat_to_ypr_degrees(q: [f32; 4]) -> [f32; 3] {
    let (yaw, pitch, roll) = bevy::math::Quat::from_array(q).to_euler(bevy::math::EulerRot::YXZ);
    [yaw.to_degrees(), pitch.to_degrees(), roll.to_degrees()]
}

/// Yaw/pitch/roll in degrees → quaternion. Inverse of
/// [`quat_to_ypr_degrees`] away from the ±90° pitch fold.
pub(super) fn ypr_degrees_to_quat(ypr: [f32; 3]) -> [f32; 4] {
    bevy::math::Quat::from_euler(
        bevy::math::EulerRot::YXZ,
        ypr[0].to_radians(),
        ypr[1].to_radians(),
        ypr[2].to_radians(),
    )
    .to_array()
}

/// Rotation editor row (#826): yaw/pitch/roll DEGREE drags backed by the
/// record's quaternion - "rotate 45° around Y" is typed as `Yaw 45`
/// instead of hand-computing quaternion components. Stateless
/// quat→euler→quat per edit, the same pattern the BlobGroup element
/// editor proved out; the RECORD keeps the quaternion (no schema
/// change), and gizmo commits still write quats directly - this row
/// re-derives its angles from whatever the quat currently is. Near the
/// ±90° pitch fold the displayed yaw/roll pair can re-canonicalise
/// (Euler ambiguity); the underlying rotation stays exact.
pub(crate) fn euler_rotation_row(
    ui: &mut egui::Ui,
    label: &str,
    rotation: &mut Fp4,
    dirty: &mut bool,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        let mut ypr = quat_to_ypr_degrees(rotation.0);
        let mut changed = false;
        for (angle, name) in ypr.iter_mut().zip(["Yaw", "Pitch", "Roll"]) {
            changed |= ui
                .add(
                    crate::ui::num::drag(angle)
                        .speed(1.0)
                        .range(-180.0..=180.0)
                        .suffix("°"),
                )
                .on_hover_text(name)
                .changed();
        }
        if changed {
            *rotation = Fp4(ypr_degrees_to_quat(ypr));
            *dirty = true;
        }
    });
}

pub(super) fn draw_transform(ui: &mut egui::Ui, t: &mut TransformData, dirty: &mut bool) {
    ui.label("Translation");
    let mut tr = t.translation.0;
    ui.horizontal(|ui| {
        for v in tr.iter_mut() {
            if ui.add(crate::ui::num::drag(v).speed(0.5)).changed() {
                *dirty = true;
            }
        }
    });
    t.translation = Fp3(tr);

    ui.label("Scale");
    let mut sc = t.scale.0;
    ui.horizontal(|ui| {
        for v in sc.iter_mut() {
            if ui
                .add(crate::ui::num::drag(v).speed(0.05).range(0.01..=1000.0))
                .changed()
            {
                *dirty = true;
            }
        }
    });
    t.scale = Fp3(sc);

    ui.label("Rotation (yaw / pitch / roll)");
    euler_rotation_row(ui, "", &mut t.rotation, dirty);
}

pub(super) fn draw_transform_no_scale(ui: &mut egui::Ui, t: &mut TransformData, dirty: &mut bool) {
    draw_place_and_turn(ui, t, dirty);
    ui.label(
        egui::RichText::new(format!(
            "Scale: {:.2} x {:.2} x {:.2} (Configure scale in Item)",
            t.scale.0[0], t.scale.0[1], t.scale.0[2]
        ))
        .small()
        .color(crate::ui::theme::current(ui.ctx()).text_weak),
    );
}

/// Where a placement stands and how it is turned, for one whose size is a
/// field of its own (#2080): its recorded scale is drawn by nothing.
pub(super) fn draw_place_and_turn(ui: &mut egui::Ui, t: &mut TransformData, dirty: &mut bool) {
    ui.label("Translation");
    let mut tr = t.translation.0;
    ui.horizontal(|ui| {
        if ui
            .add(crate::ui::num::drag(&mut tr[0]).speed(0.5))
            .changed()
        {
            *dirty = true;
        }
        if ui
            .add(crate::ui::num::drag(&mut tr[1]).speed(0.5))
            .changed()
        {
            *dirty = true;
        }
        if ui
            .add(crate::ui::num::drag(&mut tr[2]).speed(0.5))
            .changed()
        {
            *dirty = true;
        }
    });
    t.translation = Fp3(tr);

    ui.label("Rotation (yaw / pitch / roll)");
    euler_rotation_row(ui, "", &mut t.rotation, dirty);
}

/// Compile-status line for a grammar forge (#829): the latest outcome of
/// this generator's L-system / Shape compile, from
/// [`crate::world_builder::grammar_diag::GrammarDiagnostics`]. Errors
/// render red with the parser's line-numbered message; success renders a
/// quiet tick so silence is distinguishable from "compiled fine".
/// `None` = not compiled yet this session (freshly loaded editor).
pub(super) fn grammar_status_line(
    ui: &mut egui::Ui,
    status: Option<&crate::world_builder::grammar_diag::GrammarStatus>,
) {
    use crate::world_builder::grammar_diag::GrammarStatus;
    match status {
        Some(GrammarStatus::Error { message }) => {
            ui.colored_label(
                crate::ui::theme::current(ui.ctx()).status.error,
                egui::RichText::new(format!("{} {message}", crate::ui::affordances::CROSS)).small(),
            );
        }
        Some(GrammarStatus::Reduced { message }) => {
            ui.colored_label(
                crate::ui::theme::current(ui.ctx()).status.warn,
                egui::RichText::new(format!("{} {message}", crate::ui::affordances::WARNING))
                    .small(),
            );
        }
        Some(GrammarStatus::Ok) => {
            ui.label(
                egui::RichText::new(format!(
                    "{} grammar compiled",
                    crate::ui::affordances::CHECK
                ))
                .small()
                .color(crate::ui::theme::current(ui.ctx()).status.ok),
            );
        }
        None => {}
    }
}

/// Returns the widget's [`egui::Response`] so a caller can hang an
/// `on_hover_text` on it (#1233 f264).
///
/// A return value rather than a `hover: &str` parameter: this and the two
/// below have 178 call sites between them, and threading an argument
/// through every one of them to explain nine sliders in the terrain forge
/// would be a worse trade than letting the callers that have something to
/// say say it. `egui::Response` is not `#[must_use]`, so the sites that do
/// not care are unchanged.
pub(super) fn fp_slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Fp,
    lo: f32,
    hi: f32,
    dirty: &mut bool,
) -> egui::Response {
    let mut v = value.0;
    let response = ui.add(crate::ui::num::slider(&mut v, lo..=hi).text(label));
    if response.changed() {
        *value = Fp(v);
        *dirty = true;
    }
    response
}

/// [`fp_slider`] on a logarithmic track (#1254 f317).
///
/// For the ranges the record permits and a person almost never wants: a
/// 0..600 s decal TTL or a 0..1000 m/s trigger speed on a linear track puts
/// every useful value in the first two pixels. The wide bound has to be
/// REACHABLE - a legal value the GUI cannot author sends the owner to the
/// Raw JSON tab - and the low end has to stay tunable.
pub(super) fn fp_slider_log(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Fp,
    lo: f32,
    hi: f32,
    dirty: &mut bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.label(label);
        let mut v = value.0;
        let response = ui.add(
            crate::ui::num::slider(&mut v, lo..=hi)
                .logarithmic(true)
                .smallest_positive(0.01),
        );
        if response.changed() {
            *value = Fp(v);
            *dirty = true;
        }
        response
    })
    .inner
}

/// A min/max PAIR of [`fp_slider`]s that cannot be inverted (#1238 f90).
///
/// (This doc was stranded on [`fp_slider_log`] when that landed above it in
/// #1254 f317, so `fp_range_sliders` shipped undocumented and the log
/// slider claimed a contract that is not its. `cargo doc` cannot catch
/// that: it checks that links resolve, not that sentences are about the
/// item under them. Moved back with #1390.)
///
/// Four such pairs shipped as two independent sliders with no
/// cross-validation, and what happened downstream to an inverted pair was
/// neither uniform nor universal: the particle sanitiser clamps the max UP
/// to the min (losing the typed max), the road-lot sanitiser SWAPS the
/// pair (preserving both), and the splat rules have no sanitiser at all,
/// so an inverted rule is never corrected and never flagged. Where a
/// repair does happen it lands about a quarter-second later, in the panel
/// the user is looking at, unexplained.
///
/// Clamping at the widget removes the question: the max slider starts at
/// the current min and the min slider stops at the current max, so an
/// inverted pair cannot be entered and no sanitiser has to guess what was
/// meant.
///
/// #1390 narrowed that to what it always claimed. This is the one pair of
/// sliders in the app whose range is computed from live state, so it is
/// the one place where an ALREADY inverted pair - a hand-edited record,
/// never anything this panel can produce - sits outside its own slider's
/// range. Until #1390 the widget silently pulled it back on sight, which
/// is the defect that issue is about: a write with no input, not reported
/// as a change. Now the pair is SHOWN inverted, each handle pinned at the
/// bound it is past, and the first drag on either one resolves it - the
/// sentence above is about what can be ENTERED, and edits still clamp.
#[allow(clippy::too_many_arguments)]
pub(super) fn fp_range_sliders(
    ui: &mut egui::Ui,
    label_min: &str,
    label_max: &str,
    min: &mut Fp,
    max: &mut Fp,
    lo: f32,
    hi: f32,
    dirty: &mut bool,
) {
    // Read the partner BEFORE either drag: reading it after would let a
    // drag on one slider widen its own bound within the same frame.
    let (current_min, current_max) = (min.0, max.0);
    fp_slider(ui, label_min, min, lo, current_max.clamp(lo, hi), dirty);
    fp_slider(ui, label_max, max, current_min.clamp(lo, hi), hi, dirty);
}

/// The drag's own response, for the same reason [`fp_slider`] returns one -
/// not the row's, so a tooltip lands on the control rather than the
/// whole line.
pub(super) fn drag_u32(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut u32,
    lo: u32,
    hi: u32,
    dirty: &mut bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.label(label);
        let response = ui.add(crate::ui::num::drag(value).range(lo..=hi));
        if response.changed() {
            *dirty = true;
        }
        response
    })
    .inner
}

/// A whole `u64` in a text field as wide as any `u64` (#1505, #1513). What
/// is typed is written when the field lets go of the keyboard - Enter, Tab
/// or a click elsewhere - if it reads as a `u64` other than `value`; a text
/// that does not read is shown in the error colour while it is typed and
/// written nowhere. Whether it wrote `value`.
///
/// `id_salt` must name the item the number belongs to. The field keeps its
/// text between frames under it, and a list's detail panel draws the next
/// item's field in the same place on the frame a row is clicked - the frame
/// the field lets go of the keyboard - so a salt two items share wrote one
/// item's typing into the other. And the text is the value's whenever the
/// field is not being typed into: a draft left unapplied is dropped, not
/// shown again later as if it were the value.
///
/// Not a drag number: egui's `DragValue` carries its value as an `f64`, so
/// a seed past 2^53 showed rounded, could not be dragged, and a click in and
/// out wrote it back rounded while reporting no change - so nothing was
/// marked dirty, undone or sent to guests. Seeded scatters draw their seeds
/// from the whole range.
pub(super) fn u64_text_field(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    value: &mut u64,
    hover: &str,
) -> bool {
    /// The field's text, kept between frames while it is typed into, and
    /// the value it was last read from: a value changed underneath it - an
    /// undo, a peer's edit - replaces it.
    #[derive(Clone)]
    struct U64Text {
        text: String,
        synced_to: u64,
    }
    let id = ui.id().with(id_salt);
    let edit_id = id.with("edit");
    let mut state = ui
        .data_mut(|d| d.get_temp::<U64Text>(id))
        .unwrap_or(U64Text {
            text: value.to_string(),
            synced_to: *value,
        });
    if state.synced_to != *value || !ui.memory(|m| m.has_focus(edit_id)) {
        state.text = value.to_string();
        state.synced_to = *value;
    }
    let refused = state
        .text
        .trim()
        .parse::<u64>()
        .is_err()
        .then(|| crate::ui::theme::current(ui.ctx()).status.error);
    let width = u64_field_width(ui);
    let response = crate::ui::affordances::text_edit(
        ui,
        egui::TextEdit::singleline(&mut state.text)
            .id(edit_id)
            .desired_width(width)
            .text_color_opt(refused),
    )
    .on_hover_text(hover);
    let mut wrote = false;
    if response.lost_focus()
        && let Ok(typed) = state.text.trim().parse::<u64>()
        && typed != *value
    {
        *value = typed;
        state.synced_to = typed;
        wrote = true;
    }
    ui.data_mut(|d| d.insert_temp(id, state));
    wrote
}

/// A labelled seed: a [`u64_text_field`] that marks the record dirty when
/// it writes (#1513). `id_salt` names the item the seed belongs to.
pub(super) fn u64_row(
    ui: &mut egui::Ui,
    label: &str,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    value: &mut u64,
    dirty: &mut bool,
) {
    ui.horizontal(|ui| {
        ui.label(label);
        if u64_text_field(
            ui,
            (label, id_salt),
            value,
            "Type a whole number and press Enter to apply it - the same seed \
             grows the same result.",
        ) {
            *dirty = true;
        }
    });
}

/// A colour swatch that shows the colour the world will actually render
/// (#1249 f58).
///
/// **The bug this closes.** `Ui::color_edit_button_rgb` is documented as
/// taking *linear* RGB, and the record's numbers are read by the world as
/// sRGB - `Color::srgb(sun[0], …)` for the sun, sky, cloud, fog, extinction,
/// inscattering, sun glow and water crest. So the same triple meant two
/// different colours at the two ends: a picked mid-grey showed as 0.5 in the
/// swatch, stored as 0.21, and lit the world as sRGB 0.21. The Environment
/// tab's entire job is art direction, and its primary instrument was
/// systematically darker and more saturated than what it showed.
///
/// The conversion lives HERE, at the widget boundary, and nowhere else. What
/// changes is what the swatch shows; every stored value keeps exactly the
/// meaning it already had, so no record is migrated and no world re-lights
/// itself on upgrade.
/// Returns the row's `Response` so the caller can hang an
/// `on_hover_text` on it (#1268 f66) - the same change `fp_slider` took in
/// #1233, for the same reason: a helper that swallows the `Response` makes
/// a tooltip *structurally impossible* on every knob built from it, and
/// the Distance Fog section's four controls are all colour pickers.
///
/// The union of the label and the swatch, not the swatch alone: "Extinction"
/// is the part a reader points at when they want to know what it means.
pub(super) fn color_picker(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Fp3,
    dirty: &mut bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        let picker = edit_srgb_rgb(ui, &mut value.0);
        if picker.changed() {
            *dirty = true;
        }
        label | picker
    })
    .inner
}

/// A colour stored LINEAR, as the texture configs and the grass hold theirs
/// (#1700), edited through egui's picker, which is linear-space: the value
/// goes to it as it is, so its swatch agrees with the texture editors'
/// (`bevy_symbios_texture::ui`) for the same colour - a grass tuft's tip
/// and the grass's Tip colour read alike. [`color_picker`] is for the sRGB
/// colours everything else stores.
///
/// egui's button writes its HSV round trip back every frame it is drawn,
/// edited or not, which moves a colour by a float's last bits with no input
/// at all; so it is given a copy. Its picker, held open, also REPORTS that
/// round trip as a change on its first frame (#1907) - 21 of 43 colours
/// swept - so the copy is written back, and `dirty` marked, only where it
/// is kept differently: as the wire's integers.
pub(super) fn linear_color_button(
    ui: &mut egui::Ui,
    value: &mut Fp3,
    dirty: &mut bool,
) -> egui::Response {
    let mut linear = value.0;
    let response = ui.color_edit_button_rgb(&mut linear);
    if response.changed() && Fp3(linear).wire() != value.wire() {
        value.0 = linear;
        *dirty = true;
    }
    response
}

/// The stored sRGB triple, edited through egui's linear-space picker.
/// Returns whether it changed. Shared by [`color_picker`], the RGBA picker
/// and the road-appearance override rows, which is the whole set of sRGB
/// pickers - a twenty-fifth picker that called egui directly would be a
/// twenty-fifth swatch telling a different story.
pub(super) fn edit_srgb_rgb(ui: &mut egui::Ui, value: &mut [f32; 3]) -> egui::Response {
    let mut linear = value.map(egui::ecolor::linear_from_gamma);
    let response = ui.color_edit_button_rgb(&mut linear);
    if response.changed() {
        *value = linear.map(egui::ecolor::gamma_from_linear);
    }
    response
}

/// RGBA colour picker - mirrors [`color_picker`] but for [`Fp4`] fields
/// where the alpha channel carries renderer-relevant information (fog
/// opacity, sun-glow strength). Uses the unmultiplied variant so the
/// alpha edits independently of RGB rather than being pre-scaled.
pub(super) fn color_picker_rgba(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Fp4,
    dirty: &mut bool,
) -> egui::Response {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        // Same conversion as [`color_picker`], on the three colour channels
        // only: alpha is a coverage fraction in both spaces and gamma is
        // not applied to it anywhere in the renderer.
        let mut rgba = [
            egui::ecolor::linear_from_gamma(value.0[0]),
            egui::ecolor::linear_from_gamma(value.0[1]),
            egui::ecolor::linear_from_gamma(value.0[2]),
            value.0[3],
        ];
        let picker = ui.color_edit_button_rgba_unmultiplied(&mut rgba);
        // Held open, the picker can report its HSV round trip as a change
        // (#1907) - one of 43 colours swept, on every frame, a float's last
        // bits off - so it is written, and `dirty` marked, only where the
        // colour is kept differently: as the wire's integers.
        let picked = Fp4([
            egui::ecolor::gamma_from_linear(rgba[0]),
            egui::ecolor::gamma_from_linear(rgba[1]),
            egui::ecolor::gamma_from_linear(rgba[2]),
            rgba[3],
        ]);
        if picker.changed() && picked.wire() != value.wire() {
            *value = picked;
            *dirty = true;
        }
        label | picker
    })
    .inner
}

/// Terrain-algorithm picker, driven by the generator roster rather than a
/// hand-written option list: a fourth algorithm added to
/// `gen_jobs::for_each_heightmap_generator!` appears here with no edit.
///
/// `Unknown` is an algorithm from a newer engine (#1119). It is named, not
/// hidden - but it is absent from `SELECTABLE`, because picking a real
/// algorithm is how the owner *deliberately* replaces it, and until they do
/// the save stays refused rather than silently downgrading their choice.
pub(super) fn kind_combo(ui: &mut egui::Ui, kind: &mut SovereignGeneratorKind) -> bool {
    let mut changed = false;
    egui::ComboBox::from_label("Kind")
        .selected_text(kind.label())
        .show_ui(ui, |ui| {
            for &option in SovereignGeneratorKind::SELECTABLE {
                changed |= ui.selectable_value(kind, option, option.label()).changed();
            }
        });
    changed
}

pub(super) fn generator_combo(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut String,
    names: &[String],
    dirty: &mut bool,
) {
    // An empty reference SAYS it is empty (#1239 f71). Records written
    // before `+ Absolute` learnt to refuse still carry rows whose target
    // is the empty string, and an empty selected text beside an empty
    // option list reads as a rendering fault rather than as the thing to
    // fix.
    let selected = if value.is_empty() {
        String::from("(none - pick one)")
    } else {
        value.clone()
    };
    egui::ComboBox::from_label(label)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            if names.is_empty() {
                ui.label(
                    egui::RichText::new("No items in this world yet")
                        .small()
                        .color(crate::ui::theme::current(ui.ctx()).text_weak),
                );
            }
            for n in names {
                if ui.selectable_value(value, n.clone(), n).changed() {
                    *dirty = true;
                }
            }
        });
}

/// The one sentence a forward-compat value gets (#1251).
///
/// An open union keeps a newer client's data safe on the wire and becomes a
/// LIE at the UI layer unless the panel names it: an `Unknown` texture is an
/// empty body under one word, an unrecognised lot theme reads as the active
/// selection while the injector ignores it, and picking anything in either
/// replaces content a newer client could still render.
///
/// There were four hand-written spellings of this by the time #1251 was
/// filed - the asset-reference editor's, the Sign source picker's, #1119's
/// terrain-algorithm line and the one this collapses them into. Every new
/// forward-compat arm was a fifth waiting to be written slightly
/// differently.
///
/// `noun` names the thing ("texture", "terrain algorithm"); `meanwhile` says
/// what the world is doing instead, for the values that are IGNORED rather
/// than merely unrenderable. Warn-coloured, because the value on screen is
/// not the value in effect.
pub(super) fn unrecognised_value_line(ui: &mut egui::Ui, noun: &str, meanwhile: Option<&str>) {
    let mut text = format!("This {noun} was authored by a newer version of Overlands");
    match meanwhile {
        Some(meanwhile) => text.push_str(&format!(" - {meanwhile}.")),
        None => text.push('.'),
    }
    text.push_str(" Picking one above replaces it.");
    ui.label(
        egui::RichText::new(text)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).status.warn),
    );
}

/// The weak line under an asset field naming what this client can load
/// (#1248 f350). Every one of these caps was enforced firmly and stated
/// nowhere, so each was discovered as an unexplained blank.
pub(super) fn caps_line(ui: &mut egui::Ui, caps: &str) {
    ui.label(
        egui::RichText::new(caps)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).text_weak),
    );
}

/// Why a source a record already holds loads nothing in a slot of `class`
/// (#1251 f344, #1783): `what` is an image this slot does not draw - a
/// sound's slot, or a ground layer, which loads an address or a blob alone.
fn not_loaded_here(ui: &mut egui::Ui, class: ReferenceClass, what: &str) {
    let why = match class {
        ReferenceClass::Audio => format!(
            "{what} is an image - this slot plays sound, so nothing will be loaded. Pick \
             another source above."
        ),
        ReferenceClass::Ground | ReferenceClass::Texture => format!(
            "The ground loads an image from an address or a blob only - {} shows nothing \
             here. Pick another source above.",
            what.to_lowercase()
        ),
    };
    ui.label(
        egui::RichText::new(why)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).status.warn),
    );
}

/// The source that shows the world's own banner (#1783), as the pickers
/// name it.
pub(crate) const WORLD_BANNER: &str = "This world's banner";
/// What a slot showing it says under the picker.
pub(crate) const WORLD_BANNER_NOTE: &str =
    "Shows the banner of the world it stands in - set under Environment, Name and banner.";
/// Sub-source picker + per-variant editor for a [`SovereignAssetReference`].
///
/// Shared by the texture-bridge dropdown (when "Referenced" is selected)
/// and the future audio-bridge dropdown, so the same UX shape (URL /
/// AtProto blob / DID profile picture) is presented for every asset class.
///
/// `salt` namespaces the inner combo box so multiple references on the
/// same egui frame (e.g. four terrain layers each pointing at a different
/// referenced texture) don't collide on the egui id stack.
pub(super) fn draw_asset_reference_editor(
    ui: &mut egui::Ui,
    value: &mut SovereignAssetReference,
    salt: &str,
    dirty: &mut bool,
    // Which cache answers "did this arrive?" for this slot (#1246). The
    // same three variants are fetched by two different resolvers, and a
    // texture field asking the audio cache would report "nothing here" over
    // a source that really did fail.
    class: ReferenceClass,
    assets: &mut super::assets::AssetPanel<'_>,
) {
    // A profile picture is not a sound (#1251 f344). The reference type's own
    // doc says so - "the audio bridge UI should hide this variant from its
    // sub-picker" - and `AudioReferenceKey::from_reference` returns `None`
    // for it, so `request_blob_audio` took its early-return no-op path: no
    // task, no warning, nothing ever played. A control guaranteed to do
    // nothing, with no disabled state and no tooltip.
    let allow_did_pfp = class == ReferenceClass::Texture;
    egui::ComboBox::from_id_salt(format!("{}_ref_src", salt))
        .selected_text(value.label())
        .show_ui(ui, |ui| {
            // Each source preset starts with empty strings; the user fills
            // them in via the body editor below. Switching variants resets
            // the payload because the strings of one variant are not the
            // strings of another (a URL is not a DID, etc).
            let presets: [(&'static str, SovereignAssetReference); 4] = [
                ("URL", SovereignAssetReference::Url { url: String::new() }),
                (
                    "ATProto Blob (DID + CID)",
                    SovereignAssetReference::AtprotoBlob {
                        did: String::new(),
                        cid: String::new(),
                    },
                ),
                (
                    "DID Profile Picture",
                    SovereignAssetReference::DidPfp { did: String::new() },
                ),
                (WORLD_BANNER, SovereignAssetReference::WorldBanner),
            ];
            for (label, preset) in presets {
                // Images both (#1783): neither is a sound.
                if matches!(
                    preset,
                    SovereignAssetReference::DidPfp { .. } | SovereignAssetReference::WorldBanner
                ) && !allow_did_pfp
                {
                    continue;
                }
                // Variant-tag comparison: same discriminant → already selected.
                let selected = std::mem::discriminant(value) == std::mem::discriminant(&preset);
                if ui.selectable_label(selected, label).clicked() && !selected {
                    *value = preset;
                    *dirty = true;
                }
            }
        });

    match value {
        SovereignAssetReference::Url { url } => {
            // The same deferred-commit row the Sign source uses (#1248
            // f340): this reference goes through `is_fetchable_reference`
            // by delegation, so a refused URL was blanked here too.
            ui.horizontal(|ui| {
                ui.label("URL");
                let out = text_draft_row(
                    ui,
                    (salt, "ref_url"),
                    url,
                    240.0,
                    "The address this slot loads from. Press Enter, or click \
                     away, to apply it.",
                    crate::pds::sanitize::refusal_reason,
                );
                if let Some(committed) = out.committed {
                    *url = committed;
                    *dirty = true;
                }
            });
            caps_line(
                ui,
                &match class {
                    ReferenceClass::Texture | ReferenceClass::Ground => {
                        crate::world_builder::asset_failure::image_source_caps()
                    }
                    ReferenceClass::Audio => crate::world_builder::asset_failure::audio_clip_caps(),
                },
            );
        }
        SovereignAssetReference::AtprotoBlob { did, cid } => {
            ui.horizontal(|ui| {
                ui.label("DID");
                if ui.text_edit_singleline(did).changed() {
                    *dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("CID");
                if ui.text_edit_singleline(cid).changed() {
                    *dirty = true;
                }
            });
        }
        SovereignAssetReference::DidPfp { did } => {
            ui.horizontal(|ui| {
                ui.label("DID");
                if ui.text_edit_singleline(did).changed() {
                    *dirty = true;
                }
            });
            // Hiding the option does not remove it from records that already
            // carry it, so the one slot that can still be holding it says so
            // rather than staying silently mute.
            if !allow_did_pfp {
                not_loaded_here(ui, class, "A profile picture");
            }
        }
        SovereignAssetReference::WorldBanner => {
            ui.weak(WORLD_BANNER_NOTE);
            if !allow_did_pfp {
                not_loaded_here(ui, class, "This world's banner");
            }
        }
        // Not offered here, where a picture is wrapped round a shape; a
        // record may hold some all the same.
        SovereignAssetReference::Text(words) => {
            *dirty |= super::words::draw_words(ui, words, (salt, "reference"));
            if !allow_did_pfp {
                not_loaded_here(ui, class, "Words");
            }
        }
        SovereignAssetReference::Unknown => {
            unrecognised_value_line(ui, "source", None);
        }
    }

    // What happened to it. Silence here was the whole of #1246: a
    // Referenced texture that 404'd rendered the procedural fallback and a
    // Referenced sound rendered nothing, and both looked exactly like a
    // slot that had not finished loading.
    let (status, retry) = match class {
        ReferenceClass::Texture => (
            assets.texture_reference(value),
            super::assets::AssetPanel::texture_retry(value),
        ),
        // The ground's layer panel says how its image did.
        ReferenceClass::Ground => (None, None),
        ReferenceClass::Audio => (
            assets.audio_reference(value),
            super::assets::AssetPanel::audio_retry(value),
        ),
    };
    if super::assets::asset_status_row(ui, status, assets.now)
        && let Some(retry) = retry
    {
        assets.retry(retry);
    }
}

/// Which resolver fetches a [`SovereignAssetReference`] in this slot.
///
/// The reference type is shared by the texture bridge and the audio bridge,
/// and the two are fetched into two different caches - the image cache keys
/// by source AND sampler filter, the audio cache by source alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReferenceClass {
    Texture,
    /// A terrain ground layer's image (#1783), loaded by the ground itself
    /// from an address or a blob alone - no profile picture, no banner - and
    /// told about by its own panel.
    Ground,
    Audio,
}

/// A key of `map` - a world's parts or an inventory's items, which share
/// one name cap - that no entry holds: `prefix` as the sanitiser keeps it,
/// or `prefix_1`, `prefix_2`, ... with the prefix cut to leave the suffix
/// room under the cap (#1717), so the sanitiser never cuts a new key back
/// onto the one it was made unique from and drops it.
///
/// An inventory's items span more than one map (#1838), so the stash asks
/// [`crate::pds::InventoryRecord::free_name`] instead, which shares the
/// rule through [`crate::pds::sanitize::names::unique_name`].
pub(crate) fn unique_key<T>(map: &std::collections::HashMap<String, T>, prefix: &str) -> String {
    crate::pds::sanitize::names::unique_name(
        |key| map.contains_key(key),
        prefix,
        crate::pds::limits::MAX_GENERATOR_NAME_CHARS,
    )
}

/// Default LSystem starter - delegates to the foliage-rich
/// "Ternary Tree (Foliage)" entry in the
/// [`crate::catalogue`]. Used by the per-node kind picker that swaps
/// an existing node's variant in place, and by the "+ New" menu in
/// the Generators tab via [`super::construct::make_default_for_kind`].
/// Picking a different LSystem preset is done from the "+ From
/// Catalogue" submenu (full list) or the Catalogue window
/// (drag-to-place).
pub(super) fn default_lsystem_kind() -> GeneratorKind {
    use crate::catalogue::CatalogueEntry;
    // Only the kind discriminant is consumed here; the local-DID
    // parameter is irrelevant for TernaryPropsTree (no DID slot).
    crate::catalogue::items::plants::lsys_ternary_props::TernaryPropsTree
        .build("")
        .kind
}

/// Default starter preset for a freshly added Shape generator: the
/// catalogue's Roman Villa grammar - a pedimented temple-front portico and
/// colonnaded wings round a rear peristyle garden - with its marble, ashlar
/// and terracotta material slots filled, so the fallback render shows
/// something architecturally legible out of the box. Used by the per-node
/// kind picker and by the "+ New" menu in the Generators tab via
/// [`super::construct::make_default_for_kind`].
///
/// The grammar, not the catalogue entry's tree: that roots on a foundation
/// plinth with the grammar beneath it, and its ROOT's kind made "Shape
/// grammar" in the kind picker a Box (#1721).
pub(super) fn default_shape_kind() -> GeneratorKind {
    crate::catalogue::items::ancient::villa::build_kind()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quat_close(a: [f32; 4], b: [f32; 4]) -> bool {
        let qa = bevy::math::Quat::from_array(a);
        let qb = bevy::math::Quat::from_array(b);
        qa.angle_between(qb) < 1e-4
    }

    #[test]
    fn typing_yaw_45_is_a_pure_y_rotation() {
        let q = ypr_degrees_to_quat([45.0, 0.0, 0.0]);
        let expected = bevy::math::Quat::from_rotation_y(45f32.to_radians()).to_array();
        assert!(quat_close(q, expected), "{q:?} vs {expected:?}");
    }

    #[test]
    fn euler_round_trip_is_stable_for_composite_rotations() {
        // A rotation touching all three axes (pitch well below the ±90°
        // fold): quat → degrees → quat must return the same rotation, and
        // a second pass must return the same DISPLAYED angles - the
        // stateless per-frame re-derivation the row relies on.
        let original = bevy::math::Quat::from_euler(
            bevy::math::EulerRot::YXZ,
            35f32.to_radians(),
            -20f32.to_radians(),
            110f32.to_radians(),
        )
        .to_array();
        let ypr = quat_to_ypr_degrees(original);
        let back = ypr_degrees_to_quat(ypr);
        assert!(quat_close(original, back));
        let ypr2 = quat_to_ypr_degrees(back);
        for (a, b) in ypr.iter().zip(ypr2.iter()) {
            assert!((a - b).abs() < 1e-2, "{ypr:?} vs {ypr2:?}");
        }
    }

    #[test]
    fn identity_quat_reads_as_all_zero_degrees() {
        let ypr = quat_to_ypr_degrees([0.0, 0.0, 0.0, 1.0]);
        for a in ypr {
            assert!(a.abs() < 1e-4);
        }
    }
}

// ---------------------------------------------------------------------------
// Deferred-commit text rows (#1238 f77 / f80 / f85)
// ---------------------------------------------------------------------------

/// A text field whose draft lives in egui temp memory until the user is
/// finished with it.
///
/// Three of this tranche's findings are ONE bug written three times: a
/// field whose buffer is regenerated from the record on every frame and
/// written back on every `.changed()`. Whatever the user types that the
/// record cannot represent is erased on the next frame, before they can
/// finish typing it:
///
/// * the Shape forge's comma-separated "Turned terminals" list filtered
///   out the empty entry a trailing comma produces, so the comma vanished
///   as it was typed and the multi-id feature was unreachable except by
///   paste;
/// * the particle Seed could not be CLEARED and retyped, because an empty
///   field does not parse and the old number came straight back;
/// * a Shape material rename committed per keystroke - flashing the
///   building grey through every intermediate name, silently reverting an
///   empty or colliding draft, and re-sorting the row out from under the
///   cursor mid-word.
///
/// The road editor's "Layout seed" row already had the answer (#885). This
/// is that pattern promoted so the three surfaces cannot drift apart:
/// hold the draft, re-sync it when the record changes underneath (undo,
/// dice, a remote edit), tint it while it is not committable, and commit
/// on `lost_focus()`.
#[derive(Clone)]
pub(super) struct TextDraft {
    text: String,
    /// The record value the draft was last synced from. A change here
    /// means something OTHER than typing moved the record, so the draft is
    /// stale and must be replaced rather than fought.
    synced_to: String,
}

/// What a [`text_draft_row`] did this frame.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct DraftOutcome {
    /// The committed text, present exactly on the frame focus was lost
    /// with a value that differs from the record's.
    pub committed: Option<String>,
    /// The live draft, for a caller that wants to validate as it is typed.
    pub draft: String,
}

/// Draw a deferred-commit text field. `current` is the record's value;
/// `refusal` is asked about the live draft each frame and, when it answers,
/// tints the field, shows the reason inline, and blocks the commit.
///
/// `id_salt` must be unique per edited value - a shared salt would let two
/// rows fight over one draft.
pub(super) fn text_draft_row(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    current: &str,
    width: f32,
    hover: &str,
    refusal: impl Fn(&str) -> Option<String>,
) -> DraftOutcome {
    let id = ui.id().with(id_salt);
    let mut state = ui
        .data_mut(|d| d.get_temp::<TextDraft>(id))
        .unwrap_or_else(|| TextDraft {
            text: current.to_string(),
            synced_to: current.to_string(),
        });
    if state.synced_to != current {
        state.text = current.to_string();
        state.synced_to = current.to_string();
    }

    // A draft lives in egui's temp memory and never reaches a resource, so
    // the font detector's ECS arms cannot see it - which is exactly the
    // case #1262 f359 is about: text you are typing rendering as boxes
    // until you commit it.
    crate::ui::fonts::note_drawn_text(ui.ctx(), &state.text);

    let refused = refusal(&state.text);
    let refused_colour = refused
        .is_some()
        .then(|| crate::ui::theme::current(ui.ctx()).status.error);
    let response = crate::ui::affordances::text_edit(
        ui,
        egui::TextEdit::singleline(&mut state.text)
            .desired_width(width)
            .text_color_opt(refused_colour),
    )
    .on_hover_text(hover);
    if let Some(reason) = &refused {
        ui.label(
            egui::RichText::new(reason.clone())
                .small()
                .color(crate::ui::theme::current(ui.ctx()).status.warn),
        );
    }

    let mut outcome = DraftOutcome {
        committed: None,
        draft: state.text.clone(),
    };
    if response.lost_focus() && refused.is_none() && state.text != state.synced_to {
        outcome.committed = Some(state.text.clone());
        state.synced_to = state.text.clone();
    }
    ui.data_mut(|d| d.insert_temp(id, state));
    outcome
}

/// The width of a text field that shows any `u64` whole (#1505): twenty of
/// the widest digit in the font a [`egui::TextEdit`] draws with - `u64::MAX`
/// has twenty - and the field's margins. A seed is typed and read as the
/// whole number it is, and nearly half of all seeds have twenty digits: at
/// 150 points the last of them was cut off, so the field showed another
/// number than the one it held.
pub(super) fn u64_field_width(ui: &egui::Ui) -> f32 {
    /// The most digits a `u64` has.
    const DIGITS: usize = 20;
    /// A `TextEdit`'s margin on either side of its text (its default,
    /// `Margin::symmetric(4, 2)`), and room past the text's end for the
    /// cursor.
    const MARGIN: f32 = 4.0;
    const CURSOR: f32 = 2.0;
    let font = egui::FontSelection::default().resolve(ui.style());
    let widest = ui.fonts_mut(|fonts| {
        ('0'..='9')
            .map(|digit| {
                fonts
                    .layout_no_wrap(
                        digit.to_string().repeat(DIGITS),
                        font.clone(),
                        egui::Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
            })
            .fold(0.0, f32::max)
    });
    (widest + 2.0 * MARGIN + CURSOR).ceil()
}

/// Where a text field and the text in it are drawn, for a test that a
/// field shows what it holds whole (#1505).
#[cfg(test)]
pub(super) mod text_probe {
    use crate::ui::headless::Headless as _;
    use bevy_egui::egui;

    /// The bounds of the text field that holds `text`, and of the text as
    /// it is laid out in it, drawn by `draw` in the app's own fonts - as
    /// AccessKit tells a screen reader. The painter clips the text to the
    /// field, less the field's margin.
    pub(in crate::ui::room) fn drawn(
        text: &str,
        draw: impl Fn(&mut egui::Ui),
    ) -> (egui::accesskit::Rect, egui::accesskit::Rect) {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ctx.set_fonts(crate::ui::fonts::build_font_definitions(None));
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1200.0));
        let mut drawn = None;
        // Fonts set before a pass land at the next, so the second is read.
        for _ in 0..2 {
            let output = ctx.run_headless(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                &draw,
            );
            let update = output
                .platform_output
                .accesskit_update
                .expect("AccessKit is on");
            let bounds = |role| {
                update
                    .nodes
                    .iter()
                    .find(|(_, node)| node.role() == role && node.value() == Some(text))
                    .and_then(|(_, node)| node.bounds())
            };
            drawn = bounds(egui::accesskit::Role::TextInput)
                .zip(bounds(egui::accesskit::Role::TextRun));
        }
        drawn.unwrap_or_else(|| panic!("no text field holding {text}"))
    }

    /// Whether the text drawn at `text` in the field at `field` is shown
    /// whole: its right end no nearer the field's right edge than its left
    /// end is to the field's left - the margin the painter keeps clear on
    /// either side - less the point the painter's clip is widened by.
    pub(in crate::ui::room) fn shown_whole(
        field: egui::accesskit::Rect,
        text: egui::accesskit::Rect,
    ) -> bool {
        let margin = text.x0 - field.x0;
        margin > 0.0 && text.x1 <= field.x1 - margin + 1.0
    }

    /// A pointer event of the primary button at `pos`.
    pub(in crate::ui::room) fn button(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// A key going down or up.
    pub(in crate::ui::room) fn key(
        key: egui::Key,
        pressed: bool,
        modifiers: egui::Modifiers,
    ) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    /// What the one text field `draw` draws did over a run of frames.
    pub(in crate::ui::room) struct Typed {
        /// The text the field shows after the last frame.
        pub(in crate::ui::room) shown: Option<String>,
        /// Whether the field held the keyboard at any frame.
        pub(in crate::ui::room) focused: bool,
    }

    /// Draw `draw` alone for `frames` frames, giving each frame the input
    /// `input` makes of the frame's number and the centre of the text field
    /// it draws - found on the first frame through AccessKit, as a person
    /// finds it by eye.
    pub(in crate::ui::room) fn typed(
        frames: usize,
        mut draw: impl FnMut(&mut egui::Ui),
        input: impl Fn(usize, egui::Pos2) -> Vec<egui::Event>,
    ) -> Typed {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut typed = Typed {
            shown: None,
            focused: false,
        };
        let mut field = None;
        for frame in 0..frames {
            let events = field.map(|at| input(frame, at)).unwrap_or_default();
            let output = ctx.run_headless(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                &mut draw,
            );
            let Some(update) = output.platform_output.accesskit_update.as_ref() else {
                continue;
            };
            let Some((id, node)) = update
                .nodes
                .iter()
                .find(|(_, node)| node.role() == egui::accesskit::Role::TextInput)
            else {
                continue;
            };
            if field.is_none() {
                field = node.bounds().map(|b| {
                    egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
                });
            }
            typed.shown = node.value().map(str::to_owned);
            typed.focused |= update.focus == *id;
        }
        assert!(field.is_some(), "no text field drawn");
        typed
    }
}

#[cfg(test)]
mod u64_row_tests {
    use super::text_probe::{button, drawn, key, shown_whole, typed};
    use super::*;

    /// #1513: a seed row's number is an edit like any other - typed over
    /// and applied with Enter, it writes the seed and marks the record
    /// dirty, the path the recompile, the broadcast and the undo history
    /// all ride.
    #[test]
    fn a_seed_typed_into_its_row_is_written_and_marks_the_record_dirty() {
        let (mut seed, mut dirty) = (42_u64, false);
        let drew = typed(
            6,
            |ui| u64_row(ui, "Seed", 0, &mut seed, &mut dirty),
            |frame, field| match frame {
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
            },
        );
        assert!(
            drew.focused,
            "fixture: the click gave the field the keyboard"
        );
        assert_eq!(seed, 7);
        assert!(dirty, "a number edit is an edit");
        assert_eq!(drew.shown.as_deref(), Some("7"));
    }

    /// #1513: a seed is shown and kept as the whole 64-bit number it is.
    /// 2^53 + 1 is the first a drag number, which carries its value as an
    /// `f64`, cannot hold: it showed 2^53, and a click in and out wrote that
    /// into the record while saying nothing had changed. Clicked into and
    /// away from, the number is shown and kept to the last digit, and
    /// nothing is marked dirty.
    #[test]
    fn a_64_bit_seed_survives_a_click_in_and_out_of_its_row() {
        let exact = (1_u64 << 53) + 1;
        let (mut seed, mut dirty) = (exact, false);
        let empty = egui::pos2(700.0, 500.0);
        let drew = typed(
            7,
            |ui| u64_row(ui, "Seed", 0, &mut seed, &mut dirty),
            |frame, field| match frame {
                1 => vec![egui::Event::PointerMoved(field), button(field, true)],
                2 => vec![button(field, false)],
                4 => vec![egui::Event::PointerMoved(empty), button(empty, true)],
                5 => vec![button(empty, false)],
                _ => Vec::new(),
            },
        );
        assert!(
            drew.focused,
            "fixture: the click gave the field the keyboard"
        );
        assert_eq!(seed, exact);
        assert!(!dirty, "a click in and out is no edit");
        assert_eq!(drew.shown, Some(exact.to_string()));
    }

    /// #1513, the review's case: a seed typed into one item's row and left
    /// unapplied when another item is chosen goes into no item - not the
    /// other one, though the two hold the same seed and its field is drawn
    /// in the same place on the frame the first lets go of the keyboard,
    /// and not the first, whose row shows its own seed when it comes back.
    #[test]
    fn a_seed_left_unapplied_goes_into_no_item() {
        let (mut seeds, mut dirty) = ([5_u64, 5], false);
        let frame = std::cell::Cell::new(0_usize);
        let empty = egui::pos2(700.0, 500.0);
        let drew = typed(
            9,
            |ui| {
                // Item 0, then item 1 for frames 4 to 6, then item 0 again.
                let item = usize::from((4..7).contains(&frame.get()));
                frame.set(frame.get() + 1);
                u64_row(ui, "Seed", item, &mut seeds[item], &mut dirty);
            },
            |frame, field| match frame {
                1 => vec![egui::Event::PointerMoved(field), button(field, true)],
                2 => vec![button(field, false)],
                3 => vec![egui::Event::Text("123".to_owned())],
                4 => vec![egui::Event::PointerMoved(empty), button(empty, true)],
                5 => vec![button(empty, false)],
                _ => Vec::new(),
            },
        );
        assert!(
            drew.focused,
            "fixture: the click gave the field the keyboard"
        );
        assert_eq!(seeds, [5, 5], "a seed nobody applied was written");
        assert!(!dirty);
        assert_eq!(
            drew.shown.as_deref(),
            Some("5"),
            "the row shows a draft as its seed"
        );
    }

    /// #1513: a seed row shows its seed to the last of its twenty digits.
    #[test]
    fn a_twenty_digit_seed_is_shown_whole_in_its_row() {
        let widest = u64::MAX;
        let (field, text) = drawn(&widest.to_string(), |ui| {
            let mut seed = widest;
            u64_row(ui, "Seed", 0, &mut seed, &mut false);
        });
        assert!(
            shown_whole(field, text),
            "the text {text:?} runs past its field {field:?}"
        );
    }
}

#[cfg(test)]
mod colour_space_tests {
    use bevy_egui::egui;

    /// #1249 f58, as arithmetic. The picker is a linear-space widget and
    /// the world reads the same numbers as sRGB, so the swatch showed a
    /// mid-grey where the world would render 0.21 - noticeably darker and
    /// more saturated than what was picked, on every colour on the
    /// Environment tab.
    #[test]
    fn a_mid_grey_swatch_is_a_mid_grey_number() {
        // What the widget is handed for a stored mid-grey.
        let linear = egui::ecolor::linear_from_gamma(0.5);
        assert!(
            linear < 0.25,
            "sRGB 0.5 is about 0.21 linear - if this is 0.5 the two spaces \
             have stopped differing and the whole conversion is moot"
        );
        // And the round trip is what keeps every existing record meaning
        // exactly what it meant before: the conversion changes the swatch,
        // never the stored value.
        for stored in [0.0f32, 0.04, 0.18, 0.5, 0.73, 1.0] {
            let round_tripped =
                egui::ecolor::gamma_from_linear(egui::ecolor::linear_from_gamma(stored));
            assert!(
                (round_tripped - stored).abs() < 1e-4,
                "{stored} came back as {round_tripped}"
            );
        }
    }

    /// Every colour picker in the editor goes through the shared helper -
    /// a twenty-fifth that called egui directly would be a twenty-fifth
    /// swatch telling a different story, which is exactly what
    /// `detail.rs`'s road-appearance row was.
    #[test]
    fn no_editor_surface_calls_the_linear_colour_widget_directly() {
        use crate::ui::fonts::glyph_coverage_tests::non_test_source;

        // The control. This scan now cuts test source (see below), and a
        // cut that went one line too far would leave it walking real
        // files and finding nothing, forever.
        assert!(
            non_test_source("fn f() { ui.color_edit_button_rgb(&mut c); }\n#[cfg(test)]\nmod t {}")
                .contains("color_edit_button_rgb")
        );
        assert!(
            !non_test_source("#[cfg(test)]\nmod t { ui.color_edit_button_rgb(&mut c); }")
                .contains("color_edit_button_rgb")
        );

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut offenders = Vec::new();
        let mut walk = vec![root];
        while let Some(dir) = walk.pop() {
            for entry in std::fs::read_dir(&dir).expect("src/ui is readable") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    walk.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                // The helper itself is the one legitimate caller.
                if path.ends_with("ui/room/widgets.rs") {
                    continue;
                }
                let src = std::fs::read_to_string(&path).expect("readable");
                // Test source is not an editor surface. This scan matches
                // raw text, so any test or scan that merely NAMES the
                // banned method is an offender by its own rule - which is
                // what happened the first time another scan quoted it as
                // a control (#1264). Shared with the `ui::fonts` scans
                // rather than copied, so the two cannot drift.
                let src = crate::ui::fonts::glyph_coverage_tests::non_test_source(&src);
                if src.contains("color_edit_button_rgb") {
                    offenders.push(path.display().to_string());
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "these files edit a stored sRGB colour through egui's LINEAR widget: \
             {offenders:?} - route them through `widgets::edit_srgb_rgb`"
        );
    }
}

#[cfg(test)]
mod held_picker_tests {
    use super::*;
    use crate::ui::headless::Headless as _;
    use egui::accesskit::{Action, ActionData, ActionRequest, NodeId, Role, TreeId};

    fn act(target: NodeId, action: Action, data: Option<ActionData>) -> egui::Event {
        egui::Event::AccessKitActionRequest(ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: target,
            data,
        })
    }

    /// `draw`'s one colour well clicked open, then twenty frames with no
    /// other input - or, with `red`, one frame setting the open picker's R
    /// field to it: how many frames reported a change.
    fn held(red: Option<f64>, mut draw: impl FnMut(&mut egui::Ui) -> bool) -> usize {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let frame = |events, draw: &mut dyn FnMut(&mut egui::Ui) -> bool| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 800.0),
                )),
                events,
                ..Default::default()
            };
            let mut changed = false;
            let output = ctx.run_headless(input, |ui| changed |= draw(ui));
            let nodes = output
                .platform_output
                .accesskit_update
                .expect("accesskit was enabled")
                .nodes;
            (changed, nodes)
        };
        let (_, nodes) = frame(Vec::new(), &mut draw);
        let well = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::ColorWell)
            .map(|(id, _)| *id)
            .expect("a colour well");
        let mut events = vec![act(well, Action::Click, None)];
        let mut frames = 0;
        for index in 0..20 {
            let (changed, nodes) = frame(std::mem::take(&mut events), &mut draw);
            frames += usize::from(changed);
            if let Some(red) = red
                && index == 2
            {
                let field = nodes
                    .iter()
                    .find(|(_, n)| {
                        n.role() == Role::SpinButton
                            && n.value().is_some_and(|v| v.starts_with("R "))
                    })
                    .map(|(id, _)| *id)
                    .expect("the open picker draws its R field");
                let set = act(field, Action::SetValue, Some(ActionData::NumericValue(red)));
                let (changed, _) = frame(vec![set], &mut draw);
                return frames + usize::from(changed);
            }
        }
        frames
    }

    /// Forty-three colours as a record keeps them, on the wire's grid: a
    /// spread over the cube and three a material carries. (Off the grid, a
    /// channel a hair either side of a half step - 0.65625 - can round to
    /// the next integer from a float's last bits.)
    fn colours() -> Vec<[f32; 3]> {
        let mut colours: Vec<_> = (0..40u32)
            .map(|i| {
                let channel = |k: u32| ((i * k + 7) % 97) as f32 / 96.0;
                Fp3([channel(13), channel(29), channel(61)]).on_wire().0
            })
            .collect();
        colours.extend([[0.92, 0.5, 0.07], [0.56, 0.28, 0.18], [0.76, 0.73, 0.67]]);
        colours
    }

    /// **A colour picker held open writes nothing** (#1907), for every
    /// colour helper the editor draws: clicked open and held for twenty
    /// frames with nothing touched, none reports a change and every stored
    /// colour keeps its bits. egui's picker reports its HSV round trip as a
    /// change, and before the fix the linear button (the grass's colours)
    /// took it at its word on 21 of these 43 colours, on the first frame,
    /// moving each by a float's last bits, and the RGBA picker (fog, sun
    /// glow, particle colours) on one, on all twenty frames. The sRGB
    /// helpers reported none either way and are held to it.
    #[test]
    fn a_colour_picker_held_open_reports_nothing_and_keeps_its_bits() {
        let mut reported = Vec::new();
        for start in colours() {
            let mut srgb = Fp3(start);
            let frames = held(None, |ui| {
                let mut dirty = false;
                let _ = color_picker(ui, "c", &mut srgb, &mut dirty);
                dirty
            });
            if frames > 0 || srgb.0 != start {
                reported.push(format!("color_picker {start:?}: {frames}, {:?}", srgb.0));
            }
            let rgba_start = [start[0], start[1], start[2], 0.6];
            let mut rgba = Fp4(rgba_start);
            let frames = held(None, |ui| {
                let mut dirty = false;
                let _ = color_picker_rgba(ui, "c", &mut rgba, &mut dirty);
                dirty
            });
            if frames > 0 || rgba.0 != rgba_start {
                reported.push(format!(
                    "color_picker_rgba {start:?}: {frames}, {:?}",
                    rgba.0
                ));
            }
            let mut linear = Fp3(start);
            let frames = held(None, |ui| {
                let mut dirty = false;
                let _ = linear_color_button(ui, &mut linear, &mut dirty);
                dirty
            });
            if frames > 0 || linear.0 != start {
                reported.push(format!(
                    "linear_color_button {start:?}: {frames}, {:?}",
                    linear.0
                ));
            }
            let mut raw = start;
            let frames = held(None, |ui| edit_srgb_rgb(ui, &mut raw).changed());
            if frames > 0 || raw != start {
                reported.push(format!("edit_srgb_rgb {start:?}: {frames}, {raw:?}"));
            }
        }
        assert!(
            reported.is_empty(),
            "{} held pickers reported a change or moved a colour: {reported:#?}",
            reported.len()
        );
    }

    /// **A picked colour still lands, on its frame** (#1907): the linear
    /// button's and the RGBA picker's red channel set through the open
    /// picker's own R field marks the value dirty and moves it.
    #[test]
    fn a_colour_picked_marks_it_dirty() {
        let start = [0.56, 0.28, 0.18];
        let mut linear = Fp3(start);
        let frames = held(Some(10.0), |ui| {
            let mut dirty = false;
            let _ = linear_color_button(ui, &mut linear, &mut dirty);
            dirty
        });
        assert_eq!(frames, 1, "the linear button's pick");
        assert_ne!(
            linear.0[0], start[0],
            "the linear button's red did not move"
        );
        let mut rgba = Fp4([start[0], start[1], start[2], 0.6]);
        let frames = held(Some(10.0), |ui| {
            let mut dirty = false;
            let _ = color_picker_rgba(ui, "c", &mut rgba, &mut dirty);
            dirty
        });
        assert_eq!(frames, 1, "the RGBA picker's pick");
        assert_ne!(rgba.0[0], start[0], "the RGBA picker's red did not move");
    }
}

#[cfg(test)]
mod forward_compat_tests {
    /// #1251: four hand-written spellings of "this came from a newer build"
    /// existed across the room editor - the asset-reference editor's, the
    /// Sign source picker's, #1119's terrain-algorithm line, and whatever
    /// the next forward-compat arm was going to invent. They are one helper
    /// now, and this is what keeps a fifth from being written beside it.
    #[test]
    fn only_one_place_says_authored_by_a_newer_version() {
        // The room editor's own surface. `ui::inventory`'s
        // `UNREADABLE_ITEM_TAG` says something adjacent and deliberately
        // different (#1207): an item this build cannot decode has nothing
        // to "pick above", and its sentence has to name the stash it is
        // blocking instead.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui/room");
        let mut offenders = Vec::new();
        let mut walk = vec![root];
        while let Some(dir) = walk.pop() {
            for entry in std::fs::read_dir(&dir).expect("src is readable") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    walk.push(path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let src = std::fs::read_to_string(&path).expect("readable");
                // The helper itself is allowed to say it; nobody else is.
                if path.ends_with("ui/room/widgets.rs") {
                    continue;
                }
                if src.contains("authored by a newer") || src.contains("from a newer version of") {
                    offenders.push(path.display().to_string());
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "these files spell the forward-compat sentence themselves instead of \
             calling `unrecognised_value_line`: {offenders:?}"
        );
    }
}

#[cfg(test)]
mod draft_tests {
    use super::*;
    use crate::ui::headless::Headless as _;

    /// #1238 f77. Sequence: type "Column, Silo" into Turned terminals. The
    /// buffer was regenerated from the record every frame and re-parsed on
    /// every change, so the trailing comma produced an empty entry, the
    /// empty was filtered, and the comma was gone before the second name
    /// could be started. Only a paste of the whole string worked.
    #[test]
    fn a_draft_survives_a_state_the_record_cannot_hold() {
        let ctx = egui::Context::default();
        let typed = ["Column", "Column,", "Column, ", "Column, Silo"];
        let mut seen = Vec::new();
        for (frame, text) in typed.iter().enumerate() {
            let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                // The record still says "Column" the whole way through -
                // nothing is committed until focus is lost.
                let out = text_draft_row(ui, "terminals", "Column", 100.0, "", |_| None);
                seen.push(out.draft.clone());
                // Simulate the keystroke by writing the draft back, which
                // is what the TextEdit itself does.
                let id = ui.id().with("terminals");
                ui.data_mut(|d| {
                    d.insert_temp(
                        id,
                        TextDraft {
                            text: (*text).to_string(),
                            synced_to: "Column".to_string(),
                        },
                    );
                });
            });
            assert!(frame < typed.len());
        }
        assert_eq!(
            seen.last().map(String::as_str),
            Some("Column, "),
            "the draft carried the trailing comma and space across frames"
        );
    }

    /// A record value that changes underneath the draft - undo, the dice
    /// button, a peer edit - replaces it rather than being fought.
    #[test]
    fn a_record_change_underneath_replaces_the_draft() {
        let ctx = egui::Context::default();
        let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
            let out = text_draft_row(ui, "seed", "1234", 100.0, "", |_| None);
            assert_eq!(out.draft, "1234");
        });
        let mut after = String::new();
        let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
            after = text_draft_row(ui, "seed", "9999", 100.0, "", |_| None).draft;
        });
        assert_eq!(after, "9999");
    }

    /// A refused draft is SHOWN as refused, not silently reverted - which
    /// was indistinguishable from a dead widget (#1238 f80).
    #[test]
    fn a_refused_draft_is_kept_and_explained() {
        let ctx = egui::Context::default();
        let mut refused_text = String::new();
        let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
            let id = ui.id().with("slot");
            ui.data_mut(|d| {
                d.insert_temp(
                    id,
                    TextDraft {
                        text: String::new(),
                        synced_to: "Slot0".to_string(),
                    },
                );
            });
            let out = text_draft_row(ui, "slot", "Slot0", 100.0, "", |draft| {
                crate::ui::confirm::validate_new_key(draft, "Slot0", |_| false).err()
            });
            refused_text = out.draft;
            assert!(out.committed.is_none(), "a refused draft never commits");
        });
        assert_eq!(refused_text, "", "the draft is kept so it can be corrected");
    }

    /// #1505: a draft row as wide as [`u64_field_width`] - a particle
    /// system's seed is one - shows the largest `u64` to its last digit, in
    /// the app's own fonts; at the 150 points it had, the last was cut off.
    #[test]
    fn a_u64_draft_row_shows_the_largest_seed_whole() {
        use super::text_probe::{drawn, shown_whole};
        let widest = u64::MAX.to_string();
        let (field, text) = drawn(&widest, |ui| {
            let width = u64_field_width(ui);
            text_draft_row(ui, "seed", &widest, width, "", |_| None);
        });
        assert!(
            shown_whole(field, text),
            "the text {text:?} runs past its field {field:?}"
        );
    }
}

#[cfg(test)]
mod range_tests {

    /// #1238 f90. Sequence: set particle lifetime min 20, max 2. All four
    /// paired sliders in the editor were independent, and what happened to
    /// an inverted pair afterwards was three different things: particles
    /// clamp the max UP to the min (losing the typed max), road lots SWAP
    /// (preserving both), and splat rules - which have no `Sanitize` impl
    /// at all - are never corrected and never flagged. Clamping at the
    /// widget means no sanitiser has to guess.
    ///
    /// The bounds are computed here exactly as `fp_range_sliders` computes
    /// them, because what is being pinned is the ARITHMETIC: reading the
    /// partner before either drag, and clamping each partner into the
    /// pair's own outer range so a record already inverted by a hand edit
    /// still yields a usable slider.
    #[test]
    fn neither_half_of_a_pair_can_cross_the_other() {
        let (lo, hi) = (0.01_f32, 30.0_f32);
        for (min, max) in [(1.0_f32, 5.0_f32), (5.0, 5.0), (20.0, 2.0)] {
            let min_hi = max.clamp(lo, hi);
            let max_lo = min.clamp(lo, hi);
            assert!(min_hi <= hi && min_hi >= lo, "min slider's top is in range");
            assert!(
                max_lo >= lo && max_lo <= hi,
                "max slider's bottom is in range"
            );
            // Dragging the min slider to its own top lands exactly on the
            // max - the pair can meet but never cross.
            assert!(min_hi <= max.max(lo));
            // …and the same from the other side.
            assert!(max_lo >= min.min(hi));
        }
    }

    /// A new part or item named at the cap (#1717): each key the helper
    /// gives it is one the sanitiser keeps, so a world or a stash holding
    /// the name, then `_1`, takes `_2` - none cut back onto another.
    #[test]
    fn a_unique_key_at_the_cap_leaves_its_suffix_room() {
        let cap = crate::pds::limits::MAX_GENERATOR_NAME_CHARS;
        let name = "k".repeat(cap);
        let mut map = std::collections::HashMap::from([(name.clone(), 0)]);
        for n in 1..=2 {
            let key = super::unique_key(&map, &name);
            assert_eq!(key.chars().count(), cap);
            assert!(key.ends_with(&format!("_{n}")));
            map.insert(key, n);
        }
        assert!(crate::pds::sanitize::names::sanitize_keys(&mut map, cap).is_empty());
        assert_eq!(map.len(), 3, "three keys, three entries");
        assert_eq!(
            super::unique_key(&map, "lamp"),
            "lamp",
            "a free short name is itself"
        );
    }
}
