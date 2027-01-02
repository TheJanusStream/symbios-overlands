//! What every redrawn item of the catalogue keeps (#972, #1575).
//!
//! The catalogue was overhauled one item at a time from October 2026, and
//! every theme's set was drawn anew as one from 2026-12-22 (the owner's
//! order; #972 holds the rhythm and the lessons). This module holds:
//!
//! - **Checks every overhauled item passes**, called from its own guard
//!   tests: [`assert_no_z_fighting`] (#1440: 187 of 395 entries drew faces
//!   in one place when it was filed) and [`assert_nothing_floats`] (#1571's
//!   class of defect; [`assert_nothing_floats_but`] for an item meant to
//!   float).
//! - **Checks a redrawn set passes as one**: `RedrawnSet`, whose tests
//!   `redrawn_set_tests!` writes into the theme's own `tests.rs`.
//! - **The texture arrivals** (the owner's addition): [`TEXTURE_ARRIVALS`]
//!   lists every upstream generator by when it arrived, so whoever draws an
//!   item again can see which arrived since its materials were chosen and
//!   ask of each whether it fits better. A generator symbios-texture adds
//!   fails a test here until it is recorded, so the list keeps up.
//!
//! `catalogue_census` (ignored; run it by name) prints every entry's
//! z-fighting, free parts, owed solids and textures, for choosing what to
//! draw next:
//!
//! ```text
//! cargo test --profile test-release --lib catalogue_census -- --ignored --nocapture
//! ```

use super::ENTRIES;
use crate::pds::{Generator, GeneratorKind};

/// An overhauled item draws no faces in one place (#1440, folded into #972):
/// the agent's full z-fighting check (#1436) over `generator` - the real
/// mesher, composed transforms, each shape grammar's terminals, faces that
/// face each other or lie buried left out - with no clock. It supersedes
/// [`assert_no_coplanar_faces`](super::util::assert_no_coplanar_faces) in
/// an overhaul's guards: that one reads only axis-aligned whole faces placed
/// by translation, and items that pass it can fail this.
///
/// The check lives in the agent client, which builds on unix only; on any
/// other host this asserts nothing.
pub(in crate::items) fn assert_no_z_fighting(generator: &Generator, slug: &str) {
    #[cfg(unix)]
    {
        let pairs = crate::faults::overlap::coplanar_overlap_lines(generator);
        assert!(
            pairs.is_empty(),
            "{slug}: {} pair(s) of pieces draw faces in one place where they can be seen \
             (z-fighting, #1440). Sink one into the other or stand it proud:\n  {}",
            pairs.len(),
            pairs.join("\n  ")
        );
    }
    #[cfg(not(unix))]
    let _ = (generator, slug);
}

/// Nothing of an overhauled item floats free of it (#1571's class of defect,
/// folded into #972): the floating report's class a for the item as built,
/// standing on its own ground plane - every part is in a group of touching
/// parts that reaches the ground, or, where no part does, the first part's
/// group. A part resting on an L-system or a sign reads as free, since
/// neither is meshed for the check. A shelf of goods or a strip light hung
/// inside a shell with nothing holding it is a float too (lessons 27 and
/// 33): give it the bracket or the hangers that state what carries it.
pub(in crate::items) fn assert_nothing_floats(generator: &Generator, slug: &str) {
    assert_nothing_floats_but(generator, slug, &[]);
}

/// [`assert_nothing_floats`], but the parts under `meant` may float: each a
/// node path as the failure names it (`children[..]`), for an item whose
/// idea is that it floats - a levitating stone, a hologram. Say beside each
/// why. A path that no longer floats fails, so an exception cannot outlive
/// the reason for it.
pub(in crate::items) fn assert_nothing_floats_but(
    generator: &Generator,
    slug: &str,
    meant: &[&[usize]],
) {
    let free = crate::faults::loose::free_parts(generator);
    let unmeant: Vec<&str> = free
        .iter()
        .filter(|(path, _)| !meant.iter().any(|m| path.starts_with(m)))
        .map(|(_, line)| line.as_str())
        .collect();
    assert!(
        unmeant.is_empty(),
        "{slug}: {} part(s) float free of the body (#1571's class of defect): each touches \
         nothing the item stands by - rest it on a part, or reach it to the ground:\n  {}",
        unmeant.len(),
        unmeant.join("\n  ")
    );
    for m in meant {
        assert!(
            free.iter().any(|(path, _)| path.starts_with(m)),
            "{slug}: children{m:?} is listed as meant to float, but nothing under it floats \
             - drop it from the list"
        );
    }
}

/// A theme's set, redrawn as one (#972): what each of its pieces keeps,
/// checked over the whole set at once. Its street buildings are not named
/// here; [`street`](super::street) checks them.
///
/// [`redrawn_set_tests!`] makes the tests.
#[cfg(test)]
pub(in crate::items) struct RedrawnSet {
    /// Every built piece of the set, its gate, its monument and the family
    /// pieces drawn with it.
    pub pieces: &'static [&'static dyn super::CatalogueEntry],
    /// Pieces that reach past their plot on purpose, and by how many metres:
    /// a causeway, a pier. Say beside each why.
    pub reaching: &'static [(&'static str, f32)],
    /// Parts that float on purpose, by slug, each a node path as
    /// [`assert_nothing_floats_but`] names it. Say beside each why.
    pub floating: &'static [(&'static str, &'static [&'static [usize]])],
}

#[cfg(test)]
impl RedrawnSet {
    /// `check` on every piece: all that fail it are named, not only the
    /// first.
    fn on_every_piece(&self, check: impl Fn(&dyn super::CatalogueEntry, &Generator)) {
        let failed: Vec<&str> = self
            .pieces
            .iter()
            .filter(|entry| {
                let tree = entry.build("did:plc:test");
                let held = std::panic::AssertUnwindSafe(|| check(**entry, &tree));
                std::panic::catch_unwind(held).is_err()
            })
            .map(|entry| entry.slug())
            .collect();
        assert!(failed.is_empty(), "see above: {}", failed.join(", "));
    }

    /// Every piece is as authored after the sanitiser has read it: no spine
    /// past its 16 stations, none thinner than its thinnest, no mesh too
    /// fine.
    pub fn survives_the_sanitiser(&self) {
        self.on_every_piece(|entry, tree| super::util::assert_sanitize_stable(tree, entry.slug()));
    }

    /// No faces drawn in one place, nothing that hangs in the air, no tilted
    /// part with children of its own.
    pub fn stands_whole(&self) {
        self.on_every_piece(|entry, tree| {
            super::util::assert_no_tilted_parents(tree, entry.slug());
            assert_no_z_fighting(tree, entry.slug());
            let meant = self.floating.iter().find(|(slug, _)| *slug == entry.slug());
            assert_nothing_floats_but(tree, entry.slug(), meant.map_or(&[], |(_, paths)| paths));
        });
    }

    /// Every grammar of a piece derives and draws something. One that does
    /// not draws nothing at all, in the world as in a picture, and no other
    /// check says so: a stack of crab traps was three floats and a gull for
    /// two builds before anybody missed it.
    pub fn draws_all_it_holds(&self) {
        fn walk(slug: &str, node: &Generator) {
            if let Some(def) = node.kind.shape_def()
                && let Err(why) = def.derive()
            {
                panic!("{slug}: a grammar draws nothing: {}", why.message());
            }
            for child in &node.children {
                walk(slug, child);
            }
        }
        self.on_every_piece(|entry, tree| walk(entry.slug(), tree));
    }

    /// A piece's record holds inside the budget a publish keeps it to, in a
    /// calm world and at both ends of what a room's fortunes do to its
    /// materials, and leaves room for what a world adds to it: its accent in
    /// the colours, its site's own footing. A palace that filled the budget
    /// to the brim stood over it in one seeded world of two hundred.
    pub fn fits_its_record(&self) {
        use crate::pds::record_size::{SOFT_RECORD_BUDGET_BYTES, serialized_record_bytes};
        const WORLD_ADDS: usize = 2 * 1024;
        const ROOM: usize = SOFT_RECORD_BUDGET_BYTES - WORLD_ADDS;
        self.on_every_piece(|entry, tree| {
            for [prosperity, escalation] in [[0.5, 0.0], [0.0, 1.0], [1.0, 1.0], [0.0, 0.5]] {
                let mut worn = tree.clone();
                crate::pds::material_finish::apply_socio_finish(&mut worn, prosperity, escalation);
                crate::pds::ruin::apply_ruin_level(&mut worn, escalation, 7, entry.ruin_bounds());
                let bytes = serialized_record_bytes(&worn).expect("serialises");
                assert!(
                    bytes <= ROOM,
                    "{} at {prosperity}/{escalation}: {bytes} B, over the {ROOM} B a piece may take",
                    entry.slug()
                );
            }
        });
    }

    /// A piece stays on its own plot: nothing solid reaches past the circle
    /// the settlement keeps round it.
    pub fn keeps_to_its_plot(&self) {
        self.on_every_piece(|entry, tree| {
            let past = self.reaching.iter().find(|(slug, _)| *slug == entry.slug());
            let clearance = entry.footprint().clearance + past.map_or(0.0, |(_, metres)| *metres);
            for part in super::util::placed(tree) {
                if matches!(part.node.kind, GeneratorKind::Gateway { .. }) {
                    continue;
                }
                let Some(reach) = solid_reach(&part) else {
                    continue;
                };
                assert!(
                    reach <= clearance + 0.3,
                    "{}: a solid part reaches {reach} m, past its {clearance} m",
                    entry.slug()
                );
            }
        });
    }

    /// What spins or sways has no collider, and neither has anything that
    /// hangs from it: a visitor would meet a shape that is not where it is
    /// drawn.
    pub fn moves_nothing_solid(&self) {
        fn walk<'a>(node: &'a Generator, visit: &mut impl FnMut(&'a Generator)) {
            visit(node);
            for child in &node.children {
                walk(child, visit);
            }
        }
        self.on_every_piece(|entry, tree| {
            walk(tree, &mut |node| {
                if node.swell.is_none() && node.spin.is_none() {
                    return;
                }
                walk(node, &mut |part| {
                    assert!(
                        part.kind.common().is_none_or(|c| !c.solid),
                        "{}: a solid part moves",
                        entry.slug()
                    );
                });
            });
        });
    }
}

/// How far over the ground from the piece's middle what is solid of `part`
/// reaches, square to the axes, be it a block of its own or the solid boxes of
/// a drawing; `None` where nothing of it is solid.
#[cfg(test)]
fn solid_reach(part: &super::util::Placed) -> Option<f32> {
    let across = |at: bevy::math::Vec3| at.x.abs().max(at.z.abs());
    if let Some(def) = part.node.kind.shape_def() {
        let model = def.derive();
        let model = model.unwrap_or_else(|_| panic!("a drawing derives"));
        let firm = |one: &&symbios_shape::Terminal| def.solid_meshes.contains(&one.mesh_id);
        let corners = model.terminals.iter().filter(firm).flat_map(|one| {
            let of = def.bake(one).transform;
            (0..8).map(move |i| {
                let side = |bit: usize| (i >> bit & 1) as f32 - 0.5;
                of.transform_point(bevy::math::Vec3::new(side(0), side(1), side(2)))
            })
        });
        return corners
            .map(|corner| across(part.world.transform_point(corner)))
            .reduce(f32::max);
    }
    let drawn = part.drawn.as_ref()?;
    let solid = part.node.kind.common().is_some_and(|common| common.solid);
    solid.then(|| across(drawn.min).max(across(drawn.max)))
}

/// The tests of a [`RedrawnSet`], one for each thing its pieces keep.
#[cfg(test)]
macro_rules! redrawn_set_tests {
    ($set:expr) => {
        #[test]
        fn every_piece_survives_the_sanitiser() {
            $set.survives_the_sanitiser();
        }

        #[test]
        fn every_piece_stands_whole() {
            $set.stands_whole();
        }

        #[test]
        fn every_drawing_draws() {
            $set.draws_all_it_holds();
        }

        #[test]
        fn every_piece_fits_its_record() {
            $set.fits_its_record();
        }

        #[test]
        fn nothing_solid_leaves_its_plot() {
            $set.keeps_to_its_plot();
        }

        #[test]
        fn nothing_that_moves_is_solid() {
            $set.moves_nothing_solid();
        }
    };
}
#[cfg(test)]
pub(in crate::items) use redrawn_set_tests;

/// Every texture generator symbios-texture offers, by the release it
/// arrived in. An overhaul's texture refresh lists the item's materials
/// (`render --catalogue <slug> --dump`, or the census) and asks, for each
/// generator that arrived after the item's materials were chosen, whether
/// it fits better than what the item wears. When symbios-texture adds a
/// generator, `every_upstream_generator_has_an_arrival` fails until it is
/// recorded here under its release.
pub(in crate::items) const TEXTURE_ARRIVALS: &[(&str, &[&str])] = &[
    (
        "0.1.0, 2026-06-25 (the first release)",
        &[
            "Ashlar",
            "Asphalt",
            "Bark",
            "Brick",
            "ChainLink",
            "Cobblestone",
            "Concrete",
            "Corrugated",
            "Encaustic",
            "Fabric",
            "Flame",
            "Flower",
            "Ground",
            "Ice",
            "IronGrille",
            "Lava",
            "Leaf",
            "LeafSprite",
            "LogEnd",
            "Marble",
            "Metal",
            "Pavers",
            "Petal",
            "Plank",
            "Puff",
            "Ring",
            "Rock",
            "Sand",
            "Shard",
            "Shingle",
            "Snow",
            "Snowflake",
            "SoftDisc",
            "Spark",
            "StainedGlass",
            "Stucco",
            "Thatch",
            "Twig",
            "Wainscoting",
            "Window",
        ],
    ),
    (
        "0.1.x, 2026-07-21 (vegetation)",
        &[
            "CactusSkin",
            "Frond",
            "GrassTuft",
            "Broadleaf",
            "Lichen",
            "Moss",
            "Needle",
            "Reed",
        ],
    ),
    (
        "0.2.0, 2026-07-28",
        &[
            "CrackedEarth",
            "ForestFloor",
            "Gravel",
            "Enamel",
            "Obsidian",
            "Chitin",
            "SolarPanel",
            "Parquet",
            "Truchet",
        ],
    ),
    (
        "0.8.0, 2026-10-07 (#1574)",
        &["RoofTile", "LogWall", "DryStone", "Fur"],
    ),
];

/// A box on the ground at the origin, `size` metres, carrying `child`
/// placed at `at` in its frame - the two guards' fixtures.
fn box_with(size: [f32; 3], child: Option<([f32; 3], [f32; 3])>) -> Generator {
    use super::util::{cuboid_tapered, id_quat, prim};
    use crate::pds::SovereignMaterialSettings;
    let mut root = prim(
        cuboid_tapered(size, 0.0, SovereignMaterialSettings::default()),
        [0.0, size[1] * 0.5, 0.0],
        id_quat(),
    );
    if let Some((child_size, at)) = child {
        root.children.push(prim(
            cuboid_tapered(child_size, 0.0, SovereignMaterialSettings::default()),
            at,
            id_quat(),
        ));
    }
    root
}

/// The z-fighting guard bites: a box sunk into a bigger one with its top
/// flush with the bigger one's top shares a square metre of face with it.
#[cfg(unix)]
#[test]
#[should_panic(expected = "z-fighting")]
fn the_z_fighting_guard_names_a_top_flush_with_its_host() {
    assert_no_z_fighting(
        &box_with([2.0, 1.0, 2.0], Some(([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]))),
        "flush",
    );
}

/// And passes the fix: the same box standing 5 cm proud.
#[test]
fn the_z_fighting_guard_passes_a_top_standing_proud() {
    assert_no_z_fighting(
        &box_with([2.0, 1.0, 2.0], Some(([1.0, 1.0, 1.0], [0.0, 0.05, 0.0]))),
        "proud",
    );
}

/// The floating guard bites: a small box hung over a block, touching
/// nothing, is free of the body that stands on the ground.
#[test]
#[should_panic(expected = "float free")]
fn the_floating_guard_names_a_box_in_the_air() {
    assert_nothing_floats(
        &box_with([1.0, 1.0, 1.0], Some(([0.5, 0.5, 0.5], [0.0, 2.0, 0.0]))),
        "hung",
    );
}

/// A part meant to float may - and an exception for a part that no longer
/// floats is refused, so the list cannot outlive its reason.
#[test]
fn the_floating_guard_lets_a_meant_float_be_and_refuses_a_stale_one() {
    assert_nothing_floats_but(
        &box_with([1.0, 1.0, 1.0], Some(([0.5, 0.5, 0.5], [0.0, 2.0, 0.0]))),
        "levitating",
        &[&[0]],
    );
    let stale = std::panic::catch_unwind(|| {
        assert_nothing_floats_but(
            &box_with([1.0, 1.0, 1.0], Some(([0.5, 0.5, 0.5], [0.0, 0.75, 0.0]))),
            "landed",
            &[&[0]],
        );
    });
    assert!(stale.is_err(), "a stale exception is refused");
}

/// And passes the fix: the same box resting on the block's top.
#[test]
fn the_floating_guard_passes_a_box_resting_on_another() {
    assert_nothing_floats(
        &box_with([1.0, 1.0, 1.0], Some(([0.5, 0.5, 0.5], [0.0, 0.75, 0.0]))),
        "resting",
    );
}

/// How many Shape nodes under `node` list no `solid_meshes`.
fn shapes_without_solids(node: &Generator) -> usize {
    let here = usize::from(matches!(
        &node.kind,
        GeneratorKind::Shape { solid_meshes, .. } if solid_meshes.is_empty()
    ));
    here + node
        .children
        .iter()
        .map(shapes_without_solids)
        .sum::<usize>()
}

/// A grammar entry lists its solid meshes: one that lists none is a building
/// a visitor walks through above its footing (#1572). The field's own doc
/// says how each terminal collides; a real opening, such as an arch one can
/// walk through, is left off the list.
#[test]
fn grammar_entries_list_their_solid_meshes() {
    let walk_through: Vec<&str> = ENTRIES
        .iter()
        .filter(|entry| shapes_without_solids(&entry.build("did:test:overhaul")) > 0)
        .map(|entry| entry.slug())
        .collect();
    assert!(
        walk_through.is_empty(),
        "grammar entries with a Shape node listing no solid_meshes (a visitor walks through \
         them above the footing, #1572): list its walls and roofs: {walk_through:?}"
    );
}

/// Every generator symbios-texture offers has its arrival recorded, once,
/// and nothing is recorded that upstream does not offer.
#[test]
fn every_upstream_generator_has_an_arrival() {
    macro_rules! variants {
        ($( ($variant:ident, $module:ident, $config:ty, $generator:ty, $kind:ident) ),+ $(,)?) => {
            [$(stringify!($variant)),+]
        };
    }
    let upstream: Vec<&str> = symbios_texture::for_each_generator!(variants).to_vec();
    let recorded: Vec<&str> = TEXTURE_ARRIVALS
        .iter()
        .flat_map(|(_, names)| names.iter().copied())
        .collect();
    let unrecorded: Vec<&str> = upstream
        .iter()
        .filter(|v| !recorded.contains(v))
        .copied()
        .collect();
    assert!(
        unrecorded.is_empty(),
        "symbios-texture offers generators TEXTURE_ARRIVALS has not recorded - add them to \
         TEXTURE_ARRIVALS under the release that brought them, so the next overhaul's texture \
         refresh considers them: {unrecorded:?}"
    );
    let unknown: Vec<&str> = recorded
        .iter()
        .filter(|r| !upstream.contains(r))
        .copied()
        .collect();
    assert!(
        unknown.is_empty(),
        "TEXTURE_ARRIVALS records generators upstream does not offer: {unknown:?}"
    );
    let mut once = recorded.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(once.len(), recorded.len(), "a generator recorded twice");
}

/// Every entry's z-fighting pairs, free parts, owed solids and textures, one
/// Markdown row each: for choosing the next item to name and for redrawing
/// the picture once items have moved. Run it by name (see the module doc);
/// the z-fighting column needs the agent's check, so it is unix-only. With
/// `CENSUS_SLUGS=a,b` it also prints, for each entry named, every pair and
/// every free part as the guards would name them - an overhaul's first look
/// at what its item owes.
#[cfg(unix)]
#[test]
#[ignore = "a census of every catalogue entry, run on demand"]
fn catalogue_census() {
    println!("| slug | z-fighting pairs (m2) | free parts | owes solids | textures |");
    println!("|---|---|---|---|---|");
    let (mut fighting, mut floating, mut owing) = (0, 0, 0);
    for entry in ENTRIES {
        let built = entry.build("did:test:overhaul");
        let pairs = crate::faults::overlap::coplanar_overlap_lines(&built);
        let area: f32 = pairs
            .iter()
            .filter_map(|line| line.split(' ').next()?.parse::<f32>().ok())
            .sum();
        let free = crate::faults::loose::free_parts(&built).len();
        let owes = shapes_without_solids(&built) > 0;
        let mut textures = std::collections::BTreeSet::new();
        let mut tree = built.clone();
        let mut stack = vec![&mut tree];
        while let Some(node) = stack.pop() {
            for material in crate::pds::material_finish::node_materials_mut(&mut node.kind) {
                textures.insert(material.texture.label());
            }
            stack.extend(node.children.iter_mut());
        }
        fighting += usize::from(!pairs.is_empty());
        floating += usize::from(free > 0);
        owing += usize::from(owes);
        println!(
            "| {} | {} ({area:.1}) | {free} | {} | {} |",
            entry.slug(),
            pairs.len(),
            if owes { "yes" } else { "" },
            textures.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    println!(
        "\n{} entries: {fighting} draw faces in one place, {floating} have parts that float \
         free, {owing} owe solid meshes",
        ENTRIES.len()
    );
    for slug in std::env::var("CENSUS_SLUGS").unwrap_or_default().split(',') {
        let Some(entry) = ENTRIES.iter().find(|e| e.slug() == slug.trim()) else {
            continue;
        };
        let built = entry.build("did:test:overhaul");
        println!("\n## {}", entry.slug());
        for line in crate::faults::overlap::coplanar_overlap_lines(&built) {
            println!("z-fighting: {line}");
        }
        for (_, line) in crate::faults::loose::free_parts(&built) {
            println!("free: {line}");
        }
    }
}
