//! Exploring what can be rolled (#2119): the pieces of a window that shows
//! some candidates at a time, lets a person keep the lines they like and roll
//! the rest, and never loses anything they have seen. The window for new
//! worlds ([`crate::ui::new_world`]) is made of them.
//!
//! They know nothing of what is rolled:
//!
//! * [`history`] - the rolls made so far and the changes to them, back and
//!   forward;
//! * [`sketches`] - the candidates' pictures, made in the background a few at
//!   a time and kept while there is room;
//! * [`grid`] - the candidates as tiles, picked by pointer or keyboard, and
//!   the strip of earlier rolls;
//! * [`count`] - how many of them there are at a time;
//! * [`columns`] - where the parts stand, on a wide screen and on a narrow one;
//! * [`lines`] - a line of what a candidate is made of, with its drop-down,
//!   its die and its lock of two or three states, and the row of a slider;
//! * [`bar`] - the slim bar while somebody tries a candidate out.
//!
//! What a window adds is its candidate (anything that is `Clone` and
//! `PartialEq`, with a text that names it), what its lines are and how a
//! change to one is made, a job that sketches a candidate, and what trying
//! one out does.

pub(crate) mod bar;
pub(crate) mod columns;
pub(crate) mod count;
pub(crate) mod grid;
pub(crate) mod history;
pub(crate) mod lines;
pub(crate) mod sketches;

/// Fresh numbers to roll with: a row of its own for each window.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Dice(u64);

impl Dice {
    /// Shaken by the moment `now_secs` and whoever rolls, `salt`.
    pub(crate) fn shaken(now_secs: f64, salt: u64) -> Self {
        Self(crate::ui::editable::dice_seed(now_secs, salt))
    }

    /// The next number.
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        crate::ui::editable::dice_seed(0.0, self.0)
    }
}
