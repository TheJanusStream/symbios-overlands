//! The words of a sign, drawn into its texture (#2084).
//!
//! A sign's text ([`SignWords`]) is in the record; its picture is made here,
//! on the machine of whoever looks at it: broken into lines, as large as the
//! board lets it be, in one of three typefaces the program carries anyway -
//! so words cost a visitor's download nothing. A letter the chosen face
//! lacks is taken from one that has it.
//!
//! The board's colour is drawn in with the letters and the material's tint
//! left white, or a coloured board would tint the letters too. On a sign
//! that is see-through ([`Board::Clear`]) only the letters are drawn, so
//! words can stand on whatever is behind them.
//!
//! One picture a frame ([`draw_words`]): a street of signs fills in over a
//! few frames instead of holding one up.

use std::collections::VecDeque;
use std::sync::OnceLock;

use ab_glyph::{Font, FontRef, GlyphId, Point, PxScale, ScaleFont};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};

use super::image_cache::{BlobImageCache, PaintInto, PaintTarget};
use crate::pds::sign_words::{SignWords, Typeface, WordsAlign};

/// The longer side of a sign's picture, texels.
const LONG_SIDE: u32 = 512;
/// The same for a sign with much on it, whose letters are small.
const LONG_SIDE_FULL: u32 = 1024;
/// From how many characters on a sign has much on it.
const FULL: usize = 60;
/// No side is drawn smaller: a very long, low board would have no height.
const SHORT_SIDE: u32 = 64;
/// How much of the board's shorter side stays free around the words.
const MARGIN: f32 = 0.08;
/// The smallest letters a word is kept whole for, texels high.
const READABLE: f32 = 12.0;
/// Pictures kept for the next sign that says the same. A sign on screen
/// keeps its own whatever this says.
const KEPT: usize = 48;

/// What the letters stand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Board {
    /// A board of this colour.
    Painted([u8; 3]),
    /// Nothing: the letters alone.
    Clear,
}

/// Everything a picture depends on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WordsKey {
    words: SignWords,
    board: Board,
    width: u32,
    height: u32,
}

impl WordsKey {
    /// `words` on a board `size` metres wide and high. The picture has the
    /// board's proportions and not its measure, so a sign made larger as a
    /// whole keeps its picture.
    pub fn new(words: &SignWords, board: Board, size: [f32; 2]) -> Self {
        let long = if words.text.chars().count() >= FULL {
            LONG_SIDE_FULL
        } else {
            LONG_SIDE
        };
        let [w, h] = size.map(|side| {
            if side.is_finite() {
                side.max(0.001)
            } else {
                1.0
            }
        });
        let scale = long as f32 / w.max(h);
        // In steps, so that dragging a board's size does not draw a new
        // picture for every hair's breadth.
        let texels = |side: f32| ((side * scale / 8.0).round() as u32 * 8).clamp(SHORT_SIDE, long);
        Self {
            words: words.clone(),
            board,
            width: texels(w),
            height: texels(h),
        }
    }
}

/// The pictures drawn and those asked for.
#[derive(Default)]
pub struct WordsArt {
    drawn: VecDeque<(WordsKey, Handle<Image>)>,
    asked: VecDeque<(WordsKey, Vec<PaintTarget>)>,
}

impl WordsArt {
    /// The picture for `key` where there is one; else `target` waits for it.
    pub fn ask(&mut self, key: WordsKey, target: PaintTarget) -> Option<Handle<Image>> {
        if let Some((_, image)) = self.drawn.iter().find(|(drawn, _)| *drawn == key) {
            return Some(image.clone());
        }
        match self.asked.iter_mut().find(|(asked, _)| *asked == key) {
            Some((_, targets)) => targets.push(target),
            None => self.asked.push_back((key, vec![target])),
        }
        None
    }

    /// Whether any sign still waits for its words.
    pub fn is_waiting(&self) -> bool {
        !self.asked.is_empty()
    }

    /// Forget who waits: the world they stood in is gone.
    pub fn clear(&mut self) {
        self.asked.clear();
        self.drawn.clear();
    }
}

/// Paint `words` onto the material `into` names, now or when they are drawn.
/// Until then it keeps its own colour, which is the board's.
pub(super) fn request_words(
    cache: &mut BlobImageCache,
    into: PaintInto<'_>,
    words: &SignWords,
    board: Board,
    size: [f32; 2],
) {
    // A bare board is what its material is already; a sign of letters alone
    // with no letters has to be drawn, or it would be a pane.
    if words.text.trim().is_empty() && board != Board::Clear {
        return;
    }
    let key = WordsKey::new(words, board, size);
    if let Some(image) = cache.words.ask(key, into.target()) {
        into.paint_untinted(image);
    }
}

/// Draw the next picture asked for and paint it on every sign that waits.
pub fn draw_words(
    mut cache: ResMut<BlobImageCache>,
    mut images: ResMut<Assets<Image>>,
    mut standard: ResMut<Assets<StandardMaterial>>,
    mut weathered: ResMut<Assets<crate::weathered::WeatheredMaterial>>,
) {
    if !cache.words.is_waiting() {
        return;
    }
    let art = &mut cache.bypass_change_detection().words;
    let Some((key, targets)) = art.asked.pop_front() else {
        return;
    };
    let image = images.add(picture(&key));
    for target in targets {
        target.paint_untinted(&mut standard, &mut weathered, &image);
    }
    art.drawn.push_back((key, image));
    if art.drawn.len() > KEPT {
        art.drawn.pop_front();
    }
}

/// The picture for `key`, its whole mip chain with it: a sign is mostly seen
/// from afar, where letters without one crawl.
fn picture(key: &WordsKey) -> Image {
    let rgba = raster(key);
    let (data, levels) = crate::banner::mipped(&rgba, key.width, key.height);
    let mut image = Image::default();
    image.texture_descriptor.size = Extent3d {
        width: key.width,
        height: key.height,
        depth_or_array_layers: 1,
    };
    image.texture_descriptor.dimension = TextureDimension::D2;
    image.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    image.texture_descriptor.mip_level_count = levels;
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING;
    image.sampler = ImageSampler::linear();
    // Never read again on this side, and a street of signs is megabytes.
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.data = Some(data);
    image
}

// ---------------------------------------------------------------------------
// Letters
// ---------------------------------------------------------------------------

/// The three faces, in the order a missing letter is looked for.
fn faces() -> &'static [FontRef<'static>; 3] {
    static FACES: OnceLock<[FontRef<'static>; 3]> = OnceLock::new();
    FACES.get_or_init(|| {
        let shipped = |bytes: &'static [u8]| {
            FontRef::try_from_slice(bytes).expect("a typeface in the program is a typeface")
        };
        [
            shipped(crate::text::NOTO_SANS),
            shipped(epaint_default_fonts::UBUNTU_LIGHT),
            shipped(epaint_default_fonts::HACK_REGULAR),
        ]
    })
}

fn index_of(face: Typeface) -> usize {
    match face {
        Typeface::Plain => 0,
        Typeface::Light => 1,
        Typeface::Typewriter => 2,
    }
}

/// The face that has `letter`, the chosen one first, and the letter in it.
/// With none, the chosen one's sign for "no such letter".
fn letter_of(face: Typeface, letter: char) -> (usize, GlyphId) {
    let first = index_of(face);
    [first, 0, 2, 1]
        .into_iter()
        .map(|index| (index, faces()[index].glyph_id(letter)))
        .find(|(_, glyph)| glyph.0 != 0)
        .unwrap_or((first, GlyphId(0)))
}

/// The letters of `text` no face here can draw, each once: what the editor
/// warns of.
pub fn letters_missing(face: Typeface, text: &str) -> Vec<char> {
    let mut missing = Vec::new();
    for letter in text.chars().filter(|c| !c.is_whitespace()) {
        if letter_of(face, letter).1.0 == 0 && !missing.contains(&letter) {
            missing.push(letter);
        }
    }
    missing
}

/// Lines and words are measured at this size and scaled: a letter's width
/// goes with its height exactly, there being no hinting here.
const MEASURED_AT: f32 = 100.0;

/// The width of `text` in one line, at [`MEASURED_AT`].
fn width(face: Typeface, text: &str) -> f32 {
    let mut last: Option<(usize, GlyphId)> = None;
    let mut width = 0.0;
    for letter in text.chars() {
        let (index, glyph) = letter_of(face, letter);
        let font = faces()[index].as_scaled(PxScale::from(MEASURED_AT));
        if let Some((before, left)) = last
            && before == index
        {
            width += font.kern(left, glyph);
        }
        width += font.h_advance(glyph);
        last = Some((index, glyph));
    }
    width
}

/// From one line's foot to the next, at [`MEASURED_AT`].
fn line_height(face: Typeface) -> f32 {
    let font = faces()[index_of(face)].as_scaled(PxScale::from(MEASURED_AT));
    font.ascent() - font.descent() + font.line_gap()
}

/// `text` broken so that no line is wider than `limit` at [`MEASURED_AT`]:
/// between words, and inside one only where it alone is too long.
fn lines(face: Typeface, text: &str, limit: f32) -> Vec<String> {
    // A hair over: at the size where a word fills the board exactly, the
    // rounding of a division must not be what breaks it in two.
    let limit = limit * 1.0005;
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if width(face, &longer) <= limit {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for letter in word.chars() {
                line.push(letter);
                if width(face, &line) > limit && line.chars().count() > 1 {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, letter.to_string()));
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// The largest size at which `text` fits a box, and its lines at that size.
/// Words are kept whole for as long as that leaves letters one can read.
fn fit(face: Typeface, text: &str, across: f32, down: f32) -> (f32, Vec<String>) {
    let tall = line_height(face) / MEASURED_AT;
    let longest = text
        .split_whitespace()
        .map(|word| width(face, word))
        .fold(1.0, f32::max);
    let fits = |size: f32| {
        let lines = lines(face, text, across / size * MEASURED_AT);
        (lines.len() as f32 * size * tall <= down).then_some(lines)
    };
    // One line cannot be taller than the box.
    let mut most = down / tall;
    let whole = across / longest * MEASURED_AT;
    // A single endless word is broken rather than drawn as a hairline.
    if whole >= READABLE {
        most = most.min(whole);
    }
    let (mut low, mut high) = (0.5_f32, most.max(0.5));
    if let Some(lines) = fits(high) {
        return (high, lines);
    }
    for _ in 0..12 {
        let middle = (low + high) / 2.0;
        if fits(middle).is_some() {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low, fits(low).unwrap_or_default())
}

/// The picture's bytes, straight-alpha sRGB, top row first.
fn raster(key: &WordsKey) -> Vec<u8> {
    let (across, down) = (key.width as usize, key.height as usize);
    let [r, g, b] = match key.board {
        Board::Painted(colour) => colour,
        // Of the letters' colour, so that a texel half covered has it too.
        Board::Clear => key.words.ink,
    };
    let bare = if key.board == Board::Clear { 0 } else { 255 };
    let mut rgba: Vec<u8> = std::iter::repeat_n([r, g, b, bare], across * down)
        .flatten()
        .collect();
    let cover = letters(key);
    let ink = key.words.ink;
    for (texel, cover) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(cover) {
        if cover <= 0.0 {
            continue;
        }
        let cover = cover.min(1.0);
        match key.board {
            Board::Clear => texel[3] = (cover * 255.0).round() as u8,
            Board::Painted(board) => {
                for channel in 0..3 {
                    // Mixed as bytes, not as light: dark letters on a light
                    // board keep the weight their typeface was drawn with.
                    let (from, to) = (f32::from(board[channel]), f32::from(ink[channel]));
                    texel[channel] = (from + (to - from) * cover).round() as u8;
                }
            }
        }
    }
    rgba
}

/// How much of each texel the letters cover, 0 to 1.
fn letters(key: &WordsKey) -> Vec<f32> {
    let (wide, high) = (key.width as f32, key.height as f32);
    let mut cover = vec![0.0_f32; (key.width * key.height) as usize];
    let SignWords {
        text,
        face,
        align,
        size,
        ..
    } = &key.words;
    if text.trim().is_empty() {
        return cover;
    }
    let margin = MARGIN * wide.min(high);
    let (across, down) = (wide - 2.0 * margin, high - 2.0 * margin);
    let (largest, _) = fit(*face, text, across, down);
    let size = largest * f32::from(*size) / 100.0;
    // Smaller letters have room for more on a line.
    let lines = lines(*face, text, across / size * MEASURED_AT);
    let step = line_height(*face) / MEASURED_AT * size;
    let own = faces()[index_of(*face)].as_scaled(PxScale::from(size));
    let mut foot = (high - step * lines.len() as f32) / 2.0 + own.ascent() + own.line_gap() / 2.0;
    for line in &lines {
        let long = width(*face, line) / MEASURED_AT * size;
        let mut x = match align {
            WordsAlign::Left => margin,
            WordsAlign::Center => (wide - long) / 2.0,
            WordsAlign::Right => wide - margin - long,
        };
        let mut last: Option<(usize, GlyphId)> = None;
        for letter in line.chars() {
            let (index, glyph) = letter_of(*face, letter);
            let font = faces()[index].as_scaled(PxScale::from(size));
            if let Some((before, left)) = last
                && before == index
            {
                x += font.kern(left, glyph);
            }
            let placed = glyph.with_scale_and_position(size, Point { x, y: foot });
            if let Some(outline) = faces()[index].outline_glyph(placed) {
                let bounds = outline.px_bounds();
                outline.draw(|dx, dy, amount| {
                    let (px, py) = (
                        bounds.min.x as i32 + dx as i32,
                        bounds.min.y as i32 + dy as i32,
                    );
                    if (0..key.width as i32).contains(&px) && (0..key.height as i32).contains(&py) {
                        cover[(py as u32 * key.width + px as u32) as usize] += amount;
                    }
                });
            }
            x += font.h_advance(glyph);
            last = Some((index, glyph));
        }
        foot += step;
    }
    cover
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str, size: [f32; 2]) -> WordsKey {
        WordsKey::new(&SignWords::new(text), Board::Clear, size)
    }

    /// The box the letters fill, in texels: left, top, right, bottom.
    fn inked(key: &WordsKey) -> Option<[u32; 4]> {
        let cover = letters(key);
        let mut found: Option<[u32; 4]> = None;
        for (at, _) in cover.iter().enumerate().filter(|(_, c)| **c > 0.2) {
            let (x, y) = (at as u32 % key.width, at as u32 / key.width);
            let [l, t, r, b] = found.unwrap_or([x, y, x, y]);
            found = Some([l.min(x), t.min(y), r.max(x), b.max(y)]);
        }
        found
    }

    /// Whatever is written on whatever board in whichever hand: all of it is
    /// on the board, and it is as large as that allows.
    #[test]
    fn words_fill_the_board_and_never_leave_it() {
        let long = "Every garden here was planted by somebody who had never planted one. \
                    Take a seed from the box, find a bare spot, and leave a note with your \
                    name so that we can say thank you. The box is refilled on Sundays.";
        for text in [
            "Hi",
            "Welcome to the mill",
            "Donaudampfschifffahrtsgesellschaft",
            long,
        ] {
            for size in [[1.0, 1.0], [2.0, 0.4], [0.3, 1.5]] {
                for face in Typeface::ALL {
                    let mut words = SignWords::new(text);
                    words.face = face;
                    words.sanitize();
                    let key = WordsKey::new(&words, Board::Clear, size);
                    let [l, t, r, b] = inked(&key).expect("something is drawn");
                    assert!(
                        l > 0 && t > 0 && r < key.width - 1 && b < key.height - 1,
                        "{text:?} in {face:?} on {size:?}: {l} {t} {r} {b} of {}x{}",
                        key.width,
                        key.height
                    );
                    let filled = f64::from(r - l) / f64::from(key.width);
                    let tall = f64::from(b - t) / f64::from(key.height);
                    assert!(
                        filled > 0.55 || tall > 0.35,
                        "{text:?} in {face:?} on {size:?} fills {filled:.2} by {tall:.2}"
                    );
                }
            }
        }
    }

    #[test]
    fn lines_break_between_words_and_where_the_writer_broke_them() {
        let face = Typeface::Plain;
        let limit = width(face, "to the mill") + 1.0;
        assert_eq!(
            lines(face, "to the mill and back\n\nby noon", limit),
            ["to the mill", "and back", "", "by noon"]
        );
        let narrow = lines(face, "Donaudampfschiff", width(face, "Donau") + 1.0);
        assert!(narrow.len() >= 3, "{narrow:?}");
        assert_eq!(narrow.concat(), "Donaudampfschiff", "and no letter is lost");
    }

    /// At its largest a word is exactly as wide as the board, where rounding
    /// used to break it in two: "H" over "i" on a tall board.
    #[test]
    fn a_word_that_just_fits_is_not_broken() {
        for face in Typeface::ALL {
            for word in ["Hi", "Mill", "Harbour"] {
                for across in [61.0, 88.3, 97.0, 233.7] {
                    let (_, lines) = fit(face, word, across, across * 4.0);
                    assert_eq!(lines, [word], "{face:?}, {across}");
                }
            }
        }
    }

    #[test]
    fn the_size_and_the_edge_are_kept() {
        let full = inked(&key("Mill", [1.0, 1.0])).expect("drawn");
        let mut words = SignWords::new("Mill");
        words.size = 50;
        words.align = WordsAlign::Left;
        let half = inked(&WordsKey::new(&words, Board::Clear, [1.0, 1.0])).expect("drawn");
        let wide = |b: [u32; 4]| (b[2] - b[0]) as f32;
        assert!((wide(half) / wide(full) - 0.5).abs() < 0.05);
        assert!(half[0] < 60, "at the left edge: {half:?}");
    }

    /// A letter the chosen hand lacks comes from another, and one that none
    /// has is named for the editor.
    #[test]
    fn a_missing_letter_is_borrowed_or_named() {
        assert!(letters_missing(Typeface::Light, "Grüße Привет").is_empty());
        assert_eq!(
            letters_missing(Typeface::Plain, "ok \u{4E16}\u{4E16}"),
            ['\u{4E16}']
        );
    }

    /// An empty text is an empty board, not a panic.
    #[test]
    fn no_words_are_a_bare_board() {
        assert_eq!(inked(&key(" \n ", [1.0, 0.5])), None);
        let bare = WordsKey::new(&SignWords::new(""), Board::Painted([9, 8, 7]), [1.0, 0.5]);
        assert!(
            raster(&bare)
                .as_chunks::<4>()
                .0
                .iter()
                .all(|t| *t == [9, 8, 7, 255])
        );
    }

    /// What one picture costs. By hand:
    /// `cargo test --lib --profile test-release words_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn words_cost() {
        for text in ["Welcome", &"seeds in the box ".repeat(11)] {
            let key = WordsKey::new(
                &SignWords::new(text),
                Board::Painted([200, 180, 140]),
                [1.0, 0.7],
            );
            let started = std::time::Instant::now();
            let image = picture(&key);
            println!(
                "{} letters, {}x{}, {} bytes: {:?}",
                text.len(),
                key.width,
                key.height,
                image.data.map_or(0, |data| data.len()),
                started.elapsed()
            );
        }
    }
}
