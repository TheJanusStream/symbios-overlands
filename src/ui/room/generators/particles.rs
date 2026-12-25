//! Particle-emitter detail panel and its supporting variant pickers
//! (emitter shape, blend mode, simulation space, frame mode, texture
//! filter, atlas + texture sub-panel).

use bevy_egui::egui;

use crate::pds::{
    AnimationFrameMode, EmitterShape, FireBookName, FireLook, Fp, Fp3, ParticleBlendMode,
    ParticleParams, SignSource, SimulationSpace, SovereignTextureConfig, TextureAtlas,
    TextureFilter,
};

use super::super::material::draw_texture_bridge_opts;
use super::super::widgets::{color_picker_rgba, drag_u32, fp_slider, linear_color_button};
use super::sign::draw_sign_source;

/// Editor for [`crate::pds::GeneratorKind::ParticleSystem`]. Groups the
/// (large) parameter set into collapsible sections so the panel stays
/// browseable without scrolling: Emitter shape, Spawn, Lifetime / Speed,
/// Dynamics, Visuals, Texture, Inheritance, Collisions. Every parameter is
/// surfaced; the sanitiser owns the bounds.
pub(super) fn draw_generator_particles(
    ui: &mut egui::Ui,
    p: &mut ParticleParams,
    salt: &str,
    dirty: &mut bool,
    assets: &mut super::super::assets::AssetPanel<'_>,
) {
    // Destructured once so the section closures below borrow fields
    // disjointly (a bare `p.x` in every closure would fight the borrow
    // checker across the nested `show` calls).
    let ParticleParams {
        emitter_shape,
        rate_per_second,
        burst_count,
        max_particles,
        looping,
        duration,
        lifetime_min,
        lifetime_max,
        speed_min,
        speed_max,
        gravity_multiplier,
        acceleration,
        linear_drag,
        start_size,
        end_size,
        start_color,
        end_color,
        blend_mode,
        billboard,
        simulation_space,
        inherit_velocity,
        collide_terrain,
        collide_water,
        collide_colliders,
        bounce,
        friction,
        seed,
        texture,
        texture_atlas,
        frame_mode,
        texture_filter,
        procedural_texture,
        fire,
    } = p;
    egui::CollapsingHeader::new("Fire")
        .id_salt(format!("{}_pe_fire", salt))
        .default_open(fire.is_some())
        .show(ui, |ui| draw_fire(ui, fire, salt, dirty));

    egui::CollapsingHeader::new("Emitter shape")
        .id_salt(format!("{}_pe_shape", salt))
        .default_open(false)
        .show(ui, |ui| draw_emitter_shape(ui, emitter_shape, salt, dirty));

    egui::CollapsingHeader::new("Spawn")
        .id_salt(format!("{}_pe_spawn", salt))
        .default_open(false)
        .show(ui, |ui| {
            fp_slider(ui, "Rate (per s)", rate_per_second, 0.0, 256.0, dirty);
            drag_u32(ui, "Burst count", burst_count, 0, 512, dirty);
            drag_u32(ui, "Max particles", max_particles, 0, 512, dirty);
            if ui.checkbox(looping, "Looping").changed() {
                *dirty = true;
            }
            fp_slider(ui, "Duration (s)", duration, 0.01, 600.0, dirty);
        });

    egui::CollapsingHeader::new("Lifetime & speed")
        .id_salt(format!("{}_pe_life", salt))
        .default_open(false)
        .show(ui, |ui| {
            // Bounded against each other (#1238 f90): an inverted pair used
            // to be accepted here and repaired ~0.25 s later by the
            // sanitiser CLAMPING the max up to the min - losing the typed
            // max, in the panel the user was looking at, unexplained.
            crate::ui::room::widgets::fp_range_sliders(
                ui,
                "Lifetime min",
                "Lifetime max",
                lifetime_min,
                lifetime_max,
                0.01,
                30.0,
                dirty,
            );
            crate::ui::room::widgets::fp_range_sliders(
                ui,
                "Speed min",
                "Speed max",
                speed_min,
                speed_max,
                0.0,
                100.0,
                dirty,
            );
        });

    egui::CollapsingHeader::new("Dynamics")
        .id_salt(format!("{}_pe_dyn", salt))
        .default_open(false)
        .show(ui, |ui| {
            fp_slider(
                ui,
                "Gravity multiplier",
                gravity_multiplier,
                -10.0,
                10.0,
                dirty,
            );
            ui.label("Acceleration X/Y/Z (m/s²)");
            let mut v = acceleration.0;
            let mut changed = false;
            ui.horizontal(|ui| {
                for axis in v.iter_mut() {
                    changed |= ui
                        .add(crate::ui::num::drag(axis).speed(0.1).range(-100.0..=100.0))
                        .changed();
                }
            });
            if changed {
                *acceleration = Fp3(v);
                *dirty = true;
            }
            fp_slider(ui, "Linear drag", linear_drag, 0.0, 100.0, dirty);
        });

    egui::CollapsingHeader::new("Visuals")
        .id_salt(format!("{}_pe_vis", salt))
        .default_open(false)
        .show(ui, |ui| {
            fp_slider(ui, "Start size", start_size, 0.001, 100.0, dirty);
            fp_slider(ui, "End size", end_size, 0.001, 100.0, dirty);
            color_picker_rgba(ui, "Start colour", start_color, dirty);
            color_picker_rgba(ui, "End colour", end_color, dirty);
            draw_blend_mode(ui, blend_mode, salt, dirty);
            if ui.checkbox(billboard, "Billboard (face camera)").changed() {
                *dirty = true;
            }
        });

    egui::CollapsingHeader::new("Inheritance & space")
        .id_salt(format!("{}_pe_inh", salt))
        .default_open(false)
        .show(ui, |ui| {
            draw_simulation_space(ui, simulation_space, salt, dirty);
            fp_slider(ui, "Inherit velocity", inherit_velocity, 0.0, 2.0, dirty);
        });

    egui::CollapsingHeader::new("Collisions")
        .id_salt(format!("{}_pe_col", salt))
        .default_open(false)
        .show(ui, |ui| {
            if ui.checkbox(collide_terrain, "Collide terrain").changed() {
                *dirty = true;
            }
            if ui.checkbox(collide_water, "Collide water").changed() {
                *dirty = true;
            }
            if ui
                .checkbox(collide_colliders, "Collide colliders")
                .changed()
            {
                *dirty = true;
            }
            fp_slider(ui, "Bounce", bounce, 0.0, 1.0, dirty);
            fp_slider(ui, "Friction", friction, 0.0, 1.0, dirty);
        });

    egui::CollapsingHeader::new("Texture")
        .id_salt(format!("{}_pe_tex", salt))
        .default_open(false)
        .show(ui, |ui| {
            draw_particle_texture(
                ui,
                texture,
                texture_atlas,
                frame_mode,
                texture_filter,
                procedural_texture,
                salt,
                dirty,
                assets,
            );
        });

    egui::CollapsingHeader::new("Determinism")
        .id_salt(format!("{}_pe_det", salt))
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Seed:");
                // Deferred commit (#1238 f85). This rebuilt its buffer
                // from the record every frame and wrote back on any
                // change that happened to parse - so the field could not
                // be CLEARED and retyped (an empty string does not parse,
                // and the old number came straight back on the next
                // frame), and every digit that did parse committed a
                // partial number and armed an emitter rebuild. The road
                // "Layout seed" row one file away already worked this way;
                // now they share the implementation. As wide as any seed
                // (#1505).
                let width = crate::ui::room::widgets::u64_field_width(ui);
                let out = crate::ui::room::widgets::text_draft_row(
                    ui,
                    ("particle_seed", salt),
                    &seed.to_string(),
                    width,
                    "Emitter seed - press Enter (or click away) to apply. The \
                     same seed reproduces the same particles.",
                    |draft| {
                        draft
                            .trim()
                            .parse::<u64>()
                            .is_err()
                            .then(|| String::from("Type a whole number."))
                    },
                );
                if let Some(text) = out.committed
                    && let Ok(parsed) = text.trim().parse::<u64>()
                {
                    *seed = parsed;
                    *dirty = true;
                }
            });
        });
}

/// Texture controls for a particle emitter: optional source picker
/// (reusing the Sign variant widget), atlas rows/cols, frame-cycling
/// mode, and sampler-filter combo. `None` for `texture` is the v1
/// "coloured quads only" baseline; setting a source switches to the
/// textured-quad path.
#[allow(clippy::too_many_arguments)]
fn draw_particle_texture(
    ui: &mut egui::Ui,
    texture: &mut Option<SignSource>,
    texture_atlas: &mut Option<TextureAtlas>,
    frame_mode: &mut AnimationFrameMode,
    texture_filter: &mut TextureFilter,
    procedural_texture: &mut SovereignTextureConfig,
    salt: &str,
    dirty: &mut bool,
    assets: &mut super::super::assets::AssetPanel<'_>,
) {
    // --- Procedural sprite (baked locally) ---------------------------------
    // The full generator dropdown + sub-editor, minus the `Referenced`
    // pointer (the fetched-source picker below already covers that). Pick a
    // sprite (Soft Disc, Snowflake, Flame, …) and its `variant_rows × cols`
    // drive the baked atlas automatically.
    ui.label("Procedural sprite:");
    draw_texture_bridge_opts(
        ui,
        procedural_texture,
        &format!("{}_pe_proc", salt),
        dirty,
        false,
        assets,
    );
    let has_procedural = !matches!(
        procedural_texture,
        SovereignTextureConfig::None | SovereignTextureConfig::Unknown
    );
    if has_procedural {
        ui.label(
            egui::RichText::new(
                "Atlas size comes from the sprite's Variant Rows/Cols; \
                 set Frame mode = Random per particle for per-particle variety.",
            )
            .small()
            .weak(),
        );
    }
    ui.add_space(6.0);

    // --- Legacy fetched texture (URL / ATProto blob / pfp) -----------------
    // Wins over the procedural sprite when set, so already-published records
    // are unaffected.
    let mut has_texture = texture.is_some();
    let fetch_label = if has_procedural {
        "Use fetched texture (overrides procedural sprite)"
    } else {
        "Use fetched texture (else coloured quads / procedural)"
    };
    if ui.checkbox(&mut has_texture, fetch_label).changed() {
        *texture = if has_texture {
            Some(SignSource::default())
        } else {
            None
        };
        *dirty = true;
    }

    if let Some(source) = texture {
        draw_sign_source(
            ui,
            source,
            &format!("{}_pe_texsrc", salt),
            dirty,
            crate::world_builder::image_cache::SamplerFilter::from_record(texture_filter),
            true,
            assets,
        );
        ui.add_space(4.0);

        // Manual atlas only applies to a fetched sprite sheet; the
        // procedural path derives its atlas from the sprite's variant dims.
        let mut has_atlas = texture_atlas.is_some();
        if ui
            .checkbox(&mut has_atlas, "Use sprite-sheet atlas")
            .changed()
        {
            *texture_atlas = if has_atlas {
                Some(TextureAtlas::default())
            } else {
                None
            };
            *dirty = true;
        }
        if let Some(atlas) = texture_atlas {
            ui.horizontal(|ui| {
                drag_u32(ui, "Rows", &mut atlas.rows, 1, 16, dirty);
                drag_u32(ui, "Cols", &mut atlas.cols, 1, 16, dirty);
            });
        }
    }

    // Frame mode + filter apply to whichever texture is active.
    if has_procedural || texture.is_some() {
        draw_frame_mode(ui, frame_mode, salt, dirty);
        draw_texture_filter(ui, texture_filter, salt, dirty);
    }
}

/// Frame-mode combo: switching variants reseeds the OverLifetime fps
/// to a sensible default (8 fps) so the user lands somewhere visible.
fn draw_frame_mode(ui: &mut egui::Ui, mode: &mut AnimationFrameMode, salt: &str, dirty: &mut bool) {
    let current = match mode {
        AnimationFrameMode::Still => "Still",
        AnimationFrameMode::RandomFrame => "Random per particle",
        AnimationFrameMode::OverLifetime { .. } => "Cycle over lifetime",
        AnimationFrameMode::Unknown => "Unknown",
    };
    ui.horizontal(|ui| {
        ui.label("Frame mode:");
        egui::ComboBox::from_id_salt(format!("{}_pe_frame", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current == "Still", "Still").clicked()
                    && !matches!(mode, AnimationFrameMode::Still)
                {
                    *mode = AnimationFrameMode::Still;
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "Random per particle", "Random per particle")
                    .clicked()
                    && !matches!(mode, AnimationFrameMode::RandomFrame)
                {
                    *mode = AnimationFrameMode::RandomFrame;
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "Cycle over lifetime", "Cycle over lifetime")
                    .clicked()
                    && !matches!(mode, AnimationFrameMode::OverLifetime { .. })
                {
                    *mode = AnimationFrameMode::OverLifetime { fps: Fp(8.0) };
                    *dirty = true;
                }
            });
    });
    if let AnimationFrameMode::OverLifetime { fps } = mode {
        fp_slider(ui, "FPS", fps, 0.0, 60.0, dirty);
    }
}

/// Texture-filter combo for a loaded image (particle atlas, Sign panel).
pub(super) fn draw_texture_filter(
    ui: &mut egui::Ui,
    filter: &mut TextureFilter,
    salt: &str,
    dirty: &mut bool,
) {
    let current = match filter {
        TextureFilter::Linear => "Linear (smooth)",
        TextureFilter::Nearest => "Nearest (pixel-art)",
        TextureFilter::Unknown => "Unknown",
    };
    ui.horizontal(|ui| {
        ui.label("Sampler:");
        egui::ComboBox::from_id_salt(format!("{}_pe_filter", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(current == "Linear (smooth)", "Linear (smooth)")
                    .clicked()
                    && !matches!(filter, TextureFilter::Linear)
                {
                    *filter = TextureFilter::Linear;
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "Nearest (pixel-art)", "Nearest (pixel-art)")
                    .clicked()
                    && !matches!(filter, TextureFilter::Nearest)
                {
                    *filter = TextureFilter::Nearest;
                    *dirty = true;
                }
            });
    });
}

/// Combo + per-variant payload editor for [`EmitterShape`]. Switching
/// variants reseeds the payload from `default_particles`-style defaults
/// so the user always lands on a sensible starting point.
fn draw_emitter_shape(ui: &mut egui::Ui, shape: &mut EmitterShape, salt: &str, dirty: &mut bool) {
    let current = match shape {
        EmitterShape::Point => "Point",
        EmitterShape::Sphere { .. } => "Sphere",
        EmitterShape::Box { .. } => "Box",
        EmitterShape::Cone { .. } => "Cone",
        EmitterShape::Unknown => "Unknown",
    };
    ui.horizontal(|ui| {
        ui.label("Shape:");
        egui::ComboBox::from_id_salt(format!("{}_pe_shape_combo", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current == "Point", "Point").clicked()
                    && !matches!(shape, EmitterShape::Point)
                {
                    *shape = EmitterShape::Point;
                    *dirty = true;
                }
                if ui.selectable_label(current == "Sphere", "Sphere").clicked()
                    && !matches!(shape, EmitterShape::Sphere { .. })
                {
                    *shape = EmitterShape::Sphere { radius: Fp(0.5) };
                    *dirty = true;
                }
                if ui.selectable_label(current == "Box", "Box").clicked()
                    && !matches!(shape, EmitterShape::Box { .. })
                {
                    *shape = EmitterShape::Box {
                        half_extents: Fp3([0.5, 0.5, 0.5]),
                    };
                    *dirty = true;
                }
                if ui.selectable_label(current == "Cone", "Cone").clicked()
                    && !matches!(shape, EmitterShape::Cone { .. })
                {
                    *shape = EmitterShape::Cone {
                        half_angle: Fp(0.4),
                        height: Fp(0.5),
                    };
                    *dirty = true;
                }
            });
    });

    match shape {
        EmitterShape::Sphere { radius } => {
            fp_slider(ui, "Radius", radius, 0.0, 100.0, dirty);
        }
        EmitterShape::Box { half_extents } => {
            ui.label("Half extents X/Y/Z");
            let mut v = half_extents.0;
            let mut changed = false;
            ui.horizontal(|ui| {
                for axis in v.iter_mut() {
                    changed |= ui
                        .add(crate::ui::num::drag(axis).speed(0.05).range(0.0..=100.0))
                        .changed();
                }
            });
            if changed {
                *half_extents = Fp3(v);
                *dirty = true;
            }
        }
        EmitterShape::Cone { half_angle, height } => {
            fp_slider(
                ui,
                "Half angle (rad)",
                half_angle,
                0.0,
                std::f32::consts::PI,
                dirty,
            );
            fp_slider(ui, "Height", height, 0.0, 100.0, dirty);
        }
        EmitterShape::Point | EmitterShape::Unknown => {}
    }
}

/// Combo for [`ParticleBlendMode`].
fn draw_blend_mode(ui: &mut egui::Ui, mode: &mut ParticleBlendMode, salt: &str, dirty: &mut bool) {
    let current = match mode {
        ParticleBlendMode::Alpha => "Alpha",
        ParticleBlendMode::Additive => "Additive",
        ParticleBlendMode::Unknown => "Unknown",
    };
    ui.horizontal(|ui| {
        ui.label("Blend:");
        egui::ComboBox::from_id_salt(format!("{}_pe_blend", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current == "Alpha", "Alpha").clicked()
                    && !matches!(mode, ParticleBlendMode::Alpha)
                {
                    *mode = ParticleBlendMode::Alpha;
                    *dirty = true;
                }
                if ui
                    .selectable_label(current == "Additive", "Additive")
                    .clicked()
                    && !matches!(mode, ParticleBlendMode::Additive)
                {
                    *mode = ParticleBlendMode::Additive;
                    *dirty = true;
                }
            });
    });
}

/// What a book is called on screen.
fn fire_book_label(book: &FireBookName) -> &str {
    match book {
        FireBookName::Calm => "Candle flame",
        FireBookName::Tongues => "Licking flames",
        FireBookName::Sheet => "Roaring fire",
        FireBookName::Jet => "Jet of flame",
        FireBookName::Smoke => "Smoke",
        FireBookName::Embers => "Embers",
        FireBookName::Other(word) => word,
    }
}

/// One of a fire's colours, which are linear light.
fn fire_colour(ui: &mut egui::Ui, label: &str, value: &mut Fp3, dirty: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(label);
        linear_color_button(ui, value, dirty);
    });
}

/// The settings of a fire drawn from the flame books ([`FireLook`]): on or
/// off, which, and only the sliders that one is drawn by.
fn draw_fire(ui: &mut egui::Ui, fire: &mut Option<Box<FireLook>>, salt: &str, dirty: &mut bool) {
    let mut burns = fire.is_some();
    if ui
        .checkbox(&mut burns, "Draw as fire")
        .on_hover_text(
            "Moving flames, smoke or embers in place of this emitter's own \
             dots. Its other settings are kept: people with an older version \
             of the program still see those.",
        )
        .changed()
    {
        *fire = burns.then(Box::default);
        *dirty = true;
    }
    let Some(look) = fire.as_deref_mut() else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label("What burns:");
        egui::ComboBox::from_id_salt(format!("{}_pe_fire_book", salt))
            .selected_text(fire_book_label(&look.book))
            .show_ui(ui, |ui| {
                for book in FireBookName::KNOWN {
                    let picked = look.book == book;
                    if ui
                        .selectable_label(picked, fire_book_label(&book))
                        .clicked()
                        && !picked
                    {
                        look.book = book;
                        *dirty = true;
                    }
                }
            });
    });
    if let FireBookName::Other(_) = look.book {
        super::super::widgets::unrecognised_value_line(
            ui,
            "kind of fire",
            Some("it is drawn by the settings below"),
        );
        return;
    }
    if look.book.stands() {
        drag_u32(ui, "Flames", &mut look.count, 1, 8, dirty);
        let [width, height] = &mut look.size.0;
        for (label, side) in [("Width (m)", width), ("Height (m)", height)] {
            let mut value = Fp(*side);
            fp_slider(ui, label, &mut value, 0.01, 40.0, dirty);
            *side = value.0;
        }
        fp_slider(ui, "Spread (m)", &mut look.spread, 0.0, 20.0, dirty);
        fp_slider(ui, "Speed", &mut look.pace, 0.0, 4.0, dirty);
    }
    let brightness = if look.book == FireBookName::Smoke {
        "Firelight on it"
    } else {
        "Brightness"
    };
    fp_slider(ui, brightness, &mut look.strength, 0.0, 8.0, dirty);
    if look.book == FireBookName::Smoke {
        fire_colour(ui, "Firelight colour", &mut look.body, dirty);
        return;
    }
    fire_colour(ui, "Edge colour", &mut look.rim, dirty);
    fire_colour(ui, "Flame colour", &mut look.body, dirty);
    fire_colour(ui, "Hottest colour", &mut look.heart, dirty);
    fp_slider(ui, "Hides what is behind", &mut look.cover, 0.0, 1.0, dirty);
}

/// Combo for [`SimulationSpace`].
fn draw_simulation_space(
    ui: &mut egui::Ui,
    space: &mut SimulationSpace,
    salt: &str,
    dirty: &mut bool,
) {
    let current = match space {
        SimulationSpace::World => "World",
        SimulationSpace::Local => "Local",
        SimulationSpace::Unknown => "Unknown",
    };
    ui.horizontal(|ui| {
        ui.label("Simulation space:");
        egui::ComboBox::from_id_salt(format!("{}_pe_space", salt))
            .selected_text(current)
            .show_ui(ui, |ui| {
                if ui.selectable_label(current == "World", "World").clicked()
                    && !matches!(space, SimulationSpace::World)
                {
                    *space = SimulationSpace::World;
                    *dirty = true;
                }
                if ui.selectable_label(current == "Local", "Local").clicked()
                    && !matches!(space, SimulationSpace::Local)
                {
                    *space = SimulationSpace::Local;
                    *dirty = true;
                }
            });
    });
}
