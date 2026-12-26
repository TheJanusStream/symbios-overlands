//! Centralised **behaviour** constants for Symbios Overlands: the values the
//! client is compiled with, as opposed to the ones a record carries.
//!
//! Modules mirror the source file that consumes each constant group.
//!
//! What does **not** live here: anything the owner can tune. Terrain shape,
//! erosion, splat layers, water appearance and material finish are all
//! record-carried, and their tuning lives on the `Sovereign*` types'
//! `Default` impls in [`crate::pds`] with their hostile-input ceilings in
//! `pds::sanitize::limits`. Before #1157 this file also held a full
//! pre-record terrain pipeline - hydraulic/voronoi/thermal erosion and four
//! splat layers, 62 constants - that adjusted nothing at all: they had been
//! superseded by `SovereignTerrainConfig` and nothing referenced them. A
//! decoy knob in the file a contributor is told to look in first is worse
//! than no knob.
//!
//! Nor what a record falls back to or is held to, and whatever else the
//! records, the vehicles, the catalogue and the seeded worlds read: that is
//! [`crate::basis`], under them. A constant here is the game's own, so
//! changing one builds the game again and nothing below it.
//!
//! Everything here is `pub(crate)`. That is deliberate and load-bearing:
//! `pub` items in a `pub` module are exempt from the `dead_code` lint, which
//! is exactly why the decoys survived. At crate visibility `-D warnings`
//! reports the next one the day it stops being used.

pub(crate) mod asset;
pub(crate) mod attract;
pub(crate) mod camera;
pub(crate) mod detail;
pub(crate) mod diagnostics;
pub(crate) mod draw_distance;
pub(crate) mod grass;
pub(crate) mod interaction;
pub(crate) mod lighting;
pub(crate) mod login;
pub(crate) mod material;
pub(crate) mod network;
pub(crate) mod rover;
pub(crate) mod state;
pub(crate) mod terrain;
pub(crate) mod textures;
pub(crate) mod vegetation_wind;

// Unix-only like the client itself: the wasm check denies warnings, and a
// constant nothing on that target reads is one.
#[cfg(unix)]
pub(crate) mod agent;
pub(crate) mod ui;

// ---------------------------------------------------------------------------
// Invariants
// ---------------------------------------------------------------------------
// The cross-constant relationships this file's doc comments promise, as
// compile-time assertions - a violation is a build failure, not a test
// failure, so it cannot be reached on any platform.
//
// This is the half of #1157 that deletion could not fix. The dead-code lint
// now catches a constant nothing *reads*; nothing caught a constant that is
// read and quietly contradicts the sentence beside it, and three of these
// span files, where no reviewer sees both numbers at once.

// A shadow cascade set whose first split sits at or beyond its own maximum
// distance still draws shadows - Bevy's builder does not check the pair -
// but its split comes out flat or backwards, so the first cascade shades
// every depth out to its own bound and the others go all but unused
// (`shadow_reach::tests::an_inverted_pair_is_split_backwards_not_refused`).
// `shadow_reach::reach` keeps the zoomed cuts rising too -
// `the_first_cascade_always_ends_inside_the_reach` - so this holds the rest
// pair it starts from, and the three below hold the premises the zoom rule
// is built on (#1475).
const _: () = assert!(lighting::CASCADE_FIRST_FAR < lighting::CASCADE_MAX_DIST);
// "At rest the cuts are what they always were": the first-cascade share cap
// must not bind at the rest zoom, or the default view's first cascade moves.
const _: () = assert!(
    lighting::CASCADE_FIRST_FAR < lighting::CASCADE_MAX_DIST * lighting::CASCADE_FIRST_SHARE_MAX
);
// A share of 1 or more lets the first cascade reach the last bound, which
// splits flat or backwards (above). 0 or less puts it at or behind the camera, and
// that Bevy's builder does refuse: with more than one cascade it asserts the
// first bound lies past its 0.1 m near bound, and the panic aborts the
// client.
const _: () =
    assert!(lighting::CASCADE_FIRST_SHARE_MAX > 0.0 && lighting::CASCADE_FIRST_SHARE_MAX < 1.0);
// The zoom rule reaches `CASCADE_MAX_DIST - ORBIT_RADIUS` past the player:
// the rest reach has to end beyond the rest camera's own focus.
const _: () = assert!(lighting::CASCADE_MAX_DIST > crate::basis::view::ORBIT_RADIUS);

// The splat albedo fade (#1320) ramps between its two distances, and
// splat.wesl switches it off when they are equal or inverted, which quietly
// brings the far-ground cross-hatch back.
const _: () = assert!(terrain::splat::ALBEDO_FADE_NEAR < terrain::splat::ALBEDO_FADE_FAR);
// "The fade has to finish while the fog still shows the ground." A far
// distance at or past VISIBILITY leaves ground the fog still shows with the
// fade unfinished, and the hatch stays there where the fog does not hide it.
const _: () = assert!(terrain::splat::ALBEDO_FADE_FAR < crate::basis::fog::VISIBILITY);
