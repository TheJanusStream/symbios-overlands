//! `--figures`: the pictures of the avatar window's studio (#2121), eight or eighty of them in one sheet.
//!
//! It asks the game's own [`FigureStudio`] as the window does and draws nothing itself, so what is on the sheet is what
//! somebody sees who rolls an avatar: the framing, the light, a figure stood up a few milliseconds a frame between the
//! others' builds. Graphics programs are compiled as the game compiles them, beside the frames, and the first picture is
//! asked for with a craft already standing before the game's own camera. So the times it prints - to the first picture and
//! to the last, the longest frame and every one over 20 ms - are the game's but for the world that is not there.
//!
//! `--figures-large` shows one of them as the large figure instead, turned a step further from tile to tile and then
//! brought closer.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::window::ExitCondition;
use image::RgbaImage;

use crate::figure_studio::{FigureStudio, FigureStudioPlugin, LARGE, Look, SMALL, Sitter};
use crate::player::visuals::{AvatarSpawnDeps, spawn_visual_tree};
use crate::seeded::AvatarRecipe;

/// Figures to a row, as in the window.
const ROW: u32 = 4;
/// The most of one sheet.
const MOST: usize = 256;
/// Frames of the game's own camera before anybody asks: its graphics programs are there by then, as they are in a world.
const BEFORE: u32 = 240;

/// What `--figures` was given: recipes as they are written, seeds, and `a..b` for all seeds from one to another.
pub(super) fn read(said: &[String]) -> Result<Vec<AvatarRecipe>, String> {
    let mut recipes = Vec::new();
    for word in said {
        if let Some((from, to)) = word.split_once("..") {
            let seed = |s: &str| {
                s.trim()
                    .parse::<u64>()
                    .map_err(|e| format!("{word:?}: {e}"))
            };
            let (from, to) = (seed(from)?, seed(to)?);
            if to.saturating_sub(from) > MOST as u64 {
                return Err(format!("{word:?}: at most {MOST} figures to a sheet"));
            }
            recipes.extend((from..to).map(AvatarRecipe::for_seed));
        } else {
            recipes.push(AvatarRecipe::read(word)?);
        }
    }
    if recipes.is_empty() || recipes.len() > MOST {
        return Err(format!("{} figures: from 1 to {MOST}", recipes.len()));
    }
    Ok(recipes)
}

/// `--dump` beside `--figures`: what each recipe rolls as its record, a line of JSON each, and nothing is drawn. Of a
/// person or an animal it is the engine's own record, so a figure that looks wrong can be looked at with its tools.
pub(super) fn dump(recipes: &[AvatarRecipe]) {
    for recipe in recipes {
        let said = match crate::pds::avatar::rolled::body(recipe) {
            Some(body) => serde_json::to_string(&body),
            None => serde_json::to_string(&crate::vehicles::avatar_for_recipe(recipe)),
        };
        println!("{}", said.expect("a record is JSON"));
    }
}

/// The views of `--figures-large`.
fn looks() -> Vec<Look> {
    let turned = (0..6).map(|step| Look {
        turned: step as f32 * std::f32::consts::TAU / 6.0,
        near: 0.0,
    });
    let nearer = [0.5, 1.0].map(|near| Look { turned: 0.0, near });
    turned.chain(nearer).collect()
}

#[derive(Resource)]
struct Sheet {
    recipes: Vec<AvatarRecipe>,
    /// `Some` for the large figure, of the first recipe.
    looks: Option<Vec<Look>>,
    out: String,
    tile: (u32, u32),
    began: Instant,
    last: Instant,
    longest: Duration,
    frames: u32,
    first: Option<Duration>,
    all: Option<Duration>,
    /// Frames the large figure has been held in the look it is in.
    held: u32,
    /// Which tile a readback fills.
    reading: HashMap<Entity, usize>,
    tiles: Vec<Option<Vec<u8>>>,
}

pub(super) fn draw(recipes: Vec<AvatarRecipe>, large: bool, out: String) {
    let looks = large.then(looks);
    let count = looks.as_ref().map_or(recipes.len(), Vec::len);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
    .init_asset::<bevy::audio::AudioSource>();
    crate::world_builder::register_headless_spawn(&mut app);
    app.add_plugins(bevy_symbios_avatar::AvatarPlugin)
        .insert_resource(bevy_symbios_avatar::HairLod {
            switch: crate::config::camera::HAIR_SWITCH,
            margin: crate::config::camera::HAIR_MARGIN,
        })
        // The one thing of the interface's the studio needs: where a picture gets its number.
        .init_resource::<bevy_egui::EguiUserTextures>()
        .add_plugins(FigureStudioPlugin)
        .insert_resource(Sheet {
            recipes,
            tile: if large { LARGE } else { SMALL },
            looks,
            out,
            began: Instant::now(),
            last: Instant::now(),
            longest: Duration::ZERO,
            frames: 0,
            first: None,
            all: None,
            held: 0,
            reading: HashMap::new(),
            tiles: vec![None; count],
        })
        .add_systems(Startup, before)
        .add_systems(Update, ask)
        .add_observer(land)
        .run();
}

/// Somebody's craft in the light of day, and the game's camera on her.
fn before(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut deps: AvatarSpawnDeps,
) {
    let target = images.add(crate::offscreen::new_target((1280, 720)));
    let smoothing = crate::camera::EdgeSmoothing::Msaa;
    super::world::spawn_world_camera(&mut commands, target, false, None, false, smoothing);
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let craft = AvatarRecipe::for_seed(0).with("kind=skiff/wagon");
    let craft = crate::vehicles::avatar_for_recipe(&craft);
    let stands = commands.spawn((Transform::default(), Visibility::default()));
    let stands = stands.id();
    if let Some(tree) = craft.body.visuals() {
        spawn_visual_tree(
            &mut commands,
            stands,
            tree,
            &mut meshes,
            &mut materials,
            &mut images,
            &mut deps,
            false,
            None,
        );
    }
}

fn ask(mut commands: Commands, mut sheet: ResMut<Sheet>, mut studio: ResMut<FigureStudio>) {
    let sheet = &mut *sheet;
    sheet.frames += 1;
    let now = Instant::now();
    if sheet.frames == BEFORE {
        sheet.began = now;
    }
    if sheet.frames < BEFORE {
        sheet.last = now;
        return;
    }
    if sheet.all.is_none() {
        let frame = now - sheet.last;
        sheet.longest = sheet.longest.max(frame);
        if frame > Duration::from_millis(20) {
            // Which figure's frame it was is in the log beside it (`RUST_LOG=symbios_overlands::figure_studio=debug`).
            let at = (now - sheet.began).as_millis();
            println!("a frame of {} ms at {at} ms", frame.as_millis());
        }
    }
    sheet.last = now;
    if let Some(looks) = &sheet.looks {
        let sitter = Sitter::from(&sheet.recipes[0]);
        let at = sheet.reading.len();
        let look = looks[at.min(looks.len() - 1)];
        let ticket = studio.stand(&sitter, look);
        let Some((whose, picture)) = studio.large() else {
            return;
        };
        if whose != ticket {
            return;
        }
        sheet.first.get_or_insert(now - sheet.began);
        sheet.all.get_or_insert(now - sheet.began);
        sheet.held += 1;
        // A turn is drawn in the frame after it, and read a few later.
        if sheet.held >= 6 && at < looks.len() && sheet.tiles.iter().flatten().count() == at {
            let reader = commands
                .spawn(Readback::texture(picture.image.clone()))
                .id();
            sheet.reading.insert(reader, at);
            sheet.held = 0;
        }
        return;
    }
    let mut done = 0;
    for recipe in &sheet.recipes {
        let ticket = studio.ask(&Sitter::from(recipe));
        let figure = studio.figure(ticket).cloned().unwrap_or_default();
        done += usize::from(figure.failed || figure.picture.is_some());
    }
    if done > 0 {
        sheet.first.get_or_insert(now - sheet.began);
    }
    if done < sheet.recipes.len() || sheet.all.is_some() {
        return;
    }
    sheet.all = Some(now - sheet.began);
    for (at, recipe) in sheet.recipes.iter().enumerate() {
        let ticket = studio.ask(&Sitter::from(recipe));
        let Some(figure) = studio.figure(ticket) else {
            continue;
        };
        if let Some(words) = &figure.words {
            println!("{at:>3} {} | {} | {}", words.name, words.says, words.moves);
            println!("    {}", recipe.line());
        }
        match &figure.picture {
            Some(picture) => {
                let reader = commands
                    .spawn(Readback::texture(picture.image.clone()))
                    .id();
                sheet.reading.insert(reader, at);
            }
            None => {
                println!("    this body cannot be built");
                sheet.tiles[at] = Some(Vec::new());
            }
        }
    }
}

fn land(
    landed: On<ReadbackComplete>,
    mut commands: Commands,
    mut sheet: ResMut<Sheet>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(&at) = sheet.reading.get(&landed.entity) else {
        return;
    };
    commands.entity(landed.entity).try_despawn();
    if sheet.tiles[at].is_some() {
        return;
    }
    sheet.tiles[at] = Some(landed.data.clone());
    if sheet.tiles.iter().any(Option::is_none) {
        return;
    }
    let (wide, high) = sheet.tile;
    let count = sheet.tiles.len() as u32;
    // A thin line between two, as between the window's.
    const GAP: u32 = 6;
    let (columns, rows) = (ROW.min(count), count.div_ceil(ROW));
    let mut picture = RgbaImage::from_pixel(
        (wide + GAP) * columns - GAP,
        (high + GAP) * rows - GAP,
        image::Rgba([32, 33, 36, 255]),
    );
    for (at, tile) in sheet.tiles.iter().enumerate() {
        let Some(tile) = tile.as_ref().filter(|tile| !tile.is_empty()) else {
            continue;
        };
        // A row on the card is a multiple of 256 bytes long, whatever the picture is.
        let row = tile.len() / high as usize;
        let (left, top) = (
            at as u32 % ROW * (wide + GAP),
            at as u32 / ROW * (high + GAP),
        );
        for y in 0..high {
            for x in 0..wide {
                let from = y as usize * row + x as usize * 4;
                let pixel = [tile[from], tile[from + 1], tile[from + 2], 255];
                picture.put_pixel(left + x, top + y, image::Rgba(pixel));
            }
        }
    }
    if let Some(folder) = std::path::Path::new(&sheet.out).parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let millis = |time: Option<Duration>| time.map_or(0, |time| time.as_millis());
    println!(
        "figures: {count}, the first after {} ms, all after {} ms, longest frame {} ms, {} frames",
        millis(sheet.first),
        millis(sheet.all),
        sheet.longest.as_millis(),
        sheet.frames.saturating_sub(BEFORE)
    );
    match picture.save(&sheet.out) {
        Ok(()) => println!("wrote {}", sheet.out),
        Err(e) => {
            eprintln!("{}: {e}", sheet.out);
            std::process::exit(1);
        }
    }
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sheet_is_asked_for_by_seeds_and_by_recipes() {
        let said = |words: &[&str]| read(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>());
        assert_eq!(said(&["3..6", "40"]).expect("four").len(), 4);
        let one = AvatarRecipe::for_seed(151);
        assert_eq!(said(&[&one.line_in_full()]), Ok(vec![one]));
        assert!(said(&[]).is_err() && said(&["0..9999"]).is_err() && said(&["robot"]).is_err());
    }
}
