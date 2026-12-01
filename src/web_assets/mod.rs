//! The web build's default asset source (#1958).
//!
//! GitHub Pages serves the deployed `assets/`, and on every page load Bevy
//! asked it for about 73 files the deploy does not have: a `.meta` beside each
//! asset (the asset server's meta check), and a `shaders/<module>/<item>.wesl`
//! for every item a WESL shader imports (bevy_shader's loader tries each
//! imported name as a module of its own before the module that holds it). The
//! Pages CDN answered a dozen of those misses per load with `503` rather than
//! `404`, and Bevy takes a 503 as final: on a meta check it fails the load, and
//! in the shader loader's probe it drops a module that does exist. Lose
//! `ground_common`, `sky_common` or `storm_common` that way and no material
//! importing it ever compiles - the world stands invisible round the few
//! things drawn with Bevy's built-in materials (the avatar, a profile picture,
//! the portal), while the World Editor shows its record intact.
//!
//! So the web build reads its assets through `reader::ShippedAssetReader`:
//!
//! - A path the deploy does not ship is "not found" at once, without a request
//!   ([`shipped`]). The list is the build's own `assets/`, written by `build.rs`
//!   with `walk::shipped_files` - the folder deploy.yml copies beside the page.
//! - A file it does ship is asked for again when the server or the network
//!   failed rather than answered ([`retry`]).
//! - Every file it asks for carries the build's version, `?v=<sha>` on a
//!   stamped build, so a deploy's assets are URLs no cache has seen
//!   ([`version`], #1955).
//!
//! Native builds read the folder from disk as before. Target-neutral apart from
//! the reader, so the native suite tests the rules.

// Only the web build's reader calls these; the native build compiles them for
// the tests.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod retry;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod shipped;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod version;

#[cfg(target_arch = "wasm32")]
mod reader;
#[cfg(test)]
mod walk;

#[cfg(target_arch = "wasm32")]
pub(crate) use reader::{default_source, sleep};
// The CJK face is fetched outside the asset server and asks again by the same
// rules (`ui::fonts`, #1959).
pub(crate) use retry::retrying;
