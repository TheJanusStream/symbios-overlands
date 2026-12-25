//! Canonical sovereign asset reference - a URL or DID-pinned blob pointer
//! shared by every dropdown that lets the owner slot an external asset
//! alongside the procedural-generator variants.
//!
//! # Scope
//!
//! Originally introduced as `SignSource` to back the
//! [`Sign`](crate::pds::GeneratorKind::Sign) image source
//! union; generalised here so [`SovereignTextureConfig::Referenced`] and
//! the future `SovereignAudioConfig::Referenced` can reuse the same wire
//! shape and resolver path. [`SignSource`] is retained as a type alias so
//! existing call sites (and stored room records) keep working without
//! migration.
//!
//! # Variants
//!
//! * [`Url`](SovereignAssetReference::Url) - direct HTTPS GET via the
//!   shared `reqwest` client. CORS is the host's responsibility on web.
//! * [`AtprotoBlob`](SovereignAssetReference::AtprotoBlob) - resolves the
//!   DID's PDS then calls `com.atproto.sync.getBlob?did=…&cid=…`. Pinned,
//!   content-addressed, reproducible.
//! * [`DidPfp`](SovereignAssetReference::DidPfp) - fetches
//!   `app.bsky.actor.getProfile` and follows the avatar URL.
//!   Self-updating: a refresh between sessions picks up a new pfp without
//!   changing the record. Image-only - the audio bridge UI should hide
//!   this variant from its sub-picker since a JPEG isn't an audio source.
//! * [`WorldBanner`](SovereignAssetReference::WorldBanner) - the banner of
//!   the world it is shown in (#1783), drawn from its record, never fetched.
//! * [`Text`](SovereignAssetReference::Text) - words (#2084), drawn on the
//!   machine of whoever looks at them, never fetched.
//! * [`Unknown`](SovereignAssetReference::Unknown) - forward-compat seam.
//!   A record authored by a newer engine version round-trips intact
//!   through older clients.
//!
//! # Wire format
//!
//! The `$type` tags remain `network.symbios.sign.*` for backwards
//! compatibility with already-published records. They are NSID-style
//! tokens, not user-visible; the variant rename is purely a code-level
//! change. [`wire`] has the shapes; words travel as an address there, so a
//! version older than they are keeps them ([`crate::pds::sign_words`]).
//!
//! [`SignSource`]: crate::pds::SignSource
//! [`SovereignTextureConfig::Referenced`]: crate::pds::texture::SovereignTextureConfig

use serde::{Deserialize, Serialize};

use super::sign_words::SignWords;

mod wire;

/// Image- / blob-source open union shared by every "URL or DID" reference
/// in the engine. All variants resolve through the shared
/// [`BlobImageCache`] (for image bytes) or a sibling resolver (for audio
/// bytes), keyed by the same logical identity so a room scattering many
/// references to the same source issues one HTTPS round trip and reuses
/// the resulting handle across every consumer.
///
/// [`BlobImageCache`]: crate::world_builder::image_cache::BlobImageCache
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(
    from = "wire::SovereignAssetReference",
    into = "wire::SovereignAssetReference"
)]
pub enum SovereignAssetReference {
    /// Direct HTTPS URL. Bytes are decoded by the consumer-specific
    /// pipeline (image, audio, …); on WASM the request goes through the
    /// same `reqwest` client as every other HTTP fetch. CORS is the
    /// host's responsibility on web; a server that doesn't serve
    /// `Access-Control-Allow-Origin: *` will fail to load on web.
    Url { url: String },
    /// ATProto blob ref pinned to a specific DID. Resolves the DID's PDS
    /// then calls `com.atproto.sync.getBlob?did=…&cid=…`. Use this when
    /// the asset is hosted on a known PDS as a content-addressed blob -
    /// the CID makes the reference reproducible.
    AtprotoBlob { did: String, cid: String },
    /// "This DID's current profile picture" - fetches `app.bsky.actor.
    /// getProfile` and resolves the avatar URL through the same path
    /// Portal uses today. Self-updating: a refresh between sessions picks
    /// up a new pfp without changing the record.
    ///
    /// Image-only. Audio consumers should treat this as `Unknown`.
    DidPfp { did: String },
    /// "This world's banner" (#1783) - the banner of the world it is shown
    /// in, drawn from that world's record ([`crate::banner`]) rather than
    /// fetched, so an owner's change to it recolours every one at once; a
    /// world with no banner of its own flies undyed linen. Image-only, and
    /// local: it names no host and discloses nothing.
    WorldBanner,
    /// Words on a sign (#2084), drawn here from the record alone. Image-only.
    Text(SignWords),

    /// A kind of source this version does not know. It cannot be written.
    Unknown,
}

impl Default for SovereignAssetReference {
    fn default() -> Self {
        SovereignAssetReference::Url { url: String::new() }
    }
}

impl SovereignAssetReference {
    /// Human-readable variant name for the sub-source picker rendered
    /// when a parent dropdown selects "Referenced".
    pub fn label(&self) -> &'static str {
        match self {
            Self::Url { .. } => "URL",
            Self::AtprotoBlob { .. } => "ATProto Blob (DID + CID)",
            Self::DidPfp { .. } => "DID Profile Picture",
            Self::WorldBanner => "This world's banner",
            Self::Text(_) => "Words",
            Self::Unknown => "Unknown",
        }
    }
}
