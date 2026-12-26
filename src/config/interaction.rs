//! Engine-tuning constants for the optional Phase-4 consumer channels
//! (#246 remainder). These are behaviour constants by design, not
//! authored per-room.

/// Minimum seconds between two stamps of the same contact recipe on the
/// same avatar while the viewer has effects set to Reduced (#1221 f308).
///
/// The sanitiser permits a `cooldown` of 0, and `stamp_decals` only
/// consults the cooldown when it is `> 0.0` - so a Dwell recipe with
/// zero stamps once per frame per avatar, which is what turns a
/// permitted 64 m quad into a wall. A one-second floor keeps an
/// authored effect legible and takes the per-frame case away.
pub const REDUCED_EFFECT_COOLDOWN_SECS: f32 = 1.0;

/// Projected-decal stamper (consumer channel C). Per-recipe decal
/// appearance (ttl / size / alpha / colour / normal offset) is
/// **PDS-authored** since #261 - see
/// [`crate::pds::DecalParams`] (whose `Default` is the canonical
/// seed). The only knob left here is the engine-side population
/// cap, which is a behaviour bound, not artistic per-room data.
pub mod decal {
    /// Hard cap on simultaneously-live decals. When exceeded the
    /// oldest are despawned first, so a long session can't grow an
    /// unbounded quad pile regardless of authored ttl.
    pub const MAX_LIVE: usize = 64;
}

/// Audio-cue consumer (#262). Per-cue appearance (clip / volume /
/// pitch / spatial) is PDS-authored ([`crate::pds::AudioParams`]);
/// the knobs here are engine-side safety/voice bounds.
pub mod audio {
    /// Hard cap on simultaneously-playing contact cue voices. A
    /// many-avatar room or a spammy recipe can't drown the mixer /
    /// exhaust audio device voices; over the cap, new cues are
    /// dropped (never queued).
    pub const MAX_CONCURRENT_VOICES: usize = 24;
    /// Distance (m) between the spatial listener's ears, mounted on
    /// the camera. Roughly a head width - Bevy's 4 m default is far
    /// too wide and over-pans contact cues.
    pub const LISTENER_EAR_GAP: f32 = 0.3;
    /// Cap on a fetched audio clip body (bytes). Generous for a
    /// short Ogg SFX while bounding a hostile/oversized stream the
    /// same way the image cache does.
    pub const MAX_CLIP_BYTES: usize = 4 * 1024 * 1024;
    /// FIFO bound on distinct cached clips before the oldest is
    /// evicted (an attacker streaming randomised source URLs can't
    /// grow client memory without bound).
    pub const MAX_CACHE_ENTRIES: usize = 64;
}
