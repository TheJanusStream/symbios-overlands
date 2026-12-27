//! What the program ships - its seeded worlds, its seeded bodies and its
//! catalogue - against what a record may hold: every one fits the budgets, and
//! is written and read back as itself. The rules are `pds`'s; these stand
//! above it because they ask everything that is made of records.

use crate::basis::bounds::{MAX_INVENTORY_FETCH_BYTES, MAX_INVENTORY_ITEMS};
use crate::pds::inventory::item_rkey;
use crate::pds::record_size::*;
use crate::pds::xrpc::RepoWrite;
use crate::pds::*;

/// Diagnostic breakdown of where a seeded default room record's bytes
/// live - top-level sections plus per-generator weights. Run with
/// `cargo test record_size -- --nocapture` when planning size work
/// (Stage 1+ of the single-record-boundary plan). Asserts nothing
/// beyond serializability so it never goes stale.
#[test]
fn default_room_record_section_breakdown() {
    let room = crate::seeded_defaults::build_room_for_did("did:plc:sizebudgetcanary");
    let value = serde_json::to_value(&room).unwrap();
    let obj = value.as_object().unwrap();
    eprintln!(
        "default room total: {}",
        human_bytes(serde_json::to_vec(&room).unwrap().len())
    );
    // Since #697 the room publishes as manifest + children; this is the
    // largest single record a save would actually write.
    if let Some(max) = crate::pds::room::max_publish_record_bytes(&room) {
        eprintln!(
            "  largest published record (manifest/child): {}",
            human_bytes(max)
        );
    }
    for (key, section) in obj {
        let bytes = serde_json::to_vec(section).unwrap().len();
        eprintln!("  {key}: {}", human_bytes(bytes));
        if key == "generators"
            && let Some(map) = section.as_object()
        {
            for (name, generator) in map {
                let g = serde_json::to_vec(generator).unwrap().len();
                eprintln!("    {name}: {}", human_bytes(g));
            }
        }
        if key == "environment"
            && let Some(audio) = section.get("ambient_audio")
        {
            let a = serde_json::to_vec(audio).unwrap().len();
            eprintln!("    ambient_audio: {}", human_bytes(a));
        }
    }
}

/// Print the paths where two JSON trees differ - failure diagnostics
/// for the round-trip test below, where a bare `assert_eq!` would dump
/// two multi-kilobyte documents.
fn assert_json_eq(label: &str, actual: &serde_json::Value, expected: &serde_json::Value) {
    fn diff(path: &str, a: &serde_json::Value, b: &serde_json::Value) {
        use serde_json::Value;
        match (a, b) {
            (Value::Object(x), Value::Object(y)) => {
                for k in x.keys().chain(y.keys()) {
                    let (xa, yb) = (x.get(k), y.get(k));
                    if xa != yb {
                        match (xa, yb) {
                            (Some(va), Some(vb)) => diff(&format!("{path}.{k}"), va, vb),
                            _ => eprintln!("DIFF {path}.{k}: {xa:?} vs {yb:?}"),
                        }
                    }
                }
            }
            (Value::Array(x), Value::Array(y)) => {
                for (i, (va, vb)) in x.iter().zip(y).enumerate() {
                    if va != vb {
                        diff(&format!("{path}[{i}]"), va, vb);
                    }
                }
                if x.len() != y.len() {
                    eprintln!("DIFF {path}: len {} vs {}", x.len(), y.len());
                }
            }
            _ => eprintln!("DIFF {path}: {a} vs {b}"),
        }
    }
    if actual != expected {
        diff(label, actual, expected);
        panic!("{label}: JSON trees differ (see DIFF lines above)");
    }
}

/// Round-trip exactness of the default-eliding wire format (#695): for a
/// spread of seeds, serialize → deserialize → serialize again must be
/// byte-identical. A mismatch means some struct's skip predicate compares
/// against a different default than its deserializer fills in - exactly
/// the bug class elision can introduce (it caught the
/// `procedural_texture` legacy-default divergence during development).
///
/// The sanitize leg asserts *fixpoint* stability rather than strict
/// neutrality: `sanitize()` re-normalizes fixed-point quaternions, so a
/// first pass may nudge a rotation's last digit (pre-existing
/// quantization behaviour, unrelated to elision) - but sanitizing the
/// already-sanitized wire form must change nothing, or every fetch →
/// republish cycle would keep drifting the record.
#[test]
fn eliding_serialization_round_trips_seeded_records() {
    for seed in [0u64, 1, 42, 0xDEAD_BEEF, u64::MAX] {
        let did = format!("did:plc:roundtrip{seed}");
        let room = crate::seeded_defaults::build_room(seed, &did);
        let wire = serde_json::to_value(&room).unwrap();
        let mut decoded: crate::pds::RoomRecord = serde_json::from_value(wire.clone()).unwrap();
        assert_json_eq(
            &format!("room[seed {seed}] reserialized"),
            &serde_json::to_value(&decoded).unwrap(),
            &wire,
        );
        decoded.sanitize();
        let once = serde_json::to_value(&decoded).unwrap();
        let mut again: crate::pds::RoomRecord = serde_json::from_value(once.clone()).unwrap();
        again.sanitize();
        assert_json_eq(
            &format!("room[seed {seed}] sanitize fixpoint"),
            &serde_json::to_value(&again).unwrap(),
            &once,
        );

        let avatar = crate::vehicles::avatar_for_seed(seed);
        let wire = serde_json::to_value(&avatar).unwrap();
        let mut decoded: crate::pds::AvatarRecord = serde_json::from_value(wire.clone()).unwrap();
        assert_json_eq(
            &format!("avatar[seed {seed}] reserialized"),
            &serde_json::to_value(&decoded).unwrap(),
            &wire,
        );
        decoded.sanitize();
        let once = serde_json::to_value(&decoded).unwrap();
        let mut again: crate::pds::AvatarRecord = serde_json::from_value(once.clone()).unwrap();
        again.sanitize();
        assert_json_eq(
            &format!("avatar[seed {seed}] sanitize fixpoint"),
            &serde_json::to_value(&again).unwrap(),
            &once,
        );
    }
}

/// Canary: the largest record a seeded default would **publish** must sit
/// under the soft budget. If a seeded-defaults change trips this, the
/// budget is being spent before the owner has authored anything - revisit
/// either the default build or the budget before shipping.
///
/// # It measures the biggest RECORD, not the assembled room
///
/// This is the correction that makes the canary mean what it says. Since
/// #697 a room publishes as a slim **manifest** plus one
/// content-addressed **child record per generator**, so the assembled
/// `RoomRecord` is an in-memory model that is never written anywhere as a
/// single record. Measuring its serialized length was measuring a
/// quantity the PDS never sees, and it drifted further from the truth
/// with every generator a theme added.
///
/// The difference is not marginal. Under the old reading fifteen of the
/// twenty-four themes appeared to be over a 100 KiB budget, with
/// GothicHorror at 348.6 KiB - and that drove a decision to raise the
/// budget to 200 KiB (#1024). Measured per record, GothicHorror's largest
/// is **53.9 KiB** and *every* theme is inside 100 KiB, the worst being
/// Pirate's harbour battery at 90.8 KiB. Nothing was ever over; the
/// yardstick was wrong.
///
/// Same correction for the inventory, which has published one record per
/// item since #696. The avatar is genuinely a single record at
/// `avatar/self`, so its own size is the right figure there.
///
/// The assembled total is still printed, because it is what a visitor
/// downloads and holds - but it is a *fetch* cost, not a record size, and
/// this budget is about what a publish may write.
#[test]
fn seeded_default_records_fit_the_soft_budget() {
    let did = "did:plc:sizebudgetcanary";
    let room = crate::seeded_defaults::build_room_for_did(did);
    let avatar = crate::vehicles::avatar_for_did(did);
    let inventory = crate::pds::InventoryRecord::default();

    // Context, not an assertion: the in-memory model's size.
    eprintln!(
        "seeded default room, assembled in memory: {}",
        human_bytes(serialized_record_bytes(&room).unwrap())
    );

    let biggest = [
        (
            "room",
            crate::pds::room::max_publish_record_bytes(&room).expect("a room serialises"),
        ),
        (
            "avatar",
            serialized_record_bytes(&avatar).expect("an avatar serialises"),
        ),
        (
            "inventory",
            // An empty default inventory writes no item records at all;
            // the floor keeps the label in the report either way.
            crate::pds::inventory::max_item_bytes(&inventory).unwrap_or(0),
        ),
    ];
    for (label, bytes) in biggest {
        eprintln!(
            "seeded default {label}: largest published record {}",
            human_bytes(bytes)
        );
        assert_eq!(
            classify(bytes),
            SizeClass::WithinBudget,
            "the largest record a seeded default {label} would publish is \
             {} - over the {} soft budget",
            human_bytes(bytes),
            human_bytes(SOFT_RECORD_BUDGET_BYTES),
        );
    }
}

/// No theme's largest published record breaches the budget - checked
/// across ALL of them, not one lottery DID.
///
/// The canary above measures a single hardcoded DID, so which theme it
/// lands on is a draw, and it had been passing on a small one for as long
/// as it existed. That is how a whole class of size regressions stayed
/// invisible: a theme could double and the test would only notice if the
/// dice happened to pick it. Iterating the roster costs a couple of
/// seconds and turns the canary into a statement about the content rather
/// than about the seed.
#[test]
fn no_theme_publishes_a_record_over_the_budget() {
    use crate::seeded::{SceneCharacter, ThemeArchetype, fnv1a_64};
    let mut worst = (0usize, String::new());
    for theme in ThemeArchetype::ALL {
        // First DID that lands on this theme. Every theme comes up, the
        // rarest about two thirds as often as an even pick (#1772), so a
        // few thousand probes always finds one.
        let did = (0..40_000u64)
            .map(|i| format!("did:plc:probe{i}"))
            .find(|d| SceneCharacter::for_seed(fnv1a_64(d)).theme == theme)
            .unwrap_or_else(|| panic!("{theme:?} unreachable by any probe DID"));
        let room = crate::seeded_defaults::build_room_for_did(&did);
        let bytes = crate::pds::room::max_publish_record_bytes(&room).expect("a room serialises");
        if bytes > worst.0 {
            worst = (bytes, format!("{theme:?}"));
        }
        assert_eq!(
            classify(bytes),
            SizeClass::WithinBudget,
            "{theme:?}'s largest published record is {} - over the {} soft \
             budget. The heaviest single catalogue entry that theme places \
             is the thing to look at.",
            human_bytes(bytes),
            human_bytes(SOFT_RECORD_BUDGET_BYTES),
        );
    }
    eprintln!("worst theme: {} at {}", worst.1, human_bytes(worst.0));
}

/// #1792: no world of a fleet publishes a record over the budget - its
/// manifest, its terrain, every member at the finish and ruin its world
/// draws. One DID a theme (above) cannot see a building that runs heavy
/// in some worlds only: seven in 443 published a vertical farm's at 107
/// to 112 KB, and those seven are of the fleet. Every entry is held to
/// the budget at every finish as well (`seeded_defaults::room::build`'s
/// `every_entry_a_world_places_publishes_within_the_budget`).
#[test]
fn no_world_of_a_fleet_publishes_a_record_over_the_budget() {
    const OVER_ONCE: [&str; 7] = [
        "did:plc:critic146",
        "did:plc:critic110",
        "did:plc:critic221",
        "did:plc:critic471",
        "did:plc:critic158",
        "did:plc:critic263",
        "did:plc:critic541",
    ];
    let mut worst = (0usize, String::new());
    let fleet = (0..200).map(|i| format!("did:plc:fleet{i}"));
    for did in fleet.chain(OVER_ONCE.map(String::from)) {
        let room = crate::seeded_defaults::build_room_for_did(&did);
        let bytes = crate::pds::room::max_publish_record_bytes(&room).expect("a room serialises");
        if bytes > worst.0 {
            worst = (bytes, did.clone());
        }
        assert_eq!(
            classify(bytes),
            SizeClass::WithinBudget,
            "{did}'s largest published record is {} - over the {} soft budget",
            human_bytes(bytes),
            human_bytes(SOFT_RECORD_BUDGET_BYTES),
        );
    }
    eprintln!("worst world: {} at {}", worst.1, human_bytes(worst.0));
}

/// A full stash fits the budget the fetch walk is allowed to spend
/// (#1292).
///
/// The canary behind the raise from 50 to 500. `MAX_INVENTORY_ITEMS`
/// stopped being a wire limit when #696 made the stash one record per
/// item, but two things still scale with it, and this pins the one that
/// can silently lose data: a stash the walk cannot afford to read is a
/// stash that comes back SHORT at the next login, with the missing
/// items looking to the owner exactly like items they never saved.
///
/// Sized from the shipped catalogue rather than a guess - every entry
/// built and measured, so a future entry heavy enough to move the
/// distribution fails here instead of in somebody's stash.
#[test]
fn a_full_stash_fits_the_fetch_budget() {
    let mut sizes: Vec<usize> = crate::catalogue::ENTRIES
        .iter()
        .map(|e| {
            let g = e.build("did:plc:canary");
            serde_json::to_vec(&InventoryItemRecord::new(e.name(), &g, None))
                .map(|v| v.len())
                .unwrap_or(0)
        })
        .collect();
    sizes.sort_unstable();
    let median = sizes[sizes.len() / 2];
    let p90 = sizes[sizes.len() * 9 / 10];

    // The walk can carry a full cap of p90-heavy items. Not the MAX
    // item: the heaviest entry is several times the p90 and a stash of
    // 500 of those is not a case the budget is meant to serve - the
    // per-item record budget is what speaks to that, and
    // `every_catalogue_entry_fits_one_apply_writes_batch` is what keeps
    // the heaviest one savable at all.
    let heavy = MAX_INVENTORY_ITEMS * p90;
    assert!(
        heavy <= MAX_INVENTORY_FETCH_BYTES,
        "a full stash of p90 items is {heavy} B, past the {MAX_INVENTORY_FETCH_BYTES} B \
         the fetch walk may spend - it would load truncated"
    );
    // And the ordinary case has room to spare.
    assert!(MAX_INVENTORY_ITEMS * median * 4 <= MAX_INVENTORY_FETCH_BYTES);
}

/// Every catalogue entry, copied into a stash, still saves (#1293).
///
/// The canary behind the Vertical Farm fix. One entry serialized to
/// 130,207 B as an `InventoryItemRecord` - 7,327 B past the
/// `MAX_APPLY_WRITES_BYTES` a record may occupy in one `applyWrites`
/// request - and because a record cannot be split across requests and
/// `publish_inventory_record` hands the whole diff to `chunk_writes` in
/// one go, copying that one item out of the Catalogue stopped the owner's
/// **entire inventory** from saving: every later rename, delete and
/// accepted gift failed too.
///
/// So this is not a budget on the catalogue, it is a wire limit on a
/// record, and a second entry must not be able to do it again. The
/// per-record `preflight` cannot stand in for it: that ceiling is 900 KiB
/// and this limit is 120 KiB, which is exactly the "measured per record vs
/// per request" split #1115 recorded.
///
/// The failure names the slug and the size, because the refusal that
/// shipped named a size and not an item, and that is the whole reason
/// nobody could act on it.
#[test]
fn every_catalogue_entry_fits_one_apply_writes_batch() {
    let cap = crate::pds::xrpc::MAX_APPLY_WRITES_BYTES;
    let mut over: Vec<(&str, usize)> = Vec::new();
    let mut largest = ("", 0usize);
    for entry in crate::catalogue::ENTRIES {
        let g = entry.build("did:plc:canary");
        let item = InventoryItemRecord::new(entry.name(), &g, None);
        // The write, not the record: what the limit measures is the
        // record's bytes plus the `$type`/`collection`/`rkey` the write
        // wraps it in, which is what `chunk_writes` weighs.
        let write = RepoWrite::Create {
            collection: INVENTORY_ITEM_COLLECTION.into(),
            rkey: item_rkey(entry.name()),
            value: serde_json::to_value(&item).expect("catalogue entries serialize"),
        };
        let bytes = write.wire_bytes();
        if bytes > cap {
            over.push((entry.slug(), bytes));
        }
        if bytes > largest.1 {
            largest = (entry.slug(), bytes);
        }
    }
    assert!(
        over.is_empty(),
        "these catalogue entries cannot be saved to a stash at all - each is one \
         `applyWrites` write larger than the {cap} B the PDS accepts in one request, \
         so copying one out of the Catalogue breaks EVERY later inventory save: {over:?}"
    );
    // The catalogue is walked, not merely iterated over an empty list: a
    // guard that measures nothing passes forever (#1293).
    assert!(
        largest.1 > cap / 4,
        "the heaviest entry measured is {largest:?} - suspect the walk before believing \
         the catalogue got light"
    );
}

/// An absolute placement without a seed writes the bytes it wrote before the field existed (#1505), for every one of
/// twelve seeded rooms, against what the placement type as it was before writes for the same values. A seeded
/// settlement's grammar buildings carry their members' seeds (#1514): their bytes are the old ones with the key after
/// them.
#[test]
fn a_seeded_rooms_placements_keep_the_bytes_they_had() {
    let (mut unseeded, mut seeded) = (0, 0);
    for seed in 1..=12u64 {
        let room = crate::seeded_defaults::build_room(seed, "did:plc:corpus");
        for placement in &room.placements {
            let Some(before) = crate::pds::generator::before_1505::as_before(placement) else {
                continue;
            };
            let old = serde_json::to_string(&before).expect("serialises");
            let expected = match placement.shape_seed() {
                None => {
                    unseeded += 1;
                    old
                }
                Some(own) => {
                    seeded += 1;
                    let fields = old.strip_suffix('}').expect("an object");
                    format!(r#"{fields},"seed":"{own}"}}"#)
                }
            };
            assert_eq!(
                serde_json::to_string(placement).expect("serialises"),
                expected,
                "seed {seed}: a placement's bytes moved"
            );
        }
    }
    assert!(
        unseeded > 12 && seeded > 0,
        "the corpus holds absolute placements, seeded and not: {unseeded} and {seeded}"
    );
}

/// A seeded room is saved as a manifest and its generators, and reads back as itself (#697).
#[test]
fn split_publish_reassembles_to_the_same_record() {
    for seed in [0u64, 1, 42, 0xDEAD_BEEF] {
        let record = crate::seeded_defaults::build_room(seed, "did:plc:split");
        assert_eq!(
            serde_json::to_value(crate::pds::room::read_back(&record)).unwrap(),
            serde_json::to_value(&record).unwrap(),
            "seed {seed}: split round-trip diverged"
        );
    }
}

/// A seeded world, as an owner's fresh one is.
pub(crate) fn seeded_world(seed: u64) -> RoomRecord {
    let mut world = crate::seeded_defaults::build_room(seed, "did:plc:worlds");
    world.sanitize();
    world
}
