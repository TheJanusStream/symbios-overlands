//! The Catalogue's small pictures (#2081): how a shelf's file is laid out,
//! read here by the game and written by the drawing tool
//! (`render --catalogue-pictures`, `crates/render/src/pictures.rs`).
//!
//! One file a shelf, `assets/catalogue/<shelf>.shelf`, so opening a shelf is
//! one request and nothing is fetched for a shelf nobody opens. In it the
//! pictures stand in the shelf's own order, [`ACROSS`] to a strip, and every
//! strip is a small WebP of its own: the game unpacks the strip it is about to
//! show and no other, which takes a couple of milliseconds where a whole shelf
//! at once would hold the frame for a tenth of a second.
//!
//! The file says itself what is in it, so a file drawn before the last few
//! entries were added still shows the right picture for each of the others,
//! and an entry without one is shown by its name:
//!
//! ```text
//! symbios shelf 1
//! cell 112
//! bench 142 97 85          a picture: its slug, then how wide, high and
//! lantern 43 316 82        deep it stands, in centimetres (0 0 0: not said)
//! strip 18210              a strip: how many bytes it is, in order
//!                          an empty line, then the strips' bytes
//! ```

use std::collections::HashMap;
use std::ops::Range;

/// Pictures to a strip.
pub const ACROSS: usize = 8;

/// What the file is called that is no shelf's: a picture of every kind of animal by
/// itself, for the travel journal (#2175).
pub const ANIMALS: &str = "animals";

/// What the picture of an animal is filed under there: its name in one word.
pub fn animal_slug(who: &str) -> String {
    who.replace(' ', "_")
}

/// The first line of every file: a later layout changes the number, and this
/// build then shows names rather than nonsense.
const MAGIC: &str = "symbios shelf 1";

/// The largest side a cell may claim. A file is this build's own, but it is
/// still read from a server.
const MAX_CELL: u32 = 512;

/// One picture in a shelf's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    /// Which picture of the file it is: strip `index / ACROSS`, place
    /// `index % ACROSS` in it.
    pub index: usize,
    /// How wide, high and deep the thing stands, in centimetres; zeros where
    /// the drawing did not say.
    pub size_cm: [u32; 3],
}

/// A shelf's file, its strips still packed.
#[derive(Clone, Debug, Default)]
pub struct ShelfFile {
    /// A cell's side in pixels.
    pub cell: u32,
    cells: HashMap<String, Cell>,
    strips: Vec<Range<usize>>,
    bytes: Vec<u8>,
}

impl ShelfFile {
    /// Read a file, or say what is wrong with it.
    pub fn parse(bytes: Vec<u8>) -> Result<Self, String> {
        let end = bytes
            .windows(2)
            .position(|pair| pair == b"\n\n")
            .ok_or("no empty line ends its list")?;
        let head = std::str::from_utf8(&bytes[..end]).map_err(|e| format!("its list: {e}"))?;
        let mut lines = head.lines();
        if lines.next() != Some(MAGIC) {
            return Err(format!("it does not start with \"{MAGIC}\""));
        }
        let mut file = Self::default();
        let mut at = end + 2;
        for line in lines {
            let mut words = line.split(' ');
            let first = words.next().unwrap_or_default();
            let mut number = || -> Result<u32, String> {
                words
                    .next()
                    .and_then(|word| word.parse().ok())
                    .ok_or_else(|| format!("a number is missing in {line:?}"))
            };
            match first {
                "cell" => {
                    file.cell = number()?;
                    if !(1..=MAX_CELL).contains(&file.cell) {
                        return Err(format!("a cell of {} pixels", file.cell));
                    }
                }
                "strip" => {
                    let next = at
                        .checked_add(number()? as usize)
                        .filter(|next| *next <= bytes.len())
                        .ok_or("a strip reaches past the end of the file")?;
                    file.strips.push(at..next);
                    at = next;
                }
                slug => {
                    let index = file.cells.len();
                    let size_cm = [number()?, number()?, number()?];
                    if file
                        .cells
                        .insert(slug.to_owned(), Cell { index, size_cm })
                        .is_some()
                    {
                        return Err(format!("{slug} is in it twice"));
                    }
                }
            }
        }
        if file.cell == 0 || file.strips.len() != file.cells.len().div_ceil(ACROSS) {
            return Err(format!(
                "{} pictures of {} pixels in {} strips",
                file.cells.len(),
                file.cell,
                file.strips.len()
            ));
        }
        file.bytes = bytes;
        Ok(file)
    }

    /// The file's bytes for these pictures and their strips, already packed.
    pub fn write(cell: u32, cells: &[(&str, [u32; 3])], strips: &[Vec<u8>]) -> Vec<u8> {
        use std::fmt::Write as _;
        let mut head = format!("{MAGIC}\ncell {cell}\n");
        for (slug, [w, h, d]) in cells {
            let _ = writeln!(head, "{slug} {w} {h} {d}");
        }
        for strip in strips {
            let _ = writeln!(head, "strip {}", strip.len());
        }
        head.push('\n');
        let mut bytes = head.into_bytes();
        for strip in strips {
            bytes.extend_from_slice(strip);
        }
        bytes
    }

    /// The picture of `slug`, if the file has one.
    pub fn cell_of(&self, slug: &str) -> Option<Cell> {
        self.cells.get(slug).copied()
    }

    /// How many strips there are.
    pub fn strips(&self) -> usize {
        self.strips.len()
    }

    /// Unpack one strip: its width and height in pixels, and its pixels.
    pub fn unpack(&self, strip: usize) -> Result<image::RgbaImage, String> {
        let range = self.strips.get(strip).ok_or("no such strip")?.clone();
        let picture =
            image::load_from_memory_with_format(&self.bytes[range], image::ImageFormat::WebP)
                .map_err(|e| e.to_string())?
                .into_rgba8();
        if picture.height() != self.cell || picture.width() != self.cell * ACROSS as u32 {
            return Err(format!(
                "a strip of {} by {} pixels",
                picture.width(),
                picture.height()
            ));
        }
        Ok(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> Vec<u8> {
        ShelfFile::write(
            4,
            &[("bench", [142, 97, 85]), ("lantern", [43, 316, 82])],
            &[vec![1, 2, 3]],
        )
    }

    #[test]
    fn a_file_reads_back_as_it_was_written() {
        let file = ShelfFile::parse(two()).expect("reads");
        assert_eq!((file.cell, file.strips()), (4, 1));
        assert_eq!(
            file.cell_of("lantern"),
            Some(Cell {
                index: 1,
                size_cm: [43, 316, 82]
            })
        );
        assert_eq!(file.cell_of("sofa"), None);
        assert_eq!(&file.bytes[file.strips[0].clone()], &[1, 2, 3]);
        assert!(file.unpack(0).is_err(), "three bytes are no picture");
        assert!(file.unpack(1).is_err(), "there is no second strip");
    }

    /// A page that is no file of ours - an error page, half a download, a
    /// later layout - is refused with a reason, never a panic.
    #[test]
    fn what_is_no_shelf_is_refused() {
        let whole = two();
        assert!(ShelfFile::parse(whole[..whole.len() - 1].to_vec()).is_err());
        for bad in [
            &b""[..],
            b"<html>not found</html>\n\n",
            b"symbios shelf 2\ncell 4\n\n",
            b"symbios shelf 1\n\n",
            b"symbios shelf 1\ncell 4\nbench 1 2\nstrip 0\n\n",
            b"symbios shelf 1\ncell 99999\n\n",
            b"symbios shelf 1\ncell 4\nbench 1 2 3\n\n",
            b"symbios shelf 1\ncell 4\nstrip 4294967295\n\n",
        ] {
            assert!(ShelfFile::parse(bad.to_vec()).is_err(), "{bad:?}");
        }
    }

    /// What unpacking costs the frame that does it, over every strip of the
    /// shipped files: `-- --ignored --nocapture what_a_strip_costs`.
    #[test]
    #[ignore = "a measurement"]
    fn what_a_strip_costs() {
        for shelf in crate::listing::shelves::Shelf::ALL {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets/catalogue")
                .join(format!("{}.shelf", shelf.file_stem()));
            let file = ShelfFile::parse(std::fs::read(&path).expect("the file")).expect("reads");
            let mut took: Vec<f64> = (0..file.strips())
                .map(|strip| {
                    let from = std::time::Instant::now();
                    file.unpack(strip).expect("unpacks");
                    from.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            took.sort_by(f64::total_cmp);
            println!(
                "{}: {} strips, {:.2} ms in the middle, {:.2} ms at most",
                shelf.file_stem(),
                took.len(),
                took[took.len() / 2],
                took[took.len() - 1]
            );
        }
    }
}
