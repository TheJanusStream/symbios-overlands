//! What is wrong with a built thing, read off its geometry.
//!
//! - [`overlap`]: two faces drawn in one place, which flicker;
//! - [`loose`]: a part that touches nothing the thing stands by.
//!
//! Both mesh a generator with the game's own mesher ([`body`] and
//! [`geometry`] are the second's) and need no world, so everything that is
//! built can be held to them by its own tests: every catalogue item is, and
//! every seeded vehicle may be. Who asks about a whole record or a world -
//! the agent after `room set`, the drawing tool's reports - asks these and
//! words its own answer.

pub(crate) mod body;
pub(crate) mod geometry;
pub(crate) mod loose;
pub(crate) mod overlap;
