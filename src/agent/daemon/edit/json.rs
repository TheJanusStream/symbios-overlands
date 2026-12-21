//! `agent room get` and `agent room set` (#1422): the world's record as the
//! JSON the World Editor's Raw JSON tab shows, read and written a part at a
//! time.
//!
//! The JSON is the record's wire form, exactly: every decimal a whole number
//! of ten-thousandths, rotations quaternions scaled the same way, 64-bit
//! seeds quoted strings - so a value with a decimal point in it is refused,
//! as the Raw JSON tab refuses one. A part is named by a JSON pointer (RFC
//! 6901): `/environment/fog_visibility`, `/placements/3`, `/generators/oak`,
//! or nothing at all for the whole record. Setting a part rebuilds the
//! record from its JSON and writes it as every other edit is written - see
//! [`super`] - and the answer shows what the world kept, which the
//! sanitiser may have pulled back into range. An append (`/placements/-`)
//! answers where it landed: `pointer` is the new item's own
//! (`/placements/150`), and `appended` is `true`, a member no other set's
//! answer has (#1470).
//!
//! Reading works in any world; the record of someone else's is their words
//! and says whose (`named_by`). Writing works in the agent's own.
//!
//! A set that changes a generator also checks it for faces drawn twice in
//! one place - two of its primitives, or of the terminals its shape
//! grammars derive (#1503), sharing a plane and a facing direction where it
//! can be seen - and names each pair by pointer (`z_fighting`), a terminal
//! also by which of its node's terminals it is: they flicker as anyone
//! moves, which a still picture barely shows (#1436, [`super::zfight`]).
//! So does a set that gives an absolute placement a grammar seed, or a new
//! one (#1505): its generator is checked as that seed draws it, each pair
//! the generator does not draw itself is named, and each also names the
//! placement (`placement`). The check stops after a
//! few seconds, well before the agent stops waiting for the answer, and
//! lists each generator it did not finish (`z_fighting_unchecked`).
//!
//! On the way it derives each Shape node of what it checks, and the answer
//! says what each drew (`grammars`, #1507): how many terminals, or why
//! nothing - the grammar forge's message, a line that does not parse or a
//! derivation that failed - since an empty `z_fighting` can also mean a
//! grammar drew nothing at all.
//!
//! Every set reads the record as it leaves it for placements naming a
//! generator it does not hold, which draw nothing and which a save keeps,
//! and names each such generator with the placements naming it
//! (`missing_generators`, #1857) - and, by generator, how many placements
//! named it before the edit (`missing_generators_before`). A copy of an
//! instance set the record would not read as written - fewer than three
//! whole numbers, more than six, or not a list at all - is refused by its
//! pointer, as the reader drops it without a word (#1870).

use bevy::prelude::*;
use serde_json::{Value, json};

use crate::pds::{Generator, RoomRecord};
use crate::state::{CurrentRoomDid, LiveRoomRecord};

/// How the JSON's numbers are written, for a value that would not read.
pub(super) const WIRE_FORM: &str = "numbers are written as the record stores them: whole \
     numbers, a decimal scaled by 10 000 (1.5 is 15000), rotations quaternions [x, y, z, w] \
     scaled the same way, and 64-bit seeds as quoted strings";

/// The world's record, or the part of it at `pointer`.
pub(super) fn room_get(world: &mut World, pointer: &str) -> Result<Value, String> {
    super::in_world(world)?;
    let unsaved = super::room_unsaved(world);
    let named_by = world
        .get_resource::<CurrentRoomDid>()
        .map(|room| room.0.clone());
    let record = &world
        .get_resource::<LiveRoomRecord>()
        .ok_or("the world has no record yet")?
        .0;
    let document =
        serde_json::to_value(record).map_err(|e| format!("the record does not serialise: {e}"))?;
    Ok(json!({
        "named_by": named_by,
        "pointer": pointer,
        "value": part(&document, pointer)?,
        "unsaved": unsaved,
    }))
}

/// Replace the part of the agent's world's record at `pointer` with
/// `value`.
pub(super) fn room_set(world: &mut World, pointer: &str, value: Value) -> Result<Value, String> {
    let record = super::room_for_edit(world)?;
    let mut document =
        serde_json::to_value(&record).map_err(|e| format!("the record does not serialise: {e}"))?;
    // What the live record already holds, so a set is refused only for a
    // copy naming no variant that it brings (#1901).
    let held = variant_faults(&document);
    let appended = set_part(&mut document, pointer, value.clone())?;
    // A copy the reader drops is refused here, where it can be named (#1870).
    check_copies(&document)?;
    // And one it would draw as the generator as it is (#1901).
    check_variants(&document, &held)?;
    // An append is read back, and answered, where it landed (#1470).
    let at = appended.as_deref().unwrap_or(pointer);
    let before = super::settle_room(record)?;
    let edited: RoomRecord = serde_json::from_value(document.clone())
        .map_err(|e| unreadable::<RoomRecord>("a world record", &e, &document, ""))?;
    let ignored_at = ignored_keys(&document, at, |document| {
        let read: RoomRecord = serde_json::from_value(document.clone()).ok()?;
        serde_json::to_value(&read).ok()
    });
    let sent = serde_json::to_value(&edited)
        .ok()
        .and_then(|document| document.pointer(at).cloned());
    let label = if pointer.is_empty() {
        "JSON set of the whole record".to_owned()
    } else {
        format!("JSON set of {pointer}")
    };
    let changed = super::write_room(world, edited, label).map_err(|e| unwritable(&e, pointer))?;
    let live = &world.resource::<LiveRoomRecord>().0;
    let kept = serde_json::to_value(live)
        .ok()
        .and_then(|document| document.pointer(at).cloned());
    // Against the record as it was, settled as the write settled the new
    // one: the first write of a never-saved world puts every generator on
    // the wire's grid, and none of those is the set's to answer for.
    let z_fighting = super::zfight::report(&before, live);
    let adjusted_at = adjustments(at, sent.as_ref(), kept.as_ref());
    let mut answer = json!({
        "changed": changed,
        "pointer": at,
        "adjusted": !adjusted_at.is_empty(),
        "kept": kept,
        "record_size": super::size::room(live),
    });
    z_fighting.answer(&mut answer);
    // The record as the edit leaves it, not the value sent (#1857): an edit
    // that takes away a generator still placed leaves its placements too.
    let missing = missing_generators(live);
    if !missing.is_empty() {
        answer["missing_generators"] = json!(missing);
    }
    // And how many placements named each before the edit, by generator, so
    // a caller can tell what its own edits added from a placement an older
    // session or a person's editor left (`rec.py apply` stops only for the
    // first).
    let held: serde_json::Map<String, Value> = missing_generators(&before)
        .into_iter()
        .filter_map(|m| Some((m["generator"].as_str()?.to_owned(), m["count"].clone())))
        .collect();
    if !held.is_empty() {
        answer["missing_generators_before"] = Value::Object(held);
    }
    if appended.is_some() {
        answer["appended"] = json!(true);
    }
    if !adjusted_at.is_empty() {
        answer["adjusted_at"] = json!(adjusted_at);
    }
    if !ignored_at.is_empty() {
        answer["ignored_at"] = json!(ignored_at);
    }
    // Said only when the edit did not go live (#1500): a world past the
    // live ceiling reaches nobody with it, and this answer is where an
    // agent about to tell the owner "it's live" reads.
    let live_sync = super::size::live_sync(live);
    if live_sync.get("refused").is_some() {
        answer["live_sync"] = live_sync;
    }
    Ok(answer)
}

/// At most this many placements are named for each missing generator.
const MAX_NAMED_PLACEMENTS: usize = 16;

/// Each generator a placement of `record` names that the record does not
/// hold (#1857), by name, sorted: how many placements name it (`count`)
/// and the first [`MAX_NAMED_PLACEMENTS`] of them by pointer
/// (`placements`). The world draws such a placement as nothing - the
/// compile skips it with a log line no agent reads - and a save keeps it,
/// so live session 20 saved 66 pads naming four generators its builder
/// never wrote, and told the owner they were up. A placement names a
/// generator of the record and nothing else: a catalogue or inventory
/// item is copied into the record's `generators` when it is placed, and
/// the compile looks a `generator_ref` up there alone, so every name is
/// checked against the record. A placement of a kind this build does not
/// know names nothing it can read, and is passed over.
pub(super) fn missing_generators(record: &RoomRecord) -> Vec<Value> {
    let mut missing: std::collections::BTreeMap<&str, Vec<usize>> = Default::default();
    for (i, placement) in record.placements.iter().enumerate() {
        if let Some(name) = placement.generator_ref()
            && !record.generators.contains_key(name)
        {
            missing.entry(name).or_default().push(i);
        }
    }
    missing
        .into_iter()
        .map(|(name, at)| {
            let named: Vec<String> = at
                .iter()
                .take(MAX_NAMED_PLACEMENTS)
                .map(|i| format!("/placements/{i}"))
                .collect();
            json!({ "generator": name, "count": at.len(), "placements": named })
        })
        .collect()
}

/// An instance set's `$type`.
const INSTANCES: &str = "network.symbios.place.instances";

/// How a copy of an instance set is written, for one that would not read.
const COPY_FORM: &str = "a copy is a list of three to six whole numbers, [x, z, yaw, variant, \
     scale, y], and only variant, scale and y may be left out - an unturned copy is [x, z, 0]";

/// Refuse `document` - the whole record as sent - when an instance set in
/// it holds a copy the record would not read as written (#1870). The
/// reader drops a copy that is not a list of at least three whole numbers,
/// and reads past every number after the sixth, without a word (#1119:
/// bad data is never a bad parse), so a copy written `[x, z]` - its yaw
/// left out as a trailing default is - was not drawn, and the set
/// answered as clean: Kairos's gatehouse cabin was missing live until a
/// look caught it. The reader is frozen, as every record written before
/// must keep reading as it does, so the writer refuses such a copy instead,
/// naming it by pointer; the live record only ever holds copies it writes
/// in full, so only a copy sent can be named. A `copies` that is not a
/// list reads as none, and is refused the same way.
fn check_copies(document: &Value) -> Result<(), String> {
    let Some(placements) = document.get("placements").and_then(Value::as_array) else {
        return Ok(());
    };
    for (i, placement) in placements.iter().enumerate() {
        if placement.get("$type").and_then(Value::as_str) != Some(INSTANCES) {
            continue;
        }
        let Some(copies) = placement.get("copies") else {
            continue;
        };
        let at = format!("/placements/{i}/copies");
        let Some(copies) = copies.as_array() else {
            return Err(format!(
                "the copies at {at} are not a list, and none of them would be drawn: they are a \
                 list of copies, and {COPY_FORM}"
            ));
        };
        for (c, copy) in copies.iter().enumerate() {
            if let Some(why) = copy_fault(copy) {
                return Err(format!(
                    "the copy at {at}/{c} ({copy}) {why}, so it would not be drawn as written: \
                     {COPY_FORM}"
                ));
            }
        }
    }
    Ok(())
}

/// What is wrong with one copy as written, or `None` for a copy the record
/// reads whole: three to six whole numbers.
fn copy_fault(copy: &Value) -> Option<&'static str> {
    let Some(numbers) = copy.as_array() else {
        return Some("is not a list");
    };
    if !numbers.iter().all(|n| n.is_i64() || n.is_u64()) {
        return Some("holds what is not a whole number");
    }
    match numbers.len() {
        0..=2 => Some("has fewer than three numbers"),
        3..=6 => None,
        _ => Some("has more than six numbers, and the record keeps six"),
    }
}

/// What a variant and a copy's variant are, for a refusal's answer.
const VARIANT_FORM: &str = "a variant is {\"seed\": \"11\", \"params\": {\"Storeys\": 40000}} - \
    a seed as a quoted decimal and values as whole numbers, either left out - and a copy's \
    fourth number is the index of one of its set's variants, from 0, or 0 for a set with none";

/// Refuse `document` - the whole record as sent - when an instance set in
/// it would draw a copy as the generator as it is without a word (#1901):
/// a `variants` that is not a list (read as none), a variant the record
/// cannot read (read as the default, in its place), or a copy naming a
/// variant its set does not have. The reader is frozen (#1870), so the
/// writer refuses, by pointer. The live record only ever holds variants it
/// wrote, so only one sent can be unreadable; but a read keeps a copy's
/// index as written, so a copy naming no variant that an older record
/// already holds is in `held`, and only one this set brings is refused: a
/// world holding such a copy still takes every set.
fn check_variants(document: &Value, held: &[VariantFault]) -> Result<(), String> {
    let Some(placements) = document.get("placements").and_then(Value::as_array) else {
        return Ok(());
    };
    for (i, placement) in placements.iter().enumerate() {
        if placement.get("$type").and_then(Value::as_str) != Some(INSTANCES) {
            continue;
        }
        let Some(variants) = placement.get("variants") else {
            continue;
        };
        let at = format!("/placements/{i}/variants");
        let Some(variants) = variants.as_array() else {
            return Err(format!(
                "the variants at {at} are not a list, so every copy of the set would be drawn as \
                 the generator as it is: {VARIANT_FORM}"
            ));
        };
        for (k, variant) in variants.iter().enumerate() {
            if serde_json::from_value::<crate::pds::instances::InstanceVariant>(variant.clone())
                .is_err()
            {
                return Err(format!(
                    "the variant at {at}/{k} ({variant}) is not one the record can read, so every \
                     copy naming it would be drawn as the generator as it is: {VARIANT_FORM}"
                ));
            }
        }
    }
    let mut held: Vec<&(String, String)> = held.iter().map(|fault| &fault.copy).collect();
    for fault in variant_faults(document) {
        match held.iter().position(|copy| **copy == fault.copy) {
            Some(found) => {
                held.swap_remove(found);
            }
            None => return Err(fault.why),
        }
    }
    Ok(())
}

/// A copy naming a variant its set does not have (#1901): what it is - its
/// set's generator and its numbers, which an edit moving it leaves alone -
/// and the refusal naming it where it stands.
struct VariantFault {
    copy: (String, String),
    why: String,
}

/// Every copy in `document` naming a variant its set does not have: a
/// negative index, or one past the set's variants - bar 0, which with no
/// variants is the generator as it is (#1901).
fn variant_faults(document: &Value) -> Vec<VariantFault> {
    let mut faults = Vec::new();
    let Some(placements) = document.get("placements").and_then(Value::as_array) else {
        return faults;
    };
    for (i, placement) in placements.iter().enumerate() {
        if placement.get("$type").and_then(Value::as_str) != Some(INSTANCES) {
            continue;
        }
        let Some(copies) = placement.get("copies").and_then(Value::as_array) else {
            continue;
        };
        let have = placement
            .get("variants")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let generator = placement
            .get("generator_ref")
            .and_then(Value::as_str)
            .unwrap_or_default();
        for (c, copy) in copies.iter().enumerate() {
            let Some(index) = copy.get(3) else {
                continue;
            };
            if index.as_u64().is_some_and(|v| v == 0 || v < have as u64) {
                continue;
            }
            faults.push(VariantFault {
                copy: (generator.to_owned(), copy.to_string()),
                why: format!(
                    "the copy at /placements/{i}/copies/{c} ({copy}) names variant {index}, and \
                     its set has {have}, so it would be drawn as the generator as it is: \
                     {VARIANT_FORM}"
                ),
            });
        }
    }
    faults
}

/// Why `document` - JSON that did not read as `what` - did not: serde's
/// `error`, and where, when a generator node in it does not read on its own
/// (#1446). A generator's fields are flattened into a tagged enum, so
/// serde's own error names a field and never the node it is missing from:
/// "missing field `minor_resolution`" in a body of 41 parts left the agent
/// to find the torus. `at` is the pointer of `document` itself.
pub(super) fn unreadable<T: serde::de::DeserializeOwned>(
    what: &str,
    error: &serde_json::Error,
    document: &Value,
    at: &str,
) -> String {
    if let Some((node, why)) = first_unreadable_node(document, at) {
        return format!("that is not {what}: {why} in the node at {node}; {WIRE_FORM}");
    }
    match failing_pointer::<T>(document) {
        Some(place) => format!("that is not {what}: {error} at {at}{place}; {WIRE_FORM}"),
        None => format!("that is not {what}: {error}; {WIRE_FORM}"),
    }
}

/// A set that read but cannot be written back (#1457): the only thing that
/// changed is the value set at `pointer`, so the fault is in it. A `kind`,
/// `$type`, a rule's `on` or `do` (#2019) or a string value (a play piece's
/// `"role": "gaet"`, #1987) this build does not know reads in as `Unknown`,
/// which is never written out - serde's own sentence names the enum, never
/// the place. A play piece's or a game's unknown field brings its own
/// sentence, which names the field.
fn unwritable(error: &str, pointer: &str) -> String {
    let place = if pointer.is_empty() {
        "the record set".to_owned()
    } else {
        format!("the value set at {pointer}")
    };
    if error.contains("Unknown cannot be serialized") {
        format!(
            "{error}: {place} holds a `kind`, `$type`, `on`, `do` or value this build does not \
             know (misspelt?), which reads in as Unknown and cannot be written out"
        )
    } else {
        format!("{error} (in {place})")
    }
}

/// Where serde gave up reading `document` as a `T`, as a JSON pointer inside
/// it (#1457) - for a failure outside any generator node: the environment,
/// an audio patch, the landing, an avatar's locomotion. Read from a
/// `serde_json::Value`, serde's error names a field but never where it is;
/// read from text it carries a line. So the document is written one member
/// to a line, read again, and the failing line walked back to its path.
fn failing_pointer<T: serde::de::DeserializeOwned>(document: &Value) -> Option<String> {
    let text = serde_json::to_string_pretty(document).ok()?;
    let error = serde_json::from_str::<T>(&text).err()?;
    pointer_of_line(&text, error.line())
}

/// The JSON pointer of what line `target` (from 1) of pretty-printed JSON
/// holds: the member or element on it, or - on a closing bracket, where
/// serde reports a missing field - the object or array that line closes.
fn pointer_of_line(text: &str, target: usize) -> Option<String> {
    // Each open container: its path, and for an array the next index.
    let mut open: Vec<(Vec<String>, Option<usize>)> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        let here: Vec<String> = if matches!(line, "}" | "}," | "]" | "],") {
            let (path, _) = open.pop()?;
            path
        } else {
            match open.last_mut() {
                None => Vec::new(),
                Some((path, Some(index))) => {
                    let mut here = path.clone();
                    here.push(index.to_string());
                    *index += 1;
                    here
                }
                Some((path, None)) => {
                    let mut here = path.clone();
                    here.push(member_key(line)?);
                    here
                }
            }
        };
        if number + 1 == target {
            return Some(here.iter().map(|s| format!("/{s}")).collect());
        }
        if line.ends_with('{') {
            open.push((here, None));
        } else if line.ends_with('[') {
            open.push((here, Some(0)));
        }
    }
    None
}

/// The key of a pretty-printed member line (`"key": ...`), escaped for a
/// JSON pointer.
fn member_key(line: &str) -> Option<String> {
    let mut escaped = false;
    let end = line
        .char_indices()
        .skip(1)
        .find(|&(_, c)| {
            let closes = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            closes
        })?
        .0;
    let key: String = serde_json::from_str(&line[..=end]).ok()?;
    Some(key.replace('~', "~0").replace('/', "~1"))
}

/// The first generator node in `value` - parents before their children -
/// that does not read as a generator on its own, and why.
fn first_unreadable_node(value: &Value, at: &str) -> Option<(String, String)> {
    match value {
        Value::Object(members) => {
            let is_node = members
                .get("$type")
                .and_then(Value::as_str)
                .is_some_and(|kind| kind.starts_with("network.symbios.gen."));
            if is_node {
                let mut alone = members.clone();
                alone.remove("children");
                if let Err(e) = serde_json::from_value::<Generator>(Value::Object(alone)) {
                    return Some((at.to_owned(), e.to_string()));
                }
            }
            members.iter().find_map(|(key, member)| {
                let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
                first_unreadable_node(member, &path)
            })
        }
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(i, item)| first_unreadable_node(item, &format!("{at}/{i}"))),
        _ => None,
    }
}

/// At most this many adjusted places are named in one answer.
const MAX_ADJUSTMENTS: usize = 16;

/// Where the world kept something other than what was sent (#1438): the
/// pointer, under `pointer`, of each value the sanitiser changed, added or
/// took away. `sent` is what was sent as the record writes it - read in and
/// written out again, before sanitising - so a value the record leaves out
/// because it is the default is no adjustment: a raw comparison called one
/// in the live garage build, where a material's default roughness was
/// written and then, rightly, left out.
pub(super) fn adjustments(
    pointer: &str,
    sent: Option<&Value>,
    kept: Option<&Value>,
) -> Vec<String> {
    let mut at = Vec::new();
    match (sent, kept) {
        (Some(sent), Some(kept)) => differences(sent, kept, pointer, &mut at),
        (None, None) => {}
        _ => at.push(pointer.to_owned()),
    }
    at
}

fn differences(sent: &Value, kept: &Value, at: &str, out: &mut Vec<String>) {
    if out.len() >= MAX_ADJUSTMENTS {
        return;
    }
    match (sent, kept) {
        (Value::Object(sent), Value::Object(kept)) => {
            let mut keys: Vec<&String> = sent.keys().chain(kept.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
                match (sent.get(key), kept.get(key)) {
                    (Some(a), Some(b)) => differences(a, b, &path, out),
                    _ if out.len() < MAX_ADJUSTMENTS => out.push(path),
                    _ => {}
                }
            }
        }
        (Value::Array(sent), Value::Array(kept)) if sent.len() == kept.len() => {
            for (i, (a, b)) in sent.iter().zip(kept).enumerate() {
                differences(a, b, &format!("{at}/{i}"), out);
            }
        }
        _ if sent != kept => out.push(at.to_owned()),
        _ => {}
    }
}

/// Each key a set sent that the record does not have (#1483), by pointer. A
/// key serde does not know is read in as nothing, so a misspelled field - a
/// `Moss` texture's `color_base` for its `color_deep` - vanished without a
/// word: the answer said `adjusted: false` and the yew kept the default
/// green. A key the record writes back without is either that or a default
/// it leaves out (#1438), and the two are told apart by trying: the key is
/// given another value and the document read again. A field the record has
/// changes what it writes (or refuses to read); a key it does not have
/// changes nothing. One trial per kind of key: list indices are folded and
/// the `$type` of every tagged object on the way is kept (a scatter's
/// `random_yaw` left out at its default is a field; an absolute placement's
/// is not), so a hundred placements each sending a default cost one.
/// Inside an object the record left out whole - a transform or material at
/// its default - each key is tried as well: the object itself is a field,
/// a misspelled key in it was dropped with it (the session 879 review).
///
/// `document` is the whole record as sent, the value set at `at`;
/// `read_back` reads a document as the record and writes it out again, or
/// says it does not read.
pub(super) fn ignored_keys(
    document: &Value,
    at: &str,
    read_back: impl Fn(&Value) -> Option<Value>,
) -> Vec<String> {
    let (Some(sent), Some(written)) = (document.pointer(at), read_back(document)) else {
        return Vec::new();
    };
    let mut vanished = Vec::new();
    match written.pointer(at) {
        // the key set is itself gone: a field set on its own (`/body/composites/x`)
        None if !at.is_empty() => {
            vanished.push(at.to_owned());
            inner_keys(sent, at, &mut vanished);
        }
        kept => missing_keys(sent, kept, at, &mut vanished),
    }
    let mut tried: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
    let mut ignored: Vec<String> = Vec::new();
    for path in vanished {
        // a key under one already named went with it: name the outermost only
        if ignored.iter().any(|outer| {
            path.strip_prefix(outer.as_str())
                .is_some_and(|r| r.starts_with('/'))
        }) {
            continue;
        }
        let pattern = fold(document, &path);
        // a trial reads the whole record again: at most MAX_TRIALS kinds of key are tried
        if ignored.len() >= MAX_ADJUSTMENTS
            || (tried.len() >= MAX_TRIALS && !tried.contains_key(&pattern))
        {
            break;
        }
        let unknown = *tried.entry(pattern).or_insert_with(|| {
            // The key is given a value no field of the record takes (the
            // render tool's `--rigged` probe, #1482): a field of the record
            // then refuses to read or writes something else; a key the
            // record does not have changes nothing.
            let mut probe = document.clone();
            let Some(slot) = probe.pointer_mut(&path) else {
                return false;
            };
            *slot = Value::String("\u{1}not a value any field takes".to_owned());
            read_back(&probe).is_some_and(|again| again == written)
        });
        if unknown {
            ignored.push(path);
        }
    }
    ignored
}

/// At most this many kinds of dropped key are tried in one answer.
const MAX_TRIALS: usize = 24;

/// The kind of key at `path`: its list indices folded to `#`, and the
/// `$type` of every tagged object on the way to it kept - the same key on
/// two variants of a union (a scatter's and an absolute placement's
/// `random_yaw`, a `Needle` and a `Moss` texture's `color_base`) is two
/// kinds, since one variant may have the field and the other not.
fn fold(document: &Value, path: &str) -> String {
    let mut kind = String::new();
    let mut here = Some(document);
    for (i, segment) in path.split('/').enumerate() {
        if i > 0 {
            kind.push('/');
            let raw = segment.replace("~1", "/").replace("~0", "~");
            here = here.and_then(|value| match value {
                Value::Object(map) => map.get(&raw),
                Value::Array(list) => raw.parse::<usize>().ok().and_then(|n| list.get(n)),
                _ => None,
            });
            if !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit()) {
                kind.push('#');
            } else {
                kind.push_str(segment);
            }
        }
        if let Some(tag) = here
            .and_then(|value| value.get("$type"))
            .and_then(Value::as_str)
        {
            kind.push('<');
            kind.push_str(tag);
            kind.push('>');
        }
    }
    kind
}

/// Each key of `sent` with nothing at the same place in `kept`, by pointer
/// under `at`: lists are walked item by item when both have the same length.
fn missing_keys(sent: &Value, kept: Option<&Value>, at: &str, out: &mut Vec<String>) {
    match (sent, kept) {
        (Value::Object(sent), Some(Value::Object(kept))) => {
            for (key, value) in sent {
                let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
                match kept.get(key) {
                    Some(kept) => missing_keys(value, Some(kept), &path, out),
                    None => {
                        out.push(path.clone());
                        inner_keys(value, &path, out);
                    }
                }
            }
        }
        (Value::Array(sent), Some(Value::Array(kept))) if sent.len() == kept.len() => {
            for (i, (a, b)) in sent.iter().zip(kept).enumerate() {
                missing_keys(a, Some(b), &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// Every key inside `value`, by pointer under `at`: an object the record
/// left out whole (a transform or material at its default) took any
/// misspelled key in it along.
fn inner_keys(value: &Value, at: &str, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                let path = format!("{at}/{}", key.replace('~', "~0").replace('/', "~1"));
                out.push(path.clone());
                inner_keys(inner, &path, out);
            }
        }
        Value::Array(list) => {
            for (i, item) in list.iter().enumerate() {
                inner_keys(item, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// The part of `document` at `pointer` (RFC 6901).
pub(super) fn part(document: &Value, pointer: &str) -> Result<Value, String> {
    check_pointer(pointer)?;
    document
        .pointer(pointer)
        .cloned()
        .ok_or_else(|| format!("nothing is at {pointer}"))
}

/// Put `value` at `pointer` (RFC 6901) in `document`. An empty pointer is
/// the whole document. The last step may name a member an object does not
/// have yet, which adds it, or - as `-`, or the index one past the end -
/// the end of a list, which appends to it; everything before it has to
/// exist.
///
/// An append answers where it landed: the pointer with its last step the
/// new item's index (`/placements/-` becomes `/placements/150`), for the
/// set to read its value back there (#1470) - `-` names nothing to read.
/// Any other set answers `None`: its value is at `pointer` itself.
pub(super) fn set_part(
    document: &mut Value,
    pointer: &str,
    value: Value,
) -> Result<Option<String>, String> {
    check_pointer(pointer)?;
    let Some((parent, last)) = pointer.rsplit_once('/') else {
        *document = value;
        return Ok(None);
    };
    if document.pointer(parent).is_none() {
        make_elided_children(document, parent, last);
    }
    let container = document.pointer_mut(parent).ok_or_else(|| {
        format!(
            "nothing is at {}",
            if parent.is_empty() { "/" } else { parent }
        )
    })?;
    let key = last.replace("~1", "/").replace("~0", "~");
    match container {
        Value::Object(members) => {
            members.insert(key, value);
            Ok(None)
        }
        Value::Array(items) if key == "-" => Ok(Some(append(items, parent, value))),
        Value::Array(items) => {
            let index: usize = key
                .parse()
                .map_err(|_| format!("{parent} is a list, and {key:?} is not an index in it"))?;
            match index.cmp(&items.len()) {
                std::cmp::Ordering::Less => {
                    items[index] = value;
                    Ok(None)
                }
                std::cmp::Ordering::Equal => Ok(Some(append(items, parent, value))),
                std::cmp::Ordering::Greater => Err(format!(
                    "{parent} holds {} items, so there is no index {index} to set",
                    items.len()
                )),
            }
        }
        _ => Err(format!(
            "{} is a single value, with no parts to set",
            if parent.is_empty() { "/" } else { parent }
        )),
    }
}

/// Put `value` at the end of `items`, the list at `parent`, and answer the
/// pointer it landed at.
fn append(items: &mut Vec<Value>, parent: &str, value: Value) -> String {
    let landed = format!("{parent}/{}", items.len());
    items.push(value);
    landed
}

/// A node's `children` list is left out of the record while it is empty, so
/// the first thing added to one - the first build on an empty workbench
/// (#1458) - found nothing to add to. An append (`-`, or index 0) under the
/// missing `children` of a node that is there makes the list first; any
/// other missing parent is left missing, so a misspelt name is still refused.
fn make_elided_children(document: &mut Value, parent: &str, last: &str) {
    let Some((node, "children")) = parent.rsplit_once('/') else {
        return;
    };
    if !matches!(last, "-" | "0") {
        return;
    }
    if let Some(Value::Object(members)) = document.pointer_mut(node) {
        members
            .entry("children")
            .or_insert_with(|| Value::Array(Vec::new()));
    }
}

/// A pointer is empty, for the whole document, or starts with a `/`.
fn check_pointer(pointer: &str) -> Result<(), String> {
    if pointer.is_empty() || pointer.starts_with('/') {
        Ok(())
    } else {
        Err(format!(
            "{pointer:?} is not a JSON pointer: one starts with / (as in /environment), \
             or is empty for the whole record"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pointer_reads_a_part_and_nothing_reads_the_whole() {
        let document = json!({ "a": { "b": [10, 20] }, "c/d": 1 });
        assert_eq!(part(&document, "/a/b/1").unwrap(), json!(20));
        assert_eq!(part(&document, "/c~1d").unwrap(), json!(1));
        assert_eq!(part(&document, "").unwrap(), document);
        assert!(
            part(&document, "/a/x")
                .unwrap_err()
                .contains("nothing is at /a/x")
        );
        assert!(part(&document, "a").unwrap_err().contains("starts with /"));
    }

    /// Each leaf the world kept differently is named, however deep - in an
    /// object, in a list, a member added or taken away - with a key's `/`
    /// and `~` escaped, and no more than sixteen of them (#1438).
    #[test]
    fn adjustments_name_each_leaf_that_changed() {
        let sent = json!({ "a": { "b": 1, "gone": 2 }, "list": [1, 2, 3], "x/y~z": 5 });
        let kept = json!({ "a": { "b": 9, "new": 3 }, "list": [1, 7, 3], "x/y~z": 6 });
        assert_eq!(
            adjustments("/p", Some(&sent), Some(&kept)),
            ["/p/a/b", "/p/a/gone", "/p/a/new", "/p/list/1", "/p/x~1y~0z"]
        );
        assert!(adjustments("/p", Some(&sent), Some(&sent)).is_empty());
        assert_eq!(adjustments("/p", Some(&sent), None), ["/p"]);
        let many =
            |v: i64| Value::Object((0..20).map(|i| (format!("k{i:02}"), json!(v))).collect());
        assert_eq!(adjustments("", Some(&many(1)), Some(&many(2))).len(), 16);
    }

    /// Replace, add a member, append two ways, and the refusals: a missing
    /// parent, an index past the end, a part of a single value.
    #[test]
    fn a_pointer_sets_replaces_adds_and_appends() {
        let mut document = json!({ "a": { "b": [10, 20] }, "n": 5 });
        set_part(&mut document, "/a/b/0", json!(11)).unwrap();
        set_part(&mut document, "/a/new", json!("x")).unwrap();
        set_part(&mut document, "/a/b/-", json!(30)).unwrap();
        set_part(&mut document, "/a/b/3", json!(40)).unwrap();
        assert_eq!(
            document,
            json!({ "a": { "b": [11, 20, 30, 40], "new": "x" }, "n": 5 })
        );

        assert!(set_part(&mut document, "/missing/x", json!(1)).is_err());
        assert!(set_part(&mut document, "/a/b/9", json!(1)).is_err());
        assert!(set_part(&mut document, "/n/x", json!(1)).is_err());
        assert!(set_part(&mut document, "/a/b/x", json!(1)).is_err());

        set_part(&mut document, "", json!([])).unwrap();
        assert_eq!(document, json!([]));
    }

    /// An append answers the pointer of what it appended (#1470) - by `-`,
    /// by the index one past the end, and as the first child of a node
    /// whose empty list was left out - and any other set answers `None`.
    #[test]
    fn an_append_answers_the_index_it_landed_at() {
        let mut document = json!({ "a": { "b": [10, 20] }, "n": [{ "x": 1 }] });
        let mut set = |pointer: &str| set_part(&mut document, pointer, json!(7)).unwrap();

        assert_eq!(set("/a/b/-").as_deref(), Some("/a/b/2"));
        assert_eq!(set("/a/b/3").as_deref(), Some("/a/b/3"));
        assert_eq!(set("/n/0/children/-").as_deref(), Some("/n/0/children/0"));
        assert_eq!(set("/n/0/children/-").as_deref(), Some("/n/0/children/1"));
        assert_eq!(set("/a/b/0"), None);
        assert_eq!(set("/a/new"), None);
        assert_eq!(set(""), None);
    }

    /// #1458, found rehearsing the body workbench: a node's empty `children`
    /// is left out of the record, so the first build appended to an empty
    /// bench found nothing to append to. The list is made for an append -
    /// and only there, under a node that exists, so a misspelling is still
    /// refused.
    #[test]
    fn the_first_child_of_a_node_appends_to_a_list_made_for_it() {
        let bench = || json!({ "children": [{ "$type": "network.symbios.gen.cylinder" }] });
        let mut document = bench();
        set_part(&mut document, "/children/0/children/-", json!({ "n": 1 })).unwrap();
        set_part(&mut document, "/children/0/children/-", json!({ "n": 2 })).unwrap();
        assert_eq!(
            document["children"][0]["children"],
            json!([{ "n": 1 }, { "n": 2 }])
        );
        let mut document = bench();
        set_part(&mut document, "/children/0/children/0", json!({ "n": 1 })).unwrap();
        assert_eq!(document["children"][0]["children"], json!([{ "n": 1 }]));

        let mut document = bench();
        assert!(set_part(&mut document, "/children/0/childern/-", json!(1)).is_err());
        assert!(set_part(&mut document, "/children/0/children/2", json!(1)).is_err());
        assert!(set_part(&mut document, "/children/5/children/-", json!(1)).is_err());
        assert_eq!(
            document,
            bench(),
            "a refused set leaves the document as it was"
        );
    }
}

#[cfg(test)]
mod world_tests {
    use super::super::harness::{AGENT, app_in};
    use super::*;

    fn fog(app: &App) -> Value {
        serde_json::to_value(&app.world().resource::<LiveRoomRecord>().0.environment)
            .expect("serialises")["fog_visibility"]
            .clone()
    }

    /// A value is written in the record's own wire form: a whole number of
    /// ten-thousandths is taken, a decimal point is refused with how the
    /// numbers go, and the world is left as it was.
    #[test]
    fn a_set_takes_the_wire_form_and_refuses_a_decimal() {
        let (mut app, _) = app_in(AGENT);
        let pointer = "/environment/fog_visibility";
        let before = fog(&app);

        let refused = room_set(app.world_mut(), pointer, json!(123.5)).expect_err("refused");
        assert!(refused.contains("10 000"), "{refused}");
        assert_eq!(fog(&app), before);

        let set = room_set(app.world_mut(), pointer, json!(1_234_500)).expect("set");
        assert_eq!(set["changed"], true);
        assert_eq!(set["adjusted"], false);
        assert_eq!(fog(&app), json!(1_234_500));
        let read = room_get(app.world_mut(), pointer).expect("read");
        assert_eq!(read["value"], json!(1_234_500));
        assert_eq!(read["unsaved"], true);
    }

    /// A generator whose second child - a torus - lacks a field it needs is
    /// refused by naming that node's pointer, not only the field (#1446):
    /// serde alone said "missing field `minor_resolution`" of a 41-node
    /// body, live. A node that reads is never named, parent or sibling, and
    /// the world is left as it was.
    #[test]
    fn a_refused_set_names_the_node_that_would_not_read() {
        let (mut app, _) = app_in(AGENT);
        let torus = |minor_resolution: Option<u32>| {
            let mut torus = json!({
                "$type": "network.symbios.gen.torus",
                "major_radius": 5000,
                "minor_radius": 500,
                "major_resolution": 24,
                "solid": false,
            });
            if let Some(resolution) = minor_resolution {
                torus["minor_resolution"] = json!(resolution);
            }
            torus
        };
        let shed = json!({
            "$type": "network.symbios.gen.cuboid",
            "size": [10000, 10000, 10000],
            "solid": true,
            "children": [torus(Some(8)), torus(None), torus(None)],
        });

        let refused = room_set(app.world_mut(), "/generators/shed", shed).expect_err("refused");

        assert!(
            refused.contains("minor_resolution")
                && refused.contains("in the node at /generators/shed/children/1;"),
            "{refused}"
        );
        assert!(
            !app.world()
                .resource::<LiveRoomRecord>()
                .0
                .generators
                .contains_key("shed")
        );
    }

    /// #1457: outside any generator node - the environment, the landing -
    /// a refusal still says where: serde, reading a `Value`, names a field
    /// and never its place.
    #[test]
    fn a_refused_set_outside_a_node_names_the_place() {
        let (mut app, _) = app_in(AGENT);

        let fog = room_set(app.world_mut(), "/environment/fog_visibility", json!("far"))
            .expect_err("refused");
        let landing = room_set(
            app.world_mut(),
            "/default_landing",
            json!({ "pos": [10_000], "yaw_deg": 0 }),
        )
        .expect_err("refused");

        assert!(fog.contains(" at /environment/fog_visibility;"), "{fog}");
        assert!(landing.contains(" at /default_landing/pos;"), "{landing}");
    }

    /// #1457, found live: an audio patch node of an unknown kind reads in as
    /// `Unknown` and then cannot be written back, and the refusal named the
    /// enum and nothing else. It names the value set, and why.
    #[test]
    fn a_set_that_cannot_be_written_back_names_the_value_set() {
        let (mut app, _) = app_in(AGENT);
        let mut recipe =
            serde_json::to_value(crate::pds::audio::SovereignSequenceRecipe::default())
                .expect("serialises");
        recipe["instruments"] = json!([{
            "id": "bed",
            "patch": {
                "graph": {
                    "nodes": [{ "id": 0, "inputs": {}, "kind": { "kind": "NoSuchNoise" } }],
                    "output": 0,
                },
                "seed": 1,
            },
        }]);
        let audio = json!({ "$type": "Sequence", "recipe": recipe });

        let refused =
            room_set(app.world_mut(), "/environment/ambient_audio", audio).expect_err("refused");

        assert!(
            refused.contains("the value set at /environment/ambient_audio holds a `kind`"),
            "{refused}"
        );
    }

    /// #2019: a game set with a field this build does not know reads, but
    /// cannot be written back - the refusal names the field and the value
    /// set; and one with an action this build does not know reads it in as
    /// `Unknown`, which the refusal says. The world is left as it was.
    #[test]
    fn a_game_this_build_cannot_write_back_is_refused_by_name() {
        let (mut app, _) = app_in(AGENT);
        let game = |action: Value, trigger: Value| {
            json!({
                "$type": "network.symbios.gen.rules",
                "rules": [ { "when": trigger, "then": [action] } ],
            })
        };
        let hide = json!({ "do": "hide", "piece": "bars" });

        let field = room_set(
            app.world_mut(),
            "/generators/Tower",
            game(hide.clone(), json!({ "on": "visit_began", "delay": 2 })),
        )
        .expect_err("refused");
        assert!(
            field.contains("the rules piece field `delay` cannot be serialized")
                && field.ends_with("(in the value set at /generators/Tower)"),
            "{field}"
        );

        let action = room_set(
            app.world_mut(),
            "/generators/Tower",
            game(json!({ "do": "spawn" }), json!({ "on": "visit_began" })),
        )
        .expect_err("refused");
        assert!(
            action.contains("RuleAction::Unknown cannot be serialized")
                && action.contains(
                    "the value set at /generators/Tower holds a `kind`, `$type`, `on`, `do` or \
                     value this build does not know"
                ),
            "{action}"
        );
        assert!(
            !app.world()
                .resource::<LiveRoomRecord>()
                .0
                .generators
                .contains_key("Tower")
        );

        let set = room_set(
            app.world_mut(),
            "/generators/Tower",
            game(hide, json!({ "on": "visit_began" })),
        )
        .expect("a game this build knows is set");
        assert_eq!(set["changed"], true);
    }

    /// Every line of pretty-printed JSON walks back to its pointer: members,
    /// array elements, empty containers on one line, and a closing bracket
    /// to the container it closes.
    #[test]
    fn each_pretty_line_has_its_pointer() {
        let text = serde_json::to_string_pretty(&json!({
            "a": 1,
            "b~/c": { "d": [10, { "e": true }, []], "f": {} },
        }))
        .expect("prints");
        let pointers: Vec<String> = (1..=text.lines().count())
            .map(|line| pointer_of_line(&text, line).expect("a pointer"))
            .collect();
        assert_eq!(
            pointers,
            [
                "",
                "/a",
                "/b~0~1c",
                "/b~0~1c/d",
                "/b~0~1c/d/0",
                "/b~0~1c/d/1",
                "/b~0~1c/d/1/e",
                "/b~0~1c/d/1",
                "/b~0~1c/d/2",
                "/b~0~1c/d",
                "/b~0~1c/f",
                "/b~0~1c",
                "",
            ],
            "{text}"
        );
    }

    /// A header (2.5..3.5 m up) over a panel (from 1 m) whose top runs up
    /// into the header's plane, as on the live garage's front (#1436);
    /// `clear` stops the panel's top 2 cm under the header's foot instead.
    fn header_and_panel(clear: bool) -> Value {
        let panel_y = if clear { -12_600 } else { -10_000 };
        json!({
            "$type": "network.symbios.gen.cuboid",
            "size": [20_000, 10_000, 1_000],
            "solid": true,
            "material": {},
            "transform": { "translation": [0, 30_000, 0] },
            "children": [{
                "$type": "network.symbios.gen.cuboid",
                "size": [6_000, if clear { 14_800 } else { 20_000 }, 1_000],
                "solid": true,
                "material": {},
                "transform": { "translation": [5_000, panel_y, 0] },
            }],
        })
    }

    /// A set that writes a generator names each pair of its primitives
    /// drawing faces in one place, by pointer into the record, with the
    /// area; a clean one names none, and neither does a set that writes no
    /// generator at all.
    #[test]
    fn a_set_names_faces_drawn_twice_in_one_place() {
        let (mut app, _) = app_in(AGENT);

        let set =
            room_set(app.world_mut(), "/generators/shed", header_and_panel(false)).expect("set");
        let named = set["z_fighting"].as_array().expect("a list");
        assert_eq!(named.len(), 1, "{set}");
        assert_eq!(named[0]["a"], "/generators/shed");
        assert_eq!(named[0]["b"], "/generators/shed/children/0");
        let area = named[0]["area_m2"].as_f64().expect("an area");
        assert!(
            (area - 0.6).abs() < 1e-3,
            "front and back, 0.6 m x 0.5 m each: {area}"
        );
        assert!(
            set.get("z_fighting_total").is_none(),
            "all of them are named"
        );

        let set =
            room_set(app.world_mut(), "/generators/shed", header_and_panel(true)).expect("set");
        assert_eq!(set["changed"], true);
        assert_eq!(set["z_fighting"], json!([]), "{set}");

        let set = room_set(
            app.world_mut(),
            "/environment/fog_visibility",
            json!(1_234_500),
        )
        .expect("set");
        assert_eq!(set["z_fighting"], json!([]), "{set}");
    }

    /// A default the record leaves out is no adjustment (#1438): the live
    /// garage's worklights carried `roughness` 0.5, the default, and the
    /// answer said `adjusted` though nothing had been pulled into range.
    #[test]
    fn a_default_the_record_leaves_out_is_not_an_adjustment() {
        let (mut app, _) = app_in(AGENT);
        let lamp = json!({
            "$type": "network.symbios.gen.cuboid",
            "size": [1_200, 500, 12_000],
            "solid": false,
            "material": { "emission_strength": 60_000, "roughness": 5_000 },
        });

        let set = room_set(app.world_mut(), "/generators/lamp", lamp).expect("set");

        assert_eq!(set["changed"], true);
        assert_eq!(set["adjusted"], false, "{set}");
        assert!(set.get("adjusted_at").is_none(), "{set}");
    }

    /// A real adjustment names where: a sphere asked for more subdivisions
    /// than the sanitiser allows is kept at its most, and the answer points
    /// at that one field, not the whole generator.
    #[test]
    fn an_adjustment_names_the_field_the_sanitiser_changed() {
        let (mut app, _) = app_in(AGENT);
        let ball = json!({
            "$type": "network.symbios.gen.sphere",
            "radius": 9_000,
            "resolution": 24,
            "solid": true,
            "material": { "base_color": [4_000, 4_000, 4_200] },
        });

        let set = room_set(app.world_mut(), "/generators/ball", ball).expect("set");

        assert_eq!(set["adjusted"], true, "{set}");
        assert_eq!(set["adjusted_at"], json!(["/generators/ball/resolution"]));
        assert_eq!(set["kept"]["resolution"], 6);
    }

    /// #1483, met building a yew live: a `Moss` texture's colours are
    /// `color_deep`, `color_tip` and `color_dry`; a guessed `color_base` was
    /// read in as nothing, the answer said nothing, and the yew kept the
    /// default green. The answer names the key where it was sent.
    #[test]
    fn a_key_the_record_does_not_have_is_named() {
        let (mut app, _) = app_in(AGENT);
        let yew = json!({
            "$type": "network.symbios.gen.cuboid",
            "size": [10_000, 10_000, 10_000],
            "solid": false,
            "material": {
                "base_color": [10_000, 10_000, 10_000],
                "texture": { "$type": "Moss", "color_base": [1_000, 2_000, 1_000], "seed": 3 },
            },
        });

        let set = room_set(app.world_mut(), "/generators/yew", yew).expect("set");

        assert_eq!(
            set["ignored_at"],
            json!(["/generators/yew/material/texture/color_base"]),
            "{set}"
        );
        assert_eq!(set["adjusted"], false, "{set}");
    }

    /// A default the record leaves out is not a key it does not have
    /// (#1483 beside #1438): a material's default roughness names nothing,
    /// beside sixteen blob elements (whose fields are all written).
    #[test]
    fn a_default_left_out_is_not_a_key_the_record_does_not_have() {
        let (mut app, _) = app_in(AGENT);
        let elements: Vec<Value> = (0..16)
            .map(|i| {
                json!({
                    "shape": { "$type": "network.symbios.blob.ellipsoid" },
                    "position": [i * 1_000, 0, 0],
                    "rotation": [0, 0, 0, 10_000],
                    "radii": [2_000, 2_000, 2_000],
                    "subtract": false,
                    "blend": 500,
                })
            })
            .collect();
        let moss = json!({
            "$type": "network.symbios.gen.blob_group",
            "resolution": 12,
            "solid": false,
            "material": { "base_color": [5_000, 5_000, 5_000], "roughness": 5_000 },
            "elements": elements,
        });

        let set = room_set(app.world_mut(), "/generators/moss", moss.clone()).expect("set");

        assert!(set.get("ignored_at").is_none(), "{set}");

        // ...and a misspelled key in one element of the list is named there
        let mut typo = moss;
        typo["elements"][3]["blendd"] = json!(900);
        let set = room_set(app.world_mut(), "/generators/moss", typo).expect("set");
        assert_eq!(
            set["ignored_at"],
            json!(["/generators/moss/elements/3/blendd"]),
            "{set}"
        );
    }

    /// The session 879 review: an object the record leaves out whole (a
    /// transform at identity, a material at its defaults) took a misspelled
    /// key in it along unnamed - the object itself is a field, so trying it
    /// said so, and nothing looked inside. Each key inside is tried too, and
    /// only the outermost key the record does not have is named.
    #[test]
    fn a_misspelled_key_inside_a_default_left_out_is_named() {
        let (mut app, _) = app_in(AGENT);
        let plain = json!({
            "$type": "network.symbios.gen.cuboid",
            "size": [10_000, 10_000, 10_000],
            "solid": false,
        });
        room_set(app.world_mut(), "/generators/box", plain.clone()).expect("set");

        // the transform set on its own: `position` for `translation`
        let set = room_set(
            app.world_mut(),
            "/generators/box/transform",
            json!({ "position": [0, 20_000, 0] }),
        )
        .expect("set");
        assert_eq!(
            set["ignored_at"],
            json!(["/generators/box/transform/position"]),
            "{set}"
        );

        // a whole node: an identity transform and a default material, each with a slip
        let mut node = plain.clone();
        node["transform"] = json!({ "translation": [0, 0, 0], "positon": [0, 5_000, 0] });
        node["material"] = json!({ "base_colour": [2_000, 3_000, 4_000] });
        let set = room_set(app.world_mut(), "/generators/box", node).expect("set");
        assert_eq!(
            set["ignored_at"],
            json!([
                "/generators/box/material/base_colour",
                "/generators/box/transform/positon"
            ]),
            "{set}"
        );

        // non-vacuity: the same objects spelled right name nothing
        let mut right = plain;
        right["transform"] = json!({ "translation": [0, 0, 0] });
        right["material"] = json!({ "base_color": [10_000, 10_000, 10_000] });
        let set = room_set(app.world_mut(), "/generators/box", right).expect("set");
        assert!(set.get("ignored_at").is_none(), "{set}");
    }

    /// The session 879 review: the same key on two variants of a union was
    /// one kind, tried once - a scatter leaves `random_yaw` out at its
    /// default (a field), an absolute placement does not have one - so the
    /// first placement's verdict stood for both. In either order, only the
    /// absolute placement's key is named.
    #[test]
    fn a_key_one_variant_has_and_another_does_not_is_tried_per_variant() {
        let (mut app, _) = app_in(AGENT);
        let (mut absolute, _) = placement_of(&app, "network.symbios.place.absolute");
        let (mut scatter, _) = placement_of(&app, "network.symbios.place.scatter");
        absolute["random_yaw"] = json!(true);
        scatter["random_yaw"] = json!(true);

        let set =
            room_set(app.world_mut(), "/placements", json!([absolute, scatter])).expect("set");
        assert_eq!(
            set["ignored_at"],
            json!(["/placements/0/random_yaw"]),
            "{set}"
        );

        let set =
            room_set(app.world_mut(), "/placements", json!([scatter, absolute])).expect("set");
        assert_eq!(
            set["ignored_at"],
            json!(["/placements/1/random_yaw"]),
            "{set}"
        );
    }

    /// A misspelled field of a placement is named where it landed.
    #[test]
    fn a_misspelled_placement_field_is_named() {
        let (mut app, _) = app_in(AGENT);
        let (mut placement, count) = placement_of(&app, "network.symbios.place.absolute");
        placement["snap_to_terain"] = json!(false);

        let set = room_set(app.world_mut(), "/placements/-", placement).expect("set");

        assert_eq!(
            set["ignored_at"],
            json!([format!("/placements/{count}/snap_to_terain")]),
            "{set}"
        );
    }

    /// The seeded world's first placement of the `$type` `kind`, as its
    /// JSON, and how many placements the world holds.
    fn placement_of(app: &App, kind: &str) -> (Value, usize) {
        let record =
            serde_json::to_value(&app.world().resource::<LiveRoomRecord>().0).expect("serialises");
        let placements = record["placements"].as_array().expect("a list");
        let found = placements.iter().find(|p| p["$type"] == kind).expect(kind);
        (found.clone(), placements.len())
    }

    /// #1470, found laying six sites live: an append to `/placements/-`
    /// answered `kept: null` and never where it landed, so each re-run of
    /// the script appended the placement again. It answers the new
    /// placement's own pointer, says it appended, and keeps what the record
    /// holds there.
    #[test]
    fn an_append_answers_where_it_landed() {
        let (mut app, _) = app_in(AGENT);
        let (placement, count) = placement_of(&app, "network.symbios.place.absolute");

        let set = room_set(app.world_mut(), "/placements/-", placement.clone()).expect("set");

        let landed = format!("/placements/{count}");
        assert_eq!(set["pointer"], landed.as_str(), "{set}");
        assert_eq!(set["appended"], true, "{set}");
        let record =
            serde_json::to_value(&app.world().resource::<LiveRoomRecord>().0).expect("serialises");
        let held = record.pointer(&landed).expect("the new placement");
        assert_eq!(&set["kept"], held, "{set}");
        assert_eq!(set["kept"], placement, "{set}");
        assert_eq!(set["adjusted"], false, "{set}");
    }

    /// What the sanitiser changes in an appended value is named under where
    /// it landed (#1470): with `-` in the pointer nothing was read back, and
    /// the change went unsaid. A scatter asked for more than the most there
    /// can be.
    #[test]
    fn an_adjusted_append_is_named_where_it_landed() {
        let (mut app, _) = app_in(AGENT);
        let (mut scatter, count) = placement_of(&app, "network.symbios.place.scatter");
        let most = crate::pds::limits::MAX_SCATTER_COUNT;
        scatter["count"] = json!(most + 1);

        let set = room_set(app.world_mut(), "/placements/-", scatter).expect("set");

        assert_eq!(set["adjusted"], true, "{set}");
        assert_eq!(
            set["adjusted_at"],
            json!([format!("/placements/{count}/count")]),
            "{set}"
        );
        assert_eq!(set["kept"]["count"], most, "{set}");
    }

    /// A set that appends nothing answers as before #1470: the pointer it
    /// was sent and no member it could not have had then, `appended`
    /// among them - a placement replaced in place, and a field.
    #[test]
    fn a_set_that_appends_nothing_answers_as_before() {
        let (mut app, _) = app_in(AGENT);
        let (placement, _) = placement_of(&app, "network.symbios.place.absolute");
        for (pointer, value) in [
            ("/placements/0", placement),
            ("/environment/fog_visibility", json!(1_234_500)),
        ] {
            let set = room_set(app.world_mut(), pointer, value).expect("set");

            let before = [
                "adjusted",
                "adjusted_at",
                "changed",
                "kept",
                "pointer",
                "record_size",
                "z_fighting",
                "z_fighting_total",
            ];
            let members = set.as_object().expect("an object");
            let new: Vec<&String> = members
                .keys()
                .filter(|member| !before.contains(&member.as_str()))
                .collect();
            assert!(new.is_empty(), "{pointer}: {new:?} in {set}");
            assert_eq!(set["pointer"], pointer, "{set}");
            assert!(!set["kept"].is_null(), "{pointer}: {set}");
        }
    }

    /// #1500, seen in Ashmere (1.3 MiB): every live edit was refused at the
    /// wire while the set answered as though it had gone out, so a session
    /// told the owner of changes they could not see. Past the ceiling the
    /// answer says the edit reached nobody live, and that a save would.
    #[test]
    fn a_set_in_a_world_past_the_live_ceiling_says_it_reached_nobody() {
        let (mut app, _) = app_in(AGENT);
        let heavy = super::super::harness::past_the_live_ceiling(AGENT);
        app.world_mut()
            .insert_resource(LiveRoomRecord(heavy.clone()));
        app.world_mut()
            .insert_resource(crate::state::StoredRoomRecord(heavy));

        let set = room_set(
            app.world_mut(),
            "/environment/fog_visibility",
            json!(1_234_500),
        )
        .expect("set");

        assert_eq!(set["changed"], true, "{set}");
        assert!(
            set["live_sync"]["refused"]
                .as_str()
                .is_some_and(|why| why.contains("no live edit")),
            "{set}"
        );
        assert!(set["live_sync"]["bytes"].as_u64().is_some(), "{set}");
    }

    /// What the sanitiser pulls back into range is what the world keeps,
    /// and the answer says so rather than echoing what was sent.
    #[test]
    fn a_value_out_of_range_is_kept_in_range_and_said_to_be() {
        let (mut app, _) = app_in(AGENT);
        let sent = json!(i64::from(i32::MAX));

        let set =
            room_set(app.world_mut(), "/environment/fog_visibility", sent.clone()).expect("set");

        assert_eq!(set["adjusted"], true, "{set}");
        assert_ne!(set["kept"], sent);
        assert_eq!(set["kept"], fog(&app));
    }

    /// #1505: a set that gives an absolute placement a grammar seed checks
    /// its generator as that seed draws it, through the write and the
    /// settling a set goes through. A house whose own seed leaves its panel
    /// beside its post names nothing, set on its own or placed with no
    /// seed; given a seed that pushes the panel into the post, by the
    /// placement's own member, the seed is kept as the quoted decimal it
    /// was sent as, and the pair is named with the placement's pointer.
    #[test]
    fn a_set_names_what_a_placement_s_grammar_seed_draws_twice() {
        let (mut app, _) = app_in(AGENT);
        let (beside, pushed) = super::super::zfight::coin_seeds();
        let house = super::super::zfight::coin_house(beside);
        let set = room_set(app.world_mut(), "/generators/house", house).expect("set");
        assert_eq!(set["z_fighting"], json!([]), "{set}");

        let placement = json!({
            "$type": "network.symbios.place.absolute",
            "generator_ref": "house",
        });
        let set = room_set(app.world_mut(), "/placements/-", placement).expect("set");
        assert_eq!(set["z_fighting"], json!([]), "{set}");
        let at = set["pointer"].as_str().expect("where it landed").to_owned();

        let seed = json!(pushed.to_string());
        let set = room_set(app.world_mut(), &format!("{at}/seed"), seed.clone()).expect("set");
        assert_eq!(set["kept"], seed, "{set}");
        let named = set["z_fighting"].as_array().expect("a list");
        assert_eq!(named.len(), 1, "{set}");
        assert_eq!(named[0]["placement"], at.as_str(), "{set}");
        assert_eq!(named[0]["a"], "/generators/house", "{set}");
    }

    /// #1507: a set's answer says what each grammar it wrote drew. A house
    /// whose grammar has a line that does not parse is written, and answers
    /// an empty `z_fighting` - and, beside it, the line that sank the
    /// grammar, which is why nothing fought; mended, how many terminals it
    /// derived.
    #[test]
    fn a_set_says_when_a_grammar_it_wrote_draws_nothing() {
        let (mut app, _) = app_in(AGENT);
        let mut house = super::super::zfight::coin_house(1);
        let mended = house["grammar_source"]
            .as_str()
            .expect("a grammar")
            .to_owned();
        house["grammar_source"] = json!(format!("{mended}\n%%% not a statement"));
        let set = room_set(app.world_mut(), "/generators/house", house.clone()).expect("set");
        assert_eq!(set["changed"], true, "{set}");
        assert_eq!(set["z_fighting"], json!([]), "{set}");
        assert_eq!(set["grammars"][0]["node"], "/generators/house", "{set}");
        assert!(
            set["grammars"][0]["error"]
                .as_str()
                .is_some_and(|why| why.starts_with("line 6: ")),
            "{set}"
        );

        house["grammar_source"] = json!(mended);
        let set = room_set(app.world_mut(), "/generators/house", house).expect("set");
        assert_eq!(
            set["grammars"],
            json!([{ "node": "/generators/house", "terminals": 2 }]),
            "{set}"
        );
    }

    /// #1857, live session 20: 66 placements named `ct_padfar_*`
    /// generators the builder never wrote, every set answered as clean and
    /// the save kept 66 placements that draw nothing. A set that leaves a
    /// placement naming a generator the record does not hold names the
    /// generator and the placements, and a set that writes the generator
    /// answers without it again.
    #[test]
    fn a_set_leaving_a_placement_naming_a_missing_generator_says_so() {
        let (mut app, _) = app_in(AGENT);
        let (mut placement, count) = prop_placement(&app);
        let held = placement["generator_ref"]
            .as_str()
            .expect("a name")
            .to_owned();
        placement["generator_ref"] = json!("ct_padfar_pink");

        let first = room_set(app.world_mut(), "/placements/-", placement.clone()).expect("set");
        assert!(first.get("missing_generators_before").is_none(), "{first}");
        assert_eq!(
            first["missing_generators"],
            json!([{
                "generator": "ct_padfar_pink",
                "count": 1,
                "placements": [format!("/placements/{count}")],
            }]),
            "{first}"
        );
        let second = room_set(app.world_mut(), "/placements/-", placement).expect("set");
        assert_eq!(
            second["missing_generators_before"],
            json!({ "ct_padfar_pink": 1 }),
            "{second}"
        );
        assert_eq!(
            second["missing_generators"],
            json!([{
                "generator": "ct_padfar_pink",
                "count": 2,
                "placements": [
                    format!("/placements/{count}"),
                    format!("/placements/{}", count + 1),
                ],
            }]),
            "{second}"
        );
        // Any set reads the record as it stands: a fog change still names it.
        let fog = room_set(
            app.world_mut(),
            "/environment/fog_visibility",
            json!(1_234_500),
        )
        .expect("set");
        assert_eq!(
            fog["missing_generators"][0]["generator"], "ct_padfar_pink",
            "{fog}"
        );

        let generator =
            room_get(app.world_mut(), &format!("/generators/{held}")).expect("read")["value"]
                .clone();
        let mended =
            room_set(app.world_mut(), "/generators/ct_padfar_pink", generator).expect("set");
        assert!(mended.get("missing_generators").is_none(), "{mended}");
        assert_eq!(
            mended["missing_generators_before"],
            json!({ "ct_padfar_pink": 2 }),
            "{mended}"
        );
    }

    /// The same check on the record after the edit, not on the value sent
    /// (#1857): a set that takes away a generator a placement still names -
    /// the whole `generators` map without it - names it and every placement
    /// naming it.
    #[test]
    fn a_set_taking_away_a_generator_still_placed_says_so() {
        let (mut app, _) = app_in(AGENT);
        let (placement, _) = prop_placement(&app);
        let name = placement["generator_ref"]
            .as_str()
            .expect("a name")
            .to_owned();
        let record =
            serde_json::to_value(&app.world().resource::<LiveRoomRecord>().0).expect("serialises");
        let naming: Vec<String> = record["placements"]
            .as_array()
            .expect("a list")
            .iter()
            .enumerate()
            .filter(|(_, p)| p["generator_ref"] == name.as_str())
            .map(|(i, _)| format!("/placements/{i}"))
            .collect();
        let mut generators = record["generators"].clone();
        generators
            .as_object_mut()
            .expect("a map")
            .remove(&name)
            .expect("held");

        let set = room_set(app.world_mut(), "/generators", generators).expect("set");

        assert_eq!(
            set["missing_generators"],
            json!([{ "generator": name, "count": naming.len(), "placements": naming }]),
            "{set}"
        );
    }

    /// The seeded world's first absolute placement of a generator that is
    /// not its terrain (the terrain is placed first, and no instance set
    /// may draw it), and how many placements the world holds.
    fn prop_placement(app: &App) -> (Value, usize) {
        let record =
            serde_json::to_value(&app.world().resource::<LiveRoomRecord>().0).expect("serialises");
        let placements = record["placements"].as_array().expect("a list");
        let found = placements
            .iter()
            .find(|p| {
                p["$type"] == "network.symbios.place.absolute"
                    && p["generator_ref"]
                        .as_str()
                        .and_then(|name| record["generators"].get(name))
                        .is_some_and(|g| g["$type"] != "network.symbios.gen.terrain")
            })
            .expect("a prop");
        (found.clone(), placements.len())
    }

    /// The seeded world's prop as an instance set of its generator holding
    /// `copies`.
    fn set_of(app: &App, copies: Value) -> (Value, usize) {
        let (placement, count) = prop_placement(app);
        let set = json!({
            "$type": "network.symbios.place.instances",
            "generator_ref": placement["generator_ref"],
            "copies": copies,
        });
        (set, count)
    }

    /// #1870, live session 21: a copy written `[x, z]` - its yaw left out
    /// as a trailing default is - read as no copy at all, and the set
    /// answered as clean, so a gatehouse cabin was missing live until a
    /// look caught it. The reader is frozen (old records read as they
    /// always have), so the set refuses such a copy, naming its pointer and
    /// the form, and writes nothing.
    #[test]
    fn a_copy_of_two_numbers_is_refused_by_its_pointer() {
        let (mut app, _) = app_in(AGENT);
        let (set, count) = set_of(&app, json!([[100, 200, 0], [1200, 3400]]));

        let refused = room_set(app.world_mut(), "/placements/-", set).expect_err("refused");

        assert!(
            refused.contains(&format!("/placements/{count}/copies/1")),
            "{refused}"
        );
        assert!(refused.contains("[x, z, 0]"), "{refused}");
        let held = app.world().resource::<LiveRoomRecord>().0.placements.len();
        assert_eq!(held, count, "nothing written");
    }

    /// Every other copy the reader drops, or reads only in part, is refused
    /// the same way (#1870): fewer than three numbers, more than six (a
    /// newer build's, read past), a number that is not whole, anything that
    /// is not a list - and a `copies` that is not a list. An append to a
    /// set's copies is checked where it lands.
    #[test]
    fn a_copy_the_reader_would_drop_is_refused() {
        let (mut app, _) = app_in(AGENT);
        for (copy, why) in [
            (json!([]), "fewer than three numbers"),
            (json!([5]), "fewer than three numbers"),
            (json!([1, 2, 3, 0, 1000, 0, 7]), "more than six numbers"),
            (json!([150.5, 200, 0]), "not a whole number"),
            (json!(["1", 200, 0]), "not a whole number"),
            (json!({"x": 1}), "is not a list"),
            (json!(12), "is not a list"),
        ] {
            let (set, count) = set_of(&app, json!([[100, 200, 0], copy.clone()]));
            let refused = room_set(app.world_mut(), "/placements/-", set).expect_err("refused");
            assert!(
                refused.contains(&format!("/placements/{count}/copies/1")),
                "{copy}: {refused}"
            );
            assert!(refused.contains(why), "{copy}: {refused}");
        }
        let (set, count) = set_of(&app, json!({"0": [100, 200, 0]}));
        let refused = room_set(app.world_mut(), "/placements/-", set).expect_err("refused");
        assert!(
            refused.contains(&format!(
                "the copies at /placements/{count}/copies are not a list"
            )),
            "{refused}"
        );

        // Three to six whole numbers are a copy each, and all are kept (a
        // trailing default is left out as the record writes it, so none is
        // sent here).
        let whole = json!([
            [100, 200, 0],
            [300, 400, 900, 0, 800],
            [500, 600, 0, 0, 1500, 30]
        ]);
        let (set, count) = set_of(&app, whole.clone());
        let landed = room_set(app.world_mut(), "/placements/-", set).expect("set");
        assert_eq!(landed["kept"]["copies"], whole, "{landed}");
        let refused = room_set(
            app.world_mut(),
            &format!("/placements/{count}/copies/-"),
            json!([700, 800]),
        )
        .expect_err("refused");
        assert!(
            refused.contains(&format!("/placements/{count}/copies/3")),
            "{refused}"
        );
        assert_eq!(
            app.world().resource::<LiveRoomRecord>().0.placements.len(),
            count + 1
        );
    }

    /// The placements the world holds.
    fn placements(app: &App) -> usize {
        app.world().resource::<LiveRoomRecord>().0.placements.len()
    }

    /// #1901: a copy naming a variant its set does not have was drawn as
    /// the generator as it is, and the set answered as clean. The reader is
    /// frozen, so the set refuses it, by pointer, and writes nothing. Index
    /// 0 with no variants is the generator as it is, and an index the set
    /// has is drawn as that variant: both go in.
    #[test]
    fn a_copy_naming_no_variant_of_its_set_is_refused() {
        let (mut app, _) = app_in(AGENT);
        let (mut set, _) = set_of(&app, json!([[0, 0, 0], [100, 0, 0, 0]]));
        room_set(app.world_mut(), "/placements/-", set.clone()).expect("0 with no variants");
        let two = json!([{"seed": "11"}, {"seed": "12"}]);
        for (copies, variants, at) in [
            (json!([[0, 0, 0, 1]]), json!([]), "copies/0"),
            (json!([[0, 0, 0], [5, 0, 0, 2]]), two.clone(), "copies/1"),
            (json!([[0, 0, 0, -1]]), json!([{"seed": "11"}]), "copies/0"),
        ] {
            set["copies"] = copies;
            set["variants"] = variants;
            let held = placements(&app);
            let refused =
                room_set(app.world_mut(), "/placements/-", set.clone()).expect_err("refused");
            assert!(
                refused.contains(&format!("/placements/{held}/{at}")),
                "{refused}"
            );
            assert!(
                refused.contains("drawn as the generator as it is"),
                "{refused}"
            );
            assert_eq!(placements(&app), held, "nothing written");
        }
        set["copies"] = json!([[0, 0, 0, 1], [5, 0, 0]]);
        set["variants"] = two;
        room_set(app.world_mut(), "/placements/-", set).expect("an index the set has");
    }

    /// A variant the record cannot read is read as the generator as it is,
    /// in its place, and a `variants` that is not a list as none (#1901):
    /// both are refused by pointer.
    #[test]
    fn an_unreadable_variant_is_refused_by_its_pointer() {
        let (mut app, _) = app_in(AGENT);
        let (mut set, count) = set_of(&app, json!([[0, 0, 0]]));
        for (variants, at) in [
            // A seed is a quoted decimal.
            (
                json!([{"seed": 11}]),
                format!("/placements/{count}/variants/0"),
            ),
            // A value is a whole number.
            (
                json!([{"seed": "11"}, {"params": {"Storeys": 4.5}}]),
                format!("/placements/{count}/variants/1"),
            ),
            (
                json!({"seed": "11"}),
                format!("/placements/{count}/variants"),
            ),
        ] {
            set["variants"] = variants;
            let refused =
                room_set(app.world_mut(), "/placements/-", set.clone()).expect_err("refused");
            assert!(refused.contains(&at), "{refused}");
            assert_eq!(placements(&app), count, "nothing written");
        }
    }

    /// A read keeps a copy's index as written, so an older record can hold
    /// a copy naming no variant; such a world still takes every set, one of
    /// that very set that leaves its copies alone included, and only a copy
    /// a set brings is refused (#1901): the old copy edited, or a second
    /// like it, counts as brought.
    #[test]
    fn a_world_holding_a_copy_naming_no_variant_still_takes_sets() {
        let (mut app, _) = app_in(AGENT);
        let (set, count) = set_of(&app, json!([[0, 0, 0, 3]]));
        let old: crate::pds::Placement = serde_json::from_value(set).expect("a set");
        app.world_mut()
            .resource_mut::<LiveRoomRecord>()
            .0
            .placements
            .push(old);

        let pointer = "/environment/fog_visibility";
        let same = fog(&app);
        room_set(app.world_mut(), pointer, same).expect("an unrelated set goes in");
        room_set(
            app.world_mut(),
            &format!("/placements/{count}/solid"),
            json!("box"),
        )
        .expect("the set's own edit, its copies left alone");
        room_set(
            app.world_mut(),
            &format!("/placements/{count}/copies/0/0"),
            json!(250),
        )
        .expect_err("the old copy edited is a copy brought");
        let copies = format!("/placements/{count}/copies/-");
        room_set(app.world_mut(), &copies, json!([900, 0, 0])).expect("a good copy beside it");
        let refused =
            room_set(app.world_mut(), &copies, json!([0, 0, 0, 3])).expect_err("a second");
        assert!(refused.contains("names variant 3"), "{refused}");
    }
}
