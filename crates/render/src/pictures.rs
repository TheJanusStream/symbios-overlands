//! `--catalogue-pictures` (#2081): the Catalogue's small pictures, drawn ahead
//! and packed a file a shelf - one command, run again at a release:
//!
//! ```text
//! render --catalogue-pictures assets/catalogue
//! ```
//!
//! Every entry is drawn by this binary in a process of its own, as `--album`
//! draws its frames: a thing by `--catalogue`, a craft by `--avatar`, a person
//! or an animal by `--rigged`, a world by `--world`, looking at its landmark.
//! So a picture shows what the game builds, and an entry that cannot be drawn
//! costs its own picture and no other.
//!
//! **Large and small read alike.** The three-quarter view of the sheet is cut
//! to what is drawn on it, so a coin and a cathedral each fill their picture;
//! how large the thing stands goes into the file as numbers, which the game
//! writes under it. `--floor` hides what stands below the ground - a building's
//! footing, a lamp's root - as the ground does in a world; a thing to wear has
//! no ground under it and is drawn whole.
//!
//! The drawings are kept in `--out` (default
//! `/tmp/avatar-render/catalogue-pictures`), larger than they are packed. With
//! `--picture-missing` only what is not there yet is drawn, so one picture is
//! done again by deleting its drawing, and another `--picture-cell` or
//! `--picture-quality` draws nothing at all.
//!
//! One file more is no shelf's: a picture of every kind of animal by itself, for the
//! travel journal (#2175).
//!
//! A Berlin world stands on ground fetched from the city's servers, so those
//! twelve are drawn only with `--picture-berlin`; without a picture the game
//! shows the name.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{Rgb, RgbImage, imageops};
use symbios_avatar::Archetype;
use symbios_avatar::animal::species;

use super::first_view::draw_by_self;

use crate::catalogue::StructureRole;
use crate::listing::Thing;
use crate::listing::pictures::{ACROSS, ANIMALS, ShelfFile, animal_slug};
use crate::listing::shelves::Shelf;
use crate::listing::worlds::Ground;
use crate::pds::AvatarRecord;
use crate::pds::avatar::EngineAvatarRecord;
use crate::pds::avatar::ResolvedRig;
use crate::pds::generator::GeneratorKind;
use crate::pds::life::InhabitantsParams;

/// The side a drawing is kept at.
const KEPT: u32 = 256;
/// The side of a sheet's tile it is cut from.
const TILE: u32 = 512;
/// The side of the tile one who lives in a world is cut from: a sheet leaves room
/// for a person, so a songbird on it is small.
const FINE: u32 = 1024;
/// A world's frame.
const FRAME: (u32, u32) = (896, 504);
/// How much air is left round a thing, as a share of its larger side.
const AIR: f32 = 0.05;
/// How far a channel has to stand from the backdrop's to be the thing's.
const APART: u8 = 6;

pub(super) struct PicturesRequest {
    /// Where the shelves' files go.
    pub(super) dir: PathBuf,
    /// Where the drawings are kept.
    pub(super) drawings: PathBuf,
    pub(super) jobs: usize,
    pub(super) cell: u32,
    pub(super) quality: u8,
    pub(super) missing_only: bool,
    pub(super) berlin: bool,
}

/// `--catalogue-pictures`: draw, then pack. Exits non-zero when a picture
/// could not be drawn; what could is packed all the same.
pub(super) fn draw_and_pack(request: &PicturesRequest) {
    std::fs::create_dir_all(&request.drawings)
        .unwrap_or_else(|e| panic!("cannot make {}: {e}", request.drawings.display()));
    std::fs::create_dir_all(&request.dir)
        .unwrap_or_else(|e| panic!("cannot make {}: {e}", request.dir.display()));
    let wanted: Vec<Thing> = Thing::all()
        .filter(|thing| {
            let berlin = matches!(thing, Thing::World(w) if matches!(w.ground, Ground::Berlin(_)));
            let there = drawing_path(&request.drawings, thing.slug()).exists();
            (!berlin || request.berlin) && !(request.missing_only && there) && !is_a_place(*thing)
        })
        .collect();
    let animals: Vec<&'static str> = species::ALL
        .iter()
        .map(|kind| kind.name)
        .filter(|who| {
            let there = drawing_path(&request.drawings, &animal_file(who)).exists();
            !(request.missing_only && there)
        })
        .collect();
    let exe = std::env::current_exe().expect("this binary's own path");
    let next = AtomicUsize::new(0);
    let failed = Mutex::new(Vec::new());
    let count = wanted.len() + animals.len();
    std::thread::scope(|scope| {
        for _ in 0..request.jobs.clamp(1, 6) {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    if at >= count {
                        break;
                    }
                    let thing = wanted.get(at);
                    let who = || animals[at - wanted.len()];
                    let draw = || match thing {
                        Some(&thing) => draw(&exe, thing, &request.drawings),
                        None => draw_animal(&exe, who(), &request.drawings),
                    };
                    // A second try: a shader read before the one it
                    // imports warns once, and counts as a failure.
                    if let Err(e) = draw().or_else(|_| draw()) {
                        let name = thing.map_or_else(who, |thing| thing.slug());
                        failed.lock().expect("one writer at a time").push((name, e));
                    }
                    if (at + 1).is_multiple_of(50) {
                        eprintln!("pictures: {} of {count}", at + 1);
                    }
                }
            });
        }
    });
    let failed = failed.into_inner().expect("the drawings are done");
    for (slug, e) in &failed {
        eprintln!("--catalogue-pictures: {slug}: {e}");
    }
    let mut total = 0;
    for shelf in Shelf::ALL {
        let (bytes, pictures, all) = pack(shelf, request);
        let path = request.dir.join(format!("{}.shelf", shelf.file_stem()));
        std::fs::write(&path, &bytes)
            .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
        println!(
            "{}: {pictures} of {all} pictures, {} KB",
            path.display(),
            bytes.len().div_ceil(1024)
        );
        total += bytes.len();
    }
    let kinds: Vec<(String, String)> = species::ALL
        .iter()
        .map(|kind| (animal_slug(kind.name), animal_file(kind.name)))
        .collect();
    let (bytes, pictures) = pack_all(&kinds, request, request.quality);
    let path = request.dir.join(format!("{ANIMALS}.shelf"));
    std::fs::write(&path, &bytes)
        .unwrap_or_else(|e| panic!("cannot write {}: {e}", path.display()));
    println!(
        "{}: {pictures} of {} pictures, {} KB",
        path.display(),
        kinds.len(),
        bytes.len().div_ceil(1024)
    );
    total += bytes.len();
    println!("all shelves: {} KB", total.div_ceil(1024));
    if !failed.is_empty() {
        std::process::exit(1);
    }
}

/// Whether an entry is a place to sit or to lie, which draws nothing: the game shows
/// its name.
fn is_a_place(thing: Thing) -> bool {
    matches!(thing, Thing::Item(entry) if matches!(entry.build("").kind, GeneratorKind::Seat(_)))
}

/// Who an entry is where it is somebody who lives in a world, and how many times as
/// large as the avatar engine makes them.
fn lives(thing: Thing) -> Option<(InhabitantsParams, f32)> {
    let Thing::Item(entry) = thing else {
        return None;
    };
    if entry.role() != StructureRole::Dweller {
        return None;
    }
    let piece = entry.build("");
    let larger = piece.transform.scale.0[1];
    let GeneratorKind::Inhabitants(those) = piece.kind else {
        return None;
    };
    let size = crate::life::size_of(&those.who) * larger;
    Some((those, size))
}

/// What the drawing of a kind of animal is called: unlike any entry's.
fn animal_file(who: &str) -> String {
    format!("animal-{}", animal_slug(who))
}

/// Draw one of a kind of animal by itself, full grown, in the coat its kind is known by.
fn draw_animal(exe: &Path, who: &str, drawings: &Path) -> Result<(), String> {
    let one = InhabitantsParams {
        who: who.to_owned(),
        count: 1,
        seed: 1,
        ..Default::default()
    };
    let known = species::named(who).and_then(|kind| kind.coats.first());
    let mut bodies = crate::life::looks(&one, 1);
    for body in &mut bodies {
        if let (Archetype::Animal(animal), Some(coat)) = (&mut body.archetype, known) {
            animal.coat = coat.name.to_owned();
            animal.colours = Default::default();
        }
    }
    let size = crate::life::size_of(who);
    draw_those(exe, &animal_file(who), bodies, size, drawings)
}

/// Draw those who live somewhere: one by itself, or three of a herd together, each
/// with a coat or clothes of its own.
fn draw_those(
    exe: &Path,
    slug: &str,
    those: Vec<EngineAvatarRecord>,
    larger: f32,
    drawings: &Path,
) -> Result<(), String> {
    let mut stand = Vec::new();
    let mut size = [0; 3];
    for (one, body) in those.into_iter().enumerate() {
        let said = drawings.join(format!("{slug}.{one}.json"));
        let sheet = drawings.join(format!("{slug}.{one}.png"));
        let mut worn = AvatarRecord::wearing("lives");
        if let Some(rig) = worn.body.rigged_mut() {
            rig.resolved = Some(ResolvedRig {
                body,
                attachments: Vec::new(),
            });
        }
        std::fs::write(&said, super::rigged::avatar_json(&worn).to_string())
            .map_err(|e| format!("cannot write {}: {e}", said.display()))?;
        let args = [
            "--rigged".to_owned(),
            said.to_string_lossy().into_owned(),
            "--size".to_owned(),
            FINE.to_string(),
            "--out".to_owned(),
            sheet.to_string_lossy().into_owned(),
        ];
        let printed = draw_by_self(exe, &args);
        let _ = std::fs::remove_file(&said);
        let printed = printed?;
        let drawn = image::open(&sheet)
            .map_err(|e| format!("cannot read its drawing: {e}"))?
            .into_rgb8();
        let _ = std::fs::remove_file(&sheet);
        let tile = imageops::crop_imm(&drawn, FINE, 0, FINE, FINE).to_image();
        stand.push(cut_to_thing(&tile).ok_or("nothing is drawn on it")?);
        if one == 0 {
            size = size_said(&printed, false).map(|cm| (cm as f32 * larger).round() as u32);
        }
    }
    let group = cut_to_thing(&together(&stand)).ok_or("nobody is drawn on it")?;
    let path = drawing_path(drawings, slug);
    imageops::resize(&group, KEPT, KEPT, imageops::FilterType::CatmullRom)
        .save(&path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let [w, h, d] = size;
    let path = size_path(drawings, slug);
    std::fs::write(&path, format!("{w} {h} {d}"))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The pictures of up to three, as one: the first in front, the others behind it to
/// both sides, a little smaller and higher up, as further off things are.
fn together(ones: &[RgbImage]) -> RgbImage {
    /// How large the ones behind are drawn, of the one in front.
    const BEHIND: f32 = 0.8;
    /// How far to the side they stand, of their own and the front one's half widths.
    const ASIDE: f32 = 0.72;
    let back = ones.first().map_or(Rgb([0; 3]), |one| *one.get_pixel(0, 0));
    let is_back = |pixel: &Rgb<u8>| {
        pixel
            .0
            .iter()
            .zip(back.0)
            .all(|(a, b)| a.abs_diff(b) <= APART)
    };
    // How wide each one is on its picture, which is a square.
    let half: Vec<f32> = ones
        .iter()
        .map(|one| {
            let drawn = one.enumerate_pixels().filter(|(_, _, p)| !is_back(p));
            let (low, high) = drawn.fold((u32::MAX, 0), |(low, high), (x, _, _)| {
                (low.min(x), high.max(x))
            });
            high.saturating_sub(low) as f32 / 2.0
        })
        .collect();
    let side = ones.iter().map(RgbImage::width).max().unwrap_or(1);
    let mut all = RgbImage::from_pixel(side * 3, side * 2, back);
    for (at, one) in ones.iter().enumerate().rev() {
        let scale = if at == 0 { 1.0 } else { BEHIND };
        let wide = (one.width() as f32 * scale).round() as u32;
        let small = imageops::resize(one, wide, wide, imageops::FilterType::Triangle);
        let aside = ASIDE * (half[0] + half[at] * scale);
        let middle = side as f32 * 1.5
            + match at {
                0 => 0.0,
                1 => aside,
                _ => -aside,
            };
        let left = (middle - wide as f32 / 2.0) as u32;
        // Feet on one floor, that of the ones behind a little further up.
        let foot = side as f32 * (1.6 - if at == 0 { 0.0 } else { 0.1 });
        let top = (foot as u32).saturating_sub(wide);
        for (x, y, pixel) in small.enumerate_pixels() {
            if !is_back(pixel)
                && let Some(place) = all.get_pixel_mut_checked(left + x, top + y)
            {
                *place = *pixel;
            }
        }
    }
    all
}

fn drawing_path(drawings: &Path, slug: &str) -> PathBuf {
    drawings.join(format!("{slug}.png"))
}

fn size_path(drawings: &Path, slug: &str) -> PathBuf {
    drawings.join(format!("{slug}.size"))
}

/// Draw one entry, cut it to what is on it, and keep it with its size.
fn draw(exe: &Path, thing: Thing, drawings: &Path) -> Result<(), String> {
    let sheet = drawings.join(format!("{}.sheet.png", thing.slug()));
    let said = drawings.join(format!("{}.avatar.json", thing.slug()));
    let out = sheet.to_string_lossy().into_owned();
    let tile = TILE.to_string();
    let mut args: Vec<String> = Vec::new();
    let mut add = |words: &[&str]| args.extend(words.iter().map(|word| (*word).to_owned()));
    if let Some((those, size)) = lives(thing) {
        let those = crate::life::looks(&those, 3);
        return draw_those(exe, thing.slug(), those, size, drawings);
    }
    match thing {
        Thing::Item(entry) => {
            add(&["--catalogue", entry.slug(), "--size", &tile, "--elev", "18"]);
            if entry.role() != StructureRole::Attachment {
                add(&["--floor"]);
            }
        }
        Thing::Avatar(entry) => {
            let record = entry.record().ok_or("the entry found no seed")?;
            if entry.craft_type().is_some() {
                let seed = entry.seed().ok_or("the entry found no seed")?.to_string();
                add(&["--avatar", &seed, "--size", &tile, "--elev", "14"]);
            } else {
                std::fs::write(&said, super::rigged::avatar_json(record).to_string())
                    .map_err(|e| format!("cannot write {}: {e}", said.display()))?;
                add(&["--rigged", &said.to_string_lossy(), "--size", &tile]);
            }
        }
        Thing::World(entry) => {
            let (seed, room) = entry
                .build("did:render:catalogue")
                .ok_or("the entry found no seed")?;
            // Its whole recipe: a bare seed may be Berlin's, and the entry holds
            // how strange its world is.
            let seed = entry
                .recipe()
                .map_or(seed.to_string(), |recipe| recipe.line_in_full());
            let landmark = landmark_of(&room).map(|[x, _, z]| [x, z]);
            let yaw = landmark
                .and_then(|at| side_of_arrival(&room, at))
                .unwrap_or(145.0);
            let yaw = format!("--yaw={yaw:.0}");
            let (width, height) = (FRAME.0.to_string(), FRAME.1.to_string());
            // From the side one arrives on, so what it is known for stands
            // behind the rest: at the size of a stamp the view on arrival is
            // mostly grass. At ten on a clear morning: in a dark world, or a
            // snowed in one, it would be mostly dark, or white.
            add(&["--world", &seed, &yaw, "--hour", "10"]);
            add(&["--weather", "overcast:0"]);
            match landmark {
                // A square of Berlin is streets on every side: its church.
                Some([x, z]) if matches!(entry.ground, Ground::Berlin(_)) => {
                    add(&[&format!("--focus={x},{z}"), "--lift", "6"]);
                    add(&["--dist", "54", "--elev", "15"]);
                }
                _ => add(&["--focus=settlement", "--dist", "170", "--elev", "20"]),
            }
            add(&["--width", &width, "--height", &height]);
        }
    }
    add(&["--out", &out]);
    let printed = draw_by_self(exe, &args);
    let _ = std::fs::remove_file(&said);
    let printed = printed?;
    let drawn = image::open(&sheet)
        .map_err(|e| format!("cannot read its drawing: {e}"))?
        .into_rgb8();
    let _ = std::fs::remove_file(&sheet);
    let cut = match thing {
        Thing::World(_) => {
            // The middle of the wide frame, where the landmark is.
            let side = drawn.height().min(drawn.width());
            let left = (drawn.width() - side) / 2;
            imageops::crop_imm(&drawn, left, 0, side, side).to_image()
        }
        // The sheet's second tile: three quarters from the front.
        _ => {
            let tile = imageops::crop_imm(&drawn, TILE, 0, TILE, TILE).to_image();
            cut_to_thing(&tile).ok_or("nothing is drawn on it")?
        }
    };
    let kept = imageops::resize(&cut, KEPT, KEPT, imageops::FilterType::CatmullRom);
    let path = drawing_path(drawings, thing.slug());
    kept.save(&path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let [w, h, d] = match thing {
        Thing::World(_) => [0; 3],
        Thing::Avatar(_) => size_said(&printed, false),
        Thing::Item(entry) => size_said(&printed, entry.role() != StructureRole::Attachment),
    };
    let path = size_path(drawings, thing.slug());
    std::fs::write(&path, format!("{w} {h} {d}"))
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The camera's yaw, in degrees, that sees `landmark` from the side its
/// visitors arrive on. `None` where nothing says where that is.
fn side_of_arrival(room: &crate::pds::RoomRecord, landmark: [f32; 2]) -> Option<f32> {
    let [x, z] = room.default_landing.as_ref()?.pos.0;
    let (east, south) = (x - landmark[0], z - landmark[1]);
    (east.hypot(south) > 1.0).then(|| east.atan2(south).to_degrees())
}

/// Where a world's landmark stands.
fn landmark_of(room: &crate::pds::RoomRecord) -> Option<[f32; 3]> {
    room.placements
        .iter()
        .find_map(|placement| match placement {
            crate::pds::Placement::Absolute {
                generator_ref,
                transform,
                ..
            } if generator_ref == "landmark" => Some(transform.translation.0),
            _ => None,
        })
}

/// The size the tool said the thing has, in centimetres: `subject size A x B x
/// C m (x, y, z), from [..] to [..]`. Where it stands on the ground only what
/// is above it counts. Zeros where nothing was said.
fn size_said(printed: &str, on_ground: bool) -> [u32; 3] {
    let read = || -> Option<[f32; 3]> {
        let line = printed
            .lines()
            .find_map(|line| line.trim().strip_prefix("subject size "))?;
        let corner = |after: &str| -> Option<Vec<f32>> {
            let from = line.find(after)? + after.len();
            let end = from + line[from..].find(']')?;
            line[from..end]
                .split(',')
                .map(|n| n.trim().parse().ok())
                .collect()
        };
        let (low, high) = (corner("from [")?, corner("to [")?);
        let (&[x0, y0, z0], &[x1, y1, z1]) = (low.as_slice(), high.as_slice()) else {
            return None;
        };
        let foot = if on_ground { y0.max(0.0) } else { y0 };
        Some([x1 - x0, y1 - foot, z1 - z0])
    };
    read().map_or([0; 3], |size| {
        size.map(|metres| (metres.max(0.0) * 100.0).round() as u32)
    })
}

/// The part of a tile something is drawn on, as a square with a little air
/// round it, on the tile's own backdrop where the square reaches past it.
fn cut_to_thing(tile: &RgbImage) -> Option<RgbImage> {
    let sky = *tile.get_pixel(0, 0);
    let ground = *tile.get_pixel(0, tile.height() - 1);
    let is = |pixel: &Rgb<u8>, back: &Rgb<u8>| {
        pixel
            .0
            .iter()
            .zip(back.0)
            .all(|(a, b)| a.abs_diff(b) <= APART)
    };
    let mut bounds: Option<(u32, u32, u32, u32)> = None;
    for (x, y, pixel) in tile.enumerate_pixels() {
        if is(pixel, &sky) || is(pixel, &ground) {
            continue;
        }
        let (x0, y0, x1, y1) = bounds.unwrap_or((x, y, x, y));
        bounds = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
    }
    let (x0, y0, x1, y1) = bounds?;
    let (wide, high) = (x1 - x0 + 1, y1 - y0 + 1);
    let side = (wide.max(high) as f32 * (1.0 + 2.0 * AIR)).ceil() as u32;
    let mut cut = RgbImage::from_pixel(side, side, sky);
    let left = i64::from(x0) - i64::from((side - wide) / 2);
    let top = i64::from(y0) - i64::from((side - high) / 2);
    for (x, y, pixel) in cut.enumerate_pixels_mut() {
        let (from_x, from_y) = (left + i64::from(x), top + i64::from(y));
        if let (Ok(from_x), Ok(from_y)) = (u32::try_from(from_x), u32::try_from(from_y))
            && let Some(found) = tile.get_pixel_checked(from_x, from_y)
            // One backdrop: the floor's own shade ends in a line at the
            // horizon.
            && !is(found, &ground)
        {
            *pixel = *found;
        }
    }
    Some(cut)
}

/// How well a picture of a whole world is packed at least, 0 to 100.
const WORLDS_QUALITY: u8 = 85;

/// A shelf's file: its bytes, how many pictures are in it, and how many
/// things stand on the shelf.
fn pack(shelf: Shelf, request: &PicturesRequest) -> (Vec<u8>, usize, usize) {
    let things: Vec<(String, String)> = shelf
        .sections()
        .into_iter()
        .flat_map(|(_, things)| things)
        .map(|thing| (thing.slug().to_owned(), thing.slug().to_owned()))
        .collect();
    // A landscape in haze is flat colours to the packer, which then keeps next
    // to nothing of it: the same number is mud there and a clean picture of a
    // chair. The shelf is a small one, so the difference is a few dozen KB.
    let quality = match shelf {
        Shelf::Worlds => request.quality.max(WORLDS_QUALITY),
        _ => request.quality,
    };
    let (bytes, pictures) = pack_all(&things, request, quality);
    (bytes, pictures, things.len())
}

/// A file with the pictures of `things`, each a slug and what its drawing is called:
/// its bytes, and how many pictures are in it.
fn pack_all(
    things: &[(String, String)],
    request: &PicturesRequest,
    quality: u8,
) -> (Vec<u8>, usize) {
    let mut cells: Vec<(&str, [u32; 3])> = Vec::new();
    let mut pictures: Vec<RgbImage> = Vec::new();
    for (slug, drawing) in things {
        let Ok(kept) = image::open(drawing_path(&request.drawings, drawing)) else {
            continue;
        };
        let size = std::fs::read_to_string(size_path(&request.drawings, drawing))
            .ok()
            .and_then(|text| {
                let numbers: Vec<u32> = text
                    .split_whitespace()
                    .filter_map(|n| n.parse().ok())
                    .collect();
                <[u32; 3]>::try_from(numbers).ok()
            })
            .unwrap_or_default();
        cells.push((slug, size));
        pictures.push(imageops::resize(
            &kept.into_rgb8(),
            request.cell,
            request.cell,
            imageops::FilterType::CatmullRom,
        ));
    }
    let strips: Vec<Vec<u8>> = pictures
        .chunks(ACROSS)
        .map(|chunk| {
            let mut strip = RgbImage::from_pixel(
                request.cell * ACROSS as u32,
                request.cell,
                chunk
                    .first()
                    .map_or(Rgb([0; 3]), |first| *first.get_pixel(0, 0)),
            );
            for (at, picture) in chunk.iter().enumerate() {
                let left = i64::from(request.cell) * at as i64;
                imageops::replace(&mut strip, picture, left, 0);
            }
            webp(&strip, quality)
        })
        .collect();
    (
        ShelfFile::write(request.cell, &cells, &strips),
        pictures.len(),
    )
}

/// A picture as a lossy WebP. `image` itself writes only the lossless kind;
/// its own WebP crate has the other.
fn webp(picture: &RgbImage, quality: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = image_webp::WebPEncoder::new(&mut bytes);
    let mut params = image_webp::EncoderParams::default();
    params.use_lossy = true;
    params.lossy_quality = quality;
    encoder.set_params(params);
    encoder
        .encode(
            picture.as_raw(),
            picture.width(),
            picture.height(),
            image_webp::ColorType::Rgb8,
        )
        .unwrap_or_else(|e| panic!("packing a strip: {e}"));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKY: Rgb<u8> = Rgb([133, 146, 179]);
    const FLOOR: Rgb<u8> = Rgb([140, 150, 170]);

    /// A coin in the middle and a mast from edge to edge both fill their
    /// picture, and the line where the floor meets the sky is no part of
    /// either.
    #[test]
    fn a_drawing_is_cut_to_what_is_on_it() {
        for (wide, high) in [(20, 20), (4, 60)] {
            let mut tile = RgbImage::from_fn(100, 100, |_, y| if y < 50 { SKY } else { FLOOR });
            for x in 40..40 + wide {
                for y in 30..30 + high {
                    tile.put_pixel(x, y, Rgb([200, 40, 10]));
                }
            }
            let cut = cut_to_thing(&tile).expect("something is there");
            assert_eq!(cut.width(), cut.height());
            let side = wide.max(high);
            assert!(
                (side..=side + side / 5 + 2).contains(&cut.width()),
                "{side} is cut to {}",
                cut.width()
            );
            let red = cut.pixels().filter(|p| p.0[0] == 200).count() as u32;
            assert_eq!(red, wide * high, "all of it is there");
            assert!(cut.pixels().all(|p| p.0[0] == 200 || *p == SKY));
        }
        assert!(cut_to_thing(&RgbImage::from_pixel(10, 10, SKY)).is_none());
    }

    #[test]
    fn a_things_size_is_read_from_what_the_tool_says() {
        let line = "noise\nsubject size 1.42 x 1.27 x 0.85 m (x, y, z), from [-0.71, -0.30, \
                    -0.38] to [0.71, 0.97, 0.47], 3838 triangles, 30 parts";
        assert_eq!(size_said(line, true), [142, 97, 85]);
        assert_eq!(size_said(line, false), [142, 127, 85]);
        assert_eq!(size_said("nothing of the kind", true), [0; 3]);
    }

    /// What the tool packs the game unpacks, at the size it says.
    #[test]
    fn a_packed_strip_is_one_the_game_unpacks() {
        let cell = 32;
        let strip = RgbImage::from_fn(cell * ACROSS as u32, cell, |x, y| {
            Rgb([(x * 2 % 256) as u8, (y * 7) as u8, 90])
        });
        let file = ShelfFile::parse(ShelfFile::write(
            cell,
            &[("bench", [1, 2, 3])],
            &[webp(&strip, 80)],
        ))
        .expect("reads");
        let picture = file.unpack(0).expect("unpacks");
        assert_eq!(picture.dimensions(), strip.dimensions());
        let (there, back) = (strip.get_pixel(40, 16), picture.get_pixel(40, 16));
        assert!(
            there.0.iter().zip(back.0).all(|(a, b)| a.abs_diff(b) < 40),
            "{there:?} came back as {back:?}"
        );
    }

    /// The files in `assets/catalogue` are the ones this build reads, and
    /// hold nearly everything: a release that forgot to draw shows here. The
    /// weight is the owner's limit (#2081): a shelf stays under a megabyte.
    #[test]
    fn the_shipped_shelves_are_read_and_light() {
        let dir = crate::for_tests::source::root().join("assets/catalogue");
        for shelf in Shelf::ALL {
            let path = dir.join(format!("{}.shelf", shelf.file_stem()));
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert!(bytes.len() < 1_000_000, "{shelf:?}: {} bytes", bytes.len());
            let file = ShelfFile::parse(bytes).unwrap_or_else(|e| panic!("{shelf:?}: {e}"));
            for strip in 0..file.strips() {
                file.unpack(strip)
                    .unwrap_or_else(|e| panic!("{shelf:?}, strip {strip}: {e}"));
            }
            let missing: Vec<&str> = shelf
                .sections()
                .into_iter()
                .flat_map(|(_, things)| things)
                .filter(|thing| {
                    file.cell_of(thing.slug()).is_none()
                        && !matches!(thing, Thing::World(w) if matches!(w.ground, Ground::Berlin(_)))
                })
                .map(Thing::slug)
                .collect();
            assert!(
                missing.len() <= 12,
                "{shelf:?}: {} things have no picture ({missing:?}) - run \
                 `render --catalogue-pictures assets/catalogue`",
                missing.len()
            );
        }
    }

    /// The travel journal has a picture of every kind of animal there is, and they are
    /// light: a visitor fetches them to look at a page.
    #[test]
    fn every_kind_of_animal_has_its_picture() {
        let dir = crate::for_tests::source::root().join("assets/catalogue");
        let path = dir.join(format!("{ANIMALS}.shelf"));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(bytes.len() < 400_000, "{} bytes", bytes.len());
        let file = ShelfFile::parse(bytes).expect("it is read");
        for strip in 0..file.strips() {
            file.unpack(strip).expect("a strip is unpacked");
        }
        for kind in &species::ALL {
            assert!(
                file.cell_of(&animal_slug(kind.name)).is_some(),
                "{} has no picture - run `render --catalogue-pictures assets/catalogue`",
                kind.name
            );
        }
    }
}
