//! The catalogue's ready play pieces, read as the courses they are for: a start,
//! a gate and a finish set down apart are a course the game would run.

use super::check::{PieceAt, Severity, check_zone};
use super::roster::tests::{absolute, record};
use crate::pds::Fp3;

/// The course check reads the ready pieces as a course: a start arch,
/// a gate and a finish arch placed apart are ready to run with nothing
/// to warn about, and so is the course with the gate ring for its gate.
/// Both gates at once come at one order: a fork, which only warns.
#[test]
fn the_ready_pieces_make_a_course_ready_to_run() {
    for gate in ["play_gate_arch", "play_gate_ring"] {
        let course = placed(&[
            ("play_start_arch", 0.0),
            (gate, 20.0),
            ("play_finish_arch", 40.0),
        ]);
        let report = check_zone(&course, &PieceAt::new(gate, vec![]), None);
        assert!(report.is_clear(), "{gate}: {report:#?}");
        assert_eq!(report.summary.as_deref(), Some("1 start, 1 gate, 1 finish"));
    }
    let fork = placed(&[
        ("play_start_arch", 0.0),
        ("play_gate_arch", 20.0),
        ("play_gate_ring", 40.0),
        ("play_finish_arch", 60.0),
    ]);
    let report = check_zone(&fork, &PieceAt::new("play_gate_arch", vec![]), None);
    assert!(report.is_ready(), "{report:#?}");
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.severity == Severity::Warning),
        "{report:#?}"
    );
}

/// The Lap arch is a start and a finish in one volume: with a gate out
/// along the way it is ready to run, with nothing to warn about; alone
/// it is warned of, since with no gate a step out and back in would
/// count as a lap of about a second.
#[test]
fn the_lap_arch_reads_as_a_circuit_with_a_gate_and_is_warned_of_alone() {
    let at = PieceAt::new("play_lap_arch", vec![]);
    let circuit = placed(&[("play_lap_arch", 0.0), ("play_gate_ring", 30.0)]);
    let report = check_zone(&circuit, &at, None);
    assert!(report.is_clear(), "{report:#?}");
    assert_eq!(report.summary.as_deref(), Some("1 start, 1 gate, 1 finish"));

    let alone = placed(&[("play_lap_arch", 0.0)]);
    let report = check_zone(&alone, &at, None);
    assert!(report.is_ready(), "it runs: {report:#?}");
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.severity == Severity::Warning
                && f.text.starts_with("The start and the finish overlap")),
        "{report:#?}"
    );
}

/// A record holding each of `pieces` under its slug, placed on its own
/// at `z` along a line.
fn placed(pieces: &[(&str, f32)]) -> crate::pds::RoomRecord {
    let mut placements = Vec::new();
    let mut generators = Vec::new();
    for (slug, z) in pieces {
        let entry = crate::catalogue::by_slug(slug).unwrap_or_else(|| panic!("{slug}"));
        generators.push((*slug, entry.build("")));
        let mut placement = absolute(slug);
        if let crate::pds::Placement::Absolute { transform, .. } = &mut placement {
            transform.translation = Fp3([0.0, 0.0, *z]);
        }
        placements.push(placement);
    }
    record(generators, placements)
}
