//! The numbers under everything: what a record falls back to where it leaves
//! something open, what it is held to, and the few constants the vehicles, the
//! catalogue and the seeded worlds are made with.
//!
//! They were part of `config`, which every layer read, so a changed
//! button height built the whole program again. What only the game reads is
//! still there. A constant belongs here when something below the game reads it
//! (`tests/layers.rs` says so when it does not), and nowhere else.
//!
//! `pub(crate)` throughout, for the reason `config` gives, except
//! [`bounds`], which the integration tests read.

pub mod bodies;
pub mod bounds;
pub mod clouds;
pub mod fog;
pub mod grading;
pub mod ground;
pub mod hours;
pub mod http;
pub mod light;
pub mod sound;
pub mod view;
pub mod water;
