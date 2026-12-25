//! Which of a world's play pieces this build runs (#1988): the **roster**,
//! a pure function of the room record.
//!
//! The record keeps every zone and collectible the sanitiser lets through,
//! but a client runs only some of them, by rules every client applies alike
//! to the same record:
//!
//! - **Absolute placements only.** A zone or a token placed by a scatter, a
//!   grid or an instance set would be multiplied into many gates or tokens
//!   by one record entry, so it is inert there (an instance set's copies
//!   are merged meshes that run nothing at all,
//!   [`strip_for_distance`](crate::world_builder::instances)).
//! - **Inert pieces are skipped**: a piece whose params say
//!   [`ZoneParams::is_inert`] or [`CollectibleParams::is_inert`] (no name,
//!   or a value or field a newer client wrote) takes no place in a count.
//! - **The first [`MAX_COURSES_PER_WORLD`] course names** met run, with every
//!   zone of those courses; a zone of a later name is inert.
//! - **The first [`MAX_COLLECTIBLES_PER_WORLD`] collectibles** met run, all
//!   hunts together; later ones are inert.
//! - **The first [`MAX_AREAS_PER_WORLD`] areas** met run (#2020): zones of
//!   the role `area`, which belong to no course and only set a game's rules
//!   off; later ones are inert.
//!
//! "Met" is in the compile's own order: placements in record order, and
//! each placed tree depth-first, a node before its children and the
//! children in order. A piece is met where the record places it, whether
//! or not the dispatch then builds the node it hangs from (an L-system
//! whose grammar is refused, a shape that fails, a room past its entity
//! budget): every client counts alike, and such a piece, never built, still
//! takes its course's or its token's place from a later one. A piece is
//! named by its placement's index and its
//! node's **path** - the child-index chain from the placed generator's root,
//! `[]` for the root - which is exactly the `path`
//! [`spawn_generator`](crate::world_builder::compile::spawn_generator) hands
//! the dispatch for that node (and stamps on its
//! [`PrimMarker`](crate::world_builder::PrimMarker)), so the dispatch asks
//! the roster by the key it already holds.
//!
//! The compile builds the roster once per plan, beside its other
//! whole-record inputs, and each placement's slice of it joins that
//! placement's fingerprint: a course added earlier in the record can make
//! a later placement's zones inert, and that placement is then rebuilt
//! without them, though its own record did not change.
//!
//! [`ZoneParams::is_inert`]: crate::pds::ZoneParams::is_inert
//! [`CollectibleParams::is_inert`]: crate::pds::CollectibleParams::is_inert
//! [`MAX_COURSES_PER_WORLD`]: crate::pds::limits::MAX_COURSES_PER_WORLD
//! [`MAX_COLLECTIBLES_PER_WORLD`]: crate::pds::limits::MAX_COLLECTIBLES_PER_WORLD
//! [`MAX_AREAS_PER_WORLD`]: crate::pds::limits::MAX_AREAS_PER_WORLD

use std::collections::BTreeMap;

use crate::pds::limits::{MAX_AREAS_PER_WORLD, MAX_COLLECTIBLES_PER_WORLD, MAX_COURSES_PER_WORLD};
use crate::pds::{Generator, GeneratorKind, Placement, RoomRecord};

/// The play pieces of one record that this build runs, by placement index
/// and node path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayRoster {
    /// Each placement's active pieces' paths, in the order they were met.
    /// Placements with none are absent.
    units: BTreeMap<usize, Vec<Vec<usize>>>,
    /// The course names that run, in the order they were first met.
    courses: Vec<String>,
    /// How many collectibles run.
    collectibles: usize,
    /// How many areas run (#2020).
    areas: usize,
}

impl PlayRoster {
    /// The roster of `record`. See the module docs for the rules.
    pub fn of(record: &RoomRecord) -> Self {
        let mut roster = Self::default();
        for (index, placement) in record.placements.iter().enumerate() {
            let Placement::Absolute { generator_ref, .. } = placement else {
                continue;
            };
            let Some(generator) = record.generators.get(generator_ref) else {
                continue;
            };
            let mut path = Vec::new();
            roster.walk(index, generator, &mut path);
        }
        roster
    }

    /// Visit `node` at `path`, then its children in order.
    fn walk(&mut self, index: usize, node: &Generator, path: &mut Vec<usize>) {
        if !spawns(&node.kind, path.is_empty()) {
            // The dispatch spawns nothing for this node, and so nothing below
            // it: a piece there is no piece, and takes no place in a count.
            return;
        }
        let active = match &node.kind {
            // An area (#2020) belongs to no course: it counts against its
            // own cap.
            GeneratorKind::Zone(params) if params.is_area() && !params.is_inert() => {
                let room = self.areas < MAX_AREAS_PER_WORLD;
                self.areas += usize::from(room);
                room
            }
            GeneratorKind::Zone(params) if params.joins_a_course() => {
                if self.courses.contains(&params.course) {
                    true
                } else if self.courses.len() < MAX_COURSES_PER_WORLD {
                    self.courses.push(params.course.clone());
                    true
                } else {
                    false
                }
            }
            GeneratorKind::Collectible(params) if !params.is_inert() => {
                let room = self.collectibles < MAX_COLLECTIBLES_PER_WORLD;
                self.collectibles += usize::from(room);
                room
            }
            _ => false,
        };
        if active {
            self.units.entry(index).or_default().push(path.clone());
        }
        for (i, child) in node.children.iter().enumerate() {
            path.push(i);
            self.walk(index, child, path);
            path.pop();
        }
    }

    /// Whether the piece at `path` in placement `index` runs.
    pub fn is_active(&self, index: usize, path: &[usize]) -> bool {
        self.units
            .get(&index)
            .is_some_and(|paths| paths.iter().any(|p| p == path))
    }

    /// Placement `index`'s active pieces' paths, in the order met: what its
    /// fingerprint carries. Empty for a placement with none.
    pub fn unit(&self, index: usize) -> &[Vec<usize>] {
        self.units.get(&index).map_or(&[], Vec::as_slice)
    }

    /// The course names that run, in the order first met.
    pub fn courses(&self) -> &[String] {
        &self.courses
    }

    /// How many collectibles run, all hunts together.
    pub fn collectible_count(&self) -> usize {
        self.collectibles
    }

    /// How many areas run (#2020).
    pub fn area_count(&self) -> usize {
        self.areas
    }
}

/// Whether the dispatch spawns an entity for a node of `kind` (`root`: at
/// its placed tree's root), and so walks its children. The structural
/// refusals of [`spawn_generator`](crate::world_builder::compile::spawn_generator)'s
/// dispatch, mirrored: a terrain anywhere but at a root, water at a root,
/// a road network, a game's rules (#2019), and a kind this build does not
/// know.
pub(crate) fn spawns(kind: &GeneratorKind, root: bool) -> bool {
    match kind {
        GeneratorKind::Terrain(_) => root,
        GeneratorKind::Water { .. } => !root,
        GeneratorKind::RoadNetwork(_) | GeneratorKind::Rules(_) | GeneratorKind::Unknown => false,
        _ => true,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::pds::{CollectibleParams, Fp, Fp3, Fp4, TransformData, ZoneParams};
    use std::collections::HashMap;

    pub(crate) fn zone(course: &str) -> Generator {
        Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            course: course.to_string(),
            ..Default::default()
        }))
    }

    pub(crate) fn token(hunt: &str) -> Generator {
        Generator::from_kind(GeneratorKind::Collectible(CollectibleParams {
            hunt: hunt.to_string(),
            ..Default::default()
        }))
    }

    pub(crate) fn absolute(generator_ref: &str) -> Placement {
        Placement::Absolute {
            generator_ref: generator_ref.to_string(),
            transform: TransformData {
                translation: Fp3([0.0, 0.0, 0.0]),
                rotation: Fp4([0.0, 0.0, 0.0, 1.0]),
                scale: Fp3([1.0, 1.0, 1.0]),
            },
            snap_to_terrain: false,
            avoid_water: false,
            avoid_water_clearance: Fp(0.0),
            seed: None,
            params: Default::default(),
            size: Default::default(),
        }
    }

    pub(crate) fn record(
        generators: Vec<(&str, Generator)>,
        placements: Vec<Placement>,
    ) -> RoomRecord {
        RoomRecord {
            lex_type: "network.symbios.room".to_string(),
            environment: Default::default(),
            generators: generators
                .into_iter()
                .map(|(name, g)| (name.to_string(), g))
                .collect::<HashMap<_, _>>(),
            placements,
            traits: HashMap::new(),
            contact_effects: Default::default(),
            default_landing: None,
            geo_source: None,
            identity: None,
            opaque_refs: Default::default(),
            saved: Default::default(),
        }
    }

    /// A scatter of `generator_ref`, which multiplies whatever it places.
    pub(crate) fn scatter(generator_ref: &str) -> Placement {
        serde_json::from_value(serde_json::json!({
            "$type": "network.symbios.place.scatter",
            "generator_ref": generator_ref,
            "bounds": {"type": "circle", "center": [0, 0], "radius": 100000},
            "count": 5,
            "local_seed": "1",
        }))
        .expect("a scatter placement")
    }

    #[test]
    fn only_absolute_placements_run_their_pieces() {
        let record = record(
            vec![("gate", zone("loop")), ("coin", token("gold"))],
            vec![
                scatter("gate"),
                absolute("gate"),
                scatter("coin"),
                absolute("coin"),
            ],
        );
        let roster = PlayRoster::of(&record);
        assert!(!roster.is_active(0, &[]), "a scattered zone is inert");
        assert!(roster.is_active(1, &[]), "an absolute zone runs");
        assert!(!roster.is_active(2, &[]), "a scattered token is inert");
        assert!(roster.is_active(3, &[]), "an absolute token runs");
        assert_eq!(roster.collectible_count(), 1);
    }

    /// The paths are the dispatch's: a node before its children, the
    /// children by index, from the placed generator's root at `[]`.
    #[test]
    fn pieces_are_named_by_their_depth_first_paths() {
        let mut root = Generator::default_cuboid();
        let mut arch = zone("loop");
        arch.children.push(token("gold"));
        root.children.push(Generator::default_cuboid());
        root.children.push(arch);
        root.children.push(token("gold"));
        let record = record(vec![("tree", root)], vec![absolute("tree")]);
        let roster = PlayRoster::of(&record);
        assert_eq!(
            roster.unit(0),
            &[vec![1], vec![1, 0], vec![2]],
            "zone at [1], its child token at [1, 0], then the token at [2]"
        );
    }

    #[test]
    fn inert_pieces_take_no_place() {
        let unnamed = zone("");
        let mut unknown_role = zone("loop");
        if let GeneratorKind::Zone(params) = &mut unknown_role.kind {
            params.role = crate::pds::ZoneRole::Unknown;
        }
        let record = record(
            vec![
                ("unnamed", unnamed),
                ("unknown", unknown_role),
                ("nameless", token("")),
            ],
            vec![
                absolute("unnamed"),
                absolute("unknown"),
                absolute("nameless"),
            ],
        );
        let roster = PlayRoster::of(&record);
        assert!(roster.courses().is_empty(), "{:?}", roster.courses());
        assert_eq!(roster.collectible_count(), 0);
        assert!((0..3).all(|i| roster.unit(i).is_empty()));
    }

    /// The ninth course name met is inert, and so is every zone of it;
    /// a later zone of an earlier course still runs.
    #[test]
    fn the_ninth_course_is_inert() {
        let names: Vec<String> = (0..9).map(|i| format!("course {i}")).collect();
        let mut generators: Vec<(&str, Generator)> = names
            .iter()
            .map(|name| (name.as_str(), zone(name)))
            .collect();
        generators.push(("again", zone("course 0")));
        let mut placements: Vec<Placement> = names.iter().map(|name| absolute(name)).collect();
        placements.push(absolute("course 8"));
        placements.push(absolute("again"));
        let record = record(generators, placements);
        let roster = PlayRoster::of(&record);
        assert_eq!(roster.courses().len(), MAX_COURSES_PER_WORLD);
        assert!((0..8).all(|i| roster.is_active(i, &[])));
        assert!(!roster.is_active(8, &[]), "the ninth name is inert");
        assert!(!roster.is_active(9, &[]), "and so is its second zone");
        assert!(
            roster.is_active(10, &[]),
            "an earlier course's later zone runs"
        );
    }

    #[test]
    fn the_hundred_and_twenty_first_collectible_is_inert() {
        let record = record(
            vec![("coin", token("gold"))],
            (0..=MAX_COLLECTIBLES_PER_WORLD)
                .map(|_| absolute("coin"))
                .collect(),
        );
        let roster = PlayRoster::of(&record);
        assert_eq!(roster.collectible_count(), MAX_COLLECTIBLES_PER_WORLD);
        assert!(roster.is_active(MAX_COLLECTIBLES_PER_WORLD - 1, &[]));
        assert!(!roster.is_active(MAX_COLLECTIBLES_PER_WORLD, &[]));
    }

    /// An area of the role `area`, with no course of its own.
    pub(crate) fn area() -> Generator {
        Generator::from_kind(GeneratorKind::Zone(ZoneParams {
            role: crate::pds::ZoneRole::Area,
            ..Default::default()
        }))
    }

    /// #2020: areas run, placed one by one, the first 64 met; they take no
    /// course's place, and an inert one takes no place of their own.
    #[test]
    fn the_sixty_fifth_area_is_inert() {
        let mut odd = area();
        if let GeneratorKind::Zone(params) = &mut odd.kind {
            params.shape = crate::pds::ZoneShape::Unknown;
        }
        let mut placements = vec![absolute("odd"), scatter("plate")];
        placements.extend((0..=MAX_AREAS_PER_WORLD).map(|_| absolute("plate")));
        let record = record(vec![("plate", area()), ("odd", odd)], placements);
        let roster = PlayRoster::of(&record);
        assert!(!roster.is_active(0, &[]), "an inert area");
        assert!(!roster.is_active(1, &[]), "a scattered area");
        assert_eq!(roster.area_count(), MAX_AREAS_PER_WORLD);
        assert!(roster.is_active(2, &[]));
        assert!(roster.is_active(MAX_AREAS_PER_WORLD + 1, &[]));
        assert!(!roster.is_active(MAX_AREAS_PER_WORLD + 2, &[]));
        assert!(roster.courses().is_empty(), "an area joins no course");
    }

    /// A piece below a node the dispatch does not spawn is no piece.
    #[test]
    fn a_piece_under_a_node_the_dispatch_skips_is_not_counted() {
        let mut unknown = Generator::from_kind(GeneratorKind::Unknown);
        unknown.children.push(token("gold"));
        let record = record(vec![("odd", unknown)], vec![absolute("odd")]);
        assert_eq!(PlayRoster::of(&record).collectible_count(), 0);
    }
}
