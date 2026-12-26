//! The room a place for a craft keeps round it (#1798, #1905, #1910): which
//! generators of a record are such places, and how wide their craft swings.

use crate::seeded::names::{LANDMARK, MAST, PAD};

/// The room the scatters keep round a place for a craft (#1798, #1905): a
/// helicopter's rotor round its pad, an airship swinging round its mast
/// ([`crate::catalogue::Craft::room`]), past the place's own ground, as its
/// siting keeps that room clear (`seeded_defaults::room::crafts`). Its water
/// clearance stays its own ground, the disc it snaps to and the water walks
/// it off: the mast's 3 m kept a tree's trunk out of its lattice and not
/// the tree's crown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CraftRoom {
    /// The ground its catalogue entry stands on (m, at scale 1), which a
    /// placement recording less clearance keeps all the same - a helipad
    /// placed by hand records none. `None` for a seeded place - a world's
    /// pad or mast, a settlement's own dock or landing pad - whose
    /// placement records the ground it stands on itself.
    ground: Option<f32>,
    /// Its craft's room past that ground (m).
    pub(crate) room: f32,
}

impl CraftRoom {
    /// The clearance the scatters keep round a placement recording
    /// `clearance`: its own, or its entry's ground where that is wider.
    pub(crate) fn clearance(&self, clearance: f32) -> f32 {
        self.ground
            .map_or(clearance, |ground| clearance.max(ground))
    }
}

/// The place for a craft `generator_ref` places in `record`, with the room
/// its craft takes (see [`CraftRoom`]), or none for anything else.
///
/// A seeded world's pad and mast by their names ([`PAD`], [`MAST`]) - the
/// cross-theme helipad and mooring mast and a theme's own (a space
/// outpost's landing pad, a steampunk airship dock) alike - exactly as
/// they always were. Any other placement by the catalogue entry its
/// generator is, where that entry serves a craft that takes room
/// ([`crate::catalogue::CatalogueEntry::serves`]): named by the entry's
/// slug, as a drop from the Catalogue names it (`helipad`, or `helipad_2`
/// beside another), or built as the entry builds it, whatever its name - a
/// renamed pad, or one dropped from an inventory.
///
/// A seeded settlement's own building ([`settlement_member`]) is such a
/// place where it stands on such an entry's prim (#1910,
/// [`craft_entry_stood_on`]): a steampunk settlement that is not poor can
/// stand an airship dock among its buildings and such a space outpost a
/// landing pad, and their world then sites no mast or pad of its own, so
/// that dock is where its airship swings. It was left out until then, trees standing in the
/// swing, so that no seeded world's scatters moved. Its tree is not the
/// one its entry builds - the seeder weathers it, scales it and, in a
/// world at odds, leans and fells its parts - so neither its name nor its
/// tree tells it, and the prim it stands on does. Its placement records
/// the ground it stands on at the size it is drawn, as a seeded pad's does.
pub(crate) fn craft_room(
    record: &crate::pds::RoomRecord,
    generator_ref: &str,
) -> Option<CraftRoom> {
    use crate::catalogue::Craft;
    let seeded = |craft: Craft| CraftRoom {
        ground: None,
        room: craft.room(),
    };
    match generator_ref {
        PAD => return Some(seeded(Craft::Helicopter)),
        MAST => return Some(seeded(Craft::Airship)),
        _ if settlement_member(generator_ref) => {
            return record
                .generators
                .get(generator_ref)
                .and_then(craft_entry_stood_on)
                .map(seeded);
        }
        _ => {}
    }
    let (craft, ground) = craft_entry_named(generator_ref).or_else(|| {
        record
            .generators
            .get(generator_ref)
            .and_then(craft_entry_built)
    })?;
    Some(CraftRoom {
        ground: Some(ground),
        room: craft.room(),
    })
}

/// [`craft_room`] once per generator for one pass over a record's
/// placements: a generator matched by its tree is written out to compare
/// (`craft_entry_built`), and a world can stand a thousand copies of one
/// generator, which the editor re-reads on every change of the record.
pub(crate) struct CraftRooms<'a> {
    record: &'a crate::pds::RoomRecord,
    known: std::collections::HashMap<&'a str, Option<CraftRoom>>,
}

/// Whether `generator_ref` names one of a seeded settlement's own members
/// (`seeded_defaults::room::build`): its landmarks (`landmark`,
/// `landmark_1`, ...), secondaries and props (`settlement_...`). An owner's
/// own generator under such a name is read as one, as [`craft_room`] tells
/// it.
fn settlement_member(generator_ref: &str) -> bool {
    generator_ref.starts_with(LANDMARK) || generator_ref.starts_with("settlement_")
}

/// The craft and the ground of the catalogue entry `name` names, where it
/// serves a craft that takes room: its slug, or its slug with the `_2`,
/// `_3`, ... a drop beside a different generator of that name is given, as
/// is every drop of a course gate after the first
/// (`ui::inventory::drop::choose_room_generator_key`).
fn craft_entry_named(name: &str) -> Option<(crate::catalogue::Craft, f32)> {
    let unsuffixed = name
        .rsplit_once('_')
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map(|(base, _)| base);
    [Some(name), unsuffixed]
        .into_iter()
        .flatten()
        .filter_map(crate::catalogue::by_slug)
        .find_map(|entry| {
            let craft = entry.serves().filter(|craft| craft.room() > 0.0)?;
            Some((craft, entry.footprint().clearance))
        })
}

/// A catalogue entry that serves a craft that takes room, as a generator is
/// told from it: by its whole tree ([`craft_entry_built`]) or by the prim
/// it stands on ([`craft_entry_stood_on`]).
struct CraftEntry {
    /// Its root's kind and how many children that has: what a generator is
    /// compared by before anything of it is written out.
    kind: std::mem::Discriminant<crate::pds::GeneratorKind>,
    children: usize,
    /// The tree it builds, as the wire writes it.
    tree: serde_json::Value,
    /// The prim it stands on ([`standing_prim`]).
    stands_on: serde_json::Value,
    craft: crate::catalogue::Craft,
    /// The ground it stands on (m, at scale 1).
    ground: f32,
}

/// Every [`CraftEntry`] of the catalogue, each one's tree built once.
fn craft_entries() -> &'static [CraftEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<CraftEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        crate::catalogue::items::ENTRIES
            .iter()
            .filter_map(|entry| {
                let craft = entry.serves().filter(|craft| craft.room() > 0.0)?;
                // Every such entry builds the same tree for every owner.
                let tree = entry.build("");
                Some(CraftEntry {
                    kind: std::mem::discriminant(&tree.kind),
                    children: tree.children.len(),
                    stands_on: standing_prim(&tree)?,
                    tree: serde_json::to_value(&tree).ok()?,
                    craft,
                    ground: entry.footprint().clearance,
                })
            })
            .collect()
    })
}

/// The craft and the ground of the catalogue entry that builds `generator`,
/// where it serves a craft that takes room: the same tree as the entry
/// builds it, compared as the wire writes it. One whose kind or count of
/// children differs is not written out to compare.
fn craft_entry_built(generator: &crate::pds::Generator) -> Option<(crate::catalogue::Craft, f32)> {
    let kind = std::mem::discriminant(&generator.kind);
    let mut written = None;
    craft_entries()
        .iter()
        .filter(|entry| entry.kind == kind && entry.children == generator.children.len())
        .find(|entry| {
            written
                .get_or_insert_with(|| serde_json::to_value(generator).ok())
                .as_ref()
                == Some(&entry.tree)
        })
        .map(|entry| (entry.craft, entry.ground))
}

/// The prim `generator` stands on, as the wire writes it: its root's own
/// kind - its shape alone - and nothing of its transform or of what stands
/// on it. What is not its shape is put back to what a bare primitive has:
/// every material of it, each face's own paint, how a texture is laid on
/// it and whether it is solid. Its dimensions and its torture are its
/// shape.
///
/// It is what a seeded settlement leaves of a member's entry
/// (`seeded_defaults::room::build`): the finish that weathers it by its
/// world's wealth and strife repaints every material, the ruin leans,
/// sinks, shrinks and fells the parts above and scatters rubble among
/// them, a calm world lights its hearths and its own scale is set on the
/// root's transform - and none of them reshapes the root's prim or takes it
/// away. Nor does an owner who repaints it afterwards, one face or all: a
/// face's override keeps its key on the wire once its material is the
/// default, so the faces go rather than their materials alone.
fn standing_prim(generator: &crate::pds::Generator) -> Option<serde_json::Value> {
    let mut kind = generator.kind.clone();
    for material in crate::pds::material_finish::node_materials_mut(&mut kind) {
        *material = Default::default();
    }
    if let Some(common) = kind.common_mut() {
        common.faces.clear();
        common.uv_mapping = None;
        common.solid = false;
    }
    serde_json::to_value(&kind).ok()
}

/// The craft of the catalogue entry a seeded settlement's member
/// `generator` was built from, where that entry serves a craft that takes
/// room (#1910): the entry that stands on the same prim ([`standing_prim`]).
/// One whose root is of another kind is not written out to compare.
///
/// The catalogue holds it to that (`tests::no_other_entry_stands_on_a_crafts_prim`):
/// no entry stands on the prim of one that serves another craft, or none.
fn craft_entry_stood_on(generator: &crate::pds::Generator) -> Option<crate::catalogue::Craft> {
    let kind = std::mem::discriminant(&generator.kind);
    let mut stands_on = None;
    craft_entries()
        .iter()
        .filter(|entry| entry.kind == kind)
        .find(|entry| {
            stands_on
                .get_or_insert_with(|| standing_prim(generator))
                .as_ref()
                == Some(&entry.stands_on)
        })
        .map(|entry| entry.craft)
}

impl<'a> CraftRooms<'a> {
    pub(crate) fn new(record: &'a crate::pds::RoomRecord) -> Self {
        Self {
            record,
            known: std::collections::HashMap::new(),
        }
    }

    /// The place for a craft `generator_ref` places, as [`craft_room`]
    /// answers it, resolved the first time this pass asks.
    pub(crate) fn of(&mut self, generator_ref: &'a str) -> Option<CraftRoom> {
        let record = self.record;
        *self
            .known
            .entry(generator_ref)
            .or_insert_with(|| craft_room(record, generator_ref))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// **No catalogue entry stands on the prim of one that serves another
    /// craft, or none** (#1910): a seeded settlement's dock or landing pad
    /// is told by the prim it stands on (`craft_entry_stood_on`), so an
    /// entry sharing that prim would be given the craft's room wherever a
    /// settlement stood it. An entry that fails this stands on another
    /// prim - a slab a hair another size will do - or the rule learns to
    /// tell the two apart.
    #[test]
    fn no_other_entry_stands_on_a_crafts_prim() {
        let crafts = craft_entries();
        assert_eq!(
            crafts.len(),
            4,
            "the helipad, the mooring mast, the airship dock and the landing pad"
        );
        let mut read = 0;
        for entry in crate::catalogue::items::ENTRIES {
            let tree = entry.build("");
            let serves = entry.serves().filter(|craft| craft.room() > 0.0);
            let stands_on = standing_prim(&tree).expect("a prim writes");
            for craft in crafts.iter().filter(|craft| craft.stands_on == stands_on) {
                assert_eq!(
                    serves,
                    Some(craft.craft),
                    "{} stands on the prim of a place for {:?}",
                    entry.slug(),
                    craft.craft
                );
            }
            assert_eq!(
                craft_entry_stood_on(&tree),
                serves,
                "{}: by the prim it stands on",
                entry.slug()
            );
            read += 1;
        }
        assert!(read > 200, "the premise: the catalogue, {read} entries");
    }

    /// **The prims a settlement's own dock and landing pad are told by, as
    /// [`standing_prim`] writes them** (#1910). A saved world's dock or
    /// landing pad is told by the prim it stood on the day it was seeded,
    /// against what its entry stands on today: reshape one of these roots
    /// and every world saved before loses that place's room, its scatters
    /// growing back into it. A change that fails here is a change to saved
    /// worlds - keep the root and reshape what stands on it, or teach
    /// `craft_entry_stood_on` the root that was. Only their shape is among
    /// them: the rule puts a root's paint back to the default, which the
    /// wire does not write, and reads both as not solid, which they are.
    ///
    /// The helipad and the mooring mast are not pinned. No settlement
    /// stands a port's entry, a world's own pad and mast are told by their
    /// names, and one placed by hand by its entry's name or its whole tree:
    /// their roots are free to change, as long as no other entry stands on
    /// them (`no_other_entry_stands_on_a_crafts_prim`).
    #[test]
    fn the_prims_a_settlements_crafts_place_stands_on_are_pinned() {
        use serde_json::json;
        let pinned = [
            (
                "airship_dock",
                json!({"$type": "network.symbios.gen.cuboid",
                       "size": [32000, 6000, 32000], "solid": false}),
            ),
            (
                "landing_pad",
                json!({"$type": "network.symbios.gen.cylinder", "radius": 60000,
                       "height": 3000, "resolution": 28, "solid": false}),
            ),
        ];
        for (slug, prim) in &pinned {
            let entry = crate::catalogue::by_slug(slug).expect("the slug resolves");
            assert_eq!(
                standing_prim(&entry.build("")).as_ref(),
                Some(prim),
                "{slug}"
            );
            assert!(
                entry.build("").kind.common().is_some_and(|root| root.solid),
                "{slug}: its root is solid, read as not"
            );
        }
        // Every other place for a craft is a port's, which no settlement
        // stands: one a settlement can stand is pinned above.
        let mut ports = Vec::new();
        for entry in crate::catalogue::items::ENTRIES {
            let serves = entry.serves().filter(|craft| craft.room() > 0.0);
            if serves.is_none() || pinned.iter().any(|(slug, _)| *slug == entry.slug()) {
                continue;
            }
            assert_eq!(
                entry.role(),
                crate::catalogue::StructureRole::Port,
                "{}: a settlement can stand it, so its root is pinned here",
                entry.slug()
            );
            ports.push(entry.slug());
        }
        ports.sort_unstable();
        assert_eq!(ports, ["helipad", "mooring_mast"], "the premise: the ports");
    }

    /// The generator name the seeder wires each building of `plan` under
    /// (`seeded_defaults::room::build`), with the catalogue entry it was
    /// built from: a cluster's landmark, its secondaries and its props, a
    /// prop slug sharing one generator.
    pub(crate) fn settlement_names(
        plan: &crate::seeded_defaults::SettlementPlan,
    ) -> Vec<(String, &'static str)> {
        let mut names = Vec::new();
        for (ci, cluster) in plan.clusters.iter().enumerate() {
            if let Some(landmark) = &cluster.landmark {
                let name = match ci {
                    0 => "landmark".to_string(),
                    _ => format!("landmark_{ci}"),
                };
                names.push((name, landmark.slug));
            }
            for (i, member) in cluster.secondaries.iter().enumerate() {
                let name = match ci {
                    0 => format!("settlement_secondary_{i}"),
                    _ => format!("settlement_c{ci}_secondary_{i}"),
                };
                names.push((name, member.slug));
            }
            for member in &cluster.props {
                names.push((format!("settlement_prop_{}", member.slug), member.slug));
            }
        }
        names.sort();
        names.dedup();
        names
    }

    /// **A seeded world's places for a craft are its pad, its mast and its
    /// settlement's own dock or landing pad, and nothing else** (#1905,
    /// #1910), on 128 seeds and against what the seeder stood there: each
    /// world is built with the settlement its build wired
    /// (`build_room_planned`), and a building of it is a craft's place
    /// exactly where the entry it was built from serves a craft that takes
    /// room - with that craft's room, whatever its world's wealth and strife
    /// made of its tree. Nothing else a seeded world stands is one. (Until
    /// #1910 a settlement's own were left out by their names: no seeded
    /// world's scatters moved.)
    #[test]
    fn a_seeded_worlds_crafts_places_are_its_pad_its_mast_and_its_settlements_own() {
        let (mut pads, mut masts, mut buildings) = (0, 0, 0);
        let mut own = std::collections::BTreeMap::<String, Vec<u64>>::new();
        for seed in 0u64..128 {
            let berlin = crate::seeded::RegionSource::for_seed(seed).berlin_square();
            let (record, plan) = crate::seeded_defaults::room::build::build_room_planned(
                seed,
                &format!("did:render:{seed}"),
                berlin,
            );
            // A square of Berlin is its own settlement: nothing of a plan
            // is wired there.
            let names = match berlin {
                Some(_) => Vec::new(),
                None => settlement_names(&plan),
            };
            for (name, slug) in &names {
                assert!(
                    record.generators.contains_key(name),
                    "seed {seed}: the plan's {name} ({slug}) is not in the record"
                );
                let entry = crate::catalogue::by_slug(slug).expect("a settlement slug resolves");
                let serves = entry.serves().filter(|craft| craft.room() > 0.0);
                let told = craft_room(&record, name);
                assert_eq!(
                    told.map(|craft| craft.room),
                    serves.map(crate::catalogue::Craft::room),
                    "seed {seed}: {name}, built from {slug}"
                );
                assert!(
                    told.is_none_or(|craft| craft.ground.is_none()),
                    "seed {seed}: {name} keeps the ground its placement records"
                );
                buildings += 1;
                if told.is_some() {
                    own.entry(slug.to_string()).or_default().push(seed);
                }
            }
            for placement in &record.placements {
                let crate::pds::Placement::Absolute { generator_ref, .. } = placement else {
                    continue;
                };
                let craft = craft_room(&record, generator_ref);
                match generator_ref.as_str() {
                    PAD => pads += usize::from(craft.is_some()),
                    MAST => masts += usize::from(craft.is_some()),
                    other if names.iter().any(|(name, _)| name == other) => {}
                    other => assert!(craft.is_none(), "seed {seed}: {other} is a craft's place"),
                }
            }
        }
        assert!(pads > 0 && masts > 0, "the premise: seeded pads and masts");
        assert!(buildings > 500, "the premise: settlements, {buildings}");
        assert_eq!(
            own.keys().map(String::as_str).collect::<Vec<_>>(),
            ["airship_dock", "landing_pad"],
            "the premise: a settlement's own dock and landing pad, {own:?}"
        );
    }

    /// **A settlement's own dock or pad is told at every wealth and strife**
    /// (#1910): each entry that serves a craft that takes room, built as
    /// the seeder builds a settlement's member of it - weathered, ruined,
    /// its hearths lit, scaled - and read back off the wire as a seeded
    /// world is, keeps its craft's room under a member's name; and a
    /// building that serves none, built the same way, keeps none. The
    /// seeder's own function builds them, so a step it gains that reshaped
    /// a member's root would fail here.
    #[test]
    fn a_settlements_own_crafts_place_is_told_however_its_world_finished_it() {
        let member = |slug: &'static str, scale: f32, grammar_seed: u64| {
            crate::seeded_defaults::SettlementMember {
                slug,
                offset: [0.0, 0.0],
                yaw_rad: 0.0,
                scale,
                grammar_seed,
                clearance: 8.0 * scale,
            }
        };
        let mut record = crate::seeded_defaults::build_room_for_did("");
        record.generators.clear();
        record.placements.clear();
        let mut told =
            |slug: &'static str, prosperity: f32, escalation: f32, scale: f32, seed: u64| {
                let built = crate::seeded_defaults::room::build::build_member_generator(
                    &member(slug, scale, seed),
                    "did:plc:owner",
                    prosperity,
                    escalation,
                )
                .expect("the slug resolves");
                // On the wire's grid, as a seeded world hands it on (#1704).
                let built = crate::pds::read_back(&built).expect("the generator writes");
                let names = ["landmark_1", "settlement_c2_secondary_0"];
                for name in names {
                    record.generators.insert(name.into(), built.clone());
                }
                let rooms = names.map(|name| craft_room(&record, name).map(|craft| craft.room));
                assert_eq!(
                    rooms[0], rooms[1],
                    "{slug}: a landmark and a secondary alike"
                );
                rooms[0]
            };
        let mut finishes = 0;
        for prosperity in [0.0, 0.5, 0.8, 1.0] {
            // Calm, tense and at conflict.
            for escalation in [0.0, 0.5, 1.0] {
                for scale in [0.57, 1.0, 1.45] {
                    for seed in 0u64..6 {
                        for (slug, room) in [
                            ("airship_dock", 14.0),
                            ("landing_pad", 6.0),
                            ("helipad", 6.0),
                            ("mooring_mast", 14.0),
                        ] {
                            assert_eq!(
                                told(slug, prosperity, escalation, scale, seed),
                                Some(room),
                                "{slug} at wealth {prosperity}, strife {escalation}, \
                                 scale {scale}, seed {seed}"
                            );
                        }
                        // Two steampunk buildings and a space outpost's
                        // that serve no craft.
                        for slug in ["cog_tower", "foundry", "habitat_dome"] {
                            assert_eq!(
                                told(slug, prosperity, escalation, scale, seed),
                                None,
                                "{slug} is no craft's place"
                            );
                        }
                        finishes += 1;
                    }
                }
            }
        }
        assert_eq!(finishes, 216);
    }

    /// **A dock's or a pad's root is told by its shape and not by its
    /// paint** (#1910): a settlement's own keeps its craft's room with one
    /// face of its root repainted, a texture laid on it another way, its
    /// collider taken away or its material changed - a face's override
    /// stays on the wire once its material is the default, and read as
    /// part of the prim it took the room from a dock whose owner painted
    /// its base. Reshaped - another size, or twisted - it is a building
    /// like any other.
    #[test]
    fn a_crafts_prim_is_told_by_its_shape_and_not_by_its_paint() {
        use crate::pds::generator::{FaceKey, FaceOverride, UvMapping};
        use crate::pds::{Fp, GeneratorKind, PrimCommon};
        type Edit = fn(&mut GeneratorKind);
        fn common(kind: &mut GeneratorKind) -> &mut PrimCommon {
            kind.common_mut().expect("a primitive root")
        }
        let name = "settlement_secondary_0";
        let kept: [(&str, Edit); 5] = [
            ("as its entry builds it", |_| {}),
            ("one face repainted", |kind| {
                common(kind).faces.push(FaceOverride {
                    face: FaceKey::Top,
                    material: crate::pds::SovereignMaterialSettings {
                        roughness: Fp(0.9),
                        ..Default::default()
                    },
                    uv_mapping: None,
                });
            }),
            ("its texture laid another way", |kind| {
                let other = [UvMapping::Fit, UvMapping::Box]
                    .into_iter()
                    .find(|mapping| Some(*mapping) != kind.uv_mapping())
                    .expect("two projections");
                common(kind).uv_mapping = Some(other);
            }),
            ("not solid", |kind| common(kind).solid = false),
            ("repainted whole", |kind| {
                common(kind).material.roughness = Fp(0.9);
            }),
        ];
        let reshaped: [(&str, Edit); 2] = [
            ("another size", |kind| match kind {
                GeneratorKind::Cuboid { size, .. } => size.0[1] += 0.5,
                GeneratorKind::Cylinder { height, .. } => height.0 += 0.5,
                other => panic!("neither a slab nor a drum: {other:?}"),
            }),
            ("twisted", |kind| common(kind).torture.twist = Fp(0.5)),
        ];
        for slug in ["airship_dock", "landing_pad"] {
            let entry = crate::catalogue::by_slug(slug).expect("the slug resolves");
            let room = entry.serves().map(crate::catalogue::Craft::room);
            let told = |edit: Edit| {
                let mut generator = entry.build("");
                edit(&mut generator.kind);
                let mut record = crate::seeded_defaults::build_room_for_did("");
                record.generators.insert(name.into(), generator);
                craft_room(&record, name).map(|craft| craft.room)
            };
            for (what, edit) in kept {
                assert_eq!(told(edit), room, "{slug}, {what}");
            }
            for (what, edit) in reshaped {
                assert_eq!(told(edit), None, "{slug}, {what}");
            }
        }
    }
}
