//! Unpacks the web build's program (#2126).
//!
//! The program is 86 MB, and the server sends it packed with gzip, in about 23.
//! Packed with brotli it is about 14: much of it is the same functions built again
//! and again for other types, and gzip looks back 32 KB for something it has seen,
//! brotli 16 MB. The server packs with gzip only, and few browsers unpack
//! brotli for a page that asks (Firefox since 147, no Chrome so far), so the site
//! carries the packed file beside the plain one and the page unpacks it with this.
//!
//! The other half is `unpack.js`, which feeds it from the download as that
//! arrives: a part is written to [`room`], [`give`] says how long it is, and
//! [`unpack`] is called until it asks for more. One instance unpacks one file. It
//! holds the 16 MB brotli looks back, and unpacks some 400 MB a second.

use brotli_decompressor::{BrotliDecompressStream, BrotliResult, BrotliState, StandardAlloc};
use std::cell::RefCell;

/// How much is given at a time.
const ROOM: usize = 1 << 16;
/// How much is taken at a time.
const TAKEN: usize = 1 << 18;

/// What [`unpack`] answers when all it was given is used up.
const MORE: i32 = -1;
/// What [`unpack`] answers at the end of the file.
const END: i32 = -2;
/// What [`unpack`] answers when this is no brotli, or not all of it.
const BROKEN: i32 = -3;

struct Unpacker {
    packed: Box<[u8]>,
    given: usize,
    used: usize,
    plain: Box<[u8]>,
    written: usize,
    state: BrotliState<StandardAlloc, StandardAlloc, StandardAlloc>,
}

impl Unpacker {
    fn new() -> Self {
        Self {
            packed: vec![0; ROOM].into(),
            given: 0,
            used: 0,
            plain: vec![0; TAKEN].into(),
            written: 0,
            state: BrotliState::new(
                StandardAlloc::default(),
                StandardAlloc::default(),
                StandardAlloc::default(),
            ),
        }
    }

    fn give(&mut self, bytes: usize) {
        self.given = bytes.min(ROOM);
        self.used = 0;
    }

    /// How many bytes now stand at the start of `plain`, or one of the three
    /// answers below nought.
    fn unpack(&mut self) -> i32 {
        let mut left = self.given - self.used;
        let (mut free, mut at) = (self.plain.len(), 0);
        let state = BrotliDecompressStream(
            &mut left,
            &mut self.used,
            &self.packed[..self.given],
            &mut free,
            &mut at,
            &mut self.plain,
            &mut self.written,
            &mut self.state,
        );
        match state {
            BrotliResult::ResultFailure => BROKEN,
            _ if at > 0 => at as i32,
            BrotliResult::ResultSuccess if left > 0 => BROKEN,
            BrotliResult::ResultSuccess => END,
            BrotliResult::NeedsMoreInput | BrotliResult::NeedsMoreOutput => MORE,
        }
    }
}

thread_local! {
    static UNPACKER: RefCell<Unpacker> = RefCell::new(Unpacker::new());
}

/// Where the next part of the packed file is written to. The first call takes
/// the memory, which may move what a page holds of it: ask before looking.
#[unsafe(no_mangle)]
pub extern "C" fn room() -> *mut u8 {
    UNPACKER.with_borrow_mut(|it| it.packed.as_mut_ptr())
}

/// How many bytes there is room for.
#[unsafe(no_mangle)]
pub extern "C" fn room_for() -> usize {
    ROOM
}

/// So many bytes of the packed file stand in [`room`] now.
#[unsafe(no_mangle)]
pub extern "C" fn give(bytes: usize) {
    UNPACKER.with_borrow_mut(|it| it.give(bytes));
}

/// Unpacks on: how many bytes stand at [`plain`] now, -1 when it wants more, -2
/// at the end of the file, -3 when the file is broken.
#[unsafe(no_mangle)]
pub extern "C" fn unpack() -> i32 {
    UNPACKER.with_borrow_mut(Unpacker::unpack)
}

/// Where the unpacked bytes stand until the next call of [`unpack`].
#[unsafe(no_mangle)]
pub extern "C" fn plain() -> *const u8 {
    UNPACKER.with_borrow(|it| it.plain.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "A world, " a thousand times over, packed as `scripts/pack_wasm.mjs`
    /// packs.
    const PACKED: &[u8] = &[
        31, 39, 35, 248, 37, 65, 88, 130, 106, 146, 203, 138, 129, 10, 236, 108, 13, 128, 0,
    ];

    fn unpacked(packed: &[u8], part: usize) -> Result<Vec<u8>, i32> {
        let mut it = Unpacker::new();
        let mut plain = Vec::new();
        for part in packed.chunks(part) {
            it.packed[..part.len()].copy_from_slice(part);
            it.give(part.len());
            loop {
                match it.unpack() {
                    MORE => break,
                    END => return Ok(plain),
                    BROKEN => return Err(BROKEN),
                    bytes => plain.extend_from_slice(&it.plain[..bytes as usize]),
                }
            }
        }
        Err(MORE)
    }

    #[test]
    fn a_file_comes_out_as_it_went_in_however_it_arrives() {
        let plain = "A world, ".repeat(1000).into_bytes();
        for part in [1, 7, PACKED.len()] {
            assert_eq!(unpacked(PACKED, part).as_ref(), Ok(&plain), "by {part}");
        }
    }

    #[test]
    fn a_file_cut_short_asks_for_the_rest_and_a_wrong_one_is_refused() {
        assert_eq!(unpacked(&PACKED[..PACKED.len() - 1], 7), Err(MORE));
        assert_eq!(unpacked(b"\0asm, not packed at all", 7), Err(BROKEN));
        let mut longer = PACKED.to_vec();
        longer.push(0);
        assert_eq!(unpacked(&longer, longer.len()), Err(BROKEN));
    }
}
