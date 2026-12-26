//! The numbers under everything: what a record falls back to where it leaves
//! something open, what it is held to, and the few constants the vehicles, the
//! catalogue and the seeded worlds are made with.
//!
//! They were part of [`crate::config`], which every layer read, so a changed
//! button height built the whole program again. What only the game reads is
//! still there. A constant belongs here when something below the game reads it
//! (`tests/layers.rs` says so when it does not), and nowhere else.
//!
//! `pub(crate)` throughout, for the reason [`crate::config`] gives, except
//! [`bounds`], which the integration tests read.

pub(crate) mod bodies;
pub mod bounds;
pub(crate) mod clouds;
pub(crate) mod fog;
pub(crate) mod grading;
pub(crate) mod ground;
pub(crate) mod hours;
pub(crate) mod http;
pub(crate) mod light;
pub(crate) mod sound;
pub(crate) mod view;
pub(crate) mod water;
