//! The photo card's darkroom (#1973, #1974; plan `exports/g28/plan.md`
//! section 2 B2 and B3, the owner's decisions of 2026-12-02 in its section
//! 8): what turns a captured frame into a picture file, and where the file
//! goes. Pure, and free of egui, so the integration tests drive it
//! (`tests/photo_card.rs`) and the photo mode in `ui::photo` only calls it.
//!
//! - [`crop_px`] turns the card's rectangle, in egui points, into the
//!   captured frame's pixels.
//! - [`develop`] crops the frame, shrinks it to at most
//!   [`MAX_LONG_SIDE`] (12b), and encodes a JPEG (12a) of at most
//!   [`BYTE_CAP`] bytes (12c): Bluesky takes an image of up to 1,000,000
//!   bytes as it is ("Individual images are limited to 1,000,000 bytes in
//!   size", docs.bsky.app).
//! - [`photo_landmark`] is the exact spot link shown beside the preview and
//!   copied from it (11c) - never printed on the picture.
//! - [`photo_file_name`], and on the desktop [`photos_dir_from`] and
//!   [`write_photo`], name and keep the file.

use bevy::math::{Quat, Rect, URect, UVec2};
use bevy::prelude::{Image, Transform};
use bevy::render::render_resource::TextureFormat;

/// The longest side a photo may have, in pixels (12b). Never enlarged to it.
pub const MAX_LONG_SIDE: u32 = 2000;

/// The most bytes a photo may take (12c), so it posts to Bluesky as it is.
pub const BYTE_CAP: usize = 1_000_000;

/// The JPEG qualities tried in turn before the picture is made smaller.
pub const QUALITIES: [u8; 5] = [90, 85, 80, 75, 70];

/// The most a further try may keep of the last one's sides, once the
/// lowest quality is still over the cap: each try is at least this much
/// smaller, so the tries end. Most are smaller still - the size is guessed
/// from how far over the cap the last try was ([`next_scale`]).
pub const SHRINK: f32 = 0.95;

/// No photo is made smaller than this on its short side to fit the cap: a
/// picture that only fits as a thumbnail is a failure to say so.
pub const MIN_SHORT_SIDE: u32 = 64;

/// The file type a photo is.
pub const JPEG_MIME: &str = "image/jpeg";

/// The card's rectangle, `card` in egui points, as pixels of a captured
/// frame `image` pixels in size, at `pixels_per_point` (egui's, which carries
/// the window's scale factor). Rounded inward, so no pixel of the shade
/// round the card is kept, and clamped to the frame. `None` when nothing of
/// the card is left inside it.
pub fn crop_px(card: Rect, pixels_per_point: f32, image: UVec2) -> Option<URect> {
    if !pixels_per_point.is_finite() || pixels_per_point <= 0.0 {
        return None;
    }
    let edge = |points: f32, round: fn(f32) -> f32, limit: u32| -> u32 {
        let px = round(points * pixels_per_point);
        if px.is_nan() {
            0
        } else {
            px.clamp(0.0, limit as f32) as u32
        }
    };
    let min = UVec2::new(
        edge(card.min.x, f32::ceil, image.x),
        edge(card.min.y, f32::ceil, image.y),
    );
    let max = UVec2::new(
        edge(card.max.x, f32::floor, image.x),
        edge(card.max.y, f32::floor, image.y),
    );
    (max.x > min.x && max.y > min.y).then_some(URect { min, max })
}

/// Why a frame did not become a photo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DevelopError {
    /// The captured frame held no pixels, or fewer than its size says.
    NoPixels,
    /// The frame came in a format the darkroom does not read.
    Format(String),
    /// Nothing of the card was inside the frame.
    EmptyCrop,
    /// The JPEG encoder failed.
    Encode(String),
    /// Even the smallest picture allowed was over the byte cap.
    OverCap,
}

impl DevelopError {
    /// What the preview says, in plain words.
    pub fn sentence(&self) -> String {
        match self {
            Self::NoPixels => "The picture came back empty.".to_owned(),
            Self::Format(format) => {
                format!("The picture came back in a form this build cannot read ({format}).")
            }
            Self::EmptyCrop => "The card was outside the captured picture.".to_owned(),
            Self::Encode(why) => format!("The picture could not be made into a file ({why})."),
            Self::OverCap => {
                "The picture would not fit in 1 MB even made small - try a calmer view.".to_owned()
            }
        }
    }
}

/// The long side of the small copy a travel journal keeps (#2175; pixels), and the
/// quality it is packed at: some 20 KB.
const SMALL_LONG_SIDE: u32 = 360;
const SMALL_QUALITY: u8 = 80;

/// A developed photo: the JPEG, its size, the quality it took, and its
/// pixels (RGB, 8 bits a channel, row by row) for the preview, which lets
/// them go once it shows them.
#[derive(Clone, Debug)]
pub struct Developed {
    pub jpeg: Vec<u8>,
    /// The same picture small, for the travel journal: a JPEG, or nothing where it
    /// could not be packed.
    pub small: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub quality: u8,
    pub rgb: Vec<u8>,
}

/// Which byte of a pixel is which colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChannelOrder {
    Rgba,
    Bgra,
}

/// The four formats a window's frame may come back in. In Bevy 0.20.1 the
/// capture texture takes the window's VIEW format, which is the sRGB form of
/// the surface's (`Rgba8UnormSrgb` or `Bgra8UnormSrgb`; a WebGPU canvas's
/// `Bgra8Unorm` surface is viewed as `Bgra8UnormSrgb`), so the bytes are the
/// picture as shown, sRGB-encoded. The plain forms are read the same way, in
/// case a target is ever captured without an sRGB view: only the order of
/// the channels differs. `Image::try_into_dynamic` is not used: it refuses
/// `Rgba8Unorm`.
fn channel_order(format: TextureFormat) -> Result<ChannelOrder, DevelopError> {
    match format {
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => Ok(ChannelOrder::Rgba),
        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => Ok(ChannelOrder::Bgra),
        other => Err(DevelopError::Format(format!("{other:?}"))),
    }
}

/// The size `(w, h)` takes to fit a long side of `max_long_side`, never
/// larger than it is.
fn fit_within(w: u32, h: u32, max_long_side: u32) -> (u32, u32) {
    let long = w.max(h);
    if long <= max_long_side.max(1) {
        return (w, h);
    }
    let scale = max_long_side.max(1) as f64 / long as f64;
    let side = |v: u32| ((v as f64 * scale).round() as u32).max(1);
    (side(w), side(h))
}

/// `img` at `(w, h)`: itself when it is that size already.
fn sized(img: &image::RgbImage, w: u32, h: u32) -> std::borrow::Cow<'_, image::RgbImage> {
    if img.dimensions() == (w, h) {
        std::borrow::Cow::Borrowed(img)
    } else {
        std::borrow::Cow::Owned(image::imageops::resize(
            img,
            w,
            h,
            image::imageops::FilterType::Triangle,
        ))
    }
}

/// `img` as a JPEG at `quality`.
fn encode(img: &image::RgbImage, quality: u8) -> Result<Vec<u8>, DevelopError> {
    use image::ImageEncoder as _;
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality)
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| DevelopError::Encode(e.to_string()))?;
    Ok(out)
}

/// `img` at most [`SMALL_LONG_SIDE`] on its long side, packed; empty where that fails.
fn small_copy(img: &image::RgbImage) -> Vec<u8> {
    let (w, h) = fit_within(img.width(), img.height(), SMALL_LONG_SIDE);
    encode(&sized(img, w, h), SMALL_QUALITY).unwrap_or_default()
}

/// The colour of the frame's pixel at `(x, y)`, alpha ignored, in any of
/// the four window formats; `None` outside the frame, in another format or
/// without pixels. For checking that a capture holds what was drawn.
pub fn pixel_rgb(frame: &Image, x: u32, y: u32) -> Option<[u8; 3]> {
    let order = channel_order(frame.texture_descriptor.format).ok()?;
    if x >= frame.width() || y >= frame.height() {
        return None;
    }
    let at = (y as usize * frame.width() as usize + x as usize) * 4;
    let px = frame.data.as_deref()?.get(at..at + 4)?;
    Some(match order {
        ChannelOrder::Rgba => [px[0], px[1], px[2]],
        ChannelOrder::Bgra => [px[2], px[1], px[0]],
    })
}

/// The scale of the next try, from the last try's `scale` and how many
/// bytes it took (`size`) against the cap: JPEG bytes grow with the area,
/// so the side is guessed as `sqrt(cap / size)`, a little under, and never
/// more than [`SHRINK`] of the last try's - each try smaller, so they end.
pub fn next_scale(scale: f64, size: usize, byte_cap: usize) -> f64 {
    let guess = (byte_cap as f64 / size.max(1) as f64).sqrt() * 0.95;
    scale * guess.min(f64::from(SHRINK))
}

/// Develop a captured frame into a photo (#1973). Pure: [`develop_yielding`]
/// without a pause between its tries.
pub fn develop(
    frame: &Image,
    crop: URect,
    max_long_side: u32,
    byte_cap: usize,
) -> Result<Developed, DevelopError> {
    futures_lite::future::block_on(develop_yielding(
        frame,
        crop,
        max_long_side,
        byte_cap,
        || std::future::ready(()),
    ))
}

/// Develop a captured frame into a photo (#1973), awaiting `pause()` after
/// the crop and after every encode that missed the cap - on the web, where
/// the work runs on the page's own thread, a pause gives the browser the
/// chance to paint and take input between tries.
///
/// Reads the frame's raw bytes itself in any of the four window formats,
/// with alpha ignored; crops to `crop` (clamped to the frame) before
/// copying anything, so a 4K frame is never copied whole; shrinks only,
/// never enlarges, to a long side of at most `max_long_side`; and encodes
/// RGB8 as a JPEG at quality 90, 85, 80, 75 and 70 in turn, then at 70 at
/// the size [`next_scale`] guesses, until it is at most `byte_cap` bytes. A
/// picture that does not fit even at [`MIN_SHORT_SIDE`] on its short side -
/// the last size tried - is [`DevelopError::OverCap`].
pub async fn develop_yielding<P, F>(
    frame: &Image,
    crop: URect,
    max_long_side: u32,
    byte_cap: usize,
    mut pause: P,
) -> Result<Developed, DevelopError>
where
    P: FnMut() -> F,
    F: std::future::Future<Output = ()>,
{
    let order = channel_order(frame.texture_descriptor.format)?;
    let (w, h) = (frame.width(), frame.height());
    let data = frame.data.as_deref().ok_or(DevelopError::NoPixels)?;
    let row = w as usize * 4;
    if w == 0 || h == 0 || data.len() < row * h as usize {
        return Err(DevelopError::NoPixels);
    }
    let min = crop.min.min(UVec2::new(w, h));
    let max = crop.max.min(UVec2::new(w, h));
    if max.x <= min.x || max.y <= min.y {
        return Err(DevelopError::EmptyCrop);
    }
    let (cw, ch) = (max.x - min.x, max.y - min.y);

    // The crop, copied once, as RGB.
    let mut rgb = Vec::with_capacity(cw as usize * ch as usize * 3);
    for y in min.y..max.y {
        let start = y as usize * row + min.x as usize * 4;
        let (pixels, _) = data[start..start + cw as usize * 4].as_chunks::<4>();
        for &[a, g, c, _alpha] in pixels {
            match order {
                ChannelOrder::Rgba => rgb.extend_from_slice(&[a, g, c]),
                ChannelOrder::Bgra => rgb.extend_from_slice(&[c, g, a]),
            }
        }
    }
    let cropped = image::RgbImage::from_raw(cw, ch, rgb).ok_or(DevelopError::NoPixels)?;
    let (fw, fh) = fit_within(cw, ch, max_long_side);
    let fitted = if (fw, fh) == (cw, ch) {
        cropped
    } else {
        image::imageops::resize(&cropped, fw, fh, image::imageops::FilterType::Triangle)
    };

    // The pixels move into the photo for the preview: no copy.
    let done = |img: image::RgbImage, jpeg: Vec<u8>, quality: u8| Developed {
        jpeg,
        small: small_copy(&img),
        width: img.width(),
        height: img.height(),
        quality,
        rgb: img.into_raw(),
    };
    pause().await;
    let mut last = 0;
    for quality in QUALITIES {
        let jpeg = encode(&fitted, quality)?;
        if jpeg.len() <= byte_cap {
            return Ok(done(fitted, jpeg, quality));
        }
        last = jpeg.len();
        pause().await;
    }
    let lowest = QUALITIES[QUALITIES.len() - 1];
    // The scale at which the short side is the floor: the last size tried.
    let floor = f64::from(MIN_SHORT_SIDE) / f64::from(fw.min(fh));
    let mut scale = 1.0f64;
    loop {
        if scale <= floor {
            return Err(DevelopError::OverCap);
        }
        scale = next_scale(scale, last, byte_cap).max(floor);
        let side = |v: u32| ((v as f64 * scale).round() as u32).max(1);
        let (sw, sh) = (side(fw), side(fh));
        // Each try from the fitted picture, not the last try's, so the
        // picture is filtered once however many tries it takes.
        let smaller = sized(&fitted, sw, sh);
        let jpeg = encode(&smaller, lowest)?;
        if jpeg.len() <= byte_cap {
            return Ok(done(smaller.into_owned(), jpeg, lowest));
        }
        last = jpeg.len();
        pause().await;
    }
}

/// The exact spot a photo was taken from, as a landmark link (11c): the
/// world, where the body stands, and the way the camera looks - so a
/// visitor arriving from the link faces what the photo shows. The camera's
/// heading is its look direction's, in the yaw a landmark link carries (a
/// body faces its own -Z); a camera looking straight up or down has none,
/// and the body's own heading stands in. Pure.
pub fn photo_landmark(room: &str, body: &Transform, camera_rotation: Option<Quat>) -> String {
    let (pos, body_yaw_deg) = crate::boot_params::landmark_pose(body);
    let yaw_deg = camera_rotation
        .and_then(|rotation| {
            let look = rotation * bevy::math::Vec3::NEG_Z;
            (look.x.hypot(look.z) > 1e-3).then(|| (-look.x).atan2(-look.z).to_degrees())
        })
        .unwrap_or(body_yaw_deg);
    crate::boot_params::build_landmark_link(room, pos, yaw_deg)
}

/// The longest file name a photo gets, extension included.
pub const MAX_FILE_NAME: usize = 80;

/// A photo's file name (#1974): `Symbios Overlands`, the world's name and
/// the moment it was taken (UTC, to the second), as safe ASCII - letters,
/// digits, hyphens and single spaces - ending `.jpg`, at most
/// [`MAX_FILE_NAME`] characters. A world name with nothing safe in it is
/// left out. Pure.
pub fn photo_file_name(world: Option<&str>, utc: chrono::DateTime<chrono::Utc>) -> String {
    const PREFIX: &str = "Symbios Overlands";
    const EXTENSION: &str = ".jpg";
    let stamp = utc.format("%Y-%m-%d %H-%M-%S").to_string();
    let mut safe = String::new();
    for c in world.unwrap_or_default().chars() {
        let c = if c.is_ascii_alphanumeric() || c == '-' {
            c
        } else {
            ' '
        };
        if c == ' ' && (safe.is_empty() || safe.ends_with(' ')) {
            continue;
        }
        safe.push(c);
    }
    let room = MAX_FILE_NAME - PREFIX.len() - stamp.len() - EXTENSION.len() - 2;
    safe.truncate(room);
    let safe = safe.trim_end_matches([' ', '-']);
    if safe.is_empty() {
        format!("{PREFIX} {stamp}{EXTENSION}")
    } else {
        format!("{PREFIX} {safe} {stamp}{EXTENSION}")
    }
}

/// The folder a photo is saved in on the desktop (#1974), over any
/// environment (`env`), file system (`is_dir`) and XDG user-dirs file
/// (`user_dirs`, the text of `user-dirs.dirs`), so tests need not touch the
/// process's own. The person's Pictures folder, where it exists:
///
/// 1. `$XDG_PICTURES_DIR` from the environment, then from `user-dirs.dirs`
///    (`XDG_PICTURES_DIR="$HOME/Bilder"`: a Linux desktop in another language
///    names it in that language). One that is the home folder itself is the
///    spec's "turned off" and is passed over.
/// 2. `%USERPROFILE%\Pictures`. A Pictures folder that OneDrive has moved is
///    not followed: that needs the Known Folders API, and the fallbacks
///    still find somewhere to keep the photo.
/// 3. `$HOME/Pictures`.
///
/// Then the app's own config folder's `photos` (`config_dir`,
/// [`crate::prefs`]'s) when there is no Pictures folder. A "Symbios
/// Overlands" folder inside it either way. `None` with none of these. Pure.
#[cfg(not(target_arch = "wasm32"))]
pub fn photos_dir_from(
    env: impl Fn(&str) -> Option<std::ffi::OsString>,
    is_dir: impl Fn(&std::path::Path) -> bool,
    user_dirs: Option<&str>,
    config_dir: Option<std::path::PathBuf>,
) -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    let home = env("HOME")
        .map(PathBuf::from)
        .filter(|home| home.is_absolute());
    let usable = |dir: PathBuf| {
        (dir.is_absolute() && Some(&dir) != home.as_ref() && is_dir(&dir)).then_some(dir)
    };
    let xdg_env = || env("XDG_PICTURES_DIR").map(PathBuf::from).and_then(usable);
    let xdg_file = || {
        user_dirs
            .and_then(|text| xdg_pictures_dir(text, home.as_deref()))
            .and_then(usable)
    };
    let pictures = |base: Option<PathBuf>| {
        base.filter(|base| base.is_absolute())
            .map(|base| base.join("Pictures"))
            .and_then(usable)
    };
    let base = xdg_env()
        .or_else(xdg_file)
        .or_else(|| pictures(env("USERPROFILE").map(PathBuf::from)))
        .or_else(|| pictures(home.clone()))
        .or_else(|| config_dir.map(|config| config.join("photos")))?;
    Some(base.join("Symbios Overlands"))
}

/// `XDG_PICTURES_DIR` from the text of a `user-dirs.dirs` file: the last
/// `XDG_PICTURES_DIR="..."` line, its value quoted, either an absolute path
/// or `$HOME/...` (the only two forms the file may use), with `$HOME`
/// expanded to `home`. `None` for anything else. Pure.
#[cfg(not(target_arch = "wasm32"))]
pub fn xdg_pictures_dir(
    user_dirs: &str,
    home: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    let value = user_dirs
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.strip_prefix("XDG_PICTURES_DIR="))
        .next_back()?
        .trim();
    let value = value.strip_prefix('"')?.strip_suffix('"')?;
    if let Some(rest) = value.strip_prefix("$HOME") {
        let home = home?;
        let rest = rest.trim_start_matches('/');
        return Some(if rest.is_empty() {
            home.to_path_buf()
        } else {
            home.join(rest)
        });
    }
    let path = std::path::PathBuf::from(value);
    path.is_absolute().then_some(path)
}

/// [`photos_dir_from`] over this process's environment, file system and
/// `user-dirs.dirs` (`$XDG_CONFIG_HOME`, else `~/.config`). Blocking: it
/// reads that file.
#[cfg(not(target_arch = "wasm32"))]
pub fn photos_dir() -> Option<std::path::PathBuf> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config"))
        });
    let user_dirs =
        config_home.and_then(|dir| std::fs::read_to_string(dir.join("user-dirs.dirs")).ok());
    photos_dir_from(
        |var| std::env::var_os(var),
        std::path::Path::is_dir,
        user_dirs.as_deref(),
        crate::prefs::config_dir(),
    )
}

/// Write `bytes` as `name` in `dir` (#1974): [`write_photo_with`], writing
/// them all.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_photo(
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> Result<std::path::PathBuf, String> {
    use std::io::Write as _;
    write_photo_with(dir, name, |file| file.write_all(bytes))
}

/// Write a photo as `name` in `dir` with `write` (#1974), making the folder
/// if it is not there, and never over a file already there (`create_new`): a
/// second photo in the same second is saved as "name (2).jpg", and so on. A
/// write that fails takes its half-written file away with it. The path
/// written, or why not. Blocking: run it on the I/O pool.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_photo_with(
    dir: &std::path::Path,
    name: &str,
    write: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>,
) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, "jpg"));
    for n in 1..=99u32 {
        let candidate = if n == 1 {
            dir.join(name)
        } else {
            dir.join(format!("{stem} ({n}).{extension}"))
        };
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let written = write(&mut file).and_then(|()| file.sync_all());
                drop(file);
                return written.map(|()| candidate.clone()).map_err(|e| {
                    let _ = std::fs::remove_file(&candidate);
                    format!("{}: {e}", candidate.display())
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", candidate.display())),
        }
    }
    Err(format!("{}: too many photos of that name", dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec3;

    /// The journal's copy of a photo (#2175) is small on its long side, wide or tall, and
    /// a picture that is small already keeps its size.
    #[test]
    fn a_small_copy_is_small_on_its_long_side() {
        for ((w, h), small) in [
            ((1500, 1000), (360, 240)),
            ((300, 900), (120, 360)),
            ((90, 60), (90, 60)),
        ] {
            let img = image::RgbImage::from_fn(w, h, |x, y| {
                image::Rgb([(x / 7) as u8, (y / 5) as u8, (x ^ y) as u8])
            });
            let packed = small_copy(&img);
            let copy = image::load_from_memory(&packed).expect("a JPEG");
            assert_eq!((copy.width(), copy.height()), small);
            assert!(packed.len() < 60_000, "{} bytes", packed.len());
        }
    }

    /// **The spot link faces the way the camera looks** (#1973, 11c): the
    /// body's position, and the camera's heading in the yaw an arrival
    /// turns to - not the body's - so a visitor sees what the photo shows.
    /// A camera looking straight down falls back to the body's heading.
    #[test]
    fn the_spot_link_stands_where_the_body_is_and_looks_where_the_camera_does() {
        let body = Transform::from_xyz(12.5, 3.25, -40.0)
            .with_rotation(Quat::from_rotation_y(30f32.to_radians()));
        // A camera turned to look along +X, pitched down as the orbit holds
        // it: an arrival turned -90 degrees faces +X.
        let camera =
            Quat::from_rotation_y(-90f32.to_radians()) * Quat::from_rotation_x(-20f32.to_radians());
        let link = photo_landmark("did:plc:world", &body, Some(camera));
        assert_eq!(
            link,
            crate::boot_params::build_landmark_link(
                "did:plc:world",
                Vec3::new(12.5, 3.25, -40.0),
                -90.0
            )
        );
        let arriving = Quat::from_rotation_y(-90f32.to_radians()) * Vec3::NEG_Z;
        assert!((arriving - Vec3::X).length() < 1e-5, "the premise");

        let straight_down = Quat::from_rotation_x(-90f32.to_radians());
        assert_eq!(
            photo_landmark("did:plc:world", &body, Some(straight_down)),
            crate::boot_params::build_landmark_link(
                "did:plc:world",
                Vec3::new(12.5, 3.25, -40.0),
                30.0
            )
        );
        assert_eq!(
            photo_landmark("did:plc:world", &body, None),
            photo_landmark("did:plc:world", &body, Some(straight_down)),
            "no camera is the body's heading too"
        );
    }

    /// **A photo's file name is safe ASCII, names the world and the moment,
    /// and is at most 80 characters** (#1974).
    #[test]
    fn a_photo_file_name_is_safe_short_and_says_where_and_when() {
        use chrono::TimeZone as _;
        let at = chrono::Utc
            .with_ymd_and_hms(2026, 12, 3, 14, 5, 9)
            .single()
            .expect("a real moment");
        let rows: &[(Option<&str>, &str)] = &[
            (
                Some("Harbour Light"),
                "Symbios Overlands Harbour Light 2026-12-03 14-05-09.jpg",
            ),
            (None, "Symbios Overlands 2026-12-03 14-05-09.jpg"),
            (Some("   "), "Symbios Overlands 2026-12-03 14-05-09.jpg"),
            (
                Some("../../etc/passwd"),
                "Symbios Overlands etc passwd 2026-12-03 14-05-09.jpg",
            ),
            (
                Some("Café: \"Ō\" <x>|?*"),
                "Symbios Overlands Caf x 2026-12-03 14-05-09.jpg",
            ),
            (Some("東京"), "Symbios Overlands 2026-12-03 14-05-09.jpg"),
            (
                Some("a-b  c\td"),
                "Symbios Overlands a-b c d 2026-12-03 14-05-09.jpg",
            ),
        ];
        for (world, want) in rows {
            assert_eq!(photo_file_name(*world, at), *want, "{world:?}");
        }
        let long = "W".repeat(300);
        for world in [Some(long.as_str()), Some("x y ".repeat(60).as_str())] {
            let name = photo_file_name(world, at);
            assert!(name.len() <= MAX_FILE_NAME, "{} > 80: {name}", name.len());
            assert!(name.ends_with(" 2026-12-03 14-05-09.jpg"), "{name}");
            assert!(
                name.chars()
                    .all(|c| c.is_ascii_alphanumeric() || " -.".contains(c)),
                "{name}"
            );
            assert!(!name.contains("  "), "{name}");
        }
    }

    /// **The photos folder is the person's Pictures, then the app's own**
    /// (#1974): `$XDG_PICTURES_DIR` from the environment, then from
    /// `user-dirs.dirs` (a German desktop's `Bilder`), then
    /// `%USERPROFILE%\Pictures`, then `$HOME/Pictures`, each where it exists;
    /// then the config folder's `photos`; a "Symbios Overlands" folder inside
    /// it, and nothing at all without a home of any kind. A relative base is
    /// not a home, and an XDG folder that is the home itself is turned off.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_photos_folder_is_pictures_then_the_apps_own() {
        use std::path::{Path, PathBuf};
        let (profile, home, xdg) = if cfg!(windows) {
            (r"C:\Users\ann", r"C:\home\ann", r"C:\home\ann\Fotos")
        } else {
            ("/users/ann", "/home/ann", "/home/ann/Fotos")
        };
        let config = PathBuf::from(home)
            .join(".config")
            .join("symbios-overlands");
        let env = |pairs: Vec<(&'static str, &'static str)>| {
            move |var: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == var)
                    .map(|(_, v)| std::ffi::OsString::from(*v))
            }
        };
        let only = |dir: PathBuf| move |p: &Path| p == dir;
        let both = || vec![("USERPROFILE", profile), ("HOME", home)];
        let profile_pictures = PathBuf::from(profile).join("Pictures");
        let home_pictures = PathBuf::from(home).join("Pictures");
        let bilder = PathBuf::from(home).join("Bilder");
        let user_dirs = "# written by xdg-user-dirs-update\n\
                         XDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\n\
                         XDG_PICTURES_DIR=\"$HOME/Bilder\"\n";
        let sub = |dir: &PathBuf| Some(dir.join("Symbios Overlands"));

        // The XDG folder: the environment, then the file.
        let mut with_xdg = both();
        with_xdg.push(("XDG_PICTURES_DIR", xdg));
        assert_eq!(
            photos_dir_from(
                env(with_xdg.clone()),
                |_| true,
                Some(user_dirs),
                Some(config.clone())
            ),
            sub(&PathBuf::from(xdg)),
            "the environment's XDG folder first"
        );
        assert_eq!(
            photos_dir_from(
                env(with_xdg),
                only(bilder.clone()),
                Some(user_dirs),
                Some(config.clone())
            ),
            sub(&bilder),
            "an XDG folder that does not exist is passed over"
        );
        assert_eq!(
            photos_dir_from(
                env(both()),
                only(bilder.clone()),
                Some(user_dirs),
                Some(config.clone())
            ),
            sub(&bilder),
            "user-dirs.dirs names it in the desktop's language"
        );
        assert_eq!(
            photos_dir_from(
                env(vec![("HOME", home)]),
                |_| true,
                Some("XDG_PICTURES_DIR=\"$HOME/\"\n"),
                None
            ),
            sub(&home_pictures),
            "an XDG folder that is the home is turned off"
        );

        // Then Pictures in the profile, then in the home.
        assert_eq!(
            photos_dir_from(
                env(both()),
                only(profile_pictures.clone()),
                Some(user_dirs),
                Some(config.clone())
            ),
            sub(&profile_pictures),
            "no XDG folder: the profile's Pictures"
        );
        assert_eq!(
            photos_dir_from(
                env(both()),
                only(home_pictures.clone()),
                None,
                Some(config.clone())
            ),
            sub(&home_pictures),
            "the profile has no Pictures: the home's"
        );
        assert_eq!(
            photos_dir_from(
                env(vec![("HOME", home)]),
                |_| false,
                Some(user_dirs),
                Some(config.clone())
            ),
            Some(config.join("photos").join("Symbios Overlands")),
            "no Pictures anywhere: the app's own folder"
        );
        assert_eq!(
            photos_dir_from(env(vec![("HOME", "relative/home")]), |_| true, None, None),
            None,
            "a relative home is no home"
        );
        assert_eq!(photos_dir_from(env(Vec::new()), |_| true, None, None), None);
    }

    /// **`user-dirs.dirs` is read as the spec writes it** (#1974 L8): the
    /// last `XDG_PICTURES_DIR` line not commented out, quoted, either
    /// `$HOME/...` (expanded) or absolute; anything else is no answer.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_xdg_pictures_line_is_read_as_the_spec_writes_it() {
        use std::path::{Path, PathBuf};
        let home = if cfg!(windows) {
            Path::new(r"C:\home\ann")
        } else {
            Path::new("/home/ann")
        };
        let absolute = if cfg!(windows) {
            r"C:\photos"
        } else {
            "/srv/photos"
        };
        let rows: Vec<(String, Option<PathBuf>)> = vec![
            (
                "XDG_PICTURES_DIR=\"$HOME/Bilder\"".into(),
                Some(home.join("Bilder")),
            ),
            (
                "  XDG_PICTURES_DIR=\"$HOME/My Pictures\"  ".into(),
                Some(home.join("My Pictures")),
            ),
            (
                format!("XDG_PICTURES_DIR=\"{absolute}\""),
                Some(PathBuf::from(absolute)),
            ),
            (
                "XDG_PICTURES_DIR=\"$HOME\"".into(),
                Some(home.to_path_buf()),
            ),
            (
                "XDG_PICTURES_DIR=\"$HOME/A\"\nXDG_PICTURES_DIR=\"$HOME/B\"".into(),
                Some(home.join("B")),
            ),
            ("# XDG_PICTURES_DIR=\"$HOME/Bilder\"".into(), None),
            ("XDG_PICTURES_DIR=$HOME/Bilder".into(), None),
            ("XDG_PICTURES_DIR=\"relative/Bilder\"".into(), None),
            ("XDG_MUSIC_DIR=\"$HOME/Musik\"".into(), None),
            (String::new(), None),
        ];
        for (text, expected) in rows {
            assert_eq!(xdg_pictures_dir(&text, Some(home)), expected, "{text:?}");
        }
        assert_eq!(
            xdg_pictures_dir("XDG_PICTURES_DIR=\"$HOME/Bilder\"", None),
            None,
            "no home to expand"
        );
    }
}
