//! The Settings window (#857): client-side preferences - the theme picker
//! and the remote-peer smoothing toggle (absorbed from its odd first home
//! in the Avatar editor's footer), and everything that has joined them.
//!
//! Everything here - [`LocalSettings`] and the resources beside it (the
//! master mute, the mute list, the window layout) - is kept per account on
//! this machine by `crate::prefs` (#820, #1407), except the Login screen
//! section, which edits the machine's [`LoginScreenSettings`]: that screen
//! is shared by every account. And except the desktop build's wireframe
//! view (#1956), a render-debug toggle on Bevy's `WireframeConfig` that
//! lasts the run and is saved nowhere. A guest (#1968) has no account to
//! keep a set for: the window says so at its head, and its external-media
//! checkbox is the visit's own switch on [`crate::guest::GuestVisit`]. The
//! theme pick reaches egui via
//! `theme::sync_theme_from_settings` → `theme::apply_theme_on_change`,
//! so a click recolors the whole UI the same frame. Writes go through
//! `bypass_change_detection` with an explicit `set_changed` on real
//! interaction, so merely having the window open doesn't ping the prefs
//! save debounce every frame.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};

use crate::camera::CameraGroundAvoidance;
use crate::detail::SunShadows;
use crate::state::{LocalSettings, LoginScreenSettings};
use crate::ui::theme::UserTheme;
use crate::ui::toolbar::UiPanels;

/// Render the Settings window while its toolbar toggle is on.
#[allow(clippy::too_many_arguments)]
pub fn settings_ui(
    mut contexts: EguiContexts,
    mut panels: ResMut<UiPanels>,
    mut settings: ResMut<LocalSettings>,
    mut chrome: crate::ui::layout::WindowChrome,
    mut muted_dids: ResMut<crate::state::MutedDids>,
    profile_cache: Res<crate::avatar::BskyProfileCache>,
    clipboard: Res<crate::boot_params::ClipboardQueue>,
    mut session_log: ResMut<crate::diagnostics::SessionLog>,
    mut audio_muted: ResMut<crate::audio_mute::AudioMuted>,
    // The machine's half (#1407): the Login screen section edits it.
    mut login_screen: ResMut<LoginScreenSettings>,
    time: Res<Time>,
    // Whether "Reset window layout" has been pressed while this window
    // has been open (#1261 f45). A `Local` and not a frame-local, because
    // the confirmation has to outlive the click that produced it - the
    // windows it affects re-tidy on their NEXT open, which may be minutes
    // away, and a one-frame flash is indistinguishable from nothing
    // having happened.
    mut layout_reset: Local<bool>,
    // The wireframe view (#1956). Desktop only: the wireframe plugin, and
    // the resource it inserts, is skipped on the web, where neither WebGL2
    // nor a browser's WebGPU has `POLYGON_MODE_LINE`. An `Option` so that an
    // app without the plugin draws the window without the row.
    #[cfg(not(target_arch = "wasm32"))] mut wireframe: Option<
        ResMut<bevy::pbr::wireframe::WireframeConfig>,
    >,
    // A guest's visit (#1968): its external-media switch is the one the
    // Privacy checkbox shows and writes for a guest, and the notes say how
    // long a guest's settings last.
    mut guest: Option<ResMut<crate::guest::GuestVisit>>,
) {
    if !panels.settings {
        // Closing the window ends the statement it was making.
        *layout_reset = false;
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    // Guarded-dirty (#879): `.open(&mut panels.settings)` through the
    // `ResMut` would mark UiPanels changed every frame, starving the
    // prefs save debounce - local copy in, write back only on close.
    let mut open = panels.settings;
    let mut open_diagnostics = false;
    // Guarded-dirty (#879) for the wireframe toggle too (#1274 f177): a
    // `&mut` through the `ResMut` marks `WireframeConfig` changed on every
    // frame the window is open, and Bevy re-runs `wireframe_config_changed`
    // - and re-uploads the global material - on each of them.
    #[cfg(not(target_arch = "wasm32"))]
    let mut wireframe_on = wireframe.as_ref().map(|config| config.global);
    let (pos, size) = chrome.place(crate::ui::layout::UiWindow::Settings, ctx);
    let screen = chrome.available_rect(ctx);
    let response = egui::Window::new("Settings")
        .open(&mut open)
        .default_pos(pos)
        .default_size(size)
        .constrain_to(screen)
        .resizable(false)
        .collapsible(true)
        .show(ctx, |ui| {
            // Taller than a 720-line screen (#1434): the body scrolls, so
            // Windows and Muted people below the screen's edge can be reached.
            crate::ui::layout::screen_scroll(ui, "settings_body", screen, |ui| {
                // Guarded-dirty pattern: `&mut` field access through the
                // `ResMut` would mark the resource changed every frame the
                // window is open, and the prefs debounce would re-save
                // identical data forever. Only a real interaction dirties.
                let s = settings.bypass_change_detection();
                let mut dirty = false;
                let is_guest = guest.is_some();

                if is_guest {
                    ui.label(GUEST_SETTINGS_NOTE);
                    ui.add_space(8.0);
                }
                ui.strong("Theme");
                ui.horizontal(|ui| {
                    for pref in [UserTheme::Dark, UserTheme::Light, UserTheme::HighContrast] {
                        dirty |= ui
                            .selectable_value(&mut s.theme, pref, pref.label())
                            .changed();
                    }
                });
                ui.small(if is_guest {
                    GUEST_THEME_NOTE
                } else {
                    "Applies immediately; remembered for this account on this device."
                });

                ui.add_space(8.0);
                // The other half of the accessibility surface (#1259 f239).
                // The palette picker used to be all of it: there was no
                // text-size control anywhere, and egui's own Ctrl+plus was
                // undocumented and forgotten at every launch. The slider and
                // the shortcut are one setting - `theme::sync_ui_scale` reads
                // the keyboard zoom back out - so this number is always what
                // is on screen, however the user got there.
                ui.strong("Interface size");
                ui.horizontal(|ui| {
                    dirty |= ui
                        .add(
                            crate::ui::num::slider(
                                &mut s.ui_scale,
                                crate::config::ui::UI_SCALE_MIN..=crate::config::ui::UI_SCALE_MAX,
                            )
                            .fixed_decimals(2)
                            .suffix("x"),
                        )
                        .on_hover_text(
                            "Scales all text and controls. Ctrl+plus and Ctrl+minus \
                         do the same thing from anywhere.",
                        )
                        .changed();
                    if ui
                        .button("Reset")
                        .on_hover_text("Back to the default size.")
                        .clicked()
                    {
                        s.ui_scale = 1.0;
                        dirty = true;
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                ui.strong("Camera");
                // #1603: the same free orbit under either lens.
                ui.label("Projection:");
                ui.horizontal(|ui| {
                    for (orthographic, label, hover) in [
                        (false, "Perspective", "Distant things look smaller."),
                        (
                            true,
                            "Orthographic",
                            "Nothing shrinks with distance, as on a map. The camera \
                         looks down at least 20 degrees.",
                        ),
                    ] {
                        dirty |= ui
                            .selectable_value(&mut s.orthographic_camera, orthographic, label)
                            .on_hover_text(hover)
                            .changed();
                    }
                });
                // #1745: the zoom's way into the eyes; V works either way.
                dirty |= ui
                    .checkbox(
                        &mut s.zoom_into_first_person,
                        "Zoom all the way in for first person",
                    )
                    .on_hover_text(
                        "Zooming in past the closest view looks through your own eyes, \
                         and zooming out comes back. V switches either way.",
                    )
                    .changed();
                // #1754: mouse look in the eyes.
                dirty |= ui
                    .checkbox(&mut s.first_person_mouse_look, "Mouse look in first person")
                    .on_hover_text(
                        "In first person the mouse turns your head without holding a \
                         button, a crosshair marks where you point, and clicks act there. \
                         Esc frees the pointer for the windows; click the world to look \
                         again.",
                    )
                    .changed();
                ui.label("Ground avoidance:");
                ui.horizontal(|ui| {
                    for mode in [
                        CameraGroundAvoidance::Off,
                        CameraGroundAvoidance::CameraOnly,
                        CameraGroundAvoidance::FullRay,
                    ] {
                        dirty |= ui
                            .selectable_value(&mut s.camera_ground_avoidance, mode, mode.label())
                            .on_hover_text(match mode {
                                CameraGroundAvoidance::Off => {
                                    "Never pull the camera in - it may dip under \
                                 terrain when orbiting low."
                                }
                                CameraGroundAvoidance::CameraOnly => {
                                    "Keep the camera itself above the ground. \
                                 Terrain between you and the camera may block \
                                 the view but never zooms it in."
                                }
                                CameraGroundAvoidance::FullRay => {
                                    "Also zoom in whenever terrain would block the \
                                 view of your avatar (the old behavior - \
                                 aggressive at low angles)."
                                }
                            })
                            .changed();
                    }
                });
                if s.camera_ground_avoidance != CameraGroundAvoidance::Off {
                    ui.horizontal(|ui| {
                        ui.label("Clearance:");
                        dirty |= ui
                            .add(
                                crate::ui::num::slider(&mut s.camera_ground_clearance_m, 0.2..=5.0)
                                    .suffix(" m"),
                            )
                            .on_hover_text("Headroom kept between the camera and the terrain")
                            .changed();
                    });
                }
                // #2109: beside the ground's own rule, and apart from it.
                dirty |= ui
                    .checkbox(&mut s.camera_comes_inside, "Come inside with me")
                    .on_hover_text(
                        "In a house or a cave the camera comes in with you, so you \
                         see where you are. Outside it goes back to the distance \
                         you had. Switched off, it stays outside and looks at the \
                         roof.",
                    )
                    .changed();

                ui.add_space(8.0);
                ui.separator();
                // #1480: every drawn part costs a browser CPU each frame, and
                // ground cover is most of a planted world's parts. The slider's
                // far end is Unlimited - drawn to the fog, as before - and its
                // stops are the grid the cuts land on, which is what keeps the
                // number of distinct ranges small enough for WebGL2 (see
                // `world_builder::draw_distance`).
                ui.strong("Draw distance");
                ui.horizontal(|ui| {
                    ui.label("Ground cover:");
                    dirty |= ui
                        .add(ground_cover_slider(&mut s.ground_cover_draw_distance_m))
                        .on_hover_text(
                            "Grass, ferns, moss and other plants under about 2 m are not \
                         drawn past this distance from the camera, and things up to \
                         4 m not past twice it: they come as you come closer. Lower \
                         keeps the game faster, most of all in a web browser; \
                         Unlimited draws them all the way out to the fog. Trees and \
                         buildings are always drawn.",
                        )
                        .changed();
                });
                // #2168: where a level of detail changes, and over how long a
                // stretch.
                ui.horizontal(|ui| {
                    ui.label("Trees in full:");
                    dirty |= ui
                        .add(full_detail_slider(&mut s.full_detail))
                        .on_hover_text(
                            "Far off a tree is drawn as a picture of itself, a big one \
                         further off than a small one. More keeps them whole further \
                         out and costs the graphics card more.",
                        )
                        .changed();
                });
                ui.horizontal(|ui| {
                    ui.label("Soft change:");
                    dirty |= ui
                        .add(softness_slider(&mut s.detail_softness))
                        .on_hover_text(
                            "Over how much of its distance a tree changes to its picture \
                         and ground cover thins out. At 0 % both change at once, at \
                         one distance.",
                        )
                        .changed();
                });
                // #1675: the GPU grass's reach and thickness. Its cost is the
                // graphics card's, not the browser CPU's the slider above
                // spares, so it is a setting of its own.
                ui.horizontal(|ui| {
                    ui.label("Grass:");
                    // Shown at the build's default until one is picked, and
                    // kept only once it is (see `LocalSettings::grass_quality`).
                    let shown = crate::grass::GrassQuality::of(s);
                    for quality in crate::grass::GrassQuality::ALL {
                        let picked = ui
                            .selectable_label(shown == quality, quality.label())
                            .on_hover_text(match quality {
                                crate::grass::GrassQuality::Off => {
                                    "No grass on the ground. The grass tufts and flowers \
                                 a world places are still drawn."
                                }
                                crate::grass::GrassQuality::Low => {
                                    "Thinner grass, not reaching as far: the lightest on \
                                 the graphics card, for a web browser or an older machine."
                                }
                                crate::grass::GrassQuality::Medium => {
                                    "Thicker grass reaching further out."
                                }
                                crate::grass::GrassQuality::High => {
                                    "The thickest grass, reaching furthest: for a \
                                 desktop graphics card."
                                }
                            })
                            .clicked();
                        if picked && s.grass_quality != Some(quality) {
                            s.grass_quality = Some(quality);
                            dirty = true;
                        }
                    }
                });
                // #2073: the third thing a slow machine can be spared, and
                // the one that costs a built world most.
                ui.horizontal(|ui| {
                    ui.label("Sun shadows:");
                    for reach in SunShadows::ALL {
                        dirty |= ui
                            .selectable_value(&mut s.sun_shadows, reach, reach.label())
                            .on_hover_text(match reach {
                                SunShadows::Off => {
                                    "Nothing throws a shadow in the sun: the most a slow \
                                 machine can be spared."
                                }
                                SunShadows::Near => "Shadows around you, ending about 70 m away.",
                                SunShadows::Far => "Shadows as far as you can see them.",
                            })
                            .changed();
                    }
                });
                let mut mirrors = s.water_mirrors();
                if ui
                    .checkbox(&mut mirrors, "Water mirrors the world")
                    .on_hover_text(if mirrors {
                        "On: trees, houses and boats are seen in the water. Where this \
                     machine gets slow the water mirrors the sky alone."
                    } else {
                        "Off: water mirrors the sky alone, which spares a slow machine \
                     some work."
                    })
                    .changed()
                {
                    s.water_mirror = Some(mirrors);
                    dirty = true;
                }
                dirty |= ui
                    .checkbox(&mut s.see_through, "See through openings")
                    .on_hover_text(if s.see_through {
                        "On: you see the world behind an opening before you go through it. \
                     Where this machine gets slow it is a still picture, and where it \
                     gets too slow there is none."
                    } else {
                        "Off: an opening shows nothing of the world behind it, which spares \
                     a slow machine some work."
                    })
                    .changed();
                dirty |= ui
                    .checkbox(&mut s.ease_off, "Draw less when it gets slow")
                    .on_hover_text(if s.ease_off {
                        "On: when the picture stays slow for some seconds, shadows, grass \
                     and small plants are cut back by themselves. What you set above \
                     stays set, and the next world starts with more again."
                    } else {
                        "Off: everything is drawn as set above, however slow it gets."
                    })
                    .changed();

                ui.add_space(8.0);
                ui.separator();
                // #1956: the wireframe view, here since the owner looked for
                // it and could not find it on the Diagnostics panel's Session
                // tab. Desktop only - the section is absent on the web.
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(on) = wireframe_on.as_mut() {
                    ui.strong("Rendering");
                    wireframe_row(ui, on);
                    ui.add_space(8.0);
                    ui.separator();
                }
                ui.strong("Network");
                // Outcome-first, like the Camera options above it (#1224
                // f334). Three of the four content words in the old text -
                // spline, packet, jitter - were transport implementation, and
                // it described the mechanism rather than what happens to the
                // people you are looking at. Both states have a real
                // user-visible shape and neither was named.
                dirty |= ui
                    .checkbox(&mut s.smooth_kinematics, "Smooth remote peers")
                    .on_hover_text(if s.smooth_kinematics {
                        "On: other people move smoothly, shown a fraction of a second \
                     behind where they really are."
                    } else {
                        "Off: other people jump straight to their last known position - \
                     choppier, but with no delay."
                    })
                    .changed();
                // The only in-world identity the product has (#1226 f325). Off
                // is a real preference - a busy room is a wall of text - so it
                // is a setting and not a constant, but it defaults on, because
                // with it off nothing on screen connects a People row to a body
                // and Mute has to be aimed by trial and error.
                dirty |= ui
                    .checkbox(&mut s.show_peer_nametags, "Show names over people")
                    .on_hover_text(if s.show_peer_nametags {
                        "On: each person's name hangs over their body, and hovering \
                     a row in People outlines the body it belongs to."
                    } else {
                        "Off: bodies carry no name. You can still tell who is who \
                     from the People window."
                    })
                    .changed();

                ui.add_space(8.0);
                ui.separator();
                ui.strong("Privacy");
                // #1248 f298 asked for a policy, not a patch, and this is the
                // policy: state the exposure, and give the person standing in
                // somebody else's world a way out of it. A world reached
                // through a portal or a gateway is a stranger's, its record can
                // name any web address, and being in the room is what makes
                // your client fetch from it. #1127 removed the crude half of
                // that (http, loopback, private ranges); the rest is inherent
                // to following an address somebody else chose.
                //
                // Defaults ON: most authored imagery in the product is a URL,
                // and defaulting off would make every visited world worse
                // without the visitor knowing why. Being able to see and change
                // it is the fix; hiding it was the defect.
                //
                // A guest's switch is the visit's (#1968, owner decision 4 of
                // 2026-12-01): shown and written on the `GuestVisit`, never
                // in `LocalSettings`, which is the Login screen's set and
                // defaults to on. Copied out, handed to the widget, and
                // written back only on a real change (#879).
                match guest.as_mut() {
                    Some(visit) => {
                        let mut on = visit.external_media;
                        if ui
                            .checkbox(&mut on, EXTERNAL_MEDIA_LABEL)
                            .on_hover_text(external_media_hover(on))
                            .changed()
                        {
                            set_visit_external_media(visit, on);
                        }
                        ui.small(GUEST_MEDIA_NOTE);
                    }
                    None => {
                        dirty |= ui
                            .checkbox(&mut s.load_external_assets, EXTERNAL_MEDIA_LABEL)
                            .on_hover_text(external_media_hover(s.load_external_assets))
                            .changed();
                        ui.small(MEDIA_REBUILD_NOTE);
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                // #1276 f38. Settings had Theme, Interface size, Camera,
                // Network, Privacy, Effects, Login screen and Windows, and
                // said nothing at all about sound - the only affordance in the
                // app was an emoji toggle in the toolbar and its duplicate
                // inside Diagnostics, neither of which is where a person looks
                // for "why is this silent".
                //
                // There is no volume control, deliberately: this app has no
                // master gain to put behind one. `audio_mute`'s module doc
                // records why Bevy's `GlobalVolume` cannot serve as one here -
                // it is read only when a sink is CREATED, so a sink born quiet
                // stores a zero a later change cannot recover - and mute works
                // instead by stashing and restoring each sink's own volume.
                // A slider would have to be a real per-sink gain reconciler,
                // which is a feature, not a settings row.
                ui.strong("Audio");
                // Guarded-dirty (#879 / #1274 f177): the widget gets a LOCAL,
                // and the write-back happens on a real click. `prefs` watches
                // this resource's change tick, so a `&mut` through the `ResMut`
                // would re-save the prefs file every frame this window is open.
                let mut muted = audio_muted.0;
                if ui
                    .checkbox(&mut muted, "Mute all sound")
                    .on_hover_text(if muted {
                        "On: the world is silent. The ambient bed, the props that \
                     make noise, and footstep and contact sounds are all off."
                    } else {
                        "Off: you hear the world - its ambient bed, the props that \
                     make noise, and footstep and contact sounds."
                    })
                    .changed()
                {
                    audio_muted.0 = muted;
                }
                ui.small(if is_guest {
                    GUEST_KEPT_NOTE
                } else {
                    "Remembered for this account on this device."
                });

                ui.add_space(8.0);
                ui.separator();
                ui.strong("Effects");
                ui.label("Contact effects and lightning in the world you're in:");
                ui.horizontal(|ui| {
                    for level in [
                        crate::state::EffectsIntensity::Full,
                        crate::state::EffectsIntensity::Reduced,
                        crate::state::EffectsIntensity::Off,
                    ] {
                        dirty |= ui
                            .selectable_value(&mut s.effects_intensity, level, level.label())
                            .on_hover_text(match level {
                                crate::state::EffectsIntensity::Full => {
                                    "Play the splashes, dust, scorch marks and footstep \
                                 sounds this world's owner authored, and its storms' \
                                 lightning at full brightness."
                                }
                                crate::state::EffectsIntensity::Reduced => {
                                    "Keep them, smaller and quieter, and never more than \
                                 one of each per second. Lightning flashes far more \
                                 softly, and the world's bobbing, bouncing and \
                                 breathing parts move half as far, its conveyors \
                                 at half speed."
                                }
                                crate::state::EffectsIntensity::Off => {
                                    "None at all, and no lightning flashes, though you \
                                 still hear the thunder. The world's moving parts - \
                                 windmills, wheels, pendulums, bobbing buoys - stand \
                                 still. Worlds you \
                                 visit are authored by other people, and this is the \
                                 only control over what they can put on your screen."
                                }
                            })
                            .changed();
                    }
                });
                ui.small(
                    "Also the setting to reach for if flashing or motion is a problem \
                 for you.",
                );

                ui.add_space(8.0);
                ui.separator();
                ui.strong("Login screen");
                // The machine's, not the account's (#1407): the login screen is
                // the one screen every account on this device shares. Guarded
                // like the audio checkbox above - the widget gets a LOCAL and
                // the write-back happens on a real click, because `prefs`
                // watches this resource's change tick too.
                let mut backdrop = login_screen.world_backdrop;
                if ui
                    .checkbox(&mut backdrop, "Live world backdrop")
                    .on_hover_text(
                        "Build and slowly orbit a random seeded world behind the \
                     login screen. Costs a few seconds of world generation; \
                     applies the next time you see the login screen.",
                    )
                    .changed()
                {
                    login_screen.world_backdrop = backdrop;
                }
                ui.small("Shared by every account on this device.");

                ui.add_space(8.0);
                ui.separator();
                ui.strong("Windows");
                // #1261 f45: the #833 non-overlap guarantee held only until
                // each window had been shown once - `remember` persists a
                // rect on the very first frame and `place` returns it
                // thereafter, so the staggering machinery was dead from then
                // on and a machine inherited whatever geometry its first
                // session produced. `place` re-tidies a rect that no longer
                // fits the screen now, but a merely MESSY arrangement is the
                // user's own and only they can say when they are done with
                // it. This is that button.
                ui.horizontal(|ui| {
                    if ui
                        .button("Reset window layout")
                        .on_hover_text(
                            "Forget where every window was left, so they lay themselves \
                         out again next time you open them. Nothing else changes.",
                        )
                        .clicked()
                    {
                        *layout_reset = chrome.reset_layout();
                    }
                    if *layout_reset {
                        crate::ui::affordances::ok_label(ui, "Windows will re-tidy when reopened");
                    }
                });

                ui.add_space(8.0);
                ui.separator();
                if let Some(did) = muted_people_section(ui, &muted_dids, &profile_cache, &clipboard)
                {
                    // Through the same funnel as every other mute write (#1219)
                    // so the durable list and the session log cannot disagree
                    // about what happened. No live peer to pass: the person whose
                    // row this is may be nowhere near, which is exactly why this
                    // surface exists - but `sync_mute_visibility` picks them up
                    // within a frame if they are.
                    crate::network::presence::set_peer_mute(
                        None,
                        Some(did.as_str()),
                        false,
                        &mut muted_dids,
                        &mut session_log,
                        None,
                        time.elapsed_secs_f64(),
                    );
                }

                // The way to Diagnostics for a guest, whose bar has no toggle
                // for it (#2078), and one more for everybody.
                ui.add_space(8.0);
                ui.separator();
                ui.strong("Something is not right?");
                if ui
                    .button("Open Diagnostics")
                    .on_hover_text("How the app is doing here: numbers, and a log to send along")
                    .clicked()
                {
                    open_diagnostics = true;
                }

                if dirty {
                    settings.set_changed();
                }
            });
        });
    if open_diagnostics && !panels.diagnostics {
        panels.diagnostics = true;
    }
    if let Some(response) = response.as_ref() {
        chrome.remember(
            crate::ui::layout::UiWindow::Settings,
            response.response.rect,
        );
    }
    // The early return above already established `panels.settings`, so the
    // first half of this is a no-op here - spelled the sibling windows' way
    // anyway, because one idiom with one spelling is what
    // `every_panel_flag_write_is_guarded` can enforce (#1270 f121).
    if panels.settings && !open {
        panels.settings = false;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let (Some(config), Some(on)) = (wireframe.as_mut(), wireframe_on)
        && config.global != on
    {
        config.global = on;
    }
}

/// The Privacy checkbox's label, one for an account and a guest alike.
const EXTERNAL_MEDIA_LABEL: &str = "Load images and sounds from outside Bluesky";

/// What the Privacy checkbox does, as it now stands.
fn external_media_hover(on: bool) -> &'static str {
    if on {
        "On: worlds can show pictures and play sounds stored anywhere \
         on the web. Whoever built the world chooses the address, and \
         loading it tells that address you are here."
    } else {
        "Off: only pictures and sounds stored in Bluesky are loaded. \
         Anything a world points at elsewhere is left blank, and the \
         editor says so."
    }
}

/// How long a guest's settings last (#1968), at the head of the window.
///
/// Measured, not assumed: with nobody signed in, `prefs` keeps no account
/// set, and `mirror_login_screen_settings` carries only the theme and the
/// interface size into the machine's slot, beside the Login screen section,
/// which is the machine's already. Everything else is the visit's: when the
/// visit ends `follow_session_prefs` puts the login screen's set back, the
/// way an account's sign-out does, and a reload on the web or a new start
/// on the desktop begins from that set too; the external-media switch lives
/// on the visit itself. "For this visit only" is the one wording true on
/// both targets - "until you close Overlands" was false on the web, where a
/// reload drops it. The section is named by its own heading in this window.
const GUEST_SETTINGS_NOTE: &str = "As a guest, only the theme, the interface size and the \
     Login screen section are kept on this device. Everything else here lasts for this visit \
     only - and signing in brings your account's own settings.";

/// The theme line for a guest (#1968): kept, as the Login screen's.
const GUEST_THEME_NOTE: &str = "Applies immediately; kept on this device, as the Login screen's.";

/// The audio line for a guest (#1968): the visit's, like everything but the
/// theme and the size.
const GUEST_KEPT_NOTE: &str = "Kept for this visit only.";

/// Under a guest's external-media switch (#1968). A world asks for its
/// pictures, its sounds and its ground textures once, as it is built, so a
/// switch rebuilds the world on screen (`world_builder::media_rebuild`,
/// #1976): what was refused is asked for, and what was shown is taken down.
/// Settings is drawn only in a world, so "the world you are in" always
/// names one.
const GUEST_MEDIA_NOTE: &str = "For this visit only. Changing it rebuilds the world you are in, \
     so it takes effect at once.";

/// Under a signed-in viewer's external-media switch (#1976): the same
/// rebuild, without the guest's "for this visit only". What people wear is
/// not rebuilt - a worn item asks for its pictures as it is put on - so the
/// note says when it follows. A guest's note need not: a guest meets nobody,
/// and the default body wears nothing from the web.
const MEDIA_REBUILD_NOTE: &str =
    "Changing it rebuilds the world you are in. Wearables follow the next time they are put on.";

/// A guest's external-media switch, written only on a real change (#1968):
/// a `&mut` through the `ResMut` stamps the visit's change tick on access
/// whether or not anything is written (#1338).
fn set_visit_external_media(
    visit: &mut impl std::ops::DerefMut<Target = crate::guest::GuestVisit>,
    on: bool,
) {
    if visit.external_media != on {
        visit.external_media = on;
    }
}

/// What the wireframe toggle does, and that it is a debug view (#1274 f191),
/// for a run only: nothing saves `WireframeConfig`, so the next start draws
/// normally.
#[cfg(not(target_arch = "wasm32"))]
const WIREFRAME_HINT: &str = "Draw every surface as wire - a render-debug view. Untick to go back to \
     normal. Nothing else changes; it stays on until you untick it, and the next start draws \
     normally.";

/// The Rendering section's row (#1956): `on` is the caller's local copy of
/// `WireframeConfig.global`, written back only when it changed. The toolbar
/// shows a Wireframe chip while it is on, which turns it off (#1274 f191).
#[cfg(not(target_arch = "wasm32"))]
fn wireframe_row(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    ui.checkbox(on, "Wireframe mode")
        .on_hover_text(WIREFRAME_HINT)
}

/// The ground-cover draw distance's slider (#1480): the grid's stops from
/// the near end to Unlimited, shown in metres or as "Unlimited".
///
/// Built by `ui::num`, so it clamps and snaps only what is dragged or typed:
/// a hand-edited prefs value off the grid or past the ends is shown as it
/// is, never rewritten by opening Settings, and `world_builder::draw_distance`
/// snaps it on the way in instead.
fn ground_cover_slider(metres: &mut f32) -> egui::Slider<'_> {
    use crate::config::draw_distance::{MIN_M, STEP_M, UNLIMITED_M};
    crate::ui::num::slider(metres, MIN_M..=UNLIMITED_M)
        .step_by(f64::from(STEP_M))
        .custom_formatter(|value, _| distance_label(value))
}

/// The slider for how far off trees are drawn in full (#2168), in per cent of
/// the usual distance.
fn full_detail_slider(times: &mut f32) -> egui::Slider<'_> {
    use crate::config::draw_distance::{FULL_DETAIL_MAX, FULL_DETAIL_MIN, FULL_DETAIL_STEP};
    per_cent(
        crate::ui::num::slider(times, FULL_DETAIL_MIN..=FULL_DETAIL_MAX)
            .step_by(f64::from(FULL_DETAIL_STEP)),
    )
}

/// The slider for how softly a level of detail changes (#2168).
fn softness_slider(share: &mut f32) -> egui::Slider<'_> {
    use crate::config::draw_distance::{SOFTEST, SOFTNESS_STEP};
    per_cent(crate::ui::num::slider(share, 0.0..=SOFTEST).step_by(f64::from(SOFTNESS_STEP)))
}

/// `slider` over a share, shown and typed in per cent.
fn per_cent(slider: egui::Slider<'_>) -> egui::Slider<'_> {
    slider
        .custom_formatter(|value, _| format!("{:.0} %", value * 100.0))
        .custom_parser(|text| {
            crate::ui::num::locale_number(text.trim().trim_end_matches('%')).map(|n| n / 100.0)
        })
}

/// How the slider shows `metres`.
fn distance_label(metres: f64) -> String {
    if metres >= f64::from(crate::config::draw_distance::UNLIMITED_M) {
        "Unlimited".to_string()
    } else {
        format!("{metres:.0} m")
    }
}

/// The mute list, and the only way to leave it (#1223 f292).
///
/// `MutedDids` is durable and was reachable from exactly two places, both of
/// which required the muted person to be standing in the room with you: the
/// roster checkbox and the offer dialog. An accidental tick was therefore
/// effectively permanent - the only way back was to hope they wandered into
/// a room you happened to be in.
///
/// Split out of [`settings_ui`] so the section can be read on its own. It
/// takes the mute list read-only and RETURNS the DID whose Unmute was
/// clicked rather than writing it here. A mute write SHOULD dirty the
/// resource - that is what persists it - but a draw that merely lists the
/// names must not, and a `&mut` taken through the `ResMut` cannot tell the
/// two apart: it stamps on access, so every frame Settings was open looked
/// like an edit (#1340). The caller does the write, on the frame there is
/// one.
fn muted_people_section(
    ui: &mut egui::Ui,
    // Read-only, and returning the click rather than applying it, for the
    // same reason `lend_mute` exists (#1340). `MutedDids` is prefs-watched
    // (prefs.rs, `muted_dids`), and a `&mut` taken through the `ResMut`
    // stamped its change tick through `DerefMut` on every frame this
    // section was drawn - so the prefs file re-saved on its 5 s maximum
    // latency for as long as Settings was open, though the list only ever
    // changes on an Unmute click. `Deref` does not stamp; the caller takes
    // the `&mut` only when there is something to write.
    muted_dids: &crate::state::MutedDids,
    profile_cache: &crate::avatar::BskyProfileCache,
    clipboard: &crate::boot_params::ClipboardQueue,
) -> Option<String> {
    ui.strong("Muted people");
    if muted_dids.0.is_empty() {
        ui.colored_label(
            crate::ui::theme::current(ui.ctx()).text_weak,
            "You haven't muted anyone.",
        );
        return None;
    }
    ui.small("Hidden and silenced for you, on every visit, until you unmute them.");
    // Sorted: a `HashSet` iterates arbitrarily, and rows that reshuffle
    // between frames are rows you cannot click a button in.
    let mut unmute: Option<String> = None;
    egui::ScrollArea::vertical()
        .id_salt("muted_people")
        .max_height(140.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for did in muted_dids.sorted() {
                ui.horizontal(|ui| {
                    // The cached handle when we have ever resolved this DID
                    // in this session; the identifier otherwise. A list of
                    // bare DIDs is a list nobody can act on.
                    match profile_cache.get(did).and_then(|p| p.handle.as_deref()) {
                        Some(handle) => {
                            ui.monospace(format!("@{handle}"));
                        }
                        None => {
                            ui.monospace(
                                egui::RichText::new(did)
                                    .small()
                                    .color(crate::ui::theme::current(ui.ctx()).text_weak),
                            );
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Unmute").clicked() {
                            unmute = Some(did.to_owned());
                        }
                        if ui.small_button("Copy id").on_hover_text(did).clicked() {
                            clipboard.copy(did, &format!("Copied: {did}"));
                        }
                    });
                });
            }
        });
    unmute
}

#[cfg(test)]
mod tests {
    use crate::ui::headless::Headless as _;
    use bevy_egui::egui;

    use super::*;
    use crate::config::draw_distance::{DEFAULT_M, MAX_M, UNLIMITED_M};

    /// The wireframe row (#1956) is a checkbox found by its name, as a person
    /// finds it by eye - through AccessKit on the first frame - and a click on
    /// it, pressed on the second and let go on the third, turns the view on.
    /// That the window draws the row, and where, is the next test's.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_wireframe_row_is_a_checkbox_that_a_click_turns_on() {
        use bevy_egui::egui::accesskit::{Node, Role};

        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let named =
            |node: &Node| node.role() == Role::CheckBox && node.label() == Some("Wireframe mode");
        let mut on = false;
        let mut at = None;
        for frame in 0..4 {
            let events = match (frame, at) {
                (1, Some(pos)) => vec![egui::Event::PointerMoved(pos), press(pos, true)],
                (2, Some(pos)) => vec![press(pos, false)],
                _ => Vec::new(),
            };
            let output = ctx.run_headless(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    wireframe_row(ui, &mut on);
                },
            );
            if frame == 0 {
                let update = output
                    .platform_output
                    .accesskit_update
                    .expect("AccessKit is on");
                at = update
                    .nodes
                    .iter()
                    .find(|(_, node)| named(node))
                    .and_then(|(_, node)| node.bounds())
                    .map(|b| {
                        egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
                    });
            }
        }
        assert!(
            at.is_some(),
            "the row drew no checkbox named Wireframe mode"
        );
        assert!(on, "a click on the checkbox left the wireframe view off");
    }

    /// The Settings window draws the wireframe row in its own Rendering
    /// section, between Draw distance and Network (#1956): the owner looked
    /// for the view and could not find it, so where it sits is the thing to
    /// hold. Read off the window's own source, in the way the panel-flag lint
    /// reads it, because the window is a Bevy system the test above cannot
    /// reach.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn settings_draws_the_wireframe_row_between_draw_distance_and_network() {
        let source = include_str!("settings.rs");
        let window = source
            .split("#[cfg(test)]")
            .next()
            .expect("the module's code comes before its tests");
        let at = |needle: &str| {
            window
                .find(needle)
                .unwrap_or_else(|| panic!("settings_ui no longer has `{needle}`"))
        };
        let order = [
            at(r#"ui.strong("Draw distance")"#),
            at(r#"ui.strong("Rendering")"#),
            at("wireframe_row(ui, on)"),
            at(r#"ui.strong("Network")"#),
        ];
        assert!(
            order.windows(2).all(|pair| pair[0] < pair[1]),
            "the wireframe row is not drawn in Rendering between Draw distance and Network: {order:?}"
        );
    }

    /// The real `settings_ui` over the real prefs layer and an in-memory
    /// store, for a guest or for nobody signed in: click the Privacy
    /// checkbox once, through AccessKit as a person's click lands, and let
    /// every debounced save fire. Returns the app, the store, and
    /// `LocalSettings`' change tick from before the window first drew.
    fn click_external_media(
        guest: bool,
    ) -> (
        App,
        crate::prefs::PrefsStore,
        bevy::ecs::change_detection::Tick,
    ) {
        use bevy::ecs::system::RunSystemOnce;
        use bevy_egui::egui::accesskit::{Action, ActionRequest, Role, TreeId};

        let store = crate::prefs::PrefsStore::memory();
        let mut app = App::new();
        app.insert_resource(store.clone())
            .init_resource::<Time>()
            .add_plugins(crate::prefs::PrefsPlugin);
        app.update();
        app.world_mut().resource_mut::<UiPanels>().settings = true;
        app.init_resource::<bevy_egui::EguiUserTextures>()
            .init_resource::<crate::ui::layout::LiveWindowRects>()
            .init_resource::<crate::ui::layout::PanelFreeRect>()
            .init_resource::<bevy::diagnostic::FrameCount>()
            .init_resource::<crate::avatar::BskyProfileCache>()
            .init_resource::<crate::boot_params::ClipboardQueue>()
            .init_resource::<crate::diagnostics::SessionLog>();
        if guest {
            app.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(11)));
        }
        let context = app
            .world_mut()
            .spawn((
                bevy_egui::EguiContext::default(),
                bevy_egui::PrimaryEguiContext,
            ))
            .id();
        let ctx = app
            .world_mut()
            .get_mut::<bevy_egui::EguiContext>(context)
            .expect("the context entity just spawned")
            .get_mut()
            .clone();
        ctx.enable_accesskit();
        let settings_tick = |app: &App| {
            app.world()
                .get_resource_change_ticks::<LocalSettings>()
                .expect("the settings")
                .changed
        };
        let before = settings_tick(&app);
        let mut target = None;
        for frame in 0..8 {
            // A screen tall enough to hold the whole window: the click is
            // aimed at a node, but a node outside the body's clip is not
            // what a person clicks.
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0, 4000.0),
                )),
                time: Some(f64::from(frame) / 60.0),
                // Not on a new window's first, sizing frame (egui 0.35).
                events: match (frame, target) {
                    (3, Some(node)) => vec![egui::Event::AccessKitActionRequest(ActionRequest {
                        action: Action::Click,
                        target_tree: TreeId::ROOT,
                        target_node: node,
                        data: None,
                    })],
                    _ => Vec::new(),
                },
                ..Default::default()
            };
            let world = app.world_mut();
            let output = ctx.run_headless(input, |_| {
                world.run_system_once(settings_ui).expect("Settings draws");
            });
            if let Some(update) = output.platform_output.accesskit_update {
                target = target.or_else(|| {
                    update
                        .nodes
                        .iter()
                        .find(|(_, node)| {
                            node.role() == Role::CheckBox
                                && node.label() == Some(EXTERNAL_MEDIA_LABEL)
                        })
                        .map(|(id, _)| *id)
                });
            }
            app.update();
        }
        assert!(target.is_some(), "Settings drew no external-media checkbox");
        // Every debounced save fires.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(10));
        app.update();
        (app, store, before)
    }

    /// The keys an in-memory prefs store holds.
    fn stored_keys(store: &crate::prefs::PrefsStore) -> Vec<String> {
        match store {
            crate::prefs::PrefsStore::Memory(map) => {
                map.lock().expect("the store").keys().cloned().collect()
            }
            #[allow(unreachable_patterns)]
            _ => unreachable!("a memory store"),
        }
    }

    /// **A guest's external-media switch is the visit's** (#1968): the click
    /// lands on `GuestVisit.external_media`, leaves `LocalSettings` - value
    /// and change tick - as it was, and no prefs slot is written for an
    /// account, the guest's identifier least of all. With nobody's visit
    /// standing, the same click writes `LocalSettings` as it always has:
    /// the control that the click lands at all.
    #[test]
    fn a_guests_media_switch_lands_on_the_visit_and_nowhere_else() {
        let (app, _, _) = click_external_media(false);
        assert!(
            !app.world().resource::<LocalSettings>().load_external_assets,
            "the premise: the click reaches the checkbox"
        );

        let (app, store, before) = click_external_media(true);
        assert!(
            app.world()
                .resource::<crate::guest::GuestVisit>()
                .external_media,
            "the guest's click did not reach the visit"
        );
        let settings = app.world().resource::<LocalSettings>();
        assert!(
            settings.load_external_assets,
            "the guest's click wrote the Login screen's setting"
        );
        assert_eq!(
            app.world()
                .get_resource_change_ticks::<LocalSettings>()
                .expect("the settings")
                .changed,
            before,
            "the guest's click stamped LocalSettings"
        );
        let keys = stored_keys(&store);
        assert!(
            keys.iter().all(|key| !key.contains("did:")),
            "a prefs slot was minted for an identifier: {keys:?}"
        );
    }

    /// The visit's switch is written only on a real change (#1338): the
    /// same value leaves its change tick alone, a new one moves it.
    #[test]
    fn the_visits_switch_is_written_only_on_a_change() {
        let mut world = World::new();
        world.insert_resource(crate::guest::GuestVisit::new(crate::guest::guest_did(3)));
        world.clear_trackers();
        let tick = |world: &World| {
            world
                .get_resource_change_ticks::<crate::guest::GuestVisit>()
                .expect("the visit")
                .changed
        };
        let before = tick(&world);
        world.increment_change_tick();
        set_visit_external_media(&mut world.resource_mut::<crate::guest::GuestVisit>(), false);
        assert_eq!(tick(&world), before, "an unchanged value stamped the visit");
        world.increment_change_tick();
        set_visit_external_media(&mut world.resource_mut::<crate::guest::GuestVisit>(), true);
        assert_ne!(tick(&world), before);
        assert!(world.resource::<crate::guest::GuestVisit>().external_media);
    }

    /// What a guest is told about how long their settings last, and what
    /// the switch does in the world they stand in (#1968): the claims the
    /// prefs layer and the asset pipeline make true, in the words a guest
    /// reads.
    ///
    /// True on both targets: nothing promises a setting lasts "until you
    /// close Overlands", which a reload on the web disproves - the visit is
    /// what they last for, and its end puts the login screen's set back
    /// (`prefs::tests::a_guests_visit_ending_puts_the_login_screens_set_back`).
    /// And one place has one name: the machine's section is called by the
    /// heading this window draws over it, never "the sign-in screen".
    #[test]
    fn a_guest_is_told_what_is_kept_and_when_the_switch_applies() {
        for kept in ["theme", "interface size", "Login screen", "this visit only"] {
            assert!(GUEST_SETTINGS_NOTE.contains(kept), "{kept}");
        }
        assert!(GUEST_KEPT_NOTE.contains("this visit only"));
        assert!(GUEST_MEDIA_NOTE.contains("this visit only"));
        let heading = "Login screen";
        assert!(
            include_str!("settings.rs").contains(&format!("ui.strong(\"{heading}\")")),
            "the section's heading is no longer {heading:?}"
        );
        for note in [
            GUEST_SETTINGS_NOTE,
            GUEST_THEME_NOTE,
            GUEST_KEPT_NOTE,
            GUEST_MEDIA_NOTE,
        ] {
            for false_on_the_web in ["close Overlands", "until you close"] {
                assert!(!note.contains(false_on_the_web), "{note}");
            }
            assert!(!note.contains("sign-in screen"), "a second name: {note}");
            if note.contains("screen") {
                assert!(note.contains(heading), "{note}");
            }
            assert!(!note.contains("account on this device"), "{note}");
        }
        // The switch applies at once, by rebuilding the world (#1976) -
        // for a guest and a signed-in viewer alike.
        for note in [GUEST_MEDIA_NOTE, MEDIA_REBUILD_NOTE] {
            assert!(note.contains("rebuilds the world you are in"), "{note}");
            assert!(!note.contains("another world"), "{note}");
        }
        assert!(!MEDIA_REBUILD_NOTE.contains("this visit"));
        // Worn things are not rebuilt, and are Wearables (t10).
        assert!(MEDIA_REBUILD_NOTE.contains("Wearables follow"));
    }

    /// Draw the slider once over `value`, with no input at all.
    fn show(value: f32) -> (f32, bool) {
        let ctx = egui::Context::default();
        let mut shown = value;
        let mut changed = false;
        let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
            changed = ui.add(ground_cover_slider(&mut shown)).changed();
        });
        (shown, changed)
    }

    /// Opening Settings edits nothing: not the default, not a prefs value
    /// off the grid, not one past either end (#1390's rule, #1480's slider).
    #[test]
    fn the_ground_cover_slider_does_not_edit_what_it_shows() {
        for value in [DEFAULT_M, 137.3, 10.0, 5_000.0, UNLIMITED_M] {
            let (shown, changed) = show(value);
            assert_eq!(shown.to_bits(), value.to_bits(), "{value} was rewritten");
            assert!(!changed, "{value} reported a change");
        }
    }

    #[test]
    fn the_far_end_reads_unlimited() {
        assert_eq!(distance_label(f64::from(UNLIMITED_M)), "Unlimited");
        assert_eq!(distance_label(f64::from(MAX_M)), "400 m");
        assert_eq!(distance_label(f64::from(DEFAULT_M)), "150 m");
    }
}
