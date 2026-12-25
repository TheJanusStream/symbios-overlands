//! Sign-generator detail panel: source picker, panel size, the
//! `StandardMaterial` toggles, and the alpha-mode picker. How the image
//! sits on the panel lives in the shared material section (#964), not in a
//! sign-only UV vocabulary. [`draw_sign_source`] is also reused by the
//! particle texture editor.

use bevy_egui::egui;

use crate::pds::{AlphaModeKind, Fp, Fp2, SignSource, SovereignMaterialSettings};

use super::super::widgets::fp_slider;

/// Editor for the [`crate::pds::GeneratorKind::Sign`] panel: source picker,
/// panel size, the StandardMaterial toggles (double_sided / unlit /
/// alpha_mode), and the shared material section - which is also where the
/// image's scale / offset / rotation live since #964.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_generator_sign(
    ui: &mut egui::Ui,
    source: &mut SignSource,
    size: &mut Fp2,
    material: &mut SovereignMaterialSettings,
    double_sided: &mut bool,
    alpha_mode: &mut AlphaModeKind,
    unlit: &mut bool,
    texture_filter: &mut crate::pds::TextureFilter,
    salt: &str,
    dirty: &mut bool,
    assets: &mut super::super::assets::AssetPanel<'_>,
) {
    let filter = crate::world_builder::image_cache::SamplerFilter::from_record(texture_filter);
    // Its image's status is not drawn here: the panel draws it under the
    // Sign's folded section, where a broken picture is seen at once (#1632).
    draw_sign_source(ui, source, salt, dirty, filter, false, assets);
    // Sampler filter for the fetched image (#663): Nearest keeps
    // pixel-art signage crisp; Linear (default) smooths photos.
    super::particles::draw_texture_filter(ui, texture_filter, salt, dirty);
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("Panel size X/Z:");
        let mut v = size.0;
        let mut changed = false;
        for axis in v.iter_mut() {
            changed |= ui
                .add(crate::ui::num::drag(axis).speed(0.1).range(0.01..=100.0))
                .changed();
        }
        if changed {
            *size = Fp2(v);
            *dirty = true;
        }
    });

    ui.add_space(4.0);
    if ui.checkbox(double_sided, "Double-sided").changed() {
        *dirty = true;
    }
    if ui.checkbox(unlit, "Unlit").changed() {
        *dirty = true;
    }

    draw_alpha_mode(ui, alpha_mode, salt, dirty);

    ui.add_space(2.0);
    egui::CollapsingHeader::new("Material")
        .id_salt(format!("{}_sign_mat", salt))
        .default_open(false)
        .show(ui, |ui| {
            // Sign panels paint the loaded image into `base_color_texture`
            // and use the universal material's PBR knobs (tint /
            // emission / roughness / metallic) on top. The procedural
            // texture slot is intentionally hidden - the Sign's source
            // already supplies the texture.
            super::super::widgets::color_picker(ui, "Tint", &mut material.base_color, dirty);
            super::super::widgets::color_picker(
                ui,
                "Emission",
                &mut material.emission_color,
                dirty,
            );
            fp_slider(
                ui,
                "Emission strength",
                &mut material.emission_strength,
                0.0,
                20.0,
                dirty,
            );
            fp_slider(ui, "Roughness", &mut material.roughness, 0.0, 1.0, dirty);
            fp_slider(ui, "Metallic", &mut material.metallic, 0.0, 1.0, dirty);
            // Where the image sits on the panel (#964) - the same three
            // knobs every other surface uses. Sign images upload
            // clamp-to-edge, so a scale above 1 crops the image into the
            // panel's near corner and stretches its border across the rest;
            // it never tiles.
            ui.add(egui::Label::new(
                egui::RichText::new(
                    "Image placement - scale 1 spans the panel; above 1 \
                     crops toward the near corner (the image never tiles).",
                )
                .small()
                .color(crate::ui::theme::current(ui.ctx()).text_weak),
            ));
            fp_slider(
                ui,
                "UV scale (spans)",
                &mut material.uv_scale,
                0.05,
                10.0,
                dirty,
            );
            super::super::material::draw_uv_transform_rows(ui, material, "spans", dirty);
        });
}

/// Source-variant picker for a Sign generator. Combo box selects the
/// variant (words / URL / atproto_blob / did_pfp); the per-variant payload
/// fields render below. Switching variants reseeds the payload from the
/// previous variant where possible (e.g. URL → did_pfp keeps the URL
/// in the URL field if the user switches back) - implemented by
/// only overwriting when the variant truly changes.
pub(super) fn draw_sign_source(
    ui: &mut egui::Ui,
    source: &mut SignSource,
    salt: &str,
    dirty: &mut bool,
    // The sampler filter this slot fetches at: the same URL at Linear and
    // at Nearest are two GPU images and two cache entries, so a panel must
    // ask about the one it is actually showing (#1246 f342).
    filter: crate::world_builder::image_cache::SamplerFilter,
    // Whether to draw the image's status under the source ([`draw_sign_status`]):
    // a particle texture's does; a Sign's is drawn by the node panel, out of
    // its folded section (#1632).
    status: bool,
    assets: &mut super::super::assets::AssetPanel<'_>,
) {
    let current = match source {
        SignSource::Url { .. } => "URL",
        SignSource::AtprotoBlob { .. } => "ATProto blob",
        SignSource::DidPfp { .. } => "DID profile picture",
        SignSource::WorldBanner => super::super::widgets::WORLD_BANNER,
        SignSource::Text(_) => super::super::words::WORDS,
        SignSource::Unknown => "Unknown",
    };

    ui.horizontal(|ui| {
        ui.label("Source:");
        egui::ComboBox::from_id_salt(format!("{}_sign_source", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                // Not for a particle's picture (`status`): words on a spark.
                let words = super::super::words::WORDS;
                if !status
                    && ui.selectable_label(current == words, words).clicked()
                    && !matches!(source, SignSource::Text(_))
                {
                    *source = SignSource::Text(Default::default());
                    *dirty = true;
                }
                if ui.selectable_label(current == "URL", "URL").clicked()
                    && !matches!(source, SignSource::Url { .. })
                {
                    *source = SignSource::Url { url: String::new() };
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "ATProto blob", "ATProto blob")
                    .clicked()
                    && !matches!(source, SignSource::AtprotoBlob { .. })
                {
                    *source = SignSource::AtprotoBlob {
                        did: String::new(),
                        cid: String::new(),
                    };
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "DID profile picture", "DID profile picture")
                    .clicked()
                    && !matches!(source, SignSource::DidPfp { .. })
                {
                    *source = SignSource::DidPfp { did: String::new() };
                    *dirty = true;
                }
                if ui
                    .selectable_label(
                        current == super::super::widgets::WORLD_BANNER,
                        super::super::widgets::WORLD_BANNER,
                    )
                    .clicked()
                    && !matches!(source, SignSource::WorldBanner)
                {
                    *source = SignSource::WorldBanner;
                    *dirty = true;
                }
            });
    });

    match source {
        SignSource::Url { url } => {
            // A deferred-commit row with the refusal rule as its closure
            // (#1248 f79 / f340). The field used to be a bare `TextEdit`
            // writing every keystroke into the record, and the editor's own
            // debounce sanitize ran `url.clear()` on anything
            // `is_fetchable_reference` refuses about a quarter second later
            // - so a pause while typing emptied the box under the cursor,
            // in the same session, with nothing said. Refusing the DRAFT
            // keeps the text and states the rule instead.
            ui.horizontal(|ui| {
                ui.label("URL:");
                let out = super::super::widgets::text_draft_row(
                    ui,
                    (salt, "sign_url"),
                    url,
                    260.0,
                    "The address of the image this panel shows. Press Enter, \
                     or click away, to apply it.",
                    crate::pds::sanitize::refusal_reason,
                );
                if let Some(committed) = out.committed {
                    *url = committed;
                    *dirty = true;
                }
            });
            super::super::widgets::caps_line(
                ui,
                &crate::world_builder::asset_failure::image_source_caps(),
            );
        }
        SignSource::AtprotoBlob { did, cid } => {
            ui.horizontal(|ui| {
                ui.label("DID:");
                if crate::ui::affordances::text_edit(
                    ui,
                    egui::TextEdit::singleline(did).hint_text("did:plc:…"),
                )
                .changed()
                {
                    *dirty = true;
                }
            });
            ui.horizontal(|ui| {
                ui.label("CID:");
                if crate::ui::affordances::text_edit(
                    ui,
                    egui::TextEdit::singleline(cid).hint_text("bafy…"),
                )
                .changed()
                {
                    *dirty = true;
                }
            });
        }
        SignSource::DidPfp { did } => {
            ui.horizontal(|ui| {
                ui.label("DID:");
                if crate::ui::affordances::text_edit(
                    ui,
                    egui::TextEdit::singleline(did).hint_text("did:plc:…"),
                )
                .changed()
                {
                    *dirty = true;
                }
            });
        }
        SignSource::WorldBanner => {
            ui.weak(super::super::widgets::WORLD_BANNER_NOTE);
        }
        SignSource::Text(words) => {
            *dirty |= super::super::words::draw_words(ui, words, (salt, "sign"));
        }
        SignSource::Unknown => {
            super::super::widgets::unrecognised_value_line(ui, "source", None);
        }
    }

    if status {
        draw_sign_status(ui, source, filter, assets);
    }
}

/// Whether a sign source's image arrived, and if not, why, with its Retry
/// (#1246 f342). A pending, a failed and a never-configured Sign used to be
/// the same brown plane: `spawn_sign_entity` builds the material with no
/// texture and only a tint, so there was nothing on the panel OR in the
/// editor to tell them apart, and the only record of a failure was a
/// console line the deployed web user never opens.
pub(super) fn draw_sign_status(
    ui: &mut egui::Ui,
    source: &SignSource,
    filter: crate::world_builder::image_cache::SamplerFilter,
    assets: &mut super::super::assets::AssetPanel<'_>,
) {
    if super::super::assets::asset_status_row(ui, assets.sign_image(source, filter), assets.now)
        && let Some(retry) = super::super::assets::AssetPanel::sign_retry(source, filter)
    {
        assets.retry(retry);
    }
}

/// Alpha-mode picker for a Sign generator. Combo selects the variant;
/// when `Mask` is selected, the cutoff slider renders below.
fn draw_alpha_mode(
    ui: &mut egui::Ui,
    alpha_mode: &mut AlphaModeKind,
    salt: &str,
    dirty: &mut bool,
) {
    let current = match alpha_mode {
        AlphaModeKind::Opaque => "Opaque",
        AlphaModeKind::Mask { .. } => "Mask",
        AlphaModeKind::Blend => "Blend",
        AlphaModeKind::Unknown => "Unknown",
    };

    ui.horizontal(|ui| {
        ui.label("Alpha mode:");
        egui::ComboBox::from_id_salt(format!("{}_alpha_mode", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current == "Opaque", "Opaque").clicked()
                    && !matches!(alpha_mode, AlphaModeKind::Opaque)
                {
                    *alpha_mode = AlphaModeKind::Opaque;
                    *dirty = true;
                }
                if ui.selectable_label(current == "Mask", "Mask").clicked()
                    && !matches!(alpha_mode, AlphaModeKind::Mask { .. })
                {
                    *alpha_mode = AlphaModeKind::Mask { cutoff: Fp(0.5) };
                    *dirty = true;
                }
                if ui.selectable_label(current == "Blend", "Blend").clicked()
                    && !matches!(alpha_mode, AlphaModeKind::Blend)
                {
                    *alpha_mode = AlphaModeKind::Blend;
                    *dirty = true;
                }
            });
    });

    if let AlphaModeKind::Mask { cutoff } = alpha_mode {
        fp_slider(ui, "Mask cutoff", cutoff, 0.0, 1.0, dirty);
    }
}
