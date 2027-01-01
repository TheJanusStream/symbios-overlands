//! Terrain tab (sub-tab of Generators) - `SovereignTerrainConfig` widgets for
//! algorithm choice, noise octaves, erosion, texture-size, and the grass the
//! ground grows (#1700, `super::grass`).

use bevy_egui::egui;

use crate::pds::{SovereignGeneratorKind, SovereignTerrainConfig};

use super::material::draw_material_forge;
use super::widgets::{drag_u32, fp_slider, kind_combo, u64_row};

pub(super) fn draw_terrain_forge(
    ui: &mut egui::Ui,
    // The node's salt, which names its seed field (#1513).
    salt: &str,
    cfg: &mut SovereignTerrainConfig,
    // What the Grass section shows of the world beyond this node (#1700);
    // `None` where there is no world to read it from.
    grass: Option<&mut super::grass::GrassPanel<'_>>,
    dirty: &mut bool,
    assets: &mut super::assets::AssetPanel<'_>,
    // Whether the ground is Berlin's own (#1642), which reads only some of
    // these fields: the rest shape the stand-in drawn when it cannot be
    // fetched (`crate::terrain::geo`), so they stay editable and say so.
    berlin: bool,
) {
    // README's second sentence tells a new user to edit the terrain
    // (#1233 f264). The path from that promise to a visible change ran
    // through a tab called Region Assets to a tree node to Octaves,
    // Persistence and Lacunarity - fractal-noise vocabulary, with no
    // hover text on any of it - while the friendlier control that already
    // exists sits above and was never pointed at.
    note(
        ui,
        if berlin {
            "This world's ground is Berlin's own: of these it reads Grid size, the Material's \
             Texture size, Tile scale and textures, and the Grass. The rest shape the stand-in \
             ground drawn while Berlin's cannot be fetched, and each section says what else its \
             fields do here. For other ground, use the Environment tab's Region source."
        } else {
            "These shape the landform in detail. For a different landscape entirely, use \"New world...\" at the top of this window."
        },
    );
    ui.add_space(4.0);

    // What a hand shapes over all of this. Only a world's own ground has the
    // tool: a terrain kept in the Inventory has no ground to click on.
    if grass.is_some() {
        egui::CollapsingHeader::new("Shape it by hand")
            .default_open(true)
            .show(ui, |ui| crate::editor_gizmo::shaping::section(ui, cfg));
    }

    egui::CollapsingHeader::new("Grid")
        .default_open(false)
        .show(ui, |ui| {
            if berlin {
                note(
                    ui,
                    "Berlin's ground spreads its Grid size points over its square and takes its \
                     heights from Berlin. Cell scale shapes only the stand-in ground. Height \
                     scale shapes it too, and while Berlin's land use cannot be fetched it sets \
                     the heights the Material's rules read.",
                );
            }
            drag_u32(ui, "Grid size", &mut cfg.grid_size, 32, 2048, dirty).on_hover_text(
                "How many points the landscape is sampled at. Higher is more detailed and slower to build.",
            );
            fp_slider(ui, "Cell scale", &mut cfg.cell_scale, 0.1, 16.0, dirty).on_hover_text(
                "Metres between those points - how far the land stretches. Bigger means a wider world with the same amount of detail.",
            );
            fp_slider(ui, "Height scale", &mut cfg.height_scale, 1.0, 500.0, dirty)
                .on_hover_text("How tall the hills are. Everything gets steeper together.");
            if let Some(over) = &mut cfg.band_height {
                fp_slider(ui, "Layers measured over", over, 1.0, 500.0, dirty).on_hover_text(
                    "The height in metres that the Material's rules count as 1. A seeded \
                     world's mountains are shapes laid over low ground, so its layers are \
                     measured over the whole land and not over its height scale.",
                );
            }
            if !berlin {
                fp_slider(ui, "Beach slope", &mut cfg.shore_slope, 0.0, 0.5, dirty).on_hover_text(
                    "How steeply the land goes into the sea at least, in metres a metre. At 0 it \
                     stays as level as it is: where that is almost level with the water, the two \
                     flicker through each other from afar.",
                );
            }
        });

    egui::CollapsingHeader::new("Algorithm")
        .default_open(false)
        .show(ui, |ui| {
            if berlin {
                // The Seed is the scene's too (`RoomScene::of`): the theme a
                // Berlin world is dressed in, which a new one re-seeds
                // (`crate::terrain::derived::seed::wanted_mark`).
                note(
                    ui,
                    "Berlin's heights are measured, not generated: this section shapes the \
                     stand-in ground. Its Seed also picks the theme Berlin's buildings, trees \
                     and street furniture are drawn in: a new Seed plants another theme's in \
                     their place, and any edits made to them go with them.",
                );
            }
            if kind_combo(ui, &mut cfg.generator_kind) {
                *dirty = true;
            }
            u64_row(ui, "Seed", salt, &mut cfg.seed, dirty);
            match cfg.generator_kind {
                SovereignGeneratorKind::FbmNoise => {
                    drag_u32(ui, "Octaves", &mut cfg.octaves, 1, 32, dirty).on_hover_text(
                        "How much fine detail: more octaves adds smaller bumps on top of the big shapes.",
                    );
                    fp_slider(ui, "Persistence", &mut cfg.persistence, 0.0, 1.0, dirty)
                        .on_hover_text(
                            "How strong those small bumps are. Low is smooth and rolling; high is rough and broken.",
                        );
                    fp_slider(ui, "Lacunarity", &mut cfg.lacunarity, 1.0, 4.0, dirty)
                        .on_hover_text(
                            "How much smaller each layer of detail is than the one before it. Higher packs finer detail in faster.",
                        );
                    fp_slider(
                        ui,
                        "Base frequency",
                        &mut cfg.base_frequency,
                        0.1,
                        32.0,
                        dirty,
                    )
                    .on_hover_text(
                        "The size of the big shapes. Low gives a few broad mountains; high gives many small hills.",
                    );
                }
                SovereignGeneratorKind::DiamondSquare => {
                    fp_slider(ui, "Roughness", &mut cfg.ds_roughness, 0.0, 1.0, dirty)
                        .on_hover_text(
                            "How jagged the land is. Low is smooth dunes; high is broken, cliff-like ground.",
                        );
                }
                // No knobs for an algorithm this build has never compiled
                // (#1119) - it has no parameters here to show. The combo
                // above names it; the Kind picker is the way out.
                SovereignGeneratorKind::Unknown => {
                    // #1119's line, now the shared one (#1251): four
                    // spellings of this sentence existed and none of them
                    // was the one the next forward-compat arm would copy.
                    super::widgets::unrecognised_value_line(
                        ui,
                        "terrain algorithm",
                        Some("the land is built from the default instead"),
                    );
                }
                SovereignGeneratorKind::VoronoiTerracing => {
                    drag_u32(
                        ui,
                        "Num seeds",
                        &mut cfg.voronoi_num_seeds,
                        1,
                        10_000,
                        dirty,
                    )
                    .on_hover_text(
                        "How many plateaus the land is broken into. More seeds means smaller, more crowded ones.",
                    );
                    drag_u32(
                        ui,
                        "Num terraces",
                        &mut cfg.voronoi_num_terraces,
                        1,
                        64,
                        dirty,
                    )
                    .on_hover_text(
                        "How many height steps those plateaus climb through - the number of visible ledges.",
                    );
                }
            }
        });

    egui::CollapsingHeader::new("Hydraulic erosion")
        .default_open(false)
        .show(ui, |ui| {
            if berlin {
                note(ui, MEASURED);
            }
            if ui.checkbox(&mut cfg.erosion_enabled, "Enabled").changed() {
                *dirty = true;
            }
            // Gated on the checkbox (#1249 f65). The knobs stayed live with
            // erosion off, and each one arms the flush, changes the
            // serialised terrain fingerprint and therefore makes
            // `maybe_regenerate_terrain` take its Regenerate branch - a
            // multi-second heightmap + splat rebuild whose output is
            // identical, because erosion is off. A control that responds
            // and produces nothing teaches the owner the section is broken.
            let erosion_on = cfg.erosion_enabled;
            // A disabled REGION can carry the reason too: egui gates a
            // disabled tooltip on the pointer being inside the rect, not on
            // `hovered()`, so it fires over the greyed knobs themselves
            // (#1289).
            ui.add_enabled_ui(erosion_on, |ui| {
            drag_u32(ui, "Drops", &mut cfg.erosion_drops, 0, 500_000, dirty).on_hover_text(
                "How many raindrops run down the land carving it. More is deeper valleys and a longer build.",
            );
            fp_slider(ui, "Inertia", &mut cfg.inertia, 0.0, 1.0, dirty).on_hover_text(
                "How readily a drop turns. Low water follows every dip; high water cuts straight and carves gorges.",
            );
            fp_slider(ui, "Erosion rate", &mut cfg.erosion_rate, 0.0, 1.0, dirty)
                .on_hover_text("How much ground each drop picks up as it runs.");
            fp_slider(
                ui,
                "Deposition rate",
                &mut cfg.deposition_rate,
                0.0,
                1.0,
                dirty,
            )
            .on_hover_text("How readily it drops that ground again, building up flats and deltas.");
            fp_slider(
                ui,
                "Evaporation",
                &mut cfg.evaporation_rate,
                0.0,
                1.0,
                dirty,
            )
            .on_hover_text("How quickly a drop dries up. Higher makes shorter, more local valleys.");
            fp_slider(
                ui,
                "Capacity factor",
                &mut cfg.capacity_factor,
                0.1,
                64.0,
                dirty,
            )
            .on_hover_text("How much ground a drop can carry before it starts dropping it again.");
            })
            .response
            .on_disabled_hover_text("Turn on Erosion above to adjust these");
        });

    egui::CollapsingHeader::new("Thermal erosion")
        .default_open(false)
        .show(ui, |ui| {
            if berlin {
                note(ui, MEASURED);
            }
            if ui.checkbox(&mut cfg.thermal_enabled, "Enabled").changed() {
                *dirty = true;
            }
            let thermal_on = cfg.thermal_enabled;
            ui.add_enabled_ui(thermal_on, |ui| {
                drag_u32(ui, "Iterations", &mut cfg.thermal_iterations, 0, 500, dirty)
                    .on_hover_text("How long loose material is allowed to slide downhill.");
                fp_slider(
                    ui,
                    "Talus angle",
                    &mut cfg.thermal_talus_angle,
                    0.0,
                    0.5,
                    dirty,
                )
                .on_hover_text(
                    "The steepest slope that holds. Lower settles the land into gentler scree.",
                );
            })
            .response
            .on_disabled_hover_text("Turn on Thermal erosion above to adjust these");
        });

    egui::CollapsingHeader::new("Material")
        .default_open(false)
        .show(ui, |ui| {
            if berlin {
                note(
                    ui,
                    "Berlin's land use chooses where each layer shows: the four rules, read \
                     against Height scale, choose it only while the land use cannot be fetched. \
                     Texture size, Tile scale and the textures apply.",
                );
            }
            draw_material_forge(ui, &mut cfg.material, dirty, assets);
        });

    egui::CollapsingHeader::new("Grass")
        .default_open(false)
        .show(ui, |ui| match grass {
            Some(panel) => super::grass::draw_grass_section(ui, &mut cfg.grass, panel, dirty),
            None => {
                ui.label("The grass is set in the World Editor's own terrain.");
            }
        });

    egui::CollapsingHeader::new("Paths")
        .default_open(false)
        .show(ui, |ui| {
            super::paths::draw_paths_section(ui, &mut cfg.paths, dirty)
        });
}

/// What a Berlin world's erosion sections say (#1642): its heights are
/// Berlin's measured ground, never generated or eroded here.
const MEASURED: &str =
    "Berlin's heights are measured, not generated: these shape only the stand-in ground.";

/// A small line in the theme's weak text: the forge's lead-in and, on a
/// Berlin world, what each section's fields do there (#1642). Painted, as a
/// hover is no answer to a field that seems to do nothing (#1289).
fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).text_weak),
    );
}

#[cfg(test)]
mod tests {
    /// THE SEQUENCE (#1233 f264): README's second sentence tells a new user
    /// to edit the terrain. They open the World Editor, find no terrain
    /// tab, eventually find terrain nested inside "Region Assets", and are
    /// shown Persistence, Lacunarity and Base frequency with no idea which
    /// one makes hills - and nothing on the surface pointed at the
    /// window for new worlds, which is the friendlier control for wanting a
    /// different landform rather than a tuned one.
    ///
    /// Source-scanning, because "does every knob explain itself" is a
    /// question about the code: a new algorithm arm added without hover
    /// text would otherwise re-open the gap silently.
    #[test]
    fn every_terrain_knob_says_what_it_does_to_the_landscape() {
        let source = include_str!("terrain.rs");
        let body = source
            .split_once("pub(super) fn draw_terrain_forge(")
            .expect("the forge is in this file")
            .1
            .split_once("\n}\n")
            .expect("a brace-balanced body")
            .0;

        // Every parameter widget is followed by its own explanation. The
        // seed field is exempt: it is an identifier, not a dial, and the
        // lead-in below already says where another land is had.
        let knobs = body.matches("fp_slider(").count() + body.matches("drag_u32(").count();
        let explained = body.matches(".on_hover_text(").count();
        assert_eq!(
            knobs, explained,
            "{knobs} terrain knobs, {explained} explanations - a slider with \
             no hover text is fractal-noise vocabulary and nothing else"
        );
        assert!(
            knobs >= 9,
            "only {knobs} knobs found - the scan missed some"
        );

        // And the way out for somebody who wants a different landscape
        // rather than a tuned one is named, not left to be discovered.
        assert!(
            body.contains("New world..."),
            "nothing points at the window for new worlds"
        );
    }
}
