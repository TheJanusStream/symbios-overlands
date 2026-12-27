//! The records of Symbios Overlands.

#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

pub mod basis;
pub mod bodies;
pub mod deriving;
#[cfg(not(target_arch = "wasm32"))]
pub mod faults;
pub mod growing;
pub mod making;
pub mod measure;
pub mod mesher;
pub mod pace;
pub mod pds;
pub mod seeded;
pub mod sound_bake;
pub mod text;
pub mod time_of_day;
