//! The bench two trades share: what the catalogue's items and the seeded
//! vehicles are both built with.
//!
//! - [`placing`]: a part at a place, and the turns that aim it;
//! - [`wrought`]: a drawing of many small pieces, written as one grammar;
//! - [`book`] and [`tight`]: many parts bound into one, and that one in fewer
//!   bytes;
//! - [`light`]: the light a lamp carries;
//! - [`emitter`]: sparks, smoke and spray.
//!
//! A thing only the catalogue draws with stays in its own vocabulary
//! (`catalogue::items::util`), which lists these beside its own, and a thing
//! only a vehicle needs stays in `vehicles::common`: this module lies under
//! both, so a change here builds both again.

pub(crate) mod book;
mod emitter;
pub(crate) mod light;
mod placing;
pub(crate) mod tight;
pub(crate) mod wrought;

pub(crate) use book::bind_tight;
pub(crate) use emitter::Emitter;
pub(crate) use placing::{aim_y, id_quat, plus, prim, quat_mul, quat_y, quat_z, turned};
