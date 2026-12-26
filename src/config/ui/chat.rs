/// How long a chat message may be, in CHARACTERS - the limit the
/// user is held to, and the one the counter and the field's own
/// `char_limit` are derived from.
///
/// **Counted in characters because a byte cap is a script tax
/// (#1264 f362).** The cap used to be 512 bytes, applied to a
/// UTF-8 string: 512 Latin characters, about 256 of Greek,
/// Cyrillic, Hebrew or Arabic, about 170 CJK and about 128 emoji.
/// A Japanese writer got a third of the message length everyone
/// else got, with no counter, no `char_limit` and no warning -
/// they learned about it by watching their own sentence get
/// amputated in their own HUD, on both sides silently.
pub const MAX_MESSAGE_CHARS: usize = 512;

/// Hard ceiling on a chat payload's SIZE IN BYTES, enforced on
/// receipt against whatever a peer actually sent.
///
/// This is the DoS backstop and it belongs on the wire, not on
/// the typist: without it a hand-crafted packet could ship an 800
/// KiB string of junk (well under the 1 MiB multiuser packet
/// limit) that every guest's egui would re-wrap on every frame.
///
/// Four bytes per permitted character, which is the most UTF-8
/// can spend on one, so a message the sender was allowed to write
/// can never be clipped by this on arrival -
/// `the_wire_ceiling_cannot_truncate_a_permitted_message` holds
/// that. The peer-side cost this bounds went up 4x with it and is
/// still far below what the rolling history cap allows.
pub const MAX_MESSAGE_BYTES: usize = 4 * MAX_MESSAGE_CHARS;
/// Maximum chat entries retained in the rolling HUD log. A noisy (or
/// malicious) peer could otherwise spam the channel until egui's
/// scroll area holds megabytes of strings, re-wrapping every frame.
pub const MAX_HISTORY_ENTRIES: usize = 500;

/// How many messages one peer may send back-to-back before the
/// per-sender token bucket starts dropping them (#1222 f296).
///
/// Flood is the cheapest attack in any chat product, and the
/// rolling cap above is what makes it destructive: 500 messages
/// evict the room's entire prior conversation, permanently, before
/// the victim can reach a mute control two windows away. A burst of
/// eight covers every legitimate pattern - a pasted multi-line
/// thought sent as several lines, two people answering at once -
/// and costs a flooder their whole advantage.
pub const BURST_MESSAGES: f64 = 8.0;
/// Sustained rate (messages per second) the bucket refills at. One
/// a second is faster than anybody types and two orders of
/// magnitude below what a script can send.
pub const MESSAGES_PER_SEC: f64 = 1.0;
/// Minimum seconds between two "this peer is being throttled" log
/// lines for the same sender. The point of the limiter is to stop
/// N events becoming N records; a per-message log entry would move
/// the flood into the session log instead of stopping it.
pub const THROTTLE_REPORT_INTERVAL_SECS: f64 = 10.0;
// Author + mutual colours moved to the semantic theme (#856):
// author tag = `status.info`, mutual star = `accent` (the old
// warm gold sat in the warn-amber family - a friend must not
// read as a caution). The `★` glyph still carries the mutual cue
// for colour-blind viewers / greyscale captures.
