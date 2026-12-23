//! What the night market's pieces keep: the set's own rules, and what the
//! five great buildings owe the lots and the settlements they stand in.

use super::*;
use crate::catalogue::CatalogueEntry;
use crate::catalogue::items::overhaul::{RedrawnSet, redrawn_set_tests};
use crate::catalogue::items::util::placed;
use crate::pds::{Generator, GeneratorKind, SovereignAudioConfig};

const SET: RedrawnSet = RedrawnSet {
    pieces: &[
        &neon_megatower::NeonMegatower,
        &data_spire::DataSpire,
        &arcade_block::ArcadeBlock,
        &holo_billboard::HoloBillboard,
        &parking_stack::ParkingStack,
        &neon_dock::NeonDock,
        &scrap_shanty::ScrapShanty,
        &container_stack::ContainerStack,
        &tarp_shelter::TarpShelter,
        &cable_arch::CableArch,
        &drone_perch::DronePerch,
        &neon_kiosk::NeonKiosk,
        &busted_terminal::BustedTerminal,
        &ewaste_pile::EwastePile,
        &gateway::CyberpunkGateway,
        &monument::CyberpunkMonument,
    ],
    reaching: &[],
    // The whale is a drawing of light in the air.
    floating: &[("holo_billboard", &[&[1]])],
};
redrawn_set_tests!(SET);

/// Whether anything of `built` glows, its grammars' coats counted.
fn lit(built: &Generator) -> bool {
    placed(built).iter().any(|part| match &part.node.kind {
        GeneratorKind::Shape { materials, .. } => materials
            .values()
            .any(|coat| coat.emission_strength.0 > 1.0),
        kind => kind
            .material()
            .is_some_and(|coat| coat.emission_strength.0 > 1.0),
    })
}

/// No piece of the night market goes dark, least of all the poor quarter's:
/// a fought-over world has to have something of it to put out.
#[test]
fn every_piece_keeps_its_glow() {
    for piece in SET.pieces {
        assert!(lit(&piece.build("")), "{} is dark", piece.slug());
    }
}

/// How high above the ground every sound of a piece is, and how far from its
/// axis along the street.
fn voices(entry: &dyn CatalogueEntry) -> Vec<[f32; 2]> {
    placed(&entry.build(""))
        .iter()
        .filter(|part| !matches!(part.node.audio, SovereignAudioConfig::None))
        .map(|part| [part.world.translation.y, part.world.translation.x.abs()])
        .collect()
}

/// What hums on a great building hums at the street, by the wall it hangs
/// on, and the others are silent (#1559): a looping voice in the middle of a
/// tower is heard from nowhere.
#[test]
fn the_great_buildings_hum_at_the_street() {
    for (entry, _) in downtown() {
        let slug = entry.slug();
        let heard = voices(entry);
        let hums = usize::from(["neon_megatower", "arcade_block"].contains(&slug));
        assert_eq!(heard.len(), hums, "{slug}: {heard:?}");
        for [up, out] in heard {
            assert!(up < 4.0, "{slug} hums {up} m up");
            assert!(out > 5.0, "{slug} hums {out} m from its axis");
        }
    }
}

/// How much wider than its corner reach a downtown building's spacing
/// circle is (#1559). The settlement keeps a prop only half the two
/// clearances from a building's centre, so a circle round the corners
/// with a margin stood props inside the podiums; about twice the reach
/// keeps every prop clear ([`no_prop_stands_in_a_downtown_building`]).
const SPACING: f32 = 1.75;

/// How far from its axis a built entry reaches at the ground (m): the
/// farthest corner of any solid that comes down to its plinth's foot -
/// the footing, the plinth and anything set into them.
fn ground_reach(entry: &dyn CatalogueEntry) -> f32 {
    crate::catalogue::items::measure::solids(&entry.build(""))
        .iter()
        .filter(|s| s.bounds.min.y <= 0.05)
        .flat_map(|s| {
            let (a, b) = (s.bounds.min, s.bounds.max);
            [
                a.x.hypot(a.z),
                a.x.hypot(b.z),
                b.x.hypot(a.z),
                b.x.hypot(b.z),
            ]
        })
        .fold(0.0_f32, f32::max)
}

/// A plinth root's size, the key a seeded room's generator is matched to
/// its downtown entry by: the five plinths differ, and no ruin or scale
/// changes a root's size.
fn plinth_of(g: &Generator) -> Option<[f32; 3]> {
    match &g.kind {
        GeneratorKind::Cuboid { size, .. } => Some(size.0),
        _ => None,
    }
}

/// Each downtown entry's own measures at scale 1: its slug, its plinth, how
/// far it reaches at the ground, and how high it stands.
fn downtown_measures() -> Vec<(&'static str, [f32; 3], f32, f32)> {
    downtown()
        .into_iter()
        .map(|(entry, tip)| {
            let plinth = plinth_of(&entry.build("")).expect("a plinth root");
            (entry.slug(), plinth, ground_reach(entry), tip)
        })
        .collect()
}

/// The downtown entry `g` was built from, if any, with its measures.
fn downtown_of(
    measures: &[(&'static str, [f32; 3], f32, f32)],
    g: &Generator,
) -> Option<(&'static str, f32, f32)> {
    let want = plinth_of(g)?;
    measures
        .iter()
        .find(|m| m.1 == want)
        .map(|&(slug, _, reach, top)| (slug, reach, top))
}

/// The first `n` Cyberpunk rooms the seeds give at escalation `tier`,
/// built as the game builds a seeded room on its own terrain: a seed
/// drawing Berlin has no settlement to measure (#1589).
fn cyberpunk_rooms(
    tier: crate::seeded_defaults::EscalationTier,
    n: usize,
) -> Vec<(u64, crate::pds::RoomRecord)> {
    use crate::seeded_defaults::{EscalationTier, SceneCharacter, ThemeArchetype};
    (0..4000_u64)
        .filter(|&seed| {
            let scene = SceneCharacter::for_seed(seed);
            scene.theme == ThemeArchetype::Cyberpunk
                && EscalationTier::from_unit(scene.escalation) == tier
        })
        .take(n)
        .map(|seed| {
            let did = format!("did:render:{seed}");
            let room =
                crate::seeded_defaults::room::build::build_room_with_source(seed, &did, None);
            (seed, room)
        })
        .collect()
}

/// The five downtown buildings Isoline's lots grow (#1559), and the height
/// each says its highest point has.
fn downtown() -> [(&'static dyn CatalogueEntry, f32); 5] {
    [
        (&neon_megatower::NeonMegatower, neon_megatower::TIP),
        (&data_spire::DataSpire, data_spire::TIP),
        (&arcade_block::ArcadeBlock, arcade_block::TIP),
        (&parking_stack::ParkingStack, parking_stack::TIP),
        (&holo_billboard::HoloBillboard, holo_billboard::TIP),
    ]
}

/// Each downtown building stands on the ground under its own footing
/// (#1559): the ground radius it declares reaches every corner of what
/// it puts on the ground, so the pad it is floored on is the highest
/// ground under it - and no further, so the pad is not the highest
/// ground within the much wider circle it is spaced by. Floored on that
/// circle (23 m for the megatower), a building on a slope stood metres
/// over its downhill side.
#[test]
fn each_downtown_building_stands_on_the_ground_under_it() {
    for (entry, _) in downtown() {
        let slug = entry.slug();
        let reach = ground_reach(entry);
        let ground = entry
            .ground_radius()
            .unwrap_or_else(|| panic!("{slug} declares no ground of its own"));
        assert!(
            ground >= reach - 1e-3,
            "{slug}: a {ground} m ground under {reach} m of footing"
        );
        assert!(
            ground <= reach + 0.2,
            "{slug}: a {ground} m ground round {reach} m of footing"
        );
        assert!(
            ground < entry.footprint().clearance,
            "{slug}: spaced by no more than its own ground"
        );
    }
}

/// A lot fits each downtown building by its own half side (#1559), not by
/// the circle a seeded room spaces it by: the half side it declares covers
/// its plinth and goes no further than its widest part above the ground,
/// which is the plinth but on the helix tower, whose floors turn past it on
/// their corners. The circle leaves [`SPACING`] of the plinth's corners.
#[test]
fn a_lot_fits_each_downtown_building_by_its_own_half_side() {
    for (entry, _) in downtown() {
        let slug = entry.slug();
        let [w, _, d] = plinth_of(&entry.build("")).expect("a plinth root");
        let plinth = w.max(d) * 0.5;
        let past = if slug == "data_spire" { 3.8 } else { 0.4 };
        let half = entry.lot_half_width();
        assert!(
            (plinth..=plinth + past).contains(&half),
            "{slug}: a {half} m half side on a {plinth} m plinth"
        );
        let corner = w.hypot(d) * 0.5;
        assert!(
            entry.footprint().clearance >= SPACING * corner,
            "{slug}: too close a circle round {corner} m corners"
        );
    }
}

/// No prop stands in or against a downtown building in a seeded room
/// (#1559). The settlement keeps a prop only half the two clearances
/// from a building's centre, so a clearance cut to the building's own
/// reach stood props inside the megatower's podium - 19 in the Calm and
/// Tense rooms of seeds 0-6000, and 28 more against a wall. Over the
/// Cyberpunk rooms of seeds 0-1400: no solid of any prop meets a solid
/// of a downtown building at the ground, in plan, within 5 cm - more
/// seeds than 1000 since the props keep off a viewpoint's view (#1777).
#[test]
fn no_prop_stands_in_a_downtown_building() {
    use crate::pds::Placement;
    use crate::seeded_defaults::{SceneCharacter, ThemeArchetype};
    use bevy::math::Vec2;
    // A solid in plan, turned with its placement: centre, half
    // extents, yaw, and the heights it spans.
    struct Rect {
        c: Vec2,
        h: Vec2,
        yaw: f32,
        y: (f32, f32),
    }
    fn axes(yaw: f32) -> [Vec2; 2] {
        let (s, c) = yaw.sin_cos();
        [Vec2::new(c, -s), Vec2::new(s, c)]
    }
    fn corners(r: &Rect) -> [Vec2; 4] {
        let [ax, az] = axes(r.yaw);
        let (x, z) = (ax * r.h.x, az * r.h.y);
        [r.c - x - z, r.c + x - z, r.c + x + z, r.c - x + z]
    }
    // Separating axes, each box shrunk by 5 cm.
    fn meet(a: &Rect, b: &Rect) -> bool {
        if a.y.1 < b.y.0 || b.y.1 < a.y.0 {
            return false;
        }
        let (ca, cb) = (corners(a), corners(b));
        [a.yaw, b.yaw].into_iter().flat_map(axes).all(|axis| {
            let span = |cs: &[Vec2; 4]| {
                cs.iter()
                    .map(|p| p.dot(axis))
                    .fold((f32::MAX, f32::MIN), |m, v| (m.0.min(v), m.1.max(v)))
            };
            let ((a0, a1), (b0, b1)) = (span(&ca), span(&cb));
            a1 - 0.05 >= b0 && b1 - 0.05 >= a0
        })
    }
    fn rects(g: &Generator, t: &crate::pds::TransformData) -> Vec<Rect> {
        let q = t.rotation.0;
        let yaw = 2.0 * q[1].atan2(q[3]);
        let at = Vec2::new(t.translation.0[0], t.translation.0[2]);
        let [ax, az] = axes(yaw);
        crate::catalogue::items::measure::solids(g)
            .into_iter()
            .map(|s| {
                let c = s.bounds.center();
                let h = (s.bounds.max - s.bounds.min) * 0.5;
                Rect {
                    c: at + ax * c.x + az * c.z,
                    h: Vec2::new(h.x, h.z),
                    yaw,
                    y: (s.bounds.min.y, s.bounds.max.y),
                }
            })
            .collect()
    }
    let size = |g: &Generator| match &g.kind {
        GeneratorKind::Cuboid { size, .. } => Some(size.0),
        _ => None,
    };
    let roots: Vec<(&str, [f32; 3])> = downtown()
        .iter()
        .map(|(e, _)| (e.slug(), size(&e.build("")).expect("a plinth root")))
        .collect();
    let (mut rooms, mut pairs) = (0, 0);
    for seed in 0..1400_u64 {
        if SceneCharacter::for_seed(seed).theme != ThemeArchetype::Cyberpunk {
            continue;
        }
        // On its own terrain: a seed drawing Berlin has no settlement
        // (#1589).
        let record = crate::seeded_defaults::room::build::build_room_with_source(
            seed,
            &format!("did:render:{seed}"),
            None,
        );
        let (mut buildings, mut props) = (Vec::new(), Vec::new());
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref,
                transform,
                ..
            } = placement
            else {
                continue;
            };
            let Some(g) = record.generators.get(generator_ref) else {
                continue;
            };
            if generator_ref.starts_with("settlement_prop_") {
                props.push((generator_ref, rects(g, transform)));
            } else if let Some((slug, _)) = roots.iter().find(|(_, s)| size(g) == Some(*s)) {
                // What stands at the ground: footings meeting a prop's
                // under the turf are nobody's business.
                let at_ground = rects(g, transform)
                    .into_iter()
                    .filter(|r| r.y.0 < 2.0 && r.y.1 > 0.05)
                    .collect::<Vec<_>>();
                buildings.push((*slug, at_ground));
            }
        }
        rooms += usize::from(!buildings.is_empty());
        for (slug, walls) in &buildings {
            for (prop, solids) in &props {
                pairs += 1;
                assert!(
                    !solids
                        .iter()
                        .filter(|r| r.y.1 > 0.05)
                        .any(|r| walls.iter().any(|w| meet(r, w))),
                    "seed {seed}: {prop} stands in the {slug}"
                );
            }
        }
    }
    assert!(
        rooms >= 20 && pairs >= 300,
        "too few to say anything: {rooms} rooms, {pairs} pairs"
    );
}

/// A fought-over room sways a downtown building's top by about a metre at
/// most (#1559), and never takes the building: the tier's lean is an angle,
/// and 0.22 rad of it swung the megatower's crown 30 m past its footprint.
/// Over 64 conflict ruins of each, the footing still carries the building's
/// one grammar, and the middle of its top moves at most 1.25 m in plan, the
/// whole lean and the trunk's own knock together.
#[test]
fn each_downtown_ruin_sways_its_top_a_metre_at_most() {
    use crate::catalogue::items::measure::transform_of;
    use bevy::math::Vec3;
    /// Where the building's top is, by the grammar the footing carries.
    fn top(root: &Generator, tip: f32) -> Option<Vec3> {
        let building = root.children.first()?.children.first()?;
        let GeneratorKind::Shape { footprint, .. } = &building.kind else {
            return None;
        };
        let [w, _, d] = footprint.0;
        let world = transform_of(&root.transform)
            * transform_of(&root.children[0].transform)
            * transform_of(&building.transform);
        Some(world.transform_point(Vec3::new(w / 2.0, tip, d / 2.0)))
    }
    for (entry, tip) in downtown() {
        let slug = entry.slug();
        let was = top(&entry.build(""), tip).expect("a building");
        for seed in 0..64_u64 {
            let mut ruined = entry.build("");
            let lean = entry.ruin_max_lean();
            crate::pds::ruin::apply_ruin_bounded(&mut ruined, 0.95, seed, lean);
            let now = top(&ruined, tip)
                .unwrap_or_else(|| panic!("{slug} seed {seed}: the ruin took the building"));
            // The pass also shrinks the whole a touch about its origin,
            // which draws an off-centre top in: that is not a sway.
            let was = was * ruined.transform.scale.0[0];
            let sway = (now.x - was.x).hypot(now.z - was.z);
            assert!(sway <= 1.25, "{slug} seed {seed}: the top swayed {sway} m");
        }
    }
}

/// A fought-over seeded room leans each downtown building by its own
/// bound (#1559), through the settlement: the room build hands the
/// member's `ruin_max_lean` to the ruin pass. Handed nothing, the tier's
/// 0.22 rad swung the megatower's crown up to 35 m. In the first twelve
/// Conflict-tier Cyberpunk rooms - a third of them stand none, and the
/// first six stood only eleven after #1796 - every downtown building's
/// whole lean swings the top of its tree a metre at most (at scale 1).
#[test]
fn a_fought_over_room_leans_each_downtown_building_a_metre_at_most() {
    let measures = downtown_measures();
    let mut leaned = 0;
    let rooms = cyberpunk_rooms(crate::seeded_defaults::EscalationTier::Conflict, 12);
    for (seed, record) in &rooms {
        for (name, g) in &record.generators {
            let Some((slug, _, top)) = downtown_of(&measures, g) else {
                continue;
            };
            let q = g.transform.rotation.0;
            let tilt = 2.0 * q[0].hypot(q[2]).min(1.0).asin();
            assert!(
                tilt * top <= 1.0 + 1e-3,
                "seed {seed}: {name} ({slug}) leans {tilt} rad, its top {} m over",
                tilt * top
            );
            leaned += 1;
        }
    }
    assert!(
        rooms.len() == 12 && leaned >= 12,
        "too few to say anything: {} rooms, {leaned} buildings",
        rooms.len()
    );
}

/// A seeded room floors each downtown building on the ground under its
/// own footing (#1559), through the settlement: the room build writes
/// the entry's ground radius, at the member's scale, into the placement
/// the compile snaps by. Written from the clearance, the pad was the
/// highest ground within a 23 m circle round the megatower. In the
/// first eight Calm-tier Cyberpunk rooms - where no ruin shrinks the
/// root, so its scale is the member's - every downtown building's
/// placement carries a ground that covers its footing's corners and
/// stops within 20 cm of them.
#[test]
fn a_seeded_room_floors_each_downtown_building_on_the_ground_under_it() {
    use crate::pds::Placement;
    let measures = downtown_measures();
    let mut floored = 0;
    let rooms = cyberpunk_rooms(crate::seeded_defaults::EscalationTier::Calm, 8);
    for (seed, record) in &rooms {
        for placement in &record.placements {
            let Placement::Absolute {
                generator_ref,
                avoid_water_clearance,
                ..
            } = placement
            else {
                continue;
            };
            let Some(g) = record.generators.get(generator_ref) else {
                continue;
            };
            let Some((slug, reach, _)) = downtown_of(&measures, g) else {
                continue;
            };
            let scale = g.transform.scale.0[0];
            let ground = avoid_water_clearance.0;
            assert!(
                ground >= reach * scale - 1e-3 && ground <= (reach + 0.2) * scale + 1e-3,
                "seed {seed}: {generator_ref} ({slug}) at {scale}x stands on {ground} m \
                 of ground round {} m of footing",
                reach * scale
            );
            floored += 1;
        }
    }
    assert!(
        rooms.len() == 8 && floored >= 12,
        "too few to say anything: {} rooms, {floored} buildings",
        rooms.len()
    );
}
