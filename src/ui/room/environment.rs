//! Environment tab - directional sun, ambient, sky, fog, and room-wide water
//! widgets. Per-volume water appearance (colour, choppiness) lives on the
//! Water generator detail editor instead; the fields here are the ones that
//! should match the room's mood rather than varying between water bodies.
//!
//! It also hosts the owner-configurable **arrival point** (#773): the
//! [`crate::pds::DefaultLanding`] pose visitors come to rest at when they
//! enter without an explicit destination link (including through another
//! room's social gateway). Unset means the legacy random scatter near the
//! world origin.
//!
//! And the **region source** (#1583): whether the region is built from a
//! square of real Berlin ([`crate::pds::GeoSource`]) or from its seed alone,
//! and whether the square's buildings, trees and street furniture are
//! seeded into the record yet (#1647).

use bevy::prelude::*;
use bevy_egui::egui;
use geodata::GeoSquare;
use geodata::berlin::Coverage;
use geodata::square::{SIZE_MAX_M, SIZE_MIN_M, SIZE_STEP_M};

use crate::pds::geo_source::BERLIN;
use crate::pds::{DefaultLanding, Environment, Fp, Fp2, GeoSource, Indoors};
use crate::ui::own_land::{NAME_PART, opened_by_the_card};

use super::widgets::{color_picker, color_picker_rgba, fp_slider};

/// The local player's ground pose, captured once per frame from the
/// `LocalPlayer` transform so the "Set to my position & facing" button can
/// stamp it into the arrival point without the tab body touching the ECS.
#[derive(Clone, Copy)]
pub(super) struct PlayerPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Facing in the spawn convention (degrees, `Quat::from_rotation_y`),
    /// normalised into `[0, 360)`.
    pub yaw_deg: f32,
    /// Whether they stand in a tunnel (#2122): an arrival there has to say
    /// its height, or it is on the hill over it.
    pub inside: bool,
}

impl PlayerPose {
    /// Extract the pose from a world-space transform. The yaw is recovered
    /// from the transform's forward vector projected onto XZ so it inverts
    /// the spawn path's `Quat::from_rotation_y(yaw_deg)` exactly - and stays
    /// correct even when the chassis is tilted to a slope (the projection
    /// discards the pitch/roll the surface-normal alignment adds).
    pub(super) fn from_transform(tf: &Transform) -> Self {
        let fwd = tf.forward();
        let yaw_deg = (-fwd.x).atan2(-fwd.z).to_degrees().rem_euclid(360.0);
        Self {
            x: tf.translation.x,
            y: tf.translation.y,
            z: tf.translation.z,
            yaw_deg,
            inside: false,
        }
    }
}

/// Where the sun stands, as an azimuth and an elevation (#1669). The record
/// keeps a position ([`Environment::sun_position`], read as a direction);
/// these turn it about the origin and keep its distance. Until #1669 the sun
/// could only be moved through the Raw JSON tab or the agent.
fn sun_direction(ui: &mut egui::Ui, position: &mut crate::pds::Fp3, dirty: &mut bool) {
    let (mut elevation, mut azimuth, distance) = crate::pds::room::sun_angles(position.0);
    let turned = ui
        .add(crate::ui::num::slider(&mut azimuth, 0.0..=360.0).text("Sun azimuth (°)"))
        .on_hover_text("Round the horizon: 0° is +X, 90° is +Z.")
        .changed();
    let raised = ui
        .add(
            crate::ui::num::slider(&mut elevation, 1.0..=MAX_SUN_ELEVATION)
                .text("Sun elevation (°)"),
        )
        .on_hover_text("Above the horizon: low for long dawn shadows, high for a midday sun.")
        .changed();
    if turned || raised {
        let distance = if distance > 1.0 {
            distance
        } else {
            crate::pds::room::SEEDED_SUN_DISTANCE
        };
        position.0 = crate::pds::room::sun_position_at(elevation, azimuth, distance);
        *dirty = true;
    }
}

/// The room's time of day (#1677): off - the light as the fields set it -
/// or the hour it stands at, which turns with the clock when its day has a
/// length. With a turning day the slider shows and sets the hour now; the
/// record keeps the hour at the turn of the clock's day, so every visitor's
/// clock gives every other visitor's hour.
fn time_of_day(ui: &mut egui::Ui, time: &mut Option<crate::pds::TimeOfDay>, dirty: &mut bool) {
    let mut on = time.is_some();
    if ui
        .checkbox(&mut on, "Time of day")
        .on_hover_text(
            "Off: the world's light is exactly as the fields above set it. On: \
             those fields are the world at noon, and it is drawn at the hour \
             below - the sun along its day's arc, low and red at dawn and \
             dusk, and at night the moon and the stars.",
        )
        .changed()
    {
        *time = on.then(crate::pds::TimeOfDay::default);
        *dirty = true;
    }
    let Some(time) = time.as_mut() else {
        return;
    };
    let now = crate::drawn_environment::unix_now();
    let shown = crate::time_of_day::hour_at(time, now);
    let mut hour = shown;
    let moved = ui
        .add(
            crate::ui::num::slider(&mut hour, 0.0..=24.0)
                .text("Hour")
                .custom_formatter(|v, _| clock_text(v))
                .custom_parser(clock_hours),
        )
        .on_hover_text(
            "12:00 is noon, the world as the fields above set it; 6:00 sunrise \
             and 18:00 sunset. With a day length, the hour it is now - and it \
             moves on.",
        )
        .changed();
    crate::ui::arrival::light_note(ui);
    // The shown hour moves with the clock: only a hand moves the record.
    if moved && (hour - shown).abs() > 1.0e-4 {
        time.hour = crate::time_of_day::anchored(hour, time.day_minutes, now);
        *dirty = true;
    }
    // A log slider from a minute up, 0 below it: a shorter day would flash
    // the room between day and night (`limits::MIN_DAY_MINUTES`).
    ui.horizontal(|ui| {
        ui.label("Day length (min)");
        let mut minutes = time.day_minutes.0;
        let response = ui.add(
            crate::ui::num::slider(&mut minutes, 0.0..=crate::pds::limits::MAX_DAY_MINUTES)
                .logarithmic(true)
                .smallest_positive(f64::from(crate::pds::limits::MIN_DAY_MINUTES)),
        );
        let length = crate::pds::TimeOfDay::day_length(Fp(minutes));
        if response.changed() && length != time.day_minutes {
            // The hour stays the one shown: a new length alone would move
            // it anywhere at all, every frame of a drag.
            let hour_now = crate::time_of_day::hour_at(time, now);
            time.hour = crate::time_of_day::anchored(hour_now, length, now);
            time.day_minutes = length;
            *dirty = true;
        }
        response
    })
    .inner
    .on_hover_text(
        "0: the hour stands still. Otherwise a whole day takes this many real \
         minutes, from 1 - 1440 is a real day - and the hour turns with the \
         clock, the same for everyone in the world without anything sent \
         between them.",
    );
}

/// Whether the region is indoors, and how much daylight comes in (#2103).
fn indoors(ui: &mut egui::Ui, indoors: &mut Option<Indoors>, dirty: &mut bool) {
    let mut on = indoors.is_some();
    if ui
        .checkbox(&mut on, "This region is indoors")
        .on_hover_text(
            "For a hall, a mall, a cellar or a cave, whatever you built it from. \
             On: only as much of the sky, the sun and the weather gets in as you \
             say below, and your lamps count. You still build the walls and the \
             roof yourself. Off: everything outside is as it was.",
        )
        .changed()
    {
        *indoors = on.then(Indoors::default);
        *dirty = true;
    }
    let Some(indoors) = indoors.as_mut() else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label("Daylight that comes in");
        let mut daylight = indoors.daylight.0;
        let response = ui.add(
            crate::ui::num::slider(&mut daylight, 0.0..=1.0)
                .custom_formatter(|v, _| format!("{:.0} %", v * 100.0))
                .custom_parser(|text| {
                    crate::ui::num::locale_number(text.trim().trim_end_matches('%').trim_end())
                        .map(|percent| percent / 100.0)
                }),
        );
        let held = Indoors::daylight_of(Fp(daylight));
        if response.changed() && held != indoors.daylight {
            indoors.daylight = held;
            *dirty = true;
        }
        response
    })
    .inner
    .on_hover_text(
        "0 is a cellar, a cave or a mall without a window; about 40 a house \
         with windows; 100 a hall of glass.",
    );
    small_note(ui, daylight_text(indoors.daylight.0));
}

/// What a region with this much daylight is like, under its slider.
fn daylight_text(daylight: f32) -> &'static str {
    if daylight <= 0.0 {
        "No daylight. Your lamps light it, day and night alike; without one it is \
         just light enough to find the door."
    } else if daylight < 0.3 {
        "A little daylight: dim at noon. Put up some lamps."
    } else if daylight < 0.7 {
        "A house with windows: bright by day where the sun falls in, dark at night."
    } else {
        "Plenty of daylight, as under a glass roof. At night it needs lamps."
    }
}

/// Says, in a section whose settings a roof puts out of work, what is left of
/// them (#2103): `some` where daylight comes in, `none` where it does not.
/// Nothing in a region under the open sky.
fn behind_a_roof(ui: &mut egui::Ui, indoors: Option<Indoors>, some: &str, none: &str) {
    match indoors {
        Some(indoors) if indoors.daylight.0 > 0.0 => small_note(ui, some),
        Some(_) => small_note(ui, none),
        None => {}
    }
}

/// A line in small, weak letters.
fn small_note(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .small()
            .color(crate::ui::theme::current(ui.ctx()).text_weak),
    );
}

/// The world's weather (#1678): off - the sky and the air as the fields
/// set them - or a kind of weather at an intensity, which stands still or,
/// with a spell length, comes and goes with the clock, the same for every
/// visitor, here about the share of the time it sets (#1735).
fn weather(ui: &mut egui::Ui, weather: &mut Option<crate::pds::Weather>, dirty: &mut bool) {
    use crate::pds::{Weather, WeatherKind};
    let mut on = weather.is_some();
    if ui
        .checkbox(&mut on, "Weather")
        .on_hover_text(
            "Off: the sky and the air are as the fields above set them. On: \
             a weather over them - a grey sky, rain, a storm, snow, fog or a \
             dust storm.",
        )
        .changed()
    {
        *weather = on.then(Weather::default);
        *dirty = true;
    }
    let Some(weather) = weather.as_mut() else {
        return;
    };
    egui::ComboBox::from_id_salt("weather_kind")
        .selected_text(weather_kind_text(weather.kind))
        .show_ui(ui, |ui| {
            for kind in WeatherKind::ALL {
                if ui
                    .selectable_label(weather.kind == kind, weather_kind_text(kind))
                    .clicked()
                    && weather.kind != kind
                {
                    weather.kind = kind;
                    *dirty = true;
                }
            }
        })
        .response
        .on_hover_text(
            "What the weather brings. A storm is heavy rain under a dark sky, \
             gusting wind, lightning and thunder. A dust storm is a wall of \
             warm red-brown dust closing in on a storm's gusting wind: nothing \
             falls, and the ground stays dry. \
             \"A newer kind\" is one a newer version of the game set: chosen \
             here, it is replaced.",
        );
    ui.horizontal(|ui| {
        ui.label("Intensity");
        let mut intensity = weather.intensity.0;
        let response = ui.add(crate::ui::num::slider(&mut intensity, 0.0..=1.0));
        let held = Weather::intensity_of(Fp(intensity));
        if response.changed() && held != weather.intensity {
            weather.intensity = held;
            *dirty = true;
        }
        response
    })
    .inner
    .on_hover_text("How heavy: for a weather that comes and goes, at its heaviest.");
    // A log slider from two minutes up, 0 below it.
    ui.horizontal(|ui| {
        ui.label("Spell (min)");
        let mut minutes = weather.spell_minutes.0;
        let response = ui.add(
            crate::ui::num::slider(&mut minutes, 0.0..=crate::pds::limits::MAX_SPELL_MINUTES)
                .logarithmic(true)
                .smallest_positive(f64::from(crate::pds::limits::MIN_SPELL_MINUTES)),
        );
        let length = Weather::spell_length(Fp(minutes));
        if response.changed() && length != weather.spell_minutes {
            weather.spell_minutes = length;
            *dirty = true;
        }
        response
    })
    .inner
    .on_hover_text(
        "0: the weather stands. Otherwise it comes and goes with the clock, \
         in spells of about this many real minutes - clear ones and ones of \
         this weather, the clouds gathering before anything falls - the same \
         for everyone in the world without anything sent between them.",
    );
    // How much of the time (#1735).
    ui.horizontal(|ui| {
        ui.label("Share of time");
        let mut share = weather.share.0;
        let response = ui.add(crate::ui::num::slider(&mut share, 0.0..=1.0));
        let held = Weather::share_of(Fp(share));
        if response.changed() && held != weather.share {
            weather.share = held;
            *dirty = true;
        }
        response
    })
    .inner
    .on_hover_text(
        "As the weather comes and goes, about how much of the time it is \
         here: rain or snow falling, or its fog or its dust in the air, \
         about this share of the time, its clouds gathering a while round \
         each spell of it. 0.5, about half the time, is every world's own; \
         0.125 about one spell in eight, a desert's rare storm; 0.9 most of \
         the time; 1 never clears, though between its spells it thins. A \
         rarer weather comes in the spells a commoner one of its kind comes \
         in.",
    );
    if weather.spell_minutes.0 <= 0.0 {
        ui.label(
            egui::RichText::new(
                "A weather that stands is here all the time: the share counts \
                 once it has a spell.",
            )
            .small()
            .color(crate::ui::theme::current(ui.ctx()).text_weak),
        );
    }
}

/// A kind of weather as the editor names it.
fn weather_kind_text(kind: crate::pds::WeatherKind) -> &'static str {
    use crate::pds::WeatherKind;
    match kind {
        WeatherKind::Overcast => "Overcast",
        WeatherKind::Rain => "Rain",
        WeatherKind::Storm => "Storm",
        WeatherKind::Snow => "Snow",
        WeatherKind::Fog => "Fog",
        WeatherKind::Dust => "Dust storm",
        WeatherKind::Unknown => "A newer kind",
    }
}

/// `hours` (0 to 24) as a clock face shows it: `14:30`.
fn clock_text(hours: f64) -> String {
    let minutes = (hours.rem_euclid(24.0) * 60.0).round() as i64 % (24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// An hour typed as `14:30` or as `14.5`.
fn clock_hours(text: &str) -> Option<f64> {
    match text.trim().split_once(':') {
        Some((h, m)) => {
            let (h, m) = (h.trim().parse::<f64>().ok()?, m.trim().parse::<f64>().ok()?);
            ((0.0..=24.0).contains(&h) && (0.0..60.0).contains(&m)).then_some(h + m / 60.0)
        }
        None => crate::ui::num::locale_number(text),
    }
}

/// The sun slider's top, a tenth short of overhead. At exactly 90 degrees,
/// `90f32.to_radians()` lands a hair past a right angle and its cosine is
/// -4e-8: the sun's horizontal reach turns negative, it reads back with
/// its azimuth swung 180 degrees, and dragging it down again raised it on
/// the far side of the sky (found by #1669's review).
const MAX_SUN_ELEVATION: f32 = 89.9;

/// The camera's colour grade (#1669): three sliders over the record's
/// `grade_*` fields, whose ranges are the sanitiser's.
fn draw_grading(ui: &mut egui::Ui, env: &mut Environment, dirty: &mut bool) {
    use crate::basis::grading as g;
    fp_slider(
        ui,
        "Warmth",
        &mut env.grade_temperature,
        -g::TEMPERATURE_LIMIT,
        g::TEMPERATURE_LIMIT,
        dirty,
    )
    .on_hover_text(
        "Cooler to the left, warmer to the right. 0 is neutral; ±0.03 is already clear.",
    );
    fp_slider(
        ui,
        "Tint",
        &mut env.grade_tint,
        -g::TINT_LIMIT,
        g::TINT_LIMIT,
        dirty,
    )
    .on_hover_text(
        "Greener to the left, more magenta to the right. 0 is neutral; ±0.005 is already strong.",
    );
    fp_slider(
        ui,
        "Saturation",
        &mut env.grade_saturation,
        0.0,
        g::SATURATION_MAX,
        dirty,
    )
    .on_hover_text("1 is neutral, 0 grey, above 1 more vivid.");
    if ui
        .button("Neutral")
        .on_hover_text("Back to no grading at all.")
        .clicked()
    {
        env.grade_temperature = Fp(g::TEMPERATURE);
        env.grade_tint = Fp(g::TINT);
        env.grade_saturation = Fp(g::SATURATION);
        *dirty = true;
    }
}

/// What the world as built makes of a Berlin square, for the Region source
/// section to show (#1586).
#[derive(Clone, Copy)]
pub(super) struct BuiltGround<'a> {
    /// Berlin's ground under the world, once it has landed.
    pub berlin: Option<&'a crate::terrain::geo::GeoGround>,
    /// Whether the world has water - a terrain water layer - for Berlin's
    /// own to be drawn in (#1724).
    pub has_water: bool,
    /// Whether the record holds its square's buildings, trees and street
    /// furniture: seeded for the square and scene it has (#1647).
    pub seeded: bool,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_environment_tab(
    ui: &mut egui::Ui,
    env: &mut Environment,
    identity: &mut Option<crate::pds::WorldIdentity>,
    suggestions: super::identity::Suggestions,
    landing: &mut Option<DefaultLanding>,
    geo_source: &mut Option<GeoSource>,
    ground: BuiltGround<'_>,
    player_pose: Option<PlayerPose>,
    dirty: &mut bool,
    new_sound: &mut bool,
    audio_editor: &mut super::audio::AudioEditorState,
    assets: &mut super::assets::AssetPanel<'_>,
) {
    ui.heading("Environment");
    ui.add_space(4.0);

    // The world's own name and banner (#1783), first: what it is called.
    egui::CollapsingHeader::new(super::identity::header(identity.as_ref()))
        .id_salt(NAME_PART)
        .default_open(false)
        .open(opened_by_the_card(ui.ctx(), NAME_PART))
        .show(ui, |ui| {
            super::identity::draw_identity(ui, identity, suggestions, dirty)
        });

    egui::CollapsingHeader::new("Region source")
        .default_open(false)
        .show(ui, |ui| draw_region_source(ui, geo_source, ground, dirty));
    // A square of Berlin walks its landing ashore whatever the record says
    // (#1589).
    let berlin = geo_source
        .as_ref()
        .and_then(GeoSource::berlin_square)
        .is_some();
    egui::CollapsingHeader::new("Arrival point")
        .default_open(false)
        .show(ui, |ui| {
            draw_arrival_point(ui, landing, player_pose, berlin, dirty)
        });

    egui::CollapsingHeader::new("Indoors or outdoors")
        .default_open(env.indoors.is_some())
        .show(ui, |ui| indoors(ui, &mut env.indoors, dirty));
    let roof = env.indoors;

    egui::CollapsingHeader::new("Lighting & sky")
        .default_open(true)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors: the light here is the light outside, and \
                 as much of it comes in as you set above.",
                "This region is indoors and no daylight comes in, so nothing here \
                 shows. It is kept for the day you let some in.",
            );
            color_picker(ui, "Sun colour", &mut env.sun_color, dirty);
            sun_direction(ui, &mut env.sun_position, dirty);
            if env.time_of_day.is_some() {
                ui.label(
                    egui::RichText::new(
                        "With a time of day, the sun, the sky and the light here \
                         are the world at noon.",
                    )
                    .small()
                    .color(crate::ui::theme::current(ui.ctx()).text_weak),
                );
            }
            color_picker(ui, "Sky colour", &mut env.sky_color, dirty).on_hover_text(
                "The sky overhead. Toward the horizon it hazes into the fog colour, \
                 and a dark sky shows the stars.",
            );
            fp_slider(
                ui,
                "Sun illuminance",
                &mut env.sun_illuminance,
                0.0,
                50_000.0,
                dirty,
            )
            .on_hover_text(format!(
                "How bright the sun is, in lux. A dim one under a dark sky is the \
                 moon: under {} lux the sun's disc turns pale, and under {} lux it \
                 is the moon's.",
                crate::config::lighting::sky::SUN_LUX,
                crate::config::lighting::sky::MOON_LUX,
            ));
            fp_slider(
                ui,
                "Ambient brightness",
                &mut env.ambient_brightness,
                0.0,
                2_000.0,
                dirty,
            );
        });

    egui::CollapsingHeader::new("Time of day")
        .default_open(false)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors: the hour shows by the daylight that comes in.",
                "This region is indoors and no daylight comes in: every hour looks \
                 the same. What you set here is kept.",
            );
            time_of_day(ui, &mut env.time_of_day, dirty)
        });

    egui::CollapsingHeader::new("Weather")
        .default_open(false)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors, so the weather stays outside: no rain, no \
                 snow, no wind. Its clouds dim the daylight, and one hears it a little.",
                "This region is indoors and no daylight comes in, so nobody notices \
                 the weather. What you set here is kept.",
            );
            weather(ui, &mut env.weather, dirty)
        });

    egui::CollapsingHeader::new("Colour grading")
        .default_open(false)
        .show(ui, |ui| draw_grading(ui, env, dirty));

    egui::CollapsingHeader::new("Clouds")
        .default_open(false)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors: the clouds are seen through its windows and \
                 throw no shade on the floor. Their wind stays outside too.",
                "This region is indoors and no daylight comes in, so there are no \
                 clouds and no wind. What you set here is kept.",
            );
            fp_slider(ui, "Cover", &mut env.cloud_cover, 0.0, 1.0, dirty).on_hover_text(
                "The share of the sky the clouds cover: 0.3 is scattered cloud, 0.75 \
                 broken cloud with sunny gaps, 1 a whole overcast. The heavier the \
                 overcast, the fainter the shade it casts - none at all at 1.",
            );
            fp_slider(ui, "Density", &mut env.cloud_density, 0.0, 1.0, dirty).on_hover_text(
                "How thick each cloud is to look through, and so how much of the \
                 sun its shade takes off the ground below it.",
            );
            fp_slider(
                ui,
                "Edge softness",
                &mut env.cloud_softness,
                0.001,
                1.0,
                dirty,
            )
            .on_hover_text("Low for crisp towers, high for wisps and mist.");
            fp_slider(
                ui,
                "Drift speed (m/s)",
                &mut env.cloud_speed,
                0.0,
                50.0,
                dirty,
            );
            fp_slider(ui, "Size (m)", &mut env.cloud_scale, 10.0, 2_000.0, dirty).on_hover_text(
                "How wide the clouds are. Wide ones stand tall as well, about four \
                 tenths of this.",
            );
            fp_slider(
                ui,
                "Altitude (m)",
                &mut env.cloud_height,
                10.0,
                2_000.0,
                dirty,
            )
            .on_hover_text(
                "How high their undersides hang. One can fly into the clouds and out \
                 above them, and a hill taller than this stands in them.",
            );
            color_picker(ui, "Sunlit colour", &mut env.cloud_color, dirty)
                .on_hover_text("The colour of cloud the sun lights through.");
            color_picker(ui, "Shadow colour", &mut env.cloud_shadow_color, dirty).on_hover_text(
                "The colour of a cloud's thick underside, in the shade of the \
                     cloud above it - more of it under a low sun.",
            );

            ui.label(
                egui::RichText::new("Wind direction (XZ)")
                    .small()
                    .color(crate::ui::theme::current(ui.ctx()).text_weak),
            );
            let mut wind = env.cloud_wind_dir.0;
            ui.horizontal(|ui| {
                if ui
                    .add(
                        crate::ui::num::drag(&mut wind[0])
                            .speed(0.05)
                            .range(-10.0..=10.0),
                    )
                    .changed()
                {
                    *dirty = true;
                }
                if ui
                    .add(
                        crate::ui::num::drag(&mut wind[1])
                            .speed(0.05)
                            .range(-10.0..=10.0),
                    )
                    .changed()
                {
                    *dirty = true;
                }
            });
            env.cloud_wind_dir = Fp2(wind);

            ui.label(
                egui::RichText::new(
                    "The clouds take the sun's light and colour and haze into the \
                     horizon with the sky. Their shade drifts over the ground out to \
                     where the sun's shadows reach.",
                )
                .small()
                .color(crate::ui::theme::current(ui.ctx()).text_weak),
            );
        });

    egui::CollapsingHeader::new("Distance fog")
        .default_open(false)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors, where the air is clearer: one sees several \
                 times as far as it says here.",
                "This region is indoors, where the air is clearer: one sees several \
                 times as far as it says here. Without daylight the fog is dark.",
            );
            // #1268 f66. These six were the app's most jargon-dense
            // labels and the only surface an owner has for learning what
            // they control - and until `color_picker` returned a
            // `Response` (this issue) four of them COULD not carry a
            // hint at all. Extinction and inscattering are the two halves
            // of the same physical model and neither name says so.
            fp_slider(
                ui,
                "Visibility (m)",
                &mut env.fog_visibility,
                50.0,
                2_000.0,
                dirty,
            )
            .on_hover_text(
                "Roughly how far you can see before the fog closes in. Lower is \
                 hazier, and the sky and its clouds haze into the horizon sooner.",
            );
            color_picker_rgba(ui, "Fog colour", &mut env.fog_color, dirty).on_hover_text(
                "The colour distant things fade towards, and the sky's at the \
                 horizon. Alpha is how strongly the fog takes over at full distance.",
            );
            color_picker(ui, "Extinction", &mut env.fog_extinction, dirty).on_hover_text(
                "Which colours the air SWALLOWS with distance, per channel. Lower a \
                 channel and that colour survives further - a low blue gives warm, \
                 dusty air.",
            );
            color_picker(ui, "Inscattering", &mut env.fog_inscattering, dirty).on_hover_text(
                "Which colours the air ADDS back with distance, per channel - the \
                 light bouncing around in it. Raise blue for the usual hazy-blue \
                 horizon.",
            );
            color_picker_rgba(ui, "Sun glow", &mut env.fog_sun_color, dirty).on_hover_text(
                "The colour of the halo the fog picks up when you look towards the \
                 sun.",
            );
            fp_slider(
                ui,
                "Sun glow exponent",
                &mut env.fog_sun_exponent,
                0.0,
                200.0,
                dirty,
            )
            .on_hover_text(
                "How tightly that halo hugs the sun. Low spreads it across the whole \
                 sky; high keeps it to a small disc.",
            );
        });

    egui::CollapsingHeader::new("Beyond the edge")
        .default_open(false)
        .show(ui, |ui| {
            behind_a_roof(
                ui,
                roof,
                "This region is indoors: this is what one sees through its windows.",
                "This region is indoors and no daylight comes in: outside is only \
                 the dark. What you set here is kept.",
            );
            let mut goes_on = !env.open_edge;
            if ui
                .checkbox(&mut goes_on, "Land or sea goes on behind the edge")
                .on_hover_text(
                    "Hills, dunes, a range or open water to look at, made to go with \
                     your ground. Nobody can walk there. Without it your world ends \
                     at its edge and hangs in the sky.",
                )
                .changed()
            {
                env.open_edge = !goes_on;
                *dirty = true;
            }
        });

    egui::CollapsingHeader::new("Water (room-wide)")
        .default_open(false)
        .show(ui, |ui| {
            fp_slider(
                ui,
                "Detail normal - near tile",
                &mut env.water_normal_scale_near,
                0.0,
                4.0,
                dirty,
            );
            fp_slider(
                ui,
                "Detail normal - far tile",
                &mut env.water_normal_scale_far,
                0.0,
                1.0,
                dirty,
            );
            ui.label(
                egui::RichText::new(
                    "Near + far tiles blend by distance so the repeating-grid look \
                     disappears on long sightlines.",
                )
                .small()
                .color(crate::ui::theme::current(ui.ctx()).text_weak),
            );
            ui.add_space(4.0);
            fp_slider(
                ui,
                "Sun glitter",
                &mut env.water_sun_glitter,
                0.0,
                8.0,
                dirty,
            );
            color_picker(
                ui,
                "Crest scatter tint",
                &mut env.water_scatter_color,
                dirty,
            );
            ui.add_space(4.0);
            fp_slider(
                ui,
                "Shoreline foam width (m)",
                &mut env.water_shore_foam_width,
                0.0,
                8.0,
                dirty,
            );
            ui.label(
                egui::RichText::new(
                    "Shoreline foam fades in where water meets terrain, over \
                     this many metres of water depth. 0 disables it.",
                )
                .small()
                .color(crate::ui::theme::current(ui.ctx()).text_weak),
            );
        });

    egui::CollapsingHeader::new("Ambient audio")
        .default_open(false)
        .show(ui, |ui| {
            const WIND: &str = "This region is indoors: the wind your world was born \
                with stays outside. A sound you made or chose yourself plays as it is.";
            behind_a_roof(ui, roof, WIND, WIND);
            super::audio::draw_audio_bridge(
                ui,
                &mut env.ambient_audio,
                super::audio_slots::ENVIRONMENT_SALT,
                "World ambient",
                super::audio::AudioSlotKind::WorldAmbient,
                dirty,
                audio_editor,
                assets,
            );
            ui.add_space(6.0);
            *new_sound = ui
                .button("New sound for this world")
                .on_hover_text(
                    "Gives your world a new air, new birds, water and wind \
                     around its arrival, and new work and music at its \
                     buildings. What you made sound yourself stays as it is. \
                     Press it again for others, or undo to have the old ones \
                     back.",
                )
                .clicked();
        });
}

/// The arrival-point editor (#773). Toggling it off clears the pose back
/// to `None` (legacy origin scatter); toggling on seeds it from the
/// player's current pose when available so the common "land people where
/// I'm standing" flow is one click. Height defaults to drop-pin (follows
/// the terrain at X/Z) so the pose survives later terrain edits.
fn draw_arrival_point(
    ui: &mut egui::Ui,
    landing: &mut Option<DefaultLanding>,
    player_pose: Option<PlayerPose>,
    berlin: bool,
    dirty: &mut bool,
) {
    let mut enabled = landing.is_some();
    if ui
        .checkbox(&mut enabled, "Set a custom arrival point")
        .on_hover_text(
            "Where visitors come to rest when they enter without a specific \
             destination link - including through another world's gateway. \
             Off: they scatter near the world origin.",
        )
        .changed()
    {
        *landing = enabled.then(|| match player_pose {
            Some(p) => DefaultLanding {
                pos: Fp2([p.x, p.z]),
                y: p.inside.then_some(Fp(p.y)),
                yaw_deg: Fp(p.yaw_deg),
                ..Default::default()
            },
            None => DefaultLanding::default(),
        });
        *dirty = true;
    }

    let Some(l) = landing.as_mut() else {
        return;
    };

    if let Some(p) = player_pose
        && ui
            .button("⟲ Set to my position & facing")
            .on_hover_text("Stamp your avatar's current spot and heading.")
            .clicked()
    {
        l.pos = Fp2([p.x, p.z]);
        l.yaw_deg = Fp(p.yaw_deg);
        // Only overwrite the height when the owner is pinning one;
        // a drop-pin pose keeps following the terrain.
        if l.y.is_some() || p.inside {
            l.y = Some(Fp(p.y));
        }
        *dirty = true;
    }

    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label("X");
        if ui
            .add(crate::ui::num::drag(&mut l.pos.0[0]).speed(0.25))
            .changed()
        {
            *dirty = true;
        }
        ui.label("Z");
        if ui
            .add(crate::ui::num::drag(&mut l.pos.0[1]).speed(0.25))
            .changed()
        {
            *dirty = true;
        }
    });

    ui.horizontal(|ui| {
        ui.label("Facing (°)");
        if ui
            .add(
                crate::ui::num::drag(&mut l.yaw_deg.0)
                    .speed(1.0)
                    .range(0.0..=360.0),
            )
            .on_hover_text(
                "0° faces −Z, 90° faces −X: the facing turns counter-clockwise seen \
                 from above.",
            )
            .changed()
        {
            *dirty = true;
        }
    });

    let mut pin = l.y.is_some();
    if ui
        .checkbox(&mut pin, "Pin exact height")
        .on_hover_text(
            "Off: height follows the terrain at (X, Z) - best for ground-level \
             spots. On: use a fixed Y, for a platform or rooftop.",
        )
        .changed()
    {
        l.y = pin.then(|| Fp(player_pose.map(|p| p.y).unwrap_or(0.0)));
        *dirty = true;
    }
    if let Some(y) = l.y.as_mut() {
        ui.horizontal(|ui| {
            ui.label("Y");
            if ui.add(crate::ui::num::drag(&mut y.0).speed(0.25)).changed() {
                *dirty = true;
            }
        });
    }

    let mut tilt = l.pitch_deg.is_some();
    if ui
        .checkbox(&mut tilt, "Set the camera's tilt")
        .on_hover_text(
            "Off: a visitor's camera arrives at its usual tilt, looking a little \
             down at them. On: it arrives looking down this many degrees - less \
             to show something tall ahead in full.",
        )
        .changed()
    {
        l.pitch_deg = tilt.then(|| Fp(crate::basis::view::ORBIT_PITCH.to_degrees().round()));
        *dirty = true;
    }
    if let Some(pitch) = l.pitch_deg.as_mut() {
        ui.horizontal(|ui| {
            ui.label("Tilt (°)");
            if ui
                .add(
                    crate::ui::num::drag(&mut pitch.0)
                        .speed(0.25)
                        .range(DefaultLanding::pitch_range_deg()),
                )
                .on_hover_text("Degrees below level: 0 looks straight ahead, below 0 looks up.")
                .changed()
            {
                *dirty = true;
            }
        });
    }

    if berlin {
        // Shown as it acts: a square of Berlin walks its landing to open,
        // dry ground however the record is set.
        let mut always = true;
        ui.add_enabled(
            false,
            egui::Checkbox::new(&mut always, "Keep visitors out of water"),
        )
        .on_disabled_hover_text(
            "On a square of Berlin, visitors always arrive on open, dry ground: off \
             the water and the streets.",
        );
    } else if ui
        .checkbox(&mut l.avoid_water, "Keep visitors out of water")
        .on_hover_text(
            "On: where the ground puts this spot in water or on a cliff, visitors \
             arrive on the nearest dry, gentle ground instead, still looking at \
             the world's landmark if this spot does. A seeded world's arrival \
             does. Off: they arrive exactly here.",
        )
        .changed()
    {
        *dirty = true;
    }
}

/// What the Region source section says of Berlin's water (#1586, #1724):
/// the levels its bodies lie at - one, or the range of several - and
/// whether the world draws them, which only a world with water does.
fn berlin_water_text(levels: &[f32], drawn: bool) -> String {
    let (low, high) = levels
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), &level| {
            (low.min(level), high.max(level))
        });
    let (low, high) = (format!("{low:.1}"), format!("{high:.1}"));
    let at = match levels.len() {
        0 => return "No water in this square".to_owned(),
        _ if low == high => format!("Water at {low} m"),
        bodies => format!("Water in {bodies} bodies, {low} to {high} m"),
    };
    if drawn {
        format!("{at} above sea level")
    } else {
        format!("{at}, not drawn: this world has none")
    }
}

/// The body of the Region source section: build this region from a square
/// of real Berlin, at real scale, or from its seed as before. The square is
/// set by its side and by its middle's latitude and longitude (#1599),
/// which anyone can read off a web map.
///
/// Every square it writes lies wholly inside Berlin: a drawn one by
/// construction, an edited one moved by [`Coverage::nearest`] to the
/// closest place it fits - the same rule the record sanitiser applies, so
/// an edit is never rewritten under the owner on the next round trip. A
/// moved square is seeded anew once its data lands (#1647): the old
/// square's buildings, trees and street furniture leave the record then.
fn draw_region_source(
    ui: &mut egui::Ui,
    source: &mut Option<GeoSource>,
    ground: BuiltGround<'_>,
    dirty: &mut bool,
) {
    let weak = crate::ui::theme::current(ui.ctx()).text_weak;
    // A dataset a newer version wrote: shown, kept, and never edited here.
    if let Some(other) = source.as_ref().filter(|s| s.dataset != BERLIN) {
        ui.label(format!(
            "Dataset \"{}\" needs a newer version.",
            other.dataset
        ));
        if ui
            .button("Build from the seed instead")
            .on_hover_text("Forget the other dataset's square.")
            .clicked()
        {
            *source = None;
            *dirty = true;
        }
        return;
    }

    let mut berlin = source.is_some();
    if ui
        .checkbox(&mut berlin, "Build from real Berlin")
        .on_hover_text("Terrain, land use and water from a square of Berlin, at real scale.")
        .changed()
    {
        *source = berlin.then(|| GeoSource::berlin(drawn_square(fresh_seed())));
        *dirty = true;
    }
    let Some(current) = source.as_mut() else {
        return;
    };
    let square = current.square();

    let (centre_e, centre_n) = square.centre();
    let borough = Coverage::berlin()
        .borough_at(centre_e, centre_n)
        .map_or("Berlin", |b| b.name());
    ui.label(format!("{} square in {borough}", side_text(square.size_m)))
        .on_hover_text(format!(
            "E {} to {}, N {} to {} (ETRS89 / UTM 33N)",
            square.min_e,
            square.max_e(),
            square.min_n,
            square.max_n()
        ));
    if ui
        .button("Draw another square")
        .on_hover_text("Another square of this side, anywhere inside Berlin.")
        .clicked()
    {
        *current = current.moved_to(another_square(square.size_m, fresh_seed()));
        *dirty = true;
    }

    // Typed values apply when typing ends (Enter, or leaving the field):
    // applied per keystroke, the first digit of a new latitude is far off
    // the map, and every keystroke after it would start from where that one
    // was put. Dragging still applies as it goes.
    let memory = ui.make_persistent_id("region-middle");
    let asked = ui.data(|d| d.get_temp::<AskedMiddle>(memory));
    let (lat, lon) = middle_shown(square, asked);
    let (mut side, mut new_lat, mut new_lon) = (square.size_m, lat, lon);
    let (mut resized, mut lat_edited, mut lon_edited) = (false, false, false);
    egui::Grid::new("region-square")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label("Side");
            resized = ui
                .add(
                    crate::ui::num::drag(&mut side)
                        .range(SIZE_MIN_M..=SIZE_MAX_M)
                        .speed(f64::from(SIZE_STEP_M))
                        .suffix(" m")
                        .update_while_editing(false),
                )
                .on_hover_text("Steps of 10 m; the middle stays.")
                .changed();
            ui.end_row();
            lat_edited = degrees_field(ui, "Latitude", &mut new_lat, lat, "\u{b0} N");
            lon_edited = degrees_field(ui, "Longitude", &mut new_lon, lon, "\u{b0} E");
        });
    let edited = if resized {
        resized_keeping_centre(square, side)
    } else if lat_edited || lon_edited {
        let moved = moved_middle(square, (new_lat, new_lon), lat_edited);
        if let Some((_, asked)) = moved {
            ui.data_mut(|d| d.insert_temp(memory, asked));
        }
        moved.map(|(square, _)| square)
    } else {
        None
    };
    if let Some(edited) = edited.filter(|m| *m != square) {
        *current = current.moved_to(edited);
        *dirty = true;
    }

    // What Berlin makes of the world's water (#1586, #1724).
    if let Some(berlin) = ground.berlin {
        let levels: Vec<f32> = berlin.water().iter().map(|body| body.level).collect();
        ui.label(berlin_water_text(&levels, ground.has_water));
    }

    // Berlin's buildings, trees and street furniture, seeded into the
    // record (#1647).
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(seeding_text(ground))
            .small()
            .color(weak),
    )
    .on_hover_text(
        "Seeded once, from Berlin's data for this square, and saved with the world. \
             Drawing another square, or making a new world, seeds them anew.",
    );

    ui.label(
        egui::RichText::new("Map data: Geoportal Berlin, dl-de/zero-2.0")
            .small()
            .color(weak),
    );
}

/// How far a drag of one pixel moves the square's middle (degrees): about
/// 11 m of latitude and 7 m of longitude, in Berlin.
const DEGREES_PER_DRAG: f64 = 0.0001;

/// The decimals a latitude or longitude is shown with: a tenth of a metre
/// or finer, so the number shown, written back, lands on the same metre.
const DEGREE_DECIMALS: usize = 6;

/// One coordinate of the square's middle in the Region source grid,
/// labelled `label`: `value`, shown as `shown`, edited in degrees, `suffix`
/// after it. Whether the owner changed it: a commit of the number it shows,
/// by a click in and out (which egui writes back) or by typing that number,
/// is no change.
fn degrees_field(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    shown: f64,
    suffix: &str,
) -> bool {
    ui.label(label);
    let changed = ui
        .add(
            crate::ui::num::drag(value)
                .custom_parser(degrees)
                .speed(DEGREES_PER_DRAG)
                .fixed_decimals(DEGREE_DECIMALS)
                .suffix(suffix)
                .update_while_editing(false),
        )
        .on_hover_text("Of the square's middle.")
        .changed();
    ui.end_row();
    changed && !same_shown(*value, shown)
}

/// Whether `value` is what a field showing `shown` reads as, to its
/// [`DEGREE_DECIMALS`].
fn same_shown(value: f64, shown: f64) -> bool {
    let scale = 10f64.powi(DEGREE_DECIMALS as i32);
    (value - (shown * scale).round() / scale).abs() < 1e-9
}

/// A typed latitude or longitude: degrees, a degree sign and an `N` or `E`
/// allowed after it, and a lone comma read as the decimal comma - no
/// coordinate has a thousands group, and the locale reader would take
/// `52,520` for fifty-two thousand.
fn degrees(text: &str) -> Option<f64> {
    let number = text
        .trim()
        .trim_end_matches(['N', 'n', 'E', 'e'])
        .trim_end()
        .trim_end_matches('\u{b0}')
        .trim();
    crate::ui::num::locale_number(&number.replacen(',', ".", 1))
}

/// What the owner last asked of the square's middle (#1599), and the
/// square that answer produced. While the square is still that one, the
/// fields show what was asked rather than a reading off a square rounded to
/// whole metres or moved to fit the map: a slow drag of one coordinate
/// leaves the other where the owner put it, and a latitude dragged off the
/// map and back brings the square back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AskedMiddle {
    lat: f64,
    lon: f64,
    square: GeoSquare,
}

/// The middle the fields show for `square`: the owner's, where `asked`
/// produced `square`, else `square`'s own.
fn middle_shown(square: GeoSquare, asked: Option<AskedMiddle>) -> (f64, f64) {
    match asked {
        Some(asked) if asked.square == square => (asked.lat, asked.lon),
        _ => {
            let (e, n) = square.centre();
            geodata::latlon::to_lat_lon(e, n)
        }
    }
}

/// `square` moved to the middle `(lat, lon)` (see [`centred_at`]), and what
/// to remember of the asking: the middle as asked where the square sits on
/// it, else - moved to fit the map - the edited coordinate as the square
/// took it (`lat_edited`, else the longitude) and the other as asked.
fn moved_middle(
    square: GeoSquare,
    (lat, lon): (f64, f64),
    lat_edited: bool,
) -> Option<(GeoSquare, AskedMiddle)> {
    let moved = centred_at(square, lat, lon)?;
    let (e, n) = moved.centre();
    let (asked_e, asked_n) = grid_of(lat, lon)?;
    let asked = if (asked_e - e).abs() <= 1.0 && (asked_n - n).abs() <= 1.0 {
        (lat, lon)
    } else {
        let (took_lat, took_lon) = geodata::latlon::to_lat_lon(e, n);
        if lat_edited {
            (took_lat, lon)
        } else {
            (lat, took_lon)
        }
    };
    Some((
        moved,
        AskedMiddle {
            lat: asked.0,
            lon: asked.1,
            square: moved,
        },
    ))
}

/// What the Region source says of Berlin's buildings, trees and street
/// furniture (#1647): in the record, waiting on the square's data, or left
/// out for a street level that did not all land.
fn seeding_text(ground: BuiltGround<'_>) -> &'static str {
    let level = ground
        .berlin
        .and_then(crate::terrain::geo::GeoGround::street_level);
    if ground.seeded {
        "Berlin's buildings, trees and street furniture are this world's own: edit them \
         under Placements."
    } else if level.is_some_and(|level| !level.is_complete()) {
        "Berlin's buildings, trees and street furniture are not seeded: part of this \
         square's data could not be fetched. They are seeded once all of it can be."
    } else {
        "Berlin's buildings, trees and street furniture are seeded when this square's data \
         lands."
    }
}

/// "250 m", "1.25 km".
fn side_text(size_m: u32) -> String {
    if size_m < 1_000 {
        format!("{size_m} m")
    } else {
        format!("{:.2} km", f64::from(size_m) / 1_000.0)
    }
}

/// A square drawn as a seeded region draws one, from `seed` (#1589).
fn drawn_square(seed: u64) -> GeoSquare {
    crate::seeded::RegionSource::for_seed(seed).square()
}

/// A square of side `side` (m) anywhere inside Berlin, where `draw` puts it,
/// for "Draw another square": the owner's side kept, every position where
/// it fits as likely as any other. A side that fits nowhere - none the
/// editor writes - draws as a seeded region does.
fn another_square(side: u32, draw: u64) -> GeoSquare {
    Coverage::berlin()
        .place(side, draw)
        .unwrap_or_else(|| drawn_square(draw))
}

/// The grid point of `(lat, lon)` (degrees), brought within the band the
/// projection holds in: `None` for a coordinate that is no number.
fn grid_of(lat: f64, lon: f64) -> Option<(f64, f64)> {
    (lat.is_finite() && lon.is_finite())
        .then(|| geodata::latlon::to_grid(lat.clamp(-80.0, 84.0), lon.clamp(-15.0, 45.0)))
}

/// A seed for an owner's "draw another": the clock and a counter, so two
/// clicks in one millisecond still differ. Not a seeded region's draw - the
/// square it makes is stored in the record.
fn fresh_seed() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLICKS: AtomicU64 = AtomicU64::new(0);
    let micros = chrono::Utc::now().timestamp_micros() as u64;
    micros
        ^ CLICKS
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// `square` at side `side` (made drawable: a whole 10 m in range), centred
/// where it was if it fits there, else as near as it fits.
fn resized_keeping_centre(square: GeoSquare, side: u32) -> Option<GeoSquare> {
    let side = geodata::square::snap_size(side);
    let (centre_e, centre_n) = square.centre();
    let half = f64::from(side) / 2.0;
    Coverage::berlin().nearest(
        side,
        (centre_e - half).round() as i64,
        (centre_n - half).round() as i64,
    )
}

/// `square` with its middle at latitude `lat` and longitude `lon`
/// (degrees, ETRS89), or as near there as it fits inside Berlin. A point
/// far off the map is first brought within the band its projection holds
/// in; the square then lands where it fits nearest.
fn centred_at(square: GeoSquare, lat: f64, lon: f64) -> Option<GeoSquare> {
    let (e, n) = grid_of(lat, lon)?;
    let half = f64::from(square.size_m) / 2.0;
    Coverage::berlin().nearest(
        square.size_m,
        (e - half).round() as i64,
        (n - half).round() as i64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::headless::Headless as _;
    use std::f32::consts::FRAC_1_SQRT_2;

    /// The hour slider's clock face (#1677): shown as hours and minutes,
    /// midnight as 00:00 however it is reached, and typed as `14:30`, as
    /// `14,5` or as `14.5` - nothing off the clock face.
    #[test]
    fn the_hour_reads_and_types_as_a_clock_face() {
        assert_eq!(clock_text(14.5), "14:30");
        assert_eq!(clock_text(24.0), "00:00");
        assert_eq!(clock_text(23.999), "00:00");
        assert_eq!(clock_hours("14:30"), Some(14.5));
        assert_eq!(clock_hours(" 7 : 15 "), Some(7.25));
        assert_eq!(clock_hours("14,5"), Some(14.5));
        assert_eq!(clock_hours("14.5"), Some(14.5));
        for off in ["-1:30", "25:00", "12:60", "noon"] {
            assert_eq!(clock_hours(off), None, "{off}");
        }
    }

    #[test]
    fn region_squares_drawn_resized_or_moved_lie_inside_berlin() {
        let coverage = Coverage::berlin();
        for seed in 0..32 {
            // Turned on, a square is drawn as a seeded region's: a kilometre
            // (#1637).
            let square = drawn_square(seed);
            assert!(coverage.contains(&square), "seed {seed}: {square:?}");
            assert_eq!(square.size_m, geodata::square::SEEDED_SIZE_M);
            for side in [SIZE_MIN_M, 1_000, SIZE_MAX_M] {
                let resized = resized_keeping_centre(square, side).unwrap();
                assert!(coverage.contains(&resized) && resized.size_m == side);
                // Drawn again, it keeps the side it was given.
                let another = another_square(side, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                assert!(coverage.contains(&another) && another.size_m == side);
            }
        }
        // Resizing in place keeps the centre when the new size fits there.
        let dom = GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        let smaller = resized_keeping_centre(dom, 500).unwrap();
        assert_eq!(smaller.centre(), dom.centre());
        // A side off the 10 m step is snapped onto it.
        assert_eq!(resized_keeping_centre(dom, 1_003).unwrap().size_m, 1_000);
        // A middle typed off the map - the equator, the poles, nonsense -
        // lands on it, or changes nothing.
        for (lat, lon) in [(0.0, 0.0), (90.0, 13.4), (52.5, 180.0), (-90.0, -180.0)] {
            let moved = centred_at(dom, lat, lon).unwrap();
            assert!(coverage.contains(&moved), "({lat}, {lon}): {moved:?}");
        }
        assert_eq!(centred_at(dom, f64::NAN, 13.4), None);
        // Its own middle leaves it where it is.
        let (e, n) = dom.centre();
        let (lat, lon) = geodata::latlon::to_lat_lon(e, n);
        assert_eq!(centred_at(dom, lat, lon), Some(dom));
    }

    /// A middle typed as latitude and longitude (#1599) puts the square's
    /// middle within a metre of it - the square sits on whole metres -
    /// wherever in Berlin it is typed, at any size that fits there.
    #[test]
    fn a_typed_middle_lands_within_a_metre_of_it() {
        let dom = GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        };
        // The Brandenburg Gate, Hermannplatz, Spandau's old town, the
        // Mueggelsee's north shore.
        for (lat, lon) in [
            (52.516_275, 13.377_704),
            (52.487_2, 13.424_3),
            (52.536_0, 13.205_0),
            (52.445_0, 13.640_0),
        ] {
            let moved = centred_at(dom, lat, lon).unwrap();
            let (e, n) = moved.centre();
            let (got_lat, got_lon) = geodata::latlon::to_lat_lon(e, n);
            // A metre is about 9e-6 degrees of latitude and 1.5e-5 of
            // longitude here.
            assert!(
                (got_lat - lat).abs() < 9e-6 && (got_lon - lon).abs() < 1.5e-5,
                "({lat}, {lon}) put the middle at ({got_lat}, {got_lon})"
            );
        }
    }

    /// The panel's edit of the middle as a frame makes it: one field given
    /// `lat` or `lon` - a drag's value is egui's own running total from
    /// where the drag began, which the panel's writes do not touch - the
    /// other as shown, the square moved to fit and the asking remembered.
    fn frame(
        square: GeoSquare,
        asked: Option<AskedMiddle>,
        (lat, lon): (Option<f64>, Option<f64>),
    ) -> (GeoSquare, Option<AskedMiddle>) {
        let shown = middle_shown(square, asked);
        let middle = (lat.unwrap_or(shown.0), lon.unwrap_or(shown.1));
        match moved_middle(square, middle, lat.is_some()) {
            Some((moved, asked)) => (moved, Some(asked)),
            None => (square, asked),
        }
    }

    /// A latitude dragged off the map and back - or typed off it and back -
    /// returns the square to where it started (#1599, the critic's HIGH):
    /// the longitude shown is the one the owner left, not one read back off
    /// the square while it slid along the map's edge to fit.
    #[test]
    fn a_latitude_dragged_off_the_map_and_back_leaves_the_square_where_it_was() {
        let start = GeoSquare {
            min_e: 387_500,
            min_n: 5_830_000,
            size_m: 1_000,
        };
        let (lat, lon) = middle_shown(start, None);
        let (mut square, mut asked) = (start, None);
        // A tenth of a degree north, past the map's edge, and back.
        for k in (1..=100).chain((0..100).rev()) {
            (square, asked) = frame(square, asked, (Some(lat + 0.001 * f64::from(k)), None));
            assert!(Coverage::berlin().contains(&square));
            assert_eq!(middle_shown(square, asked).1, lon, "the longitude held");
        }
        assert_eq!(square, start);
        // Typed far off the map, then typed back.
        let (far, asked) = moved_middle(start, (60.0, lon), true).unwrap();
        assert_ne!(far, start);
        let (back, _) = moved_middle(far, (lat, middle_shown(far, Some(asked)).1), true).unwrap();
        assert_eq!(back, start);
    }

    /// A slow drag of one coordinate - a pixel a frame - leaves the other
    /// where it was (the critic's MEDIUM): read back off each whole-metre
    /// square, it drifted 70 m along the grid in 300 frames.
    #[test]
    fn a_slow_drag_of_one_coordinate_leaves_the_other() {
        let start = GeoSquare {
            min_e: 391_000,
            min_n: 5_814_500,
            size_m: 500,
        };
        let (lat0, lon0) = middle_shown(start, None);
        let step = |k: u32| DEGREES_PER_DRAG * f64::from(k);
        // The latitude dragged north.
        let (mut square, mut asked) = (start, None);
        for k in 1..=300 {
            (square, asked) = frame(square, asked, (Some(lat0 + step(k)), None));
        }
        let (e, n) = square.centre();
        assert_eq!(middle_shown(square, asked), (lat0 + step(300), lon0));
        let on = geodata::latlon::to_lat_lon(e, n).1;
        assert!((on - lon0).abs() < 1.5e-5, "the square stayed on it: {on}");
        // The longitude dragged east.
        let (mut square, mut asked) = (start, None);
        for k in 1..=300 {
            (square, asked) = frame(square, asked, (None, Some(lon0 + step(k))));
        }
        let (e, n) = square.centre();
        assert_eq!(middle_shown(square, asked), (lat0, lon0 + step(300)));
        let on = geodata::latlon::to_lat_lon(e, n).0;
        assert!((on - lat0).abs() < 9e-6, "the square stayed on it: {on}");
    }

    /// The number a field shows, written back - egui writes it on a click
    /// in and out, and an owner may type it - lands on the same metre, so
    /// no square moves and the record stays clean (the critic's MEDIUM: at
    /// five decimals, one square in ten moved).
    #[test]
    fn the_number_shown_written_back_moves_nothing() {
        let scale = 10f64.powi(DEGREE_DECIMALS as i32);
        let round = |v: f64| (v * scale).round() / scale;
        for min_e in (370_000..410_000).step_by(997) {
            for min_n in (5_805_000..5_835_000).step_by(1_499) {
                let square = GeoSquare {
                    min_e,
                    min_n,
                    size_m: 500,
                };
                if !Coverage::berlin().contains(&square) {
                    continue;
                }
                let (lat, lon) = middle_shown(square, None);
                assert!(same_shown(round(lat), lat) && same_shown(round(lon), lon));
                assert_eq!(centred_at(square, round(lat), lon), Some(square));
                assert_eq!(centred_at(square, lat, round(lon)), Some(square));
            }
        }
        assert!(!same_shown(52.4872, 52.4871));
    }

    /// A latitude or longitude reads a lone comma as the decimal comma -
    /// the locale reader took `52,520` for fifty-two thousand five hundred
    /// and twenty, and put the square on the map's north edge - and takes
    /// the degree sign and the hemisphere a field shows.
    #[test]
    fn a_typed_coordinate_reads_its_comma_as_a_decimal_comma() {
        assert_eq!(degrees("52,520"), Some(52.52));
        assert_eq!(degrees("13,42480"), Some(13.4248));
        assert_eq!(degrees(" 52.487100\u{b0} N "), Some(52.4871));
        assert_eq!(degrees("13.4248 E"), Some(13.4248));
        assert_eq!(degrees("-52,5"), Some(-52.5));
        assert_eq!(degrees("Berlin"), None);
    }

    #[test]
    fn side_text_reads_metres_then_kilometres() {
        assert_eq!(side_text(250), "250 m");
        assert_eq!(side_text(1_000), "1.00 km");
        assert_eq!(side_text(19_000), "19.00 km");
    }

    /// Drawn with no input, the section writes nothing - not the source,
    /// not the dirty flag - whatever the source is (#1390's rule for every
    /// editor widget: a value the owner did not touch is not rewritten).
    /// #1724: the section says the level Berlin's water lies at, or the
    /// range of its bodies' levels, and whether the world draws it.
    #[test]
    fn berlins_water_is_told_by_its_levels() {
        assert_eq!(berlin_water_text(&[], true), "No water in this square");
        assert_eq!(
            berlin_water_text(&[30.54, 30.51], true),
            "Water at 30.5 m above sea level",
            "two bodies at one tenth's level read as one level"
        );
        assert_eq!(
            berlin_water_text(&[32.5, 30.5, 32.82], true),
            "Water in 3 bodies, 30.5 to 32.8 m above sea level"
        );
        assert_eq!(
            berlin_water_text(&[41.5], false),
            "Water at 41.5 m, not drawn: this world has none"
        );
    }

    #[test]
    fn an_untouched_region_source_writes_nothing() {
        let berlin = Some(GeoSource::berlin(GeoSquare {
            min_e: 391_000,
            min_n: 5_819_500,
            size_m: 1_000,
        }));
        let other = Some(GeoSource {
            dataset: "hamburg".into(),
            min_e: 1,
            min_n: 2,
            size_m: 3,
            ..Default::default()
        });
        // Berlin's ground as built (#1586) is read, never written: with a
        // whole street level and with one that left a layer out (#1647).
        let water = vec![Some(geodata::berlin::LandUse::Water); 4];
        let heights = bevy_symbios_ground::HeightMap::new(2, 2, 2.0);
        let wet = crate::terrain::geo::GeoGround::from_cover(
            2,
            2.0,
            water.clone(),
            crate::terrain::geo::GeoGround::water_of_cover(&heights, &water, 30.5),
        );
        let dry = crate::terrain::geo::GeoGround::from_cover(2, 2.0, vec![None; 4], Vec::new());
        let level =
            crate::terrain::geo::street_level::StreetLevel::new(Vec::new(), Vec::new(), Vec::new());
        let whole = dry.clone().with_street_level(level.clone());
        let mut partial = level;
        partial.mark_incomplete();
        let partial = dry.clone().with_street_level(partial);
        let grounds = [None, Some(&wet), Some(&dry), Some(&whole), Some(&partial)]
            .into_iter()
            .flat_map(|berlin| {
                [(true, true), (false, false), (true, false)].map(|(has_water, seeded)| {
                    BuiltGround {
                        berlin,
                        has_water,
                        seeded,
                    }
                })
            });
        let mut seeded = berlin.clone();
        if let Some(source) = seeded.as_mut() {
            source.seeded = Some(7);
        }
        for start in [None, berlin, other, seeded] {
            for ground in grounds.clone() {
                let ctx = egui::Context::default();
                let mut source = start.clone();
                let mut dirty = false;
                let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                    draw_region_source(ui, &mut source, ground, &mut dirty);
                });
                assert_eq!(source, start);
                assert!(!dirty);
            }
        }
    }

    /// The weather shown and not touched (#1735, the rule of every editor
    /// widget: a value the owner did not touch is not rewritten): none, the
    /// default, a dust storm here an eighth of the time, a standing one, a
    /// share between two steps of the wire's grid, and a kind a newer
    /// client wrote.
    #[test]
    fn an_untouched_weather_writes_nothing() {
        use crate::pds::{Weather, WeatherKind};
        let rare = Weather {
            kind: WeatherKind::Dust,
            intensity: Fp(0.7),
            spell_minutes: Fp(20.0),
            share: Fp(0.125),
        };
        let starts = [
            None,
            Some(Weather::default()),
            Some(rare),
            Some(Weather {
                spell_minutes: Fp(0.0),
                ..rare
            }),
            Some(Weather {
                share: Fp(0.333_33),
                ..rare
            }),
            Some(Weather {
                kind: WeatherKind::Unknown,
                ..rare
            }),
        ];
        for start in starts {
            let ctx = egui::Context::default();
            let mut drawn = start;
            let mut dirty = false;
            let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                weather(ui, &mut drawn, &mut dirty);
            });
            assert_eq!(drawn, start);
            assert!(!dirty, "{start:?}");
        }
    }

    /// The arrival point shown and not touched (#1777, the rule of every
    /// editor widget): none, the default, a seeded viewpoint's - its tilt and
    /// its keep out of water set - a Berlin square's negative facing over a
    /// pinned height, and a tilt past the camera's limits, each with the
    /// owner's pose to hand and without, and on a square of Berlin.
    #[test]
    fn an_untouched_arrival_point_writes_nothing() {
        let viewpoint = DefaultLanding {
            pos: Fp2([-86.8124, -54.6378]),
            y: None,
            yaw_deg: Fp(300.0),
            pitch_deg: Some(Fp(16.0)),
            avoid_water: true,
        };
        let starts = [
            None,
            Some(DefaultLanding::default()),
            Some(viewpoint),
            Some(DefaultLanding {
                yaw_deg: Fp(-144.5),
                y: Some(Fp(31.25)),
                ..viewpoint
            }),
            Some(DefaultLanding {
                pitch_deg: Some(Fp(120.0)),
                ..viewpoint
            }),
        ];
        let pose = PlayerPose {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            yaw_deg: 45.0,
            inside: false,
        };
        for (player_pose, berlin) in [(None, false), (Some(pose), false), (Some(pose), true)] {
            for start in starts {
                let ctx = egui::Context::default();
                let mut drawn = start;
                let mut dirty = false;
                let _ = ctx.run_headless(egui::RawInput::default(), |ui| {
                    draw_arrival_point(ui, &mut drawn, player_pose, berlin, &mut dirty);
                });
                assert_eq!(drawn, start);
                assert!(!dirty, "{start:?}");
            }
        }
    }

    /// The pose yaw must invert the spawn path's
    /// `Quat::from_rotation_y(yaw_deg.to_radians())` for every heading, so a
    /// captured landing faces exactly where the owner was looking.
    #[test]
    fn yaw_extraction_inverts_spawn_rotation() {
        for deg in [0.0_f32, 30.0, 45.0, 90.0, 135.0, 180.0, 225.0, 359.0] {
            let tf = Transform::from_rotation(Quat::from_rotation_y(deg.to_radians()));
            let pose = PlayerPose::from_transform(&tf);
            let mut diff = (pose.yaw_deg - deg).rem_euclid(360.0);
            diff = diff.min(360.0 - diff);
            assert!(diff < 0.01, "deg {deg} round-tripped to {}", pose.yaw_deg);
        }
    }

    /// A surface tilt (chassis rested on a slope) must not corrupt the yaw:
    /// the XZ projection discards the pitch the normal-alignment adds.
    #[test]
    fn yaw_survives_surface_tilt() {
        let tilt = Quat::from_rotation_arc(Vec3::Y, Vec3::new(0.3, 1.0, 0.0).normalize());
        let yaw = Quat::from_rotation_y(90.0_f32.to_radians());
        let tf = Transform::from_rotation(tilt * yaw);
        let pose = PlayerPose::from_transform(&tf);
        let mut diff = (pose.yaw_deg - 90.0).rem_euclid(360.0);
        diff = diff.min(360.0 - diff);
        assert!(diff < 1.0, "tilted yaw drifted to {}", pose.yaw_deg);
    }

    #[test]
    fn position_is_copied_verbatim() {
        let tf =
            Transform::from_xyz(3.0, 5.0, -7.0).with_rotation(Quat::from_rotation_y(FRAC_1_SQRT_2));
        let pose = PlayerPose::from_transform(&tf);
        assert_eq!((pose.x, pose.y, pose.z), (3.0, 5.0, -7.0));
    }
}
