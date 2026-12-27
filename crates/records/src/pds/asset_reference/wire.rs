//! How [`super::SovereignAssetReference`] is written and read. The two
//! differ in one place: words ([`super::Text`](super::SovereignAssetReference::Text))
//! are written as an address every version keeps, and are read from that and
//! from the plain form an agent writes. [`crate::pds::sign_words`] says why.
//! A texture drawn here ([`crate::pds::drawn_texture`]) is an address
//! throughout, and has such a plain form too.

use serde::{Deserialize, Serialize};

use crate::pds::sign_words::SignWords;

/// Named as the type it stands for, whose name is in serde's messages.
#[derive(Serialize, Deserialize)]
#[serde(tag = "$type")]
pub enum SovereignAssetReference {
    #[serde(rename = "network.symbios.sign.url")]
    Url { url: String },
    #[serde(rename = "network.symbios.sign.atproto_blob")]
    AtprotoBlob { did: String, cid: String },
    #[serde(rename = "network.symbios.sign.did_pfp")]
    DidPfp { did: String },
    #[serde(rename = "network.symbios.sign.world_banner")]
    WorldBanner,
    /// Read and never written.
    #[serde(rename = "network.symbios.sign.text", skip_serializing)]
    Text(SignWords),
    /// Read and never written: a texture drawn here, in the plain form
    /// ([`crate::pds::drawn_texture`]).
    #[serde(rename = "network.symbios.sign.texture", skip_serializing)]
    Texture(serde_json::Map<String, serde_json::Value>),

    #[serde(other, skip_serializing)]
    Unknown,
}

impl From<super::SovereignAssetReference> for SovereignAssetReference {
    fn from(source: super::SovereignAssetReference) -> Self {
        use super::SovereignAssetReference as Ours;
        match source {
            Ours::Url { url } => Self::Url { url },
            Ours::AtprotoBlob { did, cid } => Self::AtprotoBlob { did, cid },
            Ours::DidPfp { did } => Self::DidPfp { did },
            Ours::WorldBanner => Self::WorldBanner,
            Ours::Text(words) => Self::Url {
                url: words.to_address(),
            },
            Ours::Unknown => Self::Unknown,
        }
    }
}

impl From<SovereignAssetReference> for super::SovereignAssetReference {
    fn from(wire: SovereignAssetReference) -> Self {
        use SovereignAssetReference as Wire;
        match wire {
            Wire::Url { url } => match SignWords::from_address(&url) {
                Some(words) => Self::Text(words),
                None => Self::Url { url },
            },
            Wire::AtprotoBlob { did, cid } => Self::AtprotoBlob { did, cid },
            Wire::DidPfp { did } => Self::DidPfp { did },
            Wire::WorldBanner => Self::WorldBanner,
            Wire::Text(words) => Self::Text(words),
            Wire::Texture(plain) => Self::Url {
                url: crate::pds::drawn_texture::address_of(&plain),
            },
            Wire::Unknown => Self::Unknown,
        }
    }
}
