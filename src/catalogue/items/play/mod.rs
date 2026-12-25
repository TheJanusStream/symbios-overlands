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
//! none, and they hold no grammar and no texture. What those guards
//! stand for is held where the geometry is made: `play::looks`' tests keep
//! a ring inside its volume and a finish ring's segments end to end, and a
//! token floats by design (a metre over its origin, where a walker's chest
//! reaches it).
//!
//! **The pieces a game names one by one** (#2021): the Pressure Plate and
//! the Shrine, each a few stone primitives with an area zone (an area
//! draws nothing; it is where a visitor sets off a game's rules), and the
//! Flame and the Beacon, a lit glowing part on a stand - what a game shows
//! and hides. These are made of primitives, so #972's guards read them as
//! any item's: each piece's test runs `assert_no_z_fighting` and
//! `assert_nothing_floats` (the tests' `guarded`), and nothing of them
//! floats. A rule names a piece by its item's
//! name, so each placement of one of these is an item of its own
//! ([`keeps_its_own_item`]), as each placement of a course gate is.

pub mod beacon;
pub mod coin;
pub mod finish_arch;
pub mod flame;
pub mod gate_arch;
pub mod gate_ring;
pub mod gem;
pub mod lap_arch;
pub mod pressure_plate;
pub mod seed;
pub mod shrine;
pub mod start_arch;

use crate::pds::play::DEFAULT_ZONE_SIZE;
use crate::pds::{
    CollectibleParams, CollectibleToken, Fp, Fp3, Generator, GeneratorKind,
    SovereignMaterialSettings, ZoneLook, ZoneParams, ZoneRole, ZoneShape,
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

/// The stones the plate, the shrine and the stands are made of: a dark
/// grey and a pale one, theme-agnostic as the kit is.
const STONE_DARK: [f32; 3] = [0.32, 0.31, 0.3];
const STONE_PALE: [f32; 3] = [0.62, 0.6, 0.56];
/// A flame's ember bed.
const EMBER: [f32; 3] = [0.18, 0.1, 0.07];

/// A plain matte stone of `color`.
fn stone(color: [f32; 3]) -> SovereignMaterialSettings {
    SovereignMaterialSettings {
        base_color: Fp3(color),
        roughness: Fp(0.9),
        metallic: Fp(0.0),
        ..Default::default()
    }
}

/// `tree` as a peer reads it back: every fixed-point value on the wire's
/// grid. A piece built of turned stones and rebased heights holds values
/// off it (0.7071 for a quarter turn, 1.79 after a subtraction), and a
/// piece that changes in a write and a read is a different tree from the
/// one placed - so the Flame or the Beacon a world holds would not be
/// known as the kit's (see [`keeps_its_own_item`]). Left as built if it
/// does not write, which a tree of the kit always does.
fn read_back(tree: Generator) -> Generator {
    serde_json::to_value(&tree)
        .and_then(serde_json::from_value)
        .unwrap_or(tree)
}

/// An area zone (#2019) of `shape` and `size` (m), standing on the node's
/// origin: no course, no look - an area draws nothing.
fn area(shape: ZoneShape, size: [f32; 3]) -> GeneratorKind {
    GeneratorKind::Zone(ZoneParams {
        shape,
        role: ZoneRole::Area,
        look: ZoneLook::None,
        size: Fp3(size),
        ..ZoneParams::default()
    })
}

/// Whether each placement of `generator` must be an item of its own (a
/// generator under a key of its own) rather than share one with the
/// placements before it - the one rule a drop
/// (`ui::inventory::choose_room_generator_key`) and the agent's `place`
/// both key by:
///
/// - a tree holding a course gate (#1991): a gate's order is its
///   generator's, so one generator placed twice is one gate;
/// - a tree holding an area (#2021): a rule names an area by its item, so
///   two plates of one item would be one plate;
/// - a tree with words on it (#2084): what is written on one sign is not
///   what the next one says;
/// - the kit's lit pieces, the Flame and the Beacon as they come from the
///   catalogue (#2021): a rule shows and hides a piece by its item, so two
///   flames of one item would come and go together. A copy edited since
///   is a piece like any other, and shares.
pub fn keeps_its_own_item(generator: &Generator) -> bool {
    crate::play::check::holds_a_course_gate(generator)
        || crate::play::check::holds_area(generator)
        || !crate::pds::sign_words::words_of(generator).is_empty()
        || *generator == flame::tree()
        || *generator == flame::solid_tree()
        || *generator == beacon::tree()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::catalogue::{CatalogueEntry, ENTRIES, StructureRole};
    use crate::pds::sanitize_generator;

    /// The play pieces, by slug.
    pub(crate) const SLUGS: [&str; 12] = [
        "play_start_arch",
        "play_gate_arch",
        "play_gate_ring",
        "play_finish_arch",
        "play_lap_arch",
        "play_coin",
        "play_seed",
        "play_gem",
        "play_pressure_plate",
        "play_shrine",
        "play_flame",
        "play_beacon",
    ];

    /// The pieces a game names one by one (#2021), made of primitives.
    const BUILT_OF_PRIMITIVES: [&str; 4] = [
        "play_pressure_plate",
        "play_shrine",
        "play_flame",
        "play_beacon",
    ];

    /// `node`'s first area zone, or a failure naming `slug`.
    pub(crate) fn area_of<'g>(node: &'g Generator, slug: &str) -> &'g ZoneParams {
        let mut nodes = vec![node];
        while let Some(node) = nodes.pop() {
            if let GeneratorKind::Zone(params) = &node.kind
                && params.is_area()
            {
                return params;
            }
            nodes.extend(&node.children);
        }
        panic!("{slug} holds no area")
    }

    /// #972's tree guards, as every item built of primitives meets them.
    pub(crate) fn guarded(tree: &Generator, slug: &str) {
        use crate::catalogue::items::overhaul::{assert_no_z_fighting, assert_nothing_floats};
        crate::catalogue::items::util::assert_sanitize_stable(tree, slug);
        assert_no_z_fighting(tree, slug);
        assert_nothing_floats(tree, slug);
    }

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
                    GeneratorKind::Zone(p) if p.is_area() => {
                        assert!(!p.is_inert() && p.course.is_empty(), "{slug}")
                    }
                    GeneratorKind::Zone(p) => assert!(!p.is_inert() && p.course == COURSE),
                    GeneratorKind::Collectible(p) => assert!(!p.is_inert() && p.hunt == HUNT),
                    // The Flame's fire, which is drawn and not built.
                    GeneratorKind::ParticleSystem(p) if slug == "play_flame" => {
                        assert!(p.fire.is_some(), "{slug}")
                    }
                    other if BUILT_OF_PRIMITIVES.contains(&slug) => {
                        assert!(other.material().is_some(), "{slug} holds {other:?}")
                    }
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
