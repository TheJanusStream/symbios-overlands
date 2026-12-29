//! A world's live update that is too heavy for the wire as it is goes packed
//! (#2144).
//!
//! The record inside the message is what is packed, not the message: it stays
//! so in a guest's hands until it is known that who sent it owns the world
//! (`inbound::record_updates`), and of several in one frame only the last is
//! ever unpacked. A stranger's few bytes never become megabytes.
//!
//! Only past [`crate::basis::bounds::MAX_RELIABLE_PAYLOAD_BYTES`], where the
//! update used to be refused: a client from before this reads everything it
//! ever read, and drops the rest with a line in its log.
//! [`crate::protocol::PACKED_WORLDS_SINCE`] says who reads it.

use std::borrow::Cow;

use crate::basis::bounds::MAX_LIVE_WORLD_BYTES;

/// What a packed record begins with. JSON is text, and no text does.
const MARK: u8 = 0xFF;

/// How hard it is packed. A world of 900 KB, in some three milliseconds, to a
/// fifth: sixty seeded worlds and the agents' seven went from 4.3 to 10 times
/// smaller. The usual 6 takes four times as long and wins a tenth.
const LEVEL: u8 = 2;

/// `json` packed.
pub(super) fn pack(json: &[u8]) -> Vec<u8> {
    let mut packed = vec![MARK];
    packed.extend(miniz_oxide::deflate::compress_to_vec(json, LEVEL));
    packed
}

/// The JSON out of what came: `bytes` as they are, or unpacked. `None` for
/// what is damaged, or larger than a world may be.
pub(crate) fn unpack(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    let Some((&MARK, packed)) = bytes.split_first() else {
        return Some(Cow::Borrowed(bytes));
    };
    match miniz_oxide::inflate::decompress_to_vec_with_limit(packed, MAX_LIVE_WORLD_BYTES) {
        Ok(json) => Some(Cow::Owned(json)),
        Err(e) => {
            bevy::log::warn!("Packed world of {} bytes dropped: {e}", bytes.len());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is packed comes back as it was, and what is not is left alone.
    #[test]
    fn what_is_packed_comes_back_as_it_was() {
        let world = crate::worlds::build_room_for_did("did:plc:packed");
        let json = serde_json::to_vec(&world).expect("a world serialises");
        let packed = pack(&json);
        // The heaviest a world may be fits so.
        assert!(
            packed.len() * 4 < json.len(),
            "{} of {} bytes",
            packed.len(),
            json.len()
        );
        assert_eq!(unpack(&packed).as_deref(), Some(&json[..]));
        assert!(matches!(unpack(&json), Some(Cow::Borrowed(same)) if same == json));
        assert!(matches!(unpack(&[]), Some(Cow::Borrowed([]))));
    }

    /// What is cut short is dropped, and what unpacks into more than a world
    /// may be: all of one byte, that is a few thousand.
    #[test]
    fn what_is_damaged_or_too_large_is_dropped() {
        let most = pack(&vec![b' '; MAX_LIVE_WORLD_BYTES]);
        assert!(unpack(&most).is_some_and(|json| json.len() == MAX_LIVE_WORLD_BYTES));
        assert_eq!(unpack(&most[..most.len() / 2]), None);
        let more = pack(&vec![b' '; MAX_LIVE_WORLD_BYTES + 1]);
        assert!(more.len() < 20_000, "{}", more.len());
        assert_eq!(unpack(&more), None);
    }
}
