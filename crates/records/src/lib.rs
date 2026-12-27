//! The records of Symbios Overlands.

#![allow(rustdoc::private_intra_doc_links)]
#![deny(unsafe_code)]

pub mod basis;
pub mod bodies;
pub mod catalogue;
pub mod deriving;
pub mod entry;
#[cfg(not(target_arch = "wasm32"))]
pub mod faults;
pub mod foundation;
pub mod grounds;
pub mod growing;
pub mod grown;
pub mod making;
pub mod measure;
pub mod mesher;
pub mod pace;
pub mod pds;
pub mod seeded;
pub mod sound_bake;
pub mod text;
pub mod time_of_day;
pub mod worlds;
