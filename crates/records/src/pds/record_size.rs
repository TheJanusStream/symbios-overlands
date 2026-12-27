//! Record-size budget (Stage 0 of the single-record-boundary plan): measure
//! every record's serialized wire payload (for split-format rooms, the
//! largest single record the publish writes), warn past a soft budget, and
//! refuse to publish past a hard ceiling.
//!
//! ATProto records are single DAG-CBOR blocks in the owner's repo; the
//! relay/sync layer rejects blocks around 1 MiB, and PDS implementations
//! additionally impose their own (often lower) XRPC JSON body caps on
//! `putRecord` / `applyWrites`. The soft budget is the design target every
//! record should stay under so we never get near either limit; the hard
//! ceiling refuses a publish outright *before any network I/O*. The
//! pre-flight refusal matters beyond UX: every publish path is now an
//! `applyWrites` batch, and one oversized record in a plan is refused as
//! the whole batch. Measuring at plan time means the owner hears which
//! record is too big, rather than watching an atomic save fail with a 413
//! that names nothing. (Until #1117 it also stood between an oversized
//! avatar and a delete-then-put that could leave the owner with no record
//! at all; that path is gone.)
//!
//! Sizes are measured over the serialized `record` field alone; the
//! surrounding `{repo, collection, rkey}` envelope adds ~100 bytes, which the
//! margin between the hard ceiling and the 1 MiB block limit absorbs.

use serde::Serialize;

/// Design target every record should stay under (100 KiB). Crossing it only
/// warns - the publish still proceeds - but it is the signal to start the
/// later stages of the split plan (default-elision, record sharding).
///
/// # It was briefly 200, and that was a measurement error
///
/// The canary was comparing this against the **assembled** `RoomRecord`,
/// which since #697 is an in-memory model that never goes on the wire as one
/// record - a room publishes as a manifest plus a child per generator. On
/// that wrong yardstick fifteen of the twenty-four themes looked over budget
/// (GothicHorror at 348.6 KiB), which prompted a raise to 200 KiB.
///
/// Measured against what a publish actually writes, **every theme is inside
/// 100 KiB**: GothicHorror's largest record is 53.9 KiB and the worst in the
/// catalogue is the Pirate harbour battery at 90.8 KiB. So the original
/// number was right all along and is restored (#1027).
///
/// It is also a *useful* number at 100, which 200 was not: the heaviest entry
/// in the catalogue sits at 91 % of it, so the budget genuinely constrains
/// the next big building instead of waving everything through.
pub const SOFT_RECORD_BUDGET_BYTES: usize = 100 * 1024;

/// Absolute pre-flight ceiling (900 KiB): past this the publish is refused
/// without touching the network. Leaves margin under the ~1 MiB ATProto
/// block limit for the `putRecord` envelope and PDS-side JSON overhead.
pub const HARD_RECORD_CEILING_BYTES: usize = 900 * 1024;

/// Where a measured record size falls against the two budgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeClass {
    /// At or under [`SOFT_RECORD_BUDGET_BYTES`] - nothing to report.
    WithinBudget,
    /// Over the soft budget but still publishable - warn.
    OverSoftBudget,
    /// Over [`HARD_RECORD_CEILING_BYTES`] - publish is refused.
    OverHardCeiling,
}

/// Classify a measured byte count against the soft/hard budgets.
pub fn classify(bytes: usize) -> SizeClass {
    if bytes > HARD_RECORD_CEILING_BYTES {
        SizeClass::OverHardCeiling
    } else if bytes > SOFT_RECORD_BUDGET_BYTES {
        SizeClass::OverSoftBudget
    } else {
        SizeClass::WithinBudget
    }
}

/// Serialized JSON byte length of `record` - the `record` field of the
/// `putRecord` body. `None` when serialization fails, which no record type
/// can practically hit (plain data structs), but the UI readout must render
/// a dash rather than panic if it ever does.
///
/// Counts into a sink instead of building the JSON (#1270 f417). Every
/// caller wants the LENGTH and throws the bytes away, and for a full room
/// those bytes are hundreds of KiB - allocated, filled and dropped, on a
/// wasm heap that never gives memory back. `serde_json` streams into any
/// `io::Write`, so the buffer was never needed.
pub fn serialized_record_bytes<T: Serialize>(record: &T) -> Option<usize> {
    /// An `io::Write` that keeps the count and discards the bytes.
    struct CountingSink(usize);
    impl std::io::Write for CountingSink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0 += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut sink = CountingSink(0);
    serde_json::to_writer(&mut sink, record).ok()?;
    Some(sink.0)
}

/// What the size readout beside "Save" knows about one editor's
/// next save (#1207): the largest single record it would write, *which*
/// record that is, and whether some part of it cannot be written at all.
///
/// One value for all three editors, filled by each record's own
/// `measure_publish` walking exactly the records its publish plan writes -
/// the room's manifest and children, the stash's per-item records, the
/// avatar's bundle. Before this the readout was a bare byte count: the
/// Room's said "the whole record" while measuring the biggest child, the
/// Avatar measured the reference-only record and missed the wardrobe body
/// and every worn prop, and a record this build could not serialize showed
/// no readout and an enabled Save that failed on the click.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SizeReadout {
    /// Serialized size of the largest single record the save writes.
    /// `None` when nothing was measured - an empty stash, or a record
    /// none of whose parts serialize.
    pub bytes: Option<usize>,
    /// Which record holds `bytes`, in the words [`preflight`] would use to
    /// refuse it (`room generator "oak"`), so an oversized save names the
    /// offender before the click rather than after a refused batch.
    pub largest: Option<String>,
    /// Why the save cannot be written at all - the
    /// [`unserializable_reason`] sentence for the first part that failed
    /// to serialize. `Some` disables Save outright.
    pub unserializable: Option<String>,
}

impl SizeReadout {
    /// Fold one record the save would write into the readout: it becomes
    /// `largest` if it is the biggest so far, or the refusal if it does not
    /// serialize. `label` is the preflight label for this record.
    pub fn consider<T: Serialize>(&mut self, record: &T, label: &str) {
        self.consider_sized(record, label);
    }

    /// [`Self::consider`], answering the record's serialized size (`None`
    /// when it does not serialize) - so a caller that also needs the sum
    /// (the inventory save's bound, #1845) serializes each record once.
    pub fn consider_sized<T: Serialize>(&mut self, record: &T, label: &str) -> Option<usize> {
        match serde_json::to_vec(record) {
            Ok(bytes) => {
                if self.bytes.is_none_or(|largest| bytes.len() > largest) {
                    self.bytes = Some(bytes.len());
                    self.largest = Some(label.to_string());
                }
                Some(bytes.len())
            }
            Err(e) => {
                if self.unserializable.is_none() {
                    self.unserializable = Some(unserializable_reason(label, &e.to_string()));
                }
                None
            }
        }
    }

    /// Fold in a refusal that was decided without serializing - a body
    /// marker the record type itself refuses to write.
    pub fn refuse(&mut self, reason: String) {
        if self.unserializable.is_none() {
            self.unserializable = Some(reason);
        }
    }

    /// Where `bytes` falls against the budgets; `None` when unmeasured.
    pub fn class(&self) -> Option<SizeClass> {
        self.bytes.map(classify)
    }
}

/// Pre-flight guard every record publish path calls before any network I/O.
/// Returns the measured size, or an error when the record is past the hard
/// ceiling (or unserializable). `label` names the record kind in the error
/// so the shared status line stays self-explanatory.
pub fn preflight<T: Serialize>(record: &T, label: &str) -> Result<usize, String> {
    let bytes = serde_json::to_vec(record)
        .map_err(|e| unserializable_reason(label, &e.to_string()))?
        .len();
    if bytes > HARD_RECORD_CEILING_BYTES {
        return Err(format!(
            "{label} record is {} - past the {} publish ceiling; refusing to send \
             (the PDS would reject it, and every publish is one atomic batch, so \
             this record alone would fail the whole save). Remove content and retry.",
            human_bytes(bytes),
            human_bytes(HARD_RECORD_CEILING_BYTES),
        ));
    }
    Ok(bytes)
}

/// Why a record would not serialize, in a sentence the status line can show.
///
/// In practice there is exactly one cause (#1111): a union arm this build
/// does not understand, decoded into `Unknown` and marked `skip_serializing`
/// so it can never be written back. That is deliberate - the alternative is
/// what this project shipped until now, where `Unknown` serialized as
/// `{"$type":"Unknown"}` and an older client saving a room it had merely
/// *opened* replaced a newer client's generator, placement, material or
/// locomotion preset with a husk. Content the reader cannot understand is
/// content it must not overwrite, so the save is refused instead.
pub fn unserializable_reason(label: &str, serde_error: &str) -> String {
    if serde_error.contains("cannot be serialized") {
        format!(
            "this {label} contains something made by a newer version of Overlands, which this \
             build cannot write back without destroying it. Update, or remove the affected \
             item, and try again."
        )
    } else {
        format!("serialize ({label}): {serde_error}")
    }
}

/// Whether `record` can be written to the PDS or broadcast to peers at all.
///
/// The probe is a serialization attempt, deliberately rather than a walk over
/// every union: the record types nest more than thirty open unions and a
/// hand-written traversal would go stale the first time one is added, which
/// is the failure mode this guards against in the first place. Publish paths
/// get this for free through [`preflight`]; the broadcast paths, which do no
/// size check, call it directly.
pub fn wire_ready<T: Serialize>(record: &T, label: &str) -> Result<(), String> {
    serde_json::to_vec(record)
        .map(|_| ())
        .map_err(|e| unserializable_reason(label, &e.to_string()))
}

/// Human-readable byte count for the UI readout and error messages
/// (`842 B`, `12.3 KiB`, `1.1 MiB`).
pub fn human_bytes(bytes: usize) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_boundaries() {
        // At the boundary is still inside; one past crosses.
        assert_eq!(classify(0), SizeClass::WithinBudget);
        assert_eq!(classify(SOFT_RECORD_BUDGET_BYTES), SizeClass::WithinBudget);
        assert_eq!(
            classify(SOFT_RECORD_BUDGET_BYTES + 1),
            SizeClass::OverSoftBudget
        );
        assert_eq!(
            classify(HARD_RECORD_CEILING_BYTES),
            SizeClass::OverSoftBudget
        );
        assert_eq!(
            classify(HARD_RECORD_CEILING_BYTES + 1),
            SizeClass::OverHardCeiling
        );
    }

    #[test]
    fn human_bytes_units() {
        assert_eq!(human_bytes(0), "0 B");
        assert_eq!(human_bytes(842), "842 B");
        assert_eq!(human_bytes(1024), "1.0 KiB");
        assert_eq!(human_bytes(100 * 1024), "100.0 KiB");
        assert_eq!(human_bytes(1024 * 1024 + 100 * 1024), "1.1 MiB");
    }

    #[test]
    fn preflight_refuses_past_hard_ceiling() {
        // A record whose JSON body is guaranteed past the ceiling: one long
        // string (JSON adds 2 quote bytes).
        let oversized = "x".repeat(HARD_RECORD_CEILING_BYTES);
        let err = preflight(&oversized, "room").unwrap_err();
        assert!(err.contains("room record is"), "err: {err}");
        assert!(err.contains("publish ceiling"), "err: {err}");

        let fine = "x".repeat(10);
        assert_eq!(preflight(&fine, "room").unwrap(), 12);
    }

    #[test]
    fn measured_size_matches_put_record_payload_field() {
        let record = crate::pds::InventoryRecord::default();
        let bytes = serialized_record_bytes(&record).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&record).unwrap().len());
        assert!(bytes > 0);
    }

    /// Legacy compatibility: a fully-explicit (pre-elision) record must
    /// decode to the same value an elided one does. Serializes the default
    /// room via the OLD all-fields shape (reconstructed by merging the
    /// elided output over each struct's serialized defaults is impractical
    /// here, so this exercises the core primitive instead: an explicit
    /// default-valued field decodes identically to an absent one).
    #[test]
    fn explicit_default_fields_decode_like_absent_ones() {
        use crate::pds::TortureParams;
        let absent: TortureParams = serde_json::from_str("{}").unwrap();
        let explicit: TortureParams = serde_json::from_str(
            r#"{"twist":0,"taper":[0,0],"taper_bottom":[0,0],"bend":[0,0,0],
                "s_bend":[0,0],"shear":[0,0],"bulge":[0,0],
                "path_cut":[0,10000],"profile_cut":[0,10000],"hollow":0}"#,
        )
        .unwrap();
        assert_eq!(absent, explicit);
        assert!(absent.is_default());
        // And the elided output of a default really is empty.
        assert_eq!(serde_json::to_string(&absent).unwrap(), "{}");
    }
}
