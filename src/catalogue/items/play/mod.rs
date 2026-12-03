//! The play kit's ready pieces (#1991, Group 30 slice E): course zones and
//! hunt tokens to drag in from the Catalogue, so a course or a hunt runs
//! the moment its pieces are placed.
//!
//! Theme-agnostic and of the [`Tool`](crate::catalogue::StructureRole::Tool)
//! role, so no seeded world draws them and none moves for their arrival.
//! Every zone carries the course name [`COURSE`] and every token the hunt
//! name [`HUNT`]: a start, gates and a finish placed from here make one
//! course at once, and tokens one hunt. Renaming a piece in the World
//! Editor's panel moves it to another course or hunt. A gate comes at
//! order 1; several gates of one order are alternatives until they are
//! numbered.
//!
//! **What the pieces are made of, and what #972's guards can see.** Each
//! piece is a play node alone (the Lap arch two in one volume): nothing a
//! visitor sees is a primitive of the tree. Its frame, ring or token is the
//! look the world builder draws for a piece that runs
//! ([`crate::play::looks`]), and a picture of the entry draws it the same
//! way ([`crate::play::looks::picture_looks`]). So #972's tree checks have
//! nothing to read on them: `assert_no_z_fighting` and
//! `assert_nothing_floats` mesh a tree's primitives, of which these have
//! none, and no row of `KNOWN_DEFECTS`, `SOLID_MESHES_OWED` or
//! `TEXTURE_HINTS` names them (no grammar, no texture). What those guards
//! stand for is held where the geometry is made: `play::looks`' tests keep
//! a ring inside its volume and a finish ring's segments end to end, and a
//! token floats by design (a metre over its origin, where a walker's chest
//! reaches it).

pub mod coin;
pub mod finish_arch;
pub mod gate_arch;
pub mod gate_ring;
pub mod gem;
pub mod lap_arch;
pub mod seed;
pub mod start_arch;

use crate::pds::play::DEFAULT_ZONE_SIZE;
use crate::pds::{
    CollectibleParams, CollectibleToken, Fp3, Generator, GeneratorKind, ZoneLook, ZoneParams,
    ZoneRole,
};

/// The course every zone here belongs to.
pub const COURSE: &str = "Course";
/// The hunt every token here belongs to.
pub const HUNT: &str = "Hunt";

/// A box zone of the course [`COURSE`]: `role`, `look`, and `size` in
/// metres (width, height, depth); a gate at order 1.
fn zone(role: ZoneRole, look: ZoneLook, size: [f32; 3]) -> Generator {
    Generator::from_kind(GeneratorKind::Zone(ZoneParams {
        role,
        order: 1,
        course: COURSE.to_owned(),
        look,
        size: Fp3(size),
        ..ZoneParams::default()
    }))
}

/// An arch of the default zone's size: 6 m wide, 4 m tall and 2 m deep,
/// a gate a car passes without scraping.
fn arch(role: ZoneRole) -> Generator {
    zone(role, ZoneLook::Frame, DEFAULT_ZONE_SIZE)
}

/// A collectible of the hunt [`HUNT`] showing `token`, untinted.
fn token(token: CollectibleToken) -> Generator {
    Generator::from_kind(GeneratorKind::Collectible(CollectibleParams {
        hunt: HUNT.to_owned(),
        token,
        ..CollectibleParams::default()
    }))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::catalogue::{CatalogueEntry, ENTRIES, StructureRole};
    use crate::pds::sanitize_generator;

    /// The play pieces, by slug.
    pub(crate) const SLUGS: [&str; 8] = [
        "play_start_arch",
        "play_gate_arch",
        "play_gate_ring",
        "play_finish_arch",
        "play_lap_arch",
        "play_coin",
        "play_seed",
        "play_gem",
    ];

    /// `entry`'s tree, after checking it is what peers hold: sanitised, it
    /// is itself, and it writes and reads back as itself.
    pub(crate) fn built(entry: &dyn CatalogueEntry) -> Generator {
        let tree = entry.build("did:plc:play");
        let mut held = tree.clone();
        sanitize_generator(&mut held);
        assert_eq!(
            held,
            tree,
            "{}: the sanitiser changes nothing",
            entry.slug()
        );
        let wire = serde_json::to_string(&tree).expect("the tree writes");
        let back: Generator = serde_json::from_str(&wire).expect("the tree reads back");
        assert_eq!(back, tree, "{}: the wire keeps it", entry.slug());
        tree
    }

    /// `node`'s zone, or a failure naming `slug`.
    pub(crate) fn zone_of<'g>(node: &'g Generator, slug: &str) -> &'g ZoneParams {
        match &node.kind {
            GeneratorKind::Zone(params) => params,
            other => panic!("{slug} is a course zone, not {other:?}"),
        }
    }

    /// `node`'s collectible, or a failure naming `slug`.
    pub(crate) fn token_of<'g>(node: &'g Generator, slug: &str) -> &'g CollectibleParams {
        match &node.kind {
            GeneratorKind::Collectible(params) => params,
            other => panic!("{slug} is a collectible, not {other:?}"),
        }
    }

    /// Every play piece is in the catalogue, a theme-agnostic Tool that no
    /// seeded world draws, and runs as soon as it is placed: it names its
    /// course or hunt, and nothing in it is inert.
    #[test]
    fn the_play_pieces_are_tools_no_seeded_world_draws() {
        for slug in SLUGS {
            let entry = crate::catalogue::by_slug(slug).unwrap_or_else(|| panic!("{slug}"));
            assert_eq!(entry.role(), StructureRole::Tool, "{slug}");
            assert!(entry.themes().is_empty(), "{slug}");
            for theme in crate::seeded_defaults::ThemeArchetype::ALL {
                for role in [
                    StructureRole::Landmark,
                    StructureRole::Secondary,
                    StructureRole::Prop,
                    StructureRole::Gateway,
                    StructureRole::Monument,
                    StructureRole::Tool,
                ] {
                    assert!(
                        !crate::catalogue::entries_for(theme, role).any(|e| e.slug() == slug),
                        "{slug} is drawn for {theme:?} {role:?}"
                    );
                }
            }
            let tree = built(entry);
            let mut nodes = vec![&tree];
            while let Some(node) = nodes.pop() {
                match &node.kind {
                    GeneratorKind::Zone(p) => assert!(!p.is_inert() && p.course == COURSE),
                    GeneratorKind::Collectible(p) => assert!(!p.is_inert() && p.hunt == HUNT),
                    other => panic!("{slug} holds {other:?}"),
                }
                nodes.extend(&node.children);
            }
        }
        // Appended together, at the end of the registry.
        let tail: Vec<&str> = ENTRIES[ENTRIES.len() - SLUGS.len()..]
            .iter()
            .map(|e| e.slug())
            .collect();
        assert_eq!(tail, SLUGS);
    }

    /// The course check reads the ready pieces as a course: a start arch,
    /// a gate and a finish arch placed apart are ready to run with nothing
    /// to warn about, and so is the course with the gate ring for its gate.
    /// Both gates at once come at one order: a fork, which only warns.
    #[test]
    fn the_ready_pieces_make_a_course_ready_to_run() {
        use crate::play::check::{PieceAt, Severity, check_zone};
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
        use crate::play::check::{PieceAt, Severity, check_zone};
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
        use crate::play::roster::tests::{absolute, record};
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
}
