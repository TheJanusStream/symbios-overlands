//! How much of somebody's records is read, kept and sent.

/// Maximum number of generators the inventory stash retains. Mirrored
/// in `pds::inventory::InventoryRecord::sanitize` so a hostile PDS
/// blob cannot force the client into a multi-megabyte allocation at
/// login, and consulted by the item-offer accept path so a peer
/// cannot gift you over the cap.
///
/// **500 since #1292; it was 50, chosen before #696 made the stash one
/// record PER ITEM.** Under the pre-#696 monolith the whole stash was a
/// single record against a 100 KiB soft budget, and 50 was a reasonable
/// guess at what fit. That constraint no longer exists: each item is its
/// own record with its own budget, and the publish path chunks by both
/// write count and request bytes (`xrpc::chunk_writes`), so nothing on
/// the wire cares how many items there are.
///
/// What DOES bound it, measured across all 392 catalogue entries
/// (median item 7.2 KiB, p90 23.8 KiB):
///
/// * **The fetch walk.** `listRecords` returns 100 per page, so the
///   ceiling is [`MAX_INVENTORY_LIST_PAGES`] × 100 and a stash past it
///   would load SILENTLY TRUNCATED. The two `const` assertions at the
///   foot of this file keep that impossible.
/// * **The Inventory panel's dirty check**, which was the real
///   ceiling and is not a wire limit at all. It built a whole-stash
///   `serde_json::Value` every frame the panel was open: 3.0 ms at 50
///   items, 17.5 ms at 200 - past the entire 60 fps budget - and 33.9 ms
///   at 500. #1292 caches it on the resource's change tick, so an idle
///   panel now pays nothing and only an edit re-serializes.
///
/// What is left at 500 is ~3.3 ms/frame of unvirtualized row layout
/// (6.6 µs per row, measured), which the search field added in #1275
/// f134 usually cuts to a handful of rows. Virtualizing the list is the
/// next lever if the cap ever rises again.
pub const MAX_INVENTORY_ITEMS: usize = 500;

/// Hard DoS bound `InventoryRecord::sanitize` truncates at - NOT the
/// gameplay cap above (#841). Sanitize used to truncate straight to
/// [`MAX_INVENTORY_ITEMS`] in lexicographic key order, silently
/// deleting items the user had watched get saved (the alphabet chose
/// which). An over-cap legacy stash now survives the load - the
/// Inventory window shows it red and blocks publishing until it's
/// pruned - while a hostile PDS still can't force an unbounded
/// allocation. Matches the [`MAX_INVENTORY_LIST_PAGES`] fetch ceiling
/// (6 pages × 100 records), so nothing the fetch can return is ever
/// truncated.
pub const MAX_INVENTORY_SANITIZE_ITEMS: usize = 600;

/// Maximum `com.atproto.repo.listRecords` pages (100 records each) the
/// inventory-item fetch walks before stopping (#696, raised for #1292).
///
/// Six pages cover the [`MAX_INVENTORY_ITEMS`] cap with one page of
/// headroom - enough that an over-cap stash LOADS INTACT and can be
/// pruned (#841's rule: never silently delete what the owner watched
/// get saved) - while a hostile PDS handing out endless cursors cannot
/// keep the client paging forever.
///
/// **Page count is no longer the memory bound.** It used to be: each
/// page is capped at `xrpc::MAX_FETCH_BODY_BYTES` (16 MiB) on its own,
/// so raising 2 → 6 would have tripled what a malicious PDS could make
/// the client hold, from 32 MiB to 96 MiB - and on wasm the heap never
/// shrinks, so that is permanent for the session. The walk carries one
/// [`MAX_INVENTORY_FETCH_BYTES`] budget across all of its pages
/// instead: half of what six pages could spend.
pub const MAX_INVENTORY_LIST_PAGES: usize = 6;

/// Total decoded bytes the inventory fetch walk may consume across ALL
/// its pages (#1292).
///
/// One budget for the whole walk, so [`MAX_INVENTORY_LIST_PAGES`] can
/// grow with the item cap without the hostile-input ceiling growing
/// with it.
///
/// 48 MiB (#2039), three pages' worth: raised from 24 for the redrawn
/// theme sets (#972), whose pieces weigh up to 98 KiB each. A full stash
/// at the catalogue's p90 took 31 MiB with fifteen sets redrawn and
/// tends to 42 with all of them; the canary in `pds::inventory` watches
/// it. The answer it bounds comes from the owner's own data server, for
/// nobody else's stash is ever fetched.
pub const MAX_INVENTORY_FETCH_BYTES: usize = 48 * 1024 * 1024;

/// Maximum characters in an inventory item's display name. Items whose
/// fetched name exceeds this are cut to it by `InventoryRecord::sanitize`
/// (deterministically, before the count cap) so a hostile PDS cannot
/// smuggle megabyte strings through the stash's item names. Cut, not dropped
/// (#1205): the rename dialog enforces the same bound, and an item the
/// owner watched save must not vanish at the next login.
pub const MAX_INVENTORY_NAME_CHARS: usize = 256;

/// Maximum `com.atproto.repo.listRecords` pages (100 records each) the
/// room child-generator walk reads (#697). Four pages cover the
/// `sanitize::limits::MAX_GENERATORS = 256` room cap with headroom,
/// while a hostile PDS handing out endless cursors cannot keep the
/// client paging forever.
pub const MAX_ROOM_GENERATOR_PAGES: usize = 4;

/// Maximum `listRecords` pages (100 records each) the room's copy-part
/// walk reads (#1645). A room at its copy cap keeps at most one part per
/// [`crate::pds::room::parts::PART_MIN`] copies and one more per set kept
/// in parts - about 630 - and sixteen pages hold that twice over, for
/// the orphans a torn publish can leave beside them.
pub const MAX_ROOM_COPY_PAGES: usize = 16;

/// Absolute ceiling on what a single reliable payload puts on the wire. Past
/// this the broadcast is refused (logged + counted) rather than chunked, but
/// for a world's update, which is packed first ([`MAX_LIVE_WORLD_BYTES`]) -
/// mirrors [`crate::pds::record_size::HARD_RECORD_CEILING_BYTES`] (a record
/// this large cannot be published anyway) and stays under the multiuser
/// crate's private 1 MiB bincode limit that would otherwise reject the
/// reassembled message on decode.
pub const MAX_RELIABLE_PAYLOAD_BYTES: usize = 900 * 1024;

/// The most a world's live update may weigh before it is packed (#2144).
/// Past [`MAX_RELIABLE_PAYLOAD_BYTES`] it is sent packed, and a world packs to
/// a quarter or less, so this is what bounds it: what a visitor's client must
/// hold and read at every change. A new world weighs 700 to 880 KiB, and two
/// pieces of the Catalogue on it used to end its live updates.
pub const MAX_LIVE_WORLD_BYTES: usize = 3 * 1024 * 1024;

// ---------------------------------------------------------------------------
// Invariants: what the docs above promise, held at compile time. See
// `crate::config`, which keeps the game's own the same way.
// ---------------------------------------------------------------------------

// `MAX_INVENTORY_SANITIZE_ITEMS` is documented as the DoS bound *above* the
// gameplay cap (#841). Inverting them restores exactly the bug that issue
// fixed: sanitise silently deleting items the user watched get saved.
const _: () = assert!(MAX_INVENTORY_SANITIZE_ITEMS >= MAX_INVENTORY_ITEMS);

// "Matches the MAX_INVENTORY_LIST_PAGES fetch ceiling (6 pages x 100
// records), so nothing the fetch can return is ever truncated."
const _: () = assert!(MAX_INVENTORY_LIST_PAGES * 100 <= MAX_INVENTORY_SANITIZE_ITEMS);

// The fetch must be able to READ BACK a full stash (#1292). Without this a
// raise to MAX_INVENTORY_ITEMS alone would let the owner save items that the
// next login silently drops on the floor - the walk stops after
// MAX_INVENTORY_LIST_PAGES with no signal that a cursor remained.
const _: () = assert!(MAX_INVENTORY_LIST_PAGES * 100 >= MAX_INVENTORY_ITEMS);

// "Page count is no longer the memory bound" (#1292). Per-page caps MULTIPLY:
// each page may spend MAX_FETCH_BODY_BYTES, so the two-page walk this replaced
// allowed 32 MiB and six pages would allow 96 MiB - and on wasm the heap never
// shrinks, so a login-time spike is resident for the session. The walk's own
// budget must stay within what three pages could spend (#2039)…
const _: () = assert!(MAX_INVENTORY_FETCH_BYTES <= 3 * crate::pds::xrpc::MAX_FETCH_BODY_BYTES);
// …and it must be the binding limit, or the assertion above is satisfied by a
// number that never applies because the per-page caps bind first.
const _: () = assert!(
    MAX_INVENTORY_FETCH_BYTES < MAX_INVENTORY_LIST_PAGES * crate::pds::xrpc::MAX_FETCH_BODY_BYTES
);

// "Four pages cover the sanitize::limits::MAX_GENERATORS = 256 room cap with
// headroom" - a claim about a number in another file, which has been raised
// once already.
const _: () =
    assert!(MAX_ROOM_GENERATOR_PAGES * 100 >= crate::pds::sanitize::limits::MAX_GENERATORS);

// "Sixteen pages hold that twice over" - the parts a room at its copy cap
// keeps, counted from limits in two other files.
const _: () = {
    use crate::pds::room::parts::{INLINE_COPIES, PART_MIN};
    use crate::pds::sanitize::limits::MAX_ROOM_INSTANCE_COPIES;
    let most_parts =
        MAX_ROOM_INSTANCE_COPIES / PART_MIN + MAX_ROOM_INSTANCE_COPIES / (INLINE_COPIES + 1);
    assert!(MAX_ROOM_COPY_PAGES * 100 >= 2 * most_parts);
};
