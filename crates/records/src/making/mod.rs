//! The bench two trades share: what the catalogue's items and the seeded
//! vehicles are both built with.
//!
//! - [`placing`]: a part at a place, and the turns that aim it;
//! - [`solids`]: the plain ones, a box, a ball and a drum;
//! - [`wrought`]: a drawing of many small pieces, written as one grammar;
//! - [`book`] and [`tight`]: many parts bound into one, and that one in fewer
//!   bytes, both by the words a grammar reads in its own way (`meant`);
//! - [`light`]: the light a lamp carries, and [`clusters`] what a set of them
//!   costs a browser;
//! - [`emitter`]: sparks, smoke and spray.
//!
//! A thing only the catalogue draws with stays in its own vocabulary
//! (`catalogue::items::util`), which lists these beside its own, and a thing
//! only a vehicle needs stays in `vehicles::common`: this module lies under
//! both, so a change here builds both again.

pub mod book;
pub mod clusters;
mod emitter;
pub mod light;
mod meant;
mod placing;
mod solids;
pub mod tight;
#[cfg(feature = "test-kit")]
pub mod watch;
pub mod wrought;

pub use book::bind_tight;
pub use emitter::Emitter;
pub use meant::meant;
pub use placing::{aim_y, id_quat, plus, prim, quat_mul, quat_y, quat_z, turned};
pub use solids::{cuboid, cylinder, sphere};
